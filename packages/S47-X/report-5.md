# S47-X 5단계 보고
- rev: 15 | package: S47-X | status: done
- branch: pkg/S47-X | commit: c388fe3a40abaafa56f25212c4f20999ab0aef0c | gate: PASS

## 변경 요약

### 수정 회차(판정 80절)

검토 기준 `33a9282b`부터 판정 80절의 여섯 검토 렌즈를 반영했다. 각 수정 커밋과 핵심 gate 결과는 report.md의 진행 표에 있다. ACC-5.5의 묶음 D와 5단계 제어 추가분은 이 수정 커밋의 32·33절과 손 기준으로 동결했다.

| 지적 | 고친 동작과 시험이 잡는 변이 |
|---|---|
| A-F3 | 콜백 신원이 다른 보드일 때 팩에 거부를 보내고 부모 명령과 실행을 끝 안전으로 보낸다. `a_callback_identity_mismatch_refuses_the_pack_and_only_end_safety_reaches_the_board`는 뒤이은 콜백·작성 줄의 장비 바이트, 신원 결함과 채널의 끝 상태를 검사한다. |
| E-F1, A-F4 | 아래 표의 각 칸이 실제 주입 위치와 결함을 연결한다. |
| E-F2 | 부모가 끝난 뒤의 콜백, 자식·어댑터 종료, 제어 EOF, 응답 유실과 기록 실패를 넣는다. 아래 첫 행의 시험은 읽기가 두 번 나가거나 부모가 성공으로 접히면 실패한다. |
| E-F3 | 수동 조작의 위치별 기록과 통전 의도 쓰기 실패, 장비·어댑터 거부와 교환 결함을 확인한다. 의도 쓰기 실패 뒤 지령을 보내거나 유실을 완료로 접으면 실패한다. |
| E-F4, A-F5 | 실패 정지에서 재개해도 실패한 범위의 나머지가 실행되지 않는다. `resuming_a_failed_check_preserves_the_failed_scope_and_skips_its_remaining_body`와 아래 디버그 행들이 확인한다. |
| E-F5 | `refused_lost_cancelled_and_disconnected_rsp_exchanges_preserve_their_outcome_and_bytes`는 오류 답·무응답·늦은 정지·끊긴 상대에서 바이트와 결과를 확인한다. |
| E-F6, B-F5 | `dll_admission_fails_before_any_target_operation`과 `selected_dll_errors_preserve_the_status_and_no_operation_is_retried`가 다른 해시·적재 실패·반환 오류 뒤의 호출을 잡는다. 막힌 읽기에서 정지를 확인한 것으로 쓰는 경우는 아래 DLL 행이 잡는다. |
| E-F10 | 무장 중 보호·워치독 열 위치의 요청을 실제 동사와 인자로 세고 루프백 바이트 전체와 대조한다. 새 rpc id의 같은 지령도 재전송으로 잡는다. |
| A-F1 | `pending_manual_read_refuses_four_resume_operations_without_closing_the_debug_session`은 진행 중인 수동 읽기와 벤치 세션을 보존하는지 확인한다. |
| A-F2 | `only_the_bound_role_and_declared_effect_can_make_a_checked_call`는 가드가 거부한 start의 기록·역할·인자·소요 시각 부재와 장비 호출 0건을 확인한다. |
| B-F1, B-F2 | `debugger_state_vector_checks_both_readings_and_closes_rsp`와 `running_state_retains_its_command_origin_across_console_output_until_a_real_stop`은 이미 멈춘 대상의 재정지, 콘솔 출력으로 실행 상태를 바꾸는 변이를 잡는다. |
| B-F3 | `the_two_file_python_template_binds_only_the_approved_interpreter_and_reports_a_failed_vector`에서 템플릿이 쓰는 표준 모듈과 import를 대조한다. 실제 Python 실행은 소유자 확인 항목이다. |
| B-F4 | `target_write_guards_refuse_the_crossing_span_and_pc_before_any_rsp_write`와 시험 DLL 일지가 영역을 건너는 쓰기·PC 대입이 실제 장비 호출을 만드는지 확인한다. |
| B-F6 | `slcan_wire_cases_bind_actual_ids_lengths_and_octets_and_refuse_each_bad_frame`는 확장 프레임을 선택 멤버 없는 수신자에서도 기존 frame·log에 대응시키는지 확인한다. |
| C-F6 | `uncredited_monitor_batches_leave_a_gap_while_the_bench_finishes_and_accepts_control`은 느린 소비자에서 읽기 32건, 세션 유지, 순번 공백·버린 수를 대조한다. |

| A-F6, A-F8, C-F1, C-F3 | 디버그와 수동 호출의 거부는 닫힌 원인 코드와 선택한 원문으로 보낸다. 장비 발언만 콘솔에 남긴다. `a_lost_answer_cannot_be_read_as_a_device_rejection_or_a_not_sent`와 실제 제어 거부 대조에서 응답 유실을 장비 거부로 바꾸거나 detail에 표시 문장을 실으면 실패한다. |
| A-F7 | `pending_pause_allows_the_current_command_to_complete_its_checked_callback`는 F6가 이미 시작한 명령의 마지막 콜백을 거부하는 변이를 잡는다. 일시 정지는 다음 명령 경계에서 처리한다. |
| C-F2, F-F7 | `resident_pack_inspection_matches_all_reviewed_member_bytes_before_granting_anything`는 실제 검사 응답 전체를 손 기준과 대조한다. 실행 인자 경계, 파일별 해시, 능력별 수준, 해시 밖 항목, 선택한 인터프리터가 보이는지 확인한다. `project_development_admission_crosses_resident_control_and_never_applies_a_stale_pin`은 경로·내용·판을 바꾼 허용과 해제를 구분한다. |
| C-F4, C-F5, C-F7 | `every_request_result_and_error_matches_the_hand_written_body_bytes`와 실제 명령 자식의 대화록을 대조했다. 부모 id, 남은 기한, 거부 철자, 실제 원천, 선택 필드의 누락·추가와 값의 순서를 검사한다. `explicit_manual_session_pins_the_same_device_type_channel_and_limits_for_inspection_and_open`은 양끝 한계와 선택 안전 위치를 각각 확인한다. |
| C-F8, C-F9, C-F10 | 29절의 기존 벤치 거부와 저장소 경합 철자를 고쳤다. `only_the_listed_control_fields_change_and_all_other_bytes_stay`가 가림 범위를 고정한다. `debug_observations_require_the_started_debug_run_target_and_a_strictly_newer_token`과 `monitor_requires_a_bench_handshake_and_positive_session_and_sequence`는 잘못된 대상·세대·토큰을 현재 관찰로 받는 변이를 잡는다. |
| C-F11, D-F14 | 아래 시험표에서 코덱 왕복, 표본 배열, 문구 함수가 직접 잡는 변이를 명시했다. 호스트 허용, 화면 타이머, 띠 연결은 각 실행 경로의 별도 시험이 검증한다. |
| D-F1, D-F2, D-F5 | 걸 수 없음·정리·위치 잃음·확인 대기·실행 위치를 구분한다. `a_missing_sample_breaks_a_strip_and_every_gutter_state_has_a_distinct_shape`는 여섯 모양을 대조한다. `breakpoint_step_into_a_group_then_stop_writes_the_actual_final_frame`는 가져온 그룹의 중단, 실행 중 F9 교체 확인의 새 토큰, 실제 파일·줄, 실행 위치 제거를 검사한다. |
| D-F3, D-F4, 4단계 D-F14 | `paused_toolbar_uses_the_halt_frame_token_and_clock_instead_of_older_progress`는 벤치 전원 경고와 시간 경과를 검사한다. 기한이 지나도 엔진 관찰을 받을 때까지 대기 문구를 유지한다. 시뮬레이션에는 벤치 전원 경고를 붙이지 않는다. |
| D-F6, D-F15 | 셸의 여섯 키와 결과 패널의 기록 걷기를 ux 7.1절과 맞췄다. `focused_live_keys_send_the_declared_operation_and_observation_token`과 가져온 그룹의 실제 F9 시험이 잘못된 키 배정, 명령 이중 전송, 낡은 토큰을 잡는다. |
| D-F7, D-F8, 4단계 D-F6, 4단계 D-F16 | 중단점·팩·수동 폼·기록·환영 화면에 원인과 값을 표시하고 모니터·결과·벤치가 수동 결과 낱말을 공유한다. `each_approval_fact_uses_its_own_status_axis_and_unknown_values_keep_the_raw_word`가 미지 값의 원문을 잃거나 근거의 출처를 다른 축으로 표시하는 변이를 잡는다. |
| D-F9 | `each_reading_uses_its_bound_device_and_its_own_capability`는 같은 타입의 두 역할과 서로 다른 base·watchdog 검증 수준을 사용한다. 다른 장비나 다른 능력의 근거를 표시하면 실패한다. |
| D-F10, D-F13 | 실행 설정의 디버그 선택을 시작과 마지막 실행 다시에 쓴다. 준비에 필요한 문서·분석이 사라지면 실패 원인을 알린다. `saved_current_input_opens_one_session_and_reuses_the_selection`으로 저장된 선택을 검사했다. |
| D-F11, D-F17 | `pack_modal_cancel_escape_and_stale_approval_send_only_the_current_confirmed_grant`는 실제 조립에서 취소·Escape·낡은 판 뒤 전송 0회, 승인한 폴더·핀·프로젝트의 허용 1회를 일지로 확인한다. 팩 단추와 모니터 폼의 사용 가능 여부와 이유는 입력·관찰이 바뀔 때 준비한다. |
| D-F12, D-F16, D-F18 | 수동 조작을 실행 중에 청하면 그 상태가 사유다. 실제 그룹 실행이 진행 중일 때 현재 기록의 삭제를 청해 모델의 거부를 확인했다. DEB-5에서 아직 화면에 없는 세 항목을 아래에 명시했다. |
| F-F1, F-F2 | `removal_requires_the_current_history_confirmation_and_keeps_the_neighbor`와 `resumed_partial_cleanup_accepts_only_a_subset_of_the_original_file_identities`는 옮긴 뒤 실패한 선택을 다시 확인해 마치는 경로와 이웃 보존을 검사한다. `a_linked_attachment_directory_is_refused_at_selection`, `a_different_run_or_start_in_the_header_preserves_every_selected_byte`는 정체·재분석 지점·소유권 거부에서 기존 바이트를 검사한다. |
| F-F3, F-F4 | `install_rejects_count_and_size_before_reading_the_member_bodies`는 수·길이 한도 오류가 본문 처리보다 먼저인지 확인한다. `empty_quarantine_directory_denies_delete_access_until_the_move_finishes`와 `empty_pack_id_directory_denies_delete_access_until_publication`은 빈 목적지 부모에 DELETE 접근을 실제로 청해 열기 공유 위반과 핸들 해제 후의 성공을 구분한다. |
| F-F5, F-F6 | 명시 삭제와 기록기의 쓰기 보장을 계약에 구분했다. `empty_or_unterminated_record_heads_refuse_removal_with_the_actual_cause`는 빈 머리와 LF 없는 머리에서 보존된 원인을 검사한다. 이력의 크기·삭제 실패도 그 원인을 표시한다. `repeated_digests_read_once_but_keep_their_header_positions_and_error_paths`는 UTF-8 오류 위치·길이와 바뀐 입력의 기대·실제 해시를 확인한다. |
| F-F8 | `a_hand_bus_open_pins_every_member_omits_the_empty_array_and_rejects_duplicate_units`는 독립 JSON에서 읽은 전체 의도와 쓴 JSON을 대조한다. 빈 배열의 생략, 중복 주소·unit, 잘못된 핀을 검사한다. |
| B-F7, B-F8 | RSP RLE의 UnsupportedRunLength 한계와 다음 질의 거부를 계약에 적었다. `a_stop_extension_requires_agreement_for_that_exact_kind`는 지원 없음과 다른 종류의 정지를 구분한다. 능력 협상과 실제 정지 이유·PC는 네이티브 상대의 전체 송신 일지로 검사한다. |
| B-F9, B-F10 | `a_big_endian_elf64_object_uses_its_own_section_widths_and_info_offset`와 네이티브 심벌 시험 둘이 ELF64 빅 엔디언, 기계·엔디언 불일치, 2바이트 var 읽기와 양쪽 halted PC를 확인한다. `native_symbols_and_halted_pc_use_the_selected_elf_layout_and_negotiated_stop`은 RSP의 전송 바이트를, `native_symbols_and_halted_pc_use_the_selected_elf_and_named_register`는 대역 DLL 호출 인자를 본다. TRACE32 대역에 NODE·PORT의 실제 키·값을 기록해 뒤바뀐 설정을 검출한다. |
| B-F11, B-F12, B-F13 | `disconnect_records_the_interrupt_even_if_the_final_detach_is_never_sent`가 실행 중 detach의 인터럽트 뒤 응답 유실과 D 미전송을 검사한다. `an_ack_without_the_write_result_never_replays_memory_register_or_breakpoint`는 M·P·Z마다 ACK 뒤 무응답을 넣고 전체 송신 바이트와 끝 상태를 확인한다. flash·symbols의 지원 조건과 아래 시험표를 바로잡았다. |
| E-F7, E-F8 | testkit 계약의 루프백·대역·fragment 설명을 고쳤다. `only_a_declared_and_reached_exchange_releases_its_exact_reply`는 틀린 누적 경계·인덱스와 연결 전 해제를 거부한다. `line_scripts_check_complete_commands_bound_length_and_journal_asides`는 aside, 틀린 줄, 64 KiB 한도를 검사한다. `fragment_requires_one_nonempty_final_reply_and_excludes_late`가 서로 모순된 지시를, `finishing_with_input_open_observes_spontaneous_exit_and_times_out_an_eof_reader`가 입력의 조기 닫기를 잡는다. |
| E-F9 | `debugger_state_vector_checks_both_readings_and_closes_the_twin`은 실제 halt 계획을 저장하고 정상 닫기 뒤 EOF에서 stderr 전체를 대조한다. 닫은 장비를 다시 정지하면 실패한다. |
| E-F11 | `another_endpoints_readback_cannot_authorize_the_next_run_on_the_same_bench`는 같은 채널 번호의 두 끝점에서 별도로 되읽고, 같은 벤치로 돌아온 뒤에 다음 실행 권한을 검사한다. `a_close_from_previous_wiring_cannot_confirm_the_same_channel_on_its_replacement`는 이전 배선의 늦은 닫기 확인이 새 배선의 채널을 확인으로 바꾸는 변이를 잡는다. |

#### 관문 표의 5단계 행과 주입한 결함

| 위치 | 거부 | 무응답·기한 | 늦은 응답 | 어댑터·자식 종료 | 제어 EOF·심장박동 | 기록 실패 | 한계 위반 |
|---|---|---|---|---|---|---|---|
| 코드 명령 콜백과 부모 수명 (`host.invoke/wait/record`) | `a_refused_callback_read_returns_the_adapter_reason_without_replaying` | `callback_device_deadline_returns_unknown_once` · `waits_use_the_engine_clock_and_notes_cannot_create_measurement_evidence` | `a_callback_after_the_parent_result_cannot_issue_a_second_read` | `pack_exit_while_the_callback_is_on_the_device_safes_the_recorded_run` · `adapter_exit_during_a_callback_reports_unknown_and_leaves_the_channel_unconfirmed` | `control_eof_with_a_pending_callback_runs_the_saved_plan` | `an_unwritable_host_record_refuses_the_annotation_before_pack_success` | `a_callback_identity_mismatch_refuses_the_pack_and_only_end_safety_reaches_the_board` · `only_the_bound_role_and_declared_effect_can_make_a_checked_call` |
| 유휴·무장 전 수동 읽기와 변경 | `manual_reads_at_disarmed_armed_and_held_positions_preserve_each_delivery_outcome` | `manual_reads_at_disarmed_armed_and_held_positions_preserve_each_delivery_outcome` | `manual_reads_at_disarmed_armed_and_held_positions_preserve_each_delivery_outcome` | `manual_reads_at_disarmed_armed_and_held_positions_preserve_each_delivery_outcome` | `manual_reads_at_disarmed_armed_and_held_positions_preserve_each_delivery_outcome` | `idle_manual_record_and_energize_store_failures_refuse_the_operation_and_safe_the_board` | `manual_reads_at_disarmed_armed_and_held_positions_preserve_each_delivery_outcome` |
| 무장 뒤 유휴 수동 읽기와 변경 | `manual_reads_at_disarmed_armed_and_held_positions_preserve_each_delivery_outcome` | `manual_reads_at_disarmed_armed_and_held_positions_preserve_each_delivery_outcome` | `manual_reads_at_disarmed_armed_and_held_positions_preserve_each_delivery_outcome` | `manual_reads_at_disarmed_armed_and_held_positions_preserve_each_delivery_outcome` | `manual_reads_at_disarmed_armed_and_held_positions_preserve_each_delivery_outcome` | `idle_manual_record_and_energize_store_failures_refuse_the_operation_and_safe_the_board` | `manual_reads_at_disarmed_armed_and_held_positions_preserve_each_delivery_outcome` |
| 벤치 중단점에서 수동 읽기와 변경 | `manual_reads_at_disarmed_armed_and_held_positions_preserve_each_delivery_outcome` | `manual_reads_at_disarmed_armed_and_held_positions_preserve_each_delivery_outcome` | `manual_reads_at_disarmed_armed_and_held_positions_preserve_each_delivery_outcome` | `manual_reads_at_disarmed_armed_and_held_positions_preserve_each_delivery_outcome` | `manual_reads_at_disarmed_armed_and_held_positions_preserve_each_delivery_outcome` | `paused_manual_requested_record_failure_prevents_the_start_byte_and_runs_end_safety` | `manual_reads_at_disarmed_armed_and_held_positions_preserve_each_delivery_outcome` |
| 중단점에서 멈춤·정지 유지와 만료 | `interactive_debug_keep_replaces_the_deadline_and_a_step_at_expiry_only_starts_safety` | `bench_debug_without_operator_input_expires_to_saved_safety` | `interactive_debug_keep_replaces_the_deadline_and_a_step_at_expiry_only_starts_safety` | `bench_debug_driver_exit_while_held_never_starts_the_authored_call` | `held_bench_position_expires_without_operator_input_and_all_loss_paths_start_safety` · `bench_debug_without_heartbeat_loses_control_while_held` | `bench_debug_locked_pause_record_stops_without_a_tail` | 해당 없음(이 위치에는 측정값이나 인자 한계가 없음) |
| 실패에서 멈춤·재개·제어 상실 | `resuming_a_failed_check_preserves_the_failed_scope_and_skips_its_remaining_body` | `failed_bench_check_expires_without_operator_input` | 해당 없음(실패를 확정한 읽기는 이미 종결됨) | `failed_bench_check_loses_its_adapter_before_cleanup` | `failed_bench_check_loses_control_eof_before_cleanup` · `failed_bench_check_loses_heartbeat_before_cleanup` | `failed_bench_check_kept_with_a_locked_record_runs_safety` | 해당 없음(이미 확정한 실패값은 멈춤 중에 다시 평가하지 않음) |
| 중단점에서 재개한 벤치 호출 | `resumed_bench_read_crosses_refusal_loss_control_recording_and_out_of_range_without_replay` | `resumed_bench_read_crosses_refusal_loss_control_recording_and_out_of_range_without_replay` | `late_reply_to_the_resumed_bench_read_cannot_authorize_the_next_line` | `resumed_bench_read_crosses_refusal_loss_control_recording_and_out_of_range_without_replay` | `resumed_bench_read_crosses_refusal_loss_control_recording_and_out_of_range_without_replay` | `resumed_bench_read_crosses_refusal_loss_control_recording_and_out_of_range_without_replay` | `resumed_bench_read_crosses_refusal_loss_control_recording_and_out_of_range_without_replay` · `the_fault_simulator_counts_the_second_real_on_after_a_debug_resume` |
| GDB RSP 질의·정지 대기·취소 | `refused_lost_cancelled_and_disconnected_rsp_exchanges_preserve_their_outcome_and_bytes` | `refused_lost_cancelled_and_disconnected_rsp_exchanges_preserve_their_outcome_and_bytes` | `refused_lost_cancelled_and_disconnected_rsp_exchanges_preserve_their_outcome_and_bytes` | `refused_lost_cancelled_and_disconnected_rsp_exchanges_preserve_their_outcome_and_bytes` | `adapter_uses_hand_rsp_for_state_and_runs_only_its_saved_halt_on_idle_or_pending_eof` | 해당 없음(드라이버가 실행 기록이나 통전 기록부를 소유하지 않음) | 해당 없음(교환의 ACK·정지·오류 패킷에는 DUT 계측 한계 없음) |
| GDB RSP 저장 계획, 유휴·호출 중·거부 직후 EOF | `adapter_uses_hand_rsp_for_state_and_runs_only_its_saved_halt_on_idle_or_pending_eof` | `adapter_uses_hand_rsp_for_state_and_runs_only_its_saved_halt_on_idle_or_pending_eof` | `refused_lost_cancelled_and_disconnected_rsp_exchanges_preserve_their_outcome_and_bytes` | `refused_lost_cancelled_and_disconnected_rsp_exchanges_preserve_their_outcome_and_bytes` | `adapter_uses_hand_rsp_for_state_and_runs_only_its_saved_halt_on_idle_or_pending_eof` | 해당 없음(드라이버가 실행 기록이나 통전 기록부를 소유하지 않음) | 해당 없음(이 위치에는 측정값이나 인자 한계가 없음) |
| TRACE32 ABI 적재와 호출 | `selected_dll_errors_preserve_the_status_and_no_operation_is_retried` · `dll_admission_fails_before_any_target_operation` | `eof_while_a_vendor_read_remains_blocked_cannot_confirm_the_saved_halt` | 해당 없음(동기 ABI에는 독립적인 지연 응답 패킷이 없음) | `blocked_vendor_call_and_failed_reopen_leave_the_station_channel_unconfirmed` | `the_native_driver_uses_the_test_dll_and_issues_the_saved_halt_once_on_eof` · `eof_while_a_vendor_read_remains_blocked_cannot_confirm_the_saved_halt` | 해당 없음(드라이버가 실행 기록이나 통전 기록부를 소유하지 않음) | `the_native_driver_uses_the_test_dll_and_issues_the_saved_halt_once_on_eof` |
| TRACE32 저장 계획, 유휴·호출 중·거부 직후 EOF | `selected_dll_errors_preserve_the_status_and_no_operation_is_retried` | `eof_while_a_vendor_read_remains_blocked_cannot_confirm_the_saved_halt` | 해당 없음(막힌 DLL 함수에는 늦게 읽어 다음 호출로 돌릴 패킷이 없음) | `blocked_vendor_call_and_failed_reopen_leave_the_station_channel_unconfirmed` | `the_native_driver_uses_the_test_dll_and_issues_the_saved_halt_once_on_eof` · `eof_while_a_vendor_read_remains_blocked_cannot_confirm_the_saved_halt` | 해당 없음(드라이버가 실행 기록이나 통전 기록부를 소유하지 않음) | 해당 없음(이 위치에는 측정값이나 인자 한계가 없음) |
| 호스트가 요청 기록을 쓰고 지령하는 경계 | `idle_manual_record_and_energize_store_failures_refuse_the_operation_and_safe_the_board` | 해당 없음(파일 쓰기는 응답 기한이 있는 장비 호출이 아님) | 해당 없음(동기 파일 쓰기에 나중에 도착할 응답이 없음) | 해당 없음(장비에 읽기나 동사를 보내지 않는 호스트 판단) | 해당 없음(동기 쓰기 안에는 제어 입력을 배달하지 않음) | `idle_manual_record_and_energize_store_failures_refuse_the_operation_and_safe_the_board` · `paused_manual_requested_record_failure_prevents_the_start_byte_and_runs_end_safety` | 해당 없음(이 위치에는 측정값이나 인자 한계가 없음) |
| 통전 의도 기록 후 동사 허가 | `manual_energize_journal_failure_never_dispatches_the_intended_call` | 해당 없음(의도 쓰기에 장비 응답 기한이 없음) | 해당 없음(동기 파일 쓰기에 나중에 도착할 응답이 없음) | 해당 없음(장비에 읽기나 동사를 보내지 않는 호스트 판단) | 해당 없음(동기 기록부 쓰기 도중에는 별도의 제어 교환이 없음) | `idle_manual_record_and_energize_store_failures_refuse_the_operation_and_safe_the_board` · `manual_energize_journal_failure_never_dispatches_the_intended_call` | 해당 없음(이 위치에는 측정값이나 인자 한계가 없음) |

묶음 D의 코드 명령과 역할별 콜백, GDB·TRACE32 드라이버, 참조 어댑터, 가린 탐침, 기록 정리를 구현했다. 실행 디버거·모니터·팩 관리자를 주 창에 연결했다. 꾸러미별 해시와 각 gate 판정은 report.md의 진행 표에 있다.

M1(`e8d0a0cb810d37bab627c4e2e9d624fe297b38a2`)의 원인은 Windows 이름 변경 요청에서 UTF-16 이름 뒤 종단을 요청 크기에 포함하지 않아, 106단위 이름의 끝이 할당 경계와 겹친 것이었다. `rename_buffer_owns_its_utf16_terminator_at_every_alignment`가 106~109단위 각각의 바이트·길이·종단·덮어쓰기 플래그를 검사한다. S5-END에서 팩 게시와 기록 격리가 같은 핸들 기반 함수를 사용하게 했다. 격리 대상이 이미 있으면 원본과 첨부를 보존한다. 격리에 성공한 뒤 일부 항목 삭제에서 실패하면 동일 선택으로 이어서 정리할 수 있다.

## 수용 기준별 근거

| ACC | 자동 근거 | 남은 확인 |
|---|---|---|
| 5.1 | `breakpoint_step_into_a_group_then_stop_writes_the_actual_final_frame`은 주 창의 F9, 실행 설정의 디버그 선택, 별도 파일에서의 그룹 진입과 줄 위치, 정지 뒤 채널·기록 끝과 결과 패널의 키를 실제 엔진·시뮬레이터로 검사한다. `real_debug_eof_while_held_records_loss_and_end_state_before_process_exit`가 멈춤 중 제어 상실을 검증한다. | 실제 키보드·화면은 소유자 확인 필요 |
| 5.2 | `adapter_uses_hand_rsp_for_state_and_runs_only_its_saved_halt_on_idle_or_pending_eof`, `the_native_driver_uses_the_test_dll_and_issues_the_saved_halt_once_on_eof`가 루프백 상대와 시험 DLL로 전송 바이트·정지 호출·EOF를 검증한다. 같은 debugger@1 기본 벡터를 시험 팩의 두 제품 실행 파일과 hbs-sim.exe의 표준입출력에 적용했다. connect 뒤와 halt 뒤의 두 상태가 각각 measured·halted이고 정상 닫기 뒤 정지 재호출이 없는지 보았다. 이 두 시험 팩은 hbs pack test에 넘기는 독립 상대를 선언하지 않아 이 벡터로 사용자 저장소에 적합성 결과를 발급하지 않았다. | 실제 GDB 서버, 벤더 DLL, 장비별 오차와 복구는 실장비 미검증. 두 드라이버의 선택 flash는 미지원 |
| 5.3 | `bench_process_routes_each_callback_and_preserves_the_measurement_source`, `a_command_cannot_promote_an_unobserved_value_to_a_measurement`, `explicit_trust_and_each_memory_vector_are_required_to_pass_command_conformance`. 실제 팩 자식이 세 콜백을 보내고 호스트가 선언된 역할·단위·출처를 확인한다. | 실제 보드에서의 실행은 소유자 확인 필요 |
| 5.4 | `the_two_file_python_template_binds_only_the_approved_interpreter_and_reports_a_failed_vector`. 빈 폴더에 둔 adapter.py 385줄과 pack.toml의 구성, 명시 허용한 시험 산출물·적합성 벡터와 실패 벡터를 검사한다. | 실제 Python에서의 실행은 판정 76.2에 따라 소유자 확인 필요 |
| 5.5 | hbs_wire.md 33절과 손 대화록. 실제 호스트와 팩 자식의 요청 번호·응답·기록, 기존 묶음 시험을 통과했다. | 제어 멤버별 한계는 33절 및 아래 절 참조 |
| 5.6 | 원문 gutter, 띠 그래프의 결측·단위·나이, 디버그 프레임·카운트다운, 팩의 허용 확인과 결과 이력의 기본 취소를 창 없는 시험으로 확인했다. `deleting_the_selected_record_requires_the_second_choice_and_preserves_other_bytes`는 두 번째 선택으로 승인한 기록만 지워지고, 이웃과 공유 입력의 바이트가 보존되는지 검사한다. | 실제 주 창·설정 창, 초점과 접근성, 색·간격·한글 표시는 소유자 확인 필요 |

## 설계 결정과 이유

실행 중 위치는 엔진이 발행한 토큰과 입력 해시·줄로 묶고, 기록 걷기는 뷰마다 독립 커서를 쓴다. 시간의 출처가 다른 측정을 비교해 나이를 만들지 않는다. 수동 호출도 승인한 연결·한계·가드와 저장한 안전 계획을 지난다. 개발 중 허용은 프로젝트 폴더에 묶고 무인 실행의 발급과 소비에서 모두 거부한다. 설치는 폴더를 새 판에만 게시한다. 개발 중 허용을 제외한 명시 허용은 나열한 내용의 변경으로 무효화된다. 실행 경로와 해시 범위 밖 자료는 팩 확인 화면이 보인다.

### 계획과 판정

plan-5.md의 계약 39·40과 수용 기준 번호를 따랐다. 판정 76을 적용해 Python 참조본의 구조·줄 수와 시험용 실행 파일의 프로토콜을 자동 검증 대상으로 삼았다. 압축 입력은 거부 사유를 시험했다. 4단계 수정과 5단계 구현이 같은 가지에 교대로 들어간 순서는 report.md에 남겼다. 4단계 검토 기준은 `33642a96`, 5단계 첫 검토 기준은 `33a9282b`이고 머리의 커밋은 수정 회차의 끝이다.

## gate 출력

```
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것

- 판정 79·ADR 0036에 따라 이 커밋과 보고에서 이번 구현을 멈춘다. 이 세션에서 fix-5.md의 수정과 재검증을 마쳤다. 주도 세션의 검토·수정 수락·main 병합과 전체 gate 뒤 새 세션이 6단계 계획부터 이어받는다.

- 판정 76에 따라 HB-23을 유지한다. 시뮬레이션은 외부 코드 명령을 임의로 실행하지 않는다. 실제 Python 실행과 실제 장비 검증은 소유자 몫이다. zip 입력은 사유를 보이고 거부한다.
- GDB와 TRACE32의 심벌은 매니페스트에 고정한 ELF 파일에서 기계·엔디언·주소 단위를 확인해 읽는다. 두 드라이버의 선택 flash 작업은 미지원이다. GDB에는 승인된 이미지 바이트를 원격 지우기 구간·배치에 묶는 계약이, TRACE32에는 검증할 장비별 프로그래밍 절차가 필요하다. flash 도중 EOF의 장비 결과도 미검증이다. target_power는 소프트웨어로 전원을 확인할 수 있는 타깃 선언과 독립 되읽기가 있어야 한다.
- 실제 시뮬레이션 엔진과 가져온 그룹을 이용해 시작·step-in·step-out·step-over·F9 교체·정지 뒤 기록을 확인했다. 상태별 제어 허용과 기한 경계는 주입 시계로 검사했다. 벤치의 수동 개입 유실·제어 EOF·기록 실패와 팩 관리의 허용·취소는 감독된 프로세스로 확인했다.
- DEB-5의 역할 읽기는 출처·원천·나이와 검증 수준을 보인다. 잡고 있는 자원, 타깃 상태, 준비된 관측자를 한눈에 보는 화면은 남아 있다. 실시간 장비와 실제 Python·화면 확인은 아래 소유자 확인 항목이다.
- 자동 관문에서 쓴 결함은 지연된 응답, 부분 응답·잘못된 체크섬, 시간 만료·EOF, 무장 거부, 원천과 다른 코드 출력, 이미 소비된 제어 토큰, 선택한 파일·폴더의 변경이다. 구체적인 단언은 아래 시험표와 4단계 보고의 관문표에 있다.

### 소유자 확인 항목

- 실제 화면에서 주 창과 설정 창의 키와 초점, 원문 중단점과 실행 위치, 그룹 안의 줄, 정지 뒤 기록 프레임을 확인한다.
- 모니터의 단위와 결측 구간, 팩 허용의 실행 인자와 확인 id, 기록 삭제의 선택 폴더와 기본 취소를 확인한다.
- 실제 Python으로 두 파일 템플릿을 실행하는 일과 보드별 GDB·TRACE32 신원·정지·EOF 도달 확인을 남겼다. 자동 시험에서 벤더 DLL을 적재하거나 실제 포트를 열지 않았다.

## 의존성과 lock 변경

hbs_driver_gdb, hbs_driver_t32, hbs_view_monitor, hbs_view_packs를 워크스페이스와 lock에 등록했다. 설치 게시·정리에는 동일 파일 핸들·동일 볼륨에서 이름과 파일 정체성을 확인하는 windows 0.62.2를 사용한다. hbs_files는 Win32_Storage_FileSystem, hbs_run_store는 Win32_Foundation과 Win32_Storage_FileSystem을 쓰며, hbs_transport의 TRACE32 라이브러리 호출은 Win32_System_LibraryLoader를 사용한다. 조립 시험은 hbs_view_packs의 fixtures 기능을 dev 의존성에서 켠다. 이번 수정에서 새 외부 크레이트는 추가하지 않았다.

## 리드에게 요청

- 판정 80.16의 ux 3절 낱말 등록을 요청한다. 상태는 `일시 정지`, `일시 정지 · 중단점`, `일시 정지 · 실패 또는 오류`, `일시 정지 한계 도달 · 엔진 관찰 대기`다. 동일 조작의 이름은 `정지 유지`, `Step Over`, `Step In`, `Step Out`이다. 수동 결과는 `응답 확인`, `실패`, `알 수 없음`, `쓸 수 없음(보내지 못함)`, `쓸 수 없음(가드 거부)`, `쓸 수 없음(장비 거부)`, `쓸 수 없음(드라이버 거부)`로 맞췄다.
- 중단점은 `중단점 확인 대기`, `중단점 위치 잃음`, `정리 줄에서는 멈출 수 없음`, `계획에 없는 줄`, `선택한 실행 범위 밖`, `관측자 선언 줄`, `실행할 줄이 없는 블록`으로 구분한다. 근거의 출처는 `수동 세션 한계`, `벤치 파일`, `DUT 프로필`, `드라이버 선언`, `엔진`, `벤치 드라이버`, `파일`, `기록`이다.
- 병합 때 `tools/policy/wire-fields.txt`와 `wire-keys.txt`에 계약 32·33절의 추가분을 대조해 등록한다. 묶음 D는 `parent`, `duration_ns`, `outputs`와 `command.run`, `host.invoke`, `host.wait`, `host.record`다. 디버그는 `run.debug_start`, `run.debug_control`, `run.debug_changed`, `start`, `breakpoints`, `pause_on_failure`, `token`, `frames`, `at_ns`, `until_ns`, `operation`을 포함한다. 수동·모니터는 `bench.manual`, `bench.observe`, `bench.monitor`, `bench.monitor_credit`와 `manual_session`, `safe_position`, `limits`, `idle`, `halted`, `session`, `number`, `member`, `sequence`, `previous`, `readings`, `console`, `issues`, `lost`를 포함한다. 팩은 `pack.manage`와 `operation`, `folder`, `project`, `interpreter`, `expected`, `confirmation`, `pin`, `inspection`, `license`, `commands`, `program`, `args`, `transports`, `transport`, `files`, `digest`, `digest_exclusions`, `verification`, `sandbox`, `needs_interpreter`, `development`, `grant`, `revoke`, `conflict`가 대상이다. 정확한 선택 여부·중첩·철자는 계약 표와 손 기준을 따른다.

- 계약 등록부·요구 상태와 gate의 전송 필드 정책을 병합 때 갱신하고, 실제 장비·실제 Python·화면 점검 결과는 자동 수용과 구분해 기록한다.
- 의존성 대장의 hbs_files Windows 파일시스템 기능과 설계의 제어 통로·개발 허용·시뮬레이션 제한을 실제 계약과 대조한다.
- 6단계 이관에서 옛 세 Cargo.toml의 이동도 보호 경로다. scope에 이전 경로 세 줄이 필요하며 단계 시작 시 다시 확인한다.

## 시험별 검출 대상

| 꾸러미 | 시험 | 실패해야 하는 변이 |
|---|---|---|
| S5-C1 | `demo_three_declares_the_command_script_role_delay_and_measured_speed` | demo의 역할 선언·지연·측정 단위를 다른 값으로 등록 |
| S5-C1 | `opposite_request_ids_can_overlap_and_every_callback_names_its_enclosing_command` | 손 대화록의 양방향 요청 번호 관계 또는 메서드 방향을 잘못 판정 |
| S5-C2 | `unreadable_raw_text_and_identity_fields_cannot_enter_the_report` | 가린 보고서에 판독 불가 원문이나 신원 필드를 그대로 출력 |
| S5-C2 | `framing_uses_the_transmitted_checksum_and_keeps_ack_separate` | 송신 본문 대신 이스케이프를 푼 바이트로 체크섬을 계산 |
| S5-C2 | `a_failed_query_never_turns_its_untouched_output_into_a_state` | 실패한 상태 질의의 초기 출력값을 장비 상태로 표시 |
| S5-C2 | `the_test_only_library_returns_each_state_through_the_documented_c_abi` | 시험 DLL이 돌려준 각 상태를 하나의 성공으로 표시 |
| S5-CGa | `a_missing_sample_breaks_a_strip_and_every_gutter_state_has_a_distinct_shape` | 입력의 결측 표본을 지우거나 서로 다른 원문 표식을 같은 모양으로 표시 |
| S5-N1 | `callback_ids_match_their_own_direction_on_reverse_order_replies_and_eof` | 거꾸로 도착한 응답을 같은 번호의 반대 방향 요청에 연결 |
| S5-N2 | `every_request_result_and_error_matches_the_hand_written_body_bytes` | 묶음 D의 요청·응답 멤버 순서를 바꿈 |
| S5-N2 | `missing_parent_duplicate_role_and_zero_deadline_are_refused_and_unknown_fields_retained` | 부모가 없거나 기한이 0인 요청을 수용 |
| S5-N3 | `only_the_confirmed_closed_folder_is_removed_and_input_and_neighbor_remain_byte_exact` | 실행 하나를 지울 때 이웃 기록이나 공유 입력도 삭제 |
| S5-N3 | `replacement_or_unknown_contents_refuse_before_deleting_any_member` | 선택 폴더가 교체된 뒤 새 폴더의 파일을 삭제 |
| S5-N4 | `external_command_binding_checks_formal_roles_parameters_and_result_dimension` | 형식 역할이나 출력 차원이 다른 명령을 결합 |
| S5-N4 | `an_unresolved_member_or_a_call_without_a_declared_output_cannot_run` | 해석 못한 멤버나 미선언 출력을 실행 허용 |
| S5-N4 | `an_external_callback_command_keeps_a_target_refusal_at_the_bound_line` | 외부 명령의 대상 거부를 호출 위치에서 누락 |
| S5-C value | `a_pack_note_and_a_declared_result_keep_separate_origins_in_the_record` | 팩의 주석에 측정 출처를 부여 |
| S5-N5 | `only_the_bound_role_and_declared_effect_can_make_a_checked_call` | 묶이지 않은 역할로 장비 호출을 만듦 |
| S5-N5 | `waits_use_the_engine_clock_and_notes_cannot_create_measurement_evidence` | 팩의 주석을 측정 근거로 사용 |
| S5-N5 | `output_requires_the_declared_unit_origin_ceiling_and_callback_evidence` | 콜백 근거와 다른 값을 측정 출력으로 수용 |
| S5-N5 | `retired_parents_cannot_act_or_consume_a_new_callback_id` | 끝난 부모의 콜백으로 다음 요청 번호를 소비 |
| S5-N6 | `only_complete_data_words_and_explicitly_writable_data_registers_are_admitted` | 쓰기 선언이 없는 레지스터나 불완전한 데이터 폭으로 쓰기 |
| S5-N6 | `stop_status_requires_an_entire_reply_and_memory_uses_target_byte_order` | 부분 정지 응답을 확정하거나 대상 바이트 순서를 뒤집음 |
| S5-N6 | `hand_packets_distinguish_acknowledgment_from_a_stop` | ACK로 정지를 확정하거나 메모리의 바이트 순서를 뒤집음 |
| S5-N6 | `invalid_checksum_preserves_raw_evidence_and_no_new_query_is_written` | 체크섬 오류 뒤 새 질의를 보내거나 원문을 버림 |
| S5-N6 | `a_closed_peer_preserves_the_incomplete_stop_reply_as_received` | 상대가 끊긴 시점까지 받은 부분 응답을 버림 |
| S5-N6 | `declared_data_registers_and_breakpoint_use_target_width_and_one_acknowledged_exchange` | 선언한 폭 바깥 레지스터 바이트를 보내거나 중단점 요청을 두 번 보냄 |
| S5-N6 | `a_reset_console_packet_is_diagnostic_and_the_result_does_not_confirm_target_state` | 리셋의 콘솔 텍스트를 대상 상태의 독립 확인으로 사용 |
| S5-N6 | `adapter_uses_hand_rsp_for_state_and_runs_only_its_saved_halt_on_idle_or_pending_eof` | EOF에서 저장된 중단 이외의 명령을 보내거나 중단을 빼먹음 |
| S5-N6 | `only_a_single_allocated_object_within_the_declared_image_has_an_address` | 선언한 이미지 밖이나 모호한 ELF 심벌에 주소를 부여 |
| S5-N7 | `bench_process_routes_each_callback_and_preserves_the_measurement_source` | 실제 콜백 요청이나 측정 원천을 누락 |
| S5-N7 | `a_command_cannot_promote_an_unobserved_value_to_a_measurement` | 팩이 올린 미관찰 값을 측정으로 저장 |
| S5-N7 | `redacted_probe_keeps_results_and_removes_identifiers_from_every_output` | 가린 탐침의 일부 출력에 식별자 노출 |
| S5-N7 | `explicit_trust_and_each_memory_vector_are_required_to_pass_command_conformance` | 허용 없이 코드 팩을 실행하거나 실패 벡터를 통과로 집계 |
| S5-N8 | `an_executable_driver_pack_keeps_its_static_types_and_explicit_state` | 실행 가능한 팩에서 정적 타입 또는 신뢰 상태를 누락 |
| S5-N8 | `native_probe_requires_current_pack_trust_and_opens_the_peer_in_safe_only_mode` | 허용 해시가 바뀐 네이티브 탐침을 실행하거나 정상 모드로 열기 |
| S5-N8 | `the_native_driver_uses_the_test_dll_and_issues_the_saved_halt_once_on_eof` | EOF가 나면 시험 DLL의 저장된 중단을 누락 또는 중복 호출 |
| S5-N8 | `a_manifest_with_code_preserves_its_program_driver_and_checks_its_descriptor` | 코드가 있는 매니페스트의 드라이버 선언·기술 검사를 건너뜀 |
| S5-N9 | `the_two_file_python_template_binds_only_the_approved_interpreter_and_reports_a_failed_vector` | 다른 인터프리터로 실행하거나 실패한 적합성 벡터를 성공 처리 |
| S5-N5 permit | `a_callback_capable_of_energizing_the_bound_role_requires_its_watchdog` | 콜백에서 전원을 넣을 수 있는 역할의 워치독 확인을 생략 |
| S5-G1 | `debug_gutter_keeps_both_marks_and_never_applies_a_stale_row` | 다시 그린 뒤 옛 행 번호에 중단점을 적용 |
| S5-G1 | `strip_paints_only_neighbors_and_keeps_an_isolated_measurement` | 옆 표본이 없는 측정 하나를 지우거나 전체 이력을 그리기 |
| S5-CGa debug codecs | `debug_start_step_inside_and_a_group_frame_use_the_hand_transcript` | 그룹 진입 후에도 앞 프레임을 디버그 통지로 보냄 |
| S5-CGa debug codecs | `invalid_debug_controls_and_unclocked_deadlines_are_not_admitted` | 시계 없는 기한이나 상태와 맞지 않는 디버그 요청을 수용 |
| S5-CGa virtual pause | `a_virtual_simulation_can_hold_without_a_deadline_and_a_bench_cannot` | 벤치 정지에서 기한을 생략 |
| S5-G2 debug | `suspend_before_dispatch_step_into_the_group_then_leave_it_and_refuse_the_old_token` | 멈추기 전에 장비 줄을 보내거나 소비한 토큰으로 다음 줄을 실행 |
| S5-G2 debug | `stepping_over_the_group_skips_its_body_and_replacement_cannot_reuse_a_token` | Step Over에서 그룹 안으로 들어가거나 중단점 교체 후 토큰을 재사용 |
| S5-G2 debug | `hold_after_the_failed_read_precedes_any_cleanup_and_control_loss_escapes_the_hold` | 실패 직후 사람의 선택 전에 정리를 시작하거나 통로가 끊긴 뒤 정지를 유지 |
| S5-G2 debug | `interactive_debug_keep_replaces_the_deadline_and_a_step_at_expiry_only_starts_safety` | 기한이 지난 정지에서 step을 실행 |
| S5-G2 debug | `real_client_runs_boot_through_the_real_engine_and_simulator` | 현재 입력으로 요청한 시뮬레이션 실행의 출력이나 종료를 잃음 |
| S5-G2 debug | `real_debug_breaks_before_the_group_steps_inside_and_stops_with_channel_evidence` | 정지 뒤 채널 끝 상태가 실제 기록에서 빠짐 |
| S5-G2 debug | `real_debug_eof_while_held_records_loss_and_end_state_before_process_exit` | 정지 중 제어 EOF를 정상 완료로 바꿈 |
| S5-G2 debug | `unavailable_and_new_states_keep_their_reasons_and_second_stop_remains_available` | 새 상태의 이유를 지우거나 허용된 정지 요청을 꺼 둠 |
| S5-G2 debug | `the_drawn_revision_resolves_heads_and_selection_to_distinct_executable_steps` | 다른 원문 판·선택 범위를 같은 실행 위치로 풂 |
| S5-G2 debug | `reload_moves_one_unique_line_and_keeps_an_ambiguous_breakpoint_lost` | 중복된 줄 중 하나를 임의로 골라 중단점 복원 |
| S5-CGa monitor | `current_session_roles_explicit_limits_and_observation_clocks_match_the_hand_conversation` | 역할·명시 한계·관찰 시계를 손 대화와 다르게 해석 |
| S5-CGa manual evidence | `monitor_subscription_correlates_the_current_generation_in_both_directions` | 구독 요청·응답의 세션 멤버 이름이나 수를 바꿔 손 기준과 달라짐 |
| S5-G2 monitor history | `removal_requires_the_current_history_confirmation_and_keeps_the_neighbor` | 낡은 삭제 확인으로 이웃 기록을 지움 |
| S5-G2 monitor history | `a_manual_request_needs_a_current_position_and_a_lost_answer_never_changes_measurements` | 응답 유실을 측정 성공으로 표시 |
| S5-G2 monitor history | `monitor_history_distinguishes_transport_gaps_reported_loss_and_its_own_eviction` | 전송 순번 공백과 장비 손실·로컬 퇴출을 하나로 처리 |
| S5-CGa manual lines | `a_lost_answer_cannot_be_read_as_a_device_rejection_or_a_not_sent` | 사라진 수동 응답을 장비 거부나 미전송으로 확정 |
| S5-CGa manual lines | `manual_intent_loss_idle_read_and_guard_refusal_remain_separate_record_lines` | 가드 거부를 장비 개입으로 기록 |
| S5-G2 manual | `manual_idle_read_and_write_use_a_pinned_record_and_only_the_admitted_bytes` | 허용되지 않은 유휴 수동 쓰기의 바이트를 전송 |
| S5-G2 manual | `manual_guards_refuse_stale_positions_disarmed_writes_and_above_max_without_a_device_call` | 무장 전이나 한계 초과 시 장비 호출을 생성 |
| S5-G2 manual | `manual_power_waits_for_live_readback_and_journal_and_never_replays_a_lost_write` | 되읽기·기록 확인 전에 수동 전원 호출을 보내거나 유실된 쓰기를 반복 |
| S5-G2 manual | `manual_at_a_breakpoint_reads_live_without_executing_or_advancing_the_authored_line` | 중단점에서 수동 읽기로 다음 작성 줄까지 실행 |
| S5-G2 manual | `manual_loss_before_and_after_a_write_records_one_result_at_the_reported_time` | 실제 보고 시각 대신 요청 시각으로 수동 결과 기록 |
| S5-G2 manual | `manual_eof_cancels_the_actual_inflight_call_then_uses_the_saved_safe_plan` | 수동 호출 중 EOF에 취소나 저장한 안전 계획을 생략 |
| S5-CGa manual scope | `explicit_manual_session_pins_the_same_device_type_channel_and_limits_for_inspection_and_open` | 사전 점검과 연결에서 서로 다른 직접 선택 한계를 수용 |
| S5-G2 manual endpoint | `direct_manual_scope_pins_the_approved_endpoint_limits_and_preserves_project_inputs` | 직접 선택이 저장 벤치 배선을 바꾸거나 한계 밖 바이트를 전송 |
| S5-G3 | `walking_reaches_only_a_recorded_tail_and_a_replacement_discards_pending_motion` | 불완전한 기록에 끝 프레임을 만들어 붙임 |
| S5-G3 | `zero_local_time_still_waits_for_an_engine_observation` | 시간이 0인 문구에서 엔진 관찰 대기를 누락 |
| S5-G3 | `paused_toolbar_uses_the_halt_frame_token_and_clock_instead_of_older_progress` | 도구 막대가 중단 프레임 대신 옛 진행 토큰으로 제어 |
| S5-G3 | `gutter_and_caret_share_document_breakpoints_without_dirtying_the_saved_input` | 중단점 전환 때문에 저장 원문이 수정됨 |
| S5-G4 | `missing_batch_breaks_the_strip_and_cross_clock_age_stays_unknown` | 공백을 가로지르는 선을 긋거나 다른 시계에서 나이를 계산 |
| S5-G4 | `typed_verb_uses_the_current_revision_and_an_old_button_cannot_send` | 세대가 바뀐 뒤 옛 폼 단추로 수동 호출 전송 |
| S5-CGb packs | `pack_inspection_returns_the_argv_boundaries_and_grants_match_exact_content` | 실행 인자 경계를 합치거나 허용 핀의 해시를 바이트 왕복에서 누락 |
| S5-G5 | `installed_version_contains_only_pinned_files_and_explicit_permission_survives_only_its_content` | 매니페스트에 없는 파일을 설치하거나 다른 내용에 명시 허용을 재사용 |
| S5-G5 | `project_development_admission_crosses_resident_control_and_never_applies_a_stale_pin` | 재검사한 해시와 다른 팩에 오래된 허용·해제를 적용 |
| S5-G5 | `development_pack_refuses_the_unattended_bench_before_open_and_records_the_pin` | 무인 거부 전에 장비를 열거나 기록 머리의 개발 중 표지를 누락 |
| S5-G5 | `a_human_can_arm_a_development_device_but_cannot_issue_a_permit_for_it` | 개발 중 팩이 포함된 대화형 무장을 무인 실행 허가로 전환 |
| S5-G5 | `install_rejects_count_and_size_before_reading_the_member_bodies` | 파일 수·크기 한도를 본문을 모두 읽은 다음에만 적용 |
| S5-G5 | `install_refuses_windows_aliases_and_directory_traversal_before_opening_the_member` | 선택 폴더를 벗어나는 경로나 Windows 별칭을 설치 경로로 수용 |
| S5-G5 | `development_only_projects_its_exact_project_path_after_payload_edits` | 같은 이름의 다른 프로젝트 폴더에 개발 중 허용을 적용 |
| S5-G5 | `development_spelling_is_optional_in_existing_records_and_cannot_escape_the_project` | 이전 형식의 신뢰 기록을 거부하거나 프로젝트 밖 개발 경로를 수용 |
| S5-G5 | `authorization_requires_the_reviewed_folder_exact_id_and_a_current_confirmation` | 검사한 폴더·입력한 id·현재 확인 중 하나만 맞아도 허용 |
| S5-G6 | `breakpoint_step_into_a_group_then_stop_writes_the_actual_final_frame` | 다른 파일의 중단점을 무시하거나 그룹 안의 줄을 실행하고도 전 단계 프레임을 보이거나 정지 뒤 기록 끝과 화면이 다른 변이 |
| S5-G6 | `deleting_the_selected_record_requires_the_second_choice_and_preserves_other_bytes` | 기본 취소로 기록이 삭제되거나 승인 뒤 이웃 실행·공유 입력이 변경 |
| S5-END | `debugger_state_vector_checks_both_readings_and_closes_rsp`, `debugger_state_vector_checks_both_readings_and_closes_dll`, `debugger_state_vector_checks_both_readings_and_closes_the_twin` | 같은 debugger@1 벡터의 연결 후·정지 후 상태가 실제 어댑터나 쌍둥이에서 달라지거나 확인 전후 장비 교환이 빠지거나 정상 닫기 뒤 EOF에서 정지를 다시 실행 |
| S5-END | `pack_publication_preserves_each_aligned_unicode_destination_and_refuses_collisions` | UTF-16 길이의 네 가지 나머지 가운데 한 경우에서 팩 게시가 실패하거나 같은 판의 기존 파일을 덮어쓰는 변이 |

REPORT S47-X c388fe3a40abaafa56f25212c4f20999ab0aef0c gate=PASS stage=5-RF
