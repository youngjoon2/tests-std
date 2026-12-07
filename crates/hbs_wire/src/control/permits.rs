//! `permit.manage` (contract change UXR-C4, package UXR-W3I, `hbs_wire.md` "UXR-C4"): this PC's
//! unattended permits listed, and one revoked. Issuing stays `bench.permit`'s.
use super::DeviceIdentity;
use crate::Known;

spelling_table!(PermitOperation, 2, {List => "list", Revoke => "revoke"});

/// The `data.detail` of the refusal of a `revoke` whose id the permit file does not hold (kind
/// `invalid_request`); nothing was written.
pub const PERMIT_UNKNOWN: &str = "permit_unknown";

/// The request: `operation, permit?`. `permit` is the id a `revoke` takes; the host refuses a
/// `list` that carries one, a `revoke` without one and an operation it does not know.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PermitAction {
    pub operation: Known<PermitOperation>,
    pub permit: Option<String>,
}

/// A device a permit binds and the identity state stored for it (its spelling, never the
/// identity values the device reported).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PermitDevice {
    pub device: String,
    pub identity: Known<DeviceIdentity>,
}

/// One permit of the permit file, in the file's order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PermitEntry {
    pub permit: String,
    pub bench: String,
    pub profile: String,
    pub devices: Vec<PermitDevice>,
    /// The stored expiry, UTC seconds.
    pub expires_utc: i64,
    /// Whether the expiry had passed when the answer was made (`listed_utc >= expires_utc`); there
    /// exactly when the answer has `listed_utc`.
    pub expired: Option<bool>,
    /// The test bundle digest (`sha256:` and 64 lowercase hexadecimal digits) the permit binds.
    pub test_bundle: Option<String>,
    pub without_watchdog: bool,
}

/// The answer: `listed_utc?, permits, revoked?`. `listed_utc` is the host's UTC second when it
/// made the answer; without it no entry says whether it has expired. `revoked` is the id a
/// `revoke` removed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PermitReport {
    pub listed_utc: Option<i64>,
    pub permits: Vec<PermitEntry>,
    pub revoked: Option<String>,
}
