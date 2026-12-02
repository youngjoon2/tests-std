//! The kind of a document by its file name (request N-3 of the G lane): a table, no content
//! is read.

use std::path::Path;

/// The kind of a document of the product.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileKind {
    /// `*.hbt`
    Test,
    /// Read-only CSV test document.
    TestCsv,
    /// `*.dut.toml`
    DutProfile,
    /// `*.sim.toml`
    SimModel,
    /// `*.bench.toml`
    Bench,
    /// `*.bench.local.toml`: the local layer of a bench (ADR 0057).
    BenchLocal,
    /// `*.suite.toml`: a run suite (ADR 0058).
    Suite,
    /// `hbstudio.toml`
    Project,
    /// `pack.toml`
    PackManifest,
    /// Correspondence declarations for test CSV.
    CsvMap,
    /// `*.type.toml`
    TypeFile,
    /// `*.driver.toml`
    DriverDescriptor,
    /// Any other name.
    Other,
}

/// The suffixes of the kinds a file name ends with, each with a name in front of it. The first
/// that matches wins: `.bench.local.toml` stands before `.bench.toml` (`hbs_files.md` 41.1).
const SUFFIXES: [(&str, FileKind); 9] = [
    (".hbt", FileKind::Test),
    (".csv", FileKind::TestCsv),
    (".dut.toml", FileKind::DutProfile),
    (".sim.toml", FileKind::SimModel),
    (".bench.local.toml", FileKind::BenchLocal),
    (".bench.toml", FileKind::Bench),
    (".suite.toml", FileKind::Suite),
    (".type.toml", FileKind::TypeFile),
    (".driver.toml", FileKind::DriverDescriptor),
];

/// The kind of the document at `path`, from the last path component only. The two whole
/// names `hbstudio.toml` and `pack.toml` and the suffixes `.hbt`, `.csv`, `.dut.toml`, `.sim.toml`,
/// `.bench.local.toml`, `.bench.toml`, `.type.toml` and `.driver.toml` (with a non-empty name in
/// front) match exactly, letter case included. Every other name, a path without a file name and a name that is not Unicode
/// are `Other`. Nothing is read from the disk.
pub fn kind_of(path: &Path) -> FileKind {
    let Some(file_name) = path.file_name().and_then(|name| name.to_str()) else {
        return FileKind::Other;
    };
    match file_name {
        "hbstudio.toml" => return FileKind::Project,
        "csv-map.toml" => return FileKind::CsvMap,
        "pack.toml" => return FileKind::PackManifest,
        _ => {}
    }
    SUFFIXES
        .iter()
        .find(|(suffix, _)| {
            file_name
                .strip_suffix(suffix)
                .is_some_and(|stem| !stem.is_empty())
        })
        .map_or(FileKind::Other, |(_, kind)| *kind)
}
