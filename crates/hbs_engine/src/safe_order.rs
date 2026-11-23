//! Structural feasibility of a role order with one terminal exchange per connection.

use crate::EngineError;
use crate::run::unexpected;
use hbs_schema::Name;

/// Host-known routing facts. Device and connection ids are opaque, not inferred from roles.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SafeOrderBinding {
    pub role: Name,
    pub connection: String,
    pub device: String,
}

/// Decision 31: reject A/B/A within one connection, while allowing other connections to
/// interleave. `order` is the complete opened-role order, including undeclared leftovers.
/// Simulation hosts call this before storing their first plan or issuing any energize.
pub fn validate_safe_order(
    order: &[Name],
    bindings: &[SafeOrderBinding],
) -> Result<(), EngineError> {
    if order
        .iter()
        .enumerate()
        .any(|(i, role)| order[..i].contains(role))
        || order
            .iter()
            .any(|role| bindings.iter().filter(|b| b.role == *role).count() != 1)
        || bindings
            .iter()
            .any(|binding| binding.connection.is_empty() || binding.device.is_empty())
    {
        return Err(unexpected(
            "safe order needs unique roles and explicit connection/device bindings",
        ));
    }
    let mut prior: Vec<&SafeOrderBinding> = Vec::new();
    for role in order {
        let binding = bindings
            .iter()
            .find(|b| b.role == *role)
            .ok_or_else(|| unexpected("safe order binding disappeared"))?;
        let same_connection: Vec<_> = prior
            .iter()
            .filter(|b| b.connection == binding.connection)
            .collect();
        if let Some(previous) = same_connection.last()
            && previous.device != binding.device
            && same_connection.iter().any(|b| b.device == binding.device)
        {
            return Err(unexpected(&format!(
                "safe_order_interleaved: role {} on device {} returns after role {} on device {} in connection {}; place each device's roles together in safe_order, including omitted roles",
                role.as_str(),
                binding.device,
                previous.role.as_str(),
                previous.device,
                binding.connection
            )));
        }
        prior.push(binding);
    }
    Ok(())
}

/// Admission also accounts for every possible energizing order before a device can be powered.
pub fn validate_session_order(
    declared: &[Name],
    opened_order: &[Name],
    bindings: &[SafeOrderBinding],
) -> Result<(), EngineError> {
    validate_safe_order(opened_order, bindings)?;
    for binding in bindings {
        if declared.contains(&binding.role) {
            continue;
        }
        let mut devices = std::collections::HashSet::new();
        let mut shared_device = false;
        for other in bindings
            .iter()
            .filter(|b| b.connection == binding.connection)
        {
            if !devices.insert(&other.device) {
                shared_device = true;
            }
        }
        if devices.len() > 1 && shared_device {
            return Err(unexpected(&format!(
                "safe_order_incomplete: connection {} mixes devices and a multichannel device; safe_order must explicitly group all opened roles, including {} on {}",
                binding.connection,
                binding.role.as_str(),
                binding.device
            )));
        }
    }
    Ok(())
}
