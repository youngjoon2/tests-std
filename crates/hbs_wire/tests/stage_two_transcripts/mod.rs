//! The stage-2 reference transcripts of protocol bundle B and their message variants, written
//! by hand by package S2-C3 row j2 (`hbs_wire.md` 20):
//!
//! - `data`: the files, their sessions, and a reading of their lines as generic JSON (the
//!   bundle-B bodies are stage stubs until S2-N12, so the codec under test reads none of them);
//! - `sessions`: the bytes, the envelope and side of every line, one exchange outstanding, the
//!   fixed members of the simulation session, the credit rule of the host (B8) and of the
//!   adapter (B6), the sequence numbers, the virtual stamps of the simulator (V1 to V3), the
//!   errors, the type-set digest both sides cite, and the shapes of `stream_faults` and
//!   `sim_streams`;
//! - `records`: every session that has a reference record tells the story of that record;
//! - `variants`: the member order of every line against the message tables, the unknown members
//!   and spellings, and the shapes no session holds.
//!
//! Each test names the slip it catches in its comment.

mod data;
mod records;
mod sessions;
mod shapes;
mod variants;
