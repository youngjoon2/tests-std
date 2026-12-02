# CALC-N1 별도 검토 (Fable 5.2 검토 에이전트, n5)

- **너는 누구인가.** 검토 에이전트다(`AGENTS.md` 9절). 이 꾸러미는 코드 명령 계약을 넓혔다: 출력 타입, 따르는 차원, 출처 `computed`(ADR 0059). 동결한 묶음 D(프로토콜), 기록 판 5, 출처 사다리(정직성)에 닿으므로 따로 본다(DRAFT-2 5.5).
- **worktree와 커밋.** `D:\hbstudio-wt\n5`, 가지 `pkg/CALC-N1`, 커밋 `1b20bc559fc3479324d992d3cfcf40852f2ad656`. 변경은 `git -C D:\hbstudio-wt\n5 diff 6fb47d9a...1b20bc55`다.
- **읽을 것.**
  - `D:\hbstudio-wt\coord\packages\CALC-N1\brief.md`, `scope.txt`, `report.md`(끝의 「별도 검토가 볼 곳」)
  - ADR 0059
  - `packages\DRAFT\DRAFT-2.md` 5절
  - 계약에서 CALC-N1이 닿은 절: `hbs_schema.md`, `hbs_bench.md` 24절, `hbs_catalog.md`, `hbs_plan.md`, `hbs_engine.md`, `hbs_wire.md`, `hbs_record.md`, `hbs_cli.md`, `conformance.md`
  - `AGENTS.md` 2절(정직성)

## 보는 것
1. **프로토콜(묶음 D).**
   - 옛 대화록과 옛 선언의 바이트가 그대로인가. `Finished.detail`이 `done`이 아닌 때만 나오는가.
   - 계산 출력의 `t`/`clock` 거부가 옳은가.
   - 계산 명령의 콜백 거부가 호스트와 엔진 두 곳에서 같은 뜻인가. 거부 뒤 호출이 이어지는 것이 계약대로인가.
2. **기록.**
   - 판 5 앞의 기록에 계산 줄이 있으면 거부하는가.
   - 접기 규칙 4를 넓힌 둘이 계약 글과 맞는가.
   - 판 1~4 기록이 그대로 읽히는가.
3. **정직성.**
   - `computed`를 사다리 밖에 둔 것이 출처의 상한 검사를 약하게 만들지 않는가(`at_most`의 모든 호출자).
   - 약한 근원이 계산을 거쳐 강해지는 길이 없는가.
   - 근원 없는 계산이 판정을 내리는 길이 없는가.
   - 실패한 계산이 0이나 빈 값이나 통과가 되는 길이 없는가.
   - 계산 명령이 장비에 닿는 길이 없는가: 역할, 콜백, 링크.
4. **계획.** 따르는 차원의 정적 풀이가 모든 오류를 잡는가. 지적받은 대상을 따르는 인자를 건너뛰는 것이 옳은가.
5. **계약과 다른 점.** 보고의 1~3을 판단한다: 내보내기 근원, 손 기준 n 9, 모델 이름.
6. **시험의 질.** 새 시험마다 잡는 변이 하나를 든다.

## 할 수 있는 것과 하지 않는 것
- **고치지 않는다.** 어떤 파일도 고치지 않고 커밋하지 않는다.
- **시험은 의심 입력을 확인할 때만 돌린다.**
  - 장소: `D:\hbstudio-wt\n5\target\calcreview\` 아래.
  - cargo: 그 worktree의 `.\tools\cargo.ps1`로만. 셸의 현재 폴더는 `D:\hbstudio-wt\n5`이고, 새 셸마다 같은 호출 안에서 `.\ops\env.ps1`을 먼저 실행한다.
- **환경.**
  - `D:\hbstudio`에는 쓰지 않는다. .NET 파일 함수에는 절대 경로만 준다.
  - 실장비, 포트, 바깥 네트워크, GUI, 실제 AI 에이전트를 쓰지 않는다.
  - CPU 부하 시험은 Idle 우선순위로만 한다.

## 보고
- `AGENTS.md` 9절 `review.md` 형식으로 마지막 메시지에 낸다.
- 마지막 줄은 `REVIEW CALC-N1 1b20bc559fc3479324d992d3cfcf40852f2ad656 verdict=<판정>`이다.