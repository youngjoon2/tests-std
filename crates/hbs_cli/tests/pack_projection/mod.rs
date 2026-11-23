#![cfg(test)]
use super::*;
#[test]
fn explicit_numeric_stimulus_and_do_nothing_safe_position_keep_their_sources() {
    let cases = include_str!("../../../../fixtures/s3/cli/n6.cases");
    assert_eq!(cases.lines().next(), Some("hbs-cli-n6-cases 1"));
    assert!(
        cases.contains("input|required numeric without range/default|explicit host stimulus 1")
    );
    let units = UnitTable::product();
    let supply = hbs_catalog::fixtures::std_supply_v1();
    let projected = kind(&supply, &[], 1, 0, &units).unwrap();
    let set = projected
        .verbs
        .iter()
        .find(|verb| verb.name.as_str() == "set")
        .unwrap();
    let choices = c::select_parameters(&set.params, &units).unwrap();
    assert!(
        choices
            .iter()
            .all(|choice| choice.source == "explicit host conformance stimulus")
    );
    assert!(choices.iter().all(|choice| matches!(&choice.value, Value::Quantity(value) if value.value == Decimal::parse("1").unwrap())));
    let mut relay = hbs_catalog::fixtures::std_relay_v1();
    let SafeDecl::ByRole { positions, .. } = &mut relay.safe else {
        panic!("role safe expected");
    };
    positions[0].reach = None;
    let position = positions[0].word.clone();
    let projected = kind(&relay, &[], 8, 0, &units).unwrap();
    assert_eq!(
        projected.safe[0],
        c::SafePosition {
            position: Some(position),
            verb: None
        }
    );
    assert_eq!(projected.safe.len(), 2);
}
