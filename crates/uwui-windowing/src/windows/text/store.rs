//! A field as TSF asks it of a program that holds its own text: `ITextStoreACP`, whose places are
//! counted in units of UTF-16.
//!
//! It answers from the layer's copy ([`FieldCopy`]), takes TSF's edits in it, and never reaches the
//! host. TSF calls it within the layer's own calls to TSF, so that no borrow of its state is held
//! across one; it reads and edits under a lock, which the store grants by calling it back.
//!
//! `ITextStoreACP` rather than its second version, which is the first without the window: Chromium's
//! and Firefox's stores, which input methods are tested with, are of the first.

use std::cell::{Cell, RefCell};
use std::ops::Range;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::rc::{Rc, Weak};

use windows::Win32::Foundation::{E_FAIL, E_INVALIDARG, E_NOTIMPL, HWND, POINT, RECT};
use windows::Win32::System::Com::{FORMATETC, IDataObject};
use windows::Win32::System::Ole::{CONNECT_E_ADVISELIMIT, CONNECT_E_NOCONNECTION};
use windows::Win32::UI::TextServices::{
    GUID_PROP_ATTRIBUTE, IEnumTfRanges, ITextStoreACP, ITextStoreACP_Impl, ITextStoreACPSink,
    ITfCategoryMgr, ITfCompositionView, ITfContext, ITfContextOwnerCompositionSink,
    ITfContextOwnerCompositionSink_Impl, ITfDisplayAttributeMgr, ITfEditRecord, ITfRange,
    ITfRangeACP, ITfTextEditSink, ITfTextEditSink_Impl, TEXT_STORE_LOCK_FLAGS,
    TF_ATTR_TARGET_CONVERTED, TF_ATTR_TARGET_NOTCONVERTED, TF_DISPLAYATTRIBUTE, TS_AE_END,
    TS_AE_START, TS_AS_LAYOUT_CHANGE, TS_AS_SEL_CHANGE, TS_AS_TEXT_CHANGE, TS_ATTRVAL,
    TS_DEFAULT_SELECTION, TS_E_INVALIDPOS, TS_E_NOLAYOUT, TS_E_NOLOCK, TS_E_SYNCHRONOUS,
    TS_IAS_QUERYONLY, TS_LC_CHANGE, TS_LF_READ, TS_LF_READWRITE, TS_LF_SYNC, TS_RT_PLAIN,
    TS_RUNINFO, TS_S_ASYNC, TS_SELECTION_ACP, TS_SELECTIONSTYLE, TS_SS_NOHIDDENTEXT, TS_ST_NONE,
    TS_STATUS, TS_TEXTCHANGE,
};
use windows::core::{
    BOOL, Error, GUID, HRESULT, IUnknown, Interface, PCWSTR, PWSTR, Ref, Result, implement,
};
use windows_sys::Win32::Graphics::Gdi::ClientToScreen;
use windows_sys::Win32::UI::WindowsAndMessaging::{GetClientRect, IsIconic, PostMessageW};

use super::super::{Run, TEXT};
use crate::text::{TextEdit, TextField};
use crate::win32_text::{Change, Clause, FieldCopy};

/// The one view of the text.
const VIEW: u32 = 1;

/// What reads the look that an input method gives a part of what it composes.
#[derive(Clone)]
pub(super) struct Looks {
    pub(super) categories: ITfCategoryMgr,
    pub(super) attributes: ITfDisplayAttributeMgr,
}

impl Looks {
    /// Whether the look that TSF numbers `look` is that of a clause being converted.
    fn converted(&self, look: i32) -> Result<bool> {
        let (mut info, mut look_of) = (None, TF_DISPLAYATTRIBUTE::default());
        // SAFETY: the objects are alive, and each pointer is to a local that outlives its call;
        // none is asked for the method's class.
        unsafe {
            let guid = self.categories.GetGUID(look.cast_unsigned())?;
            let class = std::ptr::null_mut();
            self.attributes
                .GetDisplayAttributeInfo(&guid, &raw mut info, class)?;
            info.ok_or(Error::from_hresult(E_FAIL))?
                .GetAttributeInfo(&raw mut look_of)?;
        }
        let converted = [TF_ATTR_TARGET_CONVERTED, TF_ATTR_TARGET_NOTCONVERTED];
        Ok(converted.contains(&look_of.bAttr))
    }
}

/// One field's text, from its start to its end, which the run and TSF's object share.
pub(super) struct Store {
    run: Weak<Run>,
    window: windows_sys::Win32::Foundation::HWND,
    looks: Looks,
    copy: RefCell<FieldCopy>,
    /// The box last told, as [`TextField::area`].
    area: Cell<[f32; 4]>,
    sink: RefCell<Option<ITextStoreACPSink>>,
    /// What TSF asks to be told.
    mask: Cell<u32>,
    composition: RefCell<Option<ITfCompositionView>>,
    /// The lock granted now, and those asked meanwhile.
    lock: Cell<u32>,
    queued: Cell<u32>,
    /// TSF is being told how the text changed: it may read what it knows, and write nothing.
    telling: Cell<bool>,
    /// The copy may differ from what the host holds.
    stale: Cell<bool>,
    /// The box asked of the text was not known, or changed since.
    unplaced: Cell<bool>,
    /// A message waits that leads to a turn.
    posted: Cell<bool>,
    /// How many times TSF was told the selection since an edit of its own or a word of the host's.
    told_back: Cell<u8>,
}

/// How many times the host's selection is told in a row to a method that moves it each time: it
/// would hold the thread, no key read.
const TOLD_BACK: u8 = 8;

/// The object given to TSF, which stays on the windows' thread.
#[implement(
    ITextStoreACP,
    ITfContextOwnerCompositionSink,
    ITfTextEditSink,
    Agile = false
)]
pub(super) struct Object(pub(super) Rc<Store>);

impl Store {
    pub(super) fn new(
        run: &Rc<Run>,
        window: windows_sys::Win32::Foundation::HWND,
        looks: &Looks,
        field: &TextField,
    ) -> Self {
        Self {
            run: Rc::downgrade(run),
            window,
            looks: looks.clone(),
            copy: RefCell::new(FieldCopy::new(field)),
            area: Cell::new(field.area),
            sink: RefCell::default(),
            mask: Cell::new(0),
            composition: RefCell::default(),
            lock: Cell::new(0),
            queued: Cell::new(0),
            telling: Cell::new(false),
            stale: Cell::new(false),
            unplaced: Cell::new(false),
            posted: Cell::new(false),
            told_back: Cell::new(0),
        }
    }

    pub(super) fn composes(&self) -> bool {
        self.composition.borrow().is_some()
    }

    /// What TSF did since it was last asked, as one edit; none while it holds the text locked.
    pub(super) fn fold(&self) -> Option<TextEdit> {
        if self.lock.get() != 0 || !self.copy.borrow().changed() {
            return None;
        }
        self.stale.set(true);
        let edit = self.copy.borrow_mut().fold();
        if edit.is_some() {
            self.told_back.set(0);
        }
        edit
    }

    /// The edit that writes what is composed, as the field is left; none where nothing is.
    pub(super) fn leave(&self) -> Option<TextEdit> {
        self.copy.borrow_mut().leave()
    }

    /// The host takes the edits given so far.
    pub(super) fn taken(&self) {
        self.copy.borrow_mut().taken();
    }

    /// Takes the host's word of its field, and tells TSF what it changes; its text once nothing is
    /// composed, all of it once the lock ends, where TSF holds one.
    pub(super) fn tell(&self, field: &TextField) {
        if self.area.replace(field.area) != field.area {
            self.unplaced.set(true);
        }
        self.copy.borrow_mut().tell(field);
        self.stale.set(true);
        self.told_back.set(0);
        self.bring();
    }

    /// Tells TSF how its text differs from the host's, a change at a time, then its selection and
    /// the text's place. Nothing where TSF wrote since, which is folded first.
    pub(super) fn bring(&self) {
        self.posted.set(false);
        let busy = self.lock.get() != 0 || self.telling.get() || self.copy.borrow().changed();
        let Some(sink) = self.sink.borrow().clone().filter(|_| !busy) else {
            return;
        };
        let mask = self.mask.get();
        if self.stale.replace(false) {
            self.telling.set(true);
            loop {
                let change = self.copy.borrow_mut().next_change();
                let Some(change) = change else { break };
                if mask & TS_AS_TEXT_CHANGE != 0 {
                    let told = told(&change);
                    // SAFETY: the sink is alive, and `told` outlives the call.
                    noted(unsafe { sink.OnTextChange(TS_ST_NONE, &raw const told) });
                }
            }
            let moved = self.copy.borrow_mut().reselect();
            let told = self.told_back.get();
            if moved && mask & TS_AS_SEL_CHANGE != 0 && told < TOLD_BACK {
                self.told_back.set(told + 1);
                // SAFETY: the sink is alive.
                noted(unsafe { sink.OnSelectionChange() });
            }
            self.telling.set(false);
        }
        self.grant_queued(&sink);
        if self.unplaced.replace(false) {
            self.moved();
        }
        self.ask_turn();
    }

    /// Tells TSF that the text moved on the screen.
    pub(super) fn moved(&self) {
        let sink = self.sink.borrow().clone();
        if let Some(sink) = sink.filter(|_| self.mask.get() & TS_AS_LAYOUT_CHANGE != 0) {
            // SAFETY: the sink is alive.
            noted(unsafe { sink.OnLayoutChange(TS_LC_CHANGE, VIEW) });
        }
    }

    /// Runs one call of TSF's, whose panic does not cross it, then asks for a turn where it edited.
    fn call<R>(&self, work: impl FnOnce() -> Result<R>) -> Result<R> {
        let answer = catch_unwind(AssertUnwindSafe(work)).unwrap_or_else(|payload| {
            if let Some(run) = self.run.upgrade() {
                run.hold_panic(payload);
            }
            Err(E_FAIL.into())
        });
        self.ask_turn();
        answer
    }

    /// Posts a message that leads to a turn, once until it is folded: TSF may edit from within a
    /// modal loop of Win32's, or by a call of another process, that no message ends.
    fn ask_turn(&self) {
        if self.lock.get() != 0 || self.posted.get() {
            return;
        }
        let owes = |copy: std::cell::Ref<'_, FieldCopy>| copy.changed() || self.stale.get();
        if self.telling.get() || !self.copy.try_borrow().is_ok_and(owes) {
            return;
        }
        if let Some(run) = self.run.upgrade() {
            self.posted.set(true);
            // SAFETY: the run's window of messages; no pointer is passed.
            unsafe { PostMessageW(run.messages.get(), TEXT, 0, 0) };
        }
    }

    /// The copy, for a call that needs a lock of `kind`.
    fn locked(&self, kind: TEXT_STORE_LOCK_FLAGS) -> Result<&RefCell<FieldCopy>> {
        if self.lock.get() & kind.0 == kind.0 {
            Ok(&self.copy)
        } else {
            Err(TS_E_NOLOCK.into())
        }
    }

    /// Grants a lock: TSF reads and edits within. Gives TSF's own result.
    fn grant(&self, sink: &ITextStoreACPSink, kind: u32) -> HRESULT {
        self.lock.set(kind);
        // SAFETY: the sink is alive for the call, which takes no other pointer. The raw call keeps
        // the codes of its successes, which `RequestLock` hands on.
        let result = unsafe {
            (Interface::vtable(sink).OnLockGranted)(sink.as_raw(), TEXT_STORE_LOCK_FLAGS(kind))
        };
        self.lock.set(0);
        result
    }

    fn grant_queued(&self, sink: &ITextStoreACPSink) {
        while self.lock.get() == 0 && !self.telling.get() {
            let kind = self.queued.take();
            if kind == 0 {
                return;
            }
            let _ = self.grant(sink, kind);
        }
    }

    /// The clauses that the input method marks in what it composes, by their looks.
    fn clauses(&self, context: &ITfContext, cookie: u32) -> Result<Vec<Clause>> {
        let view = self.composition.borrow().clone();
        let (Some(view), Some(composed)) = (view, self.copy.borrow().composition()) else {
            return Ok(Vec::new());
        };
        let mut clauses = Vec::new();
        // SAFETY: every object is alive for its call, `cookie` is the one that TSF lent for this
        // sink's call, and each pointer is to a local that outlives the call.
        unsafe {
            let all = view.GetRange()?;
            let property = context.GetProperty(&GUID_PROP_ATTRIBUTE)?;
            let mut parts = None;
            property.EnumRanges(cookie, &raw mut parts, &all)?;
            let parts: IEnumTfRanges = parts.ok_or(Error::from_hresult(E_FAIL))?;
            loop {
                let (mut next, mut fetched) = ([None], 0);
                parts.Next(&mut next, &raw mut fetched)?;
                let [Some(part)] = next else { break };
                let extent = extent(&part)?;
                // A part without a look gives an empty value.
                let value = property.GetValue(cookie, &part)?;
                let Some(look) = i32::try_from(&value).ok().filter(|look| *look != 0) else {
                    continue;
                };
                let within = |at: usize| at.clamp(composed.start, composed.end) - composed.start;
                clauses.push(Clause {
                    range: within(extent.start)..within(extent.end),
                    // TSF knows no look of a method that is not in use.
                    converted: self.looks.converted(look).unwrap_or(false),
                });
            }
        }
        Ok(clauses)
    }

    /// The units that TSF names, `-1` being the text's end.
    fn range(&self, start: i32, end: i32) -> Result<Range<usize>> {
        let length = self.copy.borrow().units().len();
        let end = if end == -1 { length } else { unit(end)? };
        let start = unit(start)?;
        if start <= end && end <= length {
            Ok(start..end)
        } else {
            Err(TS_E_INVALIDPOS.into())
        }
    }

    /// The box of `left`, `top`, `right` and `bottom` in the window's image, on the screen.
    fn on_screen(&self, [left, top, right, bottom]: [i32; 4]) -> RECT {
        let mut origin = windows_sys::Win32::Foundation::POINT { x: 0, y: 0 };
        // SAFETY: a live window, and a live point that the call moves.
        unsafe { ClientToScreen(self.window, &raw mut origin) };
        RECT {
            left: left + origin.x,
            top: top + origin.y,
            right: right + origin.x,
            bottom: bottom + origin.y,
        }
    }
}

impl ITextStoreACP_Impl for Object_Impl {
    fn AdviseSink(&self, riid: *const GUID, punk: Ref<IUnknown>, dwmask: u32) -> Result<()> {
        self.0.call(|| {
            // SAFETY: TSF passes an interface's identifier, or null, which gives none.
            if unsafe { riid.as_ref() } != Some(&ITextStoreACPSink::IID) {
                return Err(E_INVALIDARG.into());
            }
            let sink: ITextStoreACPSink = punk.ok()?.cast()?;
            let known = self.0.sink.borrow().clone();
            if known.is_some_and(|known| known != sink) {
                return Err(CONNECT_E_ADVISELIMIT.into());
            }
            self.0.mask.set(dwmask);
            let old = self.0.sink.replace(Some(sink));
            drop(old);
            Ok(())
        })
    }

    fn UnadviseSink(&self, _: Ref<IUnknown>) -> Result<()> {
        self.0.call(|| match self.0.sink.take() {
            Some(_) => Ok(()),
            None => Err(CONNECT_E_NOCONNECTION.into()),
        })
    }

    fn RequestLock(&self, dwlockflags: u32) -> Result<HRESULT> {
        let store = &*self.0;
        store.call(|| {
            let sink = store.sink.borrow().clone();
            let sink = sink.ok_or(Error::from_hresult(E_FAIL))?;
            let kind = dwlockflags & TS_LF_READWRITE.0;
            let writes = kind == TS_LF_READWRITE.0;
            if store.lock.get() != 0 || writes && store.telling.get() {
                if dwlockflags & TS_LF_SYNC != 0 {
                    return Ok(TS_E_SYNCHRONOUS);
                }
                store.queued.set(store.queued.get() | kind);
                return Ok(TS_S_ASYNC);
            }
            let result = store.grant(&sink, kind);
            store.grant_queued(&sink);
            Ok(result)
        })
    }

    fn GetStatus(&self) -> Result<TS_STATUS> {
        // Not transitory: a method converts again what is written.
        Ok(TS_STATUS {
            dwDynamicFlags: 0,
            dwStaticFlags: TS_SS_NOHIDDENTEXT,
        })
    }

    fn QueryInsert(
        &self,
        acpteststart: i32,
        acptestend: i32,
        _: u32,
        pacpresultstart: *mut i32,
        pacpresultend: *mut i32,
    ) -> Result<()> {
        self.0.call(|| {
            let range = self.0.range(acpteststart, acptestend)?;
            let range = self.0.copy.borrow().whole(range);
            // SAFETY: TSF passes where to put each answer, or null, which `put` leaves alone.
            unsafe {
                put(pacpresultstart, acp(range.start));
                put(pacpresultend, acp(range.end));
            }
            Ok(())
        })
    }

    fn GetSelection(
        &self,
        ulindex: u32,
        ulcount: u32,
        pselection: *mut TS_SELECTION_ACP,
        pcfetched: *mut u32,
    ) -> Result<()> {
        self.0.call(|| {
            let copy = self.0.locked(TS_LF_READ)?.borrow();
            if pselection.is_null() || pcfetched.is_null() {
                return Err(E_INVALIDARG.into());
            }
            let first = ulcount > 0 && (ulindex == 0 || ulindex == TS_DEFAULT_SELECTION);
            let range = copy.selection();
            // SAFETY: `pselection` has room for `ulcount` answers, of which one is written where
            // there is one, and neither pointer is null.
            unsafe {
                if first {
                    pselection.write(TS_SELECTION_ACP {
                        acpStart: acp(range.start),
                        acpEnd: acp(range.end),
                        style: TS_SELECTIONSTYLE {
                            ase: if copy.backward() {
                                TS_AE_START
                            } else {
                                TS_AE_END
                            },
                            fInterimChar: BOOL(0),
                        },
                    });
                }
                pcfetched.write(u32::from(first));
            }
            Ok(())
        })
    }

    fn SetSelection(&self, ulcount: u32, pselection: *const TS_SELECTION_ACP) -> Result<()> {
        self.0.call(|| {
            let copy = self.0.locked(TS_LF_READWRITE)?;
            // SAFETY: TSF passes `ulcount` selections, of which the first is read where there is
            // one.
            let first = unsafe { pselection.as_ref() }.filter(|_| ulcount > 0);
            let first = first.ok_or(Error::from_hresult(E_INVALIDARG))?;
            let range = self.0.range(first.acpStart, first.acpEnd)?;
            copy.borrow_mut().select(range);
            Ok(())
        })
    }

    fn GetText(
        &self,
        acpstart: i32,
        acpend: i32,
        pchplain: PWSTR,
        cchplainreq: u32,
        pcchplainret: *mut u32,
        prgruninfo: *mut TS_RUNINFO,
        cruninforeq: u32,
        pcruninforet: *mut u32,
        pacpnext: *mut i32,
    ) -> Result<()> {
        self.0.call(|| {
            let copy = self.0.locked(TS_LF_READ)?;
            let range = self.0.range(acpstart, acpend)?;
            let copy = copy.borrow();
            let wanted = &copy.units()[range.clone()];
            let room = if pchplain.is_null() {
                0
            } else {
                usize::try_from(cchplainreq).unwrap_or(0)
            };
            let given = &wanted[..wanted.len().min(room)];
            // Without room for the text, TSF asks for its runs alone: one, of all of it.
            let covered = if room == 0 { wanted.len() } else { given.len() };
            let covers = covered > 0 && cruninforeq > 0 && !prgruninfo.is_null();
            // SAFETY: `pchplain` has room for `room` units and `prgruninfo` for `cruninforeq` runs,
            // of which no more is written; the text is not TSF's buffer; `put` leaves null alone.
            unsafe {
                if !given.is_empty() {
                    std::ptr::copy_nonoverlapping(given.as_ptr(), pchplain.0, given.len());
                }
                if covers {
                    prgruninfo.write(TS_RUNINFO {
                        uCount: count(covered),
                        r#type: TS_RT_PLAIN,
                    });
                }
                put(pcchplainret, count(given.len()));
                put(pcruninforet, u32::from(covers));
                put(pacpnext, acp(range.start + covered));
            }
            Ok(())
        })
    }

    fn SetText(
        &self,
        _: u32,
        acpstart: i32,
        acpend: i32,
        pchtext: &PCWSTR,
        cch: u32,
    ) -> Result<TS_TEXTCHANGE> {
        self.0.call(|| {
            let copy = self.0.locked(TS_LF_READWRITE)?;
            // SAFETY: TSF passes `cch` units, which live until its call returns.
            let with = unsafe { units(pchtext, cch) }?;
            let range = self.0.range(acpstart, acpend)?;
            let change = copy.borrow_mut().write(range, with);
            Ok(told(&change))
        })
    }

    fn GetFormattedText(&self, _: i32, _: i32) -> Result<IDataObject> {
        Err(E_NOTIMPL.into())
    }

    fn GetEmbedded(&self, _: i32, _: *const GUID, _: *const GUID) -> Result<IUnknown> {
        Err(E_NOTIMPL.into())
    }

    fn QueryInsertEmbedded(&self, _: *const GUID, _: *const FORMATETC) -> Result<BOOL> {
        Ok(BOOL(0))
    }

    fn InsertEmbedded(&self, _: u32, _: i32, _: i32, _: Ref<IDataObject>) -> Result<TS_TEXTCHANGE> {
        Err(E_NOTIMPL.into())
    }

    fn InsertTextAtSelection(
        &self,
        dwflags: u32,
        pchtext: &PCWSTR,
        cch: u32,
        pacpstart: *mut i32,
        pacpend: *mut i32,
        pchange: *mut TS_TEXTCHANGE,
    ) -> Result<()> {
        self.0.call(|| {
            if dwflags & TS_IAS_QUERYONLY != 0 {
                let range = self.0.locked(TS_LF_READ)?.borrow().selection();
                // SAFETY: TSF passes where to put each answer, or null, which `put` leaves alone.
                unsafe {
                    put(pacpstart, acp(range.start));
                    put(pacpend, acp(range.end));
                }
                return Ok(());
            }
            let copy = self.0.locked(TS_LF_READWRITE)?;
            // SAFETY: TSF passes `cch` units, which live until its call returns.
            let with = unsafe { units(pchtext, cch) }?;
            let mut copy = copy.borrow_mut();
            let at = copy.selection();
            let change = copy.write(at, with);
            // SAFETY: as above.
            unsafe {
                put(pacpstart, acp(change.old.start));
                put(pacpend, acp(change.new_end));
                put(pchange, told(&change));
            }
            Ok(())
        })
    }

    fn InsertEmbeddedAtSelection(
        &self,
        _: u32,
        _: Ref<IDataObject>,
        _: *mut i32,
        _: *mut i32,
        _: *mut TS_TEXTCHANGE,
    ) -> Result<()> {
        Err(E_NOTIMPL.into())
    }

    // The text has no attribute: the questions are answered, for a refusal would fail the callers.

    fn RequestSupportedAttrs(&self, _: u32, _: u32, _: *const GUID) -> Result<()> {
        Ok(())
    }

    fn RequestAttrsAtPosition(&self, _: i32, _: u32, _: *const GUID, _: u32) -> Result<()> {
        Ok(())
    }

    fn RequestAttrsTransitioningAtPosition(
        &self,
        _: i32,
        _: u32,
        _: *const GUID,
        _: u32,
    ) -> Result<()> {
        Ok(())
    }

    fn FindNextAttrTransition(
        &self,
        _: i32,
        acphalt: i32,
        _: u32,
        _: *const GUID,
        _: u32,
        pacpnext: *mut i32,
        pffound: *mut BOOL,
        plfoundoffset: *mut i32,
    ) -> Result<()> {
        // SAFETY: TSF passes where to put each answer, or null, which `put` leaves alone.
        unsafe {
            put(pacpnext, acphalt);
            put(pffound, BOOL(0));
            put(plfoundoffset, 0);
        }
        Ok(())
    }

    fn RetrieveRequestedAttrs(
        &self,
        _: u32,
        _: *mut TS_ATTRVAL,
        pcfetched: *mut u32,
    ) -> Result<()> {
        // SAFETY: TSF passes where to put the answer, or null, which `put` leaves alone.
        unsafe { put(pcfetched, 0) };
        Ok(())
    }

    fn GetEndACP(&self) -> Result<i32> {
        self.0
            .call(|| Ok(acp(self.0.locked(TS_LF_READ)?.borrow().units().len())))
    }

    fn GetActiveView(&self) -> Result<u32> {
        Ok(VIEW)
    }

    fn GetACPFromPoint(&self, _: u32, _: *const POINT, _: u32) -> Result<i32> {
        // The host's text under a point is not asked: no method was seen to need it.
        Err(E_NOTIMPL.into())
    }

    fn GetTextExt(
        &self,
        vcview: u32,
        acpstart: i32,
        acpend: i32,
        prc: *mut RECT,
        pfclipped: *mut BOOL,
    ) -> Result<()> {
        self.0.call(|| {
            if vcview != VIEW || prc.is_null() || pfclipped.is_null() {
                return Err(E_INVALIDARG.into());
            }
            let _ = self.0.locked(TS_LF_READ)?;
            let _ = self.0.range(acpstart, acpend)?;
            // One box, whatever part is asked: the caret's, or the clause's being converted. After
            // an edit it is the one of just before, until the host tells the new one: beside the
            // text still, where an answer of `TS_E_NOLAYOUT` makes Microsoft's own methods show
            // their window at the screen's corner, or not at all.
            let area = self.0.area.get();
            if area == [0.0; 4] {
                self.0.unplaced.set(true);
                return Err(TS_E_NOLAYOUT.into());
            }
            let [x, y, width, height] = area;
            let on_screen = self.0.on_screen([
                x.floor() as i32,
                y.floor() as i32,
                (x + width).ceil() as i32,
                (y + height).ceil() as i32,
            ]);
            // SAFETY: neither pointer is null, TSF's for this call.
            unsafe {
                prc.write(on_screen);
                pfclipped.write(BOOL(0));
            }
            Ok(())
        })
    }

    fn GetScreenExt(&self, vcview: u32) -> Result<RECT> {
        self.0.call(|| {
            if vcview != VIEW {
                return Err(E_INVALIDARG.into());
            }
            let mut client = windows_sys::Win32::Foundation::RECT::default();
            // SAFETY: a live window, and a live rectangle that the call fills.
            let minimized = unsafe {
                GetClientRect(self.0.window, &raw mut client);
                IsIconic(self.0.window) != 0
            };
            if minimized {
                return Ok(RECT::default());
            }
            Ok(self.0.on_screen([0, 0, client.right, client.bottom]))
        })
    }

    fn GetWnd(&self, _: u32) -> Result<HWND> {
        Ok(HWND(self.0.window))
    }
}

impl ITfContextOwnerCompositionSink_Impl for Object_Impl {
    fn OnStartComposition(&self, pcomposition: Ref<ITfCompositionView>) -> Result<BOOL> {
        let store = &*self.0;
        store.call(|| {
            let view = pcomposition.ok()?.clone();
            // The contract composes at one place.
            if store.composition.borrow().is_some() {
                return Ok(BOOL(0));
            }
            // SAFETY: the view is alive.
            let range = extent(&unsafe { view.GetRange() }?)?;
            store.copy.borrow_mut().compose(Some(range));
            store.composition.replace(Some(view));
            Ok(BOOL(1))
        })
    }

    fn OnUpdateComposition(
        &self,
        _: Ref<ITfCompositionView>,
        prangenew: Ref<ITfRange>,
    ) -> Result<()> {
        self.0.call(|| {
            // Null where the text within alone changed.
            if let Some(range) = prangenew.as_ref() {
                let range = extent(range)?;
                self.0.copy.borrow_mut().compose(Some(range));
            }
            Ok(())
        })
    }

    fn OnEndComposition(&self, pcomposition: Ref<ITfCompositionView>) -> Result<()> {
        let store = &*self.0;
        store.call(|| {
            if store.composition.borrow().as_ref() != pcomposition.as_ref() {
                return Ok(());
            }
            store.copy.borrow_mut().compose(None);
            let view = store.composition.take();
            drop(view);
            Ok(())
        })
    }
}

impl ITfTextEditSink_Impl for Object_Impl {
    fn OnEndEdit(
        &self,
        pic: Ref<ITfContext>,
        ecreadonly: u32,
        _: Ref<ITfEditRecord>,
    ) -> Result<()> {
        self.0.call(|| {
            let clauses = self.0.clauses(pic.ok()?, ecreadonly)?;
            self.0.copy.borrow_mut().mark(clauses);
            Ok(())
        })
    }
}

/// Where `range` lies, in units of the text.
fn extent(range: &ITfRange) -> Result<Range<usize>> {
    let range: ITfRangeACP = range.cast()?;
    let (mut start, mut length) = (0, 0);
    // SAFETY: both pointers are to locals that outlive the call.
    unsafe { range.GetExtent(&raw mut start, &raw mut length)? };
    let start = unit(start)?;
    Ok(start..start + unit(length)?)
}

/// Notes what TSF answers wrong to a notice, which changes nothing.
fn noted(result: Result<()>) {
    if let Err(error) = result {
        tracing::debug!(%error, "a notice to Windows' text services");
    }
}

fn unit(at: i32) -> Result<usize> {
    usize::try_from(at).map_err(|_| TS_E_INVALIDPOS.into())
}

fn acp(at: usize) -> i32 {
    i32::try_from(at).unwrap_or(i32::MAX)
}

fn count(units: usize) -> u32 {
    u32::try_from(units).unwrap_or(u32::MAX)
}

fn told(change: &Change) -> TS_TEXTCHANGE {
    TS_TEXTCHANGE {
        acpStart: acp(change.old.start),
        acpOldEnd: acp(change.old.end),
        acpNewEnd: acp(change.new_end),
    }
}

/// The text that TSF passes; an error where it is missing.
///
/// # Safety
///
/// Unless null, `text` holds `count` units that live and stay unchanged as long as `text` is
/// borrowed.
unsafe fn units(text: &PCWSTR, count: u32) -> Result<&[u16]> {
    match usize::try_from(count).unwrap_or(0) {
        0 => Ok(&[]),
        _ if text.is_null() => Err(E_INVALIDARG.into()),
        // SAFETY: the caller's promise.
        count => Ok(unsafe { std::slice::from_raw_parts(text.0, count) }),
    }
}

/// Writes an answer where TSF wants one.
///
/// # Safety
///
/// Unless null, `to` is valid for a write.
unsafe fn put<T: Copy>(to: *mut T, value: T) {
    if !to.is_null() {
        // SAFETY: valid by the caller's promise; nothing lies there that is dropped.
        unsafe { to.write(value) };
    }
}
