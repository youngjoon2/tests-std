//! A test peer selected inside this crate's unit-test executable, for the process tests of the
//! link that the replay peer of `hbs_testkit` cannot serve: it answers line by line and writes
//! no stderr. Here are a simulator that writes without pause while it answers or while it does
//! not, one that writes past the receive queue while the host waits for it to exit, and one
//! that does not exit. Like the test peer of `hbs_rpc`, it is a test of this executable that
//! returns at once unless it was launched with its mode: no target, feature or switch enters
//! the crate.
//!
//! The peer is launched through the link ([`Link::launch`]): an empty environment, the worker's
//! case folder as its working folder, and libtest arguments that run only [`entry`], the mode
//! being the value of `--skip` (no test has that name). libtest's first lines on stdout are no
//! protocol messages; the host says them as lines it could not read.
//!
//! The process tests run under the bounded supervisor of `hbs_testkit` (TS-11) and are
//! triggered by events: a request, the end of the peer's input, its exit. The one real-time
//! limit is `sim_reply`, which the stall is about (TS-14).

use std::ffi::OsString;
use std::io::{self, BufRead, Write};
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

/// From its start, writes without pause on stdout and stderr, and answers every request with
/// an empty result.
pub(crate) const FLOOD: &str = "flood";
/// As [`FLOOD`], and answers nothing.
pub(crate) const SILENT: &str = "silent";
/// Writes [`STDERR_MARK`] on stderr at its start, answers every request, and at the end of its
/// input writes past the receive queue on both pipes before it exits.
pub(crate) const BURST: &str = "burst";
/// Answers every request and does not exit at the end of its input.
pub(crate) const LINGER: &str = "linger";

/// The session the peer takes its wire lines from: the wire's member names are written only in
/// `hbs_wire` and in the transcripts (design 11, rule 5).
const PASS: &str = include_str!("../../../fixtures/s1/transcripts/pass.transcript");

/// The request of `pass` whose reply is the last line: its reply has an empty result.
const LAST_ID: &str = "\"rpc:38\"";

/// The message of the flood on stdout, a request the simulator sends on its own (the host
/// classifies every message lossy): the first request line of `pass`.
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
/// Lines of each kind, and chunks of 4096 stderr bytes, the burst peer writes at the end of its
/// input: far more than the receive queue holds (`EVENT_CAPACITY` items) and than one batch of
/// the host says.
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
    supervise(name, LIMITS) == Role::Supervisor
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
    let answers = mode != SILENT;
    if mode == BURST {
        write_stderr(STDERR_MARK);
    }
    let stop = Arc::new(AtomicBool::new(false));
    let flood = (mode == FLOOD || mode == SILENT).then(|| {
        let stop = stop.clone();
        std::thread::spawn(move || flood(&stop))
    });
    let mut input = io::stdin().lock();
    let mut line = String::new();
    loop {
        line.clear();
        match input.read_line(&mut line) {
            Ok(0) | Err(_) => break,
            Ok(_) => {}
        }
        if answers {
            let request = Message::parse(line.trim_end().as_bytes()).unwrap();
            write_line(&empty_reply(request.field("id").unwrap().get()));
        }
    }
    stop.store(true, Ordering::SeqCst);
    if let Some(flood) = flood {
        flood.join().unwrap();
    }
    if mode == BURST {
        for _ in 0..BURST_LINES {
            write_line(message());
        }
        for _ in 0..BURST_LINES {
            write_line(NOT_A_MESSAGE);
        }
        for _ in 0..BURST_CHUNKS {
            write_stderr(&[STDERR_BYTE; 4096]);
        }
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
    //! 8.5).
    //!
    //! - A simulator that writes without pause, faster than the host's error stream takes it
    //!   (a console can be that slow): the reply that came is taken, and without one the wait
    //!   ends at `sim_reply`. The slips these catch: events said until the queue runs dry before
    //!   the reply or the limit is looked at (the queue never runs dry here, so the wait would
    //!   not end and the supervisor fails the case), and the simulator's messages taken as
    //!   anything but lossy (the flood would end the connection).
    //! - A simulator that writes past the receive queue while the host waits for it to exit:
    //!   its stderr as received, a line for a message, for a line not read, for what was
    //!   dropped of each, and every message of the burst said or counted. The slips these catch: an
    //!   event of any kind not said or said in other words, stderr bytes changed, and a batch at
    //!   the end too small to say what is left of an exited simulator.

    use std::io::{self, Write};
    use std::time::Duration;

    use hbs_rpc::Reaped;

    use super::{
        BURST, BURST_CHUNKS, BURST_LINES, FLOOD, SILENT, STDERR_BYTE, STDERR_MARK, launch, message,
        supervised,
    };
    use crate::link::Answer;

    /// The bytes the host must work through for each write: enough that the simulator writes
    /// far faster than the host says its events.
    const WORK: [u8; 16 * 1024] = [0; 16 * 1024];

    /// An error stream much slower than the simulator's output: every write digests a fixed
    /// block before it keeps the bytes.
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

    fn message_line() -> String {
        format!("hbs: 시뮬레이터가 보낸 알아듣지 못한 메시지: {}", message())
    }

    #[test]
    fn a_reply_comes_through_a_simulator_that_writes_without_pause() {
        if supervised("peer::tests::a_reply_comes_through_a_simulator_that_writes_without_pause") {
            return;
        }
        let sim_reply = Duration::from_secs(30);
        let mut link = launch(FLOOD, sim_reply);
        let mut err = Slow(Vec::new());
        let Answer::Reply(reply) = link.shutdown(&mut err) else {
            panic!("no reply came through the flood");
        };
        assert_eq!(reply.field("result").unwrap().get(), "{}");
        assert!(matches!(
            link.finish(sim_reply, &mut err),
            Reaped::Exited(_)
        ));
        assert_flooded(&err.0);
    }

    #[test]
    fn without_a_reply_a_simulator_that_writes_without_pause_is_given_up_at_the_limit() {
        if supervised(
            "peer::tests::without_a_reply_a_simulator_that_writes_without_pause_is_given_up_at_the_limit",
        ) {
            return;
        }
        let mut link = launch(SILENT, Duration::from_millis(500));
        let mut err = Slow(Vec::new());
        assert!(matches!(link.shutdown(&mut err), Answer::Elapsed));
        assert!(link.stalled());
        // The end of its input ends the peer: the host closes it and waits.
        assert!(matches!(
            link.finish(Duration::from_secs(30), &mut err),
            Reaped::Exited(_)
        ));
        assert_flooded(&err.0);
    }

    /// The flood was said, and it came faster than the host said it: some of it was dropped.
    /// (Its stderr keeps the receive queue above the room lossy messages need, so the
    /// messages are all dropped; `what_a_simulator_writes_besides_its_replies_...` holds
    /// their lines.)
    fn assert_flooded(said: &[u8]) {
        assert!(said.contains(&STDERR_BYTE));
        let lines = lines(said);
        assert!(
            lines
                .iter()
                .any(|line| line.starts_with("hbs: 시뮬레이터의 stderr ")),
            "the host kept up with the flood: {lines:?}"
        );
    }

    /// The number before `after` in `line`, which starts with `before`.
    fn count(line: &str, before: &str, after: &str) -> Option<u64> {
        line.strip_prefix(before)?.split_once(after)?.0.parse().ok()
    }

    #[test]
    fn what_a_simulator_writes_besides_its_replies_is_on_the_error_stream() {
        if supervised(
            "peer::tests::what_a_simulator_writes_besides_its_replies_is_on_the_error_stream",
        ) {
            return;
        }
        let link = launch(BURST, Duration::from_secs(30));
        // The host says nothing until the end: the burst comes while it waits for the exit.
        let mut err = Vec::new();
        assert!(matches!(
            link.finish(Duration::from_secs(30), &mut err),
            Reaped::Exited(_)
        ));
        // The stderr bytes as received, in one piece: not UTF-8, a NUL and a CR included.
        assert!(
            err.windows(STDERR_MARK.len())
                .any(|window| window == STDERR_MARK),
            "{err:?}"
        );
        assert!(err.contains(&STDERR_BYTE));
        let said = lines(&err);
        let messages = said.iter().filter(|line| **line == message_line()).count() as u64;
        assert!(messages > 0, "{said:?}");
        assert!(
            said.iter()
                .any(|line| line.starts_with("hbs: 시뮬레이터의 줄을 읽지 못했다: ")),
            "{said:?}"
        );
        // Every message of the burst was said or counted as dropped.
        let dropped: Vec<(u64, u64)> = said
            .iter()
            .filter_map(|line| {
                let (messages, rest) = line
                    .strip_prefix("hbs: 시뮬레이터의 메시지 ")?
                    .split_once("개와 형식 위반 ")?;
                let faults = rest.strip_suffix("개를 버렸다")?;
                Some((messages.parse().ok()?, faults.parse().ok()?))
            })
            .collect();
        let dropped_messages: u64 = dropped.iter().map(|(messages, _)| messages).sum();
        let dropped_faults: u64 = dropped.iter().map(|(_, faults)| faults).sum();
        assert!(dropped_faults > 0, "{said:?}");
        assert_eq!(messages + dropped_messages, BURST_LINES as u64, "{said:?}");
        // Every stderr byte of the burst was passed on or counted as dropped.
        let stderr_dropped: u64 = said
            .iter()
            .filter_map(|line| count(line, "hbs: 시뮬레이터의 stderr ", "바이트를 버렸다"))
            .sum();
        assert!(stderr_dropped > 0, "{said:?}");
        let passed = err.iter().filter(|byte| **byte == STDERR_BYTE).count() as u64;
        assert_eq!(passed + stderr_dropped, (BURST_CHUNKS * 4096) as u64);
    }
}
