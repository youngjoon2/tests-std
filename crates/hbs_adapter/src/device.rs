use std::{
    sync::{Arc, mpsc::SyncSender},
    time::Instant,
};

use crate::Stamp;
use hbs_schema::Origin;
use hbs_wire::device::{self, ErrorKind, Outcome, SafeReason};

/// A device error before it becomes the bundle A error object. Raw reply bytes are retained
/// separately; the runtime represents them as hex inside the existing free-text detail.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeviceError {
    pub kind: ErrorKind,
    pub detail: Option<String>,
    pub received: Option<Vec<u8>>,
}

impl DeviceError {
    pub fn spelling(&self) -> &'static str {
        self.kind.as_str()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReturnedValue {
    pub name: String,
    pub value: device::ArgValue,
    pub origin: Origin,
}

/// The runtime supplies the adapter-clock bounds around invoke, not a peer's guessed time.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CallOutput {
    pub outcome: Outcome,
    pub values: Vec<ReturnedValue>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SafeItemOutcome {
    Commanded,
    NotCommanded(SafeReason),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StreamSample {
    pub subscription: String,
    pub earliest: Option<Stamp>,
    pub arrived: Stamp,
    pub origin: Origin,
    pub data: Vec<(String, device::DataValue)>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DriverOutput {
    Sample(StreamSample),
    Tunnel(device::TunnelWrite),
    Log(device::Log),
}

/// Independent control handle: no method may wait on the mutex held by a blocking invoke.
/// Cancellation identifies a call; it does not declare the device safe or retry the call.
pub trait DeviceControl: Send + Sync {
    fn cancel(&self, call: &str) -> Result<(), DeviceError>;
    fn kick(&self, device: &str, deadline: Instant) -> Result<(), DeviceError>;
    fn health(&self, device: &str, deadline: Instant) -> Result<device::HealthDone, DeviceError>;
    /// The standard driver's bridge injects bytes into the memory peer here. No transport
    /// dependency is needed in the runtime. This call must not wait behind a device read.
    fn tunnel_read(&self, input: &device::TunnelRead, deadline: Instant)
    -> Result<(), DeviceError>;
}

/// One adapter's devices, owned by its IO worker. The runtime alone stores/replays safety
/// plans and manages credit. Driver callbacks do not own the RPC connection or stdout.
pub trait Device: Send + 'static {
    fn control(&self) -> Arc<dyn DeviceControl>;
    /// Called once before requests. The sender is bounded by DRIVER_OUTPUT_SLOTS. Overflow
    /// of samples/tunnel bytes is an error; they must not silently disappear.
    fn attach(&mut self, output: SyncSender<DriverOutput>);
    fn open(
        &mut self,
        request: &device::DeviceOpen,
        deadline: Instant,
    ) -> Result<device::DeviceOpened, DeviceError>;
    fn invoke(
        &mut self,
        call: &device::Invoke,
        deadline: Instant,
    ) -> Result<CallOutput, DeviceError>;
    fn safe_item(
        &mut self,
        device: &str,
        item: &device::SafePlanEntry,
        deadline: Instant,
    ) -> SafeItemOutcome;
    fn subscribe(
        &mut self,
        request: &device::Subscribe,
        subscription: &str,
        deadline: Instant,
    ) -> Result<(), DeviceError>;
    fn close(&mut self, device: &str) -> Result<(), DeviceError>;
}
