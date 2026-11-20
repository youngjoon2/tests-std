//! `Name`, `TypeName` and `TypeId`: what is accepted, what is refused, that the text is
//! kept as given, and the text form of a type id.

use hbs_schema::fixtures::type_id;
use hbs_schema::{Name, TypeId, TypeName};
use proptest::prelude::*;

#[test]
fn a_name_is_an_ascii_identifier_kept_as_written() {
    for text in ["main", "_x", "KL30", "a1_b", "x", "_", "__", "A"] {
        let name = Name::new(text);
        assert_eq!(name.as_ref().map(Name::as_str), Some(text), "{text}");
    }
}

#[test]
fn what_is_not_an_identifier_is_not_a_name() {
    for text in [
        "", "1a", "a-b", "a.b", "a b", " a", "a ", "a\n", "전원", "a전", "é", "a@1", "a=b", "$a",
    ] {
        assert_eq!(Name::new(text), None, "{text:?}");
    }
}

#[test]
fn letter_case_makes_two_names() {
    assert_ne!(Name::new("KL30"), Name::new("kl30"));
    assert_eq!(Name::new("KL30"), Name::new("KL30"));
}

#[test]
fn names_have_the_order_of_their_text() {
    let mut names = [Name::new("b"), Name::new("a"), Name::new("B")];
    names.sort();
    let texts: Vec<Option<&str>> = names
        .iter()
        .map(|name| name.as_ref().map(Name::as_str))
        .collect();
    assert_eq!(texts, [Some("B"), Some("a"), Some("b")]);
}

#[test]
fn a_type_name_is_identifiers_joined_by_single_dots() {
    for text in ["supply", "acme.chamber", "a.b.c", "_a._b"] {
        let name = TypeName::new(text);
        assert_eq!(name.as_ref().map(TypeName::as_str), Some(text), "{text}");
    }
    for text in [
        "", ".", ".a", "a.", "a..b", "a.1b", "a. b", "supply@1", "a-b.c",
    ] {
        assert_eq!(TypeName::new(text), None, "{text:?}");
    }
}

#[test]
fn a_type_id_is_read_from_its_text_form() {
    let supply = TypeId::parse("supply@1").unwrap();
    assert_eq!(supply.name.as_str(), "supply");
    assert_eq!(supply.major, 1);

    let chamber = TypeId::parse("acme.chamber@12").unwrap();
    assert_eq!(chamber.name.as_str(), "acme.chamber");
    assert_eq!(chamber.major, 12);

    assert_eq!(TypeId::parse("supply@0").map(|id| id.major), Some(0));
    assert_eq!(
        TypeId::parse("supply@4294967295").map(|id| id.major),
        Some(u32::MAX)
    );
}

#[test]
fn only_the_one_spelling_of_a_type_id_is_read() {
    for text in [
        // no major, no name
        "supply",
        "supply@",
        "@1",
        "@",
        "",
        // a major that is not written the one plain way
        "supply@01",
        "supply@00",
        "supply@+1",
        "supply@-1",
        "supply@1.0",
        "supply@x",
        "supply@1 ",
        "supply@ 1",
        "supply@１",
        // past the range of the major
        "supply@4294967296",
        // more than one `@`, or a name that is not a type name
        "supply@1@2",
        "sup ply@1",
        "supply.@1",
        " supply@1",
    ] {
        assert_eq!(TypeId::parse(text), None, "{text:?}");
    }
}

#[test]
fn type_ids_differ_by_name_and_by_major() {
    assert_eq!(TypeId::parse("supply@1"), TypeId::parse("supply@1"));
    assert_ne!(TypeId::parse("supply@1"), TypeId::parse("supply@2"));
    assert_ne!(TypeId::parse("supply@1"), TypeId::parse("relay@1"));
    // The order is by name first, then by major.
    assert!(TypeId::parse("relay@2") < TypeId::parse("supply@1"));
    assert!(TypeId::parse("supply@1") < TypeId::parse("supply@2"));
}

#[test]
fn a_type_id_is_written_as_its_name_an_at_sign_and_its_major() {
    assert_eq!(type_id("supply", 1).to_string(), "supply@1");
    assert_eq!(type_id("acme.chamber", 12).to_string(), "acme.chamber@12");
    assert_eq!(type_id("relay", 0).to_string(), "relay@0");
    assert_eq!(type_id("_x", u32::MAX).to_string(), "_x@4294967295");
}

proptest! {
    #![proptest_config(ProptestConfig { failure_persistence: None, ..ProptestConfig::default() })]

    #[test]
    fn every_type_id_is_read_back_from_its_output(
        parts in prop::collection::vec("[A-Za-z_][A-Za-z0-9_]{0,6}", 1..4),
        major in any::<u32>(),
    ) {
        let id = type_id(&parts.join("."), major);
        prop_assert_eq!(TypeId::parse(&id.to_string()), Some(id));
    }

    #[test]
    fn a_text_read_as_a_type_id_is_the_output_of_that_id(
        letters in prop::collection::vec(
            prop::sample::select(vec!['a', 'B', '_', '.', '@', '0', '1', '9', '+', '-', ' ']),
            0..10,
        ),
    ) {
        let text: String = letters.into_iter().collect();
        if let Some(id) = TypeId::parse(&text) {
            prop_assert_eq!(id.to_string(), text);
        }
    }
}
