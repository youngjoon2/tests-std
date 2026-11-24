# S47-X 7단계 보고

- rev: 15 | package: S47-X | status: done
- branch: pkg/S47-X | commit: 499ca9d4d84fb9c24916591a08711396f6484f89 | gate: PASS

## 변경 요약

| 꾸러미 | 커밋 | 결과 |
|---|---|---|
| S7-CX · S7-N1 · S7-N2 | 8208bbab · 05fe809f · d134b8c2 | 실행 기록, 보관한 입력과 판정에서 CI용 JUnit과 CSV를 만든다. CLI는 표준 출력으로 UTF-8 바이트를 보낸다. |
| S7-L · S7-GP | 9ef49e28 · 38271668 | 옛 문서 19개와 작업공간 제외 행을 제거했다. 실제 조립을 사용하는 창 없는 성능 예제가 R1~R5를 측정한다. |
| S7-G-LANG · S7-N-LANG | 4df7aa94 · c108e684 · 3c3d81c9 · 416de225 | 주 창·설정·패널·대화·진단과 CLI의 영어·한국어를 연결했다. 기본값은 영어다. 단위 제안·프로필·자료의 범위는 진단 생산자가 알고 있는 값으로 표시한다. |
| S7-N-KNOW | a45e9f0f | 지식 응답의 오류 발췌는 wire에서 작성한다. 실제 협상·페이지 요청을 손으로 쓴 기준에 대조했다. |
| S7-DEBUG | 33a7db1d | 정지 요청 승인과 엔진 상태를 구분하고, 완료 기록에서 제어 상실의 원인을 복원한다. 아래 89절에 원기록과 시험을 적었다. |
| S7-AUTHOR-E2E | ddb8fe55 | 빈 프로젝트에서 작성해 저장한 테스트를 예제 DUT로 시뮬레이션하고 기록의 입력 사본까지 대조했다. |
| S7-C-CSV · S7-N-CSV · S7-G-CSV | fe4ae532 · 39178f05 · c5536398 | 팩이 선언한 여섯 열 형식을 읽어 두 방향으로 변환한다. 문서 탭·키보드·팔레트·경로 대화상자에서 읽기 전용 보기와 파일 가져오기·내보내기를 제공한다. |
| S7-G-UX90 | daf8208b | 벤치 안전 단추를 첫 자리에 고정하고 작성·검토·메뉴 알림 및 자원 구간 표시를 고쳤다. 판정 90의 시험을 아래에 적었다. |
| S7-D · S7-END | 2e27aab1 · 499ca9d4 | 사용자 명세 `docs/spec/scenario-and-export.md`가 작성·실행·두 종류의 내보내기·실장비 확인을 연결한다. CLI 계약에서 이 문서로 갈 수 있다. |

## 수용 기준별 근거

| 수용 | 확인한 시험·자료와 잡는 변이 | 상태 |
|---|---|---|
| ACC-7.1 | `pre-pivot` 원천과 6단계에서 옮긴 세 크레이트의 위치를 대조했다. `git ls-files legacy` 결과가 비고 실제 폴더가 없다. 이름 정책에서 88.5가 지정한 두 CSV 헤더만 제외했다. | 가지의 정리 완료. 원격 태그와 tools의 옛 경로 예외는 주도 세션의 병합 점검이다. |
| ACC-7.2 | `completed_simulation_without_judging_lines_is_skipped_and_preserves_zero_checks`, `every_bench_verdict_keeps_source_checks_reason_and_reported_capability`, `record_failures_are_run_level_and_raw_values_are_never_sanitized_into_another_title`가 판정 여덟 가지·미완·연습·XML 문자·CSV 인용을 손 바이트와 대조한다. `export_uses_only_the_named_record_and_writes_exact_bytes_to_stdout`은 실제 hbs.exe의 기본·영어·한국어 JUnit과 CSV 바이트가 같고, 입력 사본 누락·해시 불일치·없는 폴더·틀린 형식에서 stdout이 비며 종료 코드가 2임을 검증한다. `sample_reports_all_views_and_each_latency_boundary`는 모든 측정 항목과 표본·분위수 칸을 검사한다. | 자동 시험과 사용 문서 완료. 병합 후 release 측정 필요. |
| ACC-7.3 | 읽기 전용 탐침, 시리얼·HID, 장비별 기술 파일·SLCAN, DUT 분리 후 첫 동작, OVP/OCP 되읽기, 디버거, 만료 허가 거부를 능력마다 가린 보고와 대조한다. | 소유자 확인 필요(장비 없음). |
| ACC-7.4 | 묶음 A~D 및 실행 기록 핵심의 공개 안정 선언은 장비 능력별 가린 탐침 보고와 소유자 확인이 있어야 한다. | S7-PS는 주도 세션 몫. 공개 선언 대기. |
| ACC-7.5 | `choosing_language_updates_both_open_windows_without_translating_the_query`와 열린 대화의 선택·취소·초점 시험이 두 창 및 사용자 입력을 다룬다. `console_language_selects_usage_and_preserves_argument_text`는 기본 영어·명시한 양쪽 언어와 잘못된 선택을 실제 CLI에서 대조했다. `check_shows_the_corpus_findings_in_the_words_of_boot_messages`는 같은 파일에서 손으로 쓴 한·영 열 건과 줄·칸, 타입·단위·프로필명, 제안을 확인했다. `a_parsed_finding_keeps_its_range_and_changes_its_explanation`은 원문 표시와 지적 범위를 확인한다. | 위 자동 경로 완료. 실물 글꼴·초점·조합과 전체 화면은 소유자 확인 필요. |
| ACC-7.6 | `keyboard_authoring_from_empty_project_matches_the_handwritten_scenario`가 구조 삽입과 등록부에서 고른 세 동작, 타입 있는 값, 한 단계 되돌리기와 저장을 검사한다. 이어 같은 테스트 파일을 F4로 실제 hbs.exe에서 시뮬레이션하고 기록된 입력 사본과 손 바이트, 시뮬레이션 원천·판정 없음·검사 0·종료 코드 0을 대조한다. | 자동 완료. 실물 두 언어 작성 확인은 소유자 몫. |
| ACC-7.7 | `hand_pair_and_planner_agree_in_both_directions`, `a_typed_action_uses_only_its_declared_role_verb_and_parameter_keys`, `received_events_share_the_maximum_window_and_preserve_evidence_order`로 양방향 손 짝, 직접 대기와 공유 창, 역할·인자·끝 관측이 계획에서 보존되는지 본다. `refuses_every_unrepresentable_line_and_retains_the_original_spelling`과 인용 속성 시험이 혼합 시간·정리·충돌·미해결·인용 줄의 누락을 잡는다. `only_a_listed_csv_map_contributes_verified_bytes_and_aliases_to_the_registry`는 선택된 팩의 파일 해시를 확인한다. `formats_switch_without_editing_and_both_file_dialogs_use_the_same_conversion`은 양방향 보기, 실제 파일의 BOM·줄끝·바이트, 편집판·저장본·되돌리기, 취소·변환 오류·기존 대상 보존, 영·한 거부 사유 및 실행 요청 0건을 확인했다. `destination_created_after_the_initial_comparison_survives_publication`은 검사 후 다른 작성자가 만든 파일을 보존하는지 검사한다. | 자동 완료. 실제 Windows 파일 대화와 두 보기 표시는 소유자 확인 필요. |

### 세부 시험이 잡는 변이

| 시험 | 실패해야 하는 변경 |
|---|---|
| `quoted_csv_and_parameter_values_cross_both_quoting_layers` | CSV 셀과 Params의 인용을 한 번만 풀어 세미콜론·등호 문자를 잃거나 빈 값·0·false를 합친다. |
| `quoted_newlines_are_data_and_malformed_records_keep_their_positions` | 인용된 줄바꿈을 새 행으로 세어 잘못된 행과 뒤 행의 위치가 옮겨간다. |
| `old_time_header_is_accepted_alone_and_invalid_rows_keep_their_source_numbers` | 두 시간 열을 같이 받거나 음수·범위 밖 시간과 필수 칸 누락을 허용한다. |
| `quoting_params_inside_csv_recovers_each_character` | 이중 인용·한글·구분자·CR/LF가 섞인 값을 인용하고 다시 읽을 때 한 문자라도 바뀐다. |
| `switching_an_open_modal_keeps_focus_and_the_cancel_answer` | 대화 중 언어 전환으로 초점이 처음 선택으로 재설정되거나 Esc로 내보내는 답이 달라진다. |
| `console_and_record_render_a_retained_cause_in_their_own_languages` | 선택 언어에 따라 콘솔 원인에 든 원문이 손상되거나 같은 오류의 제어 RPC 종류·기계용 사유 코드가 달라진다. |
| `handshake_boundaries_negotiation_schemas_and_page_end_match_the_hand_transcript` | 서버가 응답을 바꾸면 협상·도구 스키마의 기대값도 같이 바뀌거나 마지막 쪽을 잘못 넘긴다. 손으로 정한 응답·요청과 대조한다. |

## 설계 결정과 이유

- OD-7.1~7.4와 85.3을 적용했다. 실행 기록 내보내기는 기존 실행 폴더 하나를 읽고 stdout으로 쓴다. 파일 식별자는 검증한 당시 입력에서 가져오며, 엔진 오류·판정 없음·행 검사를 구분한다. CSV 인용 작성기는 이 저장소에서 작성했다.
- OD-7.5~7.13의 문서 언어, 측정, 탐침, 공개 선언과 병합 분담은 `plan-7.md`를 따른다. 7단계에 새 외부 크레이트나 런타임 측정 설정을 추가하지 않았다.
- OD-7.14~7.16을 적용했다. `csv-map.toml`은 매니페스트가 고른 파일에 포함되어야 한다. std 0.5.0의 Wait·WaitTime과 장비 팩의 명시적 선언만 해석한다. 사건은 공유 창 전체에서, 상태는 창의 끝에서 본다. 비교 허용 오차가 있는 물리량 등호는 정확한 단일 값과 의미가 다르므로, 정확한 양은 같은 양 끝의 포함 범위로 변환한다.
- 순수 변환기가 양방향을 맡는다. 변환한 스냅샷을 보는 동안 사용자의 원문과 편집 이력을 유지한다. 새 파일은 동기화한 임시 파일을 대상 이름에 게시할 때도 기존 파일을 보존한다.
- OD-7.17의 오류 발췌·협상·쪽 경계는 `handshake_boundaries_negotiation_schemas_and_page_end_match_the_hand_transcript` 등에서 확인했다. 정책 이름 셋은 아래 병합 요청에 적었다.

## 판정 89절의 실패 원인

주도 세션이 보관한 실패 회차의 실행 기록에서 사건 4·7·10·14·18은 정지다. 사건 6은 6행 그룹 진입, 17은 그룹 정상 이탈이다. 사건 19에서 호출자 7행에 heartbeat_expired로 제어 상실이 기록됐다. 21~26에서 두 역할의 안전 명령과 되읽기, 끝 상태가 있다. 중단점 목록은 디버그 시작 요청 자체에 들어간다. 실패 지점은 여러 위치를 기다리는 시험의 공용 단언이어서 그 줄만으로 첫 정지 여부를 알 수 없다.

Station은 500 ms 주기로 심박을 보내고 자식 엔진은 실시간 3초 동안 심박이 없으면 제어 상실을 기록한다. 실패 기록에는 마지막 심박 이후 어느 스레드가 얼마나 지연됐는지까지는 없다. 이전 시험은 정지·재개를 반복하면서 시험 타이머의 전진을 정지 사건과 연결하지 않았다. 실행 모델은 엔진이 보낸 StopRequested 상태도 사용자가 요청한 정지 승인처럼 처리해 최종 원인을 Stopped로 보였다.

S7-DEBUG는 정지 RPC의 승인과 엔진 상태를 구분하고, 완료 기록에 control_lost가 있으면 기록된 사유로 종료 상태를 낸다. 정상 그룹 시험 breakpoint_step_into_a_group_then_stop_writes_the_actual_final_frame은 관찰한 정지마다 심박 주기만큼 시험 시계를 전진시키며 실제 그룹 위치와 마지막 프레임을 검사한다. losing_control_at_a_breakpoint_preserves_the_recorded_cause는 첫 정지 뒤 시험의 심박 송신만 중단한다. 자식 엔진이 스스로 만료시킨 기록과 모델 원인이 일치하는지 검사한다. stage_five 집중 실행에서 5개 모두 통과했고, 커밋 33a7db1dffc484d4b9acf2f7d993013902c3160e의 핵심 gate에서도 통과했다.

단계 끝 재검증에서 `run::stage_five`의 다섯 시험을 다섯 번 연속 실행했다. 각 회차 5/5가 통과했다.

## 판정 90의 설명서 대조

| 항목 | 바뀐 동작과 확인한 시험 |
|---|---|
| 90.1 안전 상태로 | 연결된 동안 안전 단추가 상태 표시줄의 첫 고정 항목이다. 가로 스크롤은 그 오른쪽에서 시작한다. `the_connected_safety_button_stays_before_the_scrolling_status_items`가 창 너비 400에서 연결 전·연결 중·해제를 확인하고, 잘린 영역 단추로 초점을 옮겨 실제 스크롤이 생겨도 안전 단추의 좌표가 같은지 검사한다. |
| 90.2 내부 표기 | 작성 대기·문서 편집·검토 거절·사본 회수·첨부 선택은 각 오류의 원천이 제공하는 필드로 두 언어의 설명을 만든다. `a_pending_command_reissues_one_form_after_the_selected_analysis_is_published`는 분석 대기 중 실제 구조 편집 명령을 실행하고 알림 ‘찾는 중’이 언어 전환 뒤 ‘Searching’으로 바뀌는지 확인한다. `copy_notes_show_the_path_zero_length_and_each_failure_in_both_languages`는 경로, 0바이트, 회수·준비 오류, UTF-8 발췌와 보호 키를 확인한다. `a_refused_review_edit_retains_the_two_source_ranges_in_each_language`는 겹치는 두 바이트 범위를, `attachment_input_and_list_refusals_keep_their_cause_in_both_languages`는 입력 거부와 항목 번호를 확인한다. |
| 90.3 언어 혼용 | 메뉴 항목·명령 제목·고정 거절 이유와 대화 알림에 두 언어의 글을 보관한다. 사용자 이름, 파일명, 장비·OS가 보낸 오류 원문은 그대로 표시한다. `the_save_menu_refusal_uses_one_language_and_changes_with_the_open_window`가 기본 영어에서 메뉴로 저장을 눌러 `Save: Unavailable (No open document tab)`를 확인하고, 한국어로 바뀐 기존 알림과 새 거절을 모두 `저장: 쓸 수 없음(열린 문서 탭 없음)`과 대조한다. |
| 90.3 대화 입력 | `a_full_or_closed_conversation_keeps_its_own_reason_in_both_languages`는 실제 입력 통로를 채운 뒤 수신부를 닫고, 두 상태의 서로 다른 영·한 거절 이유를 대조한다. |
| 90.4 자원 구간 | 타임라인 표에는 화면에 쓸 글자를 보관하고, 명세 대조 시험에서 마크다운 인용을 해석한다. `million_repeats_and_overlapping_lanes_keep_source_occurrences`는 두 실제 자원 구간의 글이 ‘start부터 stop까지의 자원’으로 시작하고 백틱이 없으며 각 종료 위치가 유지되는지 확인한다. |

## 계획과 달라진 곳

판정 85에 따라 S7-CX는 6단계 병합에 들어갔고 6단계 정적 지식 계산·마감을 먼저 끝냈다. 판정 87~89에 따라 지식 통로, 테스트 CSV와 간헐 디버그 회귀 행을 추가했다. 판정 90의 설명서 대조 네 건은 S7-D 뒤, S7-END 앞에서 고쳤다. 영어판에서 분석기의 한국어 원문이 노출되던 문제는 진단 발생 지점에서 언어별 인자를 보존하도록 보완했다.

S7-N2의 gate 중 safety_requested_while_arming_cancels_the_device_exchange_before_safing에서 무장 요청 3과 안전 요청 4의 응답이 4·3 순서로 도착해 시험 클라이언트의 순서 단언이 실패했다. 이 회차의 안전 시험은 두 요청을 동시에 보내므로 요청 ID로 응답을 수집하도록 고쳤다. 무장 중단 이유, MakingSafe 알림, 확인되지 않은 채널 및 이후 권한 거부를 각각 검증했다. 집중 재실행과 커밋의 핵심 gate에서 통과했다.

## 개발 측정

커밋 `daf8208b`의 창 없는 GPUI 시험 플랫폼, 디버그 빌드, 1280×800·1120×720에서 측정했다. 문서는 10,000줄·153,896바이트, CSV에는 4,999개 슬롯이 있다. 표의 시간은 ms 단위다. R4는 시작과 열기의 단일 표본이다.

| 항목 | n | 중앙값 | p95 | p99 | 최대 |
|---|---:|---:|---:|---:|---:|
| ACC-7.7 CSV to HBT | 24 | 32.047 | 35.666 | 36.780 | 36.780 |
| ACC-7.7 HBT to CSV | 24 | 53.526 | 60.272 | 62.065 | 62.065 |
| ACC-7.7 converted HBT view | 24 | 43.158 | 48.534 | 50.048 | 50.048 |
| ACC-7.7 original CSV view | 24 | 42.212 | 46.584 | 47.086 | 47.086 |
| R1 diagram scroll | 24 | 12.108 | 15.223 | 15.273 | 15.273 |
| R1 source scroll | 24 | 9.647 | 12.878 | 13.146 | 13.146 |
| R1 step cards scroll | 24 | 13.740 | 17.821 | 19.374 | 19.374 |
| R2 Korean composition to submitted frame | 24 | 25.288 | 28.347 | 28.354 | 28.354 |
| R2 key to submitted frame | 24 | 23.970 | 28.268 | 35.366 | 35.366 |
| R3 edit to current plan | 24 | 263.315 | 280.728 | 284.716 | 284.716 |
| R4 open to current parsed and planned document | 1 | 194.602 | 194.602 | 194.602 | 194.602 |
| R4 start to first submitted studio frame | 1 | 57.558 | 57.558 | 57.558 | 57.558 |
| R5 resize and submit frame | 72 | 24.302 | 31.142 | 34.993 | 34.993 |

개발 빌드에서 품질 규칙 1.2의 목표를 초과한 항목은 R1 diagram scroll, R1 source scroll, R1 step cards scroll, R2 Korean composition to submitted frame, R2 key to submitted frame, R3 edit to current plan, R4 open to current parsed and planned document, R5 resize and submit frame이다. 첫 프레임 제출은 57.558 ms였다. release의 같은 예제와 실제 GPU·IME 관찰이 남아 있다.

## gate 출력

```text
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것

- 이름 붙은 한계. 공유 창의 시작과 장비 응답·수신 증거의 순서를 두 형식에서 보전할 수 없는 슬롯은 줄별로 거부한다. 정의되지 않은 명령과 검증 수준은 해당 원문·미해결 또는 모르는 값으로 보인다. 일부 기능의 표시는 팩·장비·OS가 내준 원문을 그대로 사용한다.
- 프로세스 경계. 실행 기록 내보내기는 실제 hbs.exe, 구조 작성은 실제 hbs.exe와 시뮬레이터, ACP·지식 채널은 각본 상대와 실제 stdio를 사용했다. 실제 에이전트 로그인·MCP 상속과 실장비 드라이버의 검증·실물 디버거는 확인하지 않았다. 앞 단계의 프로토콜별 근거와 한계는 `report-4.md`, `report-5.md`, `report-6.md`에 있다.
- 소유자 화면 확인표. 벤치를 연결한 좁은 창에서 상태줄의 왼쪽 안전 단추와 키보드 초점을 확인한다. 주 창과 설정 창을 연 채 양쪽 언어로 전환한다. 대화·검토·문제·기록의 상태·시계·원천, 글꼴·키보드 초점·한국어 IME 조합, 명령을 타이핑하지 않는 작성·저장·실행, 형식 띠와 Ctrl+Alt+V, CSV 원문과 두 변환 보기, 원본의 긴 줄·거부 목록, 가져오기/내보내기 경로 선택·취소·기존 파일 보존을 확인한다.
- 실장비 확인은 ACC-7.3, 공개 선언은 ACC-7.4의 상태를 따른다. 표준 팩과 한글 글꼴의 라이선스 확인 시점은 공개 전이다.

## 의존성과 lock 변경

hbs_runs는 기존 시험 의존성이던 futures를 일반 의존성으로 사용한다. 정지 승인과 완료 사건의 순서가 바뀌어도 호출자와 실행 모델에 결과를 전달하기 위해서다. 이 변경으로 Cargo.lock에 추가된 외부 패키지는 없다. std 팩 0.5.0의 구성과 알려진 다이제스트를 함께 갱신했다. 외부 구현을 복사하지 않았다.

## 리드에게 요청

1. 병합 때 전체 gate와 단계 끝 정책으로 확인한다. 원격 `pre-pivot`, tools의 옛 경로 예외, `stageEndCrates`의 남은 빈 예외, 인터페이스 등록부·수용 상태 칸을 점검한다. 가지의 제품 Rust에는 `NotInThisStage`가 없다.
2. 87.4의 `excerpt`, `offset`, `tools`를 main의 전송 키 목록에서 정리한다. 88절의 UI-16·ACC-7.7, ADR 0038의 설계 참조와 사용자 설명서에 문서·증거를 연결한다. 화면 명령은 Switch test format / 테스트 형식 전환, Import test file / 테스트 파일 가져오기, Export test file / 테스트 파일 내보내기다.
3. 병합 후 release 측정과 Windows 화면·실장비 확인을 기록한다. ACP/지식 통로의 실물 확인, 가린 탐침 보고와 공개 선언은 해당 담당자가 수행한다.

REPORT S47-X 499ca9d4d84fb9c24916591a08711396f6484f89 gate=PASS stage=7
