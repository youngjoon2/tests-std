use hbs_plan::{DutInput, Listed, LocalizedText, Plan, PlanInput, SourceFile};
use hbs_text::TextDocument;
use hbs_wire::knowledge::{Bindings, Snapshot, calculation, mcp::Fault};
use serde_json::json;

// Limit for one decoded tool argument inside a contract-10 frame.
const TEXT_BYTES: usize = hbs_rpc::MAX_LINE_BYTES / 2;
use hbs_files::TEXT_INPUT_LINE_MAX;
use hbs_wire::knowledge::mcp;
pub(super) fn query(
    s: &Snapshot,
    b: &Bindings,
    text: &str,
    include_plan: bool,
) -> Result<serde_json::Value, Fault> {
    if text.len() > TEXT_BYTES {
        return Ok(mcp::tool_error(
            "text_byte_limit",
            json!([text.len(), TEXT_BYTES]),
        ));
    }
    let doc = match TextDocument::parse(text.as_bytes()) {
        Ok(doc) => doc,
        Err(hbs_text::TextError::InvalidUtf8 {
            valid_up_to,
            error_len,
        }) => {
            return Ok(mcp::tool_error(
                "invalid_utf8",
                json!([valid_up_to, error_len]),
            ));
        }
    };
    if let Some(line) = doc
        .lines()
        .iter()
        .find(|l| l.content.end - l.content.start > TEXT_INPUT_LINE_MAX)
    {
        return Ok(mcp::tool_error(
            "line_byte_limit",
            json!([line.number, TEXT_INPUT_LINE_MAX]),
        ));
    }
    let source = hbs_files::digest(text.as_bytes());
    let script = hbs_script::parse(&doc);
    let plan = plan_of(b, &SourceFile::new(&doc, &script, &source));
    Ok(
        match calculation::response(s, &b.unavailable, &doc, &plan, &source, include_plan) {
            Ok(text) => mcp::content(text),
            Err(fault) => mcp::tool_error(fault.message, fault.detail),
        },
    )
}

/// The plan of the one test file `file` on the snapshot's declarations: its registry and its
/// selected profile, without procedure files or other files (contract 41). Every other profile a
/// `duts` line names is outside the snapshot: the plan says it could not be read, with why in
/// both languages (FX-CLEAN, FR judgment 96 on the FX-CLI5 request 2).
fn plan_of(b: &Bindings, file: &SourceFile<'_>) -> Plan {
    let dut = b.profile.as_ref().map(|profile| DutInput {
        profile,
        procedures: None,
    });
    let listed = hbs_plan::listed_profiles(file.script)
        .into_iter()
        .filter(|name| b.profile.as_ref().is_none_or(|p| p.name != *name))
        .map(|name| Listed::NotLoaded {
            name,
            reason: outside_snapshot(),
        })
        .collect::<Vec<_>>();
    hbs_plan::build(&PlanInput {
        files: std::slice::from_ref(file),
        registry: &b.registry,
        dut,
        listed: &listed,
        pack_groups: &[],
    })
}

/// Why a profile other than the selected one is not read: the snapshot holds the selected
/// profile's declarations only.
fn outside_snapshot() -> LocalizedText {
    LocalizedText {
        english: "the snapshot holds only the selected profile".to_owned(),
        korean: "스냅샷에는 고른 프로필만 있다".to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hbs_schema::language::Language;

    /// FX-CLEAN (FR judgment 96 on the FX-CLI5 request 2): a profile a `duts` line names that the
    /// snapshot does not hold is `dut-profile-unreadable` on its name, and its reason is in each
    /// language in the sentence of that language. The reply of `check` and `plan` carries no
    /// sentence (contract 41), so the plan is looked at here. Catches the one text
    /// `profile_outside_snapshot` of before FX-CLEAN in the sentences of both languages.
    #[test]
    fn a_profile_outside_the_snapshot_is_said_in_each_language() {
        let bindings = Bindings {
            registry: hbs_catalog::fixtures::std_registry(),
            profile: Some(hbs_bench::fixtures::dut_ecu_a()),
            unavailable: Vec::new(),
        };
        let doc =
            TextDocument::parse(b"uses supply main\ntest Family\n  duts ecu_a ecu_b\n  main.off\n")
                .unwrap();
        let script = hbs_script::parse(&doc);
        let source = hbs_files::digest(doc.as_bytes());
        let plan = plan_of(&bindings, &SourceFile::new(&doc, &script, &source));
        let [found] = plan.diagnostics() else {
            panic!("{:?}", plan.diagnostics());
        };
        assert_eq!(found.kind.0, "dut-profile-unreadable");
        assert_eq!(doc.text(found.range), Some("ecu_b"));
        assert_eq!(
            found.message_in(Language::English),
            "DUT profile ecu_b: could not read it: the snapshot holds only the selected profile. The test runs on the other profiles of this line."
        );
        assert_eq!(
            found.message_in(Language::Korean),
            "DUT 프로필 `ecu_b`을 읽지 못했다: 스냅샷에는 고른 프로필만 있다. 이 테스트는 이 줄의 다른 프로필로 돈다."
        );
    }
}
