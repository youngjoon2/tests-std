//! Captions are product text. Bodies retain the user's or the agent's spelling.
use super::{ConversationSnapshot, acp};
use gpui::SharedString;

pub use hbs_schema::language::Phrase as Caption;
use hbs_schema::language::StatusWord;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConversationRow {
    pub caption: Caption,
    pub body: SharedString,
    /// The host's words of the row in both languages, when the host wrote it (`body` is their
    /// English); `None` for the person's and the agent's words, which stay as written.
    pub(super) host: Option<super::HostMessage>,
    pub(super) stream: Option<MessageSource>,
    pub(super) turn: u64,
    /// The `toolCallId` of the tool call or permission request the row reports, if any.
    pub(super) tool_call: Option<SharedString>,
}
impl ConversationRow {
    /// The tool call this row reports (its report, content or permission request): the place
    /// of that tool in the history, where its pending permission card is drawn (ux 8.1).
    pub fn tool_call(&self) -> Option<&str> {
        self.tool_call.as_deref()
    }
    pub fn body_in(&self, lang: super::Language) -> &SharedString {
        self.host
            .as_ref()
            .map_or(&self.body, |message| message.shared(lang))
    }
    fn bytes(&self) -> usize {
        self.host
            .as_ref()
            .map_or(self.body.len(), super::HostMessage::bytes)
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct MessageSource {
    turn: u64,
    speaker: acp::Speaker,
    id: Option<String>,
    omitted: bool,
}

pub(super) const USER: Caption = Caption::new("You", "나");
pub(super) const CANCEL_REQUESTED: Caption = Caption::new("Cancellation requested", "취소 요청됨");
const REPORT: Caption = Caption::new("Agent report", "에이전트 보고");
pub(super) const UNKNOWN: Caption = StatusWord::ValueUnknownToThisVersion.phrase();
const DIFF: Caption = Caption::new("Agent report · Diff", "에이전트 보고 · 비교");
const NEW_FILE: Caption = Caption::new("Agent report · New file", "에이전트 보고 · 새 파일");
const PERMISSION: Caption = Caption::new("Permission", "권한");
/// The caption of the person's answer to a permission request (ADR 0072).
pub(super) const PERMISSION_ANSWERED: Caption = Caption::new("Permission answered", "권한 답함");
const AGENT_STDERR: Caption = Caption::new("Agent stderr", "에이전트 표준 오류");
const TRANSPORT_ERROR: Caption = Caption::new("Transport error", "통신 오류");

pub(super) fn stop(reason: &acp::StopReason) -> Caption {
    match reason {
        acp::StopReason::EndTurn => Caption::new("Turn finished", "턴 끝"),
        acp::StopReason::Cancelled => Caption::new("Cancelled", "취소됨"),
        acp::StopReason::MaxTokens => Caption::new("Token limit", "토큰 한도"),
        acp::StopReason::MaxTurnRequests => Caption::new("Turn request limit", "턴 요청 한도"),
        acp::StopReason::Refusal => Caption::new("Refused", "거절"),
        acp::StopReason::Unknown(_) => UNKNOWN,
    }
}
/// The history rows a conversation keeps; its operation cards keep the same bound.
pub(crate) const MAX_ROWS: usize = 256;
const MAX_BYTES: usize = 2 * 1024 * 1024;
impl ConversationSnapshot {
    pub(super) fn row(&mut self, caption: Caption, body: impl Into<SharedString>) {
        self.store_row(caption, body.into(), None, None);
    }
    /// A row that reports the tool call `tool`.
    fn tool_row(&mut self, tool: &str, caption: Caption, body: impl Into<SharedString>) {
        self.store_row(caption, body.into(), None, Some(tool.to_owned().into()));
    }
    /// The person's answer to the permission request of the tool call `tool`: the agent's name
    /// of the chosen option, or `거부` / `Rejected` for a rejection without one (ADR 0072: the
    /// history keeps each request and its decision).
    pub(super) fn answered(&mut self, tool: &str, choice: Option<SharedString>) {
        let tool = Some(SharedString::from(tool.to_owned()));
        match choice {
            Some(name) => self.store_row(PERMISSION_ANSWERED, name, None, tool),
            None => {
                let message = super::HostMessage::new(Caption::new("Rejected", "거부"));
                let body = message.shared(super::Language::English).clone();
                self.store_row(PERMISSION_ANSWERED, body, Some(message), tool);
            }
        }
    }
    pub(super) fn host_row(&mut self, caption: Caption, message: super::HostMessage) {
        let body = message.shared(super::Language::English).clone();
        self.store_row(caption, body, Some(message), None);
    }
    fn store_row(
        &mut self,
        caption: Caption,
        body: SharedString,
        host: Option<super::HostMessage>,
        tool_call: Option<SharedString>,
    ) {
        let bytes = host.as_ref().map_or(body.len(), super::HostMessage::bytes);
        if bytes > MAX_BYTES {
            self.dropped_rows = self.dropped_rows.saturating_add(1);
            return;
        }
        let rows = std::sync::Arc::make_mut(&mut self.rows);
        while rows.len() >= MAX_ROWS || self.retained_bytes + bytes > MAX_BYTES {
            let Some(previous) = rows.pop_front() else {
                break;
            };
            self.retained_bytes -= previous.bytes();
            self.dropped_rows = self.dropped_rows.saturating_add(1);
        }
        self.retained_bytes += bytes;
        rows.push_back(ConversationRow {
            caption,
            body,
            host,
            stream: None,
            turn: self.message_turn,
            tool_call,
        });
    }
    fn message_chunk(&mut self, chunk: &acp::MessageChunk, provider: &'static str) {
        let caption = match chunk.speaker {
            acp::Speaker::User => USER,
            acp::Speaker::Agent if !provider.is_empty() => Caption::new(provider, provider),
            acp::Speaker::Agent => StatusWord::Unknown.phrase(),
            acp::Speaker::Thought => Caption::new("Agent thought", "에이전트 생각"),
        };
        let acp::ContentBlock::Text(text) = &chunk.content else {
            self.block(None, caption, &chunk.content);
            return;
        };
        let turn = self.message_turn;
        let source = |row: &ConversationRow| {
            row.stream.as_ref().is_some_and(|s| {
                s.turn == turn && s.speaker == chunk.speaker && s.id == chunk.message_id
            })
        };
        let find = |rows: &std::collections::VecDeque<ConversationRow>| {
            if chunk.message_id.is_some() {
                rows.iter().rposition(source)
            } else {
                rows.back().filter(|r| source(r)).map(|_| rows.len() - 1)
            }
        };
        let own = find(&self.rows).map_or(0, |index| self.rows[index].body.len());
        while own.saturating_add(text.len()) <= MAX_BYTES
            && self.retained_bytes.saturating_add(text.len()) > MAX_BYTES
            && self
                .rows
                .front()
                .is_some_and(|r| r.turn != self.message_turn)
        {
            if let Some(previous) = std::sync::Arc::make_mut(&mut self.rows).pop_front() {
                self.retained_bytes -= previous.bytes();
                self.dropped_rows = self.dropped_rows.saturating_add(1);
            }
        }
        let index = find(&self.rows);
        let omitted_caption = Caption::new(
            "Message omitted (history size limit)",
            "메시지 생략(대화 크기 한도)",
        );
        if let Some(index) = index {
            let row = &mut std::sync::Arc::make_mut(&mut self.rows)[index];
            let Some(stream) = &mut row.stream else {
                return;
            };
            if stream.omitted {
                return;
            }
            if self.retained_bytes.saturating_add(text.len()) > MAX_BYTES {
                self.retained_bytes -= row.body.len();
                row.body = "".into();
                row.caption = omitted_caption;
                stream.omitted = true;
                self.dropped_rows = self.dropped_rows.saturating_add(1);
                return;
            }
            let mut joined = String::with_capacity(row.body.len() + text.len());
            joined.push_str(&row.body);
            joined.push_str(text);
            self.retained_bytes += text.len();
            row.body = joined.into();
            return;
        }
        let omitted = self.retained_bytes.saturating_add(text.len()) > MAX_BYTES;
        if omitted {
            self.row(omitted_caption, "");
            self.dropped_rows = self.dropped_rows.saturating_add(1);
        } else {
            self.row(caption, text.clone());
        }
        if let Some(last) = std::sync::Arc::make_mut(&mut self.rows).back_mut() {
            last.stream = Some(MessageSource {
                turn: self.message_turn,
                speaker: chunk.speaker,
                id: chunk.message_id.clone(),
                omitted,
            });
        }
    }
    fn block(&mut self, tool: Option<&str>, caption: Caption, content: &acp::ContentBlock) {
        let (caption, body) = match content {
            acp::ContentBlock::Text(body) => (caption, body.clone()),
            acp::ContentBlock::Other { raw, .. } => (UNKNOWN, raw.get().to_owned()),
        };
        match tool {
            Some(tool) => self.tool_row(tool, caption, body),
            None => self.row(caption, body),
        }
    }
    pub(super) fn update_display(&mut self, decoded: &acp::DisplayEvent, provider: &'static str) {
        match &decoded.content {
            acp::DisplayContent::MalformedConfiguration(_) => {
                self.config = None;
                self.event(decoded.event.as_ref());
            }
            acp::DisplayContent::Configuration(options) => {
                self.config = Some(options.clone().into());
                for option in options {
                    match &option.control {
                        acp::ConfigControl::Unknown { raw, .. } => self.row(UNKNOWN, raw.clone()),
                        acp::ConfigControl::Select { current, .. } => self.row(
                            Caption::new("Session option", "세션 선택지"),
                            format!("{} · {}", option.name, current),
                        ),
                    }
                }
            }
            acp::DisplayContent::Chunk(chunk) => self.message_chunk(chunk, provider),
            acp::DisplayContent::Usage(usage) => {
                self.usage = Some(
                    match &usage.cost {
                        Some(cost) => format!(
                            "{} / {} · {} {}",
                            usage.used,
                            usage.size,
                            cost.amount.get(),
                            cost.currency
                        ),
                        None => format!("{} / {}", usage.used, usage.size),
                    }
                    .into(),
                );
            }
            acp::DisplayContent::Notice(notice) => {
                let (caption, raw) = match &notice.severity {
                    acp::Severity::Info => (StatusWord::AgentInfo.phrase(), "info"),
                    acp::Severity::Warning => (StatusWord::AgentWarning.phrase(), "warning"),
                    acp::Severity::Error => (StatusWord::AgentError.phrase(), "error"),
                    acp::Severity::Unknown(raw) => (UNKNOWN, raw.as_str()),
                };
                let mut body = format!("{raw} · {}", notice.title);
                if let Some(detail) = &notice.description {
                    body.push('\n');
                    body.push_str(detail);
                }
                self.row(caption, body);
            }
            acp::DisplayContent::Plan(entries) => {
                for entry in entries {
                    self.row(
                        Caption::new("Agent plan", "에이전트 계획"),
                        format!("{} · {} · {}", entry.status, entry.priority, entry.content),
                    );
                }
            }
            acp::DisplayContent::ToolCall(tool) => {
                let id = tool.id.as_str();
                self.tool_row(
                    id,
                    REPORT,
                    tool.title
                        .as_ref()
                        .map_or_else(|| tool.id.clone(), |title| format!("{} · {title}", tool.id)),
                );
                for content in tool.content.iter().flatten() {
                    match content {
                        acp::ToolContent::Diff {
                            path,
                            old_text: acp::OldText::NewFile,
                            new_text,
                        } => self.tool_row(id, NEW_FILE, format!("{path}\n{new_text}")),
                        acp::ToolContent::Diff {
                            path,
                            old_text: acp::OldText::Text(before),
                            new_text,
                        } => self.tool_row(id, DIFF, format!("{path}\n{before}\n→\n{new_text}")),
                        acp::ToolContent::Content(block) => self.block(Some(id), REPORT, block),
                        acp::ToolContent::Terminal { id: terminal } => self.tool_row(
                            id,
                            Caption::new("Agent report · Terminal", "에이전트 보고 · 터미널"),
                            terminal.clone(),
                        ),
                        acp::ToolContent::Unknown { raw, .. } => {
                            self.tool_row(id, UNKNOWN, raw.get().to_owned())
                        }
                    }
                }
                if let acp::Event::Update { message, .. } = decoded.event.as_ref() {
                    self.tool_row(id, REPORT, message.raw().to_owned());
                }
            }
            acp::DisplayContent::Malformed(_)
            | acp::DisplayContent::Raw(_)
            | acp::DisplayContent::Event => self.event(decoded.event.as_ref()),
        }
    }
    fn event(&mut self, event: &acp::Event) {
        match event {
            acp::Event::Update { message, .. }
            | acp::Event::InvalidMessage { message, .. }
            | acp::Event::UnknownNotification(message) => {
                self.row(UNKNOWN, message.raw().to_owned())
            }
            acp::Event::ForeignSession { message, .. }
            | acp::Event::InactiveMessage(message)
            | acp::Event::InactivePermission {
                request: message, ..
            } => self.row(
                Caption::new("Outside the active session", "진행 중 세션에 속하지 않음"),
                message.raw().to_owned(),
            ),
            acp::Event::UnsupportedRequest { request, .. }
            | acp::Event::DuplicateRequest(request)
            | acp::Event::RequestLimit(request)
            | acp::Event::PolicyError {
                message: request, ..
            } => self.row(
                Caption::new("Request refused", "요청 거부"),
                request.raw().to_owned(),
            ),
            acp::Event::Permission {
                permission,
                resolution,
            } => {
                let title = permission
                    .title
                    .as_deref()
                    .unwrap_or(&permission.tool_call_id);
                let caption = match resolution {
                    acp::Resolution::AwaitingDecision => PERMISSION,
                    acp::Resolution::Rejected { reason, .. }
                    | acp::Resolution::NoRejectOption {
                        reason: Some(reason),
                        ..
                    } => match reason {
                        acp::Denial::Execute => {
                            Caption::new("Permission refused (execute)", "권한 거절(실행 요청)")
                        }
                        acp::Denial::OutsideWorkspace => Caption::new(
                            "Permission refused (outside copy folder)",
                            "권한 거절(사본 폴더 밖)",
                        ),
                        acp::Denial::NoLocation => Caption::new(
                            "Permission refused (no location in the copy folder)",
                            "권한 거절(사본 폴더 안의 위치 없음)",
                        ),
                        acp::Denial::UnknownKind => Caption::new(
                            "Permission refused (unknown tool kind)",
                            "권한 거절(도구 종류 알 수 없음)",
                        ),
                        acp::Denial::ScopeUnavailable => Caption::new(
                            "Permission refused (tool scope unavailable)",
                            "권한 거절(도구 범위 확인 불가)",
                        ),
                        acp::Denial::PendingLimit => Caption::new(
                            "Permission refused (pending request limit)",
                            "권한 거절(대기 요청 한도)",
                        ),
                    },
                    acp::Resolution::NoRejectOption { .. } | acp::Resolution::TurnCancelled(_) => {
                        CANCEL_REQUESTED
                    }
                };
                self.tool_row(&permission.tool_call_id, caption, title.to_owned());
            }
            // The transport's events in `hbs_rpc`'s words of them (`said`, package FU3-KIT K6):
            // the engine's and the conformance's words of the same fact are these.
            acp::Event::Transport(event) => match event {
                acp::TransportEvent::Message(message) => self.row(REPORT, message.raw().to_owned()),
                acp::TransportEvent::Stderr(bytes) => {
                    self.row(AGENT_STDERR, String::from_utf8_lossy(bytes).into_owned())
                }
                acp::TransportEvent::Fault(fault) => {
                    self.host_row(TRANSPORT_ERROR, super::HostMessage::transport_fault(fault))
                }
                acp::TransportEvent::Ended(reason) => self.host_row(
                    Caption::new("Connection closed", "연결 종료"),
                    match reason {
                        acp::EndReason::Fault(fault) => super::HostMessage::transport_fault(fault),
                        reason => super::HostMessage::render(|lang| reason.said(lang.labels())),
                    },
                ),
                acp::TransportEvent::StderrDropped(_) | acp::TransportEvent::Dropped(_) => self
                    .host_row(
                        if matches!(event, acp::TransportEvent::StderrDropped(_)) {
                            AGENT_STDERR
                        } else {
                            TRANSPORT_ERROR
                        },
                        super::HostMessage::render(|lang| event.said(lang.labels())),
                    ),
            },
        }
    }
}

#[cfg(test)]
mod history_tests {
    use super::*;

    #[test]
    fn history_bounds_keep_whole_messages_and_the_previous_snapshot() {
        let mut history = ConversationSnapshot::closed();
        for index in 0..256 {
            history.row(USER, index.to_string());
        }
        let held = history.clone();
        history.row(USER, "사용자 raw");
        assert_eq!(held.rows.front().unwrap().body.as_ref(), "0");
        assert_eq!(history.rows.front().unwrap().body.as_ref(), "1");
        assert_eq!(history.rows.back().unwrap().body.as_ref(), "사용자 raw");
        assert_eq!(history.dropped_rows, 1);
        let full = "x".repeat(2 * 1024 * 1024);
        history.row(REPORT, full.clone());
        assert_eq!((history.rows.len(), history.dropped_rows), (1, 257));
        history.row(USER, full + "x");
        assert_eq!((history.rows.len(), history.dropped_rows), (1, 258));
        history.row(USER, "new");
        assert_eq!(
            (
                history.rows.len(),
                history.retained_bytes,
                history.dropped_rows
            ),
            (1, 3, 259)
        );
    }
    #[test]
    fn streamed_replies_are_one_message_per_speaker_and_turn_and_preserve_the_prompt() {
        let mut history = ConversationSnapshot::closed();
        history.row(USER, "question");
        let piece = |speaker, id: &str, s: &str| acp::MessageChunk {
            speaker,
            message_id: Some(id.into()),
            content: acp::ContentBlock::Text(s.into()),
        };
        for _ in 0..300 {
            history.message_chunk(&piece(acp::Speaker::Agent, "answer", "x"), "Claude");
        }
        let earlier = history.clone();
        history.message_chunk(
            &piece(acp::Speaker::Thought, "answer", "thinking"),
            "Claude",
        );
        history.message_chunk(&piece(acp::Speaker::Agent, "answer", "!"), "Claude");
        assert_eq!(history.rows.len(), 3);
        assert_eq!(history.rows[0].body.as_ref(), "question");
        assert_eq!(history.rows[0].caption, Caption::new("You", "나"));
        assert_eq!(history.rows[1].caption, Caption::new("Claude", "Claude"));
        assert_eq!(
            history.rows[1].body.as_ref(),
            format!("{}!", "x".repeat(300))
        );
        assert_eq!(earlier.rows[1].body.len(), 300);
        assert_eq!(history.rows[2].body.as_ref(), "thinking");
        assert_eq!(history.dropped_rows, 0);
        history.message_turn += 1;
        history.message_chunk(&piece(acp::Speaker::Agent, "answer", "next turn"), "");
        assert_eq!(history.rows[3].caption, StatusWord::Unknown.phrase());
        assert_eq!(history.rows[3].body.as_ref(), "next turn");
        history.message_chunk(
            &piece(acp::Speaker::Agent, "answer", &"y".repeat(MAX_BYTES)),
            "Claude",
        );
        history.message_chunk(&piece(acp::Speaker::Agent, "answer", "suffix"), "Claude");
        assert_eq!(history.rows.len(), 4);
        assert!(history.rows[3].body.is_empty());
        assert_eq!(history.dropped_rows, 1);
    }
}

#[cfg(test)]
mod transport_tests {
    use super::*;
    use crate::Language;

    fn fault(excerpt: &[u8]) -> acp::TransportError {
        acp::TransportError {
            kind: acp::TransportErrorKind::Write,
            operation: "stdin".into(),
            detail: "EXAMPLE system text".into(),
            path: Some("EXAMPLE.exe".into()),
            excerpt: excerpt.to_vec(),
        }
    }

    /// Package FU3-KIT K6 (FU3-ENG fix round, request 2): the conversation says each fact of
    /// the agent's transport in `hbs_rpc`'s words of it (`said`), the words the engine's screen
    /// and console and the conformance give the same fact, in both languages. Catches the
    /// conversation's own words again (`Input closed` / `입력 닫힘`, `생략된 메시지 / 오류`, a
    /// count with `+`), a fault's kind in its `Debug` spelling, and an excerpt that is not UTF-8
    /// read as text instead of its bytes. Those bytes come after the separator ` · ` the other
    /// parts have (package BB3-FIX-FN, J96 5: before, straight after the path).
    #[test]
    fn the_transport_s_facts_are_said_in_the_words_of_the_engine_and_the_conformance() {
        let mut dropped = acp::TransportEvent::Dropped(Default::default());
        if let acp::TransportEvent::Dropped(count) = &mut dropped {
            (count.messages, count.faults) = (2, 1);
        }
        let mut lost = acp::TransportEvent::StderrDropped(Default::default());
        if let acp::TransportEvent::StderrDropped(loss) = &mut lost {
            (loss.bytes, loss.overflowed) = (7, true);
        }
        let closed = Caption::new("Connection closed", "연결 종료");
        let ended = acp::TransportEvent::Ended;
        for (event, caption, english, korean) in [
            (
                ended(acp::EndReason::InputClosed),
                closed,
                "Standard input closed",
                "표준 입력이 닫힘",
            ),
            (
                ended(acp::EndReason::StdoutClosed),
                closed,
                "Standard output closed",
                "표준 출력이 닫힘",
            ),
            (
                ended(acp::EndReason::OwnerDropped),
                closed,
                "Connection owner closed",
                "연결 소유자가 닫힘",
            ),
            (
                ended(acp::EndReason::Fault(fault(b"{}"))),
                closed,
                "Engine raw text: stdin · EXAMPLE system text · EXAMPLE.exe · {}",
                "엔진 원문: stdin · EXAMPLE system text · EXAMPLE.exe · {}",
            ),
            (
                acp::TransportEvent::Fault(fault(&[0xff, 0x01])),
                TRANSPORT_ERROR,
                "Engine raw text: stdin · EXAMPLE system text · EXAMPLE.exe · ff 01",
                "엔진 원문: stdin · EXAMPLE system text · EXAMPLE.exe · ff 01",
            ),
            (
                dropped,
                TRANSPORT_ERROR,
                "Discarded messages / faults: 2 / 1",
                "버린 메시지 / 형식 위반: 2 / 1",
            ),
            (
                lost,
                AGENT_STDERR,
                "Discarded stderr bytes: 7 or more",
                "버린 표준 오류 바이트: 7 이상",
            ),
        ] {
            let mut history = ConversationSnapshot::closed();
            history.event(&acp::Event::Transport(event.clone()));
            let row = history.rows.back().unwrap();
            assert_eq!(row.caption, caption, "{english}");
            assert_eq!(row.body_in(Language::English).as_ref(), english);
            assert_eq!(row.body_in(Language::Korean).as_ref(), korean);
            for lang in [Language::English, Language::Korean] {
                let said = match &event {
                    acp::TransportEvent::Fault(fault)
                    | acp::TransportEvent::Ended(acp::EndReason::Fault(fault)) => fault.said(),
                    other => other.said(lang.labels()),
                };
                assert!(row.body_in(lang).ends_with(&said), "{said}");
            }
        }
    }

    /// Package FU3-KIT K6: an agent request lost to its transport says why, in the same words:
    /// the fault, or the end that took the answer. Catches the caption alone again (before, the
    /// row said only `에이전트 통신 실패` / `에이전트 응답 없음`).
    #[test]
    fn an_agent_error_of_the_transport_says_the_fault_or_the_end() {
        let error = |kind| acp::Error {
            kind,
            message: None,
            cleanup: None,
        };
        let failed =
            crate::peer::acp_message(&error(acp::ErrorKind::Transport(Box::new(fault(b"")))));
        assert_eq!(
            failed.text(Language::Korean),
            "에이전트 통신 실패 · 엔진 원문: stdin · EXAMPLE system text · EXAMPLE.exe"
        );
        let unanswered = crate::peer::acp_message(&error(acp::ErrorKind::NoResponse(Box::new(
            acp::EndReason::StdoutClosed,
        ))));
        assert_eq!(
            unanswered.text(Language::English),
            "Agent did not respond · Standard output closed"
        );
        assert_eq!(
            unanswered.text(Language::Korean),
            "에이전트 응답 없음 · 표준 출력이 닫힘"
        );
    }
}
