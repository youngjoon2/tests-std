//! Read-only knowledge for one Studio conversation (contract 41).
pub use hbs_wire::knowledge::project;
mod calculate;
mod server;
mod snapshot;
pub use hbs_wire::knowledge::Snapshot;
pub use server::{MAX_REQUEST_BYTES, serve};
pub use snapshot::{LaunchArgsError, load_snapshot, parse_server_args, server_args};
