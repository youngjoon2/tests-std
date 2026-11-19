#![cfg(test)]
#![allow(clippy::unwrap_used, clippy::expect_used)]
//! Shared, process-free T074 consumer fixture. Include only from tests.
use super::{KnowledgeBackend, KnowledgeQuery, KnowledgeSource, QueryFuture};
use std::{
    future::poll_fn,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    task::{Poll, Waker},
};

pub fn bytes(query: KnowledgeQuery, surrogate: bool) -> &'static [u8] {
    match query {
        KnowledgeQuery::Capabilities if surrogate => {
            include_bytes!("../../hbs_hilbench/fixtures/capabilities-surrogate.json")
        }
        KnowledgeQuery::Capabilities => {
            include_bytes!("../../hbs_hilbench/fixtures/capabilities.json")
        }
        KnowledgeQuery::Catalog => include_bytes!("../../hbs_hilbench/fixtures/catalog.json"),
        KnowledgeQuery::KbStatus => include_bytes!("../../hbs_hilbench/fixtures/kb-status.json"),
    }
}

#[derive(Default)]
struct State {
    calls: Vec<(KnowledgeSource, KnowledgeQuery)>,
    waiting: bool,
    response: Option<Vec<u8>>,
    waker: Option<Waker>,
}
#[derive(Clone, Default)]
pub struct Queries(Arc<Mutex<State>>);
impl Queries {
    pub fn calls(&self) -> Vec<(KnowledgeSource, KnowledgeQuery)> {
        self.0.lock().unwrap().calls.clone()
    }
    pub fn respond(&self, bytes: &[u8]) {
        let mut state = self.0.lock().unwrap();
        assert!(state.waiting && state.response.is_none());
        state.response = Some(bytes.to_vec());
        if let Some(waker) = state.waker.take() {
            waker.wake();
        }
    }
    pub fn succeed(&self, surrogate: bool) {
        let query = self.calls().last().unwrap().1;
        self.respond(bytes(query, surrogate));
    }
}
impl KnowledgeBackend for Queries {
    fn query(&self, source: KnowledgeSource, query: KnowledgeQuery) -> QueryFuture {
        {
            let mut state = self.0.lock().unwrap();
            assert!(
                !state.waiting,
                "T074 decision 5: only one outstanding query"
            );
            state.waiting = true;
            state.calls.push((source, query));
        }
        let state = self.0.clone();
        Box::pin(async move {
            let stdout = poll_fn(|cx| {
                let mut state = state.lock().unwrap();
                if let Some(response) = state.response.take() {
                    state.waiting = false;
                    Poll::Ready(response)
                } else {
                    state.waker = Some(cx.waker().clone());
                    Poll::Pending
                }
            })
            .await;
            query.decode(stdout, b"FAKE diagnostic stderr".to_vec(), Some(0))
        })
    }
}

pub struct Sandbox(pub PathBuf);
impl Default for Sandbox {
    fn default() -> Self {
        let parent = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/t074-tests");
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
                    // Non-executable placeholder files. The injected backend alone runs.
                    for name in ["FAKE-a.exe", "FAKE-b.exe"] {
                        std::fs::write(root.join(name), b"FAKE ONLY").unwrap();
                    }
                    return Self(root);
                }
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => panic!("{e}"),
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
