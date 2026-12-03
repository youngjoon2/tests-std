//! Contract change P3-C2 (ADR 0061 decision 9; `hbs_run_store.md`, "P3-C2"): the place of a run's
//! artifacts, the hand files and their digests, and the hand cases of the host's measure checked
//! against the rule they were written from, before package P3-N4 gives the measure its body
//! (fixtures rule 8).

use hbs_record::version7::{ArtifactOutcome, ArtifactReport};
use hbs_run_store::artifacts::{
    ARTIFACT_DISK_RESERVE_BYTES, ARTIFACTS_DIR, ArtifactError, Declared, MAX_RUN_ARTIFACT_BYTES,
    create_artifact_dir, measure_artifact,
};
use hbs_schema::Digest;
use std::path::Path;

const CASES: &str = include_str!("../../../../fixtures/s15/artifacts/outcomes.cases");
const FILES: &str = include_str!("../../../../fixtures/s15/record7/files.txt");
const DIGESTS: &str = include_str!("../../../../fixtures/s15/record7/digests.txt");
const V7: &str = include_str!("../../../../fixtures/s15/record7/v7.lines");
const TRACE: &[u8] = include_bytes!("../../../../fixtures/s15/artifacts/trace.csv");
const DUMP: &[u8] = include_bytes!("../../../../fixtures/s15/artifacts/dump.txt");
const RAMP: &[u8] = include_bytes!("../../../../fixtures/s15/session/syntax/profiles/ramp.csv");

/// The folder and the run's bound are the contract's, and the two calls are skeletons. Catches a
/// folder named otherwise than `hbs_run_store.md` and a skeleton that makes a folder or a measure.
#[test]
fn the_place_and_the_bound_are_the_contracts_and_the_calls_are_skeletons() {
    assert_eq!(ARTIFACTS_DIR, "artifacts");
    assert_eq!(MAX_RUN_ARTIFACT_BYTES, 17_179_869_184);
    assert_eq!(ARTIFACT_DISK_RESERVE_BYTES, 1_073_741_824);
    let unused = Path::new("unused");
    assert_eq!(
        create_artifact_dir(unused, "c1"),
        Err(ArtifactError::NotInThisStage)
    );
    let declared = Declared {
        name: "dump",
        max_bytes: 1_048_576,
        reported: None,
    };
    assert_eq!(
        measure_artifact(unused, &declared, MAX_RUN_ARTIFACT_BYTES),
        Err(ArtifactError::NotInThisStage)
    );
}

/// The hand digests of `files.txt` are those of the hand files' bytes. Catches a digest the
/// transcripts, records and cases cite that is not the file's.
#[test]
fn the_hand_digests_are_the_files() {
    let mut lines = FILES.lines();
    assert_eq!(lines.next(), Some("hbs-digests 1"));
    let mut seen = 0;
    for line in lines {
        let (digest, path) = line
            .split_once("  ")
            .unwrap_or_else(|| panic!("no two spaces: {line}"));
        let bytes = match path {
            "fixtures/s15/session/syntax/profiles/ramp.csv" => RAMP,
            "fixtures/s15/artifacts/trace.csv" => TRACE,
            "fixtures/s15/artifacts/dump.txt" => DUMP,
            other => panic!("no file {other}"),
        };
        assert_eq!(hbs_files::digest(bytes).as_str(), digest, "{path}");
        seen += 1;
    }
    assert_eq!(seen, 3);
}

/// The run input digest of the sample block of `digests.txt` (the file's only block) is the SHA-256
/// of its hashed text, its lines are the words of `hbs_cli.md` ("P3-C2") in their order, and both
/// headers of the hand record of version 7 cite it. Catches a digest of the sample that is not its text's and a
/// hand header that cites another.
#[test]
fn the_digest_sample_is_its_text_and_the_record_cites_it() {
    let mut lines = DIGESTS.lines();
    assert_eq!(lines.next(), Some("hbs-digests 1"));
    let head = lines.next().unwrap_or_default();
    let (digest, label) = head
        .split_once("  ")
        .unwrap_or_else(|| panic!("no two spaces: {head}"));
    assert_eq!(label, "run with a table");
    let mut text = String::new();
    for line in lines {
        let hashed = line
            .strip_prefix("  ")
            .unwrap_or_else(|| panic!("not a hashed line: {line}"));
        text.push_str(hashed);
        text.push('\n');
    }
    assert_eq!(hbs_files::digest(text.as_bytes()).as_str(), digest);
    let words: Vec<&str> = text
        .lines()
        .filter_map(|line| line.split(' ').next())
        .collect();
    assert_eq!(words, ["test", "dut", "table", "registry"]);
    // The record's two headers (its only lines that cite a run input digest) cite this one.
    assert_eq!(V7.matches(digest).count(), 2);
}

/// What `reported` says in a case: the size and the digest.
fn reported(cell: &str) -> Option<ArtifactReport> {
    if cell == "none" {
        return None;
    }
    let (bytes, hex) = cell
        .split_once(':')
        .unwrap_or_else(|| panic!("no size: {cell}"));
    Some(ArtifactReport {
        bytes: number(bytes),
        digest: Digest::new(&format!("sha256:{hex}")).unwrap_or_else(|| panic!("no digest: {hex}")),
    })
}

fn number(text: &str) -> u64 {
    text.parse()
        .unwrap_or_else(|error| panic!("{text}: {error}"))
}

/// Every hand case keeps the order of the rule `hbs_run_store.md` ("P3-C2") writes: no regular
/// file is `missing` when reported and `not_produced` when not; a size over the declaration or
/// over what the run has left is `too_large`, with the size and no digest; a file not read to its
/// end is `incomplete` with no digest; an unreported file is `incomplete`; a reported one whose
/// measure differs is `mismatch`; else `saved`. All six outcomes have a case. Catches a hand case
/// written against another order of the checks, which package P3-N4 would then follow.
#[test]
fn the_hand_cases_keep_the_rule() {
    let mut lines = CASES.lines();
    assert_eq!(lines.next(), Some("hbs-artifact-outcomes 1"));
    let mut seen: Vec<ArtifactOutcome> = Vec::new();
    for line in lines.filter(|line| !line.starts_with('#')) {
        let cells: Vec<&str> = line.split('|').collect();
        let [
            kind,
            name,
            said,
            file,
            max_bytes,
            run_left,
            outcome,
            bytes,
            digest,
            detail,
        ] = cells.as_slice()
        else {
            panic!("not ten cells: {line}");
        };
        assert_eq!(*kind, "case");
        let said = reported(said);
        let (max_bytes, run_left) = (number(max_bytes), number(run_left));
        let mut parts = file.split(':');
        let what = parts.next().unwrap_or_default();
        let size = parts.next().map(number);
        let hex = parts.next();
        let expected: (&str, Option<u64>, Option<&str>, &str) = match (what, size) {
            ("none" | "folder" | "outside", _) => {
                let detail = match what {
                    "folder" => "not_a_file",
                    "outside" => "outside_run_folder",
                    _ => "-",
                };
                let outcome = if said.is_some() {
                    "missing"
                } else {
                    "not_produced"
                };
                (outcome, None, None, detail)
            }
            (_, Some(size)) if size > max_bytes => ("too_large", Some(size), None, "max_bytes"),
            (_, Some(size)) if size > run_left => ("too_large", Some(size), None, "run_total"),
            ("unreadable", Some(size)) => ("incomplete", Some(size), None, "read_failed"),
            ("regular", Some(size)) => match &said {
                None => ("incomplete", Some(size), hex, "not_reported"),
                Some(report) if report.bytes != size || Some(report.digest.hex()) != hex => {
                    ("mismatch", Some(size), hex, "-")
                }
                Some(_) => ("saved", Some(size), hex, "-"),
            },
            other => panic!("{name}: no file form {other:?}"),
        };
        let written = (
            *outcome,
            (*bytes != "-").then(|| number(bytes)),
            (*digest != "-").then_some(*digest),
            *detail,
        );
        assert_eq!(written, expected, "{name}");
        let outcome = ArtifactOutcome::parse(outcome).unwrap_or_else(|| panic!("{outcome}"));
        seen.push(outcome);
    }
    for outcome in ArtifactOutcome::ALL {
        assert!(seen.contains(&outcome), "no case of {}", outcome.as_str());
    }
}
