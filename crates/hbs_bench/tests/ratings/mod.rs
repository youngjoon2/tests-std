//! `intersect` (`hbs_bench.md` 21), row by row: the effective limit of a DUT limit under a
//! device rating, the nominal value a rating must reach, and the two errors; and since S3-CB
//! (31.4) the side that set the minimum and the rating's own floor.

use hbs_bench::{
    BoundSource, EffectiveLimit, IntersectError, LimitBinding, RatingCheck, intersect,
};
use hbs_schema::fixtures::{amps, decimal, name, unit, volts};
use hbs_schema::{Dimension, Quantity, QuantityError, Rating};
use std::cmp::Ordering;

/// `rail.vbat` of `board_a` for `voltage`: 6 V to 16 V.
fn vbat() -> LimitBinding {
    LimitBinding {
        kind: name("voltage"),
        min: Some(volts(6, 0)),
        max: volts(16, 0),
        origin: "rail.vbat.max".to_owned(),
        min_origin: Some("rail.vbat.min".to_owned()),
    }
}

fn rating(min: Option<Quantity>, max: Quantity) -> Rating {
    Rating {
        kind: name("voltage"),
        min,
        max,
    }
}

/// The effective limit of [`vbat`] with `min` from `min_from`, `max` from `max_from` and
/// the rating's own minimum `rating_min`.
fn covered(
    (min, min_from): (Option<Quantity>, Option<BoundSource>),
    (max, max_from): (Quantity, BoundSource),
    rating_min: Option<Quantity>,
) -> RatingCheck {
    RatingCheck::Covered(EffectiveLimit {
        kind: name("voltage"),
        min,
        max,
        max_from,
        origin: "rail.vbat.max".to_owned(),
        min_origin: Some("rail.vbat.min".to_owned()),
        min_from,
        rating_min,
    })
}

/// The binding's minimum of [`vbat`], set by the binding.
fn six_from_limit() -> (Option<Quantity>, Option<BoundSource>) {
    (Some(volts(6, 0)), Some(BoundSource::Limit))
}

fn millivolts(mantissa: i128) -> Quantity {
    Quantity {
        value: decimal(mantissa, 0),
        unit: unit("mV"),
    }
}

/// The effective maximum is the smaller one and says which side set it; equal maximums are the
/// limit's (its spelling stays).
#[test]
fn the_smaller_maximum_wins_and_names_its_side() {
    let binding = vbat();
    assert_eq!(
        intersect(&binding, None, &rating(None, volts(30, 0))),
        Ok(covered(
            six_from_limit(),
            (volts(16, 0), BoundSource::Limit),
            None
        ))
    );
    assert_eq!(
        intersect(&binding, None, &rating(None, volts(12, 0))),
        Ok(covered(
            six_from_limit(),
            (volts(12, 0), BoundSource::Rating),
            None
        ))
    );
    assert_eq!(
        intersect(&binding, None, &rating(None, millivolts(16_000))),
        Ok(covered(
            six_from_limit(),
            (volts(16, 0), BoundSource::Limit),
            None
        ))
    );
}

/// The effective minimum is the larger one where both exist, else the one that exists; the
/// origins stay the binding's even when the rating sets the minimum.
#[test]
fn the_larger_minimum_wins_and_the_origins_are_the_binding_s() {
    let binding = vbat();
    assert_eq!(
        intersect(&binding, None, &rating(Some(volts(8, 0)), volts(30, 0))),
        Ok(covered(
            (Some(volts(8, 0)), Some(BoundSource::Rating)),
            (volts(16, 0), BoundSource::Limit),
            Some(volts(8, 0))
        ))
    );
    assert_eq!(
        intersect(&binding, None, &rating(Some(volts(5, 0)), volts(30, 0))),
        Ok(covered(
            six_from_limit(),
            (volts(16, 0), BoundSource::Limit),
            Some(volts(5, 0))
        ))
    );
    let without_min = LimitBinding {
        min: None,
        min_origin: None,
        ..vbat()
    };
    assert_eq!(
        intersect(&without_min, None, &rating(Some(volts(1, 0)), volts(30, 0))),
        Ok(RatingCheck::Covered(EffectiveLimit {
            kind: name("voltage"),
            min: Some(volts(1, 0)),
            max: volts(16, 0),
            max_from: BoundSource::Limit,
            origin: "rail.vbat.max".to_owned(),
            min_origin: None,
            min_from: Some(BoundSource::Rating),
            rating_min: Some(volts(1, 0)),
        }))
    );
    assert_eq!(
        intersect(&without_min, None, &rating(None, volts(30, 0))),
        Ok(RatingCheck::Covered(EffectiveLimit {
            kind: name("voltage"),
            min: None,
            max: volts(16, 0),
            max_from: BoundSource::Limit,
            origin: "rail.vbat.max".to_owned(),
            min_origin: None,
            min_from: None,
            rating_min: None,
        }))
    );
}

/// A device whose rating cannot reach the rail's nominal value is `Short` (design 3); a rating
/// that reaches it exactly is covered; without a nominal no reach is checked.
#[test]
fn a_rating_below_the_nominal_value_is_short() {
    let binding = vbat();
    assert_eq!(
        intersect(&binding, Some(&volts(12, 0)), &rating(None, volts(10, 0))),
        Ok(RatingCheck::Short {
            nominal: volts(12, 0),
            rating_max: volts(10, 0),
        })
    );
    assert_eq!(
        intersect(&binding, Some(&volts(12, 0)), &rating(None, volts(12, 0))),
        Ok(covered(
            six_from_limit(),
            (volts(12, 0), BoundSource::Rating),
            None
        ))
    );
    assert_eq!(
        intersect(&binding, None, &rating(None, volts(10, 0))),
        Ok(covered(
            six_from_limit(),
            (volts(10, 0), BoundSource::Rating),
            None
        ))
    );
}

/// Two limit kinds are `KindMismatch`; bounds without an exact order are `Compare` with the
/// error of `Quantity::compare`, not swallowed.
#[test]
fn another_kind_or_an_order_without_an_answer_is_an_error() {
    let current = Rating {
        kind: name("current"),
        min: None,
        max: amps(3, 0),
    };
    assert_eq!(
        intersect(&vbat(), None, &current),
        Err(IntersectError::KindMismatch {
            limit: name("voltage"),
            rating: name("current"),
        })
    );
    let in_amperes = rating(None, amps(3, 0));
    let mismatch = Err(IntersectError::Compare(QuantityError::DimensionMismatch {
        left: Dimension::Current,
        right: Dimension::Voltage,
    }));
    assert_eq!(intersect(&vbat(), None, &in_amperes), mismatch);
    assert_eq!(
        intersect(&vbat(), Some(&volts(12, 0)), &in_amperes),
        mismatch
    );
}

/// The binding's minimum, the rating's minimum, and the effective minimum with its side.
type MinimumRow = (
    Option<Quantity>,
    Option<Quantity>,
    Option<Quantity>,
    Option<BoundSource>,
);

/// `min_from` names the side that set the minimum and `rating_min` keeps the rating's own
/// floor (`hbs_bench.md` 31.4, OD-35): the rating when it is larger or alone, the binding when
/// it is larger or alone, the rating when the two are equal (the value keeps the binding's
/// spelling), and no source without a minimum. The rating's floor stays seen when the
/// binding's larger minimum wins.
#[test]
fn min_from_names_the_side_of_the_minimum_and_the_rating_floor_stays_seen() {
    let rows: [MinimumRow; 6] = [
        (
            Some(volts(6, 0)),
            None,
            Some(volts(6, 0)),
            Some(BoundSource::Limit),
        ),
        (
            None,
            Some(volts(1, 0)),
            Some(volts(1, 0)),
            Some(BoundSource::Rating),
        ),
        (
            Some(volts(6, 0)),
            Some(volts(8, 0)),
            Some(volts(8, 0)),
            Some(BoundSource::Rating),
        ),
        (
            Some(volts(6, 0)),
            Some(volts(5, 0)),
            Some(volts(6, 0)),
            Some(BoundSource::Limit),
        ),
        (
            Some(volts(6, 0)),
            Some(millivolts(6_000)),
            Some(volts(6, 0)),
            Some(BoundSource::Rating),
        ),
        (None, None, None, None),
    ];
    for (bound, rated, min, min_from) in rows {
        let binding = LimitBinding {
            min_origin: bound.as_ref().map(|_| "rail.vbat.min".to_owned()),
            min: bound.clone(),
            ..vbat()
        };
        let answer = intersect(&binding, None, &rating(rated.clone(), volts(30, 0)));
        let Ok(RatingCheck::Covered(effective)) = answer else {
            panic!("{bound:?} and {rated:?}: {answer:?}");
        };
        assert_eq!(effective.min, min, "{bound:?} and {rated:?}");
        assert_eq!(effective.min_from, min_from, "{bound:?} and {rated:?}");
        assert_eq!(effective.rating_min, rated, "{bound:?} and {rated:?}");
        // The other members are as before (`hbs_bench.md` 21).
        assert_eq!(effective.max, volts(16, 0));
        assert_eq!(effective.max_from, BoundSource::Limit);
        assert_eq!(effective.origin, "rail.vbat.max");
        assert_eq!(effective.min_origin, binding.min_origin);
    }
}

/// A minimum is never named by a side that has none, and a minimum without a source is never
/// given: `min_from` is `None` exactly when `min` is.
#[test]
fn min_from_is_none_exactly_when_min_is() {
    let sides = [
        None,
        Some(volts(5, 0)),
        Some(volts(6, 0)),
        Some(volts(7, 0)),
    ];
    for bound in &sides {
        for rated in &sides {
            let binding = LimitBinding {
                min: bound.clone(),
                ..vbat()
            };
            let Ok(RatingCheck::Covered(effective)) =
                intersect(&binding, None, &rating(rated.clone(), volts(30, 0)))
            else {
                panic!("{bound:?} and {rated:?}");
            };
            assert_eq!(effective.min.is_none(), effective.min_from.is_none());
            let rated_order = |bound: &Quantity| {
                rated
                    .as_ref()
                    .map(|rated| rated.compare(bound).expect("volts compare"))
            };
            match effective.min_from {
                // The binding names the minimum only when the rating's is smaller or absent.
                Some(BoundSource::Limit) => {
                    assert_eq!(&effective.min, bound);
                    let bound = bound.as_ref().expect("a bound minimum");
                    assert!(matches!(rated_order(bound), None | Some(Ordering::Less)));
                }
                // The rating names it when it is larger, equal or alone.
                Some(BoundSource::Rating) => {
                    assert!(rated.is_some());
                    if let Some(bound) = bound {
                        assert_ne!(rated_order(bound), Some(Ordering::Less));
                    }
                }
                None => assert!(bound.is_none() && rated.is_none()),
            }
            assert_eq!(&effective.rating_min, rated);
        }
    }
}
