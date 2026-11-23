//! Read-only preparation for engine inspection and opening on a background executor.
use crate::AnalysisInput;
use std::{path::Path, sync::Arc};
pub fn saved_bench_files(
    bench: &Path,
    dut: &Path,
) -> Result<(AnalysisInput, Vec<AnalysisInput>), String> {
    let pin = |file: hbs_files::InputFile| AnalysisInput {
        path: Arc::from(file.path),
        digest: file.digest,
    };
    let b = hbs_files::read_input_limited(bench, None, hbs_files::InputClass::Bench.limits())
        .map_err(|e| format!("{} · {e:?}", bench.display()))?;
    let chain = hbs_files::read_profile_chain(dut, &[])
        .map_err(|e| format!("{} · {e:?}", dut.display()))?;
    Ok((pin(b), chain.files.into_iter().map(pin).collect()))
}
