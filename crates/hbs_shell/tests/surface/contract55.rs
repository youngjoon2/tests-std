//! The working functions of contract 55 (S3-CGa row a0; G plan 4.2; `hbs_shell.md` 55.9): the
//! four keys that run a registrant's command and the reserved keys beside them, the value
//! types and the error texts, the accessors of a tab without subviews, and the probes of
//! appendix V 2.6, V-3 (a registrant's view in the box of the kit's overlay layer, with the
//! root's key bindings reaching it) and V-4 (three subviews of one tab: a hidden one keeps its
//! state, focus moves when the subview changes, the record names the drawn one).
//!
//! Only what stays true when package S3-GS fills the stubs is tested here (G plan G-16). The
//! stubs themselves are seen in the modules `subviews`, `dialog` and `panels`, which S3-GS
//! rewrites.
//
// Headless GPUI window, key, focus, scroll and paint APIs: Apache-2.0 sources listed in
// ../../NOTICE.md. The probes build their own small roots the way the shell builds its root.

use crate::support::{ShellHarness, WINDOW};
use crate::tabs::{open, tab_id};
use gpui::{
    App, AppContext, Bounds, Context, Entity, FocusHandle, Focusable, IntoElement, KeyBinding,
    KeyDownEvent, Keystroke, ParentElement, Pixels, PlatformInput, Render, ScrollHandle,
    SharedString, Styled, TestAppContext, VisualTestContext, Window, actions, canvas, div, point,
    prelude::*, px,
};
use hbs_shell::{
    Availability, Command, CommandContext, DialogId, OneLine, PROBLEMS_SHOW, RESERVED_KEYS,
    RUN_RERUN, RUN_START, RUN_STOP, Rect, ShellError, ShellOverlay, SubviewFrame, SubviewId,
    TabError, TabEvent,
};
use hbs_ui::{
    InputTextStyle, TextInput, UiAppearance, install_text_input_keymap, modal::overlay_layer,
};
use std::{cell::Cell, collections::HashSet, rc::Rc};

fn one_line(text: &'static str) -> OneLine {
    OneLine::new(text).unwrap()
}

fn subview_id(text: &'static str) -> SubviewId {
    SubviewId::new(text).unwrap()
}

// --- values and texts ---------------------------------------------------------------------

#[test]
fn a_subview_id_and_a_dialog_id_are_any_text_that_is_not_blank() {
    for blank in ["", " ", "\t\n", "\u{3000}"] {
        assert_eq!(SubviewId::new(blank), None, "{blank:?}");
        assert_eq!(DialogId::new(blank), None, "{blank:?}");
    }
    let subview = subview_id("원문");
    assert_eq!(subview.as_str(), "원문");
    assert_eq!(subview.to_string(), "원문");
    assert_ne!(SubviewId::new("a"), SubviewId::new("A"));
    let dialog = DialogId::new("run.settings").unwrap();
    assert_eq!(dialog.as_str(), "run.settings");
    assert_eq!(dialog.to_string(), "run.settings");
    let distinct: HashSet<_> = [subview_id("a"), subview_id("a"), subview_id("b")]
        .into_iter()
        .collect();
    assert_eq!(distinct.len(), 2);
}

#[test]
fn the_contract_55_values_are_plain_values() {
    let frame = SubviewFrame {
        tab: tab_id("doc-1"),
        subview: subview_id("steps"),
        body: Some(Rect::new(0., 40., 600., 400.)),
        strip: None,
    };
    assert_eq!(frame.clone(), frame);
    assert_ne!(
        SubviewFrame {
            strip: frame.body,
            ..frame.clone()
        },
        frame
    );
    let dialog = DialogId::new("run.settings").unwrap();
    assert_ne!(
        ShellOverlay::Dialog { id: dialog.clone() },
        ShellOverlay::Prompt {
            id: "run.settings".into()
        }
    );
    assert_eq!(
        ShellOverlay::Dialog { id: dialog.clone() },
        ShellOverlay::Dialog { id: dialog }
    );
    assert_ne!(
        TabEvent::SubviewChanged {
            id: tab_id("doc-1"),
            subview: subview_id("source")
        },
        TabEvent::SubviewChanged {
            id: tab_id("doc-1"),
            subview: subview_id("steps")
        }
    );
}

#[test]
fn every_new_error_has_its_own_message() {
    // The stage marker is left out: package S3-GS removes it (`subviews`, `dialog` and
    // `panels` see it).
    for lang in [hbs_ui::UiLanguage::English, hbs_ui::UiLanguage::Korean] {
        let texts = [
            ShellError::DialogNotShown(DialogId::new("run.settings").unwrap()).text_in(lang),
            ShellError::UnknownPanel("hbstudio.panel.problems".into()).text_in(lang),
            TabError::UnknownSubview {
                tab: tab_id("doc-1"),
                subview: subview_id("diagram"),
            }
            .text_in(lang),
            TabError::DuplicateSubview(subview_id("steps")).text_in(lang),
        ];
        let distinct: HashSet<_> = texts.iter().collect();
        assert_eq!(distinct.len(), texts.len(), "{texts:?}");
        assert!(texts[0].contains("run.settings"), "{}", texts[0]);
        assert!(texts[1].contains("hbstudio.panel.problems"), "{}", texts[1]);
        assert!(
            texts[2].contains("doc-1") && texts[2].contains("diagram"),
            "{}",
            texts[2]
        );
        assert!(texts[3].contains("steps"), "{}", texts[3]);
        // The old texts do not say the new ones.
        let old = [
            ShellError::OverlayOpen.text_in(lang),
            TabError::UnknownTab(tab_id("doc-1")).text_in(lang),
            TabError::DuplicateId(tab_id("doc-1")).text_in(lang),
        ];
        for text in &texts {
            assert!(!old.contains(text), "{text}");
        }
    }
}

// --- the accessors of a tab without subviews ---------------------------------------------

#[gpui::test]
fn a_tab_without_subviews_shows_no_subview(cx: &mut TestAppContext) {
    let mut h = ShellHarness::new(cx, None, |_, _| {});
    let doc = open(&mut h, "doc-1", "설정.toml", false);
    assert_eq!(h.read(|shell, _| shell.subview(&doc.id)), None);
    assert_eq!(h.read(|shell, _| shell.subview(&tab_id("closed"))), None);
    let frame = h.frame();
    assert_eq!(frame.active_tab, Some(doc.id.clone()));
    assert_eq!(frame.subview, None);
    assert!(h.is_focused(&doc.focus));
}

// --- the four keys of contract 55 ---------------------------------------------------------

/// The four keys and the ids of the commands they run, in the order of `KEYMAP`.
const KEYS: [(&str, &str); 4] = [
    ("f4", RUN_START),
    ("shift-f5", RUN_STOP),
    ("ctrl-shift-f5", RUN_RERUN),
    ("ctrl-shift-m", PROBLEMS_SHOW),
];

/// A shell with the registrant's commands of the four keys, each counting its runs in
/// `KEYS` order; `available` decides their checks.
fn with_commands(cx: &mut TestAppContext, available: bool) -> (ShellHarness, Rc<[Cell<usize>; 4]>) {
    let runs: Rc<[Cell<usize>; 4]> = Rc::new(Default::default());
    let counted = runs.clone();
    let h = ShellHarness::new(cx, None, move |registry, _| {
        let titles = ["실행: 시작", "실행: 정지", "실행: 다시", "보기: 문제"];
        for (index, ((_, id), title)) in KEYS.into_iter().zip(titles).enumerate() {
            let counted = counted.clone();
            registry
                .add_command(
                    Command::new(id, title, move |_, _, _| {
                        counted[index].set(counted[index].get() + 1)
                    })
                    .available_when(move |_: &CommandContext, _: &App| {
                        if available {
                            Availability::Available
                        } else {
                            Availability::Unavailable(one_line("세션 없음"))
                        }
                    }),
                )
                .unwrap();
        }
    });
    (h, runs)
}

fn counts(runs: &[Cell<usize>; 4]) -> [usize; 4] {
    [runs[0].get(), runs[1].get(), runs[2].get(), runs[3].get()]
}

#[gpui::test]
fn each_new_key_runs_its_registrants_command_once(cx: &mut TestAppContext) {
    let (mut h, runs) = with_commands(cx, true);
    // Focus is in a document tab's view, as it is while a test is edited.
    let doc = open(&mut h, "doc-1", "시험.hbt", false);
    let before = h.read(|shell, _| shell.state());
    let mut expected = [0; 4];
    for (index, (key, _)) in KEYS.into_iter().enumerate() {
        assert!(!h.key(key), "{key} is taken");
        expected[index] += 1;
        assert_eq!(counts(&runs), expected, "{key}");
        assert_eq!(h.read(|shell, _| shell.overlay()), None, "{key}");
        assert!(h.is_focused(&doc.focus), "{key}");
    }
    assert_eq!(h.read(|shell, _| shell.state()), before);
}

#[gpui::test]
fn the_new_keys_run_nothing_while_their_command_cannot_run(cx: &mut TestAppContext) {
    let (mut h, runs) = with_commands(cx, false);
    for (key, _) in KEYS {
        assert!(!h.key(key), "{key}");
    }
    assert_eq!(counts(&runs), [0; 4]);
    assert_eq!(h.read(|shell, _| shell.overlay()), None);
}

#[gpui::test]
fn the_new_keys_do_nothing_without_their_command(cx: &mut TestAppContext) {
    let mut h = ShellHarness::new(cx, None, |_, _| {});
    let doc = open(&mut h, "doc-1", "시험.hbt", false);
    let shell = h.shell.clone();
    let events = h.record::<_, TabEvent>(&shell);
    let before = (h.read(|shell, _| shell.state()), h.frame());
    for (key, _) in KEYS {
        assert!(!h.key(key), "{key}");
    }
    assert_eq!(events.take(), []);
    assert_eq!((h.read(|shell, _| shell.state()), h.frame()), before);
    assert!(h.is_focused(&doc.focus));
}

#[gpui::test]
fn the_new_keys_do_nothing_while_the_palette_is_shown(cx: &mut TestAppContext) {
    let (mut h, runs) = with_commands(cx, true);
    assert_eq!(
        h.update(|shell, window, cx| shell.toggle_palette(window, cx)),
        Ok(())
    );
    h.draw();
    for (key, _) in KEYS {
        h.key(key);
    }
    assert_eq!(counts(&runs), [0; 4]);
    assert_eq!(
        h.read(|shell, _| shell.overlay()),
        Some(ShellOverlay::Palette)
    );
}

#[gpui::test]
fn the_unmodified_reserved_keys_run_none_of_the_new_commands(cx: &mut TestAppContext) {
    let (mut h, runs) = with_commands(cx, true);
    let doc = open(&mut h, "doc-1", "시험.hbt", false);
    for key in RESERVED_KEYS {
        // No binding: the key propagates to the end and the shell does nothing.
        assert!(h.key(key), "{key}");
        assert_eq!(counts(&runs), [0; 4], "{key}");
        assert_eq!(h.read(|shell, _| shell.overlay()), None, "{key}");
        assert!(h.is_focused(&doc.focus), "{key}");
    }
}

// --- probes ---------------------------------------------------------------------------------

/// Sends one keystroke as the platform does and draws; `false` when a binding took it.
fn press(cx: &mut VisualTestContext, keystroke: &'static str) -> bool {
    let keystroke = Keystroke::parse(keystroke).unwrap();
    let propagated = cx.update(|window, cx| {
        window
            .dispatch_event(
                PlatformInput::KeyDown(KeyDownEvent {
                    keystroke,
                    is_held: false,
                    prefer_character_input: false,
                }),
                cx,
            )
            .propagate
    });
    draw(cx);
    propagated
}

fn draw(cx: &mut VisualTestContext) {
    cx.run_until_parked();
    cx.update(|window, cx| window.draw(cx).clear(cx));
    cx.run_until_parked();
}

fn focus(cx: &mut VisualTestContext, handle: &FocusHandle) {
    cx.update(|window, cx| window.focus(handle, cx));
    draw(cx);
}

fn is_focused(cx: &mut VisualTestContext, handle: &FocusHandle) -> bool {
    cx.update(|window, _| handle.is_focused(window))
}

/// A canvas over the whole of its parent that calls `paint` with its bounds when painted.
fn paint_probe(paint: impl Fn(Bounds<Pixels>) + 'static) -> impl IntoElement {
    canvas(|_, _, _| {}, move |bounds, _, _, _| paint(bounds))
        .absolute()
        .top_0()
        .left_0()
        .size_full()
}

actions!(probe_v3, [RootKey]);

/// The registrant's view of probe V-3: a kit one-line input in a box that tracks its own
/// focus, and where it was painted.
struct DialogContent {
    focus: FocusHandle,
    input: Entity<TextInput>,
    painted: Rc<Cell<Option<Bounds<Pixels>>>>,
}

impl Render for DialogContent {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let painted = self.painted.clone();
        div()
            .track_focus(&self.focus)
            .relative()
            .w(px(320.))
            .h(px(120.))
            .child(self.input.clone())
            .child(paint_probe(move |bounds| painted.set(Some(bounds))))
    }
}

impl Focusable for DialogContent {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

/// The root of probe V-3, built as the shell's root is: a focus scope with its own key context
/// and action, the window's content beneath, and the kit's overlay layer as its last child
/// (`hbs_shell.md` 46.6; the shell's `overlay_element`).
struct DialogHost {
    appearance: Entity<UiAppearance>,
    root: FocusHandle,
    content: Entity<DialogContent>,
    root_keys: Rc<Cell<usize>>,
}

impl Render for DialogHost {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let style = self.appearance.read(cx).snapshot();
        let root_keys = self.root_keys.clone();
        div()
            .key_context("ProbeRoot")
            .track_focus(&self.root)
            .relative()
            .size_full()
            .on_action(move |_: &RootKey, _, _| root_keys.set(root_keys.get() + 1))
            .child(div().size_full().child("창의 내용"))
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full()
                    .child(overlay_layer(style, self.content.clone(), |_, _, _| {})),
            )
    }
}

#[gpui::test]
fn probe_v3_a_registrants_view_stands_in_the_kits_overlay_box_and_root_keys_reach_it(
    cx: &mut TestAppContext,
) {
    let keys = ["f4", "shift-f5", "ctrl-shift-f5", "ctrl-shift-m"];
    cx.update(|cx| {
        cx.bind_keys(keys.map(|key| KeyBinding::new(key, RootKey, Some("ProbeRoot"))));
        // The kit's key protection after the app's bindings, as the shell's caller does.
        install_text_input_keymap(cx).unwrap();
    });
    let root_keys = Rc::new(Cell::new(0));
    let painted = Rc::new(Cell::new(None));
    let (counted, seen) = (root_keys.clone(), painted.clone());
    let window = cx.open_window(WINDOW, move |window, cx| {
        let appearance = cx.new(|cx| UiAppearance::defaults(window, cx));
        let input =
            cx.new(|cx| TextInput::new(appearance.clone(), InputTextStyle::Ui, 0, window, cx));
        let content = cx.new(|cx| DialogContent {
            focus: cx.focus_handle(),
            input,
            painted: seen,
        });
        DialogHost {
            appearance,
            root: cx.focus_handle(),
            content,
            root_keys: counted,
        }
    });
    let host = window.root(cx).unwrap();
    let mut cx = VisualTestContext::from_window(window.into(), cx);
    cx.update(|window, _| window.activate_window());
    draw(&mut cx);
    let (content_focus, input) = cx.update(|_, cx| {
        let content = host.read(cx).content.read(cx);
        (content.focus.clone(), content.input.clone())
    });
    let input_focus = cx.update(|_, cx| input.focus_handle(cx));
    // The registrant's view stands in the box.
    let inside = painted.get().expect("the registrant's view was painted");
    let overlay_box = cx.debug_bounds("overlay-box").expect("the overlay box");
    assert!(
        overlay_box.contains(&inside.origin)
            && overlay_box.contains(&point(inside.right() - px(1.), inside.bottom() - px(1.))),
        "{inside:?} in {overlay_box:?}"
    );
    // With focus on the view and on the kit's input inside it, the root's bindings reach.
    let mut expected = 0;
    for handle in [&content_focus, &input_focus] {
        focus(&mut cx, handle);
        assert!(is_focused(&mut cx, handle));
        for key in keys {
            assert!(!press(&mut cx, key), "{key}");
            expected += 1;
            assert_eq!(root_keys.get(), expected, "{key}");
            assert!(is_focused(&mut cx, handle), "{key}");
        }
    }
    // The input still takes text while the root's keys reach.
    cx.simulate_input("정지");
    draw(&mut cx);
    assert_eq!(cx.update(|_, cx| input.read(cx).value().to_owned()), "정지");
}

actions!(probe_v4, [PaneKey]);

/// One subview of probe V-4: its own focus and key context, a kit one-line input, a scrolled
/// list whose offset is held by a `ScrollHandle`, the keys it took, and how often it painted.
struct Pane {
    focus: FocusHandle,
    input: Entity<TextInput>,
    scroll: ScrollHandle,
    keys: usize,
    paints: Rc<Cell<usize>>,
}

impl Render for Pane {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let paints = self.paints.clone();
        div()
            .key_context("ProbePane")
            .track_focus(&self.focus)
            .relative()
            .size_full()
            .on_action(cx.listener(|this, _: &PaneKey, _, _| this.keys += 1))
            .child(self.input.clone())
            .child(
                div()
                    .id("rows")
                    .h(px(100.))
                    .overflow_y_scroll()
                    .track_scroll(&self.scroll)
                    .children(
                        (0..50)
                            .map(|row| div().h(px(20.)).child(SharedString::from(row.to_string()))),
                    ),
            )
            .child(paint_probe(move |_| paints.set(paints.get() + 1)))
    }
}

/// The document tab of probe V-4: three subviews, the one it shows, and the record of the one
/// it drew (a paint record, as `ShellFrame` is).
struct SubviewTab {
    panes: [Entity<Pane>; 3],
    active: usize,
    drawn: Rc<Cell<Option<usize>>>,
}

impl Render for SubviewTab {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let (drawn, active) = (self.drawn.clone(), self.active);
        div()
            .relative()
            .size_full()
            .child(self.panes[active].clone())
            .child(paint_probe(move |_| drawn.set(Some(active))))
    }
}

#[gpui::test]
fn probe_v4_hidden_subviews_keep_their_state_focus_moves_and_the_record_names_the_drawn_one(
    cx: &mut TestAppContext,
) {
    cx.update(|cx| {
        cx.bind_keys([KeyBinding::new("f4", PaneKey, Some("ProbePane"))]);
        install_text_input_keymap(cx).unwrap();
    });
    let paints: [Rc<Cell<usize>>; 3] = Default::default();
    let drawn = Rc::new(Cell::new(None));
    let (counters, record) = (paints.clone(), drawn.clone());
    let window = cx.open_window(WINDOW, move |window, cx| {
        let appearance = cx.new(|cx| UiAppearance::defaults(window, cx));
        let panes = counters.map(|paints| {
            let input =
                cx.new(|cx| TextInput::new(appearance.clone(), InputTextStyle::Ui, 0, window, cx));
            cx.new(|cx| Pane {
                focus: cx.focus_handle(),
                input,
                scroll: ScrollHandle::new(),
                keys: 0,
                paints,
            })
        });
        SubviewTab {
            panes,
            active: 0,
            drawn: record,
        }
    });
    let tab = window.root(cx).unwrap();
    let mut cx = VisualTestContext::from_window(window.into(), cx);
    cx.update(|window, _| window.activate_window());
    draw(&mut cx);
    let panes = cx.update(|_, cx| tab.read(cx).panes.clone());
    let focus_of = |cx: &mut VisualTestContext, pane: &Entity<Pane>| {
        cx.update(|_, cx| pane.read(cx).focus.clone())
    };
    let painted = || paints.each_ref().map(|count| count.get());
    // Only the active subview is drawn, and the record names it.
    assert_eq!(drawn.get(), Some(0));
    let [first, second, third] = painted();
    assert!(first > 0 && second == 0 && third == 0, "{:?}", painted());
    // State in the first subview: typed text and a scroll offset.
    let input = cx.update(|_, cx| panes[0].read(cx).input.clone());
    let input_focus = cx.update(|_, cx| input.focus_handle(cx));
    focus(&mut cx, &input_focus);
    cx.simulate_input("원문의 글");
    draw(&mut cx);
    let scroll = cx.update(|_, cx| panes[0].read(cx).scroll.clone());
    scroll.set_offset(point(px(0.), px(-200.)));
    draw(&mut cx);
    assert_eq!(scroll.offset().y, px(-200.));
    // Change to the second subview: it is drawn and focused, the first is neither.
    let switch = |cx: &mut VisualTestContext, to: usize| {
        let target = focus_of(cx, &panes[to]);
        cx.update(|window, cx| {
            tab.update(cx, |tab, cx| {
                tab.active = to;
                cx.notify();
            });
            window.focus(&target, cx);
        });
        draw(cx);
    };
    let first_paints = painted()[0];
    switch(&mut cx, 1);
    assert_eq!(drawn.get(), Some(1));
    assert_eq!(
        painted()[0],
        first_paints,
        "the hidden subview is not painted"
    );
    assert!(painted()[1] > 0);
    let second_focus = focus_of(&mut cx, &panes[1]);
    assert!(is_focused(&mut cx, &second_focus));
    assert!(!is_focused(&mut cx, &input_focus));
    // A key goes to the subview that has focus now.
    assert!(!press(&mut cx, "f4"));
    let keys = |cx: &mut VisualTestContext| {
        cx.update(|_, cx| panes.each_ref().map(|pane| pane.read(cx).keys))
    };
    assert_eq!(keys(&mut cx), [0, 1, 0]);
    // Through the third and back to the first: its text and its offset are as they were.
    switch(&mut cx, 2);
    assert_eq!(drawn.get(), Some(2));
    switch(&mut cx, 0);
    assert_eq!(drawn.get(), Some(0));
    assert_eq!(
        cx.update(|_, cx| input.read(cx).value().to_owned()),
        "원문의 글"
    );
    assert_eq!(scroll.offset().y, px(-200.));
    let first_focus = focus_of(&mut cx, &panes[0]);
    assert!(is_focused(&mut cx, &first_focus));
    assert!(!press(&mut cx, "f4"));
    assert_eq!(keys(&mut cx), [1, 1, 0]);
}
