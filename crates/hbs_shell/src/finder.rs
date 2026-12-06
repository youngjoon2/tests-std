//! The values of the finder overlay (contract 48; S2-CG plan 6.2, 6.3 items 1 to 5): a kit
//! picker over labelled items a registrant gives, which the shell filters, ranks and caps.
//!
//! The shell knows an item as an opaque id, a label and an optional detail. It knows no file,
//! no path and no folder (`interfaces.md` 4.4): the file finder is the registrant's use of the
//! finder with the files of its folder.

use crate::OneLine;
use gpui::SharedString;
use hbs_ui::{UiLanguage, UiPhrase};
use std::{fmt, sync::Arc};

/// The id of the registrant's command that `ctrl-p` runs, and the id of the finder that
/// command opens and `ctrl-p` closes (`hbs_shell.md` 48.5).
pub const FILE_FINDER: &str = "shell.finder.file";
/// The rows the picker gets for one query, an empty query included ([출발점], `ux.md` 2.1.2
/// "파일 찾기"). More matches are said by the row [`FINDER_MORE`].
pub const FINDER_RESULTS_MAX: usize = 200;
/// The most items the shell filters and ranks in the query handler; above it that work runs
/// on the background executor ([출발점], `ux.md` 2.1.2 "파일 찾기").
pub const FINDER_FOREGROUND_MAX: usize = 2_000;
/// The label of a last row that cannot be chosen and says that rows are left out: more
/// matches than [`FINDER_RESULTS_MAX`], or a list the registrant cut (`ux.md` 2.1.2).
pub const FINDER_MORE: UiPhrase = UiPhrase::new("More", "더 있음");

/// The reason of the last row [`FINDER_MORE`] when `more` matches are left out:
/// `{more} more`, `외 {more}개`.
pub fn finder_more_reason(language: UiLanguage, more: usize) -> String {
    hbs_ui::ui_format!(language, "{more} more", "외 {more}개")
}

/// The id of a finder, chosen by its registrant: not blank. Opaque text.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct FinderId(SharedString);

impl FinderId {
    /// `None` when `text` is empty or only white space.
    pub fn new(text: impl Into<SharedString>) -> Option<FinderId> {
        let text = text.into();
        if text.trim().is_empty() {
            None
        } else {
            Some(FinderId(text))
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for FinderId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// One item of a finder: `id` is what `FinderEvent::Confirmed` reports, `label` is matched
/// first, `detail` second (`hbs_shell.md` 48.4). Both texts are one line by their type.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FinderItem {
    pub id: SharedString,
    pub label: OneLine,
    pub detail: Option<OneLine>,
}

/// A finder to show with `Shell::open_finder`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FinderSpec {
    pub id: FinderId,
    /// The placeholder of the query field.
    pub placeholder: OneLine,
    /// The list's text when no item matches the query.
    pub empty: OneLine,
    /// The registrant's items, in its order. Shared: the shell keeps the handle.
    pub items: Arc<[FinderItem]>,
    /// The registrant does not know its list yet: the finder says `찾는 중` whatever the
    /// query, never that nothing matches.
    pub pending: bool,
    /// The registrant's list is cut: this text is the reason of a last row `더 있음`.
    pub incomplete: Option<OneLine>,
}

/// A place in a text a query names: a line from 1 and a column from 1 in Unicode scalars
/// (`ux.md` 2.1.2 「`이름:줄`」, 4.9 「줄로 가기」; package UXR-NAV).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct FinderPosition {
    pub line: u32,
    pub column: Option<u32>,
}

/// What the query of a finder says besides a name (package UXR-NAV).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FinderQuery {
    /// The query is a name, matched against the items (the finder of contract 48).
    Names,
    /// A query `이름:줄` or `이름:줄:칸` (the last `:` followed by a decimal number from 1)
    /// matches its name part only, and the place goes with the chosen item
    /// (`FinderEvent::ConfirmedAt`). A query whose last `:` is not followed by such a number is
    /// a name whole (`ux.md` 2.1.2).
    NamesAt,
    /// 「줄로 가기」 (`ux.md` 4.9): the query is `{줄}` or `{줄}:{칸}` of a text whose lines hold
    /// these numbers of Unicode scalars, in order. The one row is the place when the text has
    /// it, else a row that cannot be chosen with the reason `가려는 자리가 글에 없음`; nothing is
    /// cut to a nearer place. The items of the spec are not read.
    Lines(Arc<[u32]>),
}

/// The query `query` of a [`FinderQuery::NamesAt`] finder as its name part and its place: `None`
/// when it names no place, and the whole query is the name.
pub fn split_position(query: &str) -> (&str, Option<FinderPosition>) {
    let Some((head, last)) = query.rsplit_once(':') else {
        return (query, None);
    };
    let Some(last) = number(last) else {
        return (query, None);
    };
    match head.rsplit_once(':') {
        Some((name, line)) => match number(line) {
            Some(line) => (
                name,
                Some(FinderPosition {
                    line,
                    column: Some(last),
                }),
            ),
            None => (
                head,
                Some(FinderPosition {
                    line: last,
                    column: None,
                }),
            ),
        },
        None => (
            head,
            Some(FinderPosition {
                line: last,
                column: None,
            }),
        ),
    }
}

/// The place a 「줄로 가기」 query names: `{줄}` or `{줄}:{칸}`, decimal numbers from 1, nothing
/// else; `None` for any other query.
pub fn line_query(query: &str) -> Option<FinderPosition> {
    match query.split_once(':') {
        Some((line, column)) => Some(FinderPosition {
            line: number(line)?,
            column: Some(number(column)?),
        }),
        None => Some(FinderPosition {
            line: number(query)?,
            column: None,
        }),
    }
}

/// A decimal number from 1 written with ASCII digits only, that fits in `u32`.
fn number(text: &str) -> Option<u32> {
    if text.is_empty() || !text.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    text.parse::<u32>().ok().filter(|value| *value >= 1)
}

/// Whether the text whose lines hold `lines` Unicode scalars has the place `at`: its line, and
/// its column at most one past the line's last scalar (a caret place).
pub fn position_in(lines: &[u32], at: FinderPosition) -> bool {
    let Some(scalars) = usize::try_from(at.line)
        .ok()
        .and_then(|line| line.checked_sub(1))
        .and_then(|index| lines.get(index))
    else {
        return false;
    };
    at.column
        .is_none_or(|column| column <= scalars.saturating_add(1))
}

/// What a finder reports. Both come after the finder closed and focus went back.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FinderEvent {
    /// `enter` or a press chose the item whose id is `item`.
    Confirmed {
        finder: FinderId,
        item: SharedString,
    },
    /// The same, with the place the query named ([`FinderQuery::NamesAt`],
    /// [`FinderQuery::Lines`]; package UXR-NAV).
    ConfirmedAt {
        finder: FinderId,
        item: SharedString,
        at: FinderPosition,
    },
    /// `escape`, the opening key or a press outside closed the finder without a choice.
    Dismissed { finder: FinderId },
}
