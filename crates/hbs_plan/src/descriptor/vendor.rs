use hbs_catalog::{VendorDeclaration, VendorSet};
use hbs_schema::{Name, TypeId, Value};

use super::{BoundVendor, VendorBindingError, parameters};

pub(crate) fn providers<'a>(
    vendors: &'a VendorSet,
    kind: &TypeId,
    vendor: &Name,
    action: &Name,
) -> Result<Vec<&'a VendorDeclaration>, VendorBindingError> {
    if vendors.conflicts.iter().any(|entry| {
        entry.device_type == *kind && entry.vendor == *vendor && entry.action == *action
    }) {
        return Err(VendorBindingError::Conflict);
    }
    let mut found: Vec<_> = vendors
        .actions
        .iter()
        .filter(|entry| {
            entry.device_type == *kind && entry.vendor == *vendor && entry.action == *action
        })
        .collect();
    found.sort_by(|left, right| (&left.pack, &left.driver).cmp(&(&right.pack, &right.driver)));
    let Some(first) = found.first() else {
        return Err(VendorBindingError::Missing);
    };
    if found
        .iter()
        .any(|entry| entry.pack != first.pack || entry.params != first.params)
        || found
            .windows(2)
            .any(|pair| pair[0].driver == pair[1].driver)
    {
        return Err(VendorBindingError::Conflict);
    }
    Ok(found)
}

pub(super) fn bind(
    vendors: &VendorSet,
    kind: &TypeId,
    vendor: &Name,
    action: &Name,
    arguments: &[(Name, Value)],
) -> Result<BoundVendor, VendorBindingError> {
    let found = providers(vendors, kind, vendor, action)?;
    let Some(first) = found.first() else {
        return Err(VendorBindingError::Missing);
    };
    let error = |key: &Name, detail: &str| VendorBindingError::Arguments {
        key: key.clone(),
        detail: detail.into(),
    };
    let mut bound = Vec::new();
    for (key, value) in arguments {
        if bound.iter().any(|(name, _)| name == key) {
            return Err(error(key, "duplicate argument"));
        }
        let Some(param) = first.params.iter().find(|param| param.name == *key) else {
            return Err(error(key, "unknown argument"));
        };
        if !parameters::fits(value, &param.value_type) {
            return Err(error(key, "value type does not match declaration"));
        }
        if let Some((low, high)) = &param.range
            && crate::value::range_fault(value, low, high).is_some()
        {
            return Err(error(key, "value is outside declared range"));
        }
        bound.push((key.clone(), value.clone()));
    }
    for param in &first.params {
        if bound.iter().any(|(key, _)| *key == param.name) {
            continue;
        }
        if param.required {
            return Err(error(&param.name, "required argument is missing"));
        }
        if let Some(value) = &param.default {
            if !parameters::fits(value, &param.value_type)
                || param.range.as_ref().is_some_and(|(low, high)| {
                    crate::value::range_fault(value, low, high).is_some()
                })
            {
                return Err(error(&param.name, "declared default is invalid"));
            }
            bound.push((param.name.clone(), value.clone()));
        }
    }
    Ok(BoundVendor {
        declarations: found.into_iter().cloned().collect(),
        arguments: bound,
    })
}
