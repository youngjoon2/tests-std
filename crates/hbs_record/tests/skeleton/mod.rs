//! The fold of the skeleton answers with the stage error and makes nothing up. The
//! implementation package replaces this test when it writes the fold.

use hbs_record::fixtures::{events_pass, events_truncated, line_variants};
use hbs_record::{FoldError, RECORD_VERSION, fold};

#[test]
fn fold_answers_with_the_stage_error() {
    assert_eq!(fold(&events_pass()), Err(FoldError::NotInThisStage));
    assert_eq!(fold(&events_truncated()), Err(FoldError::NotInThisStage));
    assert_eq!(fold(&line_variants()), Err(FoldError::NotInThisStage));
    assert_eq!(fold(&[]), Err(FoldError::NotInThisStage));
}

#[test]
fn the_record_version_is_1() {
    assert_eq!(RECORD_VERSION, 1);
}
