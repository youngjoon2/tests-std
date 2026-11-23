use super::{Pack, bad, line, projection, read_files, read_manifest, report};
use crate::{CliError, Install, PackTestCode, PackTestRequest};
use hbs_catalog::{Registry, RegistryProblem};
use hbs_link::conformance as c;
use hbs_machine_store::{read::StoreRoot, write as machine};
use hbs_schema::{Digest, Name, TypeId, UnitTable};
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
        fs::create_dir_all(&parent).map_err(|error| bad(&parent, error.to_string()))?;
        super::unlinked(&parent)?;
        let serial = NEXT_WORK.fetch_add(1, Ordering::Relaxed);
        let folder = parent.join(format!("{}-{serial}", std::process::id()));
        fs::create_dir(&folder).map_err(|error| bad(&folder, error.to_string()))?;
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
            .map_err(|error| bad(&path, error.to_string()))?;
        self.files.push(path.clone());
        file.write_all(bytes)
            .map_err(|error| bad(&path, error.to_string()))?;
        Ok(c::TwinInput {
            kind,
            digest: hbs_files::digest(bytes),
            path,
        })
    }
    fn close(self) -> Result<(), CliError> {
        for path in &self.files {
            fs::remove_file(path).map_err(|error| bad(path, error.to_string()))?;
        }
        fs::remove_dir(&self.folder).map_err(|error| bad(&self.folder, error.to_string()))
    }
}

pub(crate) fn test(
    request: &PackTestRequest,
    install: &Install,
    root: &StoreRoot,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<PackTestCode, CliError> {
    let result = run(request, install, root, out);
    if let Err(error) = &result {
        report(error, err);
    }
    result
}

fn run(
    request: &PackTestRequest,
    install: &Install,
    root: &StoreRoot,
    out: &mut dyn Write,
) -> Result<PackTestCode, CliError> {
    let (found, manifest) = read_manifest(&request.folder)?;
    if manifest
        .drivers
        .iter()
        .any(|driver| matches!(driver.body, hbs_bench::DriverBody::Run(_)))
    {
        return Err(CliError::CodePackUnsupported { pack: manifest.id });
    }
    let pack = read_files(found, manifest)?;
    let has_code = pack
        .manifest
        .commands
        .iter()
        .any(|entry| matches!(entry, hbs_bench::CommandEntry::Code(_)));
    if pack.manifest.drivers.is_empty() && !has_code {
        return Err(bad(&request.folder, "시험할 기술 파일 드라이버 없음"));
    }
    let loaded = hbs_files::load_pack_test(install.packs(), &pack.found, &pack.manifest.id);
    let registry = Registry::build(loaded.parts.clone(), UnitTable::product());
    let problems = registry
        .problems()
        .iter()
        .filter(|problem| !matches!(problem, RegistryProblem::PlaceNotRead { .. }))
        .collect::<Vec<_>>();
    if !problems.is_empty() {
        return Err(bad(&request.folder, format!("정적 검사: {problems:?}")));
    }
    let store = machine::MachineStore::open_writer(root.clone())
        .map_err(|error| CliError::Machine(Box::new(error)))?;
    let mut passed = if has_code {
        super::command_test::run(&pack, install, root, &registry, out)?
    } else {
        true
    };
    for driver in &pack.manifest.drivers {
        let loaded_driver = loaded
            .drivers
            .iter()
            .find(|candidate| {
                candidate.pack == pack.manifest.id && candidate.driver.id == driver.id
            })
            .ok_or_else(|| {
                bad(
                    &request.folder,
                    format!("검사된 기술 파일 없음: {}", driver.id.as_str()),
                )
            })?;
        let count = loaded_driver
            .descriptor
            .channels
            .as_ref()
            .map_or(1, |channels| channels.count.value as usize);
        if count > 1024 {
            return Err(bad(&request.folder, "적합성 채널 상한 1024 초과"));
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
                    .ok_or_else(|| bad(&request.folder, format!("선택한 타입 없음: {id}")))?;
                projection::kind(kind, &driver.groups, count, index, registry.units())
                    .map_err(|error| bad(&request.folder, error))
            })
            .collect::<Result<Vec<_>, _>>()?;
        let mut work = Workspace::new(root)?;
        let result = execute(
            &pack,
            install,
            loaded_driver,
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
                    format!("{original:?}; 정리: {cleanup:?}"),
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
                    note.text
                ),
            )?;
        }
        for failure in &result.failures {
            line(
                out,
                format!(
                    "{} {} {} step {}: {:?}; sent={}; received={}",
                    failure.kind,
                    capability_name(&failure.capability)?.as_str(),
                    failure.vector.as_str(),
                    failure.step,
                    failure.detail,
                    hex(&failure.sent),
                    hex(&failure.received)
                ),
            )?;
        }
    }
    Ok(if passed {
        PackTestCode::Passed
    } else {
        PackTestCode::Failed
    })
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
            format!("능력 이름의 꼴이 올바르지 않음: {text}"),
        )
    })
}

fn execute(
    pack: &Pack,
    install: &Install,
    driver: &hbs_files::LoadedDescriptor,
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
                format!("선택한 타입 제공 팩 없음: {}", kind.id),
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
                    format!("쌍둥이 타입 원문 없음: {}", kind.id),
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
    inputs.push(work.put(
        c::TwinInputKind::Dut,
        "conformance.dut.toml",
        &projection::profile(types),
    )?);
    let request = c::ConformanceRequest {
        executable: super::absolute(install.driver_std())?,
        pack_dir: pack.found.folder.clone(),
        descriptor_file: driver.file.file.clone(),
        key: c::ConformanceKey {
            pack: pack.manifest.id.clone(),
            version: pack.manifest.version,
            pack_digest: pack.digest.clone(),
            driver: driver.driver.id.clone(),
        },
        descriptor: driver.descriptor.clone(),
        vectors: c::required_vectors(types, &driver.driver.id).map_err(CliError::Link)?,
        declarations: c::Declarations {
            types: types.to_vec(),
            settings: projection::schemas(&driver.descriptor.settings, registry.units())
                .map_err(|detail| bad(&pack.found.folder, detail))?,
            target: projection::schemas(&driver.descriptor.target, registry.units())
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
