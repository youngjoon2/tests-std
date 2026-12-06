//! The handoff file: what the stages here found that the stages of tools\gate.ps1 read
//! (tools\README.md, "Handoff file"). UTF-8 records, each ended by a NUL character (a path of git
//! never holds one): the record's kind, a tab, its value.
//!
//! - `handoff 1`: the first record, the version of this layout.
//! - `tree <path>`: the tree checked, a full path.
//! - `crate <name>`: each `crate` entry of the scope file (core mode).
//! - `changed <path>` and `changed-vendor <path>`: each changed path since the base (core mode),
//!   outside `vendor/` and below it, in ordinal order.
//! - `file <path>` and `vendor-file <path>`: the tree's files, outside `vendor/` and below it.
//! - `stage <name>`: each stage that ran here, in order.
//! - `end <number>`: the last record, with the number of records before it. A file without it,
//!   or with another number, was not written whole.

use crate::format::Files;
use crate::inputs::Inputs;
use crate::paths::below_vendor;

pub const VERSION: &str = "1";

/// The records written so far.
struct Records {
    out: String,
    count: usize,
}

impl Records {
    fn record(&mut self, kind: &str, value: &str) {
        self.out.push_str(kind);
        self.out.push('\t');
        self.out.push_str(value);
        self.out.push('\0');
        self.count += 1;
    }
}

pub fn bytes(inputs: &Inputs, files: &Files, stages: &[&str]) -> Vec<u8> {
    let mut records = Records {
        out: String::new(),
        count: 0,
    };
    records.record("handoff", VERSION);
    records.record("tree", &inputs.tree.display().to_string());
    if let Some(scope) = &inputs.scope {
        for name in &scope.crates {
            records.record("crate", name);
        }
    }
    for path in &inputs.changed {
        let kind = if below_vendor(path) {
            "changed-vendor"
        } else {
            "changed"
        };
        records.record(kind, path);
    }
    for path in &files.outside {
        records.record("file", path);
    }
    for path in &files.vendor {
        records.record("vendor-file", path);
    }
    for stage in stages {
        records.record("stage", stage);
    }
    let count = records.count.to_string();
    records.record("end", &count);
    records.out.into_bytes()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::args::Run;
    use crate::scope::Scope;
    use std::path::PathBuf;

    #[test]
    fn every_kind_in_its_order() {
        let inputs = Inputs {
            run: Run::Core {
                scope: "s.txt".to_string(),
            },
            tree: PathBuf::from("X:\\a b\\\u{D55C}"),
            scope: Some(Scope {
                base: "0123456789abcdef0123456789abcdef01234567".to_string(),
                paths: vec!["**".to_string()],
                protected: Vec::new(),
                crates: vec!["hbs_a".to_string(), "hbs_b".to_string()],
            }),
            changed: vec!["Vendor/x/y.rs".to_string(), "docs/a\tb.md".to_string()],
            handoff: None,
        };
        let files = Files {
            outside: vec!["docs/a\tb.md".to_string()],
            vendor: vec!["vendor/x/y.rs".to_string()],
        };
        assert_eq!(
            String::from_utf8_lossy(&bytes(&inputs, &files, &["inputs", "format"])),
            "handoff\t1\0tree\tX:\\a b\\\u{D55C}\0crate\thbs_a\0crate\thbs_b\0\
             changed-vendor\tVendor/x/y.rs\0changed\tdocs/a\tb.md\0file\tdocs/a\tb.md\0\
             vendor-file\tvendor/x/y.rs\0stage\tinputs\0stage\tformat\0end\t10\0"
        );
    }
}
