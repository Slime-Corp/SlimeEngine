//! The actions that a program declares, each once: what its menus, its shortcuts, its palette of
//! commands and agents run, by one name
//! (`docs/adr/0293-actions-declared-once-in-uwuis-core-undo-and-the-journal-the-programs.md`).
//!
//! A program makes its [`Declaration`]s in one public function that takes nothing, and gathers them
//! in one [`Actions`], which refuses a set that contradicts itself: the same set at each run of one
//! version, whatever its files, its settings or its documents, since a system lists a program's
//! actions without running it. A name never comes back for another action in a later version.
//! [`Actions::call`] alone makes a [`Call`], an action's
//! name with its arguments: a name that no declaration holds, or an argument that its declaration
//! does not take, never becomes one, whoever asks. An interface takes the set
//! ([`Ui::set_actions`](crate::tree::Ui::set_actions)) and gives the program each call that a
//! person or an agent makes, as [`ActionKind::Run`](crate::action::ActionKind::Run); a program
//! without an interface checks the calls that agents send it with the same set.
//!
//! ```
//! use uwui::declaration::{Actions, Declaration, Parameter, Value};
//!
//! let actions = Actions::new([
//!     Declaration::new("file.save", "Save", "file")
//!         .described("Writes the document to its file.")
//!         .for_agents(),
//!     Declaration::new("view.zoom", "Zoom", "view")
//!         .described("Shows the document larger or smaller.")
//!         .takes(Parameter::number("factor", "1 for its own size, 2 for twice."))
//!         .for_agents(),
//! ])?;
//! let zoom = actions.call("view.zoom", [("factor", Value::Number(2.0))])?;
//! assert_eq!(zoom.name(), "view.zoom");
//! assert_eq!(zoom.number("factor"), 2.0);
//! assert!(actions.bare_call("view.zoom").is_err(), "`factor` is missing");
//! assert!(actions.bare_call("file.erase").is_err(), "no such action");
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

use std::borrow::Cow;
use std::collections::HashMap;

use crate::action::Origin;

/// A text of a declaration: written in the program's code, or made as it starts.
type Text = Cow<'static, str>;

/// The most characters of the name of an action or of a parameter: what every system that
/// reads declarations takes.
pub const MAX_NAME: usize = 64;

/// An action that a program declares.
///
/// It says what the action is, never what runs it: the program matches the name of the [`Call`]
/// that it is given. Unless [`Declaration::for_agents`] says so, the person alone runs it: a
/// program that forgets to say keeps agents out.
#[derive(Clone, Debug, PartialEq)]
pub struct Declaration {
    name: Text,
    label: Text,
    description: Text,
    family: Text,
    parameters: Vec<Parameter>,
    asks: Asks,
    undoable: bool,
    needs_window: bool,
    undoes: bool,
    redoes: bool,
}

/// What an action asks of who runs it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Asks {
    /// The person: no agent runs it, whatever the person lent it, by its name nor through the
    /// interface.
    #[default]
    Person,
    /// The right to act in the program, which the person gives an agent.
    Act,
}

impl Declaration {
    /// The action `name`, `file.save`, which a person reads as `label`, `Save`, among those of
    /// `family`, `file`, by which an agent finds it. The person's alone, not one that can be
    /// undone, and without a parameter, until the methods below say otherwise.
    pub fn new(name: impl Into<Text>, label: impl Into<Text>, family: impl Into<Text>) -> Self {
        Self {
            name: name.into(),
            label: label.into(),
            description: Text::Borrowed(""),
            family: family.into(),
            parameters: Vec::new(),
            asks: Asks::default(),
            undoable: false,
            needs_window: false,
            undoes: false,
            redoes: false,
        }
    }

    /// The action, which `description` tells in a sentence or two, to an agent that chooses among
    /// them: what it does, and what it needs beforehand.
    #[must_use]
    pub fn described(mut self, description: impl Into<Text>) -> Self {
        self.description = description.into();
        self
    }

    /// The action, taking `parameter` after those before it.
    #[must_use]
    pub fn takes(mut self, parameter: Parameter) -> Self {
        self.parameters.push(parameter);
        self
    }

    /// The action, which the agents that the person lets act run too ([`Asks::Act`]).
    #[must_use]
    pub fn for_agents(mut self) -> Self {
        self.asks = Asks::Act;
        self
    }

    /// The action, whose every run the program's undo takes back.
    #[must_use]
    pub fn undoable(mut self) -> Self {
        self.undoable = true;
        self
    }

    /// The action, which works in the program's window alone, on what it shows: a run of the program
    /// without one refuses it, saying so.
    #[must_use]
    pub fn in_the_window(mut self) -> Self {
        self.needs_window = true;
        self
    }

    /// The action, the program's undo: it takes back the last thing done that can be.
    #[must_use]
    pub fn undoes(mut self) -> Self {
        self.undoes = true;
        self
    }

    /// The action, the program's redo: it does again what the undo took back.
    #[must_use]
    pub fn redoes(mut self) -> Self {
        self.redoes = true;
        self
    }

    /// The name that runs it: `file.save`.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// What a person reads in a menu or the palette: `Save`.
    pub fn label(&self) -> &str {
        &self.label
    }

    /// What it does, in a sentence or two; empty where the program says nothing.
    pub fn description(&self) -> &str {
        &self.description
    }

    /// The family by which an agent finds it: `file`.
    pub fn family(&self) -> &str {
        &self.family
    }

    /// Its parameters, in their order; a call gives each of them.
    pub fn parameters(&self) -> &[Parameter] {
        &self.parameters
    }

    /// What it asks of who runs it.
    pub fn asks(&self) -> Asks {
        self.asks
    }

    /// Whether the program's undo takes back what it does.
    pub fn is_undoable(&self) -> bool {
        self.undoable
    }

    /// Whether it works in the program's window alone ([`Declaration::in_the_window`]).
    pub fn needs_window(&self) -> bool {
        self.needs_window
    }
}

/// A parameter of an action, which each call gives a value.
#[derive(Clone, Debug, PartialEq)]
pub struct Parameter {
    name: Text,
    description: Text,
    kind: ParameterKind,
}

/// What a parameter holds.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum ParameterKind {
    /// Any text.
    Text,
    /// The path of a file or a directory on the program's machine, as text.
    Path,
    /// A whole number.
    Whole,
    /// A finite number; a whole one given for it is read as the nearest that an `f64` holds.
    Number,
    /// The value of one of these.
    OneOf(Vec<Choice>),
}

/// One of the values that a parameter chooses among ([`Parameter::one_of`]), and what a person
/// reads for it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Choice {
    value: Text,
    label: Text,
}

impl Choice {
    /// The choice that a call gives as `value`, `left`, and that a person reads as `label`, `To the
    /// left`.
    pub fn new(value: impl Into<Text>, label: impl Into<Text>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
        }
    }

    /// What a call gives for it: `left`.
    pub fn value(&self) -> &str {
        &self.value
    }

    /// What a person reads for it.
    pub fn label(&self) -> &str {
        &self.label
    }
}

impl From<&'static str> for Choice {
    /// The choice that a person reads as a call gives it.
    fn from(value: &'static str) -> Self {
        Self::new(value, value)
    }
}

impl Parameter {
    fn of(name: impl Into<Text>, description: impl Into<Text>, kind: ParameterKind) -> Self {
        Self {
            name: name.into(),
            description: description.into(),
            kind,
        }
    }

    /// The parameter `name`, any text, which `description` tells.
    pub fn text(name: impl Into<Text>, description: impl Into<Text>) -> Self {
        Self::of(name, description, ParameterKind::Text)
    }

    /// The parameter `name`, a path.
    pub fn path(name: impl Into<Text>, description: impl Into<Text>) -> Self {
        Self::of(name, description, ParameterKind::Path)
    }

    /// The parameter `name`, a whole number.
    pub fn whole(name: impl Into<Text>, description: impl Into<Text>) -> Self {
        Self::of(name, description, ParameterKind::Whole)
    }

    /// The parameter `name`, a finite number.
    pub fn number(name: impl Into<Text>, description: impl Into<Text>) -> Self {
        Self::of(name, description, ParameterKind::Number)
    }

    /// The parameter `name`, one of `choices`.
    pub fn one_of<T: Into<Choice>>(
        name: impl Into<Text>,
        description: impl Into<Text>,
        choices: impl IntoIterator<Item = T>,
    ) -> Self {
        let choices = choices.into_iter().map(Into::into).collect();
        Self::of(name, description, ParameterKind::OneOf(choices))
    }

    /// Its name: `path`.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// What it is, in a sentence.
    pub fn description(&self) -> &str {
        &self.description
    }

    /// What it holds.
    pub fn kind(&self) -> &ParameterKind {
        &self.kind
    }

    /// `value` as this parameter holds it, a whole number given for a number read as one; none
    /// where it takes none such.
    fn read(&self, value: Value) -> Option<Value> {
        match (&self.kind, value) {
            (ParameterKind::Text | ParameterKind::Path, value @ Value::Text(_))
            | (ParameterKind::Whole, value @ Value::Whole(_)) => Some(value),
            (ParameterKind::Number, Value::Whole(whole)) => Some(Value::Number(whole as f64)),
            (ParameterKind::Number, Value::Number(number)) if number.is_finite() => {
                Some(Value::Number(number))
            }
            (ParameterKind::OneOf(choices), Value::Text(text))
                if choices.iter().any(|choice| choice.value == text) =>
            {
                Some(Value::Text(text))
            }
            _ => None,
        }
    }

    /// The refusal of a value of another kind, that a call of `action` gives.
    pub(crate) fn wrong(&self, action: &str) -> CallError {
        CallError::Wrong {
            action: action.to_owned(),
            parameter: self.name.to_string(),
            expected: self.expected(),
        }
    }

    /// What it takes, as an error says it.
    fn expected(&self) -> String {
        match &self.kind {
            ParameterKind::Text => "a text".to_owned(),
            ParameterKind::Path => "a path, as text".to_owned(),
            ParameterKind::Whole => "a whole number".to_owned(),
            ParameterKind::Number => "a finite number".to_owned(),
            ParameterKind::OneOf(choices) => {
                let values: Vec<&str> = choices.iter().map(Choice::value).collect();
                format!("one of `{}`", values.join("`, `"))
            }
        }
    }
}

/// The value that a call gives a parameter.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum Value {
    /// A text, a path, or the value of one of a parameter's choices.
    Text(String),
    /// A whole number.
    Whole(i64),
    /// A number.
    Number(f64),
}

impl From<&str> for Value {
    fn from(text: &str) -> Self {
        Self::Text(text.to_owned())
    }
}

impl From<String> for Value {
    fn from(text: String) -> Self {
        Self::Text(text)
    }
}

/// An action to run: the name of one declared, and a value of each of its parameters' kinds, in
/// their order. [`Actions::call`] alone makes one.
#[derive(Clone, Debug, PartialEq)]
pub struct Call {
    name: Text,
    arguments: Vec<(Text, Value)>,
}

impl Call {
    /// The action's name: `view.zoom`.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Its arguments, each with its parameter's name, in the order of the declaration.
    pub fn arguments(&self) -> impl ExactSizeIterator<Item = (&str, &Value)> {
        self.arguments
            .iter()
            .map(|(name, value)| (name.as_ref(), value))
    }

    fn value(&self, parameter: &str) -> &Value {
        self.arguments
            .iter()
            .find(|(name, _)| name == parameter)
            .map(|(_, value)| value)
            .unwrap_or_else(|| panic!("`{}` declares no parameter `{parameter}`", self.name))
    }

    /// The number of what the call asks: another for another action or other arguments.
    pub(crate) fn number_of_answer(&self) -> u64 {
        use std::hash::{DefaultHasher, Hash, Hasher};
        let mut hasher = DefaultHasher::new();
        self.name.hash(&mut hasher);
        for (_, value) in &self.arguments {
            match value {
                Value::Text(text) => text.hash(&mut hasher),
                Value::Whole(whole) => whole.hash(&mut hasher),
                Value::Number(number) => number.to_bits().hash(&mut hasher),
            }
        }
        hasher.finish()
    }

    /// The text of `parameter`, declared a text, a path or one of several.
    ///
    /// # Panics
    ///
    /// If the action declares no such parameter, or another kind: the program's own mistake, as a
    /// call holds what its declaration says.
    pub fn text(&self, parameter: &str) -> &str {
        match self.value(parameter) {
            Value::Text(text) => text,
            _ => panic!("`{parameter}` of `{}` is not declared a text", self.name),
        }
    }

    /// The whole number of `parameter`.
    ///
    /// # Panics
    ///
    /// As [`Call::text`].
    pub fn whole(&self, parameter: &str) -> i64 {
        match self.value(parameter) {
            Value::Whole(whole) => *whole,
            _ => panic!("`{parameter}` of `{}` is not declared whole", self.name),
        }
    }

    /// The number of `parameter`.
    ///
    /// # Panics
    ///
    /// As [`Call::text`].
    pub fn number(&self, parameter: &str) -> f64 {
        match self.value(parameter) {
            Value::Number(number) => *number,
            _ => panic!("`{parameter}` of `{}` is not declared a number", self.name),
        }
    }
}

/// Every action that a program declares, in the order in which its palette and agents list them.
#[derive(Clone, Debug, Default)]
pub struct Actions {
    declared: Vec<Declaration>,
    places: HashMap<Text, usize>,
    undo: Option<usize>,
    redo: Option<usize>,
}

/// Why declarations make no set ([`Actions::new`]): a mistake in the program's own code, which its
/// first start shows.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum DeclarationError {
    /// A name that a system or a document could not hold.
    #[error(
        "`{0}` names no action: 1 to {MAX_NAME} of the letters a to z, digits, `.`, `_` and `-`, \
         from a letter"
    )]
    Name(String),
    /// A parameter's name that is not a word of code.
    #[error(
        "`{parameter}` of `{action}` names no parameter: 1 to {MAX_NAME} of the letters a to z, \
         digits and `_`, from a letter"
    )]
    Parameter {
        /// The action.
        action: String,
        /// The parameter's name.
        parameter: String,
    },
    /// An action, a parameter of one, or a choice of a parameter, given twice.
    #[error("`{0}` is declared twice")]
    Twice(String),
    /// A second undo, or a second redo.
    #[error("`{0}` and `{1}` are both declared as the program's undo, or as its redo")]
    History(String, String),
    /// One action, both the undo and the redo.
    #[error("`{0}` is declared as the program's undo and as its redo")]
    BothWays(String),
    /// A label or a family left empty, the description of an action for agents, who choose by it, or
    /// of a parameter of one, or the choices of a parameter that takes one of them.
    #[error("`{0}` is declared without its {1}")]
    Empty(String, &'static str),
}

/// Why a call is refused ([`Actions::call`]), as its sender reads it.
#[derive(Clone, Debug, PartialEq, thiserror::Error)]
#[non_exhaustive]
pub enum CallError {
    /// No declaration holds the name.
    #[error("the program declares no action `{0}`")]
    Undeclared(String),
    /// A parameter without its value.
    #[error("`{action}` needs `{parameter}`, {expected}")]
    Missing {
        /// The action.
        action: String,
        /// The parameter.
        parameter: String,
        /// What it takes.
        expected: String,
    },
    /// An argument that no parameter takes, or that one already took.
    #[error("`{action}` takes {}, not `{argument}`", taken(takes))]
    Unknown {
        /// The action.
        action: String,
        /// The argument's name.
        argument: String,
        /// The names of its parameters.
        takes: Vec<String>,
    },
    /// A value of another kind than its parameter's.
    #[error("`{parameter}` of `{action}` is {expected}")]
    Wrong {
        /// The action.
        action: String,
        /// The parameter.
        parameter: String,
        /// What it takes.
        expected: String,
    },
    /// An action of the person's alone ([`Asks::Person`]), asked by an agent.
    #[error("`{0}` is the person's alone: no agent runs it, whatever the person lent it")]
    Persons(String),
    /// An action that needs the program's window ([`Declaration::in_the_window`]), in a run without
    /// one.
    #[error("`{0}` works on what the program's window shows, and this run has no window")]
    NeedsWindow(String),
}

fn taken(takes: &[String]) -> String {
    match takes {
        [] => "no argument".to_owned(),
        takes => format!("`{}`, once each", takes.join("`, `")),
    }
}

/// Whether `name` starts with a letter and holds only small letters, digits and `also`.
fn named(name: &str, also: &[u8]) -> bool {
    name.len() <= MAX_NAME
        && name.as_bytes().first().is_some_and(u8::is_ascii_lowercase)
        && name
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || also.contains(&byte))
}

impl Actions {
    /// The set of `declared`, in their order.
    ///
    /// # Errors
    ///
    /// [`DeclarationError`], the first found: a name not written as one or given twice, an empty
    /// label or family, an action for agents that nothing describes, or a parameter of one, a
    /// parameter that takes one of nothing or of a value given twice, two undos, two redos, or one
    /// action that is both.
    pub fn new(declared: impl IntoIterator<Item = Declaration>) -> Result<Self, DeclarationError> {
        Self::default().with(declared)
    }

    /// The set, with `more` after its own: what a component that a program holds declares beside the
    /// program's.
    ///
    /// # Errors
    ///
    /// As [`Actions::new`], of the whole.
    pub fn with(
        mut self,
        more: impl IntoIterator<Item = Declaration>,
    ) -> Result<Self, DeclarationError> {
        let actions = &mut self;
        for declaration in more {
            let name = declaration.name.to_string();
            if !named(&name, b"._-") {
                return Err(DeclarationError::Name(name));
            }
            for (empty, what) in [
                (declaration.label.is_empty(), "label"),
                (declaration.family.is_empty(), "family"),
                (
                    declaration.asks != Asks::Person && declaration.description.is_empty(),
                    "description",
                ),
            ] {
                if empty {
                    return Err(DeclarationError::Empty(name, what));
                }
            }
            for (at, parameter) in declaration.parameters.iter().enumerate() {
                if !named(&parameter.name, b"_") {
                    return Err(DeclarationError::Parameter {
                        action: name,
                        parameter: parameter.name.to_string(),
                    });
                }
                let before = &declaration.parameters[..at];
                if before.iter().any(|each| each.name == parameter.name) {
                    return Err(DeclarationError::Twice(format!(
                        "{name}, {}",
                        parameter.name
                    )));
                }
                let named = || format!("{name}, {}", parameter.name);
                if declaration.asks != Asks::Person && parameter.description.is_empty() {
                    return Err(DeclarationError::Empty(named(), "description"));
                }
                if let ParameterKind::OneOf(choices) = &parameter.kind {
                    if choices.is_empty() {
                        return Err(DeclarationError::Empty(named(), "choices"));
                    }
                    for (at, choice) in choices.iter().enumerate() {
                        if choices[..at].iter().any(|each| each.value == choice.value) {
                            let twice = format!("{}, {}", named(), choice.value);
                            return Err(DeclarationError::Twice(twice));
                        }
                    }
                }
            }
            let place = actions.declared.len();
            let way = match (declaration.undoes, declaration.redoes) {
                (true, true) => return Err(DeclarationError::BothWays(name)),
                (true, false) => Some(&mut actions.undo),
                (false, true) => Some(&mut actions.redo),
                (false, false) => None,
            };
            if let Some(way) = way
                && let Some(first) = way.replace(place)
            {
                let first = actions.declared[first].name.to_string();
                return Err(DeclarationError::History(first, name));
            }
            if actions
                .places
                .insert(declaration.name.clone(), place)
                .is_some()
            {
                return Err(DeclarationError::Twice(name));
            }
            actions.declared.push(declaration);
        }
        Ok(self)
    }

    /// The declarations, in their order.
    pub fn iter(&self) -> std::slice::Iter<'_, Declaration> {
        self.declared.iter()
    }

    /// The declaration of the action `name`, if the program declares it.
    pub fn get(&self, name: &str) -> Option<&Declaration> {
        self.places.get(name).map(|&place| &self.declared[place])
    }

    /// The program's undo, if it declares one.
    pub fn undo(&self) -> Option<&Declaration> {
        self.undo.map(|place| &self.declared[place])
    }

    /// The program's redo, if it declares one.
    pub fn redo(&self) -> Option<&Declaration> {
        self.redo.map(|place| &self.declared[place])
    }

    /// Whether `call` is one that this set makes: another program's may name an action that this one
    /// declares otherwise.
    pub fn declares(&self, call: &Call) -> bool {
        self.get(&call.name).is_some_and(|declared| {
            declared.parameters.len() == call.arguments.len()
                && declared.parameters.iter().zip(&call.arguments).all(
                    |(parameter, (name, value))| {
                        parameter.name == *name
                            && parameter.read(value.clone()).as_ref() == Some(value)
                    },
                )
        })
    }

    /// The declaration of the action `name`, which `origin` may run in a run of the program that has
    /// a window or not, `windowed`: the one rule that an agent's call by its name, its press and the
    /// program's own core ask.
    ///
    /// # Errors
    ///
    /// [`CallError::Undeclared`]; [`CallError::Persons`] for an agent's run of what asks the person;
    /// [`CallError::NeedsWindow`].
    pub fn allowed(
        &self,
        name: &str,
        origin: Origin,
        windowed: bool,
    ) -> Result<&Declaration, CallError> {
        let declared = self
            .get(name)
            .ok_or_else(|| CallError::Undeclared(name.to_owned()))?;
        if origin.is_agent() && declared.asks == Asks::Person {
            return Err(CallError::Persons(name.to_owned()));
        }
        if declared.needs_window && !windowed {
            return Err(CallError::NeedsWindow(name.to_owned()));
        }
        Ok(declared)
    }

    /// The call of the action `name`, which takes no parameter: what a key, a button or a line of
    /// the palette runs.
    ///
    /// # Errors
    ///
    /// As [`Actions::call`].
    pub fn bare_call(&self, name: &str) -> Result<Call, CallError> {
        self.call(name, std::iter::empty::<(&str, Value)>())
    }

    /// The call of the action `name` with `arguments`, each its parameter's name and its value, in
    /// any order.
    ///
    /// # Errors
    ///
    /// [`CallError`]: no such action, a parameter without its value, an argument that it does not
    /// take or takes once, a value of another kind.
    pub fn call<N: AsRef<str>>(
        &self,
        name: &str,
        arguments: impl IntoIterator<Item = (N, Value)>,
    ) -> Result<Call, CallError> {
        let declaration = self
            .get(name)
            .ok_or_else(|| CallError::Undeclared(name.to_owned()))?;
        let parameters = &declaration.parameters;
        let mut values: Vec<Option<Value>> = parameters.iter().map(|_| None).collect();
        for (argument, value) in arguments {
            let argument = argument.as_ref();
            let free = parameters
                .iter()
                .position(|parameter| parameter.name == argument)
                .filter(|&place| values[place].is_none());
            let Some(place) = free else {
                return Err(CallError::Unknown {
                    action: name.to_owned(),
                    argument: argument.to_owned(),
                    takes: parameters
                        .iter()
                        .map(|each| each.name.to_string())
                        .collect(),
                });
            };
            let parameter = &parameters[place];
            let read = parameter.read(value).ok_or_else(|| parameter.wrong(name))?;
            values[place] = Some(read);
        }
        let arguments = parameters
            .iter()
            .zip(values)
            .map(|(parameter, value)| {
                let value = value.ok_or_else(|| CallError::Missing {
                    action: name.to_owned(),
                    parameter: parameter.name.to_string(),
                    expected: parameter.expected(),
                })?;
                Ok((parameter.name.clone(), value))
            })
            .collect::<Result<_, CallError>>()?;
        Ok(Call {
            name: declaration.name.clone(),
            arguments,
        })
    }
}

impl<'a> IntoIterator for &'a Actions {
    type Item = &'a Declaration;
    type IntoIter = std::slice::Iter<'a, Declaration>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn actions() -> Actions {
        Actions::new([
            Declaration::new("edit.undo", "Undo", "history").undoes(),
            Declaration::new("edit.redo", "Redo", "history").redoes(),
            Declaration::new("view.move", "Move a panel", "view")
                .takes(Parameter::text("panel", "Its key."))
                .takes(Parameter::one_of("to", "Where.", ["left", "right"]))
                .described("Moves a panel.")
                .for_agents(),
            Declaration::new("play.speed", "Speed", "play")
                .takes(Parameter::number("speed", "1 for real time.")),
            Declaration::new("edit.go", "Go", "history")
                .takes(Parameter::whole("steps", "How many steps are done.")),
        ])
        .expect("declared")
    }

    #[test]
    fn an_action_is_the_person_s_until_it_says_it_is_for_agents() {
        let actions = actions();
        let asks = |name: &str| actions.get(name).expect("declared").asks();
        assert_eq!(asks("edit.undo"), Asks::Person);
        assert_eq!(asks("view.move"), Asks::Act);
        assert_eq!(actions.undo().map(Declaration::name), Some("edit.undo"));
        assert_eq!(actions.redo().map(Declaration::name), Some("edit.redo"));
    }

    #[test]
    fn a_set_that_contradicts_itself_is_refused() {
        let plain = |name: &'static str| Declaration::new(name, "Label", "family");
        let refused = |declared: Vec<Declaration>| Actions::new(declared).expect_err("refused");
        for name in ["", "File", "file save", "$file", "1file", ".file", "été"] {
            assert_eq!(
                refused(vec![Declaration::new(name, "L", "f")]),
                DeclarationError::Name(name.to_owned())
            );
        }
        let long = "a".repeat(MAX_NAME + 1);
        assert_eq!(
            refused(vec![Declaration::new(long.clone(), "L", "f")]),
            DeclarationError::Name(long)
        );
        assert!(Actions::new([Declaration::new("a".repeat(MAX_NAME), "L", "f")]).is_ok());
        assert_eq!(
            refused(vec![plain("a"), plain("b"), plain("a")]),
            DeclarationError::Twice("a".to_owned())
        );
        assert_eq!(
            refused(vec![plain("a").undoes(), plain("b").undoes()]),
            DeclarationError::History("a".to_owned(), "b".to_owned())
        );
        assert_eq!(
            refused(vec![plain("a").undoes().redoes()]),
            DeclarationError::BothWays("a".to_owned())
        );
        assert_eq!(
            refused(vec![Declaration::new("a", "", "f")]),
            DeclarationError::Empty("a".to_owned(), "label")
        );
        assert_eq!(
            refused(vec![plain("a").for_agents()]),
            DeclarationError::Empty("a".to_owned(), "description")
        );
        assert_eq!(
            refused(vec![plain("a").takes(Parameter::text("to-go", ""))]),
            DeclarationError::Parameter {
                action: "a".to_owned(),
                parameter: "to-go".to_owned()
            }
        );
        let twice = plain("a")
            .takes(Parameter::text("x", ""))
            .takes(Parameter::whole("x", ""));
        assert_eq!(
            refused(vec![twice]),
            DeclarationError::Twice("a, x".to_owned())
        );
        let nothing = plain("a").takes(Parameter::one_of("x", "", Vec::<Choice>::new()));
        assert_eq!(
            refused(vec![nothing]),
            DeclarationError::Empty("a, x".to_owned(), "choices")
        );
        let same = plain("a").takes(Parameter::one_of("x", "", ["left", "right", "left"]));
        assert_eq!(
            refused(vec![same]),
            DeclarationError::Twice("a, x, left".to_owned())
        );
        // An agent chooses by what is written of a parameter too; a person reads its label.
        let untold = plain("a").takes(Parameter::text("x", ""));
        assert!(Actions::new([untold.clone()]).is_ok());
        assert_eq!(
            refused(vec![untold.described("Does it.").for_agents()]),
            DeclarationError::Empty("a, x".to_owned(), "description")
        );
    }

    #[test]
    fn a_set_takes_a_component_s_after_its_own_and_refuses_a_name_of_both() {
        let plain = |name: &'static str| Declaration::new(name, "Label", "family");
        let both = actions().with([plain("panel.show")]).expect("a set");
        assert_eq!(
            both.iter().last().map(Declaration::name),
            Some("panel.show")
        );
        assert!(both.bare_call("edit.undo").is_ok());
        assert_eq!(
            actions().with([plain("edit.undo")]).expect_err("refused"),
            DeclarationError::Twice("edit.undo".to_owned())
        );
        assert_eq!(
            actions()
                .with([plain("back").undoes()])
                .expect_err("refused"),
            DeclarationError::History("edit.undo".to_owned(), "back".to_owned())
        );
    }

    #[test]
    fn a_call_holds_each_argument_in_the_declaration_s_order() {
        let call = actions()
            .call(
                "view.move",
                [("to", "left".into()), ("panel", "console".into())],
            )
            .expect("a call");
        assert_eq!(call.name(), "view.move");
        assert_eq!(call.text("panel"), "console");
        assert_eq!(call.text("to"), "left");
        let names: Vec<&str> = call.arguments().map(|(name, _)| name).collect();
        assert_eq!(names, ["panel", "to"]);
        // A whole number is a number, and a number is never cut to a whole one.
        let speed = actions().call("play.speed", [("speed", Value::Whole(2))]);
        assert_eq!(speed.expect("a call").number("speed"), 2.0);
        let steps = actions().call("edit.go", [("steps", Value::Whole(-1))]);
        assert_eq!(steps.expect("a call").whole("steps"), -1);
    }

    #[test]
    fn a_call_that_its_declaration_does_not_take_is_refused_saying_why() {
        let actions = actions();
        let said = |refused: Result<Call, CallError>| refused.expect_err("refused").to_string();
        assert_eq!(
            said(actions.bare_call("file.erase")),
            "the program declares no action `file.erase`"
        );
        assert_eq!(
            said(actions.call("view.move", [("panel", "console".into())])),
            "`view.move` needs `to`, one of `left`, `right`"
        );
        assert_eq!(
            said(actions.call("edit.undo", [("now", "yes".into())])),
            "`edit.undo` takes no argument, not `now`"
        );
        assert_eq!(
            said(actions.call(
                "edit.go",
                [("steps", Value::Whole(1)), ("steps", Value::Whole(2))]
            )),
            "`edit.go` takes `steps`, once each, not `steps`"
        );
        assert_eq!(
            said(actions.call("edit.go", [("steps", Value::Number(1.0))])),
            "`steps` of `edit.go` is a whole number"
        );
        for number in [f64::NAN, f64::INFINITY] {
            assert_eq!(
                said(actions.call("play.speed", [("speed", Value::Number(number))])),
                "`speed` of `play.speed` is a finite number"
            );
        }
        let up = [("panel", "console".into()), ("to", "up".into())];
        assert_eq!(
            said(actions.call("view.move", up)),
            "`to` of `view.move` is one of `left`, `right`"
        );
    }
}
