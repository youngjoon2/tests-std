//! The registrant's dialog (contract 55, `hbs_shell.md` 55.5; the cases "대화 상자" of 55.10):
//! package S3-GS.
//!
//! Through the public surface and the windowless harness. The registrant's view is a
//! [`DialogView`]: a focusable box of a fixed size, with a kit one-line input when a test asks
//! for one, which records where it was painted. [`app_key`] binds a key of the app itself in
//! the shell's context, as the stage-4 key "안전 상태로" will be bound (`ux.md` 2.2), so a test
//! sees that such a root-level binding reaches while a dialog holds focus. Both are shared
//! with the module `keys3`.
//
// Headless GPUI window, key, focus and paint APIs: Apache-2.0 sources listed in
// ../../NOTICE.md.

use crate::finder::{question, spec};
use crate::subviews::{THREE, open_subviews};
use crate::support::{ShellHarness, TestView, WINDOW};
use crate::tabs::{Doc, open, tab_id};
use gpui::{
    App, Bounds, Context, Entity, FocusHandle, Focusable, Modifiers, Pixels, Render, SharedString,
    TestAppContext, Window, canvas, div, point, prelude::*, px,
};
use hbs_shell::{
    Command, DialogId, FILE_FINDER, LayoutChanged, PROBLEMS_SHOW, Panel, RUN_RERUN, RUN_START,
    RUN_STOP, Region, Registry, SETTINGS_OPEN, ShellError, ShellOverlay, TabError, TabEvent,
    WindowEvent,
};
use hbs_ui::{InputTextStyle, TextInput, focus_handle};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

/// The key of the app's own root-level binding (`app_key`).
pub(crate) const APP_KEY: &str = "ctrl-shift-f12";

/// The width and height of a `DialogView`, in DIP.
const VIEW: (f32, f32) = (320., 120.);

pub(crate) fn dialog_id(text: &str) -> DialogId {
    DialogId::new(SharedString::from(text.to_owned())).unwrap()
}

/// A registrant's view for a dialog.
pub(crate) struct DialogView {
    pub focus: FocusHandle,
    pub input: Option<Entity<TextInput>>,
    pub painted: Rc<Cell<Option<Bounds<Pixels>>>>,
}

impl Render for DialogView {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let painted = self.painted.clone();
        div()
            .track_focus(&self.focus)
            .relative()
            .w(px(VIEW.0))
            .h(px(VIEW.1))
            .child("실행 설정")
            .children(self.input.clone())
            .child(
                canvas(
                    |_, _, _| {},
                    move |bounds, _, _, _| painted.set(Some(bounds)),
                )
                .absolute()
                .top_0()
                .left_0()
                .size_full(),
            )
    }
}

impl Focusable for DialogView {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

/// A dialog view, with a kit one-line input when `input`.
pub(crate) fn dialog_view(h: &mut ShellHarness, input: bool) -> Entity<DialogView> {
    let appearance = h.appearance.clone();
    h.cx.update(|window, cx| {
        let input = input.then(|| {
            cx.new(|cx| TextInput::new(appearance.clone(), InputTextStyle::Ui, 0, window, cx))
        });
        cx.new(|cx| DialogView {
            focus: focus_handle(0, cx),
            input,
            painted: Rc::new(Cell::new(None)),
        })
    })
}

/// Opens the dialog `id` with `view`, draws, and gives the view's focus handle.
pub(crate) fn show(h: &mut ShellHarness, id: &DialogId, view: &Entity<DialogView>) -> FocusHandle {
    assert_eq!(
        h.update(|shell, window, cx| shell.open_dialog(id.clone(), view.clone(), window, cx)),
        Ok(())
    );
    h.draw();
    h.cx.update(|_, cx| view.read(cx).focus.clone())
}

fn close(h: &mut ShellHarness, id: &DialogId) -> Result<(), ShellError> {
    let answer = h.update(|shell, window, cx| shell.close_dialog(id, window, cx));
    h.draw();
    answer
}

fn overlay(h: &mut ShellHarness) -> Option<ShellOverlay> {
    h.read(|shell, _| shell.overlay())
}

/// Binds [`APP_KEY`] in the shell's context to an action of the app and counts its runs. Call
/// it before the harness: the harness installs the shell's keys and then the kit's key
/// protection, last, as the caller duty says (46.10).
pub(crate) fn app_key(cx: &mut TestAppContext) -> Rc<Cell<usize>> {
    let runs = Rc::new(Cell::new(0));
    let counted = runs.clone();
    cx.update(|cx| {
        cx.on_action(move |_: &hbs_shell::MakeSafe, _| counted.set(counted.get() + 1));
    });
    runs
}

/// The registrant's commands that the shell's keys run, each logging its id when it runs.
fn add_commands(registry: &mut Registry, log: &Rc<RefCell<Vec<&'static str>>>) {
    for id in [
        FILE_FINDER,
        SETTINGS_OPEN,
        RUN_START,
        RUN_STOP,
        RUN_RERUN,
        PROBLEMS_SHOW,
    ] {
        let log = log.clone();
        registry
            .add_command(Command::new(id, id, move |_, _, _| {
                log.borrow_mut().push(id)
            }))
            .unwrap();
    }
}

/// Every key of the shell: the tab keys, the region keys, the menu key, the two keys of
/// contract 48, the four of contract 55 and the two that open the palette.
const SHELL_KEYS: [&str; 16] = [
    "ctrl-s",
    "ctrl-w",
    "ctrl-f4",
    "ctrl-pagedown",
    "ctrl-pageup",
    "ctrl-alt-right",
    "ctrl-alt-left",
    "ctrl-alt-m",
    "ctrl-p",
    "ctrl-,",
    "f4",
    "shift-f5",
    "ctrl-shift-f5",
    "ctrl-shift-m",
    "ctrl-shift-p",
    "f1",
];

// --- opening -------------------------------------------------------------------------------

/// Catches a dialog drawn outside the kit's box, given the palette's width, left without
/// focus, or reported as another layer.
#[gpui::test]
fn open_dialog_shows_the_view_in_the_kits_box_with_focus_in_it(cx: &mut TestAppContext) {
    let mut h = ShellHarness::new(cx, None, |_, _| {});
    let doc = open(&mut h, "doc-1", "시험.hbt", false);
    let shell = h.shell.clone();
    let events = h.record::<_, TabEvent>(&shell);
    let state = h.read(|shell, _| shell.state());
    let id = dialog_id("run.settings");
    let view = dialog_view(&mut h, false);
    let focus = show(&mut h, &id, &view);
    assert_eq!(
        overlay(&mut h),
        Some(ShellOverlay::Dialog { id: id.clone() })
    );
    assert!(h.is_focused(&focus));
    assert!(!h.contains_focus(&doc.focus));
    assert!(h.read(|shell, _| shell.palette().is_none()
        && shell.confirmation().is_none()
        && shell.finder().is_none()));
    // The view stands in the kit's box, which is as wide as the view (and its 1 DIP border):
    // the shell gives the dialog no width of its own.
    let inside =
        h.cx.update(|_, cx| view.read(cx).painted.get())
            .expect("the view was painted");
    let shown = h.bounds("overlay-box").expect("the kit's box");
    assert!(
        shown.contains(&inside.origin)
            && shown.contains(&point(inside.right() - px(1.), inside.bottom() - px(1.))),
        "{inside:?} in {shown:?}"
    );
    assert!(
        (f32::from(shown.size.width) - VIEW.0 - 2.).abs() < 0.5,
        "{shown:?}"
    );
    let layer = h.frame().overlay.expect("the layer was painted");
    assert_eq!(
        (layer.width, layer.height),
        (f32::from(WINDOW.width), f32::from(WINDOW.height))
    );
    assert_eq!(events.take(), []);
    assert_eq!(h.read(|shell, _| shell.state()), state);
}

// --- while it is shown ---------------------------------------------------------------------

/// Catches a shell key that acts under the dialog, a binding that does not reach the shell's
/// root through the dialog's focus, and an app's root-level binding the dialog swallows.
#[gpui::test]
fn the_shells_keys_do_nothing_under_a_dialog_and_the_apps_root_key_reaches(
    cx: &mut TestAppContext,
) {
    let app = app_key(cx);
    let log = Rc::new(RefCell::new(Vec::new()));
    let logged = log.clone();
    let mut h = ShellHarness::new(cx, None, move |registry, _| {
        add_commands(registry, &logged);
        registry
            .add_panel(Panel::new("files", "파일", Region::Left, |_, cx| {
                TestView::new("파일", cx)
            }))
            .unwrap();
    });
    let a = open(&mut h, "doc-a", "가.hbt", false);
    let b = open(&mut h, "doc-b", "나.hbt", false);
    let shell = h.shell.clone();
    let events = h.record::<_, TabEvent>(&shell);
    let layout = h.record::<_, LayoutChanged>(&shell);
    let before = h.read(|shell, _| (shell.state(), shell.tabs(), shell.active_tab()));
    let id = dialog_id("run.settings");
    let view = dialog_view(&mut h, false);
    let focus = show(&mut h, &id, &view);
    for key in SHELL_KEYS {
        // The binding reaches the shell's root through the dialog (the key is taken there),
        // and the shell does nothing with it.
        assert!(!h.key(key), "{key} reached the shell's root");
        assert_eq!(
            overlay(&mut h),
            Some(ShellOverlay::Dialog { id: id.clone() }),
            "{key}"
        );
        assert!(h.is_focused(&focus), "{key}");
    }
    assert_eq!(events.take(), []);
    assert_eq!(layout.take(), []);
    assert_eq!(*log.borrow(), Vec::<&str>::new());
    assert_eq!(
        h.read(|shell, _| (shell.state(), shell.tabs(), shell.active_tab())),
        before
    );
    assert!(!h.contains_focus(&a.focus) && !h.contains_focus(&b.focus));
    // The app's own root-level binding runs.
    h.key(APP_KEY);
    assert_eq!(app.get(), 1);
    assert!(h.is_focused(&focus));
    assert_eq!(overlay(&mut h), Some(ShellOverlay::Dialog { id }));
}

/// Catches a method that opens a second layer over the dialog or replaces it.
#[gpui::test]
fn the_methods_that_open_a_layer_are_overlay_open_under_a_dialog(cx: &mut TestAppContext) {
    let mut h = ShellHarness::new(cx, None, |_, _| {});
    open(&mut h, "doc-1", "시험.hbt", false);
    let id = dialog_id("run.settings");
    let view = dialog_view(&mut h, false);
    let focus = show(&mut h, &id, &view);
    let other = dialog_view(&mut h, false);
    let other_focus = h.cx.update(|_, cx| other.read(cx).focus.clone());
    assert_eq!(
        h.update(|shell, window, cx| shell.toggle_palette(window, cx)),
        Err(ShellError::OverlayOpen)
    );
    assert_eq!(
        h.update(|shell, window, cx| shell.open_finder(spec("files", Vec::new()), window, cx)),
        Err(ShellError::OverlayOpen)
    );
    assert_eq!(
        h.update(|shell, window, cx| shell.open_prompt("ask", question(0, 2), window, cx)),
        Err(ShellError::OverlayOpen)
    );
    assert_eq!(
        h.update(|shell, window, cx| shell.open_dialog(
            dialog_id("second"),
            other.clone(),
            window,
            cx
        )),
        Err(ShellError::OverlayOpen)
    );
    h.draw();
    assert_eq!(overlay(&mut h), Some(ShellOverlay::Dialog { id }));
    assert!(h.is_focused(&focus));
    assert!(!h.is_focused(&other_focus));
    assert_eq!(h.cx.update(|_, cx| other.read(cx).painted.get()), None);
}

/// Catches a press outside the dialog that closes it, or that reaches the strip or the
/// status bar beneath the layer.
#[gpui::test]
fn a_press_outside_the_dialog_does_nothing_and_reaches_nothing_beneath(cx: &mut TestAppContext) {
    let mut h = ShellHarness::new(cx, None, |registry, _| {
        registry
            .add_panel(Panel::new("files", "파일", Region::Left, |_, cx| {
                TestView::new("파일", cx)
            }))
            .unwrap();
        registry
            .add_panel(Panel::new("primary", "기본", Region::Center, |_, cx| {
                TestView::new("기본", cx)
            }))
            .unwrap();
    });
    let doc = open(&mut h, "doc-1", "시험.hbt", false);
    let strip = h.bounds("tab-bar").unwrap();
    let panel_entry = point(
        strip.origin.x + px(h.style().metrics.tab_width() / 2.),
        strip.origin.y + strip.size.height / 2.,
    );
    let toggle = h.bounds("shell-dock-button-files").unwrap().center();
    let shell = h.shell.clone();
    let events = h.record::<_, TabEvent>(&shell);
    let layout = h.record::<_, LayoutChanged>(&shell);
    let state = h.read(|shell, _| shell.state());
    let id = dialog_id("run.settings");
    let view = dialog_view(&mut h, false);
    let focus = show(&mut h, &id, &view);
    for at in [panel_entry, toggle, point(px(4.), px(4.))] {
        h.cx.simulate_click(at, Modifiers::none());
        h.draw();
        assert_eq!(
            overlay(&mut h),
            Some(ShellOverlay::Dialog { id: id.clone() }),
            "{at:?}"
        );
        assert!(h.is_focused(&focus), "{at:?}");
    }
    assert_eq!(events.take(), []);
    assert_eq!(layout.take(), []);
    assert_eq!(h.read(|shell, _| shell.state()), state);
    assert_eq!(h.read(|shell, _| shell.active_tab()), Some(doc.id.clone()));
}

/// Catches a shell that takes `escape` from the dialog's view, closes the dialog itself, or
/// takes focus from it when a tab method runs.
#[gpui::test]
fn the_shell_takes_no_escape_and_never_closes_the_dialog_itself(cx: &mut TestAppContext) {
    let mut h = ShellHarness::new(cx, None, |_, _| {});
    let a = open(&mut h, "doc-a", "가.hbt", false);
    let dirty = open(&mut h, "doc-d", "다.hbt", true);
    let id = dialog_id("run.settings");
    let view = dialog_view(&mut h, false);
    let focus = show(&mut h, &id, &view);
    let shown = Some(ShellOverlay::Dialog { id: id.clone() });
    // The keys inside the dialog are the view's: nobody takes these.
    for key in ["escape", "enter", "space"] {
        assert!(h.key(key), "{key} was taken");
        assert_eq!(overlay(&mut h), shown, "{key}");
        assert!(h.is_focused(&focus), "{key}");
    }
    // The tab methods work under the dialog and take no focus from it (48.3).
    let b = h.cx.update(|_, cx| TestView::new("나.hbt", cx));
    let tab =
        h.cx.update(|_, cx| hbs_shell::DocumentTab::new(tab_id("doc-b"), "나.hbt", b, cx));
    h.update(|shell, window, cx| shell.open_tab(tab, window, cx))
        .unwrap();
    h.update(|shell, window, cx| shell.activate_tab(&a.id, window, cx))
        .unwrap();
    h.update(|shell, _, cx| shell.set_tab_title(&a.id, "가 2.hbt".into(), None, cx))
        .unwrap();
    h.update(|shell, _, cx| shell.set_tab_dirty(&a.id, false, cx))
        .unwrap();
    h.update(|shell, window, cx| shell.request_close_tab(&tab_id("doc-b"), window, cx))
        .unwrap();
    assert_eq!(
        h.update(|shell, window, cx| shell.request_close_tab(&dirty.id, window, cx)),
        Err(TabError::OverlayOpen)
    );
    h.update(|shell, window, cx| shell.discard_tab(&dirty.id, window, cx))
        .unwrap();
    h.draw();
    assert_eq!(overlay(&mut h), shown);
    assert!(h.is_focused(&focus));
    assert_eq!(h.read(|shell, _| shell.tabs().len()), 1);
}

/// Catches an `open_dialog` that replaces another layer.
#[gpui::test]
fn open_dialog_while_another_layer_is_shown_is_overlay_open(cx: &mut TestAppContext) {
    let mut h = ShellHarness::new(cx, None, |_, _| {});
    let dirty = open(&mut h, "doc-1", "가.hbt", true);
    let view = dialog_view(&mut h, false);
    let try_open = |h: &mut ShellHarness| {
        let answer = h.update(|shell, window, cx| {
            shell.open_dialog(dialog_id("run.settings"), view.clone(), window, cx)
        });
        h.draw();
        answer
    };
    assert_eq!(
        h.update(|shell, window, cx| shell.toggle_palette(window, cx)),
        Ok(())
    );
    h.draw();
    assert_eq!(try_open(&mut h), Err(ShellError::OverlayOpen));
    assert_eq!(overlay(&mut h), Some(ShellOverlay::Palette));
    let picker = h.read(|shell, cx| shell.palette().unwrap().focus_handle(cx));
    assert!(h.contains_focus(&picker));
    h.key("escape");
    assert_eq!(overlay(&mut h), None);
    assert!(!h.key("ctrl-w"));
    let asked = Some(ShellOverlay::UnsavedConfirm {
        tab: dirty.id.clone(),
    });
    assert_eq!(overlay(&mut h), asked);
    assert_eq!(try_open(&mut h), Err(ShellError::OverlayOpen));
    assert_eq!(overlay(&mut h), asked);
    assert_eq!(h.cx.update(|_, cx| view.read(cx).painted.get()), None);
}

// --- closing -------------------------------------------------------------------------------

/// Catches a `close_dialog` that leaves the layer, gives focus elsewhere than where it was,
/// or gives it back to an entry no longer active (46.6).
#[gpui::test]
fn close_dialog_gives_focus_back_where_it_was_or_to_the_entry_active_now(cx: &mut TestAppContext) {
    let views = Rc::new(RefCell::new(Vec::new()));
    let made = views.clone();
    let mut h = ShellHarness::new(cx, None, move |registry, _| {
        registry
            .add_panel(Panel::new("files", "파일", Region::Left, move |_, cx| {
                let view = TestView::new("파일", cx);
                made.borrow_mut().push(view.clone());
                view
            }))
            .unwrap();
    });
    let files =
        h.cx.update(|_, cx| views.borrow()[0].read(cx).focus.clone());
    let a = open(&mut h, "doc-a", "가.hbt", false);
    let b: Doc = open(&mut h, "doc-b", "나.hbt", false);
    let shell = h.shell.clone();
    let events = h.record::<_, TabEvent>(&shell);
    let id = dialog_id("run.settings");
    let view = dialog_view(&mut h, false);
    // Where focus was: the active tab's view, then a panel of another region.
    for before in [&b.focus, &files] {
        h.focus(before);
        show(&mut h, &id, &view);
        assert_eq!(close(&mut h, &id), Ok(()));
        assert_eq!(overlay(&mut h), None);
        assert!(h.is_focused(before));
    }
    assert_eq!(events.take(), []);
    // Another tab became active while the dialog was shown: focus goes to it.
    h.focus(&b.focus);
    show(&mut h, &id, &view);
    h.update(|shell, window, cx| shell.activate_tab(&a.id, window, cx))
        .unwrap();
    h.draw();
    assert_eq!(close(&mut h, &id), Ok(()));
    assert!(h.is_focused(&a.focus));
    // The active tab closed while the dialog was shown: focus goes to the entry active now.
    show(&mut h, &id, &view);
    h.update(|shell, window, cx| shell.discard_tab(&a.id, window, cx))
        .unwrap();
    h.draw();
    assert_eq!(close(&mut h, &id), Ok(()));
    assert!(h.is_focused(&b.focus));
    events.take();
    // A subview had focus: it gets it back, and no subview event comes.
    let tab = open_subviews(&mut h, "doc-s", "시험.hbt", &THREE);
    let steps = tab.ids[1].clone();
    h.update(|shell, window, cx| shell.set_subview(&tab.id, &steps, window, cx))
        .unwrap();
    h.draw();
    events.take();
    show(&mut h, &id, &view);
    assert_eq!(close(&mut h, &id), Ok(()));
    assert!(h.is_focused(&tab.focus[1]));
    assert_eq!(events.take(), []);
}

/// Catches a `close_dialog` that closes another dialog or another layer, or says nothing when
/// its dialog is not shown.
#[gpui::test]
fn close_dialog_of_a_dialog_not_shown_is_dialog_not_shown(cx: &mut TestAppContext) {
    let mut h = ShellHarness::new(cx, None, |_, _| {});
    let doc = open(&mut h, "doc-1", "시험.hbt", false);
    let (shown, other) = (dialog_id("run.settings"), dialog_id("other"));
    assert_eq!(
        close(&mut h, &shown),
        Err(ShellError::DialogNotShown(shown.clone()))
    );
    assert!(h.is_focused(&doc.focus));
    let view = dialog_view(&mut h, false);
    let focus = show(&mut h, &shown, &view);
    assert_eq!(
        close(&mut h, &other),
        Err(ShellError::DialogNotShown(other.clone()))
    );
    assert_eq!(
        overlay(&mut h),
        Some(ShellOverlay::Dialog { id: shown.clone() })
    );
    assert!(h.is_focused(&focus));
    assert_eq!(close(&mut h, &shown), Ok(()));
    assert_eq!(
        h.update(|shell, window, cx| shell.toggle_palette(window, cx)),
        Ok(())
    );
    h.draw();
    assert_eq!(
        close(&mut h, &shown),
        Err(ShellError::DialogNotShown(shown.clone()))
    );
    assert_eq!(overlay(&mut h), Some(ShellOverlay::Palette));
}

/// Catches a window close that the dialog blocks with no dirty tab, or lets through with one
/// (48.6 item 2), and a dialog that the close request closes.
#[gpui::test]
fn closing_the_window_under_a_dialog_follows_48_6(cx: &mut TestAppContext) {
    let mut h = ShellHarness::new(cx, None, |_, _| {});
    let doc = open(&mut h, "doc-1", "시험.hbt", false);
    let shell = h.shell.clone();
    let window = h.record::<_, WindowEvent>(&shell);
    let id = dialog_id("run.settings");
    let view = dialog_view(&mut h, false);
    show(&mut h, &id, &view);
    let shown = Some(ShellOverlay::Dialog { id: id.clone() });
    assert_eq!(
        h.update(|shell, window, cx| shell.request_close_window(window, cx)),
        Ok(())
    );
    h.draw();
    assert_eq!(
        window.take(),
        [WindowEvent::CloseRequested, WindowEvent::CloseConfirmed]
    );
    assert_eq!(overlay(&mut h), shown, "the dialog goes with the window");
    h.update(|shell, _, cx| shell.set_tab_dirty(&doc.id, true, cx))
        .unwrap();
    assert_eq!(
        h.update(|shell, window, cx| shell.request_close_window(window, cx)),
        Err(ShellError::OverlayOpen)
    );
    h.draw();
    assert_eq!(window.take(), []);
    assert_eq!(overlay(&mut h), shown);
}
