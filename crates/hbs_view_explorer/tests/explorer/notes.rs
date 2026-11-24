//! The note of an open refusal that contract 27 row a2 added (`hbs_view_explorer.md` 49.4.2;
//! S2-CG decisions 21 item 5): a line over the line-length limit. The other refusals are the
//! surface tests' (`surface/strings.rs`). `OpenError::Buffer` cannot be built here: its
//! `EditError` is `hbs_text`'s, which this crate does not depend on (49.14 reading 2).

use hbs_view_explorer::open_error_note;
use hbs_workspace::{LINE_MAX_BYTES, OpenError};

#[test]
fn a_line_over_the_limit_names_the_line_its_length_and_the_limit() {
    let limit = LINE_MAX_BYTES;
    assert_eq!(limit, 65_536);
    assert_eq!(
        open_error_note(
            hbs_ui::UiLanguage::Korean,
            &OpenError::LineTooLong {
                line: 2,
                bytes: 65_537,
                limit,
            }
        )
        .as_ref(),
        "쓸 수 없음(줄이 너무 긺: 2줄 65537바이트, 한도 65536바이트)"
    );
    assert_eq!(
        open_error_note(
            hbs_ui::UiLanguage::Korean,
            &OpenError::LineTooLong {
                line: 10_000,
                bytes: 1_048_576,
                limit,
            }
        )
        .as_ref(),
        "쓸 수 없음(줄이 너무 긺: 10000줄 1048576바이트, 한도 65536바이트)"
    );
    // The values are shown as given, not checked against each other.
    assert_eq!(
        open_error_note(
            hbs_ui::UiLanguage::Korean,
            &OpenError::LineTooLong {
                line: 1,
                bytes: 0,
                limit: 0,
            }
        )
        .as_ref(),
        "쓸 수 없음(줄이 너무 긺: 1줄 0바이트, 한도 0바이트)"
    );
}
