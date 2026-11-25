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

fn refusal(kind: &str, subject: String) -> EngineError {
    EngineError::SafeOrderRefused(Box::new(hbs_record::PreflightRefusal {
        kind: kind.to_owned(),
        subject,
        place: None,
    }))
}

/// Decision 31 and FR judgment 96 D-9: reject A/B/A, where B is a role of any other device, on
/// the same connection or another one. The roles of one device share one start delay, so a role
/// of another device written between two of them cannot run in the written order. Other
/// connections may interleave between different devices. `order` is the complete opened-role
/// order, including undeclared leftovers. Simulation hosts call this before storing their first
/// plan or issuing any energize.
pub fn validate_safe_order(
    order: &[Name],
    bindings: &[SafeOrderBinding],
) -> Result<(), EngineError> {
    validate_bindings(order, bindings)?;
    validate_device_groups(order, bindings)
}

fn validate_bindings(order: &[Name], bindings: &[SafeOrderBinding]) -> Result<(), EngineError> {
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
    Ok(())
}

fn validate_device_groups(
    order: &[Name],
    bindings: &[SafeOrderBinding],
) -> Result<(), EngineError> {
    let same_device = |a: &SafeOrderBinding, b: &SafeOrderBinding| {
        a.connection == b.connection && a.device == b.device
    };
    let mut prior: Vec<&SafeOrderBinding> = Vec::new();
    for role in order {
        let binding = bindings
            .iter()
            .find(|b| b.role == *role)
            .ok_or_else(|| unexpected("safe order binding disappeared"))?;
        if let Some(previous) = prior.last()
            && !same_device(previous, binding)
            && let Some(first) = prior.iter().find(|b| same_device(b, binding))
        {
            // Record text, not screen text: English like the engine's other details; the
            // spelling of the kind is what a screen translates.
            return Err(refusal(
                "safe_order_interleaved",
                format!(
                    "role {} of device {} on connection {} comes back after role {} of device {} on connection {}, which follows role {} of the same device in safe_order; every role of one device shares one start delay",
                    role.as_str(),
                    binding.device,
                    binding.connection,
                    previous.role.as_str(),
                    previous.device,
                    previous.connection,
                    first.role.as_str()
                ),
            ));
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
    validate_bindings(opened_order, bindings)?;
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
            return Err(refusal(
                "safe_order_incomplete",
                // Record text, in English like the engine's other details; the command line adds
                // what to do in the console language (FR-FNA-28, FX-ENG1's request 2).
                format!(
                    "role {} of device {} on connection {} is not in safe_order, which names other roles of that connection",
                    binding.role.as_str(),
                    binding.device,
                    binding.connection
                ),
            ));
        }
    }
    validate_device_groups(opened_order, bindings)
}
