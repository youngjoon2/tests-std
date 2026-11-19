//! FAKE role/evidence input for consumers of the T016 interface, not hilbench
//! observations. Known values below are test assertions, not verified APIs.
#![cfg(test)]

use hbs_catalog::{
    Catalog, Command, CommandRole, ContractId, Evidence, EvidenceKind, Knowledge, UnverifiedBasis,
    Versions,
};

pub fn snapshot() -> Catalog {
    let mut known = Command::new("FakeSemanticKnownT016", Evidence::Confirmed);
    known.aliases = Knowledge::known(vec!["FakeSemanticAliasT016".into()]);
    // The vocabulary is documented, but this combination is deliberately fake.
    known.roles = Knowledge::known(vec![
        CommandRole::ResourceStart,
        CommandRole::ContextDefinition,
        CommandRole::ContextReference,
    ]);
    known.evidence_kind = Knowledge::known(EvidenceKind::ReceptionWindow);

    let missing = Command::new("FakeSemanticMissingT016", Evidence::Confirmed);

    let mut unverified = Command::new("FakeSemanticUnverifiedT016", Evidence::Confirmed);
    unverified.roles = Knowledge::Provided {
        value: vec![CommandRole::ResourceStop, CommandRole::ContextReference],
        evidence: Evidence::Unverified(UnverifiedBasis::new(
            contract_id("HC-068"),
            vec![contract_id("HC-070"), contract_id("HC-071")],
        )),
    };
    unverified.evidence_kind =
        Knowledge::unverified(EvidenceKind::StateCapture, contract_id("HC-062"));

    let mut other = Command::new("FakeSemanticOtherT016", Evidence::Confirmed);
    other.roles = Knowledge::unverified(
        vec![CommandRole::Other("  가짜 역할🧪\r\n".into())],
        contract_id("HC-159"),
    );
    other.evidence_kind = Knowledge::unverified(
        EvidenceKind::Other("  가짜 증거🚀\r\n".into()),
        contract_id("HC-065"),
    );

    let mut stored = Command::new("FakeSemanticStoredT016", Evidence::Confirmed);
    stored.evidence_kind = Knowledge::unverified(EvidenceKind::StoredResult, contract_id("HC-064"));

    Catalog::new(
        Versions {
            runner: Knowledge::NotProvided,
            catalog: Knowledge::NotProvided,
            kb: Knowledge::NotProvided,
        },
        vec![known, missing, unverified, other, stored],
    )
}

fn contract_id(text: &str) -> ContractId {
    match ContractId::new(text) {
        Ok(contract) => contract,
        Err(error) => panic!("invalid fixed fixture contract: {error}"),
    }
}
