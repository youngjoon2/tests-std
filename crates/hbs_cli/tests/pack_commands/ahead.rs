#![cfg(test)]
//! The files whose cases run alone (`support::supervised_alone`, package FU3-CONF), in one module
//! whose name puts it ahead of every other (package GATE-SPLIT).
//!
//! libtest starts the tests in the order of their names, and an alone turn waits until every case
//! that runs is over while no other starts. Declared in modules of their own, the alone cases came
//! in several groups, and before each group the process ran down to the longest case still going,
//! some 50 s of 194 s in all. Here they come first, while nothing else runs. Each still runs
//! alone. The few cases of these files that need no turn of their own wait until the alone ones
//! are over, as every other case does.
use crate::support;
use hbs_cli::Install;
use hbs_machine_store::read::StoreRoot;
use std::fs;

#[path = "../calc/product.rs"]
mod calc;
#[path = "../bench_run/interactive/conformance.rs"]
mod conformance;
mod external;
#[path = "../fx_conf/mod.rs"]
mod fx_conf;
mod rsp;
mod shipped;

#[test]
fn bad_descriptors_and_wrong_twins_report_the_actual_failure_and_code_adapters_never_start() {
    hbs_cli::presentation::select(hbs_schema::language::Language::Korean).unwrap();
    if support::supervised_alone(
        "ahead::bad_descriptors_and_wrong_twins_report_the_actual_failure_and_code_adapters_never_start",
    ) {
        return;
    }
    let root = support::case_folder();
    let executable = support::install(&root.join("installed"), support::Simulator::Real);
    fs::copy(
        support::built("hbs-driver-std.exe"),
        executable.with_file_name("hbs-driver-std.exe"),
    )
    .unwrap();
    let install = Install::beside(&executable);
    let project = root.join("confirmation-project");
    support::copy_tree(&support::in_repository("fixtures/s3/demo"), &project);
    let run = hbs_testkit::run_bounded(
        &executable,
        &[
            "--lang".into(),
            "ko".into(),
            "pack".into(),
            "enable".into(),
            project.join(".hbstudio/packs/demo").into_os_string(),
        ],
        &root,
        b"wrong\n",
        support::PROGRAM,
    );
    assert_eq!(run.exit_code, Some(1));
    assert!(
        String::from_utf8(run.stdout)
            .unwrap()
            .contains("허용할 팩 id를 그대로 입력: demo")
    );
    for label in ["malformed", "wrong_sim", "code_adapter"] {
        let folder = support::in_repository(&format!("fixtures/s3/conformance/{label}"));
        let store = StoreRoot::new(root.join(label)).unwrap();
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let result = hbs_cli::pack_test(
            &hbs_cli::PackTestRequest {
                folder: folder.clone(),
            },
            &install,
            &store,
            &mut out,
            &mut err,
        );
        let text = String::from_utf8(out).unwrap();
        let errors = String::from_utf8(err).unwrap();
        match label {
            "malformed" => {
                assert!(result.is_err());
                assert!(errors.contains("template-syntax"), "{errors}");
                assert!(!store.as_path().exists());
            }
            "wrong_sim" => {
                assert_eq!(result, Ok(hbs_cli::PackTestCode::Failed));
                assert!(
                    text.contains("declared_base")
                        && text.contains("sent=")
                        && text.contains("received="),
                    "{text}"
                );
            }
            _ => {
                assert!(matches!(
                    result,
                    Err(hbs_cli::CliError::Pack { ref detail,.. }) if detail.korean.contains("독립 적합성 상대 선언 없음") && detail.english.contains("no independent conformance peer declared")
                ));
                assert!(!store.as_path().exists());
                let run = hbs_testkit::run_bounded(
                    &executable,
                    &[
                        "--lang".into(),
                        "ko".into(),
                        "pack".into(),
                        "test".into(),
                        folder.into_os_string(),
                    ],
                    &root,
                    b"",
                    support::PROGRAM,
                );
                assert_eq!(run.exit_code, Some(2));
                assert!(
                    String::from_utf8(run.stderr)
                        .unwrap()
                        .contains("독립 적합성 상대 선언 없음")
                );
            }
        }
    }
}
