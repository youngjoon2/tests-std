#![cfg(test)]
// Assertions are deliberate fixture setup checks; consumers use a subset of scenes.
#![allow(clippy::unwrap_used, clippy::expect_used, dead_code)]
use hbs_project::conversation::{script::*, *};
#[path = "conversation.rs"]
pub mod conversation;
pub use conversation::Harness;

pub const INITIALIZATION: &str = r#"{"jsonrpc":"2.0","id":1,"result":{"protocolVersion":1,"agentCapabilities":{},"agentInfo":{"name":"FAKE"}}}"#;
pub const SESSION: &str = r#"{"jsonrpc":"2.0","id":2,"result":{"sessionId":"fake-session"}}"#;
pub const AUTH_REQUIRED: &str = r#"{"jsonrpc":"2.0","id":2,"error":{"code":-32000,"message":"FAKE login required","data":{"detail":"preserved"}}}"#;

pub struct Scene {
    pub h: Harness,
    pub control: ScriptControl,
}
impl Scene {
    pub fn new(authentication_required: bool) -> Self {
        let (backend, control) = ScriptBackend::new(OpeningScript {
            initialization: INITIALIZATION.into(),
            session: if authentication_required {
                AUTH_REQUIRED
            } else {
                SESSION
            }
            .into(),
        });
        Self {
            h: Harness::new(Some(backend)),
            control,
        }
    }
    pub fn open(&self) {
        self.h.load(false);
        self.h.open(self.h.request(), true).unwrap();
        self.h.cx.run_until_parked();
    }
    pub fn start(&self, message: &str) -> TurnId {
        let id = self
            .h
            .send(Draft {
                message: message.into(),
                attachments: vec![],
            })
            .unwrap()
            .unwrap();
        self.h.cx.run_until_parked();
        id
    }
    pub fn event(&self, json: String) {
        self.control.push(ScriptStep::Event(json)).unwrap();
        self.h.cx.run_until_parked();
    }
    pub fn update(&self, update: &str) {
        self.event(update_message(update));
    }
    pub fn finish(&self, reason: &str) {
        self.control
            .push(ScriptStep::Finish(format!(
                r#"{{"jsonrpc":"2.0","id":3,"result":{{"stopReason":"{reason}"}}}}"#
            )))
            .unwrap();
        self.h.cx.run_until_parked();
    }
    pub fn disconnect(&self) {
        self.control.push(ScriptStep::Disconnect).unwrap();
        self.h.cx.run_until_parked();
    }
    pub fn permission(&self, id: u64, tool: &str) {
        self.event(format!(r#"{{"jsonrpc":"2.0","id":{id},"method":"session/request_permission","params":{{"sessionId":"fake-session","toolCall":{{"toolCallId":"{tool}","title":"FAKE agent title","kind":"edit"}},"options":[{{"optionId":"yes","name":"FAKE allow","kind":"allow_once"}},{{"optionId":"no","name":"FAKE reject","kind":"reject_once"}},{{"optionId":"always","name":"FAKE always","kind":"allow_always"}},{{"optionId":"never","name":"FAKE never","kind":"reject_always"}},{{"optionId":"future","name":"FAKE future","kind":"future"}}]}}}}"#));
    }
    pub fn all_updates(&self) {
        for json in UPDATES {
            self.update(json);
        }
    }
}
pub fn update_message(update: &str) -> String {
    format!(
        r#"{{"jsonrpc":"2.0","method":"session/update","params":{{"sessionId":"fake-session","update":{update}}}}}"#
    )
}
pub const UPDATES: &[&str] = &[
    r#"{"sessionUpdate":"user_message_chunk","content":{"type":"text","text":"echo"}}"#,
    r#"{"sessionUpdate":"agent_message_chunk","messageId":"m","content":{"type":"text","text":"one"}}"#,
    r#"{"sessionUpdate":"agent_thought_chunk","content":{"type":"text","text":"thought"}}"#,
    r#"{"sessionUpdate":"tool_call","toolCallId":"t","title":"FAKE edit","kind":"edit","status":"pending","content":[{"type":"diff","path":"C:\\FAKE\\a.csv","oldText":null,"newText":"agent report"}],"locations":[{"path":"C:\\FAKE\\a.csv"}]}"#,
    r#"{"sessionUpdate":"tool_call_update","toolCallId":"t","status":"in_progress"}"#,
    r#"{"sessionUpdate":"plan","entries":[{"content":"step","priority":"high","status":"pending"}]}"#,
    r#"{"sessionUpdate":"available_commands_update","availableCommands":[]}"#,
    r#"{"sessionUpdate":"current_mode_update","currentModeId":"fake"}"#,
    r#"{"sessionUpdate":"config_option_update","configOptions":[]}"#,
    r#"{"sessionUpdate":"session_info_update","title":"FAKE session"}"#,
    r#"{"sessionUpdate":"usage_update","used":12,"size":100}"#,
    r#"{"sessionUpdate":"notice","severity":"warning","title":"FAKE notice","description":"detail"}"#,
    r#"{"sessionUpdate":"compaction_update","compactionId":"fake","status":"completed"}"#,
    r#"{"sessionUpdate":"compaction_summary_chunk","compactionId":"fake","content":{"type":"text","text":"summary"}}"#,
    r#"{"sessionUpdate":"future_update","opaque":{"x":1,"x":2}}"#,
    r#"{"sessionUpdate":"usage_update","size":100}"#,
];
