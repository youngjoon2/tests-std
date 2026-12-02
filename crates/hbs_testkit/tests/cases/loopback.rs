use super::support::{LIMITS, panic_message};
use hbs_testkit::{Exchange, Role, loopback_peer, scratch_dir, supervise};
use std::{
    fs,
    io::{Read, Write},
    net::{Ipv4Addr, TcpStream},
    path::Path,
    time::Duration,
};

#[test]
fn a_loopback_outside_a_worker_never_creates_a_journal() {
    let message = panic_message(|| {
        loopback_peer(vec![], Path::new("not-created.journal"), Duration::ZERO);
    });
    assert!(message.contains("outside a supervised worker"));
}

#[test]
fn raw_exchanges_use_cumulative_counts_and_journal_every_received_byte() {
    if supervise(
        "cases::loopback::raw_exchanges_use_cumulative_counts_and_journal_every_received_byte",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    for split in [false, true] {
        let folder = scratch_dir("loopback");
        let journal = folder.join("bytes.journal");
        let peer = loopback_peer(
            vec![
                Exchange {
                    receive: 0,
                    reply: b"ready\0".to_vec(),
                },
                Exchange {
                    receive: 3,
                    reply: b"\xfffirst".to_vec(),
                },
                Exchange {
                    receive: 0,
                    reply: b"\r\nsecond".to_vec(),
                },
                Exchange {
                    receive: 2,
                    reply: b"last".to_vec(),
                },
            ],
            &journal,
            Duration::from_secs(60),
        );
        let port = peer.port();
        assert_eq!(
            fs::read(&journal).unwrap(),
            format!("# port {port}\n").as_bytes()
        );
        let mut client = TcpStream::connect((Ipv4Addr::LOCALHOST, port)).unwrap();
        client
            .set_read_timeout(Some(Duration::from_secs(30)))
            .unwrap();
        let mut hello = [0; 6];
        client.read_exact(&mut hello).unwrap();
        assert_eq!(&hello, b"ready\0");
        // The first reply proves accept completed and the listener was closed.
        assert!(TcpStream::connect((Ipv4Addr::LOCALHOST, port)).is_err());
        let bytes = b"abcde\0\xffafter the script";
        if split {
            for byte in &bytes[..3] {
                client.write_all(&[*byte]).unwrap();
            }
        } else {
            client.write_all(&bytes[..3]).unwrap();
        }
        let mut replies = [0; 14];
        client.read_exact(&mut replies).unwrap();
        assert_eq!(&replies, b"\xfffirst\r\nsecond");
        // Exactly three input bytes released the first two exchanges, before any later
        // input. The next exchange needs two additional bytes, not another whole request.
        if split {
            for byte in &bytes[3..] {
                client.write_all(&[*byte]).unwrap();
            }
        } else {
            client.write_all(&bytes[3..]).unwrap();
        }
        let mut last = [0; 4];
        client.read_exact(&mut last).unwrap();
        assert_eq!(&last, b"last");
        drop(client);
        peer.finish();
        assert_eq!(
            fs::read(&journal).unwrap(),
            [format!("# port {port}\n").as_bytes(), bytes].concat()
        );
        fs::remove_dir_all(folder).unwrap();
    }
}

#[test]
fn closing_early_discards_unsatisfied_exchanges_and_existing_journals_are_untouched() {
    if supervise(
        "cases::loopback::closing_early_discards_unsatisfied_exchanges_and_existing_journals_are_untouched",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    let folder = scratch_dir("loopback-close");
    let journal = folder.join("bytes.journal");
    let peer = loopback_peer(
        vec![Exchange {
            receive: 20,
            reply: b"must not arrive".to_vec(),
        }],
        &journal,
        Duration::from_secs(60),
    );
    let port = peer.port();
    let mut client = TcpStream::connect((Ipv4Addr::LOCALHOST, port)).unwrap();
    client.write_all(b"short").unwrap();
    client.shutdown(std::net::Shutdown::Write).unwrap();
    let mut reply = Vec::new();
    client.read_to_end(&mut reply).unwrap();
    assert!(reply.is_empty());
    peer.finish();
    let saved = fs::read(&journal).unwrap();
    assert_eq!(saved, format!("# port {port}\nshort").as_bytes());
    let message = panic_message(|| {
        loopback_peer(vec![], &journal, Duration::from_secs(60));
    });
    assert!(message.contains("creating journal"));
    assert_eq!(fs::read(&journal).unwrap(), saved);
    fs::remove_dir_all(folder).unwrap();
}

#[test]
fn finish_reports_the_original_deadline_and_the_observed_progress() {
    if supervise(
        "cases::loopback::finish_reports_the_original_deadline_and_the_observed_progress",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    let folder = scratch_dir("loopback-limit");
    let journal = folder.join("bytes.journal");
    let peer = loopback_peer(vec![], &journal, Duration::ZERO);
    let port = peer.port();
    let message = panic_message(|| peer.finish());
    assert!(message.starts_with(&format!("loopback peer on 127.0.0.1:{port}:")));
    assert!(
        message.contains("accepting a connection")
            && message.contains("received bytes: 0")
            && message.contains("written exchanges: 0")
    );
    // The worker owns the listener thread. End its connection before removing its journal.
    let mut client = TcpStream::connect((Ipv4Addr::LOCALHOST, port)).unwrap();
    client.shutdown(std::net::Shutdown::Write).unwrap();
    assert_eq!(client.read(&mut [0]).unwrap(), 0);
    fs::remove_dir_all(folder).unwrap();
}

#[test]
fn only_a_declared_and_reached_exchange_releases_its_exact_reply() {
    if supervise(
        "cases::loopback::only_a_declared_and_reached_exchange_releases_its_exact_reply",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    let folder = scratch_dir("reply-boundaries");
    for unsolicited in [true, false] {
        let journal = folder.join(format!("{unsolicited}.bytes"));
        let peer = loopback_peer(
            vec![
                Exchange {
                    receive: 2,
                    reply: b"a".to_vec(),
                },
                Exchange {
                    receive: 0,
                    reply: b"b".to_vec(),
                },
            ],
            &journal,
            LIMITS.case,
        );
        assert!(panic_message(|| peer.hold_reply(1)).contains("declared receive boundary"));
        assert!(panic_message(|| peer.hold_exchange(2)).contains("no such loopback exchange"));
        if unsolicited {
            peer.hold_exchange(1);
        } else {
            peer.hold_reply(2);
        }
        assert!(panic_message(|| peer.release_reply()).contains("no connected reply barrier"));
        let port = peer.port();
        let mut client = TcpStream::connect((Ipv4Addr::LOCALHOST, port)).unwrap();
        client.set_read_timeout(Some(LIMITS.case)).unwrap();
        client.write_all(b"xy").unwrap();
        peer.wait_received(2);
        assert_eq!(
            fs::read(&journal).unwrap(),
            format!("# port {port}\nxy").as_bytes()
        );
        let mut byte = [0];
        if unsolicited {
            client.read_exact(&mut byte).unwrap();
            assert_eq!(&byte, b"a");
        }
        client.set_nonblocking(true).unwrap();
        assert_eq!(
            client.read(&mut byte).unwrap_err().kind(),
            std::io::ErrorKind::WouldBlock
        );
        client.set_nonblocking(false).unwrap();
        peer.release_reply();
        client.shutdown(std::net::Shutdown::Write).unwrap();
        let mut rest = Vec::new();
        client.read_to_end(&mut rest).unwrap();
        assert_eq!(rest, if unsolicited { b"b".as_slice() } else { b"ab" });
        peer.finish();
    }
}
/// `close_later_connections` (package LOAD-2): the first connection is served as before and
/// alone fills the journal; each later one is accepted, counted and meets the end of its stream
/// at once; without the call a later connection is refused. The call after the connection is a
/// failure. Catches a listener closed anyway (the later connect is refused), a later connection
/// left open (its read waits for the case limit), one not counted, and a listener kept without
/// the call (the later connect is accepted).
#[test]
fn later_connections_end_at_once_and_are_counted_only_when_asked() {
    if supervise(
        "cases::loopback::later_connections_end_at_once_and_are_counted_only_when_asked",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    let folder = scratch_dir("loopback-later");
    for close_later in [true, false] {
        let journal = folder.join(format!("{close_later}.bytes"));
        let peer = loopback_peer(
            vec![Exchange {
                receive: 2,
                reply: b"ok".to_vec(),
            }],
            &journal,
            LIMITS.case,
        );
        if close_later {
            peer.close_later_connections();
        }
        let port = peer.port();
        let mut client = TcpStream::connect((Ipv4Addr::LOCALHOST, port)).unwrap();
        client.set_read_timeout(Some(LIMITS.case)).unwrap();
        client.write_all(b"hi").unwrap();
        let mut reply = [0; 2];
        // The reply proves the first connection was accepted.
        client.read_exact(&mut reply).unwrap();
        assert_eq!(&reply, b"ok");
        assert!(panic_message(|| peer.close_later_connections()).contains("before the connection"));
        if close_later {
            for count in 1..=2 {
                let mut later = TcpStream::connect((Ipv4Addr::LOCALHOST, port)).unwrap();
                later.set_read_timeout(Some(LIMITS.case)).unwrap();
                assert_eq!(later.read(&mut [0]).unwrap(), 0);
                assert_eq!(peer.later_connections(), count);
            }
        } else {
            assert!(TcpStream::connect((Ipv4Addr::LOCALHOST, port)).is_err());
            assert_eq!(peer.later_connections(), 0);
        }
        drop(client);
        peer.finish();
        assert_eq!(
            fs::read(&journal).unwrap(),
            format!("# port {port}\nhi").as_bytes()
        );
    }
    fs::remove_dir_all(folder).unwrap();
}

/// `hold_later_connections` (package ENG-LATE): the first connection is served as before and
/// alone fills the journal; each later one is accepted and counted (`wait_later_connections`
/// returns on that event) and then held: open, unread and unanswered, so a read on it has nothing
/// and no end, until the peer stops, which ends it. Choosing it after the connection, or beside
/// `close_later_connections`, is a failure. Catches a held connection closed at once (its read
/// sees the end before the peer stops), one never closed (its read waits for the case limit), one
/// whose bytes reach the journal, and a later connection not counted.
#[test]
fn later_connections_are_held_open_and_unread_until_the_peer_stops() {
    if supervise(
        "cases::loopback::later_connections_are_held_open_and_unread_until_the_peer_stops",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    let folder = scratch_dir("loopback-held");
    let journal = folder.join("held.bytes");
    let peer = loopback_peer(
        vec![Exchange {
            receive: 2,
            reply: b"ok".to_vec(),
        }],
        &journal,
        LIMITS.case,
    );
    peer.hold_later_connections();
    peer.hold_later_connections();
    assert!(
        panic_message(|| peer.close_later_connections()).contains("another treatment"),
        "close beside hold"
    );
    let port = peer.port();
    let mut client = TcpStream::connect((Ipv4Addr::LOCALHOST, port)).unwrap();
    client.set_read_timeout(Some(LIMITS.case)).unwrap();
    client.write_all(b"hi").unwrap();
    let mut reply = [0; 2];
    client.read_exact(&mut reply).unwrap();
    assert_eq!(&reply, b"ok");
    assert!(panic_message(|| peer.hold_later_connections()).contains("before the connection"));
    let mut later = TcpStream::connect((Ipv4Addr::LOCALHOST, port)).unwrap();
    later.write_all(b"ID?\n").unwrap();
    peer.wait_later_connections(1);
    assert_eq!(peer.later_connections(), 1);
    later.set_nonblocking(true).unwrap();
    assert_eq!(
        later.read(&mut [0]).unwrap_err().kind(),
        std::io::ErrorKind::WouldBlock,
        "a held connection has neither an answer nor an end"
    );
    later.set_nonblocking(false).unwrap();
    later.set_read_timeout(Some(LIMITS.case)).unwrap();
    drop(client);
    peer.finish();
    // A socket closed with unread bytes resets its connection; either way it ended.
    match later.read(&mut [0]) {
        Ok(0) => {}
        Err(error)
            if matches!(
                error.kind(),
                std::io::ErrorKind::ConnectionReset | std::io::ErrorKind::ConnectionAborted
            ) => {}
        other => panic!("the peer's stop must end the held connection: {other:?}"),
    }
    assert_eq!(
        fs::read(&journal).unwrap(),
        format!("# port {port}\nhi").as_bytes()
    );
    fs::remove_dir_all(folder).unwrap();
}

#[test]
fn line_scripts_check_complete_commands_bound_length_and_journal_asides() {
    if supervise(
        "cases::loopback::line_scripts_check_complete_commands_bound_length_and_journal_asides",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    let folder = scratch_dir("line-scripts");
    for kind in ["complete", "mismatch", "too_long"] {
        let journal = folder.join(kind);
        let peer = hbs_testkit::loopback_lines(
            vec![("get\n", "value\n")],
            "kick\n",
            &journal,
            LIMITS.case,
        );
        let port = peer.port();
        let mut client = TcpStream::connect((Ipv4Addr::LOCALHOST, port)).unwrap();
        client.set_read_timeout(Some(LIMITS.case)).unwrap();
        if kind == "complete" {
            client.write_all(b"kick\nge").unwrap();
            peer.wait_received(7);
            client.write_all(b"t\nkick\n").unwrap();
            client.shutdown(std::net::Shutdown::Write).unwrap();
            let mut bytes = Vec::new();
            client.read_to_end(&mut bytes).unwrap();
            assert_eq!(bytes, b"value\n");
            peer.finish();
            assert_eq!(
                fs::read(journal).unwrap(),
                format!("# port {port}\nkick\nget\nkick\n").as_bytes()
            );
        } else {
            let bytes = if kind == "mismatch" {
                b"get?\n".to_vec()
            } else {
                vec![b'x'; 65537]
            };
            client.write_all(&bytes).unwrap();
            let error = panic_message(|| peer.finish());
            assert!(
                error.contains(if kind == "mismatch" {
                    "received [103, 101, 116, 63, 10]"
                } else {
                    "exceeds 64 KiB"
                }),
                "{error}"
            );
        }
    }
}
