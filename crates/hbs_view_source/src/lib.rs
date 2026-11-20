//! The source view (contract 28, view share; S2-CG plan 5.3): the view of one document in
//! the kit's document editor over the workspace's `Documents`, and from part 2 the outline
//! panel. A view crate (plan G-8): it registers nothing and names no shell item and no other
//! view.
//!
//! The description document is `docs/interfaces/hbs_view_source.md`. This is part 1:
//! [`SourceServices`], [`SourceView`] with its frame record, the notices and errors with their
//! text, and the three editor options the view gives the widget (surface: contract row c1;
//! bodies: package S2-G2). Row c2 and package S2-G9 add part 2.
mod find;
mod host;
mod notice;
mod services;
mod source;
mod view;

#[cfg(feature = "fixtures")]
pub mod fixtures;

use hbs_ui::editor::LineBreak;

pub use notice::{
    ERROR_UNKNOWN_DOCUMENT, NOTICE_TARGET_GONE, SourceNotice, SourceViewError, SourceViewEvent,
};
pub use services::SourceServices;
pub use view::{SourceView, SourceViewFrame};

/// The indent width the view gives the widget for every document of part 1, and for TOML
/// files always: design 6.2, "도구는 2칸을 쓴다" (`ux.md` 4.8, "들여쓰기 폭"; plan OD-11).
pub const SOURCE_INDENT_DEFAULT: u8 = 2;

/// The line-comment prefix of `.hbt` files (design 6.2) and of TOML files.
pub const SOURCE_COMMENT_PREFIX: &str = "#";

/// The line break the widget inserts into a text that has none (`ux.md` 4.2; plan OD-10).
pub const SOURCE_DEFAULT_LINE_BREAK: LineBreak = LineBreak::Lf;
