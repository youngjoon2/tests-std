//! Host-only storage surface. The app cannot name this module (the lead narrows the API
//! policy to allow only `read` and fixture use after this contract row).

use hbs_bench::Version;
use hbs_catalog::PackPlace;
use hbs_schema::{Name, TypeName};

use crate::read::{StoreError, StoreRoot, TrustEntry};
pub use crate::records::{
    AdapterOwner, CapabilityLevel, ChannelKey, ConformanceKey, ConformanceLevel, ConformanceRead,
    ConformanceResult, DeviceKey, DeviceLock, IntentKind, Owner, Permit, PermitBinding,
    PermitIdentity, ProcessIdentity, ProcessLife, ProcessObservation, Settled, Survivor,
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LockError {
    Busy {
        owner: Owner,
    },
    /// Missing or unknown process observations cannot prove that a lock's owner is gone.
    LifeUnknown {
        owner: Owner,
        observations: Vec<ProcessObservation>,
    },
    OwnerChanged {
        current: Option<Owner>,
    },
    Store(StoreError),
}

pub struct MachineStore {
    pub(crate) root: StoreRoot,
}

impl MachineStore {
    pub fn open_writer(_root: StoreRoot) -> Result<Self, StoreError> {
        stage("open_writer")
    }

    pub fn enable_pack(&self, _entry: TrustEntry) -> Result<(), StoreError> {
        let _ = &self.root;
        stage("enable_pack")
    }

    pub fn disable_pack(
        &self,
        _pack: &TypeName,
        _version: Version,
        _place: PackPlace,
    ) -> Result<(), StoreError> {
        stage("disable_pack")
    }

    pub fn read_conformance(
        &self,
        _current: &ConformanceKey,
    ) -> Result<Option<ConformanceRead>, StoreError> {
        stage("read_conformance")
    }

    pub fn record_conformance(&self, _result: ConformanceResult) -> Result<(), StoreError> {
        stage("record_conformance")
    }

    pub fn read_permit(&self, _id: &Name) -> Result<Option<Permit>, StoreError> {
        stage("read_permit")
    }

    pub fn device_locks(&self) -> Result<Vec<DeviceLock>, StoreError> {
        stage("device_locks")
    }

    pub fn acquire_device(
        &self,
        _key: DeviceKey,
        _owner: Owner,
        _observations: &[ProcessObservation],
    ) -> Result<DeviceLock, LockError> {
        stage("acquire_device").map_err(LockError::Store)
    }

    pub fn release_device(&self, _lock: &DeviceLock) -> Result<(), LockError> {
        stage("release_device").map_err(LockError::Store)
    }

    /// This must succeed before the host sends a command that can energize or change an image.
    pub fn record_intent(
        &self,
        _channel: ChannelKey,
        _owner: &Owner,
        _intent: IntentKind,
    ) -> Result<(), StoreError> {
        stage("record_intent")
    }

    /// Clears only an energize intent at the best available safety evidence. It never clears
    /// an interrupted image operation's unknown image state.
    pub fn settle_channel(
        &self,
        _channel: &ChannelKey,
        _owner: &Owner,
        _level: Settled,
    ) -> Result<(), StoreError> {
        stage("settle_channel")
    }

    /// Only the host's successful completion of that image operation clears its intent.
    pub fn finish_image(&self, _channel: &ChannelKey, _owner: &Owner) -> Result<(), StoreError> {
        stage("finish_image")
    }

    pub fn survivors(&self) -> Result<Vec<Survivor>, StoreError> {
        stage("survivors")
    }
}

fn stage<T>(operation: &'static str) -> Result<T, StoreError> {
    Err(StoreError::NotInThisStage { operation })
}
