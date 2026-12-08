//! Separate the declarations read from disk from observations made by this engine session.
use super::{error, selection::Selection};
use crate::{CliError, Install};
use hbs_bench::DutValue;
use hbs_wire::{Known, control as c};

use c::{EvidenceKind as K, EvidenceSource as S, EvidenceSubject as Subject, EvidenceValue as V};

fn evidence(
    kind: K,
    source: S,
    subject: Subject,
    requested: Option<V>,
    observed: Option<V>,
) -> c::BenchEvidence {
    c::BenchEvidence {
        unavailable: None,
        kind: Known::Known(kind),
        source: Known::Known(source),
        subject,
        requested,
        observed,
        origin: None,
        clock: None,
        detail: None,
    }
}
fn text(s: impl Into<String>) -> V {
    V::Text(s.into())
}
fn quantity(q: &hbs_schema::Quantity) -> V {
    V::Quantity {
        value: q.value,
        unit: q.unit.symbol.clone(),
    }
}
fn names(seq: &[hbs_schema::Name]) -> V {
    V::List(seq.iter().map(|n| n.as_str().to_owned()).collect())
}
fn named(name: &str) -> Subject {
    Subject {
        name: Some(name.into()),
        ..Default::default()
    }
}
fn requested(kind: K, source: S, subject: Subject, value: Option<V>) -> c::BenchEvidence {
    evidence(kind, source, subject, value, None)
}
fn observed(kind: K, source: S, subject: Subject, value: Option<V>) -> c::BenchEvidence {
    evidence(kind, source, subject, None, value)
}
pub(super) fn preflight(
    selection: &Selection,
    install: &Install,
    session: u64,
) -> Result<c::BenchObservation, CliError> {
    selection.validate(install)?;
    let dut = &selection.dut;
    let profile = |key: &str| Subject {
        profile: Some(dut.source_of(key).unwrap_or(&dut.name).as_str().into()),
        ..Default::default()
    };
    let mut items = vec![
        requested(
            K::BenchName,
            S::BenchFile,
            Subject::default(),
            Some(text(selection.bench.name.as_str())),
        ),
        requested(
            K::ProfileName,
            S::Profile,
            Subject::default(),
            Some(text(dut.name.as_str())),
        ),
    ];
    for (kind, key, limit) in [
        (K::DeclaredIdle, "idle_limit", &dut.idle_limit),
        (K::DeclaredPause, "pause_limit", &dut.pause_limit),
    ] {
        items.push(requested(
            kind,
            S::Profile,
            profile(key),
            limit.as_ref().map(quantity),
        ));
    }
    for pack in selection
        .registry
        .snapshot
        .registry
        .packs()
        .iter()
        .filter(|p| p.selected && p.state == hbs_catalog::PackState::Development)
    {
        items.push(observed(
            K::PackTrust,
            S::Engine,
            named(pack.id.as_str()),
            Some(text(pack.state.as_str())),
        ));
    }
    let unguarded = dut
        .allow_unguarded
        .iter()
        .map(|g| {
            std::iter::once(&g.role)
                .chain(g.vendor.iter())
                .chain([&g.verb])
                .map(|n| n.as_str())
                .collect::<Vec<_>>()
                .join(".")
        })
        .collect();
    items.push(requested(
        K::Unguarded,
        S::Profile,
        profile("allow_unguarded"),
        Some(V::List(unguarded)),
    ));
    for role in &dut.roles {
        let source = if selection.manual_role(&role.name) {
            S::ManualSession
        } else {
            S::Profile
        };
        let subject = Subject {
            role: Some(role.name.as_str().into()),
            ..if source == S::ManualSession {
                Subject::default()
            } else {
                profile(&format!("role.{}", role.name.as_str()))
            }
        };
        for (kind, value) in [
            (K::RoleType, Some(role.type_name.as_str())),
            (K::Feeds, role.feeds.as_ref().map(hbs_schema::Name::as_str)),
            (
                K::Switches,
                role.switches.as_ref().map(hbs_schema::Name::as_str),
            ),
            (
                K::SafePosition,
                role.safe.as_ref().map(|p| p.value.as_str()),
            ),
        ] {
            items.push(requested(kind, source, subject.clone(), value.map(text)));
        }
        for limit in &role.limits {
            let subject = Subject {
                name: Some(limit.kind.as_str().into()),
                ..subject.clone()
            };
            items.push(requested(
                K::RoleLimit,
                source,
                subject,
                Some(text(limit.limit.as_str())),
            ));
        }
        for region in &role.flash_regions {
            items.push(requested(
                K::FlashRegion,
                source,
                subject.clone(),
                Some(V::Range {
                    first: region.first,
                    last: region.last,
                }),
            ));
        }
    }
    for (path, value) in dut.values() {
        let parts = path.split('.').collect::<Vec<_>>();
        let layer = match parts.as_slice() {
            ["rail" | "limit", name, ..] => format!("{}.{}", parts[0], name),
            [prefix, ..] => prefix.to_string(),
            _ => path.clone(),
        };
        let v = match value {
            DutValue::Quantity(q) => quantity(&q),
            DutValue::Int(i) => V::Integer(i),
            DutValue::Bool(b) => V::Bool(b),
            DutValue::Text(s) => text(s),
            DutValue::Image(_) => continue,
            DutValue::Missing | DutValue::NotAValue => {
                return Err(error(hbs_schema::human_text!(
                    "No source of a resolved DUT value",
                    "해석한 DUT 값의 원천 없음"
                )));
            }
        };
        let manual = matches!(parts.as_slice(),["limit",key,..] if selection.manual_limit(key));
        items.push(requested(
            K::ProfileValue,
            if manual { S::ManualSession } else { S::Profile },
            Subject {
                path: Some(path),
                ..if manual {
                    Subject::default()
                } else {
                    profile(&layer)
                }
            },
            Some(v),
        ));
    }
    if let Some(order) = &dut.safe_order {
        items.push(requested(
            K::DeclaredOrder,
            S::Profile,
            profile("safe_order"),
            Some(names(order)),
        ));
    }
    for image in &dut.images {
        let source = dut.source_of("image").unwrap_or(&dut.name).as_str();
        let layer = &selection
            .chain
            .files
            .iter()
            .find(|input| hbs_files::profile_name_of(&input.path).is_ok_and(|name| name == source))
            .ok_or_else(|| {
                error(hbs_schema::human_text!(
                    "No profile {source} that declares the image",
                    "이미지를 선언한 프로필 {source} 없음"
                ))
            })?
            .path;
        let state = crate::loader::image_state(layer, image);
        let (actual, unavailable, detail) = match state {
            hbs_plan::ImageState::Present { digest, .. } => {
                (Some(text(digest.as_str())), None, None)
            }
            hbs_plan::ImageState::Missing => (None, Some(c::EvidenceAbsence::FileMissing), None),
            hbs_plan::ImageState::Unreadable { detail } => {
                (None, Some(c::EvidenceAbsence::FileUnreadable), Some(detail))
            }
        };
        let subject = Subject {
            name: Some(image.name.as_str().into()),
            path: Some(image.path.value.clone()),
            ..profile("image")
        };
        let mut item = evidence(
            K::Image,
            S::File,
            subject,
            image.sha256.as_ref().map(|d| text(d.as_str())),
            actual,
        );
        item.unavailable = unavailable.map(Known::Known);
        item.detail = detail;
        items.push(item);
    }
    let mut devices = Vec::new();
    let wires = hbs_bench::wires_for(&selection.bench, &dut.name);
    for d in &selection.bench.devices {
        let mut facts = vec![requested(
            K::Driver,
            S::BenchFile,
            Subject::default(),
            Some(text(d.driver.value.as_str())),
        )];
        let mut effects = requested(
            K::OpenEffects,
            S::DriverDeclaration,
            Subject::default(),
            None,
        );
        match super::BenchDriver::select(
            d,
            &selection.registry.drivers,
            &selection.registry.packs,
            &selection.registry.snapshot.registry,
            install,
        ) {
            Ok(driver) => {
                effects.requested = Some(V::List(
                    driver
                        .open_effect_names()
                        .into_iter()
                        .map(str::to_owned)
                        .collect(),
                ));
                facts.push(observed(
                    K::PackTrust,
                    S::Engine,
                    Subject::default(),
                    Some(text(driver.state.as_str())),
                ));
                let key = &driver.evidence.key;
                let v = key.version;
                facts.push(requested(
                    K::PackVersion,
                    S::DriverDeclaration,
                    named(key.pack.as_str()),
                    Some(text(format!("{}.{}.{}", v.major, v.minor, v.patch))),
                ));
            }
            Err(e) => effects.detail = super::service::control_error(&e).1,
        }
        facts.push(effects);
        // The layer that wrote each bench value is its source: the bench file's or the local
        // layer's (ADR 0057, `hbs_wire.md` "P2-C").
        let layer = selection.layers.iter().find(|layer| layer.device == d.name);
        match &d.address {
            Some(address) => facts.push(requested(
                K::Address,
                super::layers::source_of(layer.and_then(|layer| layer.address)),
                Subject::default(),
                Some(text(format!(
                    "{}:{}",
                    address.value.transport.as_str(),
                    address.value.rest
                ))),
            )),
            // Neither layer gives an address: no requested value, the reason `no_address`, and
            // the device is not opened.
            None => {
                let mut none = requested(K::Address, S::BenchFile, Subject::default(), None);
                none.unavailable = Some(Known::Known(c::EvidenceAbsence::NoAddress));
                facts.push(none);
            }
        }
        let expect = super::layers::source_of(layer.and_then(|layer| layer.expect));
        for (key, v) in &d.expect {
            facts.push(requested(
                K::IdentityField,
                expect,
                named(key.as_str()),
                Some(text(v)),
            ));
        }
        for w in wires.iter().filter(|w| w.target.value.device == d.name) {
            let raw = std::iter::once(d.name.as_str())
                .chain(w.target.value.rest.iter().map(String::as_str))
                .collect::<Vec<_>>()
                .join(".");
            facts.push(requested(
                K::Wiring,
                if selection.manual_role(&w.role) {
                    S::ManualSession
                } else {
                    S::BenchFile
                },
                Subject {
                    role: Some(w.role.as_str().into()),
                    ..Default::default()
                },
                Some(text(raw)),
            ));
        }
        facts.push(requested(
            K::ConnectionFact,
            S::BenchFile,
            Subject::default(),
            None,
        ));
        facts.push(requested(
            K::DeviceFact,
            S::BenchFile,
            Subject::default(),
            None,
        ));
        devices.push(c::BenchDevice {
            device: d.name.as_str().into(),
            connection: d.name.as_str().into(),
            state: Known::Known(c::DevicePhase::Disconnected),
            unreadable_protection: None,
            unverified_safety: None,
            identity: Known::Known(if d.expect.is_empty() {
                c::DeviceIdentity::Undeclared
            } else {
                c::DeviceIdentity::Unverifiable
            }),
            evidence: facts,
        });
    }
    Ok(c::BenchObservation {
        idle_time: None,
        session,
        revision: None,
        closed: false,
        state: Known::Known(c::BenchPhase::Disarmed),
        fingerprint: None,
        devices,
        channels: Vec::new(),
        permit: None,
        evidence: items,
        detail: None,
    })
}

// Keep one primary failure per device for this connection, even when recovery later fails.
pub(super) fn first_failure(
    report: &mut c::BenchObservation,
    device: &str,
    detail: &hbs_schema::Detail,
    original: bool,
) {
    let Some(row) = report.devices.iter_mut().find(|row| row.device == device) else {
        return;
    };
    if row
        .evidence
        .iter()
        .any(|item| item.kind == Known::Known(K::FirstExchangeFailure))
    {
        return;
    }
    let mut item = observed(
        K::FirstExchangeFailure,
        S::Engine,
        Subject::default(),
        Some(text(&detail.kind)),
    );
    if original {
        item.detail = detail.text.clone();
    }
    row.evidence.push(item);
}

fn recorded_failure(
    report: &mut c::BenchObservation,
    role: &hbs_schema::Name,
    detail: &hbs_schema::Detail,
) {
    if let Some(device) = report
        .channels
        .iter()
        .find(|row| row.role.as_deref() == Some(role.as_str()))
        .map(|row| row.device.clone())
    {
        first_failure(report, &device, detail, false);
    }
}
fn outcome_detail(detail: &hbs_schema::Detail) -> String {
    detail.kind.clone()
}
/// What joins the late actions of one connection in the bench reason (ENG-LATE fix round 1,
/// `hbs_cli.md`): `restarted_late+ended_late`.
pub(crate) const LATE_JOIN: &str = "+";
/// A cause as it was given: its kind, and its text after `: ` when it has one.
fn cause_text(detail: &hbs_schema::Detail) -> String {
    match &detail.text {
        Some(text) => format!("{}: {text}", detail.kind),
        None => detail.kind.clone(),
    }
}
pub(super) fn opened(
    report: &mut c::BenchObservation,
    bound: &super::execute::Bound,
    facts: &[hbs_link::reply::DeviceFacts],
    dut: &hbs_bench::DutProfile,
    adapters: &[(hbs_schema::Name, hbs_wire::device::Initialized)],
) -> Result<(), CliError> {
    let session = &bound.session;
    report.fingerprint = Some(session.fingerprint.hex().into());
    for (device, fact) in session.devices.iter().zip(facts) {
        let row = report
            .devices
            .iter_mut()
            .find(|row| row.device == device.name.as_str())
            .ok_or_else(|| {
                error(hbs_schema::human_text!(
                    "No declaration of the opened device",
                    "열린 장비의 선언 없음"
                ))
            })?;
        use hbs_bench::{IdentityState, identity_state};
        let (phase, identity) = match identity_state(&device.expected, &device.reported) {
            IdentityState::Matched => (c::DevicePhase::Connected, c::DeviceIdentity::Matched),
            IdentityState::NotDeclared => {
                (c::DevicePhase::Connected, c::DeviceIdentity::Undeclared)
            }
            IdentityState::Unverifiable => {
                (c::DevicePhase::Unverified, c::DeviceIdentity::Unverifiable)
            }
            IdentityState::Mismatched { .. } => {
                (c::DevicePhase::Mismatch, c::DeviceIdentity::Mismatched)
            }
        };
        row.state = Known::Known(phase);
        row.identity = Known::Known(identity);
        let adapter = adapters
            .iter()
            .find(|(name, _)| *name == device.name)
            .ok_or_else(|| {
                error(hbs_schema::human_text!(
                    "No adapter handshake of the opened device",
                    "열린 장비의 어댑터 악수 없음"
                ))
            })?;
        row.evidence.push(observed(
            K::AdapterVersion,
            S::BenchDriver,
            named(&adapter.1.adapter.name),
            Some(text(&adapter.1.adapter.version)),
        ));
        for kind in [K::ConnectionFact, K::DeviceFact] {
            let mut entry = observed(kind, S::BenchDriver, Subject::default(), None);
            entry.origin = Some(Known::Known(hbs_schema::Origin::Acknowledged));
            replace(&mut row.evidence, entry);
        }
        if let hbs_bench::ReportedIdentity::Fields(fields) = &fact.reported {
            for (key, v) in fields {
                let subject = named(key);
                let requested = row
                    .evidence
                    .iter()
                    .find(|e| e.kind == Known::Known(K::IdentityField) && e.subject == subject)
                    .and_then(|e| e.requested.clone());
                let mut entry = evidence(
                    K::IdentityField,
                    S::BenchDriver,
                    subject,
                    requested,
                    Some(text(v)),
                );
                entry.origin = Some(Known::Known(hbs_schema::Origin::Acknowledged));
                replace(&mut row.evidence, entry);
            }
        }
        row.evidence.push(observed(
            K::OpenSent,
            S::BenchDriver,
            Subject::default(),
            Some(V::List(fact.sent.clone())),
        ));
        row.evidence.push(observed(
            K::OpenReceived,
            S::BenchDriver,
            Subject::default(),
            fact.received.clone().map(V::List),
        ));
        for (line, v) in [
            ("CTS", fact.control_lines.as_ref().map(|v| v.cts)),
            ("DSR", fact.control_lines.as_ref().map(|v| v.dsr)),
            ("RI", fact.control_lines.as_ref().map(|v| v.ring)),
            ("DCD", fact.control_lines.as_ref().map(|v| v.carrier)),
        ] {
            row.evidence.push(observed(
                K::ControlLine,
                S::BenchDriver,
                named(line),
                v.map(V::Bool),
            ));
        }
        for ep in &fact.endpoints {
            let subject = Subject {
                endpoint: Some(ep.id.as_str().into()),
                ..Default::default()
            };
            row.evidence.push(evidence(
                K::Groups,
                S::BenchDriver,
                subject.clone(),
                Some(names(&device.declared_groups)),
                Some(names(&ep.groups)),
            ));
            for rating in &ep.ratings {
                let subject = Subject {
                    name: Some(rating.kind.as_str().into()),
                    ..subject.clone()
                };
                row.evidence.push(observed(
                    K::RatingMin,
                    S::BenchDriver,
                    subject.clone(),
                    rating.min.as_ref().map(quantity),
                ));
                row.evidence.push(observed(
                    K::RatingMax,
                    S::BenchDriver,
                    subject,
                    Some(quantity(&rating.max)),
                ));
            }
            for port in device.roles.iter().filter(|r| r.endpoint == ep.id.as_str()) {
                let Some(role) = dut.roles.iter().find(|r| r.name == port.role) else {
                    continue;
                };
                // Whether the endpoint protects the hardware of this role was decided where the
                // role was bound, from its type's declarations (`Route::hardware`, judgment
                // D-26). A role without its route is not known to be protected: software only.
                let hardware = bound
                    .routes
                    .iter()
                    .find(|route| route.role == port.role)
                    .is_some_and(|route| route.hardware);
                if (role.feeds.is_some() || !role.limits.is_empty()) && !hardware {
                    let rail = role
                        .feeds
                        .iter()
                        .map(|name| format!("rail.{}", name.as_str()));
                    let limits = role
                        .limits
                        .iter()
                        .map(|entry| format!("limit.{}", entry.limit.as_str()));
                    for path in rail.chain(limits) {
                        row.evidence.push(observed(
                            K::SoftwareOnly,
                            S::Engine,
                            Subject {
                                role: Some(role.name.as_str().into()),
                                path: Some(path),
                                ..subject.clone()
                            },
                            Some(V::Bool(true)),
                        ));
                    }
                }
            }
        }
        row.evidence.push(observed(
            K::IdentityRaw,
            S::BenchDriver,
            Subject::default(),
            fact.identity_text.clone().map(text),
        ));
        replace(
            &mut row.evidence,
            observed(
                K::PackTrust,
                S::Engine,
                Subject::default(),
                Some(text(device.pack_state.as_str())),
            ),
        );
        row.evidence.push(observed(
            K::ProtectionReadback,
            S::Engine,
            Subject::default(),
            Some(V::Bool(device.protection_readback)),
        ));
        for check in &device.verification {
            let cap = match &check.capability {
                hbs_record::Capability::Base => "base",
                hbs_record::Capability::SafetyEof => "safety_eof",
                hbs_record::Capability::Group(group) => group.as_str(),
            };
            row.evidence.push(observed(
                K::Verification,
                S::Engine,
                named(cap),
                Some(text(check.level.as_str())),
            ));
        }
        let con = session
            .connections
            .iter()
            .find(|c| c.name == device.connection)
            .ok_or_else(|| {
                error(hbs_schema::human_text!(
                    "No deadlines of the device connection",
                    "장비 연결의 기한 없음"
                ))
            })?;
        for (kind, ms) in [
            (K::DeadlineMs, con.request_deadline_ms),
            (K::T1Ms, con.request_deadline_ms.max(hbs_engine::T1_MS)),
            (K::T2Ms, con.request_deadline_ms.max(hbs_engine::T2_MS)),
        ] {
            row.evidence.push(observed(
                kind,
                S::Engine,
                Subject::default(),
                Some(V::Integer(ms.into())),
            ));
        }
        for (kind, ms) in [
            (K::EofDeadlineMs, con.eof_finish_ms),
            (K::LatencyMs, con.latency_bound_ms),
        ] {
            row.evidence.push(requested(
                kind,
                S::DriverDeclaration,
                Subject::default(),
                ms.map(|v| V::Integer(v.into())),
            ));
        }
        for (kind, fact) in [
            (K::InJob, &con.job.in_job),
            (K::KillOnClose, &con.job.kill_on_close),
            (K::Breakaway, &con.job.breakaway),
        ] {
            let mut entry = observed(
                kind,
                S::Engine,
                Subject::default(),
                fact.as_ref().ok().copied().map(V::Bool),
            );
            entry.detail = fact.as_ref().err().cloned();
            row.evidence.push(entry);
        }
        for ep in &fact.endpoints {
            for channel in &ep.channels {
                let role = device
                    .roles
                    .iter()
                    .find(|r| r.endpoint == ep.id.as_str() && r.channels.contains(channel))
                    .map(|r| r.role.as_str().into());
                let mut proof = observed(
                    K::ChannelFact,
                    S::BenchDriver,
                    Subject {
                        endpoint: Some(ep.id.as_str().into()),
                        channel: Some(channel.clone()),
                        ..Default::default()
                    },
                    None,
                );
                proof.origin = Some(Known::Known(hbs_schema::Origin::Acknowledged));
                row.evidence.push(proof);
                report.channels.push(c::BenchChannel {
                    device: device.name.as_str().into(),
                    endpoint: ep.id.as_str().into(),
                    channel: channel.clone(),
                    role,
                    outcome: None,
                    detail: None,
                });
            }
        }
    }
    Ok(())
}
/// Whether an endpoint of a device of type `kind` protects the hardware: it reports a group
/// (`reported`) that the type declares `protects = "hardware"` and the driver declares
/// (`declared`). The group's name means nothing (judgment D-26): a role it does not protect is
/// bound by the software only.
pub(super) fn protects_hardware(
    kind: &hbs_catalog::DeviceType,
    reported: &[hbs_schema::Name],
    declared: &[hbs_schema::Name],
) -> bool {
    reported.iter().any(|group| {
        kind.protects(group) == Some(&hbs_catalog::Protects::Hardware) && declared.contains(group)
    })
}

/// The verbs arming writes on a device of type `kind` (`hbs_engine.md` 17.5): the `setpoint`
/// verbs of each group the type declares protecting (judgment D-26) that the driver declares
/// (`declared`) and an opened role offers (`offered`). Never chosen by a group's name.
pub(super) fn arming_verbs<'k>(
    kind: &'k hbs_catalog::DeviceType,
    declared: &'k [hbs_schema::Name],
    offered: impl Fn(&hbs_schema::Name) -> bool + 'k,
) -> impl Iterator<Item = &'k hbs_catalog::Verb> + 'k {
    kind.verbs.iter().filter(move |verb| {
        verb.effect == hbs_catalog::EffectDecl::Always(hbs_schema::EffectClass::Setpoint)
            && verb.group.as_ref().is_some_and(|group| {
                kind.protects(group).is_some() && declared.contains(group) && offered(group)
            })
    })
}

fn replace(items: &mut Vec<c::BenchEvidence>, entry: c::BenchEvidence) {
    if let Some(old) = items
        .iter_mut()
        .find(|x| x.kind == entry.kind && x.subject == entry.subject)
    {
        *old = entry;
    } else {
        items.push(entry);
    }
}
pub(super) fn arm_preview(
    report: &mut c::BenchObservation,
    preview: hbs_engine::BenchArmPreview,
) -> Result<(), CliError> {
    replace(
        &mut report.evidence,
        observed(
            K::EffectiveOrder,
            S::Engine,
            Subject::default(),
            Some(names(&preview.order)),
        ),
    );
    for (kind, limit) in [
        (K::PauseNs, preview.pause_limit),
        (K::IdleNs, preview.idle_limit),
    ] {
        replace(
            &mut report.evidence,
            observed(
                kind,
                S::Engine,
                Subject::default(),
                Some(V::Integer(limit.0.into())),
            ),
        );
    }
    for device in preview.devices {
        let row = report
            .devices
            .iter_mut()
            .find(|d| d.device == device.device.as_str())
            .ok_or_else(|| {
                error(hbs_schema::human_text!(
                    "A device of the safety plan is not in the observation",
                    "안전 계획 장비가 관찰에 없음"
                ))
            })?;
        row.unreadable_protection = Some(device.unreadable_protection);
        row.unverified_safety = Some(device.unverified_safety);
        replace(
            &mut row.evidence,
            observed(
                K::PlanStored,
                S::Engine,
                Subject::default(),
                Some(V::Bool(device.stored)),
            ),
        );
        let mut entry = observed(K::WorstSafeMs, S::Engine, Subject::default(), None);
        match device.worst_safe_ms {
            Ok(ms) => entry.observed = Some(V::Integer(ms.into())),
            Err(why) => entry.detail = Some(outcome_detail(&why)),
        }
        replace(&mut row.evidence, entry);
    }
    match preview.desired {
        Ok(checks) => {
            replace(
                &mut report.evidence,
                observed(
                    K::HardwareProtection,
                    S::Engine,
                    Subject::default(),
                    Some(V::Integer(checks.len() as i128)),
                ),
            );
            for check in checks {
                let subject = Subject {
                    role: Some(check.role.as_str().into()),
                    member: Some(check.verb.as_str().into()),
                    ..Default::default()
                };
                for (arg, value) in check.requested {
                    replace(
                        &mut report.evidence,
                        requested(
                            K::ProtectionRequest,
                            S::Engine,
                            Subject {
                                name: Some(arg.as_str().into()),
                                ..subject.clone()
                            },
                            Some(domain_value(&value)?),
                        ),
                    );
                }
                replace(
                    &mut report.evidence,
                    requested(
                        K::ReadbackMember,
                        S::Engine,
                        subject,
                        check.readback.as_ref().map(|r| text(r.as_str())),
                    ),
                );
            }
        }
        Err(why) => {
            let mut entry = observed(K::HardwareProtection, S::Engine, Subject::default(), None);
            entry.detail = Some(outcome_detail(&why));
            replace(&mut report.evidence, entry);
        }
    }
    Ok(())
}

pub(super) fn call(
    report: &mut c::BenchObservation,
    parts: &hbs_engine::CallParts,
    reply: Option<&hbs_engine::CallReply>,
) -> Result<(), CliError> {
    use hbs_engine::CallReply;
    use hbs_record::LineOutcome;
    if parts.cause != hbs_engine::CallCause::Arming {
        return Ok(());
    }
    let subject = Subject {
        role: Some(parts.role.as_str().into()),
        member: Some(parts.member.as_str().into()),
        ..Default::default()
    };
    if reply.is_none() {
        report.evidence.retain(|e| {
            !(matches!(e.kind, Known::Known(K::CallValue | K::ArmingCall))
                && e.subject.role == subject.role
                && e.subject.member == subject.member)
        });
    }
    for (arg, value) in &parts.args {
        replace(
            &mut report.evidence,
            requested(
                K::ArmingCall,
                S::Engine,
                Subject {
                    name: Some(arg.as_str().into()),
                    ..subject.clone()
                },
                Some(domain_value(value)?),
            ),
        );
    }
    let mut result = observed(K::CallResult, S::Engine, subject.clone(), None);
    let outcome = match reply {
        // The bench sends no session's call.
        None | Some(CallReply::Session { .. }) => None,
        Some(CallReply::Done { values } | CallReply::Aggregate { values, .. }) => {
            for v in values {
                let mut entry = observed(
                    K::CallValue,
                    S::BenchDriver,
                    Subject {
                        name: Some(v.name.as_str().into()),
                        ..subject.clone()
                    },
                    Some(domain_value(&v.value)?),
                );
                entry.origin = Some(Known::Known(v.origin));
                entry.clock = Some(Known::Known(v.clock));
                replace(&mut report.evidence, entry);
            }
            result.origin = Some(Known::Known(hbs_schema::Origin::Acknowledged));
            Some((LineOutcome::Done, None))
        }
        Some(CallReply::DeviceRejected { detail }) => {
            Some((LineOutcome::DeviceRejected, Some(detail)))
        }
        Some(CallReply::Failed { detail }) => Some((LineOutcome::Failed, Some(detail))),
        Some(CallReply::AdapterRejected { detail }) => {
            Some((LineOutcome::AdapterRejected, Some(detail)))
        }
        Some(CallReply::NotSent { detail }) => Some((LineOutcome::NotSent, Some(detail))),
        Some(CallReply::Unknown { detail, .. }) => Some((LineOutcome::Unknown, Some(detail))),
    };
    if let Some((outcome, detail)) = outcome {
        result.observed = Some(text(outcome.as_str()));
        result.detail = detail.map(outcome_detail);
    }
    replace(&mut report.evidence, result);
    Ok(())
}
pub(crate) fn domain_value(value: &hbs_schema::Value) -> Result<V, CliError> {
    use hbs_schema::Value;
    Ok(match value {
        Value::Quantity(q) => quantity(q),
        Value::Int(n) => V::Integer(*n),
        Value::Bool(b) => V::Bool(*b),
        Value::Word(n) | Value::Role(n) => text(n.as_str()),
        Value::Unit(u) => text(&u.symbol),
        Value::Path(s) | Value::Text(s) => text(s),
        Value::Address(n) => V::Integer((*n).into()),
        Value::Bytes(bytes) => text(bytes.iter().map(|b| format!("{b:02x}")).collect::<String>()),
        // A variant of a `#[non_exhaustive]` value: its spelling is its `Debug` text (ux 3).
        other => return Err(error(crate::text::value_unknown(&format!("{other:?}")))),
    })
}

// Apply host records to the matching device or role/channel, without issuing a new call.
fn apply_recorded_state(report: &mut c::BenchObservation, body: &hbs_record::EventBody) -> bool {
    use c::{BenchPhase, ChannelOutcome};
    use hbs_record::{ArmState, EndState, EventBody};
    match body {
        EventBody::Arm(a) => {
            if report.state != Known::Known(BenchPhase::MakingSafe) {
                match a.state {
                    ArmState::Armed => report.state = Known::Known(BenchPhase::Armed),
                    ArmState::Refused | ArmState::Disarmed => {
                        report.state = Known::Known(BenchPhase::Disarmed)
                    }
                    ArmState::Kept => {}
                }
            }
            report.detail = a.reason.as_ref().map(outcome_detail);
        }
        EventBody::EndState(end) => {
            if let Some(c) = report
                .channels
                .iter_mut()
                .find(|c| c.role.as_deref() == Some(end.role.as_str()) && c.channel == end.channel)
            {
                c.outcome = Some(Known::Known(match end.state {
                    EndState::Confirmed => ChannelOutcome::Confirmed,
                    EndState::Commanded => ChannelOutcome::Commanded,
                    EndState::Failed => ChannelOutcome::Failed,
                    EndState::Unknown => ChannelOutcome::Unknown,
                }));
                c.detail = end.reason.as_ref().map(outcome_detail);
                if let Some(device) = report.devices.iter_mut().find(|d| d.device == c.device) {
                    let subject = Subject {
                        endpoint: Some(c.endpoint.clone()),
                        channel: Some(c.channel.clone()),
                        ..Default::default()
                    };
                    let mut proof = observed(K::ChannelFact, S::HostRecord, subject, None);
                    // The end-state line itself records no origin of a measured value.
                    proof.origin = Some(Known::Known(hbs_schema::Origin::Unknown));
                    replace(&mut device.evidence, proof);
                }
            }
        }
        EventBody::Pause(p) => {
            report.state = Known::Known(if p.action == hbs_record::PauseAction::Resumed {
                BenchPhase::Running
            } else {
                BenchPhase::Paused
            })
        }
        other => {
            let Some(event) = other.connection_event() else {
                return false;
            };
            apply_connection(report, event);
        }
    }
    true
}

/// A recorded change of an adapter connection on its devices' rows and the bench reason.
fn apply_connection(report: &mut c::BenchObservation, event: &hbs_record::ConnectionEvent) {
    let late = event.action.is_late();
    // The late results of this connection so far, in order (ENG-LATE fix round 1): a
    // late close does not hide that the restart came late, and the bench reason says
    // them all.
    let history = late.then(|| {
        let mut history = report
            .devices
            .iter()
            .filter(|dev| dev.connection == event.connection)
            .flat_map(|dev| &dev.evidence)
            .find(|e| e.kind == Known::Known(K::ConnectionFact))
            .and_then(|e| match &e.observed {
                Some(V::List(actions)) => Some(actions.clone()),
                _ => None,
            })
            .unwrap_or_default();
        history.push(event.action.as_str().to_owned());
        history
    });
    for dev in &mut report.devices {
        if dev.connection == event.connection {
            if event.action == hbs_record::ConnectionAction::Restarted {
                dev.identity = Known::Known(c::DeviceIdentity::Unverifiable);
            }
            for kind in [K::DeviceFact, K::ConnectionFact] {
                let mut fact = observed(kind, S::HostRecord, Subject::default(), None);
                // A late result of the ladder: the connection's late results so far and
                // the cause the host gave this one (ENG-LATE).
                if let Some(history) = history.as_ref().filter(|_| kind == K::ConnectionFact) {
                    fact.observed = Some(V::List(history.clone()));
                    fact.detail = event.detail.as_ref().map(cause_text);
                }
                replace(&mut dev.evidence, fact);
            }
            dev.state = Known::Known(match event.action {
                hbs_record::ConnectionAction::Unresponsive => c::DevicePhase::NoResponse,
                hbs_record::ConnectionAction::Lost
                | hbs_record::ConnectionAction::RestartFailed => c::DevicePhase::Unknown,
                hbs_record::ConnectionAction::Restarted => c::DevicePhase::Unverified,
                // The ladder already closed the channels unknown, and a late result
                // never changes that: the device's state stays unknown (ENG-LATE).
                hbs_record::ConnectionAction::RestartedLate
                | hbs_record::ConnectionAction::RestartFailedLate
                | hbs_record::ConnectionAction::EndedLate
                | hbs_record::ConnectionAction::EndFailedLate => c::DevicePhase::Unknown,
            });
        }
    }
    // The bench reason of late results is the connection's late actions joined by `+`,
    // whose words are fixed (`ux.md` 3) and end with the device's state unknown; the
    // cause stays on the connection's evidence above and in the record.
    report.detail = match history {
        Some(history) => Some(history.join(LATE_JOIN)),
        None => event.detail.as_ref().map(outcome_detail),
    };
}

pub(super) fn record(report: &mut c::BenchObservation, body: &hbs_record::EventBody) -> bool {
    use hbs_record::EventBody;
    match body {
        EventBody::Safe(s) => {
            if let Some(detail) = &s.detail {
                recorded_failure(report, &s.role, detail);
            }
        }
        EventBody::Read(r) => {
            if let Some(detail) = &r.detail {
                recorded_failure(report, &r.role, detail);
            }
        }
        EventBody::Arm(a) => {
            if let Some(reason) = &a.reason
                && reason.kind == "arming_deadline"
                && let Some(device) = &reason.text
            {
                first_failure(
                    report,
                    device,
                    &hbs_schema::Detail {
                        kind: "deadline".into(),
                        text: None,
                    },
                    false,
                );
            }
        }
        _ => {}
    }
    let EventBody::SafePlan(plan) = body else {
        return apply_recorded_state(report, body);
    };
    let subject = Subject {
        role: Some(plan.role.as_str().into()),
        ..Default::default()
    };
    replace(
        &mut report.evidence,
        observed(
            K::SafeRevision,
            S::HostRecord,
            subject.clone(),
            Some(V::Integer(plan.revision.into())),
        ),
    );
    let mut outcome = observed(
        K::SafeOutcome,
        S::HostRecord,
        subject.clone(),
        Some(text(plan.outcome.as_str())),
    );
    outcome.detail = plan.detail.as_ref().map(outcome_detail);
    replace(&mut report.evidence, outcome);
    report.evidence.retain(|e| {
        e.subject.role != subject.role
            || !matches!(
                e.kind,
                Known::Known(K::SafeTarget | K::DelayMs | K::GraceMs)
            )
    });
    for entry in &plan.plan {
        let subject = Subject {
            channel: Some(entry.channel.clone()),
            ..subject.clone()
        };
        for (kind, v) in [
            (K::SafeTarget, text(entry.target.as_str())),
            (K::DelayMs, V::Integer(entry.delay_ms.into())),
            (K::GraceMs, V::Integer(entry.grace_ms.into())),
        ] {
            replace(
                &mut report.evidence,
                observed(kind, S::HostRecord, subject.clone(), Some(v)),
            );
        }
    }
    true
}
pub(super) fn final_state(report: &c::BenchObservation) -> c::BenchPhase {
    let mut result = None;
    for ch in report.channels.iter().filter(|ch| ch.role.is_some()) {
        match ch.outcome.as_ref() {
            Some(Known::Known(c::ChannelOutcome::Confirmed)) => {
                result.get_or_insert(c::BenchPhase::SafeConfirmed);
            }
            Some(Known::Known(c::ChannelOutcome::Commanded)) => {
                result = Some(c::BenchPhase::SafeCommanded)
            }
            _ => return c::BenchPhase::SafeUnconfirmed,
        }
    }
    result.unwrap_or(c::BenchPhase::SafeUnconfirmed)
}

/// Judgment D-26 on the bench host: the protection read back and the software-only bound of a
/// role follow the type's declarations, never a group's name (`fixtures/protection_tests.rs`).
#[cfg(test)]
#[path = "../fixtures/protection_tests.rs"]
mod protection_tests;

/// ENG-LATE fix round 1: the late results of the ladder on the bench observation
/// (`fixtures/late_observation_tests.rs`).
#[cfg(test)]
#[path = "../fixtures/late_observation_tests.rs"]
mod late_observation_tests;
