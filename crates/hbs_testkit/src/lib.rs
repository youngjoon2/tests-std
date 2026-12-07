//! Dev-only test kit (contract 47, `docs/interfaces/hbs_testkit.md`): the bounded supervisor for
//! process tests ([`supervise`], and [`supervise_alone`] for a case that runs while no other
//! supervised case of its test process runs), bounded program runs from a supervised worker
//! ([`run_bounded`], [`start_bounded`], and [`start_unread_stdout`] for a program whose stdout
//! stays unread), a member of a program's job whose end the test holds ([`hold_member`]), scratch
//! folders under `target\testkit\` ([`scratch_dir`]), the user folder of a worker, in which what
//! it starts finds its app data ([`user_folder`]), and the file rules of the replay peer `hbs-peer.exe` ([`peer`]).
//!
//! Windows only. It depends on no `hbs_` crate and knows nothing about the product. It is used
//! only as a dev-dependency.

mod bounded;
mod held;
mod job;
mod journal;
mod lines;
mod loopback;
pub mod peer;
mod scratch;
mod signal;
mod started;
mod stderr;
mod supervisor;
mod turns;
mod unread;
mod user;

pub use bounded::{Bounded, run_bounded, run_closed_stdout};
pub use held::{HeldMember, hold_member};
pub use journal::wait_for_journal_line;
pub use loopback::{
    Exchange, LoopbackPeer, loopback_disconnect, loopback_lines, loopback_peer, probe_loopback_port,
};
pub use scratch::scratch_dir;
pub use signal::TestSignal;
pub use started::{Started, start_bounded};
pub use stderr::StreamedStderr;
pub use supervisor::{Limits, Role, in_worker, supervise, supervise_alone};
pub use unread::{Unread, start_unread_stdout};
pub use user::{user_environment, user_folder};

pub mod measurement;
#[cfg(windows)]
mod t32_standin;
