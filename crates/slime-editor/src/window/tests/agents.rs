//! What an agent may not do beside the person, through the session and the window as the program
//! runs them: take the field that they type in, or change what it did not see selected
//! (`docs/adr/0386-agents-list-and-run-the-declared-actions-by-a-family-of-their-own.md`).

use slime_channel::Edit;
use slime_channel::interface;
use uwui::tree::Role;

use super::*;

/// The element that means something under the name `name`.
fn named(yard: &Yard, name: &str) -> Option<ElementId> {
    let meaning = yard.model.ui.meaning();
    let found = meaning.iter().find(|meaning| meaning.name == name);
    found.map(|meaning| meaning.id)
}

/// The person types `text`, a key each.
fn types(yard: &mut Yard, text: &str) {
    for character in text.chars() {
        yard.key(Key::Character(character.to_string()), false);
    }
}

fn frames(yard: &mut Yard) {
    for _ in 0..4 {
        yard.frame();
    }
}

/// The agent runs `name` with `words`, whose effects then show; or why it is refused.
fn agent_runs(yard: &mut Yard, name: &str, words: &[&str]) -> Result<(), String> {
    let operation = Operation::named(name).expect("an operation");
    let call = operation
        .call_with_words(words.iter().map(|&word| word.to_owned()))
        .expect("its arguments");
    let by = Author::Agent(agent("claude-code", AGENT));
    let told = yard.session.run(yard.host.world_mut(), call, &by);
    frames(yard);
    told.map(drop).map_err(|error| error.to_string())
}

/// The agent does `action` on the element at `path` of the window, whose effects then show; or why
/// it is refused.
fn agent_acts(yard: &mut Yard, path: &str, action: interface::Action) -> Result<(), String> {
    let request = interface::Request::Act {
        element: path.to_owned(),
        action,
    };
    let page = slime_channel::page::Page::new(1, usize::MAX);
    let told = uwui::agents::answer(&mut yard.model.ui, &request, AGENT, page, || false);
    frames(yard);
    told.map(drop).map_err(|fault| fault.message)
}

fn agent_selects(yard: &mut Yard, entity: &str) -> Result<(), String> {
    let selection = vec![entity.to_owned()];
    let told = yard.ask(&Edit::Select { selection });
    frames(yard);
    told.map(drop).map_err(|error| error.to_string())
}

fn by_the_person(yard: &mut Yard, request: Request) {
    let world = yard.host.world_mut();
    let made = yard.session.handle(world, request, Some(Author::Person));
    made.expect("the person's");
    frames(yard);
}

fn person_selects(yard: &mut Yard, entities: &[&str]) {
    let entities = entities.iter().map(|id| id.parse().expect("an identity"));
    by_the_person(yard, Request::Select(entities.collect()));
}

/// The person adds an entity named `name` at the yard's root.
fn person_adds(yard: &mut Yard, name: &str) {
    let command = format!(
        "[Create]\nentity = \"yard/{name}\"\nparent = \"yard\"\n\n[Create.components]\nName = \"{name}\"\nTransform = {{}}\n"
    );
    let request = Request::Step {
        label: format!("Add {name}"),
        commands: vec![command],
        selection: None,
    };
    by_the_person(yard, request);
}

fn garden(yard: &Yard) -> String {
    let garden = yard.directory.join("garden.scene");
    garden.to_str().expect("a path").to_owned()
}

/// The path of the hierarchy's row of the name `name`.
fn row(yard: &Yard, name: &str) -> String {
    let meaning = yard.model.ui.meaning();
    let found = meaning
        .iter()
        .find(|meaning| meaning.role == Role::TreeItem && meaning.name == name);
    found.expect("its row").path.clone()
}

fn is_alive(yard: &Yard, entity: &str) -> bool {
    let entity = entity.parse().expect("an identity");
    yard.host.world().find(&entity).is_some()
}

/// The field of the components panel that holds `text`, and its path.
fn component(yard: &Yard, text: &str) -> (ElementId, String) {
    let ui = &yard.model.ui;
    let meaning = ui.meaning();
    let found = meaning.iter().find(|meaning| {
        meaning.path.contains("components") && ui.field_text(meaning.id) == Some(text)
    });
    let found = found.expect("a field that holds it");
    (found.id, found.path.clone())
}

/// Another level holds entities of the same identities: what the agent selected in the one before
/// is not what is selected there.
#[test]
fn a_selection_seen_in_another_level_is_not_the_one_of_this_level() {
    let mut yard = Yard::new("selected-elsewhere");
    agent_selects(&mut yard, "yard/well").expect("selected");
    let garden = garden(&yard);
    run_with(&mut yard, "file.open", &[&garden]);
    person_selects(&mut yard, &["yard/well"]);
    let why = agent_runs(&mut yard, "edit.delete", &[]).expect_err("never seen");
    assert!(why.contains("what is selected is not"), "{why}");
    assert!(is_alive(&yard, "yard/well"));
}

/// The arrows select from what is selected: an agent that did not see it does not reach the row
/// beside it, whose entity it would then change.
#[test]
fn an_agent_selects_no_row_beside_one_that_it_did_not_see_selected() {
    let mut yard = Yard::new("arrows-unseen");
    person_adds(&mut yard, "lamp");
    person_selects(&mut yard, &["yard/well"]);
    for name in ["edit.delete", "hierarchy.next", "hierarchy.previous"] {
        let why = agent_runs(&mut yard, name, &[]).expect_err("it read nothing");
        assert!(why.contains("what is selected is not"), "{name}: {why}");
    }
    yard.ask(&Edit::History).expect("read");
    agent_runs(&mut yard, "hierarchy.next", &[]).expect("read");
    agent_runs(&mut yard, "edit.delete", &[]).expect("its own choice");
    assert!(!is_alive(&yard, "yard/lamp") && is_alive(&yard, "yard/well"));
}

/// The palette in which the person types stays, whatever an agent runs, and their Enter runs what
/// they typed.
#[test]
fn the_palette_that_the_person_types_in_stays_theirs() {
    for name in [
        "view.palette",
        "edit.choose_prefab",
        "view.shortcuts",
        "file.choose",
        "file.name_part",
        "hierarchy.next",
        "edit.create",
    ] {
        let mut yard = Yard::new("palette-theirs");
        let lamp = slime_assets::AssetId::from_u128(7);
        yard.model.setup.dialogs = false;
        yard.shared
            .borrow_mut()
            .level
            .hold_prefabs(vec![(lamp, "undone.scene".to_owned())]);
        yard.rename("a");
        run(&mut yard, "view.palette");
        let field = yard.model.ui.focus().expect("the palette's field");
        types(&mut yard, "undo");
        let _ = agent_runs(&mut yard, name, &[]);
        assert_eq!(yard.model.ui.focus(), Some(field), "{name}");
        assert_eq!(yard.model.ui.field_text(field), Some("undo"), "{name}");
        let done = yard.history().0.len();
        yard.key(Key::Named(NamedKey::Enter), false);
        frames(&mut yard);
        assert_eq!(yard.history().0.len(), done - 1, "{name}: a step undone");
    }
}

/// The search in which the person types keeps the focus and the text, and takes their next key,
/// Delete among them, whatever an agent runs.
#[test]
fn the_search_that_the_person_types_in_keeps_the_focus_and_the_next_key() {
    for (name, words) in [
        ("view.palette", &[][..]),
        ("view.shortcuts", &[]),
        ("file.choose", &[]),
        ("file.name_part", &[]),
        ("edit.create", &[]),
        ("hierarchy.next", &[]),
        ("edit.rename", &[]),
        ("view.split", &[]),
        ("view.open_panel", &["console"]),
        ("view.move_panel", &["hierarchy", "right"]),
        ("view.move_panel", &["hierarchy", "float"]),
        ("view.close_panel", &["hierarchy"]),
        ("file.open", &["garden"]),
    ] {
        let mut yard = Yard::new("search-theirs");
        person_adds(&mut yard, "lamp");
        agent_selects(&mut yard, "yard/lamp").expect("selected");
        let field = named(&yard, "search the hierarchy").expect("the search");
        yard.model.ui.set_focus(Some(field));
        types(&mut yard, "wel");
        let garden = garden(&yard);
        let words: Vec<&str> = words
            .iter()
            .map(|&word| if word == "garden" { &garden } else { word })
            .collect();
        agent_runs(&mut yard, name, &words).expect("given");
        assert!(
            yard.model.dialog_wanted().is_none(),
            "{name}: over the keys"
        );
        assert_eq!(yard.model.ui.focus(), Some(field), "{name} {words:?}");
        let steps = yard.history().0;
        yard.key(Key::Named(NamedKey::Delete), false);
        types(&mut yard, "l");
        assert_eq!(yard.model.ui.field_text(field), Some("well"), "{name}");
        assert_eq!(yard.history().0, steps, "{name}: the key deleted an entity");
    }
}

/// The dialog that an agent asked showed nowhere: the field that takes its place takes no focus
/// from one that the person types in since.
#[test]
fn a_dialog_that_an_agent_asked_and_that_did_not_show_leaves_the_focus() {
    let mut yard = Yard::new("no-dialog");
    agent_runs(&mut yard, "file.choose", &[]).expect("given");
    assert!(yard.model.dialog_wanted().is_some());
    let start = Instant::now();
    yard.model.dialog_opened(DialogId(1), start);
    let field = yard.waiting("path").expect("the path's field");
    let given = yard.model.ui.focus_given_by();
    yard.model
        .file_chosen(DialogId(1), None, start + Duration::from_millis(20));
    frames(&mut yard);
    assert_eq!(yard.model.ui.focus(), Some(field));
    assert_eq!(yard.model.ui.focus_given_by(), given, "the agent's still");
    assert_eq!(given, Origin::Agent(AGENT));
}

/// The rename that the person types keeps its field: no agent changes the level, what is selected
/// or the level open meanwhile, nor starts a rename of its own.
#[test]
fn the_rename_that_the_person_types_stays_theirs() {
    let mut yard = Yard::new("rename-theirs");
    person_adds(&mut yard, "lamp");
    agent_selects(&mut yard, "yard/well").expect("selected");
    run(&mut yard, "edit.rename");
    let field = named(&yard, "rename").expect("the field that renames");
    // Before the person types too: their next letters are the name's.
    agent_runs(&mut yard, "edit.rename", &[]).expect("given");
    agent_runs(&mut yard, "hierarchy.next", &[]).expect("given");
    assert_eq!(yard.model.ui.focus(), Some(field));
    types(&mut yard, "-old");
    let garden = garden(&yard);
    let refused = [
        agent_selects(&mut yard, "yard/lamp"),
        agent_runs(&mut yard, "edit.create", &[]),
        agent_runs(&mut yard, "edit.undo", &[]),
        agent_runs(&mut yard, "file.open", &[&garden]),
    ];
    for told in refused {
        let why = told.expect_err("the person types");
        assert!(why.contains("the person is typing"), "{why}");
    }
    agent_runs(&mut yard, "edit.rename", &[]).expect("given");
    types(&mut yard, "er");
    yard.key(Key::Named(NamedKey::Enter), false);
    frames(&mut yard);
    let done = yard.history().0;
    assert_eq!(
        done.last().map(String::as_str),
        Some("Rename to well-older")
    );
    agent_selects(&mut yard, "yard/lamp").expect("the person is done");
}

/// A value that the person types in the components panel is not lost to what an agent changes: the
/// panel shows what is selected.
#[test]
fn the_component_that_the_person_types_in_stays_until_they_are_done() {
    for name in [
        "edit.create",
        "edit.select_none",
        "hierarchy.next",
        "edit.nudge_right",
        "edit.delete",
    ] {
        let mut yard = Yard::new("component-theirs");
        person_adds(&mut yard, "lamp");
        agent_selects(&mut yard, "yard/well").expect("selected");
        let (field, _) = component(&yard, "well");
        yard.model.ui.set_focus(Some(field));
        types(&mut yard, "-old");
        let _ = agent_runs(&mut yard, name, &[]);
        assert_eq!(yard.model.ui.focus(), Some(field), "{name}");
        assert_eq!(yard.model.ui.field_text(field), Some("well-old"), "{name}");
    }
}

/// What an agent does in the window's panels reaches no entity that it did not see selected: a row
/// dropped carries what is selected with it, and a component's path names no entity.
#[test]
fn the_window_s_panels_change_what_an_agent_saw_selected_alone() {
    let mut yard = Yard::new("panels-unseen");
    for name in ["lamp", "stone"] {
        person_adds(&mut yard, name);
    }
    person_selects(&mut yard, &["yard/well", "yard/stone"]);
    let steps = yard.history().0.len();
    let (well, lamp) = (row(&yard, "well"), row(&yard, "lamp"));
    let drop = interface::Action::Drop {
        onto: lamp.clone(),
        at: 0.5,
    };
    agent_acts(&mut yard, &format!("{well}/content/name"), drop).expect("taken");
    assert_eq!(yard.history().0.len(), steps, "the stone would move too");

    agent_selects(&mut yard, "yard/well").expect("selected");
    let (_, path) = component(&yard, "well");
    person_selects(&mut yard, &["yard/lamp"]);
    assert_eq!(component(&yard, "lamp").1, path, "the same for the lamp");
    let value = |text: &str| interface::Action::SetValue {
        value: text.to_owned(),
    };
    agent_acts(&mut yard, &path, value("deep well")).expect("taken");
    assert_eq!(yard.history().0.len(), steps, "the lamp would be renamed");

    // The row that it presses is its own choice.
    let press = interface::Action::Press;
    agent_acts(&mut yard, &format!("{lamp}/content/name"), press).expect("taken");
    agent_acts(&mut yard, &path, value("lantern")).expect("taken");
    assert_eq!(yard.history().0.len(), steps + 1);
}

/// The keys that the person holds are not the agent's: a row that it presses is selected alone.
#[test]
fn a_row_that_an_agent_presses_adds_nothing_to_what_the_person_selected() {
    let mut yard = Yard::new("held-keys");
    for name in ["lamp", "stone"] {
        person_adds(&mut yard, name);
    }
    person_selects(&mut yard, &["yard/stone"]);
    let mut modifiers = Modifiers::default();
    modifiers.control = true;
    yard.model.ui.modifiers(modifiers);
    let lamp = format!("{}/content/name", row(&yard, "lamp"));
    agent_acts(&mut yard, &lamp, interface::Action::Press).expect("pressed");
    yard.model.ui.modifiers(Modifiers::default());
    agent_runs(&mut yard, "edit.delete", &[]).expect("its own choice");
    assert!(!is_alive(&yard, "yard/lamp") && is_alive(&yard, "yard/stone"));
}
