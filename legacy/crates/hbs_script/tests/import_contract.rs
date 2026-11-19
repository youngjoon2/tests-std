#![allow(clippy::unwrap_used, clippy::expect_used)]
mod support;
use hbs_script::*;
use support::*;

#[test]
fn doc02_send_expect_has_exact_source_and_six_cells() {
    // Document 02 section 1 L9-L11; T081 decision 5, unequal window strings.
    let input = format!(
        "{HEADER}1,1,SendCanMsgOnce,network=A;id=0x123;data=01 02,300,송신\n1,1,ExpectCanRx,network=B;id=0x123;data=01 02,0,수신\n"
    );
    let imported = import_csv(input.as_bytes()).unwrap();
    assert_eq!(
        imported.source,
        concat!(
            "tc 1\n",
            "  slot 1\n",
            "    SendCanMsgOnce @300 network=A;id=0x123;data=01 02 | 송신\n",
            "    ExpectCanRx @0 network=B;id=0x123;data=01 02 | 수신\n"
        )
    );
    assert_eq!(imported.csv_to_source, [None, Some(3), Some(4)]);
    assert_import(input.as_bytes(), &imported);
    assert_eq!(
        cells(
            &Document::from_text(&imported.source)
                .generate()
                .unwrap()
                .bytes
        ),
        cells(input.as_bytes())
    );
}

#[test]
fn doc02_context_uses_shared_window_and_separate_slot() {
    // Document 02 section 3 L51-L54. No command knowledge, including Wait.
    let input = format!(
        "{HEADER}1,1,SetContextValue,key=counter;value=3,0,저장\n1,1,ExpectContextValue,contextVar=counter;expected=3;op=EQ,0,확인\n1,2,Wait,waitTime=100,0,100ms 직접 대기\n"
    );
    let imported = import_csv(input.as_bytes()).unwrap();
    assert_eq!(
        imported.source,
        concat!(
            "tc 1\n  slot 1 window 0\n",
            "    SetContextValue key=counter;value=3 | 저장\n",
            "    ExpectContextValue contextVar=counter;expected=3;op=EQ | 확인\n",
            "  slot 2 window 0\n    Wait waitTime=100 | 100ms 직접 대기\n"
        )
    );
    assert_import(input.as_bytes(), &imported);
}

#[test]
fn header_rejections_return_causes_without_a_source() {
    // T081 decision 2; document 02 section 1 L28; HC-147, no header repair.
    assert_eq!(
        import_csv(b"\xff"),
        Err(ImportError::Csv(hbs_doc::ParseError::InvalidUtf8 {
            valid_up_to: 0,
            error_len: Some(1)
        }))
    );
    for input in ["", "# fake\n\n", "1,1,Fake,,,\n"] {
        assert_eq!(
            import_csv(input.as_bytes()),
            Err(ImportError::MissingHeader)
        );
    }
    assert_eq!(
        import_csv(HEADER.replace("WindowTime", "Timeout").as_bytes()),
        Err(ImportError::Header(hbs_doc::HeaderStatus::LegacyTimeout))
    );
    for header in [
        HEADER.replace("Command", "command"),
        HEADER.replace("TC#,Sequence", "Sequence,TC#"),
        HEADER.replace(",Description", ""),
        HEADER.replace("Description", "Description,Extra"),
    ] {
        assert_eq!(
            import_csv(header.as_bytes()),
            Err(ImportError::Header(hbs_doc::HeaderStatus::Unresolved))
        );
    }
}

#[test]
fn comments_blanks_whitespace_bom_and_endings_keep_order() {
    // T081 decisions 3/4; document 02 section 1 L27. Explicit byte fixture.
    let input = format!(
        "\u{feff} \t# before\r\n\r\n{HEADER}1,1,Fake,,,\r\n\t \r\n# between\r\n\r\n1,1,Fake,,,\r# end"
    );
    let imported = import_csv(input.as_bytes()).unwrap();
    assert!(input.as_bytes().starts_with(b"\xef\xbb\xbf"));
    assert!(input.contains("\r\n") && input.contains("\r#"));
    assert!(!input.ends_with(['\r', '\n']));
    assert!(
        imported
            .source
            .starts_with("# before\n\ntc 1\n  slot 1\n    Fake @\"\"\n")
    );
    assert_eq!(imported.raw.len(), 1);
    assert_eq!(imported.raw[0].csv_line, 5);
    assert_eq!(
        imported.raw[0].reasons,
        [RawReason::UnresolvedLine(
            hbs_doc::Uncertainty::WhitespaceOnlyLine
        )]
    );
    assert_import(input.as_bytes(), &imported);
}

#[test]
fn malformed_cells_and_all_ambiguous_quote_continuations_are_raw() {
    // T081 decision 3; hbs_doc interface 3.3/3.4; no recovery of quoted lines.
    for body in [
        "broken\r\n1,1,,,,\rtoo,many,cells,for,this,fake,row\n1,1,Fake,,,last",
        "1,1,Fake,\"open\n# still quoted\r\n\nsecond\",,\n1,2,Fake,,,\n",
        "1,1,Fake,\"unclosed",
        "1,1,Fa\"ke,,,\n1,1,\"Fake\"tail,,,\n",
    ] {
        let input = format!("{HEADER}{body}");
        let imported = import_csv(input.as_bytes()).unwrap();
        assert!(!imported.raw.is_empty());
        assert_import(input.as_bytes(), &imported);
    }
    let bad = import_csv(format!("{HEADER}1,1,Fa\"ke,,,\n").as_bytes()).unwrap();
    assert!(matches!(
        bad.raw[0].reasons[0],
        RawReason::Cell {
            index: 2,
            reason: hbs_doc::Uncertainty::CsvQuotePlacement
        }
    ));
    let empty = import_csv(format!("{HEADER}1,1,,,,\n").as_bytes()).unwrap();
    assert_eq!(empty.raw[0].reasons, [RawReason::EmptyCommand]);
}

#[test]
fn numbers_are_never_repaired_and_non_identity_diagnostics_do_not_force_raw() {
    // HC-149 and T081 decision 3; Params/WindowTime are literal strings.
    for number in ["x", "-", "", "0", "01", " 1", "+1", "18446744073709551616"] {
        for (tc, seq) in [(number, "1"), ("1", number)] {
            let input = format!("{HEADER}{tc},{seq},Fake,,,\n");
            let imported = import_csv(input.as_bytes()).unwrap();
            assert_eq!(imported.raw.len(), 1);
            assert!(matches!(
                imported.raw[0].reasons[0],
                RawReason::Identity { .. }
            ));
            assert_import(input.as_bytes(), &imported);
        }
    }
    let input =
        format!("{HEADER}1,1,UnknownFake,broken param,not-a-time,-\n1,1,-,-,not-a-time,-\n");
    let imported = import_csv(input.as_bytes()).unwrap();
    assert!(imported.raw.is_empty());
    assert_import(input.as_bytes(), &imported);
}

#[test]
fn blocks_follow_physical_order_and_raw_disables_shared_windows() {
    // T081 decision 5: same TC/slot strings are grouped only while contiguous
    // among structured rows. Comments/blanks/raw do not close the current block.
    let input = format!(
        "{HEADER}2,2,Fake,,,\n# same\n\n2,2,Fake,,,\n1,3,Fake,,0,\n2,2,Fake,,0,\nbroken\n2,2,Fake,,0,\n"
    );
    let imported = import_csv(input.as_bytes()).unwrap();
    assert_eq!(
        imported.source,
        "tc 2\n  slot 2 window \"\"\n    Fake\n# same\n\n    Fake\ntc 1\n  slot 3 window 0\n    Fake\ntc 2\n  slot 2\n    Fake @0\nraw \"broken\\n\"\n    Fake @0\n"
    );
    assert_import(input.as_bytes(), &imported);
    let shared = import_csv(fixtures::IMPORT_CSV.as_bytes()).unwrap();
    assert_eq!(shared.raw.len(), 1);
    assert_import(fixtures::IMPORT_CSV.as_bytes(), &shared);
}

#[test]
fn every_generated_neighbor_boundary_is_checked_even_across_the_removed_header() {
    // T081 r2 decisions 1/2, including pre-header raw and trailing quote context.
    for (input, previous, next) in [
        (format!("{HEADER}broken\r\r"), 2, 3),
        (format!("{HEADER}broken\r\r\n"), 2, 3),
        (format!("{HEADER} \r\r"), 2, 3),
        (format!(" \r{HEADER}\n"), 1, 3),
        (format!("{HEADER}1,1,Fake,,0,\nbroken\r\r# after\n"), 3, 4),
    ] {
        assert_eq!(
            import_csv(input.as_bytes()),
            Err(ImportError::Boundary {
                previous_csv_line: previous,
                next_csv_line: next,
                reason: BoundaryJoin::CarriageReturnLineFeed
            })
        );
    }
    // Raw CR followed by content is safe; two raw CR terminators stay separate.
    for body in [
        "broken\r# next\n",
        "broken\r1,1,Fake,,,\n",
        "broken\rbroken\r",
        "1,1,Fake,\"open\r\r",
    ] {
        let input = format!("{HEADER}{body}");
        assert_import(input.as_bytes(), &import_csv(input.as_bytes()).unwrap());
    }
}
