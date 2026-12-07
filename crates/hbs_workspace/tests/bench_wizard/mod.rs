//! Package UXR-W3H (ADR 0072 decision 1, `hbs_bench.md` 「계약 변경 UXR-C4」, ACC-7.40 and
//! ACC-7.42): the files the bench setup wizard composes, held against the hand files of
//! `fixtures/s16/bench_wizard/` and read back by the engine's decoders; a device added to a
//! bench that is there; the writer of a plan through Documents; the `.gitignore` line; the app
//! folder's templates.
//!
//! The registry is the supply's over the demo project's pack (`fixtures/s3/demo`), allowed by
//! the demo's trust record, over an empty product place.

use std::fs;
use std::path::PathBuf;
use std::sync::Arc;

use gpui::{AppContext, TestAppContext};
use hbs_bench::local::{decode_bench_local, layer_bench};
use hbs_schema::{BenchLayer, Name, TypeId, TypeName};
use hbs_workspace::{
    BenchAddition, BenchSetup, Documents, EditMerge, PackPlaceInputs, Project, Registries,
    RegistryReady, RegistryState, ScanLimits, SetupDevice, SetupFileChange, SetupFileKind,
    SetupLimits, SetupPlan, SetupRole, SetupWrite, SetupWriteEvent, StoreRoot,
    gitignore_lists_local_layer, read_templates,
};

use crate::support::{Recorder, Scratch};

/// `unwrap` for the tests of this module (the crate's clippy rules keep `unwrap` out of
/// integration tests): the value, or a panic that names what was there instead.
trait Must<T> {
    fn must(self) -> T;
}
impl<T, E: std::fmt::Debug> Must<T> for Result<T, E> {
    fn must(self) -> T {
        self.unwrap_or_else(|e| panic!("{e:?}"))
    }
}
impl<T> Must<T> for Option<T> {
    fn must(self) -> T {
        self.unwrap_or_else(|| panic!("no value"))
    }
}
trait MustErr<E> {
    fn must_err(self) -> E;
}
impl<T: std::fmt::Debug, E> MustErr<E> for Result<T, E> {
    fn must_err(self) -> E {
        match self {
            Ok(value) => panic!("no error: {value:?}"),
            Err(e) => e,
        }
    }
}

const NEW_DUT: &[u8] = include_bytes!("../../../../fixtures/s16/bench_wizard/new/board.dut.toml");
const NEW_BENCH: &[u8] =
    include_bytes!("../../../../fixtures/s16/bench_wizard/new/desk.bench.toml");
const NEW_LOCAL: &[u8] =
    include_bytes!("../../../../fixtures/s16/bench_wizard/new/desk.bench.local.toml");
const NO_EXPECT_BENCH: &[u8] =
    include_bytes!("../../../../fixtures/s16/bench_wizard/new/no-expect/desk.bench.toml");
const NO_EXPECT_LOCAL: &[u8] =
    include_bytes!("../../../../fixtures/s16/bench_wizard/new/no-expect/desk.bench.local.toml");
const NO_EXPECT_DUT: &[u8] =
    include_bytes!("../../../../fixtures/s16/bench_wizard/new/no-expect/board.dut.toml");
const ADD_BEFORE_BENCH: &str =
    include_str!("../../../../fixtures/s16/bench_wizard/add/before/desk.bench.toml");
const ADD_BEFORE_DUT: &str =
    include_str!("../../../../fixtures/s16/bench_wizard/add/before/board.dut.toml");
const ADD_AFTER_BENCH: &str =
    include_str!("../../../../fixtures/s16/bench_wizard/add/after/desk.bench.toml");
const ADD_AFTER_LOCAL: &str =
    include_str!("../../../../fixtures/s16/bench_wizard/add/after/desk.bench.local.toml");
const ADD_AFTER_DUT: &str =
    include_str!("../../../../fixtures/s16/bench_wizard/add/after/board.dut.toml");
const LAYERED_BEFORE_BENCH: &str =
    include_str!("../../../../fixtures/s16/bench_wizard/add-layered/before/desk.bench.toml");
const LAYERED_BEFORE_LOCAL: &str =
    include_str!("../../../../fixtures/s16/bench_wizard/add-layered/before/desk.bench.local.toml");
const LAYERED_BEFORE_DUT: &str =
    include_str!("../../../../fixtures/s16/bench_wizard/add-layered/before/board.dut.toml");
const LAYERED_AFTER_BENCH: &str =
    include_str!("../../../../fixtures/s16/bench_wizard/add-layered/after/desk.bench.toml");
const LAYERED_AFTER_LOCAL: &str =
    include_str!("../../../../fixtures/s16/bench_wizard/add-layered/after/desk.bench.local.toml");
const LAYERED_AFTER_DUT: &str =
    include_str!("../../../../fixtures/s16/bench_wizard/add-layered/after/board.dut.toml");
const CASES: &str = include_str!("../../../../fixtures/s16/bench_wizard/layered.cases");
const V1_BENCH: &str = include_str!("../../../../fixtures/s9/bench_wizard/desk.bench.toml");
const V1_DUT: &str = include_str!("../../../../fixtures/s9/bench_wizard/board.dut.toml");

const DEMO: [(&str, &[u8]); 5] = [
    (
        "hbstudio.toml",
        include_bytes!("../../../../fixtures/s3/demo/hbstudio.toml"),
    ),
    (
        ".hbstudio/packs/demo/pack.toml",
        include_bytes!("../../../../fixtures/s3/demo/.hbstudio/packs/demo/pack.toml"),
    ),
    (
        ".hbstudio/packs/demo/fan.driver.toml",
        include_bytes!("../../../../fixtures/s3/demo/.hbstudio/packs/demo/fan.driver.toml"),
    ),
    (
        ".hbstudio/packs/demo/types/fan.type.toml",
        include_bytes!("../../../../fixtures/s3/demo/.hbstudio/packs/demo/types/fan.type.toml"),
    ),
    (
        ".hbstudio/packs/demo/commands/fan.hbt",
        include_bytes!("../../../../fixtures/s3/demo/.hbstudio/packs/demo/commands/fan.hbt"),
    ),
];

fn name(text: &str) -> Name {
    Name::new(text).unwrap_or_else(|| panic!("{text} is no name"))
}

/// The demo project in `scratch/demo`, its pack allowed, and the documents over it.
fn demo(
    cx: &mut TestAppContext,
    scratch: &Scratch,
) -> (PathBuf, RegistryReady, gpui::Entity<Documents>) {
    for (relative, bytes) in DEMO {
        let segments: Vec<&str> = std::iter::once("demo").chain(relative.split('/')).collect();
        scratch.write(&segments, bytes);
    }
    scratch.write(
        &["machine", "trust.json"],
        include_bytes!("../../../../fixtures/s3/demo/store/trust.json"),
    );
    fs::create_dir_all(scratch.root().join("product")).must();
    let documents = cx.new(Documents::new);
    let project = cx.new(|cx| Project::new(documents.clone(), ScanLimits::PRODUCT, cx));
    let places = PackPlaceInputs::new(Arc::from(scratch.root().join("product")))
        .with_trust_root(StoreRoot::new(scratch.root().join("machine")));
    let registries = cx.new(|cx| Registries::new(places, project.clone(), documents.clone(), cx));
    let folder = scratch.root().join("demo");
    project
        .update(cx, |p, cx| p.open_folder(&folder, cx))
        .must();
    cx.run_until_parked();
    let state = registries.read_with(cx, |r, _| r.state());
    let RegistryState::Ready(ready) = &*state else {
        panic!("the registry is not ready: {state:?}");
    };
    assert!(
        ready
            .bench_drivers()
            .iter()
            .any(|d| d.driver.as_str() == "demo.fan_ascii" && d.selectable()),
        "the demo driver is allowed"
    );
    (folder, ready.clone(), documents)
}

fn fan(device: &str, address: &str, expect: Option<&str>) -> SetupDevice {
    SetupDevice {
        name: name(device),
        driver: TypeName::new("demo.fan_ascii").must(),
        address: Some(address.to_owned()),
        expect: expect
            .map(|serial| vec![(name("serial"), serial.to_owned())])
            .unwrap_or_default(),
    }
}

fn cooler(role: &str, device: &str, limit: bool) -> SetupRole {
    SetupRole {
        role: name(role),
        kind: TypeId::parse("demo.fan@1").must(),
        device: name(device),
        route: vec![],
        needs: vec![],
        safe: None,
        limits: if limit {
            vec![SetupLimits {
                kind: name("speed"),
                name: name("speed_bound"),
                min: None,
                max: "2500 rpm".into(),
            }]
        } else {
            vec![]
        },
        feeds: None,
        switches: None,
        rail: None,
    }
}

/// The lines `<device>|<key>|<layer>|<value>` of the two layers `shared` and `local` together,
/// in the form of `layered.cases`.
fn cases_of(shared: &str, local: &str) -> Vec<String> {
    let shared = hbs_bench::decode_bench(&hbs_files::parse_toml(shared.as_bytes()).must(), None);
    assert!(shared.diagnostics.is_empty(), "{:?}", shared.diagnostics);
    let local = decode_bench_local(&hbs_files::parse_toml(local.as_bytes()).must(), None);
    assert!(local.diagnostics.is_empty(), "{:?}", local.diagnostics);
    let layered = layer_bench(&shared.value.must(), local.value.as_ref());
    assert!(layered.diagnostics.is_empty(), "{:?}", layered.diagnostics);
    let layered = layered.value.must();
    let spelled = |layer: Option<BenchLayer>| layer.map_or("none", |l| l.as_str());
    let mut lines = Vec::new();
    for (device, layer) in layered.bench.devices.iter().zip(&layered.layers) {
        let n = device.name.as_str();
        lines.push(format!(
            "{n}|driver|shared|{}",
            device.driver.value.as_str()
        ));
        let address = device
            .address
            .as_ref()
            .map(|a| format!("{}:{}", a.value.transport.as_str(), a.value.rest))
            .unwrap_or_default();
        lines.push(format!("{n}|address|{}|{address}", spelled(layer.address)));
        if let Some(expect) = layer.expect {
            let value = device
                .expect
                .iter()
                .map(|(key, value)| format!("{}={value}", key.as_str()))
                .collect::<Vec<_>>()
                .join(",");
            lines.push(format!("{n}|expect|{}|{value}", expect.as_str()));
        }
    }
    lines
}

/// The lines of the section `[case]` of `layered.cases`.
fn case(name: &str) -> Vec<String> {
    let mut lines = CASES.lines();
    assert_eq!(lines.next(), Some("hbs-bench-layers 1"));
    lines
        .skip_while(|line| *line != format!("[{name}]"))
        .skip(1)
        .take_while(|line| !line.starts_with('['))
        .map(str::to_owned)
        .collect()
}

/// A new bench in two layers (ACC-7.40, `hbs_bench.md` 「쓴 글이 지킬 성질」 1 to 5): the
/// composed DUT profile, shared layer of schema 2 and local layer are the hand files' bytes in
/// both languages; the shared layer has no address and no expected identity; the layered
/// values are those of `layered.cases`, address and expected identity from the local layer; an
/// expected identity not given is no `expect` key. Catches an address or a serial written to
/// the shared layer (as the wizard of schema 1 did), an empty `expect = {}` that would clear
/// the shared one, a schema 1 shared layer, and bytes that follow the screen language.
#[gpui::test]
fn a_new_bench_is_written_in_two_layers_with_the_address_local(cx: &mut TestAppContext) {
    let scratch = Scratch::new("uxr-w3h-new");
    let (_, ready, _) = demo(cx, &scratch);
    for (expect, bench, local, dut, section) in [
        (
            Some("EXAMPLE_APPROVED"),
            NEW_BENCH,
            NEW_LOCAL,
            NEW_DUT,
            "new",
        ),
        (
            None,
            NO_EXPECT_BENCH,
            NO_EXPECT_LOCAL,
            NO_EXPECT_DUT,
            "new/no-expect",
        ),
    ] {
        let setup = BenchSetup {
            dut: name("board"),
            bench: name("desk"),
            devices: vec![fan("fan", "serial:usb=FFFF:0001:EXAMPLE0001", expect)],
            roles: vec![cooler("cooler", "fan", true)],
        };
        for language in [
            hbs_workspace::Language::English,
            hbs_workspace::Language::Korean,
        ] {
            let texts = setup.compose(&ready, language).must();
            assert_eq!(texts.dut.as_bytes(), dut, "{section}");
            assert_eq!(texts.bench.as_bytes(), bench, "{section}");
            assert_eq!(texts.local.as_bytes(), local, "{section}");
            assert_eq!(
                (
                    texts.dut_file.as_str(),
                    texts.bench_file.as_str(),
                    texts.local_file.as_str()
                ),
                ("board.dut.toml", "desk.bench.toml", "desk.bench.local.toml")
            );
        }
        let bench = std::str::from_utf8(bench).must();
        let local = std::str::from_utf8(local).must();
        assert!(!bench.contains("address") && !bench.contains("expect"));
        assert_eq!(local.contains("expect"), expect.is_some());
        assert_eq!(cases_of(bench, local), case(section), "{section}");
    }
    // A device without this PC's address composes nothing: the wizard's last steps say why.
    let setup = BenchSetup {
        dut: name("board"),
        bench: name("desk"),
        devices: vec![SetupDevice {
            address: None,
            ..fan("fan", "", None)
        }],
        roles: vec![cooler("cooler", "fan", false)],
    };
    assert_eq!(
        setup
            .compose(&ready, hbs_workspace::Language::Korean)
            .must_err(),
        "쓸 수 없음(장비 fan의 이 PC 주소 없음)"
    );
    // The role step's check passes without it.
    assert_eq!(setup.check(&ready, hbs_workspace::Language::Korean), Ok(()));
    scratch.finish();
}

fn addition(
    bench: &str,
    local: Option<&str>,
    dut: &str,
    device: SetupDevice,
    roles: Vec<SetupRole>,
) -> BenchAddition {
    BenchAddition {
        dut_path: PathBuf::from(r"C:\EXAMPLE\demo\board.dut.toml"),
        dut_text: dut.to_owned(),
        bench_path: PathBuf::from(r"C:\EXAMPLE\demo\desk.bench.toml"),
        bench_text: bench.to_owned(),
        local_path: PathBuf::from(r"C:\EXAMPLE\demo\desk.bench.local.toml"),
        local_text: local.map(str::to_owned),
        device,
        roles,
    }
}

fn text_of(plan: &SetupPlan, kind: SetupFileKind) -> &str {
    &plan
        .files
        .iter()
        .find(|f| f.kind == kind)
        .unwrap_or_else(|| panic!("no {kind:?} in the plan"))
        .text
}

/// A device added to a bench of schema 1 with comments and no local layer, and to one of
/// schema 2 with a local layer (ACC-7.42): the three texts are the hand files' bytes; the
/// comparison of the shared layer of schema 1 removes only the `schema` line, so every other
/// line is kept in its order; the plan says the schema was raised; the local layer is new or
/// changed as it was there or not. Catches an edit that rewrites the file (lost comments,
/// moved lines), a device written with its address in the shared layer, a schema raised
/// silently or not at all, and a local layer made over one that is there.
#[gpui::test]
fn a_device_added_to_a_bench_changes_only_its_lines(cx: &mut TestAppContext) {
    let scratch = Scratch::new("uxr-w3h-add");
    let (_, ready, _) = demo(cx, &scratch);
    let lang = hbs_workspace::Language::Korean;
    let plan = addition(
        ADD_BEFORE_BENCH,
        None,
        ADD_BEFORE_DUT,
        fan(
            "fan2",
            "serial:usb=FFFF:0001:EXAMPLE0002",
            Some("EXAMPLE0002"),
        ),
        vec![cooler("cooler2", "fan2", false)],
    )
    .plan(&ready, lang)
    .must();
    assert!(plan.raised_schema);
    assert_eq!(text_of(&plan, SetupFileKind::Bench), ADD_AFTER_BENCH);
    assert_eq!(text_of(&plan, SetupFileKind::BenchLocal), ADD_AFTER_LOCAL);
    assert_eq!(text_of(&plan, SetupFileKind::DutProfile), ADD_AFTER_DUT);
    let bench = plan
        .files
        .iter()
        .find(|f| f.kind == SetupFileKind::Bench)
        .must();
    let SetupFileChange::Changed { before, lines } = &bench.change else {
        panic!("the bench file is changed, not new");
    };
    assert_eq!(before, ADD_BEFORE_BENCH);
    let shown: Vec<String> = lines.iter().map(|l| l.display()).collect();
    assert_eq!(
        shown,
        [
            "- 2: schema = 1",
            "+ 2: schema = 2",
            "+ 10: [device.fan2]",
            "+ 11: driver = \"demo.fan_ascii\"",
            "+ 12: ",
            "+ 15: cooler2 = \"fan2\"",
        ]
    );
    assert!(matches!(
        plan.files
            .iter()
            .find(|f| f.kind == SetupFileKind::BenchLocal)
            .must()
            .change,
        SetupFileChange::New
    ));
    assert_eq!(
        cases_of(ADD_AFTER_BENCH, ADD_AFTER_LOCAL),
        case("add/after")
    );

    let plan = addition(
        LAYERED_BEFORE_BENCH,
        Some(LAYERED_BEFORE_LOCAL),
        LAYERED_BEFORE_DUT,
        fan("fan2", "tcp:192.0.2.10:5555", None),
        vec![cooler("cooler2", "fan2", false)],
    )
    .plan(&ready, lang)
    .must();
    assert!(!plan.raised_schema);
    assert_eq!(text_of(&plan, SetupFileKind::Bench), LAYERED_AFTER_BENCH);
    assert_eq!(
        text_of(&plan, SetupFileKind::BenchLocal),
        LAYERED_AFTER_LOCAL
    );
    assert_eq!(text_of(&plan, SetupFileKind::DutProfile), LAYERED_AFTER_DUT);
    assert!(
        plan.files
            .iter()
            .all(|f| matches!(f.change, SetupFileChange::Changed { .. }))
    );
    assert_eq!(
        cases_of(LAYERED_AFTER_BENCH, LAYERED_AFTER_LOCAL),
        case("add-layered/after")
    );
    scratch.finish();
}

/// What an addition refuses (ACC-7.42, `ux.md` 2.3): a device name the bench has, a role its
/// wiring wires (no overwrite), a role the profile declares with another type, and a limit
/// name the profile has; and the bench of schema 1 the wizard wrote before
/// (`fixtures/s9/bench_wizard`) takes a device with its schema raised and its own lines kept.
/// Catches an addition that overwrites a device or a wire, appends a second `[limit.<name>]`
/// that would break the profile, or moves an old device's address out of the shared layer.
#[gpui::test]
fn an_addition_refuses_a_device_or_role_that_is_there(cx: &mut TestAppContext) {
    let scratch = Scratch::new("uxr-w3h-refuse");
    let (_, ready, _) = demo(cx, &scratch);
    let lang = hbs_workspace::Language::Korean;
    let refused = |device: SetupDevice, roles: Vec<SetupRole>, dut: &str| {
        addition(
            LAYERED_BEFORE_BENCH,
            Some(LAYERED_BEFORE_LOCAL),
            dut,
            device,
            roles,
        )
        .plan(&ready, lang)
        .must_err()
    };
    let address = "tcp:192.0.2.10:5555";
    assert_eq!(
        refused(
            fan("fan", address, None),
            vec![cooler("cooler2", "fan", false)],
            LAYERED_BEFORE_DUT
        ),
        "쓸 수 없음(이미 있는 장비 fan)"
    );
    assert_eq!(
        refused(
            fan("fan2", address, None),
            vec![cooler("cooler", "fan2", false)],
            LAYERED_BEFORE_DUT
        ),
        "쓸 수 없음(이미 배선된 역할 cooler)"
    );
    assert_eq!(
        refused(
            fan("fan2", address, None),
            vec![cooler("cooler2", "fan2", true)],
            LAYERED_BEFORE_DUT
        ),
        "쓸 수 없음(DUT 프로필에 이미 있는 한계 speed_bound)"
    );
    let other = format!("{LAYERED_BEFORE_DUT}\n[role.cooler2]\ntype = \"demo.pump\"\n");
    assert_eq!(
        refused(
            fan("fan2", address, None),
            vec![cooler("cooler2", "fan2", false)],
            &other
        ),
        "쓸 수 없음(DUT 프로필에 이미 있는 역할 cooler2)"
    );
    // The bench of schema 1 the wizard wrote before (`fixtures/s9/bench_wizard`, its address
    // and expected identity in the shared layer): the same refusals; a new device raises the
    // schema and its address goes to a new local layer, the old device's lines as they are.
    let old = addition(
        V1_BENCH,
        None,
        V1_DUT,
        fan("fan", address, None),
        vec![cooler("cooler2", "fan", false)],
    );
    assert_eq!(
        old.plan(&ready, lang).must_err(),
        "쓸 수 없음(이미 있는 장비 fan)"
    );
    let plan = BenchAddition {
        device: fan("fan2", address, None),
        roles: vec![cooler("cooler2", "fan2", false)],
        ..old
    }
    .plan(&ready, lang)
    .must();
    assert!(plan.raised_schema);
    let bench = text_of(&plan, SetupFileKind::Bench);
    assert_eq!(
        bench,
        V1_BENCH.replace("schema = 1", "schema = 2").replace(
            "[wiring]",
            "[device.fan2]\ndriver = \"demo.fan_ascii\"\n\n[wiring]"
        ) + "cooler2 = \"fan2\"\n"
    );
    // A role the profile declares with the same type and nothing more is only wired.
    let same = format!("{LAYERED_BEFORE_DUT}\n[role.cooler2]\ntype = \"demo.fan\"\n");
    let plan = addition(
        LAYERED_BEFORE_BENCH,
        Some(LAYERED_BEFORE_LOCAL),
        &same,
        fan("fan2", address, None),
        vec![cooler("cooler2", "fan2", false)],
    )
    .plan(&ready, lang)
    .must();
    assert!(
        plan.files
            .iter()
            .all(|f| f.kind != SetupFileKind::DutProfile)
    );
    scratch.finish();
}

/// The writer of a plan (ACC-7.40, ACC-7.42): the new bench's three files are written with the
/// bytes shown; a changed file with an unsaved edit is refused with its path and nothing of the
/// plan is written; a file changed after the plan was made is refused the same way. Catches a
/// writer that writes over an unsaved edit or a newer file, writes some files of a refused
/// plan, or writes other bytes than the plan's.
#[gpui::test]
fn the_plan_is_written_as_shown_and_only_over_the_text_it_was_made_from(cx: &mut TestAppContext) {
    let scratch = Scratch::new("uxr-w3h-write");
    let (folder, ready, documents) = demo(cx, &scratch);
    let lang = hbs_workspace::Language::English;
    // A new bench.
    let setup = BenchSetup {
        dut: name("board"),
        bench: name("desk"),
        devices: vec![fan(
            "fan",
            "serial:usb=FFFF:0001:EXAMPLE0001",
            Some("EXAMPLE_APPROVED"),
        )],
        roles: vec![cooler("cooler", "fan", true)],
    };
    let plan = setup.compose(&ready, lang).must().plan(&folder);
    let writer = cx.new(|cx| SetupWrite::new(documents.clone(), plan, cx));
    let events = Recorder::<SetupWriteEvent>::new(&writer, cx);
    writer.update(cx, |w, cx| w.begin(cx));
    cx.run_until_parked();
    assert!(events.take().contains(&SetupWriteEvent::Saved {
        files: vec![
            folder.join("board.dut.toml"),
            folder.join("desk.bench.toml"),
            folder.join("desk.bench.local.toml"),
        ]
    }));
    assert_eq!(fs::read(folder.join("board.dut.toml")).must(), NEW_DUT);
    assert_eq!(fs::read(folder.join("desk.bench.toml")).must(), NEW_BENCH);
    assert_eq!(
        fs::read(folder.join("desk.bench.local.toml")).must(),
        NEW_LOCAL
    );

    // An addition to it, with an unsaved edit in the open bench file: refused, nothing written.
    let other = folder.join("other");
    fs::create_dir(&other).must();
    fs::write(other.join("board.dut.toml"), ADD_BEFORE_DUT).must();
    fs::write(other.join("desk.bench.toml"), ADD_BEFORE_BENCH).must();
    let plan = BenchAddition {
        dut_path: other.join("board.dut.toml"),
        bench_path: other.join("desk.bench.toml"),
        local_path: other.join("desk.bench.local.toml"),
        ..addition(
            ADD_BEFORE_BENCH,
            None,
            ADD_BEFORE_DUT,
            fan(
                "fan2",
                "serial:usb=FFFF:0001:EXAMPLE0002",
                Some("EXAMPLE0002"),
            ),
            vec![cooler("cooler2", "fan2", false)],
        )
    }
    .plan(&ready, lang)
    .must();
    let request = documents
        .update(cx, |d, cx| d.open(&other.join("desk.bench.toml"), cx))
        .must();
    cx.run_until_parked();
    let _ = request;
    let id = documents.read_with(cx, |d, _| {
        d.ids()
            .into_iter()
            .find(|id| {
                d.snapshot(*id)
                    .is_some_and(|s| s.path.as_ref() == other.join("desk.bench.toml"))
            })
            .must()
    });
    let revision = documents.read_with(cx, |d, _| d.snapshot(id).must().revision);
    documents
        .update(cx, |d, cx| {
            d.edit(
                id,
                revision,
                &[hbs_text::Patch {
                    range: hbs_text::ByteRange { start: 0, end: 0 },
                    text: "# edit\n".into(),
                }],
                EditMerge::NewStep,
                cx,
            )
        })
        .must();
    let writer = cx.new(|cx| SetupWrite::new(documents.clone(), plan.clone(), cx));
    writer.update(cx, |w, cx| w.begin(cx));
    cx.run_until_parked();
    let states = writer.read_with(cx, |w, _| w.states_in(lang));
    assert!(
        states[1].1.contains(&format!(
            "Unavailable (unsaved edits {})",
            other.join("desk.bench.toml").display()
        )),
        "{states:?}"
    );
    assert_eq!(
        fs::read_to_string(other.join("desk.bench.toml")).must(),
        ADD_BEFORE_BENCH
    );
    assert_eq!(
        fs::read_to_string(other.join("board.dut.toml")).must(),
        ADD_BEFORE_DUT
    );
    assert!(!other.join("desk.bench.local.toml").exists());

    // The file changed on disk after the plan: refused the same way (a new document service,
    // so that nothing is open).
    let fresh = cx.new(Documents::new);
    fs::write(
        other.join("desk.bench.toml"),
        format!("# newer\n{ADD_BEFORE_BENCH}"),
    )
    .must();
    let writer = cx.new(|cx| SetupWrite::new(fresh.clone(), plan.clone(), cx));
    writer.update(cx, |w, cx| w.begin(cx));
    cx.run_until_parked();
    let states = writer.read_with(cx, |w, _| w.states_in(lang));
    assert!(
        states[1]
            .1
            .contains("The file changed after the plan was made"),
        "{states:?}"
    );
    assert!(!other.join("desk.bench.local.toml").exists());

    // Over the text it was made from: written as shown.
    fs::write(other.join("desk.bench.toml"), ADD_BEFORE_BENCH).must();
    let fresh = cx.new(Documents::new);
    let writer = cx.new(|cx| SetupWrite::new(fresh.clone(), plan, cx));
    writer.update(cx, |w, cx| w.begin(cx));
    cx.run_until_parked();
    assert!(writer.read_with(cx, |w, _| w.saved()));
    assert_eq!(
        fs::read_to_string(other.join("desk.bench.toml")).must(),
        ADD_AFTER_BENCH
    );
    assert_eq!(
        fs::read_to_string(other.join("desk.bench.local.toml")).must(),
        ADD_AFTER_LOCAL
    );
    assert_eq!(
        fs::read_to_string(other.join("board.dut.toml")).must(),
        ADD_AFTER_DUT
    );
    scratch.finish();
}

/// The `.gitignore` line (ACC-7.40, `ux.md` 2.3): only the line `*.bench.local.toml` itself
/// counts (a CRLF file too); no file, another line that might leave the layer out, or the line
/// with a space is no such line; the check writes nothing. Catches a check that reads patterns,
/// trims spaces, or writes the line itself.
#[test]
fn the_gitignore_line_is_read_as_written() {
    let scratch = Scratch::new("uxr-w3h-gitignore");
    let root = scratch.root().to_path_buf();
    assert_eq!(gitignore_lists_local_layer(&root), Ok(false));
    assert!(!root.join(".gitignore").exists());
    for (text, listed) in [
        (".hbstudio/runs/\n*.bench.local.toml\n", true),
        (".hbstudio/runs/\r\n*.bench.local.toml\r\n", true),
        ("*.local.toml\n", false),
        ("*.bench.local.toml \n", false),
        ("# *.bench.local.toml\n", false),
    ] {
        fs::write(root.join(".gitignore"), text).must();
        assert_eq!(gitignore_lists_local_layer(&root), Ok(listed), "{text:?}");
        assert_eq!(fs::read_to_string(root.join(".gitignore")).must(), text);
    }
    scratch.finish();
}

/// The app folder's templates (ACC-7.41): each folder's manifest read for its drivers and the
/// types they implement; a folder without a manifest is no template; a broken manifest is
/// named with why; the list of a type holds only the templates that declare it. Catches a list
/// made from folder names, a broken template dropped silently, and a type matched by name.
#[test]
fn the_templates_are_read_from_their_manifests() {
    let scratch = Scratch::new("uxr-w3h-templates");
    let place = scratch.root().join("templates");
    for (folder, file, bytes) in [
        (
            "scpi_supply",
            "pack.toml",
            include_bytes!("../../../../templates/scpi_supply/pack.toml").as_slice(),
        ),
        (
            "ascii_relay",
            "pack.toml",
            include_bytes!("../../../../templates/ascii_relay/pack.toml").as_slice(),
        ),
        ("welcome", "hbstudio.toml", b"schema = 1\n".as_slice()),
        ("broken", "pack.toml", b"id = \n".as_slice()),
    ] {
        scratch.write(&["templates", folder, file], bytes);
    }
    let shelf = read_templates(&place).must();
    let packs: Vec<&str> = shelf.templates.iter().map(|t| t.pack.as_str()).collect();
    assert_eq!(packs, ["example.ascii_relay", "example.scpi_supply"]);
    assert_eq!(shelf.unreadable.len(), 1);
    assert_eq!(&*shelf.unreadable[0].0, place.join("broken").as_path());
    let supply = TypeId::parse("supply@1").must();
    let of: Vec<(String, String)> = shelf
        .of_type(&supply)
        .map(|(t, d)| (t.pack.as_str().to_owned(), d.id.as_str().to_owned()))
        .collect();
    assert_eq!(
        of,
        [(
            "example.scpi_supply".to_owned(),
            "example.scpi_supply".to_owned()
        )]
    );
    assert!(read_templates(&scratch.root().join("none")).is_err());
    scratch.finish();
}
