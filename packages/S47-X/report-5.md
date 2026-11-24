# S47-X 5단계 보고
- rev: 15 | package: S47-X | status: done
- branch: pkg/S47-X | commit: 33a9282beae0c903487d70138ee6edab1db4b9d5 | gate: PASS

## 변경 요약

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

plan-5.md의 계약 39·40과 수용 기준 번호를 따랐다. 판정 76을 적용해 Python 참조본의 구조·줄 수와 시험용 실행 파일의 프로토콜을 자동 검증 대상으로 삼았다. 압축 입력은 거부 사유를 시험했다. 4단계 수정과 5단계 구현이 같은 가지에 교대로 들어간 순서는 report.md에 남겼다. 4단계 검토 기준은 `33642a96`, 5단계 검토 기준은 이 보고 머리의 커밋이다.

## gate 출력

```
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것

- 판정 79·ADR 0036에 따라 이 커밋과 보고에서 이번 구현을 멈춘다. 주도 세션이 보낸 fix-5.md는 이 세션에서 처리하고 다시 멈춘다. 주도 세션의 검토·수정 수락·main 병합과 전체 gate 뒤 새 세션이 6단계 계획부터 이어받는다.

- 판정 76에 따라 HB-23을 유지한다. 시뮬레이션은 외부 코드 명령을 임의로 실행하지 않는다. 실제 Python 실행과 실제 장비 검증은 소유자 몫이다. zip 입력은 사유를 보이고 거부한다.
- GDB와 TRACE32의 심벌은 매니페스트에 고정한 ELF 파일에서 기계·엔디언·주소 단위를 확인해 읽는다. 두 드라이버의 선택 flash 작업은 미지원이다. GDB에는 승인된 이미지 바이트를 원격 지우기 구간·배치에 묶는 계약이, TRACE32에는 검증할 장비별 프로그래밍 절차가 필요하다. flash 도중 EOF의 장비 결과도 미검증이다. target_power는 소프트웨어로 전원을 확인할 수 있는 타깃 선언과 독립 되읽기가 있어야 한다.
- 제품이 실제 시뮬레이션 엔진 경계에서 교환한 디버그 동작은 중단점·step-in·stop·낡은 토큰 거부·EOF다. step-over, step-out, pause, keep-paused, replace-breakpoints와 유효한 continue의 상태별 결과는 엔진·모델과 손 대화록이 확인한다. 벤치에서의 중단점 수동 읽기와 쓰기 유실은 엔진 시험이 확인한다. pack.manage의 install과 enable은 제품 서비스·파일시스템 시험이 확인한다.
- 자동 관문에서 쓴 결함은 지연된 응답, 부분 응답·잘못된 체크섬, 시간 만료·EOF, 무장 거부, 원천과 다른 코드 출력, 이미 소비된 제어 토큰, 선택한 파일·폴더의 변경이다. 구체적인 단언은 아래 시험표와 4단계 보고의 관문표에 있다.

### 소유자 확인 항목

- 실제 화면에서 주 창과 설정 창의 키와 초점, 원문 중단점과 실행 위치, 그룹 안의 줄, 정지 뒤 기록 프레임을 확인한다.
- 모니터의 단위와 결측 구간, 팩 허용의 실행 인자와 확인 id, 기록 삭제의 선택 폴더와 기본 취소를 확인한다.
- 실제 Python으로 두 파일 템플릿을 실행하는 일과 보드별 GDB·TRACE32 신원·정지·EOF 도달 확인을 남겼다. 자동 시험에서 벤더 DLL을 적재하거나 실제 포트를 열지 않았다.

## 의존성과 lock 변경

hbs_driver_gdb, hbs_driver_t32, hbs_view_monitor, hbs_view_packs를 워크스페이스와 lock에 등록했다. 설치 게시·정리에는 동일 파일 핸들·동일 볼륨에서 이름과 파일 정체성을 확인하는 windows 0.62.2를 사용한다. hbs_files는 Win32_Storage_FileSystem, hbs_run_store는 Win32_Foundation과 Win32_Storage_FileSystem을 쓰며, hbs_transport의 TRACE32 라이브러리 호출은 Win32_System_LibraryLoader를 사용한다. 압축 해제 크레이트는 추가하지 않았다.

## 리드에게 요청

- 계약 등록부·요구 상태와 gate의 전송 필드 정책을 병합 때 갱신하고, 실제 장비·실제 Python·화면 점검 결과는 자동 수용과 구분해 기록한다.
- 의존성 대장의 hbs_files Windows 파일시스템 기능과 설계의 제어 통로·개발 허용·시뮬레이션 제한을 실제 계약과 대조한다.
- 6단계 이관에서 옛 세 Cargo.toml의 이동도 보호 경로다. scope에 이전 경로 세 줄이 필요하며 단계 시작 시 다시 확인한다.

## 시험별 검출 대상

| 꾸러미 | 시험 | 실패해야 하는 변이 |
|---|---|---|
| S5-C1 | `demo_three_declares_the_command_script_role_delay_and_measured_speed` | demo의 역할 선언·지연·측정 단위를 다른 값으로 등록 |
| S5-C1 | `opposite_request_ids_can_overlap_and_every_callback_names_its_enclosing_command` | 부모 ID 없이 역방향 요청을 정상으로 처리 |
| S5-C2 | `unreadable_raw_text_and_identity_fields_cannot_enter_the_report` | 가린 보고서에 판독 불가 원문이나 신원 필드를 그대로 출력 |
| S5-C2 | `framing_uses_the_transmitted_checksum_and_keeps_ack_separate` | 송신 본문 대신 이스케이프를 푼 바이트로 체크섬을 계산 |
| S5-C2 | `a_failed_query_never_turns_its_untouched_output_into_a_state` | 실패한 상태 질의의 초기 출력값을 장비 상태로 표시 |
| S5-C2 | `the_test_only_library_returns_each_state_through_the_documented_c_abi` | 시험 DLL이 돌려준 각 상태를 하나의 성공으로 표시 |
| S5-CGa | `a_missing_sample_breaks_a_strip_and_every_gutter_state_has_a_distinct_shape` | 공백을 가로질러 띠를 잇거나 서로 다른 중단점 상태를 같은 모양으로 표시 |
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
| S5-N6 | `hand_packets_distinguish_acknowledgment_from_a_stop_and_never_replay_a_lost_exchange` | ACK를 정지 응답으로 처리하거나 응답 유실 뒤 재전송 |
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
| S5-CGa manual evidence | `monitor_subscription_correlates_the_current_generation_in_both_directions` | 다른 세대의 구독 응답을 현재 연결에 적용 |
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
| S5-G3 | `zero_local_time_still_waits_for_an_engine_observation` | 로컬 카운트다운 0에서 엔진 통지 없이 안전 완료 표시 |
| S5-G3 | `paused_toolbar_uses_the_halt_frame_token_and_clock_instead_of_older_progress` | 도구 막대가 중단 프레임 대신 옛 진행 토큰으로 제어 |
| S5-G3 | `gutter_and_caret_share_document_breakpoints_without_dirtying_the_saved_input` | 중단점 전환 때문에 저장 원문이 수정됨 |
| S5-G4 | `missing_batch_breaks_the_strip_and_cross_clock_age_stays_unknown` | 공백을 가로지르는 선을 긋거나 다른 시계에서 나이를 계산 |
| S5-G4 | `typed_verb_uses_the_current_revision_and_an_old_button_cannot_send` | 세대가 바뀐 뒤 옛 폼 단추로 수동 호출 전송 |
| S5-CGb packs | `pack_inspection_returns_the_argv_boundaries_and_grants_match_exact_content` | 실행 인자 경계를 합치거나 허용 해시를 확인하지 않음 |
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

REPORT S47-X 33a9282beae0c903487d70138ee6edab1db4b9d5 gate=PASS stage=5
