# S3-X 수정 회차 안전 확인 (049ca48 → 9d9c86da)

확인한 안전 쪽 결함 스물 가운데 열아홉은 코드에서 해결을 확인했다. **B F1 하나는 부분이다**(연습 세션 모양의 위치×결함 교차는 돌지만 판정 38·K1·K2의 위치별 기대를 모든 위치에서 단언하지는 않는다). 차단 A2 F1은 해결이다. 수정이 새로 만든 fail-open, 삼킨 오류, 실장비·바깥 네트워크를 여는 시험은 찾지 못했다. 새 문제는 경미 여덟이다. worktree HEAD가 9d9c86da임을 확인했고 cargo와 시험은 돌리지 않았다.

## 결함별 상태
| 결함 | 상태 | 근거 | 시험 |
|---|---|---|---|
| A2 F1 (차단, K6) | 해결 | 통전 의도가 기록부에 남으면 그 채널을 `Bound.possibly_live`(execute.rs:36)에 넣고(drive.rs:329-330, 의도 쓰기 Ok, CheckedCall 앞), EndState가 Confirmed/Commanded면 뺀다(drive.rs:230-240). run_bound(execute.rs:248-256)는 그런 장비에 `device.close`를 보내지 않고 `finish()`의 EOF로 넘긴다. finish가 Err면 `IncompleteBench`, 꼬리 없음, 종료 4 | `bench_run::a_fatal_bench_loop_error_leaves_the_adapter_plan_for_eof`(실제 run_bench, driver_std, 루프백: STOP 정확히 1, 미완 기록, 코드 4, 생존 의도), `a_confirmed_channel_closes_without_replaying_its_stored_plan`, `gate/rehearsal.rs` exercise |
| A2 F2 (K7) | 해결 | `LinkError.loss`, `refused()`는 Lost를 큐에 넣거나 실제 종료를 기다린 뒤 끝점 이름이 든 Err(host.rs:390-408). drive의 `sent()`(drive.rs:455-475)는 그 Err를 실행 끝으로 올리지 않고 `ConnectionFailed`를 엔진에 넣는다. hbs_link.md 3절 | `gate/rehearsal.rs::a_refused_product_plan_send_waits_for_one_observed_endpoint_loss`, host.rs 단위 시험 |
| A2 F3 (K5) | 해결 | G3·G4·G5가 제품 `execute::run_bound`와 `drive::run`을 지난다 | `a_stalled_peer_keeps_its_intent_while_the_other_confirms_and_settles`, `a_lost_heartbeat_drives_the_bench_ladder_and_settles_the_other_device`, `bench_run/loss.rs::ending_the_product_bench_owner_leaves_its_adapter_to_safe_over_loopback` |
| A2 F4 (K8) | 해결 | `io::SafeWrite`가 주 전송의 실제 끝을 OS 결과로 정함(io.rs:69-105). safe_item(driver.rs:392-430)은 응답·OPC·기한 문제를 commanded=true와 reason으로. 문서 셋 맞춤 | `runtime::full_safe_write_with_failed_opc_retains_command_and_raw_reason_on_explicit_safe_and_eof` 외 경계 시험 |
| A2 F5 / A1 F7 (K13·65절) | 해결 | `bench::before_lock`(bench/mod.rs:63-106): 생존 의도 알림, `이미지 상태 알 수 없음`, `hbs safe --bench <파일>` 제안, `OrphanRecovery::at_start`. 부르는 곳 셋(run --bench, probe, safe). `hbs engine`은 4단계로 문서 | `gate/orphans.rs::standalone_safe_reaps_only_the_recorded_orphan_and_reports_both_intents_before_locks` 등 |
| A2 F6 (K14) | 해결 | `DriverHost::open`(connection.rs:247-273)이 `device.open` 전에 `open_effects`를 쓰고 flush, 실패면 열지 않음 | `bench_run::a_preopen_effect_must_reach_the_output_before_identification_io`, 세 진입점 시험 |
| A1 F1 | 해결 | `is_finished` 검사가 `Input::Safety`보다 앞 | `inputs::inputs_that_do_not_answer_are_refused_and_change_nothing` |
| A1 F2 (K12) | 해결 | 열 때 `validate_session_order`(safe_order.rs:66-96), 실행 중 `refresh_plans` 오류는 Detail → NotSent와 까닭, emergency(journal.rs:161-172) | `arming::multichannel_admission_and_plan_delays_use_physical_devices`, `releases::an_unrepresentable_revised_plan_records_refusal_and_finishes` |
| A1 F3 (K9) | 해결 | Started에서는 만료를 본 뒤 idle_at을 거둠(run.rs:605-611) | `arming::active_wait_outlives_idle_deadline_and_preserves_a_kick_refusal`(실행 전 유휴 만료 쪽 시험은 없음, 새 F3) |
| A1 F4 | 해결 | `Authorization::not_sent`(journal.rs:22-29, 229-250, ladder.rs:175-183) | durability.rs의 세 시험 |
| A1 F5 | 해결 | 링크가 kick 쓰기 실패에 `KickRejected`와 원문(host.rs:691-717), Safe 사다리 줄이 `lane.cause` | host.rs 단위 시험, `arming::active_wait_outlives…` |
| A1 F6 (K18) | 해결 | 비제품 팩의 보호·워치독 Setpoint면 쓰기 전 `pack_not_allowed`(arming.rs:134-147) | `arming::a_type_without_a_verified_product_owner_cannot_write_during_arming` |
| B F1 (K4) | **부분** | 교차가 `for rehearsal in [false, true]`로 연습 모양(무장·기록부·사다리)과 배치 여섯에서 돈다. 남은 틈(positions.rs:444-505): (1) 준비 위치가 Errored와 Unconfirmed를 둘 다 받아 시뮬레이션 모양에서 4가 나와도 지난다. (2) 본문의 EOF 아닌 결함은 `!= Clean`과 판정만 보고 끝 상태를 보지 않는다. (3) 정리 위치는 종료 코드를 단언하지 않는다. (4) `cleanup_continues_after_a_failed_or_interrupted_first_action`은 시뮬레이션 모양만 돈다. 못 잡는 변이: 연습 모양에서 본문 거부 뒤 확인 읽기를 건너뜀(Commanded, 코드 4), 정리의 첫 off가 거부된 뒤 둘째 off를 건너뜀 | `positions::every_generated_call_position_crosses_reply_faults_loss_and_control_eof` |
| B F2 (K4) | 해결 | 끝 안전 `device.safe`와 첫 계획 저장에 결함, 확인 읽기 `output=on` 한계 위반(시뮬레이션 2, 연습 4) | `positions::safe_request_faults_preserve_the_body_and_only_readback_can_confirm`, `positions::initial_safe_plan_faults_preserve_the_exchange_and_never_arm_an_unstored_device` |
| B F3 (K4) | 해결 | `safe_exit.faults.toml` occurrence 2로 끝 안전 차례에, 일지의 `Method::DeviceSafe` `exit 71`, 판정 Pass·끝 상태 Unknown·코드 2, parallel.hbt 조합 | `gate/runs.rs::real_engine_fault_simulator_never_passes_and_names_every_opened_channel` |
| B F4 (I13) | 해결 | `! stall` 상대의 살아 있는 연결에서 credit 거절이 `QueueFull`, 상대 Alive, Lost failure가 Unresponsive | `hosting::credit_on_a_stalled_live_pipe_is_queue_full_and_not_closed` |
| C F1 (K3) | 해결 | 위치 없는 ControlLost는 `control_lost`, 열린 본문 Aborted, 정리는 정리 실패, errored 조건(fold.rs:413-433, 1288) | `incremental::stage_three_facts_and_old_refusals_keep_their_declared_effects` 외 둘 |
| C F2 | 해결 | 같은 input의 파일 루트 거부 갈래 없앰 | `part_b::repeated_input_digests_keep_distinct_setup_and_teardown_results` |
| C F3 (K1) | 해결 | 미확인 끝 상태는 `source == Bench`이거나 머리 `arming.rehearsal`일 때만 4, 아니면 2. 2단계 기대를 2로 되돌림 | `incremental::unconfirmed_end_states_take_priority_over_all_other_exit_causes`, `exit::refusals_faults_and_errors_and_unconfirmed_simulated_ends_are_2` |

기대를 엔진 출력에 맞춰 줄인 곳은 찾지 못했다(정리 중 제어 EOF: Clean→Errored, 2단계 실행 4→2, 벽시계 단언은 사건 단언으로).

## 새로 생긴 문제
- N1 [경미] `hbs_link/src/host.rs:704-713`, `hbs_engine/src/session_run.rs:330`. K7. KickRejected는 kick을 보낸 시각을 싣는데 drive가 같은 효과 묶음의 뒤 효과로 더 늦은 시각의 입력을 먼저 넣으면 "session time moved backwards"(UnexpectedInput)로 거부되고 실행 전체가 끝난다(K6의 EOF 길로 떨어짐, fail-closed). 시험 없음.
- N2 [경미] `hbs_engine/src/session.rs:660-738`, `arming.rs:504`. K11 범위 밖의 변경. kick은 `confirm_watchdog`을 거친 장비에만 가고 `arm_complete`가 워치독 장비에 kick을 시작하던 갈래가 없어졌다. 되읽기 없이 승인된 워치독 장비는 무장 뒤에도 kick을 받지 않아 실행이 늘 깨진다(안전 쪽). 시험 없음.
- N3 [경미] `session.rs` `arm_complete(idle=true)`, `control.rs` KeepArmed. 무장 완료부터 Started까지 유휴 만료를 보지 않는 변이가 모든 시험을 지난다.
- N4 [경미] `safe_order.rs:66-96`(`safe_order_incomplete`). `hbs_engine.md` 4.4. 프로필에 safe_order가 빠진 정상 설정 거부가 CLI에 "내부 결함: 엔진이 호스트의 입력을 받지 않았다"로 보이고, 벤치 길에는 열기 전 검사가 없어 장비를 연 뒤(open_effects 적용 뒤) SessionOpened에서 거부된다(통전 없음).
- N5 [경미] safety-gate.md G1 표의 "첫 안전 계획 저장 × 기록 실패" 칸. 판정 68. 칸의 시험은 판 1 저장에 답한 뒤부터 경계를 세어 첫 저장 직후 RecordFailed를 잡지 못한다.
- N6 [경미] 같은 표의 늦은 응답 열(잡기 시작, 첫 저장, 재열기·재저장). 판정 68. `해당 없음(…프로세스 시험에서 확인)`이 가리키는 `preparation_cleanup_and_final_safety_keep_late_replies_with_their_request`에는 구독, 저장, 재열기가 없고 엔진 없는 simhost 대화록이다.
- N7 [경미] `ladder_positions.rs::cancel_reopen_and_restoring_the_plan_fail_on_the_affected_connection_only`. 접속점이 c1 하나라 다른 접속점까지 안전화하는 변이를 잡지 못하고, 재저장 성공 뒤 Confirmed 길도 돌지 않는다.
- N8 [경미] `resource_positions.rs::capture_start_stop_and_attach_cross_only_their_real_failure_boundaries`. K4. 기록 줄과 `Finished(Interrupted)`만 보고 접기, 판정, 종료 코드를 보지 않는다.

## 확인하지 못한 것 / 범위 밖에서 본 것
- 시험을 돌리지 않았다.
- `hbs safe`의 `recovery.rs:314`는 settle이 실패해도 `device.close`를 보내 safe-only로 저장한 계획이 EOF 전에 지워진다(수정 전부터 있던 것, K6 범위 밖).
- drive의 `not_written` 우선 문제(엔진이 접속점마다 교환을 직렬로 하므로 닿지 않는다고 코드에서만 봄).
- 추론: parallel.hbt에서 main `off`의 둘째 차례가 `device.safe`, 실행 중 교차가 열 때 막힘, 연습 모양에서 끝 안전 거부 뒤 사다리의 걸음.
- `RecoverySession::new()`가 공개라 호출자가 번호를 1부터 다시 받을 수 있다(A1 F9 쪽). Closed 종료를 기다리는 동안 그 접속점의 답을 읽지 않아 drive가 버린다(Unknown 쪽 fail-closed).

VERIFY S3-X 9d9c86da result=미해결 있음
