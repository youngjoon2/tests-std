//! Hand values for the second demo pack. Token locations only are found in the text;
//! no TOML, descriptor or template decoder constructs these expectations.
use crate::{CommandEntry, DriverBody, DriverDecl, PackManifest, Version};
use hbs_schema::Spanned;
use hbs_schema::fixtures::{name, type_id, type_name};
use hbs_text::ByteRange;

pub const TEXT_MANIFEST_DEMO_V2: &str =
    include_str!("../../../../fixtures/s3/demo/.hbstudio/packs/demo/pack.toml");
pub const TEXT_DESCRIPTOR_DEMO_FAN: &str =
    include_str!("../../../../fixtures/s3/demo/.hbstudio/packs/demo/fan.driver.toml");
pub const TEXT_PROJECT_DEMO_V2: &str = include_str!("../../../../fixtures/s3/demo/hbstudio.toml");

pub(super) fn token(text: &str, written: &str, occurrence: usize) -> ByteRange {
    let Some((start, _)) = text.match_indices(written).nth(occurrence) else {
        panic!("demo v2 hand fixture token absent: {written} #{occurrence}");
    };
    ByteRange {
        start,
        end: start + written.len(),
    }
}

fn written(value: &str, occurrence: usize) -> Spanned<String> {
    Spanned {
        value: value.into(),
        range: token(TEXT_MANIFEST_DEMO_V2, &format!("\"{value}\""), occurrence),
    }
}

pub fn manifest_demo_v2() -> PackManifest {
    PackManifest {
        version: Version {
            major: 0,
            minor: 2,
            patch: 0,
        },
        files: vec![
            written("pack.toml", 0),
            written("types/fan.type.toml", 0),
            written("commands/fan.hbt", 0),
            written("fan.driver.toml", 0),
        ],
        types: vec![written("types/fan.type.toml", 1)],
        commands: vec![CommandEntry::Group {
            id: written("demo.spin_up@1", 0),
            file: written("commands/fan.hbt", 1),
        }],
        command_vectors: None,
        command_set: None,
        drivers: vec![DriverDecl {
            test_peer: None,
            id: type_name("demo.fan_ascii"),
            implements: vec![type_id("demo.fan", 1)],
            groups: Vec::new(),
            transports: vec![name("serial"), name("tcp")],
            settings: Vec::new(),
            target: Vec::new(),
            open_effects: Vec::new(),
            identify: None,
            body: DriverBody::Descriptor(written("fan.driver.toml", 1)),
        }],
        ..super::manifest_demo()
    }
}

pub fn project_demo_v2() -> crate::Project {
    let mut project = super::project_demo();
    project.packs[0].version.value = crate::VersionReq::Exact(Version {
        major: 0,
        minor: 2,
        patch: 0,
    });
    project
}
