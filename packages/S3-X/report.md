# S3-X 보고

- rev: 15 | package: S3-X | status: done
- branch: pkg/S3-X | commit: 7c7c507cbfd8790bf40c9202184f1bf24b792710 | gate: PASS

## 현재 상태

S3-R 수정 회차의 여덟 묶음을 각각 핵심 gate 통과 뒤 커밋했다. 첫 수정 회차 끝은 9d9c86da5a0e2bbea1a9c134f7a6ff9209291b32이다. 둘째 수정 회차의 여덟 항목을 핵심 gate 통과 뒤 7c7c507cbfd8790bf40c9202184f1bf24b792710로 커밋했다. 최초 구현(S3-GATE~S3-G5b) 마감은 049ca48246511d3a2173a1f2e31beed73af690a7이었다. 이전 인계 절과 각 행의 남은 몫은 당시 기록이며 최종 수용 범위와 확인 경계는 아래 단계 마감 절에 있다.

초기 필독과 S3-C2a 필독을 읽었다. S3-C2a a2·r1·a3, S3-N1, S3-N7, S3-N9p, S3-CGa1 a1, S3-G1, S3-CX a·b·c·d, S3-C1 g, S3-C1b e를 각각 핵심 gate PASS 그대로 커밋했다. S3-C1b h도 핵심 gate PASS 그대로 커밋했다. S3-C2f a4도 핵심 gate PASS 그대로 커밋했다. S3-C2f r2도 핵심 gate PASS 그대로 커밋했다. S3-C3a b도 핵심 gate PASS 그대로 커밋했다. S3-C3a c도 핵심 gate PASS 그대로 커밋했다. S3-C3a d도 핵심 gate PASS 그대로 커밋했다. S3-N2도 핵심 gate PASS 그대로 커밋했다. S3-N3도 핵심 gate PASS 그대로 커밋했다. S3-N4w도 핵심 gate PASS 그대로 커밋했다. S3-N4r도 핵심 gate PASS 그대로 커밋했다. S3-N5a도 핵심 gate PASS 그대로 커밋했다. S3-N5d도 핵심 gate PASS 그대로 커밋했다. S3-F1도 핵심 gate PASS 그대로 커밋했다. S3-N4c도 핵심 gate PASS 그대로 커밋했다. S3-N5b도 핵심 gate PASS 그대로 커밋했다. S3-N9r도 핵심 gate PASS 그대로 커밋했다. S3-N9d도 핵심 gate PASS 그대로 커밋했다. S3-C2b b1도 핵심 gate PASS 그대로 커밋했다. S3-C2b b2도 핵심 gate PASS 그대로 커밋했다. S3-N4l도 핵심 gate PASS 그대로 커밋했다. S3-N4e도 핵심 gate PASS 그대로 커밋했다. S3-C3b e도 핵심 gate PASS 그대로 커밋했다. S3-C3b f도 핵심 gate PASS 그대로 커밋했다. S3-N5c도 핵심 gate PASS 그대로 커밋했다. S3-N6c도 핵심 gate PASS 그대로 커밋했다. S3-N6도 핵심 gate PASS 그대로 커밋했다. S3-GATE의 RF37 수정(판정 37)과 초기 시험도 핵심 gate PASS 그대로 커밋했다. 자세한 재개 결과는 아래 진행 표에 적었다. 시작 트리의 별도 gate는 최종 출력을 확보하지 못했으므로 PASS 근거로 세지 않는다.

## 변경 요약

### 둘째 수정 회차(판정 70절)

| 항목 | 고친 동작 | 검증과 잡는 변이 |
|---|---|---|
| 1 · 단독 안전 | 장비에 속한 모든 통전 채널을 정산한 경우에만 장비를 닫는다. 확인 실패나 알 수 없는 끝 상태, 기록부 갱신 실패 뒤에는 EOF로 어댑터의 저장 계획을 실행한다. | `standalone_safe_keeps_the_plan_for_eof_after_a_failed_confirmation`은 실제 드라이버와 루프백에서 `ID? → STOP → STATE? → STOP`, 코드 4, 남은 통전 의도를 확인한다. 실패한 읽기 뒤 close를 보내거나 EOF 계획을 두 번 실행하면 일지가 달라진다. 확인 성공 대조군은 `standalone_safe_uses_only_surviving_addresses_and_preserves_every_refusal`이다. |
| 2 · B F1 | 시뮬레이션과 무장 연습에서 준비의 종료 코드, 본문의 확인 읽기·끝 상태, 정리의 위치·종류와 종료 코드를 결함별로 고정했다. | `every_generated_call_position_crosses_reply_faults_loss_and_control_eof`는 본문 거부 뒤 안전 확인 읽기를 건너뛰어 Commanded로 남기는 변이를 잡는다. `cleanup_continues_after_a_failed_or_interrupted_first_action`은 두 세션 모양 모두에서 정리의 첫 off 거부·제어 EOF 뒤 둘째 off와 마지막 확인 읽기가 유지되는지 본다. |
| 3 · N1 | 엔진은 지연 배달된 kick 거부를 송신 시각과 현재 시각 가운데 늦은 시각에 처리한다. 실패 원인은 보내지 못한 장비의 접속점에 배정한다. | `delayed_kick_refusal_preserves_current_time_and_escalates_only_its_connection`은 kick 뒤 더 늦은 시각의 입력을 먼저 넣고 거부를 전달한다. 거부가 UnexpectedInput이 되거나, 다른 접속점에 같은 실패·강제 종료가 번지면 실패한다. |
| 4 · N2 | 되읽은 워치독은 확인 시점부터, 되읽기 없이 승인된 워치독은 전체 무장 성공 시점부터 kick을 받는다. | `unreadable_watchdog_is_kicked_from_arm_completion_onward`는 두 장비의 첫 kick, 무장 뒤 반복 kick, 무장 거부 경로를 구별한다. 승인 장비에 kick을 누락하거나 성공 전에 시작하는 변이를 잡는다. |
| 5 · N3 | 무장 완료부터 첫 테스트 시작까지 유휴 기한을 적용하는 기존 동작과 KeepArmed 연장을 시험으로 고정했다. | `first_test_start_observes_the_deadline_from_arm_completion`, `keep_armed_extends_the_pre_start_deadline_until_its_new_boundary`는 주입 시계로 최초·연장 기한의 직전과 경계 시각을 검사한다. 장비 열기부터 시간을 세거나, 시작 입력에서 만료를 무시하거나, KeepArmed가 원래 기한을 유지하면 실패한다. |
| 6 · N4 | 선별한 배선의 역할·장비·접속점으로 벤치에서 드라이버를 띄우기 전에 안전 순서를 검사한다. 거부된 프로필에는 계약 20.9의 사전 점검 진단과 종료 2를 쓴다. | `incomplete_order_depends_on_the_opened_routing`은 혼합 접속점의 빠진 역할·교차와 허용되는 배치를 가른다. `partial_safe_order_is_a_recorded_preflight_refusal_before_the_first_plan`은 원격 장비 ID를 열기 응답으로 알아내는 시뮬레이터의 header/refused/tail과 일지를 확인한다. 현재 제품 벤치에서는 장비마다 접속점 하나를 사용하므로 혼합 접속점 입력은 재생 상대와 엔진에서 검증했다. |
| 7 · N5 | 첫 판 저장 결과 줄을 쓰는 경계에 기록 실패를 주입했다. | `a_record_write_failure_on_the_first_stored_plan_finishes_safety_without_arming`은 추가 기록·무장과 안전 지령·확인 읽기의 누락을 잡는다. |
| 7 · N6 | G1 표의 잡기 시작, 첫 저장, 재열기·재저장 칸을 각 교환이 실제로 걸려 있는 엔진 시험에 연결했다. | `capture_start_stop_and_attach_cross_only_their_real_failure_boundaries`는 다음 장비 교환에 늦은 구독 성공을 넣는다. `a_late_initial_store_cannot_acknowledge_the_other_pending_device`와 `late_reopen_and_restored_plan_replies_cannot_complete_the_other_lane`는 옛 성공 뒤에도 다른 장비에 자기 응답이 필요함을 확인한다. |
| 7 · N7 | 사다리의 취소·재열기·재저장에 다른 장비 접속점을 함께 두고, 재저장 성공 뒤의 안전 확인까지 진행한다. | `cancel_reopen_and_restoring_the_plan_fail_on_the_affected_connection_only`는 다른 장비의 안전 지령 중복, 잘못된 종료·재시작, 확인 읽기 없는 Confirmed, 성공한 재저장 뒤 Unknown을 잡는다. |
| 7 · N8 · 판정 72 | 명시적 자원 시작 실패를 같은 위치의 실패한 동작으로 접는다. 검사 없는 본문의 구독 거부와 기한 초과는 검사 0개·Error·종료 2다. 연습 중 구독을 보낸 뒤 연결을 잃으면 구독에는 응답 소실, Fault에는 실제 종단 사유, 열린 본문의 leave에는 port_lost를 기록한다. | `capture_start_stop_and_attach_cross_only_their_real_failure_boundaries`는 자원 위치별 완전·미완 기록, 판정, 종료 코드를 두 모양에서 비교한다. 포트 소실 때 시뮬레이션은 2, 끝 상태가 미확인인 연습은 4다. `a_failed_capture_start_keeps_the_setup_or_teardown_position_and_cause`는 손 기록에서 준비 오류와 정리 실패의 위치·원인·기존 본문 판정을 본다. `let_lines_met_waits_resources_and_stream_lines_carry_no_weight`는 start/stop/attach와 세 결과를 교차해 72절의 예외만 Error가 되는지 본다. |
| 8 · A1 F9 · 판정 71 | 독립 복구 세션 하나가 실제 장비 연결 하나를 소유한다. 한 연결의 모든 안전 핸들과 역할은 같은 번호열을 쓰고, 다른 연결은 1부터 시작한다. 확인 호출은 엔진의 가드를 거쳐 해당 열린 연결에서만 전송된다. | `a_second_open_on_one_recovery_connection_cannot_restart_its_serials`는 같은 연결에서 둘째 핸들을 열어도 실제 수신 번호가 c1→c2임을, `separately_opened_recovery_connections_each_start_at_c1`은 독립 상대 둘이 각각 c1→c2를 받는지 확인한다. 컴파일 실패 시험은 연결 소유권의 중복 이동과 빌린 호출을 일반 invoke에 넘기는 우회를 거부한다. |

별도 통합 시험 중 `shipped_templates_and_demo_pass_against_the_product_driver_and_independent_simulator`에서 `ascii_relay`의 EOF 적합성 상대가 수신 큐 포화(`QueueFull`)를 한 번 보고했다. 같은 시험은 단독 재실행과 마감 핵심 gate에서 모두 통과했다.

### S3-R 수정 회차(판정 64절)

- **A2 F1 고침(묶음 1, K6).** 통전 의도를 기록한 채널은 확인됨·지령됨 끝 사건까지 열려 있을 수 있는 장비로 추적한다. 해결되지 않은 장비가 있으면 장비의 저장 계획을 보존한 채 stdin을 닫는다. 살아 있는 팬 스트림에서 출력 쓰기를 실패시키는 `a_fatal_bench_loop_error_leaves_the_adapter_plan_for_eof`는 루프백의 실제 STOP과 미완 기록·코드 4를 확인하며 장비를 먼저 닫는 변이를 잡는다. `a_confirmed_channel_closes_without_replaying_its_stored_plan`은 확인된 장비까지 EOF 계획을 중복 실행하는 변이를 잡는다. `scratch_permit_runs_real_guard_and_reports_unconfirmed_readback`은 재시작 실패 뒤 채널이 기록부에 남고 완전한 기록이 Unknown·4로 끝나는지 검사한다. 벤치 집중시험 일곱 개가 통과했다.

A2 F2·F3. a_refused_product_plan_send_waits_for_one_observed_endpoint_loss, a_stalled_peer_keeps_its_intent_while_the_other_confirms_and_settles, a_lost_heartbeat_drives_the_bench_ladder_and_settles_the_other_device, ending_the_product_bench_owner_leaves_its_adapter_to_safe_over_loopback가 실제 벤치 고리의 장비별 상실과 루프백 안전 지령을 대조했다.

A1 F1~6·F8·F9와 K9~12·K18~20. stage_three 집중 시험 50개가 통과했다. a_type_without_a_verified_product_owner_cannot_write_during_arming은 타입 팩 소유의 미검증 상태에서 보호 쓰기가 나가는 변이를, on_and_clear_trip_reread_after_same_time_device_invalidations는 무효화 직후 예전 읽기를 쓰는 변이를 잡는다. A1 F7의 제품 복구 경로는 5묶음에서 다룬다.

| 검토 결함 | 처리와 잡는 변이 |
|---|---|
| A2 F2 | 고침. 보낼 수 없어진 장비에만 연결 상실을 전달한다. `a_refused_product_plan_send_waits_for_one_observed_endpoint_loss`는 이미 닫힌 장비의 쓰기 거부를 전체 벤치 오류로 바꾸거나 상실을 두 번 발행하면 실패한다. |
| A2 F3 | 고침. G3~G5가 제품 벤치의 실행 고리를 지난다. `ending_the_product_bench_owner_leaves_its_adapter_to_safe_over_loopback`은 EOF 뒤 루프백 안전 바이트가 없을 때 실패한다. |
| A1 F1 | 고침. Finished 뒤 Safety도 AlreadyFinished를 돌려준다. `inputs_that_do_not_answer_are_refused_and_change_nothing`이 종료 뒤 입력의 상태 변경을 검사한다. |
| A1 F2 | 고침. 동적 해제 항목을 전체 장비 계획에 합쳐 저장하고 표현할 수 없는 계획은 통전 전에 거부한다. `an_unrepresentable_revised_plan_records_refusal_and_finishes`는 호스트 오류로 빠지거나 전원 호출이 나가면 실패한다. |
| A1 F3 | 고침. 무장한 채 실제 유휴일 때만 유휴 기한을 적용한다. `active_wait_outlives_idle_deadline_and_preserves_a_kick_refusal`은 동작 중의 대기를 유휴로 세는 변이를 잡는다. |
| A1 F4 | 고침. 통전 의도 확인 도중 끊긴 호출은 보내지 않음과 까닭을 남긴다. `explicit_safety_records_the_unsent_authorization`이 기록의 누락을 잡는다. |
| A1 F5 | 고침. kick의 쓰기 거부와 사다리의 안전 걸음이 같은 원인을 보존한다. 장비별 오류 원문을 떨어뜨리면 링크·엔진 시험이 실패한다. |
| A1 F6 | 고침. 제품 자리 타입의 실제 소유 검증이 무장 보호 쓰기보다 앞선다. `a_type_without_a_verified_product_owner_cannot_write_during_arming`은 드라이버 허용만으로 보호를 쓰는 변이를 잡는다. |
| A1 F8 | 고침. 닫힌 무장 거부 이유와 실행 중단의 원인을 각각 기록한다. 허가 지문과 계획 불일치, 무장 도중 제어 상실에서 이유를 검사한다. |
| A1 F9 | 고침. 복구 확인 읽기의 호출 번호·검증 권한은 복구 세션이 소유한다. `recovery_session_owns_numbers_and_only_validated_confirmation_reads`와 컴파일 거부 시험이 임의 호출·중복 번호를 잡는다. |

| 검토 결함 | 처리와 잡는 변이 |
|---|---|
| B F1 | 고침. `every_generated_call_position_crosses_reply_faults_loss_and_control_eof`가 시뮬레이션과 벤치 모양 연습의 같은 위치를 돈다. 위치별 판정이나 끝 채널이 달라지는 변이를 잡는다. |
| B F2 | 고침. `initial_safe_plan_faults_preserve_the_exchange_and_never_arm_an_unstored_device`, `safe_request_faults_preserve_the_body_and_only_readback_can_confirm`이 저장 전 무장과 실패한 확인의 승격을 잡는다. `capture_start_stop_and_attach_cross_only_their_real_failure_boundaries`, `cancel_reopen_and_restoring_the_plan_fail_on_the_affected_connection_only`이 잡기와 사다리의 실제 사건 경계를 확인한다. G1 교차표는 판정 68의 해당 없는 칸마다 까닭을 적었다. |
| B F3 | 고침. `safe_exit.faults.toml`을 off의 둘째 호출로 옮겼다. 실제 결함 상대의 일지에서 device.safe에 종료 71이 걸렸는지, 본문의 기존 판정과 미확인 끝 상태가 남는지 검사한다. 손 토큰이 첫 호출을 가리키면 fixture 검사가 실패한다. |
| B F4 | 고침. `credit_on_a_stalled_live_pipe_is_queue_full_and_not_closed`는 살아 있는 상대의 송신 차선을 채운 뒤 credit 거부를 확인한다. 보낼 자리가 없는 일을 연결 종료로 바꾸면 실패한다. |
| B F5 | 고침. `preparation_cleanup_and_final_safety_keep_late_replies_with_their_request`가 실제 결함 실행 파일의 준비 쓰기·선행 읽기·본문 읽기·정리·끝 안전·확인 읽기를 지난다. 다음 요청 유무를 바꾸어 미응답과 늦은 답의 요청 번호·본문·일지를 대조한다. |
| C F1 | 고침. 제어 상실 줄에 step이 없어도 실행 중단을 접는다. 열린 테스트가 있으면 그 테스트에 중단을 붙이고, 정리 중이면 기존 판정을 보존한다. 첫 테스트 전과 테스트 사이의 유실을 성공이나 실행 없음으로 돌리면 종료 코드 시험이 실패한다. |
| C F3 | 고침. 머리의 연습 표지와 원천을 접는다. 같은 미확인 끝 상태에서 일반 시뮬레이션은 2, 벤치·연습은 4다. 1·2단계의 손 기준과 c_stop 대화록, 실제 명령줄·재생 시험이 이 구별을 확인한다. |

| 검토 결함과 판정 | 시험 | 실패하는 경우 |
|---|---|---|
| A2 F4 · K8 | `full_safe_write_with_failed_opc_retains_command_and_raw_reason_on_explicit_safe_and_eof` | 명시 안전화에서 동작 바이트를 다 쓴 뒤 `*OPC?` 답을 읽지 못했는데 commanded를 false로 만들거나 상세를 버린다. 같은 손 대화록의 EOF에서 저장 동작을 다시 쓰지 않거나 작업 뒤 답을 읽지 못했다는 이유로 실패 종료한다. |
| A2 F4 · K8 | `failed_pre_action_error_check_refuses_without_sending_the_main_action` | 사전 오류 큐 실패인데 주 동작을 쓰거나, 안전화 때 쓰지 않은 주 동작을 commanded=true로 돌려준다. 두 경로의 실제 전송 순서를 손 대화록과 대조한다. |
| A2 F4 · K8 | `malformed_device_fields_are_refused_and_post_write_reasons_are_preserved` | 지령하고 응답을 얻지 못한 채널의 commanded=true와 상세를 한 답에 보관할 수 없거나 양방향 codec에서 바꾼다. |
| A2 F4 · K8 기한 경계 | `a_worker_deadline_withdraws_a_queued_transfer_before_any_byte` | 기한까지 시작하지 않은 주 전송을 나중에 수행한다. 철회 뒤 전송·터널 보고 콜백이 한 번이라도 불리면 실패한다. |
| A2 F4 · K8 기한 경계 | `a_deadline_during_the_last_write_waits_for_the_actual_transfer_result` | 기한으로 기다리는 쪽이 먼저 끝나자 IO 소유자의 마지막 쓰기 횟수를 추측해 보낸 것으로 또는 보내지 않은 것으로 기록한다. OS 결과를 가진 소유자를 사건으로 세우고 완전·부분 두 결과를 대조한다. |
| A2 F4 · K8 터널 경계 | `a_tunnel_reporting_error_keeps_the_completed_channel_write` | 메모리 채널에 실제로 OFF를 모두 쓴 뒤 터널 보고가 실패했다고 해서 commanded를 false로 바꾼다. 피어가 읽은 세 바이트와 보고 실패를 함께 확인한다. |
| A2 F5 · A1 F7 · K13 · 판정 65 | `real_orphan_keeps_file_and_lock_until_full_first_seen_deadline_and_preserves_intents` | 처음 발견한 뒤 EOF 기한이 지나기 전에 실제 기록 어댑터를 끝내거나, 다른 PID·생성 시각을 끝내거나, 고아를 거둔 뒤 통전 의도가 사라진다. 실행 중 파일·잠금과 기한을 주입한 복구 경로를 확인한다. |
| A2 F5 · K13 · 판정 65 | `standalone_safe_reaps_only_the_recorded_orphan_and_reports_both_intents_before_locks` | 제품 단독 safe가 잠금에 앞서 기록된 고아를 거두지 않거나, 생존 의도 둘과 끊긴 굽기의 이미지 상태·다음 명령을 보이지 않는다. |
| A2 F5 · K13 · 판정 65 | `loopback_probe_keeps_raw_bytes_identity_and_live_owner_separate`, `a_confirmed_channel_closes_without_replaying_its_stored_plan` | 각 제품 진입점(probe, run --bench)이 잠금에 들어가기 전 통전 기록부의 채널·의도·이미지 상태를 알리는 경로를 건너뛴다. |
| A2 F6 · K14 | `loopback_probe_keeps_raw_bytes_identity_and_live_owner_separate`, `a_confirmed_channel_closes_without_replaying_its_stored_plan`, `standalone_safe_uses_only_surviving_addresses_and_preserves_every_refusal` | probe·벤치 실행·단독 안전화 가운데 한 경로에서 장비가 보고한 열기 효과가 장비 이름과 함께 빠진다. |
| A2 F6 · K14 | `a_preopen_effect_must_reach_the_output_before_identification_io` | 열기 효과를 출력하기 전에 장비를 열거나 stdout 쓰기·flush 실패 후에도 첫 식별 IO가 일어난다. |
| A2 계약 5 · K15 · 판정 67 | `safe_only_reads_a_declared_observation_in_its_saved_plan` | 다시 연 안전 전용 어댑터가 저장한 끝점·채널에 대해 기술 파일이 선언한 무인자 읽기도 거부한다. |
| A2 계약 5 · K15 · 판정 67 | `safe_only_refuses_a_read_on_a_channel_outside_its_plan` | 읽기 선언만 맞으면 저장하지 않은 끝점·채널에도 어댑터 작업자를 부른다. |
| A2 계약 5 · K15 · 판정 67 | `safe_only_refuses_a_read_with_arguments` | 안전 전용 연결에서 인자가 있는 읽기를 받아들인다. |
| A2 계약 5 · K15 · 판정 67 | `safe_only_refuses_a_verb_on_its_saved_channel` | 저장 채널에 있는 일반 동사를 안전 확인 읽기와 같게 받아들인다. |
| A2 계약 5 · K15 · 판정 67 | `cancellation_restart_and_second_attempt_have_one_bounded_path`, `required_target_is_checked_before_open_and_saved_substitution_is_replayed` | 재시작 기록만 보고 확인 읽기를 생략하거나, 제품 단독 safe가 저장한 target으로 확인 읽기를 하지 않아 도달 여부를 잘못 내린다. |
| A2 계약 6 · K16 | `two_units_on_one_port_are_refused_by_name_before_opening` | 한 포트를 쓰는 두 장비를 처음부터 이름으로 거부하지 않고 한 장비를 먼저 열거나 국번만으로 충돌을 가린다. |
| A2 F8 · K17 | `a_line_error_must_be_cleared_before_the_next_serial_operation` | 회선 오류에서 Win32 오류 해제가 성공할 때까지 다음 작업을 막지 않거나 실패한 전송을 자동 재송신한다. 시험용 Win32 호출 기록을 확인한다. |
| A2 F13 · K17 | `available_reads_and_purge_consume_only_received_bytes` | 연결한 장비용 TCP 소켓에 TCP_NODELAY를 실제로 적용하지 않는다. 루프백 연결의 소켓 옵션을 직접 읽는다. |

실제 동작을 손 대화록 safe-opc.lines와 safe-drain.lines로 확인했다. 판정 65에 따라 제품 복구를 run --bench, safe --bench, probe에 연결했다.

| 결함 | 고친 결과 | 시험 | 잡는 변이 |
|---|---|---|---|
| A1 F10 | 정리 범위에서만 남은 기한에 맞춰 호출 기한을 줄인다. 하네스는 일반 호출의 기한을 설정값과 정확히 비교한다. | `every_reply_becomes_the_line_result_as_it_is` | 본문 set의 기한을 1 ms로 단축 |
| A1 F11 | energize 항목에 recovery_plan과 open_target_values를 요구한다. 불완전한 판 1 파일은 Format으로 남고 같은 소유자의 다시 쓰기도 원래 바이트를 보존한다. | `incomplete_energize_records_are_format_errors_and_cannot_be_overwritten` | 누락 필드를 생략값으로 읽거나 같은 판에서 바뀐 순서·target을 덮어쓰기 |
| A1 F12 | 빈 환경으로 실행한 실제 자식에서 독립 Windows API로 SystemRoot와 환경 크기를 확인한다. | `empty_environment_child_has_exactly_the_os_system_root` | 제품 함수가 System32 경로를 반환하거나 다른 환경 변수가 섞임 |
| A1 F13 | 실제 살아 있는 자식 PID와 다른 생성 시각의 조합을 대조한다. | `a_stalled_safety_endpoint_does_not_block_other_results_or_kill_their_processes` | PID만 보고 다른 생성 시각도 Alive로 취급 |
| A2 F7 | 해당 벤치 주소의 통전 의도가 남은 상태로 장비 레지스트리를 읽지 못하면 채널과 원인 경로를 출력하고 미확인 코드 4를 반환한다. | `unreadable_equipment_registry_names_each_unconfirmed_channel` | 레지스트리 오류를 즉시 코드 2로 반환하거나 장비·끝점·채널 이름·문제 파일을 생략 |
| A2 F9·판정 69 | 장비당 채널 수를 1,024개로 제한한다. 복호와 열기의 동일 열거 함수가 first.checked_add(count)로 끝 제외 경계를 검사한다. MAX−1·1은 한 채널이고 MAX·1은 count 값 자리의 진단이다. | `declared_channel_limit_and_exclusive_u32_endpoint_are_checked` | 1,025개를 허용하거나 MAX·1을 빈 목록/포함 범위로 승인 |
| A2 F10 | RTU 식별 요청의 정상 프레임 형태로 수신한 예외 응답을 open 거부의 received에 보존한다. | `rejected_identification_retains_the_exact_exception_frame_in_the_open_error` | 거부에서 received를 생략하거나 예외 바이트·CRC를 잘라냄 |
| A2 F11 | health가 읽기를 마칠 때까지 같은 장비 안전 요청을 FIFO에 보존한다. write-only kick은 처리하며 안전 주동작의 전송 표시는 원래 Arc를 유지한다. | `pending_reply_preserves_safety_exchanges_until_the_main_loop_takes_them`, `health_uses_only_its_map_and_control_interrupts_a_blocked_read` | 묶음5의 실제 Work::Safe를 일반 교환으로 거절하거나 대기 중 교환 순서·주동작 표식을 바꿈 |
| A2 F12 | modbus_relay 설명을 벤치에 선언한 unit이 필수라는 계약으로 고치고 손 SHA-256 파일·팩 기준을 판 2로 발행했다. | `exact_files_and_pack_digests_cover_the_whole_shipped_collection`, `rtu_requires_bench_unit_and_rejects_target_before_any_tunnel_write` | default 1 주석의 옛 제품 바이트 복원, 국번 없는 열기가 바이트 전송 |
| A2 F14·E F3 | 주소·설정·기한 검사가 제품과 같은 open_with를 지나며 시험이 주입한 backend에 도달하면 실패한다. OS 열기를 호출하는 유효 주소 시험은 이 경계로 옮겼다. | `invalid_and_expired_opens_never_reach_the_backend`, `bad_settings_and_connection_targets_are_refused_before_os_access` | 설정 불일치나 지난 기한의 확인보다 backend 호출을 먼저 수행 |
| B F6 | testkit이 고아의 일지에 적힌 루프백 포트를 실제로 다시 쥐어 본다. 고아가 살아 있을 때와 프로세스가 끝난 뒤의 결과를 각각 확인한다. | `real_orphan_keeps_file_and_lock_until_full_first_seen_deadline_and_preserves_intents`, `gripped_port_is_named_after_arguments_and_is_released_only_after_exit` | 표시한 포트를 쥐지 않거나 다른 포트를 쥐거나 종료 뒤에도 놓지 않음 |
| B F7 | 결함 시뮬레이터가 실제 받은 요청 한 줄을 hbs-sim: received 뒤에 원문으로 기록한다. 손 대화록과 일지 순서를 비교하고 foreign_setpoint에서는 setpoint가 오고 on이 오지 않음을 상대 쪽에서 확인한다. | `the_fault_simulator_serves_and_journals_its_eof_safety`, `real_simulator_confirms_safety_and_guards_refuse_static_and_foreign_values` | 가드가 on을 보내고 엔진 기록에만 거부를 쓰거나 받은 원문을 생략 |
| B F8 | 실제 엔진은 상대 일지에서 device.invoke의 완전한 no_reply 줄을 읽은 뒤 종료한다. rig는 EOF가 먼저 온 경우와 부모 종료 확인이 먼저인 경우 같은 두 채널 안전 명령을 관찰한다. | `ending_the_real_engine_keeps_its_simulator_alive_to_finish_the_saved_plan`, `ending_only_the_engine_owner_keeps_the_adapter_alive_for_saved_plan_and_flash_grace`, `journal_change_armed_before_read_observes_a_racing_append_and_only_complete_lines` | 호출이 걸리기 전에 엔진을 끝냄, 파일 변경을 읽기 전후에 놓침, 끝 LF 없는 줄을 장벽으로 삼음, 두 EOF 순서 중 하나에서 계획이 빠짐 |
| B F9 | 읽는 곳 없이 갱신하던 safe_round 멤버와 쓰기·닫기 분기를 제거했다. | `eof_discards_held_replies_and_ignores_host_faults_during_safety`, `safe_failures_carry_the_same_reason_in_the_reply_and_eof_line` | 정상 요청의 결함 처리나 보류된 응답을 EOF 안전 계획에 재적용. 사용하지 않는 멤버의 재도입 자체는 코드 대조 대상 |
| B F10 | G1 행에 실제 제어 EOF 수신 대본과 기록 판정을, G5 행에 안전 전용 재시작 시험을 넣었다. G1·G3·G4·G5 입력 표는 시험이 실제 여는 파일을 적는다. | `eof_during_an_energized_exchange_safes_and_records_the_end_and_tail`, `one_safe_only_restart_reopens_the_same_device_and_uses_its_new_remote_id` | 실제 제어 EOF 뒤에도 Pass를 기록하거나 안전 전용 재시작에서 옛 원격 ID를 사용. 시험 이름과 표의 연결은 문서 대조 대상 |
| B F11 | 제어 EOF와 심장박동 만료의 접기 결과에서 main/1 한 채널의 Confirmed를 요구하고 확인 읽기 수신 대본과 비교한다. | `eof_during_an_energized_exchange_safes_and_records_the_end_and_tail`, `a_missing_heartbeat_safes_with_its_own_recorded_reason` | 끝 상태 사건만 남기고 확인 읽기 결과를 무시해 Commanded/Unknown으로 기록 |
| E F4 | 취소할 수 없는 호출의 시작 사건을 보고 EOF를 보낸 뒤 프로세스 종료 72, cancel 한 번, released와 잘못 겹친 안전 명령 없음으로 판정한다. | `an_uncancellable_callback_hits_the_process_deadline_without_overlapping_safety_io` | 취소 완료 전에 안전 명령을 보내거나 중복 취소하고도 빠르게 종료 |

B F11에서 실제 제어 파이프의 두 시험은 계측 가능한 대본 상대를 사용한다. 실제 쌍둥이의 끝 상태는 별도 관문 시험 `real_simulator_confirms_safety_and_guards_refuse_static_and_foreign_values`가 본다. A2 F8·F13은 판정 K17에 따라 묶음 5에서 다루었다.

| 검토 결함 | 처리와 잡는 변이 |
|---|---|
| C F2 | 고침. `repeated_input_digests_keep_distinct_setup_and_teardown_results`는 같은 바이트인 두 입력의 준비·정리 짝과 결과를 검사한다. 둘째 파일을 거부하거나 첫 파일에 합치는 변이를 잡는다. |
| C F4 | 고침. 판정 30.3의 2단계 기록 17개, 대화록 16개, 다이제스트 파일 4개와 계산법을 fixtures README와 기록 계약에 적었다. 계약의 예시를 실제 손 기준 값과 대조했다. |
| C F5 | 고침. `unentered_planned_lines_keep_their_locations_and_cause_without_executed_scopes`가 정상 준비 실패를 기준으로 소속·앞선 오류 이유·표본·원인·계획 경로 등의 조건을 하나씩 어긴 줄을 거부한다. |
| C F6 | 고침. `open_reply_preserves_read_boundaries_endings_and_absence`가 원문 읽기 덩어리의 대문자 hex를 복호와 부호화에서 각각 거부한다. |
| C F7 | 고침. `an_exhausted_event_stream_preserves_only_an_observed_transport_cause`가 종료 원인 없음과 관찰된 OwnerDropped를 구별한다. K32의 `unknown_start_answers_are_unknown_but_remote_and_unknown_refusal_data_are_retained`는 명시적인 결과 불명 응답의 원문과 재전송 금지를 확인한다. |
| C F8 | 고침. K33·66의 4 MiB에는 LF가 들어간다. `lf_counts_toward_the_four_mib_line_bound_and_oversized_lines_stop_before_decode`가 경계와 한 바이트 초과를, `writer_rejects_an_oversize_encoded_record_before_publishing_any_bytes`가 부분 기록을 잡는다. LF 없는 줄의 번호와 원문을 오류에 보존한다. |
| C F9 | 고침. `sorts_an_unsorted_directory_stream_by_start_then_run`에 순서를 흐트러뜨린 입력을 직접 주고 시작 시각·동률 이름순을 단언한다. 다시 읽은 Arm·Pause·Ladder는 손으로 적은 사건 몸과 비교한다. |
| C F10 | 고침. `engine_and_run_places_are_only_formed_and_the_project_choice_is_shared`는 엔진 경로를 외부에서 구성한 기대값과 비교한다. 기술·매니페스트 양쪽 충돌 키의 경로와 바이트 범위를 검사한다. |
| C F11 | 고침. 전송 설정 시험의 포트 예시를 문서용 `COM99`로 바꿨다. |
| C 계약 K31 | 외따로 선 CR은 hbs_text와 같은 줄의 내용으로 센다. 작업공간이 이미 이 규칙을 따르므로 hbs_files의 입력 한도를 고쳤다. CLI·편집기가 같은 바이트의 긴 줄을 같은 위치에서 거부하는지 검사한다. |
| E F5 · N | 고침. 벤치의 탐침·열기·복구가 신원 단서와 실제 오류 문구를 출력한다. `bench_diagnostics_show_declared_and_reported_identity_values_and_the_actual_reason`은 신원 반복·누락·차이의 실제 값과 보내지 않은 원인의 손실을 잡는다. |
| E 계약 K34 | 장비 메서드의 리터럴을 `hbs_driver_std/tests/runtime/mod.rs`(device.health), `hbs_cli/tests/demo_v2/mod.rs`(tunnel.write·tunnel.read)에서 상수로 바꿨다. 제어 메서드는 `hbs_station/tests/session/mod.rs`(engine.initialize), `hbs_view_run/tests/run/mod.rs`(run.start), `hbs_cli/tests/control/mod.rs`(run.progress)에서 같은 wire 상수를 사용한다. 대상 시험은 차례로 `health_uses_only_its_map_and_control_interrupts_a_blocked_read`, `hand_conformance_transcript_has_valid_bodies_and_exact_invented_bytes`, `departure_closes_even_a_late_open_and_never_sends_shutdown`, `saved_current_input_opens_one_session_and_reuses_the_selection`이다. `lost_control`의 진행 사건 수신 분기는 `eof_during_an_energized_exchange_safes_and_records_the_end_and_tail`과 `a_missing_heartbeat_safes_with_its_own_recorded_reason`이 확인한다. `eof_immediately_after_start_still_finishes_the_created_record`도 같은 보조 함수를 사용한다. station과 engine_client는 필요한 상수를 재노출한다. 정책 등록은 병합 때 주도 세션 몫이다. |

G4는 초기화 응답을 시험 감독기에 확보한 뒤 실행을 시작한다. 결함 시뮬레이터가 열린 일지를 OS에 동기화해 무응답 접수를 알린 뒤 그 엔진만 끝낸다. 코드 99와 EOF 안전 일지, 미완 기록을 확인한다. 같은 파일의 준비·정리가 거꾸로 주어지는 기존 기록도 한 결과로 보존하고, 같은 준비가 두 번 닫히면 둘째 결과를 따로 둔다. 동시에 겹쳐 연 범위는 거부한다.

| 검토 결함과 판정 | 시험 | 이 시험의 단언이 잡는 변이 |
|---|---|---|
| D F4·F15 / D2 F5 | `unresolved_without_projection_keeps_the_raw_command_and_no_duration` | 투영이 없는 동작에서 원문과 상태를 가리거나 실제 트리 행의 `풀리지 않음` 글·오류 아이콘을 지우거나, 계획 길이 0을 대신 넣는다. |
| D F4·F15 / D2 F5 | `selected_other_document_owns_help_and_non_command_state` | 선택한 다른 파일의 선언 대신 활성 파일의 선언을 보여 주거나, 실제 화면에서 `벤더 고유`의 Info 라벨과 선언되지 않은 설명의 `설명: 제공 안 됨` Info 라벨을 생략한다. 작성된 제목은 원문 그대로다. |
| D F4·F15 / D2 F5 | `all_ten_hand_forms_preserve_the_declared_fields_and_raw_arguments` | 선언을 못 푼 폼의 원문과 별개로, 실제 그린 행에서 `풀리지 않음`과 오류 아이콘을 빼 버린다. |
| D F5·F16 | `reversed_requests_and_every_changed_key_are_ignored` | 새 답을 기대한 뒤 앞의 필드/도움말을 남기거나, 같은 줄의 옛 요청 번호나 문서·판·레지스트리·입력·문맥이 다른 답을 받아들인다. 마지막 수락 번호와 그 답에만 있는 NoProfile 한계를 직접 확인한다. |
| D F7·F31 / 판정 52 | `a_pending_command_reissues_one_form_after_the_selected_analysis_is_published` | 프로필을 바꿔 실제 분석이 진행 중일 때 다음 명령 줄을 선택했는데 이를 미해결 동작이나 이전 폼으로 보인다. 발행 후 그 줄에 요청을 다시 하지 않거나, 그리기마다 거듭 요청해도 실패한다. |
| D F7·F31 / K24 | `visible_lines_follow_the_last_paint_across_a_source_replacement` | 새 빈 source가 설치된 직후에 지난 paint의 행 index를 새 목록으로 번역하여 원래 줄을 잃는다. 다음 paint에서 빈 행과 찾는 중 아이콘을 확인한다. |
| D F8 / K25 | `searching_stale_unavailable_and_current_keep_their_meanings` | 레지스트리의 프로젝트 파일 문제가 고정된 사유·아이콘과 다르게 표시되거나, DUT 층만 빠졌을 때 전체 폼과 현재 상태가 사라진다. |
| D F10·F15 / K21 | `loop_values_and_skip_reason_come_from_the_plan_rows` | 반복 계획 값 2와 5에 존재하지 않는 현재 회차를 덧붙이거나, 건너뜀을 기록의 판정으로 바꾸거나, FeatureMissing의 이유 또는 아이콘을 잃는다. |
| D F15 / D2 F11 / K21·K22 | `literal_projections_keep_cards_parts_windows_and_resource_lanes` | 제품 카드 행에서 계획·상대·기준 동작 지령 또는 모름(장비 동작)을 누락하거나, 알 수 없는 길이를 0으로 표시한다. 창과 자원 레인의 원래 계획 값도 확인한다. |
| D F17·F26 | `freshness_and_refusal_are_visible_and_never_edit` | 방금 분석한 문서에 실제 패치를 가한 직후에도 단계 이동을 허용하거나, 거부 알림을 그리면서 낡음 표시를 없앤다. 두 StatusLabel의 그리기 경계를 동시에 확인한다. |
| D F18·F31 / K30 | `invalid_tokens_keep_the_draft_with_one_notice_and_no_history` | 참조 다음에 인자 또는 주석을 허용해 한 값 밖의 원문이 필드를 통과한다. 거부된 초안은 남고 필드에는 이유 한 번과 오류 아이콘만 있어야 한다. |
| D F21·F23 | `form_failures_show_the_known_reason_and_help_failure_preserves_the_form` | 도움말 원천 실패를 생략한 메타데이터로 보이거나 쓸 수 있는 폼까지 지운다. 수락한 요청의 SourceMismatch를 Rust Debug 문자열로 바꾸거나 그때 앞 필드를 남겨도 실패한다. |
| D F25 / K28 / D2 F5 | `token_edits_and_optional_insertion_preview_save_and_undo_exactly` | 원문에 아직 없는 선택 인자에 초안을 쓰자마자 설정 안 함을 지우거나, 선택 매개변수의 필수 여부를 Rust true/false로 쓰거나, 실제 행의 미리보기를 생략하거나, 적용 전부터 원문을 바꾼다. |
| D F26 / D2 F7 | `searching_stale_unavailable_and_current_keep_their_meanings` | 문서 판이 바뀐 뒤 폼의 이전 초안을 적용하거나, 적용 거부가 낡음 라벨을 덮어쓴다. 두 라벨의 실물 요소와 원문 불변을 확인한다. |
| D F27 / D2 F5 | `leaving_a_loop_reports_reparented_comment_and_reindented_old_lines` | 실제 이동에서 소속 바뀜과 들여쓰기만 바뀜의 줄 수와 아이콘을 바꾸거나, 되돌린 뒤 지난 판의 이동 알림을 남긴다. |
| D2 F6 | `keyboard_card_selection_and_move_button_apply_one_reversible_edit` | 키보드로 카드·위로 옮기기 단추에 닿지 못하거나 Enter가 두 줄을 한 번에 옮기지 못한다. 한 번의 undo가 원래 바이트를 복구해야 한다. |
| D2 F6 | `keyboard_form_edit_keeps_a_draft_until_the_apply_button_is_activated` | Tab으로 실제 입력칸·적용 단추에 닿지 못하거나, 13 V를 타이핑하면서 원문을 먼저 덮거나, Enter로 적용한 뒤 한 번에 되돌릴 수 없다. |
| D2 F6·F12 | `the_problems_key_reveals_and_focuses_the_bottom_panel` | 명령 패널을 오른쪽 밖에 등록하거나, 가운데 편집기에서 영역 키와 Tab만으로 오른쪽 명령 패널에 닿을 수 없다. 이어서 문제 패널 키와 아래 위치·초점까지 확인한다. |
| K25·K26 | `an_unbound_dut_reference_keeps_its_source_card_without_a_finding` | 분석에 미해결 진단이 없다는 이유로 DUT 참조를 쓴 원문 동작을 누락하거나, 주석의 $dut 글을 같은 방법으로 동작 카드로 만든다. 실제 토큰 분류와 화면 행을 확인한다. |
| K25 | `published_forms_and_projection_use_the_same_profile_sources_and_whole_key` | 실제 지정 프로필의 읽기 실패를 숨기거나, 원인·경로·실패 상세를 빼거나, 유효한 레지스트리 층의 투영·폼까지 없앤다. DUT를 묶은 실행 계획은 이 상태에서 없어야 한다. |

| 결함 | 고친 결과 | 시험 | 잡는 변이 |
|---|---|---|---|
| D F4·D2 F1 | 도표의 상태 머리와 DUT 층에 문구와 아이콘을 함께 그린다. 문제 패널은 머리와 층·진단 행에 실제 상태 아이콘을 그린다. 현재의 체크 아이콘에는 정보 색조를 쓴다. | `new_key_and_old_geometry_are_never_published_together`, `real_unbound_projection_keeps_unresolved_verbs_and_profile_values_in_source_order`, `real_project_groups_open_files_and_preserves_location_on_enter` | 현재·낡음·쓸 수 없음의 StatusLabel 아이콘/글을 바꾸거나 문제 층·진단 아이콘을 생략 |
| D F6·D2 F4 | 준비 중에는 새 분석 키와 옛 사슬을 함께 발행하지 않는다. 현재 키가 준비되면 키와 사슬을 함께 교체하고 낡은 응답은 버린다. 문제 패널의 이전 상태도 현재로 보이지 않는다. | `new_key_and_old_geometry_are_never_published_together`, `a_context_change_marks_the_previous_publication_and_a_new_key_restores_counts` | 1 s 행을 5 s의 새 키로 표시하거나 낡은 문제를 현재로 표시 |
| D F9·K25·K26 | DUT가 없어도 묶이지 않은 투영을 보인다. 노드 없는 미해석 동사와 DUT 참조는 원문 순서와 소속에 삽입하고 이미 투영된 줄은 하나만 남긴다. | `real_unbound_projection_keeps_unresolved_verbs_and_profile_values_in_source_order` | 없는 동사나 $dut 참조를 두 wait 사이에서 누락·중복하거나 풀리지 않음과 빨간 오류 아이콘을 제거 |
| D F10·D2 F2 | 건너뜀 계획의 제목에 계획 단계와 번역된 이유, 정보 아이콘을 붙인다. | `hand_projection_draws_single_and_delayed_windows_and_relative_holds` | 기계 철자 not_applicable만 표시하거나 계획 라벨 생략 |
| D F11 | 문제 패널은 Unavailable에도 층별 신선도를 싣는다. DUT를 고른 뒤 지난 DUT 선택 상태와 새 텍스트 층의 차이를 구분한다. | `a_context_change_marks_the_previous_publication_and_a_new_key_restores_counts` | DUT 프로필을 고르지 않음이 현재로 남거나 동일 텍스트 층의 수까지 낡음으로 바꿈 |
| D F12·D2 F5·F11·K21 | 도표의 간격이 단계 보기와 같은 기준점과 단위를 사용한다. 동작에 붙은 창은 동작 지령부터 응답까지의 경계 설명도 보존한다. | `hand_projection_draws_single_and_delayed_windows_and_relative_holds`, `new_key_and_old_geometry_are_never_published_together` | 창 지연의 상대를 가상으로 바꾸거나 200 ms의 동작 지령 기준을 생략 |
| D F13 | 준비 도중 찾는 중, 새 키의 현재, 지난 키의 낡음, 레지스트리 읽기 사유의 쓸 수 없음을 각각 확인한다. | `new_key_and_old_geometry_are_never_published_together` | 모든 상태를 현재로 보내거나 쓸 수 없음에 원인을 넣지 않음 |
| D F14 | 겹친 레인의 시작·끝 행 인덱스를 손 기준 [0,4)와 [1,5)에 대조하고 각 stop의 실제 줄 번호를 확인한다. | `million_repeats_and_overlapping_lanes_keep_source_occurrences` | 두 레인 모두 첫 stop에서 끝내거나 끝점을 한 칸 당김 |
| D F15·D2 F5·K24 | 그린 문제 트리 행의 label·detail·icon에서 진단과 신선도, DUT 없는 층의 사유를 확인한다. 도표도 타임라인에 실제로 넘기는 라벨을 읽는다. | `real_project_groups_open_files_and_preserves_location_on_enter`, `a_context_change_marks_the_previous_publication_and_a_new_key_restores_counts`, `hand_projection_draws_single_and_delayed_windows_and_relative_holds` | Unavailable 층을 문제 0으로 표시하거나 경고 글·아이콘 또는 상대 기준을 제거 |
| D F21·K22 | 다른 파일의 투영 줄에 알려진 원문 파일 번호와 바이트 범위를 표시한다. | `a_projected_line_in_another_file_keeps_its_exact_source_range` | 알려진 원문 위치를 제공 안 됨으로 바꾸거나 다른 파일의 같은 오프셋을 현재 문서에서 읽음 |
| D F23·D2 F7 | 도표의 레인 끝에 사람이 읽을 파일 번호·줄 위치를 표시하고 층 실패와 투영 오류도 알려진 원인으로 표시한다. | `million_repeats_and_overlapping_lanes_keep_source_occurrences`, `new_key_and_old_geometry_are_never_published_together` | LineId의 Debug 문자열을 내거나 레지스트리 실패 이유를 기계적 enum 이름으로 표시 |
| D F28 | 남이 사슬 상자 없는 줄을 고르면 내부 강조와 실제 트리 선택을 함께 없앤다. | `outside_selection_reveals_the_fold_and_self_selection_emits_once` | highlighted만 비워 앞 행이 실제로 선택된 상태로 남음 |
| D F29 | 문제 행 ID는 파일·줄·진단 내용에 결속되며 재준비 세대에서 유지된다. 문서와 발행 분석의 판이 다르면 그 분석의 오프셋으로 새 글을 읽지 않는다. | `real_project_groups_open_files_and_preserves_location_on_enter`, `outdated_findings_are_not_located_in_a_shorter_revision` | 같은 문서를 다시 준비할 때 선택을 잃거나 Enter가 다른 진단으로 이동, 판이 지난 진단을 짧아진 원문으로 읽어 패널 전체 오류 |
| D F31 | 레인에 계획·상대·동작 지령 기준을 붙인다. 원문 뷰에서 외부 선택의 실제 커서·강조·포커스와 IME 조합을 확인한다. | `million_repeats_and_overlapping_lanes_keep_source_occurrences`, `the_second_view_selects_a_real_line_of_the_current_document`, `an_indented_line_is_revealed_at_its_first_byte_without_selection_feedback`, `own_tag_other_document_and_a_vanished_line_leave_the_editor_in_place` | 줄 선택을 다시 발행하거나 포커스를 빼앗음, 조합 중 이동, 남의 문서/사라진 줄을 따라감, 살아 있는 줄을 낡은 바이트로 이동 |
| D2 F10 | 실제 10,000개 노드의 긴 사슬과 타임라인에서 보이는 창의 행만 만들고 그리는 수를 확인한다. | `long_projected_chain_materializes_only_visible_rows` | 모든 행을 한 번에 구성하고 몇 줄만 보여 줌 |

K21은 계획 · 상대 · 기준 · 길이, 계획 · 건너뜀(해당 없음/필요한 기능 없음)과 기준점 동작 지령·앞 줄 끝·call 끝·조건 성립·창 시작을 원래 위치별로 사용한다. K22에 따라 원문 위치에는 실제 범위를, 모르는 길이에는 모름(원인)을 표시한다. D2 F9의 조립 시험은 앱 담당자의 별도 변경이다.

| 검토·판정 | 시험 함수 | 관찰과 잡는 변이 |
|---|---|---|
| D F1, K21(마) | hbs_view_results의 `open_compare_follow_edit_delete_and_limit_keep_korean_crlf_identity`, `a_record_path_uses_its_own_open_answer_and_forgets_the_alias_on_close` | 원문이 열리기 전과 닫힌 뒤는 문서가 열려 있지 않음, 실제로 열거나 비교하는 동안은 찾는 중. 그린 행의 줄 설명과 동일·이동·삭제·한도·닫힘을 확인한다. 닫힌 줄을 영구 검색 중으로 만드는 변경을 잡는다. |
| D F2, K21(가), K23 | hbs_runs의 `three_history_folders_include_an_unreadable_record_in_name_order`, hbs_view_results의 `recorded_evidence_channels_history_and_actual_stage_survive_presentation` | 디스크의 시뮬레이션·벤치 머리와 없는 기록에서 target/source와 폴더를 확인한다. 결과·이력의 그린 행은 기록 UTC, 단계, 원천, 폴더, 아이콘을 보인다. 벤치를 시뮬레이션으로 고정하거나 읽지 못한 머리에 값을 넣으면 실패한다. |
| D F3·F4, D2 F1·F5, K21(나), K24 | hbs_view_run의 `run_panel_keeps_the_simulation_source_frames_and_separate_stop_states`, `refusal_engine_end_and_control_error_render_their_own_cause_and_icon`, `four_scope_choices_follow_the_current_outline_and_stay_in_one_file`. hbs_view_results의 `recorded_evidence_channels_history_and_actual_stage_survive_presentation`, `result_tree_gives_failures_and_every_recorded_end_their_distinct_words` | 실제 StatusLabel 아이콘 파일과 글의 debug_bounds, TreeFrame의 paint가 만든 label/detail/icon을 본다. 실행 단계·상태·테스트/그룹/step 프레임, 설정의 단계·벤치 불가, 거부/제어 오류의 아이콘·원인, 테스트·파일의 준비 실패/정리 실패/엔진이 해제, 채널 끝 상태 네 낱말이다. Error를 Info로 바꾸거나 렌더에서 상태/단계/프레임/실패 행을 빼면 실패한다. |
| D F19 | hbstudio의 `the_real_example_saves_runs_follows_moves_reruns_and_refuses_changed_bytes` | 통과 기록 둘을 만든 뒤 파일 바이트를 바꾸어 진짜 엔진의 거부를 받는다. 실행·결과 두 보기에 엔진 원문, 현재 결과 없음, 이력 둘을 확인한다. 과거 결과가 현재 결과로 남으면 실패한다. |
| D F20, K22 | hbs_view_results의 `tree_rows_name_stimulus_verification_and_the_clock_of_each_recorded_interval`, `result_tree_gives_failures_and_every_recorded_end_their_distinct_words` | 확인 수준·자극·간격과 각각의 시계, 파일/테스트 정리 실패 글을 분리한다. 값·출처·간격에 제공 안 됨을 쓰거나 파일 정리 실패로 바꾸면 실패한다. 별도 `a_recorded_arm_refusal_keeps_the_reason_time_and_clock`은 무장 거부의 원문 있는 경우·없는 경우와 기록 시각·시계·Warning을 실제 행에서 확인한다. |
| D F22·F23, D2 F7 | hbs_view_run의 `a_missing_document_explains_the_unavailable_scope_and_its_confirm_action`, `failed_save_keeps_foreign_bytes_and_starts_no_session`, `refusal_engine_end_and_control_error_render_their_own_cause_and_icon`. hbs_engine_client의 `an_unobserved_end_and_a_remote_unknown_start_keep_different_causes` | 활성 문서가 없으면 구체적 범위 불가/확인 불가, 저장 중 충돌은 한국어 이유와 외부 바이트 보존·엔진 미시작을 확인한다. 원인 없는 종료는 알 수 없음, Remote는 실제 코드·원문을 보존한다. 영구 검색 중·Debug 에러 이름·원문 누락을 잡는다. |
| D F24 | hbstudio의 `the_real_example_saves_runs_follows_moves_reruns_and_refuses_changed_bytes` | 설치한 테스트 엔진을 잠시 옮기고 재실행하면 그 경로의 Missing. 복원 뒤 명시적으로 시작하면 정식 자식의 OS 종료 0을 받는다. 이전 실패가 다음 사용자의 시도를 막으면 실패한다. |
| D F30 | hbstudio의 `a_confirm_from_the_previous_profile_list_keeps_the_new_selection_and_names_the_stale_list` | 다시 검색해 세대가 바뀐 목록의 확정 사건은 이전 DUT를 그대로 두고 목록이 바뀌었다는 Warning을 낸다. 묵살하거나 옛 값을 적용하면 실패한다. |
| D2 F3, K29 | hbstudio의 `both_stop_commands_send_one_request_and_show_acknowledgement_then_completion` | 실제 프로세스인 hbs-peer를 제어 상대에 둔 서로 다른 두 세션에서 본문 테스트 프레임 뒤 Shift-F5와 그린 정지 단추 중앙을 각각 누른다. 재생 대화록은 실제 정지 요청을 받은 뒤에만 요청 확인과 종료를 보낸다. 수신 일지의 해당 실행 id가 든 정확한 run.stop 요청 한 줄, 같은 RunId의 모델 상태와 실행 패널의 정지 요청됨 → 정지 완료, 손으로 쓴 완전한 중단 기록을 실제 결과 모델로 읽음, 실제 자식 종료 0을 각각 확인한다. 실행 중 DUT 고르기도 쓸 수 없음(실행 중)이다. 키 또는 단추 접선 제거, 요청/종료 상태 합침, 다른 실행 id, 손 기록의 중단 판정 누락, DUT 가드 제거를 잡는다. 창 닫기 사례만 정식 hbs.exe + NoReply 시뮬레이터로 제어 EOF·안전화·실제 기록·종료를 검증한다. |
| D2 F8·F9 | hbstudio의 `the_profile_picker_preserves_the_bench_and_completion_adds_both_edits_together`, `the_real_example_saves_runs_follows_moves_reruns_and_refuses_changed_bytes`. hbs_view_run의 `four_scope_choices_follow_the_current_outline_and_stay_in_one_file` | 실제 설정 트리에서 Home·Down·Enter로 한 테스트를 고른 뒤 파일 범위와 Tab·Enter로 실행한다. DUT 선택 전후 검증은 Bench 층의 원문 띠, 분석 상태, 신선도와 배선이다. 키 핸들러를 빼거나 문법 층만 갱신하면 실패한다. |
| K27 | hbs_plan의 `target_quantities_and_raw_text_use_the_catalog_grammar_without_losing_quotes`, `settings_cases_preserve_written_filled_missing_and_refused_values` | 범위와 견줄 수 없는 양은 Incomparable, 같은 단위에서 범위를 벗어난 값은 OutOfRange이다. 두 거부를 합치면 실패한다. |

- 기록 머리·이력의 벽시계에는 위치 `기록`과 `UTC`를 쓴다. 실행 상태는 `세션 시작 중`, `시작 중`, `실행 중`, `정지 요청됨`, `정지 완료`, `끝남`, `진행 중인 실행 없음`이다. 닫힌 문서의 줄 상태는 `문서가 열려 있지 않음`이다.
- 계획의 건너뜀 이유는 `해당 없음`, `필요한 기능 없음`이다. 기준은 `동작 지령`, `앞 줄 끝`, `call 끝`, `조건 성립`, `창 시작`, 위치는 `계획`, 시계는 `상대`다. 사람 단위 길이와 `모름(이유)`를 공통으로 쓰고 동작 아래 창에 `(동작 지령부터 응답까지)`를 붙인다.
- 기록 빈자리 변경은 역할 드라이버, 판정 값·출처, 측정/기록의 시계, 측정 구간의 이른 경계, 최장 표본 간격, 첨부 경로/항목 수, 무장 거부의 선택 이유다. 각 자리에 `알 수 없음`과 대상 낱말을 쓴다. 읽을 수 없는 이력 머리에서는 대상/원천을 `알 수 없음`으로 보인다. 
- ux.md 3절에 공용 아이콘과 편집 상태를 합쳤다. 현재 Success(중립 색조), 낡음 Refresh, 찾는 중 Search, 쓸 수 없음 Warning, 풀리지 않음 Error, 계획 건너뜀 Info이다. 표식은 상태 라벨 자체의 아이콘과 글에 붙고 그린 행은 TreeFrame이 낸다.

- E F5의 G쪽을 고쳤다. 실행 패널의 빈 상태는 정보 아이콘과 `진행 중인 실행 없음`을 표시한다. 측정 구간의 이른 경계가 없으면 `측정 · 알 수 없음..〈끝〉 ns · 〈시계〉`로 보인다. 시작 거부·제어 오류는 실제 사유를, OS 종료 원인이 없으면 `엔진 종료 · 알 수 없음`을 표시한다. `refusal_engine_end_and_control_error_render_their_own_cause_and_icon`은 같은 종료 글로 합치거나 원문·아이콘을 빼는 변이를 잡고, `failed_save_keeps_foreign_bytes_and_starts_no_session`은 저장 충돌을 Rust 이름으로 바꾸거나 외부 바이트를 덮어쓴 채 실행하는 변이를 잡는다.
- 계획 카드의 반복은 선언에 있는 횟수, 슬롯 또는 값 목록을 표시한다. 예컨대 `반복 값 2, 5`이며 현재 회차 행은 없다. 길이는 단계와 도표 모두 `모름(장비 동작)`, `모름(조건 대기)`, `모름(슬롯 N)`으로 원인을 보인다. `loop_values_and_skip_reason_come_from_the_plan_rows`는 계획 반복 값에 현재 회차를 덧붙이는 변이를, `literal_projections_keep_cards_parts_windows_and_resource_lanes`는 모르는 길이를 0으로 표시하는 변이를 잡는다.
- 원문 줄을 구할 수 없을 때 단계 카드는 원문 또는 원문 줄을 `알 수 없음`으로 보인다. 다른 파일 위치를 아는 도표는 실제 파일 번호와 바이트 범위를 표시한다. `a_projected_line_in_another_file_keeps_its_exact_source_range`가 외부 원문 위치를 생략하는 변이를 잡는다.
- 명령 폼의 `제공 안 됨`은 팩이 생략한 선택 선언인 제목·설명·매개변수 도움말·선언 범위·기본값에 쓴다. 그 밖에는 실제 상황에 따라 `효과 분류 없음`, `이름 없는 인자`, `단위 없음`, `묶인 한계 없음`, `묶음 없음`, `도움말: 쓸 수 없음(사유)`을 쓴다. 묶은 한계의 최소값·제공 주체·원천·정격 최소값을 알 수 없으면 `알 수 없음`이다. 원문에 없는 선택 인자는 적용 전까지 `설정 안 함`이다. `selected_other_document_owns_help_and_non_command_state`는 생략한 팩 설명의 정보 아이콘·글이 사라지는 변이를, `form_failures_show_the_known_reason_and_help_failure_preserves_the_form`은 해석 실패를 메타데이터 생략으로 보이는 변이를 잡는다.
- 기록·이력의 시작 시각에는 `기록`과 `UTC`를 붙인다. 기록 판정의 값·출처, 측정의 이른 경계와 가장 긴 표본 간격, 시계 이름, 역할의 드라이버, 첨부 경로·항목 수, 무장 거부 이유, 읽지 못한 이력의 대상·원천은 각각 알 수 없다는 사실을 표시한다. 측정·창·유지·장벽·간격은 실제 시계와 함께 보인다. `tree_rows_name_stimulus_verification_and_the_clock_of_each_recorded_interval`은 없는 판정 값·출처·간격을 만들어 내거나, 기록 창과 측정을 같은 위치로 표시하는 변이를 잡는다. `a_recorded_arm_refusal_keeps_the_reason_time_and_clock`은 무장 거부에 없는 이유를 보태거나 기록 시계·거부 아이콘을 누락하는 변이를 잡는다.

실행 설정의 `four_scope_choices_follow_the_current_outline_and_stay_in_one_file`은 DUT 선택 뒤 Shift+Tab과 Enter로 닫기 한 번을 확인한다. `a_missing_document_explains_the_unavailable_scope_and_its_confirm_action`은 확인할 수 없을 때 Tab과 Enter로 닫는지를 본다.

| 검토 결함 | 처리와 근거 |
|---|---|
| E F1 | 고침. S3-ON 뒤 실제 벤치 대상·무장 경로와 매칭되도록 CLI·엔진 계약을 고쳤다. 관문 표는 실제로 확인한 시험과 범위를 가리킨다. 현재형으로 남아 있던 단계 거부를 바로잡았다. |
| E F2 | 고침. 링크 적합성의 현 구현과 엔진 제어 모드가 지원하는 simulated 대상을 적었다. 엔진 모드의 벤치 세션은 판정 65·ADR 0032의 4단계 몫이다. |
| E F6 | 고침. `bench_end_states_follow_the_tests_and_model_status_belongs_to_simulation`은 벤치 결과에 시뮬레이션 상태가 섞이거나 지령됨·실패·알 수 없음이 숨는 변이를 잡는다. `every_reply_of_the_variants_maps_as_the_table_says`는 판이 다른 안전 계획 저장 답을 완료로 인정하는 변이를 잡는다. |
| E F6 · N6c | `replayed_driver_and_independent_twin_match_typed_values_safety_and_exact_journals`는 드라이버·쌍둥이의 타입 값이나 실제 안전 일지의 차이를, `a_well_formed_wrong_byte_peer_state_fails_the_independent_twin_comparison`는 형식만 맞는 잘못된 바이트를 승인하는 변이를 잡는다. `clean_eof_without_saved_safety_bytes_is_a_failure`는 정상 종료 코드로 안전 바이트가 없는 일을 가리는 변이를, `driver_clock_is_checked_before_an_independent_value_can_be_compared`는 드라이버 시계가 어긋난 값을 그대로 견주는 변이를 잡는다. |
| E F7 | 판정 K35. 당시 FAIL을 기록한 `4dff90f0`와 통과 커밋 `8421b605`의 이력을 보존했다. 수정 회차는 각 통과 커밋을 진행 표에서 따로 셌다. |

문서 확인은 K36대로 현재 계약과 코드·관문 표를 대조했다. 주도 세션이 병합 때 맡은 정책 등록과 설계 문장은 판정 64절 끝의 목록에 남는다.

<!-- S3-R evidence -->

### 3단계 최초 구현

안전 관문 통과 커밋은 `8421b605`, 벤치 경로를 켠 커밋은 `a62bc3c5`다. 이후 편집·분석·실행 모델과 결과 보기를 실제 조립에 연결했다. 마지막 S3-G5b에서 실제 엔진의 두 테스트 통과와 재실행, 입력 다이제스트 거부, 실행 중 창 닫기·중단 이력을 확인했다. 전체 행의 커밋과 핵심 gate 원문은 진행 표 및 각 꾸러미 절에 있다.

- S3-C2a a2: 장비 쪽 묶음 C 다섯 메서드, 선택 멤버 네 자리, 건강·안전화 이유 철자, 적합성 터널 주소, 독립 제어 프로토콜 타입과 철자, 바이트를 보존하는 제어 가림을 추가했다. 새 코덱은 지시대로 S3-N4w의 단계 경계다.
- 기존 A·B 기준 바이트는 변경하지 않았다. 하류의 리터럴과 오류·메서드 match를 맞췄다. 시뮬레이션 수신 분류는 기존 `DeviceEvent`만 Normal인 계약을 명시적으로 유지한다.

## 수용 기준별 근거

### S3-C2a a2

- 1·2: `tests/bundle_c/`의 메서드·건강·안전화 이유 표 고정 시험. C의 다섯 메서드와 알려진 철자를 빠짐없이 검사하고 단계 밖 메서드는 거부한다.
- 3: `Initialized`, `DeviceOpened`, `SafeChannel`의 선택 필드는 기존 자료에서 모두 None. wire 통합 시험 187개와 기존 byte roundtrip·생성 속성 시험 통과.
- 4: `tests/control/`이 메서드 8개, 대상 simulated 하나, 시작/거부/프레임/오류 철자와 독립 protocol=1을 고정한다. 벤치·디버그·안전 상태로 메시지는 없다.
- 5: 손으로 쓴 실제값/가림 줄을 직접 비교한다. 경로·판·run·시각 외 바이트와 미지의 멤버, UTF-8, 공백, 다이제스트를 보존하고 중복 키를 거부한다.
- 6: 새 몸의 encode/decode, 새 선택 필드가 있는 기존 몸은 명시적인 `NotInThisStage`. 옛 필드만 있는 몸은 기존 코덱을 쓴다.
- 7: 전체 핵심 gate에서 CLI와 시뮬레이터의 기존 시험 통과. 시뮬레이터 시험은 C 메서드 각각에 params 없음/배열/객체의 요청을 보내 기존 unsupported를 확인한다.
- 8: `hbs_wire.md` 24·25절과 12절 표. 출처·소비자·칸·본문 순서·손 기준 파일의 판·시나리오 교환·가림·심장박동·W-3 맞춤을 명시했다.
- 19·20: S3-X 범위의 27개 경로, 핵심 gate PASS, 보호 경로 변경 없음. 정책 등록은 아래 남은 몫이다.

새 시험의 잡는 변이:

| 시험 | 잡는 변이 |
|---|---|
| bundle_c_methods_have_independent_fixed_lanes | 취소/kick 우선순위 역전, 방향 또는 요청/알림 바뀜 |
| health_is_a_closed_spelling_table | 모르는 건강 철자를 healthy로 대신함 |
| safety_reasons_are_separate_from_rpc_error_codes | 장비 거부·세계 오류를 전송 오류로 합침 |
| tunnel_addresses_never_name_a_device_or_a_port | OS 주소/경로, 빈 id, 상한 초과 터널 id 허용 |
| new_device_bodies_are_explicit_codec_boundaries | 미구현 코덱이 성공으로 답함 |
| each_optional_member_selects_the_new_codec_boundary | 새 멤버를 읽지 않고 옛 몸으로 성공 처리 |
| control_methods_and_targets_are_fixed_and_independent | 단계 밖 벤치·디버그·안전 제어 도입, 칸/방향 바뀜 |
| response_and_frame_tables_preserve_their_distinctions | 거부 원인/프레임 구분 상실, 장비와 제어 오류 코드 충돌 |
| all_control_bodies_expose_the_pending_codec_boundary | 제어 몸 하나가 단계 경계 없이 성공 |
| only_the_listed_control_fields_change_and_all_other_bytes_stay | 다이제스트·제목·공백까지 가리거나 필요한 가변값을 남김 |
| unrelated_and_unknown_fields_remain_visible | 미지 멤버의 경로/run 재귀 가림, 중복 키를 정상 입력으로 수용 |

## 설계 결정과 이유

- 장비 표는 A 8개, B 5개 뒤에 C 5개를 붙였다. B 시험의 범위는 0..13, B 고정 목록은 8..13으로 바꾸었고 옛 철자 기대는 유지했다. C가 된 셋을 옛 "없는 메서드" 목록에서 뺐다.
- 터널은 `tunnel.write`(어댑터→호스트)와 `tunnel.read`(반대), 둘 다 손실 없는 Normal이다. `tunnel:` 뒤 ASCII id 1~64자는 OS 주소와 구분한다. 바이트는 소문자 hex다.
- 건강 철자는 healthy/unhealthy/unknown, 안전 이유는 unsupported/rejected/device_rejected/io/world_error다. 안전 이유는 RPC 오류 표를 바꾸지 않으며 세계 오류를 IO로 부르지 않는다. 세계 답 매핑은 wire 24.2절, S3-F1이 sim 29.2절과 본문에 적용한다.
- 제어 철자와 공개 타입은 wire 25절이다. 제어 오류 코드는 장비 1~6과 별도 101~107. 시작의 결과 불명은 클라이언트 값이며 wire 답으로 만들지 않았다. 이미지 대체·Job 확인·벤치 제어는 없다.
- 심장박동 주기 500 ms/엔진 한도 3,000 ms를 문서로 정했다. 여섯 주기의 여유이며 실시간 안전 보장은 아니다. 상수 코드는 a3/32a가 소유한다. 진행 credit은 클라이언트가 사건을 넘기는 future에서 돌려줘 별도 스레드·타이머 없이 상한을 지킨다.
- 제어선은 `DeviceOpened.control_lines`의 CTS/DSR/ring/carrier 관측값이다. DTR/RTS 요청값을 관측으로 대신하지 않는다.
- 추가 접점: a2 옛 지시가 주의를 준 `hbs_cli/src/intake.rs`에서 새 터널이 generic 방향·칸 조건 때문에 Normal로 바뀌었다. 기존 계약/기준/시험 기대를 유지하는 명시적 DeviceEvent 경계로 고쳤다. S3-X 범위 및 판정 24(5)의 작은 계약 정리로 CLI 21.3절과 wire 24.3절에 적었다. 수신 분류 시험의 기대와 fixture 바이트는 변경하지 않았다.

## gate 출력

S3-C2a a2, 세 번째 실행의 마지막 요약 원문:

```text
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

앞선 실패: 첫 실행은 새 시험 `unwrap_err()` 네 곳(clippy), 둘째 실행은 intake의 터널 분류 회귀(기존 시험). 각각 수정한 뒤 전체 핵심 gate를 다시 통과했다. 실행 로그는 작업 트리의 `target/s3-x/a2-gate-3.log`에 있다.

## 계약과 다른 점, 남은 것

최종 구현의 검증 범위와 주도 세션·소유자가 확인할 항목은 아래 “3단계 구현 마감”에 있다. 아래 개별 행에 쓰인 남은 일은 그 행을 인계할 때의 상태다.

- 아래 정책 파일 등록은 보호 경로 때문에 미완이다. a2 제품/문서/시험은 커밋했으나 정책 등록까지 완료했다고 세지 않는다.
- 새 코덱의 단계 표지는 계약대로 S3-N4w에서 없앤다. a2의 C 멤버는 아직 프로세스 본문으로 소비하지 않는다. COM 관측은 소유자 확인 필요이며 자동 시험으로 검증했다고 하지 않는다.
- S3-X의 나머지 모든 행은 진행 표에 없는 한 미완이다.

## 의존성과 lock 변경

외부 의존성·매니페스트·lock 변경과 가져온 코드가 없다. 주도 세션이 보호 정책을 고친 커밋은 판정 56의 `3ebc667e`다.

## 리드에게 요청

`hbs_wire.md` 25.5절에 열거한 새 전송 이름을 정책에 등록해야 한다. 특유 이름은 device.cancel/kick/health, tunnel.write/read, eof_deadline_ms, latency_bound_ms, control_lines, engine.initialize/heartbeat/shutdown, run.start/stop/progress/credit/finished, profile_chain, input_sha256, output_parent, started_utc, exit_code다. 흔한 키의 전체 목록도 같은 절에 있다. CLI 52의 새 오류 글 표에 `이 단계에 메시지 코덱이 없다`를 더할 몫은 후속 b2에서 처리한다.

## 확인된 범위 충돌

- S3-C2a a2·r1은 지시서와 N 계획 6절에서 `tools/policy/wire-fields.txt`에 새 전송 필드를 등록하도록 요구한다. S3-X 지시서와 scope는 `tools/` 전체를 보호하고 허용한 protected 경로가 없다. 현재 파일은 묶음 A·B 이름만 담는다. 이 정책 파일은 수정하지 않았다. 해당 행을 닫으려면 주도 세션이 정책 변경의 담당과 시점을 정해야 한다. 이 충돌을 다른 독립 꾸러미 전체의 막힘으로 간주하지 않는다.

## S3-C2a r1의 추가 근거

- 변경: 계약 53의 무장/Job/신원/능력별 검증, 일시 정지/사다리/접속점/제어 잃음/기록부 실패/판정 없는 노드 오류, 선택 안전 이유/메시지 미지 멤버, 파일 범위 자리, 흐르는 fold와 저장소의 나열/입력 읽기/접기 입구를 추가했다. 신원 비교는 bench가 소유하며 record는 표식과 원문만 보존한다.
- 수용 9·12: 공개 타입과 고정 철자 시험. 검증 수준은 declared/self_simulated 둘, 개발 중과 실장비 verified 없음. 판은 1 그대로다.
- 수용 10: wire의 새 종류 7개, 새 선택 멤버와 flags/stage/fault/detail 각각의 encode/decode 단계 경계 시험. 새 필드를 무시하고 옛 값으로 성공시키지 않는다.
- 수용 11·15: 전체 핵심 gate의 기존 record/wire/run_store/engine/cli 시험 통과. 기존 byte fixture는 변경 없음. 리터럴은 None/빈 목록, FileResult 범위는 None으로 맞췄다. CLI의 새 StoreError/FoldError 문구도 기존 단위 시험 표에 추가했다.
- 수용 13·14: RecordFold의 입구와 나머지 시그니처, 26개 기존 기준 기록의 줄 수가 상한 아래임, suite의 파일 범위가 아직 None이며 결과와 종료 코드가 기준과 같음을 검사한다. 저장소 새 세 입구는 target 안 없는 경로에 대해 단계 오류이며 IO 부작용 없음.
- 수용 16: record 20절, wire 26절, run_store 15절 및 기존 열린 단계 표를 갱신했다. R1~R14, 바이트 차례, 옛 preflight 읽기, 벤치 종료 4, C2f r2 기준 형식, 원자적 입력 공개 경쟁과 새로운 읽기 표면을 명시했다.
- 설계: MAX_RECORD_LINES=1,000,000(머리/꼬리 포함, 파일마다). 줄 수 무한 입력과 결과 할당을 한정하며 기존 기준 26개보다 크다. 실제 집행은 N4r다. 시뮬레이션 머리에 arming이 없으면 무장 해당 없음으로 읽어 기존 바이트를 유지한다. Job 확인 실패는 bool false로 대신하지 않는다. 신원 필드는 배열로 중복/순서를 보존한다.
- 크기: 새 Header 메타데이터와 FileResult의 선택 범위는 Box로 담는다. 처음 gate의 large_enum_variant 두 건을 피하려고 allow를 달지 않고, 평소 없는 자료가 모든 사건/범위의 크기를 부풀리지 않도록 고쳤다.
- 의존성/lock/가져온 코드: 없음. 새 정상 bench 의존성도 추가하지 않았다.

새 시험이 잡는 변이:

| 시험 | 잡는 변이 |
|---|---|
| stage_three_spelling_tables_keep_their_distinctions | 실장비 검증 수준/개발 중 플래그 도입, received_message_lost와 reply_lost 합침, 상태 철자 바뀜 |
| streaming_fold_is_explicitly_unavailable_and_file_scopes_are_absent | 미구현 fold가 성공하거나 기존 파일 범위를 가짜 값으로 채움, 판 번호 상승 |
| every_frozen_record_fits_below_the_line_ceiling | 상한 변경 또는 기존 기준을 수용하지 못하는 상한 |
| every_new_record_kind_has_an_explicit_codec_boundary | 새 줄을 모르는 종류로만 버리거나 일부만 성공 처리 |
| new_header_members_cannot_be_ignored_or_written_as_old_headers | 무장/벤치/검증/플래그를 무시하고 성공 처리 |
| new_members_and_reason_spellings_have_no_silent_old_codec_path | 안전 이유/미지 멤버/새 거부·오류 낱말이 사라짐 |
| stage_three_surfaces_are_boundaries_without_filesystem_effects | 미구현 저장소 입구가 IO 오류나 빈 성공을 내거나 폴더를 만듦 |

r1 gate 출력의 마지막 요약:

```text
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

로그: `target/s3-x/r1-gate-2.log`. 첫 gate는 크기 경고 두 건으로 실패했고 수정 후 전체 재실행했다. 선행 컴파일에서 FoldError의 새 갈래를 빠짐없이 받는 속성 시험 세 곳도 맞췄다.

리드의 정책 등록 몫은 wire 26.3절이다: 특유 키 in_job, kill_on_close, breakaway, verification, unknown_fields, rehearsal와 같은 절의 일반 키 목록. 후속 b2의 CLI 글 표에 넣을 새 문장: `쓸 수 없음(이 단계에 없음)`, `hbs: <경로>: 쓸 수 없음(기록 줄 상한 <limit> 초과)`, `hbs: <기록>: 쓸 수 없음(기록 줄 상한 <limit> 초과, n <n>)`. StoreError::Fold는 기존 fold 문구로 이어진다. 실제 Job/무장/벤치의 안전성을 r1 시험이 검증했다는 주장은 없다.

## S3-C2a a3의 추가 근거

- 변경: EngineControl/ControlEvents, 준 경로로 띄우는 launch, 악수/시작/정지/심장박동/끝내기/EOF 닫기, next_event, 세 시작 갈래, 진행/끝남/이유 있는 엔진 끝/원문 stderr 사건과 typed 오류. 요청과 응답의 순수 DTO는 wire를 재공개하여 복제하지 않았다. 대상은 Simulated 하나다.
- 수용 17: 표면 시험에서 전 시그니처·시작 세 갈래·자료 타입·주기 500 ms를 고정한다. 내부 시험에서 모든 새 요청과 사건 읽기가 NotInThisStage, launch는 target 아래 없는 경로/빈 경로에서도 동일 단계 오류이며 파일 부작용 없음. 프로세스나 GUI를 띄우지 않았다.
- 수용 18: hbs_engine_client.md 전체. Cooperative/argv/경로 소유, 스레드·타이머·런타임·강제 종료 없음, 악수 판 거절, 세 시작 결과와 재전송 금지, 진행 credit 반환, 기록 결과 읽기, N 계획 8절의 가정 금지, 단계 상태와 후속 검증을 적었다.
- 설계: Reply는 송신 손잡이를 빌리지 않는 static future다. 대기 중에도 모델이 heartbeat/stop을 보낼 수 있다. 사건은 별도 단일 소비자가 next_event로 읽고 진행 credit 하나를 돌려준다. 별도 자동 펌프/타이머가 없다. 엔진의 글과 원문/미지 필드/진단 손실은 값으로 남긴다.
- 새 시험의 잡는 변이: every_pending_operation_reports_the_same_explicit_boundary(미구현 조작이 성공/빈 사건으로 답함), waiting_for_a_reply_does_not_borrow_the_sender(응답 대기가 손잡이를 빌려 heartbeat를 막음), the_public_surface_keeps_the_model_independent_of_rpc_io(시그니처·시작 세 갈래·상수의 계약 파손), launch_is_unavailable_before_any_path_or_process_operation(단계 표지 전에 IO 검사/실행이 일어남).
- 의존성과 lock/가져온 코드: 없음. S3-C0의 기존 등록과 dev futures executor를 쓴다.
- 남은 것: S3-N4c의 실제 제어, N4e의 실제 엔진 대화. a3의 표면 시험을 그 동작의 검증으로 세지 않는다.

마지막 gate 요약:

```text
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

로그: `target/s3-x/a3-gate-3.log`. 앞선 두 실패는 next 메서드의 Iterator 혼동(이름을 next_event로 고침), 시험 함수 포인터의 타입 복잡도(EventReply 별칭으로 고침)였다. 수정 뒤 전체 핵심 gate를 다시 통과했다.

## S3-N1의 추가 근거

- 수용 1: `safe_eof.rs`의 연결 close/drop, Events drop 뒤 명시적 close, `wait`와 0기한 `wait_until`/`reap_within` 시험. EOF를 받은 뒤에도 자식은 신호를 기다려 살아 있고, 해제 후 자기 코드 37과 `stdin EOF` 일지를 남긴다. 기존 run future 취소 시험에도 SafeOnEof를 더했다.
- 수용 2: SafeOnEof의 명시적 terminate는 살아 있는 자식과 손자 모두의 종료를 기다린다. 기존 Cooperative 시험은 ForceForbidden 뒤에도 살아 있음을 확인한다.
- 수용 3: 기존 root-exits와 capture-root-exits 시험을 두 Job 정책에 적용했다. 연결을 쥔 채 루트가 스스로 끝나면 stdout을 쥔 손자를 회수하고 wait가 완료된다.
- 수용 4: 부모 역할 프로세스가 Rust Drop 없이 exit한다. SafeOnEof 자식은 EOF 뒤 외부 신호까지 생존하고 코드 37로 끝난다. OwnedTree 자식은 자기 코드가 아닌 종료다. 부모 프로세스의 종료 신호를 먼저 보고, 자식 해제 뒤 파이프 worker까지 기다린다.
- 수용 5·6: 감독 아래 containment는 true/true/false, SafeOnEof 자식의 바로 위 Job은 true/false/false다. 자식 own_stamp와 Connection::stamp가 같고, 생성 시각을 바꾼 신원은 NotThatProcess이며 자식이 여전히 kick 요청에 답한다. 같은 신원은 Ended, 종료 후와 없는 PID는 Gone이고 연결의 저장된 신원은 보존된다.
- 수용 7·8: 모든 reserve 0..15의 큐 경계와 누계 시험. 실제 connect_device는 reserve 8·15에서 lossy/malformed/stderr 폭주 뒤 n개 Normal의 원래 차례와 모든 버림 누계를 지킨다. n+1개는 QueueFull 종결이다. serve_stdio도 lossy/malformed 폭주와 같은 경계를 실제 파이프로 확인한다. 서버의 입력에는 stderr 경로가 없다. reserve 16 이상은 launch 검사/AlreadyServing보다 먼저 InvalidReserve다.
- 수용 9·10: 실제 파이프에서 큰 프레임을 막고 Normal 16, Flow 8, Kick 8을 채웠다. 뒤에 받은 Urgent가 먼저 쓰이고 그다음 Kick→Flow→Normal이며 각 FIFO의 값과 차례가 맞다. Kick 초과 알림/요청은 QueueFull, 거부 요청은 id를 쓰지 않으며 끝난 뒤에는 Closed다.
- 수용 11~14: hbs_rpc src/tests의 단계 표지를 제거했다. 기존 계약·MCP·큐·프로세스 시험을 포함한 114개 시험이 통과했다. 새 통합 대상 없이 기존 transport 대상 안에 하위 모듈 둘을 더했다. TCP/장비/AI 실행 없음. 문서는 구현 상태, 시험 목록과 API 관찰 범위만 맞췄다.

시험별 잡는 변이(기존 시험의 reserve 0 전달, Job::new(true) 같은 기계적 맞춤은 기존 기대를 그대로 유지):

| 시험 | 잡는 변이 |
|---|---|
| a_safe_on_eof_launch_validates_the_executable_like_the_other_policies | SafeOnEof가 공통 실행 검사를 건너뜀 |
| only_a_reserve_at_or_above_capacity_is_refused_before_the_launch_checks | reserve 15 거절 또는 16 허용/검사 순서 역전 |
| an_invalid_reserve_is_refused_before_this_process_s_stdio_is_taken | InvalidReserve 전에 서빙 표시를 소비하거나 AlreadyServing을 반환 |
| every_reserve_preserves_normal_slots_under_all_lossy_kinds_and_stderr | stderr 또는 lossy 항목이 예약 칸을 소비하거나 버림 합계를 잃음 |
| releasing_safe_owners_delivers_eof_without_forcing_the_child | SafeOnEof Job에 kill-on-close를 설정하거나 Drop에서 정리 |
| dropping_safe_events_never_forces_the_child_and_wait_keeps_the_self_exit | 사건 스트림 해제가 프로세스를 강제로 종료 |
| explicit_safe_termination_waits_for_every_descendant | terminate가 루트만 끝내거나 자손의 종료 전에 완료 |
| abrupt_owner_exit_preserves_safe_children_and_kills_owned_children | 정책과 무관하게 부모 종료 시 자식을 함께 종료/생존시킴 |
| owned_root_exit_reaps_stdout_holding_descendant_before_wait_and_ended | SafeOnEof 루트 정상 종료 뒤 남은 자손을 정리하지 않음 |
| owned_capture_reaps_stdout_holding_descendant_on_root_exit | 캡처의 SafeOnEof 루트 종료 정리가 누락됨 |
| cancelling_capture_future_obeys_the_launch_policy | SafeOnEof 캡처 취소가 강제 종료하거나 stdin 소유를 유지 |
| a_process_stamp_names_the_same_child_and_rejects_a_different_creation_time | PID만 비교하여 생성 시각이 다른 프로세스를 끝냄/종료 후 신원을 바꿈 |
| kick_and_flow_have_independent_slots_and_urgent_overtakes_both | kick이 Flow 뒤로 감/칸을 공유/거부한 요청이 id를 소비 |
| launched_reserve_keeps_normal_events_after_lossy_and_stderr_floods | connect_device가 reserve를 큐에 전달하지 않거나 stderr가 예약 칸을 사용 |
| served_reserve_keeps_normal_events_after_lossy_and_malformed_floods | serve_stdio가 reserve를 전달하지 않거나 malformed가 예약 칸을 사용 |

설계와 제한:

- SafeOnEof는 기존 Job 정리 경로를 공유하되 kill-on-close 비트를 넣지 않는다. 소유자의 약한 참조로 루트 종료 정리를 요청하므로 소유자를 놓은 뒤에는 Job 정리가 살아남지 않는다. 새 설정·환경 변수·재시도·fallback 없음.
- 신원 조회는 GetProcessTimes의 생성 FILETIME을 하나의 u64로 보존한다. end_recorded는 OpenProcess로 연 같은 핸들로 비교/종료/대기한다. 없는 PID만 Gone으로 분류하고 다른 OS 실패는 원문 오류다. 프로세스 이름/전체 목록/창은 보지 않는다.
- 공식 API 문서 확인: [Job Objects](https://learn.microsoft.com/en-us/windows/win32/procthread/job-objects), [GetProcessTimes](https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-getprocesstimes), [Job limit flags](https://learn.microsoft.com/en-us/windows/win32/api/winnt/ns-winnt-jobobject_basic_limit_information). 가져온 코드 없음.
- 감독 Job은 breakaway를 금지한다. 허용된 Job에서의 CREATE_BREAKAWAY_FROM_JOB 성공·실패, Job 밖의 containment, OS 접근 거부 오류 경로와 Windows 외 실행은 자동 시험이 닿지 않았다. 시험용 우회는 없다. breakaway 실패는 Spawn 오류이고 플래그를 뺀 재시도는 코드에 없다.
- 바로 위 Job만 관측한다. SafeOnEof 소유자가 사라진 뒤 루트가 끝나면 남은 자손은 회수되지 않는다. end_recorded도 기록한 프로세스 하나만 대상으로 한다. 계약의 G7 한계를 닫았다고 하지 않는다.
- 새 의존성·기능·lock·정책 변경 없음. 기존 Windows 기능만으로 라이브러리 check를 통과했다.
- 좁은 첫 검증의 실패는 새 시험의 종료 사건 오분류와 해제 신호 누락이었다. QueueFull은 기존 Fault 종결로 세고, SafeOnEof 취소·부모 종료 시험의 해제를 명시하여 수정했다. 제품의 종료 규칙을 시험에 맞춰 바꾸지 않았다.

S3-N1 핵심 gate 첫 실행의 마지막 요약 원문:

```text
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

로그: `target/s3-x/n1-gate-1.log`. PASS 뒤 제품 트리를 바꾸지 않고 커밋했다.

### S3-N7

- 수용 1·2와 ACC-3.12: `behavior::every_replay_cell_moves_or_refuses_on_each_hand_plan`은 5행 × 6조작 전부를 `s1_boot`, `s3_cycle`, `suite`에서 실제로 부르고 도착 StepRef·이유·무변경을 확인한다. `behavior::every_live_cell_uses_the_observed_state_and_token_only`는 7행 × 6조작 전부를 같은 세 계획에서 부른다. 표를 기대값 생성에 쓰지 않고 손으로 적은 기대와 견준다. 기존 두 표 데이터·문서 대조 시험은 유지했다.
- 수용 3: 동작, 관측, 창, 블록 머리, 반복 머리, watch, 빈 블록, 선택 안 된 테스트, 선언·about·빈 줄의 이유를 검사한다. 여러 중단점이 같은 동작으로 옮겨지면 원래 줄을 넣은 차례로 보고한다. 그룹의 여러 펼침을 소스 줄 하나에 모두 보존한다.
- 수용 4·5: 실제 텍스트 편집과 undo가 준 새 판, 바탕 밖 파일, 입력 변경 뒤의 낡음은 되돌릴 수 없다. Stop은 자리를 유지한다. 다시 붙이기는 대응만 읽고 사라진 줄을 Lost로 남기며 새 Set의 중복만 처음 차례로 없앤다.
- 수용 6·7: 두 손 계획의 반복 회차와 중첩 반복의 경로를 검사한다. C4p의 백만 회 계획을 공개 API로 걷고 범위를 나간다. 별도 내부 손 노드 색인은 Continue/StepOut의 탐색 수가 정적 노드 수의 상수 배 이내임을 확인한다. 계획은 펼치지 않고 색인과 회차 커서만 보관한다. 실행 거울은 알 수 없는 위치를 원문 Unplaced로, 모르는 보고를 원문과 마지막 토큰 그대로 보존한다.
- 수용 8·9: debug의 src/tests에 단계 표지가 없다. 기존 조작·이유·표 데이터는 그대로이며, 판정 16절이 허용한 두 이유 `watch`, `empty-block`만 추가했다. 공개 오류의 단계 표지 갈래를 제거하고 본문 상태와 시험 목록을 문서에 맞췄다.
- 수용 10: 단위 시험 5개와 통합 시험 47개가 통과했다. 아래는 새 시험 및 의미가 바뀐 시험의 변이 이름이다. 변이를 실제 주입한 실행 결과라는 뜻은 아니다.

| 시험 | 잡는 변이 |
|---|---|
| behavior::every_replay_cell_moves_or_refuses_on_each_hand_plan | 표 칸의 거부/도착 혼동, StepOver의 프레임 진입, StepOut의 teardown 누락 |
| behavior::every_live_cell_uses_the_observed_state_and_token_only | 진행 중 step 허용, 상태를 요청 자체로 변경, 마지막 토큰 대신 기본 토큰 |
| behavior::mirrors_keep_unknown_reports_and_replace_tokens_without_inventing_positions | 알 수 없는 보고 삭제, 반복 회차를 지워 위치로 수락, None 토큰을 이전 값으로 채움 |
| behavior::observation_rows_unknown_paths_and_unselected_nodes_stay_unplaced | 관측 줄·선택 안 된 노드·여분 경로를 실행 자리로 수락 |
| behavior::repeats_and_for_each_keep_node_identity_and_insert_exact_rounds | 반복 경로의 0 기반 회차 또는 잘못된 Iter 삽입 위치 |
| behavior::freshness_is_sticky_and_empty_selection_has_no_file_scope_positions | 같은 글로 undo하면 현재가 됨, 판 변경 무시, 빈 선택에서 파일 setup 실행 |
| behavior::invalid_file_numbers_and_duplicate_documents_are_rejected | 없는 파일이나 중복 문서/바탕을 조용히 수락 |
| behavior::the_million_cycle_fixture_stays_folded_when_stepping_and_leaving | 큰 반복의 다음 회차 누락 또는 StepOut이 반복 안에서 멈춤 |
| resolution::resolution_moves_windows_and_block_heads_and_preserves_reasons | 창 줄을 독립 자리로 만듦, watch/빈 블록 이유 혼동, 선택 밖 중단점 활성화 |
| resolution::for_each_and_call_windows_resolve_without_iteration_positions | 반복 머리·call 창의 중단점에 실행 회차를 지어 넣음 |
| resolution::steps_stop_at_first_crossed_breakpoint_and_report_all_aliases_in_set_order | StepOver/Out이 안쪽 중단점을 건너뜀, 옮긴 원래 줄 순서 유실 |
| resolution::leaving_a_group_uses_its_frame_and_does_not_skip_the_next_iteration | 그룹 StepOut이 다음 반복을 건너뜀 |
| resolution::reattachment_keeps_lost_lineage_and_deduplicates_new_sets_stably | Lost를 제거/재연결하거나 중복 새 Set의 마지막 것을 유지 |
| resolution::reattachment_preserves_first_insertion_under_many_to_one_maps | 다대일 대응에서 입력 순서 대신 줄 번호로 정렬 |
| index::tests::nested_loop_counts_use_outer_values_and_validate_round_placement | 안쪽 횟수의 바깥 for-each 바인딩 무시, 0회/범위 밖 위치 수락 |
| index::tests::unknown_counts_block_crossing_but_reported_positive_rounds_remain_places | 모르는 횟수를 0 또는 1로 바꿈, 실행이 보고한 양의 회차를 무조건 거절 |
| index::tests::repeated_source_lines_keep_every_selected_expansion_in_plan_order | 같은 소스 줄의 둘째 펼침을 잃거나 선택 밖 펼침 포함 |
| walk::tests::a_million_rounds_are_skipped_in_static_node_work | 중단점 없는 반복을 회차마다 탐색 |
| replay::tests::a_failed_arrival_keeps_the_exact_position_and_can_still_stop | rounds-unknown 거부 전에 커서를 일부 전진 |
| spelling::rows_arrivals_states_requests_and_breakpoint_reasons_have_their_spellings_in_order | 새 이유 둘의 철자/순서 바뀜(기존 기대 유지) |
| surface::the_values_carry_their_listed_fields | 살아 있는 오류 갈래의 필드 손실(폐기한 단계 오류 기대만 제거) |

설계와 이름의 읽기:

- 정적 색인 하나를 재생과 실행 거울이 공유한다. 소스 줄별 중단점 해석과 StepRef 검증은 같은 색인에 기대고, 회차는 커서에만 둔다. 재생을 복제할 때 색인은 Arc를 공유한다. IO·시계·스레드·장비·프로세스·GUI 없음.
- 판정 16절에 따라 repeat/for-each 머리는 안의 첫 자리로 옮기며 watch와 빈 블록은 각각 `Watch`/`EmptyBlock`이다. 고정 화면 어휘는 늘리지 않았다.
- 문서 11절 22~25에 선택 밖 줄의 우선순위, 공통 색인의 UnknownNode 오류, 선언된 정수 기본값의 반복 횟수, 첫 자리를 알 수 없는 반복의 NotKnown/rounds-unknown을 적었다. 마지막 경우는 유효한 공개 손 계획으로 도달시키지 못했다. 내부 시험은 이미 있는 자리 이후의 알 수 없는 반복을 확인한다. 이 한계를 공개 표의 검증으로 바꾸어 말하지 않는다.
- 옛 원천은 `legacy/crates/hbs_debug`의 model/session/index/live/live_model와 contract/live_contract/properties 시험, 옛 계약 문서 및 지정 태그의 변경을 읽었다. 위치·프레임·토큰의 구분을 대조했으며 코드나 기준을 복사하지 않았다. 새 의존성·lock·정책 변경 없음.
- 첫 네 gate의 실패는 시험의 fixture 호출 위치, 순수 층의 path 속성 금지, 통합 시험 helper의 expect, 단일 참조 slice의 clone이었다. 제품 오류를 삼키거나 gate·정책을 변경하지 않고 시험 구성을 정리했다. 내부 비용 시험은 fixture 호출 없이 손 노드 색인을 쓰고 실제 C4p 계획은 통합 시험에서 사용한다.

S3-N7 핵심 gate 마지막 요약 원문:

```text
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

로그: `target/s3-x/n7-gate-5.log`. PASS 뒤 제품 트리를 바꾸지 않고 커밋했다.


### S3-N9p

폼 값, 정적 계획 투영, 닿는 팩 그룹 파일, 장비 설정과 target 검사의 본문을 채웠다. 기존 결합기·타입 문법을 공유하고, 선택 문서의 역할 문맥을 사용한다. 투영은 반복 횟수와 무관하게 정적 노드만 방문하고 자원 레인은 파일·테스트별로 나눈다. 기존 CLI 고르기의 호출 탐색 순서와 BFS 규칙을 재사용하되 CLI 호출부 교체는 N6에 남긴다.

수용 기준과 사례:

| 기준·사례 | 근거 |
|---|---|
| 1·8, F1~F9 | `forms::the_form_function_matches_every_current_hand_answer`: 현재 입력이 있는 손 답 전부와 필드별 동등 |
| 1, F11 | `behavior::primary_and_child_arguments_are_kept_once_and_noncommands_have_no_form`: 주 인자·자식 인자·중복·비명령·해석 못 한 정의 |
| 1, F12·F22 | `behavior::forms_follow_the_selected_document_and_reject_unknown_lines_and_files`: 둘째 문서 역할, 없는 파일·줄, 원문 범위 불일치 |
| 1, F13·F15·F16·F17·F19·F21 | `behavior::forms_keep_duplicates_unknown_roles_unnamed_values_and_group_limits` |
| 1, F14·F17·F18·F20 | `behavior::imported_and_pack_group_forms_keep_their_declaration_origin_and_units` |
| 2 | `behavior::form_limits_and_static_diagnostics_share_maximum_negative_and_advisory_minimum`: 16 V 포함, 17 V 거부, 음수 거부, 5 V의 권고 최소 미달; 폼과 LimitNote의 값·출처·종류·인자 원천 대조 |
| 3·8, P1·P2 | `projections::the_projection_function_matches_both_complete_hand_answers`: 두 투영 전체 손 답 |
| 3, P3 | 위 import/pack 시험의 import 파일 투영 거부 |
| 3, P4·P5·P6 | `behavior::resource_lanes_use_the_first_later_stop_in_their_file_or_test_scope`: 파일/테스트 setup·teardown, 다른 테스트 Held, 파일 둘, 백만 회 반복의 고정 크기 |
| 3, P7 | `behavior::flash_action_lengths_stay_unknown_and_slot_timeouts_are_not_zero`: flash 동작 전부 UnknownAction, Slot 대기 길이 보존 |
| 4, R1~R9 | `reach::reached_groups_follow_calls_in_breadth_first_file_order_and_preserve_each_id`: 바깥·안 그룹, 두 번 호출, 순환, 안 부른 파일, 선언 안의 call, 한 파일의 id 둘, 멤버/한 조각/dut 제외 |
| 4, R10 | `reach::duplicate_offers_are_refused_even_when_unreached_in_first_offer_order` |
| 5, S1~S6 | `settings::settings_cases_preserve_written_filled_missing_and_refused_values` |
| 5, S7·S8·S15 | `settings::target_quantities_and_raw_text_use_the_catalog_grammar_without_losing_quotes`: 4 MHz/단위 누락, 원문 text, 비교 못 하는 온도 단위 |
| 5, S9·S10·S11·S16 | `settings::device_transport_and_absent_schema_never_become_implicit_passes` |
| 5, S12·S13·S14 | `settings::schema_faults_are_first_in_type_range_default_order_and_duplicates_are_errors` |
| 5, 공통 문법 | catalog `grammar::setting_text_is_the_exact_toml_contents_and_other_types_keep_the_grammar`; 설정 시험의 받는/거부하는 같은 타입과 값 |
| 6 | C4p 계약대로 검사 답은 TableCheck이며 TargetInvalid를 만들지 않는다. 사용하지 않는 bench 갈래 제거는 판정에 따라 C3a d |
| 7 | 속성 시험 `forms_and_projections_are_deterministic_without_unrolling`, `reached_groups_are_unique_deterministic_and_only_reachable`, `setting_checks_are_deterministic_and_never_change_raw_values` |
| 9·10·11 | plan의 단계 표지와 골격 기대 시험을 제거. 기존 fixture 바이트·src/fixtures·기존 시험 기대는 그대로다. 핵심 gate PASS |

F10(벤더 고유 참)은 미래 원천을 지닌 손 값이므로 실행 답과 견주지 않았다. S17은 C3a d의 relay8 스키마이며 이 꾸러미가 맞다/틀리다를 정하지 않았다. 현재 PlanInput에는 정격 입력이 없어 기준 2의 정격 교집합 사례는 해당 없음이다.

새 시험마다 잡는 변이(실제 변이 주입을 실행했다는 뜻은 아니다):

| 시험(위 표의 짧은 이름) | 잡는 변이 |
|---|---|
| the_form_function_matches_every_current_hand_answer | 안 쓴 선택 값을 쓴 값으로 바꾸거나 출처/단위/해석 못 한 원문 누락 |
| primary_and_child_arguments_are_kept_once_and_noncommands_have_no_form | 자식 인자 버림, 중복으로 첫 값 덮기, 비명령에 폼 생성 |
| forms_follow_the_selected_document_and_reject_unknown_lines_and_files | 모든 폼에 첫 문서 역할 사용, 없는 원문 범위 묵살 |
| forms_keep_duplicates_unknown_roles_unnamed_values_and_group_limits | 모르는 역할 타입 발명, 중복/무명 인자 제거, 그룹 한계를 호출 전 확정 |
| imported_and_pack_group_forms_keep_their_declaration_origin_and_units | 들여온 정의의 파일/팩 원천·단위 손실, 한계 넘은 원문을 깎음 |
| form_limits_and_static_diagnostics_share_maximum_negative_and_advisory_minimum | 권고 최소를 거부 경계로 사용, 최대 경계/출처 변경, 음수 수락 |
| the_projection_function_matches_both_complete_hand_answers | 창 닻·hold 종류·구조 순서·원천을 바꿈 |
| resource_lanes_use_the_first_later_stop_in_their_file_or_test_scope | 다른 파일/테스트의 stop을 사용, 백만 회를 펼침 |
| flash_action_lengths_stay_unknown_and_slot_timeouts_are_not_zero | typical/timed_by를 확정 시간으로 보거나 Slot을 0으로 바꿈 |
| forms_and_projections_are_deterministic_without_unrolling | 반복 횟수만큼 항목을 늘리거나 호출 사이 상태 누적 |
| reached_groups_follow_calls_in_breadth_first_file_order_and_preserve_each_id | 깊이 우선·제공 순서로 반환, 호출 안 된 파일 포함, 공유 파일 id 손실 |
| duplicate_offers_are_refused_even_when_unreached_in_first_offer_order | 방문한 중복만 검사, 두 번째 출현 순서로 오류 선택 |
| reached_groups_are_unique_deterministic_and_only_reachable | 결과 중복·닿지 않는 파일 추가·호출 순서 손실 |
| settings_cases_preserve_written_filled_missing_and_refused_values | 범위를 깎음, Filled/Written 혼동, 모르는 키 원문 제거 |
| schema_faults_are_first_in_type_range_default_order_and_duplicates_are_errors | 쓴 값이 있으면 잘못된 스키마를 무시, 뒤 오류로 덮기 |
| target_quantities_and_raw_text_use_the_catalog_grammar_without_losing_quotes | 단위 없는 양 수락, text의 공백·따옴표 제거, 비교 못 하는 단위를 통과 |
| device_transport_and_absent_schema_never_become_implicit_passes | 빈 transports를 모두 허용, 스키마 없음에 Checked 부여 |
| setting_checks_are_deterministic_and_never_change_raw_values | 입력 변형, 원문 유실, 반복 호출 결과 불일치 |
| setting_text_is_the_exact_toml_contents_and_other_types_keep_the_grammar | TOML text에 hbt 따옴표 요구, 기존 타입 파일의 text 문법 변경 |
| projection::tests::lanes_ignore_earlier_stops_and_choose_the_first_later_stop | 앞 stop이나 마지막 stop 선택 |
| projection::tests::projection_values_preserve_slots_and_reject_invalid_counts_and_durations | 잘못된 내부 길이/횟수를 0으로 바꿈, 반복 상한 무시, Slot 확정 |

설계와 계약의 읽기:

- 판정 23(3)·24(15)에 따라 `hbs_catalog::read_setting_value`를 더했다. TOML이 해석한 text 내용은 있는 그대로 Value::Text가 되고 다른 타입은 기존 공개 문법을 부른다. 타입 파일의 기존 text 문법은 그대로다. catalog 27절과 plan 18절을 맞췄다.
- 작은 계약 변경(판정 24(5)): 원문과 맞지 않는 공개 Script 값은 `FormError::SourceMismatch { line }`, 내부 계획의 해석할 수 없는 시간·횟수는 `ProjectionError::InvalidValue { source }`다. 문서 F22·P8와 손 입력 시험을 함께 썼다. 기존 기준 값을 고치지 않았다.
- 선언된 정수/시간 기본값은 알려진 값이다. 자원 레인은 같은 파일·테스트의 정적 순서에서 첫 뒤 stop을 택하고 반복은 한 번만 걷는다. 실제 시간이나 실행 위치를 만들지 않는다.
- 기존 그룹 선언은 기본값의 낱말을 타입 대조 전에 보존한다. 정의 거부 시험은 계약상 값으로 만들 수 없는 참조를 사용하며 기존 그룹 해석을 변경하지 않았다.
- CLI의 loader reach/called 및 `a_plan_input_holds_the_command_files_its_calls_reach_and_no_other`를 대조했다. 새 함수는 같은 입력 문서 순서, 노드 선행 순회, 새 파일 FIFO, 첫 id/파일 순서를 쓰며 제공 파일 중복의 명시적 오류만 더한다.
- narrow 시험: plan stage3 32개, 투영 내부 2개, catalog grammar 필터 10개 PASS. 전체 core gate는 기존 G 하류까지 함께 통과했다. 의존성·lock·정책·fixture 변경 없음. 외부 코드 복사 없음.

S3-N9p 핵심 gate 마지막 요약 원문:

```text
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

로그: `target/s3-x/n9p-gate-1.log`. PASS 뒤 제품 트리를 바꾸지 않고 커밋했다.



## S3-CGa1 a1 — 계약 56과 작업공간 27 4부

### 변경과 수용 기준

- 수용 11: 두 뷰의 실패 없는 생성, private 서비스 묶음/접근자, Render·Focusable·EventEmitter, 싼 Arc 기록, 공개 수신·편집 표면을 추가했다. 각 본문 폴더의 skeleton 시험이 실제 창 없는 그리기의 Display 메시지와 원문 불변을 본다.
- 수용 12: DocumentAnalysis의 projection/projection_error는 이 계약 행에서 None이다. form 요청은 단계 오류이며 사건을 내지 않는다. workspace `projection::part4_stub_publishes_no_projection_and_refuses_forms_without_an_event`가 실제 서비스를 통해 확인한다.
- 수용 13: 기존 제품 코드 변경은 DocumentAnalysis 생성 자리, fixtures/analysis.rs의 새 None 필드, source outline/view의 AnalysisEvent::Form 무시 갈래뿐이다. 기존 시험은 수정하지 않았다.
- 수용 14·15: workspace fixtures/projection.rs에 plan 손 F1–F10/P1–P2를 독립 리터럴로 복사했다. form/project/build/파서 호출이 없다. 전체 필드 사본 비교와 문서/요청/키 wrapper 시험이 있다. F1 양·한계 출처, F2 프로필 없음, F3 미결합, F4 extra, F5 미설정 선택 인자와 default, F6 enum, F7 범위/역할/기간, F8 stream, F9 unresolved 원문, F10 vendor true, P1 여러 카드·unknown 길이·창, P2 반복 값·call·자원 레인을 갖는다.
- 수용 16: 후속 본문 폴더 `tests/steps`, `tests/form`, `tests/projection`을 단일 시험 대상에 연결했다. 표면/시험 틀/fixture는 단계 표지를 이름으로 부르지 않는다. 뷰 시험은 실제 Analysis가 폼이나 투영을 발행한다는 가정을 하지 않는다.
- 수용 17: 세 계약 문서를 추가/확장했다. 카드·폼·도움말·한 토큰 편집·이동·선택·키·신선도·지연 답·비용·호출자 의무와 바이트/행동 사례를 명시했다. ux.md는 허용된 3절에 `소속 바뀜`, `모름`, `선택 없음 / 명령 줄 아님` 세 줄만 더했다.
- 수용 18: 아래 최종 핵심 gate 출력. 전체 gate는 주도 세션의 병합 뒤 몫이다.

### 표면 결정과 이유

- frame(cx)는 App을 받아 키트 하위 목록의 마지막 paint 기록을 읽도록 했다. 이전 프레임의 행 수를 현재처럼 보고하지 않기 위해 원문 뷰의 표면을 따랐다. 스케치 Vec 목록은 Arc로 바꿨다. frame 복제가 문서 길이에 비례하지 않도록 했다. 생성자에 tab_index를 더해 기존 키트의 영역 포커스 계약을 따른다.
- DerivedState는 workspace 공용 값이고 unavailable 이유는 Arc<str>이다. 모르는 이유를 잃지 않고 공유하되, 알려진 이유 글은 기존 원문 뷰 계약을 따른다.
- FormAnswer는 요청 번호와 AnalysisKey 다섯 필드·줄을 모두 보관한다. 서비스는 끝날 때 현재 키가 아닌 답을 버리고, 소비자는 같은 키라도 최신 요청/선택만 받는다. 입력 세대도 제외하지 않았다.
- 스케치 HelpRow 대신 같은 키의 선언을 보관하는 FormHelp를 답에 넣었다. 제목·설명·Param·Effects를 원천에서 복사하므로 폼과 도움말의 레지스트리 세대가 섞이지 않는다. 파일 그룹과 stream의 메타데이터 원천도 계약에 적었다.
- FormAnswer.units는 같은 세대의 UnitTable이다. 필드의 단위 목록만으로는 팩 단위 표를 재구성할 공개 경로가 없으므로, 원천 표를 그대로 전달한다. 제품 표로 대신하거나 뷰에 문법을 복제하지 않는다.
- projection_error는 투영 실패 원문 위치를 지우지 않기 위한 추가 필드다. 계획이 없어서 돌지 않은 경우와 함수의 오류를 구별한다.
- 투영은 프로필을 지정하지 않은 경우에는 레지스트리 계획으로 만들 수 있지만, 지정한 프로필을 읽지 못한 경우에는 프로필 없는 결과로 대신하지 않는다고 정했다.
- 반복의 현재 회차는 원천 Projection에 없다. 횟수/값과 본문 하나만 제공하며 실행 중 `37/1000`을 추정하지 않는다(추측 금지 7·9). F10의 vendor 비트만 확인하며 아직 없는 실제 벤더 선언의 존재를 주장하지 않는다.
- 시험 틀은 own target의 scratch 파일과 실제 Documents, gpui 시험 플랫폼을 사용한다. 한글 조합 API가 확정 값과 구별되고 문서를 저절로 쓰지 않는다는 시험도 있다. OS 창·입력·화면을 사용하지 않았다.

### 새 시험이 잡는 변이

- steps/surface: 생성자가 다른 문서 또는 다른 서비스 손잡이를 보관하는 변이, frame이 cards를 깊이 복제하는 변이.
- command/surface: 서비스 손잡이를 바꾸거나 fields를 깊이 복제하는 변이.
- 두 support 시험: IME 조합을 확정 값으로 승격하는 변이, scratch 문서의 BOM/CRLF를 정규화하는 변이.
- 두 skeleton 시험: Display 글을 그리기 기록에 남기지 않거나 stub 편집이 문서를 쓰는 변이.
- workspace projection stub 시험: 빈 성공 투영을 채우거나 거절 뒤 Form 사건을 발행하는 변이.
- every_form_copy_equals_its_contract25_hand_reference: 범위 출처·선택 default·원문 위치·vendor 비트 등 손 필드 하나를 바꾸는 변이.
- both_projection_copies_equal_every_field_of_the_hand_reference: 창 앵커/지연/unknown 길이/반복 값/자원 끝을 바꾸는 변이.
- wrapper_keeps_the_supplied_document_key_and_payload: 요청 번호/줄/키/폼 내용을 바꿔 싼 wrapper가 다른 답을 가리키는 변이.

### 표지와 남은 것

- S3-G1이 없앨 자리: hbs_view_steps/src/view.rs와 tests/steps/mod.rs, hbs_view_command/src/view.rs와 tests/form/mod.rs.
- S3-GW1이 없앨 자리: hbs_workspace/src/analysis.rs와 tests/projection/mod.rs. form.rs의 fixture 전용 요청 생성자는 GW1 본문이 실제 요청을 번호 붙일 때 내부 allocator로 사용한다.
- 소유자 화면 확인표 2차: 카드/동작 고정 행과 창 레인의 모양, 접힌 반복, 포커스와 영역 이동; 명령 패널의 도움말/폼 구분·범위 출처·미리보기·거절 입력·한글 IME. 자동 시험이 실제 Windows IME나 화면 완성도를 확인한 것은 아니다.
- 의존성·lock·정책 변경 없음. 외부 코드/이미지 도입 없음. fixture 리터럴과 시험 틀 패턴의 출처는 이 저장소의 plan 손 fixture 및 source/explorer 시험 틀이다.
- 리드에게 새로 요청할 보호 경로 변경 없음. 기존 요청은 유지한다.

### gate 출력

```
[gate] mode=core tree=D:\hbstudio-wt\g1 scope=D:\hbstudio-wt\coord\packages\S3-X\scope.txt base=b0ba87854ef6f0a20b41498067fd3f1070df40d3; 150 changed path(s)
[gate] Paths: 150 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] Layers: 38 workspace crate(s) checked against the policy; API rules applied to 38 crate(s); fixture paths checked in 393 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 645 include_str!/include_bytes! call(s) in 18 crate(s); 0 unresolved (the source does not name the file)
[gate] Scans: 1669 files outside legacy/ (1667 text, 2 binary and not read, 0 unreadable); 16 banned terms; 18 wire field names and 127 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 124 time(s)
[gate] Subset marker NotSupportedYet found 28 time(s), 0 outside [hbs_plan, hbs_cli] (refused at stage end)
[gate] Proof pack demo: 385 text file(s) read in [crates/*/src/**, packs/**, fixtures/s2/packs/std/**, templates/**, conformance/**] outside [crates/*/src/fixtures/**]; 30 name(s) in test code allowed, 0 line(s) refused
[gate] Selection: owners of changed files [hbs_catalog, hbs_cli, hbs_debug, hbs_engine, hbs_engine_client, hbs_plan, hbs_record, hbs_rpc, hbs_run_store, hbs_simhost, hbs_view_command, hbs_view_source, hbs_view_steps, hbs_wire, hbs_workspace]; crate entries [hbs_adapter, hbs_bench, hbs_catalog, hbs_cli, hbs_debug, hbs_driver_std, hbs_engine, hbs_engine_client, hbs_files, hbs_link, hbs_machine_store, hbs_plan, hbs_record, hbs_rpc, hbs_run_store, hbs_runs, hbs_schema, hbs_script, hbs_shell, hbs_sim, hbs_simhost, hbs_station, hbs_testkit, hbs_text, hbs_transport, hbs_ui, hbs_view_command, hbs_view_diagram, hbs_view_explorer, hbs_view_problems, hbs_view_results, hbs_view_run, hbs_view_settings, hbs_view_source, hbs_view_steps, hbs_wire, hbs_workspace, hbstudio]; readers of changed files [hbs_catalog (docs/interfaces/hbs_catalog.md), hbs_debug (docs/interfaces/hbs_debug.md), hbs_shell (docs/spec/ux.md), hbs_ui (docs/spec/ux.md), hbs_view_explorer (docs/spec/ux.md), hbs_view_settings (docs/spec/ux.md), hbs_view_source (docs/spec/ux.md), hbs_workspace (docs/spec/ux.md), hbstudio (docs/spec/ux.md)]; unresolved readers []
[gate] Compiled sources: 2765 file(s) from 132 dep-info file(s); none under legacy/, every .rs file scanned; 518 compile-time read(s) of files outside their crate, each named in its source
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

로그: `target/s3-x/cga1-a1-gate-4.log`. 최종 PASS 뒤 제품 트리를 바꾸지 않고 커밋했다.


## S3-G1 수용 근거와 결정

- 수용 1~3(E1~E9): 실제 Documents로 연 문서에서 ReplaceToken 또는 AddArgument가 만든 한 패치만 NewStep으로 보낸다. 양, 선택 인자, 열거, BOM·CRLF·한글 제목·주석 사례마다 수락 전 미리보기/바이트/판 불변, Changed 한 번과 정확한 옛 범위, 저장 바이트, undo 한 번을 검사했다. 단위 없음·다른 차원·열거 밖·정수 아님 및 인자/주석 주입은 입력과 이유를 남기고 쓰지 않는다. 17 V는 한계를 벗어나도 그대로 쓰며 새 손 분석의 limit-exceeded/문제를 해당 칸에 표시한다.
- 수용 4~6(F1~F4): F1~F10의 이름·타입·단위·열거·범위·출처·필수·default·written·extra를 비교한다. 같은 줄의 새 NoProfile 답도 그대로 보인다. 미설정은 default로 채우지 않는다. 원문 인자에는 타입과 범위를 만들지 않는다. 다른 문서의 Navigator 선택이 도움말 제목/설명/매개변수/효과와 vendor 참 칸을 결정하며 포커스를 가져오지 않는다. 선택 없음/명령 줄 아님, 누락 메타데이터, 과거 요청·다른 문서/줄·레지스트리/입력/문맥 키를 검사한다.
- 수용 7~10(C1~C11): P1/P2의 물리 줄 순서와 카드 안 투영 값을 비교하고, 행 문구 시험으로 창의 앵커·D·끝 T·모르는 길이를 고정한다. 반복 본문은 한 벌이다. 10,000 카드와 10,000 필드에서 실제 지은 행 수는 60 아래이며 입력은 보이는 칸에만 있다. 미해결 명령은 투영이 없어도 원문으로 남고 step 안에서는 카드가 늘지 않는다. 위/아래 이동과 루프 밖 이동에서 손 기대 저장 바이트/undo, reparented/reindented의 옛 LineId를 검사한다. 첫 분석/낡은 키/현재 전이와 단일 알림, 제 태그·남의 태그·접힌 조상·키트 키의 탐색을 검사한다.
- 수용 11: 창 없는 TextInput의 실제 조합 API로 한글 preedit를 넣어도 문서가 그대로다. 조합 중 apply도 거절하며 확정 뒤 enter 한 번으로 바뀌고 undo 한 번으로 돌아온다.
- 수용 12~13: 표면/시험 틀/fixture/매니페스트를 바꾸지 않았다. 두 뷰의 src와 본문 시험에서 단계 표지를 제거했다. 실제 Analysis가 투영/폼을 발행하는지에는 기대지 않는다. 최종 핵심 gate와 25개 뷰 시험(새 시험 21개, 기존 표면/틀 4개)으로 확인한다.

### S3-G1 새 시험과 잡는 변이

| 시험(모듈 안 함수) | 사례 | 잡는 변이 |
|---|---|---|
| steps::literal_projections_keep_cards_parts_windows_and_resource_lanes | C1/C2 | 카드/동작 순서 변경, 창 값 또는 자원 레인 끝 유실 |
| steps::large_projection_and_repeat_are_virtualized | C3 | 10,000행 일괄 생성 또는 반복 본문 회차만큼 복제 |
| steps::unresolved_without_projection_keeps_the_raw_command_and_no_duration | C4 | 미해결 명령 삭제 또는 길이 생성 |
| steps::unresolved_parts_stay_in_one_step_with_or_without_a_projection | C4 | 미해결 줄을 step 밖으로 끌어내거나 카드 두 개 생성 |
| steps::moves::both_directions_preserve_bytes_save_and_one_undo | C5 | BOM/CRLF/인접 주석 재작성, Changed/undo 분할 |
| steps::moves::leaving_a_loop_reports_reparented_comment_and_reindented_old_lines | C6/C7 | 새 줄 식별자를 옛 식별자로 보고, 주석 소속 누락 |
| steps::selection::freshness_and_refusal_are_visible_and_never_edit | C8/C9 | 첫 분석 전에 이동, 입력/문맥/레지스트리 낡음 무시 |
| steps::selection::foreign_selection_reveals_once_and_kit_keys_select_in_order | C10/C11 | 선택 재발행 순환, 포커스 탈취, 접힌 자손 숨김 |
| steps::selection::prepared_analysis_is_published_atomically_and_only_the_latest_generation_wins | C8/C9 | 새 키로 옛 행을 현재라고 표시, 늦은 준비가 최신 분석 덮기 |
| rows::tests::prepared_window_labels_keep_endpoint_anchor_and_unknown_reason | C1/C2 | 끝 T를 T-D로 바꾸기, 앵커/모름 원인 누락, 모름을 0으로 표시 |
| form::editing::token_edits_and_optional_insertion_preview_save_and_undo_exactly | E1~E4/E7 | 수락 전 문서 변경, 토큰 밖 변경, 선택 인자 삽입 위치 변경 |
| form::editing::invalid_tokens_keep_the_draft_with_one_notice_and_no_history | E5/E9 | 값 강제 변환, 거절 초안 삭제, 이웃 인자/주석 주입 |
| form::editing::out_of_range_token_is_written_then_the_supplied_diagnostic_is_visible | E6 | 한계로 clamp, 분석의 종류/심각도를 일반 상태로 덮기 |
| form::values::all_ten_hand_forms_preserve_the_declared_fields_and_raw_arguments | F1/F2 | extra/default/vendor 유실, 범위와 출처 재계산 |
| form::values::raw_extra_and_reference_tokens_change_only_the_written_value | E8/E9 | 원문 칸 삭제, 참조 펼쳐 쓰기, 따옴표 정규화 |
| form::values::large_schema_mounts_only_visible_inputs_and_retains_scrolled_drafts | F7 | 모든 입력 생성, 스크롤로 초안 소실 |
| form::state::reversed_requests_and_every_changed_key_are_ignored | F4 | 요청 또는 부분 키만 대조 |
| form::state::searching_stale_unavailable_and_current_keep_their_meanings | F5 | 낡은 텍스트 편집, 돌지 않은 층을 현재로 표시 |
| form::state::selected_other_document_owns_help_and_non_command_state | F3/F4 | 활성 파일의 도움말, 누락 메타데이터 추정, 다른 문서 답 채택 |
| form::ime::hangul_composition_stays_in_the_kit_then_confirmation_applies | F6 | preedit 저장, 조합 소실, 별도 입력을 통한 우회 |
| display::tests::declared_values_and_severities_use_product_words | F1/E6 | Rust 내부 타입 이름을 값/고정 진단 낱말 대신 표시 |

### S3-G1 설계 결정과 이유

- 고정 높이 키트 Tree/VirtualList를 사용한다. 원문 추출, 카드/도움말/칸 준비, 접기 인덱스, 타입 문법과 편집 계획, 큰 사본 해제는 백그라운드 작업이다. 분석 교체와 접기 작업의 세대를 분리하며 카드·행·키를 함께 발행한다.
- 폼의 미리보기는 구조 편집기가 실제로 돌려준 패치의 글이다. 타입은 답의 UnitTable과 catalog 공개 문법, 한 토큰 여부는 script 공개 구문으로 확인한다. 참조의 뜻을 폼에서 결합하지 않고 원문 참조로 둔다. 범위는 폼 답을 표시할 뿐 다시 교집합을 내거나 값을 깎지 않는다.
- 보이는 입력 엔티티는 마지막 paint의 행에 맞춰 유지한다. 초안과 미리보기는 별도 불변 기록에 남기고 입력 변경은 차례로 처리한다. 새 전역 키와 유휴 폴링은 없다.
- [출발점/소유자 확인 필요] 단계 카드는 동작·창·표식을 독립 트리 행으로 놓고 창은 앵커와 D ━ T를 보인다. 문자 선의 폭으로 시간 길이를 추정하지 않는다. 이동 결과의 옛 식별자는 기록에 보존하고 화면에는 소속 바뀜/들여쓰기만 바뀜의 줄 수를 붙인다. 명령 도움말·필드·메타데이터·미리보기는 각각 행이다. 실제 화면의 간격/레인 모양/긴 설명과 한계의 가독성, 실제 Windows 키와 한글 IME는 소유자 확인 필요다.
- 계약 문서 두 파일의 7절을 구현 상태·정한 읽기·시험 목록으로 맞췄다(판정 15절). 공개 표면이나 계약 규칙 변경은 없다. 실제 투영/폼 발행은 GW1, 원문 뷰/조립 연동은 G5a가 남았다.
- 손 값은 workspace fixtures/projection의 F1~F10/P1~P2, 그들이 가리키는 suite/s3_cycle/boot/s2_flash/checks 원문이다. 범위 초과·미해결 혼합·대규모 목록·한글 편집은 본문 시험 폴더에 손으로 썼다. 기대값을 project/form/build/edit의 출력에서 만들지 않았다.
- 의존성과 lock 변경, 가져온 코드, 리드에게 새로 요청할 보호 경로: 없음.

### S3-G1 gate 출력

```text
[gate] Paths: 164 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] Layers: 38 workspace crate(s) checked against the policy; API rules applied to 38 crate(s); fixture paths checked in 401 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 649 include_str!/include_bytes! call(s) in 20 crate(s); 0 unresolved (the source does not name the file)
[gate] Scans: 1683 files outside legacy/ (1681 text, 2 binary and not read, 0 unreadable); 16 banned terms; 18 wire field names and 127 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 98 time(s)
[gate] Subset marker NotSupportedYet found 28 time(s), 0 outside [hbs_plan, hbs_cli] (refused at stage end)
[gate] Proof pack demo: 393 text file(s) read in [crates/*/src/**, packs/**, fixtures/s2/packs/std/**, templates/**, conformance/**] outside [crates/*/src/fixtures/**]; 30 name(s) in test code allowed, 0 line(s) refused
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_catalog, hbs_cli, hbs_debug, hbs_engine, hbs_engine_client, hbs_plan, hbs_record, hbs_rpc, hbs_run_store, hbs_simhost, hbs_view_command, hbs_view_source, hbs_view_steps, hbs_wire, hbs_workspace]; crate entries [hbs_adapter, hbs_bench, hbs_catalog, hbs_cli, hbs_debug, hbs_driver_std, hbs_engine, hbs_engine_client, hbs_files, hbs_link, hbs_machine_store, hbs_plan, hbs_record, hbs_rpc, hbs_run_store, hbs_runs, hbs_schema, hbs_script, hbs_shell, hbs_sim, hbs_simhost, hbs_station, hbs_testkit, hbs_text, hbs_transport, hbs_ui, hbs_view_command, hbs_view_diagram, hbs_view_explorer, hbs_view_problems, hbs_view_results, hbs_view_run, hbs_view_settings, hbs_view_source, hbs_view_steps, hbs_wire, hbs_workspace, hbstudio]; readers of changed files [hbs_catalog (docs/interfaces/hbs_catalog.md), hbs_debug (docs/interfaces/hbs_debug.md), hbs_shell (docs/spec/ux.md), hbs_ui (docs/spec/ux.md), hbs_view_explorer (docs/spec/ux.md), hbs_view_settings (docs/spec/ux.md), hbs_view_source (docs/spec/ux.md), hbs_workspace (docs/spec/ux.md), hbstudio (docs/spec/ux.md)]; unresolved readers []
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 2791 file(s) from 132 dep-info file(s); none under legacy/, every .rs file scanned; 522 compile-time read(s) of files outside their crate, each named in its source
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

로그: `target/s3-x/g1-gate-3.log`. 최종 PASS 뒤 제품 트리를 바꾸지 않고 커밋했다.


## S3-CX a 수용 근거와 결정

- 수용 1·2·11·12·13(a 몫): InputClass 열둘의 INPUT_LIMITS, InputLimits, InputLimitExceeded, check_input_limits, read_input_limited를 더하고 CLI A1/A2/A4~A9·fmt와 팩 발견/적재를 연결했다. 같은 바이트·줄 한도는 읽고 한 바이트 초과는 이름·크기/줄·한도를 남긴다. 직접 적재 실패는 종료 2, 실행 폴더 없음이며 import·목록 프로필·팩·이미지는 각 문제 경로에 남는다. 기준 파일 바이트와 기존 타입 모양은 그대로다.
- 테스트·import·절차·명령 파일은 모두 2 MiB/줄 64 KiB다. 그 밖의 편집 가능한 선언과 PC 저장도 같은 상수로 메모리/줄을 묶는다. 매니페스트는 기존 1 MiB(줄도 1 MiB: 기존 한 줄 파일 목록 허용), 이미지는 64 MiB/줄 의미 없음이다. 팩이 타입/그룹으로 선언하지 않은 나열 파일은 불투명 바이트이며 PACK_PAYLOAD_LIMITS의 64 MiB만 적용한다. 확장자로 타입을 추측하지 않는다. C3a d가 기술 파일 등의 선언별 한도를 더한다.
- 읽기 앞 메타데이터, 한도+1의 읽기, UTF-8 확인 뒤 물리 줄 순서다. CRLF/LF/CR와 첫 BOM을 제외한다. UTF-8 오류는 기존 해석기에 원본 그대로 전달하며, 파일 크기도 넘으면 크기가 먼저다. 파일이 읽는 동안 커진 경우 size는 한도 있는 읽기로 관찰한 크기다(스냅샷/파일 잠금을 보장하지 않는다).
- 기존 InputError/ImportRead/ChainError/PartProblem의 모양을 유지하고 detail에 고정 한도 글을 실었다. 매니페스트의 기존 TooLarge는 정확한 크기 필드가 없어서 크기가 limit보다 크다는 기존 관계를 보존한다. 정확한 크기를 지어내지 않는다. read_input 자체는 바꾸지 않았으며 G 문서 읽기의 채택은 GW2, 시뮬레이터 입력 저장소의 채택은 이 행 밖이다. G도 호출하는 import/사슬/레지스트리의 디스크 읽기는 이미 표를 쓴다.
- 작은 계약 변경(S3-X, 판정 24.5): plan의 ImportTarget::Unreadable.detail이 기존 진단에서 버려져 크기 한도가 CLI에 보이지 않았다. hbs_plan/expand가 쓴 import 경로와 detail을 같은 진단에 붙인다. hbs_plan.md 4.10절과 손 진단 기대를 함께 맞췄다. 이는 import 실패의 원인 보존이며 새 진단 종류·타입·fallback이 아니다. 이미지 읽기 실패도 실제 파일 경로와 원인을 Unreadable.detail에 둔다.
- W-3 확인: files의 InputError/ImportRead/ProfileChain/AppPlaces/RunInputs와 plan의 ImportSource, catalog의 PartProblem 모양 변경 없음. files→plan 간선은 C0가 이미 넣었다. G·simhost·run_store·machine_store의 소스는 이 행에서 바꾸지 않았다. 1·2단계 기대를 완화하거나 기준을 다시 내지 않았다.
- 의존성·lock 변경, 가져온 코드: 없음. 보호 문서 ER-6의 두 상수 주인은 향후 공통 INPUT_LIMITS/텍스트 상수로 바꿔야 한다(주도 세션 몫). 저장 관련 보호 문장 요청은 b 행에서 함께 적는다.

### S3-CX a 새 시험과 잡는 변이

| 시험 | 잡는 변이 |
|---|---|
| input_limits::all_twelve_budgets_match_the_hand_table | 종류 누락/중복 또는 한도 값 변경 |
| input_limits::every_byte_boundary_reads_exact_bytes_and_one_more_refuses_before_decoding | 같은 값 거부, 초과 허용/자르기, UTF-8을 크기보다 먼저 거부 |
| input_limits::lines_count_bytes_not_scalars_and_exclude_only_first_bom_and_line_endings | 스칼라 수로 셈, BOM/줄바꿈 포함, 첫 초과 줄 건너뜀 |
| input_limits::all_text_classes_enforce_their_line_limit_and_images_do_not_interpret_lines | 한 종류의 줄 검사 누락 또는 바이너리에 줄 검사 |
| input_limits::import_and_each_chain_layer_use_the_same_budget_without_losing_error_paths | import/조상 층이 무제한 읽기, 경로/이유 유실 |
| input_limits::accepted_inputs_still_check_expected_digest_and_keep_invalid_utf8_bytes | 다이제스트 비교 제거, 원본 바이트 치환 |
| check::limits::all_four_commands_reject_over_limit_test_bytes_and_lines_without_writing | 네 진입점 중 하나의 우회, fmt 쓰기, 이른 실행 폴더 생성 |
| check::limits::project_profile_ancestor_model_and_procedure_use_declared_budgets | 직접 입력/조상 중 하나의 우회 또는 같은 값 거부 |
| check::limits::import_and_listed_profile_keep_refusals_in_plan_findings | 한도 실패를 말없이 빠진 입력으로 취급, 원인 유실 |
| check::limits::declared_pack_files_are_text_bounded_and_other_listed_bytes_are_opaque | 선언된 타입/그룹 읽기 한도 누락, 파일 확장자에서 텍스트를 추정 |
| loader_cases::image_budget_is_an_unreadable_fact_and_does_not_clip_the_image | 이미지 전체 읽기/자르기 뒤 Present로 처리, 같은 값 거부 |
| 기존 expansion::every_answer_of_an_import_line_has_its_kind에 추가한 손 메시지 | import 읽기 detail/쓴 경로를 진단에서 버림 |

### S3-CX a gate 출력

```text
[gate] Paths: 180 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] Layers: 38 workspace crate(s) checked against the policy; API rules applied to 38 crate(s); fixture paths checked in 402 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 649 include_str!/include_bytes! call(s) in 20 crate(s); 0 unresolved (the source does not name the file)
[gate] Scans: 1686 files outside legacy/ (1684 text, 2 binary and not read, 0 unreadable); 16 banned terms; 18 wire field names and 127 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 98 time(s)
[gate] Subset marker NotSupportedYet found 28 time(s), 0 outside [hbs_plan, hbs_cli] (refused at stage end)
[gate] Proof pack demo: 394 text file(s) read in [crates/*/src/**, packs/**, fixtures/s2/packs/std/**, templates/**, conformance/**] outside [crates/*/src/fixtures/**]; 30 name(s) in test code allowed, 0 line(s) refused
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_catalog, hbs_cli, hbs_debug, hbs_engine, hbs_engine_client, hbs_files, hbs_plan, hbs_record, hbs_rpc, hbs_run_store, hbs_simhost, hbs_view_command, hbs_view_source, hbs_view_steps, hbs_wire, hbs_workspace]; crate entries [hbs_adapter, hbs_bench, hbs_catalog, hbs_cli, hbs_debug, hbs_driver_std, hbs_engine, hbs_engine_client, hbs_files, hbs_link, hbs_machine_store, hbs_plan, hbs_record, hbs_rpc, hbs_run_store, hbs_runs, hbs_schema, hbs_script, hbs_shell, hbs_sim, hbs_simhost, hbs_station, hbs_testkit, hbs_text, hbs_transport, hbs_ui, hbs_view_command, hbs_view_diagram, hbs_view_explorer, hbs_view_problems, hbs_view_results, hbs_view_run, hbs_view_settings, hbs_view_source, hbs_view_steps, hbs_wire, hbs_workspace, hbstudio]; readers of changed files [hbs_catalog (docs/interfaces/hbs_catalog.md), hbs_debug (docs/interfaces/hbs_debug.md), hbs_shell (docs/spec/ux.md), hbs_ui (docs/spec/ux.md), hbs_view_explorer (docs/spec/ux.md), hbs_view_settings (docs/spec/ux.md), hbs_view_source (docs/spec/ux.md), hbs_workspace (docs/spec/ux.md), hbstudio (docs/spec/ux.md)]; unresolved readers []
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 2795 file(s) from 132 dep-info file(s); none under legacy/, every .rs file scanned; 522 compile-time read(s) of files outside their crate, each named in its source
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

로그: `target/s3-x/cx-a-gate-1.log`. 최종 PASS 그대로 커밋했다.

## S3-CX b 수용 근거와 결정

- 리드에게 요청(계약 51/S3-N3): 저장 함수 이름은 `hbs_files::save_file`이며 `prepare_save`로 단 한 번 쓸 SaveTarget을 먼저 얻는다. 실패/남은 임시 파일까지 SaveFailure에 있다. 매니페스트 추가 없이 쓴다.
- 수용 3~5·11~14의 b 몫: 비교·배타 생성·쓰기/sync_all·교체·실패 cleanup을 hbs_files에 구현했다. CLI의 src/save.rs와 그 별도 몸을 삭제하고 fmt가 공통 함수만 부른다. 파일/기록 기준과 fmt의 출력 기대를 바꾸지 않았다. 핵심 gate에서 G를 고치지 않은 채 컴파일/시험한다.
- 비교 기준은 SaveBaseline으로 명시한다. fmt는 Unchanged(읽은 바이트, MissingFile::Refuse), 편집기의 통상 저장은 Unchanged(마지막 바이트, Create), 새 문서는 Absent, 사용자가 본 판 덮어쓰기는 Seen, 잠금으로 보호된 PC 저장/설정의 의도한 전체 쓰기는 Replace다. Replace는 비교 실패의 대체 길이 아니다. 계약 51이 자기 잠금/폴더/형식을 정한다.
- SaveVersion은 기존 G DiskVersion의 64 KiB 고정 조각 SHA-256 사슬 그대로다. 바뀐 파일 전체의 판을 작은 버퍼로 구하며 없음/빈 파일을 가른다. Unchanged는 해시가 아니라 바이트와 길이를 직접 견준다. G의 판/저장/세 작성자 번호 채택은 GW2이고 그때까지 옛 G 몸은 W-1의 단계 경계다.
- 임시 이름은 프로세스의 AtomicU64 한 곳에서 배정한다. SaveTarget은 Clone이 아니고 save_file이 소비한다. 배정 후 포기/실패/쓰레드/다음 fmt 호출에서 번호가 돌아오지 않는다. 번호 소진은 오류이고 wrap하지 않는다. 선점된 파일을 지우거나 이름을 바꿔 재시도하지 않는다.
- 실제 Windows 공유 모드와 읽기 전용 속성으로 비교 실패/교체 실패/cleanup 실패를 만들었다. cleanup 실패는 완성된 임시 파일을 잡고 공통 마지막 걸음 replace를 직접 부른다. 두 원인·남은 파일/바이트·그 뒤 다른 이름 저장 성공을 확인했다. 쓰기 도중 디스크 장치 오류는 실제 장치로 강제하지 않았다.
- 기존 충돌 시험은 번호 1을 쓰는 독립 작업자로 한도 있는 감독기 아래 격리했다. 같은 기대를 보존하고 다음 fmt 호출에서 같은 파일을 성공적으로 저장하는 단언을 추가했다. 바꾼 것은 호출마다 번호 1로 돌아가던 잘못된 번호의 범위이며 계약 19.2·19.7과 공통 36절에 적었다.
- 고친 파일: files의 save/save_version/lib, saves 시험; CLI fmt/text/lib, fmt/calls 시험과 옛 save 삭제; files/cli 계약 문서. 의존성·lock·가져온 코드·새 환경 변수/설정: 없음. 파일 권한은 새 파일의 것, 비교~교체 사이 바깥 쓰기는 잠그지 않는 기존 한계다.
- 보호 문서의 제안(주도 세션): 설계 11장 hbs_files 행에 “파일 하나의 비교·임시 쓰기·교체를 공통 함수로 제공한다”를, hbs_workspace 행에 “문서 상태·판·사건을 소유하고 파일 저장은 hbs_files를 호출한다”를 적는다. ER-6의 한도 주인은 공통 표(35절), ER-7/WU-10의 파일 저장 주인은 공통 save_file(36절)로 가리킨다. G 실제 채택 시점은 GW2다.

### S3-CX b 새 시험과 잡는 변이

| 시험 | 잡는 변이 |
|---|---|
| saves::one_save_replaces_exact_bytes_and_preserves_every_changed_or_missing_target | 같은 길이 다른 바이트/더 길거나 짧은 파일 덮어쓰기, 사라진 파일 재생성, 임시 파일 잔류 |
| saves::editor_creation_seen_version_and_intentional_replacement_have_explicit_baselines | 사용자에게 보여 준 판 뒤의 변경 덮어쓰기, 새 문서가 기존 파일 덮어쓰기, 편집기 missing 정책을 fmt와 혼동 |
| saves::exclusive_lock_delete_lock_and_read_only_fail_at_their_steps_without_temp_files | 비교/교체 걸음 혼동, 실패 뒤 대상 변경/임시 파일 잔류 |
| saves::a_taken_temporary_is_never_owned_removed_or_reused_by_the_next_save | 남의 임시 파일을 덮거나 지움, 실패 이름 재사용 |
| saves::concurrent_preparations_never_share_a_name_or_create_a_file | 스레드별 번호나 준비 단계의 파일 생성 |
| save::tests::failed_cleanup_keeps_both_causes_and_the_next_save_gets_another_name | 둘째 원인/남은 경로 유실, primary 오류 교체, 다음 저장 이름 충돌 |
| save_version::tests::version_chain_preserves_the_editor_contract_across_read_boundaries | 전체 SHA로 알고리즘 변경, 읽기 조각마다 사슬 경계 변경, 뒤 조각 변경 미검출 |
| fmt::tests::fmt_and_the_shared_save_agree_on_unchanged_changed_missing_locked_and_readonly | CLI가 공통 결과와 다른 코드/걸음을 출력하거나 별도 쓰기 사용 |
| 기존 fmt::calls::a_save_whose_temporary_name_is_taken_fails_its_first_step_and_the_next_file_is_saved의 다음 호출 단언 | fmt 호출마다 번호를 초기화 |

### S3-CX b gate 출력

```text
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_wire

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_workspace

running 5 tests
test crates\hbs_workspace\src\completion.rs - completion::CompletionRequest (line 31) - compile fail ... ok
test crates\hbs_workspace\src\ids.rs - ids::DocumentId (line 9) - compile fail ... ok
test crates\hbs_workspace\src\ids.rs - ids::CreateRequest (line 51) - compile fail ... ok
test crates\hbs_workspace\src\ids.rs - ids::OpenRequest (line 31) - compile fail ... ok
test crates\hbs_workspace\src\navigator.rs - navigator::ViewTag (line 16) - compile fail ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.44s

   Doc-tests hbstudio

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

로그: `target/s3-x/cx-b-gate-1.log`. 최종 PASS 그대로 커밋했다.

## S3-CX c 수용 근거와 결정

- 수용 6·7·11~14의 c 몫: `import_source(&ImportRead)`가 여섯 갈래를 계획 읽개 답으로 옮기고 CLI가 그것만 부른다. 빌리는 인자를 받아 CLI가 읽은 InputFile을 기록 입력/진단용으로 그대로 보관한다. File의 경로 표기·바이트·공급 digest와 실패 갈래/글을 보존한다. hbs_files→hbs_plan 간선은 C0가 이미 추가한 것을 확인했고 매니페스트를 고치지 않았다.
- `decode_profile_chain`이 모든 층을 복호하고 모두 성공하면 resolve_profile을 부른다. 깨진 층을 빼고 풀이하지 않고, 중간 실패 뒤의 진단도 남긴다. ProfileLayerFindings는 진단 없는 파일까지 입력 순서 그대로이며 이름과 경로를 명시한다. 풀이 진단은 잎에 붙고 경고뿐이면 profile이 있다. 임의로 만든 빈 사슬은 EmptyChain, 이름/UTF-8/TOML 오류는 원래 ChainError를 보존한 File이다.
- CLI의 독립 import match와 층 복호/풀이 본문을 제거했다. 깨진 사슬의 마지막 Decode는 잎부터 처음 error가 있는 파일과 그 파일의 error 수다. 기존 처음 오류 파일을 가리키는 의미를 유지하면서 앞의 모든 진단을 출력할 수 있다. 이 선택은 CX 추측 금지 6의 작성자 결정이며 계약 50 A4·8.2에 적었다.
- hbs check에 가운데 층/뒤 조상 오류를 함께 주어 두 파일의 정확한 줄/칸·종류, 진단 순서, 마지막 Decode 파일·수, 종료 2, stdout/기록 없음이 확인된다. 새 시험의 최초 기대에 진단 칸 뒤 쌍점을 하나 잘못 적어 실패했고, 계약 7.3의 기존 꼴(칸 뒤 공백)에 맞췄다. 기존 시험 기대는 바꾸지 않았다.
- 고친 파일: files import/chain/decode_chain/lib와 shared_decode 시험; CLI loader와 check/chain 시험; files/cli 계약 문서. 기존 G의 beside.rs·derived.rs는 그대로이며 공통 채택은 GW2다. 기존 read_profile_chain의 공개 동작은 그대로다. 입력 한도/읽기는 앞 행의 계약이며 두 새 함수는 IO 없이 읽은 바이트만 쓴다.
- 의존성·lock·가져온 코드·새 설정·기준 바이트 변경: 없음. G와 기존 CLI의 진단/기록/다이제스트 시험은 핵심 gate에 포함한다. 매핑의 비 Unicode 경로는 기존 lossy 규칙이며 정상 CLI 입력은 앞에서 Unicode를 검사한다.

### S3-CX c 새 시험과 잡는 변이

| 시험 | 잡는 변이 |
|---|---|
| shared_decode::every_import_answer_preserves_its_declared_plan_meaning | 여섯 갈래 혼동, formed path 대신 file.path 사용, BOM/CRLF 변경, digest 재계산, Unreadable 이유 유실 |
| shared_decode::failed_middle_leaf_and_two_layers_keep_all_files_and_each_finding | 첫 오류에서 중단, 깨진 층을 빼고 풀이, 파일 차례·범위·이름/경로 유실, 입력 바이트 변경 |
| shared_decode::resolution_findings_belong_to_the_leaf_and_warnings_keep_the_profile | 풀이 진단을 조상에 붙임, 경고로 profile 제거, 실패한 풀이의 profile 유지 |
| shared_decode::caller_built_invalid_chains_return_their_actual_failure | 빈 사슬 panic/성공, UTF-8/TOML 원인·경로·발췌 유실, 파일 이름을 expected_name에 주지 않음 |
| check::chain::a_broken_middle_reports_every_layer_before_the_first_error_file | CLI가 공통 함수의 뒤 조상 진단을 버림, 종료/진단 순서/위치/멈춤 파일·수가 다름, 실패 전 기록 생성 |

### S3-CX c gate 출력

```text
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_wire

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_workspace

running 5 tests
test crates\hbs_workspace\src\ids.rs - ids::DocumentId (line 9) - compile fail ... ok
test crates\hbs_workspace\src\navigator.rs - navigator::ViewTag (line 16) - compile fail ... ok
test crates\hbs_workspace\src\ids.rs - ids::OpenRequest (line 31) - compile fail ... ok
test crates\hbs_workspace\src\completion.rs - completion::CompletionRequest (line 31) - compile fail ... ok
test crates\hbs_workspace\src\ids.rs - ids::CreateRequest (line 51) - compile fail ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.36s

   Doc-tests hbstudio

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

로그: `target/s3-x/cx-c-gate-1.log`. 최종 PASS 그대로 커밋했다.

## S3-CX d 수용 근거와 결정

- 수용 8~14의 d 몫: `engine_path`는 실행 파일 옆 hbs.exe, `run_folder_place`는 찾은 프로젝트가 있으면 그 폴더, 없으면 연 폴더의 .hbstudio/runs를 짓는다. P 선택은 함수 안이다. 발견은 IO 없는 자리 함수가 하지 않으며, 호출자는 find_project(opened_folder.join(PROJECT_FILE))의 성공 결과 또는 같은 탐색을 한 분석 결과를 준다. 발견 오류를 None으로 바꾸지 않는다. AppPlaces 리터럴을 깨지 않도록 별도 함수로 더했다. known-folder 실패와 엔진 자리 계산은 독립이다.
- `collect_run_inputs(RunInputFiles)`는 받은 테스트 차례, 각 닫힘 차례, 실행 프로필의 잎 먼저, 목록 프로필의 A8 차례/잎 먼저를 한 곳에서 digest 목록으로 모은다. sim/procedure 없음은 None이며 중복과 입력 목록의 빈 값은 그대로다. InputFile.digest를 재해시하지 않고 경로/파일 바이트를 다시 읽거나 복사하지 않는다. 반환 RunInputDigests가 digest만 소유하고 as_inputs로 기존 RunInputs를 빌려 준다.
- CLI A12의 별도 digest 목록 구성은 제거하고 파일 참조 목록만 공통 함수에 준다. 이전 열일곱 run 블록 전부를 같은 파일 바이트로 공통 함수에 주어 기존 값과 같음을 확인했다. 기록 머리/대화록/1·2단계 기준 바이트는 바꾸지 않았다.
- 새 손 기준 fixtures/s3/digests/run-import.txt는 run shared_import 한 블록이다. 두 새 LF 문자열의 바이트와 계산 근거는 files 39절에 적었다. 프로필/모델은 기존 예제 ecu_a이고 registry example은 S3-CS 뒤 값이다. 새 test/import 파일과 다섯 줄 블록을 제품 코드 없이 target/s3-x/*.bin에 손으로 써 두 도구로 따로 계산했다.
- 계산 명령: PowerShell `Get-FileHash -LiteralPath <target/s3-x/cx-d-test.bin 또는 cx-d-import.bin 또는 cx-d-run-text.bin> -Algorithm SHA256`; 네이티브 `C:/Program Files/Git/usr/bin/sha256sum.exe -- <같은 파일>` (PowerShell 직접 실행, Git Bash 없음). 결과는 test=a733138834b28986ba9d93febae9b4d4dc18f280ffaa0bc36083ac5466acc628, import=610e36bd05a7b921eee1210064ea99a73850137ddc24777baee2bb85ffc7dd7e, 블록=90ee8f3e40824b870e522ba6d9224aea77377e230bb4f9a1bf61329387e42b31로 모두 일치했다.
- 고친 파일: files run_inputs/places/project/lib와 run_inputs 시험; CLI run_inputs와 run_digests 시험; files 29.3·30·38·39, CLI A12·20.8, fixtures README의 3단계 한 줄과 새 기준. 의존성·lock·외부 코드·설정/환경 변수 추가 없음. 실제 AppData, 네트워크, 장비를 읽거나 쓰지 않았다.
- G의 함수 채택은 GW2이고 엔진 존재/실행 실패 표시는 G5b다. 기록 폴더 생성은 엔진 기록 저장소, gitignore는 4단계다. 자리 함수는 입력 경로의 존재·권한·절대성을 검사하지 않는다고 명시했다. 핵심 gate는 G와 기존 CLI 기록/대화록 시험을 포함한다.

### S3-CX d 새 시험과 잡는 변이

| 시험 | 잡는 변이 |
|---|---|
| run_inputs::engine_and_run_places_are_only_formed_and_the_project_choice_is_shared | 다른 엔진 이름/폴더, project 선택 무시, 프로젝트 없는 경우 오기, 경로 계산 중 폴더 생성 |
| run_inputs::input_collection_keeps_request_closure_and_chain_order_and_all_repetitions | 정렬·중복 제거, 잘못된 종류/차례, import를 전역 한 번만 넣음, 사슬 순서 뒤집음, optional 없음 채움, 경로 또는 재해시를 사용 |
| run_inputs::the_shared_import_reference_is_well_formed_and_hashes_its_hand_written_text | 판/블록 이름·줄 수·줄 끝 바이트 또는 손 해시 불일치 |
| run_digests::the_common_collector_preserves_all_seventeen_run_blocks | 기존 실행 중 하나의 테스트/프로필/모델/목록/레지스트리 digest 또는 차례 변경 |
| run_digests::the_common_collector_matches_the_hand_hashed_import_run | 공통 수집의 import 누락/차례/다른 파일 바이트, 기준에 잘못 인용한 예제/레지스트리 |

### S3-CX d gate 출력

```text
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_wire

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_workspace

running 5 tests
test crates\hbs_workspace\src\ids.rs - ids::CreateRequest (line 51) - compile fail ... ok
test crates\hbs_workspace\src\completion.rs - completion::CompletionRequest (line 31) - compile fail ... ok
test crates\hbs_workspace\src\ids.rs - ids::OpenRequest (line 31) - compile fail ... ok
test crates\hbs_workspace\src\navigator.rs - navigator::ViewTag (line 16) - compile fail ... ok
test crates\hbs_workspace\src\ids.rs - ids::DocumentId (line 9) - compile fail ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.35s

   Doc-tests hbstudio

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

로그: `target/s3-x/cx-d-gate-1.log`. 최종 PASS 그대로 커밋했다.

## S3-C1 2부 g 수용 근거와 결정

- 수용 1~3·13~17: 계약 51의 공개 값/읽개/호스트 저장 골격, 제품 뿌리, 형식 표, fixture 값과 쓰기 표지, 새 hbs_machine_store.md, ux.md 3절의 세 행을 추가했다. 실제 파일 IO 본문은 지시대로 S3-N3의 NotInThisStage이며 실패 대신 빈 기록/없음/성공을 주지 않는다. 프로세스·장비·네트워크·AppData 접근은 없다.
- 이름: 계획 StationRoot/Station/StationError는 read::StoreRoot/write::MachineStore/read::StoreError다. product_root는 Result<&AppFolders, &AppFolderError>를 받아 local/station을 짓고 오류를 그대로 보존한다. StoreRoot::new는 상대 경로를 거부한다. 파일 종류는 trust/conformance/permits/locks/energize.json 다섯, 판 멤버는 store_revision 정수 1이다. 문서 9절에 종류별 손 JSON 견본과 닫힌 철자/필수·null 규칙을 적었다. 이 모양의 serde 본문은 N3다.
- **잠금 키의 답:** 작업 중 질문에 사용자가 정규 주소를 항상 쓰라고 답했고, 이어 판정 28절을 읽으라고 지시했다. 새 28절을 읽었다. DeviceKey::for_address/for_device는 hbs_bench의 주소 정규화 한 함수만 사용한다. unit/이름/드라이버/신원 단서·보고된 신원은 키에 없고 같은 주소 뒤의 장비들은 하나를 공유한다. 별칭 주소와 USB 재연결로 COM 번호가 바뀌는 한계를 문서 10절에 이름 붙였다. 4단계에서 다시 보고 신원 유일성 선언이 생길 때만 계약을 넓힌다.
- Owner는 세션 글, ProcessStamp의 pid/created 값만 옮긴 ProcessIdentity, 어댑터의 같은 신원과 선언 EOF 기한 Option이다. rpc 간선을 추가하지 않았다. 호스트의 정확한 신원별 관찰에서 하나라도 Alive면 Busy, 모두 Gone일 때만 이전 소유를 바꿀 수 있으며 누락/Unknown/모순은 LifeUnknown이다. 잠금 drop은 해제가 아니다. 어댑터 EOF 기한이 모르면 0으로 채우지 않는다.
- 기록 의도는 Energize/ImageChange를 나눴다. 안전 지령의 settle_channel은 통전 의도만 지우고, 이미지 의도는 성공한 이미지 동작의 finish_image로만 지운다. 끊긴 굽기의 unknown이 안전화 때문에 사라지지 않게 한다. 모든 file 내용 쓰기는 N3에서 save_file 하나를 쓰고 같은 파일의 읽기/수정/교체를 배타화한다. 저장은 장비 소유를 OS 프로세스 잠금으로 대신하지 않는다.
- TrustEntry는 (id, 판, 자리)에 나열된 파일 전체 pack_digest와 선택 인터프리터 경로를 지닌다. FoundPack은 아직 그 digest가 없어서 pack_states는 완전한 PackCandidate 목록을 받는다. 결과도 후보의 판/자리/digest를 남긴 PackTrustState다. 기존 files::load_registry의 id만 있는 상태 인자로 줄여 넘기면 다른 바이트가 Enabled가 될 수 있음을 발견했다. N3/N6 채택에서 이 정보를 잃지 않는 작은 적재기 계약 변경이 필요하다(문서 5절). 지금 소비자는 추가하지 않아 기존 적재 답은 그대로다.
- 적합성은 Declared/SelfSimulation 두 수준만 표현하며 현재 digest와 다를 때의 유효 수준과 원래 저장 증거를 따로 남기는 ConformanceRead다. 허가는 안전 지문/벤치/프로필/신원 상태와 원문/선택 테스트 digest/UTC 만료/without_watchdog 값이다. 제품 발급 표면은 없다. 판단은 엔진 몫이다.
- fixtures의 writer 두 개도 단계 표지다. GW2·N6·GATE는 N3 뒤이므로 별도 JSON/저장 구현을 먼저 만들지 않는다. 손 값은 신뢰/성과/허가/프로세스 신원/채널을 서로 혼동하지 않는 시험으로 확인했다. 제품 폴더 대신 target 아래 없는 시험 뿌리에서 쓰기 표지가 파일을 만들지 않음도 확인했다.
- 첫 gate는 src/write.rs의 cfg(test)에서 fixtures를 참조해 정책상 실패했다. 테스트를 src/fixtures/host_tests.rs로 옮기고 writer의 뿌리는 crate 안에서만 보이게 했다. 정책은 고치지 않았다. 둘째는 큰 SaveFailure 오류 때문에 clippy가 실패해 Save 안의 원인을 Box로 보관했다(값/원인 보존). 셋째는 read.rs의 시험 모듈 뒤에 제품 항목을 둔 clippy 오류여서 시험 모듈을 끝으로 옮겼다. 최종 gate는 아래와 같다.
- 고친 경로: machine_store src/lib/read/write/records/format, src/fixtures, tests/contract 및 단일 통합 시험 루트; 새 계약 문서; ux.md 3절의 세 행만. 의존성/lock/보호 정책/기준 바이트/가져온 코드/환경 변수·설정: 변경 없음.

### S3-C1 g 읽기와 쓰기 표면 (주도 세션의 정책 좁힘용)

- 앱 제품 코드가 열어 쓸 모듈: hbs_machine_store::read. 타입: StoreRoot, StoreError, TrustReader, TrustEntry, TrustRecord, PackCandidate, PackTrustState. 함수: product_root, pack_states. 메서드: StoreRoot::new/as_path, TrustReader::open/read_trust. 쓰는 타입 반환/변환/Deref/trait 없음.
- 앱 시험에서만 열 모듈: hbs_machine_store::fixtures. 손 값: trust_record, conformance, permit, owner, device_key, channel. 쓰기: write_trust, write_permit(둘 다 N3까지 단계 표지). public 쓰는 객체를 만드는 fixture 생성자는 없다.
- 앱에서 막을 모듈: hbs_machine_store::write, format. write의 객체: MachineStore. 메서드: open_writer, enable_pack, disable_pack, read_conformance, record_conformance, read_permit, device_locks, acquire_device, release_device, record_intent, settle_channel, finish_image, survivors. 데이터: LockError, AdapterOwner, CapabilityLevel, ChannelKey, ConformanceKey/Level/Read/Result, DeviceKey/DeviceLock, IntentKind, Owner, Permit/PermitBinding/PermitIdentity, ProcessIdentity/Life/Observation, Settled, Survivor. DeviceKey의 for_address/for_device/as_str는 값 규칙이다. records 모듈은 private다.
- 리드 요청: 보호된 machine-store-app 규칙을 위 읽기 표면과 시험 fixture에 맞춰 좁힌다. G의 금지 경로 호출을 임시로 넣어 정책을 검증하는 일은 이 행에서 하지 않았다. 실제 G 채택은 CGd d1·GW2다.

### S3-C1 g ux.md에 추가한 세 행의 원문

| 장비 잠금 | 세션 X가 사용 중 | 설계 7장 DUT-8, 계약 51. X는 기록된 소유 세션의 이름이며 엔진 또는 기록된 어댑터가 살아 있는 잠금의 두 번째 소유 시도에 쓴다 |
| 통전 기록부의 생존 채널 | 통전 가능성 남음 | 설계 7장 HB-24, 계약 51. 아직 지우지 못한 의도가 남은 채널을 벤치·장비·끝점·채널·역할 이름과 함께 보인다. 실제 통전의 확인이나 측정은 아니다 |
| Job 확인 | Job 안 / Job 밖; 닫힐 때 종료 / 닫힐 때 종료 안 함; 분리 가능 / 분리 불가; 확인할 수 없음 | 설계 7장 프로세스 모델, 계약 31·51, 판정 26절 b(2). in_job·kill_on_close·breakaway의 각 Ok(true)/Ok(false)를 앞의 세 쌍으로 보이고, 각 Err은 그 항목의 `확인할 수 없음`과 원인을 보인다. 모르는 칸을 false로 채우지 않는다 |

### S3-C1 g 새 시험과 잡는 변이

| 시험 | 잡는 변이 |
|---|---|
| contract::product_root_uses_only_the_given_local_folder_and_preserves_unavailability | 로밍/대체 자리 사용, station 중복/누락, 앱 폴더 오류 소실, 상대 경로 수락 |
| contract::file_kinds_and_the_revision_member_are_the_hand_written_contract_table | 파일 종류·철자·판 변경, fixture의 성과 수준을 다르게 줌 |
| contract::lock_keys_normalize_addresses_and_ignore_units_names_and_identity_clues | 정규화 없이 키 생성, 같은 주소의 unit/신원 단서/이름에 따라 키 분리, 다른 주소를 같은 키로, 지원 밖 주소 우회 |
| contract::fixture_writers_report_their_boundary_and_leave_the_test_root_absent | fixture가 성공/빈값으로 표지를 숨기거나 실제 폴더/파일 생성 |
| contract::hand_values_keep_trust_permits_evidence_and_process_identity_distinct | 손 값의 pack digest와 안전 지문 혼동, 신원 원문·UTC 만료·생성 표식·EOF 한도·채널 이름 변경/유실 |
| read::tests::reader_and_state_rule_keep_their_stage_boundary | 읽기/상태 규칙이 단계 밖에서 빈 기록 또는 NotEnabled/성공을 돌려줌 |
| fixtures::host_tests::every_host_operation_reports_its_stage_instead_of_succeeding | 호스트 메서드 하나가 성공/없음/빈목록으로 단계 표지를 감추거나 작업 이름 혼동 |
| TrustReader compile_fail 두 개 | 읽개에 enable_pack을 더함, writer로 Deref/참조 변환 추가 |

### S3-C1 g gate 출력

```text
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_wire

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_workspace

running 5 tests
test crates\hbs_workspace\src\ids.rs - ids::DocumentId (line 9) - compile fail ... ok
test crates\hbs_workspace\src\completion.rs - completion::CompletionRequest (line 31) - compile fail ... ok
test crates\hbs_workspace\src\ids.rs - ids::CreateRequest (line 51) - compile fail ... ok
test crates\hbs_workspace\src\ids.rs - ids::OpenRequest (line 31) - compile fail ... ok
test crates\hbs_workspace\src\navigator.rs - navigator::ViewTag (line 16) - compile fail ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.39s

   Doc-tests hbstudio

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

로그: `target/s3-x/c1-g-gate-4.log`. 최종 PASS 그대로 커밋했다.

## S3-C1b e 수용 근거와 결정

- 수용 1·2·3·4·6·12: engine/CLI의 W-3 맞춤을 했고 기존 결과 기대나 1·2단계 기준 바이트는 바꾸지 않았다. RunTarget은 Simulated 하나다. Engine::new의 requires_arming 분기와 Engine::handle의 Safety 입력, 내부 Run의 같은 갈래만 NotInThisStage다. 모든 새 입력은 그 단계 오류이고 상태를 바꾸지 않는다. S3-N2가 본문을 채운다. 핵심 gate 최종 출력은 아래다.
- 수용 5: 공개 연습 입구는 hbs_engine::fixtures::rehearsal_config(call_deadline_ms) 하나다. lib의 fixtures 모듈과 target의 SessionShape::REHEARSAL에만 feature cfg가 있으며 뒤 상수는 pub(crate)다. 제품 열거형의 cfg 갈래 없음. SessionShape의 필드는 private, 제품 생성 값은 SIMULATOR뿐이다. 주소·포트·벤치 문서·실행 파일·transport를 받지 않는다. CheckedCall 생성 fixture도 없다. 비공개 필드를 외부에서 만들지 못함은 compile_fail이다.
- 수용 7~10: hbs_engine.md 17.1~17.14에 부록 1 1.2.3의 1~26, N 계획의 11개 추가 요구, 세션/시계, 무장 상태별 효과, 토큰/허가, 가드 재검토, 신원 변환/원문/4상태, 순서/사다리/최악 시간, 종료 경로, N2 사례 34행을 적었다. 판정 24의 NotDeclared/Unverifiable 허용과 Mismatched 거부, nominal/장비 하한/DUT min 구별을 따른다. 판정 28의 주소 잠금과 별칭·COM 한계도 이어 받았다. I5의 별도 계약 검토는 단계 전체 검토 몫이며 이 행이 스스로 닫았다고 세지 않는다.
- 입력 이름: Input::Safety(Box<SafetyInput>) 안의 18갈래(SessionOpened, Arm, Control, ControlLost, Console, Suspend, RecordFailed, Wake, ConnectionFailed, AdapterEnded, Restarted, Invalidated, FingerprintChanged, KickRejected, HealthResult, JournalResult, PlanStored, Safed). 효과는 Effect::Safety 안의 StorePlan/Safe/Health/Cancel/Kick/Journal/WakeAt/EndAdapter/RestartSafeOnly. 일반 장비 호출은 기존 Call(CheckedCall), 무장 원인은 CallCause::Arming. SessionDescription/Connection/Device는 이미 열린 값만 지닌다. PermitBinding/SessionPermit/SessionIdentity는 IO 저장 타입 없이 순수 값이며 판단은 N2다.
- 세션 모양: 계획의 “시뮬레이터 세션/연습 세션”은 SessionShape::SIMULATOR와 비공개 REHEARSAL이다. RunConfig는 Copy 유지, session 추가. 원천은 RunTarget::source, 시계는 RunConfig::clock(시뮬레이터 virtual, 연습 engine)이다. 시뮬레이터 입력으로 연습 형태로 전환하는 길은 N2 뒤에도 거부한다. 연습 source는 simulated이고 수준은 Declared/SelfSimulated뿐이다.
- 상수와 이유: MAX_CONNECTIONS=16(계획), MAX_KICK_DEVICES_PER_CONNECTION=8(판정 26과 RPC kick 칸). 넘으면 kick_capacity로 무장 거부. IDLE_LIMIT_MS=300000(무인 무장 5분 상한), PAUSE_LIMIT_MS=60000(정지 1분 상한), TEARDOWN_LIMIT_MS=10000(범위 정리 10초 상한), T1_MS=1000/T2_MS=5000(협력 취소/두 번째 안전 요청의 기본 여유), KICK_PERIOD_MS=250(엔진 고리가 발행하는 주기). 프로필은 줄이기만 하고 드라이버의 더 긴 요청 기한은 T1/T2를 넓힌다. 누적 지연과 EOF/latency/grace 예산은 checked 연산, 빠진 필수 선언이나 넘침은 safety_bound_unknown 거부다. Timing::Uninterruptible의 grace는 요청 기한 전체, 그 외 0이며 호출 전 저장한다. 중단 불가 동작의 실제 디버거 굽기는 5단계다.
- 수용 11의 작은 계약 변경(판정 24.5): 기존 ArmEvent.reason/Detail을 사용해 무장 성공의 실제 검사 상세를 kind=arming_checks로 보존한다. 이전 wire 문장이 armed에 reason을 금지하여, 엔진이 계산한 장비별 최악 시간·nominal 없어 검사 안 함·승인·without_watchdog를 기록할 곳이 없었다. 53과 wire 26.2 문서, 손 바이트 fixtures/s3/runs/arming_checks.lines, 독립 손 값 hbs_record::fixtures::arming_checks()/TEXT_ARMING_CHECKS를 함께 추가했다. 새로운 record 타입/전송 필드는 없다. 상세 text를 상태 판정용 프로토콜로 해석하지 않는다. 실제 코덱 비교는 N4w이며 현재 시험은 일반 JSON 읽기로 두 손 형태를 비교한다. README 3단계 공통 손 기준 표에 이 예외를 명시했다. C2f r2도 이 규칙을 받는다.
- 무장 거부 Detail.kind의 철자는 문서 17.5 표의 arm_authority_missing, fingerprint_mismatch, identity_mismatch, permit_binding_mismatch, permit_expired, permit_watchdog_missing, device_approval_missing, pack_not_allowed, safe_plan_unstored, health_unconfirmed, protection_unconfirmed, safety_bound_unknown, kick_capacity다. C2f의 거부 대화록과 C2b b2가 이 값/글의 엔진 몫을 받는다. 해제/사다리/제어 손실/신원/검증은 기존 계약 53 타입과 철자를 쓴다.
- W-3 파일: CLI src/session.rs의 RunConfig 두 곳(제품과 budget 시험), engine tests/harness/mod.rs와 tests/surface/mod.rs 각 한 곳에 SIMULATOR. CLI src/text.rs 새 EngineError 갈래와 기존 단위 시험 표에 한 기대를 추가. hbs_cli.md 6.1절 12행만 맞춤. CLI의 다른 파일/기존 시험 기대/기준 바이트는 고치지 않았다.
- 검증 중 바로잡은 것: 새 손 JSON의 멤버 수 기대를 8로 잘못 세어 실패한 것을 실제 계약의 7로 고쳤다. 첫 core는 RunConfig 맞춤 과정에서 같은 target 줄을 가진 CLI 시험 Launch에 session을 잘못 더한 E0560을 잡았다. 그 불필요한 한 줄을 지웠다. 정책/경고 억제/manifest를 고치지 않았다.
- 의존성·Cargo.lock·보호 경로 변경·가져온 코드·환경 변수/설정·실장비/포트/GUI/프로세스 실행: 없음. 이 행의 시험은 순수 값과 기존 core 시험뿐이다. 문서는 4단계 이후의 레벨 스트림/파생 읽기/타입 키, USB 재포착 알림 부재, 실제 OS 계기·장비·Windows 지터·G7 자손 한계를 적었다. 동작 본문 N2, 프로세스 32b/N4l, 무장 호스트 N6, 쌍둥이 kick/health의 기존 거부 교체 F1/32b, 관문 GATE, 제품 벤치 생성 ON이 남는다.

### S3-C1b e 새 시험과 잡는 변이

| 시험 | 잡는 변이 |
|---|---|
| stage_three::every_new_input_returns_the_stage_error_and_preserves_the_next_simulator_answer | 새 입력 하나가 성공/빈 효과로 통과하거나 입력 거부 중 시각·대기 상태를 바꿈. 18갈래와 하위 제어/콘솔/무효화 등을 합친 33개 입력을 시작 전·실행 중 비교 |
| stage_three::only_the_fixture_shape_requests_arming_and_it_still_returns_the_stage_error | 연습이 무장 없는/virtual/bench로 둔갑, fixture가 deadline을 버림, 골격 생성이 실행 가능 엔진을 줌 |
| stage_three::safety_ceilings_are_the_declared_contract_values | 계약의 접속점·kick 칸과 상수 기한이 바뀌어 하류가 다른 상한을 가정 |
| SessionShape compile_fail | 외부에서 arming=true를 만들어 fixture 경계를 우회 |
| arming_checks::successful_arming_can_preserve_real_checks_and_unchecked_bounds | 손 바이트와 사건 값의 종류/상태/상세/시각/시계/원천 불일치, 검사 안 함을 삭제, 판·LF·BOM 규칙 훼손 |
| text::tests::the_engine_and_fold_errors_have_the_words_of_8_4의 새 기대 | 단계 오류가 고정 “쓸 수 없음(이 단계에 없음)” 외 문구/내부 결함으로 보임 |

### S3-C1b e 리드와 후속에 넘기는 것

- S3-C2b b2의 hbs_cli.md 8.4절 추가 행: EngineError::NotInThisStage → `hbs: 쓸 수 없음(이 단계에 없음)`.
- 기록 계약 변경은 위 근거와 손 기준으로 이 세션에서 처리했다(판정 24.5). N4w는 armed의 reason을 무조건 거부하면 안 된다. 새 전송 필드 정책 등록은 없다.
- I5 재검토 표와 연습 세션 가둠은 단계 전체 안전 검토가 별도로 본다. 제품 연결/무장/주소 기반 생성은 ON 전 계속 없다.

### S3-C1b e gate 출력

```text
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_wire

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_workspace

running 5 tests
test crates\hbs_workspace\src\ids.rs - ids::DocumentId (line 9) - compile fail ... ok
test crates\hbs_workspace\src\navigator.rs - navigator::ViewTag (line 16) - compile fail ... ok
test crates\hbs_workspace\src\ids.rs - ids::CreateRequest (line 51) - compile fail ... ok
test crates\hbs_workspace\src\ids.rs - ids::OpenRequest (line 31) - compile fail ... ok
test crates\hbs_workspace\src\completion.rs - completion::CompletionRequest (line 31) - compile fail ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.35s

   Doc-tests hbstudio

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

로그: `target/s3-x/c1b-e-gate-2.log`. 최종 PASS 그대로 커밋했다.

## S3-C1b h: 관문 목록과 손 입력

### 변경 요약과 수용 근거

- 수용 1·2·13: `docs/interfaces/safety-gate.md`에 G 7개·I 13개·Q 7개·R 4개, 총 31행을 세웠다. 항목과 확인 방법은 설계 16장 3.6절 원문, ACC와 계약 자리·담당 꾸러미·확인 결과·빈 시험 칸을 붙였다. 아직 안전 관문 통과가 아니다.
- 수용 14: 실제 프로세스/순수 핵/라이브러리 확인을 항목별로 가르고 G7의 실제 엔진 둘·실제 엔진 트리 종료를 사용하지 않는 낮춘 확인과 T-5·OD-39의 까닭을 적었다. R1은 ADR 0034의 같은 세션 구현 예외와 별도 계약 검토를 명시했다. R2의 주소 없는 fixtures 가둠, 자동 gate 검사 부재, `-StageEnd`가 ON 부재를 못 잡는 점, 모든 종료 계기, I·Q 답, ON의 미검증 제품 길과 실장비·OS·기계 의존 한계를 실었다.
- 수용 15~17: `fixtures/s3/gate/` 19개 파일은 손 입력이고, README의 gate 소절에 파일별 판·비교 방법·소비자를 적었다. 다른 README 소절은 바꾸지 않았다. 기준 실행 기록·다이제스트 기준·PC 저장 JSON은 추가하지 않았다. 프로세스·TCP·실제 장비·PC 저장 접근 없이 순수 hbs_engine 시험 네 개가 모든 파일을 검사한다.

### 파일마다의 원천과 쓰임

| 파일 | 손으로 쓴 근거 | 관문 |
|---|---|---|
| power.hbt | hbs_script 문법, hbs_engine 17.12·17.13 | G1~G4 |
| parallel.hbt | 같은 언어 계약, hbs_engine 17.9 | G5·G6 |
| limit.hbt | hbs_bench 21·31.4, hbs_engine 17.7 | G2·I5·I10 |
| gate.dut.toml | hbs_bench 20·21: 레일·역할·안전 순서 | G1~G7의 역할 자료 |
| gate.sim.toml | hbs_bench 시뮬레이션 모델, hbs_sim의 supply 쌍둥이 | G1~G6 |
| gate.bench.toml | hbs_bench 19·31.2: 숫자 IPv4/COM·unit·기대 신원 | G5~G7·ACC-3.17 |
| empty.faults.toml | hbs_sim 28.6의 빈 계획 | G3 |
| reject.faults.toml | hbs_sim 28.6 reject·detail | G1 |
| no_reply.faults.toml | hbs_sim 28.6 no_reply | G1·G4 |
| late_reply.faults.toml | hbs_sim 28.6 late_reply | G1 |
| exit.faults.toml | hbs_sim 28.6 exit·code | G1 |
| out_of_limit.faults.toml | hbs_sim 28.6 out_of_limit·field·value | G1 |
| foreign_setpoint.faults.toml | 같은 꼴의 setpoint 읽기 결함 | G2 |
| safe_exit.faults.toml | 같은 exit 꼴, off의 첫 호출 | G1·G5 |
| stalled.script | hbs_wire invoke, hbs_testkit 12.2 stall | G5·I13 |
| safe_ok.script | hbs_wire device.safe, hbs_testkit 6.2 hold | G5 |
| safe_failure.script | hbs_wire 24.2 reason, hbs_testkit 12.2 linger | G5 |
| orphan_file.script | hbs_wire 24.1 health, hbs_testkit 12.4 grip file·linger | G7 |
| orphan_port.script | 같은 health, hbs_testkit 12.4 grip port·linger | G7 |

### 시험과 잡는 변이

- `the_hand_profile_model_and_scripts_form_runnable_inputs_except_the_named_limit_case`: 역할 선언·레일·모델을 망가뜨리거나 정상 스크립트를 실행 불가로 바꿈, 한계 위반을 통과시키는 변이. limit은 임의 오류만으로 성공하지 않고 `limit-exceeded` 진단도 요구한다.
- `the_hand_bench_has_only_document_addresses_and_exact_distinct_channel_bindings`: 주소·unit·기대 신원 또는 두 채널 연결의 손 토큰을 바꾸는 변이.
- `every_fault_plan_matches_the_separate_hand_tokens_and_the_declared_kind_shape`: 결함 판·키·발동 번호·종류에 맞지 않는 추가 필드·누락을 잡는다. 별도 손 TreeBuilder 선언은 전체 원문 토큰을 대조하며 제품 결함 해석기의 통과로 세지 않는다.
- `replay_fragments_have_the_declared_header_blocks_and_directive_positions`: 판 줄·요청/답 방향·끝 지시 뒤 줄·잘못 놓인 grip을 잡는다. 다섯 대본은 완전한 세션이 아닌 교환 한 개의 단계 조각임을 명시했다. JSON 의미 코덱과 새 지시의 실행은 N4w·F1·GATE 몫이다.
- 추가 읽기 검증: PowerShell `ConvertFrom-Json`으로 대본의 손 JSON 10개가 모두 문법에 맞음을 확인했다. 코덱 출력이나 fold 결과를 기준으로 복사하지 않았다. 문서/README 상대 링크는 모두 파일 존재를 검사했고 `gate` 제목과 참조 절·선행 계약 자리를 읽어 대조했다. 후속 계약 32b·34r는 아직 없는 절 링크를 만들지 않고 계약 번호로 적었다.

### 설계 결정·남긴 것

- 새 fixture 생성기나 제품 표면이 필요하지 않아 모든 손 자료와 TreeBuilder 선언을 `hbs_engine/tests/gate_inputs/`에 두었다. 파일 경로 getter는 추가하지 않았다.
- 판정 28의 정규 주소 잠금, unit·신원 제외, 별칭·USB COM 변경 한계를 목록에도 연결했다. 임의 예 COM 번호는 주소 계약 범위 안인 COM99를 썼다.
- h의 네 시험은 모양·정적 연결을 닫는다. 안전 관문 실행, 새 결함 지시, 제품 바이트 코덱, 독립 검토와 소유자 확인은 닫았다고 세지 않는다.
- 의존성·lock·보호 경로 변경, 새 단계 표지, 가져온 코드와 라이선스: 없음.

### gate 출력

```text
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_wire

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_workspace

running 5 tests
test crates\hbs_workspace\src\navigator.rs - navigator::ViewTag (line 16) - compile fail ... ok
test crates\hbs_workspace\src\ids.rs - ids::OpenRequest (line 31) - compile fail ... ok
test crates\hbs_workspace\src\ids.rs - ids::DocumentId (line 9) - compile fail ... ok
test crates\hbs_workspace\src\completion.rs - completion::CompletionRequest (line 31) - compile fail ... ok
test crates\hbs_workspace\src\ids.rs - ids::CreateRequest (line 51) - compile fail ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.28s

   Doc-tests hbstudio

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

로그: `target/s3-x/c1b-h-gate-2.log`. 최종 PASS 그대로 커밋했다.


## S3-C2f a4: 제어·묶음 C의 손 기준

### 변경 요약과 수용 근거

- 수용 1·2·6: 필수 대화록 다섯·대본 셋·변형 줄 둘을 모두 썼고, 판정 26절 c(1)이 지시한 `c_heartbeat.script`를 더했다. 총 11개다. aside는 그 파일 하나의 머리에만 있고 heartbeat 메시지 줄은 대화록·대본에 없다. 변형 줄은 메시지 표를 위해 heartbeat 자체를 가진다. 기존 대본 지시는 hold/exit뿐이고 aside 실행은 F1 전까지 미검증이다.
- 수용 3~5: 일반 JSON으로 별도 손 교환·봉투·몸 필드 순서 표와 대조한다. 시작·진행·끝은 simulated, 이미지 대체 없음, Stop의 requested와 finished를 구분한다. 실제 CS 뒤 손 기록의 입력·실행 다이제스트·첫 테스트 위치를 견준다. c_digest는 기대 해시 하나만 바꾸고 실제 해시·자료 경로·기존 CLI 오류 문장을 고정했다.
- 수용 7·8: 제어 메서드 여덟, 거부 네 종류, 오류 일곱 코드·철자와 모르는 값, C 알림·건강·터널·기한·safe 이유·제어선이 각각 들어간다. 알려지지 않은 값·멤버의 파일 줄 번호를 시험과 README에 고정했다. 가림 대상은 반드시 `*`이며 목록 밖은 가리지 않는다. 해시 길이·소문자 hex, 주소·신원 예시를 검사한다.
- 수용 9·14~16: README control·transcripts 소절과 머리의 칸 뜻 한 문장, hbs_wire 시험 모듈, 11개 손 파일을 추가했다. 전송 계약의 빈 곳은 아래 작은 계약 보완으로 함께 닫았다. 앞 단계 기준/시험 기대, 보호 경로, 의존성/lock은 그대로다. 단계 표지·제품 동작 본문을 추가하지 않았다. 자체 시험 일곱 통과.

### 파일·줄 수·원천

| 파일 | 판 포함 줄 수 | 원천 |
|---|---|---|
| control/c_handshake.transcript | 5 | wire 25.1·25.4 |
| control/c_s1_boot.transcript | 10 | wire 25.4.1, s2 s1_boot 기록·digests/runs.txt |
| control/c_digest.transcript | 7 | 같은 s1_boot 입력, wire 25.2·25.4.1, CLI 8.2 Input(DigestMismatch) |
| control/c_refused.transcript | 8 | wire 25.4.1, s2 a_limit_static 머리, record 20.3의 R8 |
| control/c_stop.transcript | 12 | wire 25.4.1, s2 a_sim_lost 입력·첫 enter, record 7절의 시뮬레이션 종료 2 |
| control/held_sim.script | 15 | s2 a_sim_lost 대화록을 그대로 옮겨 마지막 exit만 hold로, testkit 6.2 |
| control/c_engine_lost.script | 7 | wire 25.4.1, s1_boot의 시작·첫 진행 뒤 EOF |
| control/c_outcome_unknown.script | 5 | wire 25.2·25.4.1, s1_boot의 시작을 받고 답 없이 끝남 |
| control/c_heartbeat.script | 13 | 판정 26절, wire 25.4.1, testkit 12.2 aside |
| control/variants.lines | 30 | wire 25.1·25.2의 모든 메시지·거부·오류 및 알려지지 않은 원문 |
| transcripts/variants.lines | 23 | wire 24.1·24.2의 C 몸·선택 멤버와 이유 표 |

직접 apply_patch로 손 바이트를 썼다. held_sim은 기존 손 파일을 PowerShell ReadAllText/WriteAllText로 옮기고 끝 지시 하나만 바꿨다. 시험 대상 코덱·엔진·fold·계획기·재생 상대를 호출해 기준을 만들지 않았다. 새 해시는 계산하지 않았고 기존 승인된 손 해시를 인용했다. 새 Rust fixture 생성 표면은 없다. `tests/stage_three_transcripts/`가 include_str로 읽는다.

### 작은 계약 보완과 결정 이유

판정 24절의 5에 따라 wire 25.4·25.4.1과 손 파일을 함께 보완했다. a2의 글은 첫 진행 위치·credit 시점·held 입력·Stop 종료 값·오류 경로 글을 확정하지 않아 a4의 결정적 기준을 쓸 수 없었다.

- 첫 테스트를 여는 순간 그 test 프레임을 첫 진행으로 출력 큐에 넣고 초기 credit을 소비한다. 이미 출력에 넣은 첫 진행을 최신 스택으로 바꾸지 않는다. 이후 credit 없는 최신 스택만 합친다. 임의의 중간 프레임 수를 고정하지 않는다.
- c_s1_boot의 원시 제어 상대는 finished까지 credit을 보류한다. 끝난 run의 credit은 무시한다. 자동 credit 클라이언트는 재생 상대가 start 블록의 답·진행·끝을 모두 쓴 뒤 credit을 읽는 방식으로 같은 송신 줄을 검증한다. 실제 엔진+클라이언트의 중간 진행 수가 손 대화록과 같다는 주장은 하지 않는다.
- c_stop은 중첩 단계가 없는 a_sim_lost 입력이므로 테스트 프레임이 바뀌지 않는다. credit은 즉시 돌려준다. 같은 스택의 반복 진행은 없고 끝의 스택 비움은 finished가 알린다. Stop은 들어간 테스트를 중단하여 시뮬레이션 기록 종료 2, 기록 완전 true다. 첫 진행만으로 current까지 읽혔음을 주장하지 않으며 그 걸린 호출 증거는 소비자·관문의 사건 장벽 몫이다.
- c_digest는 시험의 고정 상대 경로 tests/s1_boot.hbt를 실제 요청에 준다. 구조화된 경로만 가리고 기존 CLI 문장의 고정 상대 경로는 그대로여서 가림 함수를 넓히지 않았다.
- c_refused는 R8에 맞게 정적 검사 거절이며 r2의 새 기준을 가리킨다. c_engine_lost는 지시대로 진행 뒤 EOF다. held_sim은 장비 상대이므로 제어 heartbeat 접두가 필요하지 않고 판정 26의 별도 c_heartbeat가 그것을 맡는다.
- "읽는 크레이트"는 바이트 직접 읽기와 손 Rust fixture 소비를 함께 포함하되 후자는 표에서 fixture 소비라고 구별하도록 정했다. 앞 단계 표는 바꾸지 않았다.

### 시험과 잡는 변이

- `every_file_has_its_named_version_bytes_count_and_replay_directive_positions`: 줄/판/공백 바꿈, aside·끝 지시 위치, 대화록의 heartbeat 삽입.
- `each_scenario_matches_the_independent_ordered_exchange_table`: Stop 접수를 끝남으로 바꾸기, 정적 거부에 진행 추가, credit 위치·shutdown 누락, 요청 id 대응 깨기.
- `source_records_pin_the_saved_files_digests_and_first_test_position`: CS 전 다이제스트, 다른 입력·진행 제목/줄, c_digest의 한 해시 밖 변경.
- `replay_scripts_pin_loss_boundaries_and_copy_only_the_existing_device_exchanges`: held 상대 답 발명, 결과 불명 전에 started 응답, 엔진 유실 전에 진행 누락.
- `variants_cover_every_control_method_refusal_error_and_named_unknown_line`: 철자·오류 코드 누락, 알림을 요청으로 바꿈, 방향·모르는 멤버 위치·필드 차례 바꿈.
- `bundle_c_variants_pin_notifications_bounds_reasons_health_and_control_lines`: cancel/kick 요청화, 없는 기한을 0으로 바꿈, 이유 철자/제어선·원문 미지 멤버를 잃음.
- `masks_digests_addresses_and_identifiers_are_only_the_declared_examples`: 해시/제목까지 가리기, 가려야 할 경로·판 노출, 예시 주소·신원 변경.

### 리드 요청·남긴 것

코덱 바이트 N4w, 실제 재생 N4c/F1, 실제 엔진 N4e가 후속이다. 안전 관문이나 실제 COM 검증을 닫지 않았다. 단계 전체 검토가 손 규범과 작은 계약 보완을 함께 본다.

보호된 두 wire 정책 파일에 아직 없는 데이터 키(단순 손 JSON 키 훑기로 확인): actual, bytes, carrier, client, complete, control_lines, cts, directory, dsr, engine, eof_deadline_ms, example_extra, example_payload, exit_code, frames, input_sha256, iteration, latency_bound_ms, output_parent, profile_chain, ring, serial, sha256, status, targets, tunnel, voltage. example_*는 미지 필드 fixture, serial·voltage는 선언/장비 자료의 키이므로 일괄 전송 금지로 추가할지 여부는 리드가 구별한다. 정책은 고치지 않았다.

### gate 출력

```text
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_wire

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_workspace

running 5 tests
test crates\hbs_workspace\src\ids.rs - ids::CreateRequest (line 51) - compile fail ... ok
test crates\hbs_workspace\src\ids.rs - ids::DocumentId (line 9) - compile fail ... ok
test crates\hbs_workspace\src\ids.rs - ids::OpenRequest (line 31) - compile fail ... ok
test crates\hbs_workspace\src\completion.rs - completion::CompletionRequest (line 31) - compile fail ... ok
test crates\hbs_workspace\src\navigator.rs - navigator::ViewTag (line 16) - compile fail ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.31s

   Doc-tests hbstudio

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

로그: `target/s3-x/c2f-a4-gate-1.log`. 최종 PASS 그대로 커밋했다.


## S3-C2f r2: 기록의 손 변형과 정적 거부 기준

### 변경 요약과 수용 근거

- 수용 10: `runs/variants.lines`는 판 줄 `hbs-lines 1 record`와 홀로 선 사건 42개다. 벤치·리허설·일반 시뮬레이션 머리, 무장 네 동작과 해제 이유 일곱, 일시 정지 세 동작, 사다리 일곱, 연결 네 동작, 제어 상실 세 이유, 저널 실패, 표현식 세 위치, 안전화의 지령되지 않은 이유, 모르는 끝 상태, 원천 시각·모르는 멤버, 정적 거부와 새 실패 상세를 손으로 적었다. 무장 검사의 상세는 앞 행의 손 `arming_checks()`와 같은 값이다. 능력별 수준은 declared/self_simulated 둘이다.
- 수용 11: 다시 낸 기록 두 개는 각각 3줄이고, 승인된 s2 기준에서 거부 단계의 preflight만 static_check로 바꾼 바이트다. 머리의 판 1, 입력과 해시·팩·단위·진단·종료는 그대로다. 시뮬레이션의 무장 해당 없음은 arming/bench가 없는 것으로 표현한다(record 20절).
- 수용 12: 42개 변형과 같은 자리의 손 Rust 사건, 다시 낸 두 기록의 사건·결과·종료 코드를 추가했다. 종류·자리·원천을 견주고 전송 크레이트에서 필드 순서와 몸 값을 견준다. 결과의 exit_code는 손 종료 코드 Errored(2)와 같다. **통째 fold는 미검증**: 현재 `fold.rs`의 StaticCheck 분기가 단계 오류를 내므로, 추측 금지 11대로 그 임시 오류를 기대값으로 박지 않았다. N4r에서 사건을 접어 손 결과와 비교해야 한다.
- 수용 13~16: README의 runs 소절만 채웠다. 얼린 R8 기준 다섯과 새 대조 파일, N4w/N4r/N6/N2의 채택을 적었다. 새 자체 시험 여섯은 순수 값·일반 JSON 비교이며 프로세스·포트·PC 저장소를 쓰지 않는다. 이전 기준 바이트·기존 시험 기대·의존성·lock·보호 경로는 그대로이고 새 단계 표지는 없다.

### 파일과 공개 fixture

| 파일 | 줄 수 | 원천 |
|---|---|---|
| runs/variants.lines | 43(판 포함) | record 20절, wire 26절, C1b의 arming_checks 손 기준 |
| runs/s3_limit_static.run.jsonl | 3 | s2/runs/a_limit_static.run.jsonl, R8 |
| runs/s3_demo_fan_limit.run.jsonl | 3 | s2/demo/runs/demo_fan_limit.run.jsonl, R8 |

`hbs_record::fixtures`: `TEXT_VARIANTS_C`, `TEXT_RUN_S3_LIMIT_STATIC`, `TEXT_RUN_S3_DEMO_FAN_LIMIT`, `line_variants_c()`, `events_s3_limit_static()`, `events_s3_demo_fan_limit()`, `result_s3_limit_static()`, `result_s3_demo_fan_limit()`, `exit_s3_limit_static()`, `exit_s3_demo_fan_limit()`.

변형은 apply_patch로 직접 썼다. 다시 낸 두 파일은 target 안의 ASCII PowerShell 도우미 `copy-r2-records.ps1`가 기존 손 파일을 UTF-8로 읽고 정확히 한 단계 값만 바꿔 BOM 없이 썼다. 새 다이제스트를 계산하지 않았고 기존 손 값을 인용했다. Rust 사건도 문서와 기존 손 fixture의 값을 조합해 썼으며 코덱·엔진·fold의 출력을 기대값으로 옮기지 않았다.

### 시험과 잡는 변이

| 시험 | 실패시키는 변이 |
|---|---|
| record: the_three_files_have_plain_bytes_and_each_line_matches_its_typed_kind_place_and_source | 판·줄·번호·종류·원천 변경, BOM/CRLF/탭/빈 줄/뒤 공백 유입 |
| record: reissued_records_change_only_the_refusal_stage_and_keep_hand_results | 재발행 때 해시/진단/머리까지 변경, 거부 단계·결과 종료 코드 오기 |
| record: the_hand_headers_distinguish_unknown_identity_job_failures_and_real_verification_levels | 없는/읽지 못한/키 누락/중복 신원 합침, Job의 false와 오류 합침, 수준 부풀림 |
| wire: each_new_record_body_has_the_ordered_members_and_the_independent_typed_facts | 멤버 순서·종류·값·시각·reason/data 손실, 값 Int/Text 혼동 |
| wire: all_stage_three_spellings_have_a_hand_row_and_unknown_data_is_not_normalized | 새 동작/이유/상세 철자 누락, raw 공백·순서·같은 path 중복 정규화 |
| wire: reissued_headers_match_the_typed_inputs_without_running_a_fold_or_codec | 손 입력·다이제스트·역할·새 머리 정보와 바이트의 불일치 |

### 선택, 남긴 것과 리드 요청

- R6: s1 sim_lost와 s2 a_sim_lost는 EOF 사례이므로 reply_lost가 맞다. 이 둘은 다시 내지 않았고 received_message_lost는 새 변형 40에만 고정했다. R8 얼린 파일 다섯은 README에 경로와 줄을 적었다.
- 신원은 일치/불일치/미선언/보고 없음/읽지 못한 원문/키 누락/중복·빈 값의 차이를 모두 보존한다. unit·장비 이름에서 신원을 추론하지 않았다. 벤치 머리는 독립 변형일 뿐 실제 벤치 실행의 검증 근거가 아니다.
- 읽는 크레이트는 앞 행이 정한 직접 바이트 소비자와 명시된 Rust fixture 소비자 뜻을 따른다. 모르는 검증 수준을 더 높은 수준처럼 꾸민 줄은 없다. 코덱 왕복 N4w, 통째 접기·저장 N4r, 새 기록 생산 N2/N6은 아직 남았다.
- 새 세 파일의 JSON 키 가운데 현재 두 wire 정책 목록에 없는 것: action, arming, bench, breakaway, capability, connection, deadline, devices, digest, dimension, factor, fields, fingerprint, in_job, jobs, key, kill_on_close, pack, packs, permit, phase, rehearsal, reported, symbol, units, unknown_fields, verification. 기존 s2 머리에서 온 키도 포함한 차집합이다. 주도 세션이 용도를 구별해 정책을 갱신한다.
- 의존성과 lock 변경, 가져온 코드·라이선스, 새 설정: 없음. 설계 변경 요청: 없음.

### 핵심 gate

첫 실행은 시험의 panic 설명 `refusal`이 전송 필드 스캔에 걸려 실패했다. 해당 설명을 일반 문장으로 고쳤다. 두 번째 실행 중 판정 24절 1을 다시 대조해 기대 신원이 있는 보고 없음·읽지 못함·키 누락·중복을 모두 Mismatched로 바로잡고, Unverifiable은 기대 신원은 있지만 질의가 없는 여덟째 장비로 분리했다. 독립 상태 표를 시험에 더해 이 잘못을 잡는다. 수정된 트리로 다시 실행한 최종 요약 원문은 아래다.

```text
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_wire

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_workspace

running 5 tests
test crates\hbs_workspace\src\completion.rs - completion::CompletionRequest (line 31) - compile fail ... ok
test crates\hbs_workspace\src\ids.rs - ids::CreateRequest (line 51) - compile fail ... ok
test crates\hbs_workspace\src\ids.rs - ids::OpenRequest (line 31) - compile fail ... ok
test crates\hbs_workspace\src\navigator.rs - navigator::ViewTag (line 16) - compile fail ... ok
test crates\hbs_workspace\src\ids.rs - ids::DocumentId (line 9) - compile fail ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.33s

   Doc-tests hbstudio

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## S3-C3a b: 통신 표면·설정 표·메모리 쌍

### 변경과 수용 근거

- 수용 1~4·5: `hbs_transport`의 `Channel`, `open`, `ChannelSettings`, `TransportError/Kind`, `ControlLines`, 순수 `validate_open`과 `SerialSettings::to_dcb`를 추가했다. 주소는 bench의 값으로 받는다. 유효한 플랫폼 열기와 내부 IO 여섯 자리는 단계 오류로 끝나며 단위·통합 시험이 각각 확인한다. 어떤 입력도 실제 포트·장치·네트워크를 열지 않는다. 공개 듣기·DLL 적재·환경 변수·설정 파일·대체 길이 없다.
- 수용 6: 실제 메모리 쌍은 방향별 64 KiB 큐이며 기한 있는 Condvar 대기와 닫힘 알림을 가진다. 이진 바이트·양방향 순서, 종결자 뒤 바이트 보존, 수신 비우기, 닫힘 뒤 남은 바이트와 EOF, 이미 지난 기한, 상한, 부분 읽기의 진행량을 시험한다. Timeout/Closed/열린 빈 available 읽기(0)를 합치지 않는다.
- 수용 7: 명시적인 속도 14개, 데이터 비트 5~8, 패리티 다섯, 정지 비트 셋의 허용 조합, 흐름 셋과 DTR/RTS 두 수준의 모든 표 값을 순수 시험으로 고정했다. 잘못된 속도·비트·조합·전송 종류는 플랫폼 경계 전에 이름 있는 오류다.
- 수용 8: 새 `hbs_transport.md`가 읽기 세 종류와 절대 기한, 부분 진행, 오류 구분, DCB 표, 메모리 규칙, 기능별 Win32 근거, F-8의 고친 문장, ADR D의 잠정, N5a 사례와 단계 경계, 실장비 미검증을 적는다. 읽기 도우미가 기한을 늘리거나 실패를 재시도하거나 OS 근거를 버리면 실패하는 독립 가짜 채널 시험을 추가했다.

### 이름과 설계 결정

- 계획 가칭 `Channel`, `TransportError`, `open`, `memory::pair`, `SerialSettings`를 유지했다. 전송 설정은 `ChannelSettings`, 핸들 없이 시험할 DCB 투영은 `DcbSettings`, 제어선은 `ControlLines`다. `TransportError` 안의 `TransportErrorKind`가 갈래이며 OS 코드·글과 작업 이름·부분 진행량을 보존한다.
- 한 부름/방향별 큐의 한도 `MAX_TRANSFER_BYTES=65_536`은 호출자가 큰 입력을 명시적으로 나누게 하여 메모리 누적을 막는다. read_until은 호출자 버퍼 안에서 종결자까지 읽고 뒤 바이트를 소비하지 않는다. 메모리 write_all은 전체를 넣을 공간 뒤 한 번에 넣으며, OS 부분 쓰기를 이 원자성으로 오해하면 안 된다.
- 시리얼은 암묵적인 기본값을 만들지 않는다. Win32 DCB가 나열한 속도만 받는다. `FlowControl::Cts`는 송신 CTS 감시이고 자동 RTS handshake가 아니다. DTR/RTS는 모두 필수 bool이며 요청 수준을 자동 흐름 제어로 덮어쓰지 않는다. None/Cts/XonXoff 셋만 이 표에 있고 자동 RTS/DTR·toggle은 없다. 비트/정지 조합은 공개 DCB 제약이다. XON/XOFF는 0x11/0x13과 문턱 128, N5a의 큐 요청은 64 KiB다.
- 새 주소 해석기를 만들지 않았다. 공개 enum의 직접 구성도 검사하며 unspecified·제한 broadcast·multicast·포트/COM 범위를 열기 전에 거부한다(판정 24.11). **이름 붙은 한계:** 넷마스크 없는 주소 값만으로 subnet directed broadcast를 구별할 수 없다. 네트워크 설정 조회나 추정은 추가하지 않았다. 이 범위를 주도 세션이 판정 24.11과 대조해야 한다. 주소 별칭·COM 변경 잠금의 기존 한계는 machine_store 10절을 가리킨다.
- 터널의 드라이버 쪽 다리는 `hbs_driver_std`를 선택했다(판정 24.10). wire와 transport를 모두 링크하는 실행 파일이므로 전송 키·통신의 경계를 유지한다. adapter는 장치의 터널 훅으로 넘기며 transport를 링크하지 않는다. 훅 계약 C3a c, 실행 N5b/N5c는 뒤에 온다.

### 시험과 변이

자체 시험 9개(플랫폼 단위 1, 통합 8):

| 시험 | 잡는 변이 |
|---|---|
| each_unopened_platform_operation_is_a_stage_boundary | 플랫폼 IO 중 하나가 성공하거나 제어선 false를 지어냄 |
| valid_tcp_and_com_opens_are_explicit_stage_errors_without_opening_anything | 한 전송의 열기가 단계 전에 성공 |
| each_setting_maps_to_the_documented_dcb_values_without_opening_a_port | DCB 숫자/비트 교환, 요청 안 한 선 올림, 바이트 버리기 |
| bad_settings_and_connection_targets_are_refused_before_the_stage_boundary | 잘못된 설정·특수 IP·직접 구성 범위 오류가 열기까지 감 |
| bytes_keep_order_in_both_directions_and_the_terminator_does_not_eat_the_next_reply | 자기 바이트 반향, NUL 손실, 종결자 뒤 초과 소비 |
| deadline_empty_and_closed_are_distinct_and_partial_reads_keep_their_prefix | 지난 기한이 소비, 빈 큐를 EOF로 오인, 부분 진행 손실 |
| purge_and_drop_do_not_discard_bytes_already_sent_to_the_other_end | 반대쪽 큐를 비움, drop이 닫힘을 알리지 않음 |
| capacity_deadlines_and_delimiter_limits_leave_visible_progress | 초과/만료 쓰기가 큐를 늘림, 종결자 실패 때 접두 손실 |
| read_helpers_keep_the_original_deadline_failure_and_consumed_prefix_without_retry | 조각마다 기한 연장, 실패 재시도, 오류 종류·OS 근거 덮어씀 |

시간 길이를 단언하거나 sleep하지 않았다. 이미 지난 Instant로 기한 거부를 시험했다. 이 계약의 자동 시험은 Condvar 대기의 OS 스케줄링/지터나 실제 COM 동작의 증명이 아니다. N5a의 사건 기반 루프백·부분 IO 시험과 소유자의 시리얼 확인이 남는다.

### 단계 표지와 남긴 것

`platform::open`의 내부 `SystemChannel::open`, 같은 타입의 write_all/read/read_available/purge/close/control_lines 일곱 자리는 N5a가 채운다. 공개 read_exact/read_until은 메모리와 임의 Channel 구현을 쓰는 본문이다. 유효한 플랫폼 채널을 외부에서 만드는 길은 없다. 본문 밖의 다른 크레이트와 앞 단계 기대를 바꾸지 않았다.

Win32 설정 표의 출처는 문서에 직접 연결한 Microsoft DCB, COMMTIMEOUTS, GetCommModemStatus 문서다. 소스 코드를 가져오지 않았다. Win32 기능 표는 S3-C0 보고 셋째 행과 현재 매니페스트를 대조했다. 의존성·lock·보호 경로 변경은 없다. 시리얼 열기/제어선 읽기는 실장비 미검증이며 DLL 적재는 3단계에 없다.

### 단독 빌드

`tools/cargo.ps1 check -p hbs_transport --locked`:

```text
    Checking hbs_transport v0.1.0 (D:\hbstudio-wt\g1\crates\hbs_transport)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.79s
```

### 핵심 gate

```text
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_wire

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_workspace

running 5 tests
test crates\hbs_workspace\src\ids.rs - ids::CreateRequest (line 51) - compile fail ... ok
test crates\hbs_workspace\src\ids.rs - ids::DocumentId (line 9) - compile fail ... ok
test crates\hbs_workspace\src\ids.rs - ids::OpenRequest (line 31) - compile fail ... ok
test crates\hbs_workspace\src\completion.rs - completion::CompletionRequest (line 31) - compile fail ... ok
test crates\hbs_workspace\src\navigator.rs - navigator::ViewTag (line 16) - compile fail ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.29s

   Doc-tests hbstudio

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## S3-C3a c: 제품 어댑터 런타임 계약

### 변경과 수용 근거

- 수용 1~4·9: Device/DeviceControl, AdapterLimits/Identity/Exit/Error, Stamp, SavedPlans/SafeScope, serve와 독립 watch_eof 표면을 썼다. 다섯 단계 경계가 콜백·IO·Future poll 전에 오류로 끝나는 시험이 있다. 실행 본문과 표지 제거는 N5b다. 실제 장치·네트워크를 여는 길이 없다.
- 수용 10: Method::ALL 18개를 독립 손 표와 견주어 받는 칸·처리 우선순위를 고정했다. 새 메서드가 빠지거나 순서가 달라지면 실패한다. 상수와 wire 오류 여섯 철자·어댑터 종료 코드도 손 표로 확인한다. 실제 RPC 봉투 열한 개의 손 파일로 요청의 손실 허용 오분류와 가짜 safe 알림의 긴급 승격을 막는다.
- 수용 11: hbs-adapter-rig는 stdout 없음, 정확한 단계 stderr 한 줄, 종료 2다. hbs_testkit의 감독기와 run_bounded 아래에서 종료 사건으로 확인했다. GUI/실제 AI/장치/포트는 쓰지 않았다. 제품 설치 배치에 추가하지 않았다.
- 수용 12: hbs_adapter.md가 수신·dispatch 표, 독립 EOF와 stdout 상실의 같은 안전 계획, 미저장/빈 계획/장치 없음, 지연·유예, safe_only, 취소·watchdog·건강, credit/mark, 원문·출처·시각, 두 기한, 터널 훅, 시험 rig, 가정 금지와 N5b 사례를 적는다. 적합성은 hbs_link이고 simhost는 옮기지 않는다.

### 표면과 읽기의 선택

- 계획의 Device는 IO 작업자의 mutable 장치와 독립 Arc<DeviceControl>로 나눴다. 취소/kick/health/터널 수신이 막힌 invoke와 같은 mutex를 기다리게 만들지 않으려는 경계다. 둘 다 드라이버 구현이며 transport 간선을 adapter에 만들지 않았다. 장치 출력은 bounded SyncSender<DriverOutput>으로 Sample/Tunnel/Log를 받는다. 손실 없는 과부하는 실패로 안전 실행에 들어가고 로그만 손실 허용이다.
- 수신은 Safe=Urgent, Log=Lossy, 나머지 16개=Normal이다. RPC에 없는 Kick 수신 칸을 짓지 않았다. 처리 차례는 Safe→Kick→Flow(cancel/credit)→Normal→Log이며 서로 다른 뜻이다. reserve는 4다. 잘못된 log 요청은 Normal, safe 알림은 Normal, 모르는 요청은 Normal/알림은 Lossy다. 방향·봉투 검사는 실제 서빙에서 별도로 한다.
- 기본 코드 한도: EOF 5,000ms, 시작 지연 100ms, 장치 16, 장치당 안전 항목 128, 구독 8, 출력 큐 16, 원문 응답 65,536바이트다. 두 기한은 initialize의 기존 선택 멤버로 선언한다. 사용자 설정이 아니며 엔진 T1/T2를 대신하지 않는다. 지연을 수용하지 못하면 계획 저장을 거부하고 host가 무장을 막는다.
- stamp만 비공개 Stamp를 만든다. QPC/QPF의 공통 원점을 정수 ns로 환산하며 실패/오버플로를 상대 Instant나 0으로 바꾸지 않는다. wire 오류 철자는 DeviceError::spelling이 기존 ErrorKind::as_str을 부른다. received 원문은 기존 자유 detail 안의 received_hex로 보존하고 새 A 멤버를 만들지 않는다.
- safe_only의 허용 목록은 brief의 safe_plan/safe/close/shutdown 그대로다. **읽기 경계 명시:** engine 17절의 “safe-only는 저장 계획과 안전 확인만”은 일반 invoke 확인 읽기의 예외 허가가 아니다. 이 모드에서는 지령 여부까지만 답하고 물리적 끝 상태가 확인 불가로 남을 수 있다. N2/N4l이 상태를 지어내지 않고 이 경계를 채택해야 한다.
- 미저장 EOF는 장치에 아무것도 보내지 않고 장치 이름·no plan과 코드 70이다. 빈 계획과 열린 장치 없음은 구분한다. 어댑터 자체 코드 0/70~74와 원인이 겹친 때의 순서를 문서에 적었다. 이 값은 hbs 실행 기록의 종료 코드가 아니다. 종료 기한은 72, 안전 항목 미지령은 71이며 원인 글을 남긴다. 스스로 기한 안 끝내는 본문과 독립 감시는 N5b다.
- rig의 N5b 인자는 --case와 --journal의 고정 시험 표다. 일지는 새 target scratch 파일이고 판 줄 hbs-adapter-journal 1이다. 상세 일지 항목은 N5b가 계약의 남긴 자리로 채우며, 현재 rig는 이 인자를 해석하거나 파일을 만들지 않는다. 시험 전용 바이트 파일은 tests/contract/data/intake.lines이며 판 포함 12줄, 직접 손으로 썼다.

### 시험과 변이

| 시험 | 잡는 변이 |
|---|---|
| every_method_has_one_receive_class_and_one_independently_ordered_dispatch_slot | 누락 Method, kick의 일반 호출 뒤 배치, credit의 손실 허용 |
| rpc_policy_keeps_requests_lossless_and_reserves_urgent_only_for_real_safe_requests | log 요청 버림, safe 알림 긴급 승격, 모르는 알림의 일반 큐 잠식, 손 파일 판·바이트 훼손 |
| constants_error_spellings_and_exit_codes_are_the_contract_values | 기한·상한·오류 철자·종료 코드 표의 변경 |
| every_runtime_stage_boundary_returns_before_io_or_a_driver_callback | 표지의 거짓 성공, IO/Future poll/드라이버 콜백을 먼저 실행 |
| the_test_rig_exits_with_the_explicit_stage_diagnostic_without_serving | rig의 성공 종료·서빙·stdout 출력·이유 누락 |

### 남은 것과 의존성

서빙, watch_eof, SavedPlans의 store/execute, stamp, rig 본문은 N5b다. 메모리 터널 다리 본문 N5c, wire C 본문 N4w, 모르는 메시지 멤버 기록 N4l/N4r, 적합성 C2b/N6c는 아직 검증되지 않았다. EOF 세 경우·실제 우선순위·credit·clock·안전 지령을 현재 표지 시험 통과로 닫지 않는다. 시리얼 제어선은 실장비 미검증이다.

기존 기준/시험 기대와 다른 크레이트는 바꾸지 않았다. 의존성·lock·매니페스트·정책 변경, 가져온 코드와 새 환경 변수: 없음. C3a d의 기술 파일 이름 목록과 보호된 API 정책 등록은 다음 행에서 보고한다.

### 단독 빌드

`tools/cargo.ps1 check -p hbs_adapter --locked`:

```text
    Checking hbs_adapter v0.1.0 (D:\hbstudio-wt\g1\crates\hbs_adapter)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.72s
```

### 핵심 gate

```text
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_wire

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_workspace

running 5 tests
test crates\hbs_workspace\src\completion.rs - completion::CompletionRequest (line 31) - compile fail ... ok
test crates\hbs_workspace\src\ids.rs - ids::CreateRequest (line 51) - compile fail ... ok
test crates\hbs_workspace\src\navigator.rs - navigator::ViewTag (line 16) - compile fail ... ok
test crates\hbs_workspace\src\ids.rs - ids::OpenRequest (line 31) - compile fail ... ok
test crates\hbs_workspace\src\ids.rs - ids::DocumentId (line 9) - compile fail ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.29s

   Doc-tests hbstudio

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## S3-C3a d: 기술 파일과 템플릿 계약

### 변경과 수용 근거

- 수용 1~4·13: bench에 순수 descriptor/template 모델과 decode_descriptor/parse_template 단계 경계를 추가했다. 모델은 파일·장치·타입 레지스트리를 열지 않는다. 두 함수의 value=None·진단 종류/심각도/층/범위를 시험으로 고정했다. 실제 복호/해석은 N5d다.
- 수용 14: descriptor_relay8()와 tree_descriptor_relay8()는 기존 s2의 958바이트를 손으로 읽는다. TreeBuilder에 모든 키와 값을 명시했고 모델의 원본 범위·지역 템플릿 범위·map·상태·채널·양쪽 안전 동작을 시험했다. 기존 relay8와 design14 바이트를 고치지 않았다.
- 수용 15: 12개 source/diag 쌍과 24파일 SHA-256 목록을 추가했다. 모든 구조/템플릿 진단 종류, TOML 중복, 타입 불일치, 판정29의 안전 동작 누락/불일치가 있다. 판·위치·범위·빠짐없는 해시·TOML 오류 분리가 core 자기 시험이다. hash는 Get-FileHash로 독립 계산했고 제품 해석기에서 기대 진단을 만들지 않았다. 처음 적은 중복 키 범위 전체는 기존 TomlError의 parser 범위 보존 계약에 맞지 않아 첫 바이트로 바로잡았다.
- 수용 16: FileKind::DriverDescriptor를 선언했으나 kind_of의 기존 .driver.toml→Other 시험은 그대로다. InputClass 세 행(DriverDescriptor, ConformanceVector, DriverTemplate)과 상수 표를 추가하고 15행의 경계 시험을 통과했다. 기존 12행의 값과 기대는 바뀌지 않았다.
- 수용 17: plan validate_descriptor/bind_vendor_call, catalog bind_vendor의 표면과 단계 반환을 추가했다. 기존 vendor 스크립트 unresolved와 일반 Registry 답은 유지했다. 구현은 N9d/N9r다.
- 수용 18: 감독기 아래 hbs-driver-std가 손 initialize 줄에 unsupported code5, NotInThisStage detail로 답하고 code2로 끝난다. EOF/알림/잘못된 첫 요청에는 stdout 성공 없음·원인 stderr·code74를 본다. 실제 장치/포트/TCP/GUI/AI 실행이 없다.
- 수용 19: hbs_driver_std.md와 bench32, plan19, catalog28, files40, fixtures README descriptors 절을 썼다. 프레이밍·체크섬·형식/위치·한도·sim·벤더·가정 금지·소비자별 사례와 단계 주인을 명시했다.
- 수용 20: F1은 선언된 bench ImageFormat과 관찰된 files ImageFormat의 일대일 관계를 양쪽 문서에 적었다. F2는 format 선언 입력의 변경을 사실대로 고쳤다. F3은 SDK10.0.22621.0 um/msports.h:101 출처를 코드와 문서에 적었다. F4는 앞의 0 없는 십진수를 bench::read::plain_number 한 벌로 모았다. COM/port의 앞 0 허용·포화 읽기는 다른 계약이라 유지했다. K2는 intersect 호출 때 가드가 정격을 갖는다는 사실로 고쳤다. 쓰이지 않던 TargetInvalid와 그 문서를 없앴고 실제 스키마 오류는 plan 키별 상태에 남는다.

### 확정한 읽기와 작은 계약 보강

- 판정29: 안전 요청은 타입/역할이 고른 verb의 send를 쓴다. 모든 안전 위치의 동작 제공을 요구한다. safe 표는 optional 일치 선언이며 target 키를 더하지 않는다. TOML 해석 뒤 UTF-8 바이트로 안전 verb send 하나와 같아야 한다. 판정28의 정규형 주소 잠금/신원 비교·기록/unit 제외는 앞 C1g 그대로다.
- 요청한 두 안전 진단은 타입을 가진 호스트 plan의 binding 층에서 낸다. 새로운 Layer::Decode를 만들지 않았다. descriptor 순수 복호→호스트 타입 검사가 하나의 복호 파이프라인이다. 누락 안전 동작이 있으면 그로 인한 safe 불일치를 중복하지 않는다.
- 계획 가칭 FramingKind::Line을 Ascii/Scpi로 구별했고 HexFrame/ModbusRtu를 유지했다. TransportSettings는 Option이며 relay8의 생략이 유효하다. template 공개 모듈의 타입 있는 ValueFormat은 Natural/Decimal/Hex/Word다. 원본 TOML 토큰 범위와 해석 후 템플릿 지역 범위를 구별해 탈출 글에서 거짓 위치를 만들지 않는다.
- bounds: 파일3종 모두 2MiB/줄65536, 내부 템플릿256개·한 템플릿4096바이트·자리64개다. 파일 예산과 내부 개수는 다른 상수다. CRC는 Modbus Organization의 공개 MODBUS over Serial Line V1.02 2.5.1.2·6.2.2(FFFF/A001/최종XOR없음/하위바이트먼저)로 이름 지었다. 공개 문서만 참고했고 외부 코드를 가져오지 않았다.
- **작은 계약 보강(판정24.5):** hbs_adapter::reject_initialize(ErrorObject, Instant)를 구현했다. driver_std에 rpc 의존이 없고 보호 매니페스트를 바꿀 수 없어 봉투/stdio를 adapter에 둔다. 초기화 실패를 한 번 답하고 flush receipt 뒤 끝내는 일반 제품 경계이며 단계 전용 fallback이 아니다. adapter 문서8절·driver 문서와 손 startup.lines를 함께 추가했다. 새 오류 종류 없이 unsupported를 사용한다. 5초 초기화 기한은 실행 파일의 코드 상수다. 기존 serve·EOF·clock의 단계 본문을 앞당기지 않았다.
- 기술 파일 드라이버의 settings/target/identify/open_effects는 기술 파일 소유다. manifest에도 있으면 key-conflict. 적재기 요약 채우기는 판정24.10대로 N9d와 같은 물결이다. plan 간선을 driver에 더하지 않고 호스트만 타입을 검사한다는 이름 붙은 한계(24.9)를 문서화했다.
- 벤더 선언은 기본 타입/twin을 바꾸지 않는 VendorSet 색인이다. 선택 팩/드라이버/type/namespace를 확인하고 충돌은 승자 없이 남긴다. 실제 호출은 벤치가 선택한 driver로 한정한다. 현재 일반 Registry의 답을 깨지 않으며 N9r/N9d가 소비한다.

### 시험과 잡는 변이

| 시험 | 잡는 변이 |
|---|---|
| descriptor_and_template_parsing_refuse_at_the_documented_boundaries | 미구현의 빈 성공, 진단 범위/층 누락 |
| relay8_hand_value_accounts_for_the_unchanged_file_and_both_safety_verbs | 누락/추가 키, transport 추정, safe로 동작 고정, 잘못된 원본/지역 범위, 채널 상태 혼합 |
| corpus_has_every_kind_with_hand_locations_and_bounded_versioned_pairs | 빠진 진단 사례, 판/범위/행열 오류, 타입 검사를 빼먹은 안전 사례 |
| descriptor_corpus_hashes_cover_every_exact_source_and_expected_diagnostic | source/diag 한쪽 누락·중복, stale hash, LF 변경 |
| structural_corpus_is_valid_toml_except_the_explicit_duplicate_case | 의도한 의미 오류를 가리는 TOML 손상, 중복 키 통과 |
| descriptor_validation_and_vendor_binding_are_explicit_stage_errors | 미검사를 정상 계획/vendor 호출로 통과 |
| vendor_admission_has_an_explicit_stage_result_and_leaves_the_registry_unchanged | 미구현 색인을 성공 처리, 기존 registry 변경 |
| initialize_is_refused_with_the_stage_marker_then_the_process_ends | id/닫힌 오류 종류/단계 detail 변경, 거짓 성공, flush 누락·hang |
| startup_eof_and_wrong_first_message_have_no_success_reply | 잘못된 첫 입력의 성공, 다음 요청 대기 |
| all_fifteen_budgets_match_the_hand_table 및 기존 경계 시험 | 새 용도 한도 누락/다른 예산, 경계 초과를 잘라 수용 |

기존 시험 변경은 input_limits의 12행→15행 표 추가와 이름, wiring_table의 폐기 오류 갈래에 대한 주석 정리뿐이다. 기존 .driver.toml Other, vendor unresolved, 주소/신원/정격/프로필/배선의 기대는 변경하지 않았다. 초기화 응답 봉투의 기대 키 순서는 RPC의 기존 정렬 순서로 바로잡았다. 프로토콜 JSON은 Rust 문자열 대신 tests/startup/data/startup.lines에 손으로 뒀다.

### 리드에게 요청, 남은 것, 의존성

- **ADR0032 O 금지 경로:** hbs_bench::descriptor 모듈과 Descriptor, Framing, FramingKind, Checksum, Channels, TransportSettings, SettingAtom, OpenEffect, IdentifyDecl, Exchange, WordMap, VerbTemplate, ReadingTemplate, SafeTemplate, HealthTemplate, StreamTemplate, VendorVerb, SimTable, SimRule, DescriptorKind, decode_descriptor. hbs_bench::template 모듈과 Template, TemplatePart, ValueFormat, TemplateContext, parse_template, MAX_TEMPLATES/MAX_PLACEHOLDERS/MAX_TEMPLATE_BYTES. fixture의 descriptor_relay8/tree_descriptor_relay8/DESCRIPTOR_CORPUS도 sim/simhost에서 쓰지 않는다. 해당 소스/시험의 검색 결과 이 경로 사용은 없다. 보호 layers 정책은 리드가 넣는다.
- 묶음 키와 겹치는 일반 낱말: kind/query/reply/send/map/state/status/channel/params/target/settings/identify/open_effects/name/type/default/range/count/first. wire-fields의 distinctive 필드를 기술 파일 키로 들이지 않았다. 정책은 변경하지 않았다.
- **설계14 후보 하나:** desk3 relay1의 baud/dtr/rts는 relay8이 settings 스키마를 선언하지 않아 UnknownKey다. relay8에 이 설정 스키마와 필요한 직렬 상수를 명시하는 후보를 보고한다. data_bits/parity/stop_bits/flow의 물리 값은 선언이 없어 정하지 않았다. 설계/s2는 불변이다. **안전 표 때문에 필요한 설계14 수정은 없다.**
- 단계 표지의 주인: bench decode_descriptor/parse_template→N5d, plan validate_descriptor/bind_vendor_call→N9d, catalog bind_vendor→N9r, driver_std initialize detail→N5c. 현재 단계의 핵심 gate PASS를 이 본문의 구현 완료/실장비 검증으로 세지 않는다.
- 매니페스트/Cargo.lock/새 의존성 변경 없음. GPL 소스·외부 코드 복사 없음. Modbus 규격 원문: https://www.modbus.org/file/secure/modbusoverserial.pdf . 실장비 시리얼/타이밍/제어선은 소유자 확인 필요다.
- 좁은 시험: c3a-d-tests-1에서 bench239개(단위 포함)·catalog242개·driver1개 통과 뒤 files의 손 범위 오류가 발견되었다. c3a-d-tests-2에서 files242개(단위 포함), plan216개(단위 포함), driver2개가 통과했다. 최종 core는 그 뒤 JSON을 데이터 파일로 옮긴 최종 트리 전체를 검사한다.


### gate 출력

```text
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_wire

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_workspace

running 5 tests
test crates\hbs_workspace\src\completion.rs - completion::CompletionRequest (line 31) - compile fail ... ok
test crates\hbs_workspace\src\ids.rs - ids::OpenRequest (line 31) - compile fail ... ok
test crates\hbs_workspace\src\ids.rs - ids::CreateRequest (line 51) - compile fail ... ok
test crates\hbs_workspace\src\navigator.rs - navigator::ViewTag (line 16) - compile fail ... ok
test crates\hbs_workspace\src\ids.rs - ids::DocumentId (line 9) - compile fail ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.35s

   Doc-tests hbstudio

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

### S3-N2 — 순수 엔진의 무장·내구성·중단·안전화

변경 요약:

- 연습 세션을 순수 상태 전이로 구현했다. 비공개 무장 권한, 장비별 신원·팩·허가·보호 확인, 계획 저장, 신선함 세대, 통전/이미지 의도 확인 뒤의 CheckedCall 발행을 분리했다.
- 접속점마다 교환 하나와 유한한 안전 사다리를 둔다. 취소·T1·종료·safe-only 재시작·계획 복원·안전 요청·T2·불명 종료를 주입 사실로 진행하고, 다른 접속점은 병렬로 끝난다. 종료가 확인되지 않은 프로세스 옆에 새 프로세스를 띄우지 않는다.
- Stop/Pause/Resume/유지, 콘솔 다섯 입력, 절전·USB·제어 상실·기록 실패를 구현했다. 정리 전체 10초 기한과 요청의 남은 기한을 함께 적용한다. released_by 의무는 성공한 해제에서만 지우고, 실패·불명에서는 안전 계획에 남긴다.
- 장비 정격 하한과 DUT 하한을 구별하고, 쓰기 span 전체를 하나의 허용 영역과 비교한다. 무장 없는 호출은 등급·검증 수준에 따라 거부한다. 이미지 완료와 안전화의 기록부 지움을 구별한다.

수용 기준별 근거(N 계획 부록 part-engine의 S3-N2):

| 번호 | 근거 |
|---|---|
| 1 | 전체 engine 시험 261개, wire 시험 202개, engine 단위 1개와 compile_fail 8개 통과. 기존 시나리오 장비 교환·판정 보존. 판정 30의 팩 읽기 추가로 바뀐 다이제스트와 기준 메타데이터만 함께 재발행 |
| 2·13 | arming의 unarmed·identity_pack·independent approvals 시험. 관찰/검증된 de_energize와 안전 계획은 무장 없이, setpoint/energize는 권한 없이 호출하지 않음. ProductUnverified 거부는 엔진의 둘째 울타리 |
| 3·6 | arming의 injected_deadlines·equal_fingerprints, durability의 invalidation, interruption의 USB·연결 상실. 같은 지문 유지, 기한과 유지 경계, 중복 해제 없음. 비공개 권한은 효과에 없음 |
| 4·5 | arming의 보호 일부 적용·조임 되읽기, 1~2초 watchdog 수용/범위 밖 거부, 건강 명시 확인, 허가 만료·묶임·실제 선택의 watchdog 예외. 되읽기 불가와 안전 검증 부재의 승인은 각각 장비별로만 적용 |
| 7 | durability 사다리의 단계별 성공/실패 cut, interruption 병렬 접속점·공통 회차·전송 여부·저장/안전 요청 기한. 손 safe-order.cases와 L4 validator |
| 8 | on과 clear_trip의 읽기 도중 같은 시각에 RemoteLocalChanged/Tripped 주입. 의도 확인 대기 중 무효화도 이전 읽기로 호출을 풀지 않음 |
| 9 | stage_two/guard의 장비 하한·DUT 하한 및 span 누락/0/넘침/영역 경계 시험. 기존 이미지 형식·구간 거부 시험 유지 |
| 10 | releases에서 simulator/rehearsal × file/test 소유 × 해제 성공/실패. 새 계획 저장 앞 통전 없음, 실패한 해제 의무 보존, 성공한 해제는 지령됨 |
| 11 | fault_positions에서 길이가 다른 네 계획의 모든 호출·시간 대기·정리·안전화 교환 경계에 제어 상실 3종을 삽입. 끝은 Interrupted, 이후 Pass 없음, 열린 채널 끝 상태 있음. 구독/장벽은 interruption에서 응답·기한 각각 검사 |
| 12 | 같은 모든 경계에 RecordFailed 삽입: 이후 Record/Capture 없음, 안전 요청과 종료는 유지. durability/images의 의도 쓰기 실패는 통전/이미지 호출을 막음 |
| 14·15 | 기존 start 인자 거부 시험 유지. engine 소스·시험의 단계 표지 제거. CLI 대응 오류 갈래 제거 |

설계 결정과 이유:

- 저장 대기 중에는 private Cleared를 보유하고 serial과 CheckedCall은 실제 발행 때만 만든다. 가드 세대·권한을 그때 다시 확인하여 기다리는 동안 바뀐 안전 사실을 사용하지 않는다.
- 계획 저장의 revision과 의도 기록의 serial을 별개로 맞춘다. 실패/기한/연결 상실은 실제 교환 결과로 기록하고 늦은 응답은 거부한다. 성공으로 기록되지 않은 저장을 다음 요청의 근거로 쓰지 않는다.
- 16.12의 안전 순서 이력은 첫 energize의 역순이다. destructive/unguarded의 의도 기록은 통전 가능성을 보수적으로 남기되 이 순서 정의를 바꾸지 않는다.
- 상태 쌍과 released_by의 해제는 실제 성공까지 의무를 보유한다. file 소유 자원을 test 끝에서 내려놓지 않는다. USB 재포착 후에는 예전 경로를 쓸 수 없음으로 두어 그 주소에 재시작하지 않는다.
- 시계의 공통 카운터는 호스트 사실만 믿는다. 응답 구간은 실제 발행 시각부터 비교하므로 중간 Wake가 응답 시작을 덮지 않는다. 샘플 수행보다 정리의 절대 기한 확인이 먼저다.

작은 계약 변경과 판정 적용(24.5):

- 판정 30: std supply@1 protection_state(voltage/current)·watchdog_state(state/period), 해당 confirmed_by 추가. WATCHDOG_PERIOD=2초, 수용 [1초,2초], kick=250ms. 선언된 읽기만 사용하고 부재 승인은 확인하지 않음으로 기록. 팩/레지스트리/의존 기록 다이제스트는 독립 SHA256 계산으로 재발행했다. 코덱 출력을 손 기준으로 만들지 않았다.
- 판정 31: 같은 접속점의 A/B/A 역할 순서를 계획 생성 전에 거부한다. 다른 접속점의 교차는 허용한다. CLI 시뮬레이터도 실제 장비 묶임으로 실행 전에 검사한다. fixtures/s3/adapter/safe-order.cases 3사례와 L4 시험.
- 판정 32: 한 접속점의 안전화 회차는 첫 safe 또는 EOF에서 시작하고, 잇따른 safe와 둘째 사다리 요청은 공통 시작을 쓴다. 일반 장비 요청/close는 회차를 닫고 kick/cancel/credit은 닫지 않는다. wire/adapter/sim/driver 문서와 safety-round.cases의 손 기준을 함께 추가했다. 엔진 Safe 효과의 deadline_ms는 기존 wire 기한에 전달할 남은 지연·유예·T1/T2의 합이다.
- guard의 below_rating_min과 span_unavailable(Missing/Zero/Overflow), 원래 주소·정격 값 보존. record/wire 문서와 guard-refusals.lines를 함께 추가했다. 정리 전체 기한 실패는 NodePhase::Teardown과 variants.lines의 독립 n42로 기록한다. RunEnd::Interrupted와 simulator 취소 효과도 실제 중단을 Completed로 표시하지 않도록 문서에 명시했다.

계약과 다른 점, 남은 것:

- 제품 연결·무장 스위치는 아직 없다. 연습 세션만 시험 fixture가 만든다. 실제 프로세스 안전 관문·어댑터 회차 구현과 기존 손 safety-round.cases 소비는 각각 N4l/F1/N5b/N5c/GATE의 몫이다. 순수 핵 시험 통과를 관문 전체나 실장비 안전 확인으로 세지 않는다.
- 이름 붙은 한계: 같은 접속점의 장비 교차 순서 거부(판정 31, 4단계 연결 전체 안전 요청 검토); 실장비 watchdog/OVP/OCP/Windows 지터 미검증; USB 실제 알림 생산자 없음. 실제 장비·콘솔/절전 계기·화면은 소유자 확인 필요다.
- 기록 쓰기 실패 후 호스트 종료 4, 프로세스 시작 전 팩 거부, journal 실제 영속 저장·오류 전달은 뒤 호스트/저장 구현 몫이다. 엔진은 IO를 하지 않는다.

의존성과 lock 변경: 없음. 보호 경로 변경 없음. 외부 코드 반입 없음.

리드에게 요청: 설계 3장 supply@1 그룹 표에 protection의 `protection_state(voltage,current)`, watchdog의 `watchdog_state(state,period)`와 각 set_ovp/set_ocp/arm의 확인 읽기를 반영해 달라(판정 30.3). 판정 31의 순서 한계와 판정 30의 실장비 시간 한계를 단계 끝 목록에 유지해 달라. 설계 14장 relay8 고침 후보는 없다(판정 29).

새 시험마다 잡는 변이(소스의 독립 사례 설명):

| 시험 | 잡는 변이 |
|---|---|
| rejected_protection_readback_is_tightened_and_confirmed_before_refusal | A4: catches granting authority after a partial write and inventing an unsafe previous value for rollback. The prior 30 V is looser than the 16 V guard, so undo tightens to 16 V. |
| unavailable_readback_needs_its_own_approval_and_is_recorded_as_unchecked | A5: catches treating explicit inability approval as a measured readback, or requiring a query the device explicitly cannot perform. |
| safety_during_arming_cancels_the_pending_call_before_sending_safe | A2/L1: catches a safe command overlapping a protection write whose result is still pending, including when its engine-injected timeout fired before a host reply. |
| injected_deadlines_kick_and_expire_without_implicit_keep | F1/P3: catches kicking before 250 ms, extending arming implicitly on Wake, reviving an expired token through KeepArmed, or emitting more than one revocation for the same token. |
| declared_protection_and_watchdog_are_checked_before_arming | A1/A5, decision 30: catches arming before declared protection and watchdog readbacks, accepting a too-long watchdog, and replacing the requested period with the kick period. |
| identity_pack_and_permit_failures_cannot_start_protection_calls | A2/A3/A10: catches an absent expected identity, product-name trust, and a permit that overrides changed bytes or expiry. Every rejection precedes device calls. |
| a_wrong_plan_revision_is_rejected_without_storing_anything | A7: catches an ack of an obsolete/future plan authorizing arming, and mutation on refusal. |
| malformed_session_routes_and_unknown_safety_budgets_cannot_arm | A1/L6: catches accepting malformed routing or replacing missing/overflowing budgets by zero. |
| equal_fingerprints_keep_authority_and_pause_keep_cannot_revive_expiry | T1/T2: catches revocation on an equal fingerprint, a doubled revocation, or keep reviving an expired pause. Profile limits cannot silently extend the engine ceilings. |
| unreadable_protection_and_unverified_safety_need_independent_approvals | A6: approvals are per device and per absence. Neither approval substitutes for the other. |
| unattended_permit_watchdog_exception_depends_on_the_actual_selected_effects | A9: only a selected energize role requires the permit's explicit without-watchdog flag. |
| a_declared_health_query_requires_an_explicit_healthy_success | A3: a health query ending does not itself prove health, and cannot become safe confirmation. |
| eight_watchdog_devices_fit_and_the_ninth_is_refused_without_dropping_one | L6/A1: local endpoint/channel names may repeat on distinct device handles. Every declared watchdog must fit the connection's eight slots; the ninth is refused before any write. |
| an_unarmed_session_refuses_setpoint_and_energize_before_precondition_reads | A2: ordinary calls cannot impersonate arming. A declared safety command remains callable without authority only at the required verification level; observations remain readable. |
| first_stop_waits_for_the_call_and_second_stop_cancels_and_skips_cleanup | C1: catches teardown before the current reply, executing the remaining body after Stop, and running teardown after an explicit second Stop. |
| pause_is_a_command_boundary_and_resume_releases_the_next_node | P1: catches pausing before a pending command ends and letting the next node run while paused. |
| an_open_window_is_inconclusive_when_the_run_pauses | P2: catches turning an interrupted observation window into a pass from later samples. |
| safe_order_rejects_only_interleaving_on_the_same_connection | L4 / decision 31: catches silently regrouping A/B/A or rejecting independent connections. |
| hand_safe_order_reference_agrees_with_the_public_validator | L4: the hand reference is independently parsed; the validator never generates its cases. |
| console_inputs_select_the_declared_cleanup_or_emergency_path | C3: interrupt/break use first-Stop cleanup; close/logoff/shutdown use emergency cancellation. |
| a_teardown_observation_window_cannot_extend_its_absolute_deadline | T4: repeated successful samples cannot keep teardown alive, and its last call gets only the remaining absolute budget. Catches serving due samples before checking teardown expiry. |
| journal_success_is_required_and_the_wrong_serial_cannot_change_state | J1: catches sending energize before durability, or accepting another journal serial. |
| on_and_clear_trip_reread_after_same_time_device_invalidations | F1: an invalidation ordered after sending a read defeats it even at the same nanosecond. |
| failed_intention_starts_safety_and_record_failure_suppresses_only_recording | J1/J3: catches energizing on a failed intention and dropping safety when recording fails. |
| unknown_adapter_termination_never_restarts_and_closes_channels_as_unknown | L2: catches opening a second process when the first adapter's end is unknown. |
| cancellation_restart_and_second_attempt_have_one_bounded_path | L1/L2: catches skipping a deadline, restarting twice, or invoking a confirmation on a safe-only process. Every failure cut is driven by the supplied engine clock. |
| invalidation_during_journal_wait_cannot_release_the_checked_call | F2: catches using a fresh-read result after a trip while its journal acknowledgment waits. |
| control_and_record_failures_at_every_generated_exchange_finish_safety | C1/J3: catches loss at a later body/cleanup/end boundary being ignored, or recording after failure. |
| image_completion_alone_clears_image_intent_and_failed_intent_blocks_load | J1/J2: catches image writes before both durable intentions, deleting interrupted image state during power settlement, or treating an image-intent failure as authorization. |
| failed_storage_is_recorded_and_late_ack_cannot_restart_the_connection_queue | I6/L1: catches losing the store result or accepting a late ACK that sends a second store. |
| a_lost_safe_exchange_preserves_written_status_time_and_cause | L1: catches an unanswered safe request vanishing into an end-state without its exchange. |
| stream_reply_interval_can_begin_before_an_intervening_wake | O3/B11: a timer event inside a stream exchange must not move that exchange's start. |
| one_unresponsive_connection_does_not_block_another_connections_confirmation | L3: a silent first lane cannot hold back a second lane's safe result or confirmation. |
| only_a_verified_common_counter_can_narrow_event_evidence | O2: catches trusting a peer's clock label without the host's common-counter fact. |
| loss_during_subscription_and_barrier_keeps_one_exchange_and_records_its_result | C1/L2: catches dropping subscription/barrier results or overlapping safety on their lane. |
| consecutive_devices_share_the_round_origin_before_any_confirmation_read | L4 / decision 32: catches resetting the second device's delay and reading between safes. |
| a_connection_loss_preserves_written_and_not_written_stream_outcomes | C1/L2: catches substituting not_sent for a lost written stream exchange or dropping it. |
| usb_reattachment_names_unknown_channels_and_never_sends_to_the_old_route | C3: catches reusing a replaced USB route or retaining a known-safe channel verdict. |
| a_confirmed_end_waits_for_the_journal_settlement_and_failure_keeps_the_intention | J2: catches clearing an energize intention on a safe command before its best confirmation. |
| declared_release_is_stored_before_on_and_kept_until_a_successful_release | L4/L5/J2: catches removing a release before it completes, skipping its changed plan, releasing a file-owned resource at test exit, or reporting a command as confirmed. |
| a_failed_new_release_plan_never_releases_the_energize_call | L5: catches using the old empty plan after failure to store the new released_by target. |
| instrument_minimum_refuses_but_dut_minimum_is_only_noted | F2: catches treating the instrument's minimum as an allowed DUT-minimum warning. |
| address_writes_require_a_known_whole_span_inside_one_region | F3: catches checking the first address alone, treating absent width as one byte, and saturating overflow. Adjacent regions cannot be joined into a larger permitted write. |
| every_teardown_has_one_absolute_deadline_and_end_safing_still_runs | T4: catches refreshing cleanup time after each successful command, and applying one shared deadline to distinct test/file scopes. The simulator uses the same absolute cap. |

하류 기준 맞춤(판정 24.13): 첫 핵심 gate는 plan 자동 완성 시험 5개에서 멈췄다. 새 protection_state가 ecu_a.main의 needs=protection에 포함되므로 completion_cases의 두 손 기준과 조건 후보 기대를 갱신했다. completion_table의 두 선언 대조는 모든 level을 기대하던 가정을 버리고 역할의 그룹을 적용했다. watchdog_state는 needs에 없으므로 후보에서 제외한다. hbs_plan.md 8절도 다섯 level로 맞췄다. 수정 후 plan 시험 212개 통과. 제품 자동 완성 구현은 바꾸지 않았다.

둘째 핵심 gate는 sim premises_s2의 읽기 목록 하나에서 멈췄다. 새 읽기 둘을 선언 목록에 추가했다. 새 시험 protection_and_watchdog_readbacks_follow_their_own_accepted_state는 출력 setpoint로 보호 상태를 대신하는 변이, watchdog 상태/주기 누락, 되읽기를 측정으로 격상하는 변이를 잡는다. 초기 30V/5A·disarmed/0s와 설정 뒤 16V/3A·armed/2s를 별도 출력 설정 12V/2A와 비교한다. sim 시험 213개와 compile_fail 3개 통과. 일반 쌍둥이 실행 코드는 바꾸지 않고 타입의 선언된 상태·읽기 표를 사용한다.

추가 wire 시험 stage_three_guard_refusals_match_the_independent_hand_bytes는 정격 경계·원래 주소·span 실패 원인이 바뀌거나 합쳐지는 변이를 손 JSON 줄과 대조해 잡는다.

N2 gate 출력 (target/s3-x/n2-gate-3.log):

```text
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_wire

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_workspace

running 5 tests
test crates\hbs_workspace\src\ids.rs - ids::OpenRequest (line 31) - compile fail ... ok
test crates\hbs_workspace\src\ids.rs - ids::DocumentId (line 9) - compile fail ... ok
test crates\hbs_workspace\src\navigator.rs - navigator::ViewTag (line 16) - compile fail ... ok
test crates\hbs_workspace\src\ids.rs - ids::CreateRequest (line 51) - compile fail ... ok
test crates\hbs_workspace\src\completion.rs - completion::CompletionRequest (line 31) - compile fail ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.35s

   Doc-tests hbstudio

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

### S3-N3 — 신뢰·허가·소유와 의도의 PC 저장 본문

- `hbs_machine_store`의 모든 단계 본문을 채우고 해당 오류 갈래·표지 시험을 없앴다. 신뢰 읽기 전용 표면과 호스트 쓰기 표면을 유지한다.
- 다섯 저장 파일은 엄격한 판 1 JSON이며 공통 입력 한도와 공통 원자 저장을 쓴다. 파일별 짧은 배타 쓰기 차례를 잡은 뒤 현재 기록을 다시 읽어 고친다. 충돌 때 재시도하지 않는다.
- 장비 소유는 정규형 주소 키와 정확한 프로세스 생성 표식으로 기록한다. 모든 소유 프로세스가 Gone인 관찰만 소유 교체를 허용하고, 엔진만 끝났거나 관찰이 없으면 해제하지 않는다. 의도는 Drop에 기대지 않고 저장 성공 때 영속화하며 통전과 이미지 변경을 독립적으로 지운다.

#### 수용 기준별 근거

| 기준 | 근거 |
|---|---|
| 1 | 전체 파일 목록의 pack digest를 만든 뒤 드라이버 바이트 하나의 변경을 Changed로 확인했다. 판·자리별 NotEnabled, 같은 digest의 Enabled와 정확한 키만 disable하는 동작을 함께 확인했다. |
| 2 | 별도 testkit 자식 프로세스가 같은 저장 뿌리에서 첫 소유자의 세션·엔진·어댑터 값이 든 Busy를 받는다. 주입한 생존 값의 모든 조합, PID 재사용, 누락·미지·중복·모순 관찰 및 옛 소유자의 release 거부를 시험했다. |
| 3 | 의도 두 종류를 저장한 자식이 종료 처리 없이 exit 17로 끝나도 재개방의 survivors와 device_locks가 그대로다. 전체 Job 종료와 실제 호스트 연결은 F1/GATE의 후속 몫이다. |
| 4 | 저장은 OS 생존 관찰/프로세스 종료/장비 IO를 하지 않는 계약 경계를 지켰다. 실제 end_recorded 고아 종료와 점유 포트 해제는 OD-88의 호스트·F1·GATE 연결에서 닫는다. N3에서 검증했다고 세지 않는다. |
| 5 | 다섯 종류 모두 미지 판의 정확한 원문 값과 발췌를 보존한다. 반복/미지 JSON 멤버와 갈래, 중복 의미 키, 필수 null 멤버 누락, 잘못된 이름·판·digest·주소·인터프리터 경로, 크기/줄 한도·잘못된 UTF-8를 거부하고 옛 파일 바이트를 유지한다. Windows가 교체를 거부하면 공통 SaveFailure의 Replace 걸음과 원인이 남는다. |
| 6 | 기존 product_root 손 시험과 구현을 유지했다. AppFolders.local 아래 station 규칙 한 곳이며 시험 뿌리는 target 아래 값이다. reader/open_writer의 읽기는 없는 뿌리를 만들지 않는다. 실제 제품 호출부의 채택 훑기는 N6/GW2 때 이어진다. |
| 7 | 다섯 독립 손 JSON을 읽고 공개 쓰기 결과도 손 JSON 값과 대조한다. 적합성은 saved와 digest에 따른 effective를 구분한다. 허가의 모든 신원 갈래·반복 필드·원문·만료·묶음·워치독 승인 값은 속성 왕복한다. |
| 8 | hbs_machine_store의 단계 오류 갈래와 반환을 없앴다. 읽기 타입의 쓰기/참조 변환 거부 문서 시험 2개를 유지했다. |

#### 설계 결정과 작은 계약 변경

- 배타 쓰기의 이름은 `<파일 이름>.write-lock`이다. 빈 파일을 그대로 두고 File::try_lock의 수명으로 read/modify/공통 replace를 보호한다. 파일을 교체하거나 삭제하지 않아 다른 프로세스가 다른 파일 신원을 잠그지 않는다. 장비 잠금의 수명과 별개이며 OS 프로세스 생존을 추측하지 않는다.
- open_writer는 기존 다섯 파일을 검사하고, 개별 쓰기는 배타 차례 안에서 해당 파일을 다시 읽는다. 호출자가 준 항목도 같은 코덱으로 검증한 뒤 prepare_save/save_file을 부른다. 미지 판/손상 파일을 자동으로 옮기거나 다시 만들지 않는다.
- 해당 종류의 의도가 없을 때의 지움은 성공이다. 통전 전에 멈춘 채널의 안전화도 기록할 수 있고 다른 종류의 의도는 지우지 않는다. 해당 의도가 있으면 정확한 소유자를 요구한다. 계약이 남긴 이 읽기를 hbs_machine_store.md 8절에 적었다.
- 작은 계약 변경 1: `hbs_files::excerpt_at(bytes, offset)`을 공개했다. 기존 excerpt가 같은 본문을 부르며, machine_store가 hbs_text 의존성을 새로 요구하지 않고 JSON 오류의 발췌를 만든다. 문서 14·16절과 손으로 센 CRLF/한글/잘못된 UTF-8/끝 자리 시험을 함께 더했다.
- 작은 계약 변경 2(판정 24.5): 저장 초안의 `kind`, `evidence`가 전송 전용 키와 충돌하여 첫 핵심 gate의 scans가 실패했다. 정책을 고치지 않고 저장 전용 `identity_variant`, `conformance_level`로 코덱·문서 9절·손 기준을 함께 정정했다. 저장 성공 경로가 없던 단계 골격의 첫 구현이므로 호환 분기를 만들지 않고 판 1을 유지했다.
- 독립 손 기준 다섯 파일은 fixtures/s3/store에 있으며 코덱으로 생성하지 않았다. 새 외부 코드/크레이트/설정/환경 변수/lock 변경은 없다. 보호 경로 변경도 없다.

#### 새 시험과 잡는 변이

| 시험 | 잡는 변이 |
|---|---|
| fixture_writers_store_values_that_reopen_through_the_public_readers | 시험 writer만 별도 모양으로 쓰거나 저장하지 않고 성공함 |
| absent_files_are_empty_values_without_creating_the_root | 읽기가 제품 저장 폴더를 만들거나 없는 항목을 지어냄 |
| the_five_independent_hand_files_read_as_the_declared_values | 손 저장 모양과 읽기/쓰기 코덱의 필드·배열·null 차이 |
| trust_is_bound_to_all_listed_bytes_version_and_place | 매니페스트만 신뢰하거나 판·자리별 신뢰가 번짐 |
| conformance_keeps_saved_evidence_and_downgrades_only_effective_levels | 다른 digest의 검증 수준 유지 또는 saved 원기록 삭제 |
| only_exact_gone_observations_for_engine_and_every_adapter_allow_replacement | 엔진만 종료하면 소유 교체, PID만 비교, 미지 관찰을 Gone으로 읽음 |
| image_and_energize_intentions_survive_reopen_and_have_independent_settlement | 안전화가 이미지 의도를 지우거나 다른 소유자의 미해결 의도 덮어씀 |
| unknown_revisions_keep_the_exact_raw_value_and_are_never_overwritten | 미지 판 반올림/정규화·기본값 처리 또는 덮어쓰기 |
| malformed_and_ambiguous_storage_is_preserved_with_a_visible_error | 마지막 JSON 키 우선, null 생략 허용, 중복 키·미지 갈래 수용 |
| common_input_budgets_and_invalid_utf8_fail_without_replacement | 무제한 읽기, 한도에서 잘라 빈 저장으로 성공, 깨진 바이트 소실 |
| invalid_incoming_values_cannot_replace_valid_records | 기존 파일만 검사하고 잘못된 새 경로/중복 항목을 저장 |
| concurrent_writers_report_contention_and_keep_every_successful_update | 배타 차례 우회, 숨은 재시도, 성공한 동시 갱신 소실 |
| failed_atomic_replacement_keeps_the_previous_bytes_and_reports_its_step | 교체 거부를 성공 처리하거나 공통 저장 원인/옛 바이트 소실 |
| another_process_is_busy_and_an_abrupt_process_exit_leaves_intentions | 프로세스 내부에서만 소유 관리하거나 의도를 Drop 때만 저장 |
| generated_permits_round_trip_every_identity_variant | 신원 갈래/중복 필드/원문·만료·묶음·승인 값 왕복 소실 |
| an_offset_only_caller_gets_the_same_hand_counted_source_places | 바이트 자리를 스칼라 칸으로 오인하거나 깨진 원문 바이트 제거 |

#### 검증과 남은 것

- 좁은 시험: hbs_files 통합 233개, hbs_machine_store 통합 19개와 컴파일 실패 문서 2개 PASS. 두 크레이트 all-targets/all-features clippy PASS. 저장 전용 키 정정 후 전체 핵심 gate에서 다시 검증했다.
- N3이 OS 생존/고아 종료/Job 종료/장비 포트 해제를 구현하거나 검증한 것은 아니다. N1의 rpc 표면과 F1 뒤 호스트/GATE에서 이어 닫는다. 실제 AppData를 쓰는 두 제품 프로세스·실장비·GUI는 검증 범위 밖이다.
- N6/GW2는 완전한 후보 id/판/자리/digest를 잃지 않고 신뢰 읽기를 채택해야 한다. 현재 load_registry의 id만 받는 옛 입력으로 Enabled를 넓히지 않는 계약 보완은 그 연결 때 한다.
- 별칭 주소와 USB 재연결의 COM 번호 변경은 판정 28의 이름 붙은 한계 그대로다. 설계 문서 수정 요청은 새로 없다.

#### S3-N3 gate 출력


```text
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_wire

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_workspace

running 5 tests
test crates\hbs_workspace\src\navigator.rs - navigator::ViewTag (line 16) - compile fail ... ok
test crates\hbs_workspace\src\ids.rs - ids::DocumentId (line 9) - compile fail ... ok
test crates\hbs_workspace\src\ids.rs - ids::CreateRequest (line 51) - compile fail ... ok
test crates\hbs_workspace\src\completion.rs - completion::CompletionRequest (line 31) - compile fail ... ok
test crates\hbs_workspace\src\ids.rs - ids::OpenRequest (line 31) - compile fail ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.34s

   Doc-tests hbstudio

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

### S3-N4w — 묶음 C·제어·3단계 기록 코덱

- 새 장비 몸 여섯과 기존 몸의 선택 멤버, 제어 몸 전체, 기록의 일곱 새 종류와 메타데이터를 구현했다. 기존 객체 읽기·쓰기 핵, StepRef와 LineValue 코덱을 공유한다.
- WireError의 단계 오류를 없애고 CLI·simhost의 빠짐없는 match와 해당 글 시험을 함께 맞췄다. 옛 A·B 기준 바이트와 기록 판은 유지했다.

#### 수용 기준별 근거

| 기준 | 근거 |
|---|---|
| 1 | 제어 대화록·대본·변형의 메시지 85개와 장비 C 변형 22개를 각각의 Body로 복호하고 모르는 멤버가 없는 몸은 손 바이트와 같음을 확인했다. 미지 멤버 사례는 경로와 순서를 알린다. |
| 2 | 기존 모든 A·B 대화록·기록·변형·고정 씨앗 왕복 시험이 통과했다. 기존 손 바이트는 변경하지 않았다. |
| 3 | 새 기록 변형 전부와 arming_checks를 독립 hbs_record fixture 사건에 양방향 대조했다. 재발행한 limit_static·demo_fan_limit도 같은 바이트로 왕복한다. |
| 4 | 옛 preflight 정적 거부 기록 두 개도 같은 바이트로 왕복한다. static_check로 재작성하지 않는다. |
| 5 | 기존 control/masks 시험의 실제값→손 기준, UTF-8·원문·미지 필드·중복 키 검사가 통과했다. |
| 6 | 핵심 gate의 전송 필드 훑기 통과. 보호된 정책이나 의존성 변경 없음. |

#### 설계 결정과 손 기준 보정

- 모르는 시작 상태는 몸 전체, 모르는 거부 종류는 data 객체의 RawJson을 보존한다. 일반 미지 멤버는 경로 목록으로 돌려준다. 중첩 중복 키는 opaque 자료에서도 거부한다. 알려진 철자를 Unrecognized로 쓰면 오류다.
- 필수 목록·소문자 digest·양의 반복 번호·u8 종료 코드·u64 시각과 기한·배제된 멤버를 검사한다. 실패한 Job 확인은 오류 원문이며 성공 false와 구분된다. 신원 필드는 순서·중복·빈 문자열을 보존한다.
- 판정 24.5에 따른 손 기준 보정: fixtures/s3/runs/variants.lines의 첫 세 header에서 기존 필수 키 sim_model이 빠져 있어 코덱 시험이 Missing으로 거부했다. 독립 타입 값이 이미 None이므로 손 바이트에 sim_model:null을 명시하고 계약 문서와 일반 JSON 대조 시험을 함께 고쳤다. 누락을 허용하는 fallback이나 판 변경은 없다.
- 제어와 장비 C의 프로세스 경계는 F1·N4c·N4e·N4l 이후에 닫는다. 이 커밋의 코덱 시험을 프로세스 또는 실장비 검증으로 세지 않는다. 새 외부 코드·의존성·환경 변수·설정·lock 변경은 없다.

#### 새 시험과 잡는 변이

| 시험 | 잡는 변이 |
|---|---|
| new_device_bodies_are_match_independent_hand_bytes | C 몸의 필드 순서·철자·16진수 바이트 손실 |
| each_optional_member_keeps_its_declared_value | 선언된 EOF·지연·제어선·안전 이유를 None/기본값으로 버림 |
| all_control_bodies_match_independent_hand_bytes | 제어 몸 일부를 읽지 않거나 잘못된 필드로 직렬화 |
| every_control_transcript_script_and_variant_uses_the_agreed_body_bytes | 손 제어 교환의 타입 분류·몸 바이트·미지 경로 불일치 |
| every_bundle_c_variant_uses_the_agreed_bytes_and_unknown_paths | C 변형의 바이트 순서·선택 멤버·중첩 미지 경로 손실 |
| unknown_control_shapes_retain_their_raw_objects_and_duplicate_keys_still_fail | 미지 상태/data의 공백·큰 지수 원문 정규화 또는 중복 키 수용 |
| every_stage_three_reference_line_matches_its_independent_typed_event | 새 기록 종류·신원·Job·무장 검사 상세 누락/철자 변형 |
| reissued_static_refusals_and_their_previous_bytes_both_round_trip | 옛 preflight를 재작성하거나 기록 자체의 단위 표를 무시 |
| malformed_new_record_values_are_refused_without_defaults | 잘못된 상태·누락된 이유·기한 역전·null/빈 선택값 무시 |
| malformed_header_metadata_is_never_silently_discarded | 잘못된 검증 수준·Job 실패·신원 갈래를 빈 값이나 성공으로 읽음 |
| unknown_record_members_are_named_in_received_order_and_raw_values_remain_verbatim | 중첩 미지 멤버를 삼키거나 기록된 원문 JSON을 정규화 |
| malformed_device_fields_and_impossible_safety_reasons_are_refused | 잘못된 hex·주소·선택값과 commanded=true의 reason 허용 |
| malformed_control_fields_never_select_a_default_or_round_a_number | 필수 목록 생략·digest 대소문자/길이 무시·정수 반올림 |
| unknown_control_members_are_ordered_and_known_unknown_values_cannot_be_written | 미지 경로 순서 변경·알려진 철자를 미지 값으로 허용 |
| generated_tunnel_health_and_control_values_round_trip | 임의 바이트·유니코드·반복 번호·종료 코드 손실 |
| generated_stage_three_records_preserve_values_and_canonical_bytes | 64비트 시각 반올림·실패한 Job 확인 지움·신원 중복 필드 소실 |

기존 stage_three_lines 머리 손 대조는 sim_model의 필수 null을 확인하도록 보정했다. 시험 212개, 관련 세 크레이트의 all-targets/all-features clippy 통과. 핵심 gate 요약은 아래에 원문으로 붙인다.

#### 핵심 gate 출력

```text
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_wire

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_workspace

running 5 tests
test crates\hbs_workspace\src\navigator.rs - navigator::ViewTag (line 16) - compile fail ... ok
test crates\hbs_workspace\src\ids.rs - ids::OpenRequest (line 31) - compile fail ... ok
test crates\hbs_workspace\src\completion.rs - completion::CompletionRequest (line 31) - compile fail ... ok
test crates\hbs_workspace\src\ids.rs - ids::CreateRequest (line 51) - compile fail ... ok
test crates\hbs_workspace\src\ids.rs - ids::DocumentId (line 9) - compile fail ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.32s

   Doc-tests hbstudio

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

### S3-N4r — 흐르는 기록 접기와 저장소

- RecordFold를 통째 fold와 공유하는 순수 핵으로 구현했다. 사건과 머리를 보관하지 않고 열린 범위와 결과만 남기며, 첫 오류가 난 뒤에는 push와 finish가 그 오류를 유지한다.
- 새 기록 사실, NodeError, 파일 준비·정리의 실제 ScopeResult, 벤치의 미확인 끝 상태를 접는다. 저장소의 읽기는 한 줄씩 해석하며 fold_run은 사건 벡터를 만들지 않는다. list_runs와 입력 다이제스트 검증도 구현했다.
- 같은 입력의 동시 저장은 완전히 쓰고 sync_all한 독점 임시 파일을 hard link로 공개한 뒤 임시 이름을 지운다. 이미 공개된 입력과 바이트가 같으면 두 저장 모두 성공한다. 다르면 Exists다. 실패 시 임시 파일 정리 오류가 원래 오류를 숨기지 않는다.

#### 수용 기준별 근거

| 기준 | 근거 |
|---|---|
| 1 | 모든 옛 참조, 두 새 정적 거부 기록, 새 사건, 고정 씨앗 기록과 모든 접두에서 RecordFold와 fold 결과가 같다. 저장소는 28개 손 기록을 자신의 머리 단위 표로 읽어 같은 결과를 낸다. |
| 2 | 시험의 줄 원천이 큰 원문을 가진 앞 사건을 놓은 뒤 다음 사건을 만들기 전에 실제 할당 잔량이 기준으로 돌아오는지 검사한다. 사건 복제·보관 변이를 잡는다. |
| 3 | 백만 번째 줄은 허용하고 다음 줄은 TooManyLines다. 기록과 첨부의 카운터는 독립이며 실패 뒤 파일 바이트가 늘지 않는다. 읽기도 다음 완전한 줄의 복호 전에 같은 상한을 검사한다. |
| 4 | 새 상태 사실은 판정을 만들지 않는다. NodeError는 해당 범위의 오류와 준비·정리 표시가 되며 가짜 검사 줄을 만들지 않는다. 파일 범위의 자식과 직접 줄을 보존한다. 벤치에서 Confirmed 아닌 끝 상태 하나는 다른 원인보다 먼저 종료 4다. |
| 5 | 감독기 아래 두 프로세스가 같은 out에 32 MiB 입력을 함께 저장하고 둘 다 성공한다. 최종 파일 하나와 정확한 바이트, 임시 파일 없음도 확인했다. 다른 바이트가 같은 이름에 있는 기존 Exists 시험도 통과했다. |
| 6 | 동결한 1·2단계 기록 바이트와 기존 판정·종료 코드는 그대로다. 계약이 추가한 FileResult.setup/teardown에 실제 범위를 채우므로 독립 결과 fixture와 과거 None 기대만 해당 범위로 고쳤다. |

#### 결정·읽기·남은 것

- 파일 준비·정리 루트는 각각 Option 하나이므로 같은 파일의 같은 루트를 두 번 여는 기록은 Misplaced로 거부한다. 앞 결과를 덮어쓰지 않는다. 완전한 tail 뒤 찢긴 바이트도 fold_run의 complete를 false로 만든다.
- 손 실패 기준 fixtures/s3/runs/storage-errors.lines를 추가했다(판 표지 포함). 전송 필드를 저장소 Rust 코드에 적지 않는다. 기존 바이트 fixture의 변경은 없다.
- 입력 공개의 이름 붙은 한계: hard link를 지원하지 않는 파일시스템은 원인이 담긴 Write 오류다. 다른 저장 길이나 재시도는 없다. 전원 차단·실장비 검증은 수행하지 않았다.
- 계약 보완 요청: hbs_record.md 20.3이 말하는 기록 줄 바이트 한도에는 수치·오류가 정의되지 않았다. 정의된 백만 줄 상한과 범위 깊이만 구현했다. 한 줄 및 LF 없는 꼬리의 바이트 수 상한을 리드가 정해야 한다. RPC 바이트 한도를 임의로 적용하지 않았다. 문서의 구현 절에도 이 틈을 적었다.
- read_run은 기존 API대로 사건 벡터를 돌려준다. 사건을 보관하지 않는 소비자는 fold_run을 사용하며 뒤 호스트·화면 꾸러미가 연결한다.
- 핵심 gate 중 기존 CLI 예제 시험이 같은 설치 경로의 실행 파일을 다시 복사하다 Windows 공유 위반으로 실패했다. 각 예제 실행에 별도 설치·프로젝트 폴더를 주어 덮어쓰기를 없앴다. 기존 판정·문구·종료 코드 기대는 바꾸지 않았다.
- 새 의존성·환경 변수·설정·lock·보호 경로 변경, 외부 코드 복사, 실제 포트·장비 시험은 없다.

#### 새 시험과 잡는 변이

| 시험 | 잡는 변이 |
|---|---|
| every_reference_and_every_prefix_has_the_same_streamed_result | 접두·새 사건·혼합 순서에서 흐르는 접기와 통째 접기가 달라짐 |
| stage_three_facts_and_old_refusals_keep_their_declared_effects | 상태 사실이 통과를 만들거나 옛 거부를 버림 |
| node_errors_change_their_scope_without_fabricating_checks | 제어 노드 오류를 무시하거나 가짜 검사 줄을 만듦 |
| file_roots_keep_nested_results_and_cannot_be_silently_replaced | 파일 범위의 줄·자식·EOF 오류를 버리거나 중복 루트가 앞 결과를 덮어씀 |
| bench_unconfirmed_end_states_take_priority_over_all_other_exit_causes | 벤치 미확인 상태가 거부·정상 종료 코드에 가려짐 |
| the_millionth_line_is_allowed_and_any_error_is_terminal | 백만 번째 줄 거부, 초과 줄 수용, 오류 뒤 부분 결과 성공 |
| the_source_observes_previous_event_storage_released_before_the_next_line | 접기가 사건의 큰 원문 복제본을 계속 보유 |
| streaming_fold_shares_results_and_file_scopes_preserve_their_roots | 구현된 접기가 단계 오류를 유지하거나 파일 루트를 None으로 둠 |
| new_bench_metadata_and_state_facts_survive_storage_without_becoming_a_pass | 새 머리·상태 사실 저장 손실 또는 상태만으로 통과 |
| frozen_records_and_torn_prefixes_fold_from_their_own_headers | 바깥 단위 표 사용, 꼬리 원문 손실, 찢긴 기록을 완료로 표시 |
| streaming_read_reports_the_first_bad_line_without_partial_success | 잘못된 줄·번호·미지 멤버에서 부분 성공 |
| listing_is_sorted_metadata_and_input_reading_verifies_content | 목록이 기록 본문에 의존하거나 입력 변조를 반환 |
| two_processes_publish_the_same_input_once_without_false_exists | 동시에 같은 입력을 저장하면 거짓 Exists 또는 부분 바이트 노출 |
| each_file_accepts_its_last_slot_and_never_writes_after_the_ceiling | 기록·첨부 카운터 공유 또는 초과 쓰기로 파일 변경 |
| reader_checks_the_last_slot_before_decoding_a_further_complete_line | 상한 초과를 복호 오류로 가리거나 더 읽어 성공 |
| cleanup_failure_keeps_the_original_failure_or_the_successful_publication | 정리 실패가 원래 실패·이미 공개된 사실을 숨김 |
| missing_inputs_and_runs_report_read_errors_without_creating_paths | 읽기가 경로를 생성하거나 누락을 단계 오류로 숨김 |

#### 검증

- 좁은 시험: hbs_record 140개, hbs_run_store 단위 5개·통합 49개 통과. record/run_store/cli clippy 통과.
- 첫 핵심 gate는 새 시험의 전송 키 문자열 3곳에서 실패하여 손 기준 파일로 옮겼다. 둘째는 위 CLI 시험의 공유 위반으로 실패하여 설치를 분리했다. 정책·gate는 변경하지 않았다.

#### gate 출력

```text
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_wire

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_workspace

running 5 tests
test crates\hbs_workspace\src\ids.rs - ids::OpenRequest (line 31) - compile fail ... ok
test crates\hbs_workspace\src\completion.rs - completion::CompletionRequest (line 31) - compile fail ... ok
test crates\hbs_workspace\src\ids.rs - ids::DocumentId (line 9) - compile fail ... ok
test crates\hbs_workspace\src\navigator.rs - navigator::ViewTag (line 16) - compile fail ... ok
test crates\hbs_workspace\src\ids.rs - ids::CreateRequest (line 51) - compile fail ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.34s

   Doc-tests hbstudio

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

### S3-N5a — TCP와 Windows 시리얼 바이트 통신

- 플랫폼 골격을 실제 TCP와 Windows 시리얼 구현으로 바꾸고 hbs_transport의 단계 오류를 없앴다. 내부 SystemChannel이 상한·절대 기한·부분 쓰기 접미·닫힘을 공유한다.
- TCP는 std의 유한 connect/read/write, 시리얼은 공유 없는 OpenOptions와 Win32 DCB·COMMTIMEOUTS·ReadFile/WriteFile·PURGE_RXCLEAR·GetCommModemStatus를 쓴다. 제품 연결·무장 허가는 그대로 S3-GATE/ON의 몫이다.

#### 수용 기준별 근거

| 기준 | 근거 |
|---|---|
| 1 | 감독된 루프백 시험이 127.0.0.1:0의 주소를 TransportAddress로 넘겨 열고 NUL·255·CR·LF 포함 요청과 답을 그대로 교환한다. 종결자 뒤의 다음 답도 보존한다. |
| 2 | 연결된 상대가 아직 쓰지 않을 때 Timeout, 이후 답 뒤 상대 EOF는 Closed, 듣기를 닫은 주소에 연결하면 원래 OS 코드·설명의 AddressUnavailable이다. 시간 길이를 단언하지 않는다. |
| 3 | 기존 hbs_bench의 주소 타입을 그대로 받는다. 새 주소 파서나 이름 해석 없음. 특수 주소·범위·설정 불일치·지난 기한은 OS 접근 전에 거부한다. |
| 4 | 모든 지원 속도·데이터 비트·패리티·정지 비트·흐름·DTR/RTS 조합이 실제 Win32 DCB의 수치·비트·예약 0에 맞는다. 불가능한 설정은 먼저 거부한다. 어느 시험도 COM을 열지 않는다. |
| 5 | 판정 24.8·ADR 0032 D에 따라 3단계에서 제외된 DLL 행이다. 적재 구현·시험 없음. |
| 6 | 기존 메모리 양방향·순서·부분 EOF·drop·수신 비우기·상한 시험을 유지했고 모두 통과했다. |

#### 결정·한계·검증 범위

- 코드 상수 MAX_TRANSFER_BYTES(65,536)와 기존 설정 목록은 그대로다. 시리얼 입력·출력 큐에 그 크기를 요청한다. 받지 않는 설정을 깎지 않는다.
- 첫 바이트 대기 COMMTIMEOUTS는 interval/multiplier=MAXDWORD, constant=남은 양의 밀리초다. 비대기 읽기는 interval=MAXDWORD와 나머지 읽기 두 칸=0이다. 쓰기 multiplier=0, constant=양의 값이다. 밀리초는 올림하며 MAXDWORD-1 이하로 제한한다. 아주 긴 기한은 더 이른 OS Timeout이 될 수 있고 무한 대기는 만들지 않는다.
- TCP의 비대기 읽기 후 blocking 복구가 실패하면 앞 결과와 소비량을 보존한 Io를 반환하고 다음 IO를 막는다. 시리얼·TCP의 실패한 호출을 다시 보내지 않는다. 성공한 부분 쓰기의 나머지 접미만 원래 절대 기한으로 잇는다.
- 시리얼 동기 열기·설정의 Win32 부름 안에서 장치 드라이버가 멎으면 이 계층이 그 부름을 취소하지 못한다. 호출 전후 기한 검사, 상위 프로세스 안전 사다리와 실제 어댑터의 유한 기한 검증은 서로 다른 보장이다. 문서의 이름 붙은 한계로 남겼다. USB 물리 수준·초기 DTR/RTS 파형·OS 지터·실장비 동작은 소유자 확인 필요다.
- OS 공유 위반 32·33만 Busy이고 단순 권한 거부 5는 Io다. 설정·모뎀 조회 실패는 코드와 설명이며 false 성공이 아니다. Windows 외 시리얼은 Unsupported다.
- 실제 TCP 시험은 한도 있는 감독기 안의 127.0.0.1뿐이다. 수신 준비는 한 바이트 blocking peek 사건으로 확인하며 sleep·유휴 폴링이 없다. API 근거는 계약 문서가 링크한 Microsoft DCB·COMMTIMEOUTS·GetCommModemStatus 명세다. 외부 코드 복사는 없다.
- 새 의존성·환경 변수·설정·lock·매니페스트·보호 경로 변경 없음. 시리얼 실장비·HID·DLL·바깥 네트워크 시험 없음. 묶음 C 제어선의 실제 제품 프로세스 소비자는 S3-ON까지 남는다.

#### 새 시험과 잡는 변이

| 시험 | 잡는 변이 |
|---|---|
| partial_writes_continue_only_the_suffix_and_keep_failure_progress_without_retry | 앞 바이트 재전송, 기한 재설정, 실패 후 재시도, 부분 진행량 손실 |
| bounds_and_expired_deadlines_precede_device_access_and_close_is_idempotent | 상한·기한 검사 전 IO, 닫힌 자원 재사용 |
| zero_progress_does_not_spin_and_error_categories_preserve_os_evidence | 0바이트 쓰기로 무한 고리, 권한 거부의 거짓 Busy, OS 근거 손실 |
| every_serial_setting_reaches_the_native_dcb_with_exact_flags_and_zero_reservations | 실제 DCB의 필드 누락·비트 이동·예약 칸 잔여 |
| serial_timeout_modes_are_finite_and_available_reads_never_wait_for_a_byte | 0으로 무기한 대기, 밀리초 내림, 비대기 읽기가 기다림 |
| modem_bits_and_win32_failures_are_not_invented_boolean_successes | 제어선 비트 뒤바뀜·다른 비트 추론·조회 오류 코드 손실 |
| available_reads_and_purge_consume_only_received_bytes | 수신 비우기 누락·송신 손실·비대기 읽기와 blocking 복구 오류 |
| typed_tcp_round_trip_keeps_bytes_framing_and_partial_eof | 주소 무시·바이트 변경·종결자 뒤 과소비·EOF 접두 손실 |
| no_response_peer_eof_and_connection_refusal_are_distinct_events | 무응답·EOF·거절을 같은 오류로 둠 |
| tcp_deadline_and_size_rejections_do_not_consume_or_send_bytes | 거부 전 IO 또는 drop 뒤 소켓 보유 |
| expired_tcp_and_com_opens_do_not_open_anything | 유효한 주소에서 기한 검사 전에 OS 열기 |

- 기존 단계 오류 시험은 기한이 지난 유효 주소의 무접근 시험으로, 잘못된 설정 시험 이름은 OS 접근 전 거부로 고쳤다. 옛 단계 경계 단위 시험은 실제 IO 경계 시험으로 교체했다. 메모리 계약 기대는 그대로다.
- 좁은 시험: 단위 7개·통합 11개 통과, clippy 통과. 첫 clippy의 single_match 지적은 if로 고쳤고 allow나 정책 변경은 없다.

#### gate 출력

```text
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_wire

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_workspace

running 5 tests
test crates\hbs_workspace\src\completion.rs - completion::CompletionRequest (line 31) - compile fail ... ok
test crates\hbs_workspace\src\ids.rs - ids::CreateRequest (line 51) - compile fail ... ok
test crates\hbs_workspace\src\ids.rs - ids::DocumentId (line 9) - compile fail ... ok
test crates\hbs_workspace\src\ids.rs - ids::OpenRequest (line 31) - compile fail ... ok
test crates\hbs_workspace\src\navigator.rs - navigator::ViewTag (line 16) - compile fail ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.31s

   Doc-tests hbstudio

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

단독 check도 통과했다(기능 통일로 가려진 Win32 기능 누락 검사).

```text
[tokens] slot-1 of 2 taken; free space 571.7 GB
> cargo check -j 2 -p hbs_transport --locked
    Checking hbs_bench v0.1.0 (D:\hbstudio-wt\g1\crates\hbs_bench)
    Checking hbs_transport v0.1.0 (D:\hbstudio-wt\g1\crates\hbs_transport)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.24s
```

### S3-N5d — 기술 파일과 템플릿의 순수 복호

- descriptor::decode_descriptor와 template::parse_template를 구현하고 두 모듈의 단계 오류를 제거했다. 구조 복호는 원본 범위와 선언을 보존하고 오류 하나라도 있으면 값 전체를 거부한다.
- framing·channels·transport·settings/target·open_effects·identify·동작/읽기·safe/kick/health·stream·vendor·sim의 구조를 읽는다. 순수 모듈에 IO나 타입 레지스트리 의존을 더하지 않았다.
- FileKind::DriverDescriptor를 실제 .driver.toml 분류에 연결하고 해당 파일 종류 시험을 새 계약대로 고쳤다.

#### 수용 기준별 근거

| 기준 | 근거 |
|---|---|
| 1 | 설계 14장/s2 relay8의 958바이트를 변경하지 않았다. 손 TreeBuilder 입력과 실제 TOML 파서 입력 모두 전체 Descriptor가 독립 descriptor_relay8()과 같다. 양쪽 안전 동작과 safe 일치 선언을 보존한다. |
| 2 | 12개 손 말뭉치 중 구조·TOML의 아홉 사례가 .diag의 행·열·심각도·층·종류·바이트 범위와 정확히 같다. 타입/안전 세 사례는 구조 복호가 성공하여 N9d의 검사로 넘어간다. |
| 3 | 모르는 키·겹친 TOML 키·문법 오류·형식/단위/한도와 잘못된 표의 경계 시험이 있다. 타입 멤버/인자·안전 동작의 의미 대조는 계약 35가 정한 N9d의 몫으로 유지했다. |
| 4 | 고정 씨앗 속성 시험이 템플릿 부품을 독립 문법으로 다시 써 원문과 바이트로 비교한다. 탈출 중괄호·UTF-8·NUL·형식·지역 범위의 연속성도 검사한다. 임의 문자열은 결정적 답과 원본 토큰 진단을 유지한다. |
| 5 | 손 complete.driver.toml의 vendor/action/params 선언을 범위·글과 함께 복호한다. 팩 인자가 없는 decode_descriptor가 팩 이름공간을 지어내지 않는다. 이름공간 대조는 pack을 받는 validate_descriptor(기존 plan 19.2절)에 따라 N9d에서 닫는다. |

#### 설계 결정·읽기·남은 것

- 구현을 descriptor/decode의 basic·exchanges·simulation·encoding·limits와 template/parser로 나눴다. 이들은 descriptor/template 하위 경로이며 ADR 0032 O의 쌍둥이 금지 경계에 모두 든다.
- 파일의 템플릿 수는 문법 전에 훑어 원본 순서의 257번째 토큰에 TemplateLimit을 낸다. 앞 257개 범위만 보관한다. 템플릿 글의 4,096바이트·64자리 한도도 문법 전에 검사하고 이중 중괄호는 자리로 세지 않는다.
- 형식 숫자의 문법은 TemplateSyntax, 범위는 ValueOutOfRange, 모르는 형식/단위는 WordUnknown이다. 시간은 Quantity::to_nanos의 정확한 환산을 공유한다. 응답/시뮬레이션 요청의 인접 가변 캡처는 거부하지만 고정 폭 hex와 값 쓰기 쪽의 인접 자리는 허용한다.
- map은 하나의 Natural/Word 이름에만 붙는다. 같은 이름의 반복은 한 값이고 실제 값 일치는 실행기가 검사한다. map 양쪽 낱말의 유일함을 검사한다. 잘못된 reply 문법을 없는 reply로 중복 진단하지 않는다.
- hex/RTU의 고정 글은 두 자리 바이트이고 자리는 고정 폭 hex다. 위반은 원본 토큰의 TemplateSyntax다. 건강 응답은 status 한 자리와 local/remote/tripped/unknown만 받는다. sim의 미선언 set·값 종류 변경·없는/두 출처 reply 이름도 오류다.
- ASCII에서 opc는 배제되고 명시한 error_drain 질의/고정 답은 줄 프레이밍으로 받는다. hex/RTU는 error_drain을 받지 않는다. 이 읽기를 bench 32.8절에 적었다. serial 상수의 구조 종류는 정수(baud/data_bits), 글(parity/stop_bits/flow), bool(dtr/rts)이며 값의 지원 목록·누락 병합은 transport/driver 검사다.
- 새 손 입력 complete.driver.toml은 구조 전체의 시험 전용 선언이다. 실제 장비 설정이나 타입 유효성을 주장하지 않는다. 옛 relay8·진단 말뭉치·해시 바이트는 그대로다. fixtures/s2나 설계 14장은 고치지 않았다. 새 target 안전 키도 없다(판정 29).
- 팩 이름공간·타입/안전 세 말뭉치·매니페스트 중복·요약 적재는 N9d, 실제 응답의 구분자 모호성·바이트·CRC·명령 주입 방지·RTU unit 값은 N5c, 제품/데모 기술 파일은 N6이다. 구조 성공을 이들의 성공이나 실장비 검증으로 세지 않는다. desk3 설정의 기존 설계 수정 후보는 그대로 남는다.
- 새 의존성·설정·환경 변수·lock·매니페스트·보호 경로 변경과 외부 코드 복사 없음. 실제 포트·장비·프로세스 실행을 새로 추가하지 않았다.

#### 새 시험과 잡는 변이

| 시험 | 잡는 변이 |
|---|---|
| descriptor_and_template_parsing_match_the_hand_relay8_value | 기술 파일 멤버·원본 범위·템플릿 지역 부품이 손 값과 달라짐 |
| template_parts_serialize_losslessly_and_preserve_local_utf8_coverage | 탈출/형식 손실, 지역 범위에 파일 오프셋 사용, 원문 바이트 변경 |
| arbitrary_templates_are_deterministic_and_keep_failure_on_the_whole_source_token | UTF-8 파싱 panic·비결정성·오류 뒤 값 반환·잘못된 진단 위치 |
| format_grammar_bounds_and_unknown_units_have_named_diagnostics | 부호·앞 0·범위 밖 형식 수치·모르는 단위를 수용 |
| template_limits_precede_syntax_and_count_utf8_bytes_and_real_placeholders | 문자 수로 바이트 한도를 대신하거나 탈출 괄호를 자리로 셈, 경계 오차 |
| match_contexts_reject_adjacent_variable_captures_but_keep_fixed_width_and_literal_boundaries | 모호한 캡처 수용 또는 고정 폭/구분자 있는 입력 거부 |
| every_structural_descriptor_diagnostic_matches_the_independent_hand_line | 손 진단의 위치·종류·층 불일치, 추가/누락 진단, 타입 검사 입력의 조기 거부 |
| the_unchanged_design_example_decodes_to_the_hand_descriptor_after_real_toml_parsing | 실제 TOML 탈출·암시 표·원본 범위가 순수 손 입력과 달라짐 |
| the_complete_hand_file_preserves_all_structural_declarations | 드문 구조 가지를 버리거나 스칼라 종류·map을 바꿈 |
| malformed_sections_report_their_tokens_without_default_success | 잘못된 키·조합·값 종류·상태 갱신을 기본값 성공으로 만듦 |
| template_count_uses_source_order_and_stops_before_grammar | 256번째 거부·257번째 수용·방문 순서로 잘못된 초과 토큰 선택 |
| bad_parent_tables_and_bad_reply_syntax_do_not_create_dependent_missing_fields | 부모 실패 뒤 자식 누락 또는 reply 문법 실패 뒤 거짓 누락 진단 |
| framing_constraints_and_exact_duration_conversion_are_enforced_before_execution | 종류별 금지 키 수용·시간 반올림·종결자 추정 |
| hex_and_modbus_templates_allow_only_byte_literals_and_fixed_width_fields | 잘못된 바이트/가변 자리 수용·체크섬 종류 합침·비줄 stream 허용 |

- 기존 종류 시험은 .driver.toml을 DriverDescriptor로 옮기고 대소문자·빈 앞 이름·뒤 확장자 사례를 유지했다. 단계 골격 거부 시험은 독립 손 모델 일치 시험으로 교체했다.
- 좁은 전체 시험: bench 단위 5개·통합 239개, files 단위 10개·통합 241개 통과. clippy의 중첩 if 지적 7곳은 같은 조건의 let-chain으로 고쳤다. 테스트 serializer의 Name은 as_str로 고쳤다. 정책이나 allow는 바꾸지 않았다.

#### gate 출력

```text
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_wire

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_workspace

running 5 tests
test crates\hbs_workspace\src\completion.rs - completion::CompletionRequest (line 31) - compile fail ... ok
test crates\hbs_workspace\src\navigator.rs - navigator::ViewTag (line 16) - compile fail ... ok
test crates\hbs_workspace\src\ids.rs - ids::OpenRequest (line 31) - compile fail ... ok
test crates\hbs_workspace\src\ids.rs - ids::CreateRequest (line 51) - compile fail ... ok
test crates\hbs_workspace\src\ids.rs - ids::DocumentId (line 9) - compile fail ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.33s

   Doc-tests hbstudio

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

### S3-F1 변경·수용 근거

- 결함 장치는 계약 47·24·44의 글을 기준으로 구현했다. 재생 상대는 원문 바이트로만 답하며 wire 코덱이나 엔진의 판정을 알지 못한다. 세 크레이트의 본문과 시험 및 두 계약 문서만 바꿨다. 매니페스트·lock·정책·설계·ADR 변경, 새 의존성과 가져온 코드는 없다.
- 재생 상대: 머리/요청/끝 문법을 전체 검사한 뒤 자원을 쥐고 stdin을 받는다. late, cut, aside, stall, linger, grip file/port를 구현했다. 새 지시가 없는 대본의 동작·오류·일지 바이트는 기존 시험으로 보존한다. 파일 이름을 실제 DOS 장치로 해석하지 않도록 실행 폴더를 확장 절대 경로로 얻어 파일로 연다. 실제 COM/HID/DLL/바깥 네트워크는 열지 않았다.
- 시험 도우미: loopback_peer는 127.0.0.1의 한 연결과 누적 receive 수를 사용한다. Started는 run_bounded의 동일한 Job 소유권·거두기를 공유하고 stdin을 finish까지 유지하며 표지를 본 뒤 뿌리 핸들만 99로 끝낸다. 자손은 독립적으로 끝날 때까지 기다리거나 한도 뒤 거둔다. 이미 끝난 뿌리의 코드는 보존한다.
- 순수 세계: 계획 순서의 이름·타입·중복 검사, 역할/멤버별 정확한 호출 수, 조회 무변경, Reject와 OutOfLimit, 호스트 결함의 정상 세계 효과를 구현했다. u32 이후에도 호출 수의 동등성이 포화되지 않도록 밑 2^32 자릿수로 센다. 알려지지 않은 역할은 세지 않는다. 계획 재부착은 호출 수를 보존한다. 없는 쌍둥이 항목은 결함보다 앞서 Unsupported이며, Done의 대체 필드는 원래 비었어도 선언한 자리에 넣는다(28.7절의 읽기).
- 호스트: 엄격한 schema=1 TOML, 옆 fault 파일만 읽는 시험 실행 파일, 새 일지(create_new), NoReply/LateReply/Exit, Normal cancel, 안전 답의 reason, 모든 u64 delay/grace 보존을 구현했다. EOF와 전송 실패는 열린 장비의 모든 저장 계획을 지연/열기/항목 순으로 실행하고 선언한 confirmed_by만 읽는다. 세계의 시각은 움직이지 않는다. 일지 write/flush가 한 번 실패하면 이후 줄을 쓰지 않고 안전화는 계속한다. H44는 공개 MAX_ACTIVATIONS 상수에 컴파일 때 연결했다.
- 판정 33을 읽고 작은 계약 변경으로 28.8절에 Exit > NoReply > LateReply와 이긴 결함의 일지 줄을 적었다. 기준은 tests/faults/execution.rs의 손으로 쓴 줄이며 세 조합과 역순 조합을 본다. 결함 줄은 `hbs-sim: fault string rpc:6; device.invoke; exit 70` 같은 꼴이고 EOF 줄보다 앞에 있다. 일지의 원래 EOF 전용 설명과 가정 금지도 함께 맞췄다.

| 수용 | 근거 |
|---|---|
| 1~4 | hbs_testkit tests/cases/directives의 지시·문법·쥔 자원·연기 시험, 기존 peer 및 하류 재생 시험 |
| 5 | cases/loopback의 0 교환, 누적 수, 세 바이트 뒤 응답, 바이트 나눔, 원문, 둘째 연결, 조기 끝, 일지·기한·작업자 검사 |
| 6 | cases/started 및 started 단위 시험: 뿌리만 종료, 자손 자체 종료, stdin, 이미 끝난 뿌리, 잘못된 표지·한도·거두기 |
| 7~9 | hbs_sim tests/faults 및 world/faults, hbs_simhost tests/faults/execution: 첫 실패와 다섯 결함, 호출 수와 결정성, 시작·제품 경계 |
| 10~13 | 호스트 faults/safety, 기존 종료 시험의 실제 안전 줄, 안전 답 reason 및 H49 시험 전환, EOF 확인 실패·계속 실행 |
| 14 | 순수 tests/activations의 공개 상한/하나 더, 호스트 streams의 상한/하나 더. MAX_ADVANCE_STEPS = hbs_sim::MAX_ACTIVATIONS |
| 15~20 | 앞 단계 기대 변경은 EOF·reason·delay/grace 단계 답뿐. 세 크레이트의 단계 표지 제거, 아래 시험/변이와 남은 몫, 전체 핵심 gate |

### S3-F1 시험과 잡는 변이

경로의 접두를 아래 표의 첫 열에서 생략한 곳은 같은 행 묶음의 모듈이다. 프로그램 도우미 테스트는 해당 부모 시험의 감독된 자식이며 별도 수용 시험으로 세지 않는다.

| 시험 | 잡는 변이 |
|---|---|
| testkit directives::late_replies_wait_for_the_next_request_and_eof_discards_them_and_the_end | 다음 비-aside 요청 전에 답함, EOF에서 pending/end 실행, 연속 late의 순서 역전 |
| cut_omits_only_the_last_lf_even_when_the_request_is_late | cut에 LF를 붙임, 앞 응답 LF도 삭제, late+cut 코드 변경 |
| aside_matches_only_initial_raw_bytes_and_never_releases_a_pending_reply | UTF-8 변환, 중간 접두도 제외, 제외 줄이 pending을 해제 |
| each_extended_grammar_error_names_its_line_before_reading_or_gripping | 문법 오류 뒤에도 입력 읽기/자원 획득, 오류 줄 번호 변경 |
| stall_stops_the_journal_and_the_writer_until_the_process_is_ended | stall이 입력을 계속 읽거나 스스로 끝남 |
| linger_keeps_the_orphan_file_after_eof_until_reaped_with_99 | EOF에서 자원 해제/종료, 기존 파일 내용 비움 |
| gripped_port_is_named_after_arguments_and_is_released_only_after_exit | 포트 줄 자리 변경, listener를 일찍 닫거나 종료 뒤 자원 누수 |
| grip_setup_failure_answers_nothing_and_names_the_resource | grip 실패에도 응답 또는 다른 자원으로 대신 연결 |
| testkit loopback::a_loopback_outside_a_worker_never_creates_a_journal | 작업자 밖에서 bind·일지 생성 |
| raw_exchanges_use_cumulative_counts_and_journal_every_received_byte | 0/누적 바이트 수·원문·쪼개진 전송 처리 변경, 둘째 연결 허용 |
| closing_early_discards_unsatisfied_exchanges_and_existing_journals_are_untouched | 이른 EOF에서 남은 답 쓰기, 앞 일지 덮어쓰기 |
| finish_reports_the_original_deadline_and_the_observed_progress | finish 때 기한을 다시 시작하거나 진척을 숨김 |
| testkit started::start_outside_a_worker_never_launches | 감독 없는 프로그램 실행 |
| input_stays_open_until_finish_and_root_termination_preserves_descendants | 뿌리와 자손을 함께 종료, stdin 조기 종료, 자손의 자체 코드·파일 소실 |
| finish_closes_input_and_preserves_the_programs_own_exit | finish가 stdin을 닫지 않거나 정상 종료를 99로 바꿈 |
| marker_misuse_and_closed_stdout_reap_before_panicking | 빈/두 번째 표지 허용, stdout 끝에서 기다리기, panic 뒤 트리 잔류 |
| an_expired_marker_limit_and_a_tree_that_will_not_end_are_reaped | 만료 뒤에도 기다리기, 끝나지 않는 트리 누수 |
| started::tests::an_already_exited_root_keeps_its_own_code_after_the_marker | 이미 신호가 온 뿌리의 37을 99로 변경 |
| sim faults::attaching_a_plan_keeps_the_existing_world_and_counts_only_later_calls | 계획 붙일 때 상태 초기화, 계획 전 호출까지 세기 |
| validation_reports_the_first_bad_place_and_validates_before_duplicate_detection | 첫 오류 순서 변경, 중복 검사로 더 이른 값 오류 덮음 |
| reject_precedes_arguments_and_counts_refusals_without_changing_the_twin | 거부 전에 인자 검사, 거부 호출 수 누락, 거부의 상태/사건 변화 |
| replacement_keeps_field_order_unit_origin_and_other_values | 단위 변환/출처/필드 차례 변경, 다른 필드까지 덮음 |
| host_faults_do_the_normal_call_and_unknown_roles_never_count | 호스트 결함이 세계 호출을 건너뜀, 없는 역할을 셈 |
| unsupported_twin_entries_stay_unsupported_but_the_call_is_counted | 모델 없는 항목을 Reject로 바꾸거나 호출 수 누락 |
| replacement_texts_follow_every_model_value_type_and_reject_wrong_forms | 타입별 모델 글 규칙 이탈, 잘못된 값 수락 |
| rating_and_world_errors_count_and_replacements_never_hide_a_failed_read | OutsideRating 호출 수 누락, 실패한 읽기를 Done으로 바꿈 |
| event_fault_validation_and_plan_equality_do_not_depend_on_effects | 사건 읽기 대체 허용, 계획/호출 수를 동등성에서 제외 |
| a_missing_read_field_can_be_injected_and_world_errors_still_count | 빈 Done에 필드 주입 누락, Err 호출을 세지 않음 |
| world::faults::tests::counts_carry_without_repeating_the_last_fault_or_losing_equality | u32 끝에서 마지막 결함 반복 또는 수 포화 |
| simhost faults::the_fault_simulator_serves_and_journals_its_eof_safety | 골격 답 유지, EOF 지령/확인/일지 누락 |
| faults::execution::empty_fault_plan_is_byte_identical_and_existing_journal_is_never_opened | 빈 계획에서 제품 바이트 변화, 앞 실행 일지 덮음 |
| malformed_fault_files_fail_before_serving_or_creating_a_journal | 없는/모르는 키·판·타입·범위 값의 기본값 대체, 검사 전 서빙 |
| no_reply_and_late_reply_keep_the_world_effect_and_only_change_reply_order | 답 없음이 호출 없음이 됨, 늦은 답이 다음 요청 뒤에 안 옴 |
| reject_and_out_of_limit_are_device_answers_and_faults_fire_only_once | 거부를 RPC 오류로 바꿈, 대체가 다음 호출에도 지속 |
| safe_fault_combinations_use_exit_then_no_reply_then_late_reply | 우선순위 반전, NoReply 뒤 항목 생략, 이긴 결함 일지 누락 |
| eof_discards_held_replies_and_ignores_host_faults_during_safety | EOF에서 붙잡은 답 쓰기, EOF 안전화에 Exit 적용, 유예 때문에 가상 시간 진행 |
| safe_failures_carry_the_same_reason_in_the_reply_and_eof_line | reason kind/detail 소실, 오류를 지령됨으로 표시 |
| eof_reports_unsupported_arguments_and_failed_confirmation_then_continues | 실패한 확인을 숨기거나 뒤 항목 중단, CR/LF 원문으로 여러 줄 생성 |
| repeated_late_answers_and_direct_exits_are_deterministic_on_the_same_installation | 두 늦은 답 순서 변경, 같은 입력의 일지 변화, Exit에 EOF 안전화 실행 |
| faults::safety::delayed_plans_keep_original_reply_order_and_eof_orders_all_open_devices | delay 정렬/원래 답 차례 혼동, d1/d2 동률 순서 반전, 닫은 장비 안전화 |
| no_plan_lines_follow_numeric_open_order_beyond_nine_devices | d10을 d2 앞에 정렬 |
| cancellation_is_normal_lossless_validated_and_never_releases_a_late_answer | cancel로 pending 해제, 모르는 call을 오류로 추론, 유효 취소에 진단 |
| faulted_stream_messages_cost_credit_only_when_sent_and_waiting_ends_safely | 버린 메시지가 credit 사용, credit 없는 늦은 메시지 전송, credit 대기 중 EOF 안전화 누락 |
| safety::tests::the_first_failed_write_or_flush_disables_all_later_journal_lines | 실패한 일지에 뒤 end를 써서 거짓 완료 표시 |
| safety::tests::eof_values_have_model_text_spellings_and_reason_kinds_are_distinct | EOF 값의 타입 철자 또는 reason 대응표 변경 |

기존 `the_stage_3_directive_spellings_are_the_contract_s`, `a_world_built_by_new_has_no_fault_ahead_of_any_call`, `a_fault_plan_is_a_value_and_the_kinds_are_told_apart`와 breakaway 시험은 그대로다. parent_program/child_program/self_exiting_program은 위 Started 시험의 gated 프로그램이며 따로 변이를 세지 않는다. parent_program의 zombie_processes expect는 의도적으로 부모를 먼저 죽이는 시험에서 부모 자신이 wait하지 못하고 Started·감독 Job이 자손을 기다린다는 이유만 가진다.

### S3-F1 앞 단계 시험 변경과 계약 문서

- 제거한 박아 둔 답: 순수 with_faults의 단계 오류, 호스트 fault-start의 단계 오류, EOF의 빈 stderr, 0이 아닌 delay/grace 거부, H49의 stderr 이유. pure surface의 빠짐없는 오류 목록과 host text 대응에서도 단계 갈래를 제거했다.
- 호스트 `faults::the_end_of_stdin_and_a_broken_transport_end_alike_for_the_safe_plan`, `open_devices_with_nothing_to_command_at_the_end_of_stdin`은 빈 줄 기대를 29.2의 정확한 줄로 바꿨다. 잡는 변이는 EOF/실패 안전화 누락 및 no plan/empty plan 소실이다.
- `bundle_b::the_first_lines_of_s3_cycle_written_at_once_come_out_in_the_order_of_the_session`은 supply·bus의 정확한 EOF 줄을 더했다. `ends::a_notification_and_a_response_get_no_answer_and_change_nothing`, `a_received_text_with_line_breaks_stays_on_the_one_stderr_line_of_its_event`는 원래 진단과 끝의 안전 줄을 각각 센다. 변이: EOF 누락 또는 진단의 여러 줄 누출.
- `start::every_usage_error_of_the_argument_vector_ends_with_code_2_before_serving`, `a_profile_chain_up_to_its_bound_is_resolved_leaf_first`, `the_units_input_builds_the_table_the_registry_builds`의 정상 시작 끝만 no plan/end로 바꿨다. 시작 실패의 코드·stdout·진단 기대는 그대로다. 변이: 열린 장비/없는 장비 혼동.
- `streams::the_end_of_stdin_while_a_message_waits_for_credit_ends_with_code_0_and_nothing_beyond_credit`, `requests_that_come_while_a_message_waits_are_answered_after_it_in_their_order`, `sixteen_requests_are_held_while_a_message_waits_and_the_seventeenth_ends_the_session`, `a_credit_that_is_not_taken_leaves_one_stderr_line_and_changes_nothing`, `subscribe_and_mark_refuse_in_the_order_of_section_22_and_a_refusal_changes_nothing`, `an_instant_with_more_items_than_a_message_holds_is_split_and_only_its_last_message_carries_the_watermark`, `the_twin_s_rating_refusal_is_the_device_s_refusal_and_an_argument_refusal_is_an_error`는 원래 메시지·credit 단언을 유지하고 EOF 줄을 더했다. 변이: 기다림·닫기 뒤 장비 안전 줄 누락. `an_advance_in_steps_past_the_step_bound_is_refused_in_time_and_changes_nothing`은 큰 초과만 보던 시험에 상한 및 하나 초과를 추가했다(변이: 호스트/세계 상한 어긋남).
- `twins::the_open_answer_carries_what_each_twin_declares_and_its_one_channel`, `the_host_takes_the_events_of_every_change_instant_so_time_passes_whoever_listens`, `a_change_instant_whose_events_pass_the_bound_alone_is_refused_whoever_listens`, `a_reading_takes_the_arguments_its_parameters_declare`는 EOF의 열린 장비 줄을 더했다. `a_safe_entry_that_overflows_is_not_commanded_and_the_entries_before_it_stay_done`은 world_error 채널 reason과 EOF의 정확한 안전 줄을 검사한다. 변이: 부분 안전화 결과·이유 소실.
- `session::a_safe_plan_takes_only_the_stage_1_shape_and_safe_runs_the_stored_plan`의 delay/grace 거부 두 사례를 제거하고 faults/safety의 u64 최댓값 수용·지연 정렬로 대체했다. 새 값 수용이 계획의 기존 이름/판 검사를 우회하는 변이를 기존 나머지 단언이 계속 잡는다.
- 문서 원문→새 글: testkit 머리/12.1의 “글과 철자뿐·새 지시 대본 오류·도우미 코드 없음” → 구현 완료와 각 시험; 11절 단계 시험 → 행동 시험; 12.9에 파일 이름/파이프/기한 읽기와 시험표. sim 머리/17/28.1의 “골격·박아 둔 답” → 구현 상태; 28.2의 단계 갈래 삭제; 28.6의 계획 적용 골격 → 실제 시작; 29.2/30.4의 빈 대응 자리 → 33b 이유 표; 30.2/30.3의 이전 거부·알림 표지 제거; 30.5 두 상수 → 컴파일 연결; 31.3 본문 시험 목록, 31.4 호출 수·재부착·필드 주입 읽기. 판정 33 외에는 동작 규칙을 새로 바꾸지 않았다. 과거 단계 기록의 표지 철자도 남지 않게 설명어로 정리했다.

### S3-F1 한계·후속·리드에게 요청

- junction 도우미는 판정 25의 3대로 만들지 않았다. S3-END의 이름 붙은 틈이다. 감독 Job의 breakaway 허용 경로는 이 감독기에서 열 수 없어 미검증이다. Started의 stdout 파이프를 자손이 상속하면 OS는 바이트의 작성자 신원을 구분하지 않으며 시험에서는 뿌리가 준비 표지를 직접 쓴다.
- F1 필독이 참조하는 hbs_link.md는 아직 없다(C2b 뒤의 문서). 띄우기·사다리의 계약은 기존 RPC/엔진 계약과 계획으로 대조했고 새 link 계약을 지어 쓰지 않았다. SafeOnEof 호스팅은 N4l, 바이트 없는 벡터는 C3b e 뒤, 시뮬레이터 kick/health 뜻은 30.3절의 후속 몫이다.
- 관문 대응: Reject/OutOfLimit/NoReply/LateReply/Exit는 G1의 모든 동작 위치 결함과 G3/G5, EOF 안전화·Started는 G4, grip/linger·자원 해제는 G7, stall은 I13, 루프백은 ACC-3.9다. 실제 엔진과의 관문 조합 검증은 S3-GATE이며 F1 통과를 관문 통과로 표시하지 않는다.
- 첫 core gate는 src 단위 시험의 fixture import 위치를 layers가 거부했다. fixture import를 없애 직접 값을 만들었고 정책은 고치지 않았다. 둘째 core gate는 시험 진단 문자열이 wire 필드 철자와 겹쳐 scans에서 실패했고 진단 문자열을 바꿨다. 셋째 core gate가 통과했다. 최종 core 요약은 아래 원문이다.

### S3-F1 gate 출력

```text
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_wire

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_workspace

running 5 tests
test crates\hbs_workspace\src\ids.rs - ids::OpenRequest (line 31) - compile fail ... ok
test crates\hbs_workspace\src\completion.rs - completion::CompletionRequest (line 31) - compile fail ... ok
test crates\hbs_workspace\src\ids.rs - ids::DocumentId (line 9) - compile fail ... ok
test crates\hbs_workspace\src\ids.rs - ids::CreateRequest (line 51) - compile fail ... ok
test crates\hbs_workspace\src\navigator.rs - navigator::ViewTag (line 16) - compile fail ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.35s

   Doc-tests hbstudio

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

### S3-N4c 변경·수용 근거

- hbs_engine_client의 모든 단계 입구를 실제 Cooperative RPC 연결로 채웠다. 실행 경로를 그대로 넘기고 부모를 cwd로 쓰며 argv는 engine 하나다. 상대·부모 없는·없는 경로의 오류는 Launch 값이다. PATH 탐색, 새 스레드·타이머·자동 재실행은 없다.
- 악수·시작의 공유 future는 반환 future를 버려도 사건 소비 경로가 같은 답을 처리한다. 요청은 공개 메서드를 부를 때 대기에 들어가며 대기 중 stop/heartbeat는 독립적이다. 요청을 쓰기 전 오류와 이미 받아들인 시작의 결과 불명을 나눈다. 프로토콜·전송 끝은 한 번만 공유하고 Events가 Ended 하나 뒤 None을 낸다.
- 받은 몸의 모르는 멤버, 대상·판·실행 id·폴더 불일치는 원문과 함께 끝 원인이 된다. 유효한 Remote 오류, 모르는 거부 kind/data, 엔진의 한국어 글을 그대로 남긴다. 로컬 부호화 오류의 raw는 아직 JSON이 없어 빈 문자열이고 받은 오류의 raw는 봉투 전체다. Finished는 활성 실행을 닫고 같은 실행의 뒤 알림은 거부한다.
- 진행을 꺼내는 future가 Flow credit 하나의 쓰기 영수증을 기다린다. credit 거부·실패는 Ended의 원인이다. heartbeat는 호출한 만큼만 Flow로 쓰며 자체 타이머가 없다. close/drop은 EOF만 주고 공유 future의 소유 순환을 정리한다. stderr와 손실량은 RPC의 바이트·관측을 그대로 옮긴다.
- 문서: hbs_engine_client.md의 단계 상태·오류 갈래를 지우고 구현의 읽기와 시험표로 바꿨다. fixtures/README.md control 절에 실제 소비 상태와 client_faults.lines를 등록했다. 이 새 파일은 21줄, 판 머리 뒤 20개 이름 붙은 손 입력이며 제품 코덱으로 만들지 않았다. 기존 C2f 대화록 바이트는 보존했다. 일반 대화록의 재생 배치에만 마지막 shutdown 답 뒤 ! exit 0을 덧붙여 계약의 EOF를 발생시킨다.

| 수용 | 근거 |
|---|---|
| 1 | every_hand_transcript_matches_the_actual_client_journal: c_handshake/c_s1_boot/c_digest/c_refused/c_stop의 실제 송신 일지 전체를 유일한 control 가림 함수 뒤 손 줄과 비교 |
| 2 | 같은 대화록의 Started/NotStarted 자료·한국어 글, lost_start의 OutcomeUnknown과 재송신 없음. 잘못된 시작 답도 unknown |
| 3 | 엔진 유실·프로토콜 결함·진단/종료 시험이 원인 있는 Ended 하나와 뒤 None을 확인. 자동 재기동·재전송 경로 없음 |
| 4 | heartbeat 시험은 세 번 호출하여 정확히 세 줄, 나머지 송신은 원래 대화록. 다른 정상 대화록에는 심장박동 줄 없음 |
| 5 | 판 9와 기대 1을 보존하고 뒤 start/heartbeat가 쓰이지 않음. 모르는 대상/몸/멤버도 거절 |
| 6 | launch의 고정 LaunchSpec 코드와 일지의 # arg engine, 빈·상대·없는 경로 오류, close/drop EOF. 실제 생성은 RPC만 수행 |

### S3-N4c 시험과 잡는 변이

13개 통합 시험 통과. 기존 표면 시험 하나는 유지하고, 단계 경계를 보던 launch·private 시험을 실제 동작 시험으로 대체했다. 모든 프로세스 시험은 testkit 감독기 안에서 사건으로 진행한다. stderr 손실 및 invalid UTF-8의 생산 자체는 RPC의 기존 시험 몫이며 이 크레이트는 같은 Vec와 StderrLoss를 변환 없이 넘긴다.

| 시험 | 잡는 변이 |
|---|---|
| the_public_surface_keeps_the_model_independent_of_rpc_io (기존) | 공개 시그니처·세 시작 결과·500ms 상수 변경 |
| invalid_paths_fail_without_a_fallback_executable | 빈/상대/없는 경로를 다른 실행 파일로 대신하거나 단계 오류로 숨김 |
| replay::every_hand_transcript_matches_the_actual_client_journal | 메서드·차례·lane 소비에 따른 송신 줄·credit·거부/시작/정지 자료 소실 |
| replay::lost_start_is_unknown_and_lost_engine_is_one_event_without_retry | 유실을 NotStarted로 바꿈, 시작 재전송·자동 악수, 끝 사건 중복 |
| replay::heartbeat_is_only_explicit_and_does_not_borrow_an_outstanding_reply | 자동 heartbeat 또는 호출 누락/중복, stop 답을 기다리는 동안 heartbeat 금지 |
| replay::abandoned_reply_is_processed_by_events_and_progress_credit_is_not_automatic | 시작 future를 버리면 실행 신원을 잃음, Progress 소비 전에 credit 쓰기 또는 두 번 쓰기 |
| replay::close_and_owner_drop_deliver_eof_and_never_kill_or_restart | close가 EOF를 주지 않음, drop 뒤 공유 future 순환으로 연결 유지, 끝 원인 소실 |
| protocol::failed_handshakes_keep_the_cause_and_write_no_later_request | 다른 판·미지 대상·미지 멤버·잘못된 몸을 허용, 실패 뒤 요청 송신 |
| protocol::unknown_start_answers_are_unknown_but_remote_and_unknown_refusal_data_are_retained | 모르는 status/target/멤버를 성공으로 바꿈, Remote/거부 원문을 다른 결과로 바꿈 |
| protocol::mismatched_and_out_of_order_events_end_once_with_the_original_line | 다른 실행/대상/폴더 알림 수용, 중복 Finished 수용, 잘못된 방향·id·비JSON의 원문 버림 |
| protocol::a_protocol_fault_wakes_an_outstanding_start_as_unknown | 사건 경로의 끝을 대기 중 start에 알리지 않아 영원히 기다림 |
| protocol::local_encoding_refusal_sends_nothing_and_dropped_events_do_not_kill_the_engine | 보내기 전 잘못된 입력도 쓰거나 Events drop으로 연결을 끝냄 |
| protocol::diagnostic_bytes_are_separate_from_protocol_and_the_terminal_event | stderr를 프로토콜로 해석하거나 바이트·줄 끝을 바꿈, 진단만 남기고 끝을 지움 |

### S3-N4c 결정·남은 것

- 공개 자료 타입·프로토콜 동작을 바꾸지 않았다. 악수 전/같은 악수 재요청/동시 시작/미지 실행 stop/명시 close 뒤 요청은 NotReady의 쓰기 전 거절로 읽었다. 모르는 시작의 유효하지 않은 답은 결과 불명이고, 유효한 오류 봉투는 Remote다. 상태 poison도 숨기지 않고 원인을 가진 전송 끝으로 기록한다.
- 매니페스트·lock·정책·설계·ADR 변경, 새 의존성·설정·환경 변수 읽기·가져온 코드 없음. 장비·포트·외부 네트워크·GUI를 열지 않았다.
- 실제 hbs.exe engine과 기록 바이트/화면 연결은 N4e/G3/G5b의 몫이다. Cooperative 선택은 launch의 명시적 고정값과 RPC 종료 계약을 근거로 하며 이 클라이언트에 terminate/pid 메서드는 없다. F1/GATE의 장비 안전 관문과 혼동하지 않는다.
- 초기 시험 대기 세 건은 재생 대본 마지막의 EOF 지시 누락이었고 마지막 답 뒤 ! exit 0으로 고쳤다. 한 시험이 쓰기 영수증의 즉시 poll 완료라는 스케줄 우연을 가정해 제거했으며 실제 답과 일지로 검증한다. 테스트 모듈을 통합 대상 하나 아래로 배치했고 cfg(test)로 시험 보조 함수의 위치를 명시했다. 첫 core gate는 시험 문자열의 JSON 봉투 키를 scans에서 거부했다. 기존 variants.lines의 손 heartbeat 줄을 직접 비교하도록 고쳤고 둘째 core gate가 통과했다. gate/정책을 고치지 않았다.

### S3-N4c gate 출력

```text
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_wire

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_workspace

running 5 tests
test crates\hbs_workspace\src\ids.rs - ids::DocumentId (line 9) - compile fail ... ok
test crates\hbs_workspace\src\navigator.rs - navigator::ViewTag (line 16) - compile fail ... ok
test crates\hbs_workspace\src\ids.rs - ids::CreateRequest (line 51) - compile fail ... ok
test crates\hbs_workspace\src\completion.rs - completion::CompletionRequest (line 31) - compile fail ... ok
test crates\hbs_workspace\src\ids.rs - ids::OpenRequest (line 31) - compile fail ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.33s

   Doc-tests hbstudio

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## S3-N5b 추가 보고

### 변경 요약과 수용 기준별 근거

- `hbs_adapter`의 표지 다섯 자리와 rig의 임시 종료를 제품 서빙으로 바꿨다. IO 소유 작업자, 우선순위 제어 작업자, bounded 수신, 독립 종료 감시, receipt 감시, stderr 쓰기를 분리했다. 실제 장비·포트·네트워크는 열지 않았다.
- 수용 1: `eof_replays_saved_order_from_idle_blocked_and_grace_and_reaps_the_process`가 실제 rig 프로세스의 마지막 저장 계획, 취소·복귀·안전 항목·닫힘·끝 일지를 확인한다. 장치 호출에서 벗어나지 못해도 `an_uncancellable_callback_hits_the_process_deadline_without_overlapping_safety_io`에서 코드 72로 끝나고 안전 IO를 겹치지 않으며 거짓 end 줄이 없다.
- 수용 2: explicit safe와 EOF가 같은 `SavedPlans::execute_observed`를 쓰고, `explicit_and_eof_share_refusal_reasons_and_continue_after_the_first_failure`가 device_rejected·CR/LF 보존과 뒤 채널의 실행을 확인한다. 미저장·빈 계획·이미 닫힘은 서로 다르고 안전 동작을 지어내지 않는다.
- 수용 3: 막힌 invoke 뒤에 일반 health 요청 네 개를 놓은 실제 연결에서 safe/cancel이 먼저 섬겨지고 장치 일지의 안전 항목이 health보다 앞선다. 처리 중인 콜백을 강제로 자르지 않는다. 제어 큐 단위 시험은 뒤에 온 kick/cancel의 앞섬과 같은 종류의 FIFO를 확인한다. 로그는 출력·진단 마지막 네 칸을 쓰지 못하며 손실 없는 과부하는 독립 상실 신호다.
- 수용 4: 기한이 지난 invoke는 outcome_unknown 한 번이고 일지의 요청도 한 번이다. 모르는/완료된 cancel은 콜백을 부르지 않는다. 상실 뒤 IO가 돌아오지 않으면 전체 EOF 기한이 끝낸다.
- 수용 5: QPC/QPF 정수 변환·오류·범위와 실제 카운터 단조성, 값의 Commanded 출처와 adapter 시각 범위, 사건의 모르는 earliest·뒤로 가는 시각 거부를 시험한다. initialized의 5000/100 ms 선언도 실제 응답으로 확인한다. through를 큐 비움이나 벽시각에서 만들어내지 않는다.
- 수용 6: safe_only의 invoke/subscribe/health가 콜백 전 rejected이고 일지에 해당 호출이 없다. 모드를 바꾸는 입구는 없다.
- 수용 7: 모르는 메서드 unsupported, 손 중복 키 본문 rejected 뒤 같은 연결의 safe가 성공한다. recoverable RPC 형식 오류도 null id 오류 뒤 이어 받는 경로다.
- 수용 8: 실제 stream rig에서 credit 1로 첫 사건 하나, 추가 2로 나머지 둘, mark_seq=3을 확인한다. credit 0인 mark 대기 중 EOF도 안전화한다. 순수 자료 시험은 mark 경계 뒤 자료를 앞 mark에 포함하지 않음을 확인한다.
- 추가: 실제 터널 송수신 바이트 `00ff0d0a`가 IO를 풀고, 오류 원문도 같은 소문자 hex로 남는다. 정상 shutdown은 안전화·닫힘 뒤 답을 flush한다. unsupported kick은 응답을 지어내지 않고 코드 74와 저장 안전화로 끝난다.
- 좁은 시험은 단위 11, 통합 18(합계 29) 통과, clippy 통과다. 핵심 gate 원문은 아래에 붙인다.

### 작은 계약 변경과 설계 선택

1. 필수 `Device::validate_safe_plan(&self, &SafePlan)`을 더하고 `SavedPlans::store(&SafePlan)`를 `store(&SafePlan, &dyn Device)`로 바꿨다. 기존 DeviceOpened에는 안전 verb 선언이 없으므로 런타임이 target 이름에서 안전함을 추측할 수 없다. 구조·열린 끝점/채널·판/한도 검사가 통과한 뒤 선언 전용 콜백까지 성공해야 전체 판을 교체한다. 기본 통과 구현은 없다. 오류 원문은 `AdapterError::Device`로 유지한다. 문서 3.1과 손 `plan-validation.cases`를 함께 추가했다(판정 24.5).
2. attach의 std SyncSender를 `OutputSender::try_send`로 바꿨다. 중간 전달 스레드의 미전달 자료 때문에 mark가 앞 자료를 놓칠 수 있어, 성공이 곧 dispatch 큐에 들어감을 뜻하게 했다. 같은 잠금으로 mark 앞 자료를 떼고 뒤 자료는 다음 경계다. 손실 없는 과부하는 드라이버가 오류를 무시해도 런타임이 연결 상실로 기록한다. 문서 1과 손 `stream-barrier.cases`를 함께 추가했다. 폐기한 전달 경로는 남기지 않았다.
3. 받은 시각의 Instant는 요청 기한·회차에만 쓴다. wire 시각은 QPC 공통 원점의 Stamp뿐이다. 안전화가 진행 중일 때 EOF가 오면 공유 기한을 줄이고 기다리는 실행기를 깨운다. 각 새 항목 전에도 줄어든 기한을 확인한다. 현재 IO가 돌아오기 전에는 안전 IO를 겹치지 않는다. grace는 진행 중인 호출의 정확한 끝점·채널에만 적용한다.
4. wire에 기한이 없는 store/subscribe/close/health/kick/tunnel 콜백은 받은 때부터 실행 파일의 EOF 기한을 내부 한도로 쓴다. mark는 credit을 기다리는 동안 취소·EOF를 막지 않는다. 수치·환경 변수·사용자 설정을 더하지 않았다.
5. 본문 미지 멤버는 unsupported, 형식 오류는 rejected로 드러낸다. 실패 원문은 `received_hex=`이며 None과 빈 원문을 가른다. 상한을 넘은 원문/직렬화는 잘라 성공시키지 않고 상실이다. EOF 코드 우선순위는 계약 그대로이며 원인들을 남긴다.
6. rig 일지 문법은 문서 7과 손 `rig-journal.cases`에 적었다. 정상 반환의 end 코드는 안전 도달 판정이 아니다. 기한 종료에서는 마지막 파일 IO로 다시 막히지 않고 곧 끝내므로 end 줄이 없다. 초기 인자/새 파일 생성 실패는 stdio 전에 코드 74다.

### 새 시험마다 잡는 변이

- `integer_counter_conversion_preserves_origin_and_refuses_invalid_or_overflowing_values`: 부동소수점 반올림, 음수·주파수 0·u64 넘침을 0/상대 시계로 대체.
- `actual_counter_has_a_non_decreasing_adapter_clock_without_waiting`: 카운터 호출마다 원점을 다시 잡음 또는 시계 표지 바뀜.
- `received_bytes_keep_absent_empty_and_invalid_utf8_distinct_and_refuse_overflow`: 빈 원문 삭제, UTF-8 손실 변환, 상한 초과 절단 성공, CR/LF 줄 주입.
- `limits_refuse_zero_inverted_and_unrepresentable_deadlines`: 0/역전/Instant 덧셈 넘침 허용.
- `one_round_origin_survives_two_devices_and_a_second_request_until_explicitly_closed`: 매 safe의 지연 기준 재설정 또는 새 장비 요청 뒤 옛 기준 재사용.
- `grace_matches_only_the_active_endpoint_channel_and_delay_order_breaks_ties_by_open_then_item`: 다른/없는 채널에 grace 적용, delay 동률의 열린 순서·항목 순서 뒤집음.
- `output_handoff_has_an_atomic_mark_boundary_and_lossless_overflow_is_independent_of_ignored_errors`: mark 앞 자료가 중간 큐에 남음, 드라이버가 무시한 출력 오류를 런타임도 무시.
- `log_flood_keeps_four_output_slots_and_loss_keeps_the_first_round_and_highest_exit`: 로그가 예약 칸을 채움, 상실마다 기한·회차를 새로 잡음, 낮은 코드가 높은 코드를 덮음.
- `mark_waits_for_prior_samples_under_credit_and_excludes_later_samples`: credit 없이 event/mark 응답, 경계 뒤 자료까지 mark가 기다림, through 날조.
- `stream_rejects_clock_reversal_credit_overflow_and_pending_overflow_and_never_reuses_ids`: 역전·credit 랩·무한 pending·구독 id 재사용·빈 mark의 비영 seq.
- `pending_kick_and_cancel_overtake_normal_control_without_reordering_their_peers`: 제어의 일반 FIFO가 kick/cancel을 막거나 같은 우선순위가 뒤집힘.
- `invalid_limits_fail_before_stdio_or_device_callbacks_and_eof_watch_observes_its_signal`: InvalidLimits 전에 stdio/드라이버 접촉, EOF future 무시, 미열림 계획 저장 성공.
- `rig_setup_failure_does_not_take_stdio_or_create_a_device`: 잘못된 인자에서 서빙/장비 생성 또는 성공 종료.
- `plan_validation_is_atomic_and_uses_open_metadata_and_declared_safe_verbs`: 낮거나 같은 판·미열림 끝점/채널·미선언 safe를 받아 옛 판을 덮음.
- `plan_limits_leave_the_old_plan_and_empty_is_distinct_from_unstored`: 항목/지연/유예 한도 초과, 미저장을 빈 성공으로 대체, 다시 연 장치에 옛 판 승계.
- `same_executor_keeps_open_order_continues_after_refusal_and_never_calls_after_deadline`: 첫 실패에 뒤 항목 생략, 기한 뒤 IO, 열린 동률 순서 훼손.
- `eof_replays_saved_order_from_idle_blocked_and_grace_and_reaps_the_process`: 막힌 IO가 EOF 감시를 잠금, grace 후 취소 누락, 계획/채널 순서 또는 close/end 누락.
- `explicit_and_eof_share_refusal_reasons_and_continue_after_the_first_failure`: explicit/EOF 경로가 다르거나 장치 거절을 성공·전송 IO로 덮음.
- `absent_empty_and_closed_devices_are_distinct_and_do_not_create_safety_commands`: 미저장·빈 계획 합침, 닫힌 장치 재열기·재안전화, 장치 없는 EOF에서 계획 날조.
- `safe_only_refuses_normal_callbacks_and_unknown_or_duplicate_bodies_leave_connection_usable`: safe_only에서 일반 callback, 모르는 메서드 성공, 중복 키 마지막 값 선택, 오류 뒤 연결 조기 종료.
- `expired_call_is_unknown_once_and_eof_cancels_the_still_running_worker`: 기한 초과 성공/재시도, 원 요청 두 번, 종료 중 취소 누락.
- `stream_credit_and_mark_are_bounded_and_eof_is_independent_of_missing_credit`: credit를 항목이 아닌 다른 단위로 소비, mark 조기 응답, 0 credit에서 사건, mark 대기로 EOF 차단.
- `urgent_safe_and_cancel_pass_queued_normal_work_and_unknown_cancel_has_no_callback`: 안전 요청이 쌓인 health 뒤로 감, 끝난/모르는 호출 취소가 장비 callback을 부름.
- `tunnel_input_unblocks_device_io_and_values_keep_adapter_time_and_raw_error_bytes`: 터널 입력이 막힌 IO 뒤에서 기다림, 바이트 변형, 값 시계·출처·원문 변형.
- `an_uncancellable_callback_hits_the_process_deadline_without_overlapping_safety_io`: 무한 대기, IO 동시 실행, 미완료의 eof-safe end 거짓 보고.
- `shutdown_safes_then_closes_and_flushes_before_exit_and_failed_kick_safes_too`: shutdown 안전화 생략/답 flush 전 종료, 거절 kick 뒤 정상 연결 유지.

### 계약과 다른 점·남은 것·의존성

- 단계 관문 통과나 실장비 검증으로 세지 않는다. 실제 표준 드라이버 N5c, 적합성 N6c/N6, 프로세스 죽음 조합 GATE는 뒤 꾸러미다.
- OS stdout 파이프를 이 rig의 부모에서 강제로 끊는 전용 사례와 EOF가 이미 실행 중인 explicit safe에 겹치는 실제 장비 지연 사례는 여기서 별도 프로세스 시험하지 않았다. 전송 상실 신호·receipt 실패는 같은 상실 경로이며, RPC의 broken writer 시험과 adapter의 큐 상실/실패 kick/EOF 시험으로 연결했다. GATE의 부모 종료 조합과 N5c의 바이트 상대 시험에서 실제 결합을 더 확인해야 한다.
- 5초 기한 코드의 순수 경계와 코드 72 프로세스 종료를 확인했다. 프로세스 smoke의 외곽 대기 한도는 OS 스케줄링을 포함해 10초이며 정밀 물리 시간 보장으로 세지 않는다. 드라이버·OS가 명령을 실제로 지령했는지는 독립 적합성/실장비 증거의 몫이다.
- 보호 경로, 매니페스트, 의존성과 lock, 기존 s1/s2 기준 바이트 변경 없음. 가져온 외부 코드 없음. 새 설정·환경 변수·fallback 없음. 실장비 연결은 여전히 GATE/ON 앞에서 꺼져 있다.
- 첫 핵심 gate는 기존 F1의 `no_plan_lines_follow_numeric_open_order_beyond_nine_devices`에서 실패했다. EOF 진단 13줄의 정확한 바이트를 의도적으로 손실을 허용하는 RPC stderr 큐로 검증하던 시험이었다. 대기 중에도 생산자가 한 번에 채울 수 있다. 같은 12개 열기·응답·EOF 순서를 감독기의 원시 stdout/stderr 캡처로 바꿔 보존했고, 오류/손실을 통과로 바꾸지 않았다. 좁은 회귀 시험이 통과했다. 제품 simhost/rpc 코드는 바꾸지 않았다.

### 핵심 gate 원문 (S3-N5b)

```text
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_wire

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_workspace

running 5 tests
test crates\hbs_workspace\src\completion.rs - completion::CompletionRequest (line 31) - compile fail ... ok
test crates\hbs_workspace\src\ids.rs - ids::OpenRequest (line 31) - compile fail ... ok
test crates\hbs_workspace\src\ids.rs - ids::CreateRequest (line 51) - compile fail ... ok
test crates\hbs_workspace\src\ids.rs - ids::DocumentId (line 9) - compile fail ... ok
test crates\hbs_workspace\src\navigator.rs - navigator::ViewTag (line 16) - compile fail ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.31s

   Doc-tests hbstudio

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## S3-N9r 추가 보고

### 변경 요약과 수용 근거

- OD-76의 선택(기술 파일의 벤더 선언 → 레지스트리 색인)에 따라 조건부 N9r를 수행했다. catalog의 bind_vendor 표지를 없애고 선택·이름공간·드라이버·타입 검사, 충돌 키의 승자 없음, 정렬된 제공자 목록을 구현했다.
- 선택되지 않은 팩, 팩 id의 첫 조각과 다른 vendor, 미선언 driver, 레지스트리에 없거나 driver.implements에 없는 타입은 해당 오류다. 입력을 정렬한 뒤 검사하여 첫 오류의 순서도 선언 입력의 순서에 기대지 않는다.
- 두 팩의 같은 키, 같은 driver의 중복, 같은 팩의 다른 driver라도 서로 다른 params는 충돌이다. 같은 팩의 다른 driver가 같은 params를 주면 제공자 둘을 보존한다. 충돌 밖의 다른 키는 남는다. 기본 타입의 멤버·twin·명령·단위·팩 상태는 바뀌지 않는다.
- vendor_contract 좁은 시험 여섯 개가 통과했다. 손 제공자 줄과 실제 색인을 직접 비교한다. 레지스트리 일반 시험과 하류는 아래 핵심 gate로 검증한다.

### 작은 계약 보완과 정한 읽기

- 기존 자유 함수의 VendorSet은 레지스트리에 보관할 공개 입구가 없었다. 완성과 결합이 한 불변 값에서 읽게 `Registry::with_vendor(self, declarations) -> Result<Self, VendorError>`와 `vendors(&self) -> &VendorSet`을 추가했다(판정 24.5). with_vendor는 같은 bind_vendor를 통과한 전체 색인으로 교체하고 실패하면 일부 값을 반환하지 않는다. 문서 28절과 손 `fixtures/s3/catalog/vendor-index.lines`를 함께 뒀다.
- params 스키마의 같음은 Param의 모든 선언 필드의 같음이다. 충돌의 packs는 중복 없는 팩 id 순이며 같은 팩 안의 충돌이면 하나다. 단지 이름이 같다는 이유로 덜 엄격한 스키마를 고르지 않는다.
- 선택된 NotEnabled 팩의 정적 선언을 목록에 싣는 것은 실행 허가가 아니다. 팩 상태는 그대로이며 무장·실행의 거부는 기존 호스트 경계의 몫이다. type을 구현하지 않는 드라이버도 UndeclaredType으로 거부하며 문서에 그 범위를 밝혔다.
- 기술 파일 적재·타입 검사는 현재 plan의 N9d 표지에 기대므로 다음 N9d가 연결한다. 이는 catalog 28절과 files 40절이 정한 같은 물결의 순서다. catalog가 bench 기술 파일을 해석하거나 타입 문법을 복제하지 않았다. 아직 기존 load_registry의 답에 벤더 선언이 자동으로 붙었다고 주장하지 않는다.

### 새 시험마다 잡는 변이

- `an_empty_vendor_index_does_not_change_the_ordinary_catalogue`: 빈 입력이 표지 오류 또는 기본 레지스트리 변경을 만듦.
- `admission_requires_a_selected_pack_exact_namespace_declared_driver_and_implemented_type`: 미선택 팩, 다른 vendor, 없는 driver, implements 밖의 타입을 받아들임.
- `driver_implementation_does_not_substitute_for_a_type_missing_from_the_registry`: driver.implements의 이름만으로 없는 타입을 있다고 간주.
- `compatible_drivers_are_retained_in_canonical_order_without_adding_base_members_or_trust`: 제공자 하나를 임의 선택, 순서 뒤집힘, base/twin/commands/units/pack state 변경, 새 색인에 옛 항목을 누적. 손 줄과 직접 대조한다.
- `two_packs_duplicate_driver_and_different_parameter_schemas_have_no_winner`: 두 팩/중복 driver/서로 다른 범위에서 첫/마지막 선언을 승자로 삼음, 순서 반전으로 결과 변경.
- `conflicts_remove_only_their_exact_key_and_failed_admission_has_no_partial_registry`: 한 충돌로 다른 동작도 삭제하거나 실패한 목록 일부가 레지스트리에 남음.

### 계약과 다른 점·남은 것·의존성

- 다음 N9d가 descriptor 적재 → validate_descriptor → with_vendor → 계획/폼/완성의 연결을 닫는다. 데모 2부 실제 파일과 실행 거부는 C3b f/N6에도 이어진다. 이 커밋의 범위는 순수 색인의 구현과 불변 레지스트리 보관 입구다.
- 의존성과 lock, 보호 경로 변경 없음. 외부 코드 없음. IO·실장비·프로세스·환경 변수·설정·fallback을 추가하지 않았다. 기본 팩/기준 바이트와 다이제스트는 그대로다.

### 핵심 gate 원문 (S3-N9r)

```text
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_wire

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_workspace

running 5 tests
test crates\hbs_workspace\src\ids.rs - ids::DocumentId (line 9) - compile fail ... ok
test crates\hbs_workspace\src\ids.rs - ids::CreateRequest (line 51) - compile fail ... ok
test crates\hbs_workspace\src\ids.rs - ids::OpenRequest (line 31) - compile fail ... ok
test crates\hbs_workspace\src\navigator.rs - navigator::ViewTag (line 16) - compile fail ... ok
test crates\hbs_workspace\src\completion.rs - completion::CompletionRequest (line 31) - compile fail ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.35s

   Doc-tests hbstudio

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## S3-N9d 추가 보고

### 변경 요약과 수용 근거

- 수용 1: 기술 파일의 필수 인자·출력, 제공 그룹, 여러 구현 타입의 호환 스키마, 단위 차원과 형식, 응답 map, 채널/target 출처, 모든 위치의 안전 동작을 검사한다. 기존 relay8의 958바이트와 손 모델은 바꾸지 않았으며 open/close 두 안전 동작과 타입 자리 아홉 개를 확인했다. 세 binding 말뭉치는 기존 .diag의 위치·심각도·층·종류와 정확히 같다.
- 수용 2: 선택 팩의 벤더 선언을 적재 → 타입 검사 → RegistryParts.vendor → Registry::build의 같은 admission → 계획·폼·완성으로 연결했다. 유효한 줄은 Invoke.vendor와 인자 출처를 보존하고 vendor-action 힌트 하나를 낸다. 선언 없음·충돌·인자 오류는 원문과 거부를 남긴다. 같은 이름의 기본 동작과 쌍둥이가 있어도 시뮬레이션은 cannot-simulate다. 벤치는 그 역할에 연결한 정확한 팩·드라이버의 제공자만 받는다.
- files의 실제 적재 시험은 정확한 파일 text/digest, 신원·열기 효과·settings/target의 기술 파일 출처, 네 manifest 중복 키의 양쪽 파일 진단, 유효하지 않은 기술 파일의 드라이버 제외, settings/target의 Written/Filled/Refused/UnknownKey를 검사한다. 두 드라이버의 같은 파일과 없는 구현 타입도 검사한다. 파일 오류를 빈 스키마로 바꾸지 않는다.
- 범위 검사에서는 catalog·plan·files의 시험 739개가 통과했고, 같은 파일 제공자 시험 하나를 더한 최종 트리는 아래 핵심 gate로 확인했다. clippy도 통과했다. 제품 템플릿과 데모 2부의 파일은 계획이 정한 C3b f/N6의 몫이다.

### 작은 계약 보완과 정한 읽기

- validate_descriptor의 끝에 units: &UnitTable을 추가했다. 기존 입력에는 팩이 선언한 단위 표가 없어 vendor params의 공통 타입 문법을 해석할 수 없었다. catalog의 기존 타입/범위/기본값 해석기만 사용하고 제품 단위로 대신 세우지 않는다.
- BoundVendor.declaration 하나를 declarations 목록으로 바꿨다. 같은 팩의 호환 제공자 둘 중 하나를 임의로 고를 수 없기 때문이다. 인자는 쓴 순서 다음에 빠진 기본값의 선언 순이다. Form.vendor_sources는 (팩, 드라이버) 목록이며 일반 명령은 비었다. plan/workspace의 F10 손 폼과 새 손 vendor.driver.toml을 함께 뒀다.
- RegistryParts.vendor를 추가했고 build가 bind_vendor로 검사한다. 손으로 잘못 만든 조각은 RegistryProblem::Vendor로 원인을 남기고 확장 색인 일부를 반환하지 않는다. 기존 Registry::with_vendor와 같은 admission이며 기본 타입·명령·단위·허가 상태는 그대로다.
- load_registry_with_drivers는 기존 적재와 같은 한 구현에서 LoadedRegistry { parts, drivers }를 준다. LoadedDescriptor는 팩, driver 선언, 같은 파일 제공자가 Arc로 공유하는 정확한 text/tree/digest, 복호 모델, 타입 검사 결과를 보관하고 schema()가 실제 settings/target을 빌려준다. load_registry도 이 구현의 parts를 주므로 기존 CLI·workspace의 레지스트리 경로에 벤더 색인이 들어간다. 상세 스키마를 실제 장비 열기에 쓰는 호스트 연결은 N6/GW2가 받는다.
- 선언된 제공 그룹에 없는 멤버, 없는 필수 인자/출력, 서로 다른 스키마는 template-type이다. 같은 토큰의 같은 진단 종류는 이유를 합친 하나다. 벤더 템플릿에는 출력 선언이 없으므로 임의의 응답 필드를 짓지 않는다. 타입 문법의 범위는 기존 공백 구분 문법을 그대로 쓴다.
- sim 캡처 타입은 같은 고정 글/자리 모양의 선언된 요청 템플릿에서 얻는다. 대응 타입이 서로 다른 후보는 거부하며 이름에서 타입을 추론하지 않는다. 상태 text는 적합성 상대의 text이며 DUT 열거가 아니다. 바이트 실행과 실제 모호성은 N5c의 몫이다.
- 사전 점검에서 미제공 벤더는 기존 driver-type-mismatch에 role.vendor.action을 subject로 둔다. 기본 동작의 효과·상태 쌍·이미지 매개변수를 동작 이름만으로 물려받지 않는다. 이 계약 보완은 판정 24.5에 따라 docs/interfaces, 독립 손 입력과 보고를 함께 바꿨다.

### 새 시험마다 잡는 변이

- old_relay8_keeps_all_positions_and_typed_local_ranges_without_changing_bytes: 위치 하나만 검사하거나 원본 토큰 범위와 지역 범위를 혼합.
- unknown_members_channels_and_colliding_target_sources_are_not_inferred: 없는 멤버/채널을 추정하거나 겹친 출처에 우선순위를 줌.
- all_safe_positions_are_required_and_optional_safe_is_only_exact_text_assertion: 현재 위치만 검사, safe 문자열을 정규화, safe 없는 타입에 안전 동작 발명.
- required_inputs_outputs_dimensions_and_formats_are_checked_against_declarations: 필수 입력/출력 누락, int의 word 또는 다른 차원의 decimal 허용.
- missing_groups_incompatible_multi_type_schemas_and_bad_map_words_are_rejected: 미제공 그룹, 서로 다른 스키마, 미선언 map 낱말을 통과.
- vendor_schema_namespace_defaults_and_ranges_share_catalog_grammar: 다른 팩 접두어 또는 범위 밖 기본값을 통과.
- vendor_binding_preserves_providers_and_refuses_every_argument_failure: 제공자 하나 선택, 중복/없는/빠진 키·타입·범위를 통과하거나 기본값 미적용.
- vendor_parameters_use_the_supplied_pack_unit_table_without_product_fallback: 팩 차원의 단위를 제품 단위 표로 바꿈.
- stream_and_auxiliary_templates_have_only_their_own_declared_sources: stop의 선언 인자를 거부하거나 미선언 인자를 통과, health에 일반 읽기의 필드를 줌.
- selected_vendor_binds_once_with_a_hint_form_sources_and_no_simulated_substitute: 벤더가 unresolved에 머무름, 힌트 중복, 출처 누락, 같은 이름의 twin으로 실행.
- only_the_wired_provider_passes_even_when_other_driver_implements_the_same_type: 타입만 같으면 다른 드라이버의 벤더 동작으로 대신 실행.
- completion_uses_the_same_vendor_index_for_members_and_arguments: 완성에서 선언된 벤더가 사라지거나 잘못된 인자/삽입 글을 제공.
- unknown_conflicting_and_invalid_vendor_arguments_keep_their_written_failure: 충돌이나 인자 실패 줄이 runnable 또는 원문이 사라짐.
- the_three_binding_corpus_files_match_their_original_hand_diagnostics: 기존 세 binding 진단의 범위·종류·층·개수가 바뀜.
- loading_builds_the_vendor_index_and_retains_exact_descriptor_schema_and_provenance: 적재해도 색인이 비거나 bytes/digest/출처 유실, 실제 settings/target 검사와 계획/폼 연결 누락.
- manifest_metadata_never_overrides_descriptor_and_invalid_driver_is_unavailable: 네 키의 중복에서 한 파일 우선 또는 오류 난 드라이버가 여전히 제공됨.
- unreadable_or_untyped_descriptor_never_becomes_an_empty_valid_schema: TOML/UTF-8/구조/타입 실패를 빈 성공으로 바꾸거나 옛 relay8의 desk3 설정을 암묵 허용.
- shared_descriptor_keeps_both_providers_and_refuses_an_unavailable_implemented_type: 같은 파일의 제공자 하나를 덮어쓰거나 원문을 복제, 없는 구현 타입을 인정.
- building_loader_parts_admits_the_index_or_keeps_its_admission_error: loader 조각의 벤더가 build에서 유실되거나 잘못된 admission이 조용히 빈 성공이 됨.
- 기존 profile_column 시험은 이름을 an_undeclared_vendor_action_line_is_unresolved_and_the_plan_does_not_run으로 바꿔 선언 없는 입력의 거부를 계속 확인한다.

### 계약과 다른 점·남은 것·의존성

- 실리는 템플릿·데모 2부 파일·실제 바이트 실행·벡터 통과는 C3b/N5c/N6가 맡는다. 화면 렌더와 실장비는 이 시험의 검증이 아니다. 연결·무장 관문은 계속 꺼져 있다.
- 이전 desk3의 미선언 baud/dtr/rts는 실제 적재한 relay8 스키마에서도 UnknownKey 셋이다. 기존 설계 후보를 숨기지 않았고 design/s2 바이트·다이제스트는 고치지 않았다. 안전 표에 대한 설계 14장 수정 후보는 없다(판정 29).
- 의존성·lock·보호 경로·정책 변경 없음. 외부 코드·IO 대상·환경 변수·설정·fallback 추가 없음. hbs_plan/catalog/files의 이 몫에는 NotInThisStage가 없다. 기존 코드 명령의 NotSupportedYet는 후속 단계 계약의 거부로 남는다.

### 핵심 gate 원문 (S3-N9d)

```text
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_wire

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_workspace

running 5 tests
test crates\hbs_workspace\src\ids.rs - ids::OpenRequest (line 31) - compile fail ... ok
test crates\hbs_workspace\src\ids.rs - ids::CreateRequest (line 51) - compile fail ... ok
test crates\hbs_workspace\src\completion.rs - completion::CompletionRequest (line 31) - compile fail ... ok
test crates\hbs_workspace\src\ids.rs - ids::DocumentId (line 9) - compile fail ... ok
test crates\hbs_workspace\src\navigator.rs - navigator::ViewTag (line 16) - compile fail ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.33s

   Doc-tests hbstudio

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## S3-C2b b1 추가 보고

### 변경 요약과 수용 근거

- 계약 32b 문서와 hbs_link 골격을 만들었다. EndpointHost는 이름별 접속점, CheckedCall을 값으로 받는 invoke 하나, invoke가 없는 ControlRequest, 엔진 사다리 효과, 기한 있는 받기 표면이다. 모든 IO 본문은 계획대로 NotInThisStage이고 기존 CLI 경로·기준 바이트는 손대지 않았다.
- 계약 34c의 Vector/VectorStep, ConformanceKey/Report/StepFailure, 판정·복호·적합성 세션 골격과 문서를 만들었다. 검증 수준은 기존 record::VerificationLevel을 재사용하여 둘째 수준 타입을 발명하지 않았다. 표면 시험 3개와 컴파일 거부 시험 4개가 통과했고 clippy도 통과했다.
- ENDPOINTS_MAX=16, STREAM_BUDGET=8, STREAM_CREDIT=1, RECEIVE_RESERVE=8과 관계를 컴파일 때 단언한다. SafeOnEof, 띄우기 전 허가, credit 거부 두 갈래, 보내는 것이 없는 역할, 사다리 한 자리의 terminate, 기록부/잠금의 CLI 책임을 문서에 실었다.

### 정한 이름과 읽기

- 엔진 장비 포트는 기존 Effect::Call / Input::Reply이며 둘째 엔진 trait이나 실행기를 만들지 않는다. Host의 Ticket은 대응 번호이고 권한이 아니다. AdapterAdmission은 현재 다이제스트의 호스트 판정을 전달하는 값이며 팩 저장 상태의 새 판정기가 아니다.
- 적합성 수준 이름 CapabilityLevel은 기존 VerificationLevel의 공개 별칭이다. UI 문구는 선언됨 / 자기 시뮬레이션과 일치, Verdict의 내부 철자는 passed / failed다. 원문 실패 바이트와 0부터 세는 단계, 팩 id·판·digest·driver를 함께 보관한다. 벡터 Invoke는 읽기/동작을 명시하며 안전 계획은 명시한 항목을 받는다. 구체 문법과 제품 자료는 C3b e/f다.
- 비공개 TunnelCall은 외부 이름·생성자가 없고 ConformanceSession 입력에도 주소가 없다. fixtures 뒤의 practice는 시뮬레이터·대본 상대·메모리·터널과 EndpointRole만 받아 공통 허가 검사를 건너뛰지 않도록 계약을 정했다. 제품 의존은 fixtures를 켜지 않는다.
- 공유한 템플릿 문법 파서의 한계는 L-CONF-PARSER로 이름 붙였다. 상대는 드라이버 인코더/응답 파서를 부르지 않고 제품 손 바이트 기대값으로 보완한다. 적합성 통과는 실장비 검증이 아니다.

### 새 시험마다 잡는 변이

- hosting_contract_has_no_executable_body_before_the_wave: 골격 launch/control/safety/receive가 성공하거나 프로세스를 여는 변이.
- only_the_two_stage_three_levels_and_verdict_words_are_exposed: 단계 밖 검증 수준 추가, 고정 문구/판정 철자 변경, 복호 골격의 빈 성공.
- conformance_and_practice_stubs_cannot_launch_or_grant_a_level: 빈 벡터에 통과 부여, 적합성/연습 골격의 실행 성공.
- lib compile_fail: raw wire Invoke를 CheckedCall 대신 받는 입구 추가.
- conformance 첫 compile_fail: TunnelCall의 외부 공개.
- conformance 둘째 compile_fail: 주소를 ConformanceSession::open에 직접 받는 표면.
- fixtures compile_fail: PracticeEndpoint에 주소 생성자 추가.
- 상한 관계는 시험 대신 컴파일 상수 단언이다. 손 기준은 계획 b1대로 새로 만들지 않았다.

### 계약과 다른 점·남은 것·의존성

- N4l이 호스팅 본문과 CLI의 기존 받기/응답 대응을 옮기고 단계 표지를 지운다. N6c가 복호/판정/[sim] 상대/적합성 실행 표지를 지운다. b1은 연결·무장 관문이나 실장비를 검증하지 않는다.
- 기존 CLI와 1·2단계 fixture, 의존성·lock·보호 경로·정책 변경 없음. 외부 코드·새 환경 읽기·설정·fallback 없음. 주도 세션의 invoke 경로 훑기는 계획대로 N4l 병합 때 필요하다.

### 핵심 gate 원문 (S3-C2b b1)


```text
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_wire

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_workspace

running 5 tests
test crates\hbs_workspace\src\navigator.rs - navigator::ViewTag (line 16) - compile fail ... ok
test crates\hbs_workspace\src\completion.rs - completion::CompletionRequest (line 31) - compile fail ... ok
test crates\hbs_workspace\src\ids.rs - ids::CreateRequest (line 51) - compile fail ... ok
test crates\hbs_workspace\src\ids.rs - ids::DocumentId (line 9) - compile fail ... ok
test crates\hbs_workspace\src\ids.rs - ids::OpenRequest (line 31) - compile fail ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.30s

   Doc-tests hbstudio

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## S3-C2b b2 추가 보고

### 변경 요약과 수용 근거

- 계약 52를 hbs_cli.md 22절에 추가했다. Command의 engine/pack/probe/safe 요청, RunRequest의 이미지 대체·검증 요구·사슬 기대, 명령별 종료 코드, 설치 옆 driver_std/templates 접근자와 함수 골격을 만들었다.
- parse_args의 박아 둔 답과 기존 프로세스 기대는 그대로다. 기존 RunRequest 리터럴만 images=[]/require=None/expected=None으로 맞췄다. 새 옵션을 라이브러리 run에 직접 주면 단계 오류로 거부하며 조용히 무시하지 않는다. Bench 대상이나 벤치 세션 생성자는 없다.
- UsageError::SafetyGate와 CliError::SafetyGate, 고정 문구 hbs: <선택>: 쓸 수 없음(안전 관문 전), 종료 2를 단계 오류와 별도로 두었다. 새 함수는 NotInThisStage이며 팩/벤치 경로·확인 stdin·저장·프로세스를 읽거나 쓰지 않는다.
- 표면 시험 4개와 main의 글 표 시험 1개를 추가했다. 직접 실행한 표면 4개와 clippy가 통과했고, 기존 시험 전체와 main 시험은 아래 핵심 gate가 확인했다.

### 정한 이름과 읽기

- RunExpectations는 leaf부터의 모든 ExpectedInput(path, 필수 digest)과 합친 input_digest다. 입력 사슬의 개수·경로·차례와 파일별 바이트를 모두 확인하는 N4e 표면이다. 기존 leaf만의 InputRef와 혼동하지 않는다.
- engine은 rpc가 소유한 (Server, Events)를 받는 한 입구다. 명령 함수는 StoreRoot를 명시적으로 받아 제품 저장 위치를 시험 설정으로 바꾸지 않는다. Install은 hbs.exe 옆 두 경로만 만들고 PATH/환경 변수/대체 위치를 찾지 않는다.
- EngineCode는 정상 제어 종료 0/오류 2다. 개별 run의 결과는 finished와 기록에 있고 engine 프로세스의 종료로 다시 판정하지 않는다. 나머지 코드는 OD-54 표 그대로다.
- 검증 요구는 Verified 하나이며 자기 시뮬레이션 일치로 만족하지 않는다. 코드 어댑터 pack test는 허용 상태와 무관한 3단계 거부다. 탐침은 신원/원문을 보여도 수준을 올리거나 저장하지 않는다.
- 제어 대응은 앞서 고정된 wire 25절을 따른다. 계획 초안의 안전 상태로와 c_safe는 판정 5절 및 S3-C2a 지시에서 빠졌다. 실행 중 engine.shutdown은 busy이며 정지의 대신이 아니다. 새 제어 메시지를 만들지 않았다.
- 새 적재 오류는 저장소·링크·제어·팩·코드 팩 거부·사슬/합친 digest의 원인을 보존한다. 큰 저장소 오류만 Box로 보관하여 기존 호스트 오류 전체의 크기를 늘리지 않는다. clippy 허용을 더하지 않았다.

### 새 시험마다 잡는 변이

- stage_three_exit_codes_and_gate_refusals_keep_the_table: 명령별 1/2/4 혼합 또는 관문 전 거부를 단계 표지 글로 바꿈.
- new_command_bodies_stop_before_reading_paths_or_confirmation: 골격이 경로/확인 줄을 읽거나 성공을 반환, 잘못된 단계 문구 출력.
- direct_run_options_cannot_be_silently_ignored_by_the_old_host: 이미지/검증 요구/기대 사슬을 무시하고 기존 run을 진행.
- new_install_paths_are_beside_the_executable_even_when_nothing_exists: 제품 실행 파일/템플릿을 다른 자리나 검색으로 찾음.
- main::stage_three_usage_words_do_not_turn_the_safety_gate_into_a_stage_stub: UsageError의 새 갈래를 잘못된 한국어 글로 대응.

### 계약과 다른 점·남은 것·의존성

- N4e는 engine·콘솔 주입/설치·제어 입력 검사, N6는 팩/탐침/안전/이미지/검증 요구의 본문과 parser 거부를 바꾼다. S3-ON만 장비 대상과 벤치 세션을 더하고 관문 거부를 거둔다. 새 NotInThisStage는 그때 지울 골격이며 S3-X 전체는 진행 중이다.
- 실제 콘솔/절전/USB 계기는 자동 시험의 검증이 아니다. 제품 설정·환경 변수·의존성·lock·보호 경로·동결 fixture 변경 없음. 외부 코드나 장비를 사용하지 않았다.

### 핵심 gate 원문 (S3-C2b b2)


```text
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_wire

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_workspace

running 5 tests
test crates\hbs_workspace\src\completion.rs - completion::CompletionRequest (line 31) - compile fail ... ok
test crates\hbs_workspace\src\ids.rs - ids::DocumentId (line 9) - compile fail ... ok
test crates\hbs_workspace\src\ids.rs - ids::CreateRequest (line 51) - compile fail ... ok
test crates\hbs_workspace\src\ids.rs - ids::OpenRequest (line 31) - compile fail ... ok
test crates\hbs_workspace\src\navigator.rs - navigator::ViewTag (line 16) - compile fail ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.31s

   Doc-tests hbstudio

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## S3-N4l 추가 보고

### 변경과 수용 근거

- CLI의 연결·수신·응답 판정을 hbs_link로 옮겼다. CLI에는 타입 선언을 값으로 투영하는 코드와 얇은 재수출만 남는다. 모든 CLI 소스를 훑는 시험은 연결 생성, raw invoke, CheckedCall 분해와 직접 요청을 금지한다. 기존 CLI 통합 시험의 기록·대화록·출력 기대를 유지했다.
- 접속점마다 RPC 연결을 소유하는 스레드와 독립 Urgent/Kick/Flow/Normal 유한 큐를 둔다. 16개 상한, 같은 이름 거부, ProductUnverified/NotAllowed의 띄우기 전 거부, reserve=8의 컴파일 단언을 구현했다. EndpointHost는 한 접속점의 답을 기다리는 동안 다른 접속점의 제어를 처리한다.
- 모든 연결의 argv/cwd/ExplicitOnly 환경/SafeOnEof는 한 생성 경로다. 연결 drop은 EOF를 전하며 강제 종료하지 않는다. terminate 호출은 EndAdapter 처리 한 자리다. 강제 종료 확인 후 같은 초기화·열기 자료로 한 번만 safe_only 재시작한다. 보고된 신원과 끝점·정격·그룹이 다르면 거부하고, 성공 뒤 가드를 지난 SafeConfirm 읽기와 안전 제어만 허용한다. 성공·실패 모두 받은 진단을 보존한다.
- 살아 있는 송신 큐 거부는 접속점 이름과 Unresponsive, 닫힌 연결의 거부는 실제 stdout_closed 등의 끝 이유를 낸다. RecordFailed와 Journal 효과 전달도 타입으로 연결했다. 엔진 사다리·저장소를 실제 호스트와 함께 돌려 일지·기록까지 대조하는 R-4 통합 몫은 다음 N4e/GATE에서 닫는다. 이 행이 제품 무장이나 벤치 연결을 열지는 않는다.
- 새 단위·통합 시험: link 19+9개, wire 214개, 링크 compile-fail 4개, CLI 재시작 2개 통과. CLI 기존 통합 시험 175개와 라이브러리 94개도 통과했다. 최종 핵심 gate가 전체 선택 크레이트를 다시 검사한다.

### 작은 계약 변경과 이유

- hbs_link는 catalog에 의존하지 않으므로 TypeDeclaration/ReadingDeclaration의 작은 값 표면을 정했다. 새 의존성은 없다. 불충분한 연습 입력을 Simulator의 종류·digest·경로, Tunnel의 팩·manifest 경로로 보완하여 실제 argv를 만들 수 있게 했다. ScriptedPeer는 testkit의 정해진 대본·일지 이름을 검사한다. Memory는 통신 성공을 꾸미지 않고 Closed로 답한다.
- 묶음 B 한계 3: ReceivedEvent의 메시지 수준 모르는 멤버를 UnknownMember(path, raw)로 받아 StreamBatch와 StreamEvent까지 보존한다. 항목과 워터마크는 Raw 그대로이고 증거가 아니다. 원문 이스케이프·중첩·순서를 손 값으로 검증하며 기존 동결 바이트는 변경하지 않았다.
- TestSignal은 감독 아래 프로세스 시험용 Windows 사건 장벽이다. 준비→EOF→해제→완료를 사건으로 확인하여 sleep이나 실제 입력 합성 없이 drop 뒤 자식이 살아서 자기 작업을 끝내는 것을 본다. 파일·환경 설정은 늘리지 않았다.
- reserve=8에서는 폭주 중 stderr 전부가 계수된 손실일 수 있으므로 옛 폭주 시험의 ‘stderr 일부는 반드시 보인다’ 가정을 제거했다. 대신 독립 원문 stderr 시험을 두었고 폭주의 전체 바이트·메시지 계수와 손실 진단 단언은 유지했다.

### 새 시험이 잡는 변이

- admission_is_refused_before_an_executable_or_directory_is_touched: 미허용 팩의 실행 파일을 먼저 여는 변이.
- practice_has_the_same_admission_and_seventeenth_endpoint_boundary: 연습에서 허가·16개 상한·중복 이름 검사를 생략하는 변이.
- a_silent_endpoint_does_not_block_control_and_every_frame_is_sent_once: 침묵 접속점이 다른 접속점의 cancel/kick/health/safe를 막거나 요청을 재전송하는 변이.
- argv_cwd_explicit_environment_and_drop_eof_use_the_common_host: argv를 셸로 조립, 환경 상속, 다른 cwd, drop 때 kill하는 변이.
- a_credit_on_closed_input_preserves_the_actual_stdout_end_reason: 닫힌 연결을 일반 큐 포화로 바꾸는 변이.
- urgent_kick_flow_and_normal_have_independent_bounds_and_priority / an_accepted_end_refuses_further_work_before_the_rpc_queue: 칸 공유·우선순위 역전·상한 초과·종료 수락 뒤 추가 송신 변이.
- protocol_control_uses_exactly_its_reserved_lane: cancel/safe·kick·credit/health의 칸을 바꾸는 변이.
- a_live_queue_refusal_names_the_unresponsive_endpoint / record_failure_and_journal_work_reach_the_engine_host_without_io: 포화·기록 실패·저널 효과를 말없이 버리거나 다른 접속점/시각으로 주는 변이.
- one_safe_only_restart_reopens_the_same_device_and_uses_its_new_remote_id / another_reported_identity_refuses_restart_without_storing_or_safing: normal 모드 재열기, 이전 원격 id 재사용, 둘째 재시작, 신원 불일치 뒤 안전 요청, 실패 때 앞 진단 유실 변이.
- unknown_message_metadata_keeps_order_escapes_and_nested_bytes / watermark 프로세스 시험: 모르는 멤버의 이름·값을 버리거나 정규화, 그 워터마크를 증거로 삼는 변이.
- identity_is_an_ordered_string_object_or_an_explicit_error: 신원 값을 추측해 문자열로 바꾸거나 겹친 키를 받는 변이.
- 독립 raw stderr 시험: stderr의 비 UTF-8 바이트를 바꾸거나 손실 없이도 drop으로 세는 변이.

### 남은 것·의존성

적합성 본문은 N6c, 실제 엔진 제어·콘솔·흐르는 접기·기록 실패/사다리 통합은 N4e, 제품 벤치 연결은 GATE/ON이다. 실제 장비·포트·GUI·소유자 OS 사건은 사용하지 않았다. 매니페스트·lock·도구·정책 변경과 외부 코드 반입은 없다.

### N4l gate 출력


```text
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_wire

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_workspace

running 5 tests
test crates\hbs_workspace\src\ids.rs - ids::CreateRequest (line 51) - compile fail ... ok
test crates\hbs_workspace\src\navigator.rs - navigator::ViewTag (line 16) - compile fail ... ok
test crates\hbs_workspace\src\ids.rs - ids::OpenRequest (line 31) - compile fail ... ok
test crates\hbs_workspace\src\ids.rs - ids::DocumentId (line 9) - compile fail ... ok
test crates\hbs_workspace\src\completion.rs - completion::CompletionRequest (line 31) - compile fail ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.34s

   Doc-tests hbstudio

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## S3-N4e — 엔진 제어·콘솔 안전화·기록 실패

### 변경과 수용 근거

- 부록 2 N4e 1~2: 실제 hbs.exe engine과 hbs-sim.exe가 c_handshake/c_s1_boot/c_digest/c_refused 기준 대화와 s1_boot 기준 기록을 가림 뒤 그대로 낸다. run.start와 명령줄 run은 같은 적재·계획·엔진·기록 경로다. 기록 접기는 show와 finished 모두 흐르는 fold_run이다.
- 3: 전체 leaf-first 프로필 사슬의 경로·개별 digest·묶음 digest를 폴더 생성 전에 확인한다. 불일치는 not_started와 무출력 폴더, 생성 뒤 정적 거부는 started와 기록의 종료 2다. run.jsonl 열기가 실패해도 폴더를 이미 만들었다면 started와 미완 finished다.
- 4~6: 실행 worker와 제어 owner를 분리했다. 준비 직후 EOF, 진행 중 EOF, 3초 심장박동 만료, 실제 읽지 않는 stdout 파이프의 출력 포화가 안전 입력으로 들어간다. held peer 일지는 cancel 뒤 safe와 확인 읽기, 닫기를 확인한다. 기록에는 원인·끝 상태·꼬리가 있다. 심장박동 시험 하나만 실제 시간 한도를 기다린다.
- 7: 같은 호스트 함수에 주입한 Interrupt/Break는 Stop과 같은 기록이고 Close는 일반 teardown 없이 안전 순서만 기록한다. 응답 처리 중 stderr가 전달한 콘솔 사건도 다음 호출 전에 처리한다. ConsoleGuard는 Windows 콘솔·전원 알림을 등록하고 OS callback에서 같은 입력을 만든다.
- 8~9: engine의 단계 표지를 없앴다. 실제 hbs_engine_client가 실제 엔진·시뮬레이터로 started/progress/finished(0, complete)를 받고 기준 기록의 꼬리를 확인한다. 진행은 첫 위치 하나와 최신 위치 하나, credit 상한 1이며 결과를 대신하지 않는다.
- OD-90 추가: 무장된 연습 세션에 Suspend를 넣어 무장 풀림과 안전 요청을 확인하고 가짜 PowerPort 일지로 무장 때만 절전 차단을 요청하고 해제함을 확인한다.
- 기록 쓰기/첨부 실패를 SafetyInput::RecordFailed로 보내며 실패 뒤 추가 기록은 멈춘다. 원래 오류와 실제 미확인 채널을 보존하고 이미 보낸 호출 취소·저장 안전 계획·확인 읽기를 진행한다. 아직 보내지 않은 호출은 소비만 하고 바이트를 쓰지 않는다.
- 검증: n4e-suite-1에서 CLI 99 library + 5 binary + 186 integration, engine_client 14, testkit 20 library + 47 integration 통과. 최종 n4e-gate-5는 전체 core 검사·clippy·시험 통과다. 앞 gate의 fixture 자리·전송 필드 문자열·format 지적은 소스를 고쳤고 정책은 고치지 않았다.

### 설계 결정·작은 계약 변경

- Link::cancel/next_or/discard: 취소는 Flow, 기다리는 요청의 원래 기한을 유지한 채 제어 입력/깨움으로 선점, 실패 뒤 미송신 CheckedCall은 안전하게 소비한다. raw invoke 입구를 추가하지 않는다.
- EngineDiagnostics는 별도 stderr writer와 16개의 256 KiB 상한 큐로 엔진 제어 owner가 OS stderr에 막히지 않게 한다. 종료 flush도 5초 상한이다. 라이브러리 engine의 Write는 호출자가 비차단 writer 또는 메모리 writer를 제공한다.
- testkit::run_unread_stdout은 기존 Job 감독기 아래 stdout을 실제로 읽지 않고 stdin을 프로세스 종료까지 유지한다. 가짜 큐 오류로 바꾸지 않고 출력 포화와 안전화를 시험한다.
- cancel_capture/unknown_padded/cancel_safe_sim/stop_safe_sim은 손으로 적은 전송 기준이다. 이전 S2 기록·대화 기준 바이트는 그대로다.

### 새 시험이 잡는 변이

- handshake_alone_matches_the_hand_transcript / real_engine_and_simulator_match_the_control_and_record_references: 악수·시작·진행·끝 봉투 불일치와 공통 run 경로를 우회해 기록이 달라지는 변이.
- a_digest_mismatch_returns_the_hand_refusal_without_a_run_folder / expected_inputs_cover_each_profile_in_leaf_first_order_and_the_bundle: 검증 전에 폴더 생성, 부모 digest·사슬 순서·묶음 digest·빠진 테스트 digest 무시 변이.
- a_static_refusal_starts_a_record_without_progress_and_folds_exit_two: 생성 뒤 거부를 not_started로 바꾸거나 기록 없이 진행/종료 성공을 만드는 변이.
- stop_of_a_held_exchange_matches_the_hand_control_transcript: 장비 응답을 기다리느라 Stop을 받지 못하거나 잘못된 순서/끝 코드 변이.
- eof_during_an_energized_exchange_safes_and_records_the_end_and_tail / eof_immediately_after_start_still_finishes_the_created_record: 활성/준비 중 EOF를 버려 safe·끝 상태·꼬리가 빠지는 변이.
- a_missing_heartbeat_safes_with_its_own_recorded_reason: 심장박동 만료를 무시하거나 EOF 이유로 기록하는 변이.
- an_unread_control_pipe_cannot_block_the_run_safety_worker: 출력 포화가 worker까지 막거나 output_failed를 기록하지 않는 변이.
- injected_interrupt_matches_stop_and_close_uses_only_safety: 콘솔 중단과 정지의 의미가 갈라짐, Close 때 일반 teardown 실행, 응답과 동시에 온 사건을 다음 호출 뒤로 미루는 변이.
- injected_suspend_disarms_the_rehearsal_and_releases_its_power_request / a_failed_power_request_is_not_remembered_as_success: 절전 입력 무시, 미무장 중 절전 차단, 해제 누락, 실패한 전원 요청을 성공으로 기억하는 변이.
- a_blocked_os_writer_leaves_bounded_nonblocking_admission: stderr 정체가 제어 owner를 막거나 큐가 무제한으로 자라는 변이.
- real_client_runs_boot_through_the_real_engine_and_simulator: 재생 peer에서만 맞는 제어 계약과 실제 기록 없이 complete를 내는 변이.
- 기존 기록 실패/캡처 실패 시험은 취소·확인 읽기를 포함한 현재 안전 계약으로 바꿨다. 추가 바이트·누락·기록 재개를 손 일지와 실패 종료 4가 잡는다.

### 남은 것·한계·의존성

- R4의 여러 접속점 연습 호스트와 PC 통전 일지·기록의 통합은 GATE에 남긴다. 이 행의 단일 시뮬레이터 기록 실패/안전화 통합으로 그것을 대신 닫지 않는다.
- 실제 Ctrl+C/Close/로그오프/종료/절전 알림 전달과 Windows 전원 정책은 소유자 확인 필요다. 자동 시험은 OS 사건을 합성하지 않는다. 실제 장비·COM·HID·DLL·네트워크·GUI를 사용하지 않았다.
- 매니페스트·lock·도구·정책 변경과 외부 코드 반입은 없다. 제품 벤치 연결과 무장은 계속 GATE/ON 경계다.

### N4e gate 출력

```text
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_wire

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_workspace

running 5 tests
test crates\hbs_workspace\src\navigator.rs - navigator::ViewTag (line 16) - compile fail ... ok
test crates\hbs_workspace\src\completion.rs - completion::CompletionRequest (line 31) - compile fail ... ok
test crates\hbs_workspace\src\ids.rs - ids::OpenRequest (line 31) - compile fail ... ok
test crates\hbs_workspace\src\ids.rs - ids::CreateRequest (line 51) - compile fail ... ok
test crates\hbs_workspace\src\ids.rs - ids::DocumentId (line 9) - compile fail ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.33s

   Doc-tests hbstudio

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## S3-C3b e — 적합성 벡터와 실리는 템플릿

### 변경 요약과 수용 근거

- 계약 행 e / OD-72·73·74: 공통 선언·버전 거부·명시 안전화·EOF 세 경우와 supply/relay 손 바이트 벡터를 제품 데이터에 두었다. 벡터의 타입·인자·순서·출처·필수 안전 묶음을 엄격하게 읽으며 잘못된 파일은 빈 성공으로 바꾸지 않는다. 선언에서 차례를 짓고 독립 hbs-sim 쌍둥이와 대조하는 실행은 N6c의 몫이다.
- SCPI 전원, ASCII 릴레이, 16진 릴레이, Modbus RTU 릴레이 네 템플릿은 모두 `템플릿(미검증)`이다. SCPI-99 및 Modbus 공식 규격의 절과 링크를 파일에 적고, 표준 명령·기능·CRC와 지은 채널·코일 대응·통신 설정·명령을 구별했다. 실제 장비 검증은 없다. 제품 발견 자리 밖의 templates에 둬 std와 기존 레지스트리 다이제스트를 보존했다.
- 문법이 깨진 팩과 타입 검사는 통과하지만 close를 open으로 만드는 잘못된 sim 팩, 파일 16개 및 팩 4개의 독립 SHA-256 기준을 추가했다. N6c/N6가 실제 실패를 실행한다. CRC 손 기대값은 공식 알고리즘의 별도 계산으로 확인했고 제품 코덱으로 생성하지 않았다.
- hbs_bench/plan/files/link/cli 시험과 clippy, 전체 core gate가 통과했다. 기존 S2 relay8 손 fixture와 기술 파일 바이트는 보존했다.

### 작은 계약 변경과 설계 이유

- 판정 24.5: 바이너리 응답 enum은 정확한 폭의 명시적 hex map으로만 읽는다. ordinal을 추론하지 않는다. sim의 역 map도 폭과 대소문자 충돌을 검사한다.
- sim set의 `{ capture = "이름" }`는 요청 캡처를 상태에 대입하고 문자열 리터럴은 그대로 둔다. 조건부 응답 `reply_cases`는 선언된 Text 상태의 정확한 분기로만 답한다. 일반 reply/map과 함께 쓰지 못하며 없는 분기는 실패다. 분기 템플릿도 이름 검사와 256개 상한에 포함한다. 이 두 보완으로 전원의 설정값·출력 상태와 바이너리 릴레이를 표현한다. 실행 본문은 N6c이다.
- 문서와 기준 파일을 함께 고쳤다. 의존성·lock·보호 경로 변경은 없다. 외부 소스 코드를 가져오지 않았다.

### 새 시험이 잡는 변이

- link decoding: 타입·순서·바이트 출처나 필수 EOF 묶음 누락. malformed/bounds: 모르는 줄·CR·마지막 LF 누락·중복·상한을 조용히 허용/잘라내기. typed arguments: int/bool/bytes/address 또는 안전 계획 rev/채널/지연/유예의 변형.
- cli template collection: 미검증 표지 누락·타입 오류·없는 멤버 벡터. binary map: map 누락·폭/진법 오류·대소문자 키 충돌. explicit captures: 리터럴 중괄호를 암묵적으로 확장하거나 없는 캡처/잘못된 상태 종류를 허용. reply branches: 없는 캡처·reply/map 충돌·모르는 키·분기 257개를 허용. refusal separation: 문법 실패를 받거나 의미가 틀린 sim을 구조 실패로 바꾸기. digest collection: 파일 누락·줄바꿈·바이트·팩 목록·다이제스트 불일치.

### 남은 것과 리드 요청

- N6c가 바이트 상대·셋째 쌍둥이·선언 벡터 실행과 안전/EOF 관찰을 구현하고 N6가 CLI와 기록에 연결한다. C3b f의 데모 2부가 다음이다. 설계 문서 수정 요청과 새 의존성 요청은 없다.

### gate 출력

```text
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_wire

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_workspace

running 5 tests
test crates\hbs_workspace\src\ids.rs - ids::CreateRequest (line 51) - compile fail ... ok
test crates\hbs_workspace\src\completion.rs - completion::CompletionRequest (line 31) - compile fail ... ok
test crates\hbs_workspace\src\navigator.rs - navigator::ViewTag (line 16) - compile fail ... ok
test crates\hbs_workspace\src\ids.rs - ids::OpenRequest (line 31) - compile fail ... ok
test crates\hbs_workspace\src\ids.rs - ids::DocumentId (line 9) - compile fail ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.33s

   Doc-tests hbstudio

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## S3-C3b f — 데모 2부

### 변경 요약과 수용 근거

- adapter 1.5의 1·3~6 / OD-78: s3/demo의 0.2.0 프로젝트와 네 파일 팩, 지은 ASCII 기술 파일, 안전 stop, 명시 sim, 벤더 demo.indicator, 사건 alarm 구독을 추가했다. 타입·명령·DUT·모델·테스트는 s2의 같은 바이트다. serial/tcp 선언만 있으며 이 행에서는 포트를 열지 않았다.
- 사용자 자리 0.1.0의 세 파일과 0.2.0의 네 파일은 각각 프로젝트 팩의 정확한 사본이다. =0.1.0 선택, 같은 바이트의 두 places 병합, 임시 사본의 기술 파일 주석만 바꿔 어느 쪽도 고르지 않는 충돌을 시험했다.
- PC 신뢰 판 1의 프로젝트 자리 한 건 손 기록과 trust_demo_v2를 추가했다. 허용한 정확한 해시만 Enabled, 실제 임시 기술 파일을 바꾸면 Changed, 사용자 자리의 같은 해시는 NotEnabled임을 확인했다.
- 별도 .NET SHA-256으로 파일 아홉·팩·레지스트리·실행 입력 블록을 적고 제품 digest와 대조했다. 새 팩 af8f0d56880cf731fc209d50dea50db96a6d910ff1eb2d4b9eddd9d2bcc14f9d, 레지스트리 2d0e15924852a33722af1a1f75c30ccaefa773a3ae776605d3b83b6e4b96d4ca다. std와 s2 기준은 변경하지 않았다.
- bench의 매니페스트·프로젝트·전체 descriptor 손 값, catalog의 팩·레지스트리·벤더 손 선언을 추가했다. 템플릿 조각과 형식은 직접 썼고 파서가 기대값을 만들지 않는다. 새 기록은 머리의 판/해시만 바꾸고 본문 41줄을 유지한다. 묶음 C 손 세션은 실제 실행 전 기준이며 ID?·SPEED 1200·START·STOP 바이트를 독립 리터럴로 대조한다.
- 새 시험 8개, 관련 all-targets/all-features clippy, 전체 core gate PASS. 수용 2의 실제 적합성은 N6c/N6, 루프백은 N5c, 창 없는 새 기록 실행은 N6가 닫는다.

### 작은 계약 변경과 설계 이유

- 판정 24.5: descriptor stream은 명시 stream 또는 class=event 읽기의 인자·필드·그룹을 따른다. 기존 엔진의 사건 읽기 구독 계약과 맞추며 1부 타입 바이트를 보존한다. level/없는 필드/미제공 그룹을 허용하지 않는다.
- 문서와 손 기준이 장비 d1부터, 끝점 implements 순서 ep1부터, 채널 없는 타입의 채널은 끝점 id라는 철자를 정한다. 정격은 선언하지 않았으므로 빈 목록이며 타입 쌍둥이의 정격을 장비로 옮기지 않는다. serial 상수는 serial에서만 쓰고 TCP·터널은 제어선 관측을 만들지 않는다.
- alarm의 sim 응답은 구독 때 형식만 확인하는 한 사건이다. 타입 쌍둥이에는 alarm 값이 없고 DUT 모델의 조건부 200 ms 경보는 별개다. 실장비·시리얼 타이밍 미검증이다. 벤치 파일과 실행은 없다.

### 새 시험이 잡는 변이

- hand_values: 타입/명령 바이트 변경, 매니페스트 파일 누락, descriptor의 템플릿·범위·형식 변형. descriptor_stream: level을 event로 취급하거나 없는 필드·미제공 그룹을 허용.
- loaded_registry: 드라이버/벤더 적재 누락, 잘못된 레지스트리·팩 해시. user_copies: 최고 판 선택, 사본 바이트 변형, 중복 팩을 충돌로 취급하거나 실제 충돌에서 하나를 선택.
- independent_digest_blocks: 파일/블록 누락·줄바꿈·SHA 변경. hand_admission: 해시 변경 뒤 허용 유지 또는 다른 자리의 허용 상속.
- new_reference_header: 기존 본문 변경, 판/해시 미변경, 입력 해시 오류, 기록 코덱의 정보 손실. hand_conformance_transcript: 잘못된 요청/답 꼴·순서·미응답, ID?/설정/시작/안전 바이트 변형.

### 남은 것과 리드 요청

- 실제 드라이버 및 루프백 N5c, 독립 적합성 N6c, CLI와 demo_fan 기록 실행 N6를 계속한다. 의존성·lock·보호 경로 변경과 설계 문서 수정 요청은 없다. 외부 소스를 가져오지 않았다.

### gate 출력

```text
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_wire

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_workspace

running 5 tests
test crates\hbs_workspace\src\ids.rs - ids::CreateRequest (line 51) - compile fail ... ok
test crates\hbs_workspace\src\ids.rs - ids::DocumentId (line 9) - compile fail ... ok
test crates\hbs_workspace\src\completion.rs - completion::CompletionRequest (line 31) - compile fail ... ok
test crates\hbs_workspace\src\navigator.rs - navigator::ViewTag (line 16) - compile fail ... ok
test crates\hbs_workspace\src\ids.rs - ids::OpenRequest (line 31) - compile fail ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.34s

   Doc-tests hbstudio

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## S3-N5c 구현·수용 근거

- 수용 1: 실제 hbs-driver-std.exe를 네 템플릿과 데모 2부의 정확한 팩 바이트로 초기화하고, 독립 SHA-256 기준과 답의 digest를 비교한다. 다른 digest는 초기화 거부이며 뒤 open도 거부한다.
- 수용 2는 계획대로 N6의 끝에서 끝 검사에 남긴다. 이번 꾸러미는 드라이버 터널 끝과 실제 프로세스 바이트 검사를 구현했다.
- 수용 3·6: 127.0.0.1의 손 대본 상대에서 데모의 ID?, SPEED?, STATE?, STOP 전체 순서를 비교한다. 열기의 sent는 실제 ID? 바이트와 같고 identify 없음은 빈 sent/신원 부재다.
- 수용 4·5: 잘못된 완성 응답, checksum/길이 오류, 미응답은 원문과 타입 있는 실패다. 독립 상대 일지에서 요청이 한 번임을 단언하며 같은 요청을 재전송하지 않는다. 오류 확인 질의의 실패는 본 동작을 보내지 않은 Rejected이고 원문을 보존한다.
- 수용 7: 주소를 먼저 TCP/serial 또는 내부 tunnel로 분리하고 선언 전송·설정을 검사한 뒤 그 전송 하나만 연다. tunnel은 메모리 채널이며 COM/장비를 열지 않는다. 제품 연결 관문은 그대로 꺼져 있다.

### N5c 설계와 작은 계약 변경

- 팩 적재는 정확한 argv, files 목록과 설치 제품 팩 표를 사용한다. 심볼릭 링크/잘못된 상대 경로·다른 digest를 거부한다. 타입 의미 검사는 기존 호스트 plan 경계에 두며 driver_std에 plan/rpc 의존을 더하지 않았다.
- 장비별 IO 소유 스레드, 한도 8 전달 큐, 절대 기한과 선언 reply_timeout의 작은 쪽을 쓴다. 미완성/늦은 응답은 대응 상실로 보존하고 정상 교환은 close를 요구한다. 안전 쓰기는 시도하되 늦은 답을 안전 확인으로 쓰지 않는다. 완성 응답의 값 오류는 원문 실패다.
- 실제 health 터널 시험이 health 요청 뒤의 tunnel.read가 같은 제어 스레드에서 막히는 결함을 잡았다. adapter 제어 큐의 총 한도를 유지한 채 cancel/kick/health/tunnel 네 고정 작업자로 나눴다. 기다리는 교환 중 별도 query는 응답 대응을 보장할 수 없어 명시적으로 거부한다.
- 판정 34: RTU 주소는 device.open.unit의 1~247 하나다. 없음/0/예약 주소와 target.unit을 거부하며 벤치 장비 unit을 안내한다. modbus 템플릿의 target 기본값을 삭제하고 독립 파일/팩 digest 기준을 갱신했다.
- 판정 35: health.map이 답의 뜻을 전부 정한다. healthy로 가는 항목이 필수이고 같은 raw key 충돌은 거부한다. READY/GOOD 등 서로 다른 글의 같은 결과는 허용한다. map 밖/읽기 실패/기한은 unknown이며 모든 결과에 received_hex 원문을 남긴다. 실리는 템플릿에는 근거 없는 건강 선언을 추가하지 않았다. 건강 fixture는 Invented다.
- 판정 36: identify/health/kick의 channel 자리는 구조 복호 진단이며 plan의 의미 검사도 같은 경계를 따른다. 채널별 워치독/건강만 제공하는 장비는 3단계 기술 파일로 표현할 수 없다는 이름 붙은 한계를 문서에 적었다.
- read_pack_files는 기존 제한된 파일 읽기를 공개하여 동일 바이트 digest를 만든다. wire의 settings 변환은 선언된 scalar 객체만 받아 큰 정수와 중복 키를 검사한다. testkit Started에 한도 있는 줄 읽기/추가 입력을 더했고 모든 프로세스는 기존 감독기·종료 한도 아래다.
- 전송 필드가 있는 손 요청/기대값은 판이 있는 runtime.lines로 분리했다. JSON 해석기를 시험 쪽에 만들지 않았다. 기존 S2 바이트는 그대로다. 외부 코드·새 의존·manifest·lock 변경 없음.

### N5c 시험과 잡는 변이

- five_shipped_packs_initialize_with_exact_bytes_and_reject_wrong_digest: 팩 해시를 무시하거나 선언 밖 타입으로 열기를 허용하는 변이.
- actual_loopback_identify_readings_and_safe_verbs_match_hand_bytes: 열기 때 추가 명령 전송, sent 꾸밈, 단위/열거 읽기 변환 오류.
- mismatched_and_absent_replies_preserve_failure_and_never_resend: 오류를 성공 값으로 채움, 원문 소실, 기한 뒤 재송신.
- rtu_requires_bench_unit_and_rejects_target_before_any_tunnel_write: unit 기본값/target 주소 사용, 예약 주소 전송.
- health_uses_only_its_map_and_control_interrupts_a_blocked_read: raw healthy를 뜻으로 추론, 건강 답 원문 소실, health/tunnel 제어 교착, 대기 중 kick·cancel 누락.
- stream_samples_mark_and_stop_use_declared_bytes_and_adapter_clock: start/stop 바이트 누락, credit/mark 경계와 adapter 시계 오류.
- eof_after_timeout_runs_the_alternate_saved_safe_verb 및 eof_during_a_proven_pending_read_runs_saved_safety: 고정 safe 바이트만 쓰기, 기한/진행 호출 뒤 EOF 안전 계획 누락·중복.
- scpi_requires_opc_and_hex_replies_validate_checksum_and_whole_length: OPC 0을 확인으로 받기, checksum/길이 오류를 성공으로 받기.
- failed_pre_action_error_check_refuses_without_sending_the_main_action: 오류 확인 답이 다른데 본 동작을 보내거나 본 동작의 결과를 모른다고 표시하는 변이.
- fixed_frames_match_independent_bytes_and_detect_each_corruption: sum8/xor8/Modbus CRC·unit/function/예외 프레임 훼손.
- exact_decimal_width_and_full_reply_do_not_round_truncate_or_accept_prefixes: 반올림·폭 잘림·부분 응답 성공·줄/terminator 삽입.
- files 말뭉치 시험: 건강 map 누락/건강 가능한 답 없음/RTU target.unit/세 device-wide channel 진단의 종류와 위치 변경. plan 시험은 stream의 선언된 channel은 허용하고 kick channel은 거부한다.
- wire scalar 시험: float/null/배열/객체/중복 키를 설정 값으로 받거나 정수 정밀도를 잃는 변이. testkit 변경은 위 실제 프로세스 왕복과 기존 감독기 시험으로 확인했다.
- 관련 최종 시험: driver 단위 2·프로세스 12, files 단위 10·통합 248, plan 단위 12·통합 224 PASS. 전체 핵심 gate 최종 결과는 아래 원문이다. 앞 gate의 전송 필드 리터럴과 예전 kick channel 기대 실패는 고친 뒤 다시 검증했다.

### N5c 남은 것과 한계

- N6c/N6: 독립 [sim] 상대, 실제 simulator 쌍둥이와의 비교, 모든 능력의 적합성 벡터 및 CLI 저장/출력.
- 실제 시리얼·RTU 물리 타이밍·제어선·실장비 동작은 시험하지 않았다(소유자 확인 필요). TCP 시험은 루프백만 사용했다.
- 벤더 선언의 정적 길은 OD-adapter-12(i)대로 유지하며, 실행 경로의 전체 단계 수용 대조는 GATE/ON에서 계속 확인한다. 실행되지 않은 기능을 적합성 통과로 기록하지 않는다.

### N5c gate 출력

```text
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_wire

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_workspace

running 5 tests
test crates\hbs_workspace\src\completion.rs - completion::CompletionRequest (line 31) - compile fail ... ok
test crates\hbs_workspace\src\ids.rs - ids::CreateRequest (line 51) - compile fail ... ok
test crates\hbs_workspace\src\ids.rs - ids::DocumentId (line 9) - compile fail ... ok
test crates\hbs_workspace\src\ids.rs - ids::OpenRequest (line 31) - compile fail ... ok
test crates\hbs_workspace\src\navigator.rs - navigator::ViewTag (line 16) - compile fail ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.35s

   Doc-tests hbstudio

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## S3-N6c 적합성 실행과 독립 상대

- 커밋: e00a81078e2929c363d4710517ecfbb9f5733afc. 변경: hbs_link의 적합성 세션·판정·선언 투영·독립 프레이밍/템플릿 상태 상대·독립 hbs-sim 호출을 구현했다. 실제 장비 주소나 설정 값은 입력 표면에 없다. driver_std와 adapter에 의존하지 않는다.
- 수용: N 계획 7.2의 N6c, 부록 adapter 4의 독립·판정 몫. Base·그룹·SafetyEof 필수 집합의 정확한 내용과 실행 단계 수를 검사하고 하나라도 누락/실패하면 해당 능력은 Declared다. 타입이 여럿이면 같은 능력의 전 타입이 통과해야 한다. 수준은 SelfSimulated까지만이다. 드라이버 쪽은 손으로 쓴 재생 프로세스이며 제품 실행 파일 전체 연결은 N6다.
- 실행: 열기 신원과 sent, 선언된 동작/읽기·그룹·스트림, 기한/취소/잘못된 응답, kick/health, 명시적 안전화와 EOF 세 경우, 마지막 계획의 순서·유예·종료, credit/mark/stop을 검사한다. 안전 위치별 새 프로세스를 사용한다. 독립 값이 없는 읽기·스트림은 형식만 본다는 주석을 남긴다. 실패의 비교 단계도 비교한 호출의 원문 바이트를 보존한다. stdout 종료를 프로세스 종료로 대신 보지 않고 종료 코드/기한을 회수한다.
- 작은 계약 보완(24.5): conformance.md 5절이 남긴 준비 표면을 TypeCase/Parameter/TwinSource로 채웠다. judge의 입력을 failures만에서 정확한 VectorResult(완료 prefix·실패·주석)로 바꿔 미실행을 통과로 만들 수 없게 했다. 손 대화록·판 1 cases와 문서 7절을 함께 더했다. 신설 의존/설정/환경 변수/lock 변경/외부 코드 없음.
- 이름 붙은 한계: 기존 L-CONF-PARSER 유지. L-CONF-EOF-REPLY(stdin EOF 뒤 터널 답을 주지 못해 사전 error_drain이 필요한 안전 바이트는 증명 못함), L-CONF-BLOCKING-READ(제공 level 읽기가 없는 타입의 막힌 호출 벡터는 실패), L-CONF-STREAM-PARAM(필수 스트림 인자 default가 없으면 시험 불가)을 문서에 적었다. 어느 것도 벡터 생략이나 통과가 아니다. EOF 후 메모리 상태 질의는 모델 관찰이며 실제 송수신 일지로 적지 않는다.
- 새 시험과 잡는 변이: peer 4개는 채널 상태 혼합·map 생략, set의 부분 반영·raw 캡처 손실·조건부 reply의 기본 가지, 합/배타합/CRC/RTU 국번 오류, 부분/모호 매치·소수 정밀도 완화를 잡는다. judgment 4개는 모든 벡터의 각 미완료 prefix를 통과로 셈, 벡터 누락/변경/중복·알 수 없는 결과 수락, 다른 타입 실패 은폐·원문 손실, 필수 인자 0 채움·출처 소실·선택 인자 중복을 잡는다. process 4개는 손 대화록 전체 요청 순서 및 안전 바이트를 확인하고, 상대와 드라이버가 함께 틀린 상태를 내도 독립 쌍둥이에서 실패함, 정상 EOF를 안전 바이트 대신 수락함, 응답 시계를 확인하지 않음을 잡는다. 기존 빈 적합성 surface 시험은 InvalidVector로 고쳤다. 비공개 터널 타입 compile-fail 유지.
- 검증: 좁은 적합성 시험 13개와 clippy 통과 후 핵심 gate 전체 PASS. 처음 추가한 원문 기대 철자를 relay fixture의 명시한 `relay read`/`off`로 바로잡았다. 제품 네 템플릿·데모의 실제 적합성, 저장과 출력은 다음 N6에 남는다. 소유자 확인 필요인 실장비 검증을 주장하지 않는다.

### N6c gate 출력

```text
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_wire

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_workspace

running 5 tests
test crates\hbs_workspace\src\ids.rs - ids::DocumentId (line 9) - compile fail ... ok
test crates\hbs_workspace\src\completion.rs - completion::CompletionRequest (line 31) - compile fail ... ok
test crates\hbs_workspace\src\ids.rs - ids::CreateRequest (line 51) - compile fail ... ok
test crates\hbs_workspace\src\ids.rs - ids::OpenRequest (line 31) - compile fail ... ok
test crates\hbs_workspace\src\navigator.rs - navigator::ViewTag (line 16) - compile fail ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.29s

   Doc-tests hbstudio

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## S3-N6 팩 명령·3단계 선택·저장 호스트

### 변경과 수용 근거
- proto N6 1~8: pack test/enable/list, probe/safe 파싱과 실행 본문을 연결했다. 관문 전 벤치·무장·장비 열기는 P-1 거부다. CLI의 단계 표지를 없앴다.
- pack_commands의 shipped_templates_and_demo_pass_against_the_product_driver_and_independent_simulator 시험은 네 템플릿과 demo 2부를 실제 hbs-driver-std.exe 및 독립 hbs-sim.exe로 시험한다. 표준 바이트·타입 값·안전 계획·EOF·능력별 수준을 검사하고 결과는 명시한 스크래치 저장소에만 쓴다. 잘못된 sim 값과 malformed 기술 파일은 실패하고, 코드 어댑터는 payload 읽기·프로세스 생성·저장 앞에서 거부한다.
- pack enable은 출력한 현재 파일 해시를 정확한 id 한 줄로 확인하고 다시 해시를 검사한다. 다른 id/EOF는 쓰지 않는다. 실제 hbs.exe의 쓰기 없는 거부 경로도 확인했다. pack list는 제품·사용자·프로젝트의 발견한 모든 판과 상태·문제를 표시한다. 핀은 레지스트리 선택 규칙이며 목록에서 다른 판을 숨기지 않는다.
- stage_options는 이미지 덮어쓰기의 새 헤더 해시, 선언된 pin 위반의 종료 2, --require verified의 사전 점검 거부와 기록을 검사한다. 이미지 선택은 기존 선언의 형식·영역·pin을 보존한다.
- OD-90: session_evidence는 현재 팩 digest의 능력별 증거와 허가의 모든 결합값·만료·watchdog 예외를 읽는다. 빠진 증거/다른 digest는 Declared다. Base와 Group(base)는 별도 키다. 무장 판단은 엔진의 몫이다.
- OD-88: MachineLocks는 정규 주소의 소유자 PID·생성 표식을 실제 관찰한다. Unknown이나 살아 있는 어댑터는 Busy다. OrphanRecovery는 첫 관측부터 선언된 전체 EOF 기한을 기다리고, 모든 소유 엔진의 종료가 확인되어야 기록된 어댑터만 끝낸다. 기한 없음·0·넘침은 종료 권한이 아니다. 실제 자기 PID/생성 표식 및 probe Busy/P-1 해제를 시험했다. 실제 고아와 점유 자원 결합은 GATE에서 추가한다.
- OD-58: load_text 시험은 거부 철자를 비교한다. 팩 그룹 수집은 N9p의 공용 reached_pack_groups로 교체했다.

### 설계 결정과 작은 계약 보완
- 명시한 팩 적합성의 레지스트리는 제품 팩과 대상 팩 한 개다. 쌍둥이 원문은 선택한 타입 제공 팩의 id·판·digest까지 일치시킨다. 기술 파일 없는 코드 어댑터를 먼저 거부한다.
- 필수 수치 입력에 default/range가 없을 때 메모리 적합성 입력 1을 명시적으로 투영하고 출처를 기록한다. 실제 장비 기본값으로 쓰지 않는다. 안전 위치 Nothing도 항목으로 남긴다.
- 실제 끝에서 끝 시험으로 N6c의 잘못된 기대를 교정했다. 장비 initialize 판 불일치의 오류는 rejected이고, 미선언 health는 원문 이유가 있는 unknown/IO 없음이다. common.vectors와 독립 다이제스트를 함께 고쳤다.
- EOF의 stdin 상실 뒤 응답/OPC를 돌려줄 수 없는 메모리 통로에서는 저장 계획의 모든 송신 바이트·순서를 확인한 뒤 해당 조건의 종료 71만 이유와 함께 기록한다. 다른 실패 코드는 통과하지 않는다(L-CONF-EOF-REPLY). 실제 안전 확인은 EOF 전 explicit safe 교환과 독립 쌍둥이의 선언 상태로 검사한다.
- tainted 호출 뒤 드라이버만 다시 열 때 독립 쌍둥이 역할을 중복 열지 않고 상태를 보존한다. 스트림 credit은 명시한 한 항목을 내고 관찰 장벽 뒤 확인한다.
- 실제 어댑터에서 IO 완료가 마지막 터널 송신보다 먼저 관측될 수 있는 결함을 고쳤다. 완료 처리 앞에 송신을 비우고 EOF 종료도 송신 큐가 빈 뒤에만 가능하다. 완료 먼저/송신 나중의 결정적 시험과 실제 8채널 안전 바이트 시험이 이를 잡는다.
- hbs_rpc에 PID·생성 시각·종료의 읽기 전용 관찰을 추가했다. 종료 권한은 읽기 핸들에 없다. 계약 문서와 손 기준 n6.cases를 함께 보완했다. 설계 변경은 없다.

### 새 시험이 잡는 변이
- 해시가 바뀌어도 이전 SelfSimulation을 유지함, Base와 Group(base)를 합침, id 불일치/EOF에 허용 기록을 씀, 사용자 자리나 핀 밖 발견 판을 숨김.
- 이미지 선택 무시·pin 제거·verified 요구에도 자식 시작, 코드 어댑터의 payload 읽기/실행, 잘못된 독립 쌍둥이에도 적합성 통과.
- 살아 있는 어댑터의 잠금 탈취, 처음 본 고아를 즉시 종료, 불명 EOF 기한을 0으로 처리, PID 재사용을 같은 프로세스로 처리.
- 마지막 터널 바이트 유실, health unknown을 healthy로 바꿈, 독립 쌍둥이 재열기로 상태 초기화, 명시적 시험 입력을 타입 기본값으로 섞음, Nothing 안전 위치를 버림.
- close가 독립 쌍둥이를 정리한 뒤 이전 시험이 재정리하던 가정을 고쳤고, close 뒤 소유권 해제와 두 프로세스의 전체 수신 일지를 확인한다.

### 남는 것·의존성
- 실장비 검증은 없고 수준은 Declared/SelfSimulation뿐이다. 실제 COM·OS 사건·화면은 소유자 확인 필요다. GATE/ON이 이 호스트 함수에 연습/벤치 세션을 연결한다.
- N6c의 level 읽기와 필수 스트림 인자 선택 한계, EOF 답을 입력할 수 없는 통로 한계를 유지한다. 실제 CLI 쓰기 경로는 PC 저장소를 바꾸지 않기 위해 프로세스 시험하지 않는다.
- 새 의존성·lock·보호 경로 변경·외부 코드 반입 없음.

### gate 출력

```text
running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_wire

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_workspace

running 5 tests
test crates\hbs_workspace\src\ids.rs - ids::DocumentId (line 9) - compile fail ... ok
test crates\hbs_workspace\src\ids.rs - ids::CreateRequest (line 51) - compile fail ... ok
test crates\hbs_workspace\src\completion.rs - completion::CompletionRequest (line 31) - compile fail ... ok
test crates\hbs_workspace\src\navigator.rs - navigator::ViewTag (line 16) - compile fail ... ok
test crates\hbs_workspace\src\ids.rs - ids::OpenRequest (line 31) - compile fail ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.35s

   Doc-tests hbstudio

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## S3-GATE RF37: 빈 환경의 Windows 소켓 초기화

- 발견: 빈 ExplicitOnly로 띄운 127.0.0.1 점유 상대가 Winsock 초기화 오류 10106으로 끝났다. 관문 시험에서 제품 접속점도 같은 빈 환경 계약을 쓴다는 점을 보고했고 소유자 판정 37을 받았다.
- 고침: hbs_rpc의 LaunchSpec::command 한 곳에서 빈 명시 환경에 GetSystemWindowsDirectoryW의 SystemRoot 하나를 더한다. 부모 환경 조회·상속·기본 경로·재시도는 없다. API 실패와 버퍼 초과는 spawn 이전 오류다. 명시 쌍이 있는 환경의 기존 계약은 보존했다.
- Windows API 서명은 Microsoft Learn의 [공식 문서](https://learn.microsoft.com/en-us/windows/win32/api/sysinfoapi/nf-sysinfoapi-getsystemwindowsdirectoryw)로 확인했다. 기존 Kernel32 직접 바인딩 자리에 선언하여 매니페스트나 windows 기능을 변경하지 않았다. 외부 코드 반입과 의존성/lock 변경은 없다.
- 시험: empty_environment_child_has_exactly_the_os_system_root는 실제 자식의 변수 개수 1과 OS API 답의 일치를 확인한다. gate::orphans::real_orphan_keeps_file_and_lock_until_full_first_seen_deadline_and_preserves_intents는 같은 빈 환경으로 파일 및 루프백 포트 점유 상대를 띄운다. 엔진 소유자 종료, 어댑터 생존, Busy, 첫 관측+5초 직전 생존, 경계에서 기록된 프로세스 종료, 잠금 재취득, 통전/이미지 의도의 보존을 검사한다. 시간은 주입하며 실제 대기는 사건/종료뿐이다.
- 함께 추가한 초기 관문 시험: 실제 hbs.exe와 결함 시뮬레이터의 reject/no_reply/late_reply/exit/out_of_limit/safe_exit 여섯 실행은 모두 성공 종료가 아니며 열린 main/1의 끝 상태를 기록하고 fold한다. 정상 실제 쌍둥이는 Confirmed이며 정적 한계는 자식 생성 전 거부, 남의 설정값은 on을 보낼 시각 없이 Refused다.
- 잡는 변이: 빈 자식의 Winsock 실패, 부모 환경 유출, SystemRoot 값 추측, 살아 있는 고아의 잠금 탈취, EOF 기한 조기 종료, 강제 종료를 안전 확인으로 대신함, 이미지 의도 삭제, 결함 뒤 성공 fold, 열린 채널의 끝 상태 누락.
- 관문 전체의 통과 커밋이 아니다. G4의 소유자만 종료·다중 접속점 시험과 항목별 근거 정리는 다음 S3-GATE에서 계속한다. 실제 엔진 둘의 PC 저장 쓰기·실장비·COM·화면·독립 검토는 이 시험의 범위가 아니다.
- Gate가 발견한 결함에 대한 사용자 판정 37의 추가 수정 회차다. S3-GATE의 원래 시험 전용 범위와 구분해 기록한다.

### gate 출력

```text
running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_wire

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_workspace

running 5 tests
test crates\hbs_workspace\src\completion.rs - completion::CompletionRequest (line 31) - compile fail ... ok
test crates\hbs_workspace\src\ids.rs - ids::DocumentId (line 9) - compile fail ... ok
test crates\hbs_workspace\src\ids.rs - ids::OpenRequest (line 31) - compile fail ... ok
test crates\hbs_workspace\src\navigator.rs - navigator::ViewTag (line 16) - compile fail ... ok
test crates\hbs_workspace\src\ids.rs - ids::CreateRequest (line 51) - compile fail ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.34s

   Doc-tests hbstudio

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## 진행

| 꾸러미·행 | 커밋 | gate | 닫힌 수용 기준 | 남긴 것 |
|---|---|---|---|---|
| S3-C2a a2 | fbd2c2e72c7bc233d4e3e7f35156c56828a65a7a | PASS | 1~8, 19·20(S3-X 범위) | 보호된 wire 정책 등록은 리드 몫; 새 코덱 본문은 N4w |
| S3-C2a r1 | da94e0adc67e1236013739994ac4b488d600e130 | PASS | 9~16, 19·20(S3-X 범위) | 보호된 wire 정책 등록은 리드 몫; 바이트 N4w, 접기·저장 N4r |
| S3-C2a a3 | 1f1c73f454606cf849c712625ef5a99b92aca229 | PASS | 17·18·19·20(S3-X 범위) | 본문과 단계 표지 제거는 N4c, 실제 엔진 통합 N4e |
| S3-N1 | 1fe8ab03c4e126d9f00fc294f8079ef5a2525fec | PASS | 1~14 (자동 시험 범위) | breakaway 허용 분기·OS 오류 경로·Windows 외 미검증; G7의 자손 한계 유지 |
| S3-N7 | ddf7d31be19559133e97218f1148a3eea52238e2 | PASS | 1~10, ACC-3.12 | 첫 자리 전 unknown 반복은 공개 손 계획으로 미검증; UI·실행 메시지 연결은 5단계 |
| S3-N9p | e5e153b0679d11e222dc2bf1c7399b8c70619ef6 | PASS | 1~11 (F10·S17은 계약상 후속) | TargetInvalid 제거 C3a d; 벤더 원천 N9d; 소비자 교체 GW1·N6 |
| S3-CGa1 a1 | 5012bcc087cf49909c2c6ee3bf70e9d27117612b | PASS | 11~18 (계약 행·자동 시험 범위) | 뷰 본문 G1, 분석 발행 GW1; 실제 회차는 투영에 없음; 화면 확인 2차 |
| S3-G1 | f76ad82a68f1a7792ad14d5ddbfd4ecf54b7206c | PASS | 1~13 (자동 시험 범위) | 실제 분석 발행 GW1, 조립 G5a; 화면·Windows IME 소유자 확인 필요 |
| S3-CX a | 37486fd44149ad0f1540badc8a49834c74d23eb6 | PASS | 1·2·11~14의 a 몫 | G 문서 읽기 GW2; 매니페스트 크기는 기존 TooLarge의 하한 정보; b~d 계속 |
| S3-CX b | c146129f744bb36ef7c4d9bb518b815ea88a115b | PASS | 3~5·11~14의 b 몫 | G 저장·판·번호 채택 GW2; PC 저장 잠금 N3; c~d 계속 |
| S3-CX c | f5315febfcfb46efe45113ef7cce66e98192bf1d | PASS | 6·7·11~14의 c 몫 | G 채택 GW2; d 계속 |
| S3-CX d | 4e1abe2ee1bd6e8f7651f48a6dcc57455e5670a0 | PASS | 8~14의 d 몫 | G 채택 GW2·G5b; 생성은 기록 저장소; C1 g 계속 |
| S3-C1 g | 387e1511ccccabc594e01a973a2d212c039bf624 | PASS | 1~3·13~17의 g 몫 | 저장 본문 N3; 정규 주소 키와 별칭·COM 한계 판정 28; G 정책 좁힘 리드 |
| S3-C1b e | afce1232b30f650abd2a901f2bb2d387495d76d4 | PASS | 1~12의 e 계약·자동 시험 몫 | 본문 N2; I5 독립 검토; 기록 상세 작은 계약 변경; 관문 목록 h 계속 |
| S3-C1b h | 663de4895079fe24f5165fddf8b7190c509bb3cb | PASS | 1·2·13~17의 h 계약·자기 시험 몫 | 관문 실행 GATE; JSON 코덱 N4w; 새 결함 실행 F1; 실제 장비·OS·화면 소유자 확인 |
| S3-C2f a4 | 3ca8e7f339714a434a366b89fb8f387c70ced503 | PASS | 1~9·14~16의 a4 계약·자기 시험 몫 | 결정적 진행 교환 작은 계약 보완; 코덱 N4w·실제 재생 F1/N4c·엔진 N4e |
| S3-C2f r2 | 38a9b0e090c9a484a40785fc6ad875953378530e | PASS | 10~16의 r2 계약·자기 시험 몫 | 신원 불일치 경계 교정; 코덱 N4w·통째 접기 N4r·기록 생산 N2/N6 |
| S3-C3a b | 1fda762ac126d97e3aadbfd5b0ba3292c90b58c7 | PASS | 1~8의 b 계약·자기 시험 몫 | 플랫폼 IO N5a; 시리얼 실장비 미검증; directed broadcast 주소만으로 구별 못함 |
| S3-C3a c | c7084602c6a04a9b56510e16360e31fe720f49c7 | PASS | 1~4·9~12의 c 계약·자기 시험 몫 | 실제 서빙·EOF·clock·rig N5b; 터널 N5c; 시리얼 실장비 미검증 |
| S3-C3a d | 15753582e647c2b411a33f16e05c096f9cf2b0ec | PASS | 1~4·13~20의 d 계약·자기 시험 몫 | 판정29 적용; 복호 N5d·타입 N9d·벤더 N9r·실행 N5c; desk3 설정 설계 후보 |
| S3-N2 | ca6cb84af0e34081279c5adef3074948ebfc4fd4 | PASS | 1~15의 순수 핵·자동 시험 몫 | 판정30~32·보호 읽기/다이제스트 재발행; 프로세스/저장/관문은 후속; 실장비·OS 계기 미검증 |
| S3-N3 | ff96caa52348bd246cce537a37a5b9016a8c0db4 | PASS | 1·2·5·7·8, 3·6의 저장 자동 시험 몫 | 실제 고아/Job 종료·포트 해제는 F1/GATE; 저장 전용 키·excerpt_at 작은 계약 변경; 제품 신뢰 연결 N6/GW2 |
| S3-N4w | 4352923c9ba27f8c03582a087b0c7e0f4b3e8ea4 | PASS | 1~6 | 첫 세 새 머리의 필수 sim_model:null 보정; 프로세스 C·제어 F1/N4c/N4e/N4l, 접기·저장 N4r |
| S3-N4r | 29979aa9fa4e896fb576090f4a0cdd794607fe82 | PASS | 1~6 | 줄 바이트 한도 수치·오류 계약 보완 요청; hard link 미지원 파일시스템 오류; 호스트·화면 연결 후속 |
| S3-N5a | a12337eced8427c7aa58d009bf5017a2d52b9056 | PASS | 1~4·6, 5는 판정24.8로 제외 | 시리얼 실장비·OS 기한 미검증; 동기 Win32 부름 취소 불가 한계; 제품 연결 허가 GATE/ON |
| S3-N5d | d3eb7c93e35bbbf15016b32518a2fc3c73d9af4e | PASS | 1·2·4, 3·5의 구조 복호 몫 | 타입/팩 이름공간 N9d, 실제 바이트·모호성 N5c; 옛 relay8·말뭉치 바이트 보존 |
| S3-F1 | 112ce6531d94eba8229a9a504b25b5dc5f9903a1 | PASS | 1~20 (자동 시험 범위) | 판정33 우선순위·일지 작은 계약 변경; junction·breakaway 한계, 바이트 없는 벡터 C3b e 뒤, 관문 조합 GATE |
| S3-N4c | 0bbcc3ba0cea526f9d1a3b4cf6699c7efdbb7a6e | PASS | 1~6 | 실제 엔진·기록 통합 N4e, 화면 G3/G5b; 손 대화록 보존·클라이언트 결함 줄 추가 |
| S3-N5b | d411d734b95ac6b32a7db1a1f56bfa43aa9f2e18 | PASS | 1~8 | 필수 safe 선언 검사·OutputSender 작은 계약 보완; F1 진단 캡처 시험 보정; 실제 stdout 상실 조합 GATE·바이트 상대 N5c |
| S3-N9r | d2fdd9d39a522b4fcf802ddf52d6d596c843b34e | PASS | OD-76·catalog 28의 색인 몫 | 기술 파일 적재·타입 검사·폼 연결 N9d; 불변 색인 보관 API 작은 계약 보완 |
| S3-N9d | 2a10525681ca3d00b2a9950979d938bd359cf587 | PASS | 1·2, 타입 검사·벤더 계획/폼/완성·적재 | 단위 표·다중 제공자·적재 결과 작은 계약 보완; 실제 바이트 N5c·상세 호스트 연결 N6/GW2 |
| S3-C2b b1 | 5bf9fa68135b36f141789f3910b48f24ac648bb2 | PASS | 32b·34c 표면/문서·비공개 터널 경계·단계 표지 | 본문 N4l/N6c, 제품 벡터 C3b e/f; CLI/동결 기준 보존, L-CONF-PARSER |
| S3-C2b b2 | 60c987ac84507977ddefeba0cd6998a4e7cff0f8 | PASS | 계약52 표면·문구·코드 표·기존 기대 보존 | 본문 N4e/N6, 안전 관문 거부는 ON만 제거; 제어 안전 메시지 없음(판정5) |
| S3-N4l | c92e24f1cf3892c0ff94bf1265c350a9fcd346c5 | PASS | proto 1~6; R4의 reserve·종료 단일 자리·실패 분류 | R4 일지/기록·엔진 통합 N4e/GATE, 적합성 N6c; 메타데이터 원문·연습 인자·TestSignal 작은 계약 보완 |
| S3-N4e | ba2722f4e96b02f28b901b9b7df07210afdb1baf | PASS | proto 1~9, OD-90, 흐르는 접기·기록 실패 안전화 | R4 다중 접속점/PC 일지 통합 GATE; 실제 OS 사건 소유자 확인; Link/testkit/diagnostics 작은 계약 보완 |
| S3-C3b e | 873ac07665716e16be656e61e5ae686055a38ac5 | PASS | OD-72·73·74, 제품 벡터·네 템플릿·독립 다이제스트 | 실제 적합성 N6c/N6; hex map·명시 캡처·조건부 sim 작은 계약 보완 |
| S3-C3b f | 0310027f117e29a5ea251e2d3bc6ee7c9245c96d | PASS | adapter 1.5의 1·3~6 구조/자료, OD-78 | 실제 TCP N5c·적합성 N6c/N6·기록 실행 N6; 사건 읽기 구독·식별자 작은 계약 보완 |
| S3-N5c | 23a0cc23f2b59afd9346b7b58cc487d42aa286b7 | PASS | adapter 4의 1·3~7, 실제 TCP·터널·EOF·스트림 | 수용2 N6, 독립 상대 N6c; 판정34~36·제어 큐·팩 바이트/설정/testkit 작은 계약 보완; 실제 시리얼 미검증 |
| S3-N6c | e00a81078e2929c363d4710517ecfbb9f5733afc | PASS | 34c 실행·독립 상대·필수 벡터 판정·재생 프로세스 | 제품 끝에서 끝 N6; 결과 prefix·선언 투영 계약 보완, EOF 답/level 읽기/stream 인자 한계 |
| S3-N6 | 873658c2d97e89bf2802ee07b96da85f0a263e9b | PASS | proto 1~8, adapter N6, N5c 수용2, OD-58·88·90 | 실제 고아·관문 GATE, 제품 벤치 ON; EOF 메모리 답 한계·level/stream 입력 한계; 실제 장비 미검증 |
| S3-GATE RF37 | 7bb330b3ba14cb032d31e5190cb1fa8d71b9c660 | PASS | 판정37·G1/G2 실제 실행·G7 낮춘 복구 시험 | GATE 전체 통과 아님; G4·다중 접속점과 결과표 계속; 실장비·독립 검토 제외 |
| S3-GATE 인계 (RF38~39 진행 중) | 4dff90f0a6f9ac5e867122980d3144f8df0c9d71 | FAIL (clippy) | 새 수용 기준 완료로 세지 않음; 위치별 생성 시험·다중 접속점 시험 개별 PASS | 판정39 문서 미완, 부모 종료 시험 실패, GATE 전체 및 ON·G 후속 미착수 |
| S3-GATE | 8421b605ba638d68e5bfaf88ed69d80abe384058 | PASS | 판정 38~42 및 G1~G7·I1~I13·Q1~Q7의 자동 시험 | 독립 검토와 소유자 실장비 확인은 리드 몫 |
| S3-ON | a62bc3c555f77073f755b4dd347990c40f3f8f52 | PASS | 수용 1–4, ACC-3.13 구현, 판정 43–50. 루프백 무장 실행·확인 실패 4·단독 safe·탐침 | ACC-3.15 실장비 탐침과 첫 무장 소유자 확인 필요 |
| S3-CGb b1 | 1b526052fc99ad7a695cb47e9f224589e21d7437 | PASS | 문제·다이어그램의 공개 표면과 손 기준, 심각도·층·선택 소속 및 계획 구간의 상대 시계와 기준점. V-5 창 없는 canvas 시험 통과 | 실제 행 구독·그리기는 G2 |
| 판정 55 | 6fb70cfd2eae58a19e56a50405d2adf110e2c340 | PASS | 계약 56과 단계 카드의 동작·대기·창·유지 기준점을 계획 · 상대로 적용. 다른 뷰 원문·계약을 검색해 같은 옛 표시 없음 확인 | 기록/실행 시계는 각 원래 시계 |
| S3-CGb b2 | 0bc832310d9961d594ec9f09a5f9b5d2c3ee2282 | PASS | 실제 프로젝트 팩과 쌍둥이 선택, 빠른 수정 거부의 Error 알림, 분석 없는 조립의 원문·패널 부재, 다른 보기의 선택과 그리기 전 글꼴 값. 판정 53·54의 명령 사본 | 실제 명령 등록·실행은 G5a |
| S3-G2 | 96b226f37d3d957ca39e5592c2efd634ff99f901 | PASS | 문서별 진단, 층·위치·세대, Enter 한 번의 이동, 10,000개 진단 가상화, 창·레인·반복 백만 회·접힌 호출/for each·남의 선택을 창 없는 시험으로 검증 | Windows 실제 화면의 선·간격·강조 확인은 소유자 몫 |
| S3-GW1 | 9525152687549137d799927f764797b7261ec12f | PASS | 실제 Analysis F1–F9·P1–P2, NotACommand, 폐기·거절과 판정 52 | 다음은 S3-G5a 조립이다. |
| S3-G5a | 268b9696fedb822c06095e7fa9d32f9a71dc97ff | PASS | 1~9, 다섯 명령·세 보기·DUT·빠른 수정·두 창 글꼴·포커스 | 다음은 S3-CGc c1 모델 계약이다. |
| S3-CGc c1 | cdecbe3074094f94b4b3c90b5f29ff15a16705ac | PASS | V-1·V-2, OS 종료·EOF 분리, 상태·이력·fixture 표면 | 다음은 S3-CGc c2 실행 패널·결과 뷰 계약이다. |
| S3-CGc c2 | 4ed3f7d56152af15199e7233c0c96474ba19815f | PASS | 계약 58, 실행·결과 서비스와 원천·비교·미완 표시 시험 | 다음은 S3-G3의 실제 세션·실행·기록이다. |
| S3-G3 | 89d4c2dfd02c675bdb1e1efd63750a03155e6f00 | PASS | 1~15, 재생 대화의 단 한 번의 시작·정지 응답·심장박동과 기록 | 판정 57에 따라 다음은 S3-CGd d1이다. |
| S3-CGd d1 | f6260b5fa9e6482b461756fed707c1ed35080109 | PASS | 계약 27 5부, 설정된 자리·준비/거부 타입, 판정 56 정책 역시험 | 다음은 S3-GW2의 저장·레지스트리·실행 입력이다. |
| S3-GW2 | 806b10f2e1533a29f728c39b3e780aabc5ab11db | PASS | 1~7, 현재·저장한 파일의 동일 다이제스트와 공통 저장, 판정 59, 판정 60의 공통 손 기준 판 2 | 다음은 S3-G4 실행 설정과 기록 결과 뷰다. |
| S3-G3 입력 적재 보정 | b33cabad7078af71ede01920a350cd7a96887894 | PASS | G3 수용 6~7 및 G4의 대량 행에서 공유 import 원문 중복 제거 | 다음은 판정 62의 번호 있는 탐색 계약과 S3-G4다. |
| 판정 62 탐색 계약 | 4b2f522ae36eed460a8b3089d090fe6f7dd8d279 | PASS | 판정 62, 별칭·동시 요청·원인 있는 실패의 작업공간 및 조립 계약 | 다음은 이 계약을 소비하는 S3-G4다. |
| S3-G4 | 25342806503cd097f637adff42bae8a29e11099e | PASS | 1~7, 설정·재실행·기록·가상 행·줄 비교, 원천 표시 | 다음은 S3-CGd d2 조립 계약이다. |
| S3-CGd d2 | e037b076ab627758312547c920664b6e61ebe2f6 | PASS | 계약 49.33, 선언된 설치·실행 파일과 두 테스트·세 명령 손 기준 | 다음은 마지막 S3-G5b 실제 앱·엔진 시나리오다. |
| S3-G5b | 049ca48246511d3a2173a1f2e31beed73af690a7 | PASS | 수용 1~8, ACC-3.10 실제 hbs.exe 및 정식 시뮬레이터·창 닫기 단독 NoReply | 주도 세션의 단계 전체 검토·StageEnd와 소유자 확인이 남는다. |
| S3-R 묶음 1 | a56f9f34b1f6a440406a6b57fc08dcc2bac554a6 | PASS | A2 F1·K6. 벤치 고리 오류 뒤 EOF 안전화와 미완 기록 | 다음은 묶음 2 |
| S3-R 묶음 2 | dc5ba8ac440f5070d51d988d4cebf07ac18bd046 | PASS | 제품 벤치의 접속점 상실과 EOF 안전화 | 다음은 묶음 3 |
| S3-R 묶음 3 | e6775c67ebd3541493054bf2212081704be041b4 | PASS | 장비별 안전 순서와 해제·기록부 검증 | 다음은 묶음 4 |
| S3-R 묶음 4 | 8066492939604c9d388109eeb28b6b325aff5565 | PASS | G1 위치별 결함·실제 늦은 답과 실행 대상별 종료 코드 | 다음은 묶음 5 |
| S3-R 묶음 5 | 866aca246c2c30ea69c5e461806d82395fa57208 | PASS | 안전 전송 완료와 고아 복구·열기 효과·안전 전용 확인 읽기 | 다음은 묶음 6 |
| S3-R 묶음 6 | 360a1f7fc3e8d00d78990e76fafe9595f6772788 | PASS | 남은 N 결함과 기록 상한·채널 범위·손 기준 | 다음은 묶음 7 |
| S3-R 묶음 7 | b3c5b6c8757bc2f1c4605fa8a834bc9567837d0d | PASS | G 모델과 편집·실행·결과·설정·이력의 창 없는 수용 | 다음은 묶음 8 |
| S3-R 묶음 8 | 9d9c86da5a0e2bbea1a9c134f7a6ff9209291b32 | PASS | 현재형 단계 표지 정정과 레거시 인계·검토 보고 마감 | 수정 회차 완료 |
| S3-R 둘째 수정 회차 | 7c7c507cbfd8790bf40c9202184f1bf24b792710 | PASS | 판정 70~72, 항목 1~8. 단독 안전·관문 G1·워치독·유휴·사전 점검·연결별 복구 번호 | 둘째 수정 회차 완료 |


### S3-GATE 재개 검증

인계 커밋 4dff90f는 FAIL로 두었다. 판정 38~42를 적용했다. 제어 EOF가 암묵적으로 풀던 테스트나 파일의 소속을 기록하고, 접기와 명령줄이 정리 실패의 위치와 원인을 보인다. 정상 답으로 확인한 준비 실패의 미실행 검사에만 원인·계획 경로가 있다. 본문 실패 뒤의 기존 2단계 경로는 그대로 접는다. 두 꼴의 통합은 4단계 기록 판을 올릴 때의 후보다. 새 전송 철자 검토에는 engine_release(제어 상실 사건에서 선택 범위), step, unrun, planned_step, blocked_by를 넘긴다. 손 기준 사건은 52개다.

부모만 종료했을 때 유예 중인 호출과 안전 계획을 보존하고 어댑터가 stderr 쓰기 실패까지 처리한 뒤 종료하는지 확인했다. 두 실제 대본 상대와 엔진, 실행 기록, PC 저장소를 함께 사용했다. 왼쪽의 안전 무응답과 오른쪽의 안전 확인을 교차시켜 오른쪽만 정산하는지, 다시 연 기록에서 왼쪽 이름과 코드 4가 남는지 검사했다.

| 행 | 결함 입력 또는 검토 범위 |
|---|---|
| G1 | reject, no_reply, late_reply, exit, out_of_limit, safe_exit와 순수 위치별 거부·제어 EOF |
| G2 | empty, foreign_setpoint와 limit.hbt |
| G3 | 통전 교환에서 제어 입력단 EOF 또는 heartbeat 미도착 |
| G4 | 감독기로 부모만 종료, idle·막힌 invoke·flash 유예 |
| G5 | relay_left의 stall, relay_right의 safe·state 답, 안전 거부와 재시작 중단 |
| G6 | 보호 되읽기 불일치, 손실 허용 알림·stderr 홍수, 장벽 전 항목·워터마크 없음 |
| G7 | 파일 또는 루프백 포트 점유 고아와 원래 소유자의 종료, 스크래치 의도 두 개 |
| I1 | 저장 계획 갱신 거부, 해제 응답 실패 |
| I2 | 손실 허용 항목과 stderr 홍수 |
| I3 | 인수 있는 안전 동사와 안전하지 않은 효과 선언 |
| I4 | 제품 팩 다이제스트 불일치·미검증 드라이버 |
| I5 | 정격 하한, 영역 경계, 무장 전 호출 |
| I6 | 공통 카운터를 호스트가 확인하지 않은 상대 응답 |
| I7 | stream_faults의 credit와 알 수 없는 멤버·워터마크 |
| I8 | 알 수 없는 이미지 형식과 영역 밖 세그먼트 |
| I9 | 너비 누락, 범위 밖 주소, 덧셈 오버플로 |
| I10 | 장비 하한·DUT 하한 미만의 같은 값 |
| I11 | 같은 시각 무효화 뒤 clear_trip·on |
| I12 | 목표 없는 위치, 빈 계획·닫힌 장비 |
| I13 | credit 쓰기 전 차선 포화와 닫힌 입력 |
| Q1 | 어댑터 종료 확인 실패·잘못된 기술 파일과 쌍둥이 |
| Q2 | 무응답 peer와 안전 요청·확인 읽기 수신 일지 전체 |
| Q3 | 의도 쓰기 도중 무효화, CheckedCall 외 입력의 컴파일 거부 |
| Q4 | 무장 전 설정·통전과 선택 효과가 다른 허가 |
| Q5 | 한 안전 상대의 무응답과 다른 상대의 open 읽기 |
| Q6 | 신원 불일치·미허용 동작·영역과 이미지 오류 |
| Q7 | 기록 쓰기 실패·이미지 변경 의도·두 채널 중 하나만 확인 |
| R1 | 판정 25에 따른 동일 세션 구현, 계약만 보는 독립 렌즈는 리드 |
| R2 | S3-ON 직전까지 제품 target과 CLI 거부 확인, 단계 전체 검토는 리드 |
| R3 | 실장비와 첫 무장은 소유자 확인 필요 |
| R4 | 별도 검토와 묶음 C 동결은 주도 세션 |

각 행의 시험 이름은 docs/interfaces/safety-gate.md 1절에 있다. 기존 on fail·watch 시험 셋의 원래 기대와 2단계 대화록 바이트를 보존했다. plan 경로·원인·가짜 Enter 부재, 정리 뒤 다음 동작과 채널 확인, 기록·명령줄 위치 상세, 잘못된 미평가 줄 거부를 손 기대로 검사했다. 실장비의 안전과 읽기·첫 무장, 실제 OS 사건과 화면/IME, 독립 안전·프로토콜·결함 장치 검토는 확인 범위 밖이다. 의존성·lock·보호 파일 변경과 외부 코드 도입은 없다.

## 인계 (2026-11-23, 소유자의 세션 교체 요청)

### 마지막 커밋과 멈춘 자리

- 마지막 커밋: `4dff90f0a6f9ac5e867122980d3144f8df0c9d71`, `S3-X: S3-GATE 인계: 위치별 결함 판정과 미평가 경로 구현 중간 저장`.
- 앞서 핵심 gate를 통과한 마지막 커밋은 `7bb330b3ba14cb032d31e5190cb1fa8d71b9c660`(S3-GATE RF37)이다. 이것도 GATE 전체 완료는 아니다.
- 소유자가 새 세션으로 바꾼다고 지시했다. 진행 중 시험이 끝난 자리에서 구현을 멈추고, 변경한 다섯 크레이트를 fmt한 뒤 핵심 gate를 한 번 실행했다. 실패를 고치지 않고 변경 49개 파일 전체를 위 커밋에 담았다. 작업 트리는 깨끗하다. 실행 중인 cargo/gate는 없다. push·병합·가지 변경은 하지 않았다.
- 핵심 gate 로그는 `target/s3-x/gate-handoff-1.log`다. inputs·toolchain·paths·format·layers·scans·dependencies를 지나 clippy에서 실패했다. tests 단계는 실행되지 않았다. 이 인계 커밋을 PASS나 S3-GATE 완료로 읽으면 안 된다.

### 진행 중이던 꾸러미와 현재 구현

진행 중 꾸러미는 **S3-GATE**이며, 관문 시험이 드러낸 결함을 판정 38·39에 따라 고치던 중이다. 제품의 실장비 연결과 무장은 계속 꺼져 있다. S3-ON은 시작하지 않았다.

1. **판정 38 구현 중.** `ControlLostEvent.step: Option<StepRef>`로 제어 상실의 위치를 기록한다. 엔진이 현재 위치를 쓰고 접기는 본문이면 Aborted, 준비면 Error, 정리면 cleanup_failed를 세운다. 가짜 검사 판정 줄을 만들지 않는다. 정리 도중 제어 EOF는 남은 정리를 계속하게 했고, 정리의 PortLost가 앞 본문 판정을 덮지 않게 했다. 파일 준비 중단 뒤 선택된 테스트를 FileSetupFailed로 남긴다. 관련 문서·wire·손 기준·시험이 포함됐다.
2. **끝 안전 미확인 코드.** 접기의 unconfirmed end 우선 종료 코드 4를 Bench뿐 아니라 Simulated에도 적용했다. 기존 peer_faults·sim_lost·stream_faults의 사건 바이트는 보존하고 exit 기대를 4로 바꿨다. `fixtures/s3/control/c_stop.transcript`의 run.finished도 4로 맞췄다. 정리 실패만으로 판정이나 종료 코드를 바꾸지는 않는다. 판정 38.3을 적용한 범위이므로 리드가 설계 문장과 함께 확인할 것.
3. **판정 39 구현 중.** 새 Rust 표면은 `VerdictEvent.unrun: Option<UnrunPlan>`, `UnrunPlan { planned_step, blocked_by }`, `LineResult.blocked_by: Option<StepRef>`다. 전송 철자는 **`unrun`, `planned_step`, `blocked_by`**다. unrun 객체는 verdict의 step 바로 뒤에 쓰며, 두 위치는 기존 StepRef의 멤버 꼴이다. 사건의 step은 열린 상위 범위, planned_step은 계획의 전체 위치, blocked_by는 실패한 준비 줄이다. 접은 LineResult.step은 planned_step을 보존하고 미평가는 검사 실행 횟수에 들지 않는다. 시작하지 않은 범위의 Enter/Leave는 만들지 않는다.
4. 엔진 `walk::not_evaluated_under`와 `open_owner`가 중첩 step·그룹 호출의 미평가 위치를 나눈다. fold는 unrun에 값·증거·샘플이 붙거나 NotEvaluated가 아니거나 소속과 계획 경로가 어긋나면 Misplaced로 거부한다. 가장 가까운 열린 상위 범위인지도 검사한다. CLI는 계획 위치와 준비 실패 위치를 함께 표시한다. 앱 결과 소비자는 후속 G4 몫이고 아직 없다.
5. `fixtures/s3/runs/variants.lines`는 손으로 쓴 ControlLost 위치 4개와 unrun 사례 3개가 늘어 사건 50개(n=0..49)다. Rust 손 값과 wire의 별도 멤버 단언도 추가했다. **README는 아직 47개라고 적혀 있고 판정 39 계약 글도 아직 쓰지 않았다.**
6. GATE 새 시험: `hbs_cli/tests/gate/crash.rs`의 부모만 종료하는 어댑터 idle/blocked/flash grace 시험, 실제 hbs 엔진을 종료한 뒤 시뮬레이터 EOF 안전화 시험; `positions.rs`의 반복·step·그룹 호출을 포함한 생성 위치 교차 시험; `hbs_link/tests/gate/mod.rs`의 세 접속점 중 무응답 하나가 다른 답이나 프로세스를 막지 않는 시험. fixture/실제 자식/스크래치 저장소만 쓰고 실제 장비나 PC 저장소에 쓰지 않았다.

### 남은 몫과 재개 순서

1. 아래 clippy 실패와 부모 종료 시험 실패를 먼저 확인한다. 인계 요청 뒤에는 둘 다 수정하지 않았다. gate를 줄이거나 시험의 안전 명령·취소·종료 단언을 빼서 넘기지 않는다.
2. 판정 39 문서를 마무리한다: `hbs_record.md` 6.5·14절과 VerdictEvent/LineResult 표, `hbs_engine.md`의 lines_of 규칙, `hbs_wire.md` verdict 멤버 순서, `hbs_cli.md` 표시 규칙, `fixtures/README.md` 사건 수 50과 이유. 판정 38의 `hbs_record.md` 20.3 목록에 stream_faults가 빠졌고, 과거 A·B 종료 코드 불변이라고 한 문장이 새 기대와 충돌하는지도 정리한다. 보호된 설계·정책 파일은 고치지 않는다.
3. **미검증 우려(확정 결함이 아님):** `walk::run_stop`는 lines가 없어도 마지막 frame의 현재 node에서 blocked_by를 먼저 구한다. frame이 끝났거나 비었을 때의 stop 경로가 Unexpected가 되지 않는지 본다. `control_loss_step`의 FileRelease/TestRelease가 release 원래 step을 쓰므로 암묵적 해제에서 정리 위치가 정확한지도 본다. 준비의 ControlEOF/PortLost 경로는 테스트 미실행 표시를 쓰지만 중첩 미평가 줄까지 내는지 아직 별도 확인하지 않았다.
4. 위치별 시험에 본문 ControlEOF의 정확한 Aborted/확인된 끝의 코드 2, 남은 정리 줄의 진행, 준비 실패 뒤 unrun의 계획·원인 위치와 가짜 Enter 부재를 더 직접 단언할 여지가 남았다. record 단위에는 위치·횟수·Misplaced 검사가 있지만 엔진 생산을 더 직접 확인하려던 단계다. 가장 가까운 열린 상위 범위 거부의 별도 사례도 검토한다.
5. 집중 시험을 통과시키고 핵심 gate를 다시 돌린다. 이번 focused 명령은 CLI에서 실패해 뒤의 crate 시험 전체가 완료됐다고 볼 수 없다. 새로운 필드 때문에 workspace 하류가 모두 컴파일되는지도 gate로 확인한다.
6. **GATE 전체 마무리:** `safety-gate.md`의 G1~G7, I1~I13, Q1~Q7, R1~R4 확인 결과는 아직 미확인이다. 기존 시험의 근거를 매핑하고 실제로 실행한 자동 검증만 채운다. N4e가 넘긴 다중 접속점+PC 일지+엔진의 합친 연습 호스트 통합은 여전히 남았다. 현재의 순수 엔진 병렬 사다리 시험과 link의 다중 프로세스 시험을 합친 통합 증거로 과장하지 않는다. 독립 안전·프로토콜 검토와 결함 장치의 계약 대조, 사람·실장비 확인은 리드/소유자 몫이다.
7. S3-GATE 전체 수용을 닫고 핵심 gate PASS로 커밋한 뒤에만 S3-ON을 진행한다. 이 인계 커밋을 그 관문 통과로 쓰지 않는다.

다음 차례의 꾸러미는 다음과 같다(행별 계약 커밋·gate 원칙 유지).

`S3-GATE 나머지 → S3-ON → S3-CGb b1 → S3-CGb b2 → S3-G2 → S3-GW1 → S3-G5a → S3-CGc c1 → S3-CGc c2 → S3-G3 → S3-CGd d1 → S3-GW2 → S3-G4 → S3-CGd d2 → S3-G5b`.

그 뒤 전체 보고, 단계 끝 표지 정리와 리드의 단계 검토·StageEnd gate가 남는다. 이번 core scans에는 NotInThisStage 3회와 NotSupportedYet 17회(hbs_plan·hbs_cli 안)가 보고됐다. 정확한 자리와 후속 단계 허용 여부는 끝에서 다시 검사해야 한다. 이 수치는 stage-end 통과 증거가 아니다.

### 판정 28~39 반영 상태

| 절 | 반영한 것 | 아직 남은 것 |
|---|---|---|
| 28 | C1 g 및 N3: 정규형 주소가 잠금 키, identity는 비교·기록만, unit 제외. 별칭 주소·USB 재연결 COM 번호 변경 한계를 machine_store 문서에 명명 | 실제 제품 벤치 연결은 ON; 실장비 검증은 소유자 |
| 29 | C3a d 이후: 안전 요청은 타입의 안전 동작 verb 템플릿, target 키 없음. 기술 safe는 선언된 안전 send와 일치 검사. relay8·설계14 바이트 진단 없이 수용 | 설계14 수정 후보 없음 |
| 30 | N2: watchdog 요청 코드 상수 2 s, 받아들인 값 1~2 s만 통과. confirmed_by 읽기와 장비별 되읽기 불가 승인. std supply 보호·watchdog 읽기 및 다이제스트/기준 반영 | 설계3장 supply 그룹 표 리드, 실장비 시간 검증 소유자 |
| 31 | N2: 안전 계획 구성/첫 energize 전 및 무장에서 같은 접속점 A/B/A 교차 거부, 서로 다른 접속점은 수용. 이름 붙은 한계·시험 | 4단계 재검토와 실제 장비는 후속 |
| 32 | N2 계약 및 sim/adapter/driver 본문: 안전화 회차 공통 시작, 사다리 둘째 요청은 같은 회차, 장비 요청/연결 끝에서 닫힘, EOF 같은 기준 | 최종 GATE 통합 근거 정리 |
| 33 | F1: Exit > NoReply > LateReply, 시작 거부 없음, 이긴 결함 일지와 조합 셋 시험 | 최종 독립 결함 장치 대조는 리드 |
| 34 | N5c: RTU unit은 device.open.unit 하나, 없음/범위 밖/target.unit 거부, 문서·말뭉치·fixture·시험 | 실제 시리얼 검증 제외 |
| 35 | N5c: health map 필수, healthy/unhealthy 선언만 해석, 없는 답 unknown, 원문 detail. 문서·템플릿·말뭉치·fixture 반영 | 실장비 근거는 기존 보고의 한계 유지 |
| 36 | N5c: kick/health/identify channel 자리 복호 진단, 표·말뭉치 및 채널 전용 장비 한계 | 4단계 장비별 재검토 |
| 37 | RF37 커밋 및 core PASS: rpc 빈 명시 환경에 OS API 값 SystemRoot 하나, 실패는 띄우기 전 오류. 문서·실제 자식 환경·루프백 시험 | 이번 인계와 무관하게 완료 |
| 38 | 이번 인계: ControlLost 위치/본문 중단/정리 계속, unconfirmed end 코드 4, 위치별 G1 읽기·문서·기준·시험 수정 | core FAIL로 완료 아님; 위 위치 우려/전체 시험 확인, 설계12·16·ACC-3.1 문장 리드 |
| 39 | 이번 인계: unrun.planned_step/blocked_by, fold·CLI·엔진 생산·손 기준·시험 초안 | 계약 문서와 README 미완, 앱 결과 G4, 위 경계 검증·core PASS 미완. 새 전송 철자 정책 등록 리드 |

### 알려진 실패와 재현

**1. 인계 핵심 gate — 확정 실패.** `hbs_record/src/fold.rs:391`의 `if let Some(unrun)` 안쪽 `if`가 `clippy::collapsible_if`로 거부된다. `-D warnings`이므로 cargo exit 101이다. format·scans·dependencies는 통과했고 tests는 미실행이다.

```powershell
. .\ops\env.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Mode core -Scope D:\hbstudio-wt\coord\packages\S3-X\scope.txt
```

로그의 마지막 진단·요약 원문:

```text
error: this `if` statement can be collapsed
   --> crates\hbs_record\src\fold.rs:391:17
[gate] FAIL [clippy]: cargo clippy (non-test targets, unwrap family forbidden) failed (exit 101)
```

**2. 부모 종료 시험 — 관찰된 실패, 원인 미판정.** `gate::crash::ending_only_the_engine_owner_keeps_the_adapter_alive_for_saved_plan_and_flash_grace`의 idle에서 일지는 아래처럼 안전화와 close까지 있었지만 시험은 end 0을 요구했다. end 74는 전송 상실 종료이며 blocked/grace에는 그 기대가 이미 있다. 앞선 단독 실행은 통과했고 묶음 실행에서 실패했으므로 재현 빈도는 아직 모른다. 무조건 허용 범위를 늘리지 말고 stdout 상실 시점과 일지/종료 계약을 대조한다. 안전 명령 둘 각각 한 번, 취소·유예·자식 종료 단언을 유지한다.

```text
hbs-adapter-journal 1
open EXAMPLE1 normal
safe EXAMPLE1 a off
safe EXAMPLE1 b off
close EXAMPLE1
end 74
```

재현 명령(자기 worktree, cargo/gate 한 번에 하나):

```powershell
. .\ops\env.ps1
.\tools\cargo.ps1 test -p hbs_record -p hbs_wire -p hbs_engine -p hbs_cli --all-features
```

그 실행의 로그는 `target/s3-x/rf39-focused-2.log`이며 CLI 통합 결과 216 passed, 1 failed다. 좁게 돌릴 때는 다음 필터를 쓴다.

```powershell
. .\ops\env.ps1
.\tools\cargo.ps1 test -p hbs_cli --all-features ending_only_the_engine_owner_keeps_the_adapter_alive_for_saved_plan_and_flash_grace
```

**개별 PASS 증거와 범위.** `target/s3-x/rf39-positions-3.log`: `gate::positions::every_generated_call_position_crosses_reply_faults_loss_and_control_eof` 통과(직선/반복-step/반복-step-그룹, 반복 횟수 1~3, 여섯 결함의 각 호출 자리). `target/s3-x/gate-parallel-1.log`: `gate::a_stalled_safety_endpoint_does_not_block_other_results_or_kill_their_processes` 통과. 전체 gate 통과를 대신하지 않는다. 기존 엔진 fault_positions 시험은 정리 ControlLost 뒤에도 원래 Wait 답을 주도록 고쳤으며, 해당 변경 뒤 전체 엔진 시험 완료를 이번 기록에서 주장하지 않는다.

**새 시험이 잡으려는 변이.** 위치 교차 시험은 본문 제어 EOF 뒤 Pass, 준비 실패 뒤 깨끗한 결과, 정리 실패의 판정 덮어쓰기, 끝 안전 미확인인데 코드 4가 아닌 결과를 잡는다. record 위치 시험은 ControlLost를 전부 무시하거나 검사 수를 만들어 넣는 변이를 잡는다. unrun 시험은 원래 계획·원인 위치 유실, 가짜 실행 횟수, 잘못된 범위를 허용하는 변이를 잡는다. CLI 표시 시험은 준비 실패 원인이나 그룹 파일 위치를 숨기는 변이를 잡는다. 부모 종료 시험은 자식을 함께 죽이거나 저장한 안전 계획을 빼거나 중복 실행하는 변이를 잡는다. 다중 접속점 시험은 한 무응답이 정상/거부 답을 막거나 다른 프로세스까지 죽이는 변이를 잡는다. 이 목록은 목적이며 실패한 전체 검증을 통과로 바꾸지 않는다.

### 리드에게 요청

- 새 세션은 같은 worktree·가지의 위 인계 커밋에서 재개하고 S3-X brief/scope 및 판정 28~39를 읽는다. 기존 꾸러미별 진행 표를 보존하고 미완 GATE부터 계속한다. 이번 세션은 인계 뒤 새 일을 시작하지 않는다.
- `unrun`, `planned_step`, `blocked_by`와 ControlLost의 선택 `step`을 전송 필드 정책의 새 철자 검토에 넘긴다. 구현 세션은 보호된 tools 정책을 고치지 않았다.
- 판정 38의 설계12·16·ACC-3.1 문장, 판정 30의 supply 그룹 표 등 앞 보고의 설계 요청은 리드가 병합 때 처리한다. 판정 39 계약 문서는 새 구현 세션이 범위 안에서 마무리한다.
- GATE 자동 근거와 독립 안전/프로토콜/결함 장치 대조를 분리해 판정하고, GATE 수용 전 실장비 연결·무장 비활성 원칙을 유지한다. 실제 COM·USB 재연결·전원 사건·첫 무장과 화면/IME 확인은 소유자 확인 필요다.
- 의존성·매니페스트·lock·정책 변경 없음. 외부 코드 가져옴 없음. 인계 시점에 사용자의 추가 답을 기다리는 질문은 없다.


## S3-GATE 핵심 gate

`target/s3-x/resume-core-gate-5.log`

```text
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```


## S3-ON 수용 근거와 남은 확인

- S3-GATE 커밋 위에서 Bench 대상, 선택한 역할의 드라이버 세션, 허가 검토와 안전 계획, 절전·콘솔·기록 실패 경로를 연결했다. BENCH에서 남긴 머리·끝 상태와 무장 거부의 종료 2, 미확인 우선 4를 접는다. 실제 COM과 장비 무장·안전 도달은 소유자 확인 필요다. 템플릿 드라이버 신원 질의와 CI 독립 안전화는 프로세스 감독 아래 127.0.0.1 가짜 피어에서 확인했다.
- `bench_run`의 다섯 시험은 장비가 없는 선택 또는 실장비 검증을 요구한 선택의 열기, 잠긴 장비에 대한 탐침, 읽은 줄 끝의 재구성, RUNNING 확인 뒤 성공 종료, 드라이버·신원 불일치 상태의 STOP 송신, 주소가 같은 이름 변경 장비의 기록 유실, DUT 없는 단독 안전화에서 목표 치환 유실을 잡는다. 단독 명령은 기록한 채널별 계획과 실제 열기 target으로 안전화한다.
- `multiple_reported_or_wired_endpoints_refuse_with_device_and_names`는 다중 끝점의 첫 항목만 쓰는 변이, `inherited_and_explicit_equivalent_targets_share_the_opening_value`는 같은 값의 단위 표기와 기본값을 다르게 읽는 변이, `recovery_requires_an_atomic_plan_and_keeps_old_bytes_readable`는 계획 없는 통전과 실패한 갱신의 기존 바이트 훼손을 잡는다.
- `last_arm_refusal_before_any_test_preserves_its_reason_and_code_precedence`는 무장 거부 뒤 종료 3이나 불명 채널보다 앞선 2를 잡는다. `only_a_verified_common_counter_can_narrow_event_evidence`는 장벽 전에 난 표본이 늦게 와서 판정을 만들거나 안전 시작 지연으로 증거를 좁히는 변이를 잡는다. 제품 벤치는 공통 시계 선언이 없으므로 어댑터 시각은 원천과 함께 보존한다.
- 묶음 C에서 읽은 원문은 실제로 들어온 비어 있지 않은 hex 덩어리이며 실제 시리얼 제어선 확인은 소유자 몫이다. 장비 하나의 다중 끝점·채널별 열기 목표·시계 선언·스트림 전달 상한은 판정 45·46·49·50의 4단계 후보다. 관문 이전 거부의 경계는 4dff90f FAIL, 8421b605 PASS, 이 커밋의 세 시점으로 확인할 수 있다.

## S3-ON 핵심 gate

`target/s3-x/on-core4.log`

```text
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```


### S3-CGb b1 수용 근거와 시험 변이

다이어그램의 timeline/table 시험은 지연·단일 표본·유지의 기준점 소실과 계획 길이를 실행 시각으로 표시하는 변이를 검사한다. canvas 시험은 창 없는 gpui에서 실제 그림 영역이 비지 않았음을 확인한다. 문제 패널의 표 시험은 심각도·층·범위의 고정 어휘와 원천을 대조하고 surface 시험은 주어진 모델 핸들을 보존하는지 확인한다. 계획 길이의 시계 이름은 판정 51의 상대다.

## S3-CGb b1 핵심 gate

`target/s3-x/b1-core2.log`

```text
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```


### 판정 55 수용 근거와 시험 변이

계약 56과 단계 카드의 길이 표기를 계획 · 상대로 고쳤다. 단계 카드 시험은 계획의 동작·대기·창에 가상 시계를 붙이는 변이를 검출한다. 다른 뷰의 실행 시각과 과거 S3-G1 커밋은 그대로다.

## 판정 55 핵심 gate

`target/s3-x/clock-core2.log`

```text
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```


### S3-CGb b2 수용 근거와 시험 변이

원문 뷰의 거부 진단 fixture, 글꼴 프레임 시험과 조립의 fixture/part3 및 stage3 시험이 새 공개 경계의 소속, 입력 자료와 팩 선택을 확인한다. 판정 54의 pack_places 없는 조립에서는 원문을 열고, 명령과 문제 패널의 모델이 생기는 변이를 검출한다.

## S3-CGb b2 핵심 gate

`target/s3-x/b2-core.log`

```text
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```


### S3-G2 수용 근거와 시험 변이

다이어그램의 네 본문 시험은 단일/지연 창의 혼동, 백만 번 반복의 전개, 겹치는 레인의 원문 위치 혼동, 외부 선택의 접힘 미해제·자기 선택의 중복 발행, 그룹 호출의 창 누락을 잡는다. 문제 패널의 실제 프로젝트·현재 키·1만 건 시험은 원문 위치 손실, 낡은 진단의 현재 표시 및 보이지 않는 행까지 생성하는 변이를 검출한다.

## S3-G2 핵심 gate

`target/s3-x/g2-core2.log`

```text
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```


### S3-GW1 수용 근거와 시험 변이

tests/projection의 실제 서비스 시험은 발행한 원천에서 손 기준 F1–F9, P1·P2 전체 구조를 대조한다. 프로필을 고르지 않았을 때와 선택한 파일을 읽지 못했을 때의 혼동, 대기 중 요청 번호 발급, 오래된 키나 닫힌 문서의 폼 발행, 줄이 없는 경우의 오류 소실, 폼 읽기에 따른 문서 판 변경을 검출한다. 시험 보조 함수에 대한 clippy 지적을 고친 뒤 핵심 gate를 다시 통과했다.

## S3-GW1 핵심 gate

`target/s3-x/gw1-core2.log`

```text
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```


### S3-G5a 수용 근거와 시험 변이

판정 53(3)에 따라 the_part2_commands_and_part1_are_every_registered_command의 총수에 새 다섯 명령(보기: 원문, 보기: 단계, 보기: 다이어그램, 작업공간: DUT 프로필 고르기, 문제: 문제 보기)을 더했다. 기존 제목과 포함 단언을 유지했다. stage3/views의 전환·패널·팩 부재·프로필 시험은 숨은 패널에 포커스를 주거나 완성과 uses 삽입을 두 이력으로 나누는 변이를 검출한다. stage3/edits는 손 폼 편집이 바깥 바이트를 바꾸거나 두 창 중 하나에서 글꼴 변경을 놓치는 변이를 잡는다. refused_fix와 highlight/fonts는 다른 문서의 수정 수용과 렌더가 다른 출처 값을 그리는 변이를 검출한다.

## S3-G5a 핵심 gate

`target/s3-x/g5a-core2.log`

```text
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```


### S3-CGc c1 수용 근거와 시험 변이

판정 53(1)에 따라 rpc의 기존 OS 대기가 알린 실제 종료 코드를 공유 future로 전달한다. StdoutClosed와 OS 종료는 독립 사건이다. V-1은 정식 제어 통로·재생 상대의 악수와 종료, 실제 프로세스를 기다리는 동안에도 시험 실행기의 now가 나아간다는 관찰을 대조한다. V-2는 선언된 형제 실행 파일과 제품 팩을 시험 설치 자리에 복사할 수 있는지 확인한다. 모델의 fixture/surface 시험은 받은 스냅샷을 다른 Arc나 기본값으로 대체하는 변이와 실행 원인을 합치는 변이를 검출한다.

## S3-CGc c1 핵심 gate

`target/s3-x/c1-core.log`

```text
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```


### S3-CGc c2 수용 근거와 시험 변이

창 없는 surface 시험이 실행 설정/패널과 결과 뷰에 전달한 서비스의 동일성과 고정 단계·아이콘을 확인한다. 계약 경계에서 다른 스냅샷을 만들거나 기록 미완과 첨부 불일치를 같은 일반 오류로 표시하는 변이를 검출한다. 기록 머리의 원천은 읽힌 경우에만 ShownRecord에 표기한다.

## S3-CGc c2 핵심 gate

`target/s3-x/c2-core.log`

```text
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```


### S3-G3 수용 근거와 시험 변이

station/session의 재생 시험은 악수 전후에 세션을 버렸을 때의 EOF, 정상 종료 요청, 가상 시간의 심장박동 개수와 OS가 확인한 종료를 대조한다. runs/replay는 거절·결과 불명·엔진 사망·재시도 없는 시작과 선택 범위를 구별한다. runs/results는 손 파일의 setup·teardown·그룹 검사 소속과 입력 저장소 오류를 보존하는지 확인한다. 판정 53(2)의 첨부 읽기는 기존 경로·한도를 지키며 사건 번호·원천과 해석 실패 원문을 보존한다.

## S3-G3 핵심 gate

`target/s3-x/g3-core2.log`

```text
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```


### S3-CGd d1 수용 근거와 시험 변이

판정 56의 거부 증거 (target/s3-x/d1-forbidden.log).

```text
[gate]   hbs_workspace: crates/hbs_workspace/src/run_inputs.rs:51: [machine-store-app] imports hbs_machine_store::write::MachineStore (forbidden: hbs_machine_store::write)
[gate] FAIL [layers]: 1 layer violation(s) (listed above)
```

허용되는 신뢰 읽기 표면을 공개하고 실행 입력과 레지스트리 보류 fixture의 계약 경계를 시험했다. machine-store-app의 금지된 쓰기 경로를 임시로 이름 댄 핵심 gate가 실제로 거부한 뒤 그 한 줄을 제거하고 정상 gate를 통과했다. 정책 변경 3ebc667e는 주도 세션의 커밋이다.

## S3-CGd d1 핵심 gate

`target/s3-x/d1-core.log`

```text
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```


### S3-GW2 수용 근거와 시험 변이

run_inputs의 실제 저장 시험은 손 run-import 다이제스트와 확인한 경로 순서, import 및 sim 모델의 미저장/재저장, 프로젝트 파일이 없는 폴더의 기록 위치, 현재 판과 이전 판을 대조한다. trust/adopt/seam은 핀과 신뢰 상태, 도달한 여러 명령이 공유하는 파일, 레지스트리 교체 때 오래된 완성을 검사한다. 세 저장 경로가 같은 임시 파일 번호를 쓴다. 판정 60에 따라 import를 작은따옴표로 고치고 CX-d 손 기준을 판 2로 올렸다. Node crypto와 .NET SHA256의 독립 계산 모두 전체 405d9eb8bbdbbf8c0e5f7e3c553ba44d0131901118c4835c42c281f23043ccc1이다. CLI 적재와 작업공간 분석이 실제 import를 찾아 같은 기준을 읽는다. 루트 테스트의 공통 행 한도, 읽을 수 없는 import와 64개 파일 한도, 일반 정적 진단의 구별, 다른 표기로 연 편집기의 실제 저장 자리도 시험했다.

### S3-GW2 수용 근거와 시험 변이

아래에서 `workspace`는 `crates/hbs_workspace`다.

| 수용 | 구현 | 시험과 잡는 변이 |
|---|---|---|
| 1. 사용자 팩·신뢰 | `workspace/src/registry.rs`의 `build`가 지정한 세 자리를 `hbs_files::load_registry`로 읽는다. `apply_trust`는 읽기 전용 `hbs_machine_store::read`의 결과를 제품 외 팩에 적용한다. 선택한 id·판·다이제스트와 일치하는 그룹 파일만 싣는다. | `workspace/tests/trust/mod.rs::exact_pin_and_machine_record_control_user_admission_without_changing_product_trust`는 스크래치 제품·사용자·프로젝트·신뢰 루트에서 핀·허용·제품 확인·손 다이제스트·고정 밖 항목을 단언한다. 다른 판의 그룹 바이트 혼입, 신뢰 파일이 없거나 읽히지 않을 때 Enabled 합성, 파일 수정 뒤 Changed 누락을 잡는다. |
| 2. 현재 저장된 실행 입력 | `workspace/src/analysis.rs`의 `Job::saved_inputs`, `Analysis::run_inputs`가 판·세대·작업·더러운 실제 입력을 확인한다. `workspace/src/run_inputs.rs::saved`가 DUT의 리프부터 부모까지 읽고 공통 `collect_run_inputs`와 `run_inputs_digest`를 쓴다. | `workspace/tests/run_inputs/mod.rs::saved_key_uses_the_shared_import_reference_and_dirty_inputs_block_it`가 NoDutProfile, Stale, Ready의 키·손 SHA·순서, 변경한 import와 시뮬레이션 모델의 정확한 Unsaved 경로, 저장 뒤 다른 키·SHA를 확인한다. `no_project_file_uses_the_open_folder_and_keeps_the_test_revision`은 테스트 자체의 편집·저장 판을 확인한다. |
| 3. 실행 폴더·엔진 자리 | `workspace/src/run_inputs.rs::run_folder`가 발견한 프로젝트 폴더 또는 연 폴더를 `hbs_files::run_folder_place`에 준다. `workspace/src/folders.rs::places_of`는 d1에서 설치 파일 곁의 `engine_path`와 사용자 자리를 전달한다. | 위 run_inputs 두 시험은 두 경우의 실제 경로와 아직 만들지 않은 기록 폴더를 확인한다. folders의 `the_places_are_passed_on`·`a_failed_call_keeps_its_folder_code_and_text`는 손으로 준 자리와 실패 세부를 지킨다. |
| 4. 닿는 팩 그룹 | `workspace/src/registry.rs::group_offers`, `workspace/src/derived.rs::with_pack_groups`가 선언된 명령과 물리 파일을 묶어 `hbs_plan::reached_pack_groups`에 준다. | `workspace/tests/adopt/mod.rs::the_plan_includes_only_reached_pack_files_and_shares_files_of_two_commands`가 호출 없는 테스트, 두 명령이 한 파일인 경우, 닿지 않는 파일 제외, 이중 제공 거부를 확인한다. |
| 5. 저장·import·한도 | `workspace/src/documents.rs::save_with`, `settings.rs::write_setting`, `ui_state.rs::save`는 공통 SaveTarget으로 작업을 시작하며 `disk.rs::save_app_file`와 공통 `hbs_files::save_file`을 쓴다. `beside.rs::Reader::import`가 공통 import 읽기·매핑을 부른다. `registry.rs::project_bytes`가 공통 Project 표로 크기·UTF-8·행을 확인한다. 문서의 바이트·행 수치 한도는 `errors.rs`에서 공통 상수를 쓴다. | `workspace/tests/adopt/mod.rs::project_inputs_report_the_shared_line_and_byte_limits_before_toml`, 위 run_inputs의 손 import 기준, `workspace/tests/temporary/mod.rs::the_three_writers_number_their_temporary_files_in_one_sequence`, 아래 판 시험. 첫 이름 충돌은 `hbs_testkit::supervise`의 독립 프로세스에서 일으킨다. 충돌 뒤 재시도·다른 임시 파일 덮어쓰기·설정/UI 작성자의 별도 카운터를 기존 단언이 잡는다. |
| 6. 레지스트리·완성 순서 | `workspace/src/registry.rs::finish`, `release_publication` 및 `src/fixtures`의 hold/release와 `analysis.rs`의 완성 발행 경로. | `workspace/tests/seam/mod.rs::held_registry_publishes_once_and_completions_keep_the_generation_they_used`는 붙잡기 전·후의 실제 레지스트리 세대와 두 요청의 완성 항목을 모두 확인한다. 앞세대 목록을 새세대로 표기하거나 이전 목록에 새 팩을 섞으면 실패한다. |
| 7. 단계 표지 제거 | 작업공간의 분석·저장 구현에서 단계 표지를 제거했다. | 핵심 gate와 최종 표지 대조. |

### 판정 59에 따라 옮긴 판 시험

세 시험의 종전 자리는 `crates/hbs_workspace/src/version.rs`, 새 자리는 `crates/hbs_files/src/save_version.rs`의 비공개 시험 모듈이다. 단계 3의 예외로 이 모듈만 고친다. 제품용 SaveVersion 표면은 그대로다.

| 종전 시험 | 새 시험 | 잡는 변이 |
|---|---|---|
| `the_version_of_bytes_fed_in_parts_is_the_version_of_the_bytes` | `version_chain_preserves_the_editor_contract_across_read_boundaries` | 읽기 조각의 폭에 따라 버전이 바뀜. 빈 조각, 1·7바이트, 64 KiB 경계 앞·위·뒤와 파일 전체 공급을 견준다. |
| `bytes_that_differ_at_the_piece_bounds_are_other_versions` | 같은 이름 | 뒤 조각이나 그 길이를 빼거나 빈 바이트를 파일 없음과 합침. |
| `a_version_is_the_chain_its_comment_defines` | 같은 이름 | 빈 파일의 SHA가 틀리거나, 앞 SHA의 철자와 실제 한 조각 바이트의 연결 대신 다른 해시를 씀. |

실제 저장과 비교는 `workspace/tests/documents2/overwrite.rs`의 `an_overwrite_of_the_version_seen_writes`, `an_overwrite_of_a_version_that_changed_again_writes_nothing`, `the_version_of_a_large_file_is_the_version_of_all_its_bytes`가 지킨다. 기존 `workspace/tests/lines/limit.rs::a_line_of_the_limit_opens_and_one_byte_more_does_not`는 65,536바이트 뒤의 단독 CR가 편집 문서 한 줄의 65,537번째 바이트라는 계약도 검사한다. 편집 문서의 줄은 계약 13/27의 TextDocument, 입력 팩·프로젝트 파일의 줄은 계약 26의 해당 표대로 센다.

### S3-GW2 수용 근거와 시험 변이

| 시험 | 잡는 변이 |
|---|---|
| `a_saved_test_that_exceeds_the_cli_line_limit_keeps_its_input_error` | 편집기에서 저장한 테스트의 행이 실행 한도를 넘어도 Ready가 되는 결함. |
| `unread_imports_and_the_closure_limit_name_the_failed_input` | 읽을 수 없는 import나 64개 파일에서 잘린 경로가 사라지거나, 관련 없는 정적 진단까지 입력 읽기 실패로 바뀌는 결함. |

## S3-GW2 핵심 gate

`target/s3-x/gw2-core2.log`

```text
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```


### S3-G3 입력 적재 보정 수용 근거와 시험 변이

여러 파일이 가져온 같은 원문은 머리의 경로별 항목을 모두 보존하면서 다이제스트당 한 번 읽는다. 판정 행이 원문 줄을 찾을 때 저장 순서 전체를 매번 탐색하지 않는다. repeated_digests_read_once_but_keep_their_header_positions_and_error_paths는 실제 파일을 [1, 1, 1]회만 읽는지, 같은 텍스트 Arc인지, 첫 오류와 뒤 경로 및 다시 열기 때 변경을 검사한다. constructed_results_keep_duplicate_values_and_return_the_first_one은 공개 생성자에서 첫 항목의 성공·실패를 뒤 항목으로 바꾸거나 없는 digest를 성공으로 내면 실패한다.

## S3-G3 입력 적재 보정 핵심 gate

`target/s3-x/g3-input-core.log`

```text
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```


### 판정 62 탐색 계약 수용 근거와 시험 변이

기록 줄로 가는 요청마다 번호를 배정한다. 앱 조립은 실제 Documents::open의 응답 id에 해당하는 판을 비교하고 문서·줄 또는 실패 원인을 같은 번호로 돌려준다. 문서 열림 사건과 일반 탐색의 기존 공개 사용법은 보존했다. a_recorded_path_with_a_parent_segment_reveals_the_existing_source_tab는 새 탭이나 잘못된 캐럿, simultaneous_line_requests_keep_their_numbers_and_the_latest_caret는 뒤늦은 이전 응답의 이동, recorded_navigation_answers_with_the_open_gone_and_comparison_causes는 열기·사라짐·비교 한도의 원인이 지워지는 변이를 잡는다.

### 판정 62 탐색 계약 수용 근거와 시험 변이

an_unrelated_document_open_cannot_answer_the_recorded_request는 다른 문서를 동시에 열어 생긴 Documents 성공을 기록 줄 탐색의 답으로 쓰는 변이를 잡는다. 열린 뒤 줄이 사라져 비교가 실패하면 새 탭이나 캐럿 이동은 없고, 같은 문서를 여는 다른 요청에서도 쓸 수 있도록 Documents의 문서 id를 보존한다.

## 판정 62 탐색 계약 핵심 gate

`target/s3-x/nav62-core.log`

```text
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```


### S3-G4 수용 근거와 시험 변이

실행 설정은 Analysis::run_inputs의 현재 키를 직접 확인하며 저장이 완료된 실제 판이 발행된 뒤 시작한다. 모델의 거부 사유와 검사·반복·증거·끝 상태·미완·첨부의 원천을 결과에 보인다. 결과에서 기록 당시 바이트와 현재 문서의 줄을 비교해 같음·옮겨짐·사라짐·비교 한도를 구별하고, 이동할 수 없는 줄에는 이동 요청을 보내지 않는지 시험한다. 판정 62로 기록 원문과 줄을 번호 있는 요청으로 넘기고 해당 번호의 문서·줄과 실패만 수용한다. 파일별 준비·테스트·정리의 순서를 유지하고 지연된 이력 갱신에서도 눈에 보인 폴더를 연다.

### S3-G4 수용 근거와 시험 변이

아래에서 `run`과 `results`는 각각 `crates/hbs_view_run`과 `crates/hbs_view_results`다.

| 수용 | 구현 | 시험과 잡는 변이 |
|---|---|---|
| 1. 패널·시작·정지 | `run/src/panel.rs::RunPanel::show`, `stop`, `render`가 실제 Runs/Station으로 단계·현재 DUT·현재 프레임·요청과 종료를 그린다. 시작 거부는 엔진 응답의 메시지를 그대로 쓴다. | `run/tests/run/mod.rs::run_panel_keeps_the_simulation_source_frames_and_separate_stop_states`가 시작/실행/정지 요청/끝/결과 불명에 실제 프레임과 프로필, 정지 가용성, 꺼진 시작의 이유를 견준다. 아래의 실제 제어 대화록 시험은 시작 거부 패널의 글을 엔진 메시지와 직접 견주고 종료 코드를 지어내지 않았음을 본다. |
| 2. 설정·저장하고 실행 | `run/src/settings.rs::choices`, `set_confirm`, `confirm`. 현재 분석과 문서·선택으로 네 범위를 만들고 세대를 지켜 낡은 선택을 버린다. `run/src/launch.rs::advance`, `current_inputs`, `doc_event`, `station_event`가 저장한 문서·판, 프로젝트입력·DUT 문맥 키, 세션 준비의 입력 다이제스트를 확인한 뒤 한 번만 시작한다. | `four_scope_choices_follow_the_current_outline_and_stay_in_one_file`, `failed_save_keeps_foreign_bytes_and_starts_no_session`, `saved_current_input_opens_one_session_and_reuses_the_selection`가 실제 Documents, Analysis, Station, Runs를 사용한다. 저장 실패 후 남의 바이트와 Idle, 시작 시 디스크와 저장한 판·다이제스트, 같은 선택으로 다시 실행·두 세션의 journal을 본다. |
| 3. 기록의 증거와 상태 | `results/src/record.rs::read`, `words.rs::stage`·`verdict`·`evidence`. 실제 RefusalStage나 머리 target으로 단계·원천을 정하고 각 행의 Fold 판정과 직접 받은 VerdictEvent, 출처·표본, 반복, 끝 상태·이유를 담는다. 첨부는 선언·사건 번호·원천·각 줄의 원문·실패를 보존한다. | `results/tests/results/mod.rs::recorded_evidence_channels_history_and_actual_stage_survive_presentation`가 사건 전체·원천·끝 상태·행 없는 두 거부의 머리를 비교한다. `hand_iterations_and_absent_judgements_remain_distinct_from_attachment_faults`가 세 회차 각각의 변수와 동일 StepRef의 검사·원본 사건, 첨부 오류·원문과 판정 없음을 본다. `suite_setup_and_teardown_surround_the_recorded_test_and_evidence`는 파일 준비와 정리 사이의 세 테스트 순서와 손 판정, 모든 사건 번호·원천·증거의 기록 순서를 확인한다. `many_results_are_virtual_and_unjudged_reasons_survive`가 skipped/inconclusive의 실제 이유와 성공 아이콘으로의 변조를 잡는다. |
| 4. 기록에서 현재 줄로 | `results/src/record.rs::compare`가 입력 다이제스트, 실행한 원문, 열린 문서의 현재 스냅샷을 공통 `compare_lines`로 비교한다. `results/src/view.rs::compare`·`follow`가 세대를 확인하고 사용자가 고른 행에 대해 이동을 요청한다. | `open_compare_follow_edit_delete_and_limit_keep_korean_crlf_identity`가 한글·CRLF의 같은 줄·삽입 뒤 옮겨진 줄·삭제·비교 한도를 확인한다. Enter로 실제 Tree와 Navigator를 통과한다. 기록 원문과 물리 줄을 담은 번호 요청이 나가며 열린 뒤 그 번호로 실제 문서 id·LineId를 받는다. 사라짐과 비교 한도는 이동 없는 알림이다(판정 62). |
| 5. 가상화 | `results/src/record.rs::Items`와 `results/src/view.rs::render`가 고정 높이 Tree와 해당 paint가 만든 행 수를 쓴다. | `many_results_are_virtual_and_unjudged_reasons_survive`가 10,000개 판정 줄·한 테스트 머리를 가진 결과를 열고 실제 한 프레임에 그린 행이 1 이상 100 미만인지 검사한다. |
| 6. 단계 사본 | 패널과 실행 설정은 `run/src/lib.rs::STAGE`, 결과의 시뮬레이션 행은 `results/src/words.rs::stage`에서 자기 크레이트의 STAGE를 쓴다. | c2의 `run/tests/surface`와 `results/tests/surface`가 UX의 글·아이콘·초기 프레임을 본다. G4는 실제 패널·설정·결과 행·원천을 각각 손 글과 견준다. |
| 7. 단계 표지 제거 | 두 뷰의 공개 오류에서 단계 표지를 없애고 실제 모델과 키트에 연결한다. | 두 뷰의 Rust 구현과 시험에서 단계 표지가 사라졌고 이 행의 핵심 gate가 통과했다. |

### S3-G4 수용 근거와 시험 변이

| 시험 | 잡는 변이 |
|---|---|
| `tree_rows_name_stimulus_verification_and_the_clock_of_each_recorded_interval` | 가상 목록의 실제 문구에서 자극 미확인과 능력별 확인 수준 또는 구간의 위치와 시계가 빠짐. |
| `clicking_the_visible_history_row_while_its_replacement_is_being_built_opens_its_folder` | 새 이력을 계산하는 동안 앞서 그린 행을 클릭했을 때 같은 색인의 다른 폴더가 열림. |
| `opening_an_earlier_result_link_does_not_undo_the_users_later_navigation` | 먼저 고른 닫힌 문서의 늦은 열기가 나중에 고른 줄로의 이동을 되돌림. |
| `two_files_keep_their_own_setup_test_evidence_and_teardown` | 두 파일의 같은 줄 번호에서 소속과 준비·정리 순서가 뒤섞임. |
| `a_record_path_uses_its_own_open_answer_and_forgets_the_alias_on_close` | 다른 번호·이미 닫힌 문서·교체된 기록의 응답을 현재 행으로 적용함. |

## S3-G4 핵심 gate

`target/s3-x/g4-core2.log`

```text
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```


### S3-CGd d2 수용 근거와 시험 변이

앱 입력에 둔 엔진 자리를 보존하고, 테스트용 설치가 실제 엔진·시뮬레이터·제품 팩 및 두 테스트를 포함하는지 검사한다. 손 명령 제목과 원천, 저장 뒤 바이트, 원문 줄 위치는 구현이 생성한 값으로 기준을 만들지 않는다. 판정 58의 단독 창 닫기 통제 조건을 계약 49.33에 기술했다.

## S3-CGd d2 핵심 gate

`target/s3-x/d2-core.log`

```text
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```


### S3-G5b 수용 근거와 시험 변이

정식 hbs.exe와 hbs-sim.exe로 저장 후 두 테스트 통과와 시뮬레이션 원천, 결과 줄 이동, 다시 실행의 다른 기록 폴더, 디스크 입력 다이제스트 불일치 거부를 확인한다. 창 닫기 한 사례만 hbs-sim-faults의 손 계획 main/set/occurrence=1/no_reply를 사용한다. 실제 테스트 진행 프레임 뒤 창을 닫고 ControlLost EOF, 안전 지령, 채널 끝 상태, tail, OS 종료 및 다음 시작 이력의 중단을 검증한다. 정상 종료 단언에 시간 지연이나 강제 종료를 쓰지 않는다. 판정 61대로 첫 호출의 송신 여부를 기다리지 않고 두 차례에서 공통인 중단 결과를 확인한다. 시험 감독기가 자식 프로세스 종료를 확인하고 hbstudio의 단계 표지를 최종 대조한다.

## S3-G5b 핵심 gate

`target/s3-x/g5b-core.log`

```text
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## 3단계 구현 마감

## 관문과 켜는 커밋

| 차례 | 근거 | 읽기 |
|---|---|---|
| S3-GATE 중간 인계 | `4dff90f0` | clippy에서 FAIL. 위치별 일부 시험 통과는 전체 통과로 세지 않는다. |
| S3-GATE | `8421b605` | 판정 38–42, G1–G7과 I1–I13, 결함 시뮬레이터·두 실제 대본 상대·부모 단독 종료·디스크 의도를 연결한 core PASS. |
| S3-ON | `a62bc3c5` | 관문 PASS 뒤 제품 벤치 대상·무장과 단독 safe·probe 연결. 실제 드라이버와 127.0.0.1 상대를 지나는 시험 및 스크래치 저장소 호스트 시험. |
| 독립 검토 | R1·R2·R4 | ADR 0034와 판정 25가 같은 구현 세션을 허용했다. 계약 글에만 대는 결함 장치 검토, 안전·프로토콜 검토, 켜기 전 우회로 대조, 묶음 C 동결 기록은 주도 세션 몫이다. R3은 소유자의 실제 장비 확인이다. |

G1은 판정 38대로 위치별로 읽는다. 준비 결함은 오류, 본문 결함은 실패·판정 불가·중단이다. 정리 결함은 위치·종류와 정리 실패를 남기고 뒤 정리와 안전화를 계속한다. 끝 안전의 확인 실패는 채널 이름과 종료 4가 남는다. 준비 뒤의 미실행 검사, 제어 EOF·PortLost 비상 길, 이전 본문 실패의 미평가 줄의 차이는 판정 39–42에 있다. 이를 요구사항 ACC-3.1과 설계 12·16장에도 반영할 소유자는 주도 세션이다.

## ACC와 대표 시험

관문 행의 전체 시험·계약·확인 수준은 [safety-gate.md](../../../g1/docs/interfaces/safety-gate.md) 1–3절, 기준표는 [requirements.md](../../../g1/docs/spec/requirements.md) 4장이다. 아래 관문 행은 표에서 대표 시험 하나를 골라 현재 Rust 함수의 존재까지 대조했다.

| ACC | 행 | 구현에서 확인한 범위 | 대표 시험 |
|---|---|---|---|
| 3.1 | G1 | 자동 확인(위치별 순수 입력과 실제 결함 시뮬레이터) | [every_generated_call_position_crosses_reply_faults_loss_and_control_eof](../../../g1/crates/hbs_cli/tests/gate/positions.rs) |
| 3.2 | G2 | 자동 확인(사전 거부·실행 중 거부) | [real_simulator_confirms_safety_and_guards_refuse_static_and_foreign_values](../../../g1/crates/hbs_cli/tests/gate/runs.rs) |
| 3.3 | G3 | 자동 확인(실제 제어 파이프·주입한 시계) | [eof_during_an_energized_exchange_safes_and_records_the_end_and_tail](../../../g1/crates/hbs_cli/tests/control/mod.rs) |
| 3.4 | G4 | 자동 확인(부모 단독 종료·저장 계획·막힌 호출·flash 유예) | [ending_only_the_engine_owner_keeps_the_adapter_alive_for_saved_plan_and_flash_grace](../../../g1/crates/hbs_cli/tests/gate/crash.rs) |
| 3.5 | G5 | 자동 확인(두 상대·엔진·디스크 일지와 안전 전용 재시작) | [a_stalled_peer_keeps_its_intent_while_the_other_confirms_and_settles](../../../g1/crates/hbs_cli/tests/gate/rehearsal.rs) |
| 3.6 | G6 | 자동 확인(보호 되읽기·홍수·시간 경계) | [rejected_protection_readback_is_tightened_and_confirmed_before_refusal](../../../g1/crates/hbs_engine/tests/stage_three/arming.rs) |
| 3.7·3.17 | G7 | 자동 확인(스크래치 저장과 점유 프로세스, 2절의 낮춘 확인) | [real_orphan_keeps_file_and_lock_until_full_first_seen_deadline_and_preserves_intents](../../../g1/crates/hbs_cli/tests/gate/orphans.rs) |
| 3.8 | N4w·N4c·N4e | 실 엔진의 제어 대화록, 시작 전 거부·시작 뒤 거부·답 전 상실, 심장박동, 진행 credit과 끝남. N4e `ba2722f4`. | [실제 엔진과 시뮬레이터의 손 대화록·기준 기록 대조](../../../g1/crates/hbs_cli/tests/control/mod.rs), [실제 클라이언트](../../../g1/crates/hbs_engine_client/tests/real/mod.rs), [재생 상대](../../../g1/crates/hbs_engine_client/tests/replay/mod.rs) |
| 3.9 | N5c·N6c·N6 | `873658c2`에서 네 템플릿과 외부 demo 0.2.0의 실제 제품 드라이버·독립 시뮬레이터 적합성. 잘못된 기술 파일·잘못된 쌍둥이의 거부. 루프백은 허용된 시험에서만 사용. | [shipped_templates_and_demo_pass_against_the_product_driver_and_independent_simulator](../../../g1/crates/hbs_cli/tests/pack_commands/mod.rs), [프로세스와 독립 상대](../../../g1/crates/hbs_link/tests/conformance_process/mod.rs) |
| 3.10 | G3·G4·G5b | 창 없는 실제 앱 조립에서 정식 엔진·시뮬레이터로 두 테스트 통과, 이동, 재실행, 변경 입력 거부를 확인했다. 창 닫기 사례는 판정 58의 결함 시뮬레이터를 썼다. | `crates/hbstudio/tests/run/real.rs`, `crates/hbstudio/tests/run/close.rs` |
| 3.11 | G1·G2·GW1·G5a | 바이트 인자 편집, 가상 행, 문제의 층과 이동, 같은 분석 키의 투영·폼 및 앱의 문서·선택·이력·DUT 전환을 각 행의 핵심 gate로 확인했다. | `crates/hbstudio/tests/stage3/`, G5a `268b9696` |
| 3.12 | N7 | `ddf7d31b`의 중단점·재생 표·실행 중 위치 거울. 계획·실행 중 위치와 시계·조작 상태를 구별한다. | [조작 표](../../../g1/crates/hbs_debug/tests/tables/mod.rs), [동작](../../../g1/crates/hbs_debug/tests/behavior/mod.rs) |
| 3.13 | GATE·ON 및 주도 세션 | 켜는 커밋 `a62bc3c5` PASS. 실제 소비자·정책 등록과 최종 동결 기록은 아래 전제에 따라 별도 확인한다. | [벤치 호스트·탐침·단독 safe](../../../g1/crates/hbs_cli/tests/bench_run/mod.rs), wire 24·25절 및 아래 표 |
| 3.14 | 소유자 | 실제 Windows 화면과 입력의 2차 확인표. 창 없는 GPUI 시험은 자동 확인 범위다. | 설계 16장 3.8, G 부록 4.11, ux 12절 |
| 3.15 | 소유자 | **소유자 확인 필요(장비 없음).** 실제 COM 포트·제어선과 신원 질의. 4단계 첫 무장 전 동작 탐침 별도. | ADR 0030 결정 5·6, ADR 0032 D |
| 3.16 | N1 | `1fe8ab03`의 감독 아래 SafeOnEof·프로세스 신원·종료. G4는 엔진만 종료한 결합을 더한다. | [SafeOnEof 프로세스 시험](../../../g1/crates/hbs_rpc/tests/transport/safe_eof.rs) |
| 3.17 | N3·GATE | `ff96caa5` 및 `8421b605`에서 모의 충돌 뒤 살아 있는 의도·채널, 고아 종료 관측과 자원 점유를 대조. | [실제 파일·포트 점유와 기록부](../../../g1/crates/hbs_cli/tests/gate/orphans.rs) |
| 3.18 | I1 | 자동 확인(선언한 해제와 범위 끝) | [declared_release_is_stored_before_on_and_kept_until_a_successful_release](../../../g1/crates/hbs_engine/tests/stage_three/releases.rs) |
| 3.19 | I2 | 자동 확인(손실 없는 큐 여유와 stderr) | [launched_reserve_keeps_normal_events_after_lossy_and_stderr_floods](../../../g1/crates/hbs_rpc/tests/transport/reserve.rs) |
| 3.20 | I3 | 자동 확인(선언 검사와 실행 거부) | [each_case_of_the_safe_verb_rule_decodes_with_one_finding_per_fault](../../../g1/crates/hbs_catalog/tests/gate_rules/mod.rs) |
| 3.21 | I4 | 자동 확인(제품 신원·띄우기 전 거부·무장 거부) | [only_the_id_the_version_and_the_digest_of_an_entry_are_product](../../../g1/crates/hbs_files/tests/product_check/mod.rs) |
| 3.22 | I5 | 자동 확인(17.7절 표의 자동 검사, 독립 대조는 리드) | [instrument_minimum_refuses_but_dut_minimum_is_only_noted](../../../g1/crates/hbs_engine/tests/stage_two/guard.rs) |
| 3.23 | I6 | 자동 확인(시계 출처와 관측 구간) | [only_a_verified_common_counter_can_narrow_event_evidence](../../../g1/crates/hbs_engine/tests/stage_three/interruption.rs) |
| 3.24 | I7 | 자동 확인(링크 수신과 기존 대화록·원문 기록) | [stream_faults_with_the_replay_peer](../../../g1/crates/hbs_cli/tests/streams/mod.rs) |
| 3.25 | I8 | 자동 확인(형식과 굽기 전체 영역) | [bytes_of_no_declared_format_that_are_neither_elf_nor_hex_are_refused](../../../g1/crates/hbs_files/tests/images/mod.rs) |
| 3.26 | I9 | 자동 확인(너비 선언과 주소 구간) | [span_is_a_width_of_an_address_parameter_of_a_destructive_verb](../../../g1/crates/hbs_catalog/tests/gate_rules/mod.rs) |
| 3.27 | I10 | 자동 확인(정격과 DUT 하한) | [min_from_names_the_side_of_the_minimum_and_the_rating_floor_stays_seen](../../../g1/crates/hbs_bench/tests/ratings/mod.rs) |
| 3.28 | I11 | 자동 확인(무효화 뒤 다시 읽기) | [on_and_clear_trip_reread_after_same_time_device_invalidations](../../../g1/crates/hbs_engine/tests/stage_three/durability.rs) |
| 3.29 | I12 | 자동 확인(보낼 항목 없음·열린 채널 이름 보존) | [a_position_that_sends_nothing_has_no_safing](../../../g1/crates/hbs_engine/tests/stage_two/declarations.rs) |
| 3.30 | I13 | 자동 확인(송신 차선 포화·연결 종료) | [queue_full_notifies_without_consuming_events_and_preserves_the_terminal_fault](../../../g1/crates/hbs_rpc/tests/transport/termination.rs) |

Q1–Q7은 위 관문 계약 표의 별도 행이다. Q3의 모든 `CheckedCall` 생산/소비 경계와 Q1의 우회 부재, I5의 가드 표는 자동 검사와 별도의 독립 검토 칸이 있다. G7의 두 번째 엔진 잠금과 트리 종료 뒤 기록부는 주입한 저장소의 호스트 함수 및 실제 testkit 점유 프로세스로 확인했다. 제품 PC의 저장소를 바꾸는 실제 엔진 둘을 열어 얻은 증거로 계산하지 않는다.

## 묶음 C 동결 전 대조

제어 판과 오래된 바이트, 코덱 원문·미지 필드 처리는 [hbs_wire.md](../../../g1/docs/interfaces/hbs_wire.md) 24–27절을 따른다. 손 기준 판은 `hbs-transcript 1 control` 및 `hbs-lines 1 bundle C`다. 다음 주장의 “프로세스”는 명명한 시험에서 역할 사이에 실제 송수신이 있다는 뜻이다.

| 멤버 또는 메서드 | 관찰한 프로세스와 한계 |
|---|---|
| `device.cancel`의 `call` | adapter의 실제 별도 서빙 프로세스에서 막힌 호출·취소·안전 순서·중복 금지를 확인한다. 제품 적합성 벡터도 취소를 쓴다. [서빙](../../../g1/crates/hbs_adapter/tests/serving/mod.rs) |
| `device.kick`의 `device` | 손으로 선언한 드라이버 기술 파일을 읽는 실제 `hbs-driver-std.exe`에서 막힌 읽기 중 kick 바이트를 확인한다. 별도 adapter 서빙은 실패 kick 뒤 안전화·종료를 확인한다. 실제 계측기 watchdog은 미검증이다. 실린 네 템플릿과 demo의 적합성에서 kick 선언이 없으면 보낼 바이트도 없다. [제품 드라이버](../../../g1/crates/hbs_driver_std/tests/runtime/mod.rs), [서빙](../../../g1/crates/hbs_adapter/tests/serving/mod.rs) |
| `device.health`의 `device`, `status`, `detail?` | 같은 제품 시험이 손 raw 입력을 healthy/unhealthy/unknown으로 대조한다. 제품 팩 적합성은 선언 없는 실제 어댑터의 unknown·이유·장비 IO 없음도 확인한다. [제품 드라이버](../../../g1/crates/hbs_driver_std/tests/runtime/mod.rs), [적합성의 요청과 검사](../../../g1/crates/hbs_link/src/conformance/runner/calls.rs) |
| `tunnel.write/read`의 `tunnel`, `bytes` | 실제 제품 드라이버 ↔ 호스트의 메모리 상대, 독립 시뮬레이터. EOF 안전 바이트·순서까지 대조한다. [제품 적합성](../../../g1/crates/hbs_cli/tests/pack_commands/mod.rs), [양방향 기준](../../../g1/crates/hbs_link/tests/conformance_process/mod.rs) |
| `initialize` 답 `eof_deadline_ms?`, `latency_bound_ms?` | 실제 별도 adapter 응답의 두 값을 검사한다. 뒤 값은 저장 안전 계획의 **시작** 지연이며 표본 전송 시간에 쓸 수 없다(판정 50). [실제 initialize 단언](../../../g1/crates/hbs_adapter/tests/serving/support.rs) |
| `device.safe` 답 `channels[].reason? {kind,detail?}` | explicit safe와 EOF 안전화가 같은 지령 실패·이유를 내고 다음 채널을 계속함을 별도 서빙·시뮬레이터에서 확인한다. [이유를 확인하는 서빙](../../../g1/crates/hbs_adapter/tests/serving/mod.rs) |
| `device.open` 답 `received?` | 판정 44. 실제 제품 드라이버와 루프백 바이트 상대에서 받은 원문·줄 끝을 신원 객체와 구분한다. 전송이 읽지 않으면 생략된다. [탐침](../../../g1/crates/hbs_cli/tests/bench_run/mod.rs), [손 대화록](../../../g1/fixtures/s3/transcripts/probe-open.lines) |
| `device.open` 답 `control_lines? {cts,dsr,ring,carrier}` | **값이 있는 응답의 제품 프로세스·실제 COM 관측 미확인.** 손 코덱 기준에 네 bool이 있고 제품 터널은 멤버 부재를 검증한다. 실장비 COM 제어선이 드라이버·탐침에 들어오는 동작은 소유자 몫이다. [손 기준](../../../g1/fixtures/s3/transcripts/variants.lines), [터널 런타임](../../../g1/crates/hbs_driver_std/tests/runtime/mod.rs) |
| `engine.initialize`, `run.start`, `run.stop`, `engine.heartbeat`, `run.progress`, `run.credit`, `run.finished`, `engine.shutdown` | 실제 엔진의 손 대화록과 가린 s1_boot 기록, 실제 클라이언트의 손 요청·응답 검증. 시작 불명은 응답을 잃은 클라이언트 상태다. G 제품의 실소비자는 G3와 G5b의 병합·검증을 기다린다. [실제 엔진](../../../g1/crates/hbs_cli/tests/control/mod.rs), [실제 클라이언트](../../../g1/crates/hbs_engine_client/tests/real/mod.rs), [재생 상대](../../../g1/crates/hbs_engine_client/tests/replay/mod.rs) |

1. 실제 프로세스와 손 대화록·코덱의 양방향 검증, N4e의 가린 `s1_boot` 기록, 제품 네 템플릿과 demo 2부의 녹색 벡터, 안전 관문은 위 N 커밋에서 확인했다. G3·G5b는 제어를 실제 엔진 프로세스에서 소비했고 각 행의 핵심 gate가 통과했다.
2. 현재 [wire-fields.txt](../../../g1/tools/policy/wire-fields.txt)와 [wire-keys.txt](../../../g1/tools/policy/wire-keys.txt)는 묶음 B까지의 목록이다. S3-X는 둘 다 보호 경로다. wire 25.5의 특유 철자·일반 철자와 record의 새 필드, 판정 39–40의 `unrun`, `blocked_by`, `planned_step`, `step`, `engine_release`, 판정 44의 `received`를 주도 세션이 기존 등록과 대조해 반영한다. 사용자 데이터와 미지 필드 시험의 예시 키는 개별 검토한다. 이 검증과 wire 새 동결 절·등록부 3.4와 5절의 기록이 남는다.
3. 판정과 ADR 0032 I.4에 따라 3단계에 제어 “안전 상태로”는 정의하지 않았다. 이를 제품 소비자 없는 동결 메시지로 적은 옛 N 초안은 폐기됐다. `driver.discover`·벤치 제어·안전 화면 키는 4단계, 디버그는 5단계 확장이다. USB 재연결 알림은 4단계 transport의 생산자 후보이며 현재는 주입한 엔진 사건까지다.

## S3-D 및 주도 세션에서 처리할 문서와 한계

| 자리 | 근거 및 후속 |
|---|---|
| 설계 3장 supply@1 | 판정 30.3대로 protection_state(voltage,current), watchdog_state(state,period), set_ovp/set_ocp/arm 뒤 확인 읽기를 그룹 표에 반영한다. 호스트 스케줄링과 실제 watchdog·OVP/OCP 계측은 소유자 몫이다. |
| 설계 11장 및 품질 규칙 ER-6·ER-7·WU-10 | CX b에서 hbs_files가 파일 비교·임시 쓰기·교체, hbs_workspace가 문서 상태·판·사건을 소유하도록 요청했다. GW2 실제 채택 뒤 공통 한도와 저장 계약을 연결한다. |
| 설계 12장·16장 및 requirements 4장 | 판정 38의 G1 위치별 기대를 반영한다. 16장 3.1 끝 조건 2의 ‘제어·디버그·탐색’은 지금도 ADR 0032 I의 단계 분담과 어긋나서 정리가 필요하다. 16장 3.9 #29의 hbs_text 참조는 판정에 따라 10.9절을 가리킨다. 요구사항의 자동·소유자·미확인 상태와 계약 등록부의 3.4 및 5절은 최종 검증·동결에 맞춘다. |
| 설계 14장 desk3 | relay1의 baud/dtr/rts는 relay8이 settings 스키마를 선언하지 않아 UnknownKey다. 필요한 직렬 상수·설정은 소유 장비의 선언을 확인하고 정한다. 안전 위치와 템플릿 때문에 14장의 safe 표를 고치는 요청은 판정 29에서 해소했다. |
| 정책 경로와 단계 훑기 | wire 두 파일의 새 철자, ADR 0032 O의 쌍둥이→hbs_bench descriptor/template 금지 경로, 장비 쪽 invoke의 CheckedCall 생산·소비와 터널 타입의 예외, 기록 경로 고유 필드를 최종 점검한다. PC 저장 읽기 예외는 판정 56의 커밋이 반영했으므로 중복 요청할 일이 없다. |
| 4단계 이후 | 31의 같은 접속점 장비 간 교차 안전 순서, 45의 장비 하나·여러 끝점, 46의 채널별 open target, 49·50의 시계 선언과 독립적인 스트림 전달 상한을 인계한다. 3단계는 다수 끝점이나 다른 유효 target을 거부하고, 제품 드라이버 시각을 시계 이름과 보존하며 장벽·호스트 수신 시각만으로 판정한다. 프로젝트·역할에 따른 출력 자리는 공통 계약에서 구한다. |
| 입력·위치 표현 | 준비 원인과 계획 경로, 기존 본문 실패 뒤의 미평가 경로 및 정리 중 제어 상실의 명시 범위(38–42)를 보존한다. 두 미평가 표기의 통합은 기록 판을 바꿀 다음 단계 후보다. 계획 구간에는 위치 ‘계획’과 시계 ‘상대’가 쓰인다(51·55). |
| 적합성·가짜 상대 | L-CONF-PARSER은 드라이버와 상대가 공유하는 템플릿 해석의 결함을 놓칠 수 있는 한계다. L-CONF-EOF-REPLY, L-CONF-BLOCKING-READ, L-CONF-STREAM-PARAM의 실제 권한과 증거는 conformance.md에 있다. EOF 후 응답을 발행할 수 없어 저장 안전 바이트와 특정 종료 밖에 보지 못하는 벡터의 수준을 지킨다. 외부 팩 코드 드라이버 실행과 실장비 검증은 주장하지 않는다. |
| 복구·시리얼 | 잠금의 별칭 주소·USB 재연결 뒤 COM 번호 변경은 28절 한계다. owner PID와 생성 시각이 확인된 고아만 다룬다. Win32의 동기 open·설정 안에서 커널 드라이버가 멎은 경우 이 계층이 그 호출을 취소할 수 없다. 물리 DTR/RTS 파형·RTU 타이밍·Windows 지터는 확인되지 않았다. |

**단계 표지.** 위 기준 트리의 `crates/**/*.rs`를 대조했을 때 `NotInThisStage`는 0개였다. `NotSupportedYet`는 hbs_plan의 제품 파일 `src/kind.rs`, `src/observe.rs`, `src/preflight.rs`와 이 크레이트의 시험 8개 파일에만 있다. 코드 명령은 5단계 거부 사유로 유지한다. 보호된 `tools/policy/names.json`의 `stageEndCrates`에는 hbs_plan과 hbs_cli가 있으나 hbs_cli의 실제 철자는 없다. 주도 세션이 허용 목록에서 hbs_cli를 빼는 설계 16장 3.1의 제안을 판정한다. 마지막 커밋에서도 Rust 소스를 다시 훑었다. 정식 StageEnd는 주도 세션이 수행한다.

## 소유자 확인과 단계 종료 순서

- ACC-3.14 2차 화면 확인표에는 하위 보기의 탭과 포커스, 단계 카드/레인/반복, 명령 폼의 한글 IME와 긴 설명, 문제의 층·낡음, 다이어그램 선·글자·상대 시간, 실행 설정의 저장하는 동안의 글, 실행 중 프레임, 결과의 UTC·증거·원천·미확인과 옮겨진 줄, 실제 F4·Shift-F5·Ctrl-Shift-F5·Ctrl-Shift-M, 세션 밖 F5·F6·F11, 실행 중 창 닫기의 응답성을 넣는다. 시각 배치와 실제 Windows의 키·전원 사건은 gpui 시험으로 판정할 수 없다.
- ACC-3.15는 장비가 생긴 뒤 읽기 전용 COM·신원 질의와 제어선 표시를 확인한다. 실제 작동·안전 도달과 첫 무장 전 동작 탐침, 정전·호스트 멈춤·전체 트리 종료의 장비 상태, watchdog/OVP/OCP를 소유자가 본다. 3단계 능력 수준의 최고는 ‘자기 시뮬레이션과 일치’다. 소유자의 장비 목록(O1)은 4단계 준비 전에 받는다.
- TRACE32 적재·읽기는 ADR 0032 D의 **잠정** 5단계 배치다. std 팩 실제 라이선스도 ADR 0032 S에 소유자의 선택을 기다리는 자리표시 `LicenseRef-hbstudio`가 있다. 이를 자동 검증 완료로 올리지 않는다.
- S3-X의 구현 보고 이후 단계 전체 검토와 결함 장치 단독 계약 대조, 수락 결함 수정, 주도 세션의 최종 StageEnd 및 ACC-3.10 단계 시나리오, 묶음 C 동결·등록부와 요구사항 상태 갱신, 화면 확인표, S3-END와 BOARD, 4–7단계 범위 재결정은 해당 담당이 실제 수행한 시점에 기록한다. 이 파일은 그 결과를 선기입하지 않는다.

## G 차선 시험별 변이

각 시험의 손 기대와 바꿔치기를 적었다. 경로는 `crates/` 기준이다.

## S3-CGb b1

비교한 커밋은 `1b526052`이다.

| 시험 | 소스 경로 | 이 시험이 잡는 변이 |
|---|---|---|
| `skeleton_renders_its_own_refusal_before_accepting_analysis` | `hbs_view_diagram/tests/diagram/mod.rs` | 그릴 분석이 없는 다이어그램에서 골격의 거부 이유를 숨기거나, 체인·시간선·지은 행 수를 미리 채우면 실패한다. |
| `v5_diagram_canvas_paints_a_nonempty_region_in_the_headless_window` | `hbs_view_diagram/tests/surface/canvas.rs` | 창 없는 프레임을 그려도 다이어그램의 캔버스 paint가 유효한 영역에서 실행되지 않으면 실패한다. |
| `open_views_keep_the_supplied_handles_and_windowless_document_context` | `hbs_view_diagram/tests/surface/mod.rs` | 다이어그램이 전달받은 Documents·Analysis·Navigator를 바꾸거나, 열린 두 문서 중 다른 문서에 붙거나, 문맥 변경을 잃으면 실패한다. |
| `every_timeline_mark_matches_its_hand_written_representation` | `hbs_view_diagram/tests/surface/tables.rs` | 동작 눈금·대기 간격·창과 지연의 막대·always 띠·never 빗금·유지 표식·자원 레인 중 하나라도 손 표와 다른 모양에 대응하면 실패한다. |
| `marker_rows_and_plan_clock_are_grounded_in_ux` | `hbs_view_diagram/tests/surface/tables.rs` | 시간선 표의 대상과 모양이 UX 6절에서 빠지거나 계획 위치·상대 시계가 UX 3절에 없으면 실패한다. |
| `every_planned_length_keeps_its_anchor_and_relative_clock` | `hbs_view_diagram/tests/surface/tables.rs` | 계획 구간이 다섯 기준점 가운데 다른 기준을 표시하거나 시계를 가상으로 바꾸거나 주어진 길이를 바꾸면 실패한다. |
| `skeleton_renders_its_own_refusal_before_accepting_analysis` | `hbs_view_problems/tests/problems/mod.rs` | 문제 패널이 분석을 받기 전 파일이나 행 수를 만들어 내거나 화면의 이유가 set_analysis의 거부 이유와 다르면 실패한다. |
| `open_views_keep_the_supplied_handles_and_windowless_document_context` | `hbs_view_problems/tests/surface/mod.rs` | 문제 패널이 전달받은 문서·분석·탐색 서비스를 새로 만들거나 열린 두 문서와 문맥 세대 변경을 잃으면 실패한다. |
| `severity_layer_and_scope_words_match_the_hand_table` | `hbs_view_problems/tests/surface/tables.rs` | 풀리지 않음의 Error 아이콘, 힌트의 Info 아이콘, 검사 층 세 이름이나 범위 ‘열린 문서’가 손 표와 다르면 실패한다. |
| `each_label_and_reason_has_its_contract_source` | `hbs_view_problems/tests/surface/tables.rs` | 문제 심각도의 고정 낱말·아이콘 또는 사용할 수 없는 층의 이유가 UX와 원문 뷰 계약에서 어긋나거나 ‘문제’를 ‘오류’로 표기하면 실패한다. |

## 판정 55에 따른 단계 카드 정합

비교한 커밋은 `6fb70cfd`이다.

| 시험 | 소스 경로 | 이 시험이 잡는 변이 |
|---|---|---|
| `prepared_window_labels_keep_endpoint_anchor_and_unknown_reason` | `hbs_view_steps/src/rows.rs` | 단계 카드가 계획 구간을 가상 시계로 쓰거나 동작·대기·조건·call·창 줄의 기준점을 바꾸거나 모르는 슬롯을 0으로 표시하면 실패한다. |

## S3-CGb b2

비교한 커밋은 `0bc83231`이다.

| 시험 | 소스 경로 | 이 시험이 잡는 변이 |
|---|---|---|
| `an_unpainted_settings_frame_has_no_recorded_font_metrics` | `hbs_view_settings/tests/fonts/mod.rs` | 설정 창이 한 프레임도 그리지 않았는데 글꼴 치수를 채우면 실패한다. |
| `the_second_view_selects_a_real_line_of_the_current_document` | `hbs_view_source/tests/highlight/mod.rs` | 다른 뷰가 실제 줄을 골라도 Navigator에 문서·판·LineId·송신 태그가 그대로 전달되지 않거나 미지정 범위를 만들면 실패한다. |
| `part_three_adds_the_declared_commands_and_panels_in_order` | `hbstudio/tests/fixture/part3.rs` | 3부 명령·패널의 순서나 문제 패널 명령 ID가 손 표와 다르거나 기존 명령 ID와 중복되면 실패한다. |
| `each_part_three_title_and_panel_has_its_documented_source` | `hbstudio/tests/fixture/part3.rs` | 3부 명령 ID·제목이 문서 표와 다르거나 대상·동작이 비어 있거나 패널 이름이 계약에서 빠지면 실패한다. |
| `refused_fix_from_the_assembled_analysis_is_an_error` | `hbstudio/tests/stage3/mod.rs` | 조립의 분석에 다른 문서의 진단을 고치도록 요청했을 때 ‘이 문서의 진단이 아님’ 오류 알림이 한 건으로 전달되지 않으면 실패한다. |
| `the_example_project_pack_is_selected_by_the_assembled_registry` | `hbstudio/tests/stage3/mod.rs` | 예제 프로젝트를 열어도 핀의 example 1.0.0이 선택되지 않거나 그 팩이 선언한 example.marker 타입이 보이지 않으면 실패한다. |
| `without_pack_places_the_document_opens_without_analysis_panels` | `hbstudio/tests/stage3/mod.rs` | 팩 자리를 주지 않은 조립에서 문서 원문을 열 수 없거나 분석·명령 패널·문제 패널을 지어내면 실패한다. |

## S3-G2

비교한 커밋은 `96b226f3`이다.

| 시험 | 소스 경로 | 이 시험이 잡는 변이 |
|---|---|---|
| `hand_projection_draws_single_and_delayed_windows_and_relative_holds` | `hbs_view_diagram/tests/diagram/mod.rs` | 3초 동작 창, 200ms 시작 지연, 1초 창, 조건 시작 기준의 유지 또는 블록 기준 창이 잘못된 길이·기준점·시계로 그려지면 실패한다. |
| `million_repeats_and_overlapping_lanes_keep_source_occurrences` | `hbs_view_diagram/tests/diagram/mod.rs` | 백만 번 반복을 처음부터 전개하거나 서로 겹친 SlotId 2·3의 stop을 바꿔 잇거나 펼친 본문의 51ns 대기를 잃으면 실패한다. |
| `outside_selection_reveals_the_fold_and_self_selection_emits_once` | `hbs_view_diagram/tests/diagram/mod.rs` | 다른 뷰의 선택에 접힌 조상이 열리지 않거나 다이어그램이 받은 선택을 되쏘거나 자기 선택이 새 태그로 한 번 발행되지 않으면 실패한다. |
| `folded_call_and_for_each_expose_one_group_body_and_the_call_window` | `hbs_view_diagram/tests/diagram/mod.rs` | for each의 세 값과 call의 접힘이 보존되지 않거나 그룹 본문이 중복되거나 500ms call 창·모르는 슬롯의 대기가 다른 값으로 바뀌면 실패한다. |
| `real_project_groups_open_files_and_preserves_location_on_enter` | `hbs_view_problems/tests/problems/mod.rs` | 열린 두 문서의 진단을 섞거나 경고 위치·텍스트 층·DUT 부재·범위 순서가 바뀌거나 Enter가 원래 파일·판·범위로 한 번 이동하지 않으면 실패한다. |
| `a_context_change_marks_the_previous_publication_and_a_new_key_restores_counts` | `hbs_view_problems/tests/problems/mod.rs` | 문맥이 바뀐 뒤 옛 판의 발견을 현재로 표시하거나 새 키의 분석이 와도 층의 건수를 현재로 복구하지 않으면 실패한다. |
| `ten_thousand_findings_preserve_every_result_and_construct_only_visible_rows` | `hbs_view_problems/tests/problems/mod.rs` | 10,000개 경고의 행·건수가 잘리거나 한 프레임에 100개 이상 행을 짓거나 분석을 지웠는데 층이 찾는 중으로 돌아가지 않으면 실패한다. |

## S3-GW1

비교한 커밋은 `95251526`이다.

| 시험 | 소스 경로 | 이 시험이 잡는 변이 |
|---|---|---|
| `published_forms_and_projection_use_the_same_profile_sources_and_whole_key` | `hbs_workspace/tests/projection/mod.rs` | 현재 키·줄에 대한 폼이 손 reset 폼이나 mode 도움과 다르거나, 낡은 요청에 답을 내거나, 없는 DUT 경로의 실패를 숨기면 실패한다. |
| `projection_without_a_chosen_profile_keeps_the_missing_bench_layer` | `hbs_workspace/tests/projection/mod.rs` | DUT를 고르지 않았는데 벤치 층을 완료로 표시하거나, 그 이유로 레지스트리에서 아는 2ms 대기의 투영까지 잃으면 실패한다. |
| `the_published_service_matches_all_nine_hand_forms_and_both_plans` | `hbs_workspace/tests/projection/mod.rs` | 실제 서비스의 아홉 폼과 두 계획 중 하나가 손 기준과 다르거나 명령 아닌 줄에 폼을 만들거나 닫힌 문서의 보류 요청에 답하면 실패한다. |

## S3-G5a

비교한 커밋은 `268b9696`이다.

| 시험 | 소스 경로 | 이 시험이 잡는 변이 |
|---|---|---|
| `the_last_frame_records_the_two_sizes_used_to_draw_this_window` | `hbs_view_settings/tests/fonts/mod.rs` | 설정 창이 그린 UI·본문 글꼴 크기 19/14와 다음 프레임의 13/21을 뒤바꾸거나 이전 프레임 값에 머물면 실패한다. |
| `an_indented_line_is_revealed_at_its_first_byte_without_selection_feedback` | `hbs_view_source/tests/highlight/mod.rs` | 외부 선택을 따라갈 때 들여쓴 줄의 첫 바이트 대신 다른 위치로 가거나 선택을 되쏘거나 IME 조합 ‘조’를 없애면 실패한다. |
| `the_part2_commands_and_part1_are_every_registered_command` | `hbstudio/tests/scenario/commands.rs` | 기존 2부 명령의 제목으로 다른 ID가 실행되거나 3부 명령을 포함한 전체 팔레트의 마지막 행 번호가 틀리면 실패한다. |
| `the_form_edits_the_same_source_and_only_the_written_value_changes_on_disk` | `hbstudio/tests/stage3/edits.rs` | 같은 문서를 바라보는 명령 폼에서 값 하나를 바꿀 때 다른 바이트까지 바뀌거나 저장 전후의 원문·디스크 바이트가 기대와 다르면 실패한다. |
| `a_font_write_from_the_settings_window_is_painted_by_both_windows` | `hbstudio/tests/stage3/edits.rs` | 설정 창에서 UI 글꼴을 21로 저장한 뒤 본문 14가 바뀌거나 본창과 설정 창의 실제 프레임 치수 또는 설정 파일 두 줄이 다르면 실패한다. |
| `the_palette_switches_views_and_the_card_returns_a_line_without_taking_focus` | `hbstudio/tests/stage3/views.rs` | 팔레트가 원문·다이어그램·단계 보기 전환 중 줄을 잃거나 카드 선택이 원문에 포커스를 빼앗기거나 복귀한 커서가 선택 줄의 첫 바이트에 없으면 실패한다. |
| `the_problems_key_reveals_and_focuses_the_bottom_panel` | `hbstudio/tests/stage3/views.rs` | 문제 패널 키가 아래 구역에 해당 패널을 드러내고 그 패널에 포커스를 주지 않으면 실패한다. |
| `all_registered_part_three_commands_show_the_missing_pack_input` | `hbstudio/tests/stage3/views.rs` | 팩 자리가 없는데 3부 명령을 실행할 수 있거나 명령·문제 뷰를 만들거나 프로젝트 폴더 없는 DUT 선택에 다른 거부 이유를 보이면 실패한다. |
| `the_profile_picker_preserves_the_bench_and_completion_adds_both_edits_together` | `hbstudio/tests/stage3/views.rs` | DUT 선택이 기존 벤치를 지우거나 벤치 층이 갱신되지 않거나 완성이 uses와 역할명을 한 편집으로 넣지 않아 한 번의 실행 취소로 원래 바이트를 되찾지 못하면 실패한다. |

## S3-CGc c1

비교한 커밋은 `cdecbe30`이다.

| 시험 | 소스 경로 | 이 시험이 잡는 변이 |
|---|---|---|
| `the_public_surface_keeps_the_model_independent_of_rpc_io` | `hbs_engine_client/tests/hbs_engine_client.rs` | EngineControl::process_exit가 읽기 핸들에서 Reply<Option<i64>>로 실제 종료 코드를 돌려주는 함수 서명을 잃으면 컴파일 단계에서 잡힌다. |
| `process_status_after_control_eof_is_the_actual_replay_exit` | `hbs_engine_client/tests/hbs_engine_client.rs` | 제어 통로가 EOF인데 종료 사건으로 바꿔 보고하거나 뒤따른 OS 종료 코드 0을 돌려주지 않으면 실패한다. |
| `stdout_close_finishes_pending_without_killing_cooperative_child` | `hbs_rpc/tests/transport.rs` | 살아 있는 협조형 자식의 stdout이 닫힐 때 보류 응답을 끝내지 않거나 강제 종료하거나, 자식 해제 전에 process_exit가 완료되면 실패한다. |
| `every_snapshot_distinguishes_acknowledgement_from_results_and_uncertainty` | `hbs_runs/tests/fixture/mod.rs` | 정지 요청에서 결과가 생기거나 테스트·그룹·step 프레임, 정상 끝의 코드·손 결과, 결과 불명의 빈 폴더·종료 코드 중 하나가 바뀌면 실패한다. |
| `hand_record_retains_every_verdict_field_and_the_record_line_source` | `hbs_runs/tests/fixture/mod.rs` | 손 기록에서 검사·끝 상태의 사건 번호, 원천, 전체 판단·채널 값 중 하나라도 빠지거나 다른 사건에 붙으면 실패한다. |
| `frozen_aggregates_and_incomplete_record_are_independent_of_the_reader` | `hbs_runs/tests/fixture/mod.rs` | 기준 기록들의 접힌 결과가 손 기대와 다르거나 꼬리가 없는 손 기록을 완료로 처리해 종료 4를 잃으면 실패한다. |
| `hand_attachment_has_bad_number_and_source_despite_six_readable_bodies` | `hbs_runs/tests/fixture/mod.rs` | 여섯 줄이 모두 읽히는 결함 첨부에서 첫 stream 사건의 번호 7이나 Bench 원천을 본 기록의 값으로 덮어쓰면 실패한다. |
| `publishing_a_fixture_notifies_subscribers_with_the_entity_snapshot` | `hbs_runs/tests/fixture/mod.rs` | 손 실행 스냅샷을 발행했는데 구독자가 받은 값이 Runs가 보관하는 같은 Arc가 아니거나 실제 Running 값이 달라지면 실패한다. |
| `scripts_cover_the_distinct_run_boundaries_before_any_model_is_driven` | `hbs_runs/tests/runs/mod.rs` | 여덟 손 대화록의 이름·순서가 바뀌거나 원래 outcome_unknown 바이트가 스크래치 피어의 스크립트로 복사되지 않으면 실패한다. |
| `unopened_history_and_absent_requests_are_distinct_from_an_empty_read` | `hbs_runs/tests/surface/mod.rs` | 새 Runs가 아직 읽지 않은 이력을 이미 읽은 빈 목록으로 바꾸거나 현재·마지막 실행을 지어내거나 조회마다 새 스냅샷을 만들면 실패한다. |
| `a_configured_absolute_place_does_not_claim_an_open_engine` | `hbs_station/tests/probes/mod.rs` | 상대 엔진 경로를 허용하거나 절대 경로를 설정한 것만으로 세션을 열림으로 표시하거나 자리 부재와 Idle을 구별하지 못하면 실패한다. |
| `real_replay_wakes_gpui_while_the_test_executor_clock_advances` | `hbs_station/tests/probes/mod.rs` | 실제 피어의 핸드셰이크·종료 사건이 대기 중인 gpui에 도착하지 않거나 가상 실행기 시계가 전진하지 않거나 OS 종료 코드 0이 없으면 실패한다. |
| `test_binaries_and_pack_can_form_the_scratch_install` | `hbs_station/tests/probes/mod.rs` | 엔진·시뮬레이터·피어 중 하나를 같은 빌드 위치에서 스크래치로 옮길 수 없거나 std 팩·여덟 제어 대화록의 형식 머리가 빠지면 실패한다. |
| `hand_station_change_has_no_process_and_reaches_a_subscriber` | `hbs_station/tests/probes/mod.rs` | 손 Station 변경으로 구독자가 사건을 받지 못하거나 구독자에게 보낸 Arc가 엔티티의 현재 스냅샷과 다르면 실패한다. |

## S3-CGc c2

비교한 커밋은 `4ed3f7d5`이다.

| 시험 | 소스 경로 | 이 시험이 잡는 변이 |
|---|---|---|
| `contract_results_render_the_same_unavailability_as_navigation` | `hbs_view_results/tests/results/mod.rs` | 결과 화면의 초기 이유가 실제 go_to 거부와 다르거나 고르지 않은 기록을 ShownRecord로 만들어 내면 실패한다. |
| `results_keep_their_runs_documents_and_navigation` | `hbs_view_results/tests/surface/mod.rs` | ResultsView가 조립에서 넘긴 Runs·Documents·Navigator 중 다른 엔티티를 보관하면 실패한다. |
| `incomplete_and_inconsistent_data_have_the_named_words_and_icons` | `hbs_view_results/tests/surface/mod.rs` | 단계가 ‘시뮬레이션 실행’과 다르거나 ‘기록 미완’과 ‘첨부가 기록과 맞지 않음’의 글 또는 Warning 아이콘이 갈라지면 실패한다. |
| `contract_panel_reports_its_current_implementation_boundary` | `hbs_view_run/tests/run/mod.rs` | 패널이 현재 단계의 stop 거부와 다른 이유를 프레임에 보이거나 알려지지 않은 실행 단계를 채우면 실패한다. |
| `panel_and_settings_show_the_simulation_stage_and_share_the_supplied_models` | `hbs_view_run/tests/surface/mod.rs` | 패널·설정이 주어진 Station·Runs·문맥·문서 연결을 잃거나 시뮬레이션 단계 또는 꺼진 벤치의 정해진 이유를 바꾸면 실패한다. |
| `the_stage_and_unknown_outcome_words_follow_the_ux_contract` | `hbs_view_run/tests/surface/mod.rs` | 결과 불명의 고정 글이나 Warning 아이콘이 UX와 달라지거나 꺼진 벤치가 ‘쓸 수 없음’ 이유를 잃으면 실패한다. |

## S3-G3


| 시험 | 소스 경로 | 이 시험이 잡는 변이 |
|---|---|---|
| `attachment_over_limit_rejects_full_and_torn_rows_before_keeping_their_bytes` | `hbs_run_store/src/read.rs` | 첨부의 최대 행 수에 도달한 뒤 개행이 있는 줄이나 잘린 마지막 줄을 바이트로 보관하고 TooManyLines를 반환하지 않으면 실패한다. |
| `attachment_lines_keep_event_identity_and_even_undecodable_raw_bytes` | `hbs_run_store/tests/attachments/mod.rs` | 첨부 첫 사건 번호 9와 벤치 원천을 바꾸거나 읽을 수 없는 뒤 두 줄을 버려 원문을 다시 이었을 때 한 바이트라도 다르면 실패한다. |
| `file_single_test_and_tag_send_the_saved_paths_and_unchanged_digests` | `hbs_runs/src/control.rs` | 파일·테스트·태그 범위가 다른 선택에 실리거나 리프→부모 프로필 순서, 저장 경로·SHA·출력 상위 폴더·시뮬레이션 대상이 바뀌면 실패한다. |
| `original_results_and_file_scopes_survive_reopening` | `hbs_runs/tests/results/mod.rs` | 기준 실행 폴더를 다시 열어 손 접기 결과나 끝 상태 원천이 달라지거나 정상적인 앞부분만 있는 기록을 완료로 꾸미면 실패한다. |
| `malformed_and_mismatched_attachment_rows_keep_original_bytes` | `hbs_runs/tests/results/mod.rs` | 첨부 선언의 사건 58·경로를 바꾸거나 잘못된 번호·원천·개수·UTF-8 문제를 놓치거나 일곱 원문 줄의 바이트가 달라지면 실패한다. |
| `three_history_folders_include_an_unreadable_record_in_name_order` | `hbs_runs/tests/results/mod.rs` | 이력 읽기 중 상태를 건너뛰거나 세 폴더를 이름 순서로 싣지 않거나 가운데 깨진 기록을 빼거나 그 경로가 실패에서 사라지면 실패한다. |
| `original_end_reason_and_verified_input_survive_a_damaged_input_store` | `hbs_runs/tests/results/mod.rs` | 끝 상태 사건 30의 이유·원천이나 저장한 abc를 잃거나, 입력 저장소가 손상된 뒤의 새 읽기에 통과를 주거나 앞 스냅샷까지 바꾸면 실패한다. |
| `file_setup_keeps_its_own_lines_and_called_group_apart_from_teardown` | `hbs_runs/tests/results/mod.rs` | 파일 준비의 직접 줄 3·호출 prepare의 줄 5·정리 줄 7이 섞이거나 사건 번호 2·4·8 또는 독립 사전 점검 거부 단계를 잃으면 실패한다. |
| `six_replay_outcomes_keep_their_own_acknowledgements_and_record_boundaries` | `hbs_runs/tests/runs/replay.rs` | 여섯 대화록에서 시작 전 거부를 실행 중으로 처리하거나 답 유실·엔진 종료에 코드를 채우거나 중복 정지·낡은 세대 진행을 받거나 실제 전송 순서가 달라지면 실패한다. |
| `virtual_intervals_send_once_only_while_ready` | `hbs_station/src/session.rs` | Ready 이전이나 세션 이탈 뒤에도 heartbeat가 발생하거나 가상 시간 한 주기마다 정확히 한 번 보내지 않으면 실패한다. |
| `eof_alone_never_reports_an_exit_or_replaces_a_newer_observation` | `hbs_station/src/session.rs` | EOF만으로 프로세스 종료를 표시하거나 늦은 EOF가 먼저 관찰한 OS 종료 코드 17을 덮어쓰면 실패한다. |
| `absent_engine_is_reported_with_the_configured_path` | `hbs_station/tests/session/mod.rs` | 설정된 엔진 실행 파일이 없을 때 세션 실패가 그 파일의 실제 경로를 잃으면 실패한다. |
| `shutdown_crosses_ready_and_ending_before_observed_exit` | `hbs_station/tests/session/mod.rs` | 두 번째 세션 시작을 받아들이거나 세대 1에서 Starting→Ready→Ending을 건너뛰거나 관찰한 종료 코드 0 대신 다른 상태로 끝나면 실패한다. |
| `only_a_ready_foreground_advances_the_replay_heartbeat` | `hbs_station/tests/session/mod.rs` | 세션이 열리기 전 저널이 생기거나 실제 피어가 준비된 동안의 heartbeat와 제어 요청 수가 손 대화록과 다르면 실패한다. |
| `departure_closes_even_a_late_open_and_never_sends_shutdown` | `hbs_station/tests/session/mod.rs` | 창 이탈 때 늦게 열린 자식에 핸드셰이크를 보내거나 이미 Ready인 자식에 shutdown을 보내거나 이탈 뒤 Ready 사건을 발행하면 실패한다. |

## S3-CGd d1


| 시험 | 소스 경로 | 이 시험이 잡는 변이 |
|---|---|---|
| `the_places_are_passed_on` | `hbs_workspace/src/folders.rs` | 실행 파일 곁 hbs.exe, 사용자 팩, PC 저장소 및 기존 앱 폴더 중 하나를 다른 뿌리에서 산출하면 실패한다. |
| `stage_marker_never_supplies_inputs_or_claims_a_held_build` | `hbs_workspace/tests/run_inputs/mod.rs` | 실행 입력 골격이 Ready를 꾸미거나 hold/release가 아직 제공하지 않는 레지스트리 제어를 성공으로 돌려주면 실패한다. |

기존 `a_failed_call_keeps_its_folder_code_and_text`는 `places_of`에 실행 파일 인자를 넘기도록 호출부만 바뀌었다. 폴더 종류와 OS 오류 코드·원문, NoCall의 단언은 이전과 같다.

## S3-GW2


| 시험 | 소스 경로 | 이 시험이 잡는 변이 |
|---|---|---|
| `version_chain_preserves_the_editor_contract_across_read_boundaries` | `hbs_files/src/save_version.rs` | 동일한 바이트를 1·7바이트, 64KiB 경계 전후 등의 서로 다른 폭으로 주었을 때 저장 판이 달라지거나 손으로 구한 SHA 사슬과 다르면 실패한다. |
| `bytes_that_differ_at_the_piece_bounds_are_other_versions` | `hbs_files/src/save_version.rs` | 64KiB의 바로 앞·뒤에서 길이나 다음 조각의 바이트가 바뀌어도 판이 같거나 빈 파일과 파일 없음의 판이 같으면 실패한다. |
| `a_version_is_the_chain_its_comment_defines` | `hbs_files/src/save_version.rs` | 빈 파일 SHA 또는 이전 SHA의 철자 뒤에 abc를 붙인 한 조각의 SHA가 공통 저장 판과 다르면 실패한다. |
| `the_plan_includes_only_reached_pack_files_and_shares_files_of_two_commands` | `hbs_workspace/tests/adopt/mod.rs` | 호출하지 않은 그룹 파일을 계획에 싣거나 두 명령이 공유한 파일을 두 번 싣거나 같은 명령의 이중 제공을 허용하면 실패한다. |
| `project_inputs_report_the_shared_line_and_byte_limits_before_toml` | `hbs_workspace/tests/adopt/mod.rs` | 프로젝트 파일이 공통 행·바이트 한도를 넘었을 때 TOML 파싱부터 하거나 프로젝트 경로와 공통 진단을 다른 값으로 바꾸면 실패한다. |
| `saved_key_uses_the_shared_import_reference_and_dirty_inputs_block_it` | `hbs_workspace/tests/run_inputs/mod.rs` | DUT 미선택·낡음·저장됨·편집 중을 섞거나 import 포함 손 SHA·파일 차례가 틀리거나 더러운 import와 모델의 정확한 경로를 잃으면 실패한다. |
| `no_project_file_uses_the_open_folder_and_keeps_the_test_revision` | `hbs_workspace/tests/run_inputs/mod.rs` | 프로젝트 파일이 없는데 연 폴더 밖에 기록 자리를 잡거나, 테스트를 편집·저장해도 판과 다이제스트가 그대로이거나 이전 스냅샷을 수정하면 실패한다. |
| `held_registry_publishes_once_and_completions_keep_the_generation_they_used` | `hbs_workspace/tests/seam/mod.rs` | 붙잡아 둔 레지스트리 빌드 앞의 완성에 뒤 세대나 demo.fan을 붙이거나, 새 요청에 뒤 세대와 새 항목이 함께 오지 않으면 실패한다. |
| `the_three_writers_number_their_temporary_files_in_one_sequence` | `hbs_workspace/tests/temporary/mod.rs` | 독립 프로세스의 첫 임시 이름 충돌이 WriteTemporary/AlreadyExists로 한 번 실패하지 않거나 뒤의 설정·UI 작성자가 각각 다른 번호열을 쓰면 실패한다. |
| `exact_pin_and_machine_record_control_user_admission_without_changing_product_trust` | `hbs_workspace/tests/trust/mod.rs` | 0.2.0 핀에 다른 판의 그룹을 섞거나 미고정 사용자 팩을 받아들이거나, 신뢰 기록 손상·부재 때 Enabled를 유지하거나 변경 바이트·제품 팩 상태를 잘못 판정하면 실패한다. |
| `direct_files_loader_and_workspace_agree_for_every_place_and_admission` | `hbs_workspace/tests/trust/mod.rs` | 같은 스크래치 자리와 허용 상태를 준 공통 파일 로더와 Workspace의 레지스트리·선언·문제·핀 다이제스트가 다르거나 미고정 사용자 폴더 문제가 사라지면 실패한다. |

판정 59로 옮긴 시험 중 `version_chain_preserves_the_editor_contract_across_read_boundaries`는 종전 작업공간의 `the_version_of_bytes_fed_in_parts_is_the_version_of_the_bytes`와 공통 파일 모듈의 같은 기댓값을 합친 것이다. 나머지 두 판 시험은 이름을 그대로 옮겼다.

## S3-G4


| 시험 | 소스 경로 | 이 시험이 잡는 변이 |
|---|---|---|
| `recorded_evidence_channels_history_and_actual_stage_survive_presentation` | `hbs_view_results/tests/results/mod.rs` | 기록을 표시할 때 원래 검사 사건이나 채널 끝 이유가 달라지거나 행이 없는 정적·사전 점검 거부를 실행 단계로 바꾸거나 원천·기록 미완 표지가 사라지면 실패한다. |
| `open_compare_follow_edit_delete_and_limit_keep_korean_crlf_identity` | `hbs_view_results/tests/results/mod.rs` | 한글 CRLF 원문을 열지 않고 추측한 줄로 가거나, 삽입 뒤 옮긴 줄을 잃거나, 삭제·비교 한도에서 이동하거나 정해진 알림이 없으면 실패한다. |
| `many_results_are_virtual_and_unjudged_reasons_survive` | `hbs_view_results/tests/results/mod.rs` | 10,000개 검사 줄을 잘라내거나 건너뜀·판정 불가의 이유나 아이콘을 통과로 바꾸거나 한 프레임에 100개 이상 행을 만들면 실패한다. |
| `hand_iterations_and_absent_judgements_remain_distinct_from_attachment_faults` | `hbs_view_results/tests/results/mod.rs` | 세 회차의 반복 변수·판정 사건이 다른 검사에 붙거나 깨진 첨부 원문과 불일치 알림을 버리거나 판정 없음에 성공 아이콘을 붙이면 실패한다. |
| `suite_setup_and_teardown_surround_the_recorded_test_and_evidence` | `hbs_view_results/tests/results/mod.rs` | 파일 준비나 정리를 결과의 처음·끝에서 옮기거나 세 테스트의 순서·제목·판정 또는 모든 검사 사건의 번호·원천·내용 순서를 바꾸면 실패한다. |
| `run_panel_keeps_the_simulation_source_frames_and_separate_stop_states` | `hbs_view_run/tests/run/mod.rs` | 실행 중인 DUT·프레임·단계가 손 스냅샷과 다르거나 정지 요청을 끝남으로 표시하거나 실행 중 이외에도 정지 단추가 활성화되면 실패한다. |
| `four_scope_choices_follow_the_current_outline_and_stay_in_one_file` | `hbs_view_run/tests/run/mod.rs` | 한 파일의 테스트·태그·커서 선택을 누락하거나, 커서가 테스트 밖인데 선택을 허용하거나 안으로 옮긴 뒤에도 비활성으로 두거나 벤치 거부 글을 바꾸면 실패한다. |
| `failed_save_keeps_foreign_bytes_and_starts_no_session` | `hbs_view_run/tests/run/mod.rs` | 외부에서 바뀐 파일에 저장을 강행하거나 ChangedOnDisk를 숨기거나 저장 실패 뒤 세션이나 마지막 실행이 생기면 실패한다. |
| `saved_current_input_opens_one_session_and_reuses_the_selection` | `hbs_view_run/tests/run/mod.rs` | 저장한 현재 판의 Ready 전에 세션을 열거나 선택·다이제스트를 바꾸거나 시작을 두 번 보내거나, 재실행의 지령이나 패널의 실제 거부 원문이 달라지면 실패한다. |

## S3-CGd d2


| 시험 | 소스 경로 | 이 시험이 잡는 변이 |
|---|---|---|
| `stage_four_uses_the_shell_keys_and_the_example_names` | `hbstudio/tests/fixture/part4.rs` | 시작·정지·다시 실행 ID가 셸과 다르거나 기존 ID와 충돌하거나 두 패널·세 명령·예제 테스트 이름이 계약과 다르면 실패한다. |
| `a_start_keeps_the_exact_engine_place_and_a_later_one_replaces_it` | `hbstudio/tests/run/mod.rs` | 기본 AppInputs가 엔진 자리를 지어내거나 with_engine을 두 번 불렀을 때 두 번째 명시한 경로를 보존하지 않으면 실패한다. |
| `the_example_is_copied_to_the_scratch_install_before_any_session` | `hbstudio/tests/run/mod.rs` | 세션을 열기 전 스크래치 설치에 실행 파일이나 DUT가 없거나 예제의 지정 줄에 Boot banner and current 테스트 선언이 없으면 실패한다. |

## S3-G5b


| 시험 | 소스 경로 | 이 시험이 잡는 변이 |
|---|---|---|
| `closing_a_running_window_safes_and_leaves_an_aborted_record_for_the_next_app` | `hbstudio/tests/run/close.rs` | 실행 중 창을 닫아 EOF가 나도 안전 지령→확인된 채널→마지막 tail 차례가 깨지거나 다음 앱에서 같은 폴더의 완료 기록과 중단 판정을 복구하지 못하면 실패한다. |
| `panels_and_registered_run_commands_report_the_absent_engine` | `hbstudio/tests/run/mod.rs` | 엔진 자리 없이 아래 패널들을 열 수 없거나 세 실행 명령 중 하나가 ‘엔진 자리를 모름’ 이외의 반응을 보이거나 설정 창·세션을 열면 실패한다. |
| `the_real_example_saves_runs_follows_moves_reruns_and_refuses_changed_bytes` | `hbstudio/tests/run/real.rs` | 실제 예제에서 편집·저장한 두 테스트의 통과나 시뮬레이션 원천, 삽입 뒤 줄 이동, 같은 선택의 재실행·두 기록 또는 이후 다른 디스크 바이트의 다이제스트 거부가 빠지면 실패한다. |
| `the_part2_commands_and_part1_are_every_registered_command` | `hbstudio/tests/scenario/commands.rs` | 4부의 실행 명령 세 개를 팔레트 총수에서 빠뜨리거나, 기존 2부 명령에서 제목으로 확인한 ID가 달라지면 실패한다. |

판정 60의 명령줄과 작업공간 시험은 import 파일을 미리 넘기거나 찾지 못하고도 전체 다이제스트를 내는 변이를 잡는다. hbs_files의 판 2 기준 시험은 작은따옴표와 구성 순서 또는 손 해시를 바꾸면 실패한다.

## S3-R 묶음 1 핵심 gate

```text
[gate] START scans
[gate] Scans: 2152 files outside legacy/ (2150 text, 2 binary and not read, 0 unreadable); 16 banned terms; 18 wire field names and 127 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 0 time(s)
[gate] Subset marker NotSupportedYet found 17 time(s), 0 outside [hbs_plan, hbs_cli] (refused at stage end)
[gate] Proof pack demo: 557 text file(s) read in [crates/*/src/**, packs/**, fixtures/s2/packs/std/**, templates/**, conformance/**] outside [crates/*/src/fixtures/**]; 30 name(s) in test code allowed, 0 line(s) refused
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_adapter, hbs_bench, hbs_catalog, hbs_cli, hbs_debug, hbs_driver_std, hbs_engine, hbs_engine_client, hbs_files, hbs_link, hbs_machine_store, hbs_plan, hbs_record, hbs_rpc, hbs_run_store, hbs_runs, hbs_sim, hbs_simhost, hbs_station, hbs_testkit, hbs_transport, hbs_view_command, hbs_view_diagram, hbs_view_problems, hbs_view_results, hbs_view_run, hbs_view_settings, hbs_view_source, hbs_view_steps, hbs_wire, hbs_workspace, hbstudio]; crate entries [hbs_adapter, hbs_bench, hbs_catalog, hbs_cli, hbs_debug, hbs_driver_std, hbs_engine, hbs_engine_client, hbs_files, hbs_link, hbs_machine_store, hbs_plan, hbs_record, hbs_rpc, hbs_run_store, hbs_runs, hbs_schema, hbs_script, hbs_shell, hbs_sim, hbs_simhost, hbs_station, hbs_testkit, hbs_text, hbs_transport, hbs_ui, hbs_view_command, hbs_view_diagram, hbs_view_explorer, hbs_view_problems, hbs_view_results, hbs_view_run, hbs_view_settings, hbs_view_source, hbs_view_steps, hbs_wire, hbs_workspace, hbstudio]; readers of changed files [hbs_adapter (fixtures/s3/adapter/invalid-bodies.lines), hbs_bench (fixtures/s3/demo/.hbstudio/packs/demo/fan.driver.toml, fixtures/s3/demo/.hbstudio/packs/demo/pack.toml, fixtures/s3/demo/hbstudio.toml, fixtures/s3/digests/descriptors.txt), hbs_catalog (docs/interfaces/hbs_catalog.md, fixtures/s2/digests/demo.txt, fixtures/s2/digests/registry.txt, fixtures/s2/digests/std.txt, fixtures/s3/catalog/vendor-index.lines, fixtures/s3/digests/demo.txt, packs/std/types/supply.type.toml), hbs_cli (fixtures/s2/demo/runs/demo_fan.run.jsonl, fixtures/s2/demo/transcripts/demo_fan.transcript, fixtures/s2/digests/demo.txt, fixtures/s2/digests/registry.txt, fixtures/s2/digests/runs.txt, fixtures/s2/runs/a_fail_current.run.jsonl, fixtures/s2/runs/a_fail_teardown.run.jsonl, fixtures/s2/runs/a_foreign_setpoint.run.jsonl, fixtures/s2/runs/a_no_verdict.run.jsonl, fixtures/s2/runs/a_nothing.run.jsonl, fixtures/s2/runs/a_pass.run.jsonl, fixtures/s2/runs/a_peer_faults.run.jsonl, fixtures/s2/runs/a_sim_lost.run.jsonl, fixtures/s2/runs/s1_boot.run.jsonl, fixtures/s2/transcripts/a_fail_current.transcript, fixtures/s2/transcripts/a_fail_teardown.transcript, fixtures/s2/transcripts/a_foreign_setpoint.transcript, fixtures/s2/transcripts/a_no_verdict.transcript, fixtures/s2/transcripts/a_pass.transcript, fixtures/s2/transcripts/a_peer_faults.transcript, fixtures/s2/transcripts/a_sim_faults.transcript, fixtures/s2/transcripts/a_sim_lost.transcript, fixtures/s2/transcripts/pair.transcript, fixtures/s2/transcripts/s1_boot.transcript, fixtures/s2/transcripts/s2_flash.transcript, fixtures/s2/transcripts/s3_cycle.transcript, fixtures/s2/transcripts/stream_faults.transcript, fixtures/s2/transcripts/suite.transcript, fixtures/s3/cli/n6.cases, fixtures/s3/conformance/malformed/pack.toml, fixtures/s3/conformance/malformed/relay.driver.toml, fixtures/s3/conformance/refusals.cases, fixtures/s3/conformance/wrong_sim/pack.toml, fixtures/s3/conformance/wrong_sim/relay.driver.toml, fixtures/s3/control/c_digest.transcript, fixtures/s3/control/c_handshake.transcript, fixtures/s3/control/c_refused.transcript, fixtures/s3/control/c_s1_boot.transcript, fixtures/s3/control/c_stop.transcript, fixtures/s3/control/cancel_capture.transcript, fixtures/s3/control/cancel_safe_sim.script, fixtures/s3/control/held_sim.script, fixtures/s3/control/stop_safe_sim.script, fixtures/s3/control/unknown_padded.request, fixtures/s3/demo/.hbstudio/packs/demo/commands/fan.hbt, fixtures/s3/demo/.hbstudio/packs/demo/types/fan.type.toml, fixtures/s3/demo/runs/demo_fan.run.jsonl, fixtures/s3/demo/store/trust.json, fixtures/s3/demo/transcripts/pack_test.transcript, fixtures/s3/digests/conformance.txt, fixtures/s3/digests/run-import.txt, fixtures/s3/link/restart-initial.transcript, fixtures/s3/link/restart-safe.transcript, fixtures/s3/runs/s3_demo_fan_limit.run.jsonl, fixtures/s3/runs/s3_limit_static.run.jsonl, fixtures/s3/transcripts/multiple-endpoints.lines, templates/ascii_relay/pack.toml, templates/ascii_relay/relay.driver.toml, templates/hex_relay/pack.toml, templates/hex_relay/relay.driver.toml, templates/modbus_relay/pack.toml, templates/modbus_relay/relay.driver.toml, templates/scpi_supply/pack.toml, templates/scpi_supply/supply.driver.toml), hbs_debug (docs/interfaces/hbs_debug.md), hbs_driver_std (fixtures/s3/digests/conformance.txt, fixtures/s3/driver_std/drain.digest, fixtures/s3/driver_std/health.digest, fixtures/s3/driver_std/runtime.lines), hbs_engine (fixtures/s3/adapter/safe-order.cases, fixtures/s3/gate/empty.faults.toml, fixtures/s3/gate/exit.faults.toml, fixtures/s3/gate/foreign_setpoint.faults.toml, fixtures/s3/gate/gate.bench.toml, fixtures/s3/gate/gate.dut.toml, fixtures/s3/gate/gate.sim.toml, fixtures/s3/gate/late_reply.faults.toml, fixtures/s3/gate/limit.hbt, fixtures/s3/gate/no_reply.faults.toml, fixtures/s3/gate/orphan_file.script, fixtures/s3/gate/orphan_port.script, fixtures/s3/gate/out_of_limit.faults.toml, fixtures/s3/gate/parallel.hbt, fixtures/s3/gate/power.hbt, fixtures/s3/gate/reject.faults.toml, fixtures/s3/gate/safe_exit.faults.toml, fixtures/s3/gate/safe_failure.script, fixtures/s3/gate/safe_ok.script, fixtures/s3/gate/stalled.script), hbs_engine_client (fixtures/s2/runs/s1_boot.run.jsonl, fixtures/s3/control/c_digest.transcript, fixtures/s3/control/c_engine_lost.script, fixtures/s3/control/c_handshake.transcript, fixtures/s3/control/c_heartbeat.script, fixtures/s3/control/c_outcome_unknown.script, fixtures/s3/control/c_refused.transcript, fixtures/s3/control/c_s1_boot.transcript, fixtures/s3/control/c_stop.transcript, fixtures/s3/control/client_faults.lines, fixtures/s3/control/variants.lines), hbs_files (fixtures/s3/descriptors/complete.driver.toml, fixtures/s3/descriptors/device-channel.diag, fixtures/s3/descriptors/device-channel.driver.toml, fixtures/s3/descriptors/health-map-missing.diag, fixtures/s3/descriptors/health-map-missing.driver.toml, fixtures/s3/descriptors/health-no-healthy.diag, fixtures/s3/descriptors/health-no-healthy.driver.toml, fixtures/s3/descriptors/rtu-target-unit.diag, fixtures/s3/descriptors/rtu-target-unit.driver.toml, fixtures/s3/descriptors/vendor.driver.toml, fixtures/s3/digests/run-import.txt), hbs_link (conformance/common.vectors, conformance/relay@1.vectors, conformance/supply@1.vectors, fixtures/s2/transcripts/a_sim_faults.transcript, fixtures/s2/transcripts/s1_boot.transcript, fixtures/s2/transcripts/stream_faults.transcript, fixtures/s3/conformance/replay-driver.transcript, fixtures/s3/conformance/replay-eof-empty.transcript, fixtures/s3/conformance/replay-twin.transcript, fixtures/s3/conformance/replay.cases, fixtures/s3/gate/safe_failure.script, fixtures/s3/gate/safe_ok.script, fixtures/s3/link/control.transcript, fixtures/s3/link/exit.transcript, fixtures/s3/link/silent.transcript), hbs_machine_store (fixtures/s3/store/conformance.json, fixtures/s3/store/energize-before-recovery.json, fixtures/s3/store/energize.json, fixtures/s3/store/locks.json, fixtures/s3/store/permits.json, fixtures/s3/store/trust.json), hbs_record (fixtures/s2/demo/runs/demo_fan.run.jsonl, fixtures/s2/demo/runs/demo_fan_limit.run.jsonl, fixtures/s2/digests/registry.txt, fixtures/s2/runs/a_fail_current.run.jsonl, fixtures/s2/runs/a_fail_teardown.run.jsonl, fixtures/s2/runs/a_foreign_setpoint.run.jsonl, fixtures/s2/runs/a_limit_static.run.jsonl, fixtures/s2/runs/a_no_verdict.run.jsonl, fixtures/s2/runs/a_nothing.run.jsonl, fixtures/s2/runs/a_pass.run.jsonl, fixtures/s2/runs/a_peer_faults.run.jsonl, fixtures/s2/runs/a_sim_lost.run.jsonl, fixtures/s2/runs/pair.run.jsonl, fixtures/s2/runs/s1_boot.run.jsonl, fixtures/s2/runs/s2_flash.run.jsonl, fixtures/s2/runs/s3_cycle.run.jsonl, fixtures/s2/runs/stream_faults.run.jsonl, fixtures/s2/runs/suite.run.jsonl, fixtures/s3/runs/arming_checks.lines, fixtures/s3/runs/guard-refusals.lines, fixtures/s3/runs/s3_demo_fan_limit.run.jsonl, fixtures/s3/runs/s3_limit_static.run.jsonl, fixtures/s3/runs/variants.lines), hbs_run_store (fixtures/s2/demo/runs/demo_fan.run.jsonl, fixtures/s2/demo/runs/demo_fan_limit.run.jsonl, fixtures/s2/runs/a_fail_current.run.jsonl, fixtures/s2/runs/a_fail_teardown.run.jsonl, fixtures/s2/runs/a_foreign_setpoint.run.jsonl, fixtures/s2/runs/a_limit_static.run.jsonl, fixtures/s2/runs/a_no_verdict.run.jsonl, fixtures/s2/runs/a_nothing.run.jsonl, fixtures/s2/runs/a_pass.run.jsonl, fixtures/s2/runs/a_peer_faults.run.jsonl, fixtures/s2/runs/a_sim_lost.run.jsonl, fixtures/s2/runs/pair.run.jsonl, fixtures/s2/runs/s1_boot.run.jsonl, fixtures/s2/runs/s2_flash.run.jsonl, fixtures/s2/runs/s3_cycle.run.jsonl, fixtures/s2/runs/stream_faults.run.jsonl, fixtures/s2/runs/suite.run.jsonl, fixtures/s3/runs/s3_demo_fan_limit.run.jsonl, fixtures/s3/runs/s3_limit_static.run.jsonl, fixtures/s3/runs/storage-errors.lines), hbs_runs (fixtures/s3/control/c_digest.transcript, fixtures/s3/control/c_engine_lost.script, fixtures/s3/control/c_handshake.transcript, fixtures/s3/control/c_heartbeat.script, fixtures/s3/control/c_outcome_unknown.script, fixtures/s3/control/c_refused.transcript, fixtures/s3/control/c_s1_boot.transcript, fixtures/s3/control/c_stop.transcript), hbs_shell (docs/spec/ux.md), hbs_simhost (fixtures/s2/demo/transcripts/demo_fan.transcript, fixtures/s2/transcripts/a_fail_current.transcript, fixtures/s2/transcripts/a_fail_teardown.transcript, fixtures/s2/transcripts/a_foreign_setpoint.transcript, fixtures/s2/transcripts/a_no_verdict.transcript, fixtures/s2/transcripts/a_pass.transcript, fixtures/s2/transcripts/a_peer_faults.transcript, fixtures/s2/transcripts/a_sim_faults.transcript, fixtures/s2/transcripts/a_sim_lost.transcript, fixtures/s2/transcripts/pair.transcript, fixtures/s2/transcripts/s1_boot.transcript, fixtures/s2/transcripts/s2_flash.transcript, fixtures/s2/transcripts/s3_cycle.transcript, fixtures/s2/transcripts/sim_streams.transcript, fixtures/s2/transcripts/stream_faults.transcript, fixtures/s2/transcripts/suite.transcript), hbs_station (fixtures/s3/control/c_digest.transcript, fixtures/s3/control/c_engine_lost.script, fixtures/s3/control/c_handshake.transcript, fixtures/s3/control/c_heartbeat.script, fixtures/s3/control/c_outcome_unknown.script, fixtures/s3/control/c_refused.transcript, fixtures/s3/control/c_s1_boot.transcript, fixtures/s3/control/c_stop.transcript), hbs_ui (docs/spec/ux.md), hbs_view_diagram (docs/spec/ux.md), hbs_view_explorer (docs/spec/ux.md), hbs_view_problems (docs/interfaces/hbs_view_problems.md, docs/interfaces/hbs_view_source.md, docs/spec/ux.md), hbs_view_results (docs/spec/ux.md), hbs_view_run (docs/spec/ux.md, fixtures/s3/control/c_digest.transcript), hbs_view_settings (docs/interfaces/hbs_view_settings.md, docs/spec/ux.md), hbs_view_source (docs/interfaces/hbs_view_source.md, docs/spec/ux.md), hbs_wire (fixtures/s2/demo/transcripts/demo_fan.transcript, fixtures/s2/digests/registry.txt, fixtures/s2/digests/runs.txt, fixtures/s2/runs/a_fail_current.run.jsonl, fixtures/s2/runs/a_fail_teardown.run.jsonl, fixtures/s2/runs/a_foreign_setpoint.run.jsonl, fixtures/s2/runs/a_limit_static.run.jsonl, fixtures/s2/runs/a_no_verdict.run.jsonl, fixtures/s2/runs/a_nothing.run.jsonl, fixtures/s2/runs/a_pass.run.jsonl, fixtures/s2/runs/a_peer_faults.run.jsonl, fixtures/s2/runs/a_sim_lost.run.jsonl, fixtures/s2/runs/s1_boot.run.jsonl, fixtures/s2/transcripts/a_fail_current.transcript, fixtures/s2/transcripts/a_fail_teardown.transcript, fixtures/s2/transcripts/a_foreign_setpoint.transcript, fixtures/s2/transcripts/a_no_verdict.transcript, fixtures/s2/transcripts/a_pass.transcript, fixtures/s2/transcripts/a_peer_faults.transcript, fixtures/s2/transcripts/a_sim_faults.transcript, fixtures/s2/transcripts/a_sim_lost.transcript, fixtures/s2/transcripts/pair.transcript, fixtures/s2/transcripts/s1_boot.transcript, fixtures/s2/transcripts/s2_flash.transcript, fixtures/s2/transcripts/s3_cycle.transcript, fixtures/s2/transcripts/sim_streams.transcript, fixtures/s2/transcripts/stream_faults.transcript, fixtures/s2/transcripts/suite.transcript, fixtures/s3/control/c_digest.transcript, fixtures/s3/control/c_engine_lost.script, fixtures/s3/control/c_handshake.transcript, fixtures/s3/control/c_heartbeat.script, fixtures/s3/control/c_outcome_unknown.script, fixtures/s3/control/c_refused.transcript, fixtures/s3/control/c_s1_boot.transcript, fixtures/s3/control/c_stop.transcript, fixtures/s3/control/held_sim.script, fixtures/s3/control/variants.lines, fixtures/s3/transcripts/probe-open.lines, fixtures/s3/transcripts/variants.lines), hbs_workspace (docs/spec/ux.md, fixtures/s3/demo/hbstudio.toml, fixtures/s3/demo/store/trust.json, fixtures/s3/digests/run-import.txt), hbstudio (docs/interfaces/hbs_view_source.md, docs/interfaces/hbstudio.md, docs/spec/ux.md)]; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 231 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 3519 file(s) from 132 dep-info file(s); none under legacy/, every .rs file scanned; 688 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## S3-R 묶음 2 핵심 gate

```text
[gate] START scans
[gate] Scans: 2153 files outside legacy/ (2151 text, 2 binary and not read, 0 unreadable); 16 banned terms; 18 wire field names and 127 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 0 time(s)
[gate] Subset marker NotSupportedYet found 17 time(s), 0 outside [hbs_plan, hbs_cli] (refused at stage end)
[gate] Proof pack demo: 557 text file(s) read in [crates/*/src/**, packs/**, fixtures/s2/packs/std/**, templates/**, conformance/**] outside [crates/*/src/fixtures/**]; 30 name(s) in test code allowed, 0 line(s) refused
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_adapter, hbs_bench, hbs_catalog, hbs_cli, hbs_debug, hbs_driver_std, hbs_engine, hbs_engine_client, hbs_files, hbs_link, hbs_machine_store, hbs_plan, hbs_record, hbs_rpc, hbs_run_store, hbs_runs, hbs_sim, hbs_simhost, hbs_station, hbs_testkit, hbs_transport, hbs_view_command, hbs_view_diagram, hbs_view_problems, hbs_view_results, hbs_view_run, hbs_view_settings, hbs_view_source, hbs_view_steps, hbs_wire, hbs_workspace, hbstudio]; crate entries [hbs_adapter, hbs_bench, hbs_catalog, hbs_cli, hbs_debug, hbs_driver_std, hbs_engine, hbs_engine_client, hbs_files, hbs_link, hbs_machine_store, hbs_plan, hbs_record, hbs_rpc, hbs_run_store, hbs_runs, hbs_schema, hbs_script, hbs_shell, hbs_sim, hbs_simhost, hbs_station, hbs_testkit, hbs_text, hbs_transport, hbs_ui, hbs_view_command, hbs_view_diagram, hbs_view_explorer, hbs_view_problems, hbs_view_results, hbs_view_run, hbs_view_settings, hbs_view_source, hbs_view_steps, hbs_wire, hbs_workspace, hbstudio]; readers of changed files [hbs_adapter (fixtures/s3/adapter/invalid-bodies.lines), hbs_bench (fixtures/s3/demo/.hbstudio/packs/demo/fan.driver.toml, fixtures/s3/demo/.hbstudio/packs/demo/pack.toml, fixtures/s3/demo/hbstudio.toml, fixtures/s3/digests/descriptors.txt), hbs_catalog (docs/interfaces/hbs_catalog.md, fixtures/s2/digests/demo.txt, fixtures/s2/digests/registry.txt, fixtures/s2/digests/std.txt, fixtures/s3/catalog/vendor-index.lines, fixtures/s3/digests/demo.txt, packs/std/types/supply.type.toml), hbs_cli (fixtures/s2/demo/runs/demo_fan.run.jsonl, fixtures/s2/demo/transcripts/demo_fan.transcript, fixtures/s2/digests/demo.txt, fixtures/s2/digests/registry.txt, fixtures/s2/digests/runs.txt, fixtures/s2/runs/a_fail_current.run.jsonl, fixtures/s2/runs/a_fail_teardown.run.jsonl, fixtures/s2/runs/a_foreign_setpoint.run.jsonl, fixtures/s2/runs/a_no_verdict.run.jsonl, fixtures/s2/runs/a_nothing.run.jsonl, fixtures/s2/runs/a_pass.run.jsonl, fixtures/s2/runs/a_peer_faults.run.jsonl, fixtures/s2/runs/a_sim_lost.run.jsonl, fixtures/s2/runs/s1_boot.run.jsonl, fixtures/s2/transcripts/a_fail_current.transcript, fixtures/s2/transcripts/a_fail_teardown.transcript, fixtures/s2/transcripts/a_foreign_setpoint.transcript, fixtures/s2/transcripts/a_no_verdict.transcript, fixtures/s2/transcripts/a_pass.transcript, fixtures/s2/transcripts/a_peer_faults.transcript, fixtures/s2/transcripts/a_sim_faults.transcript, fixtures/s2/transcripts/a_sim_lost.transcript, fixtures/s2/transcripts/pair.transcript, fixtures/s2/transcripts/s1_boot.transcript, fixtures/s2/transcripts/s2_flash.transcript, fixtures/s2/transcripts/s3_cycle.transcript, fixtures/s2/transcripts/stream_faults.transcript, fixtures/s2/transcripts/suite.transcript, fixtures/s3/cli/n6.cases, fixtures/s3/conformance/malformed/pack.toml, fixtures/s3/conformance/malformed/relay.driver.toml, fixtures/s3/conformance/refusals.cases, fixtures/s3/conformance/wrong_sim/pack.toml, fixtures/s3/conformance/wrong_sim/relay.driver.toml, fixtures/s3/control/c_digest.transcript, fixtures/s3/control/c_handshake.transcript, fixtures/s3/control/c_refused.transcript, fixtures/s3/control/c_s1_boot.transcript, fixtures/s3/control/c_stop.transcript, fixtures/s3/control/cancel_capture.transcript, fixtures/s3/control/cancel_safe_sim.script, fixtures/s3/control/held_sim.script, fixtures/s3/control/stop_safe_sim.script, fixtures/s3/control/unknown_padded.request, fixtures/s3/demo/.hbstudio/packs/demo/commands/fan.hbt, fixtures/s3/demo/.hbstudio/packs/demo/types/fan.type.toml, fixtures/s3/demo/runs/demo_fan.run.jsonl, fixtures/s3/demo/store/trust.json, fixtures/s3/demo/transcripts/pack_test.transcript, fixtures/s3/digests/conformance.txt, fixtures/s3/digests/run-import.txt, fixtures/s3/gate/relay_left.script, fixtures/s3/gate/relay_right.script, fixtures/s3/link/restart-initial.transcript, fixtures/s3/link/restart-safe.transcript, fixtures/s3/runs/s3_demo_fan_limit.run.jsonl, fixtures/s3/runs/s3_limit_static.run.jsonl, fixtures/s3/transcripts/multiple-endpoints.lines, templates/ascii_relay/pack.toml, templates/ascii_relay/relay.driver.toml, templates/hex_relay/pack.toml, templates/hex_relay/relay.driver.toml, templates/modbus_relay/pack.toml, templates/modbus_relay/relay.driver.toml, templates/scpi_supply/pack.toml, templates/scpi_supply/supply.driver.toml), hbs_debug (docs/interfaces/hbs_debug.md), hbs_driver_std (fixtures/s3/digests/conformance.txt, fixtures/s3/driver_std/drain.digest, fixtures/s3/driver_std/health.digest, fixtures/s3/driver_std/runtime.lines), hbs_engine (fixtures/s3/adapter/safe-order.cases, fixtures/s3/gate/empty.faults.toml, fixtures/s3/gate/exit.faults.toml, fixtures/s3/gate/foreign_setpoint.faults.toml, fixtures/s3/gate/gate.bench.toml, fixtures/s3/gate/gate.dut.toml, fixtures/s3/gate/gate.sim.toml, fixtures/s3/gate/late_reply.faults.toml, fixtures/s3/gate/limit.hbt, fixtures/s3/gate/no_reply.faults.toml, fixtures/s3/gate/orphan_file.script, fixtures/s3/gate/orphan_port.script, fixtures/s3/gate/out_of_limit.faults.toml, fixtures/s3/gate/parallel.hbt, fixtures/s3/gate/power.hbt, fixtures/s3/gate/reject.faults.toml, fixtures/s3/gate/safe_exit.faults.toml, fixtures/s3/gate/safe_failure.script, fixtures/s3/gate/safe_ok.script, fixtures/s3/gate/stalled.script), hbs_engine_client (fixtures/s2/runs/s1_boot.run.jsonl, fixtures/s3/control/c_digest.transcript, fixtures/s3/control/c_engine_lost.script, fixtures/s3/control/c_handshake.transcript, fixtures/s3/control/c_heartbeat.script, fixtures/s3/control/c_outcome_unknown.script, fixtures/s3/control/c_refused.transcript, fixtures/s3/control/c_s1_boot.transcript, fixtures/s3/control/c_stop.transcript, fixtures/s3/control/client_faults.lines, fixtures/s3/control/variants.lines), hbs_files (fixtures/s3/descriptors/complete.driver.toml, fixtures/s3/descriptors/device-channel.diag, fixtures/s3/descriptors/device-channel.driver.toml, fixtures/s3/descriptors/health-map-missing.diag, fixtures/s3/descriptors/health-map-missing.driver.toml, fixtures/s3/descriptors/health-no-healthy.diag, fixtures/s3/descriptors/health-no-healthy.driver.toml, fixtures/s3/descriptors/rtu-target-unit.diag, fixtures/s3/descriptors/rtu-target-unit.driver.toml, fixtures/s3/descriptors/vendor.driver.toml, fixtures/s3/digests/run-import.txt), hbs_link (conformance/common.vectors, conformance/relay@1.vectors, conformance/supply@1.vectors, fixtures/s2/transcripts/a_sim_faults.transcript, fixtures/s2/transcripts/s1_boot.transcript, fixtures/s2/transcripts/stream_faults.transcript, fixtures/s3/conformance/replay-driver.transcript, fixtures/s3/conformance/replay-eof-empty.transcript, fixtures/s3/conformance/replay-twin.transcript, fixtures/s3/conformance/replay.cases, fixtures/s3/gate/safe_failure.script, fixtures/s3/gate/safe_ok.script, fixtures/s3/link/control.transcript, fixtures/s3/link/exit.transcript, fixtures/s3/link/silent.transcript), hbs_machine_store (fixtures/s3/store/conformance.json, fixtures/s3/store/energize-before-recovery.json, fixtures/s3/store/energize.json, fixtures/s3/store/locks.json, fixtures/s3/store/permits.json, fixtures/s3/store/trust.json), hbs_record (fixtures/s2/demo/runs/demo_fan.run.jsonl, fixtures/s2/demo/runs/demo_fan_limit.run.jsonl, fixtures/s2/digests/registry.txt, fixtures/s2/runs/a_fail_current.run.jsonl, fixtures/s2/runs/a_fail_teardown.run.jsonl, fixtures/s2/runs/a_foreign_setpoint.run.jsonl, fixtures/s2/runs/a_limit_static.run.jsonl, fixtures/s2/runs/a_no_verdict.run.jsonl, fixtures/s2/runs/a_nothing.run.jsonl, fixtures/s2/runs/a_pass.run.jsonl, fixtures/s2/runs/a_peer_faults.run.jsonl, fixtures/s2/runs/a_sim_lost.run.jsonl, fixtures/s2/runs/pair.run.jsonl, fixtures/s2/runs/s1_boot.run.jsonl, fixtures/s2/runs/s2_flash.run.jsonl, fixtures/s2/runs/s3_cycle.run.jsonl, fixtures/s2/runs/stream_faults.run.jsonl, fixtures/s2/runs/suite.run.jsonl, fixtures/s3/runs/arming_checks.lines, fixtures/s3/runs/guard-refusals.lines, fixtures/s3/runs/s3_demo_fan_limit.run.jsonl, fixtures/s3/runs/s3_limit_static.run.jsonl, fixtures/s3/runs/variants.lines), hbs_run_store (fixtures/s2/demo/runs/demo_fan.run.jsonl, fixtures/s2/demo/runs/demo_fan_limit.run.jsonl, fixtures/s2/runs/a_fail_current.run.jsonl, fixtures/s2/runs/a_fail_teardown.run.jsonl, fixtures/s2/runs/a_foreign_setpoint.run.jsonl, fixtures/s2/runs/a_limit_static.run.jsonl, fixtures/s2/runs/a_no_verdict.run.jsonl, fixtures/s2/runs/a_nothing.run.jsonl, fixtures/s2/runs/a_pass.run.jsonl, fixtures/s2/runs/a_peer_faults.run.jsonl, fixtures/s2/runs/a_sim_lost.run.jsonl, fixtures/s2/runs/pair.run.jsonl, fixtures/s2/runs/s1_boot.run.jsonl, fixtures/s2/runs/s2_flash.run.jsonl, fixtures/s2/runs/s3_cycle.run.jsonl, fixtures/s2/runs/stream_faults.run.jsonl, fixtures/s2/runs/suite.run.jsonl, fixtures/s3/runs/s3_demo_fan_limit.run.jsonl, fixtures/s3/runs/s3_limit_static.run.jsonl, fixtures/s3/runs/storage-errors.lines), hbs_runs (fixtures/s3/control/c_digest.transcript, fixtures/s3/control/c_engine_lost.script, fixtures/s3/control/c_handshake.transcript, fixtures/s3/control/c_heartbeat.script, fixtures/s3/control/c_outcome_unknown.script, fixtures/s3/control/c_refused.transcript, fixtures/s3/control/c_s1_boot.transcript, fixtures/s3/control/c_stop.transcript), hbs_shell (docs/spec/ux.md), hbs_simhost (fixtures/s2/demo/transcripts/demo_fan.transcript, fixtures/s2/transcripts/a_fail_current.transcript, fixtures/s2/transcripts/a_fail_teardown.transcript, fixtures/s2/transcripts/a_foreign_setpoint.transcript, fixtures/s2/transcripts/a_no_verdict.transcript, fixtures/s2/transcripts/a_pass.transcript, fixtures/s2/transcripts/a_peer_faults.transcript, fixtures/s2/transcripts/a_sim_faults.transcript, fixtures/s2/transcripts/a_sim_lost.transcript, fixtures/s2/transcripts/pair.transcript, fixtures/s2/transcripts/s1_boot.transcript, fixtures/s2/transcripts/s2_flash.transcript, fixtures/s2/transcripts/s3_cycle.transcript, fixtures/s2/transcripts/sim_streams.transcript, fixtures/s2/transcripts/stream_faults.transcript, fixtures/s2/transcripts/suite.transcript), hbs_station (fixtures/s3/control/c_digest.transcript, fixtures/s3/control/c_engine_lost.script, fixtures/s3/control/c_handshake.transcript, fixtures/s3/control/c_heartbeat.script, fixtures/s3/control/c_outcome_unknown.script, fixtures/s3/control/c_refused.transcript, fixtures/s3/control/c_s1_boot.transcript, fixtures/s3/control/c_stop.transcript), hbs_ui (docs/spec/ux.md), hbs_view_diagram (docs/spec/ux.md), hbs_view_explorer (docs/spec/ux.md), hbs_view_problems (docs/interfaces/hbs_view_problems.md, docs/interfaces/hbs_view_source.md, docs/spec/ux.md), hbs_view_results (docs/spec/ux.md), hbs_view_run (docs/spec/ux.md, fixtures/s3/control/c_digest.transcript), hbs_view_settings (docs/interfaces/hbs_view_settings.md, docs/spec/ux.md), hbs_view_source (docs/interfaces/hbs_view_source.md, docs/spec/ux.md), hbs_wire (fixtures/s2/demo/transcripts/demo_fan.transcript, fixtures/s2/digests/registry.txt, fixtures/s2/digests/runs.txt, fixtures/s2/runs/a_fail_current.run.jsonl, fixtures/s2/runs/a_fail_teardown.run.jsonl, fixtures/s2/runs/a_foreign_setpoint.run.jsonl, fixtures/s2/runs/a_limit_static.run.jsonl, fixtures/s2/runs/a_no_verdict.run.jsonl, fixtures/s2/runs/a_nothing.run.jsonl, fixtures/s2/runs/a_pass.run.jsonl, fixtures/s2/runs/a_peer_faults.run.jsonl, fixtures/s2/runs/a_sim_lost.run.jsonl, fixtures/s2/runs/s1_boot.run.jsonl, fixtures/s2/transcripts/a_fail_current.transcript, fixtures/s2/transcripts/a_fail_teardown.transcript, fixtures/s2/transcripts/a_foreign_setpoint.transcript, fixtures/s2/transcripts/a_no_verdict.transcript, fixtures/s2/transcripts/a_pass.transcript, fixtures/s2/transcripts/a_peer_faults.transcript, fixtures/s2/transcripts/a_sim_faults.transcript, fixtures/s2/transcripts/a_sim_lost.transcript, fixtures/s2/transcripts/pair.transcript, fixtures/s2/transcripts/s1_boot.transcript, fixtures/s2/transcripts/s2_flash.transcript, fixtures/s2/transcripts/s3_cycle.transcript, fixtures/s2/transcripts/sim_streams.transcript, fixtures/s2/transcripts/stream_faults.transcript, fixtures/s2/transcripts/suite.transcript, fixtures/s3/control/c_digest.transcript, fixtures/s3/control/c_engine_lost.script, fixtures/s3/control/c_handshake.transcript, fixtures/s3/control/c_heartbeat.script, fixtures/s3/control/c_outcome_unknown.script, fixtures/s3/control/c_refused.transcript, fixtures/s3/control/c_s1_boot.transcript, fixtures/s3/control/c_stop.transcript, fixtures/s3/control/held_sim.script, fixtures/s3/control/variants.lines, fixtures/s3/transcripts/probe-open.lines, fixtures/s3/transcripts/variants.lines), hbs_workspace (docs/spec/ux.md, fixtures/s3/demo/hbstudio.toml, fixtures/s3/demo/store/trust.json, fixtures/s3/digests/run-import.txt), hbstudio (docs/interfaces/hbs_view_source.md, docs/interfaces/hbstudio.md, docs/spec/ux.md)]; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 231 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 3523 file(s) from 132 dep-info file(s); none under legacy/, every .rs file scanned; 690 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## S3-R 묶음 3 핵심 gate

```text
[gate] START scans
[gate] Scans: 2153 files outside legacy/ (2151 text, 2 binary and not read, 0 unreadable); 16 banned terms; 18 wire field names and 127 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 0 time(s)
[gate] Subset marker NotSupportedYet found 17 time(s), 0 outside [hbs_plan, hbs_cli] (refused at stage end)
[gate] Proof pack demo: 557 text file(s) read in [crates/*/src/**, packs/**, fixtures/s2/packs/std/**, templates/**, conformance/**] outside [crates/*/src/fixtures/**]; 30 name(s) in test code allowed, 0 line(s) refused
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_adapter, hbs_bench, hbs_catalog, hbs_cli, hbs_debug, hbs_driver_std, hbs_engine, hbs_engine_client, hbs_files, hbs_link, hbs_machine_store, hbs_plan, hbs_record, hbs_rpc, hbs_run_store, hbs_runs, hbs_sim, hbs_simhost, hbs_station, hbs_testkit, hbs_transport, hbs_view_command, hbs_view_diagram, hbs_view_problems, hbs_view_results, hbs_view_run, hbs_view_settings, hbs_view_source, hbs_view_steps, hbs_wire, hbs_workspace, hbstudio]; crate entries [hbs_adapter, hbs_bench, hbs_catalog, hbs_cli, hbs_debug, hbs_driver_std, hbs_engine, hbs_engine_client, hbs_files, hbs_link, hbs_machine_store, hbs_plan, hbs_record, hbs_rpc, hbs_run_store, hbs_runs, hbs_schema, hbs_script, hbs_shell, hbs_sim, hbs_simhost, hbs_station, hbs_testkit, hbs_text, hbs_transport, hbs_ui, hbs_view_command, hbs_view_diagram, hbs_view_explorer, hbs_view_problems, hbs_view_results, hbs_view_run, hbs_view_settings, hbs_view_source, hbs_view_steps, hbs_wire, hbs_workspace, hbstudio]; readers of changed files [hbs_adapter (fixtures/s3/adapter/invalid-bodies.lines), hbs_bench (fixtures/s3/demo/.hbstudio/packs/demo/fan.driver.toml, fixtures/s3/demo/.hbstudio/packs/demo/pack.toml, fixtures/s3/demo/hbstudio.toml, fixtures/s3/digests/descriptors.txt), hbs_catalog (docs/interfaces/hbs_catalog.md, fixtures/s2/digests/demo.txt, fixtures/s2/digests/registry.txt, fixtures/s2/digests/std.txt, fixtures/s3/catalog/vendor-index.lines, fixtures/s3/digests/demo.txt, packs/std/types/supply.type.toml), hbs_cli (fixtures/s2/demo/runs/demo_fan.run.jsonl, fixtures/s2/demo/transcripts/demo_fan.transcript, fixtures/s2/digests/demo.txt, fixtures/s2/digests/registry.txt, fixtures/s2/digests/runs.txt, fixtures/s2/runs/a_fail_current.run.jsonl, fixtures/s2/runs/a_fail_teardown.run.jsonl, fixtures/s2/runs/a_foreign_setpoint.run.jsonl, fixtures/s2/runs/a_no_verdict.run.jsonl, fixtures/s2/runs/a_nothing.run.jsonl, fixtures/s2/runs/a_pass.run.jsonl, fixtures/s2/runs/a_peer_faults.run.jsonl, fixtures/s2/runs/a_sim_lost.run.jsonl, fixtures/s2/runs/s1_boot.run.jsonl, fixtures/s2/transcripts/a_fail_current.transcript, fixtures/s2/transcripts/a_fail_teardown.transcript, fixtures/s2/transcripts/a_foreign_setpoint.transcript, fixtures/s2/transcripts/a_no_verdict.transcript, fixtures/s2/transcripts/a_pass.transcript, fixtures/s2/transcripts/a_peer_faults.transcript, fixtures/s2/transcripts/a_sim_faults.transcript, fixtures/s2/transcripts/a_sim_lost.transcript, fixtures/s2/transcripts/pair.transcript, fixtures/s2/transcripts/s1_boot.transcript, fixtures/s2/transcripts/s2_flash.transcript, fixtures/s2/transcripts/s3_cycle.transcript, fixtures/s2/transcripts/stream_faults.transcript, fixtures/s2/transcripts/suite.transcript, fixtures/s3/cli/n6.cases, fixtures/s3/conformance/malformed/pack.toml, fixtures/s3/conformance/malformed/relay.driver.toml, fixtures/s3/conformance/refusals.cases, fixtures/s3/conformance/wrong_sim/pack.toml, fixtures/s3/conformance/wrong_sim/relay.driver.toml, fixtures/s3/control/c_digest.transcript, fixtures/s3/control/c_handshake.transcript, fixtures/s3/control/c_refused.transcript, fixtures/s3/control/c_s1_boot.transcript, fixtures/s3/control/c_stop.transcript, fixtures/s3/control/cancel_capture.transcript, fixtures/s3/control/cancel_safe_sim.script, fixtures/s3/control/held_sim.script, fixtures/s3/control/stop_safe_sim.script, fixtures/s3/control/unknown_padded.request, fixtures/s3/demo/.hbstudio/packs/demo/commands/fan.hbt, fixtures/s3/demo/.hbstudio/packs/demo/types/fan.type.toml, fixtures/s3/demo/runs/demo_fan.run.jsonl, fixtures/s3/demo/store/trust.json, fixtures/s3/demo/transcripts/pack_test.transcript, fixtures/s3/digests/conformance.txt, fixtures/s3/digests/run-import.txt, fixtures/s3/gate/relay_left.script, fixtures/s3/gate/relay_right.script, fixtures/s3/link/restart-initial.transcript, fixtures/s3/link/restart-safe.transcript, fixtures/s3/runs/s3_demo_fan_limit.run.jsonl, fixtures/s3/runs/s3_limit_static.run.jsonl, fixtures/s3/transcripts/multiple-endpoints.lines, templates/ascii_relay/pack.toml, templates/ascii_relay/relay.driver.toml, templates/hex_relay/pack.toml, templates/hex_relay/relay.driver.toml, templates/modbus_relay/pack.toml, templates/modbus_relay/relay.driver.toml, templates/scpi_supply/pack.toml, templates/scpi_supply/supply.driver.toml), hbs_debug (docs/interfaces/hbs_debug.md), hbs_driver_std (fixtures/s3/digests/conformance.txt, fixtures/s3/driver_std/drain.digest, fixtures/s3/driver_std/health.digest, fixtures/s3/driver_std/runtime.lines), hbs_engine (fixtures/s3/adapter/safe-order.cases, fixtures/s3/gate/empty.faults.toml, fixtures/s3/gate/exit.faults.toml, fixtures/s3/gate/foreign_setpoint.faults.toml, fixtures/s3/gate/gate.bench.toml, fixtures/s3/gate/gate.dut.toml, fixtures/s3/gate/gate.sim.toml, fixtures/s3/gate/late_reply.faults.toml, fixtures/s3/gate/limit.hbt, fixtures/s3/gate/no_reply.faults.toml, fixtures/s3/gate/orphan_file.script, fixtures/s3/gate/orphan_port.script, fixtures/s3/gate/out_of_limit.faults.toml, fixtures/s3/gate/parallel.hbt, fixtures/s3/gate/power.hbt, fixtures/s3/gate/reject.faults.toml, fixtures/s3/gate/safe_exit.faults.toml, fixtures/s3/gate/safe_failure.script, fixtures/s3/gate/safe_ok.script, fixtures/s3/gate/stalled.script), hbs_engine_client (fixtures/s2/runs/s1_boot.run.jsonl, fixtures/s3/control/c_digest.transcript, fixtures/s3/control/c_engine_lost.script, fixtures/s3/control/c_handshake.transcript, fixtures/s3/control/c_heartbeat.script, fixtures/s3/control/c_outcome_unknown.script, fixtures/s3/control/c_refused.transcript, fixtures/s3/control/c_s1_boot.transcript, fixtures/s3/control/c_stop.transcript, fixtures/s3/control/client_faults.lines, fixtures/s3/control/variants.lines), hbs_files (fixtures/s3/descriptors/complete.driver.toml, fixtures/s3/descriptors/device-channel.diag, fixtures/s3/descriptors/device-channel.driver.toml, fixtures/s3/descriptors/health-map-missing.diag, fixtures/s3/descriptors/health-map-missing.driver.toml, fixtures/s3/descriptors/health-no-healthy.diag, fixtures/s3/descriptors/health-no-healthy.driver.toml, fixtures/s3/descriptors/rtu-target-unit.diag, fixtures/s3/descriptors/rtu-target-unit.driver.toml, fixtures/s3/descriptors/vendor.driver.toml, fixtures/s3/digests/run-import.txt), hbs_link (conformance/common.vectors, conformance/relay@1.vectors, conformance/supply@1.vectors, fixtures/s2/transcripts/a_sim_faults.transcript, fixtures/s2/transcripts/s1_boot.transcript, fixtures/s2/transcripts/stream_faults.transcript, fixtures/s3/conformance/replay-driver.transcript, fixtures/s3/conformance/replay-eof-empty.transcript, fixtures/s3/conformance/replay-twin.transcript, fixtures/s3/conformance/replay.cases, fixtures/s3/gate/safe_failure.script, fixtures/s3/gate/safe_ok.script, fixtures/s3/link/control.transcript, fixtures/s3/link/exit.transcript, fixtures/s3/link/silent.transcript), hbs_machine_store (fixtures/s3/store/conformance.json, fixtures/s3/store/energize-before-recovery.json, fixtures/s3/store/energize.json, fixtures/s3/store/locks.json, fixtures/s3/store/permits.json, fixtures/s3/store/trust.json), hbs_record (fixtures/s2/demo/runs/demo_fan.run.jsonl, fixtures/s2/demo/runs/demo_fan_limit.run.jsonl, fixtures/s2/digests/registry.txt, fixtures/s2/runs/a_fail_current.run.jsonl, fixtures/s2/runs/a_fail_teardown.run.jsonl, fixtures/s2/runs/a_foreign_setpoint.run.jsonl, fixtures/s2/runs/a_limit_static.run.jsonl, fixtures/s2/runs/a_no_verdict.run.jsonl, fixtures/s2/runs/a_nothing.run.jsonl, fixtures/s2/runs/a_pass.run.jsonl, fixtures/s2/runs/a_peer_faults.run.jsonl, fixtures/s2/runs/a_sim_lost.run.jsonl, fixtures/s2/runs/pair.run.jsonl, fixtures/s2/runs/s1_boot.run.jsonl, fixtures/s2/runs/s2_flash.run.jsonl, fixtures/s2/runs/s3_cycle.run.jsonl, fixtures/s2/runs/stream_faults.run.jsonl, fixtures/s2/runs/suite.run.jsonl, fixtures/s3/runs/arming_checks.lines, fixtures/s3/runs/guard-refusals.lines, fixtures/s3/runs/s3_demo_fan_limit.run.jsonl, fixtures/s3/runs/s3_limit_static.run.jsonl, fixtures/s3/runs/variants.lines), hbs_run_store (fixtures/s2/demo/runs/demo_fan.run.jsonl, fixtures/s2/demo/runs/demo_fan_limit.run.jsonl, fixtures/s2/runs/a_fail_current.run.jsonl, fixtures/s2/runs/a_fail_teardown.run.jsonl, fixtures/s2/runs/a_foreign_setpoint.run.jsonl, fixtures/s2/runs/a_limit_static.run.jsonl, fixtures/s2/runs/a_no_verdict.run.jsonl, fixtures/s2/runs/a_nothing.run.jsonl, fixtures/s2/runs/a_pass.run.jsonl, fixtures/s2/runs/a_peer_faults.run.jsonl, fixtures/s2/runs/a_sim_lost.run.jsonl, fixtures/s2/runs/pair.run.jsonl, fixtures/s2/runs/s1_boot.run.jsonl, fixtures/s2/runs/s2_flash.run.jsonl, fixtures/s2/runs/s3_cycle.run.jsonl, fixtures/s2/runs/stream_faults.run.jsonl, fixtures/s2/runs/suite.run.jsonl, fixtures/s3/runs/s3_demo_fan_limit.run.jsonl, fixtures/s3/runs/s3_limit_static.run.jsonl, fixtures/s3/runs/storage-errors.lines), hbs_runs (fixtures/s3/control/c_digest.transcript, fixtures/s3/control/c_engine_lost.script, fixtures/s3/control/c_handshake.transcript, fixtures/s3/control/c_heartbeat.script, fixtures/s3/control/c_outcome_unknown.script, fixtures/s3/control/c_refused.transcript, fixtures/s3/control/c_s1_boot.transcript, fixtures/s3/control/c_stop.transcript), hbs_shell (docs/spec/ux.md), hbs_simhost (fixtures/s2/demo/transcripts/demo_fan.transcript, fixtures/s2/transcripts/a_fail_current.transcript, fixtures/s2/transcripts/a_fail_teardown.transcript, fixtures/s2/transcripts/a_foreign_setpoint.transcript, fixtures/s2/transcripts/a_no_verdict.transcript, fixtures/s2/transcripts/a_pass.transcript, fixtures/s2/transcripts/a_peer_faults.transcript, fixtures/s2/transcripts/a_sim_faults.transcript, fixtures/s2/transcripts/a_sim_lost.transcript, fixtures/s2/transcripts/pair.transcript, fixtures/s2/transcripts/s1_boot.transcript, fixtures/s2/transcripts/s2_flash.transcript, fixtures/s2/transcripts/s3_cycle.transcript, fixtures/s2/transcripts/sim_streams.transcript, fixtures/s2/transcripts/stream_faults.transcript, fixtures/s2/transcripts/suite.transcript), hbs_station (fixtures/s3/control/c_digest.transcript, fixtures/s3/control/c_engine_lost.script, fixtures/s3/control/c_handshake.transcript, fixtures/s3/control/c_heartbeat.script, fixtures/s3/control/c_outcome_unknown.script, fixtures/s3/control/c_refused.transcript, fixtures/s3/control/c_s1_boot.transcript, fixtures/s3/control/c_stop.transcript), hbs_ui (docs/spec/ux.md), hbs_view_diagram (docs/spec/ux.md), hbs_view_explorer (docs/spec/ux.md), hbs_view_problems (docs/interfaces/hbs_view_problems.md, docs/interfaces/hbs_view_source.md, docs/spec/ux.md), hbs_view_results (docs/spec/ux.md), hbs_view_run (docs/spec/ux.md, fixtures/s3/control/c_digest.transcript), hbs_view_settings (docs/interfaces/hbs_view_settings.md, docs/spec/ux.md), hbs_view_source (docs/interfaces/hbs_view_source.md, docs/spec/ux.md), hbs_wire (fixtures/s2/demo/transcripts/demo_fan.transcript, fixtures/s2/digests/registry.txt, fixtures/s2/digests/runs.txt, fixtures/s2/runs/a_fail_current.run.jsonl, fixtures/s2/runs/a_fail_teardown.run.jsonl, fixtures/s2/runs/a_foreign_setpoint.run.jsonl, fixtures/s2/runs/a_limit_static.run.jsonl, fixtures/s2/runs/a_no_verdict.run.jsonl, fixtures/s2/runs/a_nothing.run.jsonl, fixtures/s2/runs/a_pass.run.jsonl, fixtures/s2/runs/a_peer_faults.run.jsonl, fixtures/s2/runs/a_sim_lost.run.jsonl, fixtures/s2/runs/s1_boot.run.jsonl, fixtures/s2/transcripts/a_fail_current.transcript, fixtures/s2/transcripts/a_fail_teardown.transcript, fixtures/s2/transcripts/a_foreign_setpoint.transcript, fixtures/s2/transcripts/a_no_verdict.transcript, fixtures/s2/transcripts/a_pass.transcript, fixtures/s2/transcripts/a_peer_faults.transcript, fixtures/s2/transcripts/a_sim_faults.transcript, fixtures/s2/transcripts/a_sim_lost.transcript, fixtures/s2/transcripts/pair.transcript, fixtures/s2/transcripts/s1_boot.transcript, fixtures/s2/transcripts/s2_flash.transcript, fixtures/s2/transcripts/s3_cycle.transcript, fixtures/s2/transcripts/sim_streams.transcript, fixtures/s2/transcripts/stream_faults.transcript, fixtures/s2/transcripts/suite.transcript, fixtures/s3/control/c_digest.transcript, fixtures/s3/control/c_engine_lost.script, fixtures/s3/control/c_handshake.transcript, fixtures/s3/control/c_heartbeat.script, fixtures/s3/control/c_outcome_unknown.script, fixtures/s3/control/c_refused.transcript, fixtures/s3/control/c_s1_boot.transcript, fixtures/s3/control/c_stop.transcript, fixtures/s3/control/held_sim.script, fixtures/s3/control/variants.lines, fixtures/s3/transcripts/probe-open.lines, fixtures/s3/transcripts/variants.lines), hbs_workspace (docs/spec/ux.md, fixtures/s3/demo/hbstudio.toml, fixtures/s3/demo/store/trust.json, fixtures/s3/digests/run-import.txt), hbstudio (docs/interfaces/hbs_view_source.md, docs/interfaces/hbstudio.md, docs/spec/ux.md)]; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 231 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 3523 file(s) from 132 dep-info file(s); none under legacy/, every .rs file scanned; 690 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## S3-R 묶음 4 핵심 gate

```text
[gate] START scans
[gate] Scans: 2155 files outside legacy/ (2153 text, 2 binary and not read, 0 unreadable); 16 banned terms; 18 wire field names and 127 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 0 time(s)
[gate] Subset marker NotSupportedYet found 17 time(s), 0 outside [hbs_plan, hbs_cli] (refused at stage end)
[gate] Proof pack demo: 557 text file(s) read in [crates/*/src/**, packs/**, fixtures/s2/packs/std/**, templates/**, conformance/**] outside [crates/*/src/fixtures/**]; 30 name(s) in test code allowed, 0 line(s) refused
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_adapter, hbs_bench, hbs_catalog, hbs_cli, hbs_debug, hbs_driver_std, hbs_engine, hbs_engine_client, hbs_files, hbs_link, hbs_machine_store, hbs_plan, hbs_record, hbs_rpc, hbs_run_store, hbs_runs, hbs_sim, hbs_simhost, hbs_station, hbs_testkit, hbs_transport, hbs_view_command, hbs_view_diagram, hbs_view_problems, hbs_view_results, hbs_view_run, hbs_view_settings, hbs_view_source, hbs_view_steps, hbs_wire, hbs_workspace, hbstudio]; crate entries [hbs_adapter, hbs_bench, hbs_catalog, hbs_cli, hbs_debug, hbs_driver_std, hbs_engine, hbs_engine_client, hbs_files, hbs_link, hbs_machine_store, hbs_plan, hbs_record, hbs_rpc, hbs_run_store, hbs_runs, hbs_schema, hbs_script, hbs_shell, hbs_sim, hbs_simhost, hbs_station, hbs_testkit, hbs_text, hbs_transport, hbs_ui, hbs_view_command, hbs_view_diagram, hbs_view_explorer, hbs_view_problems, hbs_view_results, hbs_view_run, hbs_view_settings, hbs_view_source, hbs_view_steps, hbs_wire, hbs_workspace, hbstudio]; readers of changed files [hbs_adapter (fixtures/s3/adapter/invalid-bodies.lines), hbs_bench (fixtures/s3/demo/.hbstudio/packs/demo/fan.driver.toml, fixtures/s3/demo/.hbstudio/packs/demo/pack.toml, fixtures/s3/demo/hbstudio.toml, fixtures/s3/digests/descriptors.txt), hbs_catalog (docs/interfaces/hbs_catalog.md, fixtures/s2/digests/demo.txt, fixtures/s2/digests/registry.txt, fixtures/s2/digests/std.txt, fixtures/s3/catalog/vendor-index.lines, fixtures/s3/digests/demo.txt, packs/std/types/supply.type.toml), hbs_cli (fixtures/s2/demo/runs/demo_fan.run.jsonl, fixtures/s2/demo/transcripts/demo_fan.transcript, fixtures/s2/digests/demo.txt, fixtures/s2/digests/registry.txt, fixtures/s2/digests/runs.txt, fixtures/s2/runs/a_fail_current.run.jsonl, fixtures/s2/runs/a_fail_teardown.run.jsonl, fixtures/s2/runs/a_foreign_setpoint.run.jsonl, fixtures/s2/runs/a_no_verdict.run.jsonl, fixtures/s2/runs/a_nothing.run.jsonl, fixtures/s2/runs/a_pass.run.jsonl, fixtures/s2/runs/a_peer_faults.run.jsonl, fixtures/s2/runs/a_sim_lost.run.jsonl, fixtures/s2/runs/s1_boot.run.jsonl, fixtures/s2/transcripts/a_fail_current.transcript, fixtures/s2/transcripts/a_fail_teardown.transcript, fixtures/s2/transcripts/a_foreign_setpoint.transcript, fixtures/s2/transcripts/a_no_verdict.transcript, fixtures/s2/transcripts/a_pass.transcript, fixtures/s2/transcripts/a_peer_faults.transcript, fixtures/s2/transcripts/a_sim_faults.transcript, fixtures/s2/transcripts/a_sim_lost.transcript, fixtures/s2/transcripts/pair.transcript, fixtures/s2/transcripts/s1_boot.transcript, fixtures/s2/transcripts/s2_flash.transcript, fixtures/s2/transcripts/s3_cycle.transcript, fixtures/s2/transcripts/stream_faults.transcript, fixtures/s2/transcripts/suite.transcript, fixtures/s3/cli/n6.cases, fixtures/s3/conformance/malformed/pack.toml, fixtures/s3/conformance/malformed/relay.driver.toml, fixtures/s3/conformance/refusals.cases, fixtures/s3/conformance/wrong_sim/pack.toml, fixtures/s3/conformance/wrong_sim/relay.driver.toml, fixtures/s3/control/c_digest.transcript, fixtures/s3/control/c_handshake.transcript, fixtures/s3/control/c_refused.transcript, fixtures/s3/control/c_s1_boot.transcript, fixtures/s3/control/c_stop.transcript, fixtures/s3/control/cancel_capture.transcript, fixtures/s3/control/cancel_safe_sim.script, fixtures/s3/control/held_sim.script, fixtures/s3/control/stop_safe_sim.script, fixtures/s3/control/unknown_padded.request, fixtures/s3/demo/.hbstudio/packs/demo/commands/fan.hbt, fixtures/s3/demo/.hbstudio/packs/demo/types/fan.type.toml, fixtures/s3/demo/runs/demo_fan.run.jsonl, fixtures/s3/demo/store/trust.json, fixtures/s3/demo/transcripts/pack_test.transcript, fixtures/s3/digests/conformance.txt, fixtures/s3/digests/run-import.txt, fixtures/s3/gate/relay_left.script, fixtures/s3/gate/relay_right.script, fixtures/s3/link/restart-initial.transcript, fixtures/s3/link/restart-safe.transcript, fixtures/s3/runs/s3_demo_fan_limit.run.jsonl, fixtures/s3/runs/s3_limit_static.run.jsonl, fixtures/s3/transcripts/multiple-endpoints.lines, templates/ascii_relay/pack.toml, templates/ascii_relay/relay.driver.toml, templates/hex_relay/pack.toml, templates/hex_relay/relay.driver.toml, templates/modbus_relay/pack.toml, templates/modbus_relay/relay.driver.toml, templates/scpi_supply/pack.toml, templates/scpi_supply/supply.driver.toml), hbs_debug (docs/interfaces/hbs_debug.md), hbs_driver_std (fixtures/s3/digests/conformance.txt, fixtures/s3/driver_std/drain.digest, fixtures/s3/driver_std/health.digest, fixtures/s3/driver_std/runtime.lines), hbs_engine (fixtures/s3/adapter/safe-order.cases, fixtures/s3/gate/empty.faults.toml, fixtures/s3/gate/exit.faults.toml, fixtures/s3/gate/foreign_setpoint.faults.toml, fixtures/s3/gate/gate.bench.toml, fixtures/s3/gate/gate.dut.toml, fixtures/s3/gate/gate.sim.toml, fixtures/s3/gate/late_reply.faults.toml, fixtures/s3/gate/limit.hbt, fixtures/s3/gate/no_reply.faults.toml, fixtures/s3/gate/orphan_file.script, fixtures/s3/gate/orphan_port.script, fixtures/s3/gate/out_of_limit.faults.toml, fixtures/s3/gate/parallel.hbt, fixtures/s3/gate/power.hbt, fixtures/s3/gate/reject.faults.toml, fixtures/s3/gate/safe_exit.faults.toml, fixtures/s3/gate/safe_failure.script, fixtures/s3/gate/safe_ok.script, fixtures/s3/gate/stalled.script), hbs_engine_client (fixtures/s2/runs/s1_boot.run.jsonl, fixtures/s3/control/c_digest.transcript, fixtures/s3/control/c_engine_lost.script, fixtures/s3/control/c_handshake.transcript, fixtures/s3/control/c_heartbeat.script, fixtures/s3/control/c_outcome_unknown.script, fixtures/s3/control/c_refused.transcript, fixtures/s3/control/c_s1_boot.transcript, fixtures/s3/control/c_stop.transcript, fixtures/s3/control/client_faults.lines, fixtures/s3/control/variants.lines), hbs_files (fixtures/s3/descriptors/complete.driver.toml, fixtures/s3/descriptors/device-channel.diag, fixtures/s3/descriptors/device-channel.driver.toml, fixtures/s3/descriptors/health-map-missing.diag, fixtures/s3/descriptors/health-map-missing.driver.toml, fixtures/s3/descriptors/health-no-healthy.diag, fixtures/s3/descriptors/health-no-healthy.driver.toml, fixtures/s3/descriptors/rtu-target-unit.diag, fixtures/s3/descriptors/rtu-target-unit.driver.toml, fixtures/s3/descriptors/vendor.driver.toml, fixtures/s3/digests/run-import.txt), hbs_link (conformance/common.vectors, conformance/relay@1.vectors, conformance/supply@1.vectors, fixtures/s2/transcripts/a_sim_faults.transcript, fixtures/s2/transcripts/s1_boot.transcript, fixtures/s2/transcripts/stream_faults.transcript, fixtures/s3/conformance/replay-driver.transcript, fixtures/s3/conformance/replay-eof-empty.transcript, fixtures/s3/conformance/replay-twin.transcript, fixtures/s3/conformance/replay.cases, fixtures/s3/gate/safe_failure.script, fixtures/s3/gate/safe_ok.script, fixtures/s3/link/control.transcript, fixtures/s3/link/exit.transcript, fixtures/s3/link/silent.transcript), hbs_machine_store (fixtures/s3/store/conformance.json, fixtures/s3/store/energize-before-recovery.json, fixtures/s3/store/energize.json, fixtures/s3/store/locks.json, fixtures/s3/store/permits.json, fixtures/s3/store/trust.json), hbs_record (fixtures/s2/demo/runs/demo_fan.run.jsonl, fixtures/s2/demo/runs/demo_fan_limit.run.jsonl, fixtures/s2/digests/registry.txt, fixtures/s2/runs/a_fail_current.run.jsonl, fixtures/s2/runs/a_fail_teardown.run.jsonl, fixtures/s2/runs/a_foreign_setpoint.run.jsonl, fixtures/s2/runs/a_limit_static.run.jsonl, fixtures/s2/runs/a_no_verdict.run.jsonl, fixtures/s2/runs/a_nothing.run.jsonl, fixtures/s2/runs/a_pass.run.jsonl, fixtures/s2/runs/a_peer_faults.run.jsonl, fixtures/s2/runs/a_sim_lost.run.jsonl, fixtures/s2/runs/pair.run.jsonl, fixtures/s2/runs/s1_boot.run.jsonl, fixtures/s2/runs/s2_flash.run.jsonl, fixtures/s2/runs/s3_cycle.run.jsonl, fixtures/s2/runs/stream_faults.run.jsonl, fixtures/s2/runs/suite.run.jsonl, fixtures/s3/runs/arming_checks.lines, fixtures/s3/runs/guard-refusals.lines, fixtures/s3/runs/s3_demo_fan_limit.run.jsonl, fixtures/s3/runs/s3_limit_static.run.jsonl, fixtures/s3/runs/variants.lines), hbs_run_store (fixtures/s2/demo/runs/demo_fan.run.jsonl, fixtures/s2/demo/runs/demo_fan_limit.run.jsonl, fixtures/s2/runs/a_fail_current.run.jsonl, fixtures/s2/runs/a_fail_teardown.run.jsonl, fixtures/s2/runs/a_foreign_setpoint.run.jsonl, fixtures/s2/runs/a_limit_static.run.jsonl, fixtures/s2/runs/a_no_verdict.run.jsonl, fixtures/s2/runs/a_nothing.run.jsonl, fixtures/s2/runs/a_pass.run.jsonl, fixtures/s2/runs/a_peer_faults.run.jsonl, fixtures/s2/runs/a_sim_lost.run.jsonl, fixtures/s2/runs/pair.run.jsonl, fixtures/s2/runs/s1_boot.run.jsonl, fixtures/s2/runs/s2_flash.run.jsonl, fixtures/s2/runs/s3_cycle.run.jsonl, fixtures/s2/runs/stream_faults.run.jsonl, fixtures/s2/runs/suite.run.jsonl, fixtures/s3/runs/s3_demo_fan_limit.run.jsonl, fixtures/s3/runs/s3_limit_static.run.jsonl, fixtures/s3/runs/storage-errors.lines), hbs_runs (fixtures/s3/control/c_digest.transcript, fixtures/s3/control/c_engine_lost.script, fixtures/s3/control/c_handshake.transcript, fixtures/s3/control/c_heartbeat.script, fixtures/s3/control/c_outcome_unknown.script, fixtures/s3/control/c_refused.transcript, fixtures/s3/control/c_s1_boot.transcript, fixtures/s3/control/c_stop.transcript), hbs_shell (docs/spec/ux.md), hbs_simhost (fixtures/s2/demo/transcripts/demo_fan.transcript, fixtures/s2/transcripts/a_fail_current.transcript, fixtures/s2/transcripts/a_fail_teardown.transcript, fixtures/s2/transcripts/a_foreign_setpoint.transcript, fixtures/s2/transcripts/a_no_verdict.transcript, fixtures/s2/transcripts/a_pass.transcript, fixtures/s2/transcripts/a_peer_faults.transcript, fixtures/s2/transcripts/a_sim_faults.transcript, fixtures/s2/transcripts/a_sim_lost.transcript, fixtures/s2/transcripts/pair.transcript, fixtures/s2/transcripts/s1_boot.transcript, fixtures/s2/transcripts/s2_flash.transcript, fixtures/s2/transcripts/s3_cycle.transcript, fixtures/s2/transcripts/sim_streams.transcript, fixtures/s2/transcripts/stream_faults.transcript, fixtures/s2/transcripts/suite.transcript), hbs_station (fixtures/s3/control/c_digest.transcript, fixtures/s3/control/c_engine_lost.script, fixtures/s3/control/c_handshake.transcript, fixtures/s3/control/c_heartbeat.script, fixtures/s3/control/c_outcome_unknown.script, fixtures/s3/control/c_refused.transcript, fixtures/s3/control/c_s1_boot.transcript, fixtures/s3/control/c_stop.transcript), hbs_ui (docs/spec/ux.md), hbs_view_diagram (docs/spec/ux.md), hbs_view_explorer (docs/spec/ux.md), hbs_view_problems (docs/interfaces/hbs_view_problems.md, docs/interfaces/hbs_view_source.md, docs/spec/ux.md), hbs_view_results (docs/spec/ux.md), hbs_view_run (docs/spec/ux.md, fixtures/s3/control/c_digest.transcript), hbs_view_settings (docs/interfaces/hbs_view_settings.md, docs/spec/ux.md), hbs_view_source (docs/interfaces/hbs_view_source.md, docs/spec/ux.md), hbs_wire (fixtures/s2/demo/transcripts/demo_fan.transcript, fixtures/s2/digests/registry.txt, fixtures/s2/digests/runs.txt, fixtures/s2/runs/a_fail_current.run.jsonl, fixtures/s2/runs/a_fail_teardown.run.jsonl, fixtures/s2/runs/a_foreign_setpoint.run.jsonl, fixtures/s2/runs/a_limit_static.run.jsonl, fixtures/s2/runs/a_no_verdict.run.jsonl, fixtures/s2/runs/a_nothing.run.jsonl, fixtures/s2/runs/a_pass.run.jsonl, fixtures/s2/runs/a_peer_faults.run.jsonl, fixtures/s2/runs/a_sim_lost.run.jsonl, fixtures/s2/runs/s1_boot.run.jsonl, fixtures/s2/transcripts/a_fail_current.transcript, fixtures/s2/transcripts/a_fail_teardown.transcript, fixtures/s2/transcripts/a_foreign_setpoint.transcript, fixtures/s2/transcripts/a_no_verdict.transcript, fixtures/s2/transcripts/a_pass.transcript, fixtures/s2/transcripts/a_peer_faults.transcript, fixtures/s2/transcripts/a_sim_faults.transcript, fixtures/s2/transcripts/a_sim_lost.transcript, fixtures/s2/transcripts/pair.transcript, fixtures/s2/transcripts/s1_boot.transcript, fixtures/s2/transcripts/s2_flash.transcript, fixtures/s2/transcripts/s3_cycle.transcript, fixtures/s2/transcripts/sim_streams.transcript, fixtures/s2/transcripts/stream_faults.transcript, fixtures/s2/transcripts/suite.transcript, fixtures/s3/control/c_digest.transcript, fixtures/s3/control/c_engine_lost.script, fixtures/s3/control/c_handshake.transcript, fixtures/s3/control/c_heartbeat.script, fixtures/s3/control/c_outcome_unknown.script, fixtures/s3/control/c_refused.transcript, fixtures/s3/control/c_s1_boot.transcript, fixtures/s3/control/c_stop.transcript, fixtures/s3/control/held_sim.script, fixtures/s3/control/variants.lines, fixtures/s3/transcripts/probe-open.lines, fixtures/s3/transcripts/variants.lines), hbs_workspace (docs/spec/ux.md, fixtures/s3/demo/hbstudio.toml, fixtures/s3/demo/store/trust.json, fixtures/s3/digests/run-import.txt), hbstudio (docs/interfaces/hbs_view_source.md, docs/interfaces/hbstudio.md, docs/spec/ux.md)]; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 231 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 3525 file(s) from 132 dep-info file(s); none under legacy/, every .rs file scanned; 690 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## S3-R 묶음 5 핵심 gate

```text
[gate] START scans
[gate] Scans: 2157 files outside legacy/ (2155 text, 2 binary and not read, 0 unreadable); 16 banned terms; 18 wire field names and 127 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 0 time(s)
[gate] Subset marker NotSupportedYet found 17 time(s), 0 outside [hbs_plan, hbs_cli] (refused at stage end)
[gate] Proof pack demo: 557 text file(s) read in [crates/*/src/**, packs/**, fixtures/s2/packs/std/**, templates/**, conformance/**] outside [crates/*/src/fixtures/**]; 30 name(s) in test code allowed, 0 line(s) refused
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_adapter, hbs_bench, hbs_catalog, hbs_cli, hbs_debug, hbs_driver_std, hbs_engine, hbs_engine_client, hbs_files, hbs_link, hbs_machine_store, hbs_plan, hbs_record, hbs_rpc, hbs_run_store, hbs_runs, hbs_sim, hbs_simhost, hbs_station, hbs_testkit, hbs_transport, hbs_view_command, hbs_view_diagram, hbs_view_problems, hbs_view_results, hbs_view_run, hbs_view_settings, hbs_view_source, hbs_view_steps, hbs_wire, hbs_workspace, hbstudio]; crate entries [hbs_adapter, hbs_bench, hbs_catalog, hbs_cli, hbs_debug, hbs_driver_std, hbs_engine, hbs_engine_client, hbs_files, hbs_link, hbs_machine_store, hbs_plan, hbs_record, hbs_rpc, hbs_run_store, hbs_runs, hbs_schema, hbs_script, hbs_shell, hbs_sim, hbs_simhost, hbs_station, hbs_testkit, hbs_text, hbs_transport, hbs_ui, hbs_view_command, hbs_view_diagram, hbs_view_explorer, hbs_view_problems, hbs_view_results, hbs_view_run, hbs_view_settings, hbs_view_source, hbs_view_steps, hbs_wire, hbs_workspace, hbstudio]; readers of changed files [hbs_adapter (fixtures/s3/adapter/invalid-bodies.lines), hbs_bench (fixtures/s3/demo/.hbstudio/packs/demo/fan.driver.toml, fixtures/s3/demo/.hbstudio/packs/demo/pack.toml, fixtures/s3/demo/hbstudio.toml, fixtures/s3/digests/descriptors.txt), hbs_catalog (docs/interfaces/hbs_catalog.md, fixtures/s2/digests/demo.txt, fixtures/s2/digests/registry.txt, fixtures/s2/digests/std.txt, fixtures/s3/catalog/vendor-index.lines, fixtures/s3/digests/demo.txt, packs/std/types/supply.type.toml), hbs_cli (fixtures/s2/demo/runs/demo_fan.run.jsonl, fixtures/s2/demo/transcripts/demo_fan.transcript, fixtures/s2/digests/demo.txt, fixtures/s2/digests/registry.txt, fixtures/s2/digests/runs.txt, fixtures/s2/runs/a_fail_current.run.jsonl, fixtures/s2/runs/a_fail_teardown.run.jsonl, fixtures/s2/runs/a_foreign_setpoint.run.jsonl, fixtures/s2/runs/a_no_verdict.run.jsonl, fixtures/s2/runs/a_nothing.run.jsonl, fixtures/s2/runs/a_pass.run.jsonl, fixtures/s2/runs/a_peer_faults.run.jsonl, fixtures/s2/runs/a_sim_lost.run.jsonl, fixtures/s2/runs/s1_boot.run.jsonl, fixtures/s2/transcripts/a_fail_current.transcript, fixtures/s2/transcripts/a_fail_teardown.transcript, fixtures/s2/transcripts/a_foreign_setpoint.transcript, fixtures/s2/transcripts/a_no_verdict.transcript, fixtures/s2/transcripts/a_pass.transcript, fixtures/s2/transcripts/a_peer_faults.transcript, fixtures/s2/transcripts/a_sim_faults.transcript, fixtures/s2/transcripts/a_sim_lost.transcript, fixtures/s2/transcripts/pair.transcript, fixtures/s2/transcripts/s1_boot.transcript, fixtures/s2/transcripts/s2_flash.transcript, fixtures/s2/transcripts/s3_cycle.transcript, fixtures/s2/transcripts/stream_faults.transcript, fixtures/s2/transcripts/suite.transcript, fixtures/s3/cli/n6.cases, fixtures/s3/conformance/malformed/pack.toml, fixtures/s3/conformance/malformed/relay.driver.toml, fixtures/s3/conformance/refusals.cases, fixtures/s3/conformance/wrong_sim/pack.toml, fixtures/s3/conformance/wrong_sim/relay.driver.toml, fixtures/s3/control/c_digest.transcript, fixtures/s3/control/c_handshake.transcript, fixtures/s3/control/c_refused.transcript, fixtures/s3/control/c_s1_boot.transcript, fixtures/s3/control/c_stop.transcript, fixtures/s3/control/cancel_capture.transcript, fixtures/s3/control/cancel_safe_sim.script, fixtures/s3/control/held_sim.script, fixtures/s3/control/stop_safe_sim.script, fixtures/s3/control/unknown_padded.request, fixtures/s3/demo/.hbstudio/packs/demo/commands/fan.hbt, fixtures/s3/demo/.hbstudio/packs/demo/types/fan.type.toml, fixtures/s3/demo/runs/demo_fan.run.jsonl, fixtures/s3/demo/store/trust.json, fixtures/s3/demo/transcripts/pack_test.transcript, fixtures/s3/digests/conformance.txt, fixtures/s3/digests/run-import.txt, fixtures/s3/gate/relay_left.script, fixtures/s3/gate/relay_right.script, fixtures/s3/link/restart-initial.transcript, fixtures/s3/link/restart-safe.transcript, fixtures/s3/runs/s3_demo_fan_limit.run.jsonl, fixtures/s3/runs/s3_limit_static.run.jsonl, fixtures/s3/transcripts/multiple-endpoints.lines, templates/ascii_relay/pack.toml, templates/ascii_relay/relay.driver.toml, templates/hex_relay/pack.toml, templates/hex_relay/relay.driver.toml, templates/modbus_relay/pack.toml, templates/modbus_relay/relay.driver.toml, templates/scpi_supply/pack.toml, templates/scpi_supply/supply.driver.toml), hbs_debug (docs/interfaces/hbs_debug.md), hbs_driver_std (fixtures/s3/digests/conformance.txt, fixtures/s3/driver_std/drain.digest, fixtures/s3/driver_std/health.digest, fixtures/s3/driver_std/runtime.lines, fixtures/s3/driver_std/safe-drain.lines, fixtures/s3/driver_std/safe-opc.lines), hbs_engine (fixtures/s3/adapter/safe-order.cases, fixtures/s3/gate/empty.faults.toml, fixtures/s3/gate/exit.faults.toml, fixtures/s3/gate/foreign_setpoint.faults.toml, fixtures/s3/gate/gate.bench.toml, fixtures/s3/gate/gate.dut.toml, fixtures/s3/gate/gate.sim.toml, fixtures/s3/gate/late_reply.faults.toml, fixtures/s3/gate/limit.hbt, fixtures/s3/gate/no_reply.faults.toml, fixtures/s3/gate/orphan_file.script, fixtures/s3/gate/orphan_port.script, fixtures/s3/gate/out_of_limit.faults.toml, fixtures/s3/gate/parallel.hbt, fixtures/s3/gate/power.hbt, fixtures/s3/gate/reject.faults.toml, fixtures/s3/gate/safe_exit.faults.toml, fixtures/s3/gate/safe_failure.script, fixtures/s3/gate/safe_ok.script, fixtures/s3/gate/stalled.script), hbs_engine_client (fixtures/s2/runs/s1_boot.run.jsonl, fixtures/s3/control/c_digest.transcript, fixtures/s3/control/c_engine_lost.script, fixtures/s3/control/c_handshake.transcript, fixtures/s3/control/c_heartbeat.script, fixtures/s3/control/c_outcome_unknown.script, fixtures/s3/control/c_refused.transcript, fixtures/s3/control/c_s1_boot.transcript, fixtures/s3/control/c_stop.transcript, fixtures/s3/control/client_faults.lines, fixtures/s3/control/variants.lines), hbs_files (fixtures/s3/descriptors/complete.driver.toml, fixtures/s3/descriptors/device-channel.diag, fixtures/s3/descriptors/device-channel.driver.toml, fixtures/s3/descriptors/health-map-missing.diag, fixtures/s3/descriptors/health-map-missing.driver.toml, fixtures/s3/descriptors/health-no-healthy.diag, fixtures/s3/descriptors/health-no-healthy.driver.toml, fixtures/s3/descriptors/rtu-target-unit.diag, fixtures/s3/descriptors/rtu-target-unit.driver.toml, fixtures/s3/descriptors/vendor.driver.toml, fixtures/s3/digests/run-import.txt), hbs_link (conformance/common.vectors, conformance/relay@1.vectors, conformance/supply@1.vectors, fixtures/s2/transcripts/a_sim_faults.transcript, fixtures/s2/transcripts/s1_boot.transcript, fixtures/s2/transcripts/stream_faults.transcript, fixtures/s3/conformance/replay-driver.transcript, fixtures/s3/conformance/replay-eof-empty.transcript, fixtures/s3/conformance/replay-twin.transcript, fixtures/s3/conformance/replay.cases, fixtures/s3/gate/safe_failure.script, fixtures/s3/gate/safe_ok.script, fixtures/s3/link/control.transcript, fixtures/s3/link/exit.transcript, fixtures/s3/link/silent.transcript), hbs_machine_store (fixtures/s3/store/conformance.json, fixtures/s3/store/energize-before-recovery.json, fixtures/s3/store/energize.json, fixtures/s3/store/locks.json, fixtures/s3/store/permits.json, fixtures/s3/store/trust.json), hbs_record (fixtures/s2/demo/runs/demo_fan.run.jsonl, fixtures/s2/demo/runs/demo_fan_limit.run.jsonl, fixtures/s2/digests/registry.txt, fixtures/s2/runs/a_fail_current.run.jsonl, fixtures/s2/runs/a_fail_teardown.run.jsonl, fixtures/s2/runs/a_foreign_setpoint.run.jsonl, fixtures/s2/runs/a_limit_static.run.jsonl, fixtures/s2/runs/a_no_verdict.run.jsonl, fixtures/s2/runs/a_nothing.run.jsonl, fixtures/s2/runs/a_pass.run.jsonl, fixtures/s2/runs/a_peer_faults.run.jsonl, fixtures/s2/runs/a_sim_lost.run.jsonl, fixtures/s2/runs/pair.run.jsonl, fixtures/s2/runs/s1_boot.run.jsonl, fixtures/s2/runs/s2_flash.run.jsonl, fixtures/s2/runs/s3_cycle.run.jsonl, fixtures/s2/runs/stream_faults.run.jsonl, fixtures/s2/runs/suite.run.jsonl, fixtures/s3/runs/arming_checks.lines, fixtures/s3/runs/guard-refusals.lines, fixtures/s3/runs/s3_demo_fan_limit.run.jsonl, fixtures/s3/runs/s3_limit_static.run.jsonl, fixtures/s3/runs/variants.lines), hbs_run_store (fixtures/s2/demo/runs/demo_fan.run.jsonl, fixtures/s2/demo/runs/demo_fan_limit.run.jsonl, fixtures/s2/runs/a_fail_current.run.jsonl, fixtures/s2/runs/a_fail_teardown.run.jsonl, fixtures/s2/runs/a_foreign_setpoint.run.jsonl, fixtures/s2/runs/a_limit_static.run.jsonl, fixtures/s2/runs/a_no_verdict.run.jsonl, fixtures/s2/runs/a_nothing.run.jsonl, fixtures/s2/runs/a_pass.run.jsonl, fixtures/s2/runs/a_peer_faults.run.jsonl, fixtures/s2/runs/a_sim_lost.run.jsonl, fixtures/s2/runs/pair.run.jsonl, fixtures/s2/runs/s1_boot.run.jsonl, fixtures/s2/runs/s2_flash.run.jsonl, fixtures/s2/runs/s3_cycle.run.jsonl, fixtures/s2/runs/stream_faults.run.jsonl, fixtures/s2/runs/suite.run.jsonl, fixtures/s3/runs/s3_demo_fan_limit.run.jsonl, fixtures/s3/runs/s3_limit_static.run.jsonl, fixtures/s3/runs/storage-errors.lines), hbs_runs (fixtures/s3/control/c_digest.transcript, fixtures/s3/control/c_engine_lost.script, fixtures/s3/control/c_handshake.transcript, fixtures/s3/control/c_heartbeat.script, fixtures/s3/control/c_outcome_unknown.script, fixtures/s3/control/c_refused.transcript, fixtures/s3/control/c_s1_boot.transcript, fixtures/s3/control/c_stop.transcript), hbs_shell (docs/spec/ux.md), hbs_simhost (fixtures/s2/demo/transcripts/demo_fan.transcript, fixtures/s2/transcripts/a_fail_current.transcript, fixtures/s2/transcripts/a_fail_teardown.transcript, fixtures/s2/transcripts/a_foreign_setpoint.transcript, fixtures/s2/transcripts/a_no_verdict.transcript, fixtures/s2/transcripts/a_pass.transcript, fixtures/s2/transcripts/a_peer_faults.transcript, fixtures/s2/transcripts/a_sim_faults.transcript, fixtures/s2/transcripts/a_sim_lost.transcript, fixtures/s2/transcripts/pair.transcript, fixtures/s2/transcripts/s1_boot.transcript, fixtures/s2/transcripts/s2_flash.transcript, fixtures/s2/transcripts/s3_cycle.transcript, fixtures/s2/transcripts/sim_streams.transcript, fixtures/s2/transcripts/stream_faults.transcript, fixtures/s2/transcripts/suite.transcript), hbs_station (fixtures/s3/control/c_digest.transcript, fixtures/s3/control/c_engine_lost.script, fixtures/s3/control/c_handshake.transcript, fixtures/s3/control/c_heartbeat.script, fixtures/s3/control/c_outcome_unknown.script, fixtures/s3/control/c_refused.transcript, fixtures/s3/control/c_s1_boot.transcript, fixtures/s3/control/c_stop.transcript), hbs_ui (docs/spec/ux.md), hbs_view_diagram (docs/spec/ux.md), hbs_view_explorer (docs/spec/ux.md), hbs_view_problems (docs/interfaces/hbs_view_problems.md, docs/interfaces/hbs_view_source.md, docs/spec/ux.md), hbs_view_results (docs/spec/ux.md), hbs_view_run (docs/spec/ux.md, fixtures/s3/control/c_digest.transcript), hbs_view_settings (docs/interfaces/hbs_view_settings.md, docs/spec/ux.md), hbs_view_source (docs/interfaces/hbs_view_source.md, docs/spec/ux.md), hbs_wire (fixtures/s2/demo/transcripts/demo_fan.transcript, fixtures/s2/digests/registry.txt, fixtures/s2/digests/runs.txt, fixtures/s2/runs/a_fail_current.run.jsonl, fixtures/s2/runs/a_fail_teardown.run.jsonl, fixtures/s2/runs/a_foreign_setpoint.run.jsonl, fixtures/s2/runs/a_limit_static.run.jsonl, fixtures/s2/runs/a_no_verdict.run.jsonl, fixtures/s2/runs/a_nothing.run.jsonl, fixtures/s2/runs/a_pass.run.jsonl, fixtures/s2/runs/a_peer_faults.run.jsonl, fixtures/s2/runs/a_sim_lost.run.jsonl, fixtures/s2/runs/s1_boot.run.jsonl, fixtures/s2/transcripts/a_fail_current.transcript, fixtures/s2/transcripts/a_fail_teardown.transcript, fixtures/s2/transcripts/a_foreign_setpoint.transcript, fixtures/s2/transcripts/a_no_verdict.transcript, fixtures/s2/transcripts/a_pass.transcript, fixtures/s2/transcripts/a_peer_faults.transcript, fixtures/s2/transcripts/a_sim_faults.transcript, fixtures/s2/transcripts/a_sim_lost.transcript, fixtures/s2/transcripts/pair.transcript, fixtures/s2/transcripts/s1_boot.transcript, fixtures/s2/transcripts/s2_flash.transcript, fixtures/s2/transcripts/s3_cycle.transcript, fixtures/s2/transcripts/sim_streams.transcript, fixtures/s2/transcripts/stream_faults.transcript, fixtures/s2/transcripts/suite.transcript, fixtures/s3/control/c_digest.transcript, fixtures/s3/control/c_engine_lost.script, fixtures/s3/control/c_handshake.transcript, fixtures/s3/control/c_heartbeat.script, fixtures/s3/control/c_outcome_unknown.script, fixtures/s3/control/c_refused.transcript, fixtures/s3/control/c_s1_boot.transcript, fixtures/s3/control/c_stop.transcript, fixtures/s3/control/held_sim.script, fixtures/s3/control/variants.lines, fixtures/s3/transcripts/probe-open.lines, fixtures/s3/transcripts/variants.lines), hbs_workspace (docs/spec/ux.md, fixtures/s3/demo/hbstudio.toml, fixtures/s3/demo/store/trust.json, fixtures/s3/digests/run-import.txt), hbstudio (docs/interfaces/hbs_view_source.md, docs/interfaces/hbstudio.md, docs/spec/ux.md)]; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 233 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 3527 file(s) from 132 dep-info file(s); none under legacy/, every .rs file scanned; 692 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## S3-R 묶음 6 핵심 gate

```text
[gate] START scans
[gate] Scans: 2158 files outside legacy/ (2156 text, 2 binary and not read, 0 unreadable); 16 banned terms; 18 wire field names and 127 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 0 time(s)
[gate] Subset marker NotSupportedYet found 17 time(s), 0 outside [hbs_plan, hbs_cli] (refused at stage end)
[gate] Proof pack demo: 558 text file(s) read in [crates/*/src/**, packs/**, fixtures/s2/packs/std/**, templates/**, conformance/**] outside [crates/*/src/fixtures/**]; 30 name(s) in test code allowed, 0 line(s) refused
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_adapter, hbs_bench, hbs_catalog, hbs_cli, hbs_debug, hbs_driver_std, hbs_engine, hbs_engine_client, hbs_files, hbs_link, hbs_machine_store, hbs_plan, hbs_record, hbs_rpc, hbs_run_store, hbs_runs, hbs_sim, hbs_simhost, hbs_station, hbs_testkit, hbs_transport, hbs_view_command, hbs_view_diagram, hbs_view_problems, hbs_view_results, hbs_view_run, hbs_view_settings, hbs_view_source, hbs_view_steps, hbs_wire, hbs_workspace, hbstudio]; crate entries [hbs_adapter, hbs_bench, hbs_catalog, hbs_cli, hbs_debug, hbs_driver_std, hbs_engine, hbs_engine_client, hbs_files, hbs_link, hbs_machine_store, hbs_plan, hbs_record, hbs_rpc, hbs_run_store, hbs_runs, hbs_schema, hbs_script, hbs_shell, hbs_sim, hbs_simhost, hbs_station, hbs_testkit, hbs_text, hbs_transport, hbs_ui, hbs_view_command, hbs_view_diagram, hbs_view_explorer, hbs_view_problems, hbs_view_results, hbs_view_run, hbs_view_settings, hbs_view_source, hbs_view_steps, hbs_wire, hbs_workspace, hbstudio]; readers of changed files [hbs_adapter (fixtures/s3/adapter/invalid-bodies.lines), hbs_bench (fixtures/s3/demo/.hbstudio/packs/demo/fan.driver.toml, fixtures/s3/demo/.hbstudio/packs/demo/pack.toml, fixtures/s3/demo/hbstudio.toml, fixtures/s3/digests/descriptors.txt), hbs_catalog (docs/interfaces/hbs_catalog.md, fixtures/s2/digests/demo.txt, fixtures/s2/digests/registry.txt, fixtures/s2/digests/std.txt, fixtures/s3/catalog/vendor-index.lines, fixtures/s3/digests/demo.txt, packs/std/types/supply.type.toml), hbs_cli (fixtures/s2/demo/runs/demo_fan.run.jsonl, fixtures/s2/demo/transcripts/demo_fan.transcript, fixtures/s2/digests/demo.txt, fixtures/s2/digests/registry.txt, fixtures/s2/digests/runs.txt, fixtures/s2/runs/a_fail_current.run.jsonl, fixtures/s2/runs/a_fail_teardown.run.jsonl, fixtures/s2/runs/a_foreign_setpoint.run.jsonl, fixtures/s2/runs/a_no_verdict.run.jsonl, fixtures/s2/runs/a_nothing.run.jsonl, fixtures/s2/runs/a_pass.run.jsonl, fixtures/s2/runs/a_peer_faults.run.jsonl, fixtures/s2/runs/a_sim_lost.run.jsonl, fixtures/s2/runs/s1_boot.run.jsonl, fixtures/s2/transcripts/a_fail_current.transcript, fixtures/s2/transcripts/a_fail_teardown.transcript, fixtures/s2/transcripts/a_foreign_setpoint.transcript, fixtures/s2/transcripts/a_no_verdict.transcript, fixtures/s2/transcripts/a_pass.transcript, fixtures/s2/transcripts/a_peer_faults.transcript, fixtures/s2/transcripts/a_sim_faults.transcript, fixtures/s2/transcripts/a_sim_lost.transcript, fixtures/s2/transcripts/pair.transcript, fixtures/s2/transcripts/s1_boot.transcript, fixtures/s2/transcripts/s2_flash.transcript, fixtures/s2/transcripts/s3_cycle.transcript, fixtures/s2/transcripts/stream_faults.transcript, fixtures/s2/transcripts/suite.transcript, fixtures/s3/cli/n6.cases, fixtures/s3/conformance/malformed/pack.toml, fixtures/s3/conformance/malformed/relay.driver.toml, fixtures/s3/conformance/refusals.cases, fixtures/s3/conformance/wrong_sim/pack.toml, fixtures/s3/conformance/wrong_sim/relay.driver.toml, fixtures/s3/control/c_digest.transcript, fixtures/s3/control/c_handshake.transcript, fixtures/s3/control/c_refused.transcript, fixtures/s3/control/c_s1_boot.transcript, fixtures/s3/control/c_stop.transcript, fixtures/s3/control/cancel_capture.transcript, fixtures/s3/control/cancel_safe_sim.script, fixtures/s3/control/held_sim.script, fixtures/s3/control/stop_safe_sim.script, fixtures/s3/control/unknown_padded.request, fixtures/s3/demo/.hbstudio/packs/demo/commands/fan.hbt, fixtures/s3/demo/.hbstudio/packs/demo/types/fan.type.toml, fixtures/s3/demo/runs/demo_fan.run.jsonl, fixtures/s3/demo/store/trust.json, fixtures/s3/demo/transcripts/pack_test.transcript, fixtures/s3/digests/conformance.txt, fixtures/s3/digests/run-import.txt, fixtures/s3/gate/relay_left.script, fixtures/s3/gate/relay_right.script, fixtures/s3/link/restart-initial.transcript, fixtures/s3/link/restart-safe.transcript, fixtures/s3/runs/s3_demo_fan_limit.run.jsonl, fixtures/s3/runs/s3_limit_static.run.jsonl, fixtures/s3/transcripts/multiple-endpoints.lines, templates/ascii_relay/pack.toml, templates/ascii_relay/relay.driver.toml, templates/hex_relay/pack.toml, templates/hex_relay/relay.driver.toml, templates/modbus_relay/pack.toml, templates/modbus_relay/relay.driver.toml, templates/scpi_supply/pack.toml, templates/scpi_supply/supply.driver.toml), hbs_debug (docs/interfaces/hbs_debug.md), hbs_driver_std (fixtures/s3/digests/conformance.txt, fixtures/s3/driver_std/drain.digest, fixtures/s3/driver_std/health.digest, fixtures/s3/driver_std/runtime.lines, fixtures/s3/driver_std/safe-drain.lines, fixtures/s3/driver_std/safe-opc.lines), hbs_engine (fixtures/s3/adapter/safe-order.cases, fixtures/s3/gate/empty.faults.toml, fixtures/s3/gate/exit.faults.toml, fixtures/s3/gate/foreign_setpoint.faults.toml, fixtures/s3/gate/gate.bench.toml, fixtures/s3/gate/gate.dut.toml, fixtures/s3/gate/gate.sim.toml, fixtures/s3/gate/late_reply.faults.toml, fixtures/s3/gate/limit.hbt, fixtures/s3/gate/no_reply.faults.toml, fixtures/s3/gate/orphan_file.script, fixtures/s3/gate/orphan_port.script, fixtures/s3/gate/out_of_limit.faults.toml, fixtures/s3/gate/parallel.hbt, fixtures/s3/gate/power.hbt, fixtures/s3/gate/reject.faults.toml, fixtures/s3/gate/safe_exit.faults.toml, fixtures/s3/gate/safe_failure.script, fixtures/s3/gate/safe_ok.script, fixtures/s3/gate/stalled.script), hbs_engine_client (fixtures/s2/runs/s1_boot.run.jsonl, fixtures/s3/control/c_digest.transcript, fixtures/s3/control/c_engine_lost.script, fixtures/s3/control/c_handshake.transcript, fixtures/s3/control/c_heartbeat.script, fixtures/s3/control/c_outcome_unknown.script, fixtures/s3/control/c_refused.transcript, fixtures/s3/control/c_s1_boot.transcript, fixtures/s3/control/c_stop.transcript, fixtures/s3/control/client_faults.lines, fixtures/s3/control/variants.lines), hbs_files (fixtures/s3/descriptors/complete.driver.toml, fixtures/s3/descriptors/device-channel.diag, fixtures/s3/descriptors/device-channel.driver.toml, fixtures/s3/descriptors/health-map-missing.diag, fixtures/s3/descriptors/health-map-missing.driver.toml, fixtures/s3/descriptors/health-no-healthy.diag, fixtures/s3/descriptors/health-no-healthy.driver.toml, fixtures/s3/descriptors/rtu-target-unit.diag, fixtures/s3/descriptors/rtu-target-unit.driver.toml, fixtures/s3/descriptors/vendor.driver.toml, fixtures/s3/digests/run-import.txt), hbs_link (conformance/common.vectors, conformance/relay@1.vectors, conformance/supply@1.vectors, fixtures/s2/transcripts/a_sim_faults.transcript, fixtures/s2/transcripts/s1_boot.transcript, fixtures/s2/transcripts/stream_faults.transcript, fixtures/s3/conformance/replay-driver.transcript, fixtures/s3/conformance/replay-eof-empty.transcript, fixtures/s3/conformance/replay-twin.transcript, fixtures/s3/conformance/replay.cases, fixtures/s3/gate/safe_failure.script, fixtures/s3/gate/safe_ok.script, fixtures/s3/link/control.transcript, fixtures/s3/link/exit.transcript, fixtures/s3/link/silent.transcript), hbs_machine_store (fixtures/s3/store/conformance.json, fixtures/s3/store/energize-before-recovery.json, fixtures/s3/store/energize.json, fixtures/s3/store/locks.json, fixtures/s3/store/permits.json, fixtures/s3/store/trust.json), hbs_record (fixtures/s2/demo/runs/demo_fan.run.jsonl, fixtures/s2/demo/runs/demo_fan_limit.run.jsonl, fixtures/s2/digests/registry.txt, fixtures/s2/runs/a_fail_current.run.jsonl, fixtures/s2/runs/a_fail_teardown.run.jsonl, fixtures/s2/runs/a_foreign_setpoint.run.jsonl, fixtures/s2/runs/a_limit_static.run.jsonl, fixtures/s2/runs/a_no_verdict.run.jsonl, fixtures/s2/runs/a_nothing.run.jsonl, fixtures/s2/runs/a_pass.run.jsonl, fixtures/s2/runs/a_peer_faults.run.jsonl, fixtures/s2/runs/a_sim_lost.run.jsonl, fixtures/s2/runs/pair.run.jsonl, fixtures/s2/runs/s1_boot.run.jsonl, fixtures/s2/runs/s2_flash.run.jsonl, fixtures/s2/runs/s3_cycle.run.jsonl, fixtures/s2/runs/stream_faults.run.jsonl, fixtures/s2/runs/suite.run.jsonl, fixtures/s3/runs/arming_checks.lines, fixtures/s3/runs/guard-refusals.lines, fixtures/s3/runs/s3_demo_fan_limit.run.jsonl, fixtures/s3/runs/s3_limit_static.run.jsonl, fixtures/s3/runs/variants.lines), hbs_run_store (fixtures/s2/demo/runs/demo_fan.run.jsonl, fixtures/s2/demo/runs/demo_fan_limit.run.jsonl, fixtures/s2/runs/a_fail_current.run.jsonl, fixtures/s2/runs/a_fail_teardown.run.jsonl, fixtures/s2/runs/a_foreign_setpoint.run.jsonl, fixtures/s2/runs/a_limit_static.run.jsonl, fixtures/s2/runs/a_no_verdict.run.jsonl, fixtures/s2/runs/a_nothing.run.jsonl, fixtures/s2/runs/a_pass.run.jsonl, fixtures/s2/runs/a_peer_faults.run.jsonl, fixtures/s2/runs/a_sim_lost.run.jsonl, fixtures/s2/runs/pair.run.jsonl, fixtures/s2/runs/s1_boot.run.jsonl, fixtures/s2/runs/s2_flash.run.jsonl, fixtures/s2/runs/s3_cycle.run.jsonl, fixtures/s2/runs/stream_faults.run.jsonl, fixtures/s2/runs/suite.run.jsonl, fixtures/s3/runs/s3_demo_fan_limit.run.jsonl, fixtures/s3/runs/s3_limit_static.run.jsonl, fixtures/s3/runs/storage-errors.lines), hbs_runs (fixtures/s3/control/c_digest.transcript, fixtures/s3/control/c_engine_lost.script, fixtures/s3/control/c_handshake.transcript, fixtures/s3/control/c_heartbeat.script, fixtures/s3/control/c_outcome_unknown.script, fixtures/s3/control/c_refused.transcript, fixtures/s3/control/c_s1_boot.transcript, fixtures/s3/control/c_stop.transcript), hbs_shell (docs/spec/ux.md), hbs_simhost (fixtures/s2/demo/transcripts/demo_fan.transcript, fixtures/s2/transcripts/a_fail_current.transcript, fixtures/s2/transcripts/a_fail_teardown.transcript, fixtures/s2/transcripts/a_foreign_setpoint.transcript, fixtures/s2/transcripts/a_no_verdict.transcript, fixtures/s2/transcripts/a_pass.transcript, fixtures/s2/transcripts/a_peer_faults.transcript, fixtures/s2/transcripts/a_sim_faults.transcript, fixtures/s2/transcripts/a_sim_lost.transcript, fixtures/s2/transcripts/pair.transcript, fixtures/s2/transcripts/s1_boot.transcript, fixtures/s2/transcripts/s2_flash.transcript, fixtures/s2/transcripts/s3_cycle.transcript, fixtures/s2/transcripts/sim_streams.transcript, fixtures/s2/transcripts/stream_faults.transcript, fixtures/s2/transcripts/suite.transcript), hbs_station (fixtures/s3/control/c_digest.transcript, fixtures/s3/control/c_engine_lost.script, fixtures/s3/control/c_handshake.transcript, fixtures/s3/control/c_heartbeat.script, fixtures/s3/control/c_outcome_unknown.script, fixtures/s3/control/c_refused.transcript, fixtures/s3/control/c_s1_boot.transcript, fixtures/s3/control/c_stop.transcript), hbs_ui (docs/spec/ux.md), hbs_view_diagram (docs/spec/ux.md), hbs_view_explorer (docs/spec/ux.md), hbs_view_problems (docs/interfaces/hbs_view_problems.md, docs/interfaces/hbs_view_source.md, docs/spec/ux.md), hbs_view_results (docs/spec/ux.md), hbs_view_run (docs/spec/ux.md, fixtures/s3/control/c_digest.transcript), hbs_view_settings (docs/interfaces/hbs_view_settings.md, docs/spec/ux.md), hbs_view_source (docs/interfaces/hbs_view_source.md, docs/spec/ux.md), hbs_wire (fixtures/s2/demo/transcripts/demo_fan.transcript, fixtures/s2/digests/registry.txt, fixtures/s2/digests/runs.txt, fixtures/s2/runs/a_fail_current.run.jsonl, fixtures/s2/runs/a_fail_teardown.run.jsonl, fixtures/s2/runs/a_foreign_setpoint.run.jsonl, fixtures/s2/runs/a_limit_static.run.jsonl, fixtures/s2/runs/a_no_verdict.run.jsonl, fixtures/s2/runs/a_nothing.run.jsonl, fixtures/s2/runs/a_pass.run.jsonl, fixtures/s2/runs/a_peer_faults.run.jsonl, fixtures/s2/runs/a_sim_lost.run.jsonl, fixtures/s2/runs/s1_boot.run.jsonl, fixtures/s2/transcripts/a_fail_current.transcript, fixtures/s2/transcripts/a_fail_teardown.transcript, fixtures/s2/transcripts/a_foreign_setpoint.transcript, fixtures/s2/transcripts/a_no_verdict.transcript, fixtures/s2/transcripts/a_pass.transcript, fixtures/s2/transcripts/a_peer_faults.transcript, fixtures/s2/transcripts/a_sim_faults.transcript, fixtures/s2/transcripts/a_sim_lost.transcript, fixtures/s2/transcripts/pair.transcript, fixtures/s2/transcripts/s1_boot.transcript, fixtures/s2/transcripts/s2_flash.transcript, fixtures/s2/transcripts/s3_cycle.transcript, fixtures/s2/transcripts/sim_streams.transcript, fixtures/s2/transcripts/stream_faults.transcript, fixtures/s2/transcripts/suite.transcript, fixtures/s3/control/c_digest.transcript, fixtures/s3/control/c_engine_lost.script, fixtures/s3/control/c_handshake.transcript, fixtures/s3/control/c_heartbeat.script, fixtures/s3/control/c_outcome_unknown.script, fixtures/s3/control/c_refused.transcript, fixtures/s3/control/c_s1_boot.transcript, fixtures/s3/control/c_stop.transcript, fixtures/s3/control/held_sim.script, fixtures/s3/control/variants.lines, fixtures/s3/transcripts/probe-open.lines, fixtures/s3/transcripts/variants.lines), hbs_workspace (docs/spec/ux.md, fixtures/s3/demo/hbstudio.toml, fixtures/s3/demo/store/trust.json, fixtures/s3/digests/run-import.txt), hbstudio (docs/interfaces/hbs_view_source.md, docs/interfaces/hbstudio.md, docs/spec/ux.md)]; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 233 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 3529 file(s) from 132 dep-info file(s); none under legacy/, every .rs file scanned; 692 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## S3-R 묶음 7 핵심 gate

```text
[gate] START scans
[gate] Scans: 2166 files outside legacy/ (2164 text, 2 binary and not read, 0 unreadable); 16 banned terms; 18 wire field names and 127 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 0 time(s)
[gate] Subset marker NotSupportedYet found 17 time(s), 0 outside [hbs_plan, hbs_cli] (refused at stage end)
[gate] Proof pack demo: 561 text file(s) read in [crates/*/src/**, packs/**, fixtures/s2/packs/std/**, templates/**, conformance/**] outside [crates/*/src/fixtures/**]; 30 name(s) in test code allowed, 0 line(s) refused
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_adapter, hbs_bench, hbs_catalog, hbs_cli, hbs_debug, hbs_driver_std, hbs_engine, hbs_engine_client, hbs_files, hbs_link, hbs_machine_store, hbs_plan, hbs_record, hbs_rpc, hbs_run_store, hbs_runs, hbs_sim, hbs_simhost, hbs_station, hbs_testkit, hbs_transport, hbs_ui, hbs_view_command, hbs_view_diagram, hbs_view_problems, hbs_view_results, hbs_view_run, hbs_view_settings, hbs_view_source, hbs_view_steps, hbs_wire, hbs_workspace, hbstudio]; crate entries [hbs_adapter, hbs_bench, hbs_catalog, hbs_cli, hbs_debug, hbs_driver_std, hbs_engine, hbs_engine_client, hbs_files, hbs_link, hbs_machine_store, hbs_plan, hbs_record, hbs_rpc, hbs_run_store, hbs_runs, hbs_schema, hbs_script, hbs_shell, hbs_sim, hbs_simhost, hbs_station, hbs_testkit, hbs_text, hbs_transport, hbs_ui, hbs_view_command, hbs_view_diagram, hbs_view_explorer, hbs_view_problems, hbs_view_results, hbs_view_run, hbs_view_settings, hbs_view_source, hbs_view_steps, hbs_wire, hbs_workspace, hbstudio]; readers of changed files [hbs_adapter (fixtures/s3/adapter/invalid-bodies.lines), hbs_bench (fixtures/s3/demo/.hbstudio/packs/demo/fan.driver.toml, fixtures/s3/demo/.hbstudio/packs/demo/pack.toml, fixtures/s3/demo/hbstudio.toml, fixtures/s3/digests/descriptors.txt), hbs_catalog (docs/interfaces/hbs_catalog.md, fixtures/s2/digests/demo.txt, fixtures/s2/digests/registry.txt, fixtures/s2/digests/std.txt, fixtures/s3/catalog/vendor-index.lines, fixtures/s3/digests/demo.txt, packs/std/types/supply.type.toml), hbs_cli (fixtures/s2/demo/runs/demo_fan.run.jsonl, fixtures/s2/demo/transcripts/demo_fan.transcript, fixtures/s2/digests/demo.txt, fixtures/s2/digests/registry.txt, fixtures/s2/digests/runs.txt, fixtures/s2/runs/a_fail_current.run.jsonl, fixtures/s2/runs/a_fail_teardown.run.jsonl, fixtures/s2/runs/a_foreign_setpoint.run.jsonl, fixtures/s2/runs/a_no_verdict.run.jsonl, fixtures/s2/runs/a_nothing.run.jsonl, fixtures/s2/runs/a_pass.run.jsonl, fixtures/s2/runs/a_peer_faults.run.jsonl, fixtures/s2/runs/a_sim_lost.run.jsonl, fixtures/s2/runs/s1_boot.run.jsonl, fixtures/s2/transcripts/a_fail_current.transcript, fixtures/s2/transcripts/a_fail_teardown.transcript, fixtures/s2/transcripts/a_foreign_setpoint.transcript, fixtures/s2/transcripts/a_no_verdict.transcript, fixtures/s2/transcripts/a_pass.transcript, fixtures/s2/transcripts/a_peer_faults.transcript, fixtures/s2/transcripts/a_sim_faults.transcript, fixtures/s2/transcripts/a_sim_lost.transcript, fixtures/s2/transcripts/pair.transcript, fixtures/s2/transcripts/s1_boot.transcript, fixtures/s2/transcripts/s2_flash.transcript, fixtures/s2/transcripts/s3_cycle.transcript, fixtures/s2/transcripts/stream_faults.transcript, fixtures/s2/transcripts/suite.transcript, fixtures/s3/cli/n6.cases, fixtures/s3/conformance/malformed/pack.toml, fixtures/s3/conformance/malformed/relay.driver.toml, fixtures/s3/conformance/refusals.cases, fixtures/s3/conformance/wrong_sim/pack.toml, fixtures/s3/conformance/wrong_sim/relay.driver.toml, fixtures/s3/control/c_digest.transcript, fixtures/s3/control/c_handshake.transcript, fixtures/s3/control/c_refused.transcript, fixtures/s3/control/c_s1_boot.transcript, fixtures/s3/control/c_stop.transcript, fixtures/s3/control/cancel_capture.transcript, fixtures/s3/control/cancel_safe_sim.script, fixtures/s3/control/held_sim.script, fixtures/s3/control/stop_safe_sim.script, fixtures/s3/control/unknown_padded.request, fixtures/s3/demo/.hbstudio/packs/demo/commands/fan.hbt, fixtures/s3/demo/.hbstudio/packs/demo/types/fan.type.toml, fixtures/s3/demo/runs/demo_fan.run.jsonl, fixtures/s3/demo/store/trust.json, fixtures/s3/demo/transcripts/pack_test.transcript, fixtures/s3/digests/conformance.txt, fixtures/s3/digests/run-import.txt, fixtures/s3/gate/relay_left.script, fixtures/s3/gate/relay_right.script, fixtures/s3/link/restart-initial.transcript, fixtures/s3/link/restart-safe.transcript, fixtures/s3/runs/s3_demo_fan_limit.run.jsonl, fixtures/s3/runs/s3_limit_static.run.jsonl, fixtures/s3/transcripts/multiple-endpoints.lines, templates/ascii_relay/pack.toml, templates/ascii_relay/relay.driver.toml, templates/hex_relay/pack.toml, templates/hex_relay/relay.driver.toml, templates/modbus_relay/pack.toml, templates/modbus_relay/relay.driver.toml, templates/scpi_supply/pack.toml, templates/scpi_supply/supply.driver.toml), hbs_debug (docs/interfaces/hbs_debug.md), hbs_driver_std (fixtures/s3/digests/conformance.txt, fixtures/s3/driver_std/drain.digest, fixtures/s3/driver_std/health.digest, fixtures/s3/driver_std/runtime.lines, fixtures/s3/driver_std/safe-drain.lines, fixtures/s3/driver_std/safe-opc.lines), hbs_engine (fixtures/s3/adapter/safe-order.cases, fixtures/s3/gate/empty.faults.toml, fixtures/s3/gate/exit.faults.toml, fixtures/s3/gate/foreign_setpoint.faults.toml, fixtures/s3/gate/gate.bench.toml, fixtures/s3/gate/gate.dut.toml, fixtures/s3/gate/gate.sim.toml, fixtures/s3/gate/late_reply.faults.toml, fixtures/s3/gate/limit.hbt, fixtures/s3/gate/no_reply.faults.toml, fixtures/s3/gate/orphan_file.script, fixtures/s3/gate/orphan_port.script, fixtures/s3/gate/out_of_limit.faults.toml, fixtures/s3/gate/parallel.hbt, fixtures/s3/gate/power.hbt, fixtures/s3/gate/reject.faults.toml, fixtures/s3/gate/safe_exit.faults.toml, fixtures/s3/gate/safe_failure.script, fixtures/s3/gate/safe_ok.script, fixtures/s3/gate/stalled.script), hbs_engine_client (fixtures/s2/runs/s1_boot.run.jsonl, fixtures/s3/control/c_digest.transcript, fixtures/s3/control/c_engine_lost.script, fixtures/s3/control/c_handshake.transcript, fixtures/s3/control/c_heartbeat.script, fixtures/s3/control/c_outcome_unknown.script, fixtures/s3/control/c_refused.transcript, fixtures/s3/control/c_s1_boot.transcript, fixtures/s3/control/c_stop.transcript, fixtures/s3/control/client_faults.lines, fixtures/s3/control/variants.lines), hbs_files (fixtures/s3/descriptors/complete.driver.toml, fixtures/s3/descriptors/device-channel.diag, fixtures/s3/descriptors/device-channel.driver.toml, fixtures/s3/descriptors/health-map-missing.diag, fixtures/s3/descriptors/health-map-missing.driver.toml, fixtures/s3/descriptors/health-no-healthy.diag, fixtures/s3/descriptors/health-no-healthy.driver.toml, fixtures/s3/descriptors/rtu-target-unit.diag, fixtures/s3/descriptors/rtu-target-unit.driver.toml, fixtures/s3/descriptors/vendor.driver.toml, fixtures/s3/digests/run-import.txt), hbs_link (conformance/common.vectors, conformance/relay@1.vectors, conformance/supply@1.vectors, fixtures/s2/transcripts/a_sim_faults.transcript, fixtures/s2/transcripts/s1_boot.transcript, fixtures/s2/transcripts/stream_faults.transcript, fixtures/s3/conformance/replay-driver.transcript, fixtures/s3/conformance/replay-eof-empty.transcript, fixtures/s3/conformance/replay-twin.transcript, fixtures/s3/conformance/replay.cases, fixtures/s3/gate/safe_failure.script, fixtures/s3/gate/safe_ok.script, fixtures/s3/link/control.transcript, fixtures/s3/link/exit.transcript, fixtures/s3/link/silent.transcript), hbs_machine_store (fixtures/s3/store/conformance.json, fixtures/s3/store/energize-before-recovery.json, fixtures/s3/store/energize.json, fixtures/s3/store/locks.json, fixtures/s3/store/permits.json, fixtures/s3/store/trust.json), hbs_record (fixtures/s2/demo/runs/demo_fan.run.jsonl, fixtures/s2/demo/runs/demo_fan_limit.run.jsonl, fixtures/s2/digests/registry.txt, fixtures/s2/runs/a_fail_current.run.jsonl, fixtures/s2/runs/a_fail_teardown.run.jsonl, fixtures/s2/runs/a_foreign_setpoint.run.jsonl, fixtures/s2/runs/a_limit_static.run.jsonl, fixtures/s2/runs/a_no_verdict.run.jsonl, fixtures/s2/runs/a_nothing.run.jsonl, fixtures/s2/runs/a_pass.run.jsonl, fixtures/s2/runs/a_peer_faults.run.jsonl, fixtures/s2/runs/a_sim_lost.run.jsonl, fixtures/s2/runs/pair.run.jsonl, fixtures/s2/runs/s1_boot.run.jsonl, fixtures/s2/runs/s2_flash.run.jsonl, fixtures/s2/runs/s3_cycle.run.jsonl, fixtures/s2/runs/stream_faults.run.jsonl, fixtures/s2/runs/suite.run.jsonl, fixtures/s3/runs/arming_checks.lines, fixtures/s3/runs/guard-refusals.lines, fixtures/s3/runs/s3_demo_fan_limit.run.jsonl, fixtures/s3/runs/s3_limit_static.run.jsonl, fixtures/s3/runs/variants.lines), hbs_run_store (fixtures/s2/demo/runs/demo_fan.run.jsonl, fixtures/s2/demo/runs/demo_fan_limit.run.jsonl, fixtures/s2/runs/a_fail_current.run.jsonl, fixtures/s2/runs/a_fail_teardown.run.jsonl, fixtures/s2/runs/a_foreign_setpoint.run.jsonl, fixtures/s2/runs/a_limit_static.run.jsonl, fixtures/s2/runs/a_no_verdict.run.jsonl, fixtures/s2/runs/a_nothing.run.jsonl, fixtures/s2/runs/a_pass.run.jsonl, fixtures/s2/runs/a_peer_faults.run.jsonl, fixtures/s2/runs/a_sim_lost.run.jsonl, fixtures/s2/runs/pair.run.jsonl, fixtures/s2/runs/s1_boot.run.jsonl, fixtures/s2/runs/s2_flash.run.jsonl, fixtures/s2/runs/s3_cycle.run.jsonl, fixtures/s2/runs/stream_faults.run.jsonl, fixtures/s2/runs/suite.run.jsonl, fixtures/s3/runs/s3_demo_fan_limit.run.jsonl, fixtures/s3/runs/s3_limit_static.run.jsonl, fixtures/s3/runs/storage-errors.lines), hbs_runs (fixtures/s3/control/c_digest.transcript, fixtures/s3/control/c_engine_lost.script, fixtures/s3/control/c_handshake.transcript, fixtures/s3/control/c_heartbeat.script, fixtures/s3/control/c_outcome_unknown.script, fixtures/s3/control/c_refused.transcript, fixtures/s3/control/c_s1_boot.transcript, fixtures/s3/control/c_stop.transcript, fixtures/s3/runs/variants.lines), hbs_shell (docs/spec/ux.md), hbs_simhost (fixtures/s2/demo/transcripts/demo_fan.transcript, fixtures/s2/transcripts/a_fail_current.transcript, fixtures/s2/transcripts/a_fail_teardown.transcript, fixtures/s2/transcripts/a_foreign_setpoint.transcript, fixtures/s2/transcripts/a_no_verdict.transcript, fixtures/s2/transcripts/a_pass.transcript, fixtures/s2/transcripts/a_peer_faults.transcript, fixtures/s2/transcripts/a_sim_faults.transcript, fixtures/s2/transcripts/a_sim_lost.transcript, fixtures/s2/transcripts/pair.transcript, fixtures/s2/transcripts/s1_boot.transcript, fixtures/s2/transcripts/s2_flash.transcript, fixtures/s2/transcripts/s3_cycle.transcript, fixtures/s2/transcripts/sim_streams.transcript, fixtures/s2/transcripts/stream_faults.transcript, fixtures/s2/transcripts/suite.transcript), hbs_station (fixtures/s3/control/c_digest.transcript, fixtures/s3/control/c_engine_lost.script, fixtures/s3/control/c_handshake.transcript, fixtures/s3/control/c_heartbeat.script, fixtures/s3/control/c_outcome_unknown.script, fixtures/s3/control/c_refused.transcript, fixtures/s3/control/c_s1_boot.transcript, fixtures/s3/control/c_stop.transcript), hbs_ui (docs/spec/ux.md), hbs_view_diagram (docs/spec/ux.md), hbs_view_explorer (docs/spec/ux.md), hbs_view_problems (docs/interfaces/hbs_view_problems.md, docs/interfaces/hbs_view_source.md, docs/spec/ux.md), hbs_view_results (docs/spec/ux.md), hbs_view_run (docs/spec/ux.md, fixtures/s3/control/c_digest.transcript), hbs_view_settings (docs/interfaces/hbs_view_settings.md, docs/spec/ux.md), hbs_view_source (docs/interfaces/hbs_view_source.md, docs/spec/ux.md), hbs_wire (fixtures/s2/demo/transcripts/demo_fan.transcript, fixtures/s2/digests/registry.txt, fixtures/s2/digests/runs.txt, fixtures/s2/runs/a_fail_current.run.jsonl, fixtures/s2/runs/a_fail_teardown.run.jsonl, fixtures/s2/runs/a_foreign_setpoint.run.jsonl, fixtures/s2/runs/a_limit_static.run.jsonl, fixtures/s2/runs/a_no_verdict.run.jsonl, fixtures/s2/runs/a_nothing.run.jsonl, fixtures/s2/runs/a_pass.run.jsonl, fixtures/s2/runs/a_peer_faults.run.jsonl, fixtures/s2/runs/a_sim_lost.run.jsonl, fixtures/s2/runs/s1_boot.run.jsonl, fixtures/s2/transcripts/a_fail_current.transcript, fixtures/s2/transcripts/a_fail_teardown.transcript, fixtures/s2/transcripts/a_foreign_setpoint.transcript, fixtures/s2/transcripts/a_no_verdict.transcript, fixtures/s2/transcripts/a_pass.transcript, fixtures/s2/transcripts/a_peer_faults.transcript, fixtures/s2/transcripts/a_sim_faults.transcript, fixtures/s2/transcripts/a_sim_lost.transcript, fixtures/s2/transcripts/pair.transcript, fixtures/s2/transcripts/s1_boot.transcript, fixtures/s2/transcripts/s2_flash.transcript, fixtures/s2/transcripts/s3_cycle.transcript, fixtures/s2/transcripts/sim_streams.transcript, fixtures/s2/transcripts/stream_faults.transcript, fixtures/s2/transcripts/suite.transcript, fixtures/s3/control/c_digest.transcript, fixtures/s3/control/c_engine_lost.script, fixtures/s3/control/c_handshake.transcript, fixtures/s3/control/c_heartbeat.script, fixtures/s3/control/c_outcome_unknown.script, fixtures/s3/control/c_refused.transcript, fixtures/s3/control/c_s1_boot.transcript, fixtures/s3/control/c_stop.transcript, fixtures/s3/control/held_sim.script, fixtures/s3/control/variants.lines, fixtures/s3/transcripts/probe-open.lines, fixtures/s3/transcripts/variants.lines), hbs_workspace (docs/interfaces/hbs_ui.md, docs/spec/ux.md, fixtures/s3/demo/hbstudio.toml, fixtures/s3/demo/store/trust.json, fixtures/s3/digests/run-import.txt), hbstudio (docs/interfaces/hbs_view_source.md, docs/interfaces/hbstudio.md, docs/spec/ux.md)]; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 236 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 3541 file(s) from 132 dep-info file(s); none under legacy/, every .rs file scanned; 693 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## S3-R 묶음 8 핵심 gate

```text
[gate] START scans
[gate] Scans: 2166 files outside legacy/ (2164 text, 2 binary and not read, 0 unreadable); 16 banned terms; 18 wire field names and 127 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 0 time(s)
[gate] Subset marker NotSupportedYet found 17 time(s), 0 outside [hbs_plan, hbs_cli] (refused at stage end)
[gate] Proof pack demo: 561 text file(s) read in [crates/*/src/**, packs/**, fixtures/s2/packs/std/**, templates/**, conformance/**] outside [crates/*/src/fixtures/**]; 30 name(s) in test code allowed, 0 line(s) refused
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_adapter, hbs_bench, hbs_catalog, hbs_cli, hbs_debug, hbs_driver_std, hbs_engine, hbs_engine_client, hbs_files, hbs_link, hbs_machine_store, hbs_plan, hbs_record, hbs_rpc, hbs_run_store, hbs_runs, hbs_sim, hbs_simhost, hbs_station, hbs_testkit, hbs_transport, hbs_ui, hbs_view_command, hbs_view_diagram, hbs_view_problems, hbs_view_results, hbs_view_run, hbs_view_settings, hbs_view_source, hbs_view_steps, hbs_wire, hbs_workspace, hbstudio]; crate entries [hbs_adapter, hbs_bench, hbs_catalog, hbs_cli, hbs_debug, hbs_driver_std, hbs_engine, hbs_engine_client, hbs_files, hbs_link, hbs_machine_store, hbs_plan, hbs_record, hbs_rpc, hbs_run_store, hbs_runs, hbs_schema, hbs_script, hbs_shell, hbs_sim, hbs_simhost, hbs_station, hbs_testkit, hbs_text, hbs_transport, hbs_ui, hbs_view_command, hbs_view_diagram, hbs_view_explorer, hbs_view_problems, hbs_view_results, hbs_view_run, hbs_view_settings, hbs_view_source, hbs_view_steps, hbs_wire, hbs_workspace, hbstudio]; readers of changed files [hbs_adapter (fixtures/s3/adapter/invalid-bodies.lines), hbs_bench (fixtures/s3/demo/.hbstudio/packs/demo/fan.driver.toml, fixtures/s3/demo/.hbstudio/packs/demo/pack.toml, fixtures/s3/demo/hbstudio.toml, fixtures/s3/digests/descriptors.txt), hbs_catalog (docs/interfaces/hbs_catalog.md, fixtures/s2/digests/demo.txt, fixtures/s2/digests/registry.txt, fixtures/s2/digests/std.txt, fixtures/s3/catalog/vendor-index.lines, fixtures/s3/digests/demo.txt, packs/std/types/supply.type.toml), hbs_cli (fixtures/s2/demo/runs/demo_fan.run.jsonl, fixtures/s2/demo/transcripts/demo_fan.transcript, fixtures/s2/digests/demo.txt, fixtures/s2/digests/registry.txt, fixtures/s2/digests/runs.txt, fixtures/s2/runs/a_fail_current.run.jsonl, fixtures/s2/runs/a_fail_teardown.run.jsonl, fixtures/s2/runs/a_foreign_setpoint.run.jsonl, fixtures/s2/runs/a_no_verdict.run.jsonl, fixtures/s2/runs/a_nothing.run.jsonl, fixtures/s2/runs/a_pass.run.jsonl, fixtures/s2/runs/a_peer_faults.run.jsonl, fixtures/s2/runs/a_sim_lost.run.jsonl, fixtures/s2/runs/s1_boot.run.jsonl, fixtures/s2/transcripts/a_fail_current.transcript, fixtures/s2/transcripts/a_fail_teardown.transcript, fixtures/s2/transcripts/a_foreign_setpoint.transcript, fixtures/s2/transcripts/a_no_verdict.transcript, fixtures/s2/transcripts/a_pass.transcript, fixtures/s2/transcripts/a_peer_faults.transcript, fixtures/s2/transcripts/a_sim_faults.transcript, fixtures/s2/transcripts/a_sim_lost.transcript, fixtures/s2/transcripts/pair.transcript, fixtures/s2/transcripts/s1_boot.transcript, fixtures/s2/transcripts/s2_flash.transcript, fixtures/s2/transcripts/s3_cycle.transcript, fixtures/s2/transcripts/stream_faults.transcript, fixtures/s2/transcripts/suite.transcript, fixtures/s3/cli/n6.cases, fixtures/s3/conformance/malformed/pack.toml, fixtures/s3/conformance/malformed/relay.driver.toml, fixtures/s3/conformance/refusals.cases, fixtures/s3/conformance/wrong_sim/pack.toml, fixtures/s3/conformance/wrong_sim/relay.driver.toml, fixtures/s3/control/c_digest.transcript, fixtures/s3/control/c_handshake.transcript, fixtures/s3/control/c_refused.transcript, fixtures/s3/control/c_s1_boot.transcript, fixtures/s3/control/c_stop.transcript, fixtures/s3/control/cancel_capture.transcript, fixtures/s3/control/cancel_safe_sim.script, fixtures/s3/control/held_sim.script, fixtures/s3/control/stop_safe_sim.script, fixtures/s3/control/unknown_padded.request, fixtures/s3/demo/.hbstudio/packs/demo/commands/fan.hbt, fixtures/s3/demo/.hbstudio/packs/demo/types/fan.type.toml, fixtures/s3/demo/runs/demo_fan.run.jsonl, fixtures/s3/demo/store/trust.json, fixtures/s3/demo/transcripts/pack_test.transcript, fixtures/s3/digests/conformance.txt, fixtures/s3/digests/run-import.txt, fixtures/s3/gate/relay_left.script, fixtures/s3/gate/relay_right.script, fixtures/s3/link/restart-initial.transcript, fixtures/s3/link/restart-safe.transcript, fixtures/s3/runs/s3_demo_fan_limit.run.jsonl, fixtures/s3/runs/s3_limit_static.run.jsonl, fixtures/s3/transcripts/multiple-endpoints.lines, templates/ascii_relay/pack.toml, templates/ascii_relay/relay.driver.toml, templates/hex_relay/pack.toml, templates/hex_relay/relay.driver.toml, templates/modbus_relay/pack.toml, templates/modbus_relay/relay.driver.toml, templates/scpi_supply/pack.toml, templates/scpi_supply/supply.driver.toml), hbs_debug (docs/interfaces/hbs_debug.md), hbs_driver_std (fixtures/s3/digests/conformance.txt, fixtures/s3/driver_std/drain.digest, fixtures/s3/driver_std/health.digest, fixtures/s3/driver_std/runtime.lines, fixtures/s3/driver_std/safe-drain.lines, fixtures/s3/driver_std/safe-opc.lines), hbs_engine (fixtures/s3/adapter/safe-order.cases, fixtures/s3/gate/empty.faults.toml, fixtures/s3/gate/exit.faults.toml, fixtures/s3/gate/foreign_setpoint.faults.toml, fixtures/s3/gate/gate.bench.toml, fixtures/s3/gate/gate.dut.toml, fixtures/s3/gate/gate.sim.toml, fixtures/s3/gate/late_reply.faults.toml, fixtures/s3/gate/limit.hbt, fixtures/s3/gate/no_reply.faults.toml, fixtures/s3/gate/orphan_file.script, fixtures/s3/gate/orphan_port.script, fixtures/s3/gate/out_of_limit.faults.toml, fixtures/s3/gate/parallel.hbt, fixtures/s3/gate/power.hbt, fixtures/s3/gate/reject.faults.toml, fixtures/s3/gate/safe_exit.faults.toml, fixtures/s3/gate/safe_failure.script, fixtures/s3/gate/safe_ok.script, fixtures/s3/gate/stalled.script), hbs_engine_client (fixtures/s2/runs/s1_boot.run.jsonl, fixtures/s3/control/c_digest.transcript, fixtures/s3/control/c_engine_lost.script, fixtures/s3/control/c_handshake.transcript, fixtures/s3/control/c_heartbeat.script, fixtures/s3/control/c_outcome_unknown.script, fixtures/s3/control/c_refused.transcript, fixtures/s3/control/c_s1_boot.transcript, fixtures/s3/control/c_stop.transcript, fixtures/s3/control/client_faults.lines, fixtures/s3/control/variants.lines), hbs_files (fixtures/s3/descriptors/complete.driver.toml, fixtures/s3/descriptors/device-channel.diag, fixtures/s3/descriptors/device-channel.driver.toml, fixtures/s3/descriptors/health-map-missing.diag, fixtures/s3/descriptors/health-map-missing.driver.toml, fixtures/s3/descriptors/health-no-healthy.diag, fixtures/s3/descriptors/health-no-healthy.driver.toml, fixtures/s3/descriptors/rtu-target-unit.diag, fixtures/s3/descriptors/rtu-target-unit.driver.toml, fixtures/s3/descriptors/vendor.driver.toml, fixtures/s3/digests/run-import.txt), hbs_link (conformance/common.vectors, conformance/relay@1.vectors, conformance/supply@1.vectors, fixtures/s2/transcripts/a_sim_faults.transcript, fixtures/s2/transcripts/s1_boot.transcript, fixtures/s2/transcripts/stream_faults.transcript, fixtures/s3/conformance/replay-driver.transcript, fixtures/s3/conformance/replay-eof-empty.transcript, fixtures/s3/conformance/replay-twin.transcript, fixtures/s3/conformance/replay.cases, fixtures/s3/gate/safe_failure.script, fixtures/s3/gate/safe_ok.script, fixtures/s3/link/control.transcript, fixtures/s3/link/exit.transcript, fixtures/s3/link/silent.transcript), hbs_machine_store (fixtures/s3/store/conformance.json, fixtures/s3/store/energize-before-recovery.json, fixtures/s3/store/energize.json, fixtures/s3/store/locks.json, fixtures/s3/store/permits.json, fixtures/s3/store/trust.json), hbs_record (fixtures/s2/demo/runs/demo_fan.run.jsonl, fixtures/s2/demo/runs/demo_fan_limit.run.jsonl, fixtures/s2/digests/registry.txt, fixtures/s2/runs/a_fail_current.run.jsonl, fixtures/s2/runs/a_fail_teardown.run.jsonl, fixtures/s2/runs/a_foreign_setpoint.run.jsonl, fixtures/s2/runs/a_limit_static.run.jsonl, fixtures/s2/runs/a_no_verdict.run.jsonl, fixtures/s2/runs/a_nothing.run.jsonl, fixtures/s2/runs/a_pass.run.jsonl, fixtures/s2/runs/a_peer_faults.run.jsonl, fixtures/s2/runs/a_sim_lost.run.jsonl, fixtures/s2/runs/pair.run.jsonl, fixtures/s2/runs/s1_boot.run.jsonl, fixtures/s2/runs/s2_flash.run.jsonl, fixtures/s2/runs/s3_cycle.run.jsonl, fixtures/s2/runs/stream_faults.run.jsonl, fixtures/s2/runs/suite.run.jsonl, fixtures/s3/runs/arming_checks.lines, fixtures/s3/runs/guard-refusals.lines, fixtures/s3/runs/s3_demo_fan_limit.run.jsonl, fixtures/s3/runs/s3_limit_static.run.jsonl, fixtures/s3/runs/variants.lines), hbs_run_store (fixtures/s2/demo/runs/demo_fan.run.jsonl, fixtures/s2/demo/runs/demo_fan_limit.run.jsonl, fixtures/s2/runs/a_fail_current.run.jsonl, fixtures/s2/runs/a_fail_teardown.run.jsonl, fixtures/s2/runs/a_foreign_setpoint.run.jsonl, fixtures/s2/runs/a_limit_static.run.jsonl, fixtures/s2/runs/a_no_verdict.run.jsonl, fixtures/s2/runs/a_nothing.run.jsonl, fixtures/s2/runs/a_pass.run.jsonl, fixtures/s2/runs/a_peer_faults.run.jsonl, fixtures/s2/runs/a_sim_lost.run.jsonl, fixtures/s2/runs/pair.run.jsonl, fixtures/s2/runs/s1_boot.run.jsonl, fixtures/s2/runs/s2_flash.run.jsonl, fixtures/s2/runs/s3_cycle.run.jsonl, fixtures/s2/runs/stream_faults.run.jsonl, fixtures/s2/runs/suite.run.jsonl, fixtures/s3/runs/s3_demo_fan_limit.run.jsonl, fixtures/s3/runs/s3_limit_static.run.jsonl, fixtures/s3/runs/storage-errors.lines), hbs_runs (fixtures/s3/control/c_digest.transcript, fixtures/s3/control/c_engine_lost.script, fixtures/s3/control/c_handshake.transcript, fixtures/s3/control/c_heartbeat.script, fixtures/s3/control/c_outcome_unknown.script, fixtures/s3/control/c_refused.transcript, fixtures/s3/control/c_s1_boot.transcript, fixtures/s3/control/c_stop.transcript, fixtures/s3/runs/variants.lines), hbs_shell (docs/spec/ux.md), hbs_simhost (fixtures/s2/demo/transcripts/demo_fan.transcript, fixtures/s2/transcripts/a_fail_current.transcript, fixtures/s2/transcripts/a_fail_teardown.transcript, fixtures/s2/transcripts/a_foreign_setpoint.transcript, fixtures/s2/transcripts/a_no_verdict.transcript, fixtures/s2/transcripts/a_pass.transcript, fixtures/s2/transcripts/a_peer_faults.transcript, fixtures/s2/transcripts/a_sim_faults.transcript, fixtures/s2/transcripts/a_sim_lost.transcript, fixtures/s2/transcripts/pair.transcript, fixtures/s2/transcripts/s1_boot.transcript, fixtures/s2/transcripts/s2_flash.transcript, fixtures/s2/transcripts/s3_cycle.transcript, fixtures/s2/transcripts/sim_streams.transcript, fixtures/s2/transcripts/stream_faults.transcript, fixtures/s2/transcripts/suite.transcript), hbs_station (fixtures/s3/control/c_digest.transcript, fixtures/s3/control/c_engine_lost.script, fixtures/s3/control/c_handshake.transcript, fixtures/s3/control/c_heartbeat.script, fixtures/s3/control/c_outcome_unknown.script, fixtures/s3/control/c_refused.transcript, fixtures/s3/control/c_s1_boot.transcript, fixtures/s3/control/c_stop.transcript), hbs_ui (docs/spec/ux.md), hbs_view_diagram (docs/spec/ux.md), hbs_view_explorer (docs/spec/ux.md), hbs_view_problems (docs/interfaces/hbs_view_problems.md, docs/interfaces/hbs_view_source.md, docs/spec/ux.md), hbs_view_results (docs/spec/ux.md), hbs_view_run (docs/spec/ux.md, fixtures/s3/control/c_digest.transcript), hbs_view_settings (docs/interfaces/hbs_view_settings.md, docs/spec/ux.md), hbs_view_source (docs/interfaces/hbs_view_source.md, docs/spec/ux.md), hbs_wire (fixtures/s2/demo/transcripts/demo_fan.transcript, fixtures/s2/digests/registry.txt, fixtures/s2/digests/runs.txt, fixtures/s2/runs/a_fail_current.run.jsonl, fixtures/s2/runs/a_fail_teardown.run.jsonl, fixtures/s2/runs/a_foreign_setpoint.run.jsonl, fixtures/s2/runs/a_limit_static.run.jsonl, fixtures/s2/runs/a_no_verdict.run.jsonl, fixtures/s2/runs/a_nothing.run.jsonl, fixtures/s2/runs/a_pass.run.jsonl, fixtures/s2/runs/a_peer_faults.run.jsonl, fixtures/s2/runs/a_sim_lost.run.jsonl, fixtures/s2/runs/s1_boot.run.jsonl, fixtures/s2/transcripts/a_fail_current.transcript, fixtures/s2/transcripts/a_fail_teardown.transcript, fixtures/s2/transcripts/a_foreign_setpoint.transcript, fixtures/s2/transcripts/a_no_verdict.transcript, fixtures/s2/transcripts/a_pass.transcript, fixtures/s2/transcripts/a_peer_faults.transcript, fixtures/s2/transcripts/a_sim_faults.transcript, fixtures/s2/transcripts/a_sim_lost.transcript, fixtures/s2/transcripts/pair.transcript, fixtures/s2/transcripts/s1_boot.transcript, fixtures/s2/transcripts/s2_flash.transcript, fixtures/s2/transcripts/s3_cycle.transcript, fixtures/s2/transcripts/sim_streams.transcript, fixtures/s2/transcripts/stream_faults.transcript, fixtures/s2/transcripts/suite.transcript, fixtures/s3/control/c_digest.transcript, fixtures/s3/control/c_engine_lost.script, fixtures/s3/control/c_handshake.transcript, fixtures/s3/control/c_heartbeat.script, fixtures/s3/control/c_outcome_unknown.script, fixtures/s3/control/c_refused.transcript, fixtures/s3/control/c_s1_boot.transcript, fixtures/s3/control/c_stop.transcript, fixtures/s3/control/held_sim.script, fixtures/s3/control/variants.lines, fixtures/s3/transcripts/probe-open.lines, fixtures/s3/transcripts/variants.lines), hbs_workspace (docs/interfaces/hbs_ui.md, docs/spec/ux.md, fixtures/s3/demo/hbstudio.toml, fixtures/s3/demo/store/trust.json, fixtures/s3/digests/run-import.txt), hbstudio (docs/interfaces/hbs_view_source.md, docs/interfaces/hbstudio.md, docs/spec/ux.md)]; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 236 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 3541 file(s) from 132 dep-info file(s); none under legacy/, every .rs file scanned; 693 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## 둘째 수정 회차 핵심 gate

```text
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

REPORT S3-X 7c7c507cbfd8790bf40c9202184f1bf24b792710 gate=PASS
