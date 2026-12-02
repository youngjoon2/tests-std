//! CX-c: a failed middle layer must not hide later diagnostics in the actual check command.

use std::fs;

use hbs_cli::{CheckRequest, CliError, InputRef, check};
use hbs_record::ExitCode;

use crate::load::Case;

#[test]
fn a_broken_middle_reports_every_layer_before_the_first_error_file() {
    let case = Case::new("cli-check-shared-chain");
    let test = case.test("chain.hbt");
    fs::write(&test, "test Chain\n  wait 1 ms\n").unwrap();
    let leaf = case.dut("leaf.dut.toml");
    let middle = case.dut("middle.dut.toml");
    let root = case.dut("root.dut.toml");
    fs::write(&leaf, "schema = 1\nname = \"leaf\"\nextends = \"middle\"\n").unwrap();
    fs::write(
        &middle,
        "schema = 1\nname = \"middle\"\nextends = \"root\"\nbroken = true\n",
    )
    .unwrap();
    fs::write(&root, "schema = 1\nname = \"root\"\nbroken = true\n").unwrap();
    let mut out = Vec::new();
    let mut err = Vec::new();
    let result = check(
        &CheckRequest {
            tests: vec![InputRef {
                path: test,
                expected: None,
            }],
            dut: InputRef {
                path: leaf,
                expected: None,
            },
            selection: Default::default(),
            suite: None,
        },
        &case.install,
        &mut out,
        &mut err,
    );
    assert_eq!(
        result,
        Err(CliError::Decode {
            path: middle.clone()
        })
    );
    assert_eq!(result.unwrap_err().exit_code(), ExitCode::Errored);
    assert!(out.is_empty());
    let text = String::from_utf8(err).unwrap();
    let lines: Vec<_> = text.lines().collect();
    assert_eq!(lines.len(), 3, "{text}");
    assert!(
        lines[0].starts_with(&format!("{}:4:1 error[key-unknown]", middle.display())),
        "{text}"
    );
    assert!(
        lines[1].starts_with(&format!("{}:3:1 error[key-unknown]", root.display())),
        "{text}"
    );
    assert_eq!(
        lines[2],
        format!(
            "hbs: {}: 내용을 쓸 수 없다(문제 진단 1개, 위에 적었다)",
            middle.display()
        )
    );
    assert!(!case.out.exists());
    case.remove();
}
