# REV-CSV1 외부 CSV의 머리·번호 관례와 매핑 제약의 안내 (구현 에이전트, n4)

- **worktree.** `D:\hbstudio-wt\n4`, 가지 `pkg/REV-CSV1`. `D:\hbstudio-wt\coord\packages\P2\common.md`를 따른다. 이 PC는 공용이다(J122).
- **원천.**
  - `packages\REV\plan.md`(J157)
  - `packages\REV\facts.md` 3절: 기존 실행기의 CSV 의미. 근거 문서로 다룬다.
  - 계약 `docs\interfaces\scenario-csv.md`, ADR 0038·0056, `hbs_catalog`의 CSV 변환(`csv.rs`)
- **이 꾸러미가 하는 일(계약 변경 + 구현).**
  1. **R-01.** 머리 `Timeout`을 `WindowTime`과 같은 열로 받는다. 둘 다 있으면 지금처럼 거부한다. 별칭으로 받았다는 사실은 변환 결과(보고 줄이나 초안 머리)에 보인다.
  2. **R-02.** `TC#`와 `Sequence`의 0과 `0x` 표기를 받는다. 음수는 지금처럼 거부한다(사용자 파일에 나오지 않는 내부용이다). `.hbt`에 0번 테스트가 어떻게 적히는지 정하고, 그것이 지금 언어에서 되는지 확인한다. 안 되면 멈추고 보고한다.
  3. **R-07(문서와 진단만).** `csv-map.toml`은 같은 팩이 제공하는 타입에만 매핑한다는 제약을 계약, 설명서, 진단 글에 적는다. 다른 팩에 매핑하는 길을 여는지는 DRAFT-REV가 정한다.
  4. **ADR 0066을 쓴다.** 외부 CSV 관례를 받는다는 결정이다. ADR 0038·0056의 「`Timeout`/0번의 옛 의미 미확인 → 거부」를 사실 자료(J157)로 바꾼다는 것을 적는다. `docs\adr\README.md` 색인에 넣는다.
- **수용 기준.**
  - `facts.md` 부록 A의 `a2_header_only.csv`(Timeout)와 `b_zero_number.csv`(0번)가 거부되지 않고 다음 단계로 간다. 손 fixture로 만들어 본다.
  - `Timeout`과 `WindowTime`이 함께 있으면 거부한다. 음수 번호도 거부한다.
  - 기존 손 fixture와 엄격 변환의 바이트는 그대로다.
  - 계약, 설명서, 기능 사양서를 고친다. 핵심 gate PASS.
- **보고.** 마지막 줄은 `REPORT REV-CSV1 <커밋> gate=PASS|FAIL`.