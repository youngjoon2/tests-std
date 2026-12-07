//! The user folder of a supervised worker (package TEST-STORE).
//!
//! A program asks Windows for the user's app data folders (`SHGetKnownFolderPath`), and Windows
//! forms them from the process's `USERPROFILE`. The supervisor gives each worker a `USERPROFILE`
//! of its own under `target\testkit\`, so whatever a supervised test starts finds its app data
//! there, and nothing of the person whose PC runs the tests is read or written.
//!
//! Windows does not document that, so the worker does not trust it: it asks Windows itself before
//! its test body runs, and fails when the answer is not the folder it was given. A folder that is
//! not there is the call's failure, never another folder.

use crate::{scratch, supervisor};
use std::{
    ffi::{OsString, c_void},
    fs,
    os::windows::ffi::OsStringExt,
    path::{Path, PathBuf},
    ptr, slice,
};

/// The variable Windows forms the known folders from: a fixed value a child process is given
/// (`quality-rules.md` ST-7), set here and nowhere else. Source: no document. Seen on Windows 11
/// (build 26200), with an inherited environment and with one of `SystemRoot` and this variable
/// alone; without it Windows gives the folders of the person at the PC. Every worker sees it again
/// before its test ([`check`]).
pub(crate) const VARIABLE: &str = "USERPROFILE";

#[repr(C)]
struct Guid(u32, u16, u16, [u8; 8]);

/// `FOLDERID_LocalAppData`.
const LOCAL_APP_DATA: Guid = Guid(
    0xF1B3_2785,
    0x6FBA,
    0x4FCF,
    [0x9D, 0x55, 0x7B, 0x8E, 0x7F, 0x15, 0x70, 0x91],
);

#[link(name = "shell32")]
unsafe extern "system" {
    fn SHGetKnownFolderPath(
        folder: *const Guid,
        flags: u32,
        token: *mut c_void,
        path: *mut *mut u16,
    ) -> i32;
}

#[link(name = "ole32")]
unsafe extern "system" {
    fn CoTaskMemFree(memory: *mut c_void);
}

/// Makes the folders Windows must find in the (new, empty) user folder of one worker.
pub(crate) fn prepare(test_name: &str, user: &Path) {
    for folder in ["Local", "Roaming"] {
        let folder = user.join("AppData").join(folder);
        if let Err(error) = fs::create_dir_all(&folder) {
            panic!(
                "supervised test {test_name}: creating {} failed: {error}",
                folder.display()
            );
        }
    }
}

/// Fails unless Windows forms this worker's local app data folder in the user folder its
/// supervisor made.
pub(crate) fn check(test_name: &str) {
    if let Err(problem) = judge(&given(), local_app_data()) {
        panic!("worker of {test_name}: {problem}; the test was not run");
    }
}

/// Whether `found`, the answer of Windows, is the local app data folder of the user folder `user`
/// of a test, or what is wrong. The words name no folder that is not a test's.
fn judge(user: &Path, found: Result<PathBuf, i32>) -> Result<(), String> {
    if !user.starts_with(scratch::testkit_root()) {
        return Err(format!("its {VARIABLE} is not a folder of target\\testkit"));
    }
    match found {
        Ok(found) if found == user.join("AppData").join("Local") => Ok(()),
        Ok(_) => Err(format!(
            "Windows does not form the local app data folder from {VARIABLE} on this PC, so a program the test starts would use the app data of the person at this PC"
        )),
        Err(code) => Err(format!(
            "the local app data folder of {} is not known ({code:#010x})",
            user.display()
        )),
    }
}

fn given() -> PathBuf {
    PathBuf::from(std::env::var_os(VARIABLE).unwrap_or_default())
}

/// The answer of Windows, or the call's result code.
fn local_app_data() -> Result<PathBuf, i32> {
    let mut text: *mut u16 = ptr::null_mut();
    // SAFETY: the folder id lives for the call, no token is given (the current user), and the
    // call writes one pointer.
    let code = unsafe { SHGetKnownFolderPath(&LOCAL_APP_DATA, 0, ptr::null_mut(), &mut text) };
    if code < 0 {
        return Err(code);
    }
    // SAFETY: the call succeeded, so `text` is a NUL-terminated wide string it allocated. It is
    // read up to its NUL before it is freed, once.
    let found = unsafe {
        let mut length = 0;
        while *text.add(length) != 0 {
            length += 1;
        }
        let found = OsString::from_wide(slice::from_raw_parts(text, length));
        CoTaskMemFree(text.cast());
        found
    };
    Ok(PathBuf::from(found))
}

/// The user folder of this worker, under `target\testkit\`: the app data folders of this process
/// and of what it starts are `AppData\Local` and `AppData\Roaming` in it. The supervisor makes it
/// with the case folder and removes it when the case passes.
///
/// # Panics
///
/// Outside a supervised worker: there the app data folders are those of the person at this PC,
/// and no program that uses them may be started.
pub fn user_folder() -> PathBuf {
    if !supervisor::in_worker() {
        panic!(
            "user_folder was called outside a supervised worker: what it starts would use the app data of the person at this PC"
        );
    }
    given()
}

/// The environment variables of a child that gets no other: with them it finds its app data in
/// [`user_folder`]. A child with a cleared environment finds that of the person at this PC.
///
/// # Panics
///
/// As [`user_folder`].
pub fn user_environment() -> Vec<(OsString, OsString)> {
    vec![(VARIABLE.into(), user_folder().into_os_string())]
}

/// Removes the user folder of a case that passed.
pub(crate) fn remove(test_name: &str, user: &Path) {
    if let Err(error) = fs::remove_dir_all(user) {
        panic!(
            "supervised test {test_name} passed, but removing its user folder {} failed: {error}",
            user.display()
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        Limits, Role, run_bounded, supervise,
        supervisor::{BARRIER, WORKER_MARKER},
    };
    use std::{
        io::Write,
        os::windows::process::CommandExt,
        process::{Command, Stdio},
        time::Duration,
    };

    const LIMITS: Limits = Limits {
        case: Duration::from_secs(60),
        reap: Duration::from_secs(30),
    };
    /// The inert argument that opens [`asking_program`].
    const GATE: &str = "hbs-testkit asks for the app data";
    const ASKED: &str = "hbs-testkit local app data: ";

    /// The arguments of this test executable for [`asking_program`] alone.
    fn asking() -> [OsString; 5] {
        [
            "--exact",
            "user::tests::asking_program",
            "--nocapture",
            "--skip",
            GATE,
        ]
        .map(OsString::from)
    }

    /// The folder [`asking_program`] was told, from its stdout.
    fn told(stdout: &[u8]) -> PathBuf {
        let text = std::str::from_utf8(stdout).unwrap();
        let (_, rest) = text.split_once(ASKED).unwrap();
        PathBuf::from(rest.lines().next().unwrap())
    }

    /// Catches a supervisor that no longer gives its worker a user folder, and one given only to
    /// the worker: the worker, a program it starts, and a program it starts with no environment
    /// but `user_environment` are all told the local app data folder of the worker's user folder.
    #[test]
    fn a_worker_and_what_it_starts_have_their_app_data_under_target() {
        if supervise(
            "user::tests::a_worker_and_what_it_starts_have_their_app_data_under_target",
            LIMITS,
        ) == Role::Supervisor
        {
            return;
        }
        let user = user_folder();
        assert!(user.starts_with(scratch::testkit_root()));
        let local = user.join("AppData").join("Local");
        assert!(local.is_dir() && user.join("AppData").join("Roaming").is_dir());
        assert!(local_app_data() == Ok(local.clone()));
        let program = std::env::current_exe().unwrap();
        let case = std::env::current_dir().unwrap();
        let ran = run_bounded(&program, &asking(), &case, b"", LIMITS);
        assert!(told(&ran.stdout) == local);
        let ran = Command::new(&program)
            .args(asking())
            .env_clear()
            .envs(user_environment())
            .env("SystemRoot", std::env::var_os("SystemRoot").unwrap())
            .creation_flags(crate::job::CREATE_NO_WINDOW)
            .output()
            .unwrap();
        assert!(told(&ran.stdout) == local);
    }

    /// Says the local app data folder Windows gives this process.
    #[test]
    fn asking_program() {
        if std::env::args().any(|arg| arg == GATE) {
            println!("{ASKED}{}", local_app_data().unwrap().display());
        }
    }

    #[test]
    fn passed_worker() {
        let name = "user::tests::passed_worker";
        if std::env::args().any(|arg| arg == format!("{WORKER_MARKER}{name}")) {
            assert_eq!(supervise(name, LIMITS), Role::Worker);
        }
    }

    /// Catches a worker that runs its test although Windows does not give it the user folder of
    /// its supervisor: one outside `target\testkit`, and one whose app data folder is not there.
    #[test]
    fn a_worker_whose_app_data_is_not_its_own_runs_no_test() {
        if supervise(
            "user::tests::a_worker_whose_app_data_is_not_its_own_runs_no_test",
            LIMITS,
        ) == Role::Supervisor
        {
            return;
        }
        let case = std::env::current_dir().unwrap();
        let outside = scratch::testkit_root().parent().unwrap().join("EXAMPLE");
        let empty = scratch::reserve(&case, "empty-user");
        let cases = [
            (
                outside,
                "its USERPROFILE is not a folder of target\\testkit",
            ),
            (empty, "the local app data folder of "),
        ];
        for (user, reason) in cases {
            let name = "user::tests::passed_worker";
            // A worker launch like the supervisor's, but for its user folder.
            let mut worker = Command::new(std::env::current_exe().unwrap())
                .args(["--exact", name, "--nocapture", "--test-threads=1", "--skip"])
                .arg(format!("{WORKER_MARKER}{name}"))
                .current_dir(&case)
                .env(VARIABLE, &user)
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .creation_flags(crate::job::CREATE_NO_WINDOW)
                .spawn()
                .unwrap();
            worker.stdin.take().unwrap().write_all(&[BARRIER]).unwrap();
            let ended = worker.wait_with_output().unwrap();
            let stderr = String::from_utf8_lossy(&ended.stderr);
            assert_eq!(ended.status.code(), Some(101), "{stderr}");
            assert!(
                stderr.contains(&format!("worker of {name}: {reason}")),
                "{stderr}"
            );
        }
    }

    /// A Windows that does not form the folder from the variable stops the worker before its
    /// test. Catches any other folder taken for the worker's own (the one of the person at the PC,
    /// the user folder itself, one below the right one) and a message that names it.
    #[test]
    fn another_folder_than_the_workers_own_is_refused() {
        let user = scratch::testkit_root().join("user-EXAMPLE");
        let local = user.join("AppData").join("Local");
        assert_eq!(judge(&user, Ok(local.clone())), Ok(()));
        for other in [
            PathBuf::from(r"C:\EXAMPLE0001\Local"),
            user.clone(),
            local.join("EXAMPLE0001"),
        ] {
            let problem = judge(&user, Ok(other)).unwrap_err();
            assert!(
                problem.starts_with("Windows does not form the local app data folder"),
                "{problem}"
            );
            assert!(!problem.contains("EXAMPLE0001"), "{problem}");
        }
        assert!(judge(&user, Err(-2_147_024_893)).is_err());
    }

    /// Catches a user folder given where nothing is redirected.
    #[test]
    fn outside_a_worker_there_is_no_user_folder() {
        assert!(std::panic::catch_unwind(user_folder).is_err());
        assert!(std::panic::catch_unwind(user_environment).is_err());
    }
}
