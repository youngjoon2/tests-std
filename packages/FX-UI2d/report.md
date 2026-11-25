# FX-UI2d 보고
- rev: 16 | package: FX-UI2d | status: done
- branch: pkg/FX-UI2d | commit: f6bdffbb37b9f3296536872af4c098c349969241 | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

## 변경 요약

괄호 안은 고치기 전 코드에서 그 시험이 어떻게 실패하는지(변이)다.

**1. 정지한 실행의 결과 화면 (판단 D-1의 화면 몫, FX-STOP 요청 3)**
- **`TestResult::stopped`: 고침.**
  - 결과 보기의 끊긴 테스트 행은 `시뮬레이션 실행 · 중단(정지) · Power on`, `중단(두 번째 정지)`다.
  - 영어는 `Aborted (Stop)`, `Aborted (Second stop)`다.
  - `ResultRowRecord::word`도 그 글이고 `verdict`는 `Aborted` 그대로다.
  - 시험: `hbs_view_results` `results::fx_ui2d::a_stopped_run_shows_its_cut_and_unrun_tests_its_stops_and_its_node_error`, `a_test_both_stops_came_in_is_aborted_by_the_second_stop` (변이: 이유 없는 `· 중단 ·`이라 기대한 행이 없다).
- **`RunResult::not_run`: 고침.**
  - 그 파일의 들어간 테스트 뒤에 `시뮬레이션 실행 · 미평가(정지) · Output is off` 행이 온다(Info 아이콘).
  - 행은 `ShownRecord::unrun`(`UnrunRowRecord`)이고 세부는 `two.hbt · 줄 20 · <연결 상태>`다.
  - Enter(`ResultsView::go_to_unrun`)는 그 `test` 줄을 `request_line`에 넘긴다.
  - 시험: 위 두 시험, `enter_on_an_unrun_test_asks_for_its_test_line` (변이: 행이 없고 Enter가 줄을 요청하지 않는다).
- **`RunResult::stops`: 고침.**
  - 원인 행 다음에 Warning 행이 온다: `정지 · two.hbt · 줄 12 · 기록 · 5 ns · 가상`, `두 번째 정지 · 위치 없음 · 기록 · 9 ns · 가상`.
  - 시험: 위 두 시험 (변이: 행이 없다).
- **`RunResult::node_errors`: 결과 보기 쪽은 이의(이미 보임)이고, 지키는 시험을 남겼다.**
  - FX-UI2b부터 원인 행(`RunResults::problems`)이 같은 `node_error` 줄을 보인다.
  - 정지한 기록에서는 `노드 오류 · 줄 15 · teardown · teardown_expired · 기록 · 사건 5 · 시뮬레이션`이 보인다. 첫 시험이 이 줄을 지킨다.
- **실행 패널의 정지 끝: 고침.** 끝난 실행의 기록이 있으면 `정지 완료` 줄 아래에 상태 라벨이 온다. 노드 오류는 실행 패널에 새로 보인다.
  - `중단(정지) · Power on`(Warning)
  - `미평가(정지) · Output is off`(Info)
  - `노드 오류 · two.hbt · 줄 15 · teardown · teardown_expired`(Error)
  - `정지 · two.hbt · 줄 12`, `두 번째 정지 · 위치 없음`(Warning)
  - 종류마다 `END_FACTS_MAX`(8)줄까지 보이고, 나머지는 `외 <n>건 · 결과에 있음` 한 줄로 센다.
  - 시험: `hbs_view_run` `run::fx_ui2d::a_stopped_run_ends_with_its_cut_and_unrun_tests_its_node_error_and_its_stops`(두 언어, 두 기록), `many_unrun_tests_are_counted_beyond_the_panels_bound` (변이: `정지 완료`만 있어 그 라벨의 선택자가 없다).
- **손 기록.** `hbs_runs::fixtures`의 `STOPPED_RECORD`, `SECOND_STOP_RECORD`(기록 판 2, 손으로 씀)다. 시험은 이 기록을 실행 폴더에 쓰고 디스크에서 연다.
  - 결과 보기: `Runs::open_record`
  - 실행 패널: `fixtures::read_record`와 `fixtures::stopped`

**2. 기록 삭제와 기록 걷기의 팔레트 명령 (FR-GAP-17, FX-UI1b 요청 1): 고침.**
- **보기의 표면.** `hbs_view_results`에 `RecordAction`(일곱), `ResultsView::action_reason(action) -> Option<UiPhrase>`, `ResultsView::perform(action, cx)`를 더했다.
- **단추.** 결과 보기의 단추는 `Button::unavailable(쓸 수 없음(이유))`로 꺼진다. 전에는 이유 없는 `disabled`였다.
- **조립.** `COMMANDS_WAVE2`가 21개에서 28개가 됐다. 하는 일은 `perform`, 가용성은 `action_reason`이다. 더한 명령:
  - `결과: 선택한 기록 삭제`
  - `결과: 기록 걷기 계속`
  - `결과: 기록 걷기 Step Over`, `결과: 기록 걷기 Step In`, `결과: 기록 걷기 Step Out`
  - `결과: 기록 끝으로`
  - `결과: 기록 위치의 원본 줄`
- **시험.**
  - `hbstudio` `fx_ui2d::palette::the_palette_reaches_the_results_buttons_with_their_reasons`
    - 기록이 없으면 일곱 모두 `쓸 수 없음(고른 기록 없음)`이다.
    - 정지한 기록을 열면 일곱 모두 켜진다.
    - `결과: 기록 끝으로` 뒤에 걷기 다섯은 `쓸 수 없음(기록 끝)`, 원본 줄은 `쓸 수 없음(고른 기록 위치에 원본 줄 없음)`이다.
    - 삭제는 확인 겹침 `hbstudio.remove-record.1`을 연다.
    - 변이: 팔레트에 그 행이 없어 `no palette row`로 실패한다.
  - `the_results_rows_are_in_the_windows_language`(영어 창).
  - `hbs_view_results` `the_palettes_record_actions_say_the_buttons_reasons_and_do_what_they_do`: 단추의 `…-unavailable:쓸 수 없음(…)` 선택자를 본다 (변이: 그 선택자가 없다).
  - `scenario::commands`는 `COMMANDS_WAVE2.len()`으로 세어 그대로 통과한다(주석만 고침).

**3. 한 언어 장치의 남은 자리 (FX-UI1b 요청 3): 고침. `LEFT_TO_OTHERS`와 `LEFT_TO_OTHERS_MORE`를 지웠다.**
- **화면 언어로 고친 자리.**
  - `hbs_assist/src/display.rs` `self.korean`: 행이 두 언어의 짝(`HostMessage`)을 쥐고, `body_in`이 그 짝에서 읽는다.
  - `display.rs` `error.to_string()`, `peer.rs` `e.to_string()` 두 곳: `HostMessage::transport(머리, 고장)`이 두 언어의 머리 아래 고장의 원문을 쓴다.
    - 원문은 `operation · kind의 Debug · detail · 경로 · 남긴 바이트`다.
    - 이를 위해 `hbs_agent::acp`에 `TransportError`, `TransportErrorKind`(`hbs_rpc`의 `Error`, `ErrorKind`)를 다시 내보냈다(넓힘).
  - `hbs_runs/src/load.rs` `{error}` 두 곳: `<n>행 · 기록 줄이 아님(<WireError의 Debug>)` / `Line <n> · Not a record line (…)`이다. `hbs_wire`가 dev 의존뿐이라 갈래마다 낱말을 쓸 수 없었다.
  - `hbs_view_monitor/src/form.rs` `{e}`, `form/direct.rs` `{e}` 두 곳: `<인자> · 보낼 수 없는 값(<철자>)` / `Value cannot be sent (…)`.
- **시스템의 글로 옮긴 자리.**
  - `hbs_runs/src/reviewed_input.rs`의 두 곳: 수락 기록 파일의 운영체제 I/O 오류다.
  - `hbstudio/src/assembly_assist.rs` `e.to_string()`: 키트가 창의 언어로 지은 그리기 실패다(`hbs_view_command/src/author.rs`와 같은 꼴).
- **시험.**
  - `surface::one_language::the_screen_crates_read_no_half_of_a_pair_and_no_display_of_unknown_language`: 목록 없이 통과한다.
  - `hbs_assist` `tests::a_host_row_and_a_transport_fault_read_in_each_language` (변이: 한국어 글이 `write: Write: … [excerpt: …]`).
  - `hbs_runs` `load::input_reads::a_line_that_is_no_record_line_is_said_in_both_languages` (변이: `3행 · Expected a JSON object`).
  - `hbs_view_monitor` `form::tests::a_value_the_wire_cannot_carry_is_said_in_the_windows_language`. 지금의 `Value`로는 이 갈래에 닿을 수 없어 글 함수를 직접 본다.

**4. 행의 글 복사 (FR-UXB-13의 뷰 몫, FX-UI1b 요청 4)**
- **결과 행: 이의(키트 트리라 이미 동작).** 이력 행의 글에는 폴더 경로가 있다. 지키는 시험: `ctrl_c_copies_the_chosen_history_row_with_its_folder_and_a_record_row`.
- **대화 기록: 고침.**
  - 고른 행이 생겼다. 누르거나, 포커스가 있을 때 위·아래·Page·Home·End로 고른다.
  - Ctrl+C는 그 행이 속한 메시지 본문 전체를 복사한다(72자 조각이 아니다).
  - 권한 카드의 행이면 카드의 줄 전부를 복사한다.
  - 시험: `hbs_view_conversation` `tests::ctrl_c_copies_the_message_or_card_of_the_chosen_history_row` (변이: 클립보드가 그대로다).
- **팩 목록과 상세: 고침.** `set_copy_text`를 달았다.
  - 시험: `manager::tests::a_chosen_pack_shows_its_detail_and_its_state_has_an_icon`의 끝에 단언을 더했다 (변이: 클립보드가 바뀌지 않는다).
- **무장 근거 트리: 이의(키트 트리라 이미 동작).** 지키는 시험: `hbs_view_bench` `approval::tests::ctrl_c_copies_the_chosen_evidence_row`.

## 수용 기준별 근거
1. **공통 4절 1.** 위 목록에 지적마다 고침과 시험과 변이, 또는 이의를 적었다.
   - 이의는 셋이다: 결과 보기의 노드 오류, 결과 행 복사, 근거 트리 복사. 모두 지키는 시험이 있다.
   - 범위 밖이라 요청한 지적은 없다.
2. **공통 4절 2.** D-1의 화면 몫을 계약 문서에 적었다. 절은 파일 끝이 아니라 다루는 절 곁에 두었다.
   - `hbs_view_results.md`: 「FX-UI2 · 실행의 문맥과 원인」 아래, 「5단계 기록 걷기와 정리」 아래, 「표시 순서와 시험」의 복사 문단.
   - `hbs_view_run.md`: FX-UI2의 「끝난 까닭」 항목 아래.
   - `hbs_runs.md`: 「결과의 문맥과 원인」 아래.
   - `hbstudio.md`: 49.11.1, 「한 언어 장치의 남은 자리」.
   - `hbs_assist.md`, `hbs_agent.md`, `hbs_view_conversation.md`, `hbs_view_packs.md`, `hbs_view_bench.md`, `hbs_view_monitor.md`: 해당 절 곁.
3. **공통 4절 3.** 모두 창 없는 gpui 시험이다(`text:`·`status:` 선택자, 프레임, 클립보드, 모델 사건). 사람, 장비, 스크린샷, sleep, 합성 입력은 쓰지 않았다.
4. **공통 4절 4.** 핵심 gate PASS.
5. **지시의 수용 기준.** 손 기록(판 2)을 실행 폴더에서 열어 결과 보기와 실행 패널 둘 다에서 그린 글로 확인했다: `중단(정지)`, `중단(두 번째 정지)`, `미평가(정지)`, 정지 줄, 노드 오류 행.

## 설계 결정과 이유
- **낱말은 모델에 둔다.** 두 뷰는 서로 의존할 수 없다. 그래서 `hbs_runs`에 `stop_text_in`, `not_run_text_in`, `aborted_by_stop_in`, `not_run_verdict_in`을 두었다. `hbs run`의 결과 줄과 같은 낱말이다.
- **`NotRunReason`은 철자로 가른다.** FX-ENG2가 이유를 더해도 병합이 컴파일을 깨지 않는다. 새 이유는 `이 버전이 모르는 값 <철자>`로 보이고 숨지 않는다.
- **돌지 않은 테스트는 결과 행이 아니다.** `NotEvaluatedReason::Stopped`가 아직 없어 `UnrunRowRecord`를 따로 두었다. `EarlierError`를 지어 넣지 않았다. 줄 비교와 Enter는 결과 행과 같은 길(`RowRef::Unrun`)이다.
- **정지 행은 원인 행 다음이다.** 실행이 그렇게 끝난 원인이다.
- **실행 패널은 한도를 둔다.** 패널의 줄은 가상 목록이 아니다. 줄은 결과의 포인터나 언어가 바뀔 때만 `show`에서 짓고, 그리기에서 짓지 않는다.
- **단추와 팔레트의 이유는 한 함수다.** `action_reason`이다. 결과 패널에 포커스가 있을 때 디버그 명령이 기록을 걷는 5단계의 길은 그대로다.
- **팔레트 명령은 `COMMANDS_WAVE2`에 넣었다.** `lib.rs`가 범위 밖이라 새 표를 내보낼 수 없다. 그래서 그 표의 길이가 21에서 28로 바뀌었다(공개 표면). 쓰는 곳은 조립과 `len()`뿐이다.
- **대화의 위·아래는 고른 행을 옮긴다.** 전에는 맨 위 행을 스크롤했다. 다시 지은 기록의 같은 자리가 다른 행이면 고른 행을 지운다. 다른 행을 대신 고르지 않는다.
- **`ConversationRow`의 비공개 칸 `korean`을 `host: Option<HostMessage>`로 바꿨다.** 공개 칸 `body`는 그 영어 그대로다.

**새 화면 라벨**(영어 / 한국어). 새 상태 낱말은 없다. 쓴 상태 낱말은 `중단`, `미평가(이유)`, `쓸 수 없음(이유)`, `정지 완료`, `알 수 없음`이다.
- `Stop` / `정지`, `Second stop` / `두 번째 정지`
- `Aborted ({reason})` / `중단({reason})`, `Not evaluated ({reason})` / `미평가({reason})`
- `{word} · {place} · Record · {time} · {clock}` / `{word} · {place} · 기록 · {time} · {clock}`
- `No position` / `위치 없음`
- `Node error · {place} · {phase} · {cause}` / `노드 오류 · …`
- `{n} more in the results` / `외 {n}건 · 결과에 있음`
- `Line {n} · Not a record line ({spelling})` / `{n}행 · 기록 줄이 아님({spelling})`
- `{what} · Value cannot be sent ({spelling})` / `{what} · 보낼 수 없는 값({spelling})`
- 팔레트 제목 일곱:
  - `Results: Delete selected record` / `결과: 선택한 기록 삭제`
  - `Results: Continue the record walk` / `결과: 기록 걷기 계속`
  - `Results: Record walk Step Over` / `결과: 기록 걷기 Step Over`
  - `Results: Record walk Step In` / `결과: 기록 걷기 Step In`
  - `Results: Record walk Step Out` / `결과: 기록 걷기 Step Out`
  - `Results: Go to end of record` / `결과: 기록 끝으로`
  - `Results: Source line of the record position` / `결과: 기록 위치의 원본 줄`
- 단추의 이유는 모두 있던 글이다.

## gate 출력
```
[gate] Selection: owners of changed files [hbs_agent, hbs_assist, hbs_runs, hbs_view_bench, hbs_view_conversation, hbs_view_monitor, hbs_view_packs, hbs_view_results, hbs_view_run, hbstudio]; crate entries [hbstudio]; readers of changed files [hbstudio (docs/interfaces/hbstudio.md)]; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 12 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1580 file(s) from 60 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 413 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```
- 전체 로그는 `D:\hbstudio-wt\g2\target\fxui2d-gate1.log`다.
- gate가 돈 작업 트리를 그대로 커밋했다. 커밋 뒤 작업 트리는 깨끗하다.

## 계약과 다른 점, 남은 것
- **범위 밖(지시).** FX-MRG2 요청 1(뿌리에서 쓴 경로의 표시)은 하지 않았다.
- **이의 셋.** 위에 적었다. 고치지 않고 지키는 시험만 더했다.
- **바꾼 기존 시험.** 팩 시험에 복사 단언을 더했다. `scenario::commands`는 주석만 고쳤다.
- **`hbstudio.md`의 FX-UI1b 절.** 그 절의 「기록 삭제와 기록 걷기는 넣지 않았다」와 `LEFT_TO_OTHERS` 문장은 그대로 두었다. 파일 끝 근처라 다른 꾸러미의 병합과 겹칠 수 있다. 지금의 사실은 49.11.1과 「한 언어 장치의 남은 자리」가 적는다.
- **루트 `fixtures/`.** 바꾸지 않았다. 새 손 기록은 `crates/hbs_runs/src/fixtures/stopped.run.jsonl`, `second-stop.run.jsonl`이다.
- **소유자 확인 필요.**
  - 실행 패널의 끝 사실 줄의 배치와 길이
  - 결과 보기의 꺼진 단추 모양과 툴팁
  - 대화 기록의 고른 행 배경과 누름
  - 결과의 정지 행과 돌지 않은 테스트 행의 차례

## 의존성과 lock 변경
없음. `Cargo.toml`과 `Cargo.lock`은 그대로다. 다시 내보낸 타입 둘은 이미 있는 의존인 `hbs_rpc`의 것이다.

## 리드에게 요청
1. **`NotEvaluatedReason::Stopped`(FX-ENG2)가 병합되면.** 판정 줄의 미평가 이유로 `hbs_view_results/src/words.rs`의 `verdict_reason`에 `정지` / `Stop`을 더해야 한다. 그 전에는 `미평가(이 버전이 모르는 값 stopped)`로 보인다.
2. **`NotRunReason`의 새 이유(FX-STOP 요청 2).** `hbs_runs::not_run_text_in`에 그 낱말을 더해야 한다. 그 전에는 `이 버전이 모르는 값 <철자>`로 보인다.
3. **`hbs_wire::WireError`의 두 언어 글.** `hbs_runs`, `hbs_view_monitor`, `hbs_cli`가 따로 말하거나 `Debug`를 붙인다. `text_in(Language)`이 있으면 한 곳에서 말할 수 있다. 그 크레이트의 계약 변경이다.
4. **설명서.** 다음 흐름을 적는 일이다.
   - 결과의 정지 행과 돌지 않은 테스트
   - 실행 패널의 끝 사실
   - 팔레트의 결과 명령 일곱
   - 대화 기록의 고른 행과 Ctrl+C
   - 팩 목록의 Ctrl+C

REPORT FX-UI2d f6bdffbb37b9f3296536872af4c098c349969241 gate=PASS
