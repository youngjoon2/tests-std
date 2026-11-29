//! The subviews of a document tab (contract 55, `hbs_shell.md` 55.4; the cases "하위 보기" of
//! 55.10): package S3-GS.
//!
//! Through the public surface and the windowless harness. A subview here is a [`Pane`]: a
//! focusable box (a tab stop) with a kit one-line input and a list scrolled by a
//! `ScrollHandle`, which counts its paints, so a test sees which subview was drawn and that a
//! hidden one kept its state. A button of the switch strip is found by its kit label's debug
//! selector (`subview-button-{index}-label`), the strip and the body by `frame().subview`.
//! [`open_subviews`] is shared with the modules `dialog` and `panels`.
//
// Headless GPUI window, key, focus, scroll and paint APIs: Apache-2.0 sources listed in
// ../../NOTICE.md.

use crate::finder::Seen;
use crate::support::{ShellHarness, TestView, WINDOW};
use crate::tabs::{Doc, open, shell, tab_id};
use gpui::{
    App, Context, Entity, FocusHandle, Focusable, Modifiers, Render, ScrollHandle, SharedString,
    TestAppContext, WeakEntity, Window, canvas, div, point, prelude::*, px, size, solid_background,
};
use hbs_shell::{
    DialogId, DocumentTab, OneLine, Rect, Region, ShellOverlay, Subview, SubviewFrame, SubviewId,
    TabError, TabEvent, TabId, TabInfo,
};
use hbs_ui::{InputTextStyle, TextInput, focus_handle, theme::Token};
use std::{cell::Cell, rc::Rc};

const CENTER: usize = 1;

/// The subviews of a test's tab, in strip order, as (id, button label).
pub(crate) const THREE: [(&str, &str); 3] = [
    ("source", "원문"),
    ("steps", "단계"),
    ("diagram", "다이어그램"),
];

/// The debug selectors of the labels of the strip's first three buttons.
const BUTTONS: [&str; 3] = [
    "subview-button-0-label",
    "subview-button-1-label",
    "subview-button-2-label",
];

pub(crate) fn subview_id(text: &str) -> SubviewId {
    SubviewId::new(SharedString::from(text.to_owned())).unwrap()
}

/// One subview of a test.
pub(crate) struct Pane {
    label: SharedString,
    focus: FocusHandle,
    input: Entity<TextInput>,
    scroll: ScrollHandle,
    paints: Rc<Cell<usize>>,
}

impl Render for Pane {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let paints = self.paints.clone();
        div()
            .track_focus(&self.focus)
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .child(self.label.clone())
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
            .child(
                canvas(|_, _, _| {}, move |_, _, _, _| paints.set(paints.get() + 1))
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full(),
            )
    }
}

impl Focusable for Pane {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

/// An open tab with subviews: its id, and per subview in strip order its id, its view, the
/// view's focus handle and its paint counter.
pub(crate) struct Tab {
    pub id: TabId,
    pub ids: Vec<SubviewId>,
    pub panes: Vec<Entity<Pane>>,
    pub focus: Vec<FocusHandle>,
    paints: Vec<Rc<Cell<usize>>>,
}

impl Tab {
    /// How often each subview has been painted.
    fn painted(&self) -> Vec<usize> {
        self.paints.iter().map(|count| count.get()).collect()
    }
}

/// The tab `id` titled `title` with the subviews `subviews`, built as a registrant builds it.
fn build(
    h: &mut ShellHarness,
    id: &str,
    title: &str,
    subviews: &[(&str, &str)],
) -> (DocumentTab, Tab) {
    let appearance = h.appearance.clone();
    let id = tab_id(id);
    let title = SharedString::from(title.to_owned());
    let (made, panes): (Vec<Subview>, Vec<Entity<Pane>>) = h.cx.update(|window, cx| {
        subviews
            .iter()
            .map(|(subview, label)| {
                let label = SharedString::from(label.to_string());
                let input = cx.new(|cx| {
                    TextInput::new(appearance.clone(), InputTextStyle::Ui, 0, window, cx)
                });
                let pane = cx.new(|cx| Pane {
                    label: label.clone(),
                    focus: focus_handle(0, cx),
                    input,
                    scroll: ScrollHandle::new(),
                    paints: Rc::new(Cell::new(0)),
                });
                let made = Subview::new(
                    subview_id(subview),
                    OneLine::new(label).unwrap(),
                    pane.clone(),
                    cx,
                );
                (made, pane)
            })
            .unzip()
    });
    let mut made = made.into_iter();
    let first = made.next().unwrap();
    let tab = DocumentTab::with_subviews(id.clone(), title, first, made);
    let (focus, paints) = h.cx.update(|_, cx| {
        panes
            .iter()
            .map(|pane| {
                let pane = pane.read(cx);
                (pane.focus.clone(), pane.paints.clone())
            })
            .unzip()
    });
    let ids = subviews.iter().map(|(id, _)| subview_id(id)).collect();
    (
        tab,
        Tab {
            id,
            ids,
            panes,
            focus,
            paints,
        },
    )
}

#[gpui::test]
fn editor_toolbar_keeps_the_document_content_and_runs_one_registered_command(
    cx: &mut TestAppContext,
) {
    let fired = Rc::new(Cell::new(0));
    let ran = fired.clone();
    let mut h = ShellHarness::new(cx, None, move |registry, _| {
        registry
            .add_command(hbs_shell::Command::new(
                hbs_shell::RUN_START,
                "Run",
                move |_, _, _| {
                    ran.set(ran.get() + 1);
                },
            ))
            .unwrap();
    });
    struct Location;
    impl Render for Location {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            hbs_ui::painted_text("folder › test.hbt")
        }
    }
    let (document, tab) = build(
        &mut h,
        "doc",
        "test.hbt",
        &[("source", "Source"), ("steps", "Steps")],
    );
    let location = h.cx.update(|_, cx| cx.new(|_| Location));
    h.update(|shell, w, cx| {
        shell.open_tab(
            document.editor_toolbar(location, hbs_shell::RUN_START),
            w,
            cx,
        )
    })
    .unwrap();
    for subview in tab.ids {
        h.update(|shell, w, cx| shell.set_subview(&tab.id, &subview, w, cx))
            .unwrap();
        h.draw();
        let strip = h.bounds("shell-editor-toolbar").unwrap();
        let crumb = h.bounds("text:folder › test.hbt").unwrap();
        let run = h.bounds("shell-editor-run").unwrap();
        assert!(strip.contains(&crumb.center()) && strip.contains(&run.center()));
        assert!(crumb.right() <= run.left());
        h.cx.simulate_click(run.center(), Modifiers::none());
        h.draw();
    }
    assert_eq!(fired.get(), 2);
}

/// Opens the tab of `build` and draws.
pub(crate) fn open_subviews(
    h: &mut ShellHarness,
    id: &str,
    title: &str,
    subviews: &[(&str, &str)],
) -> Tab {
    let (document, tab) = build(h, id, title, subviews);
    assert_eq!(
        h.update(|shell, window, cx| shell.open_tab(document, window, cx)),
        Ok(())
    );
    h.draw();
    tab
}

/// A tab with subviews whose views are plain test views, for the checks of `open_tab`.
fn plain(h: &mut ShellHarness, id: &str, title: &str, ids: &[&str]) -> DocumentTab {
    let id = tab_id(id);
    let title = SharedString::from(title.to_owned());
    h.cx.update(|_, cx| {
        let mut subviews = ids
            .iter()
            .map(|subview| {
                let text = SharedString::from(subview.to_string());
                Subview::new(
                    subview_id(subview),
                    OneLine::new(text.clone()).unwrap(),
                    TestView::new(text, cx),
                    cx,
                )
            })
            .collect::<Vec<_>>()
            .into_iter();
        let first = subviews.next().unwrap();
        DocumentTab::with_subviews(id, title, first, subviews)
    })
}

fn shown(h: &mut ShellHarness, tab: &TabId) -> Option<SubviewId> {
    h.read(|shell, _| shell.subview(tab))
}

fn set(h: &mut ShellHarness, tab: &TabId, subview: &str) -> Result<(), TabError> {
    let subview = subview_id(subview);
    let answer = h.update(|shell, window, cx| shell.set_subview(tab, &subview, window, cx));
    h.draw();
    answer
}

/// Presses the button `index` of the switch strip with the pointer and draws.
fn press(h: &mut ShellHarness, index: usize) {
    let button = h.bounds(BUTTONS[index]).expect("the button was drawn");
    h.cx.simulate_click(button.center(), Modifiers::none());
    h.draw();
}

fn changed(tab: &Tab, index: usize) -> TabEvent {
    TabEvent::SubviewChanged {
        id: tab.id.clone(),
        subview: tab.ids[index].clone(),
    }
}

/// The buttons of the strip, by index, that the last frame painted with the kit's selected
/// background. The pointer must not rest on a button: a hovered button has the hover one.
fn selected_buttons(h: &mut ShellHarness) -> Vec<usize> {
    let selected = solid_background(h.style().theme.color(Token::ElementHover));
    let centers: Vec<_> = BUTTONS
        .iter()
        .map(|selector| h.bounds(selector).map(|bounds| bounds.center()))
        .collect();
    h.cx.update(|window, _| {
        let scale = window.scale_factor();
        let painted = |x: f32, y: f32| {
            window.painted_quads().iter().any(|quad| {
                let left = quad.bounds.origin.x.0 / scale;
                let top = quad.bounds.origin.y.0 / scale;
                quad.background == selected
                    && x >= left
                    && x <= left + quad.bounds.size.width.0 / scale
                    && y >= top
                    && y <= top + quad.bounds.size.height.0 / scale
            })
        };
        centers
            .iter()
            .enumerate()
            .filter(|(_, center)| {
                center.is_some_and(|center| painted(f32::from(center.x), f32::from(center.y)))
            })
            .map(|(index, _)| index)
            .collect()
    })
}

/// The record of the shown subview, without its painted bounds.
fn recorded(h: &mut ShellHarness) -> Option<(TabId, SubviewId)> {
    h.frame()
        .subview
        .map(|SubviewFrame { tab, subview, .. }| (tab, subview))
}

// --- opening -------------------------------------------------------------------------------

/// Catches a tab that draws more than its first subview, a record that does not name the
/// drawn one or its bounds, focus left outside the first subview, and a `SubviewChanged` sent
/// when the tab opens.
#[gpui::test]
fn a_tab_of_three_subviews_opens_with_the_first_drawn_alone_and_focused(cx: &mut TestAppContext) {
    let mut h = ShellHarness::new(cx, None, |_, _| {});
    let shell = h.shell.clone();
    let events = h.record::<_, TabEvent>(&shell);
    let tab = open_subviews(&mut h, "doc-1", "시험.hbt", &THREE);
    assert_eq!(
        events.take(),
        [
            TabEvent::Opened { id: tab.id.clone() },
            TabEvent::Activated { id: tab.id.clone() },
        ]
    );
    assert_eq!(shown(&mut h, &tab.id), Some(tab.ids[0].clone()));
    let painted = tab.painted();
    assert!(
        painted[0] > 0 && painted[1] == 0 && painted[2] == 0,
        "{painted:?}"
    );
    assert!(h.is_focused(&tab.focus[0]));
    // The record names the tab and its drawn subview, and where the strip and the body were
    // painted: the strip at the top of the tab's body, under the center strip, the subview
    // below it, both inside the center region.
    let frame = h.frame();
    let Some(SubviewFrame {
        tab: id,
        subview,
        body: Some(body),
        strip: Some(strip),
    }) = frame.subview.clone()
    else {
        panic!("the body and the strip were painted: {:?}", frame.subview);
    };
    assert_eq!((id, subview), (tab.id.clone(), tab.ids[0].clone()));
    let center = frame.regions[CENTER].unwrap();
    let inside = |rect: Rect| {
        rect.x >= center.x - 0.5
            && rect.y >= center.y - 0.5
            && rect.x + rect.width <= center.x + center.width + 0.5
            && rect.y + rect.height <= center.y + center.height + 0.5
    };
    assert!(
        inside(strip) && inside(body),
        "{strip:?} {body:?} in {center:?}"
    );
    let tabs = h.bounds("tab-bar").unwrap();
    assert!(
        f32::from(tabs.bottom()) <= strip.y + 0.5,
        "{tabs:?} {strip:?}"
    );
    assert!(strip.y + strip.height <= body.y + 0.5, "{strip:?} {body:?}");
    assert_eq!(strip.height, h.style().metrics.tab_height());
    // One button per subview, in strip order, inside the strip.
    let mut left = strip.x;
    for selector in BUTTONS {
        let button = h.bounds(selector).expect("a button per subview");
        assert!(f32::from(button.left()) >= left, "{selector}");
        assert!(f32::from(button.top()) >= strip.y - 0.5, "{selector}");
        assert!(
            f32::from(button.bottom()) <= strip.y + strip.height + 0.5,
            "{selector}"
        );
        left = f32::from(button.right());
    }
    assert_eq!(h.bounds("subview-button-3-label"), None);
    // The shown subview's button has the kit's selected look, the others not.
    assert_eq!(selected_buttons(&mut h), [0]);
    assert_eq!(h.frame().active_tab, Some(tab.id.clone()));
}

// --- changing ------------------------------------------------------------------------------

/// Catches a button that does not change the subview, draws the old one too, leaves focus on
/// itself, or sends `SubviewChanged` before focus moved or not at all.
#[gpui::test]
fn a_button_of_the_strip_pressed_shows_its_subview_alone_and_focuses_it(cx: &mut TestAppContext) {
    let mut h = ShellHarness::new(cx, None, |_, _| {});
    let tab = open_subviews(&mut h, "doc-1", "시험.hbt", &THREE);
    let seen = Seen::<TabEvent>::new(&mut h, &tab.focus[1]);
    press(&mut h, 1);
    assert_eq!(seen.take(), [(changed(&tab, 1), None, true)]);
    assert_eq!(shown(&mut h, &tab.id), Some(tab.ids[1].clone()));
    assert_eq!(recorded(&mut h), Some((tab.id.clone(), tab.ids[1].clone())));
    assert!(h.is_focused(&tab.focus[1]));
    // The first subview was painted up to the press; from then on only the second one is.
    let pressed = tab.painted();
    h.draw();
    h.draw();
    let after = tab.painted();
    assert_eq!(after[0], pressed[0], "the hidden subview is not painted");
    assert!(after[1] > pressed[1]);
    assert_eq!(after[2], 0);
    let seen = Seen::<TabEvent>::new(&mut h, &tab.focus[2]);
    press(&mut h, 2);
    assert_eq!(seen.take(), [(changed(&tab, 2), None, true)]);
    assert_eq!(recorded(&mut h), Some((tab.id.clone(), tab.ids[2].clone())));
    assert!(h.is_focused(&tab.focus[2]));
}

/// Catches a strip whose buttons are not tab stops in strip order, or that `enter` and `space`
/// do not choose.
#[gpui::test]
fn the_keyboard_goes_to_a_button_and_enter_or_space_chooses_it(cx: &mut TestAppContext) {
    let mut h = ShellHarness::new(cx, None, |_, _| {});
    let tab = open_subviews(&mut h, "doc-1", "시험.hbt", &THREE);
    let shell = h.shell.clone();
    let events = h.record::<_, TabEvent>(&shell);
    // From the shown subview `shift-tab` goes back to the last button: nothing changes yet.
    assert!(h.is_focused(&tab.focus[0]));
    assert!(!h.key("shift-tab"));
    assert!(tab.focus.iter().all(|focus| !h.contains_focus(focus)));
    assert_eq!(events.take(), []);
    let seen = Seen::<TabEvent>::new(&mut h, &tab.focus[2]);
    assert!(!h.key("enter"));
    assert_eq!(seen.take(), [(changed(&tab, 2), None, true)]);
    assert_eq!(events.take(), [changed(&tab, 2)]);
    assert_eq!(shown(&mut h, &tab.id), Some(tab.ids[2].clone()));
    assert!(h.is_focused(&tab.focus[2]));
    // Two stops back is the second button; `space` chooses it.
    assert!(!h.key("shift-tab"));
    assert!(!h.key("shift-tab"));
    assert!(tab.focus.iter().all(|focus| !h.contains_focus(focus)));
    assert_eq!(events.take(), []);
    let seen = Seen::<TabEvent>::new(&mut h, &tab.focus[1]);
    assert!(!h.key("space"));
    assert_eq!(seen.take(), [(changed(&tab, 1), None, true)]);
    assert_eq!(events.take(), [changed(&tab, 1)]);
    assert_eq!(recorded(&mut h), Some((tab.id.clone(), tab.ids[1].clone())));
    assert!(h.is_focused(&tab.focus[1]));
}

/// Catches a `set_subview` that does not show the subview, moves focus after its event or not
/// at all, or changes the active tab or the layout.
#[gpui::test]
fn set_subview_shows_the_subview_moves_focus_then_says_so(cx: &mut TestAppContext) {
    let mut h = ShellHarness::new(cx, None, |_, _| {});
    let tab = open_subviews(&mut h, "doc-1", "시험.hbt", &THREE);
    let before = h.read(|shell, _| (shell.state(), shell.tabs()));
    for index in [2, 0, 1] {
        let seen = Seen::<TabEvent>::new(&mut h, &tab.focus[index]);
        let id = tab.ids[index].as_str().to_owned();
        assert_eq!(set(&mut h, &tab.id, &id), Ok(()));
        assert_eq!(seen.take(), [(changed(&tab, index), None, true)], "{id}");
        assert_eq!(shown(&mut h, &tab.id), Some(tab.ids[index].clone()));
        assert_eq!(
            recorded(&mut h),
            Some((tab.id.clone(), tab.ids[index].clone()))
        );
        assert!(h.is_focused(&tab.focus[index]), "{id}");
        assert_eq!(selected_buttons(&mut h), [index], "{id}");
    }
    assert_eq!(h.read(|shell, _| (shell.state(), shell.tabs())), before);
    assert_eq!(h.read(|shell, _| shell.active_tab()), Some(tab.id.clone()));
}

/// Catches a hidden subview whose entity is dropped or rebuilt: the text typed in its input
/// and the offset of its list are gone when it shows again.
#[gpui::test]
fn a_hidden_subview_keeps_its_text_and_its_scroll_offset(cx: &mut TestAppContext) {
    let mut h = ShellHarness::new(cx, None, |_, _| {});
    let tab = open_subviews(&mut h, "doc-1", "시험.hbt", &THREE);
    let (input, scroll) = h.cx.update(|_, cx| {
        let pane = tab.panes[0].read(cx);
        (pane.input.clone(), pane.scroll.clone())
    });
    let input_focus = h.cx.update(|_, cx| input.focus_handle(cx));
    h.focus(&input_focus);
    h.cx.simulate_input("원문의 글");
    h.draw();
    scroll.set_offset(point(px(0.), px(-200.)));
    h.draw();
    assert_eq!(scroll.offset().y, px(-200.));
    let source_paints = tab.painted()[0];
    assert_eq!(set(&mut h, &tab.id, "steps"), Ok(()));
    assert_eq!(set(&mut h, &tab.id, "diagram"), Ok(()));
    assert_eq!(tab.painted()[0], source_paints, "hidden while away");
    assert_eq!(set(&mut h, &tab.id, "source"), Ok(()));
    assert_eq!(
        h.cx.update(|_, cx| input.read(cx).value().to_owned()),
        "원문의 글"
    );
    assert_eq!(scroll.offset().y, px(-200.));
    assert!(tab.painted()[0] > source_paints);
    assert!(h.is_focused(&tab.focus[0]));
}

/// Catches a choice of the shown subview that sends an event or leaves focus where it was.
#[gpui::test]
fn choosing_the_shown_subview_again_moves_focus_only(cx: &mut TestAppContext) {
    let mut h = ShellHarness::new(cx, None, |_, _| {});
    let tab = open_subviews(&mut h, "doc-1", "시험.hbt", &THREE);
    assert_eq!(set(&mut h, &tab.id, "steps"), Ok(()));
    let shell = h.shell.clone();
    let events = h.record::<_, TabEvent>(&shell);
    // Focus elsewhere first: the shown subview's input.
    let input =
        h.cx.update(|_, cx| tab.panes[1].read(cx).input.focus_handle(cx));
    h.focus(&input);
    assert!(!h.is_focused(&tab.focus[1]));
    assert_eq!(set(&mut h, &tab.id, "steps"), Ok(()));
    assert!(h.is_focused(&tab.focus[1]));
    h.focus(&input);
    press(&mut h, 1);
    assert!(h.is_focused(&tab.focus[1]));
    assert_eq!(events.take(), []);
    assert_eq!(shown(&mut h, &tab.id), Some(tab.ids[1].clone()));
}

/// Catches a `set_subview` on a tab that is not active which does not activate it, sends its
/// events in another order, or sends `SubviewChanged` for the subview the tab shows already.
#[gpui::test]
fn set_subview_on_a_tab_that_is_not_active_activates_it_first(cx: &mut TestAppContext) {
    let mut h = ShellHarness::new(cx, None, |_, _| {});
    let tab = open_subviews(&mut h, "doc-a", "가.hbt", &THREE);
    let other = open(&mut h, "doc-b", "설정.toml", false);
    let shell = h.shell.clone();
    let events = h.record::<_, TabEvent>(&shell);
    let seen = Seen::<TabEvent>::new(&mut h, &tab.focus[1]);
    assert_eq!(set(&mut h, &tab.id, "steps"), Ok(()));
    assert_eq!(
        events.take(),
        [TabEvent::Activated { id: tab.id.clone() }, changed(&tab, 1)]
    );
    // Focus is on the subview when `SubviewChanged` comes.
    assert_eq!(seen.take().last(), Some(&(changed(&tab, 1), None, true)));
    assert_eq!(h.read(|shell, _| shell.active_tab()), Some(tab.id.clone()));
    assert!(h.is_focused(&tab.focus[1]));
    // The subview the tab shows already: `Activated` only.
    h.update(|shell, window, cx| shell.activate_tab(&other.id, window, cx))
        .unwrap();
    h.draw();
    events.take();
    assert_eq!(set(&mut h, &tab.id, "steps"), Ok(()));
    assert_eq!(events.take(), [TabEvent::Activated { id: tab.id.clone() }]);
    assert!(h.is_focused(&tab.focus[1]));
    assert_eq!(recorded(&mut h), Some((tab.id.clone(), tab.ids[1].clone())));
}

/// Catches a `set_subview` that takes focus from a layer or changes the subview while one is
/// shown, and a strip button that a press reaches through the layer.
#[gpui::test]
fn while_a_layer_is_shown_set_subview_is_overlay_open_and_changes_nothing(cx: &mut TestAppContext) {
    let mut h = ShellHarness::new(cx, None, |_, _| {});
    let tab = open_subviews(&mut h, "doc-1", "시험.hbt", &THREE);
    let steps = h.bounds(BUTTONS[1]).unwrap();
    let dialog = DialogId::new("run.settings").unwrap();
    let view = h.cx.update(|_, cx| TestView::new("실행 설정", cx));
    let view_focus = h.cx.update(|_, cx| view.read(cx).focus.clone());
    assert_eq!(
        h.update(|shell, window, cx| shell.open_dialog(dialog.clone(), view, window, cx)),
        Ok(())
    );
    h.draw();
    let shell = h.shell.clone();
    let events = h.record::<_, TabEvent>(&shell);
    let state = h.read(|shell, _| shell.state());
    assert_eq!(set(&mut h, &tab.id, "steps"), Err(TabError::OverlayOpen));
    // A press where the button is reaches nothing beneath the layer.
    h.cx.simulate_click(steps.center(), Modifiers::none());
    h.draw();
    assert_eq!(events.take(), []);
    assert_eq!(shown(&mut h, &tab.id), Some(tab.ids[0].clone()));
    assert_eq!(recorded(&mut h), Some((tab.id.clone(), tab.ids[0].clone())));
    assert_eq!(h.read(|shell, _| shell.state()), state);
    assert_eq!(
        h.read(|shell, _| shell.overlay()),
        Some(ShellOverlay::Dialog { id: dialog.clone() })
    );
    assert!(h.is_focused(&view_focus));
    // Closed, focus goes back to the shown subview, which can be changed again.
    assert_eq!(
        h.update(|shell, window, cx| shell.close_dialog(&dialog, window, cx)),
        Ok(())
    );
    h.draw();
    assert!(h.is_focused(&tab.focus[0]));
    assert_eq!(set(&mut h, &tab.id, "steps"), Ok(()));
    assert_eq!(events.take(), [changed(&tab, 1)]);
}

/// Catches a check of `set_subview` in another order, a tab without subviews that answers
/// something else than `UnknownSubview`, and a refusal that changes something.
#[gpui::test]
fn the_refusals_of_set_subview_come_in_their_order_and_change_nothing(cx: &mut TestAppContext) {
    let mut h = ShellHarness::new(cx, None, |_, _| {});
    let tab = open_subviews(&mut h, "doc-a", "가.hbt", &THREE);
    let other = open(&mut h, "doc-b", "설정.toml", false);
    let shell = h.shell.clone();
    let events = h.record::<_, TabEvent>(&shell);
    let read = |h: &mut ShellHarness| {
        (
            h.read(|shell, _| (shell.state(), shell.tabs(), shell.active_tab())),
            h.frame(),
        )
    };
    let before = read(&mut h);
    let closed = tab_id("doc-closed");
    let unknown_subview = |tab: &TabId, subview: &str| TabError::UnknownSubview {
        tab: tab.clone(),
        subview: subview_id(subview),
    };
    let refusals = |h: &mut ShellHarness| {
        assert_eq!(
            set(h, &closed, "steps"),
            Err(TabError::UnknownTab(closed.clone()))
        );
        assert_eq!(
            set(h, &tab.id, "nothing"),
            Err(unknown_subview(&tab.id, "nothing"))
        );
        assert_eq!(
            set(h, &other.id, "source"),
            Err(unknown_subview(&other.id, "source"))
        );
    };
    refusals(&mut h);
    assert_eq!(read(&mut h), before);
    assert!(h.is_focused(&other.focus));
    // With a layer shown the first refusals come first, `OverlayOpen` last.
    assert_eq!(
        h.update(|shell, window, cx| shell.toggle_palette(window, cx)),
        Ok(())
    );
    h.draw();
    refusals(&mut h);
    assert_eq!(set(&mut h, &tab.id, "steps"), Err(TabError::OverlayOpen));
    assert_eq!(
        h.update(|shell, window, cx| shell.toggle_palette(window, cx)),
        Ok(())
    );
    h.draw();
    assert_eq!(events.take(), []);
    assert_eq!(shown(&mut h, &tab.id), Some(tab.ids[0].clone()));
    assert_eq!(shown(&mut h, &other.id), None);
    assert_eq!(shown(&mut h, &closed), None);
    assert_eq!(read(&mut h), before);
    assert!(h.is_focused(&other.focus));
}

/// Catches an `open_tab` that checks the subview ids before the title or the tab id, names
/// another duplicate than the first one in strip order, or changes something when it refuses.
#[gpui::test]
fn open_tab_checks_the_title_then_the_tab_id_then_the_subview_ids(cx: &mut TestAppContext) {
    let mut h = ShellHarness::new(cx, None, |_, _| {});
    let doc = open(&mut h, "doc-1", "가.hbt", false);
    let shell = h.shell.clone();
    let events = h.record::<_, TabEvent>(&shell);
    let before = (h.read(|shell, _| (shell.state(), shell.tabs())), h.frame());
    let refuse = |h: &mut ShellHarness, tab: DocumentTab| {
        let answer = h.update(|shell, window, cx| shell.open_tab(tab, window, cx));
        h.draw();
        answer
    };
    let tab = plain(&mut h, "doc-1", "두\n줄", &["a", "a"]);
    assert_eq!(refuse(&mut h, tab), Err(TabError::InvalidTitle));
    let tab = plain(&mut h, "doc-1", "나.hbt", &["a", "a"]).tooltip("");
    assert_eq!(refuse(&mut h, tab), Err(TabError::InvalidTitle));
    let tab = plain(&mut h, "doc-1", "나.hbt", &["a", "a"]);
    assert_eq!(
        refuse(&mut h, tab),
        Err(TabError::DuplicateId(doc.id.clone()))
    );
    let tab = plain(&mut h, "doc-2", "나.hbt", &["a", "b", "b", "a"]);
    assert_eq!(
        refuse(&mut h, tab),
        Err(TabError::DuplicateSubview(subview_id("b")))
    );
    let tab = plain(&mut h, "doc-2", "나.hbt", &["x", "y", "x"]);
    assert_eq!(
        refuse(&mut h, tab),
        Err(TabError::DuplicateSubview(subview_id("x")))
    );
    assert_eq!(events.take(), []);
    assert_eq!(
        (h.read(|shell, _| (shell.state(), shell.tabs())), h.frame()),
        before
    );
    assert_eq!(shown(&mut h, &tab_id("doc-2")), None);
    assert!(h.is_focused(&doc.focus));
}

// --- the tab around the subviews -----------------------------------------------------------

/// Catches a tab of one subview drawn without its strip, or a choice of its one subview that
/// sends an event.
#[gpui::test]
fn a_tab_of_one_subview_draws_a_strip_of_one_button(cx: &mut TestAppContext) {
    let mut h = ShellHarness::new(cx, None, |_, _| {});
    let tab = open_subviews(&mut h, "doc-1", "설정.toml", &[("source", "원문")]);
    let frame = h.frame().subview.unwrap();
    assert!(frame.strip.is_some() && frame.body.is_some());
    assert!(h.bounds(BUTTONS[0]).is_some());
    assert_eq!(h.bounds(BUTTONS[1]), None);
    let shell = h.shell.clone();
    let events = h.record::<_, TabEvent>(&shell);
    press(&mut h, 0);
    assert_eq!(set(&mut h, &tab.id, "source"), Ok(()));
    assert_eq!(events.take(), []);
    assert!(h.is_focused(&tab.focus[0]));
}

/// Catches a title, a dirty flag or a close confirmation that changes or forgets the shown
/// subview, and a confirmation that gives focus back somewhere else than the shown subview.
#[gpui::test]
fn the_title_the_dirty_flag_and_the_close_confirmation_leave_the_subview_alone(
    cx: &mut TestAppContext,
) {
    let mut h = ShellHarness::new(cx, None, |_, _| {});
    let tab = open_subviews(&mut h, "doc-1", "시험.hbt", &THREE);
    assert_eq!(set(&mut h, &tab.id, "diagram"), Ok(()));
    let shell = h.shell.clone();
    let events = h.record::<_, TabEvent>(&shell);
    h.update(|shell, _, cx| shell.set_tab_title(&tab.id, "새 이름.hbt".into(), None, cx))
        .unwrap();
    h.update(|shell, _, cx| shell.set_tab_dirty(&tab.id, true, cx))
        .unwrap();
    h.draw();
    let renamed = TabInfo {
        id: tab.id.clone(),
        title: "새 이름.hbt".into(),
        dirty: true,
    };
    assert_eq!(
        h.read(|shell, _| shell.tabs()).to_vec(),
        std::slice::from_ref(&renamed)
    );
    assert_eq!(shown(&mut h, &tab.id), Some(tab.ids[2].clone()));
    assert_eq!(recorded(&mut h), Some((tab.id.clone(), tab.ids[2].clone())));
    assert!(h.is_focused(&tab.focus[2]));
    // The close request asks about the tab by its title; `취소` gives focus back to the shown
    // subview, which is still shown.
    assert!(!h.key("ctrl-w"));
    assert_eq!(
        h.read(|shell, _| shell.overlay()),
        Some(ShellOverlay::UnsavedConfirm {
            tab: tab.id.clone()
        })
    );
    let message = h.read(|shell, cx| {
        shell
            .confirmation()
            .unwrap()
            .read(cx)
            .spec()
            .message()
            .to_owned()
    });
    assert!(message.contains("새 이름.hbt"), "{message}");
    assert!(!h.key("escape"));
    assert_eq!(h.read(|shell, _| shell.overlay()), None);
    assert!(h.is_focused(&tab.focus[2]));
    assert_eq!(shown(&mut h, &tab.id), Some(tab.ids[2].clone()));
    assert_eq!(events.take(), []);
    // A change of subview leaves the title and the dirty flag as they are.
    assert_eq!(set(&mut h, &tab.id, "source"), Ok(()));
    assert_eq!(h.read(|shell, _| shell.tabs()).to_vec(), [renamed]);
}

/// Catches a tab that keeps a subview alive after it closed, or lets a hidden one go before.
#[gpui::test]
fn a_closed_tab_lets_go_of_every_subview(cx: &mut TestAppContext) {
    let mut h = ShellHarness::new(cx, None, |_, _| {});
    let Tab { id, panes, .. } = open_subviews(&mut h, "doc-1", "시험.hbt", &THREE);
    let weak: Vec<WeakEntity<Pane>> = panes.iter().map(Entity::downgrade).collect();
    drop(panes);
    h.draw();
    // The shell holds the hidden subviews as well as the shown one.
    assert!(weak.iter().all(|pane| pane.upgrade().is_some()));
    let shell = h.shell.clone();
    let events = h.record::<_, TabEvent>(&shell);
    h.update(|shell, window, cx| shell.discard_tab(&id, window, cx))
        .unwrap();
    h.draw();
    assert_eq!(events.take(), [TabEvent::Closed { id: id.clone() }]);
    assert!(weak.iter().all(|pane| pane.upgrade().is_none()));
    assert_eq!(h.frame().subview, None);
    assert_eq!(shown(&mut h, &id), None);
}

/// Catches a tab that forgets its shown subview while another tab is active, draws one of its
/// subviews while hidden, or records a subview for a tab without subviews.
#[gpui::test]
fn another_tab_and_back_shows_the_same_subview(cx: &mut TestAppContext) {
    let mut h = ShellHarness::new(cx, None, |_, _| {});
    let tab = open_subviews(&mut h, "doc-a", "가.hbt", &THREE);
    assert_eq!(set(&mut h, &tab.id, "diagram"), Ok(()));
    let away = tab.painted();
    let other: Doc = open(&mut h, "doc-b", "설정.toml", false);
    h.draw();
    assert_eq!(h.frame().subview, None);
    assert_eq!(h.frame().active_tab, Some(other.id.clone()));
    assert_eq!(tab.painted(), away, "no subview of a hidden tab is painted");
    assert_eq!(shown(&mut h, &tab.id), Some(tab.ids[2].clone()));
    h.update(|shell, window, cx| shell.activate_tab(&tab.id, window, cx))
        .unwrap();
    h.draw();
    assert_eq!(recorded(&mut h), Some((tab.id.clone(), tab.ids[2].clone())));
    assert!(h.is_focused(&tab.focus[2]));
    let back = tab.painted();
    assert_eq!((back[0], back[1]), (away[0], away[1]));
    assert!(back[2] > away[2]);
}

/// Catches a record that names a subview while a registered panel is shown at the center.
#[gpui::test]
fn no_subview_is_recorded_while_a_registered_panel_is_active(cx: &mut TestAppContext) {
    let (mut h, _, _) = shell(cx, &[("primary", "기본")], false);
    let tab = open_subviews(&mut h, "doc-1", "시험.hbt", &THREE);
    assert!(recorded(&mut h).is_some());
    // The panel is the entry before the tab.
    assert!(!h.key("ctrl-pageup"));
    let frame = h.frame();
    assert_eq!(frame.active_tab, None);
    assert_eq!(frame.active_panels[CENTER].as_deref(), Some("primary"));
    assert_eq!(frame.subview, None);
    assert_eq!(shown(&mut h, &tab.id), Some(tab.ids[0].clone()));
    assert!(tab.focus.iter().all(|focus| !h.contains_focus(focus)));
}

/// Catches a `set_subview` that focuses a subview the render does not draw, and a record of
/// one: while the center is closed the subview changes, focus goes where it goes for the
/// active entry (the status bar, 46.4), and `SubviewChanged` comes.
#[gpui::test]
fn set_subview_while_the_center_is_closed_focuses_no_hidden_view(cx: &mut TestAppContext) {
    let mut h = ShellHarness::new(cx, None, |_, _| {});
    let tab = open_subviews(&mut h, "doc-1", "시험.hbt", &THREE);
    h.update(|shell, window, cx| shell.set_open(Region::Center, false, window, cx));
    h.draw();
    assert_eq!(h.frame().regions[CENTER], None);
    assert_eq!(h.frame().subview, None);
    let shell = h.shell.clone();
    let events = h.record::<_, TabEvent>(&shell);
    assert_eq!(set(&mut h, &tab.id, "steps"), Ok(()));
    assert_eq!(events.take(), [changed(&tab, 1)]);
    assert_eq!(shown(&mut h, &tab.id), Some(tab.ids[1].clone()));
    assert!(tab.focus.iter().all(|focus| !h.contains_focus(focus)));
    assert_eq!(h.frame().subview, None);
    assert_eq!(tab.painted()[1], 0);
    h.update(|shell, window, cx| shell.set_open(Region::Center, true, window, cx));
    h.draw();
    assert_eq!(recorded(&mut h), Some((tab.id.clone(), tab.ids[1].clone())));
    assert!(tab.painted()[1] > 0);
}

/// Catches a record of a subview the render did not draw: the center of a window too small
/// for it.
#[gpui::test]
fn no_subview_is_recorded_while_the_center_is_not_drawn(cx: &mut TestAppContext) {
    let mut h = ShellHarness::new(cx, None, |_, _| {});
    let tab = open_subviews(&mut h, "doc-1", "시험.hbt", &THREE);
    h.resize(size(px(200.), px(200.)));
    assert!(h.frame().too_small);
    assert_eq!(h.frame().subview, None);
    assert_eq!(shown(&mut h, &tab.id), Some(tab.ids[0].clone()));
    h.resize(WINDOW);
    h.draw();
    assert_eq!(recorded(&mut h), Some((tab.id.clone(), tab.ids[0].clone())));
}
