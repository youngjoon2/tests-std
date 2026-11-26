// GPUI window controls, subscriptions and paint probes use the Apache-2.0
// APIs listed in ../NOTICE.md. Composition and state transitions are original.
//
// Contract 46 (document tabs, the unsaved-changes confirmation, the command palette) lives in
// the child modules `shell_tabs.rs` and `shell_palette.rs`, which read the shell's fields.
// Contract 48 (stage 2) adds `shell_finder.rs`, `shell_window.rs` and `shell_prompt.rs` the
// same way. Contract 55 (stage 3) adds `shell_subview.rs`, `shell_dialog.rs` and
// `shell_panel.rs`.
use crate::{
    Command, DialogId, FinderId, Layout, LayoutState, OneLine, PROBLEMS_SHOW, PreferredSize,
    PreparedLayout, RUN_RERUN, RUN_START, RUN_STOP, Rect, Region, Registry, RejectedState,
    ShellNotice, StateError, SubviewFrame, TabId, TabInfo, Visibility,
};
use crate::{
    keymap::{
        CloseTab, NextRegion, NextTab, OpenMenu, OpenReview, OpenSettings, PreviousRegion,
        PreviousTab, RunRerun, RunStart, RunStop, SaveTab, ShowProblems, ToggleFileFinder,
        TogglePalette,
    },
    layout::{CENTER_H, CENTER_W, LOWER_MIN, SIDE_MIN},
    registry::MenuCallback,
};
use gpui::{
    AnyElement, AnyView, AnyWindowHandle, App, Bounds, Context, Div, Entity, EventEmitter,
    FocusHandle, Focusable, MouseDownEvent, Pixels, Render, ScrollHandle, SharedString, Stateful,
    Subscription, WeakEntity, Window, WindowControlArea, canvas, div, prelude::*, px,
};
use hbs_ui::{
    Button, FocusRegion, TruncatedLabel, UiAppearance, UiStyle, focus_handle, focus_scope,
    icons::Icon,
    menu::{Menu, MenuEntry, MenuSelected},
    metrics::UiMetrics,
    modal::{Modal, overlay_layer},
    picker::Picker,
    restore_hidden_focus,
    split::{SplitAxis, SplitChanged, SplitExtent, Splitter},
    tabs::{TabBar, TabSelected},
    theme::{Theme, Token},
};
use std::{cell::RefCell, rc::Rc, sync::Arc};

#[path = "shell_dialog.rs"]
mod dialog;
#[path = "shell_finder.rs"]
mod finder;
#[path = "shell_palette.rs"]
mod palette;
#[path = "shell_panel.rs"]
mod panel;
#[path = "shell_prompt.rs"]
mod prompt;
#[path = "shell_subview.rs"]
mod subview;
#[path = "shell_tabs.rs"]
mod tabs;
#[path = "shell_window.rs"]
mod window;

use finder::FinderLayer;
use palette::{PICKER_BOX_WIDTH_REM, PaletteRow, ShellCommand};
use subview::TabSubviews;
use window::PendingClose;

/// The index of the center region in the per-region arrays.
const CENTER: usize = 1;
/// The app's name in the window title (FR-UXA-40).
pub const APP_NAME: &str = "hbstudio";
/// The words a context button adds after its label when its choice was restored at the start
/// rather than chosen in this run (package FX-AUTH, FR-UXA-50): a screen label, not a state
/// word of `ux.md` 3.
pub const CONTEXT_RESTORED: hbs_ui::UiPhrase = hbs_ui::UiPhrase::new("Restored", "되살림");

/// The text of a context button: `label`, then ` · Restored` / ` · 되살림` when `restored`.
fn context_label(
    label: &SharedString,
    restored: bool,
    language: hbs_ui::UiLanguage,
) -> SharedString {
    if restored {
        format!("{label} · {}", CONTEXT_RESTORED.text(language)).into()
    } else {
        label.clone()
    }
}
/// The registrant's command that `ctrl-shift-r` runs (the review panel).
const REVIEW_COMMAND: &str = "hbstudio.panel.review";
/// The registrant's command that `TEST_FORMAT_KEY` runs (the test format switch).
const SWITCH_FORMAT_COMMAND: &str = "hbstudio.test.switch-format";

struct Content {
    titles: Option<(&'static str, &'static str)>,
    id: SharedString,
    title: SharedString,
    view: AnyView,
}
struct Status {
    view: AnyView,
    focus: FocusHandle,
}
/// Workspace selections requested from the status bar. The assembly supplies the current labels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ContextChoice {
    Dut,
    Bench,
    Target,
}
impl EventEmitter<ContextChoice> for Shell {}
#[derive(Clone, Debug, PartialEq)]
pub struct LayoutChanged {
    pub state: LayoutState,
}
#[derive(Clone, Debug, PartialEq)]
pub struct ShellFrame {
    pub regions: [Option<Rect>; 5],
    pub splitters: [Option<Rect>; 4],
    pub title_drag: Option<Rect>,
    pub controls: [Option<Rect>; 3],
    pub status: Option<Rect>,
    pub context_choices: Option<([SharedString; 3], bool)>,
    /// Which of the three context buttons say that their choice was restored
    /// (`set_context_restored`, package FX-AUTH).
    pub context_restored: [bool; 3],
    /// The texts the three context buttons drew: the label given, then ` · 되살림` when the
    /// choice was restored (FX-AUTH); `None` while no labels were given.
    pub context_shown: Option<[SharedString; 3]>,
    pub active_panels: [Option<SharedString>; 5],
    pub title_token: Token,
    pub too_small: bool,
    /// The open document tabs of the render, the same shared slice as `Shell::tabs`
    /// (contract 46). Cloning it copies a handle, not the tabs.
    pub tabs: Arc<[TabInfo]>,
    /// The active document tab of the render; `None` while a registered panel or nothing
    /// is active (contract 46).
    pub active_tab: Option<TabId>,
    /// Where the overlay layer was painted (the palette or the confirmation of contract 46;
    /// the finder, the window-close confirmation or a question of contract 48; the registrant's
    /// dialog of contract 55); `None` when none was shown.
    pub overlay: Option<Rect>,
    /// The theme the render drew with: the appearance's mode resolved against the window's
    /// appearance (`hbs_shell.md` 48.20 item 4); `None` before the first render.
    pub theme: Option<Theme>,
    /// The dimensions the render drew with, the font sizes and the rem (contract 55,
    /// `hbs_shell.md` 55.7); `None` before the first render.
    pub metrics: Option<UiMetrics>,
    /// The active subview of the active document tab and where it was drawn (contract 55,
    /// 55.4); `None` while the active document tab has no subviews, no document tab is active,
    /// the center is not drawn, and before the first render.
    pub subview: Option<SubviewFrame>,
}
impl Default for ShellFrame {
    fn default() -> Self {
        Self {
            regions: [None; 5],
            splitters: [None; 4],
            title_drag: None,
            controls: [None; 3],
            status: None,
            context_choices: None,
            context_restored: [false; 3],
            context_shown: None,
            active_panels: std::array::from_fn(|_| None),
            title_token: Token::TitleBarBackground,
            too_small: false,
            tabs: Arc::new([]),
            active_tab: None,
            overlay: None,
            theme: None,
            metrics: None,
            subview: None,
        }
    }
}

/// What the shell shows in its overlay layer, over the window content (contract 46). One
/// at a time.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ShellOverlay {
    /// The command palette.
    Palette,
    /// The unsaved-changes confirmation for the document tab `tab`.
    UnsavedConfirm {
        tab: TabId,
    },
    /// The finder `id` (contract 48).
    Finder {
        id: FinderId,
    },
    /// The window-close confirmation (contract 48).
    CloseWindowConfirm,
    BenchCloseConfirm,
    /// The registrant's question `id` (contract 48).
    Prompt {
        id: SharedString,
    },
    /// The registrant's dialog `id` (contract 55).
    Dialog {
        id: DialogId,
    },
}

/// An open document tab (contract 46): its one view, or its subviews (contract 55).
struct OpenTab {
    info: TabInfo,
    tooltip: Option<SharedString>,
    body: OpenBody,
}

/// What an open document tab shows.
enum OpenBody {
    /// The one view of a tab of contracts 46 and 48.
    View { view: AnyView, focus: FocusHandle },
    /// The subviews of a tab of contract 55, one shown (`hbs_shell.md` 55.4).
    Subviews(TabSubviews),
}

impl OpenTab {
    /// The focus handle of what the tab shows: its one view, or its active subview.
    fn shown_focus(&self) -> &FocusHandle {
        match &self.body {
            OpenBody::View { focus, .. } => focus,
            OpenBody::Subviews(subviews) => &subviews.active().focus,
        }
    }

    /// Moves focus to `destination` when it is in what the tab shows, its view, or its active
    /// subview and the buttons of its switch strip: before the tab stops being drawn (46.4,
    /// 55.4 item 7; the kit's `restore_hidden_focus`).
    fn release_focus(&self, destination: &FocusHandle, window: &mut Window, cx: &mut App) {
        restore_hidden_focus(self.shown_focus(), destination, window, cx);
        if let OpenBody::Subviews(subviews) = &self.body {
            for button in &subviews.buttons {
                restore_hidden_focus(button, destination, window, cx);
            }
        }
    }
}

/// One entry of the center strip: a registered center panel (its index in registration
/// order) or a document tab.
#[derive(Clone, Debug, PartialEq, Eq)]
enum CenterItem {
    Panel(usize),
    Tab(TabId),
}

/// The overlay layer while it is shown: what it holds, where focus was and which center entry
/// was active when it opened (`hbs_shell.md` 46.6, "층이 닫힐 때의 포커스"), and the
/// subscription to its part, dropped with it. The registrant's dialog has none: the shell
/// hears nothing from it (55.5).
struct Layer {
    kind: LayerKind,
    return_focus: Option<FocusHandle>,
    return_item: Option<CenterItem>,
    _events: Option<Subscription>,
}

enum LayerKind {
    /// The palette, with the rows asked when it opened or when its list was last built anew.
    Palette {
        picker: Entity<Picker>,
        rows: Vec<PaletteRow>,
    },
    /// The unsaved-changes confirmation for the document tab `tab`.
    Confirm { tab: TabId, modal: Entity<Modal> },
    /// A finder with its list and its background run (contract 48).
    Finder(Box<FinderLayer>),
    /// The window-close confirmation (contract 48).
    CloseWindow { modal: Entity<Modal> },
    BenchClose {
        modal: Entity<Modal>,
        session: u64,
        review: bool,
    },
    /// The registrant's question `id` (contract 48).
    Prompt {
        id: SharedString,
        modal: Entity<Modal>,
    },
    /// The registrant's dialog `id` with its view (contract 55).
    Dialog { id: DialogId, view: AnyView },
}

pub struct Shell {
    focused_region: Option<Region>,
    appearance: Entity<UiAppearance>,
    state: LayoutState,
    layout: Layout,
    panels: [Vec<Content>; 5],
    /// The active registered panel of each region. At the center it is the registered panel
    /// that was active last, also while a document tab is active (`active_tab`).
    active: [Option<usize>; 5],
    /// The strips of the regions other than the center; `None` at the center index.
    tabs: [Option<Entity<TabBar>>; 5],
    /// The one center strip: the registered center panels, then the document tabs
    /// (contract 46).
    center_strip: Entity<TabBar>,
    regions: [FocusRegion; 5],
    title_focus: FocusRegion,
    status_focus: FocusRegion,
    root: FocusHandle,
    toggles: [FocusHandle; 5],
    toggle_labels: [SharedString; 5],
    splitters: [Entity<Splitter>; 4],
    menu: Entity<Menu>,
    menu_callbacks: Vec<MenuCallback>,
    status: Vec<Status>,
    status_scroll: ScrollHandle,
    title: SharedString,
    rejected: Option<RejectedState>,
    frame: Rc<RefCell<ShellFrame>>,
    /// The window the shell fills, for the strip updates of the calls that get no window.
    window: AnyWindowHandle,
    /// The open document tabs in strip order (contract 46).
    documents: Vec<OpenTab>,
    /// `documents` as the shared slice of `tabs()`, prepared when they change.
    document_tabs: Arc<[TabInfo]>,
    active_tab: Option<TabId>,
    /// The center entries in the order they were last activated, the latest last, each once.
    /// A closed tab leaves it; the entry that becomes active after a close is its last one
    /// (reference 9.2, `tabs.activate_on_close` `history`).
    history: Vec<CenterItem>,
    layer: Option<Layer>,
    commands: Vec<Command>,
    /// The close of the window that waits for the saves of a `모두 저장` (contract 48). It is
    /// not a layer: the keys and the palette work while it waits.
    pending_close: Option<PendingClose>,
    connected_bench: Option<u64>,
    /// The bench's state words in the status bar, drawn with `bench_style` (`ux.md` 3: every
    /// state label is an icon and words, FR-UXA-24).
    bench_status: Option<SharedString>,
    bench_style: BenchStatusStyle,
    /// Why the safety button cannot send now, in the window's language; `None` while it can
    /// (FX-UI2 request 4, FR-UXB-5).
    safety_reason: Option<SharedString>,
    /// Whether the safety button is drawn while no bench session is connected: the host has
    /// something a press makes safe without a connection (`set_safety_offered`, FX-SAFE2).
    safety_offered: bool,
    choice_labels: Option<([SharedString; 3], bool)>,
    /// Which choices the status bar says were restored (FX-AUTH).
    choice_restored: [bool; 3],
    choice_focus: [FocusHandle; 3],
    bench_close: Option<crate::BenchCloseRequest>,
    safety_focus: FocusHandle,
    /// The command each menu entry runs, when its registrant named one: the entry is disabled
    /// with that command's reason while it cannot run (FR-UXA-18).
    menu_commands: Vec<Option<SharedString>>,
    /// The menu entries' labels in both languages, as registered.
    menu_labels: Vec<(Option<SharedString>, SharedString)>,
    /// The reasons the menu shows now, one per entry; `None` for an enabled entry.
    menu_reasons: Vec<Option<OneLine>>,
}

/// The icon and tone of the bench's state label in the status bar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BenchStatusStyle {
    pub icon: Icon,
    pub tone: hbs_ui::StatusTone,
}

impl Default for BenchStatusStyle {
    fn default() -> Self {
        Self {
            icon: Icon::Info,
            tone: hbs_ui::StatusTone::Info,
        }
    }
}

/// The first tab index of the status bar's context choices: after the region buttons
/// (1 to 5) and the registered items (6 on), in the order they are drawn (FR-UXA-35).
const CHOICE_TAB_INDEX: isize = 1000;
impl EventEmitter<LayoutChanged> for Shell {}
impl EventEmitter<ShellNotice> for Shell {}

impl Shell {
    pub fn new(
        registry: Registry,
        appearance: Entity<UiAppearance>,
        prepared: PreparedLayout,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let mut panels: [Vec<Content>; 5] = std::array::from_fn(|_| Vec::new());
        let language = appearance.read(cx).snapshot().language;
        for p in registry.panels {
            // Its own region, or the one an earlier build gave it when the saved layout still
            // shows it there (`Panel::formerly_in`, package FX-AI).
            let region = p.placed(&prepared.state);
            panels[region.index()].push(Content {
                id: p.id,
                title: p
                    .titles
                    .map_or(p.title, |(en, ko)| language.label(en, ko).into()),
                titles: p.titles,
                view: (p.factory)(window, cx),
            });
        }
        let commands = registry.commands;
        let menu_callbacks = registry.menu.iter().map(|m| m.callback.clone()).collect();
        let menu_commands: Vec<Option<SharedString>> =
            registry.menu.iter().map(|m| m.command.clone()).collect();
        let menu_labels: Vec<(Option<SharedString>, SharedString)> = registry
            .menu
            .iter()
            .map(|m| (m.english.clone(), m.label.clone()))
            .collect();
        let entries = registry
            .menu
            .into_iter()
            .map(|m| MenuEntry::new(m.label).with_english(m.english))
            .collect();
        let [menu_english, menu_korean] = ["Menu", "메뉴"];
        let menu = cx.new(|cx| {
            Menu::new(menu_korean, entries, appearance.clone(), 0, cx).with_english(menu_english)
        });
        let tabs = std::array::from_fn(|i| {
            if i == CENTER || panels[i].is_empty() {
                None
            } else {
                Some(cx.new(|cx| {
                    TabBar::new(
                        panels[i].iter().map(|p| p.title.clone()).collect(),
                        appearance.clone(),
                        0,
                        cx,
                    )
                }))
            }
        });
        let center_strip = cx.new(|cx| TabBar::new(Vec::new(), appearance.clone(), 0, cx));
        let regions = std::array::from_fn(|i| FocusRegion::new(i as isize, cx));
        let status = registry
            .status
            .into_iter()
            .map(|item| Status {
                view: (item.factory)(window, cx),
                focus: cx.focus_handle(),
            })
            .collect();
        let splitters = std::array::from_fn(|i| {
            cx.new(|cx| {
                Splitter::new(
                    if i < 2 {
                        SplitAxis::Horizontal
                    } else {
                        SplitAxis::Vertical
                    },
                    extent(40., 20., 10., 10.),
                    appearance.clone(),
                    100,
                    cx,
                )
            })
        });
        let viewport = window.viewport_size();
        let layout = Layout::calculate(
            viewport.width.into(),
            viewport.height.into(),
            appearance.read(cx).snapshot().metrics.ui_font_size(),
            &prepared.state,
        );
        let mut this = Self {
            appearance: appearance.clone(),
            state: prepared.state,
            layout,
            panels,
            focused_region: None,
            active: [None; 5],
            tabs,
            center_strip,
            regions,
            title_focus: FocusRegion::new(-1, cx),
            status_focus: FocusRegion::new(5, cx),
            root: cx.focus_handle(),
            // The safety button is 0; the region buttons follow it (FR-UXA-35).
            toggles: std::array::from_fn(|i| focus_handle(i as isize + 1, cx)),
            toggle_labels: std::array::from_fn(|_| "".into()),
            splitters,
            menu,
            menu_callbacks,
            status,
            status_scroll: ScrollHandle::new(),
            title: "".into(),
            rejected: prepared.rejected,
            frame: Rc::new(RefCell::new(ShellFrame::default())),
            window: window.window_handle(),
            documents: Vec::new(),
            document_tabs: Arc::new([]),
            active_tab: None,
            history: Vec::new(),
            layer: None,
            commands,
            pending_close: None,
            connected_bench: None,
            bench_status: None,
            bench_style: BenchStatusStyle::default(),
            safety_reason: None,
            safety_offered: false,
            choice_labels: None,
            choice_restored: [false; 3],
            choice_focus: std::array::from_fn(|i| focus_handle(CHOICE_TAB_INDEX + i as isize, cx)),
            bench_close: None,
            safety_focus: focus_handle(0, cx),
            menu_reasons: vec![None; menu_commands.len()],
            menu_commands,
            menu_labels,
        };
        for region in Region::ALL {
            let i = region.index();
            this.active[i] = match this.state.regions[i].active_panel.as_ref() {
                Some(id) => this.panels[i].iter().position(|p| p.id.as_ref() == id),
                None => (!this.panels[i].is_empty()).then_some(0),
            };
            if let Some(index) = this.active[i] {
                this.state.regions[i].active_panel = Some(this.panels[i][index].id.to_string());
            }
            if i == CENTER {
                this.start_center_strip(window, cx);
                continue;
            }
            if let (Some(tab), Some(index)) = (&this.tabs[i], this.active[i]) {
                tab.update(cx, |tab, cx| {
                    if let Err(error) = tab.select(index, window, cx) {
                        panic!("validated initial tab: {error}");
                    }
                });
            }
            if let Some(tab) = &this.tabs[i] {
                cx.subscribe_in(
                    tab,
                    window,
                    move |this, _, event: &TabSelected, window, cx| {
                        // A registered panel gives the shell no focus handle, so for every
                        // cause focus stays where the strip put it: on the strip, or on its
                        // paging control for `Paging` (`hbs_shell.md` 46.4). The center strip
                        // reads the cause in `center_selected`.
                        let TabSelected {
                            index,
                            cause: _,
                            changed: _,
                        } = *event;
                        if let Some(panel) = this.panels[i].get(index) {
                            let id = panel.id.to_string();
                            // A hidden old panel must not retain a focused descendant.
                            this.active[i] = Some(index);
                            if this.state.regions[i].active_panel.as_ref() != Some(&id) {
                                this.state.regions[i].active_panel = Some(id);
                                this.changed(cx);
                            }
                            this.refresh(window, cx, None);
                        }
                    },
                )
                .detach();
            }
        }
        for i in 0..4 {
            cx.subscribe_in(
                &this.splitters[i],
                window,
                move |this, _, event: &SplitChanged, window, cx| {
                    let (r, value) = match i {
                        0 => (Region::Left, event.first_rem),
                        1 => (Region::Right, event.second_rem),
                        2 => (Region::Bottom, event.second_rem),
                        _ => (Region::Auxiliary, event.second_rem),
                    };
                    this.state.regions[r.index()].preferred = if i < 2 {
                        PreferredSize::WidthRem(value)
                    } else {
                        PreferredSize::HeightRem(value)
                    };
                    this.refresh(window, cx, Some(i));
                    this.changed(cx);
                },
            )
            .detach();
        }
        cx.subscribe_in(
            &this.menu,
            window,
            |this, _, event: &MenuSelected, window, cx| {
                if let Some(callback) = this.menu_callbacks.get(event.index).cloned() {
                    // Deferred, as command runs are (S1-CG plan G-6, GD-30): the callback
                    // runs after the shell's update has ended, so it may call the shell.
                    window.defer(cx, move |window, cx| callback(window, cx));
                }
            },
        )
        .detach();
        for i in 0..5 {
            cx.on_focus(&this.toggles[i], window, move |this, _, cx| {
                this.status_scroll.scroll_to_item(i);
                cx.notify();
            })
            .detach();
        }
        for region in Region::ALL {
            cx.on_focus_in(
                &this.regions[region.index()].focus_handle(),
                window,
                move |shell, _, _| {
                    shell.focused_region = Some(region);
                },
            )
            .detach();
        }
        for (i, item) in this.status.iter().enumerate() {
            cx.on_focus_in(&item.focus, window, move |this, _, cx| {
                this.status_scroll.scroll_to_item(6 + i);
                cx.notify();
            })
            .detach();
        }
        let mut last_language = appearance.read(cx).snapshot().language;
        cx.observe_in(&appearance, window, move |this, appearance, window, cx| {
            let language = appearance.read(cx).snapshot().language;
            if last_language != language {
                last_language = language;
                for (i, panels) in this.panels.iter_mut().enumerate() {
                    if !panels.iter().any(|p| p.titles.is_some()) {
                        continue;
                    }
                    for p in panels.iter_mut() {
                        if let Some((en, ko)) = p.titles {
                            p.title = language.label(en, ko).into();
                        }
                    }
                    if let Some(tabs) = &this.tabs[i] {
                        let items = panels
                            .iter()
                            .map(|p| hbs_ui::tabs::TabItem::new(p.title.clone()))
                            .collect();
                        tabs.update(cx, |tab, cx| tab.set_items(items, window, cx))
                            .unwrap_or_else(|e| panic!("registered panel title: {e:?}"));
                    }
                }
                this.sync_strip(window, cx);
                this.relabel_palette(language, window, cx);
                this.relabel_finder(language, window, cx);
            }
            this.refresh(window, cx, None);
        })
        .detach();
        cx.observe_window_bounds(window, |this, window, cx| {
            let bounds = window.window_bounds();
            let rect = Rect::from(bounds.get_bounds());
            let maximized = window.is_maximized();
            let changed = rect != this.state.normal_bounds || maximized != this.state.maximized;
            this.state.normal_bounds = rect;
            this.state.maximized = maximized;
            this.refresh(window, cx, None);
            if changed {
                this.changed(cx);
            }
        })
        .detach();
        cx.observe_window_activation(window, |_, _, cx| cx.notify())
            .detach();
        this.watch_window_close(window, cx);
        this.refresh(window, cx, None);
        this.sync_menu(window, cx);
        this.apply_window_title(window);
        let initial_focus = if this.layout.regions[Region::Center.index()].is_some() {
            this.regions[Region::Center.index()].focus_handle()
        } else {
            this.status_focus.focus_handle()
        };
        window.focus(&initial_focus, cx);
        this
    }
    pub fn state(&self) -> LayoutState {
        self.state.clone()
    }
    pub fn layout(&self) -> Layout {
        self.layout
    }
    pub fn frame(&self) -> ShellFrame {
        self.frame.borrow().clone()
    }
    pub fn rejected_state(&self) -> Option<&RejectedState> {
        self.rejected.as_ref()
    }
    /// The center's line after a rejected layout state, in `language`: the reason, then the
    /// words that the default layout is shown (contract 4).
    pub fn restore_message(&self, language: hbs_ui::UiLanguage) -> Option<SharedString> {
        self.rejected.as_ref().map(|rejected| {
            hbs_ui::ui_format!(
                language,
                "Layout restore error: {} · Default layout",
                "배치 복원 오류: {} · 기본 배치",
                rejected.reason.text_in(language)
            )
            .into()
        })
    }
    /// The title bar's words: the open folder and the active file. The window's own title
    /// (the taskbar's and Alt+Tab's) is the same words and the app's name after them, or the
    /// app's name alone, which the title bar shows too when there is nothing else (FR-UXA-40).
    pub fn set_title(
        &mut self,
        folder: Option<SharedString>,
        file: Option<SharedString>,
        cx: &mut Context<Self>,
    ) {
        let title: SharedString = match (folder, file) {
            (Some(a), Some(b)) => format!("{a} / {b}").into(),
            (Some(a), None) | (None, Some(a)) => a,
            (None, None) => "".into(),
        };
        if title == self.title {
            return;
        }
        self.title = title;
        let handle = self.window;
        let shell = cx.weak_entity();
        cx.defer(move |cx| {
            let _ = handle.update(cx, |_, window, cx| {
                let _ = shell.read_with(cx, |shell, _| shell.apply_window_title(window));
            });
        });
        cx.notify();
    }

    /// The title the window has: the title bar's words and the app's name.
    pub fn window_title(&self) -> SharedString {
        if self.title.is_empty() {
            APP_NAME.into()
        } else {
            format!("{} — {APP_NAME}", self.title).into()
        }
    }

    fn apply_window_title(&self, window: &mut Window) {
        window.set_window_title(&self.window_title());
    }
    pub fn set_open(
        &mut self,
        region: Region,
        open: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.state.regions[region.index()].open != open {
            self.state.regions[region.index()].open = open;
            self.refresh(window, cx, None);
            self.changed(cx);
        }
    }
    pub fn set_preferred(
        &mut self,
        region: Region,
        value: PreferredSize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<(), StateError> {
        let mut proposed = self.state.clone();
        proposed.regions[region.index()].preferred = value;
        proposed.validate()?;
        if proposed != self.state {
            self.state = proposed;
            self.refresh(window, cx, None);
            self.changed(cx);
        }
        Ok(())
    }
    fn changed(&self, cx: &mut Context<Self>) {
        cx.emit(LayoutChanged {
            state: self.state.clone(),
        });
        cx.notify();
    }
    fn refresh(&mut self, window: &mut Window, cx: &mut Context<Self>, keep_split: Option<usize>) {
        let style = self.appearance.read(cx).snapshot();
        let metrics = style.metrics;
        let lang = style.language;
        let rem = metrics.ui_font_size();
        window.set_rem_size(px(rem));
        let size = window.viewport_size();
        let next = Layout::calculate(size.width.into(), size.height.into(), rem, &self.state);
        let destination = if next.regions[1].is_some() {
            self.regions[1].focus_handle()
        } else {
            self.status_focus.focus_handle()
        };
        for i in 0..5 {
            if next.regions[i].is_none() {
                restore_hidden_focus(&self.regions[i].focus_handle(), &destination, window, cx);
            }
            self.toggle_labels[i] = format!(
                "{} · {}",
                Region::ALL[i].label_in(lang),
                match next.visibility[i] {
                    Visibility::Open => lang.label("Open", "열림"),
                    Visibility::Closed => lang.label("Closed", "닫힘"),
                    Visibility::SpaceLimited => lang.label("Limited space", "공간 부족"),
                }
            )
            .into();
        }
        let splitter_owner = |i: usize, l: &Layout| match i {
            0 => Region::Left,
            1 => {
                if l.regions[2].is_some() {
                    Region::Right
                } else {
                    Region::Auxiliary
                }
            }
            2 => Region::Bottom,
            _ => Region::Auxiliary,
        };
        for i in 0..4 {
            if self.layout.splitters[i].is_some()
                && (next.splitters[i].is_none()
                    || splitter_owner(i, &self.layout) != splitter_owner(i, &next))
            {
                let focus = self.splitters[i].focus_handle(cx);
                restore_hidden_focus(&focus, &destination, window, cx);
            }
            if next.splitters[i].is_some() && keep_split != Some(i) {
                let (region, min_first, min_second) = match i {
                    0 => (Region::Left, SIDE_MIN[0], CENTER_W),
                    1 => (Region::Right, CENTER_W, SIDE_MIN[1]),
                    2 => (Region::Bottom, CENTER_H, LOWER_MIN),
                    _ => (Region::Auxiliary, LOWER_MIN, LOWER_MIN),
                };
                let pref = self.state.regions[region.index()].preferred.value();
                // Splitter values describe preferences, not compressed pixels.
                // Keep its drag coordinate system until an external size change.
                let available = if i < 2 {
                    f32::from(size.width) / rem - 0.5
                } else {
                    next.body.height / rem - 0.5
                };
                let total = available
                    .min(crate::state::MAX_PREFERRED_REM)
                    .max(pref + if i == 0 { min_second } else { min_first });
                let first = if i == 0 { pref } else { total - pref };
                self.splitters[i].update(cx, |s, cx| {
                    s.set_extent(extent(total, first, min_first, min_second), cx)
                });
            }
        }
        self.layout = next;
        cx.notify();
    }
    fn move_region(&mut self, reverse: bool, window: &mut Window, cx: &mut Context<Self>) {
        // While an overlay is shown the region keys do nothing (46.6, 48.3).
        if self.layer.is_some() {
            return;
        }
        self.menu.update(cx, |menu, cx| menu.close(window, cx));
        // Title, left, center, right, auxiliary, bottom, status. Only present
        // regions participate; no registration or panel handle list is copied.
        let handles = [
            Some(self.title_focus.focus_handle()),
            self.layout.regions[0].map(|_| self.regions[0].focus_handle()),
            self.layout.regions[1].map(|_| self.regions[1].focus_handle()),
            self.layout.regions[2].map(|_| self.regions[2].focus_handle()),
            self.layout.regions[4].map(|_| self.regions[4].focus_handle()),
            self.layout.regions[3].map(|_| self.regions[3].focus_handle()),
            Some(self.status_focus.focus_handle()),
        ];
        let current = handles
            .iter()
            .position(|h| h.as_ref().is_some_and(|h| h.contains_focused(window, cx)))
            .unwrap_or(0);
        for step in 1..=handles.len() {
            let i = if reverse {
                (current + handles.len() - step) % handles.len()
            } else {
                (current + step) % handles.len()
            };
            if let Some(handle) = &handles[i] {
                window.focus(handle, cx);
                break;
            }
        }
    }
    fn title_bar(&self, style: UiStyle) -> impl IntoElement {
        let token = self.frame.borrow().title_token;
        let mut row = div()
            .flex()
            .size_full()
            .items_center()
            .child(div().flex_shrink_0().child(self.menu.clone()))
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .flex()
                    .items_center()
                    .window_control_area(WindowControlArea::Drag)
                    .child(TruncatedLabel::new(
                        "title-label",
                        if self.title.is_empty() {
                            SharedString::new_static(APP_NAME)
                        } else {
                            self.title.clone()
                        },
                        self.appearance.clone(),
                    ))
                    .child(probe(self.frame.clone(), Probe::Drag)),
            );
        for (i, (area, icon)) in [
            (WindowControlArea::Min, Icon::Minus),
            (WindowControlArea::Max, Icon::Square),
            (WindowControlArea::Close, Icon::Close),
        ]
        .into_iter()
        .enumerate()
        {
            row = row.child(
                div()
                    .relative()
                    .w(px(style.metrics.rem_pixels(3.)))
                    .h_full()
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .window_control_area(area)
                    .hover(move |s| s.bg(style.theme.color(Token::ElementHover)))
                    .child(icon.draw(style.theme, Token::Icon, style.metrics))
                    .child(probe(self.frame.clone(), Probe::Control(i))),
            );
        }
        place(
            self.title_focus
                .element("title", style, row)
                .bg(style.theme.color(token)),
            self.layout.title,
        )
    }
    fn region(
        &self,
        region: Region,
        rect: Rect,
        style: UiStyle,
        shell: &WeakEntity<Self>,
    ) -> impl IntoElement {
        let i = region.index();
        let mut content = div().relative().size_full().flex().flex_col();
        if region == Region::Center {
            // The one center strip shows while an entry of it is active, also a single
            // registered panel or a single document tab.
            if self.active_item().is_some() {
                content = content.child(
                    div()
                        .flex_shrink_0()
                        .h(px(style.metrics.tab_height()))
                        .child(self.center_strip.clone()),
                );
            }
        } else if let Some(tab) = &self.tabs[i] {
            // Lower tabs are visible, including a single panel.
            // Other regions show a strip only when more than one is registered.
            if self.active[i].is_some() && (region == Region::Bottom || self.panels[i].len() > 1) {
                content = content.child(
                    div()
                        .flex_shrink_0()
                        .h(px(style.metrics.tab_height()))
                        .child(tab.clone()),
                );
            }
        }
        let body = div().flex_1().min_h_0().min_w_0().overflow_hidden();
        // An active document tab shows its view, also after a rejected layout state. Without
        // one, the restore message stands above the active registered panel, which stays
        // usable for the whole run (judgment 96 D-15, FR-UXA-15).
        let document = if region == Region::Center {
            self.active_document()
        } else {
            None
        };
        let panel = |body: Div| {
            if let Some(index) = self.active[i] {
                body.child(self.panels[i][index].view.clone())
            } else {
                body.child(hbs_ui::painted_text(
                    style.language.label("No panels", "패널 없음"),
                ))
            }
        };
        let body = if let Some(tab) = document {
            match &tab.body {
                OpenBody::View { view, .. } => body.child(view.clone()),
                OpenBody::Subviews(subviews) => {
                    body.child(self.subview_body(&tab.info.id, subviews, style, shell))
                }
            }
        } else if let Some(message) = (region == Region::Center)
            .then(|| self.restore_message(style.language))
            .flatten()
        {
            body.flex()
                .flex_col()
                .child(
                    div()
                        .debug_selector(|| "shell-restore-message".into())
                        .flex()
                        .flex_shrink_0()
                        .items_center()
                        .gap(px(style.metrics.space()))
                        .child(Icon::Error.draw(style.theme, Token::Error, style.metrics))
                        .child(hbs_ui::painted_text(message)),
                )
                .child(panel(div().flex_1().min_h_0().min_w_0().overflow_hidden()))
        } else {
            panel(body)
        };
        content = content.child(body);
        for index in 0..4 {
            let owner = match index {
                0 => Region::Left,
                1 => {
                    if self.layout.regions[2].is_some() {
                        Region::Right
                    } else {
                        Region::Auxiliary
                    }
                }
                2 => Region::Bottom,
                _ => Region::Auxiliary,
            };
            if owner == region
                && let Some(split) = self.layout.splitters[index]
            {
                content = content.child(
                    div()
                        .absolute()
                        .left(px(split.x - rect.x))
                        .top(px(split.y - rect.y))
                        .w(px(split.width))
                        .h(px(split.height))
                        .child(self.splitters[index].clone())
                        .child(probe(self.frame.clone(), Probe::Split(index))),
                );
            }
        }
        place(
            self.regions[i]
                .element(("region", i), style, content)
                .relative()
                .bg(style.theme.color(if region == Region::Center {
                    Token::EditorBackground
                } else {
                    Token::PanelBackground
                }))
                .child(probe(self.frame.clone(), Probe::Region(i))),
            rect,
        )
    }
    fn status_bar(
        &self,
        style: UiStyle,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let focused_item = self
            .toggles
            .iter()
            .position(|f| f.is_focused(window))
            .or_else(|| {
                self.status
                    .iter()
                    .position(|s| s.focus.contains_focused(window, cx))
                    .map(|i| 6 + i)
            });
        let scroll = self.status_scroll.clone();
        let weak = cx.weak_entity();
        let mut row = div()
            .id("status-scroll")
            .debug_selector(|| "shell-status-scroll".into())
            .flex()
            .size_full()
            .overflow_x_scroll()
            .track_scroll(&self.status_scroll);
        for region in Region::ALL {
            let i = region.index();
            let weak = cx.weak_entity();
            let open = self.state.regions[i].open;
            let icon = match region {
                Region::Left => Icon::Left,
                Region::Right | Region::Auxiliary => Icon::Right,
                Region::Bottom => Icon::Bottom,
                Region::Center => Icon::Square,
            };
            row = row.child(
                div()
                    .id(("toggle", i))
                    .debug_selector(move || format!("shell-toggle-{i}"))
                    .flex_shrink_0()
                    .child(
                        Button::new(
                            ("toggle-button", i),
                            self.toggle_labels[i].clone(),
                            &self.toggles[i],
                            self.appearance.clone(),
                        )
                        .icon(icon)
                        .selected(open)
                        .on_activate(move |window, cx| {
                            let _ = weak.update(cx, |this, cx| {
                                this.set_open(region, !this.state.regions[i].open, window, cx)
                            });
                        }),
                    ),
            );
        }
        row = row.child(div().flex_1().min_w(px(style.metrics.padding())));
        for (i, item) in self.status.iter().enumerate() {
            row = row.child(
                div()
                    .id(("status-item", i))
                    .track_focus(&item.focus)
                    .tab_index((6 + i) as isize)
                    .tab_stop(false)
                    .tab_group()
                    .flex_shrink_0()
                    .child(item.view.clone()),
            );
        }
        let mut content = div().flex().size_full();
        if self.safety_drawn() {
            content = content.child(
                div()
                    .debug_selector(|| "shell-safe-first".into())
                    .flex_shrink_0()
                    .child(
                        Button::new(
                            "bench-safe",
                            style.language.label("Make safe", "안전 상태로"),
                            &self.safety_focus,
                            self.appearance.clone(),
                        )
                        // Drawn disabled with its reason while no request can go; a press
                        // still asks, and the notice says why nothing was sent.
                        .unavailable(self.safety_reason.as_ref().map(|reason| {
                            SharedString::from(hbs_ui::ui_format!(
                                style.language,
                                "Unavailable ({reason})",
                                "쓸 수 없음({reason})"
                            ))
                        }))
                        .on_activate(|window, cx| {
                            window.dispatch_action(Box::new(crate::MakeSafe), cx)
                        }),
                    ),
            );
        }
        content = content.child(row.min_w_0().flex_1());
        if let Some(status) = &self.bench_status {
            let label = status.clone();
            content = content.child(
                div()
                    .debug_selector(move || format!("bench-status-{label}"))
                    .flex_shrink_0()
                    .children(
                        hbs_ui::StatusLabel::new(
                            status.clone(),
                            self.bench_style.icon,
                            self.bench_style.tone,
                            self.appearance.clone(),
                        )
                        .ok(),
                    ),
            );
        }
        if let Some((labels, enabled)) = &self.choice_labels {
            for (index, (choice, id)) in [
                (ContextChoice::Dut, "status-pick-dut"),
                (ContextChoice::Bench, "status-pick-bench"),
                (ContextChoice::Target, "status-pick-target"),
            ]
            .into_iter()
            .enumerate()
            {
                let weak = cx.weak_entity();
                content = content.child(
                    Button::new(
                        id,
                        context_label(&labels[index], self.choice_restored[index], style.language),
                        &self.choice_focus[index],
                        self.appearance.clone(),
                    )
                    .disabled(!*enabled)
                    .on_activate(move |_, cx| {
                        let _ = weak.update(cx, |_, cx| cx.emit(choice));
                    }),
                );
            }
        }
        place(
            self.status_focus
                .element("status", style, content)
                .bg(style.theme.color(Token::StatusBarBackground))
                .child(probe(self.frame.clone(), Probe::Status))
                .child(
                    canvas(
                        |_, _, _| {},
                        move |_, _, _, cx| {
                            // Reflow may hide an already-focused item without another
                            // focus event. Check the newly painted geometry once and
                            // request another frame only if horizontal reveal is needed.
                            let Some(item) = focused_item.and_then(|i| scroll.bounds_for_item(i))
                            else {
                                return;
                            };
                            let viewport = scroll.bounds();
                            let left = item.left() + scroll.offset().x;
                            let right = item.right() + scroll.offset().x;
                            // Tolerate subpixel arithmetic; an oversized item aligns left.
                            let clipped = if item.size.width > viewport.size.width {
                                (left - viewport.left()).abs() > px(0.01)
                            } else {
                                left < viewport.left() - px(0.01)
                                    || right > viewport.right() + px(0.01)
                            };
                            if clipped && let Some(index) = focused_item {
                                scroll.scroll_to_item(index);
                                let _ = weak.update(cx, |_, cx| cx.notify());
                            }
                        },
                    )
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full(),
                ),
            self.layout.status,
        )
    }
    /// The overlay layer over the window content, as the last child of the root, with the
    /// probe that records where it was painted (`ShellFrame::overlay`).
    fn overlay_element(&self, layer: &Layer, style: UiStyle, cx: &mut Context<Self>) -> Div {
        let picker_box = |picker: &Entity<Picker>| {
            div()
                .w(px(style.metrics.rem_pixels(PICKER_BOX_WIDTH_REM)))
                .max_w_full()
                .p(px(style.metrics.padding()))
                .child(picker.clone())
                .into_any_element()
        };
        let content: AnyElement = match &layer.kind {
            LayerKind::Palette { picker, .. } => picker_box(picker),
            LayerKind::Finder(finder) => picker_box(&finder.picker),
            LayerKind::Confirm { modal, .. }
            | LayerKind::BenchClose { modal, .. }
            | LayerKind::CloseWindow { modal }
            | LayerKind::Prompt { modal, .. } => modal.clone().into_any_element(),
            // The registrant's view as it is: its own size, no width from the shell (55.5).
            LayerKind::Dialog { view, .. } => view.clone().into_any_element(),
        };
        let outside =
            cx.listener(|this, _: &MouseDownEvent, window, cx| this.outside_press(window, cx));
        div()
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .child(overlay_layer(style, content, outside))
            .child(probe(self.frame.clone(), Probe::Overlay))
    }
    /// A press outside the box of the overlay layer: a choosing layer closes (the palette;
    /// a finder with `Dismissed`), a question layer and the registrant's dialog do nothing
    /// (46.6, 48.3, 55.5). Either way the press reaches nothing below the layer.
    fn outside_press(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        match self.layer {
            Some(Layer {
                kind: LayerKind::Palette { .. },
                ..
            }) => self.close_layer(window, cx),
            Some(Layer {
                kind: LayerKind::Finder(_),
                ..
            }) => self.dismiss_finder(window, cx),
            _ => {}
        }
    }
}
impl Render for Shell {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let style = self.appearance.read(cx).snapshot();
        // The subview of the active document tab, when the center is drawn; its body and its
        // switch strip are recorded where they are painted (55.4 item 9).
        let center_drawn = !self.layout.too_small && self.layout.regions[CENTER].is_some();
        let subview = self
            .active_document()
            .filter(|_| center_drawn)
            .and_then(|tab| match &tab.body {
                OpenBody::Subviews(subviews) => Some(SubviewFrame {
                    tab: tab.info.id.clone(),
                    subview: subviews.active().id.clone(),
                    body: None,
                    strip: None,
                }),
                OpenBody::View { .. } => None,
            });
        *self.frame.borrow_mut() = ShellFrame {
            title_token: if window.is_window_active() {
                Token::TitleBarBackground
            } else {
                Token::TitleBarInactiveBackground
            },
            too_small: self.layout.too_small,
            context_choices: self.choice_labels.clone(),
            context_restored: self.choice_restored,
            context_shown: self.choice_labels.as_ref().map(|(labels, _)| {
                std::array::from_fn(|index| {
                    context_label(&labels[index], self.choice_restored[index], style.language)
                })
            }),
            // While a document tab is active no registered panel is shown at the center.
            active_panels: std::array::from_fn(|i| {
                if i == CENTER && self.active_tab.is_some() {
                    None
                } else {
                    self.active[i].map(|index| self.panels[i][index].id.clone())
                }
            }),
            tabs: self.document_tabs.clone(),
            active_tab: self.active_tab.clone(),
            theme: Some(style.theme),
            metrics: Some(style.metrics),
            subview,
            ..ShellFrame::default()
        };
        let shell = cx.weak_entity();
        let mut root = focus_scope("shell", &self.root, style)
            .key_context("Shell")
            .relative()
            .size_full()
            .bg(style.theme.color(Token::Background))
            .on_action(
                cx.listener(|this, _: &NextRegion, window, cx| this.move_region(false, window, cx)),
            )
            .on_action(cx.listener(|this, _: &PreviousRegion, window, cx| {
                this.move_region(true, window, cx)
            }))
            .on_action(cx.listener(|this, _: &OpenMenu, window, cx| {
                // The menu key does nothing while the overlay is shown (46.6).
                if this.layer.is_none() {
                    this.sync_menu(window, cx);
                    this.menu.update(cx, |m, cx| m.toggle(window, cx))
                }
            }))
            .on_action(cx.listener(|this, _: &TogglePalette, window, cx| {
                // The only error is another overlay being shown; then the key does nothing
                // (46.8, 48.3).
                let _ = this.toggle_palette(window, cx);
            }))
            .on_action(cx.listener(|this, _: &SaveTab, window, cx| {
                this.shell_command(ShellCommand::Save, window, cx)
            }))
            .on_action(cx.listener(|this, _: &CloseTab, window, cx| {
                this.shell_command(ShellCommand::Close, window, cx)
            }))
            .on_action(cx.listener(|this, _: &NextTab, window, cx| {
                this.shell_command(ShellCommand::Next, window, cx)
            }))
            .on_action(cx.listener(|this, _: &PreviousTab, window, cx| {
                this.shell_command(ShellCommand::Previous, window, cx)
            }))
            .on_action(cx.listener(|this, _: &ToggleFileFinder, window, cx| {
                this.file_finder_key(window, cx)
            }))
            .on_action(cx.listener(|this, _: &OpenSettings, window, cx| {
                this.command_key(crate::SETTINGS_OPEN, window, cx)
            }))
            .on_action(
                cx.listener(|s, _: &crate::keymap::SwitchTestFormat, w, cx| {
                    s.command_key(SWITCH_FORMAT_COMMAND, w, cx)
                }),
            )
            .on_action(cx.listener(|s, _: &crate::keymap::DebugContinue, w, cx| {
                s.command_key(crate::DEBUG_COMMANDS[0].1, w, cx)
            }))
            .on_action(cx.listener(|s, _: &crate::keymap::DebugPause, w, cx| {
                s.command_key(crate::DEBUG_COMMANDS[1].1, w, cx)
            }))
            .on_action(
                cx.listener(|s, _: &crate::keymap::ToggleBreakpoint, w, cx| {
                    s.command_key(crate::DEBUG_COMMANDS[2].1, w, cx)
                }),
            )
            .on_action(cx.listener(|s, _: &crate::keymap::DebugOver, w, cx| {
                s.command_key(crate::DEBUG_COMMANDS[3].1, w, cx)
            }))
            .on_action(cx.listener(|s, _: &crate::keymap::DebugIn, w, cx| {
                s.command_key(crate::DEBUG_COMMANDS[4].1, w, cx)
            }))
            .on_action(cx.listener(|s, _: &crate::keymap::DebugOut, w, cx| {
                s.command_key(crate::DEBUG_COMMANDS[5].1, w, cx)
            }))
            .child(self.title_bar(style));
        // Contract 55: four keys that run a registrant's command, as `ctrl-,` does (55.3).
        root =
            root.on_action(cx.listener(|this, _: &RunStart, window, cx| {
                this.command_key(RUN_START, window, cx)
            }))
            .on_action(
                cx.listener(|this, _: &RunStop, window, cx| this.command_key(RUN_STOP, window, cx)),
            )
            .on_action(
                cx.listener(|this, _: &RunRerun, window, cx| {
                    this.command_key(RUN_RERUN, window, cx)
                }),
            )
            .on_action(cx.listener(|this, _: &OpenReview, window, cx| {
                this.command_key(REVIEW_COMMAND, window, cx)
            }))
            .on_action(cx.listener(|this, _: &ShowProblems, window, cx| {
                this.command_key(PROBLEMS_SHOW, window, cx)
            }));
        if self.layout.too_small {
            root = root.child(
                place(
                    div()
                        .id("too-small")
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_color(style.theme.color(Token::Text)),
                    self.layout.body,
                )
                .child(style.language.label("Window too small", "창이 너무 작음")),
            );
        } else {
            for region in Region::ALL {
                if let Some(rect) = self.layout.regions[region.index()] {
                    root = root.child(self.region(region, rect, style, &shell));
                }
            }
        }
        root = root.child(self.status_bar(style, window, cx));
        if let Some(layer) = &self.layer {
            root = root.child(self.overlay_element(layer, style, cx));
        }
        root
    }
}

fn extent(total: f32, first: f32, min_first: f32, min_second: f32) -> SplitExtent {
    match SplitExtent::new(total, first, min_first, min_second) {
        Ok(value) => value,
        Err(error) => panic!("internal validated split geometry: {error}"),
    }
}
fn place(view: Stateful<Div>, rect: Rect) -> Stateful<Div> {
    view.absolute()
        .left(px(rect.x))
        .top(px(rect.y))
        .w(px(rect.width))
        .h(px(rect.height))
}
#[derive(Clone, Copy)]
enum Probe {
    Region(usize),
    Split(usize),
    Drag,
    Control(usize),
    Status,
    Overlay,
    /// The body of the active subview (contract 55): `SubviewFrame::body`.
    SubviewBody,
    /// The switch strip of the active document tab (contract 55): `SubviewFrame::strip`.
    SubviewStrip,
}
fn probe(frame: Rc<RefCell<ShellFrame>>, part: Probe) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |bounds: Bounds<Pixels>, _, _, _| {
            let rect = Rect::from(bounds);
            let mut frame = frame.borrow_mut();
            match part {
                Probe::Region(i) => frame.regions[i] = Some(rect),
                Probe::Split(i) => frame.splitters[i] = Some(rect),
                Probe::Drag => frame.title_drag = Some(rect),
                Probe::Control(i) => frame.controls[i] = Some(rect),
                Probe::Status => frame.status = Some(rect),
                Probe::Overlay => frame.overlay = Some(rect),
                // The render named the subview it drew; these are painted only inside it.
                Probe::SubviewBody => {
                    if let Some(subview) = frame.subview.as_mut() {
                        subview.body = Some(rect);
                    }
                }
                Probe::SubviewStrip => {
                    if let Some(subview) = frame.subview.as_mut() {
                        subview.strip = Some(rect);
                    }
                }
            }
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

#[cfg(test)]
#[path = "shell_tests.rs"]
mod tests;
