use std::time::{Duration, Instant};

use hbs_bench::TransportAddress;
use hbs_transport::{
    AddressRefusal, Channel, ChannelSettings, FlowControl, MAX_TRANSFER_BYTES, Parity,
    SerialSettings, SettingsProblem, StopBits, TransportErrorKind, memory, open, validate_open,
};

fn deadline() -> Instant {
    Instant::now() + Duration::from_secs(10)
}

fn serial() -> SerialSettings {
    SerialSettings {
        baud: 9600,
        data_bits: 8,
        parity: Parity::None,
        stop_bits: StopBits::One,
        flow: FlowControl::None,
        dtr: false,
        rts: false,
    }
}

#[test]
fn each_setting_maps_to_the_documented_dcb_values_without_opening_a_port() {
    // Mutation: unsupported baud accepted, parity/stop codes swapped, a line silently raised.
    for baud in [
        110, 300, 600, 1200, 2400, 4800, 9600, 14400, 19200, 38400, 57600, 115200, 128000, 256000,
    ] {
        assert_eq!(
            SerialSettings { baud, ..serial() }
                .to_dcb()
                .unwrap()
                .baud_rate,
            baud
        );
    }
    for (parity, code) in [
        (Parity::None, 0),
        (Parity::Odd, 1),
        (Parity::Even, 2),
        (Parity::Mark, 3),
        (Parity::Space, 4),
    ] {
        let value = SerialSettings { parity, ..serial() }.to_dcb().unwrap();
        assert_eq!(value.parity, code);
        assert_eq!(value.parity_check, code != 0);
    }
    for bits in 5..=8 {
        assert_eq!(
            SerialSettings {
                data_bits: bits,
                ..serial()
            }
            .to_dcb()
            .unwrap()
            .byte_size,
            bits
        );
    }
    for (stop_bits, data_bits, code) in [
        (StopBits::One, 8, 0),
        (StopBits::OneAndHalf, 5, 1),
        (StopBits::Two, 8, 2),
    ] {
        assert_eq!(
            SerialSettings {
                stop_bits,
                data_bits,
                ..serial()
            }
            .to_dcb()
            .unwrap()
            .stop_bits,
            code
        );
    }
    for (flow, cts, software) in [
        (FlowControl::None, false, false),
        (FlowControl::Cts, true, false),
        (FlowControl::XonXoff, false, true),
    ] {
        for dtr in [false, true] {
            for rts in [false, true] {
                let value = SerialSettings {
                    flow,
                    dtr,
                    rts,
                    ..serial()
                }
                .to_dcb()
                .unwrap();
                assert_eq!(
                    (value.cts_flow, value.output_xon, value.input_xon),
                    (cts, software, software)
                );
                assert_eq!(
                    (value.dtr_control, value.rts_control),
                    (u32::from(dtr), u32::from(rts))
                );
                assert!(value.binary && value.abort_on_error);
                assert!(!value.dsr_flow && !value.dsr_sensitivity && !value.tx_continue_on_xoff);
                assert!(!value.replace_error && !value.discard_null);
                assert_eq!(
                    (
                        value.xon_limit,
                        value.xoff_limit,
                        value.xon_char,
                        value.xoff_char
                    ),
                    (128, 128, 0x11, 0x13)
                );
            }
        }
    }
}

#[test]
fn bad_settings_and_connection_targets_are_refused_before_the_stage_boundary() {
    // Mutation: invalid settings, special IPs or directly built invalid addresses reach open.
    for baud in [0, 1, 115201, u32::MAX] {
        assert_eq!(
            SerialSettings { baud, ..serial() }.to_dcb(),
            Err(SettingsProblem::Baud { value: baud })
        );
    }
    for bits in [0, 4, 9, 255] {
        assert_eq!(
            SerialSettings {
                data_bits: bits,
                ..serial()
            }
            .to_dcb(),
            Err(SettingsProblem::DataBits { value: bits })
        );
    }
    for (data_bits, stop_bits) in [
        (5, StopBits::Two),
        (6, StopBits::OneAndHalf),
        (7, StopBits::OneAndHalf),
        (8, StopBits::OneAndHalf),
    ] {
        assert_eq!(
            SerialSettings {
                data_bits,
                stop_bits,
                ..serial()
            }
            .to_dcb(),
            Err(SettingsProblem::StopCombination {
                data_bits,
                stop_bits
            })
        );
    }
    for (address, reason) in [
        (
            TransportAddress::Tcp {
                ip: [0, 0, 0, 0],
                port: 1234,
            },
            AddressRefusal::Unspecified,
        ),
        (
            TransportAddress::Tcp {
                ip: [255, 255, 255, 255],
                port: 1234,
            },
            AddressRefusal::Broadcast,
        ),
        (
            TransportAddress::Tcp {
                ip: [224, 0, 0, 1],
                port: 1234,
            },
            AddressRefusal::Multicast,
        ),
        (
            TransportAddress::Tcp {
                ip: [239, 255, 255, 255],
                port: 1234,
            },
            AddressRefusal::Multicast,
        ),
        (
            TransportAddress::Tcp {
                ip: [192, 0, 2, 1],
                port: 0,
            },
            AddressRefusal::PortRange,
        ),
        (
            TransportAddress::Serial { com: 0 },
            AddressRefusal::ComRange,
        ),
        (
            TransportAddress::Serial { com: 4097 },
            AddressRefusal::ComRange,
        ),
    ] {
        assert_eq!(
            validate_open(address, ChannelSettings::Tcp)
                .unwrap_err()
                .kind,
            TransportErrorKind::Address(reason)
        );
        assert!(open(address, ChannelSettings::Tcp, deadline()).is_err());
    }
    let settings = ChannelSettings::Serial(SerialSettings {
        baud: 0,
        ..serial()
    });
    let error = open(TransportAddress::Serial { com: 99 }, settings, deadline())
        .err()
        .unwrap();
    assert_eq!(
        error.kind,
        TransportErrorKind::Settings(SettingsProblem::Baud { value: 0 })
    );
    let error = open(
        TransportAddress::Tcp {
            ip: [192, 0, 2, 1],
            port: 1234,
        },
        ChannelSettings::Serial(serial()),
        deadline(),
    )
    .err()
    .unwrap();
    assert_eq!(
        error.kind,
        TransportErrorKind::Settings(SettingsProblem::TransportMismatch)
    );
}

#[test]
fn valid_tcp_and_com_opens_are_explicit_stage_errors_without_opening_anything() {
    // Mutation: one platform family reports success before N5a.
    for (address, settings) in [
        (
            TransportAddress::Tcp {
                ip: [192, 0, 2, 1],
                port: 1234,
            },
            ChannelSettings::Tcp,
        ),
        (
            TransportAddress::Serial { com: 99 },
            ChannelSettings::Serial(serial()),
        ),
    ] {
        assert_eq!(
            open(address, settings, deadline()).err().unwrap().kind,
            TransportErrorKind::NotInThisStage
        );
    }
}

#[test]
fn bytes_keep_order_in_both_directions_and_the_terminator_does_not_eat_the_next_reply() {
    // Mutation: shared queues echo bytes, NUL is dropped, or a framed read over-consumes.
    let (mut left, mut right) = memory::pair();
    left.write_all(&[0, 255, 1], deadline()).unwrap();
    left.write_all(b"aabaTAIL", deadline()).unwrap();
    right.write_all(b"reply", deadline()).unwrap();
    let mut first = [0; 3];
    right.read_exact(&mut first, deadline()).unwrap();
    assert_eq!(first, [0, 255, 1]);
    let mut line = [0; 8];
    assert_eq!(right.read_until(&mut line, b"aba", deadline()).unwrap(), 4);
    assert_eq!(&line[..4], b"aaba");
    assert_eq!(right.read_available(&mut line, deadline()).unwrap(), 4);
    assert_eq!(&line[..4], b"TAIL");
    assert_eq!(left.read_available(&mut line, deadline()).unwrap(), 5);
    assert_eq!(&line[..5], b"reply");
}

#[test]
fn deadline_empty_and_closed_are_distinct_and_partial_reads_keep_their_prefix() {
    // Mutation: timeout consumes data, empty available becomes EOF, or partial EOF loses progress.
    let (mut left, mut right) = memory::pair();
    let mut bytes = [7; 5];
    assert_eq!(right.read_available(&mut bytes, deadline()).unwrap(), 0);
    left.write_all(b"ab", deadline()).unwrap();
    let expired = Instant::now();
    assert_eq!(
        right.read(&mut bytes, expired).unwrap_err().kind,
        TransportErrorKind::Timeout
    );
    assert_eq!(bytes, [7; 5]);
    left.close().unwrap();
    let error = right.read_exact(&mut bytes, deadline()).unwrap_err();
    assert_eq!(error.kind, TransportErrorKind::Closed);
    assert_eq!(error.transferred, 2);
    assert_eq!(&bytes[..2], b"ab");
    assert_eq!(
        right.read(&mut bytes, deadline()).unwrap_err().kind,
        TransportErrorKind::Closed
    );
    assert_eq!(
        right.write_all(b"x", deadline()).unwrap_err().kind,
        TransportErrorKind::Closed
    );
}

#[test]
fn purge_and_drop_do_not_discard_bytes_already_sent_to_the_other_end() {
    // Mutation: purge drains the peer's queue, or Drop forgets to close its direction.
    let (mut left, mut right) = memory::pair();
    left.write_all(b"one", deadline()).unwrap();
    right.write_all(b"two", deadline()).unwrap();
    left.purge(deadline()).unwrap();
    let mut bytes = [0; 3];
    assert_eq!(left.read_available(&mut bytes, deadline()).unwrap(), 0);
    drop(left);
    right.read_exact(&mut bytes, deadline()).unwrap();
    assert_eq!(&bytes, b"one");
    assert_eq!(
        right
            .read_available(&mut bytes, deadline())
            .unwrap_err()
            .kind,
        TransportErrorKind::Closed
    );
}

#[test]
fn capacity_deadlines_and_delimiter_limits_leave_visible_progress() {
    // Mutation: oversized/full writes grow the queue, expire after writing, or hide consumed bytes.
    let (mut left, mut right) = memory::pair();
    assert_eq!(MAX_TRANSFER_BYTES, 65_536);
    assert_eq!(
        left.write_all(&vec![1; MAX_TRANSFER_BYTES + 1], deadline())
            .unwrap_err()
            .kind,
        TransportErrorKind::Limit {
            limit: MAX_TRANSFER_BYTES
        }
    );
    left.write_all(&vec![2; MAX_TRANSFER_BYTES], deadline())
        .unwrap();
    let failure = left.write_all(&[3], Instant::now()).unwrap_err();
    assert_eq!(failure.kind, TransportErrorKind::Timeout);
    assert_eq!(failure.transferred, 0);
    let mut small = [0; 3];
    let failure = right.read_until(&mut small, &[9], deadline()).unwrap_err();
    assert_eq!(failure.kind, TransportErrorKind::Limit { limit: 3 });
    assert_eq!(failure.transferred, 3);
    assert_eq!(small, [2; 3]);
    assert_eq!(
        right
            .read_until(&mut small, &[], deadline())
            .unwrap_err()
            .kind,
        TransportErrorKind::EmptyTerminator
    );
    let mut rest = vec![0; MAX_TRANSFER_BYTES];
    assert_eq!(
        right.read_available(&mut rest, deadline()).unwrap(),
        MAX_TRANSFER_BYTES - 3
    );
    assert!(rest[..MAX_TRANSFER_BYTES - 3].iter().all(|b| *b == 2));
    assert_eq!(
        right.control_lines(deadline()).unwrap_err().kind,
        TransportErrorKind::Unsupported
    );
}

#[test]
fn read_helpers_keep_the_original_deadline_failure_and_consumed_prefix_without_retry() {
    // Mutation: a helper extends the deadline, retries a failed read, or discards IO evidence.
    for kind in [
        TransportErrorKind::AddressUnavailable {
            code: Some(2),
            detail: "example missing".into(),
        },
        TransportErrorKind::Busy {
            code: Some(32),
            detail: "example held".into(),
        },
        TransportErrorKind::Timeout,
        TransportErrorKind::Closed,
        TransportErrorKind::Io {
            code: Some(5),
            detail: "example denied".into(),
        },
    ] {
        for framed in [false, true] {
            let at = deadline();
            let mut channel = FailedRead {
                at,
                calls: 0,
                kind: kind.clone(),
            };
            let mut bytes = [0; 3];
            let error = if framed {
                channel.read_until(&mut bytes, b"!", at).unwrap_err()
            } else {
                channel.read_exact(&mut bytes, at).unwrap_err()
            };
            assert_eq!(channel.calls, 2);
            assert_eq!(error.kind, kind);
            assert_eq!(error.operation, "example read");
            assert_eq!(error.transferred, 1);
            assert_eq!(bytes, [254, 0, 0]);
        }
    }
}

struct FailedRead {
    at: Instant,
    calls: usize,
    kind: TransportErrorKind,
}

impl Channel for FailedRead {
    fn read(
        &mut self,
        buffer: &mut [u8],
        at: Instant,
    ) -> Result<usize, hbs_transport::TransportError> {
        assert_eq!(at, self.at);
        self.calls += 1;
        match self.calls {
            1 => {
                buffer[0] = 254;
                Ok(1)
            }
            2 => Err(hbs_transport::TransportError {
                kind: self.kind.clone(),
                operation: "example read",
                transferred: 0,
            }),
            _ => panic!("a failed read was retried"),
        }
    }
    fn write_all(&mut self, _: &[u8], _: Instant) -> Result<(), hbs_transport::TransportError> {
        panic!("unexpected write")
    }
    fn read_available(
        &mut self,
        _: &mut [u8],
        _: Instant,
    ) -> Result<usize, hbs_transport::TransportError> {
        panic!("unexpected available read")
    }
    fn purge(&mut self, _: Instant) -> Result<(), hbs_transport::TransportError> {
        panic!("unexpected purge")
    }
    fn close(&mut self) -> Result<(), hbs_transport::TransportError> {
        panic!("unexpected close")
    }
    fn control_lines(
        &mut self,
        _: Instant,
    ) -> Result<hbs_transport::ControlLines, hbs_transport::TransportError> {
        panic!("unexpected modem read")
    }
}
