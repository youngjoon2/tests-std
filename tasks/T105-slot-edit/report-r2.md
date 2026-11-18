# T105 r2 보고
- Instruction-Rev: 13
- task: T105-slot-edit | round: 2 | status: done
- branch: task/T105-slot-edit | commit: e7da67d8b6964ec96904a5ebef959baae22422bd | gate: PASS

## 변경 요약

슬롯 패널에서 Command·WindowTime·Description, Params 값·키·앞/끝 삽입·삭제, 슬롯 전체 WindowTime 쓰기를 모델의 SlotCommand로 요청한다. 입력 확정은 미리보기 요청이며, 현재 Ready 미리보기의 명시적 반영만 문서를 바꾼다. 단일 Editor의 기존 큐와 이력을 사용한다.

Project에는 공급된 Arc를 그대로 반환하는 catalog 조회 하나만 추가했다. 실행 파일·키트·계획 모델·다른 뷰·매니페스트·lock은 변경하지 않았다. r1 빈 커밋 뒤에 이어서 커밋하며 rebase하지 않았다.

## 수용 기준별 근거

| 기준 | 근거 |
|---|---|
| 1, 1-1 | gate 경로 검사, 기존 시험, catalog_reader_preserves_supplied_arc_and_absence |
| 2 | candidates 단위 시험, alias_candidate_keyboard_selection_preserves_spelling_and_one_undo |
| 3 | missing_and_empty_knowledge_allow_literal_command_confirmation |
| 4 | time_and_description_preserve_literal_text_through_preview_apply_and_undo |
| 5 | params_presentation_tests 5개, params_pair_value_key_insertion_append_and_removal_are_explicit_previews, unresolved_params_keep_raw_reason_and_send_no_pair_command |
| 6 | representative_window_previews_only_changed_rows_and_recomputes_plan: 문서 03 §1 L20의 100/300/1000에서 W=300이면 100·1000 두 행만 변경. 반영 뒤 계획 300, 한 번 undo |
| 7 | legacy_timeout_row_and_slot_time_fail_with_cause_without_changing_source, legacy_timeout_column_error_explains_header_without_mislabeling_other_files |
| 8 | close_query_tracks_draft_calculating_ready_submitted_and_actual_receipt, legacy 실패, stale 및 receipt 실패 시험. 계산/제출 직후는 실행기가 진행하기 전 동일 update에서 단정 |
| 9 | changed_document_makes_preview_stale_and_apply_key_cannot_write_it, undo_receipt_preserves_stale_preview_explanation |
| 10 | two_confirmations_before_execution_show_only_the_latest_preview: 같은 update에서 요청 둘을 확정하고 최신 셀/화면만 게시되는지 확인 |
| 11 | same_value_preview_and_apply_do_not_create_an_undo_step |
| 12 | preview_tests의 다섯 영향·종류·Changed/NoChange/Undetermined·이유·notice, 지식 없음의 셀 목록 시험 |
| 13 | queued_earlier_edit_produces_stale_receipt_without_automatic_resubmission, edit_error_receipt_displays_its_cause_and_never_resubmits |
| 14 | IME·문서 전환·Escape·단일 입력 시험, apply_receipt_preserves_notice_for_a_new_draft_discarded_by_its_publication |
| 15 | 키로 후보 선택/편집/확정/반영/undo, draft_blocks_document_keys_and_escape_restores_undo_redo_save, 기존 T077 키 시험 |
| 16 | close_query_tracks_draft_calculating_ready_submitted_and_actual_receipt, document_switch_discards_draft_but_retains_submitted_document_until_receipt |
| 17 | ten_thousand_rows_and_real_preview_stay_virtualized_with_an_open_input: 실제 1만 행 문서, 한 셀 변경으로 생기는 긴 영향 목록, 입력을 함께 표시. 두 목록 시작·중간·끝의 생성/그리기 행 수 단정 |
| 18 | 아래 사용자 점검표. 실제 Windows 화면·입력은 확인하지 않음 |
| 19 | 이 보고의 키·설계·접점·문구 근거·검증 기록 |

## 설계 결정과 이유

### 입력과 키

한 번에 편집 대상 하나를 연다. 입력 자리는 카드 목록 아래이며 대상 줄·칸 또는 TC/Sequence와 쓸 W를 명시한다. Command는 ComboBox, 다른 값은 TextInput이다. Params 삽입은 한 쌍의 키/값 입력 두 칸을 Tab으로 이동한다. 원래 글자를 trim·숫자 검사·대소문자 보정하지 않는다. 읽을 수 없는 기존 칸은 그 사실을 표시하고 새 값을 받는다. W는 빈 새 입력으로 시작하며 기존 계획 시간을 셀 값으로 대입하지 않는다.

| 키 | 동작 |
|---|---|
| 기존 ↑↓/Home/End/PageUp/PageDown, Enter, Alt+Enter, Alt+↑↓, Alt+PageUp/PageDown | T077 커서·공유 선택·접기·슬롯/TC 이동 유지 |
| F2 | 행 Command / 슬롯 대표 시간 쓰기 / Params 쌍 값 / 끝 삽입 행 |
| Shift+F2 | 행 WindowTime / 쌍 키 |
| Ctrl+F2 | 행 Description |
| Alt+P | Params 펼침/접힘 |
| Insert / Ctrl+Insert / Delete | 선택 쌍 앞 삽입 / 끝 삽입 / 선택 쌍 삭제 미리보기 |
| Enter(입력) | 미리보기 요청 |
| Ctrl+Enter | 현재 Ready 미리보기 반영 |
| Escape | 입력과 미반영 미리보기 버림. 이미 보낸 작업은 철회하지 않고 receipt까지 추적 |
| Ctrl+Z / Ctrl+Y / Ctrl+S | 공유 문서 Undo / Redo / Save. 입력 중에는 전송하지 않음 |

데이터 칸 더블클릭도 같은 편집/Params 펼침 경로다. 단일 클릭과 Enter의 공유 선택은 유지한다. Params 쌍은 공유 선택상 원본 행이지만 로컬 커서는 쌍을 유지한다. 모든 바인딩은 기존 install_keymap에서 문맥과 함께 등록한다. 입력 보호 키맵보다 먼저 등록하며 예약 F키·셸 키를 추가하지 않는다. ComboBox 내부 TextInput의 공개 Cancelled 사건을 구독하여 첫 Escape로 전체 입력을 취소한다. 원시 키 리스너나 IME 우회는 없다.

상단 편집 열기 도구 단추는 단축키로 접근한다. 기존 목록·접기 Tab 순환을 유지하며, 편집 중 나타나는 입력·확정·반영·버리기와 미리보기 목록만 추가로 Tab 순환에 참여한다.

### 준비·미리보기·비용

Params 확장은 원본 RowId의 HashSet이며 저장하지 않는다. 재읽기로 Editor가 바뀌면 다른 ID 공간으로 보고 확장 상태를 비운다. 각 쌍과 끝 삽입 자리는 같은 고정 높이 투영이다. 전체 Params가 미확정이면 일부 쌍도 편집 대상으로 내지 않고 원문·이유를 보인다.

후보는 현재 catalog의 search 순서와 철자를 유지한다. 후보마다 이름/alias 출처와 정식 이름이 보인다. Unicode scalar 위치를 UTF-8 바이트로 옮기며 겹친 일치는 강조 범위의 합집합으로만 합친다. 지식 없음과 빈 지식은 구별한다. 검색과 후보 보관용 복제는 백그라운드이며 요청 정체성·문서/지식 세대·키트의 입력값 검사로 늦은 결과를 버린다.

미리보기는 패널 안의 별도 고정 높이 가상 목록이다. 줄·컬럼·전후 원문·해제 값, 다섯 영향과 이유/근거/notice를 한 줄씩 준비한다. 보이는 영역은 키트 행 높이 여섯 개이며 긴 문구의 전체 값은 키트 툴팁으로 읽는다. 셀 수와 영향 수에 비례한 준비와 Params 투영은 백그라운드다. render는 준비된 값과 보이는 행만 읽는다. 대용량 표시 버퍼의 교체·해제도 백그라운드로 보낸다.

Calculating, Ready, Failed, Stale, Submitted를 구별한다. Ready와 현재성 검사를 모두 통과해야 반영할 수 있고, Submitted는 성공이 아니다. receipt 성공·Stale·편집 오류를 분리하며 자동 재요청·재반영하지 않는다. 문서/결과 교체에 따른 입력 폐기 안내와 낡음 안내는 나중에 도착한 문서 요청 완료 문구가 지우지 않도록 유지한다.

### 문구와 근거

- preview.rs의 slot_error/edit_error/service_error: 접점 2 §14.4, 접점 1 §6.5의 오류 갈래별 한국어. Uncertainty는 presentation.rs의 기존 상수 문구를 재사용한다.
- legacy Timeout: 문서 02 §1 L28과 지시서 결정 7. 다른 컬럼으로 대체하지 않는다.
- 다섯 영향: 문서 03 §6 L79~83, 모델이 제공한 Rule::reference(), ImpactNotice. 이유와 결과를 다시 판정하지 않는다. 출처는 계획(Studio 계산)이다.
- 형식 원천 네 갈래: fix-r2 결정 1~2의 갈래별 한국어. 현재 AuthoringEdit/AuthoringPlan의 Display는 Debug 표현을 포함하므로 원인을 덧붙이지 않는다. 원인 타입 해석·새 의존은 없다.

## gate 출력

실행 명령: `.\ops\env.ps1` 후 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T105-slot-edit\brief.md`. gate의 `-j 2`를 유지했고 동시에 다른 cargo를 실행하지 않았다.

최종 전체 gate: 302.08초. 전체 cargo 시험 요약 합계 1297개 통과, 0개 실패, 0개 무시(단위·통합·문서 시험 포함). 슬롯 패키지 58개 중 새 시험 38개, Project 조회 새 시험 1개다. 개별 대용량 시험의 시간을 별도로 재측정하지 않았고 아래 패키지 실행 시간에 포함했다.

슬롯 패키지 / Project 시험의 최종 출력:

```text
test result: ok. 58 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.51s
test result: ok. 256 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 13.53s
```

최종 gate 마지막 요약부 그대로:

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 21 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-b\Cargo.toml --metadata-path D:\hbstudio-wt\dev-b\target\gate-dependencies-c4c91cc693194ae1ab5ccff41fadd03e.json --workspace --all-features --locked --target x86_64-pc-windows-msvc --config D:\hbstudio-wt\dev-b\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 19 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

이 회차의 앞선 gate 실패는 모두 수정했다. 1차(44.09초)는 on_release Context/App 인자, 2차(28.78초)는 drawing::row 인자 수, 3차(1020.92초)는 기존 Tab 순환과 새 ComboBox 시험의 시험 창 활성화 조건이었다. 기존 시험의 기대값은 바꾸지 않았다. 실패 출력 그대로:

1차:

```text
error[E0308]: mismatched types
    --> crates\hbs_view_slot\src\panel.rs:226:38
     |
 226 |             this.retire_edit_buffers(cx);
     |                  ------------------- ^^ expected `&mut Context<'_, SlotPanel>`, found `&mut App`
     |                  |
     |                  arguments to this method are incorrect
     |
     = note: expected mutable reference `&mut gpui::Context<'_, panel::SlotPanel>`
                found mutable reference `&mut gpui::App`
note: method defined here
    --> crates\hbs_view_slot\src\panel\editing.rs:1005:19
     |
1005 |     pub(super) fn retire_edit_buffers(&mut self, cx: &mut Context<Self>) {
     |                   ^^^^^^^^^^^^^^^^^^^            ----------------------

For more information about this error, try `rustc --explain E0308`.
error: could not compile `hbs_view_slot` (lib) due to 1 previous error
warning: build failed, waiting for other jobs to finish...
[gate] FAIL [clippy]: cargo failed (exit 101)
```

2차:

```text
error: this function has too many arguments (8/7)
  --> crates\hbs_view_slot\src\drawing.rs:79:1
   |
79 | / pub(crate) fn row(
80 | |     index: usize,
81 | |     row: Arc<SlotRow>,
82 | |     style: UiStyle,
...  |
87 | |     owner: gpui::WeakEntity<crate::SlotPanel>,
88 | | ) -> AnyElement {
   | |_______________^
   |
   = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.98.0/index.html#too_many_argume
nts
   = note: `-D clippy::too-many-arguments` implied by `-D warnings`
   = help: to override `-D warnings` add `#[allow(clippy::too_many_arguments)]`

error: could not compile `hbs_view_slot` (lib) due to 1 previous error
warning: build failed, waiting for other jobs to finish...
[gate] FAIL [clippy]: cargo failed (exit 101)
```

3차:

```text
---- tests::editing::alias_candidate_keyboard_selection_preserves_spelling_and_one_undo stdout ----

thread 'tests::editing::alias_candidate_keyboard_selection_preserves_spelling_and_one_undo' (53564) panicked at crates\hbs_view_slot\src\editing_tests.rs:137:9:
assertion failed: combo.is_open()
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

---- tests::keyboard_and_pointer_choose_shared_row_slot_tc_and_jump_headings stdout ----

thread 'tests::keyboard_and_pointer_choose_shared_row_slot_tc_and_jump_headings' (48800) panicked at crates\hbs_view_slot\src\tests.rs:232:9:
assertion failed: view.read(cx).list.read(cx).focus_handle(cx).is_focused(window)


failures:
    tests::editing::alias_candidate_keyboard_selection_preserves_spelling_and_one_undo
    tests::keyboard_and_pointer_choose_shared_row_slot_tc_and_jump_headings

test result: FAILED. 56 passed; 2 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.33s

error: test failed, to rerun pass `-p hbs_view_slot --lib`
[gate] FAIL [tests]: cargo failed (exit 101)
```


## 접점

- Project::catalog() -> Option<&Arc<Catalog>>: set_catalog가 준 Arc 그대로. 접점 2 Project 표 한 줄과 읽기 시험만 추가했다.
- SlotPanel::uncommitted_documents() -> Vec<Entity<OpenDocument>>: 확정 전 입력(조합 포함), Calculating/Ready(낡은 미반영 포함), Submitted 뒤 receipt 전의 문서를 중복 없이 반환한다. 전환 뒤에도 이미 제출한 문서는 receipt까지 남는다. 반영이 끝나거나 미반영 내용을 버리면 해당 보류가 빠진다. 문서 dirty/saving과 별개다.
- 후속 조립 순서: CloseGuard가 기존 문서 dirty/saving 및 원문 뷰 조회에 이 조회를 합쳐 문서별로 중복 제거한다. 확정 전 내용이 있으면 자동 확정하거나 저장으로 대신하지 않는 T073 정책을 유지한다. 이 회차에서는 hbstudio를 바꾸지 않았다.
- editing_frame()/preview_phase()는 headless 시험이 제출한 문구·그리기를 관찰하는 표면이다. 실제 화면 조회가 아니다.

## 지시서와 다른 점, 남은 것

fix-r2의 형식 원천 오류 문구 범위 조정을 반영했다. SourceCorrespondence, DifferentSlotBlock, 접근 가능한 AuthoringPlan 값은 시험했다. AuthoringEdit payload는 승인된 의존성으로 생성할 수 없어 해당 갈래의 값 구성 시험은 하지 못했다. 고정 match 문구만 구현했으며 세부 원인 문구는 F4의 일이다.

닫기 확인 연결과 실제 Windows 모양·IME 확인은 원래 범위대로 남는다. 다른 미완료 사항은 없다.

### 사용자 확인 필요 점검표 (약 10분)

준비: T103과 이 작업이 병합된 main 실행 파일, 설정 1번의 개발 대역 hbs_hilbench_double-classified.exe, 대역 fixtures/classified.csv를 시험 폴더로 복사한 파일. 이번 회차에서 실제 앱을 띄우거나 화면/창 상태를 읽거나 데스크톱 입력을 합성하지 않았다.

1. 명령 칸 후보·이름/alias·한글/BMP 밖 문자 강조를 확인한다.
2. WindowTime과 Params 값/키/앞·끝 삽입/삭제를 편집하고 원문·해제 값 미리보기를 확인한다.
3. 대표 시간 쓰기에서 실제 바뀌는 행만 나오고 새 계획과 입력 W가 혼동되지 않는지 확인한다.
4. 다섯 영향의 계획 출처·미확정 이유·안내, 긴 문구의 툴팁과 두 목록 스크롤을 확인한다.
5. 반영 뒤 한 번 Undo, Redo, 명시적 Save를 확인한다.
6. legacy Timeout의 시간 칸·대표 시간 거절 원인을 확인한다.
7. 키보드만으로 같은 흐름과 Tab 포커스, Escape 한 번 취소를 확인한다.
8. 한글 조합 중 Enter, 조합 확정 뒤 Enter를 확인한다. headless 결과를 실제 Windows IME 인증으로 보지 않는다.
9. 대역과 연동 미검증 표시가 계속 보이는지 확인한다.
10. 닫기 확인은 후속 조립 점검표로 넘긴다. 연결 전에는 슬롯의 확정 전 입력과 미반영 미리보기가 닫기 대화에 포함되지 않는다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

의존성과 lock 변경 없음. 저장소의 키트/원문 뷰/기존 슬롯 뷰 공개 API·시험 패턴을 참고해 작성했다. 새 외부 코드 도입 없음. GPUI 공개 API의 기존 고지(Apache-2.0, 고정 커밋)는 패키지 NOTICE.md에 유지했다. GPL 코드·허용 밖 외부 크레이트를 열거나 옮기지 않았다.

## "연동 미검증"으로 둔 가정

새 가정 없음. 기존 계획의 가정·지식 미확정 표시를 유지한다. 후보 비교는 catalog의 HC-188, CSV/Params 표기는 모델의 HC-146/150 계약을 따른다. 실제 hilbench나 장비를 실행하지 않았다.

## 매니저에게 요청

차단 요청 없음. 후속 조립에서 닫기 조회를 연결하고 사용자 점검표를 수행해야 한다.

## 사용자 지시

> [dev-b] T105 r2: D:\hbstudio-wt\coord\tasks\T105-slot-edit\fix-r2.md를 읽고 수행
