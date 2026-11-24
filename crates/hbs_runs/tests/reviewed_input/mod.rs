use hbs_runs::{RunInputFile, reviewed_input::*};
use hbs_schema::Digest;
use std::path::Path;
use std::{num::NonZeroU32, sync::Arc};

#[test]
fn changed_or_contradictory_bytes_cannot_reuse_the_review_of_an_imported_file() {
    let mut request = hbs_runs::fixtures::request();
    let reviewed = ReviewedRunInput {
        file: RunInputFile {
            path: Path::new("EXAMPLE.groups.hbt").into(),
            digest: request.file.digest.clone(),
        },
        lines: Arc::from([ReviewedLine {
            line: NonZeroU32::new(8).unwrap(),
            text: "example.on".into(),
            impact: RunImpact::Energize,
        }]),
    };
    assert_eq!(reviewed.match_request(&request), InputMatch::NotSelected);
    request.inputs = Arc::from([reviewed.file.clone()]);
    assert_eq!(reviewed.match_request(&request), InputMatch::SameBytes);
    let mut changed = reviewed.file.clone();
    changed.digest = Digest::new(&format!("sha256:{}", "e".repeat(64))).unwrap();
    request.profile_chain = Arc::from([changed]);
    assert_eq!(reviewed.match_request(&request), InputMatch::Changed);
}
