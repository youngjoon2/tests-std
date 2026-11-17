// Headless dispatch scaffolding adapted from https://github.com/zed-industries/zed,
// e8bc16acee5ae1937600d571d441c4b5d7b0d288,
// crates/gpui/src/{app/test_context.rs,keymap.rs,window.rs} (Apache-2.0).
// See ../NOTICE.md. T004's return-while-marked policy is reproduced from
// task/T004-ime-input, 83c7f252988538014955ff788bc7954438a1b53b,
// spikes/ime/src/input.rs. This is a routing probe, not a product input widget.
// No native window, IME, clipboard or synthesized desktop input is used.
#![allow(clippy::unwrap_used)]

use gpui::{
    Context, Entity, FocusHandle, IntoElement, KeyBinding, KeyDownEvent, Keystroke, NoAction,
    PlatformInput, Render, Subscription, TestAppContext, VisualTestContext, Window, actions, div,
    prelude::*, px, size,
};
use std::{cell::Cell, rc::Rc};

actions!(t058_routing_probe, [OuterCommand]);

// T058 acceptance 5 / interfaces 4.3 / WU-6. These are editing/candidate keys
// that must reach native processing without activating application bindings.
const IME_KEYS: [&str; 8] = [
    "enter",
    "escape",
    "left",
    "right",
    "up",
    "down",
    "backspace",
    "delete",
];

#[derive(Clone, Copy)]
enum Policy {
    Delegate,
    StopInListener,
    StopInInterceptor,
}

struct Probe {
    focus: FocusHandle,
    composing: Rc<Cell<bool>>,
    actions: Rc<Cell<usize>>,
    edits: Rc<Cell<usize>>,
    policy: Policy,
}

impl Render for Probe {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let actions = self.actions.clone();
        div()
            .key_context("T058Parent")
            .on_action(move |_: &OuterCommand, _, _| actions.set(actions.get() + 1))
            .child(
                div()
                    .id("probe-input")
                    .track_focus(&self.focus)
                    .key_context(if self.composing.get() {
                        "T058Input composing"
                    } else {
                        "T058Input"
                    })
                    .size_full()
                    .on_key_down(cx.listener(|this, _, _, cx| {
                        if this.composing.get() {
                            if matches!(this.policy, Policy::StopInListener) {
                                cx.stop_propagation();
                            }
                            return;
                        }
                        this.edits.set(this.edits.get() + 1);
                    })),
            )
    }
}

struct Fixture {
    view: Entity<Probe>,
    cx: VisualTestContext,
    _interceptor: Option<Subscription>,
}

impl Fixture {
    fn new(policy: Policy, bindings: bool) -> Self {
        let mut app = TestAppContext::single();
        let composing = Rc::new(Cell::new(true));
        let intercepted_composition = composing.clone();
        let window = app.open_window(size(px(300.), px(80.)), move |window, cx| {
            let focus = cx.focus_handle();
            window.focus(&focus, cx);
            Probe {
                focus,
                composing,
                actions: Rc::new(Cell::new(0)),
                edits: Rc::new(Cell::new(0)),
                policy,
            }
        });
        let view = window.root(&mut app).unwrap();
        let mut cx = VisualTestContext::from_window(window.into(), &app);
        if bindings {
            cx.update(|_, cx| {
                cx.bind_keys(
                    IME_KEYS.map(|key| KeyBinding::new(key, OuterCommand, Some("T058Parent"))),
                );
            });
        }
        let interceptor = matches!(policy, Policy::StopInInterceptor).then(|| {
            cx.update(|_, cx| {
                cx.intercept_keystrokes(move |_, _, cx| {
                    if intercepted_composition.get() {
                        cx.stop_propagation();
                    }
                })
            })
        });
        cx.update(|window, cx| window.draw(cx).clear(cx));
        Self {
            view,
            cx,
            _interceptor: interceptor,
        }
    }

    fn add_no_action_guard(&mut self) {
        self.cx.update(|_, cx| {
            cx.bind_keys(
                IME_KEYS
                    .map(|key| KeyBinding::new(key, NoAction {}, Some("T058Input && composing"))),
            );
        });
    }

    fn dispatch_all(&mut self) -> Vec<(String, bool, usize, usize)> {
        IME_KEYS
            .into_iter()
            .map(|key| {
                self.cx.update(|window, cx| {
                    let probe = self.view.read(cx);
                    probe.actions.set(0);
                    probe.edits.set(0);
                    let result = window.dispatch_event(
                        PlatformInput::KeyDown(KeyDownEvent {
                            keystroke: Keystroke::parse(key).unwrap(),
                            is_held: false,
                            prefer_character_input: false,
                        }),
                        cx,
                    );
                    let probe = self.view.read(cx);
                    (
                        key.to_owned(),
                        result.propagate,
                        probe.actions.get(),
                        probe.edits.get(),
                    )
                })
            })
            .collect()
    }

    fn assert_native_only(&mut self) {
        let observed = self.dispatch_all();
        // gpui_windows/events.rs:426-450 and platform.rs:1205-1212 use
        // !propagate as "handled" before native TranslateMessage/DispatchMessage.
        // WU-6 needs BOTH native eligibility and no Studio action/edit.
        let required: Vec<_> = IME_KEYS.map(|key| (key.to_owned(), true, 0, 0)).into();
        assert_eq!(observed, required, "(key, native route, action, edit)");
    }
}

#[test]
fn unmarked_probe_still_dispatches_application_bindings() {
    let mut f = Fixture::new(Policy::Delegate, true);
    f.cx.update(|_, cx| {
        f.view.update(cx, |probe, cx| {
            probe.composing.set(false);
            cx.notify();
        });
    });
    for (_, native, actions, edits) in f.dispatch_all() {
        assert!(!native);
        assert_eq!(actions, 1);
        assert_eq!(edits, 0);
    }
}

#[test]
fn composing_delegate_must_not_dispatch_application_bindings() {
    Fixture::new(Policy::Delegate, true).assert_native_only();
}

#[test]
fn composing_listener_stop_must_keep_native_route_open() {
    Fixture::new(Policy::StopInListener, false).assert_native_only();
}

#[test]
fn composing_interceptor_stop_must_keep_native_route_open() {
    Fixture::new(Policy::StopInInterceptor, true).assert_native_only();
}

#[test]
fn scoped_no_action_guard_suppresses_earlier_parent_bindings() {
    let mut f = Fixture::new(Policy::Delegate, true);
    f.add_no_action_guard();
    f.assert_native_only();
}

#[test]
fn scoped_no_action_guard_must_survive_later_global_bindings() {
    let mut f = Fixture::new(Policy::Delegate, true);
    f.add_no_action_guard();
    f.cx.update(|_, cx| {
        cx.bind_keys(IME_KEYS.map(|key| KeyBinding::new(key, OuterCommand, None)));
    });
    f.assert_native_only();
}
