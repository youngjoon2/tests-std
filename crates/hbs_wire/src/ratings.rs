//! The content of the opaque member `ratings` of an endpoint (`hbs_wire.md` 17.3, annex B
//! OD-D-10 (a)): a JSON object whose member `items` holds one element `{kind, min?, max}` per
//! limit kind, `min` and `max` quantities; `{}` is no rating. Bundle A carries the member as
//! received (`RawJson`); the host reads it here and the simulator writes it here.

use hbs_schema::{Decimal, Name, Quantity, Rating, UnitTable};

use crate::common::{RawJson, Received, WireError};
use crate::json::{self, Fields, Kind, Object};

/// The ratings of one `ratings` object, in the order received.
pub(crate) fn from_wire(
    raw: &RawJson,
    units: &UnitTable,
) -> Result<Received<Vec<Rating>>, WireError> {
    let node = json::read(raw.get()).map_err(|error| match error {
        // The opaque member holds one JSON value; not an object is the member's wrong type.
        WireError::NotObject => WireError::WrongType { field: "ratings" },
        other => other,
    })?;
    let mut fields = Fields::root(&node)?;
    let mut ratings: Vec<Rating> = Vec::new();
    if let Some(items) = fields.opt("items") {
        // Like a member marked `?` of a record line: no rating is no `items`, never `[]`.
        if matches!(&items.kind, Kind::Array(elements) if elements.is_empty()) {
            return Err(WireError::WrongType { field: "items" });
        }
        // A kind given twice is found where its second element is read, before the elements
        // after it (`hbs_wire.md` 16 row 47): no later element's fault stands in its place.
        let mut read = |fields: &mut Fields<'_, '_>| {
            let rating = rating(fields, units)?;
            if ratings.iter().any(|known| known.kind == rating.kind) {
                return Err(WireError::DuplicateKey {
                    key: rating.kind.as_str().to_owned(),
                });
            }
            ratings.push(rating);
            Ok(())
        };
        fields.each(items, "items", &mut read)?;
    }
    Ok(Received {
        value: ratings,
        unknown_fields: fields.finish(),
    })
}

fn rating(fields: &mut Fields<'_, '_>, units: &UnitTable) -> Result<Rating, WireError> {
    let kind = fields.parsed("kind", Name::new)?;
    let min = match fields.opt("min") {
        Some(node) => {
            let path = fields.path_of("min");
            Some(fields.open(node, "min", path, |fields| quantity(fields, units))?)
        }
        None => None,
    };
    let max = fields.object("max", |fields| quantity(fields, units))?;
    Ok(Rating { kind, min, max })
}

/// `{value, unit}`: the number in the grammar of [`Decimal::parse`] (a device side,
/// `hbs_wire.md` 4), the symbol one of `units`.
fn quantity(fields: &mut Fields<'_, '_>, units: &UnitTable) -> Result<Quantity, WireError> {
    let value = Decimal::parse(&fields.string("value")?)
        .map_err(|_| WireError::WrongType { field: "value" })?;
    let symbol = fields.string("unit")?;
    let unit = units
        .lookup(&symbol)
        .cloned()
        .ok_or(WireError::WrongType { field: "unit" })?;
    Ok(Quantity { value, unit })
}

/// The `ratings` object of these ratings: `{}` for none.
pub(crate) fn to_wire(ratings: &[Rating]) -> Result<RawJson, WireError> {
    json::unique_keys("ratings", ratings.iter().map(|rating| rating.kind.as_str()))?;
    let text = json::object(|out| {
        if ratings.is_empty() {
            return Ok(());
        }
        out.array("items", |items| {
            ratings.iter().try_for_each(|rating| {
                items.object(|out| {
                    out.string("kind", rating.kind.as_str());
                    if let Some(min) = &rating.min {
                        out.object("min", |out| write_quantity(out, min))?;
                    }
                    out.object("max", |out| write_quantity(out, &rating.max))
                })
            })
        })
    })?;
    Ok(RawJson::new(json::raw_value(text)?))
}

fn write_quantity(out: &mut Object<'_>, quantity: &Quantity) -> Result<(), WireError> {
    out.string("value", &quantity.value.to_string());
    out.string("unit", &quantity.unit.symbol);
    Ok(())
}
