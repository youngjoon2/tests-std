use super::*;
use crate::{FlowControl, Parity, StopBits};

#[test]
fn every_serial_setting_reaches_the_native_dcb_with_exact_flags_and_zero_reservations() {
    // Mutation: a field is omitted at the actual FFI boundary, a bit is shifted, or reserved fields inherit defaults.
    for baud in [
        110, 300, 600, 1200, 2400, 4800, 9600, 14400, 19200, 38400, 57600, 115200, 128000, 256000,
    ] {
        for bits in 5..=8 {
            for (parity, parity_byte) in [
                (Parity::None, 0),
                (Parity::Odd, 1),
                (Parity::Even, 2),
                (Parity::Mark, 3),
                (Parity::Space, 4),
            ] {
                for (stop, stop_byte) in [
                    (StopBits::One, 0),
                    (StopBits::OneAndHalf, 1),
                    (StopBits::Two, 2),
                ] {
                    if (bits == 5 && stop_byte == 2) || (bits != 5 && stop_byte == 1) {
                        continue;
                    }
                    for (flow, flow_bits) in [
                        (FlowControl::None, 0),
                        (FlowControl::Cts, 4),
                        (FlowControl::XonXoff, 0x300),
                    ] {
                        for (dtr, rts, line_bits) in [
                            (false, false, 0),
                            (true, false, 0x10),
                            (false, true, 0x1000),
                            (true, true, 0x1010),
                        ] {
                            let input = SerialSettings {
                                baud,
                                data_bits: bits,
                                parity,
                                stop_bits: stop,
                                flow,
                                dtr,
                                rts,
                            };
                            let actual = native_dcb(input.to_dcb().unwrap());
                            assert_eq!(actual.DCBlength, std::mem::size_of::<DCB>() as u32);
                            assert_eq!(actual.BaudRate, baud);
                            assert_eq!(actual.ByteSize, bits);
                            assert_eq!(actual.Parity.0, parity_byte);
                            assert_eq!(actual.StopBits.0, stop_byte);
                            assert_eq!(
                                actual._bitfield,
                                0x4001
                                    | flow_bits
                                    | line_bits
                                    | if parity_byte == 0 { 0 } else { 2 }
                            );
                            assert_eq!(
                                (
                                    actual.XonLim,
                                    actual.XoffLim,
                                    actual.XonChar,
                                    actual.XoffChar
                                ),
                                (128, 128, 0x11, 0x13)
                            );
                            assert_eq!(
                                (
                                    actual.wReserved,
                                    actual.wReserved1,
                                    actual.ErrorChar,
                                    actual.EofChar,
                                    actual.EvtChar
                                ),
                                (0, 0, 0, 0, 0)
                            );
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn serial_timeout_modes_are_finite_and_available_reads_never_wait_for_a_byte() {
    // Mutation: zero means an infinite wait, a fractional ms rounds down, or available mode waits.
    for (duration, expected) in [
        (Duration::from_nanos(1), 1),
        (Duration::from_millis(1), 1),
        (Duration::from_nanos(1_000_001), 2),
        (Duration::from_millis(250), 250),
        (Duration::from_secs(u64::MAX), u32::MAX - 1),
    ] {
        let blocking = native_timeouts(duration, false);
        assert_eq!(
            blocking,
            COMMTIMEOUTS {
                ReadIntervalTimeout: u32::MAX,
                ReadTotalTimeoutMultiplier: u32::MAX,
                ReadTotalTimeoutConstant: expected,
                WriteTotalTimeoutMultiplier: 0,
                WriteTotalTimeoutConstant: expected
            }
        );
        let available = native_timeouts(duration, true);
        assert_eq!(
            available,
            COMMTIMEOUTS {
                ReadIntervalTimeout: u32::MAX,
                ReadTotalTimeoutMultiplier: 0,
                ReadTotalTimeoutConstant: 0,
                WriteTotalTimeoutMultiplier: 0,
                WriteTotalTimeoutConstant: expected
            }
        );
    }
}

#[test]
fn modem_bits_and_win32_failures_are_not_invented_boolean_successes() {
    // Mutation: swap modem inputs, infer an input from another bit, or lose the OS error code.
    for status in 0..=0x1ff {
        assert_eq!(
            control_lines(status),
            ControlLines {
                cts: status & 16 != 0,
                dsr: status & 32 != 0,
                ring: status & 64 != 0,
                carrier: status & 128 != 0
            }
        );
    }
    let error = win_error(
        windows::core::Error::from_hresult(windows::core::HRESULT::from_win32(5)),
        "control lines",
    );
    assert!(
        matches!(error.kind, TransportErrorKind::Io { code: Some(5), ref detail } if !detail.is_empty())
    );
    assert_eq!(error.operation, "control lines");
}

#[test]
fn a_line_error_must_be_cleared_before_the_next_serial_operation() {
    let mut pending = false;
    super::clear_pending(&mut pending, || -> Result<(), ()> {
        panic!("clean serial port was cleared")
    })
    .unwrap();
    pending = true;
    assert_eq!(
        super::clear_pending(&mut pending, || Err("still latched")),
        Err("still latched")
    );
    assert!(pending);
    super::clear_pending(&mut pending, || Ok::<(), ()>(())).unwrap();
    assert!(!pending);
}
