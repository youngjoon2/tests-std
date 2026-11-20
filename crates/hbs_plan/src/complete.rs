//! Completion at a byte offset of a test file (design 5, design 6.10; plan OD-34 (a);
//! description document, section 8).

use hbs_bench::DutValue;
use hbs_catalog::{CommandId, CommandKind, DeviceType, Param, ReadingClass, Registry, TypeLookup};
use hbs_schema::{Name, TypeName, ValueType};
use hbs_script::{EditOp, Node, NodeKind, ParamType, edit};
use hbs_text::{ByteRange, LineId, Patch};

use crate::input::{DutInput, ImportTarget, SourceFile};

/// The most candidates one completion gives. The candidates past it are counted in
/// [`Completion::omitted`], never dropped silently and never stood in for by a marker element.
/// The G lane names this constant and defines none of its own (S2-C plan section 8).
pub const COMPLETION_ITEMS_MAX: usize = 200;

/// Where completion is asked and what it binds against.
#[derive(Clone, Copy, Debug)]
pub struct CompletionInput<'a> {
    /// The closure, as [`PlanInput::files`](crate::PlanInput::files) holds it.
    pub files: &'a [SourceFile<'a>],
    /// The file the caret is in, as an index into `files`.
    pub file: usize,
    /// The caret: a byte offset into that file's document.
    pub offset: usize,
    /// The command files of pack groups, as [`PlanInput::pack_groups`](crate::PlanInput::pack_groups).
    pub pack_groups: &'a [(CommandId, usize)],
    pub registry: &'a Registry,
    /// The profile roles, `$dut.` values and `dut.` procedures come from. `None`: only the
    /// roles of the `uses` lines are offered.
    pub dut: Option<DutInput<'a>>,
}

/// What a candidate is.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CandidateKind {
    Keyword,
    Role,
    /// A verb, a reading or a stream of a type.
    Member,
    /// A parameter the line does not write yet.
    Argument,
    Unit,
    /// A word of an enumeration.
    Word,
    /// A `$dut.` value of the profile.
    DutValue,
    /// A group a `call` can name.
    Group,
    Type,
    /// A `$name` of a `let`, a loop variable or a `param`.
    Reference,
}

/// One candidate: what is shown and the patches that apply it as one edit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Candidate {
    pub label: String,
    pub kind: CandidateKind,
    /// Applied together, ascending by range. A candidate that needs a `uses` line carries the
    /// patch of `hbs_script`'s `InsertUses` too.
    pub patches: Vec<Patch>,
    /// The declaration's help. `None` is "제공 안 됨": no text is made from a name.
    pub help: Option<String>,
}

/// The candidates at one caret.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Completion {
    /// In the order of design 5 and of the description document, section 8.
    pub candidates: Vec<Candidate>,
    /// How many candidates past [`COMPLETION_ITEMS_MAX`] were cut. `0`: none was.
    pub omitted: usize,
}

/// The candidates at the caret of `input`. Pure: it reads no clock and no file (description
/// document, section 8).
///
/// The place is read from the text of the caret's line before the caret: at the head of a
/// line the roles; after `ROLE.` the verbs of its type (after `start`, its streams; in a
/// condition, its readings: levels only outside a window); after a member the required
/// arguments the line does not write yet; after `NAME=` or a comparison the words of the
/// enumeration, the units of the dimension after a number and the `$dut.` values of the
/// profile whose type fits; after `call` the groups the file can call; after `uses` the types.
/// Each category in declaration order, never sorted again; a typed prefix keeps the
/// candidates that start with it and the patch replaces it.
pub fn complete(input: &CompletionInput<'_>) -> Completion {
    let candidates = match input.files.get(input.file) {
        Some(file) => Completer { input, file }.candidates(),
        None => Vec::new(),
    };
    let omitted = candidates.len().saturating_sub(COMPLETION_ITEMS_MAX);
    Completion {
        candidates: candidates.into_iter().take(COMPLETION_ITEMS_MAX).collect(),
        omitted,
    }
}

/// The comparison operators of a condition and the words of its other tests (design 6.4).
const TESTS: [&str; 9] = [
    "==", "!=", "<", "<=", ">", ">=", "in", "contains", "matches",
];

/// The keywords after which a condition starts.
const CONDITION_HEADS: [&str; 3] = ["expect", "always", "never"];

/// The caret of a completion in its file.
struct Completer<'i, 'a> {
    input: &'i CompletionInput<'a>,
    file: &'i SourceFile<'a>,
}

impl<'a> Completer<'_, 'a> {
    /// The candidates of the caret's place, in order.
    fn candidates(&self) -> Vec<Candidate> {
        let document = self.file.document;
        let offset = self.input.offset;
        let Some(line) = document
            .lines()
            .iter()
            .find(|line| line.content.start <= offset && offset <= line.content.end)
        else {
            return Vec::new();
        };
        let Some(before) = document.text(ByteRange {
            start: line.content.start,
            end: offset,
        }) else {
            return Vec::new();
        };
        let rest = before.trim_start_matches(' ');
        let parents = parents_of(&self.file.script.nodes, line.id).unwrap_or_default();
        let in_window = parents
            .last()
            .is_some_and(|parent| matches!(parent.kind, NodeKind::Within(_)));
        let group = parents
            .iter()
            .find(|parent| matches!(parent.kind, NodeKind::Group(_)))
            .copied();
        let words: Vec<&str> = rest.split(' ').collect();
        let Some((head, more)) = words.split_first() else {
            return Vec::new();
        };
        if more.is_empty() {
            return match head.split_once('.') {
                Some((role, typed)) if !typed.contains('.') => {
                    self.members(role, typed, Member::Verb, group)
                }
                Some(_) => Vec::new(),
                None => self.roles(head, group),
            };
        }
        match *head {
            "call" => match more {
                [typed] => self.groups(typed),
                _ => Vec::new(),
            },
            "uses" => match more {
                [typed] => self.types(typed),
                _ => Vec::new(),
            },
            "start" => match more {
                [target] => match target.split_once('.') {
                    Some((role, typed)) => self.members(role, typed, Member::Stream, group),
                    None => self.roles(target, group),
                },
                _ => Vec::new(),
            },
            "let" => match more {
                [_, "=", source @ ..] => self.condition(source, in_window, group),
                _ => Vec::new(),
            },
            "wait" => match more {
                ["until", condition @ ..] => self.condition(condition, false, group),
                _ => Vec::new(),
            },
            "watch" => match more {
                [_, condition @ ..] => self.condition(condition, true, group),
                _ => Vec::new(),
            },
            keyword if CONDITION_HEADS.contains(&keyword) => {
                self.condition(more, in_window || keyword != "expect", group)
            }
            member => match member.split_once('.') {
                Some((role, verb)) => self.after_member(role, verb, more, group),
                None => Vec::new(),
            },
        }
    }

    /// The type of the role a line names: a role parameter of the enclosing group, or a role
    /// of the file's `uses` lines.
    fn role_type(&self, role: &str, group: Option<&Node>) -> Option<&'a DeviceType> {
        let name = Name::new(role)?;
        let type_name = match group {
            Some(group) => group.children.iter().find_map(|child| match &child.kind {
                NodeKind::Param(param) if param.name.value == name => {
                    match &param.type_word.value {
                        ParamType::Word(word) => TypeName::new(word.as_str()),
                        ParamType::TypeName(type_name) => Some(type_name.clone()),
                        _ => None,
                    }
                }
                _ => None,
            })?,
            None => self
                .file
                .script
                .nodes
                .iter()
                .find_map(|node| match &node.kind {
                    NodeKind::Uses(uses) if uses.role.value == name => {
                        Some(uses.type_name.value.clone())
                    }
                    _ => None,
                })?,
        };
        match self.input.registry.lookup(&type_name) {
            TypeLookup::Found(kind) => Some(kind),
            _ => None,
        }
    }

    /// The groups the DUT role `role` needs. `None`: every group is offered (no profile, or a
    /// role parameter of a group).
    fn needs(&self, role: &str, group: Option<&Node>) -> Option<&'a [Name]> {
        if group.is_some() {
            return None;
        }
        let profile = self.input.dut?.profile;
        profile
            .roles
            .iter()
            .find(|found| found.name.as_str() == role)
            .map(|found| found.needs.as_slice())
    }

    /// Roles at the head of a line or of a condition: with a profile, the profile's roles in
    /// its order (a role without a `uses` line carries the patch of `InsertUses` that adds one);
    /// without one, the roles of the `uses` lines. In a group, its parameters.
    fn roles(&self, typed: &str, group: Option<&Node>) -> Vec<Candidate> {
        let at = self.typed_range(typed);
        if let Some(group) = group {
            return group
                .children
                .iter()
                .filter_map(|child| match &child.kind {
                    NodeKind::Param(param) => Some(param.name.value.as_str()),
                    _ => None,
                })
                .filter(|label| label.starts_with(typed))
                .map(|label| replace(label, CandidateKind::Role, at, None))
                .collect();
        }
        let uses: Vec<&Name> = self
            .file
            .script
            .nodes
            .iter()
            .filter_map(|node| match &node.kind {
                NodeKind::Uses(uses) => Some(&uses.role.value),
                _ => None,
            })
            .collect();
        let Some(dut) = self.input.dut else {
            return uses
                .into_iter()
                .map(Name::as_str)
                .filter(|label| label.starts_with(typed))
                .map(|label| replace(label, CandidateKind::Role, at, None))
                .collect();
        };
        let mut candidates = Vec::new();
        for role in &dut.profile.roles {
            let label = role.name.as_str();
            if !label.starts_with(typed) {
                continue;
            }
            if uses.contains(&&role.name) {
                candidates.push(replace(label, CandidateKind::Role, at, None));
                continue;
            }
            let op = EditOp::InsertUses {
                type_name: role.type_name.clone(),
                role: role.name.clone(),
            };
            // A role whose `uses` line cannot be added is not offered: choosing it would leave
            // a line that names an unknown role.
            let Ok(plan) = edit(self.file.document, self.file.script, &op) else {
                continue;
            };
            let mut patches = plan.patches;
            patches.push(Patch {
                range: at,
                text: label.to_owned(),
            });
            patches.sort_by_key(|patch| (patch.range.start, patch.range.end));
            candidates.push(Candidate {
                label: label.to_owned(),
                kind: CandidateKind::Role,
                patches,
                help: None,
            });
        }
        candidates
    }

    /// The members of the role's type of one kind, in the type's order (base members, then the
    /// members of the groups the DUT role needs).
    fn members(
        &self,
        role: &str,
        typed: &str,
        member: Member,
        group: Option<&Node>,
    ) -> Vec<Candidate> {
        let Some(kind) = self.role_type(role, group) else {
            return Vec::new();
        };
        let needs = self.needs(role, group);
        let offered = |of: &Option<Name>| match (of, needs) {
            (None, _) | (Some(_), None) => true,
            (Some(group), Some(needs)) => needs.contains(group),
        };
        let at = self.typed_range(typed);
        let listed: Vec<(&Name, Option<&String>)> = match member {
            Member::Verb => kind
                .verbs
                .iter()
                .filter(|verb| offered(&verb.group))
                .map(|verb| (&verb.name, verb.help.as_ref()))
                .collect(),
            Member::Reading { levels_only } => kind
                .readings
                .iter()
                .filter(|reading| offered(&reading.group))
                .filter(|reading| !levels_only || reading.class == ReadingClass::Level)
                .map(|reading| (&reading.name, reading.help.as_ref()))
                .collect(),
            Member::Stream => kind
                .streams
                .iter()
                .filter(|stream| offered(&stream.group))
                .map(|stream| (&stream.name, stream.help.as_ref()))
                .collect(),
        };
        listed
            .into_iter()
            .filter(|(name, _)| name.as_str().starts_with(typed))
            .map(|(name, help)| replace(name.as_str(), CandidateKind::Member, at, help.cloned()))
            .collect()
    }

    /// After `ROLE.VERB` and its arguments.
    fn after_member(
        &self,
        role: &str,
        verb: &str,
        more: &[&str],
        group: Option<&Node>,
    ) -> Vec<Candidate> {
        let Some(kind) = self.role_type(role, group) else {
            return Vec::new();
        };
        let Some(verb) = Name::new(verb).and_then(|verb| kind.verb(&verb)) else {
            return Vec::new();
        };
        self.arguments(&verb.params, more)
    }

    /// The arguments of a member or a reading written as `more`, the last being typed: after
    /// `NAME=` the values of that parameter, else the required parameters the line does not
    /// write, whose patch writes `NAME=`.
    fn arguments(&self, params: &[Param], more: &[&str]) -> Vec<Candidate> {
        let Some((typed, written)) = more.split_last() else {
            return Vec::new();
        };
        if let Some((name, value)) = typed.split_once('=') {
            let Some(param) = params.iter().find(|param| param.name.as_str() == name) else {
                return Vec::new();
            };
            return self.values(&param.value_type, value);
        }
        let given: Vec<&str> = written
            .iter()
            .filter_map(|argument| argument.split_once('=').map(|(name, _)| name))
            .collect();
        let at = self.typed_range(typed);
        params
            .iter()
            .filter(|param| param.required && !given.contains(&param.name.as_str()))
            .filter(|param| param.name.as_str().starts_with(typed))
            .map(|param| Candidate {
                label: param.name.as_str().to_owned(),
                kind: CandidateKind::Argument,
                patches: vec![Patch {
                    range: at,
                    text: format!("{}=", param.name.as_str()),
                }],
                help: param.help.clone(),
            })
            .collect()
    }

    /// A condition written as `words`, the last being typed: the role or reading of its
    /// source, the reading's arguments, or a value of the read field after its test word.
    fn condition(&self, words: &[&str], in_window: bool, group: Option<&Node>) -> Vec<Candidate> {
        let Some((source, after)) = words.split_first() else {
            return Vec::new();
        };
        let Some((role, reading)) = source.split_once('.') else {
            return match after {
                [] => self.roles(source, group),
                _ => Vec::new(),
            };
        };
        if after.is_empty() {
            if reading.contains('.') {
                return Vec::new();
            }
            let member = Member::Reading {
                levels_only: !in_window,
            };
            return self.members(role, reading, member, group);
        }
        let Some(kind) = self.role_type(role, group) else {
            return Vec::new();
        };
        let (reading_name, field_name) = match reading.split_once('.') {
            Some((reading, field)) => (reading, Some(field)),
            None => (reading, None),
        };
        let Some(declared) = Name::new(reading_name).and_then(|name| kind.reading(&name)) else {
            return Vec::new();
        };
        let Some(test) = after.iter().position(|word| TESTS.contains(word)) else {
            return self.arguments(&declared.params, after);
        };
        let Some((typed, _)) = after.split_last() else {
            return Vec::new();
        };
        if test + 1 >= after.len() {
            return Vec::new();
        }
        let field = match field_name {
            Some(field) => declared
                .fields
                .iter()
                .find(|candidate| candidate.name.as_str() == field),
            None => match (&declared.default_field, declared.fields.as_slice()) {
                (Some(default), _) => declared
                    .fields
                    .iter()
                    .find(|candidate| candidate.name == *default),
                (None, [single]) => Some(single),
                _ => None,
            },
        };
        match field {
            Some(field) => self.values(&field.value_type, typed),
            None => Vec::new(),
        }
    }

    /// The values a place of type `value_type` takes for the typed text `typed`: after a
    /// number the units of the dimension in the order of the unit table; else the words of an
    /// enumeration (`true`, `false` for a `bool`); after `$dut.` the values of the profile
    /// whose type fits, in the profile's order.
    fn values(&self, value_type: &ValueType, typed: &str) -> Vec<Candidate> {
        let number_end = typed
            .char_indices()
            .find(|(_, letter)| !(letter.is_ascii_digit() || matches!(letter, '.' | '-' | '_')))
            .map_or(typed.len(), |(at, _)| at);
        if number_end > 0 {
            let ValueType::Quantity(dimension) = value_type else {
                return Vec::new();
            };
            let unit_typed = typed.get(number_end..).unwrap_or("");
            let at = self.typed_range(unit_typed);
            return self
                .input
                .registry
                .units_of(dimension)
                .into_iter()
                .filter(|unit| unit.symbol.starts_with(unit_typed))
                .map(|unit| replace(&unit.symbol, CandidateKind::Unit, at, None))
                .collect();
        }
        let at = self.typed_range(typed);
        let words: Vec<&str> = match value_type {
            ValueType::Enum(words) => words.iter().map(Name::as_str).collect(),
            ValueType::Bool => vec!["true", "false"],
            _ => Vec::new(),
        };
        let mut candidates: Vec<Candidate> = words
            .into_iter()
            .filter(|word| word.starts_with(typed))
            .map(|word| replace(word, CandidateKind::Word, at, None))
            .collect();
        if typed.starts_with('$')
            && let Some(dut) = self.input.dut
        {
            for (path, value) in dut.profile.values() {
                let label = format!("$dut.{path}");
                if label.starts_with(typed) && dut_fits(&value, value_type) {
                    candidates.push(replace(&label, CandidateKind::DutValue, at, None));
                }
            }
        }
        candidates
    }

    /// The groups a `call` can name: the file's own groups and those of its imports, the
    /// procedures of the profile (`dut.<name>`), the group commands of the registry.
    fn groups(&self, typed: &str) -> Vec<Candidate> {
        let at = self.typed_range(typed);
        let mut labels: Vec<(String, Option<String>)> = Vec::new();
        let own = |nodes: &[Node], prefix: &str, labels: &mut Vec<(String, Option<String>)>| {
            for node in nodes {
                if let NodeKind::Group(name) = &node.kind {
                    labels.push((format!("{prefix}{}", name.value.as_str()), None));
                }
            }
        };
        own(&self.file.script.nodes, "", &mut labels);
        for (_, target) in &self.file.imports {
            if let ImportTarget::File(index) = target
                && let Some(imported) = self.input.files.get(*index)
            {
                own(&imported.script.nodes, "", &mut labels);
            }
        }
        if let Some(procedures) = self.input.dut.and_then(|dut| dut.procedures)
            && let Some(file) = self.input.files.get(procedures)
        {
            own(&file.script.nodes, "dut.", &mut labels);
        }
        for command in self.input.registry.commands() {
            if command.kind == CommandKind::Group {
                labels.push((command.id.name.as_str().to_owned(), command.help.clone()));
            }
        }
        labels
            .into_iter()
            .filter(|(label, _)| label.starts_with(typed))
            .map(|(label, help)| replace(&label, CandidateKind::Group, at, help))
            .collect()
    }

    /// The type names of the registry, each once, in the registry's order.
    fn types(&self, typed: &str) -> Vec<Candidate> {
        let at = self.typed_range(typed);
        let mut seen: Vec<&str> = Vec::new();
        let mut candidates = Vec::new();
        for kind in self.input.registry.types() {
            let label = kind.id.name.as_str();
            if seen.contains(&label) || !label.starts_with(typed) {
                continue;
            }
            seen.push(label);
            candidates.push(replace(label, CandidateKind::Type, at, kind.help.clone()));
        }
        candidates
    }

    /// The range of the `typed` bytes right before the caret.
    fn typed_range(&self, typed: &str) -> ByteRange {
        ByteRange {
            start: self.input.offset.saturating_sub(typed.len()),
            end: self.input.offset,
        }
    }
}

/// Which members of a type a place offers.
#[derive(Clone, Copy)]
enum Member {
    Verb,
    Reading { levels_only: bool },
    Stream,
}

/// A candidate whose one patch replaces the typed bytes at `at` with its label.
fn replace(label: &str, kind: CandidateKind, at: ByteRange, help: Option<String>) -> Candidate {
    Candidate {
        label: label.to_owned(),
        kind,
        patches: vec![Patch {
            range: at,
            text: label.to_owned(),
        }],
        help,
    }
}

/// Whether a value of the profile fits a place of type `value_type`.
fn dut_fits(value: &DutValue, value_type: &ValueType) -> bool {
    match (value, value_type) {
        (DutValue::Quantity(quantity), ValueType::Quantity(dimension)) => {
            quantity.unit.dimension == *dimension
        }
        (DutValue::Text(_), ValueType::Text)
        | (DutValue::Int(_), ValueType::Int | ValueType::Address)
        | (DutValue::Bool(_), ValueType::Bool)
        | (DutValue::Image(_), ValueType::Image | ValueType::Path) => true,
        _ => false,
    }
}

/// The nodes above the line `id`, outermost first. The depth of a script is bounded by
/// `hbs_script::MAX_DEPTH`, so the recursion is too.
fn parents_of(nodes: &[Node], id: LineId) -> Option<Vec<&Node>> {
    for node in nodes {
        if node.line == id {
            return Some(Vec::new());
        }
        if let Some(mut inner) = parents_of(&node.children, id) {
            inner.insert(0, node);
            return Some(inner);
        }
    }
    None
}
