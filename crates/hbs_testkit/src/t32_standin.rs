//! Independent contract 40 ABI peer. This test-only crate contains no vendor code.
//! State is local to the loaded test library. It opens no port and no equipment.
use std::sync::atomic::{AtomicI32, Ordering};

static STATE: AtomicI32 = AtomicI32::new(0);

#[unsafe(export_name = "T32_Init")]
pub extern "C" fn initialize() -> i32 {
    STATE.store(2, Ordering::SeqCst);
    0
}
#[unsafe(export_name = "T32_Exit")]
pub extern "C" fn exit() -> i32 {
    STATE.store(0, Ordering::SeqCst);
    0
}
#[unsafe(export_name = "T32_Go")]
pub extern "C" fn go() -> i32 {
    if STATE.load(Ordering::SeqCst) == 0 {
        return -1;
    }
    STATE.store(3, Ordering::SeqCst);
    0
}
#[unsafe(export_name = "T32_Break")]
pub extern "C" fn halt() -> i32 {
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
    unsafe { out.write(STATE.load(Ordering::SeqCst)) };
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
