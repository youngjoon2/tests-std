//! The evidence of a bench value's verification level (FU-RUN2): what the engine's bench
//! observation says of the capability a reading belongs to, on the device the reading's role is
//! wired to. It is found here once, for the monitor's rows and the bench panel's rows. Which
//! capability a reading belongs to is its type's declaration in the registry (its group, or
//! `base`): the caller's share, as this crate does not read the registry. The words of a level
//! are [`super::verification_level_in`]'s.
use crate::{BenchDevice, BenchObservation, EvidenceKind, EvidenceValue, Known};

/// The capability of a reading, a verb or a stream its type puts in no group (design 4).
pub const BASE_CAPABILITY: &str = "base";

/// The observed value of the first `verification` evidence `device` carries for `capability`.
/// `None` when it carries none for that capability, or when that evidence observed nothing: no
/// level is made up.
pub fn capability_verification<'a>(
    device: &'a BenchDevice,
    capability: &str,
) -> Option<&'a EvidenceValue> {
    device
        .evidence
        .iter()
        .find(|e| {
            e.kind == Known::Known(EvidenceKind::Verification)
                && e.subject.name.as_deref() == Some(capability)
        })
        .and_then(|e| e.observed.as_ref())
}

/// The verification evidence of a reading of `role` in the capability group `group` (`None`: the
/// type puts the reading in no group, its capability is [`BASE_CAPABILITY`]), on the device
/// `report` wires `role` to: the device of the first channel the observation gives the role.
/// `None` when no channel of the observation has the role, no device of the observation is that
/// channel's, or that device has no such evidence.
pub fn reading_verification<'a>(
    report: &'a BenchObservation,
    role: &str,
    group: Option<&str>,
) -> Option<&'a EvidenceValue> {
    let channel = report
        .channels
        .iter()
        .find(|c| c.role.as_deref() == Some(role))?;
    let device = report.devices.iter().find(|d| d.device == channel.device)?;
    capability_verification(device, group.unwrap_or(BASE_CAPABILITY))
}

#[cfg(test)]
#[path = "../../tests/monitor/verification.rs"]
mod tests;
