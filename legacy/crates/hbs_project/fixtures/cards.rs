#![cfg(test)]
#![allow(clippy::unwrap_used, clippy::expect_used)]
//! Process-free consumer fixture for T084. One shared barrier for supply/cards.
use super::{
    CardFailure, CardFuture, CardQuery, KnowledgeBackend, KnowledgeQuery, KnowledgeSource,
    QueryFuture,
};
use std::{
    future::poll_fn,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    task::{Poll, Waker},
};

pub struct Sandbox(pub PathBuf);
impl Default for Sandbox {
    fn default() -> Self {
        let parent = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/t084-tests");
        std::fs::create_dir_all(&parent).unwrap();
        loop {
            let stamp = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos();
            let root = std::path::absolute(parent.join(format!("{}-{stamp}", std::process::id())))
                .unwrap();
            match std::fs::create_dir(&root) {
                Ok(()) => {
                    for name in ["FAKE-a.exe", "FAKE-b.exe"] {
                        std::fs::write(root.join(name), b"FAKE ONLY").unwrap();
                    }
                    return Self(root);
                }
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(error) => panic!("{error}"),
            }
        }
    }
}
impl Drop for Sandbox {
    fn drop(&mut self) {
        if !std::thread::panicking() {
            std::fs::remove_dir_all(&self.0).unwrap();
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CallKind {
    Supply(KnowledgeQuery),
    Card(String),
}

#[derive(Clone, Debug)]
pub struct Call {
    pub source: KnowledgeSource,
    pub kind: CallKind,
}

#[derive(Default)]
struct State {
    calls: Vec<Call>,
    waiting: bool,
    response: Option<Result<Vec<u8>, CardFailure>>,
    waker: Option<Waker>,
}

#[derive(Clone, Default)]
pub struct Queries(Arc<Mutex<State>>);
impl Queries {
    pub fn calls(&self) -> Vec<Call> {
        self.0.lock().unwrap().calls.clone()
    }

    pub fn respond(&self, bytes: &[u8]) {
        self.finish(Ok(bytes.to_vec()));
    }

    pub fn fail(&self, failure: CardFailure) {
        self.finish(Err(failure));
    }

    fn finish(&self, response: Result<Vec<u8>, CardFailure>) {
        let mut state = self.0.lock().unwrap();
        assert!(state.waiting && state.response.is_none());
        state.response = Some(response);
        if let Some(waker) = state.waker.take() {
            waker.wake();
        }
    }

    fn begin(&self, source: KnowledgeSource, kind: CallKind) {
        let mut state = self.0.lock().unwrap();
        assert!(!state.waiting, "T084: supply and cards must not overlap");
        state.waiting = true;
        state.calls.push(Call { source, kind });
    }

    async fn response(self) -> Result<Vec<u8>, CardFailure> {
        poll_fn(|cx| {
            let mut state = self.0.lock().unwrap();
            if let Some(response) = state.response.take() {
                state.waiting = false;
                Poll::Ready(response)
            } else {
                state.waker = Some(cx.waker().clone());
                Poll::Pending
            }
        })
        .await
    }
}

impl KnowledgeBackend for Queries {
    fn query(&self, source: KnowledgeSource, query: KnowledgeQuery) -> QueryFuture {
        self.begin(source, CallKind::Supply(query));
        let this = self.clone();
        Box::pin(async move {
            let stdout = this.response().await.unwrap();
            query.decode(stdout, b"FAKE card stderr".to_vec(), Some(0))
        })
    }

    fn card(&self, source: KnowledgeSource, query: CardQuery) -> CardFuture {
        self.begin(source, CallKind::Card(query.requested_id().into()));
        let this = self.clone();
        Box::pin(async move {
            query.decode(
                this.response().await?,
                b"FAKE card stderr".to_vec(),
                Some(0),
            )
        })
    }
}

// Explicitly fake commands; the alias differs from the canonical spelling.
pub const CATALOG: &[u8] = br#"{"schema":"FAKE","tool":"FAKE","commands":[
    {"name":"FakeA","aliases":["FakeAlias"]},
    {"name":"FakeB"},{"name":"FakeC"},{"name":"FakeD"},
    {"name":"FakeE"},{"name":"FakeF"},{"name":"FakeG"},{"name":"FakeH"},
    {"name":"FakeI"},{"name":"FakeAmbiguous"},{"name":"FakeAmbiguous"}
]}"#;

pub const COMPLETE: &[u8] = br#"{"schema_version":1,"ok":true,"data":{
    "id":"cmd:ExpectCanRx","body":"FAKE body\r\nsecond line",
    "sources":["FAKE-source:1","FAKE-source:1",""]
}}"#;

pub const NEXT_OFFSET: &[u8] = br#"{"schema_version":1,"ok":true,"data":{
    "body":"FAKE offset body","next_offset": { "fake":1.00, "raw":"\u0061" }
}}"#;

pub const NEXT_PART: &[u8] = br#"{"schema_version":1,"ok":true,"data":{
    "body":"FAKE part body","next_part": ["FAKE-part", 7.00]
}}"#;

pub const ERROR: &[u8] = br#"{"schema_version":1,"ok":false,"error":{
    "code":"FAKE-unknown-code","message":"FAKE error\r\n original"
}}"#;
