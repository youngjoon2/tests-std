use super::{
    Assembly, Models, folder_root,
    register::{Fixed, WindowParts},
    tabs::TabViews,
};
use crate::NoticeLevel;
use gpui::{App, Context, Entity, Subscription, Window};
use hbs_runs::debug::{DebugCommand as D, RecordedPlace};
use hbs_shell::{Availability, CommandContext, Region, Shell};
use hbs_ui::UiPhrase;
use std::sync::Arc;

pub(super) const PACKS: &str = "hbstudio.panel.packs";
pub(super) const MONITOR: &str = "hbstudio.panel.monitor";
/// The commands of stage 5 as `(id, title in both languages)`: the two panels and the
/// debugger's six (`hbs_shell::DEBUG_COMMANDS`).
pub(super) fn commands() -> impl Iterator<Item = (&'static str, UiPhrase)> {
    [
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
enum StageFailure {
    NoSourceEditor,
    NoRecord,
    NoRun,
    Breakpoint(hbs_workspace::BreakpointError),
    Results(hbs_view_results::ResultsViewError),
    Run(hbs_view_run::RunPanelError),
}

impl crate::notices::NoticeError for StageFailure {
    fn notice_text(&self, lang: hbs_ui::UiLanguage) -> String {
        match self {
            StageFailure::NoSourceEditor => lang
                .label("No source editor", "원문 편집기 없음")
                .to_owned(),
            StageFailure::NoRecord => lang.label("No record chosen", "고른 기록 없음").to_owned(),
            StageFailure::NoRun => hbs_schema::language::StatusWord::NoActiveRun
                .text(crate::text::model_language(lang))
                .to_owned(),
            StageFailure::Breakpoint(error) => error.message_in(crate::text::model_language(lang)),
            StageFailure::Results(error) => error.notice_text(lang),
            StageFailure::Run(error) => error.notice_text(lang),
        }
    }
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
    if id == hbs_shell::DEBUG_COMMANDS[2].1 {
        return Some(
            if context
                .active_subview
                .as_ref()
                .is_some_and(|v| v.as_str() == crate::SUBVIEW_SOURCE)
                && context.active_tab.as_ref().is_some_and(|tab| {
                    matches!(parts.subviews.borrow().get(tab), Some(TabViews::Script))
                })
            {
                Availability::Available
            } else {
                unavailable("No source test tab", "원문 테스트 탭 없음")
            },
        );
    }
    let command = operation(id)?;
    if context.focused_panel.as_deref() == Some(crate::PANEL_RESULTS) {
        let point = parts
            .results
            .borrow()
            .as_ref()
            .and_then(|p| p.read(cx).frame().position);
        return Some(
            if point.is_some_and(|p| p.place != RecordedPlace::End) && command != D::Pause {
                Availability::Available
            } else {
                unavailable("No record position to step to", "진행할 기록 위치 없음")
            },
        );
    }
    Some(
        if models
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
                "Not possible at the current debug position",
                "현재 디버그 위치에서 쓸 수 없음",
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
            if context.focused_panel.as_deref() == Some(crate::PANEL_RESULTS) {
                self.results_view()
                    .ok_or(StageFailure::NoRecord)
                    .and_then(|v| {
                        v.update(cx, |v, cx| v.record_command(cmd, cx))
                            .map_err(StageFailure::Results)
                    })
            } else {
                self.run_panel().ok_or(StageFailure::NoRun).and_then(|v| {
                    v.update(cx, |v, cx| v.debug_command(cmd, cx))
                        .map_err(StageFailure::Run)
                })
            }
        } else {
            return false;
        };
        if let Err(e) = result {
            self.error_notice(NoticeLevel::Warning, &e, cx);
        }
        true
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
                |v, _, _: &hbs_workspace::ProjectEvent, cx| v.monitor_inputs(cx),
            ),
        ];
        if let Some(reg) = self.models.registries() {
            subs.push(
                cx.subscribe(reg, |v, _, _: &hbs_workspace::RegistryEvent, cx| {
                    v.monitor_inputs(cx)
                }),
            );
        }
        if let Some(panel) = self.monitor_panel() {
            subs.push(
                cx.subscribe(&panel, |v, _, e: &hbs_view_monitor::ScopeRequest, cx| {
                    v.inspect_with_scope(true, Some(e.0.clone()), cx)
                }),
            );
        }
        if let Some(panel) = self.packs_panel() {
            subs.push(
                cx.subscribe(&panel, |v, p, e: &hbs_view_packs::PackConfirmation, cx| {
                    let pair = |words: UiPhrase| [words.english.into(), words.korean.into()];
                    let spec = hbs_ui::modal::ModalSpec::bilingual(
                        [e.title.clone(), e.title.clone()],
                        pair(UiPhrase::new(
                            "Apply this change to the pack?",
                            "이 팩에 적용할까요?",
                        )),
                        Some([e.text.clone(), e.text.clone()]),
                        vec![
                            pair(UiPhrase::new("Cancel", "취소")),
                            [e.title.clone(), e.title.clone()],
                        ],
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
    pub(super) fn monitor_inputs(&self, cx: &mut Context<Self>) {
        let Some(panel) = self.monitor_panel() else {
            return;
        };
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

    /// Catches a stage-5 notice of the assembly's own words in one language only.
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
                "No record chosen",
                "고른 기록 없음",
            ),
            (&StageFailure::NoRun, "No active run", "진행 중인 실행 없음"),
        ];
        for (failure, english, korean) in cases {
            assert_eq!(failure.notice_text(English), english);
            assert_eq!(failure.notice_text(Korean), korean);
        }
    }
}
