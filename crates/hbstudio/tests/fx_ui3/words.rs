//! FX-UI3 (FR judgment 96 on the FX-CLI5 request 4): `이 버전이 모르는 값` is said of a spelling
//! this version does not know, never of a refusal of preflight it writes. Every kind of
//! `hbs_plan::PreflightKind`, written here by hand (the enum is `#[non_exhaustive]` and has no
//! list of its kinds), is known to the results screen's table (`hbs_runs/src/words.rs`): ux 3's
//! word with the spelling, or the spelling alone, as `hbs run` writes it (`hbs_cli.md` 20.9).

use hbs_plan::PreflightKind as K;
use hbs_schema::language::Language::{English, Korean};

/// Every kind of preflight refusal of this version.
const KINDS: [K; 18] = [
    K::CannotSimulate,
    K::DutModelMissing,
    K::ImageMissing,
    K::ImageUnreadable,
    K::ImageDigestMismatch,
    K::ImageOutsideRegions,
    K::ImageNoSegments,
    K::IdentifyUnbound,
    K::RoleNotWired,
    K::DriverTypeMismatch,
    K::GroupNotOffered,
    K::DriverNotEnabled,
    K::NotInThisStage,
    K::VerificationUnavailable,
    K::CodeHostUnavailable,
    K::TestNameAmbiguous,
    K::ModelRoleUnknown,
    K::ModelNameUnknown,
];

/// Catches a kind of `PreflightKind` the results screen's table leaves out (it would read
/// `이 버전이 모르는 값 <철자>` for a refusal this version writes, as `image-missing` did before
/// FX-UI3), and a kind given words that hide its spelling.
#[test]
fn every_preflight_kind_is_known_to_the_results_screen() {
    for kind in KINDS {
        let spelling = kind.as_str();
        for lang in [English, Korean] {
            let words = hbs_runs::preflight_refusal_text_in(lang, spelling);
            assert!(words.ends_with(spelling), "{lang:?}: {words}");
            assert!(
                !words.contains("이 버전이 모르는 값")
                    && !words.contains("Value unknown to this version"),
                "{lang:?}: {words}"
            );
        }
    }
}
