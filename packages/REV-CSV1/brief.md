# REV-CSV1 외부 CSV의 머리·번호 관례와 매핑 제약의 안내 (구현 에이전트, n4)

- **worktree.** `D:\hbstudio-wt\n4`, 가지 `pkg/REV-CSV1`. `D:\hbstudio-wt\coord\packages\P2\common.md`를 따른다. 이 PC는 공용이다(J122).
- **원천.**
  - `packages\REV\plan.md`(J157)
  - `packages\REV\facts.md` 3절: 기존 실행기의 CSV 의미. 근거 문서로 다룬다.
  - 계약 `docs\interfaces\scenario-csv.md`, ADR 0038·0056, `hbs_catalog`의 CSV 변환(`csv.rs`)
- **이 꾸러미가 하는 일(계약 변경 + 구현).**
  1. **R-01.** 머리 `Timeout`을 `WindowTime`과 같은 열로 받는다. 둘 다 있으면 지금처럼 거부한다. 별칭으로 받았다는 사실은 변환 결과(보고 줄이나 초안 머리)에 보인다.
  2. **R-02.** `TC#`와 `Sequence`의 0과 `0x` 표기를 받는다. 음수는 지금처럼 거부한다(사용자 파일에 나오지 않는 내부용이다). `.hbt`에 0번 테스트가 어떻게 적히는지 정하고, 그것이 지금 언어에서 되는지 확인한다. 안 되면 멈추고 보고한다.
  3. **R-03, R-07(J161, J164).** 주도 세션이 받아들인 설계는 `packages\DRAFT\DRAFT-REV.md`의 1절(R-03: 대응표 판 3의 `[roles]`)과 2절(R-07: 선택된 레지스트리의 어느 타입이든 `이름@major`로, 없는 타입은 그 항목의 행만 팩 선언 오류, 충돌 규칙, 팩 목록 글의 공급자 표시)이다. 그 절들의 「수용 기준」도 이 꾸러미의 수용 기준이다. 「추정」으로 적힌 것은 먼저 사실을 확인하고, 다르면 멈추고 보고한다.
     - 하지 않는 것: 5절의 설계안 A(복수 기대), 슬롯 시작 기준의 시간(R-04·R-06), 순서 기대, 근사 변환 프로파일과 표지 줄, F-1·F-3, `observe = "absent"`. 이것들은 슬롯 시간 꾸러미 SLOT-*가 한다(J164). 지금처럼 거부한다.
     - 팩 관리자 화면의 공급자 표시는 하지 않는다(G 차선, CSVD-G의 몫). 명령줄 팩 목록 글만 한다.
  4. **ADR 0066을 쓴다.** 외부 CSV 관례를 받는다는 결정이다. ADR 0038·0056의 「`Timeout`/0번의 옛 의미 미확인 → 거부」를 사실 자료(J157)로 바꾼다는 것, 대응표 판 3(`[roles]`), 다른 팩의 타입에 매핑을 적는다. `docs\adr\README.md` 색인에 넣는다.
- **수용 기준.**
  - `facts.md` 부록 A의 `a2_header_only.csv`(Timeout)와 `b_zero_number.csv`(0번)가 거부되지 않고 다음 단계로 간다. 손 fixture로 만들어 본다.
  - `Timeout`과 `WindowTime`이 함께 있으면 거부한다. 음수 번호도 거부한다.
  - 기존 손 fixture와 엄격 변환의 바이트는 그대로다.
  - 계약, 설명서, 기능 사양서를 고친다. 핵심 gate PASS.
- **보고.** 마지막 줄은 `REPORT REV-CSV1 <커밋> gate=PASS|FAIL`.