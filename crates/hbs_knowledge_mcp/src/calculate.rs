use hbs_plan::{DutInput, Listed, PlanInput, SourceFile};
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
    let files = [SourceFile::new(&doc, &script, &source)];
    let dut = b.profile.as_ref().map(|profile| DutInput {
        profile,
        procedures: None,
    });
    let listed = hbs_plan::listed_profiles(&script)
        .into_iter()
        .filter(|name| b.profile.as_ref().is_none_or(|p| p.name != *name))
        .map(|name| Listed::NotLoaded {
            name,
            reason: "profile_outside_snapshot".into(),
        })
        .collect::<Vec<_>>();
    let plan = hbs_plan::build(&PlanInput {
        files: &files,
        registry: &b.registry,
        dut,
        listed: &listed,
        pack_groups: &[],
    });
    Ok(
        match calculation::response(s, &b.unavailable, &doc, &plan, &source, include_plan) {
            Ok(text) => mcp::content(text),
            Err(fault) => mcp::tool_error(fault.message, fault.detail),
        },
    )
}
