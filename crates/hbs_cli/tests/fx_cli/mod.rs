//! Package FX-CLI (FR judgment 96): the words this package fixed, held against the real
//! `hbs.exe` with no `--lang`, with `--lang en` and with `--lang ko` (the brief's acceptance).
//! Each case names the finding and the slip it catches: a Korean-only text in an English run
//! (or the reverse), a stage word of development, a Rust `Debug` form, and the old words.

use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};

use hbs_testkit::{Bounded, run_bounded};

use crate::support::{self, PROGRAM, Simulator, case_folder, supervised};

/// The three selections: none (English), English, Korean.
const LANGS: [Option<&str>; 3] = [None, Some("en"), Some("ko")];

/// `hbs.exe` with `args` after the `--lang` selection, in `cwd`.
fn hbs(exe: &Path, lang: Option<&str>, args: &[&OsString], cwd: &Path) -> Bounded {
    support::assert_user_place_holds_nothing();
    let mut all = Vec::<OsString>::new();
    if let Some(code) = lang {
        all.extend([OsString::from("--lang"), OsString::from(code)]);
    }
    all.extend(args.iter().map(|arg| (*arg).clone()));
    run_bounded(exe, &all, cwd, b"", PROGRAM)
}

fn os(text: &str) -> OsString {
    OsString::from(text)
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8(bytes.to_vec()).unwrap()
}

/// The words of `english` without a selection and with `en`, of `korean` with `ko`.
fn pick<'a>(lang: Option<&str>, english: &'a str, korean: &'a str) -> &'a str {
    if lang == Some("ko") { korean } else { english }
}

/// The one refusal line of the record of the one run in `out`.
fn refusal(out: &Path) -> hbs_record::Refused {
    let folder = support::run_folder(out);
    let record = hbs_run_store::read_run(&folder).unwrap();
    let mut refused = record
        .events
        .into_iter()
        .filter_map(|event| match event.body {
            hbs_record::EventBody::Refused(refused) => Some(refused),
            _ => None,
        });
    let one = refused.next().unwrap();
    assert!(refused.next().is_none());
    one
}

/// An install with the real simulator and the scenario project beside it.
fn layout(case: &Path) -> (PathBuf, PathBuf) {
    let exe = support::install(&case.join("설치"), Simulator::Real);
    let project = support::project(&case.join("프로젝트"));
    (exe, project)
}

/// FR-VER-11: `hbs help` and `hbs --help` show the commands and every usage line on stdout and
/// end with 0. Before the fix both were an unknown argument with the usage line of `run` and 2.
/// FX-CLI3 (FX-CLI2 request 1): the list and the lines name `permit` too, after `safe`. Every
/// line is held whole, so a command left out of the list, a usage line missing or out of its
/// place, or a line of the other language is caught. Before FX-CLI3 there were 11 lines and no
/// `permit`; package CSVD (ADR 0056) added `convert` after `export`, 13 lines.
#[test]
fn help_shows_every_command_and_usage_line_in_the_chosen_language() {
    if supervised("fx_cli::help_shows_every_command_and_usage_line_in_the_chosen_language") {
        return;
    }
    let cwd = case_folder();
    let exe = Path::new(env!("CARGO_BIN_EXE_hbs"));
    for lang in LANGS {
        let english = [
            "Usage: hbs [--lang en|ko] <command>",
            "Commands: run, fmt, check, plan, export, convert, engine, pack, probe, safe, permit, help",
            run_usage(lang),
            "Usage: hbs fmt <file.hbt>... [--check]",
            "Usage: hbs check <test.hbt>... (--dut <file.dut.toml>)... [--test <id or title>]... [--tag <tag>]... | --bench <file> | --suite <suite file> [--dut <file.dut.toml>]...",
            "Usage: hbs plan <test.hbt> --dut <file.dut.toml> [--test <id or title>]... [--tag <tag>]... | --suite <suite file> [--dut <file.dut.toml>]",
            // FX-MEAS2: the line report of FX-MEAS too.
            "Usage: hbs export <run-folder>... --format junit|csv|csv-lines",
            // CSVD (ADR 0056): the conversion of a CSV test file.
            "Usage: hbs convert <test.csv> <new.hbt> [--draft]",
            "Usage: hbs engine",
            "Usage: hbs pack test <folder> | enable <folder> [--interpreter <absolute path>] | dev <project pack folder> [--interpreter <absolute path>] | disable <pack id> | list [<project folder>] | digest <folder or zip> | install <folder or zip> --expect <digest>",
            "Usage: hbs probe --bench <file> [--redacted]",
            "Usage: hbs safe --bench <file>",
            "Usage: hbs permit list [--format csv]",
        ];
        let korean = [
            "사용법: hbs [--lang en|ko] <명령>",
            "명령: run, fmt, check, plan, export, convert, engine, pack, probe, safe, permit, help",
            run_usage(lang),
            "사용법: hbs fmt <file.hbt>... [--check]",
            "사용법: hbs check <test.hbt>... (--dut <file.dut.toml>)... [--test <id 또는 제목>]... [--tag <태그>]... | --bench <파일> | --suite <묶음 파일> [--dut <file.dut.toml>]...",
            "사용법: hbs plan <test.hbt> --dut <file.dut.toml> [--test <id 또는 제목>]... [--tag <태그>]... | --suite <묶음 파일> [--dut <file.dut.toml>]",
            "사용법: hbs export <실행 폴더>... --format junit|csv|csv-lines",
            "사용법: hbs convert <test.csv> <new.hbt> [--draft]",
            "사용법: hbs engine",
            "사용법: hbs pack test <폴더> | enable <폴더> [--interpreter <절대 경로>] | dev <프로젝트 팩 폴더> [--interpreter <절대 경로>] | disable <팩 id> | list [<프로젝트 폴더>] | digest <폴더 또는 zip> | install <폴더 또는 zip> --expect <다이제스트>",
            "사용법: hbs probe --bench <파일> [--redacted]",
            "사용법: hbs safe --bench <파일>",
            "사용법: hbs permit list [--format csv]",
        ];
        let expected = if lang == Some("ko") { korean } else { english };
        for word in ["help", "--help"] {
            let ran = hbs(exe, lang, &[&os(word)], &cwd);
            assert_eq!(ran.exit_code, Some(0), "{lang:?} {word}");
            assert!(ran.stderr.is_empty(), "{lang:?} {word}");
            assert_eq!(support::lines_of(&ran.stdout), expected, "{lang:?} {word}");
        }
    }
}

/// FX-CLI3 (FX-CLI2 request 1): no command at all is a usage error whose message names every
/// command, `permit` among them, in the chosen language, followed by the usage line of `run`;
/// stdout is empty and the code is 2. Before FX-CLI3 the list had no `permit`.
#[test]
fn no_command_names_every_command_in_the_chosen_language() {
    if supervised("fx_cli::no_command_names_every_command_in_the_chosen_language") {
        return;
    }
    let cwd = case_folder();
    let exe = Path::new(env!("CARGO_BIN_EXE_hbs"));
    for lang in LANGS {
        let ran = hbs(exe, lang, &[], &cwd);
        assert_eq!(ran.exit_code, Some(2), "{lang:?}");
        assert!(ran.stdout.is_empty(), "{lang:?}");
        assert_eq!(
            text(&ran.stderr),
            format!(
                "{}\n{}\n",
                pick(
                    lang,
                    "hbs: missing command. Available commands: run, fmt, check, plan, export, convert, engine, pack, probe, safe, permit, help",
                    "hbs: 명령이 없다. 명령은 run, fmt, check, plan, export, convert, engine, pack, probe, safe, permit, help이다"
                ),
                run_usage(lang)
            ),
            "{lang:?}"
        );
    }
}

/// The usage line of `run` (FR-FNB-22): the whole command line of design 7, `--dut` once or more
/// since FX-PROF (judgment D-28, `hbs_cli.md` 20.3.1).
fn run_usage(lang: Option<&str>) -> &'static str {
    if lang == Some("ko") {
        "사용법: hbs run <test.hbt>... (--dut <file.dut.toml>)... (--simulated | --bench <파일> --arm <허가 id>) --out <폴더> [--test <id 또는 제목>]... [--tag <태그>]... [--image <이름>=<경로>]... [--require verified] | --suite <묶음 파일> [--dut <file.dut.toml>]... (--simulated | --bench <파일> --arm <허가 id>) --out <폴더> [--image <이름>=<경로>]... [--require verified]"
    } else {
        "Usage: hbs run <test.hbt>... (--dut <file.dut.toml>)... (--simulated | --bench <file> --arm <permit id>) --out <folder> [--test <id or title>]... [--tag <tag>]... [--image <name>=<path>]... [--require verified] | --suite <suite file> [--dut <file.dut.toml>]... (--simulated | --bench <file> --arm <permit id>) --out <folder> [--image <name>=<path>]... [--require verified]"
    }
}

/// FR-FNB-22: a permit with `--simulated` is a conflict, and the usage line after it names the
/// bench, the permit, the image and the requirement. Before the fix the error was a missing
/// `--bench` and the usage line had none of them.
#[test]
fn a_permit_with_a_simulated_run_is_a_conflict_with_the_whole_usage_line() {
    if supervised("fx_cli::a_permit_with_a_simulated_run_is_a_conflict_with_the_whole_usage_line") {
        return;
    }
    let cwd = case_folder();
    let exe = Path::new(env!("CARGO_BIN_EXE_hbs"));
    let args = [
        "run",
        "a.hbt",
        "--dut",
        "d.dut.toml",
        "--simulated",
        "--arm",
        "p",
    ]
    .map(os);
    for lang in LANGS {
        let ran = hbs(exe, lang, &args.iter().collect::<Vec<_>>(), &cwd);
        assert_eq!(ran.exit_code, Some(2), "{lang:?}");
        assert_eq!(
            text(&ran.stderr),
            format!(
                "{}\n{}\n",
                pick(
                    lang,
                    "hbs: conflicting arguments: --simulated, --arm",
                    "hbs: 함께 쓸 수 없는 인자: --simulated, --arm"
                ),
                run_usage(lang)
            ),
            "{lang:?}"
        );
    }
}

/// FR-VER-14: a file without tests checks nothing and says so on stdout; the code stays the
/// check's. Before the fix nothing was written.
#[test]
fn a_check_without_tests_says_that_no_test_was_checked() {
    if supervised("fx_cli::a_check_without_tests_says_that_no_test_was_checked") {
        return;
    }
    let case = case_folder();
    let (exe, project) = layout(&case);
    let args = [
        project.join("tests").join("nothing.hbt").into_os_string(),
        os("--dut"),
        project
            .join("duts")
            .join("board_a.dut.toml")
            .into_os_string(),
    ];
    for lang in LANGS {
        let mut all = vec![os("check")];
        all.extend(args.iter().cloned());
        let ran = hbs(&exe, lang, &all.iter().collect::<Vec<_>>(), &case);
        assert_eq!(ran.exit_code, Some(0), "{lang:?}: {}", text(&ran.stderr));
        assert_eq!(
            text(&ran.stdout),
            pick(
                lang,
                "[Static check] No tests checked\n",
                "[정적 검사] 검사한 테스트 없음\n"
            ),
            "{lang:?}"
        );
    }
}

/// A run of the scenario project's `test` with `extra` options into a fresh `--out`.
fn run(
    exe: &Path,
    project: &Path,
    test: &str,
    extra: &[OsString],
    lang: Option<&str>,
    out: &Path,
) -> Bounded {
    let mut all = vec![
        os("run"),
        project.join("tests").join(test).into_os_string(),
        os("--dut"),
        project
            .join("duts")
            .join("board_a.dut.toml")
            .into_os_string(),
        os("--simulated"),
        os("--out"),
        out.as_os_str().to_owned(),
    ];
    all.extend(extra.iter().cloned());
    hbs(exe, lang, &all.iter().collect::<Vec<_>>(), project)
}

/// FR-VER-2, FR-ALL-08, FR-VER-9: a plan the static check refuses is said with that stage's
/// word and one diagnostic in the singular; the record says `static_check` too. Before the fix
/// the line said that preflight refused the plan, with "1 diagnostics".
#[test]
fn a_statically_refused_run_names_the_static_check_with_one_diagnostic() {
    if supervised("fx_cli::a_statically_refused_run_names_the_static_check_with_one_diagnostic") {
        return;
    }
    let case = case_folder();
    let (exe, project) = layout(&case);
    for (index, lang) in LANGS.into_iter().enumerate() {
        let out = case.join(format!("기록 {index}"));
        let ran = run(&exe, &project, "limit_static.hbt", &[], lang, &out);
        assert_eq!(ran.exit_code, Some(2), "{lang:?}");
        let lines = support::lines_of(&ran.stderr);
        assert_eq!(
            lines.last().map(String::as_str),
            Some(pick(
                lang,
                "hbs: static check refused the plan (1 diagnostic). Tests did not run",
                "hbs: 정적 검사가 계획을 거부했다(진단 1개). 테스트를 돌리지 않았다"
            )),
            "{lang:?}: {lines:?}"
        );
        let refused = refusal(&out);
        assert_eq!(refused.stage, hbs_record::RefusalStage::StaticCheck);
    }
}

/// FR-ALL-18, FR-VER-5, FR-FNB-24, FR-GAP-6: `--require verified` is refused with the fact in
/// the chosen language and no stage of development; the record keeps the option alone. Before
/// the fix the reason was the Korean "3단계에는 실장비 검증 증거가 없음" in every language,
/// in the record too.
#[test]
fn a_required_verification_is_refused_with_the_fact_in_the_chosen_language() {
    if supervised("fx_cli::a_required_verification_is_refused_with_the_fact_in_the_chosen_language")
    {
        return;
    }
    let case = case_folder();
    let (exe, project) = layout(&case);
    for (index, lang) in LANGS.into_iter().enumerate() {
        let out = case.join(format!("기록 {index}"));
        let ran = run(
            &exe,
            &project,
            "pass.hbt",
            &[os("--require"), os("verified")],
            lang,
            &out,
        );
        assert_eq!(ran.exit_code, Some(2), "{lang:?}");
        let said = text(&ran.stderr);
        let line = pick(
            lang,
            "hbs: [Preflight] verification-unavailable: --require verified (no driver of this run is verified on real equipment: this version records only the levels Declared and Matches own simulation)",
            "hbs: [사전 점검] verification-unavailable: --require verified (이 실행의 드라이버 가운데 실장비에서 검증된 것이 없다. 이 판이 기록하는 수준은 선언됨과 자기 시뮬레이션과 일치뿐이다)",
        );
        assert!(said.lines().any(|l| l == line), "{lang:?}: {said}");
        assert!(
            !said.contains("3단계") && !said.contains("stage 3"),
            "{said}"
        );
        let refused = refusal(&out);
        assert_eq!(refused.stage, hbs_record::RefusalStage::Preflight);
        let subjects: Vec<_> = refused
            .preflight
            .iter()
            .map(|r| r.subject.as_str())
            .collect();
        assert_eq!(subjects, ["--require verified"]);
    }
}

/// FR-FNB-15, FR-VER-5: an image the profile does not declare is said in the chosen language.
/// Before the fix the reason was Korean in every language.
#[test]
fn an_undeclared_image_override_is_said_in_the_chosen_language() {
    if supervised("fx_cli::an_undeclared_image_override_is_said_in_the_chosen_language") {
        return;
    }
    let case = case_folder();
    let (exe, project) = layout(&case);
    for (index, lang) in LANGS.into_iter().enumerate() {
        let out = case.join(format!("기록 {index}"));
        let ran = run(
            &exe,
            &project,
            "pass.hbt",
            &[os("--image"), os("app=app.elf")],
            lang,
            &out,
        );
        assert_eq!(ran.exit_code, Some(2), "{lang:?}");
        assert_eq!(
            support::lines_of(&ran.stderr).last().map(String::as_str),
            Some(pick(
                lang,
                "hbs: --image: Unavailable (the profile declares no image app)",
                "hbs: --image: 쓸 수 없음(프로필에 없는 이미지: app)"
            )),
            "{lang:?}"
        );
        assert!(!out.exists(), "no run folder");
    }
}

/// FR-ALL-18: a test file one byte over its input limit is said in the chosen language. Before
/// the fix the limit's words were Korean in every language.
#[test]
fn an_input_over_its_limit_is_said_in_the_chosen_language() {
    if supervised("fx_cli::an_input_over_its_limit_is_said_in_the_chosen_language") {
        return;
    }
    let case = case_folder();
    let (exe, project) = layout(&case);
    let big = project.join("tests").join("big.hbt");
    fs::write(&big, vec![b'#'; 2_097_153]).unwrap();
    for lang in LANGS {
        let args = [
            os("check"),
            big.clone().into_os_string(),
            os("--dut"),
            project
                .join("duts")
                .join("board_a.dut.toml")
                .into_os_string(),
        ];
        let ran = hbs(&exe, lang, &args.iter().collect::<Vec<_>>(), &case);
        assert_eq!(ran.exit_code, Some(2), "{lang:?}");
        let expected = if lang == Some("ko") {
            format!(
                "hbs: {}: 파일을 읽지 못했다: 쓸 수 없음(입력 한도): 크기 2097153바이트, 한도 2097152바이트",
                big.display()
            )
        } else {
            format!(
                "hbs: {}: could not read file: Unavailable (input limit): size 2097153 bytes, limit 2097152 bytes",
                big.display()
            )
        };
        assert!(
            support::lines_of(&ran.stderr).contains(&expected),
            "{lang:?}: {}",
            text(&ran.stderr)
        );
    }
}

/// Package FU-LIM (acceptance 2): a DUT profile's farther layer over its byte limit and its
/// procedure file over its line limit are said in the chosen language by `check` and by `run`,
/// with the file, in the words of 8.2's `Input(Read)` row; exit 2 and no run folder. Written by
/// hand. Catches the limit said in one language whatever `--lang` chose, the path left out,
/// the system's words named, and a command whose load says it otherwise.
#[test]
fn a_profile_layer_and_a_procedure_file_over_their_limits_are_said_in_the_chosen_language() {
    if supervised(
        "fx_cli::a_profile_layer_and_a_procedure_file_over_their_limits_are_said_in_the_chosen_language",
    ) {
        return;
    }
    let case = case_folder();
    let (exe, project) = layout(&case);
    let duts = project.join("duts");
    let test = project.join("tests").join("budget.hbt");
    fs::write(&test, "test Budget\n  wait 1 ms\n").unwrap();
    fs::write(
        duts.join("leaf.dut.toml"),
        "schema = 1\nname = \"leaf\"\nextends = \"big\"\n",
    )
    .unwrap();
    let big = duts.join("big.dut.toml");
    let mut bytes = b"schema = 1\nname = \"big\"\n".to_vec();
    while bytes.len() < 2_097_153 {
        bytes.push(if bytes.len() % 1024 == 1023 {
            b'\n'
        } else {
            b'#'
        });
    }
    fs::write(&big, bytes).unwrap();
    fs::write(
        duts.join("proc.dut.toml"),
        "schema = 1\nname = \"proc\"\nprocedures = \"long.hbt\"\n",
    )
    .unwrap();
    let long = duts.join("long.hbt");
    fs::write(&long, format!("group go\n#{}\n", "a".repeat(65_536))).unwrap();
    let cases = [
        (
            "leaf.dut.toml",
            format!(
                "hbs: {}: could not read file: Unavailable (input limit): size 2097153 bytes, limit 2097152 bytes",
                big.display()
            ),
            format!(
                "hbs: {}: 파일을 읽지 못했다: 쓸 수 없음(입력 한도): 크기 2097153바이트, 한도 2097152바이트",
                big.display()
            ),
        ),
        (
            "proc.dut.toml",
            format!(
                "hbs: {}: could not read file: Unavailable (input limit): line 2 is 65537 bytes, limit 65536 bytes",
                long.display()
            ),
            format!(
                "hbs: {}: 파일을 읽지 못했다: 쓸 수 없음(입력 한도): 2행 길이 65537바이트, 한도 65536바이트",
                long.display()
            ),
        ),
    ];
    for (index, (profile, english, korean)) in cases.iter().enumerate() {
        let dut = duts.join(profile).into_os_string();
        for lang in LANGS {
            let out = case.join(format!("기록 {index} {}", lang.unwrap_or("none")));
            let check = [
                os("check"),
                test.clone().into_os_string(),
                os("--dut"),
                dut.clone(),
            ];
            let run = [
                os("run"),
                test.clone().into_os_string(),
                os("--dut"),
                dut.clone(),
                os("--simulated"),
                os("--out"),
                out.clone().into_os_string(),
            ];
            for args in [&check[..], &run[..]] {
                let ran = hbs(&exe, lang, &args.iter().collect::<Vec<_>>(), &project);
                assert_eq!(ran.exit_code, Some(2), "{profile} {lang:?} {:?}", args[0]);
                assert_eq!(
                    support::lines_of(&ran.stderr).last().map(String::as_str),
                    Some(pick(lang, english, korean)),
                    "{profile} {lang:?} {:?}: {}",
                    args[0],
                    text(&ran.stderr)
                );
            }
            assert!(!out.exists(), "no run folder");
        }
    }
}

/// FR-VER-3: a run folder longer than a process can start in is refused before it is made,
/// with the length and the limit. Before the fix the folder was made and the simulator's
/// launch failed with the system's "directory name is invalid".
#[test]
fn a_run_folder_too_long_for_the_simulator_is_refused_before_it_is_made() {
    if supervised("fx_cli::a_run_folder_too_long_for_the_simulator_is_refused_before_it_is_made") {
        return;
    }
    let case = case_folder();
    let (exe, project) = layout(&case);
    use std::os::windows::ffi::OsStrExt;
    let base = std::path::absolute(&case).unwrap();
    let used = base.as_os_str().encode_wide().count() + 1;
    // A parent whose run folder (parent, `\`, 25 characters) is 259 characters long.
    let parent = base.join("x".repeat(259 - 26 - used));
    let units = parent.as_os_str().encode_wide().count() + 26;
    assert_eq!(units, 259);
    for lang in LANGS {
        let ran = run(&exe, &project, "pass.hbt", &[], lang, &parent);
        assert_eq!(ran.exit_code, Some(2), "{lang:?}");
        assert_eq!(
            support::lines_of(&ran.stderr).last().map(String::as_str),
            Some(pick(
                lang,
                "hbs: --out: Unavailable (the run folder would be 259 characters long; the simulator cannot start in a folder longer than 258)",
                "hbs: --out: 쓸 수 없음(실행 폴더가 259자가 된다. 시뮬레이터는 258자보다 긴 폴더에서 시작하지 못한다)"
            )),
            "{lang:?}: {}",
            text(&ran.stderr)
        );
        assert!(!parent.exists(), "no folder is made");
    }
}

/// FR-FNB-21, FR-FNB-15: `hbs pack enable` whose confirmation is not the pack id says that it
/// recorded nothing, in the chosen language, and ends with 1; the input ending before a line is
/// its own words. Before the fix it ended silently.
#[test]
fn a_pack_enable_without_the_pack_id_says_nothing_was_recorded() {
    if supervised("fx_cli::a_pack_enable_without_the_pack_id_says_nothing_was_recorded") {
        return;
    }
    let case = case_folder();
    let (exe, _) = layout(&case);
    let project = case.join("팩 프로젝트");
    support::copy_tree(&support::in_repository("fixtures/s3/demo"), &project);
    let pack = project.join(".hbstudio").join("packs").join("demo");
    for (input, ended) in [(&b"other\n"[..], false), (&b"demo"[..], true)] {
        for lang in LANGS {
            support::assert_user_place_holds_nothing();
            let mut all = Vec::<OsString>::new();
            if let Some(code) = lang {
                all.extend([os("--lang"), os(code)]);
            }
            all.extend([os("pack"), os("enable"), pack.clone().into_os_string()]);
            let ran = run_bounded(&exe, &all, &case, input, PROGRAM);
            assert_eq!(ran.exit_code, Some(1), "{lang:?}: {}", text(&ran.stderr));
            let expected = match (lang == Some("ko"), ended) {
                (false, false) => {
                    "hbs: Pack demo: permission not recorded: the line read is not the pack id"
                }
                (false, true) => {
                    "hbs: Pack demo: permission not recorded: the input ended before a line with the pack id"
                }
                (true, false) => "hbs: 팩 demo: 허용을 기록하지 않았다: 읽은 줄이 팩 id가 아니다",
                (true, true) => {
                    "hbs: 팩 demo: 허용을 기록하지 않았다: 팩 id의 줄 전에 입력이 끝났다"
                }
            };
            assert_eq!(text(&ran.stderr), format!("{expected}\n"), "{lang:?}");
            // FR-FNB-16: the run declaration is no Debug form.
            assert!(
                !text(&ran.stdout).contains("RunSpec"),
                "{}",
                text(&ran.stdout)
            );
        }
    }
}

/// FR-FNB-16, FR-VER-6, FR-FNB-15: a pack whose manifest is not TOML is refused by `hbs pack
/// test` with the place and the parser's words, in the chosen language, never a Debug form.
/// Before the fix the reason was `Syntax { range: Some(ByteRange { .. }), .. }`.
#[test]
fn a_pack_manifest_that_is_not_toml_is_said_with_its_place() {
    if supervised("fx_cli::a_pack_manifest_that_is_not_toml_is_said_with_its_place") {
        return;
    }
    let case = case_folder();
    let (exe, _) = layout(&case);
    let pack = case.join("깨진 팩");
    fs::create_dir_all(&pack).unwrap();
    fs::write(pack.join("pack.toml"), "id = \"broken\"\nname = \"x\n").unwrap();
    for lang in LANGS {
        let args = [os("pack"), os("test"), pack.clone().into_os_string()];
        let ran = hbs(&exe, lang, &args.iter().collect::<Vec<_>>(), &case);
        assert_eq!(ran.exit_code, Some(2), "{lang:?}");
        let said = text(&ran.stderr);
        let head = pick(lang, "hbs: Pack ", "hbs: 팩 ");
        let middle = pick(lang, ": Unavailable (2:", ": 쓸 수 없음(2:");
        let expected = format!(
            "{head}{}{middle}",
            std::path::absolute(&pack)
                .unwrap()
                .join("pack.toml")
                .display()
        );
        assert!(said.starts_with(&expected), "{lang:?}: {said}");
        let words = pick(lang, ": invalid TOML: ", ": TOML이 아니다: ");
        assert!(said.contains(words), "{lang:?}: {said}");
        assert!(
            !said.contains("Syntax {") && !said.contains("ByteRange"),
            "{said}"
        );
    }
}

/// FR-VER-4 (the record's part): a model whose rule draws a value of another dimension on an
/// input of its role's twin makes the simulator refuse to serve and say why on its stderr; the
/// run's `handshake_failed` fault keeps those words in its detail. Before the fix the fault held
/// only `stdout_closed` and the cause was nowhere in the record.
///
/// The preflight holds the roles the model names against the profile (`model-role-unknown`)
/// and the names it gives the twins against the twins (`model-name-unknown`, FX-MRG request 2,
/// package FX-ENG3), not the kinds and units of its values: a draw of millivolts on the input
/// `current` reaches the simulator, which refuses to build the world with it (a draw on an
/// input the twin lacks, this test's input before, is preflight's now:
/// `fx_eng3::a_model_name_the_twin_lacks_is_refused_before_the_simulator_starts`).
#[test]
fn a_simulator_that_refuses_to_serve_leaves_its_words_in_the_fault() {
    if supervised("fx_cli::a_simulator_that_refuses_to_serve_leaves_its_words_in_the_fault") {
        return;
    }
    let case = case_folder();
    let (exe, project) = layout(&case);
    let model = project.join("duts").join("board_a.sim.toml");
    let text = fs::read_to_string(&model).unwrap();
    let drawn = r#"draw = { role = "main", current = "250 mA" }"#;
    assert!(text.contains(drawn), "{text}");
    fs::write(
        &model,
        text.replace(drawn, r#"draw = { role = "main", current = "250 mV" }"#),
    )
    .unwrap();
    let out = case.join("기록");
    let ran = run(&exe, &project, "pass.hbt", &[], None, &out);
    assert_eq!(ran.exit_code, Some(2), "{}", self::text(&ran.stderr));
    let record = hbs_run_store::read_run(&support::run_folder(&out)).unwrap();
    let faults: Vec<_> = record
        .events
        .iter()
        .filter_map(|event| match &event.body {
            hbs_record::EventBody::Fault(fault) => Some(fault),
            _ => None,
        })
        .collect();
    let [fault] = faults.as_slice() else {
        panic!("one fault: {faults:?}")
    };
    assert_eq!(fault.kind, hbs_record::FaultKind::HandshakeFailed);
    let detail = fault.detail.as_ref().unwrap();
    let words = detail.text.as_deref().unwrap_or_default();
    assert!(words.contains("current"), "{detail:?}");
    assert!(words.starts_with("hbs-sim: "), "{detail:?}");
}
