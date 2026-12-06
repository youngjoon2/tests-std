//! The workbench of package UXR-WORK (ADR 0071 decision 5; `ux.md` 1 「패널 옮기기와 영역
//! 최대화」): moving a panel between the left, the right and the bottom, the place kept in the
//! layout state of version 2, and the maximized area, which is not kept.
//!
//! The shell of these tests has a left panel `files`, a center panel `welcome`, two bottom
//! panels `output` and `monitor`, and a right panel `command`.
//
// Headless GPUI window, key and focus APIs: Apache-2.0 sources listed in ../../NOTICE.md.

use crate::support::{ShellHarness, TestView};
use gpui::{Entity, FocusHandle, Modifiers, TestAppContext};
use hbs_shell::{
    AREA_MAXIMIZE, LayoutChanged, LayoutState, OneLine, PANEL_MOVE_BOTTOM, PANEL_MOVE_LEFT,
    PANEL_MOVE_RIGHT, Panel, PanelPlace, PreparedLayout, Rect, Region, STATE_VERSION, ShellError,
    StateError, UNAVAILABLE_NO_AREA_FOCUS, UNAVAILABLE_NO_PANEL_FOCUS, UNAVAILABLE_SAME_REGION,
    Visibility, layout_from_text, layout_to_text,
};
use std::{cell::RefCell, rc::Rc};

const PANELS: [(&str, &str, Region); 5] = [
    ("files", "파일", Region::Left),
    ("welcome", "시작", Region::Center),
    ("output", "출력", Region::Bottom),
    ("monitor", "모니터", Region::Bottom),
    ("command", "명령", Region::Right),
];

const DISPLAY: Rect = Rect::new(0., 0., 1920., 1080.);

type Views = Rc<RefCell<Vec<(&'static str, Entity<TestView>)>>>;

/// A shell with `PANELS` over `saved` (every region open when `None`).
fn bench(cx: &mut TestAppContext, saved: Option<LayoutState>) -> (ShellHarness, Views) {
    let mut saved = saved.unwrap_or_default();
    for region in &mut saved.regions {
        region.open = true;
    }
    let made: Views = Rc::new(RefCell::new(Vec::new()));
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
    (h, made)
}

fn focus_of(h: &mut ShellHarness, views: &Views, id: &str) -> FocusHandle {
    let view = views
        .borrow()
        .iter()
        .find(|(panel, _)| *panel == id)
        .map(|(_, view)| view.clone())
        .unwrap();
    h.cx.update(|_, cx| view.read(cx).focus.clone())
}

/// Whether the focused handle is a region's that holds the view of `panel`.
fn region_focus_holds(h: &mut ShellHarness, panel: &FocusHandle) -> bool {
    h.cx.update(|window, cx| {
        window
            .focused(cx)
            .is_some_and(|focused| focused != *panel && focused.contains(panel, window))
    })
}

fn shown(h: &mut ShellHarness, region: Region) -> Option<String> {
    h.frame().active_panels[region.index()]
        .as_ref()
        .map(ToString::to_string)
}

/// Why the workbench's command `id` cannot run now, in Korean; `None` while it can.
fn reason(h: &mut ShellHarness, id: &str) -> Option<String> {
    let context = h.read(|shell, _| shell.command_context());
    match hbs_shell::workbench_availability(id, &context).unwrap() {
        hbs_shell::Availability::Available => None,
        hbs_shell::Availability::Unavailable(reason) => {
            Some(reason.text_in(hbs_ui::UiLanguage::Korean).to_owned())
        }
    }
}

fn run(h: &mut ShellHarness, id: &str) -> Result<(), ShellError> {
    let answer = h.update(|shell, window, cx| shell.run_workbench_command(id, window, cx));
    h.draw();
    h.draw();
    answer
}

/// Catches a move that leaves the panel where it was, does not show it in the new region, leaves
/// the old region showing it or closes a region that still has a panel, does not keep the place
/// in the layout state, reports it more than once, or puts the status switch in the old group.
/// Then a shell started from the kept state shows the panel in the right region: the moved
/// monitor beside the run's output (ACC-7.37).
#[gpui::test]
fn a_moved_panel_is_shown_in_its_new_region_and_a_restarted_shell_keeps_it(
    cx_a: &mut TestAppContext,
    cx_b: &mut TestAppContext,
) {
    let (mut h, views) = bench(cx_a, None);
    let shell = h.shell.clone();
    let changes = h.record::<_, LayoutChanged>(&shell);
    let monitor = focus_of(&mut h, &views, "monitor");
    assert_eq!(
        h.update(|shell, window, cx| shell.activate_panel("monitor", true, window, cx)),
        Ok(())
    );
    h.draw();
    changes.take();
    assert_eq!(
        h.update(|shell, window, cx| shell.move_panel("monitor", Region::Right, window, cx)),
        Ok(())
    );
    h.draw();
    h.draw();
    assert_eq!(shown(&mut h, Region::Right).as_deref(), Some("monitor"));
    assert_eq!(shown(&mut h, Region::Bottom).as_deref(), Some("output"));
    assert!(h.frame().regions[Region::Bottom.index()].is_some());
    // The focus was on the region the panel left: it is on the region that shows it now.
    assert!(region_focus_holds(&mut h, &monitor));
    let state = h.read(|shell, _| shell.state());
    assert_eq!(
        state.places,
        [PanelPlace {
            panel: "monitor".into(),
            region: Region::Right
        }]
    );
    assert_eq!(
        changes.take(),
        [LayoutChanged {
            state: state.clone()
        }]
    );
    assert_eq!(
        h.read(|shell, _| shell.panel_region("monitor")),
        Some(Region::Right)
    );
    // The switch stands after the bottom's: right of the output's switch.
    let output = h.bounds("shell-dock-button-output").unwrap();
    let moved = h.bounds("shell-dock-button-monitor").unwrap();
    let command = h.bounds("shell-dock-button-command").unwrap();
    assert!(output.origin.x < command.origin.x && command.origin.x < moved.origin.x);
    // The kept text reads back to the state; a restarted shell places the panel there.
    let text = layout_to_text(&state);
    assert_eq!(layout_from_text(&text), Ok(state.clone()));
    drop(h);
    let (mut b, _) = bench(cx_b, Some(layout_from_text(&text).unwrap()));
    assert_eq!(
        b.read(|shell, _| shell.panel_region("monitor")),
        Some(Region::Right)
    );
    assert_eq!(shown(&mut b, Region::Right).as_deref(), Some("monitor"));
    assert_eq!(b.read(|shell, _| shell.state().places), state.places);
}

/// Catches a region that stays open with no panel after its last panel left, a move back home
/// that keeps a place, and a refusal that changes anything.
#[gpui::test]
fn the_last_panel_leaving_closes_its_region_and_moves_are_refused_as_the_contract_says(
    cx: &mut TestAppContext,
) {
    let (mut h, _) = bench(cx, None);
    let shell = h.shell.clone();
    let changes = h.record::<_, LayoutChanged>(&shell);
    let mv = |h: &mut ShellHarness, id: &str, to: Region| {
        let answer = h.update(|shell, window, cx| shell.move_panel(id, to, window, cx));
        h.draw();
        h.draw();
        answer
    };
    assert_eq!(mv(&mut h, "command", Region::Left), Ok(()));
    let state = h.read(|shell, _| shell.state());
    assert!(!state.regions[Region::Right.index()].open);
    assert_eq!(state.regions[Region::Right.index()].active_panel, None);
    assert_eq!(h.frame().regions[Region::Right.index()], None);
    assert_eq!(shown(&mut h, Region::Left).as_deref(), Some("command"));
    changes.take();
    let before = h.read(|shell, _| shell.state());
    assert_eq!(
        mv(&mut h, "command", Region::Left),
        Err(ShellError::Unavailable {
            id: PANEL_MOVE_LEFT.into(),
            reason: OneLine::bilingual("already in this area", UNAVAILABLE_SAME_REGION).unwrap()
        })
    );
    assert_eq!(
        mv(&mut h, "welcome", Region::Left),
        Err(ShellError::PanelNotMovable("welcome".into()))
    );
    assert_eq!(
        mv(&mut h, "files", Region::Auxiliary),
        Err(ShellError::PanelNotMovable("files".into()))
    );
    assert_eq!(
        mv(&mut h, "nothing", Region::Left),
        Err(ShellError::UnknownPanel("nothing".into()))
    );
    h.update(|shell, window, cx| shell.toggle_palette(window, cx).unwrap());
    assert_eq!(
        mv(&mut h, "files", Region::Bottom),
        Err(ShellError::OverlayOpen)
    );
    h.update(|shell, window, cx| shell.toggle_palette(window, cx).unwrap());
    assert_eq!(h.read(|shell, _| shell.state()), before);
    assert_eq!(changes.take(), []);
    // Home again: no place is kept.
    assert_eq!(mv(&mut h, "command", Region::Right), Ok(()));
    assert_eq!(h.read(|shell, _| shell.state().places), []);
}

/// Catches move commands that ignore the focused panel, a move to the panel's own region that
/// runs, and a command that runs while no movable panel has the focus (the reasons of `ux.md` 1).
#[gpui::test]
fn the_move_commands_move_the_focused_panel_and_say_why_they_cannot(cx: &mut TestAppContext) {
    let (mut h, views) = bench(cx, None);
    let welcome = focus_of(&mut h, &views, "welcome");
    h.focus(&welcome);
    h.draw();
    for id in [PANEL_MOVE_LEFT, PANEL_MOVE_RIGHT, PANEL_MOVE_BOTTOM] {
        assert_eq!(
            reason(&mut h, id).as_deref(),
            Some(UNAVAILABLE_NO_PANEL_FOCUS),
            "{id}"
        );
    }
    let output = focus_of(&mut h, &views, "output");
    h.focus(&output);
    h.draw();
    assert_eq!(
        reason(&mut h, PANEL_MOVE_BOTTOM).as_deref(),
        Some(UNAVAILABLE_SAME_REGION)
    );
    assert_eq!(reason(&mut h, PANEL_MOVE_LEFT), None);
    assert_eq!(run(&mut h, PANEL_MOVE_LEFT), Ok(()));
    assert_eq!(
        h.read(|shell, _| shell.panel_region("output")),
        Some(Region::Left)
    );
    assert_eq!(shown(&mut h, Region::Bottom).as_deref(), Some("monitor"));
    assert!(h.contains_focus(&output));
    assert_eq!(
        reason(&mut h, PANEL_MOVE_LEFT).as_deref(),
        Some(UNAVAILABLE_SAME_REGION)
    );
}

/// Catches a More menu without the moves, a move entry for the region the panel is in that is
/// on, and an entry that does not move the panel.
#[gpui::test]
fn the_more_menu_moves_the_panel_and_its_own_region_is_off(cx: &mut TestAppContext) {
    let (mut h, _) = bench(cx, None);
    let at = h.bounds("shell-panel-menu-command").unwrap().center();
    h.cx.simulate_click(at, Modifiers::none());
    h.draw();
    let menu = h.read(|shell, _| shell.active_panel_menu_for_test(Region::Right).unwrap());
    let entries = h.cx.update(|_, cx| menu.read(cx).entries().to_vec());
    let labels: Vec<(String, bool)> = entries
        .iter()
        .map(|entry| (entry.label().to_owned(), !entry.is_enabled()))
        .collect();
    assert_eq!(
        labels,
        [
            ("왼쪽으로 옮기기".to_owned(), false),
            ("오른쪽으로 옮기기".to_owned(), true),
            ("아래로 옮기기".to_owned(), false),
            ("패널 닫기".to_owned(), false),
        ]
    );
    let at = h.bounds("text:아래로 옮기기").unwrap().center();
    h.cx.simulate_click(at, Modifiers::none());
    h.draw();
    h.draw();
    assert_eq!(
        h.read(|shell, _| shell.panel_region("command")),
        Some(Region::Bottom)
    );
    assert_eq!(shown(&mut h, Region::Bottom).as_deref(), Some("command"));
}

/// Catches a maximize that leaves other regions drawn, hides the status bar or the safety
/// button, swallows the safety key, is kept in the layout state, or does not end by the same
/// command, by its header button or by showing a panel of another area; and a maximize that
/// runs while no area has the focus (ACC-7.37).
#[gpui::test]
fn a_maximized_area_keeps_the_status_bar_and_the_safety_key_and_is_not_kept(
    cx: &mut TestAppContext,
) {
    let app = crate::dialog::app_key(cx);
    let (mut h, views) = bench(cx, None);
    h.update(|shell, window, cx| shell.set_safety_offered(true, window, cx));
    h.draw();
    let shell = h.shell.clone();
    let changes = h.record::<_, LayoutChanged>(&shell);
    // The focus in the status bar: no area to maximize, no panel to move.
    let status = h.read(|shell, _| shell.status_focus_for_test());
    h.focus(&status);
    h.draw();
    assert_eq!(
        reason(&mut h, AREA_MAXIMIZE).as_deref(),
        Some(UNAVAILABLE_NO_AREA_FOCUS)
    );
    assert_eq!(
        reason(&mut h, PANEL_MOVE_LEFT).as_deref(),
        Some(UNAVAILABLE_NO_PANEL_FOCUS)
    );
    let before = h.read(|shell, _| shell.state());
    let output = focus_of(&mut h, &views, "output");
    h.focus(&output);
    h.draw();
    assert_eq!(run(&mut h, AREA_MAXIMIZE), Ok(()));
    let frame = h.frame();
    let layout = h.read(|shell, _| shell.layout());
    assert_eq!(frame.regions[Region::Bottom.index()], Some(layout.body));
    for region in [Region::Left, Region::Center, Region::Right] {
        assert_eq!(frame.regions[region.index()], None, "{region:?}");
        assert_eq!(
            layout.visibility[region.index()],
            Visibility::BehindMaximized
        );
    }
    assert!(frame.status.is_some());
    assert_eq!(
        h.read(|shell, _| shell.maximized_area()),
        Some(Region::Bottom)
    );
    assert!(h.bounds("shell-maximized-button").is_some());
    // 「안전 상태로」 stands first, before every panel switch (`ux.md` 1, 2.2).
    let safe = h.bounds("shell-safe-first").unwrap();
    for selector in [
        "shell-dock-button-files",
        "shell-dock-button-output",
        "shell-dock-button-monitor",
        "shell-dock-button-command",
    ] {
        let switch = h.bounds(selector).unwrap();
        assert!(safe.origin.x < switch.origin.x, "{selector}");
    }
    let status = frame.status.unwrap();
    let top: f32 = safe.origin.y.into();
    assert!(top >= status.y, "the button is in the status bar");
    h.key("ctrl-shift-f12");
    assert_eq!(app.get(), 1);
    assert!(h.contains_focus(&output));
    assert_eq!(h.read(|shell, _| shell.state()), before);
    assert_eq!(changes.take(), []);
    // The header button goes back.
    let at = h.bounds("shell-maximized-button").unwrap().center();
    h.cx.simulate_click(at, Modifiers::none());
    h.draw();
    h.draw();
    assert_eq!(h.read(|shell, _| shell.maximized_area()), None);
    assert!(h.frame().regions[Region::Left.index()].is_some());
    // The command again, then a panel of another area ends it.
    h.focus(&output);
    assert_eq!(run(&mut h, AREA_MAXIMIZE), Ok(()));
    assert_eq!(
        h.read(|shell, _| shell.maximized_area()),
        Some(Region::Bottom)
    );
    assert_eq!(
        h.update(|shell, window, cx| shell.activate_panel("files", true, window, cx)),
        Ok(())
    );
    h.draw();
    h.draw();
    assert_eq!(h.read(|shell, _| shell.maximized_area()), None);
    assert!(h.frame().regions[Region::Bottom.index()].is_some());
    assert_eq!(h.read(|shell, _| shell.state()), before);
}

/// Catches a status switch of a panel behind the maximized area that closes its region instead
/// of showing it.
#[gpui::test]
fn a_switch_of_a_panel_behind_the_maximized_area_shows_it(cx: &mut TestAppContext) {
    let (mut h, views) = bench(cx, None);
    let output = focus_of(&mut h, &views, "output");
    h.focus(&output);
    h.draw();
    assert_eq!(run(&mut h, AREA_MAXIMIZE), Ok(()));
    let at = h.bounds("shell-dock-button-files").unwrap().center();
    h.cx.simulate_click(at, Modifiers::none());
    h.draw();
    h.draw();
    assert_eq!(h.read(|shell, _| shell.maximized_area()), None);
    assert!(h.read(|shell, _| shell.state().regions[Region::Left.index()].open));
    assert_eq!(shown(&mut h, Region::Left).as_deref(), Some("files"));
}

/// Catches a place in the center or the auxiliary region, an empty panel id or a panel placed
/// twice being taken, and a version-1 text being read (package UXR-WORK: version 2).
#[test]
fn a_place_that_is_not_movable_or_listed_twice_is_refused() {
    assert_eq!(STATE_VERSION, 2);
    let place = |panel: &str, region| PanelPlace {
        panel: panel.into(),
        region,
    };
    for (places, refused) in [
        (vec![place("a", Region::Center)], "a"),
        (vec![place("a", Region::Auxiliary)], "a"),
        (vec![place(" ", Region::Left)], " "),
        (
            vec![place("a", Region::Left), place("a", Region::Right)],
            "a",
        ),
    ] {
        let state = LayoutState {
            places,
            ..LayoutState::default()
        };
        assert_eq!(
            state.validate(),
            Err(StateError::PanelPlace(refused.into()))
        );
        let prepared = PreparedLayout::prepare(Some(state.clone()), &[DISPLAY]).unwrap();
        assert_eq!(prepared.rejected.as_ref().unwrap().original, state);
        assert_eq!(prepared.state(), &LayoutState::default());
    }
    let state = LayoutState {
        places: vec![place("a", Region::Left), place("b", Region::Bottom)],
        ..LayoutState::default()
    };
    assert_eq!(state.validate(), Ok(()));
    // A text of version 1 (the shape without places) is another version.
    let mut old = layout_to_text(&LayoutState::default());
    old = old.replacen(":2,", ":1,", 1);
    assert!(matches!(
        layout_from_text(&old),
        Err(hbs_shell::LayoutTextError::Version { found }) if found == "1"
    ));
}
