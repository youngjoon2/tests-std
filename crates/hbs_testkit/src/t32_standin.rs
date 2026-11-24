//! Independent contract 40 ABI peer. This test-only crate contains no vendor code.
//! State is local to the loaded test library. It opens no port and no equipment.
use std::sync::atomic::{AtomicI32, Ordering};

// The process-level peer supplies this file beside its scratch executable.
fn note(line: &str) -> bool {
    use std::io::Write;
    let Ok(exe) = std::env::current_exe() else {
        return false;
    };
    let Some(parent) = exe.parent() else {
        return false;
    };
    let file = parent.join("trace32-test.events");
    match std::fs::OpenOptions::new().append(true).open(file) {
        Ok(mut file) => writeln!(file, "{line}")
            .and_then(|()| file.sync_all())
            .is_ok(),
        Err(e) => e.kind() == std::io::ErrorKind::NotFound,
    }
}
static RUN_READS: AtomicI32 = AtomicI32::new(0);
static STATE: AtomicI32 = AtomicI32::new(0);

#[unsafe(export_name = "T32_Init")]
pub extern "C" fn initialize() -> i32 {
    if !note("init") {
        return -9;
    }
    STATE.store(2, Ordering::SeqCst);
    0
}
#[unsafe(export_name = "T32_Exit")]
pub extern "C" fn exit() -> i32 {
    if !note("exit") {
        return -9;
    }
    STATE.store(0, Ordering::SeqCst);
    0
}
#[unsafe(export_name = "T32_Go")]
pub extern "C" fn go() -> i32 {
    if !note("go") {
        return -9;
    }
    if STATE.load(Ordering::SeqCst) == 0 {
        return -1;
    }
    RUN_READS.store(0, Ordering::SeqCst);
    STATE.store(3, Ordering::SeqCst);
    0
}
#[unsafe(export_name = "T32_Break")]
pub extern "C" fn halt() -> i32 {
    if !note("halt") {
        return -9;
    }
    if STATE.load(Ordering::SeqCst) == 0 {
        return -1;
    }
    STATE.store(2, Ordering::SeqCst);
    0
}
/// # Safety
/// A non-null pointer from the ABI caller must refer to a writable C int.
#[unsafe(export_name = "T32_GetState")]
pub unsafe extern "C" fn state(out: *mut i32) -> i32 {
    if out.is_null() {
        return -1;
    }
    // SAFETY: the caller provides storage for exactly the documented output type.
    let value = STATE.load(Ordering::SeqCst);
    if !note(&format!("state {value}")) {
        return -9;
    }
    if value == 3 && RUN_READS.fetch_add(1, Ordering::SeqCst) == 1 && !note("wait running") {
        return -9;
    }
    // SAFETY: one writable int was supplied.
    unsafe { out.write(value) };
    0
}

#[unsafe(export_name = "T32_Config")]
pub extern "C" fn configure(key: *const i8, value: *const i8) -> i32 {
    if key.is_null() || value.is_null() {
        -1
    } else {
        0
    }
}
#[unsafe(export_name = "T32_Attach")]
pub extern "C" fn attach(device: i32) -> i32 {
    if device == 1 && STATE.load(Ordering::SeqCst) != 0 {
        0
    } else {
        -1
    }
}

#[unsafe(export_name = "T32_Step")]
pub extern "C" fn step() -> i32 {
    if STATE.load(Ordering::SeqCst) == 2 {
        0
    } else {
        -1
    }
}
#[unsafe(export_name = "T32_ResetCPU")]
pub extern "C" fn reset() -> i32 {
    halt()
}
/// # Safety
/// A nonnull output pointer must hold the requested number of bytes.
#[unsafe(export_name = "T32_ReadMemory")]
pub unsafe extern "C" fn read_data(address: u32, space: i32, out: *mut u8, size: i32) -> i32 {
    let Ok(n) = usize::try_from(size) else {
        return -2;
    };
    if out.is_null()
        || space != 0
        || address != 0x1000
        || !matches!(n, 1 | 2 | 4 | 8)
        || STATE.load(Ordering::SeqCst) != 2
    {
        return -2;
    }
    let data = [0x12, 0x34, 0x56, 0x78, 0x90, 0xab, 0xcd, 0xef];
    // SAFETY: caller provides size bytes and n is within the independent test vector.
    unsafe { std::ptr::copy_nonoverlapping(data.as_ptr(), out, n) };
    0
}

/// # Safety
/// out must point to one writable channel pointer.
#[unsafe(export_name = "T32_RequestChannelNetTcp")]
pub unsafe extern "C" fn request_tcp(out: *mut *mut std::ffi::c_void) -> i32 {
    if out.is_null() {
        return -1;
    }
    // SAFETY: documented out pointer. Only release_channel frees this byte.
    unsafe { out.write(Box::into_raw(Box::new(0u8)).cast()) };
    0
}
#[unsafe(export_name = "T32_SetChannel")]
pub extern "C" fn set_channel(_channel: *mut std::ffi::c_void) {}
/// # Safety
/// out owns the single pointer allocated by request_tcp.
#[unsafe(export_name = "T32_ReleaseChannel")]
pub unsafe extern "C" fn release_channel(out: *mut *mut std::ffi::c_void) -> i32 {
    if out.is_null() {
        return -1;
    }
    // SAFETY: caller holds the owned test allocation and releases it once.
    let channel = unsafe { out.replace(std::ptr::null_mut()) };
    if channel.is_null() {
        return -1;
    }
    // SAFETY: request_tcp allocated one byte.
    drop(unsafe { Box::from_raw(channel.cast::<u8>()) });
    0
}
/// # Safety
/// bytes must point to size readable bytes.
#[unsafe(export_name = "T32_WriteMemory")]
pub unsafe extern "C" fn write_data(address: u32, space: i32, bytes: *mut u8, size: i32) -> i32 {
    if STATE.load(Ordering::SeqCst) != 2
        || address != 0x1000
        || space != 0
        || size != 2
        || bytes.is_null()
    {
        return -2;
    }
    // SAFETY: the caller provided size bytes and size is two.
    if unsafe { std::slice::from_raw_parts(bytes, 2) } == [0x12, 0x34] {
        0
    } else {
        -3
    }
}
/// # Safety
/// name must be a terminated string, and the outputs writable C uint32_t values.
#[unsafe(export_name = "T32_ReadRegisterByName")]
pub unsafe extern "C" fn read_reg(name: *const i8, lo: *mut u32, hi: *mut u32) -> i32 {
    if STATE.load(Ordering::SeqCst) != 2 || name.is_null() || lo.is_null() || hi.is_null() {
        return -1;
    }
    // SAFETY: the caller supplies the named input and two outputs.
    unsafe {
        match std::ffi::CStr::from_ptr(name).to_bytes() {
            b"counter" => {
                lo.write(0x1234);
                hi.write(0);
            }
            b"position" => {
                lo.write(0x1000);
                hi.write(0);
            }
            _ => return 3,
        }
    }
    0
}
/// # Safety
/// the input must be a terminated string.
#[unsafe(export_name = "T32_WriteRegisterByName")]
pub unsafe extern "C" fn write_reg(name: *const i8, lo: u32, hi: u32) -> i32 {
    if STATE.load(Ordering::SeqCst) != 2 || name.is_null() {
        return -1;
    }
    // SAFETY: the caller supplies one C string.
    if unsafe { std::ffi::CStr::from_ptr(name) }.to_bytes() == b"counter" && lo == 0x3412 && hi == 0
    {
        0
    } else {
        3
    }
}
#[unsafe(export_name = "T32_WriteBreakpoint")]
pub extern "C" fn breakpoint(address: u32, space: i32, mask: i32, size: i32) -> i32 {
    if STATE.load(Ordering::SeqCst) != 2 || address != 0x1000 || space != 1 || size != 1 {
        return 4;
    }
    match mask {
        1 if note("break set") => 0,
        0x101 if note("break clear") => 0,
        _ => 4,
    }
}
