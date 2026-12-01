//! `run_bounded`: one program, started from a worker with an argument vector, bounded by
//! [`Limits`], with its own owned tree inside the worker's.

use crate::{
    job::{self, Job},
    supervisor::{self, Limits},
};
use std::{
    ffi::OsString,
    io::{self, ErrorKind, Read, Write},
    os::windows::{io::AsRawHandle, process::CommandExt},
    path::Path,
    process::{Command, Stdio},
    sync::mpsc::{self, Receiver, RecvTimeoutError},
    thread,
    time::{Duration, Instant},
};

/// How much of each output a failure message carries.
pub(crate) const TAIL_BYTES: usize = 64 * 1024;

/// What a program that ended within its limits left.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bounded {
    /// The process's exit code as Windows reports it (a 32-bit unsigned value). `Some` for
    /// every returned run; the `Option` follows `std::process::ExitStatus::code`.
    pub exit_code: Option<i64>,
    /// Everything the program and its tree wrote to stdout, as bytes.
    pub stdout: Vec<u8>,
    /// Everything the program and its tree wrote to stderr, as bytes.
    pub stderr: Vec<u8>,
}

/// Runs `program` with `args` in `cwd`, writes `stdin` to it and closes it, and returns its
/// exit code and captured output.
///
/// It may be called only in a supervised worker (after [`crate::supervise`] returned
/// [`crate::Role::Worker`]), so the worker's job already owns the program and everything it
/// starts. The program also gets a job of its own inside that one: it is created suspended,
/// assigned, and only then resumed. When the program exits, or when `limits.case` passes,
/// every process still in its tree is ended within `limits.reap` and seen ended through a
/// handle of its own, and the output is collected once the pipes have closed. A program that
/// leaves processes running does not fail the call; they are ended. When it returns, the program
/// and the processes it left running have closed all their handles, so the files and folders
/// they held can be opened, written and removed at once.
///
/// The program inherits the test process's environment and gets no console window. Bytes of
/// `stdin` the program does not read before it closes its input are not an error.
///
/// # Panics
///
/// Outside a supervised worker; when `program` is not an absolute path of a `.exe` file (no PATH
/// search, no `.cmd` or `.bat`); when it cannot be started; and, after its tree was ended, when
/// the case limit passed, when the tree was not seen empty within the reap limit, or when its
/// output did not close by then. The message names the program, what was waited for, and the
/// output tails.
pub fn run_bounded(
    program: &Path,
    args: &[OsString],
    cwd: &Path,
    stdin: &[u8],
    limits: Limits,
) -> Bounded {
    run_io(program, args, cwd, stdin, limits, Stdout::Read)
}

/// Run with stdout deliberately unread until the root exits, and stdin held open after
/// the supplied bytes. This models a stopped control reader without synthesizing EOF.
/// The same case/reap bounds and owned process tree as `run_bounded` apply.
pub fn run_unread_stdout(
    program: &Path,
    args: &[OsString],
    cwd: &Path,
    stdin: &[u8],
    limits: Limits,
) -> Bounded {
    run_io(program, args, cwd, stdin, limits, Stdout::Unread)
}

/// Run with the read end of stdout closed before the program is given its first input byte:
/// every write the program makes to its stdout after that fails (the pipe has no reader), as
/// when a control side goes away. A program that writes only in answer to its input (the engine
/// mode) has every write fail; one that writes before it reads may race the close. `stdin` is
/// written and closed as in [`run_bounded`]; stderr is collected, and the returned stdout is
/// empty. The same case/reap bounds and owned process tree apply.
pub fn run_closed_stdout(
    program: &Path,
    args: &[OsString],
    cwd: &Path,
    stdin: &[u8],
    limits: Limits,
) -> Bounded {
    run_io(program, args, cwd, stdin, limits, Stdout::Closed)
}

/// What [`run_io`] does with the program's stdout.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Stdout {
    /// Read to its end while the program runs.
    Read,
    /// Left unread until the root exits, with stdin held open after its bytes.
    Unread,
    /// Its read end closed before any input is written.
    Closed,
}

fn run_io(
    program: &Path,
    args: &[OsString],
    cwd: &Path,
    stdin: &[u8],
    limits: Limits,
    output: Stdout,
) -> Bounded {
    let unread = output == Stdout::Unread;
    let (job, mut child, start) = spawn_owned("run_bounded", program, args, cwd);
    // Before any input is written below: a program that writes only in answer to its input
    // writes nothing before the read end is gone.
    let closed = output == Stdout::Closed;
    if closed {
        drop(child.stdout.take());
    }
    let (release, released) = mpsc::channel::<()>();
    let input = match child.stdin.take() {
        Some(mut pipe) if unread => {
            let bytes = stdin.to_vec();
            let (send, receive) = mpsc::channel();
            thread::Builder::new()
                .name("unread stdout input".to_owned())
                .spawn(move || {
                    let result = pipe.write_all(&bytes).and_then(|()| pipe.flush());
                    if result.is_ok() {
                        let _released = released.recv();
                    }
                    drop(pipe);
                    let _collected = send.send(result);
                })
                .unwrap_or_else(|error| panic!("starting held input writer: {error}"));
            receive
        }
        Some(pipe) => feed(pipe, stdin.to_vec()),
        None => panic!("run_bounded({}): no stdin pipe", program.display()),
    };
    let mut held_stdout = None;
    let stdout = match child.stdout.take() {
        Some(pipe) if unread => {
            held_stdout = Some(pipe);
            None
        }
        Some(pipe) => Some(drain(pipe, "stdout")),
        None if closed => Some(nothing()),
        None => panic!("run_bounded({}): no stdout pipe", program.display()),
    };
    let stderr = match child.stderr.take() {
        Some(pipe) => drain(pipe, "stderr"),
        None => panic!("run_bounded({}): no stderr pipe", program.display()),
    };
    let finished = job::wait_process(
        child.as_raw_handle(),
        job::deadline_after(start, limits.case),
    );
    let elapsed = start.elapsed();
    let reap_start = Instant::now();
    let reap_deadline = job::deadline_after(reap_start, limits.reap);
    let reaped = job.reap_by(reap_deadline);
    drop(release);
    let stdout = match (stdout, held_stdout) {
        (Some(stdout), None) => stdout,
        (None, Some(pipe)) => drain(pipe, "stdout"),
        _ => unreachable!("exactly one stdout owner"),
    };
    let run = Run {
        program,
        args,
        limits,
        finished,
        elapsed,
        reaped,
        reap_elapsed: reap_start.elapsed(),
        stdout: collect(&stdout, reap_deadline),
        stderr: collect(&stderr, reap_deadline),
        input: collect(&input, reap_deadline),
    };
    let output = run.check();
    let exit_code = match child.try_wait() {
        Ok(Some(status)) => status
            .code()
            .map(|code| i64::from(u32::from_ne_bytes(code.to_ne_bytes()))),
        Ok(None) => run.fail("the program's tree was reaped but its process is not reported ended"),
        Err(error) => run.fail(&format!(
            "reading the program's exit status failed: {error}"
        )),
    };
    Bounded {
        exit_code,
        stdout: output.stdout,
        stderr: output.stderr,
    }
}

fn check_program(caller: &str, program: &Path) {
    let is_exe = program
        .extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| extension.eq_ignore_ascii_case("exe"));
    if !program.is_absolute() || !is_exe {
        panic!(
            "{caller} takes the absolute path of a .exe file (no PATH search, no .cmd or .bat); got {}",
            program.display()
        );
    }
}

/// Writes `bytes` to the program's stdin on its own thread, then closes the pipe.
fn feed(mut pipe: std::process::ChildStdin, bytes: Vec<u8>) -> Receiver<io::Result<()>> {
    let (send, receive) = mpsc::channel();
    let spawned = thread::Builder::new()
        .name("run_bounded stdin".to_owned())
        .spawn(move || {
            let result = pipe.write_all(&bytes).and_then(|()| pipe.flush());
            drop(pipe);
            // The receiver is gone only when run_bounded already stopped waiting for this.
            let _ = send.send(result);
        });
    if let Err(error) = spawned {
        panic!("run_bounded: starting the stdin writer failed: {error}");
    }
    receive
}

/// The delivery of a stdout whose read end was closed: no bytes, at once.
fn nothing() -> Receiver<io::Result<Vec<u8>>> {
    let (send, receive) = mpsc::channel();
    // The receiver is held here, so the send cannot fail.
    let _ = send.send(Ok(Vec::new()));
    receive
}

/// Reads one output pipe to its end on its own thread.
pub(crate) fn drain(
    mut pipe: impl Read + Send + 'static,
    stream: &'static str,
) -> Receiver<io::Result<Vec<u8>>> {
    let (send, receive) = mpsc::channel();
    let spawned = thread::Builder::new()
        .name(format!("run_bounded {stream}"))
        .spawn(move || {
            let mut bytes = Vec::new();
            let result = pipe.read_to_end(&mut bytes).map(|_| bytes);
            // The receiver is gone only when run_bounded already stopped waiting for this.
            let _ = send.send(result);
        });
    if let Err(error) = spawned {
        panic!("run_bounded: starting the {stream} reader failed: {error}");
    }
    receive
}

/// What a helper thread delivered by `deadline`.
pub(crate) enum Delivery<T> {
    Done(io::Result<T>),
    StillOpen,
    ThreadEnded,
}

pub(crate) fn collect<T>(receive: &Receiver<io::Result<T>>, deadline: Instant) -> Delivery<T> {
    match receive.recv_timeout(deadline.saturating_duration_since(Instant::now())) {
        Ok(result) => Delivery::Done(result),
        Err(RecvTimeoutError::Timeout) => Delivery::StillOpen,
        Err(RecvTimeoutError::Disconnected) => Delivery::ThreadEnded,
    }
}

struct Run<'a> {
    program: &'a Path,
    args: &'a [OsString],
    limits: Limits,
    finished: io::Result<bool>,
    elapsed: Duration,
    reaped: Result<(), job::ReapError>,
    reap_elapsed: Duration,
    stdout: Delivery<Vec<u8>>,
    stderr: Delivery<Vec<u8>>,
    input: Delivery<()>,
}

struct Output {
    stdout: Vec<u8>,
    stderr: Vec<u8>,
}

impl Run<'_> {
    /// Panics at the first failed check: reap, case limit, output, input. Returns the output.
    fn check(&self) -> Output {
        if self.reaped.is_err() {
            self.fail("the program's tree was not seen empty within the reap limit");
        }
        match &self.finished {
            Ok(true) => {}
            Ok(false) => self.fail("the case limit passed before the program exited"),
            Err(error) => self.fail(&format!("waiting for the program failed: {error}")),
        }
        let stdout = self.output(&self.stdout, "stdout");
        let stderr = self.output(&self.stderr, "stderr");
        match &self.input {
            Delivery::Done(Ok(())) => {}
            // The program closed its input before reading all of it: its choice, not a fault.
            Delivery::Done(Err(error)) if error.kind() == ErrorKind::BrokenPipe => {}
            Delivery::Done(Err(error)) => {
                self.fail(&format!("writing the program's stdin failed: {error}"))
            }
            Delivery::StillOpen => {
                self.fail("writing the program's stdin did not end after its tree was reaped")
            }
            Delivery::ThreadEnded => self.fail("the stdin writer ended without a result"),
        }
        Output { stdout, stderr }
    }

    fn output(&self, delivery: &Delivery<Vec<u8>>, stream: &str) -> Vec<u8> {
        match delivery {
            Delivery::Done(Ok(bytes)) => bytes.clone(),
            Delivery::Done(Err(error)) => self.fail(&format!("reading the program's {stream} failed: {error}")),
            Delivery::StillOpen => self.fail(&format!(
                "the program's {stream} stayed open after its tree was reaped: a process outside the tree holds it"
            )),
            Delivery::ThreadEnded => self.fail(&format!("the {stream} reader ended without a result")),
        }
    }

    fn fail(&self, problem: &str) -> ! {
        let finished = match &self.finished {
            Ok(true) => "the program exited".to_owned(),
            Ok(false) => "the program was still running at the case limit".to_owned(),
            Err(error) => format!("waiting failed: {error}"),
        };
        let reaped = match &self.reaped {
            Ok(()) => "the program's tree was reaped".to_owned(),
            Err(error) => error.to_string(),
        };
        panic!(
            "run_bounded({program}): {problem}\n\
             args: {args:?}\n\
             waited for: {program} to exit within the case limit {case:?}, then its tree to become empty and its output to close within the reap limit {reap:?}\n\
             case: {finished} after {elapsed:?}\n\
             reap: {reaped} after {reap_elapsed:?}\n\
             --- program stdout (last {TAIL_BYTES} bytes) ---\n{stdout}\n\
             --- program stderr (last {TAIL_BYTES} bytes) ---\n{stderr}",
            program = self.program.display(),
            args = self.args,
            case = self.limits.case,
            reap = self.limits.reap,
            elapsed = self.elapsed,
            reap_elapsed = self.reap_elapsed,
            stdout = tail(&self.stdout),
            stderr = tail(&self.stderr),
        );
    }
}

pub(crate) fn tail(delivery: &Delivery<Vec<u8>>) -> String {
    match delivery {
        Delivery::Done(Ok(bytes)) => {
            String::from_utf8_lossy(&bytes[bytes.len().saturating_sub(TAIL_BYTES)..]).into_owned()
        }
        Delivery::Done(Err(error)) => format!("<not readable: {error}>"),
        Delivery::StillOpen => "<still open>".to_owned(),
        Delivery::ThreadEnded => "<reader ended without a result>".to_owned(),
    }
}

pub(crate) fn spawn_owned(
    caller: &str,
    program: &Path,
    args: &[OsString],
    cwd: &Path,
) -> (Job, std::process::Child, Instant) {
    if !supervisor::in_worker() {
        panic!(
            "{caller}({}) was called outside a supervised worker; call supervise first in the test",
            program.display()
        );
    }
    check_program(caller, program);
    let job = match Job::new() {
        Ok(job) => job,
        Err(error) => panic!(
            "{caller}({}): creating the program's job failed: {error}",
            program.display()
        ),
    };
    let spawned = Command::new(program)
        .args(args)
        .current_dir(cwd)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .creation_flags(job::CREATE_NO_WINDOW | job::CREATE_SUSPENDED)
        .spawn();
    let mut child = match spawned {
        Ok(child) => child,
        Err(error) => panic!(
            "{caller}({}): starting the program failed: {error}",
            program.display()
        ),
    };
    let started = job
        .assign(child.as_raw_handle())
        .and_then(|()| job::resume_initial_thread(child.id()));
    if let Err(error) = started {
        // The program never ran a single instruction; end it before reporting.
        let cleanup = child.kill().and_then(|()| child.wait());
        panic!(
            "{caller}({}): owning or resuming the suspended program failed: {error}; it was ended ({cleanup:?})",
            program.display()
        );
    }
    let start = Instant::now();
    (job, child, start)
}
