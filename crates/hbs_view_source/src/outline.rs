//! The outline panel (contract 28 view share, row c2; S2-CG plan 5.3 item 11, OD-7;
//! `hbs_view_source.md` 9.7): the outline of the document the shared selection names, as a
//! kit tree. A second view of this crate (one crate, two views: the written exception of
//! OD-7 (a)); like the source view it registers nothing.
//!
//! Row c2 wrote the surface, the strings and the rows of an outline ([`outline_rows_in`]);
//! package S2-G9 wrote the panel: it follows the shared selection and the analysis of the
//! document it names, gives the kit tree a source of the rows, marks the row of the caret, and
//! turns an activated row into a navigation request. Package S2-RF-G moved the making of the
//! source to the background executor and releases the previous one there (9.7 item 4, 9.16).

use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::sync::Arc;

use gpui::{
    App, Context, Entity, EventEmitter, FocusHandle, Focusable, SharedString, Subscription, Window,
    div, prelude::*, px,
};
use hbs_text::{LineId, Revision};
use hbs_ui::icons::Icon;
use hbs_ui::metrics::FONT_FAMILY;
use hbs_ui::theme::Token;
use hbs_ui::tree::{Tree, TreeEvent, TreeFrame, TreeRow, TreeSource};
use hbs_ui::{StatusLabel, StatusTone, UiAppearance};
use hbs_workspace::{
    Analysis, AnalysisEvent, DocumentAnalysis, DocumentEvent, DocumentId, Documents, NavRequest,
    NavTarget, Navigator, NavigatorEvent, OutlineEntry, OutlineKind, SelectionSnapshot,
};

use crate::SourceServices;
use crate::language::text_current;
use crate::strip::unknown_text_in;

/// The panel's title in the left region (`ux.md` 1; plan OD-7).
pub const OUTLINE_TITLE: &str = "개요";

/// The panel's line when the document's analysis has no outline or an empty one.
pub const OUTLINE_EMPTY: &str = "개요 없음";

/// The panel's line when the shared selection names no document.
pub const OUTLINE_NO_DOCUMENT: &str = "열린 문서 없음";

/// The panel's line while the named document has no published analysis yet (`ux.md` 3: the
/// answer has not come; never "개요 없음").
pub const OUTLINE_PENDING: &str = "찾는 중";

/// The panel's label while the outline it shows was made from an older revision (`ux.md` 3,
/// the axis 신선도).
pub const OUTLINE_STALE: &str = "낡음";

/// The panel's line when it was built without the analysis service: `쓸 수 없음(분석이
/// 이어지지 않음)` (`hbs_view_source.md` 9.7) [출발점].
pub const OUTLINE_NO_ANALYSIS: &str = "쓸 수 없음(분석이 이어지지 않음)";

/// Which of its states the panel shows (`hbs_view_source.md` 9.7).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum OutlineState {
    /// Built without the analysis service: [`OUTLINE_NO_ANALYSIS`].
    NoAnalysis,
    /// The shared selection names no document: [`OUTLINE_NO_DOCUMENT`].
    NoDocument,
    /// The named document has no published analysis yet: [`OUTLINE_PENDING`].
    Pending,
    /// Its analysis has no outline entry: [`OUTLINE_EMPTY`].
    Empty,
    /// The rows of its analysis' outline.
    Rows,
}

/// One row of the outline: an entry of the analysis' outline as the tree shows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OutlineRow {
    /// The entry's index in `DocumentAnalysis::outline`.
    pub entry: usize,
    /// How many entries hold this one (`OutlineEntry::depth`).
    pub depth: u32,
    /// What the row shows ([`outline_rows_in`]).
    pub label: SharedString,
    pub kind: OutlineKind,
    pub number: Option<usize>,
    pub expanded: Option<bool>,
    /// The entry's line, the target of `Navigator::go_to(Line(id))`.
    pub line: LineId,
}

/// The rows of `outline`, one per entry in its order (`hbs_view_source.md` 9.7). The label is
/// the entry's title when it has one (a test's, a titled step's, a group's name, a table's key
/// path), else the keyword of its line as contract 22 spells it (`setup`, `teardown`, an
/// untitled `step`). An entry of a kind this version does not know is labelled
/// `이 버전이 모르는 값 {Debug}`, that fixed phrase in `lang`; every other label is the
/// document's own words and is the same in both languages.
pub fn outline_rows_in(lang: hbs_ui::UiLanguage, outline: &[OutlineEntry]) -> Vec<OutlineRow> {
    outline
        .iter()
        .enumerate()
        .map(|(entry, item)| OutlineRow {
            entry,
            depth: item.depth,
            label: row_label(lang, item),
            kind: item.kind,
            number: None,
            expanded: None,
            line: item.line,
        })
        .collect()
}

/// The label of one entry.
fn row_label(lang: hbs_ui::UiLanguage, item: &OutlineEntry) -> SharedString {
    use hbs_script::Keyword;
    if let Some(title) = &item.title {
        return title.to_string().into();
    }
    let keyword = match item.kind {
        OutlineKind::Script(hbs_script::OutlineKind::Test) => Keyword::Test,
        OutlineKind::Script(hbs_script::OutlineKind::Step) => Keyword::Step,
        OutlineKind::Script(hbs_script::OutlineKind::Setup) => Keyword::Setup,
        OutlineKind::Script(hbs_script::OutlineKind::Teardown) => Keyword::Teardown,
        OutlineKind::Script(hbs_script::OutlineKind::Group) => Keyword::Group,
        // Contract 27 gives every table its key path (`hbs_workspace.md` 27.32 item 2); a
        // table without one is not a value this version knows.
        OutlineKind::Table => return unknown_text_in(lang, &item.kind).into(),
    };
    keyword.as_str().into()
}

/// What the panel holds and what its tree last painted. A record of submitted values, not a
/// reading of the screen (`hbs_ui.md` 46.1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OutlineFrame {
    pub state: OutlineState,
    /// The document the shared selection named when the panel last changed; `None` when it
    /// names none.
    pub document: Option<DocumentId>,
    /// The panel's line above the tree: one of the `OUTLINE_*` lines; `None` with rows.
    pub message: Option<SharedString>,
    /// Whether the panel shows [`OUTLINE_STALE`]: the rows were made from an analysis whose
    /// text layer is stale.
    pub stale: bool,
    /// The rows of the tree's current source.
    pub rows: Arc<[OutlineRow]>,
    /// The row that holds the caret of the document's view, when one does.
    pub caret_row: Option<usize>,
    /// The kit tree's record of its last paint, when the panel's last paint drew the tree.
    pub tree: Option<TreeFrame>,
}

/// What the panel reports for its owner to show as a notice. Activation goes to the
/// navigator, not here.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OutlineEvent {
    /// The kit tree refused the panel's rows or could not draw them: the kit's text.
    Refused(SharedString),
}

/// The rows of one analysis as the kit tree's source (`hbs_ui.md` 46.18): every row a leaf,
/// its id the analysis' revision and the entry's index (never its text), the parents found
/// once when the source is made. Its parts are shared: a clone copies handles, so the tree's
/// copy can be dropped on the foreground while the panel's is released in the background.
#[derive(Clone)]
struct OutlineSource {
    /// The id of every row starts with this: the revision of the analysis.
    prefix: Arc<str>,
    rows: Arc<[OutlineRow]>,
    ids: Arc<[SharedString]>,
    parents: Arc<[Option<usize>]>,
    lang: hbs_ui::UiLanguage,
}

impl OutlineSource {
    fn new(revision: Revision, rows: Arc<[OutlineRow]>, lang: hbs_ui::UiLanguage) -> OutlineSource {
        let prefix = format!("{revision:?}/");
        let ids = (0..rows.len())
            .map(|index| SharedString::from(format!("{prefix}{index}")))
            .collect();
        // The nearest earlier row one level less deep: the rows that may still hold the next
        // one, deepest last.
        let mut parents = Vec::with_capacity(rows.len());
        let mut open: Vec<(u32, usize)> = Vec::new();
        for (index, row) in rows.iter().enumerate() {
            while open.last().is_some_and(|&(depth, _)| depth >= row.depth) {
                open.pop();
            }
            let parent = open
                .last()
                .filter(|&&(depth, _)| depth.checked_add(1) == Some(row.depth))
                .map(|&(_, at)| at);
            parents.push(parent);
            open.push((row.depth, index));
        }
        OutlineSource {
            prefix: prefix.into(),
            rows,
            ids,
            parents: parents.into(),
            lang,
        }
    }

    /// The id of the row at `index`.
    fn id(&self, index: usize) -> Option<&SharedString> {
        self.ids.get(index)
    }
}

impl TreeSource for OutlineSource {
    fn len(&self) -> usize {
        self.rows.len()
    }

    fn row(&self, index: usize) -> Option<TreeRow> {
        let row = self.rows.get(index)?;
        Some(TreeRow {
            id: self.ids.get(index)?.clone(),
            // An outline deeper than the tree's depth type is drawn at its bound, and the
            // tree shows the jump as the row's fault (`hbs_ui.md` 46.18).
            depth: u16::try_from(row.depth).unwrap_or(u16::MAX),
            label: row.label.clone(),
            detail: row.number.map(|n| {
                if row.kind == OutlineKind::Script(hbs_script::OutlineKind::Step) {
                    hbs_ui::ui_format!(self.lang, "step, line {n}", "단계, {n}줄").into()
                } else {
                    hbs_ui::ui_format!(self.lang, "line {n}", "{n}줄").into()
                }
            }),
            icon: Some(
                if row.kind == OutlineKind::Script(hbs_script::OutlineKind::Test) {
                    Icon::Test
                } else {
                    Icon::Outline
                },
            ),
            expanded: row.expanded,
        })
    }

    fn row_icon_color(&self, index: usize) -> Option<Token> {
        if self
            .rows
            .get(index)
            .is_some_and(|r| r.kind == OutlineKind::Script(hbs_script::OutlineKind::Test))
        {
            Some(Token::SyntaxString)
        } else {
            None
        }
    }

    fn position(&self, id: &str) -> Option<usize> {
        let index: usize = id.strip_prefix(&*self.prefix)?.parse().ok()?;
        (self.ids.get(index)?.as_ref() == id).then_some(index)
    }

    fn parent(&self, index: usize) -> Option<usize> {
        self.parents.get(index).copied().flatten()
    }
}

/// One analysis' outline as the panel shows it: the analysis, the tree's source of its rows
/// and the first entry of each line. Made on the background executor and released there (9.7
/// item 4); the tree holds a copy of the source's handles, never the last one.
struct Shown {
    analysis: Arc<DocumentAnalysis>,
    source: OutlineSource,
    /// The first outline entry of each line, for a caret measured in another revision.
    lines: Arc<HashMap<LineId, usize>>,
}

impl Shown {
    /// The rows, their ids, their parents and the line table of `analysis`: work proportional
    /// to the outline's entries, done off the foreground.
    fn new(
        analysis: Arc<DocumentAnalysis>,
        lang: hbs_ui::UiLanguage,
        document: Option<Arc<hbs_workspace::DocumentSnapshot>>,
        collapsed: HashSet<LineId>,
    ) -> Shown {
        let mut rows = Vec::new();
        let mut lines = HashMap::new();
        let mut hidden = None;
        for mut row in outline_rows_in(lang, &analysis.outline) {
            if hidden.is_some_and(|depth| row.depth > depth) {
                continue;
            }
            hidden = None;
            row.number = document
                .as_ref()
                .filter(|d| d.revision == analysis.key.revision)
                .map(|d| {
                    d.text.lines().partition_point(|line| {
                        line.range.start <= analysis.outline[row.entry].range.start
                    })
                })
                .filter(|n| *n > 0);
            if analysis
                .outline
                .get(row.entry + 1)
                .is_some_and(|next| next.depth > row.depth)
            {
                let open = !collapsed.contains(&row.line);
                row.expanded = Some(open);
                if !open {
                    hidden = Some(row.depth);
                }
            }
            lines.entry(row.line).or_insert(row.entry);
            rows.push(row);
        }
        let source = OutlineSource::new(analysis.key.revision, rows.into(), lang);
        Shown {
            analysis,
            source,
            lines: Arc::new(lines),
        }
    }
}

/// The outline panel. `Render`, `Focusable`, `EventEmitter<OutlineEvent>`.
pub struct OutlineView {
    services: SourceServices,
    appearance: Entity<UiAppearance>,
    tree: Entity<Tree>,
    /// The shared selection the panel follows, as last received.
    selection: Option<Arc<SelectionSnapshot>>,
    /// The outline of the selection's document the panel shows; `None` before the first one
    /// was made.
    shown: Option<Shown>,
    /// The number of the last build started: a build that ends with another number (a later
    /// build started, or what it was made for is no longer followed) is dropped.
    builds: u64,
    collapsed: HashSet<LineId>,
    state: OutlineState,
    stale: bool,
    caret_row: Option<usize>,
    /// Whether the last paint drew the tree.
    drew_tree: bool,
    _subscriptions: Vec<Subscription>,
}

impl EventEmitter<OutlineEvent> for OutlineView {}

impl Focusable for OutlineView {
    /// The tree's focus handle.
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.tree.focus_handle(cx)
    }
}

impl Render for OutlineView {
    /// The state line or the stale label, and the tree when there are rows (9.7 item 2).
    /// Reads what the panel holds; builds nothing.
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let style = self.appearance.read(cx).snapshot();
        let metrics = style.metrics;
        let theme = style.theme;
        self.drew_tree = self.state == OutlineState::Rows;
        let stale_word = style.language.label("Stale", OUTLINE_STALE);
        let stale = self.stale.then(|| {
            match StatusLabel::new(
                stale_word,
                Icon::Refresh,
                StatusTone::Hint,
                self.appearance.clone(),
            ) {
                Ok(label) => label.into_any_element(),
                // Not reached: the label is a fixed word.
                Err(_) => div().child(stale_word).into_any_element(),
            }
        });
        let message = state_message(style.language, self.state).map(|message| {
            let line = div()
                .flex_shrink_0()
                .text_color(theme.color(Token::TextMuted));
            // `쓸 수 없음` is a state label: with its icon (`ux.md` 3).
            if self.state == OutlineState::NoAnalysis {
                match StatusLabel::new(
                    message,
                    Icon::Info,
                    StatusTone::Info,
                    self.appearance.clone(),
                ) {
                    Ok(label) => line.child(label),
                    // Not reached: the line is a fixed text.
                    Err(_) => line.child(message),
                }
            } else {
                line.child(hbs_ui::painted_text(message))
            }
        });
        div()
            .id("source-outline")
            .capture_key_down(cx.listener(|view, event: &gpui::KeyDownEvent, _, cx| {
                if event.keystroke.key == "enter"
                    && event.keystroke.modifiers == gpui::Modifiers::default()
                    && !event.is_held
                    && let Some(id) = view.tree.read(cx).selected()
                {
                    view.activate(&id, cx);
                    cx.stop_propagation();
                }
            }))
            .flex()
            .flex_col()
            .size_full()
            .min_h_0()
            .gap(px(metrics.space()))
            .p(px(metrics.padding()))
            .bg(theme.color(Token::PanelBackground))
            .text_color(theme.color(Token::Text))
            .font_family(FONT_FAMILY)
            .text_size(px(metrics.ui_font_size()))
            .when_some(stale, |panel, stale| {
                panel.child(div().flex_shrink_0().child(stale))
            })
            .when_some(message, |panel, message| panel.child(message))
            .when(self.drew_tree, |panel| {
                panel.child(div().flex_1().min_h_0().child(self.tree.clone()))
            })
    }
}

/// The line of a state in `lang`; `None` with rows. The `OUTLINE_*` constants are the Korean
/// halves.
fn state_message(lang: hbs_ui::UiLanguage, state: OutlineState) -> Option<&'static str> {
    match state {
        OutlineState::NoAnalysis => Some(lang.label(
            "Unavailable (Analysis is not connected)",
            OUTLINE_NO_ANALYSIS,
        )),
        OutlineState::NoDocument => Some(lang.label("No open document", OUTLINE_NO_DOCUMENT)),
        OutlineState::Pending => Some(lang.label("Searching", OUTLINE_PENDING)),
        OutlineState::Empty => Some(lang.label("No outline", OUTLINE_EMPTY)),
        OutlineState::Rows => None,
    }
}

impl OutlineView {
    /// The panel over `services`; its tree takes `tab_index`. Does not fail (plan G-7). With
    /// services without the analysis service it shows [`OUTLINE_NO_ANALYSIS`]
    /// (`hbs_view_source.md` 9.7).
    pub fn new(
        services: SourceServices,
        appearance: Entity<UiAppearance>,
        tab_index: isize,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        // The tree is drawn only with rows; its empty line is the panel's own words.
        let lang = appearance.read(cx).snapshot().language;
        let empty = lang.label("No outline", OUTLINE_EMPTY);
        let tree = cx.new(|cx| Tree::new(empty, appearance.clone(), tab_index, cx));
        // Events, not `observe` (OD-15).
        let mut subscriptions = vec![
            cx.subscribe(&tree, Self::tree_event),
            cx.subscribe(services.navigator(), Self::navigator_event),
            cx.subscribe(services.documents(), Self::document_event),
        ];
        if let Some(analysis) = services.analysis() {
            subscriptions.push(cx.subscribe(analysis, Self::analysis_event));
        }
        let selection = services.navigator().read(cx).selection();
        let mut panel = OutlineView {
            services,
            appearance,
            tree,
            selection: None,
            shown: None,
            builds: 0,
            collapsed: HashSet::new(),
            state: OutlineState::NoDocument,
            stale: false,
            caret_row: None,
            drew_tree: false,
            _subscriptions: subscriptions,
        };
        panel.follow(selection, cx);
        panel
    }

    /// The record of the panel's state and its last paint.
    pub fn frame(&self, cx: &App) -> OutlineFrame {
        let rows = match (&self.shown, self.state) {
            (Some(shown), OutlineState::Rows) => Arc::clone(&shown.source.rows),
            _ => Arc::from([]),
        };
        OutlineFrame {
            state: self.state,
            document: self.document(),
            message: state_message(self.appearance.read(cx).snapshot().language, self.state)
                .map(SharedString::from),
            stale: self.stale,
            rows,
            caret_row: self.caret_row,
            tree: self.drew_tree.then(|| self.tree.read(cx).frame()),
        }
    }

    /// The document the shared selection names.
    fn document(&self) -> Option<DocumentId> {
        self.selection.as_ref().map(|selection| selection.document)
    }

    fn navigator_event(
        &mut self,
        _: Entity<Navigator>,
        event: &NavigatorEvent,
        cx: &mut Context<Self>,
    ) {
        match event {
            NavigatorEvent::SelectionChanged(selection) => {
                self.follow(Some(Arc::clone(selection)), cx)
            }
            // The assembly opens and reveals (`hbstudio.md` 49.4).
            NavigatorEvent::Requested(_) => {}
        }
    }

    fn analysis_event(
        &mut self,
        _: Entity<Analysis>,
        event: &AnalysisEvent,
        cx: &mut Context<Self>,
    ) {
        let followed = self.document();
        match event {
            AnalysisEvent::Updated { id, analysis } if Some(*id) == followed => {
                // Until the build ends the panel shows what it showed (`낡음` when its text
                // layer is stale) or `찾는 중`.
                self.build(Arc::clone(analysis), cx);
                self.refresh(CaretRow::Keep, cx);
            }
            AnalysisEvent::Stale { id } if Some(*id) == followed => {
                self.refresh(CaretRow::Keep, cx)
            }
            AnalysisEvent::Updated { .. }
            | AnalysisEvent::Stale { .. }
            | AnalysisEvent::UnsavedInputs { .. }
            | AnalysisEvent::Completions(_)
            | AnalysisEvent::Form(_) => {}
        }
    }

    /// A closed document drops its analysis (the service keeps nothing of it); an opened one
    /// is looked at again.
    fn document_event(
        &mut self,
        _: Entity<Documents>,
        event: &DocumentEvent,
        cx: &mut Context<Self>,
    ) {
        let followed = self.document();
        match event {
            DocumentEvent::Closed { id } if Some(*id) == followed => {
                self.clear(cx);
                self.refresh(CaretRow::Reselect, cx);
            }
            DocumentEvent::Opened { id, .. } | DocumentEvent::Created { id, .. }
                if Some(*id) == followed =>
            {
                self.refresh(CaretRow::Keep, cx)
            }
            _ => {}
        }
    }

    fn tree_event(&mut self, _: Entity<Tree>, event: &TreeEvent, cx: &mut Context<Self>) {
        match event {
            TreeEvent::Activated { id } => self.activate(id, cx),
            TreeEvent::ToggleRequested { id, expand } => {
                if let Some(shown) = &self.shown
                    && let Some(row) = shown
                        .source
                        .position(id)
                        .and_then(|i| shown.source.rows.get(i))
                {
                    if *expand {
                        self.collapsed.remove(&row.line);
                    } else {
                        self.collapsed.insert(row.line);
                    }
                    self.build(shown.analysis.clone(), cx);
                }
            }
            TreeEvent::Selected { .. } => {}
        }
    }

    /// Follows `selection`: on another document, the analysis the service published of it.
    fn follow(&mut self, selection: Option<Arc<SelectionSnapshot>>, cx: &mut Context<Self>) {
        let document = selection.as_ref().map(|selection| selection.document);
        let moved = document != self.document() || self.selection.is_none();
        self.selection = selection;
        if moved {
            // The rows of another document are not this one's: cleared at once.
            self.clear(cx);
            let published = match (self.services.analysis(), document) {
                (Some(analysis), Some(id)) => analysis.read(cx).snapshot(id),
                _ => None,
            };
            if let Some(published) = published {
                self.build(published, cx);
            }
        }
        self.refresh(
            if moved {
                CaretRow::Reselect
            } else {
                CaretRow::Find
            },
            cx,
        );
    }

    /// Starts making the outline of `analysis` (9.7 items 3 and 4): the rows, their ids, the
    /// parents and the line table are made on the background executor, as many as the
    /// outline's entries, and only the finished outline is given to the tree. A build started
    /// later replaces this one.
    fn build(&mut self, analysis: Arc<DocumentAnalysis>, cx: &mut Context<Self>) {
        self.builds += 1;
        let number = self.builds;
        let lang = self.appearance.read(cx).snapshot().language;
        let document = self
            .services
            .documents()
            .read(cx)
            .snapshot(analysis.key.document);
        let collapsed = self.collapsed.clone();
        let building =
            cx.background_spawn(async move { Shown::new(analysis, lang, document, collapsed) });
        cx.spawn(async move |panel, cx| {
            let mut built = Some(building.await);
            // `update` fails when the panel was released; the outline is then released here.
            panel
                .update(cx, |panel, cx| {
                    if let Some(built) = built.take() {
                        panel.finish(number, built, cx);
                    }
                })
                .ok();
            if let Some(built) = built {
                cx.background_spawn(async move { drop(built) }).detach();
            }
        })
        .detach();
    }

    /// Gives the tree the outline of the build `number` when it is the last one started, and
    /// releases the outline it replaces off the foreground: the tree drops only its own copy
    /// of the handles (`hbs_ui.md` 46.18, "앞 원천의 메모리"). An earlier build is dropped (I3).
    fn finish(&mut self, number: u64, built: Shown, cx: &mut Context<Self>) {
        if number != self.builds {
            release(built, cx);
            return;
        }
        let given: Rc<dyn TreeSource> = Rc::new(built.source.clone());
        self.tree.update(cx, |tree, cx| tree.set_source(given, cx));
        if let Some(previous) = self.shown.replace(built) {
            release(previous, cx);
        }
        self.refresh(CaretRow::Reselect, cx);
    }

    /// Shows no outline at once (the selection moved to another document, or its document
    /// closed) and drops the builds that have not ended; what was shown is released off the
    /// foreground.
    fn clear(&mut self, cx: &mut Context<Self>) {
        self.collapsed.clear();
        self.builds += 1;
        if let Some(previous) = self.shown.take() {
            let given: Rc<dyn TreeSource> = Rc::new(OutlineSource::new_empty());
            self.tree.update(cx, |tree, cx| tree.set_source(given, cx));
            release(previous, cx);
        }
    }

    /// The state, the stale label and the caret's row (9.7 items 2 and 6). The caret's row is
    /// looked for only when the selection or the rows changed (`caret`).
    fn refresh(&mut self, caret: CaretRow, cx: &mut Context<Self>) {
        let document = self.document();
        let open =
            document.is_some_and(|id| self.services.documents().read(cx).snapshot(id).is_some());
        self.state = match (self.services.analysis(), &self.shown) {
            (None, _) => OutlineState::NoAnalysis,
            (Some(_), _) if !open => OutlineState::NoDocument,
            // No published analysis yet, or the first outline of this document is being made.
            (Some(_), None) => OutlineState::Pending,
            (Some(_), Some(shown)) if shown.analysis.outline.is_empty() => OutlineState::Empty,
            (Some(_), Some(_)) => OutlineState::Rows,
        };
        self.stale = match (self.services.analysis(), &self.shown, document) {
            (Some(service), Some(shown), Some(id))
                if matches!(self.state, OutlineState::Rows | OutlineState::Empty) =>
            {
                let now = service.read(cx).now(id);
                !text_current(&shown.analysis.key, now.as_ref())
            }
            _ => false,
        };
        let caret_row = match (&self.selection, &self.shown) {
            _ if self.state != OutlineState::Rows => None,
            _ if caret == CaretRow::Keep => self.caret_row,
            (Some(selection), Some(shown)) => caret_entry(selection, &shown.analysis, &shown.lines),
            _ => None,
        };
        let caret_row = caret_row.and_then(|entry| {
            self.shown
                .as_ref()?
                .source
                .rows
                .partition_point(|r| r.entry <= entry)
                .checked_sub(1)
        });
        let caret_row = if caret == CaretRow::Keep {
            self.caret_row
        } else {
            caret_row
        };
        let changed = caret_row != self.caret_row;
        self.caret_row = caret_row;
        if changed || caret == CaretRow::Reselect {
            self.select_caret_row(cx);
        }
        cx.notify();
    }

    /// Selects the caret's row in the tree, so that it is drawn marked.
    fn select_caret_row(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self
            .caret_row
            .and_then(|row| self.shown.as_ref()?.source.id(row).cloned())
        else {
            return;
        };
        let selected = self.tree.update(cx, |tree, cx| tree.select(&id, cx));
        if let Err(error) = selected {
            let lang = self.appearance.read(cx).snapshot().language;
            cx.emit(OutlineEvent::Refused(error.message_in(lang).into()));
        }
    }

    /// An activated row: a request to go to its line (9.7 item 5). The panel opens nothing.
    fn activate(&mut self, id: &SharedString, cx: &mut Context<Self>) {
        let Some(source) = self.shown.as_ref().map(|shown| &shown.source) else {
            return;
        };
        // A row of an older source has no position in this one.
        let Some(line) = source
            .position(id)
            .and_then(|index| source.rows.get(index))
            .map(|row| row.line)
        else {
            return;
        };
        let Some(path) = self
            .document()
            .and_then(|document| self.services.documents().read(cx).snapshot(document))
            .map(|snapshot| Arc::clone(&snapshot.path))
        else {
            return;
        };
        let request = NavRequest {
            path,
            target: NavTarget::Line(line),
        };
        self.services
            .navigator()
            .update(cx, |navigator, cx| navigator.go_to(request, cx));
    }
}

impl OutlineSource {
    /// A source without rows.
    fn new_empty() -> OutlineSource {
        OutlineSource {
            prefix: Arc::from(""),
            rows: Arc::from([]),
            ids: Arc::from([]),
            parents: Arc::from([]),
            lang: Default::default(),
        }
    }
}

/// Drops `value` on the background executor, so that freeing what it holds last (the rows of
/// an outline, its tables, the analysis) costs the foreground nothing.
fn release<T: Send + 'static>(value: T, cx: &mut Context<OutlineView>) {
    cx.background_spawn(async move { drop(value) }).detach();
}

/// What a refresh of the panel does with the caret's row.
#[derive(Clone, Copy, PartialEq, Eq)]
enum CaretRow {
    /// Neither the selection nor the rows changed: the row stays.
    Keep,
    /// The selection changed: the row is looked for again.
    Find,
    /// The rows changed: the row is looked for and selected in the new source.
    Reselect,
}

/// The entry that holds the caret of `selection` (9.7 item 6): measured in the analysis'
/// revision, the last entry whose range starts at or before the caret, by a binary search
/// over the entries' ranges; measured in another revision (or without a range), the first
/// entry of the selection's line, if one is.
fn caret_entry(
    selection: &SelectionSnapshot,
    analysis: &DocumentAnalysis,
    lines: &HashMap<LineId, usize>,
) -> Option<usize> {
    if selection.document != analysis.key.document {
        return None;
    }
    match selection.range {
        Some(range) if selection.revision == analysis.key.revision => analysis
            .outline
            .partition_point(|entry| entry.range.start <= range.start)
            .checked_sub(1),
        _ => lines.get(&selection.line).copied(),
    }
}
