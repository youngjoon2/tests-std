use std::{collections::BTreeMap, ops::Range};

use crate::{Command, ContractId, Evidence, Versions};

/// Which supplied spelling matched; alias indices preserve the supplied order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NameSource {
    Name,
    Alias(usize),
}

/// Unicode scalar positions, not UTF-8 bytes, UTF-16 units, or grapheme clusters.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MatchLocation {
    pub characters: Range<usize>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NameMatch<'a> {
    pub source: NameSource,
    pub spelling: &'a str,
    /// Evidence for the supplied name/alias, independent of matching policy.
    pub evidence: &'a Evidence,
    /// All occurrences, including overlapping ones, ordered by start position.
    pub locations: Vec<MatchLocation>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommandMatch<'a> {
    /// Position in this snapshot, not a cross-snapshot identity.
    pub command_index: usize,
    pub command: &'a Command,
    pub names: Vec<NameMatch<'a>>,
    /// HC-188 remains visible even if the input name's evidence is confirmed.
    pub matching_evidence: Evidence,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Lookup<'a> {
    Missing,
    Unique(CommandMatch<'a>),
    /// Two or more distinct records; duplicate spellings within one record
    /// are multiple NameMatches, not multiple command candidates.
    Ambiguous(Vec<CommandMatch<'a>>),
}

#[derive(Clone, Debug)]
struct Term {
    command_index: usize,
    source: NameSource,
    folded: String,
    characters: usize,
}

/// Immutable snapshot. Input order is retained, including duplicate names.
/// No IO, wire decoding, command list, compatibility check, or fallback source.
#[derive(Clone, Debug)]
pub struct Catalog {
    versions: Versions,
    commands: Vec<Command>,
    terms: Vec<Term>,
    exact: BTreeMap<String, Vec<usize>>,
}

impl Catalog {
    pub fn new(versions: Versions, commands: Vec<Command>) -> Self {
        let mut terms = Vec::new();
        let mut exact: BTreeMap<String, Vec<usize>> = BTreeMap::new();
        for (command_index, command) in commands.iter().enumerate() {
            let name = std::iter::once((NameSource::Name, command.name.as_str()));
            let aliases = command
                .aliases
                .value()
                .into_iter()
                .flatten()
                .enumerate()
                .map(|(index, alias)| (NameSource::Alias(index), alias.as_str()));
            for (source, text) in name.chain(aliases) {
                // HC-188: ASCII folding preserves Unicode scalar boundaries and
                // byte lengths. Non-ASCII case variants stay distinct.
                let folded = text.to_ascii_lowercase();
                exact.entry(folded.clone()).or_default().push(terms.len());
                terms.push(Term {
                    command_index,
                    source,
                    folded,
                    characters: text.chars().count(),
                });
            }
        }
        Self {
            versions,
            commands,
            terms,
            exact,
        }
    }

    pub fn versions(&self) -> &Versions {
        &self.versions
    }

    pub fn commands(&self) -> &[Command] {
        &self.commands
    }

    pub fn matching_evidence(&self) -> Evidence {
        Evidence::unverified(ContractId::ASCII_MATCHING)
    }

    /// Exact name/alias lookup (문서 02 §1 L18, L29). An empty query can match
    /// an explicitly supplied empty name/alias; no trimming or validation occurs.
    pub fn lookup(&self, query: &str) -> Lookup<'_> {
        let mut matches = Vec::new();
        if let Some(indices) = self.exact.get(&query.to_ascii_lowercase()) {
            for &index in indices {
                let term = &self.terms[index];
                self.push_match(
                    &mut matches,
                    term,
                    vec![MatchLocation {
                        characters: 0..term.characters,
                    }],
                );
            }
        }
        if matches.len() > 1 {
            Lookup::Ambiguous(matches)
        } else if let Some(candidate) = matches.pop() {
            Lookup::Unique(candidate)
        } else {
            Lookup::Missing
        }
    }

    /// Substring search in supplied command order, name then aliases in their
    /// input order. An empty query yields no results. No ranking or truncation.
    pub fn search(&self, query: &str) -> Vec<CommandMatch<'_>> {
        if query.is_empty() {
            return Vec::new();
        }
        let query = query.to_ascii_lowercase();
        let query_characters = query.chars().count();
        let mut matches = Vec::new();
        for term in &self.terms {
            let mut locations = Vec::new();
            // Only scalar boundaries can start a match. starts_with compares
            // valid UTF-8 strings, so a matched end is also a scalar boundary.
            for (character, (byte, _)) in term.folded.char_indices().enumerate() {
                if term.folded[byte..].starts_with(&query) {
                    locations.push(MatchLocation {
                        characters: character..character + query_characters,
                    });
                }
            }
            if !locations.is_empty() {
                self.push_match(&mut matches, term, locations);
            }
        }
        matches
    }

    fn push_match<'a>(
        &'a self,
        matches: &mut Vec<CommandMatch<'a>>,
        term: &Term,
        locations: Vec<MatchLocation>,
    ) {
        let command = &self.commands[term.command_index];
        let (spelling, evidence) = match term.source {
            NameSource::Name => (command.name.as_str(), &command.name_evidence),
            NameSource::Alias(index) => match &command.aliases {
                crate::Knowledge::Provided { value, evidence } => (value[index].as_str(), evidence),
                // Impossible for the private index: missing aliases add no terms.
                crate::Knowledge::NotProvided => {
                    unreachable!("private catalog index references an absent alias")
                }
            },
        };
        let name = NameMatch {
            source: term.source,
            spelling,
            evidence,
            locations,
        };
        if let Some(last) = matches.last_mut()
            && last.command_index == term.command_index
        {
            last.names.push(name);
            return;
        }
        matches.push(CommandMatch {
            command_index: term.command_index,
            command,
            names: vec![name],
            matching_evidence: self.matching_evidence(),
        });
    }
}
