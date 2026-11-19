//! The registry: an immutable set of types with the unit table they were read with.

use hbs_schema::{TypeId, TypeName, UnitTable};

use crate::model::DeviceType;

/// An immutable set of types and the unit table. At most one type per [`TypeId`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Registry {
    /// In the order given to [`Registry::new`].
    types: Vec<DeviceType>,
    units: UnitTable,
}

/// Why a set of types is not a registry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RegistryError {
    /// Two types have this id. They are refused, not merged.
    DuplicateType(TypeId),
    /// Stage stub: the body is not written in this stage.
    NotInThisStage,
}

/// The answer to a lookup by bare type name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TypeLookup<'a> {
    /// Exactly one type has the name.
    Found(&'a DeviceType),
    /// No type has the name.
    Missing,
    /// Two or more majors have the name: their ids, majors ascending. Never the first match.
    Ambiguous(Vec<TypeId>),
}

impl Registry {
    /// A registry of these types, in this order, with this unit table. Two types with one id
    /// are `Err(RegistryError::DuplicateType(id))`.
    pub fn new(_types: Vec<DeviceType>, _units: UnitTable) -> Result<Registry, RegistryError> {
        Err(RegistryError::NotInThisStage)
    }

    /// The registry of these parts as they are, for the hand-made registries of the
    /// fixtures, which exist before [`Registry::new`] has a body. Every fixture registry is
    /// one that `new` accepts.
    #[cfg(feature = "fixtures")]
    pub(crate) fn assemble(types: Vec<DeviceType>, units: UnitTable) -> Registry {
        Registry { types, units }
    }

    /// The types, in the order given to [`Registry::new`].
    pub fn types(&self) -> &[DeviceType] {
        &self.types
    }

    /// The unit table the types were read with.
    pub fn units(&self) -> &UnitTable {
        &self.units
    }

    /// The type with this bare name: `Found` when exactly one major has it, `Missing` when
    /// none has, `Ambiguous` with every such id when two or more have.
    pub fn lookup(&self, name: &TypeName) -> TypeLookup<'_> {
        let mut found = self.types.iter().filter(|kind| kind.id.name == *name);
        let Some(first) = found.next() else {
            return TypeLookup::Missing;
        };
        let rest: Vec<&DeviceType> = found.collect();
        if rest.is_empty() {
            return TypeLookup::Found(first);
        }
        let mut ids: Vec<TypeId> = std::iter::once(first)
            .chain(rest)
            .map(|kind| kind.id.clone())
            .collect();
        ids.sort();
        TypeLookup::Ambiguous(ids)
    }
}
