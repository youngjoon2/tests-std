//! Document tabs: open, activate, titles and dirty marks, closing with the unsaved-changes confirmation, the tab keys, focus, and the layout state (S1-CG plan 1.3; package S1-G2).
//!
//! The wave-2 tab cell of plan 1.3, through the public surface and the windowless harness.
//! A strip position is computed from the kit's tab width; the center region's focus is the
//! handle the shell focuses when it starts.

use crate::support::{DISPLAY, ShellHarness, TestView};
use gpui::{
    Entity, FocusHandle, Focusable, Modifiers, Pixels, Point, SharedString, TestAppContext, point,
    px, solid_background,
};
use hbs_shell::{
    DocumentTab, LayoutChanged, Panel, PreparedLayout, Region, STATE_VERSION, Shell, ShellError,
    ShellOverlay, TabError, TabEvent, TabId, TabInfo, fixtures::expected_unsaved_confirm,
};
use hbs_ui::theme::Token;
use std::{cell::RefCell, rc::Rc, sync::Arc};

const CENTER: usize = 1;

pub(crate) fn tab_id(text: &str) -> TabId {
    TabId::new(SharedString::from(text.to_owned())).unwrap()
}

/// An open document tab of a test: its id, its view and the view's focus handle.
pub(crate) struct Doc {
    pub id: TabId,
    pub view: Entity<TestView>,
    pub focus: FocusHandle,
}

/// Opens a document tab with `id` and `title` and draws.
pub(crate) fn open(h: &mut ShellHarness, id: &str, title: &str, dirty: bool) -> Doc {
    let id = tab_id(id);
    let title = SharedString::from(title.to_owned());
    let view = h.cx.update(|_, cx| TestView::new(title.clone(), cx));
    let focus = h.cx.update(|_, cx| view.read(cx).focus.clone());
    let tab = h
        .cx
        .update(|_, cx| DocumentTab::new(id.clone(), title.clone(), view.clone(), cx).dirty(dirty));
    assert_eq!(
        h.update(|shell, window, cx| shell.open_tab(tab, window, cx)),
        Ok(())
    );
    h.draw();
    Doc { id, view, focus }
}

/// A shell with the center panels `center` (id and title each) and, when `left`, one left
/// panel; the views the shell built for them, in that order; and the center region's focus
/// handle, which the shell focuses when it starts.
pub(crate) fn shell(
    cx: &mut TestAppContext,
    center: &'static [(&'static str, &'static str)],
    left: bool,
) -> (ShellHarness, Vec<Entity<TestView>>, FocusHandle) {
    let views = Rc::new(RefCell::new(Vec::new()));
    let made = views.clone();
    let mut h = ShellHarness::new(cx, None, move |registry, _| {
        let panels = center
            .iter()
            .map(|panel| (*panel, Region::Center))
            .chain(left.then_some((("left", "왼쪽"), Region::Left)));
        for ((id, title), region) in panels {
            let made = made.clone();
            registry
                .add_panel(Panel::new(id, title, region, move |_, cx| {
                    let view = TestView::new(title, cx);
                    made.borrow_mut().push(view.clone());
                    view
                }))
                .unwrap();
        }
    });
    let center_focus = h.cx.update(|window, cx| window.focused(cx)).unwrap();
    let views = views.borrow().clone();
    (h, views, center_focus)
}

fn focus_of(h: &mut ShellHarness, view: &Entity<TestView>) -> FocusHandle {
    h.cx.update(|_, cx| view.read(cx).focus.clone())
}

fn info(id: &str, title: &str, dirty: bool) -> TabInfo {
    TabInfo {
        id: tab_id(id),
        title: SharedString::from(title.to_owned()),
        dirty,
    }
}

/// The middle of the strip entry `index`, for a strip that does not page: entries are one
/// kit tab width each from the strip's left edge.
fn entry(h: &mut ShellHarness, index: usize) -> Point<Pixels> {
    let strip = h.bounds("tab-bar").unwrap();
    let width = h.style().metrics.tab_width();
    point(
        strip.origin.x + px(width * (index as f32 + 0.5)),
        strip.origin.y + strip.size.height / 2.,
    )
}

fn click(h: &mut ShellHarness, at: Point<Pixels>) {
    h.cx.simulate_click(at, Modifiers::none());
    h.draw();
}

fn active_panel(h: &mut ShellHarness) -> Option<SharedString> {
    h.frame().active_panels[CENTER].clone()
}

fn active_tab(h: &mut ShellHarness) -> Option<TabId> {
    h.read(|shell, _| shell.active_tab())
}

fn overlay(h: &mut ShellHarness) -> Option<ShellOverlay> {
    h.read(|shell, _| shell.overlay())
}

/// How many dirty marks of the kit (filled circles in the `icon` token, one padding wide)
/// the last frame painted inside the center strip.
fn dirty_marks(h: &mut ShellHarness) -> usize {
    let strip = h.bounds("tab-bar").unwrap();
    let style = h.style();
    let size = style.metrics.padding();
    let mark = solid_background(style.theme.color(Token::Icon));
    h.cx.update(|window, _| {
        let scale = window.scale_factor();
        window
            .painted_quads()
            .iter()
            .filter(|quad| {
                let x = quad.bounds.origin.x.0 / scale;
                let y = quad.bounds.origin.y.0 / scale;
                quad.background == mark
                    && (quad.bounds.size.width.0 / scale - size).abs() < 0.01
                    && (quad.bounds.size.height.0 / scale - size).abs() < 0.01
                    && x >= f32::from(strip.origin.x)
                    && x <= f32::from(strip.origin.x + strip.size.width)
                    && y >= f32::from(strip.origin.y)
                    && y <= f32::from(strip.origin.y + strip.size.height)
            })
            .count()
    })
}

// --- opening, titles, dirty flags -------------------------------------------------------

#[gpui::test]
fn opened_tabs_follow_the_panels_in_frame_and_tabs_and_the_last_one_is_active_and_focused(
    cx: &mut TestAppContext,
) {
    let (mut h, _, _) = shell(cx, &[("primary", "기본")], false);
    let shell = h.shell.clone();
    let events = h.record::<Shell, TabEvent>(&shell);
    let a = open(&mut h, "doc-a", "전원 시험.hbt", false);
    let view = h.cx.update(|_, cx| TestView::new("통신", cx));
    let b_focus = focus_of(&mut h, &view);
    let tab = h.cx.update(|_, cx| {
        DocumentTab::new(tab_id("doc-b"), "통신 시험.hbt", view, cx)
            .tooltip("견본 폴더 / 통신 시험.hbt")
            .dirty(true)
    });
    h.update(|shell, window, cx| shell.open_tab(tab, window, cx))
        .unwrap();
    h.draw();
    assert_eq!(
        events.take(),
        [
            TabEvent::Opened { id: a.id.clone() },
            TabEvent::Activated { id: a.id.clone() },
            TabEvent::Opened {
                id: tab_id("doc-b")
            },
            TabEvent::Activated {
                id: tab_id("doc-b")
            },
        ]
    );
    let expected = [
        info("doc-a", "전원 시험.hbt", false),
        info("doc-b", "통신 시험.hbt", true),
    ];
    let tabs = h.read(|shell, _| shell.tabs());
    assert_eq!(*tabs, expected);
    let frame = h.frame();
    assert_eq!(*frame.tabs, expected);
    // The frame holds the shell's prepared slice; drawing makes no new one.
    assert!(Arc::ptr_eq(&frame.tabs, &tabs));
    h.draw();
    assert!(Arc::ptr_eq(&h.read(|shell, _| shell.tabs()), &tabs));
    assert_eq!(active_tab(&mut h), Some(tab_id("doc-b")));
    assert_eq!(frame.active_tab, Some(tab_id("doc-b")));
    // No registered panel is shown while a document tab is active.
    assert_eq!(frame.active_panels[CENTER], None);
    assert!(h.is_focused(&b_focus));
    assert!(!h.contains_focus(&a.focus));
    // The strip marks the dirty tab.
    assert_eq!(dirty_marks(&mut h), 1);
    // A second tab with an id that is open already is refused and changes nothing.
    let again = h.cx.update(|_, cx| {
        let view = TestView::new("다시", cx);
        DocumentTab::new(tab_id("doc-a"), "다시.hbt", view, cx)
    });
    assert_eq!(
        h.update(|shell, window, cx| shell.open_tab(again, window, cx)),
        Err(TabError::DuplicateId(tab_id("doc-a")))
    );
    h.draw();
    assert!(Arc::ptr_eq(&h.read(|shell, _| shell.tabs()), &tabs));
    assert!(h.is_focused(&b_focus));
    assert!(events.take().is_empty());
}

#[gpui::test]
fn title_and_dirty_changes_show_in_tabs_frame_and_strip_and_emit_no_event(cx: &mut TestAppContext) {
    let (mut h, _, _) = shell(cx, &[("primary", "기본")], false);
    let a = open(&mut h, "doc-a", "전원 시험.hbt", false);
    let b = open(&mut h, "doc-b", "통신 시험.hbt", false);
    let shell = h.shell.clone();
    let events = h.record::<Shell, TabEvent>(&shell);
    assert_eq!(dirty_marks(&mut h), 0);
    let before = h.read(|shell, _| shell.tabs());
    h.update(|shell, _, cx| {
        shell.set_tab_title(
            &a.id,
            "새 이름.hbt".into(),
            Some("견본 폴더 / 새 이름.hbt".into()),
            cx,
        )
    })
    .unwrap();
    h.update(|shell, _, cx| shell.set_tab_dirty(&b.id, true, cx))
        .unwrap();
    h.draw();
    let expected = [
        info("doc-a", "새 이름.hbt", false),
        info("doc-b", "통신 시험.hbt", true),
    ];
    assert_eq!(*h.read(|shell, _| shell.tabs()), expected);
    assert_eq!(*h.frame().tabs, expected);
    assert!(!Arc::ptr_eq(&h.read(|shell, _| shell.tabs()), &before));
    assert_eq!(dirty_marks(&mut h), 1);
    h.update(|shell, _, cx| shell.set_tab_dirty(&b.id, false, cx))
        .unwrap();
    h.update(|shell, _, cx| shell.set_tab_title(&a.id, "끝.hbt".into(), None, cx))
        .unwrap();
    h.draw();
    assert_eq!(
        *h.frame().tabs,
        [
            info("doc-a", "끝.hbt", false),
            info("doc-b", "통신 시험.hbt", false)
        ]
    );
    assert_eq!(dirty_marks(&mut h), 0);
    // Neither change is an event, and neither moves the active tab or focus.
    assert!(events.take().is_empty());
    assert_eq!(active_tab(&mut h), Some(b.id.clone()));
    assert!(h.is_focused(&b.focus));
    // Every method refuses an id that is not open, and nothing changes.
    let unknown = tab_id("doc-x");
    let refused = TabError::UnknownTab(unknown.clone());
    assert_eq!(
        h.update(|shell, window, cx| shell.activate_tab(&unknown, window, cx)),
        Err(refused.clone())
    );
    assert_eq!(
        h.update(|shell, _, cx| shell.set_tab_title(&unknown, "x".into(), None, cx)),
        Err(refused.clone())
    );
    assert_eq!(
        h.update(|shell, _, cx| shell.set_tab_dirty(&unknown, true, cx)),
        Err(refused.clone())
    );
    assert_eq!(
        h.update(|shell, window, cx| shell.request_close_tab(&unknown, window, cx)),
        Err(refused.clone())
    );
    assert_eq!(
        h.update(|shell, window, cx| shell.discard_tab(&unknown, window, cx)),
        Err(refused)
    );
    h.draw();
    assert_eq!(h.frame().tabs.len(), 2);
    assert!(events.take().is_empty());
}

#[gpui::test]
fn a_title_and_a_first_tooltip_line_must_be_one_line(cx: &mut TestAppContext) {
    // The lead's answers to row 2 (1) and row 3 (f), and decision 7, reading 4: `open_tab` and
    // `set_tab_title` check the title and the tooltip line; `DocumentTab::tooltip` does not.
    let (mut h, _, _) = shell(cx, &[("primary", "기본")], false);
    let shell = h.shell.clone();
    let events = h.record::<Shell, TabEvent>(&shell);
    let bad = ["", " ", "\u{3000}", "a\nb", "a\rb", "끝\r\n", "\n머리"];
    let opened = |h: &mut ShellHarness, title: &str, tooltip: Option<&str>| {
        let title = SharedString::from(title.to_owned());
        let tooltip = tooltip.map(|line| SharedString::from(line.to_owned()));
        let tab = h.cx.update(|_, cx| {
            let view = TestView::new("문서", cx);
            let tab = DocumentTab::new(tab_id("doc-1"), title, view, cx);
            match tooltip {
                Some(line) => tab.tooltip(line),
                None => tab,
            }
        });
        h.update(|shell, window, cx| shell.open_tab(tab, window, cx))
    };
    for text in bad {
        assert_eq!(
            opened(&mut h, text, None),
            Err(TabError::InvalidTitle),
            "{text:?}"
        );
        assert_eq!(
            opened(&mut h, "전원 시험.hbt", Some(text)),
            Err(TabError::InvalidTitle),
            "tooltip {text:?}"
        );
    }
    h.draw();
    assert!(h.read(|shell, _| shell.tabs()).is_empty());
    assert!(events.take().is_empty());
    // A tab character and white space inside one line are allowed.
    assert_eq!(
        opened(
            &mut h,
            " 전원\t시험.hbt ",
            Some("견본 폴더 / 전원 시험.hbt")
        ),
        Ok(())
    );
    // The title is checked before the id is looked up (the order of `add_command`).
    assert_eq!(opened(&mut h, "a\nb", None), Err(TabError::InvalidTitle));
    assert_eq!(
        opened(&mut h, "다른 제목", None),
        Err(TabError::DuplicateId(tab_id("doc-1")))
    );
    let id = tab_id("doc-1");
    for text in bad {
        let text = SharedString::from(text.to_owned());
        assert_eq!(
            h.update(|shell, _, cx| shell.set_tab_title(&id, text.clone(), None, cx)),
            Err(TabError::InvalidTitle),
            "{text:?}"
        );
        assert_eq!(
            h.update(|shell, _, cx| shell.set_tab_title(
                &id,
                "새 제목".into(),
                Some(text.clone()),
                cx
            )),
            Err(TabError::InvalidTitle),
            "tooltip {text:?}"
        );
    }
    // The id is looked up first: an unknown id with a bad title is `UnknownTab`.
    assert_eq!(
        h.update(|shell, _, cx| shell.set_tab_title(&tab_id("doc-x"), "a\nb".into(), None, cx)),
        Err(TabError::UnknownTab(tab_id("doc-x")))
    );
    h.draw();
    assert_eq!(*h.frame().tabs, [info("doc-1", " 전원\t시험.hbt ", false)]);
}

// --- focus after a change of the active entry ------------------------------------------

#[gpui::test]
fn a_press_on_a_tab_focuses_its_view_and_the_arrow_keys_keep_the_strip(cx: &mut TestAppContext) {
    let (mut h, _, center) = shell(cx, &[("primary", "기본")], false);
    let a = open(&mut h, "doc-a", "가.hbt", false);
    let b = open(&mut h, "doc-b", "나.hbt", false);
    let shell = h.shell.clone();
    let events = h.record::<Shell, TabEvent>(&shell);
    // Entries: 0 the panel, 1 doc-a, 2 doc-b (active).
    let at = entry(&mut h, 1);
    click(&mut h, at);
    assert_eq!(events.take(), [TabEvent::Activated { id: a.id.clone() }]);
    assert_eq!(active_tab(&mut h), Some(a.id.clone()));
    assert!(h.is_focused(&a.focus));
    // Into the strip from the center region: `tab` goes to its first stop, the strip.
    h.focus(&center);
    assert!(!h.key("tab"));
    assert!(events.take().is_empty());
    assert!(!h.is_focused(&center) && !h.contains_focus(&a.focus));
    // In the strip, `right`, `left` and `end` activate entries and focus stays on the strip,
    // so the next key goes on.
    assert!(!h.key("right"));
    assert_eq!(events.take(), [TabEvent::Activated { id: b.id.clone() }]);
    assert!(!h.contains_focus(&b.focus));
    assert!(!h.key("left"));
    assert!(!h.key("left"));
    assert_eq!(events.take(), [TabEvent::Activated { id: a.id.clone() }]);
    assert_eq!(active_tab(&mut h), None);
    assert_eq!(active_panel(&mut h).as_deref(), Some("primary"));
    assert!(!h.key("end"));
    assert_eq!(events.take(), [TabEvent::Activated { id: b.id.clone() }]);
    assert!(!h.contains_focus(&a.focus) && !h.contains_focus(&b.focus));
    // A press on a registered panel's tab leaves focus on the strip, as in contract 4.
    let at = entry(&mut h, 0);
    click(&mut h, at);
    assert!(events.take().is_empty());
    assert_eq!(active_panel(&mut h).as_deref(), Some("primary"));
    assert!(!h.key("right"));
    assert_eq!(events.take(), [TabEvent::Activated { id: a.id.clone() }]);
}

#[gpui::test]
fn the_paging_control_keeps_focus_when_it_activates_a_document_tab(cx: &mut TestAppContext) {
    // One panel and eleven documents provide two forward pages at the default font.
    let (mut h, _, _) = shell(cx, &[("primary", "기본")], false);
    let docs: Vec<Doc> = (1..=11)
        .map(|i| open(&mut h, &format!("doc-{i}"), &format!("문서 {i}.hbt"), false))
        .collect();
    h.update(|shell, window, cx| shell.activate_tab(&docs[0].id, window, cx))
        .unwrap();
    h.draw();
    h.draw();
    // The page size, from the kit's rule for a strip that pages.
    let strip = h.bounds("tab-bar").unwrap();
    let metrics = h.style().metrics;
    let width = f32::from(strip.size.width);
    let paging = metrics.button_height().min(width / 3.);
    let page = ((width - 2. * paging) / metrics.tab_width()).floor() as usize;
    assert!(page >= 2 && 2 * page <= docs.len(), "{page}");
    let shell = h.shell.clone();
    let events = h.record::<Shell, TabEvent>(&shell);
    let next = h.bounds("tabs-next").unwrap();
    click(&mut h, next.center());
    // The next page starts at entry `page`, the document `page` (entry 0 is the panel).
    let shown = &docs[page - 1];
    assert_eq!(
        events.take(),
        [TabEvent::Activated {
            id: shown.id.clone()
        }]
    );
    assert!(!h.contains_focus(&shown.focus));
    // Focus stayed on the paging control: `enter` pages on.
    assert!(!h.key("enter"));
    let shown = &docs[2 * page - 1];
    assert_eq!(
        events.take(),
        [TabEvent::Activated {
            id: shown.id.clone()
        }]
    );
    assert_eq!(active_tab(&mut h), Some(shown.id.clone()));
    assert!(docs.iter().all(|doc| !h.contains_focus(&doc.focus)));
}

#[gpui::test]
fn ctrl_pagedown_and_ctrl_pageup_switch_from_inside_a_view_and_stop_at_the_ends(
    cx: &mut TestAppContext,
) {
    let (mut h, views, center) = shell(cx, &[("primary", "기본")], false);
    let panel = focus_of(&mut h, &views[0]);
    let a = open(&mut h, "doc-a", "가.hbt", false);
    let b = open(&mut h, "doc-b", "나.hbt", false);
    let shell = h.shell.clone();
    let events = h.record::<Shell, TabEvent>(&shell);
    assert!(h.is_focused(&b.focus));
    // At the last entry the key stops.
    assert!(!h.key("ctrl-pagedown"));
    assert!(events.take().is_empty());
    assert!(h.is_focused(&b.focus));
    assert!(!h.key("ctrl-pageup"));
    assert_eq!(events.take(), [TabEvent::Activated { id: a.id.clone() }]);
    assert!(h.is_focused(&a.focus));
    // A registered panel gives the shell no focus handle: focus goes to the center region.
    assert!(!h.key("ctrl-pageup"));
    assert!(events.take().is_empty());
    assert_eq!(active_tab(&mut h), None);
    assert_eq!(active_panel(&mut h).as_deref(), Some("primary"));
    assert!(h.is_focused(&center));
    // At the first entry the key stops, also from inside the panel's view.
    h.focus(&panel);
    assert!(!h.key("ctrl-pageup"));
    assert_eq!(active_panel(&mut h).as_deref(), Some("primary"));
    assert!(h.is_focused(&panel));
    assert!(!h.key("ctrl-pagedown"));
    assert_eq!(events.take(), [TabEvent::Activated { id: a.id.clone() }]);
    assert!(h.is_focused(&a.focus));
    // `activate_tab` focuses the view as well.
    h.focus(&center);
    h.update(|shell, window, cx| shell.activate_tab(&b.id, window, cx))
        .unwrap();
    h.draw();
    assert!(h.is_focused(&b.focus));
    assert_eq!(events.take(), [TabEvent::Activated { id: b.id.clone() }]);
}

// --- closing --------------------------------------------------------------------------

#[gpui::test]
fn a_closed_active_tab_gives_way_to_the_one_active_before_and_focus_follows(
    cx: &mut TestAppContext,
) {
    let (mut h, _, center) = shell(cx, &[("primary", "기본")], false);
    let a = open(&mut h, "doc-a", "가.hbt", false);
    let b = open(&mut h, "doc-b", "나.hbt", false);
    let c = open(&mut h, "doc-c", "다.hbt", false);
    // The order of activation is now: panel, b, c, a.
    h.update(|shell, window, cx| shell.activate_tab(&a.id, window, cx))
        .unwrap();
    h.draw();
    let shell = h.shell.clone();
    let events = h.record::<Shell, TabEvent>(&shell);
    // `ctrl-w` closes the clean active tab from inside its view; the one active before it is
    // `c`, not its neighbour `b`.
    assert!(h.is_focused(&a.focus));
    assert!(!h.key("ctrl-w"));
    assert_eq!(
        events.take(),
        [
            TabEvent::Closed { id: a.id.clone() },
            TabEvent::Activated { id: c.id.clone() },
        ]
    );
    assert_eq!(
        *h.read(|shell, _| shell.tabs()),
        [
            info("doc-b", "나.hbt", false),
            info("doc-c", "다.hbt", false)
        ]
    );
    assert!(h.is_focused(&c.focus));
    assert!(!h.contains_focus(&a.focus));
    // Closing a tab that is not active changes neither the active tab nor focus.
    h.update(|shell, window, cx| shell.request_close_tab(&b.id, window, cx))
        .unwrap();
    h.draw();
    assert_eq!(events.take(), [TabEvent::Closed { id: b.id.clone() }]);
    assert_eq!(active_tab(&mut h), Some(c.id.clone()));
    assert!(h.is_focused(&c.focus));
    // The last document gives way to the registered panel; focus goes to the center region.
    h.update(|shell, window, cx| shell.discard_tab(&c.id, window, cx))
        .unwrap();
    h.draw();
    assert_eq!(events.take(), [TabEvent::Closed { id: c.id.clone() }]);
    assert_eq!(active_tab(&mut h), None);
    assert_eq!(active_panel(&mut h).as_deref(), Some("primary"));
    assert!(h.is_focused(&center));
    assert!(h.read(|shell, _| shell.tabs()).is_empty());
    assert!(h.frame().tabs.is_empty());
    // The shell keeps no closed view alive.
    let closed = [a, b, c].map(|doc| doc.view.downgrade());
    h.draw();
    assert!(closed.iter().all(|view| view.upgrade().is_none()));
}

#[gpui::test]
fn closing_the_last_tab_of_an_empty_center_shows_no_panel(cx: &mut TestAppContext) {
    let (mut h, _, center) = shell(cx, &[], false);
    assert!(h.bounds("tab-bar").is_none());
    let a = open(&mut h, "doc-a", "가.hbt", false);
    // A single document tab shows the strip.
    assert!(h.bounds("tab-bar").is_some());
    assert!(h.is_focused(&a.focus));
    assert!(!h.key("ctrl-f4"));
    assert_eq!(active_tab(&mut h), None);
    let frame = h.frame();
    assert!(frame.active_panels.iter().all(Option::is_none));
    assert_eq!(frame.active_tab, None);
    assert!(h.bounds("tab-bar").is_none());
    assert!(h.is_focused(&center));
    assert!(!h.contains_focus(&a.focus));
}

#[gpui::test]
fn the_close_mark_of_a_tab_requests_its_close(cx: &mut TestAppContext) {
    let (mut h, _, _) = shell(cx, &[("primary", "기본")], false);
    let a = open(&mut h, "doc-a", "가.hbt", false);
    let b = open(&mut h, "doc-b", "나.hbt", true);
    let shell = h.shell.clone();
    let events = h.record::<Shell, TabEvent>(&shell);
    // The close mark shows while the pointer is over a document tab, at its right end.
    let strip = h.bounds("tab-bar").unwrap();
    let metrics = h.style().metrics;
    let close = point(
        strip.origin.x
            + px(2. * metrics.tab_width() - metrics.padding() - metrics.icon_size() / 2.),
        strip.origin.y + strip.size.height / 2.,
    );
    h.cx.simulate_mouse_move(close, None, Modifiers::none());
    h.draw();
    click(&mut h, close);
    // The clean tab closed without being activated first.
    assert_eq!(events.take(), [TabEvent::Closed { id: a.id.clone() }]);
    assert_eq!(active_tab(&mut h), Some(b.id.clone()));
    // The dirty tab now holds the place; its close mark asks.
    h.cx.simulate_mouse_move(close + point(px(1.), px(0.)), None, Modifiers::none());
    h.draw();
    click(&mut h, close);
    assert!(events.take().is_empty());
    assert_eq!(
        overlay(&mut h),
        Some(ShellOverlay::UnsavedConfirm { tab: b.id.clone() })
    );
}

// --- the unsaved-changes confirmation --------------------------------------------------

/// The confirmation's content compared with the hand-written parts, and its focus.
fn assert_confirmation_for(h: &mut ShellHarness, title: &str) {
    let expected = expected_unsaved_confirm(title);
    let (spec, focused) = h.read(|shell, cx| {
        let modal = shell.confirmation().unwrap();
        let modal = modal.read(cx);
        (modal.spec().clone(), modal.frame().focused)
    });
    // The harness draws in Korean: the Korean halves are shown.
    assert_eq!(spec.title(), expected.title[1]);
    assert_eq!(spec.message(), expected.message[1]);
    assert_eq!(spec.detail(), Some(expected.detail[1]));
    assert_eq!(
        spec.choices()
            .iter()
            .map(|choice| choice.as_ref())
            .collect::<Vec<&str>>(),
        expected.choices.map(|[_, korean]| korean)
    );
    assert_eq!(
        (spec.initial(), spec.cancel()),
        (expected.initial, expected.cancel)
    );
    // Shown with focus on `취소`.
    assert_eq!(focused, Some(expected.initial));
}

fn focused_answer(h: &mut ShellHarness) -> Option<usize> {
    h.read(|shell, cx| shell.confirmation().unwrap().read(cx).frame().focused)
}

#[gpui::test]
fn a_dirty_tab_asks_and_each_of_the_three_answers_has_its_outcome(cx: &mut TestAppContext) {
    let (mut h, _, _) = shell(cx, &[("primary", "기본")], false);
    let a = open(&mut h, "doc-a", "전원 시험.hbt", true);
    let b = open(&mut h, "doc-b", "통신 시험.hbt", false);
    let shell = h.shell.clone();
    let events = h.record::<Shell, TabEvent>(&shell);
    let request = |h: &mut ShellHarness| {
        let id = tab_id("doc-a");
        assert_eq!(
            h.update(|shell, window, cx| shell.request_close_tab(&id, window, cx)),
            Ok(())
        );
        h.draw();
    };
    // A close request for the dirty tab that is not active: it stays, it is not activated,
    // and the confirmation names it.
    request(&mut h);
    assert_eq!(
        overlay(&mut h),
        Some(ShellOverlay::UnsavedConfirm { tab: a.id.clone() })
    );
    assert_confirmation_for(&mut h, "전원 시험.hbt");
    assert_eq!(active_tab(&mut h), Some(b.id.clone()));
    assert_eq!(h.read(|shell, _| shell.tabs()).len(), 2);
    assert!(h.frame().overlay.is_some());
    assert!(!h.contains_focus(&b.focus));
    assert!(events.take().is_empty());
    // `취소` (here `escape`): nothing happens and focus goes back.
    assert!(!h.key("escape"));
    assert_eq!(overlay(&mut h), None);
    assert_eq!(h.frame().overlay, None);
    assert!(h.is_focused(&b.focus));
    assert!(events.take().is_empty());
    assert_eq!(h.read(|shell, _| shell.tabs()).len(), 2);
    // `저장`: the confirmation closes, focus goes back, saving is asked for, the tab stays.
    request(&mut h);
    assert!(!h.key("left"));
    assert!(!h.key("left"));
    assert_eq!(focused_answer(&mut h), Some(0));
    assert!(!h.key("enter"));
    assert_eq!(
        events.take(),
        [TabEvent::SaveRequested {
            id: a.id.clone(),
            then_close: true
        }]
    );
    assert_eq!(overlay(&mut h), None);
    assert!(h.is_focused(&b.focus));
    assert_eq!(h.read(|shell, _| shell.tabs()).len(), 2);
    // `저장 안 함`: the tab closes; focus goes back, because the active tab did not change.
    request(&mut h);
    assert!(!h.key("left"));
    assert!(!h.key("enter"));
    assert_eq!(events.take(), [TabEvent::Closed { id: a.id.clone() }]);
    assert_eq!(overlay(&mut h), None);
    assert_eq!(
        *h.read(|shell, _| shell.tabs()),
        [info("doc-b", "통신 시험.hbt", false)]
    );
    assert!(h.is_focused(&b.focus));
}

#[gpui::test]
fn discarding_the_active_tab_from_its_confirmation_focuses_the_entry_active_before(
    cx: &mut TestAppContext,
) {
    let (mut h, _, _) = shell(cx, &[("primary", "기본")], false);
    let a = open(&mut h, "doc-a", "가.hbt", false);
    let b = open(&mut h, "doc-b", "나.hbt", true);
    let shell = h.shell.clone();
    let events = h.record::<Shell, TabEvent>(&shell);
    assert!(!h.key("ctrl-w"));
    assert_confirmation_for(&mut h, "나.hbt");
    // `tab` moves between the answers and wraps; it stays in the box.
    assert!(!h.key("tab"));
    assert_eq!(focused_answer(&mut h), Some(0));
    assert!(!h.key("tab"));
    assert_eq!(focused_answer(&mut h), Some(1));
    assert!(!h.key("enter"));
    // The active tab closed while the layer was shown, so focus goes to the entry that is
    // active now, not back to the removed view.
    assert_eq!(
        events.take(),
        [
            TabEvent::Closed { id: b.id.clone() },
            TabEvent::Activated { id: a.id.clone() },
        ]
    );
    assert!(h.is_focused(&a.focus));
    assert!(!h.contains_focus(&b.focus));
}

#[gpui::test]
fn while_the_confirmation_is_shown_the_tab_region_and_menu_keys_do_nothing(
    cx: &mut TestAppContext,
) {
    let (mut h, _, _) = shell(cx, &[("primary", "기본")], true);
    let a = open(&mut h, "doc-a", "가.hbt", true);
    let b = open(&mut h, "doc-b", "나.hbt", true);
    let c = open(&mut h, "doc-c", "다.hbt", false);
    h.update(|shell, window, cx| shell.activate_tab(&b.id, window, cx))
        .unwrap();
    h.draw();
    let shell = h.shell.clone();
    let events = h.record::<Shell, TabEvent>(&shell);
    let layout = h.record::<Shell, LayoutChanged>(&shell);
    assert!(!h.key("ctrl-w"));
    let shown = Some(ShellOverlay::UnsavedConfirm { tab: b.id.clone() });
    let modal = h.read(|shell, _| shell.confirmation().unwrap());
    let modal_focus = h.cx.update(|_, cx| modal.focus_handle(cx));
    assert!(h.is_focused(&modal_focus));
    for key in [
        "ctrl-s",
        "ctrl-w",
        "ctrl-f4",
        "ctrl-pagedown",
        "ctrl-pageup",
        "ctrl-alt-right",
        "ctrl-alt-left",
        "ctrl-alt-m",
        "ctrl-shift-p",
        "f1",
    ] {
        h.key(key);
        assert_eq!(overlay(&mut h), shown, "{key}");
        assert!(h.is_focused(&modal_focus), "{key}");
    }
    assert!(events.take().is_empty());
    assert!(layout.take().is_empty());
    assert_eq!(active_tab(&mut h), Some(b.id.clone()));
    assert_eq!(
        h.update(|shell, window, cx| shell.toggle_palette(window, cx)),
        Err(ShellError::OverlayOpen)
    );
    // One confirmation at a time: another dirty tab is refused, a clean one closes.
    assert_eq!(
        h.update(|shell, window, cx| shell.request_close_tab(&a.id, window, cx)),
        Err(TabError::OverlayOpen)
    );
    h.update(|shell, window, cx| shell.request_close_tab(&c.id, window, cx))
        .unwrap();
    h.draw();
    assert_eq!(events.take(), [TabEvent::Closed { id: c.id.clone() }]);
    assert!(h.is_focused(&modal_focus));
    // A press outside the box chooses nothing and reaches nothing beneath the layer: not
    // the panel's tab in the strip, not the status bar.
    let under = entry(&mut h, 0);
    click(&mut h, under);
    click(&mut h, point(px(10.), px(790.)));
    assert_eq!(overlay(&mut h), shown);
    assert_eq!(active_tab(&mut h), Some(b.id.clone()));
    assert!(events.take().is_empty());
    assert!(layout.take().is_empty());
    assert!(h.is_focused(&modal_focus));
    // Closing the tab the confirmation asks about closes the confirmation as well.
    h.update(|shell, window, cx| shell.discard_tab(&b.id, window, cx))
        .unwrap();
    h.draw();
    assert_eq!(
        events.take(),
        [
            TabEvent::Closed { id: b.id.clone() },
            TabEvent::Activated { id: a.id.clone() },
        ]
    );
    assert_eq!(overlay(&mut h), None);
    assert!(h.is_focused(&a.focus));
}

#[gpui::test]
fn after_save_a_second_close_request_closes_a_clean_tab_and_asks_again_for_a_dirty_one(
    cx: &mut TestAppContext,
) {
    let (mut h, _, _) = shell(cx, &[("primary", "기본")], false);
    let a = open(&mut h, "doc-a", "가.hbt", true);
    let b = open(&mut h, "doc-b", "나.hbt", true);
    let shell = h.shell.clone();
    let events = h.record::<Shell, TabEvent>(&shell);
    // b is active. `저장` asks for the save and leaves the tab open.
    assert!(!h.key("ctrl-w"));
    for key in ["left", "left", "enter"] {
        h.key(key);
    }
    assert_eq!(
        events.take(),
        [TabEvent::SaveRequested {
            id: b.id.clone(),
            then_close: true
        }]
    );
    assert_eq!(h.read(|shell, _| shell.tabs()).len(), 2);
    // The registrant saved and nothing changed meanwhile: the tab is clean, and the second
    // request closes it.
    h.update(|shell, _, cx| shell.set_tab_dirty(&b.id, false, cx))
        .unwrap();
    h.update(|shell, window, cx| shell.request_close_tab(&b.id, window, cx))
        .unwrap();
    h.draw();
    assert_eq!(
        events.take(),
        [
            TabEvent::Closed { id: b.id.clone() },
            TabEvent::Activated { id: a.id.clone() },
        ]
    );
    // a: the save finished, but the document was edited while the file was written, so it
    // is dirty again and the second request asks again.
    assert!(!h.key("ctrl-f4"));
    for key in ["left", "left", "enter"] {
        h.key(key);
    }
    assert_eq!(
        events.take(),
        [TabEvent::SaveRequested {
            id: a.id.clone(),
            then_close: true
        }]
    );
    h.update(|shell, _, cx| shell.set_tab_dirty(&a.id, true, cx))
        .unwrap();
    h.update(|shell, window, cx| shell.request_close_tab(&a.id, window, cx))
        .unwrap();
    h.draw();
    assert!(events.take().is_empty());
    assert_eq!(
        overlay(&mut h),
        Some(ShellOverlay::UnsavedConfirm { tab: a.id.clone() })
    );
    assert_eq!(h.read(|shell, _| shell.tabs()).len(), 1);
}

// --- the tab keys -----------------------------------------------------------------------

#[gpui::test]
fn ctrl_s_ctrl_w_and_ctrl_f4_act_on_the_active_document_tab_from_any_region(
    cx: &mut TestAppContext,
) {
    let (mut h, views, _) = shell(cx, &[("primary", "기본")], true);
    let left = focus_of(&mut h, &views[1]);
    let a = open(&mut h, "doc-a", "가.hbt", false);
    let b = open(&mut h, "doc-b", "나.hbt", false);
    let shell = h.shell.clone();
    let events = h.record::<Shell, TabEvent>(&shell);
    // `ctrl-s` asks for a save of the active tab, without looking at its dirty flag.
    assert!(!h.key("ctrl-s"));
    assert_eq!(
        events.take(),
        [TabEvent::SaveRequested {
            id: b.id.clone(),
            then_close: false
        }]
    );
    // From the left region the keys act on the center strip as well.
    h.focus(&left);
    assert!(!h.key("ctrl-s"));
    assert_eq!(
        events.take(),
        [TabEvent::SaveRequested {
            id: b.id.clone(),
            then_close: false
        }]
    );
    assert!(!h.key("ctrl-w"));
    assert_eq!(
        events.take(),
        [
            TabEvent::Closed { id: b.id.clone() },
            TabEvent::Activated { id: a.id.clone() },
        ]
    );
    // The entry that became active after the close takes focus.
    assert!(h.is_focused(&a.focus));
    h.focus(&left);
    assert!(!h.key("ctrl-f4"));
    assert_eq!(events.take(), [TabEvent::Closed { id: a.id.clone() }]);
    // With a registered panel active the three keys do nothing: panels cannot be closed.
    for key in ["ctrl-s", "ctrl-w", "ctrl-f4"] {
        h.key(key);
    }
    assert!(events.take().is_empty());
    assert_eq!(active_panel(&mut h).as_deref(), Some("primary"));
}

// --- registered panels and the layout state ------------------------------------------

#[gpui::test]
fn registered_center_panels_work_beside_document_tabs(cx: &mut TestAppContext) {
    let (mut h, views, center) = shell(cx, &[("p0", "첫 패널"), ("p1", "둘째 패널")], false);
    let shell = h.shell.clone();
    let layout = h.record::<Shell, LayoutChanged>(&shell);
    let a = open(&mut h, "doc-a", "가.hbt", false);
    let events = h.record::<Shell, TabEvent>(&shell);
    assert!(layout.take().is_empty());
    // Entries: 0 p0, 1 p1, 2 doc-a. A press on p1 shows it and records it in the state.
    let at = entry(&mut h, 1);
    click(&mut h, at);
    assert_eq!(active_panel(&mut h).as_deref(), Some("p1"));
    assert_eq!(active_tab(&mut h), None);
    let state = h.read(|shell, _| shell.state());
    assert_eq!(state.regions[CENTER].active_panel.as_deref(), Some("p1"));
    assert_eq!(layout.take().last().map(|e| e.state.clone()), Some(state));
    assert!(events.take().is_empty());
    // The panel's view is drawn: it takes focus.
    let p1 = focus_of(&mut h, &views[1]);
    h.focus(&p1);
    assert!(h.contains_focus(&p1));
    // Back to the document: the state keeps p1, and no layout change is reported.
    let at = entry(&mut h, 2);
    click(&mut h, at);
    assert_eq!(events.take(), [TabEvent::Activated { id: a.id.clone() }]);
    assert!(h.is_focused(&a.focus));
    assert_eq!(
        h.read(|shell, _| shell.state()).regions[CENTER]
            .active_panel
            .as_deref(),
        Some("p1")
    );
    assert!(layout.take().is_empty());
    // `ctrl-pageup` from the document goes to p1 and focuses the center region.
    assert!(!h.key("ctrl-pageup"));
    assert_eq!(active_panel(&mut h).as_deref(), Some("p1"));
    assert!(h.is_focused(&center));
    assert!(layout.take().is_empty());
    assert!(!h.key("ctrl-pageup"));
    assert_eq!(active_panel(&mut h).as_deref(), Some("p0"));
    assert_eq!(
        layout
            .take()
            .last()
            .and_then(|e| e.state.regions[CENTER].active_panel.clone())
            .as_deref(),
        Some("p0")
    );
}

#[gpui::test]
fn the_layout_state_stays_version_1_and_holds_no_document_tab_id(cx: &mut TestAppContext) {
    let (mut h, _, _) = shell(cx, &[("p0", "첫 패널"), ("p1", "둘째 패널")], false);
    let shell = h.shell.clone();
    let layout = h.record::<Shell, LayoutChanged>(&shell);
    let at = entry(&mut h, 1);
    click(&mut h, at);
    let a = open(&mut h, "doc-a", "가.hbt", false);
    let b = open(&mut h, "doc-b", "나.hbt", true);
    h.update(|shell, window, cx| shell.activate_tab(&a.id, window, cx))
        .unwrap();
    h.draw();
    let state = h.read(|shell, _| shell.state());
    assert_eq!(state.version, STATE_VERSION);
    assert_eq!(STATE_VERSION, 1);
    // The center keeps the panel that was active last while a document tab is active.
    assert_eq!(state.regions[CENTER].active_panel.as_deref(), Some("p1"));
    let ids = [a.id.as_str(), b.id.as_str()];
    let reported: Vec<_> = layout.take().into_iter().map(|e| e.state).collect();
    assert!(!reported.is_empty());
    for state in reported.iter().chain([&state]) {
        for region in &state.regions {
            assert!(
                region
                    .active_panel
                    .as_deref()
                    .is_none_or(|id| !ids.contains(&id)),
                "{state:?}"
            );
        }
    }
    // The value round-trips through the layout preparation unchanged.
    let prepared = PreparedLayout::prepare(Some(state.clone()), &[DISPLAY]).unwrap();
    assert!(prepared.rejected.is_none());
    assert_eq!(prepared.state(), &state);
    // A shell started with it shows that panel and no tab.
    let mut app = cx.new_app();
    let mut restored = ShellHarness::new(&mut app, Some(state.clone()), |registry, _| {
        for (id, title) in [("p0", "첫 패널"), ("p1", "둘째 패널")] {
            registry
                .add_panel(Panel::new(id, title, Region::Center, move |_, cx| {
                    TestView::new(title, cx)
                }))
                .unwrap();
        }
    });
    assert_eq!(restored.read(|shell, _| shell.state()), state);
    assert_eq!(
        restored.frame().active_panels[CENTER].as_deref(),
        Some("p1")
    );
    assert!(restored.read(|shell, _| shell.tabs()).is_empty());
    assert_eq!(restored.read(|shell, _| shell.active_tab()), None);
}
