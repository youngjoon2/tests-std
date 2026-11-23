//! Contract 32c: bounded byte channels. Only driver executables link this crate.
//! TCP, Windows serial IO, the memory pair and the explicit settings table.

pub mod hid;
pub mod inventory;
pub mod memory;
mod platform;
mod serial;
#[cfg(windows)]
pub mod t32;

use std::time::Instant;

use hbs_bench::TransportAddress;
pub use platform::open;
pub use serial::{
    DcbSettings, FlowControl, Parity, SerialLine, SerialSettings, SettingsProblem, StopBits,
};

/// One byte operation and each memory direction are bounded at 64 KiB. A caller streams
/// larger input in explicit chunks; the channel never grows an unbounded queue.
pub const MAX_TRANSFER_BYTES: usize = 64 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChannelSettings {
    Tcp,
    Serial(SerialSettings),
    Hid {
        input: hid::ReportLayout,
        output: hid::ReportLayout,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AddressRefusal {
    Unspecified,
    Broadcast,
    Multicast,
    PortRange,
    ComRange,
}

/// A failure retains progress. For reads the first `transferred` buffer bytes are still
/// valid; for writes they may already have reached the peer. Never resend that prefix.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TransportError {
    pub kind: TransportErrorKind,
    pub operation: &'static str,
    pub transferred: usize,
    /// A protocol header reached the peer even when no caller payload byte did.
    pub header_sent: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TransportErrorKind {
    AddressUnavailable {
        code: Option<i32>,
        detail: String,
    },
    Busy {
        code: Option<i32>,
        detail: String,
    },
    Timeout,
    Closed,
    Io {
        code: Option<i32>,
        detail: String,
    },
    Settings(SettingsProblem),
    Address(AddressRefusal),
    Limit {
        limit: usize,
    },
    EmptyTerminator,
    Report(hid::ReportError),
    InterruptedReport {
        cause: Box<TransportErrorKind>,
        bytes: Vec<u8>,
    },
    InvalidReport {
        fault: hid::ReportError,
        bytes: Vec<u8>,
    },
    AmbiguousAddress {
        matches: usize,
    },
    Unsupported,
    Poisoned,
}

impl TransportError {
    pub(crate) fn new(kind: TransportErrorKind, operation: &'static str) -> Self {
        Self {
            kind,
            operation,
            transferred: 0,
            header_sent: false,
        }
    }

    fn after(mut self, count: usize) -> Self {
        self.transferred += count;
        self
    }
}

/// Read-only modem inputs. These are never invented for a TCP or memory channel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ControlLines {
    pub cts: bool,
    pub dsr: bool,
    pub ring: bool,
    pub carrier: bool,
}

/// Blocking operations use the same absolute deadline throughout one call. There is no
/// reconnect or retry of a failed operation. A successful write is not a device response.
pub trait Channel: Send {
    /// Packet-aware drivers compare the complete validated report to the device declaration.
    fn report_layouts(&self) -> Option<(hid::ReportLayout, hid::ReportLayout)> {
        None
    }
    fn read_report(
        &mut self,
        _deadline: Instant,
        _available: bool,
    ) -> Result<Option<Vec<u8>>, TransportError> {
        Err(TransportError::new(
            TransportErrorKind::Unsupported,
            "read report",
        ))
    }
    /// Change one serial output line. An input line reading never acknowledges this output.
    fn set_line(
        &mut self,
        _line: SerialLine,
        _asserted: bool,
        _deadline: Instant,
    ) -> Result<(), TransportError> {
        Err(TransportError::new(
            TransportErrorKind::Unsupported,
            "set serial line",
        ))
    }
    fn write_all(&mut self, bytes: &[u8], deadline: Instant) -> Result<(), TransportError>;
    /// Wait for at least one byte. EOF is Closed, never an empty successful read.
    fn read(&mut self, buffer: &mut [u8], deadline: Instant) -> Result<usize, TransportError>;
    /// Read only bytes already present, without waiting for a first byte. Empty is Ok(0).
    fn read_available(
        &mut self,
        buffer: &mut [u8],
        deadline: Instant,
    ) -> Result<usize, TransportError>;
    /// Discard received bytes only. This is not a write flush or a device command.
    fn purge(&mut self, deadline: Instant) -> Result<(), TransportError>;
    fn close(&mut self) -> Result<(), TransportError>;
    fn control_lines(&mut self, deadline: Instant) -> Result<ControlLines, TransportError>;

    fn read_exact(&mut self, buffer: &mut [u8], deadline: Instant) -> Result<(), TransportError> {
        check_size(buffer.len(), "read exact")?;
        check_deadline(deadline, "read exact")?;
        let mut count = 0;
        while count < buffer.len() {
            let read = self
                .read(&mut buffer[count..], deadline)
                .map_err(|e| e.after(count))?;
            if read == 0 {
                return Err(
                    TransportError::new(TransportErrorKind::Closed, "read exact").after(count),
                );
            }
            count += read;
        }
        Ok(())
    }

    /// Includes the terminator and never consumes bytes after it. On Limit or another
    /// failure the consumed prefix remains in `buffer`, counted by the error.
    fn read_until(
        &mut self,
        buffer: &mut [u8],
        terminator: &[u8],
        deadline: Instant,
    ) -> Result<usize, TransportError> {
        check_size(buffer.len(), "read until")?;
        if terminator.is_empty() {
            return Err(TransportError::new(
                TransportErrorKind::EmptyTerminator,
                "read until",
            ));
        }
        check_deadline(deadline, "read until")?;
        for count in 0..buffer.len() {
            self.read_exact(&mut buffer[count..count + 1], deadline)
                .map_err(|e| e.after(count))?;
            if buffer[..=count].ends_with(terminator) {
                return Ok(count + 1);
            }
        }
        Err(TransportError::new(
            TransportErrorKind::Limit {
                limit: buffer.len(),
            },
            "read until",
        )
        .after(buffer.len()))
    }
}

pub(crate) fn check_size(size: usize, operation: &'static str) -> Result<(), TransportError> {
    if size > MAX_TRANSFER_BYTES {
        return Err(TransportError::new(
            TransportErrorKind::Limit {
                limit: MAX_TRANSFER_BYTES,
            },
            operation,
        ));
    }
    Ok(())
}

pub(crate) fn check_deadline(
    deadline: Instant,
    operation: &'static str,
) -> Result<(), TransportError> {
    if Instant::now() >= deadline {
        return Err(TransportError::new(TransportErrorKind::Timeout, operation));
    }
    Ok(())
}

/// Pure validation, also used before the platform open. No text is reparsed and no
/// interface, route, port or device is queried. Publicly constructed enum values are checked.
pub fn validate_open(
    address: TransportAddress,
    settings: ChannelSettings,
) -> Result<(), TransportError> {
    let refusal = match address {
        TransportAddress::Tcp {
            ip: [0, 0, 0, 0], ..
        } => Some(AddressRefusal::Unspecified),
        TransportAddress::Tcp {
            ip: [255, 255, 255, 255],
            ..
        } => Some(AddressRefusal::Broadcast),
        TransportAddress::Tcp {
            ip: [224..=239, ..],
            ..
        } => Some(AddressRefusal::Multicast),
        TransportAddress::Tcp { port: 0, .. } => Some(AddressRefusal::PortRange),
        TransportAddress::Serial { com: 0 | 4097.. } => Some(AddressRefusal::ComRange),
        _ => None,
    };
    if let Some(reason) = refusal {
        return Err(TransportError::new(
            TransportErrorKind::Address(reason),
            "open",
        ));
    }
    match (address, settings) {
        (TransportAddress::Tcp { .. }, ChannelSettings::Tcp) => Ok(()),
        (
            TransportAddress::Usb {
                transport: hbs_bench::UsbTransport::Hid,
                ..
            },
            ChannelSettings::Hid { .. },
        ) => Ok(()),
        (
            TransportAddress::Usb {
                transport: hbs_bench::UsbTransport::Serial,
                ..
            }
            | TransportAddress::Serial { .. },
            ChannelSettings::Serial(serial),
        ) => serial
            .to_dcb()
            .map(|_| ())
            .map_err(|reason| TransportError::new(TransportErrorKind::Settings(reason), "open")),
        _ => Err(TransportError::new(
            TransportErrorKind::Settings(SettingsProblem::TransportMismatch),
            "open",
        )),
    }
}
