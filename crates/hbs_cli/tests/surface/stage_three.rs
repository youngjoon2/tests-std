#![cfg(test)]

use std::{
    io::{Cursor, Write},
    path::PathBuf,
};

use hbs_cli::*;
use hbs_machine_store::read::StoreRoot;
use hbs_schema::{Digest, Name, Nanos};

type EngineFn = fn(
    &Install,
    (hbs_rpc::Server, hbs_rpc::Events),
    &str,
    &mut dyn Write,
) -> Result<EngineCode, CliError>;

#[test]
fn stage_three_exit_codes_and_gate_refusals_keep_the_table() {
    let _: EngineFn = engine;
    assert_eq!(
        [EngineCode::Closed as u8, EngineCode::Errored as u8],
        [0, 2]
    );
    assert_eq!(
        [
            PackTestCode::Passed as u8,
            PackTestCode::Failed as u8,
            PackTestCode::Errored as u8
        ],
        [0, 1, 2]
    );
    assert_eq!(
        [
            PackEnableCode::Enabled as u8,
            PackEnableCode::IdMismatch as u8,
            PackEnableCode::Errored as u8
        ],
        [0, 1, 2]
    );
    assert_eq!(
        [PackListCode::Listed as u8, PackListCode::Errored as u8],
        [0, 2]
    );
    assert_eq!(
        [
            ProbeCode::Answered as u8,
            ProbeCode::Unanswered as u8,
            ProbeCode::Errored as u8
        ],
        [0, 1, 2]
    );
    assert_eq!(
        [
            SafeCode::Confirmed as u8,
            SafeCode::Unconfirmed as u8,
            SafeCode::Errored as u8
        ],
        [0, 4, 2]
    );
    for operation in ["--bench", "--arm", "safe", "probe"] {
        assert_eq!(
            safety_gate_text(operation),
            format!("hbs: {operation}: 쓸 수 없음(안전 관문 전)")
        );
        assert_eq!(CliError::SafetyGate { operation }.exit_code() as u8, 2);
    }
}

#[test]
fn new_command_bodies_stop_before_reading_paths_or_confirmation() {
    let folder = PathBuf::from("unopened-pack");
    let bench = PathBuf::from("unopened.bench.toml");
    let install = Install::beside(&PathBuf::from("unopened-install/hbs.exe"));
    let root = StoreRoot::new(
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/unopened-store"),
    )
    .unwrap();
    let mut out = Vec::new();
    let mut err = Vec::new();
    let mut input = Cursor::new(b"EXAMPLE0001\n");
    let results = [
        pack_test(
            &PackTestRequest {
                folder: folder.clone(),
            },
            &install,
            &root,
            &mut out,
            &mut err,
        )
        .map(|_| ()),
        pack_enable(
            &PackEnableRequest {
                folder,
                interpreter: None,
            },
            &install,
            &root,
            &mut input,
            &mut out,
            &mut err,
        )
        .map(|_| ()),
        pack_list(
            &PackListRequest { project: None },
            &install,
            &root,
            &mut out,
            &mut err,
        )
        .map(|_| ()),
        probe(
            &ProbeRequest {
                bench: bench.clone(),
            },
            &install,
            &root,
            &mut out,
            &mut err,
        )
        .map(|_| ()),
        safe(&SafeRequest { bench }, &install, &root, &mut out, &mut err).map(|_| ()),
    ];
    let operations = ["pack test", "pack enable", "pack list", "probe", "safe"];
    for (result, operation) in results.into_iter().zip(operations) {
        assert_eq!(result, Err(CliError::NotInThisStage { operation }));
    }
    assert!(out.is_empty());
    assert_eq!(input.position(), 0);
    assert_eq!(
        String::from_utf8(err).unwrap(),
        "hbs: pack test: 쓸 수 없음(이 단계에 없음)\nhbs: pack enable: 쓸 수 없음(이 단계에 없음)\nhbs: pack list: 쓸 수 없음(이 단계에 없음)\nhbs: probe: 쓸 수 없음(이 단계에 없음)\nhbs: safe: 쓸 수 없음(이 단계에 없음)\n"
    );
    for signal in [
        ConsoleSignal::Interrupt,
        ConsoleSignal::Break,
        ConsoleSignal::Close,
        ConsoleSignal::Logoff,
        ConsoleSignal::Shutdown,
        ConsoleSignal::Suspend,
    ] {
        assert_eq!(
            console_input(signal, Nanos(17)),
            Err(CliError::NotInThisStage {
                operation: "console control"
            })
        );
    }
}

#[test]
fn direct_run_options_cannot_be_silently_ignored_by_the_old_host() {
    let install = Install::beside(&PathBuf::from("unopened-install/hbs.exe"));
    let input = InputRef {
        path: PathBuf::from("unopened.hbt"),
        expected: None,
    };
    let mut request = RunRequest {
        tests: vec![input.clone()],
        dut: input,
        target: hbs_engine::RunTarget::Simulated,
        out: PathBuf::from("unopened-output"),
        selection: hbs_plan::Selection::default(),
        images: vec![ImageOverride {
            name: Name::new("app").unwrap(),
            path: PathBuf::from("unopened.bin"),
        }],
        require: None,
        expected: None,
    };
    let digest =
        Digest::new("sha256:0000000000000000000000000000000000000000000000000000000000000000")
            .unwrap();
    for phase in 0..3 {
        if phase == 1 {
            request.images.clear();
            request.require = Some(RunRequirement::Verified);
        }
        if phase == 2 {
            request.require = None;
            request.expected = Some(RunExpectations {
                profile_chain: vec![ExpectedInput {
                    path: PathBuf::from("unopened.dut.toml"),
                    digest: digest.clone(),
                }],
                input_digest: digest.clone(),
            });
        }
        let mut out = Vec::new();
        let mut err = Vec::new();
        let operation = if phase == 2 {
            "engine inputs"
        } else {
            "run options"
        };
        assert_eq!(
            run(
                &request,
                &install,
                &HostLimits::PRODUCT,
                "fixture",
                &mut out,
                &mut err
            ),
            Err(CliError::NotInThisStage { operation })
        );
        assert!(out.is_empty());
        assert_eq!(
            String::from_utf8(err).unwrap(),
            format!("hbs: {operation}: 쓸 수 없음(이 단계에 없음)\n")
        );
    }
}

#[test]
fn new_install_paths_are_beside_the_executable_even_when_nothing_exists() {
    let executable = PathBuf::from("unopened-install/hbs.exe");
    let install = Install::beside(&executable);
    assert_eq!(
        install.driver_std(),
        executable.with_file_name("hbs-driver-std.exe")
    );
    assert_eq!(install.templates(), executable.with_file_name("templates"));
}
