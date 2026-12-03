//! Completion at a byte offset of a test file (design 5, design 6.10; plan OD-34 (a);
//! description document, section 8).

use hbs_bench::DutValue;
use hbs_catalog::session::Session;
use hbs_catalog::{
    CommandDef, CommandId, CommandKind, CommandLookup, CommandOrigin, DeviceType, KEYWORD_ENTRIES,
    Param, ReadingClass, Registry, TypeLookup, group_command,
};
use hbs_schema::{Name, Quantity, Spanned, TypeName, ValueType};
use hbs_script::{
    Call, EditOp, Keyword, Node, NodeKind, Operand, ParamType, Reference, ValueExpr, edit,
};
use hbs_text::{ByteRange, LineId, Patch};

use crate::input::{DutInput, ImportTarget, ProcedureLayers, SourceFile};
use crate::value::{fits, listed, unify};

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
    /// The procedure files of the farther layers of `dut`'s profile, as
    /// [`ProcedureLayers::run`] holds them (judgment D-22; package FX-GEN-W2): their groups are
    /// `dut.` names too, after those of the nearer layers. `listed` is not read: the candidates
    /// are of the one profile `dut` names. The default is no farther layer.
    pub layers: ProcedureLayers<'a>,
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
    /// A code command a `call` can name (package CALC-G): in a `call` line after the groups,
    /// and in the value of a `let` or an `expect` outside a window, where a code command of one
    /// output is the only call that gives a value.
    Command,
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
/// line the keywords the place takes (in the order of design 6.2) and then the roles, where
/// the place takes a command line; after `ROLE.` the verbs of its type (after `start`, its
/// streams; in a condition, its readings: levels only outside a window and in an `always` or
/// a `watch always`, which hold their condition through a span while an event is an instant);
/// after a member the required arguments the line does not write yet; after `NAME=` or a
/// comparison the words of the enumeration, the units of the dimension after a number, the
/// `$dut.` values of the profile whose type fits and then the `$name`s in scope whose type
/// fits; after `call` the groups the file can call and the code commands of the registry, after
/// `call NAME` the arguments of the registry's command of that name (package CALC-G); as the
/// source of a `let` or an `expect` outside a window, after `call` the code commands of one
/// output, their arguments and a value of the output's type; after `uses` the types. Each
/// category in declaration order, never sorted again; a typed prefix keeps the candidates that
/// start with it and the patch replaces it.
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
        // A slot is a window to the lines under it (ADR 0067).
        let in_window = parents
            .last()
            .is_some_and(|parent| matches!(parent.kind, NodeKind::Within(_) | NodeKind::Slot(_)));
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
                Some((role, typed)) => self.members(role, typed, Member::Verb, group),
                None => self.line_head(head, line.content.start, before),
            };
        }
        match *head {
            "call" => match more {
                [typed] => {
                    let mut candidates = self.groups(typed);
                    candidates.extend(self.commands(typed, false));
                    candidates
                }
                [name, rest @ ..] => self.call_arguments(name, rest),
                [] => Vec::new(),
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
            // Contract change P3-C1: after `update` the session handles held above the line,
            // then the arguments the session declares in `update`.
            "update" => match more {
                [typed] => self.held_sessions(typed),
                [handle, rest @ ..] => match self.session_of_handle(handle) {
                    Some((_, session)) => {
                        let params: Vec<Param> = session
                            .params
                            .iter()
                            .filter(|param| session.update.contains(&param.name))
                            .map(|param| Param {
                                required: true,
                                ..param.clone()
                            })
                            .collect();
                        self.arguments(&params, rest)
                    }
                    None => Vec::new(),
                },
                [] => Vec::new(),
            },
            // The readings each condition offers (design 6.6; the second argument is "levels
            // only"): an event is read in a window (`expect`, `never`, `let`) and by `watch
            // never`. `always` and `watch always` hold their condition through a span and an
            // event is an instant (`always-on-event`), so they offer levels only, as `wait
            // until` and every condition outside a window do.
            // A `call` is a source only where its value is read once (`let` and `expect`
            // outside a window): a code command's output has no sample instants, so a window
            // line, `wait until` and `watch` refuse it (`source-not-sampled`).
            "let" => match more {
                [_, "=", source @ ..] => self.condition(source, !in_window, !in_window, group),
                _ => Vec::new(),
            },
            "wait" => match more {
                ["until", condition @ ..] => self.condition(condition, true, false, group),
                _ => Vec::new(),
            },
            "watch" => match more {
                [mode, condition @ ..] => {
                    self.condition(condition, *mode == "always", false, group)
                }
                _ => Vec::new(),
            },
            "expect" => self.condition(more, !in_window, !in_window, group),
            // A line of an ordered expectation reads an event in a window (ADR 0067).
            "then" => self.condition(more, false, false, group),
            "always" => self.condition(more, true, false, group),
            "never" => self.condition(more, false, false, group),
            member => match member.split_once('.') {
                Some((role, verb)) => self.after_member(role, verb, more, group),
                None => Vec::new(),
            },
        }
    }

    /// The head of a line (contract 27 row b, package S2-CGb3): the keywords the place of the
    /// line takes, in the order of design 6.2, then the roles when the place takes a command
    /// line. The place is the line the caret's line would stand under by its indentation
    /// (`hbs_script.md` 4.2); a place the indentation does not give (a tab, not a multiple
    /// of the unit, two levels deeper than the line above) offers nothing.
    fn line_head(&self, typed: &str, start: usize, before: &str) -> Vec<Candidate> {
        let Some(place) = self.place_of(start, before) else {
            return Vec::new();
        };
        let at = self.typed_range(typed);
        let mut candidates: Vec<Candidate> = KEYWORD_ENTRIES
            .iter()
            .filter(|entry| place.takes(entry.keyword))
            .filter(|entry| entry.keyword.as_str().starts_with(typed))
            .map(|entry| {
                replace(
                    entry.keyword.as_str(),
                    CandidateKind::Keyword,
                    at,
                    Some(entry.help.to_owned()),
                )
            })
            .collect();
        if place.takes_commands() {
            candidates.extend(self.roles(typed, place.group));
        }
        candidates
    }

    /// Where a line whose content starts at `start` and whose text before the caret is
    /// `before` stands: the lines above it that are open at its indentation, the chain of
    /// `hbs_script.md` 4.2. `None` when the indentation gives no place.
    fn place_of(&self, start: usize, before: &str) -> Option<Place<'a>> {
        let indent = before.len() - before.trim_start_matches([' ', '\t']).len();
        let indentation = before.get(..indent)?;
        if indentation.contains('\t') {
            return None;
        }
        let depth = match (indent, self.file.script.indent_unit) {
            (0, _) => 0,
            // No indented line yet: this one would set the unit.
            (_, None) => 1,
            (spaces, Some(unit)) if unit > 0 && spaces % unit == 0 => spaces / unit,
            _ => return None,
        };
        let mut chain: Vec<&'a Node> = Vec::new();
        let mut level: &'a [Node] = &self.file.script.nodes;
        while chain.len() < depth {
            let Some(last) = level.iter().rev().find(|node| node.range.start < start) else {
                break;
            };
            chain.push(last);
            level = &last.children;
        }
        if chain.len() < depth {
            return None;
        }
        let parent = chain.last().copied();
        // `slot` stands as the first line of a step, `then` under an event `expect` of a window
        // without a hold and an end read (ADR 0067, `hbs_script.md` 32.3).
        let first = parent.is_none_or(|parent| {
            parent
                .children
                .iter()
                .all(|child| child.range.start >= start)
        });
        let in_window = chain.len() >= 2
            && matches!(
                chain[chain.len() - 2].kind,
                NodeKind::Within(_) | NodeKind::Slot(_)
            );
        let ordered = in_window
            && parent.is_some_and(|parent| match &parent.kind {
                NodeKind::Expect(judge) if judge.hold.is_none() && judge.at_end.is_none() => {
                    self.reads_an_event(&judge.condition, chain.iter().copied())
                }
                _ => false,
            });
        Some(Place {
            first,
            ordered,
            parent,
            in_step: chain
                .iter()
                .any(|node| matches!(node.kind, NodeKind::Step(_))),
            group: chain
                .iter()
                .find(|node| matches!(node.kind, NodeKind::Group(_)))
                .copied(),
        })
    }

    /// Whether a condition reads an event reading of its role's type (the role a `uses` line or
    /// a role parameter of the enclosing group of `chain` names).
    fn reads_an_event<'n>(
        &self,
        condition: &hbs_script::Condition,
        mut chain: impl Iterator<Item = &'n Node>,
    ) -> bool {
        let hbs_script::Operand::Reading { role, reading, .. } = &condition.left else {
            return false;
        };
        let group = chain.find(|node| matches!(node.kind, NodeKind::Group(_)));
        self.role_type(role.value.as_str(), group)
            .and_then(|kind| kind.reading(&reading.value))
            .is_some_and(|declared| declared.class == ReadingClass::Event)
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
            // A session stands where a stream does (contract change P3-C1).
            Member::Stream => kind
                .streams
                .iter()
                .filter(|stream| offered(&stream.group))
                .map(|stream| (&stream.name, stream.help.as_ref()))
                .chain(
                    kind.resources
                        .sessions
                        .iter()
                        .filter(|session| offered(&session.group))
                        .map(|session| (&session.name, session.help.as_ref())),
                )
                .collect(),
        };
        let mut candidates: Vec<_> = listed
            .into_iter()
            .filter(|(name, _)| name.as_str().starts_with(typed))
            .map(|(name, help)| replace(name.as_str(), CandidateKind::Member, at, help.cloned()))
            .collect();
        if matches!(member, Member::Verb) {
            let mut labels = Vec::new();
            for entry in &self.input.registry.vendors().actions {
                if entry.device_type != kind.id {
                    continue;
                }
                let label = format!("{}.{}", entry.vendor.as_str(), entry.action.as_str());
                if label.starts_with(typed)
                    && !labels.contains(&label)
                    && crate::descriptor::providers(
                        self.input.registry.vendors(),
                        &kind.id,
                        &entry.vendor,
                        &entry.action,
                    )
                    .is_ok()
                {
                    candidates.push(replace(&label, CandidateKind::Member, at, None));
                    labels.push(label);
                }
            }
        }
        candidates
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
        if let Some((vendor, action)) = verb.split_once('.') {
            let Some((vendor, action)) = Name::new(vendor).zip(Name::new(action)) else {
                return Vec::new();
            };
            return match crate::descriptor::providers(
                self.input.registry.vendors(),
                &kind.id,
                &vendor,
                &action,
            ) {
                Ok(providers) => providers
                    .first()
                    .map_or_else(Vec::new, |entry| self.arguments(&entry.params, more)),
                Err(_) => Vec::new(),
            };
        }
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
    /// source (the levels only when `levels_only`), the reading's arguments, or a value of the
    /// read field after its test word. Where `calls`, a `call` source too: the code commands of
    /// one output, the call's arguments, a value of its output after the test word.
    fn condition(
        &self,
        words: &[&str],
        levels_only: bool,
        calls: bool,
        group: Option<&Node>,
    ) -> Vec<Candidate> {
        let Some((source, after)) = words.split_first() else {
            return Vec::new();
        };
        if *source == "call" {
            return match after {
                [typed] if calls => self.commands(typed, true),
                [name, rest @ ..] if calls => self.call_source(name, rest),
                _ => Vec::new(),
            };
        }
        let Some((role, reading)) = source.split_once('.') else {
            return match after {
                [] => self.roles(source, group),
                _ => Vec::new(),
            };
        };
        // A handle read (contract change P3-C1): after `h.` the state and the session's fields.
        if let Some((_, session)) = self.session_of_handle(role) {
            return match after {
                [] if !reading.contains('.') => self.handle_fields(session, reading),
                _ => Vec::new(),
            };
        }
        if after.is_empty() {
            if reading.contains('.') {
                return Vec::new();
            }
            return self.members(role, reading, Member::Reading { levels_only }, group);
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
            let units = match value_type {
                ValueType::Quantity(dimension) => self.input.registry.units_of(dimension),
                // A quantity of any dimension (`quantity`, package CALC-G): every unit fits.
                ValueType::AnyQuantity => self.input.registry.units().units().iter().collect(),
                _ => return Vec::new(),
            };
            let unit_typed = typed.get(number_end..).unwrap_or("");
            let at = self.typed_range(unit_typed);
            return units
                .into_iter()
                .filter(|unit| unit.symbol.starts_with(unit_typed))
                .map(|unit| replace(&unit.symbol, CandidateKind::Unit, at, None))
                .collect();
        }
        let at = self.typed_range(typed);
        if *value_type == ValueType::Unit {
            // A unit argument (`calc.capture_number unit=`, package CALC-G): the table's units.
            return self
                .input
                .registry
                .units()
                .units()
                .iter()
                .filter(|unit| unit.symbol.starts_with(typed))
                .map(|unit| replace(&unit.symbol, CandidateKind::Unit, at, None))
                .collect();
        }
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
        // A `secret` argument takes a secret reference (ADR 0062); the names of the store are not
        // this crate's (P3-C4), so only the root is offered.
        if *value_type == ValueType::Secret {
            let root = format!("${}.", hbs_script::session::SECRET);
            if root.starts_with(typed) {
                candidates.push(replace(&root, CandidateKind::Reference, at, None));
            }
            return candidates;
        }
        if typed.starts_with('$') {
            if let Some(dut) = self.input.dut {
                for (path, value) in dut.profile.values() {
                    let label = format!("$dut.{path}");
                    if label.starts_with(typed) && dut_fits(&value, value_type) {
                        candidates.push(replace(&label, CandidateKind::DutValue, at, None));
                    }
                }
            }
            for (name, of_type) in self.names() {
                let label = format!("${}", name.as_str());
                if label.starts_with(typed) && place_fits(&of_type, value_type) {
                    candidates.push(replace(&label, CandidateKind::Reference, at, None));
                }
            }
        }
        candidates
    }

    /// The handles of sessions the lines above the caret's line start and do not stop, in line
    /// order (contract change P3-C1): what `update` names.
    fn held_sessions(&self, typed: &str) -> Vec<Candidate> {
        let at = self.typed_range(typed);
        self.session_handles()
            .into_iter()
            .filter(|(handle, _)| handle.as_str().starts_with(typed))
            .map(|(handle, _)| replace(handle.as_str(), CandidateKind::Role, at, None))
            .collect()
    }

    /// The session the handle `handle` holds, by the lines above the caret's line.
    fn session_of_handle(&self, handle: &str) -> Option<(Name, &'a Session)> {
        self.session_handles()
            .into_iter()
            .rev()
            .find(|(name, _)| name.as_str() == handle)
    }

    /// The session handles above the caret's line: each `start ROLE.SESSION … as H` of a session
    /// of the role's type, without the ones a later `stop H` above the line let go.
    fn session_handles(&self) -> Vec<(Name, &'a Session)> {
        fn every<'n>(nodes: &'n [Node], into: &mut Vec<&'n Node>) {
            for node in nodes {
                into.push(node);
                every(&node.children, into);
            }
        }
        let mut lines = Vec::new();
        every(&self.file.script.nodes, &mut lines);
        let offset = self.input.offset;
        let parents =
            |node: &Node| parents_of(&self.file.script.nodes, node.line).unwrap_or_default();
        let mut held: Vec<(Name, &'a Session)> = Vec::new();
        for node in lines.into_iter().filter(|node| node.range.end < offset) {
            match &node.kind {
                NodeKind::Start(start) => {
                    let group = parents(node)
                        .into_iter()
                        .find(|parent| matches!(parent.kind, NodeKind::Group(_)));
                    let session = self
                        .role_type(start.role.value.as_str(), group)
                        .and_then(|kind| kind.session(&start.member.value));
                    if let Some(session) = session {
                        held.push((start.handle.value.clone(), session));
                    }
                }
                NodeKind::Stop(handle) => held.retain(|(name, _)| *name != handle.value),
                _ => {}
            }
        }
        held
    }

    /// After `h.` of a session's handle: `state` and the session's fields.
    fn handle_fields(&self, session: &Session, typed: &str) -> Vec<Candidate> {
        let at = self.typed_range(typed);
        std::iter::once(hbs_catalog::session::STATE)
            .chain(session.fields.iter().map(|field| field.field.name.as_str()))
            .filter(|label| label.starts_with(typed))
            .map(|label| replace(label, CandidateKind::Member, at, None))
            .collect()
    }

    /// The `$name`s the caret's line can read, each with its value type, in the order of the
    /// lines that declare them (contract 27 row b, package S2-CGb3; the scope rule of section
    /// 4.10 item 15): in a group its value parameters (their types from `group_command`), its
    /// loop variables around the line and the `let`s above the line in the group; in a test
    /// the `let`s of the file `setup`, then the loop variables around the line and the `let`s
    /// above it in the test; in the file `setup` its `let`s above the line; in the file
    /// `teardown` the `let`s of the file `setup` and its own above the line. A name declared
    /// inside a `repeat` or a `for each` is in scope only inside it. A `let` of a code
    /// command's `call` has its output's type ([`Self::call_type`], package CALC-G). A name
    /// whose type is not known here (a `let` of a group's `call`, an output that follows a
    /// `$dut.` value, a loop over a value that is no literal) is left out: no type fits it
    /// (`ref-type`).
    fn names(&self) -> Vec<(Name, ValueType)> {
        let document = self.file.document;
        let offset = self.input.offset;
        let Some(line) = document
            .lines()
            .iter()
            .find(|line| line.content.start <= offset && offset <= line.content.end)
        else {
            return Vec::new();
        };
        let nodes = &self.file.script.nodes;
        let Some(parents) = parents_of(nodes, line.id) else {
            return Vec::new();
        };
        let Some(top) = parents.first().copied() else {
            return Vec::new();
        };
        let mut scope = Scope {
            line: line.id,
            start: line.content.start,
            parents: &parents,
            group: None,
            names: Vec::new(),
        };
        match &top.kind {
            NodeKind::Group(name) => {
                scope.group = Some(top);
                self.group_params(top, name, &mut scope.names);
                self.walk(&top.children, &mut scope);
            }
            NodeKind::Test(_) | NodeKind::Teardown => {
                self.file_setup(&mut scope);
                self.walk(&top.children, &mut scope);
            }
            NodeKind::Setup => {
                self.walk(&top.children, &mut scope);
            }
            _ => {}
        }
        scope.names
    }

    /// The value parameters of the group `group` with their types, as `group_command` defines
    /// them; none when it refuses the group.
    fn group_params(&self, group: &Node, name: &Spanned<Name>, names: &mut Vec<(Name, ValueType)>) {
        let Some(id) = TypeName::new(name.value.as_str()) else {
            return;
        };
        let Ok(def) = group_command(
            CommandId {
                name: id,
                major: None,
            },
            group,
            self.file.document,
            CommandOrigin::ProjectFile,
            self.input.registry,
        ) else {
            return;
        };
        for param in def.params {
            if !matches!(param.value_type, ValueType::Role(_)) {
                names.push((param.name, param.value_type));
            }
        }
    }

    /// The `let`s of the file `setup`, which every test and the file `teardown` see.
    fn file_setup(&self, scope: &mut Scope<'_, 'a>) {
        for node in &self.file.script.nodes {
            if matches!(node.kind, NodeKind::Setup) {
                self.walk(&node.children, scope);
            }
        }
    }

    /// Adds the names `nodes` declare above the caret's line to `scope`. `true` when the walk
    /// reached the caret's line, so that nothing after it counts.
    fn walk(&self, nodes: &'a [Node], scope: &mut Scope<'_, 'a>) -> bool {
        for node in nodes {
            if node.line == scope.line || node.range.start >= scope.start {
                return true;
            }
            let around = scope.parents.iter().any(|parent| parent.line == node.line);
            match &node.kind {
                NodeKind::Let { name, source } => {
                    if let Some(of_type) = self.let_type(source, scope) {
                        scope.names.push((name.value.clone(), of_type));
                    }
                }
                NodeKind::ForEach { variable, values } => {
                    if around {
                        if let Some(of_type) = self.loop_type(node, values) {
                            scope.names.push((variable.value.clone(), of_type));
                        }
                        return self.walk(&node.children, scope);
                    }
                }
                NodeKind::Repeat(_) => {
                    if around {
                        return self.walk(&node.children, scope);
                    }
                }
                _ => {
                    if self.walk(&node.children, scope) {
                        return true;
                    }
                }
            }
        }
        false
    }

    /// The type of the value a `let` reads: the field of a reading of a role (the field it
    /// names, else the reading's default field, else its one field), or the type of a
    /// `$name` above it. `None` for another source.
    fn let_type(&self, source: &Operand, scope: &Scope<'_, 'a>) -> Option<ValueType> {
        match source {
            Operand::Reading {
                role,
                reading,
                field,
                ..
            } => {
                let kind = self.role_type(role.value.as_str(), scope.group)?;
                let declared = kind.reading(&reading.value)?;
                let found = match field {
                    Some(field) => declared
                        .fields
                        .iter()
                        .find(|candidate| candidate.name == field.value),
                    None => match (&declared.default_field, declared.fields.as_slice()) {
                        (Some(default), _) => declared
                            .fields
                            .iter()
                            .find(|candidate| candidate.name == *default),
                        (None, [single]) => Some(single),
                        _ => None,
                    },
                }?;
                Some(found.value_type.clone())
            }
            Operand::Reference(reference) => match &reference.value {
                Reference::Name { name, field: None } => scope
                    .names
                    .iter()
                    .rev()
                    .find(|(declared, _)| declared == name)
                    .map(|(_, of_type)| of_type.clone()),
                _ => None,
            },
            Operand::Call(call) => self.call_type(call, scope),
            _ => None,
        }
    }

    /// The type of the one output of the code command a `call` names, as the binding gives it
    /// (package CALC-G; `hbs_plan.md`, P2-C): the declared type, or for an output that follows
    /// an argument the dimension of that argument's written quantity, `$name` above the line
    /// or `unit` word. `None` when the line does not say it here (another source, a `$dut.`
    /// value, no such argument), as for any other value the binding alone types.
    fn call_type(&self, call: &Call, scope: &Scope<'_, 'a>) -> Option<ValueType> {
        let command = self.called(call.name.value.as_str())?;
        let (CommandKind::Code { .. }, [output]) = (&command.kind, command.outputs.as_slice())
        else {
            return None;
        };
        let argument = |name: &Name| {
            call.args
                .iter()
                .find(|written| written.name.value == *name)
                .map(|written| &written.value)
        };
        let quantity =
            |of_type: ValueType| matches!(of_type, ValueType::Quantity(_)).then_some(of_type);
        let mut place = output.value_type.clone();
        // A chain of follows is no longer than the declaration's parameters.
        for _ in 0..=command.params.len() {
            place = match place {
                ValueType::Like(name) => {
                    let param = command.params.iter().find(|param| param.name == name)?;
                    match &param.value_type {
                        ValueType::Like(_) => param.value_type.clone(),
                        ValueType::Quantity(_) => return Some(param.value_type.clone()),
                        _ => {
                            let written = argument(&name)?;
                            return match &written.value {
                                ValueExpr::Reference(Reference::Name { name, field: None }) => {
                                    scope
                                        .names
                                        .iter()
                                        .rev()
                                        .find(|(declared, _)| declared == name)
                                        .and_then(|(_, of_type)| quantity(of_type.clone()))
                                }
                                _ => listed(written, self.input.registry.units())
                                    .ok()
                                    .and_then(|(_, of_type)| quantity(of_type)),
                            };
                        }
                    }
                }
                ValueType::LikeUnit(name) => {
                    let ValueExpr::Word(symbol) = &argument(&name)?.value else {
                        return None;
                    };
                    let unit = self.input.registry.units().lookup(symbol.as_str())?;
                    return Some(ValueType::Quantity(unit.dimension.clone()));
                }
                other => return Some(other),
            };
        }
        None
    }

    /// The type of the values of a `for each` line and of its `in` lines, joined as the
    /// binder joins them; `None` when one is no literal or the types do not join.
    fn loop_type(&self, node: &Node, values: &[Spanned<ValueExpr>]) -> Option<ValueType> {
        let units = self.input.registry.units();
        let mut joined: Option<ValueType> = None;
        let more = node.children.iter().filter_map(|child| match &child.kind {
            NodeKind::In(more) => Some(more.as_slice()),
            _ => None,
        });
        for value in values.iter().chain(more.flatten()) {
            let (_, of_type) = listed(value, units).ok()?;
            match &mut joined {
                None => joined = Some(of_type),
                Some(first) => {
                    if !unify(first, &of_type) {
                        return None;
                    }
                }
            }
        }
        joined
    }

    /// The groups a `call` can name: the file's own groups and those of its imports, the
    /// procedures of the profile (`dut.<name>`), the group commands of the registry. The
    /// procedures are those the binding finds (judgment D-22): of each layer's procedure file,
    /// nearest layer first, its own groups and those its imports give, each name once (the
    /// nearer layer's group of a name stands for the farther one's).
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
        if let Some(dut) = self.input.dut {
            let mut procedures: Vec<(String, Option<String>)> = Vec::new();
            for layer in dut.procedures.iter().chain(self.input.layers.run) {
                let Some(file) = self.input.files.get(*layer) else {
                    continue;
                };
                let mut space = vec![file];
                for (_, target) in &file.imports {
                    if let ImportTarget::File(index) = target
                        && let Some(imported) = self.input.files.get(*index)
                    {
                        space.push(imported);
                    }
                }
                let mut found = Vec::new();
                for source in space {
                    own(&source.script.nodes, "dut.", &mut found);
                }
                for label in found {
                    if !procedures.contains(&label) {
                        procedures.push(label);
                    }
                }
            }
            labels.extend(procedures);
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

    /// The code commands of the registry a `call` can name (package CALC-G), each name once in
    /// the registry's order with its help. With `valued` only those a value can be read from:
    /// one output and one command of the name (the binding's rule, `call-output-unavailable`
    /// otherwise).
    fn commands(&self, typed: &str, valued: bool) -> Vec<Candidate> {
        let at = self.typed_range(typed);
        let registry = self.input.registry;
        let mut seen: Vec<&str> = Vec::new();
        let mut candidates = Vec::new();
        for command in registry.commands() {
            let label = command.id.name.as_str();
            if !matches!(command.kind, CommandKind::Code { .. })
                || seen.contains(&label)
                || !label.starts_with(typed)
            {
                continue;
            }
            seen.push(label);
            let one = matches!(
                registry.command(&command.id.name),
                CommandLookup::Found(found) if found.id == command.id
            );
            if valued && !(one && command.outputs.len() == 1) {
                continue;
            }
            candidates.push(replace(
                label,
                CandidateKind::Command,
                at,
                command.help.clone(),
            ));
        }
        candidates
    }

    /// The command of the registry a `call` names (a code command or a pack's group), when one
    /// command has that name.
    fn called(&self, name: &str) -> Option<&'a CommandDef> {
        match self.input.registry.command(&TypeName::new(name)?) {
            CommandLookup::Found(found) => Some(found),
            _ => None,
        }
    }

    /// After `call NAME` and its arguments, `more` the last being typed: the arguments of the
    /// command the registry gives that name (package CALC-G), as a member's.
    fn call_arguments(&self, name: &str, more: &[&str]) -> Vec<Candidate> {
        match self.called(name) {
            Some(command) => self.arguments_of(&command.params, more),
            None => Vec::new(),
        }
    }

    /// After `call NAME` as the source of a condition: its arguments, or after its test word a
    /// value of its one output's type (the dimension an output that follows an argument gets
    /// from that argument's written value).
    fn call_source(&self, name: &str, more: &[&str]) -> Vec<Candidate> {
        let Some(command) = self.called(name) else {
            return Vec::new();
        };
        let Some(test) = more.iter().position(|word| TESTS.contains(word)) else {
            return self.arguments_of(&command.params, more);
        };
        let Some((typed, _)) = more.split_last() else {
            return Vec::new();
        };
        let ([output], true) = (command.outputs.as_slice(), test + 1 < more.len()) else {
            return Vec::new();
        };
        let written = &more[..test];
        match self.followed(&output.value_type, &command.params, written, 0) {
            Some(value_type) => self.values(&value_type, typed),
            None => Vec::new(),
        }
    }

    /// The arguments of a declaration written as `more`, the last being typed, as
    /// [`Self::arguments`]; a value of an argument that follows another (`like:<a>`) takes the
    /// dimension `a`'s written value has, and none when it is not known here.
    fn arguments_of(&self, params: &[Param], more: &[&str]) -> Vec<Candidate> {
        let Some((typed, written)) = more.split_last() else {
            return Vec::new();
        };
        if let Some((name, value)) = typed.split_once('=')
            && let Some(param) = params.iter().find(|param| param.name.as_str() == name)
            && matches!(param.value_type, ValueType::Like(_))
        {
            return match self.followed(&param.value_type, params, written, 0) {
                Some(value_type) => self.values(&value_type, value),
                None => Vec::new(),
            };
        }
        self.arguments(params, more)
    }

    /// The type a place of `value_type` has on a line that writes `written` (`NAME=VALUE`
    /// words): a quantity of the dimension the followed argument's written value has
    /// (`like:<a>`, an output `like = "<a>"`), of the unit the `unit` argument writes (an output
    /// `like_unit`), else `value_type` itself. `None` when the line does not say it (the
    /// argument not written, a value whose dimension is not known before binding). `depth`
    /// bounds a chain of follows by the declaration's parameters.
    fn followed(
        &self,
        value_type: &ValueType,
        params: &[Param],
        written: &[&str],
        depth: usize,
    ) -> Option<ValueType> {
        let argument = |name: &Name| {
            written.iter().find_map(|word| match word.split_once('=') {
                Some((written, value)) if written == name.as_str() => Some(value),
                _ => None,
            })
        };
        match value_type {
            ValueType::Like(name) => {
                let param = params.iter().find(|param| param.name == *name)?;
                match &param.value_type {
                    ValueType::Quantity(_) => Some(param.value_type.clone()),
                    ValueType::Like(_) if depth < params.len() => {
                        self.followed(&param.value_type, params, written, depth + 1)
                    }
                    _ => self.written_type(argument(name)?),
                }
            }
            ValueType::LikeUnit(name) => {
                let unit = self.input.registry.units().lookup(argument(name)?)?;
                Some(ValueType::Quantity(unit.dimension.clone()))
            }
            other => Some(other.clone()),
        }
    }

    /// The type of a written value that is a quantity: a quantity of the table (`12V`), a
    /// `$dut.` value of the profile, a `$name` in scope. `None` for any other.
    fn written_type(&self, value: &str) -> Option<ValueType> {
        if let Some(path) = value.strip_prefix("$dut.") {
            let dut = self.input.dut?;
            return dut
                .profile
                .values()
                .into_iter()
                .find_map(|(found, value)| match value {
                    DutValue::Quantity(quantity) if found == path => {
                        Some(ValueType::Quantity(quantity.unit.dimension.clone()))
                    }
                    _ => None,
                });
        }
        if let Some(name) = value.strip_prefix('$') {
            return self
                .names()
                .into_iter()
                .rev()
                .find(|(found, _)| found.as_str() == name)
                .map(|(_, of_type)| of_type)
                .filter(|of_type| matches!(of_type, ValueType::Quantity(_)));
        }
        let quantity = Quantity::parse(value, self.input.registry.units()).ok()?;
        Some(ValueType::Quantity(quantity.unit.dimension))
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

/// The place of a line head: the line it stands under (`None`: the file), whether a `step`
/// holds it, and the group that holds it.
struct Place<'n> {
    /// No line of the parent stands before the caret's line.
    first: bool,
    /// The parent is an event `expect` of a window without a hold and an end read: an
    /// ordered expectation's `then` line may stand here (ADR 0067).
    ordered: bool,
    parent: Option<&'n Node>,
    in_step: bool,
    group: Option<&'n Node>,
}

/// The item lines that are keywords (`hbs_script.md` 19.1), without `always` and `never`,
/// which need a window (19.3). The person lines `ask` and `operator` are items: a window does
/// not take them (19.3: `ask-in-window`, `operator-in-window`), and a window takes no item.
const ITEMS: [Keyword; 13] = [
    Keyword::Call,
    Keyword::Start,
    Keyword::Update,
    Keyword::Within,
    Keyword::Wait,
    Keyword::Expect,
    Keyword::Let,
    Keyword::Stop,
    Keyword::Attach,
    Keyword::Repeat,
    Keyword::For,
    Keyword::Ask,
    Keyword::Operator,
];

/// The header lines of a test (`hbs_script.md` 19.1).
const HEADERS: [Keyword; 7] = [
    Keyword::About,
    Keyword::Id,
    Keyword::Tags,
    Keyword::Duts,
    Keyword::Needs,
    Keyword::On,
    Keyword::Watch,
];

/// The lines of the file's depth (`hbs_script.md` 19.1).
const FILE_LINES: [Keyword; 7] = [
    Keyword::Hbt,
    Keyword::Uses,
    Keyword::Import,
    Keyword::Setup,
    Keyword::Teardown,
    Keyword::Group,
    Keyword::Test,
];

impl Place<'_> {
    /// Whether a line of `keyword` can stand here: the parent takes it (`hbs_script.md` 19.1)
    /// and the place alone does not refuse it (19.3: `always` and `never` outside a window,
    /// `step` inside a `step`).
    fn takes(&self, keyword: Keyword) -> bool {
        let body = ITEMS.contains(&keyword) || (keyword == Keyword::Step && !self.in_step);
        let Some(parent) = self.parent else {
            return FILE_LINES.contains(&keyword);
        };
        match &parent.kind {
            NodeKind::Group(_) => matches!(keyword, Keyword::About | Keyword::Param) || body,
            NodeKind::Param(_) => keyword == Keyword::About,
            NodeKind::Test(_) => {
                HEADERS.contains(&keyword)
                    || matches!(keyword, Keyword::Setup | Keyword::Teardown)
                    || body
            }
            NodeKind::Step(_) => body || (keyword == Keyword::Slot && self.first),
            NodeKind::Repeat(_) => body,
            NodeKind::ForEach { .. } => keyword == Keyword::In || body,
            NodeKind::Setup | NodeKind::Teardown => {
                ITEMS.contains(&keyword) && !matches!(keyword, Keyword::Repeat | Keyword::For)
            }
            NodeKind::Action(_) | NodeKind::Call(_) | NodeKind::Start(_) | NodeKind::Update(_) => {
                keyword == Keyword::Within
            }
            NodeKind::Within(_) | NodeKind::Slot(_) => matches!(
                keyword,
                Keyword::Expect | Keyword::Always | Keyword::Never | Keyword::Let
            ),
            NodeKind::Expect(_) => keyword == Keyword::Then && self.ordered,
            _ => false,
        }
    }

    /// Whether a command line (`ROLE.VERB`) can stand here: the parent takes item lines
    /// (`hbs_script.md` 19.1).
    fn takes_commands(&self) -> bool {
        self.parent.is_some_and(|parent| {
            matches!(
                parent.kind,
                NodeKind::Group(_)
                    | NodeKind::Test(_)
                    | NodeKind::Step(_)
                    | NodeKind::Repeat(_)
                    | NodeKind::ForEach { .. }
                    | NodeKind::Setup
                    | NodeKind::Teardown
            )
        })
    }
}

/// The names a `$name` of one line can read, gathered from the lines above it.
struct Scope<'p, 'n> {
    /// The caret's line, and the start of its content.
    line: LineId,
    start: usize,
    /// The lines around the caret's line, outermost first.
    parents: &'p [&'n Node],
    /// The group the line is in.
    group: Option<&'n Node>,
    names: Vec<(Name, ValueType)>,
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

/// Whether a value of type `of_type` fits a place of type `value_type`: the binding's rule
/// (`value::fits`), and any quantity at a place of any dimension (`quantity`, package CALC-G).
fn place_fits(of_type: &ValueType, value_type: &ValueType) -> bool {
    match value_type {
        ValueType::AnyQuantity => matches!(of_type, ValueType::Quantity(_)),
        _ => fits(of_type, value_type),
    }
}

/// Whether a value of the profile fits a place of type `value_type`.
fn dut_fits(value: &DutValue, value_type: &ValueType) -> bool {
    match (value, value_type) {
        (DutValue::Quantity(quantity), ValueType::Quantity(dimension)) => {
            quantity.unit.dimension == *dimension
        }
        (DutValue::Quantity(_), ValueType::AnyQuantity) => true,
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
