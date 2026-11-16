//! FAKE development data, NOT an actual hilbench catalog or validated semantics.
//! All keys, metadata, KB bodies, and versions below are fabricated. Documented
//! command names come from 문서 02 §1 L10~L11, L29. Other names are explicitly fake.
//! Include this module from a consumer's integration test, never product code.
#![cfg(test)]

use hbs_catalog::{
    Catalog, Command, CommandKind, ContractId, Coverage, Evidence, KbCard, Knowledge, Versions,
};

pub fn snapshot() -> Catalog {
    let mut wait = Command::new("Wait", Evidence::unverified(ContractId::Hc159));
    wait.aliases = Knowledge::unverified(vec!["WaitTime".into()], ContractId::Hc159);
    wait.allowed_params = Knowledge::unverified(Vec::new(), ContractId::Hc159);
    // This is fake semantic input through HC-154, not a deduction from its name.
    wait.kind = Knowledge::unverified(CommandKind::Wait, ContractId::Hc154);
    wait.kb_cards = Knowledge::unverified(
        vec![KbCard {
            id: Knowledge::unverified("FakeCard:Wait".into(), ContractId::Hc161),
            body: "가짜 KB 본문 🧪\r\n  원문 보존\r\n".into(),
            sources: Knowledge::unverified(vec!["FakeSource:17".into()], ContractId::Hc012),
            coverage: Knowledge::unverified(Coverage::Complete, ContractId::Hc161),
        }],
        ContractId::Hc161,
    );

    let mut sender = Command::new("SendCanMsgOnce", Evidence::unverified(ContractId::Hc159));
    sender.aliases = Knowledge::unverified(vec!["Fake한글🧪AbAba".into()], ContractId::Hc159);
    sender.allowed_params = Knowledge::unverified(
        vec!["FakeKeyZ".into(), "fakeKeyA".into(), "FakeKeyZ".into()],
        ContractId::Hc159,
    );
    sender.lifecycle.role = Knowledge::unverified("FakeRoleX".into(), ContractId::Hc159);
    sender.lifecycle.family = Knowledge::unverified("FakeFamily가".into(), ContractId::Hc159);
    sender.lifecycle.context_param =
        Knowledge::unverified("FakeContextKey".into(), ContractId::Hc159);
    sender.effect = Knowledge::unverified("FakeEffect🧪X".into(), ContractId::Hc159);
    sender.kb_cards = Knowledge::unverified(
        vec![
            KbCard {
                id: Knowledge::unverified("FakeCard:PART".into(), ContractId::Hc161),
                body: "가짜 부분 본문\r\n".into(),
                sources: Knowledge::NotProvided,
                coverage: Knowledge::unverified(Coverage::Partial, ContractId::Hc161),
            },
            KbCard {
                id: Knowledge::NotProvided,
                body: "가짜 완독 미확인 본문".into(),
                sources: Knowledge::unverified(Vec::new(), ContractId::Hc012),
                coverage: Knowledge::NotProvided,
            },
        ],
        ContractId::Hc161,
    );

    Catalog::new(
        Versions {
            runner: Knowledge::unverified("FAKE-RUNNER-T008".into(), ContractId::Hc158),
            catalog: Knowledge::unverified("FAKE-CATALOG-T008".into(), ContractId::Hc158),
            kb: Knowledge::unverified("FAKE-KB-T008".into(), ContractId::Hc158),
        },
        vec![
            wait,
            sender,
            Command::new("ExpectCanRx", Evidence::unverified(ContractId::Hc159)),
            Command::new("WaitForFake", Evidence::unverified(ContractId::Hc159)),
        ],
    )
}
