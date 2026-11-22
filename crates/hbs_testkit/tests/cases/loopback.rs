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
