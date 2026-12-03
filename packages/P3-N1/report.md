# P3-N1 보고
- rev: 24 | package: P3-N1 | status: done
- branch: pkg/P3-N1 | commit: 4903592c7520645316a8a09f1b3b19235b575203 | gate: PASS

## 변경 요약
- **hbs_script**
  - 추가: `Keyword::Update`(`start` 뒤, 34개), `NodeKind::Update(session::Update)`, `Reference::Secret { name }`.
  - `$secret` 혼자, 또는 뒤에 이름이 없거나 둘 이상이면 `line-invalid`다. 조건·`let`의 원천 자리에서는 꼴로 선다(계획이 `secret-flow`로 거부).
  - `update`는 항목 줄이고, 동작 줄처럼 인자 줄과 `within`을 받는다. 창 아래와 `slot` 아래는 `child-not-allowed`다.
  - 표준 꼴, 토큰, 개요, `AddArgument`, 삽입 규칙이 `update`를 안다.
  - 시험: `tests/session_forms`(`session_stage`를 바꿈), 속성 생성기에 `update`와 `$secret.`, 키워드 표면 34개.
- **hbs_catalog**
  - `DeviceType::resources: ResourceDecls`(멤버 하나)와 `DeviceType::session`. 새 키가 없는 파일은 `ResourceDecls::none()`.
  - 새 모듈 `session_decl.rs`가 세션, `aggregate`, `sensitive`, `secret`·`table` 인자(`columns`), `max_rate`, `artifacts`, 쌍둥이 세션과 집계 원시를 복호한다.
  - 파일 전체를 보는 규칙: 멈추는 동작(`session-stop-unfit`), 집계 필드의 타입, 쌍둥이 완전성의 멈추는 동작.
  - `CatalogKind::SessionStopUnfit`, `AggregateInvalid`를 더했다.
  - `decode_resources`는 이제 `Decoded<ResourceDecls>`를 돌려준다. `ResourceError`는 지웠다.
  - 그룹 줄의 `param NAME secret`은 `ValueType::Secret`이다(전에는 역할 인자로 읽혔다).
  - 세션은 멤버 명령으로 선다. `KEYWORD_ENTRIES`는 34줄이고 25절 표에 `update` 줄을 더했다.
  - 고정물: `TEXT_RIG_BUS`, `rig_bus_resources`, `rig_bus_v1`, `registry_rig_bus`(구조체 글자).
  - 시험: `tests/session_decl`(`session_stage`를 바꿈), `keywords`의 `update` 빼기를 지움, `kind` 표, 속성 시험에 rig.bus 트리와 선언의 불변식.
- **hbs_plan**
  - 새 갈래: `PlanNodeKind::StartSession`·`Update`, `ObservedSource::Handle`, `PlanValue::Secret`. 민감한 `let`의 표지는 `PlanSlot::sensitive`다.
  - 결합(새 모듈 `session_bind.rs`와 action/observe/value/sequence): 진단 열하나와 단계 거부 `not-in-this-stage`. 종류는 97개다.
  - `capture_items(..) -> u64`(`SessionPlanError`는 지움). `warn_record_lines`가 `capture-lines-exceeded`도 낸다.
  - `table_rows`와 `TableFileFault`로 표 파일의 꼴을 본다.
  - 계획 글, 투영(`ProjectedKind::Update`를 더함), 사전 점검(쌍둥이 세션·집계), 완성(세션, 핸들, `update` 인자, `state`·필드, `$secret.`).
  - 시험: `tests/session_plan`(`session_skeleton`을 바꿈), 결합 속성 시험의 종류 97개와 세션 줄, 완성 고정물.
- **hbs_engine**(이중 방어): `fit`가 세션의 꼴, 비밀, 집계·민감한 읽기가 든 계획을 `UnexpectedInput`(not in this stage)로 시작하지 않는다. `fit.rs` 단위 시험을 더했다.
- **hbs_record**: `lines.rs`가 조건 값의 `$secret.<이름>`을 이름으로만 쓴다(단위 시험).
- **hbs_wire**: `DeviceType` 글자에 `resources`를 채웠다.
- **hbs_workspace**: 작성 목록에 `update` 짝과 세션의 `start`·`update` 행을 더했다. 삽입 검사는 `not-in-this-stage`를 오류로 세지 않는다(SLOT-N1 전례).
- **문서**
  - `hbs_catalog.md`, `hbs_script.md`(33.8), `hbs_plan.md`, `hbs_schema.md`, `hbs_workspace.md`에 P3-N1 절을 더했다.
  - `functional-spec.md` 4.9(계약은 있고 구현은 아직).
  - 코드 지도 `pure.md`: 모듈·시험 행, 다섯 크레이트의 수와 총계(263개, 120,560줄).

## 수용 기준별 근거
- **`decl.cases` 사례마다의 지적**: `session_decl::every_case_gives_its_findings`. 47개 모두 종류·층·자리를 보고, 그 밖의 지적이 없는지도 본다.
- **받는 사례의 손 값**: `the_accepted_file_is_the_hand_type`가 `rig_bus_v1`, `rig_bus_resources`와 견준다.
- **`refused.diag` 바이트**: `session_forms::the_refused_places_give_the_hand_findings`.
- **`plan-refused.diag` 바이트**(단계 거부 제외): `session_plan::the_binding_findings_of_the_session_forms_are_the_hand_table`. 아래 어긋남 1의 한 줄이 더 있다.
- **`session.hbt`의 무손실 왕복과 표준 꼴**: `session_forms`의 두 시험.
- **`session.hbt`에 결합 진단 없음**: `session_plan::the_session_file_has_the_stage_refusal_only`. 단계 거부만 서야 하나, 어긋남 2·3의 세 지적이 함께 선다.
- **속성 시험**: script 생성기(`update`, `$secret.`), plan 결합 속성, catalog 속성(rig.bus 트리와 불변식).
- **키워드 34와 25절 표**: catalog `keywords`, script `surface`·`s2_surface`.
- **표 파일 셋**: `the_table_files_are_held_against_their_columns`.
- **단계 거부**: plan 시험과 engine 단위 시험.
- **기존 시험**: 핵심 gate 통과. 그 밖에 직접 돌려 통과: engine, sim, wire, bench, knowledge_mcp, cli(bins를 지은 뒤), workspace, view_* 다섯.

## 설계 결정과 이유
- **세션의 멤버 명령**: `CommandKind::Member { reading: false }`로 냈다. 새 갈래는 다른 크레이트의 와일드카드 갈래가 말없이 받기 때문이다. 검색이 세션의 이름·제목·도움말을 본다.
- **표 인자**: `value_type`은 `Path`이고 필수다. 열은 `Session::tables`에 둔다.
- **쌍둥이 집계 항목**: `Twin::readings`가 아니라 `ResourceDecls::twin_aggregates`에 둔다(값이 식이 아니다).
- **집계의 원칙 3**: `of`가 맞지 않으면 그 인자의 `filter`와 쌍둥이 원시의 `field`는 보지 않는다.
- **세션의 빈 `field` 표**: 읽기와 같이 `value-type`이다. 그래서 폴 주기는 필드가 있을 때만 선다.
- **단계 거부의 범위**: 민감한 읽기를 읽는 줄도 넣었다. 기록에 표지를 쓰는 길이 없어서 돌리면 값이 기록에 남는다.
- **표 파일의 결합 진단**: `table-file-missing`·`table-file-invalid`는 아직 내지 않는다. `PlanInput`의 멤버(P3-C2)가 없어 결합이 파일 바이트를 받을 길이 없다. 꼴 검사는 `table_rows`로 있고 시험한다. 그 줄은 세션의 `start`라 단계 거부가 덮는다.
- **잡기 어림**: `Plan`의 비공개 멤버 `captures`가 핸들 자리와 rate를 지니고, `warn_record_lines`가 한 상한으로 함께 본다.
- **`handle-is-role`**: 스트림의 `start`에도 선다.
- **`update`의 인자**: 세션의 `update` 인자만 받고 모두 선택이다.

## gate 출력
```
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 2644 file(s) from 38 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 655 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, links, vendor, layers, scans, dependencies, clippy, tests)
```
첫 실행은 `[clippy]`에서 FAIL이었다(`redundant_guards` 하나). 고친 커밋 4903592c7의 결과가 위 PASS다.

## 계약과 다른 점, 남은 것
- **손 기준과 계약 규칙의 어긋남 셋.** 시험은 규칙의 답을 적고 까닭을 문서와 시험 주석에 썼다.
  1. `plan-refused.hbt` 5번 줄 `start bus.log as log`는 36번 줄 `stop log`까지 34번 줄의 `wait 20 min`을 지난다. 그래서 계약 규칙대로 `5:20 capture-lines-exceeded`가 하나 더 선다. 손 표에는 `big`의 것만 있다.
  2. `session.hbt`의 그룹 `unlock_with`가 역할 인자 없이 `bus`를 부른다. 설계 6.8대로 `role-unknown`(7번 줄)과 그 `call`의 `call-has-errors`(53번 줄)가 선다.
  3. `session.hbt`의 `update hb` 아래 `within 1 s full`의 `always`는 닻이 Action이고 지연이 없다. 그래서 `window-from-send` 경고(23번 줄)가 선다.
- **엔진 이중 방어의 시험**: `hbs_engine/tests`가 범위 밖이라 통합 시험 대신 `fit.rs` 단위 시험만 두었다. 엔진 문서(`hbs_engine.md`)도 범위 밖이라 고치지 않았다.
- **키워드 폼**: `form/keyword.rs`에서 `update` 줄은 `NotACommand`다(`start`처럼).
- **화면**: 뷰는 `ProjectedKind::Update`를 와일드카드로 받는다. 단계 거부 때문에 그 계획은 돌지 않는다.
- **watch의 핸들 읽기**: setup에서 잡은 핸들을 test 머리의 `watch`가 읽는 경우, 머리가 먼저 묶이면 핸들이 아직 안 보일 수 있다. 시험하지 않았다.
- **설명서**(`docs/manual`): 꼴이 아직 돌지 않으므로 바꾸지 않았다.

## 의존성과 lock 변경
없음.

## 리드에게 요청
1. 계약 변경 꾸러미로 `fixtures/s15/session/syntax/`의 손 기준을 고쳐 주십시오. 그 뒤 `session_plan`의 두 시험에서 예외 줄을 지울 수 있습니다.
   - `plan-refused.hbt`: `stop log`를 `wait 20 min` 앞으로 옮기거나, `.diag`에 5번 줄의 경고를 더합니다.
   - `session.hbt`: 그룹에 역할 인자를 주고(`param port rig.bus`와 `call … port=bus`), `always`의 창에 지연을 주거나 `expect`로 바꿉니다.
2. `hbs_engine/tests`의 단계 거부 통합 시험(SLOT-N1의 `a_plan_with_a_slot_is_not_in_this_stage` 같은 것)과 `hbs_engine.md`의 기록을 P3-N2 또는 별도 꾸러미에 넣어 주십시오.
3. P3-C2가 `PlanInput`에 표 파일을 더할 때, 결합이 `table_rows`로 `table-file-missing`·`table-file-invalid`를 내도록 해 주십시오.

REPORT P3-N1 4903592c7520645316a8a09f1b3b19235b575203 gate=PASS
