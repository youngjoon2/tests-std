//! Pure construction of one turn's context from its exact attachment snapshots.
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use hbs_doc::{Document, RowId, Slot, SlotKey, TestCase};
use serde_json::value::RawValue;

use crate::{
    Attachment, AttachmentId, KNOWLEDGE_SERVER_NAME, UNKNOWN_MARKER_PREFIX,
    UNKNOWN_MARKER_SEPARATOR, UNKNOWN_MARKER_SUFFIX,
};

// T062 decision 6, ST-3: bound Studio's generated context; the agent's limit is unknown.
pub const MAX_CONTEXT_BYTES: usize = 64 * 1024;

// T062 decision 5: fixed Korean context, rebuilt for every turn (including no attachments).
const HEADING: &str = "Studio 문맥\n";
// AI-1, AI-4; ux §8.3, §8.7-8: a copy, with only reviewed selections applied.
const COPIES: &str = "붙인 파일은 사용자 파일의 사본입니다. 변경은 사용자가 검토해 고른 구간만 원본 문서에 반영됩니다.\n";
// T062 decision 4; hbs_doc §2; HC-149: physical lines in this turn's snapshot, advisory scope.
const SCOPE_GUIDANCE: &str = "범위는 이번 턴에 붙인 사본의 물리 행 번호(1부터)를 가리키는 안내입니다. 파일 전체가 붙으며, 범위 밖 변경도 제안에 포함됩니다.\n";
// AI-5; document 01 §3; ux §8.5: unknown DUT values are not invented.
const UNKNOWN_BEFORE: &str =
    "ID, payload, 기대값, 관측 시간처럼 모르는 값은 지어내지 말고 그 값 자리에 ";
const UNKNOWN_AFTER: &str = "를 쓰십시오. 예시값을 실제 DUT 값으로 채우지 마십시오.\n";
// Document 01 §5: consult the knowledge source; absence remains unknown.
const KNOWLEDGE_BEFORE: &str = "명령 이름과 허용 키는 ";
const KNOWLEDGE_AFTER: &str =
    " 지식 도구로 확인하십시오. 도구가 알려 주지 않는 것은 미확정으로 두십시오.\n";
// AI-5; document 01 §3: generation does not add equipment initialization/run/Flash.
const NO_EQUIPMENT: &str = "TC에 장비 초기화·실행·Flash를 자동으로 붙이지 마십시오.\n";
// T062 decisions 4-5: relative attachment names and explicit scope for every attachment.
const ATTACHMENTS: &str = "붙인 파일과 범위:\n";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScopeItem {
    TestCase(u64),
    Slot(SlotKey),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PromptScope {
    WholeDocument,
    Selected(Vec<ScopeItem>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AttachmentScope {
    pub id: AttachmentId,
    pub scope: PromptScope,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PromptError {
    DuplicateAttachment(AttachmentId),
    InvalidAttachmentName {
        id: AttachmentId,
        name: String,
    },
    UnknownAttachment(AttachmentId),
    DuplicateScope(AttachmentId),
    MissingScope(AttachmentId),
    EmptySelection(AttachmentId),
    UnknownTestCase {
        id: AttachmentId,
        tc: u64,
    },
    UnknownSlot {
        id: AttachmentId,
        slot: SlotKey,
    },
    DuplicateItem {
        id: AttachmentId,
        item: ScopeItem,
    },
    OverlappingItems {
        id: AttachmentId,
        slot: SlotKey,
    },
    /// A document invariant was not satisfied; no row is silently omitted.
    MissingRow {
        id: AttachmentId,
        row: RowId,
    },
    ContextTooLarge {
        size: usize,
        limit: usize,
    },
    Encoding(String),
}

impl fmt::Display for PromptError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "prompt context rejected: {self:?}")
    }
}
impl std::error::Error for PromptError {}

/// The prompt and the attachments it describes cannot be replaced independently.
/// Construction performs no IO, process access, or mutation of the documents.
#[derive(Debug)]
pub struct PreparedPrompt {
    attachments: Vec<Attachment>,
    context: String,
    blocks: Vec<Box<RawValue>>,
}

impl PreparedPrompt {
    pub fn new(
        attachments: Vec<Attachment>,
        scopes: &[AttachmentScope],
        message: &str,
    ) -> Result<Self, PromptError> {
        let mut ids = BTreeSet::new();
        for attachment in &attachments {
            if !ids.insert(attachment.id) {
                return Err(PromptError::DuplicateAttachment(attachment.id));
            }
            if !crate::filesystem::valid_name(&attachment.name) {
                return Err(PromptError::InvalidAttachmentName {
                    id: attachment.id,
                    name: attachment.name.clone(),
                });
            }
        }
        let mut by_id = BTreeMap::new();
        for scope in scopes {
            if !ids.contains(&scope.id) {
                return Err(PromptError::UnknownAttachment(scope.id));
            }
            if by_id.insert(scope.id, &scope.scope).is_some() {
                return Err(PromptError::DuplicateScope(scope.id));
            }
        }
        let mut context = Context::new()?;
        if attachments.is_empty() {
            context.push("없음\n")?;
        }
        for attachment in &attachments {
            let scope = by_id
                .get(&attachment.id)
                .ok_or(PromptError::MissingScope(attachment.id))?;
            // JSON string quoting keeps the exact relative name unambiguous.
            let name = serde_json::to_string(&attachment.name)
                .map_err(|error| PromptError::Encoding(error.to_string()))?;
            context.push("- 파일: ")?;
            context.push(&name)?;
            match scope {
                PromptScope::WholeDocument => context.push("\n  범위: 문서 전체\n")?,
                PromptScope::Selected(items) => {
                    validate_items(attachment, items)?;
                    context.push("\n  범위:\n")?;
                    // T062 v2 permits one pass over existing TC/slot indexes.
                    // Whole-document attachments never traverse rows or source text;
                    // selected scopes never infer membership from raw CSV text.
                    let requested_cases: BTreeSet<_> = items
                        .iter()
                        .map(|item| match item {
                            ScopeItem::TestCase(tc) => *tc,
                            ScopeItem::Slot(slot) => slot.tc,
                        })
                        .collect();
                    let cases: BTreeMap<_, _> = attachment
                        .document
                        .test_cases()
                        .iter()
                        .filter(|case| requested_cases.contains(&case.number))
                        .map(|case| {
                            (
                                case.number,
                                IndexedCase {
                                    case,
                                    slots: case
                                        .slots
                                        .iter()
                                        .map(|slot| (slot.sequence, slot))
                                        .collect(),
                                },
                            )
                        })
                        .collect();
                    for &item in items {
                        render_item(&mut context, attachment, &cases, item)?;
                    }
                }
            }
        }
        let context = context.text;
        // ACP v1 excerpt §2.2/§4 and T062 decision 5: two text blocks, in this order.
        let blocks = vec![text_block(&context)?, text_block(message)?];
        Ok(Self {
            attachments,
            context,
            blocks,
        })
    }

    pub fn context(&self) -> &str {
        &self.context
    }

    pub fn blocks(&self) -> &[Box<RawValue>] {
        &self.blocks
    }

    pub fn attachments(&self) -> &[Attachment] {
        &self.attachments
    }

    pub(crate) fn into_parts(self) -> (Vec<Attachment>, Vec<Box<RawValue>>) {
        (self.attachments, self.blocks)
    }
}

fn text_block(text: &str) -> Result<Box<RawValue>, PromptError> {
    serde_json::value::to_raw_value(&serde_json::json!({"type": "text", "text": text}))
        .map_err(|error| PromptError::Encoding(error.to_string()))
}

struct Context {
    text: String,
}

impl Context {
    fn new() -> Result<Self, PromptError> {
        let mut result = Self {
            text: String::new(),
        };
        for part in [
            HEADING,
            COPIES,
            SCOPE_GUIDANCE,
            UNKNOWN_BEFORE,
            UNKNOWN_MARKER_PREFIX,
            UNKNOWN_MARKER_SEPARATOR,
            " <이유>",
            UNKNOWN_MARKER_SUFFIX,
            UNKNOWN_AFTER,
            KNOWLEDGE_BEFORE,
            KNOWLEDGE_SERVER_NAME,
            KNOWLEDGE_AFTER,
            NO_EQUIPMENT,
            ATTACHMENTS,
        ] {
            result.push(part)?;
        }
        Ok(result)
    }

    fn push(&mut self, value: &str) -> Result<(), PromptError> {
        let size = self.text.len().saturating_add(value.len());
        if size > MAX_CONTEXT_BYTES {
            return Err(PromptError::ContextTooLarge {
                size,
                limit: MAX_CONTEXT_BYTES,
            });
        }
        self.text.push_str(value);
        Ok(())
    }
}

fn validate_items(attachment: &Attachment, items: &[ScopeItem]) -> Result<(), PromptError> {
    let id = attachment.id;
    if items.is_empty() {
        return Err(PromptError::EmptySelection(id));
    }
    let mut cases = BTreeSet::new();
    let mut slots = BTreeSet::new();
    for &item in items {
        let inserted = match item {
            ScopeItem::TestCase(tc) => cases.insert(tc),
            ScopeItem::Slot(slot) => slots.insert((slot.tc, slot.sequence)),
        };
        if !inserted {
            return Err(PromptError::DuplicateItem { id, item });
        }
    }
    for (tc, sequence) in slots {
        if cases.contains(&tc) {
            return Err(PromptError::OverlappingItems {
                id,
                slot: SlotKey { tc, sequence },
            });
        }
    }
    Ok(())
}

struct IndexedCase<'a> {
    case: &'a TestCase,
    slots: BTreeMap<u64, &'a Slot>,
}

fn render_item(
    context: &mut Context,
    attachment: &Attachment,
    cases: &BTreeMap<u64, IndexedCase<'_>>,
    item: ScopeItem,
) -> Result<(), PromptError> {
    let id = attachment.id;
    let tc = match item {
        ScopeItem::TestCase(tc) => tc,
        ScopeItem::Slot(slot) => slot.tc,
    };
    let case = cases.get(&tc).ok_or(match item {
        ScopeItem::TestCase(_) => PromptError::UnknownTestCase { id, tc },
        ScopeItem::Slot(slot) => PromptError::UnknownSlot { id, slot },
    })?;
    match item {
        ScopeItem::TestCase(_) => {
            context.push(&format!("    - TC {tc}: 모든 슬롯\n"))?;
            for slot in &case.case.slots {
                context.push(&format!("      - Sequence {}: 물리 행 ", slot.sequence))?;
                render_lines(context, &attachment.document, id, slot)?;
            }
        }
        ScopeItem::Slot(key) => {
            let slot = case
                .slots
                .get(&key.sequence)
                .ok_or(PromptError::UnknownSlot { id, slot: key })?;
            context.push(&format!(
                "    - TC {tc} / Sequence {}: 물리 행 ",
                key.sequence
            ))?;
            render_lines(context, &attachment.document, id, slot)?;
        }
    }
    Ok(())
}

fn render_lines(
    context: &mut Context,
    document: &Document,
    id: AttachmentId,
    slot: &Slot,
) -> Result<(), PromptError> {
    // Slot row IDs already preserve file order (hbs_doc §2, HC-149).
    let mut pending: Option<(usize, usize)> = None;
    let mut first = true;
    for &row_id in &slot.rows {
        let row = document
            .row(row_id)
            .ok_or(PromptError::MissingRow { id, row: row_id })?;
        // Use only the row bounds supplied by hbs_doc; do not infer continuations.
        // Partitioning avoids rescanning all physical lines for each selected row.
        let end = document
            .lines()
            .partition_point(|line| line.span.start < row.span.end);
        match pending {
            Some((start, previous_end)) if row.line <= previous_end + 1 => {
                pending = Some((start, end.max(previous_end)));
            }
            Some(range) => {
                render_range(context, range, &mut first)?;
                pending = Some((row.line, end));
            }
            None => pending = Some((row.line, end)),
        }
    }
    if let Some(range) = pending {
        render_range(context, range, &mut first)?;
    }
    context.push("\n")
}

fn render_range(
    context: &mut Context,
    (start, end): (usize, usize),
    first: &mut bool,
) -> Result<(), PromptError> {
    if !*first {
        context.push(", ")?;
    }
    *first = false;
    if start == end {
        context.push(&start.to_string())
    } else {
        context.push(&format!("{start}-{end}"))
    }
}

#[cfg(test)]
mod tests;
