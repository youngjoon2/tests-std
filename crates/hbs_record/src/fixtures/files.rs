//! The reference records and the digest file of contract 19, embedded, and the digests they
//! cite.
//!
//! `fixtures/s1/digests/runs.txt` lists the registry digest and the run input digest of every
//! scenario as the digests of the files under `fixtures/s1/runs/digest_texts/` that hold the
//! exact text that was hashed (plan 3.11). The values below are the values of that file,
//! written by hand.

use hbs_schema::Digest;

pub const TEXT_RUN_PASS: &str = include_str!("../../../../fixtures/s1/runs/pass.run.jsonl");
pub const TEXT_RUN_FAIL_CURRENT: &str =
    include_str!("../../../../fixtures/s1/runs/fail_current.run.jsonl");
pub const TEXT_RUN_FAIL_TEARDOWN: &str =
    include_str!("../../../../fixtures/s1/runs/fail_teardown.run.jsonl");
pub const TEXT_RUN_LIMIT_STATIC: &str =
    include_str!("../../../../fixtures/s1/runs/limit_static.run.jsonl");
pub const TEXT_RUN_FOREIGN_SETPOINT: &str =
    include_str!("../../../../fixtures/s1/runs/foreign_setpoint.run.jsonl");
pub const TEXT_RUN_NOTHING: &str = include_str!("../../../../fixtures/s1/runs/nothing.run.jsonl");
pub const TEXT_RUN_NO_VERDICT: &str =
    include_str!("../../../../fixtures/s1/runs/no_verdict.run.jsonl");
pub const TEXT_RUN_PEER_FAULTS: &str =
    include_str!("../../../../fixtures/s1/runs/peer_faults.run.jsonl");
pub const TEXT_RUN_SIM_LOST: &str = include_str!("../../../../fixtures/s1/runs/sim_lost.run.jsonl");

/// `fixtures/s1/runs/variants.lines`: one record line for every line kind, member and
/// spelling that no scenario record holds. The typed form is
/// [`line_variants`](crate::fixtures::line_variants).
pub const TEXT_VARIANTS: &str = include_str!("../../../../fixtures/s1/runs/variants.lines");

/// `fixtures/s1/runs/peer_faults_results.lines`: after the version line `hbs-lines 1 raw
/// result`, the JSON text of the `result` member of the two replies of `peer_faults` that are
/// not understood (tests 8 and 9), as the replay peer sends them. The records keep each as the
/// `text` of a `not_understood` detail.
pub const TEXT_RAW_RESULTS: &str =
    include_str!("../../../../fixtures/s1/runs/peer_faults_results.lines");

/// `fixtures/s1/digests/runs.txt`.
pub const TEXT_DIGESTS_RUNS: &str = include_str!("../../../../fixtures/s1/digests/runs.txt");

fn digest(fixture: &str, text: &str) -> Digest {
    match Digest::new(text) {
        Some(digest) => digest,
        None => panic!("hbs_record::fixtures::{fixture}: `{text}` is not a digest"),
    }
}

/// The registry digest of the std pack of stage 1 (`supply@1` alone): the digest of
/// `digest_texts/registry.txt`.
pub fn registry_digest() -> Digest {
    digest(
        "registry_digest",
        "sha256:a60433e3347ce4fee2059f929633e67f12cc5e14430a53bc8d89d44357e2901f",
    )
}

pub fn run_input_digest_pass() -> Digest {
    digest(
        "run_input_digest_pass",
        "sha256:21d6920b3660682c4e6aee5d7cb9eea198c1ed078c7973c956adc9c9bfb37afa",
    )
}

pub fn run_input_digest_fail_current() -> Digest {
    digest(
        "run_input_digest_fail_current",
        "sha256:46f2db83be48e1075d1b6984c5d5bef34a4558637f0af25850445026c0006ea4",
    )
}

pub fn run_input_digest_fail_teardown() -> Digest {
    digest(
        "run_input_digest_fail_teardown",
        "sha256:8d322887e70c4043282ad75c9746d65336d13214ada5589682543c0784790f9b",
    )
}

pub fn run_input_digest_limit_static() -> Digest {
    digest(
        "run_input_digest_limit_static",
        "sha256:707033109d92261672ac0342b4ece3de0510c85f9e3b6dd4b2a3e14335d3fb17",
    )
}

pub fn run_input_digest_foreign_setpoint() -> Digest {
    digest(
        "run_input_digest_foreign_setpoint",
        "sha256:70c3f8f3e0470a1ebc6a55bb93d185934a0fc1506f1595e3ef265ce874c509c9",
    )
}

pub fn run_input_digest_nothing() -> Digest {
    digest(
        "run_input_digest_nothing",
        "sha256:fbe87e554bf93c134c97b0972d87a8269304357d3caa959fc8fc579174f72841",
    )
}

pub fn run_input_digest_no_verdict() -> Digest {
    digest(
        "run_input_digest_no_verdict",
        "sha256:9e455b905395da64752554ef9a737e2d0ea6de9ab57c9b3ce88057ef6d998467",
    )
}

pub fn run_input_digest_peer_faults() -> Digest {
    digest(
        "run_input_digest_peer_faults",
        "sha256:f042532ce888e360c7532207c0631f25b658424ae6b9b81769898987c9f8ae4e",
    )
}

/// `sim_lost` runs `pass.hbt` with `board_a`: the same inputs as `pass`, so the same digest.
pub fn run_input_digest_sim_lost() -> Digest {
    digest(
        "run_input_digest_sim_lost",
        "sha256:21d6920b3660682c4e6aee5d7cb9eea198c1ed078c7973c956adc9c9bfb37afa",
    )
}
