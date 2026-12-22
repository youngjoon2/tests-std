//! Host pack commands. Store roots and install paths are explicit inputs.
use crate::CliError;
use hbs_bench::PackManifest;
use hbs_files::{FoundPack, InputClass, InputFile};
use hbs_schema::Digest;
use hbs_schema::language::LocalizedText;
use std::{
    collections::BTreeMap,
    fs,
    io::Write,
    path::{Path, PathBuf},
};

pub(crate) mod command;
mod command_test;
mod command_vectors;
mod install;
pub(crate) mod management;
mod next_step;
pub(crate) mod program;
mod projection;
mod testing;
mod trust;
pub(crate) use install::{digest, install};
pub(crate) use testing::capability_name;
pub(crate) use testing::test;
pub(crate) use trust::{apply_trust, develop, disable, enable, list};

pub(super) struct Pack {
    found: FoundPack,
    manifest: PackManifest,
    files: Vec<(String, InputFile)>,
    digest: Digest,
}

fn bad(path: &Path, detail: LocalizedText) -> CliError {
    CliError::Pack {
        path: path.to_path_buf(),
        detail,
    }
}

/// The words of an exceeded input limit in both languages: what a pack's refusal says of a file
/// over it (package FU-LIM: the read gives the limit as a value).
fn limit_words(exceeded: &hbs_files::InputLimitExceeded) -> LocalizedText {
    LocalizedText::render(|lang| exceeded.message_in(lang))
}

/// The system's words of a failed call after their marker (`ux.md` 13.1), behind `what` in
/// both languages.
fn os_words(what: LocalizedText, error: &std::io::Error) -> LocalizedText {
    LocalizedText::render(|lang| {
        format!(
            "{}: {}",
            what.text(lang),
            crate::presentation::os_error_in(lang, error)
        )
    })
}

/// How many listed files a grant keeps the digests of. A pack of more is granted without them, so
/// that the trust file stays far under its size limit; what changed in it since is then said as
/// not known.
const GRANTED_FILES_MAX: usize = 1024;

/// The digest of each listed file for the grant of a pack (package UXR-W3O), or `None` for a pack
/// of more than [`GRANTED_FILES_MAX`] files.
fn granted_files(files: &[(String, InputFile)]) -> Option<BTreeMap<String, Digest>> {
    (files.len() <= GRANTED_FILES_MAX).then(|| {
        files
            .iter()
            .map(|(path, file)| (path.clone(), file.digest.clone()))
            .collect()
    })
}

fn absolute(path: &Path) -> Result<PathBuf, CliError> {
    std::path::absolute(path).map_err(|error| {
        bad(
            path,
            os_words(
                hbs_schema::human_text!(
                    "Could not form an absolute path",
                    "절대 경로로 만들지 못함"
                ),
                &error,
            ),
        )
    })
}

fn unlinked(path: &Path) -> Result<(), CliError> {
    let metadata = fs::symlink_metadata(path).map_err(|error| {
        bad(
            path,
            os_words(
                hbs_schema::human_text!("Could not read the path", "경로를 읽지 못함"),
                &error,
            ),
        )
    })?;
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if metadata.file_attributes() & 0x400 != 0 {
            return Err(bad(path, linked()));
        }
    }
    if metadata.file_type().is_symlink() {
        return Err(bad(path, linked()));
    }
    Ok(())
}

fn linked() -> LocalizedText {
    hbs_schema::human_text!("Linked pack path", "링크한 팩 경로")
}

/// The line and the column of `offset` in `bytes` (counted from 1), when the bytes are text.
fn place_of(bytes: &[u8], offset: usize) -> Option<(usize, usize)> {
    let document = hbs_text::TextDocument::parse(bytes).ok()?;
    let at = crate::diagnostic::place(&document, offset);
    Some((at.line, at.column))
}

/// A manifest that is not TOML (FR-FNB-16): the place and the text of the parser, as `hbs
/// check` names them (`hbs_cli.md` 8.2), on one line.
fn not_toml(bytes: &[u8], error: &hbs_files::TomlError) -> LocalizedText {
    match error {
        hbs_files::TomlError::Syntax { range, detail, .. } => {
            use crate::presentation::{Raw, raw_in};
            match range.and_then(|range| place_of(bytes, range.start)) {
                Some((line, column)) => hbs_schema::human_text!(
                    |lang| "{line}:{column}: invalid TOML: {}",
                    "{line}:{column}: TOML이 아니다: {}",
                    raw_in(lang, Raw::Parser, detail)
                ),
                None => hbs_schema::human_text!(
                    |lang| "invalid TOML: {}",
                    "TOML이 아니다: {}",
                    raw_in(lang, Raw::Parser, detail)
                ),
            }
        }
        hbs_files::TomlError::InvalidUtf8 { valid_up_to } => hbs_schema::human_text!(
            "invalid UTF-8 (from byte {valid_up_to})",
            "UTF-8이 아니다(바이트 {valid_up_to}부터)"
        ),
    }
}

/// Diagnostics of a file of a pack: `<line>:<column> <severity>[<kind>] <message>` each, as
/// the lines of `hbs_cli.md` 7.3 name them, joined by `; `.
pub(super) fn findings(bytes: &[u8], diagnostics: &[hbs_schema::Diagnostic]) -> LocalizedText {
    LocalizedText::render(|lang| {
        diagnostics
            .iter()
            .map(|diagnostic| {
                let place = place_of(bytes, diagnostic.range.start);
                let (line, column) = place.unwrap_or((1, 1));
                format!(
                    "{line}:{column} {}[{}] {}",
                    diagnostic.severity.as_str(),
                    diagnostic.kind.0,
                    diagnostic.message_in(lang)
                )
            })
            .collect::<Vec<_>>()
            .join("; ")
    })
}

/// The problems of the listed files of a pack, each with the file as the manifest lists it.
fn part_problems(problems: &[hbs_catalog::PartProblem]) -> LocalizedText {
    use hbs_catalog::PartProblem as P;
    LocalizedText::render(|lang| {
        problems
            .iter()
            .map(|problem| match problem {
                P::Manifest { diagnostics, text } => format!(
                    "pack.toml {}",
                    findings(text.as_bytes(), diagnostics).text(lang)
                ),
                P::Findings {
                    file,
                    diagnostics,
                    text,
                } => format!(
                    "{file} {}",
                    findings(text.as_bytes(), diagnostics).text(lang)
                ),
                P::NotToml {
                    file,
                    range,
                    detail,
                    text,
                } => format!(
                    "{file}:{}",
                    not_toml(
                        text.as_bytes(),
                        &hbs_files::TomlError::Syntax {
                            range: *range,
                            detail: detail.clone(),
                            excerpt: None,
                        }
                    )
                    .text(lang)
                ),
                P::NotText {
                    file, valid_up_to, ..
                } => hbs_schema::human_format!(
                    lang,
                    "{file}: invalid UTF-8 (from byte {valid_up_to})",
                    "{file}: UTF-8이 아니다(바이트 {valid_up_to}부터)"
                ),
                P::Missing { file } => hbs_schema::human_format!(
                    lang,
                    "{file}: file listed by pack is missing",
                    "{file}: 팩이 나열한 파일이 없다"
                ),
                P::Unreadable { file, detail } => hbs_schema::human_format!(
                    lang,
                    "{file}: could not read file: {}",
                    "{file}: 파일을 읽지 못했다: {}",
                    crate::presentation::raw_in(lang, crate::presentation::Raw::Os, detail)
                ),
                P::Linked { file } => hbs_schema::human_format!(
                    lang,
                    "{file}: Unavailable (links are not followed)",
                    "{file}: 쓸 수 없음(링크는 따라가지 않음)"
                ),
            })
            .collect::<Vec<_>>()
            .join("; ")
    })
}

fn read(folder: &Path) -> Result<Pack, CliError> {
    let (found, manifest) = read_manifest(folder)?;
    read_files(found, manifest)
}

fn read_manifest(folder: &Path) -> Result<(FoundPack, PackManifest), CliError> {
    let folder = absolute(folder)?;
    unlinked(&folder)?;
    let path = folder.join("pack.toml");
    unlinked(&path)?;
    let input = hbs_files::read_input_limited(&path, None, InputClass::Manifest.limits()).map_err(
        |error| match error {
            hbs_files::InputError::Read { detail, .. } => bad(
                &path,
                hbs_schema::human_text!(
                    |lang| "could not read file: {}",
                    "파일을 읽지 못했다: {}",
                    crate::presentation::raw_in(lang, crate::presentation::Raw::Os, &detail)
                ),
            ),
            hbs_files::InputError::Limit { exceeded, .. } => bad(&path, limit_words(&exceeded)),
            other => CliError::Input(other),
        },
    )?;
    let tree = hbs_files::parse_toml(&input.bytes)
        .map_err(|error| bad(&path, not_toml(&input.bytes, &error)))?;
    let decoded = hbs_bench::decode_manifest(&tree, None);
    let manifest = decoded
        .value
        .ok_or_else(|| bad(&path, findings(&input.bytes, &decoded.diagnostics)))?;
    let found = FoundPack {
        folder,
        manifest: input,
    };
    Ok((found, manifest))
}

fn read_files(found: FoundPack, manifest: PackManifest) -> Result<Pack, CliError> {
    let path = found.folder.join("pack.toml");
    let files = hbs_files::read_pack_files_in(&found, &manifest, crate::presentation::language())
        .map_err(|errors| bad(&path, part_problems(&errors)))?;
    let digest = hbs_files::pack_digest(
        &files
            .iter()
            .map(|(name, file)| (name.clone(), file.digest.clone()))
            .collect::<Vec<_>>(),
    );
    Ok(Pack {
        found,
        manifest,
        files,
        digest,
    })
}

fn line(out: &mut dyn Write, text: impl AsRef<str>) -> Result<(), CliError> {
    writeln!(out, "{}", text.as_ref()).map_err(|error| CliError::Output {
        detail: error.to_string(),
        code: hbs_record::ExitCode::Errored,
    })
}

fn report(error: &CliError, err: &mut dyn Write) {
    let lang = crate::presentation::language();
    let text = match error {
        CliError::Pack { path, detail } => hbs_schema::human_format!(
            lang,
            "hbs: Pack {}: Unavailable ({})",
            "hbs: 팩 {}: 쓸 수 없음({})",
            path.display(),
            detail.text(lang)
        ),
        CliError::Machine(error) => hbs_schema::human_format!(
            lang,
            "hbs: PC store: Unavailable ({})",
            "hbs: PC 저장소: 쓸 수 없음({})",
            crate::text::machine_error_in(lang, error)
        ),
        CliError::Link(error) => hbs_schema::human_format!(
            lang,
            "hbs: Device connection: Unavailable ({})",
            "hbs: 장비 연결: 쓸 수 없음({})",
            crate::presentation::raw_in(lang, crate::presentation::Raw::Engine, &error.detail)
        ),
        CliError::Output { detail, .. } => hbs_schema::human_format!(
            lang,
            "hbs: Output: Unavailable ({})",
            "hbs: 출력: 쓸 수 없음({})",
            crate::presentation::raw_in(lang, crate::presentation::Raw::Os, detail)
        ),
        other => crate::engine_control::error_message_in(lang, other),
    };
    crate::text::say(err, &text);
}
