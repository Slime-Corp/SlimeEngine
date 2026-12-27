//! An application on uwui alone, in a window of its own: a bar of buttons and a field, a list that
//! scrolls, and a dialog, in the editor's look, uwui's only look yet; and other windows that it
//! opens on command. It rests between inputs, its windows drawing nothing.
//!
//! ```sh
//! cargo run -p uwui-desktop --example application
//! cargo run -p uwui-desktop --example application -- --commands  # takes commands on its input
//! cargo run -p uwui-desktop --example application --features agents  # agents may ask to drive it
//! ```
//!
//! *Add* puts the field's name, or a numbered one, at the end of the list, which its wheel
//! scrolls; *Remove* takes its last row away; *About* opens a modal dialog, which its button or
//! Escape closes. Closing a window, or a termination signal, asks the application, which lets it
//! close: the run ends with its last window. `F11` asks the system to fill the display with the window, or to leave it; `F8` asks
//! for the front and `F9` for attention, each five seconds later, so that another program can be
//! brought forward first; the system chooses what it gives (`Window::bring_to_front`,
//! `Window::request_attention`). It writes `started` once it starts, `added <the row's name>` at each row that *Add*
//! makes, `closing asked` when asked to close its first window or the whole program, `closing
//! window <n> asked` when asked to close the window of the target numbered `n`, `window <n> closed`
//! as a window closes while another stays, `stopped` as it ends and `dropped` as its value goes,
//! which `crates/uwui-desktop/tests/rest.rs` reads; and `resumed after <seconds> s` when the system
//! resumes from a suspend.
//!
//! Built with the feature `agents`, its bar holds one button more, *Agents*, which has the program
//! listen for the agents that the person allows (`Windows::listen_for_agents`): it writes
//! `listening for agents`, and pressed again, `no longer listening for agents`. An agent that
//! attaches then opens the prompt that asks the person; once allowed, a mark names it, and it
//! drives the example.
//!
//! The keys write `asking for the front` or `asking for attention` as the window asks, and, once
//! `F11` was pressed, `window <w>x<h> filling the display` or `window <w>x<h> windowed` each time
//! the window's size, in logical pixels, or whether it fills the display changes: a person who
//! checks by hand reads there the size that the window comes back to. Before `F11`, a window that
//! is resized writes nothing, so that the lines above stay the only ones that the tests read.
//!
//! With `--commands`, it reads lines on its standard input, the tests' door to the host's losses,
//! crashes and ends; it writes a line as it takes each:
//!
//! - `lose device` loses the GPU device on purpose, `lose surface` gives the first window's surface
//!   up (`Window::lose_device`, `Window::lose_surface`): `losing the device`, `losing the surface`.
//!   `lose device <n>` has the first `n` attempts to replace it fail too.
//! - `window` opens another window, its title and its button *Close* on a target of its own
//!   (`Windows::open`): `opened window <n>`, `n` its target's number.
//! - `close <n>` closes the window of the target numbered `n`, the first's 0 (`Window::close`):
//!   `closing window <n>`.
//! - `panic` panics in its step: `panicking`. The host ends the run without `stop`, and writes a
//!   crash report in the user's state directory.
//! - `keep` keeps its window open when asked to close from now on: `keeping its window`. A second
//!   termination signal, half a second after the first, still ends it.
//! - `spin` shows a bar of progress without a share in the bar, and in each other window, which
//!   moves at each frame: `spinning`. Frames then run until each window holds them.
//! - `title <text>` gives the first window another title (`Window::set_title`): `naming the window`.
//!   `notify <text>` shows a notification: `notifying`.
//! - `slow` makes each step last [`SLOW`] at least from then on, longer than a refresh at 20 Hz
//!   and above, as a turn on a slow processor's GPU does: `slowing`.
//! - `where <path>` finds the element at a path of the interface, the prompt's buttons and the
//!   mark's among them: `at <x> <y> enabled`, or `disabled`, its middle in pixels of its window's
//!   image, or `nowhere`, as before the first frame that shows it.
//! - `fill` asks the system to fill the display with the first window, `unfill` to leave it
//!   (`Window::set_fullscreen`): `filling`, `unfilling`. `maximize` and `restore` ask it maximized,
//!   or back (`Window::set_maximized`): `maximizing`, `restoring`. `minimize` asks it minimized
//!   (`Window::minimize`): `minimizing`. `front` brings it to the front: `asking for the front`.
//! - `copy <text>` puts a text on the clipboard as a program does without a field
//!   (`Ui::write_clipboard`): `copying`; `copy lines <count>` puts that many numbered lines.
//!   `quit with <text>` copies it and closes every window in the same step: `copying and closing`.
//!   `closing with <text>` copies it once asked to close: `copying once asked to close`.
//! - `paste` reads the clipboard as a program does (`Ui::read_clipboard`): `pasted <bytes>
//!   <text>`, the text's first [`SHOWN`] characters, its line breaks written `\n`; `pasted nothing`
//!   where it holds no text. `paste after <text>` copies the text in the same step, before.
//! - `fields` shows two fields more below the bar, `secret` and `notes`, one of a secret and one of
//!   several lines, and one in each other window: `showing the fields`. `focus <path>` gives the
//!   focus to the element at a path as a program does: `focusing`, or `nowhere`. `holds <path>`
//!   writes the text that the field there holds, with what an input method composes: `holds
//!   <text>`, its line breaks written `\n`. `write <text>` gives the bar's field another text as a
//!   program does: `writing`. `set <path> <text>` gives the element at a path a value, as a screen
//!   reader does (`Ui::set_value`): `setting`, or `nowhere`.
//! - `stay` has the program stay open without a window from now on, on macOS alone
//!   (`App::stays_open`): `staying open`. Opened again from the Dock, it writes `reopened` and opens
//!   another window, as `window` does.
//! - On Windows, `cloak` hides its window as Windows hides one on another virtual desktop, and
//!   `uncloak` shows it again (`DWMWA_CLOAK`): `cloaking`, `uncloaking`.
//!
//! `--panic-in start` panics in its start, before it writes `started`; `--panic-in stop`, in its
//! stop, before it writes `stopped`. `--full-screen` opens its window over the whole display.
//!
//! In a debug build, it writes what its host tells of itself, by `tracing`, on its standard error:
//! what Vulkan's validation layer or Direct3D's debug layer says among it, which the tests refuse. A
//! release build, which the measures run, writes none of it.

use std::error::Error;
use std::fmt::{Debug, Write as _};
use std::io::BufRead;
use std::sync::mpsc;
use std::time::Duration;

use uwui::action::{ActionKind, FieldValue, Intent};
use uwui::declaration::{Actions, Declaration};
use uwui::host::TargetId;
use uwui::look::{self, Colors, Density};
use uwui::shortcuts::Shortcuts;
use uwui::style::{Align, Dimension, FlexDirection, Justify, Sides, StyleBuilder};
use uwui::text::Fonts;
use uwui::tree::{Children, Element, ElementId, Notification, Role, RootSettings, Ui};
use uwui_desktop::{App, Asked, Close, Look, Window, WindowSettings, Windows};

/// The height of the list's rows, in logical pixels.
const ROW: f32 = 28.0;

/// How long after its key the window asks for the front or for attention: time to bring another
/// program to the front first, as the system refuses a window that the person did not last use.
const ASK_AFTER: Duration = Duration::from_secs(5);

/// How long each step lasts at least after `slow`: longer than a refresh at 20 Hz and above.
const SLOW: Duration = Duration::from_millis(50);

/// How many characters of a text pasted `paste` writes.
const SHOWN: usize = 60;

/// The keys that ask of the system, as a table of shortcuts names them. Function keys, which the
/// focused field does not take as text; not F6, F10 nor Escape, which uwui keeps.
const KEYS: &str = r#"
version 1
scope global {
    F11 fullscreen
    F8 front
    F9 attention
}
"#;

/// What the window asks of the system once a delay passed.
enum Ask {
    Front,
    Attention,
}

/// The asks that the delays' threads send, which the step that their wake runs takes.
struct Asks {
    send: mpsc::Sender<Ask>,
    receive: mpsc::Receiver<Ask>,
}

impl Default for Asks {
    fn default() -> Self {
        let (send, receive) = mpsc::channel();
        Self { send, receive }
    }
}

/// The application: its list's rows and the field's name, and the elements whose actions it reads.
#[derive(Default)]
struct Application {
    root: Option<ElementId>,
    rows: Vec<String>,
    name: String,
    added: usize,
    /// Changed at each change of what the main root shows, which builds it again.
    revision: u64,
    buttons: Buttons,
    list: Option<ElementId>,
    /// The dialog's root and its button, while it is open.
    dialog: Option<(ElementId, ElementId)>,
    /// Whether it reads commands on its standard input, and their lines once it started.
    commands: Commands,
    /// Whether it keeps its window open when asked to close.
    keeps: bool,
    /// What it copies when asked to close, with `closing with`.
    copies_last: Option<String>,
    /// The call that panics, `start` or `stop`, with `--panic-in`.
    panic_in: Option<String>,
    /// Whether its window opens over the whole display, with `--full-screen`.
    opens_full_screen: bool,
    asks: Asks,
    /// The window's size and whether it fills the display, as the last step saw them.
    seen: Option<([u32; 2], bool)>,
    /// Whether `F11` was pressed: the window's changes are written from then on.
    filling_asked: bool,
    /// Whether it stays open without a window, with `stay`.
    stays: bool,
    /// Whether the bar of progress without a share shows, with `spin`.
    spinning: bool,
    /// Whether the fields `secret` and `notes` show, with `fields`.
    fields: bool,
    /// Whether each step lasts [`SLOW`], with `slow`.
    slow: bool,
    /// The other windows that it opened, each its target, its root and its button *Close*.
    others: Vec<(TargetId, ElementId, ElementId)>,
}

/// The lines of its standard input, with `--commands`.
#[derive(Default)]
enum Commands {
    #[default]
    None,
    /// Asked, read once the application starts.
    Asked,
    Reading(mpsc::Receiver<String>),
}

#[derive(Clone, Copy, Default)]
struct Buttons {
    add: Option<ElementId>,
    /// The bar's field, whose text names the next row.
    name: Option<ElementId>,
    remove: Option<ElementId>,
    about: Option<ElementId>,
    /// Turns listening for agents on, or off.
    #[cfg(feature = "agents")]
    agents: Option<ElementId>,
}

impl App for Application {
    fn start(&mut self, ui: &mut Ui, windows: &mut Windows) -> Result<(), Box<dyn Error>> {
        if self.panic_in.as_deref() == Some("start") {
            panic!("the application was made to panic in its start");
        }
        if self.opens_full_screen
            && let Some(window) = windows.get_mut(TargetId::MAIN)
        {
            window.set_fullscreen(true);
        }
        self.rows = (1..=40).map(|row| format!("Row {row}")).collect();
        self.root = Some(ui.add_root("main", RootSettings::on(TargetId::MAIN), |s| {
            s.direction(FlexDirection::Column)
        }));
        // The person's alone, as an action is until it says that agents run it too.
        let declared = [
            Declaration::new("fullscreen", "Fill the screen, or not", "window"),
            Declaration::new("front", "Come to the front", "window"),
            Declaration::new("attention", "Ask for attention", "window"),
        ];
        ui.set_actions(Actions::new(declared)?);
        ui.set_shortcuts(&[Shortcuts::from_text("application.keys", KEYS)])?;
        self.build(ui);
        if matches!(self.commands, Commands::Asked) {
            let (send, lines) = mpsc::channel();
            let waker = ui.waker().clone();
            // Blocked in its read while nothing comes, which leaves the program at rest.
            std::thread::spawn(move || {
                for line in std::io::stdin().lock().lines().map_while(Result::ok) {
                    if send.send(line).is_err() {
                        break;
                    }
                    waker.wake_by_ref();
                }
            });
            self.commands = Commands::Reading(lines);
        }
        println!("started");
        Ok(())
    }

    fn step(&mut self, ui: &mut Ui, windows: &mut Windows) {
        if self.slow {
            std::thread::sleep(SLOW);
        }
        let lines: Vec<String> = match &self.commands {
            Commands::Reading(lines) => lines.try_iter().collect(),
            _ => Vec::new(),
        };
        for line in lines {
            match line.trim() {
                command if command.starts_with("lose device") => {
                    println!("losing the device");
                    let refusals = command["lose device".len()..].trim().parse().unwrap_or(0);
                    if let Some(window) = first(windows) {
                        window.lose_device(refusals);
                    }
                }
                "lose surface" => {
                    println!("losing the surface");
                    if let Some(window) = first(windows) {
                        window.lose_surface();
                    }
                }
                "window" => self.open_window(ui, windows),
                command if command.starts_with("close ") => {
                    let number = command["close ".len()..].trim().parse::<u32>();
                    match number
                        .ok()
                        .and_then(|number| windows.get_mut(TargetId(number)))
                    {
                        Some(window) => {
                            println!("closing window {}", window.target().0);
                            window.close();
                        }
                        None => eprintln!("no such window: {command:?}"),
                    }
                }
                command if command.starts_with("where ") => {
                    println!("{}", place(ui, command["where ".len()..].trim()));
                }
                command @ ("fill" | "unfill" | "maximize" | "restore" | "minimize" | "front") => {
                    if let Some(window) = first(windows) {
                        println!("{}", ask(window, command));
                    }
                }
                "paste" => {
                    // Its answer is an action, at a later step.
                    let _ = ui.read_clipboard();
                }
                command if command.starts_with("paste after ") => {
                    ui.write_clipboard(&command["paste after ".len()..]);
                    let _ = ui.read_clipboard();
                }
                command if command.starts_with("copy ") => {
                    println!("copying");
                    let text = &command["copy ".len()..];
                    match text.strip_prefix("lines ").map(str::parse::<usize>) {
                        Some(Ok(count)) => {
                            let lines: String = (0..count).map(|at| format!("{at}\n")).collect();
                            ui.write_clipboard(&lines);
                        }
                        _ => ui.write_clipboard(text),
                    }
                }
                command if command.starts_with("quit with ") => {
                    println!("copying and closing");
                    ui.write_clipboard(&command["quit with ".len()..]);
                    for window in windows.iter_mut() {
                        window.close();
                    }
                }
                command if command.starts_with("closing with ") => {
                    println!("copying once asked to close");
                    self.copies_last = Some(command["closing with ".len()..].to_owned());
                }
                "stay" => {
                    println!("staying open");
                    self.stays = true;
                }
                "panic" => {
                    println!("panicking");
                    panic!("the application was made to panic by its command");
                }
                "keep" => {
                    println!("keeping its window");
                    self.keeps = true;
                }
                "spin" => {
                    println!("spinning");
                    self.spinning = true;
                    self.revision += 1;
                }
                "fields" => {
                    println!("showing the fields");
                    self.fields = true;
                    self.revision += 1;
                }
                command if command.starts_with("focus ") => {
                    let element = ui.element_by_path(command["focus ".len()..].trim());
                    if element.is_some() {
                        ui.set_focus(element);
                    }
                    println!("{}", element.map_or("nowhere", |_| "focusing"));
                }
                command if command.starts_with("holds ") => {
                    let element = ui.element_by_path(command["holds ".len()..].trim());
                    let text = element.and_then(|element| ui.field_text(element));
                    println!("holds {}", text.unwrap_or_default().replace('\n', "\\n"));
                }
                command if command.starts_with("write ") => {
                    println!("writing");
                    self.name = command["write ".len()..].to_owned();
                    self.revision += 1;
                }
                command if command.starts_with("set ") => {
                    let (path, text) = command["set ".len()..].split_once(' ').unwrap_or_default();
                    let element = ui.element_by_path(path);
                    if let Some(element) = element {
                        ui.set_value(element, text);
                    }
                    println!("{}", element.map_or("nowhere", |_| "setting"));
                }
                command if command.starts_with("title ") => {
                    println!("naming the window");
                    if let Some(window) = first(windows) {
                        window.set_title(&command["title ".len()..]);
                    }
                }
                command if command.starts_with("notify ") => {
                    println!("notifying");
                    ui.notify(Notification {
                        text: command["notify ".len()..].to_owned(),
                        ..Default::default()
                    });
                }
                "slow" => {
                    println!("slowing");
                    self.slow = true;
                }
                #[cfg(windows)]
                command @ ("cloak" | "uncloak") => {
                    let cloaks = command == "cloak";
                    println!("{}", if cloaks { "cloaking" } else { "uncloaking" });
                    if !cloak(cloaks) {
                        eprintln!("the window's cloak was refused");
                    }
                }
                other => eprintln!("unknown command: {other:?}"),
            }
        }
        // Taken without a window too: an agent's or a notification's would wait for the next one.
        let actions = ui.take_actions();
        let Some(window) = first(windows) else {
            return;
        };
        for ask in self.asks.receive.try_iter() {
            match ask {
                Ask::Front => {
                    println!("asking for the front");
                    window.bring_to_front();
                }
                Ask::Attention => {
                    println!("asking for attention");
                    window.request_attention();
                }
            }
        }
        let mut changed = false;
        let mut closing = Vec::new();
        #[cfg(feature = "agents")]
        let mut agents_pressed = false;
        for action in actions {
            let element = action.element;
            match action.kind {
                ActionKind::Press if element.is_some() && element == self.buttons.add => {
                    self.added += 1;
                    let name = if self.name.trim().is_empty() {
                        format!("Added {}", self.added)
                    } else {
                        self.name.trim().to_owned()
                    };
                    println!("added {name}");
                    self.rows.push(name);
                    changed = true;
                }
                ActionKind::Press if element.is_some() && element == self.buttons.remove => {
                    changed |= self.rows.pop().is_some();
                }
                ActionKind::Press if element.is_some() && element == self.buttons.about => {
                    self.open_dialog(ui);
                }
                // Listening is the person's choice alone: an agent's press of it does nothing.
                #[cfg(feature = "agents")]
                ActionKind::Press if element.is_some() && element == self.buttons.agents => {
                    agents_pressed |= !action.origin.is_agent();
                }
                ActionKind::Press
                    if element.is_some() && element == self.dialog.map(|(_, close)| close) =>
                {
                    self.close_dialog(ui);
                }
                ActionKind::Press
                    if let Some(&(target, ..)) = self
                        .others
                        .iter()
                        .find(|(.., close)| element == Some(*close)) =>
                {
                    closing.push(target);
                }
                ActionKind::Intent(Intent::Cancel) => self.close_dialog(ui),
                ActionKind::Committed(FieldValue::Text(name)) if element == self.buttons.name => {
                    self.name = name;
                }
                ActionKind::Run(call) => match call.name() {
                    "fullscreen" => {
                        self.filling_asked = true;
                        window.set_fullscreen(!window.fullscreen());
                    }
                    "front" => self.ask_later(ui, Ask::Front),
                    "attention" => self.ask_later(ui, Ask::Attention),
                    _ => {}
                },
                ActionKind::Resumed { suspended } => {
                    println!("resumed after {} s", suspended.as_secs());
                }
                ActionKind::ClipboardText { text, .. } => println!("{}", pasted(text.as_deref())),
                _ => {}
            }
        }
        if changed {
            self.revision += 1;
        }
        self.build(ui);
        self.tell_window(window);
        #[cfg(feature = "agents")]
        if agents_pressed {
            let listen = !windows.listens_for_agents();
            windows.listen_for_agents(listen);
            let told = if listen {
                "listening for agents"
            } else {
                "no longer listening for agents"
            };
            println!("{told}");
        }
        for target in closing {
            if let Some(window) = windows.get_mut(target) {
                println!("closing window {}", target.0);
                window.close();
            }
        }
    }

    fn close_requested(&mut self, ui: &mut Ui, _: &mut Windows, asked: Asked) -> Close {
        match asked {
            Asked::Window(target) if target != TargetId::MAIN => {
                println!("closing window {} asked", target.0);
            }
            _ => println!("closing asked"),
        }
        if let Some(text) = self.copies_last.take() {
            ui.write_clipboard(&text);
        }
        if self.keeps {
            Close::Keep
        } else {
            Close::Allow
        }
    }

    fn window_closed(&mut self, _: &mut Ui, _: &mut Windows, target: TargetId) {
        println!("window {} closed", target.0);
        self.others.retain(|(other, ..)| *other != target);
        // The first window's roots go with it: the main root, the list and the dialog.
        if target == TargetId::MAIN {
            self.root = None;
            self.list = None;
            self.dialog = None;
            self.buttons = Buttons::default();
        }
    }

    fn stays_open(&self) -> bool {
        self.stays
    }

    fn reopened(&mut self, ui: &mut Ui, windows: &mut Windows) {
        println!("reopened");
        self.open_window(ui, windows);
    }

    fn stop(&mut self, _: &mut Ui) {
        if self.panic_in.as_deref() == Some("stop") {
            panic!("the application was made to panic in its stop");
        }
        println!("stopped");
    }
}

impl Drop for Application {
    fn drop(&mut self) {
        println!("dropped");
    }
}

/// The first window still open: the one that the commands, the keys and the asks act on.
fn first(windows: &mut Windows) -> Option<&mut Window> {
    windows.iter_mut().next()
}

/// The line that tells what the clipboard gave.
fn pasted(text: Option<&str>) -> String {
    let Some(text) = text else {
        return "pasted nothing".to_owned();
    };
    let shown: String = text.chars().take(SHOWN).collect();
    format!("pasted {} {}", text.len(), shown.replace('\n', "\\n"))
}

/// Asks of `window` what `command` names: the line that tells it.
fn ask(window: &mut Window, command: &str) -> &'static str {
    match command {
        "fill" => {
            window.set_fullscreen(true);
            "filling"
        }
        "unfill" => {
            window.set_fullscreen(false);
            "unfilling"
        }
        "maximize" => {
            window.set_maximized(true);
            "maximizing"
        }
        "restore" => {
            window.set_maximized(false);
            "restoring"
        }
        "minimize" => {
            window.minimize();
            "minimizing"
        }
        _ => {
            window.bring_to_front();
            "asking for the front"
        }
    }
}

impl Application {
    /// Opens another window, its title and its button *Close* on a target of its own.
    fn open_window(&mut self, ui: &mut Ui, windows: &mut Windows) {
        let number = self.others.len() + 1;
        let target = windows.open(
            WindowSettings::new(format!("uwui application {number}"), "dev.uwui.Application")
                .size(360, 200),
        );
        let root = ui.add_root("other", RootSettings::on(target), |s| {
            s.direction(FlexDirection::Column)
        });
        let mut close = None;
        let shows = self.shows();
        ui.build(root, self.revision, |children| {
            close = Some(build_other(children, target, shows));
        });
        if let Some(close) = close {
            self.others.push((target, root, close));
        }
        println!("opened window {}", target.0);
    }

    /// Has `ask` sent after `ASK_AFTER`, and the step woken to take it.
    fn ask_later(&self, ui: &Ui, ask: Ask) {
        let (send, waker) = (self.asks.send.clone(), ui.waker().clone());
        std::thread::spawn(move || {
            std::thread::sleep(ASK_AFTER);
            if send.send(ask).is_ok() {
                waker.wake_by_ref();
            }
        });
    }

    /// Writes the window's size and state where they changed, once `F11` was pressed.
    fn tell_window(&mut self, window: &Window) {
        let now = (window.size(), window.fullscreen());
        if self.seen.replace(now) != Some(now) && self.filling_asked {
            let ([width, height], filling) = now;
            let state = if filling {
                "filling the display"
            } else {
                "windowed"
            };
            println!("window {width}x{height} {state}");
        }
    }

    /// What the commands had every window show more.
    fn shows(&self) -> Shows {
        Shows {
            progress: self.spinning,
            fields: self.fields,
        }
    }

    /// Builds the other windows' roots and the main root where what they show changed, and the
    /// list's rows that show.
    fn build(&mut self, ui: &mut Ui) {
        let shows = self.shows();
        for &(target, root, _) in &self.others {
            ui.build(root, self.revision, |children| {
                build_other(children, target, shows);
            });
        }
        let Some(root) = self.root else {
            return;
        };
        let (mut buttons, mut list) = (Buttons::default(), None);
        let count = self.rows.len();
        let name = self.name.as_str();
        ui.build(root, self.revision, |children| {
            build(children, name, count, shows, &mut buttons, &mut list);
        });
        if buttons.add.is_some() {
            self.buttons = buttons;
        }
        self.list = list.or(self.list);
        if let Some(list) = self.list {
            let rows = &self.rows;
            ui.build(list, self.revision, |children| {
                for row in children.rows() {
                    if let Some(name) = rows.get(row) {
                        let line = Element::container()
                            .style(|s| s.grow(1.0).padding_start(8.0).align_items(Align::Center))
                            .class("row");
                        children.add(row, line, |children| {
                            children.add("name", Element::label(name.as_str()), |_| {});
                        });
                    }
                }
            });
        }
    }

    /// Opens the dialog, a modal root over the window.
    fn open_dialog(&mut self, ui: &mut Ui) {
        if self.dialog.is_some() {
            return;
        }
        let settings = RootSettings {
            modal: true,
            ..RootSettings::on(TargetId::MAIN)
        };
        let root = ui.add_root("dialog", settings, |s| s.direction(FlexDirection::Column));
        let mut close = None;
        ui.build(root, 0, |children| {
            let scrim = Element::container()
                .style(|s| {
                    s.grow(1.0)
                        .justify(Justify::Center)
                        .align_items(Align::Center)
                })
                .class("scrim");
            children.add("scrim", scrim, |children| {
                let dialog = Element::container()
                    .style(|s| {
                        sized(s, 340.0, 140.0)
                            .direction(FlexDirection::Column)
                            .padding(20.0)
                            .row_gap(16.0)
                    })
                    .class("panel")
                    .role(Role::Dialog)
                    .named("about");
                children.add("dialog", dialog, |children| {
                    let text = "An application on uwui alone, in a window of its own.";
                    children.add("text", Element::label(text), |_| {});
                    let row = Element::container().style(|s| s.justify(Justify::End));
                    children.add("buttons", row, |children| {
                        let button = Element::button("Close").style(|s| sized(s, 88.0, 28.0));
                        close = Some(children.add("close", button, |_| {}));
                    });
                });
            });
        });
        self.dialog = close.map(|close| (root, close));
    }

    /// Closes the dialog, if it is open: the focus goes back to what held it.
    fn close_dialog(&mut self, ui: &mut Ui) {
        if let Some((root, _)) = self.dialog.take() {
            ui.remove(root);
        }
    }
}

/// What commands had the windows show more.
#[derive(Clone, Copy)]
struct Shows {
    /// The bar of progress without a share, with `spin`.
    progress: bool,
    /// The fields, with `fields`.
    fields: bool,
}

/// Builds another window's root, the window of `target`: its number, what it `shows` more, and its
/// button *Close*, which it answers.
fn build_other(children: &mut Children<'_>, target: TargetId, shows: Shows) -> ElementId {
    let mut close = None;
    let panel = Element::container()
        .style(|s| {
            s.grow(1.0)
                .direction(FlexDirection::Column)
                .padding(20.0)
                .row_gap(16.0)
        })
        .class("panel");
    children.add("panel", panel, |children| {
        let text = format!("Window {}", target.0);
        children.add("text", Element::label(text.as_str()), |_| {});
        if shows.fields {
            let field = Element::text_field("").style(|s| sized(s, 200.0, 28.0));
            children.add("name", field.named("other name"), |_| {});
        }
        if shows.progress {
            let progress = Element::progress(None).style(|s| sized(s, 88.0, 4.0));
            children.add("progress", progress, |_| {});
        }
        let button = Element::button("Close").style(|s| sized(s, 88.0, 28.0));
        close = Some(children.add("close", button, |_| {}));
    });
    close.expect("the panel's children are added at once")
}

/// The main root's elements: its bar and its list.
fn build(
    children: &mut Children<'_>,
    name: &str,
    count: usize,
    shows: Shows,
    buttons: &mut Buttons,
    list: &mut Option<ElementId>,
) {
    let window = Element::container()
        .style(|s| {
            s.direction(FlexDirection::Column)
                .grow(1.0)
                .min_height(Dimension::Pixels(0.0))
        })
        .class("window");
    children.add("window", window, |children| {
        let bar = Element::container()
            .style(|s| {
                s.height(Dimension::Pixels(44.0))
                    .padding(Sides::symmetric(12.0, 8.0))
                    .column_gap(8.0)
                    .align_items(Align::Center)
            })
            .class("bar")
            .role(Role::Toolbar)
            .named("bar");
        children.add("bar", bar, |children| {
            let button = |label| Element::button(label).style(|s| sized(s, 88.0, 28.0));
            buttons.add = Some(children.add("add", button("Add"), |_| {}));
            buttons.remove = Some(children.add("remove", button("Remove"), |_| {}));
            let field = Element::text_field(name)
                .style(|s| sized(s, 200.0, 28.0))
                .named("name");
            buttons.name = Some(children.add("name", field, |_| {}));
            buttons.about = Some(children.add("about", button("About"), |_| {}));
            #[cfg(feature = "agents")]
            {
                buttons.agents = Some(children.add("agents", button("Agents"), |_| {}));
            }
            if shows.progress {
                let progress = Element::progress(None).style(|s| sized(s, 88.0, 4.0));
                children.add("progress", progress, |_| {});
            }
        });
        if shows.fields {
            let row = Element::container()
                .style(|s| s.padding(12.0).column_gap(8.0))
                .class("bar");
            children.add("fields", row, |children| {
                let secret = Element::secret_field("").style(|s| sized(s, 200.0, 28.0));
                children.add("secret", secret.named("secret"), |_| {});
                let notes = Element::text_area("").style(|s| sized(s, 300.0, 64.0));
                children.add("notes", notes.named("notes"), |_| {});
            });
        }
        let panel = Element::container()
            .style(|s| s.grow(1.0).min_height(Dimension::Pixels(0.0)).padding(12.0))
            .class("panel");
        children.add("panel", panel, |children| {
            let element = Element::list(count, ROW).style(|s| s.grow(1.0));
            *list = Some(children.add_slot("list", element));
        });
    });
}

/// Where the middle of the element at `path` lies in its window's image, in pixels, and whether it
/// takes the person's input, as the last frame laid it out; `nowhere` where no such element shows.
fn place(ui: &Ui, path: &str) -> String {
    let found = ui
        .element_by_path(path)
        .and_then(|element| Some((ui.rect(element)?, ui.meaning_of(element)?)))
        // Added since the last frame, it lies nowhere yet.
        .filter(|(rect, _)| rect.width > 0.0 && rect.height > 0.0);
    let Some((rect, meaning)) = found else {
        return "nowhere".to_owned();
    };
    let taken = if meaning.state.disabled {
        "disabled"
    } else {
        "enabled"
    };
    format!(
        "at {:.0} {:.0} {taken}",
        rect.x + rect.width / 2.0,
        rect.y + rect.height / 2.0
    )
}

/// Cloaks the window of this thread, or shows it again, as Windows does to a window on another
/// virtual desktop: whether Windows took it.
#[cfg(windows)]
#[expect(unsafe_code, reason = "Win32's calls, through windows-sys")]
fn cloak(cloaks: bool) -> bool {
    use windows_sys::Win32::Foundation::{HWND, LPARAM};
    use windows_sys::Win32::Graphics::Dwm::{DWMWA_CLOAK, DwmSetWindowAttribute};
    use windows_sys::Win32::System::Threading::GetCurrentThreadId;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        EnumThreadWindows, GW_OWNER, GetWindow, IsWindowVisible,
    };
    use windows_sys::core::BOOL;

    /// Keeps the first window shown that no other window owns, and stops: the host's, not the
    /// hidden windows of the input method that Windows gives the same thread, which it owns.
    unsafe extern "system" fn host_window(window: HWND, found: LPARAM) -> BOOL {
        // SAFETY: a window that Windows names, live during the enumeration.
        let owned = unsafe { !GetWindow(window, GW_OWNER).is_null() };
        // SAFETY: as above.
        if owned || unsafe { IsWindowVisible(window) } == 0 {
            return 1;
        }
        // SAFETY: the value that `cloak` gives, live during the enumeration.
        unsafe { *(found as *mut HWND) = window };
        0
    }

    let mut window: HWND = std::ptr::null_mut();
    // SAFETY: a callback that writes the value given, which lives during the call.
    unsafe {
        EnumThreadWindows(
            GetCurrentThreadId(),
            Some(host_window),
            std::ptr::addr_of_mut!(window) as LPARAM,
        );
    }
    if window.is_null() {
        return false;
    }
    let value = BOOL::from(cloaks);
    // SAFETY: the program's own window, and a value of the attribute's size.
    let set = unsafe {
        DwmSetWindowAttribute(
            window,
            DWMWA_CLOAK as u32,
            std::ptr::addr_of!(value).cast(),
            size_of::<BOOL>() as u32,
        )
    };
    set == 0
}

fn sized(s: StyleBuilder, width: f32, height: f32) -> StyleBuilder {
    s.width(Dimension::Pixels(width))
        .height(Dimension::Pixels(height))
        .shrink(0.0)
}

/// Writes each event of `tracing`'s, from information up, on the standard error: a line of its level,
/// its place, then its fields. A program of one's own would take a library's, `tracing-subscriber`.
struct Told;

impl tracing::Subscriber for Told {
    fn enabled(&self, metadata: &tracing::Metadata<'_>) -> bool {
        *metadata.level() <= tracing::Level::INFO
    }

    fn event(&self, event: &tracing::Event<'_>) {
        struct Line(String);
        impl tracing::field::Visit for Line {
            fn record_debug(&mut self, field: &tracing::field::Field, value: &dyn Debug) {
                // Nothing of a line in memory can fail.
                let _ = match field.name() {
                    "message" => write!(self.0, " {value:?}"),
                    name => write!(self.0, " {name}={value:?}"),
                };
            }
        }
        let metadata = event.metadata();
        let mut line = Line(format!("{} {}:", metadata.level(), metadata.target()));
        event.record(&mut line);
        eprintln!("{}", line.0);
    }

    // Its host opens no span.
    fn new_span(&self, _: &tracing::span::Attributes<'_>) -> tracing::span::Id {
        tracing::span::Id::from_u64(1)
    }
    fn record(&self, _: &tracing::span::Id, _: &tracing::span::Record<'_>) {}
    fn record_follows_from(&self, _: &tracing::span::Id, _: &tracing::span::Id) {}
    fn enter(&self, _: &tracing::span::Id) {}
    fn exit(&self, _: &tracing::span::Id) {}
}

fn main() {
    if cfg!(debug_assertions) {
        // The first of the process: none can have been set before.
        let _ = tracing::subscriber::set_global_default(Told);
    }
    let mut fonts = Fonts::new();
    look::register_fonts(&mut fonts);
    let look = Look {
        fonts,
        sheets: vec![look::style_sheet()],
        themes: look::themes(Colors::Dark, Density::Comfortable),
    };
    let window = WindowSettings::new("uwui application", "dev.uwui.Application")
        .version(env!("CARGO_PKG_VERSION"))
        .size(720, 480)
        .min_size(480, 320);
    let mut application = Application::default();
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let mut given = arguments.iter().map(String::as_str);
    while let Some(argument) = given.next() {
        match (
            argument,
            argument.eq("--panic-in").then(|| given.next()).flatten(),
        ) {
            ("--commands", _) => application.commands = Commands::Asked,
            ("--full-screen", _) => application.opens_full_screen = true,
            (_, Some(call @ ("start" | "stop"))) => application.panic_in = Some(call.to_owned()),
            _ => {
                eprintln!(
                    "usage: application [--commands] [--full-screen] [--panic-in start|stop]"
                );
                std::process::exit(2);
            }
        }
    }
    uwui_desktop::run(look, window, application);
}
