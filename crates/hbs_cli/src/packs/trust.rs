use super::{Pack, absolute, bad, line, next_step, read, report};
use crate::{CliError, Install, PackEnableCode, PackEnableRequest, PackListCode, PackListRequest};
use hbs_bench::{CommandEntry, DriverBody, RunSpec};
use hbs_catalog::{PackPlace, PackState};
use hbs_machine_store::{
    read::{PackCandidate, StoreRoot, TrustEntry, TrustReader, pack_states_in_project},
    write::MachineStore,
};
use std::{
    io::{BufRead, Read, Write},
    path::{Path, PathBuf},
};

fn machine(error: hbs_machine_store::read::StoreError) -> CliError {
    CliError::Machine(Box::new(error))
}
fn version(version: hbs_bench::Version) -> String {
    format!("{}.{}.{}", version.major, version.minor, version.patch)
}

pub(super) fn project(start: &Path) -> Result<Option<(PathBuf, hbs_bench::Project)>, CliError> {
    let start = absolute(start)?;
    let root = hbs_files::find_project(&start).map_err(|error| CliError::Project {
        path: start.clone(),
        error,
    })?;
    root.map(|root| {
        let path = root.join(hbs_files::PROJECT_FILE);
        let input =
            hbs_files::read_input_limited(&path, None, hbs_files::InputClass::Project.limits())
                .map_err(|error| match error {
                    hbs_files::InputError::Read { detail, .. } => bad(
                        &path,
                        hbs_schema::human_text!(
                            |lang| "could not read file: {}",
                            "파일을 읽지 못했다: {}",
                            crate::presentation::raw_in(
                                lang,
                                crate::presentation::Raw::Os,
                                &detail
                            )
                        ),
                    ),
                    hbs_files::InputError::Limit { exceeded, .. } => {
                        bad(&path, super::limit_words(&exceeded))
                    }
                    other => CliError::Input(other),
                })?;
        let tree = hbs_files::parse_toml(&input.bytes)
            .map_err(|error| bad(&path, super::not_toml(&input.bytes, &error)))?;
        let decoded = hbs_bench::decode_project(&tree);
        let value = decoded
            .value
            .ok_or_else(|| bad(&path, super::findings(&input.bytes, &decoded.diagnostics)))?;
        Ok((root, value))
    })
    .transpose()
}

/// The place of `pack`'s folder: exactly the user place's `<id>\<version>` or a project's
/// `<project>\.hbstudio\packs\<id>`. `verb` is the command the refusal's next step names.
pub(super) fn place(
    pack: &Pack,
    install: &Install,
    verb: next_step::Verb,
) -> Result<PackPlace, CliError> {
    let folder = &pack.found.folder;
    if folder == &absolute(install.packs())?.join(pack.manifest.id.as_str()) {
        return Err(bad(
            folder,
            hbs_schema::human_text!(
                "Product packs are verified against the installation manifest",
                "제품 팩은 설치 확인 표로만 확인한다",
            ),
        ));
    }
    if let Some(user) = install.user_packs()
        && folder
            == &absolute(user)?
                .join(pack.manifest.id.as_str())
                .join(version(pack.manifest.version))
    {
        return Ok(PackPlace::User);
    }
    let project = project(&folder.join("pack.toml"))?;
    let project_place = project
        .as_ref()
        .map(|(root, _)| hbs_files::project_pack_place(root));
    if let Some(place) = &project_place
        && folder == &place.join(pack.manifest.id.as_str())
    {
        return Ok(PackPlace::Project);
    }
    // The next step names the user place `hbs.exe` was given and the pack place of the project
    // the folder is in, or its form when it is in none (package REV-HINT).
    let user = install.user_packs().map(absolute).transpose()?;
    Err(bad(
        folder,
        next_step::outside_places(
            hbs_schema::human_text!(
                "Folder is outside the user and project pack locations",
                "사용자 또는 프로젝트 팩 자리에 설치된 폴더가 아님",
            ),
            &next_step::Subject::of(folder, &pack.manifest),
            user.as_deref(),
            &project_place
                .as_deref()
                .map_or(next_step::Project::Unknown, next_step::Project::Place),
            verb,
        ),
    ))
}

pub(crate) fn enable(
    request: &PackEnableRequest,
    install: &Install,
    root: &StoreRoot,
    input: &mut dyn BufRead,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<PackEnableCode, CliError> {
    let result = enable_inner(request, install, root, input, out, err, false);
    if let Err(error) = &result {
        report(error, err);
    }
    result
}

/// `hbs pack dev <folder>` (ADR 0060): what `enable` shows and asks, of a pack folder of a
/// project only, and the record of that folder in development (the grant follows the folder's
/// files as they change, holds in its project only, and an unattended permit cannot use it).
pub(crate) fn develop(
    request: &PackEnableRequest,
    install: &Install,
    root: &StoreRoot,
    input: &mut dyn BufRead,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<PackEnableCode, CliError> {
    let result = enable_inner(request, install, root, input, out, err, true);
    if let Err(error) = &result {
        report(error, err);
    }
    result
}

/// `hbs pack disable <id>` (ADR 0060): every permission of the pack on this PC, ordinary and in
/// development, each named as it goes. None is `NothingRecorded` and writes nothing.
pub(crate) fn disable(
    request: &crate::PackDisableRequest,
    root: &StoreRoot,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<crate::PackDisableCode, CliError> {
    let id = request.id.as_str();
    let result = MachineStore::open_writer(root.clone())
        .and_then(|store| store.disable_pack_everywhere(&request.id))
        .map_err(machine)
        .and_then(|removed| {
            if removed.is_empty() {
                crate::text::say(
                    err,
                    &crate::console_format!(
                        "hbs: Pack {id}: no permission recorded on this PC",
                        "hbs: 팩 {id}: 이 PC에 허용 기록 없음"
                    ),
                );
                return Ok(crate::PackDisableCode::NothingRecorded);
            }
            for entry in &removed {
                let v = version(entry.version);
                line(
                    out,
                    match &entry.development_folder {
                        Some(folder) => crate::console_format!(
                            "Permission revoked: {id} {v} · {} · {}",
                            "허용 해제: {id} {v} · {} · {}",
                            hbs_schema::language::StatusWord::InDevelopment
                                .text(crate::presentation::language()),
                            folder.display()
                        ),
                        None => crate::console_format!(
                            "Permission revoked: {} {id} {v} {}",
                            "허용 해제: {} {id} {v} {}",
                            entry.place.as_str(),
                            entry.digest.as_str()
                        ),
                    },
                )?;
            }
            Ok(crate::PackDisableCode::Disabled)
        });
    if let Err(error) = &result {
        report(error, err);
    }
    result
}

/// The line of an enable that records nothing because the confirmation was not the pack id
/// (FR-FNB-21): the line read was another text, or the input ended before a whole line.
fn not_enabled(err: &mut dyn Write, id: &str, ended: bool) {
    let text = if ended {
        crate::console_format!(
            "hbs: Pack {id}: permission not recorded: the input ended before a line with the pack id",
            "hbs: 팩 {id}: 허용을 기록하지 않았다: 팩 id의 줄 전에 입력이 끝났다"
        )
    } else {
        crate::console_format!(
            "hbs: Pack {id}: permission not recorded: the line read is not the pack id",
            "hbs: 팩 {id}: 허용을 기록하지 않았다: 읽은 줄이 팩 id가 아니다"
        )
    };
    crate::text::say(err, &text);
}

/// What a pack's run declaration starts, as the person allowing it reads it: the listed
/// program, or the interpreter and its arguments (FR-FNB-16).
fn run_text(run: &RunSpec) -> String {
    match run {
        RunSpec::Program { program } => {
            crate::console_format!("program {program}", "프로그램 {program}")
        }
        RunSpec::Interpreter { interpreter, args } => crate::console_format!(
            "interpreter {} with {}",
            "인터프리터 {}, 인자 {}",
            interpreter.as_str(),
            args.join(" ")
        ),
    }
}

fn enable_inner(
    request: &PackEnableRequest,
    install: &Install,
    root: &StoreRoot,
    input: &mut dyn BufRead,
    out: &mut dyn Write,
    err: &mut dyn Write,
    development: bool,
) -> Result<PackEnableCode, CliError> {
    let pack = read(&request.folder)?;
    let verb = if development {
        next_step::Verb::Develop
    } else {
        next_step::Verb::Enable
    };
    let place = place(&pack, install, verb)?;
    let subject = next_step::Subject::of(&pack.found.folder, &pack.manifest);
    if development && place != PackPlace::Project {
        // A pack of the user place: the project it would be copied to is not known.
        return Err(bad(
            &request.folder,
            next_step::development_needs_project(
                hbs_schema::human_text!(
                    "marking a pack in development needs a pack folder of a project",
                    "개발 중 지정에는 프로젝트의 팩 폴더 필요"
                ),
                &subject,
                &next_step::Project::Unknown,
            ),
        ));
    }
    let runs = pack
        .manifest
        .drivers
        .iter()
        .filter_map(|driver| match &driver.body {
            DriverBody::Run(run) => Some(run),
            _ => None,
        })
        .chain(
            pack.manifest
                .commands
                .iter()
                .filter_map(|command| match command {
                    CommandEntry::Code(command) => Some(&command.run),
                    _ => None,
                }),
        )
        .collect::<Vec<_>>();
    let needs_interpreter = runs
        .iter()
        .any(|run| matches!(run, RunSpec::Interpreter { .. }));
    if needs_interpreter != request.interpreter.is_some()
        || request
            .interpreter
            .as_ref()
            .is_some_and(|path| !path.is_absolute())
    {
        return Err(bad(
            &request.folder,
            next_step::interpreter(
                hbs_schema::human_text!(
                    "A declared interpreter requires one explicit absolute path. A pack without an interpreter declaration accepts no path",
                    "인터프리터 선언에는 명시한 절대 경로 하나가 필요하고 선언이 없으면 경로를 받지 않음",
                ),
                &subject,
                verb,
            ),
        ));
    }
    line(
        out,
        crate::console_format!(
            "Pack {} {}",
            "팩 {} {}",
            pack.manifest.id.as_str(),
            version(pack.manifest.version)
        ),
    )?;
    line(
        out,
        crate::console_format!("License: {}", "라이선스: {}", pack.manifest.license),
    )?;
    if runs.is_empty() {
        line(out, crate::presentation::label("No code", "코드 없음"))?;
    }
    for run in &runs {
        line(
            out,
            crate::console_format!("Execution declaration: {}", "실행 선언: {}", run_text(run)),
        )?;
    }
    if let Some(path) = &request.interpreter {
        line(
            out,
            crate::console_format!("Interpreter: {}", "인터프리터: {}", path.display()),
        )?;
    }
    for driver in &pack.manifest.drivers {
        line(
            out,
            crate::console_format!(
                "Driver {} transports: {}",
                "드라이버 {} 통신 수단: {}",
                driver.id.as_str(),
                driver
                    .transports
                    .iter()
                    .map(|name| name.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
        )?;
    }
    for (name, file) in &pack.files {
        line(
            out,
            crate::console_format!("file {name} {}", "파일 {name} {}", file.digest.as_str()),
        )?;
    }
    line(
        out,
        crate::console_format!("Pack digest: {}", "팩 다이제스트: {}", pack.digest.as_str()),
    )?;
    line(
        out,
        crate::presentation::label(
            "The digest excludes external code, the interpreter and physical equipment. No sandbox",
            "다이제스트 범위 밖: 외부 코드, 인터프리터, 실제 장비. 샌드박스 없음",
        ),
    )?;
    if development {
        line(
            out,
            crate::console_format!(
                "{}: {} · the permission follows this folder's files as they change; it holds in this project only, and an unattended permit cannot use it",
                "{}: {} · 이 폴더의 파일이 바뀌어도 허용이 이어진다. 이 프로젝트 안에서만 유효하고 무인 실행 허가에는 쓸 수 없다",
                hbs_schema::language::StatusWord::InDevelopment
                    .text(crate::presentation::language()),
                pack.found.folder.display()
            ),
        )?;
    }
    line(
        out,
        crate::console_format!(
            "Enter the exact pack ID to permit: {}",
            "허용할 팩 id를 그대로 입력: {}",
            pack.manifest.id.as_str()
        ),
    )?;
    out.flush().map_err(|error| {
        bad(
            &request.folder,
            super::os_words(hbs_schema::human_text!("Output", "출력"), &error),
        )
    })?;
    let mut confirmation = Vec::new();
    input
        .take(4097)
        .read_until(b'\n', &mut confirmation)
        .map_err(|error| {
            bad(
                &request.folder,
                super::os_words(
                    hbs_schema::human_text!("Confirmation input", "확인 입력"),
                    &error,
                ),
            )
        })?;
    if confirmation.len() > 4096 || confirmation.last() != Some(&b'\n') {
        not_enabled(err, pack.manifest.id.as_str(), confirmation.len() <= 4096);
        return Ok(PackEnableCode::IdMismatch);
    }
    if confirmation.last() == Some(&b'\n') {
        confirmation.pop();
        if confirmation.last() == Some(&b'\r') {
            confirmation.pop();
        }
    }
    if confirmation != pack.manifest.id.as_str().as_bytes() {
        not_enabled(err, pack.manifest.id.as_str(), false);
        return Ok(PackEnableCode::IdMismatch);
    }
    let current = read(&request.folder)?;
    if current.digest != pack.digest {
        return Err(bad(
            &request.folder,
            hbs_schema::human_text!(
                "Pack bytes changed during confirmation",
                "확인하는 동안 팩 바이트가 바뀜",
            ),
        ));
    }
    MachineStore::open_writer(root.clone())
        .map_err(machine)?
        .enable_pack(TrustEntry {
            pack: pack.manifest.id,
            version: pack.manifest.version,
            place,
            digest: pack.digest.clone(),
            development_folder: development.then(|| pack.found.folder.clone()),
            listed_files: super::granted_files(&pack.files),
            interpreter: request.interpreter.clone(),
        })
        .map_err(machine)?;
    line(
        out,
        if development {
            crate::console_format!(
                "In development recorded: {}",
                "개발 중 기록: {}",
                pack.found.folder.display()
            )
        } else {
            crate::console_format!(
                "Permission recorded: {}",
                "허용 기록: {}",
                pack.digest.as_str()
            )
        },
    )?;
    Ok(PackEnableCode::Enabled)
}

pub(crate) fn list(
    request: &PackListRequest,
    install: &Install,
    root: &StoreRoot,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<PackListCode, CliError> {
    let result = list_inner(request, install, root, out);
    if let Err(error) = &result {
        report(error, err);
    }
    result
}

/// The folder `pack list` was given is a folder (BB3 FN-F8): a path that is no folder is refused
/// with that cause, before a project is looked for above it. Before, a missing folder inside a
/// project listed the packs of that project.
fn given_folder(folder: &Path) -> Result<(), CliError> {
    let no_folder = || {
        bad(
            folder,
            hbs_schema::human_text!("No such folder", "폴더 없음"),
        )
    };
    match std::fs::metadata(folder) {
        Ok(metadata) if metadata.is_dir() => Ok(()),
        Ok(_) => Err(no_folder()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Err(no_folder()),
        Err(error) => Err(bad(
            folder,
            super::os_words(
                hbs_schema::human_text!("Could not read the folder", "폴더를 읽지 못함"),
                &error,
            ),
        )),
    }
}

fn list_inner(
    request: &PackListRequest,
    install: &Install,
    root: &StoreRoot,
    out: &mut dyn Write,
) -> Result<PackListCode, CliError> {
    if let Some(folder) = &request.project {
        given_folder(folder)?;
    }
    let project = request
        .project
        .as_ref()
        .map(|folder| project(&folder.join(hbs_files::PROJECT_FILE)))
        .transpose()?
        .flatten();
    if let Some(folder) = &request.project
        && project.is_none()
    {
        return Err(bad(
            folder,
            hbs_schema::human_text!("No project file", "프로젝트 파일 없음"),
        ));
    }
    let places = hbs_files::PackPlaces {
        product: Some(absolute(install.packs())?),
        user: install.user_packs().map(absolute).transpose()?,
        project: project
            .as_ref()
            .map(|(root, _)| hbs_files::project_pack_place(root)),
    };
    let mut parts =
        hbs_files::load_registry(&places, project.as_ref().map(|(_, project)| project), &[]);
    apply_trust(&mut parts, root, places.project.as_deref())?;
    // Each pack's line, then (ADR 0066) the line of its CSV map when the registry selected it:
    // the registry is built of the parts after the lines are made.
    let mut listed: Vec<(PackPlace, hbs_schema::TypeName, String, String)> = Vec::new();
    for part in &parts.packs {
        if let Some(manifest) = &part.manifest {
            let status = match part.state {
                PackState::Product => hbs_schema::language::StatusWord::ProductLocationVerified
                    .text(crate::presentation::language()),
                PackState::ProductUnverified => {
                    hbs_schema::language::StatusWord::ProductLocationUnverified
                        .text(crate::presentation::language())
                }
                PackState::NotEnabled => hbs_schema::language::StatusWord::NotPermitted
                    .text(crate::presentation::language()),
                PackState::Changed => hbs_schema::language::StatusWord::ChangedSinceApproval
                    .text(crate::presentation::language()),
                PackState::Development => hbs_schema::language::StatusWord::InDevelopment
                    .text(crate::presentation::language()),
                PackState::Enabled => hbs_schema::language::StatusWord::ExplicitlyPermitted
                    .text(crate::presentation::language()),
            };
            listed.push((
                part.place,
                manifest.id.clone(),
                manifest.version.clone(),
                format!(
                    "{} {} {} {status} {}",
                    part.place.as_str(),
                    manifest.id.as_str(),
                    manifest.version,
                    part.digest.as_ref().map_or(
                        hbs_schema::language::StatusWord::NotProvided
                            .text(crate::presentation::language()),
                        |digest| digest.as_str()
                    )
                ),
            ));
        }
    }
    let registry = hbs_catalog::Registry::build(parts, hbs_schema::UnitTable::product());
    let maps = registry.csv_maps();
    for (place, id, version, text) in listed {
        line(out, text)?;
        let map = maps.iter().find(|map| {
            map.origin.place == place && map.origin.pack == id && map.origin.version == version
        });
        if let Some(map) = map {
            line(out, map_line(map))?;
        }
    }
    let mut failed = false;
    // Each problem in the words `hbs check` gives it (FR-VER-6): its line, or the 7.3 lines
    // of the diagnostics of its pack file.
    let folder_of = |place: PackPlace, folder: &str| {
        let root = match place {
            PackPlace::Product => places.product.clone(),
            PackPlace::User => places.user.clone(),
            PackPlace::Project => places.project.clone(),
        };
        root.map_or_else(|| PathBuf::from(folder), |root| root.join(folder))
    };
    for problem in registry.problems() {
        failed |= !matches!(problem, hbs_catalog::RegistryProblem::PlaceNotRead { .. });
        match crate::load_text::registry_problem(problem, &folder_of) {
            crate::load_text::ProblemLines::Line(text) => line(out, text)?,
            crate::load_text::ProblemLines::Diagnostics {
                path,
                text,
                diagnostics,
            } => {
                let Ok(document) = hbs_text::TextDocument::parse(text.as_bytes()) else {
                    continue;
                };
                for diagnostic in diagnostics {
                    line(
                        out,
                        crate::diagnostic::line(&path, &document, diagnostic, &[]),
                    )?;
                }
            }
        }
    }
    Ok(if failed {
        PackListCode::Errored
    } else {
        PackListCode::Listed
    })
}

/// The line of a selected pack's CSV map under its pack line (ADR 0066, `hbs_cli.md` 22.6): how
/// many commands it maps, and each type of another pack it names with the selected pack that
/// gives it, or that no selected pack does.
fn map_line(map: &hbs_catalog::CsvMapSummary) -> String {
    let outside: Vec<String> = map
        .outside
        .iter()
        .map(|(id, giver)| match giver {
            Some(pack) => crate::console_format!("{id} ({})", "{id}({})", pack.as_str()),
            None => crate::console_format!("{id} (no selected pack)", "{id}(선택된 팩 없음)"),
        })
        .collect();
    let commands = map.commands;
    let noun = crate::text::plural(commands, "command", "commands");
    let head = crate::console_format!(
        "  CSV map: {commands} {noun}",
        "  대응표: 명령 {commands}개"
    );
    if outside.is_empty() {
        head
    } else {
        crate::console_format!(
            "{head} · types of other packs: {}",
            "{head} · 바깥 타입: {}",
            outside.join(", ")
        )
    }
}

pub(crate) fn apply_trust(
    parts: &mut hbs_catalog::RegistryParts,
    root: &StoreRoot,
    project_place: Option<&Path>,
) -> Result<(), CliError> {
    let trust = TrustReader::open(root.clone())
        .map_err(machine)?
        .read_trust()
        .map_err(machine)?;
    for part in &mut parts.packs {
        let (Some(manifest), Some(digest)) = (&part.manifest, &part.digest) else {
            continue;
        };
        if part.place == PackPlace::Product {
            continue;
        }
        let version = hbs_bench::Version::parse(&manifest.version).ok_or_else(|| {
            bad(
                root.as_path(),
                hbs_schema::human_text!(
                    "the version of a loaded pack is not well formed",
                    "적재된 팩 판의 꼴이 올바르지 않음"
                ),
            )
        })?;
        let candidate = PackCandidate {
            pack: manifest.id.clone(),
            version,
            place: part.place,
            digest: digest.clone(),
        };
        let states =
            pack_states_in_project(&trust, &[candidate], project_place).map_err(machine)?;
        part.state = states
            .first()
            .ok_or_else(|| {
                bad(
                    root.as_path(),
                    hbs_schema::human_text!("no pack trust state", "팩 신뢰 상태 없음"),
                )
            })?
            .state;
    }
    Ok(())
}
