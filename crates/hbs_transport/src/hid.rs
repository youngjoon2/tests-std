//! A Windows HID report includes the report ID in byte zero, even for unnumbered reports.
//! Input and output lengths come from separate HIDP_CAPS fields. One transfer is one report.
use std::num::NonZeroU16;
mod memory;
pub use memory::{ReportPeer, pair};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReportLayout {
    pub id: u8,
    pub length: NonZeroU16,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReportError {
    Length { expected: usize, actual: usize },
    Id { expected: u8, actual: u8 },
}
impl ReportLayout {
    pub fn payload<'a>(&self, report: &'a [u8]) -> Result<&'a [u8], ReportError> {
        let expected = usize::from(self.length.get());
        if report.len() != expected {
            return Err(ReportError::Length {
                expected,
                actual: report.len(),
            });
        }
        if report[0] != self.id {
            return Err(ReportError::Id {
                expected: self.id,
                actual: report[0],
            });
        }
        Ok(&report[1..])
    }
    pub fn output(&self, payload: &[u8]) -> Result<Vec<u8>, ReportError> {
        let expected = usize::from(self.length.get()) - 1;
        if payload.len() != expected {
            return Err(ReportError::Length {
                expected,
                actual: payload.len(),
            });
        }
        let mut report = Vec::with_capacity(usize::from(self.length.get()));
        report.push(self.id);
        report.extend_from_slice(payload);
        Ok(report)
    }
}

use crate::{
    Channel, ControlLines, TransportError, TransportErrorKind, check_deadline, check_size,
};
use std::time::Instant;

/// A backend performs one packet transfer per call. Errors retain the native byte count.
pub(crate) trait Packets: Send {
    fn write(&mut self, packet: &[u8], deadline: Instant) -> Result<usize, TransportError>;
    fn read(
        &mut self,
        packet: &mut [u8],
        deadline: Instant,
        available: bool,
    ) -> Result<Option<usize>, TransportError>;
    fn purge(&mut self, deadline: Instant) -> Result<(), TransportError>;
}
pub(crate) struct Reports<B> {
    backend: Option<B>,
    pending: std::io::Cursor<Vec<u8>>,
    input: ReportLayout,
    output: ReportLayout,
}
impl<B: Packets> Reports<B> {
    pub(crate) fn new(backend: B, input: ReportLayout, output: ReportLayout) -> Self {
        Self {
            backend: Some(backend),
            pending: std::io::Cursor::default(),
            input,
            output,
        }
    }
    fn port(
        &mut self,
        deadline: Instant,
        operation: &'static str,
    ) -> Result<&mut B, TransportError> {
        check_deadline(deadline, operation)?;
        self.backend
            .as_mut()
            .ok_or_else(|| TransportError::new(TransportErrorKind::Closed, operation))
    }
    fn receive(
        &mut self,
        buffer: &mut [u8],
        deadline: Instant,
        available: bool,
    ) -> Result<usize, TransportError> {
        check_size(buffer.len(), "read HID report")?;
        self.port(deadline, "read HID report")?;
        if buffer.is_empty() {
            return Ok(0);
        }
        if !available && self.input.length.get() == 1 {
            // The declared layout can only carry identifiers. Preserve the packet for read_report.
            return Err(TransportError::new(
                TransportErrorKind::Unsupported,
                "HID input layout has no payload bytes",
            ));
        }
        if self.pending.position() < self.pending.get_ref().len() as u64 {
            return self.copy_payload(buffer);
        }
        let Some(packet) = self.packet(deadline, available)? else {
            return Ok(0);
        };
        let data = &packet[1..];
        if data.len() <= buffer.len() {
            buffer[..data.len()].copy_from_slice(data);
            return Ok(data.len());
        }
        self.pending = std::io::Cursor::new(packet);
        self.pending.set_position(1);
        self.copy_payload(buffer)
    }
    fn packet(
        &mut self,
        deadline: Instant,
        available: bool,
    ) -> Result<Option<Vec<u8>>, TransportError> {
        let layout = self.input;
        let mut packet = vec![0; usize::from(layout.length.get())];
        let read = self
            .port(deadline, "read HID report")?
            .read(&mut packet, deadline, available);
        let size = match read {
            Ok(Some(n)) => n,
            Ok(None) if available => return Ok(None),
            Ok(None) => {
                return Err(TransportError::new(
                    TransportErrorKind::Closed,
                    "read HID report",
                ));
            }
            Err(mut error) => {
                let count = error.transferred.min(packet.len());
                if count > 0 {
                    error.kind = TransportErrorKind::InterruptedReport {
                        cause: Box::new(error.kind),
                        bytes: packet[..count].to_vec(),
                    };
                }
                error.transferred = 0;
                return Err(error);
            }
        };
        let raw = packet.get(..size).ok_or_else(|| {
            TransportError::new(
                TransportErrorKind::Report(ReportError::Length {
                    expected: packet.len(),
                    actual: size,
                }),
                "read HID report",
            )
        })?;
        layout.payload(raw).map_err(|fault| {
            TransportError::new(
                TransportErrorKind::InvalidReport {
                    fault,
                    bytes: raw.to_vec(),
                },
                "read HID report",
            )
        })?;
        Ok(Some(packet))
    }
    fn copy_payload(&mut self, buffer: &mut [u8]) -> Result<usize, TransportError> {
        std::io::Read::read(&mut self.pending, buffer).map_err(|e| {
            TransportError::new(
                TransportErrorKind::Io {
                    code: e.raw_os_error(),
                    detail: e.to_string(),
                },
                "read buffered HID payload",
            )
        })
    }
}
impl<B: Packets> Channel for Reports<B> {
    fn report_layouts(&self) -> Option<(ReportLayout, ReportLayout)> {
        Some((self.input, self.output))
    }
    fn read_report(
        &mut self,
        deadline: Instant,
        available: bool,
    ) -> Result<Option<Vec<u8>>, TransportError> {
        if self.pending.position() < self.pending.get_ref().len() as u64 {
            return Err(TransportError::new(
                TransportErrorKind::Io {
                    code: None,
                    detail: "prior byte read consumed part of a report".into(),
                },
                "read HID report",
            ));
        }
        self.packet(deadline, available)
    }
    fn write_all(&mut self, bytes: &[u8], deadline: Instant) -> Result<(), TransportError> {
        let packet = self
            .output
            .output(bytes)
            .map_err(|e| TransportError::new(TransportErrorKind::Report(e), "write HID report"))?;
        let count = self
            .port(deadline, "write HID report")?
            .write(&packet, deadline)
            .map_err(|mut e| {
                e.header_sent = e.transferred > 0;
                e.transferred = e.transferred.saturating_sub(1).min(bytes.len());
                e
            })?;
        if count != packet.len() {
            let mut error = TransportError::new(
                TransportErrorKind::Report(ReportError::Length {
                    expected: packet.len(),
                    actual: count,
                }),
                "write HID report",
            )
            .after(count.saturating_sub(1).min(bytes.len()));
            error.header_sent = count > 0;
            return Err(error);
        }
        Ok(())
    }
    fn read(&mut self, b: &mut [u8], deadline: Instant) -> Result<usize, TransportError> {
        self.receive(b, deadline, false)
    }
    fn read_available(&mut self, b: &mut [u8], deadline: Instant) -> Result<usize, TransportError> {
        self.receive(b, deadline, true)
    }
    fn purge(&mut self, deadline: Instant) -> Result<(), TransportError> {
        self.port(deadline, "purge HID")?.purge(deadline)?;
        self.pending = std::io::Cursor::default();
        Ok(())
    }
    fn close(&mut self) -> Result<(), TransportError> {
        self.backend.take();
        self.pending = std::io::Cursor::default();
        Ok(())
    }
    fn control_lines(&mut self, _: Instant) -> Result<ControlLines, TransportError> {
        Err(TransportError::new(
            TransportErrorKind::Unsupported,
            "HID control lines",
        ))
    }
}
#[cfg(test)]
#[path = "../tests/hid_reports/memory.rs"]
mod memory_tests;
