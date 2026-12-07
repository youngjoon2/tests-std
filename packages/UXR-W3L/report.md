# UXR-W3L 보고
- rev: 24 | package: UXR-W3L | status: done
- branch: pkg/UXR-W3L | commit: 94069225b5a84fcfcf6bffe463b03e3d62f2146c | gate: NOT-RUN

## 변경 요약

수정 회차 1(`fix.md`, 검토한 커밋 a4eefba0). 바뀐 것은 `crates/hbs_view_run/src/console.rs`, `tests/run/uxr_w3l.rs`, `docs/interfaces/hbs_view_run.md`다.

- **F1 고침.** 끝인지를 gpui의 `is_scrolled_to_end` 대신 남은 거리가 키트의 줄 하나(1 DIP)보다 작은지로 본다(`Console::at_end`). 시험 `uxr_w3l::the_end_is_followed_at_every_display_scale`: 배율 100·125·150·175·200 %마다 창 높이를 장치 픽셀 하나씩 여덟 번 바꾸며, 끝에서 새 배치의 마지막 줄이 탭 안에 온전히 있는지 본다. 고치기 전 코드에서 150 %에 실패하는 것을 확인했다(변이: `is_scrolled_to_end`로 되돌리기).
- **F2 고침.** 옮기는 높이를 배치 전의 DIP가 아니라 목록이 마지막으로 그린 행의 실제 높이로 한다(`Console::row_height`: 그린 내용의 높이 나누기 그때의 행 수). Page Up·Page Down의 쪽도 같은 높이를 쓴다. 시험 `uxr_w3l::a_reader_stays_in_place_where_rows_snap_to_device_pixels`: UI 14·16·18과 배율 125·150·175 %의 네 짝에서 줄 128개짜리 배치가 밀려난 뒤 읽던 줄이 제자리(0.5 DIP 안)인지 본다. 고치기 전 코드에서 UI 16, 125 %에 실패하는 것을 확인했다(변이: 배치 전의 높이로 되돌리기).

아래는 첫 회차의 몫이고 그대로다.

- **목표 1, 콘솔(U26의 콘솔 몫).** 출력 탭이 그 실행의 모니터가 보관한 콘솔 줄 전부를 고정 높이 가상 목록으로 보인다. 보관 한도에서 밀려난 줄이 있으면 첫 행이 `보관 범위 밖 · 앞의 출력 {n}줄` / `Outside the kept range · {n} earlier output lines`다. 줄은 원문 그대로이고 관찰 시각과 시계(벤치면 장비)는 툴팁에 있다. 끝을 보고 있으면 따라가고, 위를 읽는 중이면 같은 줄이 제자리에 남는다.
  - 근거: `hbs_station`의 `MonitorSnapshot::console_evicted`, `console_lines()`, `hbs_view_run`의 새 `src/console.rs`.
  - 확인: `hbs_view_run`의 `tests/run/uxr_w3l.rs` 넷과 `console.rs`의 단위 시험 하나, 그림(아래).
- **목표 2, 수동 결과(U26의 수동 몫).** 마지막 결과 하나 대신 그 연결의 결과를 16개까지 새것이 위로 보이고 넘친 수를 한 줄로 센다. 읽기의 결과 아래에 필드마다 값·출처·원천·시계와 구간이 남는다.
  - 근거: `hbs_cli`는 그 요청이 기록에 쓴 `read` 사건(`cause=manual`)의 값을 답의 `readings`에 싣는다(다시 읽지 않는다). `hbs_station`의 `ManualResults`, `hbs_view_monitor`의 새 `src/results.rs`.
  - 확인: 실제 엔진의 시험이 답의 값과 그 기록의 `read` 사건을 견준다.
- **목표 3, 전송.** `bench.manual`의 `values`와 답의 `readings`, 손 기준 `fixtures/s16/control/manual-values.transcript`. 새 이름이 없어 정책 파일 둘은 바뀌지 않았다(`values`, `readings`는 이미 `wire-keys.txt`에 있다).
- **목표 4, 문서.** `hbs_wire.md`, `hbs_engine_client.md`, `hbs_cli.md`, `hbs_station.md`, `hbs_view_run.md`, `hbs_view_monitor.md`의 「꾸러미 UXR-W3L」 절과 `fixtures/README.md`의 한 행. 동작이 바뀌지 않은 `hbs_engine`, `hbs_record`, `hbs_runs`, `hbstudio`의 문서는 그대로다.

## 수용 기준별 근거

1. **ACC-7.46의 문장마다.**

| 문장 | 시험 | 잡는 변이 |
|---|---|---|
| 여덟 줄을 넘는 보관한 줄을 모두 가상 목록으로(그린 행은 보이는 만큼) | `hbs_view_run` `uxr_w3l::every_kept_line_is_in_the_list_and_only_those_in_view_are_drawn` | 마지막 여덟 줄만 주기, 모든 행을 짓기 |
| 한도를 넘긴 뒤 첫 줄이 밀려난 줄의 수를 말함 | `hbs_station` `monitor_history_distinguishes_transport_gaps_reported_loss_and_its_own_eviction`(고침), `hbs_view_run` `uxr_w3l::the_first_row_says_how_many_lines_are_no_longer_kept` | `pop_front` 때 줄 수를 더하지 않기, 유실 수를 합치기 |
| 청한 읽기의 답이 값을 싣고 기록 사건의 값과 같음 | `hbs_cli` `manual::manual_idle_read_and_write_use_a_pinned_record_and_only_the_admitted_bytes`(넓힘) | `Active::recorded`를 부르지 않기(빈 `readings`) |
| 청하지 않은 답이 앞과 같은 바이트 | `hbs_wire` `manual_values::a_manual_read_asks_for_its_values_and_its_answer_holds_them`, 앞의 `monitor.rs` 손 기준 | 청하지 않아도 `"readings":[]`를 쓰기 |
| 결과를 차례로, 읽기의 줄에 값·출처·원천·시계, 거부된 읽기에 값 없음 | `hbs_view_monitor` `results::a_result_shows_its_request_outcome_event_and_only_the_values_it_read`, `the_panel_draws_the_results_of_the_connection_it_has` | 오래된 것을 위로, 거부에 앞 결과의 값 |
| 열일곱째가 넘친 수의 줄을 만듦 | `hbs_station` `the_manual_results_of_a_connection_are_kept_in_their_order`, `hbs_view_monitor` `the_results_past_the_bound_are_counted_in_one_line` | `dropped`를 세지 않기 |
| 연결이 바뀌면 빔 | 위의 `hbs_station` 시험, `the_panel_draws_the_results_of_the_connection_it_has` | `answered(Connect)`에서 비우지 않기 |

2. **정직성.** 밀려난 줄은 보관한 줄이 하나도 없어도 수로 말한다. 값 없는 `done` 읽기는 `알 수 없음(엔진이 읽은 값을 알리지 않음)`이다. 청했지만 거부·실패·결과 불명인 읽기의 답에 `readings`가 없는 것은 `hbs_cli`의 `manual_exchange_refusals_timeout_driver_exit_and_control_eof_preserve_the_original_outcome`에 더한 단언이 본다.
3. **전송.** 손 대화록의 왕복은 위와 같다. 거절은 `manual_values::a_verb_asks_for_no_values_and_only_a_done_answer_holds_them`(변이: `check`를 읽기나 쓰기 한쪽에서 빼기), 청하지 않은 답의 값은 `hbs_engine_client` `bench::a_manual_reads_values_come_only_to_the_request_that_asked`(변이: `taken`을 늘 참으로)다.
4. **새 글.** 두 언어의 짝이고 영어는 단수·복수를 가른다. 언어 원본·전수 시험은 핵심 gate 안에서 돌았다. 나머지 새 시험의 변이: `new_lines_follow_at_the_end_and_leave_a_reader_in_place`(`keep_in_view`를 빼기), `a_line_is_chosen_and_copied_as_received`(고른 줄을 목록의 자리로 기억하기), `a_lines_tooltip_says_when_its_batch_was_observed_and_on_which_clock`(시계 이름 빼기). 변이는 이름만 붙였고 코드를 바꿔 돌려 보지는 않았다.
5. **핵심 gate.** 첫 회차의 끝 커밋 a4eefba0에서 PASS. 수정 회차에서는 돌리지 않았다(ADR 0073의 결정 4).

## 설계 결정과 이유

- **수동 결과의 자리.** 계약은 "모니터 스냅샷"이라 적었고 나는 앞의 `last_manual`의 자리인 `BenchSnapshot::manual_results`에 두었다. 수동 조작은 벤치 연결에만 있고 배치마다 바뀌는 스냅샷과 따로 바뀐다.
- **콘솔의 목록을 이 크레이트에.** 키트의 `VirtualList`는 고르지 않고 끝으로 스크롤하거나 자리를 지키는 길이 없고 `hbs_ui`는 범위 밖이다. 그래서 gpui의 `uniform_list`로 `Console` 엔티티를 지었다. 줄을 패널에 복사하지 않고 보이는 행만 모니터에서 읽는다.
- **줄의 번호.** 고른 줄은 밀려난 줄까지 센 번호로 기억한다. 한도가 앞을 밀어내도 다른 줄을 가리키지 않는다.
- **`readings`의 상한 없음.** 필드 수는 타입 선언이 정한다. 잘라서 싣지 않는다.
- **시뮬레이션의 값과 섞지 않음.** 시뮬레이션 실행의 값을 보이고 연결이 없으면 수동 결과를 그리지 않는다.

## gate 출력

수정 회차라 핵심 gate는 돌리지 않았다. 이번에 바꾼 크레이트(`hbs_view_run`)와 범위 파일의 `crate` 넷, 그리고 실행 패널을 쓰는 `hbstudio`를 돌렸다. 첫 회차에만 바꾼 크레이트(`hbs_wire`, `hbs_engine_client`, `hbs_cli`, `hbs_station`, `hbs_runs`, `hbs_view_monitor`)는 다시 돌리지 않았다: 코드가 a4eefba0과 같다. 흔들린 시험은 없었다.

```
tools\cargo.ps1 fmt --all --check                                                                                                   exit 0
tools\cargo.ps1 clippy -p hbs_view_run -p hbs_sim -p hbs_simhost -p hbs_link -p hbs_view_results --all-targets --all-features         exit 0
tools\cargo.ps1 build -p hbs_testkit -p hbs_simhost -p hbs_driver_std -p hbs_cli -p hbs_knowledge_mcp -p hbs_control_mcp --all-features --bins --examples   exit 0
tools\cargo.ps1 test -p hbs_view_run -p hbs_sim -p hbs_simhost -p hbs_link -p hbs_view_results --all-features --no-fail-fast          exit 0
  test result: ok. 85 passed; 0 failed (hbs_view_run의 tests), 9 passed (그 단위 시험), 나머지 대상도 모두 ok
tools\cargo.ps1 test -p hbstudio --all-features --no-fail-fast                                                                        exit 0
  test result: ok. 507 passed; 0 failed (hbstudio의 tests), 나머지 대상도 모두 ok
```

첫 회차의 핵심 gate 다섯 번(끝 PASS)과 흔들린 시험 둘은 a4eefba0의 보고에 있다.

## 계약과 다른 점, 남은 것

- 수동 결과의 자리(위)만 계약의 글과 다르다.
- **루프백.** 값의 실제 엔진 시험은 수동 조작이 벤치에만 있어 시뮬레이션으로는 할 수 없다. 이미 있는 시험의 127.0.0.1 대본 상대에 교환 하나를 더했다. 새 시험이나 새 소켓은 없다. 지시의 "실제 엔진은 시뮬레이션만"과 어긋나는지 주도 세션이 본다.
- **GUI 실물 확인.** 장면 도구로 `uc07-debug`의 출력 탭과 `uc10-monitor`의 수동 결과를 찍어 봤다(한국어 어두움, 영어 밝음). 시뮬레이션에는 수동 결과가 없고 이 장면의 실행이 콘솔 줄을 내는지는 확인하지 않아서, 커밋하지 않은 장면 코드로 손 값을 station에 넣고 찍은 뒤 되돌렸다. 그래서 그림은 배치만 보인 것이고 실제 실행의 증거가 아니다. 이 확인에서 수동 결과의 열이 표와 어긋난 것을 찾아 고쳤다. 새 장면은 더하지 않았다.
- **소유자 확인 필요(ACC-7.51).** 낮은 아래 패널에서 수동 결과가 두 줄쯤만 보이는 것, 줄의 툴팁.

## 의존성과 lock 변경

없음.

## 문서에 고칠 것

- `docs/architecture/code-map/app.md`: `hbs_view_run`의 `panel.rs` 행의 출력 탭(`output_bar`)은 새 `console.rs`의 `Console`이다. `hbs_view_monitor`의 "마지막 수동 기록"은 수동 결과의 목록이고 새 파일 `results.rs`가 있다.
- `docs/spec/functional-spec.md`와 설명서: 출력 탭이 보관한 줄 전부와 밀려난 수를 보이고 줄 앞의 시계와 시각이 툴팁으로 갔다는 것, 모니터의 수동 결과 목록과 읽은 값.
- `docs/spec/ux.md` 7.2절: 새 글 셋(`알 수 없음(엔진이 읽은 값을 알리지 않음)`, `읽은 필드 없음`, 콘솔 툴팁의 `관찰 {시각} · {시계} 시계`)과 콘솔 줄의 키(고르기, Ctrl+C).
- `docs/interfaces/hbs_station.md`의 「계약 변경 UXR-C4」: 수동 결과의 자리 `BenchSnapshot::manual_results`.
- `docs/interfaces/hbs_view_run.md`의 「BB3-FIX-REST」: 시험 `output_taller_than_its_tab_shows_the_kit_bar`가 지금 코드에 없다(이 꾸러미 앞부터).

## 리드에게 요청

없음. 첫 회차의 요청 넷은 판정이 끝났다(`packages/UXR-W/judgment.md`의 「UXR-W3L」).

REPORT UXR-W3L 94069225b5a84fcfcf6bffe463b03e3d62f2146c gate=NOT-RUN
