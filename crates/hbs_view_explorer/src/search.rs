//! The 「찾기」 panel (contract change UXR-C2, ADR 0071 decision 3; `ux.md` 4.9 「「찾기」
//! 패널」; package UXR-NAV; `hbs_view_explorer.md` 49.20). The explorer's crate draws it
//! (judgment UXR-C2 4): it reads the project's files as the explorer lists them, and design 11's
//! table of crates stays as it is.
//!
//! The panel shows the one result of `hbs_workspace::ProjectSearch`: the uses of a name, or the
//! lines of the project with a query. Its head says what was searched, the counts and the
//! freshness; for a search of the project it has the query field, the case button and [찾기]. The
//! rows are file rows (the path, the text read, the number of lines) with their line rows
//! (`{n}줄`, the line's text with its matches marked) in the kit's virtualized tree, built on the
//! background executor. Choosing a line row emits [`SearchViewEvent::Go`]; the view opens nothing.

use std::collections::HashSet;
use std::ops::Range;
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
    metrics::FONT_FAMILY,
    theme::Token,
    tree::{
        Tree, TreeDetailStyle, TreeEvent, TreeFrame, TreeLabelStyle, TreeRow, TreeRowStyle,
        TreeSource,
    },
};
use hbs_workspace::{
    Freshness, ProjectCheckRefusal, ProjectSearch, SEARCH_FILES_MAX, SEARCH_LINES_MAX, SearchEvent,
    SearchPhase, SearchQuery, SearchRefusal, SearchReport, SearchSnapshot, SearchText, SkipReason,
};

/// The most Unicode scalars of a line row's text; a longer line is cut around its first match
/// so that the match shows ([출발점], package UXR-NAV).
pub const SEARCH_LINE_LABEL_MAX: usize = 160;
/// How many scalars before the first match a cut line row keeps.
const SEARCH_LINE_LEAD: usize = 40;

/// The model entity the panel reads and asks.
#[derive(Clone)]
pub struct SearchServices {
    pub search: Entity<ProjectSearch>,
}

/// A line the person chose: the file, the line from 1, the line's text when it was found and
/// whether the result was `낡음` then. The assembly goes to that line and says when its text
/// is not the one found (`ux.md` 4.9: `찾은 뒤에 바뀐 줄`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SearchTarget {
    pub path: Arc<Path>,
    pub line: u32,
    pub text: Arc<str>,
}

/// What the panel reports to its owner.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SearchViewEvent {
    /// A line row was chosen (`enter`, a double press).
    Go(SearchTarget),
    /// The query field refused an input; the kit's refusal as a value.
    QueryRejected(hbs_ui::InputError),
    /// The query field could not shape its text.
    RenderFailed(SharedString),
}

/// What the panel holds and drew; not a reading of the screen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SearchFrame {
    /// The head line: what was searched, the counts and the freshness; `None` without a result.
    pub head: Option<SharedString>,
    /// The lines under the head: files not searched, a cut list, a cut scan.
    pub notes: Vec<SharedString>,
    /// The empty state's words when the panel shows no rows (`찾은 것 없음`, `찾는 중`,
    /// `일치 없음`, `쓸 수 없음(이유)`).
    pub state: Option<SharedString>,
    /// Whether the query field, the case button and [찾기] are shown.
    pub query_tools: bool,
    pub query: SharedString,
    pub case_sensitive: bool,
    /// A search runs: [멈춤] is shown.
    pub running: bool,
    /// The rows of the tree's source, as `(depth, label, detail)`.
    pub rows: Vec<(u16, SharedString, Option<SharedString>)>,
    pub tree: Option<TreeFrame>,
}

/// One row of the panel's tree.
#[derive(Clone, Debug, PartialEq, Eq)]
struct SearchRow {
    id: SharedString,
    depth: u16,
    label: SharedString,
    detail: Option<SharedString>,
    expanded: Option<bool>,
    /// The ranges of the label to mark, for a line row.
    matched: Option<Arc<[Range<usize>]>>,
    /// What choosing the row does: a line row's place.
    target: Option<SearchTarget>,
}

/// The tree's source over one built list of rows. Cloning is one `Arc`.
#[derive(Clone)]
struct SearchSource {
    rows: Arc<[SearchRow]>,
}

impl TreeSource for SearchSource {
    fn len(&self) -> usize {
        self.rows.len()
    }

    fn row(&self, index: usize) -> Option<TreeRow> {
        let row = self.rows.get(index)?;
        Some(TreeRow {
            id: row.id.clone(),
            depth: row.depth,
            label: row.label.clone(),
            detail: row.detail.clone(),
            icon: (row.depth == 0).then_some(Icon::File),
            expanded: row.expanded,
        })
    }

    fn row_label_style(&self, index: usize) -> TreeLabelStyle {
        match self.rows.get(index).and_then(|row| row.matched.clone()) {
            Some(ranges) => TreeLabelStyle::Matched(ranges),
            None => TreeLabelStyle::Default,
        }
    }

    fn row_style(&self, index: usize) -> TreeRowStyle {
        TreeRowStyle {
            section: false,
            detail: match self.rows.get(index) {
                Some(row) if row.depth > 0 => TreeDetailStyle::Leading { width_at_14: 56 },
                _ => TreeDetailStyle::Trailing,
            },
        }
    }

    fn position(&self, id: &str) -> Option<usize> {
        self.rows.iter().position(|row| row.id == id)
    }

    fn parent(&self, index: usize) -> Option<usize> {
        let row = self.rows.get(index)?;
        if row.depth == 0 {
            return None;
        }
        self.rows[..index]
            .iter()
            .rposition(|found| found.depth == 0)
    }
}

/// The words of the text a file was read in (`ux.md` 3: `편집기의 글` / `디스크의 파일`).
fn read_words(language: UiLanguage, source: SearchText) -> &'static str {
    match source {
        SearchText::Editor { .. } => language.label("Editor text", "편집기의 글"),
        SearchText::Disk => language.label("File on disk", "디스크의 파일"),
    }
}

/// A line row's label and marks: the text without its leading spaces and tabs, cut around the
/// first match when it is longer than [`SEARCH_LINE_LABEL_MAX`] scalars (`…` before and after);
/// the ranges moved with it.
pub(crate) fn line_label(text: &str, ranges: &[Range<usize>]) -> (String, Vec<Range<usize>>) {
    let lead = text.len() - text.trim_start_matches([' ', '\t']).len();
    let trimmed = &text[lead..];
    let moved: Vec<Range<usize>> = ranges
        .iter()
        .filter(|range| range.start >= lead)
        .map(|range| range.start - lead..range.end - lead)
        .collect();
    if trimmed.chars().count() <= SEARCH_LINE_LABEL_MAX {
        return (trimmed.to_owned(), moved);
    }
    let first = moved.first().map_or(0, |range| range.start);
    let before = trimmed[..first].chars().count();
    let skip = before.saturating_sub(SEARCH_LINE_LEAD);
    let start = trimmed
        .char_indices()
        .nth(skip)
        .map_or(trimmed.len(), |(at, _)| at);
    let end = trimmed[start..]
        .char_indices()
        .nth(SEARCH_LINE_LABEL_MAX)
        .map_or(trimmed.len(), |(at, _)| start + at);
    let mut label = String::new();
    let prefix = if start > 0 { "…" } else { "" };
    label.push_str(prefix);
    label.push_str(&trimmed[start..end]);
    if end < trimmed.len() {
        label.push('…');
    }
    let shift = prefix.len();
    let kept = moved
        .into_iter()
        .filter(|range| range.start >= start && range.end <= end)
        .map(|range| range.start - start + shift..range.end - start + shift)
        .collect();
    (label, kept)
}

/// The rows of `report`, the files of `collapsed` without their line rows.
fn build_rows(
    report: &SearchReport,
    collapsed: &HashSet<Arc<Path>>,
    language: UiLanguage,
) -> Vec<SearchRow> {
    let mut rows = Vec::new();
    for (file_index, file) in report.files.iter().enumerate() {
        let open = !collapsed.contains(&file.path);
        let count = file.lines.len();
        rows.push(SearchRow {
            id: format!("f{file_index}").into(),
            depth: 0,
            label: file.relative.to_string().into(),
            detail: Some(
                format!(
                    "{} · {}",
                    read_words(language, file.source),
                    // A count of lines, not a line number (contract tidy UXR-C3 (4)).
                    hbs_ui::ui_format!(language, "Lines: {count}", "줄 {count}개")
                )
                .into(),
            ),
            expanded: Some(open),
            matched: None,
            target: None,
        });
        if !open {
            continue;
        }
        for (line_index, line) in file.lines.iter().enumerate() {
            let (label, ranges) = line_label(&line.text, &line.ranges);
            let number = line.number;
            rows.push(SearchRow {
                id: format!("f{file_index}.{line_index}").into(),
                depth: 1,
                label: label.into(),
                // The line number in the form of `ux.md` 13.3 (package UXR-FIN2).
                detail: Some(hbs_ui::ui_format!(language, "Line {number}", "{number}줄").into()),
                expanded: None,
                matched: Some(ranges.into()),
                target: Some(SearchTarget {
                    path: Arc::clone(&file.path),
                    line: number,
                    text: Arc::clone(&line.text),
                }),
            });
        }
    }
    rows
}

/// The head line of `report` with its freshness.
fn head_of(report: &SearchReport, freshness: Option<Freshness>, language: UiLanguage) -> String {
    let what = match &report.query {
        SearchQuery::Text { query, .. } => hbs_ui::ui_format!(
            language,
            "Project search · \"{query}\"",
            "프로젝트 찾기 · \"{query}\""
        ),
        SearchQuery::References { name, .. } => {
            hbs_ui::ui_format!(language, "References · {name}", "쓰는 곳 · {name}")
        }
    };
    let lines = report.lines;
    let files = report.files.len();
    let counts = hbs_ui::ui_format!(
        language,
        "Lines: {lines} · Files: {files}",
        "줄 {lines}개 · 파일 {files}개"
    );
    let fresh = match freshness {
        Some(Freshness::Stale) => language.label("Stale", "낡음"),
        _ => language.label("Current", "현재"),
    };
    format!("{what} · {counts} · {fresh}")
}

/// The lines under the head: what was not searched, a cut list, a cut scan.
fn notes_of(report: &SearchReport, language: UiLanguage) -> Vec<String> {
    let mut notes = Vec::new();
    let count = |want: fn(&SkipReason) -> bool| {
        report.skipped.iter().filter(|skip| want(&skip.why)).count()
    };
    let not_read = count(|why| matches!(why, SkipReason::NotRead(_)));
    let not_bound = count(|why| matches!(why, SkipReason::NotBound(_)));
    let unresolved = count(|why| matches!(why, SkipReason::Unresolved));
    if not_read > 0 {
        notes.push(hbs_ui::ui_format!(
            language,
            "Files not read (too large, not UTF-8 or unreadable): {not_read}, not counted as no match",
            "읽지 못한 파일 {not_read}개(너무 큼, UTF-8이 아님, 읽기 실패): 일치 없음으로 세지 않음"
        ));
    }
    if not_bound > 0 {
        notes.push(hbs_ui::ui_format!(
            language,
            "Files not bound: {not_bound}, not counted as no use",
            "결합하지 못한 파일 {not_bound}개: 쓰는 곳 없음으로 세지 않음"
        ));
    }
    if unresolved > 0 {
        notes.push(hbs_ui::ui_format!(
            language,
            "Files with unresolved names: {unresolved}, their uses not all known",
            "풀리지 않은 이름이 있는 파일 {unresolved}개: 쓰는 곳을 다 알지 못함"
        ));
    }
    if report.cut {
        let (lines, files) = (SEARCH_LINES_MAX, SEARCH_FILES_MAX);
        notes.push(hbs_ui::ui_format!(
            language,
            "More · shown up to lines: {lines}, files: {files}",
            "더 있음 · 줄 {lines}개, 파일 {files}개까지 보임"
        ));
    }
    if report.left > 0 {
        let left = report.left;
        notes.push(hbs_ui::ui_format!(
            language,
            "Test files not searched: {left}, past the limit",
            "찾지 않은 테스트 파일 {left}개: 상한을 넘음"
        ));
    }
    if matches!(report.scan, hbs_workspace::ScanState::Truncated { .. }) {
        notes.push(
            language
                .label(
                    "Too many entries; only some are shown",
                    crate::strings::EXPLORER_TRUNCATED,
                )
                .to_owned(),
        );
    }
    notes
}

/// The reason of a refusal, without `쓸 수 없음(…)` around it.
pub(crate) fn refusal_reason(refusal: &SearchRefusal, language: UiLanguage) -> String {
    match refusal {
        SearchRefusal::Folder(ProjectCheckRefusal::NoFolder) => language
            .label("no folder open", "열린 폴더 없음")
            .to_owned(),
        SearchRefusal::Folder(ProjectCheckRefusal::Scanning) => language
            .label("folder is being scanned", "폴더를 훑는 중")
            .to_owned(),
        SearchRefusal::Folder(_) => language
            .label("the folder could not be read", "폴더를 읽지 못함")
            .to_owned(),
        SearchRefusal::Query => language.label("no query", "검색어 없음").to_owned(),
        SearchRefusal::NoName => language
            .label(
                "this name has no references to find",
                "이 이름에는 쓰는 곳 찾기가 없음",
            )
            .to_owned(),
        SearchRefusal::NeedsProfile => language
            .label("no DUT profile selected", "DUT 프로필을 고르지 않음")
            .to_owned(),
        SearchRefusal::Unknown(name) => {
            hbs_ui::ui_format!(language, "Unknown · {name}", "알 수 없음 · {name}")
        }
        SearchRefusal::Unavailable(reason) => hbs_workspace::layer_reason_text_in(
            reason,
            match language {
                UiLanguage::English => hbs_workspace::Language::English,
                UiLanguage::Korean => hbs_workspace::Language::Korean,
            },
        ),
    }
}

/// The 「찾기」 panel.
pub struct SearchView {
    services: SearchServices,
    appearance: Entity<UiAppearance>,
    lang: UiLanguage,
    query: Entity<TextInput>,
    case_sensitive: bool,
    case_focus: FocusHandle,
    find_focus: FocusHandle,
    stop_focus: FocusHandle,
    tree: Entity<Tree>,
    snapshot: Arc<SearchSnapshot>,
    source: SearchSource,
    collapsed: HashSet<Arc<Path>>,
    /// Counts the builds started; a build of an older count is dropped.
    builds: u64,
    _subscriptions: [Subscription; 4],
}

impl EventEmitter<SearchViewEvent> for SearchView {}

impl SearchView {
    /// The panel over the search's current state, the query field at `tab_index`.
    pub fn new(
        services: SearchServices,
        appearance: Entity<UiAppearance>,
        tab_index: isize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let lang = appearance.read(cx).snapshot().language;
        let query = cx.new(|cx| {
            TextInput::new(
                appearance.clone(),
                InputTextStyle::Ui,
                tab_index,
                window,
                cx,
            )
        });
        if let Err(error) = query.update(cx, |input, cx| {
            input.set_placeholder(placeholder(lang), window, cx)
        }) {
            cx.emit(SearchViewEvent::QueryRejected(error));
        }
        let tree = cx.new(|cx| {
            Tree::new(
                lang.label("No items to display", crate::strings::EXPLORER_NO_ROWS),
                appearance.clone(),
                tab_index.saturating_add(4),
                cx,
            )
        });
        let subscriptions = [
            cx.observe_in(
                &appearance,
                window,
                |view: &mut Self, appearance, window, cx| {
                    let lang = appearance.read(cx).snapshot().language;
                    if view.lang != lang {
                        view.lang = lang;
                        if let Err(error) = view.query.update(cx, |input, cx| {
                            input.set_placeholder(placeholder(lang), window, cx)
                        }) {
                            cx.emit(SearchViewEvent::QueryRejected(error));
                        }
                        view.rebuild(cx);
                        cx.notify();
                    }
                },
            ),
            cx.subscribe(
                &services.search,
                |view: &mut Self, _, event: &SearchEvent, cx| {
                    let SearchEvent::Changed(snapshot) = event;
                    let rebuild = match (&snapshot.report, &view.snapshot.report) {
                        (Some(new), Some(old)) => !Arc::ptr_eq(new, old),
                        (None, None) => false,
                        _ => true,
                    };
                    view.snapshot = Arc::clone(snapshot);
                    if rebuild {
                        view.collapsed.clear();
                        view.rebuild(cx);
                    }
                    cx.notify();
                },
            ),
            cx.subscribe(
                &query,
                |view: &mut Self, _, event: &TextInputEvent, cx| match event {
                    TextInputEvent::Confirmed(_) => view.find(cx),
                    TextInputEvent::Rejected(error) => {
                        cx.emit(SearchViewEvent::QueryRejected(*error));
                    }
                    TextInputEvent::RenderFailed(text) => {
                        cx.emit(SearchViewEvent::RenderFailed(text.clone()));
                    }
                    TextInputEvent::Changed(_) | TextInputEvent::Cancelled => {}
                },
            ),
            cx.subscribe(&tree, |view: &mut Self, _, event: &TreeEvent, cx| {
                view.tree_event(event, cx);
            }),
        ];
        let snapshot = services.search.read(cx).snapshot();
        let mut view = SearchView {
            services,
            appearance,
            lang,
            query,
            case_sensitive: false,
            case_focus: cx.focus_handle().tab_index(tab_index + 1).tab_stop(true),
            find_focus: cx.focus_handle().tab_index(tab_index + 2).tab_stop(true),
            stop_focus: cx.focus_handle().tab_index(tab_index + 3).tab_stop(true),
            tree,
            snapshot,
            source: SearchSource {
                rows: Arc::from([]),
            },
            collapsed: HashSet::new(),
            builds: 0,
            _subscriptions: subscriptions,
        };
        view.rebuild(cx);
        view
    }

    /// The query field's focus: the assembly gives it focus when the panel is shown for a
    /// search of the project (`ux.md` 4.9).
    pub fn query_focus(&self, cx: &App) -> FocusHandle {
        self.query.read(cx).focus_handle(cx)
    }

    /// Puts `text` in the query field (the editor's selection of one line, `ux.md` 4.9). A text
    /// the field refuses (a line break) is not put and is the refusal's event.
    pub fn set_query(&mut self, text: &str, window: &mut Window, cx: &mut Context<Self>) {
        if let Err(error) = self
            .query
            .update(cx, |input, cx| input.set_value(text, window, cx))
        {
            cx.emit(SearchViewEvent::QueryRejected(error));
        }
    }

    /// Searches the project for the field's query with the case option ([찾기], `enter`).
    pub fn find(&mut self, cx: &mut Context<Self>) {
        let query = self.query.read(cx).value().to_owned();
        let case_sensitive = self.case_sensitive;
        // A refusal is the search's phase; the panel shows it.
        let _ = self.services.search.update(cx, |search, cx| {
            search.find_text(&query, case_sensitive, cx)
        });
    }

    /// The case button: case matters or not for the next search.
    pub fn toggle_case(&mut self, cx: &mut Context<Self>) {
        self.case_sensitive = !self.case_sensitive;
        cx.notify();
    }

    /// [멈춤]: ends the search that runs.
    pub fn stop(&mut self, cx: &mut Context<Self>) {
        self.services
            .search
            .update(cx, |search, cx| search.stop(cx));
    }

    /// [다시 찾기]: the last result's search again.
    pub fn again(&mut self, cx: &mut Context<Self>) {
        let _ = self
            .services
            .search
            .update(cx, |search, cx| search.again(cx));
    }

    /// Chooses the row `id` as `enter` does (the tree's activation).
    pub fn activate(&mut self, id: &str, cx: &mut Context<Self>) {
        self.tree_event(&TreeEvent::Activated { id: id.into() }, cx);
    }

    /// The ids of the rows of the tree's source, in order.
    pub fn row_ids(&self) -> Vec<SharedString> {
        self.source.rows.iter().map(|row| row.id.clone()).collect()
    }

    /// What the panel holds and drew.
    pub fn frame(&self, cx: &App) -> SearchFrame {
        let (head, notes, state, query_tools, running) = self.shown();
        SearchFrame {
            head: head.map(SharedString::from),
            notes: notes.into_iter().map(SharedString::from).collect(),
            state: state.map(SharedString::from),
            query_tools,
            query: self.query.read(cx).value().to_owned().into(),
            case_sensitive: self.case_sensitive,
            running,
            rows: self
                .source
                .rows
                .iter()
                .map(|row| (row.depth, row.label.clone(), row.detail.clone()))
                .collect(),
            tree: Some(self.tree.read(cx).frame()),
        }
    }

    /// The head, the notes, the empty state's words, whether the query tools show and whether
    /// a search runs, from the snapshot.
    fn shown(&self) -> (Option<String>, Vec<String>, Option<String>, bool, bool) {
        let lang = self.lang;
        let snapshot = &self.snapshot;
        let running = matches!(snapshot.phase, SearchPhase::Running(_));
        let references = match (&snapshot.phase, &snapshot.report) {
            (SearchPhase::Running(SearchQuery::References { .. }), _) => true,
            (SearchPhase::Running(SearchQuery::Text { .. }), _) => false,
            (_, Some(report)) => matches!(report.query, SearchQuery::References { .. }),
            (_, None) => false,
        };
        let head = snapshot
            .report
            .as_ref()
            .map(|report| head_of(report, snapshot.freshness, lang));
        let notes = snapshot
            .report
            .as_ref()
            .map(|report| notes_of(report, lang))
            .unwrap_or_default();
        let state = match (&snapshot.phase, &snapshot.report) {
            (SearchPhase::Refused(refusal), _) => Some(hbs_ui::ui_format!(
                lang,
                "Unavailable ({})",
                "쓸 수 없음({})",
                refusal_reason(refusal, lang)
            )),
            (SearchPhase::Running(_), _) => Some(lang.label("Searching", "찾는 중").to_owned()),
            (_, None) => Some(
                lang.label(
                    "Nothing found yet · type in the field and press Enter, or find the references of a name in the editor",
                    "찾은 것 없음 · 칸에 적고 Enter를 누르거나, 편집기의 이름에서 쓰는 곳을 찾으세요",
                )
                .to_owned(),
            ),
            (_, Some(report)) if report.files.is_empty() => {
                Some(lang.label("No matches", "일치 없음").to_owned())
            }
            _ => None,
        };
        (head, notes, state, !references, running)
    }

    /// Builds the tree's rows from the snapshot's result on the background executor.
    fn rebuild(&mut self, cx: &mut Context<Self>) {
        self.builds += 1;
        let build = self.builds;
        let Some(report) = self.snapshot.report.clone() else {
            self.give(build, Vec::new(), cx);
            return;
        };
        let collapsed = self.collapsed.clone();
        let lang = self.lang;
        let work = cx.background_spawn(async move { build_rows(&report, &collapsed, lang) });
        cx.spawn(async move |this, cx| {
            let rows = work.await;
            // The view was released: nobody shows the rows.
            let _ = this.update(cx, |view, cx| view.give(build, rows, cx));
        })
        .detach();
    }

    fn give(&mut self, build: u64, rows: Vec<SearchRow>, cx: &mut Context<Self>) {
        if build != self.builds {
            return;
        }
        self.source = SearchSource { rows: rows.into() };
        let source: Rc<dyn TreeSource> = Rc::new(self.source.clone());
        self.tree.update(cx, |tree, cx| tree.set_source(source, cx));
        cx.notify();
    }

    fn tree_event(&mut self, event: &TreeEvent, cx: &mut Context<Self>) {
        match event {
            TreeEvent::Selected { .. } => {}
            TreeEvent::ToggleRequested { id, expand } => {
                let Some(row) = self.source.rows.iter().find(|row| row.id == *id) else {
                    return;
                };
                let Some(file) = self.file_of(row) else {
                    return;
                };
                if *expand {
                    self.collapsed.remove(&file);
                } else {
                    self.collapsed.insert(file);
                }
                self.rebuild(cx);
            }
            TreeEvent::Activated { id } => {
                let Some(row) = self.source.rows.iter().find(|row| row.id == *id) else {
                    return;
                };
                match &row.target {
                    Some(target) => cx.emit(SearchViewEvent::Go(target.clone())),
                    None => {
                        // A file row opens and closes its lines.
                        if let Some(file) = self.file_of(row) {
                            if !self.collapsed.remove(&file) {
                                self.collapsed.insert(file);
                            }
                            self.rebuild(cx);
                        }
                    }
                }
            }
        }
    }

    /// The file of a file row of the shown result.
    fn file_of(&self, row: &SearchRow) -> Option<Arc<Path>> {
        let index: usize = row.id.strip_prefix('f')?.split('.').next()?.parse().ok()?;
        let report = self.snapshot.report.as_ref()?;
        report.files.get(index).map(|file| Arc::clone(&file.path))
    }
}

fn placeholder(lang: UiLanguage) -> &'static str {
    lang.label("Find in project", "프로젝트에서 찾기")
}

impl Focusable for SearchView {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.query.read(cx).focus_handle(cx)
    }
}

impl Render for SearchView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let style = self.appearance.read(cx).snapshot();
        let metrics = style.metrics;
        let theme = style.theme;
        let lang = self.lang;
        let (head, notes, state, query_tools, running) = self.shown();
        let view = cx.weak_entity();
        let case_view = view.clone();
        let stop_view = view.clone();
        let again_view = view.clone();
        let fresh_stale = matches!(self.snapshot.freshness, Some(Freshness::Stale));
        div()
            .flex()
            .flex_col()
            .size_full()
            .min_h_0()
            .bg(theme.color(Token::PanelBackground))
            .text_color(theme.color(Token::Text))
            .font_family(FONT_FAMILY)
            .text_size(px(metrics.body_size()))
            .when(query_tools, |panel| {
                panel.child(
                    style
                        .panel_inset()
                        .flex()
                        .items_center()
                        .gap(px(metrics.space()))
                        .child(div().flex_1().min_w_0().child(self.query.clone()))
                        .child(
                            hbs_ui::Button::new(
                                "search-case",
                                lang.label("Match case", "대소문자 구분"),
                                &self.case_focus,
                                self.appearance.clone(),
                            )
                            .selected(self.case_sensitive)
                            .on_activate(move |_, cx| {
                                let _ = case_view.update(cx, |v, cx| v.toggle_case(cx));
                            }),
                        )
                        .child(
                            hbs_ui::Button::new(
                                "search-find",
                                lang.label("Find", "찾기"),
                                &self.find_focus,
                                self.appearance.clone(),
                            )
                            .on_activate(move |_, cx| {
                                let _ = view.update(cx, |v, cx| v.find(cx));
                            }),
                        ),
                )
            })
            .when(
                !query_tools && !running && self.snapshot.report.is_some(),
                |panel| {
                    panel.child(
                        style.panel_inset().flex().items_center().child(
                            hbs_ui::Button::new(
                                "search-again",
                                lang.label("Find again", "다시 찾기"),
                                &self.find_focus,
                                self.appearance.clone(),
                            )
                            .on_activate(move |_, cx| {
                                let _ = again_view.update(cx, |v, cx| v.again(cx));
                            }),
                        ),
                    )
                },
            )
            .when_some(head, |panel, head| {
                panel.child(
                    style
                        .status_line()
                        .when(fresh_stale, |line| {
                            line.text_color(theme.color(Token::Warning))
                        })
                        .child(hbs_ui::painted_text(head)),
                )
            })
            .children(
                notes
                    .into_iter()
                    .map(|note| style.status_line().child(hbs_ui::painted_text(note))),
            )
            .when(running, |panel| {
                panel.child(
                    style.status_line().child(
                        hbs_ui::Button::new(
                            "search-stop",
                            lang.label("Stop", "멈춤"),
                            &self.stop_focus,
                            self.appearance.clone(),
                        )
                        .on_activate(move |_, cx| {
                            let _ = stop_view.update(cx, |v, cx| v.stop(cx));
                        }),
                    ),
                )
            })
            .when_some(state, |panel, words| {
                panel.child(style.empty_state(words).flex_shrink_0())
            })
            .when(!self.source.rows.is_empty(), |panel| {
                panel.child(div().flex_1().min_h_0().child(self.tree.clone()))
            })
    }
}

/// The panel as a new entity: what the assembly's panel factory calls.
pub fn create_search(
    services: SearchServices,
    appearance: Entity<UiAppearance>,
    tab_index: isize,
    window: &mut Window,
    cx: &mut App,
) -> Entity<SearchView> {
    cx.new(|cx| SearchView::new(services, appearance, tab_index, window, cx))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A line row drops the leading indentation and moves the marks with it; a long line is
    /// cut around its first match with `…`, the match kept. Catches a mark that points at the
    /// wrong letters after the cut, a long line cut before its match.
    #[test]
    fn a_line_row_keeps_its_matches_in_view() {
        let (label, ranges) = line_label("    call shutdown", std::slice::from_ref(&(9..17)));
        assert_eq!(label, "call shutdown");
        assert_eq!(&label[ranges[0].clone()], "shutdown");
        let long = format!("{}needle{}", "a".repeat(300), "b".repeat(300));
        let (label, ranges) = line_label(&long, std::slice::from_ref(&(300..306)));
        assert!(label.starts_with('…') && label.ends_with('…'), "{label}");
        assert_eq!(&label[ranges[0].clone()], "needle");
        assert!(label.chars().count() <= SEARCH_LINE_LABEL_MAX + 2);
    }
}
