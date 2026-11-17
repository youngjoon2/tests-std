//! Actual CLI argument failures, bounded by a kernel wait; no hilbench process.
#![cfg(windows)]
#![allow(clippy::expect_used)]
use std::{
    ffi::{OsString, c_void},
    fs,
    os::windows::{io::AsRawHandle, process::CommandExt},
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

#[link(name = "kernel32")]
unsafe extern "system" {
    fn WaitForSingleObject(handle: *mut c_void, milliseconds: u32) -> u32;
}

fn invoke(args: &[OsString], cwd: &Path) -> std::process::Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_hbs_hilbench_probe"))
        .args(args)
        .current_dir(cwd)
        .creation_flags(0x0800_0000)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .expect("only the built probe with invalid arguments");
    // SAFETY: a live Child owns this handle throughout the wait. Only this probe
    // process is killed on failure; no hilbench or other process is involved.
    let status = unsafe { WaitForSingleObject(child.as_raw_handle(), 10_000) };
    if status != 0 {
        let _ = child.kill();
        let _ = child.wait();
        panic!("probe argument validation did not terminate within 10 seconds: {status}");
    }
    child
        .wait_with_output()
        .expect("reap probe and read its short usage diagnostic")
}
#[test]
fn executable_reports_wrong_count_and_existing_destination_with_usage() {
    let target = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("crates")
        .parent()
        .expect("workspace")
        .join("target");
    let root = (0..)
        .find_map(|suffix| {
            let path = target.join(format!("T089-cli-{}-{suffix}", std::process::id()));
            match fs::create_dir(&path) {
                Ok(()) => Some(path),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => None,
                Err(e) => panic!("reserve own directory: {e}"),
            }
        })
        .expect("reserve");
    let workspace = root.join("empty-workspace");
    fs::create_dir(&workspace).expect("workspace");
    let report = root.join("report.json");
    fs::write(&report, b"FAKE-ONLY-existing").expect("original file");
    let args = [
        PathBuf::from(env!("CARGO_BIN_EXE_hbs_hilbench_probe")).into_os_string(),
        workspace.clone().into_os_string(),
        report.clone().into_os_string(),
    ];
    for supplied in [
        Vec::new(),
        args[..2].to_vec(),
        [args.to_vec(), vec!["extra".into()]].concat(),
        args.to_vec(),
    ] {
        let output = invoke(&supplied, &root);
        assert_eq!(output.status.code(), Some(1));
        let error = String::from_utf8(output.stderr).expect("UTF-8 diagnostic");
        assert!(error.contains("Usage: hbs_hilbench_probe"));
        assert!(error.contains(if supplied.len() == 3 {
            "AlreadyExists"
        } else {
            "ExpectedThreePaths"
        }));
        assert_eq!(fs::read(&report).expect("preserved"), b"FAKE-ONLY-existing");
        assert_eq!(fs::read_dir(&workspace).expect("untouched").count(), 0);
    }
    fs::remove_dir_all(root).expect("remove only successful test directory");
}
