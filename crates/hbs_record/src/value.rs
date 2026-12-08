//! The values a record line holds (contract 29c, `hbs_record.md` 4.5).
//!
//! A record is read with the unit table of its own header, never with a live registry (plan
//! section 2 item 18). A quantity whose unit symbol that table does not hold is neither a line
//! error nor a guess: it is kept as the line wrote it, as an [`UnknownUnit`]. Every place of a
//! line that holds a value or a quantity can hold one, so a record stays readable after the
//! pack that declared the unit changed or left (design 7: the result is a projection of the
//! record; quality rules FB-2).
//!
//! A unit value (`as` `unit`, a [`Value::Unit`]) whose symbol that table does not hold is
//! kept the same way, as [`LineValue::UnknownUnitValue`] with the symbol as the line wrote it
//! (S2-C decision 42 item 2).
//!
//! The engine and the host write values they hold as [`LineValue::Known`]; only a reader of
//! the bytes (`hbs_wire`, from S2-N12 on) gives an [`UnknownUnit`] or a
//! [`LineValue::UnknownUnitValue`].

use hbs_schema::{Decimal, LimitNote, Name, Quantity, Value};

use crate::version7::SecretMarker;

/// A quantity whose unit symbol is not in the unit table the record is read with ("이 버전이
/// 모르는 값"): its number and its symbol as the line wrote them.
///
/// This version does not know the unit, so the value has no dimension and no factor: nothing
/// compares it, converts it or judges with it. The number is read like every number of a
/// record line (the standard spelling of [`Decimal`] only), so the line is written back as the
/// same bytes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnknownUnit {
    pub value: Decimal,
    /// The unit symbol as the line wrote it. A read never gives an empty one (an empty `unit`
    /// is no line), so the write refuses one (`Unencodable`): written, it would not be read
    /// back as the same value (`hbs_record.md` 4.5).
    pub symbol: String,
}

/// A value of a record line: an argument, a read value, the value of a verdict or a `let`, a
/// loop variable, a field of a stream item, the value an `incomparable` refusal holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LineValue {
    /// A value this version reads: a quantity in a unit of the record's unit table, a word, or
    /// a value with `as` (`hbs_record.md` 4.5).
    Known(Value),
    /// A quantity whose unit the record's unit table does not hold.
    UnknownUnit(UnknownUnit),
    /// A unit value (`as` `unit`) whose symbol the record's unit table does not hold ("이
    /// 버전이 모르는 값"): the symbol as the line wrote it. This version does not know the
    /// unit, so the value has no dimension and no factor, and nothing compares it or judges
    /// with it. A read never gives an empty symbol (an empty `value` names no unit), so the
    /// write refuses one, and one the table holds (read back, it is that unit): written, either
    /// would not be read back as the same value (`hbs_record.md` 4.5).
    UnknownUnitValue { symbol: String },
    /// A marker in the place of a secret or sensitive value (record version 7, ADR 0062): no
    /// value. Nothing compares it, converts it or shows another value for it.
    Secret(SecretMarker),
}

impl LineValue {
    /// The value, when this version reads it. `None` for a quantity in a unit it does not
    /// know, for a unit value whose unit it does not know and for the marker of a secret: the caller shows the text, it
    /// does not stand in another value.
    pub fn known(&self) -> Option<&Value> {
        match self {
            LineValue::Known(value) => Some(value),
            LineValue::UnknownUnit(_)
            | LineValue::UnknownUnitValue { .. }
            | LineValue::Secret(_) => None,
        }
    }
}

impl From<Value> for LineValue {
    fn from(value: Value) -> LineValue {
        LineValue::Known(value)
    }
}

/// A quantity of a record line: the bound and the value of a limit entry, the value a
/// `negative` refusal holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LineQuantity {
    /// A quantity in a unit of the record's unit table.
    Known(Quantity),
    /// A quantity whose unit the record's unit table does not hold.
    UnknownUnit(UnknownUnit),
}

impl LineQuantity {
    /// The quantity, when this version knows its unit. `None` for a unit it does not know.
    pub fn known(&self) -> Option<&Quantity> {
        match self {
            LineQuantity::Known(quantity) => Some(quantity),
            LineQuantity::UnknownUnit(_) => None,
        }
    }
}

impl From<Quantity> for LineQuantity {
    fn from(quantity: Quantity) -> LineQuantity {
        LineQuantity::Known(quantity)
    }
}

/// A limit entry of a record line (`hbs_record.md` 4.1): the members of
/// [`hbs_schema::LimitNote`], its two quantities as a record line holds them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LineLimitNote {
    /// The name of the limit: the path that set it in the DUT profile (`rail.vbat.max`).
    pub limit: String,
    /// The limit kind the type declares (`voltage`).
    pub limit_kind: Name,
    pub bound: LineQuantity,
    pub got: LineQuantity,
    /// Where the value came from: `arg:<name>` or `role.reading.field`.
    pub from: String,
}

impl From<LimitNote> for LineLimitNote {
    fn from(note: LimitNote) -> LineLimitNote {
        LineLimitNote {
            limit: note.limit,
            limit_kind: note.limit_kind,
            bound: LineQuantity::Known(note.bound),
            got: LineQuantity::Known(note.got),
            from: note.from,
        }
    }
}
