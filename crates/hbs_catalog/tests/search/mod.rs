//! `Registry::search` (`hbs_catalog.md` 23.7) against the search table of the document, over
//! a registry of two hand-made types whose verbs carry a title or a help text.

use hbs_catalog::fixtures::{device_type, reading, reading_field, safe_state, twin, verb};
use hbs_catalog::{DeviceType, HitField, ReadingClass, Registry, Verb};
use hbs_schema::fixtures::{name, type_id};
use hbs_schema::{EffectClass, Origin, UnitTable, ValueType};
use hbs_script::CompareOp;
use hbs_script::fixtures::{compare, condition, word};

use HitField::{Help, Id, Title};

fn with_text(verb: Verb, title: Option<&str>, help: Option<&str>) -> Verb {
    Verb {
        title: title.map(str::to_owned),
        help: help.map(str::to_owned),
        ..verb
    }
}

fn kind(id: (&str, u32), verbs: Vec<Verb>, readings: Vec<hbs_catalog::Reading>) -> DeviceType {
    device_type(
        type_id(id.0, id.1),
        false,
        safe_state(
            name("stop"),
            condition(
                "rate == off",
                &["rate"],
                compare(CompareOp::Eq, word("off")),
            ),
        ),
        Vec::new(),
        verbs,
        readings,
        twin(Vec::new(), Vec::new(), Vec::new(), Vec::new()),
    )
}

/// Commands, in id order: `ext.scope.run@1`, `scope.rate@1`, `scope.run@1` (title "Start
/// acquisition"), `scope.set_rate@1` (help "샘플 속도를 정한다"), `scope.stop@1` (help "Stops
/// the run").
fn registry() -> Registry {
    let plain = |verb_name: &str| {
        verb(
            name(verb_name),
            EffectClass::Stimulate,
            Vec::new(),
            Vec::new(),
        )
    };
    let scope = kind(
        ("scope", 1),
        vec![
            with_text(plain("run"), Some("Start acquisition"), None),
            with_text(plain("stop"), None, Some("Stops the run")),
            with_text(plain("set_rate"), None, Some("샘플 속도를 정한다")),
        ],
        vec![reading(
            name("rate"),
            ReadingClass::Level,
            Origin::Measured,
            vec![reading_field(name("rate"), ValueType::Int)],
        )],
    );
    let ext = kind(("ext.scope", 1), vec![plain("run")], Vec::new());
    match Registry::new(vec![scope, ext], UnitTable::product()) {
        Ok(registry) => registry,
        Err(error) => panic!("refused: {error:?}"),
    }
}

fn hits(query: &str, limit: usize) -> Vec<(String, HitField)> {
    registry()
        .search(query, limit)
        .into_iter()
        .map(|hit| (hit.command.id.as_text(), hit.matched))
        .collect()
}

fn expect(rows: &[(&str, HitField)]) -> Vec<(String, HitField)> {
    rows.iter()
        .map(|(id, field)| ((*id).to_owned(), *field))
        .collect()
}

/// A query, its limit and the hits it gives: the id text and the field.
type Row = (&'static str, usize, Vec<(String, HitField)>);

/// The search table of 23.7, one row per query.
#[test]
fn every_query_of_the_search_table_gives_its_hits_in_order() {
    let table: [Row; 8] = [
        // Exact before a match after a separator, whatever the id order.
        (
            "scope.run",
            10,
            expect(&[("scope.run@1", Id), ("ext.scope.run@1", Id)]),
        ),
        // Two matches after `.` and `_`, then by id.
        (
            "rate",
            10,
            expect(&[("scope.rate@1", Id), ("scope.set_rate@1", Id)]),
        ),
        // ASCII letters fold; no id has it, a title starts with it.
        ("START", 10, expect(&[("scope.run@1", Title)])),
        // Only a help text has it.
        ("stops", 10, expect(&[("scope.stop@1", Help)])),
        // Characters in order, the same strength, by id; a help text after every id.
        (
            "sr",
            10,
            expect(&[
                ("ext.scope.run@1", Id),
                ("scope.rate@1", Id),
                ("scope.run@1", Id),
                ("scope.set_rate@1", Id),
                ("scope.stop@1", Help),
            ]),
        ),
        // Not ASCII: compared as written.
        ("속도", 10, expect(&[("scope.set_rate@1", Help)])),
        // The empty query: every command in id order, cut by the limit.
        (
            "",
            2,
            expect(&[("ext.scope.run@1", Id), ("scope.rate@1", Id)]),
        ),
        ("nothing", 10, Vec::new()),
    ];
    for (query, limit, expected) in table {
        assert_eq!(hits(query, limit), expected, "query `{query}`");
    }
}

#[test]
fn a_limit_of_zero_gives_nothing_and_the_limit_cuts_after_ranking() {
    assert!(hits("", 0).is_empty());
    assert_eq!(hits("scope.run", 1), expect(&[("scope.run@1", Id)]));
}

/// The empty query lists every command in the order of `commands()`.
#[test]
fn the_empty_query_lists_every_command_in_id_order() {
    let registry = registry();
    let all: Vec<String> = registry
        .commands()
        .iter()
        .map(|command| command.id.as_text())
        .collect();
    let found: Vec<String> = registry
        .search("", usize::MAX)
        .into_iter()
        .map(|hit| hit.command.id.as_text())
        .collect();
    assert_eq!(found, all);
}

/// A registry where the id order is the reverse of the strength order inside one field: in the
/// id field for the query `pump` (`a.pxuxmxp` has its letters in order, `b.pump` and
/// `c.go_pump` have it after `.` and `_`, `pump.z` starts with it), and in the title field
/// for the query `run` (titles `rxuxn`, `x_run`, `running` and `Run` on `t.a` to `t.d`, whose
/// ids hold neither query).
fn ranking_registry() -> Registry {
    let titled = |verb_name: &str, title: &str| {
        with_text(
            verb(
                name(verb_name),
                EffectClass::Stimulate,
                Vec::new(),
                Vec::new(),
            ),
            Some(title),
            None,
        )
    };
    let plain = |verb_name: &str| {
        verb(
            name(verb_name),
            EffectClass::Stimulate,
            Vec::new(),
            Vec::new(),
        )
    };
    let types = vec![
        kind(("a", 1), vec![plain("pxuxmxp")], Vec::new()),
        kind(("b", 1), vec![plain("pump")], Vec::new()),
        kind(("c", 1), vec![plain("go_pump")], Vec::new()),
        kind(("pump", 1), vec![plain("z")], Vec::new()),
        kind(
            ("t", 1),
            vec![
                titled("a", "rxuxn"),
                titled("b", "x_run"),
                titled("c", "running"),
                titled("d", "Run"),
            ],
            Vec::new(),
        ),
    ];
    match Registry::new(types, UnitTable::product()) {
        Ok(registry) => registry,
        Err(error) => panic!("refused: {error:?}"),
    }
}

/// 23.7 rule 3 and 4: inside one field the strength ranks before the id. The field is the
/// query, then starts with it, then has it right after a `.` or a `_`, then has its letters
/// in order; the id breaks a tie only. Each answer here is the reverse of the id order, so
/// a strength that is lost, swapped with another or no longer seen after one separator
/// changes it.
#[test]
fn inside_one_field_the_strength_ranks_before_the_id() {
    let registry = ranking_registry();
    let hits = |query: &str| -> Vec<(String, HitField)> {
        registry
            .search(query, 10)
            .into_iter()
            .map(|hit| (hit.command.id.as_text(), hit.matched))
            .collect()
    };
    assert_eq!(
        hits("pump"),
        expect(&[
            ("pump.z@1", Id),
            ("b.pump@1", Id),
            ("c.go_pump@1", Id),
            ("a.pxuxmxp@1", Id),
        ])
    );
    assert_eq!(
        hits("run"),
        expect(&[
            ("t.d@1", Title),
            ("t.c@1", Title),
            ("t.b@1", Title),
            ("t.a@1", Title),
        ])
    );
}
