//! Host pack commands. Store roots and install paths are explicit inputs.
use crate::CliError;
use hbs_bench::PackManifest;
use hbs_files::{FoundPack, InputClass, InputFile};
use hbs_schema::Digest;
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
};

pub(crate) mod command;
mod command_test;
pub(crate) mod management;
mod projection;
mod testing;
mod trust;
pub(crate) use testing::capability_name;
pub(crate) use testing::test;
pub(crate) use trust::{apply_trust, enable, list};

pub(super) struct Pack {
    found: FoundPack,
    manifest: PackManifest,
    files: Vec<(String, InputFile)>,
    digest: Digest,
}

fn bad(path: &Path, detail: impl Into<String>) -> CliError {
    CliError::Pack {
        path: path.to_path_buf(),
        detail: detail.into(),
    }
}

fn absolute(path: &Path) -> Result<PathBuf, CliError> {
    std::path::absolute(path).map_err(|error| bad(path, error.to_string()))
}

fn unlinked(path: &Path) -> Result<(), CliError> {
    let metadata = fs::symlink_metadata(path).map_err(|error| bad(path, error.to_string()))?;
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if metadata.file_attributes() & 0x400 != 0 {
            return Err(bad(
                path,
                crate::presentation::label("Linked pack path", "링크한 팩 경로"),
            ));
        }
    }
    if metadata.file_type().is_symlink() {
        return Err(bad(
            path,
            crate::presentation::label("Linked pack path", "링크한 팩 경로"),
        ));
    }
    Ok(())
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
    let input = crate::reading::read_input_limited(&path, None, InputClass::Manifest.limits())
        .map_err(|error| bad(&path, format!("{error:?}")))?;
    let tree =
        hbs_files::parse_toml(&input.bytes).map_err(|error| bad(&path, format!("{error:?}")))?;
    let decoded = hbs_bench::decode_manifest(&tree, None);
    let manifest = decoded
        .value
        .ok_or_else(|| bad(&path, format!("{:?}", decoded.diagnostics)))?;
    let found = FoundPack {
        folder,
        manifest: input,
    };
    Ok((found, manifest))
}

fn read_files(found: FoundPack, manifest: PackManifest) -> Result<Pack, CliError> {
    let path = found.folder.join("pack.toml");
    let files = hbs_files::read_pack_files(&found, &manifest)
        .map_err(|errors| bad(&path, format!("{errors:?}")))?;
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
    let text = match error {
        CliError::Pack { path, detail } => {
            crate::console_format!(
                "hbs: Pack {}: Unavailable ({detail})",
                "hbs: 팩 {}: 쓸 수 없음({detail})",
                path.display()
            )
        }
        CliError::Machine(error) => crate::console_format!(
            "hbs: Machine store: Unavailable ({error:?})",
            "hbs: PC 저장소: 쓸 수 없음({error:?})"
        ),
        CliError::Link(error) => crate::console_format!(
            "hbs: Device connection: Unavailable ({error:?})",
            "hbs: 장비 연결: 쓸 수 없음({error:?})"
        ),
        CliError::Output { detail, .. } => crate::console_format!(
            "hbs: Output: Unavailable ({detail})",
            "hbs: 출력: 쓸 수 없음({detail})"
        ),
        other => crate::console_format!(
            "hbs: Pack: Unavailable ({other:?})",
            "hbs: 팩: 쓸 수 없음({other:?})"
        ),
    };
    crate::text::say(err, &text);
}
