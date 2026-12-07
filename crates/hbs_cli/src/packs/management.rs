//! The resident engine owns pack publication and trust changes. The caller supplies
//! its visible content pin, and the same pinned files survive through the mutation.
use super::{bad, next_step, trust};
use crate::{CliError, Install};
use hbs_bench::{CommandEntry, DriverBody, RunSpec};
use hbs_catalog::{PackPlace, PackState, Registry, RegistryProblem};
use hbs_files::executable_pack::{Files, InstallRefusal, Interpreter, archive};
use hbs_machine_store::{
    read::{PackCandidate, StoreRoot, TrustEntry, TrustReader, pack_states_in_project},
    write::{ConformanceKey, ConformanceLevel, MachineStore},
};
use hbs_schema::{
    Digest,
    language::{LocalizedText, StatusWord},
};
use hbs_wire::{
    Known,
    control::{
        DigestExclusion, DigestMatch, DigestSubject, FILE_CHANGES_MAX, FileChange, FileChangeKind,
        PackAction, PackArgv, PackConflict, PackGrant, PackInspection, PackMember,
        PackOperation as Op, PackPin, PackReport, PackTransport, PackVerification, ReportPlace,
        ReportState, VerificationLevel,
    },
    device::Body,
};
use std::path::{Component, Path, PathBuf};

fn machine(e: hbs_machine_store::read::StoreError) -> CliError {
    CliError::Machine(Box::new(e))
}
fn path_text(path: &Path) -> Result<String, CliError> {
    path.to_str().map(str::to_string).ok_or_else(|| {
        bad(
            path,
            hbs_schema::human_text!("UTF-8 path required", "UTF-8 경로 필요"),
        )
    })
}
fn configured_project(
    folder: Option<&str>,
) -> Result<Option<(PathBuf, hbs_bench::Project)>, CliError> {
    let Some(folder) = folder else {
        return Ok(None);
    };
    let path = Path::new(folder);
    if !path.is_absolute() {
        return Err(bad(
            path,
            hbs_schema::human_text!("absolute project path required", "프로젝트 절대 경로 필요"),
        ));
    }
    trust::project(&path.join(hbs_files::PROJECT_FILE))?
        .filter(|(p, _)| p == path)
        .map(Some)
        .ok_or_else(|| {
            bad(
                path,
                hbs_schema::human_text!(
                    "no project file in the chosen folder",
                    "선택한 폴더에 프로젝트 파일 없음"
                ),
            )
        })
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
    report: &mut PackInspection,
) -> Result<(), CliError> {
    let path = files.folder();
    let manifest = &files.manifest;
    let v = manifest.version;
    for driver in &manifest.drivers {
        report
            .transports
            .extend(driver.transports.iter().map(|t| PackTransport {
                driver: driver.id.as_str().into(),
                transport: t.as_str().into(),
            }));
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
                Some(ConformanceLevel::SelfSimulation) => VerificationLevel::SelfSimulation,
                _ => VerificationLevel::Declared,
            };
            report.verification.push(PackVerification {
                driver: driver.id.as_str().into(),
                capability,
                level: Known::Known(level),
            });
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
        let program = exe.as_deref().map(path_text).transpose()?;
        let args = args
            .into_iter()
            .map(|a| {
                a.into_string().map_err(|_| {
                    bad(
                        path,
                        hbs_schema::human_text!(
                            "UTF-8 run argument required",
                            "UTF-8 실행 인자 필요"
                        ),
                    )
                })
            })
            .collect::<Result<_, _>>()?;
        report.commands.push(PackArgv { program, args });
    }
    Ok(())
}

fn state_word(state: PackState) -> Known<ReportState> {
    Known::Known(match state {
        PackState::Product => ReportState::Product,
        PackState::ProductUnverified => ReportState::ProductUnverified,
        PackState::Enabled => ReportState::Enabled,
        PackState::NotEnabled => ReportState::NotEnabled,
        PackState::Changed => ReportState::Changed,
        PackState::Development => ReportState::Development,
    })
}
fn place_word(place: Option<PackPlace>) -> Known<ReportPlace> {
    Known::Known(match place {
        Some(PackPlace::Product) => ReportPlace::Product,
        Some(PackPlace::User) => ReportPlace::User,
        Some(PackPlace::Project) => ReportPlace::Project,
        None => ReportPlace::Input,
    })
}
fn grant(entry: &TrustEntry) -> Result<PackGrant, CliError> {
    let v = entry.version;
    Ok(PackGrant {
        pin: PackPin {
            id: entry.pack.as_str().into(),
            version: format!("{}.{}.{}", v.major, v.minor, v.patch),
            digest: entry.digest.as_str().into(),
        },
        development: entry.development_folder.is_some(),
        interpreter: entry.interpreter.as_deref().map(path_text).transpose()?,
    })
}
fn inspect_after(
    action: &PackAction,
    install: &Install,
    root: &StoreRoot,
) -> Result<PackReport, CliError> {
    apply(
        &PackAction {
            operation: Known::Known(Op::Inspect),
            expected: None,
            revoke: None,
            ..action.clone()
        },
        install,
        root,
    )
}
/// A grant is revocable even when there are no readable pack bytes. Folder and identity
/// come from the persisted grant and its authorized installation place.
fn unreadable(
    action: &PackAction,
    install: &Install,
    root: &StoreRoot,
    why: LocalizedText,
) -> Result<PackReport, CliError> {
    let path = Path::new(&action.folder);
    if !matches!(action.operation, Known::Known(Op::Inspect | Op::Disable)) {
        return Err(bad(path, why));
    }
    let trust = TrustReader::open(root.clone())
        .and_then(|r| r.read_trust())
        .map_err(machine)?;
    let project = action
        .project
        .as_deref()
        .map(Path::new)
        .filter(|p| p.is_absolute())
        .map(hbs_files::project_pack_place);
    let mut choice = None;
    for e in &trust.entries {
        let g = grant(e)?;
        let same = match (e.place, &e.development_folder) {
            (PackPlace::User, None) => install
                .user_packs()
                .is_some_and(|p| p.join(&g.pin.id).join(&g.pin.version) == path),
            (PackPlace::Project, Some(dir)) => dir == path,
            (PackPlace::Project, None) => {
                project.as_ref().is_some_and(|p| p.join(&g.pin.id) == path)
            }
            _ => false,
        };
        if same
            && action.revoke.as_ref().is_none_or(|v| v == &g)
            && (choice.is_none() || g.development)
        {
            choice = Some((e, g));
        }
    }
    let (entry, g) = choice.ok_or_else(|| bad(path, why))?;
    let mut report = PackReport {
        pin: g.pin.clone(),
        folder: action.folder.clone(),
        place: place_word(Some(entry.place)),
        state: Known::Known(ReportState::Unavailable),
        grant: Some(g.clone()),
        inspection: None,
        conflict: None,
        digest_match: None,
        changes: None,
        conformance: None,
    };
    if action.operation == Known::Known(Op::Disable) {
        if action.expected.as_ref() != Some(&g.pin) || action.revoke.as_ref() != Some(&g) {
            return Err(bad(
                path,
                hbs_schema::human_text!(
                    "the checked permission record changed",
                    "검사한 허용 기록이 바뀜"
                ),
            ));
        }
        MachineStore::open_writer(root.clone())
            .map_err(machine)?
            .disable_current_pack(entry)
            .map_err(machine)?;
        report.grant = None;
    }
    Ok(report)
}
/// The digest the request states, in its one text form (the wire reads only that form; an
/// in-process caller is held to it too).
fn stated(action: &PackAction, path: &Path) -> Result<Option<Digest>, CliError> {
    action
        .expected_digest
        .as_deref()
        .map(|text| {
            Digest::new(text).ok_or_else(|| {
                bad(
                    path,
                    hbs_schema::human_text!(
                        "the expected digest is not sha256: and 64 lowercase hexadecimal digits",
                        "기대 다이제스트가 sha256:와 소문자 16진 64자리가 아님"
                    ),
                )
            })
        })
        .transpose()
}
/// The refusal of a stated digest that the bytes read do not have: both values, nothing written.
pub(crate) fn mismatch(path: &Path, expected: &Digest, actual: &Digest) -> CliError {
    bad(
        path,
        hbs_schema::human_text!(
            |lang| "{}: expected {}, actual {}",
            "{}: 기대 {}, 실제 {}",
            StatusWord::DigestMismatch.text(lang),
            expected.as_str(),
            actual.as_str()
        ),
    )
}
fn matched(subject: DigestSubject, digest: &Digest) -> DigestMatch {
    DigestMatch {
        subject: Known::Known(subject),
        digest: digest.as_str().into(),
    }
}
pub(crate) fn apply(
    action: &PackAction,
    install: &Install,
    root: &StoreRoot,
) -> Result<PackReport, CliError> {
    let path = Path::new(&action.folder);
    let Known::Known(op) = action.operation else {
        return Err(bad(
            path,
            hbs_schema::human_text!(
                "pack operation unknown to this version",
                "이 버전이 모르는 팩 작업"
            ),
        ));
    };
    if !path.is_absolute() {
        return Err(bad(
            path,
            hbs_schema::human_text!(
                "absolute pack folder path required",
                "팩 폴더의 절대 경로 필요"
            ),
        ));
    }
    if op == Op::Template {
        return template(action, install, root);
    }
    let stated = stated(action, path)?;
    if archive::is_archive(path) {
        return from_archive(action, op, stated.as_ref(), install, root);
    }
    let files = match Files::for_install_paired(path) {
        Ok(files) => files,
        Err(why) => return unreadable(action, install, root, why),
    };
    let check = stated
        .map(|expected| {
            if files.digest == expected {
                Ok(matched(DigestSubject::Pack, &expected))
            } else {
                Err(mismatch(path, &expected, &files.digest))
            }
        })
        .transpose()?;
    act(action, op, &files, check, install, root)
}
/// Package UXR-W3H (`hbs_wire.md` "UXR-C4"): a shipped template placed in the project's pack
/// place (`<project>\.hbstudio\packs\<id>`). The engine checks itself that the folder is one
/// directly below its own `templates\` (the path received is not trusted), reads it with the
/// install bounds and publishes it as an install is published, never over anything; a failure
/// leaves nothing. The answer is the inspection of the placed folder. Placing is no permission:
/// no trust is written.
fn template(
    action: &PackAction,
    install: &Install,
    root: &StoreRoot,
) -> Result<PackReport, CliError> {
    let path = Path::new(&action.folder);
    if action.interpreter.is_some()
        || action.expected.is_some()
        || action.confirmation.is_some()
        || action.revoke.is_some()
        || action.expected_digest.is_some()
    {
        return Err(bad(
            path,
            hbs_schema::human_text!(
                "a template is placed with its folder and the project only",
                "템플릿은 폴더와 프로젝트만으로 둔다"
            ),
        ));
    }
    let shipped = path.parent() == Some(install.templates())
        && matches!(path.components().next_back(), Some(Component::Normal(_)))
        && !path
            .components()
            .any(|c| matches!(c, Component::ParentDir | Component::CurDir));
    if !shipped {
        return Err(bad(
            path,
            hbs_schema::human_text!(
                "not a template folder of this installation",
                "이 설치의 템플릿 폴더가 아님"
            ),
        ));
    }
    let (project, _) = configured_project(action.project.as_deref())?.ok_or_else(|| {
        bad(
            path,
            hbs_schema::human_text!(
                "a project is required to place a template",
                "템플릿을 두려면 프로젝트 필요"
            ),
        )
    })?;
    let files = Files::for_install_paired(path).map_err(|why| bad(path, why))?;
    let placed = files
        .place_in_project(&hbs_files::project_pack_place(&project))
        .map_err(|refusal| {
            let reason = refusal.text();
            match refusal {
                InstallRefusal::Placed { folder } => bad(&folder, reason),
                InstallRefusal::Installed { .. } | InstallRefusal::Other(_) => bad(path, reason),
            }
        })?;
    drop(files);
    let inspected = PackAction {
        operation: Known::Known(Op::Inspect),
        folder: path_text(&placed)?,
        ..action.clone()
    };
    apply(&inspected, install, root).map_err(|e| {
        bad(
            &placed,
            hbs_schema::human_text!(
                |lang| "template placed · could not check the placed folder · {}",
                "템플릿을 둠 · 둔 폴더를 검사하지 못함 · {}",
                crate::text::bench_error_in(lang, &e)
            ),
        )
    })
}
/// An archive (ADR 0060): its stated SHA-256 first, then staged into a folder beside the user
/// pack place, read as a folder install, and the staging folder discarded whatever came of it.
/// It is inspected or installed; a permission is for the installed folder.
fn from_archive(
    action: &PackAction,
    op: Op,
    stated: Option<&Digest>,
    install: &Install,
    root: &StoreRoot,
) -> Result<PackReport, CliError> {
    let path = Path::new(&action.folder);
    if !matches!(op, Op::Inspect | Op::Install) {
        return Err(bad(
            path,
            hbs_schema::human_text!(
                "an archive is inspected and installed; permit the installed folder",
                "아카이브는 검사하고 설치한다. 허용은 설치한 폴더에 한다"
            ),
        ));
    }
    let expected = stated.ok_or_else(|| {
        bad(
            path,
            hbs_schema::human_text!(
                |lang| "{}",
                "{}",
                StatusWord::UnavailableNoExpectedDigest.text(lang)
            ),
        )
    })?;
    let staging = install.user_packs().and_then(Path::parent).ok_or_else(|| {
        bad(
            path,
            hbs_schema::human_text!("no user pack location", "사용자 팩 자리 없음"),
        )
    })?;
    let staged = archive::stage(path, expected, staging).map_err(|e| match &e {
        archive::ArchiveError::DigestMismatch { expected, actual } => {
            mismatch(path, expected, actual)
        }
        _ => bad(path, LocalizedText::render(|lang| e.message_in(lang))),
    })?;
    let staged_text = staged.folder().to_str().map(str::to_owned);
    let staged_folder = staged.folder().to_path_buf();
    let result = Files::for_install_paired(staged.folder())
        .map_err(|why| bad(path, why))
        .and_then(|files| {
            let mut shown = action.clone();
            shown.expected_digest = None;
            let report = act(
                &shown,
                op,
                &files,
                Some(matched(DigestSubject::Archive, expected)),
                install,
                root,
            );
            drop(files);
            report
        })
        // A refusal about the staged files names the archive: the staging folder is gone when
        // the person reads it.
        .map_err(|e| match e {
            CliError::Pack { path: at, detail } if at.starts_with(&staged_folder) => {
                bad(path, detail)
            }
            other => other,
        });
    let discarded = staged.discard();
    let mut report = result?;
    if let Err(e) = discarded {
        let done = if op == Op::Install {
            hbs_schema::human_text!("pack version installed", "팩 판 설치됨")
        } else {
            hbs_schema::human_text!("archive inspected", "아카이브 검사함")
        };
        return Err(bad(
            path,
            hbs_schema::human_text!(
                |lang| "{} · {}",
                "{} · {}",
                done.text(lang),
                e.message_in(lang)
            ),
        ));
    }
    if op == Op::Inspect {
        // The inspected files are in the staging folder, which is gone: the report names the
        // archive, and each run path as the archive's entry below it.
        let shown = path_text(path)?;
        report.folder = shown.clone();
        if let (Some(inspection), Some(staged_text)) = (report.inspection.as_mut(), staged_text) {
            for command in &mut inspection.commands {
                for text in command.program.iter_mut().chain(command.args.iter_mut()) {
                    if let Some(rest) = text.strip_prefix(staged_text.as_str()) {
                        *text = format!("{shown}{rest}");
                    }
                }
            }
        }
    }
    Ok(report)
}
/// The listed files that differ from the ones `entry` was given for, the files of now in the
/// manifest's order and then the ones gone, at most [`FILE_CHANGES_MAX`] of them and the count of
/// the rest. `None` when the grant holds no digest per file: what changed is then not known.
fn changed_files(entry: &TrustEntry, files: &Files) -> Option<(Vec<FileChange>, u64)> {
    let granted = entry.listed_files.as_ref()?;
    let now = files.members().iter().filter_map(|(path, file)| {
        let then = granted.get(path);
        let change = match then {
            None => FileChangeKind::Added,
            Some(digest) if *digest != file.digest => FileChangeKind::Modified,
            Some(_) => return None,
        };
        Some(FileChange {
            path: path.clone(),
            change: Known::Known(change),
            granted: then.map(|digest| digest.as_str().to_owned()),
            current: Some(file.digest.as_str().to_owned()),
        })
    });
    let gone = granted
        .iter()
        .filter(|(path, _)| !files.members().iter().any(|(name, _)| name == *path))
        .map(|(path, digest)| FileChange {
            path: path.clone(),
            change: Known::Known(FileChangeKind::Removed),
            granted: Some(digest.as_str().to_owned()),
            current: None,
        });
    let mut changes = now.chain(gone).collect::<Vec<_>>();
    let omitted = changes.len().saturating_sub(FILE_CHANGES_MAX);
    changes.truncate(FILE_CHANGES_MAX);
    Some((changes, omitted as u64))
}

/// Holds the report to the control reply's line: the resident client's IDs are short, and its
/// envelope has its space in the line budget. What has a count of its own (the conformance
/// failures, the one of the most bytes first, then the changed files, the last first) is counted
/// instead of listed until the line fits; a report that still does not fit is refused.
fn fit(report: &mut PackReport, path: &Path) -> Result<(), CliError> {
    loop {
        let length = report
            .encode()
            .map_err(|e| {
                bad(
                    path,
                    hbs_schema::human_text!(
                        |lang| "the pack check result cannot be encoded: {}",
                        "팩 검사 결과를 부호화하지 못함: {}",
                        crate::text::line_fault_in(lang, &e)
                    ),
                )
            })?
            .get()
            .len();
        if length <= hbs_rpc::MAX_LINE_BYTES.saturating_sub(1024) {
            return Ok(());
        }
        let largest = report.conformance.as_ref().and_then(|found| {
            let bytes = |side: &Option<Vec<u8>>| side.as_ref().map_or(0, Vec::len);
            (0..found.failures.len()).max_by_key(|i| {
                bytes(&found.failures[*i].sent) + bytes(&found.failures[*i].received)
            })
        });
        if let (Some(at), Some(found)) = (largest, report.conformance.as_mut()) {
            found.failures.remove(at);
            found.failures_omitted += 1;
        } else if let Some((files, omitted)) = report.changes.as_mut()
            && files.pop().is_some()
        {
            *omitted += 1;
        } else {
            return Err(bad(
                path,
                hbs_schema::human_text!(
                    "the pack check result exceeds the control reply limit",
                    "팩 검사 결과가 제어 응답 한도를 넘음"
                ),
            ));
        }
    }
}

/// The request on read pack files (a folder, or an archive's staging folder): the report, and
/// the change the operation asks for. `check` is the stated digest the files were found to have.
fn act(
    action: &PackAction,
    op: Op,
    files: &Files,
    check: Option<DigestMatch>,
    install: &Install,
    root: &StoreRoot,
) -> Result<PackReport, CliError> {
    let path = files.folder();
    let manifest = &files.manifest;
    let v = manifest.version;
    let pin = PackPin {
        id: manifest.id.as_str().into(),
        version: format!("{}.{}.{}", v.major, v.minor, v.patch),
        digest: files.digest.as_str().into(),
    };
    if op != Op::Inspect && action.expected.as_ref() != Some(&pin) {
        return Err(bad(
            path,
            hbs_schema::human_text!(
                "the current files differ from the shown pack id, version and digest",
                "표시한 팩 id·판·다이제스트와 현재 파일이 다름"
            ),
        ));
    }
    let project = configured_project(action.project.as_deref())?;
    let project_place = project
        .as_ref()
        .map(|(p, _)| hbs_files::project_pack_place(p));
    let place = placement(files, install, project_place.as_deref(), &pin.version);
    let record = TrustReader::open(root.clone())
        .and_then(|r| r.read_trust())
        .map_err(machine)?;
    let admission = record
        .entries
        .iter()
        .filter(|e| {
            Some(e.place) == place
                && e.pack == manifest.id
                && e.version == manifest.version
                && e.development_folder.as_deref().is_none_or(|p| p == path)
        })
        .max_by_key(|e| e.development_folder.is_some());
    let interpreter = action
        .interpreter
        .as_deref()
        .map(Path::new)
        .or_else(|| admission.and_then(|e| e.interpreter.as_deref()));
    if interpreter.is_some_and(|p| !p.is_absolute()) {
        return Err(bad(
            path,
            hbs_schema::human_text!(
                "absolute interpreter path required",
                "인터프리터 절대 경로 필요"
            ),
        ));
    }
    let state = match place {
        Some(PackPlace::Product) => {
            // The check of the loader (`hbs_files.md` 33): a pack with a program of the build by
            // its declarations (package CALC-N2).
            let listed: Vec<(String, hbs_schema::Digest)> = files
                .members()
                .iter()
                .map(|(path, file)| (path.clone(), file.digest.clone()))
                .collect();
            let checked = hbs_files::product_digest(&manifest.id, &listed);
            hbs_files::product_state(&manifest.id, &pin.version, checked.as_ref())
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
            .ok_or_else(|| {
                bad(
                    path,
                    hbs_schema::human_text!("no pack state", "팩 상태 없음"),
                )
            })?
            .state
        }
        None => PackState::NotEnabled,
    };
    let mut inspection = PackInspection {
        license: manifest.license.clone(),
        commands: vec![],
        transports: vec![],
        files: files
            .members()
            .iter()
            .map(|(n, f)| PackMember {
                path: n.to_string(),
                digest: f.digest.as_str().into(),
            })
            .collect(),
        digest_exclusions: DigestExclusion::ALL.map(Known::Known).into(),
        verification: vec![],
        sandbox: false,
        needs_interpreter: false,
    };
    let store = MachineStore::open_writer(root.clone()).map_err(machine)?;
    describe_execution(files, interpreter, &store, &mut inspection)?;
    let needs_interpreter = inspection.needs_interpreter;
    let mut report = PackReport {
        pin,
        folder: path_text(path)?,
        place: place_word(place),
        state: state_word(state),
        inspection: Some(inspection),
        grant: admission.map(grant).transpose()?,
        conflict: None,
        digest_match: check.clone(),
        changes: admission
            .filter(|_| state == PackState::Changed)
            .and_then(|entry| changed_files(entry, files)),
        conformance: None,
    };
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
        RegistryProblem::PackConflict { id, .. } if id == &manifest.id => {
            Some(Known::Known(PackConflict::Conflict))
        }
        RegistryProblem::PackPinAmbiguous { id, .. } if id == &manifest.id => {
            Some(Known::Known(PackConflict::AmbiguousPin))
        }
        _ => None,
    });
    // An oversized review is rejected before any permission or publication is changed.
    fit(&mut report, path)?;
    if op == Op::Inspect {
        return Ok(report);
    }
    // The conformance test (package UXR-W3O), as `hbs pack test` runs it: a permission is neither
    // asked nor given here (a pack whose code the test would start is refused without one, by
    // that same function). The files read above stay held while it runs, so what is tested is
    // what was shown.
    if op == Op::Test {
        // The test starts the interpreter of the permission record, as `hbs pack test` does: a
        // request that names another is refused, or the answer would show a run line that was
        // not run (fix round 1, F3).
        if needs_interpreter
            && let Some(given) = action.interpreter.as_deref().map(Path::new)
            && let Some(granted) = admission.and_then(|e| e.interpreter.as_deref())
            && given != granted
        {
            return Err(bad(
                path,
                hbs_schema::human_text!(
                    "the given interpreter differs from the permission record's · record {} · given {}",
                    "준 인터프리터가 허용 기록과 다름 · 허용 기록 {} · 준 경로 {}",
                    granted.display(),
                    given.display()
                ),
            ));
        }
        let pin = report.pin;
        let found = super::testing::collected(path, install, root)?;
        // The levels the test left in the PC store.
        let mut tested = inspect_after(action, install, root)?;
        if tested.pin != pin {
            return Err(bad(
                path,
                hbs_schema::human_text!(
                    "conformance test run · the pack changed while it ran",
                    "적합성 시험을 돌림 · 도는 동안 팩이 바뀜"
                ),
            ));
        }
        tested.conformance = Some(found);
        fit(&mut tested, path)?;
        return Ok(tested);
    }
    if matches!(op, Op::Develop | Op::Enable) && report.conflict.is_some() {
        return Err(bad(
            path,
            hbs_schema::human_text!(
                "the pack choice is ambiguous in the current registry",
                "현재 레지스트리에서 팩 선택이 모호함"
            ),
        ));
    }
    let subject = next_step::Subject::of(path, manifest);
    let project_hint = project_place
        .as_deref()
        .map_or(next_step::Project::Unknown, next_step::Project::Place);
    if op == Op::Install {
        let dest = files
            .install_to(install.user_packs().ok_or_else(|| {
                bad(
                    path,
                    hbs_schema::human_text!("no user pack location", "사용자 팩 자리 없음"),
                )
            })?)
            .map_err(|refusal| {
                // The refusal's words in both languages (`InstallRefusal::text`).
                let reason = refusal.text();
                match refusal {
                    InstallRefusal::Installed { folder } => {
                        bad(path, next_step::installed(reason, &subject, &folder))
                    }
                    InstallRefusal::Placed { .. } | InstallRefusal::Other(_) => bad(path, reason),
                }
            })?;
        let mut inspected = action.clone();
        inspected.folder = path_text(&dest)?;
        inspected.operation = Known::Known(Op::Inspect);
        // The installed folder is read again for its report; the stated digest was the input's.
        inspected.expected_digest = None;
        let mut published = apply(&inspected, install, root).map_err(|e| {
            bad(
                &dest,
                hbs_schema::human_text!(
                    |lang| "pack version installed · could not check the installed folder again · {}",
                    "팩 판 설치됨 · 설치한 폴더를 다시 검사하지 못함 · {}",
                    crate::text::bench_error_in(lang, &e)
                ),
            )
        })?;
        if published.pin != report.pin {
            return Err(bad(
                &dest,
                hbs_schema::human_text!(
                    "pack version installed · contents changed after installing",
                    "팩 판 설치됨 · 설치 뒤 내용이 바뀜"
                ),
            ));
        }
        published.digest_match = check;
        return Ok(published);
    }
    let place = place.filter(|p| *p != PackPlace::Product).ok_or_else(|| {
        let reason = hbs_schema::human_text!(
            "a user or project pack location is required",
            "사용자 또는 프로젝트 팩 자리 필요"
        );
        // A folder in no place can be installed or copied and then permitted (package
        // REV-HINT); a product pack needs no permission, and a disable has nothing to revoke.
        let verb = match op {
            Op::Enable => Some(next_step::Verb::Enable),
            Op::Develop => Some(next_step::Verb::Develop),
            _ => None,
        };
        match verb.filter(|_| place.is_none()) {
            Some(verb) => bad(
                path,
                next_step::outside_places(
                    reason,
                    &subject,
                    install.user_packs(),
                    &project_hint,
                    verb,
                ),
            ),
            None => bad(path, reason),
        }
    })?;
    if op == Op::Disable {
        let expected = admission.ok_or_else(|| {
            bad(
                path,
                hbs_schema::human_text!(
                    "no permission record for this pack location",
                    "이 팩 위치의 허용 기록 없음"
                ),
            )
        })?;
        if action.revoke.is_none() || action.revoke != report.grant {
            return Err(bad(
                path,
                hbs_schema::human_text!(
                    "the checked permission record changed",
                    "검사한 허용 기록이 바뀜"
                ),
            ));
        }
        store.disable_current_pack(expected).map_err(machine)?;
        return inspect_after(action, install, root);
    }
    if action.confirmation.as_deref() != Some(manifest.id.as_str()) {
        return Err(bad(
            path,
            next_step::confirmation(
                hbs_schema::human_text!(
                    "type the pack id exactly to permit it",
                    "허용할 팩 id를 그대로 입력해야 함"
                ),
                manifest.id.as_str(),
            ),
        ));
    }
    if op == Op::Develop && place != PackPlace::Project {
        return Err(bad(
            path,
            next_step::development_needs_project(
                hbs_schema::human_text!(
                    "marking a pack in development needs a pack folder of the current project",
                    "개발 중 지정에는 현재 프로젝트의 팩 폴더 필요"
                ),
                &subject,
                &project_hint,
            ),
        ));
    }
    let explicit = action.interpreter.as_deref().map(Path::new);
    if needs_interpreter != explicit.is_some() {
        return Err(bad(
            path,
            next_step::interpreter(
                hbs_schema::human_text!(
                    "the interpreter declaration and the given absolute path must agree",
                    "인터프리터 선언과 명시한 절대 경로가 일치해야 함"
                ),
                &subject,
                if op == Op::Develop {
                    next_step::Verb::Develop
                } else {
                    next_step::Verb::Enable
                },
            ),
        ));
    }
    let _hold = explicit
        .map(Interpreter::pin_paired)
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
            listed_files: super::granted_files(files.members()),
        })
        .map_err(machine)?;
    inspect_after(action, install, root)
}

#[cfg(test)]
mod tests;
