//! The editor's interface: its hierarchy over a world of 100 000 entities
//! (`docs/adr/0167-the-hierarchy.md`), in the editor's look, and its whole window on *Hunna Wood*'s
//! zone and on levels of 10 000 and 100 000 entities (`docs/adr/0186-counters-and-ratios-in-ci.md`).

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use slime_editor::{Hierarchy, InterfaceFrame, Offscreen};
use slime_gfx::Gpu;
use slime_look::{self as look, Colors, Density};
use slime_world::{Name, World};
use uwui::agents::consent::Mark;
use uwui::agents::{Condition, Presence, Waited, Waits};
use uwui::host::{Person, TargetId, TargetSize};
use uwui::shortcuts::Shortcuts;
use uwui::style::{Dimension, FlexDirection};
use uwui::text::Fonts;
use uwui::tree::{Role, RootSettings, Ui};
use uwui_agent::{Agent, Attached, Named};

use crate::allocations::counted;
use crate::measure::{Context, Row, timed};
use crate::play::{copy, fresh, yard_with};
use crate::ui::{RUNS, still_counters, times};

/// What the editor reads at its start, each apart: its look's style sheet and themes, its own table
/// of shortcuts with Blender's way laid over it, and its default layout, read strictly, as the
/// layout that it keeps is. Counted: the allocations of each reading.
pub fn documents(context: &mut Context) -> Result<Vec<Row>, String> {
    let runs = context.runs(RUNS);
    let mut fonts = Fonts::new();
    look::register_fonts(&mut fonts);
    let mut ui = Ui::new(fonts);
    let sheets = [look::style_sheet()];
    // Each reading gives the other colors, as a change of theme does: a style that nothing changes
    // is not read again.
    let mut light = false;
    let mut read_look = |ui: &mut Ui| {
        light = !light;
        let colors = if light { Colors::Light } else { Colors::Dark };
        ui.set_style(&sheets, &look::themes(colors, Density::Comfortable))
            .expect("the look's documents are valid");
    };
    read_look(&mut ui);
    read_look(&mut ui);
    let ((), look_read) = counted(|| read_look(&mut ui));

    let tables = [
        Shortcuts::from_text("editor.keys.kdl", slime_editor::SHORTCUTS),
        Shortcuts::from_text("editor-blender.keys.kdl", slime_editor::BLENDER_SHORTCUTS),
    ];
    ui.set_actions(Arc::clone(slime_editor::actions()));
    ui.set_gestures(slime_editor::GESTURES);
    let read_shortcuts = |ui: &mut Ui| {
        ui.set_shortcuts(&tables)
            .expect("the editor's shortcuts are valid");
    };
    let ((), shortcuts_read) = counted(|| read_shortcuts(&mut ui));

    let read_layout = || {
        let layout = uwui::dock::read(
            "editor.layout.kdl",
            slime_editor::DEFAULT_LAYOUT,
            uwui::dock::Reading::Strict,
        );
        layout.expect("the editor's default layout is valid")
    };
    let (_, layout_read) = counted(read_layout);

    let mut rows = vec![
        Row::count(
            "allocations of reading the look's documents",
            look_read.calls,
        ),
        Row::count(
            "allocations of reading the editor's tables of shortcuts",
            shortcuts_read.calls,
        ),
        Row::count(
            "allocations of reading the editor's default layout",
            layout_read.calls,
        ),
    ];
    rows.extend(Row::times(
        "the look's documents read, its sheet and its themes, by `Ui::set_style`",
        &times(runs, || read_look(&mut ui)),
    ));
    rows.extend(Row::times(
        "the editor's tables of shortcuts read, its own and Blender's way, by `Ui::set_shortcuts`",
        &times(runs, || read_shortcuts(&mut ui)),
    ));
    rows.extend(Row::times(
        "the editor's default layout read, strictly, by `uwui::dock::read`",
        &times(runs, read_layout),
    ));
    Ok(rows)
}

/// The hierarchy over 100 000 named entities, 1 000 roots of 99 children each, every root
/// unfolded, as it is first built: a frame standing still, one scrolled by a row, one after an
/// entity was renamed, which builds the rows in sight again, one that runs a search over every
/// name, and one after an entity was spawned, which makes the rows again.
pub fn hierarchy(context: &mut Context) -> Result<Vec<Row>, String> {
    let runs = context.runs(RUNS);
    const ROOTS: usize = 1_000;
    const CHILDREN: usize = 99;
    let mut world = World::new();
    let mut renamed = None;
    for root in 0..ROOTS {
        let parent = world.spawn();
        world.insert(parent, Name(format!("group {root}")));
        for child in 0..CHILDREN {
            let entity = world.spawn();
            world.insert(entity, Name(format!("entity {root}.{child}")));
            world
                .set_parent(entity, Some(parent))
                .map_err(|error| error.to_string())?;
            renamed.get_or_insert(entity);
        }
    }
    let renamed = renamed.ok_or("no entity")?;
    let mut fonts = Fonts::new();
    look::register_fonts(&mut fonts);
    let mut ui = Ui::new(fonts);
    ui.set_style(
        &[look::style_sheet()],
        &look::themes(Colors::Dark, Density::Comfortable),
    )
    .map_err(|error| error.to_string())?;
    let size = TargetSize::new([340, 1000], 1.0).expect("a size");
    ui.set_target_size(TargetId::MAIN, size);
    let root = ui.add_root("main", RootSettings::on(TargetId::MAIN), |s| {
        s.direction(FlexDirection::Column)
    });
    let mut slot = None;
    ui.build(root, 0, |children| {
        let content = uwui::tree::Element::container().style(|s| {
            s.direction(FlexDirection::Column)
                .grow(1.0)
                .min_height(Dimension::Pixels(0.0))
        });
        slot = Some(children.add_slot("hierarchy", content));
    });
    let slot = slot.ok_or("no slot")?;
    let mut hierarchy = Hierarchy::default();
    let frame = |ui: &mut Ui, world: &World, hierarchy: &mut Hierarchy| {
        hierarchy.build(ui, slot, world, &[], Instant::now());
        ui.frame(TargetId::MAIN)
    };
    // The first frames make the rows and lay the list out, the next builds the rows that it shows.
    for _ in 0..3 {
        frame(&mut ui, &world, &mut hierarchy);
    }
    let still = times(runs, || frame(&mut ui, &world, &mut hierarchy));
    let counters = still_counters(|| frame(&mut ui, &world, &mut hierarchy));
    let list = ui
        .meaning()
        .into_iter()
        .find(|meaning| meaning.name == "hierarchy")
        .ok_or("no list")?
        .id;
    let mut offset = 0.0;
    let scrolled = times(runs, || {
        offset += 22.0;
        ui.scroll_to(list, [0.0, offset]);
        frame(&mut ui, &world, &mut hierarchy);
    });
    let mut number = 0;
    let renaming = times(runs, || {
        number += 1;
        world.insert(renamed, Name(format!("renamed {number}")));
        frame(&mut ui, &world, &mut hierarchy);
    });
    // The search, once the typing paused: every name read, the rows found made and built.
    let mut number = 0;
    let searched = times(runs, || {
        number += 1;
        let paused = Instant::now() - slime_editor::SEARCH_PAUSE;
        hierarchy.set_search(&format!("entity {}", number % 10), paused);
        frame(&mut ui, &world, &mut hierarchy);
    });
    hierarchy.set_search("", Instant::now() - slime_editor::SEARCH_PAUSE);
    frame(&mut ui, &world, &mut hierarchy);
    let spawned = times(runs, || {
        world.spawn();
        frame(&mut ui, &world, &mut hierarchy);
    });
    // The pointer moved from a row to the next and back, each move hovering another row: what a
    // host pays for each move that it gives, before the frame. Rows below the agents' mark, which
    // stands over the first ones while it shows and would take the pointer from them.
    let (first, second) = match ui.children(list).get(9..11) {
        Some([first, second]) => (*first, *second),
        _ => return Err("too few rows in sight".to_owned()),
    };
    let centre = |ui: &Ui, row| {
        ui.rect(row)
            .map(|rect| [rect.x + rect.width / 2.0, rect.y + rect.height / 2.0])
            .ok_or("a row not laid out")
    };
    let points = [centre(&ui, first)?, centre(&ui, second)?];
    let mut turn = 0;
    let mut move_pointer = |ui: &mut Ui| {
        turn += 1;
        let [x, y] = points[turn % 2];
        ui.pointer_moved(x, y);
    };
    move_pointer(&mut ui);
    let ((), moved) = counted(|| move_pointer(&mut ui));
    let moves = times(runs, || move_pointer(&mut ui));
    let read = waits_read(
        &mut ui,
        &mut world,
        renamed,
        list,
        &mut |ui, world| {
            frame(ui, world, &mut hierarchy);
        },
        &mut move_pointer,
    )?;
    let mut rows = counters;
    rows.extend(read);
    rows.push(Row::count(
        "allocations of a pointer's move to another row",
        moved.calls,
    ));
    rows.push(Row::count(
        "bytes allocated by a pointer's move to another row",
        moved.taken,
    ));
    rows.extend(Row::times("a frame standing still", &still));
    rows.extend(Row::times("a frame scrolled by a row", &scrolled));
    rows.extend(Row::times("a frame after an entity was renamed", &renaming));
    rows.extend(Row::times(
        "a frame that runs a search, once the typing paused",
        &searched,
    ));
    rows.extend(Row::times(
        "a frame after an entity was spawned, the rows made again",
        &spawned,
    ));
    rows.extend(Row::times("a pointer's move to another row", &moves));
    Ok(rows)
}

/// The elements that the checks of waits held on the hierarchy read, and what each check
/// allocates
/// (`docs/adr/0312-waits-on-elements-kept-by-uwui-a-reader-for-waits-reads-what-a-condition-reads.md`):
/// an absence of every row whose name holds `entity`, which keeps the rows in sight, and a
/// presence of a button that never comes, held with the list at its top; each checked after a
/// frame standing still, a pointer's move to another row, an entity in sight renamed, and a frame
/// scrolled by a row. Measured after the
/// other series, so that the waits' reader changes none of their counters.
fn waits_read(
    ui: &mut Ui,
    world: &mut World,
    renamed: slime_world::Entity,
    list: uwui::tree::ElementId,
    frame: &mut dyn FnMut(&mut Ui, &World),
    move_pointer: &mut dyn FnMut(&mut Ui),
) -> Result<Vec<Row>, String> {
    // Back at the top, where the renamed entity's row shows; the rows that show are built, then
    // the pointer's hover follows them.
    ui.scroll_to(list, [0.0, 0.0]);
    for _ in 0..3 {
        frame(ui, world);
    }
    let mut waits = Waits::default();
    let wanted = |role, name: &str, presence| Condition {
        role: Some(role),
        name: name.to_owned(),
        holding: Vec::new(),
        lacking: Vec::new(),
        presence,
    };
    for condition in [
        wanted(Role::TreeItem, "entity", Presence::Absent),
        wanted(Role::Button, "never", Presence::Present),
    ] {
        match waits.wait(ui, TargetId::MAIN, condition, None) {
            Ok(Waited::Held(_)) => {}
            other => return Err(format!("a wait not held: {other:?}")),
        }
    }
    let mut rows = Vec::new();
    let mut checked = |ui: &mut Ui, world: &World, what: &str| {
        frame(ui, world);
        let (check, taken) = counted(|| waits.check(ui, TargetId::MAIN));
        if !check.met.is_empty() {
            return Err(format!("a wait met after {what}"));
        }
        rows.push(Row::count(
            format!("elements that the waits read after {what}"),
            check.visited,
        ));
        rows.push(Row::count(
            format!("allocations of the waits' check after {what}"),
            taken.calls,
        ));
        Ok(())
    };
    checked(ui, world, "a frame standing still")?;
    move_pointer(ui);
    checked(ui, world, "a pointer's move to another row")?;
    world.insert(renamed, Name("entity renamed".to_owned()));
    checked(ui, world, "an entity renamed")?;
    ui.scroll_to(list, [0.0, 22.0]);
    checked(ui, world, "a frame scrolled by a row")?;
    // The checks after a pointer's move and after a scroll by a row, each timed without a
    // person's root, then with the agents' mark shown, which makes each element that a wait reads
    // walk up to its root (`Ui::is_persons`)
    // (`docs/adr/0321-m6d9a3a2-cut-in-five-agents-attach-through-sockets-and-pipes-asked-each-time-or-granted-marked-and-named-the-windowed-checks-in-yuna.md`).
    let mut scrolled_by = 0.0;
    let mut timed_checks = |ui: &mut Ui, scroll: bool| -> Result<(Vec<Duration>, usize), String> {
        let mut checks = Vec::with_capacity(4 * RUNS);
        let mut visited = 0;
        for _ in 0..4 * RUNS {
            if scroll {
                scrolled_by = 22.0 - scrolled_by;
                ui.scroll_to(list, [0.0, scrolled_by]);
            } else {
                move_pointer(ui);
            }
            frame(ui, world);
            let start = Instant::now();
            let check = waits.check(ui, TargetId::MAIN);
            checks.push(start.elapsed());
            if !check.met.is_empty() {
                return Err("a wait met".to_owned());
            }
            visited = check.visited;
        }
        Ok((checks, visited))
    };
    let moved = timed_checks(ui, false)?;
    let scrolled = timed_checks(ui, true)?;
    let mut mark = Mark::new();
    let attached = Attached {
        agent: Agent {
            agent: Named::new("an agent", "1"),
            client: Named::new("an MCP server", "1"),
            executable: Some("/usr/bin/an-mcp-server".to_owned()),
            session: 1,
        },
        granted: false,
        level: slime_channel::Level::Act,
        asked_to_act: false,
    };
    mark.show(ui, TargetId::MAIN, &[attached]);
    let moved_marked = timed_checks(ui, false)?;
    let scrolled_marked = timed_checks(ui, true)?;
    mark.show(ui, TargetId::MAIN, &[]);
    for (what, (times, _)) in [
        ("after a pointer's move to another row", &moved),
        ("after a frame scrolled by a row", &scrolled),
    ] {
        rows.extend(Row::times(&format!("the waits' check {what}"), times));
    }
    for (what, (times, visited)) in [
        ("after a pointer's move to another row", &moved_marked),
        ("after a frame scrolled by a row", &scrolled_marked),
    ] {
        rows.extend(Row::times(
            &format!("the waits' check {what}, the agents' mark shown"),
            times,
        ));
        rows.push(Row::count(
            format!("elements that the waits read {what}, the agents' mark shown"),
            *visited,
        ));
    }
    waits.clear(Some(ui));
    Ok(rows)
}

/// The editor's window at the high tier's screen, 3840 × 2160, in logical pixels at scale 2
/// (`docs/quality-bar.md`).
const SCREEN: [u32; 2] = [1920, 1080];
const SCALE: f32 = 2.0;

/// How many times the cost of the editor's interface may grow from a level of 10 000 entities to
/// one of 100 000: the quality bar's ratio of the editor's interface (`docs/quality-bar.md`),
/// which `--counters` checks.
const AT_100K: f64 = 1.5;

/// The editor's whole interface on *Hunna Wood*'s zone, cooked in `target/cooked/hunnawood`, as
/// its editor's program opens it, at the high tier's screen: the counters of a frame standing
/// still, and the CPU of a frame standing still, of one after the selection changed and of one
/// after a step: whole, the core's part, then the interface built, styled, laid out and gathered,
/// then drawn through the canvas, and its part building the interface.
pub fn window_zone(context: &mut Context) -> Result<Vec<Row>, String> {
    let root = Context::root();
    let cooked = root.join("target/cooked/hunnawood");
    if !cooked.join(slime_assets::MANIFEST_FILE).is_file() {
        return Err(format!(
            "{} holds no cooked zone: fetch it with `scripts/fetch-assets.sh zone/`, then cook it \
             with `cargo run --release -p slime-cook -- cook games/hunnawood/assets/zone \
             target/cooked/hunnawood`",
            cooked.display()
        ));
    }
    let directory = fresh("editor-window-zone")?;
    let level = copy(
        &root.join("games/hunnawood/assets/zone/zone.scene"),
        &directory,
    )?;
    let mut window = open(
        context,
        &hunnawood_editor::program(),
        &level,
        &cooked,
        &directory,
    )?;
    let mut rows = settle(&context.gpu, &mut window, "zone/lantern 1", "")?;
    let [frames] = series(&context.gpu, &mut [window], context.runs(RUNS))?;
    rows.extend(frame_rows(&frames, ""));
    Ok(rows)
}

/// The editor's whole interface on the examples' yard with 10 000, then 100 000 entities more,
/// under one parent for every hundred, at the high tier's screen, both windows open and their
/// frames in turn, so that what slows the machine meanwhile slows both: the counters and times of
/// [`window_zone`] at each, and the ratio of the time of each kind's interface built at 100 000 to
/// its time at 10 000, which the quality bar bounds and `--counters` checks, its series kept whole.
/// The core's part and the canvas's draw are left out of the ratio: the first runs the fixed steps
/// over the whole world, as a game's does, and the second does not grow with the level.
pub fn window_entities(context: &mut Context) -> Result<Vec<Row>, String> {
    let assets = Context::root().join("target/benches/sample");
    context.sample()?;
    let program = slime_editor::Program {
        name: "editor",
        level: PathBuf::new(),
        key: "yard",
        assets: assets.clone(),
        sources: None,
        register: |_| {},
        lighting: slime_editor::Lighting::default(),
        play: None,
        build: None,
        layout: None,
    };
    let sizes = [(10_000, ", 10k"), (100_000, ", 100k")];
    let mut rows = Vec::new();
    let mut windows = Vec::new();
    for (entities, name) in sizes {
        let directory = fresh(&format!("editor-window-{}", &name[2..]))?;
        let level = yard_with(&directory, entities)?;
        let mut window = open(context, &program, &level, &assets, &directory)?;
        rows.extend(settle(&context.gpu, &mut window, "yard/sample", name)?);
        windows.push(window);
    }
    let windows: &mut [Offscreen; 2] = windows
        .as_mut_slice()
        .try_into()
        .map_err(|_| "two windows")?;
    let [smaller, larger] = series(&context.gpu, windows, RUNS)?;
    for ((_, name), frames) in sizes.iter().zip([&smaller, &larger]) {
        rows.extend(frame_rows(frames, name));
    }
    for (kind, (smaller, larger)) in FRAMES.iter().zip(smaller.iter().zip(&larger)) {
        let built = |frames: &[Timed]| -> Vec<Duration> {
            frames.iter().map(|frame| frame.built).collect()
        };
        rows.push(Row::ratio(
            format!("{kind}: its interface built at 100 000 entities to at 10 000"),
            &built(larger),
            &built(smaller),
            AT_100K,
        ));
    }
    Ok(rows)
}

/// What the frames of [`series`] follow, in the order of its series of times.
const FRAMES: [&str; 3] = [
    "a frame standing still",
    "a frame after the selection changed",
    "a frame after a step",
];

/// The editor's `program` opened on `level` and `assets`, its journal in `directory`, at the high
/// tier's screen, on the benchmarks' GPU.
fn open(
    context: &Context,
    program: &slime_editor::Program,
    level: &Path,
    assets: &Path,
    directory: &Path,
) -> Result<Offscreen, String> {
    let arguments = [
        "--level".into(),
        level.as_os_str().to_owned(),
        "--assets".into(),
        assets.as_os_str().to_owned(),
        "--journal".into(),
        directory.join("journal").into_os_string(),
    ];
    Offscreen::open(program, arguments, &context.gpu, SCREEN, SCALE)
}

/// One frame of the editor's window, timed: what its interface did, its CPU whole, its part
/// building, styling, laying out and gathering the interface, and the allocations of that part.
struct Timed {
    frame: InterfaceFrame,
    whole: Duration,
    built: Duration,
    allocations: u64,
}

/// A frame of `window`, the core's part, then its interface built then drawn through the canvas,
/// timed, then waited for on the GPU. The allocations are those of the interface built alone: the
/// core's part runs fixed steps by the clock, and the draw allocates in the GPU's driver, both of
/// which vary from one machine to another.
fn timed_frame(gpu: &Gpu, window: &mut Offscreen) -> Result<Timed, String> {
    let (((frame, built, allocations), drawn), whole) = timed(|| {
        window.update();
        let ((frame, built), allocations) = counted(|| timed(|| window.frame()));
        ((frame, built, allocations.calls), window.draw())
    });
    drawn?;
    gpu.wait_idle().map_err(|error| error.to_string())?;
    Ok(Timed {
        frame,
        whole,
        built,
        allocations,
    })
}

/// Selects the entity `selected` of `window`, by its persistent identity, and runs frames until
/// nothing is left to do: the counters of a frame standing still then, `name` after what each
/// counts.
fn settle(
    gpu: &Gpu,
    window: &mut Offscreen,
    selected: &str,
    name: &str,
) -> Result<Vec<Row>, String> {
    window.select(&[selected])?;
    // The first frames build every panel and lay them out, the next build the rows that lists
    // show, the last leave nothing to do.
    for _ in 0..4 {
        timed_frame(gpu, window)?;
    }
    let still = timed_frame(gpu, window)?;
    Ok(vec![
        Row::count(format!("elements{name}"), still.frame.stats.elements),
        Row::count(
            format!("elements visited by a frame standing still{name}"),
            still.frame.stats.visited,
        ),
        Row::count(
            format!("items of a frame standing still{name}"),
            still.frame.items,
        ),
        Row::count(
            format!("allocations of a frame standing still{name}"),
            still.allocations,
        ),
    ])
}

/// `runs` frames of each kind of [`FRAMES`] in each of `windows`, the windows in turn at each
/// frame: the selection moves to the next row of the hierarchy and back, and a step nudges what is
/// selected, then is undone. Gives the frames of each kind, in each window.
fn series<const N: usize>(
    gpu: &Gpu,
    windows: &mut [Offscreen; N],
    runs: usize,
) -> Result<[[Vec<Timed>; 3]; N], String> {
    let mut frames: [[Vec<Timed>; 3]; N] = std::array::from_fn(|_| Default::default());
    for run in 0..runs {
        for (window, frames) in windows.iter_mut().zip(&mut frames) {
            frames[0].push(timed_frame(gpu, window)?);
        }
        let selection = if run % 2 == 0 {
            "hierarchy.next"
        } else {
            "hierarchy.previous"
        };
        for (window, frames) in windows.iter_mut().zip(&mut frames) {
            window.run(selection)?;
            frames[1].push(timed_frame(gpu, window)?);
        }
        for (window, frames) in windows.iter_mut().zip(&mut frames) {
            window.run("edit.nudge_right")?;
            frames[2].push(timed_frame(gpu, window)?);
        }
        for window in windows.iter_mut() {
            window.run("edit.undo")?;
            timed_frame(gpu, window)?;
        }
    }
    Ok(frames)
}

/// The rows of the times of `frames`, of each kind of [`FRAMES`], `name` after what each says.
fn frame_rows(frames: &[Vec<Timed>; 3], name: &str) -> Vec<Row> {
    let mut rows = Vec::new();
    for (kind, frames) in FRAMES.iter().zip(frames) {
        let whole: Vec<Duration> = frames.iter().map(|frame| frame.whole).collect();
        let built: Vec<Duration> = frames.iter().map(|frame| frame.built).collect();
        rows.extend(Row::times(&format!("{kind}, its CPU whole{name}"), &whole));
        rows.extend(Row::times(
            &format!("{kind}, its interface built, of it{name}"),
            &built,
        ));
    }
    rows
}
