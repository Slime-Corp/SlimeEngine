//! The interface of the `widgets` example, which its image tests draw too: a panel of the editor's
//! kind in the editor's look (`docs/adr/0148-widgets.md`), built without a GPU.
//!
//! A bar of three tabs chooses what the panel shows. *Inspector*: two panels side by side and the
//! handle between them, a list of 200 entities in the look's font of fixed width on the left, and
//! on the right, in a box that scrolls, sections that fold, of sliders and check boxes, the last
//! folded. *Console*: two panels one above the other, the lines of a log in a box that scrolls, and
//! check boxes that choose which of its levels show. *About*: the look's two fonts. A bar at the
//! bottom shows what the last action did. The program keeps the values of the sliders and the
//! check boxes, as the user changes them, and gives them back at each build: the interface keeps
//! what the user did as long as the program's values do not change. Which tab is chosen, which
//! section folded, where the handles stand and how far the boxes scroll are the interface's alone.
//!
//! The look's themes stack (`docs/adr/0149-the-looks-foundations.md`): T switches its colors,
//! dark, light and high contrast, D its density, A the accent, a theme of one value stacked after
//! the look's, and M the motion, the transitions or none.
//!
//! The rich widgets (`docs/adr/0151-rich-widgets.md`): a bar of tools under the menus, a control of
//! segments that chooses the tool, a button that toggles the snapping, a bar of progress of a cook
//! that goes on, and one without a share, which moves; a field of search over the list of
//! entities, which keeps the rows whose names hold what it holds; the position, a vector of three
//! fields, each with its axis's prefix, which drags it, in meters, which reads expressions and
//! units, `1m + 20cm`; the console's tab, with the count of its warnings and errors; the light's
//! section, whose header holds its type and a button that resets it; help over the material's
//! properties, a title and a text.
//!
//! A color well (`docs/adr/0152-the-dev-overlay-on-the-engines-interface.md`): the light's color,
//! whose picker opens below it.
//!
//! What the editor tells and finds (`docs/adr/0151-rich-widgets.md`): a notification as a level is
//! made or saved, Ctrl+N and Ctrl+S; the palette of commands, Ctrl+Shift+P, which finds every
//! command of the example by its name; the sheet of shortcuts, F1. *View* opens both.
//!
//! What opens over the panel (`docs/adr/0150-layers.md`): a bar of menus above the tabs, *File*,
//! with a submenu of recent levels, and *View*, which shows the floating panel of statistics, and
//! has a submenu of the look's colors; a menu of the entities' rows, at the pointer's second button
//! or Shift+F10; a list to choose the quality of shadows from, in the *Rendering* section; tooltips
//! on the tabs and on that list. The program builds the menus and the panel as their items are
//! pressed, and forgets them as the interface closes them.

use slime_app::uwui::{self, host::TargetId};
use slime_look::{self as look, Colors, Density};
use uwui::action::{ActionKind, FieldValue, Intent};
use uwui::color::Color;
use uwui::declaration::{Actions, Declaration};
use uwui::display::DisplayList;
use uwui::shortcuts::Shortcuts;
use uwui::style::{Align, Dimension, FlexDirection, Sides, StyleBuilder};
use uwui::text::Fonts;
use uwui::theme::Theme;
use uwui::tree::{
    Along, Children, Element, ElementId, ItemMark, Layer, LayoutDirection, Notification,
    NotificationKind, Place, Role, RootSettings, Side, Ui, Units,
};

/// The rows of the list of entities.
const ENTITIES: usize = 200;
/// What the entities of the list are, in turn.
const NAMES: [&str; 8] = [
    "torch", "camera", "sun", "rock", "tree", "chest", "door", "path",
];
/// The levels of the log's lines, which the console's check boxes show or hide.
const LEVELS: [&str; 3] = ["info", "warning", "error"];
/// The log's lines, by their levels, in turn.
const LINES: [(usize, &str); 6] = [
    (0, "loaded level yard.scene: 214 entities"),
    (0, "cooked 3 assets in 41 ms"),
    (
        1,
        "texture bark.png has no metadata file; cooked with defaults",
    ),
    (0, "shader canvas.wgsl compiled"),
    (2, "prefab lamp.scene names no mesh `shade`"),
    (0, "view main: 1280 x 800, 2 shadow cascades"),
];
/// The tabs' titles, and their tooltips.
const TABS: [&str; 3] = ["Inspector", "Console", "About"];
const TAB_TIPS: [&str; 3] = [
    "The entities and their properties",
    "What the engine told, by levels",
    "The look's fonts",
];
/// The qualities of shadows that the list to choose from offers.
const QUALITIES: [&str; 4] = ["Low", "Medium", "High", "Ultra"];
/// The levels that *File*'s submenu offers.
const RECENT: [&str; 3] = ["yard.scene", "lamp.scene", "zone.scene"];
/// The actions that the example declares, each its label and its name: what the palette finds, and
/// what the shortcuts and the menus run.
const COMMANDS: [(&str, &str); 11] = [
    ("New level", "new-level"),
    ("Open a level", "open"),
    ("Save the level", "save"),
    ("Quit", "quit"),
    ("Show or hide the statistics", "statistics"),
    ("Switch the colors", "switch-colors"),
    ("Switch the density", "switch-density"),
    ("Switch the accent", "switch-accent"),
    ("Less motion, or more", "switch-motion"),
    ("Command palette", "palette"),
    ("Keyboard shortcuts", "shortcuts"),
];
/// The tools that the control of segments chooses from.
const TOOLS: [&str; 3] = ["Move", "Turn", "Scale"];
/// The help of the properties that have some, as a program gives it from the documentation of
/// what a field edits: the property's label and its text.
const HELP: [(&str, &str); 3] = [
    (
        "roughness",
        "How rough the surface is: 0 reflects as a mirror, 1 scatters the light",
    ),
    (
        "metalness",
        "Whether the surface is a metal: 0 for none, 1 for a metal",
    ),
    (
        "emission",
        "The light that the surface gives off, in the color of its emissive texture",
    ),
];
/// The light's values as it starts, which its section's reset gives back.
const LIGHT: [f64; 2] = [2.5, 12.0];
/// The light's first color, a warm white.
const LIGHT_COLOR: Color = Color::linear(1.0, 0.72, 0.42);
/// The axes of the position, their prefixes and their classes.
const AXES: [(&str, &str); 3] = [("X", "axis-x"), ("Y", "axis-y"), ("Z", "axis-z")];
/// The accents that A goes through, by their names: the look's own first.
const ACCENTS: [(&str, &str); 4] = [
    ("blue", "#4C8DFF"),
    ("green", "#2BB673"),
    ("violet", "#9B7BFF"),
    ("amber", "#E8A33D"),
];
/// The keys that change the look, as a table of shortcuts names them.
const KEYS: &str = r#"
version 1
scope global {
    T switch-colors
    D switch-density
    A switch-accent
    M switch-motion
    Primary+N new-level
    Primary+O open
    Primary+Q quit
    Primary+S save
    Primary+Shift+P palette
    F1 shortcuts
}
"#;

/// A slider of the inspector: its label, its value, its bounds and its step.
struct Slider {
    label: &'static str,
    value: f64,
    min: f64,
    max: f64,
    step: f64,
}

/// A section of the inspector: its title, whether it opens folded, its sliders and its check boxes.
struct Section {
    title: &'static str,
    folded: bool,
    sliders: Vec<Slider>,
    checks: Vec<(&'static str, bool)>,
}

/// What a check box, a slider or the list to choose from gives its value to: a property of a
/// section of the inspector, by its section and its place there, a level of the console, or the
/// quality of shadows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Target {
    Property {
        section: usize,
        index: usize,
    },
    Level(usize),
    Quality,
    /// The tool chosen, the snapping, the field of search, an axis of the position.
    Tool,
    Snap,
    Search,
    Position(usize),
    /// The light's color.
    LightColor,
}

/// A menu that the program builds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Menu {
    File,
    View,
    Recent,
    Colors,
    /// The menu of the entity of the list's row.
    Entity(usize),
}

/// What an item of a menu does.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Item {
    /// The action that a shortcut runs too.
    Command(&'static str),
    /// Opens a submenu.
    Submenu(Menu),
    /// Opens a level of the recent ones.
    Recent(&'static str),
    /// Switches the look's colors.
    Colors(Colors),
    /// Renames, duplicates or deletes the entity of a row.
    Entity(&'static str, usize),
}

/// The interface, the values that the program keeps of it, and what its bar shows.
pub struct WidgetsPanel {
    pub ui: Ui,
    root: ElementId,
    /// The list of entities, while the inspector shows.
    list: Option<ElementId>,
    sections: Vec<Section>,
    /// Which levels of the log show.
    levels: [bool; 3],
    /// The sliders and the check boxes, by their elements, as the last build gave them.
    targets: Vec<(ElementId, Target)>,
    /// What the last action did, and the revision of what the interface shows of the program.
    last: String,
    revision: u64,
    /// The look's colors, density and accent, by its place in [`ACCENTS`].
    colors: Colors,
    density: Density,
    accent: usize,
    /// The quality of shadows, by its place in [`QUALITIES`].
    quality: usize,
    /// The tool chosen, by its place in [`TOOLS`], and whether moves snap.
    tool: usize,
    snap: bool,
    /// What the field of search holds, and the entities whose names hold it, by their numbers.
    query: String,
    matches: Vec<usize>,
    /// The position, by its axes.
    position: [f64; 3],
    /// The light's color.
    light_color: Color,
    /// The items of the bar of menus, by their menus, as the last build gave them.
    bar: Vec<(ElementId, Menu)>,
    /// The layers of the menus open, and their items, by what they do.
    menus: Vec<ElementId>,
    items: Vec<(ElementId, Item)>,
    /// The layer of the floating panel of statistics, while it is open.
    statistics: Option<ElementId>,
    /// The button that resets the light, as the last build gave it.
    reset: Option<ElementId>,
}

impl WidgetsPanel {
    /// The interface, laid out in `direction`. Its text is in the look's fonts alone, which hold
    /// every character that it shows, so that it draws the same on every machine.
    pub fn new(direction: LayoutDirection) -> Self {
        let mut fonts = Fonts::new();
        look::register_fonts(&mut fonts);
        let mut ui = Ui::new(fonts);
        let declared = COMMANDS.map(|(label, name)| {
            Declaration::new(name, label, "example")
                .described(format!("{label}, in the example's panel."))
                .for_agents()
        });
        ui.set_actions(Actions::new(declared).expect("the example's actions make a set"));
        ui.set_shortcuts(&[Shortcuts::from_text("widgets.keys", KEYS)])
            .expect("the example's shortcuts are valid");
        let settings = RootSettings {
            direction,
            ..RootSettings::on(TargetId::MAIN)
        };
        let root = ui.add_root("main", settings, column);
        let slider = |label, value, min, max, step| Slider {
            label,
            value,
            min,
            max,
            step,
        };
        let sections = vec![
            Section {
                title: "Transform",
                folded: false,
                sliders: vec![
                    slider("turn", 90.0, 0.0, 360.0, 15.0),
                    slider("scale", 1.0, 0.1, 4.0, 0.1),
                ],
                checks: Vec::new(),
            },
            Section {
                title: "Rendering",
                folded: false,
                sliders: Vec::new(),
                checks: vec![
                    ("visible", true),
                    ("casts shadows", true),
                    ("receives shadows", false),
                    ("drawn in reflections", true),
                ],
            },
            Section {
                title: "Material",
                folded: false,
                sliders: vec![
                    slider("roughness", 0.6, 0.0, 1.0, 0.05),
                    slider("metalness", 0.0, 0.0, 1.0, 0.05),
                    slider("emission", 0.0, 0.0, 8.0, 0.1),
                ],
                checks: vec![("two-sided", false)],
            },
            Section {
                title: "Light",
                folded: false,
                sliders: vec![
                    slider("intensity", 2.5, 0.0, 10.0, 0.1),
                    slider("range", 12.0, 0.0, 50.0, 1.0),
                ],
                checks: vec![("flickers", false)],
            },
            Section {
                title: "Audio",
                folded: false,
                sliders: vec![slider("volume", 0.8, 0.0, 1.0, 0.05)],
                checks: vec![("loops", true)],
            },
            Section {
                title: "Physics",
                folded: true,
                sliders: vec![slider("mass", 12.0, 0.0, 100.0, 0.5)],
                checks: vec![("kinematic", false)],
            },
        ];
        let mut panel = Self {
            ui,
            root,
            list: None,
            sections,
            levels: [true; 3],
            targets: Vec::new(),
            last: "f10 reaches the menus; tab and the arrows move, enter and space press; t, d, a \
                   and m change the look"
                .to_owned(),
            revision: 0,
            colors: Colors::Dark,
            density: Density::Comfortable,
            accent: 0,
            quality: 2,
            tool: 0,
            snap: true,
            query: String::new(),
            matches: (0..ENTITIES).collect(),
            position: [1.5, 0.0, -4.2],
            light_color: LIGHT_COLOR,
            bar: Vec::new(),
            menus: Vec::new(),
            items: Vec::new(),
            statistics: None,
            reset: None,
        };
        panel.style();
        panel
    }

    /// Shows the look in `colors` and `density`, as T and D switch them.
    pub fn set_look(&mut self, colors: Colors, density: Density) {
        self.colors = colors;
        self.density = density;
        self.style();
    }

    /// Styles the interface with the look's sheet and its themes, the accent's stacked after them.
    fn style(&mut self) {
        let mut themes = look::themes(self.colors, self.density);
        let (name, accent) = ACCENTS[self.accent];
        themes.push(Theme::from_text(
            format!("{name}.theme.kdl"),
            format!(
                "version {}\ncolor {{\n    accent \"{accent}\"\n}}\n",
                Theme::VERSION
            ),
        ));
        self.ui
            .set_style(&[look::style_sheet()], &themes)
            .expect("the look's documents are valid");
    }

    /// Does what the actions that the interface queued ask: each value that a slider or a check
    /// box gives kept, and told in the bar once committed. Gives whether the program is asked to
    /// stop: Escape, nothing focused.
    pub fn handle_actions(&mut self) -> bool {
        let mut stop = false;
        for action in self.ui.take_actions() {
            // What opens over the panel: a menu of the bar or of an entity, what an item of a menu
            // does, and a layer that the interface closed, forgotten.
            if let Some(id) = action.element {
                let bar = self
                    .bar
                    .iter()
                    .find(|&&(item, _)| item == id)
                    .map(|&(_, menu)| menu);
                let item = self
                    .items
                    .iter()
                    .find(|&&(each, _)| each == id)
                    .map(|&(_, item)| item);
                match (&action.kind, bar, item) {
                    (ActionKind::Press, Some(menu), _) => {
                        let place = Place::Beside {
                            element: id,
                            side: Side::Below,
                            along: Along::Start,
                        };
                        self.open_menu(place, menu);
                        continue;
                    }
                    (ActionKind::Press, None, Some(item)) => {
                        stop |= self.run(id, item);
                        continue;
                    }
                    (ActionKind::Dismissed, ..) => {
                        self.menus.retain(|&layer| layer != id);
                        let ui = &self.ui;
                        self.items.retain(|&(each, _)| ui.element(each).is_some());
                        continue;
                    }
                    (ActionKind::Press, ..) if Some(id) == self.reset => {
                        self.reset_light();
                        continue;
                    }
                    (&ActionKind::ContextMenu { at }, ..) => {
                        if let Some(row) = self.entity_row(id) {
                            self.open_menu(
                                Place::At {
                                    over: id,
                                    point: at,
                                },
                                Menu::Entity(row),
                            );
                        }
                        continue;
                    }
                    _ => {}
                }
            }
            let target = self
                .targets
                .iter()
                .find(|(id, _)| Some(*id) == action.element)
                .map(|&(_, target)| target);
            match (action.kind, target) {
                // The value shows beside its slider as the user drags it.
                (
                    ActionKind::Changed(FieldValue::Number(value)),
                    Some(Target::Property { section, index }),
                ) => {
                    self.sections[section].sliders[index].value = value;
                    self.revision += 1;
                }
                (
                    ActionKind::Committed(FieldValue::Number(value)),
                    Some(Target::Property { section, index }),
                ) => {
                    let label = self.sections[section].sliders[index].label;
                    self.tell(format!("{label} {value}"));
                }
                (ActionKind::Committed(FieldValue::Checked(checked)), Some(target)) => {
                    let label = match target {
                        Target::Property { section, index } => {
                            let check = &mut self.sections[section].checks[index];
                            check.1 = checked;
                            check.0
                        }
                        Target::Level(level) => {
                            self.levels[level] = checked;
                            LEVELS[level]
                        }
                        Target::Snap => {
                            self.snap = checked;
                            "snap"
                        }
                        // The others are no check box.
                        Target::Quality
                        | Target::Tool
                        | Target::Search
                        | Target::Position(_)
                        | Target::LightColor => continue,
                    };
                    self.tell(format!("{label} {}", if checked { "on" } else { "off" }));
                }
                (ActionKind::Committed(FieldValue::Chosen(quality)), Some(Target::Quality)) => {
                    self.quality = quality;
                    self.tell(format!("shadows {}", QUALITIES[quality].to_lowercase()));
                }
                (ActionKind::Committed(FieldValue::Chosen(tool)), Some(Target::Tool)) => {
                    self.tool = tool;
                    self.tell(format!("tool {}", TOOLS[tool].to_lowercase()));
                }
                // The list keeps the rows that match as the user types.
                (ActionKind::Changed(FieldValue::Text(query)), Some(Target::Search)) => {
                    self.search(query);
                }
                (ActionKind::Committed(FieldValue::Text(query)), Some(Target::Search)) => {
                    self.search(query);
                    let found = self.matches.len();
                    self.tell(format!("{found} entities found"));
                }
                (ActionKind::Changed(FieldValue::Number(value)), Some(Target::Position(axis))) => {
                    self.position[axis] = value;
                }
                (
                    ActionKind::Committed(FieldValue::Number(value)),
                    Some(Target::Position(axis)),
                ) => {
                    self.position[axis] = value;
                    let name = AXES[axis].0.to_lowercase();
                    self.tell(format!("position {name} {value}"));
                }
                (ActionKind::Changed(FieldValue::Color(color)), Some(Target::LightColor)) => {
                    self.light_color = color;
                }
                (ActionKind::Committed(FieldValue::Color(color)), Some(Target::LightColor)) => {
                    self.light_color = color;
                    let [r, g, b, _] = color.to_srgb8();
                    self.tell(format!("light color #{r:02x}{g:02x}{b:02x}"));
                }
                (ActionKind::Run(call), _) => stop |= self.command(call.name()),
                (ActionKind::Intent(Intent::Cancel), _) if action.element.is_some() => {
                    self.ui.set_focus(None);
                }
                (ActionKind::Intent(Intent::Cancel), _) => stop = true,
                _ => {}
            }
        }
        stop
    }

    /// Does the command of a shortcut, or of an item of a menu: switches the look's colors,
    /// density, accent or motion, makes a level, opens one, or quits. Gives whether the program is
    /// asked to stop.
    fn command(&mut self, command: &str) -> bool {
        let told = match command {
            "open" => {
                self.tell(command.replace('-', " "));
                return false;
            }
            // What the editor tells the user, in a notification.
            "new-level" | "save" => {
                let (kind, text) = match command {
                    "save" => (NotificationKind::Success, "yard.scene is saved"),
                    _ => (NotificationKind::Information, "A new level is made"),
                };
                self.ui.notify(Notification {
                    kind,
                    text: text.to_owned(),
                    ..Notification::default()
                });
                self.tell(command.replace('-', " "));
                return false;
            }
            "palette" => {
                self.ui.open_palette("Type a command");
                return false;
            }
            "shortcuts" => {
                self.ui.open_shortcut_sheet("Keyboard shortcuts");
                return false;
            }
            "statistics" => {
                self.toggle_statistics();
                return false;
            }
            "quit" => return true,
            "switch-colors" => {
                self.colors = match self.colors {
                    Colors::Dark => Colors::Light,
                    Colors::Light => Colors::HighContrast,
                    Colors::HighContrast => Colors::Dark,
                    // A set of colours that uwui gained: the panel goes back to its first.
                    _ => Colors::Dark,
                };
                format!("colors {:?}", self.colors)
            }
            "switch-density" => {
                self.density = match self.density {
                    Density::Comfortable => Density::Compact,
                    Density::Compact => Density::Comfortable,
                    // A density that uwui gained: the panel goes back to its first.
                    _ => Density::Comfortable,
                };
                format!("density {:?}", self.density)
            }
            "switch-accent" => {
                self.accent = (self.accent + 1) % ACCENTS.len();
                format!("accent {}", ACCENTS[self.accent].0)
            }
            "switch-motion" => {
                let mut preferences = self.ui.preferences().clone();
                let reduced = !preferences.reduced_motion;
                preferences.reduced_motion = reduced;
                self.ui.set_preferences(preferences);
                format!("motion {}", if reduced { "none" } else { "on" })
            }
            _ => return false,
        };
        self.style();
        self.tell(told.to_lowercase());
        false
    }

    /// Does what the item of a menu `id` does: gives whether the program is asked to stop.
    fn run(&mut self, id: ElementId, item: Item) -> bool {
        match item {
            Item::Command(command) => return self.command(command),
            Item::Submenu(menu) => {
                let place = Place::Beside {
                    element: id,
                    side: Side::End,
                    along: Along::Start,
                };
                self.open_menu(place, menu);
            }
            Item::Recent(level) => self.tell(format!("open {level}")),
            Item::Colors(colors) => {
                self.colors = colors;
                self.style();
                self.tell(format!("colors {colors:?}").to_lowercase());
            }
            Item::Entity(verb, row) => self.tell(format!("{verb} entity-{row:04}")),
        }
        false
    }

    /// The items of `menu`: each its label, its shortcut, its mark and what it does. A command's
    /// shortcut is its chord in the example's table, as the platform writes it
    /// (`Ui::command_chord`).
    fn entries(&self, menu: Menu) -> Vec<(String, String, ItemMark, Item)> {
        let entry = |label: &str, mark, item: Item| {
            let shortcut = match &item {
                Item::Command(command) => self.ui.command_chord(command).unwrap_or_default(),
                _ => String::new(),
            };
            (label.to_owned(), shortcut, mark, item)
        };
        match menu {
            Menu::File => vec![
                entry("New level", ItemMark::None, Item::Command("new-level")),
                entry("Open…", ItemMark::None, Item::Command("open")),
                entry("Save", ItemMark::None, Item::Command("save")),
                entry("Recent", ItemMark::Submenu, Item::Submenu(Menu::Recent)),
                entry("Quit", ItemMark::None, Item::Command("quit")),
            ],
            Menu::Recent => RECENT
                .iter()
                .map(|&level| entry(level, ItemMark::None, Item::Recent(level)))
                .collect(),
            Menu::View => vec![
                entry(
                    "Statistics",
                    ItemMark::Check(self.statistics.is_some()),
                    Item::Command("statistics"),
                ),
                entry("Colors", ItemMark::Submenu, Item::Submenu(Menu::Colors)),
                entry(
                    "Less motion",
                    ItemMark::Check(self.ui.preferences().reduced_motion),
                    Item::Command("switch-motion"),
                ),
                entry("Command palette…", ItemMark::None, Item::Command("palette")),
                entry(
                    "Keyboard shortcuts",
                    ItemMark::None,
                    Item::Command("shortcuts"),
                ),
            ],
            Menu::Colors => [
                ("Dark", Colors::Dark),
                ("Light", Colors::Light),
                ("High contrast", Colors::HighContrast),
            ]
            .into_iter()
            .map(|(label, colors)| {
                let mark = ItemMark::Check(self.colors == colors);
                entry(label, mark, Item::Colors(colors))
            })
            .collect(),
            Menu::Entity(row) => ["rename", "duplicate", "delete"]
                .into_iter()
                .map(|verb| {
                    let label = format!("{}{}", verb[..1].to_uppercase(), &verb[1..]);
                    entry(&label, ItemMark::None, Item::Entity(verb, row))
                })
                .collect(),
        }
    }

    /// Opens `menu` at `place`, in a layer that closes as the user leaves it.
    fn open_menu(&mut self, place: Place, menu: Menu) {
        let layer = Layer {
            place,
            modal: false,
            dismiss: true,
        };
        let layer = self.ui.open_layer("menu", layer, |s| s);
        let entries = self.entries(menu);
        let mut items = Vec::new();
        self.ui.build(layer, 0, |children| {
            children.add("menu", Element::menu(), |menu| {
                for (label, shortcut, mark, item) in entries {
                    // A line parts the command that ends the program from the others.
                    if item == Item::Command("quit") {
                        let line = Element::container().class("separator");
                        menu.add("separator", line, |_| {});
                    }
                    let element = Element::menu_item(label.as_str(), shortcut.as_str(), mark);
                    items.push((menu.add(label.as_str(), element, |_| {}), item));
                }
            });
        });
        self.menus.push(layer);
        self.items.extend(items);
    }

    /// Opens the floating panel of statistics over the window's bottom end, or closes it.
    fn toggle_statistics(&mut self) {
        if let Some(layer) = self.statistics.take() {
            self.ui.remove(layer);
            self.tell("statistics hidden".to_owned());
            return;
        }
        let place = Place::Floating {
            over: self.root,
            origin: [640.0, 330.0],
            size: [260.0, 140.0],
        };
        let layer = Layer {
            place,
            modal: false,
            dismiss: false,
        };
        let layer = self.ui.open_layer("statistics", layer, |s| s);
        self.ui.build(layer, 0, |children| {
            let panel = Element::floating_panel("Statistics", true).style(column);
            children.add("statistics", panel, |panel| {
                // Its lines scroll within the panel's size, which a larger text would overflow.
                let lines_box = Element::scroll().style(|s| filling(column(s)).row_gap(4.0));
                panel.add("lines", lines_box, |lines_box| {
                    let lines = [
                        ("entities", "entities        200"),
                        ("frame", "frame       16.6 ms"),
                        ("draws", "draw calls      412"),
                    ];
                    for (key, line) in lines {
                        lines_box.add(key, Element::label(line).class("fixed"), |_| {});
                    }
                });
            });
        });
        self.statistics = Some(layer);
        self.tell("statistics shown".to_owned());
    }

    /// The entity of the row of the list that holds `id`, by its number.
    fn entity_row(&self, id: ElementId) -> Option<usize> {
        let path = self.ui.path_text(id)?;
        let (_, row) = path.split_once("/list/#")?;
        let row: usize = row.split('/').next()?.parse().ok()?;
        self.matches.get(row).copied()
    }

    /// Gives the light its first values back.
    fn reset_light(&mut self) {
        if let Some(light) = self
            .sections
            .iter_mut()
            .find(|section| section.title == "Light")
        {
            for (slider, value) in light.sliders.iter_mut().zip(LIGHT) {
                slider.value = value;
            }
        }
        self.light_color = LIGHT_COLOR;
        self.tell("light reset".to_owned());
    }

    /// Keeps the entities whose names hold `query`, whatever its case.
    fn search(&mut self, query: String) {
        let lower = query.to_lowercase();
        self.matches = (0..ENTITIES)
            .filter(|&entity| entity_name(entity).contains(&lower))
            .collect();
        self.query = query;
        self.revision += 1;
    }

    /// Shows `what` in the bar, as the last thing done.
    fn tell(&mut self, what: String) {
        tracing::info!("{what}");
        self.last = what;
        self.revision += 1;
    }

    /// Builds what changed, lays the interface out at the size and scale that its host gave
    /// ([`Ui::set_target_size`]), and gives its display list.
    pub fn frame(&mut self) -> DisplayList {
        // The builder runs when what the program shows changes, and when a tab is chosen: what it
        // gives then replaces what it gave before.
        let mut built = None;
        let shown = Shown {
            sections: &self.sections,
            levels: self.levels,
            quality: self.quality,
            tool: self.tool,
            snap: self.snap,
            query: &self.query,
            found: self.matches.len(),
            position: self.position,
            light_color: self.light_color,
            last: &self.last,
        };
        self.ui.build(self.root, self.revision, |children| {
            built = Some(build(children, &shown));
        });
        if let Some(built) = built {
            self.list = built.list;
            self.targets = built.targets;
            self.bar = built.bar;
            self.reset = built.reset;
        }
        // The list's rows, in its slot, built when it shows others.
        if let Some(list) = self.list {
            let matches = &self.matches;
            self.ui.build(list, self.revision, |rows| {
                for row in rows.rows() {
                    let name = entity_name(matches[row]);
                    let line = Element::container()
                        .style(|s| s.padding_start(8.0).align_items(Align::Center));
                    rows.add(row, line, |line| {
                        let label = Element::label(name).class("fixed");
                        line.add("name", label, |_| {});
                    });
                }
            });
        }
        self.ui.frame(TargetId::MAIN).0
    }
}

/// What the interface shows of the program.
struct Shown<'a> {
    sections: &'a [Section],
    levels: [bool; 3],
    quality: usize,
    tool: usize,
    snap: bool,
    query: &'a str,
    found: usize,
    position: [f64; 3],
    light_color: Color,
    last: &'a str,
}

/// The elements that the program reads, as a build gave them.
#[derive(Default)]
struct Built {
    list: Option<ElementId>,
    targets: Vec<(ElementId, Target)>,
    bar: Vec<(ElementId, Menu)>,
    /// The button that resets the light, in its section's header.
    reset: Option<ElementId>,
}

/// Builds the interface: the bar of menus, the bar of tabs, the panel of the chosen one, and the
/// bar of what the last action did.
fn build(children: &mut Children<'_>, shown: &Shown<'_>) -> Built {
    let mut built = Built::default();
    let window = Element::container()
        .style(|s| column(s).grow(1.0).min_height(Dimension::Pixels(0.0)))
        .class("window");
    children.add("window", window, |children| {
        children.add("menus", Element::menu_bar(), |bar| {
            for (title, menu) in [("File", Menu::File), ("View", Menu::View)] {
                let item = Element::menu_item(title, "", ItemMark::Submenu);
                built.bar.push((bar.add(title, item, |_| {}), menu));
            }
        });
        tools(children, shown, &mut built);
        let tabs = children.add("tabs", Element::tab_bar(0), |tabs| {
            for (title, tip) in TABS.into_iter().zip(TAB_TIPS) {
                // The console's tab counts the warnings and the errors of its log.
                let tab = match title {
                    "Console" => Element::counted_tab(title, flagged_lines()),
                    _ => Element::tab(title),
                };
                tabs.add(title, tab.tooltip(tip), |_| {});
            }
        });
        let chosen = children.chosen(tabs);
        let panel = Element::container()
            .style(|s| {
                column(s)
                    .grow(1.0)
                    .min_height(Dimension::Pixels(0.0))
                    .padding(8.0)
            })
            .role(Role::TabPanel)
            .named(TABS[chosen]);
        children.add(TABS[chosen], panel, |children| match chosen {
            0 => inspector(children, shown, &mut built),
            1 => console(children, shown, &mut built),
            _ => about(children),
        });
        let status = Element::container()
            .style(|s| s.padding(Sides::symmetric(10.0, 4.0)))
            .class("bar");
        children.add("status", status, |children| {
            let label = Element::label(shown.last).class("muted");
            children.add("last", label, |_| {});
        });
    });
    built
}

/// The inspector: the list of entities and the sections of their properties, side by side.
fn inspector(children: &mut Children<'_>, shown: &Shown<'_>, built: &mut Built) {
    let split = Element::split(true, 0.32).style(filling).named("inspector");
    children.add("split", split, |panels| {
        let entities = Element::container()
            .style(|s| {
                column(s)
                    .padding(4.0)
                    .min_width(Dimension::Pixels(0.0))
                    .min_height(Dimension::Pixels(0.0))
            })
            .class("panel");
        panels.add("entities", entities, |children| {
            let search = Element::search_field(shown.query)
                .style(|s| s.margin_bottom(4.0))
                .named("search entities")
                .placeholder("Search entities");
            let id = children.add("search", search, |_| {});
            built.targets.push((id, Target::Search));
            let list = Element::list(shown.found, 22.0)
                .style(filling)
                .named("entities");
            built.list = Some(children.add_slot("list", list));
        });
        let properties = Element::scroll()
            .style(|s| {
                column(s)
                    .padding(8.0)
                    .row_gap(6.0)
                    .min_width(Dimension::Pixels(0.0))
                    .min_height(Dimension::Pixels(0.0))
            })
            .class("panel")
            .named("properties");
        panels.add("properties", properties, |children| {
            for (section_index, section) in shown.sections.iter().enumerate() {
                let element = Element::section(section.title, !section.folded)
                    .style(|s| column(s).row_gap(4.0));
                children.add(section.title, element, |children| {
                    if section.title == "Transform" {
                        position_row(children, shown.position, &mut built.targets);
                    }
                    // The light's header holds its type and a button that resets it.
                    if section.title == "Light" {
                        let slot = Element::section_header();
                        children.add("header", slot, |slot| {
                            let kind = Element::label("point light").class("muted");
                            slot.add("type", kind, |_| {});
                            let reset = Element::button("Reset")
                                .tooltip("Gives the light its first values back");
                            built.reset = Some(slot.add("reset", reset, |_| {}));
                        });
                        children.add(
                            "color",
                            Element::container()
                                .style(|s| s.column_gap(8.0).align_items(Align::Center)),
                            |row| {
                                let label = Element::label("color").style(|s| least_wide(s, 96.0));
                                row.add("label", label, |_| {});
                                let well = Element::color_well(shown.light_color)
                                    .style(|s| s.width(Dimension::Pixels(64.0)))
                                    .named("color");
                                built
                                    .targets
                                    .push((row.add("well", well, |_| {}), Target::LightColor));
                            },
                        );
                    }
                    for (index, slider) in section.sliders.iter().enumerate() {
                        let target = Target::Property {
                            section: section_index,
                            index,
                        };
                        built.targets.push((slider_row(children, slider), target));
                    }
                    for (index, &(label, checked)) in section.checks.iter().enumerate() {
                        let target = Target::Property {
                            section: section_index,
                            index,
                        };
                        let check = Element::check_box(label, checked);
                        built
                            .targets
                            .push((children.add(label, check, |_| {}), target));
                    }
                    if section.title == "Rendering" {
                        built
                            .targets
                            .push((quality_row(children, shown.quality), Target::Quality));
                    }
                });
            }
        });
    });
}

/// A row of a slider: its label, the slider, and its value in the font of fixed width; gives the
/// slider.
fn slider_row(children: &mut Children<'_>, slider: &Slider) -> ElementId {
    let mut id = None;
    children.add(
        slider.label,
        Element::container().style(|s| s.column_gap(8.0).align_items(Align::Center)),
        |children| {
            let label = Element::label(slider.label).style(|s| least_wide(s, 96.0));
            children.add("label", label, |_| {});
            let mut element = Element::slider(slider.value, slider.min, slider.max, slider.step)
                .style(filling)
                .named(slider.label);
            // Help over the property, from the documentation of what it edits.
            if let Some(&(_, text)) = HELP.iter().find(|(label, _)| *label == slider.label) {
                element = element.help(slider.label, text);
            }
            id = Some(children.add("slider", element, |_| {}));
            let value = Element::label(format!("{:.2}", slider.value))
                .style(|s| least_wide(s, 48.0))
                .class("fixed");
            children.add("value", value, |_| {});
        },
    );
    id.expect("added above")
}

/// The bar of tools under the menus: the control of segments that chooses the tool, the button
/// that toggles the snapping, and the bar of progress of a cook, at the bar's end.
fn tools(children: &mut Children<'_>, shown: &Shown<'_>, built: &mut Built) {
    let bar = Element::container()
        .style(|s| {
            s.padding(Sides::symmetric(8.0, 4.0))
                .column_gap(8.0)
                .align_items(Align::Center)
        })
        .class("bar");
    children.add("tools", bar, |children| {
        let segments = Element::segments(shown.tool).named("tool");
        let id = children.add("tool", segments, |segments| {
            for title in TOOLS {
                segments.add(title, Element::segment(title), |_| {});
            }
        });
        built.targets.push((id, Target::Tool));
        let snap = Element::toggle_button("Snap", shown.snap)
            .tooltip("Moves go by whole steps of the grid");
        built
            .targets
            .push((children.add("snap", snap, |_| {}), Target::Snap));
        children.add("space", Element::container().style(filling), |_| {});
        let cooking = Element::label("cooking textures").class("muted");
        children.add("cooking", cooking, |_| {});
        let progress = Element::progress(Some(0.65))
            .style(|s| wide(s, 120.0))
            .named("cooking textures");
        children.add("progress", progress, |_| {});
        // How far the search of the assets went is not known: its bar moves with the clock.
        let indexing = Element::label("indexing").class("muted");
        children.add("indexing", indexing, |_| {});
        let progress = Element::progress(None)
            .style(|s| wide(s, 60.0))
            .named("indexing");
        children.add("searching", progress, |_| {});
    });
}

/// The row of the position: its label and a field for each axis, its prefix the axis's, which
/// drags it; gives the fields to `targets`.
fn position_row(
    children: &mut Children<'_>,
    position: [f64; 3],
    targets: &mut Vec<(ElementId, Target)>,
) {
    let group = Element::container()
        .style(|s| s.column_gap(8.0).align_items(Align::Center))
        .named("position");
    children.add("position", group, |children| {
        let label = Element::label("position").style(|s| least_wide(s, 96.0));
        children.add("label", label, |_| {});
        for (axis, (&value, (prefix, class))) in position.iter().zip(AXES).enumerate() {
            let field = Element::number_field(value, 0.1)
                .style(filling)
                .prefix(prefix)
                .units(Units::Length)
                .class(class)
                .named(format!("position {}", prefix.to_lowercase()));
            targets.push((children.add(prefix, field, |_| {}), Target::Position(axis)));
        }
    });
}

/// The name of the entity `entity`, as the list shows it.
fn entity_name(entity: usize) -> String {
    format!("entity-{entity:04}  {}", NAMES[entity % NAMES.len()])
}

/// How many of the log's lines are warnings or errors.
fn flagged_lines() -> u64 {
    (0..40)
        .filter(|&number| LINES[number % LINES.len()].0 > 0)
        .count() as u64
}

/// A row of the list to choose the quality of shadows from: its label and the list, with a
/// tooltip; gives the list.
fn quality_row(children: &mut Children<'_>, quality: usize) -> ElementId {
    let mut id = None;
    children.add(
        "shadow quality",
        Element::container().style(|s| s.column_gap(8.0).align_items(Align::Center)),
        |children| {
            let label = Element::label("shadow quality").style(|s| least_wide(s, 96.0));
            children.add("label", label, |_| {});
            let options = QUALITIES.map(str::to_owned).to_vec();
            let choice = Element::choice(options, quality)
                .named("shadow quality")
                .tooltip("How sharp the shadows are, and what they cost");
            id = Some(children.add("choice", choice, |_| {}));
        },
    );
    id.expect("added above")
}

/// The console: the lines of a log above, check boxes that choose which of its levels show below.
fn console(children: &mut Children<'_>, shown: &Shown<'_>, built: &mut Built) {
    let split = Element::split(false, 0.75).style(filling).named("console");
    children.add("split", split, |panels| {
        let lines = Element::scroll()
            .style(|s| {
                column(s)
                    .padding(8.0)
                    .row_gap(2.0)
                    .min_width(Dimension::Pixels(0.0))
                    .min_height(Dimension::Pixels(0.0))
            })
            .class("panel")
            .named("log");
        panels.add("log", lines, |children| {
            for number in 0..40 {
                let (level, line) = LINES[number % LINES.len()];
                if shown.levels[level] {
                    let text = format!("{:03} {:<7} {line}", number + 1, LEVELS[level]);
                    let label = Element::label(text).class("fixed");
                    children.add(number, label, |_| {});
                }
            }
        });
        let filters = Element::container()
            .style(|s| {
                s.padding(8.0)
                    .column_gap(16.0)
                    .align_items(Align::Start)
                    .min_width(Dimension::Pixels(0.0))
                    .min_height(Dimension::Pixels(0.0))
            })
            .class("panel")
            .named("levels");
        panels.add("levels", filters, |children| {
            for (level, &label) in LEVELS.iter().enumerate() {
                let check = Element::check_box(label, shown.levels[level]);
                let id = children.add(label, check, |_| {});
                built.targets.push((id, Target::Level(level)));
            }
        });
    });
}

/// What the example is, in the look's two fonts.
fn about(children: &mut Children<'_>) {
    let panel = Element::container()
        .style(|s| column(s).grow(1.0).padding(16.0).row_gap(10.0))
        .class("panel");
    children.add("about", panel, |children| {
        let lines = [
            ("The widgets of a panel, in the editor's look.", None),
            (
                "Geist draws its text; Geist Mono its numbers and code.",
                None,
            ),
            ("0123456789 {}[]() => entity-0042", Some("fixed")),
            ("Tiếng Việt · Русский", None),
            ("Escape, nothing focused, closes the window.", Some("muted")),
        ];
        for (index, (text, class)) in lines.into_iter().enumerate() {
            let mut label = Element::label(text);
            if let Some(class) = class {
                label = label.class(class);
            }
            children.add(index, label, |_| {});
        }
    });
}

/// Writes that an element lays its children out in a column.
fn column(s: StyleBuilder) -> StyleBuilder {
    s.direction(FlexDirection::Column)
}

/// Writes that an element takes what its parent leaves, and may be smaller than what it holds.
fn filling(s: StyleBuilder) -> StyleBuilder {
    s.grow(1.0)
        .min_width(Dimension::Pixels(0.0))
        .min_height(Dimension::Pixels(0.0))
}

/// Writes that an element is `width` logical pixels wide, and does not shrink.
fn wide(s: StyleBuilder, width: f32) -> StyleBuilder {
    s.width(Dimension::Pixels(width)).shrink(0.0)
}

/// Writes that an element that holds a text is at least `width` logical pixels wide, and does not
/// shrink: a larger text widens it rather than being cut
/// (`docs/adr/0237-the-users-text-size-and-less-motion-density-and-contrast-by-names.md`).
fn least_wide(s: StyleBuilder, width: f32) -> StyleBuilder {
    s.min_width(Dimension::Pixels(width)).shrink(0.0)
}
