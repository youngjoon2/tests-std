//! G4 runs the installed standard driver and the same public bench path as the command.
use super::{Case, support};
use std::{
    fs,
    io::{Read, Write},
    time::Duration,
};

const READY: &str = "EXAMPLE_PRODUCT_BENCH_ENERGIZED";
const ARG: &str = "GATE_PRODUCT_BENCH_PORT=";
const TEST: &str = "uses demo.fan cooler\n\ntest Interrupted\n  cooler.start\n  cooler.start\n    within 30 s\n      expect cooler.alarm.code == 7\n";
struct OnAdapterDiagnostic {
    seen: Vec<u8>,
}
impl Write for OnAdapterDiagnostic {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.seen.extend_from_slice(bytes);
        if self
            .seen
            .windows(b"unmatched stream line".len())
            .any(|w| w == b"unmatched stream line")
        {
            writeln!(std::io::stdout(), "{READY}")?;
            std::io::stdout().flush()?;
            // The supervisor ends only this owner. Never advance the run or send device.close here.
            let mut discarded = Vec::new();
            std::io::stdin().read_to_end(&mut discarded)?;
            return Err(std::io::Error::other(
                "owner ended before the root-only exit",
            ));
        }
        Ok(bytes.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}
#[test]
fn product_bench_owner_entry() {
    let Some(port) =
        std::env::args().find_map(|a| a.strip_prefix(ARG).and_then(|p| p.parse::<u16>().ok()))
    else {
        return;
    };
    let folder = std::env::current_dir().unwrap();
    let case = Case::new(&folder);
    // The peer answers every request in full: the call deadline (5 s, the product's) bounds each
    // exchange, not the demo pack's 200 ms (package LOAD-6).
    case.patient_driver();
    case.permit();
    let req = case.request(port, TEST, "runs");
    let result = hbs_cli::run_bench(
        &req,
        &case.install,
        &case.root,
        "example",
        &mut std::io::sink(),
        &mut OnAdapterDiagnostic { seen: Vec::new() },
    );
    panic!("the supervisor must end the running product bench owner: {result:?}");
}
#[test]
fn ending_the_product_bench_owner_leaves_its_adapter_to_safe_over_loopback() {
    if support::supervised(
        "bench_run::loss::ending_the_product_bench_owner_leaves_its_adapter_to_safe_over_loopback",
    ) {
        return;
    }
    let folder = support::case_folder();
    let journal = folder.join("owner-loss.bytes");
    let peer = hbs_testkit::loopback_peer(
        vec![
            hbs_testkit::Exchange {
                receive: 4,
                reply: b"DEMO,EXAMPLE0001\n".to_vec(),
            },
            hbs_testkit::Exchange {
                receive: 21,
                reply: b"INVALID STREAM FRAME\n".to_vec(),
            },
        ],
        &journal,
        Duration::from_secs(30),
    );
    let args = [
        "--exact",
        "bench_run::loss::product_bench_owner_entry",
        "--nocapture",
        "--quiet",
        "--skip",
        &format!("{ARG}{}", peer.port()),
    ]
    .map(std::ffi::OsString::from);
    let mut owner = hbs_testkit::start_bounded(
        &std::env::current_exe().unwrap(),
        &args,
        &folder,
        b"",
        support::PROGRAM,
    );
    while !owner
        .read_line()
        .windows(READY.len())
        .any(|w| w == READY.as_bytes())
    {}
    let before = fs::read(&journal).unwrap();
    assert!(!before.windows(b"STOP\n".len()).any(|w| w == b"STOP\n"));
    owner.end_root_after(READY.as_bytes());
    let ended = owner.finish();
    assert_eq!(ended.exit_code, Some(99));
    peer.finish();
    let after = fs::read(&journal).unwrap();
    assert_eq!(
        after.strip_prefix(before.as_slice()),
        Some(b"STOP\n".as_slice())
    );
    let raw = String::from_utf8(after).unwrap();
    let actual = raw.lines().skip(1).collect::<Vec<_>>();
    assert_eq!(actual.first(), Some(&"ID?"));
    assert!(actual.contains(&"START"));
    assert_eq!(actual.last(), Some(&"STOP"), "{actual:?}");
    let root = hbs_machine_store::read::StoreRoot::new(folder.join("machine")).unwrap();
    let survivors = hbs_machine_store::write::MachineStore::open_writer(root)
        .unwrap()
        .survivors()
        .unwrap();
    assert_eq!(survivors.len(), 1);
    assert_eq!(survivors[0].channel.role.as_str(), "cooler");
    let run = support::run_folder(&folder.join("runs"));
    assert!(!hbs_run_store::fold_run(&run).unwrap().result.complete);
}
