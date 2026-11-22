//! Contract 35: selected packs' vendor extensions. A vendor extension never changes the
//! base type and never acquires a twin by name. S3-N9r fills admission to this index.

use crate::{Param, Registry};
use hbs_schema::{Name, TypeId, TypeName};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VendorDeclaration {
    pub pack: TypeName,
    pub driver: TypeName,
    pub device_type: TypeId,
    pub vendor: Name,
    pub action: Name,
    pub params: Vec<Param>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VendorSet {
    /// Sorted by type, vendor, action, pack and driver. Conflicts have no winning entry.
    pub actions: Vec<VendorDeclaration>,
    pub conflicts: Vec<VendorConflict>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VendorConflict {
    pub device_type: TypeId,
    pub vendor: Name,
    pub action: Name,
    pub packs: Vec<TypeName>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum VendorError {
    NotInThisStage,
    UndeclaredPack(TypeName),
    Namespace { pack: TypeName, vendor: Name },
    UndeclaredDriver { pack: TypeName, driver: TypeName },
    UndeclaredType(TypeId),
}

pub fn bind_vendor(
    registry: &Registry,
    declarations: &[VendorDeclaration],
) -> Result<VendorSet, VendorError> {
    let _ = (registry, declarations);
    Err(VendorError::NotInThisStage)
}
