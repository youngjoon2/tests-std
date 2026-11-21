//! The window first (`hbstudio.md` 49.26 "창이 먼저다", 49.20 item 1; S2-CG plan 1.2 wave 3):
//! with pack places, the main window still opens on the UI-state answer alone, while the
//! registry supply is not ready yet (PF-5).

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use gpui::TestAppContext;
use hbs_workspace::{RegistryEvent, RegistryState, UiStateEvent};

use crate::support::{AppHarness, ScratchApp};

/// How often the test asks a registry that became ready before the window opened to load
/// again. One is enough for any order of the two reads; the bound only ends a run in which the
/// window never opens.
const RELOADS_MAX: u32 = 8;

/// One thing that happened, in the order it happened.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Seen {
    /// The UI state answered; whether the main window was open right after the assembly
    /// handled the answer, and whether the registry was ready then.
    UiState { window: bool, registry_ready: bool },
    /// The registry became ready; whether the main window was open then.
    RegistryReady { window: bool },
}

/// Catches a window that waits for the registry supply. Which of the two background reads ends
/// first is the test scheduler's choice, so the registry is kept loading until the window opens,
/// as a registry slower than the one small UI-state read would be: whenever it becomes ready
/// with no window yet, the test asks it to load again (`Registries::reload`). The window must
/// open in the handling of the UI-state answer, while the registry loads.
#[gpui::test]
fn the_window_opens_before_the_registry_is_ready(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("hbstudio-scenario-window");
    scratch.write_scenario();
    let mut h = AppHarness::start(cx, scratch.inputs_with_packs()).unwrap();
    let (store, registries) = h.read(|assembly, _| {
        (
            assembly.models().ui_state().clone(),
            assembly.models().registries().unwrap().clone(),
        )
    });
    assert!(matches!(
        *h.cx.read(|cx| registries.read(cx).state()),
        RegistryState::Loading { previous: None }
    ));
    assert_eq!(h.read(|assembly, _| assembly.main_window()), None);
    let seen: Rc<RefCell<Vec<Seen>>> = Rc::default();
    let reloads = Rc::new(Cell::new(0));
    // Subscribed after the assembly: each handler runs after the assembly's for the same
    // event.
    let subscriptions = h.cx.update(|cx| {
        let assembly = h.assembly.clone();
        let registries_read = registries.clone();
        let sink = Rc::clone(&seen);
        let on_store = cx.subscribe(&store, move |_, event: &UiStateEvent, cx| {
            if let UiStateEvent::Loaded(_) = event {
                let window = assembly.read(cx).main_window().is_some();
                let registry_ready =
                    matches!(*registries_read.read(cx).state(), RegistryState::Ready(_));
                sink.borrow_mut().push(Seen::UiState {
                    window,
                    registry_ready,
                });
            }
        });
        let assembly = h.assembly.clone();
        let sink = Rc::clone(&seen);
        let count = Rc::clone(&reloads);
        let on_registry = cx.subscribe(&registries, move |registries, _: &RegistryEvent, cx| {
            if !matches!(*registries.read(cx).state(), RegistryState::Ready(_)) {
                return;
            }
            let window = assembly.read(cx).main_window().is_some();
            sink.borrow_mut().push(Seen::RegistryReady { window });
            if !window && count.get() < RELOADS_MAX {
                count.set(count.get() + 1);
                registries.update(cx, |registries, cx| registries.reload(cx));
            }
        });
        [on_store, on_registry]
    });
    h.settle();
    drop(subscriptions);
    let seen = seen.borrow().clone();
    let Some(answer) = seen
        .iter()
        .position(|seen| matches!(seen, Seen::UiState { .. }))
    else {
        panic!("the UI state never answered: {seen:?}");
    };
    assert_eq!(
        seen[answer],
        Seen::UiState {
            window: true,
            registry_ready: false,
        },
        "{seen:?}"
    );
    // And the registry the window did not wait for became ready after it.
    assert_eq!(
        seen.last(),
        Some(&Seen::RegistryReady { window: true }),
        "{seen:?}"
    );
    assert!(matches!(
        *h.cx.read(|cx| registries.read(cx).state()),
        RegistryState::Ready(_)
    ));
    drop(h);
    scratch.finish();
}
