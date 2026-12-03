//! Wire output of the same static plan that supplies the Studio cards.
use super::{Snapshot, mcp::Fault};
use hbs_plan::step_slot::PlannedAnchor;
use hbs_plan::{
    Count, Length, LengthUnknown, MarkMode, Plan, Projected, ProjectedKind, ProjectedMark,
    ProjectedSlot, ProjectedWindow, WindowAnchor,
};
use hbs_text::TextDocument;
use serde_json::{Value, json};

fn length(value: Length) -> Value {
    match value {
        Length::Known(n) => json!({"nanoseconds":n.0}),
        Length::Unknown(why) => match why {
            LengthUnknown::Action => json!({"unknown":"action"}),
            LengthUnknown::Until => json!({"unknown":"until"}),
            LengthUnknown::Slot(slot) => json!({"unknown":"slot","slot":slot.0}),
            // FX-ASK2: a person line ends when the person answers.
            LengthUnknown::Person => json!({"unknown":"person"}),
        },
    }
}
fn mark(m: &ProjectedMark) -> Value {
    let mode = match m.mode {
        MarkMode::Always => json!({"kind":"always"}),
        MarkMode::Never => json!({"kind":"never"}),
        MarkMode::Let { slot } => json!({"kind":"let","slot":slot.0}),
        MarkMode::Expect { hold } => json!({"kind":"expect","hold":hold.map(length)}),
        // ADR 0067: the k-th line of an ordered expectation, and an end read.
        MarkMode::Ordered { ordinal } => json!({"kind":"ordered","ordinal":ordinal}),
        MarkMode::EndRead => json!({"kind":"end_read"}),
    };
    json!({"line":m.step.line,"mode":mode})
}
fn window(w: &ProjectedWindow) -> Value {
    let anchor = match w.anchor {
        WindowAnchor::Action => "action",
        WindowAnchor::Block => "block",
        WindowAnchor::Call => "call",
    };
    json!({"line":w.step.line,"anchor":anchor,"delay":w.delay.map(length),"length":length(w.length),"full":w.full,"marks":w.marks.iter().map(mark).collect::<Vec<_>>()})
}
/// The slot of a step (ADR 0067): its length, the plan's anchor, its start in its chain and its
/// marks.
fn step_slot(s: &ProjectedSlot) -> Value {
    let anchor = match s.anchor {
        PlannedAnchor::Start => "start",
        PlannedAnchor::Grid => "grid",
    };
    json!({"length":length(s.length),"anchor":anchor,"from":length(s.from),"marks":s.marks.iter().map(mark).collect::<Vec<_>>()})
}
fn windows(ws: &[ProjectedWindow]) -> Vec<Value> {
    ws.iter().map(window).collect()
}
fn parts(nodes: &[Projected]) -> Vec<Value> {
    nodes.iter().map(|p|{let item=match &p.kind{
 ProjectedKind::Wait{length:l}=>json!({"kind":"wait","length":length(*l)}),
 ProjectedKind::WaitUntil{length:l,timeout}=>json!({"kind":"wait_until","length":length(*l),"timeout":length(*timeout)}),
 ProjectedKind::Action(a)=>json!({"kind":"action","role":a.role.as_str(),"verb":a.verb.as_str(),"vendor":a.vendor.as_ref().map(|n|n.as_str()),"length":length(a.length),"windows":windows(&a.windows)}),
 ProjectedKind::Check=>json!({"kind":"check"}),ProjectedKind::Let{slot}=>json!({"kind":"let","slot":slot.0}),
 ProjectedKind::Ask{length:l}=>json!({"kind":"ask","length":length(*l)}),
 ProjectedKind::Operator{length:l}=>json!({"kind":"operator","length":length(*l)}),
 ProjectedKind::Start(s)=>json!({"kind":"start","role":s.role.as_str(),"stream":s.stream.as_str(),"slot":s.slot.0,"windows":windows(&s.windows)}),
 ProjectedKind::Stop{slot}=>json!({"kind":"stop","slot":slot.0}),ProjectedKind::Attach{slot}=>json!({"kind":"attach","slot":slot.0}),
 ProjectedKind::Window(w)=>json!({"kind":"window","window":window(w)}),
 ProjectedKind::Step{title,slot,parts:children}=>json!({"kind":"step","title":title,"slot":slot.as_ref().map(step_slot),"parts":parts(children)}),
 ProjectedKind::Call(c)=>json!({"kind":"call","name":c.name.as_str(),"parts":parts(&c.parts),"windows":windows(&c.windows)}),
 ProjectedKind::Repeat{count,parts:children}=>{let count=match count{Count::Known(n)=>json!(n),Count::Slot(s)=>json!({"slot":s.0})};json!({"kind":"repeat","count":count,"parts":parts(children)})},
 ProjectedKind::ForEach{slot,values,parts:children}=>json!({"kind":"for_each","slot":slot.0,"count":values.len(),"parts":parts(children)}),
 _=>json!({"kind":"unknown"}),
 };json!({"line":p.step.line,"range":[p.source.range.start,p.source.range.end],"item":item})}).collect()
}
pub fn response(
    s: &Snapshot,
    unavailable: &[String],
    doc: &TextDocument,
    plan: &Plan,
    source: &hbs_schema::Digest,
    include_plan: bool,
) -> Result<String, Fault> {
    let diagnostics:Vec<_>=plan.diagnostics().iter().map(|d|json!({"severity":d.severity.as_str(),"layer":d.layer.as_str(),"kind":d.kind.0,"range":[d.range.start,d.range.end],"excerpt":doc.text(d.range)})).collect();
    let mut body = json!({"source_digest":source.as_str(),"registry_digest":s.registry_digest,"registry_generation":s.registry_generation,"selected_profile":s.selected_profile,"diagnostics":diagnostics,"unavailable":unavailable});
    if include_plan {
        let projection = hbs_plan::project(plan, 0).map_err(|e| match e {
            hbs_plan::ProjectionError::FileUnknown { file } => {
                Fault::new(-32603, "unknown_file").detail(json!(file))
            }
            hbs_plan::ProjectionError::InvalidValue { source } => {
                Fault::new(-32603, "invalid_plan_value").detail(json!([
                    source.file,
                    source.range.start,
                    source.range.end
                ]))
            }
        })?;
        let tests:Vec<_>=projection.tests.iter().map(|t|json!({"title":t.title,"line":t.step.line,"skipped":t.skip.as_ref().map(|s|s.as_str()),"watches":t.watches.iter().map(mark).collect::<Vec<_>>(),"setup":parts(&t.setup),"body":parts(&t.body),"teardown":parts(&t.teardown)})).collect();
        body["plan"] = json!(hbs_plan::render(plan));
        body["timeline"] = json!({"setup":parts(&projection.setup),"tests":tests,"teardown":parts(&projection.teardown)});
    }
    serde_json::to_string(&body).map_err(|_| Fault::new(-32603, "calculation_encoding"))
}
