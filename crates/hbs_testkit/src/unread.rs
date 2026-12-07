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
/// then resumed). Its stdout is not read until its tree has ended: once the pipe is full, its
/// writes to stdout wait. Its stdin stays open until [`Unread::finish`]; [`Unread::write`] queues
/// input for it. Its stderr is read as it comes, for [`Unread::stderr_line`].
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
        #[cfg(test)]
        at_reap: None,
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
    /// Held unread until the program's tree has ended.
    stdout: Option<ChildStdout>,
    stderr: Captured,
    /// Called once, right before the tree is reaped, with the pipes as they are then.
    #[cfg(test)]
    at_reap: Option<AtReap>,
}

#[cfg(test)]
type AtReap = Box<dyn FnOnce(&mut Unread)>;

type Reaped = Result<(), job::ReapError>;

/// The end of a program's tree and what it left.
struct Ended {
    /// When the reap began.
    start: Instant,
    reaped: Reaped,
    stdout: Delivery<Vec<u8>>,
    stderr: Delivery<Vec<u8>>,
    input: Delivery<()>,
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

    /// Waits for the program to exit within the case limit with its stdin still open, then ends
    /// what is left of its tree within the reap limit (a program that leaves processes running
    /// does not fail), closes its stdin, and returns its exit code, every byte it wrote to stdout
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
        let Ended {
            start,
            reaped,
            stdout,
            stderr,
            input,
        } = self.end();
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
                    start.elapsed()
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

    /// Ends the program's tree, and only then closes its stdin and reads its stdout:
    /// a program that is still running is ended while it waits where it waited (a write to its
    /// full stdout, a read of its stdin), and says nothing more. Read first, its write could end
    /// before it was reaped and the program went on from there (GATE-TEST).
    fn end(&mut self) -> Ended {
        let start = Instant::now();
        let deadline = job::deadline_after(start, self.limits.reap);
        let reaped = self.reap(deadline);
        self.input.take();
        let stdout = match self.stdout.take() {
            Some(pipe) => bounded::drain(pipe, "stdout"),
            None => unreachable!("the stdout of a started program is read once, at its end"),
        };
        Ended {
            start,
            reaped,
            stdout: bounded::collect(&stdout, deadline),
            stderr: self.stderr.collect(deadline),
            input: bounded::collect(&self.written, deadline),
        }
    }

    fn reap(&mut self, deadline: Instant) -> Reaped {
        #[cfg(test)]
        if let Some(look) = self.at_reap.take() {
            look(self);
        }
        self.job.reap_by(deadline)
    }

    fn abort(&mut self, problem: &str) -> ! {
        let ended = self.end();
        self.fail(
            problem,
            &format!(
                "case: {:?}; reap: {:?} after {:?}",
                self.start.elapsed(),
                ended.reaped,
                ended.start.elapsed()
            ),
            &ended.stdout,
            &ended.stderr,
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Role, supervise};
    use std::{
        cell::RefCell,
        io::{BufRead, Write},
        panic::{self, AssertUnwindSafe},
        rc::Rc,
        thread,
        time::Duration,
    };

    const GATE: &str = "hbs-testkit held program";
    const LIMITS: Limits = Limits {
        case: Duration::from_secs(60),
        reap: Duration::from_secs(30),
    };
    /// What the held program writes to its stdout in one write: far more than a pipe holds.
    const HELD_BYTES: usize = 2 * 1024 * 1024;
    /// A piece of input larger than one write takes.
    const TOO_LARGE: usize = 1024 * 1024 + 1;

    /// A program past its case limit when [`Unread::finish`] waits for its exit.
    #[test]
    fn a_program_past_its_case_limit_is_still_held_when_it_is_reaped() {
        let test = "unread::tests::a_program_past_its_case_limit_is_still_held_when_it_is_reaped";
        if supervise(test, LIMITS) == Role::Supervisor {
            return;
        }
        reaped_while_held(
            "the case limit passed before the program exited",
            |mut p| {
                p.limits.case = Duration::ZERO;
                p.finish();
            },
        );
    }

    /// A program whose input was refused, and one past its case limit at a wait for its stderr:
    /// the failures that do not go through [`Unread::finish`].
    #[test]
    fn a_program_a_write_or_a_stderr_wait_fails_is_still_held_when_it_is_reaped() {
        let test = "unread::tests::a_program_a_write_or_a_stderr_wait_fails_is_still_held_when_it_is_reaped";
        if supervise(test, LIMITS) == Role::Supervisor {
            return;
        }
        reaped_while_held("input chunk exceeds 1 MiB", |mut p| {
            p.write(&vec![b'i'; TOO_LARGE]);
        });
        reaped_while_held(
            "the case limit passed before the next stderr line",
            |mut p| {
                p.limits.case = Duration::ZERO;
                p.stderr_line();
            },
        );
    }

    /// Starts the held program, which waits for its full stdout to be read and for its stdin to
    /// end, and `end`s it, which must fail with `problem`. Right before its tree is reaped its
    /// stdout is still unread and it still answers on its stdin ([`still_held`]); so it says
    /// nothing of its own from there to its end.
    ///
    /// Catches a stdout that is read, or a stdin that is closed, before the tree is reaped. The
    /// pipes themselves are looked at, so it depends neither on time nor on what the program
    /// says in it: a reap right behind the slip ends the program before it goes on nearly always.
    fn reaped_while_held(problem: &str, end: impl FnOnce(Unread)) {
        let args = [
            "--exact",
            "unread::tests::held_program",
            "--nocapture",
            "--skip",
            GATE,
        ]
        .map(OsString::from);
        let mut program = start_unread_stdout(
            &std::env::current_exe().unwrap(),
            &args,
            &std::env::current_dir().unwrap(),
            LIMITS,
        );
        assert_eq!(program.stderr_line().as_deref(), Some(&b"held\n"[..]));
        let seen = Rc::new(RefCell::new(None));
        let look = seen.clone();
        program.at_reap = Some(Box::new(move |program| {
            *look.borrow_mut() = Some(still_held(program));
        }));
        let failed = panic::catch_unwind(AssertUnwindSafe(|| end(program)));
        let message = *failed.unwrap_err().downcast::<String>().unwrap();
        assert!(message.contains(problem), "{message}");
        assert_eq!(*seen.borrow(), Some(Ok(())), "{message}");
        assert!(
            message.ends_with("--- program stderr ---\nheld\ngot a line\n"),
            "{message}"
        );
    }

    /// Whether nothing reads the program's stdout and its stdin is open: it answers a line.
    fn still_held(program: &mut Unread) -> Result<(), &'static str> {
        if program.stdout.is_none() {
            return Err("its stdout is being read");
        }
        started::queue_input(program.input.as_ref(), b"a line\n")?;
        match program.stderr.line(Instant::now() + LIMITS.case) {
            Line::Full(line) if line == b"got a line\n" => Ok(()),
            _ => Err("it did not answer on its stdin"),
        }
    }

    /// Says `held` on stderr, then writes [`HELD_BYTES`] to its stdout in one write while it says
    /// each line of its stdin, and says which of the two ended.
    #[test]
    fn held_program() {
        if !std::env::args().any(|arg| arg == GATE) {
            return;
        }
        eprintln!("held");
        thread::spawn(|| {
            for line in io::stdin().lock().lines() {
                eprintln!("got {}", line.unwrap());
            }
            eprintln!("stdin ended");
        });
        let mut stdout = io::stdout().lock();
        stdout.write_all(&vec![b'o'; HELD_BYTES]).unwrap();
        stdout.flush().unwrap();
        eprintln!("stdout was read");
    }
}
