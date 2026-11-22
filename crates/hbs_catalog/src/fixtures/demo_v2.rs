//! Expected registry of the second demo pack, assembled from hand declarations.
use super::std_pack::known;
use super::{demo_pack_entry, demo_spin_up, registry_demo, std_pack_entry, units_demo};
use crate::registry::Content;
use crate::{
    DriverSummary, PackEntry, PackPlace, Param, Registry, RegistryProblem, VendorDeclaration,
};
use hbs_schema::{
    Digest,
    fixtures::{name, type_id, type_name},
};

pub const TEXT_DIGESTS_DEMO_V2: &str = include_str!("../../../../fixtures/s3/digests/demo.txt");

pub fn digest_demo_pack_v2() -> Digest {
    known(
        "demo pack v2",
        "sha256:af8f0d56880cf731fc209d50dea50db96a6d910ff1eb2d4b9eddd9d2bcc14f9d",
    )
}

pub fn digest_demo_registry_v2() -> Digest {
    known(
        "demo registry v2",
        "sha256:2d0e15924852a33722af1a1f75c30ccaefa773a3ae776605d3b83b6e4b96d4ca",
    )
}

pub fn demo_pack_entry_v2() -> PackEntry {
    PackEntry {
        version: "0.2.0".into(),
        digest: digest_demo_pack_v2(),
        drivers: vec![DriverSummary {
            id: type_name("demo.fan_ascii"),
            implements: vec![type_id("demo.fan", 1)],
            groups: Vec::new(),
            transports: vec![name("serial"), name("tcp")],
        }],
        ..demo_pack_entry()
    }
}

/// The project-only registry. It does not claim that the user place was read or the pack
/// was admitted. Its type and command declarations have the unchanged first-part bytes.
pub fn registry_demo_v2() -> Registry {
    let first = registry_demo();
    let registry = Registry::assemble_with(Content {
        pack_units: first.pack_units().to_vec(),
        packs: vec![demo_pack_entry_v2(), std_pack_entry()],
        pins: vec![(type_name("demo.fan"), 1)],
        groups: vec![demo_spin_up()],
        problems: vec![RegistryProblem::PlaceNotRead {
            place: PackPlace::User,
        }],
        ..Content::plain(first.types().to_vec(), units_demo())
    });
    match registry.with_vendor(&[vendor_demo_indicator()]) {
        Ok(registry) => registry,
        Err(error) => panic!("demo v2 hand vendor declaration refused: {error:?}"),
    }
}

pub fn vendor_demo_indicator() -> VendorDeclaration {
    VendorDeclaration {
        device_type: type_id("demo.fan", 1),
        vendor: name("demo"),
        action: name("indicator"),
        pack: type_name("demo"),
        driver: type_name("demo.fan_ascii"),
        params: vec![Param {
            name: name("level"),
            value_type: hbs_schema::ValueType::Int,
            limit: None,
            required: false,
            default: Some(hbs_schema::Value::Int(1)),
            primary: false,
            range: Some((hbs_schema::Value::Int(0), hbs_schema::Value::Int(3))),
            filter: None,
            help: None,
        }],
    }
}
