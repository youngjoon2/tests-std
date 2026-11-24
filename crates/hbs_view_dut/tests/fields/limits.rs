use super::*;
use hbs_bench::{decode_dut_layer, resolve_profile};
use hbs_schema::{
    UnitTable,
    fixtures::{TreeBuilder, TreeItem},
};
#[test]
fn inherited_limits_name_the_parent_and_only_the_leaf_limit_has_an_edit_span() {
    let leaf = include_str!("../../../../fixtures/s4/bench/leaf.dut.toml");
    let parent = include_str!("../../../../fixtures/s4/bench/parent.dut.toml");
    let leaf_tree = TreeBuilder::new("leaf", leaf)
        .pair("schema", TreeItem::integer(1))
        .pair("name", TreeItem::text("leaf"))
        .pair("extends", TreeItem::text("parent"))
        .header(&["limit", "input"])
        .pair("max", TreeItem::text_as("'5 V'", "5 V"))
        .finish();
    let parent_tree = TreeBuilder::new("parent", parent)
        .pair("schema", TreeItem::integer(1))
        .pair("name", TreeItem::text("parent"))
        .header(&["rail", "main"])
        .pair("nominal", TreeItem::text("3.3 V"))
        .pair("min", TreeItem::text("3 V"))
        .pair("max", TreeItem::text("3.6 V"))
        .pair("max_current", TreeItem::text("1 A"))
        .finish();
    let units = UnitTable::product();
    let leaf_layer = decode_dut_layer(&leaf_tree, &units, Some("leaf"))
        .value
        .unwrap();
    let parent_layer = decode_dut_layer(&parent_tree, &units, Some("parent"))
        .value
        .unwrap();
    let profile = resolve_profile(&[leaf_layer, parent_layer]).value.unwrap();
    let fields = limit_rows(&profile, &leaf_tree);
    assert_eq!(
        fields
            .iter()
            .map(|r| (
                r.path.as_ref(),
                r.value.as_ref(),
                r.inherited_from.as_deref()
            ))
            .collect::<Vec<_>>(),
        [
            ("rail.main.nominal", "3.3 V", Some("parent")),
            ("rail.main.min", "3 V", Some("parent")),
            ("rail.main.max", "3.6 V", Some("parent")),
            ("rail.main.max_current", "1 A", Some("parent")),
            ("limit.input.max", "5 V", None)
        ]
    );
    assert!(fields[..4].iter().all(|r| r.local_value.is_none()));
    let r = fields[4].local_value.unwrap();
    assert_eq!(&leaf[r.start..r.end], "'5 V'");
}

#[test]
fn quantity_failures_retain_the_absent_or_unrecognized_unit() {
    use hbs_schema::language::Language::{English, Korean};
    let units = UnitTable::product();
    for (raw, english, korean) in [
        ("12", "Quantity has no unit", "단위가 없는 양"),
        (
            "12 EXAMPLE",
            "Unknown unit EXAMPLE",
            "알 수 없는 단위 EXAMPLE",
        ),
    ] {
        let error = hbs_schema::Quantity::parse(raw, &units).unwrap_err();
        assert_eq!(error.message_in(English), english);
        assert_eq!(error.message_in(Korean), korean);
    }
}
