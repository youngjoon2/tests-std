//! Studio-owned, read-only knowledge channel. No runner wire format or execution.
//! See docs/interfaces/hbs_knowledge_mcp.md for the proposed contract.

mod codec;
mod server;
mod snapshot;

pub use server::{MAX_REQUEST_BYTES, MAX_SEARCH_RESULTS, serve};
pub use snapshot::{
    FORMAT_VERSION, LaunchArgsError, MAX_SNAPSHOT_BYTES, Snapshot, SnapshotError,
    SnapshotErrorKind, Surrogate, decode_snapshot, encode_snapshot, load_snapshot,
    parse_server_args, server_args,
};
