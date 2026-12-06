//! Package UXR-L1: the findings the descriptor loader writes itself are pairs (`ux.md` 13.1).

use hbs_catalog::PartProblem;
use hbs_files::{PackPlaces, load_registry_with_drivers};
use hbs_schema::language::Language::{English, Korean};

use crate::support::{english_prose, remove, scratch, write};

const VENDOR: &str = include_str!("../../../../fixtures/s3/descriptors/vendor.driver.toml");

/// A key that both the manifest's `[[driver]]` and the descriptor declare gives a `key-conflict`
/// finding in each file, through the real load. Each is said in Korean with no English prose,
/// and its English is the words of before. Catches a finding made with one text for both
/// languages (`translation: None`, the Korean showing the English sentence) and a Korean
/// template reverted to the English one.
#[test]
fn the_loaders_key_conflicts_are_said_in_each_language() {
    let (root, place) = scratch("uxr-descriptor-words");
    let folder = place.join("acme.relay8");
    let manifest = "id = \"acme.relay8\"\nversion = \"1.0.0\"\nhost_api = \"^1\"\nlicense = \"MIT\"\nfiles = [\"pack.toml\", \"relay.driver.toml\"]\n[[driver]]\nid = \"acme.relay8\"\nimplements = [\"relay@1\"]\ngroups = []\ntransports = [\"serial\"]\ndescriptor = \"relay.driver.toml\"\nidentify = \"none\"\n";
    write(&folder.join("pack.toml"), manifest);
    write(&folder.join("relay.driver.toml"), VENDOR);
    let places = PackPlaces {
        product: Some(hbs_files::fixtures::product_place()),
        user: None,
        project: Some(place),
    };
    let loaded = load_registry_with_drivers(&places, None, &[]);
    let part = loaded
        .parts
        .packs
        .iter()
        .find(|part| part.folder == "acme.relay8")
        .unwrap();
    let mut said = Vec::new();
    for problem in &part.problems {
        let diagnostics = match problem {
            PartProblem::Manifest { diagnostics, .. } => diagnostics,
            PartProblem::Findings { diagnostics, .. } => diagnostics,
            _ => continue,
        };
        for diagnostic in diagnostics {
            assert_eq!(diagnostic.kind.0, "key-conflict");
            let korean = diagnostic.message_in(Korean);
            assert_ne!(korean, diagnostic.message_in(English));
            assert_eq!(english_prose(korean, &[]), None, "{korean}");
            said.push(diagnostic.message_in(English).to_owned());
        }
    }
    said.sort();
    assert_eq!(
        said,
        [
            "identify belongs to descriptor relay.driver.toml",
            "identify is also declared by pack.toml",
        ]
    );
    remove(&root);
}
