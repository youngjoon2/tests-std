//! The safety fingerprint: the text whose digest an armed session is bound to (design 7,
//! "무장").

use hbs_schema::Name;

use crate::profile::DutProfile;
use crate::wiring::ResolvedRole;

/// What a device said about its identity when it was opened, for the fingerprint: the state
/// word (match, none declared, cannot check, mismatch) and the reported text, as given.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IdentityNote {
    pub device: Name,
    pub state: String,
    pub reported: Option<String>,
}

/// Why no fingerprint text was written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FingerprintError {
    /// A given text (an identity note's state or report) holds a control character, so it
    /// cannot stand on one line of the text. `item` names the note.
    ControlCharacter { item: String },
    /// Not in this stage's skeleton. The wave package of `hbs_bench` removes it.
    NotInThisStage,
}

/// The fingerprint text of `profile` under `wiring` with `identities`: first line
/// `hbs-safety 1`, then one line per item of the list of `hbs_bench.md`, each ending in a line
/// feed, the item lines sorted by their bytes. `hbs_files::digest` of the text is the
/// fingerprint.
///
/// Stage stub: `Err(FingerprintError::NotInThisStage)`.
pub fn safety_fingerprint_text(
    profile: &DutProfile,
    wiring: &[ResolvedRole],
    identities: &[IdentityNote],
) -> Result<String, FingerprintError> {
    let _ = (profile, wiring, identities);
    Err(FingerprintError::NotInThisStage)
}
