//! Entities arranged as a person does it, through the hierarchy's rows, its keys and its operations:
//! what moves is what is under the pointer, and it stays where it was in the world.

use super::*;

impl Yard {
    /// The yard and three entities beside its well, `a`, `b` and `c`.
    fn of_three(name: &str) -> Self {
        let mut yard = Self::new(name);
        let commands = ["a", "b", "c"].map(|name| {
            format!(
                "[Create]\nentity = \"yard/{name}\"\nparent = \"yard\"\n\n\
                 [Create.components]\nName = \"{name}\"\nTransform = {{}}\n"
            )
        });
        yard.grow(commands.to_vec());
        yard
    }

    /// The yard, and a post at 11 m along +X under a folder without a `Transform`, itself under a
    /// base at 10 m; the post is selected.
    fn of_a_folder(name: &str) -> (Self, PersistentId) {
        let mut yard = Self::new(name);
        yard.grow(
            [
                "[Create]\nentity = \"yard/base\"\nparent = \"yard\"\n\n[Create.components]\nName = \"base\"\nTransform = { translation = { x = 10.0, y = 0.0, z = 0.0 } }\n",
                "[Create]\nentity = \"yard/folder\"\nparent = \"yard/base\"\n\n[Create.components]\nName = \"folder\"\n",
                "[Create]\nentity = \"yard/post\"\nparent = \"yard/folder\"\n\n[Create.components]\nName = \"post\"\nTransform = { translation = { x = 1.0, y = 0.0, z = 0.0 } }\n",
            ]
            .map(str::to_owned)
            .to_vec(),
        );
        let post: PersistentId = "yard/post".parse().expect("an identity");
        yard.pick(&["yard/post"]);
        assert_eq!(placed(&yard, &post).translation, DVec3::X * 11.0);
        (yard, post)
    }

    fn grow(&mut self, commands: Vec<String>) {
        let request = Request::Step {
            label: "Grow".to_owned(),
            commands,
            selection: None,
        };
        let world = self.host.world_mut();
        let made = self.session.handle(world, request, Some(Author::Person));
        made.expect("made");
        self.frame();
        self.frame();
    }

    fn pick(&mut self, entities: &[&str]) {
        let entities = entities.iter().map(|id| id.parse().expect("an identity"));
        let request = Request::Select(entities.collect());
        let world = self.host.world_mut();
        let made = self.session.handle(world, request, Some(Author::Person));
        made.expect("selected");
        self.frame();
    }

    /// The names of the children of `parent`, in their order.
    fn children(&self, parent: Entity) -> Vec<String> {
        let world = self.host.world();
        world
            .children(parent)
            .filter_map(|child| world.get::<slime_world::Name>(child))
            .map(|name| name.0.clone())
            .collect()
    }

    fn found(&self, id: &str) -> Entity {
        let id = id.parse().expect("an identity");
        self.host.world().find(&id).expect("alive")
    }

    /// Drags the row of `from` onto `at` of the height of that of `onto`, and lets it go there.
    fn drag(&mut self, from: &str, onto: &str, at: f32) {
        use uwui::tree::{Key as Part, Role};
        let ui = &self.model.ui;
        let row = |name: &str| {
            let meaning = ui.meaning();
            let row = meaning
                .iter()
                .find(|each| each.role == Role::TreeItem && each.name == name);
            row.unwrap_or_else(|| panic!("the row of {name}")).id
        };
        let name = [Part::from("content"), Part::from("name")];
        let name = ui.find(row(from), &name).expect("its name");
        let from = ui.rect(name).expect("laid out");
        let onto = ui.rect(row(onto)).expect("laid out");
        let ui = &mut self.model.ui;
        ui.pointer_moved(from.x + from.width / 2.0, from.y + from.height / 2.0);
        ui.pointer_button(MouseButton::Left, ButtonState::Pressed);
        ui.pointer_moved(onto.x + onto.width / 2.0, onto.y + onto.height * at);
        self.frame();
        self.model
            .ui
            .pointer_button(MouseButton::Left, ButtonState::Released);
        self.frame();
        self.frame();
    }
}

/// The second drag starts from the row that stands where the first one's stood, whose element shows
/// another entity since.
#[test]
fn a_second_drag_from_the_same_place_moves_the_row_under_the_pointer() {
    let mut yard = Yard::of_three("drags from one place");
    let level = yard.found("yard");
    assert_eq!(yard.children(level), ["well", "a", "b", "c"]);
    yard.drag("a", "c", 0.9);
    assert_eq!(yard.children(level), ["well", "b", "c", "a"]);
    yard.drag("b", "well", 0.1);
    assert_eq!(yard.children(level), ["b", "well", "c", "a"]);
}

#[test]
fn a_nudge_below_a_parent_without_a_transform_moves_from_where_the_entity_is() {
    let (mut yard, post) = Yard::of_a_folder("nudged in a folder");
    run(&mut yard, "edit.nudge_right");
    let at = placed(&yard, &post).translation;
    assert!((at - DVec3::X * 11.25).length() < 1e-6, "{at}");
}

#[test]
fn an_entity_moved_out_of_a_parent_without_a_transform_and_back_stays_where_it_is() {
    let (mut yard, post) = Yard::of_a_folder("out of a folder");
    for operation in ["hierarchy.outdent", "hierarchy.indent"] {
        run(&mut yard, operation);
        let at = placed(&yard, &post).translation;
        assert!((at - DVec3::X * 11.0).length() < 1e-6, "{operation}: {at}");
    }
}

#[test]
fn a_group_keeps_the_order_of_the_hierarchy_whatever_that_of_the_clicks() {
    let mut yard = Yard::of_three("group in order");
    yard.pick(&["yard/c", "yard/a"]);
    run(&mut yard, "edit.group");
    let group = yard.host.world().parent(yard.found("yard/a"));
    assert_eq!(yard.children(group.expect("grouped")), ["a", "c"]);
}
