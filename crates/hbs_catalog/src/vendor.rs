//! Contract 35: selected packs' vendor extensions. A vendor extension never changes the
//! base type and never acquires a twin by name.

use crate::{Param, Registry};
use hbs_schema::{Name, TypeId, TypeName};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VendorDeclaration {
    pub pack: TypeName,
    pub driver: TypeName,
    pub device_type: TypeId,
    pub vendor: Name,
    pub action: Name,
    pub params: Vec<Param>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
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
    UndeclaredPack(TypeName),
    Namespace { pack: TypeName, vendor: Name },
    UndeclaredDriver { pack: TypeName, driver: TypeName },
    UndeclaredType(TypeId),
}

pub fn bind_vendor(
    registry: &Registry,
    declarations: &[VendorDeclaration],
) -> Result<VendorSet, VendorError> {
    let mut declarations: Vec<_> = declarations.iter().collect();
    declarations.sort_by_key(|declaration| {
        (
            &declaration.device_type,
            &declaration.vendor,
            &declaration.action,
            &declaration.pack,
            &declaration.driver,
        )
    });
    let mut groups: BTreeMap<_, Vec<&VendorDeclaration>> = BTreeMap::new();
    for declaration in declarations {
        let pack = registry
            .packs()
            .iter()
            .find(|pack| pack.selected && pack.id == declaration.pack)
            .ok_or_else(|| VendorError::UndeclaredPack(declaration.pack.clone()))?;
        if declaration.pack.as_str().split('.').next() != Some(declaration.vendor.as_str()) {
            return Err(VendorError::Namespace {
                pack: declaration.pack.clone(),
                vendor: declaration.vendor.clone(),
            });
        }
        let driver = pack
            .drivers
            .iter()
            .find(|driver| driver.id == declaration.driver)
            .ok_or_else(|| VendorError::UndeclaredDriver {
                pack: declaration.pack.clone(),
                driver: declaration.driver.clone(),
            })?;
        if !driver.implements.contains(&declaration.device_type)
            || registry.type_by_id(&declaration.device_type).is_none()
        {
            return Err(VendorError::UndeclaredType(declaration.device_type.clone()));
        }
        groups
            .entry((
                declaration.device_type.clone(),
                declaration.vendor.clone(),
                declaration.action.clone(),
            ))
            .or_default()
            .push(declaration);
    }
    let mut result = VendorSet::default();
    for ((device_type, vendor, action), entries) in groups {
        let packs: BTreeSet<_> = entries.iter().map(|entry| entry.pack.clone()).collect();
        let mut drivers = BTreeSet::new();
        let duplicate_driver = entries
            .iter()
            .any(|entry| !drivers.insert((&entry.pack, &entry.driver)));
        let different_params = entries
            .windows(2)
            .any(|pair| pair[0].params != pair[1].params);
        if packs.len() > 1 || duplicate_driver || different_params {
            result.conflicts.push(VendorConflict {
                device_type,
                vendor,
                action,
                packs: packs.into_iter().collect(),
            });
        } else {
            result.actions.extend(entries.into_iter().cloned());
        }
    }
    Ok(result)
}
