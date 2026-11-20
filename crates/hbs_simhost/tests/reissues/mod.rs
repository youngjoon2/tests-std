//! What the re-issued stage-1 sessions (`fixtures/s2/transcripts/a_<id>.transcript`, package
//! S2-C3 row j3, `hbs_wire.md` 21) rest on for this host, checked without the host: every
//! session cites in `initialize` the type-set digest `hbs-sim.exe` computes from the one type
//! file a run on `board_a` gives it, the stage-2 `supply.type.toml` (`hbs_sim.md` 18.1: one
//! `--input type` per type a role of the profile uses; `board_a` has the one role `main`). No
//! member of a body is written by name here (`hbs_wire` is the only home of the field names,
//! design 11 rule 5): the digest is found as the JSON string of its 64 hex digits.
//!
//! Both type files come from the fixtures of `hbs_catalog`, not from a path written here: the
//! stage-2 file is `TEXT_STD_SUPPLY` (the staged std pack, which the cutover S2-CX moves to
//! `packs/std/`), the stage-1 file is `TEXT_SUPPLY_V1` (which S2-CX points at the frozen copy of
//! the stage-1 bytes under `fixtures/s1/`, plan L-8). So the move changes no line of this test
//! and the stage-1 type set stays the stage-1 bytes' (`fixtures/README.md`, addition 1).

use hbs_catalog::fixtures::{TEXT_STD_SUPPLY, TEXT_SUPPLY_V1};
use hbs_files::{digest, registry_digest};
use hbs_schema::TypeId;

const SUPPLY: &[u8] = TEXT_STD_SUPPLY.as_bytes();
const STAGE_ONE_SUPPLY: &[u8] = TEXT_SUPPLY_V1.as_bytes();

const PASS: &str = include_str!("../../../../fixtures/s2/transcripts/a_pass.transcript");
const FAIL_CURRENT: &str =
    include_str!("../../../../fixtures/s2/transcripts/a_fail_current.transcript");
const FAIL_TEARDOWN: &str =
    include_str!("../../../../fixtures/s2/transcripts/a_fail_teardown.transcript");
const FOREIGN_SETPOINT: &str =
    include_str!("../../../../fixtures/s2/transcripts/a_foreign_setpoint.transcript");
const NO_VERDICT: &str =
    include_str!("../../../../fixtures/s2/transcripts/a_no_verdict.transcript");
const SIM_FAULTS: &str =
    include_str!("../../../../fixtures/s2/transcripts/a_sim_faults.transcript");
const PEER_FAULTS: &str =
    include_str!("../../../../fixtures/s2/transcripts/a_peer_faults.transcript");
const SIM_LOST: &str = include_str!("../../../../fixtures/s2/transcripts/a_sim_lost.transcript");

fn type_set(supply: &[u8]) -> String {
    let Some(id) = TypeId::parse("supply@1") else {
        panic!("type id supply@1");
    };
    registry_digest(&[(id, digest(supply))]).hex().to_owned()
}

// Slips: a re-issued session that still cites the stage-1 type set (the stage-1
// `supply.type.toml`, `a60433e3...`), cites the registry content digest of the record header
// instead, or cites the digest anywhere but in the two `initialize` lines: the real simulator,
// given the stage-2 file, could never answer it byte for byte.
#[test]
fn every_reissued_session_cites_the_type_set_of_the_stage_two_supply() {
    let stage_two = type_set(SUPPLY);
    let stage_one = type_set(STAGE_ONE_SUPPLY);
    assert_ne!(stage_two, stage_one);
    for (name, text) in [
        ("a_pass", PASS),
        ("a_fail_current", FAIL_CURRENT),
        ("a_fail_teardown", FAIL_TEARDOWN),
        ("a_foreign_setpoint", FOREIGN_SETPOINT),
        ("a_no_verdict", NO_VERDICT),
        ("a_sim_faults", SIM_FAULTS),
        ("a_peer_faults", PEER_FAULTS),
        ("a_sim_lost", SIM_LOST),
    ] {
        let quoted = format!("\"{stage_two}\"");
        let lines: Vec<&str> = text.lines().collect();
        assert!(lines[1].starts_with("> "), "{name}");
        assert_eq!(lines[1].matches(&quoted).count(), 1, "{name}: the request");
        assert!(lines[2].starts_with("< "), "{name}");
        assert_eq!(lines[2].matches(&quoted).count(), 1, "{name}: the answer");
        assert_eq!(text.matches(&quoted).count(), 2, "{name}");
        assert!(!text.contains(&stage_one), "{name}: the stage-1 type set");
    }
}
