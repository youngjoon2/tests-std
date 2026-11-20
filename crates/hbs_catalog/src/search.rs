//! Catalogue search over the commands of a registry (`hbs_catalog.md` 23.7). The rule is
//! textual: it ranks by where and how the query matches, never by meaning or by use.

use crate::command::CommandDef;

/// One command that matched, with the field it matched in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hit<'a> {
    pub command: &'a CommandDef,
    pub matched: HitField,
}

/// The field a query matched in: the id's name, else the title, else the help.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum HitField {
    Id,
    Title,
    Help,
}

/// How a query matched inside one field, strongest first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Strength {
    /// The field is the query.
    Exact,
    /// The field starts with the query.
    Prefix,
    /// The query stands in the field right after a `.` or a `_`.
    Segment,
    /// The query's characters stand in the field in order.
    Subsequence,
}

pub(crate) fn search<'a>(commands: &'a [CommandDef], query: &str, limit: usize) -> Vec<Hit<'a>> {
    let query = query.to_ascii_lowercase();
    let mut ranked: Vec<(HitField, Strength, &CommandDef)> = commands
        .iter()
        .filter_map(|command| {
            let fields = [
                (HitField::Id, Some(command.id.name.as_str())),
                (HitField::Title, command.title.as_deref()),
                (HitField::Help, command.help.as_deref()),
            ];
            fields.into_iter().find_map(|(field, text)| {
                strength(&text?.to_ascii_lowercase(), &query).map(|found| (field, found, command))
            })
        })
        .collect();
    ranked
        .sort_by(|left, right| (left.0, left.1, &left.2.id).cmp(&(right.0, right.1, &right.2.id)));
    ranked
        .into_iter()
        .take(limit)
        .map(|(matched, _, command)| Hit { command, matched })
        .collect()
}

/// How `query` matches `field`; both are already folded to ASCII lower case.
fn strength(field: &str, query: &str) -> Option<Strength> {
    if field == query {
        return Some(Strength::Exact);
    }
    if field.starts_with(query) {
        return Some(Strength::Prefix);
    }
    let after_separator = field
        .char_indices()
        .filter(|(_, letter)| *letter == '.' || *letter == '_')
        .any(|(at, letter)| field[at + letter.len_utf8()..].starts_with(query));
    if after_separator {
        return Some(Strength::Segment);
    }
    let mut letters = field.chars();
    query
        .chars()
        .all(|wanted| letters.any(|letter| letter == wanted))
        .then_some(Strength::Subsequence)
}
