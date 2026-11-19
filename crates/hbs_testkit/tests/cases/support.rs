//! Shared helpers of the integration tests.

use hbs_testkit::Limits;
use std::{
    any::Any,
    fs::{self, File},
    io::Write,
    os::windows::fs::OpenOptionsExt,
    panic::{self, AssertUnwindSafe},
    path::Path,
    time::Duration,
};

/// Limits of every supervised test here: generous, they only bound a broken case.
pub const LIMITS: Limits = Limits {
    case: Duration::from_secs(180),
    reap: Duration::from_secs(30),
};

/// Limits of a program that is expected to end by itself.
pub const PROGRAM_LIMITS: Limits = Limits {
    case: Duration::from_secs(60),
    reap: Duration::from_secs(30),
};

/// Runs `action`, which must panic, and returns its panic message.
pub fn panic_message(action: impl FnOnce()) -> String {
    let payload = match panic::catch_unwind(AssertUnwindSafe(action)) {
        Ok(()) => panic!("the action was expected to panic"),
        Err(payload) => payload,
    };
    text_of(payload)
}

fn text_of(payload: Box<dyn Any + Send>) -> String {
    match payload.downcast::<String>() {
        Ok(text) => *text,
        Err(payload) => match payload.downcast::<&'static str>() {
            Ok(text) => (*text).to_owned(),
            Err(_) => "<panic payload is neither String nor &str>".to_owned(),
        },
    }
}

/// Asserts that `message` holds every piece of `expected`.
pub fn assert_holds(message: &str, expected: &[&str]) {
    for piece in expected {
        assert!(message.contains(piece), "missing {piece:?} in:\n{message}");
    }
}

/// A file only this process may open, holding its process identifier. Another process can read
/// or remove it only after this process has ended.
pub fn lifetime_file(path: &Path) -> File {
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .share_mode(0)
        .open(path)
        .unwrap();
    write!(file, "{}", std::process::id()).unwrap();
    file
}

/// Reads a lifetime file written by another process: proof that the process started and ended.
pub fn ended_process(path: &Path) -> u32 {
    let pid: u32 = fs::read_to_string(path)
        .unwrap_or_else(|error| panic!("{} is still held or missing: {error}", path.display()))
        .parse()
        .unwrap();
    assert_ne!(pid, 0);
    assert_ne!(pid, std::process::id());
    pid
}
