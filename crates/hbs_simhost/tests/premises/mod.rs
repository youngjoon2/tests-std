//! What the host part (`hbs_sim.md` sections 17 to 27) rests on, checked between hand-made
//! forms before the host has a body. Each test names the slip it catches. The tests read no
//! member of a body by name (`hbs_wire` is the only home of the field names): they use the
//! envelope that `hbs_rpc` parses, the method table of `hbs_wire` and the whole message text.
//!
//! - The registry digest: `hbs-sim.exe` computes `manifest_sha256` from the type files it is
//!   given (section 19). If the transcripts cite another value, the host could never answer
//!   them byte for byte.
//! - The error replies: the host gives an error only for the requests section 22 names. A
//!   transcript error elsewhere, or a request of those forms answered with a result, would
//!   contradict the table.
//!
//! The premises that need the members (the reading answers carry the type's declarations, the
//! error kinds and that they have no `detail`) are read with the `hbs_wire` codec by the tests
//! of section 26, once the codec is real; the member-level facts of the transcripts alone are
//! checked in the tests of `hbs_wire`.

use crate::support::{SIMULATOR, exchanges};
use hbs_catalog::fixtures::{digest_supply_v1, supply_v1};
use hbs_wire::device::Method;

#[test]
fn every_initialize_cites_the_registry_digest_of_the_type_files_on_both_sides() {
    let supply = supply_v1();
    let registry = hbs_files::registry_digest(&[(supply.id.clone(), digest_supply_v1())]);
    // The digest travels as the JSON string of its 64 hex digits (`hbs_wire.md` 7).
    let hex = format!("\"{}\"", registry.hex());
    for (name, body) in SIMULATOR {
        let all = exchanges(name, body);
        let first = &all[0];
        assert_eq!(
            Method::parse(&first.method),
            Some(Method::Initialize),
            "{}",
            first.context
        );
        assert_eq!(
            first.request.raw().matches(&hex).count(),
            1,
            "{}",
            first.context
        );
        assert_eq!(
            first.reply.raw().matches(&hex).count(),
            1,
            "{}",
            first.context
        );
        for later in &all[1..] {
            assert!(
                !later.request.raw().contains(registry.hex()),
                "{}",
                later.context
            );
            assert!(
                !later.reply.raw().contains(registry.hex()),
                "{}",
                later.context
            );
        }
    }
}

/// The requests section 22 answers with an error in `sim_faults`, by method: a method outside
/// bundle A (`None`), a `sim.advance` below the time reached, a `device.invoke` of a member the
/// type does not have, a `device.safe_plan` with a stale revision.
const SIM_FAULTS_ERRORS: [Option<Method>; 4] = [
    None,
    Some(Method::SimAdvance),
    Some(Method::DeviceInvoke),
    Some(Method::DeviceSafePlan),
];

#[test]
fn only_sim_faults_holds_error_replies_and_they_answer_the_requests_of_the_table() {
    for (name, body) in SIMULATOR {
        let all = exchanges(name, body);
        let answered: Vec<Option<Method>> = all
            .iter()
            .filter(|x| x.is_error())
            .map(|x| Method::parse(&x.method))
            .collect();
        if name == "sim_faults" {
            assert_eq!(answered, SIM_FAULTS_ERRORS, "{name}");
        } else {
            assert!(
                answered.is_empty(),
                "{name}: the scenario sessions have no error reply, not {answered:?}"
            );
        }
        // A method outside bundle A is answered with an error wherever it is sent.
        for x in &all {
            if Method::parse(&x.method).is_none() {
                assert!(
                    x.is_error(),
                    "{}: {} is not in bundle A",
                    x.context,
                    x.method
                );
            }
        }
    }
}
