// Hand-authored values, independent of the snapshot reader (contract §2).
use hbs_catalog::*;
use hbs_knowledge_mcp::{Snapshot, Surrogate};

pub const BYTES: &[u8] = include_bytes!("../../fixtures/fake-v1.json");
pub fn unverified<T>(value: T, ids: &[&str]) -> Knowledge<T> {
    Knowledge::Provided {
        value,
        evidence: basis(ids),
    }
}
pub fn basis(ids: &[&str]) -> Evidence {
    Evidence::Unverified(UnverifiedBasis::new(
        ContractId::new(ids[0]).unwrap(),
        ids[1..]
            .iter()
            .map(|s| ContractId::new(*s).unwrap())
            .collect(),
    ))
}
pub fn snapshot() -> Snapshot {
    let mut c = Command::new("FakeAlpha", Evidence::Confirmed);
    c.aliases = unverified(
        vec!["FAKE-A".into(), "".into(), "FAKE-A".into()],
        &["HC-188", "HC-004"],
    );
    c.allowed_params = Knowledge::known(vec![]);
    c.lifecycle = Lifecycle {
        role: Knowledge::known("FakeRole".into()),
        family: Knowledge::NotProvided,
        context_param: unverified(" FakeContext ".into(), &["HC-159"]),
    };
    c.kind = unverified(CommandKind::Other("Action".into()), &["HC-154"]);
    c.roles = Knowledge::known(vec![
        CommandRole::ResourceStart,
        CommandRole::Other("".into()),
        CommandRole::ResourceStart,
    ]);
    c.evidence_kind = unverified(EvidenceKind::StateCapture, &["HC-062"]);
    c.wait_behavior = unverified(
        WaitBehavior::Conditional {
            timeout_param: " 가짜 한도 ".into(),
        },
        &["HC-213", "HC-057"],
    );
    c.kb_cards = unverified(
        vec![KbCard {
            id: Knowledge::NotProvided,
            body: "가짜 지식\r\n둘째 줄\n\"예시\" 😀\t".into(),
            sources: Knowledge::known(vec!["fake-source".into(), "".into(), "fake-source".into()]),
            coverage: unverified(Coverage::Partial, &["HC-161"]),
        }],
        &["HC-161"],
    );
    Snapshot {
        catalog: Catalog::new(
            Versions {
                runner: Knowledge::known("fake-runner".into()),
                catalog: Knowledge::NotProvided,
                kb: unverified("".into(), &["HC-161", "HC-004", "HC-161"]),
            },
            vec![c],
        ),
        surrogate: Surrogate::Declared {
            scenario: "fake-knowledge".into(),
        },
    }
}
