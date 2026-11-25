//! Package FX-GEN-W2 (FX-DOC1 request 6b): the mark of a finding whose data names the DUT
//! profile it was found against says that profile, in the window's language.

use hbs_schema::{Diagnostic, DiagnosticData, DiagnosticKind, Layer, Severity};
use hbs_text::ByteRange;
use hbs_ui::UiLanguage;
use hbs_workspace::{CheckLayer, Finding, FixState};

/// A bench-layer finding with `data`.
fn finding(data: DiagnosticData) -> Finding {
    Finding {
        diagnostic: Diagnostic {
            severity: Severity::Unresolved,
            layer: Layer::Binding,
            kind: DiagnosticKind("unresolved"),
            range: ByteRange { start: 3, end: 9 },
            message: "목록 프로필의 절차 파일에 이 그룹이 없다.".to_owned(),
            translation: Some((
                hbs_schema::language::Language::English,
                "The listed profile's procedure file has no such group.".into(),
            )),
            data,
        },
        layer: CheckLayer::Bench,
        fix: FixState::NoFixFunction,
    }
}

/// The message of a finding of the listed profile `ecu_b` ends with a line naming it in each
/// language; a finding whose data names no profile has its message as written. Catches: the
/// mark that shows the message alone, so the profile of the data is seen nowhere (the code
/// before FX-GEN-W2).
#[test]
fn a_finding_found_against_a_profile_names_it_on_its_mark() {
    let profiled = finding(DiagnosticData::Profile {
        profile: hbs_schema::Name::new("ecu_b").unwrap(),
        limit: None,
    });
    let korean = hbs_view_source::finding_mark_in(UiLanguage::Korean, &profiled);
    assert_eq!(
        korean.message.as_ref(),
        "목록 프로필의 절차 파일에 이 그룹이 없다.\nDUT 프로필 ecu_b"
    );
    let english = hbs_view_source::finding_mark_in(UiLanguage::English, &profiled);
    assert_eq!(
        english.message.as_ref(),
        "The listed profile's procedure file has no such group.\nDUT profile ecu_b"
    );
    assert_eq!(
        (korean.range.clone(), korean.label.as_ref()),
        (3..9, "풀리지 않음")
    );
    let plain =
        hbs_view_source::finding_mark_in(UiLanguage::Korean, &finding(DiagnosticData::None));
    assert_eq!(
        plain.message.as_ref(),
        "목록 프로필의 절차 파일에 이 그룹이 없다."
    );
}
