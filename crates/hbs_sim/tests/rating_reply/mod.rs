//! The answer contract 24 gives a rating refusal (package S2-C3 row j0, `hbs_sim.md` 2.2 and
//! 5.5): the world answers a call whose rated argument is outside the twin's own rating with
//! its own reply `OutsideRating`, apart from the refusal `Rejected` of arguments that do not fit
//! the member, so that a host carries it as the device's refusal. Both answers are asked of
//! the world here, with the same value outside the rating, and both leave the world as it was.

use hbs_catalog::fixtures::std_supply_v1;
use hbs_sim::TwinReply;

use crate::support_s2::{amount, call, one};

/// `set(voltage = 31 V, limit = 2 A)` on the std supply twin (`voltage` rated to 30 V) is the
/// twin's rating refusal, `OutsideRating` with a text; `set(voltage = 31 V)` without its
/// `limit` is the argument refusal `Rejected`, because the argument checks come first
/// (section 5.5, table 13.13 rows 2 and 7). A host tells the two apart by the variant, not by
/// the text.
/// Catches: a world that answers a rating refusal with `Rejected` (one answer for both
/// refusals, as S2-N10's body did before the part-3b merge), which a host carries as an adapter
/// error and the record as `adapter_rejected` instead of `device_rejected`; a world that
/// answers the argument refusal with `OutsideRating` (the rating looked at before the argument
/// checks); a world that changes when it refuses either.
#[test]
fn the_world_answers_a_rating_refusal_apart_from_an_argument_refusal() {
    let mut world = one("main", std_supply_v1());
    let before = world.clone();

    let rating = call(
        &mut world,
        "main",
        "set",
        &[
            ("voltage", amount(31, 0, "V")),
            ("limit", amount(2, 0, "A")),
        ],
    );
    assert!(
        matches!(&rating, Ok(TwinReply::OutsideRating { detail }) if !detail.english.is_empty()),
        "the rating refusal answered {rating:?}"
    );
    assert_eq!(world, before, "the rating refusal changed the world");

    let argument = call(
        &mut world,
        "main",
        "set",
        &[("voltage", amount(31, 0, "V"))],
    );
    assert!(
        matches!(&argument, Ok(TwinReply::Rejected { .. })),
        "the argument refusal answered {argument:?}"
    );
    assert_eq!(world, before, "the argument refusal changed the world");

    assert_ne!(rating, argument);
}
