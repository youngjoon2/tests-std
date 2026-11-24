//! `hbs-peer.exe`: the replay peer that answers from a hand-written script (contract 47,
//! decision OD-36). The file rules are in `hbs_testkit::peer`.
//!
//! It answers the k-th line received on stdin with the reply lines of the script's k-th request
//! line, as raw bytes, and then carries out a directive that follows them. It never compares
//! what it received with the script and knows no JSON: the test compares the journal.
//! `! exit <code>` ends the process with that code; `! hold` stops answering and keeps reading;
//! a request beyond the script ends it with `EXIT_BEYOND_SCRIPT`; end of stdin ends it with 0.

mod replay_script;

use hbs_testkit::peer;
use replay_script::{End, Grip, Script};
use std::{
    fs::{self, File},
    io::{self, BufRead, Write},
    net::TcpListener,
    os::windows::fs::OpenOptionsExt,
    path::Path,
    process::ExitCode,
};

fn main() -> ExitCode {
    match run() {
        Ok(code) => ExitCode::from(code),
        Err(failure) => {
            // The exit code carries the failure even when stderr is gone.
            let _ = writeln!(io::stderr().lock(), "replay peer: {}", failure.message);
            ExitCode::from(failure.code)
        }
    }
}

struct Failure {
    code: u8,
    message: String,
}

fn setup(message: String) -> Failure {
    Failure {
        code: peer::EXIT_SETUP,
        message,
    }
}

fn io_failure(what: &str, error: &io::Error) -> Failure {
    Failure {
        code: peer::EXIT_IO,
        message: format!("{what} failed: {error}"),
    }
}

fn run() -> Result<u8, Failure> {
    let program = std::env::current_exe()
        .map_err(|error| setup(format!("naming its own executable failed: {error}")))?;
    let journal_path = peer::journal_path(&program);
    let mut journal = File::create_new(&journal_path).map_err(|error| {
        setup(format!(
            "creating the journal {} failed: {error}",
            journal_path.display()
        ))
    })?;
    for (index, argument) in std::env::args_os().skip(1).enumerate() {
        let number = index + 1;
        let Some(text) = argument.to_str() else {
            return Err(setup(format!("argument {number} is not valid Unicode")));
        };
        if text.contains(['\n', '\r']) {
            return Err(setup(format!(
                "argument {number} holds a line break, which a journal line cannot hold"
            )));
        }
        let line = format!("{}{text}\n", peer::JOURNAL_ARG_PREFIX);
        journal
            .write_all(line.as_bytes())
            .map_err(|error| io_failure("writing the journal", &error))?;
    }
    // Only the dedicated test entry asks for these two injected child values.
    let probe = std::env::args_os().nth(1).is_some_and(|arg| {
        Path::new(&arg).file_name() == Some(std::ffi::OsStr::new("example-env-probe.js"))
    });
    if probe {
        for key in ["CODEX_HOME", "CODEX_PATH"] {
            let value =
                std::env::var(key).map_err(|_| setup(format!("missing fixture value {key}")))?;
            writeln!(journal, "# env {key}={value}")
                .map_err(|e| io_failure("writing probe", &e))?;
        }
    }
    let script = load(&peer::script_path(&program))?;
    let _grip = grip(&script, &program, &mut journal)?;
    serve(&script, &mut journal)
}

fn load(path: &Path) -> Result<Script, Failure> {
    let bytes = fs::read(path).map_err(|error| {
        setup(format!(
            "reading the script {} failed: {error}",
            path.display()
        ))
    })?;
    Script::parse(&bytes).map_err(|problem| setup(format!("script {}: {problem}", path.display())))
}

// Resource handles stay alive through serve, including its deliberate stalls.
struct Gripped {
    _file: Option<File>,
    _port: Option<TcpListener>,
}

fn grip(script: &Script, program: &Path, journal: &mut File) -> Result<Gripped, Failure> {
    let mut held = Gripped {
        _file: None,
        _port: None,
    };
    match &script.grip {
        None => {}
        Some(Grip::File(name)) => {
            let folder = program
                .parent()
                .ok_or_else(|| setup("own executable has no folder".to_owned()))?;
            // The extended absolute form keeps a declared filename a filename, including
            // names Windows otherwise interprets as a DOS device or trims at the end.
            let folder = fs::canonicalize(folder)
                .map_err(|error| setup(format!("gripping {} failed: {error}", folder.display())))?;
            let path = folder.join(name);
            held._file = Some(
                fs::OpenOptions::new()
                    .read(true)
                    .write(true)
                    .create(true)
                    .truncate(false)
                    .share_mode(0)
                    .open(&path)
                    .map_err(|error| {
                        setup(format!("gripping {} failed: {error}", path.display()))
                    })?,
            );
        }
        Some(Grip::Port) => {
            let port = TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, 0))
                .map_err(|error| setup(format!("gripping 127.0.0.1 failed: {error}")))?;
            let number = port
                .local_addr()
                .map_err(|error| setup(format!("gripping 127.0.0.1 failed: {error}")))?
                .port();
            writeln!(journal, "# port {number}")
                .and_then(|()| journal.sync_all())
                .map_err(|error| io_failure("writing the port journal", &error))?;
            held._port = Some(port);
        }
    }
    Ok(held)
}

fn stay() -> ! {
    loop {
        std::thread::park();
    }
}

fn serve(script: &Script, journal: &mut File) -> Result<u8, Failure> {
    let mut input = io::stdin().lock();
    let mut output = io::stdout().lock();
    let mut holding = false;
    let mut lingering = false;
    let mut received = 0_usize;
    let mut pending = None;
    let mut end = script.end_after(0);
    let mut line = Vec::new();
    loop {
        match end.take() {
            Some(End::Exit(code) | End::Cut(code)) => return Ok(code),
            Some(End::Stall) => stay(),
            Some(End::Hold) => holding = true,
            Some(End::Linger) => {
                holding = true;
                lingering = true;
            }
            None => {}
        }
        line.clear();
        let read = input
            .read_until(b'\n', &mut line)
            .map_err(|error| io_failure("reading stdin", &error))?;
        if read != 0 {
            journal
                .write_all(&line)
                .and_then(|()| journal.sync_all())
                .map_err(|error| io_failure("writing the journal", &error))?;
        }
        if read == 0 || line.last() != Some(&b'\n') {
            if lingering {
                stay();
            }
            return Ok(0);
        }
        if holding || script.aside.iter().any(|prefix| line.starts_with(prefix)) {
            continue;
        }
        if let Some(index) = pending.take() {
            write_reply(script, index, &mut output)?;
            end = script.end_after(index + 1);
            if end.is_some() {
                continue;
            }
        }
        let Some(request) = script.requests.get(received) else {
            return Err(Failure {
                code: peer::EXIT_BEYOND_SCRIPT,
                message: format!(
                    "request {} goes beyond the script's {} request lines",
                    received + 1,
                    script.requests.len()
                ),
            });
        };
        if request.late {
            pending = Some(received);
        } else {
            write_reply(script, received, &mut output)?;
            end = script.end_after(received + 1);
        }
        received += 1;
    }
}

fn write_reply(script: &Script, index: usize, output: &mut impl Write) -> Result<(), Failure> {
    wait_for_event(script.requests[index].before_reply.as_deref())?;
    let replies = &script.requests[index].replies;
    let cut =
        script.requests[index].fragment || matches!(script.end_after(index + 1), Some(End::Cut(_)));
    for (number, reply) in replies.iter().enumerate() {
        output
            .write_all(reply)
            .map_err(|error| io_failure("writing stdout", &error))?;
        if !cut || number + 1 < replies.len() {
            output
                .write_all(b"\n")
                .map_err(|error| io_failure("writing stdout", &error))?;
        }
    }
    output
        .flush()
        .map_err(|error| io_failure("writing stdout", &error))?;
    wait_for_event(script.requests[index].after_reply.as_deref())
}
fn wait_for_event(name: Option<&str>) -> Result<(), Failure> {
    let Some(name) = name else {
        return Ok(());
    };
    match hbs_testkit::TestSignal::open(name)
        .and_then(|s| s.wait(std::time::Duration::from_secs(30)))
    {
        Ok(true) => Ok(()),
        Ok(false) => Err(setup("test signal deadline elapsed".into())),
        Err(e) => Err(io_failure("waiting for test signal", &e)),
    }
}
