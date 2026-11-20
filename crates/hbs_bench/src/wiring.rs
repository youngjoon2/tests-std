//! Resolving the wires of a bench for one DUT profile against what the opened devices report,
//! and intersecting a DUT limit with a device rating (design 2, design 3, design 7).

use hbs_schema::{Name, Quantity, QuantityError, Rating, TypeId};

use crate::bench::Bench;
use crate::profile::{DutProfile, LimitBinding};

/// One endpoint of an opened device: what a host learned at `device.open`, or a hand-made
/// value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EndpointDecl {
    pub id: Name,
    pub type_id: TypeId,
    /// The groups this endpoint offers.
    pub groups: Vec<Name>,
    /// The channel names, in the device's order. Empty for an endpoint without channels.
    pub channels: Vec<String>,
    /// One rating per limit kind.
    pub rating: Vec<Rating>,
}

/// The endpoints of one opened device instance.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeviceDecl {
    pub device: Name,
    pub endpoints: Vec<EndpointDecl>,
}

/// The type id a role of the profile resolves to, found by the caller with the registry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RoleType {
    pub role: Name,
    pub type_id: TypeId,
}

/// A role wired to one endpoint and, where the endpoint has channels, one channel.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResolvedRole {
    pub role: Name,
    pub device: Name,
    pub endpoint: Name,
    pub channel: Option<String>,
    /// The groups the endpoint offers.
    pub groups: Vec<Name>,
    /// The endpoint's ratings.
    pub rating: Vec<Rating>,
}

/// Why a role of the profile is not wired to exactly one endpoint and channel. Each names the
/// role and the target as written.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WiringProblem {
    /// The role has no wire (a run with a bench has every role wired or does not start, O5).
    Unwired { role: Name },
    /// The role is wired twice (in `[wiring]` and `[dut.<p>.wiring]`, or twice in one).
    Duplicate { role: Name, targets: Vec<String> },
    /// The target's device is not a device of the bench.
    DeviceUnknown { role: Name, target: String },
    /// The target's device is not among the opened devices.
    NotOpened { role: Name, target: String },
    /// The device has no endpoint of the role's type.
    TypeNotOffered { role: Name, target: String },
    /// Two readings of the target are possible (two endpoints of the type, or a segment that
    /// is an endpoint id and a channel).
    Ambiguous { role: Name, target: String },
    /// The endpoint has channels and the target names none: never "the first channel".
    ChannelMissing { role: Name, target: String },
    /// The target names an endpoint the device does not have.
    EndpointUnknown { role: Name, target: String },
    /// The target names a channel the endpoint does not have.
    ChannelUnknown { role: Name, target: String },
    /// The endpoint's type id differs from the role's (name or major).
    TypeMismatch {
        role: Name,
        target: String,
        wanted: TypeId,
        offered: TypeId,
    },
    /// A group the role needs is not among the endpoint's groups (no degraded run).
    GroupMissing {
        role: Name,
        target: String,
        group: Name,
    },
    /// Another role resolved to the same device, endpoint and channel; on the later role.
    ChannelShared {
        role: Name,
        target: String,
        with: Name,
    },
    /// The role's `target` table is refused by the driver's target schema at `key`.
    TargetInvalid {
        role: Name,
        target: String,
        key: String,
    },
    /// Resolution is not in this stage's skeleton: nothing was resolved. The wave package of
    /// `hbs_bench` removes it.
    NotInThisStage,
}

/// Every role of the profile, resolved or with its problems.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Wiring {
    /// In the order of the profile's roles.
    pub roles: Vec<ResolvedRole>,
    pub problems: Vec<WiringProblem>,
}

/// Resolves the wires of `bench` for `profile` against the roles' types and the opened
/// devices. It answers a resolved role or a problem for every role of the profile and never
/// picks between two candidates (`hbs_bench.md`, the wiring table).
///
/// Stage stub: no role, one problem `NotInThisStage`.
pub fn resolve_wiring(
    bench: &Bench,
    profile: &DutProfile,
    types: &[RoleType],
    opened: &[DeviceDecl],
) -> Wiring {
    let _ = (bench, profile, types, opened);
    Wiring {
        roles: Vec::new(),
        problems: vec![WiringProblem::NotInThisStage],
    }
}

/// A DUT limit intersected with a device rating: the effective bounds and where each came
/// from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EffectiveLimit {
    pub kind: Name,
    pub min: Option<Quantity>,
    pub max: Quantity,
    /// Which of the two set the maximum.
    pub max_from: BoundSource,
    /// The profile path of the limit's maximum (`rail.vbat.max`), as in the binding.
    pub origin: String,
    pub min_origin: Option<String>,
}

/// Which side of an intersection set a bound.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BoundSource {
    Limit,
    Rating,
}

/// The answer of [`intersect`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RatingCheck {
    Covered(EffectiveLimit),
    /// The device cannot reach the rail's nominal value: a pre-check error (design 3).
    Short {
        nominal: Quantity,
        rating_max: Quantity,
    },
}

/// Why [`intersect`] gave no answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum IntersectError {
    /// The binding and the rating are for two limit kinds.
    KindMismatch { limit: Name, rating: Name },
    /// Two bounds could not be compared (the error of `Quantity::compare`).
    Compare(QuantityError),
    /// Not in this stage's skeleton. The wave package of `hbs_bench` removes it.
    NotInThisStage,
}

/// The effective limit of `binding` under `rating`: the smaller maximum, the larger minimum
/// where both exist, and `Short` when a `nominal` is given and the rating's maximum is below
/// it (`hbs_bench.md`, the rating table).
///
/// Stage stub: `Err(IntersectError::NotInThisStage)`.
pub fn intersect(
    binding: &LimitBinding,
    nominal: Option<&Quantity>,
    rating: &Rating,
) -> Result<RatingCheck, IntersectError> {
    let _ = (binding, nominal, rating);
    Err(IntersectError::NotInThisStage)
}
