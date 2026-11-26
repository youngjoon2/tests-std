//! A step of a test attached on its own (FR-GAP-18, UC-6.2 flow 1, package FX-AI).
//!
//! The person picks a step in the source view or the steps view (the shared selection). The
//! agent's copy holds one first line that says where the bytes come from (the file, its lines,
//! the test and the step, and the digest of the document they were read in), then the step's
//! bytes as they are. When the turn ends the host puts the lines under that first line back in
//! the step's place, so the review is of the whole document, step by step, as for a whole file
//! (contract 42). The user's document is never written here.

use crate::proposal::ReviewRefusal;
use hbs_agent::Proposal;
use hbs_script::{Node, NodeKind};
use hbs_text::{ByteRange, LineEnding, LineId, TextDocument};
use std::sync::Arc;

/// Where a picked step is in its document: the test it is in, its own title, its lines and its
/// bytes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StepRange {
    /// The title of the test the step is in, as written.
    pub test: Arc<str>,
    /// The step's title, as written; `None` for a `step` line without one.
    pub step: Option<Arc<str>>,
    /// The step's `step` line.
    pub line: LineId,
    /// The first and the last line of its bytes, counted from 1.
    pub first: u32,
    pub last: u32,
    /// Its bytes: the comments that belong to its `step` line, its lines and the ending of its
    /// last line (`hbs_script::review_blocks`).
    pub range: ByteRange,
}

/// What a block of the script is, for the titles of a step and of its test.
enum Block {
    Test(Arc<str>),
    Step(Option<Arc<str>>),
}

/// The tests and steps of `nodes`, by their line. A script is at most `hbs_script::MAX_DEPTH`
/// deep, so the walk is too.
fn blocks(nodes: &[Node], out: &mut Vec<(LineId, Block)>) {
    for node in nodes {
        match &node.kind {
            NodeKind::Test(title) => {
                out.push((node.line, Block::Test(title.value.as_str().into())))
            }
            NodeKind::Step(title) => out.push((
                node.line,
                Block::Step(title.as_ref().map(|t| t.value.as_str().into())),
            )),
            _ => {}
        }
        blocks(&node.children, out);
    }
}

/// The step that holds `line` of `document`: the innermost `step` block whose bytes hold the
/// line, in a test. `None` when the line is in no step of a test, or is not a line of
/// `document`. It parses the document, so it runs off the foreground.
pub fn step_at(document: &TextDocument, line: LineId) -> Option<StepRange> {
    let at = document.line(line)?.content.start;
    let script = hbs_script::parse(document);
    let mut kinds = Vec::new();
    blocks(&script.nodes, &mut kinds);
    let kind = |id: LineId| kinds.iter().find(|(l, _)| *l == id).map(|(_, k)| k);
    let spans = hbs_script::review_blocks(document, &script);
    let holds = |r: &ByteRange, start: usize, end: usize| r.start <= start && end <= r.end;
    let (step_line, range) = spans
        .iter()
        .filter(|(id, r)| matches!(kind(*id), Some(Block::Step(_))) && holds(r, at, at + 1))
        .min_by_key(|(_, r)| r.end - r.start)?;
    let test = spans
        .iter()
        .filter(|(_, r)| holds(r, range.start, range.end))
        .filter_map(|(id, r)| match kind(*id) {
            Some(Block::Test(title)) => Some((title, r)),
            _ => None,
        })
        .min_by_key(|(_, r)| r.end - r.start)?
        .0
        .clone();
    let Some(Block::Step(step)) = kind(*step_line) else {
        return None;
    };
    let lines = document.lines();
    let number = |offset: usize| {
        let index = lines.partition_point(|l| l.range.end <= offset);
        u32::try_from(lines.get(index)?.number).ok()
    };
    Some(StepRange {
        test,
        step: step.clone(),
        line: *step_line,
        first: number(range.start)?,
        last: number(range.end.checked_sub(1)?)?,
        range: *range,
    })
}

/// The name of the copy of `range` of the file `name`: `<stem>.lines-<first>-<last><.ext>`, so
/// that the agent sees which lines it holds and the copy does not take the whole file's name.
pub fn copy_name(name: &str, range: &StepRange) -> String {
    let (stem, ext) = match name.rfind('.') {
        Some(dot) if dot > 0 => name.split_at(dot),
        _ => (name, ""),
    };
    format!("{stem}.lines-{}-{}{ext}", range.first, range.last)
}

/// A step's copy and the document it was cut from.
#[derive(Clone, Debug)]
pub struct StepAttachment {
    pub original: Arc<TextDocument>,
    pub copy: Arc<TextDocument>,
    pub range: StepRange,
    /// The bytes of the copy's first line, with its ending.
    header: Arc<str>,
}

impl StepAttachment {
    /// The copy of `range` of `original`, the file `name`: the first line, then the step's
    /// bytes. The first line is a comment of the script, in English for the agent:
    ///
    /// `# hbstudio: lines <first>-<last> of <name> (test <title>, step <title>), base
    /// <digest of original>. The lines below this one take the place of those lines. Keep this
    /// line as it is.`
    ///
    /// It ends as the step's first line ends (LF when that line has no ending).
    pub fn new(
        original: Arc<TextDocument>,
        range: StepRange,
        name: &str,
    ) -> Result<Self, ReviewRefusal> {
        let body = original
            .as_bytes()
            .get(range.range.start..range.range.end)
            .ok_or(ReviewRefusal::InvalidRange)?;
        let lines = original.lines();
        let ending = match lines
            .get(lines.partition_point(|l| l.range.end <= range.range.start))
            .map(|l| l.ending)
        {
            Some(LineEnding::CrLf) => "\r\n",
            _ => "\n",
        };
        let step = match &range.step {
            Some(title) => format!("step {title}"),
            None => "untitled step".to_owned(),
        };
        let header: Arc<str> = format!(
            "# hbstudio: lines {}-{} of {name} (test {}, {step}), base {}. The lines below this one take the place of those lines. Keep this line as it is.{ending}",
            range.first,
            range.last,
            range.test,
            crate::proposal::digest(&original).as_str(),
        )
        .into();
        let mut bytes = header.as_bytes().to_vec();
        bytes.extend_from_slice(body);
        let copy = TextDocument::parse(&bytes).map_err(|_| ReviewRefusal::InvalidRange)?;
        Ok(Self {
            original,
            copy: Arc::new(copy),
            range,
            header,
        })
    }

    /// The whole document `edited` (the agent's copy) proposes: the original with the bytes
    /// under the copy's first line in the step's place. Those bytes are lines: when the step
    /// ended with a line ending and they do not, the step's last ending closes them, so that the
    /// line after the step stays a line of its own. A copy whose first line changed is refused
    /// (`사본의 step 범위 첫 줄이 바뀜`), and nothing is put back.
    pub fn merge(&self, edited: &TextDocument) -> Result<Arc<TextDocument>, ReviewRefusal> {
        let body = edited
            .as_bytes()
            .strip_prefix(self.header.as_bytes())
            .ok_or_else(header_changed)?;
        let base = self.original.as_bytes();
        let range = self.range.range;
        let ended = base[..range.end].ends_with(b"\n");
        let mut bytes = Vec::with_capacity(base.len() - (range.end - range.start) + body.len() + 2);
        bytes.extend_from_slice(&base[..range.start]);
        bytes.extend_from_slice(body);
        if ended && !body.is_empty() && !body.ends_with(b"\n") {
            bytes.extend_from_slice(if base[..range.end].ends_with(b"\r\n") {
                b"\r\n"
            } else {
                b"\n"
            });
        }
        bytes.extend_from_slice(&base[range.end..]);
        TextDocument::parse(&bytes)
            .map(Arc::new)
            .map_err(|_| ReviewRefusal::InvalidRange)
    }

    /// The copy of the same step that holds `whole`, a document of the original with changes
    /// only in the step's place (the copy an earlier turn left, as the review keeps it, package
    /// FX-AI2): the same first line, then the bytes of `whole` between the original's bytes
    /// before the step and those after it. [`merge`](Self::merge) of that copy is `whole`
    /// again. A document that changed outside the step is refused
    /// (`step 범위 밖이 바뀐 사본`), as is one whose ends overlap.
    pub fn continued(&self, whole: &TextDocument) -> Result<Self, ReviewRefusal> {
        let base = self.original.as_bytes();
        let range = self.range.range;
        let (before, after) = (&base[..range.start], &base[range.end..]);
        let bytes = whole.as_bytes();
        if bytes.len() < before.len() + after.len()
            || !bytes.starts_with(before)
            || !bytes.ends_with(after)
        {
            return Err(ReviewRefusal::Explained(
                crate::Caption::new(
                    "Copy changed outside the step range",
                    "step 범위 밖이 바뀐 사본",
                ),
                String::new(),
            ));
        }
        let mut copy = self.header.as_bytes().to_vec();
        copy.extend_from_slice(&bytes[before.len()..bytes.len() - after.len()]);
        let copy = TextDocument::parse(&copy).map_err(|_| ReviewRefusal::InvalidRange)?;
        Ok(Self {
            original: self.original.clone(),
            copy: Arc::new(copy),
            range: self.range.clone(),
            header: self.header.clone(),
        })
    }

    /// `proposal`, a proposal of the copy, as a proposal of the whole document: the original as
    /// its base and [`merge`](Self::merge) of its target. A proposal of other bytes than this
    /// copy is `Stale`.
    pub fn whole(&self, proposal: Proposal) -> Result<Proposal, ReviewRefusal> {
        if proposal.base.as_bytes() != self.copy.as_bytes() {
            return Err(ReviewRefusal::Stale);
        }
        Ok(Proposal {
            id: proposal.id,
            base_revision: proposal.base_revision,
            base: self.original.clone(),
            target: self.merge(&proposal.target)?,
        })
    }
}

fn header_changed() -> ReviewRefusal {
    ReviewRefusal::Explained(
        crate::Caption::new(
            "The first line of the step range copy changed",
            "사본의 step 범위 첫 줄이 바뀜",
        ),
        String::new(),
    )
}

#[cfg(test)]
mod tests;
