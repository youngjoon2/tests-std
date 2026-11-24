use hbs_text::{ChangedLines, Patch, ReviewedEditError, TextBuffer, TextDocument, changed_lines};
use proptest::prelude::*;

proptest! {
    #[test]
    fn accepting_one_step_preserves_every_other_byte_and_one_undo_restores_its_basis(
        bom in any::<bool>(), crlf in any::<bool>(),
        label in "[a-z가-힣]{1,12}",value in 1_u32..10000,
        second in any::<bool>(),
    ){
        let mark=if bom {"\u{feff}"}else{""};
        let nl=if crlf {"\r\n"}else{"\n"};
        let step_a=format!("  step {label}\r\n    wait 1 ms{nl}");
        let step_b=format!("  step B\n    wait 2 ms{nl}");
        let head=format!("{mark}test EXAMPLE{nl}");
        let gap="# keep exact\r\n";
        let new_a=step_a.replace("wait 1 ms",&format!("wait {value} s"));
        let new_b=step_b.replace("wait 2 ms","wait 12 s");
        let old=format!("{head}{step_a}{gap}{step_b}");
        let proposed=format!("{head}{new_a}{gap}{new_b}");
        let expected=if second {format!("{head}{step_a}{gap}{new_b}")}else{format!("{head}{new_a}{gap}{step_b}")};
        let mut buffer=TextBuffer::new(TextDocument::parse(old.as_bytes()).unwrap());
        let copy=TextDocument::parse(proposed.as_bytes()).unwrap();
        let rev=buffer.revision();
        let chunks=changed_lines(&buffer.snapshot(),&copy).unwrap();
        prop_assert_eq!(chunks.len(),2);
        let chosen=chunks[usize::from(second)].patch(&copy).unwrap();
        buffer.apply_at(rev,std::slice::from_ref(&chosen)).unwrap();
        let accepted=buffer.snapshot();
        prop_assert_eq!(accepted.as_bytes(),expected.as_bytes());
        let current=buffer.revision();
        prop_assert_eq!(buffer.apply_at(rev,&[chosen]),Err(ReviewedEditError::Stale{expected:rev,current}));
        buffer.undo().unwrap();
        let restored=buffer.snapshot();
        prop_assert_eq!(restored.as_bytes(),old.as_bytes());
        prop_assert!(buffer.revision()>current);
    }
}

#[test]
fn accepting_several_fragments_handles_bom_only_eof_and_changed_endings() {
    for (old, new, expected) in [
        ("\u{feff}", "\n", "\u{feff}\n"),
        ("x\nsame\nz\r\n", "\u{feff}a\nsame\nz\n", "a\nsame\nz\n"),
        ("one\r\nsame\nend", "one\nsame\n", "one\nsame\n"),
        ("", "\u{feff}", ""),
    ] {
        let mut buf = TextBuffer::new(TextDocument::parse(old.as_bytes()).unwrap());
        let copy = TextDocument::parse(new.as_bytes()).unwrap();
        let patches: Vec<Patch> = changed_lines(&buf.snapshot(), &copy)
            .unwrap()
            .into_iter()
            .map(|c: ChangedLines| c.patch(&copy).unwrap())
            .collect();
        let basis = buf.revision();
        buf.apply_at(basis, &patches).unwrap();
        assert_eq!(buf.snapshot().as_bytes(), expected.as_bytes());
        buf.undo().unwrap();
        assert_eq!(buf.snapshot().as_bytes(), old.as_bytes());
    }
}
