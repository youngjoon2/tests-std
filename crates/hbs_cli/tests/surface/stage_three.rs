#![cfg(test)]

use std::{io::Write, path::PathBuf};

use hbs_cli::*;
use hbs_schema::Nanos;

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
}

#[test]
fn console_signals_share_the_safety_input_path() {
    for signal in [
        ConsoleSignal::Interrupt,
        ConsoleSignal::Break,
        ConsoleSignal::Close,
        ConsoleSignal::Logoff,
        ConsoleSignal::Shutdown,
        ConsoleSignal::Suspend,
    ] {
        assert!(matches!(
            console_input(signal, Nanos(17)),
            Ok(hbs_engine::Input::Safety(_))
        ));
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

/// Package PKX (ADR 0060, `hbs_cli.md` 「꾸러미 PKX」): the four pack commands keep their
/// signatures and the exit codes of their table. Catches a code moved (a digest mismatch as 2, an
/// empty disable as 0) and a signature that no longer takes the store it writes.
#[test]
fn the_pack_commands_of_pkx_keep_their_signatures_and_codes() {
    type Develop = fn(
        &PackEnableRequest,
        &Install,
        &hbs_machine_store::read::StoreRoot,
        &mut dyn std::io::BufRead,
        &mut dyn Write,
        &mut dyn Write,
    ) -> Result<PackEnableCode, CliError>;
    type Digest =
        fn(&PackDigestRequest, &mut dyn Write, &mut dyn Write) -> Result<PackDigestCode, CliError>;
    type InstallFn = fn(
        &PackInstallRequest,
        &Install,
        &hbs_machine_store::read::StoreRoot,
        &mut dyn Write,
        &mut dyn Write,
    ) -> Result<PackInstallCode, CliError>;
    type Disable = fn(
        &PackDisableRequest,
        &hbs_machine_store::read::StoreRoot,
        &mut dyn Write,
        &mut dyn Write,
    ) -> Result<PackDisableCode, CliError>;
    let _: Develop = pack_develop;
    let _: Digest = pack_digest;
    let _: InstallFn = pack_install;
    let _: Disable = pack_disable;
    assert_eq!(
        [PackDigestCode::Printed as u8, PackDigestCode::Errored as u8],
        [0, 2]
    );
    assert_eq!(
        [
            PackInstallCode::Installed as u8,
            PackInstallCode::DigestMismatch as u8,
            PackInstallCode::Errored as u8
        ],
        [0, 1, 2]
    );
    assert_eq!(
        [
            PackDisableCode::Disabled as u8,
            PackDisableCode::NothingRecorded as u8,
            PackDisableCode::Errored as u8
        ],
        [0, 1, 2]
    );
}
