//! Package CALC-N1 (contract change P2-C, ADR 0059; `hbs_cli.md`, "P2-C · 계산 코드 명령"): the
//! run host of a computed code command, end to end through `hbs run --simulated`. The project is
//! `fixtures/s1/project` with the hand test `fixtures/s11/calc/calc.hbt` and the calc pack's hand
//! manifest `fixtures/s11/calc/pack.toml` in the project place; its program is the replay peer of
//! `hbs_testkit`, which answers from the hand transcript `fixtures/s11/calc/calc.transcript` (the
//! real `hbs-cmd-calc.exe` and the product place are package CALC-N2's). The record is held
//! against the hand record `fixtures/s11/calc/calc.run.jsonl`. As in `fx_simcmd`, a run that
//! starts the command calls the library `hbs.exe` calls, with a scratch PC store that permits
//! the pack; the simulator and the command are real processes.
//!
//! Each case names the old answer it catches.

use std::fs;
use std::path::{Path, PathBuf};

use hbs_catalog::PackPlace;
use hbs_cli::{HostLimits, Install};
use hbs_machine_store::read::{StoreRoot, TrustEntry, TrustRecord};
use hbs_record::version5::ComputedInput;
use hbs_record::{EventBody, ExitCode, LetSource, LineValue, NodePhase, PackItem};
use hbs_schema::{Detail, Origin, UnitTable, Value, Verdict};
use hbs_wire::record::decode_line;

use crate::support::{self, Simulator, case_folder, supervised};

const MANIFEST: &str = include_str!("../../../../fixtures/s11/calc/pack.toml");
const VECTORS: &str = include_str!("../../../../fixtures/s11/calc/calc.vectors.toml");
const TEST: &str = include_str!("../../../../fixtures/s11/calc/calc.hbt");
const TRANSCRIPT: &str = include_str!("../../../../fixtures/s11/calc/calc.transcript");
const VARIANTS: &str = include_str!("../../../../fixtures/s11/calc/variants.lines");
const RECORD: &str = include_str!("../../../../fixtures/s11/calc/calc.run.jsonl");

/// The program of the calc pack, as its manifest lists it.
const PROGRAM_FILE: &str = "bin/hbs-cmd-calc.exe";

/// One case folder: the install, the project with the calc pack whose program answers
/// `script`, and the scratch PC store that permits the pack.
struct Case {
    folder: PathBuf,
    exe: PathBuf,
    project: PathBuf,
    program: PathBuf,
    root: StoreRoot,
    /// The pack digest, the `manifest_sha256` the host greets the program with.
    digest: String,
}

impl Case {
    fn new(folder: &Path, test: &str, script: &str) -> Case {
        let exe = support::frozen_install(&folder.join("install"), Simulator::Real);
        let project = folder.join("project");
        support::copy_tree(&support::in_repository("fixtures/s1/project"), &project);
        fs::write(
            project.join("hbstudio.toml"),
            "schema = 1\n\n[pack]\ncalc = \"=1.0.0\"\n",
        )
        .unwrap();
        fs::write(project.join("tests").join("calc.hbt"), test).unwrap();
        let pack = project.join(".hbstudio").join("packs").join("calc");
        fs::create_dir_all(pack.join("bin")).unwrap();
        fs::create_dir_all(pack.join("vectors")).unwrap();
        fs::write(pack.join("pack.toml"), MANIFEST).unwrap();
        fs::write(pack.join("vectors").join("calc.vectors.toml"), VECTORS).unwrap();
        let program = pack.join("bin").join("hbs-cmd-calc.exe");
        fs::copy(support::built("hbs-peer.exe"), &program).unwrap();
        let digest = hbs_files::pack_digest(&[
            ("pack.toml".into(), hbs_files::digest(MANIFEST.as_bytes())),
            (
                PROGRAM_FILE.into(),
                hbs_files::digest(&fs::read(&program).unwrap()),
            ),
            (
                "vectors/calc.vectors.toml".into(),
                hbs_files::digest(VECTORS.as_bytes()),
            ),
        ]);
        fs::write(
            hbs_testkit::peer::script_path(&program),
            script.replace("@HASH@", digest.hex()),
        )
        .unwrap();
        let root = StoreRoot::new(folder.join("machine")).unwrap();
        hbs_machine_store::fixtures::write_trust(
            &root,
            &TrustRecord {
                entries: vec![TrustEntry {
                    pack: hbs_schema::fixtures::type_name("calc"),
                    version: hbs_bench::Version {
                        major: 1,
                        minor: 0,
                        patch: 0,
                    },
                    place: PackPlace::Project,
                    digest: digest.clone(),
                    interpreter: None,
                    development_folder: None,
                }],
            },
        )
        .unwrap();
        Case {
            folder: folder.to_path_buf(),
            exe,
            project,
            program,
            root,
            digest: digest.hex().to_owned(),
        }
    }

    /// `hbs run tests/calc.hbt --dut duts/board_a.dut.toml --simulated --out <runs>` through the
    /// library with this case's PC store: the exit code, the result lines, the error stream and
    /// the run folder.
    fn run(&self) -> (ExitCode, Vec<String>, String, PathBuf) {
        let install = Install::beside(&self.exe)
            .with_user_packs(self.folder.join("user packs"))
            .with_machine_root(self.root.clone());
        let request = support::request(
            &self.project.join("tests").join("calc.hbt"),
            &self.project.join("duts").join("board_a.dut.toml"),
            &self.folder.join("runs"),
        );
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let code = hbs_cli::run(
            &request,
            &install,
            &HostLimits::PRODUCT,
            "example",
            &mut out,
            &mut err,
        );
        let err = String::from_utf8(err).unwrap();
        let Ok(code) = code else {
            panic!("{code:?}: {err}");
        };
        let folder = support::run_folder(&request.out);
        (code, support::lines_of(&out), err, folder)
    }

    /// What the program received, masked as the transcripts are, and what `script` expects.
    fn journal(&self, script: &str) -> (Vec<String>, Vec<String>) {
        let journal = fs::read_to_string(hbs_testkit::peer::journal_path(&self.program)).unwrap();
        let received = support::lf_lines(&journal)
            .into_iter()
            .filter(|line| !line.starts_with(hbs_testkit::peer::JOURNAL_ARG_PREFIX))
            .map(|line| hbs_wire::device::mask_transcript_line(line).unwrap())
            .collect();
        let expected = script
            .lines()
            .filter_map(|line| line.strip_prefix("> "))
            .map(|line| line.replace("@HASH@", &self.digest))
            .collect();
        (received, expected)
    }
}

/// The lines of the hand transcript after its format line.
fn transcript() -> Vec<&'static str> {
    let mut lines = TRANSCRIPT.lines();
    assert!(lines.next().unwrap().starts_with("hbs-transcript 1 "));
    lines.collect()
}

/// The lines of the hand variants after their format line.
fn variants() -> Vec<&'static str> {
    let mut lines = VARIANTS.lines();
    assert_eq!(lines.next(), Some("hbs-lines 1 bundle D"));
    lines.collect()
}

/// The script of the computed difference in which the program, before it answers, asks the host
/// for a reading (the callback of the variants): the greeting and the `command.run` of the hand
/// transcript, the callback, the host's refusal the variants write, and the transcript's result.
fn refused_callback_script() -> String {
    let lines = transcript();
    let variants = variants();
    [
        "hbs-transcript 1 calc: a callback of the computed difference, refused".to_owned(),
        lines[0].to_owned(),
        lines[1].to_owned(),
        lines[2].to_owned(),
        format!("< {}", variants[8]),
        format!("> {}", variants[9]),
        lines[3].to_owned(),
    ]
    .join("\n")
        + "\n"
}

/// The record the run wrote, held against the hand record: the header with the values the
/// hand record leaves to the run (`@REGISTRY@`, `@INPUT@`) and with the calc pack as this case
/// placed it (`@CALC_PACK@`; the product place is CALC-N2's), every other line byte for byte. The
/// hand `let` line (n 9) spells its command as record version 2 does not (the object `{id,
/// output}`, `hbs_wire`'s `computed_lines`): it is held in that spelling, its other bytes as
/// written.
fn assert_calc_record(folder: &Path, digest: &str) {
    let written = support::record_lines(folder);
    let expected = support::lf_lines(RECORD);
    assert_eq!(written.len(), expected.len(), "{written:#?}");
    let units = UnitTable::product();
    let EventBody::Header(head) = decode_line(&written[0], &units).unwrap().value.body else {
        panic!("the first line is no header: {}", written[0]);
    };
    let calc = head
        .packs
        .iter()
        .find_map(|item| match item {
            PackItem::Pack(pack) if pack.id.as_str() == "calc" => Some(pack),
            _ => None,
        })
        .unwrap_or_else(|| panic!("the header names no calc pack: {}", written[0]));
    assert_eq!(calc.digest.as_str(), format!("sha256:{digest}"));
    assert_eq!(
        calc.state, "enabled",
        "a pack of the project place, permitted"
    );
    // The hand header with the run's values in its placeholders, the calc pack's state the one of
    // the place this case put it in: the word after its digest.
    let mut reference = expected[0]
        .replace("@REGISTRY@", head.registry.as_str())
        .replace("@INPUT@", head.input_digest.as_str())
        .replace("@CALC_PACK@", calc.digest.as_str());
    let at = reference.find(calc.digest.as_str()).unwrap();
    let word = at + reference[at..].find("product").unwrap();
    reference.replace_range(word..word + "product".len(), &calc.state);
    assert_eq!(
        hbs_wire::record::mask_header(&written[0]).unwrap(),
        support::archived_header(&reference),
        "the header"
    );
    for (index, (line, hand)) in written.iter().zip(&expected).enumerate().skip(1) {
        if index == 9 {
            assert_calc_let(line, hand);
        } else {
            assert_eq!(line, hand, "record line {index}");
        }
    }
}

/// The `let` of the computed difference: the hand line (n 9) spells its command as no record
/// version does (`hbs_wire`'s `computed_lines` holds that the reader refuses it); the line the
/// run wrote is that `let` in the spelling of record version 2, with its version-5 members.
fn assert_calc_let(line: &str, hand: &str) {
    let units = UnitTable::product();
    assert!(
        decode_line(hand, &units).is_err(),
        "the hand line reads: {hand}"
    );
    let EventBody::Let(binding) = decode_line(line, &units).unwrap().value.body else {
        panic!("not a let line: {line}");
    };
    assert_eq!(binding.name.as_str(), "dv");
    assert_eq!(binding.step.line, 9);
    assert_eq!(
        binding.source,
        LetSource::Command {
            command: "calc.abs_diff@1".to_owned(),
            output: hbs_schema::Name::new("value").unwrap(),
        }
    );
    assert_eq!(binding.origin, Some(Origin::Computed));
    assert_eq!(
        binding.computed_from,
        Some(vec![ComputedInput {
            arg: hbs_schema::Name::new("a").unwrap(),
            origin: Origin::Measured,
        }])
    );
    assert_eq!((binding.evidence, binding.clock), (None, None));
    assert!(
        matches!(&binding.value, LineValue::Known(Value::Quantity(q))
            if q.value.to_string() == "0.1" && q.unit.symbol == "V"),
        "{line}"
    );
}

/// The calc test runs to its verdict on a computed difference: the host greets the program with
/// the pack digest and gives it `command.run` with the arguments of the line; the program's
/// callback (a computed command reaches no device) is refused with `rejected`/`computed_command`
/// byte for byte, and the call goes on to its result; the result (no time, no clock) becomes a
/// `command_value` of the origin `computed` with its input `a` (the measured `$v`), the `let` and
/// the verdict carry it, and the record is the hand record. Exit 0. Catches: a computed output
/// refused for its missing time (the old codec), a callback forwarded to the engine or the guard,
/// a record that drops the inputs or stamps a device time.
#[test]
fn a_computed_difference_runs_to_its_record_and_its_callback_is_refused() {
    if supervised("calc::a_computed_difference_runs_to_its_record_and_its_callback_is_refused") {
        return;
    }
    let script = refused_callback_script();
    let case = Case::new(&case_folder(), TEST, &script);
    let (code, out, err, folder) = case.run();
    assert_eq!(code, ExitCode::Clean, "{err}\n{out:#?}");
    let (received, expected) = case.journal(&script);
    assert_eq!(received, expected, "{err}");
    assert_calc_record(&folder, &case.digest);
}

/// The hand transcript whole: after the difference, a ratio by zero fails with the pack's reason
/// `division_by_zero`. The line errs (`node_error`, phase `command`, the outcome its kind and the
/// reason its text), its `let` holds no value and nothing is made up for it, the check after it is
/// not evaluated (earlier error), and the result line says the reason. Exit 3. Catches: a
/// failure's `detail` lost or taken for an output, a zero recorded for the failed value.
#[test]
fn a_failed_ratio_errs_with_the_packs_reason() {
    if supervised("calc::a_failed_ratio_errs_with_the_packs_reason") {
        return;
    }
    let test = format!(
        "{TEST}\ntest Ratio by zero\n  let r = call calc.ratio a=1V b=0V\n  expect $r <= 100 %\n"
    );
    let case = Case::new(&case_folder(), &test, TRANSCRIPT);
    let (code, out, err, folder) = case.run();
    assert_eq!(code, ExitCode::Errored, "{err}\n{out:#?}");
    let (received, expected) = case.journal(TRANSCRIPT);
    assert_eq!(received, expected, "{err}");
    assert!(
        out.iter().any(|line| line.contains("division_by_zero")),
        "{out:#?}"
    );
    let lines: Vec<EventBody> = hbs_run_store::read_run(&folder)
        .unwrap()
        .events
        .into_iter()
        .map(|event| event.body)
        .collect();
    let errors: Vec<_> = lines
        .iter()
        .filter_map(|line| match line {
            EventBody::NodeError(error) => Some(error),
            _ => None,
        })
        .collect();
    assert_eq!(errors.len(), 1, "{lines:#?}");
    assert_eq!(errors[0].phase, NodePhase::Command);
    assert_eq!(
        errors[0].cause,
        Detail {
            kind: "failed".to_owned(),
            text: Some("division_by_zero".to_owned()),
        }
    );
    assert!(!lines.iter().any(|line| matches!(
        line,
        EventBody::Let(binding) if binding.name.as_str() == "r"
    )));
    assert!(!lines.iter().any(|line| matches!(
        line,
        EventBody::CommandValue(value) if value.command == "calc.ratio@1"
    )));
    let verdicts: Vec<Verdict> = lines
        .iter()
        .filter_map(|line| match line {
            EventBody::Verdict(verdict) => Some(verdict.verdict),
            _ => None,
        })
        .collect();
    assert_eq!(
        verdicts,
        [
            Verdict::Pass,
            Verdict::NotEvaluated(hbs_schema::NotEvaluatedReason::EarlierError)
        ],
        "{lines:#?}"
    );
}
