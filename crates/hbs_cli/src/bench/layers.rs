//! The two layers of a bench (ADR 0057; `hbs_cli.md` "P2-C · 로컬 벤치 층"): every path that uses
//! a bench file reads its shared layer and the local layer beside it once, decodes both and
//! layers them; what follows (preflight, locks, opening, probing, safing, the record) uses the
//! layered bench. A local layer that is there and cannot be read or decoded stops the command:
//! the shared layer alone is never used in its place.

use std::io::Write;
use std::path::Path;

use hbs_bench::local::{DeviceLayers, decode_bench_local, layer_bench};
use hbs_files::bench_layers::{BenchLayerError, LocalExpect, read_bench_layers};
use hbs_files::{InputError, InputFile, TomlError, parse_toml};
use hbs_schema::language::LocalizedText;
use hbs_schema::{Diagnostic, Digest, Severity};
use hbs_text::TextDocument;

use crate::{BenchLayerFault, CliError};

/// A bench read as its two layers and layered.
pub(crate) struct LoadedBench {
    /// The shared layer's exact bytes.
    pub shared: InputFile,
    /// The local layer's exact bytes; `None` when no file has that name.
    pub local: Option<InputFile>,
    /// The bench both layers make.
    pub bench: hbs_bench::Bench,
    /// The layer of each device's values, in the order of `bench.devices`.
    pub layers: Vec<DeviceLayers>,
}

/// Where the lines of a bench read go.
pub(crate) enum Said<'w> {
    /// A command that uses a bench (`hbs run --bench`, `hbs check --bench`, `hbs probe`,
    /// `hbs safe`, and `bench.recover` on the engine's console): the first line naming the local
    /// layer, and each finding of a refused local layer, go to this stream before the error.
    Console(&'w mut dyn Write),
    /// The engine's preflight, connection and run of a session: no line; a refused local layer's
    /// findings are in the error's words.
    Quiet,
}

/// The first line of a command that uses a bench, once both layers were read (`hbs_cli.md`
/// "P2-C · 로컬 벤치 층": its bytes are the contract).
pub(crate) fn first_line_in(lang: hbs_schema::language::Language, local: Option<&Path>) -> String {
    match local {
        Some(path) => hbs_schema::human_format!(
            lang,
            "hbs: bench local layer: {}",
            "hbs: 벤치 로컬 층: {}",
            path.display()
        ),
        None => lang
            .label("hbs: bench local layer: none", "hbs: 벤치 로컬 층: 없음")
            .to_owned(),
    }
}

/// The refusal of a local layer that is not the one the client saw (`hbs_wire.md` "P2-C":
/// `invalid_request` / `bench_local_mismatch`).
fn mismatch() -> CliError {
    super::invalid(
        hbs_wire::control::BENCH_LOCAL_MISMATCH,
        hbs_schema::human_text!(
            "The bench's local layer is not the one the client read",
            "벤치 로컬 층이 클라이언트가 읽은 것과 다르다"
        ),
    )
}

/// What a client saw of the local layer (`bench_local` of the engine control's bench input): its
/// absence, or its digest at the place the engine itself gives the layer. Another place is
/// `bench_local_mismatch`: the client cannot point the engine at another file.
pub(crate) fn client_saw(
    bench: &Path,
    local: Option<&hbs_wire::control::InputFile>,
) -> Result<LocalExpect, CliError> {
    let Some(local) = local else {
        return Ok(LocalExpect::Absent);
    };
    let place =
        hbs_files::bench_layers::bench_local_beside(bench).map_err(|error| match error {
            BenchLayerError::NotBenchName { path } => {
                CliError::from(BenchLayerFault::NotBenchName { path })
            }
            _ => mismatch(),
        })?;
    let digest = Digest::new(&format!("sha256:{}", local.sha256));
    match digest {
        Some(digest) if Path::new(&local.path) == place => Ok(LocalExpect::Present(digest)),
        _ => Err(mismatch()),
    }
}

/// Reads, decodes and layers the bench at `path`. `expected_shared` and `expected_local` are what
/// a client saw (the engine); a command passes `None` and [`LocalExpect::Unchecked`]: the bytes
/// it reads are the run's.
pub(crate) fn load(
    path: &Path,
    expected_shared: Option<&Digest>,
    expected_local: &LocalExpect,
    mut said: Said<'_>,
) -> Result<LoadedBench, CliError> {
    let files =
        read_bench_layers(path, expected_shared, expected_local).map_err(|error| match error {
            BenchLayerError::NotBenchName { path } => {
                CliError::from(BenchLayerFault::NotBenchName { path })
            }
            BenchLayerError::Shared(error) => CliError::Input(error),
            BenchLayerError::Local(InputError::DigestMismatch { .. })
            | BenchLayerError::LocalPresence { .. } => mismatch(),
            BenchLayerError::Local(error) => {
                // Every read error names the file it is about.
                let path = match &error {
                    InputError::Read { path, .. }
                    | InputError::Limit { path, .. }
                    | InputError::DigestMismatch { path, .. } => path.clone(),
                    InputError::PathForm { text } => std::path::PathBuf::from(text),
                };
                CliError::from(BenchLayerFault::Unreadable { path, error })
            }
        })?;
    if let Said::Console(err) = &mut said {
        crate::text::say(
            &mut **err,
            &first_line_in(
                crate::presentation::language(),
                files.local.as_ref().map(|file| file.path.as_path()),
            ),
        );
    }
    let name = shared_name(&files.shared.path)?;
    let shared_tree = toml(&files.shared)?;
    let decoded = hbs_bench::decode_bench(&shared_tree, Some(name));
    let shared = decoded.value.ok_or_else(|| {
        super::error(hbs_schema::human_text!(
            |lang| "Could not decode bench: {}",
            "벤치 복호: {}",
            words(lang, &decoded.diagnostics)
        ))
    })?;
    let local = match &files.local {
        None => None,
        Some(file) => {
            let tree = toml(file)?;
            let decoded = decode_bench_local(&tree, Some(name));
            if decoded.value.is_none() {
                return Err(refused(file, decoded.diagnostics, &mut said));
            }
            decoded.value
        }
    };
    let layered = layer_bench(&shared, local.as_ref());
    let Some(layered) = layered.value else {
        let Some(file) = &files.local else {
            // Without a local layer the layering is the shared bench; nothing refuses it.
            return Err(super::error(hbs_schema::human_text!(
                |lang| "Could not layer the bench: {}",
                "벤치 층 합치기: {}",
                words(lang, &layered.diagnostics)
            )));
        };
        return Err(refused(file, layered.diagnostics, &mut said));
    };
    Ok(LoadedBench {
        shared: files.shared,
        local: files.local,
        bench: layered.bench,
        layers: layered.layers,
    })
}

/// The name a bench file must give itself: its file name without `.bench.toml`
/// ([`read_bench_layers`] refused any other name before).
fn shared_name(path: &Path) -> Result<&str, CliError> {
    path.file_name()
        .and_then(|name| name.to_str())
        .and_then(|name| name.strip_suffix(".bench.toml"))
        .ok_or_else(|| {
            CliError::from(BenchLayerFault::NotBenchName {
                path: path.to_path_buf(),
            })
        })
}

/// The TOML tree of one layer's bytes (8.2 rows `Toml`).
fn toml(file: &InputFile) -> Result<hbs_schema::Tree, CliError> {
    parse_toml(&file.bytes).map_err(|error: TomlError| CliError::Toml {
        path: file.path.clone(),
        error,
    })
}

/// A refused local layer: on a console each finding as a diagnostic line of the local file
/// (7.3), then the error that says how many there are.
fn refused(file: &InputFile, found: Vec<Diagnostic>, said: &mut Said<'_>) -> CliError {
    if let Said::Console(err) = said
        && let Ok(document) = TextDocument::parse(&file.bytes)
    {
        for finding in &found {
            crate::text::say(
                &mut **err,
                &crate::diagnostic::line(&file.path, &document, finding, &[]),
            );
        }
    }
    CliError::from(BenchLayerFault::Problems {
        path: file.path.clone(),
        count: found
            .iter()
            .filter(|finding| finding.severity == Severity::Error)
            .count(),
        found: LocalizedText::render(|lang| words(lang, &found)),
    })
}

/// The findings of one file in words: range, kind, message.
fn words(lang: hbs_schema::language::Language, found: &[Diagnostic]) -> String {
    found
        .iter()
        .map(|d| {
            format!(
                "{}..{} {} {}",
                d.range.start,
                d.range.end,
                d.kind.0,
                d.message_in(lang)
            )
        })
        .collect::<Vec<_>>()
        .join(" · ")
}

/// The layer of each of a device's values as the record header writes it (record version 5).
pub(crate) fn recorded(layers: &DeviceLayers) -> hbs_record::version5::DeviceLayers {
    hbs_record::version5::DeviceLayers {
        address: layers.address,
        unit: layers.unit,
        expect: layers.expect,
        settings: layers.settings,
    }
}

/// The source of an observation's evidence about a value of the bench (`hbs_wire.md` "P2-C"):
/// the local layer's, or the bench file's.
pub(crate) fn source_of(
    layer: Option<hbs_schema::BenchLayer>,
) -> hbs_wire::control::EvidenceSource {
    match layer {
        Some(hbs_schema::BenchLayer::Local) => hbs_wire::control::EvidenceSource::BenchLocal,
        _ => hbs_wire::control::EvidenceSource::BenchFile,
    }
}

/// The line of a device that neither layer gives an address (ADR 0057): it is not opened,
/// probed or matched (`hbs_cli.md` "P2-C · 로컬 벤치 층").
pub(crate) fn no_address_in(lang: hbs_schema::language::Language) -> &'static str {
    lang.label("Unavailable (no address)", "쓸 수 없음(주소 없음)")
}

#[cfg(test)]
mod tests;
