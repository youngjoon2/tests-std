//! `Version::parse`, `VersionReq::parse` and `VersionReq::matches` (`hbs_bench.md`,
//! versions; S2-C plan OD-13 (a)): real at contract time. The tables are written by hand from
//! the rules of the description document.

use hbs_bench::{Version, VersionReq};

fn version(major: u64, minor: u64, patch: u64) -> Version {
    Version {
        major,
        minor,
        patch,
    }
}

fn caret(major: u64, minor: Option<u64>, patch: Option<u64>) -> VersionReq {
    VersionReq::Caret {
        major,
        minor,
        patch,
    }
}

#[test]
fn a_version_is_three_plain_numbers() {
    assert_eq!(Version::parse("0.1.0"), Some(version(0, 1, 0)));
    assert_eq!(Version::parse("1.2.3"), Some(version(1, 2, 3)));
    assert_eq!(Version::parse("10.20.30"), Some(version(10, 20, 30)));
    assert_eq!(
        Version::parse("18446744073709551615.0.0"),
        Some(version(u64::MAX, 0, 0))
    );
    for refused in [
        "",
        "1",
        "1.2",
        "1.2.3.4",
        "01.2.3",
        "1.02.3",
        "1.2.03",
        "v1.2.3",
        "1.2.3-alpha",
        "1.2.3+build",
        " 1.2.3",
        "1.2.3 ",
        "1..3",
        "+1.2.3",
        "-1.2.3",
        "1.2.x",
        "18446744073709551616.0.0",
        "１.2.3",
    ] {
        assert_eq!(Version::parse(refused), None, "{refused:?}");
    }
}

#[test]
fn a_requirement_is_exact_or_caret() {
    assert_eq!(
        VersionReq::parse("=0.1.0"),
        Some(VersionReq::Exact(version(0, 1, 0)))
    );
    assert_eq!(VersionReq::parse("^1"), Some(caret(1, None, None)));
    assert_eq!(VersionReq::parse("^0.2"), Some(caret(0, Some(2), None)));
    assert_eq!(
        VersionReq::parse("^1.2.3"),
        Some(caret(1, Some(2), Some(3)))
    );
    for refused in [
        "",
        "1.2.3",
        "1",
        "=1",
        "=1.2",
        "^",
        "^1.2.3.4",
        "^01",
        "^1.x",
        "~1.2",
        "*",
        ">=1.0.0",
        "^ 1",
        "= 1.2.3",
        "^1, ^2",
        "=1.2.3-rc",
        "^-1",
    ] {
        assert_eq!(VersionReq::parse(refused), None, "{refused:?}");
    }
}

/// `major.minor.patch` of a version in a table.
type Triple = (u64, u64, u64);

/// Exact is equality; caret keeps the leftmost part that is not 0 among those written.
#[test]
fn the_caret_rule_keeps_the_leftmost_part_that_is_not_zero() {
    let table: [(&str, &[Triple], &[Triple]); 8] = [
        ("=0.1.0", &[(0, 1, 0)], &[(0, 1, 1), (0, 0, 9), (1, 1, 0)]),
        ("^1", &[(1, 0, 0), (1, 9, 9)], &[(0, 9, 9), (2, 0, 0)]),
        ("^1.2", &[(1, 2, 0), (1, 3, 0)], &[(1, 1, 9), (2, 0, 0)]),
        ("^1.2.3", &[(1, 2, 3), (1, 9, 0)], &[(1, 2, 2), (2, 0, 0)]),
        ("^0", &[(0, 0, 0), (0, 9, 9)], &[(1, 0, 0)]),
        (
            "^0.2",
            &[(0, 2, 0), (0, 2, 9)],
            &[(0, 1, 9), (0, 3, 0), (1, 2, 0)],
        ),
        ("^0.0", &[(0, 0, 0), (0, 0, 9)], &[(0, 1, 0)]),
        ("^0.0.3", &[(0, 0, 3)], &[(0, 0, 2), (0, 0, 4), (0, 1, 3)]),
    ];
    for (written, taken, refused) in table {
        let Some(requirement) = VersionReq::parse(written) else {
            panic!("{written} is a requirement");
        };
        for (major, minor, patch) in taken {
            assert!(
                requirement.matches(&version(*major, *minor, *patch)),
                "{written} takes {major}.{minor}.{patch}"
            );
        }
        for (major, minor, patch) in refused {
            assert!(
                !requirement.matches(&version(*major, *minor, *patch)),
                "{written} refuses {major}.{minor}.{patch}"
            );
        }
    }
    // The largest major has no next major: every version of it is taken from the floor up.
    let top = caret(u64::MAX, None, None);
    assert!(top.matches(&version(u64::MAX, 7, 0)));
    assert!(!top.matches(&version(u64::MAX - 1, 0, 0)));
}

/// Versions are ordered by their three numbers, not by their text.
#[test]
fn versions_are_ordered_by_their_numbers() {
    assert!(version(0, 10, 0) > version(0, 9, 0));
    assert!(version(1, 0, 0) > version(0, 99, 99));
    assert!(version(1, 2, 3) == version(1, 2, 3));
}
