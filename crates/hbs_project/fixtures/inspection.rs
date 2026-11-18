#![cfg(test)]
#![allow(clippy::unwrap_used, clippy::expect_used)]
//! Include from consumer tests after importing hbs_project::inspection::*.
//! Handwritten fake responses, controlled memory futures, no processes or timers.
use super::*;
use super::{InspectionMcpError as McpError, InspectionMessage as Message};
use futures::{channel::oneshot, future::BoxFuture};
use std::{
    collections::VecDeque,
    path::PathBuf,
    sync::{Arc, Mutex},
};

pub const CSV: &[u8] = b"TC#,Sequence,Command,Params,WindowTime,Description\n# fake\n\n1,1,Fake,,,first\n1,1,Fake,,,second\n2,1,Other,,,third\n";
pub const AUTHORING: &[u8] = b"tc 1\n  slot 1\n    Fake\n    Fake\ntc 2\n  slot 1\n    Other\n";
pub const AUTHORING_CSV: &[u8] =
    b"TC#,Sequence,Command,Params,WindowTime,Description\n1,1,Fake,,,\n1,1,Fake,,,\n2,1,Other,,,\n";
pub const MIXED: &[u8] = br#"{"jsonrpc":"2.0","id":7,"result":{"content":[{"type":"text","text":"{\"schema_version\":1,\"ok\":true,\"data\":{\"errors\":[\"fake text\",{\"tc\":1,\"sequence\":1,\"command\":\"Fake\",\"message\":\"repeat\"},{\"line\":6,\"message\":\"missing coordinates\"},{\"tc\":2,\"sequence\":1,\"command\":\"Other\"},\"fake text\"],\"command_samples\":{\"opaque\":[null,1e-999]},\"truncated\":true}}"}],"opaque":"kept"}}"#;
pub const NOT_TRUNCATED: &[u8] = br#"{"jsonrpc":"2.0","id":7,"result":{"content":[{"type":"text","text":"{\"schema_version\":1,\"ok\":true,\"data\":{\"errors\":[],\"truncated\":false}}"}]}}"#;
pub const UNKNOWN_TRUNCATION: &[u8] = br#"{"jsonrpc":"2.0","id":7,"result":{"content":[{"type":"text","text":"{\"schema_version\":1,\"ok\":true,\"data\":{\"errors\":[]}}"}]}}"#;
pub const BUSY: &[u8] = br#"{"jsonrpc":"2.0","id":7,"result":{"content":[{"type":"text","text":"{\"schema_version\":1,\"ok\":false,\"error\":{\"code\":\"busy\",\"message\":\"fake busy\"}}"}]}}"#;
pub const UNKNOWN_CODE: &[u8] = br#"{"jsonrpc":"2.0","id":7,"result":{"content":[{"type":"text","text":"{\"schema_version\":1,\"ok\":false,\"error\":{\"code\":\"fake_future_code\",\"message\":\"opaque\"}}"}]}}"#;
pub const TOOL_FAILURE: &[u8] = br#"{"jsonrpc":"2.0","id":7,"result":{"isError":true,"content":[{"type":"text","text":"{\"schema_version\":1,\"ok\":false,\"error\":{\"code\":\"fake_error\",\"message\":\"raw error\"}}"}]}}"#;
pub const INVALID: &[u8] = br#"{"jsonrpc":"2.0","id":7,"result":{"content":[{"type":"text","text":"{\"schema_version\":1,\"ok\":true,\"data\":{\"errors\":[42]}}"}]}}"#;
pub const LOCATED: &[u8] = br#"{"jsonrpc":"2.0","id":7,"result":{"content":[{"type":"text","text":"{\"schema_version\":1,\"ok\":true,\"data\":{\"script_sha256\":\"d2f2c63e6533dddd2edf30cfd3642507938f033973e849ef7f1def46585f2e58\",\"errors\":[{\"tc\":1,\"sequence\":1,\"command\":\"Fake\",\"source_line\":5}]}}"}]}}"#;
pub const CAPABILITIES: &[u8] =
    br#"{"schema":1,"features":{"source_locator":{"schema":1,"attached":["inspect"]}}}"#;
pub const RPC_REJECTED: &[u8] = br#"{"jsonrpc":"2.0","id":7,"error":{"code":-32602,"message":"fake rejection","data":{"opaque":true}}}"#;

pub fn record(path: PathBuf, workspace: PathBuf) -> InspectRecord {
    // Obtain opaque fake tool metadata through an existing RawJson-bearing field.
    // This fixture does not depend on an IO crate or construct a production tool.
    let metadata = br#"{"jsonrpc":"2.0","id":7,"result":{"content":[{"type":"text","text":"{\"schema_version\":1,\"ok\":true,\"data\":{\"errors\":[],\"command_samples\":{\"fake_tool\":\"inspect\"}}}"}]}}"#;
    let InspectOutcome::Inspection(tool) = Inspection::decode(&Message::parse(metadata).unwrap())
    else {
        panic!()
    };
    InspectRecord {
        sent_path: path.to_str().unwrap().replace('\\', "/"),
        path,
        workspace,
        protocol_version: "fake-protocol".into(),
        tool: tool.command_samples.unwrap(),
    }
}

#[derive(Default)]
pub struct Replies {
    pub paths: Vec<PathBuf>,
    waiting: VecDeque<oneshot::Sender<Result<Message, McpError>>>,
}
impl Replies {
    pub fn request(&mut self, path: PathBuf) -> InspectPending {
        let record = record(path.clone(), path.parent().unwrap().into());
        self.paths.push(path);
        let (send, receive) = oneshot::channel();
        self.waiting.push_back(send);
        Box::pin(async move {
            record.finish(
                receive
                    .await
                    .expect("fixture must explicitly respond or close"),
            )
        })
    }
    pub fn respond(&mut self, bytes: &[u8]) {
        assert!(
            self.waiting
                .pop_front()
                .unwrap()
                .send(Ok(Message::parse(bytes).unwrap()))
                .is_ok()
        );
    }
    pub fn close(&mut self) {
        for pending in self.waiting.drain(..) {
            let _ = pending.send(Err(McpError::NoResponse(
                InspectionTransportEnd::StdoutClosed,
            )));
        }
    }
    pub fn reject(&mut self) {
        assert!(
            self.waiting
                .pop_front()
                .unwrap()
                .send(Err(McpError::Rejected {
                    operation: InspectionMcpOperation::CallTool,
                    response: Box::new(Message::parse(RPC_REJECTED).unwrap()),
                }))
                .is_ok()
        );
    }
}

#[derive(Default)]
pub struct InjectedState {
    pub replies: Replies,
    pub unavailable: Option<InspectionUnavailable>,
    pub executable: Option<PathBuf>,
}
#[derive(Clone, Default)]
pub struct Injected(pub Arc<Mutex<InjectedState>>);
impl InspectionBackend for Injected {
    fn availability(
        &self,
        target: InspectionTarget,
    ) -> BoxFuture<'static, Result<(), InspectionUnavailable>> {
        let error = self.0.lock().unwrap().unavailable.clone();
        Box::pin(async move {
            target.capture()?;
            error.map_or(Ok(()), Err)
        })
    }
    fn request(
        &self,
        target: InspectionTarget,
        knowledge: Option<Arc<LoadedKnowledge>>,
    ) -> BoxFuture<'static, Result<PendingInspection, InspectionUnavailable>> {
        let state = self.0.clone();
        Box::pin(async move {
            let source = target.capture()?;
            let mut state = state.lock().unwrap();
            if let Some(error) = &state.unavailable {
                return Err(error.clone());
            }
            let support =
                InspectionLocatorSupport::assess(knowledge.as_deref(), state.executable.as_ref());
            let response = state.replies.request(source.value.path.clone());
            Ok(PendingInspection {
                source,
                support,
                response,
            })
        })
    }
}
