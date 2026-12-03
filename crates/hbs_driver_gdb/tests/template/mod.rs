#![cfg(test)]
//! The debugger pack template of this driver, `templates/rsp_debugger` (package ONB-2, IMP-003).
//! The app folder holds it complete: `ops\build-app.ps1` and `ops\build-app.cmd` put the built
//! `hbs-driver-gdb.exe` beside its files (`target\app\templates\rsp_debugger\`), and a person
//! copies that folder into a project's pack place. These cases read the template's own bytes
//! and run this build's executable as the file the template lists; they open no TCP peer (the
//! opened driver is the subject of `native`).
use hbs_bench::{DriverBody, RunSpec};
use hbs_schema::{Name, TreeKind, Value};
use hbs_testkit::{Limits, Role, Started};
use std::{fs, path::Path, time::Duration};

const LIMITS: Limits = Limits {
    case: Duration::from_secs(45),
    reap: Duration::from_secs(8),
};
const MANIFEST: &str = include_str!("../../../../templates/rsp_debugger/pack.toml");
const LAYOUT: &[u8] = include_bytes!("../../../../templates/rsp_debugger/target.toml");
const CONFORMANCE_LAYOUT: &[u8] =
    include_bytes!("../../../../templates/rsp_debugger/conformance-target.toml");
const RPC: &str = include_str!("../../../../fixtures/s3/driver_std/runtime.lines");

fn item<'a>(lines: &'a str, key: &str) -> &'a str {
    lines
        .lines()
        .skip(1)
        .find_map(|line| {
            line.split_once('|')
                .filter(|(k, _)| *k == key)
                .map(|(_, v)| v)
        })
        .unwrap()
}

fn manifest() -> hbs_bench::PackManifest {
    let tree = hbs_files::parse_toml(MANIFEST.as_bytes()).unwrap();
    let decoded = hbs_bench::decode_manifest(&tree, None);
    assert!(decoded.diagnostics.is_empty(), "{:?}", decoded.diagnostics);
    decoded.value.unwrap()
}

/// The file name of this build's driver, which the template must list and run.
fn built_name() -> String {
    Path::new(env!("CARGO_BIN_EXE_hbs-driver-gdb"))
        .file_name()
        .unwrap()
        .to_str()
        .unwrap()
        .to_owned()
}

/// The template is an unverified template of one driver of `debugger@1` on TCP with no identity
/// query and no group, which this driver's start takes (`Backend::new`), and it lists and runs
/// the built executable by its file name beside the manifest, the target layout and the
/// conformance session's layout (contract change REV-DBG-C). Catches a
/// template that names another file than the bin target builds (the driver would never start),
/// another type or transport, a group the driver refuses, or a file it does not list.
#[test]
fn the_template_lists_and_runs_this_driver_for_the_debugger_type() {
    assert_eq!(
        MANIFEST.lines().next(),
        Some("# hbs-template 1 · 템플릿(미검증)")
    );
    assert!(!MANIFEST.contains('\r'));
    let manifest = manifest();
    assert_eq!(manifest.id.as_str(), "example.rsp_debugger");
    let program = built_name();
    assert_eq!(program, "hbs-driver-gdb.exe");
    assert_eq!(
        manifest
            .files
            .iter()
            .map(|f| f.value.as_str())
            .collect::<Vec<_>>(),
        [
            "pack.toml",
            program.as_str(),
            "target.toml",
            "conformance-target.toml"
        ]
    );
    let [driver] = manifest.drivers.as_slice() else {
        panic!("the template declares {} drivers", manifest.drivers.len());
    };
    assert_eq!(driver.id, manifest.id);
    assert_eq!(
        driver
            .implements
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>(),
        ["debugger@1"]
    );
    assert_eq!(
        driver
            .transports
            .iter()
            .map(|t| t.as_str())
            .collect::<Vec<_>>(),
        ["tcp"]
    );
    assert!(driver.groups.is_empty());
    assert_eq!(driver.identify.as_deref(), Some("none"));
    assert!(
        matches!(&driver.body, DriverBody::Run(RunSpec::Program { program: listed }) if *listed == program),
        "{:?}",
        driver.body
    );
}

/// The template's target layout is a version-1 layout that declares nothing: no register, no
/// breakpoint, no reset server and no writable data anywhere. Its settings take the layout from
/// that listed file and have no default byte order: a bench file without one is refused at open
/// with the missing setting named, and one with it is taken. Catches a template that ships a
/// guessed target (a writable range, a register, a reset server or a byte order it does not
/// know) or a layout path the pack does not list.
#[test]
fn the_template_declares_no_target_and_asks_the_bench_for_the_byte_order() {
    assert!(!LAYOUT.contains(&b'\r'));
    let layout = hbs_driver_gdb::layout::Layout::read(LAYOUT).unwrap();
    assert!(layout.registers().is_empty());
    assert!(layout.breakpoint.is_none());
    assert!(layout.reset.is_none());
    for address in [0, 4096, 0x2000_0000, u64::MAX - 7] {
        for width in [1, 2, 4, 8] {
            assert!(layout.data_word(address, width, false).is_none());
        }
    }
    let manifest = manifest();
    let settings = &manifest.drivers[0].settings;
    let missing = hbs_files::debugger_layout::settings(&[], settings).unwrap_err();
    assert!(missing.contains("byte_order"), "{missing}");
    let given = hbs_files::debugger_layout::settings(
        &[("byte_order".to_owned(), TreeKind::Text("big".to_owned()))],
        settings,
    )
    .unwrap();
    assert_eq!(
        given,
        [
            (
                "byte_order".to_owned(),
                Value::Word(Name::new("big").unwrap())
            ),
            (
                "target_layout".to_owned(),
                Value::Path("target.toml".to_owned())
            ),
        ]
    );
    assert!(manifest.files.iter().any(|f| f.value == "target.toml"));
}

fn initialize(program: &Path, folder: &Path, hash: &str) -> (String, Option<i64>) {
    let mut p: Started = hbs_testkit::start_bounded(program, &[], folder, &[], LIMITS);
    let line = item(RPC, "request")
        .replace("@ID@", "1")
        .replace("@METHOD@", "initialize")
        .replace("@PARAMS@", &item(RPC, "initialize").replace("@HASH@", hash));
    p.write(format!("{line}\n").as_bytes());
    let reply = String::from_utf8(p.read_line()).unwrap();
    let ended = p.finish();
    (reply, ended.exit_code)
}

/// The template's folder as the app folder lays it out (its two files and this build's driver
/// under the listed name) is a pack the driver starts in: the driver finds itself as the file
/// the pack lists and answers the handshake with the pack's digest. The same executable under a
/// name the template does not list, in the same folder, is refused at the handshake. Catches a
/// layout that puts the driver beside the template under another name, and a template whose
/// digest list the driver does not read.
#[test]
fn the_built_driver_starts_only_as_the_file_the_template_lists() {
    if hbs_testkit::supervise(
        "template::the_built_driver_starts_only_as_the_file_the_template_lists",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    let dir = hbs_testkit::scratch_dir("debugger-template");
    let listed = dir.join(built_name());
    fs::write(dir.join("pack.toml"), MANIFEST).unwrap();
    fs::write(dir.join("target.toml"), LAYOUT).unwrap();
    fs::write(dir.join("conformance-target.toml"), CONFORMANCE_LAYOUT).unwrap();
    fs::copy(env!("CARGO_BIN_EXE_hbs-driver-gdb"), &listed).unwrap();
    let hash = hbs_files::pack_digest(&[
        ("pack.toml".into(), hbs_files::digest(MANIFEST.as_bytes())),
        (built_name(), hbs_files::digest(&fs::read(&listed).unwrap())),
        ("target.toml".into(), hbs_files::digest(LAYOUT)),
        (
            "conformance-target.toml".into(),
            hbs_files::digest(CONFORMANCE_LAYOUT),
        ),
    ])
    .hex()
    .to_owned();

    let (reply, code) = initialize(&listed, &dir, &hash);
    assert!(
        reply.contains(item(RPC, "has_adapter")) && reply.contains(&hash),
        "{reply}"
    );
    assert_eq!(code, Some(0), "{reply}");

    let other = dir.join("debugger.exe");
    fs::copy(env!("CARGO_BIN_EXE_hbs-driver-gdb"), &other).unwrap();
    let (reply, code) = initialize(&other, &dir, &hash);
    assert!(
        reply.contains(item(RPC, "has_error"))
            && reply.contains("the running executable is not a listed driver of this pack"),
        "{reply}"
    );
    assert_eq!(code, Some(2), "{reply}");
}
