# UIX-B 보고

- rev: 20 | package: UIX-B | status: done
- branch: pkg/UIX-B | commit: d98a5b46c4125689be363597e1b1b484ea33bc9f | gate: FAIL

## 변경 요약

| 번호 | 고침과 확인한 그림 |
|---|---|
| F1 | 고침. 변환 표의 최소 너비에 가변 Params 열의 몫을 포함했다. +4에서 `waitTime=3`, `text=pulse`와 표 아래 가로 막대를 확인했다. [uc04-csv-table-en-dark-zoom+4.png](../../../g2/target/uix/shots/uc04-csv-table-en-dark-zoom+4.png) |
| F2 | 고침. 모니터 표의 머리와 값이 한 가로 스크롤 영역을 쓴다. +4에서 Age 오른쪽으로 이어지는 표와 수동 줄 바로 위의 가로 막대를 확인했다. [uc10-monitor-en-dark-zoom+4.png](../../../g2/target/uix/shots/uc10-monitor-en-dark-zoom+4.png) |
| F3 | 고침. 나란히 들어가지 않는 폭에서는 Selected 다음 줄에 범례를 둔다. +4에서 선택한 `within 3 s`와 설명, 그 아래 범례를 확인했다. [uc05-diagram-en-dark-zoom+4.png](../../../g2/target/uix/shots/uc05-diagram-en-dark-zoom+4.png) |
| F4 | 고침. 팩 상세가 목록 아래에서 패널 폭을 쓴다. +4에서 목록과 상세의 `Product location (verified)`가 닫는 괄호까지 보인다. [uc12-packs-en-dark-zoom+4.png](../../../g2/target/uix/shots/uc12-packs-en-dark-zoom+4.png) |
| F5 | 고침. 같은 그림에서 팩 아이콘, `std 0.7.1`, 입력 칸, Allow와 Revoke permission 단추를 확인했다. [uc12-packs-en-dark-zoom+4.png](../../../g2/target/uix/shots/uc12-packs-en-dark-zoom+4.png) |
| F7 | 고침. Original을 가장 넓은 열로 두고 표시 칸에서만 행 앞 공백·탭을 덜었다. 기본 폭에서 원문들이 같은 왼쪽 선에 있고, +4에서도 `No CSV description cell for this comment`가 변환기의 대소문자대로 보인다. 아래 전문·툴팁에 들여쓰기를 보존한다. 툴팁 그림 없음. 선택 전문 시험 `refusal_activation_emits_the_original_line_for_keyboard_and_double_click`. [uc04-csv-refused-en-dark.png](../../../g2/target/uix/shots/uc04-csv-refused-en-dark.png) · [uc04-csv-refused-en-dark-zoom+4.png](../../../g2/target/uix/shots/uc04-csv-refused-en-dark-zoom+4.png) |
| F8 | 고침. 권한 요청 한 건을 가상 목록의 한 행으로 그린다. 굵은 본문 제목, 흐린 경로 한 줄, Allow once와 Deny가 한 테두리 안에 있다. 경로 툴팁에 종류와 도구 호출 ID를 둔다. 툴팁 그림 없음. 시험 `a_permission_card_shows_the_tool_title_kind_and_targets`. [uc11-conversation-en-dark.png](../../../g2/target/uix/shots/uc11-conversation-en-dark.png) |
| F9 | 고침. Tests 행의 시험 제목에서 보조 글 크기를 제거하고 흐린 색을 유지했다. `tests/boot.hbt` 옆의 `Boot banner and current · Marker in RAM`을 다시 확인했다. fix-4 보고에서 이 줄을 고쳤다는 기록을 정정한다. [uc06-run-settings-en-dark.png](../../../g2/target/uix/shots/uc06-run-settings-en-dark.png) |
| F10 | 고침. 한국어 Running의 `test`와 `step`, 한국어 결과 이력의 `정지 완료`를 확인했다. 영어 Results는 그림 없음. 조립 촬영이 종전 `stopped`를 기다려 시간 초과했다. `history_paints_counted_failed_passed_stopped_and_unknown_records_in_both_languages`가 영어 `Stopped`를 검사한다. 이동한 중단점은 그림 없음. `a_moved_breakpoint_names_the_one_based_stop_line_in_both_languages`가 `25줄에서 멈춤`을 검사한다. [uc07-debug-ko-dark.png](../../../g2/target/uix/shots/uc07-debug-ko-dark.png) · [uc08-results-ko-dark.png](../../../g2/target/uix/shots/uc08-results-ko-dark.png) |
| F11 | 고침. Problems의 Registry 층과 진단 행에 같은 색의 물음표가 보인다. Command 인자 폼의 풀리지 않은 항목에도 진단 종류를 적용했다. 해당 인자 폼은 그림 없음. 시험 `all_ten_hand_forms_preserve_the_declared_fields_and_raw_arguments`. [uc04-problems-en-dark-zoom+4.png](../../../g2/target/uix/shots/uc04-problems-en-dark-zoom+4.png) |
| F13 | 고침. 팩 앞에는 키트의 상태 표시줄 항목 간격을 적용했다. +4에서 진단 수, 간격, 팩 아이콘과 설치 상태가 보인다. [uc04-csv-table-en-dark-zoom+4.png](../../../g2/target/uix/shots/uc04-csv-table-en-dark-zoom+4.png) |
| F14 | 고침. 한국어 결과 이력에서 세 행 모두 시각으로 시작하고 오른쪽에 각 상태 칩이 남는다. [uc08-results-ko-dark.png](../../../g2/target/uix/shots/uc08-results-ko-dark.png) |
| F15 | 고침. 선택한 `within 3 s` 행의 바탕과 1 DIP 테가 함께 보이며 블록과 명령의 바탕도 구분된다. [uc05-diagram-en-dark-zoom+4.png](../../../g2/target/uix/shots/uc05-diagram-en-dark-zoom+4.png) |
| F16 | 고침. +4에서 Run 오른쪽과 Inspect 오른쪽에 세로 막대가 각각 있고 Inspect 아래쪽에는 가로 막대가 있다. Run 하단의 DUT profiles 머리도 확인했다. [uc07-debug-en-dark-zoom+4.png](../../../g2/target/uix/shots/uc07-debug-en-dark-zoom+4.png) |
| F17 | 뷰 고침, 머리 메뉴 연결은 UIX 조립 인계. 실행이 없는 DUT profiles에는 `ecu_a`가 보이고, 실행 중 Kind에도 같은 이름이 보인다. 모니터 수동 줄에 UI 글 크기의 Role·Member, Send가 보이고 줄 끝의 더 보기를 제거했다. 파일 이름 툴팁과 머리 메뉴 항목은 그림 없음. `the_manual_controls_are_off_with_the_simulation_reason`에서 조립에 넘기는 메뉴의 비활성 이유를 확인했다. [uc04-csv-refused-en-dark.png](../../../g2/target/uix/shots/uc04-csv-refused-en-dark.png) · [uc07-debug-en-dark.png](../../../g2/target/uix/shots/uc07-debug-en-dark.png) · [uc10-monitor-en-dark-zoom+4.png](../../../g2/target/uix/shots/uc10-monitor-en-dark-zoom+4.png) |
| F18 | 고침. 1400 DIP +4 CSV에서 `t… › a… › 1`과 `Product location (unverified)`를 한 줄에서 확인했다. 단계의 긴 블록 제목은 `line 17` 앞에서 말줄임되고 `3 s`는 한 줄이다. 한국어 단계의 `모름(장비 동작)`과 영어 다이어그램의 `Unknown (device action)`은 각각 한 덩이로 넘어간다. [uc04-csv-table-en-dark-zoom+4.png](../../../g2/target/uix/shots/uc04-csv-table-en-dark-zoom+4.png) · [uc05-steps-en-dark-zoom+4.png](../../../g2/target/uix/shots/uc05-steps-en-dark-zoom+4.png) · [uc05-steps-ko-dark.png](../../../g2/target/uix/shots/uc05-steps-ko-dark.png) · [uc05-diagram-en-dark-zoom+4.png](../../../g2/target/uix/shots/uc05-diagram-en-dark-zoom+4.png) |

## 수용 기준별 근거

- 담당 15개 크레이트의 all-features 시험 925개 통과. 모니터 메뉴의 마지막 변경 후 해당 크레이트 시험과 언어 점검을 다시 통과했다. [메뉴 시험](../../../g2/target/fix5-monitor-menu-test.log) · [언어 점검](../../../g2/target/fix5-language-test.log)
- 같은 대상의 all-targets, all-features Clippy에서 경고를 오류로 검사해 통과했다. [시험](../../../g2/target/fix5-integrated-views.log) · [Clippy](../../../g2/target/fix5-integrated-clippy.log)
- 조립 커밋 `dc896ddf`의 `the_zoomed_csv_toolbar_keeps_the_unverified_pack_status_in_view`가 1400·1600 DIP에서 폴더·파일·범위와 팩 상태를 조상 영역으로 실제 잘라 낸 뒤 표시 폭을 검사한다. 기본 크기에서 범위와 진단 수를 확인하는 `the_editor_toolbar_reserves_space_for_scope_and_diagnostic_counts`도 통과했다. [시험](../../../g2/target/fix5-crumb3.log)
- 이 가지의 실제 창에서 12개 장면의 서로 다른 그림 57장을 촬영했다. UIX가 추가한 F19의 +4 세 장을 포함한다. 위 표의 각 파일은 해당 항목을 직접 확인한 그림이다. [마지막 +4 촬영](../../../g2/target/fix5-integrated-shots.log) · [한국어 결과 촬영](../../../g2/target/fix5-results-ko.log)

## 설계 결정과 이유

- CSV와 모니터 표는 열의 최소 폭을 확보하고 같은 내용 좌표로 머리와 행을 스크롤한다. Run과 Inspect의 세로 핸들은 열마다 독립적이다.
- 원문 도구 줄은 상태 낱말의 실폭을 보존하고 팩 이름부터 줄인다. 경로가 줄 때에도 조립이 잰 폴더·파일 머리글자와 현재 범위를 담을 폭을 확보한다. 팩 아이콘의 툴팁에서 전체 이름을 읽을 수 있다.
- 권한 카드의 가상 목록 단위는 한 요청이다. 제목부터 단추까지 같은 테두리에 들어가고 포커스·복사·승인 대상이 유지된다.

## 문서 몫

- 담당 뷰 계약 열 건을 갱신했다. 공통 UX 문서에는 넘치는 축의 막대와 각 표의 최소 폭, 좁은 폭에서의 Selected·팩 상세 배치, 도구 줄에서 경로와 상태가 함께 남는 규칙을 반영한다.
- 권한 카드의 한 줄 메타데이터와 툴팁, DUT 이름과 파일명 툴팁, 수동 한계의 머리 메뉴, 한국어에서도 쓰는 블록 낱말과 결과 칩 `Stopped`를 공통 문구 및 기능 사양에 반영한다.

## gate 출력

핵심 gate는 형식·링크·계층·정책·의존성과 Clippy를 통과했고 조립 시험에서 끝났다. [최종 핵심 gate 전체 로그](../../../g2/target/fix5-final-core.log)

```text
test result: FAILED. 376 passed; 4 failed; 0 ignored; 0 measured; 0 filtered out; finished in 60.42s

error: test failed, to rerun pass `-p hbstudio --test hbstudio`
[gate] FAIL [tests]: cargo test failed (exit 101)
```

## 계약과 다른 점, 남은 것

- `fx_start::two_profiles_are_two_runs_and_the_worst_stands_first`는 패널 키를 `text:ecu_b.dut.toml`과 `text:ecu_a.dut.toml`에서 찾는다. J64가 정한 화면 키는 `ecu_b`와 `ecu_a`다. 파일 이름 선택자가 다른 영역의 행을 가리켜 화면 행 순서 검사에서 실패한다.
- `fx_ui1b::views::all_three_long_csv_refusals_fit_in_the_default_english_studio`는 세부 열 자체에 긴 변환 사유 전문이 들어가기를 요구한다. line 17 사유는 442.05 DIP, 현재 세부 칸 안쪽은 237 DIP다. J58의 Original이 가장 넓은 배치에서 긴 사유 전문은 선택 행 아래와 툴팁에서 읽는다.
- `lang::commands::the_five_buttons_name_their_operation`는 수동 줄의 예전 `manual-direct-icon`을 찾는다. J64에 따라 동작을 패널 머리의 더 보기로 옮기도록 뷰 API를 제공했다. UIX의 메뉴 등록과 해당 조립 시험 갱신이 남았다.
- `uix::result_scene_selects_rails_evidence_among_three_saved_outcomes`가 영어 이력에서 `stopped`를 기대한다. 실제 값은 J61의 `Stopped`다. 같은 옛 기대값이 영어 촬영의 준비 조건에도 남아 있다.

## 의존성과 lock 변경

없음.

## 리드에게 요청

- 뷰 최종 커밋 `d98a5b46c4125689be363597e1b1b484ea33bc9f`를 UIX에 합친 뒤 모니터 머리 메뉴에 `MonitorPanel::manual_limit_menu`를 등록하고 선택 시 `toggle_manual_limit`를 연결한다. 영어 Results 촬영 조건과 위 조립 시험 네 개를 해당 판정으로 맞추고 통합 촬영에서 영어 결과 칩과 머리 메뉴 진입을 확인한다.
- 뷰 변경은 `4e416105`, `9aca3641`, `d98a5b46`에 있다. 키트 병합은 `ae78fac5`, 새 조립 병합은 `9c5c436e`다.

REPORT UIX-B d98a5b46c4125689be363597e1b1b484ea33bc9f gate=FAIL
