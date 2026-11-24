//! A bounded tree whose root alone can be ended after a stdout marker.

use crate::{
    Bounded, Limits,
    bounded::{self, Delivery},
    job::{self, Job},
};
use std::{
    ffi::OsString,
    io::{self, Read, Write},
    os::windows::io::AsRawHandle,
    path::{Path, PathBuf},
    process::Child,
    sync::mpsc::{self, Receiver, SyncSender},
    thread,
    time::Instant,
};

/// Starts a supervised program, writes the supplied input and keeps its input pipe open
/// until finish. Its process tree has the same ownership as run_bounded.
pub fn start_bounded(
    program: &Path,
    args: &[OsString],
    cwd: &Path,
    stdin: &[u8],
    limits: Limits,
) -> Started {
    let (job, mut child, start) = bounded::spawn_owned("start_bounded", program, args, cwd);
    let (close, closed) = mpsc::sync_channel::<Vec<u8>>(16);
    let (sent, input) = mpsc::channel();
    let mut pipe = child
        .stdin
        .take()
        .unwrap_or_else(|| panic!("start_bounded: no stdin pipe"));
    let bytes = stdin.to_vec();
    thread::Builder::new()
        .name("start_bounded stdin".to_owned())
        .spawn(move || {
            let mut result = pipe.write_all(&bytes).and_then(|()| pipe.flush());
            if result.is_ok() {
                while let Ok(bytes) = closed.recv() {
                    result = pipe.write_all(&bytes).and_then(|()| pipe.flush());
                    if result.is_err() {
                        break;
                    }
                }
            }
            drop(pipe);
            let _ = sent.send(result);
        })
        .unwrap_or_else(|error| panic!("start_bounded: starting the stdin writer failed: {error}"));
    let stdout = child
        .stdout
        .take()
        .unwrap_or_else(|| panic!("start_bounded: no stdout pipe"));
    let stderr = child
        .stderr
        .take()
        .unwrap_or_else(|| panic!("start_bounded: no stderr pipe"));
    Started {
        program: program.to_owned(),
        args: args.to_vec(),
        child,
        job,
        start,
        limits,
        input,
        close: Some(close),
        stdout: capture(stdout),
        stderr: bounded::drain(stderr, "stderr"),
        bytes: Vec::new(),
        output_end: None,
        marker_called: false,
        consumed: 0,
    }
}

/// Owns the started program and its Job. Dropping it ends the tree without waiting.
pub struct Started {
    program: PathBuf,
    args: Vec<OsString>,
    child: Child,
    job: Job,
    start: Instant,
    limits: Limits,
    close: Option<SyncSender<Vec<u8>>>,
    input: Receiver<io::Result<()>>,
    stdout: Receiver<Chunk>,
    stderr: Receiver<io::Result<Vec<u8>>>,
    bytes: Vec<u8>,
    output_end: Option<io::Result<()>>,
    marker_called: bool,
    consumed: usize,
}

enum Chunk {
    Bytes(Vec<u8>),
    End(io::Result<()>),
}

fn capture(mut pipe: impl Read + Send + 'static) -> Receiver<Chunk> {
    let (send, receive) = mpsc::sync_channel(16);
    thread::Builder::new()
        .name("start_bounded stdout".to_owned())
        .spawn(move || {
            let mut buffer = [0; 8192];
            loop {
                match pipe.read(&mut buffer) {
                    Ok(0) => {
                        let _ = send.send(Chunk::End(Ok(())));
                        break;
                    }
                    Ok(count) => {
                        if send.send(Chunk::Bytes(buffer[..count].to_vec())).is_err() {
                            break;
                        }
                    }
                    Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                    Err(error) => {
                        let _ = send.send(Chunk::End(Err(error)));
                        break;
                    }
                }
            }
        })
        .unwrap_or_else(|error| {
            panic!("start_bounded: starting the stdout reader failed: {error}")
        });
    receive
}

impl Started {
    /// Queue bytes to the already supervised process. At most 16 chunks of 1 MiB can be
    /// pending. Full/closed input is a bounded failure, never a blocking host write.
    pub fn write(&mut self, bytes: &[u8]) {
        if bytes.len() > 1024 * 1024 {
            self.abort("input chunk exceeds 1 MiB");
        }
        let sent = self
            .close
            .as_ref()
            .map(|input| input.try_send(bytes.to_vec()));
        if !matches!(sent, Some(Ok(()))) {
            self.abort("input queue is full or closed");
        }
    }

    /// Return the next raw LF-terminated line, with no protocol or codec interpretation.
    /// EOF, a line above 1 MiB, or the original case deadline fails and reaps the tree.
    pub fn read_line(&mut self) -> Vec<u8> {
        let deadline = job::deadline_after(self.start, self.limits.case);
        self.read_line_before(deadline)
            .unwrap_or_else(|| self.abort("case deadline before the next output line"))
    }

    /// Wait for a complete line or the caller's next protocol timer. A partial line
    /// stays buffered. EOF and the original supervision deadline still fail the case.
    pub fn read_line_before(&mut self, until: Instant) -> Option<Vec<u8>> {
        let deadline = job::deadline_after(self.start, self.limits.case);
        loop {
            if let Some(offset) = self.bytes[self.consumed..]
                .iter()
                .position(|byte| *byte == b'\n')
            {
                if offset >= 1024 * 1024 {
                    self.abort("output line exceeds 1 MiB");
                }
                let end = self.consumed + offset + 1;
                let line = self.bytes[self.consumed..end].to_vec();
                self.consumed = end;
                return Some(line);
            }
            if self.bytes.len() - self.consumed >= 1024 * 1024 {
                self.abort("output line exceeds 1 MiB");
            }
            if self.output_end.is_some() {
                self.abort("stdout ended before the next line");
            }
            if !self.receive(until.min(deadline)) {
                if Instant::now() >= deadline {
                    self.abort("case deadline before the next output line");
                }
                return None;
            }
        }
    }

    /// Wait for exact output bytes without consuming them or ending the process.
    pub fn wait_for_stdout(&mut self, marker: &[u8]) {
        if marker.is_empty() {
            self.abort("expected a nonempty marker on stdout");
        }
        let deadline = job::deadline_after(self.start, self.limits.case);
        loop {
            if self
                .bytes
                .windows(marker.len())
                .any(|window| window == marker)
            {
                break;
            }
            if self.output_end.is_some() {
                self.abort("the root's stdout closed before the marker appeared");
            }
            if !self.receive(deadline) {
                self.abort("the case limit passed before the marker appeared on the root's stdout");
            }
        }
    }

    /// Waits for marker bytes on stdout, then ends and waits for the root only (code 99).
    /// Empty or repeated markers and an absent marker panic after reaping the tree.
    pub fn end_root_after(&mut self, marker: &[u8]) {
        if self.marker_called {
            self.abort("end_root_after may only be called once");
        }
        self.marker_called = true;
        self.wait_for_stdout(marker);
        let deadline = job::deadline_after(self.start, self.limits.case);
        // An already signalled root retains its own exit code.
        match job::wait_process(self.child.as_raw_handle(), Instant::now()) {
            Ok(true) => return,
            Ok(false) => {}
            Err(error) => self.abort(&format!("checking the root failed: {error}")),
        }
        if let Err(error) = job::end_root(self.child.as_raw_handle()) {
            self.abort(&format!("ending the root failed: {error}"));
        }
        match job::wait_process(self.child.as_raw_handle(), deadline) {
            Ok(true) => {}
            other => self.abort(&format!("waiting for the ended root failed: {other:?}")),
        }
    }

    /// Delivers control EOF without waiting for the child's remaining safety work.
    pub fn close_input(&mut self) {
        self.close.take();
    }

    /// Closes input, waits for the whole tree to end by itself, then reaps and collects it.
    pub fn finish(mut self) -> Bounded {
        self.close_input();
        self.finish_with_input_open()
    }

    /// Waits under the original case deadline. The input pipe lives until the tree exits.
    pub fn finish_with_input_open(mut self) -> Bounded {
        let ended = self
            .job
            .wait_by(job::deadline_after(self.start, self.limits.case));
        self.close_input();
        let elapsed = self.start.elapsed();
        let reap_start = Instant::now();
        let deadline = job::deadline_after(reap_start, self.limits.reap);
        let reaped = self.job.reap_by(deadline);
        let (stdout, stderr, input) = self.collect(deadline);
        let result = self.child.try_wait();
        let problem = if reaped.is_err() {
            Some("the program's tree was not seen empty within the reap limit".to_owned())
        } else if let Err(error) = &ended {
            Some(match error {
                job::ReapError::LimitPassed { .. } => {
                    "the case limit passed before the program's tree ended by itself".to_owned()
                }
                _ => format!("waiting for the program's tree failed: {error}"),
            })
        } else {
            delivery_problem(&stdout, &stderr, &input)
        };
        if let Some(problem) = problem {
            self.fail(
                &problem,
                &format!(
                    "{ended:?} after {elapsed:?}; reap: {reaped:?} after {:?}",
                    reap_start.elapsed()
                ),
                &stdout,
                &stderr,
            );
        }
        let exit_code = match result {
            Ok(Some(status)) => status
                .code()
                .map(|code| i64::from(u32::from_ne_bytes(code.to_ne_bytes()))),
            other => self.fail(
                &format!("reading the program's exit status failed: {other:?}"),
                "tree ended",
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

    fn receive(&mut self, deadline: Instant) -> bool {
        match self
            .stdout
            .recv_timeout(deadline.saturating_duration_since(Instant::now()))
        {
            Ok(Chunk::Bytes(bytes)) => {
                if self.bytes.len().saturating_add(bytes.len()) > 16 * 1024 * 1024 {
                    self.output_end = Some(Err(io::Error::other("captured stdout exceeds 16 MiB")));
                } else {
                    self.bytes.extend(bytes);
                }
            }
            Ok(Chunk::End(result)) => self.output_end = Some(result),
            Err(mpsc::RecvTimeoutError::Timeout) => return false,
            Err(mpsc::RecvTimeoutError::Disconnected) => {
                self.output_end = Some(Err(io::Error::other(
                    "stdout reader ended without a result",
                )))
            }
        }
        true
    }

    fn collect(
        &mut self,
        deadline: Instant,
    ) -> (Delivery<Vec<u8>>, Delivery<Vec<u8>>, Delivery<()>) {
        while self.output_end.is_none() && self.receive(deadline) {}
        let stdout = match self.output_end.take() {
            Some(Ok(())) => Delivery::Done(Ok(std::mem::take(&mut self.bytes))),
            Some(Err(error)) => Delivery::Done(Err(error)),
            None => Delivery::StillOpen,
        };
        (
            stdout,
            bounded::collect(&self.stderr, deadline),
            bounded::collect(&self.input, deadline),
        )
    }

    fn abort(&mut self, problem: &str) -> ! {
        self.close.take();
        let start = Instant::now();
        let deadline = job::deadline_after(start, self.limits.reap);
        let reaped = self.job.reap_by(deadline);
        let (stdout, stderr, _) = self.collect(deadline);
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
            "start_bounded({}): {problem}\nargs: {:?}\nwaited for: the stdout marker and the program's tree to end within {:?}, then reaping and closed output within {:?}\n{results}\n--- program stdout ---\n{}\n--- program stderr ---\n{}",
            self.program.display(),
            self.args,
            self.limits.case,
            self.limits.reap,
            bounded::tail(stdout),
            bounded::tail(stderr)
        );
    }
}

fn delivery_problem(
    stdout: &Delivery<Vec<u8>>,
    stderr: &Delivery<Vec<u8>>,
    input: &Delivery<()>,
) -> Option<String> {
    for (stream, delivery) in [("stdout", stdout), ("stderr", stderr)] {
        match delivery {
            Delivery::Done(Ok(_)) => {}
            Delivery::Done(Err(error)) => {
                return Some(format!("reading the program's {stream} failed: {error}"));
            }
            _ => {
                return Some(format!(
                    "the program's {stream} stayed open or ended without a result after its tree was reaped"
                ));
            }
        }
    }
    match input {
        Delivery::Done(Ok(())) => None,
        Delivery::Done(Err(error)) if error.kind() == io::ErrorKind::BrokenPipe => None,
        Delivery::Done(Err(error)) => Some(format!("writing the program's stdin failed: {error}")),
        _ => Some("writing the program's stdin did not end after its tree was reaped".to_owned()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Role, supervise};
    use std::time::Duration;

    const GATE: &str = "hbs-testkit started self exit";
    const LIMITS: Limits = Limits {
        case: Duration::from_secs(30),
        reap: Duration::from_secs(10),
    };

    #[test]
    fn an_already_exited_root_keeps_its_own_code_after_the_marker() {
        let test = "started::tests::an_already_exited_root_keeps_its_own_code_after_the_marker";
        if supervise(test, LIMITS) == Role::Supervisor {
            return;
        }
        let program = std::env::current_exe().unwrap();
        let args = [
            "--exact",
            "started::tests::self_exiting_program",
            "--nocapture",
            "--skip",
            GATE,
        ]
        .map(OsString::from);
        let mut started = start_bounded(
            &program,
            &args,
            &std::env::current_dir().unwrap(),
            b"",
            LIMITS,
        );
        assert!(
            job::wait_process(
                started.child.as_raw_handle(),
                job::deadline_after(started.start, LIMITS.case)
            )
            .unwrap()
        );
        started.end_root_after(b"SELF EXIT\n");
        assert_eq!(started.finish().exit_code, Some(37));
    }

    #[test]
    fn self_exiting_program() {
        if !std::env::args().any(|arg| arg == GATE) {
            return;
        }
        let mut out = io::stdout().lock();
        out.write_all(b"SELF EXIT\n").unwrap();
        out.flush().unwrap();
        std::process::exit(37);
    }
}
