//! The `application` example read and used through UI Automation, the service that Narrator and the
//! other screen readers of Windows read, by a client as they are
//! (`docs/adr/0397-screen-readers-in-uwuis-desktop-host-accesskits-adapters-in-the-layer-always-there.md`):
//! its tree asked as soon as the window shows, before its first frame; what it holds, where it
//! lies, what it takes; a window closed as it is read; its device and its surface lost; the ask
//! that comes within Win32's loop of a resize; a window that no one sees; the question about an
//! agent; and the program that ends as it is read.

use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx,
};
use windows::Win32::UI::Accessibility::{
    CUIAutomation, IUIAutomation, IUIAutomationElement, IUIAutomationInvokePattern,
    IUIAutomationValuePattern, IUIAutomationWindowPattern, TreeScope_Subtree,
    UIA_ButtonControlTypeId, UIA_CONTROLTYPE_ID, UIA_EditControlTypeId, UIA_InvokePatternId,
    UIA_ValuePatternId, UIA_WindowControlTypeId, UIA_WindowPatternId,
};
use windows::core::{BSTR, Error};

use super::*;

/// How long what is asked may take to show in the tree, on WARP.
const PATIENCE: Duration = Duration::from_secs(20);

/// A client of UI Automation, on the test's thread.
struct Client(IUIAutomation);

impl Client {
    fn new() -> Self {
        // SAFETY: COM started on the test's thread, which keeps it until it ends.
        unsafe {
            CoInitializeEx(None, COINIT_MULTITHREADED)
                .ok()
                .expect("COM starts");
            Self(
                CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER)
                    .expect("UI Automation"),
            )
        }
    }

    /// The element of `window` itself.
    fn window(&self, window: HWND) -> Result<Element, Error> {
        // SAFETY: a window's handle, which UI Automation checks.
        let element = unsafe {
            self.0
                .ElementFromHandle(windows::Win32::Foundation::HWND(window))?
        };
        Ok(Element(element))
    }

    /// Every element of `window`, itself first.
    fn elements(&self, window: HWND) -> Result<Vec<Element>, Error> {
        let root = self.window(window)?;
        // SAFETY: calls on live objects of UI Automation, each index below the array's length.
        unsafe {
            let every = self.0.CreateTrueCondition()?;
            let found = root.0.FindAll(TreeScope_Subtree, &every)?;
            (0..found.Length()?)
                .map(|at| found.GetElement(at).map(Element))
                .collect()
        }
    }

    /// The element of `window` of `kind` named `name`, if it holds one now.
    fn seen(&self, window: HWND, kind: UIA_CONTROLTYPE_ID, name: &str) -> Option<Element> {
        self.elements(window)
            .ok()?
            .into_iter()
            .find(|element| element.is(kind, name))
    }

    /// The element of `window` of `kind` named `name`, waited for.
    fn find(&self, window: HWND, kind: UIA_CONTROLTYPE_ID, name: &str) -> Element {
        let mut found = None;
        let came = within(PATIENCE, || {
            found = self.seen(window, kind, name);
            found.is_some()
        });
        assert!(
            came,
            "the window holds no {name:?} within {PATIENCE:?}: {:?}",
            self.elements(window)
                .map(|all| all.iter().map(Element::name).collect::<Vec<_>>())
        );
        found.expect("it came")
    }

    /// Presses the button of `window` named `name`, once it takes a press.
    fn press(&self, window: HWND, name: &str) {
        let button = self.find(window, UIA_ButtonControlTypeId, name);
        assert!(
            within(PATIENCE, || button.enabled()),
            "{name:?} takes no press"
        );
        button
            .press()
            .unwrap_or_else(|error| panic!("{name:?} pressed: {error}"));
    }
}

/// An element that UI Automation gives: gone, each of its calls fails.
struct Element(IUIAutomationElement);

// SAFETY of this block's calls: each on a live object of UI Automation, whose methods check the
// element that they name.
impl Element {
    fn name(&self) -> String {
        // SAFETY: as above.
        unsafe { self.0.CurrentName() }
            .map(|name| name.to_string())
            .unwrap_or_default()
    }

    fn is(&self, kind: UIA_CONTROLTYPE_ID, name: &str) -> bool {
        // SAFETY: as above.
        unsafe { self.0.CurrentControlType() }.is_ok_and(|given| given == kind)
            && self.name() == name
    }

    fn enabled(&self) -> bool {
        // SAFETY: as above.
        unsafe { self.0.CurrentIsEnabled() }.is_ok_and(|enabled| enabled.as_bool())
    }

    /// Whether it can hold the keyboard's focus.
    fn focusable(&self) -> bool {
        // SAFETY: as above.
        unsafe { self.0.CurrentIsKeyboardFocusable() }.is_ok_and(|focusable| focusable.as_bool())
    }

    fn focused(&self) -> bool {
        // SAFETY: as above.
        unsafe { self.0.CurrentHasKeyboardFocus() }.is_ok_and(|focused| focused.as_bool())
    }

    fn secret(&self) -> bool {
        // SAFETY: as above.
        unsafe { self.0.CurrentIsPassword() }.is_ok_and(|secret| secret.as_bool())
    }

    fn press(&self) -> Result<(), Error> {
        // SAFETY: as above.
        unsafe {
            self.0
                .GetCurrentPatternAs::<IUIAutomationInvokePattern>(UIA_InvokePatternId)?
                .Invoke()
        }
    }

    fn values(&self) -> Result<IUIAutomationValuePattern, Error> {
        // SAFETY: as above.
        unsafe { self.0.GetCurrentPatternAs(UIA_ValuePatternId) }
    }

    fn value(&self) -> Option<String> {
        // SAFETY: as above.
        let value = unsafe { self.values().ok()?.CurrentValue() };
        value.ok().map(|value| value.to_string())
    }

    fn set(&self, value: &str) {
        // SAFETY: as above.
        unsafe {
            self.values()
                .and_then(|values| values.SetValue(&BSTR::from(value)))
        }
        .unwrap_or_else(|error| panic!("{:?} takes no value: {error}", self.name()));
    }

    fn modal(&self) -> bool {
        // SAFETY: as above.
        unsafe {
            self.0
                .GetCurrentPatternAs::<IUIAutomationWindowPattern>(UIA_WindowPatternId)
                .and_then(|window| window.CurrentIsModal())
        }
        .is_ok_and(|modal| modal.as_bool())
    }

    /// The middle of its box, in pixels of the screen.
    fn middle(&self) -> [f64; 2] {
        // SAFETY: as above.
        let shown = unsafe { self.0.CurrentBoundingRectangle() }.expect("its box");
        [
            f64::from(shown.left + shown.right) / 2.0,
            f64::from(shown.top + shown.bottom) / 2.0,
        ]
    }
}

/// Waits for the line `line` of `example`, skipping others.
fn told(example: &Example, line: &str) {
    example.told_within_ten_seconds(line, &format!("the example did not write {line:?}"));
}

/// Asserts that `example` comes to rest once the client asks nothing more: a whole watch where
/// nothing at all runs, among three. COM gives back what the client held after its last ask, at a
/// time of its own, on a worker of Windows' pool; what the program woke for by itself would wake
/// each watch.
fn rests_once_read(example: &Example) {
    let woke: Vec<String> = (0..3)
        .map_while(|_| example.at_rest().err())
        .inspect(|error| println!("at rest once read: watched again, {error}"))
        .collect();
    assert!(
        woke.len() < 3,
        "the example never rests once read: {woke:?}"
    );
}

/// Ends `example` as its close button does: cleanly.
fn ends(example: Example) {
    example.close();
    let (success, _) = example.ended();
    assert!(success, "the example did not end with success");
}

#[test]
fn a_screen_reader_reads_the_application_and_acts_in_it() {
    let client = Client::new();
    // Read from the moment that the window shows, before the interface has laid anything out.
    let mut example = Example::spawn("application", "reader", &["--commands"]);
    let window = window_of(example.pid());
    let early = client.elements(window).map(|all| all.len());
    println!("reader: {early:?} elements as the window shows");
    client.press(window, "Add");
    told(&example, "added Added 1");
    let root = client.window(window).expect("its element");
    assert_eq!(root.name(), "uwui application");

    // The box of *Add* on the screen, where the interface drew it.
    let where_drawn = example.asked("where main/window/bar/add");
    let [x, y] = placed(&where_drawn);
    let drawn = on_screen(window, [x, y]).map(f64::from);
    let given = client.find(window, UIA_ButtonControlTypeId, "Add").middle();
    assert!(
        (given[0] - drawn[0]).abs() <= 1.5 && (given[1] - drawn[1]).abs() <= 1.5,
        "*Add* is told at {given:?}, drawn at {drawn:?}"
    );
    // The bar that uwui draws: its buttons take a press, never the focus.
    for name in ["Minimize", "Maximize", "Close"] {
        let button = client.find(window, UIA_ButtonControlTypeId, name);
        assert!(!button.focusable(), "{name:?} takes the focus");
    }

    // The element that takes the keys, once the window has the keyboard.
    example.command("focus main/window/bar/about", "focusing");
    let about = client.find(window, UIA_ButtonControlTypeId, "About");
    assert!(
        // SAFETY: a call without arguments.
        within(PATIENCE, || unsafe { GetForegroundWindow() } == window),
        "the window never came to the foreground: {}",
        foreground()
    );
    assert!(
        within(PATIENCE, || about.focused()),
        "*About* holds the focus, and is not told so"
    );

    // A field given a value, which the example reads as committed; a secret, never spelled.
    client
        .find(window, UIA_EditControlTypeId, "name")
        .set("by a reader");
    client.press(window, "Add");
    told(&example, "added by a reader");
    example.command("fields", "showing the fields");
    let secret = client.find(window, UIA_EditControlTypeId, "secret");
    assert!(secret.secret(), "the secret field is not told as one");
    secret.set("hunter2");
    // Asked again: the command may come within the turn before.
    assert!(
        within(PATIENCE, || example
            .asked("holds main/window/fields/secret")
            == "holds hunter2"),
        "the secret field did not take its value"
    );
    let masked = within(PATIENCE, || {
        secret
            .value()
            .is_some_and(|value| value.chars().count() == 7)
    });
    assert!(
        masked,
        "the secret's mask is not told: {:?}",
        secret.value()
    );
    for element in client.elements(window).expect("the tree") {
        let said = [Some(element.name()), element.value()];
        assert!(
            !said.iter().flatten().any(|each| each.contains("hunter2")),
            "{:?} spells the secret",
            element.name()
        );
    }

    // A dialog, modal; an ask on its button once gone does nothing.
    client.press(window, "About");
    let dialog = client.find(window, UIA_WindowControlTypeId, "about");
    assert!(dialog.modal(), "the dialog is not told modal");
    let close = client
        .elements(window)
        .expect("the tree")
        .into_iter()
        .filter(|element| element.is(UIA_ButtonControlTypeId, "Close"))
        .find(Element::focusable)
        .expect("the dialog's button");
    close.press().expect("pressed");
    assert!(
        within(PATIENCE, || client
            .seen(window, UIA_WindowControlTypeId, "about")
            .is_none()),
        "the dialog stayed"
    );
    let _ = close.press();

    // At rest while it is read; then its title, which the window's own element says too.
    rests_once_read(&example);
    example.command("title Another title", "naming the window");
    assert!(
        within(PATIENCE, || root.name() == "Another title"),
        "the window is still told {:?}",
        root.name()
    );

    // A second window, closed as it is read.
    example.command("window", "opened window 1");
    let second = window_titled(example.pid(), "uwui application 1");
    client.find(second, UIA_ButtonControlTypeId, "Maximize");
    let close = client
        .elements(second)
        .expect("the tree")
        .into_iter()
        .filter(|element| element.is(UIA_ButtonControlTypeId, "Close"))
        .find(Element::focusable)
        .expect("its button");
    close.press().expect("pressed");
    told(&example, "window 1 closed");
    let _ = close.press();
    assert_eq!(
        close.name(),
        "",
        "a window that is gone still names its button"
    );

    // The device and the surface lost: still read, and used.
    example.command("lose device", "losing the device");
    client.press(window, "Add");
    told(&example, "added by a reader");
    example.command("lose surface", "losing the surface");
    client.press(window, "Add");
    told(&example, "added by a reader");
    ends(example);
}

/// The middle that the example's command `where` tells, in pixels of its window's client area.
fn placed(line: &str) -> [f64; 2] {
    let mut words = line.split(' ').skip(1).map(str::parse::<f64>);
    let mut number = || words.next()?.ok();
    let (Some(x), Some(y)) = (number(), number()) else {
        panic!("the example tells no place: {line:?}");
    };
    [x, y]
}

/// Windows runs a loop of its own while a border is held: the client's asks come within it, and
/// what they ask is done and told there.
#[test]
fn a_screen_reader_is_answered_while_the_person_resizes_the_window() {
    let client = Client::new();
    let example = Example::start("reader-in-resize", &["--commands"]);
    let window = window_of(example.pid());
    let held = hold_right_border(&example, window);
    drag(held.at, -40);
    client.press(window, "Add");
    told(&example, "added Added 1");
    client.press(window, "About");
    client.find(window, UIA_WindowControlTypeId, "about");
    let flags = thread_flags(window).unwrap_or_default();
    assert_ne!(flags & GUI_INMOVESIZE, 0, "the resize ended by itself");
    drop(held);
    ends(example);
}

/// A window that no one sees, its session locked: what the reader does there is told, then nothing
/// is drawn, however long a motion lasts in it.
#[test]
fn a_hidden_window_is_read_and_used_then_rests() {
    let client = Client::new();
    let mut example = Example::start("reader-hidden", &["--commands"]);
    let window = window_of(example.pid());
    client.find(window, UIA_ButtonControlTypeId, "Add");
    example.command("spin", "spinning");
    example.post(WM_WTSSESSION_CHANGE, WTS_SESSION_LOCK as usize, 0);
    assert!(
        example.stopped_drawing(),
        "the window kept drawing while its session was locked, read"
    );
    client.press(window, "About");
    client.find(window, UIA_WindowControlTypeId, "about");
    // The dialog, modal, keeps *Add* from the person.
    let add = client.find(window, UIA_ButtonControlTypeId, "Add");
    assert!(add.press().is_err(), "*Add* takes a press below the dialog");
    assert!(example.stopped_drawing(), "the window did not rest again");
    let locked = example.frames_in(Duration::ZERO, COUNTED);
    assert_eq!(locked, 0, "the window drew while its session was locked");
    example.post(WM_WTSSESSION_CHANGE, WTS_SESSION_UNLOCK as usize, 0);
    let before = example.frames();
    example.drawn_after(before, "the session unlocked");
    ends(example);
}

/// The person answers the question about an agent, then lets it go, through a screen reader, their
/// window hidden: the question takes an answer half a second after it shows, which no input brings.
#[cfg(feature = "agents")]
#[test]
fn a_screen_reader_answers_the_question_about_an_agent() {
    use common::agents;

    let client = Client::new();
    let example = Example::start("reader-agents", &["--commands"]);
    let window = window_of(example.pid());
    client.find(window, UIA_ButtonControlTypeId, "Add");
    example.post(WM_WTSSESSION_CHANGE, WTS_SESSION_LOCK as usize, 0);
    client.press(window, "Agents");
    told(&example, "listening for agents");
    let attaching = agents::attaching(example.pid());
    client.find(
        window,
        UIA_WindowControlTypeId,
        "An agent asks to drive the program",
    );
    client.press(window, "Allow this time");
    // Before the wait of the agent's side, which a person may keep ten minutes.
    assert!(
        within(PATIENCE, || attaching.is_finished()),
        "the answer let no agent in: the window holds {:?}",
        client
            .elements(window)
            .map(|all| all.iter().map(Element::name).collect::<Vec<_>>())
    );
    let (agent, _) = attaching
        .join()
        .expect("joined")
        .expect("let in by the person");
    // The mark's button, which says whom it lets go, as `agents::attaching` names it.
    let detach = format!("Detach a test's agent, {}", std::process::id());
    client.find(window, UIA_ButtonControlTypeId, &detach);
    // The mark is shown, and the window rests: its buttons take a press half a second later, which
    // no frame tells.
    std::thread::sleep(Duration::from_secs(1));
    client.press(window, &detach);
    agents::detached(&agent);
    ends(example);
}

/// The program that ends while a client reads it ends cleanly. The client reads no box: AccessKit
/// ends the process where one asks a box of a window that Windows has just destroyed
/// (`docs/debt.md`).
#[test]
fn the_application_ends_while_it_is_read() {
    for round in 0..3 {
        let example = Example::start("reader-end", &[]);
        let window = window_of(example.pid()) as isize;
        let (reading, began) = std::sync::mpsc::channel();
        let reads = std::thread::spawn(move || {
            let client = Client::new();
            let window = window as HWND;
            client.find(window, UIA_ButtonControlTypeId, "Add");
            let _ = reading.send(());
            let mut read = 0;
            // Until the window is gone, and no longer the program's.
            while let Ok(elements) = client.elements(window)
                && elements.iter().any(|each| !each.name().is_empty())
                && client
                    .seen(window, UIA_ButtonControlTypeId, "Add")
                    .is_some()
            {
                read += 1;
            }
            read
        });
        began.recv_timeout(2 * PATIENCE).expect("the client reads");
        std::thread::sleep(Duration::from_millis(137 * round));
        example.close();
        let (code, last) = example.ended_with();
        assert_eq!(code, Some(0), "it ended with {last:?}, read");
        println!(
            "reader: {} trees read as it ended",
            reads.join().expect("the client")
        );
    }
}

/// A window that fills its display before it shows: a reader that comes later is told which element
/// holds the focus.
#[test]
fn a_window_opened_over_the_whole_display_tells_its_focus() {
    let mut example = Example::start("reader-full", &["--commands", "--full-screen"]);
    let window = window_of(example.pid());
    let client = Client::new();
    example.command("focus main/window/bar/about", "focusing");
    let about = client.find(window, UIA_ButtonControlTypeId, "About");
    assert!(
        // SAFETY: a call without arguments.
        within(PATIENCE, || unsafe { GetForegroundWindow() } == window),
        "the window never came to the foreground: {}",
        foreground()
    );
    assert!(
        within(PATIENCE, || about.focused()),
        "*About* holds the focus, and is not told so"
    );
    ends(example);
}
