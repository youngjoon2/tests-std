# S47-X 4단계 보고
- rev: 15 | package: S47-X | status: done
- branch: pkg/S47-X | commit: 68246e70850c2c8b4bf8505e8f5c47a7b4d2d830 | gate: PASS

## 변경 요약

벤치 세션의 수명과 안전 관문, 저장본에서 여는 벤치·DUT 편집, 무장·허가 발급·안전 요청·닫기, 장비 없는 첫 실행을 제품 경로에 연결했다. Win32 시리얼·HID와 후보 조회, SLCAN, 기술 파일 7종 및 데모를 메모리·각본·루프백 상대로 검증했다. 장비 없이 닫을 수 있는 수용과 소유자가 확인할 항목은 다음과 같다.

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
| `hid_declarations_pin_both_layouts_before_any_report_is_opened`, `hand_reports_keep_ids_and_nuls_and_refuse_short_long_or_wrong_id_reports` | 입력·출력 보고서 레이아웃을 교환함, ID·NUL을 자름, 길이가 다르거나 ID가 다른 보고서를 받음. |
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

- 등록부 3.5와 ACC 상태 칸에 판정 75.2의 계약 38 하위 화면 및 46·48·49 확장, 위의 자동/소유자 수용 구분을 반영한다. 설계 7·10장의 안전 키, 열린 벤치의 수명, OS 대화상자 한계, 한 장비 여러 끝점의 범위를 구현과 대조한다.
- 전송 이름 정책에 묶음 C의 추가 제어·장비 메서드와 세션·선택·허가·유휴 관찰의 필드를 대조한다. 표면은 `hbs_wire.md` 29~31절이다. StageEnd 표지 검사 대상은 기존 hbs_plan이다. 전체 gate와 StageEnd gate 및 4단계 검토는 주도 세션 몫이다.

## gate 출력

```text
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

REPORT S47-X 68246e70850c2c8b4bf8505e8f5c47a7b4d2d830 gate=PASS stage=4
