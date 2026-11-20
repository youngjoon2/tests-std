//! The trees `hbs_files::parse_toml` must give for the stage-2 files this crate decodes,
//! declared by hand with `TreeBuilder` over the embedded texts (annex B OD-D-16: no tree
//! fixture is written for a stage-2 file; the wave package declares the trees its tests
//! need). The builder checks every declared key and value against the text, so a tree here
//! is the file's tree or the test stops. Also the unit table that holds the demo pack's unit.

use hbs_bench::fixtures::{
    TEXT_BENCH_DESK3, TEXT_DUT_ECU_A, TEXT_DUT_ECU_B, TEXT_DUT_RIG_A, TEXT_MANIFEST_DEMO,
    TEXT_MANIFEST_RELAY8, TEXT_PROJECT_DEMO, TEXT_PROJECT_EXAMPLE, TEXT_SIM_ECU_A, TEXT_SIM_RIG_A,
};
use hbs_schema::fixtures::{TreeBuilder, TreeItem, decimal, type_name};
use hbs_schema::{Tree, UnitDecl, UnitTable};

fn text(value: &str) -> TreeItem {
    TreeItem::text(value)
}

fn texts(values: &[&str]) -> TreeItem {
    TreeItem::array(values.iter().map(|value| text(value)).collect())
}

fn integer(value: i128) -> TreeItem {
    TreeItem::integer(value)
}

/// The four keys of a rail, as `key = "value"` lines after its header.
fn rail<'a>(builder: TreeBuilder<'a>, values: [&str; 4]) -> TreeBuilder<'a> {
    ["nominal", "min", "max", "max_current"]
        .into_iter()
        .zip(values)
        .fold(builder, |builder, (key, value)| {
            builder.pair(key, text(value))
        })
}

/// `fixtures/s2/example/hbstudio.toml`.
pub fn tree_project_example() -> Tree {
    ["supply", "relay", "debugger", "console", "can"]
        .into_iter()
        .fold(
            TreeBuilder::new("hbstudio.toml", TEXT_PROJECT_EXAMPLE)
                .pair("schema", integer(1))
                .header(&["pack"])
                .pair("\"acme.relay8\"", text("=0.1.0"))
                .header(&["type"]),
            |builder, pinned| builder.pair(pinned, integer(1)),
        )
        .finish()
}

/// `fixtures/s2/example/duts/ecu_a.dut.toml`.
pub fn tree_dut_ecu_a() -> Tree {
    let check = "probe.read32 addr=0x1FFF0000 == 0xEC0A0001";
    let builder = TreeBuilder::new("ecu_a.dut.toml", TEXT_DUT_ECU_A)
        .pair("schema", integer(1))
        .pair("name", text("ecu_a"))
        .pair("features", texts(&["sleep_mode"]))
        .pair("sim", text("ecu_a.sim.toml"))
        .pair("safe_order", texts(&["ign", "main"]))
        .pair("pause_limit", text("10 min"))
        .pair("allow_unguarded", texts(&[]))
        .header(&["rail", "vbat"]);
    rail(builder, ["12 V", "6 V", "16 V", "3 A"])
        .header(&["role", "main"])
        .pair("type", text("supply"))
        .pair("needs", texts(&["protection"]))
        .pair("feeds", text("vbat"))
        .header(&["role", "ign"])
        .pair("type", text("relay"))
        .pair("switches", text("vbat"))
        .pair("safe", text("open"))
        .header(&["role", "probe"])
        .pair("type", text("debugger"))
        .pair("needs", texts(&["flash", "symbols"]))
        .pair("safe", text("leave"))
        .pair("flash_regions", texts(&["0x08000000 .. 0x080FFFFF"]))
        .header(&["role", "probe", "target"])
        .pair("cpu", text("EXAMPLE-MCU"))
        .pair("interface", text("swd"))
        .pair("speed", text("4 MHz"))
        .header(&["role", "uart"])
        .pair("type", text("console"))
        .header(&["role", "uart", "target"])
        .pair("baud", integer(115_200))
        .header(&["role", "bus"])
        .pair("type", text("can"))
        .header(&["identify"])
        .pair(
            "check",
            TreeItem::array(vec![TreeItem::text_as(&format!("'{check}'"), check)]),
        )
        .header(&["image"])
        .pair("app", text("../build/ecu_a/app.elf"))
        .header(&["var"])
        .pair("boot_banner", text("BOOT OK"))
        .pair("alive_id", TreeItem::integer_as("0x123", 0x123))
        .finish()
}

/// `fixtures/s2/example/duts/ecu_b.dut.toml`.
pub fn tree_dut_ecu_b() -> Tree {
    let builder = TreeBuilder::new("ecu_b.dut.toml", TEXT_DUT_ECU_B)
        .pair("schema", integer(1))
        .pair("name", text("ecu_b"))
        .pair("extends", text("ecu_a"))
        .header(&["rail", "vbat"]);
    rail(builder, ["24 V", "9 V", "32 V", "2 A"])
        .header(&["image"])
        .pair("app", text("../build/ecu_b/app.elf"))
        .header(&["var"])
        .pair("boot_banner", text("BOOT OK"))
        .finish()
}

/// `fixtures/s2/example/benches/desk3.bench.toml`.
pub fn tree_bench_desk3() -> Tree {
    let no_lines = || TreeItem::boolean(false);
    TreeBuilder::new("desk3.bench.toml", TEXT_BENCH_DESK3)
        .pair("schema", integer(1))
        .pair("name", text("desk3"))
        .header(&["device", "psu1"])
        .pair("driver", text("rigol.dp800"))
        .pair("address", text("tcp:192.0.2.10:5555"))
        .pair("expect", TreeItem::inline(vec![("model", text("DP832"))]))
        .header(&["device", "relay1"])
        .pair("driver", text("acme.relay8"))
        .pair("address", text("serial:usb=FFFF:0001:EXAMPLE0001"))
        .pair(
            "settings",
            TreeItem::inline(vec![
                ("baud", integer(9600)),
                ("dtr", no_lines()),
                ("rts", no_lines()),
            ]),
        )
        .header(&["device", "t32"])
        .pair("driver", text("lauterbach.trace32"))
        .pair("address", text("tcp:localhost:20000"))
        .header(&["device", "con1"])
        .pair("driver", text("std.console"))
        .pair("address", text("serial:usb=FFFF:0002:EXAMPLE0002"))
        .pair(
            "settings",
            TreeItem::inline(vec![("dtr", no_lines()), ("rts", no_lines())]),
        )
        .header(&["device", "can1"])
        .pair("driver", text("std.can"))
        .pair("address", text("serial:usb=FFFF:0003:EXAMPLE0003"))
        .header(&["wiring"])
        .pair("probe", text("t32"))
        .pair("uart", text("con1"))
        .pair("bus", text("can1"))
        .header(&["dut", "ecu_a", "wiring"])
        .pair("main", text("psu1.ch1"))
        .pair("ign", text("relay1.2"))
        .header(&["dut", "ecu_b", "wiring"])
        .pair("main", text("psu1.ch2"))
        .pair("ign", text("relay1.3"))
        .finish()
}

/// `fixtures/s2/example/.hbstudio/packs/acme.relay8/pack.toml`.
pub fn tree_manifest_relay8() -> Tree {
    TreeBuilder::new("acme.relay8/pack.toml", TEXT_MANIFEST_RELAY8)
        .pair("id", text("acme.relay8"))
        .pair("version", text("0.1.0"))
        .pair("host_api", text("^1"))
        .pair("license", text("MIT"))
        .pair("files", texts(&["pack.toml", "relay8.driver.toml"]))
        .array_header(&["driver"])
        .pair("id", text("acme.relay8"))
        .pair("implements", texts(&["relay@1"]))
        .pair("groups", texts(&["readback"]))
        .pair("transports", texts(&["serial"]))
        .pair("descriptor", text("relay8.driver.toml"))
        .finish()
}

/// One `[[rule]]` of `ecu_a.sim.toml`: its `when`, `after`, and its effects as key and value.
fn sim_rule<'a>(
    builder: TreeBuilder<'a>,
    when: &[&str],
    after: &str,
    effects: Vec<(&str, TreeItem)>,
) -> TreeBuilder<'a> {
    effects.into_iter().fold(
        builder
            .array_header(&["rule"])
            .pair("when", texts(when))
            .pair("after", text(after)),
        |builder, (key, item)| builder.pair(key, item),
    )
}

/// `emit = { role = "uart", line = "BOOT OK" }`.
fn banner() -> (&'static str, TreeItem) {
    (
        "emit",
        TreeItem::inline(vec![("role", text("uart")), ("line", text("BOOT OK"))]),
    )
}

/// `draw = { role = "main", current = "250 mA" }`.
fn draw() -> (&'static str, TreeItem) {
    (
        "draw",
        TreeItem::inline(vec![("role", text("main")), ("current", text("250 mA"))]),
    )
}

/// `put = { role = "probe", table = .., key = .., value = .. }`.
fn put(table: &str, key: &str, value: &str) -> (&'static str, TreeItem) {
    (
        "put",
        TreeItem::inline(vec![
            ("role", text("probe")),
            ("table", text(table)),
            ("key", text(key)),
            ("value", text(value)),
        ]),
    )
}

/// `emit = { role = "bus", frame = { id = .., data = '..', dlc = .. } }`.
fn frame(id: &str, data: &str, dlc: &str) -> (&'static str, TreeItem) {
    let written = format!("'{data}'");
    (
        "emit",
        TreeItem::inline(vec![
            ("role", text("bus")),
            (
                "frame",
                TreeItem::inline(vec![
                    ("id", text(id)),
                    ("data", TreeItem::text_as(&written, data)),
                    ("dlc", text(dlc)),
                ]),
            ),
        ]),
    )
}

/// `fixtures/s2/example/duts/ecu_a.sim.toml`.
pub fn tree_sim_ecu_a() -> Tree {
    let powered = ["main.output == on", "main.voltage >= 9 V"];
    let boots = |probe: &'static str| {
        [
            "main.output == on",
            "main.voltage >= 9 V",
            "ign.state == closed",
            probe,
        ]
    };
    let runs = [
        "main.output == on",
        "main.voltage >= 9 V",
        "probe.state == running",
        "probe.image == loaded",
    ];
    let builder = TreeBuilder::new("ecu_a.sim.toml", TEXT_SIM_ECU_A).pair("schema", integer(1));
    let builder = sim_rule(
        builder,
        &boots("probe.state == running"),
        "300 ms",
        vec![banner(), draw()],
    );
    let builder = sim_rule(
        builder,
        &boots("probe.state == disconnected"),
        "300 ms",
        vec![banner(), draw()],
    );
    let builder = sim_rule(
        builder,
        &[],
        "0 s",
        vec![put("memory", "0x1FFF0000", "0xEC0A0001")],
    );
    let builder = sim_rule(builder, &[], "0 s", vec![put("symbol", "boot_state", "0")]);
    let builder = sim_rule(
        builder,
        &runs,
        "400 ms",
        vec![put("memory", "0x20000000", "0xCAFE0001")],
    );
    let builder = sim_rule(
        builder,
        &runs,
        "500 ms",
        vec![put("symbol", "boot_state", "3")],
    );
    let builder = sim_rule(
        builder,
        &powered,
        "0 s",
        vec![frame("0x700", "hex\"01\"", "1")],
    );
    sim_rule(
        builder,
        &powered,
        "100 ms",
        vec![frame("0x123", "hex\"0102\"", "2")],
    )
    .finish()
}

/// `fixtures/s2/demo/hbstudio.toml`.
pub fn tree_project_demo() -> Tree {
    TreeBuilder::new("demo/hbstudio.toml", TEXT_PROJECT_DEMO)
        .pair("schema", integer(1))
        .header(&["pack"])
        .pair("demo", text("=0.1.0"))
        .header(&["type"])
        .pair("\"demo.fan\"", integer(1))
        .finish()
}

/// `fixtures/s2/demo/.hbstudio/packs/demo/pack.toml`.
pub fn tree_manifest_demo() -> Tree {
    TreeBuilder::new("demo/pack.toml", TEXT_MANIFEST_DEMO)
        .pair("id", text("demo"))
        .pair("version", text("0.1.0"))
        .pair("host_api", text("^1"))
        .pair("license", text("MIT"))
        .pair(
            "files",
            texts(&["pack.toml", "types/fan.type.toml", "commands/fan.hbt"]),
        )
        .array_header(&["type"])
        .pair("file", text("types/fan.type.toml"))
        .array_header(&["command"])
        .pair("id", text("demo.spin_up@1"))
        .pair("file", text("commands/fan.hbt"))
        .finish()
}

/// `fixtures/s2/demo/duts/rig_a.dut.toml`.
pub fn tree_dut_rig_a() -> Tree {
    let builder = TreeBuilder::new("rig_a.dut.toml", TEXT_DUT_RIG_A)
        .pair("schema", integer(1))
        .pair("name", text("rig_a"))
        .pair("sim", text("rig_a.sim.toml"))
        .pair("safe_order", texts(&["cooler", "main"]))
        .header(&["rail", "vbat"]);
    rail(builder, ["12 V", "11 V", "13 V", "2 A"])
        .header(&["limit", "fan_speed"])
        .pair("max", text("3000 rpm"))
        .header(&["role", "cooler"])
        .pair("type", text("demo.fan"))
        .header(&["role", "cooler", "limits"])
        .pair("speed", text("fan_speed"))
        .header(&["role", "main"])
        .pair("type", text("supply"))
        .pair("feeds", text("vbat"))
        .finish()
}

/// `fixtures/s2/demo/duts/rig_a.sim.toml`.
pub fn tree_sim_rig_a() -> Tree {
    TreeBuilder::new("rig_a.sim.toml", TEXT_SIM_RIG_A)
        .pair("schema", integer(1))
        .array_header(&["rule"])
        .pair(
            "when",
            texts(&["cooler.state == running", "cooler.speed >= 2800 rpm"]),
        )
        .pair("after", text("200 ms"))
        .pair(
            "emit",
            TreeItem::inline(vec![
                ("role", text("cooler")),
                (
                    "alarm",
                    TreeItem::inline(vec![("code", text("7")), ("text", text("overspeed"))]),
                ),
            ]),
        )
        .finish()
}

/// The product unit table with the demo pack's unit `rpm` (dimension `demo.rotation`, factor
/// 1), as the pack's type file declares it (`demo-pack.md`).
pub fn units_with_rpm() -> UnitTable {
    let demo = type_name("demo");
    let declared = [UnitDecl {
        symbol: "rpm".to_owned(),
        dimension: "demo.rotation".to_owned(),
        factor: decimal(1, 0),
    }];
    let (units, problems) = UnitTable::product().with_units(&[(&demo, &declared[..])]);
    assert!(problems.is_empty(), "{problems:?}");
    units
}
