//! Project selected catalog declarations into the link's data-only input.

use hbs_catalog::{DeviceType, Reading};
use hbs_link::{FieldDeclaration, ReadingDeclaration, TypeDeclaration};
use hbs_schema::Name;

pub(crate) fn device(kind: &DeviceType) -> TypeDeclaration {
    TypeDeclaration {
        id: kind.id.clone(),
        per_channel: kind.per_channel,
    }
}

/// What the answer to a call of the reading `member` of `kind` is read against: an aggregate
/// reading's holds the basis its values stand on.
pub(crate) fn called(kind: &DeviceType, member: &Name) -> Option<ReadingDeclaration> {
    Some(ReadingDeclaration {
        aggregate: kind.resources.aggregate(member).is_some(),
        ..reading(kind.reading(member)?)
    })
}

/// The fields and the origin of a reading, as an item of its stream and the conformance run hold
/// them: neither asks for an aggregate's basis.
pub(crate) fn reading(reading: &Reading) -> ReadingDeclaration {
    ReadingDeclaration {
        fields: reading
            .fields
            .iter()
            .map(|field| FieldDeclaration {
                name: field.name.clone(),
                value_type: field.value_type.clone(),
            })
            .collect(),
        origin: reading.origin,
        aggregate: false,
    }
}
