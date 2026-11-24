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

/// What a finder reports. Both come after the finder closed and focus went back.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FinderEvent {
    /// `enter` or a press chose the item whose id is `item`.
    Confirmed {
        finder: FinderId,
        item: SharedString,
    },
    /// `escape`, the opening key or a press outside closed the finder without a choice.
    Dismissed { finder: FinderId },
}
