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

use gpui::{App, Context, Window};
use hbs_shell::{Availability, CommandContext, OneLine};
use hbs_ui::{UiLanguage, UiPhrase};
use hbs_workspace::{DocumentId, FileKind, RunInputsReason, RunInputsState, Target};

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

/// The commands of this file as `(id, title in both languages)` (`hbs_keymap.md` 12.5).
pub(super) const COMMANDS: [(&str, UiPhrase); 3] = [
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
];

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

/// The test file a direct start runs, judged in `context` (`ux.md` 7 「직행 시작」): the
/// document and its path. The order is the reasons': the run panel's judgment first, then the
/// file, the DUT profile, the target.
pub(super) fn judge(
    context: &CommandContext,
    models: &Models,
    parts: &WindowParts,
    cx: &App,
) -> Result<(DocumentId, Arc<Path>), Refusal> {
    let panel = parts.run.borrow().clone().ok_or(Refusal::NoRunPanel)?;
    if let Some(words) = panel.read(cx).start_reason(cx) {
        return Err(Refusal::Busy(words));
    }
    let test = context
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
        .ok_or(Refusal::NotTestFile)?;
    let chosen = models.context.read(cx).snapshot();
    if chosen.dut.is_none() {
        return Err(Refusal::NoDutProfile);
    }
    if chosen.target.is_none() {
        return Err(Refusal::NoTarget);
    }
    Ok(test)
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
            DEBUG_START => self.direct_start(true, context, window, cx),
            RUN_WITHOUT_DEBUGGING => self.direct_start(false, context, window, cx),
            PLAN_REPLAY => {
                if let Err(why) = self.open_plan_replay(context.active_tab.as_ref(), cx) {
                    self.error_notice(NoticeLevel::Warning, &why, cx);
                }
            }
            _ => return false,
        }
        true
    }

    /// The direct start (`ux.md` 7 「직행 시작」), debug or not, of the active test file.
    fn direct_start(
        &mut self,
        debug: bool,
        context: &CommandContext,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let title = if debug { COMMANDS[0].1 } else { COMMANDS[1].1 };
        let (document, file) = match judge(context, &self.models, &self.parts, cx) {
            Ok(test) => test,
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
        let bench = self.models.context.read(cx).snapshot().target == Some(Target::Bench);
        let dirty = self
            .models
            .documents
            .read(cx)
            .snapshot(document)
            .is_some_and(|d| d.dirty);
        let unsaved = dirty
            || self.models.analysis().is_some_and(|analysis| {
                matches!(
                    analysis.read(cx).run_inputs(document),
                    RunInputsState::Unavailable(RunInputsReason::Unsaved(_))
                )
            });
        if bench || unsaved {
            // The run settings filled with the file (the active tab's), the target the status
            // bar holds and the debug choice: the person's [시작] or [저장하고 실행] there starts.
            self.open_run_settings(context.active_tab.as_ref(), window, cx);
            if let Some((view, _)) = &self.runtime.dialog {
                view.update(cx, |view, cx| view.set_debug(debug, cx));
            }
            return;
        }
        let Some(panel) = self.run_panel() else {
            return;
        };
        if let Err(error) = panel.update(cx, |panel, cx| panel.start_direct(file, debug, cx)) {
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

    /// The next action of a direct start's refusal now, for the notice of its key or its entry:
    /// `None` for another command or a reason without one.
    pub(super) fn direct_next_action(&self, id: &str, cx: &App) -> Option<NextAction> {
        if !matches!(id, DEBUG_START | RUN_WITHOUT_DEBUGGING) {
            return None;
        }
        let context = self
            .shell
            .as_ref()
            .map(|shell| shell.read(cx).command_context())
            .unwrap_or_default();
        judge(&context, &self.models, &self.parts, cx)
            .err()
            .and_then(|refusal| refusal.next_action())
    }
}
