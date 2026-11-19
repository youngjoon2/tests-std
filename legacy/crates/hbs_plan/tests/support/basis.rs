use std::fmt::Debug;

use hbs_plan::Basis;

const REGISTER: &str = include_str!("../../../../docs/contracts/assumed-contract.md");

fn status(id: &str) -> &str {
    REGISTER
        .lines()
        .find_map(|line| {
            let mut cells = line.split('|').map(str::trim);
            if cells.next() != Some("") || cells.next() != Some(id) {
                return None;
            }
            cells.nth(2)
        })
        .unwrap_or_else(|| panic!("unregistered basis ID: {id}"))
}

fn assert_unique<T: Debug + PartialEq>(label: &str, actual: &[T]) {
    for (index, item) in actual.iter().enumerate() {
        assert!(
            !actual[..index].contains(item),
            "duplicate {label}: {item:?} in {actual:?}"
        );
    }
}

fn assert_members<T: Debug + PartialEq>(label: &str, actual: &[T], expected: &[T]) {
    assert_unique(label, actual);
    assert_unique("expected entries", expected);
    assert!(
        actual.len() == expected.len() && expected.iter().all(|item| actual.contains(item)),
        "{label} must contain exactly the documented entries (unordered)\nactual: {actual:?}\nexpected: {expected:?}"
    );
}

pub fn assert_basis(actual: &Basis, expected: Basis) {
    // hbs_plan.md §3: all lists are unordered and duplicate-free. Only rows
    // whose register status is "문서 명시" have unspecified presence in
    // assumptions. Never discard an unknown ID or a used/unused "가정" row.
    assert_members("rules", &actual.rules, &expected.rules);
    assert_unique("assumptions", &actual.assumptions);
    let assumptions: Vec<_> = actual
        .assumptions
        .iter()
        .copied()
        .filter(|id| match status(id) {
            "가정" => true,
            "문서 명시" => false,
            other => panic!("unexpected basis status {other}: {id}"),
        })
        .collect();
    assert_unique("expected assumptions", &expected.assumptions);
    for id in &expected.assumptions {
        assert_eq!(status(id), "가정", "expected assumption status: {id}");
    }
    assert_members("assumptions", &assumptions, &expected.assumptions);
    assert_members(
        "catalog_evidence",
        &actual.catalog_evidence,
        &expected.catalog_evidence,
    );
}
