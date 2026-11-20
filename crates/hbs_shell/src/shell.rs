// GPUI window controls, subscriptions and paint probes use the Apache-2.0
// APIs listed in ../NOTICE.md. Composition and state transitions are original.
use crate::{
    Command, DocumentTab, Layout, LayoutState, PreferredSize, PreparedLayout, Rect, Region,
    Registry, RejectedState, ShellError, StateError, TabError, TabEvent, TabId, TabInfo,
    Visibility,
};
use crate::{
    keymap::{NextRegion, OpenMenu, PreviousRegion},
    layout::{CENTER_H, CENTER_W, LOWER_MIN, SIDE_MIN},
    registry::MenuCallback,
};
use gpui::{
    AnyView, Bounds, Context, Div, Entity, EventEmitter, FocusHandle, Focusable, Pixels, Render,
    ScrollHandle, SharedString, Stateful, Window, WindowControlArea, canvas, div, prelude::*, px,
};
use hbs_ui::{
    Button, FocusRegion, TruncatedLabel, UiAppearance, UiStyle, focus_handle, focus_scope,
    icons::Icon,
    menu::{Menu, MenuEntry, MenuSelected},
    modal::Modal,
    picker::Picker,
    restore_hidden_focus,
    split::{SplitAxis, SplitChanged, SplitExtent, Splitter},
    tabs::{TabBar, TabSelected},
    theme::Token,
};
use std::{cell::RefCell, rc::Rc, sync::Arc};

struct Content {
    id: SharedString,
    title: SharedString,
    view: AnyView,
}
struct Status {
    view: AnyView,
    focus: FocusHandle,
}
#[derive(Clone, Debug, PartialEq)]
pub struct LayoutChanged {
    pub state: LayoutState,
}
#[derive(Clone, Debug)]
pub struct ShellFrame {
    pub regions: [Option<Rect>; 5],
    pub splitters: [Option<Rect>; 4],
    pub title_drag: Option<Rect>,
    pub controls: [Option<Rect>; 3],
    pub status: Option<Rect>,
    pub active_panels: [Option<SharedString>; 5],
    pub title_token: Token,
    pub too_small: bool,
    /// The open document tabs of the render, the same shared slice as `Shell::tabs`
    /// (contract 46). Cloning it copies a handle, not the tabs.
    pub tabs: Arc<[TabInfo]>,
    /// The active document tab of the render; `None` while a registered panel or nothing
    /// is active (contract 46).
    pub active_tab: Option<TabId>,
    /// Where the overlay layer (palette or confirmation) was painted; `None` when none was
    /// shown (contract 46).
    pub overlay: Option<Rect>,
}
impl Default for ShellFrame {
    fn default() -> Self {
        Self {
            regions: [None; 5],
            splitters: [None; 4],
            title_drag: None,
            controls: [None; 3],
            status: None,
            active_panels: std::array::from_fn(|_| None),
            title_token: Token::TitleBarBackground,
            too_small: false,
            tabs: Arc::new([]),
            active_tab: None,
            overlay: None,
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
    UnsavedConfirm { tab: TabId },
}

pub struct Shell {
    appearance: Entity<UiAppearance>,
    state: LayoutState,
    layout: Layout,
    panels: [Vec<Content>; 5],
    active: [Option<usize>; 5],
    tabs: [Option<Entity<TabBar>>; 5],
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
    restore_message: Option<SharedString>,
    frame: Rc<RefCell<ShellFrame>>,
    /// The open document tabs in strip order, prepared when they change (contract 46).
    document_tabs: Arc<[TabInfo]>,
    active_tab: Option<TabId>,
    overlay: Option<ShellOverlay>,
    palette: Option<Entity<Picker>>,
    confirmation: Option<Entity<Modal>>,
    #[expect(
        dead_code,
        reason = "contract 46 skeleton: the palette that lists and runs commands comes with package S1-G2"
    )]
    commands: Vec<Command>,
}
impl EventEmitter<LayoutChanged> for Shell {}
impl EventEmitter<TabEvent> for Shell {}

impl Shell {
    pub fn new(
        registry: Registry,
        appearance: Entity<UiAppearance>,
        prepared: PreparedLayout,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let mut panels: [Vec<Content>; 5] = std::array::from_fn(|_| Vec::new());
        for p in registry.panels {
            panels[p.region.index()].push(Content {
                id: p.id,
                title: p.title,
                view: (p.factory)(window, cx),
            });
        }
        let commands = registry.commands;
        let menu_callbacks = registry.menu.iter().map(|m| m.callback.clone()).collect();
        let entries = registry
            .menu
            .into_iter()
            .map(|m| MenuEntry::new(m.label))
            .collect();
        let menu = cx.new(|cx| Menu::new("메뉴", entries, appearance.clone(), 0, cx));
        let tabs = std::array::from_fn(|i| {
            if panels[i].is_empty() {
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
        let restore_message = prepared
            .rejected
            .as_ref()
            .map(|r| format!("배치 복원 오류: {} · 기본 배치", r.reason).into());
        let mut this = Self {
            appearance: appearance.clone(),
            state: prepared.state,
            layout,
            panels,
            active: [None; 5],
            tabs,
            regions,
            title_focus: FocusRegion::new(-1, cx),
            status_focus: FocusRegion::new(5, cx),
            root: cx.focus_handle(),
            toggles: std::array::from_fn(|i| focus_handle(i as isize, cx)),
            toggle_labels: std::array::from_fn(|_| "".into()),
            splitters,
            menu,
            menu_callbacks,
            status,
            status_scroll: ScrollHandle::new(),
            title: "".into(),
            rejected: prepared.rejected,
            restore_message,
            frame: Rc::new(RefCell::new(ShellFrame::default())),
            document_tabs: Arc::new([]),
            active_tab: None,
            overlay: None,
            palette: None,
            confirmation: None,
            commands,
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
                        // Focus after a selection depends on its cause only for a document
                        // tab, which takes focus on `Pointer` (S1-CG plan 3.6; document tabs
                        // come with package S1-G2). A registered panel gives the shell no
                        // focus handle, so for every cause focus stays where the strip put
                        // it: on the strip, or on its paging control for `Paging`.
                        let TabSelected { index, cause: _ } = *event;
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
        for (i, item) in this.status.iter().enumerate() {
            cx.on_focus_in(&item.focus, window, move |this, _, cx| {
                this.status_scroll.scroll_to_item(6 + i);
                cx.notify();
            })
            .detach();
        }
        cx.observe_in(&appearance, window, |this, _, window, cx| {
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
        this.refresh(window, cx, None);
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
    /// The open document tabs in strip order (after the registered center panels, which
    /// are not in it), as one shared slice prepared when a tab opens, closes or changes its
    /// title or dirty flag (contract 46).
    pub fn tabs(&self) -> Arc<[TabInfo]> {
        self.document_tabs.clone()
    }
    /// The active document tab; `None` while a registered panel or nothing is active.
    pub fn active_tab(&self) -> Option<TabId> {
        self.active_tab.clone()
    }
    /// What the overlay layer shows; `None` when it is hidden.
    pub fn overlay(&self) -> Option<ShellOverlay> {
        self.overlay.clone()
    }
    /// The palette's picker while the palette is shown.
    pub fn palette(&self) -> Option<Entity<Picker>> {
        self.palette.clone()
    }
    /// The unsaved-changes confirmation while it is shown.
    pub fn confirmation(&self) -> Option<Entity<Modal>> {
        self.confirmation.clone()
    }
    /// Appends `tab` to the center strip, activates it, focuses its view, and emits
    /// `Opened` then `Activated`. An id that is open already is `DuplicateId`; a title, or a
    /// tooltip line given with `DocumentTab::tooltip`, that is empty, only white space or
    /// holds a line break is `InvalidTitle` (the tooltip line: the lead's answer f to row 3).
    pub fn open_tab(
        &mut self,
        _tab: DocumentTab,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Result<(), TabError> {
        Err(TabError::NotInThisStage)
    }
    /// Activates the document tab `id`, focuses its view and emits `Activated`.
    pub fn activate_tab(
        &mut self,
        _id: &TabId,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Result<(), TabError> {
        Err(TabError::NotInThisStage)
    }
    /// Sets the title and the first tooltip line of the document tab `id`. The title and a
    /// given tooltip line follow the rule of `open_tab` (`InvalidTitle`); `None` lets the
    /// tooltip start with the title.
    pub fn set_tab_title(
        &mut self,
        _id: &TabId,
        _title: SharedString,
        _tooltip: Option<SharedString>,
        _cx: &mut Context<Self>,
    ) -> Result<(), TabError> {
        Err(TabError::NotInThisStage)
    }
    /// Sets whether the document tab `id` is dirty (`저장 안 됨`). The registrant feeds it
    /// from its document.
    pub fn set_tab_dirty(
        &mut self,
        _id: &TabId,
        _dirty: bool,
        _cx: &mut Context<Self>,
    ) -> Result<(), TabError> {
        Err(TabError::NotInThisStage)
    }
    /// Asks to close the document tab `id`: a clean tab closes at once (`Closed`); a dirty
    /// tab stays and the unsaved-changes confirmation is shown.
    pub fn request_close_tab(
        &mut self,
        _id: &TabId,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Result<(), TabError> {
        Err(TabError::NotInThisStage)
    }
    /// Closes the document tab `id` without asking, also a dirty one, and emits `Closed`.
    pub fn discard_tab(
        &mut self,
        _id: &TabId,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Result<(), TabError> {
        Err(TabError::NotInThisStage)
    }
    /// Shows the command palette, or closes it when it is shown. A press outside the palette
    /// also closes it (the kit layer's `on_outside_press`). When the overlay closes, focus goes
    /// back to where it was if the active center item is still the one that was active when
    /// the overlay opened, else to the active item (the lead's answer to row 2, request 2).
    pub fn toggle_palette(
        &mut self,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Result<(), ShellError> {
        Err(ShellError::NotInThisStage)
    }
    /// Runs the command `id` as the palette does, without the palette: deferred, after the
    /// shell's update has ended. An unknown id and an unavailable command are errors.
    pub fn run_command(
        &mut self,
        _id: &str,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Result<(), ShellError> {
        Err(ShellError::NotInThisStage)
    }
    pub fn set_title(
        &mut self,
        folder: Option<SharedString>,
        file: Option<SharedString>,
        cx: &mut Context<Self>,
    ) {
        self.title = match (folder, file) {
            (Some(a), Some(b)) => format!("{a} / {b}").into(),
            (Some(a), None) | (None, Some(a)) => a,
            (None, None) => "".into(),
        };
        cx.notify();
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
        let metrics = self.appearance.read(cx).snapshot().metrics;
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
                Region::ALL[i].label(),
                match next.visibility[i] {
                    Visibility::Open => "열림",
                    Visibility::Closed => "닫힘",
                    Visibility::SpaceLimited => "공간 부족",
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
                        self.title.clone(),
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
    fn region(&self, region: Region, rect: Rect, style: UiStyle) -> impl IntoElement {
        let i = region.index();
        let mut content = div().relative().size_full().flex().flex_col();
        if let Some(tab) = &self.tabs[i] {
            // All central/lower tabs are visible, including a single panel.
            // Other regions show a strip only when more than one is registered.
            if self.active[i].is_some()
                && (matches!(region, Region::Center | Region::Bottom) || self.panels[i].len() > 1)
            {
                content = content.child(
                    div()
                        .flex_shrink_0()
                        .h(px(style.metrics.tab_height()))
                        .child(tab.clone()),
                );
            }
        }
        let body = div().flex_1().min_h_0().min_w_0().overflow_hidden();
        let body = if region == Region::Center && self.restore_message.is_some() {
            body.child(Icon::Error.draw(style.theme, Token::Error, style.metrics))
                .children(self.restore_message.clone())
        } else if let Some(index) = self.active[i] {
            body.child(self.panels[i][index].view.clone())
        } else {
            body.child("패널 없음")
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
        place(
            self.status_focus
                .element("status", style, row)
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
}
impl Render for Shell {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let style = self.appearance.read(cx).snapshot();
        *self.frame.borrow_mut() = ShellFrame {
            title_token: if window.is_window_active() {
                Token::TitleBarBackground
            } else {
                Token::TitleBarInactiveBackground
            },
            too_small: self.layout.too_small,
            active_panels: std::array::from_fn(|i| {
                self.active[i].map(|index| self.panels[i][index].id.clone())
            }),
            tabs: self.document_tabs.clone(),
            active_tab: self.active_tab.clone(),
            ..ShellFrame::default()
        };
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
                this.menu.update(cx, |m, cx| m.toggle(window, cx))
            }))
            .child(self.title_bar(style));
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
                .child("창이 너무 작음"),
            );
        } else {
            for region in Region::ALL {
                if let Some(rect) = self.layout.regions[region.index()] {
                    root = root.child(self.region(region, rect, style));
                }
            }
        }
        root.child(self.status_bar(style, window, cx))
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
