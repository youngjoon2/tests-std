//! The registry supply (contract 27 row b, part 2 of the service; `hbs_workspace.md` 27.30
//! and the case list of 27.36). Package S2-G8 writes the behaviour tests here. Until then the
//! one test sees the stage stub, which only the package that removes it may see (S2-CG
//! decisions 9).

use gpui::TestAppContext;
use hbs_workspace::{RegistryEvent, RegistryState};

use crate::support::{Recorder, Scratch, Services, product_place};

#[gpui::test]
fn the_registry_supply_is_not_in_this_stage(cx: &mut TestAppContext) {
    let scratch = Scratch::new("registry-stub");
    let packs = product_place(&scratch);
    let services = Services::new(&packs, cx);
    let events = Recorder::<RegistryEvent>::new(&services.registries, cx);
    cx.run_until_parked();
    let state = services
        .registries
        .read_with(cx, |registries, _| registries.state());
    assert_eq!(*state, RegistryState::NotInThisStage);
    services
        .registries
        .update(cx, |registries, cx| registries.reload(cx));
    cx.run_until_parked();
    assert_eq!(events.take(), Vec::new());
    let again = services
        .registries
        .read_with(cx, |registries, _| registries.state());
    assert!(std::sync::Arc::ptr_eq(&state, &again));
    scratch.finish();
}
