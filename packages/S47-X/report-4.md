# S47-X 4단계 보고
- rev: 15 | package: S47-X | status: done
- branch: pkg/S47-X | commit: 33642a96125d4af4c916aa7ed7b6938a6c1ffca7 | gate: PASS

## 변경 요약

### 둘째 수정 회차(판정 78절)

| 지적 | 고친 동작과 검출하는 변이 |
|---|---|
| D-N1 | `a_new_engine_and_a_confirmed_new_bench_still_require_review_of_the_previous_channels`는 이전 벤치의 미확인 채널이 새 엔진과 새 연결의 확인으로 지워지거나 창의 둘째 확인을 생략하면 실패한다. 기본 취소와 세대별 채널 표시도 확인한다. |
| D-N4, D-N6, D-N7, D-N9 | 닫기 물음에 채널의 끝 상태와 이전 관찰의 낡음을 보인다. 엔진 상실 이유를 미리 준비하고 연결이 없을 때 안전 요청을 비활성화한다. 셸 계약과 헤드리스 창의 닫기·취소 시험이 기준이다. |
| N1, N5 | safety-gate 6절에 대화형 세션의 끝 안전, 사용자 요청 중 재열기·계획 복원 실패, 이전 확인 도착, 무장 기한·다음 실행 거부를 실제 위치별로 연결했다. `a_request_during_end_readback_rejects_old_confirmation_and_checks_reopen_and_restored_plan`은 교체 전 확인을 소비하거나 실패 후 권한을 유지하는 변이를 잡는다. `safety_requested_while_arming_cancels_the_device_exchange_before_safing`은 진행 중인 보호 읽기의 취소와 장비 바이트 순서를 본다. 두 창의 안전 키와 동일 채널 번호를 쓰는 다른 끝점 행도 복구했다. |
| C-N1, C-N2 | 증거 종류 60개와 출처 일곱의 손 바이트가 enum의 개별 값과 재인코딩 바이트를 고정한다. 파일 없음과 읽기 실패의 원인을 형식화하여 파일·OS 원문과 구분했다. `an_unread_value_a_missing_request_and_an_unreadable_driver_remain_distinct`는 오류의 글을 바꾸면 뜻까지 바뀌는 변이를 잡는다. |
| C-N3, C-N6, C-N7 | 발견 진단의 주소·전송·원래 인터페이스 번호·OS 원인과 코드를 각각 보존한다. `discovery_issue_keeps_original_metadata_and_an_unknown_future_kind`는 원문이나 모르는 철자가 사라지는 변이를 잡는다. 손 오류 봉투와 제어 통로 계약의 절 위치를 정정했다. |
| C-N4, C-N5 | `an_explicit_false_bench_flag_offers_only_the_simulation_target`와 `a_simulation_only_handshake_rejects_an_unsolicited_bench_target`가 협상 방향을 각각 검사한다. 기존 상주 앱 대화록에는 동결 팩 복사본을 사용해 배포 팩 변경이 입력 해시 기준을 바꾸는 일을 막았다. |
| D-F1, D-F2, D-F6, D-F13, D-F14, D-F16, D-N2, D-N3, D-N5, B-N5 | 판정 78.3~4의 거부 철자와 숫자를 손 기준에 고정했다. 요청된 값 없음, 되읽기 불가, 소프트웨어 한계, 측정 출처와 시계, 승인·요청·엔진 응답 대기를 각 상태에 맞게 표시한다. 모르는 철자와 파일·장비 원문을 보존한다. 잘못된 포트 65536을 지닌 마법사 입력도 실제 주소와 사유를 표시하는지 확인한다. |
| B-N1 | 표준과 확장 식별자를 모두 취급하던 기본 send·frame·log의 뜻을 복구했다. 작은 식별자의 명시적 확장은 선택 그룹이다. 실제 드라이버와 독립 쌍둥이에 정상 열기·최초 되읽기·0x800 송수신·bus_off 이후의 손 벡터를 적용했다. |
| C-F3 | `reference_bench_answers_match_the_resident_engine_bytes`와 `reference_exchanges_use_the_real_client_and_preserve_an_unconfirmed_close`가 같은 bench.transcript를 사용한다. 표준입출력 엔진 서비스와 실제 클라이언트의 악수·사전 점검·탐색·연결·무장 거부·안전·미확인 닫기·종료 거부의 바이트를 대조한다. 확인되지 않은 닫기를 성공으로 바꾸거나 호스트가 증거·원인·판을 지우면 실패한다. 엔진 시험은 별도 시험 프로세스에서 제품의 engine_at 진입점을 실행해 머신 저장소를 격리하고 장비 자리에는 각본 자식을 쓴다. |
| N2 | 표준 드라이버와 루프백에서 건강·이전 설정·OVP·OCP·워치독의 잘린 프레임, 추가 필드, 허용치를 넘는 정상 프레임을 넣는다. `out_of_range_device_bytes_restore_each_protection_before_refusing_arm`은 17 V, 4 A, 60 s를 각각 주고 설정의 역순 복원·되읽기와 무장 거부를 확인한다. 쓰기 자체의 응답이 없는 기술 파일에서는 그 다음 독립 읽기가 결함 위치다. |
| N3, N4 | `heartbeat_loss_after_an_unconfirmed_energized_run_preserves_the_surviving_channel`은 통전 기록이 실제로 남은 유휴 벤치에서 심장박동 만료, 채널·소유자 보존 및 잠금 해제를 확인한다. 유휴 안전·닫기·실행 중 읽기와 무장 열 위치에서는 장비별 첫 거부 원문, 기한, 자식 종료를 구별한다. 재시작 실패가 원래 원인을 덮거나 권한을 계속 주면 실패한다. |
| D-N8 | `approval_dialogs_close_the_assembled_overlay_and_send_only_the_confirmed_request`는 조립한 주 창에서 무장과 허가 각각에 취소·승인을 수행한다. 닫기 구독을 제거하거나 취소에도 요청을 보내거나 승인에 잘못된 내용을 보내면 실패한다. |
| B-N2, B-N3 | `slcan_open_requires_a_nonempty_request_framing_and_both_declared_effects`가 열기 바이트·선언한 효과·프레이밍 각각의 잘못된 변형을 거부한다. `descriptor_probe_selects_safe_only_and_writes_no_bus_on_bytes`는 제품 CLI 탐침과 표준 드라이버의 루프백 일지에 O가 없는 것을 검사한다. |
| B-N4 | 정상 열기 전에 머신 기록부에 버스 열기 의도를 쓴다. 손상된 O 답에서 기록이 남고, 다시 시작한 복구가 SafeOnly와 독립 상태 읽기만 보낸다. 켜짐·오래된 소유자·바뀐 주소에서는 기록이 남고 꺼짐을 확인해야만 정산된다. `accepted_bus_open_stays_recorded_until_the_live_bus_off_readback`는 정상 연결에서 O, C, f의 실제 순서와 확인 후 정산을 검증한다. |
| B-N6 | `an_unreadable_serial_can_block_identity_but_known_mismatches_and_absent_serials_cannot`가 확인 못한 시리얼을 제외해 보이는 후보 하나를 여는 변이와, 실제로 다른 장비를 모호한 후보로 세는 변이를 잡는다. |

4단계 병합 관문의 M1은 `e8d0a0cb810d37bab627c4e2e9d624fe297b38a2`에서 따로 고쳤다. Windows 이름 변경 요청의 UTF-16 종단이 버퍼 경계 밖에 놓이는 실패를 경로 길이와 정렬로 재현하고 원본 기록·첨부·충돌 대상의 보존을 검사했다. 실장비 안전 도달 및 실제 화면은 소유자 확인 필요다. 저장 계획 전 버스 열기에서 역할·끝점·채널을 하나로 식별할 수 없으면 미확인 상태를 유지한다.



### 수정 회차(판정 77절)

| 지적 | 시험 또는 문서 수정 | 잡는 변이와 근거 |
|---|---|---|
| A-F6 | `incomplete_or_unresolvable_wiring_refuses_connect_before_launch_or_lock` | 무효 배선에서 어댑터를 시작하거나 잠금을 얻는 변이 |
| B-F3 | `bel_is_a_framed_rejection_but_partial_or_unsolicited_bel_loses_association` | BEL을 정상 빈 ACK로 받는 변이 |
| B-F4 | `shipped_templates_and_demo_pass_against_the_product_driver_and_independent_simulator` | 입출력 HID 보고서의 ID·폭을 서로 바꾸는 변이 |
| B-F5 | `slcan_and_transport_constraints_refuse_each_independently_invalid_declaration` | 별개의 잘못된 선언 하나를 수용하는 변이 |
| B-F6 | 문서·표면 정리 | 호출자가 없던 수동 출력선 제어를 삭제했다. 기존 자동 제어선 계약은 유지한다. |
| B-F7 | `final_kernel_completion_preserves_the_count_when_cancel_races_a_blocking_read` | 취소 요청과 완료가 겹치면 실제 완료량을 0으로 바꾸는 변이 |
| B-F8 | 문서·표면 정리 | 장치 노드 시리얼의 속성 채움 여부는 실장비 미검증이다. 주입 목록과 Windows 실측을 구분했다. |
| B-F9 | `interleaved_can_frames_do_not_answer_the_safe_write_or_the_independent_readback` | 버스 프레임을 안전 지령 답 또는 되읽기 답으로 쓰는 변이 |
| B-F10 | 문서·표면 정리 | Win32 후보·메모리 전송·SLCAN의 실제 공개 표면과 검증 상태에 맞춰 계약을 정정했다. |
| B-F11 | 문서·표면 정리 | 추가한 Windows 기능 일곱의 목록과 쓰임을 리드에게 요청했다. |
| B-F12 | 문서·표면 정리 | 메모리에서 검사한 장비 상위 계층과 실제 Win32 경로의 검증 수준을 정정했다. |
| B-F13 | `an_id_only_report_stays_available_when_a_blocking_byte_read_cannot_produce_data` | ID만 있는 보고서를 바이트를 반환한 읽기로 처리하는 변이 |
| C-F1 | `bench_file_order_and_optional_observation_values_match_hand_bytes` | 계약의 벤치 입력 순서 또는 선택 관찰 필드가 바뀌는 변이 |
| C-F2 | `real_engine_and_simulator_match_the_control_and_record_references` | 기존 손 악수에 미협상 벤치 대상을 무조건 추가하는 변이 |
| C-F3 | `reference_exchanges_use_the_real_client_and_preserve_an_unconfirmed_close` | 참조 대화록에 적힌 요청과 실제 클라이언트의 순서·필드가 다른 변이 |
| C-F4 | `discovery_lists_accept_4096_and_refuse_4097_in_each_direction` | 후보 또는 진단의 4096·4097 경계가 이동하는 변이 |
| C-F5 | `safe_and_close_have_an_independent_slot_when_every_normal_reply_is_outstanding` | 일반 레인의 대기가 안전·닫기 전달을 막는 변이 |
| C-F6 | `the_session_refusal_preserves_its_stage_kind_and_detail` | 세션 거부 이유나 단계 원문 손실 |
| C-F7 | `inventory_returns_only_supplied_candidates_and_exposes_a_failed_driver_exit` | wire 메서드로 호출된 후보 조회가 상대에 닿지 않는 변이 |
| C-F12 | `conformance_stderr_reports_its_eight_mib_limit_and_partial_read_errors` | 8 MiB 뒤 잘라낸 바이트나 중간 읽기 실패를 정상 EOF로 처리하는 변이 |
| D-F1 | `each_approval_fact_uses_its_own_status_axis_and_unknown_values_keep_the_raw_word` | 검증 수준을 다른 상태 축으로 바꾸거나 미지 낱말을 지우는 변이 |
| D-F2 | `a_limit_without_device_protection_names_the_software_only_bound` | 보호 없는 한계를 장비 보호로 표시하는 변이 |
| D-F3 | `product_engine_evidence_is_painted_before_and_after_protection_readback` | 실제 엔진의 OVP·OCP 요청과 되읽기의 대상·값을 바꾸는 변이 |
| D-F4 | `a_refused_bench_run_keeps_the_armed_connection_for_a_human_close` | 낡거나 무장 안 된 실행 선택에 권한을 주는 변이 |
| D-F5 | `rendered_connection_device_and_unwired_channel_keep_their_origin_and_authority` | 끝 상태가 없는 채널의 미상을 지우는 변이 |
| D-F6 | `product_engine_evidence_is_painted_before_and_after_protection_readback` | 요청과 측정의 출처·원천·시계를 바꾸는 변이 |
| D-F8 | `both_system_path_windows_require_the_connected_bench_warning_and_default_to_cancel` | 취소 뒤 OS 대화상자가 열리는 변이 |
| D-F9 | `a_lost_engine_can_only_be_closed_after_reviewing_each_last_channel_state` | 통로 유실 후 채널별 둘째 확인 없이 닫거나 끝없이 닫기를 거부하는 변이 |
| D-F10 | `status_pickers_inspect_saved_inputs_and_changing_live_wiring_requires_a_human` | 실행 중 세 선택 동작 중 하나가 문맥 변경을 요청하는 변이 |
| D-F11 | `window_close_requires_a_fresh_closed_observation_for_every_channel_including_unwired_ones` | 미배선 채널의 마지막 불명 상태를 안전 확인으로 처리하는 변이 |
| D-F12 | `a_superseded_arm_answer_cannot_replace_safety_or_retry_a_lost_response` | 이전 관찰의 무장 상태를 지우거나 늦은 응답으로 갱신하는 변이 |
| D-F13 | `both_windows_route_safety_once_and_connected_close_waits_for_host_confirmation` | 엔진이 응답하기 전에 사용자의 안전 요청 및 대기 사유가 사라지는 변이 |
| D-F14 | `idle_countdown_uses_the_reported_clock_sample_and_never_declares_a_safe_state` | 엔진 표본과 화면 경과로 추정한 남은 시간에서 임의로 안전을 확정하는 변이 |
| D-F15 | `keyboard_reaches_device_exception_then_expiry_and_both_form_actions` | Tab·Enter·Escape로 장비별 예외·만료·취소·확인에 닿지 못하는 변이 |
| D-F16 | `an_unrecognized_refusal_stage_retains_the_original_word` | 미지 단계의 철자 누락. quantity_failures_retain_the_absent_or_unrecognized_unit은 단위 오류의 구별을 검사한다. |
| D-F18 | `bench_editor_changes_one_declared_value_and_only_save_changes_disk` | 무장 중 실제 벤치 편집기로 쓰면 문서나 디스크가 바뀌는 변이 |
| E-F4 | `idle_control_eof_drives_the_full_saved_plan_before_releasing_the_lock` | 되읽기 이전 잠금 해제. 심장박동과 지문 변경은 아래 교차 표의 별도 시험으로 판정한다. |
| E-F5 | `an_intermediate_read_deadline_leaves_the_process_and_the_next_reply_intact` | 중간 기한에서 자식 또는 일부 수신한 줄을 버리는 변이 |
| E-F6 | `advance_close_shutdown_and_methods_that_are_not_requests_of_the_host` | 시뮬레이터가 드라이버 전용 탐색을 받는 변이 |
| E-F7 | `only_human_approval_issues_a_pinned_permit_and_the_same_open_bench_checks_every_end` | 안전 요청과 닫기 답이 다른 연결 세대를 반환하는 변이 |
| E-F8 | 문서·표면 정리 | 시험 도구 계약에서 겹친 15절의 번호와 내부 참조를 바로잡았다. |

- **A-F1** 끝 안전 되읽기 응답을 보류한 루프백에서 기존 코드가 안전 요청 뒤에도 무장을 유지하는 결함을 재현했다. 세 위치의 `explicit_safety_during_end_readback_revokes_once`, `explicit_safety_during_run_revokes_once`, `explicit_safety_while_idle_revokes_once`가 safety_requested 원인, 채널 확인, 유지·허가·후속 실행 거부와 새 무장을 검사한다. 실행 중 두 사례에서 철회 사건 한 건과 추가 장비 지령이 없는 바이트 순서를 확인했다. (4bf4d892)

- **E-F3** `unconfirmed_close_keeps_the_adapter_plan_and_lock_until_its_eof_stop_finishes`는 제공하지 않는 되읽기 그룹 때문에 닫기를 거부한 살아 있는 어댑터에서 EOF의 STOP 답을 보류한다. 기존 코드의 STOP 두 번을 재현했다. 고친 뒤에는 한 번만 보내고 그 답 전까지 원래 프로세스와 잠금이 유지되며, 종료 뒤 잠금과 유휴 통전 기록부가 비어 있다. `a_wrong_safety_readback_refuses_to_close_and_keeps_the_outgoing_channel_unknown`은 재열기 실패로 첫 어댑터가 이미 종료된 경우를 별도로 검사한다. (744e32be)

- **E-F1** 유휴 세션의 후보 조회·연결·첫 계획 저장, 무장 시 건강·OVP·OCP·워치독의 열 교환, 유휴 안전과 닫기에 거절·무응답·답 전 종료·제어 EOF를 각각 넣었다. 무장 교환은 제품 호스트에서 40조합, 엔진의 기록 실패를 포함해 50조합을 검사한다. `arming_queries_health_and_writes_then_reads_each_protection_and_watchdog`는 독립 루프백의 원문과 답 차례를 검사한다. 건강 선언을 버리거나 보호 되읽기를 건너뛰면 실패한다. 위치별 개별 시험과 결함은 `docs/interfaces/safety-gate.md` 6절 첫 표에 있다. (25b6f6b7)
- **E-F2** 취소 뒤 성공 응답, 끝 안전 지령·되읽기 거절/기한, 재열기 실패, 잘못된 후보·허가 신원, 낡은 세대의 시작을 직접 넣었다. 다음 표의 시험들이 낡은 성공 응답을 안전 확인에 쓰거나, 잘못된 신원으로 허가를 발급하거나, 이전 세대의 실행을 열면 실패한다. (25b6f6b7)
- **A-F3** `interactive_run_faults_at_each_setup_body_cleanup_and_confirmation_check_the_next_arming`는 같은 벤치에서 선택한 실행의 준비·본문·암시적 해제·파일 정리·끝 안전 확인 각각에 결함을 넣고 다음 실행 권한까지 검사한다. 암시적 정리 도중 제어 상실 후에도 무장이 남던 결함을 고쳤다. `an_unwritable_live_record_drives_safety_without_a_tail_or_another_run`은 통전 의도 기록 후 파일 잠금으로 실제 후속 기록 쓰기를 거부한다. (25b6f6b7)

| 위치 | 입력·권한·소유권 결함 | 기한이나 늦은 관찰 | 저장·채널 확인 결함 |
|---|---|---|---|
| 후보·신원 판정 | `inventory_returns_only_supplied_candidates_and_exposes_a_failed_driver_exit` | 해당 없음(후보 단서는 시각으로 신원 승격하지 않음) | `an_unreadable_pin_and_a_wrong_identity_never_grant_or_send_a_power_call` |
| 장비 잠금 | `a_competing_connect_preserves_the_first_owners_lock_and_device` | 해당 없음(사용 중인 장비는 대기 없이 거부) | `connect_refusal_silence_exit_and_control_eof_never_install_a_plan_or_arm` |
| 무장 결정 | `identity_pack_and_permit_failures_cannot_start_protection_calls` | `first_test_start_observes_the_deadline_from_arm_completion` | `unreadable_protection_and_unverified_safety_need_independent_approvals` |
| 선택 세대·저장본 지문 | `only_human_approval_issues_a_pinned_permit_and_the_same_open_bench_checks_every_end` | `idle_bench_binds_its_actual_roles_before_test_selection_and_deadline_fences_start` | `a_refused_bench_run_keeps_the_armed_connection_for_a_human_close` |
| 무장 유지와 유휴 통로 유실 | `explicit_safety_while_idle_revokes_once` | `keep_armed_extends_the_pre_start_deadline_until_its_new_boundary` · `idle_heartbeat_loss_drives_the_full_saved_plan_before_releasing_the_lock` | `idle_control_eof_drives_the_full_saved_plan_before_releasing_the_lock` |
| 실행 중 사용자 안전 요청 | `explicit_safety_during_run_revokes_once` | `a_body_reply_delivered_after_cancel_cannot_confirm_safety_or_rearm_the_session` | `an_unwritable_live_record_drives_safety_without_a_tail_or_another_run` |
| 끝 안전 중 사용자 요청 | `explicit_safety_during_end_readback_revokes_once` | `a_late_safe_confirmation_after_host_replacement_cannot_close_the_new_connection` | `cancel_reopen_and_restoring_the_plan_fail_on_the_affected_connection_only` |
| 닫기·배선 변경 | `switching_wiring_requires_current_confirmation_of_each_wired_channel` | `a_late_safe_confirmation_after_host_replacement_cannot_close_the_new_connection` | `unconfirmed_close_keeps_the_adapter_plan_and_lock_until_its_eof_stop_finishes` |
| 무인 허가 발급 | `an_unreadable_pin_and_a_wrong_identity_never_grant_or_send_a_power_call` · `changed_idle_limit_revokes_the_open_arming_without_issuing_a_grant` | `issuing_a_permit_binds_only_a_fresh_human_approval_and_every_live_power_role` | `a_busy_permit_transaction_produces_no_grant_and_writes_no_device_bytes` |
| EOF 관찰 경합 | 해당 없음(EOF 뒤에 호스트가 새 장비 명령을 보내지 않음) | `delayed_eof_consumer_keeps_all_eight_frames_and_nine_diagnostic_lines_in_both_pipe_orders` | `ascii_and_hex_eof_finish_all_eight_channels_with_the_observer_paused_until_exit` |

- **B-F1** `a_pending_zero_length_wait_is_not_a_hid_io_fault`는 0 ms에서 ERROR_IO_INCOMPLETE를 그대로 I/O 오류로 분류하는 변이를 잡는다. 양의 대기와 다른 오류도 구분한다. Win32 실장비 미검증. (701d0e5f)
- **B-F2** `unrelated_unaddressable_and_malformed_interfaces_preserve_unique_and_ambiguous_matches`는 불완전한 행 및 잘못된 선택 속성 사이에 일치하는 행을 0·1·2개 넣는다. 한 행 전체나 열거 전체를 조기 종료하거나 중복을 하나로 고르면 실패한다. `inventory_returns_only_supplied_candidates_and_exposes_a_failed_driver_exit`는 제품 호스트가 잘못된 주소 원문을 보존하고 요청과 같은 종류의 유효 주소만 반환하는지 검사한다. `wizard_saves_only_declared_limits_and_stable_wiring_after_read_only_discovery`는 이 후보와 진단이 함께 보이는지 검사한다. (701d0e5f)

- **77-14** 시뮬레이터·어댑터의 전체 바이트 단언은 유한 stderr 수집을 사용하고, 실시간 사건이 필요한 시험은 받은 바이트의 위치와 종료 후 누적 손실을 함께 검사한다. 직접 감독한 파이프의 전체 바이트 단언은 유지했다. (e73c6dd4)

- **A-F2** 고침. 앞 실행이 연 구독의 늦은 사건은 호스트가 크레디트와 수신 수만 계산한다. 같은 연결에서 스트림을 요청하는 다음 선택은 기록에 거부를 남긴다. 새 구독이 필요하면 닫고 다시 연결해 무장한다. 수준 읽기만 하는 다음 선택은 허용한다. `retired_alarm_messages_never_reach_idle_or_the_next_selected_record`는 첫 구독·장벽·실행 종료 뒤 유휴 중과 새 읽기 직전의 두 ALARM 사건을 실제 상대에서 보내고 기록·거부·크레디트·장비 바이트를 단언한다. 옛 사건을 다음 실행에 넣거나 이미 사용한 구독 번호를 재사용하는 변이를 잡는다. (7218e6e2)

- **C-F2 C-F5 C-F6 C-F7** C-F2는 기존 초기화 요청·응답을 제품에서 그대로 재생하고 벤치 대상은 명시한 클라이언트에만 알린다. C-F5는 각본 프로세스에 정상 레인 한도까지 요청을 쌓아 별도 안전·닫기 전달을 확인하며, 원격 오류, EOF, 판 건너뜀, 판 없는 사건, 미협상 거부를 확인한다. C-F6은 세션에서 거부한 선택의 기록을 여섯 이유로 구분하고 손 바이트와 실제 스트림 재선택 거부 기록을 검사한다. C-F7은 장비 탐색 이름을 wire의 메서드 표에서 읽는다. 77.14 후속으로 엔진 클라이언트의 진단 시험도 마지막 RPC 손실을 계수한다. (128eebee)

- **D-F9 D-F11** D-F9 창 닫기 직후 상대가 종료 17로 사라지는 시험과 셸·station 시험을 추가했다. 미배선·상태 누락·이전 관찰을 포함해 채널 하나라도 확인되지 않으면 둘째 확인에서 취소에 초점이 간다. 취소 뒤 다시 닫아 수락하면 기존 문서 저장 절차로 가며 사라진 상대에게 요청을 또 보내지 않는다. D-F11 채널별 지령·확인·실패·미상과 원래 이유를 보존한다. 기존 양쪽 창 시험은 확인 읽기 실패 후 취소와 모든 채널 확인 뒤 닫기를 별도로 검증한다. (625ff9ed)

- **C-F1 C-F3 C-F4** C-F1 방향·종류·칸, 필수/선택 멤버 순서, 상태 4개 표, 오류와 세대 0·시계 단위를 명시했다. C-F3 실제 클라이언트와 상주 앱이 보낸 모든 요청을 손 바이트와 대조했다. 실제 호스트에서 연결 전 허가 오류와 실제 드라이버 조회 경로의 탐색 악수·후보 몸도 대조했다. C-F4 손 바이트 시험은 두 증거값의 뒤바뀜, 허가·지문·입력 경로 손실, 상태 철자 변경, 세대 누락/잉여, 후보·진단 4,096/4,097 경계의 변이를 잡는다. 기록에서 관찰을 만드는 함수는 CLI가 소유하고 wire는 본문을 읽고 쓴다. (4e5477fe)

- **C-F8** wire 12·24·25절에서 과거 동결 범위와 현재 메서드·대상 표를 구분했다. `control_methods_and_targets_are_fixed_and_independent`가 현재 철자 목록의 누락과 순서 변경을 잡는다. (4e5477fe)
- **C-F9** 기존 문법으로 읽는 4단계 제어 대화록은 모두 `hbs-transcript 1`이다. `reference_exchanges_use_the_real_client_and_preserve_an_unconfirmed_close`가 이 문법의 손 대화록을 각본 상대 및 실제 클라이언트에서 재생한다. (4e5477fe)
- **C-F10** `bench.changed`의 필수 판 번호와 최신 판 하나로 합치는 규칙을 계약에 적었다. `unnegotiated_bench_calls_never_reach_the_peer_and_notices_require_a_revision`이 판 없는 알림을 허용하는 변이를 잡는다. `an_idle_deadline_and_its_sample_are_optional_together_and_survive_the_control_body`는 시각 한 짝 누락이 읽기 필드 오류인지 검사한다. (4e5477fe)
- **C-F11** `only_the_listed_control_fields_change_and_all_other_bytes_stay`는 사전 점검·연결의 벤치 경로와 프로필 사슬의 경로만 가린다. 이웃 필드·다이제스트까지 가리거나 부모 프로필 경로가 노출되면 실패한다. (4e5477fe)

- **B-F3 B-F9** B-F3 제품 드라이버와 메모리 터널에서 독립 BEL은 거부·원문 로그, 부분 BEL은 결과 모름·원문·이후 일반 교환 거부, 유휴 BEL은 원문과 함께 연결 오염으로 관찰했다. B-F9 버스 프레임은 일치하는 두 구독에 각각 보내고, 구독 없는 RTR은 건수와 원문을 남긴다. 두 번째 시험은 안전 쓰기의 확인과 독립 상태 되읽기 사이에 손 프레임을 섞어 두 응답의 연관을 확인한다. (3d7bf5f6)

- **D-F4 D-F8 D-F10** D-F4 상주 세션 실행 설정에서 무장 안 됨·낡음·고른 파일 변경·다른 벤치/프로필·요청 대기가 실행을 막고 신선한 같은 세대만 허용한다. 무장 안 됨의 유지는 꺼진다. D-F8 두 경로 창의 실제 명령에서 경고가 열리고 기본 취소는 OS 선택을 부르지 않으며 수락만 해당 창을 부르는지 시험했다. 명령을 처리하던 주 창의 중복 갱신으로 경고가 사라지는 제품 결함을 고쳤다. D-F10 상태 표시줄에서 DUT 변경 후 기존 분석과 사전 점검이 낡아지며, 실행 중 세 선택 동작이 모두 사건을 내지 않는다. 낡은 점검은 새 연결의 허가에 쓸 수 없다. (ce953bec)

- **B-F3 77-11** can@1은 표준 송수신과 extended 그룹을 구분한다. slcan 식별자 코덱 시험은 작은 확장 ID의 축약·표준 범위 초과를 잡는다. safe_only_skips_bus_on_and_open_refusal_preserves_the_controller_byte는 탐침·안전 열기에서 O가 나가거나 BEL 거부·불명 응답 원문이 사라지는 변이를 잡는다. shipped_templates_and_demo_pass_against_the_product_driver_and_independent_simulator는 닫힌 상대에서 정상 열기를 누락하거나 표준·확장 흐름을 섞는 변이를 잡는다. std 0.4.0만 현재 제품 해시이며 이전 기준 바이트는 동결 fixture에서 검사한다. (bb42a0c6)

- **D-F1 D-F2 D-F3 D-F5 D-F6** 무장 전후의 각 근거에 대상·값·출처·원천·시계를 붙였다. product_engine_evidence_is_painted_before_and_after_protection_readback 시험은 제품 엔진과 배포 드라이버를 줄 단위 루프백 상대에 연결하고 GPUI 시험 플랫폼에 그려진 보호 요청과 되읽기를 각각 확인한다. each_approval_fact_uses_its_own_status_axis와 a_limit_without_device_protection_names_the_software_only_bound는 사실별 검증 수준과 소프트웨어 한계 이름의 누락을 잡는다. 패널 시험은 연결 장비와 미배선 채널의 원천·권한을 따로 확인한다. (b91fdc8a)

- **D-F7** 설정 메뉴가 드라이버를 제공하는 팩과 허용 상태를 표시하고, 편집기의 장비별 드라이버 행이 이 정보를 보존한다. wizard_saves_only_declared_limits_and_stable_wiring_after_read_only_discovery는 같은 프로젝트 팩이 허용되기 전에는 선택되지 않고 정확한 digest를 허용한 뒤에만 문서를 저장할 수 있는지 검사한다. verification_is_read_only_from_the_explicit_closed_declaration은 주석에서 검증 수준을 추론하거나 미지 선언을 허용하는 변이를 잡는다. 일곱 배포 팩의 판과 손 기준 digest를 갱신했다. (c926a2e0)

- **A-F4 A-F5 A-F6** A-F4는 발급과 사용 때 공급 역할에 연결된 장비의 워치독과 되읽기를 검사한다. a_confirmed_watchdog_only_covers_the_supply_on_its_own_device는 다른 장비의 확인 결과를 빌리는 변이를 잡는다. 장비별 사람 예외가 필요한 경우의 발급 거부와 UTC 86,400초의 양쪽 경계도 검사한다. A-F5는 기록 쓰기 실패 후 마지막 관찰에서 세션 종료와 안전 미확인을 함께 보인다. an_unwritable_live_record_drives_safety_without_a_tail_or_another_run은 종료 플래그 유실을 잡는다. A-F6은 배선 누락·중복·없는 장비로 연결을 요청하고, 독립 상대의 시작 일지와 잠금이 없으며 거부 원인이 맞는지 검사한다. (ba03b386)

- **B-F4 B-F5 B-F6 B-F7 B-F8 B-F10 B-F11 B-F12 B-F13** B-F4는 제품 드라이버와 독립 바이트 상대를 입력 ID 4·3바이트, 출력 ID 1·8바이트로 연결해 방향 교환을 잡는다. B-F5는 각 SLCAN·serial·HID 선언 규칙을 하나씩 위반해 거부 사유를 대조한다. B-F6은 호출자가 없는 수동 시리얼 출력선 제어를 제거했다. B-F7은 Win32의 blocking·available 대기에서 취소와 완료가 겹쳐도 실제 완료 바이트를 돌려준다. final_kernel_completion_preserves_the_count_when_cancel_races_a_blocking_read는 완전한 8바이트가 Timeout이 되거나 취소된 부분 진행량이 지워지는 변이를 잡는다. B-F8은 USB 시리얼 주소의 확인 범위를 계약과 후보 화면에 밝혔다. B-F10은 일곱 템플릿과 Win32 층의 확인 범위를 명시했다. B-F11은 windows 기능 일곱을 리드에게 보고하며 B-F12는 보고서의 검증 수준을 바로잡았다. B-F13은 ID뿐인 입력에서 blocking 바이트 읽기 거부와 원 보고서 보존을 단언한다. (74e1b767)

- **C-F12 E-F4 E-F5 E-F6 E-F7 E-F8** C-F12는 적합성 stderr를 정확히 8 MiB까지 온전히 읽고 그 다음 바이트와 중간 I/O 오류의 원문을 보존하는지 검사한다. E-F4는 장비의 안전 확인 응답을 보류하고 잠금 유지와 엔진의 EOF·심장박동 만료·지문 변경 원인을 따로 단언한다. E-F5의 an_intermediate_read_deadline_leaves_the_process_and_the_next_reply_intact는 첫 조각을 받은 뒤 기한을 끝내 다음 읽기가 같은 줄을 완성하는지 검사한다. E-F6은 시뮬레이터의 탐색 거부, E-F7은 안전·닫기 응답의 세대 일치, E-F8은 testkit 문서의 중복 절 번호를 바로잡았다. (c7e88c50)

- **D-F12 D-F13 D-F14 D-F15 D-F16 D-F17 D-F18** D-F12·13은 낡은 관찰의 마지막 상태, 사용자가 보낸 안전 요청과 엔진의 응답을 따로 보인다. D-F14는 같은 벤치에서 받은 시계 샘플로 마지막 유휴 시각을 계산한다. D-F15는 기본 취소와 글자 입력·Tab 순서·Escape를 실제 GPUI 시험 입력으로 검사한다. D-F16은 알려진 값과 거부에 표시 글을 쓰고 미지의 단계와 진단에는 원문을 보존한다. D-F17의 시험별 변이는 아래에 적었다. D-F18은 무장 중 편집 요청을 실제 패널에서 눌러 저장과 허용 요청이 나가지 않음을 검증한다. (f0f2c3d7)

- **D-F17** `bench_progress_paints_only_its_own_stage`는 벤치 실행을 시뮬레이션 실행으로 그리는 변이를 잡는다. `history_keeps_read_errors_targets_and_the_stage_that_refused_each_run`는 이력에서 거부 단계나 읽기 오류를 지우는 변이를 잡는다. `recorded_evidence_channels_history_and_actual_stage_survive_presentation`는 기록 출처·채널·거부 단계를 현재 선택으로 덮는 변이를 잡는다. `the_box_draws_its_answers_and_marks_the_initial_one_once_focused`는 모달의 내용을 답 아래에 그리거나 처음 초점을 확인으로 보내는 변이를 잡는다.

### 4단계 구현

벤치 세션의 수명과 안전 관문, 저장본에서 여는 벤치·DUT 편집, 무장·허가 발급·안전 요청·닫기, 장비 없는 첫 실행을 제품 경로에 연결했다. 메모리·각본·루프백 상대로 시리얼·HID 상위 계층, 후보 선택, SLCAN, 기술 파일 7종 및 데모를 검증했다. Win32 COM·HID 열기와 전송, SetupAPI에 의한 실제 후보 열거·재연결은 실장비 미검증이다. 장비 없이 닫을 수 있는 수용과 소유자가 확인할 항목은 다음과 같다.

## 수용 기준별 근거

| 수용 기준 | 판정과 직접 근거 |
|---|---|
| ACC-4.1 | 창 없는 자동 경로 통과. `arm_preview_uses_the_actual_stored_budget_and_guard_values_without_committing_an_approval`, `independent_device_choices_and_cancel_never_send_arming_for_an_unreviewed_device` 및 `only_human_approval_issues_a_pinned_permit_and_the_same_open_bench_checks_every_end`가 같은 입력의 미확인 보호·사람 승인·엔진 허가·실제 안전 되읽기를 대조한다. `both_windows_route_safety_once_and_connected_close_waits_for_host_confirmation`는 두 창의 안전 키, 실패 시 창 유지, 취소, 확인 완료 뒤 닫기를 검사한다. |
| ACC-4.2 | 자동 통과. `welcome_creates_a_benchless_example_and_runs_it_to_a_simulated_result`가 처음 그린 예제 단추에서 시작하여 실제 hbs.exe 및 hbs-sim.exe를 거쳐 채운 실행 기록과 표시된 원천·판정을 확인한다. |
| ACC-4.3 | 자동 몫 통과. `hand_reports_keep_ids_and_nuls_and_refuse_short_long_or_wrong_id_reports`, `slcan_close_ack_readback_and_passive_stream_have_distinct_wire_meanings`, `inventory_returns_only_supplied_candidates_and_exposes_a_failed_driver_exit`, `shipped_templates_and_demo_pass_against_the_product_driver_and_independent_simulator`가 바이트·후보·독립 모델·EOF를 검사한다. Windows 장비·포트 및 실제 장비의 신원·정격·안전은 실장비 미검증. |
| ACC-4.4 및 이월 ACC-3.15 | 소유자 확인 필요(장비 없음). 읽기 전용 탐침 → DUT를 분리한 동작 탐침 → 첫 무장 실행 순서다. |
| ACC-4.5 | 소유자 확인 필요. 환영 화면, 벤치·DUT 편집, 탐색·배선, 장비별 무장·허가 대화상자, 주 창·설정 창의 포커스·안전 키·닫기와 시스템 대화상자의 한계 안내를 확인한다. |

## 설계 결정과 이유

- 엔진이 장비 잠금, 연결 세대, 안전 지문·계획 판, 허가와 유휴 만료를 소유한다. UI는 읽어 본 저장본과 명시적 승인을 전달한다. 응답 유실이나 늦은 이전 관찰로 장비의 끝 상태를 채우지 않는다.
- 데이터 값과 주석까지 포함하는 실행 입력 해시와 안전 조건의 지문은 따로 검사한다. 비안전 변수 변경으로 승인까지 잃는 문제와 안전 한계가 바뀌고도 같은 허가를 쓰는 문제를 각각 시험했다.
- 판정 45에 따라 장비 하나가 계획 판 하나와 신원·잠금을 갖는다. 계획 항목·장비 응답·독립 복구·정산은 끝점과 채널을 함께 사용한다. 한 역할의 확인을 같은 채널명의 다른 끝점으로 전달할 수 없다.
- 나가는 배선의 모든 역할에서 같은 세대의 안전 확인이 있어야 묻지 않고 전환한다. 배선 없는 채널은 여전히 보인다. 안전 키는 글자 칸과 모달의 초점보다 먼저 적용하며, 창은 엔진이 보고한 채널 결과를 기다린다.
- 4단계 관문 위치별 결함, 해당 시험과 관찰 범위는 `docs/interfaces/safety-gate.md` 6절에 있다. 시험 장치가 안전 응답을 기다리는 동안에도 500ms 주기의 심장박동을 보내게 해 제어 통로 유실 시험과 잘못된 안전 되읽기 시험을 독립시켰다. `an_intermediate_read_deadline_leaves_the_process_and_the_next_reply_intact`는 중간 읽기 기한이 자식을 종료하거나 다음 줄을 잃는 변이를 잡는다.

## 판정 75.5 · ASCII·HEX 릴레이의 EOF 간헐 유실

원인은 제품에 포함된 적합성 실행기의 수신 경로에 있었다. 예전 실행기는 자식 stdout의 장비 메시지와 stderr 진단 조각을 정상 사건 큐 16칸에 함께 넣었다. 관찰자가 잠시 뒤처지고 여덟 채널의 안전 쓰기와 아홉 줄의 진단이 겹치면, 두 파이프의 읽기 순서에 따라 다음 두 결과가 발생했다.

| 읽기 순서 | 수정 전 결과 | 독립 수집 결과 |
|---|---|---|
| 장비 메시지 8개 → 진단 9개 | 장비 메시지 8개, 진단 7줄이 남고 마지막 두 줄의 바이트 수가 StderrDropped에 기록된다. 진단은 마지막 정상 칸을 쓸 수 없다. | 메시지 8개와 진단 9줄의 원문 전부 |
| 진단 9개 → 장비 메시지 8개 | 진단은 전부 남는다. 여덟 번째 메시지 원문이 QueueFull에 기록되고 연결이 끝난다. | 메시지 8개와 진단 9줄의 원문 전부 |

당시 적합성 오류 문구는 사건 유실과 stderr 유실을 구분하지 않았다. 과거 개별 실패의 두 독자 스케줄은 남아 있지 않다. S3-X의 QueueFull 기록과 S4 진행 표의 EOF 관찰 유실이 생길 수 있는 두 순서를 같은 큐 구현과 생산자 코드에서 고정했다.

수정은 9670b527의 적합성 전용 유한 stderr 수집과 110861eb의 종료 원인·완전성 검사다. 엄격 장비 메시지는 기존 큐로 받는다. 적합성 실행기는 마지막으로 저장한 계획과 각 진단의 순번·동작·지령 여부, 끝 줄, 터널의 실제 바이트와 순서, 독립 쌍둥이의 되읽기 및 자식의 종료를 각각 검사한다. 한도 초과나 비정상 종료 원인은 실패로 남긴다.

| 시험 | 잡는 변이 |
|---|---|
| `delayed_eof_consumer_keeps_all_eight_frames_and_nine_diagnostic_lines_in_both_pipe_orders` | 실제 RPC 분류기와 stderr 독자에 두 수신 순서를 강제한다. 공유 큐의 양쪽 실패와 보존 바이트 수, 넘친 마지막 메시지 원문을 확인한다. 분리 경로에서 한 조각이라도 유실되면 실패한다. |
| `ascii_and_hex_eof_finish_all_eight_channels_with_the_observer_paused_until_exit` | 실제 표준 드라이버에 ASCII·HEX 각각 유휴 또는 읽기 응답 보류 중 EOF를 준다. 독립 감독자가 두 파이프를 회수한 뒤 손 fixture의 여덟 채널 안전 바이트·차례·횟수, 여덟 지령 진단과 끝 줄, 종료 0을 대조한다. 이전 계획의 순서 사용, 채널 생략·중복, 진단만 출력하는 변이를 잡는다. |
| `only_ordered_complete_command_evidence_accepts_eof_with_exit_zero` | 종료 0에서도 진단 한 줄 생략, 항목 역전, 미지령, 끝 줄 생략·중복·미완성, 빈 계획 표시 생략을 거부한다. |
| `shipped_templates_and_demo_pass_against_the_product_driver_and_independent_simulator` | 실린 템플릿과 데모를 제품 드라이버 및 독립 시뮬레이터에 연결한다. EOF 바이트, 지령 진단 또는 상대의 마지막 상태가 맞지 않으면 SafetyEof 검증이 실패한다. |

네 가지 릴레이 실행 모두 저장된 순서의 안전 바이트 여덟 개를 각각 한 번 기록했다. 이 시험에서 확인한 결함은 적합성 실행기가 이미 출력된 증거를 잃은 것이었다. 실장비 미검증. 물리 채널의 끝 상태는 소유자 확인 필요(장비 없음).

## 판정 75.4 · 벤치 세션과 엔진의 허가 발급

7c18172d는 승인 시각, 현재 유휴 무장, 명시한 장비별 예외, 안전 지문을 검사한다. 저장소 발급 연산은 기존 허가를 덮어쓰지 않는다. 701d386c의 실제 표준입출력 제어 시험은 별도 머신 저장소와 감독된 루프백 상대, 제품 표준 드라이버를 사용한다.

| 시험 | 실패시킬 변이 |
|---|---|
| only_human_approval_issues_a_pinned_permit_and_the_same_open_bench_checks_every_end | 무장 전 발급, 다른 지문 승인, 워치독 없는 무인 실행의 암묵적 허가, 확인하지 않은 테스트 지문, 안전 확인 전에 닫기. 첫 허가의 실제 신원과 만료, 실행 머리·꼬리·종료, 두 번째 허가의 묶음 지문, 안전 요청 뒤 열린 잠금과 닫은 뒤 빈 잠금을 본다. |
| idle_control_eof_drives_the_full_saved_plan_before_releasing_the_lock | 실행 사이 제어 EOF가 안전 쓰기·확인 읽기를 생략하거나 잠금을 그대로 둔다. |
| idle_heartbeat_loss_drives_the_full_saved_plan_before_releasing_the_lock | 제어 입력을 열어 두었는데 심장박동 만료가 장비 연결을 닫지 않는다. 독립 상대의 종료 사건과 바이트를 기다린다. |
| changed_idle_limit_revokes_the_open_arming_without_issuing_a_grant | 저장한 DUT의 유휴 한계가 달라져도 허가를 쓰거나 확인까지 잠금을 유지하지 않는다. |
| inventory_returns_only_supplied_candidates_and_exposes_a_failed_driver_exit | 빈 목록을 오류로 바꾸거나 주소·없는 제조사를 만들어 내거나 비정상 종료를 성공으로 보인다. 각본 드라이버가 초기화와 목록 요청만 받았고 잠금이 없었는지 검사한다. |

루프백 상대가 기록한 줄은 ID?, START, STOP, STOP, STATE?, STOP, STATE?, STOP, STATE? 순서다. 테스트의 정상 정리, 명시적 안전 요청, 정상 닫기의 세 확인을 각각 단언한다. 실행 뒤에도 실제 열린 역할을 보관하도록 엔진을 수정했다. 실장비 미검증. 대화상자와 주 창·설정 창의 동작은 S4-G4·G7에서 확인했다.

ec84fcad에서 안전 조건과 실행 입력을 나누어 고쳤다. 앞선 701d386c는 주석만 바뀌어도 승인을 철회했다. 같은 허가 시험은 이제 변수와 벤치 주석을 고치고, 이전 사슬의 실행 거부를 본 뒤 새 변수로 반복한 제품 드라이버 호출의 실제 바이트와 허가의 지문을 확인한다. 유휴 한계가 바뀐 경우에는 안전 지문 철회, 확인 후에도 재연결 전 재무장 거부, 허가 파일 없음과 실제 안전 순서를 확인한다.

## 실행 결과와 벤치 편집

97c23040은 실행 중 사용한 대상, 접힌 기록의 원천, 역할별 검증과 채널별 끝 상태를 실행·이력·결과의 창 없는 시험에서 대조했다. 6ae9cf4e는 레지스트리의 설정 스키마와 문서 판을 같은 편집에 고정했다.

| 시험 | 잡는 변이 |
|---|---|
| `written_default_missing_and_unknown_remain_separate_and_only_one_token_changes` | 명시값·드라이버 기본값·없는 값·미선언 원문 혼동, 범위를 벗어난 정수 및 단위가 붙은 정수 허용, 다른 키나 주석까지 다시 쓰기, 되돌리기 뒤 바이트 차이. |
| `unwired_and_unmatched_channels_survive_and_collapsed_ids_do_not_depend_on_position` | 접속점 앞에 행을 추가한 뒤 다른 장비가 접히거나, 모르는 장비·배선 없는 채널·나이를 임의 값으로 표시하는 경우. |

## 무장 전 확인과 벤치 설정

e9c16660에서 벤치 후보의 탐색 힌트, 사용자가 입력한 기대 신원, 연결 시 관찰한 실제 신원을 구분했다. 무장과 무인 허가 대화상자의 기본 선택 및 Esc는 취소다. 허가는 검토 당시의 지문·장비별 선택·UTC 만료를 호스트에 전달한다. 두 문서 저장은 한쪽에 파일이 이미 있으면 두 쓰기를 모두 보류한다. 저장 실패 뒤 다시 시도한 파일은 저장 직전의 문서 판도 대조한다.

| 시험 | 잡는 변이 |
|---|---|
| `rendered_connection_device_and_unwired_channel_keep_their_origin_and_authority` | 배선 없는 행 누락, 과거 연결의 관찰을 현재 권한으로 사용, 미무장 상태에서 허가 단추 활성화. |
| `bench_editor_changes_one_declared_value_and_only_save_changes_disk` | 드라이버가 정한 범위를 보이지 않거나, 알려지지 않은 필드를 지우거나, 행동 취소 뒤 원문 또는 저장 전 디스크가 달라짐. |
| `arm_preview_uses_the_actual_stored_budget_and_guard_values_without_committing_an_approval` | 보호 요청과 실제 기한이 엔진 값과 다르거나 확인용 읽기가 장비 승인으로 남음. |
| `independent_device_choices_and_cancel_never_send_arming_for_an_unreviewed_device` | 장비별 예외 전파, 취소 시 무장 요청 발송, 초기 초점이 승인에 놓임. |
| `permit_requires_an_expiry_keeps_the_watchdog_exception_explicit_and_rejects_stale_review` | 만료 없는 발급, 워치독 예외 자동 선택, 이미 변경된 검토 판으로 발급. |
| `wizard_saves_only_declared_limits_and_stable_wiring_after_read_only_discovery` | 탐색에서 장비 열기, 기대 신원 대신 후보 시리얼 쓰기, 역할이나 한계의 다른 값 쓰기. |
| `an_existing_bench_prevents_both_setup_writes_and_preserves_its_bytes` | 충돌시 DUT만 만들거나 기존 벤치 덮어쓰기, 명시적 재시도에서 새 DUT 초안과 저장 예정 내용을 잃음. |

## DUT 편집과 환영 시나리오

| 시험 | 잡는 변이 |
|---|---|
| `dut_editor_compares_saved_values_and_rechecks_bench_authority_at_edit_and_save` | 상위 레일을 하위 문서에 쓰거나 역할 바인딩을 누락함. 단위 없는 값 또는 차원이 다른 수량을 받아들임. 고친 수량의 저장값과 편집값을 뒤집거나, 선택 후 무장된 칸을 편집·저장함. 시험은 실제 문서 바이트와 상위 파일을 함께 비교한다. |
| `welcome_creates_a_benchless_example_and_runs_it_to_a_simulated_result` | 첫 단추의 초기 초점 유실, 벤치 파일 의존, DUT 및 대상 선택 누락, 진입 후 실제 엔진 실행 생략, 기록과 결과 화면의 상이한 실행 폴더·판정·원천. 처음 그린 버튼에서 시작해 가상 UART의 READY를 기다리고 실제 OS 종료 코드와 기록을 확인한다. |
| `the_welcome_project_refuses_an_existing_destination_without_changing_edited_files` | 예제를 다시 열면서 사용자가 수정한 프로젝트를 덮어씀. |

ACC-4.2의 자동 시험은 d5943724에서 통과했다. 설치 경로에 기록을 쓰지 않도록 예제 원본 네 개를 포함하고 선택한 폴더 아래 새 프로젝트를 만든다. 화면은 소유자 확인 필요.

### 무장 유휴 시각의 전달

a05ed187에서 엔진이 실제 보유한 유휴 기한과 같은 벤치 시계의 관측 시각을 한 쌍으로 전달한다. 두 값이 없으면 시간이 알려지지 않았다고 표시한다. `an_idle_deadline_and_its_sample_are_optional_together_and_survive_the_control_body`는 한 값만 수신하고도 수락하는 변이를 잡는다. `an_unrelated_revision_cannot_restart_an_idle_clock_and_closing_removes_it`는 무관한 사건으로 남은 시간이 다시 늘어나는 변이를, `idle_countdown_uses_the_reported_clock_sample_and_never_declares_a_safe_state`는 0에서 확인 없이 상태가 안전으로 바뀌는 변이를 잡는다. `only_human_approval_issues_a_pinned_permit_and_the_same_open_bench_checks_every_end`에서 제품 엔진의 벤치 관측 시각보다 늦으며 유휴 상한을 넘지 않는 기한도 확인한다.

## 추가 시험별 변이

| 시험 | 실패해야 할 변경 |
|---|---|
| `driver_discovery_crosses_the_process_without_opening_a_device_or_registering_safety` | 조회만으로 장비를 열거나 안전 계획을 등록함. |
| `usb_identities_keep_their_transport_and_serial_and_locations_stay_exact`, `explicit_usb_properties_are_required_and_location_selects_the_same_interface`, `exactly_one_matching_transport_and_location_is_required_before_open` | 서로 다른 전송의 시리얼을 같은 것으로 계산함, 명시하지 않은 USB 속성을 채움, 위치가 다른 후보나 중복 후보를 열기로 선택함. |
| `hid_declarations_pin_both_layouts_before_any_report_is_opened`, `hand_reports_keep_ids_and_nuls_and_refuse_short_long_or_wrong_id_reports` | 기술 파일의 배치에 필수 ID 또는 길이가 없어도 열기를 허용함, ID·NUL을 자름, 길이가 다르거나 ID가 다른 보고서를 받음. |
| `one_failed_packet_is_never_split_or_resent_and_invalid_input_keeps_original_bytes`, `byte_reads_share_one_validated_report_and_id_only_progress_is_visible`, `tunnel_preserves_each_malformed_packet_and_both_directional_layouts` | 실패한 HID 쓰기를 나누어 재전송함, 읽기마다 다음 보고서를 먹음, ID만 있는 진행 또는 잘못된 패킷 원문을 버림. |
| `slcan_wire_cases_bind_actual_ids_lengths_and_octets_and_refuse_each_bad_frame`, `slcan_close_ack_readback_and_passive_stream_have_distinct_wire_meanings` | CAN 식별자·길이·데이터가 잘못 맞거나 손상된 프레임을 허용함, 닫기 ACK를 측정 되읽기로 승격하거나 수동 스트림이 명령을 전송함. |
| `bounded_device_stderr_capture_preserves_a_burst_without_consuming_event_slots` | 진단 홍수가 정상 사건 큐를 점유하거나 유한 수집의 누락을 숨김. |
| `idle_bench_binds_its_actual_roles_before_test_selection_and_deadline_fences_start`, `continuing_on_the_same_open_bench_requires_a_direct_confirmed_channel_end` | 열린 역할과 다른 테스트를 미리 결합함, 유휴 기한 경계에서 시작함, 안전 되읽기 실패 뒤 같은 무장으로 재실행함. |
| `issuing_a_permit_binds_only_a_fresh_human_approval_and_every_live_power_role`, `competing_issuers_cannot_overwrite_the_first_permits_expiry_or_watchdog_approval` | 기한 경과·지문 변경·워치독 없는 전원 역할에 허가를 발급함, 같은 이름의 동시 발급으로 먼저 쓴 만료·예외를 덮어씀. |
| `a_connected_close_waits_for_the_exact_safe_session_and_then_for_documents`, `four_axes_match_the_independent_display_vocabulary_and_preserve_unknown_values` | 다른 세대의 안전 보고로 창을 닫음, 문서 저장 결정을 생략함, 단계·위치·원천·검증이나 모르는 값을 다른 상태로 표시함. |
| `a_superseded_arm_answer_cannot_replace_safety_or_retry_a_lost_response`, `an_unsolicited_loss_cannot_be_replaced_by_a_late_reply_or_another_session`, `close_notice_before_its_reply_is_terminal_and_a_preconnect_notice_waits_for_the_right_session` | 늦은 무장 답으로 안전화·통로 유실·닫힘을 뒤집음, 답 유실 때 자동 재전송함, 다른 연결의 사건을 현재 세대에 붙임. |
| `inherited_limits_name_the_parent_and_only_the_leaf_limit_has_an_edit_span`, `bench_stage_keeps_each_recorded_role_and_channel_source_and_verification` | 상속값을 leaf의 편집 가능한 값으로 표시함, 역할별 기록 원천·검증·채널 끝 상태를 하나로 합침. |
| `discovery_transcript_preserves_each_address_hint_and_the_selected_transport`, `hand_bench_exchanges_preserve_approval_evidence_and_unconfirmed_channels`, `unknown_host_states_remain_raw_and_a_missing_observation_is_an_error` | 선택 전송·후보 단서 누락, 장비별 승인 정보 혼동, 모르는 상태를 확인됨으로 표시하거나 관측 누락을 성공으로 수용함. |
| `bench_files_require_a_profile_for_both_directions`, `idle_channel_loss_and_an_explicit_permit_exception_use_distinct_wire_evidence` | 빈 DUT 사슬을 송·수신함, 유휴 중 통로 유실과 명시한 허가 예외를 누락하거나 기본 참으로 취급함. |
| `a_refused_bench_run_keeps_the_armed_connection_for_a_human_close` | 준비된 상주 엔진에서 F4를 꺼 둠, 시작에 선택한 세대가 없음, 거부된 실행이 장비 연결을 닫음. |
| `both_windows_route_safety_once_and_connected_close_waits_for_host_confirmation`, `safety_action_reaches_the_application_once_from_each_window` | 모달·설정 글자 칸이 안전 키를 삼키거나 두 번 보냄, 접수 또는 미확인을 확인 완료로 처리해 주 창을 닫음. |
| `status_pickers_inspect_saved_inputs_and_changing_live_wiring_requires_a_human`, `switching_wiring_requires_current_confirmation_of_each_wired_channel` | 선택된 저장본 대신 다른 파일을 검사함, 경고 취소로 배선을 바꿈, 접속점의 배선 없는 채널을 확인 조건에 넣거나 이전 세대·빈 목록을 안전 근거로 씀. |
| `multiple_reported_endpoints_keep_separate_facts_and_missing_wiring_names_the_device`, `safety_replies_with_equal_local_channels_must_match_both_endpoints`, `two_endpoints_may_reuse_a_channel_but_never_a_physical_address_or_another_roles_evidence` | 끝점별 정격과 그룹을 공유함, 모르는 끝점·중복 주소를 수용함, 같은 이름을 가진 이웃 채널의 지령·되읽기로 다른 역할을 정산함. |
| `an_unreadable_pin_and_a_wrong_identity_never_grant_or_send_a_power_call` | 바뀐 파일을 열거나 신원 불일치에 무장·허가를 내줌. 틀린 세대의 안전·닫기 요청이 장비에 전달되는 경우도 실제 바이트 순서로 잡는다. |
| `a_wrong_safety_readback_refuses_to_close_and_keeps_the_outgoing_channel_unknown` | 장비가 종료 상태와 다른 값을 답했는데 채널을 확인됨으로 기록하거나 잠금을 푸는 경우. |
| `a_busy_permit_transaction_produces_no_grant_and_writes_no_device_bytes` | 다른 작성자가 허가 파일을 잠갔는데 발급을 알리거나 재시도함, 허가 쓰기 실패로 장비에 지령을 보냄. |

## 계약과 다른 점, 남은 것

- 계획 보완은 판정 75의 키·표면 배치·허가 주체·EOF 경합, 제품 경로에서 드러난 안전/실행 지문의 구분, 상주 세션과 응답 판·유휴 시각, 판정 45의 끝점별 증거다. 절대 QPC 일치와 스트림 전달 지연은 판정 49·50의 후보로 남긴다. 벤치는 장벽과 호스트 수신 시각을 사용한다. 판정 46의 역할별 유효 target 불일치는 장비 열기 전에 거부한다.
- 여러 끝점의 경우는 손 장비 답과 순수 엔진까지, 재열기·복구는 기존 독립 복구 시험까지 검증했다. 여러 끝점을 가진 실장비는 열지 않았다. 후보의 물리 OS 속성, 제어선과 HID 보고서, 실장비 바이트 도달, 전원 상실과 Windows 지터는 실장비 미검증이다. S4-N4·N5는 판정 74.1에 따른 소유자 확인 필요(장비 목록 없음).
- 묶음 C의 제어·장비 추가분은 `hbs_wire.md` 31절을 기준으로 동결했다. 이전 호스트의 필드 누락·모르는 철자, 늦은 순서 조합, 복수 끝점의 손 답, 선택 발견 단서의 모든 조합은 각각 코덱·모델 또는 가짜 상대 범위다. 실제 다종 장비·모든 오류 철자의 프로세스 통과는 미검증이다.
- 실제 창·시스템 대화상자, 첫 DUT 프로필·실장비 탐침 순서, 실제 안전 동작은 소유자 확인 필요. 앱이 키를 받지 못하는 OS 대화상자에서는 앱 안전 키도 전달되지 않는다.

## 의존성과 lock 변경

기존 windows 0.62.2에서 HID·SetupAPI·장치 속성·시리얼 및 overlapped IO에 필요한 기능을 추가했다. 신규 워크스페이스 크레이트는 hbs_view_bench, hbs_view_dut, hbs_view_welcome이며 Cargo.lock의 새 패키지 셋 모두 이 세 크레이트다. 외부 크레이트와 복사한 외부 소스는 없다. 기존 계층 이름 규칙으로 신규 뷰를 검사했다.

## 리드에게 요청

- 판정 78.4의 4단계 추가분 동결 기준은 이번 커밋이다. 발견 진단과 첫 장비 교환 실패(`first_exchange_failure`), 개별 출처의 철자와 기준 대화록을 정책 등록부에 대조한다. 장비가 실제로 제공하는 독립 상태 읽기와 버스 차단의 물리 결과는 소유자 확인 필요다.
- D-F13의 요청 상태는 판정 78.4에서 수락된 고정 어휘인 `요청됨`과 `엔진 응답 대기`를 사용한다. 거부 사유의 닫힌 철자와 장비 원문은 별도 필드다.

- **B-F11 · 판정 77.13** `dependencies.md`를 병합 때 갱신해 달라. S4-N1에서 추가한 windows 0.62.2 기능 일곱과 소비 위치는 다음과 같다.

| Cargo 기능 | 사용 위치와 API |
|---|---|
| Win32_Devices_DeviceAndDriverInstallation | inventory/windows.rs에서 SetupDiGetClassDevsW, SetupDiEnumDeviceInterfaces, SetupDiGetDeviceInterfaceDetailW로 인터페이스를 열거한다. |
| Win32_Devices_Properties | 같은 모듈이 장치 노드의 제조사·위치·설명 속성을 읽는다. |
| Win32_Devices_FunctionDiscovery | 같은 모듈에서 PKEY_Hardware_SerialNumber 속성을 요청한다. COM·HID 노드가 이 값을 제공하는지는 실장비 미검증이다. |
| Win32_Devices_SerialCommunication | 같은 모듈에서 COM 인터페이스가 제공한 USB VID·PID를 읽는다. |
| Win32_Devices_HumanInterfaceDevice | inventory/windows.rs에서 HID GUID·VID·PID를 얻고 platform/windows_hid.rs에서 보고서 크기와 큐를 다룬다. |
| Win32_System_Ioctl | inventory/windows.rs에서 GUID_DEVINTERFACE_COMPORT로 포트 인터페이스를 선택한다. |
| Win32_System_Threading | platform/windows_hid.rs에서 CreateEventW로 겹친 I/O 완료를 기다리는 사건을 만든다. |

- 등록부 3.5와 ACC 상태 칸에 판정 75.2의 계약 38 하위 화면 및 46·48·49 확장, 위의 자동/소유자 수용 구분을 반영한다. 설계 7·10장의 안전 키, 열린 벤치의 수명, OS 대화상자 한계, 한 장비 여러 끝점의 범위를 구현과 대조한다.
- 전송 이름 정책에 묶음 C의 추가 제어·장비 메서드와 세션·선택·허가·유휴 관찰의 필드를 대조한다. 표면은 `hbs_wire.md` 29~31절이다. StageEnd 표지 검사 대상은 기존 hbs_plan이다. 전체 gate와 StageEnd gate 및 4단계 검토는 주도 세션 몫이다.

## gate 출력

```text
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## 수정 회차 진행

| 꾸러미 | 커밋 | gate | 수용 | 커밋 당시 남긴 것 |
|---|---|---|---|---|
| S4-RF A-F1 | 4bf4d892e3122edb2ccc2fdbc61fe7c5ea570380 | PASS | A-F1 / ACC-4.1 | E-F1~F3와 주요·경미 수정 진행 |
| S4-RF E-F3 | 744e32bea1ce49150a0bf6e904fba86f2078b61d | PASS | E-F3 / ACC-4.1 | E-F1·E-F2와 주요·경미 수정 진행 |
| S4-RF E-F1 E-F2 A-F3 | 25b6f6b7d52bbf5312598aa05344153ff39ed655 | PASS | ACC-4.1 및 관문 6절. 무장 10개 교환의 실프로세스 결함 40칸, 엔진 결함 50칸, 벤치 실행 위치별 검증 | 4단계 주요·경미 수정 뒤 5단계 |
| S4-RF B-F1 B-F2 | 701d0e5facfe2f7ea1ac545eccebb8225f50c4da | PASS | ACC-4.3, 판정 77.11 후보 주소 | 4단계 주요·경미 수정 뒤 5단계 |
| S4-RF 77-14 | e73c6dd4e5d658945d003d9fedb181b7c52a625d | PASS | 판정 77.14. 종료와 별개인 stderr 수집과 이벤트 손실 검증 | 4단계 주요·경미 수정 뒤 5단계 |
| S4-RF A-F2 | 7218e6e22c3c6e48dbd91a1c6f7c9cf3917184d7 | PASS | ACC-4.1·4.6 | 나머지 4단계 수정 뒤 5단계 재개 |
| S4-RF C-F2 C-F5 C-F6 C-F7 | 128eebee4e7d319afeb35fc0121ce8987078ca53 | PASS | ACC-3.13·4.1·4.6 | 4단계 나머지 수정과 5~7단계 |
| S4-RF D-F9 D-F11 | 625ff9ed998ad0e29e0c80f94dc423654d18d358 | PASS | ACC-4.1 닫기 · §77.1 | 4단계 나머지 주요·경미 결함, 5~7단계 |
| S4-RF C-F1 C-F3 C-F4 | 4e5477fe9bdee0b0c689c69f55309fe72f3fad72 | PASS | ACC-4.1 · 계약 37 · §77.6~8 | 벤치 증거의 구조화와 화면 표시, 나머지 4단계 주요·경미, 5~7단계 |
| S4-RF B-F3 B-F9 | 3d7bf5f6dd5ee44847730229b74426be1b9b2fab | PASS | ACC-4.3 · 판정 77.11 일부 | 명시적 표준·확장 CAN 형식과 정상 열기, 나머지 주요·경미, 5~7단계 |
| S4-RF D-F4 D-F8 D-F10 | ce953bec1206ad4e0f1861bd18a8561792b42585 | PASS | ACC-4.1 · S4-G7 · 판정 75.1 | 나머지 주요·경미, 5~7단계 |
| S4-RF B-F3 77-11 | bb42a0c6860a02dfa42b79b9103a38302e463e53 | PASS | ACC-4.3, ACC-4.4 / 판정 77.11 | D 주요·경미 남음. SLCAN과 HID 실장비 미검증, HID 스트림 표본 미지원. 정상 열기 답 유실 시 버스 상태 미확인. |
| S4-RF D-F1 D-F2 D-F3 D-F5 D-F6 | b91fdc8a722b2cd4c377c747fcaea88b95ecffd9 | PASS | ACC-4.1, ACC-4.2 / 판정 77.7 | D-F7과 경미 항목 남음. Win32 시리얼·HID·보호 장비 실장비 미검증. |
| S4-RF D-F7 | c926a2e03e634fb148b091e0aca7f9ca99dcf512 | PASS | ACC-4.1, ACC-4.3 / 판정 77.12 | 경미 항목과 5~7단계 남음. 템플릿들의 실장비 검증은 소유자 확인 필요(장비 없음). |
| S4-RF A-F4 A-F5 A-F6 | ba03b386132f16a57099c11ae09aafea3d03a82b | PASS | ACC-4.1, ACC-4.2 / 판정 77.4~5 | 4단계 나머지 경미 항목과 5~7단계 남음. |
| S4-RF B-F4 B-F5 B-F6 B-F7 B-F8 B-F10 B-F11 B-F12 B-F13 | 74e1b767bf828dfa744358b71f664daba1d4a49d | PASS | ACC-4.3 · 판정 77.11, 77.13 | 나머지 4단계 경미 항목과 5~7단계 남음. |
| S4-RF C-F12 E-F4 E-F5 E-F6 E-F7 E-F8 | c7e88c50c1c04d1ec67965bd3661de20f439b2f4 | PASS | ACC-4.1, ACC-4.2 / 판정 77.2~3, 77.14 | 4단계 나머지 경미 항목과 5~7단계 남음. |
| S4-RF D-F12 D-F13 D-F14 D-F15 D-F16 D-F17 D-F18 | f0f2c3d7f60a6d65f1a90c4fa1ff03b92fd68ff4 | PASS | ACC-4.1, ACC-4.5 / 판정 77.7, 77.12 | 4단계 수정 결과 취합과 5~7단계 남음. |
| S5-RF M1 | e8d0a0cb810d37bab627c4e2e9d624fe297b38a2 | PASS | 106 UTF-16 단위 경로에서 이름 뒤 NUL 두 바이트가 없음을 수정 전 결정적으로 재현. FileNameLength는 이름 바이트만, 호출 버퍼는 NUL까지 포함. 네 정렬과 격리 대상 충돌 때 기록·첨부·기존 대상의 바이트 보존을 검사 | S4-RF2 D-N1. 병합 때 원본과 첨부가 남고 격리 대상이 없었음. 이전의 잘못된 이름 처리와 격리 뒤 개별 삭제까지 모든 실패가 무변경임을 보장할 수 없음 |
| S4-RF2 D-N1 D-N4 D-N6 D-N7 D-N9 | ea2a17970dc6713ca16eead7be233fd4be0293ee | PASS | 판정 78.1 · 세대와 연결별 미확인 채널 보존, 다음 엔진과 다음 벤치에서도 둘째 확인 · D-N4/6/7/9 | N1 관문과 판정 78.3~5 |
| S4-RF2 N1 N5 | 82af7852c00ffa25e1c7edbec223612465c780b7 | PASS | 판정 78.2 · N1/N5 | 제어 통로 거부·화면 어휘 이후 남음 |
| S4-RF2 C-N1 C-N2 C-N3 C-N4 C-N5 C-N6 C-N7 D-N2 D-N3 D-N5 B-N5 | f1d8923d033f45cfa5efd556fb53ed1bd14bebf7 | PASS | 판정 78.3~4 · ACC-4.1/4.5 | can@1 보존과 제품 대화록·결함 행 등 남음 |
| S4-RF2 B-N1 | 1c2e3e350b5a674ad69fc880054a0aade020492d | PASS | 판정 78.5 · ACC-4.4 | 제품 벤치 대화록·장비 바이트 결함과 열기 효과 추적 |
| S4-RF2 C-F3 N2 N3 N4 B-N2 B-N3 B-N4 B-N6 D-N8 | 33642a96125d4af4c916aa7ed7b6938a6c1ffca7 | PASS | 판정 78.6 · ACC-4.1/4.3/4.4 · 엔진과 클라이언트 기준 바이트 | 5단계 마감과 판정 79절의 검토 대기 |

REPORT S47-X 33642a96125d4af4c916aa7ed7b6938a6c1ffca7 gate=PASS stage=4-RF2
