//! `load_registry` (`hbs_files.md` 29.1, 29.5) over the repository: the product place with the
//! std pack alone, with the example project and with the demo project, each against the
//! hand-made parts and registries of `hbs_catalog::fixtures` and the content digests of
//! `registry.txt` and `demo.txt`. And the bound of nested group calls against the depth of
//! record scopes (`hbs_record.md` 14 #29), the signatures of contract 26, and the excerpt of
//! each load problem from the bytes it carries (16.1, contract change S2-C4). The cases of each
//! step of 29.1 are in `load_cases`.

use hbs_bench::Project;
use hbs_bench::fixtures::{project_demo, project_example};
use hbs_catalog::fixtures::{
    TEXT_DEMO_FAN_TYPE, TEXT_DIGESTS_REGISTRY, TEXT_STD_CAN, TEXT_STD_CONSOLE, TEXT_STD_DEBUGGER,
    TEXT_STD_RAW, TEXT_STD_RELAY, TEXT_STD_SUPPLY, digest_demo_fan_type, digest_demo_pack,
    digest_demo_registry, digest_example_registry, digest_std_can, digest_std_console,
    digest_std_debugger, digest_std_pack, digest_std_raw, digest_std_registry, digest_std_relay,
    digest_std_supply, registry_demo, std_registry,
};
use hbs_catalog::{
    CommandId, DriverSummary, GroupFilePart, MAX_CALL_DEPTH, ManifestPart, PackPart, PackPlace,
    PackState, PartProblem, PinFit, Registry, RegistryParts, TypeFilePart,
};
use hbs_files::fixtures::{
    assert_archived_registry, demo_project, example_project, frozen_product_place,
};
use hbs_files::{
    Excerpt, PackPlaces, RunInputs, TomlError, excerpt, load_registry, parse_toml,
    project_pack_place, registry_content_digest, run_inputs_digest,
};
use hbs_schema::fixtures::{name, type_id, type_name};
use hbs_schema::{
    Diagnostic, DiagnosticData, DiagnosticKind, Digest, Layer, Severity, TypeName, UnitTable,
};
use hbs_script::fixtures::{TEXT_DEMO_SPIN_UP, digest_demo_spin_up};
use hbs_text::ByteRange;

use crate::support::digest_blocks;

const _: () = assert!(hbs_record::MAX_SCOPE_DEPTH >= MAX_CALL_DEPTH);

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

/// A type file part as the loader makes it: the path as the manifest lists it, the digest, the
/// tree of its bytes and its text.
fn type_file(file: &str, text: &str, digest: Digest) -> TypeFilePart {
    TypeFilePart {
        file: file.to_owned(),
        digest,
        tree: crate::support::toml(text.as_bytes()),
        text: text.to_owned(),
    }
}

/// The std pack in the product place as `packs/std/` holds it: the bytes of the product pack
/// table, so `Product` (contract change S3-CS).
fn std_part() -> PackPart {
    PackPart {
        place: PackPlace::Product,
        folder: "std".to_owned(),
        manifest: Some(ManifestPart {
            csv_map: None,
            id: type_name("std"),
            version: "0.3.0".to_owned(),
            license: "LicenseRef-hbstudio".to_owned(),
            has_program_driver: false,
            code_commands: Vec::new(),
            drivers: Vec::new(),
        }),
        state: PackState::ProductUnverified,
        digest: Some(digest_std_pack()),
        pin: PinFit::NotPinned,
        types: vec![
            type_file(
                "types/supply.type.toml",
                TEXT_STD_SUPPLY,
                digest_std_supply(),
            ),
            type_file("types/relay.type.toml", TEXT_STD_RELAY, digest_std_relay()),
            type_file(
                "types/debugger.type.toml",
                TEXT_STD_DEBUGGER,
                digest_std_debugger(),
            ),
            type_file(
                "types/console.type.toml",
                TEXT_STD_CONSOLE,
                digest_std_console(),
            ),
            type_file("types/can.type.toml", TEXT_STD_CAN, digest_std_can()),
            type_file("types/raw.type.toml", TEXT_STD_RAW, digest_std_raw()),
        ],
        groups: Vec::new(),
        problems: Vec::new(),
    }
}

/// The value of a block of `registry.txt`.
fn registry_block(label: &str) -> Digest {
    let blocks = digest_blocks(TEXT_DIGESTS_REGISTRY);
    match blocks.into_iter().find(|block| block.label == label) {
        Some(block) => block.digest,
        None => panic!("no block `{label}` in registry.txt"),
    }
}

/// The registry content digest of a built registry, from its selected packs and its pins, as
/// the snapshot's supplier computes it (`hbs_catalog.md` 23.8).
fn content(registry: &Registry) -> Digest {
    let packs: Vec<(TypeName, String, Digest)> = registry
        .packs()
        .iter()
        .filter(|pack| pack.selected)
        .map(|pack| (pack.id.clone(), pack.version.clone(), pack.digest.clone()))
        .collect();
    registry_content_digest(&packs, registry.pins())
}

/// The product place alone, without a project and without a user place: the std pack's part,
/// the user place not read, no problem; built, the registry of `std_registry()` with the
/// content digest of `registry std`.
#[test]
fn the_product_place_alone_gives_the_std_registry() {
    let places = PackPlaces {
        product: Some(frozen_product_place()),
        user: None,
        project: None,
    };
    let parts = load_registry(&places, None, &[]);
    assert_eq!(
        parts,
        RegistryParts {
            packs: vec![std_part()],
            vendor: Vec::new(),
            type_pins: Vec::new(),
            unmatched_pins: Vec::new(),
            not_read: vec![PackPlace::User],
            problems: Vec::new(),
        }
    );
    let registry = Registry::build(parts, UnitTable::product());
    assert_archived_registry(&registry, std_registry());
    assert_eq!(content(&registry), digest_std_registry());
}

/// The example project: the std pack and `acme.relay8` (one descriptor driver, no code, not
/// enabled, pinned and fitting), the five `[type]` pins; built, the content digest of
/// `registry example`.
#[test]
fn the_example_project_gives_the_std_pack_and_acme_relay8() {
    let places = PackPlaces {
        product: Some(frozen_product_place()),
        user: None,
        project: Some(project_pack_place(&example_project())),
    };
    let parts = load_registry(&places, Some(&project_example()), &[]);
    let relay8 = PackPart {
        place: PackPlace::Project,
        folder: "acme.relay8".to_owned(),
        manifest: Some(ManifestPart {
            csv_map: None,
            id: type_name("acme.relay8"),
            version: "0.1.0".to_owned(),
            license: "MIT".to_owned(),
            has_program_driver: false,
            code_commands: Vec::new(),
            drivers: vec![DriverSummary {
                id: type_name("acme.relay8"),
                implements: vec![type_id("relay", 1)],
                groups: vec![name("readback")],
                transports: vec![name("serial")],
            }],
        }),
        state: PackState::NotEnabled,
        digest: Some(registry_block("pack acme.relay8 0.1.0")),
        pin: PinFit::Fits,
        types: Vec::new(),
        groups: Vec::new(),
        problems: Vec::new(),
    };
    let pins = ["supply", "relay", "debugger", "console", "can"]
        .map(|name| (type_name(name), 1))
        .to_vec();
    assert_eq!(
        parts,
        RegistryParts {
            packs: vec![std_part(), relay8],
            vendor: Vec::new(),
            type_pins: pins,
            unmatched_pins: Vec::new(),
            not_read: vec![PackPlace::User],
            problems: Vec::new(),
        }
    );
    assert_eq!(registry_block("pack std 0.3.0"), digest_std_pack());
    let registry = Registry::build(parts, UnitTable::product());
    assert_eq!(content(&registry), digest_example_registry());
    assert_eq!(
        registry_block("registry example"),
        digest_example_registry()
    );
}

/// The demo project (`demo-pack.md` 9): the pack `demo` in the project place with its type
/// file and its group command file, the pin `demo.fan = 1`; built, `registry_demo()` with the
/// content digest of `registry demo`.
#[test]
fn the_demo_project_gives_the_demo_pack_in_the_project_place() {
    let places = PackPlaces {
        product: Some(frozen_product_place()),
        user: None,
        project: Some(project_pack_place(&demo_project())),
    };
    let parts = load_registry(&places, Some(&project_demo()), &[]);
    let demo = PackPart {
        place: PackPlace::Project,
        folder: "demo".to_owned(),
        manifest: Some(ManifestPart {
            csv_map: None,
            id: type_name("demo"),
            version: "0.1.0".to_owned(),
            license: "MIT".to_owned(),
            has_program_driver: false,
            code_commands: Vec::new(),
            drivers: Vec::new(),
        }),
        state: PackState::NotEnabled,
        digest: Some(digest_demo_pack()),
        pin: PinFit::Fits,
        types: vec![type_file(
            "types/fan.type.toml",
            TEXT_DEMO_FAN_TYPE,
            digest_demo_fan_type(),
        )],
        groups: vec![GroupFilePart {
            id: CommandId {
                name: type_name("demo.spin_up"),
                major: Some(1),
            },
            file: "commands/fan.hbt".to_owned(),
            digest: digest_demo_spin_up(),
            text: TEXT_DEMO_SPIN_UP.to_owned(),
        }],
        problems: Vec::new(),
    };
    assert_eq!(
        parts,
        RegistryParts {
            packs: vec![std_part(), demo],
            vendor: Vec::new(),
            type_pins: vec![(type_name("demo.fan"), 1)],
            unmatched_pins: Vec::new(),
            not_read: vec![PackPlace::User],
            problems: Vec::new(),
        }
    );
    let registry = Registry::build(parts, UnitTable::product());
    assert_archived_registry(&registry, registry_demo());
    assert_eq!(content(&registry), digest_demo_registry());
}

/// The excerpt of a load problem (`hbs_files.md` 16.1, contract change S2-C4) as a caller makes
/// it: `excerpt` of the bytes the problem carries at the start of each range it names. A
/// problem about no content has none.
pub fn excerpts_of(problem: &PartProblem) -> Vec<Option<Excerpt>> {
    let at = |start: usize| ByteRange { start, end: start };
    match problem {
        PartProblem::Manifest { diagnostics, text }
        | PartProblem::Findings {
            diagnostics, text, ..
        } => diagnostics
            .iter()
            .map(|diagnostic| excerpt(text.as_bytes(), diagnostic.range))
            .collect(),
        PartProblem::NotToml { range, text, .. } => {
            vec![range.and_then(|range| excerpt(text.as_bytes(), range))]
        }
        PartProblem::NotText {
            valid_up_to, bytes, ..
        } => vec![excerpt(bytes, at(*valid_up_to))],
        PartProblem::Missing { .. }
        | PartProblem::Unreadable { .. }
        | PartProblem::Linked { .. } => Vec::new(),
    }
}

/// Every load problem about a file's content carries that file's bytes, so its excerpt is made
/// from them: the manifest's and a type file's findings at their ranges, a file that is not
/// TOML at the parser's range (the same excerpt `parse_toml` gives), a file that is not UTF-8
/// at its first byte that is not. A missing or unreadable file has no content and no excerpt.
#[test]
fn every_load_problem_about_content_makes_its_excerpt_from_its_own_bytes() {
    let finding = |start: usize, end: usize| {
        Diagnostic::paired(
            Severity::Error,
            Layer::Structure,
            DiagnosticKind("value-type"),
            ByteRange { start, end },
            hbs_schema::language::LocalizedText::raw(String::new()),
            DiagnosticData::None,
        )
    };
    let manifest = "id = \"std\"\nversion = 2\n";
    let shown = |problem: &PartProblem| -> Vec<(usize, usize, String)> {
        excerpts_of(problem)
            .into_iter()
            .map(|excerpt| match excerpt {
                Some(excerpt) => (excerpt.line, excerpt.column, excerpt.text),
                None => panic!("no excerpt for {problem:?}"),
            })
            .collect()
    };
    assert_eq!(
        shown(&PartProblem::Manifest {
            diagnostics: vec![finding(21, 22)],
            text: manifest.to_owned(),
        }),
        [(2, 11, "version = 2".to_owned())]
    );
    let type_file = "type = \"acme.x@1\"\nper_channel = \"yes\"\n";
    assert_eq!(
        shown(&PartProblem::Findings {
            file: "types/x.type.toml".to_owned(),
            diagnostics: vec![finding(32, 37), finding(0, 4)],
            text: type_file.to_owned(),
        }),
        [
            (2, 15, "per_channel = \"yes\"".to_owned()),
            (1, 1, "type = \"acme.x@1\"".to_owned())
        ]
    );
    let broken = "type = \"acme.x@1\"\n[verb\n";
    let Err(TomlError::Syntax {
        range: Some(range),
        detail,
        excerpt: Some(parsed),
    }) = parse_toml(broken.as_bytes())
    else {
        panic!("not a syntax error with a range and an excerpt");
    };
    let not_toml = PartProblem::NotToml {
        file: "types/x.type.toml".to_owned(),
        range: Some(range),
        detail,
        text: broken.to_owned(),
    };
    assert_eq!(excerpts_of(&not_toml), [Some(*parsed)]);
    assert_eq!(
        shown(&PartProblem::NotText {
            file: "commands/x.hbt".to_owned(),
            valid_up_to: 12,
            bytes: b"group x\n  a \xFF\n".to_vec(),
        }),
        [(2, 5, r"  a \xFF".to_owned())]
    );
    for problem in [
        PartProblem::Missing {
            file: "types/x.type.toml".to_owned(),
        },
        PartProblem::Unreadable {
            file: "types/x.type.toml".to_owned(),
            detail: "denied".to_owned(),
        },
    ] {
        assert_eq!(excerpts_of(&problem), []);
    }
}
