//! Headless development measurement for the assembled Studio.
#[path = "../../tests/measurements/mod.rs"]
mod measurements;
fn main() -> std::process::ExitCode {
    match measurements::measure(200) {
        Ok(report) => {
            print!("{report}");
            std::process::ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("studio_measure: {error}");
            std::process::ExitCode::FAILURE
        }
    }
}
#[cfg(test)]
mod tests {
    #[test]
    fn sample_reports_all_views_and_each_latency_boundary() {
        let report = super::measurements::measure(2).unwrap();
        for label in [
            "R1 source scroll",
            "R1 diagram scroll",
            "R1 step cards scroll",
            "R2 key",
            "R2 Korean composition",
            "R1 source keyboard frame",
            "R1 diagram keyboard frame",
            "R1 step cards keyboard frame",
            "R2 source navigation",
            "R2 diagram navigation",
            "R2 step cards navigation",
            "R3 edit to current plan",
            "R3 edit to current check",
            "R3 edit to current diagram",
            "R3 edit to current step cards",
            "R4 start",
            "R4 open",
            "R5 resize",
            "ACC-7.7 CSV to HBT",
            "ACC-7.7 HBT to CSV",
            "ACC-7.7 converted HBT view",
            "ACC-7.7 original CSV view",
        ] {
            let line = report.lines().find(|line| line.starts_with(label)).unwrap();
            for column in ["n=", "median=", "p95=", "p99=", "max="] {
                assert!(line.contains(column), "{line}");
            }
        }
    }
}
