//! Raw worker output is not JSON-RPC traffic. A relay inside the supervisor's
//! OwnedTree drains both pipes even when the supervisor is not being polled.
//! Each stream has a fixed-size on-disk tail, including during a hung case.
use std::{
    fs::File,
    io::{self, Read, Seek, SeekFrom, Write},
    path::Path,
    process::{Command, Stdio},
};

pub(super) const STDOUT: &str = "worker-stdout.tail";
pub(super) const STDERR: &str = "worker-stderr.tail";
const CAPACITY: usize = 64 * 1024;
const HEADER: u64 = 8;

struct Tail {
    file: File,
    total: u64,
}

impl Tail {
    fn create(path: &str) -> io::Result<Self> {
        let mut file = File::create_new(path)?;
        file.write_all(&0_u64.to_le_bytes())?;
        Ok(Self { file, total: 0 })
    }

    fn write(&mut self, mut bytes: &[u8]) -> io::Result<()> {
        while !bytes.is_empty() {
            let position = (self.total % CAPACITY as u64) as usize;
            let count = bytes.len().min(CAPACITY - position);
            self.file.seek(SeekFrom::Start(HEADER + position as u64))?;
            self.file.write_all(&bytes[..count])?;
            self.total += count as u64;
            bytes = &bytes[count..];
        }
        self.file.seek(SeekFrom::Start(0))?;
        self.file.write_all(&self.total.to_le_bytes())
    }
}

fn drain(mut pipe: impl Read, mut tail: Tail) -> io::Result<()> {
    let mut buffer = [0; 4096];
    let mut failure = None;
    loop {
        let count = match pipe.read(&mut buffer) {
            Ok(0) => break,
            Ok(count) => count,
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(error) => return Err(error),
        };
        // A diagnostic file failure must not close the worker's pipe. Drain
        // the rest and report the original failure after the worker exits.
        if failure.is_none() {
            failure = tail.write(&buffer[..count]).err();
        }
    }
    failure.map_or(Ok(()), Err)
}

pub(super) fn read(path: &Path) -> io::Result<Vec<u8>> {
    let mut file = File::open(path)?;
    let mut header = [0; HEADER as usize];
    file.read_exact(&mut header)?;
    let total = u64::from_le_bytes(header);
    let size = total.min(CAPACITY as u64) as usize;
    let position = if total < CAPACITY as u64 {
        0
    } else {
        (total % CAPACITY as u64) as usize
    };
    let mut bytes = vec![0; size];
    let first = size.min(CAPACITY - position);
    file.seek(SeekFrom::Start(HEADER + position as u64))?;
    file.read_exact(&mut bytes[..first])?;
    file.seek(SeekFrom::Start(HEADER))?;
    file.read_exact(&mut bytes[first..])?;
    Ok(bytes)
}

pub(super) fn relay(name: &str) -> ! {
    let stdout = Tail::create(STDOUT).expect("create worker stdout tail");
    let stderr = Tail::create(STDERR).expect("create worker stderr tail");
    // The relay already belongs to OwnedTree before it runs. The native child
    // inherits that Job; even a blocked spawn/read/join/Drop is within the same
    // 30 s case and 10 s reap limits. No shell, detached process or new env var.
    let mut command = Command::new(std::env::current_exe().unwrap());
    command
        .args(super::worker_args(name, super::WORKER))
        .current_dir(std::env::current_dir().unwrap())
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    let mut child = command.spawn().expect("launch raw-output test worker");
    let out = child.stdout.take().expect("worker stdout pipe");
    let err = child.stderr.take().expect("worker stderr pipe");
    let out = std::thread::spawn(move || drain(out, stdout));
    let err = std::thread::spawn(move || drain(err, stderr));
    let status = child.wait().expect("wait for raw-output test worker");
    let out = out.join().expect("join stdout drain");
    let err = err.join().expect("join stderr drain");
    if out.is_err() || err.is_err() {
        let _ = writeln!(
            io::stderr().lock(),
            "worker capture: stdout={out:?}, stderr={err:?}"
        );
        std::process::exit(102);
    }
    // Skip relay libtest's result output. The worker's libtest status, not the
    // relay's own test status, is the result observed by the supervisor.
    std::process::exit(status.code().expect("worker exit code"));
}
