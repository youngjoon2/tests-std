//! Package P3-AGG (ADR 0061 decision 8): tests that read an aggregate reading run through the real
//! `hbs.exe` and simulator. The hand project is `fixtures/s15/aggregate/project`: the pack `rig`,
//! whose type `rig.counter@1` counts its event reading `seen` over a window, and one test file
//! whose tests each end another way. `fixtures/s15/aggregate/silent` runs the hand type `rig.bus@1`
//! of `fixtures/s15/session/pack`, on whose bus nothing comes. The pack stands in the product pack place of the test's own
//! install, so the run needs no permission of this PC. Each run is awaited to its exit.

use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};

use hbs_cli::{HostLimits, Install};
use hbs_machine_store::read::{StoreRoot, TrustEntry, TrustRecord};
use hbs_record::version7::Basis;
use hbs_record::{EventBody, VerdictEvent};
use hbs_schema::{ClockName, InconclusiveReason, Nanos, Verdict};

use crate::support::{self, Simulator, supervised};

const MS: u64 = 1_000_000;

/// The install of the real programs with the pack of the folder `pack` of the repository, and a
/// copy of the project `from`: `hbs.exe` and the project.
pub(crate) fn prepared(case: &Path, from: &str, pack: &str) -> (PathBuf, PathBuf) {
    let install = case.join("install");
    let hbs = support::install(&install, Simulator::Real);
    let project = case.join("project");
    support::copy_tree(&support::in_repository(from), &project);
    support::copy_tree(
        &support::in_repository(pack),
        &install.join("packs").join("rig"),
    );
    (hbs, project)
}

/// What one run of one test gave.
pub(crate) struct Ran {
    pub(crate) code: Option<i64>,
    pub(crate) out: String,
    pub(crate) lines: Vec<EventBody>,
}

impl Ran {
    /// The basis of every answered `read` line.
    fn bases(&self) -> Vec<Option<Basis>> {
        self.lines
            .iter()
            .filter_map(|line| match line {
                EventBody::Read(read) => Some(read.basis),
                _ => None,
            })
            .collect()
    }

    pub(crate) fn verdicts(&self) -> Vec<&VerdictEvent> {
        self.lines
            .iter()
            .filter_map(|line| match line {
                EventBody::Verdict(verdict) => Some(verdict),
                _ => None,
            })
            .collect()
    }
}

/// `hbs.exe` with `words` in the project: its exit code and what it printed.
fn hbs_exe(hbs: &Path, project: &Path, words: &[&str]) -> (Option<i64>, String) {
    let words: Vec<OsString> = words.iter().map(OsString::from).collect();
    let ran = support::run_hbs(hbs, &words, project);
    let printed = [ran.stdout, ran.stderr].concat();
    (ran.exit_code, String::from_utf8(printed).unwrap())
}

/// `hbs run --simulated` of the test `title` of `file` alone with the profile `dut`, into
/// `runs-<place>`.
pub(crate) fn run_of(
    hbs: &Path,
    project: &Path,
    [file, dut]: [&str; 2],
    title: &str,
    place: u32,
) -> Ran {
    let out = format!("runs-{place}");
    let words = [
        "run",
        file,
        "--dut",
        dut,
        "--simulated",
        "--out",
        &out,
        "--test",
        title,
    ];
    let (code, printed) = hbs_exe(hbs, project, &words);
    assert!(project.join(&out).is_dir(), "{title}: {printed}");
    let folder = support::run_folder(&project.join(&out));
    let lines = hbs_run_store::read_run(&folder)
        .unwrap_or_else(|error| panic!("{title}: {error:?}"))
        .events
        .into_iter()
        .map(|event| event.body)
        .collect();
    Ran {
        code,
        out: printed,
        lines,
    }
}

/// [`run_of`] of the test file of `fixtures/s15/aggregate/project`.
fn run(hbs: &Path, project: &Path, title: &str, place: u32) -> Ran {
    let files = ["tests/rate.hbt", "duts/rig.dut.toml"];
    run_of(hbs, project, files, title, place)
}

/// What the twin says of a window that ends at `to` ms and starts at `from` ms.
fn basis(samples: u64, from: u64, to: u64) -> Basis {
    Basis {
        samples,
        lost: 0,
        from: Nanos(from * MS),
        to: Nanos(to * MS),
        clock: ClockName::Virtual,
    }
}

/// The aggregate's lines pass, fail and stay inconclusive (표본 잃음) as their basis and value say,
/// the run's exit code follows, and the record's `read` and `verdict` lines hold the basis. The
/// static check of the same file has no finding. Catches the stage refusal left on such a line,
/// the basis dropped on the way from the simulator to the record, and a value judged whose window
/// starts before the world did (the third test's value is the one its line expects).
#[test]
fn aggregate_readings_pass_fail_and_stay_inconclusive_in_the_simulator() {
    if supervised("p3_agg::aggregate_readings_pass_fail_and_stay_inconclusive_in_the_simulator") {
        return;
    }
    let case = support::case_folder();
    let (hbs, project) = prepared(
        &case,
        "fixtures/s15/aggregate/project",
        "fixtures/s15/aggregate/project/packs/rig",
    );

    let words = ["check", "tests/rate.hbt", "--dut", "duts/rig.dut.toml"];
    let (code, printed) = hbs_exe(&hbs, &project, &words);
    assert_eq!(code, Some(0), "{printed}");
    assert!(!printed.contains("not-in-this-stage"), "{printed}");

    let passed = run(&hbs, &project, "Counted over the whole window", 1);
    assert_eq!(passed.code, Some(0), "{}", passed.out);
    let covered = Some(basis(2, 0, 25));
    assert_eq!(passed.bases(), [covered, covered]);
    for verdict in passed.verdicts() {
        assert_eq!(verdict.verdict, Verdict::Pass, "{verdict:?}");
        assert_eq!(verdict.basis, covered);
    }
    assert_eq!(passed.verdicts().len(), 2);

    let failed = run(&hbs, &project, "Not the count", 2);
    assert_eq!(failed.code, Some(1), "{}", failed.out);
    let covered = Some(basis(1, 0, 25));
    assert_eq!(failed.bases(), [covered]);
    let [verdict] = failed.verdicts()[..] else {
        panic!("{:#?}", failed.lines);
    };
    assert_eq!((verdict.verdict, verdict.basis), (Verdict::Fail, covered));

    let lost = run(&hbs, &project, "The window starts before the world", 3);
    assert_eq!(lost.code, Some(1), "{}", lost.out);
    assert!(lost.out.contains("표본 잃음"), "{}", lost.out);
    let short = Some(basis(1, 0, 25));
    assert_eq!(lost.bases(), [short]);
    let [verdict] = lost.verdicts()[..] else {
        panic!("{:#?}", lost.lines);
    };
    assert_eq!(
        (verdict.verdict, verdict.basis),
        (
            Verdict::Inconclusive(InconclusiveReason::SamplesLost),
            short
        )
    );

    // A window's samples, a `wait until` (a line of its own only when it fails) and a `let`: the sample of the first instant covers
    // nothing and decides nothing.
    let sampled = run(&hbs, &project, "Sampled, waited for and named", 4);
    assert_eq!(sampled.code, Some(0), "{}", sampled.out);
    assert_eq!(
        sampled.bases(),
        [
            basis(1, 0, 0),
            basis(1, 0, 100),
            basis(1, 0, 100),
            basis(0, 100, 200),
            basis(0, 100, 200),
        ]
        .map(Some)
    );
    let judged: Vec<_> = sampled
        .verdicts()
        .iter()
        .map(|verdict| (verdict.verdict, verdict.basis))
        .collect();
    assert_eq!(
        judged,
        [
            (Verdict::Pass, Some(basis(1, 0, 100))),
            // The name's line judges what the name holds, without a read.
            (Verdict::Pass, None),
        ]
    );
}

/// On a bus where nothing came, `count == 0` passes although the same answer has no largest
/// `dlc`, and only the line that reads that field stays inconclusive (표본 없음), without a value.
/// Catches the whole answer taken as not understood, and a largest of nothing filled in (the
/// line's 0 would pass).
#[test]
fn nothing_came_is_a_count_of_zero_and_no_largest_value() {
    if supervised("p3_agg::nothing_came_is_a_count_of_zero_and_no_largest_value") {
        return;
    }
    let case = support::case_folder();
    let (hbs, project) = prepared(
        &case,
        "fixtures/s15/aggregate/silent",
        "fixtures/s15/session/pack",
    );
    let files = ["tests/silent.hbt", "duts/bus.dut.toml"];
    let covered = Some(basis(0, 0, 25));

    let silent = run_of(&hbs, &project, files, "Nothing came", 1);
    assert_eq!(silent.code, Some(0), "{}", silent.out);
    let [verdict] = silent.verdicts()[..] else {
        panic!("{:#?}", silent.lines);
    };
    assert_eq!((verdict.verdict, verdict.basis), (Verdict::Pass, covered));

    let largest = run_of(&hbs, &project, files, "The largest of nothing", 2);
    assert_eq!(largest.code, Some(1), "{}", largest.out);
    let [missing, count] = largest.verdicts()[..] else {
        panic!("{:#?}", largest.lines);
    };
    let no_sample = Verdict::Inconclusive(InconclusiveReason::NoSample);
    assert_eq!((missing.verdict, missing.basis), (no_sample, covered));
    assert_eq!((&missing.value, missing.origin), (&None, None));
    assert_eq!(count.verdict, Verdict::Pass);
}

/// A code command that reads a window the basis covers and one it does not, both with a measured
/// value: what it gives back of the first is a measured output its line passes on, and what it
/// gives back of the second is none, so its line errs with the reason. Catches the value of an
/// aggregate that lost samples passed on as a measurement because another callback of the call
/// measured something (both lines would pass). The run is the library's (`hbs_cli::run`), with a
/// scratch store that permits the pack; the simulator and the command are processes.
#[test]
fn a_command_gives_no_measurement_of_an_aggregate_that_lost_samples() {
    if supervised("p3_agg::a_command_gives_no_measurement_of_an_aggregate_that_lost_samples") {
        return;
    }
    const SCRIPT: &str =
        include_str!("../../../../fixtures/s15/aggregate/command/transcripts/gap.transcript");
    let case = support::case_folder();
    let (hbs, project) = prepared(
        &case,
        "fixtures/s15/aggregate/command",
        "fixtures/s15/aggregate/project/packs/rig",
    );
    let pack = project.join(".hbstudio").join("packs").join("lab");
    let program = pack.join("gap.exe");
    fs::copy(support::built("hbs-peer.exe"), &program).unwrap();
    let file = |name: &str| {
        let bytes = fs::read(pack.join(name)).unwrap();
        (name.to_owned(), hbs_files::digest(&bytes))
    };
    let digest = hbs_files::pack_digest(&[file("pack.toml"), file("gap.exe")]);
    fs::write(
        hbs_testkit::peer::script_path(&program),
        SCRIPT.replace("@HASH@", digest.hex()),
    )
    .unwrap();
    let root = StoreRoot::new(case.join("machine")).unwrap();
    hbs_machine_store::fixtures::write_trust(
        &root,
        &TrustRecord {
            entries: vec![TrustEntry {
                pack: hbs_schema::fixtures::type_name("lab"),
                version: hbs_bench::Version {
                    major: 1,
                    minor: 0,
                    patch: 0,
                },
                place: hbs_catalog::PackPlace::Project,
                digest,
                interpreter: None,
                development_folder: None,
                listed_files: None,
            }],
        },
    )
    .unwrap();
    let request = support::request(
        &project.join("tests").join("gap.hbt"),
        &project.join("duts").join("rig.dut.toml"),
        &case.join("runs"),
    );
    let install = Install::beside(&hbs)
        .with_user_packs(case.join("user packs"))
        .with_machine_root(root);
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = hbs_cli::run(
        &request,
        &install,
        &HostLimits::PRODUCT,
        "example",
        &mut out,
        &mut err,
    );
    let printed = String::from_utf8([out, err].concat()).unwrap();
    assert!(code.is_ok(), "{code:?} {printed}");
    let run = hbs_run_store::read_run(&support::run_folder(&request.out)).unwrap();
    let lines: Vec<EventBody> = run.events.into_iter().map(|event| event.body).collect();
    let verdicts: Vec<Verdict> = lines
        .iter()
        .filter_map(|line| match line {
            EventBody::Verdict(line) => Some(line.verdict),
            _ => None,
        })
        .collect();
    assert_eq!(verdicts, [Verdict::Pass, Verdict::Error], "{lines:#?}");
    let reasons: Vec<&str> = lines
        .iter()
        .filter_map(|line| match line {
            EventBody::NodeError(line) => line.cause.text.as_deref(),
            _ => None,
        })
        .collect();
    assert!(
        matches!(reasons[..], [reason] if reason.contains("no matching callback evidence")),
        "{reasons:?}"
    );
}
