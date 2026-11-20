# S2-C3 2단계 계약 3부(N 차선): 행 h~j
- package: S2-C3 | 단계: 2 | 물결: 계약 3부 | 차선: N

## 문제

2단계 N 차선 계약의 1부(S2-C1)와 2부(S2-C2: 계약 23, 24, 26, 29b·c의 타입과 저장, 30)가 병합되었다. 남은 것이 3부다(`D:\hbstudio-wt\coord\packages\S2-C\plan.md` 7.1절):

- 행 h1: 계약 25의 IR(문서, 골격, `render`, 계획 fixture와 `.plan` 글, 닫힘과 완성의 표면). **이 행이 3a로 먼저 병합된다.** S2-N9a와 G 물결 3이 그것을 기다린다.
- 행 h2: 계약 25의 검사(검사마다 통과, 실패, 진단의 세 쌍, 말뭉치의 결합 줄, `boot.messages`, 1단계 계획 fixture의 2단계 짝)
- 행 i1: 29d 엔진 경계 / 행 i2: 29e 시뮬레이터 호스트와 띄우는 인자 / 행 i3: 계약 50(`fmt` 밖 전부)과 29f
- 행 j1: 기록(`*.run.jsonl`, 첨부, `events_<id>()` 등, demo 실행) / 행 j2: 대화록 / 행 j3: `a_<id>` 아홉의 재발행, `runs.txt`, `fixtures/README.md`
- 2부의 보고와 그 판정이 이 꾸러미에 넘긴 계약 넓힘(결정 23절): `hbs_schema`의 `Value::Unit`, 기록 쪽의 값과 머리 멤버, `as`의 철자 둘.

나머지 행(h2~j3)이 3b로 병합되면 물결 3b~5가 시작한다.

## 목표

- 계획 7.1절의 행 h1~j3과 아래 "결정 23절의 넓힘"이 이 가지에 있다: 설명 문서, 컴파일되는 골격, 손으로 쓴 fixture와 기준 파일(계획, 검사, 기록, 대화록), 행마다의 시험. 본문이 필요한 자리는 그 계약 절이 적은 곳에서만 `NotInThisStage`다.
- 1단계, 1부, 2부의 모든 시험은 계획과 이 지시가 나열한 곳 말고는 바뀌지 않고 통과한다(W-1).

## 필독

- `D:\hbstudio-wt\coord\packages\S2-C\plan.md`: 0절(W-1~W-5), 1~3절, 4절의 계약 25, 29(29d~f와 시나리오 글), 48(= 계약 **50**, 결정 2절), 5절, 6절, 7.1절(행 h1~j3과 그 범위), 8절, 9절, 10절.
- 부록: `S2-C\part-lang.md` 4절(계약 25), `S2-C\part-proto.md` 2절과 3.3~3.6절(29c의 남은 것, 29d~f), 부록 C 1절(시나리오의 잘못), `S2-C\part-data.md`(계약 26과 30을 읽는 자리).
- `D:\hbstudio-wt\coord\packages\S2-C\decisions.md` 전체(계획과 다르면 결정이 맞다). 특히 8절, 9절(행 a의 6, 행 b의 3·6·9), 11~12절, 14절, 16절, 18절, 20~23절.
- `D:\hbstudio-wt\coord\packages\S2-C\step0.md` 6절(행 h1, i1의 하류 자리)과 7절.
- `D:\hbstudio-wt\coord\packages\S2-C1\report.md`, `S2-C2\report.md`(2부가 계획과 다르게 정한 것; 부록에 행 d1~f).
- 지금의 계약 문서(`docs\interfaces\` 아래의 범위 문서들), 설계 6~8장, 14장, ADR 0027, 0028.
- `tools\README.md`의 fixture 경로 규칙과 정책 파일, `AGENTS.md` 10~12절.

## 행과 단위

행마다 커밋 하나다. 한 행의 단위들은 같은 파일을 쓰지 않는다. 소유 경로는 계획 7.1절의 표와 아래다.

| 행 | 단위 | 소유(설명 문서 밖) |
|---|---|---|
| h1 | 계약 25 IR(계획 표의 h1) + `hbs_schema`의 넓힘 | 계획 표의 h1. 그리고 `hbs_schema` src와 tests, `hbs_schema.md`(아래 "결정 23절의 넓힘" 1) |
| | **주도 세션이 행 h1의 커밋을 3a로 병합한다.** | |
| h2 + 29c | 단위 h2: 계획 표의 h2. 단위 29c: 아래 "결정 23절의 넓힘" 2~4 | h2: 계획 표의 h2. 29c: `hbs_record`와 `hbs_wire`의 src와 tests, `hbs_record.md`, `hbs_wire.md`, 그 넓힘이 깨는 하류(`hbs_engine`, `hbs_run_store`, `hbs_cli`)의 리터럴 |
| i1 + i2 | 계획 표의 i1, i2 | 계획 표의 i1, i2 |
| i3 | 계획 표의 i3 | 계획 표의 i3 |
| j1, j2, j3 | 계획 표의 j1, j2, j3(행마다 하나) | 계획 표의 j1, j2, j3 |

## 계약과 접점

- 계약의 표면, 동작, fixture, 시험은 계획 4절과 부록이 정한다. 1부와 2부가 계획과 다르게 정한 것(두 보고서와 병합된 계약 문서)이 지금의 main이다. 컴파일하려고 바꿔야 하는 곳은 가장 작게 바꾸고 보고서에 적는다.
- 넓힘(W-2, W-3): 하류의 리터럴은 1부의 빌더를 쓴다. 행마다의 하류 적응은 계획 7.1절의 표와 `step0.md` 6절이 나열한 자리다.
- 기준 글(계획 글, 검사의 진단, 기록 줄, 대화록)은 손으로 쓴다. 시험 대상 코드가 뱉은 것을 기준으로 삼지 않는다.
- 전송 필드 이름: 새 묶음 B 필드가 생기면 `tools\policy\wire-fields.txt`(보호)에 더한다. 그 밖의 정책 파일과 매니페스트, `Cargo.lock`은 고치지 않는다. 고쳐야 하면 멈추고 보고한다.
- 예제와 demo의 값은 지어낸 것이고 private 값이 없다.
- 새 외부 크레이트는 없다.

**결정 23절의 넓힘**

1. (행 h1) `hbs_schema::Value`에 `ValueType::Unit`의 값 갈래 `Value::Unit(Unit)`을 더한다(계약 14 넓힘, 행 d2가 정한 모양). `crates\hbs_schema\src\unit.rs`의 문서 주석과 `hbs_schema.md` 4.6절의 예 `demo.speed`를 팩 id `demo`가 아닌 예로 바꾼다(증명 규칙 L-7. demo 팩의 차원은 `demo.rotation`이다).
2. (29c) 머리가 선언하지 않은 단위 기호를 지닌 값은 "그 글을 지닌 값"으로 읽는다. 그 타입은 `hbs_record`(계약 29c)에 두고 `hbs_schema::Value`에 두지 않는다. `hbs_record.md` 4.5절의 그 문장을 맞춘다. `hbs_wire`의 읽기 본문은 S2-N12의 몫이다.
3. (29c) `Value::Path`(이미지 값 포함)와 `Value::Role`의 기록 철자를 `as`의 목록에 더한다(계약 29가 철자의 주인이다, ADR 0028 D). 행 j1이 `s2_flash`의 기록을 쓰기 전이다.
4. (29c, i3) 기록 머리에 선택을 쓴 그대로(OD-66 (a))와 이미지 해시(설계 7장)를 싣는다. 29c 단위가 `hbs_record`의 멤버를, 행 i3이 그 값을 채우는 계약을 더한다. 실행 입력 다이제스트는 계획 3.5절의 줄 그대로다(이미지 줄 없음). 같은 파일이 `dut`와 `listed_dut`에 함께 들 때의 규칙은 행 i3이 계약 50에 적는다. `hbs_record::PackPlace`와 `hbs_catalog::PackPlace`는 둘로 두고 계약 50이 옮긴다.
5. (29c) `MAX_SCOPE_DEPTH`(64)가 `hbs_catalog`의 `MAX_CALL_DEPTH`로 만들 수 있는 가장 깊은 계획보다 얕지 않은지 보고 문서에 적는다. S2-C2 검토의 셈(결정 24절의 10): `MAX_DEPTH` 16 안에서 한 파일은 약 15겹의 범위를 열고, `MAX_CALL_DEPTH` 8의 그룹 호출이 겹치면 대략 15 + 8×15겹이다. 행 f의 컴파일 때 단언은 다른 양을 견준다.
6. (29c) 기록 머리의 단위 선언에 대한 `with_units`의 문제를 저장소와 `read_run`이 지금 버린다. 그 문제를 보일 자리를 위 2의 "그 글을 지닌 값"과 함께 정한다(결정 24절의 9).

**행마다 넘어온 것**

- 행 h1:
  - 결정 9절 행 b의 9: `hbs_plan.md`가 `always-needs-window`와 `empty-window`가 `hbs_script`로 옮겨 간 것(OD-18)과 두 크레이트의 같은 철자를 가르는 법을 적는다. 결정 16절: `hbs_plan`의 사례 이름 `later_forms_have_the_script_findings_only`를 그 답에 맞게 바꾸고, 두 크레이트의 `empty-window`를 정리한다. 결정 11절: `hbs_plan.md` 9절의 "`+-`, 문자열 … | 계약 22" 줄.
  - 결정 11절, 14절(S2-C1 검토 F3): `QuantityError`를 와일드카드로 받는 자리, 온도 규칙(`TemperatureScales`, `RatioOfTemperature`)을 진단이 보이는 이름, `hbs_plan/src/action.rs`의 낡은 주석.
  - 결정 23절의 7: 타입이 선언한 기본값(예: `probe.read32`의 `mask`)은 계획의 결합이 채우고 그 출처를 지닌다. 세계는 채우지 않는다.
  - 결정 23절의 8: 모델 조건이 사건을 읽으면 계약 25의 검사가 진단을 낸다(`operand-not-allowed`, 부록 B D-3.6). 검사의 사례는 행 h2다.
  - 결정 23절의 10: `ImportRead::PathForm`과 `Unreadable`이 계획 입력에 실려 가져오기 줄의 진단으로 보인다. 지우지 않는다.
  - 결정 24절의 7: `safe-word-unknown`은 `hbs_catalog`(16.11절, `safe.default`가 위치가 아님)와 계약 25(역할의 낱말이 타입의 위치가 아님)에서 쓰인다. `empty-window`와 같이 두 뜻을 가르는 법을 `hbs_plan.md`에 적는다.
  - S2-C2 검토 F15: `hbs_schema.md` 586행 근처의 "`hbs_wire`의 기록 줄 읽기는 … 넷만 받고 … `WrongType { field: "path" }`로 거절한다"는 행 d3 뒤로 사실이 아니다(읽기는 `ScopeSeg::parse`의 일곱 마디를 받는다). 고친다.
- 행 h2: 결정 9절 행 b의 6(`boot.diag`의 세 줄, `path-needs-raw`, 6행의 `unresolved`).
- 행 i1:
  - `OpenedRole::ratings`는 `hbs_wire::device::ratings_from_wire`로 짓고 `groups`는 `Endpoint::groups`에서 온다. 그 함수는 `Received<Vec<Rating>>`를 돌려준다. 그 `unknown_fields`는 본문의 모르는 멤버처럼 다룬다(29f). `ratings`의 꼴은 `{"items":[{kind, min?, max}]}`이고 정격이 없으면 `{}`다(`hbs_wire.md` 17.3, 결정 25절).
  - 안전 동작이 아닌 동작이 만든 보유(`debugger.power_on`이 켠 대상 전원)를 범위 끝과 실행 끝에 내리는 규칙을 29d가 적거나, 3단계 안전 관문의 항목으로 이름 붙인다. 이름 없이 남기지 않는다(`hbs_catalog.md` 16.3, 결정 25절).
- 행 i2: 시뮬레이터는 `ratings_to_wire`로 열기 답의 `ratings`를 짓는다(정격이 없는 쌍둥이는 `{}`). `hbs_simhost/src/session.rs`의 `of_bundle_b`와 `handle`의 묶음 B 갈래, `tests/premises/`의 두 시험. `hbs_simhost/src/text.rs`의 낡은 주석과 `QuantityError` 와일드카드(위 h1과 같은 결정).
- 행 i3:
  - 29a의 `FLOW_SEND_SLOTS`(결정 9절 행 a의 6)를 29f가 적는다.
  - 적재기는 `hbs_files::find_project`에 `..`가 없는 절대 경로를 넘긴다(거절은 `FindProjectError::NotAbsolute`, `ParentSegment`). `NotAbsolute`의 글은 "절대 경로가 아님"이다. 사슬 오류(`Cycle`, `TooDeep`, `NotText`)는 발췌와 함께 보인다(`hbs_files.md` 16.1, 결정 25절).
  - `hbs_cli.md` 8절에 행: `FoldError`의 두 메시지(`hbs: <기록>: 기록이 아니다: 범위가 64겹보다 깊은 줄(n <n>)`, `hbs: <기록>: 쓸 수 없음(이 단계에 없음): 이 단계가 접지 않는 줄(n <n>)`), `StoreError::NotInThisStage`와 `WireError::NotInThisStage`의 글.
  - 명령 없음의 글(`hbs: 명령이 없다. 이 단계의 명령은 run과 fmt다`)은 병합될 때마다 사실이어야 한다(결정 22절). 이 행이 명령을 더하면 그 글과 그것을 고정한 시험을 함께 맞춘다.
- 행 j1:
  - 줄 입력(행 e1의 요청 8): S3에서 `M7`의 프레임은 프레임 스트림의 구독이 생긴 뒤(둘째 반복부터) 장벽 앞에 놓인다. `M3`, `M4`는 시각 0에 `World::new` 안에서 쓴다. S1의 배너는 `ign.close` 뒤 300 ms에 나고 250 mA의 전류도 그때부터다.
  - `tests/s2_scenarios`에 일곱 파일(시나리오 글 넷, demo `.hbt` 셋)의 `parse(&document_<id>()) == script_<id>()`를 더한다(행 g의 요청 2).
  - `pair`의 기준이 선택이 뺀 테스트를 기록에서 어떻게 보이는지 정하고 적는다(행 g의 요청 7. 계약 29와 50).
  - 이 행이 시나리오 글을 고치면 `hbs_record.md` 16절(그 글의 바이트, 줄, sha256 표와 줄별 기대 경과)을 같은 커밋에서 맞춘다(결정 24절의 11).
  - `stream_faults`의 step "Window end without a watermark"(제목은 행 g가 정했다)가 시뮬레이션의 워터마크 규칙(B16 (c)) 아래에서 낼 수 없는 잘못이면 그 step을 고치고 이유를 적는다(행 g의 요청 8).
- 행 j3: `fixtures/README.md`의 2단계 표에 `hbs_files::fixtures::example_project()`, `example.txt`의 두 이미지 다이제스트, 해시한 글을 가진 다이제스트 파일(`registry.txt`, `runs.txt`, `demo.txt`)의 꼴(둘째 칸이 이름표)을 맞추고, 결정 9절 행 b의 3(`fixtures/s2/errors/*.hbt`의 문장과 `DIAG_CASES`)을 반영한다.

**다른 꾸러미와 함께 돈다.** 같은 main에서 S2-N6(`hbs_catalog`), S2-N7(`hbs_bench`), G 차선의 `hbs_workspace` 계약 꾸러미가 다른 worktree에서 돈다. 이 꾸러미는 `hbs_catalog`, `hbs_bench`, `hbs_files`, `hbs_sim`(17~27절의 문서 밖)의 src와 tests를 고치지 않는다. 그 크레이트를 고쳐야 하면 멈추고 보고한다.

## 범위 밖

- 각 크레이트의 본문(물결 꾸러미의 몫). `debugger@1` 쌍둥이의 `reset` 항목과 `hbs_catalog.md`의 예(S2-C4). G 차선 크레이트, 설계, 화면 기준, 참고서, 결정 기록. 고칠 것이 보이면 보고서에 요청한다.

## 수용 기준

1. 행마다: 골격이 컴파일되고, fixture는 값을 돌려주고, "real"인 함수마다 시험이 있고, 기준 파일마다 자기 시험(요약 줄 `fixtures\s2\digests\*.txt` 포함)이 있고, `NotInThisStage`는 계약 절이 적은 자리에만 있다. 핵심 gate가 통과한다(범위의 하류 크레이트 시험도 함께 돈다).
2. 1단계, 1부, 2부의 시험이 계획과 이 지시가 나열한 곳 말고는 고치지 않은 채 통과한다. 고친 시험마다 계획이나 결정의 어느 항목인지 보고서에 적는다.
3. 계획 7.1절의 시나리오마다 계획 글, 기록, 대화록이 손으로 쓰여 있고, 1단계 기준 파일의 2단계 짝과 `a_<id>` 아홉의 재발행이 있다.
4. 설명 문서(범위의 `docs\interfaces\` 문서)가 넓힌 표면, 보장, 호출자가 가정하면 안 되는 것, 이 단계에 없는 것, 출처를 적는다. 위 "넘어온 것"의 문서 항목이 반영되었다.
5. 이 지시와 계획 7.1절이 준 소유 경로 밖을 고치지 않는다(범위 파일).

## 추측 금지

- 계획, 부록, 결정이 정하지 않은 동작, 값, 보이는 낱말을 만나면 지어내지 않고 보고한다. 계획과 `step0.md`가 다르면 `step0.md`가, 그것과 1부·2부의 보고가 다르면 병합된 main이 맞다.

## 검토

- 이 꾸러미는 엔진, 시뮬레이터 호스트, 명령줄을 담으므로 마지막 행 뒤에 꾸러미 전체를 보는 별도 검토가 하나 있다(ADR 0026, 결정 8절). 행 h1(3a)은 인수 점검과 핵심 gate로 먼저 병합하고, 검토는 h1도 함께 읽는다(결정 23절의 19). 받아들인 결함은 한 번의 수정 회차로 고친다.

## 보고

- 파일: D:\hbstudio-wt\coord\packages\S2-C3\report.md. 행마다 에이전트가 나눠 하고 행을 닫는 에이전트가 핵심 gate와 커밋과 보고를 한다. 파일 쓰기가 막히면 같은 내용을 마지막 메시지에 넣는다. 행을 닫는 에이전트는 자기 행의 소절을 쓰고, 마지막 행(j3)을 닫는 에이전트가 꾸러미 전체의 수용 기준 대조를 쓴다.
