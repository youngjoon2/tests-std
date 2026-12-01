//! Read-only preparation for engine inspection and opening on a background executor.
use crate::AnalysisInput;
use std::{path::Path, sync::Arc};

/// Why the saved files of a bench inspection could not be read: the bench file's read, or the
/// DUT profile's chain's. Its words ([`BenchFilesError::message_with_paths`]) name each
/// location as their shower names it: the person's notice by its path, an AI operation by its
/// place in the open project (contract 59, 7).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BenchFilesError {
    Bench(hbs_files::InputError),
    Chain(hbs_files::ChainError),
}

impl BenchFilesError {
    /// The failure in `lang`, each location by its path.
    pub fn message_in(&self, lang: hbs_schema::language::Language) -> String {
        self.message_with_paths(lang, &|path| path.display().to_string())
    }

    /// The failure in `lang`, each location as `show` names it.
    pub fn message_with_paths(
        &self,
        lang: hbs_schema::language::Language,
        show: &dyn Fn(&Path) -> String,
    ) -> String {
        match self {
            Self::Bench(error) => error.message_with_paths(lang, show),
            Self::Chain(error) => error.message_with_paths(lang, show),
        }
    }
}

pub fn saved_bench_files(
    bench: &Path,
    dut: &Path,
) -> Result<(AnalysisInput, Vec<AnalysisInput>), BenchFilesError> {
    let pin = |file: hbs_files::InputFile| AnalysisInput {
        path: Arc::from(file.path),
        digest: file.digest,
    };
    let b = hbs_files::read_input_limited(bench, None, hbs_files::InputClass::Bench.limits())
        .map_err(BenchFilesError::Bench)?;
    let chain = hbs_files::read_profile_chain(dut, &[]).map_err(BenchFilesError::Chain)?;
    Ok((pin(b), chain.files.into_iter().map(pin).collect()))
}

/// The devices of the saved bench file `bench`, by name and driver id as written, in file order
/// (package AIC-F fix round 1, G3: `list_benches`' `devices`). The file is read as the bench
/// panel's inspection reads it ([`saved_bench_files`]: its exact bytes under the bench limits)
/// and decoded as the analysis decodes a bench file (`hbs_bench::decode_bench`); an address, a
/// unit, an identity clue or a setting is not given. Why it could not be read or decoded, in
/// both languages. Blocking: the caller runs it on its background executor.
pub fn saved_bench_devices(
    bench: &Path,
    shown: &Path,
) -> Result<Vec<(hbs_schema::Name, hbs_schema::TypeName)>, hbs_schema::language::LocalizedText> {
    Ok(bench_declaration(bench, shown)?
        .devices
        .into_iter()
        .map(|device| (device.name, device.driver.value))
        .collect())
}

/// Reads the saved device and wiring declarations, without opening any device.
pub fn saved_bench_declaration(
    bench: &Path,
) -> Result<hbs_bench::Bench, hbs_schema::language::LocalizedText> {
    bench_declaration(bench, bench)
}

fn bench_declaration(
    bench: &Path,
    shown: &Path,
) -> Result<hbs_bench::Bench, hbs_schema::language::LocalizedText> {
    let file = hbs_files::read_input_limited(bench, None, hbs_files::InputClass::Bench.limits())
        .map_err(|e| {
            hbs_schema::language::LocalizedText::render(|l| {
                e.message_with_paths(l, |_| shown.display().to_string())
            })
        })?;
    let tree = hbs_files::parse_toml(&file.bytes)
        .map_err(|e| hbs_schema::language::LocalizedText::render(|l| e.message_in(l)))?;
    let decoded = hbs_bench::decode_bench(&tree, None);
    let Some(decoded_bench) = decoded.value else {
        return Err(hbs_schema::language::LocalizedText::render(|lang| {
            hbs_schema::human_format!(
                lang,
                "Bench file · {}",
                "벤치 파일 · {}",
                decoded
                    .diagnostics
                    .iter()
                    .map(|d| format!("{} · {}", d.kind.0, d.message_in(lang)))
                    .collect::<Vec<_>>()
                    .join(" / ")
            )
        }));
    };
    Ok(decoded_bench)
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
