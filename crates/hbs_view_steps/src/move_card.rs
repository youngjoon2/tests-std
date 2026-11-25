//! A card move asks the sole structural editor for patches; it never rewrites indentation.
use crate::{CardRecord, MoveDirection};
use hbs_script::{EditOp, EditPlan, Node, Script, block_of, edit};
use hbs_text::{LineId, TextDocument};
use std::collections::HashMap;

pub(crate) fn plan(
    lang: hbs_ui::UiLanguage,
    text: &TextDocument,
    script: &Script,
    cards: &[CardRecord],
    line: LineId,
    direction: MoveDirection,
) -> Result<EditPlan, String> {
    let index = cards
        .iter()
        .position(|card| card.source.file == 0 && card.source.line == line)
        .ok_or_else(|| {
            lang.label(
                "Card belongs to a different document",
                "이 문서의 카드가 아님",
            )
            .to_owned()
        })?;
    let block = block_of(text, script, line).map_err(|error| {
        hbs_ui::ui_format!(
            lang,
            "Structural edit · {}",
            "구조 편집 · {}",
            hbs_workspace::structural_edit_text_in(error, crate::model_language(lang))
        )
    })?;
    let first = text
        .line(block.first)
        .ok_or_else(|| lang.label("No line to move", "옮길 줄이 없음").to_owned())?
        .range
        .start;
    let last = text
        .line(block.last)
        .ok_or_else(|| lang.label("No line to move", "옮길 줄이 없음").to_owned())?
        .range
        .end;
    let outside = |card: &&CardRecord| {
        card.source.file == 0
            && (card.source.range.start < first || card.source.range.start >= last)
    };
    let neighbor = match direction {
        MoveDirection::Up => cards[..index].iter().rev().find(outside),
        MoveDirection::Down => cards[index + 1..].iter().find(outside),
    }
    .ok_or_else(|| {
        lang.label("No neighboring card to move", "옮길 이웃 카드가 없음")
            .to_owned()
    })?;
    let (parents, children) = hierarchy(script);
    let parent = parents.get(&neighbor.source.line).copied().ok_or_else(|| {
        lang.label(
            "Neighbor has no structural position",
            "이웃의 구조 위치가 없음",
        )
        .to_owned()
    })?;
    let before = match direction {
        MoveDirection::Up => Some(neighbor.source.line),
        MoveDirection::Down => {
            let siblings = children.get(&parent).ok_or_else(|| {
                lang.label(
                    "Neighbor has no structural position",
                    "이웃의 구조 위치가 없음",
                )
                .to_owned()
            })?;
            let at = siblings
                .iter()
                .position(|&id| id == neighbor.source.line)
                .ok_or_else(|| {
                    lang.label(
                        "Neighbor has no structural position",
                        "이웃의 구조 위치가 없음",
                    )
                    .to_owned()
                })?;
            siblings[at + 1..].iter().copied().find(|&id| id != line)
        }
    };
    edit(
        text,
        script,
        &EditOp::MoveBlock {
            node: line,
            parent,
            before,
        },
    )
    .map_err(|error| {
        hbs_ui::ui_format!(
            lang,
            "Structural edit · {}",
            "구조 편집 · {}",
            hbs_workspace::structural_edit_text_in(error, crate::model_language(lang))
        )
    })
}
/// The line of the moved card in `after`, the text the move made: the structural editor writes
/// a moved block as an insertion of its lines (with their new leading spaces) and a removal of
/// the old ones, so their line ids are new. `head` is the card's line's place in the block (0
/// for the block's first line). `None` for a plan of another shape (a block that stays where it
/// is changes only leading spaces: its line ids stay).
pub(crate) fn moved_line(plan: &EditPlan, head: usize, after: &TextDocument) -> Option<LineId> {
    let [a, b] = plan.patches.as_slice() else {
        return None;
    };
    let (insert, remove) = if b.text.is_empty() {
        (a, b)
    } else if a.text.is_empty() {
        (b, a)
    } else {
        return None;
    };
    if insert.range.start != insert.range.end {
        return None;
    }
    let removed = remove.range.end - remove.range.start;
    let start = if insert.range.start <= remove.range.start {
        insert.range.start
    } else {
        insert.range.start.checked_sub(removed)?
    };
    let offset = start
        + insert
            .text
            .split_inclusive('\n')
            .take(head)
            .map(str::len)
            .sum::<usize>();
    let lines = after.lines();
    lines
        .get(lines.partition_point(|line| line.range.end <= offset))
        .map(|line| line.id)
}
type Parents = HashMap<LineId, Option<LineId>>;
type Children = HashMap<Option<LineId>, Vec<LineId>>;
fn hierarchy(script: &Script) -> (Parents, Children) {
    let mut parents = HashMap::new();
    let mut children = HashMap::new();
    let mut pending: Vec<(Option<LineId>, &[Node])> = vec![(None, &script.nodes)];
    while let Some((parent, nodes)) = pending.pop() {
        children.insert(parent, nodes.iter().map(|node| node.line).collect());
        for node in nodes {
            parents.insert(node.line, parent);
            if !node.children.is_empty() {
                pending.push((Some(node.line), &node.children));
            }
        }
    }
    (parents, children)
}
