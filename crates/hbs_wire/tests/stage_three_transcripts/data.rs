//! Hand file inventory. No codec, planner, engine, or fold builds these references.

use crate::support::File;

pub const HANDSHAKE: &str = include_str!("../../../../fixtures/s3/control/c_handshake.transcript");
pub const BOOT: &str = include_str!("../../../../fixtures/s3/control/c_s1_boot.transcript");
pub const DIGEST: &str = include_str!("../../../../fixtures/s3/control/c_digest.transcript");
pub const REFUSED: &str = include_str!("../../../../fixtures/s3/control/c_refused.transcript");
pub const STOP: &str = include_str!("../../../../fixtures/s3/control/c_stop.transcript");
pub const HELD: &str = include_str!("../../../../fixtures/s3/control/held_sim.script");
pub const LOST: &str = include_str!("../../../../fixtures/s3/control/c_engine_lost.script");
pub const UNKNOWN: &str = include_str!("../../../../fixtures/s3/control/c_outcome_unknown.script");
pub const HEARTBEAT: &str = include_str!("../../../../fixtures/s3/control/c_heartbeat.script");
pub const CONTROL: &str = include_str!("../../../../fixtures/s3/control/variants.lines");
pub const DEVICE: &str = include_str!("../../../../fixtures/s3/transcripts/variants.lines");
pub const OLD_LOST: &str =
    include_str!("../../../../fixtures/s2/transcripts/a_sim_lost.transcript");
pub const BOOT_RECORD: &str = include_str!("../../../../fixtures/s2/runs/s1_boot.run.jsonl");
pub const REFUSED_RECORD: &str =
    include_str!("../../../../fixtures/s2/runs/a_limit_static.run.jsonl");
pub const LOST_RECORD: &str = include_str!("../../../../fixtures/s2/runs/a_sim_lost.run.jsonl");
pub const RUN_DIGESTS: &str = include_str!("../../../../fixtures/s2/digests/runs.txt");

pub fn files() -> Vec<File> {
    [
        ("c_handshake.transcript", HANDSHAKE, 5),
        ("c_s1_boot.transcript", BOOT, 10),
        ("c_digest.transcript", DIGEST, 7),
        ("c_refused.transcript", REFUSED, 8),
        ("c_stop.transcript", STOP, 12),
        ("held_sim.script", HELD, 15),
        ("c_engine_lost.script", LOST, 7),
        ("c_outcome_unknown.script", UNKNOWN, 5),
        ("c_heartbeat.script", HEARTBEAT, 13),
        ("control/variants.lines", CONTROL, 30),
        ("transcripts/variants.lines", DEVICE, 23),
    ]
    .into_iter()
    .map(|(name, text, lines)| File { name, text, lines })
    .collect()
}
