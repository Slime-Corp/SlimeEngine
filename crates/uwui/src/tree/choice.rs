//! Lists to choose from (`docs/adr/0150-layers.md`): the list of options that one opens below it,
//! in a layer that it owns, a menu whose items are its options; the keys that choose while it is
//! closed; the choice, which the program reads as actions.

use crate::input::{Key, KeyEvent, NamedKey};

use super::control::Control;
use super::{
    Along, ChoiceOption, Element, ElementId, ItemMark, Kind, Layer, Place, Role, Side, Ui,
};
use crate::action::{ActionKind, FieldValue};
use crate::style::{Dimension, FlexDirection};

impl Ui {
    /// A press of the list to choose from `id`: its list opens below it, or closes unchanged when
    /// it is open.
    pub(super) fn press_choice(&mut self, id: ElementId) {
        let t = self.input_target(id);
        if let Some(list) = self.owned_layer(id) {
            self.leave_layer(list);
            return;
        }
        let Some(Kind::Choice { options, .. }) = self.node(id).map(|node| &node.element.kind)
        else {
            return;
        };
        let options = options.clone();
        let chosen = self.chosen(id).unwrap_or(0);
        let width = self.node(id).map_or(0.0, |node| node.rect.width) / self.scale_of(id);
        let by_pointer = self.interaction.of(t).by_pointer;
        let place = Place::Beside {
            element: id,
            side: Side::Below,
            along: Along::Start,
        };
        let layer = Layer {
            place,
            modal: false,
            dismiss: true,
        };
        let root = self.open_owned_layer(id, "choices", layer, |s| s);
        let mut items = Vec::new();
        self.build(root, 0, |children| {
            // As wide as the list to choose from, at least; read as a list of options.
            let menu = Element::menu()
                .style(|s| {
                    s.direction(FlexDirection::Column)
                        .min_width(Dimension::Pixels(width))
                })
                .role(Role::ListBox);
            children.add("options", menu, |menu| {
                for (place, option) in options.iter().enumerate() {
                    let mark = ItemMark::Check(place == chosen);
                    let mut item = Element::menu_item(option.label.as_str(), "", mark)
                        .role(Role::ListBoxOption);
                    item.tooltip.clone_from(&option.help);
                    items.push(menu.add(place, item, |_| {}));
                }
            });
        });
        for (place, &item) in items.iter().enumerate() {
            let disabled = options[place].disabled;
            self.change_state(item, |state| {
                state.selected = place == chosen;
                state.disabled = disabled;
            });
        }
        self.change_state(id, |state| state.expanded = true);
        // The keyboard finds the chosen option under the focus, or the first that is not disabled.
        if !by_pointer
            && let Some(place) = nearest_enabled(&options, chosen)
            && let Some(&item) = items.get(place)
        {
            self.focus_on(t, Some(item));
        }
    }

    /// A press of the item of a menu `item` in the list that the list to choose from `owner` opened:
    /// the option is chosen, and the list closes.
    pub(super) fn press_option(&mut self, owner: ElementId, item: ElementId) {
        let place = self
            .node(item)
            .and_then(|node| node.parent)
            .map(|menu| self.children(menu))
            .and_then(|items| items.iter().position(|&each| each == item));
        // Chosen first: its list closing makes a guarded choice wait again.
        if let Some(place) = place {
            self.choose(owner, place);
        }
        if let Some(root) = self.root_of(item) {
            self.close_layer(root, false);
        }
    }

    /// A key reached the list to choose from `id`, which holds the focus: closed, the arrows up and
    /// down choose the option before or after the chosen one, Home and End the first and the last,
    /// each passing over the options that are disabled, and Alt+Down or F4 open its list; open, the
    /// arrows up and down give the focus to the chosen option, or to the nearest one that is not
    /// disabled. Gives whether it took the key.
    pub(super) fn choice_key(&mut self, id: ElementId, event: &KeyEvent) -> bool {
        let t = self.input_target(id);
        let Key::Named(named) = event.logical else {
            return false;
        };
        let Some(Kind::Choice { options, .. }) = self.node(id).map(|node| &node.element.kind)
        else {
            return false;
        };
        let last = options.len().saturating_sub(1);
        let chosen = self.chosen(id).unwrap_or(0);
        // Open, the arrows go into its list, on the chosen option.
        if let Some(list) = self.owned_layer(id) {
            if !matches!(named, NamedKey::ArrowDown | NamedKey::ArrowUp) {
                return false;
            }
            let place = nearest_enabled(options, chosen);
            let items = self.children(list).first().map(|&menu| self.children(menu));
            if let (Some(place), Some(items)) = (place, items)
                && let Some(&item) = items.get(place)
            {
                self.focus_on(t, Some(item));
            }
            return true;
        }
        if !self.may_change(id) {
            return matches!(
                named,
                NamedKey::F4
                    | NamedKey::ArrowDown
                    | NamedKey::ArrowUp
                    | NamedKey::Home
                    | NamedKey::End
            );
        }
        let alt = self.interaction.of(t).modifiers.alt;
        let place = match named {
            NamedKey::ArrowDown if alt => {
                self.press_choice(id);
                return true;
            }
            NamedKey::F4 => {
                self.press_choice(id);
                return true;
            }
            NamedKey::ArrowDown => enabled(options, chosen, 1, 1),
            NamedKey::ArrowUp => enabled(options, chosen, 1, -1),
            NamedKey::Home => enabled(options, 0, 0, 1),
            NamedKey::End => enabled(options, last, 0, -1),
            _ => return false,
        };
        if let Some(place) = place {
            self.choose(id, place);
        }
        true
    }

    /// Chooses the option at `place` of the list to choose from `id`, as the user does: the program
    /// reads [`ActionKind::Changed`] then [`ActionKind::Committed`] when the choice changed. Gives
    /// whether `id` is a list to choose from that [takes it now](Ui::may_change), and `place` one of
    /// its options.
    pub(crate) fn choose(&mut self, id: ElementId, place: usize) -> bool {
        if !self.may_change(id) {
            return false;
        }
        let Some(node) = self.node_mut(id) else {
            return false;
        };
        let Kind::Choice { options, .. } = &node.element.kind else {
            return false;
        };
        if options.get(place).is_none_or(|option| option.disabled) {
            return false;
        }
        let Some(Control::Choice { chosen, .. }) = node.control.as_mut() else {
            return false;
        };
        if *chosen == place {
            return true;
        }
        *chosen = place;
        self.mark_paint(id);
        self.mark_meaning(id);
        for kind in [ActionKind::Changed, ActionKind::Committed] {
            self.queue(Some(id), kind(FieldValue::Chosen(place)));
        }
        true
    }

    /// The list to choose from that opened the layer that holds `item`, if one did.
    pub(super) fn option_owner(&self, item: ElementId) -> Option<ElementId> {
        let owner = self.layer_owner(self.root_of(item)?)?;
        self.node(owner)
            .is_some_and(|node| matches!(node.element.kind, Kind::Choice { .. }))
            .then_some(owner)
    }
}

/// The first option of `options` that is not disabled, from `from` and `skip` places past it, in
/// the direction of `towards`, 1 or -1; none where there is none that way.
fn enabled(options: &[ChoiceOption], from: usize, skip: usize, towards: isize) -> Option<usize> {
    let mut place = from.checked_add_signed(towards * skip as isize)?;
    while let Some(option) = options.get(place) {
        if !option.disabled {
            return Some(place);
        }
        place = place.checked_add_signed(towards)?;
    }
    None
}

/// The option of `options` nearest to `place` that is not disabled, itself or after it first.
fn nearest_enabled(options: &[ChoiceOption], place: usize) -> Option<usize> {
    enabled(options, place, 0, 1).or_else(|| enabled(options, place, 0, -1))
}
