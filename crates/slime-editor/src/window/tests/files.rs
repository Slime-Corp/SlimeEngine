//! The files of a level through the session and the window, as the program runs them
//! (`docs/adr/0362-levels-of-several-files.md`,
//! `docs/adr/0383-a-level-of-several-files-saved-whole-through-a-record-beside-it.md`).

use slime_channel::{Edit, Reply};

use super::*;

impl Yard {
    /// The yard, a part `north` made, which nothing is in, and a lamp beside the well.
    fn of_two_files(name: &str) -> Self {
        let mut yard = Self::new(name);
        run_with(&mut yard, "file.new_part", &["north"]);
        yard.commands(&["[Create]\nentity = \"yard/lamp\"\nparent = \"yard\"\n\n[Create.components]\nName = \"lamp\"\nTransform = {}\n"]);
        yard
    }

    fn commands(&mut self, commands: &[&str]) {
        let request = Request::Step {
            label: "Change the yard".to_owned(),
            commands: commands.iter().map(|&command| command.to_owned()).collect(),
            selection: None,
        };
        let world = self.host.world_mut();
        let made = self.session.handle(world, request, Some(Author::Person));
        made.expect("made");
        self.frame();
    }

    fn select(&mut self, entities: &[&str]) {
        let entities = entities.iter().map(|id| id.parse().expect("an identity"));
        let request = Request::Select(entities.collect());
        let world = self.host.world_mut();
        let made = self.session.handle(world, request, Some(Author::Person));
        made.expect("selected");
        self.frame();
    }

    /// The file that holds `entity`, as commands name it.
    fn file_of(&self, entity: &str) -> Option<&str> {
        let world = self.host.world();
        world.file_of(world.find(&entity.parse().expect("an identity"))?)
    }

    /// Whether the interface shows `text` somewhere.
    fn shows(&self, text: &str) -> bool {
        let meaning = self.model.ui.meaning();
        meaning.iter().any(|each| each.name.contains(text))
    }

    /// Why the operation `name` is refused.
    fn refused(&mut self, name: &str, arguments: &[&str]) -> String {
        let request = Request::run(name, arguments);
        let world = self.host.world_mut();
        let answer = self.session.handle(world, request, Some(Author::Person));
        answer.expect_err("refused").to_string()
    }
}

/// A file made by the name typed in its layer, what is selected moved there by the palette, and the
/// save that makes it; each a step that an undo takes back.
#[test]
fn a_file_is_named_in_its_layer_and_what_is_selected_goes_there_by_the_palette() {
    let mut yard = Yard::new("name a file");
    // Nothing is selected, then the level has one file: the palette does not open.
    run(&mut yard, "hierarchy.choose_file");
    assert!(!yard.model.ui.palette_open());
    assert!(yard.shows("Select what moves"));
    yard.select(&["yard/well"]);
    run(&mut yard, "hierarchy.choose_file");
    assert!(!yard.model.ui.palette_open());
    assert!(yard.shows("The level has one file"));

    run(&mut yard, "file.name_part");
    assert!(yard.shows("Make a file of the level"));
    assert!(yard.model.dialog_wanted().is_none(), "no system's dialog");
    let field = yard.waiting("path").expect("the field");
    assert_eq!(yard.model.ui.focus(), Some(field));
    assert!(yard.model.ui.set_value(field, " north "));
    yard.frame();
    yard.frame();
    assert!(yard.model.ui.element_by_path("choose").is_none());
    let made = |yard: &Yard| yard.history().0.last().cloned();
    assert_eq!(made(&yard).as_deref(), Some("Make a file of the level"));
    assert!(!yard.directory.join("north.scene").exists(), "not yet");

    run(&mut yard, "hierarchy.choose_file");
    assert!(yard.model.ui.palette_open());
    let listed = yard.model.ui.meaning();
    let asked = Some("yard/well is in yard.scene: move to");
    assert!(
        listed
            .iter()
            .any(|each| each.placeholder.as_deref() == asked)
    );
    let listed: Vec<&str> = listed
        .iter()
        .filter(|each| each.path.starts_with("palette"))
        .map(|each| each.name.as_str())
        .collect();
    assert!(listed.contains(&"north"), "{listed:?}");
    assert!(!listed.contains(&"yard.scene"), "{listed:?}");
    yard.key(Key::Named(NamedKey::Enter), false);
    yard.frame();
    assert_eq!(yard.file_of("yard/well"), Some("north"));
    assert!(
        yard.refused("hierarchy.move_to_file", &["north"])
            .contains("already")
    );
    assert!(
        yard.refused("hierarchy.move_to_file", &["south"])
            .contains("south")
    );

    let saved = yard.ask(&Edit::Write).expect("saved");
    let north = yard.directory.join("north.scene");
    let level = yard.directory.join("yard.scene");
    let Reply::Written {
        files,
        waiting,
        apart,
        ..
    } = saved
    else {
        panic!("{saved:?}");
    };
    assert!((waiting.is_empty(), apart.is_empty()) == (true, true));
    for file in [&north, &level] {
        assert!(files.contains(&file.display().to_string()), "{files:?}");
    }
    assert!(fs::read_to_string(&north).expect("made").contains("well"));
    let Reply::History { history } = yard.ask(&Edit::History).expect("the history") else {
        panic!("the history");
    };
    let files: Vec<&str> = history.files.iter().map(|file| file.id.as_str()).collect();
    assert_eq!(files, [".", "north"]);

    run(&mut yard, "edit.undo");
    run(&mut yard, "edit.undo");
    assert_eq!(yard.file_of("yard/well"), Some("."));
    yard.ask(&Edit::Write).expect("saved");
    assert!(!north.exists(), "withdrawn");
}

/// What is below an entity is in its file, which moves with it alone; a group goes to the file of
/// all that it holds, else to the level's own.
#[test]
fn a_child_keeps_its_parent_s_file_and_a_group_takes_that_of_its_members() {
    let mut yard = Yard::of_two_files("groups");
    yard.commands(&["[Create]\nentity = \"yard/bucket\"\nparent = \"yard/well\"\n"]);
    yard.select(&["yard/bucket"]);
    let why = yard.refused("hierarchy.move_to_file", &["north"]);
    assert!(why.contains("below another entity"), "{why}");
    yard.select(&["yard/well"]);
    run_with(&mut yard, "hierarchy.move_to_file", &["north"]);
    assert_eq!(yard.file_of("yard/bucket"), Some("north"));
    let group = |yard: &mut Yard, entities: &[&str]| {
        yard.select(entities);
        run(yard, "edit.group");
        let group = yard.shared.borrow().level.selection()[0].to_string();
        let file = yard.file_of(&group).map(str::to_owned);
        run(yard, "edit.undo");
        file
    };
    assert_eq!(group(&mut yard, &["yard/well"]).as_deref(), Some("north"));
    assert_eq!(group(&mut yard, &["yard/lamp"]).as_deref(), Some("."));
    let both = group(&mut yard, &["yard/well", "yard/lamp"]);
    assert_eq!(both.as_deref(), Some("."));
    assert_eq!(yard.file_of("yard/well"), Some("north"), "undone");
}

/// Play's game reads every file of the level in its directory, one never saved included.
#[test]
fn play_s_directory_holds_every_file_of_the_level() {
    let mut yard = Yard::of_two_files("play files");
    yard.select(&["yard/well"]);
    run_with(&mut yard, "hierarchy.move_to_file", &["north"]);
    let texts = yard.session.texts(yard.host.world_mut());
    assert_eq!(texts.len(), 2);
    let played = yard.directory.join("played");
    fs::create_dir(&played).expect("a directory");
    crate::session::write_scenes(&played, texts).expect("written");
    // As the game's library takes them, by their names.
    let mut scenes = slime_world::SceneLibrary::new();
    for entry in fs::read_dir(&played).expect("listed") {
        let path = entry.expect("an entry").path();
        let id = path.file_stem().expect("a name").to_string_lossy();
        let text = fs::read_to_string(&path).expect("read");
        scenes.insert_file(id.parse().expect("an asset ID"), id.clone(), text);
    }
    let mut world = slime_world::World::new();
    let level = slime_assets::AssetId::from_u128(1);
    let scene = scenes.resolve(world.registry(), level).expect("the level");
    world.spawn_scene("yard", &scene).expect("whole");
    for entity in ["yard/well", "yard/lamp"] {
        assert!(
            world.find(&entity.parse().expect("an identity")).is_some(),
            "{entity}"
        );
    }
}

/// The person is told of what a save could not put in the files, which no undo nor journal brings
/// back once the editor closes.
#[test]
fn a_save_tells_what_the_files_do_not_hold() {
    let mut yard = Yard::new("left out");
    yard.commands(&["[Remove]\nentity = \"yard\"\ncomponent = \"Name\"\n"]);
    run(&mut yard, "file.save");
    yard.frame();
    assert!(yard.shows("its files do not hold yard, Name"));
}
