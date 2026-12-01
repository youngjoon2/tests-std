//! The server against the hand references it answers for (contract 59, 9: the files whose
//! side holds M, and this crate's own `tests/data/*.operate`). The real `hbs_control_mcp.exe`
//! runs under the bounded supervisor; the test is the agent on its stdin and stdout and the app
//! on the pipe, and gives the reference's `a>` and `p<` lines. The server's `a<` and `p>` lines
//! must be the reference's bytes (`"*"` masks the server's version and the system's text).
//!
//! The app's end is played two ways. Through a raw pipe the test makes, the `p>` lines are read
//! as bytes and the `p<` lines written as they stand. Through `host::Channel`, the app's end of
//! this crate, the events must say the same: a request or a withdrawal written with the codec is
//! the reference's line, and the channel answers the greeting itself.

use crate::support::{
    LIMITS, Peer, Step, accept, assert_line, block_on, connect_state, fresh_pipe_name, long_result,
    make_pipe, steps,
};
use hbs_control_mcp::host::{Channel, ChannelEnd, ChannelError, ChannelEvent};
use hbs_control_mcp::{ArgsError, TicketError, load_ticket, parse_server_args};
use hbs_testkit::{Role, Started, run_bounded, scratch_dir, start_bounded, supervise};
use hbs_wire::operate::{
    ChannelMessage, ChannelReply, RequestId, TICKET_ARG, Ticket, decode_channel_line,
    decode_reply_line, encode_channel_message, encode_outcome, encode_request,
};
use std::ffi::OsString;
use std::os::windows::io::OwnedHandle;
use std::path::{Path, PathBuf};
use windows::Win32::Foundation::ERROR_PIPE_LISTENING;

const SERVER: &str = env!("CARGO_BIN_EXE_hbs_control_mcp");

// One literal path per reference, so the gate sees which files this test reads.
const REFERENCES: [(&str, &str); 18] = [
    (
        "look",
        include_str!("../../../../fixtures/s10/control/look.operate"),
    ),
    (
        "allowed-simulation",
        include_str!("../../../../fixtures/s10/control/allowed-simulation.operate"),
    ),
    (
        "refused",
        include_str!("../../../../fixtures/s10/control/refused.operate"),
    ),
    (
        "unavailable",
        include_str!("../../../../fixtures/s10/control/unavailable.operate"),
    ),
    (
        "bench-arming",
        include_str!("../../../../fixtures/s10/control/bench-arming.operate"),
    ),
    (
        "bench-armed",
        include_str!("../../../../fixtures/s10/control/bench-armed.operate"),
    ),
    (
        "without-approval",
        include_str!("../../../../fixtures/s10/control/without-approval.operate"),
    ),
    (
        "kind-allowed",
        include_str!("../../../../fixtures/s10/control/kind-allowed.operate"),
    ),
    (
        "turn-cancel",
        include_str!("../../../../fixtures/s10/control/turn-cancel.operate"),
    ),
    (
        "withdrawn",
        include_str!("../../../../fixtures/s10/control/withdrawn.operate"),
    ),
    (
        "channel-closed",
        include_str!("../../../../fixtures/s10/control/channel-closed.operate"),
    ),
    (
        "new-project",
        include_str!("../../../../fixtures/s10/control/new-project.operate"),
    ),
    (
        "import-proposal",
        include_str!("../../../../fixtures/s10/control/import-proposal.operate"),
    ),
    (
        "ticket-refused",
        include_str!("../../../../fixtures/s10/control/ticket-refused.operate"),
    ),
    (
        "ticket-unavailable",
        include_str!("../../../../fixtures/s10/control/ticket-unavailable.operate"),
    ),
    ("queue", include_str!("../data/queue.operate")),
    ("id-bound", include_str!("../data/id-bound.operate")),
    ("too-long", include_str!("../data/too-long.operate")),
];
// This crate's references of an `initialize` that comes before the app's answer to the
// greeting (review F3 of AIC-M). Played with the raw app end only: it writes the greeting's
// answer where the reference has it, while `host::Channel` answers the greeting at once.
const INITIALIZE_FIRST: [(&str, &str); 3] = [
    (
        "initialize-first",
        include_str!("../data/initialize-first.operate"),
    ),
    (
        "initialize-first-refused",
        include_str!("../data/initialize-first-refused.operate"),
    ),
    (
        "initialize-first-closed",
        include_str!("../data/initialize-first-closed.operate"),
    ),
];
const TICKET: &[u8] = include_bytes!("../../../../fixtures/s10/control/ticket.json");

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Raw,
    Host,
}

/// The app's end a replay plays.
enum App {
    /// The reference never reaches a pipe.
    None,
    Raw {
        name: String,
        listening: Option<OwnedHandle>,
        peer: Option<Peer>,
        /// A second instance of the name made once the app closed its end: whether the server
        /// connects again.
        probe: Option<OwnedHandle>,
    },
    Host {
        channel: Option<Channel>,
        ended: Option<ChannelEnd>,
    },
}

impl App {
    fn peer(&mut self) -> &mut Peer {
        match self {
            App::Raw {
                listening, peer, ..
            } => {
                if let Some(pipe) = listening.take() {
                    *peer = Some(accept(pipe));
                }
                peer.as_mut()
                    .unwrap_or_else(|| panic!("the app closed its end"))
            }
            _ => panic!("not a raw app"),
        }
    }

    fn channel(&mut self) -> &mut Channel {
        match self {
            App::Host {
                channel: Some(channel),
                ..
            } => channel,
            _ => panic!("no open host channel"),
        }
    }

    /// A `p>` line: the server's next message on the pipe.
    fn expect(&mut self, case: &str, line: &str) {
        if let App::Raw { .. } = self {
            let got = self
                .peer()
                .read_line()
                .unwrap_or_else(|| panic!("{case}: the pipe ended before {line}"));
            assert_line(case, line, &got);
            return;
        }
        let expected = decode_channel_line(line.as_bytes())
            .unwrap_or_else(|error| panic!("{case}: {error}: {line}"));
        let event =
            block_on(self.channel().next_event()).unwrap_or_else(|error| panic!("{case}: {error}"));
        let written = match (&expected, event) {
            (ChannelMessage::Hello { .. }, ChannelEvent::Connected { .. }) => return,
            (ChannelMessage::Hello { .. }, ChannelEvent::Ended(end)) => {
                assert_eq!(end, ChannelEnd::TicketRefused, "{case}");
                if let App::Host { ended, .. } = self {
                    *ended = Some(end);
                }
                return;
            }
            (ChannelMessage::Request { .. }, ChannelEvent::Request { id, operation }) => {
                encode_request(&id, &operation)
            }
            (ChannelMessage::Withdraw { .. }, ChannelEvent::Withdrawn { id }) => {
                encode_channel_message(&ChannelMessage::Withdraw { request: id })
            }
            (_, other) => panic!("{case}: {other:?} where the reference has {line}"),
        };
        let written = written.unwrap_or_else(|error| panic!("{case}: {error}"));
        assert_line(case, line, written.as_bytes());
    }

    /// A `p<` line: the app writes it (the host channel answers the greeting itself).
    fn write(&mut self, case: &str, line: &str) {
        if let App::Raw { .. } = self {
            self.peer().write_line(line.as_bytes());
            return;
        }
        match decode_reply_line(line.as_bytes()) {
            Ok(ChannelReply::Answered { id, outcome }) => self
                .channel()
                .reply(&id, &outcome)
                .unwrap_or_else(|error| panic!("{case}: {error}")),
            Ok(ChannelReply::Greeted { .. } | ChannelReply::Refused { .. }) => {}
            Err(error) => panic!("{case}: {error}: {line}"),
        }
    }

    fn long_result(&mut self, case: &str, id: &str) {
        let id = RequestId(id.to_owned());
        let outcome = long_result();
        if let App::Raw { .. } = self {
            let line = encode_outcome(&id, &outcome).unwrap_or_else(|error| panic!("{error}"));
            self.peer().write_line(line.as_bytes());
            return;
        }
        self.channel()
            .reply(&id, &outcome)
            .unwrap_or_else(|error| panic!("{case}: {error}"));
    }

    /// `! channel closed by the app`.
    fn close(&mut self, case: &str) {
        match self {
            App::Raw {
                name, peer, probe, ..
            } => {
                drop(peer.take());
                let made = make_pipe(name, 2, true);
                // The first call puts the new instance in its listening state.
                connect_state(&made);
                *probe = Some(made);
            }
            App::Host { channel, ended } => {
                if ended.is_none() {
                    let channel = channel
                        .take()
                        .unwrap_or_else(|| panic!("{case}: no channel"));
                    channel
                        .close()
                        .unwrap_or_else(|error| panic!("{case}: {error}"));
                    *ended = Some(ChannelEnd::Closed);
                }
            }
            App::None => panic!("{case}: no app end to close"),
        }
    }

    /// `! pipe quiet`: nothing the server wrote waits on the pipe (raw end only; the host
    /// channel reads ahead).
    fn quiet(&mut self, case: &str) {
        if let App::Raw { .. } = self {
            assert_eq!(self.peer().waiting(), 0, "{case}: bytes on the pipe");
        }
    }

    /// After the server ended: nothing more came on the pipe, it ended, and the server did not
    /// connect again.
    fn finish(&mut self, case: &str) {
        match self {
            App::None => {}
            App::Raw { peer, probe, .. } => {
                if let Some(peer) = peer.as_mut() {
                    let more = peer.read_line();
                    assert!(
                        more.is_none(),
                        "{case}: more on the pipe: {:?}",
                        more.map(|line| String::from_utf8_lossy(&line).into_owned())
                    );
                }
                if let Some(probe) = probe {
                    assert_eq!(
                        connect_state(probe),
                        ERROR_PIPE_LISTENING.0,
                        "{case}: the server joined the pipe again"
                    );
                }
            }
            App::Host { channel, ended } => {
                if ended.is_none() {
                    let channel = channel
                        .as_mut()
                        .unwrap_or_else(|| panic!("{case}: no channel"));
                    let last = block_on(channel.next_event());
                    assert_eq!(
                        last,
                        Ok(ChannelEvent::Ended(ChannelEnd::Closed)),
                        "{case}: the channel after the server ended"
                    );
                    let after = block_on(channel.next_event());
                    assert_eq!(
                        after,
                        Err(ChannelError::Ended(ChannelEnd::Closed)),
                        "{case}"
                    );
                }
            }
        }
    }
}

fn strip_lf(line: &[u8]) -> &[u8] {
    line.strip_suffix(b"\n").unwrap_or(line)
}

/// The secret of the reference's greeting, when it has one.
fn greeting_secret(steps: &[Step]) -> Option<String> {
    steps.iter().find_map(|step| match step {
        Step::ServerSends(line) => match decode_channel_line(line.as_bytes()) {
            Ok(ChannelMessage::Hello { hello, .. }) => Some(hello.secret),
            _ => None,
        },
        _ => None,
    })
}

/// Plays one reference against a new server process.
fn replay(case: &str, text: &str, mode: Mode) {
    let steps = steps(text);
    let scratch = scratch_dir("operate");
    let ticket_path = scratch.join("ticket.json");
    let reference = Ticket::decode(TICKET).unwrap_or_else(|error| panic!("{error}"));
    let write_ticket = |ticket: &Ticket| {
        let bytes = ticket.encode().unwrap_or_else(|error| panic!("{error}"));
        std::fs::write(&ticket_path, bytes).unwrap_or_else(|error| panic!("{error}"));
    };
    let mut app = match (greeting_secret(&steps), mode) {
        // ticket-unavailable: the ticket the argument names is missing.
        (None, _) => App::None,
        (Some(secret), Mode::Raw) => {
            let name = fresh_pipe_name();
            write_ticket(&Ticket {
                pipe: name.clone(),
                secret,
            });
            App::Raw {
                listening: Some(make_pipe(&name, 2, false)),
                name,
                peer: None,
                probe: None,
            }
        }
        (Some(secret), Mode::Host) => {
            let (channel, mut ticket) =
                Channel::open().unwrap_or_else(|error| panic!("{case}: {error}"));
            // A reference that greets with another secret than its ticket's (ticket-refused)
            // gets a ticket of the channel's pipe and that other secret.
            if secret != reference.secret {
                ticket.secret = secret;
            }
            write_ticket(&ticket);
            App::Host {
                channel: Some(channel),
                ended: None,
            }
        }
    };
    let args: [OsString; 2] = [TICKET_ARG.into(), ticket_path.clone().into_os_string()];
    let mut server: Started = start_bounded(Path::new(SERVER), &args, &scratch, b"", LIMITS);
    let mut answers = Vec::new();
    for step in &steps {
        match step {
            Step::AgentWrites(line) => server.write(format!("{line}\n").as_bytes()),
            Step::ServerAnswers(line) => {
                let got = server.read_line();
                assert_line(case, line, strip_lf(&got));
                answers.push(line.as_str());
            }
            Step::ServerSends(line) => app.expect(case, line),
            Step::AppWrites(line) => app.write(case, line),
            Step::AppCloses => app.close(case),
            Step::PipeQuiet => app.quiet(case),
            Step::LongResult(id) => app.long_result(case, id),
        }
    }
    let ended = server.finish();
    assert_eq!(
        ended.exit_code,
        Some(0),
        "{case}: {}",
        String::from_utf8_lossy(&ended.stderr)
    );
    // Every line the server wrote is one of the reference's answers, in order, and no more.
    let written: Vec<&[u8]> = ended
        .stdout
        .split_inclusive(|byte| *byte == b'\n')
        .collect();
    assert_eq!(written.len(), answers.len(), "{case}: the server's lines");
    for (expected, line) in answers.iter().zip(&written) {
        assert!(line.ends_with(b"\n"), "{case}: a line without its LF");
        assert_line(case, expected, strip_lf(line));
    }
    app.finish(case);
    drop(app);
    std::fs::remove_dir_all(&scratch).unwrap_or_else(|error| panic!("{error}"));
}

/// The server writes the references' bytes on stdout and on the pipe, the app's end being a raw
/// pipe the test reads and writes: the greeting with the ticket's secret, the handshake, the
/// tool list, each call passed on as the reference's request, each answer as the reference's
/// tool result, the withdrawals of cancelled calls and no answer to them, `channel_closed`
/// once the app closed the pipe (and no second join of a new instance of its name), the
/// handshake's -32020 and -32021 and the -32010 after them, one call at a time with the later
/// ones waiting in order, the refusal of a 257-byte id, and -32014 for an answer whose MCP line
/// would pass the bound. Each server ends with 0 at the end of its input. Catches a server
/// that writes a byte the references do not hold, answers a cancelled call, passes a call on
/// before the answer of the one the app has, sends a cancelled waiting call, joins the pipe
/// again, sends a long id to the app, or writes a line over the bound.
#[test]
fn the_server_writes_the_references_bytes_to_a_raw_app_end() {
    if supervise(
        "server::the_server_writes_the_references_bytes_to_a_raw_app_end",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    for (case, text) in REFERENCES {
        replay(case, text, Mode::Raw);
    }
}

/// The same references with `host::Channel` as the app's end: the channel takes the server's
/// greeting (and refuses the one of `ticket-refused`, ending with `TicketRefused`), its events
/// are the references' requests and withdrawals, its replies reach the agent as the references'
/// tool results, its close is the server's `channel_closed`, and the server's end of input ends
/// the channel with `Closed`. Catches a server and a channel that each pass against their own
/// reading of the references but not against each other (another envelope order, another id
/// numbering, a greeting the channel refuses).
#[test]
fn the_server_and_the_host_channel_play_the_references() {
    if supervise(
        "server::the_server_and_the_host_channel_play_the_references",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    for (case, text) in REFERENCES {
        replay(case, text, Mode::Host);
    }
}

/// An `initialize` that comes before the app's answer to the greeting waits for that answer
/// (6.3: the handshake fails with the greeting's cause), in an order the test makes by events
/// (review F3 of AIC-M). The raw app end has read the greeting and holds its answer; the agent
/// sends `initialize` and then `ping`, and the ping's answer, the first line on stdout, shows
/// that the server has read the `initialize` and written nothing for it. Only then the answer
/// comes: the greeting's result, its refusal (-32030, the app closes the pipe), or the pipe's
/// end without an answer. The waiting `initialize` is answered as that says: the handshake's
/// result and a call carried to the app; -32021 `ticket_refused`; -32021 with the system's text
/// (and -32010 after both). Catches a server that answers the `initialize` before the
/// greeting's answer (a success, or any other line), one that leaves it unanswered once the
/// answer has come, and one that answers it with a success after a refusal or the pipe's end.
#[test]
fn an_initialize_before_the_greetings_answer_waits_for_it() {
    if supervise(
        "server::an_initialize_before_the_greetings_answer_waits_for_it",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    for (case, text) in INITIALIZE_FIRST {
        replay(case, text, Mode::Raw);
    }
}

fn args(list: &[&str]) -> Vec<OsString> {
    list.iter().map(OsString::from).collect()
}

/// The arguments are one `--ticket <absolute path>` pair (6.1). Catches a server that takes no
/// argument, another flag, a second pair, a trailing argument or a relative path.
#[test]
fn the_arguments_are_one_ticket_pair() {
    let absolute = Path::new(env!("CARGO_MANIFEST_DIR")).join("ticket.json");
    let absolute = absolute.to_string_lossy().into_owned();
    assert_eq!(parse_server_args(args(&[])), Err(ArgsError::Missing));
    assert_eq!(
        parse_server_args(args(&[TICKET_ARG])),
        Err(ArgsError::Missing)
    );
    assert_eq!(
        parse_server_args(args(&["--snapshot", &absolute])),
        Err(ArgsError::Unexpected("--snapshot".to_owned()))
    );
    assert_eq!(
        parse_server_args(args(&[TICKET_ARG, &absolute, "--verbose"])),
        Err(ArgsError::Unexpected("--verbose".to_owned()))
    );
    assert_eq!(
        parse_server_args(args(&[TICKET_ARG, "control\\ticket.json"])),
        Err(ArgsError::NotAbsolute(PathBuf::from(
            "control\\ticket.json"
        )))
    );
    assert_eq!(
        parse_server_args(args(&[TICKET_ARG, &absolute])),
        Ok(PathBuf::from(&absolute))
    );
}

/// FN-F10 of BB3 (6.1): the real server refuses arguments that are not one ticket pair in words
/// on stderr, `Error: ` and the cause, then the usage line, and ends with 1 before it reads a
/// ticket or joins a pipe; it writes nothing on stdout. Catches the Rust `Debug` form of before
/// (`Error: Missing`, `Error: NotAbsolute("…")`), a cause left out, and another code.
#[test]
fn the_server_refuses_other_arguments_in_words() {
    if supervise(
        "server::the_server_refuses_other_arguments_in_words",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    let scratch = scratch_dir("arguments");
    let absolute = scratch.join("ticket.json").to_string_lossy().into_owned();
    for (given, cause) in [
        (vec![], "expected --ticket <absolute path>".to_owned()),
        (
            vec![TICKET_ARG],
            "expected --ticket <absolute path>".to_owned(),
        ),
        (vec!["--help"], "unexpected argument --help".to_owned()),
        (
            vec![TICKET_ARG, "relative.json"],
            "the ticket path is not absolute: relative.json".to_owned(),
        ),
        (
            vec![TICKET_ARG, absolute.as_str(), "extra"],
            "unexpected argument extra".to_owned(),
        ),
    ] {
        let ran = run_bounded(Path::new(SERVER), &args(&given), &scratch, b"", LIMITS);
        let stderr = String::from_utf8(ran.stderr).unwrap_or_else(|error| panic!("{error}"));
        assert_eq!(ran.exit_code, Some(1), "{given:?}: {stderr}");
        assert!(ran.stdout.is_empty(), "{given:?}");
        assert_eq!(
            stderr,
            format!("Error: {cause}\nUsage: hbs_control_mcp --ticket <absolute path>\n"),
            "{given:?}"
        );
    }
    std::fs::remove_dir_all(&scratch).unwrap_or_else(|error| panic!("{error}"));
}

/// The ticket is read once and strictly (6.2): the hand ticket reads as its values; a missing
/// file, a folder, bytes that are not a ticket and a file longer than a ticket are refused
/// with their cause. Catches a reader that takes a ticket in another form, reads a folder or a
/// file of any length, or hides the cause.
#[test]
fn the_ticket_file_is_read_once_and_strictly() {
    let hand = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/s10/control/ticket.json");
    let read = load_ticket(&hand).unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(Some(read), Ticket::decode(TICKET).ok());
    let scratch = scratch_dir("ticket");
    let missing = load_ticket(&scratch.join("missing.json"));
    assert!(matches!(missing, Err(TicketError::Io(_))), "{missing:?}");
    let folder = load_ticket(&scratch);
    assert!(matches!(folder, Err(TicketError::Io(_))), "{folder:?}");
    let device = load_ticket(Path::new(r"\\.\NUL"));
    assert!(matches!(device, Err(TicketError::Io(_))), "{device:?}");
    let spaced = scratch.join("spaced.json");
    let mut bytes = TICKET.to_vec();
    bytes.insert(1, b' ');
    std::fs::write(&spaced, &bytes).unwrap_or_else(|error| panic!("{error}"));
    let spaced = load_ticket(&spaced);
    assert!(matches!(spaced, Err(TicketError::Form(_))), "{spaced:?}");
    let long = scratch.join("long.json");
    std::fs::write(&long, vec![b' '; 4097]).unwrap_or_else(|error| panic!("{error}"));
    let long = load_ticket(&long);
    assert!(
        matches!(&long, Err(TicketError::Form(text)) if text.contains("longer")),
        "{long:?}"
    );
    std::fs::remove_dir_all(&scratch).unwrap_or_else(|error| panic!("{error}"));
}

/// The premise of `too-long.operate`: its long result is a channel line within its bound, and
/// the same text escaped into the MCP line is over that bound. Catches a change of the long
/// result that would make the case test nothing.
#[test]
fn the_long_result_fits_the_channel_line_and_not_the_mcp_line() {
    let line = encode_outcome(&RequestId("op:2".to_owned()), &long_result())
        .unwrap_or_else(|error| panic!("{error}"));
    assert!(line.len() <= hbs_wire::operate::CHANNEL_LINE_BYTES);
    let escaped = serde_json::to_string(&line).unwrap_or_else(|error| panic!("{error}"));
    assert!(escaped.len() > hbs_wire::operate::MCP_LINE_BYTES);
}
