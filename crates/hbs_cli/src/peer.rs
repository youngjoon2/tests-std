//! A test peer selected inside this crate's unit-test executable, for the process tests of the
//! link that the replay peer of `hbs_testkit` cannot serve: it answers line by line and writes
//! no stderr. Here are a simulator that writes past the receive queue before it answers, one
//! that writes without pause and does not answer, one that writes past the receive queue on
//! stdout from its start and on stderr while the host waits for it to exit, and one that does
//! not exit. Like the test peer of `hbs_rpc`, it is a test of this executable that returns at
//! once unless it was launched with its mode: no target, feature or switch enters the crate.
//!
//! The peer is launched through the link ([`Link::launch`]): an empty environment, the worker's
//! case folder as its working folder, and libtest arguments that run only [`entry`], the mode
//! being the value of `--skip` (no test has that name). libtest's first lines on stdout are no
//! protocol messages; the host says them as lines it could not read.
//!
//! The process tests run under the bounded supervisor of `hbs_testkit` (TS-11) and are
//! triggered by events: a request, the end of the peer's input or of its output, its exit. The
//! one real-time limit is `sim_reply`, which the stall is about (TS-14).
//!
//! [`replay_peer`] finds the replay peer of `hbs_testkit` for the unit tests that need a
//! simulator answering from a script.

use std::ffi::OsString;
use std::io::{self, BufRead, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use hbs_rpc::Message;
use hbs_testkit::{Limits, Role, supervise};

use crate::link::Link;

/// Prefix of the argument that names the mode.
const MODE_PREFIX: &str = "hbs-cli peer ";

/// The libtest name of [`entry`].
const ENTRY: &str = "peer::entry";

/// Reads one request, writes past the receive queue on both pipes ([`burst`]), answers the
/// request with an empty result, and exits.
pub(crate) const FLOOD: &str = "flood";
/// From its start writes without pause on stdout and stderr, and answers nothing; at the end of
/// its input writes past the receive queue on both pipes before it exits.
pub(crate) const SILENT: &str = "silent";
/// At its start writes the stdout part of a [`burst`], past the receive queue; then reads its
/// input to the end without answering, writes the stderr part, also past the queue, and exits.
pub(crate) const BURST: &str = "burst";
const RAW_STDERR: &str = "raw-stderr";
/// Answers every request and does not exit at the end of its input.
pub(crate) const LINGER: &str = "linger";

/// The session the peer takes its wire lines from: the wire's member names are written only in
/// `hbs_wire` and in the transcripts (design 11, rule 5). It is the stage-2 re-issue `a_pass`
/// (package S2-C3 row j3): the stage-1 transcript is a retired reference from S2-N16b on (plan
/// W-5, `fixtures/README.md` addendum 5).
const PASS: &str = include_str!("../../../fixtures/s2/transcripts/a_pass.transcript");

/// The request of `pass` whose reply is the last line: its reply has an empty result.
const LAST_ID: &str = "\"rpc:38\"";

/// The message of the flood on stdout, a request the simulator sends on its own (the host
/// classifies a request of the adapter lossy and answers it `unsupported`, `hbs_cli.md` 21.3):
/// the first request line of `pass`.
pub(crate) fn message() -> &'static str {
    PASS.lines()
        .find_map(|line| line.strip_prefix("> "))
        .unwrap()
}

/// The reply with an empty result to the request whose id is `id` (its JSON text): the last
/// reply of `pass` with its id replaced.
fn empty_reply(id: &str) -> String {
    let last = PASS
        .lines()
        .rev()
        .find_map(|line| line.strip_prefix("< "))
        .unwrap();
    assert_eq!(last.matches(LAST_ID).count(), 1, "{last}");
    last.replace(LAST_ID, id)
}

/// The other line of the flood on stdout: no protocol message.
const NOT_A_MESSAGE: &str = "not a protocol line";
/// Bytes of the stderr flood: a byte no UTF-8 text holds, so the host's own lines never hold it.
pub(crate) const STDERR_BYTE: u8 = 0xFE;
/// The first bytes the burst peer writes on stderr: not UTF-8, a NUL, a CR.
pub(crate) const STDERR_MARK: &[u8] = b"peer stderr \x00\xff\r\n";
/// Lines of each kind, and chunks of 4096 stderr bytes, of a [`burst`]: far more than the
/// receive queue holds (`EVENT_CAPACITY` items) and than one batch of the host says.
pub(crate) const BURST_LINES: usize = 8 * hbs_rpc::EVENT_CAPACITY;
pub(crate) const BURST_CHUNKS: usize = 8 * hbs_rpc::EVENT_CAPACITY;

/// Limits of every supervised test of this crate's unit tests. Test constants: they only bound
/// a broken case.
pub(crate) const LIMITS: Limits = Limits {
    case: Duration::from_secs(120),
    reap: Duration::from_secs(30),
};

/// Put this first in a test that starts a process; `name` is the test's full libtest name.
/// True on the supervising side: the test returns at once.
pub(crate) fn supervised(name: &str) -> bool {
    crate::presentation::korean_transcript();
    supervise(name, LIMITS) == Role::Supervisor
}

/// The replay peer of `hbs_testkit` (`hbs_testkit.md` 6) as cargo built it: in the output
/// folder that holds the `deps` folder of this unit-test executable, where `hbs.exe` is. The
/// gate builds it first; a run of this crate's tests alone needs `hbs_testkit` built before.
pub(crate) fn replay_peer() -> PathBuf {
    let executable = std::env::current_exe().unwrap();
    let path = executable
        .parent()
        .and_then(Path::parent)
        .unwrap()
        .join("hbs-peer.exe");
    assert!(
        path.is_file(),
        "{} is missing: build the executable of hbs_testkit first",
        path.display()
    );
    path
}

/// Launches this executable as the peer in `mode` through the link, in the working folder.
pub(crate) fn launch(mode: &str, sim_reply: Duration) -> Link {
    let executable = std::env::current_exe().unwrap();
    let args = [
        "--exact",
        ENTRY,
        "--nocapture",
        "--quiet",
        "--skip",
        &format!("{MODE_PREFIX}{mode}"),
    ]
    .into_iter()
    .map(OsString::from)
    .collect();
    let cwd = std::env::current_dir().unwrap();
    match Link::launch(&executable, args, &cwd, sim_reply) {
        Ok(link) => link,
        Err(why) => panic!("the peer {mode} was not launched: {why:?}"),
    }
}

/// The peer. In a run of the tests it has no mode and returns at once.
#[test]
fn entry() {
    let Some(mode) =
        std::env::args().find_map(|argument| argument.strip_prefix(MODE_PREFIX).map(str::to_owned))
    else {
        return;
    };
    let answers = mode != SILENT && mode != BURST;
    if mode == RAW_STDERR {
        write_stderr(STDERR_MARK);
    }
    if mode == BURST {
        // Its stdout part first, before its input is read: the test takes events until it has
        // said one of these messages, and only then ends the input, which starts the stderr
        // part. So a message is queued before any stderr byte, whichever reader runs first.
        burst_stdout();
    }
    let stop = Arc::new(AtomicBool::new(false));
    let mut flooding = None;
    if mode == SILENT {
        // Only this byte precedes the first request, so queue pressure cannot drop readiness.
        write_stderr(&[STDERR_BYTE]);
    }
    let mut input = io::stdin().lock();
    let mut line = String::new();
    loop {
        line.clear();
        match input.read_line(&mut line) {
            Ok(0) | Err(_) => break,
            Ok(_) => {}
        }
        if mode == SILENT && flooding.is_none() {
            let stop = stop.clone();
            flooding = Some(std::thread::spawn(move || flood(&stop)));
        }
        if answers {
            let request = Message::parse(line.trim_end().as_bytes()).unwrap();
            if mode == FLOOD {
                burst();
            }
            write_line(&empty_reply(request.field("id").unwrap().get()));
            if mode == FLOOD {
                std::process::exit(0);
            }
        }
    }
    stop.store(true, Ordering::SeqCst);
    if let Some(flood) = flooding {
        flood.join().unwrap();
    }
    if mode == SILENT {
        burst();
    }
    if mode == BURST {
        burst_stderr();
    }
    if mode == LINGER {
        // The supervisor ends it with the worker's job.
        loop {
            std::thread::park();
        }
    }
    // No libtest lines after the peer's own.
    std::process::exit(0);
}

/// Writes past the receive queue on both pipes: [`BURST_LINES`] messages and as many lines that
/// are no messages on stdout, then [`BURST_CHUNKS`] chunks of [`STDERR_BYTE`] on stderr. When
/// the writes return, the readers of the pipes have taken all of it but what a pipe holds: far
/// more than the `EVENT_CAPACITY` items of the receive queue. So a host that takes no event
/// meanwhile has items of each kind dropped, however fast either side is.
fn burst() {
    burst_stdout();
    burst_stderr();
}

/// The stdout part of a [`burst`].
fn burst_stdout() {
    for _ in 0..BURST_LINES {
        write_line(message());
    }
    for _ in 0..BURST_LINES {
        write_line(NOT_A_MESSAGE);
    }
}

/// The stderr part of a [`burst`].
fn burst_stderr() {
    for _ in 0..BURST_CHUNKS {
        write_stderr(&[STDERR_BYTE; 4096]);
    }
}

/// Writes on stdout and stderr until `stop`, or until a pipe is gone.
fn flood(stop: &AtomicBool) {
    while !stop.load(Ordering::SeqCst) {
        let lines = {
            let mut out = io::stdout().lock();
            out.write_all(format!("{}\n{NOT_A_MESSAGE}\n", message()).as_bytes())
                .and_then(|()| out.flush())
        };
        let bytes = io::stderr().write_all(&[STDERR_BYTE; 64]);
        if lines.is_err() || bytes.is_err() {
            return;
        }
    }
}

/// One line on stdout, whole.
fn write_line(text: &str) {
    let mut out = io::stdout().lock();
    let _gone = out
        .write_all(format!("{text}\n").as_bytes())
        .and_then(|()| out.flush());
}

fn write_stderr(bytes: &[u8]) {
    let _gone = io::stderr().write_all(bytes);
}

#[cfg(test)]
mod tests {
    //! The link against a simulator that writes besides its replies (`hbs_cli.md` 5, 6.4, 7.4,
    //! 8.5). What these assert follows from events (a request, the end of the peer's output, its
    //! exit), not from one side being faster than the other (TS-14): each peer writes past the
    //! receive queue while the host takes none of its events, so items are dropped however fast
    //! either side is.
    //!
    //! - A simulator that writes past the receive queue before it answers. The error stream
    //!   takes its first bytes only once the peer's output has ended, so the host takes at most
    //!   one event before the overflow: the reply is taken after it, and every message and
    //!   stderr byte of the burst is said, counted past `LOG_LINES_MAX` lines, or counted as
    //!   dropped. The slips this catches: the simulator's requests taken as anything but lossy
    //!   (the overflow would end the connection before the reply), a reply that came and is not
    //!   taken, and an event of the burst neither said nor counted.
    //! - A simulator that writes without pause and does not answer: the wait ends at
    //!   `sim_reply`, and at the end of its input the peer writes past the queue while the host
    //!   waits for it to exit, so what was dropped is said. A limit not looked at while events
    //!   keep coming fails the case at the supervisor's limit only when every poll of the host
    //!   finds a request of the peer ready, which depends on the speeds: the peer writes its
    //!   requests among lines that are no messages and stderr. The `waiting` tests of `link`
    //!   catch it whatever the speeds, with a stream that always has the next stderr chunk,
    //!   stream message or request of the adapter ready (S2-C decisions 51, C10).
    //! - A simulator that writes past the receive queue on stdout from its start and on stderr
    //!   while the host waits for it to exit: its stderr as received, a line for a message, for
    //!   a line not read, for what was dropped of each, and every message of the burst said or
    //!   counted. The host takes events only until it said the first message, so a message is
    //!   queued before the stderr part starts (the end of the input starts it) whichever reader
    //!   thread runs first. The slips these catch: an event of any kind not said or said in
    //!   other words, stderr bytes changed, and a batch at the end too small to say what is
    //!   left of an exited simulator.

    use std::io::{self, Write};
    use std::time::Duration;

    use hbs_rpc::{Reaped, TerminationSignal, wait_until};

    use super::{
        BURST, BURST_CHUNKS, BURST_LINES, FLOOD, RAW_STDERR, SILENT, STDERR_BYTE, STDERR_MARK,
        launch, message, supervised,
    };
    use crate::link::Answer;

    /// The bytes the error stream works through for each write.
    const WORK: [u8; 16 * 1024] = [0; 16 * 1024];

    /// An error stream that digests a fixed block for every write before it keeps the bytes: it
    /// keeps what the host says of a peer that writes without pause small. Nothing asserts on
    /// its speed.
    struct Slow(Vec<u8>);

    impl Write for Slow {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            std::hint::black_box(hbs_files::digest(std::hint::black_box(&WORK)));
            self.0.extend_from_slice(bytes);
            Ok(bytes.len())
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    /// The lines of what the host said, without the stderr bytes of the flood (they come without
    /// line ends, so they stand in front of whatever the host says next), read as UTF-8 with
    /// replacement.
    fn lines(said: &[u8]) -> Vec<String> {
        let own: Vec<u8> = said
            .iter()
            .copied()
            .filter(|byte| *byte != STDERR_BYTE)
            .collect();
        String::from_utf8_lossy(&own)
            .lines()
            .map(str::to_owned)
            .collect()
    }

    /// An error stream whose first write waits for the end of the simulator's output (the
    /// connection's termination signal), up to `limit`: until that end the host takes at most
    /// the one event it is saying.
    struct Held {
        until: TerminationSignal,
        limit: Duration,
        waited: bool,
        said: Vec<u8>,
    }

    impl Write for Held {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            if !self.waited {
                self.waited = true;
                assert!(
                    wait_until(&mut self.until, self.limit).is_ok(),
                    "the peer's output did not end within {:?}",
                    self.limit
                );
            }
            self.said.extend_from_slice(bytes);
            Ok(bytes.len())
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    fn message_line() -> String {
        format!("hbs: 시뮬레이터가 보낸 알아듣지 못한 메시지: {}", message())
    }

    /// The number before `after` in `line`, which starts with `before`.
    fn count(line: &str, before: &str, after: &str) -> Option<u64> {
        line.strip_prefix(before)?.split_once(after)?.0.parse().ok()
    }

    /// What the host said of a simulator's output.
    struct Said {
        /// Its lines, without the stderr bytes of the peer.
        lines: Vec<String>,
        /// The lines of the burst's message.
        messages: u64,
        /// What the drop lines count: messages, lines not read, stderr bytes.
        dropped_messages: u64,
        dropped_faults: u64,
        dropped_stderr: u64,
        /// The stderr bytes of the peer passed on.
        stderr: u64,
    }

    fn said(bytes: &[u8]) -> Said {
        let lines = lines(bytes);
        let messages = lines.iter().filter(|line| **line == message_line()).count() as u64;
        let dropped: Vec<(u64, u64)> = lines
            .iter()
            .filter_map(|line| {
                let (messages, rest) = line
                    .strip_prefix("hbs: 시뮬레이터의 메시지 ")?
                    .split_once("개와 형식 위반 ")?;
                let faults = rest.strip_suffix("개를 버렸다")?;
                Some((messages.parse().ok()?, faults.parse().ok()?))
            })
            .collect();
        let dropped_stderr = lines
            .iter()
            .filter_map(|line| count(line, "hbs: 시뮬레이터의 stderr ", "바이트를 버렸다"))
            .sum();
        Said {
            messages,
            dropped_messages: dropped.iter().map(|(messages, _)| messages).sum(),
            dropped_faults: dropped.iter().map(|(_, faults)| faults).sum(),
            dropped_stderr,
            stderr: bytes.iter().filter(|byte| **byte == STDERR_BYTE).count() as u64,
            lines,
        }
    }

    #[test]
    fn a_reply_is_taken_after_the_simulator_wrote_past_the_receive_queue() {
        crate::presentation::korean_transcript();
        if supervised(
            "peer::tests::a_reply_is_taken_after_the_simulator_wrote_past_the_receive_queue",
        ) {
            return;
        }
        let sim_reply = Duration::from_secs(30);
        let mut link = launch(FLOOD, sim_reply);
        let mut err = Held {
            until: link.termination(),
            limit: sim_reply,
            waited: false,
            said: Vec::new(),
        };
        let started = link.shutdown();
        let Answer::Reply(reply) = link.wait_for(started, &mut err) else {
            panic!("no reply came after the overflow");
        };
        assert_eq!(reply.field("result").unwrap().get(), "{}");
        let ended = link.finish(sim_reply, &mut err);
        assert!(matches!(ended.reaped, Reaped::Exited(_)));
        // Items of each kind were dropped, and every message and stderr byte of the burst was
        // said, counted past the bound of the lines (`LOG_LINES_MAX`), or counted as dropped
        // (the peer writes no other message and no other stderr).
        let said = said(&err.said);
        assert!(said.dropped_messages > 0, "{:?}", said.lines);
        assert!(said.dropped_faults > 0, "{:?}", said.lines);
        assert!(said.dropped_stderr > 0, "{:?}", said.lines);
        assert_eq!(
            said.messages + ended.unsaid + said.dropped_messages,
            BURST_LINES as u64,
            "{:?}",
            said.lines
        );
        assert_eq!(
            said.stderr + said.dropped_stderr,
            (BURST_CHUNKS * 4096) as u64
        );
    }

    #[test]
    fn without_a_reply_a_simulator_that_writes_without_pause_is_given_up_at_the_limit() {
        crate::presentation::korean_transcript();
        if supervised(
            "peer::tests::without_a_reply_a_simulator_that_writes_without_pause_is_given_up_at_the_limit",
        ) {
            return;
        }
        let mut link = launch(SILENT, Duration::from_secs(30));
        let mut err = Slow(Vec::new());
        let mut end = link.termination();
        let mut ready = std::future::poll_fn(|cx| {
            let event = link.poll_idle(&mut err, &mut end, cx);
            if err.0.contains(&STDERR_BYTE) {
                return std::task::Poll::Ready(());
            }
            assert!(
                event.is_pending(),
                "unexpected event before the peer's first stderr"
            );
            std::task::Poll::Pending
        });
        wait_until(&mut ready, Duration::from_secs(30)).expect("peer startup");
        link.limit_replies(Duration::from_millis(500));
        assert!(
            err.0.contains(&STDERR_BYTE),
            "first stderr before the timed request"
        );
        let started = link.shutdown();
        assert!(matches!(link.wait_for(started, &mut err), Answer::Elapsed));
        assert!(link.stalled());
        // The end of its input ends the peer, after its burst: the host closes it and waits,
        // taking no event meanwhile.
        assert!(matches!(
            link.finish(Duration::from_secs(30), &mut err).reaped,
            Reaped::Exited(_)
        ));
        let said = said(&err.0);
        assert!(said.stderr > 0, "{:?}", said.lines);
        assert!(said.dropped_messages > 0, "{:?}", said.lines);
        assert!(said.dropped_faults > 0, "{:?}", said.lines);
        assert!(said.dropped_stderr > 0, "{:?}", said.lines);
    }

    #[test]
    fn what_a_simulator_writes_besides_its_replies_is_on_the_error_stream() {
        crate::presentation::korean_transcript();
        if supervised(
            "peer::tests::what_a_simulator_writes_besides_its_replies_is_on_the_error_stream",
        ) {
            return;
        }
        let mut link = launch(BURST, Duration::from_secs(30));
        let mut err = Vec::new();
        // The host takes events until it said one message of the stdout part, which the peer
        // writes from its start: the event, not one reader thread outrunning the other, puts a
        // message in the queue before any stderr byte. Before, both parts came after the end of
        // the input and a loaded machine let the stderr reader fill the queue first: every
        // message was dropped and none said (package LOAD-5). The stdout lines in front of it
        // (libtest's, not messages) were said before it.
        let mut end = link.termination();
        let mut first = std::future::poll_fn(|cx| {
            let event = link.poll_idle(&mut err, &mut end, cx);
            assert!(
                event.is_pending(),
                "unexpected event before the first message"
            );
            if lines(&err).contains(&message_line()) {
                std::task::Poll::Ready(())
            } else {
                std::task::Poll::Pending
            }
        });
        wait_until(&mut first, Duration::from_secs(30)).expect("the first message of the burst");
        assert!(
            lines(&err)
                .iter()
                .any(|line| line.starts_with("hbs: 시뮬레이터의 줄을 읽지 못했다: ")),
            "{err:?}"
        );
        // From here the host takes no event until the end: the rest of the stdout part and the
        // stderr part, which the end of the input starts, come while it waits for the exit.
        let ended = link.finish(Duration::from_secs(30), &mut err);
        assert!(matches!(ended.reaped, Reaped::Exited(_)));
        let said = said(&err);
        // With the eight-slot reserve, all burst stderr may be dropped behind earlier
        // lossy messages. The sum below, rather than a scheduling outcome, is the contract.
        assert!(said.messages > 0, "{:?}", said.lines);
        assert!(
            said.lines
                .iter()
                .any(|line| line.starts_with("hbs: 시뮬레이터의 줄을 읽지 못했다: ")),
            "{:?}",
            said.lines
        );
        // Every message of the burst was said, counted past the bound of the lines, or counted
        // as dropped.
        assert!(said.dropped_faults > 0, "{:?}", said.lines);
        assert_eq!(
            said.messages + ended.unsaid + said.dropped_messages,
            BURST_LINES as u64,
            "{:?}",
            said.lines
        );
        // Every stderr byte of the burst was passed on or counted as dropped.
        assert!(said.dropped_stderr > 0, "{:?}", said.lines);
        assert_eq!(
            said.stderr + said.dropped_stderr,
            (BURST_CHUNKS * 4096) as u64
        );
    }

    #[test]
    fn raw_stderr_without_overflow_is_forwarded_byte_for_byte() {
        crate::presentation::korean_transcript();
        if supervised("peer::tests::raw_stderr_without_overflow_is_forwarded_byte_for_byte") {
            return;
        }
        let link = launch(RAW_STDERR, Duration::from_secs(30));
        let mut err = Vec::new();
        assert!(matches!(
            link.finish(Duration::from_secs(30), &mut err).reaped,
            Reaped::Exited(_)
        ));
        assert!(
            err.windows(STDERR_MARK.len())
                .any(|window| window == STDERR_MARK),
            "{err:?}"
        );
        assert_eq!(said(&err).dropped_stderr, 0);
    }
}
