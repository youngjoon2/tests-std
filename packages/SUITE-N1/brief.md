# SUITE-N1 실행 묶음: 복호, 계획, 엔진, 기록 (구현 에이전트, n4)

- **공통.** `D:\hbstudio-wt\coord\packages\P2\common.md`를 먼저 읽는다.
  - worktree는 `D:\hbstudio-wt\n4`, 가지는 `pkg/SUITE-N1`이다.
  - 이 PC는 공용이다. CPU 부하 시험은 J122대로만 한다(`ONB\common.md` 끝).
- **설계와 계약은 정해져 있다(P2-C가 병합함).**
  - ADR 0058
  - `packages\DRAFT\DRAFT-2.md` 2절
  - 계약에서 `SUITE-N1`이라고 적힌 곳 전부: `hbs_bench.md`, `hbs_plan.md`, `hbs_engine.md`, `hbs_record.md`, `hbs_wire.md`, `hbs_cli.md`
  - 손 fixture `fixtures\s11\suites\`(`project\`, `refused\`, `nightly.run.jsonl`, `start.lines`), `fixtures\s11\record5\`
- **이 꾸러미가 하는 일(N 구현).**
  - **묶음 파일 복호.** `hbs_bench`의 `suite.rs` 골격을 채우고 `BenchKind::NotInThisStage`를 지운다. 이 단계의 마지막 골격이다.
  - **계획.** 묶음 범위 노드, `scope` 파일(`test`가 있으면 계획 오류), 항목의 `tags`/`test` 거르기, `duts`.
  - **엔진.** 묶음 범위의 준비와 정리, `stop_on` 정책, `미평가(묶음 중단)`, `오류(묶음 준비 실패)`.
    - 묶음 범위가 잡은 자원과 `let`은 파일 사이에 유지된다.
    - 정리는 실패 뒤에도 돈다.
    - 끝 안전화는 지금과 같다.
    - 정책은 시계 없이 결정된다.
  - **기록.** 판 5의 `suite` 마디와 머리의 묶음 다이제스트·`stop_on`. 판은 이미 5다. 같은 판에 더한다.
  - **전송.** 엔진 제어의 실행 시작에 묶음 경로와 다이제스트가 계약에 있으면 싣는다.
  - **하지 않는 것.**
    - 명령줄 `hbs run/check/plan --suite`와 여러 기록의 내보내기: SUITE-N2의 몫이다.
    - 화면: SUITE-G의 몫이다.
    - 묶음은 엔진 제어나 시험 진입점으로 시험한다.
- **수용 기준(DRAFT-2 2.6 SUITE-N1).**
  1. 준비는 한 번 돌고, 정리는 실패 뒤에도 돈다.
  2. `stop_on = ["fail"]`이면 첫 실패 뒤가 `미평가(묶음 중단)`이고 종료 코드는 1이다.
  3. 묶음 범위의 보유를 엔진이 놓고 경고한다.
  4. `scope` 파일에 `test`가 있으면 계획 오류다.
  5. 같은 묶음을 두 번 돌린 시뮬레이션 기록의 본문이 같다.
  6. 손 fixture를 그대로 읽어 맞춘다: `refused\*`의 기대 진단, `nightly.run.jsonl`, `start.lines`, `record5\v5.lines`의 묶음 줄. 손 바이트는 바꾸지 않는다. 계약과 코드가 맞지 않으면 계약을 고치지 말고 보고한다.
  7. 바뀐 동작의 문서(설명서, 기능 사양서, 코드 지도, 계약 상태)를 고친다. 핵심 gate PASS.
- **별도 검토.** 엔진과 기록에 닿으므로 병합 전에 Fable 5.2가 따로 본다. 보고에 그 검토가 볼 곳을 적는다.
- **보고.** 마지막 줄은 `REPORT SUITE-N1 <커밋> gate=PASS|FAIL`.