//! Group changed source ranges by the semantic units on *both* sides of an edit.
use hbs_script::{parse, review_blocks};
use hbs_text::{ByteRange, ChangedLines, CompareError, Line, Patch, TextDocument};
use std::collections::BTreeMap;
use std::sync::Arc;

#[derive(Clone, Debug)]
pub struct Fragment {
    pub changes: Arc<[ChangedLines]>,
}
impl Fragment {
    pub fn patches(&self, proposed: &TextDocument) -> Option<Vec<Patch>> {
        self.changes
            .iter()
            .map(|change| change.patch(proposed))
            .collect()
    }
}

/// Each span belongs to an individual statement, section or semantic TOML key.
/// A zero-length side inserts no bytes and cannot acquire its neighbor's owner.
struct Owners {
    starts: Vec<usize>,
    ends: Vec<usize>,
    ids: Vec<usize>,
}
impl Owners {
    fn new(lines: &[Line], spans: &[ByteRange]) -> Self {
        let mut owners = Self {
            starts: lines.iter().map(|l| l.content.start).collect(),
            ends: lines.iter().map(|l| l.range.end).collect(),
            ids: (spans.len()..spans.len() + lines.len()).collect(),
        };
        // Enclosing spans precede nested ones. A step replaces its parent's ownership.
        for (id, span) in spans.iter().enumerate() {
            for owner in &mut owners.ids[owners.ends.partition_point(|e| *e <= span.start)
                ..owners.starts.partition_point(|s| *s < span.end)]
            {
                *owner = id;
            }
        }
        owners
    }
    fn runs(&self, range: ByteRange) -> Vec<ByteRange> {
        if range.start == range.end {
            return Vec::new();
        }
        let first = self.ends.partition_point(|e| *e <= range.start);
        let last = self.starts.partition_point(|s| *s < range.end);
        let mut from = range.start;
        let mut runs = Vec::new();
        for i in first.saturating_add(1)..last {
            if self.ids[i] != self.ids[i - 1] {
                runs.push(ByteRange {
                    start: from,
                    end: self.starts[i],
                });
                from = self.starts[i];
            }
        }
        runs.push(ByteRange {
            start: from,
            end: range.end,
        });
        runs
    }
    fn affected(&self, range: ByteRange) -> &[usize] {
        if range.start == range.end {
            return &[];
        }
        &self.ids[self.ends.partition_point(|e| *e <= range.start)
            ..self.starts.partition_point(|s| *s < range.end)]
    }
}

/// Resolve the selected candidate's semantic owners, including unchanged
/// lines inside a changed step. A syntax error on another step remains visible
/// in that document's diagnostics and does not veto this one.
pub(super) struct ChangedOwners {
    owners: Owners,
    touched: std::collections::BTreeSet<usize>,
}
impl ChangedOwners {
    pub(super) fn in_script(
        base: &TextDocument,
        candidate: &TextDocument,
        parsed: &hbs_script::Script,
    ) -> Result<Self, CompareError> {
        let spans = review_blocks(candidate, parsed)
            .into_iter()
            .map(|(_, r)| r)
            .collect::<Vec<_>>();
        let owners = Owners::new(candidate.lines(), &spans);
        let mut touched = std::collections::BTreeSet::new();
        for gap in hbs_text::changed_lines(base, candidate)? {
            touched.extend(owners.affected(gap.after));
        }
        Ok(Self { owners, touched })
    }
    pub(super) fn contains(&self, site: ByteRange) -> bool {
        self.owners
            .affected(site)
            .iter()
            .any(|id| self.touched.contains(id))
    }
}

fn toml_spans(table: &hbs_schema::TreeTable, out: &mut Vec<ByteRange>) {
    for entry in &table.entries {
        let range = entry.value.range;
        out.push(ByteRange {
            start: range.start.min(entry.key_range.start),
            end: range.end.max(entry.key_range.end),
        });
        if let hbs_schema::TreeKind::Table(table) = &entry.value.kind {
            toml_spans(table, out);
        }
    }
}

pub(super) fn table_fragments(
    before: &TextDocument,
    after: &TextDocument,
    old: &hbs_schema::Tree,
    new: &hbs_schema::Tree,
) -> Result<Vec<Fragment>, CompareError> {
    let mut l = Vec::new();
    let mut r = Vec::new();
    toml_spans(&old.root, &mut l);
    toml_spans(&new.root, &mut r);
    grouped(before, after, &l, &r)
}

pub fn script_fragments(
    before: &TextDocument,
    after: &TextDocument,
) -> Result<Vec<Fragment>, CompareError> {
    let ranges = |doc: &TextDocument| {
        review_blocks(doc, &parse(doc))
            .into_iter()
            .map(|(_, range)| range)
            .collect::<Vec<_>>()
    };
    grouped(before, after, &ranges(before), &ranges(after))
}

fn grouped(
    before: &TextDocument,
    after: &TextDocument,
    left_spans: &[ByteRange],
    right_spans: &[ByteRange],
) -> Result<Vec<Fragment>, CompareError> {
    let left = Owners::new(before.lines(), left_spans);
    let right = Owners::new(after.lines(), right_spans);
    let gaps = hbs_text::changed_lines(before, after)?;
    let linked = matching_owners(&left, &right, &gaps);
    let mut changes = Vec::new();
    for gap in gaps {
        let old = left.runs(gap.before);
        let new = right.runs(gap.after);
        // Adjacent changed steps can have no common line between them. Split
        // aligned ownership runs, and split pure insertions/deletions at every
        // boundary. Unequal, two-sided ambiguous replacements stay together.
        if old.is_empty() {
            changes.extend(new.into_iter().map(|after| ChangedLines {
                before: gap.before,
                after,
            }));
        } else if new.is_empty() {
            changes.extend(old.into_iter().map(|before| ChangedLines {
                before,
                after: gap.after,
            }));
        } else if old.len() == new.len() {
            changes.extend(
                old.into_iter()
                    .zip(new)
                    .map(|(before, after)| ChangedLines { before, after }),
            );
        } else {
            changes.push(gap);
        }
    }
    let mut roots: Vec<usize> = (0..changes.len()).collect();
    let mut index = BTreeMap::new();
    for (i, change) in changes.iter().enumerate() {
        for (side, ids) in [
            (false, left.affected(change.before)),
            (true, right.affected(change.after)),
        ] {
            for &id in ids {
                let key = if side {
                    linked.get(&id).map_or((true, id), |&old| (false, old))
                } else {
                    (false, id)
                };
                if let Some(other) = index.insert(key, i) {
                    let a = root(&mut roots, other);
                    let b = root(&mut roots, i);
                    roots[b.max(a)] = b.min(a);
                }
            }
        }
    }
    let mut groups = BTreeMap::<usize, Vec<ChangedLines>>::new();
    for (i, change) in changes.into_iter().enumerate() {
        groups.entry(root(&mut roots, i)).or_default().push(change);
    }
    Ok(groups
        .into_values()
        .map(|changes| Fragment {
            changes: changes.into(),
        })
        .collect())
}
/// Common lines between changed gaps link a semantic unit across both
/// snapshots. A one-sided delete and insertion in that same step are one
/// decision even when neither gap contains a replacement on both sides.
fn matching_owners(left: &Owners, right: &Owners, gaps: &[ChangedLines]) -> BTreeMap<usize, usize> {
    fn record(map: &mut BTreeMap<usize, Option<usize>>, from: usize, to: usize) {
        map.entry(from)
            .and_modify(|value| {
                if *value != Some(to) {
                    *value = None;
                }
            })
            .or_insert(Some(to));
    }
    let mut forwards = BTreeMap::new();
    let mut backwards = BTreeMap::new();
    let mut a = 0;
    let mut b = 0;
    for boundary in 0..=gaps.len() {
        let gap = gaps.get(boundary);
        let old_end = gap.map_or(usize::MAX, |g| g.before.start);
        let new_end = gap.map_or(usize::MAX, |g| g.after.start);
        while a < left.ids.len()
            && b < right.ids.len()
            && left.ends[a] <= old_end
            && right.ends[b] <= new_end
        {
            record(&mut forwards, left.ids[a], right.ids[b]);
            record(&mut backwards, right.ids[b], left.ids[a]);
            a += 1;
            b += 1;
        }
        if let Some(g) = gap {
            a = left.ends.partition_point(|e| *e <= g.before.end);
            b = right.ends.partition_point(|e| *e <= g.after.end);
        }
    }
    backwards
        .into_iter()
        .filter_map(|(new, old)| {
            let old = old?;
            (forwards.get(&old) == Some(&Some(new))).then_some((new, old))
        })
        .collect()
}
fn root(parents: &mut [usize], mut i: usize) -> usize {
    while parents[i] != i {
        parents[i] = parents[parents[i]];
        i = parents[i];
    }
    i
}
