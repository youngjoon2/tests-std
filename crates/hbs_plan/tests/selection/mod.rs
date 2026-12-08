//! What package S2-C3 row j0 added to contract 25 (`hbs_plan.md` 6.1, 6.3): the tests a
//! runnable plan carries to the engine (`RunnablePlan::selected`, `with_selected`) and the
//! spellings of the kinds of preflight.

use hbs_plan::fixtures::{plan_pair, plan_suite, runnable_pair, runnable_pass, runnable_suite};
use hbs_plan::{ImageFact, ImageState, PreflightKind};
use hbs_schema::fixtures::name;

/// A plan that passed its gate chooses every test, in plan order, as a run without a
/// selection does; the fixtures say the same.
/// Catches: a gate that chooses no test (a run without a selection would run nothing), or the
/// tests of the first file only.
#[test]
fn a_runnable_plan_chooses_every_test_until_a_selection_is_given() {
    for (id, plan, runnable) in [
        ("pair", plan_pair(), runnable_pair()),
        ("suite", plan_suite(), runnable_suite()),
    ] {
        let every: Vec<usize> = (0..plan.tests().len()).collect();
        assert!(every.len() > 1, "{id} has more than one test");
        match plan.into_runnable() {
            Ok(gated) => assert_eq!(gated.selected(), every.as_slice(), "{id}"),
            Err(plan) => panic!("{id}: {:?}", plan.diagnostics()),
        }
        assert_eq!(runnable.selected(), every.as_slice(), "{id}");
    }
    assert_eq!(runnable_pass().selected(), [0]);
}

/// The selection preflight gives replaces the one before, may be empty, and leaves the image
/// facts as they were; the image facts leave the selection as it was.
/// Catches: a selection that adds to the one before instead of replacing it, an empty one that
/// is taken as "every test", a `with_images` that resets the selection.
#[test]
fn a_selection_in_plan_order_replaces_the_one_before() {
    let images = vec![ImageFact {
        name: name("app"),
        state: ImageState::Missing,
    }];
    let Ok(chosen) = runnable_pair()
        .with_images(images.clone())
        .with_selected(vec![0, 1])
    else {
        panic!("tests 0 and 1 are tests of pair, in plan order");
    };
    assert_eq!(chosen.selected(), [0, 1]);
    assert_eq!(chosen.images(), images.as_slice());
    let Ok(again) = chosen.with_selected(vec![2]) else {
        panic!("test 2 is a test of pair");
    };
    assert_eq!(again.selected(), [2]);
    let kept = again.with_images(Vec::new());
    assert_eq!(kept.selected(), [2]);
    let Ok(none) = kept.with_selected(Vec::new()) else {
        panic!("an empty selection is a run of no test, not an error");
    };
    assert!(none.selected().is_empty());
    assert_eq!(none.plan(), &plan_pair());
}

/// A list out of plan order, with a test twice, or with an index that is no test is refused
/// and the plan comes back unchanged.
/// Catches: a selection that is sorted, deduplicated or clipped behind the caller's back, or
/// one that panics on an index out of range.
#[test]
fn a_selection_out_of_order_or_outside_the_plan_comes_back_unchanged() {
    let before = runnable_pair();
    let tests = before.plan().tests().len();
    for wrong in [vec![1, 0], vec![1, 1], vec![0, tests], vec![usize::MAX]] {
        match before.clone().with_selected(wrong.clone()) {
            Ok(plan) => panic!("{wrong:?} was taken: {:?}", plan.selected()),
            Err(plan) => assert_eq!(plan, before, "{wrong:?}"),
        }
    }
}

/// Every kind of preflight has its own kebab-case spelling.
/// Catches: two kinds the record's `refused` line cannot tell apart, a spelling that drifts
/// from the document's table.
#[test]
fn every_preflight_kind_has_its_spelling() {
    let table = [
        (PreflightKind::CannotSimulate, "cannot-simulate"),
        (PreflightKind::DutModelMissing, "dut-model-missing"),
        (PreflightKind::ImageMissing, "image-missing"),
        (PreflightKind::ImageUnreadable, "image-unreadable"),
        (PreflightKind::ImageDigestMismatch, "image-digest-mismatch"),
        (PreflightKind::ImageOutsideRegions, "image-outside-regions"),
        (PreflightKind::ImageNoSegments, "image-no-segments"),
        (PreflightKind::IdentifyUnbound, "identify-unbound"),
        (PreflightKind::RoleNotWired, "role-not-wired"),
        (PreflightKind::DriverTypeMismatch, "driver-type-mismatch"),
        (PreflightKind::GroupNotOffered, "group-not-offered"),
        (PreflightKind::DriverNotEnabled, "driver-not-enabled"),
        (PreflightKind::NotInThisStage, "not-in-this-stage"),
        (PreflightKind::CodeHostUnavailable, "code-host-unavailable"),
        (PreflightKind::TestNameAmbiguous, "test-name-ambiguous"),
        (PreflightKind::ModelRoleUnknown, "model-role-unknown"),
    ];
    for (kind, spelling) in table {
        assert_eq!(kind.as_str(), spelling, "{kind:?}");
    }
    let mut spellings: Vec<&str> = table.iter().map(|(_, spelling)| *spelling).collect();
    spellings.sort_unstable();
    spellings.dedup();
    assert_eq!(spellings.len(), table.len(), "two kinds share a spelling");
}
