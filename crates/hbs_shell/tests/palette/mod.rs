//! The command palette: opening and closing keys, filtering, running after the palette closed, availability (S1-CG plan 1.3; package S1-G2).
//!
//! The wave-2 palette cell of plan 1.3, through the public surface: the picker the shell
//! shows (`Shell::palette`), its frame record and its `Confirmed` events, and
//! `Shell::run_command`. The copy and evidence tests of `KEYMAP` (plan G-3) are in the module
//! `fixture`; here every row of the hand-written table is pressed and does its action.

use crate::support::{ShellHarness, ShellSlot, TestView, shell_command};
use crate::tabs::{Doc, open, tab_id};
use gpui::{
    Entity, EntityInputHandler, FocusHandle, Focusable, Modifiers, SharedString, TestAppContext,
};
use hbs_shell::{
    Availability, COMMAND_TAB_CLOSE, COMMAND_TAB_NEXT, COMMAND_TAB_PREVIOUS, COMMAND_TAB_SAVE,
    Command, CommandContext, DocumentTab, OneLine, Panel, Rect, Region, Registry, Shell,
    ShellAction, ShellError, ShellOverlay, TabEvent, TabId, UNAVAILABLE_NO_DOCUMENT_TAB,
    UNAVAILABLE_NO_OTHER_TAB,
    fixtures::{PaletteCase, expected_keymap_stage3, palette_cases},
};
use hbs_ui::picker::{Picker, PickerContent, PickerEvent};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

/// A shell with `center` registered center panels and, when `left`, one left panel; the
/// commands come from `commands`. Also gives the views of the panels (center first) and the
/// center region's focus handle, which the shell focuses when it starts.
fn build(
    cx: &mut TestAppContext,
    center: usize,
    left: bool,
    commands: impl FnOnce(&mut Registry) + 'static,
) -> (ShellHarness, Vec<Entity<TestView>>, FocusHandle) {
    let views = Rc::new(RefCell::new(Vec::new()));
    let made = views.clone();
    let mut h = ShellHarness::new(cx, None, move |registry, _| {
        let panels = (0..center)
            .map(|i| (format!("panel-{i}"), format!("패널 {i}"), Region::Center))
            .chain(left.then(|| ("left".to_owned(), "왼쪽".to_owned(), Region::Left)));
        for (id, title, region) in panels {
            let made = made.clone();
            registry
                .add_panel(Panel::new(id, title.clone(), region, move |_, cx| {
                    let view = TestView::new(title, cx);
                    made.borrow_mut().push(view.clone());
                    view
                }))
                .unwrap();
        }
        commands(registry);
    });
    let center_focus = h.cx.update(|window, cx| window.focused(cx)).unwrap();
    let views = views.borrow().clone();
    (h, views, center_focus)
}

fn focus_of(h: &mut ShellHarness, view: &Entity<TestView>) -> FocusHandle {
    h.cx.update(|_, cx| view.read(cx).focus.clone())
}

fn overlay(h: &mut ShellHarness) -> Option<ShellOverlay> {
    h.read(|shell, _| shell.overlay())
}

fn active_tab(h: &mut ShellHarness) -> Option<TabId> {
    h.read(|shell, _| shell.active_tab())
}

fn picker(h: &mut ShellHarness) -> Entity<Picker> {
    h.read(|shell, _| shell.palette()).unwrap()
}

fn picker_focus(h: &mut ShellHarness) -> FocusHandle {
    let picker = picker(h);
    h.cx.update(|_, cx| picker.focus_handle(cx))
}

/// Opens the palette with `toggle_palette` and draws.
fn show(h: &mut ShellHarness) -> Entity<Picker> {
    assert_eq!(
        h.update(|shell, window, cx| shell.toggle_palette(window, cx)),
        Ok(())
    );
    h.draw();
    picker(h)
}

/// Gives the query field `text` through its input handler, as an input method's result or
/// typed text does, and draws.
fn type_text(h: &mut ShellHarness, text: &str) {
    let picker = picker(h);
    let input = h.cx.update(|_, cx| picker.read(cx).input());
    h.cx.update(|window, cx| {
        input.update(cx, |input, cx| {
            input.replace_text_in_range(None, text, window, cx)
        })
    });
    h.draw();
}

/// Opens the palette and gives it `query`.
fn show_with(h: &mut ShellHarness, query: &str) -> Entity<Picker> {
    let picker = show(h);
    if !query.is_empty() {
        type_text(h, query);
    }
    picker
}

/// The rows of the last paint as `(index, disabled)`, in order.
fn listed(h: &mut ShellHarness, picker: &Entity<Picker>) -> Vec<(usize, bool)> {
    let mut rows: Vec<_> = h.read(|_, cx| {
        picker
            .read(cx)
            .frame()
            .rows
            .iter()
            .map(|row| (row.index, row.disabled))
            .collect()
    });
    rows.sort_unstable();
    rows
}

fn active_index(h: &mut ShellHarness, picker: &Entity<Picker>) -> Option<usize> {
    h.read(|_, cx| picker.read(cx).active_index())
}

fn confirmed(events: Vec<PickerEvent>) -> Vec<(usize, SharedString)> {
    events
        .into_iter()
        .filter_map(|event| match event {
            PickerEvent::Confirmed { index, id } => Some((index, id)),
            _ => None,
        })
        .collect()
}

/// A command whose run counts and whose check answers what `available` holds.
fn counted(
    id: &'static str,
    title: &'static str,
    runs: &Rc<Cell<usize>>,
    available: &Rc<Cell<bool>>,
    reason: &'static str,
) -> Command {
    let runs = runs.clone();
    let available = available.clone();
    Command::new(id, title, move |_, _, _| runs.set(runs.get() + 1)).available_when(move |_, _| {
        if available.get() {
            Availability::Available
        } else {
            Availability::Unavailable(OneLine::new(reason).unwrap())
        }
    })
}

fn unavailable(id: &'static str, reason: &'static str) -> Result<(), ShellError> {
    Err(ShellError::Unavailable {
        id: id.into(),
        reason: OneLine::new(reason).unwrap(),
    })
}

// --- opening and closing ----------------------------------------------------------------

#[gpui::test]
fn ctrl_shift_p_and_f1_open_and_close_the_palette_and_focus_goes_back(cx: &mut TestAppContext) {
    let (mut h, _, _) = build(cx, 1, false, |_| {});
    let a = open(&mut h, "doc-a", "가.hbt", false);
    for (opening, closing) in [
        ("ctrl-shift-p", "ctrl-shift-p"),
        ("f1", "f1"),
        ("f1", "ctrl-shift-p"),
        ("ctrl-shift-p", "escape"),
    ] {
        assert!(!h.key(opening), "{opening}");
        assert_eq!(overlay(&mut h), Some(ShellOverlay::Palette), "{opening}");
        let focus = picker_focus(&mut h);
        assert!(h.is_focused(&focus), "{opening}");
        // The layer covers the window content.
        assert_eq!(h.frame().overlay, Some(Rect::new(0., 0., 1280., 800.)));
        let picker = picker(&mut h);
        assert_eq!(
            h.read(|_, cx| picker.read(cx).frame().content),
            PickerContent::Items
        );
        // An empty query lists the shell's four commands (nothing is registered).
        assert_eq!(listed(&mut h, &picker).len(), 4);
        assert!(!h.key(closing), "{closing}");
        assert_eq!(overlay(&mut h), None, "{closing}");
        assert!(h.read(|shell, _| shell.palette()).is_none());
        assert_eq!(h.frame().overlay, None);
        assert!(h.is_focused(&a.focus), "{opening} {closing}");
    }
    // A press outside the palette's box closes it and reaches nothing beneath the layer:
    // here the panel's tab in the strip.
    show(&mut h);
    let first_tab = h.center_tab(0).bounds.center();
    h.cx.simulate_click(first_tab, Modifiers::none());
    h.draw();
    assert_eq!(overlay(&mut h), None);
    assert_eq!(active_tab(&mut h), Some(a.id.clone()));
    assert!(h.is_focused(&a.focus));
}

#[gpui::test]
fn while_the_palette_is_shown_the_tab_region_and_menu_keys_do_nothing(cx: &mut TestAppContext) {
    let (mut h, _, _) = build(cx, 1, true, |_| {});
    let a = open(&mut h, "doc-a", "가.hbt", false);
    let b = open(&mut h, "doc-b", "나.hbt", false);
    let shell = h.shell.clone();
    let events = h.record::<Shell, TabEvent>(&shell);
    show(&mut h);
    let focus = picker_focus(&mut h);
    // `tab` and `shift-tab` are taken and keep focus in the query field.
    for key in [
        "ctrl-s",
        "ctrl-w",
        "ctrl-f4",
        "ctrl-pagedown",
        "ctrl-pageup",
        "ctrl-alt-right",
        "ctrl-alt-left",
        "ctrl-alt-m",
        "tab",
        "shift-tab",
    ] {
        h.key(key);
        assert_eq!(overlay(&mut h), Some(ShellOverlay::Palette), "{key}");
        assert!(h.is_focused(&focus), "{key}");
    }
    assert!(events.take().is_empty());
    assert_eq!(active_tab(&mut h), Some(b.id.clone()));
    assert_eq!(h.read(|shell, _| shell.tabs()).len(), 2);
    assert!(!h.contains_focus(&a.focus));
}

#[gpui::test]
fn focus_after_the_palette_follows_the_active_entry(cx: &mut TestAppContext) {
    let (mut h, views, _) = build(cx, 1, true, |_| {});
    let left = focus_of(&mut h, &views[1]);
    let a = open(&mut h, "doc-a", "가.hbt", false);
    // The active entry did not change: focus goes back where it was, the left panel.
    h.focus(&left);
    show(&mut h);
    assert!(!h.key("escape"));
    assert!(h.is_focused(&left));
    // A tab opened while the palette is shown does not take focus from it; when the palette
    // closes, focus goes to that tab, which is the active entry now.
    show(&mut h);
    let focus = picker_focus(&mut h);
    let c = open(&mut h, "doc-c", "다.hbt", false);
    assert_eq!(active_tab(&mut h), Some(c.id.clone()));
    assert!(h.is_focused(&focus));
    assert!(!h.key("escape"));
    assert!(h.is_focused(&c.focus));
    // The active tab closed while the palette was shown: focus goes to the entry active now,
    // never to the removed view.
    h.focus(&left);
    show(&mut h);
    h.update(|shell, window, cx| shell.discard_tab(&c.id, window, cx))
        .unwrap();
    h.draw();
    let focus = picker_focus(&mut h);
    assert!(h.is_focused(&focus));
    assert!(!h.key("escape"));
    assert!(h.is_focused(&a.focus));
    assert!(!h.contains_focus(&c.focus));
}

// --- filtering and running ------------------------------------------------------------

/// What a command saw when it ran: its context, whether the overlay was hidden, and whether
/// the view the test named had focus.
type Seen = Rc<RefCell<Vec<(CommandContext, bool, bool)>>>;

#[gpui::test]
fn typed_text_filters_and_enter_runs_after_the_palette_closed_and_focus_is_back(
    cx: &mut TestAppContext,
) {
    let seen: Seen = Rc::default();
    let watched: Rc<RefCell<Option<FocusHandle>>> = Rc::default();
    let slot = ShellSlot::default();
    let (record, focus, shell_slot) = (seen.clone(), watched.clone(), slot.clone());
    let (mut h, _, _) = build(cx, 1, false, move |registry| {
        registry
            .add_command(Command::new(
                "doc.reload",
                "문서: 다시 읽기",
                move |context, window, cx| {
                    let hidden = shell_slot.update(cx, |shell, _| shell.overlay().is_none());
                    let focused = focus
                        .borrow()
                        .as_ref()
                        .is_some_and(|handle| handle.is_focused(window));
                    record.borrow_mut().push((context.clone(), hidden, focused));
                },
            ))
            .unwrap();
        registry
            .add_command(Command::new(
                "view.zoom_in",
                "보기: 글꼴 키우기",
                |_, _, _| panic!("not chosen"),
            ))
            .unwrap();
    });
    slot.fill(&h);
    let a = open(&mut h, "doc-a", "가.hbt", false);
    *watched.borrow_mut() = Some(a.focus.clone());
    assert!(!h.key("ctrl-shift-p"));
    let picker = picker(&mut h);
    // Six rows for the empty query: two registered, four of the shell.
    assert_eq!(listed(&mut h, &picker).len(), 6);
    // Typed keys reach the query field through the window's input handler and filter: only
    // "문서: 다시 읽기" holds 읽기.
    h.cx.simulate_input("읽기");
    h.draw();
    assert_eq!(
        h.read(|_, cx| picker.read(cx).input().read(cx).value().to_owned()),
        "읽기"
    );
    assert_eq!(listed(&mut h, &picker), [(0, false)]);
    assert_eq!(active_index(&mut h, &picker), Some(0));
    // Typing runs nothing.
    assert!(seen.borrow().is_empty());
    let events = h.record::<Picker, PickerEvent>(&picker);
    assert!(!h.key("enter"));
    assert_eq!(confirmed(events.take()), [(0, "doc.reload".into())]);
    assert_eq!(overlay(&mut h), None);
    assert_eq!(
        *seen.borrow(),
        [(
            CommandContext {
                active_tab: Some(a.id.clone()),
                // The document's view is in the center (package UXR-WORK).
                focused_area: Some(hbs_shell::Region::Center),
                // The strip holds a center panel and the tab (package UXR-FIN2).
                strip_entries: 2,
                document_tabs: 1,
                ..Default::default()
            },
            true,
            true
        )]
    );
    assert!(h.is_focused(&a.focus));
    // A query nothing matches shows the empty list.
    show_with(&mut h, "xyz");
    let picker = self::picker(&mut h);
    assert_eq!(
        h.read(|_, cx| picker.read(cx).frame().content),
        PickerContent::Empty
    );
    assert!(listed(&mut h, &picker).is_empty());
    assert!(!h.key("enter"));
    assert_eq!(overlay(&mut h), Some(ShellOverlay::Palette));
    assert_eq!(seen.borrow().len(), 1);
}

#[gpui::test]
fn a_command_that_calls_a_shell_method_runs_without_a_panic(cx: &mut TestAppContext) {
    let slot = ShellSlot::default();
    let opened = Rc::new(Cell::new(0));
    let (act_slot, count) = (slot.clone(), opened.clone());
    let (mut h, _, _) = build(cx, 1, false, move |registry| {
        registry
            .add_command(shell_command(
                "test.open",
                "시험: 문서 열기",
                &act_slot,
                move |shell, window, cx| {
                    count.set(count.get() + 1);
                    let id = tab_id(&format!("opened-{}", count.get()));
                    let view = TestView::new("연 문서", cx);
                    let tab = DocumentTab::new(id, "연 문서.hbt", view, cx);
                    shell.open_tab(tab, window, cx).unwrap();
                },
            ))
            .unwrap();
    });
    slot.fill(&h);
    // Through the palette: the first enabled row is the registered command.
    show(&mut h);
    assert!(!h.key("enter"));
    assert_eq!(opened.get(), 1);
    assert_eq!(active_tab(&mut h), Some(tab_id("opened-1")));
    assert_eq!(overlay(&mut h), None);
    // Without the palette: `run_command` runs after the update that called it.
    let during = h.update(|shell, window, cx| {
        let result = shell.run_command("test.open", window, cx);
        (result, opened.get())
    });
    assert_eq!(during, (Ok(()), 1));
    h.draw();
    assert_eq!(opened.get(), 2);
    assert_eq!(active_tab(&mut h), Some(tab_id("opened-2")));
    assert_eq!(h.read(|shell, _| shell.tabs()).len(), 2);
}

#[gpui::test]
fn an_unavailable_command_is_listed_with_its_reason_and_does_not_run(cx: &mut TestAppContext) {
    let runs = Rc::new(Cell::new(0));
    let (copy, reload) = (Rc::new(Cell::new(false)), Rc::new(Cell::new(true)));
    let registered = (runs.clone(), copy.clone(), reload.clone());
    let (mut h, _, _) = build(cx, 1, false, move |registry| {
        let (runs, copy, reload) = registered;
        registry
            .add_command(counted(
                "doc.save_copy",
                "문서: 사본 저장",
                &runs,
                &copy,
                "사본을 둘 폴더 없음",
            ))
            .unwrap();
        registry
            .add_command(counted(
                "doc.reload",
                "문서: 다시 읽기",
                &runs,
                &reload,
                "읽을 파일 없음",
            ))
            .unwrap();
    });
    let picker = show(&mut h);
    // Registered first; with no document tab and one entry the shell's four are off too.
    assert_eq!(
        listed(&mut h, &picker),
        [
            (0, true),
            (1, false),
            (2, true),
            (3, true),
            (4, true),
            (5, true)
        ]
    );
    // The disabled rows can be neither active nor chosen, by key or by press.
    assert_eq!(active_index(&mut h, &picker), Some(1));
    h.key("down");
    h.key("up");
    assert_eq!(active_index(&mut h, &picker), Some(1));
    let row = h.read(|_, cx| picker.read(cx).frame().rows[0].bounds);
    h.cx.simulate_click(row.center(), Modifiers::none());
    h.draw();
    assert_eq!(overlay(&mut h), Some(ShellOverlay::Palette));
    assert_eq!(runs.get(), 0);
    // The reason of each disabled row, from `run_command`, which refuses at once.
    assert_eq!(
        h.update(|shell, window, cx| shell.run_command("doc.save_copy", window, cx)),
        unavailable("doc.save_copy", "사본을 둘 폴더 없음")
    );
    for id in [COMMAND_TAB_SAVE, COMMAND_TAB_CLOSE] {
        assert_eq!(
            h.update(|shell, window, cx| shell.run_command(id, window, cx)),
            unavailable(id, UNAVAILABLE_NO_DOCUMENT_TAB)
        );
    }
    for id in [COMMAND_TAB_NEXT, COMMAND_TAB_PREVIOUS] {
        assert_eq!(
            h.update(|shell, window, cx| shell.run_command(id, window, cx)),
            unavailable(id, UNAVAILABLE_NO_OTHER_TAB)
        );
    }
    assert_eq!(
        h.update(|shell, window, cx| shell.run_command("doc.unknown", window, cx)),
        Err(ShellError::UnknownCommand("doc.unknown".into()))
    );
    h.draw();
    assert_eq!(runs.get(), 0);
    // A command that cannot run any more when it is chosen does not run: the check is asked
    // again right before, and the list is built anew with every check asked again.
    reload.set(false);
    copy.set(true);
    let events = h.record::<Picker, PickerEvent>(&picker);
    assert!(!h.key("enter"));
    assert_eq!(confirmed(events.take()), [(1, "doc.reload".into())]);
    assert_eq!(runs.get(), 0);
    assert_eq!(overlay(&mut h), Some(ShellOverlay::Palette));
    let picker = self::picker(&mut h);
    assert_eq!(listed(&mut h, &picker)[..2], [(0, false), (1, true)]);
    assert_eq!(active_index(&mut h, &picker), Some(0));
    assert!(!h.key("enter"));
    assert_eq!(runs.get(), 1);
    assert_eq!(overlay(&mut h), None);
}

#[gpui::test]
fn the_checks_get_the_active_tab_when_the_palette_opens_and_before_the_run(
    cx: &mut TestAppContext,
) {
    let checked: Rc<RefCell<Vec<Option<TabId>>>> = Rc::default();
    let ran: Rc<RefCell<Vec<Option<TabId>>>> = Rc::default();
    let (check, run) = (checked.clone(), ran.clone());
    let (mut h, _, _) = build(cx, 1, false, move |registry| {
        registry
            .add_command(
                Command::new(
                    "doc.inspect",
                    "문서: 살펴보기",
                    move |context, _, _| run.borrow_mut().push(context.active_tab.clone()),
                )
                .available_when(move |context, _| {
                    check.borrow_mut().push(context.active_tab.clone());
                    Availability::Available
                }),
            )
            .unwrap();
    });
    show(&mut h);
    assert_eq!(*checked.borrow(), [None]);
    h.key("escape");
    let a = open(&mut h, "doc-a", "가.hbt", false);
    show(&mut h);
    assert_eq!(*checked.borrow(), [None, Some(a.id.clone())]);
    // Typing filters with the answers of the opening; it asks nothing.
    type_text(&mut h, "살펴");
    assert_eq!(checked.borrow().len(), 2);
    assert!(!h.key("enter"));
    assert_eq!(
        *checked.borrow(),
        [None, Some(a.id.clone()), Some(a.id.clone())]
    );
    assert_eq!(*ran.borrow(), [Some(a.id.clone())]);
}

#[gpui::test]
fn hangul_composition_in_the_query_blocks_the_palette_keys(cx: &mut TestAppContext) {
    let runs = Rc::new(Cell::new(0));
    let available = Rc::new(Cell::new(true));
    let registered = (runs.clone(), available.clone());
    let (mut h, _, _) = build(cx, 1, false, move |registry| {
        registry
            .add_command(counted(
                "doc.reload",
                "문서: 다시 읽기",
                &registered.0,
                &registered.1,
                "읽을 파일 없음",
            ))
            .unwrap();
    });
    let picker = show(&mut h);
    let focus = picker_focus(&mut h);
    let input = h.cx.update(|_, cx| picker.read(cx).input());
    h.cx.update(|window, cx| {
        input.update(cx, |input, cx| {
            input.replace_and_mark_text_in_range(None, "ㅎ", Some(1..1), window, cx)
        })
    });
    h.draw();
    assert_eq!(
        h.cx.update(|_, cx| input.read(cx).composition().map(str::to_owned)),
        Some("ㅎ".to_owned())
    );
    let before = active_index(&mut h, &picker);
    for key in [
        "enter",
        "escape",
        "down",
        "up",
        "ctrl-shift-p",
        "f1",
        "ctrl-w",
    ] {
        h.key(key);
        assert_eq!(overlay(&mut h), Some(ShellOverlay::Palette), "{key}");
        assert!(h.is_focused(&focus), "{key}");
        assert_eq!(active_index(&mut h, &picker), before, "{key}");
    }
    assert_eq!(runs.get(), 0);
    // The input method commits; the keys work again.
    h.cx.update(|window, cx| {
        input.update(cx, |input, cx| {
            input.replace_text_in_range(None, "한", window, cx)
        })
    });
    h.draw();
    assert!(h.cx.update(|_, cx| input.read(cx).composition().is_none()));
    assert_eq!(
        h.read(|_, cx| picker.read(cx).frame().content),
        PickerContent::Empty
    );
    assert!(!h.key("escape"));
    assert_eq!(overlay(&mut h), None);
}

#[gpui::test]
fn the_shell_commands_of_the_palette_do_what_their_keys_do(cx: &mut TestAppContext) {
    let (mut h, _, _) = build(cx, 1, false, |_| {});
    let a = open(&mut h, "doc-a", "가.hbt", false);
    let b = open(&mut h, "doc-b", "나.hbt", false);
    let shell = h.shell.clone();
    let events = h.record::<Shell, TabEvent>(&shell);
    let choose = |h: &mut ShellHarness, query: &str| {
        show_with(h, query);
        assert!(!h.key("enter"), "{query}");
        assert_eq!(overlay(h), None, "{query}");
    };
    // At the last entry `탭: 다음 탭` changes nothing, as its key does.
    choose(&mut h, "다음");
    assert!(events.take().is_empty());
    choose(&mut h, "이전");
    assert_eq!(events.take(), [TabEvent::Activated { id: a.id.clone() }]);
    assert!(h.is_focused(&a.focus));
    choose(&mut h, "저장");
    assert_eq!(
        events.take(),
        [TabEvent::SaveRequested {
            id: a.id.clone(),
            then_close: false
        }]
    );
    choose(&mut h, "닫기");
    assert_eq!(
        events.take(),
        [
            TabEvent::Closed { id: a.id.clone() },
            TabEvent::Activated { id: b.id.clone() },
        ]
    );
    assert!(h.is_focused(&b.focus));
    // `run_command` of a shell command does the same, after the update.
    h.update(|shell, window, cx| shell.run_command(COMMAND_TAB_PREVIOUS, window, cx))
        .unwrap();
    h.draw();
    assert_eq!(active_tab(&mut h), None);
    assert_eq!(
        h.frame().active_panels[Region::Center.index()].as_deref(),
        Some("panel-0")
    );
}

// --- the key table --------------------------------------------------------------------

#[gpui::test]
fn every_row_of_the_key_table_does_its_action(cx: &mut TestAppContext) {
    let (mut h, _, _) = build(cx, 1, true, |_| {});
    let a = open(&mut h, "doc-a", "가.hbt", false);
    let b = open(&mut h, "doc-b", "나.hbt", false);
    let shell = h.shell.clone();
    let events = h.record::<Shell, TabEvent>(&shell);
    let rows = expected_keymap_stage3();
    assert_eq!(rows.len(), 16);
    for (index, (key, action, _)) in rows.into_iter().enumerate() {
        // Each row starts with b active and focused.
        h.update(|shell, window, cx| shell.activate_tab(&b.id, window, cx))
            .unwrap();
        h.draw();
        events.take();
        match action {
            ShellAction::NextRegion | ShellAction::PreviousRegion => {
                assert!(!h.key(key), "{key}");
                assert!(!h.contains_focus(&b.focus), "{key}");
                assert_eq!(active_tab(&mut h), Some(b.id.clone()), "{key}");
            }
            ShellAction::OpenMenu => {
                assert!(!h.key(key), "{key}");
                assert!(!h.contains_focus(&b.focus), "{key}");
                h.key("escape");
            }
            ShellAction::TogglePalette => {
                assert!(!h.key(key), "{key}");
                assert_eq!(overlay(&mut h), Some(ShellOverlay::Palette), "{key}");
                assert!(!h.key(key), "{key}");
                assert_eq!(overlay(&mut h), None, "{key}");
                assert!(h.is_focused(&b.focus), "{key}");
            }
            ShellAction::SaveTab => {
                assert!(!h.key(key), "{key}");
                assert_eq!(
                    events.take(),
                    [TabEvent::SaveRequested {
                        id: b.id.clone(),
                        then_close: false
                    }],
                    "{key}"
                );
            }
            ShellAction::CloseTab => {
                let closing: Doc = open(&mut h, &format!("closing-{index}"), "닫을 문서", false);
                events.take();
                assert!(!h.key(key), "{key}");
                assert_eq!(
                    events.take(),
                    [
                        TabEvent::Closed {
                            id: closing.id.clone()
                        },
                        TabEvent::Activated { id: b.id.clone() },
                    ],
                    "{key}"
                );
            }
            ShellAction::NextTab => {
                h.update(|shell, window, cx| shell.activate_tab(&a.id, window, cx))
                    .unwrap();
                h.draw();
                events.take();
                assert!(!h.key(key), "{key}");
                assert_eq!(
                    events.take(),
                    [TabEvent::Activated { id: b.id.clone() }],
                    "{key}"
                );
            }
            ShellAction::PreviousTab => {
                assert!(!h.key(key), "{key}");
                assert_eq!(
                    events.take(),
                    [TabEvent::Activated { id: a.id.clone() }],
                    "{key}"
                );
            }
            // Contracts 48 and 55: the key runs the registrant's command of its id; none is
            // registered here, so it is taken and nothing happens (the runs are in
            // `surface::contract48` and `surface::contract55`).
            ShellAction::ToggleFileFinder
            | ShellAction::OpenSettings
            | ShellAction::RunStart
            | ShellAction::RunStop
            | ShellAction::RunRerun
            | ShellAction::OpenReview
            | ShellAction::MakeSafe
            | ShellAction::ShowProblems => {
                assert!(!h.key(key), "{key}");
                assert_eq!(events.take(), [], "{key}");
                assert_eq!(overlay(&mut h), None, "{key}");
                assert!(h.is_focused(&b.focus), "{key}");
            }
        }
    }
}

// --- the hand-written palette cases ---------------------------------------------------

#[gpui::test]
fn every_palette_case_lists_its_commands_in_order(cx: &mut TestAppContext) {
    let cases = palette_cases();
    assert!(!cases.is_empty());
    for case in cases {
        let mut app = cx.new_app();
        replay(&mut app, &case);
    }
}

/// Replays one case: the rows the list paints and which of them are disabled, the reason of
/// each disabled command (`run_command` refuses it with that reason), and the id at each
/// enabled position (the `Confirmed` event of the picker after moving there with `down`).
/// The document tabs are dirty, so `탭: 닫기` asks instead of closing; the test answers
/// `취소` and activates the last tab again after a shell command moved the active entry.
fn replay(cx: &mut TestAppContext, case: &PaletteCase) {
    let ran: Rc<RefCell<Vec<&'static str>>> = Rc::default();
    let (registered, sink) = (case.clone(), ran.clone());
    let (mut h, _, _) = build(cx, case.center_panels, false, move |registry| {
        for &(id, title) in &registered.registered {
            let reason = registered
                .unavailable
                .iter()
                .find(|(unavailable, _)| *unavailable == id)
                .map(|(_, reason)| *reason);
            let sink = sink.clone();
            let mut command = Command::new(id, title, move |_, _, _| sink.borrow_mut().push(id))
                .available_when(move |_, _| match reason {
                    Some(reason) => Availability::Unavailable(OneLine::new(reason).unwrap()),
                    None => Availability::Available,
                });
            if let Some((_, description)) = registered
                .described
                .iter()
                .find(|(described, _)| *described == id)
            {
                command = command.description(OneLine::new(*description).unwrap());
            }
            registry.add_command(command).unwrap();
        }
    });
    let docs: Vec<Doc> = (0..case.document_tabs)
        .map(|i| open(&mut h, &format!("doc-{i}"), &format!("문서 {i}.hbt"), true))
        .collect();
    let name = case.name;
    let picker = show_with(&mut h, case.query);
    let content = h.read(|_, cx| picker.read(cx).frame().content);
    let expected_rows: Vec<_> = case
        .expected
        .iter()
        .enumerate()
        .map(|(index, (_, reason))| (index, reason.is_some()))
        .collect();
    assert_eq!(listed(&mut h, &picker), expected_rows, "{name}");
    assert_eq!(
        content,
        if case.expected.is_empty() {
            PickerContent::Empty
        } else {
            PickerContent::Items
        },
        "{name}"
    );
    for &(id, reason) in &case.expected {
        if let Some(reason) = reason {
            assert_eq!(
                h.update(|shell, window, cx| shell.run_command(id, window, cx)),
                unavailable(id, reason),
                "{name}: {id}"
            );
        }
    }
    h.key("escape");
    let enabled: Vec<usize> = case
        .expected
        .iter()
        .enumerate()
        .filter(|(_, (_, reason))| reason.is_none())
        .map(|(index, _)| index)
        .collect();
    for (step, &position) in enabled.iter().enumerate() {
        let picker = show_with(&mut h, case.query);
        let events = h.record::<Picker, PickerEvent>(&picker);
        assert_eq!(
            active_index(&mut h, &picker),
            enabled.first().copied(),
            "{name}"
        );
        for _ in 0..step {
            h.key("down");
        }
        assert_eq!(active_index(&mut h, &picker), Some(position), "{name}");
        assert!(!h.key("enter"), "{name}");
        let id = case.expected[position].0;
        assert_eq!(confirmed(events.take()), [(position, id.into())], "{name}");
        if case
            .registered
            .iter()
            .any(|(registered, _)| *registered == id)
        {
            assert_eq!(ran.borrow().last(), Some(&id), "{name}");
        }
        if matches!(overlay(&mut h), Some(ShellOverlay::UnsavedConfirm { .. })) {
            h.key("escape");
        }
        assert_eq!(overlay(&mut h), None, "{name}: {id}");
        if let Some(last) = docs.last() {
            h.update(|shell, window, cx| shell.activate_tab(&last.id, window, cx))
                .unwrap();
            h.draw();
        }
    }
}

/// Package FX-SAFE3 fix F1: catches a pair made at run time (a reason that holds the
/// energization ledger's read failure) that loses a half, gives one language for both, or
/// takes a half that is not one line. Each language gets its own words, and either half with
/// a line break or no text refuses the pair, as `bilingual` does.
#[test]
fn a_pair_made_at_run_time_keeps_both_languages_and_is_one_line() {
    let english = String::from("the energization ledger could not be read: EXAMPLE");
    let korean = String::from("통전 기록부를 읽지 못함: 예시");
    let pair = OneLine::bilingual_shared(english.clone().into(), korean.clone().into()).unwrap();
    assert_eq!(pair.text_in(hbs_ui::UiLanguage::English), english);
    assert_eq!(pair.text_in(hbs_ui::UiLanguage::Korean), korean);
    assert_eq!(pair.as_str(), korean);
    for (english, korean) in [("a\nb", "가"), ("a", "가\r나"), ("", "가"), ("a", " ")] {
        assert_eq!(
            OneLine::bilingual_shared(english.into(), korean.into()),
            None,
            "{english:?} {korean:?}"
        );
    }
    let fixed = OneLine::bilingual("Disconnected", "연결 안 됨").unwrap();
    assert_eq!(fixed.text_in(hbs_ui::UiLanguage::English), "Disconnected");
    assert_eq!(fixed.text_in(hbs_ui::UiLanguage::Korean), "연결 안 됨");
}
