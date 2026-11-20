# S2-N9a 2단계 물결 3a: `hbs_plan` 1부 (결합: 노드, 펼침, 값, 역할과 슬롯, import의 닫힘, 완성)
- package: S2-N9a | 단계: 2 | 물결: 3a | 차선: N

## 문제

계약 25(계획 IR)가 표면, 골격, 계획 fixture와 `.plan` 글과 함께 병합되었다(S2-C3 행 h1, 3a). `hbs_plan`의 결합은 아직 1단계의 것이고, 계약 25의 꼴은 `not-supported-yet`나 골격(`NotInThisStage`)으로 답한다. 이 꾸러미가 결합의 본문을 채운다. 정적 검사와 사전 점검(S2-N9b), 엔진(S2-N14), 명령줄(S2-N16a), G 차선의 분석(물결 3)이 이것을 기다린다.

## 목표

- 계약 25의 "Wave" 첫 꾸러미(`D:\hbstudio-wt\coord\packages\S2-C\plan.md` 4절 계약 25): `build`가 모든 시나리오 id의 계획 fixture와 같고, 펼침, 값, 등급 규칙, `close_imports`(되풀이, 한도, 대소문자 어긋남, 꾸민 읽기로), `listed_profiles`, `complete`가 `completion_cases()`와 같다.
- 결합의 진단(노드, 역할, 슬롯, 결합)이 진짜다(결정 29절의 5).

## 필독

- `docs\interfaces\hbs_plan.md` 전체(특히 3~5절, 4.12~4.13, 11절, 15절), `hbs_script.md`, `hbs_catalog.md`(레지스트리, `group_command`), `hbs_bench.md`(프로필), `hbs_schema.md`(`Value::Unit`), `demo-pack.md`. 설계 6장.
- `D:\hbstudio-wt\coord\packages\S2-C\part-lang.md` 4절(특히 4.1, 4.2, 4.6의 1, 2, 4, 5, 6, 8, 4.7, 4.8).
- `D:\hbstudio-wt\coord\packages\S2-C\plan.md` 0절, 4절의 계약 25, 7.2절의 S2-N9a 행. `S2-C\decisions.md` 23절, 28~31절.
- `D:\hbstudio-wt\coord\packages\S2-C3\report.md`의 행 h1 소절, `S2-N6\report.md`, `S2-N7\report.md`, `S2-N8\report.md`, `S2-C4\report.md`.

## 계약과 접점

- 표면, 동작, fixture는 계약 문서가 정한다. fixture와 자료 파일(`src/fixtures/**`, `fixtures\`)은 고치지 않는다. 본문이 fixture와 다르게 답해야 하면 멈추고 보고한다.
- 결정 17절: 이 꾸러미가 없앤 골격과 표지, 정한 읽기를 `hbs_plan.md`에 적는다.
- **넘김**(결정 29절의 4): 결합의 `always-needs-window`와 `empty-window`가 `hbs_script`로 옮겨 갔으므로 결합에서 없앤다. 1단계 시험 셋이 새 답을 받는다: `tests/cases`의 두 사례와 `tests/kind`의 `KINDS`. 고친 시험마다 근거를 보고서에 적는다. 그 밖의 1단계 시험은 고치지 않는다.
- **새 멤버**(결정 23절의 16, 28절): 이 꾸러미 뒤에 결합이 받는 것: 읽기의 인자, 기본값이 있는 인자(타입이 선언한 기본값은 결합이 채우고 출처 `PlanValue::Default`를 지닌다, 결정 23절의 7), 그룹 멤버, 사건, 위치 꼴의 안전과 `BySafeSide`(지금은 `not-supported-yet`). `PlanKind::NotSupportedYet`는 코드 명령에만 남는다(부록 A 4.6의 9).
- 팩 그룹의 줄은 `PlanInput::pack_groups`로 받는다(결정 29절의 2). `group_command`는 그 노드를 해석한 `&TextDocument`를 받아 파일의 실제 줄 번호를 주고, 값이 없는 범위·기본값의 `param` 줄은 `GroupCommandError::Param`, 문서에 없는 노드는 `NotInDocument`다(S2-C4, 결정 30절).
- 결정 31절의 7과 9: `tests/skeleton`이 골격 표식을 찾는 파일 목록에 `fixtures/checks.rs`를 넣는다. `repeat-limit`의 `MAX_LOOP_DEPTH`는 펼친 계획의 깊이(호출 너머)를 센다는 것을 `hbs_plan.md`에 적고 시험한다(그래야 가장 깊은 계획이 18겹이고 기록의 `MAX_SCOPE_DEPTH` 64 안에 든다).
- 하류(`hbs_engine`, `hbs_cli`)가 그대로 컴파일되고 시험을 통과해야 한다(W-1). 엔진은 계약 25의 꼴에 `NotInThisStage`로 답한다(S2-C3 행 i1).
- 같은 main에서 S2-C3(행 h2~j3)이 돌고, 그 가지에는 이미 `hbs_plan`의 `src/fixtures/checks.rs`, `src/fixtures/mod.rs`, `tests/checks/**`, `tests/hbs_plan.rs`(모듈 줄 하나), `hbs_plan.md` 4.13절의 변경이 있다(아직 main에 없다). 두 가지가 같은 줄을 고치지 않도록 이 꾸러미는 그 파일들을 고치지 않는다: 새 시험은 `tests/hbs_plan.rs`에 모듈 줄을 더하는 대신 이 꾸러미의 새 시험 대상 파일(`tests/` 바로 아래의 새 `.rs`와 그 모듈 폴더)에 둔다. 기존 시험 모듈 안의 사례를 고치는 것은 된다.

## 범위 밖

- 정적 검사와 사전 점검(S2-N9b), 엔진, 명령줄, G 차선의 분석.

## 수용 기준

1. 부록 A 4.6의 1: `build`가 시나리오 id마다 `plan_<id>()`와 같고 `<id>.plan`으로 그려진다(해석한 스크립트와 손으로 지은 스크립트 모두).
2. 4.6의 2: `boot`와 `s3_cycle`의 펼침 지도; 한 테스트 안의 같은 그룹 두 호출이 다른 단계 참조를 준다; 되부름, import 되풀이, 같은 그룹 둘, 없는 import, 대소문자 어긋남이 각자의 종류를 준다.
3. 4.6의 4, 5: 1.2절의 등급 규칙마다 사례 하나; `cycle`의 `dut-value-missing`이 `ecu_b`를 이름 짓는다; 프로필에 맞지 않는 테스트는 `NotApplicable`로 건너뛰고 노드가 없다; `boot`가 `ecu_a`와 `ecu_b` 모두에서 오류 없이 지어진다.
4. 4.6의 6, 8: 결정성과 다시 읽은 바이트에서의 같음, `build`가 어떤 스크립트에서도 panic하지 않음, 스크립트 진단을 옮김, 묶이지 않은 부분이 있는 줄에서 노드를 만들지 않음(속성 시험).
5. `listed_profiles`, `close_imports`, `complete`(`completion_cases()`)가 진짜이고 시험이 있다.
6. 범위의 하류 크레이트 시험이 통과한다. 핵심 gate가 통과한다.

## 추측 금지

- 계약 문서와 부록이 정하지 않은 결합 규칙, 값의 뜻, 진단의 자리를 만나면 지어내지 않고 보고한다.

## 보고

- 파일: D:\hbstudio-wt\coord\packages\S2-N9a\report.md. 파일 쓰기가 막히면 같은 내용을 마지막 메시지에 넣는다.
