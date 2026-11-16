# T011 r1 리뷰
- task: T011-catalog-evidence | round: 1 | reviewed_commit: 34f52d1e89d12e5e62523e0a88f0bed61a181c8d
- main_at_review: 28473f8fda3d4fde854f15802d6d945af45efd8c | merge_tree: 7bd7448520a228982ec10c3477ea47f79d5797d7 | conflict: 없음
- gate_on_merge: PASS | verdict: PASS
- reviewer: reviewer-hbstudio-2 (review worktree `D:\hbstudio-wt\review-2`. 지시서는 매니저가 썼다)

## 수행한 검증

1. **문서에서 먼저 세운 기대**(구현을 읽기 전)
   - 가정 대장 17절: 값을 읽는 데 쓴 행 가운데 `확인됨`이 아닌 행이 하나라도 있으면 "연동 미검증"이다. 따라서 공급자는 `문서 명시` 행(HC-004, 075, 076, 083, 084)도 실을 수 있어야 하고, 넣은 글자 그대로 돌려받아야 한다.
   - 지시서 그 밖의 제약: 미검증 값은 근거를 하나 이상 갖는다. 근거 없이 확인됨으로 올라가는 새 길이 없다.
   - 수용 기준 3: 형식이 맞지 않는 입력을 조용히 바꾸거나 버리지 않는다.
   - ID의 문법 자체는 인계 문서와 가정 대장이 정하지 않았다. 개발자가 정한 규칙이 문서·시험과 맞는지를 본다.
2. **3절 절차** (`$wt = D:\hbstudio-wt\review-2`)
   - 0단계: `status --porcelain` → 비어 있음.
   - 1단계: main = `28473f8fda3d4fde854f15802d6d945af45efd8c`(매니저가 알린 값과 같다).
   - 기준 확인: `merge-base --is-ancestor 3510bbb 34f52d1` → 참.
   - 2~4단계: `switch --detach 28473f8` → `merge --no-ff --no-edit 34f52d1` 충돌 없음. 시험 병합 커밋 `7073d6c4ee549e4ce990f66280b021a2f18cf1fe`, `HEAD^{tree}` = `7bd7448520a228982ec10c3477ea47f79d5797d7`.
   - 5단계: 여유 commit 13.7 GiB를 확인했다. review-2로 이동해 같은 호출 안에서 `D:\hbstudio\ops\env.ps1`(→ `hbstudio env OK: release: 1.98.1, host: x86_64-pc-windows-msvc`), 이어서 main의 `tools\gate.ps1 -Tree $wt -Brief …\T011-catalog-evidence\brief.md -ChangeBase 28473f8…` → PASS(아래 "gate 출력").
   - 6단계: `git diff --stat 28473f8...34f52d1` → 9개 파일. 모두 `crates/hbs_catalog/**`와 `docs/interfaces/hbs_catalog.md`다. `Cargo.toml`·`Cargo.lock` 변경 없음. gate의 Paths도 "9 changed paths authorized".
3. **코드 읽기**(diff 전체)
   - `src/knowledge.rs`
     - `ContractId`는 `pub struct ContractId(Cow<'static, str>)`이고 필드는 비공개다. 만드는 길은 `ContractId::new(impl Into<String>) -> Result<_, InvalidContractId>`와 crate 내부 상수 `ASCII_MATCHING`(HC-188)뿐이다. `From`, `Default`, 공개 필드로 검증을 우회하는 길은 없다.
     - 검사는 `strip_prefix("HC-")`(대소문자 구분), 나머지가 3바이트 이상, 모두 `is_ascii_digit`다. 통과하면 입력 문자열을 그대로 소유한다. 실패하면 입력 원문을 담은 `InvalidContractId`를 돌려준다(`as_str`, `Display`, `Error`).
     - `UnverifiedBasis`는 여전히 `first`를 요구한다. `contracts()`는 `&ContractId`를 입력 순서대로, 중복까지 돌려준다.
   - `src/search.rs`: `matching_evidence`가 `ContractId::ASCII_MATCHING`을 쓴다. 조회·검색 코드는 바뀌지 않았다(diff 1줄).
   - `src/lib.rs`: `InvalidContractId`를 공개한다.
4. **기존 시험과 fixture의 변경.** `tests/contract.rs`, `tests/properties.rs`, `fixtures/catalog.rs`의 바뀐 줄을 모두 읽었다. `ContractId::HcNNN` → `contract_id("HC-NNN")`(오류면 panic하는 시험 보조 함수) 이관뿐이다. 기대값, 단정, 공급 데이터, seed, 반복 수는 그대로다.
5. **변이 시험.** 시험 병합 트리에서 `src/knowledge.rs`를 하나씩 바꿨다. 매번 `cargo test --locked -p hbs_catalog --no-fail-fast`를 돌리고 `git checkout`으로 되돌렸다. 변이마다 여유 commit을 8 GiB 이상으로 확인했다. 이 크레이트만 빌드한다.

   | 변이 | 바꾼 것 | 결과 |
   |---|---|---|
   | case_insensitive_prefix | 접두사를 대소문자 무시로 | 잡힘: `malformed_ids_return_errors_with_the_exact_input` |
   | trim_input | 입력 앞뒤 공백 제거 | 잡힘: 같은 시험 |
   | normalize_digits | 숫자를 정수로 읽어 3자리로 다시 씀 | 잡힘: `valid_id_spelling_is_opaque_and_not_bounded_by_register_or_integer_size` |
   | dedupe_contracts | `contracts()`가 중복을 뺌 | 잡힘: `route_rows_survive_lookup_with_order_and_duplicates` |
   | one_digit_ok | 숫자 1자리부터 허용 | 잡힘: `malformed_ids_…` |
   | wrong_matching_id | 비교 정책 근거를 HC-189로 | 잡힘: contract 2개, evidence 1개, properties 1개 |

   끝난 뒤 `git status --porcelain`은 비어 있다.
6. **release 라이브러리**(수용 기준 7)
   - 시험 병합 트리에서 `cargo build --locked --release -p hbs_catalog` 뒤 `target\release\deps\libhbs_catalog-*.rlib`(218,772 B)를 문자열 검색했다.
   - 없음: `FAKE-RUNNER-T008`, `FakeRoleX`, `FakeCard:Wait`, `WaitTime`, `SendCanMsgOnce`, `ExpectCanRx`, `WaitForFake`, `FakeCommand`.
   - 있음: `HC-188`(상수)과 `HC-159`. `HC-159`는 `src/model.rs:24`의 `///` 문서 주석이 메타데이터에 실린 것이다.
   - 제품 소스의 문자열 리터럴은 `"HC-188"`, `"HC-"`, 오류 문구, `unreachable!` 메시지뿐이다.
7. **의존.** `cargo tree --locked -p hbs_catalog -e normal` → `hbs_catalog v0.1.0 (…\review-2\crates\hbs_catalog)` 한 줄.
8. **HC-188 문장**(수용 기준 5)
   - `pending register|대장 등록 제안|아직 가정 대장|대장에는 없|register entry|등록 제안`을 `crates/hbs_catalog`와 `docs/interfaces/hbs_catalog.md`에서 검색했다 → 0건.
   - 세 곳의 새 문장은 다음과 같다.
     - 설명 문서 3절: "HC-188은 `assumed-contract.md` 14.1절에 등록된 가정이다"
     - 5절 표: "가정 대장 14.1절에 등록된 가정(매니저 결정)"
     - `knowledge.rs` 상수 주석: "Registered assumption in assumed-contract.md §14.1"
   - main의 가정 대장에서 HC-188은 254행이고, 이 행은 14.1절(239행) 안이다.

## 수용 기준 대조

| # | 결과 | 근거 |
|---|---|---|
| 1 | 확인됨 | `route_rows_survive_lookup_with_order_and_duplicates`: HC-084를 첫 ID로, HC-004·076·083·075·004를 추가 ID로 이름과 alias의 근거에 싣는다. 정확 조회 뒤 `["HC-084","HC-004","HC-076","HC-083","HC-075","HC-004"]`가 순서·중복까지 그대로 나온다. 변이 dedupe_contracts를 잡는다 |
| 2 | 확인됨 | `every_t008_id_retains_its_spelling_and_status`가 14개를 하나씩 확인한다. 기존 시험 13개와 doctest가 기대값을 바꾸지 않고 통과한다(수행한 검증 4) |
| 3 | 확인됨 | 규칙은 `HC-[0-9]{3,}`(문자열 전체, ASCII 숫자, 상한 없음, 앞자리 0 보존)이다. 설명 문서 2절에 받는 것·거절하는 것·하지 않는 것(trim, 대소문자 변환, 부분 수용, 조용한 폐기)을 적었다. 거절 23가지(빈 문자열, 짧은 숫자, 소문자 접두사, 구분자, 부호, 앞뒤 공백, 개행, 탭, NUL, 전각·아랍 숫자, 전각 접두사, 다른 하이픈, BOM)의 오류가 입력 바이트를 그대로 담는 것을 단정한다. 변이 셋을 잡는다 |
| 4 | 확인됨 | 설명 문서 4절에 경로 행 예시(HC-004, 075, 076, 083, 084)와 가짜 공급자 코드가 있다. `provider_example_combines_route_and_value_contracts`가 같은 값(HC-083 + HC-159)을 만들어 조회 뒤 값·ID·미검증 상태를 확인한다 |
| 5 | 확인됨 | 수행한 검증 8 |
| 6 | 확인됨 | gate에서 contract 11, properties 2, compile-fail doctest 1이 통과했다. 새 evidence 5도 통과했다. 이관 내역은 보고서 "접점" 절의 표와 목록에 있고, 수행한 검증 4와 맞는다 |
| 7 | 확인됨 | 수행한 검증 6 |
| 8 | 확인됨 | gate PASS, 수행한 검증 7 |

지시서의 그 밖의 제약도 지켰다.
- 미검증 근거 최소 하나: `UnverifiedBasis::new(first, …)`. 확인됨으로 올라가는 새 길은 없다(`Knowledge::known`은 T008의 명시적 주장 그대로).
- 대장 파일을 읽지 않는다.
- 번호 상한을 코드에 두지 않는다(시험에 u128을 넘는 번호가 있다).

## 결함

없음.

## 이전 결함의 상태

T008 r1 리뷰의 결함이 이 작업으로 넘어왔다.

| T008 결함 | 상태 | 근거 |
|---|---|---|
| F1 [경미] 설명 문서 4절의 지시를 닫힌 `ContractId`로 따를 수 없음 | 해결 | 열거가 없어지고 가정 대장의 어느 행이든 실을 수 있다. 4절 예시와 그 시험이 있다 |
| F2 [경미] HC-188 미등록 문장 세 곳 | 해결 | 수행한 검증 8 |
| 지시서의 문제 1(HC 추적을 `가정` 행으로 한정) | 해결 | 매니저 결정대로 문서 명시 행도 실을 수 있다 |

## 지시서의 문제

없음.

## 확인하지 못한 것과 이유

| 항목 | 이유 |
|---|---|
| 공급자가 실제로 쓰는 행을 빠짐없이 싣는지 | 공급자(`hbs_hilbench`)가 아직 없다. 이 모듈은 실을 수 있게 할 뿐이다 |
| 형식상 맞지만 대장에 없는 번호(예: `HC-000`, `HC-0004`)를 공급자가 잘못 실었을 때 | 이 모듈은 형식만 본다(설명 문서 2절). 행의 존재와 상태를 맞추는 것은 공급자와 화면 쪽의 일이다 |
| 실제 hilbench 응답 | 이 PC에 설치본이 없다. 모든 값은 연동 미검증이다 |
| 2,000개 규모 측정값 | 개발자도 다시 재지 않았고(보고서), 리뷰어도 재지 않았다. 조회·검색 코드는 바뀌지 않았다 |

## gate 출력

main 28473f8의 `tools\gate.ps1`을 review-2의 시험 병합 트리(7073d6c)에 돌린 출력이다. 리뷰어의 호출이 `target\t011-gate.log`에 저장한 원문에서 빈 줄만 지웠다. 시작 전 여유 commit은 13.7 GiB였고 exit 0이다.

```text
[gate] START inputs
> git merge-base --is-ancestor 3510bbb203cbd99c64d84c92c802c3c3f2665168 HEAD
> git merge-base --is-ancestor 28473f8fda3d4fde854f15802d6d945af45efd8c HEAD
[gate] Brief=D:\hbstudio-wt\coord\tasks\T011-catalog-evidence\brief.md; change-base=28473f8fda3d4fde854f15802d6d945af45efd8c
[gate] START toolchain
> rustc -vV
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc; tree=D:\hbstudio-wt\review-2
[gate] START format
> git ls-files -z --cached --others --exclude-standard; check LF and ASCII PowerShell sources
> cargo fmt --all -- --check
[gate] START clippy
> cargo clippy --workspace --all-targets --all-features --locked --target-dir D:\hbstudio-wt\review-2\target -- -D warnings -D clippy::unwrap_used -D clippy::expect_used -D clippy::dbg_macro -D clippy::todo
    Checking hbs_doc v0.1.0 (D:\hbstudio-wt\review-2\crates\hbs_doc)
    Checking hbs_catalog v0.1.0 (D:\hbstudio-wt\review-2\crates\hbs_catalog)
    Checking hbs_plan v0.1.0 (D:\hbstudio-wt\review-2\crates\hbs_plan)
    Checking hbs_debug v0.1.0 (D:\hbstudio-wt\review-2\crates\hbs_debug)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.89s
[gate] START tests
> cargo test --workspace --all-features --locked --target-dir D:\hbstudio-wt\review-2\target
   Compiling hbs_doc v0.1.0 (D:\hbstudio-wt\review-2\crates\hbs_doc)
   Compiling hbs_catalog v0.1.0 (D:\hbstudio-wt\review-2\crates\hbs_catalog)
   Compiling hbs_plan v0.1.0 (D:\hbstudio-wt\review-2\crates\hbs_plan)
   Compiling hbs_debug v0.1.0 (D:\hbstudio-wt\review-2\crates\hbs_debug)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 4.06s
     Running unittests src\lib.rs (target\debug\deps\hbs_agent-ddb213f97c9c8b7c.exe)
running 0 tests
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running unittests src\lib.rs (target\debug\deps\hbs_catalog-432d5f06ff0305f5.exe)
running 0 tests
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running tests\contract.rs (target\debug\deps\contract-b41212476718b0b3.exe)
running 11 tests
test empty_snapshot_has_no_fallback_and_empty_names_are_preserved ... ok
test collisions_return_every_record_without_choosing_a_winner ... ok
test ascii_policy_does_not_fold_non_ascii_or_normalize_unicode ... ok
test every_field_preserves_known_missing_and_unverified_separately ... ok
test fixture_versions_are_explicitly_fake ... ok
test kb_body_sources_and_completion_are_independent ... ok
test lookup_preserves_original_name_alias_and_evidence ... ok
test no_semantic_inference_or_metadata_normalization ... ok
test search_reports_all_overlaps_in_scalar_positions_and_input_order ... ok
test snapshot_owns_input_and_versions_without_inventing_compatibility ... ok
test shared_fixture_rejects_private_looking_values ... ok
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running tests\evidence.rs (target\debug\deps\evidence-dc1792ce3120c352.exe)
running 5 tests
test provider_example_combines_route_and_value_contracts ... ok
test malformed_ids_return_errors_with_the_exact_input ... ok
test valid_id_spelling_is_opaque_and_not_bounded_by_register_or_integer_size ... ok
test every_t008_id_retains_its_spelling_and_status ... ok
test route_rows_survive_lookup_with_order_and_duplicates ... ok
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running tests\properties.rs (target\debug\deps\properties-6a9a5e3029b57313.exe)
running 2 tests
test long_unicode_and_control_inputs_are_not_truncated ... ok
test arbitrary_unicode_matches_scalar_oracle ... ok
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.81s
     Running unittests src\lib.rs (target\debug\deps\hbs_debug-15d62dd5c6cc0a47.exe)
running 0 tests
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running unittests src\lib.rs (target\debug\deps\hbs_doc-76ada85363dbea87.exe)
running 0 tests
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running tests\edit_contract.rs (target\debug\deps\edit_contract-e7eb1523deab5497.exe)
running 16 tests
test semantic_noops_preserve_redundant_quotes ... ok
test identical_rows_move_by_id_and_noop_moves_preserve_revision ... ok
test raw_deletion_across_a_whole_row_and_next_prefix_keeps_the_survivor_id ... ok
test established_rows_before_an_open_quote_can_still_be_reordered ... ok
test row_forms_reject_unknown_destination_and_invalid_notation_atomically ... ok
test deleting_a_cell_prefix_keeps_its_row_id ... ok
test unresolved_notation_and_bad_targets_are_typed_atomic_errors ... ok
test shared_history_atomic_batches_revision_content_and_noops ... ok
test raw_split_merge_replace_and_whole_line_delete_have_defined_identity ... ok
test params_add_csv_quotes_only_when_required ... ok
test cells_replace_only_the_target_and_read_back_exact_values ... ok
test broken_rows_and_unknown_headers_accept_raw_repairs_without_guessing_columns ... ok
test row_operations_preserve_source_numbers_endings_and_identity ... ok
test comment_like_tc_values_remain_cells_for_set_and_insert ... ok
test params_preserve_other_pairs_and_distinguish_empty_from_removal ... ok
test row_forms_reject_unresolved_sources_and_destinations_without_changing_history ... ok
test result: ok. 16 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running tests\edit_properties.rs (target\debug\deps\edit_properties-110fb4cf1cee5acf.exe)
running 6 tests
test generated_params_edits_preserve_other_pairs ... ok
test generated_row_operations_preserve_all_other_bytes_ids_and_reparse ... ok
test generated_param_operations_preserve_untouched_pairs_and_reparse ... ok
test arbitrary_raw_edits_are_local_keep_untouched_ids_and_reparse ... ok
test generated_form_edits_are_local_and_read_back ... ok
test random_mixed_edit_sequences_restore_every_snapshot_and_redo ... ok
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 17.31s
     Running tests\properties.rs (target\debug\deps\properties-319adc42f018591c.exe)
running 5 tests
test quoted_csv_values_decode_without_normalization ... ok
test arbitrary_bytes_never_panic_and_reject_exactly_non_utf8 ... ok
test arbitrary_utf8_is_lossless ... ok
test generated_records_have_expected_cells_params_and_grouping ... ok
test csv_shaped_utf8_is_lossless ... ok
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.60s
     Running tests\read_contract.rs (target\debug\deps\read_contract-fc2016313fd1156c.exe)
running 32 tests
test absent_header_does_not_consume_the_first_data_row ... ok
test case_only_query_mismatch_is_not_absence_and_carries_a_source_diagnostic ... ok
test comments_and_empty_document_are_preserved_without_data ... ok
test broken_rows_are_retained_without_invented_slot_membership ... ok
test document_02_section_1_structure_and_values ... ok
test conflicting_time_columns_are_an_error_and_wait_time_is_not_a_column ... ok
test all_six_input_states_remain_distinct ... ok
test document_02_section_3_context_structure ... ok
test duplicate_keys_do_not_choose_a_value ... ok
test case_variant_keys_are_unresolved_in_input_and_all_related_queries ... ok
test exact_bom_crlf_and_comment_positions ... ok
test ids_are_unique_for_identical_and_broken_rows_and_not_serialized ... ok
test invalid_pairs_leave_valid_neighbors_and_source_locations ... ok
test identity_notations_with_undefined_meaning_are_unresolved ... ok
test every_shared_fixture_roundtrips ... ok
test invalid_utf8_is_typed_and_no_replacement_character_is_inserted ... ok
test mixed_endings_no_bom_and_no_final_newline ... ok
test multiline_review_reproduction_does_not_assert_errors_comments_or_blanks ... ok
test non_line_initial_hashes_and_fully_quoted_records_are_readable ... ok
test fixtures_reject_private_looking_values ... ok
test nonadjacent_slots_and_test_cases_keep_first_occurrence_order ... ok
test noncanonical_headers_are_diagnosed_without_positional_guessing ... ok
test params_first_equal_and_quoted_delimiters ... ok
test quoted_line_break_does_not_gain_unverified_semantics ... ok
test raw_cell_decoded_csv_and_params_are_three_distinct_views ... ok
test registered_assumptions_are_exposed_with_their_hc_ids ... ok
test timeout_is_recognized_but_its_meaning_is_not_assumed ... ok
test surrounding_identity_whitespace_is_unresolved_not_a_decimal_error ... ok
test unicode_params_diagnostics_point_into_original_quoted_csv ... ok
test undefined_params_forms_remain_unresolved ... ok
test whitespace_only_lines_have_their_own_unresolved_classification ... ok
test window_time_is_only_a_digit_reading_not_an_execution_rule ... ok
test result: ok. 32 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running unittests src\lib.rs (target\debug\deps\hbs_hilbench-57c1a61d1fd0f79f.exe)
running 0 tests
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running unittests src\lib.rs (target\debug\deps\hbs_plan-a3d801a0373315fe.exe)
running 0 tests
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running unittests src\lib.rs (target\debug\deps\hbs_rpc-512f359aa4c9a9db.exe)
running 0 tests
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
   Doc-tests hbs_agent
running 0 tests
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
   Doc-tests hbs_catalog
running 1 test
test crates\hbs_catalog\src\lib.rs - (line 7) - compile fail ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.09s
   Doc-tests hbs_debug
running 0 tests
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
   Doc-tests hbs_doc
running 1 test
test crates\hbs_doc\src\lib.rs - (line 5) ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
running 1 test
test crates\hbs_doc\src\model.rs - model::RowId (line 173) - compile fail ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.07s
all doctests ran in 0.99s; merged doctests compilation took 0.41s
   Doc-tests hbs_hilbench
running 0 tests
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
   Doc-tests hbs_plan
running 0 tests
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
   Doc-tests hbs_rpc
running 0 tests
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 7 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 16 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\review-2\Cargo.toml --metadata-path D:\hbstudio-wt\review-2\target\gate-dependencies-4c685d7055854388b14b163839cd9977.json --workspace --all-features --locked --config D:\hbstudio\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 9 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```
