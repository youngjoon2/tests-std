//! Contract 34r: product adapter runtime. Classifications, spellings and constants are live;
//! serving, EOF safety and the common monotonic clock are filled by S3-N5b.

mod classification;
mod device;
mod runtime;
mod startup;

pub use classification::{DispatchPriority, intake, policy, priority};
pub use device::{
    CallOutput, Device, DeviceControl, DeviceError, DriverOutput, ReturnedValue, SafeItemOutcome,
    StreamSample,
};
pub use runtime::{
    AdapterError, AdapterExit, AdapterIdentity, AdapterLimits, SafeScope, SavedPlans, Stamp, serve,
    stamp, watch_eof,
};
pub use startup::reject_initialize;

/// Product defaults, not environment or user settings. These bounds are declared in the
/// initialized reply; the host independently checks its computed safety plan against them.
pub const EOF_DEADLINE_MS: u64 = 5_000;
pub const LATENCY_BOUND_MS: u64 = 100;
pub const PRODUCT_LIMITS: AdapterLimits = AdapterLimits {
    eof_deadline_ms: EOF_DEADLINE_MS,
    latency_bound_ms: LATENCY_BOUND_MS,
};
/// Bounds on retained work. A full lossless queue ends serving and starts saved safety.
pub const MAX_DEVICES: usize = 16;
pub const MAX_SAFE_ITEMS_PER_DEVICE: usize = 128;
pub const MAX_STREAMS: usize = 8;
pub const DRIVER_OUTPUT_SLOTS: usize = 16;
pub const RECEIVE_RESERVE: usize = 4;
pub const MAX_REPLY_BYTES: usize = 65_536;

/// Test-only executable diagnostic; never a new protocol error kind.
pub const STAGE_DIAGNOSTIC: &str = "hbs-adapter: NotInThisStage";
