//! FAKE wait knowledge for T034/T035 consumers, not hilbench observations.
//! Known values exercise caller assertions; current wire responses supply none.
#![cfg(test)]

use hbs_catalog::{
    Catalog, Command, CommandKind, ContractId, Evidence, Knowledge, UnverifiedBasis, Versions,
    WaitBehavior,
};

pub fn snapshot() -> Catalog {
    let mut direct = Command::new("FakeDirectT034", Evidence::Confirmed);
    direct.kind = Knowledge::known(CommandKind::Wait);
    direct.wait_behavior = Knowledge::known(WaitBehavior::Direct);

    let missing = Command::new("FakeMissingT034", Evidence::Confirmed);

    let mut conditional = Command::new("FakeConditionalT034", Evidence::Confirmed);
    conditional.aliases = Knowledge::known(vec!["FakeConditionalAliasT034".into()]);
    conditional.wait_behavior = Knowledge::Provided {
        value: WaitBehavior::Conditional {
            timeout_param: " 최대Timeout🧪 ".into(),
        },
        evidence: Evidence::Unverified(UnverifiedBasis::new(
            contract_id("HC-213"),
            vec![contract_id("HC-057"), contract_id("HC-058")],
        )),
    };

    let mut other = Command::new("FakeOtherT034", Evidence::Confirmed);
    other.wait_behavior = Knowledge::unverified(
        WaitBehavior::Other("  가짜 대기🚀\r\n".into()),
        contract_id("HC-213"),
    );

    // Deliberately conflicting classification and a key outside allowed_params.
    // Catalog preserves both; the execution model decides how to handle them.
    let mut conflict = Command::new("FakeConflictT034", Evidence::Confirmed);
    conflict.kind = Knowledge::known(CommandKind::Wait);
    conflict.allowed_params = Knowledge::known(Vec::new());
    conflict.wait_behavior = Knowledge::known(WaitBehavior::Conditional {
        timeout_param: "FakeLimit".into(),
    });

    Catalog::new(
        Versions {
            runner: Knowledge::NotProvided,
            catalog: Knowledge::NotProvided,
            kb: Knowledge::NotProvided,
        },
        vec![direct, missing, conditional, other, conflict],
    )
}

fn contract_id(text: &str) -> ContractId {
    match ContractId::new(text) {
        Ok(contract) => contract,
        Err(error) => panic!("invalid fixed fixture contract: {error}"),
    }
}
