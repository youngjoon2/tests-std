use super::{Pack, bad, line, projection, read_files, read_manifest, report};
use crate::{CliError, Install, PackTestCode, PackTestRequest};
use hbs_catalog::{Registry, RegistryProblem};
use hbs_link::conformance as c;
use hbs_machine_store::{read::StoreRoot, write as machine};
use hbs_schema::{Digest, Name, TypeId, UnitTable, language::LocalizedText};
use hbs_wire::{
    Known,
    control::{
        CONFORMANCE_FAILURES_MAX, ConformanceDetail, ConformanceFailure, ConformanceNote,
        ConformanceResult, ConformanceVerdict,
    },
};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};

static NEXT_WORK: AtomicU64 = AtomicU64::new(1);
struct Workspace {
    folder: PathBuf,
    files: Vec<PathBuf>,
}
impl Workspace {
    fn new(root: &StoreRoot) -> Result<Self, CliError> {
        let parent = root.as_path().join("conformance-work");
        fs::create_dir_all(&parent).map_err(|error| {
            bad(
                &parent,
                super::os_words(
                    hbs_schema::human_text!("Could not create the folder", "폴더를 만들지 못함"),
                    &error,
                ),
            )
        })?;
        super::unlinked(&parent)?;
        let serial = NEXT_WORK.fetch_add(1, Ordering::Relaxed);
        let folder = parent.join(format!("{}-{serial}", std::process::id()));
        fs::create_dir(&folder).map_err(|error| {
            bad(
                &folder,
                super::os_words(
                    hbs_schema::human_text!("Could not create the folder", "폴더를 만들지 못함"),
                    &error,
                ),
            )
        })?;
        Ok(Self {
            folder,
            files: Vec::new(),
        })
    }
    fn put(
        &mut self,
        kind: c::TwinInputKind,
        name: &str,
        bytes: &[u8],
    ) -> Result<c::TwinInput, CliError> {
        let path = self.folder.join(name);
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
            .map_err(|error| {
                bad(
                    &path,
                    super::os_words(
                        hbs_schema::human_text!("Could not create the file", "파일을 만들지 못함"),
                        &error,
                    ),
                )
            })?;
        self.files.push(path.clone());
        file.write_all(bytes).map_err(|error| {
            bad(
                &path,
                super::os_words(
                    hbs_schema::human_text!("Could not write the file", "파일에 쓰지 못함"),
                    &error,
                ),
            )
        })?;
        Ok(c::TwinInput {
            kind,
            digest: hbs_files::digest(bytes),
            path,
        })
    }
    fn close(self) -> Result<(), CliError> {
        for path in &self.files {
            fs::remove_file(path).map_err(|error| {
                bad(
                    path,
                    super::os_words(
                        hbs_schema::human_text!("Could not remove the file", "파일을 지우지 못함"),
                        &error,
                    ),
                )
            })?;
        }
        fs::remove_dir(&self.folder).map_err(|error| {
            bad(
                &self.folder,
                super::os_words(
                    hbs_schema::human_text!("Could not remove the folder", "폴더를 지우지 못함"),
                    &error,
                ),
            )
        })
    }
}

pub(crate) fn test(
    request: &PackTestRequest,
    install: &Install,
    root: &StoreRoot,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<PackTestCode, CliError> {
    let result = run(request, install, root, &mut |found| print(found, out));
    if let Err(error) = &result {
        report(error, err);
    }
    result.map(|passed| {
        if passed {
            PackTestCode::Passed
        } else {
            PackTestCode::Failed
        }
    })
}

/// What one part of a pack's conformance test found, given as soon as that part ended.
enum Found<'a> {
    Driver(&'a c::ConformanceReport),
    Command(&'a super::command_test::CommandFound),
}

/// The app's conformance test (`pack.manage` `test`, package UXR-W3O): the function `hbs pack
/// test` runs, with the same vectors, bounds and records in the PC store, and what it found as
/// the control answer's values in both languages instead of console lines. A refusal before
/// anything ran is the error, its words in both languages.
pub(super) fn collected(
    folder: &Path,
    install: &Install,
    root: &StoreRoot,
) -> Result<ConformanceResult, CliError> {
    let request = PackTestRequest {
        folder: folder.to_path_buf(),
    };
    let (mut failures, mut notes) = (Vec::new(), Vec::new());
    let passed = run(&request, install, root, &mut |found| {
        match found {
            Found::Driver(report) => {
                let driver = report.key.driver.as_str();
                for failure in &report.failures {
                    failures.push(ConformanceFailure {
                        driver: driver.into(),
                        device_type: failure.kind.to_string(),
                        capability: capability_name(&failure.capability)?.as_str().into(),
                        vector: failure.vector.as_str().into(),
                        step: failure.step as u64,
                        detail: ConformanceDetail {
                            kind: failure.detail.kind.clone(),
                            text: failure.detail.text.clone(),
                        },
                        sent: some_bytes(&failure.sent),
                        received: some_bytes(&failure.received),
                    });
                }
                for note in &report.notes {
                    notes.push(ConformanceNote {
                        driver: driver.into(),
                        capability: capability_name(&note.capability)?.as_str().into(),
                        text: note.text.clone(),
                    });
                }
            }
            Found::Command(found) => found.collect(&mut failures, &mut notes),
        }
        Ok(())
    })
    .map_err(|error| match error {
        // The link's refusal of the preparation is one text (`hbs_link`'s named limit).
        CliError::Link(error) => bad(
            folder,
            hbs_schema::human_text!(
                |lang| "conformance test: {}",
                "적합성 시험: {}",
                crate::presentation::raw_in(lang, crate::presentation::Raw::Engine, &error.detail)
            ),
        ),
        other => other,
    })?;
    let omitted = failures.len().saturating_sub(CONFORMANCE_FAILURES_MAX);
    failures.truncate(CONFORMANCE_FAILURES_MAX);
    Ok(ConformanceResult {
        verdict: Known::Known(if passed {
            ConformanceVerdict::Passed
        } else {
            ConformanceVerdict::Failed
        }),
        failures,
        failures_omitted: omitted as u64,
        notes,
    })
}

fn some_bytes(bytes: &[u8]) -> Option<Vec<u8>> {
    (!bytes.is_empty()).then(|| bytes.to_vec())
}

/// The console lines of what a part found (`hbs_cli.md` 22.6.1), the runner's words in the
/// console's language.
fn print(found: Found<'_>, out: &mut dyn Write) -> Result<(), CliError> {
    let result = match found {
        Found::Driver(report) => report,
        Found::Command(found) => return found.print(out),
    };
    let lang = hbs_link::text::language();
    line(
        out,
        format!(
            "{} {} {}",
            result.key.driver.as_str(),
            result.key.pack_digest.as_str(),
            result.verdict.as_str()
        ),
    )?;
    for capability in &result.capabilities {
        line(
            out,
            format!(
                "{}: {}",
                capability_name(&capability.capability)?.as_str(),
                c::level_text(capability.level)
            ),
        )?;
    }
    for note in &result.notes {
        line(
            out,
            format!(
                "{} {} step {}: {}",
                note.kind,
                note.vector.as_str(),
                note.step,
                note.text.text(lang)
            ),
        )?;
    }
    for failure in &result.failures {
        line(
            out,
            format!(
                "{} {} {} step {}: {} ({}); sent={}; received={}",
                failure.kind,
                capability_name(&failure.capability)?.as_str(),
                failure.vector.as_str(),
                failure.step,
                failure.detail.kind,
                failure.detail.text.text(lang),
                hex(&failure.sent),
                hex(&failure.received)
            ),
        )?;
    }
    Ok(())
}

/// The conformance test of the pack in `request.folder`, part by part: what each part found
/// goes to `sink` as it ends, and the levels reached to the PC store. Whether every part passed.
fn run(
    request: &PackTestRequest,
    install: &Install,
    root: &StoreRoot,
    sink: &mut dyn FnMut(Found<'_>) -> Result<(), CliError>,
) -> Result<bool, CliError> {
    let (found, manifest) = read_manifest(&request.folder)?;
    if let Some(driver) = manifest
        .drivers
        .iter()
        .find(|d| matches!(d.body, hbs_bench::DriverBody::Run(_)) && d.test_peer.is_none())
    {
        return Err(bad(
            &request.folder,
            // The text says the result (ADR 0068, decision 7), never a reason made from the
            // driver's name: why a pack has no peer is its template's and its contract's.
            hbs_schema::human_text!(
                "{}: no independent conformance peer declared for the executable driver; its capabilities stay Declared: arming it on a bench needs a person's approval of unverified safety for the device, and no unattended permit takes it (HB-27)",
                "{}: 실행 드라이버의 독립 적합성 상대 선언 없음. 능력 수준은 선언됨이고, 벤치에서 무장하려면 장비마다 확인하지 않은 안전을 사람이 승인해야 하며 무인 실행 허가로는 무장되지 않는다(HB-27)",
                driver.id.as_str()
            ),
        ));
    }
    let pack = read_files(found, manifest)?;
    let has_code = pack
        .manifest
        .commands
        .iter()
        .any(|entry| matches!(entry, hbs_bench::CommandEntry::Code(_)));
    if pack.manifest.drivers.is_empty() && !has_code {
        return Err(bad(
            &request.folder,
            hbs_schema::human_text!(
                "No descriptor driver to test",
                "시험할 기술 파일 드라이버 없음",
            ),
        ));
    }
    let loaded = hbs_files::load_pack_test(install.packs(), &pack.found, &pack.manifest.id);
    let registry = Registry::build(loaded.parts.clone(), UnitTable::product());
    let problems = registry
        .problems()
        .iter()
        .filter(|problem| !matches!(problem, RegistryProblem::PlaceNotRead { .. }))
        .collect::<Vec<_>>();
    if !problems.is_empty() {
        // Each problem in the words `hbs check` gives it (FR-FNB-16).
        let folder_of = |_: hbs_catalog::PackPlace, folder: &str| request.folder.join(folder);
        let lines = LocalizedText::render(|lang| {
            problems
                .iter()
                .map(|problem| {
                    match crate::load_text::registry_problem_in(lang, problem, &folder_of) {
                        crate::load_text::ProblemLines::Line(text) => text,
                        crate::load_text::ProblemLines::Diagnostics {
                            path,
                            text,
                            diagnostics,
                        } => format!(
                            "{}: {}",
                            path.display(),
                            super::findings(text.as_bytes(), diagnostics).text(lang)
                        ),
                    }
                })
                .collect::<Vec<_>>()
                .join("; ")
        });
        return Err(bad(
            &request.folder,
            hbs_schema::human_text!(|lang| "Static check: {}", "정적 검사: {}", lines.text(lang)),
        ));
    }
    let store = machine::MachineStore::open_writer(root.clone())
        .map_err(|error| CliError::Machine(Box::new(error)))?;
    let mut passed = if has_code {
        super::command_test::run(&pack, install, root, &registry, &mut |found| {
            sink(Found::Command(found))
        })?
    } else {
        true
    };
    for driver in &pack.manifest.drivers {
        let started = match &driver.body {
            hbs_bench::DriverBody::Descriptor(_) => {
                let checked = loaded
                    .drivers
                    .iter()
                    .find(|d| d.pack == pack.manifest.id && d.driver.id == driver.id)
                    .ok_or_else(|| {
                        bad(
                            &request.folder,
                            hbs_schema::human_text!(
                                "No checked descriptor: {}",
                                "검사된 기술 파일 없음: {}",
                                driver.id.as_str()
                            ),
                        )
                    })?;
                Trial {
                    executable: super::absolute(install.driver_std())?,
                    program: c::DriverProgram::Descriptor(checked.file.file.clone()),
                    peer: c::TestPeer::Descriptor(Box::new(checked.descriptor.clone())),
                    _pin: None,
                }
            }
            hbs_bench::DriverBody::Run(run) => {
                let (files, entry) = super::command_test::pinned_for_test(&pack, install, root)?;
                let tree = driver.test_peer.as_ref().ok_or_else(|| {
                    bad(
                        &request.folder,
                        hbs_schema::human_text!(
                            "No independent conformance peer",
                            "독립 적합성 상대 없음",
                        ),
                    )
                })?;
                let kinds = driver
                    .implements
                    .iter()
                    .map(|id| {
                        registry.type_by_id(id).cloned().ok_or_else(|| {
                            bad(
                                &request.folder,
                                hbs_schema::human_text!(
                                    "Selected type missing: {id}",
                                    "선택한 타입 없음: {id}"
                                ),
                            )
                        })
                    })
                    .collect::<Result<Vec<_>, _>>()?;
                let peer = test_peer(&pack, &request.folder, driver, tree, &kinds, &registry)?;
                let (settings, target) = peer_schemas(&peer);
                if !same_schema(&driver.settings, settings) || !same_schema(&driver.target, target)
                {
                    return Err(bad(
                        &request.folder,
                        hbs_schema::human_text!(
                            "Conformance peer and driver settings or target declarations differ",
                            "적합성 상대와 드라이버의 settings·target 선언이 다름",
                        ),
                    ));
                }
                let (launch, interpreter) = super::command::launch(&files, entry.as_ref(), run)
                    .map_err(|why| bad(&request.folder, why))?;
                Trial {
                    executable: launch.executable,
                    program: c::DriverProgram::Executable(launch.args),
                    peer,
                    _pin: Some((files, interpreter)),
                }
            }
        };
        let count = match &started.peer {
            c::TestPeer::Descriptor(descriptor) => descriptor
                .channels
                .as_ref()
                .map_or(1, |ch| ch.count.value as usize),
            c::TestPeer::Rsp(_) => 1,
        };
        if count > 1024 {
            return Err(bad(
                &request.folder,
                hbs_schema::human_text!(
                    "Conformance channel limit exceeded (1024)",
                    "적합성 채널 상한 1024 초과",
                ),
            ));
        }
        let types = driver
            .implements
            .iter()
            .enumerate()
            .map(|(index, id)| {
                let kind = registry
                    .types()
                    .iter()
                    .find(|kind| kind.id == *id)
                    .ok_or_else(|| {
                        bad(
                            &request.folder,
                            hbs_schema::human_text!(
                                "Selected type missing: {id}",
                                "선택한 타입 없음: {id}"
                            ),
                        )
                    })?;
                projection::kind(kind, &driver.groups, count, index, registry.units())
                    .map_err(|error| bad(&request.folder, error))
            })
            .collect::<Result<Vec<_>, _>>()?;
        let mut work = Workspace::new(root)?;
        let result = execute(
            &pack,
            install,
            (&driver.id, &started),
            &registry,
            &loaded.parts,
            &types,
            &mut work,
        );
        let cleanup = work.close();
        let result = match (result, cleanup) {
            (Ok(result), Ok(())) => result,
            (Err(error), Ok(())) => return Err(error),
            (Ok(_), Err(error)) => return Err(error),
            (Err(original), Err(cleanup)) => {
                return Err(bad(
                    &request.folder,
                    hbs_schema::human_text!(
                        |lang| "{}; cleanup: {}",
                        "{}; 정리: {}",
                        crate::text::bench_error_in(lang, &original),
                        crate::text::bench_error_in(lang, &cleanup)
                    ),
                ));
            }
        };
        passed &= result.verdict == c::Verdict::Passed;
        let capabilities = result
            .capabilities
            .iter()
            .map(|capability| {
                Ok(machine::CapabilityLevel {
                    capability: capability_name(&capability.capability)?,
                    level: match capability.level {
                        c::CapabilityLevel::Declared => machine::ConformanceLevel::Declared,
                        c::CapabilityLevel::SelfSimulated => {
                            machine::ConformanceLevel::SelfSimulation
                        }
                    },
                })
            })
            .collect::<Result<Vec<_>, CliError>>()?;
        store
            .record_conformance(machine::ConformanceResult {
                key: machine::ConformanceKey {
                    pack: result.key.pack.clone(),
                    version: result.key.version,
                    pack_digest: result.key.pack_digest.clone(),
                    driver: result.key.driver.clone(),
                },
                capabilities,
            })
            .map_err(|error| CliError::Machine(Box::new(error)))?;
        sink(Found::Driver(&result))?;
    }
    Ok(passed)
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

pub(crate) fn capability_name(capability: &c::Capability) -> Result<Name, CliError> {
    let text = match capability {
        c::Capability::Base => "base".into(),
        c::Capability::SafetyEof => "safety_eof".into(),
        c::Capability::Group(name) => format!("group_{}", name.as_str()),
    };
    Name::new(&text).ok_or_else(|| {
        bad(
            Path::new("conformance"),
            hbs_schema::human_text!(
                "Invalid capability name: {text}",
                "능력 이름의 꼴이 올바르지 않음: {text}"
            ),
        )
    })
}

fn same_schema(a: &[hbs_bench::ParamSchema], b: &[hbs_bench::ParamSchema]) -> bool {
    a.len() == b.len()
        && a.iter().all(|expected| {
            b.iter().any(|actual| {
                expected.name == actual.name
                    && expected.type_word.value == actual.type_word.value
                    && expected.default.as_ref().map(|v| &v.value)
                        == actual.default.as_ref().map(|v| &v.value)
                    && expected.range.as_ref().map(|v| &v.value)
                        == actual.range.as_ref().map(|v| &v.value)
            })
        })
}
/// Whether a `test_peer` tree is an RSP virtual target: its `framing.kind` alone is read here,
/// the word `rsp` (`hbs_bench.md` 36.1). Everything else is the chosen decoder's.
fn rsp_framing(tree: &hbs_schema::Tree) -> bool {
    tree.root
        .get("framing")
        .and_then(|framing| match &framing.value.kind {
            hbs_schema::TreeKind::Table(table) => table.get("kind"),
            _ => None,
        })
        .is_some_and(|kind| {
            matches!(&kind.value.kind, hbs_schema::TreeKind::Text(word) if word == hbs_bench::descriptor::rsp::RSP_FRAMING)
        })
}

/// The executable driver's conformance peer: a byte descriptor (contract 35) or an RSP virtual
/// target (`hbs_bench.md` 36), decoded and bound to the selected types. Findings are refused
/// with their words before anything starts.
fn test_peer(
    pack: &Pack,
    folder: &Path,
    driver: &hbs_bench::DriverDecl,
    tree: &hbs_schema::Tree,
    kinds: &[hbs_catalog::DeviceType],
    registry: &Registry,
) -> Result<c::TestPeer, CliError> {
    let structure = |diagnostics: &[hbs_schema::Diagnostic]| {
        let found = super::findings(&pack.found.manifest.bytes, diagnostics);
        bad(
            folder,
            hbs_schema::human_text!(
                |lang| "Conformance peer: {}",
                "적합성 상대: {}",
                found.text(lang)
            ),
        )
    };
    let binding = |diagnostics: &[hbs_schema::Diagnostic]| {
        let found = super::findings(&pack.found.manifest.bytes, diagnostics);
        bad(
            folder,
            hbs_schema::human_text!(
                |lang| "Conformance peer type: {}",
                "적합성 상대의 타입: {}",
                found.text(lang)
            ),
        )
    };
    if rsp_framing(tree) {
        let decoded = hbs_bench::descriptor::rsp::decode_rsp_peer(tree, registry.units());
        let peer = decoded
            .value
            .ok_or_else(|| structure(&decoded.diagnostics))?;
        let checked = hbs_plan::validate_rsp_peer(&peer, kinds, &driver.groups, registry.units());
        let given = match checked.value {
            Some(given) if checked.diagnostics.is_empty() => given,
            _ => return Err(binding(&checked.diagnostics)),
        };
        // The blocked call of the safety vectors: the first provided verb the type declares
        // `timing = "blocks"` (`conformance.md`).
        let blocking = kinds.first().and_then(|kind| {
            kind.verbs
                .iter()
                .find(|verb| {
                    matches!(verb.timing, Some(hbs_catalog::Timing::Blocks { .. }))
                        && verb
                            .group
                            .as_ref()
                            .is_none_or(|group| driver.groups.contains(group))
                })
                .map(|verb| verb.name.clone())
        });
        return Ok(c::TestPeer::Rsp(Box::new(c::RspTarget {
            peer,
            settings: given.settings,
            target: given.target,
            inputs: given
                .inputs
                .into_iter()
                .map(|input| c::GivenArgument {
                    member: input.member,
                    parameter: input.parameter,
                    value: input.value,
                })
                .collect(),
            blocking,
        })));
    }
    let decoded = hbs_bench::descriptor::decode_descriptor(tree, registry.units());
    let peer = decoded
        .value
        .ok_or_else(|| structure(&decoded.diagnostics))?;
    let checked = hbs_plan::validate_descriptor(
        &peer,
        kinds,
        &driver.groups,
        &pack.manifest.id,
        &driver.id,
        registry.units(),
    );
    if checked.value.is_none() || !checked.diagnostics.is_empty() {
        return Err(binding(&checked.diagnostics));
    }
    Ok(c::TestPeer::Descriptor(Box::new(peer)))
}

/// The setting and target schemas a peer declares.
fn peer_schemas(peer: &c::TestPeer) -> (&[hbs_bench::ParamSchema], &[hbs_bench::ParamSchema]) {
    match peer {
        c::TestPeer::Descriptor(descriptor) => (&descriptor.settings, &descriptor.target),
        c::TestPeer::Rsp(target) => (&target.peer.settings, &target.peer.target),
    }
}

struct Trial {
    executable: PathBuf,
    program: c::DriverProgram,
    peer: c::TestPeer,
    _pin: Option<(
        hbs_files::executable_pack::Files,
        Option<hbs_files::executable_pack::Interpreter>,
    )>,
}
fn execute(
    pack: &Pack,
    install: &Install,
    (id, driver): (&hbs_schema::TypeName, &Trial),
    registry: &Registry,
    parts: &hbs_catalog::RegistryParts,
    types: &[c::TypeCase],
    work: &mut Workspace,
) -> Result<c::ConformanceReport, CliError> {
    let mut inputs = Vec::new();
    let mut digests: Vec<(TypeId, Digest)> = Vec::new();
    for (index, kind) in types.iter().enumerate() {
        let provider = registry.pack_of_type(&kind.id).ok_or_else(|| {
            bad(
                &pack.found.folder,
                hbs_schema::human_text!(
                    "No pack provides the selected type: {}",
                    "선택한 타입 제공 팩 없음: {}",
                    kind.id
                ),
            )
        })?;
        let file = parts
            .packs
            .iter()
            .filter(|part| {
                part.digest.as_ref() == Some(&provider.digest)
                    && part.manifest.as_ref().is_some_and(|manifest| {
                        manifest.id == provider.id && manifest.version == provider.version
                    })
            })
            .flat_map(|part| &part.types)
            .find(|file| {
                hbs_catalog::decode_type(&file.tree, registry.units())
                    .value
                    .is_some_and(|declared| declared.id == kind.id)
            })
            .ok_or_else(|| {
                bad(
                    &pack.found.folder,
                    hbs_schema::human_text!(
                        "No source for twin type: {}",
                        "쌍둥이 타입 원문 없음: {}",
                        kind.id
                    ),
                )
            })?;
        let input = work.put(
            c::TwinInputKind::Type,
            &format!("type-{index}.toml"),
            file.text.as_bytes(),
        )?;
        digests.push((kind.id.clone(), input.digest.clone()));
        inputs.push(input);
    }
    let units = registry
        .pack_units()
        .iter()
        .map(|(pack, unit)| hbs_record::PackUnit {
            pack: pack.clone(),
            unit: unit.clone(),
        })
        .collect::<Vec<_>>();
    if !units.is_empty() {
        let text = hbs_wire::record::encode_units(&units).map_err(CliError::Units)?;
        inputs.push(work.put(c::TwinInputKind::Units, "units.json", text.as_bytes())?);
    }
    // The RSP virtual target's start state is given to the independent twin too
    // (`conformance.md`, "independent twin"): a model computed from the declaration apart from
    // the peer, which the generated profile names.
    const MODEL: &str = "conformance.sim.toml";
    let model = match &driver.peer {
        c::TestPeer::Rsp(target) => Some(
            projection::rsp_model(&target.peer.virtual_target, types)
                .map_err(|detail| bad(&pack.found.folder, detail))?,
        ),
        c::TestPeer::Descriptor(_) => None,
    };
    inputs.push(work.put(
        c::TwinInputKind::Dut,
        "conformance.dut.toml",
        &projection::profile(types, model.as_ref().map(|_| MODEL)),
    )?);
    if let Some(model) = &model {
        inputs.push(work.put(c::TwinInputKind::Sim, MODEL, model)?);
    }
    let (settings, target) = peer_schemas(&driver.peer);
    let request = c::ConformanceRequest {
        executable: driver.executable.clone(),
        pack_dir: pack.found.folder.clone(),
        program: driver.program.clone(),
        key: c::ConformanceKey {
            pack: pack.manifest.id.clone(),
            version: pack.manifest.version,
            pack_digest: pack.digest.clone(),
            driver: id.clone(),
        },
        peer: driver.peer.clone(),
        vectors: c::required_vectors(types, id).map_err(CliError::Link)?,
        declarations: c::Declarations {
            types: types.to_vec(),
            settings: projection::schemas(settings, registry.units())
                .map_err(|detail| bad(&pack.found.folder, detail))?,
            target: projection::schemas(target, registry.units())
                .map_err(|detail| bad(&pack.found.folder, detail))?,
            units: registry.units().clone(),
            twin: c::TwinSource {
                executable: super::absolute(install.sim_host())?,
                inputs,
                registry_digest: hbs_files::registry_digest(&digests),
            },
        },
    };
    c::ConformanceSession::open(request)
        .and_then(c::ConformanceSession::run)
        .map_err(CliError::Link)
}

#[cfg(test)]
mod tests;
