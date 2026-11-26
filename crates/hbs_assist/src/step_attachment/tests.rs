use super::*;
use hbs_agent::AttachmentId;
use hbs_text::TextBuffer;

const SCRIPT: &[u8] = b"uses supply main\n\ntest Review\n  step Delay\n    wait 1 ms\n  # power the bench\n  step Power\n    main.set voltage=12V limit=1A\n\n    wait 1 ms\n  step\n    wait 2 ms\n  teardown\n    main.off\n";

fn doc(bytes: &[u8]) -> Arc<TextDocument> {
    Arc::new(TextDocument::parse(bytes).unwrap())
}
/// The id of line `number` (from 1) of `document`.
fn line(document: &TextDocument, number: usize) -> LineId {
    document.lines()[number - 1].id
}
fn picked(document: &TextDocument, number: usize) -> Option<StepRange> {
    step_at(document, line(document, number))
}
fn text(document: &TextDocument, range: ByteRange) -> &str {
    document.text(range).unwrap()
}

/// FR-GAP-18 (UC-6.2 flow 1): the step a line of the selection is in, with the title of its
/// test, its own title and its lines, and the bytes the review takes for it (the comment above
/// it is its own). Catches the whole test or file taken for a step, a step's lines counted from
/// 0 or without its owned comment, a line between two steps given to one of them, and a line
/// outside every step (the head, the teardown) given a step.
#[test]
fn the_step_of_a_selected_line_is_its_innermost_step_with_its_test_lines_and_bytes() {
    let document = doc(SCRIPT);
    let delay = picked(&document, 5).unwrap();
    assert_eq!(
        (
            delay.test.as_ref(),
            delay.step.as_deref(),
            delay.first,
            delay.last
        ),
        ("Review", Some("Delay"), 4, 5)
    );
    assert_eq!(
        text(&document, delay.range),
        "  step Delay\n    wait 1 ms\n"
    );
    assert_eq!(delay.line, line(&document, 4));
    // The comment above a step and the blank line inside it are the step's.
    for number in [6, 7, 8, 9, 10] {
        let power = picked(&document, number).unwrap();
        assert_eq!(
            (power.step.as_deref(), power.first, power.last),
            (Some("Power"), 6, 10),
            "line {number}"
        );
        assert_eq!(
            text(&document, power.range),
            "  # power the bench\n  step Power\n    main.set voltage=12V limit=1A\n\n    wait 1 ms\n"
        );
    }
    let untitled = picked(&document, 12).unwrap();
    assert_eq!(
        (untitled.step.as_deref(), untitled.first, untitled.last),
        (None, 11, 12)
    );
    for outside in [1, 2, 3, 13, 14] {
        assert_eq!(picked(&document, outside), None, "line {outside}");
    }
}

/// FR-GAP-18 (judgment 96 wave 3, decision 2): the copy carries the step's bytes as they are
/// under one first line that names the file, the lines, the test, the step and the digest of
/// the document, and the agent's lines go back in the step's place and nowhere else. Catches a
/// copy of the whole file, a header without the base digest, bytes put back at another place,
/// a changed first line taken as part of the step, a last line glued to the next one, and a
/// proposal of other bytes taken as this copy's.
#[test]
fn the_copy_is_one_first_line_and_the_step_bytes_and_the_edit_goes_back_in_place() {
    let original = doc(SCRIPT);
    let range = picked(&original, 5).unwrap();
    let step = StepAttachment::new(original.clone(), range.clone(), "example.hbt").unwrap();
    let digest = crate::proposal::digest(&original);
    let header = format!(
        "# hbstudio: lines 4-5 of example.hbt (test Review, step Delay), base {}. The lines below this one take the place of those lines. Keep this line as it is.\n",
        digest.as_str()
    );
    assert_eq!(
        step.copy.as_bytes(),
        format!("{header}  step Delay\n    wait 1 ms\n").as_bytes()
    );
    let edited = doc(format!("{header}  step Delay\n    wait 2 ms\n").as_bytes());
    let whole = String::from_utf8(SCRIPT.to_vec()).unwrap().replacen(
        "    wait 1 ms\n",
        "    wait 2 ms\n",
        1,
    );
    assert_eq!(step.merge(&edited).unwrap().as_bytes(), whole.as_bytes());
    // The lines end as the step's last line did.
    let unended = doc(format!("{header}  step Delay\n    wait 2 ms").as_bytes());
    assert_eq!(step.merge(&unended).unwrap().as_bytes(), whole.as_bytes());
    // An emptied copy takes the step out.
    let emptied = doc(header.as_bytes());
    assert_eq!(
        step.merge(&emptied).unwrap().as_bytes(),
        String::from_utf8(SCRIPT.to_vec())
            .unwrap()
            .replacen("  step Delay\n    wait 1 ms\n", "", 1)
            .as_bytes()
    );
    let refused = step
        .merge(&doc(b"  step Delay\n    wait 2 ms\n"))
        .unwrap_err();
    assert_eq!(
        crate::refusal_message(&refused).text(crate::Language::Korean),
        "사본의 step 범위 첫 줄이 바뀜"
    );
    assert_eq!(
        crate::refusal_message(&refused).text(crate::Language::English),
        "The first line of the step range copy changed"
    );
    let buffer = TextBuffer::new((*step.copy).clone());
    let proposal = |base: Arc<TextDocument>| Proposal {
        id: AttachmentId(3),
        base_revision: buffer.revision(),
        base,
        target: edited.clone(),
    };
    let mapped = step.whole(proposal(step.copy.clone())).unwrap();
    assert_eq!(mapped.base.as_bytes(), SCRIPT);
    assert_eq!(mapped.target.as_bytes(), whole.as_bytes());
    assert_eq!(
        (mapped.id, mapped.base_revision),
        (AttachmentId(3), buffer.revision())
    );
    assert!(matches!(
        step.whole(proposal(original.clone())),
        Err(ReviewRefusal::Stale)
    ));
}

/// Package FX-AI2: the next request carries the step copy an earlier turn left, cut from the
/// whole document the review keeps. The same first line heads the step's bytes of that
/// document, and putting them back gives that document again; the review of the next turn is of
/// the original with them. Catches a continued copy that holds the original step (the earlier
/// turn's change lost), the whole document, a new first line, and a document changed outside
/// the step cut as if it were not.
#[test]
fn a_step_copy_continues_from_the_document_an_earlier_turn_left() {
    let original = doc(SCRIPT);
    let range = picked(&original, 5).unwrap();
    let step = StepAttachment::new(original.clone(), range, "example.hbt").unwrap();
    let header = String::from_utf8(step.copy.as_bytes().to_vec())
        .unwrap()
        .split_inclusive('\n')
        .next()
        .unwrap()
        .to_owned();
    let left = String::from_utf8(SCRIPT.to_vec()).unwrap().replacen(
        "  step Delay\n    wait 1 ms\n",
        "  step Delay\n    wait 2 ms\n    wait 3 ms\n",
        1,
    );
    let continued = step.continued(&doc(left.as_bytes())).unwrap();
    assert_eq!(
        continued.copy.as_bytes(),
        format!("{header}  step Delay\n    wait 2 ms\n    wait 3 ms\n").as_bytes()
    );
    assert_eq!(continued.original.as_bytes(), SCRIPT);
    assert_eq!(
        continued.merge(&continued.copy).unwrap().as_bytes(),
        left.as_bytes()
    );
    // Unchanged in the next turn, the proposal is still of the whole document the earlier turn
    // left.
    let unchanged = Proposal {
        id: AttachmentId(4),
        base_revision: TextBuffer::new((*original).clone()).revision(),
        base: continued.copy.clone(),
        target: continued.copy.clone(),
    };
    let whole = continued.whole(unchanged).unwrap();
    assert_eq!(
        (whole.base.as_bytes(), whole.target.as_bytes()),
        (SCRIPT, left.as_bytes())
    );
    // Every change gone (all of them rejected): the copy is the step as it was.
    assert_eq!(
        step.continued(&original).unwrap().copy.as_bytes(),
        step.copy.as_bytes()
    );
    let outside = left.replacen("uses supply main", "uses supply aux", 1);
    let refused = step.continued(&doc(outside.as_bytes())).unwrap_err();
    assert_eq!(
        crate::refusal_message(&refused).text(crate::Language::Korean),
        "step 범위 밖이 바뀐 사본"
    );
    assert_eq!(
        crate::refusal_message(&refused).text(crate::Language::English),
        "Copy changed outside the step range"
    );
}

/// A step of a CRLF document: the first line ends with CRLF and a last line without an ending
/// is closed with CRLF. Catches LF forced into a CRLF document.
#[test]
fn a_crlf_step_keeps_its_line_endings() {
    let original =
        doc(b"test Review\r\n  step Only\r\n    wait 1 ms\r\n  teardown\r\n    wait 1 ms\r\n");
    let range = picked(&original, 3).unwrap();
    assert_eq!((range.first, range.last), (2, 3));
    let step = StepAttachment::new(original.clone(), range, "crlf.hbt").unwrap();
    let copy = String::from_utf8(step.copy.as_bytes().to_vec()).unwrap();
    let (header, body) = copy.split_once("\r\n").unwrap();
    assert!(header.starts_with("# hbstudio: lines 2-3 of crlf.hbt (test Review, step Only)"));
    assert_eq!(body, "  step Only\r\n    wait 1 ms\r\n");
    let edited = doc(format!("{header}\r\n  step Only\r\n    wait 5 ms").as_bytes());
    assert_eq!(
        step.merge(&edited).unwrap().as_bytes(),
        b"test Review\r\n  step Only\r\n    wait 5 ms\r\n  teardown\r\n    wait 1 ms\r\n"
    );
}

/// The copy's name says the lines it holds and keeps the extension. Catches the whole file's
/// name, which a whole-file copy of the same document takes.
#[test]
fn the_copy_name_holds_the_lines() {
    let document = doc(SCRIPT);
    let range = picked(&document, 5).unwrap();
    assert_eq!(copy_name("example.hbt", &range), "example.lines-4-5.hbt");
    assert_eq!(copy_name("noext", &range), "noext.lines-4-5");
}
