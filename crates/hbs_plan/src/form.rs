//! The form value of one command line (contract 25 widening, description document 18.3): what
//! the argument form of an action, a `call` or a `start` line shows, made from the declaration
//! the registry holds and narrowed by the DUT profile's limits with the rule of the static limit
//! check (S3-C plan T-7). The view shows it as it is and holds no limit itself.
//!
//! Package FX-AUTH adds the form of a keyword line (`keyword`, 18.3.1): the values a `within`,
//! `wait`, `expect`, `repeat`, `test` line and the like write, as fields of the same form.
//! Package FX-ASK2 adds the text of the person lines `ask` and `operator`.

mod keyword;

use hbs_bench::{BoundSource, EffectiveLimit, LimitLookup};
use hbs_catalog::{CommandId, CommandOrigin, DeviceType, Param, TypeLookup, group_command};
use hbs_schema::{Name, Spanned, TypeId, TypeName, Unit, Value, ValueType};
use hbs_script::{Call, Node, NodeKind, Operand};
use hbs_text::LineId;

use crate::action::written_arguments;
use crate::bind::{Binder, Ctx, Roles};
use crate::input::{PlanInput, ProcedureLayers};
use crate::node::CallOrigin;

/// What [`form`] answers for one line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FormAnswer {
    /// The line is no action, `call` or `start` line (another line, a blank line, a comment):
    /// it has no form.
    NotACommand,
    /// A command line whose command the registry does not resolve (an unknown type, role, verb
    /// or group, or an undeclared/conflicting vendor action): its argument tokens as written, in line
    /// order, as text. No type, unit, range or field is made (description document 18.3, rule
    /// 2).
    Unresolved {
        line: LineId,
        arguments: Vec<WrittenArgument>,
    },
    /// A command line whose declaration the registry holds.
    Resolved(Form),
}

/// The form of a resolved command line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Form {
    pub line: LineId,
    pub command: FormCommand,
    /// Whether the registry declares the command a vendor action (TYP-11, `벤더 고유`).
    pub vendor_specific: bool,
    /// Every compatible provider (pack, driver); empty for ordinary commands.
    pub vendor_sources: Vec<(TypeName, TypeName)>,
    /// One per declared parameter, in declared order.
    pub fields: Vec<FormField>,
    /// The written arguments that fill no field, in line order: a name the declaration does
    /// not know, a second argument of one name, a value without a name where no parameter is
    /// the primary one. Kept as written, never dropped.
    pub extra: Vec<WrittenArgument>,
}

/// What a resolved line calls.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FormCommand {
    /// `ROLE.VERB` or `ROLE.VENDOR.VERB`: the role, the type it is bound to, the verb, and the
    /// vendor name as the line writes it.
    Action {
        role: Name,
        type_id: TypeId,
        verb: Name,
        vendor: Option<Name>,
    },
    /// `call NAME`: the group or code command and where its definition is. A `let` whose value
    /// is a `call`'s output is that call's line (package CALC-G).
    Call { name: TypeName, origin: CallOrigin },
    /// `start ROLE.STREAM`.
    Start {
        role: Name,
        type_id: TypeId,
        stream: Name,
    },
    /// A keyword line whose written values the form edits (package FX-AUTH, FR-UXA-54;
    /// 18.3.1): `within`, `wait` (also `wait until`), `expect`, `always`, `never`, `watch`,
    /// `repeat`, `test`, `step`. No declaration: the fields are the grammar's. A duration
    /// field is the engine's (`Quantity(Duration)`, whole nanoseconds and not below zero, as
    /// the planner reads it); the field of `test` and `step` is the title written to the end of
    /// the line, not a value token. Package FX-ASK2 adds `ask` and `operator`: one text field
    /// (`question`, `instruction`), the line's value token as written.
    Keyword { keyword: hbs_script::Keyword },
}

/// One field of a form: one declared parameter.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FormField {
    pub name: Name,
    /// The declared type. The words of an enumeration are those of `ValueType::Enum`; the
    /// type of a role parameter of a group is `ValueType::Role`.
    pub value_type: ValueType,
    /// The units of the registry's table of the type's dimension, in table order
    /// (`Registry::units_of`). Empty for a type that is no quantity.
    pub units: Vec<Unit>,
    pub required: bool,
    /// Whether a value without a name is this parameter.
    pub primary: bool,
    /// The type's declared default (`hbs_plan.md` 3.4): what the plan sends when the line
    /// does not write the argument, with a source other than a written value.
    pub default: Option<Value>,
    /// The declared range of the parameter, both ends inside (a type's `range`, a group's
    /// `param … in low .. high`).
    pub range: Option<(Value, Value)>,
    /// The DUT profile's limit the parameter is bound to. `None`: the parameter declares no
    /// limit.
    pub limit: Option<FieldLimit>,
    /// The argument the line writes for it, or `None`: the line does not write it (`설정 안 함`).
    pub written: Option<WrittenArgument>,
}

/// The limit a field is bound to, by the rule of the static limit check (4.3, 4.13).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FieldLimit {
    /// The binding, as the effective limit with the source of each bound. Without a rating it
    /// is the binding's (`max_from` and `min_from` are `Limit`); a rating, where one enters,
    /// goes through `hbs_bench::intersect` (18.3, rule 4). Boxed: the effective limit is some
    /// hundred bytes and the other variants a name.
    Bound(Box<EffectiveLimit>),
    /// The role has no binding of the limit kind (`limit-unbound`).
    Unbound { kind: Name },
    /// The binding has no profile to look in (a binding without a profile, OD-70 (a)).
    NoProfile { kind: Name },
    /// The line is in a group and its role is a role parameter: the role is the caller's, so
    /// the limit is bound at each `call` line (4.10 item 2), not here.
    AtCall { kind: Name },
}

/// One argument of a line as written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WrittenArgument {
    /// The name token, or `None` for the value without a name.
    pub name: Option<Spanned<Name>>,
    /// The value token: its range in the document and its text as written.
    pub value: Spanned<String>,
}

/// Why [`form`] gives no answer. Like the other error enums of this crate it has no `Display`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FormError {
    /// `file` is not an index of the input's files.
    FileUnknown { file: usize },
    /// The line is no line of that file's document snapshot (an id of another snapshot, I3).
    LineUnknown { line: LineId },
    /// An argument token's range is not in the given document snapshot.
    SourceMismatch { line: LineId },
}

/// The form of line `line` of file `file` of `input`, as the binding resolves that line in
/// that file (description document 18.3), with the procedure files of the farther layers of
/// the input's profiles (`layers`, judgment D-22; package FX-GEN-W2): a `call dut.<name>` whose
/// group a farther layer gives resolves as the plan resolves it.
///
/// Written values remain text, including values the static checker refuses.
pub fn form(
    input: &PlanInput<'_>,
    layers: ProcedureLayers<'_>,
    file: usize,
    line: LineId,
) -> Result<FormAnswer, FormError> {
    let source = input
        .files
        .get(file)
        .ok_or(FormError::FileUnknown { file })?;
    if !source.document.lines().iter().any(|found| found.id == line) {
        return Err(FormError::LineUnknown { line });
    }
    let Some((node, group)) = locate(&source.script.nodes, line, None) else {
        return Ok(FormAnswer::NotACommand);
    };
    let map: Vec<u32> = (0..input.files.len())
        .map(u32::try_from)
        .collect::<Result<_, _>>()
        .map_err(|_| FormError::FileUnknown { file })?;
    let mut binder = Binder::with_layers(input, layers, &map, 0);
    binder.role_file = file;
    binder.bind_roles();
    let (primary, args) = match &node.kind {
        NodeKind::Action(action) => (&action.primary, &action.args),
        NodeKind::Start(start) => (&start.primary, &start.args),
        _ => match called(node) {
            Some(call) => (&call.primary, &call.args),
            None => return keyword::keyword_form(input, &binder, file, node, group),
        },
    };
    let mut arguments = Vec::new();
    for (name, value) in primary.iter().map(|value| (None, value)).chain(
        written_arguments(args, node)
            .into_iter()
            .map(|arg| (Some(arg.name.clone()), &arg.value)),
    ) {
        let text = source
            .document
            .text(value.range)
            .ok_or(FormError::SourceMismatch { line })?;
        arguments.push(WrittenArgument {
            name,
            value: Spanned {
                value: text.to_owned(),
                range: value.range,
            },
        });
    }
    let Some((command, params)) = declaration(input, &mut binder, file, node, group) else {
        return Ok(FormAnswer::Unresolved { line, arguments });
    };
    let role = match &command {
        FormCommand::Action { role, .. } | FormCommand::Start { role, .. } => Some(role),
        FormCommand::Call { .. } | FormCommand::Keyword { .. } => None,
    };
    let mut fields: Vec<_> = params
        .iter()
        .map(|param| FormField {
            name: param.name.clone(),
            value_type: param.value_type.clone(),
            units: match &param.value_type {
                ValueType::Quantity(dimension) => input
                    .registry
                    .units_of(dimension)
                    .into_iter()
                    .cloned()
                    .collect(),
                _ => Vec::new(),
            },
            required: param.required,
            primary: param.primary,
            default: param.default.clone(),
            range: param.range.clone(),
            limit: param
                .limit
                .as_ref()
                .map(|kind| limit(input, role, group.is_some(), kind)),
            written: None,
        })
        .collect();
    let mut extra = Vec::new();
    for argument in arguments {
        let field = fields.iter_mut().find(|field| match &argument.name {
            Some(name) => name.value == field.name,
            None => field.primary,
        });
        match field {
            Some(field) if field.written.is_none() => field.written = Some(argument),
            _ => extra.push(argument),
        }
    }
    let vendor_sources = match &command {
        FormCommand::Action {
            type_id,
            vendor: Some(vendor),
            verb,
            ..
        } => input
            .registry
            .vendors()
            .actions
            .iter()
            .filter(|entry| {
                entry.device_type == *type_id && entry.vendor == *vendor && entry.action == *verb
            })
            .map(|entry| (entry.pack.clone(), entry.driver.clone()))
            .collect(),
        _ => Vec::new(),
    };
    Ok(FormAnswer::Resolved(Form {
        line,
        command,
        vendor_specific: !vendor_sources.is_empty(),
        vendor_sources,
        fields,
        extra,
    }))
}

fn locate<'a>(
    nodes: &'a [Node],
    line: LineId,
    group: Option<&'a Node>,
) -> Option<(&'a Node, Option<&'a Node>)> {
    for node in nodes {
        if node.line == line {
            return Some((node, group));
        }
        let inside = if matches!(node.kind, NodeKind::Group(_)) {
            Some(node)
        } else {
            group
        };
        if let Some(found) = locate(&node.children, line, inside) {
            return Some(found);
        }
    }
    None
}

fn declaration<'a>(
    input: &PlanInput<'a>,
    binder: &mut Binder<'a>,
    file: usize,
    node: &'a Node,
    group: Option<&Node>,
) -> Option<(FormCommand, Vec<Param>)> {
    match &node.kind {
        NodeKind::Action(action) => {
            let kind = role_type(input, binder, file, &action.role.value, group)?;
            if let Some(vendor) = &action.vendor {
                let providers = crate::descriptor::providers(
                    input.registry.vendors(),
                    &kind.id,
                    &vendor.value,
                    &action.verb.value,
                )
                .ok()?;
                return Some((
                    FormCommand::Action {
                        role: action.role.value.clone(),
                        type_id: kind.id.clone(),
                        verb: action.verb.value.clone(),
                        vendor: Some(vendor.value.clone()),
                    },
                    providers.first()?.params.clone(),
                ));
            }
            let verb = kind.verb(&action.verb.value)?;
            Some((
                FormCommand::Action {
                    role: action.role.value.clone(),
                    type_id: kind.id.clone(),
                    verb: verb.name.clone(),
                    vendor: None,
                },
                verb.params.clone(),
            ))
        }
        NodeKind::Start(start) => {
            let kind = role_type(input, binder, file, &start.role.value, group)?;
            let stream = kind.stream(&start.member.value)?;
            Some((
                FormCommand::Start {
                    role: start.role.value.clone(),
                    type_id: kind.id.clone(),
                    stream: stream.name.clone(),
                },
                stream.params.clone(),
            ))
        }
        _ => {
            let call = called(node)?;
            let ctx = Ctx {
                file,
                path: Vec::new(),
                roles: Roles::File,
                check: Vec::new(),
                in_step: false,
                watched: false,
                in_slot: false,
                loops: 0,
                calls: Vec::new(),
                floor: 0,
                frame: 0,
                counter: 0,
                at: None,
                duts: None,
            };
            let (origin, definition) = binder.form_definition(&ctx, call)?;
            Some((
                FormCommand::Call {
                    name: call.name.value.clone(),
                    origin,
                },
                definition.params,
            ))
        }
    }
}

/// The call a line makes as its command: a `call` line, and a `let` whose value is a `call`'s
/// output (`let dv = call calc.abs_diff a=$v b=11900mV`; package CALC-G, `hbs_plan.md` 18.3
/// rule 1). The call's arguments are the line's, so its form is the call's. A condition whose
/// source is a `call` keeps its keyword form (18.3.1).
fn called(node: &Node) -> Option<&Call> {
    match &node.kind {
        NodeKind::Call(call)
        | NodeKind::Let {
            source: Operand::Call(call),
            ..
        } => Some(call),
        _ => None,
    }
}

fn role_type<'a>(
    input: &PlanInput<'a>,
    binder: &Binder<'a>,
    file: usize,
    role: &Name,
    group: Option<&Node>,
) -> Option<&'a DeviceType> {
    let Some(group) = group else {
        return binder.roles.iter().find(|slot| slot.name == role)?.bound;
    };
    let NodeKind::Group(name) = &group.kind else {
        return None;
    };
    let def = group_command(
        CommandId {
            name: TypeName::new(name.value.as_str())?,
            major: None,
        },
        group,
        input.files.get(file)?.document,
        CommandOrigin::ProjectFile,
        input.registry,
    )
    .ok()?;
    let param = def.params.iter().find(|param| param.name == *role)?;
    let ValueType::Role(type_name) = &param.value_type else {
        return None;
    };
    match input.registry.lookup(type_name) {
        TypeLookup::Found(kind) => Some(kind),
        _ => None,
    }
}

fn limit(input: &PlanInput<'_>, role: Option<&Name>, at_call: bool, kind: &Name) -> FieldLimit {
    if at_call {
        return FieldLimit::AtCall { kind: kind.clone() };
    }
    let Some(dut) = input.dut else {
        return FieldLimit::NoProfile { kind: kind.clone() };
    };
    let Some(role) = role else {
        return FieldLimit::Unbound { kind: kind.clone() };
    };
    match dut.profile.limit(role, kind) {
        LimitLookup::Bound(bound) => FieldLimit::Bound(Box::new(EffectiveLimit {
            kind: bound.kind,
            min_from: bound.min.as_ref().map(|_| BoundSource::Limit),
            min: bound.min,
            max: bound.max,
            max_from: BoundSource::Limit,
            origin: bound.origin,
            min_origin: bound.min_origin,
            rating_min: None,
        })),
        LimitLookup::Unbound | LimitLookup::NoSuchRole => {
            FieldLimit::Unbound { kind: kind.clone() }
        }
    }
}
