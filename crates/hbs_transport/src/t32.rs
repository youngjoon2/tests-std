//! Fixed TRACE32 ABI entry points, kept alive by the selected library handle.
use std::{ffi::CString, os::windows::ffi::OsStrExt, path::Path};
use windows::{
    Win32::{
        Foundation::{FreeLibrary, HMODULE},
        System::LibraryLoader::{
            GetProcAddress, LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR, LOAD_LIBRARY_SEARCH_SYSTEM32,
            LoadLibraryExW,
        },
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
pub struct RemoteApi {
    config: Config,
    init: Action,
    attach: Attach,
    exit: Action,
    go: Action,
    halt: Action,
    state: State,
    _module: Module,
}
impl RemoteApi {
    /// # Safety
    /// The user has selected and trusted this DLL and its dependencies. Exported
    /// functions must have the documented Remote API for C signatures.
    pub unsafe fn load_trusted(path: &Path) -> Result<Self, ApiError> {
        if !path.is_absolute() {
            return Err(ApiError::RelativePath);
        }
        let mut wide: Vec<_> = path.as_os_str().encode_wide().collect();
        if wide.contains(&0) {
            return Err(ApiError::EmbeddedNul);
        }
        wide.push(0);
        // SAFETY: absolute terminated path. Dependent libraries are restricted to its own directory and System32.
        let module = Module(
            unsafe {
                LoadLibraryExW(
                    PCWSTR(wide.as_ptr()),
                    None,
                    LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR | LOAD_LIBRARY_SEARCH_SYSTEM32,
                )
            }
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
            config: entry!("T32_Config", Config),
            init: entry!("T32_Init", Action),
            attach: entry!("T32_Attach", Attach),
            exit: entry!("T32_Exit", Action),
            go: entry!("T32_Go", Action),
            halt: entry!("T32_Break", Action),
            state: entry!("T32_GetState", State),
            _module: module,
        })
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
    pub fn state(&self) -> Result<i32, ApiError> {
        let mut result = 0;
        // SAFETY: the library may fill one writable C int. Read it only after success.
        status(unsafe { (self.state)(&mut result) })?;
        Ok(result)
    }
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
