//! FAKE development inputs, never an installed hilbench catalog or verified execution.
//! Document examples: 문서 03 §1 L19~L20 and 문서 02 §3 L52~L54.
//! The classifications and versions below are explicitly fabricated test input.
//! Include from integration tests only; do not provide a product fallback.
#![cfg(test)]

use hbs_catalog::{Catalog, Command, CommandKind, ContractId, Evidence, Knowledge, Versions};

pub const DOCUMENT: &str = concat!(
    "TC#,Sequence,Command,Params,WindowTime,Description\n",
    "1,1,FakeAction,,100,fake first action\n",
    "1,1,FakeAction,,300,fake winning action\n",
    "1,1,FakeExpect,,1000,fake expect\n",
    "1,2,Wait,waitTime=50,100,fake direct wait\n",
    "1,3,Wait,waitTime=100,0,fake zero cycle\n",
);

pub const CONTEXT_DOCUMENT: &str = concat!(
    "TC#,Sequence,Command,Params,WindowTime,Description\n",
    "1,1,SetContextValue,key=counter;value=3,0,저장\n",
    "1,1,ExpectContextValue,contextVar=counter;expected=3;op=EQ,0,확인\n",
    "1,2,Wait,waitTime=100,0,100ms 직접 대기\n",
);

pub fn snapshot() -> Catalog {
    let mut commands = vec![
        classified("FakeAction", CommandKind::Action),
        classified("FakeExpect", CommandKind::Expect),
        classified("SetContextValue", CommandKind::Action),
        classified("ExpectContextValue", CommandKind::Expect),
    ];
    let mut wait = classified("Wait", CommandKind::Wait);
    wait.aliases = Knowledge::unverified(vec!["WaitTime".into()], contract("HC-159"));
    commands.push(wait);
    Catalog::new(
        Versions {
            runner: Knowledge::unverified("FAKE-RUNNER-T013".into(), contract("HC-158")),
            catalog: Knowledge::unverified("FAKE-CATALOG-T013".into(), contract("HC-158")),
            kb: Knowledge::unverified("FAKE-KB-T013".into(), contract("HC-158")),
        },
        commands,
    )
}

fn classified(name: &str, kind: CommandKind) -> Command {
    let mut command = Command::new(name, Evidence::unverified(contract("HC-159")));
    command.kind = Knowledge::unverified(kind, contract("HC-154"));
    command
}

fn contract(id: &str) -> ContractId {
    match ContractId::new(id) {
        Ok(contract) => contract,
        Err(error) => panic!("invalid fixed fixture contract: {error}"),
    }
}
