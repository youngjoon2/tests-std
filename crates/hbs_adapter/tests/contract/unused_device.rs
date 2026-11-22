use hbs_adapter::{CallOutput, Device, DeviceControl, DeviceError, DriverOutput, SafeItemOutcome};
use hbs_wire::device;
use std::{
    sync::{Arc, mpsc::SyncSender},
    time::Instant,
};

pub(super) struct UnusedDevice;

impl Device for UnusedDevice {
    fn control(&self) -> Arc<dyn DeviceControl> {
        panic!("stage called control")
    }
    fn attach(&mut self, _: SyncSender<DriverOutput>) {
        panic!("stage attached outputs")
    }
    fn open(
        &mut self,
        _: &device::DeviceOpen,
        _: Instant,
    ) -> Result<device::DeviceOpened, DeviceError> {
        panic!("stage opened a device")
    }
    fn invoke(&mut self, _: &device::Invoke, _: Instant) -> Result<CallOutput, DeviceError> {
        panic!("stage invoked a device")
    }
    fn safe_item(&mut self, _: &str, _: &device::SafePlanEntry, _: Instant) -> SafeItemOutcome {
        panic!("stage commanded safety")
    }
    fn subscribe(&mut self, _: &device::Subscribe, _: &str, _: Instant) -> Result<(), DeviceError> {
        panic!("stage subscribed")
    }
    fn close(&mut self, _: &str) -> Result<(), DeviceError> {
        panic!("stage closed a device")
    }
}
