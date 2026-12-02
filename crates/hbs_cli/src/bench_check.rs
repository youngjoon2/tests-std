//! `hbs check --bench <file>` (GEN-V-13, `hbs_cli.md` 20.5.2): a bench file checked without
//! equipment.
//!
//! It reads the bench file and decodes it, reads the project and the registry as a check of a
//! test file there does, and holds the bench against the declarations alone: the drivers its
//! devices name, the devices its wires name, the DUT profiles its `dut` table names (that each is
//! a profile of the project, GEN-X-05), and for each such profile of the project the roles and
//! the types of its wiring and the protection of its limits. Nothing is opened: no device, no
//! port, no driver process, and nothing is written but the two streams. What the opened devices
//! report (endpoints, channels, ratings) and this PC's permission of a pack are a bench run's
//! preflight and arming, not this check's.

use std::io::Write;
use std::path::Path;

use hbs_bench::{Bench, Role, Wire, wires_for};
use hbs_catalog::{DriverSummary, Protects, Registry, TypeLookup};
use hbs_schema::language::{Language, LocalizedText};
use hbs_schema::{
    Diagnostic, DiagnosticData, DiagnosticKind, Layer, Severity, Tree, TreeEntry, TreeKind,
    TreeValue,
};
use hbs_text::{ByteRange, TextDocument};

use crate::check::{self, CheckCode};
use crate::command::CheckBenchRequest;
use crate::diagnostic::line;
use crate::error::CliError;
use crate::install::Install;
use crate::loader;
use crate::text::{self, say};

/// The suffix of a bench file's name (`hbs_bench.md` 19: the decoder is given the name before
/// it).
const BENCH_SUFFIX: &str = ".bench.toml";

/// A device's driver that no selected pack declares, or that two or more declare.
const DRIVER_UNKNOWN: DiagnosticKind = DiagnosticKind("driver-unknown");
/// A wire whose device is not a device of the bench file.
const WIRE_DEVICE_UNKNOWN: DiagnosticKind = DiagnosticKind("wire-device-unknown");
/// A role of a profile wired more than once (in `[wiring]` and `[dut.<p>.wiring]`).
const WIRE_DUPLICATE: DiagnosticKind = DiagnosticKind("wire-duplicate");
/// A wire of `[dut.<p>.wiring]` whose role the profile `p` does not have: the spelling the
/// profile decoder gives a name that names no role (`hbs_bench.md` 25).
const ROLE_UNKNOWN: DiagnosticKind = DiagnosticKind("role-unknown");
/// A role of the profile without a wire: preflight's spelling of the same fact (`hbs_plan.md`
/// 6.3).
const ROLE_NOT_WIRED: DiagnosticKind = DiagnosticKind("role-not-wired");
/// A role whose type the registry does not give as one type: its wire's type is not checked.
const ROLE_TYPE_UNKNOWN: DiagnosticKind = DiagnosticKind("role-type-unknown");
/// The wired driver does not implement the role's type: preflight's spelling.
const DRIVER_TYPE_MISMATCH: DiagnosticKind = DiagnosticKind("driver-type-mismatch");
/// The wired driver does not declare a group the role needs: preflight's spelling.
const GROUP_NOT_OFFERED: DiagnosticKind = DiagnosticKind("group-not-offered");
/// A role bound to a limit whose wired driver declares no group of hardware protection: the
/// fixed phrase 「소프트웨어 한계뿐」 of ux 3.
const SOFTWARE_LIMIT_ONLY: DiagnosticKind = DiagnosticKind("software-limit-only");
/// A profile the bench names that the project has and that could not be read: the plan's
/// spelling of the same fact (`hbs_plan.md` 4.12).
const DUT_PROFILE_UNREADABLE: DiagnosticKind = DiagnosticKind("dut-profile-unreadable");

/// A diagnostic of the bench check on the bench file: the layer `binding`, no data, the words in
/// both languages.
fn finding(
    severity: Severity,
    kind: DiagnosticKind,
    range: ByteRange,
    words: LocalizedText,
) -> Diagnostic {
    Diagnostic {
        severity,
        layer: Layer::Binding,
        kind,
        range,
        message: words.korean,
        translation: Some((Language::English, words.english.into())),
        data: DiagnosticData::None,
    }
}

/// The name a bench file's name gives: `<name>.bench.toml`, the name not empty.
fn bench_name(path: &Path) -> Option<&str> {
    path.file_name()
        .and_then(|name| name.to_str())
        .and_then(|name| name.strip_suffix(BENCH_SUFFIX))
        .filter(|name| !name.is_empty())
}

/// The key ranges of the bench file's `dut` table, by key, in file order.
fn dut_keys(tree: &Tree) -> Vec<(&str, ByteRange)> {
    match tree.root.get("dut") {
        Some(TreeEntry {
            value:
                TreeValue {
                    kind: TreeKind::Table(table),
                    ..
                },
            ..
        }) => table
            .entries
            .iter()
            .map(|entry| (entry.key.as_str(), entry.key_range))
            .collect(),
        _ => Vec::new(),
    }
}

/// The declarations of the driver `id` in the selected packs of `registry`, with each pack's id.
fn drivers<'r>(
    registry: &'r Registry,
    id: &hbs_schema::TypeName,
) -> Vec<(&'r str, &'r DriverSummary)> {
    registry
        .packs()
        .iter()
        .filter(|pack| pack.selected)
        .flat_map(|pack| {
            pack.drivers
                .iter()
                .filter(move |driver| driver.id == *id)
                .map(move |driver| (pack.id.as_str(), driver))
        })
        .collect()
}

/// The checks of the bench alone: every device's driver is declared by exactly one selected
/// pack, and every wire (`[wiring]` and each `[dut.<p>.wiring]`) names a device of the bench.
fn bench_findings(bench: &Bench, registry: &Registry) -> Vec<Diagnostic> {
    let mut found = Vec::new();
    for device in &bench.devices {
        let declared = drivers(registry, &device.driver.value);
        let name = device.name.as_str();
        let driver = device.driver.value.as_str();
        let words = match declared.as_slice() {
            [_] => continue,
            [] => hbs_schema::human_text!(
                "Device {name}: driver {driver}: no selected pack declares it.",
                "장비 `{name}`의 드라이버 `{driver}`: 고른 팩 가운데 그 드라이버를 선언한 것이 없다."
            ),
            several => {
                let packs = several
                    .iter()
                    .map(|(pack, _)| *pack)
                    .collect::<Vec<_>>()
                    .join(", ");
                hbs_schema::human_text!(
                    "Device {name}: driver {driver}: declared by multiple packs ({packs}). No declaration selected.",
                    "장비 `{name}`의 드라이버 `{driver}`: 팩 {packs}가 함께 선언했다. 어느 쪽도 쓰지 않는다."
                )
            }
        };
        found.push(finding(
            Severity::Error,
            DRIVER_UNKNOWN,
            device.driver.range,
            words,
        ));
    }
    let every = bench
        .wiring
        .iter()
        .chain(bench.dut_wiring.iter().flat_map(|dut| dut.wires.iter()));
    for wire in every {
        let device = &wire.target.value.device;
        if bench.devices.iter().any(|known| known.name == *device) {
            continue;
        }
        let target = target_text(wire);
        let device = device.as_str();
        found.push(finding(
            Severity::Error,
            WIRE_DEVICE_UNKNOWN,
            wire.target.range,
            hbs_schema::human_text!(
                "Wire {target}: device {device} is not in this bench file.",
                "배선 `{target}`의 장비 `{device}`가 이 벤치 파일에 없다."
            ),
        ));
    }
    found
}

/// A wire's target as written: the device and its segments joined by dots.
fn target_text(wire: &Wire) -> String {
    let mut text = wire.target.value.device.as_str().to_owned();
    for segment in &wire.target.value.rest {
        text.push('.');
        text.push_str(segment);
    }
    text
}

/// The checks of the bench for one profile `profile` of the project, whose key in the `dut`
/// table is at `key`: for each role, in the profile's order, its wires (`wires_for`: the common
/// ones, then the profile's), and then each wire of the profile's own table whose role the
/// profile does not have. A wire of `[wiring]` whose role the profile does not have is no
/// finding: the common wires serve every profile, each its own roles.
fn profile_findings(
    bench: &Bench,
    profile: &hbs_bench::DutProfile,
    registry: &Registry,
    key: ByteRange,
) -> Vec<Diagnostic> {
    let mut found = Vec::new();
    let wires = wires_for(bench, &profile.name);
    let p = profile.name.as_str();
    for role in &profile.roles {
        let mine: Vec<&Wire> = wires.iter().filter(|wire| wire.role == role.name).collect();
        let r = role.name.as_str();
        match mine.as_slice() {
            [] => found.push(finding(
                Severity::Hint,
                ROLE_NOT_WIRED,
                key,
                hbs_schema::human_text!(
                    "DUT profile {p}: role {r} has no wire. Preflight refuses a test that uses it on this bench.",
                    "DUT 프로필 `{p}`의 역할 `{r}`에 배선이 없다. 그 역할을 쓰는 테스트는 이 벤치에서 사전 점검이 거부한다."
                ),
            )),
            [wire] => found.extend(wire_findings(bench, profile, role, wire, registry)),
            [_, later @ ..] => {
                let targets = mine
                    .iter()
                    .map(|wire| target_text(wire))
                    .collect::<Vec<_>>()
                    .join(", ");
                for wire in later {
                    found.push(finding(
                        Severity::Error,
                        WIRE_DUPLICATE,
                        wire.target.range,
                        hbs_schema::human_text!(
                            "DUT profile {p}: role {r} is wired more than once: {targets}. No wire selected.",
                            "DUT 프로필 `{p}`의 역할 `{r}`이 두 번 이상 배선되었다: {targets}. 어느 쪽도 쓰지 않는다."
                        ),
                    ));
                }
            }
        }
    }
    let own = bench
        .dut_wiring
        .iter()
        .filter(|dut| dut.dut == profile.name)
        .flat_map(|dut| dut.wires.iter());
    for wire in own {
        if profile.roles.iter().any(|role| role.name == wire.role) {
            continue;
        }
        let r = wire.role.as_str();
        found.push(finding(
            Severity::Warning,
            ROLE_UNKNOWN,
            wire.target.range,
            hbs_schema::human_text!(
                "DUT profile {p} has no role {r}. This wire is not used.",
                "DUT 프로필 `{p}`에 역할 `{r}`이 없다. 이 배선은 쓰이지 않는다."
            ),
        ));
    }
    found
}

/// The checks of one role's one wire against the declarations: the driver of its device
/// implements the role's type, declares every group the role needs, and, when the role is bound
/// to a limit (`feeds` or `limits`), declares a group the type declares as hardware protection
/// (`protects = "hardware"`, judgment D-26); else the limit is the software's alone. A device
/// that is not on the bench or a driver no single pack declares is the bench's finding already.
fn wire_findings(
    bench: &Bench,
    profile: &hbs_bench::DutProfile,
    role: &Role,
    wire: &Wire,
    registry: &Registry,
) -> Vec<Diagnostic> {
    let Some(device) = bench
        .devices
        .iter()
        .find(|device| device.name == wire.target.value.device)
    else {
        return Vec::new();
    };
    let [(_, driver)] = drivers(registry, &device.driver.value)[..] else {
        return Vec::new();
    };
    let (p, r, d) = (
        profile.name.as_str(),
        role.name.as_str(),
        device.name.as_str(),
    );
    let drv = driver.id.as_str();
    let range = wire.target.range;
    let kind = match registry.lookup(&role.type_name) {
        TypeLookup::Found(kind) => kind,
        TypeLookup::Missing | TypeLookup::Ambiguous(_) => {
            let t = role.type_name.as_str();
            return vec![finding(
                Severity::Warning,
                ROLE_TYPE_UNKNOWN,
                range,
                hbs_schema::human_text!(
                    "DUT profile {p}: role {r}: the registry gives no single type {t}, so the type of its wire was not checked.",
                    "DUT 프로필 `{p}`의 역할 `{r}`: 레지스트리가 타입 `{t}`를 하나로 주지 않아 그 배선의 타입을 보지 않았다."
                ),
            )];
        }
    };
    let id = kind.id.to_string();
    if !driver.implements.contains(&kind.id) {
        let implements = if driver.implements.is_empty() {
            "-".to_owned()
        } else {
            driver
                .implements
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join(", ")
        };
        return vec![finding(
            Severity::Error,
            DRIVER_TYPE_MISMATCH,
            range,
            hbs_schema::human_text!(
                "DUT profile {p}: role {r} (type {id}): driver {drv} of device {d} does not implement it (implements: {implements}).",
                "DUT 프로필 `{p}`의 역할 `{r}`(타입 {id}): 장비 `{d}`의 드라이버 `{drv}`가 이 타입을 구현하지 않는다(구현: {implements})."
            ),
        )];
    }
    let mut found = Vec::new();
    for group in &role.needs {
        if driver.groups.contains(group) {
            continue;
        }
        let g = group.as_str();
        found.push(finding(
            Severity::Error,
            GROUP_NOT_OFFERED,
            range,
            hbs_schema::human_text!(
                "DUT profile {p}: role {r} needs group {g}; driver {drv} of device {d} does not declare it.",
                "DUT 프로필 `{p}`의 역할 `{r}`이 쓰는 그룹 `{g}`: 장비 `{d}`의 드라이버 `{drv}`가 선언하지 않는다."
            ),
        ));
    }
    let bound = role.feeds.is_some() || !role.limits.is_empty();
    let protected = driver
        .groups
        .iter()
        .any(|group| kind.protects(group) == Some(&Protects::Hardware));
    if bound && !protected {
        found.push(finding(
            Severity::Warning,
            SOFTWARE_LIMIT_ONLY,
            range,
            hbs_schema::human_text!(
                "DUT profile {p}: role {r}: Software limit only. Driver {drv} of device {d} declares no group that type {id} declares as hardware protection (protects = \"hardware\").",
                "DUT 프로필 `{p}`의 역할 `{r}`: 소프트웨어 한계뿐. 장비 `{d}`의 드라이버 `{drv}`가 선언한 그룹 가운데 타입 {id}이 하드웨어 보호(protects = \"hardware\")로 선언한 것이 없다."
            ),
        ));
    }
    found
}

/// Writes `diagnostics` of the bench file on `err` (7.3) and answers whether one is an error.
fn written(
    err: &mut dyn Write,
    path: &Path,
    document: &TextDocument,
    diagnostics: &[Diagnostic],
) -> bool {
    let mut findings = false;
    for diagnostic in diagnostics {
        say(err, &line(path, document, diagnostic, &[]));
        findings |= matches!(diagnostic.severity, Severity::Error | Severity::Unresolved);
    }
    findings
}

/// `hbs check --bench <file>` (`hbs_cli.md` 20.5.2). On the error stream: the bench decoder's
/// diagnostics, the project file's diagnostics and the registry problem lines, the warnings of
/// GEN-X-05 on the profiles the bench names that the project does not have, the findings of the
/// bench's devices and wires, then for each profile of the project the bench names (each file
/// of that name, in the walk's order) the diagnostics of its files and the findings of its
/// wiring. On the output: a line `[정적 검사] DUT 프로필: <이름> (<경로>)` for each profile it
/// checked, or `[정적 검사] 검사한 DUT 프로필 없음` when it checked none.
///
/// The code is `Findings` when a diagnostic written has severity `error` or `unresolved`, or
/// the registry has a problem of a pack the project pins (20.5 item 4); a load error is a
/// [`CliError`] whose message was written (exit 2).
pub fn check_bench(
    request: &CheckBenchRequest,
    install: &Install,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<CheckCode, CliError> {
    let (shared, local) = loader::bench_file(&request.bench, install, err)?;
    let loader::BenchText {
        file,
        tree,
        document,
    } = shared;
    // `read_bench_layers` refused any other name; a name it let through without one is the same
    // refusal, never an empty name filled in.
    let Some(name) = bench_name(&file.path) else {
        let error = CliError::from(crate::BenchLayerFault::NotBenchName {
            path: file.path.clone(),
        });
        say(err, &text::bench_error(&error));
        return Err(error);
    };
    let decoded = hbs_bench::decode_bench(&tree, Some(name));
    let mut findings = written(err, &file.path, &document, &decoded.diagnostics);
    // ADR 0057: the local layer's findings are the command's error (exit 2), after its lines;
    // the bench is not checked with its shared layer alone.
    let decoded = match &local {
        None => decoded
            .value
            .map(|bench| hbs_bench::local::layer_bench(&bench, None)),
        Some(local) => {
            let read = hbs_bench::local::decode_bench_local(&local.tree, Some(name));
            let mut found = read.diagnostics.clone();
            let layered = match (&decoded.value, &read.value) {
                (Some(bench), Some(written_local)) => {
                    let layered = hbs_bench::local::layer_bench(bench, Some(written_local));
                    found.extend(layered.diagnostics.iter().cloned());
                    Some(layered)
                }
                _ => None,
            };
            if found.iter().any(|f| f.severity == Severity::Error) || read.value.is_none() {
                written(err, &local.file.path, &local.document, &found);
                let error = CliError::from(crate::BenchLayerFault::Problems {
                    path: local.file.path.clone(),
                    count: found
                        .iter()
                        .filter(|f| f.severity == Severity::Error)
                        .count(),
                    found: LocalizedText::render(|lang| {
                        found
                            .iter()
                            .map(|d| format!("{} {}", d.kind.0, d.message_in(lang)))
                            .collect::<Vec<_>>()
                            .join(" · ")
                    }),
                });
                say(err, &text::bench_error(&error));
                return Err(error);
            }
            layered
        }
    };
    let decoded = hbs_schema::Decoded {
        value: decoded
            .and_then(|layered| layered.value)
            .map(|layered| layered.bench),
        diagnostics: Vec::new(),
    };
    let context = loader::bench_context(&file.path, install, err)?;
    findings |= context.findings;
    let registry = &context.registry;
    let project = context.project.as_deref().and_then(check::project_files);
    if let Some(project) = &project {
        written(
            err,
            &file.path,
            &document,
            &check::removed_profiles(&tree, project),
        );
    }
    let stage = crate::presentation::label("Static check", "정적 검사");
    let mut shown = String::new();
    if let Some(bench) = &decoded.value {
        findings |= written(err, &file.path, &document, &bench_findings(bench, registry));
        let keys = dut_keys(&tree);
        let mut named: Vec<&hbs_schema::Name> = Vec::new();
        for dut in &bench.dut_wiring {
            if !named.contains(&&dut.dut) {
                named.push(&dut.dut);
            }
        }
        // Each profile the bench names, in the order it names them, and of each name every
        // profile file of the project, in the walk's order.
        let files = project.iter().flat_map(|project| project.profiles.iter());
        let checked: Vec<&(String, std::path::PathBuf)> = named
            .iter()
            .flat_map(|dut| {
                files
                    .clone()
                    .filter(move |(profile_name, _)| profile_name == dut.as_str())
            })
            .collect();
        for (profile_name, path) in checked {
            let Some((_, key)) = keys.iter().find(|(key, _)| *key == profile_name.as_str()) else {
                continue;
            };
            shown.push_str(&crate::console_format!(
                "[{stage}] DUT profile: {profile_name} ({})\n",
                "[{stage}] DUT 프로필: {profile_name} ({})\n",
                path.display()
            ));
            let (loaded, profile_findings_of) = loader::bench_profile(path, registry.units(), err);
            findings |= profile_findings_of;
            let diagnostics = match loaded {
                Ok(profile) => profile_findings(bench, &profile, registry, *key),
                Err(reason) => {
                    let shown_path = path.display().to_string();
                    let words = LocalizedText {
                        english: format!(
                            "DUT profile {profile_name} ({shown_path}): could not read it: {}. Its wiring was not checked.",
                            reason.english
                        ),
                        korean: format!(
                            "DUT 프로필 `{profile_name}`({shown_path})을 읽지 못했다: {}. 이 프로필의 배선을 보지 않았다.",
                            reason.korean
                        ),
                    };
                    vec![finding(
                        Severity::Warning,
                        DUT_PROFILE_UNREADABLE,
                        *key,
                        words,
                    )]
                }
            };
            findings |= written(err, &file.path, &document, &diagnostics);
        }
    }
    if shown.is_empty() {
        shown = crate::console_format!(
            "[{stage}] No DUT profiles checked\n",
            "[{stage}] 검사한 DUT 프로필 없음\n"
        );
    }
    if let Err(error) = out.write_all(shown.as_bytes()).and_then(|()| out.flush()) {
        say(err, &text::output(&error.to_string()));
    }
    let pinned = check::pinned_pack_problems(registry, &context.pinned);
    Ok(CheckCode::of(findings || pinned))
}
