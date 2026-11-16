pub mod peer;
use futures::{StreamExt, executor::block_on};
use hbs_rpc::*;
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
            CreateEventW, INFINITE, OpenProcess, PROCESS_SYNCHRONIZE, SetEvent, WaitForSingleObject,
        },
    },
    core::PCWSTR,
};

pub const PRELUDE: &[u8] = b"\nrunning 1 test\n";
static SERIAL: AtomicU64 = AtomicU64::new(0);
pub fn directory() -> PathBuf {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/rpc-tests");
    let path = root.join(format!(
        "case-{}-{}",
        std::process::id(),
        SERIAL.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::create_dir_all(&path).unwrap();
    path.canonicalize().unwrap()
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
pub fn handle(pid: u32) -> OwnedHandle {
    unsafe { OwnedHandle::from_raw_handle(OpenProcess(PROCESS_SYNCHRONIZE, false, pid).unwrap().0) }
}
pub fn alive(handle: &OwnedHandle) -> bool {
    unsafe { WaitForSingleObject(HANDLE(handle.as_raw_handle()), 0) == WAIT_TIMEOUT }
}
pub fn ended(handle: &OwnedHandle) {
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
}
pub struct Fixture {
    pub cwd: PathBuf,
    pub connection: Option<Connection>,
    pub events: Events,
    pub processes: Vec<OwnedHandle>,
    pub release: Signal,
    pub eof: Signal,
}
impl Fixture {
    pub async fn start(mode: &str, policy: Termination) -> Self {
        let release = Signal::new();
        let eof = Signal::new();
        let mut launch = spec(mode, policy);
        env(&mut launch, "RPC_FIXTURE_RELEASE", &release.name);
        env(&mut launch, "RPC_FIXTURE_EOF", &eof.name);
        let cwd = launch.cwd.clone();
        let (connection, events) = connect(launch).await.unwrap();
        let processes = vec![handle(connection.pid())];
        let mut fixture = Self {
            cwd,
            connection: Some(connection),
            events,
            processes,
            release,
            eof,
        };
        // The peer is this Cargo integration-test executable selected by --exact.
        // libtest writes these two prelude lines; check them rather than hiding
        // them in product code. Peer exits before libtest's trailing summary.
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
}
impl Drop for Fixture {
    fn drop(&mut self) {
        // Assertion unwinding still cleans up every known peer. Cooperative
        // peers receive a test-only event, never a forced process termination.
        drop(self.connection.take());
        self.release.set();
        for process in &self.processes {
            ended(process);
        }
    }
}
pub fn test(work: impl Future<Output = ()>) {
    block_on(work);
}
