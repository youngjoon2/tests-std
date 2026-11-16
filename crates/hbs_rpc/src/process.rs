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
pub(crate) fn capture(mut read: impl Read, limit: usize, stream: &str) -> Result<Vec<u8>, Error> {
    let mut bytes = Vec::new();
    let mut chunk = [0; 4096];
    let mut overflow = false;
    loop {
        let count = read
            .read(&mut chunk)
            .map_err(|e| Error::new(ErrorKind::Read, stream, e).bytes(&bytes))?;
        if count == 0 {
            break;
        }
        let keep = count.min(limit - bytes.len());
        bytes.extend_from_slice(&chunk[..keep]);
        overflow |= keep != count;
    }
    if overflow {
        Err(Error::new(
            ErrorKind::CaptureLimit,
            stream,
            format!("capture exceeds {limit} bytes; stream drained"),
        )
        .bytes(&bytes))
    } else {
        Ok(bytes)
    }
}
/// Close stdin immediately; capture separate byte streams and await exit on workers.
pub async fn run(spec: LaunchSpec) -> Result<Output, Error> {
    let Spawned {
        mut child,
        stdin,
        stdout,
        stderr,
        owner,
    } = task::background("rpc-launch", move || spec.spawn()).await?;
    drop(stdin);
    let out = task::background("rpc-capture-out", move || {
        capture(stdout, MAX_CAPTURE_BYTES, "stdout")
    });
    let err = task::background("rpc-capture-err", move || {
        capture(stderr, MAX_CAPTURE_BYTES, "stderr")
    });
    let on_exit = owner.on_exit();
    let wait = task::background("rpc-wait", move || {
        let status = child
            .wait()
            .map(Exit::from_status)
            .map_err(|e| Error::new(ErrorKind::OperatingSystem, "wait", e));
        let cleanup = on_exit();
        status.and_then(|exit| cleanup.map(|()| exit))
    });
    // join! ensures one pipe error does not abandon the other reader.
    let (stdout, stderr, exit) = futures::join!(out, err, wait);
    drop(owner);
    Ok(Output {
        stdout: stdout?,
        stderr: stderr?,
        exit: exit?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn capture_limit_is_explicit_and_drains_the_source() {
        // ST-3 and AC7 memory constraint: tiny private limit, same capture path.
        let mut source = &b"abcdef"[..];
        let result = capture(&mut source, 4, "fixture");
        assert_eq!(
            result.err().map(|e| (e.kind, e.excerpt)),
            Some((ErrorKind::CaptureLimit, b"abcd".to_vec()))
        );
        assert!(source.is_empty());
        assert_eq!(capture(&b""[..], 4, "fixture").ok(), Some(Vec::new()));
    }
}
