//! The bodies of the skeleton answer with the stage error and build nothing. `World::new` is the
//! only way to a world and no fixture builds one, so `now`, `advance` and `invoke` are not
//! reachable until the implementation package S1-10 writes `World::new`. S1-10 replaces this
//! module with the tests of the world (`docs/interfaces/hbs_sim.md` section 14).

use hbs_bench::fixtures::{sim_board_a, sim_board_a_foreign};
use hbs_catalog::fixtures::supply_v1;
use hbs_schema::UnitTable;
use hbs_schema::fixtures::name;
use hbs_sim::{SimError, SimRole, World};

/// With the std type and each model of the slice, and without a model, the skeleton gives no
/// world: a host built on it stops before it serves. A world that answers nothing is not taken
/// for a world without rules.
#[test]
fn world_new_answers_with_the_stage_error_and_no_world() {
    let main = name("main");
    let supply = supply_v1();
    let roles = [SimRole {
        role: &main,
        device_type: &supply,
    }];
    let units = UnitTable::product();
    for model in [Some(sim_board_a()), Some(sim_board_a_foreign()), None] {
        assert_eq!(
            World::new(&roles, model.as_ref(), &units),
            Err(SimError::NotInThisStage)
        );
    }
    assert_eq!(World::new(&[], None, &units), Err(SimError::NotInThisStage));
}
