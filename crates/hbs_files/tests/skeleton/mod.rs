//! The stage stubs of the contract skeleton. The implementation package S1-7 replaces these
//! tests with tests of the four bodies.

use std::path::Path;

use hbs_bench::fixtures::{TEXT_DUT_BOARD_A, digest_dut_board_a};
use hbs_files::{InputError, TomlError, parse_toml, profile_name_of, read_input, resolve_sibling};

#[test]
fn parse_toml_answers_the_stage_error() {
    assert_eq!(
        parse_toml(TEXT_DUT_BOARD_A.as_bytes()),
        Err(TomlError::NotInThisStage)
    );
    assert_eq!(parse_toml(b""), Err(TomlError::NotInThisStage));
}

#[test]
fn read_input_answers_the_stage_error_and_reads_nothing() {
    let missing = Path::new("this file is not read");
    assert_eq!(read_input(missing, None), Err(InputError::NotInThisStage));
    assert_eq!(
        read_input(missing, Some(&digest_dut_board_a())),
        Err(InputError::NotInThisStage)
    );
}

#[test]
fn the_path_rules_answer_the_stage_error() {
    let profile = Path::new("duts/board_a.dut.toml");
    assert_eq!(
        resolve_sibling(profile, "board_a.sim.toml"),
        Err(InputError::NotInThisStage)
    );
    assert_eq!(profile_name_of(profile), Err(InputError::NotInThisStage));
}
