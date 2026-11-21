//! The stage-2 reference transcripts of protocol bundle B and their message variants, written
//! by hand by package S2-C3 row j2 (`hbs_wire.md` 20):
//!
//! - `data`: the files, their sessions, and a reading of their lines as generic JSON (a reading
//!   aid of the tests, not the codec under test);
//! - `sessions`: the bytes, the envelope and side of every line, one exchange outstanding, the
//!   fixed members of the simulation session, the credit rule of the host (B8) and of the
//!   adapter (B6), the sequence numbers, the virtual stamps of the simulator (V1 to V3), the
//!   errors, the type-set digest both sides cite, and the shapes of `stream_faults` and
//!   `sim_streams`;
//! - `records`: every session that has a reference record tells the story of that record;
//! - `variants`: the member order of every line against the message tables, the unknown members
//!   and spellings, and the shapes no session holds;
//! - `bodies` (S2-N12): the codec of bundles A and B against all of them, and against the
//!   re-issued sessions `a_<id>`.
//!
//! Each test names the slip it catches in its comment.

mod bodies;
mod data;
mod records;
mod sessions;
mod shapes;
mod variants;

/// The texts of the eight stage-2 sessions (for the pin of their version line).
pub(crate) fn session_texts() -> Vec<&'static str> {
    data::sessions()
        .into_iter()
        .map(|session| session.file.text)
        .collect()
}

/// The text of bundle B's `variants.lines`.
pub(crate) fn variants_text() -> &'static str {
    data::variants().text
}
