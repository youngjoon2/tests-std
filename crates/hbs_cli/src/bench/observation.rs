//! Separate the declarations read from disk from observations made by this engine session.
use super::{error, selection::Selection};
use crate::{CliError, Install};
use hbs_bench::DutValue;
use hbs_wire::{Known, control as c};

fn evidence(
    label: impl Into<String>,
    origin: impl Into<String>,
    requested: Option<String>,
    observed: Option<String>,
) -> c::BenchEvidence {
    c::BenchEvidence {
        label: label.into(),
        origin: origin.into(),
        requested,
        observed,
        detail: None,
    }
}
pub(super) fn preflight(
    selection: &Selection,
    install: &Install,
    session: u64,
) -> Result<c::BenchObservation, CliError> {
    selection.validate(install)?;
    let dut = &selection.dut;
    let mut items = vec![
        evidence(
            "벤치",
            "벤치 파일",
            Some(selection.bench.name.as_str().into()),
            None,
        ),
        evidence(
            "DUT 프로필",
            "DUT 파일",
            Some(dut.name.as_str().into()),
            None,
        ),
    ];
    let source = |path: &str| format!("DUT {}", dut.source_of(path).unwrap_or(&dut.name).as_str());
    for (label, key, limit) in [
        ("선언한 유휴 한계", "idle_limit", &dut.idle_limit),
        ("선언한 일시 정지 한계", "pause_limit", &dut.pause_limit),
    ] {
        items.push(evidence(
            label,
            source(key),
            limit
                .as_ref()
                .map(|q| format!("{} {}", q.value, q.unit.symbol)),
            None,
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
        .collect::<Vec<_>>();
    items.push(evidence(
        "허용한 unguarded 동작",
        source("allow_unguarded"),
        Some(if unguarded.is_empty() {
            "없음".into()
        } else {
            unguarded.join(", ")
        }),
        None,
    ));
    for role in &dut.roles {
        let label = role.name.as_str();
        let origin = source(&format!("role.{label}"));
        for (name, value) in [
            ("타입", Some(role.type_name.as_str())),
            (
                "전원을 공급하는 레일",
                role.feeds.as_ref().map(hbs_schema::Name::as_str),
            ),
            (
                "전환하는 레일",
                role.switches.as_ref().map(hbs_schema::Name::as_str),
            ),
            ("안전 위치", role.safe.as_ref().map(|p| p.value.as_str())),
        ] {
            items.push(evidence(
                format!("역할 {label} · {name}"),
                origin.clone(),
                value.map(str::to_owned),
                None,
            ));
        }
        for bound in &role.limits {
            items.push(evidence(
                format!("역할 {label} · 한계 {}", bound.kind.as_str()),
                origin.clone(),
                Some(bound.limit.as_str().into()),
                None,
            ));
        }
        for region in &role.flash_regions {
            items.push(evidence(
                format!("역할 {label} · 영역"),
                origin.clone(),
                Some(format!("0x{:X}..0x{:X}", region.first, region.last)),
                None,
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
        let inherited = dut.source_of(&layer).unwrap_or(&dut.name);
        let value = match value {
            DutValue::Quantity(q) => format!("{} {}", q.value, q.unit.symbol),
            DutValue::Int(i) => i.to_string(),
            DutValue::Bool(b) => b.to_string(),
            DutValue::Text(s) => s,
            DutValue::Image(_) => continue,
            DutValue::Missing | DutValue::NotAValue => {
                return Err(error("해석한 DUT 값의 원천 없음"));
            }
        };
        items.push(evidence(
            path,
            format!("DUT {}", inherited.as_str()),
            Some(value),
            None,
        ));
    }
    if let Some(order) = &dut.safe_order {
        items.push(evidence(
            "안전 순서",
            dut.source_of("safe_order").unwrap_or(&dut.name).as_str(),
            Some(
                order
                    .iter()
                    .map(|n| n.as_str())
                    .collect::<Vec<_>>()
                    .join(" → "),
            ),
            None,
        ));
    }
    for image in &dut.images {
        let source = dut.source_of("image").unwrap_or(&dut.name).as_str();
        let layer = &selection
            .chain
            .files
            .iter()
            .find(|input| hbs_files::profile_name_of(&input.path).is_ok_and(|name| name == source))
            .ok_or_else(|| error(format!("이미지를 선언한 프로필 {source} 없음")))?
            .path;
        let state = crate::loader::image_state(layer, image);
        let (observed, detail) = match state {
            hbs_plan::ImageState::Present { digest, .. } => (Some(digest.as_str().into()), None),
            hbs_plan::ImageState::Missing => (None, Some("파일 없음".into())),
            hbs_plan::ImageState::Unreadable { detail } => (None, Some(detail)),
        };
        let mut item = evidence(
            format!("이미지 {}", image.name.as_str()),
            image.path.value.clone(),
            image.sha256.as_ref().map(|d| d.as_str().into()),
            observed,
        );
        item.detail = detail;
        items.push(item);
    }
    let mut devices = Vec::new();
    let wires = hbs_bench::wires_for(&selection.bench, &dut.name);
    for d in &selection.bench.devices {
        let mut facts = vec![evidence(
            "드라이버",
            "벤치 파일",
            Some(d.driver.value.as_str().into()),
            None,
        )];
        let mut effects = evidence("열기 효과", "드라이버 선언", None, None);
        match super::BenchDriver::select(
            d,
            &selection.registry.drivers,
            &selection.registry.packs,
            &selection.registry.snapshot.registry,
            install,
        ) {
            Ok(driver) => {
                effects.requested = Some(driver.open_effects());
                facts.push(observed("팩", "엔진", driver.state.as_str()));
            }
            Err(e) => effects.detail = Some(crate::text::bench_error(&e)),
        }
        facts.push(effects);
        facts.push(evidence(
            "주소",
            "벤치 파일",
            Some(format!(
                "{}:{}",
                d.address.value.transport.as_str(),
                d.address.value.rest
            )),
            None,
        ));
        for (key, value) in &d.expect {
            facts.push(evidence(
                format!("신원 {}", key.as_str()),
                "벤치 파일",
                Some(value.clone()),
                None,
            ));
        }
        for w in wires.iter().filter(|w| w.target.value.device == d.name) {
            let raw = std::iter::once(d.name.as_str())
                .chain(w.target.value.rest.iter().map(String::as_str))
                .collect::<Vec<_>>()
                .join(".");
            facts.push(evidence(
                format!("배선 {}", w.role.as_str()),
                "벤치 파일",
                Some(raw),
                None,
            ));
        }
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

fn observed(label: impl Into<String>, origin: &str, value: impl Into<String>) -> c::BenchEvidence {
    evidence(label, origin, None, Some(value.into()))
}
fn outcome_detail(detail: &hbs_schema::Detail) -> String {
    match &detail.text {
        Some(text) => format!("{} · {}", detail.kind, text),
        None => detail.kind.clone(),
    }
}
pub(super) fn opened(
    report: &mut c::BenchObservation,
    bound: &super::execute::Bound,
    facts: &[hbs_link::reply::DeviceFacts],
) -> Result<(), CliError> {
    let session = &bound.session;
    report.fingerprint = Some(session.fingerprint.hex().into());
    for (device, fact) in session.devices.iter().zip(facts) {
        let row = report
            .devices
            .iter_mut()
            .find(|row| row.device == device.name.as_str())
            .ok_or_else(|| error("열린 장비의 선언 없음"))?;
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
        if let hbs_bench::ReportedIdentity::Fields(fields) = &fact.reported {
            for (key, value) in fields {
                if let Some(entry) = row
                    .evidence
                    .iter_mut()
                    .find(|e| e.label == format!("신원 {key}"))
                {
                    entry.observed = Some(value.clone());
                    entry.origin = "벤치 파일 · 장비 응답".into();
                } else {
                    row.evidence
                        .push(observed(format!("신원 {key}"), "장비 응답", value));
                }
            }
        }
        row.evidence.push(observed(
            "열 때 보낸 원문",
            "드라이버",
            fact.sent.join(" · "),
        ));
        row.evidence.push(evidence(
            "열 때 받은 원문",
            "드라이버",
            None,
            fact.received.as_ref().map(|lines| lines.join(" · ")),
        ));
        for (line, value) in [
            ("CTS", fact.control_lines.as_ref().map(|v| v.cts)),
            ("DSR", fact.control_lines.as_ref().map(|v| v.dsr)),
            ("RI", fact.control_lines.as_ref().map(|v| v.ring)),
            ("DCD", fact.control_lines.as_ref().map(|v| v.carrier)),
        ] {
            row.evidence.push(evidence(
                line,
                "드라이버",
                None,
                value.map(|v| v.to_string()),
            ));
        }
        let names = |items: &[hbs_schema::Name]| {
            items
                .iter()
                .map(|n| n.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        };
        for ep in &fact.endpoints {
            row.evidence.push(evidence(
                format!("능력 그룹 · {}", ep.id.as_str()),
                "드라이버 선언 · 장비 응답",
                Some(names(&device.declared_groups)),
                Some(names(&ep.groups)),
            ));
        }
        row.evidence.push(evidence(
            "신원 원문",
            "장비 응답",
            None,
            fact.identity_text.clone(),
        ));
        replace(
            &mut row.evidence,
            observed("팩", "엔진", device.pack_state.as_str()),
        );
        row.evidence.push(observed(
            "보호 되읽기 제공",
            "선언과 열기 응답",
            device.protection_readback.to_string(),
        ));
        for ep in &fact.endpoints {
            for rating in &ep.ratings {
                let fmt = |q: &hbs_schema::Quantity| format!("{} {}", q.value, q.unit.symbol);
                row.evidence.push(evidence(
                    format!("정격 {} 하한 · {}", rating.kind.as_str(), ep.id.as_str()),
                    "장비 응답",
                    None,
                    rating.min.as_ref().map(fmt),
                ));
                row.evidence.push(observed(
                    format!("정격 {} 상한 · {}", rating.kind.as_str(), ep.id.as_str()),
                    "장비 응답",
                    fmt(&rating.max),
                ));
            }
        }
        for check in &device.verification {
            let cap = match &check.capability {
                hbs_record::Capability::Base => "base",
                hbs_record::Capability::SafetyEof => "safety_eof",
                hbs_record::Capability::Group(group) => group.as_str(),
            };
            row.evidence.push(observed(
                format!("검증 {cap}"),
                "엔진",
                check.level.as_str(),
            ));
        }
        let con = session
            .connections
            .iter()
            .find(|c| c.name == device.connection)
            .ok_or_else(|| error("장비 연결의 기한 없음"))?;
        for (label, ms) in [
            ("요청 기한", con.request_deadline_ms),
            ("T1", con.request_deadline_ms.max(hbs_engine::T1_MS)),
            ("T2", con.request_deadline_ms.max(hbs_engine::T2_MS)),
        ] {
            row.evidence
                .push(observed(label, "엔진", format!("{ms} ms")));
        }
        for (name, ms) in [
            ("EOF 종료 기한", con.eof_finish_ms),
            ("안전 시작 지연 상한", con.latency_bound_ms),
        ] {
            row.evidence.push(evidence(
                name,
                "드라이버 선언",
                ms.map(|v| format!("{v} ms")),
                None,
            ));
        }
        for (name, fact) in [
            ("Job 소속", &con.job.in_job),
            ("Job 닫기 종료", &con.job.kill_on_close),
            ("Job 이탈", &con.job.breakaway),
        ] {
            let mut ev = evidence(
                name,
                "엔진",
                None,
                fact.as_ref().ok().map(|v| v.to_string()),
            );
            ev.detail = fact.as_ref().err().cloned();
            row.evidence.push(ev);
        }
        for ep in &fact.endpoints {
            for channel in &ep.channels {
                let role = device
                    .roles
                    .iter()
                    .find(|r| r.endpoint == ep.id.as_str() && r.channels.contains(channel))
                    .map(|r| r.role.as_str().into());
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
fn replace(items: &mut Vec<c::BenchEvidence>, entry: c::BenchEvidence) {
    if let Some(old) = items
        .iter_mut()
        .find(|x| x.label == entry.label && x.origin == entry.origin)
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
    let names = |seq: &[hbs_schema::Name]| {
        seq.iter()
            .map(|n| n.as_str())
            .collect::<Vec<_>>()
            .join(" → ")
    };
    replace(
        &mut report.evidence,
        observed("실제 안전 순서", "엔진", names(&preview.order)),
    );
    for (label, time) in [
        ("일시 정지 한계", preview.pause_limit),
        ("유휴 한계", preview.idle_limit),
    ] {
        replace(
            &mut report.evidence,
            observed(label, "엔진", format!("{} ns", time.0)),
        );
    }
    for device in preview.devices {
        let row = report
            .devices
            .iter_mut()
            .find(|d| d.device == device.device.as_str())
            .ok_or_else(|| error("안전 계획 장비가 관찰에 없음"))?;
        row.unreadable_protection = Some(device.unreadable_protection);
        row.unverified_safety = Some(device.unverified_safety);
        replace(
            &mut row.evidence,
            observed("안전 계획 저장", "엔진", device.stored.to_string()),
        );
        let mut item = evidence("최악의 안전화 시간", "엔진", None, None);
        match device.worst_safe_ms {
            Ok(ms) => item.observed = Some(format!("{ms} ms")),
            Err(why) => item.detail = Some(outcome_detail(&why)),
        }
        replace(&mut row.evidence, item);
    }
    match preview.desired {
        Ok(checks) if checks.is_empty() => replace(
            &mut report.evidence,
            observed("하드웨어 보호", "엔진", "적용할 선언 없음"),
        ),
        Ok(checks) => {
            for check in checks {
                let values = check
                    .requested
                    .iter()
                    .map(|(name, val)| format!("{}={}", name.as_str(), value_text(val)))
                    .collect::<Vec<_>>()
                    .join(", ");
                let mut item = evidence(
                    format!("보호 {}.{}", check.role.as_str(), check.verb.as_str()),
                    "엔진",
                    Some(values),
                    None,
                );
                item.detail = Some(check.readback.map_or_else(
                    || "설정값을 확인할 수 없음".into(),
                    |r| format!("되읽기 {}", r.as_str()),
                ));
                replace(&mut report.evidence, item);
            }
        }
        Err(why) => {
            let mut item = evidence("하드웨어 보호", "엔진", None, None);
            item.detail = Some(outcome_detail(&why));
            replace(&mut report.evidence, item);
        }
    }
    Ok(())
}
pub(super) fn call(
    report: &mut c::BenchObservation,
    parts: &hbs_engine::CallParts,
    reply: Option<&hbs_engine::CallReply>,
) {
    if parts.cause != hbs_engine::CallCause::Arming {
        return;
    }
    let label = format!("{}.{}", parts.role.as_str(), parts.member.as_str());
    let requested = (parts.kind == hbs_engine::CallKind::Verb).then(|| {
        parts
            .args
            .iter()
            .map(|(name, value)| format!("{}={}", name.as_str(), value_text(value)))
            .collect::<Vec<_>>()
            .join(", ")
    });
    let mut item = evidence(label, "무장 검사", requested, None);
    if let Some(answer) = reply {
        match answer {
            hbs_engine::CallReply::Done { values } if !values.is_empty() => {
                item.observed = Some(
                    values
                        .iter()
                        .map(|v| {
                            format!(
                                "{}={} · {} · {}",
                                v.name.as_str(),
                                value_text(&v.value),
                                v.origin.as_str(),
                                v.clock.as_str()
                            )
                        })
                        .collect::<Vec<_>>()
                        .join(", "),
                );
            }
            hbs_engine::CallReply::Done { .. } => item.detail = Some("응답 확인".into()),
            hbs_engine::CallReply::DeviceRejected { detail }
            | hbs_engine::CallReply::Failed { detail }
            | hbs_engine::CallReply::AdapterRejected { detail }
            | hbs_engine::CallReply::NotSent { detail }
            | hbs_engine::CallReply::Unknown { detail, .. } => {
                item.detail = Some(outcome_detail(detail))
            }
        }
    }
    replace(&mut report.evidence, item);
}
fn value_text(value: &hbs_schema::Value) -> String {
    use hbs_schema::Value;
    match value {
        Value::Quantity(q) => format!("{} {}", q.value, q.unit.symbol),
        Value::Int(i) => i.to_string(),
        Value::Bool(b) => b.to_string(),
        Value::Word(w) => w.as_str().into(),
        Value::Text(t) => t.clone(),
        other => format!("{other:?}"),
    }
}
// Apply host records to the matching device or role/channel, without issuing a new call.
fn apply_recorded_state(report: &mut c::BenchObservation, body: &hbs_record::EventBody) -> bool {
    use c::{BenchPhase, ChannelOutcome, DeviceIdentity, DevicePhase};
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
            for dev in &mut report.devices {
                if dev.connection == event.connection {
                    if event.action == hbs_record::ConnectionAction::Restarted {
                        dev.identity = Known::Known(DeviceIdentity::Unverifiable);
                    }
                    dev.state = Known::Known(match event.action {
                        hbs_record::ConnectionAction::Unresponsive => DevicePhase::NoResponse,
                        hbs_record::ConnectionAction::Lost
                        | hbs_record::ConnectionAction::RestartFailed => DevicePhase::Unknown,
                        hbs_record::ConnectionAction::Restarted => DevicePhase::Unverified,
                    });
                }
            }
            report.detail = event.detail.as_ref().map(outcome_detail);
        }
    }
    true
}

pub(super) fn record(report: &mut c::BenchObservation, body: &hbs_record::EventBody) -> bool {
    use hbs_record::EventBody;
    let EventBody::SafePlan(plan) = body else {
        return apply_recorded_state(report, body);
    };
    let item = observed(
        format!("안전 계획 {}", plan.role.as_str()),
        "엔진",
        format!(
            "{} · {} · {}",
            plan.revision,
            plan.outcome.as_str(),
            plan.plan
                .iter()
                .map(|e| format!(
                    "{} {} +{} ms · {} ms",
                    e.channel,
                    e.target.as_str(),
                    e.delay_ms,
                    e.grace_ms
                ))
                .collect::<Vec<_>>()
                .join(", ")
        ),
    );
    replace(&mut report.evidence, item);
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
