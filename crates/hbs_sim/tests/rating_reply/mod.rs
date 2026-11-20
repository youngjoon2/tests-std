//! The answer contract 24 gives a rating refusal (package S2-C3 row j0, `hbs_sim.md` 2.2): a
//! world answers a rated argument outside the twin's own rating with its own reply, apart
//! from the refusal of arguments that do not fit the member, so that a host carries it as the
//! device's refusal.

use hbs_sim::TwinReply;

fn values<T: Clone + std::fmt::Debug + PartialEq + Eq + Send + Sync>() {}

/// The rating refusal is its own answer with a text for people, and it is not the argument
/// refusal: a host can tell the two apart without reading the text.
/// Catches: one answer for both refusals (the variant folded into `Rejected`), which a host
/// carries as an adapter error and the record as `adapter_rejected` instead of
/// `device_rejected`. That the world gives this answer for a rating refusal is held by
/// `tests/ratings/` and `tests/demo_twin/` (package S2-C3m, the part-3b merge).
#[test]
fn a_rating_refusal_is_its_own_answer() {
    values::<TwinReply>();
    let rating = TwinReply::OutsideRating {
        detail: "voltage 31 V is above the rating 30 V".to_owned(),
    };
    let argument = TwinReply::Rejected {
        detail: "voltage 31 V is above the rating 30 V".to_owned(),
    };
    assert_ne!(rating, argument);
    assert!(matches!(&rating, TwinReply::OutsideRating { detail } if !detail.is_empty()));
    assert!(!matches!(rating, TwinReply::Rejected { .. }));
    assert_eq!(rating.clone(), rating);
}
