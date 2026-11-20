//! The explorer view: a tag filter field above the kit tree (`hbs_view_explorer.md` 49.2,
//! 49.7, 49.8; S2-CG plan 7.2, G-8, decisions 8 and 10).
//!
//! Real in this row: the services, the frame and state values, the error and event types, the
//! constructor (an idle view with its field and tree), the two setters that keep their value,
//! the frame record of what the view holds, and focus. The stage stub until package S2-G5:
//! `render` draws the text of `ExplorerError::NotInThisStage`; nothing subscribes to the
//! project, builds rows or answers the tree yet (49.9).

use std::fmt;
use std::sync::Arc;

use gpui::{
    App, Context, Entity, EventEmitter, FocusHandle, Focusable, IntoElement, Render, SharedString,
    Window, div, prelude::*,
};
use hbs_ui::{
    InputTextStyle, TextInput, UiAppearance,
    theme::Token,
    tree::{Tree, TreeFrame},
};
use hbs_workspace::{Navigator, Project, ProjectState};

use crate::rows::ExplorerRow;
use crate::strings::{EXPLORER_FILTER_PLACEHOLDER, EXPLORER_NO_ROWS};

/// The model entities the explorer reads and calls (plan 7.2). It reads the project's state
/// and asks the navigator to go to a file or a test.
#[derive(Clone)]
pub struct ExplorerServices {
    pub project: Entity<Project>,
    pub navigator: Entity<Navigator>,
}

/// Which project state the view shows (49.7).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExplorerState {
    NoFolder,
    Scanning,
    Ready,
    Failed,
}

impl ExplorerState {
    /// The kind of `state`.
    pub fn of(state: &ProjectState) -> ExplorerState {
        match state {
            ProjectState::NoFolder => ExplorerState::NoFolder,
            ProjectState::Scanning { .. } => ExplorerState::Scanning,
            ProjectState::Ready(_) => ExplorerState::Ready,
            ProjectState::Failed { .. } => ExplorerState::Failed,
        }
    }
}

/// What the view holds and what its tree last painted (49.7). Not a reading of the screen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExplorerFrame {
    /// The kind of the project state the view was last given.
    pub state: ExplorerState,
    /// The state line above the tree: `EXPLORER_NO_FOLDER` or `EXPLORER_SCANNING`; `None`
    /// otherwise.
    pub message: Option<SharedString>,
    /// The filter text in effect, as given.
    pub filter: SharedString,
    /// The generation of the snapshot `rows` were built from; `None` when no snapshot's rows
    /// are shown.
    pub generation: Option<u64>,
    /// The rows of the tree's current source.
    pub rows: Arc<[ExplorerRow]>,
    /// Row builds started since the view was made: one per change of the snapshot, the
    /// expansion or the filter; none per frame.
    pub builds: u64,
    /// Finished builds that were not applied because the snapshot, the expansion or the filter
    /// changed while they ran.
    pub dropped: u64,
    /// The kit tree's record of its last paint, when the view's last paint drew the tree.
    pub tree: Option<TreeFrame>,
}

/// The stage stub of this crate (plan G-1). Package S2-G5 removes it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExplorerError {
    NotInThisStage,
}

impl fmt::Display for ExplorerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ExplorerError::NotInThisStage => f.write_str("이 단계에 없음"),
        }
    }
}

impl std::error::Error for ExplorerError {}

/// What the view reports for its owner to show as a notice (49.7). It reports nothing else:
/// activation goes to the navigator.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ExplorerEvent {
    /// The filter field refused an input (a pasted line break, for example); the kit's text.
    FilterRejected(SharedString),
    /// The filter field could not shape its text; the kit's text.
    RenderFailed(SharedString),
}

/// The explorer panel (49.2): the tag filter field, the state line and the tree.
pub struct ExplorerView {
    /// Read and called by package S2-G5 (the project's events, `Navigator::go_to`).
    _services: ExplorerServices,
    appearance: Entity<UiAppearance>,
    filter_input: Entity<TextInput>,
    tree: Entity<Tree>,
    state: Arc<ProjectState>,
    filter: SharedString,
    rows: Arc<[ExplorerRow]>,
    builds: u64,
    dropped: u64,
}

impl EventEmitter<ExplorerEvent> for ExplorerView {}

impl ExplorerView {
    /// An idle view of the project's current state with an empty filter. The filter field
    /// takes `tab_index` and the tree `tab_index + 1` (49.2). Does not fail (plan G-7): the
    /// field's placeholder is the one-line `EXPLORER_FILTER_PLACEHOLDER`; a refusal of it
    /// would be emitted as `FilterRejected`, as the kit's picker does.
    pub fn new(
        services: ExplorerServices,
        appearance: Entity<UiAppearance>,
        tab_index: isize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let filter_input = cx.new(|cx| {
            TextInput::new(
                appearance.clone(),
                InputTextStyle::Ui,
                tab_index,
                window,
                cx,
            )
        });
        if let Err(error) = filter_input.update(cx, |input, cx| {
            input.set_placeholder(EXPLORER_FILTER_PLACEHOLDER, window, cx)
        }) {
            cx.emit(ExplorerEvent::FilterRejected(error.to_string().into()));
        }
        let tree = cx.new(|cx| {
            Tree::new(
                EXPLORER_NO_ROWS,
                appearance.clone(),
                tab_index.saturating_add(1),
                cx,
            )
        });
        let state = services.project.read(cx).state();
        ExplorerView {
            _services: services,
            appearance,
            filter_input,
            tree,
            state,
            filter: SharedString::default(),
            rows: Arc::from([]),
            builds: 0,
            dropped: 0,
        }
    }

    /// Makes `tags` the filter text in effect (49.5). The field calls it on every change of
    /// its value; a caller may call it to set a filter without typing (the field's own text
    /// is then not changed).
    pub fn set_tag_filter(&mut self, tags: &str, cx: &mut Context<Self>) {
        self.filter = SharedString::from(tags.to_owned());
        cx.notify();
    }

    /// Makes `state` the project state the view shows (49.7). The view calls it on every
    /// `ProjectEvent::Changed`; a test may call it with a hand-built state. The last call or
    /// event wins. The assembly does not call it.
    pub fn set_project_state(&mut self, state: Arc<ProjectState>, cx: &mut Context<Self>) {
        self.state = state;
        cx.notify();
    }

    /// What the view holds now and what its tree last painted (49.7).
    pub fn frame(&self, _cx: &App) -> ExplorerFrame {
        ExplorerFrame {
            state: ExplorerState::of(&self.state),
            message: None,
            filter: self.filter.clone(),
            generation: None,
            rows: Arc::clone(&self.rows),
            builds: self.builds,
            dropped: self.dropped,
            tree: None,
        }
    }

    /// The focus handle of the filter field. The view's own handle (`Focusable`) is the
    /// tree's.
    pub fn filter_focus_handle(&self, cx: &App) -> FocusHandle {
        self.filter_input.focus_handle(cx)
    }
}

impl Focusable for ExplorerView {
    /// The tree's handle: focus given to the explorer lands on its rows.
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.tree.focus_handle(cx)
    }
}

impl Render for ExplorerView {
    /// Stage stub until package S2-G5: the text of `ExplorerError::NotInThisStage`.
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let style = self.appearance.read(cx).snapshot();
        div()
            .size_full()
            .text_color(style.theme.color(Token::Text))
            .child(SharedString::from(
                ExplorerError::NotInThisStage.to_string(),
            ))
    }
}

/// The view as a new entity (plan G-8): what the assembly's panel factory calls.
pub fn create_explorer(
    services: ExplorerServices,
    appearance: Entity<UiAppearance>,
    tab_index: isize,
    window: &mut Window,
    cx: &mut App,
) -> Entity<ExplorerView> {
    cx.new(|cx| ExplorerView::new(services, appearance, tab_index, window, cx))
}
