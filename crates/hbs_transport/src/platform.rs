//! One owned channel and common bounds; backends perform only the requested byte IO.

mod tcp;
#[cfg(windows)]
mod windows_serial;

use crate::{
    Channel, ChannelSettings, ControlLines, SettingsProblem, TransportError, TransportErrorKind,
    check_deadline, check_size, validate_open,
};
use hbs_bench::TransportAddress;
use std::io;
use std::time::{Duration, Instant};

pub fn open(
    address: TransportAddress,
    settings: ChannelSettings,
    deadline: Instant,
) -> Result<Box<dyn Channel>, TransportError> {
    validate_open(address, settings)?;
    check_deadline(deadline, "open")?;
    match (address, settings) {
        (TransportAddress::Tcp { ip, port }, ChannelSettings::Tcp) => {
            let device = tcp::Tcp::open(ip, port, deadline)?;
            Ok(Box::new(SystemChannel {
                device: Some(device),
            }))
        }
        (TransportAddress::Serial { com }, ChannelSettings::Serial(settings)) => {
            #[cfg(windows)]
            {
                let device = windows_serial::Serial::open(com, settings, deadline)?;
                Ok(Box::new(SystemChannel {
                    device: Some(device),
                }))
            }
            #[cfg(not(windows))]
            {
                let _ = (com, settings);
                Err(TransportError::new(
                    TransportErrorKind::Unsupported,
                    "open serial",
                ))
            }
        }
        _ => Err(TransportError::new(
            TransportErrorKind::Settings(SettingsProblem::TransportMismatch),
            "open",
        )),
    }
}

trait Device: Send {
    fn write(&mut self, bytes: &[u8], deadline: Instant) -> Result<usize, TransportError>;
    fn read(
        &mut self,
        bytes: &mut [u8],
        deadline: Instant,
        available: bool,
    ) -> Result<usize, TransportError>;
    fn purge(&mut self, deadline: Instant) -> Result<(), TransportError>;
    fn control_lines(&mut self, deadline: Instant) -> Result<ControlLines, TransportError>;
}

struct SystemChannel<D> {
    device: Option<D>,
}

impl<D: Device> SystemChannel<D> {
    fn device(
        &mut self,
        size: usize,
        deadline: Instant,
        operation: &'static str,
    ) -> Result<&mut D, TransportError> {
        check_size(size, operation)?;
        check_deadline(deadline, operation)?;
        self.device
            .as_mut()
            .ok_or_else(|| TransportError::new(TransportErrorKind::Closed, operation))
    }
}

impl<D: Device> Channel for SystemChannel<D> {
    fn write_all(&mut self, bytes: &[u8], deadline: Instant) -> Result<(), TransportError> {
        let device = self.device(bytes.len(), deadline, "write")?;
        let mut count = 0;
        while count < bytes.len() {
            check_deadline(deadline, "write").map_err(|error| error.after(count))?;
            let written = device
                .write(&bytes[count..], deadline)
                .map_err(|error| error.after(count))?;
            if written == 0 {
                return Err(TransportError::new(TransportErrorKind::Closed, "write").after(count));
            }
            count += written;
        }
        Ok(())
    }
    fn read(&mut self, buffer: &mut [u8], deadline: Instant) -> Result<usize, TransportError> {
        let device = self.device(buffer.len(), deadline, "read")?;
        if buffer.is_empty() {
            return Ok(0);
        }
        device.read(buffer, deadline, false)
    }
    fn read_available(
        &mut self,
        buffer: &mut [u8],
        deadline: Instant,
    ) -> Result<usize, TransportError> {
        let device = self.device(buffer.len(), deadline, "read available")?;
        if buffer.is_empty() {
            return Ok(0);
        }
        device.read(buffer, deadline, true)
    }
    fn purge(&mut self, deadline: Instant) -> Result<(), TransportError> {
        self.device(0, deadline, "purge")?.purge(deadline)
    }
    fn close(&mut self) -> Result<(), TransportError> {
        // The backend owns a TcpStream/File. Dropping it closes the OS resource once.
        self.device.take();
        Ok(())
    }
    fn control_lines(&mut self, deadline: Instant) -> Result<ControlLines, TransportError> {
        self.device(0, deadline, "control lines")?
            .control_lines(deadline)
    }
}

fn remaining(deadline: Instant, operation: &'static str) -> Result<Duration, TransportError> {
    deadline
        .checked_duration_since(Instant::now())
        .filter(|duration| !duration.is_zero())
        .ok_or_else(|| TransportError::new(TransportErrorKind::Timeout, operation))
}

fn io_error(error: io::Error, operation: &'static str, opening: bool) -> TransportError {
    let code = error.raw_os_error();
    let kind = match error.kind() {
        io::ErrorKind::TimedOut | io::ErrorKind::WouldBlock => TransportErrorKind::Timeout,
        _ if matches!(code, Some(121 | 258 | 1460)) => TransportErrorKind::Timeout,
        _ if opening && matches!(code, Some(32 | 33)) => TransportErrorKind::Busy {
            code,
            detail: error.to_string(),
        },
        io::ErrorKind::NotFound
        | io::ErrorKind::AddrNotAvailable
        | io::ErrorKind::ConnectionRefused
        | io::ErrorKind::NetworkUnreachable
        | io::ErrorKind::HostUnreachable
            if opening =>
        {
            TransportErrorKind::AddressUnavailable {
                code,
                detail: error.to_string(),
            }
        }
        io::ErrorKind::BrokenPipe
        | io::ErrorKind::ConnectionReset
        | io::ErrorKind::ConnectionAborted
        | io::ErrorKind::NotConnected
        | io::ErrorKind::UnexpectedEof
            if !opening =>
        {
            TransportErrorKind::Closed
        }
        _ => TransportErrorKind::Io {
            code,
            detail: error.to_string(),
        },
    };
    TransportError::new(kind, operation)
}

#[cfg(test)]
mod tests;
