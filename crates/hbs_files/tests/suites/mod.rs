//! Package SUITE-N1 (contract change P2-C, ADR 0058; `hbs_files.md` 41.2, 41.3; `hbs_bench.md`
//! 34): the hand suite files of `fixtures/s11/suites/` read with this crate's TOML reader and
//! decoded, the refused ones against their `.diag`; the suite file's input budget; and the run
//! input digest of a suite run against the hand value of `nightly.run.jsonl`.

use hbs_bench::suite::decode_suite;
use hbs_files::{
    InputClass, RunInputs, digest, parse_toml, run_inputs_digest, suite_run_inputs_digest,
};
use hbs_schema::Digest;

const NIGHTLY: &str =
    include_str!("../../../../fixtures/s11/suites/project/suites/nightly.suite.toml");
const SCOPE: &str = include_str!("../../../../fixtures/s11/suites/project/suites/common.hbt");

/// The refused suites the bench decoder answers (the fifth, `scope_test`, is the plan's): the
/// name, the file, its expected `hbs-diag 1` text.
const REFUSED: [(&str, &str, &str); 4] = [
    (
        "duplicate_entry",
        include_str!("../../../../fixtures/s11/suites/refused/duplicate_entry.suite.toml"),
        include_str!("../../../../fixtures/s11/suites/refused/duplicate_entry.diag"),
    ),
    (
        "name",
        include_str!("../../../../fixtures/s11/suites/refused/name.suite.toml"),
        include_str!("../../../../fixtures/s11/suites/refused/name.diag"),
    ),
    (
        "path_form",
        include_str!("../../../../fixtures/s11/suites/refused/path_form.suite.toml"),
        include_str!("../../../../fixtures/s11/suites/refused/path_form.diag"),
    ),
    (
        "stop_word",
        include_str!("../../../../fixtures/s11/suites/refused/stop_word.suite.toml"),
        include_str!("../../../../fixtures/s11/suites/refused/stop_word.diag"),
    ),
];

fn sha(text: &str) -> Digest {
    Digest::new(text).unwrap_or_else(|| panic!("{text}"))
}

/// The hand suite decodes from its bytes with nothing to say, and each refused hand suite gives
/// exactly its `.diag` and no value. Catches a reader whose ranges or lines differ from the
/// decoder's trees by hand (the TOML reader's own spans), and a refused suite that decodes.
#[test]
fn the_hand_suites_read_from_their_bytes_give_the_hand_answers() {
    let tree = parse_toml(NIGHTLY.as_bytes()).unwrap_or_else(|e| panic!("{e:?}"));
    let decoded = decode_suite(&tree, Some("nightly"));
    assert!(decoded.diagnostics.is_empty(), "{:?}", decoded.diagnostics);
    let suite = decoded.value.expect("the hand suite decodes");
    assert_eq!(suite.entries.len(), 2);
    for (case, file, expected) in REFUSED {
        let tree = parse_toml(file.as_bytes()).unwrap_or_else(|e| panic!("{case}: {e:?}"));
        let decoded = decode_suite(&tree, Some(case));
        assert!(decoded.value.is_none(), "{case}");
        let mut text = String::from("hbs-diag 1\n");
        for finding in &decoded.diagnostics {
            let before = &file[..finding.range.start];
            let line = before.matches('\n').count() + 1;
            let column = before.rsplit('\n').next().unwrap_or("").chars().count() + 1;
            text.push_str(&format!(
                "{line}:{column} {} {} {} {}..{}\n",
                finding.severity.as_str(),
                finding.layer.as_str(),
                finding.kind.0,
                finding.range.start,
                finding.range.end
            ));
        }
        assert_eq!(text, expected, "{case}");
    }
}

/// A suite file is read under the text budget of a bench file (`InputClass::Suite`), and its
/// scope file as a test file. Catches a suite file read without a limit or with another one.
#[test]
fn a_suite_file_has_the_text_budget() {
    assert_eq!(InputClass::Suite.limits(), InputClass::Bench.limits());
}

/// The run input digest of the hand suite run (`nightly.run.jsonl`'s `input_digest`) is the hash
/// of the lines `suite`, `suite_scope`, `test` twice, `dut`, `sim` and `registry`, the suite's two
/// lines first; the digests of the files are the hand record's, the suite's and the scope's those
/// of the hand files' bytes. A run without a suite has its text of before. Catches the suite's
/// lines left out, put after the tests, or written for a run without a suite.
#[test]
fn the_run_input_digest_of_a_suite_run_is_the_hand_value() {
    let suite = digest(NIGHTLY.as_bytes());
    let scope = digest(SCOPE.as_bytes());
    assert_eq!(
        suite,
        sha("sha256:4525ab372d6cf15d4a9e56aca5db3beb423c21a2addf3554e69b44d981e482b5")
    );
    assert_eq!(
        scope,
        sha("sha256:362952ef82d3f8b9fa055be0059fedfc25c541425929c63096d1e1e9f4b05253")
    );
    let tests = [
        sha("sha256:66cf99ca6ebfdf8de40e57e477f62e12cc38f402433fd85a304e0214cdaab7f7"),
        sha("sha256:c47131d30694374a6d38dc6961e8ca7c109812a98edfc9d8ffea00d8eed8a53e"),
    ];
    let dut = [sha(
        "sha256:3173ba07b5c71a3332a68573292abb667b8eb144b1f5fbf1171d7dfe9e4aff6c",
    )];
    let sim = sha("sha256:1446f334f5d7cd2dcb114e1ac3f5becc9f222967b345d1b337f2b92b2b0cf7a8");
    let registry = sha("sha256:3ae433b51efabb30cb6c602f2eeead83ba81ba83721e5ab1fba316b59e0d5779");
    let inputs = RunInputs {
        tests: &tests,
        dut: &dut,
        sim: Some(&sim),
        imports: &[],
        procedure: None,
        listed: &[],
        registry: &registry,
    };
    assert_eq!(
        suite_run_inputs_digest(&suite, Some(&scope), &inputs),
        sha("sha256:25d0d49a8d26c5d6ec953b9879adf5b03c7b09c1b54c07dd46c7a0a2dee50181")
    );
    // The same lines without the suite's are another digest; the run without a suite keeps its
    // text, and a suite without a scope file writes no `suite_scope` line.
    let text = |lines: &[(&str, &Digest)]| {
        let text: String = lines
            .iter()
            .map(|(word, digest)| format!("{word} {}\n", digest.as_str()))
            .collect();
        digest(text.as_bytes())
    };
    let plain = [
        ("test", &tests[0]),
        ("test", &tests[1]),
        ("dut", &dut[0]),
        ("sim", &sim),
        ("registry", &registry),
    ];
    assert_eq!(run_inputs_digest(&inputs), text(&plain));
    let mut no_scope = vec![("suite", &suite)];
    no_scope.extend(plain);
    assert_eq!(
        suite_run_inputs_digest(&suite, None, &inputs),
        text(&no_scope)
    );
}
