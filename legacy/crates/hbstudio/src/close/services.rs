//! Event-driven teardown after the document close decision. No remote actions.
use super::*;
use hbs_project::{
    connection::ConnectionStatus,
    conversation::{Stage, agent, close_summary},
    run_control::ControlSnapshot,
};
use std::sync::Arc;

const WAIT_DETAIL: &str = "대화를 닫는 중입니다. 정리 결과를 아직 모릅니다. 기다리지 않고 닫으면 정리 결과를 확인하지 않고 창을 닫습니다.";
const RUN_DETAIL: &str = "보낸 조작의 응답을 받지 않은 채 닫습니다. 그 조작은 다시 보내지 않으며 다음 실행에서 결과 불명이나 이전 시도로 남을 수 있습니다.";
const MISSING_REPORT: &str = "닫기 결과 제공 안 됨(정리 완료 아님)";

enum ConversationEnd {
    Done,
    Waiting,
    Report(String),
    Rejected(String),
}

pub(super) struct ClosingServices {
    conversation: ConversationEnd,
    stop_requested: bool,
    // stop_observing queues work before publishing its prepared snapshot. The
    // pre-call snapshot cannot prove that the accepted local stop has finished.
    before_stop: Option<Arc<ControlSnapshot>>,
    report_snoozed: bool,
}

impl CloseGuard {
    pub(super) fn close_services(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let conversation = match self.conversation.read(cx).snapshot().stage {
            Stage::Closed | Stage::Unavailable(_) | Stage::Ended | Stage::OpenFailed(_) => {
                ConversationEnd::Done
            }
            Stage::Closing => ConversationEnd::Waiting,
            Stage::Opening | Stage::Open | Stage::Unusable => {
                match self
                    .conversation
                    .update(cx, |service, cx| service.close(cx))
                {
                    Ok(()) => ConversationEnd::Waiting,
                    Err(error) => {
                        let mut detail = format!(
                            "대화 닫기 요청 실패: {error}\n정리 결과를 확인하지 못했습니다(정리 완료 아님). 기다리지 않고 닫으면 정리 결과를 확인하지 않고 창을 닫습니다."
                        );
                        if let Some(opened) = &self.conversation.read(cx).snapshot().opened {
                            detail.push_str(&format!(
                                "\n작업공간 경로(제거 확인 안 됨): {}\n스냅샷 경로(제거 확인 안 됨): {}",
                                opened.workspace.display(),
                                opened.snapshot_path.display(),
                            ));
                        } else {
                            detail.push_str("\n작업공간·스냅샷 경로 제공 안 됨(제거 확인 안 됨)");
                        }
                        ConversationEnd::Rejected(detail)
                    }
                }
            }
        };
        let rejected = matches!(conversation, ConversationEnd::Rejected(_));
        self.services = Some(ClosingServices {
            conversation,
            stop_requested: false,
            before_stop: None,
            report_snoozed: false,
        });
        self.phase = Phase::ServicesWaiting { prompt_open: false };
        self.stop_run(cx);
        if rejected {
            self.repeat_services_close(window, cx);
        } else if self.ready(cx) {
            self.closed();
            return true;
        }
        false
    }

    fn stop_run(&mut self, cx: &mut Context<Self>) {
        let Some(closing) = &mut self.services else {
            return;
        };
        let snapshot = self.control.read(cx).snapshot().clone();
        if closing
            .before_stop
            .as_ref()
            .is_some_and(|old| !Arc::ptr_eq(old, &snapshot))
        {
            closing.before_stop = None;
        }
        // A connection in transition already prevents scheduling. Do not put
        // a local stop behind an unbounded connect/disconnect just to close.
        if closing.stop_requested
            || !matches!(
                self.connection.read(cx).snapshot().status,
                ConnectionStatus::Connected
            )
        {
            return;
        }
        // A pending Start can reject with NotWatching/InProgress. Retry only on
        // model publication, at the first point the public action allows it.
        // T122 r2 permits at most one automatic query before that publication.
        if self
            .control
            .update(cx, |service, cx| service.stop_observing(cx))
            .is_ok()
        {
            closing.stop_requested = true;
            closing.before_stop = Some(snapshot);
        }
    }

    fn run_waiting(&self, cx: &App) -> bool {
        self.services
            .as_ref()
            .is_some_and(|s| s.before_stop.is_some())
            || !self.control.read(cx).snapshot().operations.is_empty()
    }

    fn ready(&self, cx: &App) -> bool {
        !self.run_waiting(cx)
            && self
                .services
                .as_ref()
                .is_some_and(|s| matches!(s.conversation, ConversationEnd::Done))
    }

    pub(super) fn services_changed(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !matches!(
            self.phase,
            Phase::ServicesWaiting { .. } | Phase::ServicesReporting
        ) {
            return;
        }
        // Stopping observation must also happen while a choice/report is open.
        self.stop_run(cx);
        if let Some(closing) = &mut self.services
            && matches!(
                closing.conversation,
                ConversationEnd::Waiting | ConversationEnd::Rejected(_)
            )
        {
            let snapshot = self.conversation.read(cx).snapshot();
            if matches!(snapshot.stage, Stage::Ended) {
                closing.conversation = match &snapshot.close {
                    Some(report) if needs_report(report) => {
                        ConversationEnd::Report(close_summary(report))
                    }
                    Some(_) => ConversationEnd::Done,
                    None => ConversationEnd::Report(MISSING_REPORT.into()),
                };
            }
        }
        // The outstanding prompt owns the next transition. Never stack dialogs.
        if !matches!(self.phase, Phase::ServicesWaiting { prompt_open: false }) {
            return;
        }
        if self.ready(cx) {
            self.closed();
            window.remove_window();
        } else if !self.run_waiting(cx)
            && let Some(closing) = &self.services
            && !closing.report_snoozed
            && let ConversationEnd::Report(detail) = &closing.conversation
        {
            self.report_conversation(detail.clone(), window, cx);
        }
    }

    pub(super) fn repeat_services_close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(closing) = &mut self.services {
            closing.report_snoozed = false;
        }
        self.services_changed(window, cx);
        if !matches!(self.phase, Phase::ServicesWaiting { prompt_open: false }) {
            return;
        }
        let run_waiting = self.run_waiting(cx);
        let mut detail = String::new();
        let mut title = "실행 조작을 기다리고 있습니다";
        if let Some(closing) = &self.services {
            match &closing.conversation {
                ConversationEnd::Waiting => {
                    title = if run_waiting {
                        "대화 닫기와 실행 조작을 기다리고 있습니다"
                    } else {
                        "대화 닫기를 기다리고 있습니다"
                    };
                    detail.push_str(WAIT_DETAIL);
                }
                ConversationEnd::Report(report) => detail.push_str(report),
                ConversationEnd::Rejected(reason) => {
                    title = "대화 닫기 요청 실패";
                    detail.push_str(reason);
                }
                ConversationEnd::Done => {}
            }
        }
        if run_waiting {
            if !detail.is_empty() {
                detail.push_str("\n\n");
            }
            for operation in &self.control.read(cx).snapshot().operations {
                detail.push_str(&operation.description);
                detail.push('\n');
            }
            if self
                .services
                .as_ref()
                .is_some_and(|s| s.before_stop.is_some())
            {
                detail.push_str("관찰 멈춤 반영을 기다리는 중\n");
            }
            detail.push_str(RUN_DETAIL);
        }
        self.phase = Phase::ServicesWaiting { prompt_open: true };
        let response = window.prompt(
            PromptLevel::Warning,
            title,
            Some(&detail),
            &[
                PromptButton::cancel("기다리기"),
                PromptButton::new("기다리지 않고 닫기"),
            ],
            cx,
        );
        cx.spawn_in(window, async move |entity, cx| {
            let leave = matches!(response.await, Ok(1));
            let _ = entity.update_in(cx, |this, window, cx| {
                if !matches!(this.phase, Phase::ServicesWaiting { prompt_open: true }) {
                    return;
                }
                if leave {
                    this.closed();
                    window.remove_window();
                } else {
                    this.phase = Phase::ServicesWaiting { prompt_open: false };
                    this.services_changed(window, cx);
                }
            });
        })
        .detach();
    }

    fn report_conversation(&mut self, detail: String, window: &mut Window, cx: &mut Context<Self>) {
        self.phase = Phase::ServicesReporting;
        let response = window.prompt(
            PromptLevel::Warning,
            "닫기 전 대화 정리 결과",
            Some(&detail),
            &[PromptButton::ok("확인")],
            cx,
        );
        cx.spawn_in(window, async move |entity, cx| {
            let acknowledged = matches!(response.await, Ok(0));
            let _ = entity.update_in(cx, |this, window, cx| {
                if !matches!(this.phase, Phase::ServicesReporting) {
                    return;
                }
                if let Some(closing) = &mut this.services {
                    if acknowledged {
                        closing.conversation = ConversationEnd::Done;
                    }
                    closing.report_snoozed = !acknowledged;
                }
                this.phase = Phase::ServicesWaiting { prompt_open: false };
                if acknowledged {
                    this.services_changed(window, cx);
                }
            });
        })
        .detach();
    }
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
        || !matches!(report.workspace, agent::Step::Finished(Ok(())))
        || !matches!(report.snapshot, agent::Step::Finished(Ok(())))
}
