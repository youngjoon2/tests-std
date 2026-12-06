mod calc_g;
mod editing;
mod ime;
mod language_change;
mod state;
mod values;

use crate::support::Harness;
use gpui::TestAppContext;
use hbs_plan::{FormAnswer as PlanAnswer, WrittenArgument};
use hbs_schema::Spanned;
use hbs_text::{ByteRange, LineId, TextDocument};
use hbs_view_command::{CommandServices, CommandView, create_command};
use hbs_workspace::fixtures::projection as given;
use hbs_workspace::{AnalysisKey, DocumentAnalysis, FormAnswer, Now};
use std::sync::Arc;

fn open(cx: &mut TestAppContext, bytes: &[u8]) -> Harness<CommandView> {
    Harness::open(cx, bytes, |_, services, appearance, window, cx| {
        create_command(
            CommandServices::new(services.documents, services.navigator, services.analysis),
            appearance,
            0,
            window,
            cx,
        )
    })
}
fn now(key: AnalysisKey) -> Now {
    Now {
        revision: key.revision,
        registry: key.registry,
        inputs: key.inputs,
        context: key.context,
    }
}
fn analysis(harness: &mut Harness<CommandView>) -> Arc<DocumentAnalysis> {
    let snapshot = harness.snapshot();
    let mut analysis = (*given::projected_analysis(
        &snapshot,
        hbs_plan::Projection {
            file: 0,
            setup: vec![],
            tests: vec![],
            teardown: vec![],
        },
    ))
    .clone();
    analysis.script = Some(Arc::new(hbs_script::parse(&snapshot.text)));
    Arc::new(analysis)
}
fn publish(harness: &mut Harness<CommandView>, value: PlanAnswer) -> Arc<FormAnswer> {
    let analysis = analysis(harness);
    let line = match &value {
        PlanAnswer::Resolved(form) => form.line,
        PlanAnswer::Unresolved { line, .. } => *line,
        PlanAnswer::NotACommand => harness.snapshot().text.lines()[0].id,
    };
    let reply = given::form_reply(given::form_request(1), analysis.key, line, value);
    publish_reply(harness, analysis, reply.clone());
    reply
}
fn publish_reply(
    harness: &mut Harness<CommandView>,
    analysis: Arc<DocumentAnalysis>,
    reply: Arc<FormAnswer>,
) {
    let current = now(reply.key);
    assert!(
        harness
            .update(|view, window, cx| view.set_analysis(Some(analysis), Some(current), window, cx))
            .is_ok()
    );
    assert!(
        harness
            .update(|view, _, cx| view.expect_form(reply.request, reply.key, reply.line, cx))
            .is_ok()
    );
    assert!(
        harness
            .update(|view, window, cx| view.set_form(reply, current, window, cx))
            .is_ok()
    );
    harness.draw();
    for label in ["text:Open argument form", "text:인자 폼 열기"] {
        if let Some(bounds) = harness.cx.debug_bounds(label) {
            harness
                .cx
                .simulate_click(bounds.center(), gpui::Modifiers::none());
            harness.draw();
            break;
        }
    }
}
fn span(document: &TextDocument, text: &str) -> ByteRange {
    let start = match document.as_str().find(text) {
        Some(start) => start,
        None => panic!("missing token {text}"),
    };
    ByteRange {
        start,
        end: start + text.len(),
    }
}
fn form_at(
    mut value: PlanAnswer,
    document: &TextDocument,
    line: LineId,
    arguments: &[(&str, &str)],
) -> PlanAnswer {
    let argument = |name: &str| {
        arguments
            .iter()
            .find(|(candidate, _)| *candidate == name)
            .map(|(_, value)| {
                let token = format!("{name}={value}");
                let range = span(document, &token);
                WrittenArgument {
                    name: Some(Spanned {
                        value: hbs_schema::fixtures::name(name),
                        range: ByteRange {
                            start: range.start,
                            end: range.start + name.len(),
                        },
                    }),
                    value: Spanned {
                        value: (*value).to_owned(),
                        range: ByteRange {
                            start: range.start + name.len() + 1,
                            end: range.end,
                        },
                    },
                }
            })
    };
    match &mut value {
        PlanAnswer::Resolved(form) => {
            form.line = line;
            for field in &mut form.fields {
                field.written = argument(field.name.as_str());
            }
            for extra in &mut form.extra {
                let name = match &extra.name {
                    Some(name) => name.value.as_str(),
                    None => panic!("named fixture extra"),
                };
                *extra = match argument(name) {
                    Some(argument) => argument,
                    None => panic!("missing extra"),
                };
            }
        }
        PlanAnswer::Unresolved {
            line: target,
            arguments: raw,
        } => {
            *target = line;
            *raw = arguments
                .iter()
                .map(|(name, _)| match argument(name) {
                    Some(argument) => argument,
                    None => panic!("missing raw"),
                })
                .collect();
        }
        PlanAnswer::NotACommand => {}
    }
    value
}
