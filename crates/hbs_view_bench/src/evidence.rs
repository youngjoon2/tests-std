use hbs_schema::{ClockName, Origin};
use hbs_station::{
    BenchDevice, BenchEvidence, EvidenceKind as K, EvidenceSource as S, EvidenceValue as V, Known,
};
use std::borrow::Cow;

fn unknown(raw: &str) -> String {
    format!("이 버전이 모르는 값 {raw}")
}
fn word<T>(value: &Known<T>, label: impl Fn(&T) -> &'static str) -> Cow<'_, str> {
    match value {
        Known::Known(v) => Cow::Borrowed(label(v)),
        Known::Unrecognized(raw) => Cow::Owned(unknown(raw)),
    }
}
fn kind(k: &K) -> &'static str {
    match k {
        K::BenchName => "벤치",
        K::ProfileName => "DUT 프로필",
        K::DeclaredIdle => "선언한 유휴 한계",
        K::DeclaredPause => "선언한 일시 정지 한계",
        K::Unguarded => "허용한 unguarded 동작",
        K::RoleType => "역할 타입",
        K::Feeds => "전원을 공급하는 레일",
        K::Switches => "전환하는 레일",
        K::SafePosition => "안전 위치",
        K::RoleLimit => "역할 한계",
        K::FlashRegion => "플래시 영역",
        K::ProfileValue => "DUT 값",
        K::DeclaredOrder => "안전 순서",
        K::Image => "이미지",
        K::Driver => "드라이버",
        K::PackVersion => "팩 판",
        K::OpenEffects => "열기 효과",
        K::PackTrust => "팩 상태",
        K::Address => "주소",
        K::IdentityField => "장비 신원",
        K::Wiring => "배선",
        K::OpenSent => "열 때 보낸 원문",
        K::OpenReceived => "열 때 받은 원문",
        K::ControlLine => "시리얼 제어선",
        K::Groups => "능력 그룹",
        K::IdentityRaw => "신원 원문",
        K::ProtectionReadback => "보호 되읽기",
        K::RatingMin => "정격 하한",
        K::RatingMax => "정격 상한",
        K::Verification => "능력별 검증",
        K::DeadlineMs => "요청 기한",
        K::T1Ms => "T1",
        K::T2Ms => "T2",
        K::EofDeadlineMs => "EOF 종료 기한",
        K::LatencyMs => "안전 시작 지연 상한",
        K::InJob => "Job 소속",
        K::KillOnClose => "Job 닫기 종료",
        K::Breakaway => "Job 이탈",
        K::EffectiveOrder => "실제 안전 순서",
        K::PauseNs => "일시 정지 한계",
        K::IdleNs => "유휴 한계",
        K::PlanStored => "안전 계획 저장",
        K::WorstSafeMs => "최악의 안전화 시간",
        K::HardwareProtection => "하드웨어 보호",
        K::SoftwareOnly => "소프트웨어 한계뿐",
        K::ProtectionRequest => "보호 요청",
        K::ReadbackMember => "보호 되읽기",
        K::ArmingCall => "무장 검사",
        K::CallResult => "호출 결과",
        K::CallValue => "관찰값",
        K::SafeRevision => "안전 계획 판",
        K::SafeOutcome => "안전 계획 결과",
        K::SafeTarget => "안전 목표",
        K::DelayMs => "안전 지연",
        K::GraceMs => "안전 확인 기한",
        K::ConnectionFact => "접속점",
        K::DeviceFact => "장비",
        K::ChannelFact => "채널",
        K::FirstExchangeFailure => "첫 교환 실패",
        K::AdapterVersion => "어댑터 판",
    }
}
fn source(s: &S) -> &'static str {
    match s {
        S::ManualSession => "수동 세션 한계",
        S::BenchFile => "벤치 파일",
        S::Profile => "DUT 프로필",
        S::DriverDeclaration => "드라이버 선언",
        S::Engine => "엔진",
        S::BenchDriver => "벤치 드라이버",
        S::File => "파일",
        S::HostRecord => "기록",
    }
}
fn origin(o: &Origin) -> &'static str {
    match o {
        Origin::Commanded => "지령",
        Origin::Acknowledged => "응답 확인",
        Origin::CommandedUnconfirmed => "지령(미확인)",
        Origin::SetpointReadback => "설정값 되읽기",
        Origin::Measured => "측정",
        Origin::Unknown => "알 수 없음",
    }
}
fn clock(c: &ClockName) -> &'static str {
    match c {
        ClockName::Engine => "엔진",
        ClockName::Adapter => "어댑터",
        ClockName::Device => "장비",
        ClockName::Virtual => "가상",
    }
}

fn verification(raw: &str) -> String {
    match raw {
        "declared" => "선언됨".into(),
        "self_simulated" => "자기 시뮬레이션과 일치".into(),
        _ => unknown(raw),
    }
}
fn pack(raw: &str) -> String {
    match raw {
        "product" => "제품 자리(확인됨)".into(),
        "product_unverified" => "제품 자리(미검증)".into(),
        "not_enabled" => "허용 안 됨".into(),
        "changed" => "허용 뒤 바뀜".into(),
        "development" => "개발 중".into(),
        "enabled" => "허용 기록".into(),
        _ => unknown(raw),
    }
}
fn display(k: &Known<K>, v: Option<&V>) -> String {
    use Known::Known as Is;
    match (k, v) {
        (Is(K::InJob | K::Breakaway | K::KillOnClose), None) => "확인할 수 없음".into(),
        (_, None) => "알 수 없음".into(),
        (Is(K::CallResult | K::SafeOutcome), Some(V::Text(raw))) => match raw.as_str() {
            "done" => "응답 확인".into(),
            "failed" => "실패".into(),
            "unknown" => "알 수 없음".into(),
            "device_rejected" => "쓸 수 없음(장비 거부)".into(),
            "adapter_rejected" => "쓸 수 없음(드라이버 거부)".into(),
            "not_sent" => "쓸 수 없음(보내지 못함)".into(),
            other => unknown(other),
        },
        (Is(K::FirstExchangeFailure), Some(V::Text(raw))) => hbs_station::bench_reason(raw),
        (Is(K::Verification), Some(V::Text(v))) => verification(v),
        (Is(K::PackTrust), Some(V::Text(v))) => pack(v),
        (k, Some(V::Bool(b))) => match (k, b) {
            (Is(K::InJob), true) => "Job 안",
            (Is(K::InJob), false) => "Job 밖",
            (Is(K::KillOnClose), true) => "닫힐 때 종료",
            (Is(K::KillOnClose), false) => "닫힐 때 종료 안 함",
            (Is(K::Breakaway), true) => "분리 가능",
            (Is(K::Breakaway), false) => "분리 불가",
            (Is(K::ProtectionReadback), false) => "설정값을 확인할 수 없음",
            (Is(K::ProtectionReadback), true) => "선언됨",
            (Is(K::PlanStored), true) => "저장됨",
            (Is(K::PlanStored), false) => "저장 안 됨",
            (Is(K::SoftwareOnly), true) => "소프트웨어 한계뿐",
            (Is(K::ControlLine), true) => "켜짐",
            (Is(K::ControlLine), false) => "꺼짐",
            (_, true) => "예",
            (_, false) => "아니요",
        }
        .into(),
        (
            Is(
                K::EofDeadlineMs
                | K::DeadlineMs
                | K::LatencyMs
                | K::WorstSafeMs
                | K::T1Ms
                | K::T2Ms
                | K::DelayMs
                | K::GraceMs,
            ),
            Some(V::Integer(n)),
        ) => format!("{n} ms"),
        (Is(K::IdleNs | K::PauseNs), Some(V::Integer(n))) => format!("{n} ns"),
        (_, Some(V::Integer(n))) => n.to_string(),
        (_, Some(V::Quantity { value, unit })) => format!("{value} {unit}"),
        (_, Some(V::Range { first, last })) => format!("0x{first:X}..0x{last:X}"),
        (_, Some(V::List(items))) if items.is_empty() => "없음".into(),
        (Is(K::EffectiveOrder | K::DeclaredOrder), Some(V::List(items))) => items.join(" → "),
        (_, Some(V::List(items))) => items.join(", "),
        (_, Some(V::Text(v))) => v.clone(),
        (_, Some(V::Unrecognized { kind, raw })) => format!("{} · {}", unknown(kind), raw.get()),
    }
}

pub(super) fn describe(device: Option<&BenchDevice>, e: &BenchEvidence) -> (String, String) {
    let mut title = vec![];
    if let Some(device) = device {
        title.push(device.device.clone());
    }
    for v in [
        &e.subject.role,
        &e.subject.endpoint,
        &e.subject.channel,
        &e.subject.member,
    ]
    .into_iter()
    .flatten()
    {
        title.push(v.clone());
    }
    title.push(word(&e.kind, kind).into_owned());
    if let Some(name) = &e.subject.name {
        title.push(name.clone());
    }
    let mut detail = vec![word(&e.source, source).into_owned()];
    if let Some(profile) = &e.subject.profile {
        detail.push(format!("DUT {profile}"));
    }
    if let Some(path) = &e.subject.path {
        detail.push(path.clone());
    }
    if e.source == Known::Known(S::BenchDriver) {
        detail.push(level(device, "base"));
    }
    if let Some(origin_value) = &e.origin {
        detail.push(word(origin_value, origin).into_owned());
    }
    if let Some(clock_value) = &e.clock {
        detail.push(format!("시계 {}", word(clock_value, clock)));
    }
    if let Some(requested) = &e.requested {
        detail.push(format!("요청 {}", display(&e.kind, Some(requested))));
    }
    detail.push(format!("관찰 {}", display(&e.kind, e.observed.as_ref())));
    if let Some(reason) = &e.unavailable {
        detail.push(
            word(reason, |v| match v {
                hbs_station::EvidenceAbsence::FileMissing => "쓸 수 없음(파일 없음)",
                hbs_station::EvidenceAbsence::FileUnreadable => "쓸 수 없음(파일을 읽지 못함)",
            })
            .into_owned(),
        );
    }
    if let Some(raw) = &e.detail {
        detail.push(
            if matches!(
                e.kind,
                Known::Known(
                    K::CallResult | K::SafeOutcome | K::WorstSafeMs | K::HardwareProtection
                )
            ) {
                hbs_station::bench_reason(raw)
            } else {
                raw.clone()
            },
        );
    }
    (title.join(" · "), detail.join(" · "))
}
fn level(device: Option<&BenchDevice>, cap: &str) -> String {
    device
        .and_then(|d| {
            d.evidence.iter().find(|e| {
                e.kind == Known::Known(K::Verification) && e.subject.name.as_deref() == Some(cap)
            })
        })
        .map_or_else(
            || "알 수 없음".into(),
            |e| display(&e.kind, e.observed.as_ref()),
        )
}
pub(super) fn provenance(
    device: Option<&BenchDevice>,
    kind: K,
    endpoint: Option<&str>,
    channel: Option<&str>,
) -> String {
    let proof = device.and_then(|d| {
        d.evidence.iter().find(|e| {
            e.kind == Known::Known(kind)
                && e.subject.endpoint.as_deref() == endpoint
                && e.subject.channel.as_deref() == channel
        })
    });
    let Some(proof) = proof else {
        return "원천 알 수 없음 · 출처 알 수 없음".into();
    };
    let origin = proof
        .origin
        .as_ref()
        .map_or_else(|| "알 수 없음".into(), |v| word(v, origin).into_owned());
    if proof.source == Known::Known(S::BenchDriver) {
        format!("벤치 드라이버 · {} · {origin}", level(device, "base"))
    } else {
        format!(
            "{} · 원천 알 수 없음 · {origin}",
            word(&proof.source, source)
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn each_approval_fact_uses_its_own_status_axis_and_unknown_values_keep_the_raw_word() {
        for (kind, raw, expect) in [
            (K::Verification, "self_simulated", "자기 시뮬레이션과 일치"),
            (
                K::Verification,
                "EXAMPLE_LEVEL",
                "이 버전이 모르는 값 EXAMPLE_LEVEL",
            ),
            (K::PackTrust, "development", "개발 중"),
            (K::PackTrust, "changed", "허용 뒤 바뀜"),
            (
                K::SafeOutcome,
                "EXAMPLE_OUTCOME",
                "이 버전이 모르는 값 EXAMPLE_OUTCOME",
            ),
        ] {
            assert_eq!(
                display(&Known::Known(kind), Some(&V::Text(raw.into()))),
                expect
            );
        }
        let evidence = BenchEvidence {
            unavailable: None,
            kind: Known::Known(K::Breakaway),
            source: Known::Known(S::Engine),
            subject: Default::default(),
            requested: None,
            observed: None,
            origin: None,
            clock: None,
            detail: Some("EXAMPLE_QUERY_FAILURE".into()),
        };
        let image = |reason, detail| BenchEvidence {
            kind: Known::Known(K::Image),
            unavailable: Some(Known::Known(reason)),
            detail,
            ..evidence.clone()
        };
        let (_, missing) = describe(
            None,
            &image(hbs_station::EvidenceAbsence::FileMissing, None),
        );
        let (_, unreadable) = describe(
            None,
            &image(
                hbs_station::EvidenceAbsence::FileUnreadable,
                Some("file_missing".into()),
            ),
        );
        assert!(missing.contains("쓸 수 없음(파일 없음)"));
        assert!(
            unreadable.contains("쓸 수 없음(파일을 읽지 못함)")
                && unreadable.ends_with("file_missing")
                && !unreadable.contains("파일 없음")
        );
        let (_, value) = describe(None, &evidence);
        assert!(value.contains("관찰 확인할 수 없음") && value.contains("EXAMPLE_QUERY_FAILURE"));
        assert_eq!(
            display(&Known::Known(K::Breakaway), Some(&V::Bool(false))),
            "분리 불가"
        );
        assert_eq!(
            display(&Known::Known(K::Breakaway), Some(&V::Bool(true))),
            "분리 가능"
        );
    }
}

#[cfg(test)]
mod vocabulary {
    use super::*;
    #[test]
    fn an_unread_value_a_missing_request_and_an_unreadable_driver_remain_distinct() {
        let mut e = BenchEvidence {
            kind: Known::Known(K::ReadbackMember),
            source: Known::Known(S::Engine),
            subject: Default::default(),
            requested: Some(V::Text("protection_state".into())),
            observed: None,
            origin: None,
            clock: Some(Known::Known(ClockName::Engine)),
            unavailable: None,
            detail: None,
        };
        let (_, reading) = describe(None, &e);
        assert_eq!(
            reading,
            "엔진 · 시계 엔진 · 요청 protection_state · 관찰 알 수 없음"
        );
        e.kind = Known::Known(K::ProtectionReadback);
        e.requested = None;
        e.observed = Some(V::Bool(false));
        e.clock = None;
        assert_eq!(describe(None, &e).1, "엔진 · 관찰 설정값을 확인할 수 없음");
        e.kind = Known::Known(K::SoftwareOnly);
        e.observed = Some(V::Bool(true));
        assert_eq!(
            describe(None, &e),
            (
                "소프트웨어 한계뿐".into(),
                "엔진 · 관찰 소프트웨어 한계뿐".into()
            )
        );
        for (source, expected) in [
            (S::BenchFile, "벤치 파일"),
            (S::Profile, "DUT 프로필"),
            (S::DriverDeclaration, "드라이버 선언"),
            (S::Engine, "엔진"),
            (S::BenchDriver, "벤치 드라이버"),
            (S::File, "파일"),
            (S::HostRecord, "기록"),
        ] {
            e.source = Known::Known(source);
            assert_eq!(describe(None, &e).1.split(" · ").next(), Some(expected));
        }
        for (clock, expected) in [
            (ClockName::Engine, "엔진"),
            (ClockName::Adapter, "어댑터"),
            (ClockName::Device, "장비"),
            (ClockName::Virtual, "가상"),
        ] {
            e.source = Known::Known(S::File);
            e.clock = Some(Known::Known(clock));
            assert_eq!(
                describe(None, &e).1,
                format!("파일 · 시계 {expected} · 관찰 소프트웨어 한계뿐")
            );
        }
    }
}
