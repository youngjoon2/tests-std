//! Immutable pack bytes and interpreter selection for one prepared bench run.
pub(crate) mod values;
use crate::loader::PackFiles;
use hbs_bench::{CommandEntry, RunSpec};
use hbs_catalog::{CommandId, CommandKind, CommandLookup, CommandOrigin, PackState, Registry};
use hbs_files::executable_pack::{Files, Interpreter};
use hbs_machine_store::read::{StoreRoot, TrustEntry, TrustReader};
use hbs_schema::TypeName;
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
) -> Result<Program, String> {
    let CommandLookup::Found(def) = registry.command(&id.name) else {
        return Err("명령 선언 없음".into());
    };
    let (CommandOrigin::Pack(name), CommandKind::Code { .. }) = (&def.origin, &def.kind) else {
        return Err("외부 팩의 코드 명령이 아님".into());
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
        .ok_or("선택한 팩의 실행 허용 없음")?;
    let mut places = candidates.iter().filter(|p| {
        p.id.as_ref() == Some(name)
            && p.digest.as_ref() == Some(&pack.digest)
            && p.state == pack.state
            && pack.places.contains(&p.place)
    });
    let place = places.next().ok_or("허용한 팩과 일치하는 실행 위치 없음")?;
    if places.next().is_some() {
        return Err("같은 팩의 실행 위치가 둘 이상".into());
    }
    let files = Arc::new(Files::read(&place.folder)?);
    if def.id != *id || files.manifest.id != *name || files.digest != pack.digest {
        return Err("실행할 팩의 신원 또는 다이제스트가 달라짐".into());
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
        .ok_or("팩에 명령의 실행 선언 없음")?;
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
pub(crate) fn launch_trust(
    files: &Files,
    place: &PackFiles,
    root: &StoreRoot,
) -> Result<Option<TrustEntry>, String> {
    if !matches!(
        place.state,
        PackState::Enabled | PackState::Development | PackState::Product
    ) {
        return Err(format!(
            "실행을 허용하지 않은 팩 · {}",
            place.state.as_str()
        ));
    }
    let trust = TrustReader::open(root.clone())
        .and_then(|r| r.read_trust())
        .map_err(|e| format!("팩 허용 기록: {e:?}"))?;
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
        return Err("실행에 필요한 현재 해시의 허용 기록 없음".into());
    }
    Ok(entry)
}
pub(crate) fn launch(
    files: &Files,
    entry: Option<&TrustEntry>,
    run: &RunSpec,
) -> Result<(hbs_link::command::PackProgram, Option<Interpreter>), String> {
    let (exe, args) = declared_argv(files, run, entry.and_then(|e| e.interpreter.as_deref()))?;
    let exe = exe.ok_or("신뢰 기록에 지정한 Python 절대 경로 없음")?;
    let pin = match run {
        RunSpec::Program { .. } => None,
        RunSpec::Interpreter { .. } => Some(Interpreter::pin(&exe)?),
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
) -> Result<(Option<std::path::PathBuf>, Vec<OsString>), String> {
    Ok(match run {
        RunSpec::Program { program } => {
            let exe = &files.member(program)?.path;
            if !exe
                .extension()
                .and_then(|s| s.to_str())
                .is_some_and(|s| s.eq_ignore_ascii_case("exe"))
            {
                return Err("팩의 프로그램은 목록에 든 네이티브 exe여야 함".into());
            }
            (Some(exe.to_owned()), Vec::new())
        }
        RunSpec::Interpreter { interpreter, args } => {
            if interpreter.as_str() != "python" {
                return Err(format!("지원하지 않는 인터프리터 {}", interpreter.as_str()));
            }
            let (script, tail) = args.split_first().ok_or("팩에 선언된 Python 파일 없음")?;
            if script.starts_with('-')
                || !Path::new(script)
                    .extension()
                    .and_then(|s| s.to_str())
                    .is_some_and(|s| s.eq_ignore_ascii_case("py"))
            {
                return Err("Python 파일 인자가 필요함".into());
            }
            let listed = files.member(script)?;
            let mut argv: Vec<OsString> = ["-X", "utf8", "-u", "-B"].map(OsString::from).into();
            argv.push(listed.path.as_os_str().to_owned());
            argv.extend(tail.iter().map(OsString::from));
            (chosen.map(Path::to_path_buf), argv)
        }
    })
}
