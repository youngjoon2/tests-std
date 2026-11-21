//! What the stage-2 reference transcripts (package S2-C3 row j2, `hbs_wire.md` 20) rest on for
//! this host, checked without the host: every session cites in `initialize` the type-set digest
//! `hbs-sim.exe` computes from the type files the run gives it (sections 18.1 and 19 9 of
//! `hbs_sim.md`: one `--input type` per type a role of the run's profile uses). No member of a
//! body is written by name here (`hbs_wire` is the only home of the field names, design 11 rule
//! 5): the digest is found as the JSON string of its 64 hex digits.
//!
//! The type files come from the fixtures of `hbs_catalog` (`TEXT_STD_*`, `TEXT_DEMO_FAN_TYPE`),
//! not from a path written here: the std pack is staged until the cutover S2-CX moves it, and
//! the moved path is written only in that crate's fixture code (`fixtures/README.md`, addition
//! 1), so the move changes no line of this test.

use hbs_catalog::fixtures::{
    TEXT_DEMO_FAN_TYPE, TEXT_STD_CAN, TEXT_STD_CONSOLE, TEXT_STD_DEBUGGER, TEXT_STD_RELAY,
    TEXT_STD_SUPPLY,
};
use hbs_files::{digest, registry_digest};
use hbs_schema::TypeId;

const SUPPLY: &[u8] = TEXT_STD_SUPPLY.as_bytes();
const RELAY: &[u8] = TEXT_STD_RELAY.as_bytes();
const DEBUGGER: &[u8] = TEXT_STD_DEBUGGER.as_bytes();
const CONSOLE: &[u8] = TEXT_STD_CONSOLE.as_bytes();
const CAN: &[u8] = TEXT_STD_CAN.as_bytes();
const FAN: &[u8] = TEXT_DEMO_FAN_TYPE.as_bytes();

const S1_BOOT: &str = include_str!("../../../../fixtures/s2/transcripts/s1_boot.transcript");
const S2_FLASH: &str = include_str!("../../../../fixtures/s2/transcripts/s2_flash.transcript");
const S3_CYCLE: &str = include_str!("../../../../fixtures/s2/transcripts/s3_cycle.transcript");
const SUITE: &str = include_str!("../../../../fixtures/s2/transcripts/suite.transcript");
const STREAM_FAULTS: &str =
    include_str!("../../../../fixtures/s2/transcripts/stream_faults.transcript");
const PAIR: &str = include_str!("../../../../fixtures/s2/transcripts/pair.transcript");
const SIM_STREAMS: &str =
    include_str!("../../../../fixtures/s2/transcripts/sim_streams.transcript");
const DEMO_FAN: &str = include_str!("../../../../fixtures/s2/demo/transcripts/demo_fan.transcript");

fn type_set(files: &[(&str, &[u8])]) -> String {
    let types: Vec<_> = files
        .iter()
        .map(|(id, bytes)| match TypeId::parse(id) {
            Some(id) => (id, digest(bytes)),
            None => panic!("type id {id}"),
        })
        .collect();
    registry_digest(&types).hex().to_owned()
}

// Slips: a transcript that cites a digest the simulator would not compute (another file, a
// type left out, the registry content digest of the record header instead of the type set), so
// that the real simulator could never answer its `initialize` byte for byte.
#[test]
fn every_stage_two_session_cites_the_type_set_of_the_files_its_run_gives() {
    // The types of the roles of `ecu_a` (main, ign, probe, uart, bus) and of `rig_a` (cooler,
    // main), in the order of the profile's roles; the digest does not depend on the order.
    let ecu_a = type_set(&[
        ("supply@1", SUPPLY),
        ("relay@1", RELAY),
        ("debugger@1", DEBUGGER),
        ("console@1", CONSOLE),
        ("can@1", CAN),
    ]);
    let rig_a = type_set(&[("demo.fan@1", FAN), ("supply@1", SUPPLY)]);
    assert_ne!(ecu_a, rig_a);
    for (name, text, hex) in [
        ("s1_boot", S1_BOOT, &ecu_a),
        ("s2_flash", S2_FLASH, &ecu_a),
        ("s3_cycle", S3_CYCLE, &ecu_a),
        ("suite", SUITE, &ecu_a),
        ("stream_faults", STREAM_FAULTS, &ecu_a),
        ("pair", PAIR, &ecu_a),
        ("sim_streams", SIM_STREAMS, &ecu_a),
        ("demo_fan", DEMO_FAN, &rig_a),
    ] {
        let quoted = format!("\"{hex}\"");
        let lines: Vec<&str> = text.lines().collect();
        // The first exchange is `initialize`: its request and its answer cite the digest once
        // each, and no other line does.
        assert!(lines[1].starts_with("> "), "{name}");
        assert_eq!(lines[1].matches(&quoted).count(), 1, "{name}: the request");
        assert!(lines[2].starts_with("< "), "{name}");
        assert_eq!(lines[2].matches(&quoted).count(), 1, "{name}: the answer");
        assert_eq!(text.matches(&quoted).count(), 2, "{name}");
    }
}
