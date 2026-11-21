//! An independent reading of 10.4 for small texts, from the line contents alone: it lists
//! every common subsequence and chooses among them by the words of the rule. It is for the
//! tests only and shares nothing with the code under test.

use hbs_text::{LineId, LineLink};

/// A common subsequence: pairs (old index, new index), both from 0, in old order.
type Pairs = Vec<(usize, usize)>;

/// Every common subsequence of the two lists, the empty one included, each once.
pub fn common_subsequences(old: &[&str], new: &[&str]) -> Vec<Pairs> {
    fn grow(
        old: &[&str],
        new: &[&str],
        from: (usize, usize),
        pairs: &mut Pairs,
        all: &mut Vec<Pairs>,
    ) {
        all.push(pairs.clone());
        for at_old in from.0..old.len() {
            for at_new in from.1..new.len() {
                if old[at_old] == new[at_new] {
                    pairs.push((at_old, at_new));
                    grow(old, new, (at_old + 1, at_new + 1), pairs, all);
                    pairs.pop();
                }
            }
        }
    }
    let mut all = Vec::new();
    grow(old, new, (0, 0), &mut Vec::new(), &mut all);
    all
}

/// The length of the longest common subsequence, read from the list of all of them.
pub fn longest(old: &[&str], new: &[&str]) -> usize {
    common_subsequences(old, new)
        .iter()
        .map(Vec::len)
        .max()
        .unwrap_or(0)
}

/// The answer of 10.4 for two texts with these line contents, linking to `new_ids`.
///
/// 1. The start: old line `k` with new line `k` while the contents are the same.
/// 2. The end: from the last lines backwards while the contents are the same, never taking
///    a line of the start again.
/// 3. The middle: of all its common subsequences, (a) those with the most pairs, (b) of those
///    the ones with the most pairs whose old and new numbers are the same (numbers of the whole
///    texts), (c) of those the one whose old number, new number, old number, ... read in old
///    order is smaller at the first place where they differ.
///
/// A linked line is `Same` when the two numbers are the same and `Moved` otherwise; every
/// other old line is `Gone`.
pub fn read_links(old: &[&str], new: &[&str], new_ids: &[LineId]) -> Vec<LineLink> {
    assert_eq!(new.len(), new_ids.len());
    let shorter = old.len().min(new.len());
    let mut start = 0;
    while start < shorter && old[start] == new[start] {
        start += 1;
    }
    let mut end = 0;
    while end < shorter - start && old[old.len() - 1 - end] == new[new.len() - 1 - end] {
        end += 1;
    }

    let same_numbers = |pairs: &Pairs| pairs.iter().filter(|(o, n)| o == n).count();
    let numbers =
        |pairs: &Pairs| -> Vec<usize> { pairs.iter().flat_map(|&(o, n)| [o + 1, n + 1]).collect() };
    let middle: Vec<Pairs> =
        common_subsequences(&old[start..old.len() - end], &new[start..new.len() - end])
            .into_iter()
            .map(|pairs| {
                pairs
                    .into_iter()
                    .map(|(o, n)| (o + start, n + start))
                    .collect()
            })
            .collect();
    let most = middle.iter().map(Vec::len).max().unwrap_or(0);
    let longest: Vec<&Pairs> = middle.iter().filter(|pairs| pairs.len() == most).collect();
    let most_same = longest
        .iter()
        .map(|pairs| same_numbers(pairs))
        .max()
        .unwrap_or(0);
    let chosen = longest
        .into_iter()
        .filter(|pairs| same_numbers(pairs) == most_same)
        .min_by_key(|pairs| numbers(pairs))
        .cloned()
        .unwrap_or_default();

    let mut links = vec![LineLink::Gone; old.len()];
    let start_pairs = (0..start).map(|at| (at, at));
    let end_pairs = (old.len() - end..old.len()).zip(new.len() - end..new.len());
    for (o, n) in start_pairs.chain(chosen).chain(end_pairs) {
        links[o] = if o == n {
            LineLink::Same(new_ids[n])
        } else {
            LineLink::Moved(new_ids[n])
        };
    }
    links
}
