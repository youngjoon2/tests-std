//! A refused quick fix for the joined assembly scenario (contract 49.31).
use hbs_script::FixRefusal;
use hbs_workspace::FixState;

pub fn wrong_document_fix() -> FixState {
    FixState::Refused(FixRefusal::NotOfThisDocument)
}
