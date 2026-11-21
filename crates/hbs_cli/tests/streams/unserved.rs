//! The `device.event` messages that come while the engine does not run (`hbs_cli.md` 21.9 item
//! 5; S2-C decisions 51, C7): `s1_boot` through `hbs.exe` against the replay peer, which sends a
//! message of a subscription no table holds under the greeting (before the engine starts, when
//! there is no subscription yet) and a message that does not read under the first
//! `device.close` (after the engine completed). Neither goes to an engine or into the record:
//! the record and the exit code are the reference's, the peer received the transcript's lines
//! (no credit for either message), and after the end of the session one line counts them by the
//! check they failed.
//!
//! The slips these catch: such a message dropped without a word, counted under another check,
//! counted at once instead of at the end, handed to the engine (the record would differ) or given
//! a credit (the journal would hold it).

use super::{S1_BOOT, S1_BOOT_RUN, assert_reference, journal, run_reference, sent};
use crate::support::{Simulator, supervised};

/// `line` with `from` replaced by `to` once. The member names are `hbs_wire`'s (design 11 rule
/// 5): only values change.
fn changed(line: &str, from: &str, to: &str) -> String {
    assert_eq!(line.matches(from).count(), 1, "{from} in {line}");
    line.replacen(from, to, 1)
}

/// The script of `s1_boot` with `message` after the request line that holds `under`, before
/// its reply.
fn with_message_under(script: &str, under: &str, message: &str) -> String {
    let mut placed = false;
    let mut lines = Vec::new();
    for line in script.lines() {
        lines.push(format!("{line}\n"));
        if line.starts_with("> ") && line.contains(under) {
            lines.push(format!("< {message}\n"));
            placed = true;
        }
    }
    assert!(placed, "no request {under}");
    lines.concat()
}

#[test]
fn messages_no_engine_takes_that_fail_a_check_are_counted_at_the_end() {
    if supervised(
        "streams::unserved::messages_no_engine_takes_that_fail_a_check_are_counted_at_the_end",
    ) {
        return;
    }
    let banner = S1_BOOT
        .lines()
        .find_map(|line| {
            line.strip_prefix("< ")
                .filter(|line| line.contains("BOOT OK"))
        })
        .unwrap();
    // Under `initialize` (`rpc:1`), a message of `u9`; under the close of `main` (`rpc:33`), one
    // whose subscription is a number, not a text: it does not read.
    let unknown = changed(banner, "\"u1\"", "\"u9\"");
    let unread = changed(banner, "\"u1\"", "1");
    let script = with_message_under(S1_BOOT, "\"rpc:1\"", &unknown);
    let script = with_message_under(&script, "\"rpc:33\"", &unread);
    let ran = run_reference(&S1_BOOT_RUN, Simulator::Peer(&script), &|_| {});
    assert_reference(
        &S1_BOOT_RUN,
        &ran,
        &["hbs: 엔진이 돌지 않는 동안 받은 device.event를 버렸다: 읽히지 않는 메시지 1개, 모르는 구독의 메시지 1개"
            .to_owned()],
    );
    assert_eq!(journal(&ran.install), sent(&script));
}
