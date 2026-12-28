//! Windows' layer under an input method that the test plays: it edits the field of the window that
//! has the keyboard as Windows' own do, through the Text Services Framework of the window's thread,
//! and the host reads the edits as they come. It needs a desktop that no one uses meanwhile, whose
//! keyboard it takes, as CI's machines have, and a keyboard without an input method in use, which
//! would take the keys that the test presses. It runs one test at a time (`--test-threads=1`).
//!
//! The run is on the test's thread; the script of the test is on another, which gives the run's
//! turns what to do and waits for what they show. The run waits for Windows alone meanwhile, so
//! that an edit which would not end its wait is never seen. The keys are the machine's own, by
//! `SendInput`.

#![cfg(windows)]
#![allow(
    unsafe_code,
    reason = "the test's own calls of TSF's interfaces, from an input method's side"
)]

use std::cell::{Cell, RefCell};
use std::ops::Range;
use std::rc::{Rc, Weak};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Condvar, Mutex};
use std::task::Waker;
use std::time::{Duration, Instant};

use uwui_types::input::{ButtonState, Key, KeyEvent, NamedKey};
use uwui_windowing::{
    Activation, Control, Drawn, Handler, Happened, Input, Layer, Opening, Stopped, TextCause,
    TextEdit, TextField, TextPurpose, TextStart, WindowId,
};
use windows::Win32::Foundation::RECT;
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, COINIT_MULTITHREADED, CoCreateInstance,
    CoInitializeEx, CoUninitialize,
};
use windows::Win32::UI::TextServices::{
    CLSID_TF_ThreadMgr, INSERT_TEXT_AT_SELECTION_FLAGS, ITfComposition, ITfCompositionSink,
    ITfCompositionSink_Impl, ITfContext, ITfContextComposition, ITfContextView, ITfDocumentMgr,
    ITfEditRecord, ITfEditSession, ITfEditSession_Impl, ITfInsertAtSelection, ITfRange,
    ITfRangeACP, ITfSource, ITfTextEditSink, ITfTextEditSink_Impl, ITfTextLayoutSink,
    ITfTextLayoutSink_Impl, ITfThreadMgr, TF_AE_NONE, TF_DEFAULT_SELECTION, TF_ES_ASYNC,
    TF_ES_READWRITE, TF_ES_SYNC, TF_IAS_QUERYONLY, TF_SELECTION, TF_SELECTIONSTYLE, TfLayoutCode,
};
use windows::core::{BOOL, Interface, Ref, Result, implement};
use windows_sys::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::System::Threading::GetCurrentThreadId;
use windows_sys::Win32::UI::Input::Ime::ImmGetContext;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP, SendInput, VK_HOME, VK_MENU,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CWPSTRUCT, CallNextHookEx, CreateWindowExW, DestroyWindow, DispatchMessageW,
    ENDSESSION_CLOSEAPP, GetForegroundWindow, GetWindowThreadProcessId, HC_ACTION, HHOOK, MSG,
    PM_REMOVE, PeekMessageW, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER, SendMessageW,
    SetForegroundWindow, SetWindowPos, SetWindowsHookExW, UnhookWindowsHookEx, WH_CALLWNDPROC,
    WH_GETMESSAGE, WINDOWS_HOOK_ID, WM_ENDSESSION, WM_KEYDOWN, WM_NULL, WS_OVERLAPPEDWINDOW,
    WS_VISIBLE,
};

/// How long the script waits for what a turn must show.
const LIMIT: Duration = Duration::from_secs(20);

/// The box that the host tells at first.
const AREA: [f32; 4] = [20.0, 30.0, 2.0, 16.0];

/// The host's one field, as a turn leaves it.
#[derive(Clone, Default)]
struct Field {
    text: String,
    /// The selection, in bytes: its anchor and its caret.
    anchor: usize,
    focus: usize,
    composing: String,
    marked: Option<Range<usize>>,
    purpose: TextPurpose,
    area: [f32; 4],
}

impl Field {
    /// `text`, whose caret is where it holds `|`.
    fn new(text: &str) -> Self {
        let caret = text.find('|').expect("a caret");
        Self {
            text: text.replace('|', ""),
            anchor: caret,
            focus: caret,
            area: AREA,
            ..Self::default()
        }
    }

    /// Its text, its caret as `|`, and what is composed there between brackets.
    fn shown(&self) -> String {
        let (before, after) = self.text.split_at(self.focus);
        let composing = match self.composing.as_str() {
            "" => String::new(),
            composing => format!("[{composing}]"),
        };
        format!("{before}{composing}|{after}")
    }

    fn told(&self) -> TextField {
        let mut told = TextField::default();
        told.purpose = self.purpose;
        if self.purpose != TextPurpose::Secret {
            told.text.clone_from(&self.text);
        }
        told.anchor = self.anchor;
        told.focus = self.focus;
        told.area = self.area;
        told
    }

    /// A character of the keyboard's, written at the caret.
    fn write(&mut self, text: &str) {
        self.text.insert_str(self.focus, text);
        self.focus += text.len();
        self.anchor = self.focus;
    }

    /// The edit made as the contract says ([`TextEdit`]).
    fn edit(&mut self, edit: &TextEdit) {
        let selected = self.anchor.min(self.focus)..self.anchor.max(self.focus);
        let writes = !edit.commit.is_empty() || !edit.composing.is_empty();
        let end = if edit.delete_selection || writes {
            self.text.replace_range(selected.clone(), "");
            selected.start
        } else {
            selected.end
        };
        let after = end..end + edit.delete_after;
        self.text.replace_range(after, &edit.write_after);
        let start = selected.start - edit.delete_before;
        self.text.replace_range(start..selected.start, "");
        self.text.insert_str(start, &edit.commit);
        self.focus = start + edit.commit.len();
        self.anchor = self.focus;
        self.composing.clone_from(&edit.composing);
        self.marked.clone_from(&edit.marked);
    }
}

/// What the turns showed, which the script reads.
#[derive(Clone, Default)]
struct Seen {
    field: Field,
    /// The edits of the field's present start, and those of another.
    edits: Vec<TextEdit>,
    late: Vec<TextEdit>,
    /// The first window's words on its focus, each with how many edits came before it.
    focus: Vec<(bool, usize)>,
    turns: usize,
    /// How many turns were told that more input waits, and whether the last was.
    hurried: usize,
    hurries: bool,
}

type Task = Box<dyn FnOnce(&mut Host, &mut Layer<'_>) + Send>;

struct Host {
    seen: Seen,
    start: Option<TextStart>,
    method: Option<Rc<Method>>,
    tasks: Receiver<Task>,
    shared: Arc<(Mutex<Seen>, Condvar)>,
    opened: Option<Sender<Waker>>,
}

impl Handler for Host {
    fn opened(
        &mut self,
        layer: &mut Layer<'_>,
        window: WindowId,
        _: Drawn,
    ) -> std::result::Result<(), Stopped> {
        layer.activate(window, Activation::Front);
        if let Some(opened) = self.opened.take() {
            let _ = opened.send(layer.waker());
        }
        Ok(())
    }

    fn turn(&mut self, layer: &mut Layer<'_>, happened: Happened) -> Control {
        self.seen.turns += 1;
        self.seen.hurried += usize::from(happened.more);
        self.seen.hurries = happened.more;
        let mut cause = None;
        for (_, window, input) in happened.inputs {
            match input {
                Input::Text { start, edit } if Some(start) == self.start => {
                    self.seen.field.edit(&edit);
                    self.seen.edits.push(edit);
                    cause = cause.or(Some(TextCause::InputMethod));
                }
                Input::Text { edit, .. } => self.seen.late.push(edit),
                Input::Focus(focused) if window == WindowId::FIRST => {
                    self.seen.focus.push((focused, self.seen.edits.len()));
                }
                Input::Key(KeyEvent {
                    state: ButtonState::Pressed,
                    text: Some(text),
                    ..
                }) => {
                    self.seen.field.write(&text);
                    cause = Some(TextCause::Other);
                }
                Input::Key(KeyEvent {
                    state: ButtonState::Pressed,
                    logical: Key::Named(NamedKey::Home),
                    ..
                }) => {
                    (self.seen.field.anchor, self.seen.field.focus) = (0, 0);
                    cause = Some(TextCause::Other);
                }
                _ => {}
            }
        }
        if let Some(cause) = cause {
            layer.update_text(WindowId::FIRST, self.seen.field.told(), cause);
        }
        let mut ends = false;
        loop {
            match self.tasks.try_recv() {
                Ok(task) => task(self, layer),
                Err(mpsc::TryRecvError::Empty) => break,
                Err(mpsc::TryRecvError::Disconnected) => {
                    ends = true;
                    break;
                }
            }
        }
        *self.shared.0.lock().expect("the script reads it") = self.seen.clone();
        self.shared.1.notify_all();
        if ends {
            return Control::Exit;
        }
        Control::Wait(None)
    }

    fn closing(&mut self, _: WindowId) {}

    fn session_ends(&mut self) -> i32 {
        0
    }
}

impl Host {
    fn method(&mut self) -> Rc<Method> {
        Rc::clone(self.method.get_or_insert_with(Method::new))
    }
}

/// The run, as the script drives it.
struct Stage {
    tasks: Option<Sender<Task>>,
    waker: Waker,
    shared: Arc<(Mutex<Seen>, Condvar)>,
}

impl Drop for Stage {
    fn drop(&mut self) {
        self.tasks = None;
        self.waker.wake_by_ref();
    }
}

impl Stage {
    /// Does `task` within a turn, and gives its answer.
    fn give<R: Send + 'static>(
        &self,
        task: impl FnOnce(&mut Host, &mut Layer<'_>) -> R + Send + 'static,
    ) -> R {
        let (send, answer) = mpsc::channel();
        let task: Task = Box::new(move |host, layer| {
            let _ = send.send(task(host, layer));
        });
        let tasks = self.tasks.as_ref().expect("the stage lives");
        tasks.send(task).expect("the run lives");
        self.waker.wake_by_ref();
        answer.recv_timeout(LIMIT).expect("the run takes the task")
    }

    /// Has the method do `work` within a turn.
    fn method<R: Send + 'static>(
        &self,
        work: impl FnOnce(&Rc<Method>) -> Result<R> + Send + 'static,
    ) -> R {
        self.give(|host, _| work(&host.method()))
            .expect("TSF does what the method asks")
    }

    /// Waits for a turn that shows `done`, without a word to the run.
    fn until(&self, what: &str, done: impl Fn(&Seen) -> bool) -> Seen {
        let seen = self.shared.0.lock().expect("the turns write it");
        let (seen, wait) = self
            .shared
            .1
            .wait_timeout_while(seen, LIMIT, |seen| !done(seen))
            .expect("the turns write it");
        assert!(
            !wait.timed_out(),
            "{what}: not within {LIMIT:?}; the field is {:?}, the focus {:?}, and a window of {} is in \
             front",
            seen.field.shown(),
            seen.focus,
            if in_front() {
                "the test's"
            } else {
                "another program's"
            },
        );
        seen.clone()
    }

    /// Whether the method's list is open.
    fn lists(&self) -> bool {
        self.give(|host, _| host.method().list.get())
    }

    /// Has the method compose, then open its list, within whose loop the run is from then on.
    fn open_list(&self) {
        self.give(|host, _| host.method().take_keys());
        press("GH");
        self.shows("[g]|");
        let limit = Instant::now() + LIMIT;
        while !self.lists() {
            assert!(Instant::now() < limit, "the method's list is not open");
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    fn shows(&self, shown: &str) -> Seen {
        self.until(shown, |seen| seen.field.shown() == shown)
    }

    /// Waits for the first window to have the machine's keyboard, which Windows refuses at times to
    /// a program that the person did not use last, unless Alt was just pressed.
    fn take_front(&self) {
        let limit = Instant::now() + LIMIT;
        while !in_front() {
            assert!(Instant::now() < limit, "the window is not in front");
            tap(&[VK_MENU]);
            self.give(|_, layer| layer.activate(WindowId::FIRST, Activation::Front));
            std::thread::sleep(Duration::from_millis(50));
        }
        self.until("the window has the keyboard", |seen| {
            seen.focus.last().is_some_and(|(focused, _)| *focused)
        });
    }

    /// Starts `field` in the first window.
    fn start(&self, field: Field) {
        self.give(move |host, layer| {
            host.start = layer.start_text(WindowId::FIRST, field.told());
            host.seen.field = field;
            host.seen.edits.clear();
            assert!(host.start.is_some(), "TSF starts");
        });
    }

    /// The program's own word on its field.
    fn change(&self, change: impl FnOnce(&mut Field) + Send + 'static) {
        self.give(|host, layer| {
            change(&mut host.seen.field);
            let told = host.seen.field.told();
            layer.update_text(WindowId::FIRST, told, TextCause::Other);
        });
    }
}

/// Runs a window whose first field is `field`, and `script` beside it once it has the keyboard.
fn play(field: Field, script: impl FnOnce(&Stage) + Send + 'static) {
    play_from(Some(field), script);
}

/// Runs a window, `field` started in it if there is one, and `script` beside it.
fn play_from(field: Option<Field>, script: impl FnOnce(&Stage) + Send + 'static) {
    let (tasks, receive) = mpsc::channel();
    let (opened, open) = mpsc::channel();
    let shared = Arc::<(Mutex<Seen>, Condvar)>::default();
    let host = Host {
        seen: Seen::default(),
        start: None,
        method: None,
        tasks: receive,
        shared: Arc::clone(&shared),
        opened: Some(opened),
    };
    let script = std::thread::spawn(move || {
        let stage = Stage {
            tasks: Some(tasks),
            waker: open.recv_timeout(LIMIT).expect("the window opens"),
            shared,
        };
        stage.take_front();
        if let Some(field) = field {
            stage.start(field);
        }
        script(&stage);
    });
    let (_, ran) = uwui_windowing::run(opening("tsf"), host);
    ran.expect("the window opens");
    if let Err(panic) = script.join() {
        std::panic::resume_unwind(panic);
    }
}

/// Whether the window that has the machine's keyboard is of this process.
fn in_front() -> bool {
    let mut process = 0;
    // SAFETY: a plain read of the system's foreground window, whose process is written to a local.
    unsafe { GetWindowThreadProcessId(GetForegroundWindow(), &raw mut process) };
    process == std::process::id()
}

fn opening(title: &str) -> Opening {
    Opening {
        title: title.to_owned(),
        app_id: "uwui-windowing-tests".to_owned(),
        size: [320, 200],
        min_size: None,
        fullscreen: false,
        bar: 0,
    }
}

/// An input method on the windows' thread, which writes in the document that TSF has in focus.
struct Method {
    manager: ITfThreadMgr,
    client: u32,
    composition: RefCell<Option<ITfComposition>>,
    /// How many of its compositions the program ended.
    terminated: Cell<usize>,
    /// How many times it was told that the text moved.
    moved: Rc<Cell<usize>>,
    /// Whether its list is open, during which it reads the thread's messages itself.
    list: Cell<bool>,
    hook: Cell<HHOOK>,
    /// The document in focus as it was last looked at, and its text.
    document: RefCell<Option<(ITfDocumentMgr, ITfContext)>>,
    /// A place of the text that it keeps, which TSF moves with the text.
    kept: RefCell<Option<ITfRangeACP>>,
    /// The text that it composes in.
    within: RefCell<Option<ITfContext>>,
    /// How many times it was told that the selection moved.
    selected: Rc<Cell<usize>>,
    /// How many of its compositions ended once their document had lost TSF's focus.
    late: Cell<usize>,
    /// Dropped last: it outlives the run, whose end is the end of the layer's own.
    _apartment: Apartment,
}

/// The method's own hold on COM, on this thread.
struct Apartment;

impl Apartment {
    fn new() -> Self {
        // SAFETY: no pointer is passed.
        unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) }
            .ok()
            .expect("the thread's apartment, as the layer has it");
        Self
    }
}

impl Drop for Apartment {
    fn drop(&mut self) {
        // SAFETY: made by a `CoInitializeEx` that succeeded, on this thread; the method's objects
        // are released already.
        unsafe { CoUninitialize() };
    }
}

impl Method {
    fn new() -> Rc<Self> {
        let apartment = Apartment::new();
        // SAFETY: COM is initialised on this thread, whose thread manager this gives again.
        let manager: ITfThreadMgr =
            unsafe { CoCreateInstance(&CLSID_TF_ThreadMgr, None, CLSCTX_INPROC_SERVER) }
                .expect("the thread's manager");
        // SAFETY: the manager is alive.
        let client = unsafe { manager.Activate() }.expect("the manager is active");
        Rc::new(Self {
            manager,
            client,
            composition: RefCell::default(),
            terminated: Cell::new(0),
            moved: Rc::default(),
            list: Cell::new(false),
            hook: Cell::new(std::ptr::null_mut()),
            document: RefCell::default(),
            kept: RefCell::default(),
            within: RefCell::default(),
            selected: Rc::default(),
            late: Cell::new(0),
            _apartment: apartment,
        })
    }

    /// Takes the thread's keys from now on, before the window sees them: a letter is composed after
    /// the others, H opens its list, and another key ends what it composes, then goes on.
    fn take_keys(self: &Rc<Self>) {
        self.hear(WH_GETMESSAGE, keys);
    }

    /// Writes an "x" from now on at each message without a meaning that is sent to the thread: an
    /// edit within a call that no message posted tells of, as those of another process are, the
    /// emoji panel's among them.
    fn take_calls(self: &Rc<Self>) {
        self.hear(WH_CALLWNDPROC, calls);
    }

    fn hear(
        self: &Rc<Self>,
        what: WINDOWS_HOOK_ID,
        by: unsafe extern "system" fn(i32, WPARAM, LPARAM) -> LRESULT,
    ) {
        PLAYED.set(Rc::downgrade(self));
        // SAFETY: a hook of this thread's alone, on a function that lives as long as the program.
        let hook = unsafe {
            SetWindowsHookExW(what, Some(by), std::ptr::null_mut(), GetCurrentThreadId())
        };
        assert!(!hook.is_null(), "it hears the thread's messages");
        self.hook.set(hook);
    }

    /// Whether it takes `key`, by Windows' number of it.
    fn takes(self: &Rc<Self>, key: WPARAM) -> Result<bool> {
        let letter = u8::try_from(key).ok().filter(u8::is_ascii_uppercase);
        let composes = self.composition.borrow().is_some();
        let mut text = if composes {
            self.composed()?
        } else {
            String::new()
        };
        match letter {
            Some(b'H') => self.open_list(),
            Some(letter) => {
                text.push(char::from(letter.to_ascii_lowercase()));
                let end = i32::try_from(text.len()).expect("a short text");
                self.compose(&text, end..end)?;
            }
            None if composes => self.accept(&text)?,
            None => {}
        }
        Ok(letter.is_some())
    }

    /// Opens its list, and reads the messages itself until it closes, as Microsoft's Korean method
    /// does.
    fn open_list(&self) {
        self.list.set(true);
        // Past what the script waits for: a test that fails ends.
        let limit = Instant::now() + 2 * LIMIT;
        while self.list.get() && Instant::now() < limit {
            let mut message = MSG::default();
            // SAFETY: a message of the method's own, read then handed to its window.
            unsafe {
                if PeekMessageW(&raw mut message, std::ptr::null_mut(), 0, 0, PM_REMOVE) == 0 {
                    std::thread::sleep(Duration::from_millis(1));
                } else {
                    DispatchMessageW(&raw const message);
                }
            }
        }
    }

    fn context(&self) -> Result<ITfContext> {
        // SAFETY: the manager is alive.
        unsafe { self.manager.GetFocus()?.GetTop() }
    }

    /// Runs `work` in an edit session on the document in focus: the method's one way to its text.
    fn edit<R: 'static>(
        &self,
        work: impl FnOnce(&ITfContext, u32) -> Result<R> + 'static,
    ) -> Result<R> {
        let context = self.context()?;
        let answer = Rc::new(RefCell::new(None));
        let session: ITfEditSession = {
            let (context, answer) = (context.clone(), Rc::clone(&answer));
            let work = move |cookie| {
                *answer.borrow_mut() = Some(work(&context, cookie));
            };
            Session(RefCell::new(Some(Box::new(work)))).into()
        };
        // SAFETY: the context and the session are alive for the call, which runs it within.
        unsafe { context.RequestEditSession(self.client, &session, TF_ES_SYNC | TF_ES_READWRITE)? }
            .ok()?;
        let answer = answer.take();
        answer.expect("a synchronous session ran")
    }

    /// Composes `text`, in place of what is composed or of the selection, its caret or its clause
    /// at `marked`, in units of it.
    fn compose(self: &Rc<Self>, text: &str, marked: Range<i32>) -> Result<()> {
        let text = wide(text);
        let known = self.composition.borrow().clone();
        let sink: ITfCompositionSink = Terminated(Rc::downgrade(self)).into();
        let composition = self.edit(move |context, cookie| {
            // SAFETY: every object is alive for its call, within the session that `cookie` names.
            unsafe {
                let composition = match known {
                    Some(composition) => composition,
                    None => {
                        let at: ITfInsertAtSelection = context.cast()?;
                        let at = at.InsertTextAtSelection(cookie, TF_IAS_QUERYONLY, &[])?;
                        let context: ITfContextComposition = context.cast()?;
                        context.StartComposition(cookie, &at, &sink)?
                    }
                };
                let range = composition.GetRange()?;
                range.SetText(cookie, 0, &text)?;
                select(context, cookie, &part(&range, &marked)?)?;
                Ok(composition)
            }
        })?;
        self.composition.replace(Some(composition));
        self.within.replace(Some(self.context()?));
        Ok(())
    }

    /// Writes `text` in place of what is composed, and ends the composition.
    fn accept(&self, text: &str) -> Result<()> {
        let text = wide(text);
        let composition = self.composition.take().expect("it composes");
        self.edit(move |context, cookie| {
            // SAFETY: as in `compose`.
            unsafe {
                let range = composition.GetRange()?;
                range.SetText(cookie, 0, &text)?;
                let end = i32::try_from(text.len()).expect("a short text");
                select(context, cookie, &part(&range, &(end..end))?)?;
                composition.EndComposition(cookie)
            }
        })
    }

    /// Leaves the first `units` of what it composes as written, and composes the rest.
    fn accept_start(&self, units: i32) -> Result<()> {
        let composition = self.composition.borrow().clone().expect("it composes");
        self.edit(move |_, cookie| {
            // SAFETY: as in `compose`.
            unsafe {
                let range = composition.GetRange()?;
                composition.ShiftStart(cookie, &part(&range, &(units..units))?)
            }
        })
    }

    /// Writes `text` in place of the selection, without a composition, as the emoji panel does.
    fn insert(&self, text: &str) -> Result<()> {
        let text = wide(text);
        self.edit(move |context, cookie| {
            // SAFETY: as in `compose`.
            unsafe {
                let at: ITfInsertAtSelection = context.cast()?;
                at.InsertTextAtSelection(cookie, INSERT_TEXT_AT_SELECTION_FLAGS(0), &text)?;
            }
            Ok(())
        })
    }

    /// Writes `text` in place of the units `at`, wherever the caret is, as a touch keyboard that
    /// corrects a word.
    fn replace(&self, at: Range<i32>, text: &str) -> Result<()> {
        let text = wide(text);
        self.edit(move |context, cookie| {
            // SAFETY: as in `compose`.
            unsafe {
                let range: ITfRangeACP = context.GetStart(cookie)?.cast()?;
                range.SetExtent(at.start, at.end - at.start)?;
                range.SetText(cookie, 0, &text)
            }
        })
    }

    /// The text that it composes.
    fn composed(&self) -> Result<String> {
        let composition = self.composition.borrow().clone().expect("it composes");
        self.edit(move |_, cookie| {
            let (mut text, mut count) = ([0; 64], 0);
            // SAFETY: as in `compose`, every pointer to a local that outlives its call.
            unsafe {
                let range = composition.GetRange()?;
                range.GetText(cookie, 0, &mut text, &raw mut count)?;
            }
            let count = usize::try_from(count).expect("a small count");
            Ok(String::from_utf16_lossy(&text[..count]))
        })
    }

    /// The document's text, and its selection in units.
    fn read(&self) -> Result<(String, Range<i32>)> {
        self.edit(|context, cookie| {
            // SAFETY: as in `compose`, every pointer to a local that outlives its call.
            unsafe {
                let range: ITfRangeACP = context.GetStart(cookie)?.cast()?;
                range.SetExtent(0, i32::MAX / 2)?;
                let (mut text, mut count) = ([0; 4096], 0);
                range.GetText(cookie, 0, &mut text, &raw mut count)?;
                let count = usize::try_from(count).expect("a small count");
                Ok((
                    String::from_utf16_lossy(&text[..count]),
                    selected(context, cookie)?,
                ))
            }
        })
    }

    /// Keeps the units `at` of the text, wherever they go.
    fn keep(&self, at: Range<i32>) -> Result<()> {
        let kept = self.edit(move |context, cookie| {
            // SAFETY: as in `compose`.
            unsafe {
                let range: ITfRangeACP = context.GetStart(cookie)?.cast()?;
                range.SetExtent(at.start, at.end - at.start)?;
                Ok(range)
            }
        })?;
        self.kept.replace(Some(kept));
        Ok(())
    }

    /// Where the units kept are now.
    fn kept(&self) -> Result<Range<i32>> {
        let range = self.kept.borrow().clone().expect("a place is kept");
        self.edit(move |_, _| {
            let (mut start, mut length) = (0, 0);
            // SAFETY: the range is alive, and both pointers are to locals.
            unsafe { range.GetExtent(&raw mut start, &raw mut length)? };
            Ok(start..start + length)
        })
    }

    /// Where the text is on the screen, or why it is unknown.
    fn place(&self) -> Result<RECT> {
        self.edit(|context, cookie| {
            // SAFETY: as in `read`.
            unsafe {
                let view: ITfContextView = context.GetActiveView()?;
                let (mut place, mut clipped) = (RECT::default(), BOOL(0));
                let range = context.GetStart(cookie)?;
                view.GetTextExt(cookie, &range, &raw mut place, &raw mut clipped)?;
                Ok(place)
            }
        })
    }

    /// Has TSF count each time that the text moves, and that the selection does, from now on.
    fn watch(&self) -> Result<()> {
        let source: ITfSource = self.context()?.cast()?;
        let moved: ITfTextLayoutSink = Moved(Rc::clone(&self.moved)).into();
        let selected: ITfTextEditSink = Selected(Rc::clone(&self.selected)).into();
        // SAFETY: the objects are alive for the calls; the context's end ends the notices.
        unsafe {
            source.AdviseSink(&ITfTextLayoutSink::IID, &moved)?;
            source.AdviseSink(&ITfTextEditSink::IID, &selected)?;
        }
        Ok(())
    }

    /// Whether the document looked at before has its text still; looks at the one in focus.
    fn look(&self) -> Result<bool> {
        // SAFETY: the objects are alive.
        unsafe {
            let document = self.manager.GetFocus()?;
            let text = document.GetTop()?;
            let before = self.document.replace(Some((document, text)));
            Ok(before.is_some_and(|(document, text)| document.GetTop() == Ok(text)))
        }
    }
}

impl Drop for Method {
    fn drop(&mut self) {
        // SAFETY: activated once by `new`; the hook is `take_keys`' one, or none.
        unsafe {
            if !self.hook.get().is_null() {
                UnhookWindowsHookEx(self.hook.get());
            }
            let _ = self.manager.Deactivate();
        }
    }
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().collect()
}

/// The units `of` a range.
fn part(range: &ITfRange, of: &Range<i32>) -> Result<ITfRange> {
    // SAFETY: the range is alive, and both pointers are to locals.
    unsafe {
        let part: ITfRangeACP = range.Clone()?.cast()?;
        let (mut start, mut length) = (0, 0);
        part.GetExtent(&raw mut start, &raw mut length)?;
        part.SetExtent(start + of.start, of.end - of.start)?;
        part.cast()
    }
}

fn select(context: &ITfContext, cookie: u32, range: &ITfRange) -> Result<()> {
    let mut selection = [TF_SELECTION {
        range: std::mem::ManuallyDrop::new(Some(range.clone())),
        style: TF_SELECTIONSTYLE {
            ase: TF_AE_NONE,
            fInterimChar: BOOL(0),
        },
    }];
    // SAFETY: every object is alive, TSF refuses a cookie that is not its session's, and the
    // selection outlives the call, then is dropped once.
    unsafe {
        let selected = context.SetSelection(cookie, &selection);
        std::mem::ManuallyDrop::drop(&mut selection[0].range);
        selected
    }
}

type Work = Box<dyn FnOnce(u32)>;

#[implement(ITfEditSession, Agile = false)]
struct Session(RefCell<Option<Work>>);

impl ITfEditSession_Impl for Session_Impl {
    fn DoEditSession(&self, cookie: u32) -> Result<()> {
        let work = self.0.take();
        work.expect("run once")(cookie);
        Ok(())
    }
}

#[implement(ITfCompositionSink, Agile = false)]
struct Terminated(Weak<Method>);

impl ITfCompositionSink_Impl for Terminated_Impl {
    fn OnCompositionTerminated(&self, _: u32, _: Ref<ITfComposition>) -> Result<()> {
        if let Some(method) = self.0.upgrade() {
            method.terminated.set(method.terminated.get() + 1);
            let late = method.context().ok() != method.within.take();
            method.late.set(method.late.get() + usize::from(late));
            method.list.set(false);
            let composition = method.composition.take();
            drop(composition);
        }
        Ok(())
    }
}

thread_local! {
    /// The method that hears the thread's messages.
    static PLAYED: RefCell<Weak<Method>> = const { RefCell::new(Weak::new()) };
}

/// Sees each message that the thread reads, within the call that reads it: where TSF gives a method
/// its keys too, which it does for those alone that are installed on the machine.
unsafe extern "system" fn keys(code: i32, removed: WPARAM, message: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 && removed == PM_REMOVE as WPARAM {
        // SAFETY: Windows gives the hook the message being read, which it may change.
        let message = unsafe { &mut *(message as *mut MSG) };
        let method = PLAYED.with_borrow(Weak::upgrade);
        if let Some(method) = method.filter(|_| message.message == WM_KEYDOWN)
            && method
                .takes(message.wParam)
                .expect("TSF takes the key's edit")
        {
            message.message = WM_NULL;
        }
    }
    // SAFETY: the hook's own parameters, handed on.
    unsafe { CallNextHookEx(std::ptr::null_mut(), code, removed, message) }
}

/// Sees each message sent to a window of the thread, before its procedure.
unsafe extern "system" fn calls(code: i32, own: WPARAM, call: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 {
        // SAFETY: Windows gives the hook the message being sent.
        let message = unsafe { (*(call as *const CWPSTRUCT)).message };
        let method = PLAYED.with_borrow(Weak::upgrade);
        if let Some(method) = method.filter(|_| message == WM_NULL) {
            method.insert("x").expect("TSF takes the edit");
        }
    }
    // SAFETY: the hook's own parameters, handed on.
    unsafe { CallNextHookEx(std::ptr::null_mut(), code, own, call) }
}

/// Presses the keys of `text`, digits and capital letters, all in one call.
fn press(text: &str) {
    let keys = text.chars().map(|key| u16::try_from(u32::from(key)));
    tap(&keys.map(|key| key.expect("a key")).collect::<Vec<_>>());
}

/// Presses `keys`, by Windows' numbers of them, all in one call.
fn tap(keys: &[u16]) {
    let key = |key: u16, up: bool| INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: key,
                wScan: 0,
                dwFlags: if up { KEYEVENTF_KEYUP } else { 0 },
                time: 0,
                dwExtraInfo: 0,
            },
        },
    };
    let keys: Vec<INPUT> = keys
        .iter()
        .flat_map(|&each| [key(each, false), key(each, true)])
        .collect();
    let count = u32::try_from(keys.len()).expect("a few keys");
    let size = i32::try_from(size_of::<INPUT>()).expect("a small size");
    // SAFETY: `count` keys of `size` bytes each, alive for the call.
    let sent = unsafe { SendInput(count, keys.as_ptr(), size) };
    assert_eq!(sent, count, "the desktop takes the keys");
}

#[implement(ITfTextLayoutSink, Agile = false)]
struct Moved(Rc<Cell<usize>>);

impl ITfTextLayoutSink_Impl for Moved_Impl {
    fn OnLayoutChange(
        &self,
        _: Ref<ITfContext>,
        _: TfLayoutCode,
        _: Ref<ITfContextView>,
    ) -> Result<()> {
        self.0.set(self.0.get() + 1);
        Ok(())
    }
}

#[implement(ITfTextEditSink, Agile = false)]
struct Selected(Rc<Cell<usize>>);

impl ITfTextEditSink_Impl for Selected_Impl {
    fn OnEndEdit(&self, _: Ref<ITfContext>, _: u32, record: Ref<ITfEditRecord>) -> Result<()> {
        // SAFETY: the record is alive.
        let selected = unsafe { record.ok()?.GetSelectionStatus()? };
        self.0.set(self.0.get() + usize::from(selected.as_bool()));
        Ok(())
    }
}

/// After how many notices a method that insists gives up, so that a test which fails ends.
const PATIENCE: usize = 10_000;

thread_local! {
    /// How many times a method answered a notice, on this thread.
    static ASKED: Cell<usize> = const { Cell::new(0) };
}

/// Asks TSF for `work` later, as it can: within a notice, a method may have nothing now.
fn later(client: u32, context: &ITfContext, work: Work) -> Result<()> {
    let session: ITfEditSession = Session(RefCell::new(Some(work))).into();
    // SAFETY: the context and the session are alive for the call.
    unsafe { context.RequestEditSession(client, &session, TF_ES_ASYNC | TF_ES_READWRITE)? }.ok()
}

/// The selection, in units, as the session or the notice that `cookie` names reads it.
fn selected(context: &ITfContext, cookie: u32) -> Result<Range<i32>> {
    let mut selection = [TF_SELECTION::default()];
    let (mut fetched, mut start, mut length) = (0, 0, 0);
    // SAFETY: the context is alive, and every pointer is to a local that outlives its call.
    unsafe {
        context.GetSelection(
            cookie,
            TF_DEFAULT_SELECTION,
            &mut selection,
            &raw mut fetched,
        )?;
        let [selection] = selection;
        let range = std::mem::ManuallyDrop::into_inner(selection.range);
        let range: ITfRangeACP = range.expect("a selection").cast()?;
        range.GetExtent(&raw mut start, &raw mut length)?;
    }
    Ok(start..start + length)
}

fn put_at_start(context: &ITfContext, cookie: u32) -> Result<()> {
    // SAFETY: the context is alive, within the session that `cookie` names.
    let start = unsafe { context.GetStart(cookie)? };
    select(context, cookie, &start)
}

/// A method that wants its caret at the text's start, and puts it there again each time that it
/// is told it elsewhere.
#[implement(ITfTextEditSink, Agile = false)]
struct Insists(u32);

impl ITfTextEditSink_Impl for Insists_Impl {
    fn OnEndEdit(
        &self,
        context: Ref<ITfContext>,
        cookie: u32,
        _: Ref<ITfEditRecord>,
    ) -> Result<()> {
        let context = context.ok()?;
        if ASKED.get() < PATIENCE && selected(context, cookie)?.end != 0 {
            ASKED.set(ASKED.get() + 1);
            let again = context.clone();
            let work = Box::new(move |cookie| {
                let _ = put_at_start(&again, cookie);
            });
            later(self.0, context, work)?;
        }
        Ok(())
    }
}

/// A method that writes an exclamation mark after the program's first change that it hears of.
#[implement(ITfTextEditSink, Agile = false)]
struct Answers(u32);

impl ITfTextEditSink_Impl for Answers_Impl {
    fn OnEndEdit(&self, context: Ref<ITfContext>, _: u32, _: Ref<ITfEditRecord>) -> Result<()> {
        if ASKED.replace(1) == 0 {
            let context = context.ok()?;
            let again = context.clone();
            let work = Box::new(move |cookie| {
                // SAFETY: the context is alive, within the session that `cookie` names.
                let _ = again.cast::<ITfInsertAtSelection>().and_then(|at| unsafe {
                    let none = INSERT_TEXT_AT_SELECTION_FLAGS(0);
                    at.InsertTextAtSelection(cookie, none, &wide("!"))
                });
            });
            later(self.0, context, work)?;
        }
        Ok(())
    }
}

fn hear(method: &Method, sink: &ITfTextEditSink) -> Result<()> {
    let source: ITfSource = method.context()?.cast()?;
    // SAFETY: the objects are alive for the call; the context's end ends the notices.
    unsafe { source.AdviseSink(&ITfTextEditSink::IID, sink)? };
    Ok(())
}

#[test]
fn a_method_composes_in_the_text_then_writes() {
    play(Field::new("a😀b|c"), |stage| {
        let read = stage.method(|method| method.read());
        assert_eq!(read, ("a😀bc".to_owned(), 4..4), "in units of UTF-16");
        stage.method(|method| method.compose("にほ", 1..1));
        let seen = stage.shows("a😀b[にほ]|c");
        assert_eq!(seen.field.marked, Some(3..3), "the caret within, in bytes");
        stage.method(|method| method.compose("日本", 0..2));
        assert_eq!(stage.shows("a😀b[日本]|c").field.marked, Some(0..6));
        stage.method(|method| method.accept_start(1));
        stage.shows("a😀b日[本]|c");
        stage.method(|method| method.accept("本"));
        let seen = stage.shows("a😀b日本|c");
        assert_eq!(seen.edits.len(), 4, "an edit each time");
        // The host's word came back: the method reads what it wrote.
        let read = stage.method(|method| method.read());
        assert_eq!(read, ("a😀b日本c".to_owned(), 6..6));
        stage.method(|method| method.insert("🎉"));
        let seen = stage.shows("a😀b日本🎉|c");
        assert!(seen.late.is_empty());
        // What the host writes moves the places that the method keeps.
        stage.method(|method| method.keep(1..3));
        stage.change(|field| {
            field.text.insert_str(0, "zz");
            (field.anchor, field.focus) = (0, 0);
        });
        assert_eq!(stage.method(|method| method.kept()), 3..5);
        // The host moves its caret alone, which the method hears of.
        let selected = stage.method(|method| {
            method.watch()?;
            Ok(method.selected.get())
        });
        stage.change(|field| (field.anchor, field.focus) = (2, 2));
        let read = stage.method(move |method| Ok((method.selected.get(), method.read()?.1)));
        assert!(
            read.0 > selected && read.1 == (2..2),
            "{selected}, then {read:?}"
        );
        // Whether a text written beside what is composed joins it is TSF's to say.
        stage.method(|method| method.compose("か", 1..1));
        for (at, text) in [(2, "x"), (3, "y"), (4, "w"), (5, "t")] {
            stage.method(move |method| method.replace(at..at, text));
            let seen = stage.until(text, |seen| {
                seen.field.text.contains(text) || seen.field.composing.contains(text)
            });
            let composed = stage.method(|method| method.composed());
            assert_eq!(seen.field.composing, composed);
        }
    });
}

#[test]
fn a_field_has_the_method_again_once_tsf_gives_its_focus_away() {
    play(Field::new("|"), |stage| {
        for text in ["x|", "xx|"] {
            stage.method(|method| {
                // SAFETY: the manager is alive, as the document is until TSF lets go of it.
                unsafe {
                    let other = method.manager.CreateDocumentMgr()?;
                    method.manager.SetFocus(&other)
                }
            });
            let limit = Instant::now() + LIMIT;
            while stage.method(|method| Ok(method.read().is_err())) {
                assert!(Instant::now() < limit, "the focus is not taken back");
                std::thread::sleep(Duration::from_millis(10));
            }
            stage.method(|method| method.insert("x"));
            stage.shows(text);
        }
    });
}

#[test]
fn an_edit_alone_ends_the_runs_wait_which_then_rests() {
    play(Field::new("|"), |stage| {
        stage.method(|method| method.compose("か", 1..1));
        stage.shows("[か]|");
        stage.method(|method| method.accept(""));
        stage.shows("|");
        stage.give(|host, _| host.method().take_calls());
        for text in ["x|", "xx|"] {
            // SAFETY: the test's own window, in front, sent a message without a meaning.
            unsafe { SendMessageW(GetForegroundWindow(), WM_NULL, 0, 0) };
            stage.shows(text);
        }
        let mut turns = stage.until("a word", |_| true).turns;
        // The desktop may still have a word for a window just opened: half a second without a turn
        // comes, which it never would if anything polled.
        let limit = Instant::now() + LIMIT;
        loop {
            std::thread::sleep(Duration::from_millis(500));
            let later = stage.until("a word", |_| true).turns;
            if later == turns {
                break;
            }
            assert!(Instant::now() < limit, "{} turns at rest", later - turns);
            turns = later;
        }
    });
}

#[test]
fn a_program_writes_beside_a_composition_which_goes_on() {
    play(Field::new("|"), |stage| {
        stage.method(|method| method.compose("か", 1..1));
        stage.shows("[か]|");
        stage.change(|field| {
            field.text = "a word !b".to_owned();
            (field.anchor, field.focus) = (7, 7);
        });
        assert_eq!(stage.method(|method| method.read()).0, "か", "not told yet");
        stage.method(|method| method.compose("かな", 2..2));
        let seen = stage.shows("a word [かな]|!b");
        assert!(seen.edits.iter().all(|edit| edit.delete_before == 0));
        stage.method(|method| method.accept("仮名"));
        stage.shows("a word 仮名|!b");
        assert_eq!(stage.method(|method| method.read()).0, "a word 仮名!b");
        assert_eq!(stage.method(|method| Ok(method.terminated.get())), 0);
    });
}

#[test]
fn the_keys_that_a_method_takes_and_the_others_keep_their_order() {
    play(Field::new("|"), |stage| {
        stage.give(|host, _| host.method().take_keys());
        // All in the queue before the first is read: each is written before the next is composed.
        stage.give(|_, _| {
            press("3GA45KA6");
            std::thread::sleep(Duration::from_millis(100));
        });
        let seen = stage.shows("3ga45ka6|");
        assert!(seen.hurried > 0, "a turn is told that more keys wait");
        stage.until("the last turn", |seen| !seen.hurries);
        assert_eq!(stage.method(|method| method.read()).0, "3ga45ka6");
        press("7G");
        stage.shows("3ga45ka67[g]|");
        // A key that the method lets pass as it writes comes after what it wrote.
        tap(&[VK_HOME, u16::from(b'1')]);
        stage.shows("1|3ga45ka67g");
        assert_eq!(stage.method(|method| Ok(method.terminated.get())), 0);
    });
}

#[test]
fn the_host_turns_while_a_method_reads_the_messages_itself() {
    play(Field::new("|"), |stage| {
        stage.open_list();
        // Turns that a wake brings, then one that a message of the window alone does.
        stage.change(|field| field.area[0] += 1.0);
        let turns = stage.until("a word", |_| true).turns;
        // SAFETY: the test's own window, in front.
        unsafe {
            let flags = SWP_NOMOVE | SWP_NOZORDER;
            let window = GetForegroundWindow();
            SetWindowPos(window, std::ptr::null_mut(), 0, 0, 500, 400, flags);
        }
        stage.until("the new size", |seen| seen.turns > turns);
        assert!(stage.lists(), "within the method's own loop still");
        // What the method writes from its loop is told within it too.
        for (text, end) in [("ga", 2), ("gan", 3), ("ga", 2)] {
            stage.method(move |method| method.compose(text, end..end));
            stage.until(text, |seen| seen.field.composing == text);
        }
        assert!(stage.lists(), "within the method's own loop still");
        // The focus lost ends the composition, which closes the list.
        let other = stage.give(|_, layer| layer.open(opening("another")).expect("it opens"));
        stage.until("the focus lost", |seen| {
            seen.focus.last().is_some_and(|(focused, _)| !focused)
        });
        assert_eq!(stage.shows("ga|").late.len(), 0);
        assert!(!stage.lists());
        stage.give(move |_, layer| layer.close(other));
    });
    // The run ends within the method's loop, which the end of its composition ends.
    let began = Instant::now();
    play(Field::new("|"), |stage| {
        stage.open_list();
    });
    assert!(began.elapsed() < LIMIT, "it ends at once");
}

#[test]
fn a_method_corrects_a_word_away_from_the_caret_and_deletes_a_selection() {
    play(Field::new("teh cat sat|"), |stage| {
        stage.method(|method| method.replace(0..3, "the"));
        stage.until("the word", |seen| seen.field.text == "the cat sat");
        let read = stage.method(|method| method.read());
        assert_eq!(read, ("the cat sat".to_owned(), 3..3), "the caret after it");
        stage.start(Field {
            anchor: 1,
            focus: 3,
            ..Field::new("abcd|")
        });
        let read = stage.method(|method| method.read());
        assert_eq!(read, ("abcd".to_owned(), 1..3));
        stage.method(|method| method.replace(1..3, ""));
        let seen = stage.shows("a|d");
        assert!(seen.edits[0].delete_selection);
    });
}

#[test]
fn a_composition_left_by_the_focus_stays_and_its_field_takes_the_method_again() {
    play(Field::new("a|b"), |stage| {
        stage.method(|method| method.compose("かな", 2..2));
        stage.shows("a[かな]|b");
        let edits = stage.until("a word", |_| true).edits.len();
        let other = stage.give(|_, layer| layer.open(opening("another")).expect("it opens"));
        let seen = stage.until("the focus lost", |seen| {
            seen.focus.last().is_some_and(|(focused, _)| !focused)
        });
        assert_eq!(seen.field.shown(), "aかな|b", "kept as it stood");
        assert_eq!(
            seen.focus.last(),
            Some(&(false, edits + 1)),
            "before the focus"
        );
        stage.give(|host, _| {
            let method = host.method();
            assert_eq!(method.terminated.get(), 1);
            assert!(method.read().is_err(), "nothing to write in");
        });
        stage.give(move |_, layer| {
            layer.close(other);
            layer.activate(WindowId::FIRST, Activation::Front);
        });
        stage.until("the focus again", |seen| {
            seen.focus.last().is_some_and(|(focused, _)| *focused)
        });
        assert_eq!(stage.method(|method| method.read()).0, "aかなb");
        stage.method(|method| method.insert("x\r\ny"));
        let seen = stage.shows("aかなx\ny|b");
        assert!(seen.late.is_empty(), "the end's own edits reach no one");
    });
}

/// A window of another thread, which takes the keyboard from the run's as another program's does,
/// until it is dropped.
struct Elsewhere(Option<(Sender<()>, std::thread::JoinHandle<()>)>);

impl Elsewhere {
    fn open() -> Self {
        let (close, closed) = mpsc::channel();
        let (opened, open) = mpsc::channel();
        let class: Vec<u16> = "STATIC\0".encode_utf16().collect();
        let thread = std::thread::spawn(move || {
            let style = WS_OVERLAPPEDWINDOW | WS_VISIBLE;
            let none = std::ptr::null_mut();
            // SAFETY: a class of Windows' own, by a name that ends by a zero and lives through the
            // call; a window of this thread, whose messages it reads until it destroys it.
            unsafe {
                let name = class.as_ptr();
                let window = CreateWindowExW(
                    0,
                    name,
                    name,
                    style,
                    40,
                    40,
                    200,
                    100,
                    none,
                    none,
                    none,
                    std::ptr::null(),
                );
                assert!(!window.is_null(), "it opens");
                SetForegroundWindow(window);
                let _ = opened.send(());
                while closed.try_recv() == Err(mpsc::TryRecvError::Empty) {
                    let mut message = MSG::default();
                    while PeekMessageW(&raw mut message, none, 0, 0, PM_REMOVE) != 0 {
                        DispatchMessageW(&raw const message);
                    }
                    std::thread::sleep(Duration::from_millis(5));
                }
                DestroyWindow(window);
            }
        });
        open.recv_timeout(LIMIT).expect("the other window opens");
        Self(Some((close, thread)))
    }
}

impl Drop for Elsewhere {
    fn drop(&mut self) {
        if let Some((close, thread)) = self.0.take() {
            let _ = close.send(());
            let _ = thread.join();
        }
    }
}

#[test]
fn a_composition_left_for_another_program_stays_and_its_field_takes_the_method_again() {
    play(Field::new("|"), |stage| {
        stage.give(|host, _| host.method().take_keys());
        press("KA");
        stage.shows("[ka]|");
        for round in 1..3 {
            let elsewhere = Elsewhere::open();
            let seen = stage.until("the focus lost", |seen| {
                seen.focus.last().is_some_and(|(focused, _)| !focused)
            });
            assert_eq!(seen.field.shown(), "ka".repeat(round) + "|");
            stage.give(|_, layer| layer.activate(WindowId::FIRST, Activation::Front));
            drop(elsewhere);
            stage.until("the focus again", |seen| {
                seen.focus.last().is_some_and(|(focused, _)| *focused)
            });
            press("KA");
            stage.shows(&format!("{}[ka]|", "ka".repeat(round)));
        }
    });
}

#[test]
fn a_field_that_starts_or_stops_ends_the_composition_of_the_one_before() {
    play(Field::new("|"), |stage| {
        stage.method(|method| method.compose("かな", 2..2));
        stage.shows("[かな]|");
        stage.start(Field::new("other|"));
        stage.give(|host, _| {
            let method = host.method();
            assert_eq!(method.terminated.get(), 1);
        });
        stage.method(|method| method.insert("!"));
        let seen = stage.shows("other!|");
        assert!(seen.late.is_empty(), "what was composed is over");
        stage.method(|method| method.compose("か", 1..1));
        stage.shows("other![か]|");
        stage.give(|host, layer| {
            let method = host.method();
            assert_eq!(method.look(), Ok(false));
            assert_eq!(method.look(), Ok(true));
            layer.stop_text(WindowId::FIRST);
            assert_eq!(method.terminated.get(), 2);
            assert_eq!(method.late.get(), 0, "while it still has the focus");
            assert_eq!(method.look(), Ok(false), "the field's document is over");
            assert!(method.read().is_err(), "no field, no text");
        });
    });
}

#[test]
fn a_secret_has_no_input_method() {
    play(Field::new("|"), |stage| {
        stage.method(|method| method.compose("か", 1..1));
        stage.shows("[か]|");
        stage.give(|host, layer| {
            let secret = Field {
                purpose: TextPurpose::Secret,
                ..Field::new("hunter2|")
            };
            assert_eq!(layer.start_text(WindowId::FIRST, secret.told()), None);
            let method = host.method();
            assert_eq!(method.terminated.get(), 1);
            assert!(method.read().is_err(), "nothing to write in");
        });
        stage.start(Field::new("text|"));
        stage.method(|method| method.insert("!"));
        stage.shows("text!|");
    });
}

#[test]
fn the_methods_window_has_the_place_of_the_text_once_it_is_known() {
    let unplaced = Field {
        area: [0.0; 4],
        ..Field::new("|")
    };
    play(unplaced, |stage| {
        stage.method(|method| method.watch());
        stage.give(|host, _| {
            assert!(host.method().place().is_err(), "no place told yet");
        });
        stage.change(|field| field.area = AREA);
        let [first, moved] = [AREA, [120.0, 60.0, 4.0, 16.0]].map(|area| {
            stage.change(move |field| field.area = area);
            stage.method(|method| Ok((method.place()?, method.moved.get())))
        });
        assert_eq!(moved.0.left - first.0.left, 100);
        assert_eq!(moved.0.top - first.0.top, 30);
        assert_eq!(moved.0.right - moved.0.left, 4);
        assert!(first.1 > 0 && moved.1 > first.1, "told of each move");
        // SAFETY: the test's own window, in front.
        unsafe {
            let window = GetForegroundWindow();
            let flags = SWP_NOSIZE | SWP_NOZORDER;
            SetWindowPos(window, std::ptr::null_mut(), 70, 90, 0, 0, flags);
        }
        stage.give(move |host, _| {
            assert!(host.method().moved.get() > moved.1, "the window too");
        });
    });
}

#[test]
fn a_run_ends_while_a_method_composes() {
    play(Field::new("|"), |stage| {
        stage.method(|method| method.compose("かな", 2..2));
        stage.shows("[かな]|");
    });
    // Windows' text services start again on a thread that ended them.
    play(Field::new("|"), |stage| {
        stage.method(|method| method.insert("x"));
        stage.shows("x|");
    });
}

#[test]
fn a_thread_that_windows_text_services_refuse_has_its_keys_alone() {
    // They ask a thread of one apartment, which the program made of several here.
    // SAFETY: no pointer is passed; the test's own thread, which ends with it.
    unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }
        .ok()
        .expect("the thread's first");
    play_from(None, |stage| {
        stage.give(|host, layer| {
            host.seen.field = Field::new("|");
            assert_eq!(
                layer.start_text(WindowId::FIRST, host.seen.field.told()),
                None
            );
            // SAFETY: the test's own window, in front, of this thread; a context, which it has not,
            // would be the thread's own.
            let context = unsafe { ImmGetContext(GetForegroundWindow()) };
            assert!(context.is_null(), "no method takes its keys");
        });
        press("3");
        stage.shows("3|");
        stage.give(|_, layer| layer.stop_text(WindowId::FIRST));
    });
}

#[test]
fn an_edit_asked_while_the_program_tells_comes_after() {
    play(Field::new("a|"), |stage| {
        stage.method(|method| hear(method, &Answers(method.client).into()));
        stage.change(|field| field.write("b"));
        stage.shows("ab!|");
        assert_eq!(stage.method(|method| method.read()).0, "ab!");
    });
}

#[test]
fn a_method_that_insists_on_its_caret_does_not_hold_the_run() {
    play(Field::new("ab|"), |stage| {
        stage.method(|method| {
            hear(method, &Insists(method.client).into())?;
            method.edit(put_at_start)
        });
        std::thread::sleep(Duration::from_millis(200));
        let began = Instant::now();
        let asked = stage.give(|_, _| ASKED.get());
        assert!(
            asked < 100,
            "the caret told back {asked} times, a turn after {:?}",
            began.elapsed()
        );
    });
}

#[test]
fn an_installer_ends_a_run_within_a_methods_loop() {
    let began = Instant::now();
    play(Field::new("|"), |stage| {
        stage.open_list();
        // SAFETY: the test's own window, in front, told the session's end as Windows'
        // Restart Manager does.
        unsafe {
            let flags = isize::try_from(ENDSESSION_CLOSEAPP).expect("a small flag");
            SendMessageW(GetForegroundWindow(), WM_ENDSESSION, 1, flags);
        }
    });
    let took = began.elapsed();
    assert!(took < LIMIT, "it ends at once, not after {took:?}");
}

#[test]
fn a_panic_of_the_host_within_a_methods_loop_ends_the_run() {
    let began = Instant::now();
    let ran = std::panic::catch_unwind(|| {
        play(Field::new("|"), |stage| {
            stage.open_list();
            let task: Task = Box::new(|_, _| panic!("the host's own mistake"));
            let tasks = stage.tasks.as_ref().expect("the stage lives");
            tasks.send(task).expect("the run lives");
            stage.waker.wake_by_ref();
        });
    });
    assert!(ran.is_err(), "the panic is the program's");
    let took = began.elapsed();
    assert!(took < LIMIT, "it ends at once, not after {took:?}");
}
