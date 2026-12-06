//! Attribute a review diagnostic to one candidate bound against the same project inputs.
use hbs_plan::{Plan, impact::PlanImpact};
use hbs_text::{ByteRange, ChangedLines, TextDocument};
use std::collections::BTreeSet;

/// An unchanged interval maps back through all preceding edits. A touched interval
/// has no exact baseline location, even when its byte offsets happen to match.
pub(super) fn old_range(changes: &[ChangedLines], range: ByteRange) -> Option<ByteRange> {
    let i = changes.partition_point(|g| g.after.end <= range.start);
    if changes.get(i).is_some_and(|g| g.after.start < range.end) {
        return None;
    }
    let (left, right) = i
        .checked_sub(1)
        .map_or((0, 0), |j| (changes[j].before.end, changes[j].after.end));
    Some(ByteRange {
        start: left + (range.start - right),
        end: left + (range.end - right),
    })
}

pub(super) fn attribute(
    impact: &mut PlanImpact,
    old: &Plan,
    new: &Plan,
    before: &TextDocument,
    after: &TextDocument,
    script: bool,
) {
    if impact.unknown_after.is_empty() {
        return;
    }
    let Ok(changes) = hbs_text::changed_lines(before, after) else {
        return;
    };
    let old_digest = hbs_files::digest(before.as_bytes());
    let new_digest = hbs_files::digest(after.as_bytes());
    let sites: BTreeSet<_> = impact
        .unknown_before
        .iter()
        .map(|s| (s.file, s.range.start, s.range.end))
        .collect();
    let owners = if script {
        hbs_script::review_blocks(after, &hbs_script::parse(after))
    } else {
        vec![]
    };
    let lines = after.lines();
    let mut owner_at: Vec<_> = (owners.len()..owners.len() + lines.len()).collect();
    for (id, (_, owner)) in owners.iter().enumerate() {
        let from = lines.partition_point(|l| l.range.end <= owner.start);
        let to = lines.partition_point(|l| l.content.start < owner.end);
        owner_at[from..to].fill(id);
    }
    let mut touched = BTreeSet::new();
    for g in &changes {
        if g.after.start < g.after.end {
            let from = lines.partition_point(|l| l.range.end <= g.after.start);
            let to = lines.partition_point(|l| l.content.start < g.after.end);
            touched.extend(owner_at[from..to].iter().copied());
        }
    }
    impact.unknown_after.retain(|site| {
        let Some(digest) = new.files().get(site.file as usize) else {
            return true;
        };
        let edited = script && digest == &new_digest;
        let basis = if edited { &old_digest } else { digest };
        let file = if old.files().get(site.file as usize) == Some(basis) {
            site.file
        } else {
            let mut matches = old.files().iter().enumerate().filter(|(_, d)| *d == basis);
            let Some((i, _)) = matches.next() else {
                return true;
            };
            if matches.next().is_some() {
                return true;
            }
            i as u32
        };
        let range = if edited {
            let i = lines.partition_point(|l| l.range.end <= site.range.start);
            if owner_at.get(i).is_some_and(|id| touched.contains(id)) {
                return true;
            }
            let Some(mapped) = old_range(&changes, site.range) else {
                return true;
            };
            mapped
        } else {
            site.range
        };
        !sites.contains(&(file, range.start, range.end))
            || diagnostics(new, site.file)
                .filter(|d| d.range == site.range)
                .any(|d| {
                    !diagnostics(old, file).any(|o| {
                        o.range == range
                            && o.kind == d.kind
                            && o.words() == d.words()
                            && o.severity == d.severity
                    })
                })
    });
}

fn diagnostics(plan: &Plan, file: u32) -> impl Iterator<Item = &hbs_schema::Diagnostic> {
    plan.diagnostics().iter().filter(move |_| file == 0).chain(
        plan.foreign_diagnostics()
            .iter()
            .filter_map(move |(i, d)| (*i == file).then_some(d)),
    )
}
