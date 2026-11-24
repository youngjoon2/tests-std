use hbs_plan::{DutInput, Listed, PlanInput, SourceFile};
use hbs_text::TextDocument;
use hbs_wire::knowledge::{Bindings, Snapshot, calculation, mcp::Fault};
use serde_json::json;

const TEXT_BYTES: usize = 2_097_152;
const LINE_BYTES: usize = 65_536;

pub(super) fn query(
    s: &Snapshot,
    b: &Bindings,
    text: &str,
    include_plan: bool,
) -> Result<String, Fault> {
    if text.len() > TEXT_BYTES {
        return Err(Fault::new(-32013, "Test text exceeds byte limit").detail(json!(TEXT_BYTES)));
    }
    let doc = TextDocument::parse(text.as_bytes())
        .map_err(|e| Fault::invalid().detail(json!(format!("{e:?}"))))?;
    if let Some(line) = doc
        .lines()
        .iter()
        .find(|l| l.content.end - l.content.start > LINE_BYTES)
    {
        return Err(Fault::new(-32013, "Test line exceeds byte limit")
            .detail(json!([line.number, LINE_BYTES])));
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
            reason: "Profile outside this conversation snapshot".into(),
        })
        .collect::<Vec<_>>();
    let plan = hbs_plan::build(&PlanInput {
        files: &files,
        registry: &b.registry,
        dut,
        listed: &listed,
        pack_groups: &[],
    });
    calculation::response(s, &b.unavailable, &doc, &plan, &source, include_plan)
}
