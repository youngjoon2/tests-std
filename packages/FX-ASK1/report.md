# FX-ASK1 보고
- rev: 16 | package: FX-ASK1 | status: done
- branch: pkg/FX-ASK1 | commit: abd099e9bd06021829d7b29b2092717ee33f66db | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

(조율 폴더의 report.md에는 쓰지 못했다. 하위 에이전트의 파일 쓰기가 거부되었다. 아래가 보고 본문 전체다.)

## 변경 요약
수정 회차 1(fix.md). 보고한 커밋 a62005a1, bcc5246e 위에 커밋 abd099e9 하나를 더했다.

- **F1 고침.**
  - 엔진: `run.rs`의 `person_answered`가 `late = !simulated && now >= until`을 셈한다. `walk::person_answered`는 늦은 답을 받지 않는다. 답이 무엇이든(`yes`, `no`, `confirmed`, `none`) 그 줄을 `timeout`으로 끝낸다.
  - 줄의 `t`는 물은 순간부터 답이 온 순간까지다. `TimeReached`가 늦게 온 길과 같다.
  - `Input::Stream`은 시계만 옮기고 기다림을 끝내지 않는다. 그 뒤의 답이나 `TimeReached`가 옮겨진 시계로 같은 규칙을 따른다(`hbs_engine.md` 17.8.1 「시간」).
  - 시험 `an_answer_at_or_after_the_limit_on_a_real_clock_ends_the_line_with_a_timeout`: 연습 세션에서 `until`과 `until + 1 s`에 온 `yes`/`no`(`ask`)와 `confirmed`(`operator`)를 본다.
  - 시험 `an_answer_after_a_stream_message_moved_the_clock_past_the_limit_is_a_timeout`: 벤치 꼴 세션에서 묻는 동안 `until + 1 s`의 프레임이 오고, 그 순간의 `yes`가 `timeout`이다.
- **F2 고침.**
  - 엔진 시험 `a_person_line_of_a_setup_without_an_answer_cuts_the_test_without_a_failed_setup`: 준비의 `ask`와 `operator`를 시뮬레이터 `none`과 실제 시계 `timeout`으로 돌린다. 준비의 확인과 본문의 확인이 `not_evaluated(<이유>)`이고, 막은 줄은 없고, 본문은 돌지 않고, 정리는 돈다. 접으면 판정 불가이고 `setup_failed`는 없다.
  - 엔진 시험 `an_answered_ask_of_a_setup_fails_or_passes_the_setup`: `no`는 준비 실패(오류, `earlier_error`), `yes`는 통과다.
  - 엔진 시험 `a_person_line_shows_its_text_from_the_profile`: `$dut.var.boot_banner`가 요청과 기록 줄 모두에서 `BOOT OK`다.
  - 접기 수준: `hbs_wire`의 `the_hand_record_of_the_cut_tests_folds`.
  - 명령줄 수준: `hbs_cli`의 새 실제 실행 시험이 준비의 `operator`를 돈다.
  - 검토가 이름 붙인 `test_step`의 `Stop::Operator(_) => stopped` 갈래는 동작에 영향이 없었다. `test.stop`은 테스트를 나가는 흐름만 정하고 `Error`, `Person`, 사람의 멈춤이 모두 `stopped_on_error`다. 미평가의 이유는 `run_stop`의 멈춤이 정한다. 그래서 그 구별을 지웠다(언제나 `Stop::Error`). 지금 판정을 정하는 것은 접기의 두 갈래(`unanswered`의 Setup, `judged`의 `cut`)이고, 둘 다 변이 시험으로 잡힌다(아래).
- **F3 고침.** `hbs_wire`의 `the_other_rules_of_the_person_lines_refuse_their_line`가 넷을 따로 본다.
  - 규칙 3: 모드 `expect`의 `inconclusive(no_operator)`.
  - 규칙 2: `ask` 줄 없이 `pass`인 모드 `ask`.
  - 규칙 5: 판 3의 단계 `operator`인 `node_error`. 규칙이 없으면 다음 줄 n 7에서 거부되므로 n 6을 본다.
  - 규칙 4의 정리: 본문 끊음 뒤에 정리의 `operator`(none)와 정리 안의 `not_evaluated(no_operator)`가 오면, 정리 규칙만 거부한다. 같은 기록에 정리의 `operator`만 있으면 접힌다.
- **F4 고침.**
  - `tools/policy/wire-keys.txt`에 `answer`를 더했다.
  - `hbs_wire` 밖의 Rust 글자에 `"answer":` 꼴은 없다. `hbs_assist`의 맨 낱말 `"answer"`는 키 꼴이 아니라서 거부되지 않는다.
  - `hbs_wire.md` 8.6에 적었다.
- **C1 고침.**
  - 엔진: 테스트 준비(`Part::Setup`, 파일 준비는 아님)의 `ask`가 `none`/`timeout`이면, 판정 줄 뒤에 같은 멈춤으로 준비를 끊는다. 멈춤 `Stop::Operator`는 이름을 `Stop::Unanswered(<이유>)`로 바꿨다.
  - 접기 `judged`: 테스트 준비 문맥에서 답이 없는 모드 `ask` 판정 줄은 준비 실패 대신 `Open::unanswered`를 탄다(판정 불가, 끊음 이유를 남김).
  - `no`는 준비 실패 그대로다. 파일 준비의 `ask`는 지금처럼 통과가 아니면 파일 준비 실패다.
  - 같은 커밋의 문서: `hbs_engine.md` 17.8.1, `hbs_record.md` 「기록 판 4」의 규칙 1과 4, 설계 6.7, ADR 0043 결정 4의 하위 항목, `hbs_cli.md` 7.9.
- **C2 고침.**
  - 접기: `PersonCut { step, answer, after }`(`hbs_record` 공개)와 `TestResult::operator_cut`을 더했다. 준비나 본문을 끊은 첫 `operator`이고, `after`는 그 앞의 판정 줄 수다.
  - 내보내기 `deciding_line`: 기록 차례로 처음 테스트의 판정을 가진 줄이다. 끊은 `operator`도 후보다. 끊음이 정하면 `evidence_line`은 그 줄, `expected`는 입력 사본에 적힌 그 줄, `observed`는 답(`none`/`timeout`), `origin`은 `operator_answer`다.
  - 새 손 기준(손으로 쓰고 다이제스트를 손으로 셈했다):
    - `fixtures/s9/operator/cut.hbt`: 본문의 `operator`만 끊은 테스트, 준비의 `ask`가 끊은 테스트, 준비의 `operator`가 끊은 테스트.
    - `cut.run.jsonl`: 가린 머리의 판 4 기록.
    - `cut.xml`: JUnit.
    - CSV 상수 `CUT_CSV`(`hbs_cli` `tests/fx_ask1/`).
  - 기존 `operator.*` 손 출력은 그대로다. 그 테스트에서는 `ask`(8행)가 `operator`(9행)보다 먼저 같은 판정 불가를 주므로, 기록 차례의 규칙대로 `ask`가 근거로 남는다(아래 「계약과 다른 점」).
  - 문서: `hbs_record.md` 내보내기 단락과 표면, 설계 6.7, ADR 0043 결정 8의 하위 항목, `hbs_cli.md` 7.9.
- **C3 고침.**
  - `crates/hbs_plan/src/record_lines.rs`: 글을 계획이 가진 `ask`(따옴표 글, 기본값, `$dut.` 값)는 두 줄로 센다.
  - 실행이 채우는 글(`$이름`)의 `ask`는 한 줄로 센다. 값이 없으면 판정 줄(오류)만 쓰므로, 아래쪽 어림이라는 계약을 지키려는 것이다. `operator`는 한 줄이다.
  - 시험 `an_ask_counts_two_record_lines_and_an_operator_one`: 100회 반복에서 499에는 경고가 서고 500에는 서지 않는다. `hbs_plan.md` 4.12 행에도 적었다.
- 그 밖:
  - `crates/hbs_engine/tests/stage_three/fx_end.rs`의 `bus_run`을 `bus_drive`(pub(super))와 그 사용으로 나누고 `frame`을 pub(super)로 했다(F1 스트림 시험이 같은 세션을 쓴다).
  - `TestResult`의 새 필드는 범위 안의 생성자 일곱 곳(`hbs_cli` output 시험, `hbs_record` fixture와 시험)에 더했다.

## 수용 기준별 근거
- **F1.** `hbs_engine` `stage_three::fx_ask1`의 두 새 시험이 늦은 답 길과 스트림 길을 본다. 변이 확인: `late`를 거짓으로 하면 둘 다 실패했다(답 `Yes`가 남음).
- **F2.**
  - 위 세 엔진 시험과 `hbs_wire` `person_lines::the_hand_record_of_the_cut_tests_folds`, `hbs_cli` `fx_ask1::the_tests_a_person_line_without_an_answer_cut_are_indeterminate_and_name_that_line`.
  - 변이 확인:
    - 엔진의 준비 `ask` 끊음을 끄면 엔진 시험이 실패한다(`earlier_error`).
    - 접기의 C1 갈래를 끄면 `hbs_wire` 접기 시험(Misplaced n 9)과 명령줄 시험이 실패한다.
    - `judged`의 `cut`에서 `unanswered`를 빼면 `hbs_wire` 접기 시험이 실패한다(준비 실패로 오류).
- **F3.** `person_lines::the_other_rules_of_the_person_lines_refuse_their_line`. 변이 확인: 정리 문맥 거부를 끄면 이 시험이 실패한다. 나머지 셋은 각 규칙만 그 줄을 거부하도록 시험을 짰다(근거는 시험의 doc).
- **F4.** gate의 scans 단계가 PASS다(287 wire key names).
- **C1.** 위 엔진 시험 둘, `hbs_wire` 접기 시험, `hbs_cli` 실제 실행 시험(손 기록과 바이트로 같음, 셋 모두 판정 불가, `setup_failed` 없음).
- **C2.** `hbs_cli`의 새 실제 실행 시험이 JUnit(`cut.xml`)과 CSV(`CUT_CSV`)를 손 기준과 바이트로 견준다. 변이 확인: 내보내기의 끊음 후보를 끄면 JUnit의 첫째와 셋째 테스트에서 근거 칸이 비어 실패했다. 접기 시험이 `operator_cut`의 단계, 답, `after`를 본다.
- **C3.** `hbs_plan` `scenarios::binding::fx_ask1::an_ask_counts_two_record_lines_and_an_operator_one`.
- 앞 회차의 시험은 모두 그대로 통과한다(gate tests 단계).

## 설계 결정과 이유
- **늦은 답의 `t.end`는 답이 온 순간이다.** `until`이 아니다. 엔진이 그 줄을 끝낸 엔진 시계의 순간이고, 늦게 온 `TimeReached`의 길과 같다.
- **스트림 메시지는 묻는 줄을 끝내지 않는다.** 끝내면 그 뒤에 답하는 호스트가 "묻는 줄 없음" 엔진 오류를 받는다. 기다림은 호스트의 다음 답이나 `TimeReached`에서 `timeout`으로 끝난다.
- **C1은 테스트 준비에만 적용했다.** 판정이 "테스트 준비의 `ask`"라고 적었다. 파일 준비의 `ask`는 지금처럼 파일 준비 실패이고, 남은 줄의 이유도 `earlier_error` 그대로다.
- **C2는 새 필드 `TestResult::operator_cut`로 했다.** `operator` 줄은 판정 줄이 아니므로 `lines`에 지어 넣지 않았다. 넣으면 결과 화면과 명령줄의 줄 목록에 없는 판정 줄이 생긴다. `after`로 기록 차례를 지킨다. 그래서 정리의 `ask`(판정 불가)가 본문의 끊음보다 먼저 근거로 뽑히지 않는다.
- **`Stop::Operator`의 이름을 `Stop::Unanswered`로 바꿨다.** 엔진 안의 이름이다. 이제 준비의 `ask`도 같은 멈춤을 쓰기 때문이다.

## gate 출력
```
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 3809 file(s) from 101 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 849 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```
시험 합계 4602 통과, 0 실패(로그 `D:\hbstudio-wt\n1\target\ask1-gate5.log`). gate는 커밋 전 작업 트리에서 돌렸고, 그 내용 그대로 커밋했다. 커밋 뒤 작업 트리는 깨끗하다.

## 계약과 다른 점, 남은 것
- **C2의 읽기(판단 요청).** 판정은 "`operator`가 끊은 테스트의 근거 줄은 끊은 사람의 줄"이라고 적었다. 이번 회차는 이것을 내보내기의 일반 규칙 "기록 차례로 처음 테스트의 판정을 가진 줄"에 끊은 `operator`를 후보로 더하는 것으로 읽었다.
  - 그래서 같은 판정의 `ask`가 앞에 있으면(기존 손 기준 `operator.hbt`) 그 `ask`가 근거로 남고 기존 손 출력은 바뀌지 않는다.
  - 끊은 줄이 언제나 근거여야 한다면, `deciding_line`의 `first >= cut.after` 조건을 지우고 `operator.xml`과 CSV·`hbs_wire.md`의 손 출력(근거 9행)을 고치면 된다.
- **`fixtures/README.md` 미반영.** 지시대로 고치지 않았다. 새 손 기준 `fixtures/s9/operator/cut.hbt`, `cut.run.jsonl`, `cut.xml`은 문서 2차에서 그 목록에 들어가야 한다.
- **여전히 전용 시험이 없는 것(앞 보고와 같음).** 일시 정지 뒤 다시 묻기, 묻는 동안의 포트 상실, 벤치 호스트(`bench/drive.rs`)의 `none` 답.
- **FX-ASK2의 몫(그대로).** 키워드 합치기, 투영의 길이 낱말, 디버그 색인, 앱의 통로와 화면이다. G 차선 크레이트는 새 `TestResult::operator_cut`을 읽지 않는다. 구조체를 리터럴로 짓는 곳도 없다(grep).

## 의존성과 lock 변경
없음.

## 리드에게 요청
- 위 C2의 읽기(기록 차례 대 언제나 끊은 줄)를 정해 달라.
- `fixtures/README.md`에 `fixtures/s9/operator/cut.*`를 넣어 달라(문서 2차).
- 조율 폴더의 `D:\hbstudio-wt\coord\packages\FX-ASK1\report.md`에 이 본문을 옮겨 달라(하위 에이전트는 쓰지 못했다).

REPORT FX-ASK1 abd099e9bd06021829d7b29b2092717ee33f66db gate=PASS
