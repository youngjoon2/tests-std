//! Showing a registered panel (contract 55, `hbs_shell.md` 55.6; the cases "패널" of 55.10):
//! package S3-GS.
//!
//! Through the public surface and the windowless harness. The shell of these tests has a left
//! panel `files`, two center panels `welcome` and `guide`, and two bottom panels `output` and
//! `problems`. A region's focus handle is the shell's own, so a test knows that focus is on a
//! region by what the focused handle holds: the shown panel's view and no view of another
//! region ([`focus_on_region_of`]).
//
// Headless GPUI window, key and focus APIs: Apache-2.0 sources listed in ../../NOTICE.md.

use crate::support::{ShellHarness, TestView};
use crate::tabs::open;
use gpui::{Entity, FocusHandle, Focusable, Modifiers, SharedString, TestAppContext, px, size};
use hbs_shell::{LayoutChanged, LayoutState, Panel, Region, ShellError, TabEvent, Visibility};
use std::{cell::RefCell, rc::Rc};

/// A view can change its header text independently from its body and More actions are
/// rebuilt at open time. Close operates on the owner of that menu alone.
#[gpui::test]
fn panel_header_tracks_its_content_and_routes_more_and_close(cx: &mut TestAppContext) {
    use gpui::{AppContext, Context, IntoElement, Render, Window};
    use hbs_shell::{PanelHeader, PanelMenuItem};
    use std::cell::Cell;
    struct Words(&'static str);
    impl Render for Words {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            hbs_ui::painted_text(self.0)
        }
    }
    let subtitle = cx.new(|_| Words("project-one"));
    let text = subtitle.clone();
    let enabled = Rc::new(Cell::new(true));
    let state = enabled.clone();
    let visits = Rc::new(Cell::new(0));
    let count = visits.clone();
    let mut h = ShellHarness::new(cx, None, move |registry, _| {
        registry
            .add_panel(
                Panel::new("project", "Project", Region::Left, |_, cx| {
                    TestView::new("body", cx)
                })
                .header(move |_, cx| {
                    PanelHeader::default()
                        .subtitle(text)
                        .tools(cx.new(|_| Words("tools")))
                        .more(move |_| {
                            let target = count.clone();
                            let mut entry = hbs_ui::menu::MenuEntry::new("Tool");
                            if !state.get() {
                                entry = entry.disabled("busy").unwrap();
                            }
                            vec![PanelMenuItem::new(entry, move |_, _, _| {
                                target.set(target.get() + 1)
                            })]
                        })
                }),
            )
            .unwrap();
    });
    let click = |h: &mut ShellHarness, selector| {
        let at = h.bounds(selector).unwrap().center();
        h.cx.simulate_click(at, Modifiers::none());
        h.draw();
    };
    let head = h.bounds("shell-dock-header-project").unwrap();
    for label in ["text:PROJECT", "text:project-one", "text:tools"] {
        assert!(head.contains(&h.bounds(label).unwrap().center()));
    }
    h.cx.update(|_, cx| {
        subtitle.update(cx, |words, cx| {
            words.0 = "project-two";
            cx.notify();
        })
    });
    h.draw();
    assert!(h.bounds("text:project-two").is_some());
    click(&mut h, "shell-panel-menu-project");
    click(&mut h, "text:Tool");
    assert_eq!(visits.get(), 1);
    enabled.set(false);
    click(&mut h, "shell-panel-menu-project");
    click(&mut h, "text:Tool");
    assert_eq!(visits.get(), 1);
    h.key("end");
    h.key("enter");
    h.draw();
    assert!(!h.read(|shell, _| shell.state().regions[Region::Left.index()].open));
    assert!(h.bounds("shell-dock-header-project").is_none());
}

const CENTER: usize = 1;
const BOTTOM: usize = 3;

const PANELS: [(&str, &str, Region); 5] = [
    ("files", "파일", Region::Left),
    ("welcome", "시작", Region::Center),
    ("guide", "안내", Region::Center),
    ("output", "출력", Region::Bottom),
    ("problems", "문제", Region::Bottom),
];

/// The views the shell built for `PANELS`, by panel id.
struct Views(Vec<(&'static str, Entity<TestView>)>);

impl Views {
    fn focus(&self, h: &mut ShellHarness, id: &str) -> FocusHandle {
        let (_, view) = self.0.iter().find(|(panel, _)| *panel == id).unwrap();
        h.cx.update(|_, cx| view.read(cx).focus.clone())
    }
}

/// A shell with `PANELS`; the bottom region starts open when `bottom`.
fn bench(cx: &mut TestAppContext, bottom: bool) -> (ShellHarness, Views) {
    let mut saved = LayoutState::default();
    saved.regions[BOTTOM].open = bottom;
    let made = Rc::new(RefCell::new(Vec::new()));
    let sink = made.clone();
    let h = ShellHarness::new(cx, Some(saved), move |registry, _| {
        for (id, title, region) in PANELS {
            let sink = sink.clone();
            registry
                .add_panel(Panel::new(id, title, region, move |_, cx| {
                    let view = TestView::new(title, cx);
                    sink.borrow_mut().push((id, view.clone()));
                    view
                }))
                .unwrap();
        }
    });
    let views = Views(made.borrow().clone());
    (h, views)
}

/// Whether focus is on the region that shows the panel whose view has `panel`: the focused
/// handle holds that view, is not that view's own, and holds none of `elsewhere`.
fn focus_on_region_of(
    h: &mut ShellHarness,
    panel: &FocusHandle,
    elsewhere: &[&FocusHandle],
) -> bool {
    h.cx.update(|window, cx| {
        window.focused(cx).is_some_and(|focused| {
            focused != *panel
                && focused.contains(panel, window)
                && elsewhere
                    .iter()
                    .all(|other| !focused.contains(other, window))
        })
    })
}

fn activate(h: &mut ShellHarness, id: &str, focus: bool) -> Result<(), ShellError> {
    let answer = h.update(|shell, window, cx| shell.activate_panel(id, focus, window, cx));
    h.draw();
    h.draw();
    answer
}

fn shown(h: &mut ShellHarness, region: usize) -> Option<SharedString> {
    h.frame().active_panels[region].clone()
}

/// Catches an `activate_panel` that leaves the region closed, makes another panel active,
/// leaves focus where it was, or reports the change more than once or not at all.
#[gpui::test]
fn a_panel_of_a_closed_region_opens_it_becomes_active_and_takes_focus(cx: &mut TestAppContext) {
    let (mut h, views) = bench(cx, false);
    let files = views.focus(&mut h, "files");
    let problems = views.focus(&mut h, "problems");
    let doc = open(&mut h, "doc-1", "시험.hbt", false);
    assert_eq!(h.frame().regions[BOTTOM], None);
    let shell = h.shell.clone();
    let changes = h.record::<_, LayoutChanged>(&shell);
    let events = h.record::<_, TabEvent>(&shell);
    assert_eq!(activate(&mut h, "problems", true), Ok(()));
    let state = h.read(|shell, _| shell.state());
    assert!(state.regions[BOTTOM].open);
    assert_eq!(
        state.regions[BOTTOM].active_panel.as_deref(),
        Some("problems")
    );
    assert_eq!(changes.take(), [LayoutChanged { state }]);
    assert!(h.frame().regions[BOTTOM].is_some());
    assert_eq!(shown(&mut h, BOTTOM).as_deref(), Some("problems"));
    assert!(focus_on_region_of(&mut h, &problems, &[&files, &doc.focus]));
    // The center is as it was.
    assert_eq!(events.take(), []);
    assert_eq!(h.read(|shell, _| shell.active_tab()), Some(doc.id.clone()));
}

/// The header names the one visible panel. Each status icon opens its panel, and pressing
/// the active icon closes its region while preserving the last selection.
#[gpui::test]
fn each_status_icon_selects_its_panel_and_repeating_it_closes_the_region(cx: &mut TestAppContext) {
    let (mut h, views) = bench(cx, true);
    let files = views.focus(&mut h, "files");
    let problems = views.focus(&mut h, "problems");
    assert_eq!(shown(&mut h, BOTTOM).as_deref(), Some("output"));
    let shell = h.shell.clone();
    let changes = h.record::<_, LayoutChanged>(&shell);
    assert_eq!(activate(&mut h, "problems", true), Ok(()));
    let state = h.read(|shell, _| shell.state());
    assert_eq!(
        state.regions[BOTTOM].active_panel.as_deref(),
        Some("problems")
    );
    assert_eq!(changes.take(), [LayoutChanged { state }]);
    assert_eq!(shown(&mut h, BOTTOM).as_deref(), Some("problems"));
    assert!(focus_on_region_of(&mut h, &problems, &[&files]));
    assert!(h.bounds("shell-dock-header-problems").is_some());
    assert!(h.bounds("shell-dock-header-output").is_none());
    let click = |h: &mut ShellHarness, selector: &'static str| {
        let button = h.bounds(selector).unwrap();
        h.cx.simulate_click(button.center(), Modifiers::none());
        h.draw();
    };
    click(&mut h, "shell-dock-button-output");
    assert_eq!(shown(&mut h, BOTTOM).as_deref(), Some("output"));
    assert!(h.bounds("shell-dock-header-problems").is_none());
    assert!(h.bounds("shell-dock-header-output").is_some());
    click(&mut h, "shell-dock-button-output");
    assert!(h.frame().regions[BOTTOM].is_none());
    assert_eq!(
        h.read(|s, _| s.state()).regions[BOTTOM]
            .active_panel
            .as_deref(),
        Some("output")
    );
    click(&mut h, "shell-dock-button-problems");
    assert_eq!(shown(&mut h, BOTTOM).as_deref(), Some("problems"));
    assert!(h.bounds("shell-dock-header-problems").is_some());
}

#[gpui::test]
fn replacing_the_focused_panel_releases_its_hidden_focus(cx: &mut TestAppContext) {
    let (mut h, views) = bench(cx, true);
    let output = views.focus(&mut h, "output");
    let problems = views.focus(&mut h, "problems");
    h.focus(&output);
    assert_eq!(activate(&mut h, "problems", false), Ok(()));
    assert!(focus_on_region_of(&mut h, &problems, &[&output]));
}

/// Catches a change or a report for the panel that is active already, and a focus that does
/// not move to it, or moves without `focus`.
#[gpui::test]
fn the_active_panel_again_changes_nothing_and_moves_focus_only(cx: &mut TestAppContext) {
    let (mut h, views) = bench(cx, true);
    let files = views.focus(&mut h, "files");
    let output = views.focus(&mut h, "output");
    let doc = open(&mut h, "doc-1", "시험.hbt", false);
    let shell = h.shell.clone();
    let changes = h.record::<_, LayoutChanged>(&shell);
    let before = (h.read(|shell, _| shell.state()), h.frame());
    assert_eq!(activate(&mut h, "output", false), Ok(()));
    assert!(h.is_focused(&doc.focus));
    assert_eq!((h.read(|shell, _| shell.state()), h.frame()), before);
    assert_eq!(activate(&mut h, "output", true), Ok(()));
    assert!(focus_on_region_of(&mut h, &output, &[&files, &doc.focus]));
    assert_eq!(h.read(|shell, _| shell.state()), before.0);
    assert_eq!(changes.take(), []);
}

/// Catches an `activate_panel(id, false)` that moves focus.
#[gpui::test]
fn without_focus_the_panel_shows_and_focus_stays(cx: &mut TestAppContext) {
    let (mut h, views) = bench(cx, false);
    let files = views.focus(&mut h, "files");
    open(&mut h, "doc-1", "시험.hbt", false);
    h.focus(&files);
    let shell = h.shell.clone();
    let changes = h.record::<_, LayoutChanged>(&shell);
    assert_eq!(activate(&mut h, "problems", false), Ok(()));
    let state = h.read(|shell, _| shell.state());
    assert!(state.regions[BOTTOM].open);
    assert_eq!(changes.take(), [LayoutChanged { state }]);
    assert_eq!(shown(&mut h, BOTTOM).as_deref(), Some("problems"));
    assert!(h.is_focused(&files));
}

/// Catches a center panel that stays behind an active document tab, is not made the end of
/// the history (46.3), or keeps focus in the document no longer drawn.
#[gpui::test]
fn a_center_panel_over_a_document_tab_becomes_the_entry_and_the_end_of_the_history(
    cx: &mut TestAppContext,
) {
    let (mut h, views) = bench(cx, false);
    let files = views.focus(&mut h, "files");
    let guide = views.focus(&mut h, "guide");
    let welcome = views.focus(&mut h, "welcome");
    let a = open(&mut h, "doc-a", "가.hbt", false);
    let b = open(&mut h, "doc-b", "나.hbt", false);
    let shell = h.shell.clone();
    let changes = h.record::<_, LayoutChanged>(&shell);
    let events = h.record::<_, TabEvent>(&shell);
    assert_eq!(activate(&mut h, "guide", true), Ok(()));
    assert_eq!(h.read(|shell, _| shell.active_tab()), None);
    assert_eq!(shown(&mut h, CENTER).as_deref(), Some("guide"));
    let state = h.read(|shell, _| shell.state());
    assert_eq!(state.regions[CENTER].active_panel.as_deref(), Some("guide"));
    assert_eq!(changes.take(), [LayoutChanged { state }]);
    assert!(focus_on_region_of(&mut h, &guide, &[&files]));
    assert_eq!(events.take(), []);
    // The panel is the end of the history: after `doc-a` is active and closes, the panel
    // shows again, not `doc-b`.
    h.update(|shell, window, cx| shell.activate_tab(&a.id, window, cx))
        .unwrap();
    h.update(|shell, window, cx| shell.discard_tab(&a.id, window, cx))
        .unwrap();
    h.draw();
    assert_eq!(h.read(|shell, _| shell.active_tab()), None);
    assert_eq!(shown(&mut h, CENTER).as_deref(), Some("guide"));
    // Without `focus`, focus does not stay in a document tab no longer drawn: it goes to the
    // center, which shows the panel (46.4).
    h.update(|shell, window, cx| shell.activate_tab(&b.id, window, cx))
        .unwrap();
    h.draw();
    assert!(h.is_focused(&b.focus));
    assert_eq!(activate(&mut h, "welcome", false), Ok(()));
    assert_eq!(shown(&mut h, CENTER).as_deref(), Some("welcome"));
    assert!(!h.contains_focus(&b.focus));
    assert!(focus_on_region_of(&mut h, &welcome, &[&files]));
}

/// Catches a region hidden for want of space that `activate_panel` leaves closed, or that
/// takes focus while it is not drawn.
#[gpui::test]
fn a_region_without_room_opens_hidden_and_focus_stays(cx: &mut TestAppContext) {
    let (mut h, _) = bench(cx, false);
    let doc = open(&mut h, "doc-1", "시험.hbt", false);
    // The center fits and the bottom region does not (`Layout` needs 17 rem and the one-DIP separator).
    h.resize(size(px(1280.), px(286.)));
    h.draw();
    assert!(!h.frame().too_small);
    assert!(h.is_focused(&doc.focus));
    let shell = h.shell.clone();
    let changes = h.record::<_, LayoutChanged>(&shell);
    assert_eq!(activate(&mut h, "problems", true), Ok(()));
    let state = h.read(|shell, _| shell.state());
    assert!(state.regions[BOTTOM].open);
    assert_eq!(
        state.regions[BOTTOM].active_panel.as_deref(),
        Some("problems")
    );
    assert_eq!(changes.take(), [LayoutChanged { state }]);
    assert_eq!(
        h.read(|shell, _| shell.layout().visibility[BOTTOM]),
        Visibility::SpaceLimited
    );
    assert_eq!(h.frame().regions[BOTTOM], None);
    assert!(h.bounds("text:공간 부족").is_some());
    assert!(h.bounds("shell-dock-selected-problems").is_none());
    assert!(h.is_focused(&doc.focus));
    h.resize(size(px(1280.), px(800.)));
    h.draw();
    assert!(h.bounds("shell-dock-selected-problems").is_some());
    assert!(h.bounds("text:공간 부족").is_none());
}

/// Catches a refusal in another order, an id of a document tab taken for a panel, and a
/// refusal that changes something.
#[gpui::test]
fn an_unknown_id_and_a_shown_layer_are_refused_in_that_order(cx: &mut TestAppContext) {
    let (mut h, _) = bench(cx, false);
    let doc = open(&mut h, "doc-1", "시험.hbt", false);
    let shell = h.shell.clone();
    let changes = h.record::<_, LayoutChanged>(&shell);
    let before = (h.read(|shell, _| shell.state()), h.frame());
    let unknown = |id: &str| Err(ShellError::UnknownPanel(SharedString::from(id.to_owned())));
    for focus in [true, false] {
        assert_eq!(activate(&mut h, "nothing", focus), unknown("nothing"));
        assert_eq!(activate(&mut h, "doc-1", focus), unknown("doc-1"));
    }
    assert_eq!((h.read(|shell, _| shell.state()), h.frame()), before);
    assert!(h.is_focused(&doc.focus));
    assert_eq!(
        h.update(|shell, window, cx| shell.toggle_palette(window, cx)),
        Ok(())
    );
    h.draw();
    let picker = h.read(|shell, cx| shell.palette().unwrap().focus_handle(cx));
    for focus in [true, false] {
        assert_eq!(activate(&mut h, "nothing", focus), unknown("nothing"));
        assert_eq!(
            activate(&mut h, "problems", focus),
            Err(ShellError::OverlayOpen)
        );
    }
    assert!(h.contains_focus(&picker));
    assert_eq!(h.read(|shell, _| shell.state()), before.0);
    assert_eq!(h.frame().regions[BOTTOM], None);
    assert_eq!(changes.take(), []);
}
