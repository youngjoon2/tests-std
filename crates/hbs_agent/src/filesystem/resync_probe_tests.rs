//! T047 r2 decision 12: the excluded new outward-alias case, observed on this PC.
//! This is not a portability requirement or a prerequisite for the safety tests.
//! Existing outside files remain protected, including aliases from prior turns.
#![allow(clippy::unwrap_used)]

use super::*;
use std::os::windows::fs::OpenOptionsExt;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(0);

fn reserve_tree() -> PathBuf {
    let target =
        fs::canonicalize(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target")).unwrap();
    loop {
        let candidate = target.join(format!(
            "t047-hardlink-probe-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        // TS-12: a collision is not ownership. Never inspect or reuse its contents.
        match fs::create_dir(&candidate) {
            Ok(()) => return candidate,
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => panic!("reserve probe directory: {e}"),
        }
    }
}

#[test]
fn excluded_new_outward_alias_can_share_future_writes_on_this_windows_host() {
    for exclusive in [false, true] {
        let base = reserve_tree();
        let root = base.join("workspace");
        let outside = base.join("outside");
        fs::create_dir(&root).unwrap();
        fs::create_dir(&outside).unwrap();
        let original = root.join("fake.csv");
        let alias = outside.join("alias.csv");
        let guard = DirectoryGuard::acquire(&root, false).unwrap();
        let mut file = if exclusive {
            // Ordinary, unprivileged-intent file IO: no BACKUP_SEMANTICS, no
            // privilege changes. Stronger sharing than the current create helper.
            OpenOptions::new()
                .write(true)
                .create_new(true)
                .share_mode(0)
                .open(&original)
                .unwrap()
        } else {
            // The existing handle-relative FILE_CREATE helper pins the name and
            // denies data-write/delete sharing. It is not changed by this probe.
            create_new(&root, &guard, "fake.csv").unwrap()
        };

        // Deterministic check/use interval: after create and before the first
        // byte is written, the simulated actor creates a new OUTSIDE alias.
        // This is deliberately distinct from replacing an attachment with an
        // inbound hardlink to a pre-existing outside file (T047 AC6/11).
        fs::hard_link(&original, &alias).unwrap();
        assert!(fs::rename(&original, root.join("moved.csv")).is_err());
        assert!(fs::remove_file(&original).is_err());
        file.write_all(b"fake bytes written after alias creation")
            .unwrap();
        file.sync_all().unwrap();
        drop(file);

        // Decision 12: this records local behavior outside the resync guarantee.
        // Microsoft documents that hardlinks share the file's data and sharing:
        // https://learn.microsoft.com/windows/win32/api/winbase/nf-winbase-createhardlinkw
        // Its sharing rule does not promise that no new directory entry can be
        // made. The successful creation under share_mode(0) is a local finding.
        assert_eq!(
            fs::read(&alias).unwrap(),
            b"fake bytes written after alias creation"
        );
        assert_eq!(fs::read(&original).unwrap(), fs::read(&alias).unwrap());

        // No recursive deletion and no links to real user data. Remove only the
        // two names and the directories exclusively created by this test.
        fs::remove_file(&alias).unwrap();
        fs::remove_file(&original).unwrap();
        drop(guard);
        fs::remove_dir(root).unwrap();
        fs::remove_dir(outside).unwrap();
        fs::remove_dir(&base).unwrap();
        assert!(!base.exists());
    }
}
