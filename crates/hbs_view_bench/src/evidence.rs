use hbs_schema::{ClockName, Origin};
use hbs_station::{
    BenchDevice, BenchEvidence, EvidenceKind as K, EvidenceSource as S, EvidenceValue as V, Known,
};
use std::borrow::Cow;

fn unknown(lang: hbs_ui::UiLanguage, raw: &str) -> String {
    format!(
        "{} {raw}",
        hbs_schema::language::StatusWord::ValueUnknownToThisVersion.label_with(lang.labels())
    )
}
fn word<T>(
    lang: hbs_ui::UiLanguage,
    value: &Known<T>,
    label: impl Fn(&T) -> &'static str,
) -> Cow<'_, str> {
    match value {
        Known::Known(v) => Cow::Borrowed(label(v)),
        Known::Unrecognized(raw) => Cow::Owned(unknown(lang, raw)),
    }
}
/// The raw marker the value of an evidence kind stands under (`ux.md` 13.1: a table's column
/// head is the marker): the device's reply at open and its identity text are the device's
/// words; what the driver sent at open is shown as sent, its sender not named. `None` for a
/// value the product made or a named place.
fn raw_source(k: &K) -> Option<hbs_schema::language::RawSource> {
    use hbs_schema::language::RawSource;
    match k {
        K::OpenSent => Some(RawSource::Unnamed),
        K::OpenReceived | K::IdentityRaw => Some(RawSource::Device),
        _ => None,
    }
}
fn kind(lang: hbs_ui::UiLanguage, k: &K) -> &'static str {
    match k {
        K::BenchName => lang.label("Bench", "벤치"),
        K::ProfileName => hbs_schema::language::StatusWord::DutProfile.label_with(lang.labels()),
        K::DeclaredIdle => lang.label("Declared idle limit", "선언한 유휴 한계"),
        K::DeclaredPause => lang.label("Declared pause limit", "선언한 일시 정지 한계"),
        K::Unguarded => lang.label("Permitted unguarded operation", "허용한 unguarded 동작"),
        K::RoleType => lang.label("Role type", "역할 타입"),
        K::Feeds => lang.label("Supplied rail", "전원을 공급하는 레일"),
        K::Switches => lang.label("Switched rail", "전환하는 레일"),
        K::SafePosition => lang.label("Safe position", "안전 위치"),
        K::RoleLimit => lang.label("Role limit", "역할 한계"),
        K::FlashRegion => lang.label("Flash region", "플래시 영역"),
        K::ProfileValue => lang.label("DUT value", "DUT 값"),
        K::DeclaredOrder => lang.label("Safety order", "안전 순서"),
        K::Image => lang.label("Image", "이미지"),
        K::Driver => lang.label("Driver", "드라이버"),
        K::PackVersion => lang.label("Pack version", "팩 판"),
        K::OpenEffects => lang.label("Open effects", "열기 효과"),
        K::PackTrust => lang.label("Pack state", "팩 상태"),
        K::Address => lang.label("Address", "주소"),
        K::IdentityField => lang.label("Device identity", "장비 신원"),
        K::Wiring => lang.label("Wiring", "배선"),
        K::OpenSent => lang.label("Sent at open", "열 때 보낸 글"),
        K::OpenReceived => lang.label("Received at open", "열 때 받은 글"),
        K::ControlLine => lang.label("Serial control lines", "시리얼 제어선"),
        K::Groups => lang.label("Capability group", "능력 그룹"),
        K::IdentityRaw => lang.label("Identity reply", "신원 응답"),
        K::ProtectionReadback => lang.label("Protection readback", "보호 되읽기"),
        K::RatingMin => lang.label("Rated minimum", "정격 하한"),
        K::RatingMax => lang.label("Rated maximum", "정격 상한"),
        K::Verification => lang.label("Capability verification", "능력별 검증"),
        K::DeadlineMs => lang.label("Request deadline", "요청 기한"),
        K::T1Ms => "T1",
        K::T2Ms => "T2",
        K::EofDeadlineMs => lang.label("EOF exit deadline", "EOF 종료 기한"),
        K::LatencyMs => lang.label("Maximum safety start delay", "안전 시작 지연 상한"),
        K::InJob => lang.label("Job membership", "Job 소속"),
        K::KillOnClose => lang.label("Kill on job close", "Job 닫기 종료"),
        K::Breakaway => lang.label("Job breakaway", "Job 이탈"),
        K::EffectiveOrder => lang.label("Actual safe sequence", "실제 안전 순서"),
        K::PauseNs => lang.label("Pause limit", "일시 정지 한계"),
        K::IdleNs => lang.label("Idle limit", "유휴 한계"),
        K::PlanStored => lang.label("Save safety plan", "안전 계획 저장"),
        K::WorstSafeMs => lang.label("Worst-case time to safety", "최악의 안전화 시간"),
        K::HardwareProtection => lang.label("Hardware protection", "하드웨어 보호"),
        K::SoftwareOnly => {
            hbs_schema::language::StatusWord::SoftwareLimitOnly.label_with(lang.labels())
        }
        K::ProtectionRequest => lang.label("Protection request", "보호 요청"),
        K::ReadbackMember => lang.label("Protection readback", "보호 되읽기"),
        K::ArmingCall => lang.label("Arm check", "무장 검사"),
        K::CallResult => lang.label("Call outcome", "호출 결과"),
        K::CallValue => lang.label("Observed value", "관찰값"),
        K::SafeRevision => lang.label("Safety plan revision", "안전 계획 판"),
        K::SafeOutcome => lang.label("Safety plan outcome", "안전 계획 결과"),
        K::SafeTarget => lang.label("Safety target", "안전 목표"),
        K::DelayMs => lang.label("Safety delay", "안전 지연"),
        K::GraceMs => lang.label("Safety confirmation deadline", "안전 확인 기한"),
        K::ConnectionFact => lang.label("Connection point", "접속점"),
        K::DeviceFact => lang.label("Device", "장비"),
        K::ChannelFact => lang.label("Channel", "채널"),
        K::FirstExchangeFailure => lang.label("First exchange failed", "첫 교환 실패"),
        K::AdapterVersion => lang.label("Adapter version", "어댑터 판"),
    }
}
fn source(lang: hbs_ui::UiLanguage, s: &S) -> &'static str {
    match s {
        S::ManualSession => {
            hbs_schema::language::StatusWord::ManualSessionLimit.label_with(lang.labels())
        }
        S::BenchFile => hbs_schema::language::StatusWord::BenchFile.label_with(lang.labels()),
        // ADR 0057: a value the bench's local layer wrote.
        S::BenchLocal => {
            hbs_schema::language::StatusWord::BenchLocalLayer.label_with(lang.labels())
        }
        S::Profile => hbs_schema::language::StatusWord::DutProfile.label_with(lang.labels()),
        S::DriverDeclaration => {
            hbs_schema::language::StatusWord::DriverDeclaration.label_with(lang.labels())
        }
        S::Engine => hbs_schema::language::StatusWord::Engine.label_with(lang.labels()),
        S::BenchDriver => hbs_schema::language::StatusWord::BenchDriver.label_with(lang.labels()),
        S::File => hbs_schema::language::StatusWord::File.label_with(lang.labels()),
        S::HostRecord => hbs_schema::language::StatusWord::Record.label_with(lang.labels()),
    }
}
/// The word of ux 3's origin axis (`Origin::word`, the one table). A computed value carries its
/// inputs only in the record's lines (ADR 0059): none travels with an observation of the bench.
fn origin(lang: hbs_ui::UiLanguage, o: &Origin) -> &'static str {
    o.word().label_with(lang.labels())
}
fn clock(lang: hbs_ui::UiLanguage, c: &ClockName) -> &'static str {
    match c {
        ClockName::Engine => hbs_schema::language::StatusWord::Engine.label_with(lang.labels()),
        ClockName::Adapter => lang.label("Adapter", "어댑터"),
        ClockName::Device => lang.label("Device", "장비"),
        ClockName::Virtual => lang.label("Virtual", "가상"),
    }
}

fn pack(lang: hbs_ui::UiLanguage, raw: &str) -> String {
    match raw {
        "product" => lang
            .label("Product location (verified)", "제품 자리(확인됨)")
            .into(),
        "product_unverified" => lang
            .label("Product location (unverified)", "제품 자리(미검증)")
            .into(),
        "not_enabled" => hbs_schema::language::StatusWord::NotPermitted
            .label_with(lang.labels())
            .into(),
        "changed" => hbs_schema::language::StatusWord::ChangedSinceApproval
            .label_with(lang.labels())
            .into(),
        "development" => hbs_schema::language::StatusWord::InDevelopment
            .label_with(lang.labels())
            .into(),
        "enabled" => hbs_schema::language::StatusWord::ExplicitlyPermitted
            .label_with(lang.labels())
            .into(),
        _ => unknown(lang, raw),
    }
}
fn display(lang: hbs_ui::UiLanguage, k: &Known<K>, v: Option<&V>) -> String {
    use Known::Known as Is;
    match (k, v) {
        (Is(K::InJob | K::Breakaway | K::KillOnClose), None) => {
            hbs_schema::language::StatusWord::CannotVerify
                .label_with(lang.labels())
                .into()
        }
        (_, None) => hbs_schema::language::StatusWord::Unknown
            .label_with(lang.labels())
            .into(),
        (Is(K::CallResult | K::SafeOutcome), Some(V::Text(raw))) => {
            hbs_ui::debug_display::manual_outcome_in(lang, raw)
        }
        (Is(K::FirstExchangeFailure), Some(V::Text(raw))) => {
            hbs_station::bench_reason_in(crate::bench_labels(lang), raw)
        }
        // A capability's level in the words the monitor and the run panel use (FU-RUN2).
        (Is(K::Verification), Some(V::Text(v))) => {
            hbs_station::monitor::verification_level_in(crate::model_language(lang), v)
        }
        (Is(K::PackTrust), Some(V::Text(v))) => pack(lang, v),
        (k, Some(V::Bool(b))) => match (k, b) {
            (Is(K::InJob), true) => {
                hbs_schema::language::StatusWord::InJob.label_with(lang.labels())
            }
            (Is(K::InJob), false) => {
                hbs_schema::language::StatusWord::OutsideJob.label_with(lang.labels())
            }
            (Is(K::KillOnClose), true) => {
                hbs_schema::language::StatusWord::TerminateOnClose.label_with(lang.labels())
            }
            (Is(K::KillOnClose), false) => {
                hbs_schema::language::StatusWord::KeepRunningOnClose.label_with(lang.labels())
            }
            (Is(K::Breakaway), true) => {
                hbs_schema::language::StatusWord::BreakawayAllowed.label_with(lang.labels())
            }
            (Is(K::Breakaway), false) => {
                hbs_schema::language::StatusWord::BreakawayProhibited.label_with(lang.labels())
            }
            (Is(K::ProtectionReadback), false) => {
                hbs_schema::language::StatusWord::CannotVerifySetpoint.label_with(lang.labels())
            }
            (Is(K::ProtectionReadback), true) => {
                hbs_schema::language::StatusWord::Declared.label_with(lang.labels())
            }
            (Is(K::PlanStored), true) => {
                hbs_schema::language::StatusWord::Saved.label_with(lang.labels())
            }
            (Is(K::PlanStored), false) => {
                hbs_schema::language::StatusWord::Unsaved.label_with(lang.labels())
            }
            (Is(K::SoftwareOnly), true) => {
                hbs_schema::language::StatusWord::SoftwareLimitOnly.label_with(lang.labels())
            }
            (Is(K::ControlLine), true) => lang.label("On", "켜짐"),
            (Is(K::ControlLine), false) => lang.label("Off", "꺼짐"),
            (_, true) => lang.label("Yes", "예"),
            (_, false) => lang.label("No", "아니요"),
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
        (_, Some(V::List(items))) if items.is_empty() => lang.label("None", "없음").into(),
        (Is(K::EffectiveOrder | K::DeclaredOrder), Some(V::List(items))) => items.join(" → "),
        (_, Some(V::List(items))) => items.join(", "),
        (_, Some(V::Text(v))) => v.clone(),
        (_, Some(V::Unrecognized { kind, raw })) => {
            format!("{} · {}", unknown(lang, kind), raw.get())
        }
    }
}

pub(super) fn describe(
    lang: hbs_ui::UiLanguage,
    device: Option<&BenchDevice>,
    e: &BenchEvidence,
) -> (String, String) {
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
    title.push(word(lang, &e.kind, |v| kind(lang, v)).into_owned());
    if let Known::Known(k) = &e.kind
        && let Some(raw) = raw_source(k)
    {
        title.push(raw.word().label_with(lang.labels()).to_owned());
    }
    if let Some(name) = &e.subject.name {
        title.push(name.clone());
    }
    let mut detail = vec![word(lang, &e.source, |v| source(lang, v)).into_owned()];
    if let Some(profile) = &e.subject.profile {
        detail.push(format!("DUT {profile}"));
    }
    if let Some(path) = &e.subject.path {
        detail.push(path.clone());
    }
    if e.source == Known::Known(S::BenchDriver) {
        detail.push(level(lang, device));
    }
    if let Some(origin_value) = &e.origin {
        detail.push(word(lang, origin_value, |v| origin(lang, v)).into_owned());
    }
    if let Some(clock_value) = &e.clock {
        detail.push(hbs_ui::ui_format!(
            lang,
            "{} clock",
            "시계 {}",
            word(lang, clock_value, |v| clock(lang, v))
        ));
    }
    if let Some(requested) = &e.requested {
        detail.push(hbs_ui::ui_format!(
            lang,
            "Requested {}",
            "요청 {}",
            display(lang, &e.kind, Some(requested))
        ));
    }
    detail.push(hbs_ui::ui_format!(
        lang,
        "Observed {}",
        "관찰 {}",
        display(lang, &e.kind, e.observed.as_ref())
    ));
    if let Some(reason) = &e.unavailable {
        detail.push(
            word(lang, reason, |v| match v {
                hbs_station::EvidenceAbsence::FileMissing => {
                    lang.label("Unavailable (file missing)", "쓸 수 없음(파일 없음)")
                }
                hbs_station::EvidenceAbsence::FileUnreadable => lang.label(
                    "Unavailable (file could not be read)",
                    "쓸 수 없음(파일을 읽지 못함)",
                ),
                // ADR 0057: neither bench layer gives the device an address.
                hbs_station::EvidenceAbsence::NoAddress => no_address_words(lang),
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
                hbs_station::bench_reason_in(crate::bench_labels(lang), raw)
            } else {
                raw.clone()
            },
        );
    }
    (title.join(" · "), detail.join(" · "))
}
/// The level of `device`'s base capability (`base`) as its verification row says it: the
/// evidence is the station's one finder's (FU-RUN2), `알 수 없음` without one.
fn level(lang: hbs_ui::UiLanguage, device: Option<&BenchDevice>) -> String {
    display(
        lang,
        &Known::Known(K::Verification),
        device.and_then(|d| {
            hbs_station::monitor::capability_verification(d, hbs_station::monitor::BASE_CAPABILITY)
        }),
    )
}
/// The lines a device row's tooltip gives of the bench values the engine's observation names
/// for it (ADR 0057; `hbs_view_bench.md` "P2-C"): its address and each identity clue it expects,
/// each line ending with the layer that wrote the value (` · 벤치 파일` / ` · 벤치 로컬 층`, the
/// evidence's source). A device neither layer gives an address has the line `주소 · 쓸 수
/// 없음(주소 없음)` and `true`: its row warns. The engine's source wins over any layer the app
/// read itself.
pub(super) fn value_lines(lang: hbs_ui::UiLanguage, device: &BenchDevice) -> (Vec<String>, bool) {
    let mut lines = Vec::new();
    let mut no_address = false;
    for e in &device.evidence {
        let key = match e.kind {
            Known::Known(K::Address) => lang.label("Address", "주소"),
            Known::Known(K::IdentityField) => lang.label("Expected identity", "기대 신원"),
            _ => continue,
        };
        if e.unavailable == Some(Known::Known(hbs_station::EvidenceAbsence::NoAddress)) {
            no_address = true;
            lines.push(format!("{key} · {}", no_address_words(lang)));
            continue;
        }
        let value = display(lang, &e.kind, e.requested.as_ref());
        let value = match &e.subject.name {
            Some(name) => format!("{name}={value}"),
            None => value,
        };
        lines.push(format!(
            "{key} · {value} · {}",
            word(lang, &e.source, |v| source(lang, v))
        ));
    }
    (lines, no_address)
}

/// `쓸 수 없음(주소 없음)` (ADR 0057, `ux.md` 3).
pub(super) fn no_address_words(lang: hbs_ui::UiLanguage) -> &'static str {
    lang.label("Unavailable (no address)", "쓸 수 없음(주소 없음)")
}

pub(super) fn provenance(
    lang: hbs_ui::UiLanguage,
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
        return lang
            .label(
                "Source unknown · Origin unknown",
                "원천 알 수 없음 · 출처 알 수 없음",
            )
            .into();
    };
    let origin = proof.origin.as_ref().map_or_else(
        || {
            hbs_schema::language::StatusWord::Unknown
                .label_with(lang.labels())
                .into()
        },
        |v| word(lang, v, |v| origin(lang, v)).into_owned(),
    );
    if proof.source == Known::Known(S::BenchDriver) {
        hbs_ui::ui_format!(
            lang,
            "Bench driver · {} · {origin}",
            "벤치 드라이버 · {} · {origin}",
            level(lang, device)
        )
    } else {
        hbs_ui::ui_format!(
            lang,
            "{} · Unknown source · {origin}",
            "{} · 원천 알 수 없음 · {origin}",
            word(lang, &proof.source, |v| source(lang, v))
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
                display(
                    hbs_ui::UiLanguage::Korean,
                    &Known::Known(kind),
                    Some(&V::Text(raw.into()))
                ),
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
            hbs_ui::UiLanguage::Korean,
            None,
            &image(hbs_station::EvidenceAbsence::FileMissing, None),
        );
        let (_, unreadable) = describe(
            hbs_ui::UiLanguage::Korean,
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
        let (_, value) = describe(hbs_ui::UiLanguage::Korean, None, &evidence);
        assert!(value.contains("관찰 확인할 수 없음") && value.contains("EXAMPLE_QUERY_FAILURE"));
        assert_eq!(
            display(
                hbs_ui::UiLanguage::Korean,
                &Known::Known(K::Breakaway),
                Some(&V::Bool(false))
            ),
            "분리 불가"
        );
        assert_eq!(
            display(
                hbs_ui::UiLanguage::Korean,
                &Known::Known(K::Breakaway),
                Some(&V::Bool(true))
            ),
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
        let (_, reading) = describe(hbs_ui::UiLanguage::Korean, None, &e);
        assert_eq!(
            reading,
            "엔진 · 시계 엔진 · 요청 protection_state · 관찰 알 수 없음"
        );
        e.kind = Known::Known(K::ProtectionReadback);
        e.requested = None;
        e.observed = Some(V::Bool(false));
        e.clock = None;
        assert_eq!(
            describe(hbs_ui::UiLanguage::Korean, None, &e).1,
            "엔진 · 관찰 설정값을 확인할 수 없음"
        );
        e.kind = Known::Known(K::SoftwareOnly);
        e.observed = Some(V::Bool(true));
        assert_eq!(
            describe(hbs_ui::UiLanguage::Korean, None, &e),
            (
                "소프트웨어 한계뿐".into(),
                "엔진 · 관찰 소프트웨어 한계뿐".into()
            )
        );
        for (source, expected) in [
            (S::BenchFile, "벤치 파일"),
            (S::BenchLocal, "벤치 로컬 층"),
            (S::Profile, "DUT 프로필"),
            (S::DriverDeclaration, "드라이버 선언"),
            (S::Engine, "엔진"),
            (S::BenchDriver, "벤치 드라이버"),
            (S::File, "파일"),
            (S::HostRecord, "기록"),
        ] {
            e.source = Known::Known(source);
            assert_eq!(
                describe(hbs_ui::UiLanguage::Korean, None, &e)
                    .1
                    .split(" · ")
                    .next(),
                Some(expected)
            );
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
                describe(hbs_ui::UiLanguage::Korean, None, &e).1,
                format!("파일 · 시계 {expected} · 관찰 소프트웨어 한계뿐")
            );
        }
    }
}

#[cfg(test)]
mod levels {
    //! FU-RUN2: the bench panel's capability verification rows and a bench driver's level keep
    //! their words, now that the spelling's word and the finder of the evidence are the station's.
    use super::*;
    use hbs_station::{DeviceIdentity, DevicePhase, EvidenceSubject};
    use hbs_ui::UiLanguage::{English, Korean};

    fn level(capability: &str, observed: Option<V>) -> BenchEvidence {
        BenchEvidence {
            kind: Known::Known(K::Verification),
            source: Known::Known(S::Engine),
            subject: EvidenceSubject {
                name: Some(capability.into()),
                ..Default::default()
            },
            unavailable: None,
            requested: None,
            observed,
            origin: None,
            clock: None,
            detail: None,
        }
    }

    fn device(evidence: Vec<BenchEvidence>) -> BenchDevice {
        BenchDevice {
            device: "relay".into(),
            connection: "bus".into(),
            state: Known::Known(DevicePhase::Connected),
            identity: Known::Known(DeviceIdentity::Matched),
            unreadable_protection: None,
            unverified_safety: None,
            evidence,
        }
    }

    /// A capability verification row says the engine's spelling in the words it had before, in
    /// both languages, by hand: the two spellings the engine writes, one this version does not
    /// know with its raw spelling, nothing observed, and a value that is no spelling. The slips:
    /// a level word changed or swapped, a row in one language only, an unknown spelling shown as
    /// a level or without its spelling, an absent value shown as a level.
    #[test]
    fn a_capability_verification_row_keeps_its_words() {
        let text = |raw: &str| Some(V::Text(raw.into()));
        for (capability, observed, korean, english) in [
            ("base", text("declared"), "선언됨", "Declared"),
            (
                "watchdog",
                text("self_simulated"),
                "자기 시뮬레이션과 일치",
                "Matches own simulation",
            ),
            (
                "base",
                text("EXAMPLE_LEVEL"),
                "이 버전이 모르는 값 EXAMPLE_LEVEL",
                "Value unknown to this version EXAMPLE_LEVEL",
            ),
            ("base", None, "알 수 없음", "Unknown"),
            ("base", Some(V::Integer(2)), "2", "2"),
        ] {
            let e = level(capability, observed);
            let one = device(vec![e.clone()]);
            assert_eq!(
                describe(Korean, Some(&one), &e),
                (
                    format!("relay · 능력별 검증 · {capability}"),
                    format!("엔진 · 관찰 {korean}")
                )
            );
            assert_eq!(
                describe(English, Some(&one), &e),
                (
                    format!("relay · Capability verification · {capability}"),
                    format!("Engine · Observed {english}")
                )
            );
        }
    }

    /// A bench driver's fact names the level of its device's base capability, in both languages,
    /// as before: the device's `base` evidence, not the first verification evidence it carries,
    /// and `알 수 없음` without one; the word is the station's for the evidence the station's
    /// finder gives. The slips: another capability's level taken for `base`, a level made up for a
    /// device without base evidence, the bench panel wording a level its own way.
    #[test]
    fn a_bench_drivers_fact_names_its_devices_base_level() {
        let fact = BenchEvidence {
            kind: Known::Known(K::ChannelFact),
            source: Known::Known(S::BenchDriver),
            subject: EvidenceSubject {
                endpoint: Some("bank".into()),
                channel: Some("1".into()),
                ..Default::default()
            },
            unavailable: None,
            requested: None,
            observed: None,
            origin: Some(Known::Known(Origin::Acknowledged)),
            clock: None,
            detail: None,
        };
        let watchdog = level("watchdog", Some(V::Text("declared".into())));
        let base = level("base", Some(V::Text("self_simulated".into())));
        let both = device(vec![watchdog.clone(), fact.clone(), base]);
        let no_base = device(vec![watchdog, fact.clone()]);
        for (lang, known, unknown, observed) in [
            (
                Korean,
                "벤치 드라이버 · 자기 시뮬레이션과 일치 · 응답 확인",
                "벤치 드라이버 · 알 수 없음 · 응답 확인",
                "관찰 알 수 없음",
            ),
            (
                English,
                "Bench driver · Matches own simulation · Acknowledged",
                "Bench driver · Unknown · Acknowledged",
                "Observed Unknown",
            ),
        ] {
            let at = |d: &BenchDevice| {
                provenance(lang, Some(d), K::ChannelFact, Some("bank"), Some("1"))
            };
            assert_eq!(at(&both), known);
            assert_eq!(at(&no_base), unknown);
            assert_eq!(
                describe(lang, Some(&both), &fact).1,
                format!("{known} · {observed}")
            );
            let Some(V::Text(raw)) = hbs_station::monitor::capability_verification(
                &both,
                hbs_station::monitor::BASE_CAPABILITY,
            ) else {
                panic!("the device's base evidence")
            };
            assert!(known.contains(&hbs_station::monitor::verification_level_in(
                crate::model_language(lang),
                raw
            )));
        }
    }
}
