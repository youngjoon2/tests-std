//! The resident engine owns pack publication and trust changes. The caller supplies
//! its visible content pin, and the same pinned files survive through the mutation.
use super::{bad, trust};
use crate::{CliError, Install};
use hbs_bench::{CommandEntry, DriverBody, RunSpec};
use hbs_catalog::{PackPlace, PackState, Registry, RegistryProblem};
use hbs_files::executable_pack::{Files, Interpreter};
use hbs_machine_store::{
    read::{PackCandidate, StoreRoot, TrustEntry, TrustReader, pack_states_in_project},
    write::{ConformanceKey, ConformanceLevel, MachineStore},
};
use hbs_wire::{
    Known,
    control::{PackAction, PackOperation as Op, PackPin, PackReport},
    device::Body,
};
use std::path::{Path, PathBuf};

fn machine(e: hbs_machine_store::read::StoreError) -> CliError {
    CliError::Machine(Box::new(e))
}
fn path_text(path: &Path) -> Result<String, CliError> {
    path.to_str()
        .map(str::to_string)
        .ok_or_else(|| bad(path, "UTF-8 경로 필요"))
}
fn configured_project(
    folder: Option<&str>,
) -> Result<Option<(PathBuf, hbs_bench::Project)>, CliError> {
    let Some(folder) = folder else {
        return Ok(None);
    };
    let path = Path::new(folder);
    if !path.is_absolute() {
        return Err(bad(path, "프로젝트 절대 경로 필요"));
    }
    trust::project(&path.join(hbs_files::PROJECT_FILE))?
        .filter(|(p, _)| p == path)
        .map(Some)
        .ok_or_else(|| bad(path, "선택한 폴더에 프로젝트 파일 없음"))
}
fn placement(
    files: &Files,
    install: &Install,
    project: Option<&Path>,
    version: &str,
) -> Option<PackPlace> {
    let id = files.manifest.id.as_str();
    let path = files.folder();
    if path == install.packs().join(id) {
        Some(PackPlace::Product)
    } else if install
        .user_packs()
        .is_some_and(|p| p.join(id).join(version) == path)
    {
        Some(PackPlace::User)
    } else if project.is_some_and(|p| p.join(id) == path) {
        Some(PackPlace::Project)
    } else {
        None
    }
}
fn describe_execution(
    files: &Files,
    interpreter: Option<&Path>,
    store: &MachineStore,
    report: &mut PackReport,
) -> Result<(), CliError> {
    let path = files.folder();
    let manifest = &files.manifest;
    let v = manifest.version;
    for driver in &manifest.drivers {
        report.transports.extend(
            driver
                .transports
                .iter()
                .map(|t| format!("{} · {}", driver.id.as_str(), t.as_str())),
        );
        let current = store
            .read_conformance(&ConformanceKey {
                pack: manifest.id.clone(),
                version: v,
                pack_digest: files.digest.clone(),
                driver: driver.id.clone(),
            })
            .map_err(machine)?;
        let capabilities = ["base".into(), "safety_eof".into()].into_iter().chain(
            driver
                .groups
                .iter()
                .map(|g| format!("group_{}", g.as_str())),
        );
        for capability in capabilities {
            let level = current.as_ref().and_then(|r| {
                r.effective
                    .iter()
                    .find(|c| c.capability.as_str() == capability)
            });
            let level = match level.map(|e| e.level) {
                Some(ConformanceLevel::SelfSimulation) => "자기 시뮬레이션과 일치",
                _ => "선언됨",
            };
            report
                .verification
                .push(format!("{}.{capability} · {level}", driver.id.as_str()));
        }
    }
    for run in manifest
        .drivers
        .iter()
        .filter_map(|d| {
            if let DriverBody::Run(r) = &d.body {
                Some(r)
            } else {
                None
            }
        })
        .chain(manifest.commands.iter().filter_map(|c| {
            if let CommandEntry::Code(c) = c {
                Some(&c.run)
            } else {
                None
            }
        }))
    {
        let (exe, args) =
            super::command::declared_argv(files, run, interpreter).map_err(|e| bad(path, e))?;
        report.needs_interpreter |= matches!(run, RunSpec::Interpreter { .. });
        let mut argv = vec![
            exe.as_deref()
                .map(path_text)
                .transpose()?
                .unwrap_or_else(|| "Python 절대 경로 필요".into()),
        ];
        for arg in args {
            argv.push(
                arg.into_string()
                    .map_err(|_| bad(path, "UTF-8 실행 인자 필요"))?,
            );
        }
        report.argv.push(argv);
    }
    Ok(())
}

pub(crate) fn apply(
    action: &PackAction,
    install: &Install,
    root: &StoreRoot,
) -> Result<PackReport, CliError> {
    let path = Path::new(&action.folder);
    let Known::Known(op) = action.operation else {
        return Err(bad(path, "이 버전이 모르는 팩 작업"));
    };
    if !path.is_absolute() {
        return Err(bad(path, "팩 폴더의 절대 경로 필요"));
    }
    let files = Files::for_install(path).map_err(|e| bad(path, e))?;
    let manifest = &files.manifest;
    let v = manifest.version;
    let pin = PackPin {
        id: manifest.id.as_str().into(),
        version: format!("{}.{}.{}", v.major, v.minor, v.patch),
        digest: files.digest.as_str().into(),
    };
    if op != Op::Inspect && action.expected.as_ref() != Some(&pin) {
        return Err(bad(path, "표시한 팩 id·판·해시와 현재 파일이 다름"));
    }
    let project = configured_project(action.project.as_deref())?;
    let project_place = project
        .as_ref()
        .map(|(p, _)| hbs_files::project_pack_place(p));
    let place = placement(&files, install, project_place.as_deref(), &pin.version);
    let record = TrustReader::open(root.clone())
        .and_then(|r| r.read_trust())
        .map_err(machine)?;
    let admission = record.entries.iter().find(|e| {
        Some(e.place) == place
            && e.pack == manifest.id
            && e.version == manifest.version
            && e.development_folder.as_deref().is_none_or(|p| p == path)
    });
    let interpreter = action
        .interpreter
        .as_deref()
        .map(Path::new)
        .or_else(|| admission.and_then(|e| e.interpreter.as_deref()));
    if interpreter.is_some_and(|p| !p.is_absolute()) {
        return Err(bad(path, "인터프리터 절대 경로 필요"));
    }
    let state = match place {
        Some(PackPlace::Product) => {
            hbs_files::product_state(&manifest.id, &pin.version, Some(&files.digest))
        }
        Some(p) => {
            pack_states_in_project(
                &record,
                &[PackCandidate {
                    pack: manifest.id.clone(),
                    version: v,
                    place: p,
                    digest: files.digest.clone(),
                }],
                project_place.as_deref(),
            )
            .map_err(machine)?
            .first()
            .ok_or_else(|| bad(path, "팩 상태 없음"))?
            .state
        }
        None => PackState::NotEnabled,
    };
    let mut report = PackReport {
        pin,
        folder: path_text(path)?,
        place: place.map_or("input", |p| p.as_str()).into(),
        state: state.as_str().into(),
        license: manifest.license.clone(),
        argv: vec![],
        transports: vec![],
        files: files
            .members()
            .iter()
            .map(|(n, f)| format!("{n} · {}", f.digest.as_str()))
            .collect(),
        digest_exclusions: vec![
            "외부 코드·Python site-packages·인터프리터·벤더 DLL·실제 장비".into(),
        ],
        verification: vec![],
        sandbox: false,
        needs_interpreter: false,
        conflict: None,
    };
    let store = MachineStore::open_writer(root.clone()).map_err(machine)?;
    describe_execution(&files, interpreter, &store, &mut report)?;
    let places = hbs_files::PackPlaces {
        product: Some(install.packs().into()),
        user: install.user_packs().map(Path::to_path_buf),
        project: project_place.clone(),
    };
    let reg = Registry::build(
        hbs_files::load_registry(&places, project.as_ref().map(|(_, v)| v), &[]),
        hbs_schema::UnitTable::product(),
    );
    report.conflict = reg.problems().iter().find_map(|e| match e {
        RegistryProblem::PackConflict { id, .. } | RegistryProblem::PackPinAmbiguous { id, .. }
            if id == &manifest.id =>
        {
            Some(format!("팩 충돌 · {e:?}"))
        }
        _ => None,
    });
    // The resident client's IDs are short. Keep envelope space in the existing line budget
    // and reject an oversized review before any permission or publication is changed.
    if report
        .encode()
        .map_err(|e| bad(path, format!("{e:?}")))?
        .get()
        .len()
        > hbs_rpc::MAX_LINE_BYTES.saturating_sub(1024)
    {
        return Err(bad(path, "팩 검사 결과가 제어 응답 한도를 넘음"));
    }
    if op == Op::Inspect {
        return Ok(report);
    }
    if op != Op::Disable
        && let Some(conflict) = &report.conflict
    {
        return Err(bad(path, conflict.clone()));
    }
    if op == Op::Install {
        if reg
            .packs()
            .iter()
            .any(|p| p.id == manifest.id && p.digest != files.digest)
        {
            return Err(bad(path, "같은 id의 다른 내용과 팩 설치 충돌"));
        }
        let dest = files
            .install_to(
                install
                    .user_packs()
                    .ok_or_else(|| bad(path, "사용자 팩 자리 없음"))?,
            )
            .map_err(|e| bad(path, e))?;
        let mut inspected = action.clone();
        inspected.folder = path_text(&dest)?;
        inspected.operation = Known::Known(Op::Inspect);
        let published = apply(&inspected, install, root).map_err(|e| {
            bad(
                &dest,
                format!("팩 판 설치됨 · 설치한 폴더를 다시 검사하지 못함 · {e:?}"),
            )
        })?;
        if published.pin != report.pin {
            return Err(bad(&dest, "팩 판 설치됨 · 설치 뒤 내용이 바뀜"));
        }
        return Ok(published);
    }
    let place = place
        .filter(|p| *p != PackPlace::Product)
        .ok_or_else(|| bad(path, "사용자 또는 프로젝트 팩 자리 필요"))?;
    if op == Op::Disable {
        let expected = admission.ok_or_else(|| bad(path, "이 팩 위치의 허용 기록 없음"))?;
        store.disable_current_pack(expected).map_err(machine)?;
        report.state = PackState::NotEnabled.as_str().into();
        return Ok(report);
    }
    if action.confirmation.as_deref() != Some(manifest.id.as_str()) {
        return Err(bad(path, "허용할 팩 id를 그대로 입력해야 함"));
    }
    if op == Op::Develop && place != PackPlace::Project {
        return Err(bad(path, "개발 중 지정에는 현재 프로젝트의 팩 폴더 필요"));
    }
    let explicit = action.interpreter.as_deref().map(Path::new);
    if report.needs_interpreter != explicit.is_some() {
        return Err(bad(
            path,
            "인터프리터 선언과 명시한 절대 경로가 일치해야 함",
        ));
    }
    let _hold = explicit
        .map(Interpreter::pin)
        .transpose()
        .map_err(|e| bad(path, e))?;
    store
        .enable_pack(TrustEntry {
            pack: manifest.id.clone(),
            version: v,
            place,
            digest: files.digest.clone(),
            interpreter: explicit.map(Path::to_path_buf),
            development_folder: (op == Op::Develop).then(|| path.to_path_buf()),
        })
        .map_err(machine)?;
    report.state = if op == Op::Develop {
        PackState::Development
    } else {
        PackState::Enabled
    }
    .as_str()
    .into();
    Ok(report)
}

#[cfg(test)]
mod tests;
