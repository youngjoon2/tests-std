# 안전 관문: 3단계 계약 목록

계약 32a 행 h(S3-C1b)다. [설계 16장 3.6절](../design/16-stages-3-to-7.md)의 항목과 확인 방법을 그대로 옮기고 N 계획 5.3·7.4·9절, 판정 24~28절의 담당/한계를 붙였다. 표는 안전 관문을 통과한 시험과 검토 결과를 항목별로 싣는다. 확인 방법은 설계의 원문이며 그 결과는 표의 자동 시험 범위와 이름 붙은 한계에 적용된다. S3-ON이 관문 뒤 제품 벤치 길을 연결했다.

## 1. 항목별 근거와 확인 자리

| # | 항목 | ACC | 계약의 자리 | 닫는 꾸러미 | 확인 방법(설계 원문) | 확인 결과 | 시험 이름/검토 기록 |
|---|---|---|---|---|---|---|---|
| G1 | 모든 동작 위치에 결함을 넣는다(무응답, 늦은 응답, 종료, 거부, 한계 위반, 제어 쪽 EOF). 판정은 통과가 되지 않는다. 시뮬레이션 채널은 모두 안전으로 끝나거나 미확인으로 이름이 불린다 | ACC-3.1 | [hbs_engine.md](hbs_engine.md) 17.3·17.12·17.13 C1; [hbs_sim.md](hbs_sim.md) 28·29 | S3-N2, S3-F1, S3-GATE | [위치와 결함 교차표](#g1-확인-방법의-위치와-결함-교차표). ACC-3.1, 판정 38: 준비는 오류, 본문 제어 EOF는 중단이다. 정리는 판정을 보존하고 위치·종류와 남은 정리·끝 안전을 확인한다. 제어 EOF는 위치와 관계없이 종료 2다. 미확인 끝 상태는 시뮬레이션이면 2, 벤치·연습이면 4다. 끝 안전은 확인 읽기로 판정한다(판정 64 K1~K4) | 자동 확인(위치별 순수 입력과 실제 결함 시뮬레이터) | `every_generated_call_position_crosses_reply_faults_loss_and_control_eof`, `cleanup_continues_after_a_failed_or_interrupted_first_action`, `real_engine_fault_simulator_never_passes_and_names_every_opened_channel`(모듈: 결함마다 한 사례, 일곱), `eof_during_an_energized_exchange_safes_and_records_the_end_and_tail`(수신 대본·기록 판정) |
| G2 | 한계 밖 호출이 쌍둥이에 닿지 않는다. 남의 설정값으로 보낸 `on`이 닿지 않는다 | ACC-3.2 | [hbs_engine.md](hbs_engine.md) 17.7; [hbs_bench.md](hbs_bench.md) 21·31.4 | S3-N2, S3-GATE | ACC-3.2 | 자동 확인(사전 거부·실행 중 거부·결함 시뮬레이터 수신 일지) | `real_simulator_confirms_safety_and_guards_refuse_static_and_foreign_values`, `foreign_setpoint_refuses_the_on_and_never_calls_it` |
| G3 | 제어 통로를 닫으면 기한 안에 쌍둥이가 안전해진다. 심장박동이 끊겨도 같다 | ACC-3.3 | [hbs_engine.md](hbs_engine.md) 17.3·17.12; [hbs_wire.md](hbs_wire.md) 25 | S3-N2, S3-N4e, S3-GATE | ACC-3.3 | 자동 확인(실제 제어 파이프·주입한 시계) | `eof_during_an_energized_exchange_safes_and_records_the_end_and_tail`, `a_missing_heartbeat_safes_with_its_own_recorded_reason`, `a_lost_heartbeat_drives_the_bench_ladder_and_settles_the_other_device`, `injected_deadlines_kick_and_expire_without_implicit_keep` |
| G4 | 엔진 프로세스를 죽이면 살아 있는 어댑터가 저장된 안전 계획을 실행하고 끝난다. 호출이 막힌 중과 flash 중의 EOF를 포함한다 | ACC-3.4 | [hbs_rpc.md](hbs_rpc.md) 계약 31; [hbs_sim.md](hbs_sim.md) 29·30; 계약 34r EOF | S3-N1, S3-F1, S3-N5b, S3-GATE | ACC-3.4 | 자동 확인(부모 단독 종료·저장 계획·막힌 호출·flash 유예) | `ending_only_the_engine_owner_keeps_the_adapter_alive_for_saved_plan_and_flash_grace`, `ending_the_real_engine_keeps_its_simulator_alive_to_finish_the_saved_plan`, `ending_the_product_bench_owner_leaves_its_adapter_to_safe_over_loopback` |
| G5 | 멈춘 어댑터는 혼자 죽고 안전을 위해 한 번 재시작된다. 안전 순서 도중의 결함도 넣는다 | ACC-3.5 | [hbs_engine.md](hbs_engine.md) 17.9; 계약 32b 사다리 | S3-N2, S3-N4l, S3-GATE | ACC-3.5 | 자동 확인(두 상대·엔진·디스크 일지와 안전 전용 재시작) | `a_stalled_peer_keeps_its_intent_while_the_other_confirms_and_settles`, `a_refused_product_plan_send_waits_for_one_observed_endpoint_loss`, `a_stalled_safety_endpoint_does_not_block_other_results_or_kill_their_processes`, `cancellation_restart_and_second_attempt_have_one_bounded_path`, `one_safe_only_restart_reopens_the_same_device_and_uses_its_new_remote_id`. 사다리의 기한 뒤에 온 종료·재시작의 결과(꾸러미 ENG-LATE, `hbs_engine.md` 17.9.1절): `a_late_failed_restart_is_recorded_after_the_unknown_end_and_the_run_ends_with_it`, `a_late_opened_adapter_gets_nothing_and_is_ended_unused`, `a_late_restart_failure_is_recorded_shown_and_the_bench_stays_open`, `finish_waits_for_a_restart_in_flight_and_ends_the_adapter_it_opened`. 수정 회차 1: `a_connection_whose_adapter_the_ladder_ended_gets_nothing_more`, `finish_ends_every_live_adapter_before_it_waits_for_a_restart` |
| G6 | 무장 때 보호가 일부만 들어간 경우. 알림 홍수. 장벽 이전의 밀린 사건이 기대를 만족시키지 못한다. 워터마크 없는 부재는 통과가 되지 않는다 | ACC-3.6 | [hbs_engine.md](hbs_engine.md) 17.5·17.11; [hbs_rpc.md](hbs_rpc.md) B8; [hbs_wire.md](hbs_wire.md) 20 | S3-N2, S3-N1, S3-GATE | ACC-3.6 | 자동 확인(보호 되읽기·홍수·시간 경계) | `rejected_protection_readback_is_tightened_and_confirmed_before_refusal`, `launched_reserve_keeps_normal_events_after_lossy_and_stderr_floods`, `an_item_numbered_before_the_barrier_is_no_evidence`, `absence_without_watermark` |
| G7 | 고아 어댑터가 포트를 쥔 상태에서 복구한다. 트리 전체 종료 뒤 통전 기록부가 채널을 이름으로 알린다. 두 번째 엔진은 잠금에 막힌다 | ACC-3.7, ACC-3.17 | [hbs_machine_store.md](hbs_machine_store.md) 7·8·10; [hbs_testkit.md](hbs_testkit.md) 12.4·12.5 | S3-N3, S3-N1, S3-F1, S3-N6, S3-GATE | ACC-3.7 | 자동 확인(스크래치 저장과 점유 프로세스, 2절의 낮춘 확인) | `real_orphan_keeps_file_and_lock_until_full_first_seen_deadline_and_preserves_intents`, `a_stalled_peer_keeps_its_intent_while_the_other_confirms_and_settles` |
| I1 | 안전 동작이 아닌 동작이 켠 것(`debugger.power_on`)을 범위 끝과 실행 끝에 내리는 규칙 | ACC-3.18 | [hbs_catalog.md](hbs_catalog.md) 26; [hbs_engine.md](hbs_engine.md) 17.7·17.9 | S3-CS, S3-N2 | ACC-3.18. 자동 시험 | 자동 확인(선언한 해제와 범위 끝) | `declared_release_is_stored_before_on_and_kept_until_a_successful_release`, `a_failed_new_release_plan_never_releases_the_energize_call` |
| I2 | B8: 원격 측정이 안전 연결의 받는 큐를 넘치게 하지 못한다. `hbs_rpc`의 손실 허용 여유와 stderr 규칙까지 | ACC-3.19 | [hbs_rpc.md](hbs_rpc.md) B8; 계약 32b reserve | S3-N1, S3-N4l | ACC-3.19. 자동 시험 | 자동 확인(손실 없는 큐 여유와 stderr) | `launched_reserve_keeps_normal_events_after_lossy_and_stderr_floods`, `served_reserve_keeps_normal_events_after_lossy_and_malformed_floods` |
| I3 | inv의 safety-1: 안전 동사가 `de_energize`(또는 선언된 안전 쪽 부류)이고 인수를 받지 않음을 한 계약이 적고 시험한다 | ACC-3.20 | [hbs_catalog.md](hbs_catalog.md) 26.1; [hbs_engine.md](hbs_engine.md) 3·17.7 | S3-CS, S3-N2 | ACC-3.20. 자동 시험 | 자동 확인(선언 검사와 실행 거부) | `each_case_of_the_safe_verb_rule_decodes_with_one_finding_per_fault`, `the_engine_refuses_each_case_of_the_safe_verb_rule_the_decoder_refuses` |
| I4 | std 팩 검증이 있어야 제품 자리 팩이 허용 없이 쓰인다. 그 전에는 "미검증"을 프로세스 시작과 무장에 허용하지 않는다 | ACC-3.21 | [hbs_files.md](hbs_files.md) 제품 팩 확인; [hbs_engine.md](hbs_engine.md) 17.2·17.4; 계약 32b 띄우기 전 거부 | S3-CS, S3-N2, S3-N4l, S3-GATE | ACC-3.21. 자동 시험 | 자동 확인(제품 신원·띄우기 전 거부·무장 거부) | `only_the_id_the_version_and_the_digest_of_an_entry_are_product`, `admission_is_refused_before_an_executable_or_directory_is_touched`, `identity_pack_and_permit_failures_cannot_start_protection_calls` |
| I5 | 계약 29의 가드 규칙을 벤치 대상에 맞춰 다시 검토한다 | ACC-3.22 | [hbs_engine.md](hbs_engine.md) 17.7 | S3-C1b 검토, S3-N2 | ACC-3.22. 계약 검토와 시험 | 자동 확인(17.7절 표의 자동 검사, 독립 대조는 리드) | `instrument_minimum_refuses_but_dut_minimum_is_only_noted`, `address_writes_require_a_known_whole_span_inside_one_region`, `an_unarmed_session_refuses_setpoint_and_energize_before_precondition_reads` |
| I6 | E3와 B16 (a)는 계약 32가 시계를 잇기 전까지 시뮬레이션 실행에만 | ACC-3.23 | [hbs_engine.md](hbs_engine.md) 17.11; 계약 34r 공통 단조 카운터 | S3-N2, S3-N5b | ACC-3.23. 계약 32 | 자동 확인(시계 출처와 관측 구간) | `only_a_verified_common_counter_can_narrow_event_evidence` |
| I7 | 스트림 받기가 바뀌지 않고 `hbs_link`로 옮겨졌는지(OD-71) | ACC-3.24 | [hbs_engine.md](hbs_engine.md) 16; 계약 32b 스트림 받기 | S3-N4l | ACC-3.24. 자동 시험 | 자동 확인(링크 수신과 기존 대화록·원문 기록) | `stream_faults_with_the_replay_peer`, `a_message_level_unknown_member_leaves_a_known_clock_s_watermark_raw_and_uncounted` |
| I8 | 알 수 없는 형식의 이미지를 원시 이진으로 읽는 규칙을 굽기의 영역 검사 앞에서 다시 본다 | ACC-3.25 | [hbs_plan.md](hbs_plan.md) 이미지 판독; [hbs_engine.md](hbs_engine.md) 17.7 | S3-CS, S3-N2 | ACC-3.25. 계약과 시험 | 자동 확인(형식과 굽기 전체 영역) | `bytes_of_no_declared_format_that_are_neither_elf_nor_hex_are_refused`, `an_image_across_a_region_or_unreadable_is_refused` |
| I9 | 쓰기 너비의 영역 검사와 너비를 선언하는 계약 | ACC-3.26 | [hbs_catalog.md](hbs_catalog.md) 26.3; [hbs_engine.md](hbs_engine.md) 17.7 | S3-CS, S3-N2 | ACC-3.26. 계약과 시험 | 자동 확인(너비 선언과 주소 구간) | `span_is_a_width_of_an_address_parameter_of_a_destructive_verb`, `address_writes_require_a_known_whole_span_inside_one_region` |
| I10 | 정격 하한의 출처(`min_from`)와 그 아래 값의 거부 | ACC-3.27 | [hbs_bench.md](hbs_bench.md) 31.4; [hbs_engine.md](hbs_engine.md) 17.7 | S3-CB, S3-N2 | ACC-3.27. 계약과 시험 | 자동 확인(정격과 DUT 하한) | `min_from_names_the_side_of_the_minimum_and_the_rating_floor_stays_seen`, `instrument_minimum_refuses_but_dut_minimum_is_only_noted` |
| I11 | `supply@1` `clear_trip`의 사전 조건(`requires_fresh`). std 팩 개정과 함께 | ACC-3.28 | [hbs_catalog.md](hbs_catalog.md) 26; [hbs_engine.md](hbs_engine.md) 17.7 | S3-CS, S3-N2 | ACC-3.28. 계약 변경과 시험 | 자동 확인(무효화 뒤 다시 읽기) | `on_and_clear_trip_reread_after_same_time_device_invalidations` |
| I12 | 안전 계획에 항목이 없는 역할(OD-64)의 중단 길과 끝 안전화의 말 맞추기 | ACC-3.29 | [hbs_engine.md](hbs_engine.md) 16.12·17.9; 계약 32b 비상 길 | S3-N2, S3-N4l | ACC-3.29. 계약과 시험 | 자동 확인(보낼 항목 없음·열린 채널 이름 보존) | `a_position_that_sends_nothing_has_no_safing`, `absent_empty_and_closed_devices_are_distinct_and_do_not_create_safety_commands` |
| I13 | credit 거절이 "연결이 끝남"과 "차선이 참"을 가른다. B8과 함께. testkit 수단도 | ACC-3.30 | [hbs_rpc.md](hbs_rpc.md) 보내는 쪽 거절; [hbs_engine.md](hbs_engine.md) 17.9; [hbs_testkit.md](hbs_testkit.md) 12.3 | S3-N1, S3-F1, S3-N4l, S3-GATE | ACC-3.30. 계약과 시험 | 자동 확인(송신 차선 포화·연결 종료) | `credit_on_a_stalled_live_pipe_is_queue_full_and_not_closed`, `a_credit_on_closed_input_preserves_the_actual_stdout_end_reason`, `a_credit_refused_on_the_abort_path_sends_nothing_more` |
| Q1 | FB-4: 경로가 죽으면(드라이버 실패, 어댑터 종료, 엔진 없음) "쓸 수 없음(이유)"이다. 대체 드라이버, 고르지 않은 시뮬레이션, 캐시된 답이 없다. 가까운 항목은 G1, G5(추론) | - | [hbs_engine.md](hbs_engine.md) 17.14; 계약 32b; 품질 FB-4 | 단계 전체 검토, S3-GATE | 검토, 관문 | 자동 확인(실패 사실과 기존 길의 종료, 단계 전체 검토는 리드) | `unknown_adapter_termination_never_restarts_and_closes_channels_as_unknown`, `bad_descriptors_and_wrong_twins_report_the_actual_failure_and_code_adapters_never_start` |
| Q2 | FB-6과 HB-2: 요청은 한 번만 보낸다. 응답을 잃은 호출은 "알 수 없음"이고 엔진이 읽어서 확인한다. 가까운 항목은 G1의 무응답(추론) | - | [hbs_engine.md](hbs_engine.md) 17.9; [hbs_testkit.md](hbs_testkit.md) 6.3; 품질 FB-6·HB-2 | S3-GATE | gate(시험: 상대의 수신 기록), 관문 | 자동 확인(상대 수신 횟수·확인 읽기) | `a_silent_endpoint_does_not_block_control_and_every_frame_is_sent_once`, `a_stalled_peer_keeps_its_intent_while_the_other_confirms_and_settles` |
| Q3 | HB-11: 테스트, 그룹, 코드 명령 콜백, 수동 조작, 디버그 모두 가드를 지난다. 가드만 `CheckedCall`을 만들고 장비 링크는 그것만 받는다(3.2절 "가드 완성") | - | [hbs_engine.md](hbs_engine.md) 17.2; 계약 32b; 품질 HB-11 | 주도 세션 계층 검사, S3-GATE | gate(계층: DR-4), 관문 | 자동 확인(CheckedCall 생성과 링크 소비, 전체 호출부 검토는 리드) | `invalidation_during_journal_wait_cannot_release_the_checked_call`, `a_stalled_peer_keeps_its_intent_while_the_other_confirms_and_settles`. 콜백·수동 조작·재개된 디버그 호출은 7절의 제품 시험에서 검사한다 |
| Q4 | HB-13: 전원을 넣는 동작은 무장이 필요하다. 제품이 정의하지 않은 동작은 `energize` 이상으로 친다 | - | [hbs_engine.md](hbs_engine.md) 17.4·17.5; 품질 HB-13 | S3-N2, S3-GATE | 관문, gate(시험) | 자동 확인(무장과 효과에 따른 거부) | `an_unarmed_session_refuses_setpoint_and_energize_before_precondition_reads`, `unattended_permit_watchdog_exception_depends_on_the_actual_selected_effects` |
| Q5 | HB-17: 안전 도달은 엔진이 그 타입의 상태 읽기로 직접 확인한다. 확인하지 못한 채널은 "지령됨(확인 불가)"이나 "알 수 없음"이다. 가까운 항목은 G1(추론) | - | [hbs_engine.md](hbs_engine.md) 17.9; 품질 HB-17 | S3-N2, S3-GATE | 관문 | 자동 확인(상태 읽기와 채널별 끝 상태) | `a_confirmed_end_waits_for_the_journal_settlement_and_failure_keeps_the_intention`, `a_stalled_peer_keeps_its_intent_while_the_other_confirms_and_settles` |
| Q6 | HB-21: unguarded 허용 목록, 보드 신원 확인 뒤의 `destructive`, 디버거 쓰기와 굽기의 영역, 읽지 못하는 이미지 형식의 거부. 가까운 항목은 I8, I9와 S2-RF-N의 safety-1·safety-2(추론) | - | [hbs_engine.md](hbs_engine.md) 16.34·17.7; 품질 HB-21 | S3-CS, S3-N2, S3-GATE | gate(시험), 관문 | 자동 확인(허용 목록·보드 신원·쓰기 범위·이미지) | `allow_unguarded_lets_the_named_call_through`, `a_mismatched_identity_stops_the_run`, `address_writes_require_a_known_whole_span_inside_one_region`, `an_image_across_a_region_or_unreadable_is_refused` |
| Q7 | HB-24: 기록을 쓸 수 없으면 벤치 실행은 멈추고 안전 순서로 간다. 통전 기록부에는 전원을 넣기 전에 의도를 적는다. 가까운 항목은 G7(추론) | - | [hbs_engine.md](hbs_engine.md) 17.10; [hbs_machine_store.md](hbs_machine_store.md) 8; 품질 HB-24 | S3-N2, S3-N3, S3-N4e, S3-GATE | 관문, gate(시험) | 자동 확인(쓰기 전 의도와 기록 실패 뒤 안전화) | `failed_intention_starts_safety_and_record_failure_suppresses_only_recording`, `image_completion_alone_clears_image_intent_and_failed_intent_blocks_load`, `a_stalled_peer_keeps_its_intent_while_the_other_confirms_and_settles` |
| R1 | 결함 장치와 쌍둥이의 결함 모드는 엔진 구현자와 다른 에이전트가 계약 글만 보고 쓴다 | - | [ADR 0034](../adr/0034-fault-devices-in-the-same-session.md), 판정 25; 아래 2절 | 소유자 판정 25, S3-X/F1, 별도 결함 장치 검토 | 꾸러미 나눔 | 같은 세션 구현, 별도 대조 필요 | 3단계 ADR 0034·판정 25, 4단계 [ADR 0035 결정 4](../adr/0035-stages-4-to-7-in-one-codex-session.md). 같은 세션이 결함 상대를 구현하고 주도 세션이 단계 전체 검토에서 계약과 대조한다. |
| R2 | 관문의 항목은 모두 결함 장치와 쌍둥이로 본다. 켜는 커밋 전에 켜는 스위치나 우회로가 없다 | - | [hbs_engine.md](hbs_engine.md) 17.1·17.14; ADR 0032 C·T | 주도 세션, 단계 전체 검토 | 주도 세션과 검토(gate 검사 없음) | 구조 대조, 주도 세션 검토 필요 | S3-GATE 시점에 제품 벤치 생성자와 명령줄 경로는 닫혀 있다. 2절 OD-86과 S3-ON 커밋을 함께 검토한다. |
| R3 | 켜진 뒤에도 실장비가 쓰이기 전에 소유자 확인 지점 둘(읽기 전용 탐침, 첫 무장 전의 동작 탐침)이 먼저다 | - | ADR 0030 결정 5; 아래 5절 | 소유자 | 소유자 | 소유자 확인 필요 | 5절의 읽기 전용 탐침과 첫 무장 전 동작 탐침. 실장비 미검증. |
| R4 | 관문의 시험은 별도 검토가 붙는다. 관문 뒤에 묶음 C를 동결한다 | - | ADR 0026; 아래 2절 | 주도 세션, S3-GATE 별도 검토 | 검토 | 리드 검토와 동결 기록 필요 | 판정 24·25. 독립 안전·프로토콜 검토와 묶음 C 동결은 리드가 기록한다. |

### G1 확인 방법의 위치와 결함 교차표

각 시험은 결함을 넣은 위치에서 생기는 기록, 다음 동작, 채널의 끝 상태를 확인한다. 준비·본문·정리의 호출은 시뮬레이션과 무장한 연습 세션에서 같은 계획을 걷는다. 실제 늦은 응답은 결함 프로세스에서 다음 요청 뒤에 도착하는 응답 번호로 확인한다.

| 위치 | 거부 | 무응답·기한 | 늦은 응답 | 연결 종료 | 한계 위반 | 제어 EOF | 기록 실패 |
|---|---|---|---|---|---|---|---|
| 준비·본문·정리의 쓰기(반복, step, 그룹, for each) | `every_generated_call_position_crosses_reply_faults_loss_and_control_eof` | `every_generated_call_position_crosses_reply_faults_loss_and_control_eof` | `preparation_cleanup_and_final_safety_keep_late_replies_with_their_request` | `every_generated_call_position_crosses_reply_faults_loss_and_control_eof` | 해당 없음(측정이나 상태 값을 읽지 않음) | `every_generated_call_position_crosses_reply_faults_loss_and_control_eof` | `control_and_record_failures_at_every_generated_exchange_finish_safety` |
| 준비·본문·정리의 읽기(within, wait until, watch, 확인 읽기) | `every_generated_call_position_crosses_reply_faults_loss_and_control_eof` | `every_generated_call_position_crosses_reply_faults_loss_and_control_eof` | `preparation_cleanup_and_final_safety_keep_late_replies_with_their_request` | `every_generated_call_position_crosses_reply_faults_loss_and_control_eof` | `every_generated_call_position_crosses_reply_faults_loss_and_control_eof` | `every_generated_call_position_crosses_reply_faults_loss_and_control_eof` | `control_and_record_failures_at_every_generated_exchange_finish_safety` |
| 첫 안전 계획 저장 | `initial_safe_plan_faults_preserve_the_exchange_and_never_arm_an_unstored_device` | `initial_safe_plan_faults_preserve_the_exchange_and_never_arm_an_unstored_device` | `a_late_initial_store_cannot_acknowledge_the_other_pending_device` | `initial_safe_plan_faults_preserve_the_exchange_and_never_arm_an_unstored_device` | 해당 없음(측정이나 상태 값을 읽지 않음) | `initial_safe_plan_faults_preserve_the_exchange_and_never_arm_an_unstored_device` | `a_record_write_failure_on_the_first_stored_plan_finishes_safety_without_arming` |
| 끝 안전 지령 | `safe_request_faults_preserve_the_body_and_only_readback_can_confirm` | `safe_request_faults_preserve_the_body_and_only_readback_can_confirm` | `preparation_cleanup_and_final_safety_keep_late_replies_with_their_request` | `safe_request_faults_preserve_the_body_and_only_readback_can_confirm` | 해당 없음(측정이나 상태 값을 읽지 않음) | `safe_request_faults_preserve_the_body_and_only_readback_can_confirm` | `control_and_record_failures_at_every_generated_exchange_finish_safety` |
| 잡기 시작(구독 요청) | `capture_start_stop_and_attach_cross_only_their_real_failure_boundaries` | `capture_start_stop_and_attach_cross_only_their_real_failure_boundaries` | `capture_start_stop_and_attach_cross_only_their_real_failure_boundaries` | `capture_start_stop_and_attach_cross_only_their_real_failure_boundaries` | 해당 없음(측정이나 상태 값을 읽지 않음) | `capture_start_stop_and_attach_cross_only_their_real_failure_boundaries` | `capture_start_stop_and_attach_cross_only_their_real_failure_boundaries` |
| 잡기 stop·attach | 해당 없음(기록 줄만 씀) | 해당 없음(기록 줄만 씀) | 해당 없음(기록 줄만 씀) | 해당 없음(기록 줄만 씀) | 해당 없음(측정이나 상태 값을 읽지 않음) | `capture_start_stop_and_attach_cross_only_their_real_failure_boundaries` | `capture_start_stop_and_attach_cross_only_their_real_failure_boundaries` |
| 사다리 cancel 알림 | `cancel_reopen_and_restoring_the_plan_fail_on_the_affected_connection_only` | 해당 없음(응답 없는 알림) | 해당 없음(응답 없는 알림) | `cancel_reopen_and_restoring_the_plan_fail_on_the_affected_connection_only` | 해당 없음(측정이나 상태 값을 읽지 않음) | 해당 없음(중단 뒤 보내는 알림) | 해당 없음(장비 통신 중에는 실행 기록 쓰기 없음) |
| 안전 전용 재열기·계획 재저장 | `cancel_reopen_and_restoring_the_plan_fail_on_the_affected_connection_only` | `cancel_reopen_and_restoring_the_plan_fail_on_the_affected_connection_only` | `late_reopen_and_restored_plan_replies_cannot_complete_the_other_lane` | `cancel_reopen_and_restoring_the_plan_fail_on_the_affected_connection_only` | 해당 없음(측정이나 상태 값을 읽지 않음) | `cancel_reopen_and_restoring_the_plan_fail_on_the_affected_connection_only` | 해당 없음(장비 통신 중에는 실행 기록 쓰기 없음) |

FX-ENG1(FR 판정 96)이 더한 위치와 결함은 `hbs_engine`의 `tests/stage_three/fx_eng1.rs`가 시뮬레이션과 연습 세션에서 본다: 정리 중 일시 정지한 채 제어 EOF(`a_control_loss_while_paused_in_a_teardown_finishes_the_cleanup_and_the_safing`), 정리의 사전 조건 읽기 중 제어 EOF(`a_control_loss_during_a_teardown_precondition_read_refuses_the_action_and_goes_on`), 일시 정지 중의 `wait until`(`a_paused_wait_until_does_not_read_while_the_watch_does`), 끝 안전화의 약한 확인 읽기·실패한 확인 읽기·재시작 회차의 안전 요청 실패(`a_confirm_read_on_a_weak_origin_ends_commanded_without_the_ladder`, `a_failed_confirm_read_climbs_the_ladder_once_and_stays_failed`, `a_failed_safe_request_on_the_restarted_round_does_not_block_the_next_device`), 확인 읽기가 읽지 않는 해제(`a_release_the_confirm_read_does_not_read_ends_commanded`). 장비 사이에 낀 `safe_order`(D-9)는 `safe_order_rejects_a_device_split_by_a_role_of_another_device`와 손 기준 `safe-order.cases` 판 2다. 사람의 정지를 기록에 남기는 것(D-1)은 `hbs_wire` 계약 변경을 기다린다.

## 2. 확인 수단과 검토의 경계

행 h는 목록과 입력만 만든다. 위의 미확인을 통과로 바꾸지 않는다. 아래의 시험은 담당 꾸러미가 구현하고 S3-GATE가 이름을 적는다. HB-12·HB-15는 G2, HB-16은 G3·G4와 3절의 종료 경로가 덮는다. Q 묶음의 가까운 관문 대응은 설계가 표시한 추론이다.

| 항목 | 실제 프로세스가 확인할 몫 | 순수 핵·라이브러리·연습 세션이 확인할 몫 |
|---|---|---|
| G1 | `hbs.exe`·시뮬레이터의 결함 모드, 제어 EOF, 수신 기록 | 모든 동작 위치와 결함 종류의 교차, 실패 판정과 이름 있는 끝 안전 상태 |
| G2 | 수신 기록으로 한계 밖 호출이 상대에 도달하지 않음 | 정적 한계 거부, 바뀐 설정값 뒤 `on` 거부, 가드의 `CheckedCall` |
| G3 | 실제 제어 파이프 EOF·심장박동 중단, 시뮬레이터의 안전화 | 주입한 단조 시계로 기한 경계, 연습 세션의 토큰 해제 |
| G4 | testkit 감독기가 엔진 뿌리만 종료, 살아 있는 시뮬레이터·어댑터의 EOF 안전 계획 실행과 종료 | 막힌 호출·flash의 유예와 빈 계획의 이름 있는 결과; 실제 flash 장비 없음 |
| G5 | testkit 상대 정지·종료, 어댑터 하나의 종료와 안전 전용 재시작 한 번 | 연습 세션에서 접속점별 T1·T2, 병렬 안전 순서, 재시작 중 결함, 끝 상태 |
| G6 | 원격 측정·stderr 홍수와 제어 메시지의 분리, 스트림 장벽 | 연습 세션의 일부 보호 적용과 되읽기, 이전 사건·워터마크 없는 부재 거부 |
| G7 | testkit 프로세스의 파일·루프백 포트 점유, 엔진 소유자 종료 뒤 어댑터 생존·종료 관측 | 스크래치 뿌리를 값으로 받은 저장 호스트 함수의 두 번째 소유자 거부, 통전 기록부 복구 |
| I1·I3·I5·I8·I9·I10·I11·I12 | I12의 비상 길은 링크 상대에서도 확인 | 선언과 가드, 범위 끝 해제, 이미지·쓰기 너비·하한, 신선함, 보낼 항목 없는 역할; I5 계약 별도 검토 |
| I2·I13 | rpc/testkit의 여유·홍수·EOF·차선 포화 | `Closed`와 `QueueFull`을 섞지 않는 호출자 분기 |
| I4 | 제품 팩 확인 실패가 프로세스 생성보다 앞섬 | 순수 무장 거부, 팩 전체 신원과 다이제스트의 신뢰 판단 |
| I6·I7 | 공통 카운터 확인과 링크로 옮긴 스트림 받기 | 시계가 다른 사건의 기록과 판정 제외, 기존 스트림 시나리오 |
| Q1·Q2·Q3 | 대체 경로 없음 검토, 상대 수신 기록의 한 번 전송, 계층 검사 | 실패를 그대로 보임, `CheckedCall` 생성 경계 검토 |
| Q4·Q5·Q6·Q7 | Q7 기록 쓰기 실패의 호스트 입력과 종료 코드 | 연습 세션의 무장·안전 읽기·가드·기록부 의도 쓰기 순서 |
| R1~R4 | 별도 검토·소유자 확인 기록; 프로세스 성공으로 대신하지 않음 | 아래의 예외와 구조적 가둠 검토 |

**G7의 낮춘 확인(OD-39·OD-88).** 실제 `hbs.exe` 둘과 실제 엔진 트리 전체 강제 종료를 사용한 제품 통합 시험은 하지 않는다. 제품의 PC 저장 뿌리는 고정이며 시험용 뿌리 설정·환경 변수·fallback이 없다(T-5). 실제 엔진을 이 목적으로 실행하면 사용자의 PC 저장을 쓰게 된다. 대신 뿌리를 명시한 라이브러리 호스트 함수와 testkit 프로세스를 사용한다. 엔진이 사라져도 어댑터가 살아 있으면 잠금은 Busy다. 소유자 프로세스의 생성 시각까지 맞추고, 모두 사라진 것이 확인되어야 교체한다. 고아의 EOF 기한은 첫 관측부터 전체 기한을 기다리며 미확인 기한을 0으로 치지 않는다. `hbs.exe`가 해당 함수를 실제 부르는지는 `product_root` 호출 자리의 훑기와 검토로 확인한다. `end_recorded`는 기록한 프로세스만, containment 확인은 즉시 부모 Job만 대상으로 한다는 N1 한계도 남긴다.

**R1의 소유자 예외.** 표의 설계 원문은 보존한다. ADR 0034와 판정 25에 따라 S3-X의 같은 Codex 세션이 F1도 구현한다. 결함은 `hbs_testkit.md` 12절·`hbs_sim.md` 28~30절·이 목록의 계약에서 정하고 엔진 내부에 맞춰 줄이지 않는다. 단계 전체 검토에 결함 장치를 계약 글하고만 대조하는 별도 렌즈를 둔다. 이를 독립 구현을 했다고 기록하지 않는다.

**R2의 구조적 가둠(OD-86).** 연습 세션 생성은 `fixtures` 기능의 `hbs_engine::fixtures`와 후속 `hbs_link::fixtures`에만 있다. 그 밖의 생성 수단은 `pub(crate)`이고 제품 열거형에 cfg 갈래가 없다. 연습 접속점은 전송 주소나 벤치 주소를 받지 않으며 testkit 상대·시뮬레이터·메모리 통로만 연결한다. 원천은 항상 `simulated`다. S3-ON 전에는 `RunTarget::Bench`나 제품 벤치 세션 생성자가 없다. 켜는 스위치나 우회로가 없는지를 보장하는 자동 gate 검사는 없고 주도 세션과 검토가 본다.

관문 전의 제품 거부는 단계 표지가 아니다. 따라서 `-StageEnd`는 S3-ON의 부재를 잡지 못한다(OD-87). 주도 세션의 단계 끝 점검은 관문 모든 행의 근거, S3-ON의 켜는 커밋, 묶음 C의 동결 기록을 별도로 확인한다. S3-ON 없이 단계 완료로 기록하지 않는다.

## 3. 종료 경로와 담당

설계 16장 3.6절의 계기를 모두 보존하고 계획의 OD-31·계약 32a·52가 정한 주입 경로를 붙인다. 실제 OS·장비 사건을 만들었다는 뜻은 아니다.

| 계기 | 덮는 곳·담당 | 남는 확인 |
|---|---|---|
| 정상 종료 | S3-N2: 정리, 범위 해제, 끝 안전 상태표 | 실장비 도달은 미검증 |
| Stop | S3-N2, S3-N4e, S3-G4: 요청됨과 끝남 | 실제 화면은 소유자 확인 |
| "안전 상태로", 두 번째 Stop | S3-N2: 안전 순서 | 화면 키와 제품 제어 메시지 소비자는 4단계 |
| 오류, `watch` 위반 | S3-N2: 오류 뒤 안전 순서 | 쌍둥이·연습 세션 |
| 어댑터가 멈추거나 죽음 | G5, S3-N4l | 실제 드라이버의 멈춤은 미검증 |
| USB 장비가 다시 잡힘 | S3-N2: `Invalidated(UsbReattached)` 주입 뒤 신선함 해제·오류·안전 순서 | 묶음 C에 호스트 알림이 없어 제품 경로로 도달하지 않음. 4단계 transport 2부 몫 |
| 제어 쪽 EOF | G1·G3, S3-N4e | 실제 파이프 EOF |
| 제어 쪽 무응답(심장박동 끊김) | G3, S3-N4e | 기한 수치는 주입한 시계 |
| 무장한 채 유휴, 일시 정지 한계 만료 | S3-N2: 주입한 시계의 경계·속성 시험 | 카운트다운 화면은 5단계 |
| `Ctrl+C`, `Ctrl+Break`, 콘솔 창 닫기 | S3-N4e: 처리기에 사건을 주입, S3-N2: Stop 변환 뒤 안전 순서 | 실제 키·창 닫기는 합성하지 않음 |
| 로그오프, 시스템 종료 | S3-N4e: 콘솔 사건 주입 | 실제 OS 사건 미검증 |
| 절전 | S3-N4e: 절전 알림 주입, S3-N2: 무장 해제와 안전 순서 | 실제 절전 방지·알림 발생 미검증 |
| 엔진 충돌 | G4: 감독기의 엔진 뿌리 종료 | 장비의 안전 도달 미검증 |
| 프로세스 트리 강제 종료 | G7: 저장 호스트 함수와 testkit 소유자의 기록부 복구 | 실제 엔진 트리 통합과 그때의 장비 상태 미검증 |
| 호스트 멈춤, 정전 | 소프트웨어 밖. 계측기 watchdog·OVP·OCP | 실장비 확인 필요 |
| 기록을 쓸 수 없음 | Q7, S3-N2·S3-N4e: 기록 실패 입력 뒤 안전 순서, 종료 코드 4 | 기록을 추가하지 못해도 안전화·기록부 효과는 계속 |

## 4. 입력과 I·Q 묶음의 계약 답

파일의 주인·판·비교 방법은 [fixture 목록의 gate 소절](../../fixtures/README.md#gate)에 있다. 입력은 손으로 쓴 값이다. 기준 기록·다이제스트 기준·PC 저장 JSON은 이 폴더에 두지 않는다. 관문은 실행 결과를 fold하고 명시한 사실을 단언한다.

| 대상 | 입력·시험 자료 |
|---|---|
| G1 | `power.hbt`, `gate.dut.toml`, `gate.sim.toml`, 여섯 결함 계획(`reject`, `no_reply`, `late_reply`, `exit`, `out_of_limit`, `safe_exit`). 제어 EOF는 `c_stop.transcript`, `cancel_safe_sim.script`, 실제 제어 파이프와 수신 일지 |
| G2 | `limit.hbt`, `power.hbt`, `foreign_setpoint.faults.toml`. 상대 일지의 setpoint 수신·on 부재를 가드 거부와 대조 |
| G3 | `c_stop.transcript`, `cancel_safe_sim.script`, 예제 `tests/pass.hbt`. 제어 EOF·심장박동 만료 뒤 `main/1` 확인됨과 확인 읽기 수신 대조 |
| G4 | 예제 `tests/pass.hbt`, `c_stop.transcript`, `no_reply.faults.toml`. 일지의 무응답 뒤 실제 엔진만 종료. rig는 idle의 두 EOF 순서와 blocked·grace 장벽 |
| G5 | 연습 세션의 `relay_left.script`·`relay_right.script`와 정지 상대, `fixtures/s3/link/restart-initial.transcript`·`restart-safe.transcript`의 안전 전용 재시작 |
| G6 | 일부 보호를 주입한 엔진 시험, 링크·rpc의 홍수 대본과 엔진 스트림 장벽·워터마크 손 값 |
| G7·ACC-3.17 | `orphan_file.script`, `orphan_port.script`. `hbs_machine_store::fixtures`가 저장한 스크래치 값과 포트 재바인드·파일 재열기 |
| I1·I3·I5·I8·I9·I10·I11·I12 | S3-CS·S3-CB의 손 타입·명령·이미지 fixture와 순수 엔진 입력. 실제 프로세스 입력은 G1~G7 행에 표시 |
| I2·I13 | 실제 testkit 홍수·EOF 사건과 안전 경로에서 credit 전송 거부를 주입하는 상대 |
| I4·I6·I7 | 제품 팩 검사 fixture, 공통 카운터의 호스트 값, 기존 스트림 fixture |

대본 다섯은 교환 하나의 **단계 조각**이다. 완전한 엔진·어댑터 인사부터 끝까지의 세션 대본이 아니다. testkit은 요청 내용을 해석하지 않고 요청 줄 수로 답을 진행한다. GATE의 소비자는 해당 단계에 이 조각을 연결하고 수신 기록을 따로 단언해야 한다. 현재 자기 시험은 판·줄·지시 위치까지만 확인한다. JSON 제품 코덱의 의미 검증은 S3-N4w, 새 지시와 결함 계획의 실제 실행은 S3-F1에서 확인한다.

| 항목 | 채택한 답과 계약 |
|---|---|
| I1 | OD-11: `released_by`의 선언을 따라 범위 끝과 실행 끝에 내림. 동작 이름에서 안전성을 추측하지 않음 |
| I2 | OD-18·B8: 안전 교환의 손실 없는 여유를 따로 남기고 stderr는 별도 한도. 구체 reserve는 계약 32b |
| I3 | OD-10: 안전 동사는 선언된 안전 효과이며 인수 없음. `hbs_catalog.md` 26.1절 |
| I4 | OD-36·OD-90: 확인된 제품 팩만 Product. 미검증을 생성·무장 전에 거부 |
| I5 | 계약 29와 `hbs_engine.md` 17.7절의 벤치 자료별 표를 별도 검토 |
| I6 | OD-26: 호스트가 공통 카운터를 확인한 접속점만 engine 시계의 창 판정에 참여. 상대 주장만으로 확인하지 않음 |
| I7 | OD-71: 기존 스트림 받기 의미를 유지해 링크로 이동 |
| I8 | OD-34: 선언한 이미지 형식만 판독. 알 수 없는 형식을 원시 이진으로 대신하지 않음 |
| I9 | OD-33: 쓰기 너비가 없는 destructive 호출은 거부. 너비·영역·오버플로 검사 |
| I10 | OD-35: `rating_min` 아래는 거부; 레일 `min` 아래는 주석. 두 하한을 섞지 않음 |
| I11 | `clear_trip`도 `requires_fresh`. 무효화 뒤 다시 확인하기 전에는 통전하지 않음 |
| I12 | N 계획 OD-30(넘겨받은 OD-64): 안전 계획에 항목 없는 역할을 가짜 안전 동작으로 채우지 않음; 끝 상태는 실제 확인 자료로만 |
| I13 | OD-30: credit의 `Closed`와 `QueueFull`을 구별. 전자는 연결 실패, 후자는 남긴 여유와 송신 차선 규칙 |
| Q1 | FB-4: 대체 드라이버·고르지 않은 시뮬레이션·캐시 응답 없음 |
| Q2 | FB-6·HB-2: 한 번 전송, 잃은 응답은 알 수 없음, 읽어서 확인 |
| Q3 | OD-69·HB-11: 가드만 `CheckedCall`을 만들고 링크가 받음. 적합성의 별도 제한 호출은 계약 34c |
| Q4 | OD-22·HB-13: 제품이 정의하지 않은 동작은 energize 이상, 더 강한 destructive·unguarded 성격은 보존 |
| Q5 | HB-17: 엔진이 상태 읽기로 확인. 지령됨을 확인됨으로 바꾸지 않음 |
| Q6 | HB-21: 허용 목록·보드 신원·영역·이미지 형식을 모두 검사 |
| Q7 | HB-24·OD-engine-29: 의도를 먼저 영속화하고 성공 답 뒤 호출. 기록 실패 뒤 안전화·이미지 미완료 이름 보존 |

## 5. 남는 미검증과 소유자 확인

통과한 관문도 결함 장치와 쌍둥이 위에서만 증명한다. 드라이버의 능력별 수준은 많아야 `자기 시뮬레이션과 일치`이고 실장비 검증으로 올리지 않는다.

| 남는 것 | 한계·후속 확인 |
|---|---|
| 실제 장비의 읽기·동작·안전 | 안전 도달, watchdog, OVP/OCP, 호스트 멈춤·정전·트리 강제 종료 때의 상태 미검증 |
| 가드 | 쌍둥이·연습 상대 자료로만 증명. 실장비의 잘못된 보고까지 보장하지 않음 |
| Windows 시간 | 가상 시계 시험은 Windows 지터·프로세스 왕복 지연을 측정하지 않음 |
| 바이트 상대 | 가짜가 틀린 가정을 담을 수 있음. 특히 TRACE32는 실제 DLL·장비 확인 없음 |
| 공유 템플릿 해석 | 드라이버와 적합성이 같은 해석기를 쓰면 같은 결함을 놓칠 수 있음. 손 corpus·표준 바이트 기대는 그 한계를 줄일 뿐임 |
| 시리얼·HID·제어선 | 실제 COM·HID·벤더 DLL을 열지 않음. Win32 열기·제어선 보고는 실장비 미검증 |
| 템플릿 | `템플릿(미검증)` 표지를 유지. 실제 장비용 적합성 확인으로 보지 않음 |
| 실제 OS 사건 | 콘솔·로그오프·종료·절전은 사건 주입 논리만 검증. USB 재연결은 제품 알림 자체가 3단계에 없음 |
| 잠금 주소 | 정규 주소만 키이고 unit·보고 신원은 키가 아님. 별칭 주소·USB 재연결 COM 번호 변경은 `hbs_machine_store.md` 10절의 한계 |
| S3-ON의 새 제품 길 | 벤치 파일에서 세션 짓기와 명령줄 벤치 경로는 관문 프로세스 시험이 지나지 않음. 라이브러리 검사·검토의 수준을 따로 적음 |
| 읽기 전용 탐침 | ACC-3.15 소유자 확인 필요(장비 없음). 127.0.0.1 신원 상대를 본 것이 실제 COM 탐침을 대신하지 않음 |
| 첫 무장 | 켠 뒤에도 실제 읽기 전용 탐침과 첫 무장 전 동작 탐침 두 소유자 확인 지점이 먼저 |
| 화면 | ACC-3.14 실제 Windows 표시·입력과 화면 확인은 소유자 확인 필요 |

**남는 기계 의존(OD-39).** 실제 엔진은 PC의 고정 저장 뿌리와 사용자 팩을 읽는다. 시험의 스크래치 뿌리와 다르므로 신뢰·팩·잠금이 PC 상태에 따라 달라질 수 있다. 실제 프로세스 시험에서 차이가 나면 경로와 원인을 보이는 실패로 남기며 건너뛰기·필터·설정 우회로 통과시키지 않는다. 주도 세션은 실행 전 실제 저장·사용자 팩 뿌리의 부재 조건을 읽기 전용으로 확인한다. G의 스크래치 저장과 실제 엔진의 뿌리도 서로 다르다. G7의 쓰기 시험은 이 이유로 2절의 낮춘 확인을 따른다.

### S3-ON의 검증 경계와 4단계 인계

관문 연습 시험은 여러 접속점의 안전 사다리와 PC 저장을 지난다. 벤치 파일에서 세션을 짓는 제품 경로와 명령줄 선택은 S3-ON의 별도 시험 대상이다. 4단계는 한 장비의 여러 끝점을 (끝점, 채널)로 구분한다(판정 45). 같은 물리 채널을 역할 둘에 쓰는 배선은 거부한다. 역할의 유효 target이 다르면 열기 전에 거부한다(판정 46). 실장비의 신원 질의와 안전 도달에는 소유자 확인이 필요하다.

3단계 제품 벤치의 호스트와 드라이버에는 확인된 공통 시계가 없다. 어댑터 시각은 보존하며 시간 증거는 장벽과 호스트 수신 시각으로 제한한다. 안전 시작 지연을 표본에 적용하지 않는다(판정 50). initialize의 시계 선언과 적합성 벡터, 호스트 QPC는 4단계 몫이다(판정 49).

## 6. 4단계가 추가한 안전 관문 위치

실제 제어 호스트가 드라이버를 자식 프로세스로 소유한다. 시험은 그 자리에 응답을 보류하거나 종료하는 상대를 두고, 수신 일지에서 해당 호출을 관찰한 뒤에만 제어 입력을 닫는다. 표준 드라이버를 사용하는 바이트 시험은 스크래치 팩과 127.0.0.1 상대에서만 실행한다. 끝점 중복과 계획의 역할별 기록은 세션 열기에서 검사한다. 같은 벤치의 다음 실행 권한은 대화형 세션을 열고 무장과 실행을 마친 뒤 각 끝점의 직접 확인으로 검사한다.

### 장비 교환과 실행 선택

| 위치 | 거부 응답 | 무응답·기한 | 답 전 어댑터 종료 | 제어 EOF | 기록 쓰기 실패 | 읽은 값·한계 위반 |
|---|---|---|---|---|---|---|
| 후보 조회 | `discovery_refusal_silence_exit_and_control_eof_never_open_equipment` | `discovery_refusal_silence_exit_and_control_eof_never_open_equipment` | `discovery_refusal_silence_exit_and_control_eof_never_open_equipment` | `discovery_refusal_silence_exit_and_control_eof_never_open_equipment` | 해당 없음(유휴 벤치에는 실행 기록 쓰기가 없음) | 해당 없음(탐색에는 계측값 없음) |
| 벤치 연결과 장비 열기 | `connect_refusal_silence_exit_and_control_eof_never_install_a_plan_or_arm` | `connect_refusal_silence_exit_and_control_eof_never_install_a_plan_or_arm` | `connect_refusal_silence_exit_and_control_eof_never_install_a_plan_or_arm` | `connect_refusal_silence_exit_and_control_eof_never_install_a_plan_or_arm` | 해당 없음(유휴 벤치에는 실행 기록 쓰기가 없음) | `a_silent_or_malformed_identity_reply_never_supplies_an_identity_or_a_plan` |
| 첫 안전 계획 저장 | `initial_safe_plan_faults_preserve_the_exchange_and_never_arm_an_unstored_device` | `initial_safe_plan_faults_preserve_the_exchange_and_never_arm_an_unstored_device` | `initial_safe_plan_faults_preserve_the_exchange_and_never_arm_an_unstored_device` | `initial_safe_plan_faults_preserve_the_exchange_and_never_arm_an_unstored_device` | 해당 없음(유휴 벤치에는 실행 기록 쓰기가 없음) | `a_wrong_plan_revision_is_rejected_without_storing_anything` |
| 무장 전 건강 질의 | `health_exchange_faults_never_arm` | `health_exchange_faults_never_arm` | `health_exchange_faults_never_arm` | `health_exchange_faults_never_arm` | `every_arming_health_protection_and_watchdog_position_refuses_authority_after_faults` | `arming_queries_health_and_writes_then_reads_each_protection_and_watchdog` |
| OVP 설정 전 값 | `ovp_prior_read_faults_never_arm` | `ovp_prior_read_faults_never_arm` | `ovp_prior_read_faults_never_arm` | `ovp_prior_read_faults_never_arm` | `every_arming_health_protection_and_watchdog_position_refuses_authority_after_faults` | 해당 없음(이전 한계는 복구의 재료이며 허용치보다 느슨할 수 있음) |
| OVP 설정 | `ovp_write_faults_never_arm` | `ovp_write_faults_never_arm` | `ovp_write_faults_never_arm` | `ovp_write_faults_never_arm` | `every_arming_health_protection_and_watchdog_position_refuses_authority_after_faults` | 해당 없음(숫자·상태 되읽기 없음) |
| OVP 되읽기 | `ovp_readback_faults_never_arm` | `ovp_readback_faults_never_arm` | `ovp_readback_faults_never_arm` | `ovp_readback_faults_never_arm` | `every_arming_health_protection_and_watchdog_position_refuses_authority_after_faults` | `out_of_range_ovp_ocp_or_watchdog_readback_restores_before_refusing_the_next_run` |
| OCP 설정 전 값 | `ocp_prior_read_faults_never_arm` | `ocp_prior_read_faults_never_arm` | `ocp_prior_read_faults_never_arm` | `ocp_prior_read_faults_never_arm` | `every_arming_health_protection_and_watchdog_position_refuses_authority_after_faults` | 해당 없음(이전 한계가 새 상한보다 클 수 있음) |
| OCP 설정 | `ocp_write_faults_never_arm` | `ocp_write_faults_never_arm` | `ocp_write_faults_never_arm` | `ocp_write_faults_never_arm` | `every_arming_health_protection_and_watchdog_position_refuses_authority_after_faults` | 해당 없음(숫자·상태 되읽기 없음) |
| OCP 되읽기 | `ocp_readback_faults_never_arm` | `ocp_readback_faults_never_arm` | `ocp_readback_faults_never_arm` | `ocp_readback_faults_never_arm` | `every_arming_health_protection_and_watchdog_position_refuses_authority_after_faults` | `out_of_range_ovp_ocp_or_watchdog_readback_restores_before_refusing_the_next_run` |
| 워치독 원래 주기 | `watchdog_prior_read_faults_never_arm` | `watchdog_prior_read_faults_never_arm` | `watchdog_prior_read_faults_never_arm` | `watchdog_prior_read_faults_never_arm` | `every_arming_health_protection_and_watchdog_position_refuses_authority_after_faults` | 해당 없음(무장 전 원래 주기는 새 무장의 성패 근거가 아님) |
| 워치독 무장 쓰기 | `watchdog_write_faults_never_arm` | `watchdog_write_faults_never_arm` | `watchdog_write_faults_never_arm` | `watchdog_write_faults_never_arm` | `every_arming_health_protection_and_watchdog_position_refuses_authority_after_faults` | 해당 없음(숫자·상태 되읽기 없음) |
| 워치독 무장 되읽기 | `watchdog_readback_faults_never_arm` | `watchdog_readback_faults_never_arm` | `watchdog_readback_faults_never_arm` | `watchdog_readback_faults_never_arm` | `every_arming_health_protection_and_watchdog_position_refuses_authority_after_faults` | `out_of_range_ovp_ocp_or_watchdog_readback_restores_before_refusing_the_next_run` |
| 선택한 실행의 준비 | `interactive_run_faults_at_each_setup_body_cleanup_and_confirmation_check_the_next_arming` | `interactive_run_faults_at_each_setup_body_cleanup_and_confirmation_check_the_next_arming` | `interactive_run_faults_at_each_setup_body_cleanup_and_confirmation_check_the_next_arming` | `interactive_run_faults_at_each_setup_body_cleanup_and_confirmation_check_the_next_arming` | `interactive_run_faults_at_each_setup_body_cleanup_and_confirmation_check_the_next_arming` | 해당 없음(이 시나리오의 준비·정리에는 쓰기만 있음) |
| 선택한 실행의 본문 | `interactive_run_faults_at_each_setup_body_cleanup_and_confirmation_check_the_next_arming` | `interactive_run_faults_at_each_setup_body_cleanup_and_confirmation_check_the_next_arming` | `interactive_run_faults_at_each_setup_body_cleanup_and_confirmation_check_the_next_arming` | `interactive_run_faults_at_each_setup_body_cleanup_and_confirmation_check_the_next_arming` | `interactive_run_faults_at_each_setup_body_cleanup_and_confirmation_check_the_next_arming` | `interactive_run_faults_at_each_setup_body_cleanup_and_confirmation_check_the_next_arming` |
| 암시적 해제와 파일 정리 | `interactive_run_faults_at_each_setup_body_cleanup_and_confirmation_check_the_next_arming` | `interactive_run_faults_at_each_setup_body_cleanup_and_confirmation_check_the_next_arming` | `interactive_run_faults_at_each_setup_body_cleanup_and_confirmation_check_the_next_arming` | `interactive_run_faults_at_each_setup_body_cleanup_and_confirmation_check_the_next_arming` | `interactive_run_faults_at_each_setup_body_cleanup_and_confirmation_check_the_next_arming` | 해당 없음(이 시나리오의 준비·정리에는 쓰기만 있음) |
| 실행 끝 안전 확인 | `interactive_run_faults_at_each_setup_body_cleanup_and_confirmation_check_the_next_arming` | `interactive_run_faults_at_each_setup_body_cleanup_and_confirmation_check_the_next_arming` | `interactive_run_faults_at_each_setup_body_cleanup_and_confirmation_check_the_next_arming` | `interactive_run_faults_at_each_setup_body_cleanup_and_confirmation_check_the_next_arming` | `interactive_run_faults_at_each_setup_body_cleanup_and_confirmation_check_the_next_arming` | `interactive_run_faults_at_each_setup_body_cleanup_and_confirmation_check_the_next_arming` |
| 유휴 안전 지령 | `idle_safe_refused_silent_exited_or_interrupted_never_confirms_the_channel` | `idle_safe_refused_silent_exited_or_interrupted_never_confirms_the_channel` | `idle_safe_refused_silent_exited_or_interrupted_never_confirms_the_channel` | `idle_safe_refused_silent_exited_or_interrupted_never_confirms_the_channel` | 해당 없음(유휴 벤치에는 실행 기록 쓰기가 없음) | 해당 없음(숫자·상태 되읽기 없음) |
| 닫기의 안전 확인 읽기 | `idle_confirmation_refused_silent_exited_or_interrupted_preserves_the_open_owner` | `idle_confirmation_refused_silent_exited_or_interrupted_preserves_the_open_owner` | `idle_confirmation_refused_silent_exited_or_interrupted_preserves_the_open_owner` | `idle_confirmation_refused_silent_exited_or_interrupted_preserves_the_open_owner` | 해당 없음(유휴 벤치에는 실행 기록 쓰기가 없음) | `a_wrong_safety_readback_refuses_to_close_and_keeps_the_outgoing_channel_unknown` |

무장 중 기록 실패 열은 엔진에 저장 실패 사건을 넣고 이후 권한과 기록 효과를 검사한다. 유휴 제품 호스트에는 실행 파일이 없다. 실행 중 실제 파일 쓰기 실패는 `an_unwritable_live_record_drives_safety_without_a_tail_or_another_run`에서 통전 의도 기록 뒤에 파일을 잠가 재현한다. 살아 있는 호스트의 본문 거부·기한·종료·EOF는 `running_read_refused_silent_exited_or_interrupted_preserves_the_cause_and_disarms`가 원인, 끝 상태, 잠금, 후속 실행을 검사한다. 표준 드라이버의 건강·보호·워치독 바이트와 질의 순서는 `arming_queries_health_and_writes_then_reads_each_protection_and_watchdog`에서 확인한다.

표준 드라이버의 열기에서 O가 이미 장비에 도달한 채 응답이 깨진 경우는 `bus_on_is_recorded_before_the_byte_reply_and_only_an_independent_off_read_clears_it`가 검사한다. 무장 중 `malformed_protection_and_watchdog_readback_frames_cannot_authorize_the_resident_bench`는 보호와 워치독 되읽기에 잘린 프레임과 필드가 하나 더 있는 프레임을 넣는다. `out_of_range_device_bytes_restore_each_protection_before_refusing_arm`은 정상 프레임에 실린 OVP·OCP·워치독의 허용 범위 초과를 확인한다. 프로세스 결함 표의 기한·종료·거부에는 장비별 첫 실패의 원인과 현재 세대의 채널 상태를 각각 단언한다.

### 호스트가 판단하는 위치와 수명 경계

| 위치 | 입력·권한·소유권 결함 | 기한이나 늦은 관찰 | 저장·채널 확인 결함 |
|---|---|---|---|
| 후보·신원 판정 | `inventory_returns_only_supplied_candidates_and_exposes_a_failed_driver_exit` | 해당 없음(후보 단서는 시각으로 신원 승격하지 않음) | `an_unreadable_pin_and_a_wrong_identity_never_grant_or_send_a_power_call` |
| 장비 잠금 | `a_competing_connect_preserves_the_first_owners_lock_and_device` | 해당 없음(사용 중인 장비는 대기 없이 거부) | `connect_refusal_silence_exit_and_control_eof_never_install_a_plan_or_arm` |
| 무장 결정 | `identity_pack_and_permit_failures_cannot_start_protection_calls` · `ordinary_groups_named_protection_and_watchdog_neither_block_arming_nor_are_written` · `a_watchdog_without_a_declared_armed_state_refuses_arming_for_that_reason`(FX-D26: 보호와 워치독은 타입의 선언으로만 안다. 엔진은 타입 팩의 제품 상태로 역할을 거부하지 않는다: 보호를 선언하지 않은 타입은 보호·워치독 없이 소프트웨어 한계로 무장되고, 벤치 호스트가 `software_only` 근거를 달며, 신뢰하지 않는 타입의 동작은 `energize`이고 무인 허가는 `permit_watchdog_missing`이다, `hbs_engine.md` 17.15.1의 6) | `first_test_start_observes_the_deadline_from_arm_completion` | `unreadable_protection_and_unverified_safety_need_independent_approvals` · `the_armed_state_read_back_is_the_declared_field_and_word` |
| 선택 세대·저장본 지문 | `only_human_approval_issues_a_pinned_permit_and_the_same_open_bench_checks_every_end` | `idle_bench_binds_its_actual_roles_before_test_selection_and_deadline_fences_start` | `a_refused_bench_run_keeps_the_armed_connection_for_a_human_close` |
| 무장 유지와 유휴 통로 유실 | `explicit_safety_while_idle_revokes_once` | `keep_armed_extends_the_pre_start_deadline_until_its_new_boundary` · `idle_heartbeat_loss_drives_the_full_saved_plan_before_releasing_the_lock` | `idle_control_eof_drives_the_full_saved_plan_before_releasing_the_lock` |
| 무장 중 사용자 안전 요청 | `safety_during_arming_cancels_the_pending_call_before_sending_safe` · `safety_requested_while_arming_cancels_the_device_exchange_before_safing` | `safety_during_arming_cancels_the_pending_call_before_sending_safe` | 해당 없음(실행 전) |
| 두 창의 안전 키 | `both_windows_route_safety_once_and_connected_close_waits_for_host_confirmation` | 해당 없음(키 전달은 시계와 독립) | 같은 시험에서 호스트의 확인 뒤 창 닫기를 검사 |
| 같은 채널 번호를 쓰는 다른 끝점 | `two_endpoints_may_reuse_a_channel_but_never_a_physical_address_or_another_roles_evidence` | 해당 없음(배선 식별은 시계와 독립) | `another_endpoints_readback_cannot_authorize_the_next_run_on_the_same_bench` |
| 실행 중 사용자 안전 요청 | `explicit_safety_during_run_revokes_once` | `a_body_reply_delivered_after_cancel_cannot_confirm_safety_or_rearm_the_session` | `an_unwritable_live_record_drives_safety_without_a_tail_or_another_run` |
| 끝 안전 중 사용자 요청 | `explicit_safety_during_end_readback_revokes_once` | `a_request_during_end_readback_rejects_old_confirmation_and_checks_reopen_and_restored_plan` | `a_request_during_end_readback_rejects_old_confirmation_and_checks_reopen_and_restored_plan` |
| 닫기·배선 변경 | `switching_wiring_requires_current_confirmation_of_each_wired_channel` | `a_close_from_previous_wiring_cannot_confirm_the_same_channel_on_its_replacement` | `unconfirmed_close_keeps_the_adapter_plan_and_lock_until_its_eof_stop_finishes` |
| 무인 허가 발급 | `an_unreadable_pin_and_a_wrong_identity_never_grant_or_send_a_power_call` · `changed_idle_limit_revokes_the_open_arming_without_issuing_a_grant` | `issuing_a_permit_binds_only_a_fresh_human_approval_and_every_live_power_role` | `a_busy_permit_transaction_produces_no_grant_and_writes_no_device_bytes` |
| EOF 관찰 경합 | 해당 없음(EOF 뒤에 호스트가 새 장비 명령을 보내지 않음) | `delayed_eof_consumer_keeps_all_eight_frames_and_nine_diagnostic_lines_in_both_pipe_orders` | `relay_eof::ascii_relay_eof_finishes_all_eight_channels_with_the_observer_paused_until_exit` · `relay_eof::hex_relay_eof_finishes_all_eight_channels_with_the_observer_paused_until_exit`(꾸러미 LOAD-9가 한 시험을 가족마다 나눔) |

실행이 없는 유휴 벤치의 안전 결과는 station의 채널 상태와 통전 기록부에 남는다. 이때 별도의 실행 기록은 생기지 않는다. 미확인 닫기가 끝난 뒤 제어 EOF가 오면 살아 있는 미확인 장비에는 저장 계획이 남는다. `unconfirmed_close_keeps_the_adapter_plan_and_lock_until_its_eof_stop_finishes`는 EOF의 STOP 응답을 보류해 그 동안 어댑터가 살아 있고 잠금이 유지되는지, 응답 뒤에는 종료·해제가 끝나는지 검사한다. `a_wrong_safety_readback_refuses_to_close_and_keeps_the_outgoing_channel_unknown`은 원래 어댑터가 종료되고 재열기까지 실패한 경우의 잠금·기록부를 검사한다.

실제 장비, Windows 시스템 대화상자 및 호스트 정전은 소유자 확인 범위다. 어댑터와 엔진 시각의 같은 기준 또는 스트림 전달 상한을 제품 벤치가 보장하지 않는다. 판정 49·50에 따라 시간 판정에는 기존 장벽·호스트 수신 규칙이 적용된다.

## 7. 5단계가 추가한 안전 관문 위치

각 행은 결함을 주입하는 시점과 세션 모양을 함께 지정한다. ‘늦은 응답’에는 이미 끝난 부모의 콜백, 취소 뒤 도착한 장비 답, 교체된 디버그 토큰이 포함된다. 장비 요청은 동사·인자 또는 실제 바이트로 세고, 취소와 뒤이은 안전 확인은 별도로 검사한다.

| 위치 | 거부 | 무응답·기한 | 늦은 응답 | 어댑터·자식 종료 | 제어 EOF·심장박동 | 기록 실패 | 한계 위반 |
|---|---|---|---|---|---|---|---|
| 코드 명령 콜백과 부모 수명 (`host.invoke/wait/record`) | `a_refused_callback_read_returns_the_adapter_reason_without_replaying` | `callback_device_deadline_returns_unknown_once` · `waits_use_the_engine_clock_and_notes_cannot_create_measurement_evidence` | `a_callback_after_the_parent_result_cannot_issue_a_second_read` | `pack_exit_while_the_callback_is_on_the_device_safes_the_recorded_run` · `adapter_exit_during_a_callback_reports_unknown_and_leaves_the_channel_unconfirmed` | `control_eof_with_a_pending_callback_runs_the_saved_plan` | `an_unwritable_host_record_refuses_the_annotation_before_pack_success` | `a_callback_identity_mismatch_refuses_the_pack_and_only_end_safety_reaches_the_board` · `only_the_bound_role_and_declared_effect_can_make_a_checked_call` |
| 유휴·무장 전 수동 읽기와 변경 | `manual_reads_at_disarmed_armed_and_held_positions_preserve_each_delivery_outcome` | `manual_reads_at_disarmed_armed_and_held_positions_preserve_each_delivery_outcome` | `manual_reads_at_disarmed_armed_and_held_positions_preserve_each_delivery_outcome` | `manual_reads_at_disarmed_armed_and_held_positions_preserve_each_delivery_outcome` | `manual_reads_at_disarmed_armed_and_held_positions_preserve_each_delivery_outcome` | `idle_manual_record_and_energize_store_failures_refuse_the_operation_and_safe_the_board` | `manual_reads_at_disarmed_armed_and_held_positions_preserve_each_delivery_outcome` |
| 무장 뒤 유휴 수동 읽기와 변경 | `manual_reads_at_disarmed_armed_and_held_positions_preserve_each_delivery_outcome` | `manual_reads_at_disarmed_armed_and_held_positions_preserve_each_delivery_outcome` | `manual_reads_at_disarmed_armed_and_held_positions_preserve_each_delivery_outcome` | `manual_reads_at_disarmed_armed_and_held_positions_preserve_each_delivery_outcome` | `manual_reads_at_disarmed_armed_and_held_positions_preserve_each_delivery_outcome` | `idle_manual_record_and_energize_store_failures_refuse_the_operation_and_safe_the_board` | `manual_reads_at_disarmed_armed_and_held_positions_preserve_each_delivery_outcome` |
| 벤치 중단점에서 수동 읽기와 변경 | `manual_reads_at_disarmed_armed_and_held_positions_preserve_each_delivery_outcome` | `manual_reads_at_disarmed_armed_and_held_positions_preserve_each_delivery_outcome` | `manual_reads_at_disarmed_armed_and_held_positions_preserve_each_delivery_outcome` | `manual_reads_at_disarmed_armed_and_held_positions_preserve_each_delivery_outcome` | `manual_reads_at_disarmed_armed_and_held_positions_preserve_each_delivery_outcome` | `paused_manual_requested_record_failure_prevents_the_start_byte_and_runs_end_safety` | `manual_reads_at_disarmed_armed_and_held_positions_preserve_each_delivery_outcome` |
| 중단점에서 멈춤·정지 유지와 만료 | `interactive_debug_keep_replaces_the_deadline_and_a_step_at_expiry_only_starts_safety` | `bench_debug_without_operator_input_expires_to_saved_safety` | `interactive_debug_keep_replaces_the_deadline_and_a_step_at_expiry_only_starts_safety` | `bench_debug_driver_exit_while_held_never_starts_the_authored_call` | `held_bench_position_expires_without_operator_input_and_all_loss_paths_start_safety` · `bench_debug_without_heartbeat_loses_control_while_held` | `bench_debug_locked_pause_record_stops_without_a_tail` | 해당 없음(이 위치에는 측정값이나 인자 한계가 없음) |
| 실패에서 멈춤·재개·제어 상실 | `resuming_a_failed_check_preserves_the_failed_scope_and_skips_its_remaining_body` | `failed_bench_check_expires_without_operator_input` | 해당 없음(실패를 확정한 읽기는 이미 종결됨) | `failed_bench_check_loses_its_adapter_before_cleanup` | `failed_bench_check_loses_control_eof_before_cleanup` · `failed_bench_check_loses_heartbeat_before_cleanup` | `failed_bench_check_kept_with_a_locked_record_runs_safety` | 해당 없음(이미 확정한 실패값은 멈춤 중에 다시 평가하지 않음) |
| 중단점에서 재개한 벤치 호출 | `resumed_bench_read_crosses_refusal_loss_control_recording_and_out_of_range_without_replay` | `resumed_bench_read_crosses_refusal_loss_control_recording_and_out_of_range_without_replay` | `late_reply_to_the_resumed_bench_read_cannot_authorize_the_next_line` | `resumed_bench_read_crosses_refusal_loss_control_recording_and_out_of_range_without_replay` | `resumed_bench_read_crosses_refusal_loss_control_recording_and_out_of_range_without_replay` | `resumed_bench_read_crosses_refusal_loss_control_recording_and_out_of_range_without_replay` | `resumed_bench_read_crosses_refusal_loss_control_recording_and_out_of_range_without_replay` · `the_fault_simulator_counts_the_second_real_on_after_a_debug_resume` |
| GDB RSP 질의·정지 대기·취소 | `a_refused_rsp_read_preserves_its_outcome_and_bytes` | `a_lost_rsp_read_preserves_its_outcome_and_bytes` | `a_cancelled_rsp_wait_preserves_its_outcome_and_bytes` | `a_disconnected_rsp_read_preserves_its_outcome_and_bytes` | `adapter_uses_hand_rsp_for_state_and_runs_only_its_saved_halt_on_idle_or_pending_eof` | 해당 없음(드라이버가 실행 기록이나 통전 기록부를 소유하지 않음) | 해당 없음(교환의 ACK·정지·오류 패킷에는 DUT 계측 한계 없음) |
| GDB RSP 저장 계획, 유휴·호출 중·거부 직후 EOF | `adapter_uses_hand_rsp_for_state_and_runs_only_its_saved_halt_on_idle_or_pending_eof` | `adapter_uses_hand_rsp_for_state_and_runs_only_its_saved_halt_on_idle_or_pending_eof` | `a_cancelled_rsp_wait_preserves_its_outcome_and_bytes` | `a_disconnected_rsp_read_preserves_its_outcome_and_bytes` | `adapter_uses_hand_rsp_for_state_and_runs_only_its_saved_halt_on_idle_or_pending_eof` | 해당 없음(드라이버가 실행 기록이나 통전 기록부를 소유하지 않음) | 해당 없음(이 위치에는 측정값이나 인자 한계가 없음) |
| TRACE32 ABI 적재와 호출 | `{an_attach_error,a_state_error,a_read_memory_error,a_halt_error}_preserves_the_status_and_is_not_retried` · `{a_dll_of_another_digest,a_relative_dll_path,a_dll_without_the_exports,a_dll_of_another_machine}_fails_admission_before_any_target_operation` | `eof_while_a_vendor_read_remains_blocked_cannot_confirm_the_saved_halt` | 해당 없음(동기 ABI에는 독립적인 지연 응답 패킷이 없음) | `blocked_vendor_call_and_failed_reopen_leave_the_station_channel_unconfirmed` | `the_native_driver_uses_the_test_dll_and_issues_the_saved_halt_once_on_eof_after_idle_operations` · `the_native_driver_issues_the_saved_halt_once_on_eof_while_it_waits_for_a_halt` · `the_native_driver_issues_the_saved_halt_once_on_eof_after_refused_operations` · `eof_while_a_vendor_read_remains_blocked_cannot_confirm_the_saved_halt` | 해당 없음(드라이버가 실행 기록이나 통전 기록부를 소유하지 않음) | `the_native_driver_uses_the_test_dll_and_issues_the_saved_halt_once_on_eof_after_idle_operations` · `the_native_driver_issues_the_saved_halt_once_on_eof_while_it_waits_for_a_halt` · `the_native_driver_issues_the_saved_halt_once_on_eof_after_refused_operations` |
| TRACE32 저장 계획, 유휴·호출 중·거부 직후 EOF | `{an_attach_error,a_state_error,a_read_memory_error,a_halt_error}_preserves_the_status_and_is_not_retried` | `eof_while_a_vendor_read_remains_blocked_cannot_confirm_the_saved_halt` | 해당 없음(막힌 DLL 함수에는 늦게 읽어 다음 호출로 돌릴 패킷이 없음) | `blocked_vendor_call_and_failed_reopen_leave_the_station_channel_unconfirmed` | `the_native_driver_uses_the_test_dll_and_issues_the_saved_halt_once_on_eof_after_idle_operations` · `the_native_driver_issues_the_saved_halt_once_on_eof_while_it_waits_for_a_halt` · `the_native_driver_issues_the_saved_halt_once_on_eof_after_refused_operations` · `eof_while_a_vendor_read_remains_blocked_cannot_confirm_the_saved_halt` | 해당 없음(드라이버가 실행 기록이나 통전 기록부를 소유하지 않음) | 해당 없음(이 위치에는 측정값이나 인자 한계가 없음) |
| 호스트가 요청 기록을 쓰고 지령하는 경계 | `idle_manual_record_and_energize_store_failures_refuse_the_operation_and_safe_the_board` | 해당 없음(파일 쓰기는 응답 기한이 있는 장비 호출이 아님) | 해당 없음(동기 파일 쓰기에 나중에 도착할 응답이 없음) | 해당 없음(장비에 읽기나 동사를 보내지 않는 호스트 판단) | 해당 없음(동기 쓰기 안에는 제어 입력을 배달하지 않음) | `idle_manual_record_and_energize_store_failures_refuse_the_operation_and_safe_the_board` · `paused_manual_requested_record_failure_prevents_the_start_byte_and_runs_end_safety` | 해당 없음(이 위치에는 측정값이나 인자 한계가 없음) |
| 통전 의도 기록 후 동사 허가 | `manual_energize_journal_failure_never_dispatches_the_intended_call` | 해당 없음(의도 쓰기에 장비 응답 기한이 없음) | 해당 없음(동기 파일 쓰기에 나중에 도착할 응답이 없음) | 해당 없음(장비에 읽기나 동사를 보내지 않는 호스트 판단) | 해당 없음(동기 기록부 쓰기 도중에는 별도의 제어 교환이 없음) | `idle_manual_record_and_energize_store_failures_refuse_the_operation_and_safe_the_board` · `manual_energize_journal_failure_never_dispatches_the_intended_call` | 해당 없음(이 위치에는 측정값이나 인자 한계가 없음) |

재개해 처음 보낸 호출은 결함 시뮬레이터에서도 직전 호출의 다음 회차다. 중단점과 정지 유지 자체는 장비 동작 횟수에 들지 않는다. 수동 읽기에는 원래 요청의 세션·판·토큰이 남는다. 수동 쓰기는 요청과 필요한 통전 의도가 기록돼야 지령할 수 있다.

**TRACE32의 동기 DLL 호출 한계.** DLL이 돌아오지 않으면 같은 프로세스에서 호출을 취소하고 저장한 정지를 실행할 수 없다. 원래 프로세스에서 정지가 실제 호출됐는지는 대역 DLL의 일지로 확인한다. 호스트가 안전 전용 재열기에서도 장비를 확인하지 못하면 station은 해당 채널에 ‘안전 미확인’을 보이고 수동 기록에는 응답을 잃은 원인이 남는다.
