# S47-X 7단계 보고

- rev: 15 | package: S47-X | status: done
- branch: pkg/S47-X | commit: da5876211bf722f7c5c5f6ad0d660564f138a34a | gate: PASS

## 변경 요약

### 7단계 수정 결과

검토 기준은 499ca9d4이며 판정 91절에 따라 상태 시간선(A-F4), 주요 지적, 경미 지적 순으로 커밋했다. 각 커밋 앞에서 범위 핵심 gate를 통과했다.

| 지적 | 처리와 검증 근거 |
|---|---|
| A-F4 | 고침. 한 TC에서 얻은 상태 쌍은 그 TC 안에서 명시적으로 놓아야 한다. 범위 끝 자동 해제와 TC 사이의 인계를 각각 역방향·정방향에서 줄별로 거부한다. 중간에 거부되면 대상 파일을 게시하지 않는다. 첫 커밋 d419cdb9. |
| A-F1 | 고침. 표준 여섯 열과 슬롯 시간은 두 인계 편에 근거를 적었다. Timeout, 셀 둘레의 모호한 공백, 번호 0·앞자리 0, 인용 속 물리 줄바꿈에는 확인된 동작이 없어 해당 줄을 거부한다. |
| A-F2 | 고침. 수준 관측의 창 끝 값과 창 안의 한 번 일치가 다른 판정을 내는 시뮬레이션 입력을 시험했다. 끝 값 관측의 동등한 HBT가 없는 줄은 거부한다. |
| A-F3 | 고침. 같은 사건 한 건을 기대 둘이 볼 때 HBT 엔진 판정과 CSV의 소비 규칙이 다르다. 두 방향 변환에서 그 슬롯을 거부한다. |
| A-F5 | 고침. observe와 매개변수·역할, 대기 및 물리량 비교 꼴, 키별 omit를 CSV 계약에 적었다. 팩이 생략을 선언한 인자만 생략으로 옮기고 혼합 슬롯의 한계를 명시했다. |
| A-F6 | 고침. 손으로 쓴 두 형식의 네 슬롯에서 실제 계획의 동작·대기·관측 순서와 시간을 별도 기댓값에 대조한다. 생략·빈 글·정수 0·false가 변환 중 합쳐지거나 풀리지 않은 명령의 표시 문구가 달라지면 실패한다. |
| A-F7 | 고침. 버전·사용 역할·테스트·단계·관측 창의 끝 주석을 담을 CSV 셀이 없으면 물리 줄과 원문을 거부 목록에 남긴다. |
| A-F8 | 고침. 파서와 팩의 오류 생산자가 두 언어 이유와 원문을 함께 낸다. 변환 거부와 읽기 전용의 새 낱말은 아래 리드 요청에 적었다. |
| A-F9 | 고침. 제품 std 0.5.0의 여덟 원본·지문·손 기준 위치를 파일 계약에 맞추고 읽는 곳이 없어진 4단계 지문 파일을 제거했다. |
| B-F1 | 고침. 세 미확인 끝 상태, refused, 무장 거부, 결함과 no_tests의 실행 단위 행과 이유 철자를 시험한다. 무장·끝 상태가 든 손 벤치 기록을 실제 CLI로 읽어 JUnit·CSV 기준 바이트와 대조한다. |
| B-F2 | 고침. 하나의 test에 id 둘인 손 입력에서 두 형식 모두 AmbiguousId와 해당 줄을 요구한다. 첫 id만 고르면 실패한다. |
| B-F3 | 고침. 사용자 제목의 단독 CR·LF를 CSV가 각각 인용하고 JUnit이 속성으로 이스케이프하는지 보며 XML의 양쪽 꺾쇠도 손 바이트에 대조한다. |
| B-F4 | 고침. 호출자의 현재 폴더와 기록의 부모를 나누고 형제 기록을 두었다. 이름 붙인 폴더의 부모에서 보관 입력을 찾고 선택한 기록의 기준 바이트를 내야 한다. |
| B-F5 | 고침. 동기화한 임시 파일을 하드 링크로 게시할 때 경쟁자가 만든 대상이 보존된다. 비교 시점의 ChangedOnDisk와 게시 시점의 AlreadyExists를 계약에서 구별하고 두 경우 모두 대상 파일이 있다는 사실을 선택한 언어로 표시한다. |
| B-F6 | 고침. 기록·CLI의 미제공 기능 표에서 완료된 두 내보내기 행을 뺐다. |
| B-F7 | 고침. run의 여러 테스트 인자 규칙과 export의 폴더 하나 규칙을 각각 해당 파서의 문서 주석에 붙였다. |
| C-F1 | 고침. 벤치 상태와 닫기 검토에서 채널·안전 확인 근거를 언어별로 조립한다. 언어 전환 때 이미 읽은 스냅샷도 다시 표시한다. |
| C-F2 | 고침. 실행·결과·중단점·벤치 폼·DUT 오류·CSV 입력과 팩 진단에서 화면 언어를 선택한다. 셸 오류 알림과 실행 제어 사건은 양쪽 글을 보관한다. 기본·en·ko 실제 엔진의 화면용 stderr와 언어 독립 stdout을 대조했다. 조립의 단일 언어 알림으로 Display를 직접 넘기는 회귀를 소스 시험이 검사한다. |
| C-F3 | 고침. 모르는 값, 실행의 끝, 엔진 응답 대기, 디버그 조작의 글은 선언한 상태 쌍을 읽는다. 모르는 값의 원문 철자를 양 언어에서 보존한다. |
| C-F4 | 고침. 팩·CSV 및 드라이버 기술 파일의 진단과 대화·시나리오 화면은 원인·위치·원문을 선택한 언어로 낸다. 제어 상태의 내부 Rust 표기를 장비의 관찰 사실로 그리지 않는다. |
| C-F5 | 고침. 창 없는 조립 시험이 실제 형식 보기에 그린 변환 글, 각 거부 줄·원문과 읽기 전용 표지를 두 언어로 읽는다. 두 방향 전환 뒤에도 원본 바이트를 확인한다. |
| C-F6 | 고침. ux 7.1 키 표의 Ctrl+Alt+V를 실제 바인딩의 상수와 대조한다. 표에서 키를 빼거나 바꾸면 실패한다. |
| C-F7 | 고침. 첨부 선택기의 실제 입력 사건, 각본 상대의 사본 회수와 검토 거절을 지나서 화면에 가는 양 언어 문구를 대조한다. |
| C-F8 | 고침. 한국어 거부의 괄호 간격, 시스템 상태 행의 번호, 원문 줄끝 표지, 빈 문서 언어 전환을 고쳤다. |
| D-F1 | 고침. 엔진이 독립적으로 StopRequested를 낸 재생은 정지 승인이 없어 Finished로 끝난다. 승인과 독립인 기록의 제어 상실이 있으면 그 원인을 보인다. |
| D-F2 | 고침. RunOutcome::message_in이 끝남·정지 완료·제어 상실의 선언 쌍과 기록에서 확인된 철자를 사용한다. 기록 폴더 없는 결과와 일반 종료의 표시에서도 현재 언어가 적용된다. |
| D-F3 | 고침. 실제 자식 디버그 시험은 실행 상태 사건에서 시험 심박 시계를 전진시킨다. 첫 중단점·조작 사이·정지 이후를 포함한다. park와 가상 시간, 남은 실시간 3초 한계는 계약과 아래 보고에 적었다. |
| D-F4 | 고침. 정지 응답 대기 중 같은 실행의 디버그 조작은 StopAlreadyRequested로 거부한다. 재생 시험에서 실제 요청 함수를 호출한다. |
| D-F5 | 고침. 잘린 JSON·중복 키·잘못된 봉투의 손 입력 세 줄을 서버로 보내서 오류 코드와 excerpt 바이트가 든 손 응답 전체를 대조한다. |
| D-F6 | 고침. runs 계약 36에 정지 승인 여부, ControlLost의 우선순위와 RunOutcome의 언어 선택을 적었다. 동시 벤치 응답은 요청 id로 대응한다. |
| E-F1 | 고침. 대응표가 잘못되면 팩·파일명·진단 범위·원문이 레지스트리 문제로 남고 팩 보기와 문제 목록에서 읽힌다. 계약은 필드·생략 의미·오류와 조회 API를 명시한다. |
| E-F2 | 고침. 10회 예열, 반복 항목별 200표본, 빌드 종류와 부하 통제 조건을 출력한다. 세 보기의 키·스크롤·선택 표시와 검사·계획·다이어그램·단계 카드의 새 문서 판 반영을 따로 측정했다. |
| E-F3 | 고침. 한국어 기준 시험이 자기 언어를 명시하고 기본·명시 영어·한국어는 실제 별도 CLI 프로세스에서 대조한다. |
| E-F4 | 고침. 파일 종류, 제품 팩, 새 파일 게시, CLI 명령 목록 및 메시지 표의 영어 열과 설정 언어 선택을 현재 계약으로 맞췄다. |
| E-F5 | 고침. catalog, plan, workspace, files, cli, schema, testkit의 공개 타입·함수·필드와 불변식을 각 계약에 적었다. |
| E-F6 | 고침. CSV 셀·Params·시간·대응표 TOML의 진단은 생산자의 두 언어 설명과 파일 원문을 보관한다. 오류를 Rust Debug로 쓰면 화면·진단 시험이 실패한다. |
| E-F7 | 고침. 새 시험의 변이, release 측정 명령, 설계 변경이 필요한 두 위치 및 소유자 확인을 아래에 적었다. |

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

수정 회차의 시험과 잡는 변이는 위 지적별 표에 적었다. `presentation_words_in_either_language_are_outside_diagnostic_identity`는 사람용 글·번역만 달라진 진단의 동일성이 달라지는 변이를 잡는다. 진단 ID와 범위가 같아도 원문·번역이 사라지는 문제는 표시 시험이 따로 확인한다.

| 수용 | 확인한 시험·자료와 잡는 변이 | 상태 |
|---|---|---|
| ACC-7.1 | `pre-pivot` 원천과 6단계에서 옮긴 세 크레이트의 위치를 대조했다. `git ls-files legacy` 결과가 비고 실제 폴더가 없다. 이름 정책에서 88.5가 지정한 두 CSV 헤더만 제외했다. | 가지의 정리 완료. 원격 태그와 tools의 옛 경로 예외는 주도 세션의 병합 점검이다. |
| ACC-7.2 | `completed_simulation_without_judging_lines_is_skipped_and_preserves_zero_checks`, `every_bench_verdict_keeps_source_checks_reason_and_reported_capability`, `record_failures_are_run_level_and_raw_values_are_never_sanitized_into_another_title`가 판정 여덟 가지·미완·연습·XML 문자·CSV 인용을 손 바이트와 대조한다. `export_uses_only_the_named_record_and_writes_exact_bytes_to_stdout`은 실제 hbs.exe의 기본·영어·한국어 JUnit과 CSV 바이트가 같고, 입력 사본 누락·해시 불일치·없는 폴더·틀린 형식에서 stdout이 비며 종료 코드가 2임을 검증한다. `sample_reports_all_views_and_each_latency_boundary`는 모든 측정 항목과 표본·분위수 칸을 검사한다. | 자동 시험과 사용 문서 완료. 병합 후 release 측정 필요. |
| ACC-7.3 | 읽기 전용 탐침, 시리얼·HID, 장비별 기술 파일·SLCAN, DUT 분리 후 첫 동작, OVP/OCP 되읽기, 디버거, 만료 허가 거부를 능력마다 가린 보고와 대조한다. | 소유자 확인 필요(장비 없음). |
| ACC-7.4 | 묶음 A~D 및 실행 기록 핵심의 공개 안정 선언은 장비 능력별 가린 탐침 보고와 소유자 확인이 있어야 한다. | S7-PS는 주도 세션 몫. 공개 선언 대기. |
| ACC-7.5 | `choosing_language_updates_both_open_windows_without_translating_the_query`와 열린 대화의 선택·취소·초점 시험이 두 창 및 사용자 입력을 다룬다. `console_language_selects_usage_and_preserves_argument_text`는 기본 영어·명시한 양쪽 언어와 잘못된 선택을 실제 CLI에서 대조했다. `check_shows_the_corpus_findings_in_the_words_of_boot_messages`는 같은 파일에서 손으로 쓴 한·영 열 건과 줄·칸, 타입·단위·프로필명, 제안을 확인했다. `a_parsed_finding_keeps_its_range_and_changes_its_explanation`은 원문 표시와 지적 범위를 확인한다. | 위 자동 경로 완료. 실물 글꼴·초점·조합과 전체 화면은 소유자 확인 필요. |
| ACC-7.6 | `keyboard_authoring_from_empty_project_matches_the_handwritten_scenario`가 구조 삽입과 등록부에서 고른 세 동작, 타입 있는 값, 한 단계 되돌리기와 저장을 검사한다. 이어 같은 테스트 파일을 F4로 실제 hbs.exe에서 시뮬레이션하고 기록된 입력 사본과 손 바이트, 시뮬레이션 원천·판정 없음·검사 0·종료 코드 0을 대조한다. | 자동 완료. 실물 두 언어 작성 확인은 소유자 몫. |
| ACC-7.7 | `hand_pair_and_planner_agree_in_both_directions`, `a_typed_action_uses_only_its_declared_role_verb_and_parameter_keys`, `events_that_consume_shared_evidence_cannot_be_converted`로 양방향 손 짝, 직접 대기, 역할·인자, 단일 수신 창과 소비 증거가 겹치는 줄의 거부를 확인한다. `refuses_every_unrepresentable_line_and_retains_the_original_spelling`과 인용 속성 시험이 혼합 시간·정리·충돌·미해결·인용 줄의 누락을 잡는다. `only_a_listed_csv_map_contributes_verified_bytes_and_aliases_to_the_registry`는 선택된 팩의 파일 해시를 확인한다. `formats_switch_without_editing_and_both_file_dialogs_use_the_same_conversion`은 양방향 보기, 실제 파일의 BOM·줄끝·바이트, 편집판·저장본·되돌리기, 취소·변환 오류·기존 대상 보존, 영·한 거부 사유 및 실행 요청 0건을 확인했다. `destination_created_after_the_initial_comparison_survives_publication`은 검사 후 다른 작성자가 만든 파일을 보존하는지 검사한다. | 자동 완료. 실제 Windows 파일 대화와 두 보기 표시는 소유자 확인 필요. |

### 수정 회차에 추가하거나 이름을 바꾼 시험

| 시험 | 실패해야 하는 변경 |
|---|---|
| `engine_stderr_uses_the_console_language_while_rpc_replies_match` | 엔진 stderr에서 영어·한국어를 바꾸지 않거나 언어 변경이 기계용 응답까지 바꾼다. |
| `bench_record_arm_and_unconfirmed_end_survive_export_to_both_formats` | 벤치 머리 또는 확인되지 않은 끝 상태가 실제 CLI 내보내기의 실행 판정에서 사라진다. |
| `one_received_item_passes_two_hbt_observers_but_only_one_consuming_csv_expectation` | 같은 수신 한 건으로 소비하는 기대 둘을 모두 충족시켜 두 형식의 판정 차이가 사라진다. |
| `csv_end_sample_and_a_point_window_give_different_verdicts_for_the_same_value` | 창 안에서만 일치한 값을 창 끝에서 일치한 것으로 판단한다. |
| `malformed_lines_have_exact_error_codes_and_original_excerpt_bytes` | 손 대화록의 오류 코드, 원문 발췌, 오류 위치 또는 직렬화한 응답 글자가 달라진다. |
| `multiline_and_malformed_records_keep_their_original_positions` | 여러 물리 줄을 차지한 거부 행 뒤의 줄 번호나 원문을 잃는다. |
| `only_the_documented_time_header_and_unambiguous_spellings_convert` | 확인되지 않은 시간 열·공백·번호를 받거나 줄마다의 거부 근거를 잃는다. |
| `events_that_consume_shared_evidence_cannot_be_converted` | 공유 증거를 소비하는 복수 기대를 변환하거나 표준 단일 기대의 시간을 바꾼다. |
| `hand_action_event_pair_keeps_slot_order_and_omitted_empty_zero_and_false` | 동작·대기·수신의 네 슬롯 중 순서나 시간이 바뀌거나 팩이 허용한 생략을 값으로 바꾼다. |
| `structural_line_comments_have_no_csv_description_cell` | 구조 줄의 주석을 무시하고 성공을 반환하거나 다른 줄에서 거부한다. |
| `confirmed_end_is_clear_and_each_other_run_outcome_has_its_record_spelling` | 끝 상태나 무장·실행 거부·결함·테스트 없음이 같은 값이 되거나 기록 철자가 손상된다. |
| `duplicate_test_ids_fail_both_formats_and_user_characters_follow_each_encoding` | 중복 식별자의 결과를 게시하거나 사용자 지정 제목의 CR·LF·꺾쇠가 출력 형식에서 손상된다. |
| `a_test_case_must_release_each_role_before_its_boundary_in_both_formats` | TC 경계에서 상태 쌍의 명시적 해제 없이 양방향 중 하나가 변환 파일을 게시한다. |
| `an_existing_destination_at_publication_has_the_same_two_language_reason` | 게시 시의 AlreadyExists가 덮어쓰기 오류로 표시되거나 한 언어의 표시에서 원인이 사라진다. |
| `assembly_notices_cannot_discard_the_typed_error_language` | 조립 코드가 한 언어로 확정된 Display 문구만 셸 알림에 전달한다. |

### 세부 시험이 잡는 변이

| 시험 | 실패해야 하는 변경 |
|---|---|
| `quoted_csv_and_parameter_values_cross_both_quoting_layers` | CSV 셀과 Params의 인용을 한 번만 풀어 세미콜론·등호 문자를 잃거나 빈 값·0·false를 합친다. |
| `multiline_and_malformed_records_keep_their_original_positions` | 인용된 줄바꿈을 새 행으로 세어 잘못된 행과 뒤 행의 위치가 옮겨간다. |
| `only_the_documented_time_header_and_unambiguous_spellings_convert` | 두 시간 열을 같이 받거나 음수·범위 밖 시간과 필수 칸 누락을 허용한다. |
| `quoting_params_inside_csv_recovers_each_character` | 이중 인용·한글·구분자·CR/LF가 섞인 값을 인용하고 다시 읽을 때 한 문자라도 바뀐다. |
| `switching_an_open_modal_keeps_focus_and_the_cancel_answer` | 대화 중 언어 전환으로 초점이 처음 선택으로 재설정되거나 Esc로 내보내는 답이 달라진다. |
| `console_and_record_render_a_retained_cause_in_their_own_languages` | 선택 언어에 따라 콘솔 원인에 든 원문이 손상되거나 같은 오류의 제어 RPC 종류·기계용 사유 코드가 달라진다. |
| `handshake_boundaries_negotiation_schemas_and_page_end_match_the_hand_transcript` | 서버가 응답을 바꾸면 협상·도구 스키마의 기대값도 같이 바뀌거나 마지막 쪽을 잘못 넘긴다. 손으로 정한 응답·요청과 대조한다. |

## 설계 결정과 이유

- OD-7.1~7.4와 85.3을 적용했다. 실행 기록 내보내기는 기존 실행 폴더 하나를 읽고 stdout으로 쓴다. 파일 식별자는 검증한 당시 입력에서 가져오며, 엔진 오류·판정 없음·행 검사를 구분한다. CSV 인용 작성기는 이 저장소에서 작성했다.
- OD-7.5~7.13의 문서 언어, 측정, 탐침, 공개 선언과 병합 분담은 `plan-7.md`를 따른다. 7단계에 새 외부 크레이트나 런타임 측정 설정을 추가하지 않았다.
- OD-7.14~7.16을 적용했다. `csv-map.toml`은 매니페스트가 고른 파일에 포함되어야 한다. std 0.5.0의 Wait·WaitTime과 장비 팩의 명시적 선언만 해석한다. CSV의 수신 기대는 증거를 소비하고 수준 관측은 창 끝에서 읽는다. 수정 회차에서는 HBT와 판정이 일치하는 단일 수신만 변환하고, 복수 수신 기대와 창 끝 수준 관측은 거부한다. 비교 허용 오차가 있는 물리량 등호는 정확한 단일 값과 의미가 다르므로, 정확한 양은 같은 양 끝의 포함 범위로 변환한다.
- 순수 변환기가 양방향을 맡는다. 변환한 스냅샷을 보는 동안 사용자의 원문과 편집 이력을 유지한다. 새 파일은 동기화한 임시 파일을 대상 이름에 게시할 때도 기존 파일을 보존한다.
- OD-7.17의 오류 발췌·협상·쪽 경계는 `handshake_boundaries_negotiation_schemas_and_page_end_match_the_hand_transcript` 등에서 확인했다. 정책 이름 셋은 아래 병합 요청에 적었다.

## 판정 89절의 실패 원인

수정 회차에서 확인한 기제는 자식의 실시간 기한과 GPUI 시험 디스패처의 시계 차이다. 자식은 시작과 심박 수신에서만 3초 기한을 새로 잡는다. GPUI 시험 시계는 명시적 전진뿐 아니라 실행기가 park한 시간만큼도 흐른다. 실행·디버그 상태 통지를 받을 때 심박 타이머를 전진시켜 다음 확인 전에 실제 심박이 나가게 했다. 이름 붙은 한계는 시험 스레드 자체가 사건을 처리하지 못한 채 실시간 3초를 넘기는 경우다. 이 경우 자식이 기록한 heartbeat_expired는 실제 제어 상실이다. 최초 실패 기록에는 park 시간과 OS 배정 시간이 따로 없다.

주도 세션이 보관한 실패 회차의 실행 기록에서 사건 4·7·10·14·18은 정지다. 사건 6은 6행 그룹 진입, 17은 그룹 정상 이탈이다. 사건 19에서 호출자 7행에 heartbeat_expired로 제어 상실이 기록됐다. 21~26에서 두 역할의 안전 명령과 되읽기, 끝 상태가 있다. 중단점 목록은 디버그 시작 요청 자체에 들어간다. 실패 지점은 여러 위치를 기다리는 시험의 공용 단언이어서 그 줄만으로 첫 정지 여부를 알 수 없다.

Station은 500 ms 주기로 심박을 보내고 자식 엔진은 실시간 3초 동안 심박이 없으면 제어 상실을 기록한다. 실패 기록에는 마지막 심박 이후 어느 스레드가 얼마나 지연됐는지까지는 없다. 이전 시험은 정지·재개를 반복하면서 시험 타이머의 전진을 정지 사건과 연결하지 않았다. 실행 모델은 엔진이 보낸 StopRequested 상태도 사용자가 요청한 정지 승인처럼 처리해 최종 원인을 Stopped로 보였다.

S7-DEBUG는 정지 RPC의 승인과 엔진 상태를 구분하고, 완료 기록에 control_lost가 있으면 기록된 사유로 종료 상태를 낸다. 정상 그룹 시험 breakpoint_step_into_a_group_then_stop_writes_the_actual_final_frame은 관찰한 정지마다 심박 주기만큼 시험 시계를 전진시키며 실제 그룹 위치와 마지막 프레임을 검사한다. losing_control_at_a_breakpoint_preserves_the_recorded_cause는 첫 정지 뒤 시험의 심박 송신만 중단한다. 자식 엔진이 스스로 만료시킨 기록과 모델 원인이 일치하는지 검사한다. stage_five 집중 실행에서 5개 모두 통과했고, 커밋 33a7db1dffc484d4b9acf2f7d993013902c3160e의 핵심 gate에서도 통과했다.

수정 회차에서 실제 그룹 정지 시험 1건과 각본 상대·첨부·거절·작성 등 stage6 통합 시험 4건을 한 묶음으로 다섯 번 실행해 모두 통과했다. 검토 거절은 같은 사본에 대한 첫 편집을 적용하기 전에 확인했다.

수정 전 단계 끝 재검증에서 `run::stage_five`의 다섯 시험을 다섯 번 연속 실행했다. 각 회차 5/5가 통과했다.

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

### 7단계 수정 회차

수정 커밋 da5876211bf722f7c5c5f6ad0d660564f138a34a의 개발 빌드, debug assertions 켬. GPUI 시험 플랫폼, 원문 10,000줄·153,896바이트와 CSV 4,999슬롯, 1280×800 및 1120×720. 반복 항목은 열 번 예열했다. 이 worktree에서 다른 cargo나 gate를 동시에 돌리지 않았다. 다른 프로세스와 OS 부하는 통제하지 않았으며 CPU 측정은 실제 모니터 제출 지연을 포함하지 않는다. R4는 시작·열기 각각 한 번을 잰 값으로 반복 분포를 뜻하지 않는다. R5는 창 크기 전환 세 번씩을 합쳐 600표본이다. 아래 값의 단위는 ms다.

| 항목 | 표본 | 중앙값 | p95 | p99 | 최댓값 |
|---|---:|---:|---:|---:|---:|
| ACC-7.7 CSV to HBT | 200 | 34.758 | 41.908 | 42.650 | 42.844 |
| ACC-7.7 HBT to CSV | 200 | 56.692 | 66.096 | 69.524 | 70.106 |
| ACC-7.7 converted HBT view | 200 | 41.389 | 47.997 | 49.256 | 51.347 |
| ACC-7.7 original CSV view | 200 | 43.325 | 48.846 | 50.153 | 53.104 |
| R1 diagram keyboard frame | 200 | 15.975 | 17.838 | 18.507 | 18.594 |
| R1 diagram scroll | 200 | 15.988 | 18.728 | 19.305 | 21.025 |
| R1 source keyboard frame | 200 | 11.212 | 14.126 | 14.514 | 14.965 |
| R1 source scroll | 200 | 12.405 | 14.450 | 15.535 | 19.373 |
| R1 step cards keyboard frame | 200 | 15.579 | 17.958 | 18.353 | 21.556 |
| R1 step cards scroll | 200 | 16.523 | 18.642 | 19.451 | 20.260 |
| R2 Korean composition to submitted frame | 200 | 25.333 | 28.885 | 29.390 | 30.294 |
| R2 diagram navigation to frame | 200 | 16.056 | 17.936 | 18.577 | 18.682 |
| R2 key to submitted frame | 200 | 25.783 | 29.533 | 31.538 | 31.684 |
| R2 source navigation to frame | 200 | 11.311 | 14.230 | 14.614 | 15.067 |
| R2 step cards navigation to frame | 200 | 15.654 | 18.030 | 18.423 | 21.630 |
| R3 edit to current check | 200 | 136.833 | 153.383 | 162.562 | 170.804 |
| R3 edit to current diagram | 200 | 279.535 | 305.873 | 316.598 | 339.249 |
| R3 edit to current plan | 200 | 136.833 | 153.383 | 162.562 | 170.804 |
| R3 edit to current step cards | 200 | 277.309 | 304.557 | 313.353 | 339.188 |
| R4 open to current parsed and planned document | 1 | 205.218 | 205.218 | 205.218 | 205.218 |
| R4 start to first submitted studio frame | 1 | 55.553 | 55.553 | 55.553 | 55.553 |
| R5 resize and submit frame | 600 | 29.555 | 36.810 | 37.982 | 38.807 |

이 개발 측정에서 품질 규칙 1.2의 목표를 넘은 항목은 R1 diagram keyboard frame, R1 diagram scroll, R1 source keyboard frame, R1 source scroll, R1 step cards keyboard frame, R1 step cards scroll, R2 Korean composition to submitted frame, R2 diagram navigation to frame, R2 key to submitted frame, R2 step cards navigation to frame, R3 edit to current check, R3 edit to current diagram, R3 edit to current plan, R3 edit to current step cards, R4 open to current parsed and planned document, R5 resize and submit frame이다. R1·R5는 p95와 p99, R2·R3는 관측한 최댓값, R4는 단일 표본을 기준으로 대조했다. 병합 뒤 release에서 같은 예제로 잰다.

### 수정 전의 단계 측정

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

수정 회차 핵심 gate의 마지막 요약은 다음과 같다. 상태 시간선 d419cdb9, 주요 1ed5f28e, 경미 da587621에서 각각 통과했다.

```text
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것

- 엔진이 반환한 run.not_started의 message 및 usage/load의 detail, 드라이버·어댑터의 오류 detail, 저장 기록의 자유 형식 사유에는 독립적으로 번역할 기계 코드가 없는 값이 있다. 원인 종류가 선언된 경우 그 뜻을 화면 언어로 먼저 표시하고 엔진·기록의 원문을 따로 보였다. OS의 오류 문구와 사용자·팩이 쓴 값은 원래 언어로 남는다.

- 이름 붙은 한계. 공유 창의 시작과 장비 응답·수신 증거의 순서를 두 형식에서 보전할 수 없는 슬롯은 줄별로 거부한다. 정의되지 않은 명령과 검증 수준은 해당 원문·미해결 또는 모르는 값으로 보인다. 일부 기능의 표시는 팩·장비·OS가 내준 원문을 그대로 사용한다.
- 프로세스 경계. 실행 기록 내보내기는 실제 hbs.exe, 구조 작성은 실제 hbs.exe와 시뮬레이터, ACP·지식 채널은 각본 상대와 실제 stdio를 사용했다. 실제 에이전트 로그인·MCP 상속과 실장비 드라이버의 검증·실물 디버거는 확인하지 않았다. 앞 단계의 프로토콜별 근거와 한계는 `report-4.md`, `report-5.md`, `report-6.md`에 있다.
- 소유자 화면 확인표. 벤치를 연결한 좁은 창에서 상태줄의 왼쪽 안전 단추와 키보드 초점을 확인한다. 주 창과 설정 창을 연 채 양쪽 언어로 전환한다. 대화·검토·문제·기록의 상태·시계·원천, 글꼴·키보드 초점·한국어 IME 조합, 명령을 타이핑하지 않는 작성·저장·실행, 형식 띠와 Ctrl+Alt+V, CSV 원문과 두 변환 보기, 원본의 긴 줄·거부 목록, 가져오기/내보내기 경로 선택·취소·기존 파일 보존을 확인한다.
- 실장비 확인은 ACC-7.3, 공개 선언은 ACC-7.4의 상태를 따른다. 표준 팩과 한글 글꼴의 라이선스 확인 시점은 공개 전이다.

## 의존성과 lock 변경

수정 회차는 기존 작업공간의 hbs_schema를 hbs_engine_client와 hbs_station의 직접 의존으로 명시했다. Cargo.lock에는 그 두 내부 간선만 추가됐다. 새 외부 의존이나 차용한 외부 코드는 없다.

hbs_runs는 기존 시험 의존성이던 futures를 일반 의존성으로 사용한다. 정지 승인과 완료 사건의 순서가 바뀌어도 호출자와 실행 모델에 결과를 전달하기 위해서다. 이 변경으로 Cargo.lock에 추가된 외부 패키지는 없다. std 팩 0.5.0의 구성과 알려진 다이제스트를 함께 갱신했다. 외부 구현을 복사하지 않았다.

## 리드에게 요청

- **설계를 고쳐야 할 곳.** 설계 16장 F7.4와 UC-7.2의 내보내기 판정 값은 기록의 기계 철자로 설명해 주기 바란다. UC-7.6의 측정 예제를 hbstudio의 studio_measure로 갱신해 주기 바란다. 병합한 커밋에서 release 측정은 `.\tools\cargo.ps1 run --release -p hbstudio --all-features --example studio_measure`로 실행하고, 200표본과 OS 부하 조건으로 다시 판정한다.
- 전송 목록에는 excerpt, offset, tools를 반영한다. 낱말 목록에는 Control lost / 제어 상실, Recorded fault / 기록된 결함, Read-only / 읽기 전용, Invalid syntax / 형식 오류, Invalid parameters / 매개변수 오류, Conflicting mappings / 대응 충돌, Unrepresentable structure / 표현할 수 없는 구조, Different observation interval / 관측 시각 불일치, Document limit / 문서 한도, Invalid pack declaration / 팩 선언 오류, Choose a format / 형식을 고르세요, Document or registry changed / 문서 또는 레지스트리가 바뀜, Destination already exists / 대상 파일이 이미 있음을 요청한다. 검토에서 말한 파일 한도의 실제 표시 쌍은 Unavailable (input limit) / 쓸 수 없음(입력 한도)이고, 크기·줄·한도 수치를 함께 보인다. Unresolved / 풀리지 않음, Finished / 끝남, Awaiting engine response / 엔진 응답 대기와 Step Over·Step In·Step Out은 기존 선언을 사용한다.
- 판정 91.10의 정책 예외 정리, glossary 소유 문구, 설계 및 사용자 설명서 7단계 판은 주도 세션 몫이다.

1. 병합 때 전체 gate와 단계 끝 정책으로 확인한다. 원격 `pre-pivot`, tools의 옛 경로 예외, `stageEndCrates`의 남은 빈 예외, 인터페이스 등록부·수용 상태 칸을 점검한다. 가지의 제품 Rust에는 `NotInThisStage`가 없다.
2. 87.4의 `excerpt`, `offset`, `tools`를 main의 전송 키 목록에서 정리한다. 88절의 UI-16·ACC-7.7, ADR 0038의 설계 참조와 사용자 설명서에 문서·증거를 연결한다. 화면 명령은 Switch test format / 테스트 형식 전환, Import test file / 테스트 파일 가져오기, Export test file / 테스트 파일 내보내기다.
3. 병합 후 release 측정과 Windows 화면·실장비 확인을 기록한다. ACP/지식 통로의 실물 확인, 가린 탐침 보고와 공개 선언은 해당 담당자가 수행한다.

REPORT S47-X da5876211bf722f7c5c5f6ad0d660564f138a34a gate=PASS stage=7-RF
