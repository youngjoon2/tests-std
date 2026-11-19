#![cfg(test)]
// Assertions are fixture setup checks. Consumers select their own scenes.
#![allow(clippy::unwrap_used, clippy::expect_used, dead_code)]
use hbs_project::{
    conversation::{script::*, *},
    service::OpenDocument,
};
use std::sync::Arc;
#[path = "conversation.rs"]
pub mod conversation;
pub use conversation::Harness;

pub const HEADER: &str = "TC#,Sequence,Command,Params,WindowTime,Description\n";
pub const RESPONSE: &str = r#"{"jsonrpc":"2.0","id":3,"result":{"stopReason":"end_turn"}}"#;
pub const BASE: &str = concat!(
    "TC#,Sequence,Command,Params,WindowTime,Description\n",
    "1,1,Fake,,,first\n# keep-a\n1,1,Fake,,,second\n# keep-b\n",
    "1,2,Fake,,,third\n1,3,Fake,,,fourth\n# keep-c\n",
    "1,4,Fake,,,renumber\n# keep-d\n2,1,Fake,,,known\n# keep-e\n",
    "3,1,Fake,,,safe\n# keep-f\n# comment\n\n# final\n",
);
pub const TARGET: &str = concat!(
    "\u{feff}TC#,Sequence,Command,Params,WindowTime,Description\n",
    "1,1,Fake,,,FIRST\n# keep-a\n1,1,Fake,,,SECOND\n# keep-b\n",
    "1,2,Fake,,,THIRD\n1,3,Fake,,,FOURTH\n# keep-c\n",
    "1,5,Fake,,,renumber\n# keep-d\n2,1,Fake,,,\"⟦미확정:  \"\"FAKE\"\"  ⟧ ⟦미확정 깨짐\"\n# keep-e\n",
    "3,1,Fake,,,SAFE\n# keep-f\n# COMMENT\n \n# final\n",
);

/// Only public model APIs. Can be included by a view crate with #[path].
pub struct Scene {
    pub h: Harness,
    pub control: ScriptControl,
    pub document: gpui::Entity<OpenDocument>,
    pub attachment: AttachmentId,
    pub turn: TurnId,
}
impl Scene {
    pub fn new(base: &str) -> Self {
        let (backend, control) = ScriptBackend::new(OpeningScript {
            initialization:
                r#"{"jsonrpc":"2.0","id":1,"result":{"protocolVersion":1,"agentCapabilities":{}}}"#
                    .into(),
            session: r#"{"jsonrpc":"2.0","id":2,"result":{"sessionId":"FAKE-review"}}"#.into(),
        });
        let h = Harness::new(Some(backend));
        h.load(false);
        h.open(h.request(), true).unwrap();
        h.cx.run_until_parked();
        let document = h.document(base);
        let attached = h.attach(&document, PromptScope::WholeDocument);
        let attachment = attached.info().id;
        let turn = h
            .send(Draft {
                message: "FAKE proposal review".into(),
                attachments: vec![attached],
            })
            .unwrap()
            .unwrap();
        h.cx.run_until_parked();
        Self {
            h,
            control,
            document,
            attachment,
            turn,
        }
    }
    pub fn collect(&self, edits: Vec<ScriptEdit>) {
        self.control
            .push(ScriptStep::Collect {
                response: RESPONSE.into(),
                edits,
            })
            .unwrap();
        self.h.cx.run_until_parked();
        assert!(self.h.snapshot().turns.iter().any(|t| t.id == self.turn));
    }
    pub fn target(&self, target: &str) {
        self.collect(vec![ScriptEdit::WriteAttachment {
            id: self.attachment,
            bytes: target.as_bytes().to_vec(),
        }]);
    }
    pub fn proposal(&self) -> Arc<Proposal> {
        self.h
            .snapshot()
            .turns
            .iter()
            .find(|t| t.id == self.turn)
            .unwrap()
            .proposals[&self.attachment]
            .clone()
    }
    pub fn close(&self) {
        let root = self.h.snapshot().opened.as_ref().unwrap().workspace.clone();
        self.h.close();
        self.h.cx.run_until_parked();
        let snapshot = self.h.snapshot();
        assert!(matches!(snapshot.stage, Stage::Ended));
        assert!(matches!(
            snapshot.close.as_ref().unwrap().workspace,
            agent::Step::Finished(Ok(()))
        ));
        assert!(!root.exists());
    }
}
