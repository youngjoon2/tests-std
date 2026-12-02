# DRAFT-REV 리뷰 반영 설계 초안 (Fable 5.2 설계 에이전트, 읽기만)

- **역할.** 주도 세션을 돕는 설계 에이전트다. 어떤 파일도 고치거나 만들지 않는다. 결과는 마지막 메시지 하나로 낸다. 주도 세션이 그것을 `packages\DRAFT\DRAFT-REV.md`로 옮긴다.
- **원천.**
  - `D:\hbstudio-wt\coord\packages\REV\plan.md`(J157의 대조표)
  - `REV\facts.md`(기존 실행기의 CSV 의미 3절, 변환 실험 부록 A). 근거 문서다.
- **읽을 것(`D:\hbstudio` main, 읽기만).**
  - `docs\interfaces\scenario-csv.md`
  - ADR 0016·0038·0056
  - `hbs_catalog`의 CSV 변환 코드(`crates\hbs_catalog\src\csv.rs`)
  - 설계 6장(언어의 창·`within`·`wait`)과 7장
  - `docs\interfaces\conformance.md`, 디버거 템플릿(`templates\rsp_debugger`, `t32_debugger`)
  - `docs\process\setup.md`, `tools\README.md`(gate 단계), 판정 J123(E: 「cmd로 가능하게」)
  - `AGENTS.md` 2·3절
- **원칙.**
  - 정직성: 판정이 달라질 수 있는 변환은 숨기지 않고 줄마다 표시한다.
  - 대신 세우지 않는다.
  - 13장의 뺀 것을 지킨다.
  - 옛 실행 도구의 이름(`tools/policy/names.json`)은 쓰지 않는다.
  - 회사 실행 정책을 우회하지 않는다(J123).

## 설계할 것 (항목마다: 사실 확인, 목표와 하지 않는 것, 설계안, 다른 길, 영향, 꾸러미와 수용 기준, 소유자 질문)
1. **R-03.** 역할 이름 규칙 밖의 채널 이름(`BUS-A`)을 매핑표에 데이터로 대응시키는 꼴.
2. **R-04.** Action만 있는 슬롯의 `WindowTime>0`(슬롯 시작 기준 유지 시간). 언어에 넣는 길(예: 슬롯 시작 기준 대기)과 변환 규칙(`wait`로 근사하고 차이를 표시) 가운데 고르고 그 값을 적는다.
3. **R-05.** 같은 슬롯의 Action+Expect를 「동작 아래 `within`」으로 바꾸는 선택 프로파일.
   - 창 기준점 차이는 줄마다 표시한다.
   - 서로 다른 (역할, id)를 보는 Expect는 증거 소비 차이가 없으므로 허용한다.
   - 같은 (역할, id)를 여러 번 보는 Expect의 소비 의미는 어떻게 다루는가.
4. **R-06.** 상태 Expect의 「창 끝 한 번 읽기」에 대응하는 표현이나 변환 규칙.
5. **R-07.** `csv-map.toml`이 다른 팩(특히 std)의 타입에 매핑하는 길. 충돌, 판 고정, 공급자 표시를 정한다.
6. **R-10.** 디버거 팩의 장비 없는 기준 적합성 상대: 가상 타깃 또는 기록된 대화.
7. **E(R-13).** `AllSigned` PC에서 gate의 핵심 단계를 돌리는 진입점.
   - 지금 gate와 자체 시험은 PowerShell 약 1만 줄이다.
   - 서명은 쓰지 않는다(J123).
   - 스크립트 글을 흘려 넣어 정책을 우회하는 길은 택하지 않는다.
   - 네이티브 exe(Rust) gate, 단계별 이전 같은 길과 그 크기를 판단해 권한다.

마지막에 항목 사이의 의존과 권장 차례를 적는다.

## 보고
- 마지막 메시지가 초안 본문이다. 사용자 경로와 이름을 쓰지 않는다.
- 마지막 줄은 `DRAFT REV done`이다.