//! The input methods, by Windows' Text Services Framework (TSF): the keyboard's methods, the emoji
//! panel, dictation and the touch keyboard write in the field that the host tells
//! (`docs/adr/0387-text-input-one-contract-for-every-platform-a-composition-kept-as-its-field-is-left.md`).
//!
//! - TSF starts with the first field that takes text: a program without one pays nothing for it.
//!   Until then, a window has no input context, so that a method takes no key of the program's.
//!   TSF does not start on a thread that the program put in COM's apartment of several threads, as
//!   Windows documents it: a method then writes nowhere, and the keys come as they are.
//! - Each start of a field, and each return of the keyboard to its window, is a *document* of its
//!   own in TSF, whose text a [`Store`] answers from a copy; a method knows by it that the text is
//!   another. A document without a text holds TSF's focus where no field takes text: a method then
//!   takes no key.
//! - A secret is such a field: no method writes in it, as in Windows' own fields of a password.
//!   Told instead by an input scope that the text is a password, Microsoft's Chinese and Korean
//!   methods write nothing in it either, but stay off in the next field.
//! - TSF edits the store within any call: of the layer's to it, of Win32 that reads a message, where
//!   it gives the method its keys before the window sees them, or of another process'. The store
//!   notes it, and the run gives the host one edit for all of it ([`Run::fold_text`]): before
//!   any other input is told, so that their order holds, and before the wait ends. A turn follows
//!   each key and each edit while a field takes text, so that the store has the host's word before
//!   the method has the next key.
//! - TSF may give its focus to another document than the layer did: [`Focus`] hears it, and the run
//!   gives it back ([`Run::gather_text_focus`]).
//! - What is composed as the window loses the keyboard is written as it stands, by an edit of the
//!   layer's; what the method answers to that end reaches no one.

mod store;

use std::cell::{Cell, OnceCell, RefCell};
use std::rc::{Rc, Weak};
use std::time::Duration;

use uwui_types::time::{EventTime, Instant};
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx,
    CoUninitialize,
};
use windows::Win32::UI::TextServices::{
    CLSID_TF_CategoryMgr, CLSID_TF_DisplayAttributeMgr, CLSID_TF_ThreadMgr, ITextStoreACP,
    ITfCategoryMgr, ITfContext, ITfContextOwnerCompositionServices, ITfDisplayAttributeMgr,
    ITfDocumentMgr, ITfSource, ITfTextEditSink, ITfThreadMgr, ITfThreadMgrEventSink,
    ITfThreadMgrEventSink_Impl, TF_E_NOOBJECT, TF_POPF_ALL,
};
use windows::core::{Error, IUnknown, Interface, Ref, Result, implement};
use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::UI::Input::Ime::{IACE_DEFAULT, ImmAssociateContextEx};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::GetFocus;
use windows_sys::Win32::UI::WindowsAndMessaging::PostMessageW;

use self::store::{Looks, Object, Store};
use super::{Run, TEXT};
use crate::clock;
use crate::text::{TextField, TextPurpose, TextStart};
use crate::{Input, WindowId};

/// How long turns follow one another without an image, the keys typed waiting: no longer than what
/// a person sees as at once.
const HURRY: Duration = Duration::from_millis(50);

/// A window's field that takes text, as the host last told it.
struct Field {
    window: WindowId,
    start: TextStart,
    told: TextField,
}

/// The run's fields, and TSF.
#[derive(Default)]
pub(super) struct Texts {
    fields: RefCell<Vec<Field>>,
    last: Cell<TextStart>,
    /// None within where TSF did not start, which is not tried again.
    service: OnceCell<Option<Service>>,
    /// The field that TSF writes in: that of the window that has the keyboard.
    open: RefCell<Option<Rc<Document>>>,
    /// Whether the host takes a turn before the next message is read.
    turn: Cell<bool>,
    /// When the first turn came of those that follow one another since, input waiting behind each.
    hurried: Cell<Option<Instant>>,
}

/// COM on this thread, from its start to its end.
struct Apartment;

impl Drop for Apartment {
    fn drop(&mut self) {
        // SAFETY: made by the one `CoInitializeEx` that succeeded, on this thread, whose objects
        // of the layer's are released already.
        unsafe { CoUninitialize() };
    }
}

/// TSF on this thread.
struct Service {
    manager: ITfThreadMgr,
    client: u32,
    looks: Looks,
    /// A document without a text.
    empty: ITfDocumentMgr,
    /// Where [`Focus`] hears of TSF's focus, and its registration.
    source: ITfSource,
    cookie: u32,
    /// Dropped last.
    _apartment: Apartment,
}

impl Drop for Service {
    fn drop(&mut self) {
        // SAFETY: the objects are alive, the cookie is the one that the source gave, and the
        // manager was activated once.
        let ended = unsafe {
            let silent = self.source.UnadviseSink(self.cookie);
            self.manager.Deactivate().and(silent)
        };
        if let Err(error) = ended {
            tracing::debug!(%error, "Windows' text services did not end");
        }
    }
}

/// A field in TSF.
struct Document {
    window: WindowId,
    start: TextStart,
    store: Rc<Store>,
    manager: ITfDocumentMgr,
    context: ITfContext,
    /// Where the store hears of each edit's end, and its registration.
    source: ITfSource,
    cookie: u32,
}

impl Service {
    fn start(run: &Rc<Run>) -> Result<Self> {
        // SAFETY: no pointer is passed. The thread has a message loop, which an apartment asks.
        unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) }.ok()?;
        let apartment = Apartment;
        // SAFETY: COM is initialised on this thread, which keeps every object made here.
        unsafe {
            let manager: ITfThreadMgr =
                CoCreateInstance(&CLSID_TF_ThreadMgr, None, CLSCTX_INPROC_SERVER)?;
            let looks = Looks {
                categories: CoCreateInstance::<_, ITfCategoryMgr>(
                    &CLSID_TF_CategoryMgr,
                    None,
                    CLSCTX_INPROC_SERVER,
                )?,
                attributes: CoCreateInstance::<_, ITfDisplayAttributeMgr>(
                    &CLSID_TF_DisplayAttributeMgr,
                    None,
                    CLSCTX_INPROC_SERVER,
                )?,
            };
            let empty = manager.CreateDocumentMgr()?;
            let source: ITfSource = manager.cast()?;
            let sink: ITfThreadMgrEventSink = Focus(Rc::downgrade(run)).into();
            let cookie = source.AdviseSink(&ITfThreadMgrEventSink::IID, &sink)?;
            // Last: what fails before it leaves nothing to undo.
            let client = manager.Activate()?;
            Ok(Self {
                manager,
                client,
                looks,
                empty,
                source,
                cookie,
                _apartment: apartment,
            })
        }
    }

    /// A document of the field that `store` answers for.
    fn document(&self, window: WindowId, start: TextStart, store: Rc<Store>) -> Result<Document> {
        let object: ITextStoreACP = Object(Rc::clone(&store)).into();
        // SAFETY: every object is alive for its call, and each pointer is to a local that outlives
        // it.
        unsafe {
            let manager = self.manager.CreateDocumentMgr()?;
            let (mut context, mut edits) = (None, 0);
            let owner: IUnknown = object.cast()?;
            manager.CreateContext(self.client, 0, &owner, &raw mut context, &raw mut edits)?;
            let context = context.ok_or(Error::from_hresult(TF_E_NOOBJECT))?;
            let source: ITfSource = context.cast()?;
            let sink: ITfTextEditSink = object.cast()?;
            let cookie = source.AdviseSink(&ITfTextEditSink::IID, &sink)?;
            // Last: what fails before it leaves nothing to undo.
            manager.Push(&context)?;
            Ok(Document {
                window,
                start,
                store,
                manager,
                context,
                source,
                cookie,
            })
        }
    }

    fn focus(&self, document: &ITfDocumentMgr) {
        // SAFETY: both objects are alive for the call.
        if let Err(error) = unsafe { self.manager.SetFocus(document) } {
            tracing::debug!(%error, "Windows' text services took no focus");
        }
    }
}

impl Document {
    /// Ends what the method composes: it closes its window, and may still edit the store, which no
    /// one reads any more. Taking the document out ends it too, but not always at once: a run that
    /// ended would wait for a loop of the method's, some twice in a hundred.
    fn end_composition(&self) {
        if !self.store.composes() {
            return;
        }
        let ended = self
            .context
            .cast::<ITfContextOwnerCompositionServices>()
            // SAFETY: the context is alive; no composition named means each.
            .and_then(|services| unsafe { services.TerminateComposition(None) });
        if let Err(error) = ended {
            tracing::debug!(%error, "a composition did not end");
        }
    }

    /// Takes the document out of TSF, which has its focus elsewhere.
    fn close(&self) {
        // SAFETY: the objects are alive, and the cookie is the one that the source gave.
        let closed = unsafe {
            let silent = self.source.UnadviseSink(self.cookie);
            self.manager.Pop(TF_POPF_ALL).and(silent)
        };
        if let Err(error) = closed {
            tracing::debug!(%error, "a field's document did not close");
        }
    }
}

/// Gives the window `hwnd` back Windows' own input context, without which no method takes its keys.
fn associate(hwnd: HWND) {
    // SAFETY: a live window of this thread; no context is named.
    unsafe { ImmAssociateContextEx(hwnd, std::ptr::null_mut(), IACE_DEFAULT) };
}

impl Texts {
    fn open(&self) -> Option<Rc<Document>> {
        self.open.borrow().clone()
    }

    /// TSF, where it started.
    fn started(&self) -> Option<&Service> {
        self.service.get()?.as_ref()
    }

    fn field(&self, window: WindowId) -> Option<(TextStart, TextField)> {
        let fields = self.fields.borrow();
        let field = fields.iter().find(|field| field.window == window)?;
        Some((field.start, field.told.clone()))
    }
}

impl Run {
    /// The window `hwnd` opens: before any field takes text, or where TSF does not start, no method
    /// takes its keys.
    pub(super) fn text_window_opens(&self, hwnd: HWND) {
        if self.texts.started().is_none() {
            // SAFETY: a live window of this thread; no context is named, which takes its own.
            unsafe { ImmAssociateContextEx(hwnd, std::ptr::null_mut(), 0) };
        }
    }

    /// `field` starts to take text in `window` ([`crate::Layer::start_text`]).
    pub(super) fn start_text(
        self: &Rc<Self>,
        window: WindowId,
        field: TextField,
    ) -> Option<TextStart> {
        if field.purpose == TextPurpose::Secret {
            self.stop_text(window);
            return None;
        }
        let started = self.texts.service.get_or_init(|| {
            let service = Service::start(self)
                .inspect_err(|error| {
                    tracing::warn!(%error, "Windows' text services: an input method writes in no field");
                })
                .ok()?;
            for window in self.windows() {
                associate(window.hwnd());
            }
            Some(service)
        });
        if started.is_none() {
            return None;
        }
        let start = self.texts.last.get().next();
        self.texts.last.set(start);
        {
            let mut fields = self.texts.fields.borrow_mut();
            fields.retain(|each| each.window != window);
            fields.push(Field {
                window,
                start,
                told: field,
            });
        }
        if self.focused.get() == Some(window) {
            self.open_text(window);
        }
        Some(start)
    }

    /// The field of `window` is `field` now ([`crate::Layer::update_text`]).
    pub(super) fn update_text(self: &Rc<Self>, window: WindowId, field: TextField) {
        {
            let mut fields = self.texts.fields.borrow_mut();
            let Some(taking) = fields.iter_mut().find(|each| each.window == window) else {
                return;
            };
            taking.told.clone_from(&field);
        }
        // What TSF did meanwhile comes after the host's word.
        self.fold_text();
        if let Some(open) = self.texts.open().filter(|open| open.window == window) {
            open.store.tell(&field);
        }
    }

    /// `window` takes no more text ([`crate::Layer::stop_text`]), or goes.
    pub(super) fn stop_text(&self, window: WindowId) {
        self.texts
            .fields
            .borrow_mut()
            .retain(|each| each.window != window);
        if self.texts.open().is_some_and(|open| open.window == window) {
            self.switch_text(None);
        }
    }

    /// `window` took the keyboard: its field takes text again, from the host's last word.
    pub(super) fn open_text(self: &Rc<Self>, window: WindowId) {
        let Some(service) = self.texts.started() else {
            return;
        };
        let next = self.texts.field(window).zip(self.window(window));
        let next = next.and_then(|((start, field), of)| {
            let store = Store::new(self, of.hwnd(), &service.looks, &field);
            service
                .document(window, start, Rc::new(store))
                .inspect_err(|error| tracing::warn!(%error, "a field takes no input method"))
                .ok()
        });
        self.switch_text(next.map(Rc::new));
    }

    /// The window lost the keyboard: what the method composes in it is written as it stands.
    pub(super) fn leave_text(&self) {
        self.fold_text();
        let Some(open) = self.texts.open() else {
            return;
        };
        if let Some(edit) = open.store.leave() {
            self.give_text(&open, edit);
        }
        self.switch_text(None);
    }

    /// Leaves the field that TSF writes in for `next`, or for none.
    fn switch_text(&self, next: Option<Rc<Document>>) {
        let Some(service) = self.texts.started() else {
            return;
        };
        // Taken out first: what a method does of its end reaches no one.
        let old = self.texts.open.replace(next.clone());
        if let Some(old) = &old {
            old.end_composition();
        }
        service.focus(next.as_ref().map_or(&service.empty, |next| &next.manager));
        if let Some(old) = old {
            old.close();
        }
    }

    /// Gives the host what TSF did in the field since it was last asked, as one edit; nothing where
    /// it did nothing, or while it holds the text locked.
    pub(super) fn fold_text(&self) {
        let Some(open) = self.texts.open() else {
            return;
        };
        if let Some(edit) = open.store.fold() {
            self.give_text(&open, edit);
        }
    }

    /// Gives the host what TSF did, then tells TSF where the host's field differs.
    pub(super) fn settle_text(&self) {
        self.fold_text();
        if let Some(open) = self.texts.open() {
            open.store.bring();
        }
    }

    fn give_text(&self, open: &Document, edit: crate::TextEdit) {
        let start = open.start;
        self.push(
            open.window,
            EventTime::received(clock::now()),
            [Input::Text { start, edit }],
        );
    }

    /// Whether TSF's `focus` is not where the layer gave it, while a window of the run's has the
    /// keyboard: a dialog of Windows' own on this thread has a document of its own.
    fn text_focus_strays(&self, focus: Option<&ITfDocumentMgr>) -> bool {
        let Some(service) = self.texts.started() else {
            return false;
        };
        let window = self.focused.get().and_then(|focused| self.window(focused));
        // SAFETY: a plain read of the thread's window that has the keyboard.
        if window.is_none_or(|window| window.hwnd() != unsafe { GetFocus() }) {
            return false;
        }
        let open = self.texts.open();
        focus != Some(open.as_ref().map_or(&service.empty, |open| &open.manager))
    }

    /// Gives TSF's focus back to the field that has the keyboard, or to none, where it strayed.
    pub(super) fn gather_text_focus(&self) {
        let Some(service) = self.texts.started() else {
            return;
        };
        // SAFETY: the manager is alive.
        let focus = unsafe { service.manager.GetFocus() }.ok();
        if self.text_focus_strays(focus.as_ref()) {
            let open = self.texts.open();
            service.focus(open.as_ref().map_or(&service.empty, |open| &open.manager));
        }
    }

    /// Whether TSF writes in a field.
    pub(super) fn text_is_open(&self) -> bool {
        self.texts.open.borrow().is_some()
    }

    /// Whether the host takes its turn before another message is read: a key, a press or an edit
    /// was told while a field takes text, which the method's next edit counts on.
    pub(super) fn text_waits(&self) -> bool {
        self.texts.turn.get() && self.text_is_open()
    }

    /// `inputs` are told: whether the host must take them before the next message.
    pub(super) fn note_for_text(&self, input: &Input) {
        if matches!(
            input,
            Input::Key(_) | Input::PointerButton { .. } | Input::Text { .. }
        ) {
            self.texts.turn.set(true);
        }
    }

    /// The host takes what it was given, more input behind it or not (`waits`): whether it hurries
    /// to it ([`crate::Happened::more`]).
    pub(super) fn text_taken(&self, waits: bool) -> bool {
        let hurries = self.text_waits() && waits;
        self.texts.turn.set(false);
        if let Some(open) = self.texts.open() {
            open.store.taken();
        }
        if !hurries {
            self.texts.hurried.set(None);
            return false;
        }
        let now = clock::now();
        let first = self.texts.hurried.get().unwrap_or(now);
        self.texts.hurried.set(Some(first));
        // An image after that long, then again: the next turns hurry anew.
        let late = now.saturating_duration_since(first) >= HURRY;
        if late {
            self.texts.hurried.set(None);
        }
        !late
    }

    /// `window` moved on the screen, or its scale changed: so did its text.
    pub(super) fn text_moved(&self, window: WindowId) {
        if let Some(open) = self.texts.open().filter(|open| open.window == window) {
            open.store.moved();
        }
    }

    /// The run ends: TSF lets go of the fields before their windows go, then ends with the run.
    pub(super) fn stop_texts(&self) {
        self.texts.fields.take();
        self.switch_text(None);
    }
}

/// Hears TSF give its focus to a document. It hears by a message of its own, later than the layer,
/// that the keyboard is this thread's: it then puts its focus on a document of Windows' own, for
/// programs that know nothing of TSF, whatever it was given meanwhile. Seen where a second field
/// takes text a tenth of a second after the first one of a program: a method wrote elsewhere until
/// a third one did.
#[implement(ITfThreadMgrEventSink, Agile = false)]
struct Focus(Weak<Run>);

impl ITfThreadMgrEventSink_Impl for Focus_Impl {
    fn OnSetFocus(&self, focus: Ref<ITfDocumentMgr>, _: Ref<ITfDocumentMgr>) -> Result<()> {
        if let Some(run) = self.0.upgrade()
            && run.text_focus_strays(focus.as_ref())
        {
            // Taken back once TSF is done with this change, before the next key is read.
            // SAFETY: the run's window of messages; no pointer is passed.
            unsafe { PostMessageW(run.messages.get(), TEXT, 0, 0) };
        }
        Ok(())
    }

    fn OnInitDocumentMgr(&self, _: Ref<ITfDocumentMgr>) -> Result<()> {
        Ok(())
    }

    fn OnUninitDocumentMgr(&self, _: Ref<ITfDocumentMgr>) -> Result<()> {
        Ok(())
    }

    fn OnPushContext(&self, _: Ref<ITfContext>) -> Result<()> {
        Ok(())
    }

    fn OnPopContext(&self, _: Ref<ITfContext>) -> Result<()> {
        Ok(())
    }
}
