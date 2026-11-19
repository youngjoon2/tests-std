//! Dev-only test kit (contract 47, `docs/interfaces/hbs_testkit.md`): the bounded supervisor for
//! process tests ([`supervise`]), bounded program runs from a supervised worker
//! ([`run_bounded`]), scratch folders under `target\testkit\` ([`scratch_dir`]) and the file
//! rules of the replay peer `hbs-peer.exe` ([`peer`]).
//!
//! Windows only. It depends on no `hbs_` crate and knows nothing about the product. It is used
//! only as a dev-dependency.

mod bounded;
mod job;
pub mod peer;
mod scratch;
mod supervisor;

pub use bounded::{Bounded, run_bounded};
pub use scratch::scratch_dir;
pub use supervisor::{Limits, Role, supervise};
