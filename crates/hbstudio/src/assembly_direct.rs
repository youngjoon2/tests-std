//! The run entries of package UXR-RUN (contract change UXR-C2, ADR 0071 decision 1, `ux.md` 7
//! 「직행 시작」 and 7.1): `디버그: 디버그 시작` and `실행: 디버그 없이 실행` start the active
//! test file without the run settings' window, and `디버그: 계획 재생` opens the plan replay by
//! its own name. F5's action runs `디버그: 계속` or `디버그: 디버그 시작`
//! (`stage5::start_or_continue`).
//!
//! A direct start is judged once, the same for its keys, the palette, the menus and the run
//! panel's [실행] and [디버그]: a run in progress (or an engine that cannot start one), a tab
//! that is no test file, no DUT profile, no target. Then:
//! - a bench target opens the run settings filled with the file, the bench and the debug choice;
//!   nothing goes to the engine before the person's [시작] there (ADR 0065 decisions 5 and 6);
//! - unsaved inputs open the same window, whose confirmation is [저장하고 실행]: no key saves;
//! - a simulation starts at once on the run settings' path (`RunPanel::start_direct`).
//!
//! Nothing is picked for the person: a single DUT profile is not chosen (PRD-6).

use std::path::Path;
use std::sync::Arc;

use gpui::{App, Context, Entity, Focusable, Window};
use hbs_shell::{Availability, CommandContext, OneLine};
use hbs_ui::{UiLanguage, UiPhrase};
use hbs_workspace::{
    DocumentId, FileKind, RunInputsReason, RunInputsState, Target, TestKey, WorkspaceContext,
};

use super::{
    Assembly, Models,
    register::{Fixed, WindowParts},
    tabs::TabViews,
};
use crate::NoticeLevel;
use crate::next_action::NextAction;

/// `디버그: 디버그 시작`: the direct start of a debug run. Its key is F5's when there is nothing
/// to walk (`hbs_keymap.md` 12.5: it shows the key of `hbstudio.debug.start_or_continue`).
pub(super) const DEBUG_START: &str = "hbstudio.debug.start";
/// `실행: 디버그 없이 실행`: the direct start of a run without debugging (Ctrl+F5).
pub(super) const RUN_WITHOUT_DEBUGGING: &str = "hbstudio.run.start_without_debugging";
/// `디버그: 계획 재생`: the plan replay of the active test file, the only way to open one.
pub(super) const PLAN_REPLAY: &str = "hbstudio.debug.plan_replay";

/// `실행: 커서의 테스트 실행`: the direct start without debugging of the test the caret is in
/// (package UXR-TEST, `ux.md` 4.8 「실행 표지」). No default key.
pub(super) const RUN_TEST_AT_CURSOR: &str = "hbstudio.run.test_at_cursor";
/// `디버그: 커서의 테스트 디버그`: the same, a debug run.
pub(super) const DEBUG_TEST_AT_CURSOR: &str = "hbstudio.debug.test_at_cursor";

/// The commands of this file as `(id, title in both languages)` (`hbs_keymap.md` 12.5).
pub(super) const COMMANDS: [(&str, UiPhrase); 5] = [
    (
        DEBUG_START,
        UiPhrase::new("Debug: Start debugging", "디버그: 디버그 시작"),
    ),
    (
        RUN_WITHOUT_DEBUGGING,
        UiPhrase::new("Run: Run without debugging", "실행: 디버그 없이 실행"),
    ),
    (
        PLAN_REPLAY,
        UiPhrase::new("Debug: Plan replay", "디버그: 계획 재생"),
    ),
    (
        RUN_TEST_AT_CURSOR,
        UiPhrase::new("Run: Run test at cursor", "실행: 커서의 테스트 실행"),
    ),
    (
        DEBUG_TEST_AT_CURSOR,
        UiPhrase::new(
            "Debug: Debug test at cursor",
            "디버그: 커서의 테스트 디버그",
        ),
    ),
];

/// What a direct start runs (`ux.md` 7 「직행 시작」의 범위): a test file, and one test of it or
/// the whole file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct DirectTarget {
    pub(super) path: Arc<Path>,
    /// The one test of a test row, a run marker or the cursor; `None` for the whole file.
    pub(super) test: Option<TestKey>,
}

/// Why a direct start cannot start now (`ux.md` 7 「직행 시작」): every entry is off with it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Refusal {
    /// The run panel's start judgment: a run in progress, an engine that cannot start, an
    /// engine session that is open (`RunPanel::start_block`), in both languages.
    Busy(hbs_schema::language::LocalizedText),
    /// The active tab is no `.hbt` test file, or no document tab is active.
    NotTestFile,
    /// The status bar holds no DUT profile.
    NoDutProfile,
    /// The status bar holds no target.
    NoTarget,
    /// The run panel is not there.
    NoRunPanel,
    /// The caret is in no test of the active test file (`ux.md` 4.8: the test at the cursor).
    NoTestAtCursor,
}

impl Refusal {
    /// The reason, without `쓸 수 없음(…)` around it, in `lang`.
    pub(super) fn reason_in(&self, lang: UiLanguage) -> String {
        match self {
            Refusal::Busy(words) => words.text(crate::text::model_language(lang)).to_owned(),
            Refusal::NotTestFile => lang.label("not a test file", "테스트 파일이 아님").into(),
            Refusal::NoDutProfile => lang
                .label("no DUT profile selected", "DUT 프로필을 고르지 않음")
                .into(),
            Refusal::NoTarget => lang
                .label("Target not selected", "대상을 고르지 않음")
                .into(),
            Refusal::NoRunPanel => lang.label("no run panel", "실행 패널 없음").into(),
            Refusal::NoTestAtCursor => lang
                .label("cursor not in a test", "커서가 테스트 안에 없음")
                .into(),
        }
    }

    /// The next action of the reason (package UXR-FLOW): it opens the window where the person
    /// picks; it picks nothing.
    pub(super) fn next_action(&self) -> Option<NextAction> {
        match self {
            Refusal::NoDutProfile => Some(NextAction::PickDutProfile),
            Refusal::NoTarget => Some(NextAction::PickTarget),
            _ => None,
        }
    }

    fn availability(&self, fixed: &Fixed) -> Availability {
        let [english, korean] =
            [UiLanguage::English, UiLanguage::Korean].map(|l| self.reason_in(l));
        Availability::Unavailable(
            OneLine::bilingual_shared(english.into(), korean.into())
                .unwrap_or_else(|| fixed.pending.clone()),
        )
    }
}

/// The run panel's judgment of every direct start: a run in progress, an engine that cannot
/// start one, an open engine session.
fn judge_busy(parts: &WindowParts, cx: &App) -> Result<(), Refusal> {
    let panel = parts.run.borrow().clone().ok_or(Refusal::NoRunPanel)?;
    match panel.read(cx).start_reason(cx) {
        Some(words) => Err(Refusal::Busy(words)),
        None => Ok(()),
    }
}

/// The status bar's DUT profile and target: neither is picked for the person (PRD-6).
fn judge_chosen(context: &Entity<WorkspaceContext>, cx: &App) -> Result<(), Refusal> {
    let chosen = context.read(cx).snapshot();
    if chosen.dut.is_none() {
        return Err(Refusal::NoDutProfile);
    }
    if chosen.target.is_none() {
        return Err(Refusal::NoTarget);
    }
    Ok(())
}

/// Why a direct start of a given test or test file cannot start now (a test row, a run marker):
/// the reasons that are not of its scope, in their order. The explorer's rows are off with it.
pub(super) fn judge_given(
    context: &Entity<WorkspaceContext>,
    parts: &WindowParts,
    cx: &App,
) -> Result<(), Refusal> {
    judge_busy(parts, cx)?;
    judge_chosen(context, cx)
}

/// The active tab's test file: its document and its path; `None` when the active tab is not the
/// source of a `.hbt` file.
fn active_test_file(
    context: &CommandContext,
    models: &Models,
    parts: &WindowParts,
    cx: &App,
) -> Option<(DocumentId, Arc<Path>)> {
    context
        .active_tab
        .as_ref()
        .filter(|tab| matches!(parts.tab_kind(tab), Some(TabViews::Script)))
        .and_then(|tab| {
            let id = parts
                .documents
                .borrow()
                .get(tab)?
                .source
                .read(cx)
                .document();
            let path = models.documents.read(cx).snapshot(id)?.path.clone();
            (hbs_workspace::kind_of(&path) == FileKind::Test).then_some((id, path))
        })
}

/// The test or test file of the explorer's selected row while the focus is in the explorer
/// (`ux.md` 7 「직행 시작」의 범위).
fn explorer_target(
    context: &CommandContext,
    parts: &WindowParts,
    cx: &App,
) -> Option<DirectTarget> {
    if context.focused_panel.as_deref() != Some(super::register::EXPLORER_PANEL) {
        return None;
    }
    let target = parts
        .explorer
        .borrow()
        .as_ref()?
        .read(cx)
        .selected_target(cx)?;
    Some(DirectTarget {
        path: target.path,
        test: target.test,
    })
}

/// What a direct start runs, judged in `context` (`ux.md` 7 「직행 시작」): with the focus in the
/// explorer on a test or test file row that row, else the active tab's test file. The order is
/// the reasons': the run panel's judgment first, then the file, the DUT profile, the target.
pub(super) fn judge(
    context: &CommandContext,
    models: &Models,
    parts: &WindowParts,
    cx: &App,
) -> Result<DirectTarget, Refusal> {
    judge_busy(parts, cx)?;
    let target = explorer_target(context, parts, cx)
        .or_else(|| {
            active_test_file(context, models, parts, cx)
                .map(|(_, path)| DirectTarget { path, test: None })
        })
        .ok_or(Refusal::NotTestFile)?;
    judge_chosen(&models.context, cx)?;
    Ok(target)
}

/// The test the caret is in, in the open test file `document` (`ux.md` 4.8: the test at the
/// cursor): the top-level outline entry that starts before the caret's line and whose last line
/// reaches it, by the analysis of the document. `None` when the caret is in no test.
fn caret_test(models: &Models, document: DocumentId, cx: &App) -> Option<TestKey> {
    let selection = models
        .navigator
        .read(cx)
        .selection()
        .filter(|selection| selection.document == document)?;
    let snapshot = models.documents.read(cx).snapshot(document)?;
    let analysis = models.analysis()?.read(cx).snapshot(document)?;
    let line = snapshot.text.line(selection.line)?;
    let entry = analysis
        .outline
        .iter()
        .rfind(|entry| entry.depth == 0 && entry.range.start <= line.content.end)?;
    let key = entry.test.clone()?;
    let mut last = analysis
        .script
        .as_ref()?
        .nodes
        .iter()
        .find(|node| node.line == entry.line)?;
    while let Some(child) = last.children.last() {
        last = child;
    }
    (line.content.start <= last.range.end).then_some(key)
}

/// What the commands of the test at the cursor run (`ux.md` 4.8): the run panel's judgment, the
/// active tab's test file, the test the caret is in, the DUT profile, the target.
pub(super) fn judge_cursor(
    context: &CommandContext,
    models: &Models,
    parts: &WindowParts,
    cx: &App,
) -> Result<DirectTarget, Refusal> {
    judge_busy(parts, cx)?;
    let (document, path) =
        active_test_file(context, models, parts, cx).ok_or(Refusal::NotTestFile)?;
    let test = caret_test(models, document, cx).ok_or(Refusal::NoTestAtCursor)?;
    judge_chosen(&models.context, cx)?;
    Ok(DirectTarget {
        path,
        test: Some(test),
    })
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
    match id {
        DEBUG_START | RUN_WITHOUT_DEBUGGING => Some(match judge(context, models, parts, cx) {
            Ok(_) => Availability::Available,
            Err(refusal) => refusal.availability(fixed),
        }),
        RUN_TEST_AT_CURSOR | DEBUG_TEST_AT_CURSOR => {
            Some(match judge_cursor(context, models, parts, cx) {
                Ok(_) => Availability::Available,
                Err(refusal) => refusal.availability(fixed),
            })
        }
        PLAN_REPLAY => {
            let refusal = match parts.run.borrow().as_ref() {
                None => Some(Refusal::NoRunPanel),
                Some(panel) => panel.read(cx).start_reason(cx).map(Refusal::Busy),
            }
            .or_else(|| {
                let script = context
                    .active_tab
                    .as_ref()
                    .is_some_and(|tab| matches!(parts.tab_kind(tab), Some(TabViews::Script)));
                (!script).then_some(Refusal::NotTestFile)
            });
            Some(refusal.map_or(Availability::Available, |r| r.availability(fixed)))
        }
        _ => None,
    }
}

impl Assembly {
    /// Gives the run panel the shell's judgment of its head's [실행] and [디버그], the reasons of
    /// `실행: 디버그 없이 실행` and `디버그: 디버그 시작` as their keys and the palette say them
    /// (package UXR-RUN). Called whenever something the judgment reads changed, outside any
    /// drawing (package UXR-FIN2: the head never asks the shell while it draws). Without the
    /// shell nothing is given: the head says `찾는 중`.
    pub(super) fn give_start_reasons(&mut self, cx: &mut Context<Self>) {
        self.give_row_judgments(cx);
        let (Some(shell), Some(panel)) = (self.shell.clone(), self.run_panel()) else {
            return;
        };
        let reasons = [RUN_WITHOUT_DEBUGGING, DEBUG_START].map(|id| {
            let pair = shell.read(cx).command_refusals(id, cx)?;
            Some([UiLanguage::English, UiLanguage::Korean].map(|lang| {
                let reason = lang.select(&pair[0], &pair[1]);
                gpui::SharedString::from(hbs_ui::ui_format!(
                    lang,
                    "Unavailable ({reason})",
                    "쓸 수 없음({reason})"
                ))
            }))
        });
        panel.update(cx, |panel, cx| panel.set_start_reasons(reasons, cx));
    }

    /// Runs a command of this file; `false` for another id. The shell asked its availability
    /// right before.
    pub(super) fn direct_command(
        &mut self,
        id: &str,
        context: &CommandContext,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        match id {
            DEBUG_START | RUN_WITHOUT_DEBUGGING => {
                let judged = judge(context, &self.models, &self.parts, cx);
                self.direct_start(id == DEBUG_START, judged, title_of(id), window, cx)
            }
            RUN_TEST_AT_CURSOR | DEBUG_TEST_AT_CURSOR => {
                let judged = judge_cursor(context, &self.models, &self.parts, cx);
                self.direct_start(id == DEBUG_TEST_AT_CURSOR, judged, title_of(id), window, cx)
            }
            PLAN_REPLAY => {
                if let Err(why) = self.open_plan_replay(context.active_tab.as_ref(), cx) {
                    self.error_notice(NoticeLevel::Warning, &why, cx);
                }
            }
            _ => return false,
        }
        true
    }

    /// The direct start of a test or test file a row or a run marker gave (package UXR-TEST):
    /// judged as every direct start is, then started on the one path. Runs when the window is
    /// free, after the event that asked for it.
    pub(super) fn start_given(
        &mut self,
        debug: bool,
        target: DirectTarget,
        cx: &mut Context<Self>,
    ) {
        let Some(handle) = self.main_window else {
            return;
        };
        let this = cx.entity();
        cx.defer(move |cx| {
            let _ = handle.update(cx, |_, window, cx| {
                this.update(cx, |this, cx| {
                    let judged = judge_given(&this.models.context, &this.parts, cx).map(|_| target);
                    let id = if debug {
                        DEBUG_START
                    } else {
                        RUN_WITHOUT_DEBUGGING
                    };
                    this.direct_start(debug, judged, title_of(id), window, cx);
                })
            });
        });
    }

    /// The direct start (`ux.md` 7 「직행 시작」), debug or not, of `judged`: a refusal is a
    /// notice with its next action; a bench target or unsaved inputs open the run settings with
    /// the start's choice; a simulation starts at once.
    fn direct_start(
        &mut self,
        debug: bool,
        judged: Result<DirectTarget, Refusal>,
        title: UiPhrase,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let DirectTarget { path: file, test } = match judged {
            Ok(target) => target,
            Err(refusal) => {
                let action = refusal.next_action();
                self.acting_notice(
                    NoticeLevel::Warning,
                    |lang| {
                        crate::text::command_failed_text(
                            title.text(lang),
                            &hbs_ui::ui_format!(
                                lang,
                                "Unavailable ({})",
                                "쓸 수 없음({})",
                                refusal.reason_in(lang)
                            ),
                        )
                    },
                    action,
                    cx,
                );
                return;
            }
        };
        let chosen = self.models.context.read(cx).snapshot();
        let bench = chosen.target == Some(Target::Bench);
        // The file's open document, when it is open; a file that is not open has no unsaved
        // edits of its own, and its DUT profile may.
        let documents = self.models.documents.read(cx);
        let document = documents.ids().into_iter().find(|id| {
            documents
                .snapshot(*id)
                .is_some_and(|d| d.path.as_ref() == file.as_ref())
        });
        let dirty_profile = chosen.dut.as_ref().is_some_and(|dut| {
            documents.ids().into_iter().any(|id| {
                documents
                    .snapshot(id)
                    .is_some_and(|d| d.dirty && d.path.as_ref() == dut.as_ref())
            })
        });
        let dirty = dirty_profile
            || document
                .is_some_and(|document| documents.snapshot(document).is_some_and(|d| d.dirty));
        let unsaved = dirty
            || document.is_some_and(|document| {
                self.models.analysis().is_some_and(|analysis| {
                    matches!(
                        analysis.read(cx).run_inputs(document),
                        RunInputsState::Unavailable(RunInputsReason::Unsaved(_))
                    )
                })
            });
        if bench || unsaved {
            // The run settings filled with the file, its one test, the target the status bar
            // holds and the debug choice: the person's [시작] or [저장하고 실행] there starts.
            let tab = document.and_then(|document| self.tab_of(document));
            self.open_run_settings(tab.as_ref(), window, cx);
            if let Some((view, _)) = &self.runtime.dialog {
                view.update(cx, |view, cx| {
                    view.set_debug(debug, cx);
                    view.preset(vec![file.clone()], test.clone(), cx);
                });
            }
            return;
        }
        let Some(panel) = self.run_panel() else {
            return;
        };
        if let Err(error) = panel.update(cx, |panel, cx| panel.start_direct(file, test, debug, cx))
        {
            self.translated_notice(
                NoticeLevel::Warning,
                |lang| crate::text::command_failed_text(title.text(lang), &error.text(lang)),
                cx,
            );
        }
    }

    /// An entry of the run panel's head runs its command as a key does: through the shell's
    /// check, a refusal said with its next action.
    pub(super) fn run_entry(&mut self, id: &'static str, cx: &mut Context<Self>) {
        let result = self.in_main_window(cx, |shell, window, cx| {
            shell.update(cx, |shell, cx| shell.run_command(id, window, cx))
        });
        if let Some(Err(error)) = result {
            let action = self.direct_next_action(id, cx);
            self.acting_notice(
                NoticeLevel::Warning,
                |lang| {
                    crate::text::menu_refused_text_in(
                        lang,
                        super::commands::command_title_in(id, lang),
                        &error,
                    )
                },
                action,
                cx,
            );
        }
    }

    /// The next action of a direct start's refusal now, or of `벤치: 장비 더하기…`'s, for the notice of its key or its entry:
    /// `None` for another command or a reason without one.
    pub(super) fn direct_next_action(&self, id: &str, cx: &App) -> Option<NextAction> {
        let context = self
            .shell
            .as_ref()
            .map(|shell| shell.read(cx).command_context())
            .unwrap_or_default();
        let refusal = match id {
            DEBUG_START | RUN_WITHOUT_DEBUGGING => {
                judge(&context, &self.models, &self.parts, cx).err()
            }
            RUN_TEST_AT_CURSOR | DEBUG_TEST_AT_CURSOR => {
                judge_cursor(&context, &self.models, &self.parts, cx).err()
            }
            _ => None,
        };
        refusal
            .and_then(|refusal| refusal.next_action())
            .or_else(|| self.add_device_next_action(id, cx))
    }
}

/// The title of a command of this file.
fn title_of(id: &str) -> UiPhrase {
    COMMANDS
        .iter()
        .find(|(command, _)| *command == id)
        .map_or(COMMANDS[0].1, |(_, title)| *title)
}

impl Assembly {
    /// An action of an explorer row (package UXR-TEST, `ux.md` 2.1.3 「행의 동작과 문맥 메뉴」):
    /// the direct start of its test or test file, or its last record in the results.
    pub(super) fn explorer_row_action(
        &mut self,
        action: hbs_view_explorer::RowAction,
        target: hbs_view_explorer::RowTarget,
        cx: &mut Context<Self>,
    ) {
        use hbs_view_explorer::RowAction;
        match action {
            RowAction::Run | RowAction::Debug => self.start_given(
                action == RowAction::Debug,
                DirectTarget {
                    path: target.path,
                    test: target.test,
                },
                cx,
            ),
            RowAction::GoToResults => self.go_to_results(target.record, target.title, cx),
        }
    }

    /// `결과로 가기` (`ux.md` 2.1.3): the record in the results panel with the test's row
    /// selected; the panel comes forward and takes the focus. Without a record it says
    /// `쓸 수 없음(기록 없음)`.
    pub(super) fn go_to_results(
        &mut self,
        record: Option<Arc<Path>>,
        test: Option<Arc<str>>,
        cx: &mut Context<Self>,
    ) {
        let title = UiPhrase::new("Go to results", "결과로 가기");
        let Some(folder) = record else {
            self.translated_notice(
                NoticeLevel::Warning,
                |lang| {
                    crate::text::command_failed_text(
                        title.text(lang),
                        &hbs_schema::language::unavailable(
                            crate::text::model_language(lang),
                            hbs_schema::language::StatusWord::NoRecord
                                .text(crate::text::model_language(lang)),
                        ),
                    )
                },
                cx,
            );
            return;
        };
        let Some(view) = self.results_view() else {
            return;
        };
        if let Err(error) = view.update(cx, |view, cx| view.reveal(folder, test, cx)) {
            self.error_notice(NoticeLevel::Warning, &error, cx);
            return;
        }
        let result = self.in_main_window(cx, |shell, window, cx| {
            shell.update(cx, |s, cx| {
                s.activate_panel(crate::PANEL_RESULTS, true, window, cx)?;
                if s.layout().regions[hbs_shell::Region::Bottom.index()].is_some() {
                    window.focus(&view.read(cx).focus_handle(cx), cx);
                }
                Ok::<_, hbs_shell::ShellError>(())
            })
        });
        if let Some(Err(error)) = result {
            self.error_notice(NoticeLevel::Warning, &error, cx);
        }
    }
}

/// The tests of the test file `path` as the project's index holds them, with the file's path
/// from the project root; `None` for a file the index holds no tests of.
fn file_tests<'a>(
    project: &'a hbs_workspace::ProjectState,
    path: &'a Path,
) -> Option<(&'a Path, &'a [hbs_workspace::TestEntry])> {
    let hbs_workspace::ProjectState::Ready(snapshot) = project else {
        return None;
    };
    let relative = path.strip_prefix(snapshot.root()).ok()?;
    let entry = snapshot
        .entries()
        .iter()
        .position(|entry| entry.path.as_ref() == relative)?;
    let Some(hbs_workspace::FileIndex::Tests(tests)) = snapshot.index(u32::try_from(entry).ok()?)
    else {
        return None;
    };
    Some((relative, &tests[..]))
}

/// The record of the last verdict of the test `test` of the file `path` that the explorer's
/// marks hold, with the test's title: what `결과로 가기` of a run marker selects.
fn marked_record(
    explorer: Option<&Entity<hbs_view_explorer::ExplorerView>>,
    project: &hbs_workspace::ProjectState,
    path: &Path,
    test: &TestKey,
    cx: &App,
) -> Option<(Arc<Path>, Arc<str>)> {
    let (relative, tests) = file_tests(project, path)?;
    let title = tests.iter().find(|t| t.key == *test)?.title.clone();
    let marks = explorer?.read(cx).test_marks()?.clone();
    let record = marks.mark(relative, &title).record.clone()?;
    Some((record, title))
}

/// The tests of the file `path` whose last verdict the explorer's marks hold a record of: the
/// run markers whose `결과로 가기` is on.
fn recorded_tests(
    explorer: Option<&Entity<hbs_view_explorer::ExplorerView>>,
    project: &hbs_workspace::ProjectState,
    path: &Path,
    cx: &App,
) -> std::collections::HashSet<TestKey> {
    let (Some((relative, tests)), Some(marks)) = (
        file_tests(project, path),
        explorer.and_then(|explorer| explorer.read(cx).test_marks().cloned()),
    ) else {
        return std::collections::HashSet::new();
    };
    tests
        .iter()
        .filter(|test| marks.mark(relative, &test.title).record.is_some())
        .map(|test| test.key.clone())
        .collect()
}

impl Assembly {
    /// Gives the explorer's rows and every open source view's run markers the judgment of
    /// their direct start (package UXR-TEST, `ux.md` 2.1.3 and 4.8): the reasons of every direct
    /// start that are not a row's or a marker's scope, and for each marker's test whether the
    /// explorer's marks hold a record for `결과로 가기` (else `기록 없음`). Called whenever
    /// something the judgment reads changed and when a source view is made, outside any drawing
    /// (package UXR-W3K): neither view asks for it while it draws, so a frame drawn while the run
    /// panel or the workspace is in its own update reads nothing of them.
    pub(super) fn give_row_judgments(&mut self, cx: &mut Context<Self>) {
        let both = |refusal: Refusal| {
            [UiLanguage::English, UiLanguage::Korean].map(|lang| refusal.reason_in(lang).into())
        };
        let start = judge_given(&self.models.context, &self.parts, cx)
            .err()
            .map(both);
        let explorer = self.explorer();
        if let Some(explorer) = &explorer {
            explorer.update(cx, |view, cx| view.set_start_reason(start.clone(), cx));
        }
        let no_record = [UiLanguage::English, UiLanguage::Korean].map(|lang| {
            hbs_schema::language::StatusWord::NoRecord
                .text(crate::text::model_language(lang))
                .into()
        });
        let project = self.models.project.read(cx).state();
        let views: Vec<_> = self
            .tabs
            .iter()
            .map(|(id, open)| (*id, open.view.clone()))
            .collect();
        for (document, view) in views {
            let recorded = self
                .models
                .documents
                .read(cx)
                .snapshot(document)
                .map(|doc| recorded_tests(explorer.as_ref(), &project, &doc.path, cx))
                .unwrap_or_default();
            let judgments = hbs_view_source::MarkerJudgments {
                start: start.clone(),
                no_record: no_record.clone(),
                recorded: Arc::new(recorded),
            };
            view.update(cx, |view, cx| view.set_marker_judgments(judgments, cx));
        }
    }

    /// A run marker's action (package UXR-TEST, `ux.md` 4.8): the direct start of its test, or
    /// its last record in the results.
    pub(super) fn marker_action(
        &mut self,
        document: DocumentId,
        action: &hbs_view_source::RunMarkerAction,
        cx: &mut Context<Self>,
    ) {
        let Some(path) = self
            .models
            .documents
            .read(cx)
            .snapshot(document)
            .map(|doc| doc.path.clone())
        else {
            return;
        };
        match action.action {
            hbs_view_source::MarkerAction::Run | hbs_view_source::MarkerAction::Debug => self
                .start_given(
                    action.action == hbs_view_source::MarkerAction::Debug,
                    DirectTarget {
                        path,
                        test: Some(action.test.clone()),
                    },
                    cx,
                ),
            hbs_view_source::MarkerAction::GoToResults => {
                let explorer = self.explorer();
                let project = self.models.project.read(cx).state();
                let found = marked_record(explorer.as_ref(), &project, &path, &action.test, cx);
                let (record, title) = match found {
                    Some((record, title)) => (Some(record), Some(title)),
                    None => (None, None),
                };
                self.go_to_results(record, title, cx);
            }
        }
    }
}
