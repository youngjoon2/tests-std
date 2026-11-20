//! The properties of `Registry::search` (`hbs_catalog.md` 23.11, annex B D-4.2), over the
//! registry of the demo project (member commands with and without help, a group with its
//! help): every hit matches by the rule of 23.7, a command that matches is not missing when
//! the limit allows, the order is total and the same for the same input, `limit` cuts the
//! ranked list, and a query equal to a command's id name puts that command first.

use hbs_catalog::fixtures::registry_demo;
use hbs_catalog::{CommandDef, Hit, HitField, Registry};
use proptest::prelude::*;

/// How a query matches a field by the rule of 23.7, strongest first: the field is the query,
/// starts with it, has it right after a `.` or `_`, or has its characters in order. Both are
/// folded to ASCII lower case first. Written from the document for the test.
fn strength(field: &str, query: &str) -> Option<u8> {
    let field = field.to_ascii_lowercase();
    let query = query.to_ascii_lowercase();
    if field == query {
        return Some(0);
    }
    if field.starts_with(&query) {
        return Some(1);
    }
    let segment = field
        .char_indices()
        .filter(|(_, letter)| matches!(letter, '.' | '_'))
        .any(|(at, letter)| field[at + letter.len_utf8()..].starts_with(&query));
    if segment {
        return Some(2);
    }
    let mut rest = field.chars();
    query
        .chars()
        .all(|wanted| rest.any(|letter| letter == wanted))
        .then_some(3)
}

/// The first field of a command the query matches, and how.
fn first_match(command: &CommandDef, query: &str) -> Option<(HitField, u8)> {
    [
        (HitField::Id, Some(command.id.name.as_str())),
        (HitField::Title, command.title.as_deref()),
        (HitField::Help, command.help.as_deref()),
    ]
    .into_iter()
    .find_map(|(field, text)| strength(text?, query).map(|found| (field, found)))
}

/// Pieces queries are made of: the letters of the ids and help texts of the registry, both
/// cases, the separators, a letter no command has, and a Korean syllable of a help text.
fn query() -> impl Strategy<Value = String> {
    let pieces = proptest::sample::select(vec![
        "a", "e", "o", "s", "t", "p", "n", "r", "u", "S", "P", "O", ".", "_", "q", "z", "on",
        "set", "spin", "demo", "fan", "팬", "속도",
    ]);
    proptest::collection::vec(pieces, 0..4).prop_map(|pieces| pieces.concat())
}

fn check(registry: &Registry, query: &str) {
    let all = registry.commands().len();
    let hits = registry.search(query, all);
    // The same input gives the same answer.
    assert_eq!(registry.search(query, all), hits);
    // Every hit matches by the rule, in its first matching field.
    let ranked: Vec<(HitField, u8, &CommandDef)> = hits
        .iter()
        .map(|Hit { command, matched }| {
            let found = first_match(command, query)
                .unwrap_or_else(|| panic!("{:?} does not match `{query}`", command.id));
            assert_eq!(found.0, *matched, "{:?}", command.id);
            (found.0, found.1, *command)
        })
        .collect();
    // The order: field, strength, then id; total, so no two hits compare equal.
    for pair in ranked.windows(2) {
        let key = |hit: &(HitField, u8, &CommandDef)| (hit.0, hit.1, hit.2.id.clone());
        assert!(key(&pair[0]) < key(&pair[1]), "{query}: {pair:?}");
    }
    // No command that matches is missing when the limit allows all.
    let matching = registry
        .commands()
        .iter()
        .filter(|command| first_match(command, query).is_some())
        .count();
    assert_eq!(hits.len(), matching, "{query}");
    // `limit` cuts the ranked list.
    for limit in [0, 1, 3] {
        let cut = registry.search(query, limit);
        assert_eq!(cut.as_slice(), &hits[..limit.min(hits.len())]);
    }
}

proptest! {
    #![proptest_config(ProptestConfig { failure_persistence: None, cases: 256, ..ProptestConfig::default() })]

    #[test]
    fn every_query_answers_by_the_rule(query in query()) {
        check(&registry_demo(), &query);
    }
}

/// A query equal to the id name of a command puts that command first, as an id match, whatever
/// the letter case.
#[test]
fn a_query_that_is_an_id_puts_that_command_first() {
    let registry = registry_demo();
    for command in registry.commands() {
        for query in [
            command.id.name.as_str().to_owned(),
            command.id.name.as_str().to_ascii_uppercase(),
        ] {
            let hits = registry.search(&query, 1);
            assert_eq!(hits.len(), 1);
            assert_eq!(hits[0].command.id, command.id, "{query}");
            assert_eq!(hits[0].matched, HitField::Id);
        }
    }
}
