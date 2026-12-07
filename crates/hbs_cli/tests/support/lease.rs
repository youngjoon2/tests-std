//! The control side's heartbeat of the process tests of the engine mode: the one copy (BB3,
//! FN-F16, J96 12). Before, eight tests each had their own.

use hbs_rpc::{Connection, Message, PendingResponse, RawValue, wait_until};
use hbs_wire::{control as c, device::Body};
use std::time::{Duration, Instant};

/// The app's heartbeat interval (`hbs_engine_client::HEARTBEAT_INTERVAL_MS`), well inside the
/// engine's 3 s lease (`hbs_cli.md` 22.5). The lease is the product's and stays.
pub const HEARTBEAT: Duration = Duration::from_millis(500);

/// The control owner's one real-time bound: a heartbeat each [`HEARTBEAT`], sent when it is due
/// whatever else the engine writes, so a run slowed by load keeps its control and the event a
/// case waits for decides its end (FU3-ENG L1, F3). Before FU3-ENG a heartbeat went only after a
/// quiet half second: a run whose progress kept coming, or a wait for an answer, sent none and
/// lost its control at 3 s.
///
/// It ends with `engine.shutdown`, as the app's does (`hbs_station` stops its heartbeat, then
/// sends it): an engine that answers it ends at once (`hbs_cli.md` 22.5), so a heartbeat that
/// falls due after that request has nobody to go to (GATE-TEST). Before, the loop that awaits an
/// answer sent it anyway: a case whose thread was held up there until the heartbeat fell due
/// failed on an engine that had answered and ended.
pub struct Lease {
    due: Instant,
    /// `engine.shutdown` is sent and not refused.
    closing: bool,
}

impl Lease {
    /// A lease whose first heartbeat is due at once.
    pub fn new() -> Self {
        Self {
            due: Instant::now(),
            closing: false,
        }
    }

    /// Sends the heartbeat on `connection` when it is due; the time until the next one. A
    /// connection that ended fails the case here. None is sent from `engine.shutdown` on.
    pub fn keep(&mut self, connection: &Connection) -> Duration {
        if self.closing {
            return HEARTBEAT;
        }
        let now = Instant::now();
        if now >= self.due {
            connection
                .notify(
                    c::Method::Heartbeat.as_str(),
                    Some(&c::Heartbeat {}.encode().unwrap()),
                )
                .unwrap();
            self.due = now + HEARTBEAT;
        }
        self.due.saturating_duration_since(now)
    }

    /// A request and its answer, the lease kept while the answer is awaited. `None` when `limit`
    /// passed first; a connection that ends without the answer fails the case.
    pub fn call(
        &mut self,
        connection: &mut Connection,
        method: c::Method,
        params: &RawValue,
        limit: Duration,
    ) -> Option<Message> {
        let pending = self.ask(connection, method, params);
        self.answer(connection, pending, limit)
    }

    /// Sends the request. `engine.shutdown` ends the heartbeats, one that is due going before it.
    fn ask(
        &mut self,
        connection: &mut Connection,
        method: c::Method,
        params: &RawValue,
    ) -> PendingResponse {
        if method == c::Method::Shutdown {
            self.keep(connection);
        }
        let pending = connection.request(method.as_str(), Some(params)).unwrap();
        self.closing = method == c::Method::Shutdown;
        pending
    }

    /// The answer to the request [`Lease::ask`] sent. An engine that refuses `engine.shutdown`
    /// (`busy`) goes on, and the heartbeats with it.
    fn answer(
        &mut self,
        connection: &Connection,
        mut pending: PendingResponse,
        limit: Duration,
    ) -> Option<Message> {
        let until = Instant::now() + limit;
        while Instant::now() < until {
            let slice = self.keep(connection);
            if let Ok(answer) = wait_until(&mut pending, slice) {
                let answer = answer.unwrap();
                if answer.field("error").is_some() {
                    self.closing = false;
                }
                return Some(answer);
            }
        }
        None
    }
}

mod tests {
    use super::*;
    use crate::support;
    use futures::executor::block_on;
    use hbs_rpc::{DevicePolicy, Environment, Exit, Intake, LaunchSpec, Reaped, Termination};
    use std::{
        fs,
        panic::{self, AssertUnwindSafe},
        path::{Path, PathBuf},
    };

    /// The hand handshake: `engine.initialize` and `engine.shutdown` with their answers.
    const HANDSHAKE: &str = include_str!("../../../../fixtures/s3/control/c_handshake.transcript");
    /// The hand refusal `busy` of a request `rpc:2` (its line `remote`), the id `engine.shutdown`
    /// has in the handshake.
    const FAULTS: &str = include_str!("../../../../fixtures/s3/control/client_faults.lines");
    /// The heartbeat as the control side writes it, by hand, its LF included.
    const BEAT: &str = include_str!("../../../../fixtures/s4/control/heartbeat.notification");

    /// Line `index` (from 0) of the handshake after `prefix`.
    fn handshake(prefix: &str, index: usize) -> &'static str {
        HANDSHAKE
            .lines()
            .filter_map(|line| line.strip_prefix(prefix))
            .nth(index)
            .unwrap()
    }

    fn params(index: usize) -> Box<RawValue> {
        let line = Message::parse(handshake("> ", index).as_bytes()).unwrap();
        line.field("params").unwrap().to_owned()
    }

    fn launched(executable: PathBuf, cwd: &Path) -> Connection {
        let (connection, _) = block_on(hbs_rpc::connect_device(
            LaunchSpec {
                executable,
                args: vec!["engine".into()],
                cwd: cwd.to_path_buf(),
                environment: Environment::ExplicitOnly(Vec::new()),
                termination: Termination::SafeOnEof,
            },
            DevicePolicy {
                classify: |_| Intake::Normal,
                reserve: 1,
            },
        ))
        .unwrap();
        connection
    }

    /// The replay peer in the place of the engine, in a new folder of the case, answering with
    /// `script` (its lines after the format line). Heartbeats are only written to its journal.
    fn stand_in(folder: &str, script: &str) -> PathBuf {
        let folder = support::case_folder().join(folder);
        fs::create_dir(&folder).unwrap();
        let program = folder.join("hbs.exe");
        fs::copy(support::built("hbs-peer.exe"), &program).unwrap();
        fs::write(
            hbs_testkit::peer::script_path(&program),
            format!("hbs-transcript 1\n! aside {BEAT}{script}"),
        )
        .unwrap();
        program
    }

    /// Waits for the program to exit with 0 and for the end of its output.
    fn ended(connection: &Connection) {
        let reaped = connection.reap_within(support::PROGRAM.case);
        assert!(
            matches!(reaped, Reaped::Exited(Exit { code: Some(0) })),
            "{reaped:?}"
        );
    }

    fn call(
        lease: &mut Lease,
        connection: &mut Connection,
        method: c::Method,
        params: &RawValue,
    ) -> Message {
        lease
            .call(connection, method, params, support::PROGRAM.case)
            .unwrap()
    }

    /// Runs `action`, which must panic, and returns its panic message.
    fn panic_message(action: impl FnOnce()) -> String {
        let payload = panic::catch_unwind(AssertUnwindSafe(action)).unwrap_err();
        *payload.downcast::<String>().unwrap()
    }

    /// The real engine answers `engine.shutdown` and ends; only then is the answer looked at,
    /// with a heartbeat due: the case does not fail, the answer is the engine's. Nothing here
    /// depends on time: the engine's end is waited for and the heartbeat is made due by hand. The
    /// slip: a heartbeat sent to the engine that has ended (`transport ended`).
    #[test]
    fn a_heartbeat_due_after_the_engine_answered_shutdown_and_ended_is_not_sent() {
        if support::supervised(
            "support::lease::tests::a_heartbeat_due_after_the_engine_answered_shutdown_and_ended_is_not_sent",
        ) {
            return;
        }
        support::assert_user_place_holds_nothing();
        let folder = support::case_folder();
        let executable = support::frozen_install(&folder.join("install"), support::Simulator::Real);
        let mut connection = launched(executable, &folder);
        let mut lease = Lease::new();
        let hello = call(
            &mut lease,
            &mut connection,
            c::Method::Initialize,
            &params(0),
        );
        assert!(hello.field("result").is_some(), "{}", hello.raw());
        let pending = lease.ask(&mut connection, c::Method::Shutdown, &params(1));
        ended(&connection);
        lease.due = Instant::now();
        let answer = lease
            .answer(&connection, pending, support::PROGRAM.case)
            .unwrap();
        assert_eq!(answer.raw(), handshake("< ", 1));
        lease.keep(&connection);
    }

    /// An engine that ends before `engine.shutdown` is sent fails the case at the next heartbeat
    /// and at the request itself, and one that ends at `engine.shutdown` without answering it
    /// fails the call. The engine is the replay peer; its end is waited for, the heartbeat is
    /// made due by hand. The slips: a heartbeat whose connection ended taken as sent, and the end
    /// taken for the answer.
    #[test]
    fn an_engine_that_ends_before_it_answered_shutdown_fails_the_case() {
        if support::supervised(
            "support::lease::tests::an_engine_that_ends_before_it_answered_shutdown_fails_the_case",
        ) {
            return;
        }
        let folder = support::case_folder();
        let initialize = format!("> {}\n< {}\n", handshake("> ", 0), handshake("< ", 0));

        let program = stand_in("before", &format!("{initialize}! exit 0\n"));
        let mut connection = launched(program, &folder);
        let mut lease = Lease::new();
        // No heartbeat while this peer answers and ends.
        lease.due = Instant::now() + support::LIMITS.case;
        call(
            &mut lease,
            &mut connection,
            c::Method::Initialize,
            &params(0),
        );
        ended(&connection);
        lease.due = Instant::now();
        let message = panic_message(|| {
            lease.keep(&connection);
        });
        assert!(message.contains("transport ended"), "{message}");
        // Not due: the request itself.
        lease.due = Instant::now() + support::LIMITS.case;
        let message = panic_message(|| {
            lease.ask(&mut connection, c::Method::Shutdown, &params(1));
        });
        assert!(message.contains("transport ended"), "{message}");

        let shutdown = format!("> {}\n", handshake("> ", 1));
        let program = stand_in("silent", &format!("{initialize}{shutdown}! exit 0\n"));
        let mut connection = launched(program, &folder);
        let mut lease = Lease::new();
        call(
            &mut lease,
            &mut connection,
            c::Method::Initialize,
            &params(0),
        );
        let message = panic_message(|| {
            call(&mut lease, &mut connection, c::Method::Shutdown, &params(1));
        });
        assert!(message.contains("NoResponse(StdoutClosed)"), "{message}");
    }

    /// A due heartbeat goes before `engine.shutdown`, none while its answer is awaited, and they
    /// go on once the engine refused it as busy: read from the replay peer's journal. The slips:
    /// a refused shutdown that leaves the run without its heartbeats, and the lease left unkept
    /// at the request.
    #[test]
    fn a_refused_shutdown_keeps_the_heartbeats() {
        if support::supervised("support::lease::tests::a_refused_shutdown_keeps_the_heartbeats") {
            return;
        }
        let busy = FAULTS
            .lines()
            .find_map(|line| line.strip_prefix("remote = "))
            .unwrap();
        let program = stand_in(
            "busy",
            &format!(
                "> {}\n< {}\n> {}\n< {busy}\n! hold\n",
                handshake("> ", 0),
                handshake("< ", 0),
                handshake("> ", 1),
            ),
        );
        let mut connection = launched(program.clone(), &support::case_folder());
        let mut lease = Lease::new();
        // No heartbeat of the handshake: those of the shutdown alone are counted.
        lease.due = Instant::now() + support::LIMITS.case;
        call(
            &mut lease,
            &mut connection,
            c::Method::Initialize,
            &params(0),
        );
        lease.due = Instant::now();
        let refused = call(&mut lease, &mut connection, c::Method::Shutdown, &params(1));
        assert_eq!(refused.raw(), busy);
        lease.due = Instant::now();
        lease.keep(&connection);
        connection.close_stdin();
        ended(&connection);
        let journal = fs::read_to_string(hbs_testkit::peer::journal_path(&program)).unwrap();
        let written: Vec<&str> = journal
            .lines()
            .filter(|line| !line.starts_with("# "))
            .collect();
        let beat = BEAT.trim_end();
        assert_eq!(
            written,
            [handshake("> ", 0), beat, handshake("> ", 1), beat]
        );
    }
}
