//! Hand-made fixtures of contract 14 (plan C-2): values built by hand, behind the feature
//! `fixtures`. No product path calls them.
//!
//! Every helper here is infallible for its caller: a helper that is given something it cannot
//! build stops with a `panic!` that names the helper and the piece that is wrong, because a
//! broken fixture is a broken test set-up and not a result. No helper reads a number or a
//! quantity from text; values are given as mantissa and scale.

mod tree;

pub use tree::{TreeBuilder, TreeItem};

use crate::{
    Decimal, Digest, Dimension, LimitNote, Name, Quantity, ScopeSeg, StepRef, TypeId, TypeName,
    Unit, UnitTable,
};

/// The decimal `mantissa / 10^scale`: `decimal(25, 2)` is `0.25`, `decimal(120, 1)` is
/// `12.0`.
pub fn decimal(mantissa: i128, scale: u8) -> Decimal {
    match Decimal::from_parts(mantissa, scale) {
        Some(decimal) => decimal,
        None => panic!(
            "hbs_schema::fixtures::decimal: scale {scale} is above Decimal::MAX_SCALE ({})",
            Decimal::MAX_SCALE
        ),
    }
}

/// The unit of the product table with this symbol.
pub fn unit(symbol: &str) -> Unit {
    match UnitTable::product().lookup(symbol) {
        Some(unit) => unit.clone(),
        None => panic!("hbs_schema::fixtures::unit: the product table has no unit `{symbol}`"),
    }
}

/// A voltage in `V`: `volts(12, 0)` is `12 V`.
pub fn volts(mantissa: i128, scale: u8) -> Quantity {
    quantity(mantissa, scale, "V")
}

/// A current in `A`: `amps(25, 2)` is `0.25 A`.
pub fn amps(mantissa: i128, scale: u8) -> Quantity {
    quantity(mantissa, scale, "A")
}

/// A duration in `ms`: `millis(100, 0)` is `100 ms`.
pub fn millis(mantissa: i128, scale: u8) -> Quantity {
    quantity(mantissa, scale, "ms")
}

/// A duration in `s`: `seconds(1, 0)` is `1 s`.
pub fn seconds(mantissa: i128, scale: u8) -> Quantity {
    quantity(mantissa, scale, "s")
}

/// A temperature in `degC`: `celsius(25, 0)` is `25 degC`. The unit is written by hand as
/// the widened product table spells it (`degC`, `Temperature`, factor `1`), because the
/// table returns the stage-1 units until the implementation package S2-N1.
pub fn celsius(mantissa: i128, scale: u8) -> Quantity {
    Quantity {
        value: decimal(mantissa, scale),
        unit: Unit {
            symbol: "degC".to_owned(),
            dimension: Dimension::Temperature,
            factor: decimal(1, 0),
        },
    }
}

fn quantity(mantissa: i128, scale: u8, symbol: &str) -> Quantity {
    Quantity {
        value: decimal(mantissa, scale),
        unit: unit(symbol),
    }
}

/// The name with this text.
pub fn name(text: &str) -> Name {
    match Name::new(text) {
        Some(name) => name,
        None => panic!("hbs_schema::fixtures::name: `{text}` is not a name"),
    }
}

/// The type name with this text: one name, or names joined by single dots (`supply`,
/// `demo.speed`). A pack id and the qualified name of a pack dimension have this shape too.
pub fn type_name(text: &str) -> TypeName {
    match TypeName::new(text) {
        Some(name) => name,
        None => panic!("hbs_schema::fixtures::type_name: `{text}` is not a type name"),
    }
}

/// The type id `<text_name>@<major>`.
pub fn type_id(text_name: &str, major: u32) -> TypeId {
    match TypeName::new(text_name) {
        Some(name) => TypeId { name, major },
        None => panic!("hbs_schema::fixtures::type_id: `{text_name}` is not a type name"),
    }
}

/// A digest that is visibly not one of any bytes: `sha256:` and one hex digit 64 times.
pub fn digest(fill: char) -> Digest {
    let text = format!("sha256:{}", String::from(fill).repeat(64));
    match Digest::new(&text) {
        Some(digest) => digest,
        None => panic!("hbs_schema::fixtures::digest: `{fill}` is not a lowercase hex digit"),
    }
}

/// The step reference of line `line` (1-based) of the file with the digest `input`, inside
/// the scopes of `path`.
pub fn step(input: &Digest, line: u32, path: &[ScopeSeg]) -> StepRef {
    StepRef {
        input: input.clone(),
        line,
        path: path.to_vec(),
    }
}

/// One value against one limit: the limit's name, its kind, the bound, the value and where
/// the value came from.
pub fn limit_note(
    limit: &str,
    limit_kind: &str,
    bound: Quantity,
    got: Quantity,
    from: &str,
) -> LimitNote {
    let Some(limit_kind) = Name::new(limit_kind) else {
        panic!("hbs_schema::fixtures::limit_note: the limit kind `{limit_kind}` is not a name");
    };
    LimitNote {
        limit: limit.to_owned(),
        limit_kind,
        bound,
        got,
        from: from.to_owned(),
    }
}
