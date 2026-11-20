# S2-C2 2단계 계약 2부(N 차선): 행 d~g
- package: S2-C2 | 단계: 2 | 물결: 계약 2부 | 차선: N

## 문제

2단계의 N 차선 계약은 세 꾸러미로 나눠 병합한다(`D:\hbstudio-wt\coord\packages\S2-C\plan.md` 7.1절). 1부(S2-C1: 계약 14·13 넓힘, 22, 29a, 비계와 넘김)가 병합되었다. 이 꾸러미는 2부다:

- 행 d1: 계약 23(`hbs_bench`의 모델 밖 전부, `hbs_files`, 예제 자료)
- 행 d2: 계약 24(타입 모델과 단계별 std 팩). **타입 집합은 기본 다섯(supply, relay, debugger, console, can)이다**(O1, `S2-C\decisions.md` 3절, ADR 0024)
- 행 d3: 계약 29c의 타입(`hbs_record`의 구조, 철자, 머리의 팩 목록과 단위 선언)
- 행 e1: 계약 24의 쌍둥이 모델, 모델 효과, `ecu_a.sim.toml`
- 행 e2: 계약 29b(`hbs_wire` 본문)와 29c의 저장 부분
- 행 f: 계약 26(레지스트리), 적재기 시그니처, 실행 입력 요약 줄
- 행 g: 계약 30(demo 팩의 파일과 모델 fixture), 계약 29의 시나리오 글, 그 스크립트 fixture

2부가 병합되어야 물결 2a와 S2-N10이 시작하고, G 차선의 S2-CGb2가 시작한다.

## 목표

- 계획 7.1절의 행 d1~g가 이 가지에 있다: 설명 문서, 컴파일되는 골격, 손으로 만든 fixture와 자료 파일, 행마다의 시험. 본문이 필요한 자리는 그 계약 절이 적은 곳에서만 `NotInThisStage`다.
- 1단계와 1부의 모든 시험은 계획이 나열한 곳 말고는 바뀌지 않고 통과한다(W-1: main은 병합 때 녹색이다).

## 필독

- `D:\hbstudio-wt\coord\packages\S2-C\plan.md`: 0절(규약 W-1~W-5와 1단계의 C-1~C-7), 1~3절, 4절의 계약 23, 24, 26, 29(29b, 29c와 시나리오 글), 30, 5절, 6절, 7.1절(행 d1~g와 그 범위), 8절, 9절. 계획의 "48"은 계약 **50**이다(결정 2절).
- 부록: `S2-C\part-data.md`(부록 B: 계약 23, 24, 26, 30), `S2-C\part-proto.md`(부록 C: 29b, 29c, 시나리오 글 C 2).
- `D:\hbstudio-wt\coord\packages\S2-C\decisions.md` 전체(계획과 다르면 결정이 맞다). 특히 2절(OD-4: 코드 없는 팩), 3절(O1), 5절(1단계 검토에서 넘어온 것), 7절(`hbs_record.md` 182행과 340행은 행 d3이 고친다; 예제 벤치 `desk3`의 `bus` 배선은 행 d1이 정한다), 8절.
- `D:\hbstudio-wt\coord\packages\S2-C\step0.md` 6절(행 d1, d2, d3, e2의 하류 자리)과 7절(특히 8: 행 e2의 `decode_line` 호출자).
- `D:\hbstudio-wt\coord\packages\S2-C1\report.md`(1부가 정한 것과 계획과 다른 곳).
- 지금의 계약 문서(`docs\interfaces\` 아래의 범위 문서들), 설계 2~5장, 7장, 14장, ADR 0027, 0028.
- `tools\README.md`의 fixture 경로 규칙과 정책 파일, `AGENTS.md` 10~12절.

## 계약과 접점

- 계약의 표면, 동작, fixture, 시험은 계획 4절과 부록이 정한다. 시그니처는 계획대로 쓴다. 컴파일하려고 바꿔야 하는 곳은 가장 작게 바꾸고 보고서에 적는다. 1부가 계획과 다르게 정한 것(`S2-C1\report.md`)이 있으면 그것이 지금의 main이다.
- 넓힘(W-2, W-3): 하류의 리터럴은 1부(행 c)의 빌더를 쓴다. 행마다의 하류 적응은 계획 7.1절의 표와 `step0.md` 6절이 나열한 자리다.
- 행 e2가 `decode_line`, `encode_line`의 시그니처를 바꾸면 `hbs_cli` 시험의 호출 다섯(`step0.md` 7절의 8)도 같은 행이 맞춘다(결정 8절).
- 전송 필드 이름: 행 e2가 `tools\policy\wire-fields.txt`(보호)를 채운다(lead.md 4절). 그 밖의 정책 파일과 매니페스트, `Cargo.lock`은 고치지 않는다. 고쳐야 하면 멈추고 보고한다.
- 기준 글(대화록, 기록 줄, 시나리오 글)은 손으로 쓴다. 시험 대상 코덱이 뱉은 것을 기준으로 삼지 않는다(lead.md 4절).
- 예제와 demo 팩의 값은 지어낸 것이고 private 값이 없다(AGENTS 4절: 주소는 192.0.2.x, 시리얼은 `EXAMPLE0001` 같은 것).
- 새 외부 크레이트는 없다.
- **물결 1a와 함께 돈다**(결정 13절): `hbs_plan/tests/cases/mod.rs`와 `hbs_bench/tests/model_findings/mod.rs`에서 이 꾸러미는 리터럴과 빌더 자리만 고치고, S2-N4a가 바꾸는 두 사례(`only_the_cases_of_later_forms_have_script_findings`, `main.output == on for 1 s`의 행)는 건드리지 않는다. `hbs_script`에서는 `src/fixtures/**`, `tests/hbs_script.rs`, 새 `tests/s2_scenarios/**`만 고친다. `hbs_schema`, `hbs_text`, `hbs_rpc`는 범위 밖이다(물결 1a가 본문을 채운다).
- **1부의 보고에서 이 꾸러미로 넘어온 것**(`S2-C\decisions.md` 9절):
  - 행 d1, d2, d3, e1은 W-3으로 자기 크레이트의 리터럴(src, `src/fixtures`, tests)과 자기 변경이 깨는 하류 src와 `#[cfg(test)]`의 리터럴을 고치고, 새 멤버는 1부의 빌더에 "선언 없음"으로 넣는다. 멤버를 `Option`으로 바꾸는 행은 빌더의 인자를 그대로 둔다(9절 행 c의 1).
  - 행 d1은 예제의 `ecu_a.dut.toml`과 `ecu_b.dut.toml`을 `fixtures\s2\errors\cycle.hbt`의 `dut-value-missing`이 `hbs_script.md` 27.4절대로 나도록 쓰고, 설계 14장과 다른 줄을 보고서에 적는다(9절 행 b의 5).
  - 행 d2는 `ValueType::Unit`의 값 모양을 정한다(9절 행 a의 4).
  - 기록 경로의 마디: 1부의 수정 회차가 얼린 기록 읽기를 `hbs_record.md` 4.1절의 마디 넷으로 되돌렸다(`hbs_wire`의 `record_segment`). 계약 29c(행 d3, e2)가 기록 경로를 넓힐 때 쓰기와 읽기, `hbs_record.md` 4.1절을 함께 넓힌다(결정 11절, 12절의 1).

## 범위 밖

- 행 h~j(꾸러미 S2-C3): 계약 25(계획 IR, 정적 검사), 29d~f(엔진 경계, 시뮬레이터 호스트, 명령줄), 기록과 대화록 fixture.
- 각 크레이트의 본문(물결 꾸러미의 몫). G 차선 크레이트, 설계, 화면 기준, 참고서, 결정 기록. 고칠 것이 보이면 보고서에 요청한다.

## 수용 기준

1. 행마다: 골격이 컴파일되고, fixture는 값을 돌려주고, "real"인 함수마다 시험이 있고, 자료 파일마다 자기 시험(요약 줄 `fixtures\s2\digests\*.txt` 포함)이 있고, `NotInThisStage`는 계약 절이 적은 자리에만 있다. 핵심 gate가 통과한다(범위의 하류 크레이트 시험도 함께 돈다).
2. 1단계와 1부의 시험이 계획이 나열한 곳 말고는 고치지 않은 채 통과한다. 고친 시험마다 계획의 어느 항목인지 보고서에 적는다.
3. std 팩의 타입 파일은 다섯 타입이고 각각 쌍둥이 모델이 있다(계약 24). demo 팩은 코드 없는 바깥 팩으로 창 없이 적재되는 파일을 갖는다(계약 30).
4. 설명 문서(범위의 `docs\interfaces\` 문서와 `demo-pack.md`)가 넓힌 표면, 보장, 호출자가 가정하면 안 되는 것, 이 단계에 없는 것, 출처를 적는다. `hbs_record.md`의 두 줄(결정 7절)이 고쳐졌다.
5. 계획 7.1절의 행 표가 이 행들에 준 소유 경로 밖을 고치지 않는다(범위 파일).

## 추측 금지

- 계획, 부록, 결정이 정하지 않은 동작이나 값을 만나면 지어내지 않고 보고한다. 계획과 `step0.md`가 다르면 `step0.md`가 지금의 main이다(1부의 병합이 그 뒤에 바꾼 것은 `S2-C1\report.md`가 말한다).

## 검토

- 이 꾸러미는 `hbs_wire`(29b)를 담으므로 행 g 뒤에 꾸러미 전체를 보는 별도 검토가 하나 있다(ADR 0026). 받아들인 결함은 한 번의 수정 회차로 고친다.

## 보고

- 파일: D:\hbstudio-wt\coord\packages\S2-C2\report.md. 행마다 에이전트가 나눠 하고 행을 닫는 에이전트가 핵심 gate와 커밋과 보고를 한다. 파일 쓰기가 막히면 같은 내용을 마지막 메시지에 넣는다.
