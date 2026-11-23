use super::*;
use std::collections::VecDeque;

struct Writes {
    deadline: Instant,
    replies: VecDeque<Result<usize, TransportError>>,
    received: Vec<Vec<u8>>,
}

impl Device for Writes {
    fn write(&mut self, bytes: &[u8], deadline: Instant) -> Result<usize, TransportError> {
        assert_eq!(deadline, self.deadline);
        self.received.push(bytes.to_vec());
        match self.replies.pop_front() {
            Some(reply) => reply,
            None => panic!("unexpected extra write"),
        }
    }
    fn read(&mut self, _: &mut [u8], _: Instant, _: bool) -> Result<usize, TransportError> {
        panic!("unexpected read")
    }
    fn purge(&mut self, _: Instant) -> Result<(), TransportError> {
        panic!("unexpected purge")
    }
    fn control_lines(&mut self, _: Instant) -> Result<ControlLines, TransportError> {
        panic!("unexpected status read")
    }
}

#[test]
fn partial_writes_continue_only_the_suffix_and_keep_failure_progress_without_retry() {
    // Mutation: resend a prefix, replace the absolute deadline, retry a failed OS call, or lose its progress.
    let deadline = Instant::now() + Duration::from_secs(10);
    let failure = TransportError::new(
        TransportErrorKind::Io {
            code: Some(5),
            detail: "denied".into(),
        },
        "write",
    )
    .after(1);
    let mut channel = SystemChannel {
        device: Some(Writes {
            deadline,
            replies: [Ok(2), Err(failure.clone())].into(),
            received: Vec::new(),
        }),
    };
    assert_eq!(channel.write_all(b"abcde", deadline), Err(failure.after(2)));
    assert_eq!(
        channel.device.as_ref().unwrap().received,
        [b"abcde".to_vec(), b"cde".to_vec()]
    );
    assert!(channel.device.as_ref().unwrap().replies.is_empty());
    let mut success = SystemChannel {
        device: Some(Writes {
            deadline,
            replies: [Ok(1), Ok(2)].into(),
            received: Vec::new(),
        }),
    };
    success.write_all(b"abc", deadline).unwrap();
    assert_eq!(
        success.device.as_ref().unwrap().received,
        [b"abc".to_vec(), b"bc".to_vec()]
    );
}

#[test]
fn bounds_and_expired_deadlines_precede_device_access_and_close_is_idempotent() {
    // Mutation: any invalid/expired call reaches the device, or a closed channel is reused.
    let later = Instant::now() + Duration::from_secs(10);
    let mut channel = SystemChannel {
        device: Some(Writes {
            deadline: later,
            replies: [].into(),
            received: Vec::new(),
        }),
    };
    let expired = Instant::now();
    let mut bytes = [0; 1];
    for error in [
        channel.write_all(&bytes, expired).unwrap_err(),
        channel.read(&mut bytes, expired).unwrap_err(),
        channel.read_available(&mut bytes, expired).unwrap_err(),
        channel.purge(expired).unwrap_err(),
        channel.control_lines(expired).unwrap_err(),
        channel
            .set_line(crate::SerialLine::Rts, true, expired)
            .unwrap_err(),
    ] {
        assert_eq!(error.kind, TransportErrorKind::Timeout);
        assert_eq!(error.transferred, 0);
    }
    let mut huge = vec![0; crate::MAX_TRANSFER_BYTES + 1];
    assert!(matches!(
        channel.write_all(&huge, later).unwrap_err().kind,
        TransportErrorKind::Limit { .. }
    ));
    assert!(matches!(
        channel.read(&mut huge, later).unwrap_err().kind,
        TransportErrorKind::Limit { .. }
    ));
    assert!(matches!(
        channel.read_available(&mut huge, later).unwrap_err().kind,
        TransportErrorKind::Limit { .. }
    ));
    assert_eq!(channel.read(&mut [], later), Ok(0));
    assert_eq!(channel.read_available(&mut [], later), Ok(0));
    assert_eq!(channel.write_all(&[], later), Ok(()));
    channel.close().unwrap();
    channel.close().unwrap();
    for error in [
        channel.write_all(&bytes, later).unwrap_err(),
        channel.read(&mut bytes, later).unwrap_err(),
        channel.read_available(&mut bytes, later).unwrap_err(),
        channel.purge(later).unwrap_err(),
        channel.control_lines(later).unwrap_err(),
        channel
            .set_line(crate::SerialLine::Rts, true, later)
            .unwrap_err(),
    ] {
        assert_eq!(error.kind, TransportErrorKind::Closed);
    }
}

#[test]
fn zero_progress_does_not_spin_and_error_categories_preserve_os_evidence() {
    // Mutation: a zero write spins, access denial is relabelled Busy, or raw failure evidence is lost.
    let deadline = Instant::now() + Duration::from_secs(10);
    let mut channel = SystemChannel {
        device: Some(Writes {
            deadline,
            replies: [Ok(0)].into(),
            received: Vec::new(),
        }),
    };
    assert_eq!(
        channel.write_all(b"x", deadline).unwrap_err().kind,
        TransportErrorKind::Closed
    );
    for (kind, opening, expected) in [
        (io::ErrorKind::TimedOut, false, TransportErrorKind::Timeout),
        (
            io::ErrorKind::WouldBlock,
            false,
            TransportErrorKind::Timeout,
        ),
        (io::ErrorKind::BrokenPipe, false, TransportErrorKind::Closed),
        (
            io::ErrorKind::NotConnected,
            false,
            TransportErrorKind::Closed,
        ),
    ] {
        assert_eq!(
            io_error(io::Error::from(kind), "example", opening).kind,
            expected
        );
    }
    for code in [5, 32, 33, 2, 121] {
        let error = io::Error::from_raw_os_error(code);
        let detail = error.to_string();
        let actual = io_error(error, "open", true);
        let expected = match code {
            32 | 33 => TransportErrorKind::Busy {
                code: Some(code),
                detail,
            },
            2 => TransportErrorKind::AddressUnavailable {
                code: Some(code),
                detail,
            },
            121 => TransportErrorKind::Timeout,
            _ => TransportErrorKind::Io {
                code: Some(code),
                detail,
            },
        };
        assert_eq!(actual.kind, expected);
    }
}
