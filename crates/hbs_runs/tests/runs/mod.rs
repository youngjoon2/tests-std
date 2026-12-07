//! N owns the control transcripts used to exercise Runs.
mod fx_ask3;
#[cfg(feature = "fixtures")]
mod fx_start;
mod live;
mod person;
mod refusal_words;
mod replay;
mod second_stop;
mod started_by;
#[cfg(feature = "fixtures")]
mod state_words;
mod values;
use crate::support;

#[test]
fn scripts_cover_the_distinct_run_boundaries_before_any_model_is_driven() {
    let keys = support::SCRIPTS
        .iter()
        .map(|(key, _)| *key)
        .collect::<Vec<_>>();
    assert_eq!(
        keys,
        [
            "handshake",
            "boot",
            "stop",
            "digest",
            "refused",
            "engine_lost",
            "outcome_unknown",
            "heartbeat"
        ]
    );
    let folder = hbs_testkit::scratch_dir("run-control");
    let replay = support::replay(&folder, support::SCRIPTS[6].1);
    assert_eq!(
        std::fs::read(hbs_testkit::peer::script_path(&replay)).expect("scratch script"),
        support::SCRIPTS[6].1.as_bytes()
    );
    std::fs::remove_dir_all(folder).expect("remove scratch replay");
}
