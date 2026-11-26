//! FX-START (judgment D-28, the screen's share): the runs of a choice of several DUT profiles,
//! the worst first. The order is the command line's exit code order (FX-PROF: 4, 2, 1, 0, 3),
//! and a run without an exit code (a refused start, an unknown outcome) stands before all:
//! nothing says how it went. The slips: the series in the order the runs ran, 3 ("nothing ran")
//! taken as worse than 0, a run without a code put last or dropped, equal runs reordered.
use hbs_runs::fixtures;

#[test]
fn the_worst_run_of_a_series_stands_first() {
    let run = |name: &str, code: Option<u8>| {
        fixtures::ended_run(&format!("C:/EXAMPLE/duts/{name}.dut.toml"), code)
    };
    let snapshot = fixtures::series(
        &["a", "b", "c", "d", "e", "f", "g"],
        vec![
            run("a", Some(0)),
            run("b", Some(3)),
            run("c", Some(1)),
            run("d", Some(2)),
            run("e", Some(4)),
            run("f", None),
            run("g", Some(1)),
        ],
        None,
    );
    let codes: Vec<Option<u8>> = snapshot
        .series
        .as_ref()
        .unwrap()
        .ended
        .iter()
        .map(|run| run.outcome.as_ref().unwrap().exit_code())
        .collect();
    assert_eq!(
        codes,
        [Some(0), Some(3), Some(1), Some(2), Some(4), None, Some(1)]
    );
    let series = snapshot.series.as_ref().unwrap();
    let order: Vec<String> = series
        .worst_first()
        .iter()
        .map(|run| {
            run.request.profile_chain[0]
                .path
                .file_stem()
                .unwrap()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    assert_eq!(
        order,
        [
            "f.dut", "e.dut", "d.dut", "c.dut", "g.dut", "a.dut", "b.dut"
        ]
    );
    // The series keeps the runs in the order they ran.
    assert_eq!(series.ended.len(), 7);
    assert_eq!(series.profiles.len(), 7);
}
