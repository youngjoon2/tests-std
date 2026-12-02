//! Read-only preparation for engine inspection and opening on a background executor.
use crate::AnalysisInput;
use hbs_files::bench_layers::{BenchLayerError, LocalExpect, read_bench_layers};
use hbs_schema::language::{Language, LocalizedText, StatusWord};
use std::{path::Path, sync::Arc};

/// Why the saved files of a bench inspection could not be read: the read of the bench's two
/// layers (ADR 0057: the shared layer, or this PC's local layer beside it, which is never left
/// out when it is there and cannot be read), or the DUT profile's chain's. Its words
/// ([`BenchFilesError::message_with_paths`]) name each location as their shower names it: the
/// person's notice by its path, an AI operation by its place in the open project (contract 59,
/// 7).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BenchFilesError {
    Bench(BenchLayerError),
    Chain(hbs_files::ChainError),
}

impl BenchFilesError {
    /// The failure in `lang`, each location by its path.
    pub fn message_in(&self, lang: Language) -> String {
        self.message_with_paths(lang, &|path| path.display().to_string())
    }

    /// The failure in `lang`, each location as `show` names it.
    pub fn message_with_paths(&self, lang: Language, show: &dyn Fn(&Path) -> String) -> String {
        match self {
            Self::Bench(error) => bench_layers_message(lang, error, show),
            Self::Chain(error) => error.message_with_paths(lang, show),
        }
    }
}

/// The words of a failed read of a bench's two layers (ADR 0057): the shared layer's read
/// error as before; a local layer's after the source word `벤치 로컬 층` (`ux.md` 3), so the
/// person sees which of the two files it is.
pub(crate) fn bench_layers_message(
    lang: Language,
    error: &BenchLayerError,
    show: &dyn Fn(&Path) -> String,
) -> String {
    let local = StatusWord::BenchLocalLayer.text(lang);
    match error {
        BenchLayerError::NotBenchName { path } => hbs_schema::human_format!(
            lang,
            "{} · Not a bench file name (<name>.bench.toml)",
            "{} · 벤치 파일의 이름이 아님(<이름>.bench.toml)",
            show(path)
        ),
        BenchLayerError::Shared(error) => error.message_with_paths(lang, show),
        BenchLayerError::Local(error) => {
            format!("{local} · {}", error.message_with_paths(lang, show))
        }
        BenchLayerError::LocalPresence { .. } => hbs_schema::human_format!(
            lang,
            "{local} · Not the one read",
            "{local} · 읽은 것과 다름"
        ),
    }
}

/// The saved files of a bench inspection (ADR 0057): the bench file, this PC's local layer
/// beside it when its folder has one, and the DUT profile's chain, each by its path and the
/// digest of the bytes read. The engine reads the local layer at its one place itself and
/// refuses a bench whose layer is not this one (`bench_local_mismatch`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SavedBenchFiles {
    pub bench: AnalysisInput,
    /// `None`: the bench's folder has no entry of the local layer's name.
    pub bench_local: Option<AnalysisInput>,
    pub chain: Vec<AnalysisInput>,
}

/// Reads the saved bench file `bench`, its local layer beside it
/// (`hbs_files::bench_layers::read_bench_layers`, nothing expected of the local layer) and the
/// chain of the DUT profile `dut`. A local layer that is there and cannot be read is the error:
/// the bench is never sent with its shared layer alone. Blocking: the caller runs it on its
/// background executor.
pub fn saved_bench_files(bench: &Path, dut: &Path) -> Result<SavedBenchFiles, BenchFilesError> {
    let pin = |file: hbs_files::InputFile| AnalysisInput {
        path: Arc::from(file.path),
        digest: file.digest,
    };
    let layers =
        read_bench_layers(bench, None, &LocalExpect::Unchecked).map_err(BenchFilesError::Bench)?;
    let chain = hbs_files::read_profile_chain(dut, &[]).map_err(BenchFilesError::Chain)?;
    Ok(SavedBenchFiles {
        bench: pin(layers.shared),
        bench_local: layers.local.map(pin),
        chain: chain.files.into_iter().map(pin).collect(),
    })
}

/// The devices of the saved bench file `bench`, by name and driver id as written, in file order
/// (package AIC-F fix round 1, G3: `list_benches`' `devices`). The file is read as the bench
/// panel's inspection reads its shared layer (its exact bytes under the bench limits) and
/// decoded as the analysis decodes a bench file (`hbs_bench::decode_bench`); an address, a
/// unit, an identity clue or a setting is not given, so this PC's local layer, which changes
/// only those (ADR 0057), is not read. Why it could not be read or decoded, in both languages.
/// Blocking: the caller runs it on its background executor.
pub fn saved_bench_devices(
    bench: &Path,
    shown: &Path,
) -> Result<Vec<(hbs_schema::Name, hbs_schema::TypeName)>, LocalizedText> {
    let file = hbs_files::read_input_limited(bench, None, hbs_files::InputClass::Bench.limits())
        .map_err(|e| {
            LocalizedText::render(|l| e.message_with_paths(l, |_| shown.display().to_string()))
        })?;
    Ok(decoded_bench(&file.bytes)?
        .devices
        .into_iter()
        .map(|device| (device.name, device.driver.value))
        .collect())
}

/// Reads the saved device and wiring declarations of the bench `bench` with this PC's local
/// layer beside it (ADR 0057), without opening any device: the bench both layers make and the
/// layer of each device's values (`hbs_bench::local::layer_bench`). A local layer that is there
/// and cannot be read, or that its decoder or the layering refuses, is the error, after the
/// source word `벤치 로컬 층`: its values are never shown as the shared layer's. Blocking: the
/// caller runs it on its background executor.
pub fn saved_bench_declaration(
    bench: &Path,
) -> Result<hbs_bench::local::LayeredBench, LocalizedText> {
    let files = read_bench_layers(bench, None, &LocalExpect::Unchecked).map_err(|error| {
        LocalizedText::render(|lang| {
            bench_layers_message(lang, &error, &|path| path.display().to_string())
        })
    })?;
    let shared = decoded_bench(&files.shared.bytes)?;
    let local = match &files.local {
        None => None,
        Some(file) => Some(decoded_local(file)?),
    };
    let layered = hbs_bench::local::layer_bench(&shared, local.as_ref());
    layered.value.ok_or_else(|| {
        LocalizedText::render(|lang| {
            format!(
                "{} · {}",
                StatusWord::BenchLocalLayer.text(lang),
                findings(lang, &layered.diagnostics)
            )
        })
    })
}

/// The local layer `file` decoded under the name its file name gives it (`hbs_bench.md` 33.2).
fn decoded_local(
    file: &hbs_files::InputFile,
) -> Result<hbs_bench::local::BenchLocal, LocalizedText> {
    let fault = |reason: &dyn Fn(Language) -> String| {
        LocalizedText::render(|lang| {
            format!(
                "{} · {}",
                StatusWord::BenchLocalLayer.text(lang),
                reason(lang)
            )
        })
    };
    let tree = hbs_files::parse_toml(&file.bytes).map_err(|e| fault(&|l| e.message_in(l)))?;
    let name = file
        .path
        .file_name()
        .and_then(|name| name.to_str())
        .and_then(|name| name.strip_suffix(hbs_bench::local::LOCAL_SUFFIX));
    let decoded = hbs_bench::local::decode_bench_local(&tree, name);
    decoded
        .value
        .ok_or_else(|| fault(&|l| findings(l, &decoded.diagnostics)))
}

/// The findings of one file in words: kind and message, `/` between them.
pub(crate) fn findings(lang: Language, found: &[hbs_schema::Diagnostic]) -> String {
    found
        .iter()
        .map(|d| format!("{} · {}", d.kind.0, d.message_in(lang)))
        .collect::<Vec<_>>()
        .join(" / ")
}

/// The shared layer's bytes decoded as the analysis decodes a bench file.
fn decoded_bench(bytes: &[u8]) -> Result<hbs_bench::Bench, LocalizedText> {
    let tree =
        hbs_files::parse_toml(bytes).map_err(|e| LocalizedText::render(|l| e.message_in(l)))?;
    let decoded = hbs_bench::decode_bench(&tree, None);
    decoded.value.ok_or_else(|| {
        LocalizedText::render(|lang| {
            hbs_schema::human_format!(
                lang,
                "Bench file · {}",
                "벤치 파일 · {}",
                findings(lang, &decoded.diagnostics)
            )
        })
    })
}

/// The resolved roles of the selected saved profile. Call on the background executor.
pub fn saved_bench_roles(
    path: &Path,
) -> Result<hbs_bench::DutProfile, hbs_schema::language::LocalizedText> {
    let beside = crate::beside::Beside::new(0);
    crate::derived::load_profile(
        path,
        &hbs_schema::UnitTable::product(),
        &mut beside.reader(),
    )
    .map(|loaded| loaded.profile)
    .map_err(|problem| crate::analysis::listed_reason(&problem))
}
