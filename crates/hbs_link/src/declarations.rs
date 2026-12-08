//! Host-supplied views of declarations. The link never loads or selects a catalog.

use hbs_schema::{Name, Origin, TypeId, ValueType};

/// Exactly what an opened endpoint is compared against; no type-name inference.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TypeDeclaration {
    pub id: TypeId,
    pub per_channel: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FieldDeclaration {
    pub name: Name,
    pub value_type: ValueType,
}

/// Exact fields and the declared provenance ceiling for one reading/stream record.
/// Units are supplied separately as the selected registry's UnitTable.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReadingDeclaration {
    pub fields: Vec<FieldDeclaration>,
    pub origin: Origin,
    /// The type declares the reading an aggregate (ADR 0061): its answer, and no other's, holds
    /// the basis its values stand on.
    pub aggregate: bool,
}

/// The fields of a session a handle read gives, each with its provenance ceiling (ADR 0061).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SessionDeclaration {
    pub fields: Vec<(FieldDeclaration, Origin)>,
}
