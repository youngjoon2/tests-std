use futures::{Future, StreamExt, future::poll_fn};
use hbs_agent::acp::*;
use hbs_rpc::RawValue;
use serde_json::{Value, json};
use std::{
    path::{Path, PathBuf},
    sync::{
        Mutex, MutexGuard,
        atomic::{AtomicU64, Ordering},
    },
    task::Poll,
};

static SERIAL: AtomicU64 = AtomicU64::new(0);
static TEST_LOCK: Mutex<()> = Mutex::new(());
pub fn serial() -> MutexGuard<'static, ()> {
    TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner())
}
pub fn raw(text: &str) -> Box<RawValue> {
    RawValue::from_string(text.into()).unwrap()
}
pub fn plan(turns: Value) -> Value {
    json!({"initialize":r#"{"protocolVersion":1,"agentCapabilities":{"future":{"x":1,"x":2}},"agentInfo":{"name":"synthetic-agent","version":"1"},"authMethods":[],"extension":1.23000000000000009}"#,
        "new":r#"{"sessionId":"synthetic-session","modes":{"future":true},"_meta":{"x":1,"x":2}}"#, "turns":turns})
}
pub fn text_prompt() -> Vec<Box<RawValue>> {
    vec![raw(r#"{"type":"text","text":"synthetic prompt"}"#)]
}
pub fn update(kind: &str) -> String {
    json!({"jsonrpc":"2.0","method":"session/update","params":{"sessionId":"synthetic-session","update":{"sessionUpdate":kind,"content":{"type":"text","text":"synthetic answer"}}}}).to_string()
}
pub fn permission(id: &str, kind: &str, paths: &[String], reject: bool) -> String {
    let mut options = vec![
        json!({"optionId":"yes","name":"Once","kind":"allow_once"}),
        json!({"optionId":"always","name":"Always","kind":"allow_always"}),
        json!({"optionId":"never","name":"Never","kind":"reject_always"}),
        json!({"optionId":"future","name":"Future","kind":"future-kind"}),
    ];
    if reject {
        options.push(json!({"optionId":"no","name":"Deny once","kind":"reject_once"}));
    }
    json!({"jsonrpc":"2.0","id":id,"method":"session/request_permission","params":{"sessionId":"synthetic-session","toolCall":{"toolCallId":"synthetic-tool","kind":kind,"title":"Agent supplied title","locations":paths.iter().map(|path| json!({"path":path})).collect::<Vec<_>>(),"rawInput":{"opaque":true}},"options":options}}).to_string()
}
pub struct Fixture {
    pub client: Option<Client>,
    pub events: Events,
    pub cwd: PathBuf,
    process: Process,
}
impl Fixture {
    pub async fn start(plan: Value) -> Self {
        let cwd = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../target/acp-tests")
            .join(format!(
                "fixture 공백-{}-{}",
                std::process::id(),
                SERIAL.fetch_add(1, Ordering::Relaxed)
            ));
        std::fs::create_dir_all(&cwd).unwrap();
        let cwd = cwd.canonicalize().unwrap();
        std::fs::write(cwd.join("acp-fixture-plan.json"), plan.to_string()).unwrap();
        let (client, events) = Client::launch(Launch {
            executable: std::env::current_exe().unwrap(),
            args: ["--exact", "peer::entry", "--nocapture", "--quiet"]
                .map(Into::into)
                .into(),
            workspace: cwd.clone(),
        })
        .await
        .unwrap();
        let process = Process::open(client.pid());
        Self {
            client: Some(client),
            events,
            cwd,
            process,
        }
    }
    pub fn client(&mut self) -> &mut Client {
        self.client.as_mut().unwrap()
    }
    pub async fn open(&mut self) -> (Initialization, SessionInfo) {
        let pending = self.client().initialize().unwrap();
        let initialization = drive(&mut self.events, pending).await.0.unwrap();
        let pending = self.client().new_session().unwrap();
        let session = drive(&mut self.events, pending).await.0.unwrap();
        (initialization, session)
    }
    pub async fn finish(&mut self) -> Vec<Value> {
        if let Some(client) = self.client.take() {
            client.close().await.unwrap();
        }
        assert!(self.process.ended());
        journal(&self.cwd)
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        if let Some(client) = self.client.take() {
            drop(client);
        }
        self.process.wait();
    }
}
pub fn journal(path: &Path) -> Vec<Value> {
    std::fs::read_to_string(path.join("received.jsonl"))
        .unwrap()
        .lines()
        .map(|s| serde_json::from_str(s).unwrap())
        .collect()
}
pub async fn drive<T>(events: &mut Events, future: impl Future<Output = T>) -> (T, Vec<Event>) {
    futures::pin_mut!(future);
    let mut seen = Vec::new();
    let result = poll_fn(|cx| {
        // Drain ordered notifications before returning the result; neither
        // sleep nor a timeout is needed for the scripted peer's barriers.
        while let Poll::Ready(Some(event)) = events.poll_next_unpin(cx) {
            seen.push(event);
        }
        future.as_mut().poll(cx)
    })
    .await;
    (result, seen)
}
pub async fn next_permission(events: &mut Events) -> (Permission, Resolution) {
    loop {
        if let Event::Permission {
            permission,
            resolution,
        } = events.next().await.unwrap()
        {
            return (permission, resolution);
        }
    }
}

// Minimal test-only Win32 handle observation. Never enumerate windows or
// processes. Handles refer only to fixture PIDs received from our own peer.
#[link(name = "kernel32")]
unsafe extern "system" {
    fn OpenProcess(access: u32, inherit: i32, pid: u32) -> *mut std::ffi::c_void;
    fn CloseHandle(handle: *mut std::ffi::c_void) -> i32;
    fn WaitForSingleObject(handle: *mut std::ffi::c_void, millis: u32) -> u32;
}
pub struct Process(*mut std::ffi::c_void);
impl Process {
    pub fn open(pid: u32) -> Self {
        let handle = unsafe { OpenProcess(0x00100000, 0, pid) };
        assert!(!handle.is_null());
        Self(handle)
    }
    pub fn ended(&self) -> bool {
        unsafe { WaitForSingleObject(self.0, 0) == 0 }
    }
    pub fn wait(&self) {
        assert_eq!(unsafe { WaitForSingleObject(self.0, u32::MAX) }, 0);
    }
}
impl Drop for Process {
    fn drop(&mut self) {
        assert_ne!(unsafe { CloseHandle(self.0) }, 0);
    }
}
