//! FAKE development data, NOT an actual hilbench catalog or validated semantics.
//! All keys, metadata, KB bodies, and versions below are fabricated. Documented
//! command names come from 문서 02 §1 L10~L11, L29. Other names are explicitly fake.
//! Include this module from a consumer's integration test, never product code.
#![cfg(test)]

use hbs_catalog::{
    Catalog, Command, CommandKind, ContractId, Coverage, Evidence, KbCard, Knowledge, Versions,
};

pub fn snapshot() -> Catalog {
    let mut wait = Command::new("Wait", Evidence::unverified(contract_id("HC-159")));
    wait.aliases = Knowledge::unverified(vec!["WaitTime".into()], contract_id("HC-159"));
    wait.allowed_params = Knowledge::unverified(Vec::new(), contract_id("HC-159"));
    // This is fake semantic input through HC-154, not a deduction from its name.
    wait.kind = Knowledge::unverified(CommandKind::Wait, contract_id("HC-154"));
    wait.kb_cards = Knowledge::unverified(
        vec![KbCard {
            id: Knowledge::unverified("FakeCard:Wait".into(), contract_id("HC-161")),
            body: "가짜 KB 본문 🧪\r\n  원문 보존\r\n".into(),
            sources: Knowledge::unverified(vec!["FakeSource:17".into()], contract_id("HC-012")),
            coverage: Knowledge::unverified(Coverage::Complete, contract_id("HC-161")),
        }],
        contract_id("HC-161"),
    );

    let mut sender = Command::new(
        "SendCanMsgOnce",
        Evidence::unverified(contract_id("HC-159")),
    );
    sender.aliases = Knowledge::unverified(vec!["Fake한글🧪AbAba".into()], contract_id("HC-159"));
    sender.allowed_params = Knowledge::unverified(
        vec!["FakeKeyZ".into(), "fakeKeyA".into(), "FakeKeyZ".into()],
        contract_id("HC-159"),
    );
    sender.lifecycle.role = Knowledge::unverified("FakeRoleX".into(), contract_id("HC-159"));
    sender.lifecycle.family = Knowledge::unverified("FakeFamily가".into(), contract_id("HC-159"));
    sender.lifecycle.context_param =
        Knowledge::unverified("FakeContextKey".into(), contract_id("HC-159"));
    sender.effect = Knowledge::unverified("FakeEffect🧪X".into(), contract_id("HC-159"));
    sender.kb_cards = Knowledge::unverified(
        vec![
            KbCard {
                id: Knowledge::unverified("FakeCard:PART".into(), contract_id("HC-161")),
                body: "가짜 부분 본문\r\n".into(),
                sources: Knowledge::NotProvided,
                coverage: Knowledge::unverified(Coverage::Partial, contract_id("HC-161")),
            },
            KbCard {
                id: Knowledge::NotProvided,
                body: "가짜 완독 미확인 본문".into(),
                sources: Knowledge::unverified(Vec::new(), contract_id("HC-012")),
                coverage: Knowledge::NotProvided,
            },
        ],
        contract_id("HC-161"),
    );

    Catalog::new(
        Versions {
            runner: Knowledge::unverified("FAKE-RUNNER-T008".into(), contract_id("HC-158")),
            catalog: Knowledge::unverified("FAKE-CATALOG-T008".into(), contract_id("HC-158")),
            kb: Knowledge::unverified("FAKE-KB-T008".into(), contract_id("HC-158")),
        },
        vec![
            wait,
            sender,
            Command::new("ExpectCanRx", Evidence::unverified(contract_id("HC-159"))),
            Command::new("WaitForFake", Evidence::unverified(contract_id("HC-159"))),
        ],
    )
}

fn contract_id(text: &str) -> ContractId {
    match ContractId::new(text) {
        Ok(contract) => contract,
        Err(error) => panic!("invalid test contract: {error}"),
    }
}
