//! A bounded program whose stdout stays unread while it runs, its input written in pieces and its
//! stderr read line by line (package LOAD): a control side that stopped reading, without an EOF,
//! whose test paces its input by the lines the program writes on its stderr (events), not by the
//! speed of the program's threads.

use crate::{
    Bounded, Limits,
    bounded::{self, Delivery},
    job::{self, Job},
    lines::{Captured, Line},
    started,
};
use std::{
    ffi::OsString,
    io,
    os::windows::io::AsRawHandle,
    path::{Path, PathBuf},
    process::{Child, ChildStdout},
    sync::mpsc::{Receiver, SyncSender},
    time::Instant,
};

const CALLER: &str = "start_unread_stdout";

/// Starts `program` with `args` in `cwd` from a supervised worker, with the ownership of
/// [`crate::run_bounded`] (a job of its own inside the worker's, created suspended, assigned,
/// then resumed). Its stdout is not read until it has exited: once the pipe is full, its writes
/// to stdout wait. Its stdin stays open until [`Unread::finish`]; [`Unread::write`] queues input
/// for it. Its stderr is read as it comes, for [`Unread::stderr_line`].
///
/// # Panics
///
/// As `run_bounded`: outside a supervised worker, for a program that is not the absolute path of a
/// `.exe` file, and when it cannot be started.
pub fn start_unread_stdout(
    program: &Path,
    args: &[OsString],
    cwd: &Path,
    limits: Limits,
) -> Unread {
    let (job, mut child, start) = bounded::spawn_owned(CALLER, program, args, cwd);
    let pipe = child
        .stdin
        .take()
        .unwrap_or_else(|| panic!("{CALLER}: no stdin pipe"));
    let (input, written) = started::input_writer(CALLER, pipe, Vec::new());
    let stdout = child
        .stdout
        .take()
        .unwrap_or_else(|| panic!("{CALLER}: no stdout pipe"));
    let stderr = child
        .stderr
        .take()
        .unwrap_or_else(|| panic!("{CALLER}: no stderr pipe"));
    Unread {
        program: program.to_owned(),
        args: args.to_vec(),
        child,
        job,
        start,
        limits,
        input: Some(input),
        written,
        stdout: Some(stdout),
        stderr: Captured::start(stderr, CALLER, "stderr"),
    }
}

/// Owns the program [`start_unread_stdout`] started and its job. Dropping it ends the tree without
/// waiting (the job ends its members when its handle closes).
pub struct Unread {
    program: PathBuf,
    args: Vec<OsString>,
    child: Child,
    job: Job,
    start: Instant,
    limits: Limits,
    input: Option<SyncSender<Vec<u8>>>,
    written: Receiver<io::Result<()>>,
    /// Held unread until the program has exited.
    stdout: Option<ChildStdout>,
    stderr: Captured,
}

impl Unread {
    /// Queues `bytes` for the program's stdin, written in order on their own thread. At most 16
    /// pieces of at most 1 MiB wait; a larger piece or a full queue fails the case (the tree is
    /// reaped first), never a write that blocks the test.
    pub fn write(&mut self, bytes: &[u8]) {
        if let Err(problem) = started::queue_input(self.input.as_ref(), bytes) {
            self.abort(problem);
        }
    }

    /// The program's next LF-terminated stderr line, its LF included, as raw bytes; `None` once
    /// its stderr has ended (every process that held it has closed it), and bytes after its last
    /// LF are then only in [`Unread::finish`]'s stderr. A line of more than 1 MiB, a stderr that
    /// could not be read, and the case limit passing first fail the case after reaping the tree.
    pub fn stderr_line(&mut self) -> Option<Vec<u8>> {
        let deadline = job::deadline_after(self.start, self.limits.case);
        match self.stderr.line(deadline) {
            Line::Full(line) => Some(line),
            Line::Ended => match self.stderr.failure() {
                None => None,
                Some(error) => {
                    let problem = format!("reading the program's stderr failed: {error}");
                    self.abort(&problem)
                }
            },
            Line::TooLong => self.abort("stderr line exceeds 1 MiB"),
            Line::NotYet => self.abort("the case limit passed before the next stderr line"),
        }
    }

    /// Waits for the program to exit within the case limit with its stdin still open, then closes
    /// its stdin, ends what is left of its tree within the reap limit (a program that leaves
    /// processes running does not fail), and returns its exit code, every byte it wrote to stdout
    /// (read only now) and every byte of its stderr, the lines already returned included.
    ///
    /// # Panics
    ///
    /// After the tree was reaped: when the case limit passed before the program exited, when the
    /// tree was not seen empty within the reap limit, when an output did not close or could not be
    /// read by then, or when writing its input failed other than by the program closing its input.
    pub fn finish(mut self) -> Bounded {
        let exited = job::wait_process(
            self.child.as_raw_handle(),
            job::deadline_after(self.start, self.limits.case),
        );
        let elapsed = self.start.elapsed();
        // From the program's exit on, its stdout can close; it is read while the tree is reaped.
        let stdout = self.read_stdout();
        self.input.take();
        let reap_start = Instant::now();
        let deadline = job::deadline_after(reap_start, self.limits.reap);
        let reaped = self.job.reap_by(deadline);
        let stdout = bounded::collect(&stdout, deadline);
        let stderr = self.stderr.collect(deadline);
        let input = bounded::collect(&self.written, deadline);
        let problem = if reaped.is_err() {
            Some("the program's tree was not seen empty within the reap limit".to_owned())
        } else {
            match &exited {
                Ok(true) => started::delivery_problem(&stdout, &stderr, &input),
                Ok(false) => Some("the case limit passed before the program exited".to_owned()),
                Err(error) => Some(format!("waiting for the program failed: {error}")),
            }
        };
        if let Some(problem) = problem {
            self.fail(
                &problem,
                &format!(
                    "case: {exited:?} after {elapsed:?}; reap: {reaped:?} after {:?}",
                    reap_start.elapsed()
                ),
                &stdout,
                &stderr,
            );
        }
        let exit_code = match self.child.try_wait() {
            Ok(Some(status)) => status
                .code()
                .map(|code| i64::from(u32::from_ne_bytes(code.to_ne_bytes()))),
            other => self.fail(
                &format!("reading the program's exit status failed: {other:?}"),
                "the program exited",
                &stdout,
                &stderr,
            ),
        };
        match (stdout, stderr) {
            (Delivery::Done(Ok(stdout)), Delivery::Done(Ok(stderr))) => Bounded {
                exit_code,
                stdout,
                stderr,
            },
            _ => unreachable!("output deliveries were checked"),
        }
    }

    /// Starts reading the held stdout to its end.
    fn read_stdout(&mut self) -> Receiver<io::Result<Vec<u8>>> {
        match self.stdout.take() {
            Some(pipe) => bounded::drain(pipe, "stdout"),
            None => unreachable!("the stdout of a started program is read once, at its end"),
        }
    }

    fn abort(&mut self, problem: &str) -> ! {
        self.input.take();
        let start = Instant::now();
        let deadline = job::deadline_after(start, self.limits.reap);
        let reaped = self.job.reap_by(deadline);
        let stdout = self.read_stdout();
        let stdout = bounded::collect(&stdout, deadline);
        let stderr = self.stderr.collect(deadline);
        self.fail(
            problem,
            &format!(
                "case: {:?}; reap: {reaped:?} after {:?}",
                self.start.elapsed(),
                start.elapsed()
            ),
            &stdout,
            &stderr,
        )
    }

    fn fail(
        &self,
        problem: &str,
        results: &str,
        stdout: &Delivery<Vec<u8>>,
        stderr: &Delivery<Vec<u8>>,
    ) -> ! {
        panic!(
            "{CALLER}({}): {problem}\nargs: {:?}\nwaited for: the program to exit within the case limit {:?} with its stdout unread, then its tree to be reaped and its output to close within the reap limit {:?}\n{results}\n--- program stdout ---\n{}\n--- program stderr ---\n{}",
            self.program.display(),
            self.args,
            self.limits.case,
            self.limits.reap,
            bounded::tail(stdout),
            bounded::tail(stderr)
        );
    }
}
