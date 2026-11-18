# T105 r2 리뷰 (첫 리뷰)
- task: T105-slot-edit | round: 2 | reviewed_commit: e7da67d8b6964ec96904a5ebef959baae22422bd
- main_at_review: c99e3d56d5db274b2c2f9d9492c7a4a30787f65d | merge_tree: 20a303d8ca7750f6cdb62f31dcde022b3a197617
- gate_on_merge: PASS | verdict: PASS

리뷰어: reviewer-hbstudio-3. 리뷰 깊이: 전체(`brief.md`, `fix-r2.md`). r1(`44e67bb`, 빈 커밋)은 막힘 보고라 리뷰하지 않았다. 이것이 첫 리뷰다. 지시서 초안은 reviewer-hbstudio-1이 썼다.

## 수행한 검증

| 단계 | 결과 |
|---|---|
| 0 | review-3 깨끗함. 시작 때 여유 commit 11.9 GiB, 다른 cargo 빌드 하나(reviewer-2) |
| 1~2 | main = `c99e3d5…`(지시서의 기준 a47b624 뒤에 T103이 들어감). detached |
| 3 | `git merge --no-ff --no-edit e7da67d…` 충돌 없음 |
| 4 | merge_tree `20a303d8ca7750f6cdb62f31dcde022b3a197617` |
| 5 | main의 gate 사본(`-j 2`)을 `-Tree D:\hbstudio-wt\review-3 -Brief …\T105-slot-edit\brief.md -ChangeBase c99e3d5…`로 돌렸다. PASS, 649초. PowerShell 도구에서 직접 돌렸다. `env.ps1` 출력에 `cpus=14,15`. `test result: ok` 130번(통과 합계 1,316), 대소문자를 가린 `FAILED` 0번. hbs_view_slot 58, hbs_project 256, hbstudio 31개 |
| 6 | `git diff c99e3d5...e7da67d`의 제품 코드와 README를 처음부터 끝까지 읽었고, 시험은 수용 기준별로 읽었다. 바뀐 경로 19개(아래). 모두 수정 가능 경로 안이다 |
| 7 | 변이 스물(아래) |

- 바뀐 경로 19개: `crates/hbs_project/src/service.rs`(+5), `crates/hbs_project/src/service/tests.rs`(+25), `docs/interfaces/hbs_project.md`(한 줄), `crates/hbs_view_slot/**`(NOTICE, README, `candidates.rs`, `drawing.rs`, `lib.rs`, `panel.rs`, `panel/editing.rs`, `presentation.rs`, `preview.rs`와 시험 파일 일곱). `hbstudio`, `hbs_ui`, `hbs_plan`, 다른 뷰, 매니페스트, lock은 바뀌지 않았다.
- T103의 `hbstudio` 시험 31개(슬롯 뷰에 기대는 셋 포함: `frame().rows`가 비지 않음, `slot-fold-label`, 편집기 바탕색)가 이 시험 병합 트리에서 통과했다.
- 파일 IO: 제품 코드에 새 파일 IO가 없다. 저장은 기존 `DocumentCommand::Save`다. 시험의 가짜 CSV는 `target\` 아래 폴더에 쓰고 지운다. 그래서 백업 권한 맥락의 재실행은 하지 않았다.

### 구현을 읽기 전에 정한 기대값(지시서, fix-r2, 문서 02·03, 접점 문서에서)

| 입력·상태 | 기대 | 근거 |
|---|---|---|
| `set_catalog(Some(a))` 뒤 `catalog()` / `set_catalog(None)` 뒤 | 같은 Arc(`ptr_eq`) / None | 결정 3, 수용 기준 1-1 |
| 명령 칸, 질의 "fake" | `Catalog::search` 순서(명령 순서 → 이름 → alias 순서) 그대로. label은 일치한 철자, detail은 명령 이름과 이름/alias | 결정 3, 접점 5 §3 |
| 한글(3바이트)·BMP 밖(4바이트)이 든 이름 | 강조 범위 = 앞 글자들의 UTF-8 길이 합부터. 예: `Fake한글🧪AbAba`에서 `글🧪A`는 7..15 | 결정 3, 수용 기준 2 |
| alias 후보를 고름 | 미리보기의 Command 셀이 전 → alias 철자 | 결정 3 |
| 지식 없음 / 빈 지식 | "명령 지식 없음" / "명령 지식에 명령이 없음". 후보 없이도 입력한 글자로 확정 | 결정 3, 수용 기준 3 |
| WindowTime·Description에 둘레 공백, 쉼표, 큰따옴표, 한글 | 그 글자 그대로가 해제 값. 숫자 검사 없음 | 결정 4, T075 결정 5, 수용 기준 4 |
| Params 쌍 | 쌍마다 고정 높이 한 줄. 값·키·넣기·빼기가 각각 미리보기. 생략·`key=`·`0`·`false`가 다르게 보인다 | 결정 5, AC-2.2 |
| Params 전체가 미확정 | 쌍 편집이 열리지 않고 원문과 이유 | 결정 5, 접점 1 6.5 |
| Action 100·300, Expect 1000의 슬롯에 W=300 | 미리보기는 100과 1000의 두 행. 300의 행은 없다. 반영 뒤 셋 다 300이고 대표 시간은 계획의 공유 관측(300, 합산 아님). W를 대표 시간으로 바로 보이지 않는다 | 문서 03 §1 L19~22, 수용 기준 6 |
| legacy `Timeout` 헤더 파일의 시간 칸·대표 시간 쓰기 | 원인이 보이는 실패. 파일과 문서가 그대로. 다른 칸으로 대신 쓰지 않는다 | 문서 02 §1 L28, 결정 7, 수용 기준 7 |
| 미리보기 상태 | 계산 중 / 원인(모든 `SlotError` 갈래의 한국어, 형식 원천 넷은 문구만) / 셀과 다섯 영향 또는 "바뀌는 것 없음" / 낡음 "다시 계산해야 함", 반영 불가 / Submitted는 성공으로 보이지 않음 | 결정 7, fix-r2, 매니저 답(형식 원천은 문구만), 수용 기준 8·9 |
| 계산 중 두 번째 확정 / 같은 값 | 화면은 두 번째 미리보기 / "바뀌는 것 없음", 이력 단계 없음 | 수용 기준 10·11 |
| 영향 | "계획(Studio 계산)" 출처. 지식이 없으면 미확정 이유, 셀 목록은 있다 | 결정 7·10, 문서 03 §6, 수용 기준 12 |
| receipt의 Stale·편집 오류 | 원인을 보인다. 자동 재계산·재제출 없음 | 결정 7, 수용 기준 13 |
| 입력 | 하나뿐. 보이는 문서가 바뀌면 버리고 알린다. Escape는 입력과 미리보기를 버린다. 조합 중 Enter는 미리보기를 요청하지 않는다 | 결정 2, 수용 기준 14 |
| 키 | 문맥이 있고 `install_text_input_keymap` 앞. F5·F6·F9·F10·F11과 셸 키(Ctrl+Alt+←/→/M) 없음. 입력 중 Ctrl+Z·Y·S를 보내지 않는다 | 결정 8, 수용 기준 15 |
| 닫기 조회 | 입력, Calculating·Ready 미리보기, Submitted 뒤 receipt 전의 문서를 알린다. 끝나거나 버리면 빠진다 | 결정 9, 수용 기준 16 |
| 1만 행 문서와 열린 입력·미리보기 목록 | 만드는 행이 보이는 범위에 비례 | PF-2, 수용 기준 17 |

구현과 시험은 위와 맞는다. 다른 점은 "결함"에 적는다.

### 읽은 것

- `hbs_project`: `Project::catalog() -> Option<&Arc<Catalog>>`가 `self.catalog.as_ref()`를 돌려줄 뿐이다. 다른 동작은 바뀌지 않았다. 접점 문서 Project 표에 한 줄. 시험은 `ptr_eq`와 None을 본다.
- 후보(`candidates.rs`): 백그라운드에서 `Catalog::search` 결과를 순서 그대로 펼친다. label은 일치한 철자, detail은 "명령 <이름> · 이름|alias N", id는 명령 index와 이름/alias index라 같은 철자도 서로 다르다. 위치는 문자 경계 표로 UTF-8 바이트 범위로 옮기고, 겹친 일치는 합집합으로 합친다(키트가 겹친 강조를 받지 않는다). catalog가 없으면 "명령 지식 없음", 명령이 0개면 "명령 지식에 명령이 없음"이다.
- 편집(`panel/editing.rs`)
  - 입력은 `Draft` 하나다. 열린 입력이 있으면 다른 편집을 열지 않는다. 명령 칸은 `ComboBox`, 나머지는 `TextInput`, 쌍 넣기는 키·값 두 칸이다. 고른 후보는 그 철자를 입력값에 넣고 바로 미리보기를 요청한다.
  - 입력을 열 때의 stamp와 지식 세대를 기억한다. 패널이 다시 그려질 때(`refresh_edit`)나 확정할 때 그것이 바뀌었으면 입력을 버리고 "보이는 문서나 결과가 바뀌어 확정 전 입력을 버렸습니다"를 보인다. 보이는 문서가 바뀌면 `leave_edit_document`가 같은 일을 한다.
  - 확정은 조합 중이면 아무것도 하지 않는다. 입력한 글자를 그대로 `SlotCommand`에 넣고 `request_slot_preview`만 부른다. `hbs_doc::Edit`을 만들지 않는다.
  - 상태: 모델의 `slot_preview()`가 이 요청 id가 아니면 "다른 미리보기 요청으로 대체됨". Submitted를 낡음보다 먼저 본다. Failed는 `slot_error`의 문구, Ready인데 낡았으면 "문서가 바뀌어 다시 계산해야 함 · 반영할 수 없음", Ready의 표시 준비가 끝나기 전에는 계산 중이다.
  - 반영(`can_apply`)은 입력이 없고, Ready이고, 보이는 문서가 그 문서이고, 표시 준비가 끝났고, 모델의 미리보기가 같은 id의 Ready이고 낡지 않았을 때만이다. 반영하면 (문서, id)를 `pending`에 넣고 receipt를 기다린다. receipt의 성공·실패는 그 문구로 보이고, 자동으로 다시 요청하지 않는다. 다른 문서로 옮긴 뒤 실패가 오면 그 파일 경로와 함께 알린다.
  - Escape(`DiscardPreview`)는 입력과 미리보기를 버린다. 이미 보낸 반영은 철회하지 않고 receipt까지 `pending`에 남긴다.
  - Ctrl+Z·Y·S는 입력이 열려 있으면 보내지 않고 안내를 보인다. receipt 문구는 원래 문서의 것일 때만 보인다.
  - `uncommitted_documents()`: `pending`의 문서, 입력의 문서, Calculating·Ready·Stale·Submitted 미리보기의 문서를 중복 없이.
  - 큰 버퍼(미리보기 행, 후보, 원문)의 해제는 백그라운드로 보낸다.
- 미리보기 표시(`preview.rs`): 셀마다 "줄 N · 칸 · 원문 「전」 → 「후」 · 해제 값 …"(빈 값은 "「」(빈 값)", 미확정은 이유). 계획 대응 미확정 이유, 다섯 영향마다 "계획(Studio 계산) · 종류 · Changed/NoChange/Undetermined · 이유", 미확정 이유, `Rule::reference()`, 가정(연동 미검증), notice. `SlotError` 13갈래와 `EditError` 전 갈래, `ServiceError`의 한국어 문구. legacy Timeout은 WindowTime 칸이고 헤더 상태가 `LegacyTimeout`일 때만 그 문구다.
- Params 표시(`presentation.rs`): 쌍마다 키·값과 상태 라벨("빈 값(키는 있음)", "0 글자", "false 글자", "글자 값", dash). Params 전체가 미확정이거나 쌍의 키를 읽을 수 없으면 쌍 행을 하나도 만들지 않고 원문과 이유를 행 주석에 둔다. 펼침은 원래 Analysis의 RowId 집합이고, Editor가 바뀌면 비운다. 쌍 행 준비와 투영은 백그라운드다.
- 키: F2·Shift+F2·Ctrl+F2·Alt+P·Ctrl+Enter·Escape·Ctrl+Z/Y/S는 `HbsSlot` 문맥, Insert·Ctrl+Insert·Delete는 `HbsSlotList` 문맥. 모두 기존 `install_keymap`에서 등록한다. 셸 키(Ctrl+Alt+←/→/M)와 예약 F키가 없다. T077의 키는 그대로다.
- 그리기: 편집 단추 줄은 고정 수, 미리보기 목록은 키트 가상 목록(행 높이 여섯 개 자리, 막대)이다. 셀 더블클릭은 그 행이 그대로일 때만 같은 편집 경로를 연다.

### 변이 (review-3에서 하나씩 적용하고 `cargo test --locked -j 2 -p hbs_view_slot --lib`를 돌린 뒤 되돌렸다. P20만 `-p hbs_project --lib catalog_reader`)

변이 전마다 여유 commit이 8 GiB 이상이고 다른 cargo 빌드가 하나 이하인지 확인했다(결정 기록 37). 잡힌 열일곱은 시험 이름을 적으려고 한 번 더 돌렸고 결과가 같았다.

| # | 변이 | 결과 |
|---|---|---|
| P1 | 후보 강조에 문자 위치를 바이트 위치로 그대로 쓴다 (결정 3) | 잡힘: `korean_and_supplementary_characters_highlight_utf8_bytes`, `overlapping_hits_form_the_same_highlight_union_without_duplicate_candidates`, `alias_candidate_keyboard_selection_preserves_spelling_and_one_undo` |
| P2 | 후보 label을 일치한 철자 대신 명령의 정식 이름으로 (결정 3) | 잡힘: 넷(`search_order_and_duplicate_spellings_keep_their_own_identity_and_source`, `query_and_selected_spelling_keep_spaces_case_and_alias_exactly`, `alias_candidate_…` 등) |
| P3 | 빈 지식을 "명령 지식 없음"으로 합친다 (수용 기준 3) | 잡힘: `missing_empty_and_no_matching_knowledge_are_distinct`, `missing_and_empty_knowledge_allow_literal_command_confirmation` |
| P4 | 확정한 입력을 trim해서 명령에 넣는다 (결정 4) | 잡힘: `time_and_description_preserve_literal_text_through_preview_apply_and_undo` 등 셋 |
| P5 | Params 전체가 미확정이어도 쌍 넣기를 연다 (결정 5) | 잡힘: `unresolved_params_keep_raw_reason_and_send_no_pair_command` |
| P7 | legacy Timeout의 원인 문구를 쓰지 않는다 (결정 7) | 잡힘: `legacy_timeout_column_error_explains_header_without_mislabeling_other_files`, `legacy_timeout_row_and_slot_time_fail_with_cause_without_changing_source` |
| P8 | 낡은 Ready 미리보기를 낡음으로 보이지 않는다 (수용 기준 9) | 잡힘: `changed_document_makes_preview_stale_and_apply_key_cannot_write_it`, `undo_receipt_preserves_stale_preview_explanation` |
| P9 | 미리보기 표시 준비의 결과를 요청 id와 대조하지 않는다 (수용 기준 10) | 살아남음. 관찰 1 |
| P10 | "바뀌는 것 없음" 행을 만들지 않는다 (수용 기준 11) | 잡힘: `no_change_keeps_all_five_unknown_plan_impacts_and_their_reason` |
| P12 | 확정의 조합 검사를 지운다 (수용 기준 14) | 살아남음. 관찰 1 |
| P13 | 보이는 문서가 바뀌어 입력을 버릴 때 알리지 않는다 (결정 2) | 잡힘: `document_switch_discards_draft_but_retains_submitted_document_until_receipt` |
| P14 | 입력 중에도 Ctrl+Z·Y·S를 보낸다 (결정 8) | 잡힘: `draft_blocks_document_keys_and_escape_restores_undo_redo_save` |
| P15 | 닫기 조회에서 receipt 전의 제출 문서를 뺀다 (결정 9) | 잡힘: `document_switch_discards_draft_but_retains_submitted_document_until_receipt` |
| P16 | 닫기 조회에서 열린 입력의 문서를 뺀다 (결정 9) | 잡힘: `close_query_tracks_draft_calculating_ready_submitted_and_actual_receipt` 등 셋 |
| P17 | 입력이 열려 있어도 다른 편집을 연다 (결정 2) | 잡힘: `ten_thousand_rows_and_real_preview_stay_virtualized_with_an_open_input` |
| P18 | Submitted 문구를 "문서에 반영됨"으로 (결정 7) | **살아남음**(58개 통과). F1 |
| P19 | 영향 행에서 "계획(Studio 계산)" 출처를 뺀다 (결정 7) | 잡힘: `no_change_keeps_all_five_unknown_plan_impacts_and_their_reason` |
| P20 | `Project::catalog()`가 늘 None (결정 3) | 잡힘: `catalog_reader_preserves_supplied_arc_and_absence` |
| P22 | `0` 값의 상태 라벨을 보통 글자 값과 같게 (AC-2.2) | 잡힘: `params_expand_below_parent_and_shared_selection_stays_on_parent` |
| P26 | 쌍 앞에 넣기가 끝에 넣는다 (결정 5) | 잡힘: `params_pair_value_key_insertion_append_and_removal_are_explicit_previews` |

모두 컴파일되었고 잡힌 것은 시험의 단정에서 실패했다. 소스를 되돌렸고 `git status --porcelain`이 비었다.

## 수용 기준 대조

| 기준 | 판정 | 근거 |
|---|---|---|
| 1 | 확인됨 | 바뀐 경로 19개, gate 경로 검사. T077 시험과 `hbs_project` 시험 256개 통과. T103의 hbstudio 시험 31개 통과 |
| 1-1 | 확인됨 | `catalog_reader_preserves_supplied_arc_and_absence`(`ptr_eq`, None). P20 |
| 2 | 확인됨 | 후보 단위 시험 다섯, `alias_candidate_keyboard_selection_preserves_spelling_and_one_undo`(키로 alias 고르기 → 미리보기 → 반영 → 되돌리기 한 번). P1·P2 |
| 3 | 확인됨 | `missing_empty_and_no_matching_knowledge_are_distinct`, `missing_and_empty_knowledge_allow_literal_command_confirmation`. P3 |
| 4 | 확인됨 | `time_and_description_preserve_literal_text_through_preview_apply_and_undo`. P4 |
| 5 | 확인됨 | `params_pair_value_key_insertion_append_and_removal_are_explicit_previews`, `unresolved_params_keep_raw_reason_and_send_no_pair_command`, Params 표시 시험 다섯, `empty_zero_false_and_unresolved_decoded_values_remain_distinct`. P5·P22·P26 |
| 6 | 확인됨 | `representative_window_previews_only_changed_rows_and_recomputes_plan`: 문서 03 §1 L20의 슬롯에 W=300, 셀은 100과 1000의 두 행, 반영 뒤 셋 다 300, 슬롯 머리 "계획 공유 관측 300 ms", 되돌리기 한 번 |
| 7 | 확인됨 | `legacy_timeout_row_and_slot_time_fail_with_cause_without_changing_source`, `legacy_timeout_column_error_explains_header_without_mislabeling_other_files`. P7 |
| 8 | 확인됨(시험 공백 하나) | Calculating·Ready·Failed·낡음은 문구까지 시험이 본다. Submitted는 상태 값만 보고 문구는 보지 않는다(F1, P18) |
| 9 | 확인됨 | `changed_document_makes_preview_stale_and_apply_key_cannot_write_it`. P8 |
| 10 | 확인됨 | `two_confirmations_before_execution_show_only_the_latest_preview` |
| 11 | 확인됨 | `same_value_preview_and_apply_do_not_create_an_undo_step`, `no_change_keeps_all_five_unknown_plan_impacts_and_their_reason`. P10 |
| 12 | 확인됨 | 영향 시험(`typed_change_and_notice_labels_keep_plan_and_do_not_claim_execution`, `no_change_…`). P19 |
| 13 | 확인됨 | `queued_earlier_edit_produces_stale_receipt_without_automatic_resubmission`, `edit_error_receipt_displays_its_cause_and_never_resubmits` |
| 14 | 확인됨 | `ime_enter_does_not_request_preview_until_composition_is_committed`, `document_switch_discards_draft_but_retains_submitted_document_until_receipt`, `one_escape_discards_command_draft_even_with_open_candidate_popup`. P13·P17 |
| 15 | 확인됨 | 바인딩 문맥과 등록 위치(코드), `draft_blocks_document_keys_and_escape_restores_undo_redo_save`, 기존 T077 키 시험. P14 |
| 16 | 확인됨 | `close_query_tracks_draft_calculating_ready_submitted_and_actual_receipt`, `document_switch_…`. P15·P16 |
| 17 | 확인됨 | `ten_thousand_rows_and_real_preview_stay_virtualized_with_an_open_input` |
| 18 | 확인됨 | 보고서의 10분 점검표. 닫기 확인은 조립 작업으로 넘긴다고 적었다 |
| 19 | 확인됨 | 키 배치, 미리보기 자리, 문구 근거, 닫기 조회와 조립 순서, 시험 수와 gate 시간이 보고서에 있다 |

## 결함

차단·주요 없음.

F1 [경미] `crates/hbs_view_slot/src/editing_lifecycle_tests.rs`의 `close_query_tracks_draft_calculating_ready_submitted_and_actual_receipt`(97~105줄). 어긴 요구: 수용 기준 8(Submitted가 결정 7의 표대로 보인다: "결과 receipt가 오기 전에는 성공으로 보이지 않는다"), TS-1.
   실패 방식: 반영 요청을 보낸 뒤 receipt 전의 상태 문구가 성공을 말해도 시험이 모두 통과한다.
   - 변이 P18: `refresh_edit`의 Submitted 문구 "반영 요청을 보냄 · 결과를 기다리는 중"을 "문서에 반영됨"으로 바꿨다. 그러면 화면은 receipt 전에 반영이 끝났다고 보인다. 그래도 슬롯 시험 58개가 통과한다.
   - Submitted에서 시험이 보는 것은 `preview_phase() == Submitted`, 닫기 조회, `can_apply`가 거짓인 것, 문서가 아직 그대로인 것이다. 사용자에게 보이는 문구(`editing_frame().status`)는 receipt 뒤에만 단정한다.
   - 지금 코드는 맞는 문구를 보인다(읽어서 확인). 회귀를 막는 단정이 없다는 결함이다. 상태를 섞지 않는다는 규칙(`AGENTS.md` 2절 4)에 닿는 문구라 적는다.

## 이전 결함의 상태

첫 리뷰라 없음(r1은 막힘 보고).

## 지시서의 문제

1. fix-r2 결정 1이 스스로 어긋났다. "원인이 스스로 사람이 읽는 글자(Display)를 내면 그 글자를 덧붙이고, Debug 꼴은 쓰지 않는다"였다. 그런데 원인이 있는 두 갈래의 Display가 Debug 꼴을 품는다: `hbs_script::EditError`는 `"source edit rejected: {self:?}"`, `hbs_project::authoring::PlanError`는 `"… CSV를 만들 수 없음: {error:?}"`·`"생성 문서 대응 오류: {other:?}"`다. 뷰는 타입을 이름으로 다루지 않으므로 어느 Display가 읽히는 글자인지 가릴 수 없다. 매니저가 리뷰 중에 "형식 원천 넷은 한국어 문구만"으로 정했다. r2는 이미 문구만 보이고, 원인을 붙이지 않은 까닭을 주석(`preview.rs`의 `slot_error`)에 적었다. 그래서 결함으로 세지 않는다.

관찰(결함 아님)
1. 변이 P9와 P12가 살아남았지만 결함이 아니다. P9(미리보기 표시 준비의 결과를 요청 id와 대조하지 않음)는 새 요청이 `clear_preview`에서 앞 준비 작업을 버려 막힌다. P12(확정의 조합 검사를 지움)는 키트의 `TextInput`이 조합 중에 확정 사건을 내지 않아 막힌다. 둘 다 두 번째 방어선이다. 마지막 요청과 조합 중 Enter는 각각 `two_confirmations_before_execution_show_only_the_latest_preview`, `ime_enter_does_not_request_preview_until_composition_is_committed`가 본다.
2. Escape는 `HbsSlot` 문맥의 바인딩이라, 입력도 미리보기도 없을 때 목록에서 눌러도 "입력과 미리보기를 버렸습니다"가 보일 수 있다(코드를 읽어 본 것. 키트 목록이 Escape를 먼저 받는지는 확인하지 않았다).
3. 저장 실패 문구의 `{cause}`는 모델 `FileError`의 Display이고, 그 안에 io 오류 종류가 Debug 꼴로 들어 있다. 원문 뷰의 저장 문구도 같다. 이 작업이 만든 것이 아니다.
4. receipt의 성공 문구는 되돌리기·다시 하기에도 "문서에 반영됨"이다. 틀린 말은 아니지만 되돌리기 뒤에 읽으면 어색할 수 있다. 사용자 점검표 5번에서 함께 보면 좋다.
5. 상단 편집 단추 일곱은 Tab 순서에 들지 않고 단축키로 쓴다(보고서의 결정, T077의 Tab 순환을 지키려는 것). 단추마다 단축키를 적어 두었다.

## 확인하지 못한 것과 이유

| 항목 | 이유 |
|---|---|
| 실제 창: 한글 IME 조합과 후보 창, 콤보박스 팝업, 미리보기 자리의 모양, 툴팁, 높은 DPI, 키보드만으로 하는 흐름 | 시험 플랫폼만 썼다. 실행 파일을 띄우지 않았다. 보고서의 10분 점검표가 사용자 확인 필요로 넘긴다 |
| 닫기 확인에 이 조회를 잇는 것 | 이 작업의 범위가 아니다(결정 9). 조립 작업 전에는 슬롯의 확정 전 입력과 미반영 미리보기가 닫기 대화에 들지 않는다 |
| `AuthoringEdit` 갈래의 문구 | 그 값을 승인된 의존으로 만들 수 없어 시험이 없다(보고서). 코드의 고정 문구를 읽어 확인했다. 형식 문서는 아직 보이는 문서가 아니라 화면에 나오지 않는다 |
| 실제 hilbench의 명령 지식과 분류 | 이 PC에 설치본이 없다. 가짜 catalog로만 봤다. 후보 비교(HC-188)는 연동 미검증이다 |
| 성능 목표 | 재지 않았다. 만들어진 행 수가 보이는 범위에 비례한다는 시험만 봤다 |

## gate 출력

시험 병합 트리(main c99e3d5 위)에서 main의 gate 사본을 돌렸다. 로그는 review worktree의 `target\t105r2-gate.log`다. 머리, 이 작업의 패키지 시험, 끝부분이다.

```text
[gate] START inputs
> git merge-base --is-ancestor a47b6246d6064db648707e5b38d158a45d8a7e11 HEAD
> git merge-base --is-ancestor c99e3d56d5db274b2c2f9d9492c7a4a30787f65d HEAD
[gate] Brief=D:\hbstudio-wt\coord\tasks\T105-slot-edit\brief.md; change-base=c99e3d56d5db274b2c2f9d9492c7a4a30787f65d
[gate] START toolchain
> rustc -vV
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc; tree=D:\hbstudio-wt\review-3
...
Running unittests src\lib.rs (target\debug\deps\hbs_view_slot-7d85bea3dcd7ca07.exe)
test result: ok. 58 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.07s
Running unittests src\main.rs (target\debug\deps\hbstudio-469f7f908ab095d7.exe)
test result: ok. 31 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 13.46s
Running unittests src\lib.rs (target\debug\deps\hbs_project-9495915fbec56280.exe)
test result: ok. 256 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 12.09s
...
[gate] START paths
[gate] Paths: 19 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

실행 결과: `hbstudio env OK: release: 1.98.1, host: x86_64-pc-windows-msvc, cpus=14,15`, `gate_exit=0 seconds=649`.
