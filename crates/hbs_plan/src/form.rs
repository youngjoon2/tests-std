//! The form value of one command line (contract 25 widening, description document 18.3): what
//! the argument form of an action, a `call` or a `start` line shows, made from the declaration
//! the registry holds and narrowed by the DUT profile's limits with the rule of the static limit
//! check (S3-C plan T-7). The view shows it as it is and holds no limit itself.

use hbs_bench::EffectiveLimit;
use hbs_schema::{Name, Spanned, TypeId, TypeName, Unit, Value, ValueType};
use hbs_text::LineId;

use crate::input::PlanInput;
use crate::node::CallOrigin;

/// What [`form`] answers for one line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FormAnswer {
    /// The line is no action, `call` or `start` line (another line, a blank line, a comment):
    /// it has no form.
    NotACommand,
    /// A command line whose command the registry does not resolve (an unknown type, role, verb
    /// or group, and in stage 3 every vendor action): its argument tokens as written, in line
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
    /// Whether the registry declares the command a vendor action (TYP-11, `벤더 고유`). The
    /// source is the declaration of vendor actions of contract 35 (S3-C3a d); S3-N9d fills it.
    /// Before that a vendor action line does not resolve, so no form has it true (18.3, rule
    /// 6).
    pub vendor_specific: bool,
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
    /// `call NAME`: the group and where its definition is.
    Call { name: TypeName, origin: CallOrigin },
    /// `start ROLE.STREAM`.
    Start {
        role: Name,
        type_id: TypeId,
        stream: Name,
    },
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
    /// The body is not in this stage yet: S3-N9p writes it (18.7).
    NotInThisStage,
}

/// The form of line `line` of file `file` of `input`, as the binding resolves that line in
/// that file (description document 18.3).
///
/// Skeleton: every call answers [`FormError::NotInThisStage`] until the implementation package
/// S3-N9p writes the body.
pub fn form(input: &PlanInput<'_>, file: usize, line: LineId) -> Result<FormAnswer, FormError> {
    let _ = (input, file, line);
    Err(FormError::NotInThisStage)
}
