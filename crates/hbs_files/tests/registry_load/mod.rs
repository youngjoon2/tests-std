//! `load_registry` (`hbs_files.md` 29.1): its stage stub answer, and the bound of nested group
//! calls against the depth of record scopes (`hbs_record.md` 14 #29: the scope depth is not
//! shallower than the call depth).

use std::path::PathBuf;

use hbs_bench::{PackPin, Project, TypePin, VersionReq};
use hbs_catalog::fixtures::std_pack_entry;
use hbs_catalog::{MAX_CALL_DEPTH, PackState, PlaceProblem, RegistryParts};
use hbs_files::fixtures::{example_project, product_place};
use hbs_files::{
    PackPlaces, RunInputs, load_registry, project_pack_place, registry_content_digest,
    run_inputs_digest,
};
use hbs_schema::fixtures::type_name;
use hbs_schema::{Digest, Spanned, TypeName};
use hbs_text::ByteRange;

const _: () = assert!(hbs_record::MAX_SCOPE_DEPTH >= MAX_CALL_DEPTH);

/// Stage stub: whatever the places, the project and the states, no pack, no pin, no place
/// left unread, and the one problem `NotInThisStage`.
#[test]
fn load_registry_answers_its_stage_stub() {
    let places = PackPlaces {
        product: Some(product_place()),
        project: Some(project_pack_place(&example_project())),
    };
    let project = Project {
        packs: vec![PackPin {
            id: type_name("acme.relay8"),
            version: Spanned {
                value: VersionReq::Caret {
                    major: 0,
                    minor: Some(1),
                    patch: None,
                },
                range: ByteRange { start: 0, end: 0 },
            },
        }],
        types: vec![TypePin {
            name: type_name("supply"),
            major: 1,
        }],
    };
    let states: Vec<(TypeName, PackState)> = vec![(std_pack_entry().id, PackState::Enabled)];
    let stub = RegistryParts {
        packs: Vec::new(),
        type_pins: Vec::new(),
        unmatched_pins: Vec::new(),
        not_read: Vec::new(),
        problems: vec![PlaceProblem::NotInThisStage],
    };
    assert_eq!(load_registry(&places, Some(&project), &states), stub);
    let nowhere = PackPlaces {
        product: None,
        project: Some(PathBuf::from("no such place")),
    };
    assert_eq!(load_registry(&nowhere, None, &[]), stub);
}

/// The state of a pack by its id, as `load_registry` takes it.
type States<'s> = &'s [(TypeName, PackState)];
/// The selected packs as `registry_content_digest` takes them.
type Packs<'p> = &'p [(TypeName, String, Digest)];
/// The type pins as `registry_content_digest` takes them.
type Pins<'p> = &'p [(TypeName, u32)];

#[test]
fn the_functions_of_contract_26_have_their_listed_signatures() {
    let _: fn(&PackPlaces, Option<&Project>, States<'_>) -> RegistryParts = load_registry;
    let _: fn(Packs<'_>, Pins<'_>) -> Digest = registry_content_digest;
    let _: for<'i, 'r> fn(&'r RunInputs<'i>) -> Digest = run_inputs_digest;
}
