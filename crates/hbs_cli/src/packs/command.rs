//! Immutable pack bytes and interpreter selection for one prepared bench run.
pub(crate) mod host;
pub(crate) mod values;
use crate::loader::PackFiles;
use hbs_bench::{CommandEntry, RunSpec};
use hbs_catalog::{CommandId, CommandKind, CommandLookup, CommandOrigin, PackState, Registry};
use hbs_files::executable_pack::{Files, Interpreter};
use hbs_machine_store::read::{StoreRoot, TrustEntry, TrustReader};
use hbs_schema::TypeName;
use hbs_schema::language::LocalizedText;
use std::{ffi::OsString, path::Path, sync::Arc};

#[derive(Debug, Clone)]
pub(crate) struct Program {
    pub pack: TypeName,
    pub command: CommandId,
    pub launch: hbs_link::command::PackProgram,
    _files: Arc<Files>,
    _interpreter: Option<Arc<Interpreter>>,
}
pub(crate) fn selected(
    id: &CommandId,
    registry: &Registry,
    candidates: &[PackFiles],
    root: &StoreRoot,
) -> Result<Program, LocalizedText> {
    let CommandLookup::Found(def) = registry.command(&id.name) else {
        return Err(hbs_schema::human_text!(
            "no declaration of the command",
            "명령 선언 없음"
        ));
    };
    let (CommandOrigin::Pack(name), CommandKind::Code { .. }) = (&def.origin, &def.kind) else {
        return Err(hbs_schema::human_text!(
            "not a code command of an external pack",
            "외부 팩의 코드 명령이 아님"
        ));
    };
    let pack = registry
        .packs()
        .iter()
        .find(|p| {
            p.selected
                && &p.id == name
                && matches!(
                    p.state,
                    PackState::Enabled | PackState::Development | PackState::Product
                )
        })
        .ok_or_else(|| {
            hbs_schema::human_text!(
                "the selected pack is not permitted to run",
                "선택한 팩의 실행 허용 없음"
            )
        })?;
    let (_, place) = located(pack, candidates)?;
    let files = Arc::new(Files::read_paired(&place.folder)?);
    if def.id != *id || files.manifest.id != *name || files.digest != pack.digest {
        return Err(hbs_schema::human_text!(
            "the identity or the digest of the pack to run changed",
            "실행할 팩의 신원 또는 다이제스트가 달라짐"
        ));
    }
    let text = id.as_text();
    let run = files
        .manifest
        .commands
        .iter()
        .find_map(|entry| match entry {
            CommandEntry::Code(c) if c.id.value == text => Some(&c.run),
            _ => None,
        })
        .ok_or_else(|| {
            hbs_schema::human_text!(
                "the pack has no run declaration of the command",
                "팩에 명령의 실행 선언 없음"
            )
        })?;
    let entry = launch_trust(&files, place, root)?;
    let (launch, interpreter) = launch(&files, entry.as_ref(), run)?;
    Ok(Program {
        pack: name.clone(),
        command: id.clone(),
        launch,
        _files: files,
        _interpreter: interpreter.map(Arc::new),
    })
}
/// The one folder of `pack` among those the load read, with its place in them.
pub(crate) fn located<'a>(
    pack: &hbs_catalog::PackEntry,
    candidates: &'a [PackFiles],
) -> Result<(usize, &'a PackFiles), LocalizedText> {
    let mut places = candidates.iter().enumerate().filter(|(_, p)| {
        p.id.as_ref() == Some(&pack.id)
            && p.digest.as_ref() == Some(&pack.digest)
            && p.state == pack.state
            && pack.places.contains(&p.place)
    });
    let place = places.next().ok_or_else(|| {
        hbs_schema::human_text!(
            "no run location matches the permitted pack",
            "허용한 팩과 일치하는 실행 위치 없음"
        )
    })?;
    if places.next().is_some() {
        return Err(hbs_schema::human_text!(
            "the same pack has two or more run locations",
            "같은 팩의 실행 위치가 둘 이상"
        ));
    }
    Ok(place)
}
pub(crate) fn launch_trust(
    files: &Files,
    place: &PackFiles,
    root: &StoreRoot,
) -> Result<Option<TrustEntry>, LocalizedText> {
    if !matches!(
        place.state,
        PackState::Enabled | PackState::Development | PackState::Product
    ) {
        return Err(hbs_schema::human_text!(
            "pack not permitted to run · {}",
            "실행을 허용하지 않은 팩 · {}",
            place.state.as_str()
        ));
    }
    let trust = TrustReader::open(root.clone())
        .and_then(|r| r.read_trust())
        .map_err(|e| {
            hbs_schema::human_text!(
                |lang| "pack permission record: {}",
                "팩 허용 기록: {}",
                crate::text::machine_error_in(lang, &e)
            )
        })?;
    let entry = trust.entries.into_iter().find(|e| {
        e.pack == files.manifest.id
            && e.version == files.manifest.version
            && e.place == place.place
            && match place.state {
                PackState::Development => {
                    place.place == hbs_catalog::PackPlace::Project
                        && e.development_folder.as_deref() == Some(files.folder())
                }
                _ => e.development_folder.is_none() && e.digest == files.digest,
            }
    });
    if place.state != PackState::Product && entry.is_none() {
        return Err(hbs_schema::human_text!(
            "no permission record of the current digest, which running needs",
            "실행에 필요한 현재 다이제스트의 허용 기록 없음"
        ));
    }
    Ok(entry)
}
pub(crate) fn launch(
    files: &Files,
    entry: Option<&TrustEntry>,
    run: &RunSpec,
) -> Result<(hbs_link::command::PackProgram, Option<Interpreter>), LocalizedText> {
    let (exe, args) = declared_argv(files, run, entry.and_then(|e| e.interpreter.as_deref()))?;
    let exe = exe.ok_or_else(|| {
        hbs_schema::human_text!(
            "the trust record names no absolute Python path",
            "신뢰 기록에 지정한 Python 절대 경로 없음"
        )
    })?;
    let pin = match run {
        RunSpec::Program { .. } => None,
        RunSpec::Interpreter { .. } => Some(Interpreter::pin_paired(&exe)?),
    };
    Ok((
        hbs_link::command::PackProgram {
            executable: exe,
            args,
            directory: files.folder().to_owned(),
            manifest_sha256: files.digest.hex().into(),
            version: env!("CARGO_PKG_VERSION").into(),
        },
        pin,
    ))
}

/// Resolve exactly the argv shown on inspection and handed to the process owner.
/// An unchosen interpreter has no executable; inspecting a pack launches nothing.
pub(super) fn declared_argv(
    files: &Files,
    run: &RunSpec,
    chosen: Option<&Path>,
) -> Result<(Option<std::path::PathBuf>, Vec<OsString>), LocalizedText> {
    Ok(match run {
        RunSpec::Program { program } => {
            let exe = &files.member_paired(program)?.path;
            if !exe
                .extension()
                .and_then(|s| s.to_str())
                .is_some_and(|s| s.eq_ignore_ascii_case("exe"))
            {
                return Err(hbs_schema::human_text!(
                    "the program of a pack must be a listed native exe",
                    "팩의 프로그램은 목록에 든 네이티브 exe여야 함"
                ));
            }
            (Some(exe.to_owned()), Vec::new())
        }
        RunSpec::Interpreter { interpreter, args } => {
            // The one interpreter a declaration may name; the pack manager's next step for a
            // pack that needs an interpreter names it (`hbs_schema::next_step::INTERPRETER`).
            if interpreter.as_str() != hbs_schema::next_step::INTERPRETER {
                return Err(hbs_schema::human_text!(
                    "interpreter {} is not supported",
                    "지원하지 않는 인터프리터 {}",
                    interpreter.as_str()
                ));
            }
            let (script, tail) = args.split_first().ok_or_else(|| {
                hbs_schema::human_text!(
                    "the pack declares no Python file",
                    "팩에 선언된 Python 파일 없음"
                )
            })?;
            if script.starts_with('-')
                || !Path::new(script)
                    .extension()
                    .and_then(|s| s.to_str())
                    .is_some_and(|s| s.eq_ignore_ascii_case("py"))
            {
                return Err(hbs_schema::human_text!(
                    "a Python file argument is required",
                    "Python 파일 인자가 필요함"
                ));
            }
            let listed = files.member_paired(script)?;
            let mut argv: Vec<OsString> = ["-X", "utf8", "-u", "-B"].map(OsString::from).into();
            argv.push(listed.path.as_os_str().to_owned());
            argv.extend(tail.iter().map(OsString::from));
            (chosen.map(Path::to_path_buf), argv)
        }
    })
}
