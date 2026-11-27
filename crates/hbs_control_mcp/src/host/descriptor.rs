//! The security descriptor of the conversation's pipe (contract 59, 6.3): a protected DACL with
//! one entry that allows this process's user, so no other user (and no service account) opens
//! the pipe. The user is the process token's user.

use crate::pipe::os_error;
use std::ffi::c_void;
use std::io;
use std::mem::size_of;
use std::os::windows::io::{FromRawHandle, OwnedHandle};
use windows::Win32::Foundation::{ERROR_INSUFFICIENT_BUFFER, HANDLE};
use windows::Win32::Security::{
    ACCESS_ALLOWED_ACE, ACL, ACL_REVISION, AddAccessAllowedAce, GetLengthSid, GetTokenInformation,
    InitializeAcl, InitializeSecurityDescriptor, IsValidSid, PSECURITY_DESCRIPTOR, PSID,
    SE_DACL_PROTECTED, SECURITY_ATTRIBUTES, SECURITY_DESCRIPTOR, SetSecurityDescriptorControl,
    SetSecurityDescriptorDacl, TOKEN_QUERY, TOKEN_USER, TokenUser,
};
use windows::Win32::Storage::FileSystem::{FILE_GENERIC_READ, FILE_GENERIC_WRITE};
use windows::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};

/// `SECURITY_DESCRIPTOR_REVISION` of winnt.h (its constant is in a `windows` module this crate
/// does not turn on).
const SECURITY_DESCRIPTOR_REVISION: u32 = 1;

/// What the one entry allows: reading and writing the pipe (the server's open), not more.
const USER_ACCESS: u32 = FILE_GENERIC_READ.0 | FILE_GENERIC_WRITE.0;

/// This process's user: the `TOKEN_USER` of its token, which holds the SID.
pub(crate) struct TokenUserSid {
    // u64 elements keep the buffer aligned for TOKEN_USER.
    buffer: Vec<u64>,
}

impl TokenUserSid {
    pub(crate) fn of_this_process() -> io::Result<TokenUserSid> {
        let mut token = HANDLE::default();
        // SAFETY: the pseudo handle of this process needs no closing; `token` receives a new
        // handle that OwnedHandle then owns.
        unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) }
            .map_err(os_error)?;
        // SAFETY: the token handle was just returned to this call and is owned by nothing else.
        let token = unsafe { OwnedHandle::from_raw_handle(token.0) };
        let token = HANDLE(std::os::windows::io::AsRawHandle::as_raw_handle(&token));
        let mut length = 0_u32;
        // SAFETY: a size query with no buffer; the call writes only `length`.
        let sized = unsafe { GetTokenInformation(token, TokenUser, None, 0, &mut length) };
        match sized {
            Err(error) if error.code() == ERROR_INSUFFICIENT_BUFFER.to_hresult() => {}
            Err(error) => return Err(os_error(error)),
            Ok(()) => return Err(io::Error::other("the token's user has no size")),
        }
        let mut buffer = vec![0_u64; (length as usize).div_ceil(size_of::<u64>())];
        let capacity = u32::try_from(buffer.len() * size_of::<u64>())
            .map_err(|_| io::Error::other("the token's user is too large"))?;
        // SAFETY: the buffer holds `capacity` writable bytes, aligned for TOKEN_USER.
        unsafe {
            GetTokenInformation(
                token,
                TokenUser,
                Some(buffer.as_mut_ptr().cast::<c_void>()),
                capacity,
                &mut length,
            )
        }
        .map_err(os_error)?;
        let user = TokenUserSid { buffer };
        // SAFETY: the SID points into the buffer the call filled.
        if !unsafe { IsValidSid(user.sid()) }.as_bool() {
            return Err(io::Error::other("the token's user SID is not valid"));
        }
        Ok(user)
    }

    /// The SID; valid while `self` lives.
    pub(crate) fn sid(&self) -> PSID {
        // SAFETY: the buffer was filled by GetTokenInformation(TokenUser) and starts with a
        // TOKEN_USER whose SID points into the same buffer.
        unsafe { (*self.buffer.as_ptr().cast::<TOKEN_USER>()).User.Sid }
    }
}

/// The security attributes of the pipe and the storage they point into. Kept alive until the
/// pipe is made.
pub(crate) struct UserOnly {
    // u32 elements keep the ACL aligned as the system wants. The entry holds a copy of the SID.
    _acl: Vec<u32>,
    _descriptor: Box<SECURITY_DESCRIPTOR>,
    attributes: SECURITY_ATTRIBUTES,
}

impl UserOnly {
    pub(crate) fn new() -> io::Result<UserOnly> {
        let user = TokenUserSid::of_this_process()?;
        // SAFETY: the SID is valid (checked when it was read).
        let sid_length = unsafe { GetLengthSid(user.sid()) } as usize;
        let acl_length =
            size_of::<ACL>() + size_of::<ACCESS_ALLOWED_ACE>() - size_of::<u32>() + sid_length;
        let mut acl = vec![0_u32; acl_length.div_ceil(size_of::<u32>())];
        let acl_bytes = u32::try_from(acl.len() * size_of::<u32>())
            .map_err(|_| io::Error::other("the ACL is too large"))?;
        let acl_pointer = acl.as_mut_ptr().cast::<ACL>();
        // SAFETY: the buffer holds `acl_bytes` writable bytes, aligned for an ACL.
        unsafe { InitializeAcl(acl_pointer, acl_bytes, ACL_REVISION) }.map_err(os_error)?;
        // SAFETY: the ACL was initialized with room for one allowed entry of this SID.
        unsafe { AddAccessAllowedAce(acl_pointer, ACL_REVISION, USER_ACCESS, user.sid()) }
            .map_err(os_error)?;
        let mut descriptor = Box::<SECURITY_DESCRIPTOR>::default();
        let pointer = PSECURITY_DESCRIPTOR((&raw mut *descriptor).cast::<c_void>());
        // SAFETY: the descriptor is a writable SECURITY_DESCRIPTOR that lives in the box.
        unsafe { InitializeSecurityDescriptor(pointer, SECURITY_DESCRIPTOR_REVISION) }
            .map_err(os_error)?;
        // SAFETY: the descriptor and the ACL both live in `UserOnly` while it is used.
        unsafe { SetSecurityDescriptorDacl(pointer, true, Some(acl_pointer), false) }
            .map_err(os_error)?;
        // SAFETY: the descriptor was initialized above; no entry is inherited from above it.
        unsafe { SetSecurityDescriptorControl(pointer, SE_DACL_PROTECTED, SE_DACL_PROTECTED) }
            .map_err(os_error)?;
        let attributes = SECURITY_ATTRIBUTES {
            nLength: size_of::<SECURITY_ATTRIBUTES>() as u32,
            lpSecurityDescriptor: pointer.0,
            bInheritHandle: false.into(),
        };
        Ok(UserOnly {
            _acl: acl,
            _descriptor: descriptor,
            attributes,
        })
    }

    pub(crate) fn attributes(&self) -> &SECURITY_ATTRIBUTES {
        &self.attributes
    }
}
