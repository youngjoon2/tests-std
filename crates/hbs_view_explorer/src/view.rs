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
    InputTextStyle, TextInput, TextInputEvent, UiAppearance, UiLanguage,
    icons::Icon,
    menu::MenuEntry,
    metrics::FONT_FAMILY,
    theme::Token,
    tree::{
        Tree, TreeEvent, TreeFrame, TreeMenuChosen, TreeMenuRequested, TreeRowButton,
        TreeRowButtonPressed, TreeSource,
    },
};
use hbs_workspace::{
    FileIndex, FileKind, NavRequest, NavTarget, Navigator, Project, ProjectEvent, ProjectSnapshot,
    ProjectState, TestKey,
};

use crate::marks::{RowAction, RowTarget, StartJudge, StartReason, TestMarks, pick};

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
    /// The filter field refused an input (a pasted line break, for example): the kit's refusal
    /// as a value, worded by the owner in the language of the moment (review I9).
    FilterRejected(hbs_ui::InputError),
    /// The filter field could not shape its text; the kit's text.
    RenderFailed(SharedString),
    /// The person chose an action of a test or test file row: its button, its context menu
    /// (package UXR-TEST, `ux.md` 2.1.3 「행의 동작과 문맥 메뉴」). The assembly runs it; the
    /// view starts nothing.
    RowAction {
        action: RowAction,
        target: RowTarget,
    },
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
    marks: Option<Arc<TestMarks>>,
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
    /// The last verdicts of the test rows the assembly gave (package UXR-TEST).
    marks: Option<Arc<TestMarks>>,
    /// Why the rows' direct start cannot start now; `None` while it can (package UXR-TEST).
    start_reason: StartReason,
    /// Whether the assembly runs the rows' actions: then the test rows carry the buttons and
    /// the rows have a context menu ([`ExplorerView::enable_row_actions`]).
    actions: bool,
    /// The assembly's judgment of the rows' direct start, asked when a row's action or menu is
    /// used and at each frame for the buttons ([`ExplorerView::set_start_judge`]).
    start_judge: Option<StartJudge>,
    _subscriptions: [Subscription; 4],
    _row_subscriptions: [Subscription; 2],
}

impl EventEmitter<ExplorerEvent> for ExplorerView {}

/// The kept row of the folder view's open root (`ExplorerView::expansion_rows`).
const EXPANSION_ROOT: &str = "root";
/// The start of a kept row of an open section of the test view.
const EXPANSION_SECTION: &str = "section:";
/// The start of a kept row of an expanded folder or test file.
const EXPANSION_PATH: &str = "path:";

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
            cx.emit(ExplorerEvent::FilterRejected(error));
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
                            cx.emit(ExplorerEvent::FilterRejected(e));
                        }
                        v.tree.update(cx, |t, cx| {
                            t.set_empty_label(
                                lang.label("No items to display", EXPLORER_NO_ROWS),
                                cx,
                            )
                        });
                        v.show_state(true, cx);
                        v.give_row_buttons(cx);
                        cx.notify();
                    }
                },
            ),
            cx.subscribe(&services.project, Self::project_event),
            cx.subscribe(&filter_input, Self::filter_event),
            cx.subscribe(&tree, Self::tree_event),
        ];
        let row_subscriptions = [
            cx.subscribe(
                &tree,
                |v: &mut Self, _, pressed: &TreeRowButtonPressed, cx| {
                    let action = if pressed.button == 0 {
                        RowAction::Run
                    } else {
                        RowAction::Debug
                    };
                    v.row_action(&pressed.id, action, cx);
                },
            ),
            cx.subscribe_in(
                &tree,
                window,
                |v: &mut Self, _, asked: &TreeMenuRequested, w, cx| {
                    v.open_row_menu(&asked.id, w, cx);
                },
            ),
        ];
        cx.subscribe(&tree, |v: &mut Self, _, chosen: &TreeMenuChosen, cx| {
            v.menu_chosen(&chosen.id, chosen.index, cx);
        })
        .detach();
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
            marks: None,
            start_reason: None,
            actions: false,
            start_judge: None,
            _subscriptions: subscriptions,
            _row_subscriptions: row_subscriptions,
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

    /// The expanded rows as the UI state keeps them (package UXR-WORK, `ux.md` 2.1.3 「펼침의
    /// 저장」): `root` while the folder view's root is open, `section:<n>` for each open section
    /// of the test view (`n` from 0 in the view's order), then `path:<relative path>` for each
    /// expanded folder and test file in the order of the paths. At most `limit` rows; the rest
    /// is not kept and stays collapsed when restored. A path that is not Unicode text is left
    /// out. The filter's text and the selected row are not kept.
    pub fn expansion_rows(&self, limit: usize) -> Vec<String> {
        let mut rows = Vec::new();
        if self.root_open {
            rows.push(EXPANSION_ROOT.to_owned());
        }
        for (index, open) in self.sections.iter().enumerate() {
            if *open {
                rows.push(format!("{EXPANSION_SECTION}{index}"));
            }
        }
        rows.extend(
            self.expanded
                .sorted()
                .iter()
                .filter_map(|path| path.to_str())
                .map(|path| format!("{EXPANSION_PATH}{path}")),
        );
        rows.truncate(limit);
        rows
    }

    /// Restores the expanded rows `rows` gives, as `expansion_rows` writes them (package
    /// UXR-WORK): the folder view's root, the test view's sections and the expanded paths are
    /// those and no other; a path the project does not have now has no row and stays so; a row
    /// of another form is left out. The rows are built again.
    pub fn restore_expansion(&mut self, rows: &[String], cx: &mut Context<Self>) {
        self.root_open = rows.iter().any(|row| row == EXPANSION_ROOT);
        for (index, open) in self.sections.iter_mut().enumerate() {
            let name = format!("{EXPANSION_SECTION}{index}");
            *open = rows.contains(&name);
        }
        let mut expanded = ExpandedSet::new();
        for path in rows
            .iter()
            .filter_map(|row| row.strip_prefix(EXPANSION_PATH))
        {
            expanded.insert(Arc::from(Path::new(path)));
        }
        self.expanded = Arc::new(expanded);
        self.start_build(cx);
        cx.notify();
    }

    /// Gives the last verdicts of the test rows (package UXR-TEST, `ux.md` 2.1.3 「테스트 행의
    /// 마지막 판정」): the assembly judges them off the foreground and gives them again when the
    /// records, the status bar's choices or the project change. The rows are built again.
    pub fn set_test_marks(&mut self, marks: Option<Arc<TestMarks>>, cx: &mut Context<Self>) {
        if self.marks != marks {
            self.marks = marks;
            self.start_build(cx);
        }
    }

    /// The last verdicts given.
    pub fn test_marks(&self) -> Option<&Arc<TestMarks>> {
        self.marks.as_ref()
    }

    /// Lets the test and test file rows carry their actions (package UXR-TEST, `ux.md` 2.1.3
    /// 「행의 동작과 문맥 메뉴」): [실행] and [디버그] at the end of the row under the pointer and of
    /// the selected row, and the context menu of every row. The assembly calls it once; the view
    /// reports the actions as [`ExplorerEvent::RowAction`].
    pub fn enable_row_actions(&mut self, cx: &mut Context<Self>) {
        self.actions = true;
        self.tree.update(cx, |tree, cx| tree.allow_menu(cx));
        self.give_row_buttons(cx);
    }

    /// Gives the judgment of the rows' direct start (`ux.md` 7 「직행 시작」: the reasons that are
    /// not of a row's scope, the same as every entry's): the view asks it when a row's action or
    /// menu is used, and at each frame for the rows' buttons. It must be cheap.
    pub fn set_start_judge(&mut self, judge: StartJudge, cx: &mut Context<Self>) {
        self.start_judge = Some(judge);
        self.refresh_start_reason(cx);
    }

    /// Asks the judgment given, when there is one, and gives the buttons its answer.
    fn refresh_start_reason(&mut self, cx: &mut Context<Self>) {
        if let Some(judge) = self.start_judge.clone() {
            let reason = judge(cx);
            self.set_start_reason(reason, cx);
        }
    }

    /// Why the rows' direct start cannot start now, both languages, or `None` while it can
    /// (`ux.md` 7 「직행 시작」: every entry is off with the same reason). The buttons and the menu
    /// items say it.
    pub fn set_start_reason(&mut self, reason: StartReason, cx: &mut Context<Self>) {
        if self.start_reason != reason {
            self.start_reason = reason;
            self.give_row_buttons(cx);
        }
    }

    fn give_row_buttons(&mut self, cx: &mut Context<Self>) {
        if !self.actions {
            return;
        }
        let lang = self.lang;
        let reason = self.start_reason.as_ref().map(|reason| pick(lang, reason));
        let buttons = [
            (Icon::Run, lang.label("Run", "실행")),
            (Icon::StepInto, lang.label("Debug", "디버그")),
        ]
        .into_iter()
        .map(|(icon, label)| TreeRowButton {
            icon,
            label: label.into(),
            unavailable: reason.as_ref().map(|reason| {
                hbs_ui::ui_format!(
                    lang,
                    "{}: Unavailable ({})",
                    "{}: 쓸 수 없음({})",
                    label,
                    reason
                )
                .into()
            }),
        })
        .collect();
        self.tree
            .update(cx, |tree, cx| tree.set_row_buttons(buttons, cx));
    }

    /// The tree id of the row at `index` of the rows shown ([`ExplorerFrame::rows`]).
    pub fn row_id(&self, index: usize) -> Option<SharedString> {
        self.shown.source.row(index).map(|row| row.id)
    }

    /// Selects the row whose tree id is `id`, as a press on it does.
    pub fn select_row(&mut self, id: &str, cx: &mut Context<Self>) -> bool {
        self.tree.update(cx, |tree, cx| tree.select(id, cx)).is_ok()
    }

    /// What the tree's last paint drew at the rows' ends: the last verdicts and the buttons.
    pub fn row_extras(&self, cx: &App) -> Vec<hbs_ui::tree::TreeRowExtras> {
        self.tree.read(cx).row_extras()
    }

    /// Whether the rows' context menu is open, and its entries as last opened.
    pub fn row_menu(&self, cx: &App) -> (bool, Vec<MenuEntry>) {
        let tree = self.tree.read(cx);
        (tree.menu_open(cx), tree.menu_entries(cx))
    }

    /// The test or test file of the selected row, when the selected row is one (`ux.md` 7
    /// 「직행 시작」: with the focus on the tree, F5 and Ctrl+F5 start it).
    pub fn selected_target(&self, cx: &App) -> Option<RowTarget> {
        let id = self.tree.read(cx).selected()?;
        self.row_target(&id)
    }

    /// The test or test file of the row whose tree id is `id`; `None` for any other row.
    pub fn row_target(&self, id: &str) -> Option<RowTarget> {
        let row = self.shown.source.explorer_row(id)?;
        let snapshot = self.shown.snapshot.as_ref()?;
        let (root, path) = self.entry(row)?;
        let (test, title) = match row.kind {
            ExplorerRowKind::Test => {
                let Some(FileIndex::Tests(tests)) = snapshot.index(row.entry?) else {
                    return None;
                };
                let test = tests.get(usize::try_from(row.test?).ok()?)?;
                (Some(test.key.clone()), Some(test.title.clone()))
            }
            ExplorerRowKind::File { .. } if snapshot.kind(row.entry?) == Some(FileKind::Test) => {
                (None, None)
            }
            _ => return None,
        };
        let record = self.marks.as_ref().and_then(|marks| match &title {
            Some(title) => marks.mark(&path, title).record.clone(),
            None => marks.files.get(&path).cloned(),
        });
        Some(RowTarget {
            path: Arc::from(root.join(&*path)),
            test,
            title,
            record,
        })
    }

    /// Runs `action` of the row whose tree id is `id` as its button or its menu item does: off
    /// with its reason does nothing (the button and the item cannot be pressed then).
    pub fn row_action(&mut self, id: &str, action: RowAction, cx: &mut Context<Self>) {
        self.refresh_start_reason(cx);
        let Some(target) = self.row_target(id) else {
            return;
        };
        let off = match action {
            RowAction::Run | RowAction::Debug => self.start_reason.is_some(),
            RowAction::GoToResults => target.record.is_none(),
        };
        if !off {
            cx.emit(ExplorerEvent::RowAction { action, target });
        }
    }

    /// The entries of the context menu of `row` (`ux.md` 2.1.3, the starting items): the row's
    /// main action and the actions it already has, each off with its reason. A row without
    /// actions has none.
    fn menu_entries(&self, id: &str, row: &ExplorerRow) -> Vec<(MenuEntry, MenuItem)> {
        let entry = |english: &'static str, korean: &'static str| {
            MenuEntry::new(korean).with_english(Some(english.into()))
        };
        let off = |entry: MenuEntry, reason: Option<[SharedString; 2]>| match reason {
            None => entry,
            Some(reason) => {
                let [english, korean] = [UiLanguage::English, UiLanguage::Korean].map(|l| {
                    SharedString::from(hbs_ui::ui_format!(
                        l,
                        "Unavailable ({})",
                        "쓸 수 없음({})",
                        pick(l, &reason)
                    ))
                });
                entry.clone().disabled_in(english, korean).unwrap_or(entry)
            }
        };
        let actions = |items: &mut Vec<(MenuEntry, MenuItem)>| {
            let target = self.row_target(id);
            let start = self.start_reason.clone();
            items.push((off(entry("Run", "실행"), start.clone()), MenuItem::Run));
            items.push((off(entry("Debug", "디버그"), start), MenuItem::Debug));
            let no_record = target
                .as_ref()
                .is_none_or(|t| t.record.is_none())
                .then(|| match &self.marks {
                    Some(marks) => marks.no_record.clone(),
                    None => {
                        let searching = hbs_ui::UiPhrase::new("Searching", EXPLORER_SCANNING);
                        [UiLanguage::English, UiLanguage::Korean]
                            .map(|l| SharedString::new_static(searching.text(l)))
                    }
                });
            items.push((
                off(entry("Go to results", "결과로 가기"), no_record),
                MenuItem::GoToResults,
            ));
        };
        let mut items = Vec::new();
        match row.kind {
            ExplorerRowKind::Folder { expanded } | ExplorerRowKind::Section { expanded, .. } => {
                items.push(if expanded {
                    (entry("Collapse", "접기"), MenuItem::Toggle)
                } else {
                    (entry("Expand", "펼치기"), MenuItem::Toggle)
                });
            }
            ExplorerRowKind::File { .. } => {
                items.push((entry("Open", "열기"), MenuItem::Activate));
                if self
                    .shown
                    .source
                    .is_action_row(self.shown.source.position(id).unwrap_or(usize::MAX))
                {
                    actions(&mut items);
                }
            }
            ExplorerRowKind::Test => {
                items.push((entry("Go to test", "테스트로 가기"), MenuItem::Activate));
                actions(&mut items);
            }
            ExplorerRowKind::Group { .. } => {
                items.push((
                    entry("Go to declaration", "선언으로 가기"),
                    MenuItem::Activate,
                ));
            }
            ExplorerRowKind::ProfileDetail { .. } | ExplorerRowKind::Link => {
                items.push((entry("Open", "열기"), MenuItem::Activate));
            }
            ExplorerRowKind::Issue => {}
        }
        items
    }

    /// Opens the context menu of the row whose tree id is `id` (the tree asked for it).
    fn open_row_menu(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        if !self.actions {
            return;
        }
        self.refresh_start_reason(cx);
        let Some(row) = self.shown.source.explorer_row(id).cloned() else {
            return;
        };
        let entries: Vec<MenuEntry> = self
            .menu_entries(id, &row)
            .into_iter()
            .map(|(entry, _)| entry)
            .collect();
        self.tree
            .update(cx, |tree, cx| tree.open_menu(entries, window, cx));
    }

    /// Runs the entry `index` of the context menu of the row whose tree id is `id`.
    fn menu_chosen(&mut self, id: &str, index: usize, cx: &mut Context<Self>) {
        self.refresh_start_reason(cx);
        let Some(row) = self.shown.source.explorer_row(id).cloned() else {
            return;
        };
        let Some((entry, item)) = self.menu_entries(id, &row).into_iter().nth(index) else {
            return;
        };
        if !entry.is_enabled() {
            return;
        }
        match item {
            MenuItem::Toggle | MenuItem::Activate => self.activate(&row, cx),
            MenuItem::Run => self.row_action(id, RowAction::Run, cx),
            MenuItem::Debug => self.row_action(id, RowAction::Debug, cx),
            MenuItem::GoToResults => self.row_action(id, RowAction::GoToResults, cx),
        }
    }

    /// The labels of the context menu of the row whose tree id is `id`, with the reason of each
    /// item that is off, in the window's language: what the menu opened there lists.
    pub fn menu_labels(
        &mut self,
        id: &str,
        cx: &mut Context<Self>,
    ) -> Vec<(SharedString, Option<SharedString>)> {
        self.refresh_start_reason(cx);
        let Some(row) = self.shown.source.explorer_row(id) else {
            return Vec::new();
        };
        self.menu_entries(id, row)
            .into_iter()
            .map(|(entry, _)| {
                (
                    entry.label_in(self.lang).clone(),
                    entry.reason_in(self.lang).cloned(),
                )
            })
            .collect()
    }

    /// Chooses the item labelled `label` (in the window's language) of the context menu of the
    /// row whose tree id is `id`, as a press on it does: an item that is off does nothing.
    pub fn choose_menu_item(&mut self, id: &str, label: &str, cx: &mut Context<Self>) -> bool {
        let Some(index) = self
            .menu_labels(id, cx)
            .iter()
            .position(|(item, _)| item.as_ref() == label)
        else {
            return false;
        };
        self.menu_chosen(id, index, cx);
        true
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
            marks: self.marks.clone(),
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
                .with_language(inputs.lang)
                .with_marks(inputs.marks.as_deref(), &inputs.snapshot);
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
                && self.marks == inputs.marks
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
            TextInputEvent::Rejected(error) => cx.emit(ExplorerEvent::FilterRejected(*error)),
            TextInputEvent::RenderFailed(message) => {
                cx.emit(ExplorerEvent::RenderFailed(message.clone()))
            }
        }
    }

    /// A tree event names a row of the source the tree has, which is `self.shown.source`. An
    /// id that source does not know does nothing (49.8 item 3). A selection opens nothing
    /// (49.8 item 5); the view's observers are told, for the selected row is the direct start's
    /// scope while the focus is here (package UXR-FIN2).
    fn tree_event(&mut self, _: Entity<Tree>, event: &TreeEvent, cx: &mut Context<Self>) {
        let (id, expand) = match event {
            TreeEvent::Selected { .. } => {
                cx.notify();
                return;
            }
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

/// What an item of a row's context menu does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MenuItem {
    /// `펼치기` / `접기`.
    Toggle,
    /// `열기`, `테스트로 가기`, `선언으로 가기`: the row's activation.
    Activate,
    Run,
    Debug,
    GoToResults,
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
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let style = self.appearance.read(cx).snapshot();
        let metrics = style.metrics;
        let theme = style.theme;
        // The rows' buttons say the direct start's reason of the moment (package UXR-TEST): a
        // change is given to the tree after this frame.
        if let Some(judge) = self.start_judge.clone() {
            let reason = judge(cx);
            if reason != self.start_reason {
                self.start_reason = reason;
                cx.defer_in(window, |view, _, cx| view.give_row_buttons(cx));
            }
        }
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
