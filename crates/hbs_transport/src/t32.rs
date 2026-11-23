//! Fixed TRACE32 ABI entry points, kept alive by the selected library handle.
use std::{ffi::CString, os::windows::ffi::OsStrExt, path::Path};
use windows::{
    Win32::{
        Foundation::{FreeLibrary, HMODULE},
        System::LibraryLoader::{GetProcAddress, LOAD_LIBRARY_SEARCH_SYSTEM32, LoadLibraryExW},
    },
    core::{PCSTR, PCWSTR},
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ApiError {
    RelativePath,
    EmbeddedNul,
    Load(i32),
    Missing(&'static str),
    Status(i32),
    InvalidWidth,
    Channel,
}
struct Module(HMODULE);
impl Drop for Module {
    fn drop(&mut self) {
        // SAFETY: sole owner of this LoadLibraryExW reference.
        unsafe {
            let _ = FreeLibrary(self.0);
        }
    }
}
type Action = unsafe extern "C" fn() -> i32;
type State = unsafe extern "C" fn(*mut i32) -> i32;
type Config = unsafe extern "C" fn(*const i8, *const i8) -> i32;
type Attach = unsafe extern "C" fn(i32) -> i32;
type Bytes = unsafe extern "C" fn(u32, i32, *mut u8, i32) -> i32;
type ChannelFn = unsafe extern "C" fn(*mut *mut std::ffi::c_void) -> i32;
type SetChannel = unsafe extern "C" fn(*mut std::ffi::c_void);
type ReadReg = unsafe extern "C" fn(*const i8, *mut u32, *mut u32) -> i32;
type WriteReg = unsafe extern "C" fn(*const i8, u32, u32) -> i32;
type Breakpoint = unsafe extern "C" fn(u32, i32, i32, i32) -> i32;
pub struct RemoteApi {
    request_tcp: ChannelFn,
    set_channel: SetChannel,
    release_channel: ChannelFn,
    channel: Option<std::ptr::NonNull<std::ffi::c_void>>,
    write: Bytes,
    read_register: ReadReg,
    write_register: WriteReg,
    breakpoint: Breakpoint,
    config: Config,
    init: Action,
    attach: Attach,
    exit: Action,
    go: Action,
    halt: Action,
    step: Action,
    reset: Action,
    read: Bytes,
    state: State,
    _module: Module,
}
// SAFETY: this is the sole owner of the selected channel. Moving the handle
// to the IO worker does not use it concurrently. No Sync implementation exists.
unsafe impl Send for RemoteApi {}
impl RemoteApi {
    /// # Safety
    /// The user has selected and trusted this DLL and its dependencies. Exported
    /// functions must have the documented Remote API for C signatures. All API
    /// use for this library in the process must be serialized by the caller.
    pub unsafe fn load_trusted(path: &Path) -> Result<Self, ApiError> {
        if !path.is_absolute() {
            return Err(ApiError::RelativePath);
        }
        let mut wide: Vec<_> = path.as_os_str().encode_wide().collect();
        if wide.contains(&0) {
            return Err(ApiError::EmbeddedNul);
        }
        wide.push(0);
        // SAFETY: absolute terminated path. Only system dependencies may be resolved outside the pinned file.
        let module = Module(
            unsafe { LoadLibraryExW(PCWSTR(wide.as_ptr()), None, LOAD_LIBRARY_SEARCH_SYSTEM32) }
                .map_err(|e| ApiError::Load(e.code().0))?,
        );
        macro_rules! entry {
            ($name:literal, $ty:ty) => {{
                let name = concat!($name, "\0");
                // SAFETY: fixed NUL-terminated symbol spelling and live module reference.
                let proc = unsafe { GetProcAddress(module.0, PCSTR(name.as_ptr())) }
                    .ok_or(ApiError::Missing($name))?;
                // SAFETY: exactly the documented concrete ABI, required by load_trusted.
                unsafe { std::mem::transmute::<unsafe extern "system" fn() -> isize, $ty>(proc) }
            }};
        }
        Ok(Self {
            request_tcp: entry!("T32_RequestChannelNetTcp", ChannelFn),
            set_channel: entry!("T32_SetChannel", SetChannel),
            release_channel: entry!("T32_ReleaseChannel", ChannelFn),
            channel: None,
            write: entry!("T32_WriteMemory", Bytes),
            read_register: entry!("T32_ReadRegisterByName", ReadReg),
            write_register: entry!("T32_WriteRegisterByName", WriteReg),
            breakpoint: entry!("T32_WriteBreakpoint", Breakpoint),
            config: entry!("T32_Config", Config),
            init: entry!("T32_Init", Action),
            attach: entry!("T32_Attach", Attach),
            exit: entry!("T32_Exit", Action),
            go: entry!("T32_Go", Action),
            halt: entry!("T32_Break", Action),
            step: entry!("T32_Step", Action),
            reset: entry!("T32_ResetCPU", Action),
            read: entry!("T32_ReadMemory", Bytes),
            state: entry!("T32_GetState", State),
            _module: module,
        })
    }
    pub fn select_tcp(&mut self) -> Result<(), ApiError> {
        if self.channel.is_some() {
            return Err(ApiError::Channel);
        }
        let mut raw = std::ptr::null_mut();
        // SAFETY: the DLL owns the allocated channel; the caller provides one writable pointer.
        status(unsafe { (self.request_tcp)(&mut raw) })?;
        self.channel = Some(std::ptr::NonNull::new(raw).ok_or(ApiError::Channel)?);
        // SAFETY: the pointer was produced by this loaded DLL and remains live.
        unsafe { (self.set_channel)(raw) };
        Ok(())
    }
    pub fn release_tcp(&mut self) -> Result<(), ApiError> {
        let Some(channel) = self.channel.take() else {
            return Ok(());
        };
        let mut raw = channel.as_ptr();
        // SAFETY: this allocation was obtained from request_tcp and is released once.
        status(unsafe { (self.release_channel)(&mut raw) })
    }
    pub fn write_data(&self, address: u32, bytes: &mut [u8]) -> Result<(), ApiError> {
        let width = u8::try_from(bytes.len()).map_err(|_| ApiError::InvalidWidth)?;
        check_width(address, width)?;
        // SAFETY: buffer is valid for byteSize and the selected memory class is D:.
        status(unsafe { (self.write)(address, 0, bytes.as_mut_ptr(), i32::from(width)) })
    }
    pub fn read_register(&self, name: &str) -> Result<u64, ApiError> {
        let name = CString::new(name).map_err(|_| ApiError::EmbeddedNul)?;
        let (mut lo, mut hi) = (0, 0);
        // SAFETY: name and both integer outputs live through the call.
        status(unsafe { (self.read_register)(name.as_ptr(), &mut lo, &mut hi) })?;
        Ok((u64::from(hi) << 32) | u64::from(lo))
    }
    pub fn write_register(&self, name: &str, value: u64) -> Result<(), ApiError> {
        let name = CString::new(name).map_err(|_| ApiError::EmbeddedNul)?;
        // SAFETY: name is NUL-terminated and both halves are passed by value.
        status(unsafe { (self.write_register)(name.as_ptr(), value as u32, (value >> 32) as u32) })
    }
    pub fn execution_breakpoint(&self, address: u32, enabled: bool) -> Result<(), ApiError> {
        // SAFETY: P: memory class and one execution address. Bit 8 clears only
        // the selected program breakpoint; no user command text reaches the DLL.
        status(unsafe { (self.breakpoint)(address, 1, if enabled { 1 } else { 0x101 }, 1) })
    }
    pub fn configure(&self, key: &str, value: &str) -> Result<(), ApiError> {
        let key = CString::new(key).map_err(|_| ApiError::EmbeddedNul)?;
        let value = CString::new(value).map_err(|_| ApiError::EmbeddedNul)?;
        // SAFETY: both terminated byte strings live through this call.
        status(unsafe { (self.config)(key.as_ptr(), value.as_ptr()) })
    }
    pub fn initialize(&self) -> Result<(), ApiError> {
        action(self.init)
    }
    pub fn attach(&self, device: i32) -> Result<(), ApiError> {
        // SAFETY: the integer device specifier is passed by value.
        status(unsafe { (self.attach)(device) })
    }
    pub fn exit(&self) -> Result<(), ApiError> {
        action(self.exit)
    }
    pub fn go(&self) -> Result<(), ApiError> {
        action(self.go)
    }
    pub fn halt(&self) -> Result<(), ApiError> {
        action(self.halt)
    }
    pub fn step(&self) -> Result<(), ApiError> {
        action(self.step)
    }
    pub fn reset(&self) -> Result<(), ApiError> {
        action(self.reset)
    }
    /// This fixed ABI accepts 32-bit byte addresses in the data address space.
    pub fn read_data(&self, address: u32, width: u8) -> Result<Vec<u8>, ApiError> {
        check_width(address, width)?;
        let mut bytes = vec![0; usize::from(width)];
        // SAFETY: the buffer covers exactly byteSize. Only a successful call publishes it.
        status(unsafe { (self.read)(address, 0, bytes.as_mut_ptr(), i32::from(width)) })?;
        Ok(bytes)
    }
    pub fn state(&self) -> Result<i32, ApiError> {
        let mut result = 0;
        // SAFETY: the library may fill one writable C int. Read it only after success.
        status(unsafe { (self.state)(&mut result) })?;
        Ok(result)
    }
}
fn check_width(address: u32, width: u8) -> Result<(), ApiError> {
    if !matches!(width, 1 | 2 | 4 | 8) || address.checked_add(u32::from(width) - 1).is_none() {
        return Err(ApiError::InvalidWidth);
    }
    Ok(())
}
fn action(call: Action) -> Result<(), ApiError> {
    // SAFETY: this private helper receives only the bound, live DLL's no-argument functions.
    status(unsafe { call() })
}
fn status(value: i32) -> Result<(), ApiError> {
    if value == 0 {
        Ok(())
    } else {
        Err(ApiError::Status(value))
    }
}
