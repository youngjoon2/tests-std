//! Resolving the wires of a bench for one DUT profile against what the opened devices report,
//! and intersecting a DUT limit with a device rating (design 2, design 3, design 7).

use std::cmp::Ordering;

use hbs_schema::{Name, Quantity, QuantityError, Rating, TypeId};

use crate::bench::{Bench, Wire, wires_for};
use crate::profile::{DutProfile, LimitBinding, Role};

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
    /// [`resolve_wiring`] gives none: holding `target` against the driver's schema is the
    /// plan's check (contract 25 widening, `hbs_bench.md` 31.8).
    TargetInvalid {
        role: Name,
        target: String,
        key: String,
    },
}

/// Every role of the profile, resolved or with its problems.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Wiring {
    /// In the order of the profile's roles.
    pub roles: Vec<ResolvedRole>,
    pub problems: Vec<WiringProblem>,
}

/// Resolves the wires of `bench` for `profile` against the roles' types and the opened
/// devices. It answers a resolved role or its problems for every role of the profile, in the
/// profile's order, and never picks between two candidates (`hbs_bench.md`, the wiring
/// table).
///
/// A role is resolved when its one wire names a device of the bench that is opened, the
/// target finds exactly one endpoint (and one channel where the endpoint has channels), the
/// endpoint's type id is the role's, it offers every group the role needs, and no earlier role
/// resolved to the same device, endpoint and channel. A role that `types` does not name has
/// no type to look for: it is `TypeNotOffered`. No role's `target` is held against a driver's
/// schema here: that check is the plan's (`hbs_bench.md` 31.8).
pub fn resolve_wiring(
    bench: &Bench,
    profile: &DutProfile,
    types: &[RoleType],
    opened: &[DeviceDecl],
) -> Wiring {
    let wires = wires_for(bench, &profile.name);
    let mut wiring = Wiring {
        roles: Vec::new(),
        problems: Vec::new(),
    };
    // The device, endpoint and channel of every role located so far, with the role.
    let mut taken: Vec<(Name, Name, Option<String>, Name)> = Vec::new();
    for role in &profile.roles {
        let (place, wanted) = match locate(bench, role, types, opened, &wires) {
            Ok(located) => located,
            Err(problem) => {
                wiring.problems.push(problem);
                continue;
            }
        };
        let Place {
            target,
            device,
            endpoint,
            channel,
        } = place;
        let mut problems = Vec::new();
        if endpoint.type_id != wanted {
            problems.push(WiringProblem::TypeMismatch {
                role: role.name.clone(),
                target: target.clone(),
                wanted: wanted.clone(),
                offered: endpoint.type_id.clone(),
            });
        }
        for group in &role.needs {
            if !endpoint.groups.contains(group) {
                problems.push(WiringProblem::GroupMissing {
                    role: role.name.clone(),
                    target: target.clone(),
                    group: group.clone(),
                });
            }
        }
        let shared = taken
            .iter()
            .find(|(on, at, by, _)| *on == device.device && *at == endpoint.id && *by == channel);
        if let Some((_, _, _, with)) = shared {
            problems.push(WiringProblem::ChannelShared {
                role: role.name.clone(),
                target: target.clone(),
                with: with.clone(),
            });
        }
        taken.push((
            device.device.clone(),
            endpoint.id.clone(),
            channel.clone(),
            role.name.clone(),
        ));
        if problems.is_empty() {
            wiring.roles.push(ResolvedRole {
                role: role.name.clone(),
                device: device.device.clone(),
                endpoint: endpoint.id.clone(),
                channel,
                groups: endpoint.groups.clone(),
                rating: endpoint.rating.clone(),
            });
        } else {
            wiring.problems.extend(problems);
        }
    }
    wiring
}

/// Where a role's one wire leads: the target as written, the opened device, its endpoint and
/// the channel.
struct Place<'d> {
    target: String,
    device: &'d DeviceDecl,
    endpoint: &'d EndpointDecl,
    channel: Option<String>,
}

/// The place a role's wire leads to with the role's type id, or the first problem that stops
/// the search.
fn locate<'d>(
    bench: &Bench,
    role: &Role,
    types: &[RoleType],
    opened: &'d [DeviceDecl],
    wires: &[Wire],
) -> Result<(Place<'d>, TypeId), WiringProblem> {
    let name = || role.name.clone();
    let mine: Vec<&Wire> = wires.iter().filter(|wire| wire.role == role.name).collect();
    let wire = match mine.as_slice() {
        [] => return Err(WiringProblem::Unwired { role: name() }),
        [wire] => *wire,
        _ => {
            return Err(WiringProblem::Duplicate {
                role: name(),
                targets: mine.iter().map(|wire| target_text(wire)).collect(),
            });
        }
    };
    let target = target_text(wire);
    let written = &wire.target.value;
    if !bench
        .devices
        .iter()
        .any(|device| device.name == written.device)
    {
        return Err(WiringProblem::DeviceUnknown {
            role: name(),
            target,
        });
    }
    let Some(device) = opened.iter().find(|device| device.device == written.device) else {
        return Err(WiringProblem::NotOpened {
            role: name(),
            target,
        });
    };
    let Some(wanted) = types
        .iter()
        .find(|known| known.role == role.name)
        .map(|known| known.type_id.clone())
    else {
        return Err(WiringProblem::TypeNotOffered {
            role: name(),
            target,
        });
    };
    let of_type: Vec<&EndpointDecl> = device
        .endpoints
        .iter()
        .filter(|endpoint| endpoint.type_id == wanted)
        .collect();
    let by_id = |id: &str| {
        device
            .endpoints
            .iter()
            .find(|endpoint| endpoint.id.as_str() == id)
    };
    let (endpoint, channel) = match written.rest.as_slice() {
        [] => match of_type.as_slice() {
            [] => {
                return Err(WiringProblem::TypeNotOffered {
                    role: name(),
                    target,
                });
            }
            [endpoint] => (*endpoint, None),
            _ => {
                return Err(WiringProblem::Ambiguous {
                    role: name(),
                    target,
                });
            }
        },
        [segment] => {
            let as_endpoint = by_id(segment);
            let as_channel = match of_type.as_slice() {
                [endpoint] if endpoint.channels.contains(segment) => Some(*endpoint),
                _ => None,
            };
            match (as_endpoint, as_channel) {
                (Some(_), Some(_)) => {
                    return Err(WiringProblem::Ambiguous {
                        role: name(),
                        target,
                    });
                }
                (Some(endpoint), None) => (endpoint, None),
                (None, Some(endpoint)) => (endpoint, Some(segment.clone())),
                (None, None) => {
                    return Err(WiringProblem::EndpointUnknown {
                        role: name(),
                        target,
                    });
                }
            }
        }
        [endpoint, channel, ..] => {
            let Some(endpoint) = by_id(endpoint) else {
                return Err(WiringProblem::EndpointUnknown {
                    role: name(),
                    target,
                });
            };
            if !endpoint.channels.contains(channel) {
                return Err(WiringProblem::ChannelUnknown {
                    role: name(),
                    target,
                });
            }
            (endpoint, Some(channel.clone()))
        }
    };
    // "The first channel" is never taken for one not written (design 1, principle 2).
    if channel.is_none() && !endpoint.channels.is_empty() {
        return Err(WiringProblem::ChannelMissing {
            role: name(),
            target,
        });
    }
    Ok((
        Place {
            target,
            device,
            endpoint,
            channel,
        },
        wanted,
    ))
}

/// A wire's target as written: the device and its segments joined by dots (`psu1.ch1`).
fn target_text(wire: &Wire) -> String {
    let target = &wire.target.value;
    let mut text = target.device.as_str().to_owned();
    for segment in &target.rest {
        text.push('.');
        text.push_str(segment);
    }
    text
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
    /// Which of the two set the minimum: `None` exactly when `min` is `None`. Two equal
    /// minimums name the rating, whose floor is the one a value may not go below.
    pub min_from: Option<BoundSource>,
    /// The rating's own minimum, whichever side set `min`: the floor the device cannot go
    /// below, seen also when the binding's larger minimum set `min` (OD-35 (a)).
    pub rating_min: Option<Quantity>,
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
}

/// The effective limit of `binding` under `rating`: the smaller maximum (the limit's when the
/// two are equal), the larger minimum where both exist or the one that exists, and `Short`
/// when a `nominal` is given and the rating's maximum is below it (`hbs_bench.md`, the rating
/// table). `origin` and `min_origin` are the binding's. `min_from` names the side that set
/// the minimum (the rating when the two are equal; the value keeps the binding's spelling) and
/// `rating_min` is the rating's minimum (`hbs_bench.md` 31.4). A comparison without an exact
/// answer is returned as `Compare`, never taken as an order.
pub fn intersect(
    binding: &LimitBinding,
    nominal: Option<&Quantity>,
    rating: &Rating,
) -> Result<RatingCheck, IntersectError> {
    if binding.kind != rating.kind {
        return Err(IntersectError::KindMismatch {
            limit: binding.kind.clone(),
            rating: rating.kind.clone(),
        });
    }
    let order =
        |left: &Quantity, right: &Quantity| left.compare(right).map_err(IntersectError::Compare);
    if let Some(nominal) = nominal
        && order(&rating.max, nominal)? == Ordering::Less
    {
        return Ok(RatingCheck::Short {
            nominal: nominal.clone(),
            rating_max: rating.max.clone(),
        });
    }
    let (max, max_from) = if order(&rating.max, &binding.max)? == Ordering::Less {
        (rating.max.clone(), BoundSource::Rating)
    } else {
        (binding.max.clone(), BoundSource::Limit)
    };
    let (min, min_from) = match (&binding.min, &rating.min) {
        (Some(limit), Some(rated)) => match order(rated, limit)? {
            Ordering::Greater => (Some(rated.clone()), Some(BoundSource::Rating)),
            // Equal values keep the binding's spelling (`hbs_bench.md` 30 #16) and name the
            // rating, the floor a value may not go below.
            Ordering::Equal => (Some(limit.clone()), Some(BoundSource::Rating)),
            Ordering::Less => (Some(limit.clone()), Some(BoundSource::Limit)),
        },
        (Some(limit), None) => (Some(limit.clone()), Some(BoundSource::Limit)),
        (None, Some(rated)) => (Some(rated.clone()), Some(BoundSource::Rating)),
        (None, None) => (None, None),
    };
    Ok(RatingCheck::Covered(EffectiveLimit {
        kind: binding.kind.clone(),
        min,
        max,
        max_from,
        origin: binding.origin.clone(),
        min_origin: binding.min_origin.clone(),
        min_from,
        rating_min: rating.min.clone(),
    }))
}
