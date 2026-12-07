# UXR-W3L 보고
- rev: 24 | package: UXR-W3L | status: done
- branch: pkg/UXR-W3L | commit: a4eefba08275bed29bafa1b3fb6d8dcfa6d5488a | gate: PASS

## 변경 요약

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
5. **핵심 gate PASS.**

## 설계 결정과 이유

- **수동 결과의 자리.** 계약은 "모니터 스냅샷"이라 적었고 나는 앞의 `last_manual`의 자리인 `BenchSnapshot::manual_results`에 두었다. 수동 조작은 벤치 연결에만 있고 배치마다 바뀌는 스냅샷과 따로 바뀐다.
- **콘솔의 목록을 이 크레이트에.** 키트의 `VirtualList`는 고르지 않고 끝으로 스크롤하거나 자리를 지키는 길이 없고 `hbs_ui`는 범위 밖이다. 그래서 gpui의 `uniform_list`로 `Console` 엔티티를 지었다. 줄을 패널에 복사하지 않고 보이는 행만 모니터에서 읽는다.
- **줄의 번호.** 고른 줄은 밀려난 줄까지 센 번호로 기억한다. 한도가 앞을 밀어내도 다른 줄을 가리키지 않는다.
- **`readings`의 상한 없음.** 필드 수는 타입 선언이 정한다. 잘라서 싣지 않는다.
- **시뮬레이션의 값과 섞지 않음.** 시뮬레이션 실행의 값을 보이고 연결이 없으면 수동 결과를 그리지 않는다.

## gate 출력

```
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_cli, hbs_engine_client, hbs_runs, hbs_station, hbs_view_monitor, hbs_view_run, hbs_wire, hbstudio]; crate entries [hbs_sim, hbs_simhost, hbs_link, hbs_view_results]; readers of changed files [hbs_cli (fixtures/s16/control/manual-values.transcript), hbs_engine_client (fixtures/s16/control/manual-values.transcript), hbs_wire (fixtures/s16/control/manual-values.transcript)]; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 8 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 3360 file(s) from 84 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 982 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, links, vendor, layers, scans, dependencies, clippy, tests)
```

핵심 gate를 다섯 번 돌렸다. 정책은 건드리지 않았다.

1. `FAIL [scans]`: 시험의 글 리터럴에 전송 이름 `output_parent`. 시험을 고쳤다.
2. PASS(첫 커밋 62fc48f8). 핵심 gate의 선택에 `hbstudio`가 없어 따로 돌렸더니 `hbstudio`의 `surface/one_language.rs`가 실패했다: 수동 결과 낱말의 옛 자리(`form.rs`)를 글로 찾는다. 둘째 커밋이 새 자리(`results.rs`)로 고쳤다.
3. `FAIL [tests]`: `hbs_cli` `control::handshake_alone_matches_the_hand_transcript`(`lease.rs:38`, `transport ended`).
4. `FAIL [tests]`: `hbs_simhost` `bundle_b::a_session_writes_the_same_lines_twice_and_whenever_its_credit_comes`(`sessions.rs:454`, `Ended(StdoutClosed)`).
5. PASS(끝 커밋, `hbstudio`의 시험 포함).

3과 4는 고치지 않았고 다음 실행에서 통과했다. 원인은 조사하지 않았다. 두 시험은 이 꾸러미가 바꾼 동작을 지나지 않고 그때 다른 worktree의 시험이 함께 돌고 있었다. 3은 판정 문서가 적은 `fx_live`의 실패와 같은 자리, 같은 글이다.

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

1. 새 글(「문서에 고칠 것」의 셋)을 받아들일지.
2. 위 루프백 시험의 확장을 받아들일지.
3. 흔들리는 시험 후보 둘(gate 출력의 3, 4)을 LOAD 무리에.
4. 화면 크레이트를 고치는 꾸러미의 범위 파일에 `crate hbstudio`: 이번처럼 조립의 원본 시험이 핵심 gate에서 빠진다.

REPORT UXR-W3L a4eefba08275bed29bafa1b3fb6d8dcfa6d5488a gate=PASS
