//! Contract 47 byte scripts, resource lifetime and deliberately stalled processes.
use super::support::{LIMITS, PROGRAM_LIMITS};
use hbs_testkit::{Bounded, Role, peer, run_bounded, scratch_dir, supervise};
use std::{
    fs,
    io::{Read, Write},
    net::{Ipv4Addr, TcpListener},
    os::windows::{io::AsRawHandle, process::CommandExt},
    path::PathBuf,
    process::{Child, Command, Stdio},
    sync::mpsc,
    thread,
    time::Duration,
};
#[test]
fn the_stage_3_directive_spellings_are_the_contract_s() {
    let spellings = [
        (peer::DIRECTIVE_STALL, "! stall"),
        (peer::DIRECTIVE_LINGER, "! linger"),
        (peer::DIRECTIVE_LATE, "! late"),
        (peer::DIRECTIVE_CUT, "! cut"),
        (peer::DIRECTIVE_ASIDE, "! aside"),
        (peer::DIRECTIVE_GRIP_FILE, "! grip file"),
        (peer::DIRECTIVE_GRIP_PORT, "! grip port"),
        (peer::DIRECTIVE_CAPTURE, "! capture"),
        (peer::DIRECTIVE_READY, "! ready"),
    ];
    for (constant, written) in spellings {
        assert_eq!(constant, written);
    }
    assert_eq!(peer::JOURNAL_READY, "# ready");
    // Together with the two stage 1 directives no spelling starts another, so the words before
    // an operand name one directive.
    let mut all: Vec<&str> = spellings.iter().map(|(constant, _)| *constant).collect();
    all.extend(["! exit", "! hold"]);
    for (index, one) in all.iter().enumerate() {
        for other in &all[index + 1..] {
            assert!(
                !one.starts_with(other) && !other.starts_with(one),
                "{one:?} and {other:?}"
            );
        }
    }
}

struct Layout {
    folder: PathBuf,
    program: PathBuf,
}
impl Layout {
    fn new(script: &[u8]) -> Self {
        let folder = scratch_dir("directives");
        let program = folder.join("stand-in.exe");
        fs::copy(env!("CARGO_BIN_EXE_hbs-peer"), &program).unwrap();
        fs::write(peer::script_path(&program), script).unwrap();
        Self { folder, program }
    }
    fn run(&self, input: &[u8]) -> Bounded {
        run_bounded(
            &self.program,
            &["--one".into()],
            &self.folder,
            input,
            PROGRAM_LIMITS,
        )
    }
    fn spawn(&self) -> Child {
        Command::new(&self.program)
            .arg("--one")
            .current_dir(&self.folder)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .creation_flags(0x0800_0000)
            .spawn()
            .unwrap()
    }
    fn journal(&self) -> Vec<u8> {
        fs::read(peer::journal_path(&self.program)).unwrap()
    }
    fn remove(self) {
        fs::remove_dir_all(self.folder).unwrap();
    }
}

#[test]
fn late_replies_wait_for_the_next_request_and_eof_discards_them_and_the_end() {
    if supervise(
        "cases::directives::late_replies_wait_for_the_next_request_and_eof_discards_them_and_the_end",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    for (script, input, output, code) in [
        (
            b"hbs-transcript 1 late reply\n> r1\n< a1\n! late\n> r2\n< a2\n".as_slice(),
            b"x\ny\n".as_slice(),
            b"a1\na2\n".as_slice(),
            0,
        ),
        (
            b"hbs-transcript 1\n> r1\n< a1\n! late\n! exit 70\n",
            b"x\n",
            b"",
            0,
        ),
        (
            b"hbs-transcript 1\n> r1\n< a1\n! late\n! stall\n",
            b"x\npartial",
            b"",
            0,
        ),
        (
            b"hbs-transcript 1\n> r1\n< a1\n! late\n! linger\n",
            b"x\n",
            b"",
            0,
        ),
        (
            b"hbs-transcript 1\n> r1\n< a1\n! late\n! exit 70\n",
            b"x\ny\n",
            b"a1\n",
            70,
        ),
        (
            b"hbs-transcript 1\n> r1\n< a1\n! late\n> r2\n< a2\n! late\n> r3\n< a3\n",
            b"x\ny\nz\n",
            b"a1\na2\na3\n",
            0,
        ),
    ] {
        let layout = Layout::new(script);
        let result = layout.run(input);
        assert_eq!(result.exit_code, Some(code));
        assert_eq!(result.stdout, output);
        assert!(result.stderr.is_empty());
        assert_eq!(
            layout.journal(),
            [b"# arg --one\n".as_slice(), input].concat()
        );
        layout.remove();
    }
}

#[test]
fn cut_omits_only_the_last_lf_even_when_the_request_is_late() {
    if supervise(
        "cases::directives::cut_omits_only_the_last_lf_even_when_the_request_is_late",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    for late in [false, true] {
        let mut script = b"hbs-transcript 1\n> r1\n< first\n< \xfflast\r\n".to_vec();
        if late {
            script.extend_from_slice(b"! late\n");
        }
        script.extend_from_slice(b"! cut 255\n");
        let layout = Layout::new(&script);
        let input = if late {
            b"x\ny\n".as_slice()
        } else {
            b"x\n".as_slice()
        };
        let result = layout.run(input);
        assert_eq!(result.exit_code, Some(255));
        assert_eq!(result.stdout, b"first\n\xfflast\r");
        assert!(result.stderr.is_empty());
        assert_eq!(
            layout.journal(),
            [b"# arg --one\n".as_slice(), input].concat()
        );
        layout.remove();
    }
}

#[test]
fn aside_matches_only_initial_raw_bytes_and_never_releases_a_pending_reply() {
    if supervise(
        "cases::directives::aside_matches_only_initial_raw_bytes_and_never_releases_a_pending_reply",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    let script = b"hbs-transcript 1\n! aside ping \n! aside \xff\r\n> r1\n< a1\n! late\n> r2\n< a2\n! exit 9\n";
    for (input, expected, code) in [
        (
            b"ping 1\nx\n\xff\r raw\nping 2\n".as_slice(),
            b"".as_slice(),
            0,
        ),
        (b"ping 1\nx\nping 2\ninside ping 3\n", b"a1\na2\n", 9),
    ] {
        let layout = Layout::new(script);
        let result = layout.run(input);
        assert_eq!(result.exit_code, Some(code));
        assert_eq!(result.stdout, expected);
        assert!(result.stderr.is_empty());
        assert_eq!(
            layout.journal(),
            [b"# arg --one\n".as_slice(), input].concat()
        );
        layout.remove();
    }
}

/// Contract 47, section 17: `! capture` copies the bytes a received line holds between its
/// opening and closing bytes into every later reply line, in place of its name, as received
/// (the JSON escapes of a path stay escapes). The value is the first line's; the journal stays
/// as received. A reply that names a capture before a line held it, and a line that holds the
/// opening bytes without the closing ones, end the peer with `EXIT_CAPTURE` and write nothing
/// of that reply. Catches a reply written with the name left in, a value taken from a later
/// line, and a silent empty value.
#[test]
fn capture_writes_the_received_bytes_into_later_replies_and_refuses_an_early_name() {
    if supervise(
        "cases::directives::capture_writes_the_received_bytes_into_later_replies_and_refuses_an_early_name",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    assert_eq!(peer::EXIT_CAPTURE, 93);
    let script = concat!(
        "hbs-transcript 1 captured folder\n",
        "! capture @DIR@ \"cwd\":\" \"\n",
        "> new\n",
        "< {\"seen\":1}\n",
        "> prompt\n",
        "< {\"where\":\"@DIR@\\\\a.hbt\",\"also\":\"@DIR@\"}\n",
        "> again\n",
        "< @DIR@\n",
        "! exit 4\n",
    );
    let input = concat!(
        "{\"cwd\":\"C:\\\\x\\\\edits\",\"also\":1}\n",
        "{\"cwd\":\"C:\\\\later\"}\n",
        "third\n",
    );
    let layout = Layout::new(script.as_bytes());
    let result = layout.run(input.as_bytes());
    assert_eq!(result.exit_code, Some(4));
    assert_eq!(
        String::from_utf8(result.stdout).unwrap(),
        concat!(
            "{\"seen\":1}\n",
            "{\"where\":\"C:\\\\x\\\\edits\\\\a.hbt\",\"also\":\"C:\\\\x\\\\edits\"}\n",
            "C:\\\\x\\\\edits\n",
        )
    );
    assert!(result.stderr.is_empty());
    assert_eq!(
        layout.journal(),
        [b"# arg --one\n".as_slice(), input.as_bytes()].concat()
    );
    layout.remove();
    // Named before any received line held it: nothing of that reply is written.
    let early = b"hbs-transcript 1\n! capture @DIR@ cwd= ;\n> first\n< before\n< use @DIR@\n";
    let layout = Layout::new(early);
    let result = layout.run(b"no folder here\n");
    assert_eq!(result.exit_code, Some(peer::EXIT_CAPTURE.into()));
    assert!(result.stdout.is_empty(), "{:?}", result.stdout);
    let stderr = String::from_utf8(result.stderr).unwrap();
    assert!(stderr.contains("capture @DIR@"), "{stderr}");
    layout.remove();
    // The opening bytes without the closing ones after them.
    let layout = Layout::new(early);
    let result = layout.run(b"cwd=C:\\x\n");
    assert_eq!(result.exit_code, Some(peer::EXIT_CAPTURE.into()));
    assert!(result.stdout.is_empty());
    layout.remove();
}

#[test]
fn each_extended_grammar_error_names_its_line_before_reading_or_gripping() {
    if supervise(
        "cases::directives::each_extended_grammar_error_names_its_line_before_reading_or_gripping",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    let cases = [
        ("! aside \n", 3),
        ("! aside\n", 3),
        ("! grip file\n", 3),
        ("! grip port\n", 3),
        ("! grip file two\n", 3),
        ("> x\n! aside z\n", 4),
        ("> x\n! grip port\n", 4),
        ("! late\n", 3),
        ("> x\n! late\n! late\n", 5),
        ("> x\n! late\n< y\n", 5),
        ("! cut 1\n", 3),
        ("> x\n! cut 1\n", 4),
        ("> x\n< \n! cut 1\n", 5),
        ("> x\n< y\n! cut 256\n", 5),
        ("> x\n< y\n! cut -1\n", 5),
        ("> x\n< y\n! cut 1 2\n", 5),
        ("! stall extra\n", 3),
        ("! linger extra\n", 3),
        ("> x\n! late extra\n", 4),
        ("! grip port extra\n", 3),
        ("! stall\n> x\n", 4),
        ("! linger\n< y\n", 4),
        ("! never\n", 3),
        ("! capture a b\n", 3),
        ("! capture a  b c\n", 3),
        ("! capture a b c d\n", 3),
        ("! capture name b c\n! capture am b c\n", 4),
        ("> x\n! capture a b c\n", 4),
        ("> x\n! ready\n", 4),
        ("! ready\n! ready\n", 4),
        ("! ready extra\n", 3),
    ];
    for (tail, line) in cases {
        let script = format!("hbs-transcript 1\n! grip file held.port\n{tail}");
        check_bad_script(script.as_bytes(), line);
    }
    for name in ["", ".", "..", "a/b", "a\\b", "a:b"] {
        check_bad_script(
            format!("hbs-transcript 1\n! grip file {name}\n").as_bytes(),
            2,
        );
    }
    check_bad_script(b"hbs-transcript 1\n! grip file \xff\n", 2);
}

fn check_bad_script(script: &[u8], line: usize) {
    let layout = Layout::new(script);
    let result = layout.run(b"x\ny\n");
    assert_eq!(result.exit_code, Some(90), "{script:?}");
    assert!(result.stdout.is_empty());
    let stderr = String::from_utf8(result.stderr).unwrap();
    assert!(
        stderr.contains(&format!(".script: line {line}:")),
        "{stderr}"
    );
    assert_eq!(layout.journal(), b"# arg --one\n");
    assert!(!layout.folder.join("held.port").exists());
    layout.remove();
}

fn first_answer(child: &mut Child) {
    child.stdin.as_mut().unwrap().write_all(b"x\n").unwrap();
    let mut reply = [0; 3];
    child
        .stdout
        .as_mut()
        .unwrap()
        .read_exact(&mut reply)
        .unwrap();
    assert_eq!(&reply, b"a1\n");
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn TerminateProcess(process: *mut std::ffi::c_void, code: u32) -> i32;
    fn WaitForSingleObject(handle: *mut std::ffi::c_void, milliseconds: u32) -> u32;
}

fn end(child: &mut Child) {
    // SAFETY: this Child owns the process handle, and only that process is ended.
    assert_ne!(unsafe { TerminateProcess(child.as_raw_handle(), 99) }, 0);
    assert_eq!(child.wait().unwrap().code(), Some(99));
}

#[test]
fn stall_stops_the_journal_and_the_writer_until_the_process_is_ended() {
    if supervise(
        "cases::directives::stall_stops_the_journal_and_the_writer_until_the_process_is_ended",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    let layout = Layout::new(b"hbs-transcript 1\n> r1\n< a1\n! stall\n");
    let mut child = layout.spawn();
    first_answer(&mut child);
    let mut pipe = child.stdin.take().unwrap();
    let (begun, started) = mpsc::channel();
    let (done, completion) = mpsc::channel();
    let writer = thread::spawn(move || {
        begun.send(()).unwrap();
        let bytes = [b'x'; 8192];
        loop {
            if let Err(error) = pipe.write_all(&bytes) {
                done.send(error).unwrap();
                break;
            }
        }
    });
    started.recv().unwrap();
    assert!(matches!(
        completion.recv_timeout(Duration::from_secs(3)),
        Err(mpsc::RecvTimeoutError::Timeout)
    ));
    assert!(child.try_wait().unwrap().is_none());
    assert_eq!(layout.journal(), b"# arg --one\nx\n");
    end(&mut child);
    assert_eq!(
        completion.recv().unwrap().kind(),
        std::io::ErrorKind::BrokenPipe
    );
    writer.join().unwrap();
    let result = child.wait_with_output().unwrap();
    assert!(result.stdout.is_empty() && result.stderr.is_empty());
    assert_eq!(layout.journal(), b"# arg --one\nx\n");
    layout.remove();
}

#[test]
fn linger_keeps_the_orphan_file_after_eof_until_reaped_with_99() {
    if supervise(
        "cases::directives::linger_keeps_the_orphan_file_after_eof_until_reaped_with_99",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    let layout = Layout::new(
        b"hbs-transcript 1 orphan adapter\n! grip file port.lock\n> r1\n< a1\n! linger\n",
    );
    let path = layout.folder.join("port.lock");
    fs::write(&path, b"unchanged").unwrap();
    let mut child = layout.spawn();
    first_answer(&mut child);
    assert_eq!(fs::File::open(&path).unwrap_err().raw_os_error(), Some(32));
    child
        .stdin
        .as_mut()
        .unwrap()
        .write_all(b"y\npartial")
        .unwrap();
    child.stdin.take();
    // SAFETY: the handle is owned by child. This one generous nontermination smoke is bounded.
    assert_eq!(
        unsafe { WaitForSingleObject(child.as_raw_handle(), 3000) },
        258
    );
    assert_eq!(layout.journal(), b"# arg --one\nx\ny\npartial");
    assert_eq!(fs::File::open(&path).unwrap_err().raw_os_error(), Some(32));
    end(&mut child);
    let result = child.wait_with_output().unwrap();
    assert!(result.stdout.is_empty() && result.stderr.is_empty());
    assert_eq!(fs::read(&path).unwrap(), b"unchanged");
    layout.remove();
}

#[test]
fn gripped_port_is_named_after_arguments_and_is_released_only_after_exit() {
    if supervise(
        "cases::directives::gripped_port_is_named_after_arguments_and_is_released_only_after_exit",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    let layout = Layout::new(b"hbs-transcript 1\n! grip port\n> r1\n< a1\n! hold\n");
    let mut child = layout.spawn();
    first_answer(&mut child);
    let journal = String::from_utf8(layout.journal()).unwrap();
    let port: u16 = journal
        .strip_prefix("# arg --one\n# port ")
        .unwrap()
        .strip_suffix("\nx\n")
        .unwrap()
        .parse()
        .unwrap();
    assert_ne!(port, 0);
    assert!(TcpListener::bind((Ipv4Addr::LOCALHOST, port)).is_err());
    child.stdin.take();
    let result = child.wait_with_output().unwrap();
    assert_eq!(result.status.code(), Some(0));
    assert!(result.stdout.is_empty() && result.stderr.is_empty());
    let released = TcpListener::bind((Ipv4Addr::LOCALHOST, port)).unwrap();
    drop(released);
    layout.remove();
}

/// `! ready` (package LOAD-5): before any input the journal holds the argument lines and then
/// `# ready`, by then the grip is held, and the received lines follow it. The wait is on the
/// journal's change, the event a test waits for. The slips this catches: the line written after
/// the first input line (the wait would not end before input), before the grip, without its
/// flush (the change would not be seen), or not at all.
#[test]
fn ready_is_journaled_after_the_grip_and_before_the_first_input_line() {
    if supervise(
        "cases::directives::ready_is_journaled_after_the_grip_and_before_the_first_input_line",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    let layout =
        Layout::new(b"hbs-transcript 1\n! grip file held.lock\n! ready\n> r1\n< a1\n! hold\n");
    let path = layout.folder.join("held.lock");
    let mut child = layout.spawn();
    hbs_testkit::wait_for_journal_line(
        &peer::journal_path(&layout.program),
        PROGRAM_LIMITS.case,
        |line| line == peer::JOURNAL_READY,
    )
    .unwrap();
    assert_eq!(layout.journal(), b"# arg --one\n# ready\n");
    assert_eq!(fs::File::open(&path).unwrap_err().raw_os_error(), Some(32));
    first_answer(&mut child);
    child.stdin.take();
    let result = child.wait_with_output().unwrap();
    assert_eq!(result.status.code(), Some(0));
    assert!(result.stdout.is_empty() && result.stderr.is_empty());
    assert_eq!(layout.journal(), b"# arg --one\n# ready\nx\n");
    layout.remove();
}

#[test]
fn grip_setup_failure_answers_nothing_and_names_the_resource() {
    if supervise(
        "cases::directives::grip_setup_failure_answers_nothing_and_names_the_resource",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    let layout = Layout::new(b"hbs-transcript 1\n! grip file held.port\n> r1\n< a1\n");
    fs::create_dir(layout.folder.join("held.port")).unwrap();
    let result = layout.run(b"x\n");
    assert_eq!(result.exit_code, Some(90));
    assert!(result.stdout.is_empty());
    let stderr = String::from_utf8(result.stderr).unwrap();
    assert!(
        stderr.starts_with("replay peer: gripping ") && stderr.contains("held.port failed:"),
        "{stderr}"
    );
    assert_eq!(layout.journal(), b"# arg --one\n");
    layout.remove();
}

#[test]
fn journal_change_armed_before_read_observes_a_racing_append_and_only_complete_lines() {
    if supervise(
        "cases::directives::journal_change_armed_before_read_observes_a_racing_append_and_only_complete_lines",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    let dir = scratch_dir("journal-change");
    let path = dir.join("events");
    fs::write(&path, b"initial\nmar").unwrap();
    hbs_testkit::wait_for_journal_line(&path, Duration::ZERO, |line| line == "initial").unwrap();
    assert_eq!(
        hbs_testkit::wait_for_journal_line(&path, Duration::ZERO, |line| line == "mar")
            .unwrap_err()
            .kind(),
        std::io::ErrorKind::TimedOut
    );
    let writer = fs::OpenOptions::new().append(true).open(&path).unwrap();
    let written = std::cell::Cell::new(false);
    hbs_testkit::wait_for_journal_line(&path, Duration::from_secs(5), |line| {
        if line == "initial" && !written.replace(true) {
            // The initial read already took its snapshot. Append before the observer starts waiting.
            (&writer).write_all(b"ker\n").unwrap();
            writer.sync_all().unwrap();
        }
        line == "marker"
    })
    .unwrap();
    assert!(written.get());
    drop(writer);
    fs::remove_dir_all(dir).unwrap();
}
