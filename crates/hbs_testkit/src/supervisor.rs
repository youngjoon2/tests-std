//! The bounded supervisor (TS-11): one test case runs again as a worker process inside an
//! owned Windows job, and the supervising test passes only when that worker passed.
//!
//! Rewritten from the test supervisor of the stand-in crate at tag `pre-pivot`: the fixed
//! limits became [`Limits`], the completion-message wait became a member-list wait
//! (`job.rs`), and the async helper is gone.

use crate::{
    job,
    job::Job,
    scratch,
    turns::{Sharing, TURNS},
    user,
};
use std::{
    fs::{self, File},
    io::{self, ErrorKind, Read, Seek, SeekFrom, Write},
    os::windows::{io::AsRawHandle, process::CommandExt},
    path::Path,
    process::{Command, ExitStatus, Stdio},
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, Instant},
};

/// The two limits of a supervised case. They are test constants, not product timeouts.
#[derive(Clone, Copy, Debug)]
pub struct Limits {
    /// How long the worker (or, in `run_bounded`, the program) may run.
    pub case: Duration,
    /// How long ending the owned tree may take once the case is over.
    pub reap: Duration,
}

/// Which side of a supervised test the caller is on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    /// The worker passed; the test returns at once.
    Supervisor,
    /// The test body runs here, inside the owned job.
    Worker,
}

/// libtest `--skip` value that marks a worker; the test name follows it. The spaces keep it
/// from matching any test name, so the filter is inert.
pub(crate) const WORKER_MARKER: &str = "hbs-testkit worker ";
pub(crate) const BARRIER: u8 = 1;
/// Files of a case folder. The worker's working folder is the case folder.
const ENTRY_FILE: &str = "testkit-worker.entered";
const STDOUT_FILE: &str = "testkit-worker.stdout";
const STDERR_FILE: &str = "testkit-worker.stderr";
/// How much of each output file a failure message carries.
const TAIL_BYTES: u64 = 64 * 1024;

/// Set when this process entered its test as a worker behind the barrier.
static ENTERED: AtomicBool = AtomicBool::new(false);

/// Runs the calling test as a bounded, owned worker process.
///
/// Call it first in the test function, before anything that starts a process:
///
/// ```text
/// use hbs_testkit::{Limits, Role, supervise};
/// use std::time::Duration;
///
/// const LIMITS: Limits = Limits { case: Duration::from_secs(60), reap: Duration::from_secs(10) };
///
/// #[test]
/// fn launches_a_peer() {
///     if supervise("module::launches_a_peer", LIMITS) == Role::Supervisor {
///         return;
///     }
///     // The body runs in the worker.
/// }
/// ```
///
/// In the test process it runs the same test executable again for exactly `test_name`, with its
/// working folder set to a new case folder under `target\testkit\` and its `USERPROFILE` to a new
/// user folder there ([`crate::user_folder`]: the app data of what the test starts is a test's,
/// never that of the person at this PC), assigns it to a job that ends every member when closed,
/// and only then releases it through a one-byte stdin barrier.
/// It waits for the worker up to `limits.case`, ends whatever is left in the job (on success
/// too) within `limits.reap`, and returns [`Role::Supervisor`] when the worker exited with 0
/// after entering exactly `test_name`. The case folder and the user folder are removed then.
///
/// In the worker it waits for the barrier, sees that Windows forms the app data folders in that
/// user folder, records the test it entered and returns [`Role::Worker`].
///
/// The case takes a shared turn of the test process first: it runs beside the other cases
/// supervised with `supervise`, and waits while a case supervised with [`supervise_alone`] waits
/// or runs.
///
/// # Panics
///
/// With the worker's stdout and stderr tails and what was waited for, when the case limit
/// passes, when the worker fails, when the job is not seen empty within the reap limit, or when
/// the worker never entered `test_name` (a run of zero tests does not pass). Also when
/// `test_name` is not the name of the calling test, and inside a worker when `test_name` is not
/// the worker's own test.
pub fn supervise(test_name: &str, limits: Limits) -> Role {
    supervise_with(test_name, limits, Sharing::Shared)
}

/// [`supervise`] for a case whose worker runs while no other supervised case of this test
/// process runs (FU3-CONF): a case whose verdict a product deadline decides, which the load of
/// the other cases of the process could flip.
///
/// Before its worker starts, the case waits until the supervised cases running now have ended
/// (an event, not a time), and the cases supervised after it wait until it has ended. The wait
/// is not part of the case limit. The worker side is that of `supervise`. Other test processes
/// are not held back.
///
/// # Panics
///
/// As [`supervise`].
pub fn supervise_alone(test_name: &str, limits: Limits) -> Role {
    supervise_with(test_name, limits, Sharing::Alone)
}

fn supervise_with(test_name: &str, limits: Limits, sharing: Sharing) -> Role {
    let called = if sharing == Sharing::Alone {
        "supervise_alone"
    } else {
        "supervise"
    };
    match worker_test() {
        Some(own) if own == test_name => {
            enter_worker(called, test_name);
            Role::Worker
        }
        Some(own) => panic!(
            "{called}(\"{test_name}\") was called in the worker of {own}; a worker supervises nothing but its own test"
        ),
        None => {
            check_calling_test(called, test_name);
            let _turn = TURNS.take(test_name, sharing);
            let case = scratch::scratch_dir("case");
            let user = scratch::scratch_dir("user");
            run_case(test_name, limits, &case, &user);
            Role::Supervisor
        }
    }
}

/// True in a worker that passed the barrier: its job owns whatever it starts, and the app data of
/// whatever it starts is in its own [`crate::user_folder`].
pub fn in_worker() -> bool {
    ENTERED.load(Ordering::SeqCst)
}

/// The test this process is a worker of, from the `--skip` marker.
fn worker_test() -> Option<String> {
    std::env::args_os().find_map(|arg| {
        arg.to_str()
            .and_then(|text| text.strip_prefix(WORKER_MARKER))
            .map(str::to_owned)
    })
}

fn check_calling_test(called: &str, test_name: &str) {
    let current = std::thread::current();
    match current.name() {
        Some(name) if name == test_name => {}
        Some(name) => panic!(
            "{called}(\"{test_name}\") was called from test {name}; pass the calling test's own name"
        ),
        None => panic!(
            "{called}(\"{test_name}\") was called from an unnamed thread; call it on the test's own thread"
        ),
    }
}

fn enter_worker(called: &str, test_name: &str) {
    if in_worker() {
        panic!("{called}(\"{test_name}\") was called twice in its worker");
    }
    let mut byte = [0_u8; 1];
    match io::stdin().read_exact(&mut byte) {
        Ok(()) if byte[0] == BARRIER => {}
        Ok(()) => panic!(
            "worker of {test_name}: the barrier byte was {} instead of {BARRIER}",
            byte[0]
        ),
        Err(error) => {
            panic!("worker of {test_name}: the supervisor did not release the barrier: {error}")
        }
    }
    user::check(test_name);
    let entered = std::thread::current()
        .name()
        .unwrap_or("<unnamed thread>")
        .to_owned();
    let record =
        File::create_new(ENTRY_FILE).and_then(|mut file| file.write_all(entered.as_bytes()));
    if let Err(error) = record {
        panic!("worker of {test_name}: recording the entered test in {ENTRY_FILE} failed: {error}");
    }
    ENTERED.store(true, Ordering::SeqCst);
}

/// The worker launch, wait, reap and checks of one case, in the given (new, empty) case folder
/// and user folder. On success both are removed; on failure they are kept and named in the
/// message.
pub(crate) fn run_case(test_name: &str, limits: Limits, case: &Path, user: &Path) {
    user::prepare(test_name, user);
    let stdout_path = case.join(STDOUT_FILE);
    let stderr_path = case.join(STDERR_FILE);
    let stdout = create_case_file(test_name, &stdout_path);
    let stderr = create_case_file(test_name, &stderr_path);
    let job = match Job::new() {
        Ok(job) => job,
        Err(error) => panic!("supervised test {test_name}: creating the owned job failed: {error}"),
    };
    let program = match std::env::current_exe() {
        Ok(program) => program,
        Err(error) => {
            panic!("supervised test {test_name}: naming the test executable failed: {error}")
        }
    };
    let spawned = Command::new(&program)
        .args([
            "--exact",
            test_name,
            "--nocapture",
            "--test-threads=1",
            "--skip",
        ])
        .arg(format!("{WORKER_MARKER}{test_name}"))
        .current_dir(case)
        .env(user::VARIABLE, user)
        .stdin(Stdio::piped())
        .stdout(stdout)
        .stderr(stderr)
        .creation_flags(job::CREATE_NO_WINDOW)
        .spawn();
    let mut child = match spawned {
        Ok(child) => child,
        Err(error) => panic!(
            "supervised test {test_name}: launching the worker {} failed: {error}",
            program.display()
        ),
    };
    // Nothing can be started by the worker before this assignment: it waits for the barrier.
    if let Err(error) = job.assign(child.as_raw_handle()) {
        let cleanup = child.kill().and_then(|()| child.wait());
        panic!(
            "supervised test {test_name}: assigning the worker to its job failed: {error}; the worker never passed the barrier and was ended ({cleanup:?})"
        );
    }
    let start = Instant::now();
    // Dropping the pipe after the byte closes the worker's stdin.
    let barrier = match child.stdin.take() {
        Some(mut stdin) => stdin.write_all(&[BARRIER]),
        None => Err(io::Error::other("the worker has no stdin pipe")),
    };
    let finished = job::wait_process(
        child.as_raw_handle(),
        job::deadline_after(start, limits.case),
    );
    let elapsed = start.elapsed();
    // Reap on every path: a passing worker may still have left processes behind.
    let reap_start = Instant::now();
    let reaped = job.reap_by(job::deadline_after(reap_start, limits.reap));
    let reap_elapsed = reap_start.elapsed();
    let status = child.try_wait();
    let report = Report {
        test_name,
        limits,
        case,
        user,
        barrier,
        finished,
        elapsed,
        reaped,
        reap_elapsed,
        status,
        entered: fs::read(case.join(ENTRY_FILE)),
        stdout: tail(&stdout_path),
        stderr: tail(&stderr_path),
    };
    report.check();
    user::remove(test_name, user);
    if let Err(error) = fs::remove_dir_all(case) {
        panic!(
            "supervised test {test_name} passed, but removing its case folder {} failed: {error}",
            case.display()
        );
    }
}

fn create_case_file(test_name: &str, path: &Path) -> File {
    match File::create_new(path) {
        Ok(file) => file,
        Err(error) => panic!(
            "supervised test {test_name}: creating {} failed: {error}",
            path.display()
        ),
    }
}

/// The last `TAIL_BYTES` of a file, or why it could not be read.
fn tail(path: &Path) -> String {
    let read = || -> io::Result<String> {
        let mut file = File::open(path)?;
        let length = file.metadata()?.len();
        file.seek(SeekFrom::Start(length.saturating_sub(TAIL_BYTES)))?;
        let mut bytes = Vec::new();
        file.read_to_end(&mut bytes)?;
        Ok(String::from_utf8_lossy(&bytes).into_owned())
    };
    read().unwrap_or_else(|error| format!("<not readable: {error}>"))
}

struct Report<'a> {
    test_name: &'a str,
    limits: Limits,
    case: &'a Path,
    user: &'a Path,
    barrier: io::Result<()>,
    finished: io::Result<bool>,
    elapsed: Duration,
    reaped: Result<(), job::ReapError>,
    reap_elapsed: Duration,
    status: io::Result<Option<ExitStatus>>,
    entered: io::Result<Vec<u8>>,
    stdout: String,
    stderr: String,
}

impl Report<'_> {
    /// Panics with the full report at the first failed check, in this order: reap, case limit,
    /// worker exit, entry.
    fn check(&self) {
        if self.reaped.is_err() {
            self.fail("the owned tree was not seen empty within the reap limit");
        }
        match &self.finished {
            Ok(true) => {}
            Ok(false) => self.fail("the case limit passed before the worker exited"),
            Err(_) => self.fail("waiting for the worker failed"),
        }
        match &self.status {
            Ok(Some(status)) if status.success() => {}
            _ => self.fail("the worker failed"),
        }
        match &self.entered {
            Ok(name) if name.as_slice() == self.test_name.as_bytes() => {}
            Ok(_) => self.fail("the worker entered another test"),
            Err(error) if error.kind() == ErrorKind::NotFound => {
                self.fail("the worker never entered the test (a run of zero tests does not pass)")
            }
            Err(_) => self.fail("the worker's entry record could not be read"),
        }
    }

    fn fail(&self, problem: &str) -> ! {
        let finished = match &self.finished {
            Ok(true) => "the worker exited".to_owned(),
            Ok(false) => "the worker was still running at the case limit".to_owned(),
            Err(error) => format!("waiting failed: {error}"),
        };
        let reaped = match &self.reaped {
            Ok(()) => "the owned tree was reaped".to_owned(),
            Err(error) => error.to_string(),
        };
        let status = match &self.status {
            Ok(Some(status)) => match status.code() {
                Some(code) => format!("exit code {code}"),
                None => format!("{status}"),
            },
            Ok(None) => "still running".to_owned(),
            Err(error) => format!("not known: {error}"),
        };
        let barrier = match &self.barrier {
            Ok(()) => "released".to_owned(),
            Err(error) => format!("not released: {error}"),
        };
        let entered = match &self.entered {
            Ok(name) => format!("entered {}", String::from_utf8_lossy(name)),
            Err(error) if error.kind() == ErrorKind::NotFound => "no test entered".to_owned(),
            Err(error) => format!("not readable: {error}"),
        };
        panic!(
            "supervised test {name}: {problem}\n\
             waited for: the worker of {name} to exit within the case limit {case:?}, then its owned tree to become empty within the reap limit {reap:?}\n\
             case: {finished} after {elapsed:?}\n\
             reap: {reaped} after {reap_elapsed:?}\n\
             worker: {status}; barrier {barrier}; {entered}\n\
             case folder (kept): {folder}\n\
             user folder (kept): {user}\n\
             --- worker stdout (last {TAIL_BYTES} bytes) ---\n{stdout}\n\
             --- worker stderr (last {TAIL_BYTES} bytes) ---\n{stderr}",
            name = self.test_name,
            case = self.limits.case,
            reap = self.limits.reap,
            elapsed = self.elapsed,
            reap_elapsed = self.reap_elapsed,
            folder = self.case.display(),
            user = self.user.display(),
            stdout = self.stdout,
            stderr = self.stderr,
        );
    }
}

#[cfg(test)]
mod tests {
    //! Regressions of the supervisor's failure paths and of its reap. Each outer test is itself
    //! supervised and, in its worker, runs one inner case with `run_case` or reaps a job of its
    //! own. The inner tests do nothing unless this process is their worker, so a plain test run
    //! passes them at once.
    use super::*;
    use std::{
        io::BufRead,
        os::windows::fs::OpenOptionsExt,
        panic::{self, AssertUnwindSafe},
    };

    const OUTER: Limits = Limits {
        case: Duration::from_secs(120),
        reap: Duration::from_secs(30),
    };
    const INNER: Limits = Limits {
        case: Duration::from_secs(60),
        reap: Duration::from_secs(30),
    };
    const DESCENDANT_MARKER: &str = "hbs-testkit parked descendant";
    const DESCENDANT_READY: &str = "descendant holds its lifetime file";

    fn is_worker_of(test_name: &str) -> bool {
        worker_test().as_deref() == Some(test_name)
    }

    /// Runs one inner case in a fresh folder and returns its panic message, or None if it passed.
    fn inner_case(test_name: &str, limits: Limits) -> (Option<String>, std::path::PathBuf) {
        let case = scratch::scratch_dir("inner");
        // In this worker's own case folder, which goes when the outer test passes.
        let user = scratch::reserve(&std::env::current_dir().unwrap(), "inner-user");
        let outcome = panic::catch_unwind(AssertUnwindSafe(|| {
            run_case(test_name, limits, &case, &user)
        }));
        let message = outcome
            .err()
            .map(|payload| match payload.downcast::<String>() {
                Ok(text) => *text,
                Err(_) => "<panic payload is not a String>".to_owned(),
            });
        (message, case)
    }

    /// A file only this process may open; it stays locked until the process ends.
    fn lifetime_file(path: &Path) -> File {
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .share_mode(0)
            .open(path)
            .unwrap();
        write!(file, "{}", std::process::id()).unwrap();
        file
    }

    #[test]
    fn a_stalled_worker_is_reported_with_what_it_waited_for_and_its_tree_reaped() {
        if supervise(
            "supervisor::tests::a_stalled_worker_is_reported_with_what_it_waited_for_and_its_tree_reaped",
            OUTER,
        ) == Role::Supervisor
        {
            return;
        }
        let limits = Limits {
            case: Duration::from_secs(10),
            reap: Duration::from_secs(30),
        };
        let (message, case) = inner_case("supervisor::tests::stalling_worker", limits);
        let message = message.expect("a stalled worker must fail its case");
        for expected in [
            "supervised test supervisor::tests::stalling_worker: the case limit passed before the worker exited",
            "within the case limit 10s",
            "the worker was still running at the case limit",
            "reap: the owned tree was reaped",
            "waiting for a reply from the silent peer, with a live descendant",
        ] {
            assert!(
                message.contains(expected),
                "missing {expected:?} in:\n{message}"
            );
        }
        // Both processes held these files exclusively. They can be removed only when both
        // processes have ended, and both wrote their process identifiers first.
        for file in ["worker-live", "descendant-live"] {
            let pid: u32 = fs::read_to_string(case.join(file))
                .unwrap()
                .parse()
                .unwrap();
            assert_ne!(pid, 0);
            assert_ne!(pid, std::process::id());
        }
        fs::remove_dir_all(&case).unwrap();
    }

    /// This test executable for the parked descendant only, in the current folder.
    fn descendant_command() -> Command {
        let mut command = Command::new(std::env::current_exe().unwrap());
        command
            .args([
                "--exact",
                "supervisor::tests::parked_descendant",
                "--nocapture",
                "--skip",
                DESCENDANT_MARKER,
            ])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .creation_flags(job::CREATE_NO_WINDOW);
        command
    }

    /// Waits until the descendant holds its lifetime file.
    fn wait_until_ready(descendant: &mut std::process::Child) {
        let ready = io::BufReader::new(descendant.stdout.take().unwrap())
            .lines()
            .any(|line| line.unwrap().ends_with(DESCENDANT_READY));
        assert!(ready, "the descendant must hold its file first");
    }

    /// Starts the parked descendant and waits until it holds its lifetime file.
    fn start_descendant() -> std::process::Child {
        let mut descendant = descendant_command().spawn().unwrap();
        wait_until_ready(&mut descendant);
        descendant
    }

    #[test]
    #[allow(
        clippy::zombie_processes,
        reason = "the member is left running on purpose; the reap under test ends it"
    )]
    fn a_reap_returns_only_after_the_processes_it_ended_closed_their_handles() {
        if supervise(
            "supervisor::tests::a_reap_returns_only_after_the_processes_it_ended_closed_their_handles",
            OUTER,
        ) == Role::Supervisor
        {
            return;
        }
        // A member of a job of its own, started like a program of run_bounded: suspended,
        // assigned, resumed. Its working folder is this worker's case folder.
        let owned = Job::new().unwrap();
        let mut member = descendant_command()
            .creation_flags(job::CREATE_NO_WINDOW | job::CREATE_SUSPENDED)
            .spawn()
            .unwrap();
        job::start_suspended(&mut member, |member| owned.assign(member.as_raw_handle())).unwrap();
        wait_until_ready(&mut member);
        // From here on only the job knows the member, like a process a program leaves running.
        drop(member);
        owned
            .reap_by(job::deadline_after(Instant::now(), INNER.reap))
            .unwrap();
        // The member held this file exclusively until Windows closed its handles. A reap that
        // returned once the member left the job's list, before its handles were closed, fails
        // here with a sharing violation (os error 32).
        let pid: u32 = fs::read_to_string("descendant-live")
            .unwrap()
            .parse()
            .unwrap();
        assert_ne!(pid, std::process::id());
        fs::remove_file("descendant-live").unwrap();
    }

    fn waits(child: &std::process::Child) -> bool {
        job::child_threads(child)
            .unwrap()
            .iter()
            .any(|thread| thread.suspended)
    }

    #[test]
    fn a_program_its_job_refuses_never_runs_and_is_the_only_one_ended() {
        if supervise(
            "supervisor::tests::a_program_its_job_refuses_never_runs_and_is_the_only_one_ended",
            OUTER,
        ) == Role::Supervisor
        {
            return;
        }
        // Catches a program resumed before it joins its job (it no longer waits when the join is
        // asked), a refused program left behind (it has not ended) and an ended neighbour.
        let suspended = || {
            descendant_command()
                .creation_flags(job::CREATE_NO_WINDOW | job::CREATE_SUSPENDED)
                .spawn()
                .unwrap()
        };
        let (mut refused, mut neighbour) = (suspended(), suspended());
        let mut waited = false;
        let error = job::start_suspended(&mut refused, |child| {
            waited = waits(child);
            Err(io::Error::other("EXAMPLE refusal"))
        })
        .unwrap_err();
        assert!(waited, "the program ran before it joined its job");
        let message = error.to_string();
        assert!(
            message.starts_with("EXAMPLE refusal; it was ended (Ok("),
            "{message}"
        );
        let ended = job::wait_process(refused.as_raw_handle(), Instant::now()).unwrap();
        assert!(ended);
        assert!(!Path::new("descendant-live").exists());
        assert!(waits(&neighbour));
        neighbour.kill().unwrap();
        neighbour.wait().unwrap();
    }

    #[test]
    fn a_program_that_did_not_wait_to_join_its_job_is_refused_and_ended() {
        if supervise(
            "supervisor::tests::a_program_that_did_not_wait_to_join_its_job_is_refused_and_ended",
            OUTER,
        ) == Role::Supervisor
        {
            return;
        }
        // A launch that loses CREATE_SUSPENDED runs its program before the job owns it: the
        // start sees that nothing waited and fails.
        let owned = Job::new().unwrap();
        let mut running = descendant_command().spawn().unwrap();
        let error = job::start_suspended(&mut running, |child| owned.assign(child.as_raw_handle()))
            .unwrap_err();
        let message = error.to_string();
        assert!(message.contains("has no suspended thread"), "{message}");
        let ended = job::wait_process(running.as_raw_handle(), Instant::now()).unwrap();
        assert!(ended);
    }

    #[test]
    fn a_thread_of_another_process_is_never_resumed() {
        if supervise(
            "supervisor::tests::a_thread_of_another_process_is_never_resumed",
            OUTER,
        ) == Role::Supervisor
        {
            return;
        }
        // The identifier of a listed thread that is gone can name a thread of another process by
        // the time it is opened; modelled with the other process's own waiting thread. Catches a
        // resume that trusts the identifier.
        let mut children = [(); 2].map(|()| {
            descendant_command()
                .creation_flags(job::CREATE_NO_WINDOW | job::CREATE_SUSPENDED)
                .spawn()
                .unwrap()
        });
        for thread in job::child_threads(&children[1]).unwrap() {
            let error = job::resume_thread(&children[0], thread.id).unwrap_err();
            assert!(error.to_string().contains("is not a thread of process"));
        }
        assert!(children.iter().all(waits));
        for child in &mut children {
            child.kill().unwrap();
            child.wait().unwrap();
        }
    }

    #[test]
    #[allow(
        clippy::zombie_processes,
        reason = "the descendant must stay alive; the supervisor under test reaps it"
    )]
    fn stalling_worker() {
        let name = "supervisor::tests::stalling_worker";
        if !is_worker_of(name) {
            return;
        }
        assert_eq!(supervise(name, INNER), Role::Worker);
        let _live = lifetime_file(Path::new("worker-live"));
        let _descendant = start_descendant();
        eprintln!("waiting for a reply from the silent peer, with a live descendant");
        loop {
            std::thread::park();
        }
    }

    #[test]
    fn parked_descendant() {
        if !std::env::args().any(|arg| arg == DESCENDANT_MARKER) {
            return;
        }
        let _live = lifetime_file(Path::new("descendant-live"));
        println!("{DESCENDANT_READY}");
        io::stdout().flush().unwrap();
        loop {
            std::thread::park();
        }
    }

    #[test]
    fn a_passing_worker_that_leaves_a_process_running_passes_and_nothing_outlives_it() {
        if supervise(
            "supervisor::tests::a_passing_worker_that_leaves_a_process_running_passes_and_nothing_outlives_it",
            OUTER,
        ) == Role::Supervisor
        {
            return;
        }
        let (message, case) = inner_case("supervisor::tests::leaving_worker", INNER);
        assert_eq!(message, None);
        // The descendant held a locked file in the case folder, which the supervisor removed
        // after the reap: that removal succeeds only once the descendant has ended.
        assert!(!case.exists(), "{}", case.display());
    }

    #[test]
    #[allow(
        clippy::zombie_processes,
        reason = "the worker leaves its descendant running on purpose; the supervisor reaps it"
    )]
    fn leaving_worker() {
        let name = "supervisor::tests::leaving_worker";
        if !is_worker_of(name) {
            return;
        }
        assert_eq!(supervise(name, INNER), Role::Worker);
        let _descendant = start_descendant();
    }

    #[test]
    fn a_reap_limit_failure_names_the_test_the_limits_and_the_worker_output() {
        if supervise(
            "supervisor::tests::a_reap_limit_failure_names_the_test_the_limits_and_the_worker_output",
            OUTER,
        ) == Role::Supervisor
        {
            return;
        }
        // A zero reap limit has passed before the job is first asked, so the reap fails
        // although the worker ended by itself.
        let limits = Limits {
            case: Duration::from_secs(60),
            reap: Duration::ZERO,
        };
        let (message, case) = inner_case("supervisor::tests::chatty_worker", limits);
        let message = message.expect("a reap limit failure must fail its case");
        for expected in [
            "supervised test supervisor::tests::chatty_worker: the owned tree was not seen empty within the reap limit",
            "within the case limit 60s",
            "within the reap limit 0ns",
            "case: the worker exited after",
            "reap: waiting for the owned tree to become empty: the reap limit passed (the member list was not asked)",
            "entered supervisor::tests::chatty_worker",
            "chatty worker on stdout",
            "chatty worker on stderr",
        ] {
            assert!(
                message.contains(expected),
                "missing {expected:?} in:\n{message}"
            );
        }
        fs::remove_dir_all(&case).unwrap();
    }

    #[test]
    fn chatty_worker() {
        let name = "supervisor::tests::chatty_worker";
        if !is_worker_of(name) {
            return;
        }
        assert_eq!(supervise(name, INNER), Role::Worker);
        println!("chatty worker on stdout");
        eprintln!("chatty worker on stderr");
    }

    #[test]
    fn a_failing_worker_fails_its_case_with_its_panic_message() {
        if supervise(
            "supervisor::tests::a_failing_worker_fails_its_case_with_its_panic_message",
            OUTER,
        ) == Role::Supervisor
        {
            return;
        }
        let (message, case) = inner_case("supervisor::tests::failing_worker", INNER);
        let message = message.expect("a failing worker must fail its case");
        for expected in [
            "supervised test supervisor::tests::failing_worker: the worker failed",
            "reap: the owned tree was reaped",
            "entered supervisor::tests::failing_worker",
            "the failing worker's own assertion",
        ] {
            assert!(
                message.contains(expected),
                "missing {expected:?} in:\n{message}"
            );
        }
        fs::remove_dir_all(&case).unwrap();
    }

    #[test]
    fn failing_worker() {
        let name = "supervisor::tests::failing_worker";
        if !is_worker_of(name) {
            return;
        }
        assert_eq!(supervise(name, INNER), Role::Worker);
        panic!("the failing worker's own assertion");
    }

    #[test]
    fn a_run_of_zero_tests_does_not_pass() {
        if supervise(
            "supervisor::tests::a_run_of_zero_tests_does_not_pass",
            OUTER,
        ) == Role::Supervisor
        {
            return;
        }
        let (message, case) = inner_case("supervisor::tests::no_such_test", INNER);
        let message = message.expect("a worker that ran no test must fail its case");
        for expected in [
            "supervised test supervisor::tests::no_such_test: the worker never entered the test (a run of zero tests does not pass)",
            "worker: exit code 0",
            "no test entered",
        ] {
            assert!(
                message.contains(expected),
                "missing {expected:?} in:\n{message}"
            );
        }
        fs::remove_dir_all(&case).unwrap();
    }

    #[test]
    fn a_passing_worker_passes_its_case_and_its_case_folder_is_removed() {
        if supervise(
            "supervisor::tests::a_passing_worker_passes_its_case_and_its_case_folder_is_removed",
            OUTER,
        ) == Role::Supervisor
        {
            return;
        }
        let (message, case) = inner_case("supervisor::tests::chatty_worker", INNER);
        assert_eq!(message, None);
        assert!(!case.exists(), "{}", case.display());
    }

    const ALONE_WORKER: &str = "supervisor::tests::alone_worker";
    const SHARED_WORKER: &str = "supervisor::tests::shared_worker";

    /// Runs `case` on a thread named `test_name`, as libtest names a test's thread, and sends
    /// its outcome (`Err`: it panicked) on the returned receiver.
    fn on_test_thread(
        test_name: &'static str,
        case: fn(&str, Limits) -> Role,
    ) -> std::sync::mpsc::Receiver<std::thread::Result<Role>> {
        let (done, outcome) = std::sync::mpsc::channel();
        std::thread::Builder::new()
            .name(test_name.to_owned())
            .spawn(move || {
                let _ = done.send(panic::catch_unwind(|| case(test_name, INNER)));
            })
            .unwrap();
        outcome
    }

    #[test]
    fn the_alone_and_the_shared_cases_take_their_turns_of_the_test_process() {
        // Mutations: `supervise` takes no turn or an alone one (its case waits beside a held
        // shared turn, or runs while an alone turn is held), or `supervise_alone` takes no turn
        // or a shared one (its case runs beside a held shared turn).
        //
        // This test is not supervised: it takes turns of this test process (a worker would
        // supervise nothing but its own test). Its steps run one after another; no other test of
        // this process takes an alone turn, so the shared cases of the other tests only make the
        // waits longer. The limits only bound a broken case.
        const LIMIT: Duration = Duration::from_secs(120);
        let name = "supervisor::tests::the_alone_and_the_shared_cases_take_their_turns_of_the_test_process";
        // A shared case runs while another shared turn is held.
        let held = TURNS.take(name, Sharing::Shared);
        let shared = on_test_thread(SHARED_WORKER, supervise);
        match shared.recv_timeout(LIMIT) {
            Ok(Ok(role)) => assert_eq!(role, Role::Supervisor),
            Ok(Err(_)) => panic!("the shared case failed beside a held shared turn"),
            Err(_) => {
                drop(held);
                panic!("the shared case did not end beside a held shared turn");
            }
        }
        // An alone case waits for the held shared turn, and runs once it is given back.
        let alone = on_test_thread(ALONE_WORKER, supervise_alone);
        let waited = TURNS.seen_waiting(ALONE_WORKER, Sharing::Alone, LIMIT);
        drop(held);
        assert!(
            waited,
            "the alone case did not wait for the held shared turn"
        );
        assert_eq!(
            alone.recv_timeout(LIMIT).unwrap().unwrap(),
            Role::Supervisor
        );
        // A shared case waits while an alone turn is held, and runs once it is given back.
        let held = TURNS.take(name, Sharing::Alone);
        let shared = on_test_thread(SHARED_WORKER, supervise);
        let waited = TURNS.seen_waiting(SHARED_WORKER, Sharing::Shared, LIMIT);
        drop(held);
        assert!(
            waited,
            "the shared case did not wait for the held alone turn"
        );
        assert_eq!(
            shared.recv_timeout(LIMIT).unwrap().unwrap(),
            Role::Supervisor
        );
    }

    #[test]
    fn alone_worker() {
        if !is_worker_of(ALONE_WORKER) {
            return;
        }
        assert_eq!(supervise_alone(ALONE_WORKER, INNER), Role::Worker);
    }

    #[test]
    fn shared_worker() {
        if !is_worker_of(SHARED_WORKER) {
            return;
        }
        assert_eq!(supervise(SHARED_WORKER, INNER), Role::Worker);
    }

    #[test]
    fn a_worker_whose_barrier_is_never_released_enters_nothing() {
        if supervise(
            "supervisor::tests::a_worker_whose_barrier_is_never_released_enters_nothing",
            OUTER,
        ) == Role::Supervisor
        {
            return;
        }
        // A worker launch exactly like run_case's, but its stdin ends without the barrier byte.
        let name = "supervisor::tests::chatty_worker";
        let folder = scratch::scratch_dir("barrier");
        let output = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", name, "--nocapture", "--test-threads=1", "--skip"])
            .arg(format!("{WORKER_MARKER}{name}"))
            .current_dir(&folder)
            .stdin(Stdio::null())
            .creation_flags(job::CREATE_NO_WINDOW)
            .output()
            .unwrap();
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert_eq!(output.status.code(), Some(101), "{stderr}");
        assert!(
            stderr.contains(&format!(
                "worker of {name}: the supervisor did not release the barrier"
            )),
            "{stderr}"
        );
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert!(!stdout.contains("chatty worker on stdout"), "{stdout}");
        assert!(!folder.join(ENTRY_FILE).exists());
        fs::remove_dir_all(&folder).unwrap();
    }
}
