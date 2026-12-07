# UXR-W3J 보고
- rev: 24 | package: UXR-W3J | status: done
- branch: pkg/UXR-W3J | commit: 4ee2b3bc159c92619ef74d770225b6468ab1777f | gate: PASS

## 변경 요약
수정 회차 2(`fix-2.md`, 검토 12eabc53):
- **F1 [주요] 고침.** 회차가 시작할 때 표시를 켜는 슬롯을 그 반복 노드 안의 모든 이름(`let`과 안쪽 `for each` 변수, `names_in`)으로 넓혔다(`walk.rs`의 `round`). 바깥 반복의 새 회차에서 안쪽 반복이 그 회차에 시작하기 전이면 안쪽 반복 변수와 안쪽 `let`은 `Empty`(아직 닿지 않음)다. 자기 반복 변수는 곧 채워져 그 회차의 값이다. 반복 밖에서 본 반복 안 이름의 규칙(끝난 반복은 마지막 회차가 남긴 상태 그대로, 그 줄이 이름 붙인 줄)과 함께 `hbs_engine.md` 「꾸러미 UXR-W3J」에 적었다. 시험: 엔진 `names::an_inner_loops_variable_is_not_reached_in_a_new_outer_round`(변이: 표시를 `lets_of`로만 켜면 바깥 둘째 회차에서 `b`가 12 V로 보여 실패함을 돌려 확인하고 되돌림), 실제 엔진 `hbs_cli` `fx_live::an_inner_loops_names_are_not_reached_in_a_new_outer_round`(바깥 두 회차의 중단점에서 `a`는 `"1"`, `"2"`, `b`와 `c`는 `empty`이고 값 없음). 호스트의 두 회차 시험은 같은 도우미(`names_at_breakpoints`)를 쓰게 정리했다.
- **F2 [경미] 고침(화면)과 계약과 다른 점으로 드러냄.** 반복 변수를 복사한 `let`은 엔진이 쥔 출처가 없어 전송에 `origin`이 없다(기록의 그 `let` 줄도 같다). 엔진은 장비·코드 명령이 준 값마다 출처를 주므로, 출처 없는 `let` 값은 계획이 적은 값의 복사다. 화면은 `알 수 없음` 대신 반복 변수와 같은 `없음(계획이 적은 값)`을 보인다(`inspection.rs`의 `name_text`). `hbs_wire.md`·`hbs_view_run.md` 「꾸러미 UXR-W3J」와 아래 「계약과 다른 점」에 적었다. 시험: 뷰 `the_names_and_the_stop_cause_are_drawn_as_the_engine_gave_them`에 `copy` 줄(두 언어).
- **F3 [경미] 고침.** `unfilled`의 오류 갈래가 `goes_on`(정리)을 먼저 보고 멈추는 부분에서만 멈춤 메모를 적는다. 정리에서는 쌓이지 않는다. 이 내부 상태는 들여다보기로 드러나지 않아 직접 시험은 없다(읽어서 확인: 남은 메모 쓰기 자리 `note_stop`, 표본, `judged_line`, 슬롯 끝은 모두 멈춤이 있을 때만 적고 `stop_now`가 비운다).
- **F4 [경미] 고침.** 엔진 시험 `names::a_cause_belongs_to_its_failure_halt_only`: 실패 멈춤(까닭 있음) → 계속 → 다음 테스트의 중단점에서 까닭 없음 → 한 걸음 뒤 일시 정지(`Paused`)에서 까닭 없음. 잡는 변이: `Debugger::change`의 비움이나 들여다보기의 단계 거름이 빠짐.

이전 회차:
- **F1(수정 회차 1) — 고침.** 반복의 새 회차가 시작하면(`walk.rs`의 `round`) 그 반복 노드 안의 `let` 슬롯에 "앞 회차의 것" 표시를 켜고(`Slots::begin_round`), 이 회차에서 그 슬롯이 쓰이면(`Slots::set`) 끈다. 들여다보기(`binding_state`)는 표시가 켜진 슬롯을 `Empty`(아직 닿지 않음)로 싣는다: 앞 회차의 값이나 까닭을 싣지 않는다. 걷기가 슬롯을 읽는 방식은 그대로다(표시는 들여다보기만 읽음). 반복 변수는 그 회차의 값이다. 규칙은 `hbs_engine.md`의 「꾸러미 UXR-W3J」에 적었다. 시험: 엔진 `names::a_loop_rounds_let_is_not_reached_until_it_runs_in_that_round`(둘째 회차의 `let` 앞 중단점에서 `Empty`, 반복 변수 12 V, 그 줄을 넘으면 12 V. 변이: 표시를 켜지 않으면 첫 회차의 9 V가 보여 실패함을 돌려 확인하고 되돌림), 실제 엔진 `hbs_cli` `fx_live::a_second_rounds_let_is_not_reached_before_it_runs_in_that_round`(`hbs.exe engine` + `hbs-sim.exe`, 두 회차의 중단점에서 `seen`이 `empty`이고 값 없음, `level`은 `"9"`, `"12"`), 단위 시험 `a_slot_is_its_names_state_and_a_sensitive_one_gives_no_value`에 앞 회차 값·까닭이 `Empty`가 되는 줄을 더함.
- 요청 2(순서 기대)는 이름 붙은 한계로 문서에 적었다. 3·4는 판정대로 후속.
- **ADR 0072 묶음 J(멈춘 값) — 함.** 근거: `hbs_wire.md`·`hbs_engine.md`의 「UXR-C4」, `ux.md` 7.2, DEB-8, ACC-7.44. 확인: 아래 「수용 기준별 근거」의 시험 전부, 핵심 gate PASS. 그림: 못 찍음(아래 「GUI 실물 확인」).
- **엔진(`hbs_engine`).** `Inspection`에 `bindings: Bounded<BindingEntry>`와 `stopped_by: Option<StoppedBy>`(계약의 표면 그대로, 판정 줄 사본은 `hbs_record::VerdictEvent`).
  - 이름: `Walk::names`가 멈춘 자리의 테스트(준비·본문·정리, 부른 그룹 포함)와 그 파일의 파일 준비·정리가 이름 붙인 `let`과 `for each` 슬롯을 계획 차례로 모은다(파일 준비·정리에서는 파일 범위만, 묶음 범위에서는 묶음만, 핸들 없음). 상태는 슬롯 그대로이고 `PlanSlot::sensitive`면 늘 `Sensitive`(값 없음).
  - 멈춘 까닭: 걷기가 부분을 멈추게 한 판정 줄의 단계를 `Section`에 적고(note_stop, 창 줄 표본, 바깥 판정 줄, 이름 없는 노드의 오류 줄, 슬롯 끝), 판정 줄 없는 멈춤(동작·읽기 `done` 아님, 노드가 돌지 못함)은 그 노드 줄을 적는다. `stop_now`가 실패에서 멈출 때 디버거가 까닭(`Failure`/`Error`)·줄·판정 줄 단계를 쥐고 위치가 바뀌면 버린다. 판정 줄의 값은 `Engine`이 쥔 장부(그 실행의 통과 아닌 판정 줄 최근 256줄, 실행 시작이 비움)에서 기록에 쓴 그대로 옮긴다.
  - `Section::debug_failure`를 상자에 넣었다(`Box`): 새 필드로 `Stage::Walking`이 clippy `large_enum_variant` 문턱을 넘었기 때문이다. 동작은 같다.
- **전송(`hbs_wire`).** `DebugStart::values`, `Inspection::{bindings, stopped_by}`, `control::{BindingEntry, BindingKind, BindingState, MissingWhy, StoppedBy, StopCause, StoppedVerdict}`와 코덱(읽기·쓰기 같은 거절). 손 기준 `fixtures/s16/control/values.transcript`, `values.lines`. 정책: `wire-fields.txt`에 `bindings_omitted`, `verdicts_omitted`, `wire-keys.txt`에 `bindings`, `stopped_by`, `why`, `verdicts`, `not_known`.
- **호스트(`hbs_cli`).** `"values":true`의 디버그 시작이면 `RunBridge::with_values`로 들여다보기마다 이름과 까닭을 싣는다(값은 기록 줄의 꼴). 청하지 않으면 두 멤버가 없다.
- **클라이언트(`hbs_engine_client`).** 옮김과 거절 셋(청하지 않은 이름·까닭, 청했는데 이름 없음, `at-failure`가 아닌 멈춤의 까닭: 다시 보낸 들여다보기도 그 멈춤의 상태로 본다). 까닭 없는 실패는 받는다.
- **모델(`hbs_runs`).** `Runs::name_debug_halts()`(들여다보기와 함께만 `values`), 타입 다시 내보냄, `fixtures::spelled`.
- **화면(`hbs_view_run`).** Inspect 맨 위의 `멈춘 까닭`(실패에서 멈추고 값을 청한 멈춤), 관측자 뒤의 `이름`(머리 툴팁, 이름마다 종류·값 또는 `쓸 수 없음(이유)`·출처·원천·줄, `외 {n}개`, `이름 없음`, 청하지 않은 멈춤의 `이름 · 알 수 없음(엔진이 이름의 값을 알리지 않음)`). 멈춤이 아니면 둘 다 없다.
- **조립(`hbstudio`).** 실행 패널이 있으면 `name_debug_halts`도 부른다.
- **문서.** `hbs_engine.md`, `hbs_wire.md`, `hbs_engine_client.md`, `hbs_runs.md`, `hbs_view_run.md`, `hbs_cli.md`, `hbstudio.md`에 「꾸러미 UXR-W3J」, `fixtures/README.md`의 s16/control 표에 두 줄.

## 수용 기준별 근거
ACC-7.44 문장마다(시험 이름 · 잡는 변이):
1. "청한 디버그 시작의 멈춤이 이름마다 값과 출처, 닿지 않음, 값을 내지 못한 두 까닭, 민감의 표지를 싣고"
   - `hbs_engine` `names::a_halt_names_its_test_and_file_names_and_a_failure_its_verdict` · 다른 테스트의 이름이 섞임, 닿지 않은 이름에 값(0, 앞 값)이 들어감, 반복 변수에 출처가 붙음.
   - `hbs_engine` `names::a_let_whose_read_failed_is_missing_and_its_stop_an_error_without_a_verdict` · 읽기 실패한 `let`이 값이나 `Empty`로 보임.
   - `hbs_engine` `inspect::tests::a_slot_is_its_names_state_and_a_sensitive_one_gives_no_value` · `Failed`/`Errored` 뒤바뀜, 민감한 슬롯의 값이 나감.
   - `hbs_engine` `names::names_past_the_bound_are_counted` · 상한을 넘은 목록이 말없이 잘림.
   - `hbs_cli` `fx_live::a_failure_halt_carries_the_names_and_the_records_verdict_when_asked`(실제 `hbs.exe engine` + `hbs-sim.exe`) · 닿지 않은 이름에 값, 반복 변수에 출처.
   - `hbs_wire` `control::values::the_names_and_the_stopping_verdict_read_and_write_the_hand_bytes`, `the_hand_lines_the_codec_takes_read_and_write_back` · 멤버 누락·순서, `why` 뒤바뀜, `not_known`·`computed_from` 유실.
   - `hbs_engine_client` `live::the_names_and_the_stopping_verdict_reach_the_caller_whose_start_asked`, `hbs_runs` `runs::values::a_model_that_names_its_halts_asks_for_the_values_and_keeps_them` · `values`를 시작에서 빠뜨림(일지 대조), 이름이 호출자·모델에 가지 않음.
2. "청하지 않은 시작의 바이트가 앞과 같다"
   - `hbs_wire` `control::values::without_the_request_the_bytes_are_those_of_before` · `"values":false`나 빈 `bindings` 씀. 앞 손 기준(`fixtures/s9/live/`, `s5/control/`)의 기존 시험이 그대로 통과.
   - `hbs_cli` 같은 시험의 청하지 않은 실행(두 멤버 없음, 두 실행의 기록이 같음) · 청하지 않은 시작에 멤버를 보냄, 이름을 위해 읽기를 만듦. 기존 `fx_live::a_halt_carries_the_hand_transcripts_inspection_and_reads_nothing_for_it`도 바이트 대조로 통과.
   - `hbs_wire` `the_hand_lines_the_codec_refuses_are_refused`, `the_writer_refuses_what_the_reader_refuses` · `inspect` 없는 `values`, 짝 없는 `bindings_omitted`, `loop`의 `origin`, `empty`의 값, 중단점의 `stopped_by`를 받음.
   - `hbs_engine_client` `live::names_not_as_asked_and_a_cause_outside_a_failure_are_protocol_faults` · 청하지 않은 이름을 받음, 청했는데 이름 없음을 받음, 중단점의 까닭을 받음, 까닭 없는 실패를 거부.
3. "실패에서 멈춘 관찰이 멈추게 한 판정의 낱말, 이유, 값, 출처를 싣고 그 값이 기록의 그 판정 줄과 같다"
   - `hbs_engine` `names::a_halt_names_…`(사본 == 기록의 그 `verdict` 줄 전체) · 판정 줄을 다시 계산하거나 다른 줄을 실음.
   - `hbs_cli` `fx_live::a_failure_halt_carries_…`(실제 엔진의 `run.jsonl` 판정 줄과 단계·모드·낱말·이유·값·출처·증거·시계 대조) · 호스트 변환에서 멤버가 바뀜.
4. "패널의 이름 구역이 값이 없는 상태를 0이나 빈 글로 그리지 않고, 엔진이 알리지 않은 것을 알 수 없음으로 그린다"
   - `hbs_view_run` `run::fx_live::the_names_and_the_stop_cause_are_drawn_as_the_engine_gave_them`(두 언어 전체 줄) · 값 없는 이름을 0/빈 글로, 민감한 값 노출, 까닭이 맨 위가 아님.
   - `hbs_view_run` `run::fx_live::what_the_engine_did_not_give_is_unknown_and_a_running_run_has_no_section` · 까닭 없음/청하지 않은 이름을 빈 목록이나 통과로, 줄 없는 까닭.
   - `hbstudio` `fx_live::the_halt_shows_what_the_test_holds_its_watch_and_the_runs_values`(실제 엔진, 조립): 첫 줄 `멈춘 까닭 · 실패 · boot.hbt · 14줄`, 판정 줄의 관측 0.25 A · 측정 · 시뮬레이션, `이름 없음` · 조립이 `values`를 청하지 않음.
5. "반복 변수의 출처가 측정이나 지령으로 보이지 않는다": 엔진(`origin: None`), 호스트(출처 없음), 전송(`loop`의 `origin` 거부), 화면(`없음(계획이 적은 값)`) 위 시험들.
6. "진행 중인 실행에는 구역이 없다": `what_the_engine_did_not_give_…`(Running·StopRequested에 줄 없음), `hbstudio` `fx_live`(실행 중 줄 없음).
- 정직성: 값 없는 상태는 `쓸 수 없음(이유)`, 엔진이 주지 않은 것은 `알 수 없음`, 값마다 출처·원천, 민감은 엔진에서 값이 아예 실리지 않음(전송·기록·화면 어디에도 없음).
- 새 글: 두 언어 짝(`lang.label`/`ui_format!`), 상태 낱말은 `StatusWord`와 `hbs_schema::language::unavailable`에서 읽음. 언어 원본·전수 시험은 gate의 `hbs_cli` 시험으로 통과.

## 설계 결정과 이유
- **판정 줄의 장부를 엔진에.** 멈춘 엔진은 판정 줄의 값을 쥐지 않았다(확인). 기다리는 멈춤(창 줄의 실패는 그 순간의 읽기를 기다림)은 판정 줄과 멈춤이 다른 입력에서 일어나므로, 걷기는 단계만 적고 `Engine`이 효과에서 통과 아닌 판정 줄을 본다(효과를 바꾸지 않음). 최근 256줄의 상한은 코드 상수이고, 멈추게 한 줄은 멈춤 바로 앞이라 넘지 않는다.
- **이름의 범위는 계획 구조로.** 단계 경로의 `input`만으로는 그룹 줄의 파일을 가르지 못해 계획의 테스트·파일 범위 노드를 훑는다.
- **전송 원소는 평평하게.** 모르는 상태 철자도 멤버를 지녀야 해서 `BindingState`를 철자 표로 두고 멤버를 선택으로 했다(계약이 이름·모양을 다듬도록 허락).
- **`stopped_by`는 `wire-keys.txt`.** 계약은 `wire-fields.txt`를 적었지만 그 낱말이 `hbs_catalog`의 세션 선언 TOML 키라 gate scans가 실패했다. JSON 키로만 거부하게 옮겼다.
- **화면은 지금의 들여다보기 줄 꼴.** 표 칸, Enter·두 번 누르기 이동, Ctrl+C는 하지 않았다(남은 것).
- **민감 표지 글.** P3-C4의 가림 낱말이 아직 없어 가용성 낱말에 이유 글 `민감한 읽기 · 값 가림`을 붙였다.

## gate 출력
```
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 3823 file(s) from 90 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 1101 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, links, vendor, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것
- (수정 회차 2, F2) `hbs_wire.md` 「UXR-C4」는 `origin?`을 "`let`에는 있고 `loop`에는 없다"로 적지만, 반복 변수(또는 그 복사)를 복사한 `let`에는 `origin`이 없다. 화면은 `없음(계획이 적은 값)`을 보인다. 계약 글(`hbs_wire.md`, `ux.md` 7.2)의 정리는 주도 세션 몫이다.
- (수정 회차 2, F3) 정리 부분의 메모 미적재는 직접 시험이 없다(내부 상태).
- 검토의 「확인하지 못한 것」: `section.halt`(교환 중 들어온 오류)로 멈출 때 `step`이 뒤에 적힌 `note_at`의 줄일 수 있는지는 이번에도 시험하지 않았다.
- `stopped_by`를 `wire-fields.txt`가 아니라 `wire-keys.txt`에 넣었다(위 이유).
- 확인 못 한 것의 답: (1) 멈춘 엔진은 판정 줄 값을 쥐지 않았다 → 장부로 넓혔다. (2) 반복 다음 회차에 앞 회차의 `let` 슬롯은 걷기에서 남는다(`round`는 반복 변수만 채움). 수정 회차 1에서 멈춤의 사본은 그 회차에서 돈 값만 싣게 했다(F1). (3) 멈추게 한 줄은 판정 줄·동작·읽기·이름 없음 멈춤에서 안다. 적힌 줄이 없는 길이면 `step`이 없다.
- 이름 붙은 한계: 순서 기대의 멈춤은 그 기대의 머리 줄 단계로 적힌다(`close_events`가 `line.step`으로 `note_stop`): 결정한 판정이 머리 줄이 아닌 순서 줄이면 사본에 그 줄이 없다.
- 민감한 읽기는 엔진이 아직 돌리지 않는다(`fit.rs` `NOT_IN_THIS_STAGE`): `Sensitive`는 단위 시험과 전송 손 기준만 본다.
- 화면: `ux.md` 7.2의 칸 표, Enter·두 번 누르기로 줄 가기, Ctrl+C 복사, `기대` 칸의 원문 식은 하지 않았다(판정 행처럼 원문을 쥐지 않음). 판정 줄은 `INSPECTION_ROWS_MAX`(8)까지.
- GUI 실물 확인: `capture.ps1 -Scene uc07-debug -Language ko -Theme dark -Zoom 0`이 `Capture requires a Size { 1400px × 860px } viewport, got Size { 644px × 492px }`로 실패(이 PC의 화면 크기). 창은 남지 않았다. 몫은 창 없는 시험의 줄 대조로 닫았고 모양은 소유자 확인(ACC-7.51).

## 의존성과 lock 변경
없음.

## 문서에 고칠 것
- `docs/spec/ux.md` 7.2 「멈춘 자리의 이름」: 구현은 칸 표가 아니라 한 줄(`이름 · {이름} · {let|for each} · {값}[ · 출처] · {원천} · {파일} · {n}줄`), Enter·두 번 누르기·Ctrl+C 없음(UXR-TAIL). 민감은 `쓸 수 없음(민감한 읽기 · 값 가림)`(P3-C4 뒤). 값 없는 상태에는 출처 칸 없음. 반복의 회차 안에서 아직 돌지 않은 `let`은 `쓸 수 없음(아직 닿지 않음)`(수정 회차 1의 규칙, `hbs_engine.md`).
- `docs/spec/ux.md` 7.2 「멈춘 까닭」: 판정 줄의 꼴(`{판정} · 관측 {값} · {출처} · {원천} · {시계} · {구간} · {파일} · {n}줄`, `기대` 원문 식 없음), 줄을 모르면 `줄 알 수 없음`.
- `docs/interfaces/hbs_wire.md` 「UXR-C4」의 정책 줄: `stopped_by`는 `wire-keys.txt`.
- `docs/interfaces/hbs_engine.md` 「UXR-C4」의 「상태」(계약만)와 「확인 못 함」 세 줄: 「꾸러미 UXR-W3J」로 닫힘(새 절에 적음, 앞 절은 고치지 않음).
- `docs/spec/requirements.md` ACC-7.44 확인 칸: 자동 시험 이름(위).
- 기능 사양서·코드 지도: 엔진의 판정 줄 장부(`inspect.rs` `VerdictLedger`), `Walk::names`, `RunBridge::with_values`, `Runs::name_debug_halts`, 뷰의 `stop_lines`/`name_lines`.

## 리드에게 요청
1. F2의 계약 글: `hbs_wire.md` 「UXR-C4」의 `origin?`과 `ux.md` 7.2의 출처 칸에 "출처 없는 `let` 값(계획이 적은 값의 복사)은 `없음(계획이 적은 값)`"을 적는 것.

REPORT UXR-W3J 4ee2b3bc159c92619ef74d770225b6468ab1777f gate=PASS
