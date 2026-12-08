# P3-C1 보고
- rev: 24 | package: P3-C1 | status: done
- branch: pkg/P3-C1 | commit: 3ba155ca8003509813bdd20dcf0f476f147608c6 | gate: PASS

## 변경 요약
- **ADR.** 새 기록 0061(세션 자원·집계 읽기·아티팩트, 선언과 언어)과 0062(비밀과 가림, 선언과 언어)를 썼고 `docs/adr/README.md` 색인에 두 줄을 더했다. 전송·기록·호스트의 결정은 P3-C2의 몫이라고 두 기록에 적었다.
- **설계.**
  - 2장: 행 넷(집계 읽기, 세션, 아티팩트, 비밀).
  - 3장: 세션, 집계, 아티팩트, 비밀 인자와 민감한 읽기, `max_rate`.
  - 4장: 코드 명령의 `artifacts`와 `secret`, 묶음 E는 P3-C2라는 것, J199의 팩 프로세스 시작.
  - 5장: 인자 타입 `secret`·`table`, 정적 검사 목록.
  - 6장:
    - 6.2: 키워드 34개, `update`를 `start` 다음에.
    - 6.3: `$secret.<이름>`.
    - 6.4: 문법(`update`는 `action`의 갈래, 원천에 핸들 주석).
    - 6.5: 창 표에 `update` 줄.
    - 6.6: `update h`와 `h.state` 행.
    - 6.7: 세션.
    - 6.8: 인자 낱말 `secret`.
  - 13장: Q6 줄을 고침, 통신 재생과 표 파일의 구별, 위험 둘(세션의 개별 송신, L-SECRET-DERIVED), 언어의 자람.
  - README: 「3단계 계약 1」 결정 묶음.
- **계약 문서.**
  - `hbs_schema.md`의 「P3-C1」: `ValueType::Secret`.
  - `hbs_catalog.md`의 「P3-C1」: 세션 표의 키, 표·비밀 인자, `aggregate`·`sensitive`, `max_rate`, `artifacts`, 쌍둥이 세션과 집계 원시, 이름 참조, 진단 둘(`session-stop-unfit`, `aggregate-invalid`), 키워드 표, 모델 `DeviceType::resources`(P3-N1).
  - `hbs_script.md` 33절: `update`, 핸들 읽기(새 꼴 없음), `Reference::Secret`.
  - `hbs_plan.md`의 「P3-C1」: 결합, 차례의 검사, 결합 진단 열하나, 단계 거부, 계획 글·투영·사전 점검·완성.
  - `hbs_sim.md`의 「P3-C1」: 틱, 갱신, 스스로 끝남, `max_live`, 멈추는 동작, 집계의 이력·창·거르기·근거.
  - 등록부 3.13절, 코드 지도(`pure.md`의 모듈·시험 행과 다섯 크레이트의 수, 총계를 다시 셈), 용어집 일곱 줄, `fixtures/README.md`의 s15 절.
- **골격(컴파일되는 공개 표면, 본문이 필요한 곳은 `NotInThisStage`).**
  - `hbs_schema::ValueType::Secret`(낱말 `secret`).
  - `hbs_catalog::session`: 자료, 상태 낱말, 상한 셋, `state_field`, `ResourceDecls`와 그 조회, 골격 `decode_resources`.
  - `hbs_script::session`: `UPDATE`, `SECRET`, `Update`.
  - `hbs_plan::session`: `PlanSessionStart`, `PlanUpdate`, `HandleRead`, `SecretSource`, 골격 `capture_items`.
  - `hbs_sim::session`: 답의 자료와 `World::session_start`, `session_update`, `session_read`, `session_stop`, `aggregate`의 골격.
  - `Keyword`에는 갈래를 더하지 않았다(지시대로).
- **손 fixture `fixtures/s15/session/`.**
  - `pack/pack.toml`, `pack/types/bus.type.toml`(`rig.bus@1`, 모든 새 키).
  - `pack/decl.cases`(`hbs-session-decl 1`, 사례 47).
  - `syntax/session.hbt`, `syntax/refused.hbt`·`.diag`, `syntax/plan-refused.hbt`·`.diag`, `syntax/profiles/*.csv` 셋.
  - `twin/session.timeline`(`hbs-session-twin 1`, 사례 6).
- **기존 시험 하나 조정.** `hbs_catalog/tests/keywords`의 `the_keywords_are_those_of_design_6_2_in_its_order`가 설계 6.2의 목록에서 `update`를 빼고 견주고, 그 낱말이 목록에 있는지 본다. 이 빼기는 P3-N1이 지운다(SLOT-C의 전례).

## 수용 기준별 근거
1. **계약 문서의 예가 손 fixture로 있고 판 필드가 있다.**
   - 타입 파일은 `type = "rig.bus@1"`, 사례는 `hbs-session-decl 1`, 말뭉치·거부는 `hbt 1`·`hbs-diag 1`, 시간선은 `hbs-session-twin 1`이다.
   - 계약 문서의 예(`update hb data=…`, `bus.rate.count …`, `$secret.diag_key`, 표 인자, 쌍둥이 세션과 집계)는 모두 이 파일에 있다.
   - 새 시험이 fixture의 일관성을 본다:
     - 지금 복호기는 새 꼴에서만 거부하고, 새 꼴마다 지적이 하나 이상 있다.
     - 사례의 바꿈은 한 자리이고 종류와 층이 짝을 이루며, 자리의 끝 키가 바뀐 글에 있다.
     - 진단 표 둘은 줄:칸과 바이트 범위가 같은 자리이고, 결합 표의 종류와 심각도가 계약의 표와 같다.
     - 시간선의 `sent`, `count`, `max_gap`, `basis`가 계약의 규칙으로 센 값이다.
     - 지금 해석기에서 `update` 줄은 `unknown-keyword`뿐이다.
2. **골격이 컴파일되고 기존 시험이 통과한다.** 다섯 크레이트 전체 시험(`--all-features`)이 통과했다: catalog 281, plan 349, schema 213, script 318, sim 242와 단위 시험. clippy `--all-targets -D warnings`도 깨끗하다.
3. **핵심 gate PASS.** 아래 출력이다.

## 설계 결정과 이유
- **기록 판.** 3단계의 기록 변경은 판 7로 모은다. 판 6은 ADR 0067이 차지했다. 이 꾸러미는 판 번호를 글로만 적었다.
- **핸들 읽기에 새 꼴을 두지 않았다.** `h.state`는 이미 `역할.읽기` 꼴로 읽힌다(`Operand::Reading`). 모호함은 새 결합 지적 `handle-is-role`로 막는다. 기존 fixture에 역할과 같은 이름의 핸들은 없다.
- **`h.state`는 엔진이 아는 값이다.** 답과 세션 사건으로 알고 폴링하지 않는다. 필드만 세션의 `poll_period`로 읽고, 그래서 `poll_period`는 필드가 있을 때만 받는다. 핸들 읽기는 레벨이라 `then` 줄로는 `then-needs-event`이고, 끝 읽기와 `watch`는 받는다. `update`는 `slot` 아래와 창 아래에서 `child-not-allowed`이고 슬롯 step의 맨 위 줄로는 쓴다. 이것이 지시가 물은 슬롯·순서 기대와의 관계다.
- **세션 표의 규칙.**
  - `update`의 인자는 선언 목록으로 제한하고, 효과는 `de_energize`를 받지 않는다.
  - `max_live`는 필수이고 1~16이다(코드 상수, 수 자체의 근거는 기록에 없다고 ADR에 적었다).
  - device 세션에는 멈추는 동작 `stopped_by`(같은 그룹, 모든 역할에서 `de_energize`, 매개변수 없음)가 있어야 한다. 이 규칙은 `released_by`와 따로다.
- **Q2 표 파일.** 세션 인자만 `type = "table"`과 `columns`를 받는다. 값은 커밋된 CSV(머리 행 = 열 이름, 칸 = 따옴표 없는 `.hbt` 값, 100,000행까지)다. 계획의 지적은 `table-file-missing`, `table-file-invalid`이고, 바이트를 입력에 싣는 길은 P3-C2다.
- **집계.** `aggregate = { of, over }`를 쓰고, 집계 읽기의 인자에만 `filter`(`of`의 필드)를 허용한다.
  - 쌍둥이의 근거에서 `lost`는 늘 0이다. 이력이 넘치면 `from`이 덮은 구간을 말한다(잃음을 지어내지 않는다).
  - `max_gap`은 창의 시작과 끝을 포함한다.
- **아티팩트.** `max_bytes`는 정수 바이트이고 1 GiB까지다. 초안 예의 `"64MiB"` 글은 제품 단위 표에 `MiB`가 없어서 쓰지 않았다. 코드 명령의 `artifacts`(매니페스트)는 P3-C2에 두었다.
- **잡기 경고.** `max_rate` × 확실한 시간(알려진 `wait`, `slot`, `within … full`)이 첨부의 줄 상한을 넘으면 경고 `capture-lines-exceeded`다. 아래쪽 어림이고 `record-lines-exceeded`와 같은 호출자 길로 낸다.
- **비밀.**
  - 지적은 `secret-literal`과 `secret-flow`다.
  - 민감한 읽기를 판정 줄이 바로 읽는 것은 받는다(판정은 남고 값은 표지).
  - 쌍둥이의 식은 `secret` 인자를 쓰지 못한다(`twin-name-unknown`).
  - `$secret` 혼자는 `line-invalid`다(`$dut`처럼). 지금 `let secret`을 `$secret`으로 쓰는 파일이 P3-N1 뒤에 깨진다. 저장소에는 그런 파일이 없다.
- **모델.** P3-N1이 `DeviceType`에 멤버 하나 `resources: ResourceDecls`만 더한다. `Reading`, `Verb`, `Param`, `Stream`, `Twin`의 글자가 여러 크레이트에 있어서 W-3을 줄이려는 것이다.
- **J199.** 코드 명령 팩의 프로세스는 실행을 시작할 때 띄우고, 명령 호출의 기한은 `command.run`부터 센다(ADR 0061 결정 13). 상수와 바이트는 P3-C2다.
- **단계 거부.** P3-N1은 P3-N2·N4·N6이 돌리기 전까지 세션, 갱신, 핸들 읽기, 집계, 비밀, 표 인자의 줄에 `not-in-this-stage`를 낸다(SLOT-N1의 전례).
- **Q5.** 디버거 그룹 셋은 P3-N7에 두었다. **Q6.** 13장의 그 줄을 「제품이 싣는 지원의 제외이고 바깥 팩은 막지 않는다」로 고쳤다.

## gate 출력
```
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1895 file(s) from 33 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 409 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, links, vendor, layers, scans, dependencies, clippy, tests)
```
(첫 실행은 `[format]`에서 FAIL이었다: 새 시험의 rustfmt 차이다. `cargo fmt`로 고쳐 커밋 3ba155ca8에 담았고, 이 PASS는 그 커밋의 것이다.)

## 계약과 다른 점, 남은 것
- `hbs_engine.md`(가드, 시작 전 안전 계획 저장, 해제 차례, 상태 `unknown`, 집계 판정 불가)는 이 꾸러미에서 쓰지 않았다. P3-C2가 쓸 것으로 ADR 0061 결정 6·8에 적어 두었다.
- `ux.md` 3절의 고정 어휘, `hbs_bench`의 `{ secret = "<이름>" }`, 매니페스트 `artifacts`는 P3-C2·C4다.
- `ValueType::Secret`을 이 크레이트 밖의 와일드카드 갈래가 받는 자리는 훑지 않았다. P3-N1이 훑는다.
- `Reference`와 `DeviceType`의 글자가 있는 외부 크레이트 목록은 글자 훑기의 결과다(P3-N1이 확인한다).
- 코드 지도는 다섯 크레이트와 총계만 다시 셌다. 다른 크레이트의 칸은 그대로다.

## 의존성과 lock 변경
없음.

## 리드에게 요청
1. **P3-N1의 차선.** G 차선이어야 한다:
   - `Keyword::Update`가 `hbs_workspace`와 짝지어진다.
   - `DeviceType` 글자가 `hbs_view_monitor`에 있다.
   - `Reference::Secret`이 `hbs_bench`·`hbs_record`의 `match`에 닿는다.
   - 범위에 `hbs_cli`, `hbs_engine`, `hbs_knowledge_mcp`, `hbs_wire`(`DeviceType` 글자)도 필요하다.
2. **P3-C2에 넣을 것.** `hbs_engine.md`의 세션·집계 몫(결정 6·8)과 팩 프로세스 시작(J199)의 상수·호스트 계약.
3. **수용 기준 초안(지금 사실로 고침).**
   - **P3-C2**(계약):
     - 묶음 E(`device.session_start/update/read/stop`, `device.session_event`, `device.safe_plan`의 `session_id`)의 손 대화록.
     - `basis`의 바이트와 판정 규칙.
     - `artifact_dir`·`artifacts`와 결과 낱말 여섯.
     - 기록 판 7(세션의 `resource` 줄 `op` 넓힘, `artifact` 줄, 근거, 비밀 표지 `{"secret":…}`, 「비밀을 읽지 않음」 머리) 손 기록, 판 1~6은 그대로 읽힘.
     - 표 파일의 `PlanInput`·입력 다이제스트 줄.
     - 코드 명령 매니페스트의 `artifacts`·`secret`.
     - 팩 프로세스 시작 기한 상수.
     - `hbs_engine.md`의 가드·안전 계획·해제·`unknown`·집계 판정 불가.
     - 핵심 gate PASS.
   - **P3-C3**(계약): 조작 상대(`kind = "ops"`)와 벡터 자료 판 2, 세션의 SafetyEof 벡터 둘(세션이 사는 중의 EOF, safe-only 재시작 뒤 `stopped_by`), `[driver.limits]`, 안전 관문 문서, 재생 드라이버 대화록과 `refusals.cases`, 손 fixture에 판 필드.
   - **P3-C4**(계약): 제어 통로의 `inspection.values`, `held.session`, `run.resources`, 수동 세션, `hbs_machine_store`의 비밀 저장소와 `hbs secret set/list/remove`, 벤치 설정의 `{ secret = … }`, `ux.md` 3절(세션 상태 다섯, 집계, 아티팩트 결과 여섯, 가림·비밀 없음), 요구 ID, 제어 대화록과 화면 문구 표.
   - **P3-N1**(G 차선: schema, catalog, script, plan, workspace 짝):
     - `decl.cases`의 사례마다 그 지적(종류·층·키), 받는 사례는 `ResourceDecls`의 손 값.
     - `refused.diag`·`plan-refused.diag`가 바이트로 같음(단계 거부 제외).
     - `session.hbt`의 무손실 왕복·표준 꼴과 결합 진단 없음(단계 거부만).
     - 속성 시험에 `update`·`$secret`.
     - 키워드 34와 25절 표의 `update` 줄.
     - 표 파일 셋.
     - `not-in-this-stage` 단계 거부.
     - `keywords` 시험의 `update` 빼기 삭제.
   - **P3-N2**(engine, sim, 별도 검토; 주입 시계):
     - 시작 전에 안전 계획 저장, 안전 순서에서 세션을 먼저 멈춤, 범위 끝 해제(새것부터)와 「엔진이 해제」.
     - 모든 종료 경로에서 세션 정지, 잃은 세션은 `unknown`.
     - `basis`가 없거나 잃거나 덮지 못한 집계는 판정 불가(표본 잃음).
     - 쌍둥이가 `session.timeline`의 호출마다 그 답과 사건을 냄.
     - 세션 줄의 단계 거부를 없앰.

REPORT P3-C1 3ba155ca8003509813bdd20dcf0f476f147608c6 gate=PASS
