//! The hand pair of an action and an event in both test formats (the CSV of `fixtures/s7/csv/`,
//! its `.hbt` under the slot rules in `fixtures/s13/slot/csv/restated/`) and the registry that
//! maps it: the pack `example` with the type `example.pulse@1` and its CSV map (`Wait`, `Send`,
//! `Receive`). The converter's tests and the CSV table of the source view use the same values
//! (package FU3-PLAN).

use hbs_catalog::{CsvCommand, CsvKind, CsvMapFile, CsvRole, CsvTarget, Registry, TypeFilePart};
use hbs_schema::fixtures::{TreeBuilder, TreeItem, digest, name};
use hbs_schema::{TypeId, UnitTable};

/// The map of the CSV key `key` to the argument `hbt`, without a unit or words.
pub fn csv_key(key: &str, hbt: &str) -> (String, CsvTarget) {
    (key.to_owned(), CsvTarget::cell(name(hbt)))
}

/// The `.hbt` of [`TEXT_CSV_ACTION_EVENT_CSV`] under the slot rules (ADR 0067): an action, a
/// wait, an action with arguments and an event in a 7 ms slot, one per step, after
/// `on fail continue`. It is `fixtures/s13/slot/csv/restated/action-event.hbt`, the frozen
/// `fixtures/s7/csv/action-event.hbt` written again (package SLOT-G, judgment J188): the
/// converter makes it of the CSV, and the CSV is made of it.
pub const TEXT_CSV_ACTION_EVENT_HBT: &str =
    include_str!("../../../../fixtures/s13/slot/csv/restated/action-event.hbt");
/// `fixtures/s7/csv/action-event.csv`: the same test as six-column rows.
pub const TEXT_CSV_ACTION_EVENT_CSV: &str =
    include_str!("../../../../fixtures/s7/csv/action-event.csv");
const PULSE_TYPE: &str = include_str!("../../../../fixtures/s7/csv/pulse.type.toml");

/// The map entry of the CSV command `Wait` (`waitTime` in milliseconds).
pub fn csv_wait_map() -> CsvCommand {
    CsvCommand {
        range: hbs_text::ByteRange { start: 0, end: 0 },
        names: vec!["Wait".into(), "WaitTime".into()],
        kind: CsvKind::Wait,
        device: None,
        member: name("wait"),
        role: CsvRole::None,
        omit: Default::default(),
        params: vec![csv_key("waitTime", "duration_ms")],
    }
}

/// A CSV map file of `entries`, read without errors.
pub fn csv_map(entries: Vec<CsvCommand>) -> CsvMapFile {
    CsvMapFile {
        declarations: Ok(entries),
        text: String::new(),
    }
}

/// The registry of the hand pair: the parts of two dimensions and the pack `example` with
/// `pulse.type.toml` and the map of `Wait`, `Send` (`input.write`) and `Receive`
/// (`input.edge`).
pub fn csv_action_event_registry() -> Registry {
    let mut tree = TreeBuilder::new("pulse", PULSE_TYPE)
        .pair("type", TreeItem::text("example.pulse@1"))
        .pair("per_channel", TreeItem::boolean(false))
        .pair("safe", TreeItem::text("none"))
        .header(&["verb", "write"])
        .pair("effect", TreeItem::text("stimulate"));
    for (param, kind, default) in [
        (
            "text",
            "text",
            TreeItem::text_as(r#"'"unset"'"#, r#""unset""#),
        ),
        ("count", "int", TreeItem::text("7")),
        ("flag", "bool", TreeItem::text("true")),
    ] {
        tree = tree
            .header(&["verb", "write", "param", param])
            .pair("type", TreeItem::text(kind))
            .pair("default", default);
    }
    let tree = tree
        .header(&["reading", "edge"])
        .pair("class", TreeItem::text("event"))
        .pair("origin", TreeItem::text("measured"))
        .header(&["reading", "edge", "field", "text"])
        .pair("type", TreeItem::text("text"))
        .header(&["twin"])
        .finish();
    // The type of the pair is `example.pulse`: it comes in a pack of the name space `example`
    // (GEN-R-15: a type id is of its pack's name space).
    let mut parts = hbs_catalog::fixtures::parts_two_dimensions();
    let mut example = parts.packs[0].clone();
    example.folder = "example".into();
    if let Some(manifest) = example.manifest.as_mut() {
        manifest.id = hbs_schema::TypeName::new("example")
            .unwrap_or_else(|| panic!("the pack id of the hand pair"));
    }
    example.types = vec![TypeFilePart {
        file: "pulse.type.toml".into(),
        digest: digest('f'),
        tree,
        text: PULSE_TYPE.into(),
    }];
    let mapped =
        |alias: &str, kind, member: &str, args: &[(&str, &str)], omit: &[&str]| CsvCommand {
            range: hbs_text::ByteRange { start: 0, end: 0 },
            names: vec![alias.into()],
            kind,
            device: TypeId::parse("example.pulse@1"),
            member: name(member),
            role: CsvRole::Fixed(name("input")),
            params: args.iter().map(|(cell, hbt)| csv_key(cell, hbt)).collect(),
            omit: omit.iter().map(|s| (*s).to_owned()).collect(),
        };
    if let Some(manifest) = example.manifest.as_mut() {
        manifest.csv_map = Some(csv_map(vec![
            csv_wait_map(),
            mapped(
                "Send",
                CsvKind::Action,
                "write",
                &[("text", "text"), ("count", "count"), ("flag", "flag")],
                &["text", "count", "flag"],
            ),
            mapped(
                "Receive",
                CsvKind::Event,
                "edge",
                &[("text", "expected")],
                &[],
            ),
        ]));
    }
    parts.packs.push(example);
    Registry::build(parts, UnitTable::product())
}
