# UIX-B 보고

- rev: 20 | package: UIX-B | status: done
- branch: pkg/UIX-B | commit: 7cb5c6f2891a256443065d254ee3f369be71c855 | gate: FAIL

## 변경 요약

| 번호 | 고침과 확인 근거 |
|---|---|
| G1 | 고침. UIX가 키트 표의 줄 높이를 칸 글꼴 기준으로 바꿨고 UIX-B가 두 CSV 표에 적용해 확인했다. 거부 표의 `duts ecu_a ecu_b`에서 두 밑줄, 변환 표의 `flag=false`에서 g의 꼬리를 확인했다. DirectWrite 화소 시험 `truncated_code_cells_show_every_ink_row_of_underscores_descenders_and_accents`는 세 글자 크기 조합에서 `_`·`g`·`p`·`é`의 잉크가 잘리지 않는지 검사한다. [거부 표](../../../g2/target/uix/shots/uc04-csv-refused-en-dark.png) · [변환 표 +4](../../../g2/target/uix/shots/uc04-csv-table-en-dark-zoom+4.png) · [화소 시험](../../../g2/target/fix6-pixels.log) |
| G2 | 고침. 진단 아이콘과 수 사이에 기본 5 DIP를 현재 배율로 환산해 쓰고, 수와 다음 진단 아이콘 사이 및 팩 앞에는 상태 표시줄의 항목 간격을 쓴다. 좁은 +4 화면에서는 진단 수가 경로 아래에 놓인다. `a_zoomed_toolbar_yields_path_space_before_the_pack_state`에서 실제 배치의 두 간격과 팩 이름의 가시 폭을 검사했다. [CSV 기본](../../../g2/target/uix/shots/uc04-csv-table-en-dark.png) · [CSV +4](../../../g2/target/uix/shots/uc04-csv-table-en-dark-zoom+4.png) |
| G3 | 고침. UIX 키트의 `font_weight`를 Steps 레일의 블록 이름에 직접 지정했다. 블록 제목은 본문 크기의 SEMIBOLD로 보이고, 말줄임 옆 줄 번호는 보조 글로 남는다. [Steps 기본](../../../g2/target/uix/shots/uc05-steps-en-dark.png) · [Steps +4](../../../g2/target/uix/shots/uc05-steps-en-dark-zoom+4.png) |
| G4 | 고침. 변환 표를 준비하는 작업에서 현재 내용 글꼴로 각 Params 값의 가로 폭을 잰다. 최장 값과 칸 여백을 더해 표의 최소 폭을 정한다. +4에서 `text=;count=0;flag=false`가 끝까지 보인다. `zoomed_params_keeps_the_longest_value_inside_its_code_cell`은 더 긴 입력도 검사한다. [CSV +4](../../../g2/target/uix/shots/uc04-csv-table-en-dark-zoom+4.png) |
| G5 | 고침. 다이어그램의 Selected와 일곱 범례를 같은 정보 영역에서 세로로 스크롤한다. 확대 그림에서 사슬 아래 정보 영역의 오른쪽 막대를 확인했다. 마지막 범례까지 내린 그림 없음. `scrolling_the_narrow_information_pane_reveals_the_last_legend_item`에서 마지막 항목이 처음에는 화면 밖에 있고 휠을 내리면 영역 안에 들어오는지 검사했다. [다이어그램 +4](../../../g2/target/uix/shots/uc05-diagram-en-dark-zoom+4.png) |
| G6 | 고침. 팩 상세와 다이어그램 사슬은 가상 목록의 세로 막대를 켰다. Steps 레일은 가상 목록의 같은 스크롤 상태를, Details는 자체 스크롤 핸들을 막대와 공유한다. 좁은 화면에서 네 영역의 오른쪽 막대를 확인했다. [팩 상세](../../../g2/target/uix/shots/uc12-packs-en-dark.png) · [팩 상세 +4](../../../g2/target/uix/shots/uc12-packs-en-dark-zoom+4.png) · [Steps +4](../../../g2/target/uix/shots/uc05-steps-en-dark-zoom+4.png) · [다이어그램 +4](../../../g2/target/uix/shots/uc05-diagram-en-dark-zoom+4.png) |
| G7 | ① 고침. +4에서 `example`의 앞 글자와 말줄임표(`e…`), 팩 아이콘, `Product location (unverified)`가 구분돼 보인다. 팩 이름이 줄더라도 말줄임표를 그릴 폭을 확보한다. ② **이의 아님, 키트 선택지 필요로 남김.** 주도 세션 지시에 따라 이번 회차에서 제외하고 소유자 확인의 경미 목록으로 넘겼다. ③·④ 고침. 한국어 대화 칩은 `9줄`·`4–5줄`, Inspect 자원 보유자는 `test`로 표시한다. 해당 칩과 보유자 값은 그림 없음. 시험 `a_step_range_chip_shows_its_range_and_base_and_a_stale_one_says_so`, `the_panel_shows_the_halts_inspection_with_the_runs_monitor_values`, `the_panel_shows_the_halts_inspection_now`. [CSV +4](../../../g2/target/uix/shots/uc04-csv-table-en-dark-zoom+4.png) |
| G8 | 고침. Steps의 계획·읽기 덩이와 다이어그램의 축 설명·마지막 상태 덩이는 계획 스냅샷을 만들 때 준비한다. render는 준비된 글을 배치한다. 확대 화면의 `3 s`, `Unknown (device action)`, 한국어 `모름(장비 동작)`을 확인했다. [Steps +4](../../../g2/target/uix/shots/uc05-steps-en-dark-zoom+4.png) · [한국어 Steps](../../../g2/target/uix/shots/uc05-steps-ko-dark.png) · [다이어그램 +4](../../../g2/target/uix/shots/uc05-diagram-en-dark-zoom+4.png) |

## 수용 기준별 근거

- 담당 15개 크레이트의 전 기능 시험 927개와 전체 대상·전 기능 Clippy가 통과했다. [시험](../../../g2/target/fix6-final-views.log) · [Clippy](../../../g2/target/fix6-final-clippy.log)
- G1에서 조사한 나머지 코드 칸은 Inspect·모니터의 코드 값 라벨, 다이어그램 사슬과 단계 Rows의 구문 색 라벨, 검토의 비교 줄, Command 코드 상자다. [Inspect](../../../g2/target/uix/shots/uc07-debug-en-dark.png) · [모니터](../../../g2/target/uix/shots/uc10-monitor-en-dark.png) · [검토](../../../g2/target/uix/shots/uc11-review-en-dark.png) · [Command와 원문](../../../g2/target/uix/shots/uc04-source-en-dark.png)
- 최종 실제 창에서 33장을 촬영했다. +4 장면을 포함한다. [촬영 로그](../../../g2/target/fix6-final-shots.log)

- 기본 도구 줄에서 범위와 진단 수를 확인하는 시험과, +4에서 1400·1600 DIP의 폴더·파일·범위·미검증 상태를 확인하는 시험이 모두 통과했다. [조립 시험](../../../g2/target/fix6-chrome4.log)

## 설계 결정과 이유

- 확대 상태에서도 긴 Params를 그대로 읽도록 실제 글꼴로 폭을 계산한다. 측정은 문서·분석·글꼴이 바뀌어 변환 표를 새로 준비할 때 수행한다.
- 진단 수에 필요한 간격은 상태 표시줄과 같은 값을 쓴다. 남은 폭에 따라 경로와 진단 수를 한 줄 또는 두 줄에 배치하고 팩 상태는 한 덩이로 유지한다.
- J67에 따라 기존 계획 문장의 의미 해석은 바꾸지 않았다. Steps는 공백으로 나눈 낱말 중 숫자로 시작하는 값 뒤의 시간 단위(ns, µs, μs, us, ms, s)를 묶는다. 읽기 문구는 마지막 쉼표와 공백 뒤를 상태 덩이로 둔다. 다이어그램은 첫 ` · ` 앞의 별도 배지 문구를 빼고 마지막 쉼표와 공백에서 상태를 나눈다. 이 처리는 스냅샷 생성 시에만 한다.

## 문서 몫

원문·Steps·다이어그램·팩·실행·대화의 계약을 갱신했다. 공통 문서에는 G1의 글꼴별 줄 높이와 잉크 검사, 도구 줄 간격과 좁은 폭에서의 배치, 내용 폭에 맞춘 CSV 표, 넘치는 네 영역과 범례의 세로 막대, 한국어 줄 표기와 보유자 `test`를 반영한다.

## gate 출력

[최종 핵심 gate 전체 로그](../../../g2/target/fix6-core.log)

```text
test result: FAILED. 379 passed; 2 failed; 0 ignored; 0 measured; 0 filtered out; finished in 62.52s

error: test failed, to rerun pass `-p hbstudio --test hbstudio`
[gate] FAIL [tests]: cargo test failed (exit 101)
```

## 계약과 다른 점, 남은 것

핵심 gate는 조립 시험 381개 중 아래 두 개에서 실패했다.

- `fx_ai::attach::a_step_range_and_an_unopened_file_go_to_the_agent_as_copies`는 칩에서 `줄 4–5`를 찾는다. G7③·J50의 표시는 `4–5줄`이다.
- `fx_live::the_halt_shows_what_the_test_holds_its_watch_and_the_runs_values`는 한국어 Inspect 자원 행에서 `테스트`를 찾는다. G7④·J61의 표시는 스크립트 낱말 `test`다.

- G7②는 소유자 확인의 경미 목록에 남겼다. 결과 이력 행의 공통 Tree가 빈 펼침 화살표 칸을 생략할 수 있는 선택지가 필요하다.
- J47 후속에서 계획이 글 덩이를 구조로 제공하면 J67의 쉼표·단위 규칙을 교체할 수 있다.

## 의존성과 lock 변경

없음.

## 리드에게 요청

뷰 끝 커밋 `7cb5c6f2891a256443065d254ee3f369be71c855`를 UIX 가지에 합친 뒤 위 조립 시험의 두 기대 문구를 G7에 맞춰 갱신한다. G7②는 소유자 확인의 경미 목록에 둔다. 키트 병합은 `4868e6ea`, 독립 뷰 고침은 `f0427972`다.

REPORT UIX-B 7cb5c6f2891a256443065d254ee3f369be71c855 gate=FAIL
