//! The two masks used when a line is held against a reference file: the values of a few
//! members are written as the mask text, and every other byte of the line stays as it is
//! (`hbs_wire.md` 8 and 9.3; plan 5, rule 7).

use std::ops::Range;

use crate::common::WireError;
use crate::json::{self, Kind, Node};
use crate::record::MASK;

/// `params.host.version` of an `initialize` request and `result.adapter.version` of a reply
/// whose `result.adapter` is an object with a `version`; `params.artifact_dir` of the three
/// requests that carry the place of a call's artifacts (bundle E).
pub(crate) fn transcript_line(line: &str) -> Result<String, WireError> {
    let node = json::read(line)?;
    let mut targets = Vec::new();
    let method = member(&node, "method").and_then(|method| method.string("method").ok());
    let is = |names: &[&str]| {
        method
            .as_deref()
            .is_some_and(|method| names.contains(&method))
    };
    if is(&["initialize"]) {
        targets.extend(within(&node, &["params", "host", "version"]));
    }
    if is(&[
        crate::device::Method::DeviceSessionStart.as_str(),
        crate::device::Method::DeviceInvoke.as_str(),
        crate::command::Method::Run.as_str(),
    ]) {
        targets.extend(within(&node, &["params", "artifact_dir"]));
    }
    if let Some(version) = within(&node, &["result", "adapter", "version"]) {
        targets.push(version);
    }
    splice(line, &targets)
}

/// Only contract 33c message shapes participate; arbitrary nested names are not masked.
pub(crate) fn control_line(line: &str) -> Result<String, WireError> {
    use crate::control::Method;

    let node = json::read(line)?;
    let mut targets = Vec::new();
    let method = member(&node, "method")
        .and_then(|value| value.string("method").ok())
        .and_then(|text| Method::parse(&text));
    if let Some(params) = member(&node, "params") {
        match method {
            Some(Method::Initialize) => targets.extend(within(params, &["client", "version"])),
            Some(
                which @ (Method::Start | Method::DebugStart | Method::Connect | Method::Inspect),
            ) => {
                let params = if which == Method::DebugStart {
                    member(params, "start")
                } else {
                    Some(params)
                };
                let Some(params) = params else {
                    return splice(line, &targets);
                };
                let keys: &[&str] = if matches!(which, Method::Start | Method::DebugStart) {
                    targets.extend(member(params, "output_parent"));
                    // P2-C (ADR 0058): a run suite's file names a file of this PC, as a test
                    // does.
                    targets.extend(within(params, &["suite", "path"]));
                    // FX-START: an image override names a file of this PC, as a test does.
                    &["tests", "profile_chain", "images"]
                } else {
                    targets.extend(within(params, &["bench", "path"]));
                    // P2-C (ADR 0057): the local layer names a file of this PC as the bench does.
                    targets.extend(within(params, &["bench_local", "path"]));
                    &["profile_chain"]
                };
                for key in keys {
                    if let Some(Node {
                        kind: Kind::Array(inputs),
                        ..
                    }) = member(params, key)
                    {
                        targets.extend(inputs.iter().filter_map(|input| member(input, "path")));
                    }
                }
            }
            // FX-SAFE: the bench file a recovery names, as in a preflight (`hbs_wire.md` 29.1).
            Some(Method::Recover) => targets.extend(within(params, &["bench", "path"])),
            Some(
                Method::Stop
                | Method::Credit
                | Method::DebugControl
                | Method::DebugChanged
                | Method::DebugInspection
                // FX-ASK2: the run a person is asked in, answers in and is no longer asked in.
                | Method::PersonAsked
                | Method::PersonAnswer
                | Method::PersonEnded
                | Method::RunMonitorChanged
                | Method::RunMonitorCredit,
            ) => targets.extend(member(params, "run")),
            Some(Method::Progress) => {
                targets.extend(member(params, "run"));
            }
            Some(Method::Finished) => {
                targets.extend(member(params, "run"));
                targets.extend(member(params, "directory"));
            }
            Some(Method::Manual) => {
                targets.extend(within(params, &["idle", "output_parent"]));
                targets.extend(within(params, &["halted", "run"]));
            }
            Some(Method::ManagePack) => {
                for key in ["folder", "project", "interpreter"] {
                    targets.extend(member(params, key));
                }
                targets.extend(within(params, &["revoke", "interpreter"]));
            }
            _ => {}
        }
    }
    if let Some(result) = member(&node, "result") {
        targets.extend(within(result, &["engine", "version"]));
        if ["session", "number", "outcome"]
            .iter()
            .all(|key| member(result, key).is_some())
        {
            targets.extend(member(result, "directory"));
        }
        if ["pin", "state", "place"]
            .iter()
            .all(|key| member(result, key).is_some())
        {
            targets.extend(member(result, "folder"));
            targets.extend(within(result, &["grant", "interpreter"]));
        }
        let status = member(result, "status").and_then(|value| value.string("status").ok());
        match status.as_deref() {
            Some("started") => {
                for key in ["run", "started_utc", "directory"] {
                    targets.extend(member(result, key));
                }
            }
            Some("not_started") => {
                let kind = member(result, "kind").and_then(|value| value.string("kind").ok());
                match kind.as_deref() {
                    Some("digest_mismatch" | "load") => {
                        targets.extend(within(result, &["data", "path"]));
                    }
                    Some("busy") => targets.extend(within(result, &["data", "run"])),
                    _ => {}
                }
            }
            _ => {}
        }
    }
    splice(line, &targets)
}

/// `tool.version`, `run`, `started_utc` and every `inputs[].path` of a header line.
pub(crate) fn header_line(line: &str) -> Result<String, WireError> {
    let node = json::read(line)?;
    let mut targets = Vec::new();
    let header = member(&node, "k")
        .and_then(|kind| kind.string("k").ok())
        .is_some_and(|kind| kind == "header");
    if header {
        targets.extend(within(&node, &["tool", "version"]));
        targets.extend(member(&node, "run"));
        targets.extend(member(&node, "started_utc"));
        if let Some(Node {
            kind: Kind::Array(inputs),
            ..
        }) = member(&node, "inputs")
        {
            targets.extend(inputs.iter().filter_map(|input| member(input, "path")));
            targets.extend(inputs.iter().filter_map(|input| member(input, "path_kind")));
        }
    }
    splice(line, &targets)
}

/// The value of the member `key` of an object.
fn member<'n, 'a>(node: &'n Node<'a>, key: &str) -> Option<&'n Node<'a>> {
    match &node.kind {
        Kind::Object(members) => members
            .iter()
            .find(|member| member.key == key)
            .map(|member| &member.value),
        _ => None,
    }
}

/// The value at a path of member keys.
fn within<'n, 'a>(node: &'n Node<'a>, keys: &[&str]) -> Option<&'n Node<'a>> {
    keys.iter().try_fold(node, |node, key| member(node, key))
}

/// The line with the text of each target replaced by the mask.
fn splice(line: &str, targets: &[&Node<'_>]) -> Result<String, WireError> {
    // A node is always a slice of the line it was read from; a target that is not one cannot
    // be placed, and nothing is guessed.
    let mut spans = targets
        .iter()
        .map(|target| span_in(line, target.text()))
        .collect::<Option<Vec<_>>>()
        .ok_or(WireError::NotObject)?;
    spans.sort_by_key(|span| span.start);
    let mask = json::escaped(MASK);
    let mut out = String::with_capacity(line.len());
    let mut at = 0;
    for span in spans {
        out.push_str(line.get(at..span.start).ok_or(WireError::NotObject)?);
        out.push_str(&mask);
        at = span.end;
    }
    out.push_str(line.get(at..).ok_or(WireError::NotObject)?);
    Ok(out)
}

/// Where `inner`, a slice of `outer`, lies in it.
fn span_in(outer: &str, inner: &str) -> Option<Range<usize>> {
    let start = inner.as_ptr().addr().checked_sub(outer.as_ptr().addr())?;
    let end = start.checked_add(inner.len())?;
    (end <= outer.len()).then_some(start..end)
}
