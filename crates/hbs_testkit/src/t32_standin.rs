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
// An independent case supplies one selected ABI operation and either a return
// code or a test event. No target state or out parameter changes on failure.
//
// The call reads its selection before it notes its event: a test that sees the event and then
// writes another selection changes the next call, never this one (FU3-CONF: the note came first,
// and under load a held call read the selection the test had written after seeing it).
fn arrival(operation: &str, event: &str) -> i32 {
    let selection = selection(operation);
    if !note(event) {
        return -9;
    }
    match selection {
        Selection::None => 0,
        Selection::Return(code) => code,
        Selection::Hold(signal) => match crate::TestSignal::open(&signal)
            .and_then(|s| s.wait(std::time::Duration::from_secs(30)))
        {
            Ok(true) => 0,
            _ => -9,
        },
        Selection::Broken => -9,
    }
}
/// What the case selected for one call of `operation`.
enum Selection {
    /// No fault file, or another operation is selected.
    None,
    Return(i32),
    /// The call waits for the named test signal.
    Hold(String),
    /// The file or its line cannot be read.
    Broken,
}
fn selection(operation: &str) -> Selection {
    let Ok(exe) = std::env::current_exe() else {
        return Selection::Broken;
    };
    let Some(dir) = exe.parent() else {
        return Selection::Broken;
    };
    let spec = match std::fs::read_to_string(dir.join("trace32-test.fault")) {
        Ok(spec) => spec,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Selection::None,
        Err(_) => return Selection::Broken,
    };
    let mut fields = spec.split_whitespace();
    let (Some(selected), Some(mode), Some(value), None) =
        (fields.next(), fields.next(), fields.next(), fields.next())
    else {
        return Selection::Broken;
    };
    if selected != operation {
        return Selection::None;
    }
    match mode {
        "return" => value.parse().map_or(Selection::Broken, Selection::Return),
        "hold" => Selection::Hold(value.to_owned()),
        _ => Selection::Broken,
    }
}
macro_rules! entered {
    ($key:literal) => {
        entered!($key, $key)
    };
    ($key:literal, $event:expr) => {{
        let code = arrival($key, $event);
        if code != 0 {
            return code;
        }
    }};
}
static RUN_READS: AtomicI32 = AtomicI32::new(0);
static STATE: AtomicI32 = AtomicI32::new(0);

#[unsafe(export_name = "T32_Init")]
pub extern "C" fn initialize() -> i32 {
    entered!("init");
    STATE.store(2, Ordering::SeqCst);
    0
}
#[unsafe(export_name = "T32_Exit")]
pub extern "C" fn exit() -> i32 {
    entered!("exit");
    STATE.store(0, Ordering::SeqCst);
    0
}
#[unsafe(export_name = "T32_Go")]
pub extern "C" fn go() -> i32 {
    entered!("go");
    if STATE.load(Ordering::SeqCst) == 0 {
        return -1;
    }
    RUN_READS.store(0, Ordering::SeqCst);
    STATE.store(3, Ordering::SeqCst);
    0
}
#[unsafe(export_name = "T32_Break")]
pub extern "C" fn halt() -> i32 {
    entered!("halt");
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
    entered!("state", &format!("state {value}"));
    if value == 3 && RUN_READS.fetch_add(1, Ordering::SeqCst) == 1 && !note("wait running") {
        return -9;
    }
    // SAFETY: one writable int was supplied.
    unsafe { out.write(value) };
    0
}

/// # Safety
/// Both non-null pointers must refer to terminated strings for the duration of this call.
#[unsafe(export_name = "T32_Config")]
pub unsafe extern "C" fn configure(key: *const i8, value: *const i8) -> i32 {
    if key.is_null() || value.is_null() {
        return -1;
    }
    // SAFETY: the Remote API caller supplies two live C strings.
    let (key, value) = unsafe {
        (
            std::ffi::CStr::from_ptr(key),
            std::ffi::CStr::from_ptr(value),
        )
    };
    let (Ok(key), Ok(value)) = (key.to_str(), value.to_str()) else {
        return -1;
    };
    entered!("config", &format!("config {key}{value}"));
    0
}
#[unsafe(export_name = "T32_Attach")]
pub extern "C" fn attach(device: i32) -> i32 {
    entered!("attach", &format!("attach {device}"));
    if device == 1 && STATE.load(Ordering::SeqCst) != 0 {
        0
    } else {
        -1
    }
}

#[unsafe(export_name = "T32_Step")]
pub extern "C" fn step() -> i32 {
    entered!("step");
    if STATE.load(Ordering::SeqCst) == 2 {
        0
    } else {
        -1
    }
}
#[unsafe(export_name = "T32_ResetCPU")]
pub extern "C" fn reset() -> i32 {
    entered!("reset");
    if STATE.load(Ordering::SeqCst) == 0 {
        return -1;
    }
    STATE.store(2, Ordering::SeqCst);
    0
}
/// # Safety
/// A nonnull output pointer must hold the requested number of bytes.
#[unsafe(export_name = "T32_ReadMemory")]
pub unsafe extern "C" fn read_data(address: u32, space: i32, out: *mut u8, size: i32) -> i32 {
    entered!(
        "read_memory",
        &format!("read_memory {address:#x} {space} {size}")
    );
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
    entered!("request_channel");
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
    entered!("release_channel");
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
    entered!(
        "write_memory",
        &format!("write_memory {address:#x} {space} {size}")
    );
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
    // SAFETY: the caller supplies a terminated input and two writable outputs.
    let register = unsafe { std::ffi::CStr::from_ptr(name) };
    entered!(
        "read_register",
        &format!("read_register {}", register.to_string_lossy())
    );
    unsafe {
        match register.to_bytes() {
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
    let register = unsafe { std::ffi::CStr::from_ptr(name) };
    entered!(
        "write_register",
        &format!(
            "write_register {} {lo:#x} {hi:#x}",
            register.to_string_lossy()
        )
    );
    if register.to_bytes() == b"counter" && lo == 0x3412 && hi == 0 {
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
        1 => arrival("break_set", "break set"),
        0x101 => arrival("break_clear", "break clear"),
        _ => 4,
    }
}
