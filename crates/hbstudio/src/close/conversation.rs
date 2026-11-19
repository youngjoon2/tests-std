//! Conversation teardown starts only after the document close decision.
use super::*;
use hbs_project::conversation::{Stage, agent, close_summary};

const WAIT: &str = "기다리기";
const LEAVE: &str = "기다리지 않고 닫기";
const WAIT_DETAIL: &str = "대화를 닫는 중입니다. 정리 결과를 아직 모릅니다. 기다리지 않고 닫으면 정리 결과를 확인하지 않고 창을 닫습니다.";
const MISSING_REPORT: &str = "닫기 결과 제공 안 됨(정리 완료 아님)";

impl CloseGuard {
    /// True preserves synchronous closing for a conversation that is not live.
    pub(super) fn close_conversation(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        match self.conversation.read(cx).snapshot().stage {
            Stage::Closed | Stage::Unavailable(_) | Stage::Ended | Stage::OpenFailed(_) => {
                self.phase = Phase::Closed;
                return true;
            }
            Stage::Opening | Stage::Open | Stage::Unusable => {
                if let Err(error) = self
                    .conversation
                    .update(cx, |service, cx| service.close(cx))
                {
                    self.report_conversation(
                        &format!("대화 닫기 요청 실패: {error}\n정리 결과를 확인하지 못했습니다. 창을 닫지 않았습니다."),
                        false,
                        window,
                        cx,
                    );
                    return false;
                }
            }
            Stage::Closing => {}
        }
        self.phase = Phase::ConversationWaiting { prompt_open: false };
        self.conversation_changed(window, cx);
        false
    }

    pub(super) fn conversation_changed(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // If Ended arrives during the repeated-close prompt, its answer owns
        // the next transition. Never stack or replace an outstanding prompt.
        if !matches!(
            self.phase,
            Phase::ConversationWaiting { prompt_open: false }
        ) {
            return;
        }
        let snapshot = self.conversation.read(cx).snapshot();
        if !matches!(snapshot.stage, Stage::Ended) {
            return;
        }
        let detail = match &snapshot.close {
            Some(report) if needs_report(report) => Some(close_summary(report)),
            Some(_) => None,
            None => Some(MISSING_REPORT.to_owned()),
        };
        if let Some(detail) = detail {
            self.report_conversation(&detail, true, window, cx);
        } else {
            self.phase = Phase::Closed;
            window.remove_window();
        }
    }

    pub(super) fn repeat_conversation_close(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if matches!(self.conversation.read(cx).snapshot().stage, Stage::Ended) {
            self.conversation_changed(window, cx);
            return;
        }
        self.phase = Phase::ConversationWaiting { prompt_open: true };
        let response = window.prompt(
            PromptLevel::Warning,
            "대화 닫기를 기다리고 있습니다",
            Some(WAIT_DETAIL),
            &wait_buttons(),
            cx,
        );
        cx.spawn_in(window, async move |entity, cx| {
            let leave = matches!(response.await, Ok(1));
            let _ = entity.update_in(cx, |this, window, cx| {
                if !matches!(this.phase, Phase::ConversationWaiting { prompt_open: true }) {
                    return;
                }
                if leave {
                    this.phase = Phase::Closed;
                    window.remove_window();
                } else {
                    this.phase = Phase::ConversationWaiting { prompt_open: false };
                    this.conversation_changed(window, cx);
                }
            });
        })
        .detach();
    }

    fn report_conversation(
        &mut self,
        detail: &str,
        close_after: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.phase = Phase::ConversationReporting;
        let response = window.prompt(
            PromptLevel::Warning,
            "닫기 전 대화 정리 결과",
            Some(detail),
            &[PromptButton::ok("확인")],
            cx,
        );
        cx.spawn_in(window, async move |entity, cx| {
            let acknowledged = matches!(response.await, Ok(0));
            let _ = entity.update_in(cx, |this, window, _| {
                if !matches!(this.phase, Phase::ConversationReporting) {
                    return;
                }
                if close_after && acknowledged {
                    this.phase = Phase::Closed;
                    window.remove_window();
                } else if close_after {
                    // A dropped response is not acknowledgement. A new close
                    // request presents the unacknowledged report again.
                    this.phase = Phase::ConversationWaiting { prompt_open: false };
                } else {
                    this.phase = Phase::Idle;
                }
            });
        })
        .detach();
    }
}

fn wait_buttons() -> [PromptButton; 2] {
    [PromptButton::cancel(WAIT), PromptButton::new(LEAVE)]
}

fn needs_report(report: &agent::CloseReport) -> bool {
    fn uncertain<T, E>(step: &agent::Step<T, E>) -> bool {
        matches!(
            step,
            agent::Step::Finished(Err(_)) | agent::Step::ProcessNotReaped
        )
    }
    uncertain(&report.process)
        || uncertain(&report.preparation)
        // NotNeeded does not prove deletion of these reported paths.
        || !matches!(report.workspace, agent::Step::Finished(Ok(())))
        || !matches!(report.snapshot, agent::Step::Finished(Ok(())))
}
