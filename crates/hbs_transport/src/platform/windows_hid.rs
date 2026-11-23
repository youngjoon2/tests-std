//! HID I/O uses one overlapped operation per report, and reaps cancellation before the
//! call's storage can be dropped. No other operation shares its completion event.
use super::io_error;
use crate::{
    TransportError, TransportErrorKind, check_deadline,
    hid::{Packets, ReportError, ReportLayout, Reports},
};
use std::{
    fs::{File, OpenOptions},
    io,
    os::windows::{
        fs::OpenOptionsExt,
        io::{AsRawHandle, FromRawHandle, OwnedHandle},
    },
    path::Path,
    time::Instant,
};
use windows::{
    Win32::{
        Devices::HumanInterfaceDevice::{
            HIDP_CAPS, HIDP_STATUS_SUCCESS, HidD_FlushQueue, HidD_FreePreparsedData,
            HidD_GetPreparsedData, HidP_GetCaps, PHIDP_PREPARSED_DATA,
        },
        Foundation::{
            ERROR_IO_INCOMPLETE, ERROR_IO_PENDING, ERROR_OPERATION_ABORTED, HANDLE, WAIT_TIMEOUT,
        },
        Storage::FileSystem::{FILE_FLAG_OVERLAPPED, ReadFile, WriteFile},
        System::{
            IO::{CancelIoEx, GetOverlappedResult, GetOverlappedResultEx, OVERLAPPED},
            Threading::CreateEventW,
        },
    },
    core::PCWSTR,
};
pub(super) struct WindowsPackets(File);
pub(super) type HidChannel = Reports<WindowsPackets>;
struct Preparsed(PHIDP_PREPARSED_DATA);
impl Drop for Preparsed {
    fn drop(&mut self) {
        // SAFETY: this is the single corresponding release for a successful HidD_GetPreparsedData.
        let _ = unsafe { HidD_FreePreparsedData(self.0) };
    }
}
impl HidChannel {
    pub(super) fn open(
        path: &Path,
        input: ReportLayout,
        output: ReportLayout,
        deadline: Instant,
    ) -> Result<Self, TransportError> {
        check_deadline(deadline, "open HID")?;
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .share_mode(0)
            .custom_flags(FILE_FLAG_OVERLAPPED.0)
            .open(path)
            .map_err(|e| io_error(e, "open HID", true))?;
        let handle = HANDLE(file.as_raw_handle());
        let mut data = PHIDP_PREPARSED_DATA::default();
        // SAFETY: file owns the handle, and data receives one allocated preparsed structure.
        if !unsafe { HidD_GetPreparsedData(handle, &mut data) } {
            return Err(io_error(
                io::Error::last_os_error(),
                "read HID capabilities",
                false,
            ));
        }
        let data = Preparsed(data);
        let mut caps = HIDP_CAPS::default();
        // SAFETY: the preparsed data is live and caps is correctly sized.
        let status = unsafe { HidP_GetCaps(data.0, &mut caps) };
        if status != HIDP_STATUS_SUCCESS {
            return Err(TransportError::new(
                TransportErrorKind::Io {
                    code: Some(status.0),
                    detail: "HidP_GetCaps".into(),
                },
                "read HID capabilities",
            ));
        }
        for (layout, actual) in [
            (input, caps.InputReportByteLength),
            (output, caps.OutputReportByteLength),
        ] {
            if layout.length.get() != actual {
                return Err(TransportError::new(
                    TransportErrorKind::Report(ReportError::Length {
                        expected: usize::from(layout.length.get()),
                        actual: usize::from(actual),
                    }),
                    "open HID",
                ));
            }
        }
        check_deadline(deadline, "open HID")?;
        Ok(Reports::new(WindowsPackets(file), input, output))
    }
}
enum Transfer<'a> {
    Input(&'a mut [u8]),
    Output(&'a [u8]),
}
impl WindowsPackets {
    fn transfer(
        &mut self,
        transfer: Transfer<'_>,
        deadline: Instant,
        available: bool,
    ) -> Result<Option<usize>, TransportError> {
        check_deadline(deadline, "HID transfer")?;
        let handle = HANDLE(self.0.as_raw_handle());
        // SAFETY: create a private, initially unsignalled manual-reset event. The OwnedHandle
        // owns exactly this successful return and outlives the completion/cancellation below.
        let event = unsafe { CreateEventW(None, true, false, PCWSTR::null()) }
            .map_err(|e| win_error(e, "create HID event"))?;
        // SAFETY: ownership of this unique non-null event transfers to OwnedHandle.
        let event = unsafe { OwnedHandle::from_raw_handle(event.0) };
        let mut request = OVERLAPPED {
            hEvent: HANDLE(event.as_raw_handle()),
            ..Default::default()
        };
        let mut transferred = 0;
        // SAFETY: the exclusive channel, transfer buffer, request and event all live until
        // completion. No early return after ERROR_IO_PENDING releases outstanding storage.
        let started = unsafe {
            match transfer {
                Transfer::Input(bytes) => ReadFile(
                    handle,
                    Some(bytes),
                    Some(&mut transferred),
                    Some(&mut request),
                ),
                Transfer::Output(bytes) => WriteFile(
                    handle,
                    Some(bytes),
                    Some(&mut transferred),
                    Some(&mut request),
                ),
            }
        };
        match started {
            Ok(()) => return Ok(Some(transferred as usize)),
            Err(e) if e.code() == ERROR_IO_PENDING.to_hresult() => {}
            Err(e) => return Err(win_error(e, "start HID transfer").after(transferred as usize)),
        }
        let left = deadline.saturating_duration_since(Instant::now());
        let millis = if available {
            0
        } else {
            left.as_nanos()
                .div_ceil(1_000_000)
                .min(u128::from(u32::MAX - 1)) as u32
        };
        // SAFETY: pending OVERLAPPED is still live and unique to this operation.
        let wait =
            unsafe { GetOverlappedResultEx(handle, &request, &mut transferred, millis, false) };
        let wait_error = match wait {
            Err(e) => e,
            Ok(()) => return Ok(Some(transferred as usize)),
        };
        let timeout = wait_expired(millis, wait_error.code());
        // SAFETY: cancellation is for this request only. GetOverlappedResult waits for the
        // operation to finish even if cancellation raced completion. Never release live I/O.
        let cancellation = unsafe { CancelIoEx(handle, Some(&request)) };
        // SAFETY: wait until the driver is finished with the live OVERLAPPED storage.
        let final_result = unsafe { GetOverlappedResult(handle, &request, &mut transferred, true) };
        finish_wait(
            wait_error,
            timeout,
            available,
            cancellation,
            final_result,
            transferred as usize,
        )
    }
}
fn finish_wait(
    wait_error: windows::core::Error,
    timeout: bool,
    available: bool,
    cancellation: windows::core::Result<()>,
    completed: windows::core::Result<()>,
    bytes: usize,
) -> Result<Option<usize>, TransportError> {
    // Once the kernel reports complete, the cancellation request cannot undo the transfer.
    let Err(final_error) = completed else {
        return Ok(Some(bytes));
    };
    if let Err(e) = cancellation
        && e.code() != windows::Win32::Foundation::ERROR_NOT_FOUND.to_hresult()
    {
        return Err(win_error(e, "cancel HID transfer").after(bytes));
    }
    if final_error.code() != ERROR_OPERATION_ABORTED.to_hresult() {
        return Err(win_error(final_error, "complete HID transfer").after(bytes));
    }
    if timeout && available && bytes == 0 {
        return Ok(None);
    }
    Err(if timeout {
        TransportError::new(TransportErrorKind::Timeout, "HID transfer")
    } else {
        win_error(wait_error, "wait HID transfer")
    }
    .after(bytes))
}
fn wait_expired(millis: u32, code: windows::core::HRESULT) -> bool {
    code == windows::Win32::Foundation::WIN32_ERROR(WAIT_TIMEOUT.0).to_hresult()
        || (millis == 0 && code == ERROR_IO_INCOMPLETE.to_hresult())
}

fn win_error(e: windows::core::Error, operation: &'static str) -> TransportError {
    io_error(
        io::Error::from_raw_os_error(e.code().0 & 0xffff),
        operation,
        false,
    )
}
impl Packets for WindowsPackets {
    fn write(&mut self, packet: &[u8], deadline: Instant) -> Result<usize, TransportError> {
        self.transfer(Transfer::Output(packet), deadline, false)?
            .ok_or_else(|| TransportError::new(TransportErrorKind::Closed, "write HID report"))
    }
    fn read(
        &mut self,
        packet: &mut [u8],
        deadline: Instant,
        available: bool,
    ) -> Result<Option<usize>, TransportError> {
        self.transfer(Transfer::Input(packet), deadline, available)
    }
    fn purge(&mut self, deadline: Instant) -> Result<(), TransportError> {
        check_deadline(deadline, "purge HID")?;
        // SAFETY: the channel exclusively owns this valid collection handle.
        if unsafe { HidD_FlushQueue(HANDLE(self.0.as_raw_handle())) } {
            Ok(())
        } else {
            Err(io_error(io::Error::last_os_error(), "purge HID", false))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn final_kernel_completion_preserves_the_count_when_cancel_races_a_blocking_read() {
        use windows::Win32::Foundation::{ERROR_NOT_FOUND, WIN32_ERROR};
        use windows::core::Error;
        let expired = || Error::from_hresult(WIN32_ERROR(WAIT_TIMEOUT.0).to_hresult());
        let aborted = || Error::from_hresult(ERROR_OPERATION_ABORTED.to_hresult());
        for available in [false, true] {
            assert_eq!(
                finish_wait(
                    expired(),
                    true,
                    available,
                    Err(Error::from_hresult(ERROR_NOT_FOUND.to_hresult())),
                    Ok(()),
                    8
                ),
                Ok(Some(8))
            );
            let err =
                finish_wait(expired(), true, available, Ok(()), Err(aborted()), 3).unwrap_err();
            assert_eq!(
                (err.kind, err.transferred),
                (TransportErrorKind::Timeout, 3)
            );
        }
        assert_eq!(
            finish_wait(expired(), true, true, Ok(()), Err(aborted()), 0),
            Ok(None)
        );
        assert_eq!(
            finish_wait(expired(), true, false, Ok(()), Err(aborted()), 0)
                .unwrap_err()
                .kind,
            TransportErrorKind::Timeout
        );
    }

    #[test]
    fn a_pending_zero_length_wait_is_not_a_hid_io_fault() {
        let pending = ERROR_IO_INCOMPLETE.to_hresult();
        assert!(wait_expired(0, pending));
        assert!(!wait_expired(10, pending));
        assert!(wait_expired(
            10,
            windows::Win32::Foundation::WIN32_ERROR(WAIT_TIMEOUT.0).to_hresult()
        ));
        assert!(!wait_expired(0, ERROR_OPERATION_ABORTED.to_hresult()));
    }
}
