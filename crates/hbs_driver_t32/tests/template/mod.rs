#![cfg(test)]
//! The debugger pack template of this driver, `templates/t32_debugger` (package ONB-2, IMP-003).
//! The app folder holds it complete: `ops\build-app.ps1` and `ops\build-app.cmd` put the built
//! `hbs-driver-t32.exe` beside its files (`target\app\templates\t32_debugger\`), and a person
//! copies that folder into a project's pack place and writes the SHA-256 of the PC's Remote API
//! DLL in it. These cases read the template's own bytes, run this build's executable as the file
//! the template lists, and load only the test library of `hbs_testkit` (no vendor DLL, no port).
use hbs_bench::{DriverBody, RunSpec};
use hbs_schema::{Digest, Name, TreeKind, Value};
use hbs_testkit::{Limits, Role, Started};
use std::{
    fs,
    path::{Path, PathBuf},
    time::Duration,
};

const LIMITS: Limits = Limits {
    case: Duration::from_secs(45),
    reap: Duration::from_secs(8),
};
const MANIFEST: &str = include_str!("../../../../templates/t32_debugger/pack.toml");
const LAYOUT: &[u8] = include_bytes!("../../../../templates/t32_debugger/target.toml");
const RPC: &str = include_str!("../../../../fixtures/s3/driver_std/runtime.lines");
const OPS: &str = include_str!("../../../../fixtures/s5/debugger/operation.lines");
/// The template's stand-in for the digest a person writes, as it is in the file.
const PLACEHOLDER: &str = "sha256:write-the-sha-256-of-the-api-dll-here";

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

fn decode(text: &str) -> hbs_bench::PackManifest {
    let tree = hbs_files::parse_toml(text.as_bytes()).unwrap();
    let decoded = hbs_bench::decode_manifest(&tree, None);
    assert!(decoded.diagnostics.is_empty(), "{:?}", decoded.diagnostics);
    decoded.value.unwrap()
}

/// The file name of this build's driver, which the template must list and run.
fn built_name() -> String {
    Path::new(env!("CARGO_BIN_EXE_hbs-driver-t32"))
        .file_name()
        .unwrap()
        .to_str()
        .unwrap()
        .to_owned()
}

/// The template is an unverified template of one driver of `debugger@1` on TCP with bytes on
/// open, no identity query and no group, which this driver's start takes (`Backend::new`), and
/// it lists and runs the built executable by its file name beside the manifest and the target
/// layout. Catches a template that names another file than the bin target builds, another type,
/// transport or open effect, a group the driver refuses, or a file it does not list.
#[test]
fn the_template_lists_and_runs_this_driver_for_the_debugger_type() {
    assert_eq!(
        MANIFEST.lines().next(),
        Some("# hbs-template 1 · 템플릿(미검증)")
    );
    assert!(!MANIFEST.contains('\r'));
    let manifest = decode(MANIFEST);
    assert_eq!(manifest.id.as_str(), "example.t32_debugger");
    let program = built_name();
    assert_eq!(program, "hbs-driver-t32.exe");
    assert_eq!(
        manifest
            .files
            .iter()
            .map(|f| f.value.as_str())
            .collect::<Vec<_>>(),
        ["pack.toml", program.as_str(), "target.toml"]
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
    let words = |names: &[Name]| {
        names
            .iter()
            .map(|n| n.as_str().to_owned())
            .collect::<Vec<_>>()
    };
    assert_eq!(words(&driver.transports), ["tcp"]);
    assert_eq!(words(&driver.open_effects), ["bytes"]);
    assert!(driver.groups.is_empty());
    assert_eq!(driver.identify.as_deref(), Some("none"));
    assert!(
        matches!(&driver.body, DriverBody::Run(RunSpec::Program { program: listed }) if *listed == program),
        "{:?}",
        driver.body
    );
}

/// The template's target layout is a version-1 layout that declares nothing (no register, no
/// writable data, and none of the GDB server's breakpoint and reset declarations, which this
/// driver refuses). Its DLL digest is a placeholder that is no digest, so the pack loads no
/// library until a person writes one. Its settings ask the bench file for the DLL's path and the
/// target's byte order, and take the layout from the listed file. Catches a template that ships
/// a guessed target, a digest of some library, or a default path or byte order it cannot know.
#[test]
fn the_template_declares_no_target_no_library_and_asks_the_bench_for_the_rest() {
    assert!(!LAYOUT.contains(&b'\r'));
    let layout = hbs_files::debugger_layout::Layout::read(LAYOUT).unwrap();
    assert!(layout.registers().is_empty());
    assert!(layout.breakpoint.is_none());
    assert!(layout.reset.is_none());
    for address in [0, 4096, 0x2000_0000, u64::MAX - 7] {
        for width in [1, 2, 4, 8] {
            assert!(layout.data_word(address, width, true).is_none());
        }
    }
    let manifest = decode(MANIFEST);
    let settings = &manifest.drivers[0].settings;
    let default = |name: &str| {
        settings
            .iter()
            .find(|p| p.name.as_str() == name)
            .and_then(|p| p.default.as_ref())
            .map(|d| d.value.clone())
    };
    assert_eq!(default("api_sha256").as_deref(), Some(PLACEHOLDER));
    assert!(Digest::new(PLACEHOLDER).is_none());
    assert_eq!(default("api_library"), None);
    assert_eq!(default("byte_order"), None);
    let missing = hbs_files::debugger_layout::settings(&[], settings).unwrap_err();
    assert!(missing.contains("api_library"), "{missing}");
    let text = |s: &str| TreeKind::Text(s.to_owned());
    let missing = hbs_files::debugger_layout::settings(
        &[("api_library".to_owned(), text("C:/EXAMPLE/api.dll"))],
        settings,
    )
    .unwrap_err();
    assert!(missing.contains("byte_order"), "{missing}");
    let given = hbs_files::debugger_layout::settings(
        &[
            ("api_library".to_owned(), text("C:/EXAMPLE/api.dll")),
            ("byte_order".to_owned(), text("little")),
        ],
        settings,
    )
    .unwrap();
    assert!(given.contains(&(
        "target_layout".to_owned(),
        Value::Path("target.toml".to_owned())
    )));
    assert!(given.contains(&("address_unit_bytes".to_owned(), Value::Int(1))));
    assert!(given.contains(&(
        "byte_order".to_owned(),
        Value::Word(Name::new("little").unwrap())
    )));
}

struct Folder {
    dir: PathBuf,
    program: PathBuf,
    hash: String,
}

/// The template's folder as the app folder lays it out, with `manifest` as its `pack.toml`, the
/// test library beside it, and its pack digest.
fn folder(name: &str, manifest: &str) -> Folder {
    let dir = hbs_testkit::scratch_dir(name);
    fs::copy(
        std::env::current_exe()
            .unwrap()
            .with_file_name("hbs_testkit.dll"),
        dir.join("standin.dll"),
    )
    .unwrap();
    let program = dir.join(built_name());
    fs::write(dir.join("pack.toml"), manifest).unwrap();
    fs::write(dir.join("target.toml"), LAYOUT).unwrap();
    fs::copy(env!("CARGO_BIN_EXE_hbs-driver-t32"), &program).unwrap();
    let hash = hbs_files::pack_digest(&[
        ("pack.toml".into(), hbs_files::digest(manifest.as_bytes())),
        (
            built_name(),
            hbs_files::digest(&fs::read(&program).unwrap()),
        ),
        ("target.toml".into(), hbs_files::digest(LAYOUT)),
    ])
    .hex()
    .to_owned();
    Folder { dir, program, hash }
}

fn send(p: &mut Started, id: u32, method: &str, params: &str) {
    let line = item(RPC, "request")
        .replace("@ID@", &id.to_string())
        .replace("@METHOD@", method)
        .replace("@PARAMS@", params);
    p.write(format!("{line}\n").as_bytes());
}

/// Starts `program` in the folder, gives it the handshake and, when it answers with an adapter,
/// opens the template's driver with the library beside it and a byte order: the two replies.
fn open(folder: &Folder, program: &Path) -> (String, Option<String>) {
    let mut p = hbs_testkit::start_bounded(program, &[], &folder.dir, &[], LIMITS);
    send(
        &mut p,
        1,
        "initialize",
        &item(RPC, "initialize").replace("@HASH@", &folder.hash),
    );
    let init = String::from_utf8(p.read_line()).unwrap();
    let mut opened = None;
    if init.contains(item(RPC, "has_adapter")) {
        let library = folder
            .dir
            .join("standin.dll")
            .to_str()
            .unwrap()
            .replace(char::from(92), "/");
        let settings = format!("{{\"api_library\":\"{library}\",\"byte_order\":\"big\"}}");
        send(
            &mut p,
            2,
            "device.open",
            &item(RPC, "open")
                .replace("@DRIVER@", "example.t32_debugger")
                .replace("@ADDRESS@", "tcp:127.0.0.1:32123")
                .replace("@EXTRA@", "")
                .replace("{}", &settings),
        );
        // The driver logs what the library answered before its reply; the reply is the line
        // with a result or an error.
        opened = loop {
            let line = String::from_utf8(p.read_line()).unwrap();
            if line.contains(item(RPC, "has_result")) || line.contains(item(RPC, "has_error")) {
                break Some(line);
            }
        };
    }
    let _ended = p.finish();
    (init, opened)
}

/// The template's manifest completed as the manual says: the digest of the test library in
/// `api_sha256`.
fn completed() -> String {
    let library = std::env::current_exe()
        .unwrap()
        .with_file_name("hbs_testkit.dll");
    let digest = hbs_files::digest(&fs::read(library).unwrap());
    let completed = MANIFEST.replace(PLACEHOLDER, digest.as_str());
    assert_ne!(completed, MANIFEST);
    completed
}
/// The template's folder, completed as the manual says (the library's digest written in
/// `api_sha256`; its path and the byte order in the bench's settings), is a pack the driver
/// starts and opens in: the driver finds itself as the listed file, answers the handshake with
/// the pack's digest and opens the debugger with the empty target layout. The template as
/// shipped opens nothing (its placeholder is no digest), and the executable under a name the
/// template does not list is refused at the handshake. Catches a layout that puts the driver
/// under another name, a template whose layout or settings the driver refuses at open, and a
/// placeholder that would let a library load.
///
/// The three starts were one case of 45 s before, with two folder copies and a third copy of the
/// driver; the load of other builds and tests brought it near its limit (package LOAD-9). Each
/// is a case of its own now.
#[test]
fn the_completed_template_opens_with_its_digest() {
    if hbs_testkit::supervise(
        "template::the_completed_template_opens_with_its_digest",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    let done = folder("t32-template-done", &completed());
    let (init, opened) = open(&done, &done.program);
    assert!(
        init.contains(item(RPC, "has_adapter")) && init.contains(&done.hash),
        "{init}"
    );
    let opened = opened.unwrap();
    assert!(opened.contains(item(OPS, "debugger_type")), "{opened}");
}
/// The template as shipped (its placeholder is no digest) opens nothing.
#[test]
fn the_shipped_template_loads_no_library() {
    if hbs_testkit::supervise("template::the_shipped_template_loads_no_library", LIMITS)
        == Role::Supervisor
    {
        return;
    }
    let shipped = folder("t32-template-shipped", MANIFEST);
    let (init, opened) = open(&shipped, &shipped.program);
    assert!(init.contains(item(RPC, "has_adapter")), "{init}");
    let opened = opened.unwrap();
    assert!(
        opened.contains(item(RPC, "has_error"))
            && opened.contains("admitted pack does not declare the vendor DLL digest"),
        "{opened}"
    );
}
/// The driver under a name the completed template does not list is refused at the handshake.
#[test]
fn the_driver_under_a_name_the_template_does_not_list_is_refused() {
    if hbs_testkit::supervise(
        "template::the_driver_under_a_name_the_template_does_not_list_is_refused",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    let done = folder("t32-template-done", &completed());
    let other = done.dir.join("debugger.exe");
    fs::copy(env!("CARGO_BIN_EXE_hbs-driver-t32"), &other).unwrap();
    let (init, opened) = open(&done, &other);
    assert!(
        init.contains(item(RPC, "has_error"))
            && init.contains("the running executable is not a listed driver of this pack"),
        "{init}"
    );
    assert_eq!(opened, None);
}
