//! The value helpers of `hbs_schema::fixtures`: what each returns, and that a helper given
//! something it cannot build stops with its own name.

use hbs_schema::fixtures::{
    amps, celsius, decimal, digest, limit_note, millis, name, seconds, step, type_id, type_name,
    unit, volts,
};
use hbs_schema::{Decimal, Digest, Dimension, ScopeSeg, TypeName};

#[test]
fn decimal_is_the_decimal_of_its_parts() {
    assert_eq!(Some(decimal(25, 2)), Decimal::from_parts(25, 2));
    assert_eq!(Some(decimal(-5, 3)), Decimal::from_parts(-5, 3));
    assert_eq!(Some(decimal(0, 30)), Decimal::from_parts(0, 30));
    assert_eq!(
        (decimal(120, 1).mantissa(), decimal(120, 1).scale()),
        (120, 1)
    );
}

#[test]
#[should_panic(
    expected = "hbs_schema::fixtures::decimal: scale 31 is above Decimal::MAX_SCALE (30)"
)]
fn decimal_refuses_a_scale_above_the_limit() {
    decimal(1, 31);
}

#[test]
fn unit_is_the_unit_of_the_product_table() {
    let millivolt = unit("mV");
    assert_eq!(millivolt.symbol, "mV");
    assert_eq!(millivolt.dimension, Dimension::Voltage);
    assert_eq!(millivolt.factor, decimal(1, 3));

    let minute = unit("min");
    assert_eq!(minute.dimension, Dimension::Duration);
    assert_eq!(minute.factor, decimal(60, 0));
}

#[test]
#[should_panic(expected = "hbs_schema::fixtures::unit: the product table has no unit `Ms`")]
fn unit_refuses_a_symbol_the_product_table_does_not_list() {
    unit("Ms");
}

#[test]
fn the_quantity_helpers_put_the_number_in_their_unit() {
    let cases = [
        (volts(12, 0), "V", Dimension::Voltage),
        (amps(12, 0), "A", Dimension::Current),
        (millis(12, 0), "ms", Dimension::Duration),
        (seconds(12, 0), "s", Dimension::Duration),
    ];
    for (quantity, symbol, dimension) in cases {
        assert_eq!(quantity.value, decimal(12, 0), "{symbol}");
        assert_eq!(quantity.unit, unit(symbol), "{symbol}");
        assert_eq!(quantity.unit.dimension, dimension, "{symbol}");
    }
    // The scale is kept: 0.25 A is written with two digits after the point.
    assert_eq!(amps(25, 2).value, decimal(25, 2));
    assert_ne!(amps(25, 2).value, decimal(250, 3));
    // Milliseconds are not seconds.
    assert_eq!(millis(100, 0).unit.factor, decimal(1, 3));
    assert_eq!(seconds(100, 0).unit.factor, decimal(1, 0));
}

#[test]
fn name_is_the_name_with_that_text() {
    assert_eq!(name("main").as_str(), "main");
    assert_eq!(name("KL30").as_str(), "KL30");
}

#[test]
#[should_panic(expected = "hbs_schema::fixtures::name: `main supply` is not a name")]
fn name_refuses_what_is_not_an_identifier() {
    name("main supply");
}

#[test]
fn type_id_is_the_id_of_its_name_and_major() {
    let supply = type_id("supply", 1);
    assert_eq!(supply.name.as_str(), "supply");
    assert_eq!(supply.major, 1);
    assert_eq!(Some(supply), hbs_schema::TypeId::parse("supply@1"));
    assert_eq!(
        Some(type_id("acme.chamber", 2)),
        hbs_schema::TypeId::parse("acme.chamber@2")
    );
}

#[test]
#[should_panic(expected = "hbs_schema::fixtures::type_id: `supply@1` is not a type name")]
fn type_id_takes_the_name_without_the_major() {
    type_id("supply@1", 1);
}

#[test]
fn digest_is_one_hex_digit_sixty_four_times() {
    let filled = digest('a');
    assert_eq!(
        filled.as_str(),
        "sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
    );
    assert_eq!(filled.hex().len(), 64);
    assert_eq!(
        Some(filled),
        Digest::new(&format!("sha256:{}", "a".repeat(64)))
    );
    assert_eq!(digest('0').hex(), "0".repeat(64));
}

#[test]
#[should_panic(expected = "hbs_schema::fixtures::digest: `A` is not a lowercase hex digit")]
fn digest_refuses_an_uppercase_digit() {
    digest('A');
}

#[test]
#[should_panic(expected = "hbs_schema::fixtures::digest: `g` is not a lowercase hex digit")]
fn digest_refuses_a_letter_past_f() {
    digest('g');
}

#[test]
fn step_names_the_file_the_line_and_the_scopes() {
    let input = digest('1');
    let reference = step(
        &input,
        9,
        &[ScopeSeg::File, ScopeSeg::Test(1), ScopeSeg::Teardown],
    );
    assert_eq!(reference.input, input);
    assert_eq!(reference.line, 9);
    assert_eq!(
        reference.path,
        [ScopeSeg::File, ScopeSeg::Test(1), ScopeSeg::Teardown]
    );
    // A body line has no third segment.
    assert_eq!(
        step(&input, 5, &[ScopeSeg::File, ScopeSeg::Test(1)]).path,
        [ScopeSeg::File, ScopeSeg::Test(1)]
    );
}

#[test]
fn limit_note_keeps_every_part_where_it_was_given() {
    let note = limit_note(
        "rail.vbat.max",
        "voltage",
        volts(16, 0),
        volts(20, 0),
        "arg:voltage",
    );
    assert_eq!(note.limit, "rail.vbat.max");
    assert_eq!(note.limit_kind, name("voltage"));
    // The bound and the value are not swapped.
    assert_eq!(note.bound, volts(16, 0));
    assert_eq!(note.got, volts(20, 0));
    assert_eq!(note.from, "arg:voltage");
}

#[test]
#[should_panic(
    expected = "hbs_schema::fixtures::limit_note: the limit kind `max voltage` is not a name"
)]
fn limit_note_refuses_a_kind_that_is_not_a_name() {
    limit_note(
        "rail.vbat.max",
        "max voltage",
        volts(16, 0),
        volts(20, 0),
        "arg:voltage",
    );
}

#[test]
fn type_name_is_the_type_name_with_that_text() {
    assert_eq!(type_name("supply").as_str(), "supply");
    assert_eq!(type_name("demo.speed").as_str(), "demo.speed");
    assert_eq!(Some(type_name("acme.relay8")), TypeName::new("acme.relay8"));
}

#[test]
#[should_panic(expected = "hbs_schema::fixtures::type_name: `demo..speed` is not a type name")]
fn type_name_refuses_an_empty_part() {
    let _ = type_name("demo..speed");
}

#[test]
fn celsius_is_a_temperature_in_degrees_celsius_written_by_hand() {
    let warm = celsius(25, 0);
    assert_eq!(warm.value, decimal(25, 0));
    assert_eq!(warm.unit.symbol, "degC");
    assert_eq!(warm.unit.dimension, Dimension::Temperature);
    assert_eq!(warm.unit.factor, decimal(1, 0));
    assert_eq!(celsius(-405, 1).value, decimal(-405, 1));
}
