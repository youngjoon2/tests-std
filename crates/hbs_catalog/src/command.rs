//! The one shape of a command definition (design 5, contract 26) and the member commands a
//! type generates.

use hbs_schema::{Diagnostic, EffectClass, Name, Nanos, Origin, TypeId, TypeName, Unit, ValueType};
use hbs_script::{Keyword, Node};
use hbs_text::TextDocument;

use crate::model::{DeviceType, EffectDecl, Param, Reading, ReadingClass, Timing, Verb};
use crate::registry::Registry;

/// How deep group calls may nest: a group that calls a group that calls a group … counts one
/// per call. Deeper is the registry problem `CallTooDeep` and the plan's `expansion-limit`
/// (contract 25 reads this constant, so the bound has one owner).
pub const MAX_CALL_DEPTH: usize = 8;

/// The id of a command: a qualified name and, where the command has one, a major.
///
/// The order is the bytes of the name, then the major (`None` first).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CommandId {
    /// `supply.on`, `acme.adc_read`, `power_up`, `dut.reset`.
    pub name: TypeName,
    /// The major of the type for a member, of the manifest id for a pack group. `None` for a
    /// group of a project command file or a DUT procedure file.
    pub major: Option<u32>,
}

impl CommandId {
    /// `name@major`, or `name` without a major.
    pub fn as_text(&self) -> String {
        match self.major {
            Some(major) => format!("{}@{major}", self.name.as_str()),
            None => self.name.as_str().to_owned(),
        }
    }
}

/// The kind of a command (design 5, contract 39; earlier kinds in `hbs_catalog.md` 23.9).
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CommandKind {
    /// A verb (`reading` false) or a reading (`reading` true) of a type, groups included.
    Member {
        type_id: TypeId,
        member: Name,
        reading: bool,
    },
    /// An enabled pack implements the command. Formal role names and their required
    /// types are ordered independently of the value parameters in the definition.
    Code {
        roles: Vec<(Name, TypeName)>,
        host_only: bool,
    },
    /// A group: lines of the script language with parameters.
    Group,
    /// An engine keyword of the script language (contract 27 row b, `hbs_catalog.md` 25). Its
    /// title and help are the constant table [`crate::KEYWORD_ENTRIES`]; the registry holds
    /// no command of this kind.
    Keyword(Keyword),
}

/// Where a command comes from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CommandOrigin {
    /// Generated from a type.
    Type(TypeId),
    /// A group `[[command]]` of a pack manifest.
    Pack(TypeName),
    /// A group of a project command file (`commands\`).
    ProjectFile,
    /// A group of the DUT profile's procedure file.
    DutProcedure,
}

/// What a command does to the device under test.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Effects {
    /// Declared by the type: one class, or for an effect by safe side the class toward safe
    /// and then the other one, each once.
    Declared(Vec<EffectClass>),
    /// Derived from the lines of a group: the union, in the order the lines first give each
    /// class.
    Derived(Vec<EffectClass>),
    /// A line of the group could not be resolved: its line numbers (1-based), ascending. No
    /// class is guessed and no line is dropped.
    NotDerivable { lines: Vec<u32> },
}

/// A value a command gives.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Output {
    pub name: Name,
    pub value_type: ValueType,
    pub unit: Option<Unit>,
    /// The highest origin of the value. `None`: not provided.
    pub origin: Option<Origin>,
    /// Whether the value is an event or a level. `None`: not provided.
    pub class: Option<ReadingClass>,
}

/// One command definition: the one shape of design 5. Optional metadata the source did not
/// write is `None`, "제공 안 됨"; no text is made from a name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommandDef {
    pub id: CommandId,
    pub kind: CommandKind,
    pub origin: CommandOrigin,
    pub title: Option<String>,
    pub help: Option<String>,
    /// In declared order.
    pub params: Vec<Param>,
    /// The capability groups an endpoint must offer.
    pub needs_groups: Vec<Name>,
    pub timing: Option<Timing>,
    /// The typical latency.
    pub typical: Option<Nanos>,
    /// How often a level is sampled while a window is open.
    pub poll_period: Option<Nanos>,
    pub effects: Effects,
    /// The state pair the command takes or ends a holding of (`hbs_catalog.md` 16.3).
    pub pair: Option<Name>,
    pub outputs: Vec<Output>,
}

/// The answer to a lookup of a command by qualified name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CommandLookup<'a> {
    Found(&'a CommandDef),
    Missing,
    /// Two or more commands have the name: their ids, in id order. Never the first match.
    Ambiguous(Vec<CommandId>),
}

/// Why [`group_command`] gave no definition (`hbs_catalog.md` 23.6).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GroupCommandError {
    /// The node is not a `group` line.
    NotAGroup,
    /// A `param` line of the group has a type word that is no type, or a range or a default
    /// that is no value of its type (a `$dut.…` reference, a unit the registry's table does not
    /// have, a quantity without a unit): the 1-based number of that line in the document and
    /// the finding, whose range is the failing part in the document. The finding is boxed so
    /// that the error stays small (a `Diagnostic` is some hundred bytes).
    Param {
        line: u32,
        diagnostic: Box<Diagnostic>,
    },
    /// A line of the group is not a line of the document given: the node was not parsed from
    /// it. No line number is made up.
    NotInDocument,
}

/// The member commands of a type: one per verb, in `verbs` order, then one per reading, in
/// `readings` order (`hbs_catalog.md` 23.5), then one per session, in `resources.sessions` order
/// (contract change P3-C1: a session is a member `start <role>.` names, of
/// [`CommandKind::Member`] with `reading` false, and the search looks at its name, title and
/// help). Pure and total.
pub fn member_commands(kind: &DeviceType) -> Vec<CommandDef> {
    let verbs = kind.verbs.iter().map(|verb| verb_command(kind, verb));
    let readings = kind
        .readings
        .iter()
        .map(|reading| reading_command(kind, reading));
    let sessions = kind
        .resources
        .sessions
        .iter()
        .map(|session| session_command(kind, session));
    verbs.chain(readings).chain(sessions).collect()
}

fn session_command(kind: &DeviceType, session: &crate::session::Session) -> CommandDef {
    CommandDef {
        id: member_id(kind, &session.name),
        kind: CommandKind::Member {
            type_id: kind.id.clone(),
            member: session.name.clone(),
            reading: false,
        },
        origin: CommandOrigin::Type(kind.id.clone()),
        title: session.title.clone(),
        help: session.help.clone(),
        params: session.params.clone(),
        needs_groups: session.group.iter().cloned().collect(),
        timing: None,
        typical: None,
        poll_period: session.poll_period,
        effects: Effects::Declared(vec![session.effect]),
        pair: None,
        outputs: session
            .fields
            .iter()
            .map(|field| Output {
                name: field.field.name.clone(),
                value_type: field.field.value_type.clone(),
                unit: field.field.unit.clone(),
                origin: Some(field.origin),
                class: Some(ReadingClass::Level),
            })
            .collect(),
    }
}

/// The definition of a group of a project command file or of a DUT procedure file, with the
/// registry as its only context (`hbs_catalog.md` 23.6): the help of its `about` line, a
/// parameter per `param` line, and the effects of its lines. A `call` takes the effects of the
/// registry's command of that name; a group of the same file is not in the registry.
///
/// `document` is the document `group` was parsed from: the line numbers of `NotDerivable` and
/// of [`GroupCommandError::Param`] are its 1-based line numbers.
pub fn group_command(
    id: CommandId,
    group: &Node,
    document: &TextDocument,
    origin: CommandOrigin,
    registry: &Registry,
) -> Result<CommandDef, GroupCommandError> {
    crate::group::group_command(id, group, document, origin, registry)
}

fn verb_command(kind: &DeviceType, verb: &Verb) -> CommandDef {
    let effects = match verb.effect {
        EffectDecl::Always(class) => vec![class],
        EffectDecl::BySafeSide {
            toward_safe,
            otherwise,
        } if toward_safe == otherwise => vec![toward_safe],
        EffectDecl::BySafeSide {
            toward_safe,
            otherwise,
        } => vec![toward_safe, otherwise],
    };
    CommandDef {
        id: member_id(kind, &verb.name),
        kind: CommandKind::Member {
            type_id: kind.id.clone(),
            member: verb.name.clone(),
            reading: false,
        },
        origin: CommandOrigin::Type(kind.id.clone()),
        title: verb.title.clone(),
        help: verb.help.clone(),
        params: verb.params.clone(),
        needs_groups: verb.group.iter().cloned().collect(),
        timing: verb.timing.clone(),
        typical: verb.typical,
        poll_period: None,
        effects: Effects::Declared(effects),
        pair: verb.pair.clone(),
        outputs: verb
            .outputs
            .iter()
            .map(|field| Output {
                name: field.name.clone(),
                value_type: field.value_type.clone(),
                unit: field.unit.clone(),
                origin: None,
                class: None,
            })
            .collect(),
    }
}

fn reading_command(kind: &DeviceType, reading: &Reading) -> CommandDef {
    CommandDef {
        id: member_id(kind, &reading.name),
        kind: CommandKind::Member {
            type_id: kind.id.clone(),
            member: reading.name.clone(),
            reading: true,
        },
        origin: CommandOrigin::Type(kind.id.clone()),
        title: reading.title.clone(),
        help: reading.help.clone(),
        params: reading.params.clone(),
        needs_groups: reading.group.iter().cloned().collect(),
        timing: None,
        typical: None,
        poll_period: reading.poll_period,
        effects: Effects::Declared(vec![EffectClass::Observe]),
        pair: None,
        outputs: reading
            .fields
            .iter()
            .map(|field| Output {
                name: field.name.clone(),
                value_type: field.value_type.clone(),
                unit: field.unit.clone(),
                origin: Some(reading.origin),
                class: Some(reading.class),
            })
            .collect(),
    }
}

/// `<type name>.<member>` with the type's major.
fn member_id(kind: &DeviceType, member: &Name) -> CommandId {
    let text = format!("{}.{}", kind.id.name.as_str(), member.as_str());
    match TypeName::new(&text) {
        Some(name) => CommandId {
            name,
            major: Some(kind.id.major),
        },
        // A type name and an identifier joined by a dot are always a type name (ER-5).
        None => unreachable!("hbs_catalog::member_commands made `{text}`, which is not a name"),
    }
}
