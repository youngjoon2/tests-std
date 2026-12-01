//! Contract change P2-C (`hbs_files.md` 41.1): the reads of a bench's two layers are skeletons
//! until package LB-N fills them.

use std::path::Path;

use hbs_files::bench_layers::{
    BenchLayerError, LocalExpect, bench_local_beside, read_bench_layers,
};

/// Both functions answer `NotInThisStage` and read nothing (the path names no file). Catches a
/// skeleton that answers a place or bytes before the package that owns the rules, and a
/// skeleton that turns the missing file into an empty layer.
#[test]
fn the_bench_layer_reads_are_skeletons() {
    let bench = Path::new("no-such-folder-p2c/desk3.bench.toml");
    assert_eq!(
        bench_local_beside(bench),
        Err(BenchLayerError::NotInThisStage)
    );
    for expected in [LocalExpect::Unchecked, LocalExpect::Absent] {
        assert_eq!(
            read_bench_layers(bench, None, &expected),
            Err(BenchLayerError::NotInThisStage)
        );
    }
}
