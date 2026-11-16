//! FAKE memory supplier. No installed hilbench classifications or metadata.
#![cfg(test)]
use hbs_catalog::{
    Catalog, Command, CommandKind, ContractId, Evidence, EvidenceKind, Knowledge, Versions,
};

// Numeric example: 문서 03 §1 L19~L20 / §2 L27~L31.
pub const DOCUMENT: &str = concat!(
    "TC#,Sequence,Command,Params,WindowTime,Description\n",
    "1,1,FakeAction,,100,fake\n",
    "1,1,FakeAction,,300,fake\n",
    "1,1,FakeEvidence,,1000,fake\n",
);

pub fn snapshot(kind: Knowledge<EvidenceKind>) -> Catalog {
    let mut action = Command::new("FakeAction", Evidence::Confirmed);
    action.kind = Knowledge::known(CommandKind::Action);
    let mut expect = Command::new("FakeEvidence", Evidence::Confirmed);
    expect.kind = Knowledge::known(CommandKind::Expect);
    expect.evidence_kind = kind;
    Catalog::new(
        Versions {
            runner: Knowledge::NotProvided,
            catalog: Knowledge::NotProvided,
            kb: Knowledge::NotProvided,
        },
        vec![action, expect],
    )
}

pub fn unverified(kind: EvidenceKind) -> Knowledge<EvidenceKind> {
    match ContractId::new("HC-190") {
        Ok(id) => Knowledge::unverified(kind, id),
        Err(error) => panic!("invalid fixture contract: {error}"),
    }
}
