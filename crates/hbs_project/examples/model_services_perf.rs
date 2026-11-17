//! T061 decision 12: bounded fake-data measurements, never elapsed-time assertions.
//! Run from this worktree with `cargo run -p hbs_project --example model_services_perf`;
//! repeat with `--release`. Results include no user paths or equipment values.

#[cfg(windows)]
mod measurement {
    use hbs_catalog::{
        Catalog, Command, CommandKind, ContractId, Evidence, EvidenceKind, Knowledge, Versions,
        WaitBehavior,
    };
    use hbs_doc::Document;
    use hbs_plan::calculate_analysis;
    use std::{error::Error, fmt::Write, fs, hint::black_box, io, path::PathBuf, time::Instant};
    use windows::Win32::System::Com::CoCreateGuid;

    const ROWS: usize = 10_000;
    const SAMPLES: usize = 7;

    struct Fixture {
        root: PathBuf,
        file: PathBuf,
    }

    impl Fixture {
        fn new(bytes: &[u8]) -> Result<Self, Box<dyn Error>> {
            // Compile-time crate location, not a runtime setting or environment lookup.
            let target = fs::canonicalize(
                std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target"),
            )?;
            // SAFETY: CoCreateGuid returns an owned GUID and needs no COM initialization.
            let guid = unsafe { CoCreateGuid() }?;
            let root = target.join(format!("t061-perf-{guid:?}"));
            fs::create_dir(&root)?;
            // This fixture never adopts an occupied directory and creates only this file.
            let fixture = Self {
                file: root.join("fake.csv"),
                root,
            };
            fs::write(&fixture.file, bytes)?;
            Ok(fixture)
        }

        fn cleanup(&self) -> io::Result<()> {
            match fs::remove_file(&self.file) {
                Ok(()) => {}
                Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                Err(error) => return Err(error),
            }
            match fs::remove_dir(&self.root) {
                Ok(()) => Ok(()),
                Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
                Err(error) => Err(error),
            }
        }
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            if let Err(error) = self.cleanup() {
                eprintln!("performance fixture cleanup failed: {error}");
            }
        }
    }

    fn inputs() -> Result<(String, Catalog), Box<dyn Error>> {
        let classification = ContractId::new("HC-154")?;
        let semantics = ContractId::new("HC-190")?;
        let wait = ContractId::new("HC-213")?;
        let mut commands = Vec::new();
        for (name, kind) in [
            ("FakeAction", CommandKind::Action),
            ("FakeExpect", CommandKind::Expect),
            ("FakeWait", CommandKind::Wait),
        ] {
            let mut command = Command::new(name, Evidence::unverified(classification.clone()));
            command.kind = Knowledge::unverified(kind, classification.clone());
            command.roles = Knowledge::unverified(Vec::new(), semantics.clone());
            if name == "FakeExpect" {
                command.evidence_kind =
                    Knowledge::unverified(EvidenceKind::ReceptionWindow, semantics.clone());
            }
            if name == "FakeWait" {
                command.wait_behavior = Knowledge::unverified(WaitBehavior::Direct, wait.clone());
            }
            commands.push(command);
        }
        let catalog = Catalog::new(
            Versions {
                runner: Knowledge::NotProvided,
                catalog: Knowledge::NotProvided,
                kb: Knowledge::NotProvided,
            },
            commands,
        );
        let mut source = String::from("TC#,Sequence,Command,Params,WindowTime,Description\n");
        for index in 0..ROWS {
            let in_case = index % 10;
            let (command, params, sequence) = if in_case == 8 {
                ("FakeWait", "waitTime=5", 5)
            } else if in_case == 9 {
                ("FakeExpect", "key=FAKE", 6)
            } else if in_case % 2 == 0 {
                ("FakeAction", "key=FAKE", in_case / 2 + 1)
            } else {
                ("FakeExpect", "key=FAKE", in_case / 2 + 1)
            };
            writeln!(
                source,
                "{},{sequence},{command},{params},100,fabricated",
                index / 10 + 1,
            )?;
        }
        Ok((source, catalog))
    }

    fn print_samples(label: &str, mut values: [u128; SAMPLES]) {
        values.sort_unstable();
        println!(
            "{label}_us min={} median={} max={}",
            values[0],
            values[SAMPLES / 2],
            values[SAMPLES - 1],
        );
    }

    pub fn run() -> Result<(), Box<dyn Error>> {
        let (source, catalog) = inputs()?;
        let fixture = Fixture::new(source.as_bytes())?;
        let mut open_times = [0; SAMPLES];
        let mut parse_times = [0; SAMPLES];
        let mut analysis_times = [0; SAMPLES];
        let mut combined_times = [0; SAMPLES];
        for sample in 0..=SAMPLES {
            let open_start = Instant::now();
            let opened = black_box(hbs_project::open_file(black_box(&fixture.file))?);
            let open_time = open_start.elapsed().as_micros();
            let plan_start = Instant::now();
            let analysis = black_box(calculate_analysis(
                black_box(&opened.document),
                Some(black_box(&catalog)),
            ));
            let analysis_time = plan_start.elapsed().as_micros();
            let combined_time = open_start.elapsed().as_micros();
            let parse_start = Instant::now();
            let parsed = black_box(Document::parse(black_box(source.as_bytes()))?);
            let parse_time = parse_start.elapsed().as_micros();
            if sample == 0 {
                println!(
                    "profile={} rows={} bytes={} slots={} checks={} warmup=1 samples={SAMPLES}",
                    if cfg!(debug_assertions) {
                        "debug"
                    } else {
                        "release"
                    },
                    parsed.rows().len(),
                    source.len(),
                    analysis.plan.slots.len(),
                    analysis.checks.len(),
                );
            } else {
                open_times[sample - 1] = open_time;
                parse_times[sample - 1] = parse_time;
                analysis_times[sample - 1] = analysis_time;
                combined_times[sample - 1] = combined_time;
            }
            // Allocation destruction is outside each measurement; no history accumulates.
            drop((opened, analysis, parsed));
        }
        println!(
            "open_file includes IO, disk observation and parse; parse is an independent in-memory sample"
        );
        println!(
            "analysis includes plan, relations, evidence and Studio checks; warm filesystem cache; drops excluded"
        );
        print_samples("open_file", open_times);
        print_samples("parse", parse_times);
        print_samples("analysis", analysis_times);
        print_samples("open_file_plus_analysis", combined_times);
        fixture.cleanup()?;
        Ok(())
    }
}

#[cfg(windows)]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    measurement::run()
}

#[cfg(not(windows))]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    Err("model-services file measurement requires Windows".into())
}
