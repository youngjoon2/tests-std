//! What `hbs run` makes of the inputs the loader read (`hbs_cli.md` 20.4 A11 and A12, 20.8):
//! the type files and the units input the simulator is given, the run input digest, the input
//! files in the order the record header lists them and the store keeps them, and the header's
//! packs, units, selection and images.
//!
//! Nothing is read here: the type files are the bytes the load read (the parts' texts), every
//! other file is the one the loader read. A failure is a load error: its message and the error,
//! for the caller to write after the diagnostics the loader wrote (no run folder exists yet).

use hbs_catalog::{PackPlace as CatalogPlace, Registry, RegistryProblem, TypeLookup};
use hbs_files::{
    InputFile, RunInputFiles, RunInputs, RunTestFiles, collect_run_inputs, digest, registry_digest,
    run_inputs_digest, suite_run_inputs_digest,
};
use hbs_plan::{ImageFact, ImageState, Selection};
use hbs_record::{
    ImageRef, InputKind, PackItem, PackPlace, PackRef, PackUnit, PathKind, RunSelection,
};
use hbs_schema::{Digest, TypeId};
use hbs_wire::record::encode_units;
use std::path::{Component, Path};

use crate::error::CliError;
use crate::limits::TYPE_INPUTS_MAX;
use crate::load_text;
use crate::loader::{Inputs, PackFiles};
use crate::text;

/// A load error of these steps: its message (20.9) and the error.
pub(crate) struct Stopped {
    pub(crate) message: String,
    pub(crate) error: CliError,
}

/// What the simulator is given besides the profile chain and the model (A11, `hbs_sim.md`
/// 18.1): one type file per type a role of the run's profile uses, and the units input.
pub(crate) struct ForSimulator {
    /// The type ids and their files, in the order the profile's roles first use them. A file's
    /// path is `<팩 자리>\<팩 폴더>\<file>` (20.8), its bytes those the load read.
    pub(crate) types: Vec<(TypeId, InputFile)>,
    /// `registry.pack_units()` as the header's `units` (20.8): the selected packs' unit
    /// declarations, each with its pack.
    pub(crate) units: Vec<PackUnit>,
    /// The bytes of the units input (`encode_units` of `units`) and their digest, when `units`
    /// is not empty.
    pub(crate) units_input: Option<(Vec<u8>, Digest)>,
    /// The type-set digest of the type files (`registry_digest`, A11's order): the
    /// `manifest_sha256` of `initialize` (20.8).
    pub(crate) manifest: Digest,
}

/// A11: the types the roles of the run's profile use (`registry.lookup` of each role's type
/// name that is `Found`, in profile order, each once), each with the type file of its pack, and
/// the units input. More types than [`TYPE_INPUTS_MAX`] is `TooManyTypes`, nothing cut; a units
/// list `encode_units` refuses is `Units`: the simulator is not launched without it.
///
/// `checked` is true when the plan passed its checks (no diagnostic of severity error or
/// unresolved). Then a role of the profile whose type the registry does not find (`Missing`) or
/// finds in two or more majors (`Ambiguous`) is one no `uses` line names: a line that names it
/// binds the type of its own name, and a type the registry does not give is a finding of the
/// plan. The simulator takes the type of every role of the profile (`hbs_sim.md` 19 item 7) and
/// would not start, so the first such role in profile order stops the load, named with its type
/// (`RoleTypeMissing`, `RoleTypeAmbiguous`; S2-C decisions 51 C3). A plan that did not pass is
/// refused and starts no simulator: its findings say why, and the roles are not looked at here.
pub(crate) fn for_simulator(inputs: &Inputs, checked: bool) -> Result<ForSimulator, Stopped> {
    let registry = &inputs.snapshot.registry;
    let mut ids: Vec<TypeId> = Vec::new();
    for role in &inputs.profile.roles {
        match registry.lookup(&role.type_name) {
            TypeLookup::Found(kind) => {
                if !ids.contains(&kind.id) {
                    ids.push(kind.id.clone());
                }
            }
            TypeLookup::Missing if checked => {
                return Err(Stopped {
                    message: load_text::role_type_missing(&role.name, &role.type_name),
                    error: CliError::RoleTypeMissing {
                        role: role.name.clone(),
                        type_name: role.type_name.clone(),
                    },
                });
            }
            TypeLookup::Ambiguous(_) if checked => {
                return Err(Stopped {
                    message: load_text::role_type_ambiguous(&role.name, &role.type_name),
                    error: CliError::RoleTypeAmbiguous {
                        role: role.name.clone(),
                        type_name: role.type_name.clone(),
                    },
                });
            }
            TypeLookup::Missing | TypeLookup::Ambiguous(_) => {}
        }
    }
    if ids.len() > TYPE_INPUTS_MAX {
        let count = ids.len();
        return Err(Stopped {
            message: load_text::too_many_types(count),
            error: CliError::TooManyTypes { count },
        });
    }
    let types: Vec<(TypeId, InputFile)> = ids
        .into_iter()
        .map(|id| {
            let file = type_file(registry, &inputs.packs, &id);
            (id, file)
        })
        .collect();
    let units: Vec<PackUnit> = registry
        .pack_units()
        .iter()
        .map(|(pack, unit)| PackUnit {
            pack: pack.clone(),
            unit: unit.clone(),
        })
        .collect();
    let units_input = if units.is_empty() {
        None
    } else {
        match encode_units(&units) {
            Ok(text) => {
                let bytes = text.into_bytes();
                let digest = digest(&bytes);
                Some((bytes, digest))
            }
            Err(error) => {
                return Err(Stopped {
                    message: load_text::units(&error),
                    error: CliError::Units(error),
                });
            }
        }
    };
    let cited: Vec<(TypeId, Digest)> = types
        .iter()
        .map(|(id, file)| (id.clone(), file.digest.clone()))
        .collect();
    Ok(ForSimulator {
        types,
        units,
        units_input,
        manifest: registry_digest(&cited),
    })
}

/// The type file of `id`: in the pack folder of the pack `pack_of_type` names, at the first
/// place that pack was found in (the places hold the same bytes), the `[[type]]` file that
/// declares `id`. A type of a registry `build` made always comes from such a file.
pub(crate) fn type_file(registry: &Registry, packs: &[PackFiles], id: &TypeId) -> InputFile {
    let Some(pack) = registry.pack_of_type(id) else {
        unreachable!("the registry `build` made holds {id}, so a pack contributed it")
    };
    let Some(place) = pack.places.first() else {
        unreachable!(
            "the pack {} of {id} was found in no place",
            pack.id.as_str()
        )
    };
    let Some(folder) = packs.iter().find(|part| {
        part.place == *place
            && part.id.as_ref() == Some(&pack.id)
            && part.digest.as_ref() == Some(&pack.digest)
    }) else {
        unreachable!(
            "no pack folder at {place:?} holds the pack {}",
            pack.id.as_str()
        )
    };
    let written = id.to_string();
    let Some(file) = folder
        .types
        .iter()
        .find(|file| file.declares.as_deref() == Some(written.as_str()))
    else {
        unreachable!(
            "no type file of the pack folder {} declares {id}",
            folder.folder.display()
        )
    };
    InputFile {
        path: load_text::pack_file(&folder.folder, &file.file),
        bytes: file.text.clone().into_bytes(),
        digest: file.digest.clone(),
    }
}

/// One input file of the run as the record header lists it (20.8): its kind, its path as the
/// text the header keeps and what that text is ([`header_path`]), and the file.
pub(crate) struct RunFile<'a> {
    pub(crate) kind: InputKind,
    pub(crate) text: String,
    pub(crate) path_kind: PathKind,
    pub(crate) file: &'a InputFile,
}

/// The input files of the run in the order of the header's `inputs` (20.8): the test files as
/// received, the profile chain (leaf first), a bench run's shared and local bench layers
/// (record version 5), the model, the files each test file's imports
/// reached (test file after test file, in closure order), the procedure files of the run's
/// profile (every layer's, nearest first, each followed by its closure; judgment D-22), the chains of
/// the listed profiles that were read (in A8's order, leaf first), the type files (A11). A file
/// in two lists is in each (S2-C decisions 23 item 6). A path that is not Unicode is refused,
/// not written as another text (13 item 12): only a path the run made can be one, a type file
/// of a project place under a folder whose name is not Unicode. `root` is the project root of
/// the test files (A2): the texts are [`header_path`]s from it.
pub(crate) fn run_files<'a>(
    inputs: &'a Inputs,
    types: &'a [(TypeId, InputFile)],
    root: Option<&Path>,
    bench: Option<&'a crate::bench::layers::LoadedBench>,
) -> Result<Vec<RunFile<'a>>, Stopped> {
    let mut files: Vec<(InputKind, &InputFile)> = Vec::new();
    // A suite run's suite file and scope file first (record version 5, ADR 0058).
    if let Some(suite) = &inputs.suite {
        files.push((InputKind::Suite, &suite.file));
        files.extend(
            suite
                .scope
                .iter()
                .map(|(scope, _)| (InputKind::SuiteScope, scope)),
        );
    }
    files.extend(inputs.tests.iter().map(|(test, _)| (InputKind::Test, test)));
    files.extend(inputs.dut.iter().map(|file| (InputKind::Dut, file)));
    // A bench run's two bench layers after the profile chain (record version 5, ADR 0057): in
    // the input store and the header, not in the run input digest (`hbs_files.md` 41.3).
    if let Some(bench) = bench {
        files.push((InputKind::Bench, &bench.shared));
        files.extend(bench.local.iter().map(|file| (InputKind::BenchLocal, file)));
    }
    files.extend(inputs.model.iter().map(|(file, _)| (InputKind::Sim, file)));
    // The scope file's imports before the test files' (ADR 0058).
    if let Some((_, imports)) = inputs.suite.as_ref().and_then(|suite| suite.scope.as_ref()) {
        files.extend(imports.iter().map(|file| (InputKind::Import, file)));
    }
    for (_, imports) in &inputs.tests {
        files.extend(imports.iter().map(|file| (InputKind::Import, file)));
    }
    files.extend(
        inputs
            .procedures
            .iter()
            .map(|file| (InputKind::Procedure, file)),
    );
    for chain in &inputs.listed {
        files.extend(chain.iter().map(|file| (InputKind::ListedDut, file)));
    }
    files.extend(types.iter().map(|(_, file)| (InputKind::Type, file)));
    files
        .into_iter()
        .map(|(kind, file)| match file.path.to_str() {
            Some(received) => {
                let (text, path_kind) = header_path(&file.path, received, root);
                Ok(RunFile {
                    kind,
                    text,
                    path_kind,
                    file,
                })
            }
            None => Err(Stopped {
                message: text::not_unicode(&file.path),
                error: CliError::NotUnicode {
                    path: file.path.clone(),
                },
            }),
        })
        .collect()
}

/// The text the header keeps for the path of an input file (20.8, GEN-R-18) and what that text
/// is, the input's `path_kind` (record version 3, FX-CLI5): under the project root, its path from
/// the root with `/` between the segments, [`PathKind::FromRoot`], so that a record names its
/// files the same on every PC and however the caller wrote them (`tests\boot.hbt`,
/// `.\tests\boot.hbt` or the absolute path the app sends); otherwise, outside the project or
/// without one, the path as received, [`PathKind::AsReceived`]. The path is made absolute as A2
/// makes the test files' (`std::path::absolute`, which takes `.` and `..` away on Windows); one
/// that cannot be, or whose part under the root is not plain names, is not shown under the root:
/// it keeps the text received. The comparison is by path components as written; a file named in
/// another letter case than the root is outside.
pub(crate) fn header_path(path: &Path, received: &str, root: Option<&Path>) -> (String, PathKind) {
    let as_received = || (received.to_owned(), PathKind::AsReceived);
    let Some(root) = root else {
        return as_received();
    };
    let Ok(absolute) = std::path::absolute(path) else {
        return as_received();
    };
    let Ok(rest) = absolute.strip_prefix(root) else {
        return as_received();
    };
    let names: Option<Vec<&str>> = rest
        .components()
        .map(|component| match component {
            Component::Normal(name) => name.to_str(),
            _ => None,
        })
        .collect();
    match names {
        Some(names) if !names.is_empty() => (names.join("/"), PathKind::FromRoot),
        _ => as_received(),
    }
}

/// A12: the run input digest (`hbs_files.md` 29.3) of the files of [`run_files`] but the type
/// files, in that order, and the registry content digest.
pub(crate) fn input_digest(inputs: &Inputs) -> Digest {
    let tests: Vec<RunTestFiles<'_>> = inputs
        .tests
        .iter()
        .map(|(test, imports)| RunTestFiles { test, imports })
        .collect();
    let listed: Vec<&[InputFile]> = inputs.listed.iter().map(Vec::as_slice).collect();
    let digests = collect_run_inputs(RunInputFiles {
        tests: &tests,
        dut: &inputs.dut,
        sim: inputs.model.as_ref().map(|(file, _)| file),
        procedure: inputs.procedures.as_slice(),
        listed: &listed,
        registry: &inputs.snapshot.content,
    });
    let Some(suite) = &inputs.suite else {
        return run_inputs_digest(&digests.as_inputs());
    };
    // A suite run (ADR 0058, `hbs_files.md` 41.3): the lines `suite` and `suite_scope` first,
    // and the scope file's imports before the test files'.
    let run = digests.as_inputs();
    let imports: Vec<Digest> = suite
        .scope
        .iter()
        .flat_map(|(_, imports)| imports.iter().map(|file| file.digest.clone()))
        .chain(run.imports.iter().cloned())
        .collect();
    suite_run_inputs_digest(
        &suite.file.digest,
        suite.scope.as_ref().map(|(scope, _)| &scope.digest),
        &RunInputs {
            imports: &imports,
            ..run
        },
    )
}

/// The run input digest of each test file alone (FX-START, `hbs_wire.md` 25.1.1), in the order
/// received: A12 of a run of that file with the same profile, its closure, the profile's
/// procedure files and model, the listed profiles that file names (A10's `listed` of its plan
/// input, `Inputs::listed_of_tests`) and the registry. With one test file it is the run's input
/// digest. A client that analyses each file on its own (the app's workspace) makes these.
pub(crate) fn test_digests(inputs: &Inputs) -> Vec<Digest> {
    inputs
        .tests
        .iter()
        .zip(&inputs.listed_of_tests)
        .map(|((test, imports), listed)| {
            let listed: Vec<&[InputFile]> = listed
                .iter()
                .filter_map(|at| inputs.listed.get(*at).map(Vec::as_slice))
                .collect();
            let digests = collect_run_inputs(RunInputFiles {
                tests: &[RunTestFiles { test, imports }],
                dut: &inputs.dut,
                sim: inputs.model.as_ref().map(|(file, _)| file),
                procedure: inputs.procedures.as_slice(),
                listed: &listed,
                registry: &inputs.snapshot.content,
            });
            run_inputs_digest(&digests.as_inputs())
        })
        .collect()
}

/// Mark the execution when a selected pack has a project development admission.
pub(crate) fn pack_flags(registry: &Registry) -> Vec<String> {
    registry
        .packs()
        .iter()
        .any(|p| p.selected && p.state == hbs_catalog::PackState::Development)
        .then(|| hbs_record::RunFlag::DevelopmentPack.as_str().to_string())
        .into_iter()
        .collect()
}
/// The header's `packs` (20.8): every selected pack of the registry, in its order, with the
/// state it was used in; then one entry for each place the run did not read, in the order of
/// the problems. A pack that was not selected is in no entry: it was not used.
pub(crate) fn packs(registry: &Registry) -> Vec<PackItem> {
    let selected = registry
        .packs()
        .iter()
        .filter(|pack| pack.selected)
        .map(|pack| {
            PackItem::Pack(PackRef {
                id: pack.id.clone(),
                version: pack.version.clone(),
                digest: pack.digest.clone(),
                state: pack.state.as_str().to_owned(),
            })
        });
    let not_read = registry
        .problems()
        .iter()
        .filter_map(|problem| match problem {
            RegistryProblem::PlaceNotRead { place } => Some(PackItem::NotRead {
                place: record_place(*place),
            }),
            _ => None,
        });
    selected.chain(not_read).collect()
}

/// `hbs_catalog::PackPlace` as the record's place of the same spelling (the two crates do not
/// know each other, S2-C decisions 23 item 13).
fn record_place(place: CatalogPlace) -> PackPlace {
    match place {
        CatalogPlace::Product => PackPlace::Product,
        CatalogPlace::User => PackPlace::User,
        CatalogPlace::Project => PackPlace::Project,
    }
}

/// The header's `selection` (20.8): the selection as written.
pub(crate) fn selection(selection: &Selection) -> RunSelection {
    RunSelection {
        tests: selection.tests.clone(),
        tags: selection.tags.clone(),
    }
}

/// The header's `images` (20.8): the name and the digest of every image whose fact is
/// `Present`, in the profile's order. A missing or unreadable image has no hash; preflight's
/// refusal says so.
pub(crate) fn images(facts: &[ImageFact]) -> Vec<ImageRef> {
    facts
        .iter()
        .filter_map(|fact| match &fact.state {
            ImageState::Present { digest, .. } => Some(ImageRef {
                name: fact.name.clone(),
                input: digest.clone(),
            }),
            ImageState::Missing | ImageState::Unreadable { .. } => None,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    //! The paths of the header (GEN-R-18's record share) and what each is (FX-CLI5): from the
    //! project root with `/`, however the caller wrote them, `from_root`; as received outside the
    //! root or without one, `as_received`. The slips each catches: the received text kept under
    //! the root (a record that differs by PC and by how the path was written), `\` between the
    //! segments, a `.` or `..` segment kept, a path outside the root cut or invented, no root
    //! taken as the current folder, and a kind that does not say which of the two the text is
    //! (a received text called a path from the root, or the other way round).

    use super::header_path;
    use hbs_record::PathKind::{AsReceived, FromRoot};
    use std::path::Path;

    #[test]
    fn a_header_path_is_from_the_project_root_or_as_received() {
        let root = std::path::absolute("EXAMPLE-root").unwrap();
        for written in [
            r"EXAMPLE-root\tests\boot.hbt",
            r".\EXAMPLE-root\tests\boot.hbt",
            r"EXAMPLE-root\tests\..\tests\.\boot.hbt",
            "EXAMPLE-root/tests/boot.hbt",
        ] {
            assert_eq!(
                header_path(Path::new(written), written, Some(&root)),
                ("tests/boot.hbt".to_owned(), FromRoot),
                "{written}"
            );
        }
        let absolute = root.join(r"duts\board_a.dut.toml");
        let text = absolute.to_str().unwrap();
        assert_eq!(
            header_path(&absolute, text, Some(&root)),
            ("duts/board_a.dut.toml".to_owned(), FromRoot)
        );
        for outside in [r"C:\EXAMPLE\packs\std\supply.toml", r"EXAMPLE-other\a.hbt"] {
            assert_eq!(
                header_path(Path::new(outside), outside, Some(&root)),
                (outside.to_owned(), AsReceived)
            );
        }
        // Without a project, a text that reads as a path from a root is still the text received.
        for received in [r"tests\boot.hbt", "tests/boot.hbt"] {
            assert_eq!(
                header_path(Path::new(received), received, None),
                (received.to_owned(), AsReceived)
            );
        }
        // The root itself names no file under it.
        let text = root.to_str().unwrap();
        assert_eq!(
            header_path(&root, text, Some(&root)),
            (text.to_owned(), AsReceived)
        );
    }
}
