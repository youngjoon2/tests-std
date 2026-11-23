//! Synchronous Windows serial IO. Tests build settings but never open a COM device.

use super::{Device, io_error, remaining};
use crate::{
    ControlLines, DcbSettings, MAX_TRANSFER_BYTES, SerialSettings, TransportError,
    TransportErrorKind, check_deadline,
};
use std::fs::{File, OpenOptions};
use std::io;
use std::os::windows::{fs::OpenOptionsExt, io::AsRawHandle};
use std::time::{Duration, Instant};
use windows::Win32::Devices::Communication::{
    COMMTIMEOUTS, ClearCommError, DCB, DCB_PARITY, DCB_STOP_BITS, GetCommModemStatus,
    MODEM_STATUS_FLAGS, PURGE_RXCLEAR, PurgeComm, SetCommState, SetCommTimeouts, SetupComm,
};
use windows::Win32::Foundation::HANDLE;
use windows::Win32::Storage::FileSystem::{ReadFile, WriteFile};

pub(super) struct Serial {
    file: File,
    line_error: bool,
}

impl Serial {
    pub(super) fn open(
        com: u16,
        settings: SerialSettings,
        deadline: Instant,
    ) -> Result<Self, TransportError> {
        Self::open_path(
            std::path::Path::new(&format!(r"\\.\COM{com}")),
            settings,
            deadline,
        )
    }
    pub(super) fn open_path(
        path: &std::path::Path,
        settings: SerialSettings,
        deadline: Instant,
    ) -> Result<Self, TransportError> {
        let settings = settings.to_dcb().map_err(|reason| {
            TransportError::new(TransportErrorKind::Settings(reason), "open serial")
        })?;
        check_deadline(deadline, "open serial")?;
        // OpenOptions without create/truncate is OPEN_EXISTING. share_mode(0) is exclusive.
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .share_mode(0)
            .open(path)
            .map_err(|error| io_error(error, "open serial", true))?;
        let channel = Self {
            file,
            line_error: false,
        };
        check_deadline(deadline, "serial queues")?;
        // SAFETY: channel owns the live synchronous handle for the entire call.
        unsafe {
            SetupComm(
                channel.handle(),
                MAX_TRANSFER_BYTES as u32,
                MAX_TRANSFER_BYTES as u32,
            )
        }
        .map_err(|error| win_error(error, "serial queues"))?;
        check_deadline(deadline, "serial settings")?;
        let dcb = native_dcb(settings);
        // SAFETY: dcb is initialized, sized, and lives until the synchronous call returns.
        unsafe { SetCommState(channel.handle(), &dcb) }
            .map_err(|error| win_error(error, "serial settings"))?;
        channel.timeouts(deadline, false)?;
        check_deadline(deadline, "open serial")?;
        Ok(channel)
    }

    fn handle(&self) -> HANDLE {
        HANDLE(self.file.as_raw_handle())
    }

    fn prepare(&mut self, deadline: Instant) -> Result<(), TransportError> {
        check_deadline(deadline, "serial operation")?;
        let handle = self.handle();
        clear_pending(&mut self.line_error, || {
            // SAFETY: the channel owns this handle. No output pointers are requested.
            unsafe { ClearCommError(handle, None, None) }
                .map_err(|e| win_error(e, "clear serial line error"))
        })
    }

    fn timeouts(&self, deadline: Instant, available: bool) -> Result<(), TransportError> {
        let timeouts = native_timeouts(remaining(deadline, "serial timeout")?, available);
        // SAFETY: this channel exclusively owns the valid handle; the structure is initialized.
        unsafe { SetCommTimeouts(self.handle(), &timeouts) }
            .map_err(|error| win_error(error, "serial timeout"))
    }
}

impl Device for Serial {
    fn set_line(
        &mut self,
        line: crate::SerialLine,
        asserted: bool,
        deadline: Instant,
    ) -> Result<(), TransportError> {
        use windows::Win32::Devices::Communication::{
            CLRBREAK, CLRDTR, CLRRTS, EscapeCommFunction, SETBREAK, SETDTR, SETRTS,
        };
        self.prepare(deadline)?;
        let function = match (line, asserted) {
            (crate::SerialLine::Dtr, true) => SETDTR,
            (crate::SerialLine::Dtr, false) => CLRDTR,
            (crate::SerialLine::Rts, true) => SETRTS,
            (crate::SerialLine::Rts, false) => CLRRTS,
            (crate::SerialLine::Break, true) => SETBREAK,
            (crate::SerialLine::Break, false) => CLRBREAK,
        };
        // SAFETY: this operation uses the live and exclusively owned port handle.
        unsafe { EscapeCommFunction(self.handle(), function) }
            .map_err(|e| win_error(e, "set serial line"))
    }
    fn write(&mut self, bytes: &[u8], deadline: Instant) -> Result<usize, TransportError> {
        self.prepare(deadline)?;
        self.timeouts(deadline, false)?;
        check_deadline(deadline, "write")?;
        let mut count = 0;
        // SAFETY: non-overlapped handle, valid bounded input and count pointer until return.
        let result = unsafe { WriteFile(self.handle(), Some(bytes), Some(&mut count), None) };
        result.map_err(|error| {
            self.line_error = true;
            win_error(error, "write").after(count as usize)
        })?;
        if count == 0 {
            return Err(TransportError::new(TransportErrorKind::Timeout, "write"));
        }
        Ok(count as usize)
    }
    fn read(
        &mut self,
        bytes: &mut [u8],
        deadline: Instant,
        available: bool,
    ) -> Result<usize, TransportError> {
        self.prepare(deadline)?;
        self.timeouts(deadline, available)?;
        check_deadline(deadline, "read")?;
        let mut count = 0;
        // SAFETY: buffer/count are valid exclusive destinations; synchronous handle and no OVERLAPPED.
        let result = unsafe { ReadFile(self.handle(), Some(bytes), Some(&mut count), None) };
        result.map_err(|error| {
            self.line_error = true;
            win_error(error, "read").after(count as usize)
        })?;
        if count == 0 && !available {
            return Err(TransportError::new(TransportErrorKind::Timeout, "read"));
        }
        Ok(count as usize)
    }
    fn purge(&mut self, deadline: Instant) -> Result<(), TransportError> {
        self.prepare(deadline)?;
        // SAFETY: the owned handle is live. RXCLEAR never touches output or waits for a flush.
        unsafe { PurgeComm(self.handle(), PURGE_RXCLEAR) }
            .map_err(|error| win_error(error, "purge"))
    }
    fn control_lines(&mut self, deadline: Instant) -> Result<ControlLines, TransportError> {
        self.prepare(deadline)?;
        let mut status = MODEM_STATUS_FLAGS(0);
        // SAFETY: valid owned handle and initialized output pointer. No value is used on failure.
        unsafe { GetCommModemStatus(self.handle(), &mut status) }
            .map_err(|error| win_error(error, "control lines"))?;
        Ok(control_lines(status.0))
    }
}

fn clear_pending<E>(pending: &mut bool, clear: impl FnOnce() -> Result<(), E>) -> Result<(), E> {
    if *pending {
        clear()?;
        *pending = false;
    }
    Ok(())
}

fn win_error(error: windows::core::Error, operation: &'static str) -> TransportError {
    // These Win32 wrappers return HRESULT_FROM_WIN32(GetLastError()).
    io_error(
        io::Error::from_raw_os_error(error.code().0 & 0xffff),
        operation,
        false,
    )
}

fn native_dcb(value: DcbSettings) -> DCB {
    DCB {
        DCBlength: std::mem::size_of::<DCB>() as u32,
        BaudRate: value.baud_rate,
        _bitfield: u32::from(value.binary)
            | (u32::from(value.parity_check) << 1)
            | (u32::from(value.cts_flow) << 2)
            | (u32::from(value.dsr_flow) << 3)
            | (value.dtr_control << 4)
            | (u32::from(value.dsr_sensitivity) << 6)
            | (u32::from(value.tx_continue_on_xoff) << 7)
            | (u32::from(value.output_xon) << 8)
            | (u32::from(value.input_xon) << 9)
            | (u32::from(value.replace_error) << 10)
            | (u32::from(value.discard_null) << 11)
            | (value.rts_control << 12)
            | (u32::from(value.abort_on_error) << 14),
        XonLim: value.xon_limit,
        XoffLim: value.xoff_limit,
        ByteSize: value.byte_size,
        Parity: DCB_PARITY(value.parity),
        StopBits: DCB_STOP_BITS(value.stop_bits),
        XonChar: value.xon_char as i8,
        XoffChar: value.xoff_char as i8,
        ..DCB::default()
    }
}

fn native_timeouts(left: Duration, available: bool) -> COMMTIMEOUTS {
    // Positive milliseconds, rounded up. MAXDWORD is reserved by the first-byte read mode.
    // An exceptionally long deadline is waited in a shorter finite OS operation, never infinity.
    let millis = left
        .as_nanos()
        .div_ceil(1_000_000)
        .clamp(1, u128::from(u32::MAX - 1)) as u32;
    COMMTIMEOUTS {
        ReadIntervalTimeout: u32::MAX,
        ReadTotalTimeoutMultiplier: if available { 0 } else { u32::MAX },
        ReadTotalTimeoutConstant: if available { 0 } else { millis },
        WriteTotalTimeoutMultiplier: 0,
        WriteTotalTimeoutConstant: millis,
    }
}

fn control_lines(status: u32) -> ControlLines {
    ControlLines {
        cts: status & 0x10 != 0,
        dsr: status & 0x20 != 0,
        ring: status & 0x40 != 0,
        carrier: status & 0x80 != 0,
    }
}

#[cfg(test)]
mod tests;
