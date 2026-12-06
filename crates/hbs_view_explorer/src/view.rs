//! The explorer view: a tag filter field above the kit tree (`hbs_view_explorer.md` 49.2,
//! 49.5 to 49.8; S2-CG plan 7.2, G-8, decisions 8 and 10).
//!
//! The view follows the project's `ProjectEvent::Changed`, the field's value and the tree's
//! requests. Whenever the snapshot it shows, the expansion or the tag filter changes, it builds
//! the rows and the row source on the background executor and gives the finished source to
//! the tree on the foreground, unless one of the three changed while the build ran (49.6).
//! Activating a row asks the navigator to go to a file or a test; the view opens nothing.

use std::path::Path;
use std::rc::Rc;
use std::sync::Arc;

use gpui::{
    App, AppContext, Context, Entity, EventEmitter, FocusHandle, Focusable, IntoElement, Render,
    SharedString, Subscription, Window, div, prelude::*, px,
};
use hbs_ui::{
    InputTextStyle, TextInput, TextInputEvent, UiAppearance,
    metrics::FONT_FAMILY,
    theme::Token,
    tree::{Tree, TreeEvent, TreeFrame, TreeSource},
};
use hbs_workspace::{
    FileIndex, NavRequest, NavTarget, Navigator, Project, ProjectEvent, ProjectSnapshot,
    ProjectState, TestKey,
};

use crate::rows::{
    ExpandedSet, ExplorerRow, ExplorerRowKind, TagFilter, issue_row, last_segment, visible_rows,
};
use crate::source::ExplorerSource;
use crate::strings::{
    EXPLORER_FILTER_PLACEHOLDER, EXPLORER_NO_FOLDER, EXPLORER_NO_ROWS, EXPLORER_SCANNING,
    failure_note,
};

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

/// What the view reports for its owner to show as a notice (49.7). It reports nothing else:
/// activation goes to the navigator.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ExplorerEvent {
    /// The person pressed [Open folder…] of the empty state 「No folder open」 (review L4): the
    /// assembly asks for a folder as the File menu's Open folder does.
    OpenFolderRequested,
    /// The filter field refused an input (a pasted line break, for example); the kit's text.
    FilterRejected(SharedString),
    /// The filter field could not shape its text; the kit's text.
    RenderFailed(SharedString),
}

/// The source the tree has, and the snapshot its rows were built from (`None` for the rows of
/// no snapshot). A tree event names a row of this source, so its entry and test numbers are
/// read in this snapshot, not in a newer one a build is still working on.
struct Shown {
    source: ExplorerSource,
    snapshot: Option<Arc<ProjectSnapshot>>,
}

/// The three values one build is made from (49.6 item 5).
struct Inputs {
    chosen: Option<Arc<Path>>,
    folders: bool,
    sections: [bool; 4],
    lang: hbs_ui::UiLanguage,
    snapshot: Arc<ProjectSnapshot>,
    expanded: Arc<ExpandedSet>,
    tags: TagFilter,
}

/// A finished build: its inputs and the source it made.
struct Built {
    inputs: Inputs,
    source: ExplorerSource,
}

/// The explorer panel (49.2): the tag filter field, the state line and the tree.
pub struct ExplorerView {
    chosen: Option<Arc<Path>>,
    context_subscription: Option<Subscription>,
    selection_subscriptions: Vec<Subscription>,
    caret_documents: Option<(
        Entity<hbs_workspace::Documents>,
        Entity<hbs_workspace::Analysis>,
    )>,
    caret_task: Option<gpui::Task<()>>,
    caret_pending: bool,
    caret_target: Option<(u64, u32, Option<u32>)>,
    folders: bool,
    root_open: bool,
    sections: [bool; 4],
    mode_focus: [FocusHandle; 2],
    root_focus: FocusHandle,
    /// The empty state's [Open folder…] (review L4).
    open_folder_focus: FocusHandle,
    docked_tools: bool,
    lang: hbs_ui::UiLanguage,
    services: ExplorerServices,
    appearance: Entity<UiAppearance>,
    filter_input: Entity<TextInput>,
    tree: Entity<Tree>,
    state: Arc<ProjectState>,
    /// The filter text as given, and the filter it names.
    filter: SharedString,
    tags: TagFilter,
    /// Shared with the builds that run; a change copies it when one holds it.
    expanded: Arc<ExpandedSet>,
    shown: Shown,
    builds: u64,
    dropped: u64,
    /// Whether the last `render` drew the tree.
    tree_drawn: bool,
    _subscriptions: [Subscription; 4],
}

impl EventEmitter<ExplorerEvent> for ExplorerView {}

impl ExplorerView {
    /// A view of the project's current state with an empty filter and nothing expanded. The
    /// filter field takes `tab_index` and the tree `tab_index + 1` (49.2). Does not fail (plan
    /// G-7): the field's placeholder is the one-line `EXPLORER_FILTER_PLACEHOLDER`; a refusal
    /// of it would be emitted as `FilterRejected`, as the kit's picker does. The view follows
    /// the project's events from here on.
    pub fn new(
        services: ExplorerServices,
        appearance: Entity<UiAppearance>,
        tab_index: isize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let lang = appearance.read(cx).snapshot().language;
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
            input.set_placeholder(
                lang.label("Filter by tag", EXPLORER_FILTER_PLACEHOLDER),
                window,
                cx,
            )
        }) {
            cx.emit(ExplorerEvent::FilterRejected(error.message_in(lang).into()));
        }
        let tree = cx.new(|cx| {
            Tree::new(
                lang.label("No items to display", EXPLORER_NO_ROWS),
                appearance.clone(),
                tab_index.saturating_add(1),
                cx,
            )
        });
        let subscriptions = [
            cx.observe_in(
                &appearance,
                window,
                |v: &mut Self, appearance, window, cx| {
                    let lang = appearance.read(cx).snapshot().language;
                    if v.lang != lang {
                        v.lang = lang;
                        if let Err(e) = v.filter_input.update(cx, |f, cx| {
                            f.set_placeholder(
                                lang.label("Filter by tag", EXPLORER_FILTER_PLACEHOLDER),
                                window,
                                cx,
                            )
                        }) {
                            cx.emit(ExplorerEvent::FilterRejected(e.message_in(lang).into()));
                        }
                        v.tree.update(cx, |t, cx| {
                            t.set_empty_label(
                                lang.label("No items to display", EXPLORER_NO_ROWS),
                                cx,
                            )
                        });
                        v.show_state(true, cx);
                        cx.notify();
                    }
                },
            ),
            cx.subscribe(&services.project, Self::project_event),
            cx.subscribe(&filter_input, Self::filter_event),
            cx.subscribe(&tree, Self::tree_event),
        ];
        let state = services.project.read(cx).state();
        let mut view = ExplorerView {
            chosen: None,
            context_subscription: None,
            selection_subscriptions: Vec::new(),
            caret_documents: None,
            caret_task: None,
            caret_pending: false,
            caret_target: None,
            folders: false,
            root_open: true,
            sections: [true; 4],
            docked_tools: false,
            root_focus: hbs_ui::focus_handle(tab_index + 5, cx),
            open_folder_focus: hbs_ui::focus_handle(tab_index + 5, cx),
            mode_focus: [
                cx.focus_handle().tab_stop(true),
                cx.focus_handle().tab_stop(true),
            ],
            lang,
            services,
            appearance,
            filter_input,
            tree,
            state,
            filter: SharedString::default(),
            tags: TagFilter::default(),
            expanded: Arc::new(ExpandedSet::new()),
            shown: Shown {
                source: ExplorerSource::new(None, Arc::from([])),
                snapshot: None,
            },
            builds: 0,
            dropped: 0,
            tree_drawn: false,
            _subscriptions: subscriptions,
        };
        view.show_state(true, cx);
        view
    }

    /// The project tree's chosen badge follows the same context as Run setup.
    pub fn bind_context(
        &mut self,
        context: &Entity<hbs_workspace::WorkspaceContext>,
        cx: &mut Context<Self>,
    ) {
        self.context_subscription = Some(cx.subscribe(
            context,
            |v, _, event: &hbs_workspace::ContextEvent, cx| {
                let hbs_workspace::ContextEvent::Changed(snapshot) = event;
                if v.chosen != snapshot.dut {
                    v.chosen = snapshot.dut.clone();
                    v.start_build(cx);
                }
            },
        ));
        self.chosen = context.read(cx).snapshot().dut.clone();
        self.start_build(cx);
    }
    pub fn show_folders(&mut self, folders: bool, cx: &mut Context<Self>) {
        if self.folders != folders {
            self.folders = folders;
            self.start_build(cx);
            cx.notify();
        }
    }

    /// Makes `tags` the filter text in effect (49.5). The field calls it on every change of
    /// its value; a caller may call it to set a filter without typing (the field's own text
    /// is then not changed). The rows are built again when the names it gives changed.
    pub fn set_tag_filter(&mut self, tags: &str, cx: &mut Context<Self>) {
        self.filter = SharedString::from(tags);
        let names = TagFilter::new(tags);
        if names != self.tags {
            self.tags = names;
            self.start_build(cx);
        }
        cx.notify();
    }

    /// Makes `state` the project state the view shows (49.7). The view calls it on every
    /// `ProjectEvent::Changed`; a test may call it with a hand-built state. The last call or
    /// event wins. The assembly does not call it. A state with a snapshot builds the rows when
    /// that snapshot is another `Arc` than the one shown before; a state without one gives the
    /// tree its rows here, without a build.
    pub fn set_project_state(&mut self, state: Arc<ProjectState>, cx: &mut Context<Self>) {
        let previous = std::mem::replace(&mut self.state, state);
        let same = match (shown_snapshot(&previous), shown_snapshot(&self.state)) {
            (Some(before), Some(now)) => Arc::ptr_eq(before, now),
            _ => false,
        };
        self.show_state(!same, cx);
        // The previous state may hold the last handle of a large snapshot.
        release(previous, cx);
        self.select_caret(cx);
        cx.notify();
    }

    /// What the view holds now and what its tree last painted (49.7).
    pub fn frame(&self, cx: &App) -> ExplorerFrame {
        ExplorerFrame {
            state: ExplorerState::of(&self.state),
            message: state_message(self.lang, &self.state),
            filter: self.filter.clone(),
            generation: self.shown.source.generation(),
            rows: Arc::clone(self.shown.source.rows()),
            builds: self.builds,
            dropped: self.dropped,
            tree: self.tree_drawn.then(|| self.tree.read(cx).frame()),
        }
    }

    /// Expand the visible folder or indexed file with this project-relative path. Uses the
    /// same expansion and asynchronous row build as the disclosure in the tree.
    pub fn expand_entry(&mut self, path: &Path, cx: &mut Context<Self>) -> bool {
        let row = self
            .shown
            .source
            .rows()
            .iter()
            .find(|row| {
                matches!(
                    row.kind,
                    ExplorerRowKind::Folder { .. } | ExplorerRowKind::File { expanded: Some(_) }
                ) && self
                    .entry(row)
                    .is_some_and(|(_, entry)| entry.as_ref() == path)
            })
            .cloned();
        let Some(row) = row.filter(|_| !self.folders || self.tags.is_empty()) else {
            return false;
        };
        self.set_expanded(&row, true, cx);
        true
    }

    /// The focus handle of the filter field. The view's own handle (`Focusable`) is the
    /// tree's.
    pub fn filter_focus_handle(&self, cx: &App) -> FocusHandle {
        self.filter_input.focus_handle(cx)
    }

    /// Shows the state held: a build for a state with a snapshot (when `rebuild`), else the
    /// rows of the state given to the tree at once.
    fn show_state(&mut self, rebuild: bool, cx: &mut Context<Self>) {
        let rows: Arc<[ExplorerRow]> = match &*self.state {
            ProjectState::Ready(_)
            | ProjectState::Scanning {
                previous: Some(_), ..
            } => {
                if rebuild {
                    self.start_build(cx);
                }
                return;
            }
            ProjectState::NoFolder | ProjectState::Scanning { previous: None, .. } => Arc::from([]),
            ProjectState::Failed { root, failure } => Arc::from([issue_row(
                last_segment(root),
                Some(failure_note(self.lang, failure)),
            )]),
        };
        self.show(ExplorerSource::new(None, rows), None, cx);
    }

    /// Starts one build over the snapshot shown, the expansion and the filter (49.6 item 5).
    /// Nothing starts while no snapshot is shown.
    fn start_build(&mut self, cx: &mut Context<Self>) {
        let Some(snapshot) = shown_snapshot(&self.state) else {
            return;
        };
        let inputs = Inputs {
            chosen: self.chosen.clone(),
            folders: self.folders,
            sections: self.sections,
            lang: self.lang,
            snapshot: Arc::clone(snapshot),
            expanded: Arc::clone(&self.expanded),
            tags: self.tags.clone(),
        };
        self.builds += 1;
        let building = cx.background_spawn(async move {
            let rows = if inputs.folders {
                visible_rows(
                    inputs.lang,
                    &inputs.snapshot,
                    &inputs.expanded,
                    &inputs.tags,
                )
            } else {
                crate::script_rows(
                    inputs.lang,
                    &inputs.snapshot,
                    &inputs.expanded,
                    &TagFilter::default(),
                    inputs.sections,
                    inputs.chosen.as_deref(),
                )
            };
            let source = ExplorerSource::new(Some(inputs.snapshot.generation()), rows.into())
                .with_language(inputs.lang);
            Built { inputs, source }
        });
        cx.spawn(async move |view, cx| {
            let mut built = Some(building.await);
            // `update` fails when the view was released; the build is then released here.
            view.update(cx, |view, cx| {
                if let Some(built) = built.take() {
                    view.finish_build(built, cx);
                }
            })
            .ok();
            if let Some(built) = built {
                cx.background_spawn(async move { drop(built) }).detach();
            }
        })
        .detach();
    }

    /// Gives the tree the source of a finished build when the snapshot shown, the expansion
    /// and the filter are still the values it was made from; otherwise drops it (I3).
    fn finish_build(&mut self, built: Built, cx: &mut Context<Self>) {
        let Built { inputs, source } = built;
        let current = shown_snapshot(&self.state).is_some_and(|snapshot| {
            self.chosen == inputs.chosen
                && self.folders == inputs.folders
                && self.sections == inputs.sections
                && self.lang == inputs.lang
                && Arc::ptr_eq(snapshot, &inputs.snapshot)
                && (Arc::ptr_eq(&self.expanded, &inputs.expanded)
                    || *self.expanded == *inputs.expanded)
                && self.tags == inputs.tags
        });
        if current {
            self.show(source, Some(Arc::clone(&inputs.snapshot)), cx);
            self.select_caret(cx);
        } else {
            self.dropped += 1;
            release(source, cx);
        }
        release(inputs, cx);
        cx.notify();
    }

    /// Gives `source` to the tree and releases the previous one off the foreground: the tree
    /// drops only its own handle, so the rows of the previous source are freed in the
    /// background (49.6 item 6).
    fn show(
        &mut self,
        source: ExplorerSource,
        snapshot: Option<Arc<ProjectSnapshot>>,
        cx: &mut Context<Self>,
    ) {
        let given: Rc<dyn TreeSource> = Rc::new(source.clone());
        self.tree.update(cx, |tree, cx| tree.set_source(given, cx));
        let previous = std::mem::replace(&mut self.shown, Shown { source, snapshot });
        release(previous, cx);
        cx.notify();
    }

    /// Expands or collapses the folder or test file of `row` (49.8 item 2). While a filter is
    /// set nothing changes: the filter decides the rows (49.5 item 4).
    fn set_expanded(&mut self, row: &ExplorerRow, expand: bool, cx: &mut Context<Self>) {
        if let ExplorerRowKind::Section { section, .. } = row.kind {
            if self.sections[section.index()] != expand {
                self.sections[section.index()] = expand;
                self.start_build(cx);
            }
            return;
        }
        if self.folders && !self.tags.is_empty() {
            return;
        }
        if !matches!(
            row.kind,
            ExplorerRowKind::Folder { .. } | ExplorerRowKind::File { expanded: Some(_) }
        ) {
            return;
        }
        // A folder or file row has an entry of the snapshot its source was built from.
        let Some(path) = self.entry(row).map(|(_, entry_path)| entry_path) else {
            return;
        };
        let expanded = Arc::make_mut(&mut self.expanded);
        let changed = if expand {
            expanded.insert(path)
        } else {
            expanded.remove(&path)
        };
        if changed {
            self.start_build(cx);
        }
    }

    /// Activates `row` (49.8 item 3).
    fn activate(&mut self, row: &ExplorerRow, cx: &mut Context<Self>) {
        let target = match row.kind {
            ExplorerRowKind::Folder { expanded } | ExplorerRowKind::Section { expanded, .. } => {
                self.set_expanded(row, !expanded, cx);
                return;
            }
            ExplorerRowKind::Group { ordinal } => {
                let Some((_, line)) = self
                    .shown
                    .snapshot
                    .as_ref()
                    .and_then(|s| s.groups(row.entry?).get(ordinal))
                else {
                    return;
                };
                NavTarget::Line(*line)
            }
            ExplorerRowKind::ProfileDetail { .. }
            | ExplorerRowKind::File { .. }
            | ExplorerRowKind::Link => NavTarget::Start,
            // A test row names a test of the index its source was built from.
            ExplorerRowKind::Test => match self.test_key(row) {
                Some(key) => NavTarget::Test(key),
                None => return,
            },
            ExplorerRowKind::Issue => return,
        };
        // Every row but an `Issue` row has an entry of the snapshot its source was built from.
        let Some((root, entry_path)) = self.entry(row) else {
            return;
        };
        let request = NavRequest {
            path: Arc::from(root.join(&*entry_path)),
            target,
        };
        self.services
            .navigator
            .update(cx, |navigator, cx| navigator.go_to(request, cx));
    }

    /// The root and the relative path of the entry of `row`, in the snapshot its source was
    /// built from; `None` for a row without an entry.
    fn entry(&self, row: &ExplorerRow) -> Option<(Arc<Path>, Arc<Path>)> {
        let snapshot = self.shown.snapshot.as_ref()?;
        let entry = snapshot.entries().get(usize::try_from(row.entry?).ok()?)?;
        Some((Arc::clone(snapshot.root()), Arc::clone(&entry.path)))
    }

    /// The name design 6.7 gives the test of a `Test` row, in the snapshot its source was
    /// built from.
    fn test_key(&self, row: &ExplorerRow) -> Option<TestKey> {
        let snapshot = self.shown.snapshot.as_ref()?;
        let Some(FileIndex::Tests(tests)) = snapshot.index(row.entry?) else {
            return None;
        };
        let test = tests.get(usize::try_from(row.test?).ok()?)?;
        Some(test.key.clone())
    }

    /// Follow the same editor selection used by Outline, without sending a navigation request.
    pub fn bind_documents(
        &mut self,
        documents: Entity<hbs_workspace::Documents>,
        analysis: Entity<hbs_workspace::Analysis>,
        cx: &mut Context<Self>,
    ) {
        self.selection_subscriptions.clear();
        self.selection_subscriptions
            .push(cx.subscribe(&self.services.navigator, |v, _, e, cx| {
                if matches!(e, hbs_workspace::NavigatorEvent::SelectionChanged(_)) {
                    v.follow_caret(cx);
                }
            }));
        self.selection_subscriptions
            .push(cx.subscribe(&analysis, |v, _, e, cx| {
                if let hbs_workspace::AnalysisEvent::Updated { id, .. } = e
                    && v.services
                        .navigator
                        .read(cx)
                        .selection()
                        .is_some_and(|s| s.document == *id)
                {
                    v.follow_caret(cx);
                }
            }));
        self.caret_documents = Some((documents, analysis));
        self.follow_caret(cx);
    }
    fn follow_caret(&mut self, cx: &mut Context<Self>) {
        self.caret_task.take();
        let Some((documents, analysis)) = &self.caret_documents else {
            return;
        };
        let Some(selection) = self.services.navigator.read(cx).selection() else {
            return;
        };
        let Some(document) = documents.read(cx).snapshot(selection.document) else {
            return;
        };
        let Some(project) = shown_snapshot(&self.state).cloned() else {
            return;
        };
        let Ok(relative) = document.path.strip_prefix(project.root()) else {
            self.caret_target = None;
            return;
        };
        let path: Arc<Path> = relative.into();
        let analysis = analysis
            .read(cx)
            .snapshot(selection.document)
            .filter(|a| a.key.revision == selection.revision);
        let generation = project.generation();
        let job = cx.background_spawn(async move {
            let entry =
                u32::try_from(project.entries().iter().position(|e| e.path == path)?).ok()?;
            let key = analysis.as_ref().and_then(|a| {
                let offset = selection
                    .range
                    .map(|r| r.start)
                    .or_else(|| document.text.line(selection.line).map(|l| l.range.start))?;
                let end = a.outline.partition_point(|r| r.range.start <= offset);
                a.outline[..end]
                    .iter()
                    .rev()
                    .find(|r| r.depth == 0)?
                    .test
                    .as_ref()
            });
            let test = match (project.index(entry), key) {
                (Some(FileIndex::Tests(tests)), Some(key)) => tests
                    .iter()
                    .position(|t| &t.key == key)
                    .and_then(|i| u32::try_from(i).ok()),
                _ => None,
            };
            Some((entry, test, path))
        });
        self.caret_task = Some(cx.spawn(async move |this, cx| {
            let result = job.await;
            let _ = this.update(cx, |v, cx| {
                if shown_snapshot(&v.state).is_none_or(|s| s.generation() != generation) {
                    return;
                }
                let Some((entry, test, path)) = result else {
                    v.caret_target = None;
                    return;
                };
                let target = Some((generation, entry, test));
                if target == v.caret_target {
                    return;
                }
                v.caret_target = target;
                v.caret_pending = true;
                let expanded = Arc::make_mut(&mut v.expanded);
                let mut changed = v.folders && !v.root_open;
                if v.folders {
                    v.root_open = true;
                }
                for folder in path
                    .ancestors()
                    .skip(usize::from(test.is_none()))
                    .take_while(|p| !p.as_os_str().is_empty())
                {
                    changed |= expanded.insert(folder.into());
                }
                if !v.folders && test.is_some() && !v.sections[crate::Section::Tests.index()] {
                    v.sections[crate::Section::Tests.index()] = true;
                    changed = true;
                }
                if changed {
                    v.start_build(cx);
                } else {
                    v.select_caret(cx);
                }
            });
        }));
    }
    fn select_caret(&mut self, cx: &mut Context<Self>) {
        if self.caret_pending
            && let Some((generation, entry, test)) = self.caret_target
        {
            let id = if let Some(test) = test {
                format!("{generation}.{entry}.{test}")
            } else {
                format!("{generation}.{entry}")
            };
            if self.shown.source.position(&id).is_some() {
                self.caret_pending = false;
                self.tree.update(cx, |tree, cx| {
                    let _ = tree.select(&id, cx);
                });
            }
        }
    }

    fn project_event(&mut self, _: Entity<Project>, event: &ProjectEvent, cx: &mut Context<Self>) {
        match event {
            ProjectEvent::Changed(state) => {
                self.set_project_state(Arc::clone(state), cx);
                self.follow_caret(cx);
            }
            ProjectEvent::InputsChanged(_) => {}
        }
    }

    fn filter_event(
        &mut self,
        _: Entity<TextInput>,
        event: &TextInputEvent,
        cx: &mut Context<Self>,
    ) {
        match event {
            TextInputEvent::Changed(value) => self.set_tag_filter(value, cx),
            TextInputEvent::Confirmed(_) | TextInputEvent::Cancelled => {}
            TextInputEvent::Rejected(error) => cx.emit(ExplorerEvent::FilterRejected(
                error.message_in(self.lang).into(),
            )),
            TextInputEvent::RenderFailed(message) => {
                cx.emit(ExplorerEvent::RenderFailed(message.clone()))
            }
        }
    }

    /// A tree event names a row of the source the tree has, which is `self.shown.source`. An
    /// id that source does not know does nothing (49.8 item 3). A selection does nothing
    /// (49.8 item 5).
    fn tree_event(&mut self, _: Entity<Tree>, event: &TreeEvent, cx: &mut Context<Self>) {
        let (id, expand) = match event {
            TreeEvent::Selected { .. } => return,
            TreeEvent::ToggleRequested { id, expand } => (id, Some(*expand)),
            TreeEvent::Activated { id } => (id, None),
        };
        let Some(row) = self.shown.source.explorer_row(id).cloned() else {
            return;
        };
        match expand {
            Some(expand) => self.set_expanded(&row, expand, cx),
            None => self.activate(&row, cx),
        }
    }
}

/// The snapshot whose rows a state shows: the ready one, or the previous one of a rescan.
fn shown_snapshot(state: &ProjectState) -> Option<&Arc<ProjectSnapshot>> {
    match state {
        ProjectState::Ready(snapshot) => Some(snapshot),
        ProjectState::Scanning { previous, .. } => previous.as_ref(),
        ProjectState::NoFolder | ProjectState::Failed { .. } => None,
    }
}

/// A glyph of the folder view's root row, as the tree draws its rows' glyphs: the row icon size
/// in a slot of the icon size, named by `selector` for the tests.
fn root_glyph(
    icon: hbs_ui::icons::Icon,
    token: Token,
    selector: &'static str,
    slot: f32,
    style: &hbs_ui::UiStyle,
) -> gpui::Div {
    let metrics = style.metrics;
    let glyph = px(metrics.row_icon_size());
    div()
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .w(px(slot))
        .h(px(metrics.row_icon_slot()))
        .child(
            div()
                .debug_selector(move || selector.to_owned())
                .flex()
                .size(glyph)
                .child(icon.draw(style.theme, token, metrics).size(glyph)),
        )
}

/// The state line of a state (49.7 item 1).
fn state_message(lang: hbs_ui::UiLanguage, state: &ProjectState) -> Option<SharedString> {
    match state {
        ProjectState::NoFolder => Some(SharedString::new_static(
            lang.label("No folder open", EXPLORER_NO_FOLDER),
        )),
        ProjectState::Scanning { .. } => Some(SharedString::new_static(
            lang.label("Searching", EXPLORER_SCANNING),
        )),
        ProjectState::Ready(_) | ProjectState::Failed { .. } => None,
    }
}

/// Whether a state draws the tree: not while no folder is open and not during a first scan
/// (49.7 item 1).
fn draws_tree(state: &ProjectState) -> bool {
    match state {
        ProjectState::NoFolder | ProjectState::Scanning { previous: None, .. } => false,
        ProjectState::Scanning {
            previous: Some(_), ..
        }
        | ProjectState::Ready(_)
        | ProjectState::Failed { .. } => true,
    }
}

/// Drops `value` on the background executor, so that freeing what it holds last (the rows of
/// a source, the entries of a snapshot) costs the foreground nothing.
fn release<T: Send + 'static>(value: T, cx: &mut Context<ExplorerView>) {
    cx.background_spawn(async move { drop(value) }).detach();
}

impl Focusable for ExplorerView {
    /// The tree's handle: focus given to the explorer lands on its rows.
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.tree.focus_handle(cx)
    }
}

struct ExplorerTools {
    view: Entity<ExplorerView>,
    _changed: gpui::Subscription,
}
impl Render for ExplorerTools {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.view.update(cx, |v, cx| v.mode_tools(cx))
    }
}
impl ExplorerView {
    /// Mount the Tests/Folders selector in the shell's panel header.
    pub fn header_tools(&mut self, cx: &mut Context<Self>) -> gpui::AnyView {
        self.docked_tools = true;
        let view = cx.entity();
        cx.notify();
        cx.new(|cx| ExplorerTools {
            _changed: cx.observe(&view, |_, _, cx| cx.notify()),
            view,
        })
        .into()
    }
    fn mode_tools(&self, cx: &mut Context<Self>) -> gpui::AnyElement {
        let style = self.appearance.read(cx).snapshot();
        style
            .segment_group()
            .children(
                [
                    (false, self.lang.label("Tests", "테스트")),
                    (true, self.lang.label("Folders", "폴더")),
                ]
                .into_iter()
                .enumerate()
                .map(|(i, (folders, label))| {
                    let view = cx.weak_entity();
                    hbs_ui::Button::new(
                        ("project-mode", i),
                        label,
                        &self.mode_focus[i],
                        self.appearance.clone(),
                    )
                    .kind(hbs_ui::ButtonKind::Segment)
                    .compact_padding()
                    .selected(self.folders == folders)
                    .on_activate(move |_, cx| {
                        let _ = view.update(cx, |v, cx| v.show_folders(folders, cx));
                    })
                }),
            )
            .into_any_element()
    }
}
impl Render for ExplorerView {
    /// The filter field on top, the state line under it when there is one, and the tree in
    /// the rest of the height (49.7 item 3). Reads what the view holds; builds nothing.
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let style = self.appearance.read(cx).snapshot();
        let metrics = style.metrics;
        let theme = style.theme;
        self.tree_drawn =
            draws_tree(&self.state) && (!self.folders || self.root_open || !self.tags.is_empty());
        let project = shown_snapshot(&self.state)
            .filter(|_| self.folders)
            .map(|s| crate::rows::last_segment(s.root()));
        let view = cx.weak_entity();
        div()
            .flex()
            .flex_col()
            .size_full()
            .min_h_0()
            .gap(px(if self.folders { metrics.space() } else { 0. }))
            .bg(theme.color(Token::PanelBackground))
            .text_color(theme.color(Token::Text))
            .font_family(FONT_FAMILY)
            .text_size(px(metrics.body_size()))
            .when(!self.docked_tools, |d| d.child(self.mode_tools(cx)))
            .when(self.folders, |d| {
                d.child(
                    style
                        .panel_inset()
                        .flex_shrink_0()
                        .child(self.filter_input.clone()),
                )
            })
            .when_some(project, |panel, name| {
                let open = self.root_open || !self.tags.is_empty();
                let toggle = move |_: &mut Window, cx: &mut App| {
                    let _ = view.update(cx, |v, cx| {
                        if v.tags.is_empty() {
                            v.root_open = !v.root_open;
                            cx.notify();
                        }
                    });
                };
                let key = toggle.clone();
                panel.child(
                    div()
                        .id("project-root")
                        .track_focus(&self.root_focus)
                        .flex()
                        .items_center()
                        .h(px(metrics.tree_row_height()))
                        .gap(px(metrics.space()))
                        .pr(px(metrics.padding()))
                        .on_click(move |_, w, cx| toggle(w, cx))
                        .on_key_down(move |e, w, cx| {
                            if matches!(e.keystroke.key.as_str(), "enter" | "space") {
                                key(w, cx);
                                cx.stop_propagation();
                            }
                        })
                        // The tree rows' glyphs (the mock's `.row .chev` and `.row .ico`): a
                        // muted chevron and the folder at 0.85 rem in the rows' 1 rem slots.
                        .child(root_glyph(
                            if open {
                                hbs_ui::icons::Icon::Down
                            } else {
                                hbs_ui::icons::Icon::Right
                            },
                            Token::IconMuted,
                            "project-root-chevron",
                            metrics.chevron_slot(),
                            &style,
                        ))
                        .child(root_glyph(
                            hbs_ui::icons::Icon::Folder,
                            Token::Icon,
                            "project-root-icon",
                            metrics.row_icon_slot(),
                            &style,
                        ))
                        .child(name),
                )
            })
            .when_some(state_message(self.lang, &self.state), |panel, message| {
                // The kit's one empty state; with no folder open, its next action is to open
                // one (review L4). The words are unchanged.
                let no_folder = matches!(*self.state, ProjectState::NoFolder);
                let open = cx.weak_entity();
                panel.child(
                    style
                        .empty_state(message)
                        .flex_shrink_0()
                        .when(no_folder, |state| {
                            state.child(
                                hbs_ui::Button::new(
                                    "explorer-open-folder",
                                    self.lang.label("Open folder…", "폴더 열기…"),
                                    &self.open_folder_focus,
                                    self.appearance.clone(),
                                )
                                .on_activate(move |_, cx| {
                                    let _ = open.update(cx, |_, cx| {
                                        cx.emit(ExplorerEvent::OpenFolderRequested)
                                    });
                                }),
                            )
                        }),
                )
            })
            .when(self.tree_drawn, |panel| {
                panel.child(div().flex_1().min_h_0().child(self.tree.clone()))
            })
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
