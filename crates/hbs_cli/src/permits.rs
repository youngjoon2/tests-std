//! `hbs permit list` (FR-GAP-1, `hbs_cli.md` "FR 수정 FX-CLI2"): the unattended permits of this
//! PC's store, so that a person or a CI job can take an id to `hbs run … --arm <id>`.
//!
//! The command only reads: the permit file alone (`hbs_machine_store::write::read_permits`), no
//! folder or file is made and no write turn is taken. It judges nothing about a permit but
//! whether its expiry has passed now, by the engine's rule (`now >= expires_utc`, contract 51
//! section 6); binding and identity are the engine's to check when a run arms with it. The text
//! for a person is in the console language; the CSV for a program has fixed spellings and no
//! language.

use std::io::Write;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use hbs_machine_store::{
    read::{StoreError, StoreRoot},
    write as m,
};
use hbs_schema::UtcTime;
use hbs_schema::language::{Language, LocalizedText, StatusWord};
use hbs_wire::{Known, control as c};

use crate::CliError;

/// How `hbs permit list` writes the permits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PermitListFormat {
    /// Lines for a person, in the console language (`--lang`).
    Text,
    /// `--format csv`: a header row and one row per permit, fixed spellings, UTF-8 without BOM,
    /// CRLF (the CSV of `hbs export`).
    Csv,
}

/// What `hbs permit list [--format csv]` is asked to do.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PermitListRequest {
    pub format: PermitListFormat,
}

/// The exit code of `hbs permit list`: the permits were written (also none), or the store or the
/// output failed.
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PermitListCode {
    Listed = 0,
    Errored = 2,
}

/// The revision of the CSV form; its first column on every row.
const CSV_REVISION: u32 = 1;

/// The header row of the CSV form.
const CSV_HEADER: &str = "permit_list_version,permit_id,expires_utc,expires_utc_seconds,expired,bench,profile,devices,test_bundle,without_watchdog";

/// `hbs permit list` with the store at `root`: the permits of its permit file in the file's order,
/// in the form `request` asks for, on `out`. A store that cannot be read writes the PC store line
/// of 22.3 on `err` and returns its error (exit 2); an output that cannot be written writes the
/// `Output` line of 8.5 on `err` (exit 2). An absent permit file is no permit, said as such.
pub fn permit_list(
    request: &PermitListRequest,
    root: &StoreRoot,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<PermitListCode, CliError> {
    let lang = crate::presentation::language();
    let permits = match m::read_permits(root) {
        Ok(permits) => permits,
        Err(error) => {
            crate::text::say(err, &store_failed_in(lang, &error));
            return Err(CliError::Machine(Box::new(error)));
        }
    };
    let now = now_utc(SystemTime::now());
    let written = match request.format {
        PermitListFormat::Text => text_in(lang, &permits, now),
        PermitListFormat::Csv => csv(&permits, now),
    };
    out.write_all(written.as_bytes())
        .and_then(|()| out.flush())
        .map_err(|error| {
            let detail = error.to_string();
            crate::text::say(err, &crate::text::output(&detail));
            CliError::Output {
                detail,
                code: hbs_record::ExitCode::Errored,
            }
        })?;
    Ok(PermitListCode::Listed)
}

/// The PC store line of 22.3 in `lang`.
fn store_failed_in(lang: Language, error: &hbs_machine_store::read::StoreError) -> String {
    hbs_schema::human_format!(
        lang,
        "hbs: PC store: Unavailable ({})",
        "hbs: PC 저장소: 쓸 수 없음({})",
        crate::text::machine_error_in(lang, error)
    )
}

/// `time` as Unix seconds on the UTC clock, the second rounded down; `None` when that does not
/// fit an `i64` (the store's type of `expires_utc`).
pub(crate) fn now_utc(time: SystemTime) -> Option<i64> {
    i64::try_from(crate::utc::unix_seconds(time)).ok()
}

/// Whether the permit's expiry has passed at `now` by the engine's rule; `None` when `now` is not
/// known.
fn expired(permit: &m::Permit, now: Option<i64>) -> Option<bool> {
    now.map(|now| now >= permit.expires_utc)
}

/// The civil UTC date and time of `seconds`; `None` when the system time type cannot hold that
/// time.
fn civil(seconds: i64) -> Option<UtcTime> {
    let distance = Duration::from_secs(seconds.unsigned_abs());
    let held = if seconds >= 0 {
        UNIX_EPOCH.checked_add(distance)
    } else {
        UNIX_EPOCH.checked_sub(distance)
    };
    held.map(|_| UtcTime::from_unix(seconds))
}

/// The expiry for a person: `YYYY-MM-DD HH:MM:SS UTC` (the form of the bench panel's permit
/// line), or the seconds when no date can be formed.
fn expiry_in(lang: Language, seconds: i64) -> String {
    match civil(seconds) {
        Some(time) => format!("{time} UTC"),
        None => hbs_schema::human_format!(lang, "UTC seconds {seconds}", "UTC 초 {seconds}"),
    }
}

/// The identity state of a bound device in the fixed words of ux 3 ("장비 신원").
fn identity_word(state: &hbs_bench::IdentityState) -> StatusWord {
    match state {
        hbs_bench::IdentityState::Matched => StatusWord::Match,
        hbs_bench::IdentityState::NotDeclared => StatusWord::NoDeclaration,
        hbs_bench::IdentityState::Unverifiable => StatusWord::CannotVerify,
        hbs_bench::IdentityState::Mismatched { .. } => StatusWord::Mismatch,
    }
}

/// The identity state in the store's spelling (`identity_variant`, contract 51 section 9).
fn identity_spelling(state: &hbs_bench::IdentityState) -> &'static str {
    match state {
        hbs_bench::IdentityState::Matched => "matched",
        hbs_bench::IdentityState::NotDeclared => "not_declared",
        hbs_bench::IdentityState::Unverifiable => "unverifiable",
        hbs_bench::IdentityState::Mismatched { .. } => "mismatched",
    }
}

/// The text for a person in `lang`: a line that says there is no permit, or a count line and
/// one line per permit in the file's order.
pub(crate) fn text_in(lang: Language, permits: &[m::Permit], now: Option<i64>) -> String {
    if permits.is_empty() {
        let mut text = lang
            .label(
                "No unattended permits on this PC",
                "이 PC에 무인 실행 허가 없음",
            )
            .to_owned();
        text.push('\n');
        return text;
    }
    let count = permits.len();
    let mut text = hbs_schema::human_format!(
        lang,
        "Unattended permits on this PC: {count}",
        "이 PC의 무인 실행 허가: {count}개"
    );
    text.push('\n');
    for permit in permits {
        text.push_str(&line_in(lang, permit, now));
        text.push('\n');
    }
    text
}

/// One permit for a person: `<id> · Expires <UTC> · <expiry state> · Bench <name> · DUT profile
/// <name> · Devices <device> (<identity>), … · <test bundle>`, and the watchdog exception when the
/// permit has it.
fn line_in(lang: Language, permit: &m::Permit, now: Option<i64>) -> String {
    let binding = &permit.binding;
    let expiry = expiry_in(lang, permit.expires_utc);
    let state = match expired(permit, now) {
        Some(true) => lang.label("Expiry time passed", "만료 시각 지남"),
        Some(false) => lang.label("Before expiry time", "만료 시각 전"),
        None => StatusWord::Unknown.text(lang),
    };
    let devices = if binding.identities.is_empty() {
        lang.label("No devices", "장비 없음").to_owned()
    } else {
        let each: Vec<String> = binding
            .identities
            .iter()
            .map(|identity| {
                let word = identity_word(&identity.state).text(lang);
                let device = identity.device.as_str();
                hbs_schema::human_format!(lang, "{device} ({word})", "{device}({word})")
            })
            .collect();
        let list = each.join(", ");
        hbs_schema::human_format!(lang, "Devices {list}", "장비 {list}")
    };
    let bundle = match &binding.test_bundle {
        Some(digest) => {
            let digest = digest.as_str();
            hbs_schema::human_format!(lang, "Test bundle {digest}", "테스트 묶음 {digest}")
        }
        None => lang.label("No test bundle", "테스트 묶음 없음").to_owned(),
    };
    let mut line = hbs_schema::human_format!(
        lang,
        "{} · Expires {expiry} · {state} · Bench {} · DUT profile {} · {devices} · {bundle}",
        "{} · 만료 {expiry} · {state} · 벤치 {} · DUT 프로필 {} · {devices} · {bundle}",
        permit.id.as_str(),
        binding.bench.as_str(),
        binding.profile.as_str()
    );
    if permit.without_watchdog {
        line.push_str(lang.label(
            " · Unattended operation without a watchdog allowed",
            " · 워치독 없는 무인 실행 허용",
        ));
    }
    line
}

/// The CSV form: [`CSV_HEADER`] and one row per permit in the file's order, each ending in CRLF.
/// Every cell is a name, a digest, a number, `true`/`false` or a date of digits, so none needs
/// quoting. A test bundle the permit does not bind is an empty cell; an expiry state that cannot
/// be known (no clock) is an empty cell; so is a date the system time type cannot hold (the
/// seconds stay in their column).
pub(crate) fn csv(permits: &[m::Permit], now: Option<i64>) -> String {
    let mut text = String::from(CSV_HEADER);
    text.push_str("\r\n");
    for permit in permits {
        let binding = &permit.binding;
        let expires = civil(permit.expires_utc)
            .map(|time| time.to_string().replace(' ', "T") + "Z")
            .unwrap_or_default();
        let expired = expired(permit, now).map(|passed| passed.to_string());
        let devices: Vec<String> = binding
            .identities
            .iter()
            .map(|identity| {
                format!(
                    "{}={}",
                    identity.device.as_str(),
                    identity_spelling(&identity.state)
                )
            })
            .collect();
        let cells = [
            CSV_REVISION.to_string(),
            permit.id.as_str().to_owned(),
            expires,
            permit.expires_utc.to_string(),
            expired.unwrap_or_default(),
            binding.bench.as_str().to_owned(),
            binding.profile.as_str().to_owned(),
            devices.join(";"),
            binding
                .test_bundle
                .as_ref()
                .map(|digest| digest.as_str().to_owned())
                .unwrap_or_default(),
            permit.without_watchdog.to_string(),
        ];
        text.push_str(&cells.join(","));
        text.push_str("\r\n");
    }
    text
}

/// A refused `permit.manage` request: the error reply's kind, its detail and the host's reason
/// in both languages.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct PermitRefusal {
    pub kind: c::ErrorKind,
    pub detail: Option<String>,
    pub reason: Option<LocalizedText>,
}

/// `permit.manage` (package UXR-W3I, `hbs_cli.md` "꾸러미 UXR-W3I", `hbs_wire.md` "UXR-C4") with
/// the store at `root`, judged at `now` (UTC seconds; `None` when the host's clock gives none).
///
/// - `list`: every permit of the permit file in its order (`read_permits`, the file alone).
/// - `revoke`: the one permit of that id removed from the file (`revoke_permit`), the permits
///   left, and the id. An id the file does not hold is `invalid_request` / `permit_unknown` with
///   the run's own words for a permit not found, and nothing is written. Revoking neither
///   disarms a bench nor stops a run: a permit is checked when a run starts.
/// - A `list` that names a permit, a `revoke` that names none and an operation this host does
///   not know are refused before the store is read (`bench_request_refused` and the reason).
/// - A store that cannot be read or written is that error's reply (the table of
///   `bench::service::control_error`) with the store's words as the reason.
///
/// Each answer carries `now` as `listed_utc`, and each permit whether its expiry has passed then
/// by the engine's rule; without `now` neither (the screen says `알 수 없음`).
pub(crate) fn manage(
    action: &c::PermitAction,
    root: &StoreRoot,
    now: Option<i64>,
) -> Result<c::PermitReport, PermitRefusal> {
    let refused = |reason: LocalizedText| PermitRefusal {
        kind: c::ErrorKind::InvalidRequest,
        detail: Some("bench_request_refused".into()),
        reason: Some(reason),
    };
    let stored = |error: StoreError| {
        let reason = LocalizedText::render(|lang| crate::text::machine_error_in(lang, &error));
        let (kind, detail) =
            crate::bench::service::control_error(&CliError::Machine(Box::new(error)));
        PermitRefusal {
            kind,
            detail,
            reason: Some(reason),
        }
    };
    let (permits, revoked) = match (&action.operation, action.permit.as_deref()) {
        (Known::Known(c::PermitOperation::List), None) => {
            (m::read_permits(root).map_err(stored)?, None)
        }
        (Known::Known(c::PermitOperation::List), Some(_)) => {
            return Err(refused(hbs_schema::human_text!(
                "A permit list names no permit",
                "허가 목록은 허가 id를 받지 않음"
            )));
        }
        (Known::Known(c::PermitOperation::Revoke), None) => {
            return Err(refused(hbs_schema::human_text!(
                "A revoke needs the permit's id",
                "거두기에 허가 id가 없음"
            )));
        }
        (Known::Known(c::PermitOperation::Revoke), Some(id)) => {
            let left = match hbs_schema::Name::new(id) {
                Some(name) => m::revoke_permit(root, &name).map_err(stored)?,
                // No permit has an id that is no name: nothing to read for it.
                None => None,
            };
            match left {
                Some(left) => (left, Some(id.to_owned())),
                None => {
                    return Err(PermitRefusal {
                        kind: c::ErrorKind::InvalidRequest,
                        detail: Some(c::PERMIT_UNKNOWN.into()),
                        reason: Some(hbs_schema::human_text!(
                            "Permit {id} not found",
                            "허가 {id} 없음"
                        )),
                    });
                }
            }
        }
        (Known::Unrecognized(operation), _) => {
            return Err(refused(hbs_schema::human_text!(
                "Unknown permit operation {operation}",
                "모르는 허가 작업 {operation}"
            )));
        }
    };
    Ok(c::PermitReport {
        listed_utc: now,
        permits: permits.iter().map(|permit| entry(permit, now)).collect(),
        revoked,
    })
}

/// One permit of the answer: the same facts as a row of `--format csv`, never the identity
/// values a device reported or the safety digest.
fn entry(permit: &m::Permit, now: Option<i64>) -> c::PermitEntry {
    let binding = &permit.binding;
    c::PermitEntry {
        permit: permit.id.as_str().to_owned(),
        bench: binding.bench.as_str().to_owned(),
        profile: binding.profile.as_str().to_owned(),
        devices: binding
            .identities
            .iter()
            .map(|identity| c::PermitDevice {
                device: identity.device.as_str().to_owned(),
                identity: Known::Known(match identity.state {
                    hbs_bench::IdentityState::Matched => c::DeviceIdentity::Matched,
                    hbs_bench::IdentityState::NotDeclared => c::DeviceIdentity::Undeclared,
                    hbs_bench::IdentityState::Unverifiable => c::DeviceIdentity::Unverifiable,
                    hbs_bench::IdentityState::Mismatched { .. } => c::DeviceIdentity::Mismatched,
                }),
            })
            .collect(),
        expires_utc: permit.expires_utc,
        expired: expired(permit, now),
        test_bundle: binding
            .test_bundle
            .as_ref()
            .map(|digest| digest.as_str().to_owned()),
        without_watchdog: permit.without_watchdog,
    }
}

#[cfg(test)]
mod tests {
    //! Hand-written permits and the hand-written lines they must give, in both languages and in
    //! the CSV form. The slips these catch: a Korean line in an English run or the reverse, the
    //! expiry rule off by one second (`>` for the engine's `>=`), a date field off, a binding
    //! left out, a missing test bundle shown as an empty or a zero digest, the identity state in
    //! words outside ux 3, and a CSV row in another order or with LF.

    use super::*;
    use hbs_bench::{IdentityGap, IdentityState, ReportedIdentity};
    use hbs_schema::{Digest, Name};

    fn name(text: &str) -> Name {
        Name::new(text).unwrap()
    }

    /// 2033-05-18 03:33:20 UTC (the expiry of `fixtures/s3/store/permits.json`).
    const EXPIRES: i64 = 2_000_000_000;

    fn permits() -> Vec<m::Permit> {
        vec![
            m::Permit {
                id: name("example_permit"),
                binding: m::PermitBinding {
                    safety_digest: Digest::new(&format!("sha256:{}", "b".repeat(64))).unwrap(),
                    bench: name("example_bench"),
                    profile: name("example_profile"),
                    identities: vec![
                        m::PermitIdentity {
                            device: name("supply"),
                            state: IdentityState::Matched,
                            reported: ReportedIdentity::Fields(vec![(
                                "serial".into(),
                                "EXAMPLE0001".into(),
                            )]),
                        },
                        m::PermitIdentity {
                            device: name("scope"),
                            state: IdentityState::Mismatched {
                                gaps: vec![IdentityGap::Missing {
                                    key: name("serial"),
                                    expected: "EXAMPLE0002".into(),
                                }],
                            },
                            reported: ReportedIdentity::Absent,
                        },
                    ],
                    test_bundle: None,
                },
                expires_utc: EXPIRES,
                without_watchdog: false,
            },
            m::Permit {
                id: name("second_permit"),
                binding: m::PermitBinding {
                    safety_digest: Digest::new(&format!("sha256:{}", "c".repeat(64))).unwrap(),
                    bench: name("other_bench"),
                    profile: name("board_b"),
                    identities: vec![m::PermitIdentity {
                        device: name("relay"),
                        state: IdentityState::NotDeclared,
                        reported: ReportedIdentity::NoQuery,
                    }],
                    test_bundle: Some(Digest::new(&format!("sha256:{}", "d".repeat(64))).unwrap()),
                },
                // 1970-01-01 00:00:00 UTC minus one second.
                expires_utc: -1,
                without_watchdog: true,
            },
        ]
    }

    /// The text of two permits, the first before its expiry by one second, in English and in
    /// Korean.
    #[test]
    fn the_permits_are_listed_for_a_person_in_the_chosen_language() {
        let now = Some(EXPIRES - 1);
        let bundle = format!("sha256:{}", "d".repeat(64));
        assert_eq!(
            text_in(Language::English, &permits(), now),
            format!(
                "Unattended permits on this PC: 2\n\
                 example_permit · Expires 2033-05-18 03:33:20 UTC · Before expiry time · Bench example_bench · DUT profile example_profile · Devices supply (Match), scope (Mismatch) · No test bundle\n\
                 second_permit · Expires 1969-12-31 23:59:59 UTC · Expiry time passed · Bench other_bench · DUT profile board_b · Devices relay (No declaration) · Test bundle {bundle} · Unattended operation without a watchdog allowed\n"
            )
        );
        assert_eq!(
            text_in(Language::Korean, &permits(), now),
            format!(
                "이 PC의 무인 실행 허가: 2개\n\
                 example_permit · 만료 2033-05-18 03:33:20 UTC · 만료 시각 전 · 벤치 example_bench · DUT 프로필 example_profile · 장비 supply(일치), scope(불일치) · 테스트 묶음 없음\n\
                 second_permit · 만료 1969-12-31 23:59:59 UTC · 만료 시각 지남 · 벤치 other_bench · DUT 프로필 board_b · 장비 relay(선언 없음) · 테스트 묶음 {bundle} · 워치독 없는 무인 실행 허용\n"
            )
        );
    }

    /// The engine's rule: a permit is expired from the second of its expiry on.
    #[test]
    fn a_permit_is_expired_from_its_expiry_second_on() {
        let one = &permits()[..1];
        for (now, word) in [
            (EXPIRES - 1, "Before expiry time"),
            (EXPIRES, "Expiry time passed"),
            (EXPIRES + 1, "Expiry time passed"),
        ] {
            let text = text_in(Language::English, one, Some(now));
            assert!(text.contains(&format!(" · {word} · ")), "{now}: {text}");
        }
        let unknown = text_in(Language::Korean, one, None);
        assert!(unknown.contains(" · 알 수 없음 · "), "{unknown}");
    }

    /// No permit is said, in each language; it is not an empty output.
    #[test]
    fn no_permit_is_said_in_the_chosen_language() {
        assert_eq!(
            text_in(Language::English, &[], Some(0)),
            "No unattended permits on this PC\n"
        );
        assert_eq!(
            text_in(Language::Korean, &[], Some(0)),
            "이 PC에 무인 실행 허가 없음\n"
        );
    }

    /// The CSV rows: fixed spellings whatever the language, the empty cell of a missing bundle,
    /// CRLF, and the header alone for no permit.
    #[test]
    fn the_csv_form_has_fixed_spellings_and_crlf() {
        let bundle = format!("sha256:{}", "d".repeat(64));
        assert_eq!(
            csv(&permits(), Some(EXPIRES)),
            format!(
                "permit_list_version,permit_id,expires_utc,expires_utc_seconds,expired,bench,profile,devices,test_bundle,without_watchdog\r\n\
                 1,example_permit,2033-05-18T03:33:20Z,2000000000,true,example_bench,example_profile,supply=matched;scope=mismatched,,false\r\n\
                 1,second_permit,1969-12-31T23:59:59Z,-1,true,other_bench,board_b,relay=not_declared,{bundle},true\r\n"
            )
        );
        assert_eq!(
            csv(&permits()[..1], None),
            "permit_list_version,permit_id,expires_utc,expires_utc_seconds,expired,bench,profile,devices,test_bundle,without_watchdog\r\n\
             1,example_permit,2033-05-18T03:33:20Z,2000000000,,example_bench,example_profile,supply=matched;scope=mismatched,,false\r\n"
        );
        assert_eq!(
            csv(&[], Some(0)),
            "permit_list_version,permit_id,expires_utc,expires_utc_seconds,expired,bench,profile,devices,test_bundle,without_watchdog\r\n"
        );
    }

    /// The two permits of [`permits`] as the store writes them (contract 51 section 9), by hand.
    const PERMITS_FILE: &str = concat!(
        r#"{"store_revision":1,"grants":["#,
        r#"{"permit_name":"example_permit","safety_fingerprint":"sha256:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb","#,
        r#""bench_name":"example_bench","profile_name":"example_profile","identity_snapshot":["#,
        r#"{"device_name":"supply","identity_check":{"identity_variant":"matched"},"identity_report":{"identity_variant":"fields","pairs":[["serial","EXAMPLE0001"]]}},"#,
        r#"{"device_name":"scope","identity_check":{"identity_variant":"mismatched","gaps":[{"identity_variant":"missing","clue_name":"serial","expected_text":"EXAMPLE0002"}]},"identity_report":{"identity_variant":"absent"}}],"#,
        r#""test_bundle_digest":null,"expires_utc_seconds":2000000000,"allow_without_watchdog":false},"#,
        r#"{"permit_name":"second_permit","safety_fingerprint":"sha256:cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc","#,
        r#""bench_name":"other_bench","profile_name":"board_b","identity_snapshot":["#,
        r#"{"device_name":"relay","identity_check":{"identity_variant":"not_declared"},"identity_report":{"identity_variant":"no_query"}}],"#,
        r#""test_bundle_digest":"sha256:dddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddd","expires_utc_seconds":-1,"allow_without_watchdog":true}"#,
        "]}
"
    );

    /// The two permits of [`permits`] in a scratch store, beside the other files of the hand
    /// store (`fixtures/s3/store/`), so that a write to any of them would show.
    fn store(prefix: &str) -> (std::path::PathBuf, StoreRoot) {
        let folder = hbs_testkit::scratch_dir(prefix);
        let root = StoreRoot::new(folder.join("machine")).unwrap();
        std::fs::create_dir_all(root.as_path()).unwrap();
        for (file, bytes) in [
            (
                "trust.json",
                include_bytes!("../../../fixtures/s3/store/trust.json").as_slice(),
            ),
            (
                "locks.json",
                include_bytes!("../../../fixtures/s3/store/locks.json").as_slice(),
            ),
            (
                "energize.json",
                include_bytes!("../../../fixtures/s3/store/energize.json").as_slice(),
            ),
        ] {
            std::fs::write(root.as_path().join(file), bytes).unwrap();
        }
        std::fs::write(root.as_path().join("permits.json"), PERMITS_FILE).unwrap();
        (folder, root)
    }

    fn action(operation: c::PermitOperation, permit: Option<&str>) -> c::PermitAction {
        c::PermitAction {
            operation: Known::Known(operation),
            permit: permit.map(str::to_owned),
        }
    }

    /// `permit.manage` on a store of two permits, written by hand here: the list gives both in
    /// the file's order with the moment and each expiry state by the engine's rule, the
    /// identity spellings and the bundle as the store holds it; a revoke removes the one asked
    /// for and answers with the one left and its id; the other store files keep their bytes;
    /// an id not held is `permit_unknown` with the run's words and leaves the permit file's
    /// bytes. Catches a revoke of the other permit or of both, a write of another store file,
    /// the expiry judged against another moment, and an unknown id answered as revoked.
    #[test]
    fn the_host_lists_the_permits_and_revokes_the_one_asked_for() {
        let (folder, root) = store("permit-manage");
        let other: Vec<(String, Vec<u8>)> = ["trust.json", "locks.json", "energize.json"]
            .iter()
            .map(|f| {
                (
                    f.to_string(),
                    std::fs::read(root.as_path().join(f)).unwrap(),
                )
            })
            .collect();
        let listed = manage(
            &action(c::PermitOperation::List, None),
            &root,
            Some(EXPIRES),
        )
        .unwrap();
        assert_eq!(listed.listed_utc, Some(EXPIRES));
        assert_eq!(listed.revoked, None);
        let ids: Vec<_> = listed
            .permits
            .iter()
            .map(|p| (p.permit.as_str(), p.expired, p.expires_utc))
            .collect();
        assert_eq!(
            ids,
            [
                ("example_permit", Some(true), EXPIRES),
                ("second_permit", Some(true), -1)
            ]
        );
        let first = &listed.permits[0];
        assert_eq!(
            (first.bench.as_str(), first.profile.as_str()),
            ("example_bench", "example_profile")
        );
        assert_eq!(
            first
                .devices
                .iter()
                .map(|d| (d.device.as_str(), d.identity.clone()))
                .collect::<Vec<_>>(),
            [
                ("supply", Known::Known(c::DeviceIdentity::Matched)),
                ("scope", Known::Known(c::DeviceIdentity::Mismatched))
            ]
        );
        assert_eq!(
            listed.permits[1].test_bundle,
            Some(format!("sha256:{}", "d".repeat(64)))
        );
        assert!(listed.permits[1].without_watchdog && !first.without_watchdog);
        let before = manage(
            &action(c::PermitOperation::List, None),
            &root,
            Some(EXPIRES - 1),
        )
        .unwrap();
        assert_eq!(before.permits[0].expired, Some(false));
        let permits_file = root.as_path().join("permits.json");
        let bytes = std::fs::read(&permits_file).unwrap();
        let unknown = manage(
            &action(c::PermitOperation::Revoke, Some("absent_permit")),
            &root,
            Some(0),
        )
        .unwrap_err();
        assert_eq!(
            unknown,
            PermitRefusal {
                kind: c::ErrorKind::InvalidRequest,
                detail: Some(c::PERMIT_UNKNOWN.into()),
                reason: Some(LocalizedText {
                    english: "Permit absent_permit not found".into(),
                    korean: "허가 absent_permit 없음".into(),
                }),
            }
        );
        assert_eq!(std::fs::read(&permits_file).unwrap(), bytes);
        let revoked = manage(
            &action(c::PermitOperation::Revoke, Some("example_permit")),
            &root,
            None,
        )
        .unwrap();
        assert_eq!(revoked.revoked.as_deref(), Some("example_permit"));
        assert_eq!(revoked.listed_utc, None);
        assert_eq!(revoked.permits.len(), 1);
        assert_eq!(revoked.permits[0].permit, "second_permit");
        assert_eq!(revoked.permits[0].expired, None);
        assert_eq!(m::read_permits(&root).unwrap(), permits()[1..].to_vec());
        for (file, bytes) in other {
            assert_eq!(
                std::fs::read(root.as_path().join(&file)).unwrap(),
                bytes,
                "{file}"
            );
        }
        std::fs::remove_dir_all(folder).unwrap();
    }

    /// The requests the host refuses before it reads the store, each with its reason, and a
    /// store it cannot read: its error with the store's words, never an empty list. Catches a
    /// `list` that takes a permit id, a `revoke` without one that removes something, an
    /// operation of a later version run as another, and a broken permit file answered as no
    /// permit.
    #[test]
    fn the_host_refuses_what_it_cannot_do_and_says_why() {
        let (folder, root) = store("permit-manage-refused");
        let permits_file = root.as_path().join("permits.json");
        let bytes = std::fs::read(&permits_file).unwrap();
        for asked in [
            action(c::PermitOperation::List, Some("example_permit")),
            action(c::PermitOperation::Revoke, None),
            c::PermitAction {
                operation: Known::Unrecognized("renew".into()),
                permit: Some("example_permit".into()),
            },
        ] {
            let refused = manage(&asked, &root, Some(0)).unwrap_err();
            assert_eq!(refused.kind, c::ErrorKind::InvalidRequest, "{asked:?}");
            assert_eq!(refused.detail.as_deref(), Some("bench_request_refused"));
            assert!(refused.reason.is_some(), "{asked:?}");
        }
        assert_eq!(std::fs::read(&permits_file).unwrap(), bytes);
        std::fs::write(&permits_file, b"{").unwrap();
        for asked in [
            action(c::PermitOperation::List, None),
            action(c::PermitOperation::Revoke, Some("example_permit")),
        ] {
            let refused = manage(&asked, &root, Some(0)).unwrap_err();
            assert_eq!(refused.kind, c::ErrorKind::InvalidRequest, "{asked:?}");
            assert_eq!(refused.detail.as_deref(), Some("store_format"));
            let reason = refused.reason.unwrap();
            assert!(
                reason.english.contains("permits.json"),
                "{}",
                reason.english
            );
            assert!(reason.korean.contains("permits.json"), "{}", reason.korean);
        }
        assert_eq!(std::fs::read(&permits_file).unwrap(), b"{");
        std::fs::remove_dir_all(folder).unwrap();
    }

    /// The expiry's date for a person and in the CSV, and the two ends of the stored number,
    /// which the system time type cannot hold: no date, the seconds for a person and an empty
    /// cell. Catches a date made up past that range, the form of one taken for the other, and
    /// the time before 1970 rounded towards it.
    #[test]
    fn an_expiry_has_a_date_only_when_the_system_time_holds_it() {
        for (seconds, person, cell) in [
            (0, "1970-01-01 00:00:00 UTC", "1970-01-01T00:00:00Z"),
            (-1, "1969-12-31 23:59:59 UTC", "1969-12-31T23:59:59Z"),
            (
                951_782_400,
                "2000-02-29 00:00:00 UTC",
                "2000-02-29T00:00:00Z",
            ),
            (
                253_402_300_800,
                "10000-01-01 00:00:00 UTC",
                "10000-01-01T00:00:00Z",
            ),
            (i64::MAX, "UTC seconds 9223372036854775807", ""),
            (i64::MIN, "UTC seconds -9223372036854775808", ""),
        ] {
            assert_eq!(expiry_in(Language::English, seconds), person);
            let mut permit = permits().remove(0);
            permit.expires_utc = seconds;
            let text = csv(&[permit], None);
            let row = text.lines().nth(1).unwrap();
            assert!(
                row.starts_with(&format!("1,example_permit,{cell},{seconds},")),
                "{row}"
            );
        }
    }

    /// Seconds before the epoch round down, as the store's whole seconds do.
    #[test]
    fn the_clock_is_read_in_whole_utc_seconds_rounded_down() {
        assert_eq!(now_utc(UNIX_EPOCH + Duration::from_millis(1_500)), Some(1));
        assert_eq!(now_utc(UNIX_EPOCH - Duration::from_millis(1_500)), Some(-2));
        assert_eq!(now_utc(UNIX_EPOCH), Some(0));
    }
}
