//! The AI operation channel of one Studio conversation (contract 59,
//! `docs/interfaces/hbs_control_mcp.md`, ADR 0045).
//!
//! The bin is the stdio MCP server an agent starts with `--ticket <absolute path>`: it reads the
//! conversation's ticket, joins the app's named pipe, greets the app with the ticket's secret
//! and carries each MCP `tools/call` to the app as one `operate.request`, one at a time. It
//! judges nothing: approval, availability and the guard are the app's. The module [`host`] is
//! the app's end of the pipe; `hbs_assist` owns one channel per conversation.
//!
//! The crate starts no process, uses no network and reaches no engine, device, model or UI
//! crate (`tools/policy/layers.json`: the `reach` rule and the `control-mcp` api rule). Message
//! shapes and field names are `hbs_wire::operate`'s.
//!
//! Skeleton of the contract package AIC-C: the bodies return `NotInThisStage`; package M of the
//! AIC-C plan writes them against the hand references in `fixtures/s10/control/`.

pub mod host;
mod server;
mod ticket;

pub use server::{ServeError, serve};
pub use ticket::{ArgsError, TicketError, load_ticket, parse_server_args};
