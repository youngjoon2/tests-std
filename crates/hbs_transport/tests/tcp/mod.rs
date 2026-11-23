//! Only 127.0.0.1 ephemeral listeners, under the bounded process supervisor. No COM opens.

use hbs_bench::TransportAddress;
use hbs_testkit::{Limits, Role, supervise};
use hbs_transport::{ChannelSettings, TransportErrorKind, open};
use std::io::{Read, Write};
use std::net::{Shutdown, TcpListener};
use std::time::{Duration, Instant};

fn supervised(name: &str) -> bool {
    supervise(
        name,
        Limits {
            case: Duration::from_secs(30),
            reap: Duration::from_secs(10),
        },
    ) == Role::Supervisor
}
fn deadline() -> Instant {
    Instant::now() + Duration::from_secs(10)
}
fn address(listener: &TcpListener) -> TransportAddress {
    let port = match listener.local_addr() {
        Ok(address) => address.port(),
        Err(error) => panic!("listener address: {error}"),
    };
    TransportAddress::Tcp {
        ip: [127, 0, 0, 1],
        port,
    }
}

#[test]
fn typed_tcp_round_trip_keeps_bytes_framing_and_partial_eof() {
    // Mutation: open ignores the typed endpoint, bytes change, a terminator overreads, or EOF erases a prefix.
    if supervised("tcp::typed_tcp_round_trip_keeps_bytes_framing_and_partial_eof") {
        return;
    }
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let mut channel = open(address(&listener), ChannelSettings::Tcp, deadline()).unwrap();
    let (mut peer, _) = listener.accept().unwrap();
    peer.set_read_timeout(Some(Duration::from_secs(10)))
        .unwrap();
    peer.set_write_timeout(Some(Duration::from_secs(10)))
        .unwrap();
    let mut buffer = [0; 12];
    assert_eq!(channel.read_available(&mut buffer, deadline()).unwrap(), 0);
    channel
        .write_all(&[0, 255, 13, 10, 42], deadline())
        .unwrap();
    let mut request = [0; 5];
    peer.read_exact(&mut request).unwrap();
    assert_eq!(request, [0, 255, 13, 10, 42]);
    peer.write_all(b"aabaTAIL").unwrap();
    assert_eq!(
        channel.read_until(&mut buffer, b"aba", deadline()).unwrap(),
        4
    );
    assert_eq!(&buffer[..4], b"aaba");
    channel.read_exact(&mut buffer[..4], deadline()).unwrap();
    assert_eq!(&buffer[..4], b"TAIL");
    assert_eq!(
        channel.control_lines(deadline()).unwrap_err().kind,
        TransportErrorKind::Unsupported
    );
    peer.write_all(b"xy").unwrap();
    peer.shutdown(Shutdown::Write).unwrap();
    let error = channel
        .read_exact(&mut buffer[..4], deadline())
        .unwrap_err();
    assert_eq!(
        (error.kind, error.transferred),
        (TransportErrorKind::Closed, 2)
    );
    assert_eq!(&buffer[..2], b"xy");
    assert_eq!(
        channel
            .read_available(&mut buffer, deadline())
            .unwrap_err()
            .kind,
        TransportErrorKind::Closed
    );
    channel.close().unwrap();
    channel.close().unwrap();
    assert_eq!(peer.read(&mut buffer).unwrap(), 0);
}

#[test]
fn no_response_peer_eof_and_connection_refusal_are_distinct_events() {
    // Mutation: no response becomes EOF, EOF becomes timeout, or refusal loses its OS cause.
    if supervised("tcp::no_response_peer_eof_and_connection_refusal_are_distinct_events") {
        return;
    }
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let endpoint = address(&listener);
    let mut channel = open(endpoint.clone(), ChannelSettings::Tcp, deadline()).unwrap();
    let (mut peer, _) = listener.accept().unwrap();
    let mut byte = [0; 1];
    let error = channel
        .read(&mut byte, Instant::now() + Duration::from_millis(30))
        .unwrap_err();
    assert_eq!(
        (error.kind, error.transferred),
        (TransportErrorKind::Timeout, 0)
    );
    // The still-open peer supplies a byte only after the timeout; the channel was not reconnected.
    peer.write_all(b"x").unwrap();
    channel.read_exact(&mut byte, deadline()).unwrap();
    assert_eq!(byte, [b'x']);
    drop(peer);
    assert_eq!(
        channel.read(&mut byte, deadline()).unwrap_err().kind,
        TransportErrorKind::Closed
    );
    drop(channel);
    drop(listener);
    let error = open(endpoint, ChannelSettings::Tcp, deadline())
        .err()
        .unwrap();
    assert!(
        matches!(error.kind, TransportErrorKind::AddressUnavailable { code: Some(_), ref detail } if !detail.is_empty())
    );
}

#[test]
fn tcp_deadline_and_size_rejections_do_not_consume_or_send_bytes() {
    // Mutation: validation runs after the IO, or closing/drop keeps the OS socket open.
    if supervised("tcp::tcp_deadline_and_size_rejections_do_not_consume_or_send_bytes") {
        return;
    }
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let mut channel = open(address(&listener), ChannelSettings::Tcp, deadline()).unwrap();
    let (mut peer, _) = listener.accept().unwrap();
    peer.set_read_timeout(Some(Duration::from_secs(10)))
        .unwrap();
    peer.write_all(b"keep").unwrap();
    let mut buffer = [0; 4];
    assert_eq!(
        channel.read(&mut buffer, Instant::now()).unwrap_err().kind,
        TransportErrorKind::Timeout
    );
    assert_eq!(buffer, [0; 4]);
    channel.read_exact(&mut buffer, deadline()).unwrap();
    assert_eq!(&buffer, b"keep");
    assert_eq!(
        channel.write_all(b"no", Instant::now()).unwrap_err().kind,
        TransportErrorKind::Timeout
    );
    assert!(matches!(
        channel
            .write_all(&vec![1; 65_537], deadline())
            .unwrap_err()
            .kind,
        TransportErrorKind::Limit { limit: 65_536 }
    ));
    channel.write_all(b"yes!", deadline()).unwrap();
    channel.purge(deadline()).unwrap();
    peer.read_exact(&mut buffer).unwrap();
    assert_eq!(&buffer, b"yes!");
    drop(channel);
    assert_eq!(peer.read(&mut buffer).unwrap(), 0);
}
