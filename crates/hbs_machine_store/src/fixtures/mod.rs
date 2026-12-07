//! Hand-made contract 51 values. Writers use the product transaction and never touch a
//! real app-data place. The caller must supply its test root under target/.

use hbs_bench::{IdentityState, ReportedIdentity, Version};
use hbs_catalog::PackPlace;
use hbs_schema::fixtures::{digest, name, type_name};

use crate::read::{StoreError, StoreRoot, TrustEntry, TrustRecord};
use crate::write::{
    AdapterOwner, CapabilityLevel, ChannelKey, ConformanceKey, ConformanceLevel, ConformanceResult,
    DeviceKey, Owner, Permit, PermitBinding, PermitIdentity, ProcessIdentity,
};

pub fn trust_record() -> TrustRecord {
    TrustRecord {
        entries: vec![TrustEntry {
            pack: type_name("example.device"),
            version: Version {
                major: 1,
                minor: 0,
                patch: 0,
            },
            place: PackPlace::Project,
            digest: digest('a'),
            development_folder: None,
            listed_files: None,
            interpreter: None,
        }],
    }
}

/// One exact project admission. User-place copies need their own admission.
pub fn trust_demo_v2() -> TrustRecord {
    TrustRecord {
        entries: vec![TrustEntry {
            pack: type_name("demo"),
            version: Version {
                major: 0,
                minor: 2,
                patch: 0,
            },
            place: PackPlace::Project,
            digest: hbs_catalog::fixtures::digest_demo_pack_v2(),
            development_folder: None,
            listed_files: None,
            interpreter: None,
        }],
    }
}

pub fn conformance() -> ConformanceResult {
    ConformanceResult {
        key: ConformanceKey {
            pack: type_name("example.device"),
            version: Version {
                major: 1,
                minor: 0,
                patch: 0,
            },
            pack_digest: digest('a'),
            driver: type_name("example.driver"),
        },
        capabilities: vec![CapabilityLevel {
            capability: name("output"),
            level: ConformanceLevel::SelfSimulation,
        }],
    }
}

pub fn permit() -> Permit {
    Permit {
        id: name("example_permit"),
        binding: PermitBinding {
            safety_digest: digest('b'),
            bench: name("example_bench"),
            profile: name("example_profile"),
            identities: vec![PermitIdentity {
                device: name("supply"),
                state: IdentityState::Matched,
                reported: ReportedIdentity::Fields(vec![("serial".into(), "EXAMPLE0001".into())]),
            }],
            test_bundle: None,
        },
        expires_utc: 2_000_000_000,
        without_watchdog: false,
    }
}

pub fn owner() -> Owner {
    Owner {
        session: "EXAMPLE_SESSION".into(),
        engine: ProcessIdentity {
            pid: 100,
            created: 1000,
        },
        adapters: vec![AdapterOwner {
            process: ProcessIdentity {
                pid: 101,
                created: 1001,
            },
            eof_finish_millis: Some(5000),
        }],
    }
}

pub fn device_key() -> DeviceKey {
    DeviceKey("tcp:192.0.2.1:1234".into())
}

pub fn recovery_plan() -> crate::write::RecoveryPlan {
    crate::write::RecoveryPlan {
        type_id: hbs_schema::fixtures::type_id("supply", 1),
        position: None,
        open_target: vec![(name("bus"), "3".into())],
        address: device_key(),
        unit: None,
        driver: type_name("example.supply"),
        expected: vec![(name("serial"), "EXAMPLE0001".into())],
        profile: name("example_profile"),
        revision: 1,
        actions: vec![crate::write::RecoveryAction {
            order: 0,
            target: name("off"),
            delay_ms: 0,
            grace_ms: 0,
        }],
    }
}

pub fn channel() -> ChannelKey {
    ChannelKey {
        bench: name("example_bench"),
        device: name("supply"),
        endpoint: name("output"),
        channel: "1".into(),
        role: name("main"),
    }
}

pub fn write_trust(root: &StoreRoot, record: &TrustRecord) -> Result<(), StoreError> {
    crate::storage::transaction(root, crate::format::FileKind::Trust, |data| {
        *data = crate::codec::Data::Trust(record.clone());
        Ok(())
    })
}

pub fn write_permit(root: &StoreRoot, permit: &Permit) -> Result<(), StoreError> {
    crate::storage::transaction(root, crate::format::FileKind::Permits, |data| {
        let crate::codec::Data::Permits(entries) = data else {
            return Err(crate::storage::wrong_kind(
                root,
                crate::format::FileKind::Permits,
            ));
        };
        if let Some(existing) = entries.iter_mut().find(|entry| entry.id == permit.id) {
            *existing = permit.clone();
        } else {
            entries.push(permit.clone());
        }
        Ok(())
    })
}
