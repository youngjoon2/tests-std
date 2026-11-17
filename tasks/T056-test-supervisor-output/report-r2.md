# T056 r2 보고
- Instruction-Rev: 10
- task: T056-test-supervisor-output | round: 2 | status: done
- branch: task/T056-test-supervisor-output | commit: 1105f29dbcfd6e361ba9c78d149c8aaa89845311 | gate: PASS

## 변경 요약

- F1 해결. `crates/hbs_rpc/tests/support/bounded_tests.rs`의 기존 `closed_diagnostics_preserve_values_panics_and_fixture_drop` 시험을 보강했다. helper를 직접 호출하던 시험을 실제 작업자에서 `bounded::block_on`을 호출하는 시험으로 바꿨다.
- 감독 아래 작업자가 같은 시험 실행 파일을 자식으로 실행한다. 실제 파이프의 읽는 쪽을 먼저 닫고 쓰는 쪽을 자식의 stderr로 전달한다. 자식에서 `std::io::stderr()` 쓰기가 `BrokenPipe`인지 먼저 확인한다.
- 실제 `block_on`의 반환값 17, 원래 future의 panic 문구, 정상 종료 및 되감기 중 fixture Drop의 반환값 42를 확인한다. Drop 진입 당시 되감기 여부도 각각 false/true인지 단정한다.
- 리뷰의 M1 변이에서 이 시험이 실패함을 확인했다. 임시 변경은 바이트 단위로 복원했다. r2 커밋은 시험 파일 하나만 변경하며, r1 커밋을 다시 쓰거나 rebase하지 않았다.

## 수용 기준별 근거

| 기준 | 근거 |
|---|---|
| r2 F1 및 원 지시서 3: 작업자가 실제 쓰는 경로에서 닫힌 출력과 Drop 검증 | 보강한 `closed_diagnostics_preserve_values_panics_and_fixture_drop`가 정상 코드에서 통과하고 M1에서 실패한다. 실제 worker 인자와 `--nocapture`를 유지하므로 `block_on`의 worker 분기와 실제 stderr가 시험된다. 자식의 종료 성공뿐 아니라 `worker-entered`의 시험 이름도 대조한다. |
| 원 지시서 1: 늦은 감독과 다량 출력에도 실제 결과 보존 | 변경하지 않은 `slow_supervisor_preserves_success_and_failure_after_output_burst`가 단독 묶음 및 전체 gate에서 통과했다. |
| 원 지시서 2: 이전 감독에서 실패 | r1 보고서의 이전 감독 재현 결과를 유지한다. 이번 회차는 수정 전달이 요구한 M1을 별도로 실증했다. |
| 원 지시서 4: 전송 종료 원인 보존 | `transport_end_reason_survives_a_full_event_batch`가 단독 묶음 및 전체 gate에서 통과했다. |
| 원 지시서 5: 기존 기대·상한·폴더 규칙 | 전체 gate 506개 PASS. `hbs_rpc`, `hbs_hilbench`, `hbs_agent`, `hbs_hilbench_double`의 기존 시험 포함. 기존 시험 본문과 기대값은 바꾸지 않았다. 새 자식도 기존 OwnedTree 안에서 실행되며 케이스 30초·회수 10초 제한을 받는다. 폴더 및 프로세스 확인은 아래와 같다. |
| 원 지시서 6: 허용 범위와 gate | r2 diff는 `crates/hbs_rpc/tests/support/bounded_tests.rs` 하나다. 제품 소스·매니페스트·lock diff 없음. gate exit 0, 100.355536초. 기준 커밋부터 누적 변경 경로 3개가 모두 허용되었다. |

### 정상 시험 및 M1 변이

두 실행의 명령은 같다. 자기 worktree의 PowerShell에서 `ops\env.ps1`으로 Rust 1.98.1 MSVC를 확인한 뒤 실행했고, cargo는 한 번에 하나만 돌렸다.

```text
cargo test --locked -j 4 --no-fail-fast -p hbs_rpc --test transport support::bounded_tests
```

정상 코드 결과 원문:

```text
test support::bounded_tests::closed_diagnostics_preserve_values_panics_and_fixture_drop ... ok
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 23 filtered out; finished in 1.03s
TEST_EXIT=0
```

M1은 `bounded.rs`의 worker 분기에서 `return block_on_with_diagnostics(future, std::io::stderr().lock());`만 기준 커밋의 `eprintln!("waiting at {} for {}", ...)`으로 바꿔, 그 뒤 기존 `futures::executor::block_on(future)`로 진행하게 했다. helper와 시험 코드는 그대로 두었다. 컴파일은 성공했고, 실제 시험 단정에서 실패했다. helper가 쓰이지 않는다는 경고는 이 임시 변이에만 있었다.

실패 출력 원문 발췌:

```text
test support::bounded_tests::closed_diagnostics_preserve_values_panics_and_fixture_drop ... FAILED
waiting for test support::bounded_tests::closed_diagnostics_preserve_values_panics_and_fixture_drop (all peer replies/events and cleanup), limit=30s, elapsed=143.8895ms: Ok(Ok(Exit { code: Some(101) }))
closed-stderr worker: panicked at /rustc/48a229ceaefd4985c50990b14116b6d856af0985/library\std\src\io\stdio.rs:1166:9:
failed printing to stderr: 파이프가 닫히는 중입니다. (os error 232)
closed-stderr worker: panicked at crates\hbs_rpc\tests\support\bounded_tests.rs:269:5:
diagnostics changed the future value
closed-stderr worker failed: exit code: 101
test result: FAILED. 6 passed; 1 failed; 0 ignored; 0 measured; 23 filtered out; finished in 1.02s
M1_EXIT=101
RESTORED_EXACT_BYTES=True
```

Drop 내부의 `catch_unwind`는 회귀 시에도 두 번째 panic을 잡아 결과로 기록한다. M1에서 실제 stderr 출력 panic 네 번을 잡은 뒤 값 보존 단정이 실패했으며, 자식은 일반 시험 실패 코드 101로 끝났다. 중단/abort를 일부러 발생시키지 않았다.

`finally`에서 원래 바이트로 복원했고, 복원 전 보관한 파일과 복원 후 파일이 정확히 같았다. `bounded.rs`의 SHA-256은 `69C098BA648C8AA7307024C03DE45725256828B4ACBDB5A2A8FD136D76285E8F`다. 복원 후 전체 gate를 수행했다. 임시 파일과 로그는 자기 worktree의 `target/t056-r2/`에만 있다.

### 폴더와 프로세스

정상 묶음 7개 실행 전후 `rpc-tests`의 모든 하위 경로와 파일 SHA-256 차이는 0개였다. M1의 의도한 실패는 새 폴더 2개·파일 4개를 남겼고, 기존 항목의 삭제·변경은 없었다. 이 실패 자료도 보존한 상태에서 전체 gate 전후 다섯 묶음을 대조했다.

| target 하위 묶음 | 재귀 폴더 수 전 → 후 | 파일 수 전 → 후 |
|---|---:|---:|
| rpc-tests | 2282 → 2282 | 2500 → 2500 |
| mcp-tests | 1877 → 1877 | 1863 → 1863 |
| mcp-stdin-tests | 1 → 1 | 0 → 0 |
| inspect-tests | 863 → 863 | 848 → 848 |
| acp-tests | 216 → 216 | 374 → 374 |

전체 10,824개 경로·파일 해시 항목이 동일했다. gate가 새로 남긴 폴더나 파일, 삭제하거나 변경한 기존 항목은 0개다. 마지막에 `Win32_Process.ExecutablePath`가 자기 worktree의 `target` 아래인 프로세스만 경로로 한정해 확인했고 0개였다. 창 정보는 읽지 않았고, 프로세스 종료는 기존 감독의 OwnedTree가 수행했다.

```text
GATE_EXIT=0
GATE_SECONDS=100.355536
SNAPSHOT_CHANGES=0
SNAPSHOT_BEFORE=10824
SNAPSHOT_AFTER=10824
REMAINING_PROCESSES=0
```

## 설계 결정과 이유

1. 공통 감독이나 제품 코드를 바꾸지 않고 기존 회귀 시험 하나를 실제 프로세스 경계로 확장했다. 부모가 닫힌 stderr를 넘기므로 시간·부하·sleep 없이 실패 조건이 확정된다. 작업자는 `block_on_with_diagnostics`를 직접 호출하지 않는다.
2. 이미 감독된 작업자의 argv를 그대로 전달하고 시험 전용 `--skip` 표식만 더한다. 기존 worker 분기, 정확한 시험 선택, `--nocapture`를 유지한다. 자식은 배타적으로 만든 하위 폴더에서 실행하며, 종료 코드와 실제 진입 이름을 모두 확인한다.
3. 자식 stdout은 중계가 계속 비우는 기존 파이프로 상속한다. 닫힌 stderr를 쓰는 자식만 panic hook을 stdout으로 보내도록 바꾼다. 실패 문구는 기존 64 KiB 꼬리에 남고 별도 무제한 출력 버퍼·로그를 추가하지 않는다. 프로세스 생성·대기·Drop은 기존 케이스 상한과 Job 회수 안에 있다.
4. 값 반환과 정상 Drop도 먼저 `catch_unwind`로 결과를 보관하여, M1에서도 되감기 중 Drop까지 실행한다. 마지막에 값·원래 panic·두 Drop 결과를 각각 단정한다. Drop 내부의 방어는 회귀 시험이 의도적인 이중 panic/abort를 만들지 않기 위한 것이다.

## gate 출력

실행 명령:

```text
powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T056-test-supervisor-output\brief.md
```

exit 0. 각 `test result`의 통과 수 합계는 506개이며 실패는 없다. 아래는 gate 전체 출력 원문이다.

```text
[gate] START inputs
> git merge-base --is-ancestor d9a11143013e6e683b0fd412a148f39586260e1b HEAD
> git merge-base --is-ancestor d9a11143013e6e683b0fd412a148f39586260e1b HEAD
[gate] Brief=D:\hbstudio-wt\coord\tasks\T056-test-supervisor-output\brief.md; change-base=d9a11143013e6e683b0fd412a148f39586260e1b
[gate] START toolchain
> rustc -vV
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc; tree=D:\hbstudio-wt\dev-a
[gate] START format
> git ls-files -z --cached --others --exclude-standard; check LF and ASCII PowerShell sources
> cargo fmt --all -- --check
[gate] START clippy
> cargo clippy --workspace --all-targets --all-features --locked --target-dir D:\hbstudio-wt\dev-a\target -- -D warnings -D clippy::unwrap_used -D clippy::expect_used -D clippy::dbg_macro -D clippy::todo
    Checking hbs_plan v0.1.0 (D:\hbstudio-wt\dev-a\crates\hbs_plan)
    Checking hbs_rpc v0.1.0 (D:\hbstudio-wt\dev-a\crates\hbs_rpc)
    Checking hbs_project v0.1.0 (D:\hbstudio-wt\dev-a\crates\hbs_project)
    Checking hbs_agent v0.1.0 (D:\hbstudio-wt\dev-a\crates\hbs_agent)
    Checking hbs_hilbench v0.1.0 (D:\hbstudio-wt\dev-a\crates\hbs_hilbench)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.56s
[gate] START tests
> cargo test --workspace --all-features --locked --target-dir D:\hbstudio-wt\dev-a\target
   Compiling hbs_plan v0.1.0 (D:\hbstudio-wt\dev-a\crates\hbs_plan)
   Compiling hbs_project v0.1.0 (D:\hbstudio-wt\dev-a\crates\hbs_project)
   Compiling hbs_rpc v0.1.0 (D:\hbstudio-wt\dev-a\crates\hbs_rpc)
   Compiling hbs_agent v0.1.0 (D:\hbstudio-wt\dev-a\crates\hbs_agent)
   Compiling hbs_hilbench v0.1.0 (D:\hbstudio-wt\dev-a\crates\hbs_hilbench)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 5.69s
     Running unittests src\lib.rs (target\debug\deps\hbs_agent-9f55c4fe908e2499.exe)

running 38 tests
test acp::policy::tests::lexical_scope_is_component_based_and_fails_closed ... ok
test acp::tests::all_fourteen_updates_are_known_future_variants_are_not_errors ... ok
test acp::tests::every_interpreted_object_rejects_decoded_duplicate_keys ... ok
test acp::tests::small_malformed_bytes_and_field_permutations_do_not_panic ... ok
test acp::tests::request_limit_peer ... ok
test filesystem::race_tests::external_file_worker ... ok
test filesystem::resync_tests::resync_ancestor_worker ... ok
test filesystem::attack_tests::deletion_directory_changed_to_junction_preserves_outside_tree ... ok
test filesystem::attack_tests::collection_directory_changed_to_junction_during_query_hides_outside_metadata ... ok
test filesystem::attack_tests::empty_root_reparse_before_marker_create_never_writes_into_target ... ok
test filesystem::race_tests::live_marker_pins_root_and_ancestors_during_cleanup_handle_handoff ... ok
test filesystem::attack_tests::root_reparse_at_final_close_reports_link_without_deleting_target ... ok
test filesystem::attack_tests::cleanup_remaining_directory_changed_to_junction_hides_outside_metadata ... ok
test filesystem::race_tests::replacement_root_after_final_close_is_reported_and_never_deleted ... ok
test filesystem::resync_probe_tests::excluded_new_outward_alias_can_share_future_writes_on_this_windows_host ... ok
test filesystem::attack_tests::transient_directory_junction_during_query_never_publishes_target_metadata ... ok
test filesystem::resync_tests::resync_junction_cleared_after_pinning_is_reported_and_preserved ... ok
test filesystem::attack_tests::copied_marker_at_same_path_does_not_authorize_a_replacement_root ... ok
test filesystem::resync_tests::resync_prior_turn_outward_alias_keeps_previous_bytes ... ok
test filesystem::resync_tests::resync_retire_links_folders_and_failed_baseline_recovery ... ok
test filesystem::windows::directory_record_tests::directory_record_layout_matches_the_published_windows_abi ... ok
test filesystem::windows::directory_record_tests::directory_records_preserve_names_and_stop_at_the_last_entry ... ok
test filesystem::windows::directory_record_tests::directory_records_reject_invalid_bounds_and_components ... ok
test filesystem::tests::directory_guards_pin_root_and_ancestors_but_allow_copy_file_writes ... ok
test filesystem::attack_tests::transient_ancestor_junction_is_rejected_in_prepare_collect_and_cleanup ... ok
test filesystem::resync_tests::resync_pinned_names_cannot_be_replaced_during_use ... ok
test filesystem::resync_tests::resync_exact_bytes_revision_add_remove_rename_and_extras ... ok
test filesystem::resync_tests::resync_transient_ancestor_junction_is_rejected_without_mutations ... ok
test filesystem::resync_tests::resync_validation_and_ownership_fail_before_any_mutation ... ok
test filesystem::resync_tests::resync_write_failure_excludes_failed_baseline_and_continues_other_documents ... ok
test filesystem::resync_tests::resync_retiring_each_slot_type_preserves_targets_and_folder_contents ... ok
test filesystem::resync_tests::resync_slot_types_keep_external_bytes_and_reject_owned_content ... ok
test filesystem::resync_tests::resync_check_use_swaps_are_rejected_without_touching_outside ... ok
test filesystem::resync_tests::resync_ancestors_allow_same_and_other_process_file_operations ... ok
test acp::tests::sixteen_inflight_peer_requests_are_accepted_but_seventeenth_closes_input ... ok
test filesystem::attack_tests::inventory_spans_query_buffers_and_restarts_with_the_same_bounded_result ... ok
test filesystem::race_tests::ancestors_allow_other_process_file_operations_during_every_workspace_operation ... ok
test filesystem::resync_tests::resync_small_arbitrary_names_and_entry_combinations_never_panic ... ok

test result: ok. 38 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.03s

     Running tests\acp.rs (target\debug\deps\acp-4da0c1ac4683a263.exe)

running 16 tests
test peer::descendant ... ok
test peer::entry ... ok
test cancellation_answers_all_pending_and_later_requests_but_keeps_process_alive ... ok
test close_reaps_descendant_and_does_not_touch_another_session ... ok
test fixed_policy_denies_execute_outside_and_relative_paths_once ... ok
test handshake_raw_fields_updates_and_all_stop_reasons ... ok
test launch_errors_are_original_and_do_not_fallback ... ok
test malformed_updates_permissions_and_response_keep_raw_and_connection ... ok
test missing_reject_once_cancels_for_policy_and_caller_denial ... ok
test pending_permission_bound_denies_overflow_and_cancels_the_rest ... ok
test unsupported_content_busy_turn_and_late_decisions_never_send ... ok
test pending_wire_id_duplicates_and_reused_ids_do_not_confuse_decision_tokens ... ok
test response_loss_is_not_normal_stop_and_preserves_process_exit ... ok
test startup_mismatch_authentication_errors_and_duplicates_close_tree ... ok
test updates_after_session_response_do_not_depend_on_future_poll_order ... ok
test unsupported_requests_reply_once_unknown_notifications_never_reply ... ok

test result: ok. 16 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 6.33s

     Running tests\workspace_contract.rs (target\debug\deps\workspace_contract-e7e3bcec1beb8f64.exe)

running 14 tests
test invalid_and_duplicate_names_and_document_ids_write_nothing ... ok
test invalid_roots_are_rejected_before_writing ... ok
test extra_entries_have_relative_paths_kinds_sizes_and_never_become_proposals ... ok
test all_selected_hunks_share_one_undo_and_apply_without_workspace_io ... ok
test stale_and_diff_rejections_leave_document_revision_and_history_unchanged ... ok
test unreadable_result_retains_io_error_kind_code_and_message ... ok
test prepare_copies_current_unsaved_bytes_and_unicode_names_exactly ... ok
test selected_hunks_apply_once_and_empty_selection_preserves_history ... ok
test collection_distinguishes_unchanged_proposal_encoding_missing_large_and_directory ... ok
test bom_line_endings_and_final_newline_changes_remain_visible ... ok
test small_arbitrary_names_repeat_the_same_acceptance_or_rejection_without_writes_on_error ... ok
test extra_entry_budget_reports_truncation_deterministically ... ok
test small_utf8_results_keep_broken_rows_and_round_trip_through_one_undo ... ok
test small_arbitrary_bytes_are_deterministic_and_never_repaired ... ok

test result: ok. 14 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.77s

     Running tests\workspace_resync.rs (target\debug\deps\workspace_resync-965c3d49b4218145.exe)

running 2 tests
test occupied_agent_file_is_not_retired_on_the_next_turn ... ok
test coordinator_fixture_keeps_one_root_and_collects_only_successful_current_baselines ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s

     Running tests\workspace_safety.rs (target\debug\deps\workspace_safety-d7082e618fae70c7.exe)

running 13 tests
test root_and_ancestor_junctions_are_rejected_before_writes ... ok
test root_delete_lock_is_rejected_before_removing_contents_or_marker ... ok
test exclusive_extra_file_lock_does_not_turn_metadata_into_content ... ok
test exclusive_marker_lock_prevents_collection_and_deletion ... ok
test unmarked_and_modified_markers_never_authorize_deletion ... ok
test external_unpaired_utf16_filename_is_preserved_without_panicking ... ok
test ordinal_case_renames_are_not_extras_and_do_not_delete_the_marker_early ... ok
test hardlink_cleanup_unlinks_only_and_does_not_change_external_bytes ... ok
test attached_and_extra_junctions_are_not_followed_or_deleted_through ... ok
test locked_file_reports_original_io_and_remaining_entries_without_retry ... ok
test marker_junction_and_replaced_workspace_root_are_not_followed ... ok
test inventory_depth_limit_is_explicit_and_cleanup_still_removes_the_owned_tree ... ok
test marker_copy_to_different_folder_is_not_ownership ... ok

test result: ok. 13 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.05s

     Running unittests src\lib.rs (target\debug\deps\hbs_catalog-432d5f06ff0305f5.exe)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests\contract.rs (target\debug\deps\contract-b41212476718b0b3.exe)

running 11 tests
test ascii_policy_does_not_fold_non_ascii_or_normalize_unicode ... ok
test empty_snapshot_has_no_fallback_and_empty_names_are_preserved ... ok
test collisions_return_every_record_without_choosing_a_winner ... ok
test every_field_preserves_known_missing_and_unverified_separately ... ok
test fixture_versions_are_explicitly_fake ... ok
test no_semantic_inference_or_metadata_normalization ... ok
test lookup_preserves_original_name_alias_and_evidence ... ok
test snapshot_owns_input_and_versions_without_inventing_compatibility ... ok
test kb_body_sources_and_completion_are_independent ... ok
test search_reports_all_overlaps_in_scalar_positions_and_input_order ... ok
test shared_fixture_rejects_private_looking_values ... ok

test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests\evidence.rs (target\debug\deps\evidence-dc1792ce3120c352.exe)

running 5 tests
test malformed_ids_return_errors_with_the_exact_input ... ok
test provider_example_combines_route_and_value_contracts ... ok
test every_t008_id_retains_its_spelling_and_status ... ok
test route_rows_survive_lookup_with_order_and_duplicates ... ok
test valid_id_spelling_is_opaque_and_not_bounded_by_register_or_integer_size ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests\properties.rs (target\debug\deps\properties-6a9a5e3029b57313.exe)

running 2 tests
test long_unicode_and_control_inputs_are_not_truncated ... ok
test arbitrary_unicode_matches_scalar_oracle ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.94s

     Running tests\roles.rs (target\debug\deps\roles-c435d9a1320fa900.exe)

running 7 tests
test absent_roles_and_explicit_empty_roles_stay_distinct ... ok
test multiple_roles_keep_order_duplicates_and_do_not_imply_complete_knowledge ... ok
test shared_semantic_fixture_covers_all_states_and_documented_kinds ... ok
test supplied_semantics_do_not_replace_raw_metadata_or_classification ... ok
test suggestive_text_and_classification_never_populate_semantics ... ok
test uninterpreted_role_and_evidence_text_remains_byte_exact ... ok
test roles_and_evidence_preserve_each_status_in_name_alias_lookup_and_search ... ok

test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests\waits.rs (target\debug\deps\waits-13179fe59e248827.exe)

running 6 tests
test shared_wait_fixture_covers_states_variants_and_conflicting_inputs ... ok
test suggestive_names_and_metadata_never_supply_wait_behavior ... ok
test existing_fixtures_leave_wait_behavior_not_provided ... ok
test wait_variants_preserve_status_and_evidence_in_name_alias_lookup_and_search ... ok
test supplied_wait_behavior_and_classification_never_repair_each_other ... ok
test timeout_keys_and_unknown_wait_text_remain_byte_exact_without_key_validation ... ok

test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running unittests src\lib.rs (target\debug\deps\hbs_debug-a52c675d810980f6.exe)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests\contract.rs (target\debug\deps\contract-04a33cfbad976e92.exe)

running 20 tests
test breakpoint_at_initial_boundary_does_not_prevent_leaving ... ok
test breakpoints_resolve_immediately_and_shared_boundary_members_remain_independent ... ok
test absent_foreign_row_id_is_reported_and_preserved ... ok
test absent_catalog_and_available_empty_catalog_remain_distinct_inputs ... ok
test global_order_gap_marks_every_position_even_with_determined_action_orders ... ok
test empty_header_only_and_entirely_unplaced_plans_have_no_invented_steps ... ok
test last_command_and_last_slot_end_have_explicit_successors ... ok
test document_examples_keep_observations_and_wait_evidence_separate_from_steps ... ok
test empty_tc_scopes_mark_only_the_next_first_position_or_plan_end ... ok
test deleted_or_commented_rows_stay_unresolved_and_undo_restores_the_breakpoint ... ok
test reusable_fake_fixture_has_handwritten_positions ... ok
test unknown_boundary_is_reported_as_skipped_only_when_its_interior_is_bypassed ... ok
test malformed_public_plans_are_rejected_without_repair ... ok
test step_in_follows_numeric_slots_and_file_action_order_with_detached_rows ... ok
test revision_and_exact_catalog_changes_make_staleness_sticky_and_stop_still_works ... ok
test unplaced_rows_and_plan_supplied_impact_are_exposed ... ok
test skipping_operations_stop_at_intermediate_breakpoints_and_can_leave_the_hit ... ok
test unplaced_tc_without_slots_marks_the_initial_boundary_only ... ok
test uncertain_slot_retains_every_row_and_refuses_to_enter ... ok
test every_position_kind_has_a_fixed_operation_matrix ... ok

test result: ok. 20 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests\properties.rs (target\debug\deps\properties-a2214097de53b920.exe)

running 2 tests
test malformed_public_plan_references_are_rejected_without_panicking ... ok
test arbitrary_documents_catalogs_and_operations_preserve_replay_contracts ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.06s

     Running unittests src\lib.rs (target\debug\deps\hbs_doc-76ada85363dbea87.exe)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests\command_name_contract.rs (target\debug\deps\command_name_contract-891419717ace8f8c.exe)

running 6 tests
test unreadable_slot_and_unrelated_padded_name_cannot_prove_absence ... ok
test command_references_share_numeric_surrounding_whitespace_rules ... ok
test shared_row_reader_and_lookup_agree_on_names_and_distinct_reasons ... ok
test padded_commands_block_complete_exact_and_slot_only_without_becoming_candidates ... ok
test command_reading_keeps_cell_values_diagnostics_and_byte_diff_apply_unchanged ... ok
test padded_commands_do_not_block_progress_or_other_slots ... ok

test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests\diff_contract.rs (target\debug\deps\diff_contract-c94315d74be0d5c4.exe)

running 9 tests
test rejected_selection_or_changed_base_does_not_touch_history ... ok
test duplicate_ties_and_moves_have_deterministic_raw_line_policy ... ok
test separate_insert_delete_modify_and_keep_equal_lines_out ... ok
test adjacent_changes_are_one_indivisible_hunk_with_both_slots ... ok
test byte_only_differences_bom_and_eof_are_visible_and_independent ... ok
test non_slot_and_unresolved_lines_remain_diffable ... ok
test shared_proposal_fixture_has_two_independent_changes_and_ambiguous_lookup ... ok
test selected_changes_publish_once_preserve_ids_and_share_form_history ... ok
test shared_fixtures_roundtrip_diff_and_one_undo ... ok

test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests\diff_properties.rs (target\debug\deps\diff_properties-93352fca0e9b9920.exe)

running 2 tests
test duplicate_line_lcs_is_maximal_and_each_subset_is_local ... ok
test arbitrary_small_documents_all_none_subset_and_reparse ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.51s

     Running tests\edit_contract.rs (target\debug\deps\edit_contract-e7eb1523deab5497.exe)

running 16 tests
test established_rows_before_an_open_quote_can_still_be_reordered ... ok
test deleting_a_cell_prefix_keeps_its_row_id ... ok
test raw_deletion_across_a_whole_row_and_next_prefix_keeps_the_survivor_id ... ok
test identical_rows_move_by_id_and_noop_moves_preserve_revision ... ok
test cells_replace_only_the_target_and_read_back_exact_values ... ok
test broken_rows_and_unknown_headers_accept_raw_repairs_without_guessing_columns ... ok
test params_add_csv_quotes_only_when_required ... ok
test row_forms_reject_unknown_destination_and_invalid_notation_atomically ... ok
test raw_split_merge_replace_and_whole_line_delete_have_defined_identity ... ok
test semantic_noops_preserve_redundant_quotes ... ok
test comment_like_tc_values_remain_cells_for_set_and_insert ... ok
test shared_history_atomic_batches_revision_content_and_noops ... ok
test unresolved_notation_and_bad_targets_are_typed_atomic_errors ... ok
test row_operations_preserve_source_numbers_endings_and_identity ... ok
test params_preserve_other_pairs_and_distinguish_empty_from_removal ... ok
test row_forms_reject_unresolved_sources_and_destinations_without_changing_history ... ok

test result: ok. 16 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests\edit_properties.rs (target\debug\deps\edit_properties-110fb4cf1cee5acf.exe)

running 6 tests
test generated_params_edits_preserve_other_pairs ... ok
test generated_row_operations_preserve_all_other_bytes_ids_and_reparse ... ok
test generated_param_operations_preserve_untouched_pairs_and_reparse ... ok
test generated_form_edits_are_local_and_read_back ... ok
test arbitrary_raw_edits_are_local_keep_untouched_ids_and_reparse ... ok
test random_mixed_edit_sequences_restore_every_snapshot_and_redo ... ok

test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 17.28s

     Running tests\lookup_contract.rs (target\debug\deps\lookup_contract-a5ab7a55ba2d5fc7.exe)

running 7 tests
test ascii_only_names_and_literal_aliases_without_normalization ... ok
test all_duplicate_candidates_even_separated_and_different_other_cells ... ok
test doc02_example_exact_command_and_progress_slot_only ... ok
test unreadable_command_blocks_command_lookup_but_not_slot_lookup ... ok
test unresolved_regions_and_unknown_headers_are_explicit_and_comments_are_not_candidates ... ok
test uncertain_identities_block_exact_absence_and_slot_completeness ... ok
test reference_and_document_numbers_share_all_reading_rules ... ok

test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests\properties.rs (target\debug\deps\properties-319adc42f018591c.exe)

running 5 tests
test quoted_csv_values_decode_without_normalization ... ok
test arbitrary_bytes_never_panic_and_reject_exactly_non_utf8 ... ok
test arbitrary_utf8_is_lossless ... ok
test generated_records_have_expected_cells_params_and_grouping ... ok
test csv_shaped_utf8_is_lossless ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.40s

     Running tests\read_contract.rs (target\debug\deps\read_contract-fc2016313fd1156c.exe)

running 32 tests
test absent_header_does_not_consume_the_first_data_row ... ok
test case_only_query_mismatch_is_not_absence_and_carries_a_source_diagnostic ... ok
test all_six_input_states_remain_distinct ... ok
test comments_and_empty_document_are_preserved_without_data ... ok
test conflicting_time_columns_are_an_error_and_wait_time_is_not_a_column ... ok
test broken_rows_are_retained_without_invented_slot_membership ... ok
test document_02_section_1_structure_and_values ... ok
test case_variant_keys_are_unresolved_in_input_and_all_related_queries ... ok
test document_02_section_3_context_structure ... ok
test duplicate_keys_do_not_choose_a_value ... ok
test exact_bom_crlf_and_comment_positions ... ok
test ids_are_unique_for_identical_and_broken_rows_and_not_serialized ... ok
test identity_notations_with_undefined_meaning_are_unresolved ... ok
test invalid_pairs_leave_valid_neighbors_and_source_locations ... ok
test invalid_utf8_is_typed_and_no_replacement_character_is_inserted ... ok
test every_shared_fixture_roundtrips ... ok
test mixed_endings_no_bom_and_no_final_newline ... ok
test multiline_review_reproduction_does_not_assert_errors_comments_or_blanks ... ok
test non_line_initial_hashes_and_fully_quoted_records_are_readable ... ok
test nonadjacent_slots_and_test_cases_keep_first_occurrence_order ... ok
test noncanonical_headers_are_diagnosed_without_positional_guessing ... ok
test fixtures_reject_private_looking_values ... ok
test params_first_equal_and_quoted_delimiters ... ok
test quoted_line_break_does_not_gain_unverified_semantics ... ok
test raw_cell_decoded_csv_and_params_are_three_distinct_views ... ok
test registered_assumptions_are_exposed_with_their_hc_ids ... ok
test timeout_is_recognized_but_its_meaning_is_not_assumed ... ok
test surrounding_identity_whitespace_is_unresolved_not_a_decimal_error ... ok
test unicode_params_diagnostics_point_into_original_quoted_csv ... ok
test whitespace_only_lines_have_their_own_unresolved_classification ... ok
test undefined_params_forms_remain_unresolved ... ok
test window_time_is_only_a_digit_reading_not_an_execution_rule ... ok

test result: ok. 32 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running unittests src\lib.rs (target\debug\deps\hbs_hilbench-a796b75286643ac0.exe)

running 22 tests
test inspect_tests::peer_entry ... ok
test inspect_tests::launch_spec_and_lexical_paths_are_exact_without_process_or_file_reads ... ok
test inspect_tests::bad_paths_never_reach_server ... ok
test inspect_tests::prepare_once_and_inspect_drive_ping_and_retain_request_and_raw_response ... ok
test inspect_tests::initialization_failures_remain_unavailable_with_original_mcp_reason ... ok
test inspect_tests::call_failures_preserve_original_mcp_results_and_never_resend ... ok
test inspect_tests::silence_remains_pending_until_close_or_caller_abandonment_without_retry ... ok
test job_tests::abandoning_pending_job_calls_sends_no_cancellation_or_retry ... ok
test job_tests::shared_session_prepares_once_interleaves_features_and_drives_ping ... ok
test summary_tests::inspect_shape_error_keeps_stdin_open_after_prepare ... ok
test summary_tests::inspect_missing_argument_keeps_stdin_open_after_prepare ... ok
test summary_tests::inspect_unknown_required_keeps_stdin_open_after_prepare ... ok
test summary_tests::summary_requires_terminal_and_sends_exactly_one_opaque_id_request ... ok
test job_tests::lost_get_and_cancel_responses_are_not_job_completion_or_retries ... ok
test job_tests::unavailable_features_do_not_close_other_features_or_an_empty_session ... ok
test job_tests::start_preflight_and_reserved_devices_send_nothing ... ok
test summary_tests::summary_schema_defects_disable_only_summary_and_preserve_all_other_calls ... ok
test inspect_tests::tool_checks_preserve_list_and_distinguish_rpc_from_domain_duplicates ... ok
test job_tests::saved_ids_reconnect_to_same_workspace_without_restart ... ok
test job_tests::start_failure_records_are_complete_and_never_retried ... ok
test summary_tests::summary_failures_keep_response_evidence_and_never_retry ... ok
test job_tests::feature_schemas_reject_independently_and_keep_original_list ... ok

test result: ok. 22 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.16s

     Running tests\duplicates.rs (target\debug\deps\duplicates-37105cf1b4d31b17.exe)

running 7 tests
test opaque_values_keep_duplicate_keys_and_exact_json_tokens ... ok
test unparsed_extensions_and_distinct_decoded_keys_remain_allowed ... ok
test review_eight_duplicate_responses_are_shape_errors ... ok
test catalog_duplicate_after_stdout_prefix_keeps_element_index_and_excerpt ... ok
test known_duplicates_cover_remaining_interpreted_objects ... ok
test unknown_and_escaped_keys_are_checked_at_every_interpreted_object ... ok
test duplicate_input_prefixes_and_corruptions_are_total_and_deterministic ... ok

test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s

     Running tests\inspect_decode.rs (target\debug\deps\inspect_decode-4ba80e342632fde4.exe)

running 9 tests
test inspect_fixture_bytes_are_utf8_lf_without_bom ... ok
test empty_errors_and_three_truncation_states_never_claim_pass ... ok
test mixed_errors_keep_order_spelling_raw_and_limited_scope ... ok
test duplicate_read_objects_fail_and_opaque_interiors_remain_raw ... ok
test two_valid_text_envelopes_and_inspect_shape_kinds_are_explicit ... ok
test failure_classes_are_distinct_and_tool_failure_retains_envelope_detail ... ok
test bad_element_rejects_whole_list_with_index_and_original_element ... ok
test strict_carrier_envelope_and_known_field_types ... ok
test arbitrary_small_tool_results_are_total_and_deterministic ... ok

test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.23s

     Running tests\job_decode.rs (target\debug\deps\job_decode-bec5289723bba9c0.exe)

running 7 tests
test job_fixture_bytes_are_utf8_lf_without_bom ... ok
test location_spelling_is_exact_and_record_sequence_never_becomes_position ... ok
test three_start_outcomes_preserve_opaque_identifiers_status_and_errors ... ok
test states_progress_and_exit_code_are_independent_observations ... ok
test query_rejection_tool_failure_and_cancel_acceptance_remain_distinct ... ok
test carrier_envelope_duplicates_and_all_known_types_are_strict ... ok
test arbitrary_small_job_results_are_total_deterministic_and_unverified ... ok

test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.46s

     Running tests\properties.rs (target\debug\deps\properties-b42b997841c441d8.exe)

running 2 tests
test arbitrary_small_outputs_are_total_and_deterministic ... ok
test every_fixture_prefix_and_single_byte_corruption_is_total_and_deterministic ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.07s

     Running tests\queries.rs (target\debug\deps\queries-44632ba62c19a8bf.exe)

running 14 tests
test absent_path_and_rpc_failures_never_become_query_success ... ok
test execution_failures_attach_supplied_observations_without_inventing_values ... ok
test command_id_mapping_is_explicit_and_taints_card_evidence ... ok
test five_requests_preserve_argv_paths_environment_and_cooperative_lifetime ... ok
test cards_keep_body_sources_and_opaque_continuations_separate ... ok
test catalog_rejects_whole_list_with_element_location_and_excerpt ... ok
test catalog_snapshot_retains_order_missing_empty_and_all_value_evidence ... ok
test opaque_metadata_and_surrogate_marker_are_preserved_without_inference ... ok
test search_keeps_order_duplicates_snippets_and_unknown_completeness ... ok
test all_response_contract_lists_include_route_shape_and_unverified_status ... ok
test invalid_bytes_and_json_are_distinct_bounded_failures ... ok
test schema_version_requires_exact_integer_one ... ok
test field_shapes_enforce_required_optional_null_and_exclusivity ... ok
test exit_and_envelope_success_matrix_uses_no_bench_code_meanings ... ok

test result: ok. 14 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests\summary_decode.rs (target\debug\deps\summary_decode-33ebb54309e6227c.exe)

running 8 tests
test summary_fixtures_are_utf8_lf_without_bom ... ok
test file_existence_never_provides_contents_or_measured_time ... ok
test read_objects_reject_decoded_duplicate_keys_with_path_key_and_raw_evidence ... ok
test summary_facts_preserve_spelling_units_and_prior_job_without_a_verdict ... ok
test every_missing_or_incomplete_fact_has_its_own_reason ... ok
test summary_rejections_carriers_and_tool_failures_remain_distinct ... ok
test every_known_type_and_null_error_rejects_the_whole_summary ... ok
test small_arbitrary_bytes_and_summary_mutations_are_deterministic_and_unverified ... ok

test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.30s

     Running unittests src\main.rs (target\debug\deps\hbs_hilbench_double-da3516abf053b9b4.exe)

running 3 tests
test mcp::tests::duplicate_scan_compares_keys_within_each_object_after_json_validation ... ok
test mcp::tests::rejected_initialization_cannot_be_retried ... ok
test mcp::tests::job_transcripts_repeat_bytes_and_ignore_opaque_start_values ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s

     Running tests\cli.rs (target\debug\deps\cli-6be1ddd39f48c02b.exe)

running 10 tests
test search_rejects_type_in_the_fourth_argument_position ... ok
test normal_catalog_demonstrates_missing_empty_and_populated_optional_values ... ok
test executable_name_matching_is_ascii_case_insensitive ... ok
test unpaired_utf16_arguments_and_file_names_never_panic ... ok
test unknown_names_include_original_name_in_the_error ... ok
test built_name_and_normal_copy_answer_all_five_queries ... ok
test positional_values_are_opaque_including_empty_unicode_and_spaces ... ok
test unsupported_commands_missing_flags_and_reordered_arguments_are_errors ... ok
test duplicate_scenarios_preserve_the_injected_bytes_and_unaffected_queries ... ok
test all_scenarios_are_deterministic_and_only_change_the_documented_queries ... ok

test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 17.69s

     Running tests\contract.rs (target\debug\deps\contract-faccf1eb7eb0e9a5.exe)

running 4 tests
test invalid_executables_are_rejected_before_launch_with_unavailable_diagnostics ... ok
test unknown_scenario_preserves_double_stderr_and_exit_64 ... ok
test normal_snapshot_exposes_unverified_values_absence_and_alias_collisions ... ok
test every_scenario_runs_all_five_queries_against_independent_contract_expectations ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 8.43s

     Running tests\inspect_contract.rs (target\debug\deps\inspect_contract-7a18c9207035403e.exe)

running 2 tests
test invalid_executables_are_rejected_before_any_mcp_process_launch ... ok
test every_mcp_scenario_obeys_the_independent_inspection_contract ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.28s

     Running tests\job.rs (target\debug\deps\job-3a3de102a66dae38.exe)

running 5 tests
test duplicate_oracle_counts_only_direct_members_in_the_same_object ... ok
test normal_lifecycle_has_strict_inputs_opaque_ids_and_terminal_summary ... ok
test normal_cancel_has_an_active_transition_and_does_not_reset_when_repeated ... ok
test reconnect_uses_a_fresh_fixed_sequence_without_shared_state_or_files ... ok
test each_job_injection_has_one_process_and_keeps_other_messages_normal ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.66s

     Running tests\mcp.rs (target\debug\deps\mcp-631a8bcdafdfc8c9.exe)

running 6 tests
test raw_member_checks_distinguish_nested_objects_and_array_elements ... ok
test normal_session_enforces_order_preserves_ids_and_reports_own_errors ... ok
test notifications_and_unmatched_responses_are_diagnostic_without_replies ... ok
test argv_shape_is_exact_while_workspace_is_opaque ... ok
test mcp_scenario_names_leave_all_five_cli_responses_normal ... ok
test each_injection_uses_one_process_with_its_own_ordered_session ... ok

test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.86s

     Running unittests src\lib.rs (target\debug\deps\hbs_plan-a3d801a0373315fe.exe)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests\analysis_properties.rs (target\debug\deps\analysis_properties-da05e00e7f49fd8f.exe)

running 3 tests
test a_large_shared_unknown_slot_does_not_duplicate_all_observation_causes_per_expect ... ok
test generated_evidence_follows_document_window_oracle_not_expect_cell ... ok
test arbitrary_bounded_inputs_preserve_totality_determinism_and_explicit_unknowns ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.07s

     Running tests\basis_contract.rs (target\debug\deps\basis_contract-89920952a19eb75c.exe)

running 5 tests
test classification_assumption_is_independent_of_supplier_evidence_with_t052_gap ... ok
test execution_and_action_order_have_separate_exact_bases ... ok
test direct_wait_basis_tracks_only_the_selected_time_source ... ok
test studio_wait_checks_preserve_exact_basis_for_each_outcome ... ok
test evidence_shapes_and_judgment_keep_exact_direct_bases ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s

     Running tests\checks.rs (target\debug\deps\checks-562b1f3d53f3208c.exe)

running 10 tests
test document_02_same_slot_reference_is_uncheckable_not_missing_definition ... ok
test supplied_graph_conditions_preserve_candidate_certainty_and_source ... ok
test relation_order_keys_and_unplaced_reasons_are_forwarded_exactly ... ok
test unknown_roles_block_graph_claims_and_remain_visible_without_any_links ... ok
test unknown_command_without_wait_time_is_not_a_check_target ... ok
test unknown_command_with_explicit_wait_time_keeps_classification_reason ... ok
test unknown_wait_time_presence_preserves_document_reading_reason ... ok
test wait_wait_time_presence_preserves_document_reading_reason ... ok
test known_action_and_expect_are_not_wait_time_check_targets ... ok
test explicit_wait_conditions_distinguish_match_nonmatch_unknown_and_absent ... ok

test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests\command_reading.rs (target\debug\deps\command_reading-14c8645e6618f0a3.exe)

running 2 tests
test other_command_failures_keep_the_existing_reasons ... ok
test classification_and_roles_use_the_document_name_reader_without_trimming ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests\conditional_wait.rs (target\debug\deps\conditional_wait-7fea2d1e47abfbfe.exe)

running 9 tests
test names_params_and_other_catalog_fields_do_not_supply_wait_behavior ... ok
test absent_knowledge_and_lookups_reuse_existing_reasons ... ok
test supplied_upper_bound_is_independent_of_classification_and_preserves_evidence ... ok
test direct_behavior_does_not_fill_classification_and_unknown_behavior_keeps_raw_text ... ok
test conditional_rows_block_only_the_shared_window_without_summing_any_time ... ok
test shared_catalog_fixture_retains_all_five_supplied_states_and_exact_key_spelling ... ok
test classification_combinations_keep_their_own_order_and_uncertainty ... ok
test existing_direct_wait_values_survive_and_maximum_is_not_a_studio_timeout_check ... ok
test maximum_value_and_key_failures_are_distinct_without_window_fallback ... ok

test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests\conditional_wait_properties.rs (target\debug\deps\conditional_wait_properties-5a63ab20ce261ce0.exe)

running 2 tests
test small_documents_with_all_wait_behaviors_are_total_deterministic_and_preserve_inputs ... ok
test generated_unclassified_conditional_rows_match_an_independent_upper_bound_oracle ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.06s

     Running tests\contract.rs (target\debug\deps\contract-b8d99e64a934fbd2.exe)

running 25 tests
test catalog_lookup_controls_alias_and_ascii_case_without_normalization ... ok
test classification_distinguishes_missing_catalog_missing_command_and_missing_kind ... ok
test action_maximum_uses_the_winning_row_and_never_adds_windows ... ok
test action_only_zero_has_no_additional_shared_wait ... ok
test action_expect_zero_uses_five_even_if_expect_is_longer ... ok
test empty_headerless_and_broken_inputs_remain_total_without_fabricating_cells ... ok
test ambiguous_other_and_unreadable_classifications_have_distinct_reasons ... ok
test equal_action_maxima_preserve_all_winning_rows ... ok
test expect_only_uses_the_longest_window_including_every_tie ... ok
test absent_wait_param_uses_csv_for_direct_wait_but_leaves_composition_unknown ... ok
test context_document_example_requires_supplied_classification ... ok
test input_identity_tracks_content_versions_and_unversioned_catalog_changes ... ok
test legacy_timeout_blocks_all_windows_but_not_explicit_direct_wait ... ok
test every_unreadable_window_or_classification_blocks_its_shared_window ... ok
test maximum_representable_times_are_not_summed_or_narrowed ... ok
test numeric_execution_order_groups_nonadjacent_rows_in_file_order ... ok
test original_empty_dash_digits_and_unresolved_window_inputs_remain_distinct ... ok
test wait_name_prefix_never_overrides_supplied_nonwait_classification ... ok
test mixed_wait_compositions_remain_unknown_but_position_is_preserved ... ok
test wait_examples_keep_direct_wait_and_shared_cycle_separate ... ok
test supplier_name_alias_and_kind_evidence_survives_derivation ... ok
test single_wait_cycle_is_independent_of_explicit_wait_magnitude_and_has_order_basis ... ok
test unknown_tc_and_unresolved_csv_regions_are_never_silently_dropped ... ok
test explicit_invalid_wait_never_falls_back_to_csv ... ok
test unknown_sequence_blocks_its_tc_but_keeps_other_tc_known ... ok

test result: ok. 25 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests\evidence.rs (target\debug\deps\evidence-7cb72c94a3e5f5d3.exe)

running 6 tests
test suggestive_names_params_and_metadata_never_supply_evidence ... ok
test nonadjacent_members_share_only_their_own_slot_window ... ok
test unknown_catalog_command_classification_and_kind_have_distinct_reasons ... ok
test document_03_example_has_three_distinct_shapes_and_missing_kind ... ok
test uncertain_observation_and_placement_block_only_dependent_shapes ... ok
test supplied_other_raw_text_and_non_expect_mismatch_are_not_discarded ... ok

test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests\impact.rs (target\debug\deps\impact-499db532a0c27185.exe)

running 12 tests
test expect_slot_move_reports_both_windows_and_unknown_reception_range ... ok
test action_reordering_exposes_before_and_after_action_sequence ... ok
test doc02_wait_move_preserves_direct_wait_and_exposes_new_position ... ok
test expect_reordering_keeps_consumption_notice_without_guessing_channel_keys ... ok
test duplication_reports_new_overlap_and_changed_context_source_with_evidence ... ok
test expect_only_time_edit_recalculates_the_shared_maximum ... ok
test wait_move_inside_action_order_reports_positions_even_if_shared_cycle_is_unknown ... ok
test unrelated_editors_and_changed_catalog_content_never_produce_row_impacts ... ok
test doc03_expect_time_does_not_extend_actions_and_action_edit_changes_winner ... ok
test description_edits_and_undo_report_no_change_when_semantics_are_known ... ok
test unknown_facts_do_not_become_no_effect_even_when_unchanged ... ok
test many_changed_rows_share_slot_facts_once_and_wait_unknowns_are_indirect ... ok

test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s

     Running tests\impact_scope.rs (target\debug\deps\impact_scope-bfd69590c4cf64a8.exe)

running 6 tests
test unordered_definition_groups_remain_visible_in_persistent_impacts ... ok
test many_wait_positions_share_the_original_slot_order_cause ... ok
test replacing_an_id_with_identical_source_still_limits_the_edit_scope ... ok
test same_slot_missing_command_blocks_local_edits_once_per_cause ... ok
test unrelated_missing_command_does_not_poison_any_slot_local_edit ... ok
test unplaced_rows_only_block_slots_matching_their_known_identity_component ... ok

test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s

     Running tests\key_assumptions.rs (target\debug\deps\key_assumptions-442c8f2787f2c11d.exe)

running 2 tests
test registered_key_assumptions_survive_decoded_quoted_values ... ok
test resource_keys_do_not_normalize_unicode_or_accept_surrounding_notation_space ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests\observation_basis.rs (target\debug\deps\observation_basis-e5b1039b01719742.exe)

running 3 tests
test unclassified_without_supplied_behavior_has_exact_observation_basis ... ok
test action_expect_without_supplied_behavior_has_exact_observation_basis ... ok
test direct_wait_without_supplied_behavior_has_exact_observation_basis ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests\preview.rs (target\debug\deps\preview-e71bdd7442d2777d.exe)

running 4 tests
test inserted_preview_ids_are_local_to_the_preview_not_future_live_edits ... ok
test raw_replacement_preview_preserves_live_document_ids_and_undo_redo ... ok
test form_edit_preview_preserves_live_document_ids_and_undo_redo ... ok
test selected_diff_preview_preserves_live_document_ids_and_undo_redo ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests\properties.rs (target\debug\deps\properties-b781335e81b63078.exe)

running 2 tests
test arbitrary_small_documents_and_catalogs_are_total_deterministic_and_lossless_in_identity ... ok
test generated_known_slots_agree_with_document_rule_oracle ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.04s

     Running tests\relation_order.rs (target\debug\deps\relation_order-73a18cfa12f596cc.exe)

running 9 tests
test unknown_classification_cannot_supply_file_order_for_known_roles ... ok
test earlier_start_does_not_choose_first_of_multiple_unordered_stops ... ok
test same_slot_redefinition_prevents_selecting_an_earlier_slot_as_latest ... ok
test known_action_and_wait_order_survives_unordered_references ... ok
test expect_reference_has_same_unresolved_order_on_either_side_of_definition ... ok
test ambiguous_resource_group_does_not_choose_a_last_start_or_skip_prior_stops ... ok
test multiple_unordered_definitions_propagate_until_a_later_definition ... ok
test expect_resource_roles_never_create_ordered_same_slot_pairs_or_orphans ... ok
test repeated_ambiguous_resource_slots_keep_linear_shared_provenance ... ok

test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s

     Running tests\relations.rs (target\debug\deps\relations-cc8b10d71fef4fd6.exe)

running 10 tests
test unplaced_rows_and_hidden_roles_taint_pairing_without_losing_endpoints ... ok
test doc02_context_roles_make_candidates_and_retain_supplier_assumptions ... ok
test context_persists_and_references_use_latest_preceding_supplied_definition ... ok
test resource_order_crosses_tc_and_slot_boundaries_with_overlap_chain ... ok
test roles_unknown_empty_other_missing_command_and_no_catalog_remain_visible ... ok
test multiple_roles_survive_and_supplier_order_is_not_an_intra_row_execution_order ... ok
test keys_never_fall_back_and_keep_ambiguity_and_notation_reasons ... ok
test exact_values_are_case_sensitive_without_coercion_and_family_is_ignored ... ok
test long_overlap_runs_have_linear_edge_and_provenance_counts ... ok
test generated_small_documents_and_role_catalogs_are_total_deterministic_and_bounded ... ok

test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.16s

     Running tests\rule_documentation.rs (target\debug\deps\rule_documentation-d43aa2af702e636c.exe)

running 1 test
test rule_table_covers_every_variant_and_exact_reference ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running unittests src\lib.rs (target\debug\deps\hbs_project-83ccef583206e82d.exe)

running 17 tests
test windows::tests::errors_missing_directory_invalid_utf8_and_size_are_distinct ... ok
test windows::tests::byte_detection_ignores_mtime_only_and_detects_bytes_with_restored_mtime ... ok
test windows::tests::parent_removed_from_path_preserves_moved_original ... ok
test windows::tests::read_only_and_multiple_hard_links_leave_original_and_no_side_files ... ok
test windows::tests::junction_kind_change_is_a_conflict_without_touching_target ... ok
test windows::tests::listing_is_sorted_bounded_lossless_and_never_follows_junctions ... ok
test windows::tests::exclusive_and_deny_delete_locks_fail_read_detect_and_save_without_side_files ... ok
test windows::tests::failure_after_temporary_flush_cleans_up_and_preserves_original ... ok
test windows::tests::post_replace_mismatch_retains_original_backup_and_reports_cause_and_path ... ok
test windows::tests::occupied_temporary_and_backup_names_are_preserved ... ok
test windows::tests::changed_deleted_and_directory_conflicts_never_overwrite_and_confirmed_state_is_conditional ... ok
test windows::tests::preserves_hidden_system_creation_time_and_named_stream ... ok
test windows::tests::changes_during_temporary_write_are_checked_again_before_replacement ... ok
test windows::tests::post_replace_unreadable_retains_backup_and_cleanup_failure_is_saved_with_warning ... ok
test windows::tests::lossless_open_and_save_fixtures_and_new_identity ... ok
test windows::tests::small_generated_bytes_and_names_are_deterministic_without_panics ... ok
test windows::tests::concurrent_peer_moves_work_during_each_operation_and_all_handles_close ... ok

test result: ok. 17 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.65s

     Running unittests src\lib.rs (target\debug\deps\hbs_rpc-7a880d0d40176947.exe)

running 12 tests
test mcp::tests::stdin_peer ... ok
test process::tests::capture_limit_is_explicit_and_drains_the_source ... ok
test platform::implementation::tests::empty_job_finishes_without_any_completion_notification ... ok
test framing::tests::bounded_frames_and_endings ... ok
test process::tests::read_and_wait_failures_keep_only_observed_values ... ok
test protocol::tests::opaque_rpc_values_keep_duplicate_keys_and_spelling ... ok
test protocol::tests::pretty_payload_is_one_line_without_number_or_string_changes ... ok
test protocol::tests::duplicate_survey_rpc_rows_and_decoded_keys_are_rejected ... ok
test protocol::tests::external_shapes_and_deep_values_never_panic ... ok
test platform::implementation::tests::partial_membership_and_real_query_errors_stay_distinct ... ok
test platform::implementation::tests::changing_membership_is_neither_an_error_nor_completion ... ok
test mcp::tests::initialization_failure_and_abandonment_close_stdin_before_explicit_close ... ok

test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.31s

     Running tests\contract.rs (target\debug\deps\contract-4be3bff67f982fc1.exe)

running 1 test
test raw_message_is_the_lossless_extension_surface ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests\mcp.rs (target\debug\deps\mcp-ad28a643c36506ed.exe)

running 14 tests
test peer::entry ... ok
test duplicate_server_methods_are_faults_without_replies ... ok
test accepted_revisions_order_raw_fields_and_tools ... ok
test server_requests_and_unrecognized_messages_are_visible_and_connection_continues ... ok
test dropping_pending_sends_no_cancel_and_dropping_initialization_cannot_restart ... ok
test duplicate_survey_initialize_rows_fail_the_session ... ok
test tools_capability_empty_list_and_bad_arguments_are_explicit ... ok
test opaque_interiors_and_old_revision_extensions_are_preserved ... ok
test silence_is_pending_until_close_and_abnormal_exit_ends_all_requests ... ok
test pagination_has_cursor_page_tool_and_byte_bounds ... ok
test rpc_errors_and_no_response_never_become_tool_results ... ok
test malformed_tool_envelopes_are_distinct_and_preserve_source ... ok
test duplicate_survey_list_and_call_rows_fail_whole_operations ... ok
test failed_initialization_is_terminal_with_original_response ... ok

test result: ok. 14 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.71s

     Running tests\transport.rs (target\debug\deps\transport-66933f04ac453847.exe)

running 30 tests
test all_pending_finish_on_stdout_eof_before_process_exit ... ok
test duplicate_ids_do_not_complete_any_request_and_valid_replies_still_work ... ok
test cancelling_capture_future_obeys_the_launch_policy ... ok
test cooperative_close_drop_and_caller_unwind_never_force_termination ... ok
test captures_bytes_stderr_numeric_exit_and_true_empty_output ... ok
test both_policies_isolate_a_windowless_console_with_inheritance_control ... ok
test inherited_environment_preserves_and_overrides ... ok
test failed_runs_preserve_bounded_streams_and_actual_exit ... ok
test duplex_ids_precision_extensions_and_explicit_notification ... ok
test malformed_input_is_visible_and_connection_continues ... ok
test oversized_line_and_unread_events_are_bounded_and_fatal ... ok
test owned_root_exit_reaps_stdout_holding_descendant_before_wait_and_ended ... ok
test owned_capture_reaps_stdout_holding_descendant_on_root_exit ... ok
test support::peer::entry ... ok
test argv_unicode_environment_and_hidden_console ... ok
test rejects_launch_before_spawn_and_keeps_original_paths ... ok
test support::bounded_tests::output_burst_worker ... ok
test stdout_close_finishes_pending_without_killing_cooperative_child ... ok
test support::bounded_tests::closed_diagnostics_preserve_values_panics_and_fixture_drop ... ok
test support::bounded_tests::transport_end_reason_survives_a_full_event_batch ... ok
test support::bounded_tests::zero_selected_tests_fail_and_keep_the_failed_case_directory ... ok
test support::bounded_tests::transport_fault_worker ... ok
test rpc_stderr_is_separate_and_complete ... ok
test reordered_responses_unique_ids_and_last_reply_survive_exit ... ok
test pending_capacity_and_id_history_are_bounded ... ok
test requests_are_sent_once_and_dropping_wait_does_not_send_cancel ... ok
test support::bounded_tests::slow_supervisor_preserves_success_and_failure_after_output_burst ... ok
test write_failure_ends_pending_without_retry ... ok
test owned_tree_explicit_drop_and_owner_process_exit_reap_descendants ... ok
test support::bounded_tests::occupied_case_names_survive_concurrent_supervised_cases ... ok

test result: ok. 30 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.35s

   Doc-tests hbs_agent

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_catalog

running 1 test
test crates\hbs_catalog\src\lib.rs - (line 7) - compile fail ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.10s

   Doc-tests hbs_debug

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_doc

running 1 test
test crates\hbs_doc\src\lib.rs - (line 5) ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s


running 1 test
test crates\hbs_doc\src\model.rs - model::RowId (line 173) - compile fail ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.06s

all doctests ran in 1.00s; merged doctests compilation took 0.44s
   Doc-tests hbs_hilbench

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_plan

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_project

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_rpc

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 9 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 50 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-a\Cargo.toml --metadata-path D:\hbstudio-wt\dev-a\target\gate-dependencies-9a0122bf274448d180665757bf1653f7.json --workspace --all-features --locked --config D:\hbstudio-wt\dev-a\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 3 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

## 접점

없음. 제품 공개 접점 및 공통 시험 감독의 인터페이스를 바꾸지 않았다.

## 지시서와 다른 점, 남은 것

없음. F1만 수정했다. 수정 전달에서 후속 T060으로 분리한 `drive` 경쟁과 이번 회차에서 요구하지 않은 M8·M9는 변경하지 않았다. `crates/hbs_agent/tests/**`도 수정하지 않았다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

없음. 기존 표준 라이브러리와 시험 지원 코드만 사용했으며 외부 코드를 가져오지 않았다.

## "연동 미검증"으로 둔 가정

없음. hilbench에 관한 새 가정이나 동작 변경이 없다. 실제 hilbench·장비·AI 에이전트는 실행하지 않았다.

## 매니저에게 요청

없음.

## 사용자 지시

> [dev-a] T056 r2: D:\hbstudio-wt\coord\tasks\T056-test-supervisor-output\fix-r2.md를 읽고 수행
