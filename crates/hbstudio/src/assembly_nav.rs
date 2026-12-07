//! The navigation of package UXR-NAV (contract change UXR-C2, ADR 0071 decision 3; `ux.md` 4.9;
//! `hbstudio.md` 49.30): 선언으로 가기 with the declared candidates, 쓰는 곳 찾기 and 프로젝트에서
//! 찾기 in the 「찾기」 panel, 줄로 가기, 테스트로 가기 and the location history (뒤로, 앞으로).
//!
//! Every way follows what is declared: the declaration is the binding's answer
//! (`Analysis::declaration`), the candidates are the declared names in their order, and nothing
//! is chosen for the person. A place a text does not have is not cut to a nearer one.

use std::path::Path;
use std::sync::Arc;

use gpui::{App, AppContext, Context, SharedString, Window};
use hbs_shell::{
    Availability, CommandContext, FinderEvent, FinderId, FinderItem, FinderPosition, FinderQuery,
    FinderSpec, OneLine,
};
use hbs_text::{ByteRange, LineId, Revision, TextDocument};
use hbs_ui::{UiLanguage, UiPhrase};
use hbs_view_explorer::{SearchTarget, SearchView, SearchViewEvent};
use hbs_workspace::{
    Declaration, DeclarationAnswer, DeclarationPlace, DeclarationRequest, DeclaredCandidate,
    DocumentId, FileIndex, FileKind, NavRequest, NavTarget, PlaceMissing, ProjectState,
};

use super::{Assembly, Models, register::Fixed, register::WindowParts, tabs::TabViews};
use crate::NoticeLevel;
use crate::next_action::NextAction;
use crate::notices::NoticeError;

/// `찾기: 찾기 보기`: shows the 「찾기」 panel. No default key (`hbs_keymap.md` 12.5).
pub(super) const SHOW_SEARCH: &str = "hbstudio.show.search";
/// `편집기: 선언으로 가기` (`F12`).
pub(super) const GO_TO_DECLARATION: &str = "hbstudio.editor.go_to_declaration";
/// `편집기: 쓰는 곳 찾기` (`Shift+Alt+F12`).
pub(super) const FIND_REFERENCES: &str = "hbstudio.editor.find_references";
/// `프로젝트: 프로젝트에서 찾기` (`Ctrl+Shift+F`).
pub(super) const PROJECT_FIND: &str = "hbstudio.project.find";
/// `편집기: 줄로 가기` (`Ctrl+G`).
pub(super) const GO_TO_LINE: &str = hbs_shell::EDITOR_GO_TO_LINE;
/// `프로젝트: 테스트로 가기` (`Ctrl+T`).
pub(super) const GO_TO_TEST: &str = "hbstudio.project.go_to_test";
/// `보기: 뒤로` (`Alt+Left`).
pub(super) const VIEW_BACK: &str = "hbstudio.view.back";
/// `보기: 앞으로` (`Alt+Right`).
pub(super) const VIEW_FORWARD: &str = "hbstudio.view.forward";

/// The 「찾기」 panel (`ux.md` 1, 4.9): first in the bottom region.
pub(crate) const PANEL_SEARCH: &str = "hbstudio.panel.search";

/// The most places the location history keeps each way ([출발점], package UXR-NAV); past it
/// the oldest goes (`ux.md` 4.9 「위치 이력」).
pub const LOCATION_HISTORY_MAX: usize = 100;

/// The commands of this file as `(id, title in both languages)` (`hbs_keymap.md` 12.5).
pub(super) const COMMANDS: [(&str, UiPhrase); 8] = [
    (
        SHOW_SEARCH,
        UiPhrase::new("Search: Show search", "찾기: 찾기 보기"),
    ),
    (
        GO_TO_DECLARATION,
        UiPhrase::new("Editor: Go to declaration", "편집기: 선언으로 가기"),
    ),
    (
        FIND_REFERENCES,
        UiPhrase::new("Editor: Find references", "편집기: 쓰는 곳 찾기"),
    ),
    (
        PROJECT_FIND,
        UiPhrase::new("Project: Find in project", "프로젝트: 프로젝트에서 찾기"),
    ),
    (
        GO_TO_LINE,
        UiPhrase::new("Editor: Go to line", "편집기: 줄로 가기"),
    ),
    (
        GO_TO_TEST,
        UiPhrase::new("Project: Go to test", "프로젝트: 테스트로 가기"),
    ),
    (VIEW_BACK, UiPhrase::new("View: Go back", "보기: 뒤로")),
    (
        VIEW_FORWARD,
        UiPhrase::new("View: Go forward", "보기: 앞으로"),
    ),
];

/// The finders of this file (their ids are no command's).
const LINE_FINDER: &str = "hbstudio.finder.go_to_line";
const TEST_FINDER: &str = "hbstudio.finder.go_to_test";
const DECLARED_FINDER: &str = "hbstudio.finder.declared";
/// The finder of the quick fix `선언된 이름에서 고르기…` (package UXR-FIN).
const DECLARED_FIX_FINDER: &str = "hbstudio.finder.declared_fix";

fn finder_id(text: &'static str) -> Option<FinderId> {
    FinderId::new(text)
}

/// A file of the test finder and where in it.
type TestPlace = (Arc<Path>, NavTarget);

/// The caret of the active test file: its document, path, revision, text and offset.
type ScriptCaret = (DocumentId, Arc<Path>, Revision, Arc<TextDocument>, usize);

/// One place of the location history: the file, the document and line when it was open, the
/// line and column from 1 then.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct HistoryPlace {
    pub(super) path: Arc<Path>,
    pub(super) document: Option<(DocumentId, LineId)>,
    pub(super) line: u32,
    pub(super) column: u32,
}

/// What the navigation holds between a request and its answer, and the location history.
#[derive(Default)]
pub(super) struct NavState {
    /// The declaration asked last: its request, document, revision and caret. A newer request
    /// and a moved caret drop its answer.
    declaration: Option<(DeclarationRequest, DocumentId, Revision, usize)>,
    /// The candidates of the finder of an unknown name, by index.
    candidates: Option<Arc<[DeclaredCandidate]>>,
    /// The declaration asked for the quick fix `선언된 이름에서 고르기…`: its request, the
    /// document, the revision and the name's bytes.
    fix: Option<(DeclarationRequest, DocumentId, Revision, ByteRange)>,
    /// The candidates the fix's finder shows, with the document, revision and bytes they
    /// replace.
    fix_choice: Option<(DocumentId, Revision, ByteRange, Arc<[DeclaredCandidate]>)>,
    /// The document the line finder is for.
    line_document: Option<DocumentId>,
    /// The tests and groups of the test finder, by index: the file and where in it.
    tests: Option<Arc<[TestPlace]>>,
    /// The test finder is shown and waits for its list.
    tests_shown: bool,
    pub(super) back: Vec<HistoryPlace>,
    pub(super) forward: Vec<HistoryPlace>,
    /// The folder the history is of: another folder empties it.
    root: Option<Arc<Path>>,
}

/// `선언된 이름에서 고르기…: 쓸 수 없음({reason})`: the notice of the quick fix that cannot list
/// names (package UXR-FIN).
fn fix_unavailable_in(lang: UiLanguage, reason: &str) -> String {
    hbs_ui::ui_format!(
        lang,
        "{}: Unavailable ({reason})",
        "{}: 쓸 수 없음({reason})",
        hbs_view_source::CHOOSE_DECLARED.text(lang)
    )
}

/// The reason of a refusal of this file, `쓸 수 없음(…)` around it, as a one-line text.
fn refused(english: &'static str, korean: &'static str, fixed: &Fixed) -> Availability {
    Availability::Unavailable(
        OneLine::bilingual(english, korean).unwrap_or_else(|| fixed.pending.clone()),
    )
}

/// The active tab's source view document when it is a `.hbt` test file's source.
fn active_script(
    context: &CommandContext,
    models: &Models,
    parts: &WindowParts,
    cx: &App,
) -> Option<(DocumentId, Arc<Path>)> {
    let tab = context.active_tab.as_ref()?;
    if !matches!(parts.tab_kind(tab), Some(TabViews::Script)) {
        return None;
    }
    let id = parts
        .documents
        .borrow()
        .get(tab)?
        .source
        .read(cx)
        .document();
    let path = models.documents.read(cx).snapshot(id)?.path.clone();
    (hbs_workspace::kind_of(&path) == FileKind::Test).then_some((id, path))
}

/// The active tab's source view document, whatever its kind of text.
fn active_source(context: &CommandContext, parts: &WindowParts, cx: &App) -> Option<DocumentId> {
    let tab = context.active_tab.as_ref()?;
    match parts.tab_kind(tab) {
        Some(TabViews::Script | TabViews::Toml) => {}
        _ => return None,
    }
    Some(
        parts
            .documents
            .borrow()
            .get(tab)?
            .source
            .read(cx)
            .document(),
    )
}

/// Whether a command of this file can run now; `None` for another id.
pub(super) fn availability(
    id: &str,
    context: &CommandContext,
    models: &Models,
    fixed: &Fixed,
    parts: &WindowParts,
    cx: &App,
) -> Option<Availability> {
    let no_tab = || Availability::Unavailable(fixed.no_document_tab.clone());
    let no_view = || Availability::Unavailable(fixed.no_such_view.clone());
    let source_tab = |script: bool| -> Availability {
        if context.active_tab.is_none() {
            return no_tab();
        }
        let found = if script {
            active_script(context, models, parts, cx).is_some()
        } else {
            active_source(context, parts, cx).is_some()
        };
        if found {
            Availability::Available
        } else {
            no_view()
        }
    };
    let folder = || match &*models.project.read(cx).state() {
        ProjectState::NoFolder => Availability::Unavailable(fixed.no_folder.clone()),
        ProjectState::Scanning { .. } => {
            refused("folder is being scanned", "폴더를 훑는 중", fixed)
        }
        ProjectState::Failed { .. } => Availability::Unavailable(fixed.unreadable.clone()),
        ProjectState::Ready(_) => Availability::Available,
    };
    Some(match id {
        SHOW_SEARCH => match models.analysis() {
            Some(_) => Availability::Available,
            None => Availability::Unavailable(fixed.no_packs.clone()),
        },
        GO_TO_DECLARATION | FIND_REFERENCES => match models.analysis() {
            None => Availability::Unavailable(fixed.no_packs.clone()),
            Some(_) => {
                let tab = source_tab(true);
                if id == FIND_REFERENCES && tab == Availability::Available {
                    folder()
                } else {
                    tab
                }
            }
        },
        PROJECT_FIND => match models.analysis() {
            None => Availability::Unavailable(fixed.no_packs.clone()),
            Some(_) => folder(),
        },
        GO_TO_LINE => source_tab(false),
        GO_TO_TEST => folder(),
        VIEW_BACK => {
            if parts.history_back.get() == 0 {
                refused("no place to go back to", "돌아갈 자리 없음", fixed)
            } else {
                Availability::Available
            }
        }
        VIEW_FORWARD => {
            if parts.history_forward.get() == 0 {
                refused("no place to go forward to", "앞으로 갈 자리 없음", fixed)
            } else {
                Availability::Available
            }
        }
        _ => return None,
    })
}

/// The title of a command of this file in `lang`.
fn title_in(id: &str, lang: UiLanguage) -> &'static str {
    COMMANDS
        .iter()
        .find(|(command, _)| *command == id)
        .map_or("", |(_, title)| title.text(lang))
}

/// `{title}: 쓸 수 없음({reason})` in `lang`.
fn unavailable_in(id: &str, lang: UiLanguage, reason: &str) -> String {
    format!(
        "{}: {}",
        title_in(id, lang),
        hbs_schema::language::unavailable(crate::text::model_language(lang), reason)
    )
}

/// The reason a found declaration has no place, in `lang`.
fn missing_reason(why: &PlaceMissing, lang: UiLanguage) -> &'static str {
    match why {
        PlaceMissing::NoPath => lang.label("the declaring file is not known", "선언한 파일을 모름"),
        PlaceMissing::NotInProfile => lang.label(
            "the declaring line was not found in the DUT profile's files",
            "DUT 프로필의 파일에서 선언한 줄을 찾지 못함",
        ),
    }
}

/// The scalars of each line of `text`, for the line finder.
fn line_scalars(text: &TextDocument) -> Arc<[u32]> {
    let whole = text.as_str();
    text.lines()
        .iter()
        .map(|line| {
            whole
                .get(line.content.start..line.content.end)
                .map_or(0, |content| {
                    u32::try_from(content.chars().count()).unwrap_or(u32::MAX)
                })
        })
        .collect()
}

/// The line (from 1) and column (from 1, in scalars) of `offset` in `text`, and its line's id.
fn place_of(text: &TextDocument, offset: usize) -> Option<(LineId, u32, u32)> {
    let lines = text.lines();
    let index = lines
        .partition_point(|line| line.content.start <= offset)
        .checked_sub(1)?;
    let line = lines.get(index)?;
    let before = text
        .as_str()
        .get(line.content.start..offset.min(line.content.end))?;
    Some((
        line.id,
        u32::try_from(index + 1).ok()?,
        u32::try_from(before.chars().count() + 1).ok()?,
    ))
}

/// The relative path of `path` under the project's root, `/` between its parts; the path
/// itself outside it.
fn relative_of(root: Option<&Path>, path: &Path) -> String {
    let inside = root.and_then(|root| path.strip_prefix(root).ok());
    match inside {
        Some(inside) => inside
            .components()
            .map(|part| part.as_os_str().to_string_lossy().into_owned())
            .collect::<Vec<_>>()
            .join("/"),
        None => path.display().to_string(),
    }
}

/// The one-line text `make` writes in each language.
fn both(make: impl Fn(UiLanguage) -> String) -> Option<OneLine> {
    let [english, korean] = [UiLanguage::English, UiLanguage::Korean].map(make);
    OneLine::bilingual_shared(english.into(), korean.into())
}

fn line_of(text: String) -> Option<OneLine> {
    OneLine::new(text.clone()).or_else(|| OneLine::new(crate::status::one_line(&text)))
}

impl Assembly {
    /// Runs a command of this file; `false` for another id. The shell asked its availability
    /// right before.
    pub(super) fn nav_command(
        &mut self,
        id: &str,
        context: &CommandContext,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        match id {
            SHOW_SEARCH => self.show_search(true, window, cx),
            GO_TO_DECLARATION => self.go_to_declaration(context, cx),
            FIND_REFERENCES => self.find_references(context, window, cx),
            PROJECT_FIND => self.project_find(context, window, cx),
            GO_TO_LINE => self.go_to_line(context, window, cx),
            GO_TO_TEST => self.go_to_test(window, cx),
            // After the window's update: the place is shown in the main window.
            VIEW_BACK | VIEW_FORWARD => {
                let forward = id == VIEW_FORWARD;
                let weak = cx.weak_entity();
                cx.defer(move |cx| {
                    // The assembly was released: there is nowhere to go.
                    let _ = weak.update(cx, |this, cx| this.step_history(forward, cx));
                });
            }
            _ => return false,
        }
        true
    }

    /// Shows the 「찾기」 panel; with `focus`, the focus goes to it.
    fn show_search(&mut self, focus: bool, window: &mut Window, cx: &mut Context<Self>) {
        let Some(shell) = self.shell.clone() else {
            return;
        };
        let shown = shell.update(cx, |shell, cx| {
            shell.activate_panel(PANEL_SEARCH, focus, window, cx)
        });
        if let Err(error) = shown {
            self.translated_notice(
                NoticeLevel::Warning,
                |lang| {
                    crate::text::command_failed_text(
                        title_in(SHOW_SEARCH, lang),
                        &error.text_in(lang),
                    )
                },
                cx,
            );
        }
    }

    pub(super) fn search_view(&self) -> Option<gpui::Entity<SearchView>> {
        self.parts.search.borrow().clone()
    }

    /// The caret of the active test file: its document, revision, text and offset.
    fn caret_of_script(&self, context: &CommandContext, cx: &App) -> Option<ScriptCaret> {
        let (id, path) = active_script(context, &self.models, &self.parts, cx)?;
        let view = self.tabs.get(&id)?.view.read(cx).frame(cx);
        let revision = view.revision()?;
        let text = Arc::clone(view.text()?);
        Some((id, path, revision, text, view.selection().head))
    }

    /// `편집기: 선언으로 가기` (`ux.md` 4.9): asks the analysis for the declaration of the name at
    /// the caret; the answer goes on in [`Assembly::declaration_answered`].
    fn go_to_declaration(&mut self, context: &CommandContext, cx: &mut Context<Self>) {
        let Some((id, _, revision, _, offset)) = self.caret_of_script(context, cx) else {
            return;
        };
        let Some(analysis) = self.models.analysis().cloned() else {
            return;
        };
        match analysis.update(cx, |analysis, cx| {
            analysis.declaration(id, revision, offset, cx)
        }) {
            Ok(request) => self.nav.declaration = Some((request, id, revision, offset)),
            Err(error) => {
                self.nav.declaration = None;
                let reason = |lang: UiLanguage| match &error {
                    hbs_workspace::AnalysisError::Unavailable(reason) => {
                        hbs_workspace::layer_reason_text_in(
                            reason,
                            crate::text::model_language(lang),
                        )
                    }
                    _ => lang.label("text changed", "글이 바뀜").to_owned(),
                };
                self.translated_notice(
                    NoticeLevel::Warning,
                    |lang| unavailable_in(GO_TO_DECLARATION, lang, &reason(lang)),
                    cx,
                );
            }
        }
    }

    /// The quick fix `선언된 이름에서 고르기…` of an unresolved name (`ux.md` 4.9 「빠른 수정」,
    /// package UXR-FIN): asks the analysis for the declaration at the name, whose answer lists
    /// the declared names of its kind ([`Assembly::declaration_answered`]).
    pub(super) fn choose_declared(
        &mut self,
        id: DocumentId,
        chosen: &hbs_view_source::ChooseDeclaredName,
        cx: &mut Context<Self>,
    ) {
        let Some(analysis) = self.models.analysis().cloned() else {
            return;
        };
        let (revision, range) = (chosen.revision, chosen.range);
        match analysis.update(cx, |analysis, cx| {
            analysis.declaration(id, revision, range.start, cx)
        }) {
            Ok(request) => self.nav.fix = Some((request, id, revision, range)),
            Err(error) => {
                self.nav.fix = None;
                let reason = |lang: UiLanguage| match &error {
                    hbs_workspace::AnalysisError::Unavailable(reason) => {
                        hbs_workspace::layer_reason_text_in(
                            reason,
                            crate::text::model_language(lang),
                        )
                    }
                    _ => lang.label("text changed", "글이 바뀜").to_owned(),
                };
                self.translated_notice(
                    NoticeLevel::Warning,
                    |lang| fix_unavailable_in(lang, &reason(lang)),
                    cx,
                );
            }
        }
    }

    /// The answer of the quick fix's request: the declared names of the name's kind in a
    /// finder, or why there is none to choose. `false` when `answer` is not the fix's.
    fn fix_answered(&mut self, answer: &DeclarationAnswer, cx: &mut Context<Self>) -> bool {
        let Some((request, id, revision, range)) = self.nav.fix else {
            return false;
        };
        if request != answer.request {
            return false;
        }
        self.nav.fix = None;
        match &answer.declaration {
            Declaration::Unknown {
                name, candidates, ..
            } if !candidates.is_empty() => {
                self.nav.fix_choice = Some((id, revision, range, Arc::clone(candidates)));
                self.show_candidates_in(DECLARED_FIX_FINDER, name, candidates, cx);
            }
            _ => self.translated_notice(
                NoticeLevel::Warning,
                |lang| {
                    fix_unavailable_in(
                        lang,
                        lang.label("no declared name to choose", "고를 선언된 이름 없음"),
                    )
                },
                cx,
            ),
        }
        true
    }

    /// The analysis answered a declaration request (`ux.md` 4.9): the answer of the last
    /// request, for a caret that did not move, goes to its place, shows the candidates of an
    /// unknown name, or says why there is nowhere to go.
    pub(super) fn declaration_answered(
        &mut self,
        answer: &DeclarationAnswer,
        cx: &mut Context<Self>,
    ) {
        if self.fix_answered(answer, cx) {
            return;
        }
        let Some((request, id, revision, offset)) = self.nav.declaration else {
            return;
        };
        if request != answer.request {
            return;
        }
        self.nav.declaration = None;
        // The caret moved or the text changed since: the answer is of another place.
        let now = self.tabs.get(&id).map(|tab| tab.view.read(cx).frame(cx));
        let moved = now.is_none_or(|frame| {
            frame.revision() != Some(revision) || frame.selection().head != offset
        });
        if moved {
            return;
        }
        match &answer.declaration {
            Declaration::Found { place, .. } => self.go_to_place(place, cx),
            Declaration::Missing { why, .. } => {
                let why = why.clone();
                self.translated_notice(
                    NoticeLevel::Warning,
                    |lang| unavailable_in(GO_TO_DECLARATION, lang, missing_reason(&why, lang)),
                    cx,
                );
            }
            Declaration::NoDeclaration => self.translated_notice(
                NoticeLevel::Warning,
                |lang| {
                    unavailable_in(
                        GO_TO_DECLARATION,
                        lang,
                        lang.label(
                            "this name has no declaration to go to",
                            "이 이름에는 가는 선언이 없음",
                        ),
                    )
                },
                cx,
            ),
            Declaration::NeedsProfile { .. } => self.acting_notice(
                NoticeLevel::Warning,
                |lang| {
                    unavailable_in(
                        GO_TO_DECLARATION,
                        lang,
                        lang.label("no DUT profile selected", "DUT 프로필을 고르지 않음"),
                    )
                },
                Some(NextAction::PickDutProfile),
                cx,
            ),
            Declaration::Unavailable(reason) => {
                let reason = reason.clone();
                self.translated_notice(
                    NoticeLevel::Warning,
                    |lang| {
                        unavailable_in(
                            GO_TO_DECLARATION,
                            lang,
                            &hbs_workspace::layer_reason_text_in(
                                &reason,
                                crate::text::model_language(lang),
                            ),
                        )
                    },
                    cx,
                );
            }
            Declaration::Unknown {
                name, candidates, ..
            } => {
                if candidates.is_empty() {
                    let name = Arc::clone(name);
                    self.translated_notice(
                        NoticeLevel::Warning,
                        |lang| {
                            hbs_ui::ui_format!(
                                lang,
                                "Go to declaration: Unknown · {name}",
                                "선언으로 가기: 알 수 없음 · {name}"
                            )
                        },
                        cx,
                    );
                } else {
                    self.show_candidates(name, candidates, cx);
                }
            }
        }
    }

    /// Goes to a line of a file as read: opens or activates the file and finds the line in
    /// its open document (`Navigator::request_line`). The place before goes to the history.
    fn go_to_place(&mut self, place: &DeclarationPlace, cx: &mut Context<Self>) {
        let (path, text, line) = (Arc::clone(&place.path), Arc::clone(&place.text), place.line);
        self.models.navigator.update(cx, |navigator, cx| {
            navigator.request_line(path, text, line, cx);
        });
    }

    /// The candidates of an unknown name in a finder (`ux.md` 4.9 「후보 목록」): its head is
    /// `알 수 없음 · {이름}`, its rows the declared names in their order with their files, the
    /// query empty; nothing is chosen for the person.
    fn show_candidates(
        &mut self,
        name: &Arc<str>,
        candidates: &Arc<[DeclaredCandidate]>,
        cx: &mut Context<Self>,
    ) {
        self.nav.candidates = Some(Arc::clone(candidates));
        self.show_candidates_in(DECLARED_FINDER, name, candidates, cx);
    }

    /// The finder `finder` of the candidates of an unknown name: the rows of
    /// [`Assembly::show_candidates`].
    fn show_candidates_in(
        &mut self,
        finder: &'static str,
        name: &Arc<str>,
        candidates: &Arc<[DeclaredCandidate]>,
        cx: &mut Context<Self>,
    ) {
        let root = self.project_root(cx);
        let items: Arc<[FinderItem]> = candidates
            .iter()
            .enumerate()
            .filter_map(|(index, candidate)| {
                let detail = match &candidate.place {
                    Ok(place) => line_of(relative_of(root.as_deref(), &place.path)),
                    Err(why) => {
                        let [english, korean] = [UiLanguage::English, UiLanguage::Korean]
                            .map(|lang| missing_reason(why, lang));
                        OneLine::bilingual(english, korean)
                    }
                };
                Some(FinderItem {
                    id: index.to_string().into(),
                    label: line_of(candidate.name.to_string())?,
                    detail,
                })
            })
            .collect();
        let head =
            |lang: UiLanguage| hbs_ui::ui_format!(lang, "Unknown · {name}", "알 수 없음 · {name}");
        let (Some(id), Some(placeholder), Some(empty)) = (
            finder_id(finder),
            both(head),
            OneLine::bilingual("No matching name", "일치하는 이름 없음"),
        ) else {
            return;
        };
        let spec = FinderSpec {
            id,
            placeholder,
            empty,
            items,
            pending: false,
            incomplete: None,
        };
        self.open_nav_finder(spec, FinderQuery::Names, GO_TO_DECLARATION, cx);
    }

    /// Opens a finder of this file in the main window, after the current update.
    fn open_nav_finder(
        &mut self,
        spec: FinderSpec,
        query: FinderQuery,
        command: &'static str,
        cx: &mut Context<Self>,
    ) {
        let Some(handle) = self.main_window else {
            return;
        };
        let weak = cx.weak_entity();
        cx.defer(move |cx| {
            let _ = handle.update(cx, |_, window, cx| {
                let _ = weak.update(cx, |this, cx| {
                    let Some(shell) = this.shell.clone() else {
                        return;
                    };
                    let opened = shell.update(cx, |shell, cx| {
                        shell.open_finder_with(spec, query, window, cx)
                    });
                    if let Err(error) = opened {
                        this.translated_notice(
                            NoticeLevel::Warning,
                            |lang| {
                                crate::text::command_failed_text(
                                    title_in(command, lang),
                                    &error.text_in(lang),
                                )
                            },
                            cx,
                        );
                    }
                });
            });
        });
    }

    /// `편집기: 쓰는 곳 찾기` (`ux.md` 4.9): the project search of the uses of the name at the
    /// caret, shown in the 「찾기」 panel; the focus stays.
    fn find_references(
        &mut self,
        context: &CommandContext,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some((_, path, _, text, offset)) = self.caret_of_script(context, cx) else {
            return;
        };
        let Some(search) = self.models.analysis().map(|a| a.read(cx).project_search()) else {
            return;
        };
        // A refusal is the search's phase: the panel shows it.
        let _ = search.update(cx, |search, cx| {
            search.find_references(path, text, offset, cx)
        });
        self.show_search(false, window, cx);
    }

    /// `프로젝트: 프로젝트에서 찾기` (`ux.md` 4.9): the panel with the focus in its query field;
    /// a selection of one line in the editor goes into the field.
    fn project_find(
        &mut self,
        context: &CommandContext,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let selected = active_source(context, &self.parts, cx).and_then(|id| {
            let frame = self.tabs.get(&id)?.view.read(cx).frame(cx);
            let range = frame.selection().range();
            let text = frame.text()?.as_str().get(range)?.to_owned();
            (!text.is_empty() && !text.contains(['\n', '\r'])).then_some(text)
        });
        self.show_search(false, window, cx);
        let Some(view) = self.search_view() else {
            return;
        };
        if let Some(text) = selected {
            view.update(cx, |view, cx| view.set_query(&text, window, cx));
        }
        let focus = view.read(cx).query_focus(cx);
        window.focus(&focus, cx);
    }

    /// A line the 「찾기」 panel chose (`ux.md` 4.9): that line of that file, and the notice
    /// `찾은 뒤에 바뀐 줄` when its text is no longer the one found. Never another line.
    pub(super) fn search_event(&mut self, event: &SearchViewEvent, cx: &mut Context<Self>) {
        match event {
            SearchViewEvent::Go(SearchTarget { path, line, text }) => {
                let request = NavRequest {
                    path: Arc::clone(path),
                    target: NavTarget::Position {
                        line: *line,
                        column: None,
                        expect: Some(Arc::clone(text)),
                    },
                };
                self.models
                    .navigator
                    .update(cx, |navigator, cx| navigator.go_to(request, cx));
            }
            SearchViewEvent::QueryRejected(error) => {
                let error = *error;
                self.translated_notice(NoticeLevel::Warning, |lang| error.message_in(lang), cx);
            }
            SearchViewEvent::RenderFailed(text) => {
                self.notice(NoticeLevel::Error, text.clone(), cx)
            }
        }
    }

    /// `편집기: 줄로 가기` (`ux.md` 4.9): the line finder over the active document's lines,
    /// counted on the background executor; its placeholder says where the caret is.
    fn go_to_line(&mut self, context: &CommandContext, _: &mut Window, cx: &mut Context<Self>) {
        let Some(id) = active_source(context, &self.parts, cx) else {
            return;
        };
        let Some(frame) = self.tabs.get(&id).map(|tab| tab.view.read(cx).frame(cx)) else {
            return;
        };
        let Some(text) = frame.text().cloned() else {
            return;
        };
        let head = frame.selection().head;
        self.nav.line_document = Some(id);
        let work = cx.background_spawn(async move {
            let place = place_of(&text, head);
            (line_scalars(&text), place)
        });
        cx.spawn(async move |this, cx| {
            let (lines, place) = work.await;
            // The assembly was released: nobody is left to go anywhere.
            let _ = this.update(cx, |this, cx| this.open_line_finder(id, lines, place, cx));
        })
        .detach();
    }

    fn open_line_finder(
        &mut self,
        id: DocumentId,
        lines: Arc<[u32]>,
        place: Option<(LineId, u32, u32)>,
        cx: &mut Context<Self>,
    ) {
        if self.nav.line_document != Some(id) {
            return;
        }
        let total = lines.len();
        let (line, column) = place.map_or((1, 1), |(_, line, column)| (line, column));
        let placeholder = |lang: UiLanguage| {
            hbs_ui::ui_format!(
                lang,
                "Line {line}, column {column} · Lines: {total}",
                "{line}줄, {column}칸 · 전체 {total}줄"
            )
        };
        let (Some(finder), Some(placeholder), Some(empty)) = (
            finder_id(LINE_FINDER),
            both(placeholder),
            OneLine::bilingual(
                "Type a line, or line:column",
                "줄 번호, 또는 줄:칸을 적으세요",
            ),
        ) else {
            return;
        };
        let spec = FinderSpec {
            id: finder,
            placeholder,
            empty,
            items: Arc::from([]),
            pending: false,
            incomplete: None,
        };
        self.open_nav_finder(spec, FinderQuery::Lines(lines), GO_TO_LINE, cx);
    }

    /// `프로젝트: 테스트로 가기` (`ux.md` 4.9): a finder over the tests and groups the explorer's
    /// index names, built on the background executor.
    fn go_to_test(&mut self, _: &mut Window, cx: &mut Context<Self>) {
        let ProjectState::Ready(snapshot) = &*self.models.project.read(cx).state() else {
            return;
        };
        let snapshot = Arc::clone(snapshot);
        let unsaved: Vec<u32> = snapshot.unsaved().to_vec();
        let (Some(id), Some(placeholder), Some(empty)) = (
            finder_id(TEST_FINDER),
            OneLine::bilingual("Go to test", "테스트로 가기"),
            OneLine::bilingual("No matching test", "일치하는 테스트 없음"),
        ) else {
            return;
        };
        self.nav.tests = None;
        self.nav.tests_shown = true;
        let spec = FinderSpec {
            id: id.clone(),
            placeholder,
            empty,
            items: Arc::from([]),
            pending: true,
            incomplete: None,
        };
        self.open_nav_finder(spec, FinderQuery::Names, GO_TO_TEST, cx);
        let lang = self.parts.look().language;
        let work = cx.background_spawn(async move { test_items(&snapshot, &unsaved, lang) });
        cx.spawn(async move |this, cx| {
            let (items, places, truncated) = work.await;
            let _ = this.update(cx, |this, cx| {
                if !this.nav.tests_shown {
                    return;
                }
                this.nav.tests = Some(places);
                let incomplete = truncated.then(|| this.fixed.truncated.clone());
                let Some(shell) = this.shell.clone() else {
                    return;
                };
                let given = shell.update(cx, |shell, cx| {
                    shell.set_finder_items(&id, items, false, incomplete, cx)
                });
                if given.is_err() {
                    this.nav.tests_shown = false;
                }
            });
        })
        .detach();
    }

    /// A finder of this file answered; `false` for another finder.
    pub(super) fn nav_finder_event(&mut self, event: &FinderEvent, cx: &mut Context<Self>) -> bool {
        let (finder, item, at) = match event {
            FinderEvent::Confirmed { finder, item } => (finder, Some(item), None),
            FinderEvent::ConfirmedAt { finder, item, at } => (finder, Some(item), Some(*at)),
            FinderEvent::Dismissed { finder } => (finder, None, None),
        };
        match finder.as_str() {
            // The quick fix's choice: the name's bytes become the chosen name, one edit.
            DECLARED_FIX_FINDER => {
                let choice = self.nav.fix_choice.take();
                let chosen = item
                    .and_then(|item| item.parse::<usize>().ok())
                    .zip(choice)
                    .and_then(|(index, (id, revision, range, candidates))| {
                        Some((id, revision, range, candidates.get(index)?.name.clone()))
                    });
                if let Some((id, revision, range, name)) = chosen
                    && let (Some(view), Some(handle)) = (
                        self.tabs.get(&id).map(|tab| tab.view.clone()),
                        self.main_window,
                    )
                {
                    let _ = handle.update(cx, |_, window, cx| {
                        view.update(cx, |view, cx| {
                            view.replace_declared_name(revision, range, &name, window, cx)
                        })
                    });
                }
                true
            }
            DECLARED_FINDER => {
                let candidates = self.nav.candidates.take();
                let chosen = item
                    .and_then(|item| item.parse::<usize>().ok())
                    .and_then(|index| candidates?.get(index).cloned());
                if let Some(candidate) = chosen {
                    match &candidate.place {
                        Ok(place) => {
                            let place = place.clone();
                            self.remember_place(cx);
                            self.go_to_place(&place, cx);
                        }
                        Err(why) => {
                            let why = why.clone();
                            self.translated_notice(
                                NoticeLevel::Warning,
                                |lang| {
                                    unavailable_in(
                                        GO_TO_DECLARATION,
                                        lang,
                                        missing_reason(&why, lang),
                                    )
                                },
                                cx,
                            );
                        }
                    }
                }
                true
            }
            LINE_FINDER => {
                let document = self.nav.line_document.take();
                if let (Some(id), Some(at)) = (document, at) {
                    self.go_to_position(id, at, cx);
                }
                true
            }
            TEST_FINDER => {
                self.nav.tests_shown = false;
                let places = self.nav.tests.take();
                let chosen = item
                    .and_then(|item| item.parse::<usize>().ok())
                    .and_then(|index| places?.get(index).cloned());
                if let Some((path, target)) = chosen {
                    self.models.navigator.update(cx, |navigator, cx| {
                        navigator.go_to(NavRequest { path, target }, cx)
                    });
                }
                true
            }
            _ => false,
        }
    }

    /// Goes to `at` of the open document `id` (줄로 가기): the place before goes to the history.
    fn go_to_position(&mut self, id: DocumentId, at: FinderPosition, cx: &mut Context<Self>) {
        self.remember_place(cx);
        let target = NavTarget::Position {
            line: at.line,
            column: at.column,
            expect: None,
        };
        if let Err(error) = self.try_show_document(id, &target, true, cx) {
            self.translated_notice(NoticeLevel::Warning, |lang| error.notice_text(lang), cx);
        }
    }

    /// The place of the caret of the active document now, for the history.
    fn current_place(&self, cx: &App) -> Option<HistoryPlace> {
        self.place_in(self.active_document(cx)?, cx)
    }

    /// The place of the caret in the document `id`'s view, open in a tab or not active.
    fn place_in(&self, id: DocumentId, cx: &App) -> Option<HistoryPlace> {
        let frame = self.tabs.get(&id)?.view.read(cx).frame(cx);
        let text = frame.text()?;
        let (line_id, line, column) = place_of(text, frame.selection().head)?;
        let path = self.models.documents.read(cx).snapshot(id)?.path.clone();
        Some(HistoryPlace {
            path,
            document: Some((id, line_id)),
            line,
            column,
        })
    }

    /// Keeps the place of the caret before a jump (`ux.md` 4.9 「위치 이력」): the forward list
    /// empties, the oldest place goes past [`LOCATION_HISTORY_MAX`], and the same place as the
    /// last one kept is not kept twice.
    pub(super) fn remember_place(&mut self, cx: &mut Context<Self>) {
        self.follow_history_root(cx);
        let Some(place) = self.current_place(cx) else {
            return;
        };
        self.remember(place);
    }

    /// [`Self::remember_place`] for the caret of the document `id` when no document tab is
    /// active (package UXR-W3N: a jump from the review's tab to a document's line leaves that
    /// document's caret).
    pub(super) fn remember_place_in(&mut self, id: DocumentId, cx: &mut Context<Self>) {
        self.follow_history_root(cx);
        let Some(place) = self.place_in(id, cx) else {
            return;
        };
        self.remember(place);
    }

    /// Keeps `place` as the last place of the location history.
    fn remember(&mut self, place: HistoryPlace) {
        let same = self
            .nav
            .back
            .last()
            .is_some_and(|last| last.path == place.path && last.line == place.line);
        if !same {
            self.nav.back.push(place);
            if self.nav.back.len() > LOCATION_HISTORY_MAX {
                self.nav.back.remove(0);
            }
        }
        self.nav.forward.clear();
        self.publish_history();
    }

    /// The counts the availability of 뒤로 and 앞으로 reads.
    fn publish_history(&self) {
        self.parts.history_back.set(self.nav.back.len());
        self.parts.history_forward.set(self.nav.forward.len());
    }

    /// Another folder empties the history (`ux.md` 4.9: it is not kept past the folder).
    pub(super) fn follow_history_root(&mut self, cx: &App) {
        let root = self.project_root(cx);
        if root != self.nav.root {
            self.nav.root = root;
            self.nav.back.clear();
            self.nav.forward.clear();
            self.publish_history();
        }
    }

    /// `보기: 뒤로` or `보기: 앞으로`: the place where the caret is goes to the other list and
    /// the caret goes to the place taken. An open document's place follows its edits by its
    /// line; a closed one is opened at its line and column; a place its text does not have is
    /// said (`가려는 자리가 글에 없음`) and no other is gone to.
    fn step_history(&mut self, forward: bool, cx: &mut Context<Self>) {
        self.follow_history_root(cx);
        let taken = if forward {
            self.nav.forward.pop()
        } else {
            self.nav.back.pop()
        };
        let Some(place) = taken else {
            self.publish_history();
            return;
        };
        if let Some(now) = self.current_place(cx) {
            let other = if forward {
                &mut self.nav.back
            } else {
                &mut self.nav.forward
            };
            other.push(now);
            if other.len() > LOCATION_HISTORY_MAX {
                other.remove(0);
            }
        }
        self.publish_history();
        let open = place.document.filter(|(id, _)| {
            self.models
                .documents
                .read(cx)
                .snapshot(*id)
                .is_some_and(|snapshot| snapshot.path == place.path)
        });
        match open {
            Some((id, line_id)) => {
                let number = self
                    .models
                    .documents
                    .read(cx)
                    .snapshot(id)
                    .and_then(|snapshot| {
                        snapshot
                            .text
                            .lines()
                            .iter()
                            .position(|line| line.id == line_id)
                    })
                    .and_then(|index| u32::try_from(index + 1).ok());
                let target = match number {
                    Some(line) => NavTarget::Position {
                        line,
                        column: Some(place.column),
                        expect: None,
                    },
                    // The line was removed: the view says the place is gone.
                    None => NavTarget::Line(line_id),
                };
                if let Err(error) = self.try_show_document(id, &target, true, cx) {
                    self.translated_notice(
                        NoticeLevel::Warning,
                        |lang| error.notice_text(lang),
                        cx,
                    );
                }
            }
            None => self.open_document(
                &place.path,
                NavTarget::Position {
                    line: place.line,
                    column: Some(place.column),
                    expect: None,
                },
                cx,
            ),
        }
    }
}

/// The finder items of the tests and groups of `snapshot` (`ux.md` 4.9 「테스트로 가기」): a
/// test by its title with its tags and file, a group by its name with its file; a file with
/// unsaved edits says `저장된 내용 기준`. With each the file and where in it, and whether the
/// scan was cut.
fn test_items(
    snapshot: &hbs_workspace::ProjectSnapshot,
    unsaved: &[u32],
    lang: UiLanguage,
) -> (Arc<[FinderItem]>, Arc<[TestPlace]>, bool) {
    let mut items = Vec::new();
    let mut places = Vec::new();
    let root = snapshot.root();
    let saved_words = lang.label("Saved content", "저장된 내용 기준");
    for file in snapshot.files().iter() {
        let Some(entry) = usize::try_from(file.entry)
            .ok()
            .and_then(|at| snapshot.entries().get(at))
        else {
            continue;
        };
        let path: Arc<Path> = Arc::from(root.join(&entry.path));
        let relative = relative_of(Some(root), &path);
        let saved = unsaved.contains(&file.entry);
        let detail_of = |head: String| {
            let text = if saved {
                format!("{head} · {saved_words}")
            } else {
                head
            };
            line_of(text)
        };
        if let Some(FileIndex::Tests(tests)) = snapshot.index(file.entry) {
            for test in tests.iter() {
                // Tags the index could not read are said, never shown as none.
                let tags = match &test.tags {
                    hbs_workspace::Tags::Known(tags) => tags.join(" "),
                    hbs_workspace::Tags::Unknown => {
                        // The explorer's words (`ux.md` 2.1.3, package UXR-FIN2: one form).
                        lang.label(
                            "Could not read tags",
                            hbs_view_explorer::EXPLORER_TAGS_UNKNOWN,
                        )
                        .to_owned()
                    }
                };
                let head = if tags.is_empty() {
                    relative.clone()
                } else {
                    format!("{tags} · {relative}")
                };
                let Some(label) = line_of(test.title.to_string()) else {
                    continue;
                };
                items.push(FinderItem {
                    id: SharedString::from(places.len().to_string()),
                    label,
                    detail: detail_of(head),
                });
                places.push((Arc::clone(&path), NavTarget::Test(test.key.clone())));
            }
        }
        for (name, line) in snapshot.groups(file.entry) {
            let Some(label) = line_of(name.to_string()) else {
                continue;
            };
            items.push(FinderItem {
                id: SharedString::from(places.len().to_string()),
                label,
                detail: detail_of(relative.clone()),
            });
            places.push((Arc::clone(&path), NavTarget::Line(*line)));
        }
    }
    let truncated = matches!(snapshot.scan(), hbs_workspace::ScanState::Truncated { .. });
    (items.into(), places.into(), truncated)
}

/// Builds the 「찾기」 panel's view (the panel factory).
pub(super) fn create_search_view(
    search: gpui::Entity<hbs_workspace::ProjectSearch>,
    appearance: gpui::Entity<hbs_ui::UiAppearance>,
    window: &mut Window,
    cx: &mut App,
) -> gpui::Entity<SearchView> {
    hbs_view_explorer::create_search(
        hbs_view_explorer::SearchServices { search },
        appearance,
        0,
        window,
        cx,
    )
}
