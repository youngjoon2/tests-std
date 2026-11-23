pub mod kit;
pub mod peer;
use futures::StreamExt;
pub use futures::executor::block_on;
use hbs_rpc::*;
pub use kit::supervised;
use std::{
    ffi::OsString,
    os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle},
    path::PathBuf,
    sync::atomic::{AtomicU64, Ordering},
};
use windows::{
    Win32::{
        Foundation::{HANDLE, WAIT_OBJECT_0, WAIT_TIMEOUT},
        System::Threading::{
            CreateEventW, INFINITE, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION,
            PROCESS_SYNCHRONIZE, SetEvent, WaitForSingleObject,
        },
    },
    core::PCWSTR,
};

pub const PRELUDE: &[u8] = b"\nrunning 1 test\n";
static SERIAL: AtomicU64 = AtomicU64::new(0);
pub fn directory() -> PathBuf {
    kit::directory("peer").canonicalize().unwrap()
}
pub fn spec(mode: &str, policy: Termination) -> LaunchSpec {
    LaunchSpec {
        executable: std::env::current_exe().unwrap(),
        args: [
            "--exact",
            "support::peer::entry",
            "--nocapture",
            "--quiet",
            "--",
        ]
        .into_iter()
        .map(OsString::from)
        .collect(),
        cwd: directory(),
        environment: Environment::ExplicitOnly(vec![("RPC_FIXTURE_MODE".into(), mode.into())]),
        termination: policy,
    }
}
pub fn env(spec: &mut LaunchSpec, key: &str, value: impl Into<OsString>) {
    match &mut spec.environment {
        Environment::ExplicitOnly(pairs) | Environment::InheritAndOverride(pairs) => {
            pairs.push((key.into(), value.into()))
        }
    }
}
pub fn native_fixture_command(mode: &str) -> std::process::Command {
    // Test bootstrap deliberately does not use the transport under test. Its
    // explicit CREATE_NO_WINDOW gives console-isolation tests their own session.
    let launch = spec(mode, Termination::Cooperative);
    let mut command = std::process::Command::new(&launch.executable);
    command
        .args(&launch.args)
        .current_dir(&launch.cwd)
        .env_clear();
    let Environment::ExplicitOnly(pairs) = launch.environment else {
        panic!()
    };
    command.envs(pairs);
    command
}
pub fn raw(text: &str) -> Box<RawValue> {
    RawValue::from_string(text.into()).unwrap()
}
/// The receive classes the device tests use, on both ends: `log`
/// notifications are lossy, `urgent` requests urgent, the rest normal.
pub fn classify(message: &Message) -> Intake {
    match &message.kind {
        MessageKind::Notification { method } if method == "log" => Intake::Lossy,
        MessageKind::Request { method, .. } if method == "urgent" => Intake::Urgent,
        _ => Intake::Normal,
    }
}
pub fn handle(pid: u32) -> OwnedHandle {
    unsafe {
        OwnedHandle::from_raw_handle(
            OpenProcess(
                PROCESS_SYNCHRONIZE | PROCESS_QUERY_LIMITED_INFORMATION,
                false,
                pid,
            )
            .unwrap()
            .0,
        )
    }
}
pub fn alive(handle: &OwnedHandle) -> bool {
    unsafe { WaitForSingleObject(HANDLE(handle.as_raw_handle()), 0) == WAIT_TIMEOUT }
}
pub fn ended(handle: &OwnedHandle) {
    // Runs inside a bounded worker, including when called during Drop. The
    // supervisor reaps the whole worker tree if this event never arrives.
    assert_eq!(
        unsafe { WaitForSingleObject(HANDLE(handle.as_raw_handle()), INFINITE) },
        WAIT_OBJECT_0
    );
}
pub struct Signal {
    pub name: String,
    pub handle: OwnedHandle,
}
impl Signal {
    pub fn new() -> Self {
        let name = format!(
            "Local\\rpc-fixture-{}-{}",
            std::process::id(),
            SERIAL.fetch_add(1, Ordering::Relaxed)
        );
        let wide: Vec<_> = name.encode_utf16().chain(Some(0)).collect();
        let handle = unsafe {
            OwnedHandle::from_raw_handle(
                CreateEventW(None, true, false, PCWSTR(wide.as_ptr()))
                    .unwrap()
                    .0,
            )
        };
        Self { name, handle }
    }
    pub fn set(&self) {
        unsafe {
            SetEvent(HANDLE(self.handle.as_raw_handle())).unwrap();
        }
    }
    pub fn wait(&self) {
        ended(&self.handle);
    }
    /// Whether the event is set now, without waiting.
    pub fn is_set(&self) -> bool {
        !alive(&self.handle)
    }
}
pub struct Fixture {
    pub cwd: PathBuf,
    pub connection: Option<Connection>,
    pub events: Events,
    pub processes: Vec<OwnedHandle>,
    pub release: Signal,
    pub eof: Signal,
    pub start: Signal,
    pub ready: Signal,
}
impl Fixture {
    /// A peer on a `connect` connection.
    pub async fn start(mode: &str, policy: Termination) -> Self {
        Self::launch(mode, policy, None).await
    }
    /// A peer on a `connect_device` connection with the tests' classes.
    pub async fn device(mode: &str, policy: Termination) -> Self {
        Self::launch(
            mode,
            policy,
            Some(DevicePolicy {
                classify,
                reserve: 0,
            }),
        )
        .await
    }
    async fn launch(mode: &str, policy: Termination, device: Option<DevicePolicy>) -> Self {
        let release = Signal::new();
        let eof = Signal::new();
        let start = Signal::new();
        let ready = Signal::new();
        let mut launch = spec(mode, policy);
        env(&mut launch, "RPC_FIXTURE_RELEASE", &release.name);
        env(&mut launch, "RPC_FIXTURE_EOF", &eof.name);
        env(&mut launch, "RPC_FIXTURE_START", &start.name);
        env(&mut launch, "RPC_FIXTURE_READY", &ready.name);
        let cwd = launch.cwd.clone();
        let (connection, events) = match device {
            Some(policy) => connect_device(launch, policy).await,
            None => connect(launch).await,
        }
        .unwrap();
        let processes = vec![handle(connection.pid())];
        let mut fixture = Self {
            cwd,
            connection: Some(connection),
            events,
            processes,
            release,
            eof,
            start,
            ready,
        };
        // The peer is this Cargo integration-test executable selected by --exact.
        // libtest writes these two prelude lines; check them rather than hiding
        // them in product code. Peer exits before libtest's trailing summary.
        // A device connection queues them too: lossy faults, but the queue is empty.
        for expected in [b"".as_slice(), b"running 1 test".as_slice()] {
            match fixture.events.next().await.unwrap() {
                Event::Fault(error) => {
                    assert_eq!(error.kind, ErrorKind::InvalidJson);
                    assert_eq!(error.excerpt, expected);
                }
                event => panic!("unexpected test harness prelude: {event:?}"),
            }
        }
        let ready = fixture.message().await;
        assert_eq!(ready.field("method").unwrap().get(), "\"ready\"");
        fixture
    }
    pub fn conn(&mut self) -> &mut Connection {
        self.connection.as_mut().unwrap()
    }
    pub async fn message(&mut self) -> Message {
        match self.events.next().await.unwrap() {
            Event::Message(message) => message,
            event => panic!("expected message: {event:?}"),
        }
    }
    pub fn track(&mut self, pid: u32) {
        self.processes.push(handle(pid));
    }
    /// The peer's journal of the lines it received, one message per line.
    pub fn journal(&self) -> Vec<Message> {
        std::fs::read_to_string(self.cwd.join("received.jsonl"))
            .unwrap()
            .lines()
            .map(|line| Message::parse(line.as_bytes()).unwrap())
            .collect()
    }
    /// Wait for the peer's exit and assert it was 0, showing the peer's
    /// stderr (its failed assertions) otherwise. Consumes the events.
    pub async fn exited_cleanly(&mut self) {
        let exit = self.conn().wait().await;
        let mut stderr = Vec::new();
        while let Some(event) = self.events.next().await {
            if let Event::Stderr(bytes) = event {
                stderr.extend(bytes);
            }
        }
        assert!(
            matches!(exit, Ok(Exit { code: Some(0) })),
            "peer exit {exit:?}; its stderr:\n{}",
            String::from_utf8_lossy(&stderr)
        );
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        // Assertion unwinding still cleans up every known peer. Cooperative
        // peers receive a test-only event, never a forced process termination.
        drop(self.connection.take());
        self.release.set();
        self.start.set();
        for process in &self.processes {
            ended(process);
        }
    }
}
pub fn test(work: impl Future<Output = ()>) {
    block_on(work);
}
