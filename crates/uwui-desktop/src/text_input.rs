//! The input method between the interface and the platform layer: each window's field that takes
//! text, told to the layer as uwui's outputs say that it starts, changes and ends, and the
//! method's edits given to the interface
//! (`docs/adr/0387-text-input-one-contract-for-every-platform-a-composition-kept-as-its-field-is-left.md`).

use slime_input::Ime;
use uwui::Rect;
use uwui::host::{
    Input, InputMethod, TargetId, TextAround, TextCause, TextInput, TextQuery, TextUnit,
};
use uwui::tree::Ui;
use uwui_windowing::{Layer, TextEdit, TextField, TextPurpose, TextStart, WindowId};

/// What uwui's outputs say of the field that takes text on a target.
pub(crate) struct Method {
    /// [`uwui::host::Outputs::input_method`].
    pub(crate) state: Option<InputMethod>,
    /// [`uwui::host::Outputs::text_changed`].
    pub(crate) changed: Option<TextCause>,
    /// [`uwui::host::Outputs::input_area`].
    pub(crate) area: Option<Rect>,
}

/// The fields that the platform's input methods write in, one a window at most: none on a platform
/// that gives no input method, whose fields' texts are then read as they start alone.
#[derive(Default)]
pub(crate) struct Fields(Vec<Taking>);

/// A window's field, as the layer was last told it.
struct Taking {
    window: WindowId,
    start: TextStart,
    field: TextField,
}

impl Fields {
    /// Whether `start` is that of the field that takes text in `window`.
    pub(crate) fn holds(&self, window: WindowId, start: TextStart) -> bool {
        let mut fields = self.0.iter();
        fields.any(|each| each.window == window && each.start == start)
    }

    /// `window` closed.
    pub(crate) fn forget(&mut self, window: WindowId) {
        self.0.retain(|each| each.window != window);
    }

    /// Tells the layer what `method` says of the field that takes text on `target`, which its
    /// `window` shows.
    pub(crate) fn serve(
        &mut self,
        ui: &mut Ui,
        layer: &mut Layer<'_>,
        (window, target): (WindowId, TargetId),
        method: Method,
    ) {
        match method.state {
            Some(InputMethod::On(input)) => {
                self.forget(window);
                let field = started(ui, target, input, method.area);
                if let Some(start) = layer.start_text(window, field.clone()) {
                    self.0.push(Taking {
                        window,
                        start,
                        field,
                    });
                }
            }
            Some(InputMethod::Off) => {
                self.forget(window);
                layer.stop_text(window);
            }
            None => {
                let mut fields = self.0.iter_mut();
                if let Some(taking) = fields.find(|each| each.window == window)
                    && let Some(cause) = changed(&mut taking.field, ui, target, &method)
                {
                    layer.update_text(window, taking.field.clone(), cause);
                }
            }
        }
    }
}

/// The field of `target` as its `input` starts, its box at `area`.
fn started(ui: &mut Ui, target: TargetId, input: TextInput, area: Option<Rect>) -> TextField {
    let mut field = TextField::default();
    if input.secret {
        field.purpose = TextPurpose::Secret;
    }
    field.multiline = input.multiline;
    field.area = area.map_or([0.0; 4], sides);
    read_text(&mut field, ui, target);
    field
}

/// Brings `field`, the one of `target`, to what `method` says of it: who changed it, none where
/// nothing did.
fn changed(
    field: &mut TextField,
    ui: &mut Ui,
    target: TargetId,
    method: &Method,
) -> Option<uwui_windowing::TextCause> {
    if let Some(area) = method.area {
        field.area = sides(area);
    }
    if method.changed.is_some() {
        read_text(field, ui, target);
    }
    match (method.changed, method.area) {
        (Some(TextCause::Other), _) => Some(uwui_windowing::TextCause::Other),
        (Some(TextCause::InputMethod), _) | (None, Some(_)) => {
            Some(uwui_windowing::TextCause::InputMethod)
        }
        (None, None) => None,
    }
}

/// Reads the text around the caret of `target`'s field into `field`: none of a secret, which uwui
/// gives no one.
fn read_text(field: &mut TextField, ui: &mut Ui, target: TargetId) {
    let around = ui.text_around(
        target,
        TextQuery {
            before: TextField::AROUND,
            after: TextField::AROUND,
            unit: TextUnit::Utf8,
            composition: false,
        },
    );
    let TextAround {
        text,
        start,
        anchor,
        focus,
        ..
    } = around.unwrap_or_default();
    (field.text, field.start) = (text, start);
    (field.anchor, field.focus) = (anchor, focus);
}

/// A box as the layer takes it: its left, its top, its width and its height.
fn sides(rect: Rect) -> [f32; 4] {
    [rect.x, rect.y, rect.width, rect.height]
}

/// Gives `event` what `edit` asks of the interface, in its order: the text deleted around what was
/// composed or selected, with the selection where the edit says so, and what is written after it,
/// the text written in place of it, then what is composed now, which without a text written replaces
/// what was, be it by nothing.
pub(crate) fn events(edit: &TextEdit, mut event: impl FnMut(Input<'_>)) {
    let (before, after) = (edit.delete_before, edit.delete_after);
    let writes = edit.delete_selection || !edit.write_after.is_empty();
    if (before, after) != (0, 0) || writes {
        event(Input::EditAround {
            before,
            after,
            selection: edit.delete_selection,
            write_after: &edit.write_after,
            unit: TextUnit::Utf8,
        });
    }
    if !edit.commit.is_empty() {
        event(Input::InputMethod(&Ime::Commit(edit.commit.clone())));
    }
    if !edit.composing.is_empty() || edit.commit.is_empty() {
        event(Input::InputMethod(&Ime::Preedit {
            text: edit.composing.clone(),
            cursor: edit
                .marked
                .as_ref()
                .map(|marked| (marked.start, marked.end)),
        }));
    }
}

#[cfg(test)]
mod tests {
    use uwui::host::{Event, TargetSize};
    use uwui::style::Dimension;
    use uwui::text::Fonts;
    use uwui::time::{EventTime, Instant};
    use uwui::tree::{Element, LayoutDirection, RootSettings};
    use uwui_windowing::TextCause as Cause;

    use super::*;

    const AT: TargetId = TargetId::MAIN;

    /// An interface whose one field, `element`, holds the focus, and what the layer is told as its
    /// input starts.
    fn focused(element: Element) -> (Ui, TextField) {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../uwui/tests/fonts/NotoSans.ttf"
        );
        let mut fonts = Fonts::new();
        fonts
            .register(std::fs::read(path).expect("the test font"))
            .expect("a font");
        let mut ui = Ui::new(fonts);
        ui.set_target_size(AT, TargetSize::new([400, 100], 1.0).expect("a size"));
        let settings = RootSettings {
            direction: LayoutDirection::LeftToRight,
            modal: false,
            target: AT,
            person: false,
        };
        let root = ui.add_root("main", settings, |style| style);
        let mut id = None;
        ui.build(root, 0, |children| {
            let element = element.style(|style| {
                let style = style.width(Dimension::Pixels(200.0));
                style.fonts(vec!["Noto Sans".to_owned()])
            });
            id = Some(children.add("field", element, |_| {}));
        });
        ui.set_focus(id);
        let _ = ui.frame(AT);
        let outputs = ui.outputs(AT);
        let Some(InputMethod::On(input)) = outputs.input_method else {
            panic!("the field's input starts");
        };
        let field = started(&mut ui, AT, input, outputs.input_area);
        (ui, field)
    }

    /// Gives `edit` to `ui`, draws it, then brings `field` to what the outputs say.
    fn edited(ui: &mut Ui, field: &mut TextField, edit: &TextEdit) -> Option<Cause> {
        let now = EventTime::received(Instant::from_nanos(0));
        events(edit, |input| {
            assert!(ui.event(Event::new(AT, now, input)).taken());
        });
        let _ = ui.frame(AT);
        let outputs = ui.outputs(AT);
        assert_eq!(outputs.input_method, None);
        let method = Method {
            state: None,
            changed: outputs.text_changed,
            area: outputs.input_area,
        };
        changed(field, ui, AT, &method)
    }

    #[test]
    fn an_edit_is_applied_in_the_protocols_order_and_told_back() {
        let (mut ui, mut field) = focused(Element::text_field("aéb"));
        assert_eq!((field.text.as_str(), field.focus), ("aéb", 4));
        assert_eq!(field.purpose, TextPurpose::Text);
        // What is composed is no text of the field's yet.
        let mut edit = TextEdit::default();
        edit.composing = "xy".to_owned();
        edit.marked = Some(1..1);
        let _ = edited(&mut ui, &mut field, &edit);
        assert_eq!((field.text.as_str(), field.focus), ("aéb", 4));
        // The box follows the caret within it.
        let (at, composed) = (field.area, edit.clone());
        edit.marked = Some(2..2);
        assert_eq!(edited(&mut ui, &mut field, &edit), Some(Cause::InputMethod));
        assert!(field.area[0] > at[0]);
        assert!(edited(&mut ui, &mut field, &composed).is_some());
        assert_eq!(field.area, at);
        // Three bytes before what was composed go, the text comes in its place, and the next is
        // composed after it.
        let mut edit = TextEdit::default();
        edit.delete_before = 3;
        edit.commit = "ü".to_owned();
        edit.composing = "z".to_owned();
        assert_eq!(edited(&mut ui, &mut field, &edit), Some(Cause::InputMethod));
        assert_eq!((field.text.as_str(), field.focus), ("aü", 3));
        // An edit of nothing ends what is composed: the box comes back to the text's end.
        let composing = field.area;
        let _ = edited(&mut ui, &mut field, &TextEdit::default());
        assert!(field.area[0] < composing[0]);
        let mut edit = TextEdit::default();
        edit.commit = "!".to_owned();
        assert_eq!(edited(&mut ui, &mut field, &edit), Some(Cause::InputMethod));
        assert_eq!(field.text, "aü!");
    }

    #[test]
    fn a_selection_is_deleted_alone_where_an_edit_says_so() {
        let (mut ui, mut field) = focused(Element::text_field("one two"));
        // The focus given by the program selects nothing.
        let id = ui.focus().expect("the field");
        assert!(ui.select_text(id, 3, 7));
        assert_eq!(
            edited(&mut ui, &mut field, &TextEdit::default()),
            Some(Cause::Other)
        );
        assert_eq!((field.anchor, field.focus), (3, 7), "left by an empty edit");
        let mut edit = TextEdit::default();
        edit.delete_selection = true;
        assert_eq!(edited(&mut ui, &mut field, &edit), Some(Cause::InputMethod));
        assert_eq!((field.text.as_str(), field.focus), ("one", 3));
    }

    #[test]
    fn a_long_texts_part_is_told_with_its_place() {
        let text = "é".repeat(TextField::AROUND);
        let (_, field) = focused(Element::text_field(text.as_str()));
        assert_eq!((field.start, field.text.len()), (4000, 4000));
        assert_eq!(field.focus, 4000);
    }

    #[test]
    fn an_edit_on_its_way_to_the_field_before_is_no_fields() {
        let (first, window) = (TextStart::default().next(), WindowId::FIRST);
        let taking = |window, start| Taking {
            window,
            start,
            field: TextField::default(),
        };
        let mut fields = Fields(vec![taking(window, first.next())]);
        assert!(fields.holds(window, first.next()));
        assert!(!fields.holds(window, first));
        assert!(!fields.holds(window.next(), first.next()));
        fields.forget(window);
        assert!(!fields.holds(window, first.next()));
    }

    #[test]
    fn a_secrets_text_never_reaches_the_layer() {
        let (mut ui, mut field) = focused(Element::secret_field("words"));
        assert_eq!(field.purpose, TextPurpose::Secret);
        assert_eq!(field.text, "");
        let mut edit = TextEdit::default();
        edit.commit = "!".to_owned();
        let _ = edited(&mut ui, &mut field, &edit);
        assert_eq!((field.text.as_str(), field.focus), ("", 0));
    }
}
