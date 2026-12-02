# CALC-N1 계산 코드 명령의 계약 넓힘: 선언, 계획, 엔진, 전송, 기록 (구현 에이전트, n5)

- **공통.** `D:\hbstudio-wt\coord\packages\P2\common.md`를 먼저 읽는다. worktree는 `D:\hbstudio-wt\n5`, 가지는 `pkg/CALC-N1`.
  - 이 PC는 공용이다. CPU 부하 시험은 `D:\hbstudio-wt\coord\packages\ONB\common.md` 끝의 J122대로만 돌린다: Idle 우선순위, burner 8 이하, 10분 이하.
- **설계와 계약은 정해져 있다(P2-C가 병합함).**
  - ADR 0059 `docs\adr\0059-calc-code-commands.md`
  - 설계 초안 `packages\DRAFT\DRAFT-2.md` 5절
  - 계약 문서에서 `CALC-N1`이라고 적힌 곳 전부: `hbs_bench.md` 24절, `hbs_catalog.md`, `hbs_plan.md`, `hbs_engine.md`, `hbs_wire.md`, `hbs_record.md`, `hbs_cli.md`, `conformance.md`
  - 손 fixture `fixtures\s11\calc\`, `fixtures\s11\record5\`
  - P2-C 보고 `packages\P2-C\report-1.md`(「남은 것」)
- **이 꾸러미는 N 구현이다.** 코드 명령 계약을 넓힌다. 넓히는 것은 셋이다.
  - 출력 타입: `int`, `bool`, `text`, 열거
  - 따르는 차원: `quantity`, `like:<인자>`, `like_unit`
  - 출처 `computed`: 역할을 선언할 수 없고, 콜백은 거부하고, `command_value`의 `from`을 적고, 인자가 약한 근거면 판정 불가다.
  - **닿는 곳.** `hbs_bench`(팩 선언), `hbs_catalog`, `hbs_plan`, `hbs_engine`, `hbs_wire`(묶음 D의 `ValueOut`), `hbs_record`(`from`, 새 출처 철자), `hbs_cli`, 코드 명령 호스트.
  - **기록 판.** `RECORD_VERSION`을 5로 올리고 판 4도 읽는다. 다른 꾸러미(LB-N)가 먼저 올려 병합했으면 그대로 둔다.
  - **하지 않는 것.**
    - CALC-N2의 몫: `hbs_cmd_calc` 크레이트, `packs\calc\`, 정규식 의존과 `vendor\`, 앱 폴더 꾸리기. 이 꾸러미에서는 `Cargo.toml`과 `Cargo.lock`을 바꾸지 않는다.
    - 화면 몫(CALC-G): 출처 칸, 도움말 카드, 완성.
  - **SUITE-N1이 뒤에 온다.** 같은 파일(`hbs_plan`, `hbs_engine`)에 닿는다. 묶음 몫의 골격(`suite.rs`의 `NotInThisStage`)은 건드리지 않는다.
- **수용 기준.**
  1. DRAFT-2 5.6절 CALC-N1의 수용 1~6.
     - 차원 오류가 계획을 멈춘다.
     - `computed`인데 역할을 선언하면 진단이다.
     - `computed`의 콜백은 거부된다.
     - 약한 출처의 계산 값이면 판정 불가다.
     - `from`이 기록과 내보내기에 실린다.
     - 옛 선언으로 쓴 기록은 그대로다.
  2. `fixtures\s11\calc\`의 손 사례를 시험이 그대로 읽어 맞춘다: `refused\*`의 기대 진단, `calc.transcript`(묶음 D 손 대화록), `calc.run.jsonl`(기준 기록), `variants.lines`. 손 바이트는 바꾸지 않는다.
     - 기준 기록과 대화록을 끝까지 맞추려면 계산 프로그램이 있어야 한다. 그러니 이 꾸러미에서는 시험용 상대(손 대화록을 따르는 메모리 상대)로 엔진 쪽을 맞춘다.
     - 실제 `hbs-cmd-calc.exe`로 맞추는 것은 CALC-N2의 몫이다.
     - 계약과 코드가 맞지 않으면 계약을 고치지 말고 보고한다.
  3. 묶음 D와 기존 대화록의 바이트는 기존 사례에서 그대로다(옛 선언의 왕복).
  4. 바뀐 동작의 문서를 고친다: 설명서, 기능 사양서, 코드 지도, 계약 문서의 상태 표시, `ux.md`, 용어집.
  5. 핵심 gate PASS.
- **별도 검토.** 병합 전에 Fable 5.2 검토 에이전트가 프로토콜·기록·정직성 렌즈로 따로 본다. 보고에 그 검토가 볼 곳을 적는다.
- **보고.** 마지막 줄은 `REPORT CALC-N1 <커밋> gate=PASS|FAIL`.