# T057 r1 보고
- Instruction-Rev: 10
- task: T057-rpc-stderr-overflow | round: 1 | status: done
- branch: task/T057-rpc-stderr-overflow | commit: 77380ecef5f53faa32421f56de62815da21dc64c | gate: PASS

## 변경 요약

- stderr 수신이 밀리면 원문을 더 보관하지 않고 버린 바이트 수를 센다. `StderrDropped(StderrLoss)` 사건으로 알리며 연결을 유지한다.
- `Message`와 `Fault`는 기존 16개 한도를 넘으면 `Fault(QueueFull)`로 끝난다. 마지막 사건 전에 그때까지 센 stderr 누락을 모두 알린다.
- 기존 stderr worker는 Events 해제/전송 종료 때문에 읽기를 멈추지 않는다. EOF 또는 실제 읽기 실패까지 비우고 기존 reaper가 회수한다.
- 마지막 사건 이후와 Events 해제 후의 누락도 `Connection::stderr_loss()`로 조회한다. 읽지 않고 버린 queued stderr도 누적값에 포함한다.
- 접점 10 문서를 새 계약으로 고쳤다. 제품 수신부인 MCP/ACP와 대역 패키지는 변경하지 않았다.

## 수용 기준별 근거

| 기준 | 근거 |
|---|---|
| 1 stderr 초과 후 연결·메시지 유지 | `stderr_overflow_preserves_rpc_and_reports_every_discarded_byte`: Cooperative/OwnedTree 각각, 고정 4 KiB 버퍼로 128 KiB를 쓴 뒤 JSON-RPC 메시지 하나를 보낸다. 쓰기 완료와 IO 회수까지 Events를 소비하지 않는다. 살아 있는 peer와 종료 원인 없음, 쓰기 실패 없음, 메시지 하나, 받은 바이트+누락량=쓴 바이트, 마지막 Ended를 확인한다. |
| 2 알림 순서 | `loss_precedes_later_stderr_without_using_strict_event_slots`: 두 누락 구간이 뒤따르는 stderr보다 먼저 나오고 중간 사건을 넘나들며 합쳐지지 않는다. `all_loss_precedes_each_terminal_and_late_drain_never_reopens_stream`: Ended와 QueueFull 각각, terminal 직전까지의 누락이 먼저 나오며 이후 누락은 누적값에만 남는다. 통합시험 두 개도 terminal을 받는 자리에서 합계를 대조한다. |
| 3 메시지 엄격함 | 기존 `oversized_line_and_unread_events_are_bounded_and_fatal`을 변경하지 않았다. `mixed_overflow_reports_stderr_before_the_terminal_fault`는 두 정책에서 stderr+메시지 초과, 미완료 요청 NoResponse(QueueFull), 전체 stderr 합계, 마지막 Fault(QueueFull)와 이후 None을 검증한다. |
| 4 Events 해제/전송 종료 뒤 drain | `stderr_is_drained_after_receiver_drop_and_terminal_event`: 두 정책 각각 Events를 먼저 해제한 경우, 메시지 초과의 마지막 Fault와 None을 실제 소비한 경우에 stderr 128 KiB 쓰기와 회수를 검증한다. peer의 성공 바이트/실패 bool 기록과 최종 누적값을 대조한다. 기존 Cooperative 강제 종료 금지 시험도 유지했다. |
| 5 넘치지 않는 stderr | 기존 `rpc_stderr_is_separate_and_complete`는 수정 없이 통과한다. 단위시험도 stderr 원문 순서와 NUL/비 UTF-8 바이트를 확인한다. |
| 6 메모리 한도/누락 계수 | `dropped_payload_storage_is_constant_for_a_sustained_burst`: 한 개의 4 KiB 배열을 10,000번 전달해도 15개 payload와 고정 크기 계수만 남는다. `receiver_drop_counts_unconsumed_payload_once_and_keeps_no_data`: 미소비 payload만 추가 계수하고 이미 센 누락은 재계수하지 않는다. `counter_overflow_is_explicit_and_delta_can_be_exact_again`: 거대한 입력 없이 u64 경계를 주입해 하한+overflowed 및 다음 delta의 정확성을 검증한다. |
| 7 문서 | `docs/interfaces/hbs_rpc.md`의 공개 표면, 실패 표, 한도 표, 스트림 종료 문단, 호출자 가정 금지와 MCP 전달 설명을 수정했다. 아래 접점 절에 전후 원문 diff를 첨부한다. |
| 8 목록 문서 제안 | 아래 접점 절에 `interfaces.md` 4.10 제안 문장을 적었다. 그 파일은 수정하지 않았다. |
| 9 의존성/게이트 | 매니페스트와 lock 변경 없음. 전체 workspace format/clippy/tests/dependencies/paths gate PASS. 원문 출력은 아래와 같다. |

새 프로세스 시험은 기존 `bounded::supervise("rpc-tests")` 감독과 `spec()`의 고유 target 폴더를 사용한다. 신호 장벽으로 시점을 정하고 sleep/부하/시간 추측으로 큐 초과를 만들지 않는다. 성공한 폴더 정리는 기존 감독에 맡긴다. 실제 hilbench/AI/장비 실행, 데스크톱 입력·화면 읽기는 하지 않았다.

## 설계 결정과 이유

1. 사건 큐를 `Event` 전용으로 바꿨다. 이 큐의 제품 사용자는 RPC 한 곳뿐이다. stderr 입장은 전체 큐 길이 15 미만일 때만 허용하고 Message/Fault는 기존 16칸을 모두 쓴다. stderr가 16칸을 다 채운 뒤 오는 메시지 하나가 QueueFull을 일으키지 않게 하기 위한 한 칸이다. `EVENT_CAPACITY=16`, stderr 조각 4096바이트, 송신 한도, 줄 한도, run 캡처 한도는 유지했다.
2. 누락은 각 payload 앞의 고정 크기 값 또는 tail 값 하나에 기록한다. 알림 자체가 payload 칸을 차지하지 않아 메시지 한도나 순서를 바꾸지 않는다. 다음 stderr 앞에서 해당 누락을 먼저 꺼내고, terminal 앞에서 남은 tail을 모두 꺼낸다. 버린 원문은 복사하거나 저장하지 않는다.
3. `StderrLoss { bytes: u64, overflowed: bool }`로 정확한 값과 셀 수 없는 경우를 구분한다. checked_add가 넘으면 MAX 하한과 overflowed=true를 유지한다. 사건은 구간별 delta, 연결 메서드는 처음부터의 누적값이다. 둘을 더하면 안 된다.
4. QueueFull terminal을 stderr EOF까지 지연하지 않았다. 기존 flood 계약은 상대가 살아 있어도 마지막 Fault를 먼저 받을 수 있어야 한다. terminal 반환과 계수는 같은 mutex로 선형화하며, 그때까지의 누락은 전부 앞서 전달한다. 그 뒤에도 drain은 계속하므로 사건으로 더 알릴 수 없는 양을 조회할 누적 표면을 추가했다. 최종값은 wait 완료 및 Events 완전 소비/해제 뒤 읽는다.
5. 새 worker는 없다. 기존 rpc-stderr는 EOF/읽기 실패까지 살고 rpc-reap이 join한다. Cooperative의 자식/자손이 파이프를 계속 쥐면 회수 대기가 계속될 수 있다는 기존 계약도 유지한다. 강제 종료/타이머/재시도/재연결을 추가하지 않았다.

## gate 출력

자기 worktree에서 `. .\ops\env.ps1` 성공 뒤 지정된 gate를 실행했다. 빌드 프로세스에만 `CARGO_BUILD_JOBS=4`를 지정해 동시 컴파일 수를 제한했다. `CARGO_TARGET_DIR`와 `RUSTUP_TOOLCHAIN`은 설정하지 않았다. 제품의 설정이나 환경 변수 읽기는 추가하지 않았다.

첫 실행은 기존 `hbs_hilbench::job_tests::shared_session_prepares_once_interleaves_features_and_drives_ping`의 112행 assertion에서 실패했다(21 passed, 1 failed). `inspect_tests::drive` 128행은 요청 future를 먼저 poll하고 Ready면 사건 stream을 더 소비하지 않고 반환한다. McpEvents가 ping reply 쓰기를 시작해 receipt를 기다리는 사이 peer가 ping reply를 받고 RPC 응답까지 보낸 뒤 drive가 깨면, RPC future가 먼저 Ready여서 이미 완료된 ServerRequest receipt를 사건으로 수집하기 전에 반환할 수 있다. 따라서 응답을 받은 drive의 사건 목록에 ping 완료 사건이 반드시 있다는 시험 가정은 성립하지 않는다. 코드로 확인한 가능한 실행 순서이며, 기준 커밋을 별도로 실행해 재현한 것은 아니다. 이 경로는 T057에서 수정하지 않았다. 제품·시험 수정 없이 전체 gate를 한 번 더 실행했다.

첫 실행 실패 부분 원문:

```text
failures:

---- job_tests::shared_session_prepares_once_interleaves_features_and_drives_ping stdout ----

thread 'job_tests::shared_session_prepares_once_interleaves_features_and_drives_ping' (49060) panicked at crates\hbs_hilbench\src\..\..\hbs_rpc\tests\support\bounded.rs:231:5:
waiting for test job_tests::shared_session_prepares_once_interleaves_features_and_drives_ping (all peer replies/events and cleanup), limit=30s, elapsed=799.1146ms: Ok(Ok(Exit { code: Some(101) }))
transport end: Some(StdoutClosed)
decode JSON-RPC: InvalidJson: EOF while parsing a value at line 1 column 0
decode JSON-RPC: InvalidJson: expected value at line 1 column 1 [excerpt: running 1 test]

worker-stdout.tail:

running 1 test
job_tests::shared_session_prepares_once_interleaves_features_and_drives_ping --- FAILED

failures:

failures:
    job_tests::shared_session_prepares_once_interleaves_features_and_drives_ping

test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 21 filtered out; finished in 0.61s


worker-stderr.tail:
waiting at crates\hbs_hilbench\src\inspect_tests.rs:154:36 for core::result::Result<(hbs_rpc::rpc::Connection, hbs_rpc::rpc::Events), hbs_rpc::error::Error>
waiting at crates\hbs_hilbench\src\inspect_tests.rs:180:9 for (core::result::Result<hbs_hilbench::session::SessionReady, hbs_hilbench::session::Unavailable>, alloc::vec::Vec<hbs_rpc::mcp::McpEvent>)
waiting at crates\hbs_hilbench\src\job_tests.rs:103:9 for (hbs_hilbench::inspect::InspectResponse, alloc::vec::Vec<hbs_rpc::mcp::McpEvent>)
waiting at crates\hbs_hilbench\src\job_tests.rs:111:30 for (hbs_hilbench::job::JobResponse<hbs_hilbench::job::StartRecord, hbs_hilbench::job::StartOutcome>, alloc::vec::Vec<hbs_rpc::mcp::McpEvent>)

thread 'job_tests::shared_session_prepares_once_interleaves_features_and_drives_ping' (41220) panicked at crates\hbs_hilbench\src\job_tests.rs:112:5:
assertion failed: events.iter().any(|e|
        matches!(e, McpEvent::ServerRequest { reply: Ok(()), .. }))
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
waiting at crates\hbs_hilbench\src\inspect_tests.rs:200:17 for (core::result::Result<hbs_rpc::process::Exit, hbs_rpc::error::Error>, alloc::vec::Vec<hbs_rpc::mcp::McpEvent>)

note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    job_tests::shared_session_prepares_once_interleaves_features_and_drives_ping

test result: FAILED. 21 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.62s

error: test failed, to rerun pass `-p hbs_hilbench --lib`
[gate] FAIL [tests]: cargo failed (exit 101)
```

두 번째 실행 원문:

```text
[gate] START inputs
> git merge-base --is-ancestor b94f03ad3cd3631ef4287bd880d1be98f61db251 HEAD
> git merge-base --is-ancestor b94f03ad3cd3631ef4287bd880d1be98f61db251 HEAD
[gate] Brief=D:\hbstudio-wt\coord\tasks\T057-rpc-stderr-overflow\brief.md; change-base=b94f03ad3cd3631ef4287bd880d1be98f61db251
[gate] START toolchain
> rustc -vV
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc; tree=D:\hbstudio-wt\dev-b
[gate] START format
> git ls-files -z --cached --others --exclude-standard; check LF and ASCII PowerShell sources
> cargo fmt --all -- --check
[gate] START clippy
> cargo clippy --workspace --all-targets --all-features --locked --target-dir D:\hbstudio-wt\dev-b\target -- -D warnings -D clippy::unwrap_used -D clippy::expect_used -D clippy::dbg_macro -D clippy::todo
powershell :     Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.24s
위치 줄:2 문자:72
+ ... JOBS = '4'; powershell -NoProfile -ExecutionPolicy Bypass -File tools ...
+                 ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
    + CategoryInfo          : NotSpecified: (    Finished `d...get(s) in 0.24s:String) [], RemoteException
    + FullyQualifiedErrorId : NativeCommandError
 
[gate] START tests
> cargo test --workspace --all-features --locked --target-dir D:\hbstudio-wt\dev-b\target
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.25s
     Running unittests src\lib.rs (target\debug\deps\hbs_agent-9f55c4fe908e2499.exe)

running 38 tests
test acp::tests::request_limit_peer ... ok
test acp::policy::tests::lexical_scope_is_component_based_and_fails_closed ... ok
test acp::tests::all_fourteen_updates_are_known_future_variants_are_not_errors ... ok
test acp::tests::every_interpreted_object_rejects_decoded_duplicate_keys ... ok
test filesystem::race_tests::external_file_worker ... ok
test filesystem::resync_tests::resync_ancestor_worker ... ok
test acp::tests::small_malformed_bytes_and_field_permutations_do_not_panic ... ok
test filesystem::attack_tests::empty_root_reparse_before_marker_create_never_writes_into_target ... ok
test filesystem::attack_tests::deletion_directory_changed_to_junction_preserves_outside_tree ... ok
test filesystem::attack_tests::root_reparse_at_final_close_reports_link_without_deleting_target ... ok
test filesystem::race_tests::live_marker_pins_root_and_ancestors_during_cleanup_handle_handoff ... ok
test filesystem::resync_probe_tests::excluded_new_outward_alias_can_share_future_writes_on_this_windows_host ... ok
test filesystem::attack_tests::collection_directory_changed_to_junction_during_query_hides_outside_metadata ... ok
test filesystem::race_tests::replacement_root_after_final_close_is_reported_and_never_deleted ... ok
test filesystem::attack_tests::cleanup_remaining_directory_changed_to_junction_hides_outside_metadata ... ok
test filesystem::attack_tests::transient_directory_junction_during_query_never_publishes_target_metadata ... ok
test filesystem::attack_tests::copied_marker_at_same_path_does_not_authorize_a_replacement_root ... ok
test filesystem::resync_tests::resync_junction_cleared_after_pinning_is_reported_and_preserved ... ok
test filesystem::resync_tests::resync_prior_turn_outward_alias_keeps_previous_bytes ... ok
test filesystem::tests::directory_guards_pin_root_and_ancestors_but_allow_copy_file_writes ... ok
test filesystem::resync_tests::resync_transient_ancestor_junction_is_rejected_without_mutations ... ok
test filesystem::windows::directory_record_tests::directory_record_layout_matches_the_published_windows_abi ... ok
test filesystem::windows::directory_record_tests::directory_records_preserve_names_and_stop_at_the_last_entry ... ok
test filesystem::windows::directory_record_tests::directory_records_reject_invalid_bounds_and_components ... ok
test filesystem::resync_tests::resync_retire_links_folders_and_failed_baseline_recovery ... ok
test filesystem::attack_tests::transient_ancestor_junction_is_rejected_in_prepare_collect_and_cleanup ... ok
test filesystem::resync_tests::resync_pinned_names_cannot_be_replaced_during_use ... ok
test filesystem::resync_tests::resync_exact_bytes_revision_add_remove_rename_and_extras ... ok
test filesystem::resync_tests::resync_write_failure_excludes_failed_baseline_and_continues_other_documents ... ok
test filesystem::resync_tests::resync_validation_and_ownership_fail_before_any_mutation ... ok
test filesystem::resync_tests::resync_retiring_each_slot_type_preserves_targets_and_folder_contents ... ok
test filesystem::resync_tests::resync_slot_types_keep_external_bytes_and_reject_owned_content ... ok
test filesystem::resync_tests::resync_check_use_swaps_are_rejected_without_touching_outside ... ok
test filesystem::resync_tests::resync_ancestors_allow_same_and_other_process_file_operations ... ok
test filesystem::attack_tests::inventory_spans_query_buffers_and_restarts_with_the_same_bounded_result ... ok
test acp::tests::sixteen_inflight_peer_requests_are_accepted_but_seventeenth_closes_input ... ok
test filesystem::race_tests::ancestors_allow_other_process_file_operations_during_every_workspace_operation ... ok
test filesystem::resync_tests::resync_small_arbitrary_names_and_entry_combinations_never_panic ... ok

test result: ok. 38 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.68s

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
test pending_wire_id_duplicates_and_reused_ids_do_not_confuse_decision_tokens ... ok
test response_loss_is_not_normal_stop_and_preserves_process_exit ... ok
test unsupported_content_busy_turn_and_late_decisions_never_send ... ok
test startup_mismatch_authentication_errors_and_duplicates_close_tree ... ok
test unsupported_requests_reply_once_unknown_notifications_never_reply ... ok
test updates_after_session_response_do_not_depend_on_future_poll_order ... ok

test result: ok. 16 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.92s

     Running tests\workspace_contract.rs (target\debug\deps\workspace_contract-e7e3bcec1beb8f64.exe)

running 14 tests
test invalid_and_duplicate_names_and_document_ids_write_nothing ... ok
test invalid_roots_are_rejected_before_writing ... ok
test all_selected_hunks_share_one_undo_and_apply_without_workspace_io ... ok
test stale_and_diff_rejections_leave_document_revision_and_history_unchanged ... ok
test selected_hunks_apply_once_and_empty_selection_preserves_history ... ok
test unreadable_result_retains_io_error_kind_code_and_message ... ok
test extra_entries_have_relative_paths_kinds_sizes_and_never_become_proposals ... ok
test prepare_copies_current_unsaved_bytes_and_unicode_names_exactly ... ok
test collection_distinguishes_unchanged_proposal_encoding_missing_large_and_directory ... ok
test bom_line_endings_and_final_newline_changes_remain_visible ... ok
test small_arbitrary_names_repeat_the_same_acceptance_or_rejection_without_writes_on_error ... ok
test extra_entry_budget_reports_truncation_deterministically ... ok
test small_utf8_results_keep_broken_rows_and_round_trip_through_one_undo ... ok
test small_arbitrary_bytes_are_deterministic_and_never_repaired ... ok

test result: ok. 14 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.73s

     Running tests\workspace_resync.rs (target\debug\deps\workspace_resync-965c3d49b4218145.exe)

running 2 tests
test occupied_agent_file_is_not_retired_on_the_next_turn ... ok
test coordinator_fixture_keeps_one_root_and_collects_only_successful_current_baselines ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s

     Running tests\workspace_safety.rs (target\debug\deps\workspace_safety-d7082e618fae70c7.exe)

running 13 tests
test exclusive_extra_file_lock_does_not_turn_metadata_into_content ... ok
test hardlink_cleanup_unlinks_only_and_does_not_change_external_bytes ... ok
test attached_and_extra_junctions_are_not_followed_or_deleted_through ... ok
test root_delete_lock_is_rejected_before_removing_contents_or_marker ... ok
test external_unpaired_utf16_filename_is_preserved_without_panicking ... ok
test locked_file_reports_original_io_and_remaining_entries_without_retry ... ok
test exclusive_marker_lock_prevents_collection_and_deletion ... ok
test marker_junction_and_replaced_workspace_root_are_not_followed ... ok
test unmarked_and_modified_markers_never_authorize_deletion ... ok
test root_and_ancestor_junctions_are_rejected_before_writes ... ok
test ordinal_case_renames_are_not_extras_and_do_not_delete_the_marker_early ... ok
test marker_copy_to_different_folder_is_not_ownership ... ok
test inventory_depth_limit_is_explicit_and_cleanup_still_removes_the_owned_tree ... ok

test result: ok. 13 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.04s

     Running unittests src\lib.rs (target\debug\deps\hbs_catalog-432d5f06ff0305f5.exe)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests\contract.rs (target\debug\deps\contract-b41212476718b0b3.exe)

running 11 tests
test empty_snapshot_has_no_fallback_and_empty_names_are_preserved ... ok
test ascii_policy_does_not_fold_non_ascii_or_normalize_unicode ... ok
test every_field_preserves_known_missing_and_unverified_separately ... ok
test collisions_return_every_record_without_choosing_a_winner ... ok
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
test malformed_ids_return_errors_with_the_exact_input ... ok
test every_t008_id_retains_its_spelling_and_status ... ok
test provider_example_combines_route_and_value_contracts ... ok
test route_rows_survive_lookup_with_order_and_duplicates ... ok
test valid_id_spelling_is_opaque_and_not_bounded_by_register_or_integer_size ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests\properties.rs (target\debug\deps\properties-6a9a5e3029b57313.exe)

running 2 tests
test long_unicode_and_control_inputs_are_not_truncated ... ok
test arbitrary_unicode_matches_scalar_oracle ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.80s

     Running tests\roles.rs (target\debug\deps\roles-c435d9a1320fa900.exe)

running 7 tests
test absent_roles_and_explicit_empty_roles_stay_distinct ... ok
test multiple_roles_keep_order_duplicates_and_do_not_imply_complete_knowledge ... ok
test shared_semantic_fixture_covers_all_states_and_documented_kinds ... ok
test supplied_semantics_do_not_replace_raw_metadata_or_classification ... ok
test uninterpreted_role_and_evidence_text_remains_byte_exact ... ok
test suggestive_text_and_classification_never_populate_semantics ... ok
test roles_and_evidence_preserve_each_status_in_name_alias_lookup_and_search ... ok

test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests\waits.rs (target\debug\deps\waits-13179fe59e248827.exe)

running 6 tests
test shared_wait_fixture_covers_states_variants_and_conflicting_inputs ... ok
test existing_fixtures_leave_wait_behavior_not_provided ... ok
test suggestive_names_and_metadata_never_supply_wait_behavior ... ok
test wait_variants_preserve_status_and_evidence_in_name_alias_lookup_and_search ... ok
test supplied_wait_behavior_and_classification_never_repair_each_other ... ok
test timeout_keys_and_unknown_wait_text_remain_byte_exact_without_key_validation ... ok

test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running unittests src\lib.rs (target\debug\deps\hbs_debug-a52c675d810980f6.exe)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests\contract.rs (target\debug\deps\contract-04a33cfbad976e92.exe)

running 20 tests
test absent_foreign_row_id_is_reported_and_preserved ... ok
test breakpoint_at_initial_boundary_does_not_prevent_leaving ... ok
test absent_catalog_and_available_empty_catalog_remain_distinct_inputs ... ok
test breakpoints_resolve_immediately_and_shared_boundary_members_remain_independent ... ok
test empty_header_only_and_entirely_unplaced_plans_have_no_invented_steps ... ok
test global_order_gap_marks_every_position_even_with_determined_action_orders ... ok
test document_examples_keep_observations_and_wait_evidence_separate_from_steps ... ok
test deleted_or_commented_rows_stay_unresolved_and_undo_restores_the_breakpoint ... ok
test empty_tc_scopes_mark_only_the_next_first_position_or_plan_end ... ok
test reusable_fake_fixture_has_handwritten_positions ... ok
test malformed_public_plans_are_rejected_without_repair ... ok
test last_command_and_last_slot_end_have_explicit_successors ... ok
test revision_and_exact_catalog_changes_make_staleness_sticky_and_stop_still_works ... ok
test uncertain_slot_retains_every_row_and_refuses_to_enter ... ok
test step_in_follows_numeric_slots_and_file_action_order_with_detached_rows ... ok
test unknown_boundary_is_reported_as_skipped_only_when_its_interior_is_bypassed ... ok
test skipping_operations_stop_at_intermediate_breakpoints_and_can_leave_the_hit ... ok
test unplaced_tc_without_slots_marks_the_initial_boundary_only ... ok
test unplaced_rows_and_plan_supplied_impact_are_exposed ... ok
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
test shared_row_reader_and_lookup_agree_on_names_and_distinct_reasons ... ok
test command_references_share_numeric_surrounding_whitespace_rules ... ok
test padded_commands_block_complete_exact_and_slot_only_without_becoming_candidates ... ok
test command_reading_keeps_cell_values_diagnostics_and_byte_diff_apply_unchanged ... ok
test padded_commands_do_not_block_progress_or_other_slots ... ok

test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests\diff_contract.rs (target\debug\deps\diff_contract-c94315d74be0d5c4.exe)

running 9 tests
test duplicate_ties_and_moves_have_deterministic_raw_line_policy ... ok
test rejected_selection_or_changed_base_does_not_touch_history ... ok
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

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.50s

     Running tests\edit_contract.rs (target\debug\deps\edit_contract-e7eb1523deab5497.exe)

running 16 tests
test deleting_a_cell_prefix_keeps_its_row_id ... ok
test identical_rows_move_by_id_and_noop_moves_preserve_revision ... ok
test established_rows_before_an_open_quote_can_still_be_reordered ... ok
test raw_deletion_across_a_whole_row_and_next_prefix_keeps_the_survivor_id ... ok
test broken_rows_and_unknown_headers_accept_raw_repairs_without_guessing_columns ... ok
test cells_replace_only_the_target_and_read_back_exact_values ... ok
test params_add_csv_quotes_only_when_required ... ok
test semantic_noops_preserve_redundant_quotes ... ok
test row_forms_reject_unknown_destination_and_invalid_notation_atomically ... ok
test raw_split_merge_replace_and_whole_line_delete_have_defined_identity ... ok
test shared_history_atomic_batches_revision_content_and_noops ... ok
test comment_like_tc_values_remain_cells_for_set_and_insert ... ok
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
test arbitrary_raw_edits_are_local_keep_untouched_ids_and_reparse ... ok
test generated_form_edits_are_local_and_read_back ... ok
test random_mixed_edit_sequences_restore_every_snapshot_and_redo ... ok

test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 16.95s

     Running tests\lookup_contract.rs (target\debug\deps\lookup_contract-a5ab7a55ba2d5fc7.exe)

running 7 tests
test all_duplicate_candidates_even_separated_and_different_other_cells ... ok
test ascii_only_names_and_literal_aliases_without_normalization ... ok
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

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.36s

     Running tests\read_contract.rs (target\debug\deps\read_contract-fc2016313fd1156c.exe)

running 32 tests
test absent_header_does_not_consume_the_first_data_row ... ok
test broken_rows_are_retained_without_invented_slot_membership ... ok
test case_only_query_mismatch_is_not_absence_and_carries_a_source_diagnostic ... ok
test all_six_input_states_remain_distinct ... ok
test comments_and_empty_document_are_preserved_without_data ... ok
test conflicting_time_columns_are_an_error_and_wait_time_is_not_a_column ... ok
test document_02_section_1_structure_and_values ... ok
test duplicate_keys_do_not_choose_a_value ... ok
test case_variant_keys_are_unresolved_in_input_and_all_related_queries ... ok
test document_02_section_3_context_structure ... ok
test exact_bom_crlf_and_comment_positions ... ok
test ids_are_unique_for_identical_and_broken_rows_and_not_serialized ... ok
test identity_notations_with_undefined_meaning_are_unresolved ... ok
test invalid_pairs_leave_valid_neighbors_and_source_locations ... ok
test invalid_utf8_is_typed_and_no_replacement_character_is_inserted ... ok
test mixed_endings_no_bom_and_no_final_newline ... ok
test multiline_review_reproduction_does_not_assert_errors_comments_or_blanks ... ok
test every_shared_fixture_roundtrips ... ok
test non_line_initial_hashes_and_fully_quoted_records_are_readable ... ok
test nonadjacent_slots_and_test_cases_keep_first_occurrence_order ... ok
test fixtures_reject_private_looking_values ... ok
test noncanonical_headers_are_diagnosed_without_positional_guessing ... ok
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
test inspect_tests::silence_remains_pending_until_close_or_caller_abandonment_without_retry ... ok
test inspect_tests::initialization_failures_remain_unavailable_with_original_mcp_reason ... ok
test inspect_tests::call_failures_preserve_original_mcp_results_and_never_resend ... ok
test job_tests::shared_session_prepares_once_interleaves_features_and_drives_ping ... ok
test job_tests::abandoning_pending_job_calls_sends_no_cancellation_or_retry ... ok
test summary_tests::inspect_shape_error_keeps_stdin_open_after_prepare ... ok
test summary_tests::inspect_unknown_required_keeps_stdin_open_after_prepare ... ok
test summary_tests::inspect_missing_argument_keeps_stdin_open_after_prepare ... ok
test summary_tests::summary_requires_terminal_and_sends_exactly_one_opaque_id_request ... ok
test job_tests::unavailable_features_do_not_close_other_features_or_an_empty_session ... ok
test job_tests::lost_get_and_cancel_responses_are_not_job_completion_or_retries ... ok
test job_tests::saved_ids_reconnect_to_same_workspace_without_restart ... ok
test job_tests::start_preflight_and_reserved_devices_send_nothing ... ok
test summary_tests::summary_schema_defects_disable_only_summary_and_preserve_all_other_calls ... ok
test inspect_tests::tool_checks_preserve_list_and_distinguish_rpc_from_domain_duplicates ... ok
test job_tests::start_failure_records_are_complete_and_never_retried ... ok
test summary_tests::summary_failures_keep_response_evidence_and_never_retry ... ok
test job_tests::feature_schemas_reject_independently_and_keep_original_list ... ok

test result: ok. 22 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.96s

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
test mixed_errors_keep_order_spelling_raw_and_limited_scope ... ok
test empty_errors_and_three_truncation_states_never_claim_pass ... ok
test two_valid_text_envelopes_and_inspect_shape_kinds_are_explicit ... ok
test duplicate_read_objects_fail_and_opaque_interiors_remain_raw ... ok
test failure_classes_are_distinct_and_tool_failure_retains_envelope_detail ... ok
test bad_element_rejects_whole_list_with_index_and_original_element ... ok
test strict_carrier_envelope_and_known_field_types ... ok
test arbitrary_small_tool_results_are_total_and_deterministic ... ok

test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.20s

     Running tests\job_decode.rs (target\debug\deps\job_decode-bec5289723bba9c0.exe)

running 7 tests
test job_fixture_bytes_are_utf8_lf_without_bom ... ok
test location_spelling_is_exact_and_record_sequence_never_becomes_position ... ok
test query_rejection_tool_failure_and_cancel_acceptance_remain_distinct ... ok
test states_progress_and_exit_code_are_independent_observations ... ok
test three_start_outcomes_preserve_opaque_identifiers_status_and_errors ... ok
test carrier_envelope_duplicates_and_all_known_types_are_strict ... ok
test arbitrary_small_job_results_are_total_deterministic_and_unverified ... ok

test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.44s

     Running tests\properties.rs (target\debug\deps\properties-b42b997841c441d8.exe)

running 2 tests
test arbitrary_small_outputs_are_total_and_deterministic ... ok
test every_fixture_prefix_and_single_byte_corruption_is_total_and_deterministic ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.08s

     Running tests\queries.rs (target\debug\deps\queries-44632ba62c19a8bf.exe)

running 14 tests
test absent_path_and_rpc_failures_never_become_query_success ... ok
test execution_failures_attach_supplied_observations_without_inventing_values ... ok
test command_id_mapping_is_explicit_and_taints_card_evidence ... ok
test five_requests_preserve_argv_paths_environment_and_cooperative_lifetime ... ok
test catalog_rejects_whole_list_with_element_location_and_excerpt ... ok
test cards_keep_body_sources_and_opaque_continuations_separate ... ok
test opaque_metadata_and_surrogate_marker_are_preserved_without_inference ... ok
test catalog_snapshot_retains_order_missing_empty_and_all_value_evidence ... ok
test search_keeps_order_duplicates_snippets_and_unknown_completeness ... ok
test invalid_bytes_and_json_are_distinct_bounded_failures ... ok
test all_response_contract_lists_include_route_shape_and_unverified_status ... ok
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
test unknown_names_include_original_name_in_the_error ... ok
test unpaired_utf16_arguments_and_file_names_never_panic ... ok
test built_name_and_normal_copy_answer_all_five_queries ... ok
test positional_values_are_opaque_including_empty_unicode_and_spaces ... ok
test unsupported_commands_missing_flags_and_reordered_arguments_are_errors ... ok
test duplicate_scenarios_preserve_the_injected_bytes_and_unaffected_queries ... ok
test all_scenarios_are_deterministic_and_only_change_the_documented_queries ... ok

test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 14.73s

     Running tests\contract.rs (target\debug\deps\contract-faccf1eb7eb0e9a5.exe)

running 4 tests
test invalid_executables_are_rejected_before_launch_with_unavailable_diagnostics ... ok
test unknown_scenario_preserves_double_stderr_and_exit_64 ... ok
test normal_snapshot_exposes_unverified_values_absence_and_alias_collisions ... ok
test every_scenario_runs_all_five_queries_against_independent_contract_expectations ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 6.87s

     Running tests\inspect_contract.rs (target\debug\deps\inspect_contract-7a18c9207035403e.exe)

running 2 tests
test invalid_executables_are_rejected_before_any_mcp_process_launch ... ok
test every_mcp_scenario_obeys_the_independent_inspection_contract ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.72s

     Running tests\job.rs (target\debug\deps\job-3a3de102a66dae38.exe)

running 5 tests
test duplicate_oracle_counts_only_direct_members_in_the_same_object ... ok
test normal_lifecycle_has_strict_inputs_opaque_ids_and_terminal_summary ... ok
test normal_cancel_has_an_active_transition_and_does_not_reset_when_repeated ... ok
test reconnect_uses_a_fresh_fixed_sequence_without_shared_state_or_files ... ok
test each_job_injection_has_one_process_and_keeps_other_messages_normal ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.48s

     Running tests\mcp.rs (target\debug\deps\mcp-631a8bcdafdfc8c9.exe)

running 6 tests
test raw_member_checks_distinguish_nested_objects_and_array_elements ... ok
test notifications_and_unmatched_responses_are_diagnostic_without_replies ... ok
test normal_session_enforces_order_preserves_ids_and_reports_own_errors ... ok
test argv_shape_is_exact_while_workspace_is_opaque ... ok
test mcp_scenario_names_leave_all_five_cli_responses_normal ... ok
test each_injection_uses_one_process_with_its_own_ordered_session ... ok

test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.43s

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

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests\checks.rs (target\debug\deps\checks-562b1f3d53f3208c.exe)

running 10 tests
test document_02_same_slot_reference_is_uncheckable_not_missing_definition ... ok
test supplied_graph_conditions_preserve_candidate_certainty_and_source ... ok
test unknown_roles_block_graph_claims_and_remain_visible_without_any_links ... ok
test unknown_command_with_explicit_wait_time_keeps_classification_reason ... ok
test relation_order_keys_and_unplaced_reasons_are_forwarded_exactly ... ok
test unknown_command_without_wait_time_is_not_a_check_target ... ok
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
test shared_catalog_fixture_retains_all_five_supplied_states_and_exact_key_spelling ... ok
test direct_behavior_does_not_fill_classification_and_unknown_behavior_keeps_raw_text ... ok
test classification_combinations_keep_their_own_order_and_uncertainty ... ok
test conditional_rows_block_only_the_shared_window_without_summing_any_time ... ok
test existing_direct_wait_values_survive_and_maximum_is_not_a_studio_timeout_check ... ok
test maximum_value_and_key_failures_are_distinct_without_window_fallback ... ok

test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests\conditional_wait_properties.rs (target\debug\deps\conditional_wait_properties-5a63ab20ce261ce0.exe)

running 2 tests
test small_documents_with_all_wait_behaviors_are_total_deterministic_and_preserve_inputs ... ok
test generated_unclassified_conditional_rows_match_an_independent_upper_bound_oracle ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.07s

     Running tests\contract.rs (target\debug\deps\contract-b8d99e64a934fbd2.exe)

running 25 tests
test action_expect_zero_uses_five_even_if_expect_is_longer ... ok
test action_only_zero_has_no_additional_shared_wait ... ok
test classification_distinguishes_missing_catalog_missing_command_and_missing_kind ... ok
test catalog_lookup_controls_alias_and_ascii_case_without_normalization ... ok
test action_maximum_uses_the_winning_row_and_never_adds_windows ... ok
test expect_only_uses_the_longest_window_including_every_tie ... ok
test context_document_example_requires_supplied_classification ... ok
test empty_headerless_and_broken_inputs_remain_total_without_fabricating_cells ... ok
test maximum_representable_times_are_not_summed_or_narrowed ... ok
test equal_action_maxima_preserve_all_winning_rows ... ok
test legacy_timeout_blocks_all_windows_but_not_explicit_direct_wait ... ok
test input_identity_tracks_content_versions_and_unversioned_catalog_changes ... ok
test absent_wait_param_uses_csv_for_direct_wait_but_leaves_composition_unknown ... ok
test ambiguous_other_and_unreadable_classifications_have_distinct_reasons ... ok
test every_unreadable_window_or_classification_blocks_its_shared_window ... ok
test mixed_wait_compositions_remain_unknown_but_position_is_preserved ... ok
test numeric_execution_order_groups_nonadjacent_rows_in_file_order ... ok
test original_empty_dash_digits_and_unresolved_window_inputs_remain_distinct ... ok
test supplier_name_alias_and_kind_evidence_survives_derivation ... ok
test single_wait_cycle_is_independent_of_explicit_wait_magnitude_and_has_order_basis ... ok
test wait_examples_keep_direct_wait_and_shared_cycle_separate ... ok
test explicit_invalid_wait_never_falls_back_to_csv ... ok
test wait_name_prefix_never_overrides_supplied_nonwait_classification ... ok
test unknown_tc_and_unresolved_csv_regions_are_never_silently_dropped ... ok
test unknown_sequence_blocks_its_tc_but_keeps_other_tc_known ... ok

test result: ok. 25 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests\evidence.rs (target\debug\deps\evidence-7cb72c94a3e5f5d3.exe)

running 6 tests
test suggestive_names_params_and_metadata_never_supply_evidence ... ok
test nonadjacent_members_share_only_their_own_slot_window ... ok
test unknown_catalog_command_classification_and_kind_have_distinct_reasons ... ok
test document_03_example_has_three_distinct_shapes_and_missing_kind ... ok
test supplied_other_raw_text_and_non_expect_mismatch_are_not_discarded ... ok
test uncertain_observation_and_placement_block_only_dependent_shapes ... ok

test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests\impact.rs (target\debug\deps\impact-499db532a0c27185.exe)

running 12 tests
test doc02_wait_move_preserves_direct_wait_and_exposes_new_position ... ok
test expect_only_time_edit_recalculates_the_shared_maximum ... ok
test wait_move_inside_action_order_reports_positions_even_if_shared_cycle_is_unknown ... ok
test expect_reordering_keeps_consumption_notice_without_guessing_channel_keys ... ok
test expect_slot_move_reports_both_windows_and_unknown_reception_range ... ok
test action_reordering_exposes_before_and_after_action_sequence ... ok
test unrelated_editors_and_changed_catalog_content_never_produce_row_impacts ... ok
test duplication_reports_new_overlap_and_changed_context_source_with_evidence ... ok
test doc03_expect_time_does_not_extend_actions_and_action_edit_changes_winner ... ok
test unknown_facts_do_not_become_no_effect_even_when_unchanged ... ok
test description_edits_and_undo_report_no_change_when_semantics_are_known ... ok
test many_changed_rows_share_slot_facts_once_and_wait_unknowns_are_indirect ... ok

test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s

     Running tests\impact_scope.rs (target\debug\deps\impact_scope-bfd69590c4cf64a8.exe)

running 6 tests
test unordered_definition_groups_remain_visible_in_persistent_impacts ... ok
test many_wait_positions_share_the_original_slot_order_cause ... ok
test replacing_an_id_with_identical_source_still_limits_the_edit_scope ... ok
test unrelated_missing_command_does_not_poison_any_slot_local_edit ... ok
test same_slot_missing_command_blocks_local_edits_once_per_cause ... ok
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
test form_edit_preview_preserves_live_document_ids_and_undo_redo ... ok
test selected_diff_preview_preserves_live_document_ids_and_undo_redo ... ok
test raw_replacement_preview_preserves_live_document_ids_and_undo_redo ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests\properties.rs (target\debug\deps\properties-b781335e81b63078.exe)

running 2 tests
test arbitrary_small_documents_and_catalogs_are_total_deterministic_and_lossless_in_identity ... ok
test generated_known_slots_agree_with_document_rule_oracle ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s

     Running tests\relation_order.rs (target\debug\deps\relation_order-73a18cfa12f596cc.exe)

running 9 tests
test expect_reference_has_same_unresolved_order_on_either_side_of_definition ... ok
test expect_resource_roles_never_create_ordered_same_slot_pairs_or_orphans ... ok
test unknown_classification_cannot_supply_file_order_for_known_roles ... ok
test known_action_and_wait_order_survives_unordered_references ... ok
test same_slot_redefinition_prevents_selecting_an_earlier_slot_as_latest ... ok
test earlier_start_does_not_choose_first_of_multiple_unordered_stops ... ok
test multiple_unordered_definitions_propagate_until_a_later_definition ... ok
test ambiguous_resource_group_does_not_choose_a_last_start_or_skip_prior_stops ... ok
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
test exact_values_are_case_sensitive_without_coercion_and_family_is_ignored ... ok
test keys_never_fall_back_and_keep_ambiguity_and_notation_reasons ... ok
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
test windows::tests::failure_after_temporary_flush_cleans_up_and_preserves_original ... ok
test windows::tests::read_only_and_multiple_hard_links_leave_original_and_no_side_files ... ok
test windows::tests::exclusive_and_deny_delete_locks_fail_read_detect_and_save_without_side_files ... ok
test windows::tests::post_replace_mismatch_retains_original_backup_and_reports_cause_and_path ... ok
test windows::tests::junction_kind_change_is_a_conflict_without_touching_target ... ok
test windows::tests::occupied_temporary_and_backup_names_are_preserved ... ok
test windows::tests::listing_is_sorted_bounded_lossless_and_never_follows_junctions ... ok
test windows::tests::preserves_hidden_system_creation_time_and_named_stream ... ok
test windows::tests::changed_deleted_and_directory_conflicts_never_overwrite_and_confirmed_state_is_conditional ... ok
test windows::tests::changes_during_temporary_write_are_checked_again_before_replacement ... ok
test windows::tests::post_replace_unreadable_retains_backup_and_cleanup_failure_is_saved_with_warning ... ok
test windows::tests::lossless_open_and_save_fixtures_and_new_identity ... ok
test windows::tests::small_generated_bytes_and_names_are_deterministic_without_panics ... ok
test windows::tests::concurrent_peer_moves_work_during_each_operation_and_all_handles_close ... ok

test result: ok. 17 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.36s

     Running unittests src\lib.rs (target\debug\deps\hbs_rpc-7a880d0d40176947.exe)

running 17 tests
test mcp::tests::stdin_peer ... ok
test platform::implementation::tests::empty_job_finishes_without_any_completion_notification ... ok
test process::tests::capture_limit_is_explicit_and_drains_the_source ... ok
test framing::tests::bounded_frames_and_endings ... ok
test process::tests::read_and_wait_failures_keep_only_observed_values ... ok
test protocol::tests::pretty_payload_is_one_line_without_number_or_string_changes ... ok
test protocol::tests::opaque_rpc_values_keep_duplicate_keys_and_spelling ... ok
test protocol::tests::duplicate_survey_rpc_rows_and_decoded_keys_are_rejected ... ok
test queue::tests::counter_overflow_is_explicit_and_delta_can_be_exact_again ... ok
test queue::tests::all_loss_precedes_each_terminal_and_late_drain_never_reopens_stream ... ok
test queue::tests::loss_precedes_later_stderr_without_using_strict_event_slots ... ok
test queue::tests::receiver_drop_counts_unconsumed_payload_once_and_keeps_no_data ... ok
test protocol::tests::external_shapes_and_deep_values_never_panic ... ok
test platform::implementation::tests::partial_membership_and_real_query_errors_stay_distinct ... ok
test queue::tests::dropped_payload_storage_is_constant_for_a_sustained_burst ... ok
test platform::implementation::tests::changing_membership_is_neither_an_error_nor_completion ... ok
test mcp::tests::initialization_failure_and_abandonment_close_stdin_before_explicit_close ... ok

test result: ok. 17 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.30s

     Running tests\contract.rs (target\debug\deps\contract-4be3bff67f982fc1.exe)

running 1 test
test raw_message_is_the_lossless_extension_surface ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests\mcp.rs (target\debug\deps\mcp-ad28a643c36506ed.exe)

running 14 tests
test peer::entry ... ok
test dropping_pending_sends_no_cancel_and_dropping_initialization_cannot_restart ... ok
test duplicate_server_methods_are_faults_without_replies ... ok
test server_requests_and_unrecognized_messages_are_visible_and_connection_continues ... ok
test opaque_interiors_and_old_revision_extensions_are_preserved ... ok
test silence_is_pending_until_close_and_abnormal_exit_ends_all_requests ... ok
test tools_capability_empty_list_and_bad_arguments_are_explicit ... ok
test accepted_revisions_order_raw_fields_and_tools ... ok
test rpc_errors_and_no_response_never_become_tool_results ... ok
test pagination_has_cursor_page_tool_and_byte_bounds ... ok
test duplicate_survey_initialize_rows_fail_the_session ... ok
test duplicate_survey_list_and_call_rows_fail_whole_operations ... ok
test malformed_tool_envelopes_are_distinct_and_preserve_source ... ok
test failed_initialization_is_terminal_with_original_response ... ok

test result: ok. 14 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.43s

     Running tests\transport.rs (target\debug\deps\transport-66933f04ac453847.exe)

running 33 tests
test failed_runs_preserve_bounded_streams_and_actual_exit ... ok
test cooperative_close_drop_and_caller_unwind_never_force_termination ... ok
test duplicate_ids_do_not_complete_any_request_and_valid_replies_still_work ... ok
test inherited_environment_preserves_and_overrides ... ok
test captures_bytes_stderr_numeric_exit_and_true_empty_output ... ok
test rejects_launch_before_spawn_and_keeps_original_paths ... ok
test duplex_ids_precision_extensions_and_explicit_notification ... ok
test all_pending_finish_on_stdout_eof_before_process_exit ... ok
test malformed_input_is_visible_and_connection_continues ... ok
test cancelling_capture_future_obeys_the_launch_policy ... ok
test both_policies_isolate_a_windowless_console_with_inheritance_control ... ok
test owned_root_exit_reaps_stdout_holding_descendant_before_wait_and_ended ... ok
test oversized_line_and_unread_events_are_bounded_and_fatal ... ok
test owned_capture_reaps_stdout_holding_descendant_on_root_exit ... ok
test mixed_overflow_reports_stderr_before_the_terminal_fault ... ok
test argv_unicode_environment_and_hidden_console ... ok
test support::peer::entry ... ok
test rpc_stderr_is_separate_and_complete ... ok
test reordered_responses_unique_ids_and_last_reply_survive_exit ... ok
test requests_are_sent_once_and_dropping_wait_does_not_send_cancel ... ok
test pending_capacity_and_id_history_are_bounded ... ok
test support::bounded_tests::zero_selected_tests_fail_and_keep_the_failed_case_directory ... ok
test support::bounded_tests::output_burst_worker ... ok
test support::bounded_tests::transport_end_reason_survives_a_full_event_batch ... ok
test support::bounded_tests::transport_fault_worker ... ok
test owned_tree_explicit_drop_and_owner_process_exit_reap_descendants ... ok
test support::bounded_tests::closed_diagnostics_preserve_values_panics_and_fixture_drop ... ok
test stderr_overflow_preserves_rpc_and_reports_every_discarded_byte ... ok
test stdout_close_finishes_pending_without_killing_cooperative_child ... ok
test write_failure_ends_pending_without_retry ... ok
test support::bounded_tests::slow_supervisor_preserves_success_and_failure_after_output_burst ... ok
test stderr_is_drained_after_receiver_drop_and_terminal_event ... ok
test support::bounded_tests::occupied_case_names_survive_concurrent_supervised_cases ... ok

test result: ok. 33 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.02s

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
> cargo deny --manifest-path D:\hbstudio-wt\dev-b\Cargo.toml --metadata-path D:\hbstudio-wt\dev-b\target\gate-dependencies-3cac28dfc4fe46a6b4d50ff4c8763b93.json --workspace --all-features --locked --config D:\hbstudio-wt\dev-b\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 6 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

## 접점

접점 10의 공개 표면 변경 전:

```rust
pub enum Event {
    Message(Message),
    Stderr(Vec<u8>),
    Fault(Error),
    Ended(EndReason),
}
// StderrLoss 및 Connection::stderr_loss() 없음.
```

변경 후:

```rust
pub enum Event {
    Message(Message),
    Stderr(Vec<u8>),
    StderrDropped(StderrLoss),
    Fault(Error),
    Ended(EndReason),
}
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct StderrLoss {
    pub bytes: u64,
    pub overflowed: bool,
}
impl Connection {
    pub fn stderr_loss(&self) -> StderrLoss;
}
```

`Events`의 `Stream<Item=Event>` 계약은 같다. 누락 알림은 연결 오류/끝이 아닌 별도 사건이다. 알림 시점과 마지막 사건 이후의 조회 경계는 위 설계 결정 2~4와 문서에 적었다. 누적 조회는 새 이벤트를 소비하거나 연결 수명을 늘리지 않는다. MCP는 Message 이외를 McpEvent::Transport로, ACP는 Event::Transport로 이미 넘기므로 두 패키지 수정 없이 빌드·시험을 통과했다. 상위 계층의 표시/누적 조회 노출은 이번 범위 밖이다.

상대 트랙이 쓸 fixture: `crates/hbs_rpc/tests/transport.rs`의 `StderrPeer`와 위 세 통합시험, `tests/support/peer.rs`의 stderr 시나리오. 큐 순서/포화 경계의 작은 시험은 `src/queue.rs`에 있다.

접점 10 문서의 변경 문장 전후 원문(삭제 줄이 전, 추가 줄이 후):

```diff
diff --git a/docs/interfaces/hbs_rpc.md b/docs/interfaces/hbs_rpc.md
index b494698..a299095 100644
--- a/docs/interfaces/hbs_rpc.md
+++ b/docs/interfaces/hbs_rpc.md
@@ -1,6 +1,6 @@
 # 접점 10: 프로세스·줄 단위 JSON-RPC
 
-T014의 전송 접점에 T020의 MCP 클라이언트 제안을 더한다. `hbs_rpc`는 도메인을 모르는 IO 계층이다. 접점의 보장은 `architecture/interfaces.md` 4.10, 실행·수명 제약은 I6~I8과 WU-1~4·9, HB-1~2다. 아래 전송 표면은 그대로이며, MCP 초기화·도구 나열·호출은 별도 `mcp` 표면이 맡는다. ACP 초기화, 도메인 도구·응답 본문과 종료 코드의 의미는 포함하지 않는다.
+T014의 전송 접점에 T020의 MCP 클라이언트와 T057의 stderr 누락 계수를 더한다. `hbs_rpc`는 도메인을 모르는 IO 계층이다. 접점의 보장은 `architecture/interfaces.md` 4.10, 실행·수명 제약은 I6~I8과 WU-1~4·9, HB-1~2다. MCP 초기화·도구 나열·호출은 별도 `mcp` 표면이 맡는다. ACP 초기화, 도메인 도구·응답 본문과 종료 코드의 의미는 포함하지 않는다.
 
 ## 공개 표면
 
@@ -18,7 +18,9 @@ T014의 전송 접점에 T020의 MCP 클라이언트 제안을 더한다. `hbs_r
 | `notify(method, params)` | 명시적인 알림 하나. `Receipt` 또는 큐에 넣기 전 거절 |
 | `respond(&Id, Outcome)` | 상대가 보낸 요청의 id로 답한다. `Outcome::Result(&RawValue)` 또는 `Outcome::Error(&RawValue)`. 에러 객체의 의미는 해석하지 않는다 |
 | `Receipt` | `Future<Output = Result<(), Error>>`. 해당 쓰기의 완료 또는 실패. 성공은 상대 수신·실행 보장이 아니다 |
-| `Events` | 실행기에 독립적인 `Stream<Item = Event>`. `Message`, `Stderr(Vec<u8>)`, `Fault(Error)`. 보통 마지막은 `Ended(EndReason)`이나, 수신 큐 초과 때는 마지막 `Fault(QueueFull)` 뒤 스트림이 끝나며 `Ended`는 오지 않는다 |
+| `Events` | 실행기에 독립적인 `Stream<Item = Event>`. `Message`, `Stderr(Vec<u8>)`, `StderrDropped(StderrLoss)`, `Fault(Error)`. stderr 누락은 연결을 끝내지 않는다. 보통 마지막은 `Ended(EndReason)`이나, `Message`·`Fault`의 수신 큐 초과 때는 마지막 `Fault(QueueFull)` 뒤 스트림이 끝나며 `Ended`는 오지 않는다 |
+| `StderrLoss` | `bytes: u64`, `overflowed: bool`. `StderrDropped`에서는 직전 누락 알림 이후 버린 바이트 수다. 계수가 `u64` 범위를 넘으면 `bytes`는 `u64::MAX`인 하한이며 `overflowed = true`로 정확한 합계를 셀 수 없음을 알린다 |
+| `Connection::stderr_loss()` | 연결의 누적 `StderrLoss` 사본. `Events` 해제로 버린 미소비 stderr와 마지막 사건 뒤 비운 stderr도 포함한다. 사건의 delta와 합산하지 않는다. `wait` 완료와 `Events`의 완전 소비 또는 해제 뒤 최종값이 된다 |
 | `close_stdin()` | 이미 수락한 쓰기들을 마친 뒤 stdin을 닫는다. 취소 메시지를 만들지 않는다 |
 | `wait().await` | 자식 종료와 IO worker 완료 뒤 `Exit` 또는 `Error`. stdout 마지막 응답을 먼저 처리한다. stdin을 자동으로 닫는 메서드가 아니므로 정상 종료는 `close_stdin()` 뒤 기다린다 |
 | `terminate(&mut self).await` | `OwnedTree`만 Job 전체 종료와 정리를 기다린다. `Cooperative`는 `ForceForbidden`으로 거절하고 연결을 유지한다 |
@@ -34,6 +36,10 @@ T014의 전송 접점에 T020의 MCP 클라이언트 제안을 더한다. `hbs_r
 
 호출자는 `Events`를 응답 future와 함께 계속 소비해야 한다. 서버가 클라이언트에게 요청한 뒤 그 응답을 기다리는 동안, 클라이언트가 자기 요청의 응답만 기다리면 교착할 수 있다. `Events`와 `PendingResponse`는 프로세스 소유권을 갖지 않는다. `Connection`은 복제할 수 없다.
 
+stderr는 원문 바이트 조각으로만 전달하며 내용을 해석하지 않는다. 수신 큐에 payload가 15개 이상 있으면 새 stderr 조각을 저장하지 않고 바이트 수만 센다. 뒤따르는 `Message` 또는 `Fault` 하나를 위한 자리를 남기므로 stderr만으로 16칸을 모두 채우지 않는다. 버린 양은 `StderrDropped`로 알리며, 그 뒤 수락한 stderr 조각보다 먼저 전달한다. 알림을 보낼 공간을 기다리며 버린 바이트를 쌓아 두지 않는다. 누락이 없을 때 stderr의 바이트와 순서는 그대로다.
+
+`StderrDropped`는 연결 오류나 종료가 아니다. `Events`를 해제했거나 전송이 끝났어도 기존 stderr worker가 EOF 또는 실제 읽기 실패까지 파이프를 계속 비운다. 넘길 수 없는 바이트는 누적 계수에 더하며, 읽기 실패는 기존 `Read` 오류 규칙을 따른다. 새 스레드·타이머·재시도는 없고 `wait`의 기존 IO worker 회수에 포함된다. `Cooperative`의 강제 종료 금지는 그대로다.
+
 ### 사용하는 쪽의 순서
 
 - `hbs_hilbench`의 CLI 조회: 호출자가 확정한 exe/CWD/argv/환경 정책과 `Cooperative`를 `run`에 준다. 돌아온 stdout을 그 클라이언트의 엄격한 JSON 계약으로 해석하고, stderr와 종료 코드는 함께 판단한다. 빈 stdout과 비 UTF-8 바이트도 이 계층에서는 손대지 않는다(문서 04 §2 L33, §6 L86; HC-080·104·111·156).
@@ -104,7 +110,8 @@ Windows 외 OS를 컴파일 단계에서 막지 않는다. `Cooperative`는 표
 | LF 전에 EOF | `UnterminatedLine` | 같은 종료 규칙 |
 | stdout EOF | `StdoutClosed` | 미완료 요청 모두 `NoResponse`. 자식 종료와는 별개 |
 | 파이프 읽기/쓰기 실패 | `Read` / `Write` | 미완료 요청 모두 `NoResponse(Fault)`. 재전송 없음 |
-| 수신 큐 초과/Events 해제 후 사건 도착 | `QueueFull` | 미완료 요청 종료. 기존 큐 뒤 예약된 마지막 오류 사건 하나. 이후 수신 중단 |
+| `Message`·`Fault` 수신 큐 초과/Events 해제 후 해당 사건 도착 | `QueueFull` | 미완료 요청 종료. 기존 큐와 누락 알림 뒤 예약된 마지막 오류 사건 하나. stdout 수신은 중단하며 stderr는 계속 비우고 센다 |
+| 수신 payload가 15개 이상일 때 또는 Events 해제/종료 뒤 stderr 도착 | `StderrDropped` / 누적 `StderrLoss` | stderr 바이트를 버리고 센다. 이것만으로 연결을 끝내지 않는다. 사건 수신이 가능한 동안 누락 알림을 보내며, 해제 또는 마지막 사건 뒤의 누락도 `stderr_loss()`에 남는다 |
 | 송신 큐 초과, 대기/미소비 응답 한도 | `QueueFull` / `PendingLimit` | 새 메시지를 보내기 전에 거절. 기존 연결 유지 |
 | ID 범위 소진 | `IdExhausted` | 새 요청 거절. 기존 ID 재사용 없음 |
 | 종료된 연결에 송신 | `Closed` | 새 메시지 없음 |
@@ -117,7 +124,7 @@ Windows 외 OS를 컴파일 단계에서 막지 않는다. `Cooperative`는 표
 | 대상 | 한도와 이유 |
 |---|---|
 | 한 줄 | `MAX_LINE_BYTES = 256 KiB`, LF/CRLF 제외. 큰 구조화 응답을 수용하되 외부 줄 하나로 메모리가 계속 늘지 않게 한다. reader는 4 KiB씩 읽고 최대 한도+CR 한 바이트만 보관한다 |
-| 수신 사건 | `EVENT_CAPACITY = 16`. 페이로드 약 4 MiB에 파싱 메타데이터가 추가된다. 초과하면 명시적 오류로 종료하며 성공처럼 누락하지 않는다 |
+| 수신 사건 | `EVENT_CAPACITY = 16` payload. 페이로드 약 4 MiB에 파싱 메타데이터가 추가된다. `Message`·`Fault`는 16칸이 차면 명시적 `QueueFull`로 종료한다. stderr는 큐 길이가 15 미만일 때만 수락하여 뒤따르는 엄격한 사건 하나의 자리를 남긴다. 조각은 각각 최대 4096바이트다. 누락 알림과 마지막 사건은 payload 한도 밖이다. 누락 계수는 각 항목 앞의 고정 크기 값 최대 16개, 큐 뒤의 미통지 값 하나와 누적값 하나로 보관하며 버린 바이트는 보관하지 않는다 |
 | 송신 대기열 | 16개와 현재 쓰는 한 프레임. 초과 시 즉시 거절 |
 | 요청/미소비 응답 | `MAX_PENDING_REQUESTS = 32`. 응답이 도착했어도 future가 아직 소비되지 않았으면 한 자리를 차지한다. future를 먼저 버렸어도 응답/EOF 전에는 자리를 유지한다 |
 | CLI 캡처 | `MAX_CAPTURE_BYTES = 8 MiB`씩 stdout/stderr. 초과 시 버퍼 증가를 멈추고 계속 읽어 파이프를 비운 뒤 `CaptureLimit`을 반환한다. 잘린 값을 완전한 결과로 주지 않는다 |
@@ -167,9 +174,13 @@ Windows 외 OS를 컴파일 단계에서 막지 않는다. `Cooperative`는 표
 
 호출자는 응답이 반드시 온다거나 stdout이 JSON뿐이라고 가정하면 안 된다. stdin EOF가 자식 종료를 보장하지 않는다. 전송 오류·JSON-RPC 오류 응답·취소·도메인 실패를 같게 취급하지 않는다. 종료 코드나 result에 성공/PASS 뜻을 부여하지 않는다. 요청을 이 계층이 다시 보내 주지 않는다. 수신 사건을 소비하지 않고도 계속 요청을 쌓을 수 있다고 가정하지 않는다.
 
+stderr가 모두 전해진다고 가정하지 않는다. `StderrDropped`를 연결의 오류나 끝으로 취급하지 않는다. 아직 stderr 누락이 없다는 이유로 사건을 늦게 비워도 된다고 가정하지 않는다. `Message`와 `Fault`는 여전히 수신 큐가 넘치면 연결을 끝낸다. 누락 계수는 바이트 양만 나타내며 내용의 뜻이나 중요도를 알려 주지 않는다.
+
 OwnedTree의 종료 순회가 남은 구성원을 미리 정지시킨다고 가정하지 않는다. 계속 생성되는 트리의 종료 완료, Job 목록 순서, 중간 OS 오류 뒤 나머지 구성원에 종료 요청이 도달했다는 보장도 없다. 정리 오류 뒤에는 위 종료 정책에 따라 소유 핸들의 수명을 판단해야 한다.
 
-`Events`가 항상 `Ended`로 끝난다고 가정하지 않는다. 수신 큐 초과는 `Fault(QueueFull)` 뒤 `None`이며, 스트림 종료가 프로세스 종료 완료를 의미하지도 않는다. `Events`를 해제한 경우에는 이후 사건을 받을 수 없다. 프로세스와 IO 회수 결과는 별도로 `Connection::wait`에서 확인한다. `oversized_line_and_unread_events_are_bounded_and_fatal`은 큐 초과 뒤 `Ended` 없이 끝나며, 나중에 프로세스를 회수해도 스트림이 다시 열리지 않음을 확인한다.
+`Events`가 항상 `Ended`로 끝난다고 가정하지 않는다. `Message`·`Fault` 수신 큐 초과는 마지막 `Fault(QueueFull)` 뒤 `None`이며 `Ended`가 없다. 보통의 마지막 사건은 `Ended`다. 두 경우 모두 마지막 사건을 반환하는 순간까지 센 누락을 그 사건보다 먼저 모두 알린다. 이 경계는 마지막 사건 반환과 stderr 계수가 공유하는 같은 잠금 안에서 결정한다. 그 뒤에도 stderr를 비우지만 스트림은 다시 열리지 않으며, 이후 누락은 `Connection::stderr_loss()`로 조회한다. 스트림 종료가 프로세스 종료 완료를 의미하지도 않는다.
+
+`Events`를 해제한 경우에는 이후 사건을 받을 수 없다. 큐에 남은 미소비 stderr도 버린 양에 더하되 이미 센 누락을 다시 더하지 않는다. 프로세스와 IO 회수 결과는 별도로 `Connection::wait`에서 확인하고, `wait` 완료와 `Events`의 완전 소비 또는 해제 뒤 `stderr_loss()`를 읽으면 최종 누락량을 얻는다. 누적 계수의 `overflowed`는 한번 참이 되면 유지된다. `oversized_line_and_unread_events_are_bounded_and_fatal`은 메시지 큐 초과 뒤 `Ended` 없이 끝나며, 나중에 프로세스를 회수해도 스트림이 다시 열리지 않음을 확인한다.
 
 종료 구현의 OS 계약: [Job 알림의 비보장](https://learn.microsoft.com/en-us/windows/win32/api/winnt/ns-winnt-jobobject_associate_completion_port), [Job 구성원 목록](https://learn.microsoft.com/en-us/windows/win32/api/winnt/ns-winnt-jobobject_basic_process_id_list), [핸들의 Job 소속 확인](https://learn.microsoft.com/en-us/windows/win32/api/jobapi/nf-jobapi-isprocessinjob), [프로세스 종료와 핸들 대기](https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-terminateprocess).
 
@@ -270,7 +281,7 @@ T026의 `InvalidKind::DuplicateKey { key }`는 `InvalidResult`에 더한 구분
 
 시험: `duplicate_survey_rpc_rows_and_decoded_keys_are_rejected`, `duplicate_survey_initialize_rows_fail_the_session`, `duplicate_survey_list_and_call_rows_fail_whole_operations`. 실제 연결의 짝짓기와 답 없음은 `duplicate_ids_do_not_complete_any_request_and_valid_replies_still_work`, `duplicate_server_methods_are_faults_without_replies`. 내부 원문·구개정 확장은 `opaque_rpc_values_keep_duplicate_keys_and_spelling`, `opaque_interiors_and_old_revision_extensions_are_preserved`. stdin 자동 닫기는 `initialization_failure_and_abandonment_close_stdin_before_explicit_close`가 명시적 close 전에 실제 EOF와 종료를 확인한다.
 
-JSON 아닌 줄·미지 알림·목록 변경/로그 알림은 기존 사건을 그대로 넘기고 연결을 계속한다. 목록 변경 알림에 따른 자동 나열은 없다. 서버 `ping`은 `{}` 결과 한 번, 나머지 요청은 `-32601` 오류 한 번으로 답하고 둘 다 원문과 쓰기 결과를 사건으로 올린다. null/비정수 요청 ID와 배열 params는 MCP 형식 위반 사건으로 올리며 답하지 않는다. 종료·초기화 실패 후 요청은 `RequestAfterClose`로 넘기고 답하지 않는다. 수신 큐 초과·줄 길이 초과·EOF의 종료 규칙은 T014와 같다. 사건 스트림 완료와 프로세스 회수 완료는 서로 다르다.
+JSON 아닌 줄·미지 알림·목록 변경/로그 알림은 기존 사건을 그대로 넘기고 연결을 계속한다. 목록 변경 알림에 따른 자동 나열은 없다. 서버 `ping`은 `{}` 결과 한 번, 나머지 요청은 `-32601` 오류 한 번으로 답하고 둘 다 원문과 쓰기 결과를 사건으로 올린다. null/비정수 요청 ID와 배열 params는 MCP 형식 위반 사건으로 올리며 답하지 않는다. 종료·초기화 실패 후 요청은 `RequestAfterClose`로 넘기고 답하지 않는다. `Message`·`Fault`의 수신 큐 초과·줄 길이 초과·EOF의 종료 규칙은 T014와 같다. T057의 `StderrDropped`도 `Transport`로 넘긴다. 사건 스트림 완료와 프로세스 회수 완료는 서로 다르다.
 
 페이지 cursor는 해석하거나 변형하지 않는다([pagination](https://modelcontextprotocol.io/specification/2025-11-25/server/utilities/pagination)). 한번 얻은 cursor가 다시 나타나면 다음 요청 전에 `RepeatedCursor`. nextCursor가 없을 때만 목록 완료다. 빈 목록은 유효하다. 끝나지 않는 새 cursor 열은 64번째 페이지가 다음 cursor를 내는 순간 `Pages` 오류다. 별도로 응답 누적 4 MiB 또는 도구 4096개 초과는 `Bytes`/`Tools` 오류다. 이 값은 서버 보장이 아닌 코드 상수이며 빈 페이지 무한 순회와 payload·도구 메타데이터 누적을 각각 제한한다. Message의 전체 원문·필드 조각 및 도구 조각을 함께 보관하므로 정상 목록의 payload 사본은 약 12 MiB 이내이고 파싱 메타데이터·cursor 및 현재 프레임이 더해진다. 호출자가 반환값을 계속 보관하는 메모리는 호출자 책임이다.
```

매니저가 고칠 `docs/architecture/interfaces.md` 4.10의 제안 문장:

> 수신 큐의 한도는 16개다. stderr는 큐 길이가 15 미만일 때만 저장하며, 넘길 수 없는 바이트는 버리고 그 양을 알린다. 누락 알림은 뒤이어 전달하는 stderr 조각과 마지막 사건보다 먼저 온다. 메시지와 오류 사건은 여전히 큐가 넘치면 연결을 끝낸다. stderr는 사건 스트림 해제나 전송 종료 후에도 EOF 또는 읽기 실패까지 비우며, 스트림으로 알릴 수 없는 누락도 연결의 누적값으로 조회할 수 있다. 계수 범위를 넘으면 정확한 값이 아닌 하한임을 구분한다.

기존 "호출자가 가정하면 안 되는 것" 줄에 추가할 문장:

> stderr가 모두 전해진다. stderr 누락 알림이 연결 오류나 종료다. stderr 누락이 없으면 사건을 늦게 소비해도 된다.

## 지시서와 다른 점, 남은 것

- 수정 범위 이탈 없음. 새 누적 조회 표면과 stderr 입장 15칸의 이유는 위에 설명했다.
- `interfaces.md` 4.10은 지시대로 직접 수정하지 않았다. 매니저의 문서 반영이 남는다.
- 실제 stderr 내용/양/닫힌 파이프에 대한 hilbench 또는 AI 어댑터 동작을 추정하지 않았다. 소비 측 UI 표시도 이번 범위 밖이다.
- 첫 gate의 기존 ping 사건 시험 실패는 별도 후속 검토가 필요하다. 시험을 통과시키려고 응답·사건의 제품 계약을 바꾸거나 범위 밖 시험 파일을 수정하지 않았다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

없음. Cargo.toml/Cargo.lock, 보호 경로 중 허용되지 않은 파일, T056 시험 감독 파일은 변경하지 않았다. 외부 코드를 가져오지 않았다.

## "연동 미검증"으로 둔 가정

새 hilbench 가정 없음. 기존 실제 MCP/ACP 연동 미검증 경계는 유지한다. 이번 증거는 Studio 전송과 자체 가짜 상대 사이의 계약 시험이다.

## 매니저에게 요청

병합 때 위 `interfaces.md` 4.10 제안 문장을 접점 목록에 반영해 주세요. 별도로 위 기존 ping 시험의 사건 수집 순서 가정을 검토해 주세요(대상은 `crates/hbs_hilbench/src/job_tests.rs:112`와 `inspect_tests.rs:120~138`). T057 범위 안에서의 추가 접점/의존성/범위 변경 요청은 없습니다.

## 사용자 지시

> [dev-b] T057 r1: D:\hbstudio-wt\coord\tasks\T057-rpc-stderr-overflow\brief.md를 읽고 수행
