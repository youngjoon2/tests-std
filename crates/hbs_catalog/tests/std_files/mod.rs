//! The staged std pack of contract 24 (`fixtures/s2/packs/std/`, `hbs_catalog.md` 17): the
//! byte properties of the seven files, the manifest's lists, the stage-1 lines the supply file
//! keeps, the table structure of every type file against the hand-made type of the fixtures
//! with every value of the twin (start values, expressions, reading values, ratings, rule
//! conditions), and the digest file `fixtures/s2/digests/std.txt` against the digest fixtures.
//! The structure check ([`check_type_file`]) also serves the demo pack's type file
//! (`demo_pack`).
//!
//! The structure is read from the header lines and the `key = value` lines of each table, as
//! written; this is not a TOML reader and the decoder is not called. The fixture's twin values
//! are written out in the spelling of `hbs_catalog.md` 16.6 and compared as text; a condition
//! is read from the file with the condition grammar and compared with the fixture's. The
//! digests themselves are compared with the file bytes by `hbs_files` (`tests/std_pack_files`),
//! which computes SHA-256.

use hbs_catalog::fixtures::{
    TEXT_DIGESTS_STD, TEXT_STD_CAN, TEXT_STD_CONSOLE, TEXT_STD_DEBUGGER, TEXT_STD_MANIFEST,
    TEXT_STD_RAW, TEXT_STD_RELAY, TEXT_STD_SUPPLY, TEXT_SUPPLY_V1, digest_std_can,
    digest_std_console, digest_std_debugger, digest_std_manifest, digest_std_raw, digest_std_relay,
    digest_std_supply, std_can_v1, std_console_v1, std_debugger_v1, std_raw_v1, std_relay_v1,
    std_supply_v1,
};
use hbs_catalog::{
    DeviceType, EffectDecl, Param, Reading, ReadingClass, ReadingField, SafeDecl, Timing, Twin,
    TwinEmit, TwinExpr, TwinVar,
};
use hbs_schema::{Digest, Dimension, Name, Value, ValueType};
use hbs_script::Condition;

use crate::support::lines;

/// The seven files: path from the root of the repository, text, byte length, line count,
/// digest fixture. Lengths and counts were counted with `wc -lc` after the files were written.
fn files() -> [(&'static str, &'static str, usize, usize, Digest); 7] {
    [
        (
            "fixtures/s2/packs/std/pack.toml",
            TEXT_STD_MANIFEST,
            530,
            31,
            digest_std_manifest(),
        ),
        (
            "fixtures/s2/packs/std/types/supply.type.toml",
            TEXT_STD_SUPPLY,
            3217,
            143,
            digest_std_supply(),
        ),
        (
            "fixtures/s2/packs/std/types/relay.type.toml",
            TEXT_STD_RELAY,
            1125,
            55,
            digest_std_relay(),
        ),
        (
            "fixtures/s2/packs/std/types/debugger.type.toml",
            TEXT_STD_DEBUGGER,
            4546,
            235,
            digest_std_debugger(),
        ),
        (
            "fixtures/s2/packs/std/types/console.type.toml",
            TEXT_STD_CONSOLE,
            1326,
            72,
            digest_std_console(),
        ),
        (
            "fixtures/s2/packs/std/types/can.type.toml",
            TEXT_STD_CAN,
            958,
            55,
            digest_std_can(),
        ),
        (
            "fixtures/s2/packs/std/types/raw.type.toml",
            TEXT_STD_RAW,
            250,
            16,
            digest_std_raw(),
        ),
    ]
}

/// The six type files with the type the fixtures give for each.
fn typed() -> [(&'static str, DeviceType); 6] {
    [
        (TEXT_STD_SUPPLY, std_supply_v1()),
        (TEXT_STD_RELAY, std_relay_v1()),
        (TEXT_STD_DEBUGGER, std_debugger_v1()),
        (TEXT_STD_CONSOLE, std_console_v1()),
        (TEXT_STD_CAN, std_can_v1()),
        (TEXT_STD_RAW, std_raw_v1()),
    ]
}

#[test]
fn every_file_is_ascii_lf_text_without_byte_order_mark_with_one_final_line_feed() {
    for (path, text, length, count, _) in files() {
        assert!(text.is_ascii(), "{path}");
        assert!(!text.contains('\r'), "{path}");
        assert!(!text.contains('\t'), "{path}");
        assert!(!text.contains('#'), "{path}: a comment");
        assert!(text.ends_with('\n') && !text.ends_with("\n\n"), "{path}");
        assert_eq!(text.len(), length, "{path}");
        assert_eq!(lines(text).len(), count, "{path}");
        for (line, number) in lines(text).into_iter().zip(1..) {
            assert!(!line.ends_with(' '), "{path} line {number}: trailing space");
            if !path.ends_with("pack.toml") {
                assert!(!line.starts_with(' '), "{path} line {number}: indentation");
            }
        }
    }
}

/// `std.txt`: the version line, then one line per file in the order of [`files`]:
/// `sha256:<64 hex>`, two spaces, the path from the root of the repository.
#[test]
fn the_digest_file_lists_the_seven_files_with_the_digests_of_the_fixtures() {
    assert!(TEXT_DIGESTS_STD.ends_with('\n') && !TEXT_DIGESTS_STD.contains('\r'));
    let listed = lines(TEXT_DIGESTS_STD);
    assert_eq!(listed[0], "hbs-digests 1");
    assert_eq!(listed.len(), 8);
    for (line, (path, _, _, _, digest)) in listed[1..].iter().zip(files()) {
        let (written, written_path) = line
            .split_once("  ")
            .unwrap_or_else(|| panic!("no two spaces in `{line}`"));
        assert_eq!(written_path, path);
        assert_eq!(Digest::new(written), Some(digest), "{path}");
    }
}

/// The manifest: `id = "std"`, a version, the host range, a license, `files` with itself and
/// the six type files, and one `[[type]]` per type file in the same order. No driver, no
/// command, no unit.
#[test]
fn the_manifest_lists_itself_and_the_six_type_files() {
    let manifest = lines(TEXT_STD_MANIFEST);
    assert_eq!(
        &manifest[..5],
        [
            "id = \"std\"",
            "version = \"0.2.0\"",
            "host_api = \"^1\"",
            "license = \"LicenseRef-hbstudio\"",
            "files = [",
        ]
    );
    let type_files = [
        "types/supply.type.toml",
        "types/relay.type.toml",
        "types/debugger.type.toml",
        "types/console.type.toml",
        "types/can.type.toml",
        "types/raw.type.toml",
    ];
    let mut listed = vec!["    \"pack.toml\",".to_owned()];
    listed.extend(type_files.iter().map(|file| format!("    \"{file}\",")));
    let listed: Vec<&str> = listed.iter().map(String::as_str).collect();
    assert_eq!(manifest[5..12], listed[..]);
    assert_eq!(manifest[12], "]");
    let entries: Vec<&str> = manifest
        .iter()
        .filter_map(|line| line.strip_prefix("file = \""))
        .map(|rest| rest.trim_end_matches('"'))
        .collect();
    assert_eq!(entries, type_files);
    assert_eq!(
        manifest.iter().filter(|line| **line == "[[type]]").count(),
        6
    );
    for absent in ["[[driver]]", "[[command]]", "[[unit]]", "run", "descriptor"] {
        assert!(!TEXT_STD_MANIFEST.contains(absent), "{absent}");
    }
    // Each listed type file declares the type of its name, major 1.
    for ((text, kind), file) in typed().into_iter().zip(type_files) {
        let declared = format!("type = \"{}@1\"", kind.id.name.as_str());
        assert_eq!(lines(text)[0], declared, "{file}");
        assert!(file.ends_with(&format!("{}.type.toml", kind.id.name.as_str())));
        assert_eq!(kind.id.major, 1);
    }
}

/// Annex B D-3.3: the supply file keeps every stage-1 line, in order. One line is the
/// exception: the twin's `state` is an inline table, which TOML cannot extend later, so the
/// stage-2 line is the stage-1 line with the new variables appended.
#[test]
fn the_supply_file_keeps_the_stage_one_lines_in_their_order() {
    let stage_one = lines(TEXT_SUPPLY_V1);
    let stage_two = lines(TEXT_STD_SUPPLY);
    let mut at = 0;
    let mut missing = Vec::new();
    for line in &stage_one {
        match stage_two[at..]
            .iter()
            .position(|candidate| candidate == line)
        {
            Some(found) => at += found + 1,
            None => missing.push(*line),
        }
    }
    let state = "state = { voltage = \"0 V\", limit = \"0 A\", output = \"off\" }";
    assert_eq!(missing, [state]);
    let widened = stage_two
        .iter()
        .find(|line| line.starts_with("state = "))
        .unwrap_or_else(|| panic!("no state line"));
    assert!(
        widened.starts_with("state = { voltage = \"0 V\", limit = \"0 A\", output = \"off\", ")
    );
}

/// One table of a type file as written: its header path and its `key = value` lines.
struct Table<'t> {
    path: Vec<&'t str>,
    pairs: Vec<(&'t str, &'t str)>,
}

impl<'t> Table<'t> {
    fn get(&self, key: &str) -> Option<&'t str> {
        self.pairs
            .iter()
            .find(|(written, _)| *written == key)
            .map(|(_, value)| *value)
    }
}

/// The root pairs, then each table: `[a.b]` opens a table with the path `a`, `b`; `[[a.b]]`
/// opens one with the path `a`, `b`, `[]`.
fn tables(text: &str) -> Vec<Table<'_>> {
    let mut found = vec![Table {
        path: Vec::new(),
        pairs: Vec::new(),
    }];
    for line in lines(text) {
        if let Some(inner) = line
            .strip_prefix("[[")
            .and_then(|rest| rest.strip_suffix("]]"))
        {
            let mut path: Vec<&str> = inner.split('.').collect();
            path.push("[]");
            found.push(Table {
                path,
                pairs: Vec::new(),
            });
        } else if let Some(inner) = line
            .strip_prefix('[')
            .and_then(|rest| rest.strip_suffix(']'))
        {
            found.push(Table {
                path: inner.split('.').collect(),
                pairs: Vec::new(),
            });
        } else if let Some((key, value)) = line.split_once(" = ")
            && let Some(table) = found.last_mut()
        {
            table.pairs.push((key, value));
        }
    }
    found
}

fn quoted(text: &str) -> String {
    format!("\"{text}\"")
}

/// The type word a parameter or field of this type is written with (`hbs_catalog.md` 16.4).
fn type_word(value_type: &ValueType) -> String {
    match value_type {
        ValueType::Quantity(Dimension::Voltage) => "voltage".to_owned(),
        ValueType::Quantity(Dimension::Current) => "current".to_owned(),
        ValueType::Quantity(Dimension::Duration) => "duration".to_owned(),
        ValueType::Quantity(Dimension::Pack(qualified)) => qualified.as_str().to_owned(),
        ValueType::Int => "int".to_owned(),
        ValueType::Bool => "bool".to_owned(),
        ValueType::Text => "text".to_owned(),
        ValueType::Bytes => "bytes".to_owned(),
        ValueType::Address => "address".to_owned(),
        ValueType::Image => "image".to_owned(),
        ValueType::Unit => "unit".to_owned(),
        ValueType::Enum(words) => {
            let words: Vec<&str> = words.iter().map(|word| word.as_str()).collect();
            format!("({})", words.join("|"))
        }
        other => panic!("no type file of the fixtures writes {other:?}"),
    }
}

/// A list of names as the files write it: `["a", "b"]`.
fn list(names: &[&str]) -> String {
    let quoted: Vec<String> = names.iter().map(|name| quoted(name)).collect();
    format!("[{}]", quoted.join(", "))
}

/// The path of a member's table: `verb.<v>` or `group.<g>.verb.<v>`.
fn member_path<'a>(group: Option<&'a str>, kind: &'a str, name: &'a str) -> Vec<&'a str> {
    match group {
        None => vec![kind, name],
        Some(group) => vec!["group", group, kind, name],
    }
}

fn table_at<'t, 'a>(tables: &'a [Table<'t>], path: &[&str]) -> &'a Table<'t> {
    tables
        .iter()
        .find(|table| table.path == path)
        .unwrap_or_else(|| panic!("no table {path:?}"))
}

/// The names of the tables directly below `prefix`, in file order.
fn below<'t>(tables: &[Table<'t>], prefix: &[&str]) -> Vec<&'t str> {
    let mut names: Vec<&str> = Vec::new();
    for table in tables {
        if table.path.len() > prefix.len()
            && table.path[..prefix.len()] == *prefix
            && !names.contains(&table.path[prefix.len()])
        {
            names.push(table.path[prefix.len()]);
        }
    }
    names
}

fn check_param(tables: &[Table<'_>], member: &[&str], param: &Param, label: &str) {
    let mut path = member.to_vec();
    path.extend(["param", param.name.as_str()]);
    let table = table_at(tables, &path);
    assert_eq!(
        table.get("type"),
        Some(quoted(&type_word(&param.value_type)).as_str()),
        "{label}"
    );
    assert_eq!(
        table.get("limit").map(str::to_owned),
        param.limit.as_ref().map(|limit| quoted(limit.as_str())),
        "{label}"
    );
    assert_eq!(
        table.get("filter").map(str::to_owned),
        param.filter.as_ref().map(|field| quoted(field.as_str())),
        "{label}"
    );
    let default = param.default.as_ref().map(|value| match value {
        Value::Int(number) => quoted(&format!("0x{number:X}")),
        Value::Bool(truth) => quoted(&truth.to_string()),
        other => panic!("{label}: no std file writes the default {other:?}"),
    });
    assert_eq!(table.get("default").map(str::to_owned), default, "{label}");
    assert!(!param.primary && param.range.is_none() && param.help.is_none());
}

fn check_field(table: &Table<'_>, field: &ReadingField, label: &str) {
    match &field.value_type {
        ValueType::Quantity(_) => {
            let symbol = field.unit.as_ref().map(|unit| quoted(&unit.symbol));
            assert_eq!(table.get("unit").map(str::to_owned), symbol, "{label}");
        }
        ValueType::Enum(words) => {
            let words: Vec<&str> = words.iter().map(|word| word.as_str()).collect();
            assert_eq!(table.get("values"), Some(list(&words).as_str()), "{label}");
        }
        other => assert_eq!(
            table.get("type"),
            Some(quoted(&type_word(other)).as_str()),
            "{label}"
        ),
    }
    let not_known: Vec<&str> = field.not_known.iter().map(|word| word.as_str()).collect();
    assert_eq!(
        table.get("not_known").map(str::to_owned),
        (!not_known.is_empty()).then(|| list(&not_known)),
        "{label}"
    );
    assert_eq!(
        table.get("limit").map(str::to_owned),
        field.limit.as_ref().map(|limit| quoted(limit.as_str())),
        "{label}"
    );
}

fn check_reading(tables: &[Table<'_>], reading: &Reading) {
    let label = reading.name.as_str();
    let group = reading.group.as_ref().map(|group| group.as_str());
    let path = member_path(group, "reading", label);
    let table = table_at(tables, &path);
    let class = match reading.class {
        ReadingClass::Level => "\"level\"",
        ReadingClass::Event => "\"event\"",
    };
    assert_eq!(table.get("class"), Some(class), "{label}");
    assert_eq!(
        table.get("origin"),
        Some(quoted(reading.origin.as_str()).as_str()),
        "{label}"
    );
    let period = reading.poll_period.map(|period| {
        assert_eq!(period.0, 100_000_000, "{label}");
        "\"100 ms\""
    });
    assert_eq!(table.get("poll_period"), period, "{label}");
    for (key, value) in [("title", &reading.title), ("help", &reading.help)] {
        assert_eq!(
            table.get(key).map(str::to_owned),
            value.as_ref().map(|written| quoted(written)),
            "{label}: {key}"
        );
    }
    assert_eq!(
        table.get("default_field").map(str::to_owned),
        reading
            .default_field
            .as_ref()
            .map(|field| quoted(field.as_str())),
        "{label}"
    );
    let derived = reading.derived.as_ref().map(|derived| {
        (
            quoted(derived.from.as_str()),
            quoted(derived.extract.as_str()),
        )
    });
    assert_eq!(
        table.get("from").map(str::to_owned),
        derived.as_ref().map(|(from, _)| from.clone()),
        "{label}"
    );
    assert_eq!(
        table.get("extract").map(str::to_owned),
        derived.map(|(_, extract)| extract),
        "{label}"
    );
    let params: Vec<&str> = reading.params.iter().map(|p| p.name.as_str()).collect();
    let mut param_prefix = path.clone();
    param_prefix.push("param");
    assert_eq!(below(tables, &param_prefix), params, "{label}");
    for param in &reading.params {
        check_param(tables, &path, param, label);
    }
    let mut field_prefix = path.clone();
    field_prefix.push("field");
    let written_fields = below(tables, &field_prefix);
    if written_fields.is_empty() {
        // Single-valued: one field with the reading's own name, read from this table; or
        // derived: no field.
        match reading.derived {
            Some(_) => assert!(reading.fields.is_empty(), "{label}"),
            None => {
                assert_eq!(reading.fields.len(), 1, "{label}");
                assert_eq!(reading.fields[0].name, reading.name, "{label}");
                check_field(table, &reading.fields[0], label);
            }
        }
    } else {
        let fields: Vec<&str> = reading.fields.iter().map(|f| f.name.as_str()).collect();
        assert_eq!(written_fields, fields, "{label}");
        for field in &reading.fields {
            let mut field_path = field_prefix.clone();
            field_path.push(field.name.as_str());
            check_field(table_at(tables, &field_path), field, label);
        }
    }
}

fn effect_text(effect: EffectDecl) -> String {
    match effect {
        EffectDecl::Always(effect) => quoted(effect.as_str()),
        EffectDecl::BySafeSide {
            toward_safe,
            otherwise,
        } => format!(
            "{{ toward_safe = {}, otherwise = {} }}",
            quoted(toward_safe.as_str()),
            quoted(otherwise.as_str())
        ),
    }
}

/// The text a twin literal is written with in the files (`hbs_catalog.md` 16.6): a quantity
/// in its spaced canonical form (`0 V`, `5000 rpm`), a word as itself.
fn literal_text(value: &Value, label: &str) -> String {
    match value {
        Value::Quantity(quantity) => quantity.to_string(),
        Value::Word(word) => word.as_str().to_owned(),
        other => panic!("{label}: no type file of the fixtures writes the twin literal {other:?}"),
    }
}

/// The text a twin expression is written with (`hbs_catalog.md` 16.6): `{p}`, a bare name,
/// a literal, `<table>[<key>]`, `<value> & <mask>`.
fn expr_text(expr: &TwinExpr, label: &str) -> String {
    match expr {
        TwinExpr::Param(param) => format!("{{{}}}", param.as_str()),
        TwinExpr::Var(var) => var.as_str().to_owned(),
        TwinExpr::Literal(value) => literal_text(value, label),
        TwinExpr::Lookup { table, key } => {
            format!("{}[{}]", table.as_str(), expr_text(key, label))
        }
        TwinExpr::Masked { value, mask } => {
            format!("{} & {}", expr_text(value, label), expr_text(mask, label))
        }
        other => panic!("{label}: no type file of the fixtures writes {other:?}"),
    }
}

/// An inline table as the files write it: `{ a = <value>, b = <value> }`, `{}` when empty.
fn inline(members: &[(String, String)]) -> String {
    if members.is_empty() {
        return "{}".to_owned();
    }
    let members: Vec<String> = members
        .iter()
        .map(|(key, value)| format!("{key} = {value}"))
        .collect();
    format!("{{ {} }}", members.join(", "))
}

/// `{ variable = "<expression>", … }`.
fn assignments(set: &[(Name, TwinExpr)], label: &str) -> String {
    let members: Vec<(String, String)> = set
        .iter()
        .map(|(target, expr)| (target.as_str().to_owned(), quoted(&expr_text(expr, label))))
        .collect();
    inline(&members)
}

/// `{ <event> = { <field> = "<expression>", … }, … }`.
fn emits(emit: &[TwinEmit], label: &str) -> String {
    let members: Vec<(String, String)> = emit
        .iter()
        .map(|event| {
            (
                event.reading.as_str().to_owned(),
                assignments(&event.fields, label),
            )
        })
        .collect();
    inline(&members)
}

/// `{ name = "<literal>", … }`: the state variables or the inputs with their start values.
fn start_values(vars: &[TwinVar], label: &str) -> String {
    let members: Vec<(String, String)> = vars
        .iter()
        .map(|var| {
            (
                var.name.as_str().to_owned(),
                quoted(&literal_text(&var.initial, label)),
            )
        })
        .collect();
    inline(&members)
}

/// The strings of a string array as written: `["a", "b"]`.
fn strings(written: &str) -> Vec<&str> {
    let inner = written
        .strip_prefix("[\"")
        .and_then(|rest| rest.strip_suffix("\"]"))
        .unwrap_or_else(|| panic!("`{written}` is no array of strings"));
    inner.split("\", \"").collect()
}

/// The conditions of a `when` array: each written condition reads, with the condition grammar,
/// to the fixture's condition (the fixtures build each condition over its own text).
fn check_when(written: Option<&str>, when: &[Condition], label: &str) {
    let texts = written.map(strings).unwrap_or_default();
    assert_eq!(texts.len(), when.len(), "{label}: when");
    for (text, condition) in texts.iter().zip(when) {
        assert_eq!(
            hbs_script::parse_condition(text).as_ref(),
            Ok(condition),
            "{label}: when `{text}`"
        );
    }
}

/// The twin of a type file against the fixture's (`hbs_catalog.md` 16.5, 16.6): the entries,
/// tables, ratings, rules, groups and streams by name and order, and every value as written:
/// the start values of the state and the inputs, each expression of `set`, `put`, `emit` and
/// `later`, the values, conditions and `otherwise` of each reading, the bounds of each rating
/// and the conditions and effects of each rule.
fn check_twin(tables: &[Table<'_>], twin: &Twin, kind: &DeviceType, label: &str) {
    let verbs: Vec<&str> = twin.verbs.iter().map(|entry| entry.verb.as_str()).collect();
    assert_eq!(below(tables, &["twin", "verb"]), verbs, "{label}");
    let readings: Vec<&str> = twin.readings.iter().map(|r| r.reading.as_str()).collect();
    assert_eq!(below(tables, &["twin", "reading"]), readings, "{label}");
    let tables_declared: Vec<&str> = twin.tables.iter().map(|t| t.name.as_str()).collect();
    assert_eq!(
        below(tables, &["twin", "table"]),
        tables_declared,
        "{label}"
    );
    for table in &twin.tables {
        let written = table_at(tables, &["twin", "table", table.name.as_str()]);
        assert_eq!(
            written.get("key"),
            Some(quoted(&type_word(&table.key)).as_str())
        );
        assert_eq!(
            written.get("value"),
            Some(quoted(&type_word(&table.value)).as_str())
        );
    }
    let ratings: Vec<&str> = twin.rating.iter().map(|r| r.kind.as_str()).collect();
    assert_eq!(below(tables, &["twin", "rating"]), ratings, "{label}");
    for rating in &twin.rating {
        let rating_label = format!("{label}: rating {}", rating.kind.as_str());
        let written = table_at(tables, &["twin", "rating", rating.kind.as_str()]);
        assert_eq!(
            written.get("max").map(str::to_owned),
            Some(quoted(&rating.max.to_string())),
            "{rating_label}"
        );
        assert_eq!(
            written.get("min").map(str::to_owned),
            rating.min.as_ref().map(|min| quoted(&min.to_string())),
            "{rating_label}"
        );
        assert_eq!(
            written.pairs.len(),
            1 + usize::from(rating.min.is_some()),
            "{rating_label}"
        );
    }
    let rules: Vec<&Table<'_>> = tables
        .iter()
        .filter(|table| table.path == ["twin", "rule", "[]"])
        .collect();
    assert_eq!(rules.len(), twin.rules.len(), "{label}");
    for (written, rule) in rules.into_iter().zip(&twin.rules) {
        let rule_label = format!("{label}: rule");
        check_when(written.get("when"), &rule.when, &rule_label);
        assert_eq!(
            written.get("set").map(str::to_owned),
            (!rule.set.is_empty()).then(|| assignments(&rule.set, &rule_label)),
            "{rule_label}"
        );
        assert_eq!(
            written.get("emit").map(str::to_owned),
            (!rule.emit.is_empty()).then(|| emits(&rule.emit, &rule_label)),
            "{rule_label}"
        );
    }
    let root = table_at(tables, &["twin"]);
    let declared = |key: &str, names: &[Name]| {
        let names: Vec<&str> = names.iter().map(|name| name.as_str()).collect();
        assert_eq!(
            root.get(key).map(str::to_owned),
            (!names.is_empty()).then(|| list(&names)),
            "{label}: twin {key}"
        );
    };
    declared("groups", &twin.groups);
    declared("streams", &twin.streams);
    assert_eq!(
        root.get("state").map(str::to_owned),
        Some(start_values(&twin.state, label)),
        "{label}: twin state"
    );
    assert_eq!(
        root.get("input").map(str::to_owned),
        (!twin.inputs.is_empty()).then(|| start_values(&twin.inputs, label)),
        "{label}: twin input"
    );
    for entry in &twin.verbs {
        let entry_label = format!("{label}: twin verb {}", entry.verb.as_str());
        let written = table_at(tables, &["twin", "verb", entry.verb.as_str()]);
        assert_eq!(
            written.get("set").map(str::to_owned),
            Some(assignments(&entry.set, &entry_label)),
            "{entry_label}"
        );
        let puts: Vec<String> = entry
            .put
            .iter()
            .map(|put| {
                inline(&[
                    ("table".to_owned(), quoted(put.table.as_str())),
                    ("key".to_owned(), quoted(&expr_text(&put.key, &entry_label))),
                    (
                        "value".to_owned(),
                        quoted(&expr_text(&put.value, &entry_label)),
                    ),
                ])
            })
            .collect();
        assert_eq!(
            written.get("put").map(str::to_owned),
            (!puts.is_empty()).then(|| format!("[{}]", puts.join(", "))),
            "{entry_label}"
        );
        assert_eq!(
            written.get("emit").map(str::to_owned),
            (!entry.emit.is_empty()).then(|| emits(&entry.emit, &entry_label)),
            "{entry_label}"
        );
        let laters: Vec<String> = entry
            .later
            .iter()
            .map(|later| {
                let mut members = vec![
                    (
                        "after".to_owned(),
                        quoted(&expr_text(&later.after, &entry_label)),
                    ),
                    ("set".to_owned(), assignments(&later.set, &entry_label)),
                ];
                if !later.emit.is_empty() {
                    members.push(("emit".to_owned(), emits(&later.emit, &entry_label)));
                }
                inline(&members)
            })
            .collect();
        assert_eq!(
            written.get("later").map(str::to_owned),
            (!laters.is_empty()).then(|| format!("[{}]", laters.join(", "))),
            "{entry_label}"
        );
    }
    for entry in &twin.readings {
        let entry_label = format!("{label}: twin reading {}", entry.reading.as_str());
        let written = table_at(tables, &["twin", "reading", entry.reading.as_str()]);
        check_when(written.get("when"), &entry.when, &entry_label);
        assert_eq!(
            written.get("otherwise").map(str::to_owned),
            entry
                .otherwise
                .as_ref()
                .map(|value| quoted(&literal_text(value, &entry_label))),
            "{entry_label}"
        );
        // A reading of one field named as the reading writes `value`; any other writes
        // `fields` (4.2).
        let single = kind.reading(&entry.reading).is_some_and(|reading| {
            reading.fields.len() == 1 && reading.fields[0].name == reading.name
        });
        match entry.values.as_slice() {
            [(field, expr)] if single && *field == entry.reading => {
                assert_eq!(
                    written.get("value").map(str::to_owned),
                    Some(quoted(&expr_text(expr, &entry_label))),
                    "{entry_label}"
                );
                assert_eq!(written.get("fields"), None, "{entry_label}");
            }
            values => {
                assert_eq!(
                    written.get("fields").map(str::to_owned),
                    Some(assignments(values, &entry_label)),
                    "{entry_label}"
                );
                assert_eq!(written.get("value"), None, "{entry_label}");
            }
        }
    }
}

/// Every table of each type file is a member, parameter, field, safe position or twin entry of
/// the hand-made type, in the same order, and the keys that the type holds as words (effect,
/// class, origin, type words, limits, the confirming reading, the pair, the timing) are
/// written as the type holds them.
#[test]
fn every_type_file_has_the_structure_of_its_fixture() {
    for (text, kind) in typed() {
        check_type_file(text, &kind);
    }
}

/// The structure of one type file against its hand-made type: the check of
/// [`every_type_file_has_the_structure_of_its_fixture`], also for the demo pack's type file
/// (`demo_pack`). The title and help texts and the declared units are compared with the file
/// as written; the std files hold none.
pub(crate) fn check_type_file(text: &str, kind: &DeviceType) {
    let label = kind.id.name.as_str().to_owned();
    let tables = tables(text);
    let root = &tables[0];
    for (key, value) in [("title", &kind.title), ("help", &kind.help)] {
        assert_eq!(
            root.get(key).map(str::to_owned),
            value.as_ref().map(|written| quoted(written)),
            "{label}: {key}"
        );
    }
    let symbols: Vec<&str> = kind.units.iter().map(|unit| unit.symbol.as_str()).collect();
    assert_eq!(below(&tables, &["unit"]), symbols, "{label}: units");
    for unit in &kind.units {
        let written = table_at(&tables, &["unit", unit.symbol.as_str()]);
        assert_eq!(
            written.get("dimension"),
            Some(quoted(&unit.dimension).as_str()),
            "{label}"
        );
        assert_eq!(
            written.get("factor"),
            Some(quoted(&unit.factor.to_string()).as_str()),
            "{label}"
        );
    }
    assert_eq!(
        root.get("per_channel"),
        Some(if kind.per_channel { "true" } else { "false" }),
        "{label}"
    );
    assert_eq!(
        root.get("limit_kinds").map(str::to_owned),
        (!kind.limit_kinds.is_empty()).then(|| {
            let kinds: Vec<&str> = kind.limit_kinds.iter().map(|k| k.as_str()).collect();
            list(&kinds)
        }),
        "{label}"
    );
    // The safe declaration.
    match &kind.safe {
        SafeDecl::Fixed(state) => {
            let expected = format!(
                "{{ verb = {}, confirm = {} }}",
                quoted(state.verb.as_str()),
                quoted(&confirm_text(text, &state.confirm))
            );
            assert_eq!(root.get("safe"), Some(expected.as_str()), "{label}");
        }
        SafeDecl::None => assert_eq!(root.get("safe"), Some("\"none\""), "{label}"),
        SafeDecl::ByRole { positions, default } => {
            let words: Vec<&str> = positions.iter().map(|p| p.word.as_str()).collect();
            assert_eq!(below(&tables, &["safe", "position"]), words, "{label}");
            let safe_table = tables.iter().find(|table| table.path == ["safe"]);
            assert_eq!(
                safe_table
                    .and_then(|table| table.get("default"))
                    .map(str::to_owned),
                default.as_ref().map(|word| quoted(word.as_str())),
                "{label}"
            );
            for position in positions {
                let written = table_at(&tables, &["safe", "position", position.word.as_str()]);
                match &position.reach {
                    None => assert!(written.pairs.is_empty(), "{label}"),
                    Some(state) => {
                        assert_eq!(
                            written.get("verb"),
                            Some(quoted(state.verb.as_str()).as_str())
                        );
                        assert_eq!(
                            written.get("confirm"),
                            Some(quoted(&confirm_text(text, &state.confirm)).as_str())
                        );
                    }
                }
            }
        }
    }
    // Groups and members.
    let groups: Vec<&str> = kind.groups.iter().map(|g| g.as_str()).collect();
    assert_eq!(below(&tables, &["group"]), groups, "{label}");
    for (member, names) in [
        (
            "verb",
            kind.verbs
                .iter()
                .map(|v| (&v.group, &v.name))
                .collect::<Vec<_>>(),
        ),
        (
            "reading",
            kind.readings.iter().map(|r| (&r.group, &r.name)).collect(),
        ),
        (
            "stream",
            kind.streams.iter().map(|s| (&s.group, &s.name)).collect(),
        ),
    ] {
        let base: Vec<&str> = names
            .iter()
            .filter(|(group, _)| group.is_none())
            .map(|(_, name)| name.as_str())
            .collect();
        assert_eq!(below(&tables, &[member]), base, "{label}: {member}");
        for group in &groups {
            let in_group: Vec<&str> = names
                .iter()
                .filter(|(of, _)| of.as_ref().map(|g| g.as_str()) == Some(*group))
                .map(|(_, name)| name.as_str())
                .collect();
            assert_eq!(
                below(&tables, &["group", group, member]),
                in_group,
                "{label}: {member} of {group}"
            );
        }
    }
    for verb in &kind.verbs {
        let verb_label = format!("{label}.{}", verb.name.as_str());
        let group = verb.group.as_ref().map(|g| g.as_str());
        let path = member_path(group, "verb", verb.name.as_str());
        let table = table_at(&tables, &path);
        assert_eq!(
            table.get("effect"),
            Some(effect_text(verb.effect).as_str()),
            "{verb_label}"
        );
        let fresh: Vec<&str> = verb.requires_fresh.iter().map(|r| r.as_str()).collect();
        assert_eq!(
            table.get("requires_fresh").map(str::to_owned),
            (!fresh.is_empty()).then(|| list(&fresh)),
            "{verb_label}"
        );
        for (key, value) in [("confirmed_by", &verb.confirmed_by), ("pair", &verb.pair)] {
            assert_eq!(
                table.get(key).map(str::to_owned),
                value.as_ref().map(|name| quoted(name.as_str())),
                "{verb_label}: {key}"
            );
        }
        let (timing, timed_by) = match &verb.timing {
            None => (None, None),
            Some(Timing::Immediate) => (Some("immediate"), None),
            Some(Timing::Blocks { by }) => (Some("blocks"), Some(by)),
            Some(Timing::DeviceTimed { by }) => (Some("device_timed"), by.as_ref()),
            Some(Timing::Uninterruptible) => (Some("uninterruptible"), None),
        };
        assert_eq!(
            table.get("timing").map(str::to_owned),
            timing.map(quoted),
            "{verb_label}"
        );
        assert_eq!(
            table.get("timed_by").map(str::to_owned),
            timed_by.map(|by| quoted(by.as_str())),
            "{verb_label}"
        );
        assert!(verb.typical.is_none() && table.get("typical").is_none());
        for (key, value) in [("title", &verb.title), ("help", &verb.help)] {
            assert_eq!(
                table.get(key).map(str::to_owned),
                value.as_ref().map(|written| quoted(written)),
                "{verb_label}: {key}"
            );
        }
        let params: Vec<&str> = verb.params.iter().map(|p| p.name.as_str()).collect();
        let mut prefix = path.clone();
        prefix.push("param");
        assert_eq!(below(&tables, &prefix), params, "{verb_label}");
        for param in &verb.params {
            check_param(&tables, &path, param, &verb_label);
        }
        let outputs: Vec<&str> = verb.outputs.iter().map(|o| o.name.as_str()).collect();
        let mut prefix = path.clone();
        prefix.push("output");
        assert_eq!(below(&tables, &prefix), outputs, "{verb_label}");
        for output in &verb.outputs {
            let mut output_path = prefix.clone();
            output_path.push(output.name.as_str());
            check_field(table_at(&tables, &output_path), output, &verb_label);
        }
    }
    for reading in &kind.readings {
        check_reading(&tables, reading);
    }
    for stream in &kind.streams {
        let group = stream.group.as_ref().map(|g| g.as_str());
        let table = table_at(&tables, &member_path(group, "stream", stream.name.as_str()));
        assert_eq!(
            table.get("records").map(str::to_owned),
            stream.records.as_ref().map(|r| quoted(r.as_str())),
            "{label}"
        );
        assert!(stream.params.is_empty());
    }
    match &kind.twin {
        None => assert_eq!(root.get("twin"), Some("\"none\""), "{label}"),
        Some(twin) => {
            assert_eq!(root.get("twin"), None, "{label}");
            check_twin(&tables, twin, kind, &label);
        }
    }
}

/// The text of a condition of a fixture: the conditions are built over their own text, so
/// the range of the whole condition covers it. The text must stand in the file.
fn confirm_text(file: &str, condition: &hbs_script::Condition) -> String {
    let candidates = [
        "output == off",
        "state == open",
        "state == closed",
        "state == halted",
        "state == disconnected",
        "state == off",
        "state == stopped",
    ];
    let found: Vec<&str> = candidates
        .into_iter()
        .filter(|text| {
            condition.range.end == text.len()
                && hbs_script::parse_condition(text) == Ok(condition.clone())
        })
        .collect();
    let [text] = found.as_slice() else {
        panic!("no single text for the condition {condition:?}");
    };
    assert!(file.contains(&quoted(text)));
    (*text).to_owned()
}
