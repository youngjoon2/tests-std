use crate::read::{StoreError, StoreRoot};
use crate::write::*;

#[test]
fn every_host_operation_reports_its_stage_instead_of_succeeding() {
    let root = StoreRoot::new(std::path::PathBuf::from(r"C:\EXAMPLE\store")).unwrap();
    assert!(matches!(
        MachineStore::open_writer(root.clone()),
        Err(StoreError::NotInThisStage {
            operation: "open_writer"
        })
    ));
    let store = MachineStore { root };
    let entry = crate::fixtures::trust_record().entries.remove(0);
    let owner = crate::fixtures::owner();
    let channel = crate::fixtures::channel();
    let key = crate::fixtures::device_key();
    let lock = DeviceLock {
        key: key.clone(),
        owner: owner.clone(),
    };
    let result = crate::fixtures::conformance();
    let operations = [
        ("enable_pack", store.enable_pack(entry.clone())),
        (
            "disable_pack",
            store.disable_pack(&entry.pack, entry.version, entry.place),
        ),
        (
            "read_conformance",
            store.read_conformance(&result.key).map(|_| ()),
        ),
        ("record_conformance", store.record_conformance(result)),
        (
            "read_permit",
            store.read_permit(&crate::fixtures::permit().id).map(|_| ()),
        ),
        ("device_locks", store.device_locks().map(|_| ())),
        (
            "record_intent",
            store.record_intent(channel.clone(), &owner, IntentKind::Energize),
        ),
        (
            "settle_channel",
            store.settle_channel(&channel, &owner, Settled::Confirmed),
        ),
        ("finish_image", store.finish_image(&channel, &owner)),
        ("survivors", store.survivors().map(|_| ())),
    ];
    for (operation, result) in operations {
        assert_eq!(result, Err(StoreError::NotInThisStage { operation }));
    }
    assert_eq!(
        store.acquire_device(key, owner, &[]),
        Err(LockError::Store(StoreError::NotInThisStage {
            operation: "acquire_device"
        }))
    );
    assert_eq!(
        store.release_device(&lock),
        Err(LockError::Store(StoreError::NotInThisStage {
            operation: "release_device"
        }))
    );
}
