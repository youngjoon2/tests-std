//! Command spellings supplied by the current catalog, prepared off the UI thread.
//! The caller ties this result to its input value and catalog/request generation.

use gpui::SharedString;
use hbs_catalog::{Catalog, NameMatch, NameSource};
use hbs_ui::combobox::ComboBoxCandidate;
use std::ops::Range;

#[derive(Clone, Debug)]
pub(crate) struct PreparedCandidates {
    pub candidates: Vec<ComboBoxCandidate>,
    pub status: Option<SharedString>,
}

/// T105 decision 3; hbs_catalog interface §3. Search and flattening preserve the
/// supplied command/name/alias order. Missing knowledge is not an empty catalog.
/// IDs only identify spellings inside this catalog snapshot, not across refreshes.
pub(crate) fn prepare_candidates(catalog: Option<&Catalog>, query: &str) -> PreparedCandidates {
    let Some(catalog) = catalog else {
        return PreparedCandidates {
            candidates: Vec::new(),
            status: Some("명령 지식 없음".into()),
        };
    };
    if catalog.commands().is_empty() {
        return PreparedCandidates {
            candidates: Vec::new(),
            status: Some("명령 지식에 명령이 없음".into()),
        };
    }
    let mut candidates = Vec::new();
    for command in catalog.search(query) {
        for name in command.names {
            let (id, source) = match name.source {
                NameSource::Name => (format!("{}:name", command.command_index), "이름".to_owned()),
                NameSource::Alias(index) => (
                    format!("{}:alias:{index}", command.command_index),
                    format!("alias {}", index + 1),
                ),
            };
            candidates.push(ComboBoxCandidate {
                id: id.into(),
                label: name.spelling.to_owned().into(),
                detail: Some(format!("명령 {} · {source}", command.command.name).into()),
                matches: byte_matches(&name),
                disabled_reason: None,
            });
        }
    }
    PreparedCandidates {
        candidates,
        status: None,
    }
}

fn byte_matches(name: &NameMatch<'_>) -> Vec<Range<usize>> {
    // Catalog locations are Unicode scalar offsets. The final boundary allows
    // a match ending at the final character. Catalog::search owns/validates the
    // correspondence between each spelling and its locations (interface §3).
    let boundaries: Vec<_> = name
        .spelling
        .char_indices()
        .map(|(byte, _)| byte)
        .chain(std::iter::once(name.spelling.len()))
        .collect();
    let mut ranges: Vec<Range<usize>> = Vec::new();
    for location in &name.locations {
        let range = boundaries[location.characters.start]..boundaries[location.characters.end];
        // Catalog search includes overlapping occurrences, while the kit needs
        // disjoint highlights (hbs_ui T068). Their union paints exactly the same
        // matched characters without changing candidate order or spelling.
        if let Some(last) = ranges.last_mut()
            && range.start < last.end
        {
            last.end = last.end.max(range.end);
        } else {
            ranges.push(range);
        }
    }
    ranges
}

#[cfg(test)]
mod tests {
    use super::*;
    use hbs_catalog::{Command, Evidence, Knowledge, Versions};

    fn command(name: &str, aliases: &[&str]) -> Command {
        let mut command = Command::new(name, Evidence::Confirmed);
        command.aliases =
            Knowledge::known(aliases.iter().map(|alias| (*alias).to_owned()).collect());
        command
    }

    fn catalog(commands: Vec<Command>) -> Catalog {
        Catalog::new(
            Versions {
                runner: Knowledge::NotProvided,
                catalog: Knowledge::NotProvided,
                kb: Knowledge::NotProvided,
            },
            commands,
        )
    }

    #[test]
    fn search_order_and_duplicate_spellings_keep_their_own_identity_and_source() {
        let catalog = catalog(vec![
            command("zFake", &["bFake", "aFake"]),
            command("aFake", &["zFake"]),
        ]);
        let prepared = prepare_candidates(Some(&catalog), "fake");
        // hbs_catalog §3: input command order, then name, then alias order;
        // neither alphabetical sorting nor duplicate-spelling removal is allowed.
        assert_eq!(
            prepared
                .candidates
                .iter()
                .map(|candidate| candidate.label.as_ref())
                .collect::<Vec<_>>(),
            ["zFake", "bFake", "aFake", "aFake", "zFake"]
        );
        assert_eq!(
            prepared
                .candidates
                .iter()
                .map(|candidate| candidate.detail.as_deref().unwrap())
                .collect::<Vec<_>>(),
            [
                "명령 zFake · 이름",
                "명령 zFake · alias 1",
                "명령 zFake · alias 2",
                "명령 aFake · 이름",
                "명령 aFake · alias 1",
            ]
        );
        let ids: std::collections::HashSet<_> = prepared
            .candidates
            .iter()
            .map(|candidate| candidate.id.as_ref())
            .collect();
        assert_eq!(ids.len(), 5);
        assert!(prepared.status.is_none());
    }

    #[test]
    fn korean_and_supplementary_characters_highlight_utf8_bytes() {
        let catalog = catalog(vec![command("Fake한글🧪AbAba", &["가🧪한Alias"])]);
        let prepared = prepare_candidates(Some(&catalog), "글🧪A");
        assert_eq!(prepared.candidates.len(), 1);
        let candidate = &prepared.candidates[0];
        // Literal UTF-8: Fake=4, 한=3, 글=3, 🧪=4, A=1 bytes.
        assert_eq!(candidate.matches, vec![7..15]);
        assert_eq!(&candidate.label[candidate.matches[0].clone()], "글🧪A");

        let prepared = prepare_candidates(Some(&catalog), "🧪한");
        assert_eq!(prepared.candidates.len(), 1);
        let alias = &prepared.candidates[0];
        assert_eq!(alias.label.as_ref(), "가🧪한Alias");
        assert_eq!(alias.matches, vec![3..10]);
        assert_eq!(&alias.label[alias.matches[0].clone()], "🧪한");
        assert_eq!(
            alias.detail.as_deref(),
            Some("명령 Fake한글🧪AbAba · alias 1")
        );
    }

    #[test]
    fn overlapping_hits_form_the_same_highlight_union_without_duplicate_candidates() {
        let catalog = catalog(vec![command("Fake한글🧪AbAba", &[])]);
        let prepared = prepare_candidates(Some(&catalog), "aba");
        assert_eq!(prepared.candidates.len(), 1);
        // hbs_catalog §3 example: scalar 7..10 and 9..12 are UTF-8
        // 14..17 and 16..19. The kit forbids overlapping highlight ranges.
        assert_eq!(prepared.candidates[0].matches, vec![14..19]);
        assert_eq!(prepared.candidates[0].label.as_ref(), "Fake한글🧪AbAba");
    }

    #[test]
    fn missing_empty_and_no_matching_knowledge_are_distinct() {
        let missing = prepare_candidates(None, "Fake");
        assert!(missing.candidates.is_empty());
        assert_eq!(missing.status.as_deref(), Some("명령 지식 없음"));
        let empty_catalog = catalog(Vec::new());
        let empty = prepare_candidates(Some(&empty_catalog), "Fake");
        assert!(empty.candidates.is_empty());
        assert_eq!(empty.status.as_deref(), Some("명령 지식에 명령이 없음"));
        let catalog = catalog(vec![command("Fake", &[])]);
        let unmatched = prepare_candidates(Some(&catalog), "Unknown");
        assert!(unmatched.candidates.is_empty());
        assert!(unmatched.status.is_none());
    }

    #[test]
    fn query_and_selected_spelling_keep_spaces_case_and_alias_exactly() {
        let catalog = catalog(vec![command("FakeMain", &[" fAkE Alias "])]);
        let prepared = prepare_candidates(Some(&catalog), " fake ");
        assert_eq!(prepared.candidates.len(), 1);
        assert_eq!(prepared.candidates[0].label.as_ref(), " fAkE Alias ");
        assert_eq!(prepared.candidates[0].matches, vec![0..6]);
        assert!(
            prepare_candidates(Some(&catalog), " FakeMain ")
                .candidates
                .is_empty()
        );
        // Empty query is an empty result per hbs_catalog §3, not a show-all list.
        assert!(prepare_candidates(Some(&catalog), "").candidates.is_empty());
    }
}
