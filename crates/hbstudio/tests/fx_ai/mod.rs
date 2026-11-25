//! Package FX-AI (judgment 96 wave 3): the conversation and the review in the auxiliary
//! region (FR-UXB-24), and a step range and a file no tab has open as attachments
//! (FR-GAP-18, UC-6.2 flow 1).
//!
//! - `place`: where the two panels open on a first start and from a layout an earlier build
//!   saved.
//! - `attach`: a step range and an unopened file go to the stand-in agent as copies, an
//!   oversized file is refused, the step goes back in place, and a stale chip says so.

mod attach;
mod place;

/// The panel ids of the conversation and the review (`assembly_assist.rs`), and the command
/// panel's.
pub(crate) const CONVERSATION: &str = "hbstudio.panel.conversation";
pub(crate) const REVIEW: &str = "hbstudio.panel.review";
