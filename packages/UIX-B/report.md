# UIX-B 보고

- rev: 20 | package: UIX-B | status: done
- branch: pkg/UIX-B | commit: 45da6acf422947f06cfa40ff6a849802a3938446 | gate: FAIL

## 변경 요약

| 대조 번호 | 고침과 근거 |
|---|---|
| compare-A3.md A39 | Diagram의 Plan 배지와 Project 빈 안내에 패널 여백을 적용했다. |
| compare-A3.md A2-N15, A3-N10 | Steps 카드 제목에 UI 굵은 글꼴을 적용했다. 종류 수는 두 언어에서 같은 순서이며 편집 단추 셋은 제목 아래 한 줄이다. |
| compare-A3.md A3-N1, A3-N6, A3-N12 | Run 요약에서 상태와 위치가 같은 값 열을 쓴다. 프로필 없음에도 행 높이를 확보하고 Inspect 메모 끝까지 스크롤한다. |
| compare-A3.md A3-N2, A3-N5 | 원문과 Command의 풀리지 않음은 공통 물음표를 쓴다. 원문 진단은 그대로이며 줄 위치는 line 25 또는 25줄이다. |
| compare-A3.md A3-N3, A3-N8, A3-N9 | 실행 설정의 테스트 제목에 본문 크기를 적용했고 영어 저장 상태의 첫 글자를 고쳤다. 벤치 설정 대화상자는 560 DIP를 기준으로 창 폭에 맞춘다. |
| compare-A3.md A3-N11 | 카드 제목에 권한 요청과 실제 도구 이름을 묶고 기록과 변경 요약의 여백을 조정했다. 입력 본체의 배경은 공통 TextArea 색이다. |
| compare-B3.md B12, B15, B2-N1, B3-N2, B3-N3, B3-N5 | 프로필에서 역할과 시뮬레이션 모델의 설명을 함께 보인다. 폴더 뿌리와 빈 안내를 맞췄고 이름과 메모 간격, 첫 구역의 겹선은 인계받은 Tree가 처리한다. 프로필 설명 머리에는 흐린 보조 글을 적용했다. |
| compare-B3.md B23, B3-N4, 배선 타입 정직성 | 장치 메모를 → main (supply)로 바꿨다. 타입을 모르는 역할은 괄호 안이 모름이며 역할이 없으면 타입이 없다. 툴팁에는 선언한 프로필·역할과 드라이버가 있다. 장치 출처는 목록 머리에 한 번 표시한다. 머리는 흐린 보조 글이고 오른쪽 정보 아이콘에서 출처 전문을 읽는다. |
| compare-B3.md B31, B40, B3-N1, B3-N6 | DUT 폼에는 흐린 키와 130 DIP 기준 열을, Command에는 행 수에 따른 목록 높이와 84 DIP 키 열을 적용했다. 목록 안쪽 여백을 도움말과 맞췄고 풀리지 않음에 같은 색과 아이콘을 사용한다. |
| compare-B3.md B47, B49 | 권한 정보와 선택지를 해당 도구의 카드에 묶고 항목 높이를 줄였다. 변경 요약의 시작점이 입력 칸 왼쪽과 맞는다. |
| compare-C3.md C2, C5, C19, C21, C22, C23, C3-N3 | Steps는 가변 그룹 머리와 고정 높이 카드를 가상화한다. 개수, 창 길이, 동작 눈금, 창·관측·유지 미리보기를 계획에 따라 그린다. 상대 시각은 Timeline 머리 오른쪽에 있고 축 원점 앞에 빗금이 있다. |
| compare-C3.md C24, C25, C28, C3-N1, C3-N8 | 역할 이름표와 관측·유지 띠를 분리하고 실제 관측 역할에만 녹색 띠를 표시한다. 창 끝은 점선이다. Rows는 내용 글꼴과 구문 색으로 그리고 줄 위치를 오른쪽 보조 열로 옮겼다. 한국어 Plan과 Selected의 설명은 낱말 경계에서 넘긴다. |
| compare-C3.md C29, C30, C31, C32, C33, C3-N2, C3-N9, C3-N10 | Diagram은 접기·펴기 순서, 14 DIP 단계 들여쓰기, 블록 바탕, 구문 색, 축과 창의 빗금, 막대 이름 간격을 맞췄다. 창 안의 expect와 let은 창 구간이 알려졌을 때만 관측 띠를 받는다. 키보드 선택을 제공하는 공통 가상 목록 높이는 UI 14에서 28 DIP다. |
| compare-C3.md C13, C18, C3-N5, C3-N6, C3-N7 | CSV 표는 # 수치 열을 오른쪽 정렬하고 머리와 본문의 열 경계를 공유한다. 거부 이유 열을 넓히고 선택한 행의 이유 전문을 아래 보조 글로 표시한다. 상세 코드의 공통 들여쓰기만 제거한다. |
| compare-C3.md C2-N2, C3-N4 | 진단 수와 팩 사이에 공통 간격과 팩 아이콘을 쓴다. 팩 상태 문구는 줄지 않는 별도 항목이며 이름과 경로는 줄어든다. 영어 +4에서 337·400·500 DIP로 그려 상태 양 끝과 빵부스러기 폭 변화를 검사했다. 확대 +4 영어 조립 시험의 1400·1600 DIP에서도 상태 전체와 경로 폭 변화를 확인했다. |
| compare-C3.md C38, C2-N6, C3-N12, C3-N13, C3-N14 | 팩 목록의 도구 줄은 맨 글이다. 설치 위치는 이름 곁에, 확인 상태는 오른쪽에 둔다. 상세에는 Pack 머리와 맞춘 값 열을 두고 아래 폴더 검사 안내는 보조 글로 그린다. |
| compare-C3.md C3-N11, CSV 거부 이유의 정직성 | Review는 파일과 조각 범위를 별도로 표시하고 같은 한 줄 변경을 line 24처럼 쓴다. J47의 잘못 대응한 변환 이유는 계획 변환기의 후속이다. |
| compare-D3.md D5, D24, D3-N1 | Run과 Monitor의 왼쪽 여백을 맞췄다. Run은 실행 중 위치에 같은 키 폭을 쓰고, 프로필 진행 수는 머리에, 각 프로필의 실제 상태는 이름 오른쪽에 둔다. |
| compare-D3.md D13, D3-N4 | 결과의 기록 값과 근거값에서 일반 정보 아이콘을 제거했다. 시각은 오른쪽 보조 열, 사실 전문은 Details에서 읽는다. Run의 종류·대상도 맨 글이다. 근거 행에서 이름 `evidence`·`근거`만 흐리고 구분 기호 뒤 값은 보통 글이다. |
| compare-D3.md D26, D3-N2, D3-N3 | 읽지 않은 타깃도 읽기·값·출처·원천·시계 열을 채운다. 알 수 없는 사실은 모름이고 원천은 실제 실행이다. 문자열은 따옴표로 표시하고 표 아래 메모에는 간격과 스크롤이 있다. |
| compare-D3.md D28, D34, D3-N5, D3-N7 | 머리 칩은 상태 테두리와 패널 바탕을 쓴다. 수동 요청은 역할·멤버 선택 칸과 이름 붙인 매개변수·송신을 한 줄에 놓는다. 시뮬레이션의 수동 요청 차단과 실벤치의 읽기·동작 구분을 보존했다. 영어 저장 상태는 No documents to save다. |
| compare-D3.md D3-N6 | 열린 문서와 프로젝트 검사의 층 및 진단 행에서 같은 아이콘 폭을 확보했다. 상태가 없는 층은 빈 칸이고 같은 깊이의 이름은 한 열이다. |

- 재촬영에서 확대 +4의 Steps 상세가 좁아질 때 계획과 읽기 글이 앞뒤 행과 겹치는 것을 확인했다. 상세 열에서 내용의 높이를 그대로 유지하고 열 전체를 스크롤하게 했다. 줄 번호와 이동 단추는 폭에 따라 줄바꿈한다. [확대 +4의 최종 상세](../../../g2/target/uix/fix4-detail-uc05-steps-en-dark-zoom+4.png)
- 기준점 `46e83e37`에서 시작해 `679366ac`에서 뷰 구조, `29f5ad9a`에서 첫 키트 병합, `356f5905`와 `320fcced`에서 도구 줄, `fa872992`에서 단계·다이어그램, `529d6b2e`에서 나머지 패널을 반영했다. 추가 키트 `b778af9fc52f29c0ba32cb8d2028217e5041ba1c`는 `6a97ac6a16e1e9bde9fbaee42797d41d66870134`에서 충돌 없이 `--no-ff`로 병합했다. 이 키트가 현재 범위의 base다.

## 수용 기준별 근거

- 담당 15개 크레이트에서 모든 기능을 켜고 시험 922개를 실행했다. 실패와 무시가 각각 0개다. 같은 15개 크레이트에서 Clippy의 모든 대상과 기능을 경고를 오류로 처리해 검사했다. [담당 시험](../../../g2/target/fix4-final-tests.log) · [Clippy](../../../g2/target/fix4-final-clippy.log)
- 영어 확대 CSV 회귀는 `a_zoomed_toolbar_yields_path_space_before_the_pack_state`가 337·400·500 DIP의 도구 줄을 그리고, 상태의 오른쪽이 잘리거나 넓은 폭에서도 경로가 늘지 않으면 실패한다. UIX 조립의 `fx_ui1b::chrome::the_zoomed_csv_toolbar_keeps_the_unverified_pack_status_in_view`도 1400·1600 DIP에서 통과했다. 기본 폭의 현재 범위와 진단 수, 한국어 다이어그램의 시간축 조립 시험도 통과했다. [조립 시험 3개](../../../g2/target/fix4-tree-chrome.log) · [확대 CSV 도구 줄](../../../g2/target/uix/fix4-detail-uc04-csv-table-en-dark-zoom+4.png)
- Problems의 창 없는 시험은 아이콘이 있는 층과 빈 층의 실제 이름 시작점을 비교한다. 열린 문서와 프로젝트 검사 중 어느 한쪽만 빈 아이콘 폭을 잃어도 실패한다. 기존 찾기·위치 이동·여러 줄 진단 전문 시험에서도 같은 실제 뷰를 사용했다. [Problems·Steps 검증](../../../g2/target/fix4-tree-regressions.log)
- 24개 장면의 영어·한국어와 One Dark·One Light 96장, 기존 확대·축소 8장, 추가 영어 One Dark +4 장면 12장을 촬영했다. 마지막 보완 후 Steps와 Problems 9장을 다시 찍었다. 최종 색인이 가리키는 116개의 PNG는 모두 서로 다른 해시다. [촬영 기록](../../../g2/target/fix4-116-shots.log) · [마지막 재촬영](../../../g2/target/fix4-tree-detail-capture.log) · [행렬 검증](../../../g2/target/fix4-tree-images.txt) · [그림 색인](../../../g2/target/uix/shots/index.html)
- 아래 장면 이름 뒤에 `-{en,ko}-{dark,light}.png`가 붙는다. 각 첫 링크는 영어 One Dark 원본이다. Project 기본 장면의 DUT 프로필은 접혀 있다. 펼친 역할·시뮬레이션 모델의 내용은 표에 적은 탐색기 시험에서 확인했다. DUT 폼과 벤치 설정은 전용 견본이 없어 벤치 견본의 공통 여백과 해당 대조 행을 사용했다. [Steps·Problems·Results·Bench 견본 대조](../../../g2/target/uix/fix4-tree-compare.png)

| 화면 | 촬영 장면 | 창 없는 시험 |
|---|---|---|
| Project·Folders·Outline 및 빈 안내 | [uc03-project](../../../g2/target/uix/shots/uc03-project-en-dark.png) · [uc03-folders](../../../g2/target/uix/shots/uc03-folders-en-dark.png) · [uc03-outline](../../../g2/target/uix/shots/uc03-outline-en-dark.png) · [uc01-welcome](../../../g2/target/uix/shots/uc01-welcome-en-dark.png) | `scripts_commands_and_profiles_come_from_the_index`, `selected_profile_expands_declared_role_types_and_simulation` |
| Source·CSV·거부 목록·Command·Problems | [uc04-source](../../../g2/target/uix/shots/uc04-source-en-dark.png) · [uc04-csv-table](../../../g2/target/uix/shots/uc04-csv-table-en-dark.png) · [uc04-csv-refused](../../../g2/target/uix/shots/uc04-csv-refused-en-dark.png) · [uc04-problems](../../../g2/target/uix/shots/uc04-problems-en-dark.png) | `a_zoomed_toolbar_yields_path_space_before_the_pack_state`, `a_message_of_two_lines_is_read_whole`, `all_ten_hand_forms_preserve_the_declared_fields_and_raw_arguments` |
| Steps·Diagram | [uc05-steps](../../../g2/target/uix/shots/uc05-steps-en-dark.png) · [uc05-diagram](../../../g2/target/uix/shots/uc05-diagram-en-dark.png) | `the_chosen_card_draws_its_windows_as_lanes_on_one_axis`, `selected_source_line_and_legend_show_timing_without_assigning_an_unknown_length` |
| 실행 설정·디버그 | [uc06-run-settings](../../../g2/target/uix/shots/uc06-run-settings-en-dark.png) · [uc07-debug](../../../g2/target/uix/shots/uc07-debug-en-dark.png) | `a_test_file_is_chosen_in_the_settings_whatever_the_tab`, `the_panel_shows_the_halts_inspection_with_the_runs_monitor_values` |
| Results·Monitor | [uc08-results](../../../g2/target/uix/shots/uc08-results-en-dark.png) · [uc10-monitor](../../../g2/target/uix/shots/uc10-monitor-en-dark.png) | `recorded_evidence_channels_history_and_actual_stage_survive_presentation`, `the_manual_controls_are_off_with_the_simulation_reason` |
| Bench·DUT·벤치 설정 | [uc09-bench](../../../g2/target/uix/shots/uc09-bench-en-dark.png) · [uc09-dut-form](../../../g2/target/uix/shots/uc09-dut-form-en-dark.png) · [uc09-setup](../../../g2/target/uix/shots/uc09-setup-en-dark.png) | `rendered_connection_device_and_unwired_channel_keep_their_origin_and_authority`, `dut_form_headers_and_commands_fit_in_both_languages` |
| Conversation·Review | [uc11-conversation](../../../g2/target/uix/shots/uc11-conversation-en-dark.png) · [uc11-review](../../../g2/target/uix/shots/uc11-review-en-dark.png) | `a_permission_card_is_drawn_in_the_history_at_its_tools_place`, `fragments_of_one_file_are_told_apart_and_compared_line_by_line` |
| Packs | [uc12-packs](../../../g2/target/uix/shots/uc12-packs-en-dark.png) | `narrow_pack_and_detail_rows_reveal_and_copy_the_full_digest` |

## 설계 결정과 이유

- 트리 선택·접기·키보드 이동·가상화는 기존 공통 트리가 처리한다. Steps는 분석 스냅샷에서 구문 범위를 UTF-8 바이트 기준으로 준비한다. Results는 번역한 이름의 바이트 수만 흐리게 한다. 두 경로 모두 행을 그릴 때 원문을 다시 해석하지 않는다.
- 팩의 상태 칸과 아이콘은 필요한 폭을 갖고, 경로와 팩 이름은 남는 폭에 따라 줄어든다. 진단 수와 팩은 별도 항목이다. CSV 거부 이유와 팩 상세는 칸이 좁아도 선택이나 툴팁에서 전문을 읽을 수 있다.
- 벤치 장치의 타입은 고른 DUT 프로필의 배선 역할에서, Inspect의 원천은 실행에서 가져온다. 읽지 못한 값, 모르는 길이, 장비 동작을 확인할 수 없는 구간을 다른 값으로 채우지 않는다. 수동 읽기와 동작은 실제 벤치에서 서로 다른 호출 경로를 사용하므로 종류 선택은 유지한다.

## 문서 몫

- `docs/spec/ux.md`에는 J45의 풀리지 않음 아이콘과 진단 원문, J46의 배선 역할에 붙는 타입과 출처, J48의 단계 요약 구문 색과 오른쪽 줄 위치, J49·J50의 상태·이유·줄 위치 표기, J55의 진단 수와 팩 상태 간격을 반영한다. Problems 층은 두 검사 범위 모두 빈 아이콘 폭을 남긴다.
- `docs/spec/functional-spec.md`와 사용 설명서의 실행·결과·모니터 절에는 J51~J54의 상태 칩, Inspect의 모르는 값과 확인된 원천, 실행 프로필 수와 개별 상태의 위치, 수동 송신 차단 이유, 근거 값과 오른쪽 시계를 반영한다. Steps 상세 열은 따로 스크롤하며 확대해도 원문 줄로 이동할 수 있다.
- 담당 뷰 계약 14종을 갱신했다. 촬영·조립 설명에서 확대 시나리오 12개의 이름과 두 폭에서 팩 상태를 확인하는 조립 시험은 UIX가 관리한다. 메뉴·탭(A3-N7)과 설정 바닥(A3-N4)도 UIX 몫이다.

## gate 출력

[최종 핵심 gate 전체 로그](../../../g2/target/fix4-final-core.log)

```text
test result: FAILED. 370 passed; 9 failed; 0 ignored; 0 measured; 0 filtered out; finished in 62.90s

error: test failed, to rerun pass `-p hbstudio --test hbstudio`
[gate] FAIL [tests]: cargo test failed (exit 101)
```

## 계약과 다른 점, 남은 것

핵심 gate는 범위·형식·정책·Clippy를 통과한 후 `hbstudio` 조립 시험에서만 실패했다. 379개 중 370개 통과, 9개 실패다. `fix-4.md`가 지정한 조립 시험 인계 조건에 해당한다.

| 실패한 조립 시험 | 관찰한 차이와 판정 |
|---|---|
| `fx_ask2::a_person_answers_each_line_in_the_app_and_the_record_holds_the_answers` | 재생 위치 다섯 줄의 기대값은 `줄 6`~`줄 10`, 실제는 J50의 `6줄`~`10줄`이다. |
| `fx_brk::the_list_and_the_gutter_show_and_change_the_same_breakpoints` | 중단점 다섯 곳의 한국어 위치 기대값이 `줄 9` 형식이다. 목록은 J50의 `9줄` 형식이다. |
| `fx_brk::debug::a_breakpoint_removed_in_the_list_is_gone_from_the_run` | 목록의 `6줄`, `7줄`, `8줄`을 종전 한국어 줄 위치 순서로 비교한다. |
| `fx_brk::debug::a_breakpoint_removed_in_the_list_awaits_the_engines_answer` | 시험의 `group_row`가 `commands/power.hbt · 줄 7`을 찾아서 `7줄`에 있는 같은 중단점을 놓친다. |
| `fx_live::the_halt_shows_what_the_test_holds_its_watch_and_the_runs_values` | 일시 정지 자료의 위치 기대값에 `줄 11`, `줄 6` 등 종전 순서가 남아 있다. |
| `fx_replay::the_debug_keys_walk_a_plan_replay_of_the_test_file_by_the_replay_table` | 재생의 첫 위치에서 기대한 `줄 8`과 실제 `8줄`이 다르다. |
| `fx_replay::an_edit_makes_the_replay_stale_and_its_steps_are_refused_with_the_reason` | 영어 재생 위치의 기대값은 `Line 9`, 실제는 `line 9`다. |
| `fx_ui2b::a_running_round_shows_its_loop_total_from_the_plan_of_the_run_s_bytes` | 반복의 `2 / 3`과 단계는 일치한다. 위치의 기대값은 `Line 3`, 실제는 `line 3`이다. |
| `fx_start::two_profiles_are_two_runs_and_the_worst_stands_first` | 모델의 순서·횟수 단언 뒤, 화면에서 `DUT 프로필별 실행 · 2 / 2`라는 단일 문자열을 찾는다. J53의 화면은 머리의 수와 행의 프로필명·상태를 각각 칸에 표시한다. |

- A3-N11의 대화 입력 바탕은 공통 `TextArea`의 `ElementBackground`를 쓴다. 견본의 더 어두운 입력 바탕은 키트 조정이 필요하다. C25의 일반 코드 행 사이 구분선은 공통 트리가 제공하는 표시가 없으며, C31의 다이어그램 사슬은 공통 가상 목록 행 높이 28 DIP를 사용한다(견본 25 DIP, UI 14 기준).
- J47의 CSV 명령 대응 없음은 `hbs_plan::scenario_csv`가 현재 `Unresolved`로 넘긴다. 뷰는 변환기의 사유와 원문을 표시하며, 별도 사유는 주도 세션이 맡은 후속이다.

## 의존성과 lock 변경

없음. 범위 base와 비교해 `Cargo.toml`, `Cargo.lock`, 공통 문서 및 조립 코드 변경은 없다.

## 리드에게 요청

UIX 통합에서 위 조립 시험 9개의 기대값을 J50·J53에 맞춰 검증한다. C25·C31·A3-N11의 공통 키트 차이와 J47의 변환기 사유는 소유자 대조 목록에 남긴다.

REPORT UIX-B 45da6acf422947f06cfa40ff6a849802a3938446 gate=FAIL
