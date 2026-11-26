# FX-ASK1 수정 회차 1

- reviewed_commit: bcc5246ec2ef9acdd8ac63c266736ad31f2a6af8 | base: 88b264caf51f07c609131ada8dbcd409ae7350c6
- 검토: `review.md`(verdict 수정 필요, 주요 하나, 경미 셋, 계약의 문제 셋). 주도 세션의 판정은 `packages/FR/judgment.md` 「FX-ASK1의 검토에 대한 판정」이다.
- 같은 worktree(`D:\hbstudio-wt\n1`)와 가지에 커밋을 더한다. 보고한 커밋은 다시 쓰지 않는다. 앞 보고는 `report-r1.md`(막힘), `report-r2.md`(bcc5246e)로 옮겼다. 핵심 gate를 다시 통과시키고 `report.md`를 새로 쓴다.
- main(1ee682d)과는 지금 충돌이 없다. 병합하지 않는다.

## 고칠 결함

F1 [주요] 실제 시계(연습, 벤치)에서 한계가 지난 뒤의 답을 그대로 받는다(`crates/hbs_engine/src/run.rs`의 `person_answered`).
   실패 방식: `Input::Person { now: until + 1 s, answer: Yes }`에서 엔진이 `now >= until`을 보지 않아 `ask`가 `pass`로 남는다. `operator`는 `Confirmed`이면 끊지 않고 다음 줄로 간다. `Input::Stream`이 시계를 `until` 뒤로 옮긴 뒤의 늦은 답도 같다. 계약 `hbs_engine.md` 17.8.1과 결정 5는 그 입력에서 `timeout`으로 끝난다고 한다.
   기대: 한계에 닿은 뒤의 답은 받지 않고 그 줄은 `timeout`으로 끝난다. 두 길(늦은 답, 스트림이 옮긴 시계)을 주입한 시계의 시험이 본다.

F2 [경미] 결정 2~4가 걸린 새 갈래 가운데 시험이 없는 것이 있다.
   실패 방식: 테스트 준비의 `operator`(답 없음)가 판정 불가이고 준비 실패가 아니라는 것을 정하는 코드(`test_step`의 `Stop::Operator`, `fold.rs`의 `unanswered`(Setup), `judged`의 `cut`)를 되돌려 테스트가 `오류`가 되어도 실패하는 시험이 없다. 사람의 줄 글의 `$` 풀이도 엔진·명령줄 수준의 시험이 없다.
   기대: 두 갈래를 잡는 시험이 있다.

F3 [경미] 판 4 접기의 자리 규칙 가운데 거부 시험이 없는 것이 있다: 모드 `expect` 판정 줄의 `inconclusive(no_operator)`, `ask` 줄 없이 판정된 모드 `ask`, 판 3 기록의 `node_error`(단계 `operator`), 정리 안의 `not_evaluated(no_operator)`.
   기대: 넷이 `Misplaced`로 거부되는 시험이 있다.

F4 [경미] 새 기록 멤버 `answer`가 `tools/policy/wire-keys.txt`에 없다. 앞선 기록 판 꾸러미들은 새 멤버를 정책에 넣었다.
   기대: 정책에 넣는다(범위의 `protected` 줄이 연다). 넣지 않아야 할 까닭이 있으면 보고에 적는다.

## 계약의 판정 (주도 세션)

C1 준비의 `ask`에 답이 없는 경우. 소유자의 답 "무인 실행에서는 판정 불가로 남는다"는 테스트의 판정이다.
   - 테스트 준비의 `ask`에 답이 없거나(`none`) 시간이 넘으면(`timeout`), `operator`와 같게 한다. 그 테스트를 끊고, 테스트는 판정 불가(같은 이유)다. 남은 판정 줄은 `미평가(<이유>)`이고 정리는 돈다.
   - 준비의 `ask`에 "아니오"라고 답하면 지금처럼 준비 실패다.
   - 본문의 `ask`는 지금처럼 그 줄만 판정 불가다.
   - 계약 문서(`hbs_engine.md`, `hbs_record.md`)와 설계 6.7을 같은 커밋에서 맞춘다. 시험이 본다.

C2 `operator`가 끊은 테스트의 내보내기. JUnit과 CSV의 근거 칸이 비어, 어느 줄이 끊었는지 보이지 않는다.
   - 그 테스트의 근거 줄은 끊은 사람의 줄이다.
   - 근거 칸: `evidence_line`은 그 줄, `expected`는 그 줄의 글, `observed`는 답(`none`/`timeout`), `origin`은 `operator_answer`다.
   - 손 기준 출력을 같이 고친다.

C3 기록 줄 어림이 `ask`를 한 줄로 센다. 실제로는 두 줄(`ask` 줄과 판정 줄)이다. 두 줄로 센다.
