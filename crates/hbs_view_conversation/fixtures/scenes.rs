//! Handwritten fake ACP messages and knowledge. No executable backend.
use hbs_project::conversation::*;
use hbs_project::{conversation::script::*, knowledge::*};
use std::sync::{Arc, Mutex};

/// Explicit result injection around the process-free ScriptBackend. This is a
/// handwritten failure scene, not validation or a substitute for the real worker.
pub struct ScriptResults {
    backend: Arc<ScriptBackend>,
    updates: Mutex<Option<Updates>>,
}
impl ScriptResults {
    pub fn new(opening: OpeningScript) -> (Arc<Self>, ScriptControl) {
        let (backend, control) = ScriptBackend::new(opening);
        (
            Arc::new(Self {
                backend,
                updates: Mutex::new(None),
            }),
            control,
        )
    }
    pub fn finish(
        &self,
        result: Result<Arc<agent::TurnReport>, TurnFailure>,
    ) -> Result<(), &'static str> {
        let updates = self.updates.lock().unwrap_or_else(|e| e.into_inner());
        let updates = updates
            .as_ref()
            .ok_or("가짜 대본이 아직 열리지 않았습니다")?;
        let active = updates
            .snapshot()
            .active
            .ok_or("가짜 대본의 진행 중인 턴이 없습니다")?;
        updates.finish(active.id, result);
        Ok(())
    }
}
impl ConversationBackend for ScriptResults {
    fn run(
        &self,
        input: BackendOpen,
        commands: futures::channel::mpsc::UnboundedReceiver<BackendCommand>,
        updates: Updates,
        executor: gpui::BackgroundExecutor,
    ) -> futures::future::BoxFuture<'static, ()> {
        *self.updates.lock().unwrap_or_else(|e| e.into_inner()) = Some(updates.clone());
        self.backend.run(input, commands, updates, executor)
    }
}
pub const INITIALIZATION: &str = r#"{"jsonrpc":"2.0","id":1,"result":{"protocolVersion":1,"agentCapabilities":{},"agentInfo":{"name":"FAKE"}}}"#;
pub const SESSION: &str = r#"{"jsonrpc":"2.0","id":2,"result":{"sessionId":"fake-session"}}"#;
pub const AUTH: &str =
    r#"{"jsonrpc":"2.0","id":2,"error":{"code":-32000,"message":"FAKE login required"}}"#;
pub const NAMES: &[&str] = &[
    "열기 성공",
    "로그인 필요(Codex 선택)",
    "지식 없음",
    "긴 답 1만 줄",
    "도구·권한",
    "end_turn",
    "max_tokens",
    "max_turn_requests",
    "refusal",
    "cancelled",
    "취소 요청됨/취소됨",
    "끊김",
    "닫기",
    "TC·슬롯 범위와 여러 문서",
    "겹침·없는 TC 거절",
    "도구 상세·원문 보기",
    "열 때의 지식 상세",
];
pub const CSV: &str = "TC#,Sequence,Command,Params,WindowTime,Description\n1,1,FakeCommand,-,0,fake\n1,2,FakeCommand,-,0,fake\n2,1,FakeCommand,-,0,fake\n";
pub const TOOL_DETAIL: &str = r#"{"sessionUpdate":"tool_call","toolCallId":"fake-tool","title":"FAKE details","kind":"edit","status":"in_progress","content":[{"type":"content","content":{"type":"text","text":"FAKE text\nsecond line"}},{"type":"content","content":{"type":"image","data":"FAKE opaque","mimeType":"FAKE"}},{"type":"diff","path":"C:/FAKE/a.csv","oldText":"FAKE old\nold tail","newText":"FAKE new\nnew tail"},{"type":"diff","path":"C:/FAKE/new.csv","oldText":null,"newText":"FAKE created"},{"type":"terminal","terminalId":"fake-terminal"},{"type":"future-content","opaque":1.2300}],"locations":[{"path":"C:/FAKE/a.csv","line":7},{"path":"C:/FAKE/new.csv"}]}"#;
pub struct Knowledge;
impl KnowledgeBackend for Knowledge {
    fn query(&self, _: KnowledgeSource, query: KnowledgeQuery) -> QueryFuture {
        Box::pin(async move {
            let bytes: &[u8] = match query {
                KnowledgeQuery::Capabilities => br#"{"schema":"FAKE","features":{},"hbstudio_surrogate":{"scenario":"FAKE-conversation"}}"#,
                KnowledgeQuery::Catalog => br#"{"schema":"FAKE","tool":"FAKE","commands":[{"name":"FakeCommand"}]}"#,
                KnowledgeQuery::KbStatus => br#"{"schema_version":1,"ok":true,"data":{}}"#,
            };
            query.decode(bytes.to_vec(), vec![], Some(0))
        })
    }
}
pub fn update(body: &str) -> String {
    format!(
        r#"{{"jsonrpc":"2.0","method":"session/update","params":{{"sessionId":"fake-session","update":{body}}}}}"#
    )
}
pub fn finish(reason: &str) -> ScriptStep {
    ScriptStep::Finish(format!(
        r#"{{"jsonrpc":"2.0","id":3,"result":{{"stopReason":"{reason}"}}}}"#
    ))
}
pub fn permission(id: u64, tool: &str) -> String {
    format!(
        r#"{{"jsonrpc":"2.0","id":{id},"method":"session/request_permission","params":{{"sessionId":"fake-session","toolCall":{{"toolCallId":"{tool}","title":"FAKE permission title","kind":"edit"}},"options":[{{"optionId":"yes","name":"FAKE allow","kind":"allow_once"}},{{"optionId":"no","name":"FAKE reject","kind":"reject_once"}},{{"optionId":"always","name":"FAKE always","kind":"allow_always"}},{{"optionId":"never","name":"FAKE never","kind":"reject_always"}},{{"optionId":"future","name":"FAKE future","kind":"future"}}]}}}}"#
    )
}
pub fn steps(scene: usize) -> Vec<ScriptStep> {
    match scene {
        3 => {
            let mut result = Vec::new();
            for _ in 0..100 {
                let text = "FAKE long line\\n".repeat(100);
                result.push(ScriptStep::Event(update(&format!(r#"{{"sessionUpdate":"agent_message_chunk","content":{{"type":"text","text":"{text}"}}}}"#))));
            }
            result.push(finish("end_turn"));
            result
        }
        4 => vec![
            ScriptStep::Event(update(
                r#"{"sessionUpdate":"tool_call","toolCallId":"fake-tool","title":"FAKE edit","kind":"edit","status":"pending"}"#,
            )),
            ScriptStep::Event(permission(40, "fake-tool")),
        ],
        5..=9 => vec![finish(
            [
                "end_turn",
                "max_tokens",
                "max_turn_requests",
                "refusal",
                "cancelled",
            ][scene - 5],
        )],
        10 => vec![ScriptStep::Event(update(
            r#"{"sessionUpdate":"agent_message_chunk","content":{"type":"text","text":"FAKE waiting: stop, then next script event"}}"#,
        ))],
        11 => vec![ScriptStep::Disconnect],
        15 => vec![ScriptStep::Event(update(TOOL_DETAIL))],
        _ => vec![
            ScriptStep::Event(update(
                r#"{"sessionUpdate":"agent_message_chunk","content":{"type":"text","text":"FAKE reply"}}"#,
            )),
            finish("end_turn"),
        ],
    }
}
