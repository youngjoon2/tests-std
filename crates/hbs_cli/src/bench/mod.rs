//! Equipment sessions share the same descriptor, opening checks and machine lock.
use crate::{CliError, Install};
use hbs_machine_store::read::StoreRoot;
use std::io::Write;
mod bus_open;
mod connection;
mod discovery;
mod drive;
mod interactive;
pub(crate) mod layers;
pub(crate) use connection::device_key;
mod manual;
mod manual_scope;
mod observation;
mod selection;
pub(crate) mod service;
/// A recorded value as the control protocol carries it; the monitor's projection shares it
/// (`crate::monitor`, FX-SIMMON).
pub(crate) use observation::domain_value;
pub(crate) use selection::digest as input_digest;
pub(crate) use selection::pin as verify_input;

mod execute;
#[cfg(test)]
#[path = "../../tests/bench_run/reap.rs"]
mod reap;
mod recovery;
#[cfg(test)]
#[path = "../../tests/gate/rehearsal.rs"]
mod rehearsal;
mod target;
use connection::{BenchDriver, DriverHost};
pub(crate) use execute::{BenchPlan, execute};
pub(crate) use recovery::safe;

/// The words of `error` in both languages: what a host refusal built of another error carries,
/// so that the console and the control reply each show their own language.
pub(super) fn localized(error: &CliError) -> hbs_schema::language::LocalizedText {
    hbs_schema::language::LocalizedText::render(|lang| crate::text::bench_error_in(lang, error))
}

pub(super) fn error(detail: hbs_schema::language::LocalizedText) -> CliError {
    CliError::MachineHost {
        control: None,
        detail,
    }
}

/// Keep the CLI diagnostic and the control protocol's reason in their own domains.
pub(super) fn reported(
    kind: hbs_wire::control::ErrorKind,
    raw: impl Into<String>,
    display: hbs_schema::language::LocalizedText,
) -> CliError {
    CliError::MachineHost {
        detail: display,
        control: Some((kind, raw.into())),
    }
}

pub(super) fn invalid(
    token: &'static str,
    display: hbs_schema::language::LocalizedText,
) -> CliError {
    reported(hbs_wire::control::ErrorKind::InvalidRequest, token, display)
}

/// A write to the console or the diagnostics output failed: the system's words after their
/// marker (`ux.md` 13.1).
pub(super) fn not_written(e: &std::io::Error) -> CliError {
    error(hbs_schema::human_text!(
        |lang| "Could not write output · {}",
        "출력에 쓰지 못함 · {}",
        crate::presentation::os_error_in(lang, e)
    ))
}

/// A worker thread could not be started: the system's words after their marker.
pub(super) fn no_worker(e: &std::io::Error) -> CliError {
    error(hbs_schema::human_text!(
        |lang| "Could not start a worker · {}",
        "작업자를 시작하지 못함 · {}",
        crate::presentation::os_error_in(lang, e)
    ))
}

/// The system clock reads a time before the Unix epoch: an approval's time cannot be stamped.
pub(super) fn clock_before_epoch() -> CliError {
    error(hbs_schema::human_text!(
        "The system clock is before 1970-01-01 00:00:00 UTC",
        "시스템 시계가 1970-01-01 00:00:00 UTC보다 앞섬"
    ))
}

fn line(out: &mut dyn Write, text: impl std::fmt::Display) -> Result<(), CliError> {
    writeln!(out, "{text}").map_err(|e| CliError::Output {
        detail: e.to_string(),
        code: hbs_record::ExitCode::Errored,
    })
}

fn before_lock(root: &StoreRoot, err: &mut dyn Write) -> Result<(), CliError> {
    use hbs_machine_store::write::{IntentKind, MachineStore};
    let store =
        MachineStore::open_writer(root.clone()).map_err(|e| CliError::Machine(Box::new(e)))?;
    let survivors = store
        .survivors()
        .map_err(|e| CliError::Machine(Box::new(e)))?;
    let bus_opens = store
        .bus_opens()
        .map_err(|e| CliError::Machine(Box::new(e)))?;
    let mut suggest_safe = !bus_opens.is_empty();
    for intent in bus_opens {
        line(
            err,
            crate::console_format!(
                "{} {} · bus_on · Safety unconfirmed · session {}",
                "{} {} · bus_on · 안전 미확인 · 세션 {}",
                intent.bench.as_str(),
                intent.device.as_str(),
                intent.owner.session
            ),
        )?;
    }
    for entry in survivors {
        let key = &entry.channel;
        let state = match entry.intent {
            IntentKind::Energize => {
                suggest_safe = true;
                crate::presentation::label("May still be energized", "통전 가능성 남음")
            }
            IntentKind::ImageChange => {
                crate::presentation::label("Image state unknown", "이미지 상태 알 수 없음")
            }
        };
        line(
            err,
            crate::console_format!(
                "{} {} {} {} {}: {state} (session {})",
                "{} {} {} {} {}: {state} (세션 {})",
                key.bench.as_str(),
                key.device.as_str(),
                key.endpoint.as_str(),
                key.channel,
                key.role.as_str(),
                entry.owner.session
            ),
        )?;
    }
    if suggest_safe {
        line(
            err,
            crate::presentation::label(
                "Run hbs safe --bench <file> with the corresponding bench file",
                "해당 벤치 파일로 hbs safe --bench <파일> 실행",
            ),
        )?;
    }
    crate::machine::OrphanRecovery::at_start(root, |finding| {
        line(
            err,
            crate::console_format!(
                "Recorded adapter {} (creation marker {}): {}",
                "기록된 어댑터 {} (생성 표식 {}): {}",
                finding.process.pid,
                finding.process.created,
                finding.detail
            ),
        )
    })
}

/// Why two of `devices` cannot be opened together, in both languages: the console says one,
/// the engine's answer of a recovery carries both (FX-SAFE).
fn distinct_ports<'a>(
    devices: impl IntoIterator<Item = &'a hbs_bench::Device>,
) -> Result<(), hbs_schema::language::LocalizedText> {
    let mut seen = Vec::new();
    for device in devices {
        // A device without an address opens no port (ADR 0057): it is no one's neighbour.
        let Some(key) = hbs_machine_store::write::DeviceKey::for_device(device) else {
            continue;
        };
        let key = key.map_err(|e| {
            hbs_schema::human_text!(
                |lang| "{}: {}",
                "{}: {}",
                device.name.as_str(),
                e.description_in(lang)
            )
        })?;
        if let Some((_, other)) = seen.iter().find(|(used, _)| used == &key) {
            // The fact, not a stage of development (FR-FNB-6): one adapter does not yet serve
            // several instances on one port.
            return Err(hbs_schema::human_text!(
                "devices {} and {} are on the same port {}; this version opens one device per port",
                "장비 {}, {}: 같은 포트 {}에 있다. 이 판은 포트 하나에 장비 하나만 연다",
                other,
                device.name.as_str(),
                key.as_str()
            ));
        }
        seen.push((key, device.name.as_str()));
    }
    Ok(())
}

fn show_probe(
    device: &hbs_bench::Device,
    facts: &hbs_link::reply::DeviceFacts,
    out: &mut dyn Write,
) -> Result<(), CliError> {
    let label = device.name.as_str();
    for bytes in &facts.sent {
        line(
            out,
            crate::console_format!(
                "{label} bytes sent: {bytes}",
                "{label} 보낸 바이트: {bytes}"
            ),
        )?;
    }
    match &facts.received {
        None => line(
            out,
            crate::console_format!("{label} received no bytes", "{label} 받은 바이트 없음"),
        )?,
        Some(reads) => {
            for hex in reads {
                let bytes = (0..hex.len())
                    .step_by(2)
                    .map(|i| u8::from_str_radix(&hex[i..i + 2], 16))
                    .collect::<Result<Vec<_>, _>>()
                    .map_err(|_| {
                        error(hbs_schema::human_text!(
                            "Received bytes are not hexadecimal: {hex}",
                            "받은 바이트가 16진수가 아님: {hex}"
                        ))
                    })?;
                line(
                    out,
                    crate::console_format!(
                        "{label} bytes received: {hex}",
                        "{label} 받은 바이트: {hex}"
                    ),
                )?;
                if let Ok(text) = std::str::from_utf8(&bytes) {
                    line(
                        out,
                        crate::console_format!(
                            "{label} text received: {text:?}",
                            "{label} 받은 글: {text:?}"
                        ),
                    )?;
                }
            }
        }
    }
    line(
        out,
        crate::console_format!(
            "{label} adapter identity object: {}",
            "{label} 어댑터 신원 객체: {}",
            facts
                .identity_text
                .as_deref()
                .unwrap_or(crate::presentation::label("Not provided", "제공 안 됨"))
        ),
    )?;
    let identity = hbs_bench::identity_state(&device.expect, &facts.reported);
    let state = match &identity {
        hbs_bench::IdentityState::Matched => crate::presentation::label("Match", "일치"),
        hbs_bench::IdentityState::NotDeclared => {
            crate::presentation::label("No declaration", "선언 없음")
        }
        hbs_bench::IdentityState::Unverifiable => {
            crate::presentation::label("Cannot verify", "확인할 수 없음")
        }
        hbs_bench::IdentityState::Mismatched { .. } => {
            crate::presentation::label("Mismatch", "불일치")
        }
    };
    line(
        out,
        crate::console_format!("{label} identity: {state}", "{label} 신원: {state}"),
    )?;
    if let hbs_bench::IdentityState::Mismatched { gaps } = identity {
        line(
            out,
            crate::console_format!(
                "{label} identity differences: {}",
                "{label} 신원 차이: {}",
                crate::text::identity_gaps(&gaps)
            ),
        )?;
    }
    if let Some(lines) = &facts.control_lines {
        line(
            out,
            crate::console_format!(
                "{label} control lines: CTS={} DSR={} RING={} CARRIER={}",
                "{label} 제어선: CTS={} DSR={} RING={} CARRIER={}",
                lines.cts,
                lines.dsr,
                lines.ring,
                lines.carrier
            ),
        )?;
    }
    Ok(())
}

pub(crate) fn probe(
    request: &crate::ProbeRequest,
    install: &Install,
    root: &StoreRoot,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<crate::ProbeCode, CliError> {
    let bench = layers::load(
        &request.bench,
        None,
        &hbs_files::bench_layers::LocalExpect::Unchecked,
        layers::Said::Console(&mut *err),
    )?
    .bench;
    before_lock(root, err)?;
    distinct_ports(&bench.devices).map_err(|why| {
        crate::text::say(err, why.text(crate::presentation::language()));
        error(why)
    })?;
    let registry = crate::loader::equipment_registry(&request.bench, install, root, err)?;
    let units = registry.snapshot.registry.units();
    let mut code = crate::ProbeCode::Answered;
    for (index, device) in bench.devices.iter().enumerate() {
        // A device neither layer gives an address is not opened and not queried; it is not an
        // unanswered probe either: it cannot be used (`hbs_cli.md` "P2-C · 로컬 벤치 층").
        if device.address.is_none() {
            let reason = layers::no_address_in(crate::presentation::language());
            if request.redacted {
                line(
                    out,
                    crate::console_format!(
                        "Device {} probe · {reason}",
                        "장비 {} 탐침 · {reason}",
                        index + 1
                    ),
                )?;
            }
            line(
                err,
                crate::console_format!(
                    "hbs: {} probe: {reason}",
                    "hbs: {} 탐침: {reason}",
                    device.name.as_str()
                ),
            )?;
            continue;
        }
        let d = BenchDriver::select(
            device,
            &registry.drivers,
            &registry.packs,
            &registry.snapshot.registry,
            install,
        )?;
        let target = d.target(&[], units)?;
        let mut open = d.open_request(&target, units)?;
        if d.descriptor().is_none_or(|desc| desc.normal_open.is_some()) {
            open.mode = hbs_wire::Known::Known(hbs_wire::device::OpenMode::SafeOnly);
        }
        let mut host = DriverHost::start(
            std::slice::from_ref(&d),
            root,
            format!("probe:{}", bench.name.as_str()),
            err,
        )?;
        let result = match host.open(&d, open, &[], units, err) {
            Ok(facts) => {
                let report = if request.redacted {
                    let identity = hbs_bench::identity_state(&device.expect, &facts.reported);
                    let row = crate::probe_report::RedactedDevice::from_identity(
                        index + 1,
                        &identity,
                        &facts.reported,
                    );
                    line(out, row).and_then(|()| show_verification(root, &d.evidence, out))
                } else {
                    show_probe(device, &facts, out)
                };
                let closed = connection::close(&mut host.link, &device.name, &facts.device, err);
                report.and(closed)
            }
            Err(e) => {
                code = crate::ProbeCode::Unanswered;
                if request.redacted {
                    line(
                        out,
                        crate::console_format!(
                            "Device {} probe · Bench driver · No response",
                            "장비 {} 탐침 · 벤치 드라이버 · 응답 없음",
                            index + 1
                        ),
                    )?;
                }
                line(
                    err,
                    crate::console_format!(
                        "hbs: {} probe: Unavailable ({})",
                        "hbs: {} 탐침: 쓸 수 없음({})",
                        device.name.as_str(),
                        crate::text::bench_error(&e)
                    ),
                )
            }
        };
        host.finish(result, err)?;
    }
    if request.redacted {
        line(
            out,
            crate::console_format!("Probe exit code {}", "탐침 종료 코드 {}", code as u8),
        )?;
        return Ok(code);
    }
    line(
        out,
        crate::presentation::label(
            "hbs: verification level: Unavailable (this probe preserves the verification level)",
            "hbs: 검증 수준 올리기: 쓸 수 없음(3단계 탐침은 검증 수준을 바꾸지 않음)",
        ),
    )?;
    Ok(code)
}

fn show_verification(
    root: &StoreRoot,
    source: &crate::DeviceEvidence,
    out: &mut dyn Write,
) -> Result<(), CliError> {
    use hbs_machine_store::write::{ConformanceLevel, MachineStore};
    let store =
        MachineStore::open_writer(root.clone()).map_err(|e| CliError::Machine(Box::new(e)))?;
    let current = store
        .read_conformance(&source.key)
        .map_err(|e| CliError::Machine(Box::new(e)))?;
    line(
        out,
        crate::presentation::label(
            "Check · Probe / Source · Bench driver",
            "검사 위치 · 탐침 / 원천 · 벤치 드라이버",
        ),
    )?;
    match current {
        Some(record) if !record.effective.is_empty() => {
            for (i, item) in record.effective.iter().enumerate() {
                let capability = match item.capability.as_str() {
                    "base" => crate::presentation::label("Base", "기본").into(),
                    "safety_eof" => {
                        crate::presentation::label("Safety plan and EOF", "안전 계획과 EOF").into()
                    }
                    _ => crate::console_format!("Declared capability {}", "선언한 능력 {}", i + 1),
                };
                let level = match item.level {
                    ConformanceLevel::Declared => crate::presentation::label("Declared", "선언됨"),
                    ConformanceLevel::SelfSimulation => crate::presentation::label(
                        "Matches own simulation",
                        "자기 시뮬레이션과 일치",
                    ),
                };
                line(out, format!("{capability} · {level}"))?;
            }
            Ok(())
        }
        _ => line(
            out,
            crate::presentation::label("No verification record", "검증 기록 없음"),
        ),
    }
}

#[cfg(test)]
mod language_tests {
    #[test]
    fn console_and_record_render_a_retained_cause_in_their_own_languages() {
        use hbs_schema::language::Language;
        let raw = "EXAMPLE-가";
        let e = super::error(hbs_schema::human_text!(
            "Unknown unit {raw}",
            "알 수 없는 단위 {raw}"
        ));
        assert_eq!(
            crate::text::bench_error_in(Language::English, &e),
            "Unknown unit EXAMPLE-가"
        );
        assert_eq!(
            crate::text::bench_error_in(Language::Korean, &e),
            "알 수 없는 단위 EXAMPLE-가"
        );
        let (kind, detail) = super::service::control_error(&e);
        assert_eq!(kind, hbs_wire::control::ErrorKind::InvalidRequest);
        assert_eq!(detail.as_deref(), Some("bench_request_refused"));
    }

    /// The words of a host refusal of `result`, English then Korean.
    fn words<T>(result: Result<T, crate::CliError>) -> (String, String) {
        match result.err() {
            Some(crate::CliError::MachineHost { detail, .. }) => (detail.english, detail.korean),
            other => panic!("not a host refusal: {other:?}"),
        }
    }

    /// FX-CLI request 4: an approval the host cannot read is refused with its English and its
    /// Korean words (before the fix the Korean stood under both). Slips: a Korean text in an
    /// English console, the two checks swapped.
    #[test]
    fn an_approval_the_host_cannot_read_is_refused_in_both_languages() {
        let approval = |fingerprint: &str, unreadable: &str| hbs_wire::control::BenchApproval {
            session: 1,
            fingerprint: fingerprint.to_owned(),
            unreadable_protection: vec![unreadable.to_owned()],
            unverified_safety: Vec::new(),
        };
        assert_eq!(
            words(super::interactive::approval(&approval("zz", "supply"))),
            (
                "Form of the approval fingerprint".to_owned(),
                "승인 지문 형식".to_owned()
            )
        );
        let fingerprint = "a".repeat(64);
        assert_eq!(
            words(super::interactive::approval(&approval(
                &fingerprint,
                "not a name"
            ))),
            (
                "Device name of the approval: not a name".to_owned(),
                "승인 장비 이름: not a name".to_owned()
            )
        );
    }

    /// A record carries no language: the detail of a refusal it keeps is the Korean form,
    /// whatever the console's language, while the console and the reply take both. Slips: the
    /// record following the console language, or the English form.
    #[test]
    fn the_record_keeps_one_form_and_the_console_both() {
        let reason = super::error(hbs_schema::human_text!("EXAMPLE english", "EXAMPLE 한국어"));
        assert_eq!(super::interactive::recorded(&reason), "EXAMPLE 한국어");
        assert_eq!(
            super::localized(&reason),
            hbs_schema::human_text!("EXAMPLE english", "EXAMPLE 한국어")
        );
    }

    /// The words of a control value that does not fit its declared type, and of a value this
    /// version does not know (ux 3), in both languages, the received text as given.
    #[test]
    fn a_value_that_does_not_fit_is_said_in_both_languages() {
        use hbs_schema::language::Language::{English, Korean};
        use hbs_wire::device::ValueFault as F;
        let not_of_type = F::NotOfType {
            raw: "\"x\"".into(),
        };
        let unit = F::UnitUnknown {
            symbol: "furlong".into(),
        };
        assert_eq!(
            crate::text::value_fault_in(English, &not_of_type),
            "not a value of the declared type: \"x\""
        );
        assert_eq!(
            crate::text::value_fault_in(Korean, &not_of_type),
            "선언한 타입의 값이 아님: \"x\""
        );
        assert_eq!(
            crate::text::value_fault_in(English, &unit),
            "unit furlong is not registered or not of the declared dimension"
        );
        assert_eq!(
            crate::text::value_fault_in(Korean, &unit),
            "등록되지 않았거나 선언한 차원이 아닌 단위: furlong"
        );
        assert_eq!(
            crate::text::value_fault_in(English, &F::UnitMissing),
            "a quantity without a unit"
        );
        assert_eq!(
            crate::text::value_fault_in(Korean, &F::UnitMissing),
            "단위 없는 수량"
        );
        assert_eq!(
            crate::text::value_unknown("future_kind"),
            hbs_schema::human_text!(
                "Value unknown to this version future_kind",
                "이 버전이 모르는 값 future_kind"
            )
        );
    }
}

#[cfg(test)]
mod reason_tests {
    use crate::CliError;
    use hbs_schema::language::LocalizedText;

    /// FR-FNB-3: a refused pack request and a host refusal without a spelling carry the host's
    /// reason in both languages; a refusal that is a contract spelling carries none. Before the
    /// fix the reply held only `bench_request_refused` and the reason stayed on stderr.
    #[test]
    fn a_refusal_without_a_spelling_carries_the_hosts_reason_in_both_languages() {
        let pack = CliError::Pack {
            path: std::path::PathBuf::from("EXAMPLE"),
            detail: hbs_schema::human_text!("no user pack location", "사용자 팩 자리 없음"),
        };
        assert_eq!(
            super::service::control_reason(&pack),
            Some(LocalizedText {
                english: "EXAMPLE: no user pack location".into(),
                korean: "EXAMPLE: 사용자 팩 자리 없음".into(),
            })
        );
        let host = CliError::MachineHost {
            detail: hbs_schema::human_text!("EXAMPLE host", "EXAMPLE 호스트"),
            control: None,
        };
        assert_eq!(
            super::service::control_reason(&host),
            Some(LocalizedText {
                english: "EXAMPLE host".into(),
                korean: "EXAMPLE 호스트".into(),
            })
        );
        let spelled = CliError::BenchRequest(
            hbs_wire::control::ErrorKind::InvalidRequest,
            Some("stale_session".into()),
        );
        assert_eq!(super::service::control_reason(&spelled), None);
        let refused = super::error(hbs_schema::human_text!("EXAMPLE", "예시"));
        assert_eq!(
            super::service::control_reason(&refused),
            Some(LocalizedText {
                english: "EXAMPLE".into(),
                korean: "예시".into(),
            })
        );
    }

    /// Package FU-LIM: a bench file over its input limit is no original data (`io` with a
    /// system's words, as before the limit was a value): the host's refusal, the limit in each
    /// language as its reason. The slips: the limit's words in one language as an `io` detail,
    /// no reason, the reason of one language in both.
    #[test]
    fn a_file_over_its_input_limit_is_the_hosts_refusal_with_its_reason_in_both_languages() {
        let limit = CliError::Input(hbs_files::InputError::Limit {
            path: std::path::PathBuf::from("desk.bench.toml"),
            exceeded: hbs_files::InputLimitExceeded::Line {
                line: 4,
                size: 65_537,
                limit: 65_536,
            },
        });
        assert_eq!(
            super::service::control_error(&limit),
            (
                hbs_wire::control::ErrorKind::InvalidRequest,
                Some("bench_request_refused".into())
            )
        );
        assert_eq!(
            super::service::control_reason(&limit),
            Some(LocalizedText {
                english: "hbs: desk.bench.toml: could not read file: Unavailable (input limit): line 4 is 65537 bytes, limit 65536 bytes".into(),
                korean: "hbs: desk.bench.toml: 파일을 읽지 못했다: 쓸 수 없음(입력 한도): 4행 길이 65537바이트, 한도 65536바이트".into(),
            })
        );
    }
}
