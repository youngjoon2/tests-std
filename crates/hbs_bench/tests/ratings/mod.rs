//! `intersect` (`hbs_bench.md` 21), row by row: the effective limit of a DUT limit under a
//! device rating, the nominal value a rating must reach, and the two errors.

use hbs_bench::{
    BoundSource, EffectiveLimit, IntersectError, LimitBinding, RatingCheck, intersect,
};
use hbs_schema::fixtures::{amps, decimal, name, unit, volts};
use hbs_schema::{Dimension, Quantity, QuantityError, Rating};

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

fn covered(min: Option<Quantity>, max: Quantity, max_from: BoundSource) -> RatingCheck {
    RatingCheck::Covered(EffectiveLimit {
        kind: name("voltage"),
        min,
        max,
        max_from,
        origin: "rail.vbat.max".to_owned(),
        min_origin: Some("rail.vbat.min".to_owned()),
    })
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
        Ok(covered(Some(volts(6, 0)), volts(16, 0), BoundSource::Limit))
    );
    assert_eq!(
        intersect(&binding, None, &rating(None, volts(12, 0))),
        Ok(covered(
            Some(volts(6, 0)),
            volts(12, 0),
            BoundSource::Rating
        ))
    );
    assert_eq!(
        intersect(&binding, None, &rating(None, millivolts(16_000))),
        Ok(covered(Some(volts(6, 0)), volts(16, 0), BoundSource::Limit))
    );
}

/// The effective minimum is the larger one where both exist, else the one that exists; the
/// origins stay the binding's even when the rating sets the minimum.
#[test]
fn the_larger_minimum_wins_and_the_origins_are_the_binding_s() {
    let binding = vbat();
    assert_eq!(
        intersect(&binding, None, &rating(Some(volts(8, 0)), volts(30, 0))),
        Ok(covered(Some(volts(8, 0)), volts(16, 0), BoundSource::Limit))
    );
    assert_eq!(
        intersect(&binding, None, &rating(Some(volts(5, 0)), volts(30, 0))),
        Ok(covered(Some(volts(6, 0)), volts(16, 0), BoundSource::Limit))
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
            Some(volts(6, 0)),
            volts(12, 0),
            BoundSource::Rating
        ))
    );
    assert_eq!(
        intersect(&binding, None, &rating(None, volts(10, 0))),
        Ok(covered(
            Some(volts(6, 0)),
            volts(10, 0),
            BoundSource::Rating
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
