//! One test per thing contract 49 row c1 delivers working in `hbs_view_settings`
//! (`hbs_view_settings.md`, "구현과 시험"), and the two tests of S2-CG plan G-3 for every
//! fixed table and string.
//!
//! The crate has no fixture module (S2-CG plan 8.1), so the hand-written copies of G-3 live
//! here, in a folder no wave package writes: a package that changes a product constant fails
//! its own gate on the copy test. The copies are written from `ux.md` 3 and 11,
//! `quality-rules.md` 2, the reference's 3.2 and S2-CG plan 7.3, not from the constants.
//! The evidence tests read those documents with `include_str!`.
//!
//! - `items`: the categories and the items.
//! - `keys`: the keymap and its binding.
//! - `text`: the fixed strings and the text functions.
//! - `view`: the constructor, the frame record's kinds, the events.

mod items;
mod keys;
mod text;
mod view;

const UX: &str = include_str!("../../../../docs/spec/ux.md");
const REFERENCE: &str = include_str!("../../../../docs/spec/zed-reference.md");
const QUALITY: &str = include_str!("../../../../docs/architecture/quality-rules.md");
/// The contract of this crate, for the words its section of setting 11 gives (package AIC-S).
const VIEW_DOC: &str = include_str!("../../../../docs/interfaces/hbs_view_settings.md");

/// The heading of `ux.md` 11, the settings screen.
const UX_11: &str = "## 11. 설정 화면";
/// The heading of `ux.md` 3, the state words.
const UX_3: &str = "## 3. 상태 낱말";
/// The heading of the settings table of `quality-rules.md` 2.
const QUALITY_2: &str = "## 2. 설정 (ST)";
/// The heading of reference 3.2, Zed's settings editor and its key table.
const REFERENCE_3_2: &str = "### 3.2 설정 화면과 키맵 편집기";
