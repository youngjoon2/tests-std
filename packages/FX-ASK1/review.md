# FX-ASK1 검토
- reviewed_commit: bcc5246ec2ef9acdd8ac63c266736ad31f2a6af8 | base: 88b264caf51f07c609131ada8dbcd409ae7350c6 | verdict: 수정 필요

## 수행한 검증
- `brief.md`, `scope.txt`, `report.md`, `report-r1.md`, `packages/FR/fix-common.md`, `packages/FR/judgment.md`의 「FX-ASK1의 막힘과 요청에 대한 판정」·「FX-ASK1의 요청에 대한 판정」을 읽었다.
- `D:\hbstudio-wt\n1`에서 `git diff 88b264ca...bcc5246e`(93개 파일, 커밋 a62005a1과 bcc5246e)를 끝까지 읽었다.
  - 코드: `hbs_schema`, `hbs_script`, `hbs_plan`, `hbs_engine`, `hbs_record`, `hbs_wire`, `hbs_cli`
  - 문서: 설계 6·7·8장, ADR 0043, 계약 문서 여섯, `ux.md`
  - fixture: `fixtures/s9/operator/**`
- 변경 밖의 코드도 읽었다. 엔진 쪽은 `Engine::handle`의 복제와 커밋, `Run::advance`, `time_reached`, `streamed`, `port_lost`, `ladder`의 기다림 처리, `stop_of`, `stop_now`, `run_stop`, `test_step`을 보았다. 접기 쪽은 `fold.rs`의 `given`, `close_scope`, `judged`를, 내보내기 쪽은 `export.rs`의 `deciding_line`을 보았다. 그 밖에 `ProjectedKind`를 가르는 다른 크레이트와 `tools/policy/wire-fields.txt`, `wire-keys.txt`를 보았다.
- 진단 말뭉치 두 사례(`ask_in_window`, `operator_in_window`)의 바이트 범위를 손으로 셌다. 76..99와 75..102가 맞다.
- 손 기준 `operator.run.jsonl`의 줄 차례와 `operator.hbt`의 줄 번호를 대조했다. CSV와 줄 단위 CSV 상수의 칸 수도 대조했다.
- 범위: 바뀐 경로는 모두 `scope.txt`의 `path` 줄과 `protected` 줄(설계 6·7·8장, ADR 0043) 안이다. `fixtures/README.md`와 `docs/adr/README.md`는 손대지 않았다. 기존 fixture의 바이트도 그대로다.
- 3·4절과 private 값: 장비, 포트, sleep, 합성 입력이 없다. fixture에는 `board_a`와 fixture 파일의 다이제스트만 있다. ADR 0043의 `D:\hbstudio-wt\coord\...` 경로는 앞선 ADR들에도 있는 꼴이다.
- cargo와 gate는 돌리지 않았다(지시). gate 결과는 보고의 출력을 따른다.

## 수용 기준 대조
| 기준 | 판단 | 근거 |
|---|---|---|
| 1. 해석·서식의 무손실 왕복(속성), 자리 규칙 오류 | 충족 | `hbs_script` `properties::trees`의 생성기가 `ask`, `operator`를 쓰고, `the_generator_writes_every_line_form_and_every_value_form`가 그 사실을 본다. 창 안의 오류는 손 말뭉치 두 사례가 본다. watch 무장 중의 오류는 `hbs_plan` `fx_ask1::a_person_line_while_a_watch_is_armed_is_refused_on_its_line`가 본다(본문, step, 그룹 호출, 준비·정리 제외, watch 없는 테스트) |
| 2. 실제 `hbs.exe run --simulated`와 손 기준 판 4 | 충족 | `hbs_cli` `fx_ask1::a_run_without_an_operator_is_indeterminate_and_cuts_at_the_operator_line`. 가린 머리 밖에서 바이트로 같고 종료 1이다. 결과 줄은 `판정 불가(운영자 없음)`, 10행은 `미평가(운영자 없음)`이고 정리의 `main.off`가 돈다 |
| 3. 엔진 단위 시험(주입한 시계와 답) | 충족(F1 참고) | `stage_three::fx_ask1`. 예·아니오·없음은 시뮬레이터와 연습에서, 확인은 `operator`에서 본다. 시간 넘김(실제 시계), 이른 timeout 거부, 서 있는 가상 시간, 프로필이 줄인 한계도 본다 |
| 4. 판 1~3 기준 그대로, 내보내기 셋 | 충족 | 기존 fixture 바이트는 그대로다. 판 3 기준과 견주는 시험은 `record`만 바꿔 견준다(`support::reversioned`, `record-version.cases`). JUnit·CSV·줄 단위 CSV를 손 기준과 바이트로 견준다 |
| 5. 옛 CSV 변환의 거절 | 충족 | `scenario_csv::a_person_line_is_refused_with_its_cause`(두 줄, `Structure`, 두 언어의 이유) |

## 결함
F1 [주요] `crates/hbs_engine/src/run.rs` `person_answered`(1152행 부근), `walk::person_answered`. `hbs_engine.md` 17.8.1절 「시간」과 지시의 결정 5("만료되면 4와 같게 끝난다. 이유는 시간 넘김이다")를 어긴다.
   실패 방식: 시계가 실제인 실행(연습, 벤치)에서 `ask`가 `Effect::Person`을 낸다(`until` = 물은 순간 + 60 s). 다음 입력이 `TimeReached`가 아니라 `Input::Person { now: until + 1 s, answer: Yes }`인 경우를 본다.
   - 엔진은 `now >= until`을 보지 않고 답을 받는다. `person_answered`가 거부하는 것은 `Timeout`이면서 `now < until`인 경우뿐이다.
   - 그래서 한계가 지난 뒤의 답 `yes`가 `ask` 줄에 남고, 그 판정 줄이 `pass`다. `t`의 길이는 한계보다 길다. `operator`에서도 같아서, `now >= until`의 `Confirmed`이 끊지 않고 다음 줄로 간다.
   - 기대: 계약은 "`now >= until`인 입력(`TimeReached`, `Wake`, 그 밖)이 오면 엔진이 그 줄을 `timeout`으로 끝낸다"고 적었다. 그렇다면 이 입력에서 줄은 `timeout`으로 끝나야 한다. `ask`는 `inconclusive(operator_timeout)`, `operator`는 `operator_timeout`의 끊음이다.
   - 같은 길: `Input::Stream`은 엔진 시계를 `until` 뒤로 옮기고 `advance` 없이 돌아온다. 그 뒤에 오는 늦은 `yes`도 받는다.
   - `the_wait_ends_with_a_timeout_at_its_limit_on_a_real_clock`는 `TimeReached`로만 한계에 닿으므로 이 입력을 보지 않는다.

F2 [경미] 엔진과 접기의 새 갈래 가운데 결정 2~4가 걸린 것에 시험이 없다.
   - `operator`(답 없음)를 테스트의 준비에 둔 경우: `walk.rs` `test_step`의 `Stop::Operator(_) => stopped` 갈래, `fold.rs` `unanswered`의 `Context::Setup`, `judged`의 `cut`에 더한 `!self.unanswered.is_empty()`.
     실패 방식: 이 셋 가운데 하나를 고치기 전으로 되돌린다. 그러면 준비의 `operator`가 준비 실패를 세우고 테스트가 `오류`가 된다. 그래도 어떤 시험도 실패하지 않는다. 엔진 시험은 본문, 정리, 파일 준비의 `operator`만 돈다. 손 기준과 `hbs_wire` 시험도 본문의 `operator`뿐이다. 기대: 이 경우에 판정 불가(운영자 없음), 준비 실패 없음, 본문 줄의 `not_evaluated(no_operator)`를 보는 시험이 있다.
   - 글의 `$` 풀이(결정 2): 엔진과 명령줄의 시험은 모두 따옴표 글만 쓴다.
     실패 방식: 엔진 `begin`이 `$dut.`나 `$이름`의 값 대신 다른 글(빈 글, 원문)을 `PersonRequest.text`와 `ask`/`operator` 줄의 `text`에 실어도 어떤 시험도 실패하지 않는다. `hbs_plan`의 묶기 시험은 계획의 `PlanValue::Dut`까지만 본다.

F3 [경미] `fold.rs`의 판 4 자리 규칙 가운데 시험이 없는 것이 있다(`hbs_record.md` 「기록 판 4: 사람의 줄」의 2, 3, 4의 정리, 5).
   실패 방식: 아래 기록은 모두 `Misplaced`여야 한다(계약). 그런데 그 거부를 지운 접기도 모든 시험을 통과한다. `person_lines::a_person_line_out_of_its_place_is_refused`가 보는 것은 판 3 머리, 판정 줄 없는 `ask` 줄, 답과 다른 판정, 끊음 없는 미평가 둘뿐이다.
   - 모드 `expect`의 판정 줄이 `inconclusive(no_operator)`인 기록(규칙 3. `else if ... person_reason` 갈래)
   - `ask` 줄 없이 `pass`로 판정된 모드 `ask`의 판정 줄(규칙 2)
   - 판 3 기록의 단계 `operator`인 `node_error`(규칙 5)
   - 정리의 `operator`(답 없음) 뒤에 정리 안의 `not_evaluated(no_operator)`가 선 기록(규칙 4의 정리)

F4 [경미] `tools/policy/wire-keys.txt`. 새 기록 멤버 `answer`가 정책에 없다(`hbs_wire.md` 8.6절은 `ask`, `operator`를 `wire-fields.txt`에 넣지 않은 이유만 적었다).
   실패 방식: `hbs_wire` 밖의 Rust 글자에 손으로 조립한 `"answer":` JSON 키가 있어도 gate의 scans 단계가 거부하지 않는다. 기대: 앞선 기록 판의 꾸러미들처럼 새 멤버가 정책에 있거나(`output`(FX-ENG4)은 `wire-keys.txt`, `not_run`·`run_end`·`path_kind`는 `wire-fields.txt`), 넣지 않은 이유가 적혀 있다. 이 꾸러미의 범위에는 두 파일이 `protected`로 열려 있다. `"answer"`라는 맨 글자는 `hbs_assist`에 있다. 그러나 `wire-keys.txt`가 거부하는 것은 키 꼴뿐이다.

## 계약의 문제
1. **준비의 `ask`에 답이 없을 때.** 계약(`hbs_engine.md` 17.8.1 「줄」, `hbs_record.md` 「기록 판 4」 규칙 1)은 이 `ask`를 창 밖의 판정 줄처럼 다룬다. 그래서 준비 실패가 되고 테스트는 `오류`다. 파일 준비의 `ask`는 파일 준비 실패다.
   - 같은 준비의 `operator`(답 없음)는 준비 실패를 세우지 않고 판정 불가다(보고 「설계 결정」 2).
   - 그러면 무인 실행에서 준비에 `ask`가 든 테스트는 `오류`로 끝난다. 소유자의 답 "무인 실행에서는 판정 불가로 남는다"와 결정 4 "`ask`는 판정 불가다"를 줄의 판정으로만 읽을지, 테스트의 판정으로도 읽을지는 주도 세션이 정할 일이다. 지금 계약은 앞의 해석이다.
2. **`operator`의 끊음만으로 판정 불가가 된 테스트의 보고.** 그런 테스트에는 그 판정을 가진 판정 줄이 없다(끊은 줄은 `not_evaluated`). 그래서 JUnit과 CSV에서 `inconclusive`/`no_operator`의 근거 줄, 기대, 관측이 비어 있다(`deciding_line`이 `None`). 정직하지만 어느 줄이 끊었는지는 보고에 없다. 결정 8은 `ask`만 적었다.
3. 기록 줄 어림(`record_lines`)은 `ask`를 한 줄로 센다. 실제로는 줄 둘(`ask`, 판정 줄)을 쓴다. 아래쪽 어림이라는 계약에는 어긋나지 않는다.

## 확인하지 못한 것
- cargo와 gate를 돌리지 않았다. 시험 통과 여부와 보고가 적은 "돌려서 확인"한 변이는 보고를 따른다.
- 손 기준 `operator.run.jsonl` 머리의 `input_digest`가 `hbs_files.md` 29.3절의 손 셈과 맞는지 다시 셈하지 않았다. 그 머리가 손으로 쓴 것인지, 제품 출력을 옮긴 것인지도 확인할 수 없다. 테스트 파일의 다이제스트는 `the_hand_record_names_the_test_file_by_its_digest`가 본다.
- 벤치 호스트(`bench/drive.rs`)의 `Effect::Person` 응답, 일시 정지 뒤 다시 묻기, 묻는 동안의 워치독 kick은 코드로만 읽었다. 시험이 없다(보고가 밝힘).
- G 차선 크레이트는 새 `ProjectedKind`와 판정 이유를 와일드카드로 받는다(`{"kind":"unknown"}`, `이 버전이 모르는 값`). 그 화면 몫은 FX-ASK2라서 보지 않았다.
- 같은 때 고치는 FX-START(`hbs_wire`, `hbs_cli` 엔진 모드, `hbs_engine`)와 FX-DOC2(설계 6·7·8장)와의 병합 충돌은 보지 않았다.

REVIEW FX-ASK1 bcc5246ec2ef9acdd8ac63c266736ad31f2a6af8 verdict=수정 필요
