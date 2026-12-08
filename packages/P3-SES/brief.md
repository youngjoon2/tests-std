# P3-SES 세션을 시뮬레이션 테스트에서 쓴다 (G 차선 worktree, Opus, 별도 검토 한 번)

## 목표

`start … as h`, `update h`, `stop h`, `h.state`, `h.<필드>`를 쓰는 테스트가 `hbs run --simulated`에서 끝까지 돌고 기록 판 7에 남는다. **벤치는 이 꾸러미가 아니다:** 세션이 든 계획의 벤치 실행은 시작 앞에 「이 단계에 없음」으로 거부된다.

시뮬레이터 호스트(P3-N2S), 코덱(P3-N3W), 기록(P3-N3R), 집계(P3-AGG)는 main에 있다. 남은 것은 엔진의 세션(가드, 안전 계획이 먼저인 시작, 해제와 종료 경로, 핸들 읽기), 링크와 호스트가 묶음 E를 보내고 받는 것, 계획의 단계 거부를 세션의 시뮬레이션 몫만큼 없애는 것, 명령줄의 결과 줄이 「세션 끝」 행을 보이는 것이다.

계약: `hbs_engine.md`의 「P3-C2」와 「P3-C2A」, `hbs_wire.md`의 「P3-C2」(V5, V7, V8), `hbs_cli.md`·`hbs_link.md`의 「P3-C2」와 「P3-C2A」, `hbs_plan.md`의 「P3-C1」, `hbs_record.md`의 「기록 판 7」. 손 기준 `fixtures/s15/session/syntax/session.hbt`, `fixtures/s15/bundle_e/session.transcript`, `safe-reply.cases`.

## 지켜야 할 것

- 저장이 `done`으로 답하기 전에 세션을 시작하지 않는다. 어떤 종료 경로에서도 도는 세션이 말없이 남지 않는다: 멈추거나 `unknown`으로 보인다.
- 세션이 없는 실행의 동작과 기록은 그대로다(판 번호 빼고).
- 비밀, 민감한 읽기, 표 인자, 아티팩트의 줄은 여전히 `not-in-this-stage`다.
- 어댑터(벤치)는 고치지 않는다.

## 수용 기준

1. 실제 `hbs.exe`와 `hbs-sim.exe`로 시작·갱신·읽기·정지하는 테스트, 스스로 끝나는 세션을 `wait until h.state == finished`로 기다리는 테스트, 멈추지 않고 끝난 테스트(엔진이 해제)가 맞는 판정, 기록, 종료 코드로 끝난다.
2. 주입 시계의 엔진 시험: 저장 실패면 시작 없음, 해제는 새것부터, Stop·안전 상태로·연결 상실에서 세션이 멈추거나 `unknown`.
3. 세션이 든 벤치 실행은 장비를 열기 전에 거부된다.
4. 핵심 gate PASS.

크면 먼저 1의 앞 둘까지 되는 커밋을 만들고 이어 간다. 변이를 돌리거나 대조표를 만들지 않는다. 문서는 바뀐 줄만 고친다. 계약이 정하지 않은 것을 만나면 안전 쪽으로 정하고 보고에 적는다(안전이 걸리지 않으면 멈추지 않는다). 보고는 마지막 메시지에 스무 줄 안팎이고 마지막 줄은 `REPORT P3-SES <커밋> gate=PASS|FAIL`이다.

## gate를 돌리는 때

main의 전체 gate가 지금 돌고 있다. `D:\hbstudio\target\lead\agg-full.txt`의 끝에 `[gate] PASS`나 `[gate] FAIL`이 있기 전에는 cargo와 gate를 돌리지 않는다. 필요해졌는데 아직 없으면 턴을 `WAIT P3-SES`로 끝낸다.
