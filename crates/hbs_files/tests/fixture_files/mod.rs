//! The digests of the fixture files of the slice: `digest` of the exact bytes equals the
//! value in the digest file of the owner and the owner's Rust digest fixture, for the three
//! digest files of stage 1 (`tests.txt`, `types.txt`, `duts.txt`), the digest file of the
//! stage-2 test corpus (`fixtures/s2/digests/tests.txt`, contract 22) and the digest file of
//! the scenario texts of contract 29 (`fixtures/s2/digests/scenarios.txt`).

use hbs_bench::fixtures::{
    TEXT_DIGESTS_DUTS, TEXT_DUT_BOARD_A, TEXT_DUT_BOARD_A_FOREIGN, TEXT_SIM_BOARD_A,
    TEXT_SIM_BOARD_A_FOREIGN, digest_dut_board_a, digest_dut_board_a_foreign, digest_sim_board_a,
    digest_sim_board_a_foreign,
};
use hbs_catalog::fixtures::{TEXT_DIGESTS_TYPES, TEXT_SUPPLY_V1, digest_supply_v1};
use hbs_files::digest;
use hbs_schema::Digest;
use hbs_script::fixtures::{
    TEXT_BOOT, TEXT_DIGESTS_SCENARIOS, TEXT_DIGESTS_TESTS, TEXT_DIGESTS_TESTS_S2,
    TEXT_FAIL_CURRENT, TEXT_FAIL_TEARDOWN, TEXT_FOREIGN_SETPOINT, TEXT_LIMIT_STATIC,
    TEXT_NO_VERDICT, TEXT_NOTHING, TEXT_PAIR_A, TEXT_PAIR_B, TEXT_PASS, TEXT_PEER_FAULTS,
    TEXT_POWER, TEXT_S1_BOOT, TEXT_S2_FLASH, TEXT_S3_CYCLE, TEXT_STREAM_FAULTS, TEXT_SUITE,
    digest_boot, digest_fail_current, digest_fail_teardown, digest_foreign_setpoint,
    digest_limit_static, digest_no_verdict, digest_nothing, digest_pair_a, digest_pair_b,
    digest_pass, digest_peer_faults, digest_power, digest_s1_boot, digest_s2_flash,
    digest_s3_cycle, digest_stream_faults, digest_suite,
};

/// The listed lines of a digest file: `sha256:<hex>`, two spaces, the path.
fn listed(file: &str) -> Vec<(Digest, &str)> {
    let mut lines = file.lines();
    assert_eq!(lines.next(), Some("hbs-digests 1"));
    lines
        .map(|line| {
            let (digest, path) = line
                .split_once("  ")
                .unwrap_or_else(|| panic!("no two spaces in `{line}`"));
            let digest = Digest::new(digest).unwrap_or_else(|| panic!("not a digest: `{line}`"));
            (digest, path)
        })
        .collect()
}

fn check(file: &str, files: &[(&str, &str, Digest)]) {
    let listed = listed(file);
    assert_eq!(listed.len(), files.len());
    for ((written, path), (expected_path, text, fixture)) in listed.iter().zip(files) {
        assert_eq!(path, expected_path);
        assert_eq!(digest(text.as_bytes()), *written, "{path}");
        assert_eq!(*fixture, *written, "{path}");
    }
}

#[test]
fn the_dut_files_have_the_digests_of_duts_txt() {
    check(
        TEXT_DIGESTS_DUTS,
        &[
            (
                "fixtures/s1/project/duts/board_a.dut.toml",
                TEXT_DUT_BOARD_A,
                digest_dut_board_a(),
            ),
            (
                "fixtures/s1/project/duts/board_a.sim.toml",
                TEXT_SIM_BOARD_A,
                digest_sim_board_a(),
            ),
            (
                "fixtures/s1/project/duts/board_a_foreign.dut.toml",
                TEXT_DUT_BOARD_A_FOREIGN,
                digest_dut_board_a_foreign(),
            ),
            (
                "fixtures/s1/project/duts/board_a_foreign.sim.toml",
                TEXT_SIM_BOARD_A_FOREIGN,
                digest_sim_board_a_foreign(),
            ),
        ],
    );
}

#[test]
fn the_test_files_have_the_digests_of_tests_txt() {
    let path = |id: &str| format!("fixtures/s1/project/tests/{id}.hbt");
    let paths = [
        path("pass"),
        path("fail_current"),
        path("fail_teardown"),
        path("limit_static"),
        path("foreign_setpoint"),
        path("nothing"),
        path("no_verdict"),
        path("peer_faults"),
    ];
    check(
        TEXT_DIGESTS_TESTS,
        &[
            (&paths[0], TEXT_PASS, digest_pass()),
            (&paths[1], TEXT_FAIL_CURRENT, digest_fail_current()),
            (&paths[2], TEXT_FAIL_TEARDOWN, digest_fail_teardown()),
            (&paths[3], TEXT_LIMIT_STATIC, digest_limit_static()),
            (&paths[4], TEXT_FOREIGN_SETPOINT, digest_foreign_setpoint()),
            (&paths[5], TEXT_NOTHING, digest_nothing()),
            (&paths[6], TEXT_NO_VERDICT, digest_no_verdict()),
            (&paths[7], TEXT_PEER_FAULTS, digest_peer_faults()),
        ],
    );
}

#[test]
fn the_type_file_has_the_digest_of_types_txt() {
    check(
        TEXT_DIGESTS_TYPES,
        &[(
            "fixtures/s1/types/supply.type.toml",
            TEXT_SUPPLY_V1,
            digest_supply_v1(),
        )],
    );
}

#[test]
fn the_stage_2_test_files_have_the_digests_of_the_stage_2_tests_txt() {
    let path = |file: &str| format!("fixtures/s2/example/{file}");
    let paths = [
        path("tests/s1_boot.hbt"),
        path("tests/s2_flash.hbt"),
        path("tests/s3_cycle.hbt"),
        path("tests/boot.hbt"),
        path("commands/power.hbt"),
    ];
    check(
        TEXT_DIGESTS_TESTS_S2,
        &[
            (&paths[0], TEXT_S1_BOOT, digest_s1_boot()),
            (&paths[1], TEXT_S2_FLASH, digest_s2_flash()),
            (&paths[2], TEXT_S3_CYCLE, digest_s3_cycle()),
            (&paths[3], TEXT_BOOT, digest_boot()),
            (&paths[4], TEXT_POWER, digest_power()),
        ],
    );
}

/// The scenario texts of contract 29 (`fixtures/s2/digests/scenarios.txt`, row g).
#[test]
fn the_scenario_texts_have_the_digests_of_scenarios_txt() {
    let path = |file: &str| format!("fixtures/s2/example/tests/{file}");
    let paths = [
        path("suite.hbt"),
        path("stream_faults.hbt"),
        path("pair_a.hbt"),
        path("pair_b.hbt"),
    ];
    check(
        TEXT_DIGESTS_SCENARIOS,
        &[
            (&paths[0], TEXT_SUITE, digest_suite()),
            (&paths[1], TEXT_STREAM_FAULTS, digest_stream_faults()),
            (&paths[2], TEXT_PAIR_A, digest_pair_a()),
            (&paths[3], TEXT_PAIR_B, digest_pair_b()),
        ],
    );
}
