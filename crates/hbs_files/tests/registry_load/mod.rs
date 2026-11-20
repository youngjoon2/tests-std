//! `load_registry` (`hbs_files.md` 29.1): its stage stub answer, the bound of nested group
//! calls against the depth of record scopes (`hbs_record.md` 14 #29: the scope depth is not
//! shallower than the call depth), and the excerpt of each load problem from the bytes it
//! carries (16.1, contract change S2-C4).

use std::path::PathBuf;

use hbs_bench::{PackPin, Project, TypePin, VersionReq};
use hbs_catalog::fixtures::std_pack_entry;
use hbs_catalog::{MAX_CALL_DEPTH, PackState, PartProblem, PlaceProblem, RegistryParts};
use hbs_files::fixtures::{example_project, product_place};
use hbs_files::{
    Excerpt, PackPlaces, RunInputs, TomlError, excerpt, load_registry, parse_toml,
    project_pack_place, registry_content_digest, run_inputs_digest,
};
use hbs_schema::fixtures::type_name;
use hbs_schema::{
    Diagnostic, DiagnosticData, DiagnosticKind, Digest, Layer, Severity, Spanned, TypeName,
};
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

/// The excerpt of a load problem (`hbs_files.md` 16.1, contract change S2-C4) as a caller makes
/// it: `excerpt` of the bytes the problem carries at the start of each range it names. A
/// problem about no content has none.
fn excerpts_of(problem: &PartProblem) -> Vec<Option<Excerpt>> {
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
        PartProblem::Missing { .. } | PartProblem::Unreadable { .. } => Vec::new(),
    }
}

/// Every load problem about a file's content carries that file's bytes, so its excerpt is made
/// from them: the manifest's and a type file's findings at their ranges, a file that is not
/// TOML at the parser's range (the same excerpt `parse_toml` gives), a file that is not UTF-8
/// at its first byte that is not. A missing or unreadable file has no content and no excerpt.
#[test]
fn every_load_problem_about_content_makes_its_excerpt_from_its_own_bytes() {
    let finding = |start: usize, end: usize| Diagnostic {
        severity: Severity::Error,
        layer: Layer::Structure,
        kind: DiagnosticKind("value-type"),
        range: ByteRange { start, end },
        message: String::new(),
        data: DiagnosticData::None,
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
