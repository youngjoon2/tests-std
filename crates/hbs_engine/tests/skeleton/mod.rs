//! `Engine::new` of the skeleton answers with the stage error and builds nothing. The engine is
//! the only way to a checked call and no fixture builds one, so `handle` and `is_finished` are not
//! reachable until the implementation package S1-11 writes `Engine::new`. S1-11 replaces this
//! module with the tests of the engine (`docs/interfaces/hbs_engine.md` section 13).

use std::sync::Arc;

use hbs_catalog::fixtures::registry_std;
use hbs_engine::{Engine, EngineError, RunConfig, RunTarget};

use crate::support::scenarios;

/// With every runnable plan of the slice and its declarations, the skeleton gives no engine: a
/// host built on it stops before it runs anything. An engine that answers nothing is not taken for
/// a run without tests.
#[test]
fn engine_new_answers_with_the_stage_error() {
    let registry = Arc::new(registry_std());
    let config = RunConfig {
        target: RunTarget::Simulated,
        call_deadline_ms: 5000,
    };
    let mut runnable = 0;
    for scenario in scenarios() {
        let Some(plan) = scenario.runnable else {
            continue;
        };
        let engine = Engine::new(
            plan(),
            Arc::clone(&registry),
            Arc::new((scenario.dut)()),
            config,
        );
        assert_eq!(
            engine.map(|engine| engine.is_finished()),
            Err(EngineError::NotInThisStage),
            "{}",
            scenario.id
        );
        runnable += 1;
    }
    assert_eq!(runnable, 8);
}
