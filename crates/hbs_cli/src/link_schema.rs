//! Project selected catalog declarations into the link's data-only input.

use hbs_catalog::{DeviceType, Reading};
use hbs_link::{FieldDeclaration, ReadingDeclaration, TypeDeclaration};

pub(crate) fn device(kind: &DeviceType) -> TypeDeclaration {
    TypeDeclaration {
        id: kind.id.clone(),
        per_channel: kind.per_channel,
    }
}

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
    }
}
