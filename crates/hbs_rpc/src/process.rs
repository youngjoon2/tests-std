use crate::{Error, ErrorKind, MAX_CAPTURE_BYTES, platform, task};
use std::{
    ffi::OsString,
    io::Read,
    path::PathBuf,
    process::{Child, ChildStderr, ChildStdin, ChildStdout, Command, Stdio},
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Termination {
    /// Only close stdin and await voluntary exit. Never attach a kill-on-close job.
    Cooperative,
    /// Windows job membership begins before the first child instruction runs.
    OwnedTree,
    /// Contract 31: a job of the connection's own that does not kill on
    /// close. Dropping the connection or the end of this process only gives
    /// the child EOF on its stdin; `terminate` ends the job's members.
    SafeOnEof,
}
#[derive(Clone, Debug)]
pub enum Environment {
    InheritAndOverride(Vec<(OsString, OsString)>),
    ExplicitOnly(Vec<(OsString, OsString)>),
}
/// Every policy choice is required. No Default or PATH lookup.
#[derive(Clone, Debug)]
pub struct LaunchSpec {
    pub executable: PathBuf,
    pub args: Vec<OsString>,
    pub cwd: PathBuf,
    pub environment: Environment,
    pub termination: Termination,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Exit {
    /// Raw OS code; None means termination without a numeric code (e.g. Unix signal).
    pub code: Option<i64>,
}
impl Exit {
    pub(crate) fn from_status(status: std::process::ExitStatus) -> Self {
        #[cfg(windows)]
        let code = status.code().map(|code| i64::from(code as u32));
        #[cfg(not(windows))]
        let code = status.code().map(i64::from);
        Self { code }
    }
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Output {
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
    pub exit: Exit,
}

/// Observations made before a failed run. None means no observation; an empty
/// Some stream means a successful read observed EOF without any bytes.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ObservedOutput {
    pub stdout: Option<Vec<u8>>,
    pub stderr: Option<Vec<u8>>,
    pub exit: Option<Exit>,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RunError {
    pub error: Box<Error>,
    pub observed: ObservedOutput,
}
impl From<Error> for RunError {
    fn from(error: Error) -> Self {
        Self {
            error: Box::new(error),
            observed: ObservedOutput::default(),
        }
    }
}
impl std::fmt::Display for RunError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.error.fmt(f)
    }
}
impl std::error::Error for RunError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&*self.error)
    }
}

#[derive(Debug)]
struct Capture {
    bytes: Option<Vec<u8>>,
    error: Option<Error>,
}

pub(crate) struct Spawned {
    pub child: Child,
    pub stdin: ChildStdin,
    pub stdout: ChildStdout,
    pub stderr: ChildStderr,
    pub owner: platform::Owner,
}
impl LaunchSpec {
    fn command(&self) -> Result<Command, Error> {
        let fail =
            |kind, detail| Error::new(kind, "validate executable", detail).path(&self.executable);
        if !self.executable.is_absolute() {
            return Err(fail(
                ErrorKind::RelativeExecutable,
                "absolute executable path required",
            ));
        }
        let extension = self.executable.extension().and_then(|s| s.to_str());
        if extension.is_some_and(|s| s.eq_ignore_ascii_case("cmd") || s.eq_ignore_ascii_case("bat"))
        {
            return Err(fail(ErrorKind::ScriptShim, "batch shims are forbidden"));
        }
        if !extension.is_some_and(|s| s.eq_ignore_ascii_case("exe")) {
            return Err(fail(ErrorKind::NotExecutable, "an .exe path is required"));
        }
        if !self.executable.is_file() {
            return Err(fail(
                ErrorKind::MissingExecutable,
                "executable is not a file",
            ));
        }
        if !self.cwd.is_absolute() || !self.cwd.is_dir() {
            return Err(Error::new(
                ErrorKind::InvalidWorkingDirectory,
                "validate cwd",
                "existing absolute directory required",
            )
            .path(&self.cwd));
        }
        let mut command = Command::new(&self.executable);
        command
            .args(&self.args)
            .current_dir(&self.cwd)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let pairs = match &self.environment {
            Environment::InheritAndOverride(pairs) => pairs,
            Environment::ExplicitOnly(pairs) => {
                command.env_clear();
                // Decision 37: an otherwise empty Windows environment needs the OS's
                // own SystemRoot for Winsock. No parent environment lookup or inheritance.
                #[cfg(windows)]
                if pairs.is_empty() {
                    command.env("SystemRoot", platform::system_root()?);
                }
                pairs
            }
        };
        for (name, value) in pairs {
            if name.is_empty()
                || name.as_encoded_bytes().contains(&b'=')
                || name.as_encoded_bytes().contains(&0)
                || value.as_encoded_bytes().contains(&0)
            {
                // Environment values may be credentials: do not put them in diagnostics.
                return Err(Error::new(
                    ErrorKind::InvalidEnvironment,
                    "validate environment",
                    "empty name, '=' in name, or NUL in name/value",
                ));
            }
            command.env(name, value);
        }
        Ok(command)
    }
    pub(crate) fn spawn(&self) -> Result<Spawned, Error> {
        let mut command = self.command()?;
        let (mut child, owner) = platform::spawn(&mut command, self.termination)
            .map_err(|e| e.path(&self.executable))?;
        let stdin = child
            .stdin
            .take()
            .ok_or_else(|| Error::new(ErrorKind::Worker, "spawn", "missing piped stdin"))?;
        let stdout = child
            .stdout
            .take()
            .ok_or_else(|| Error::new(ErrorKind::Worker, "spawn", "missing piped stdout"))?;
        let stderr = child
            .stderr
            .take()
            .ok_or_else(|| Error::new(ErrorKind::Worker, "spawn", "missing piped stderr"))?;
        Ok(Spawned {
            child,
            stdin,
            stdout,
            stderr,
            owner,
        })
    }
}
pub(crate) fn capture_stderr(read: impl Read) -> Result<Vec<u8>, Error> {
    let Capture { bytes, error } = capture(read, MAX_CAPTURE_BYTES, "stderr");
    if let Some(error) = error {
        return Err(error);
    }
    bytes.ok_or_else(|| {
        Error::new(
            ErrorKind::Read,
            "stderr",
            "capture ended without an observation",
        )
    })
}
fn capture(mut read: impl Read, limit: usize, stream: &str) -> Capture {
    let mut bytes: Option<Vec<u8>> = None;
    let mut chunk = [0; 4096];
    let mut overflow = false;
    loop {
        let count = match read.read(&mut chunk) {
            Ok(count) => count,
            Err(error) => {
                return Capture {
                    error: Some(
                        Error::new(ErrorKind::Read, stream, error)
                            .bytes(bytes.as_deref().unwrap_or_default()),
                    ),
                    bytes,
                };
            }
        };
        let bytes = bytes.get_or_insert_with(Vec::new);
        if count == 0 {
            break;
        }
        let keep = count.min(limit - bytes.len());
        bytes.extend_from_slice(&chunk[..keep]);
        overflow |= keep != count;
    }
    let error = overflow.then(|| {
        Error::new(
            ErrorKind::CaptureLimit,
            stream,
            format!("capture exceeds {limit} bytes; stream drained"),
        )
        .bytes(bytes.as_deref().unwrap_or_default())
    });
    Capture { bytes, error }
}
/// Close stdin immediately; capture separate byte streams and await exit on workers.
pub async fn run(spec: LaunchSpec) -> Result<Output, RunError> {
    let Spawned {
        mut child,
        stdin,
        stdout,
        stderr,
        owner,
    } = task::background("rpc-launch", move || spec.spawn()).await?;
    drop(stdin);
    let out = task::background("rpc-capture-out", move || {
        Ok(capture(stdout, MAX_CAPTURE_BYTES, "stdout"))
    });
    let err = task::background("rpc-capture-err", move || {
        Ok(capture(stderr, MAX_CAPTURE_BYTES, "stderr"))
    });
    let on_exit = owner.on_exit();
    let wait = task::background("rpc-wait", move || {
        let status = child
            .wait()
            .map(Exit::from_status)
            .map_err(|e| Error::new(ErrorKind::OperatingSystem, "wait", e));
        let cleanup = on_exit();
        // A cleanup failure must not erase an already observed root exit.
        Ok((status, cleanup))
    });
    // join! ensures one pipe error does not abandon the other reader.
    let (stdout, stderr, exit) = futures::join!(out, err, wait);
    drop(owner);
    finish_run(stdout, stderr, exit)
}

type WaitResult = Result<(Result<Exit, Error>, Result<(), Error>), Error>;
fn finish_run(
    stdout: Result<Capture, Error>,
    stderr: Result<Capture, Error>,
    wait: WaitResult,
) -> Result<Output, RunError> {
    let capture = |result: Result<Capture, Error>| {
        result.unwrap_or_else(|error| Capture {
            bytes: None,
            error: Some(error),
        })
    };
    let stdout = capture(stdout);
    let stderr = capture(stderr);
    let (exit, wait_error) = match wait {
        Ok((Ok(exit), cleanup)) => (Some(exit), cleanup.err()),
        Ok((Err(error), _)) | Err(error) => (None, Some(error)),
    };
    let observed = ObservedOutput {
        stdout: stdout.bytes,
        stderr: stderr.bytes,
        exit,
    };
    if let Some(error) = stdout.error.or(stderr.error).or(wait_error) {
        return Err(RunError {
            error: Box::new(error),
            observed,
        });
    }
    match observed {
        ObservedOutput {
            stdout: Some(stdout),
            stderr: Some(stderr),
            exit: Some(exit),
        } => Ok(Output {
            stdout,
            stderr,
            exit,
        }),
        observed => Err(RunError {
            error: Box::new(Error::new(
                ErrorKind::Worker,
                "run",
                "missing worker observations",
            )),
            observed,
        }),
    }
}

#[cfg(test)]
mod tests {
    #![allow(
        clippy::unwrap_used,
        reason = "test setup and assertions fail loudly on purpose"
    )]
    use super::*;
    #[cfg(windows)]
    #[test]
    fn empty_environment_child() {
        if !std::env::args().any(|arg| arg == "RPC_EMPTY_ENV_CHILD") {
            return;
        }
        let values: std::collections::BTreeMap<_, _> = std::env::vars_os().collect();
        assert_eq!(values.len(), 1, "only the fixed OS variable is allowed");
        let (key, value) = values.iter().next().unwrap();
        assert!(key.to_str().unwrap().eq_ignore_ascii_case("SystemRoot"));
        use std::os::windows::ffi::OsStringExt;
        #[link(name = "kernel32")]
        unsafe extern "system" {
            fn GetSystemWindowsDirectoryW(buffer: *mut u16, size: u32) -> u32;
        }
        let mut path = [0u16; 32768];
        // SAFETY: this independent OS observation writes only into the supplied buffer.
        let count =
            unsafe { GetSystemWindowsDirectoryW(path.as_mut_ptr(), path.len() as u32) } as usize;
        assert!((1..path.len()).contains(&count));
        assert_eq!(value, &OsString::from_wide(&path[..count]));
        println!("EXAMPLE_EMPTY_ENV_OK");
    }

    #[cfg(windows)]
    #[test]
    fn empty_environment_child_has_exactly_the_os_system_root() {
        use hbs_testkit::{Limits, Role, supervise};
        use std::time::Duration;
        if supervise(
            "process::tests::empty_environment_child_has_exactly_the_os_system_root",
            Limits {
                case: Duration::from_secs(30),
                reap: Duration::from_secs(10),
            },
        ) == Role::Supervisor
        {
            return;
        }
        let output = futures::executor::block_on(run(LaunchSpec {
            executable: std::env::current_exe().unwrap(),
            args: [
                "--exact",
                "process::tests::empty_environment_child",
                "--nocapture",
                "--skip",
                "RPC_EMPTY_ENV_CHILD",
            ]
            .into_iter()
            .map(OsString::from)
            .collect(),
            cwd: std::env::current_dir().unwrap(),
            environment: Environment::ExplicitOnly(Vec::new()),
            termination: Termination::Cooperative,
        }))
        .unwrap();
        assert_eq!(output.exit.code, Some(0));
        assert!(
            output
                .stdout
                .windows(b"EXAMPLE_EMPTY_ENV_OK".len())
                .any(|part| part == b"EXAMPLE_EMPTY_ENV_OK")
        );
        assert!(output.stderr.is_empty());
    }
    #[test]
    fn read_and_wait_failures_keep_only_observed_values() {
        struct Broken;
        impl Read for Broken {
            fn read(&mut self, _: &mut [u8]) -> std::io::Result<usize> {
                Err(std::io::Error::other("fixture read failure"))
            }
        }
        let first = capture(Broken, 4, "stdout");
        assert!(first.bytes.is_none());
        assert_eq!(first.error.unwrap().kind, ErrorKind::Read);
        let partial = capture((&b"abc"[..]).chain(Broken), 4, "stdout");
        let failure = finish_run(
            Ok(partial),
            Ok(capture(&b"err"[..], 4, "stderr")),
            Ok((Ok(Exit { code: Some(9) }), Ok(()))),
        )
        .unwrap_err();
        assert_eq!(failure.error.kind, ErrorKind::Read);
        assert_eq!(
            failure.observed,
            ObservedOutput {
                stdout: Some(b"abc".to_vec()),
                stderr: Some(b"err".to_vec()),
                exit: Some(Exit { code: Some(9) }),
            }
        );
        for cleanup_failure in [false, true] {
            let error = Error::new(ErrorKind::OperatingSystem, "wait fixture", "failed");
            let wait = if cleanup_failure {
                (Ok(Exit { code: Some(17) }), Err(error))
            } else {
                (Err(error), Ok(()))
            };
            let failure = finish_run(
                Ok(capture(&b"out"[..], 4, "stdout")),
                Ok(capture(&b""[..], 4, "stderr")),
                Ok(wait),
            )
            .unwrap_err();
            assert_eq!(failure.observed.stdout, Some(b"out".to_vec()));
            assert_eq!(failure.observed.stderr, Some(Vec::new()));
            assert_eq!(
                failure.observed.exit,
                cleanup_failure.then_some(Exit { code: Some(17) })
            );
        }
    }
    #[test]
    fn conformance_stderr_reports_its_eight_mib_limit_and_partial_read_errors() {
        use std::io;
        let mut pattern = Vec::with_capacity(8 * 1024 * 1024);
        for _ in 0..(8 * 1024 * 1024 / 256) {
            pattern.extend(0..=255u8);
        }
        assert_eq!(capture_stderr(pattern.as_slice()).unwrap(), pattern);
        pattern.push(0xff);
        let mut source = pattern.as_slice();
        let overflow = capture_stderr(&mut source).unwrap_err();
        assert_eq!(overflow.kind, ErrorKind::CaptureLimit);
        assert_eq!(overflow.operation, "stderr");
        assert_eq!(overflow.excerpt, pattern[..512]);
        assert!(source.is_empty());
        struct Failure;
        impl Read for Failure {
            fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
                Err(io::Error::other("EXAMPLE read error"))
            }
        }
        let prefix = [0xff, 0x00, 0x81];
        let partial = capture_stderr(prefix.as_slice().chain(Failure)).unwrap_err();
        assert_eq!(partial.kind, ErrorKind::Read);
        assert_eq!(partial.excerpt, prefix);
        assert_eq!(partial.operation, "stderr");
        assert!(partial.detail.contains("EXAMPLE read error"));
    }
    /// Review FU3 (fix round 2, N3): a launch whose working folder is not there is refused
    /// before anything starts, its error naming that folder, and the folder is named in its
    /// words as the caller names it. Catches the folder written by itself in an AI operation's
    /// words, and another path (the program's) given for it.
    #[test]
    fn a_missing_working_folder_is_the_path_of_its_refusal() {
        let scratch = hbs_testkit::scratch_dir("rpc-cwd-EXAMPLE");
        let cwd = scratch.join("missing");
        let refused = LaunchSpec {
            executable: std::env::current_exe().unwrap(),
            args: Vec::new(),
            cwd: cwd.clone(),
            environment: Environment::InheritAndOverride(Vec::new()),
            termination: Termination::Cooperative,
        }
        .command()
        .unwrap_err();
        assert_eq!(refused.kind, ErrorKind::InvalidWorkingDirectory);
        assert_eq!(refused.path.as_deref(), Some(cwd.as_path()));
        let named = refused.said_with_paths(&|path| {
            if path == cwd {
                "FOLDER".to_owned()
            } else {
                path.display().to_string()
            }
        });
        assert_eq!(
            named,
            "validate cwd · existing absolute directory required · FOLDER"
        );
        assert!(refused.said().contains(&cwd.display().to_string()));
        std::fs::remove_dir_all(scratch).unwrap();
    }
    #[test]
    fn capture_limit_is_explicit_and_drains_the_source() {
        // ST-3 and AC7 memory constraint: tiny private limit, same capture path.
        let mut source = &b"abcdef"[..];
        let result = capture(&mut source, 4, "fixture");
        assert_eq!(
            result.error.map(|e| (e.kind, e.excerpt)),
            Some((ErrorKind::CaptureLimit, b"abcd".to_vec()))
        );
        assert_eq!(result.bytes, Some(b"abcd".to_vec()));
        assert!(source.is_empty());
        assert_eq!(capture(&b""[..], 4, "fixture").bytes, Some(Vec::new()));
    }
}
