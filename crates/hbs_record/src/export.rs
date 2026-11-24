//! Report projections of a folded run, contract 19.
pub const EXPORT_VERSION: u32 = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExportFormat {
    Junit,
    Csv,
}
