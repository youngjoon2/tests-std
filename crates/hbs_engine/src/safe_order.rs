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

/// Decision 31: reject A/B/A within one connection, while allowing other connections to
/// interleave. `order` is the complete opened-role order, including undeclared leftovers.
/// Simulation hosts call this before storing their first plan or issuing any energize.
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
            return Err(refusal(
                "safe_order_interleaved",
                format!(
                    "접속점 {}에서 장비 {}의 역할 {} 앞에 끼어든 장비 {}의 역할 {}. 빠진 역할까지 safe_order에 장비별로 붙여 적어야 한다",
                    binding.connection,
                    binding.device,
                    role.as_str(),
                    previous.device,
                    previous.role.as_str()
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
                format!(
                    "접속점 {}의 장비 {}에서 safe_order에 빠진 역할 {}. 열 역할 전체를 장비별로 붙여 적어야 한다",
                    binding.connection,
                    binding.device,
                    binding.role.as_str()
                ),
            ));
        }
    }
    validate_device_groups(opened_order, bindings)
}
