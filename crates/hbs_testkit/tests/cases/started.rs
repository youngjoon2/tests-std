use super::support::{LIMITS, PROGRAM_LIMITS, panic_message};
use hbs_testkit::{Limits, Role, peer, scratch_dir, start_bounded, supervise};
use std::{
    ffi::OsString,
    fs,
    io::{self, BufRead, Read, Write},
    os::windows::{fs::OpenOptionsExt, process::CommandExt},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    time::Duration,
};

const GATE: &str = "hbs-testkit started program";

fn args(test: &str) -> Vec<OsString> {
    ["--exact", test, "--nocapture", "--skip", GATE]
        .map(OsString::from)
        .into()
}
fn placed(script: &[u8]) -> (PathBuf, PathBuf) {
    let folder = scratch_dir("started");
    let program = folder.join("stand-in.exe");
    fs::copy(env!("CARGO_BIN_EXE_hbs-peer"), &program).unwrap();
    fs::write(peer::script_path(&program), script).unwrap();
    (folder, program)
}

#[test]
fn start_outside_a_worker_never_launches() {
    let message = panic_message(|| {
        start_bounded(
            Path::new("absent.exe"),
            &[],
            Path::new("."),
            b"",
            PROGRAM_LIMITS,
        );
    });
    assert!(message.contains("start_bounded(absent.exe) was called outside a supervised worker"));
}

#[test]
fn input_stays_open_until_finish_and_root_termination_preserves_descendants() {
    if supervise(
        "cases::started::input_stays_open_until_finish_and_root_termination_preserves_descendants",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    let folder = scratch_dir("started-tree");
    let mut started = start_bounded(
        &std::env::current_exe().unwrap(),
        &args("cases::started::parent_program"),
        &folder,
        b"",
        PROGRAM_LIMITS,
    );
    started.end_root_after(b"ROOT READY\n");
    let path = folder.join("child.life");
    // The root is gone but the child still holds the inherited stdin until finish closes it.
    assert_eq!(fs::File::open(&path).unwrap_err().raw_os_error(), Some(32));
    let output = started.finish();
    assert_eq!(output.exit_code, Some(99));
    assert!(
        output
            .stdout
            .windows(11)
            .any(|bytes| bytes == b"ROOT READY\n")
    );
    assert!(output.stderr.ends_with(b"CHILD EXIT 42\n"));
    assert_eq!(fs::read(path).unwrap(), b"child alive; eof; exit 42");
    fs::remove_dir_all(folder).unwrap();
}

#[test]
fn an_intermediate_read_deadline_leaves_the_process_and_the_next_reply_intact() {
    if supervise(
        "cases::started::an_intermediate_read_deadline_leaves_the_process_and_the_next_reply_intact",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    let (folder, program) = placed(
        b"hbs-transcript 1\n> first\n< ready\n< part\n! fragment\n> second\n< ial reply\n! hold\n",
    );
    let mut child = start_bounded(&program, &[], &folder, b"first\n", PROGRAM_LIMITS);
    assert_eq!(child.read_line(), b"ready\n");
    child.wait_for_stdout(b"part");
    assert_eq!(child.read_line_before(std::time::Instant::now()), None);
    child.write(b"second\n");
    assert_eq!(child.read_line(), b"partial reply\n");
    assert_eq!(child.finish().exit_code, Some(0));
    assert_eq!(
        fs::read(peer::journal_path(&program)).unwrap(),
        b"first\nsecond\n"
    );
}

#[test]
fn finish_closes_input_and_preserves_the_programs_own_exit() {
    if supervise(
        "cases::started::finish_closes_input_and_preserves_the_programs_own_exit",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    let (folder, program) =
        placed(b"hbs-transcript 1\n! grip file held.port\n> r1\n< a1\n! hold\n");
    let result = start_bounded(&program, &[], &folder, b"x\ny\n", PROGRAM_LIMITS).finish();
    assert_eq!(result.exit_code, Some(0));
    assert_eq!(result.stdout, b"a1\n");
    assert!(result.stderr.is_empty());
    assert_eq!(fs::read(peer::journal_path(&program)).unwrap(), b"x\ny\n");
    fs::File::open(folder.join("held.port")).unwrap();
    fs::remove_dir_all(folder).unwrap();
}

#[test]
fn marker_misuse_and_closed_stdout_reap_before_panicking() {
    if supervise(
        "cases::started::marker_misuse_and_closed_stdout_reap_before_panicking",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    for mode in ["empty", "twice", "closed"] {
        let script = if mode == "closed" {
            b"hbs-transcript 1\n! grip file held.port\n> r1\n< ready\n! exit 7\n".as_slice()
        } else {
            b"hbs-transcript 1\n! grip file held.port\n> r1\n< ready\n! hold\n".as_slice()
        };
        let (folder, program) = placed(script);
        let mut started = start_bounded(&program, &[], &folder, b"x\n", PROGRAM_LIMITS);
        let message = panic_message(|| match mode {
            "empty" => started.end_root_after(b""),
            "twice" => {
                started.end_root_after(b"ready\n");
                started.end_root_after(b"ready\n");
            }
            _ => started.end_root_after(b"absent"),
        });
        assert!(message.starts_with("start_bounded("));
        assert!(message.contains(match mode {
            "empty" => "nonempty marker",
            "twice" => "only be called once",
            _ => "the root's stdout closed before the marker appeared",
        }));
        // Empty marker may be rejected before the peer creates its file; the tree is still gone.
        if folder.join("held.port").exists() {
            fs::File::open(folder.join("held.port")).unwrap();
        }
        drop(started);
        fs::remove_dir_all(folder).unwrap();
    }
}

#[test]
fn an_expired_marker_limit_and_a_tree_that_will_not_end_are_reaped() {
    if supervise(
        "cases::started::an_expired_marker_limit_and_a_tree_that_will_not_end_are_reaped",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    let limits = Limits {
        case: Duration::ZERO,
        reap: Duration::from_secs(30),
    };
    for marker in [true, false] {
        let (folder, program) = placed(b"hbs-transcript 1\n! linger\n");
        let mut started = start_bounded(&program, &[], &folder, b"", limits);
        let message = panic_message(|| {
            if marker {
                started.end_root_after(b"absent");
            } else {
                started.finish();
            }
        });
        assert!(
            message.contains(if marker {
                "the case limit passed before the marker appeared on the root's stdout"
            } else {
                "the case limit passed before the program's tree ended by itself"
            }),
            "{message}"
        );
        fs::remove_dir_all(folder).unwrap();
    }
}

#[test]
#[expect(
    clippy::zombie_processes,
    reason = "the root is deliberately terminated before it can wait; Started and the supervisor wait for the descendant through their owned Job"
)]
fn parent_program() {
    if !std::env::args().any(|arg| arg == GATE) {
        return;
    }
    let mut child = Command::new(std::env::current_exe().unwrap())
        .args(args("cases::started::child_program"))
        .stdin(Stdio::inherit())
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .creation_flags(0x0800_0000)
        .spawn()
        .unwrap();
    let mut stdout = io::BufReader::new(child.stdout.take().unwrap());
    let mut line = String::new();
    loop {
        line.clear();
        assert_ne!(stdout.read_line(&mut line).unwrap(), 0);
        if line.contains("CHILD READY") {
            break;
        }
    }
    println!("ROOT READY");
    io::stdout().flush().unwrap();
    loop {
        std::thread::park();
    }
}

#[test]
fn child_program() {
    if !std::env::args().any(|arg| arg == GATE) {
        return;
    }
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .share_mode(0)
        .open("child.life")
        .unwrap();
    file.write_all(b"child alive").unwrap();
    println!("CHILD READY");
    io::stdout().flush().unwrap();
    let mut bytes = Vec::new();
    io::stdin().read_to_end(&mut bytes).unwrap();
    assert!(bytes.is_empty());
    file.write_all(b"; eof; exit 42").unwrap();
    file.flush().unwrap();
    eprintln!("CHILD EXIT 42");
    std::process::exit(42);
}

#[test]
fn finishing_with_input_open_observes_spontaneous_exit_and_times_out_an_eof_reader() {
    if supervise(
        "cases::started::finishing_with_input_open_observes_spontaneous_exit_and_times_out_an_eof_reader",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    let (folder, program) = placed(b"hbs-transcript 1\n> now\n< ready\n! exit 37\n");
    let mut child = start_bounded(&program, &[], &folder, b"now\n", PROGRAM_LIMITS);
    assert_eq!(child.read_line(), b"ready\n");
    assert_eq!(child.finish_with_input_open().exit_code, Some(37));
    let (folder, program) = placed(b"hbs-transcript 1\n! hold\n");
    let child = start_bounded(
        &program,
        &[],
        &folder,
        b"",
        Limits {
            case: Duration::from_secs(2),
            reap: PROGRAM_LIMITS.reap,
        },
    );
    let message = panic_message(|| {
        child.finish_with_input_open();
    });
    assert!(
        message.contains("the case limit passed before the program's tree ended by itself"),
        "{message}"
    );
}
