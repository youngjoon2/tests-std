use super::{
    Assembly, Models, folder_root,
    register::{Fixed, WindowParts},
    tabs::TabViews,
};
use crate::NoticeLevel;
use gpui::{App, AppContext, Context, Entity, Subscription, Window};
use hbs_runs::debug::{DebugCommand as D, RecordedPlace};
use hbs_shell::{Availability, CommandContext, Region, Shell};
use hbs_ui::UiPhrase;
use hbs_workspace::DocumentId;
use std::sync::Arc;

pub(super) const PACKS: &str = "hbstudio.panel.packs";
pub(super) const MONITOR: &str = "hbstudio.panel.monitor";

/// The palette command of package FX-MEAS2: the results panel's [줄 단위 CSV로 내보내기], the line
/// report of the selected record (`hbs export --format csv-lines`). It is listed right after
/// FX-RES's two exports (`commands_wave3.rs`), whose table the commands module keeps to itself;
/// so this file lists it and runs it, as it does its own.
pub(super) const RESULTS_EXPORT_LINES: &str = "hbstudio.results.export_lines";
/// Its title.
const RESULTS_EXPORT_LINES_TITLE: UiPhrase = UiPhrase::new(
    "Results: Export selected record as line CSV",
    "결과: 선택한 기록을 줄 단위 CSV로 내보내기",
);

/// The roles of a run's plan with the type each binds (FX-SIMMON), for its monitor's strips.
pub(super) type RunRoles = Arc<[(hbs_schema::Name, hbs_schema::TypeId)]>;
/// The roles found for one run: the runs model's id of the run, and the roles (`None`: no plan
/// of the run's own bytes was open). Not its engine session and engine id: the next run of one
/// engine session can have the ended run's id (MON-FIX2).
pub(super) type KnownRoles = (hbs_runs::RunId, Option<RunRoles>);

/// The run state words of `run` (ux 3, the run state axis) and the severity of their icon: the
/// run's own (`RunView::state_words`, `RunView::state_tone`), as the run panel draws them
/// (FX-SIMMON fix F3). Only the icon level is carried over into the monitor's type.
fn run_state(
    run: &hbs_runs::RunView,
) -> (hbs_schema::language::LocalizedText, hbs_station::Severity) {
    use hbs_runs::RunTone;
    use hbs_station::Severity;
    (
        hbs_schema::language::LocalizedText::render(|lang| run.state_words(lang)),
        match run.state_tone() {
            RunTone::Info => Severity::Info,
            RunTone::Warning => Severity::Warning,
            RunTone::Error => Severity::Error,
        },
    )
}
/// The commands of stage 5 as `(id, title in both languages)`: FX-MEAS2's line export of the
/// results panel, the two panels and the debugger's six (`hbs_shell::DEBUG_COMMANDS`).
pub(super) fn commands() -> impl Iterator<Item = (&'static str, UiPhrase)> {
    [
        (RESULTS_EXPORT_LINES, RESULTS_EXPORT_LINES_TITLE),
        (
            PACKS,
            UiPhrase::new("Packs: Open manager", "팩: 관리자 열기"),
        ),
        (
            MONITOR,
            UiPhrase::new("Bench: Open monitor", "벤치: 모니터 열기"),
        ),
    ]
    .into_iter()
    .chain(
        hbs_shell::DEBUG_COMMANDS
            .into_iter()
            .map(|(_, id, title)| (id, title)),
    )
}

/// Why a command of stage 5 did nothing, worded in either language (ADR 0037 A).
pub(super) enum StageFailure {
    NoSourceEditor,
    NoRecord,
    NoRun,
    Breakpoint(hbs_workspace::BreakpointError),
    Results(hbs_view_results::ResultsViewError),
    Run(hbs_view_run::RunPanelError),
    /// A plan replay could not open (FX-REPLAY), for this reason.
    Replay(ReplayRefusal),
}

/// Why a plan replay of the active test document did not open (FX-REPLAY).
pub(super) enum ReplayRefusal {
    /// The last request still opens one.
    Opening,
    /// The document's analysis has not come yet.
    Searching,
    /// The document has no run inputs: the run settings' reason.
    Inputs(hbs_workspace::RunInputsReason),
    /// The plan or the breakpoints could not be had.
    Breakpoint(hbs_workspace::BreakpointError),
    /// The run panel refused the replay.
    Panel(hbs_view_run::RunPanelError),
}

impl StageFailure {
    /// [`NoticeError::notice_text`](crate::notices::NoticeError::notice_text) with each host
    /// location a run input's reason names as `show` names it: an AI operation's `replay_plan`
    /// names it by its place in the open project (contract 59, 7).
    pub(super) fn notice_text_with_paths(
        &self,
        lang: hbs_ui::UiLanguage,
        show: &dyn Fn(&std::path::Path, hbs_schema::language::Language) -> String,
    ) -> String {
        match self {
            StageFailure::Replay(ReplayRefusal::Inputs(reason)) => {
                let model = crate::text::model_language(lang);
                crate::text::command_failed_text(
                    hbs_view_run::PLAN_REPLAY.text(lang),
                    &hbs_schema::language::unavailable(
                        model,
                        &hbs_view_run::run_inputs_reason_with_paths(lang, reason, show),
                    ),
                )
            }
            other => crate::notices::NoticeError::notice_text(other, lang),
        }
    }
}

impl crate::notices::NoticeError for StageFailure {
    fn notice_text(&self, lang: hbs_ui::UiLanguage) -> String {
        match self {
            StageFailure::NoSourceEditor => lang
                .label("No source editor", "원문 편집기 없음")
                .to_owned(),
            StageFailure::NoRecord => lang
                .label("No record selected", "고른 기록 없음")
                .to_owned(),
            StageFailure::NoRun => hbs_schema::language::StatusWord::NoActiveRun
                .text(crate::text::model_language(lang))
                .to_owned(),
            StageFailure::Breakpoint(error) => error.message_in(crate::text::model_language(lang)),
            StageFailure::Results(error) => error.notice_text(lang),
            StageFailure::Run(error) => error.notice_text(lang),
            StageFailure::Replay(refusal) => {
                let model = crate::text::model_language(lang);
                let reason = match refusal {
                    ReplayRefusal::Opening => lang
                        .label("plan replay opening", "계획 재생을 여는 중")
                        .to_owned(),
                    ReplayRefusal::Searching => lang.label("searching", "찾는 중").to_owned(),
                    ReplayRefusal::Inputs(reason) => hbs_view_run::run_inputs_reason(lang, reason),
                    ReplayRefusal::Breakpoint(error) => error.unavailable_reason_in(model),
                    ReplayRefusal::Panel(error) => return error.notice_text(lang),
                };
                crate::text::command_failed_text(
                    hbs_view_run::PLAN_REPLAY.text(lang),
                    &hbs_schema::language::unavailable(model, &reason),
                )
            }
        }
    }
}

/// What the debug keys walk now (FX-REPLAY; judgment 3 of its brief; contract change UXR-C4,
/// `ux.md` 7.1 and 7.2): a run in progress, else the open record walk wherever the focus is,
/// else the run panel's plan replay. With the focus in the results panel a debug key walks its
/// record too, which opens the walk (and ends a replay). A debug key opens no new plan replay
/// (contract change UXR-C2, `ux.md` 7.1): only `디버그: 계획 재생` does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Walker {
    Run,
    Record,
    Replay,
    Nothing,
}

/// The command F5's action runs now (contract change UXR-C2, `ux.md` 7.1 「F5」): `디버그: 계속`
/// while there is something to walk (a run in progress, the open record walk or the focused
/// results panel's record, the run panel's plan replay), else `디버그: 디버그 시작`. A run in progress that is not halted is
/// walked: F5 then says Continue's reason and starts nothing.
pub(super) fn start_or_continue(
    context: &CommandContext,
    models: &Models,
    parts: &WindowParts,
    cx: &App,
) -> gpui::SharedString {
    match walker(context, models, parts, cx) {
        Walker::Nothing => super::direct::DEBUG_START.into(),
        Walker::Run | Walker::Record | Walker::Replay => hbs_shell::DEBUG_COMMANDS[0].1.into(),
    }
}

/// Whether the results view's record walk is open (contract change UXR-C4).
fn walk_is_open(parts: &WindowParts, cx: &App) -> bool {
    parts
        .results
        .borrow()
        .as_ref()
        .is_some_and(|view| view.read(cx).walk_open())
}

/// Whether a run is in progress: its phase is not `Ended`.
fn run_in_progress(models: &Models, cx: &App) -> bool {
    models
        .runs
        .read(cx)
        .snapshot()
        .current
        .as_ref()
        .is_some_and(|run| run.phase != hbs_runs::Phase::Ended)
}

/// Whether `Shift+F5` closes the open record walk now (contract change UXR-C4, `ux.md` 7.2):
/// the walk is open and no run is in progress, whose stop the key is then.
pub(super) fn closes_walk(models: &Models, parts: &WindowParts, cx: &App) -> bool {
    !run_in_progress(models, cx) && walk_is_open(parts, cx)
}

fn walker(context: &CommandContext, models: &Models, parts: &WindowParts, cx: &App) -> Walker {
    if run_in_progress(models, cx) {
        return Walker::Run;
    }
    if walk_is_open(parts, cx) || context.focused_panel.as_deref() == Some(crate::PANEL_RESULTS) {
        return Walker::Record;
    }
    if parts
        .run
        .borrow()
        .as_ref()
        .is_some_and(|panel| panel.read(cx).replay().is_some())
    {
        return Walker::Replay;
    }
    Walker::Nothing
}

/// Why the confirmation of a pack change was not shown.
enum PromptFailure {
    Spec(hbs_ui::modal::ModalError),
    NoWindow,
    Shell(hbs_shell::ShellError),
}

impl crate::notices::NoticeError for PromptFailure {
    fn notice_text(&self, lang: hbs_ui::UiLanguage) -> String {
        match self {
            PromptFailure::Spec(error) => error.notice_text(lang),
            PromptFailure::NoWindow => lang
                .label("No pack confirmation window", "팩 확인 창 없음")
                .to_owned(),
            PromptFailure::Shell(error) => error.notice_text(lang),
        }
    }
}
fn operation(id: &str) -> Option<D> {
    let pos = hbs_shell::DEBUG_COMMANDS
        .iter()
        .position(|(_, key, _)| *key == id)?;
    [
        Some(D::Continue),
        Some(D::Pause),
        None,
        Some(D::StepOver),
        Some(D::StepIn),
        Some(D::StepOut),
    ][pos]
}
pub(super) fn availability(
    id: &str,
    context: &CommandContext,
    models: &Models,
    parts: &WindowParts,
    fixed: &Fixed,
    cx: &App,
) -> Option<Availability> {
    if !commands().any(|(key, _)| key == id) {
        return None;
    }
    let unavailable = |english: &'static str, korean: &'static str| {
        Availability::Unavailable(
            hbs_shell::OneLine::bilingual(english, korean).unwrap_or_else(|| fixed.pending.clone()),
        )
    };
    if id == PACKS {
        return Some(if models.registries().is_some() {
            Availability::Available
        } else {
            Availability::Unavailable(fixed.no_packs.clone())
        });
    }
    if id == MONITOR {
        return Some(Availability::Available);
    }
    // The reason the results panel's off button gives, as for FX-RES's exports (FR-GAP-17).
    if id == RESULTS_EXPORT_LINES {
        let why = match parts.results.borrow().as_ref() {
            Some(view) => view
                .read(cx)
                .action_reason(hbs_view_results::RecordAction::ExportLines),
            None => Some(UiPhrase::new("no record selected", "고른 기록 없음")),
        };
        return Some(why.map_or(Availability::Available, |why| {
            unavailable(why.english, why.korean)
        }));
    }
    if id == hbs_shell::DEBUG_COMMANDS[2].1 {
        return Some(
            if context
                .active_subview
                .as_ref()
                .is_some_and(|v| v.as_str() == crate::SUBVIEW_SOURCE)
                && context
                    .active_tab
                    .as_ref()
                    .is_some_and(|tab| matches!(parts.tab_kind(tab), Some(TabViews::Script)))
            {
                Availability::Available
            } else {
                unavailable("no source test tab", "원문 테스트 탭 없음")
            },
        );
    }
    let command = operation(id)?;
    let walking = walker(context, models, parts, cx);
    if walking == Walker::Record {
        let point = parts
            .results
            .borrow()
            .as_ref()
            .and_then(|p| p.read(cx).frame().position);
        return Some(
            if point.is_some_and(|p| p.place != RecordedPlace::End) && command != D::Pause {
                Availability::Available
            } else {
                unavailable("no record position to step to", "진행할 기록 위치 없음")
            },
        );
    }
    // The plan replay's own answer: on, or off with its reason (`낡음`, `계획 끝`, ...).
    if walking == Walker::Replay {
        let replay = parts
            .run
            .borrow()
            .as_ref()
            .and_then(|panel| panel.read(cx).replay());
        return Some(match replay.as_ref().map(|r| r.action(command)) {
            Some(hbs_view_run::ActionState::Enabled) => Availability::Available,
            Some(hbs_view_run::ActionState::Unavailable(reason)) => Availability::Unavailable(
                hbs_shell::OneLine::new(crate::status::one_line(reason))
                    .unwrap_or_else(|| fixed.pending.clone()),
            ),
            None => Availability::Unavailable(fixed.pending.clone()),
        });
    }
    Some(
        if walking == Walker::Run
            && models
                .runs
                .read(cx)
                .snapshot()
                .current
                .as_ref()
                .is_some_and(|r| r.debug_action(command).is_ok())
        {
            Availability::Available
        } else {
            unavailable(
                "not possible at the current debug position",
                "현재 디버그 위치에서 할 수 없는 동작",
            )
        },
    )
}
impl Assembly {
    pub fn monitor_panel(&self) -> Option<Entity<hbs_view_monitor::MonitorPanel>> {
        self.parts.monitor.borrow().clone()
    }
    pub fn packs_panel(&self) -> Option<Entity<hbs_view_packs::PacksPanel>> {
        self.parts.packs.borrow().clone()
    }
    pub(super) fn stage5_command(
        &mut self,
        id: &str,
        context: &CommandContext,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if !commands().any(|(key, _)| key == id) {
            return false;
        }
        if id == MONITOR || id == PACKS {
            if let Some(shell) = self.shell.clone()
                && let Err(e) = shell.update(cx, |s, cx| s.activate_panel(id, true, w, cx))
            {
                self.error_notice(NoticeLevel::Warning, &e, cx);
            }
            return true;
        }
        if id == RESULTS_EXPORT_LINES {
            // What the results panel's button does; a refusal is the button's notice, under the
            // command's title as FX-RES's exports give it.
            let done = self.results_view().map(|view| {
                view.update(cx, |v, cx| {
                    v.perform(hbs_view_results::RecordAction::ExportLines, cx)
                })
            });
            if let Some(Err(error)) = done {
                self.translated_notice(
                    NoticeLevel::Warning,
                    |lang| {
                        crate::text::command_failed_text(
                            RESULTS_EXPORT_LINES_TITLE.text(lang),
                            &error.text_in(lang),
                        )
                    },
                    cx,
                );
            }
            return true;
        }
        let result = if id == hbs_shell::DEBUG_COMMANDS[2].1 {
            context
                .active_tab
                .as_ref()
                .filter(|t| {
                    self.shell
                        .as_ref()
                        .and_then(|s| s.read(cx).subview(t))
                        .is_some_and(|v| v.as_str() == crate::SUBVIEW_SOURCE)
                })
                .and_then(|t| self.source_view(t))
                .ok_or(StageFailure::NoSourceEditor)
                .and_then(|view| {
                    view.update(cx, |v, cx| v.toggle_current_breakpoint(cx))
                        .map_err(StageFailure::Breakpoint)
                })
        } else if let Some(cmd) = operation(id) {
            match walker(context, &self.models, &self.parts, cx) {
                Walker::Record => self
                    .results_view()
                    .ok_or(StageFailure::NoRecord)
                    .and_then(|v| {
                        v.update(cx, |v, cx| v.record_command(cmd, cx))
                            .map_err(StageFailure::Results)
                    }),
                Walker::Replay => self.run_panel().ok_or(StageFailure::NoRun).and_then(|v| {
                    v.update(cx, |v, cx| v.replay_command(cmd, cx))
                        .map_err(StageFailure::Run)
                }),
                Walker::Run | Walker::Nothing => {
                    self.run_panel().ok_or(StageFailure::NoRun).and_then(|v| {
                        v.update(cx, |v, cx| v.debug_command(cmd, cx))
                            .map_err(StageFailure::Run)
                    })
                }
            }
        } else {
            return false;
        };
        if let Err(e) = result {
            self.error_notice(NoticeLevel::Warning, &e, cx);
        }
        true
    }
    /// Opens a plan replay of the document of `tab` (FX-REPLAY; `hbs_debug.md` 4.2): on the plan
    /// the workspace made of its current analysis, with the tests of its debug selection and the
    /// breakpoints its documents resolve to against that plan (the same as a debug run's,
    /// `BreakpointBasis`). No engine starts. The plan and the replay's index are made on the
    /// background executor; the run panel then holds the replay at its first place.
    pub(super) fn open_plan_replay(
        &mut self,
        tab: Option<&hbs_shell::TabId>,
        cx: &mut Context<Self>,
    ) -> Result<(), StageFailure> {
        let document = tab
            .and_then(|tab| self.document_of(tab))
            .ok_or(StageFailure::NoSourceEditor)?;
        self.open_plan_replay_of(
            document,
            |this, opened, cx| {
                if let Err(why) = opened {
                    this.error_notice(NoticeLevel::Warning, &why, cx);
                }
            },
            cx,
        )
    }
    /// Opens the plan replay of `document` as the debug key on its tab does (`replay_plan`,
    /// contract 59, 3.3, gives the document by its file): `Err` when it cannot start, else `done`
    /// says whether the run panel took the replay once its plan was made.
    pub(super) fn open_plan_replay_of(
        &mut self,
        document: DocumentId,
        done: impl FnOnce(&mut Self, Result<(), StageFailure>, &mut Context<Self>) + 'static,
        cx: &mut Context<Self>,
    ) -> Result<(), StageFailure> {
        use hbs_workspace::{BreakpointBasis, BreakpointError, RunInputsState};
        let refuse = |why| Err(StageFailure::Replay(why));
        let panel = self.run_panel().ok_or(StageFailure::NoRun)?;
        if self.runtime.replay_opening {
            return refuse(ReplayRefusal::Opening);
        }
        let Some(analysis) = self.models.analysis().cloned() else {
            return refuse(ReplayRefusal::Breakpoint(BreakpointError::NoPlan));
        };
        let (published, inputs, now) = {
            let analysis = analysis.read(cx);
            (
                analysis.snapshot(document),
                analysis.run_inputs(document),
                analysis.now(document),
            )
        };
        let Some(published) = published else {
            return refuse(ReplayRefusal::Searching);
        };
        let saved = match inputs {
            RunInputsState::Ready(saved) => saved,
            RunInputsState::Unavailable(reason) => return refuse(ReplayRefusal::Inputs(reason)),
        };
        // The plan of the analysis that holds now: a stale one is no current plan.
        let current = now.is_some_and(|now| {
            hbs_workspace::freshness(&published.key, &now)
                .iter()
                .all(|f| *f == hbs_workspace::Freshness::Current)
        });
        if !current {
            return refuse(ReplayRefusal::Breakpoint(BreakpointError::Stale));
        }
        let Some(plan) = published.plan.clone() else {
            return refuse(ReplayRefusal::Breakpoint(BreakpointError::NoPlan));
        };
        let documents = self.models.documents.read(cx);
        let selection = documents.debug_scope(document).cloned().unwrap_or_default();
        let basis = Arc::new(BreakpointBasis {
            analysis: published.clone(),
            saved: saved.clone(),
            selection: selection.clone(),
        });
        let marked = basis.capture(documents);
        // The replay's basis: the open documents of the plan's files, by their numbers in the
        // plan's files (the root, then the files its imports reach, in `script_paths`' order).
        let files: Arc<[(DocumentId, u32, hbs_text::Revision)]> = documents
            .ids()
            .into_iter()
            .filter_map(|id| {
                let file = if id == document {
                    0
                } else {
                    let path = documents.document_file(id)?;
                    let at = saved
                        .script_paths
                        .iter()
                        .position(|p| p.as_deref() == Some(path.as_ref()))?;
                    u32::try_from(at).ok().filter(|at| *at != 0)?
                };
                Some((id, file, documents.snapshot(id)?.revision))
            })
            .collect();
        let inputs: Arc<[(hbs_schema::Digest, Arc<std::path::Path>)]> =
            std::iter::once(&saved.test)
                .chain(saved.files.iter())
                .chain(saved.profile_chain.iter())
                .map(|input| (input.digest.clone(), input.path.clone()))
                .collect();
        let key = published.key;
        let numbered = files.clone();
        let work = cx.background_spawn(async move {
            let resolved = basis.resolve(marked)?;
            let selected = hbs_plan::selected_tests(&plan, &selection);
            let runnable = hbs_plan::Plan::clone(&plan)
                .into_runnable()
                .map_err(|_| BreakpointError::NoPlan)?
                .with_selected(selected)
                .map_err(|_| BreakpointError::NoPlan)?;
            let basis = hbs_runs::debug::Basis {
                documents: numbered
                    .iter()
                    .map(|(_, file, rev)| (*file, *rev))
                    .collect(),
            };
            hbs_runs::debug::Replay::start_at_nodes(Arc::new(runnable), basis, &resolved.steps)
                .map(|replay| (replay, resolved.lost))
                .map_err(BreakpointError::Resolution)
        });
        self.runtime.replay_opening = true;
        cx.spawn(async move |this, cx| {
            let replay = work.await;
            let _ = this.update(cx, |this, cx| {
                this.runtime.replay_opening = false;
                let started =
                    replay
                        .map_err(ReplayRefusal::Breakpoint)
                        .and_then(|(replay, lost)| {
                            panel
                                .update(cx, |panel, cx| {
                                    panel.start_replay(
                                        hbs_view_run::ReplayStart {
                                            document,
                                            key,
                                            replay,
                                            files,
                                            inputs,
                                            lost,
                                        },
                                        cx,
                                    )
                                })
                                .map_err(ReplayRefusal::Panel)
                        });
                done(this, started.map_err(StageFailure::Replay), cx);
            });
        })
        .detach();
        Ok(())
    }
    pub(super) fn stage5_events(
        &self,
        shell: &Entity<Shell>,
        cx: &mut Context<Self>,
    ) -> Vec<Subscription> {
        let mut subs = vec![
            cx.subscribe(shell, |v, _, _: &hbs_shell::LayoutChanged, cx| {
                v.stage5_layout(cx)
            }),
            cx.subscribe(
                &self.models.project,
                |v, _, _: &hbs_workspace::ProjectEvent, cx| v.registry_inputs(cx),
            ),
        ];
        if let Some(reg) = self.models.registries() {
            subs.push(
                cx.subscribe(reg, |v, _, _: &hbs_workspace::RegistryEvent, cx| {
                    v.registry_inputs(cx)
                }),
            );
        }
        if let Some(panel) = self.monitor_panel() {
            subs.push(
                cx.subscribe(&panel, |v, _, e: &hbs_view_monitor::ScopeRequest, cx| {
                    v.inspect_with_scope(true, Some(e.0.clone()), cx)
                }),
            );
            // FX-SIMMON: the app shows a monitor, so its simulated runs subscribe theirs; the
            // monitor learns of each run what only the runs model and the plan know.
            self.models
                .runs
                .update(cx, |runs, _| runs.subscribe_run_monitors());
            subs.push(
                cx.subscribe(&self.models.runs, |v, _, e: &hbs_runs::RunsEvent, cx| {
                    if let hbs_runs::RunsEvent::Changed(_) = e {
                        v.monitor_run(cx)
                    }
                }),
            );
        }
        if let Some(panel) = self.packs_panel() {
            // Package UXR-W3O: a conformance test is off while a run is in progress.
            subs.push(
                cx.subscribe(&self.models.runs, |v, _, e: &hbs_runs::RunsEvent, cx| {
                    if let hbs_runs::RunsEvent::Changed(_) = e {
                        v.packs_run(cx)
                    }
                }),
            );
            // Package UXR-W3H: the wizard's template answers and the allow flow's id field.
            subs.push(
                cx.subscribe(&panel, |v, _, e: &hbs_view_packs::TemplateAnswer, cx| {
                    v.template_answered(e, cx)
                }),
            );
            subs.push(
                cx.subscribe(&panel, |v, _, _: &hbs_view_packs::AllowReady, cx| {
                    v.allow_ready(cx)
                }),
            );
            subs.push(
                cx.subscribe(&panel, |v, p, e: &hbs_view_packs::PackConfirmation, cx| {
                    let pair = |words: UiPhrase| [words.english.into(), words.korean.into()];
                    // Both languages of the panel's title and details: the open prompt follows
                    // a language change (review I9).
                    let spec = hbs_ui::modal::ModalSpec::bilingual(
                        e.title.clone(),
                        pair(UiPhrase::new(
                            "Apply this change to the pack?",
                            "이 팩에 적용할까요?",
                        )),
                        Some(e.text.clone()),
                        vec![pair(UiPhrase::new("Cancel", "취소")), e.title.clone()],
                        0,
                        0,
                    );
                    let result = spec.map_err(PromptFailure::Spec).and_then(|spec| {
                        v.in_main_window(cx, |s, w, cx| {
                            s.update(cx, |s, cx| s.open_prompt(e.id(), spec, w, cx))
                        })
                        .ok_or(PromptFailure::NoWindow)
                        .and_then(|r| r.map_err(PromptFailure::Shell))
                    });
                    if let Err(reason) = result {
                        p.update(cx, |p, cx| p.resolve_confirmation(e, false, cx));
                        v.error_notice(NoticeLevel::Warning, &reason, cx);
                    }
                }),
            );
        }
        subs
    }
    pub(super) fn stage5_layout(&self, cx: &mut Context<Self>) {
        let Some(shell) = &self.shell else {
            return;
        };
        let shell = shell.read(cx);
        let bottom = Region::Bottom.index();
        let state = &shell.state().regions[bottom];
        let visible = state.open && shell.layout().regions[bottom].is_some();
        if let Some(p) = self.monitor_panel() {
            let visible = visible && state.active_panel.as_deref() == Some(MONITOR);
            self.in_main_window(cx, |_, w, cx| {
                p.update(cx, |p, cx| p.set_visible(visible, w, cx))
            });
        }
    }
    /// What the monitor learns of the current simulation run (FX-SIMMON): its engine session
    /// and id, the station's next run monitor number at its start (MON-FIX2), the roles of its
    /// plan with their types (found once per run of the runs model, from the open document of its
    /// test file whose plan is the run's own bytes, as the loop rounds are), and its state in the
    /// run's words. A bench run's values are its connection's: no facts, and the simulation run's
    /// facts stay. A simulation run without an engine id yet (its start has no answer) has none
    /// known: the ended run's facts stay with its values only (MON-FIX2: the next run's id can be
    /// the ended run's in the same engine session).
    fn monitor_run(&mut self, cx: &mut Context<Self>) {
        let Some(panel) = self.monitor_panel() else {
            return;
        };
        let snapshot = self.models.runs.read(cx).snapshot();
        let Some(run) = snapshot
            .current
            .as_deref()
            .filter(|run| run.request.target == hbs_runs::RunTarget::Simulated)
        else {
            return;
        };
        let facts = run.engine_run.clone().map(|engine_run| {
            let roles = match &self.runtime.monitor_roles {
                Some((known, roles)) if *known == run.id => roles.clone(),
                _ => {
                    let roles = self.plan_roles(&run.request, cx);
                    self.runtime.monitor_roles = Some((run.id, roles.clone()));
                    roles
                }
            };
            hbs_view_monitor::RunFacts {
                generation: run.generation,
                run: engine_run,
                monitor_from: run.monitor_from,
                roles,
                state: Some(run_state(run)),
            }
        });
        self.in_main_window(cx, |_, w, cx| {
            panel.update(cx, |p, cx| p.set_run(facts, w, cx))
        });
    }
    /// The roles and types of the plan of the open document of the run's test file, when that
    /// plan is of the run's own bytes (its first file is the run's test file digest).
    fn plan_roles(&self, request: &hbs_runs::RunRequest, cx: &App) -> Option<RunRoles> {
        let documents = self.models.documents.read(cx);
        let id = documents.ids().into_iter().find(|id| {
            documents
                .snapshot(*id)
                .is_some_and(|d| d.path == request.file.path)
        })?;
        let analysis = self.models.analysis()?.read(cx).snapshot(id)?;
        let plan = analysis.plan.as_ref()?;
        if plan.files().first() != Some(&request.file.digest) {
            return None;
        }
        Some(
            plan.roles()
                .iter()
                .map(|r| (r.role.clone(), r.type_id.clone()))
                .collect(),
        )
    }
    /// The registry and the run folder the monitor works with, and the same registry for the run
    /// panel (FU-RUN2): the run panel names a bench value's verification level by the capability
    /// the registry puts its reading in, as the monitor does. Called when the window is built and
    /// on every project and registry event; a registry that is not ready gives both none.
    pub(super) fn registry_inputs(&self, cx: &mut Context<Self>) {
        let project = self.models.project.read(cx).state();
        let (reg, out) = self
            .models
            .registries()
            .and_then(|r| match &*r.read(cx).state() {
                hbs_workspace::RegistryState::Ready(ready) => Some((
                    Some(Arc::new(ready.snapshot().clone())),
                    folder_root(&project).and_then(|p| hbs_workspace::run_folder(p, ready)),
                )),
                _ => None,
            })
            .unwrap_or_default();
        if let Some(panel) = self.run_panel() {
            panel.update(cx, |p, cx| p.set_registry(reg.clone(), cx));
        }
        let Some(panel) = self.monitor_panel() else {
            return;
        };
        self.in_main_window(cx, |_, w, cx| {
            panel.update(cx, |p, cx| p.set_inputs(reg, out, w, cx))
        });
    }
}

#[cfg(test)]
mod failure_words {
    //! The notices of stage 5 that a windowless run of the assembly does not reach (the pack
    //! confirmation needs a main window to be shown in), in both languages (S7-LANG2).
    use super::{PromptFailure, StageFailure};
    use crate::notices::NoticeError;
    use hbs_ui::UiLanguage::{English, Korean};

    /// Catches a stage-5 notice of the assembly's own words in one language only, and the
    /// English of `고른 기록 없음` other than the glossary's and `ux.md` 3's `No record selected`
    /// (package BB3-FIX-TAIL: it was `No record chosen`).
    #[test]
    fn the_stage_five_notices_are_in_both_languages() {
        let cases: [(&dyn NoticeError, &str, &str); 4] = [
            (
                &PromptFailure::NoWindow,
                "No pack confirmation window",
                "팩 확인 창 없음",
            ),
            (
                &StageFailure::NoSourceEditor,
                "No source editor",
                "원문 편집기 없음",
            ),
            (
                &StageFailure::NoRecord,
                "No record selected",
                "고른 기록 없음",
            ),
            (&StageFailure::NoRun, "No active run", "진행 중인 실행 없음"),
        ];
        for (failure, english, korean) in cases {
            assert_eq!(failure.notice_text(English), english);
            assert_eq!(failure.notice_text(Korean), korean);
        }
    }

    /// FX-REPLAY: a plan replay that does not open says why in the window's language, named as
    /// the replay and in the fixed form `쓸 수 없음(이유)`. Catches a refusal in one language
    /// only, and one without the replay's name.
    #[test]
    fn a_plan_replay_that_does_not_open_says_why_in_both_languages() {
        use super::ReplayRefusal;
        use hbs_workspace::{BreakpointError, RunInputsReason};
        let cases = [
            (
                StageFailure::Replay(ReplayRefusal::Opening),
                "Plan replay: Unavailable (plan replay opening)",
                "계획 재생: 쓸 수 없음(계획 재생을 여는 중)",
            ),
            (
                StageFailure::Replay(ReplayRefusal::Searching),
                "Plan replay: Unavailable (searching)",
                "계획 재생: 쓸 수 없음(찾는 중)",
            ),
            (
                StageFailure::Replay(ReplayRefusal::Inputs(RunInputsReason::NoDutProfile)),
                "Plan replay: Unavailable (no DUT profile selected)",
                "계획 재생: 쓸 수 없음(DUT 프로필을 고르지 않음)",
            ),
            (
                StageFailure::Replay(ReplayRefusal::Breakpoint(BreakpointError::NoPlan)),
                "Plan replay: Unavailable (no runnable plan)",
                "계획 재생: 쓸 수 없음(실행 가능한 계획 없음)",
            ),
        ];
        for (failure, english, korean) in cases {
            assert_eq!(failure.notice_text(English), english);
            assert_eq!(failure.notice_text(Korean), korean);
        }
    }

    /// FX-REPLAY: the words of the replay's place in a document's views are the position word
    /// and the line, or the position word and `낡음`, in both languages (`ux.md` 3). Catches a
    /// place word other than `계획` and a stale place that keeps its line.
    #[test]
    fn the_replay_place_words_are_the_plan_position_word() {
        let current = super::super::live_line::plan_words(Some(12));
        assert_eq!(
            (current.english.as_str(), current.korean.as_str()),
            ("Plan · line 12", "계획 · 12줄")
        );
        let stale = super::super::live_line::plan_words(None);
        assert_eq!(
            (stale.english.as_str(), stale.korean.as_str()),
            ("Plan · Stale", "계획 · 낡음")
        );
    }
}
