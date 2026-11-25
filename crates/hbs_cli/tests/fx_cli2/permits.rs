//! FR-GAP-1 (the command line's part): `hbs permit list [--format csv]`.
//!
//! A real `hbs.exe` reads only this PC's store (`hbs_machine_store::read::product_root`), which no
//! test may write (contract 51 section 2, OD-39). So the process tests list this PC's permits,
//! held first to be none (a machine dependency like the user pack place's, said by its form and
//! never hidden), and check the usage errors; the lines of permits are checked through the
//! library with a hand-written permit file under the case folder, and in both languages by the
//! unit tests of `src/permits.rs`.

use std::fs;
use std::path::Path;

use hbs_cli::{PermitListCode, PermitListFormat, PermitListRequest, permit_list};
use hbs_machine_store::read::StoreRoot;

use super::{LANGS, exe, hbs, os, pick, text};
use crate::support::{self, case_folder, supervised};

/// The CSV header row of `--format csv`.
const HEADER: &str = "permit_list_version,permit_id,expires_utc,expires_utc_seconds,expired,bench,profile,devices,test_bundle,without_watchdog\r\n";

/// This PC's permit file holds no permit, or is not there. Read only, through the store's own
/// read. The message names the file by its form and prints nothing of this PC (AGENTS 4).
fn assert_this_pc_holds_no_permit() {
    let Ok(folders) = hbs_files::app_places(Path::new(r"C:\EXAMPLE\hbs.exe")).folders else {
        panic!(
            "the local app data folder is not known: a real hbs.exe stops without it (machine \
             dependency of the process tests)"
        )
    };
    let root = hbs_machine_store::read::product_root(Ok(&folders)).unwrap();
    let Ok(permits) = hbs_machine_store::write::read_permits(&root) else {
        panic!(
            "this PC's permit file %LOCALAPPDATA%\\hbstudio\\station\\permits.json cannot be read: \
             a real hbs.exe lists it (machine dependency of the process tests)"
        )
    };
    assert!(
        permits.is_empty(),
        "this PC's permit file %LOCALAPPDATA%\\hbstudio\\station\\permits.json holds a permit: a \
         real hbs.exe lists it, and these process tests expect none (machine dependency of the \
         process tests)"
    );
}

/// `hbs permit list` with no permit on this PC says so in the chosen language and ends with 0;
/// `--format csv` writes its header row alone, the same bytes in every language. Before the
/// change `permit` was an unknown argument (exit 2).
#[test]
fn no_permit_on_this_pc_is_said_and_the_csv_has_its_header_alone() {
    if supervised("fx_cli2::permits::no_permit_on_this_pc_is_said_and_the_csv_has_its_header_alone")
    {
        return;
    }
    assert_this_pc_holds_no_permit();
    let cwd = case_folder();
    for lang in LANGS {
        let ran = hbs(exe(), lang, &[os("permit"), os("list")], &cwd);
        assert_eq!(ran.exit_code, Some(0), "{lang:?}: {}", text(&ran.stderr));
        assert!(ran.stderr.is_empty(), "{lang:?}: {}", text(&ran.stderr));
        assert_eq!(
            text(&ran.stdout),
            format!(
                "{}\n",
                pick(
                    lang,
                    "No unattended permits on this PC",
                    "이 PC에 무인 실행 허가 없음"
                )
            )
        );
        let csv = hbs(
            exe(),
            lang,
            &[os("permit"), os("list"), os("--format"), os("csv")],
            &cwd,
        );
        assert_eq!(csv.exit_code, Some(0), "{lang:?}: {}", text(&csv.stderr));
        assert!(csv.stderr.is_empty(), "{lang:?}: {}", text(&csv.stderr));
        assert_eq!(text(&csv.stdout), HEADER, "{lang:?}");
    }
    assert_this_pc_holds_no_permit();
}

/// The usage errors of `hbs permit`: each message in the chosen language, then the usage line of
/// `permit`, exit 2, nothing on stdout. The slips: the usage line of `run` after an error of
/// `permit`, a value other than `csv` taken, a second `--format` taken, an argument after `list`
/// ignored.
#[test]
fn a_usage_error_of_permit_has_its_message_and_the_usage_line_of_permit() {
    if supervised(
        "fx_cli2::permits::a_usage_error_of_permit_has_its_message_and_the_usage_line_of_permit",
    ) {
        return;
    }
    let cwd = case_folder();
    let cases: [(&[&str], &str, &str); 6] = [
        (
            &["permit"],
            "hbs: missing argument: <permit-command>",
            "hbs: 빠진 인자: <permit-command>",
        ),
        (
            &["permit", "show"],
            "hbs: unknown argument: show",
            "hbs: 알 수 없는 인자: show",
        ),
        (
            &["permit", "list", "extra"],
            "hbs: unknown argument: extra",
            "hbs: 알 수 없는 인자: extra",
        ),
        (
            &["permit", "list", "--format"],
            "hbs: missing argument: --format",
            "hbs: 빠진 인자: --format",
        ),
        (
            &["permit", "list", "--format", "json"],
            "hbs: invalid value for --format: json",
            "hbs: --format의 값이 올바르지 않다: json",
        ),
        (
            &["permit", "list", "--format", "csv", "--format", "csv"],
            "hbs: argument specified twice: --format",
            "hbs: 두 번 쓴 인자: --format",
        ),
    ];
    for lang in LANGS {
        for (args, english, korean) in cases {
            let args: Vec<_> = args.iter().map(|arg| os(arg)).collect();
            let ran = hbs(exe(), lang, &args, &cwd);
            assert_eq!(ran.exit_code, Some(2), "{lang:?} {args:?}");
            assert!(ran.stdout.is_empty(), "{lang:?} {args:?}");
            assert_eq!(
                support::lines_of(&ran.stderr),
                [
                    pick(lang, english, korean),
                    pick(
                        lang,
                        "Usage: hbs permit list [--format csv]",
                        "사용법: hbs permit list [--format csv]"
                    )
                ],
                "{lang:?} {args:?}"
            );
        }
    }
}

/// Two hand-written grants: one whose expiry (the epoch) has passed whatever the clock says, one
/// whose expiry no date of the system time type can hold and is not passed, with a test bundle
/// and the watchdog exception.
const TWO: &str = r#"{"store_revision":1,"grants":[
{"permit_name":"passed_permit","safety_fingerprint":"sha256:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb","bench_name":"example_bench","profile_name":"example_profile","identity_snapshot":[{"device_name":"supply","identity_check":{"identity_variant":"matched"},"identity_report":{"identity_variant":"fields","pairs":[["serial","EXAMPLE0001"]]}}],"test_bundle_digest":null,"expires_utc_seconds":0,"allow_without_watchdog":false},
{"permit_name":"open_permit","safety_fingerprint":"sha256:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb","bench_name":"example_bench","profile_name":"board_b","identity_snapshot":[{"device_name":"scope","identity_check":{"identity_variant":"unverifiable"},"identity_report":{"identity_variant":"no_query"}}],"test_bundle_digest":"sha256:cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc","expires_utc_seconds":9223372036854775807,"allow_without_watchdog":true}
]}"#;

fn listed(
    root: &StoreRoot,
    format: PermitListFormat,
) -> (Result<PermitListCode, hbs_cli::CliError>, String, String) {
    let mut out = Vec::new();
    let mut err = Vec::new();
    let code = permit_list(&PermitListRequest { format }, root, &mut out, &mut err);
    (code, text(&out), text(&err))
}

/// The library lists a hand permit file under the case folder, read only: the lines of a person
/// (the worker's console language is Korean) and the CSV rows; no folder is the line of no
/// permit and stays no folder; a file of an unknown revision is the PC store line and exit 2,
/// with nothing on the output. The slips: an expired permit shown as usable or the reverse, a
/// date made up for an expiry no date holds, a binding left out, a store error turned into no
/// permit, and a listing that writes.
#[test]
fn the_library_lists_a_hand_permit_file_and_says_a_store_it_cannot_read() {
    if supervised(
        "fx_cli2::permits::the_library_lists_a_hand_permit_file_and_says_a_store_it_cannot_read",
    ) {
        return;
    }
    let case = case_folder();
    let absent = StoreRoot::new(case.join("없는 저장소")).unwrap();
    let (code, out, err) = listed(&absent, PermitListFormat::Text);
    assert_eq!(code, Ok(PermitListCode::Listed));
    assert_eq!(out, "이 PC에 무인 실행 허가 없음\n");
    assert!(err.is_empty(), "{err}");
    assert!(!absent.as_path().exists());

    let root = StoreRoot::new(case.join("저장소")).unwrap();
    fs::create_dir_all(root.as_path()).unwrap();
    let file = root.as_path().join("permits.json");
    fs::write(&file, TWO).unwrap();
    let bundle = format!("sha256:{}", "c".repeat(64));
    let (code, out, err) = listed(&root, PermitListFormat::Text);
    assert_eq!(code, Ok(PermitListCode::Listed), "{err}");
    assert!(err.is_empty(), "{err}");
    assert_eq!(
        out,
        format!(
            "이 PC의 무인 실행 허가: 2개\n\
             passed_permit · 만료 1970-01-01 00:00:00 UTC · 만료 시각 지남 · 벤치 example_bench · DUT 프로필 example_profile · 장비 supply(일치) · 테스트 묶음 없음\n\
             open_permit · 만료 UTC 초 9223372036854775807 · 만료 시각 전 · 벤치 example_bench · DUT 프로필 board_b · 장비 scope(확인할 수 없음) · 테스트 묶음 {bundle} · 워치독 없는 무인 실행 허용\n"
        )
    );
    let (code, out, err) = listed(&root, PermitListFormat::Csv);
    assert_eq!(code, Ok(PermitListCode::Listed), "{err}");
    assert_eq!(
        out,
        format!(
            "{HEADER}\
             1,passed_permit,1970-01-01T00:00:00Z,0,true,example_bench,example_profile,supply=matched,,false\r\n\
             1,open_permit,,9223372036854775807,false,example_bench,board_b,scope=unverifiable,{bundle},true\r\n"
        )
    );
    assert_eq!(fs::read_to_string(&file).unwrap(), TWO);
    assert_eq!(fs::read_dir(root.as_path()).unwrap().count(), 1);

    fs::write(&file, r#"{"store_revision":2,"grants":[]}"#).unwrap();
    let (code, out, err) = listed(&root, PermitListFormat::Text);
    assert!(
        matches!(code, Err(hbs_cli::CliError::Machine(_))),
        "{code:?}"
    );
    assert_eq!(code.map_err(|error| error.exit_code() as u8), Err(2));
    assert!(out.is_empty(), "{out}");
    assert_eq!(
        support::lines_of(err.as_bytes()),
        [format!(
            "hbs: PC 저장소: 쓸 수 없음({}: 이 버전이 모르는 값 2)",
            file.display()
        )]
    );
}
