//! FX-ASK2 (ADR 0043): a record of version 4 whose person lines a person answered, in the words
//! of both languages. The hand record `fixtures/s9/operator/answered.run.jsonl` is put in a run
//! folder and opened from disk: each `ask` line's judging row has the person's answer as its
//! value and `사람의 답` as its origin (ux 3), and the verdict of a line whose wait reached its
//! limit has its reason in ux 3's fixed words.
use super::fx_ui2e::{all_rows, has, open_record, record_folder};
use super::*;

const RECORD: &str = include_str!("../../../../fixtures/s9/operator/answered.run.jsonl");

/// Acceptance 4 (the results view): the new reason and origin read in both languages. The slips:
/// `이 버전이 모르는 값 operator_timeout` on the verdict (before the package), the origin of an
/// `ask` shown `알 수 없음` (the judging line holds none of its own), the answer dropped or shown
/// as its record spelling, an `ask` row given a device's origin.
#[gpui::test]
fn the_answers_of_a_person_read_with_their_origin_in_both_languages(cx: &mut TestAppContext) {
    let root = hbs_testkit::scratch_dir("results-person");
    // The hand record's masked members of its header (`hbs_wire.md` 8) written as a run writes
    // them: the folder's run and time, and a kind of path the reader takes.
    let record = RECORD
        .replacen(r#""run":"*""#, r#""run":"00000001""#, 1)
        .replacen(
            r#""started_utc":"*""#,
            r#""started_utc":"20260101T000000Z""#,
            1,
        )
        .replace(r#""path_kind":"*""#, r#""path_kind":"as_received""#);
    let folder = record_folder(&root, "00000001", &record);
    for (lang, expected, unknown) in [
        (
            hbs_ui::UiLanguage::Korean,
            [
                "시뮬레이션 실행 · 판정 불가(운영자 응답 시간 넘김) · Not answered in time",
                "사건 7 · 시뮬레이션 · 값 예 · 출처 사람의 답",
                "사건 14 · 시뮬레이션 · 값 아니오 · 출처 사람의 답",
                "사건 18 · 시뮬레이션 · 값 운영자 응답 시간 넘김 · 출처 사람의 답",
            ],
            "이 버전이 모르는 값",
        ),
        (
            hbs_ui::UiLanguage::English,
            [
                "Simulation run · Indeterminate (Operator did not answer in time) · Not answered in time",
                "Event 7 · Simulation · Value Yes · Origin Operator answer",
                "Event 14 · Simulation · Value No · Origin Operator answer",
                "Event 18 · Simulation · Value Operator did not answer in time · Origin Operator answer",
            ],
            "Value unknown to this version",
        ),
    ] {
        let (mut v, view, services) = crate::support::open_in(cx, lang);
        open_record(&mut v, &services, &folder);
        let rows = all_rows(&mut v, &view);
        for line in expected {
            assert!(has(&rows, line), "{lang:?} {line}: {rows:#?}");
        }
        assert!(
            rows.iter().all(|row| !row.contains(unknown)),
            "{lang:?}: {rows:#?}"
        );
    }
    fs::remove_dir_all(root).unwrap_or_else(|e| panic!("{e}"));
}
