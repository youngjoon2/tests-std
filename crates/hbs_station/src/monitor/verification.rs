//! The evidence of a bench value's verification level (FU-RUN2): what the engine's bench
//! observation says of the capability a reading belongs to, on the device the reading's role is
//! wired to. It is found here once, for the monitor's rows, the run panel's role readings and the
//! bench panel's rows. The registry says which capability a reading belongs to (its type's group,
//! or `base`); the engine's observation says which type each role has (its `role_type`
//! evidence), which device the role is wired to and what each capability of that device is
//! verified as. The words of a level are [`super::verification_level_in`]'s.
use crate::{BenchDevice, BenchObservation, EvidenceKind, EvidenceValue, Known};
use hbs_catalog::{Reading, Registry, TypeLookup};

/// The capability of a reading, a verb or a stream its type puts in no group (design 4).
pub const BASE_CAPABILITY: &str = "base";

/// One reading of a role of a bench observation, as the registry declares it for the role's
/// type, with the evidence of its capability on the device the role is wired to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BenchReading<'a> {
    /// The role, as the observation's `role_type` evidence names it.
    pub role: &'a str,
    /// The reading's declaration in the role's type.
    pub reading: &'a Reading,
    /// The observed value of the device's `verification` evidence for the reading's capability;
    /// `None` when the observation gives none (no channel of the role, no such device, no such
    /// evidence or one that observed nothing).
    pub verification: Option<&'a EvidenceValue>,
}

/// Every reading of every role `report` types (its `role_type` evidence, in the observation's
/// order), with the evidence of its capability (the one finder of it). A role whose type name
/// is no type name, or that the registry does not answer with one type (`Registry::lookup`:
/// missing or ambiguous), has no readings here: no type is guessed. A role the observation types
/// twice is given twice, in that order.
pub fn bench_readings<'a>(
    report: &'a BenchObservation,
    registry: &'a Registry,
) -> impl Iterator<Item = BenchReading<'a>> + 'a {
    report
        .evidence
        .iter()
        .filter(|e| e.kind == Known::Known(EvidenceKind::RoleType))
        .filter_map(move |e| {
            let (Some(role), Some(EvidenceValue::Text(name))) = (&e.subject.role, &e.requested)
            else {
                return None;
            };
            let name = hbs_schema::TypeName::new(name)?;
            match registry.lookup(&name) {
                TypeLookup::Found(kind) => Some((role.as_str(), kind)),
                TypeLookup::Missing | TypeLookup::Ambiguous(_) => None,
            }
        })
        .flat_map(move |(role, kind)| {
            kind.readings.iter().map(move |reading| BenchReading {
                role,
                reading,
                verification: reading_verification(
                    report,
                    role,
                    reading.group.as_ref().map(hbs_schema::Name::as_str),
                ),
            })
        })
}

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
fn reading_verification<'a>(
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
