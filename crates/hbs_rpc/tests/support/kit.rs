//! Bounded supervision of this crate's process tests (TS-11): every test that
//! starts a process runs as a worker of `hbs_testkit::supervise` (contract 47),
//! which bounds it, reaps its whole tree and removes its case folder on success.
use hbs_testkit::{Limits, Role, supervise};
use std::{
    path::PathBuf,
    sync::atomic::{AtomicU64, Ordering},
    time::Duration,
};

/// Limits of every supervised test of this crate. Test constants, generous:
/// they only bound a broken case. A case may launch dozens of peers serially.
pub const LIMITS: Limits = Limits {
    case: Duration::from_secs(120),
    reap: Duration::from_secs(30),
};

/// Put this first in a test that starts a process; `name` is the test's
/// full libtest name. True on the supervising side: the test returns at once.
pub fn supervised(name: &str) -> bool {
    supervise(name, LIMITS) == Role::Supervisor
}

static NEXT: AtomicU64 = AtomicU64::new(0);

/// A new folder inside the working folder. In a worker that is its case
/// folder, removed by the supervisor when the case passes; a peer started in
/// such a folder nests its own folders inside it.
pub fn directory(prefix: &str) -> PathBuf {
    let path = std::env::current_dir().unwrap().join(format!(
        "{prefix}-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::create_dir(&path).unwrap();
    path
}
