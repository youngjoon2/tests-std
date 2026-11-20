//! The simulation model of the example project (contract 24, `hbs_bench.md` 5.3): the digest of
//! the exact bytes of `fixtures/s2/example/duts/ecu_a.sim.toml` equals its line in
//! `fixtures/s2/digests/model.txt` and the digest fixture of `hbs_bench`, and the file is TOML
//! that `parse_toml` reads.

use hbs_bench::fixtures::{TEXT_DIGESTS_MODEL, TEXT_SIM_ECU_A, digest_sim_ecu_a};
use hbs_files::{digest, parse_toml};
use hbs_schema::Digest;

#[test]
fn the_model_has_the_digest_of_model_txt() {
    let mut lines = TEXT_DIGESTS_MODEL.lines();
    assert_eq!(lines.next(), Some("hbs-digests 1"));
    let listed: Vec<&str> = lines.collect();
    assert_eq!(listed.len(), 1);
    let Some((written, path)) = listed[0].split_once("  ") else {
        panic!("no two spaces in `{}`", listed[0]);
    };
    assert_eq!(path, "fixtures/s2/example/duts/ecu_a.sim.toml");
    let written = Digest::new(written).unwrap_or_else(|| panic!("not a digest: `{written}`"));
    assert_eq!(digest(TEXT_SIM_ECU_A.as_bytes()), written);
    assert_eq!(digest_sim_ecu_a(), written);
}

#[test]
fn the_model_is_toml_that_parse_toml_reads() {
    let read = parse_toml(TEXT_SIM_ECU_A.as_bytes());
    assert!(read.is_ok(), "{read:?}");
}
