//! Package P3-AGG (ADR 0061 decision 8): tests that read an aggregate reading run through the real
//! `hbs.exe` and simulator. The hand project is `fixtures/s15/aggregate/project`: the pack `rig`,
//! whose type `rig.counter@1` counts its event reading `seen` over a window, and one test file
//! whose tests each end another way. The pack stands in the product pack place of the test's own
//! install, so the run needs no permission of this PC. Each run is awaited to its exit.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use hbs_record::version7::Basis;
use hbs_record::{EventBody, VerdictEvent};
use hbs_schema::{ClockName, InconclusiveReason, Nanos, Verdict};

use crate::support::{self, Simulator, supervised};

const MS: u64 = 1_000_000;

/// The install of the real programs with the pack, and the project: `hbs.exe` and the project.
fn prepared(case: &Path) -> (PathBuf, PathBuf) {
    let install = case.join("install");
    let hbs = support::install(&install, Simulator::Real);
    let project = case.join("project");
    support::copy_tree(
        &support::in_repository("fixtures/s15/aggregate/project"),
        &project,
    );
    support::copy_tree(
        &project.join("packs").join("rig"),
        &install.join("packs").join("rig"),
    );
    (hbs, project)
}

/// What one run of one test gave.
struct Ran {
    code: Option<i64>,
    out: String,
    lines: Vec<EventBody>,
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

    fn verdicts(&self) -> Vec<&VerdictEvent> {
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

/// `hbs run --simulated` of the test `title` alone, into `runs-<place>`.
fn run(hbs: &Path, project: &Path, title: &str, place: u32) -> Ran {
    let out = format!("runs-{place}");
    let words = [
        "run",
        "tests/rate.hbt",
        "--dut",
        "duts/rig.dut.toml",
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
    let (hbs, project) = prepared(&case);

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
