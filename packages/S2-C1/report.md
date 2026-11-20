# S2-C1 보고
- rev: 14 | package: S2-C1 | status: done(행 a, 행 b, 행 c, 수정 회차. 수정 회차가 마지막이다)
- branch: pkg/S2-C1 | commit: bd973a6924663266aa74027405506924aaf41fb0(수정 회차, 꾸러미의 끝), 3aeab4b72e61d05381781024700dbe54d59bd77e(행 c, 검토한 커밋), cdbe7ef44b8953b872739dd4acbb2fcf9ac87471(행 a), 4e79ed2d516b2a988b41e73f1af9fbe1d03a6920(행 b) | gate: PASS(수정 회차, 꾸러미 전체의 트리), PASS(행 a), PASS(행 b), PASS(행 c)

## 변경 요약

### 수정

- 커밋: `bd973a6924663266aa74027405506924aaf41fb0`. 부모는 행 c의 커밋 `3aeab4b72e61d05381781024700dbe54d59bd77e`(검토한 커밋)이다. 보고한 커밋은 다시 쓰지 않았다. 수정 회차를 이 커밋 하나로 닫았다.
- 바뀐 파일 13개. 모두 범위 파일의 경로다(이 회차에 더한 `docs/interfaces/hbs_plan.md`, `hbs_catalog.md`, `hbs_bench.md` 포함). 1단계 시험은 고치지 않았다. 새 시험 함수만 더했다.

**결함마다 한 일**

- **F1 (고침).** `Connection::request_in`의 본문을 `Core::request(&self, writer, lane, method, params)`로 옮겼다(`crates/hbs_rpc/src/rpc.rs`). 동작은 그대로이고 거절 차례도 그대로다(`Closed`, 대기 한도, `IdExhausted`, `LineLimit`, 송신 칸). `request_in`은 그것을 부르기만 한다. 그래서 프로세스 없이 `Core`와 `Writer`로 시험할 수 있다. 같은 파일의 단위 시험 셋을 더했다.
  - `a_flow_request_meets_the_refusals_of_request_before_the_stage_stub`: 열린 연결의 `Flow` 요청은 `NotInThisStage`(operation `queue write`)이고 id, 대기 칸, 송신 칸을 쓰지 않는다(다음 `Normal` 요청이 `rpc:1`). `LineLimit`, `IdExhausted`, `Closed`가 `NotInThisStage`보다 먼저다.
  - `a_flow_request_counts_against_the_normal_pending_limit_not_the_urgent_slot`: 긴급 대기 칸이 차 있어도 `Flow`는 `NotInThisStage`다. `Normal` 31개 뒤의 `Flow`는 `NotInThisStage`이고 마지막 칸을 남긴다. 32개가 차면 `Flow`는 `PendingLimit`(detail 포함)이 먼저다. id는 빈 곳 없이 `rpc:1`(긴급)과 `rpc:2..=rpc:33`이다. 마지막의 등록부는 (다음 id 34, 대기 33, 보통 32, 긴급 1)이다.
  - `the_writer_refuses_a_flow_frame_as_closed_first_and_queues_none`: 열린 쓰개의 `push(.., Lane::Flow)`는 `NotInThisStage`이고 아무것도 넣지 않는다. 닫힌 쓰개는 `Closed`(detail `stdin closed`)다.
  - 잡는 변이(손으로 바꿔 돌려 실패를 확인하고 되돌렸다): `Flow`를 긴급 대기 칸으로 세기, `Flow` 거절을 `Closed` 검사 앞으로 옮기기, 거절 전에 `requests.next`를 올리기, 쓰개에서 `Flow` 갈래를 닫힘 검사 앞으로 옮기기. 넷 모두 위 시험이 실패한다. F4 (b)의 문서 문장도 이 시험이 보는 동작에 맞췄다.
- **F2 (고침, 결정 11절대로).** `ScopeSeg::parse`는 실제 본문으로 둔다. 얼린 기록 핵심의 줄 읽기(`crates/hbs_wire/src/line_read.rs`)는 새 함수 `record_segment`로 경로 마디를 읽는다. 받는 것은 `hbs_record.md` 4.1절의 넷(`file`, `test:<k>`, `setup`, `teardown`)뿐이고, `step:<k>`, `call:<line>`, `iter:<i>`는 1단계와 같은 `WrongType { field: "path" }`다.
  - 시험: `crates/hbs_wire/tests/lines/mod.rs`의 새 `a_record_path_takes_only_the_four_segments_of_the_frozen_record_core`. 기준 기록 `pass`의 `enter` 줄과 `action` 줄에서 1단계 마디 자리에, 그리고 1단계 마디 뒤에 새 마디(`step:1`, `call:7`, `iter:1`, `step:12`)를 넣으면 셋 모두 `WrongType { field: "path" }`다. 각 마디가 `ScopeSeg::parse`로는 읽히는지도 본다(거절이 기록 쪽의 것임). `test:1` 뒤의 `teardown`은 읽힌다. 변이 `Step(_)`을 받게 하기를 손으로 넣어 이 시험이 실패함을 확인했다.
  - `ScopeSeg::parse`를 부르는 다른 곳: `crates/` 안에서 이 한 자리뿐이다(grep). 얼린 쓰기 쪽은 아래 "주도 세션에 넘길 요청(수정)" 1.
  - 문서: `hbs_schema.md` 8.3절에 얼린 기록 경로의 문장, 14.1절에 이 시험과 결정 9절 행 a 1의 줄을 더했다.
- **F4 (고침).**
  - (a) `hbs_rpc.md`의 "받는 쪽 연결": 받는 쪽은 답을 보낸다. `Server::notify`는 29a가 표면을 더한 골격이고 언제나 보내기 전에 `NotInThisStage`다(S2-N2가 채운다).
  - (b) `hbs_rpc.md`의 "보내는 칸": `MAX_PENDING_REQUESTS`는 `Normal`과 `Flow` 요청을 함께 센다. 29a 절의 문장에 "긴급 대기 칸은 쓰지 않는다"와 "이 대기 한도 검사는 지금도 한다(한도가 찼으면 `PendingLimit`, 남았으면 그다음에 `NotInThisStage`)"를 더했다. 코드와 F1의 시험이 말하는 쪽이다. 29a 절의 "시험"에 F1의 시험 셋을 적었다.
  - (c) `fixtures/README.md`의 `fixtures/s2/errors/*.hbt` 행: 설계 6.9절의 진단을 내도록 쓴 말뭉치이고, 설계에 글이 없어 바이트로 대조하지 않으며, 6.9절의 실수를 담은 줄과 `hbs_script` 층의 기대 줄(`ERRORS_*_SCRIPT_DIAG`)을 시험하고, 위치는 파일의 것이다(OD-25 (a), `hbs_script.md` 27.4). 물러나는 기준 표의 첫 행에 `hbs_script::fixtures::DIAG_CASES`(대신하는 것 `S2_DIAG_CASES`)를 더했다(결정 9절 행 b 3).
  - (d) `hbs_text.md` 1절의 옛 행: "줄을 옮기며 id를 지키는 편집은 그때 뒤로 미뤘고, 2단계에 결정 OD-35가 계약 13의 넓힘으로 정했다(아래 `move_lines` 행, 4.8절)".
- **F5 (고침).**
  - (a) `crates/hbs_script/src/kind.rs`에 단위 시험 `every_kind_has_the_layer_and_severity_of_the_table_of_section_20`을 더했다. `hbs_script.md` 20절의 표를 손으로 옮긴 30행(이름, 층, 심각도)과 `as_str`, `layer`, `severity`, 그리고 `diagnostic`이 낸 진단(층, 심각도, 이름, 범위, 빈 데이터)을 견준다. 30종류가 서로 다름도 본다(`tests/kind`의 빠짐없는 match가 열거를 30으로 고정한다). 변이 `WindowNotAttached => Severity::Error`와 `HoldNotAllowed`를 `Layer::Syntax`로 옮기기를 넣어 실패함을 확인했다. `hbs_script.md` 27.3절에 이 시험을 적었다.
  - (b) `crates/hbs_schema/src/unit.rs`에 단위 시험 `a_pack_dimension_is_named_by_its_qualified_name_in_a_table_with_a_unit_of_it`를 더했다. `with_units`가 골격이라 팩 단위가 든 표를 짓는 공개 길이 없으므로, 모듈 안에서 비공개 목록에 팩 단위 셋(`demo.speed`의 `rpm`, `krpm`, `demo.flow`의 `lpm`)을 더한 표를 짓는다. 두 팩 차원이 한정 이름으로 읽히고 그 이름을 준다. 단위가 없는 팩 차원(`demo.torque`), 다른 철자(`speed`, `Demo.speed`, 끝 공백), 단위 기호는 `None`이다. 제품 낱말과 자료 차원의 답은 그대로다. 변이 둘(`dimension_named`의 이름 가드 빼기, `dimension_name`의 차원 가드 빼기)을 넣어 실패함을 확인했다. `hbs_schema.md` 14.1절에 적었다.
- **F6 (고침).** 행 a의 "고친 1단계 시험" 목록에 `hbs_rpc/tests/contract.rs`의 `device_surface_keeps_the_contract_signatures_and_send_order`(부록 C 3.1)와 `hbs_text/tests/surface/mod.rs`의 `the_edit_calls_have_their_listed_signatures`(계획 4절의 계약 13 넓힘, 행 a3)를 바뀐 줄과 함께 더했다. 행 a의 수용 기준 근거 1과 꾸러미 전체의 수용 기준 2도 맞췄다.
- **F8 (고침).** W-4 뒤의 동작을 적었다. 세 문서 모두 "해석기가 그 꼴을 경계 표시로 거절하든 타입으로 읽든 답이 같다"를 적는다.
  - `hbs_plan.md`: 4.2절의 옛 문장(108번 줄)을 `Broken`, `Uninterpreted`만으로 고치고, 새 항목 "뒤 계약의 꼴(W-4)"에 줄, 조건, 값의 규칙을 적었다(줄은 노드 범위, 조건은 다른 어떤 진단보다 먼저 줄의 노드 범위, 값은 그 값의 범위. 창 밖 `always`는 `for D`가 있어도 `always-needs-window`이고, 길이가 묶이지 않은 `within`은 창이 없다는 기존 규칙과 맞췄다). 4.6절(138번 줄)의 `wait until`과 D의 값, 6절 표의 `not-supported-yet` 행(194번 줄), 13절의 25(295번 줄: 점이 든 `uses` 줄이 이제 결합의 `not-supported-yet`도 받는다).
  - `hbs_catalog.md`: 4.4절 조건 표에 "`Ok`이고 1단계의 꼴이 아니다" 행과 1단계의 꼴의 정의를 더했다. 265번 줄 근처의 표와 272번 줄(`ScriptKind`가 아니라 자기 `CatalogKind::NotSupportedYet`의 철자와 견준다, C-7), 5.2절 표의 `not-supported-yet` 행(303번 줄), 15절의 11(499번 줄).
  - `hbs_bench.md`: 5절 조건 표에 같은 행과 정의를 더하고, 옛 178번 줄(왼쪽이 `Operand::Reading`이 아닌 `Ok`는 모두 `operand-not-allowed`)을 맨 이름만으로 고쳤다. 뒤 계약의 `Operand` 갈래는 이제 `not-supported-yet`이다. 179번 줄의 견줌은 자기 `BenchKind::NotSupportedYet`의 철자다(C-7). 6절 표(211번 줄), 14절의 14(350번 줄).
  - 문장은 코드(`hbs_plan`의 `build.rs`, `observe.rs`, `value.rs`, `hbs_catalog`의 `forms.rs`, `hbs_bench`의 `decode_model.rs`)를 읽고 썼다. 계획이 정하지 않은 동작은 더하지 않았다.

**계획과 달라진 곳과 이유(수정)**

1. F1을 시험하려고 `request_in`의 본문을 `Core::request`로 옮겼다. `Connection`은 자식 프로세스 없이 지을 수 없고(`platform::Owner`), 프로세스 시험은 29a의 몫이 S2-N2에 있다. 옮긴 본문은 한 글자도 바꾸지 않았고(쓰개를 인자로 받는 것만 다르다) 공개 표면은 그대로다.
2. F1의 시험 가운데 `NotInThisStage`를 단언하는 줄은 S2-N2가 `Flow` 칸을 채울 때 자기 범위(`crates/hbs_rpc/src/**`)에서 고친다. `hbs_rpc.md` 29a 절의 "시험"에 적었다.
3. F2의 시험은 `hbs_wire`(계약 19의 얼린 경계)에 두었다. 거절하는 곳이 그 크레이트이기 때문이다. `hbs_schema.md`에는 문장만 더했다.
4. F5 (b)는 공개 표면으로 팩 단위 표를 지을 수 없어서 모듈 안의 단위 시험으로 했다. S2-N1이 `with_units`를 채우면 공개 시험으로 옮길 수 있다.

**주도 세션에 넘길 요청(수정)**

1. 기록 줄의 쓰기(`crates/hbs_wire/src/line_write.rs`의 `step`)는 `ScopeSeg::as_text`를 그대로 쓴다. 그래서 `step:<k>`, `call:<line>`, `iter:<i>`가 든 경로의 사건은 쓰이지만, 그 줄을 얼린 읽기는 F2대로 거절한다. 1단계에는 그런 값이 없었고, 지금도 그런 경로를 짓는 생산자는 없다(`hbs_plan`은 넷만 짓는다). 결정 11절은 읽는 곳만 정했으므로 쓰기는 고치지 않았다. 계약 29c(S2-C2 행 d3, e2)가 쓰기와 읽기를 함께 넓히는지, 그 전에 쓰기가 `Unencodable`로 거절해야 하는지 정해 달라.
2. `hbs_plan.md` 13절의 20("`empty-window`는 `within` 아래에 타입 있는 `expect`나 `always`가 하나도 없을 때")은 지금 참이다. S2-N4a 뒤에는 `for D`가 있는 `expect`가 타입 있는 줄이 되지만 판정 줄로 세지 않으므로(`observe.rs`의 `window`), 그런 줄만 있는 창도 `empty-window`를 받는다. 그 문장은 그때 고칠 것이다. 행 h1이나 S2-N4a의 지시에 넣어 달라.
3. `hbs_plan.md` 9절 표의 "허용 오차 `+-`, 문자열과 그 밖의 값 꼴 | 계약 22"는 해석기의 문법(이 꾸러미가 병합하는 계약 22)으로 읽으면 참이다. 계획이 그 값을 묶는 계약은 계획과 결정에 적힌 곳이 없어서 고치지 않았다. 행 h1이 정할 것이다.

### 행 a

- 커밋: `cdbe7ef44b8953b872739dd4acbb2fcf9ac87471`. 행 a1, a2, a3을 한 커밋으로 닫았다(수용 기준 1이 허용한다). 부모는 base `a2540eca32e0cbc41e9a7d9f3d81eed83aa43df0`이다.
- 행을 닫으며 고친 것: 없다. 단위들이 써 둔 그대로 핵심 gate가 처음에 통과했다.
- 바뀐 경로 37개는 모두 단위에 준 경로 안이다(`git status --porcelain`으로 확인).

**a1 `hbs_schema` (계약 14 넓힘)**
- 새 파일: `crates/hbs_schema/src/tolerance.rs`(`Tolerance { center, tolerance }`, 스텁 `bounds`), `crates/hbs_schema/src/rating.rs`(`Rating { kind, min, max }`, `AddressRange { first, last }`, 양 끝 포함).
- `unit.rs`:
  - `Dimension`에 `Temperature`, `Data`, `DataRate`, `Pack(TypeName)`을 더했고 `Copy`를 뺐다.
  - 새로 둔 것: `UnitDecl`, `UnitProblem`, 스텁 `UnitTable::with_units`. `dimension_named`, `dimension_name`은 실제 본문이다.
  - `QuantityError`에 `TemperatureScales { left, right }`와 `NotInThisStage`를 더했다.
- `value.rs`: `ValueType`에 `Bytes`, `Address`, `Path`, `Image`, `Role(TypeName)`, `Unit`, `Value`에 `Bytes`, `Address(u64)`, `Path`, `Role(Name)`.
- `diagnostic.rs`: `Severity::Hint`(철자 `hint`), `DiagnosticData::Profile { profile, limit }`.
- `step.rs`: `ScopeSeg`에 `Step`, `Call`, `Iter`(`step:<k>`, `call:<line>`, `iter:<i>`). `as_text`와 `parse`는 실제 본문이다.
- fixture: `type_name`, `celsius`.
- 시험: `tests/`의 step, diagnostic, unit, surface, fixture 모듈을 넓혔다.
- 문서: `docs/interfaces/hbs_schema.md` 2.1(골격 표와 W-3 모양 바뀜 표), 4.5~4.7, 6.1, 14.1을 새로 썼고 1, 2, 4.1, 4.4, 6, 7, 8.3, 9.2, 11~14절을 고쳤다. `fixtures/README.md`에 "2단계" 절을 더했다(계획 1.2의 경로 표, W-5 예외, 물러나는 1단계 기준 표).
- 적응(동작 보존):
  - `Dimension`이 `Copy`를 잃은 자리(`step0.md` 6절 목록 그대로): `hbs_bench/src/decode_profile.rs`, `hbs_catalog/src/members.rs`, `hbs_plan/src/value.rs`는 `.clone()`이다. `hbs_sim/src/condition.rs`와 `setup.rs`에서는 내부 타입 `Kind`, `Left`도 `Copy`를 잃었고 clone과 빌림으로 바꿨다. `hbs_sim/tests/premises/mod.rs:338`에 clone을 넣었다.
  - `QuantityError` match: `hbs_plan/src/action.rs`, `hbs_simhost/src/text.rs`에 와일드카드 한 갈래를 더했다.
  - `Severity::Hint`: `hbs_simhost/src/text.rs`의 `findings`가 `Error | Unresolved`만 고른다(`step0.md` 6절의 유일한 동작 수정). 같은 파일에 `#[cfg(test)]` 시험을 하나 더했다. `hbs_plan/src/plan.rs`는 주석 한 줄만 고쳤다. `hbs_cli`는 고칠 곳이 없었다(`step0.md` 7절 9).

**a2 `hbs_rpc` (계약 29a)**
- `Lane::Flow`를 `Urgent`와 `Normal` 사이에 넣었다(`#[non_exhaustive]`). 공개 상수 `FLOW_SEND_SLOTS = 8`을 두었다.
- `ErrorKind::NotInThisStage`를 두었다. 이것을 돌려주는 골격은 세 자리다: `Connection::notify_in`, `Server::notify`, `Writer::push`의 `Flow` 갈래.
- `request_in(Lane::Flow, ..)`는 보통의 대기 한도(32)를 함께 센다. 이것은 실제 동작이다.
- `Core::read`에 받는 차례 보장을 주석으로 적었다.
- 시험: `tests/contract.rs`의 표면 시험이 두 시그니처, `Urgent < Flow < Normal`, `FLOW_SEND_SLOTS == 8`을 본다.
- 문서: `docs/interfaces/hbs_rpc.md`에 새 절 "묶음 B의 추가 (계약 29a)"를 썼다. "받는 쪽 분류"에 받는 차례 보장을 더했다. 계약 20의 문장 가운데 29a로 참이 아니게 된 것을 그 자리에서 고쳤다.

**a3 `hbs_text` (계약 13 넓힘, OD-35)**
- `TextBuffer::move_lines(&mut self, lines: Range<usize>, by: isize) -> Result<EditOutcome, EditError>`는 스텁이고 `EditError::NotInThisStage`를 돌려준다.
- `EditError`에 `InvalidLines { lines, by }`와 `NotInThisStage`를 더했다.
- 시험:
  - `tests/surface`는 시그니처와 `InvalidLines`의 필드를 컴파일 때 본다. S2-N3 뒤에도 남는다.
  - 새 `tests/skeleton`은 모든 호출이 `NotInThisStage`이고 버퍼를 바꾸지 않음을 본다. S2-N3이 지운다.
- 문서: `docs/interfaces/hbs_text.md`에 새 4.8 "줄 옮기기"를 썼다. 보장 1~11과 S2-N3이 시험으로 옮길 사례 표 19행이다. 1, 2, 4.4, 5, 6, 7, 9절도 고쳤다.

**고친 1단계 시험(수용 기준 2)과 그 계획 항목**
- `hbs_schema/tests/surface/mod.rs:74`의 `copied::<Dimension>()`을 뺐다. 계획 3.1의 `Dimension` 행과 OD-41, `step0.md` 6절이다.
- `hbs_schema/tests/unit/mod.rs:66, 131, 538-542, 551-552`(clone 다섯 개)와 `hbs_sim/tests/premises/mod.rs:338`(clone)도 같은 근거다. 기대값은 바뀌지 않았다.
- `hbs_schema/tests/step/mod.rs`의 `only_the_one_spelling_of_a_scope_segment_is_read`에서 `"step:1"` 줄을 뺐다. 이 줄은 `"step:1"`을 "a segment of a later contract"라며 `None`으로 고정하고 있었다.
  - 근거는 계획 3.1의 `ScopeSeg` 행이다("`as_text`/`parse` real").
  - 이 항목은 W-4 목록에도 `step0.md`에도 없다. W-1의 "1단계 시험이 고정한 입력의 답은 그대로"와 부딪힌다. 아래 요청 1이다. 주도 세션이 W-4의 넘김으로 받아들였다(S2-C 결정 9절 행 a 1). 얼린 기록 경로는 수정 회차가 1단계의 답으로 되돌렸다(위 "수정"의 F2).
- (수정 회차 F6에서 더함) `hbs_rpc/tests/contract.rs`의 `device_surface_keeps_the_contract_signatures_and_send_order`: 머리 주석을 계약 20과 29a로 고쳤다. 시그니처 줄 둘(`Connection::notify_in`, `Server::notify`)을 더했다. 단언 `Lane::Urgent < Lane::Normal`을 `Lane::Urgent < Lane::Flow && Lane::Flow < Lane::Normal`로 바꿔 썼다(옛 관계는 이것에서 따라 나온다). `assert_eq!(FLOW_SEND_SLOTS, 8)`을 더했다. 다른 줄과 기대는 그대로다. 계획 항목: 부록 C 3.1의 "Tests of the contract unit"(이 시험 이름을 그대로 적는다)과 "Policy"(`Urgent < Flow < Normal`).
- (수정 회차 F6에서 더함) `hbs_text/tests/surface/mod.rs`의 `the_edit_calls_have_their_listed_signatures`: 새 함수 `TextBuffer::move_lines`의 시그니처 줄 하나와 그 `use std::ops::Range`를 더하고 문서 주석의 "four calls"를 "five calls"로 고쳤다. 1단계의 네 줄은 그대로다. 계획 항목: 4절 "Contract 13, widened"(OD-35)와 7.1절 행 표의 a3(`hbs_text` (src, tests)). 같은 모듈의 `a_refused_line_move_carries_its_arguments`는 새 시험 함수다.

**단위 보고와 행 닫기에서 나온, 계획과 달라진 곳과 이유**
1. `ScopeSeg::parse`를 지금 실제 본문으로 만들었다(위). 대안은 새 세 꼴을 S2-N1까지 `None`으로 두는 것이다. 그러면 되돌릴 곳은 `step.rs`의 `parse` 분기와 시험 한 줄이다.
2. 계획 3.1의 `Dimension::Pack(Name)`을 `Pack(TypeName)`으로 했다. 한정 이름 `<팩 id>.<낱말>`에는 점이 있는데 `Name`은 점을 받지 않는다.
3. `with_units`의 시그니처를 바꿨다.
   - 부록 B는 `with_units(owner, units) -> Result<UnitTable, UnitTableError>`다. 지금은 `with_units(&self, declared: &[(&TypeName, &[UnitDecl])]) -> (UnitTable, Vec<UnitProblem>)`이다.
   - 이유: 계획 3.1의 "모든 팩을 한 번의 호출로, 두 번 선언된 것은 둘 다 거부, 이기는 쪽 없음" 때문이다.
   - 갈래: 부록의 넷(`SymbolTaken`, `DimensionUnknown`, `FactorNotPositive`, `NotInThisStage`)에 팩 귀속을 붙였다. `SymbolInvalid`, `DimensionTaken`, `BaseMissing`을 더했다.
   - 보는 차례는 `hbs_schema.md` 4.6절이다.
4. `dimension_name`은 `&Dimension`을 받는다(`Copy`가 없어서다).
   - `dimension_named`, `dimension_name`은 부록 B에서 스텁으로 표시되었다. `Option`에는 스텁 통로가 없으므로 실제 본문으로 만들었다.
   - `Data`와 `DataRate`에는 낱말이 없다(설계 6.8절에 없다).
5. `UnitTable::product()`는 1단계의 스물여섯 단위 그대로다. 1단계 시험이 그 표를 고정한다(W-1).
   - 서른다섯 단위의 표는 문서 4.1절에 있고 S2-N1이 채운다.
   - 자료의 기준 단위는 `bit`다(`byte` 8, `kB` 8000, `MB` 8000000).
6. `QuantityError::TemperatureScales`는 OD-42 (a)의 타입 있는 오류이고 이름은 단위 a1이 붙였다.
   - 하류의 빠짐없는 match 둘은 와일드카드로 받았다. 그래서 S2-N1이 스텁 갈래를 하류 수정 없이 없앤다.
   - `hbs_plan/src/action.rs`는 그 갈래를 `PlanKind::ValueType`로 적는다. 1단계 입력에서는 나오지 않는다.
7. `ValueType::Unit`(OD-45)의 값 모양은 계획에 없다. 그래서 `Value`에 갈래를 더하지 않았다(`Value`는 `#[non_exhaustive]`).
8. `DiagnosticData`의 `#[expect(clippy::large_enum_variant)]`를 뺐다. `Profile`이 `Limit`만큼 커서 그 기대가 채워지지 않는다는 경고가 났다. 문서 14절에 적었다.
9. 상수 이름은 `FLOW_SEND_SLOTS`다. 계획은 "공개 상수"라고만 했다. 기존 `URGENT_SEND_SLOTS`에 맞췄다.
10. `request_in(Lane::Flow, ..)`의 거절 차례:
    - 골격은 `Writer::push` 한 자리다. 그래서 보내기 전의 거절(`Closed`, `PendingLimit`, `IdExhausted`, `LineLimit`)이 먼저 나고, 그다음에 `NotInThisStage`가 난다.
    - 거절 때 id와 대기 칸은 그대로다.
    - W-2(b)를 글자 그대로 읽으면 `Flow`는 언제나 스텁이어야 한다.
11. `hbs_rpc.md`에 적은 두 귀결은 계획에 명시되어 있지 않다.
    - (a) `Flow` 칸이 차서 하는 거절은 `QueueFull`이다.
    - (b) 칸의 송신 규칙은 요청과 알림에 같다. 그래서 `notify_in(Lane::Urgent, ..)`는 긴급 송신 칸을 쓴다.
12. `hbs_rpc::ErrorKind`는 `#[non_exhaustive]`가 아닌데 갈래를 더했다. 하류에서 빠짐없이 match하는 곳은 없다(`hbs_cli/src/why.rs`에 `_` 갈래가 있다).
13. 받는 차례 보장은 지금 구현이 이미 그렇다. 그래서 문서와 주석만 더했고, 프로세스 시험은 계획대로 S2-N2의 몫이다.
14. `move_lines`(단위 a3의 결정, 문서 `hbs_text.md` 4.8):
    - `lines`는 `lines()`의 0부터 센 자리다. `by`는 부호 있는 일반 거리다. 타입은 `usize`/`isize`다. G 계획의 `LineMove`는 `u32`/`i32`다.
    - 줄 내용만 옮기고 줄 끝과 BOM은 제자리다.
    - 결과의 i번째 줄은 옛 줄 π(i)의 id를 지킨다.
    - 한 경우에 빈 줄 하나와 그 id가 사라진다(4.8 #7).
    - 내용이 같은 두 줄이 자리를 바꿔도 바뀜으로 센다.
    - 아무것도 옮기지 않는 호출과 범위 거절의 규칙이 있다. `InvalidLines`와 `Exhausted`가 함께 맞으면 어느 쪽이 나는지는 정하지 않았다.
15. `EditError`는 `#[non_exhaustive]`가 아니다(W-3 모양 바뀜).
    - base에서 `hbs_text` 밖에 이것을 빠짐없이 match하는 곳은 없다(grep). `hbs_workspace`는 `EditFailure::Text`로 감싼다.
    - `#[non_exhaustive]`는 더하지 않았다.
16. 단위 셋 모두 `fmt --all` 대신 자기 크레이트에 `-p`로 fmt를 돌렸다. 같은 작업 트리의 다른 단위 파일을 건드리지 않으려고 했다. gate의 format 단계는 전체에서 통과했다.

**행 닫기에서 더 돌린 것**
- gate의 선택은 "바뀐 파일의 주인" 여덟 크레이트뿐이었다(범위 파일에 `crate` 줄이 없다). 그래서 하류 N 크레이트를 같은 작업 트리에서 손으로 더 돌렸다. 결과는 아래 "gate 출력"에 있다.
- G 차선 `hbs_workspace`(`hbs_text`를 읽는다)는 N worktree에서 빌드하지 않는다. W-1대로 주도 세션의 전체 gate 몫이다.

**주도 세션에 넘길 요청**
1. `ScopeSeg::parse`를 정해 달라. 지금처럼 실제 본문으로 두고 1단계 시험 한 줄을 고친 채로 갈지, S2-N1까지 새 세 꼴을 `None`으로 둘지다.
2. 다음을 확인해 달라:
   - `Pack(TypeName)`
   - `with_units`의 모양, `UnitProblem`, 보는 차례(4.6절)
   - 자료의 기준 단위 `bit`
   - `Data`와 `DataRate`에 낱말이 없음
   - `TemperatureScales`의 이름과 규칙(팩이 temperature에 더한 단위도 포함)
   - `Tolerance::bounds`의 계산 규칙(4.7절)
3. 허용 오차가 음수일 때 `bounds`가 무엇을 답하는지를 S2-N1 전에 정해 달라. 문서에 열린 물음으로 적혀 있다.
4. `ValueType::Unit`의 값 모양을 정해 달라(행 b나 d2).
5. S2-N1의 지시에 넣어 달라:
   - 넓힌 제품 표
   - 1단계 표 시험 둘을 그 표의 시험으로 바꾸기: `the_product_table_is_the_stage_1_table_in_its_order`, 그리고 `lookup_knows_only_the_listed_spellings`의 온도와 자료 줄
   - 온도 규칙, `with_units`, `bounds`
   - `QuantityError::NotInThisStage`와 `UnitProblem::NotInThisStage` 없애기
6. 29a: 위 9~11을 받아들일지 정해 달라(상수 이름, `request_in(Flow)`가 스텁보다 먼저 하는 거절, `QueueFull`, 긴급 알림이 긴급 칸을 쓰는 귀결). 그리고 29f(`hbs_cli`)의 지시에 `FLOW_SEND_SLOTS`라는 이름을 넘겨 달라.
7. `docs/architecture/interfaces.md`는 범위 밖이라 고치지 않았다. 계획 L-2의 몫이 남아 있다.
   - 4.10절: 받는 쪽이 보내는 알림, `Flow` 칸, 받는 차례 보장
   - 3.3절 행 29의 크레이트 목록에 `hbs_rpc`. 지금은 `hbs_wire`만 적는다.
8. `move_lines`: 위 14의 결정을 확인해 달라. 특히 줄 하나가 사라지는 경우, 같은 내용의 맞바꿈을 바뀜으로 세는 것, `usize`/`isize`다. S2-CGb 행 a2가 `u32`/`i32`에서 바꾼다.
9. `EditError`를 S2-N3이나 계약 27이 다시 넓히기 전에 `#[non_exhaustive]`로 할지(C-5) 정해 달라.
10. G 차선 문서(S2-CG 계획 4.3 #6, 5.2 #10)는 바이트 규칙과 id가 사라지는 경우에 대해 `hbs_text.md` 4.8을 가리키면 된다.
11. `hbs_text.md` 1절 행 22는 S1-C 때 쓴 "계약 28이 넓힌다"를 그대로 둔다. 새 행 25는 OD-35가 이것을 계약 13의 넓힘으로 정했다고 적는다. 그대로 둘지 고칠지 정해 달라.
12. 범위 파일에 `crate` 줄이 없어서 핵심 gate가 하류 크레이트(`hbs_cli`, `hbs_engine`, `hbs_wire`, `hbs_record`, `hbs_script`, `hbs_files`, `hbs_run_store`, `hbs_testkit`)의 시험을 돌리지 않는다. 행 b, c를 위해 범위 파일에 `crate` 줄을 넣을지 정해 달라(수용 기준 1의 "범위의 하류 크레이트 시험도 함께 돈다"). 행 a는 위처럼 손으로 돌렸다.
13. `hbs_cli` lib 시험은 `target\debug\hbs-peer.exe`가 빌드되어 있어야 돈다. `hbs_testkit`과 같은 호출로 돌리면 된다.

### 행 b

- 커밋: `4e79ed2d516b2a988b41e73f1af9fbe1d03a6920`. 부모는 행 a의 커밋 `cdbe7ef44b8953b872739dd4acbb2fcf9ac87471`이다. 행 b를 이 커밋 하나로 닫았다.
- 바뀐 파일 129개. 행 b에 준 경로(`crates/hbs_script/`, `fixtures/s2/` 가운데 행 b의 몫, `docs/interfaces/hbs_script.md`) 밖은 W-3 적응 여덟 파일뿐이다. 그 가운데 `crates/hbs_record/tests/support/mod.rs`는 행 표가 행 b에 적지 않은 크레이트다(아래 "계획과 달라진 곳" 1).

**한 일 (계약 22, 계획 4절과 부록 A 3)**

- 표면(`crates/hbs_script/src/`):
  - `node.rs`: `NodeKind`의 새 갈래 21개, `Judge`, `Call`, `Start`, `Param`, `ParamType`, `OnFail`, `WatchMode`, `Radix`, `Reference`, `ValueExpr`의 새 갈래 여섯, `MAX_DEPTH = 16`(값과 이유는 주석과 문서 17.10절), `Keyword::as_str`(실제 본문).
  - `condition.rs`: `Operand::Reading`의 `args`, `Operand::Call`, `Operand::Reference`, `ConditionTest::{Occurs, Contains, Matches}`, `CompareOp::as_str`(실제 본문).
  - `kind.rs`: `ScriptKind`의 새 종류 14개(부록 A 3.3의 열둘과 `PlanKind`에서 옮겨 온 `always-needs-window`, `empty-window`). 종류마다의 층과 심각도(`window-not-attached`만 경고).
  - 새 `edit.rs`: `Block`, `block_of`, `EditOp`, `ChildPlace`, `EditPlan`, `EditRefusal`, `edit`, `FixRefusal`, `quick_fix`, `FormatRefusal`, `format`. 본문은 모두 단계 골격(`NotInThisStage`)이다.
  - 새 `view.rs`: `Token`, `TokenClass`, `tokens`(골격을 값으로 보인다: 노드 줄마다 `NotInThisStage` 토큰 하나), `OutlineItem`, `OutlineKind`, `outline`(실제 본문).
  - `parse.rs`: W-1. 1단계의 답은 그대로이고 바뀐 모양만 맞췄다(`Judge { hold: None }`, `TypeName`, `vendor: None`, 빈 `args`, 부모 표의 새 갈래는 "받지 않음").
- 말뭉치(`fixtures/s2/`, 모두 손으로 썼고 해석기는 쓰지 않았다):
  - `example/tests/{s1_boot,s2_flash,s3_cycle,boot}.hbt`, `example/commands/power.hbt`: 설계 6.11절과 14장의 코드 블록을 바이트로 옮기고 끝 줄바꿈을 붙였다.
  - `digests/tests.txt`: `hbs-digests 1`과 다섯 줄. 값은 `Get-FileHash -Algorithm SHA256`으로 계산했고 Python `hashlib.sha256`의 값과 같았다.
  - `script/diag/`: 사례 33개(계약 22의 종류마다 하나, 1단계 사례 13개의 글, `forms_all`, `keywords_as_names`). `.diag`의 줄:칸과 바이트는 손으로 정한 (줄, 종류, 덮는 글)에서 독립된 스크립트로 셌다.
  - `script/fix/` 여섯 쌍, `script/fmt/` 다섯 사례(쌍 넷과 `refused`), `script/lossless/full_bom_crlf.hbt`(S3, BOM, 모든 줄 CRLF, 1006바이트), `args_and_in_lines.hbt`(설계 6.8절의 두 예, 줄바꿈 섞음, 549바이트).
  - `errors/boot.hbt`, `errors/cycle.hbt`: 설계 6.9절의 오류 말뭉치. 이 크레이트 층의 기대 줄은 fixture 상수 `ERRORS_BOOT_SCRIPT_DIAG`(세 줄)와 `ERRORS_CYCLE_SCRIPT_DIAG`(없음)다. `errors/*.diag`는 행 h2의 경로다.
- fixture(`crates/hbs_script/src/fixtures/`): `builder.rs`에 새 꼴마다의 메서드, 값(`integer`, `text`, `raw`, `bytes`, `reference`, `dut`, `toleranced`), 시험(`occurs`, `contains`, `matches`), 원천(`reading`, `bare`, `call_source`, `reference_source`), `condition_of`. 새 `stage2.rs`: 다섯 파일의 `TEXT_*`, `document_*`, `script_*`(전체 문법의 손 나무), `digest_*`, `S2_DIAG_CASES`, `s2_diag_case`, `FIX_CASES`, `FMT_CASES`, 바이트 사례와 오류 말뭉치.
- 시험(`crates/hbs_script/tests/`, 부록 A 3.6): `s2_files`, `s2_diag`, `s2_scripts`, `s2_surface`(아래 수용 기준 근거).
- 문서 `docs/interfaces/hbs_script.md`: 1~15절을 계약 15·22의 문서로 고쳤다(2절 표면, 11절, 부록 A 3.2 13번의 S1-4 읽기 넷을 3.2, 4.2, 4.4, 4.5절의 문장으로). 16~30절을 새로 썼다: 표면과 본문의 종류, 부분집합 표지의 끝, 어휘, 줄의 꼴, 자리와 구획 순서와 의미 표의 글 부분, 진단 표, 조건 문법, 소속, 구조 편집, 빠른 수정, 표준 표기, 토큰 부류와 개요, fixture, 가정하면 안 되는 것, 구현 꾸러미가 닫는 것, 계획보다 더 정한 읽기 25.

**W-3 적응(동작 보존)**

- 바뀐 모양: `NodeKind::Expect`/`Always`의 `Judge`, `Uses::type_name`의 `TypeName`, `Action::vendor`, `Operand::Reading::args`, `ScriptKind`의 새 갈래.
- src 셋: `hbs_plan/src/build.rs`, `hbs_plan/src/observe.rs`, `hbs_sim/src/setup.rs`. 패턴은 `hold: None`과 빈 `args`만 받는다. 그 밖(1단계 해석기는 내지 않는다)은 이미 있는 마지막 갈래로 떨어진다: `hbs_plan`은 그 줄의 `not-supported-yet`, `hbs_sim`은 `SimError::Unsettled`. 1단계 입력의 답은 그대로다.
- `hbs_catalog`, `hbs_bench`의 src와 `hbs_engine`, `hbs_cli`, `hbs_wire`, `hbs_files`는 고칠 곳이 없었다(`..` 패턴, `TypeName`에도 있는 `as_str`).

**고친 1단계 시험(수용 기준 2)과 그 계획 항목** — 모두 계획 4절 계약 22의 "Shape changes (W-3) the row adapts"와 부록 A 3.1의 W-2 목록이다. 기대값은 하나도 바뀌지 않았다.

- `hbs_script/tests/kind/mod.rs`: `NAMES`에 새 종류 14행, 빠짐없는 `match`에 그 갈래, 상수 `STAGE_ONE_KINDS = 16`. 부록 A 3.1: "the enum is not `#[non_exhaustive]`: W-2, adapt `hbs_script\tests\kind`".
- `hbs_script/tests/diag/mod.rs`의 `every_kind_has_the_case_named_after_it`: 1단계 말뭉치를 `NAMES[..STAGE_ONE_KINDS]`(계약 15의 종류)로만 본다. 같은 근거다(그대로 두면 새 종류의 1단계 사례를 찾다가 멈춘다). 계약 22의 종류는 새 `s2_diag`가 본다.
- `hbs_script/tests/{condition,conditions_read,lossless,properties,scripts,support}`: `Judge`(돕는 함수 `unheld`), `args: Vec::new()`, `vendor: None`, `type_name`의 글 비교, 패턴의 `..`, `args`가 빈 경우만 받는 가드.
- `hbs_plan/tests/nodes/mod.rs`, `hbs_sim/tests/premises/mod.rs`, `hbs_bench/tests/models/mod.rs`: 패턴의 `..`, `&condition.condition`. `hbs_sim/tests/properties/mod.rs`: 리터럴 둘에 `args: Vec::new()`.
- `hbs_record/tests/support/mod.rs`: `operand(&condition.condition)` 두 곳.

**계획과 달라진 곳과 이유**

1. `hbs_record/tests/support/mod.rs`를 고쳤다. 행 표의 W-3 자리는 `hbs_catalog`, `hbs_bench`, `hbs_sim`, `hbs_plan`뿐인데, 이 시험이 `NodeKind::Expect(condition)`의 값을 조건으로 써서 컴파일되지 않았다. 범위 파일에 있는 경로이고 두 줄의 기계적 적응이다.
2. 계획의 스케치에서 바꾼 시그니처(문서 30절 1~4):
   - `ValueExpr::Integer`는 `0x`, `0b`의 수뿐이다(`Radix { Hex, Binary }`). `_`가 든 십진수는 `Number`나 `Quantity`다: `12_000mV`는 양이어야 하고, 철자로 같은 값의 갈래가 둘이 되면 철자에서 뜻을 읽는 것이다.
   - `Toleranced`의 중심도 `Spanned`다(토큰마다 범위).
   - `Operand::Reference(Spanned<Reference>)`(범위), `Start::primary`(설계 6.4절의 `args = [ value ] { … }`), `NodeKind::ArgumentLine(Vec<Argument>)`(설계 6.4절은 인자 줄 하나에 인자 여럿을 받는다).
   - `TokenClass`에 `Name`, `Type`, `Word`를 더했다(핸들, 변수, 태그, 타입낱말, 값 낱말의 자리. `ux.md` 9절의 여섯 종류와의 대응은 문서 26.1절).
3. `tokens`와 `outline`은 계획에서 둘 다 골격(S)인데 오류 통로가 없다. `outline`은 나무를 걷는 전함수라 실제 본문으로 했다. `tokens`는 골격을 값으로 보인다(`TokenClass::NotInThisStage`. S2-N4a가 없앤다). 그래서 `NotInThisStage`는 세 거절 열거와 `TokenClass`에 있다(부록 A 3.6은 세 거절만 적었다). 빈 목록은 "없음"을 "0"으로 보이는 것이라 쓰지 않았다.
4. `step-in-step`과 `id-duplicate`는 이 크레이트의 구조 종류로 했다(부록 A 3.3). 부록 A 1.2, 1.3절은 같은 이름을 결합 규칙으로도 적었다. 그룹 호출을 통한 `step` 안의 `step`은 계약 25가 같은 이름으로 낸다.
5. 오류 말뭉치의 `.diag`는 행 h2의 경로(S2-C3)라서, 이 크레이트 층의 줄은 fixture 상수로 두었다.
6. 오류 말뭉치의 위치는 파일의 것이다(OD-25 (a)). 6.9절의 위치를 따르면 `orphan-indent`(16:7)와 `window-not-attached`(15:5)가 한 파일에서 함께 설 수 없다.
7. 그 밖의 읽기(`=`와 `,`를 떼는 자리, 단위 낱말의 조건, 접두어 수의 부호와 꼬리, 탈출과 바이트의 꼴, 참조, 빠른 수정의 넓이, 표준 표기의 주석 줄 들여쓰기, 한 바이트에서 시작하는 두 진단 등)는 문서 30절의 표다.
8. W-4 (3)이 행 b에 맡긴 이름: `hbs_sim/tests/hand_built/mod.rs:206`과 `hbs_sim/tests/properties/mod.rs:486`의 `ValueExpr::Unsupported`는 `ValueExpr::Text(..)`로 짓는다. `hbs_sim`의 조건 값은 `Quantity`나 `Word`만 받으므로(`src/condition.rs`의 `quantity`, `Test::check`) 기대(빌드 오류)가 그대로다.

**주도 세션에 넘길 요청(행 b)**

1. `hbs_script.md` 30절의 읽기 25를 확인해 달라. 특히 시그니처(위 2), `tokens`의 값 골격과 `outline`의 실제 본문(위 3), `MAX_DEPTH = 16`, `TokenClass` 목록과 26.1절의 색 대응(G 차선의 `token_kind`, S2-CGc 행 c2가 쓴다).
2. G 차선에 넘겨 달라: `ArgumentLine(Vec<Argument>)`, `Operand::Reference(Spanned<Reference>)`, `Start::primary`, `TokenClass`의 열여섯 갈래(그 가운데 `NotInThisStage`는 S2-N4a가 없앤다), `outline`이 지금 실제 본문이라는 것, `quick_fix`가 고치는 종류 여섯(24절, 메뉴 제목 표 `QUICK_FIX_TITLES`의 행).
3. `fixtures/README.md`(행 a1이 썼고 행 j3이 고친다)의 2단계 표에서 `fixtures/s2/errors/*.hbt` 행의 "글이 설계와 바이트로 대조된다"는 참이 아니다. 오류 말뭉치는 6.9절의 진단을 내도록 쓴 파일이고 6.9절에 글이 없다. "설계 6.9절의 진단을 낸다. 위치는 이 파일의 것이다(OD-25 (a))"가 맞다. 같은 절의 물러나는 기준 표에 `hbs_script::fixtures::DIAG_CASES`를 더하면 좋다.
4. 설계 6.9절의 목록의 위치를 `fixtures/s2/errors/boot.hbt`, `cycle.hbt`에 맞춰 달라(L-1, OD-25). 자리는 `hbs_script.md` 27.4절의 표다.
5. 행 d1(계약 23)과 설계 14장: `cycle.hbt`의 `dut-value-missing`이 나려면 `ecu_a.dut.toml`에 `var.alive_id`가 있고 `ecu_b.dut.toml`에는 없어야 한다. 설계 14장의 `ecu_a`의 `[var]`에는 `boot_banner`뿐이고, `ecu_b`는 `[var]`를 적지 않아 통째로 물려받는다. 그래서 `ecu_a`에 `alive_id`를 더하고 `ecu_b`에 `alive_id` 없는 자기 `[var]`(예: `boot_banner`만)를 두는 설계 개정이 필요하다.
6. 행 h2(계약 25): `boot.diag`가 `ERRORS_BOOT_SCRIPT_DIAG`의 세 줄을 그대로 담는다. `path-needs-raw`(21번 줄)는 계약 24의 `debugger@1`이 `load`의 `image`를 이미지 타입으로 선언한다고 본 것이다. `unresolved`는 6번 줄 `uses acme.chamber box`의 타입이다.
7. 행 c(W-4): 위 "계획과 달라진 곳" 8의 이름을 쓴다. 행 b는 `hbs_plan`(`build`, `observe`)과 `hbs_sim`(`setup`)에서 `hold`와 읽기 인자를 이미 있는 갈래로 거절하게 했다. `hbs_bench/src/decode_model.rs:142`의 `Operand::Reading { .. }`는 인자 있는 읽기를 그대로 받으므로 행 c의 넘김 몫이다.
8. `fixtures/s2/digests/tests.txt`의 값이 파일의 실제 해시라는 시험은 `hbs_files`에 둬야 한다(1단계의 `hbs_files/tests/input_files`처럼). `hbs_files`는 행 b의 경로가 아니라서 두지 않았다. 행 c나 S2-N8에 넣어 달라.
9. 계약 25(행 h1): `PlanKind`의 `always-needs-window`, `empty-window`를 이 크레이트로 옮긴 것(OD-18)을 그 문서가 정리한다. `step-in-step`과 `hold-not-allowed` 같은 이름이 두 크레이트에서 같은 철자로 나올 수 있다.
10. 설계 11장의 "임의 깊이"를 "`MAX_DEPTH`까지"로, 설계 6.9절에 새 종류 이름을 맞춰 달라(L-1).
11. `hbs_script/tests/s2_surface`의 `the_stage_stub_stands_only_where_the_document_says`와 `the_edit_functions_answer_the_stage_stub`, `tokens_answers_one_stub_token_per_node_line`은 골격을 고정하는 시험이다. S2-N4a, S2-N4b가 골격을 없앨 때 자기 범위(`tests/**`)에서 바꾼다. 그 지시에 적어 달라.
12. S2-N4a의 지시: `crate` 항목에 `hbs_catalog`, `hbs_bench`, `hbs_plan`, `hbs_sim`, `hbs_cli`, `hbs_record`(시험이 `NodeKind`를 읽는다)를 넣어 달라.
13. 범위 파일에 `crate` 줄이 없어 핵심 gate가 `hbs_engine`, `hbs_cli`, `hbs_wire`, `hbs_files`, `hbs_run_store`, `hbs_testkit`을 돌리지 않는다(행 a의 요청 12). 행 b도 손으로 돌렸다(아래 "gate 출력").
14. 계획 부록 A 3.5는 진단 사례마다 "그 종류가 걸린 줄과 걸리지 않은 이웃 줄"을 요구한다. `s2_diag`의 `every_case_has_a_node_line_without_a_finding`이 사례마다 그런 노드 줄이 있음을 본다. 줄마다의 "이웃"이 그 종류의 꼴인지까지는 손으로 썼고 시험하지 않는다.

### 행 c

- 커밋: `3aeab4b72e61d05381781024700dbe54d59bd77e`. 부모는 행 b의 커밋 `4e79ed2d516b2a988b41e73f1af9fbe1d03a6920`이다. 행 c를 이 커밋 하나로 닫았다.
- 바뀐 파일 46개(고침 37, 새 파일 9). 모두 행 c에 준 경로다: `step0.md` 6절 c (1)의 크레이트(`hbs_bench`, `hbs_catalog`, `hbs_sim`, `hbs_plan`, `hbs_record`, `hbs_files`, `hbs_engine`, `hbs_wire`, `hbs_run_store`, `hbs_cli`)의 src와 tests, W-4 자리, 보호 경로 `crates/hbs_files/Cargo.toml`과 `Cargo.lock`, `docs/interfaces/hbs_cli.md`. `hbs_simhost`는 고칠 곳이 없었다.

**(1) 빌더 (W-3, `step0.md` 6절 c (1))**

- 규칙: 빌더는 1단계 모양에서 `Option`이 아닌 멤버를 선언 순서대로 인자로 받고, `Option` 멤버는 `None`이다. 뒤 계약이 더하는 멤버는 그 계약이 빌더 안에서 "선언 없음"으로 채운다. 멤버를 `Option`으로 바꿀 때도 빌더 본문만 고친다. 호출자는 `Option` 멤버를 struct update로 준다(`FaultEvent { detail, ..fault_event(kind) }`). 빌더는 검사도 계산도 하지 않는다.
- `hbs_bench::fixtures`(새 `src/fixtures/builders.rs`): `sim_model`, `initial_state`, `rule`, `dut_profile`, `rail`, `role`, `limit_binding`.
- `hbs_catalog::fixtures`(새 `src/fixtures/builders.rs`): `device_type`, `safe_state`, `verb`, `param`, `reading`, `reading_field`, `twin`, `twin_var`, `twin_verb`, `twin_reading`.
- `hbs_record::fixtures`(새 `src/fixtures/builders.rs`): `header`, `tool`, `dut_ref`, `input_ref`, `role_ref`, `refused`, `refused_diagnostic`, `fault_event`, `safe_plan_line`, `safe_plan_event`, `enter`, `leave`, `unbound_note`, `action_event`, `read_value`, `read_event`, `wait_event`, `verdict_event`, `safe_channel_line`, `safe_event`, `end_state_event`, `event`, `line_result`, `test_result`, `end_state_result`, `run_result`.
- 빌더의 시험: 크레이트마다 새 `tests/builders`. 빌더마다 손으로 쓴 리터럴과 같다. 같은 타입의 인자는 값이 서로 달라서, 인자를 다른 멤버에 넣는 빌더가 실패한다.
- 빌더로 옮긴 하류 리터럴(값과 기대는 그대로):
  - `hbs_sim/tests`: `activations`, `hand_built`(`TwinVar` 포함), `properties`, `refusals`, `settling`(로컬 `rule`을 지우고 같은 시그니처의 빌더를 쓴다).
  - `hbs_engine/tests`: `guard`(`Verb`, `UnboundNote` 넷), `fitting`(`Param`), `compare`(`Reading`, `ReadingField`), `lines`(줄 빌더 모두와 `folded`의 `Header`, `Tool`, `DutRef`, `Event`), `lost`(`FaultEvent` 둘).
  - `hbs_plan/tests/cases`: 로컬 `param`, `verb`의 본문.
  - `hbs_cli/tests`: `results`, `scenarios/real`(`Tool`), `scenarios/peer`(`FaultEvent` 넷).
  - `hbs_run_store/tests`: `append`(`FaultEvent`, `Event` 셋), `read`(`Event`).
  - `hbs_wire/tests/generated`: `header`, `body`, 한계 메모, 시험의 `Event`. 생성기에서 값을 뽑는 차례를 리터럴의 멤버 차례 그대로 지켰다. 빌더의 인자 차례나 struct update의 계산 차례가 다른 곳은 값을 먼저 지역 변수로 뽑았다. 그래서 같은 씨앗이 전과 같은 줄을 만든다.
- 옮기지 않은 리터럴과 이유:
  - 제품 src(`hbs_bench/src/decode_model.rs`, `decode_profile.rs`, `profile.rs`, `hbs_catalog/src/decode.rs`, `members.rs`, `twin.rs`, `registry.rs`, `hbs_engine/src/run.rs`, `judge.rs`, `guard.rs`, `hbs_wire/src/line_read.rs`, `hbs_cli/src/run.rs`, `session.rs:73`, `hbs_run_store/src/store.rs`): 제품 코드는 fixture 모듈을 이름으로 부를 수 없다(gate의 fixture 경로 규칙).
  - src 안의 `#[cfg(test)]` 모듈(`hbs_cli/src/link.rs`의 `Reading`·`ReadingField`·`DeviceType`, `output.rs`의 `TestResult`·`RunResult`·`EndStateResult`, `session.rs:612`의 `FaultEvent`): 같은 규칙이 `#[cfg(test)]` 모듈에도 걸린다.
  - 정의한 크레이트 자신의 리터럴(`hbs_bench`, `hbs_catalog`, `hbs_record`의 `src/fixtures/`와 `tests/`): 그 크레이트를 가진 행(d1, d2, d3, e1)이 고친다. 계획 W-3이 이 행에 준 것은 하류 리터럴이다.
  - 이미 struct update인 자리(`hbs_engine/tests/fitting:266`의 `Rail`, `compare:51`과 `fitting:99`의 `DeviceType`, `steps:92`의 `..` 패턴): 새 멤버에 깨지지 않는다.
  - `Registry`: 필드가 비공개다(`step0.md`).

**(2) 경계 넘김 (W-4, `step0.md` 5절)**

- `hbs_plan`(`src/build.rs`, `observe.rs`, `value.rs`):
  - `NodeKind::Unsupported`를 건너뛰던 갈래 넷(`bind_file`, `line`, `window_of`, `window`)에서 그 이름을 뺐다. 그런 줄은 이미 있는 마지막 갈래로 가서 그 줄의 노드 범위에 층 `binding`의 `not-supported-yet`을 받는다. 해석기가 그 꼴을 타이핑한 줄(S2-N4a 뒤)도 같은 갈래에서 같은 진단을 받는다.
  - `ROLE.VENDOR.VERB`(`Action::vendor`가 있음)은 `line`의 마지막 갈래로 간다(노드 범위의 `not-supported-yet`). 1단계 해석기는 그 줄을 `Unsupported(VendorAction)`으로 두므로 범위가 같다.
  - 값: `value::is_bound_form`(수, 양, 낱말)이 아닌 값은 `bind`, `quantity`, `duration`에서 그 값의 범위에 `not-supported-yet`이다. `NoValue::Later`("스크립트가 이미 알렸다")는 쓰는 곳이 없어져 지웠고 `NoValue`는 발견 하나를 담는 구조체가 되었다.
  - 조건: `observe::is_bound_form`(왼쪽이 인자 없는 `역할.읽기[.필드]`나 맨 이름, 시험이 비교나 범위, 값이 위의 셋)이 아닌 조건은 다른 어떤 발견보다 먼저 그 줄에 `not-supported-yet`이다. 그래서 `expect main.voltage == 12 V +- 1 V`는 S2-N4a 앞에도 뒤에도 그 줄의 `not-supported-yet` 하나다(`eq-needs-tolerance`가 먼저 나지 않는다).
- `hbs_bench`(`src/decode_model.rs`의 `condition`): 해석된 조건이 `is_model_form`이 아니면 `not-supported-yet`이다(피연산자 검사보다 먼저). 1단계 해석기가 계약 22의 꼴을 `Err`로 거절하는 동안은 그 진단의 종류가 이 크레이트의 `BenchKind::NotSupportedYet`의 철자와 같은지로 본다(C-7: 경계 표시의 철자는 모든 크레이트에 하나). `ScriptKind`를 부르지 않는다.
- `hbs_catalog`(`src/forms.rs`의 `condition`): 같은 방식이다(`is_type_form`, `CatalogKind::NotSupportedYet`의 철자).
- `hbs_sim`: src는 고칠 곳이 없다. 조건의 값은 `Test::check`가 양과 낱말만 받고 나머지는 이미 거절한다.
- 확인: `hbs_script` 밖의 `crates/`에서 `NodeKind::Unsupported`, `UnsupportedKind`, `ValueExpr::Unsupported`, `ScriptKind::NotSupportedYet`을 부르는 곳이 없다(grep, 시험 코드 포함). S2-N4a가 넷을 지워도 하류가 컴파일된다.
- 넘김의 시험(손으로 지은 입력, 해석기를 거치지 않는다):
  - `hbs_plan/tests/handover`(새 모듈): `ScriptBuilder`로 계약 22의 꼴을 해석기가 타이핑하듯 지은 스크립트. 계획이 걷는 자리마다 새 노드 종류(`import`, `group`, `id`, `tags`, `duts`, `needs`, `on fail`, `watch` 둘, `step`, `call`, `start`, `stop`, `attach`, `repeat`, `for each`, `let`, `wait until`, `never` 둘, 인자 줄), 벤더 동작, `for D`가 있는 `expect`, 동작 인자의 값 꼴 일곱(`0x`, `"…"`, `'…'`, `hex"…"`, `$이름`, `$dut.…`, `+-`), 기간의 `$` 둘, 조건 꼴 아홉(읽기 인자, `call`, `$` 원천, 원천만, `contains`, `matches`, `+-`, 범위의 `$`, 문자열). 진단 목록 전체가 기대한 `not-supported-yet` 41개와 같고, 묶이는 줄은 부분집합의 둘뿐이다. 둘째 시험은 기대 범위의 글이 그 줄에 한 번만 있음을 본다.
  - `hbs_bench`(`decode_model::tests`), `hbs_catalog`(`forms::tests`): 손으로 지은 `Condition`으로 1단계 꼴은 받고 계약 22의 꼴(왼쪽 셋, 시험 셋, 값 일곱을 비교와 범위에)은 받지 않음을 본다. 결정 함수가 비공개라 src의 단위 시험이다. gate가 src의 `#[cfg(test)]`에서 fixture 모듈을 금하므로 값을 리터럴로 지었다.

**(3) `hbs_files` (`step0.md` 6절 c (3), 7절 7)**

- `crates/hbs_files/Cargo.toml`(보호 경로): 일반 의존 `hbs_catalog`, `hbs_bench`(계획 6절), `[features] fixtures`, 개발 의존 `proptest`(계획 6절). `fixtures`는 일반 의존인 작업공간 크레이트 넷(`hbs_text`, `hbs_schema`, `hbs_catalog`, `hbs_bench`)의 `fixtures`를 넘긴다. 다른 크레이트와 같은 관례이고, 행 d1이 이 크레이트의 fixture를 더할 때 매니페스트를 고치지 않아도 된다.
- 새 `src/fixtures/mod.rs`: `product_place()`. 이 크레이트의 매니페스트에서 두 단계 위(저장소)의 `fixtures/s2/packs`를 컴파일 때의 `CARGO_MANIFEST_DIR`로 짓는다(`hbs_cli/tests/support`의 방식). 있는지 보지 않는다. `lib.rs`에 `#[cfg(feature = "fixtures")] pub mod fixtures;`.
- 시험: 새 `tests/product_place`(절대 경로이고 `fixtures/s2/packs`로 끝나며, 그 위 폴더에 `digests/tests.txt`가, 그 저장소에 이 크레이트의 매니페스트가 있다. 부를 때마다 같다). `tests/fixture_files`에 새 시험 `the_stage_2_test_files_have_the_digests_of_the_stage_2_tests_txt`(행 b의 요청 8: `fixtures/s2/digests/tests.txt`의 다섯 값이 파일 바이트의 다이제스트이고 `hbs_script`의 `digest_*()`와 같다).

**(4) `docs/interfaces/hbs_cli.md`의 `fmt` 절 (`step0.md` 1절)**

- 새 19절 `hbs fmt`(계약 50의 `fmt` 절): 꼴, 동작(ER-7 저장, `--check`, `HasErrors`의 진단 줄), 종료 코드, 보장, 호출자가 가정하면 안 되는 것, S2-N5가 닫을 것(부록 A 5절의 수용 줄), 계획이 정하지 않은 일곱(19.7절, 제안만 적었다).
- 머리의 목록에 계약 50의 줄, 1절 근거 표에 19절의 행을 더했다. 15절 표는 `fmt`(계약 50, S2-N5), `check`·`plan`·테스트 여럿·`--test`·`--tag`(계약 50, 행 i3), 나머지(3단계)로 나눴다.
- 코드는 그대로다. `fmt`는 3.3절의 답 `NotSupportedYet { option: "fmt" }`(8.1절의 줄, 종료 2)를 준다. 골격 코드를 두지 않았다(계획 계약 48 "Skeleton": 박아 둔 답을 골격으로 바꾸지 않는다).

**고친 1단계 시험(수용 기준 2)과 그 계획 항목**

- W-4 (1) `hbs_plan/tests/cases/mod.rs`:
  - `later_forms_have_the_script_findings_only`: `not-supported-yet` 셋(3번 줄 `main.acme.ramp rate=1`, 4번 줄 `repeat 3`, 6번 줄의 값 `12V +- 1V`).
  - `value_types`: 7번 줄의 값 `"quoted"`에 `not-supported-yet` 하나.
  - 스크립트의 진단, 부분의 줄(`[2, 7]`, `[2, 3, 8]`), 실행 여부(`false`)는 그대로다. `only_the_cases_of_later_forms_have_script_findings`도 그대로 통과한다.
- W-4 (2) `hbs_plan/tests/kind/mod.rs:69`, `hbs_bench/tests/kind/mod.rs:73`: `ScriptKind::NotSupportedYet.as_str()` 대신 글 `"not-supported-yet"`과 견준다.
- W-4 (3) `hbs_sim/tests/hand_built/mod.rs:206`, `hbs_sim/tests/properties/mod.rs:486`: `ValueExpr::Unsupported` 대신 `ValueExpr::Text("on")`(행 b가 정한 이름). 기대(빌드 오류)는 그대로다.
- W-3의 빌더 전환: 위 (1)의 하류 시험 파일들. 코드만 바뀌었고 값과 기대는 하나도 바뀌지 않았다.
- 그 밖의 1단계 시험은 고치지 않았다. 새로 더한 것은 새 모듈(`hbs_plan/tests/handover`, `tests/builders` 셋, `hbs_files/tests/product_place`), 새 시험 함수 하나(`hbs_files/tests/fixture_files`), src 단위 시험(`hbs_bench`, `hbs_catalog`), 그 모듈을 부르는 시험 뿌리 파일의 `mod` 줄과 머리 주석이다.

**계획과 달라진 곳과 이유(행 c)**

1. 빌더의 인자: `Option`이 아닌 멤버를 모두 받는다(목록 멤버 포함). 부록 B D-C2의 예 `role(name, type_name)`은 `needs`(목록)를 뺐다. 목록을 인자로 둔 이유: (a) 멤버가 목록뿐인 `SimModel`, `Twin`은 목록을 빌더 밖에서 모두 주면 clippy `needless_update`(경고 = 거부)에 걸린다. (b) 호출자의 계산 차례가 리터럴의 멤버 차례와 같게 남는다(`hbs_wire` 생성 시험). 뒤 계약의 멤버가 목록이어도 빌더가 빈 목록으로 채우므로 W-3의 목적은 같다.
2. `hbs_record::fixtures::header`는 인자가 열넷이다. `#[expect(clippy::too_many_arguments, reason = …)]`를 이유와 함께 달았다. 인자를 묶는 별도 타입을 두면 그 타입이 또 넓힐 대상이 된다.
3. `step0.md` 6절 c (1)의 구조체 모두(`Registry` 빼고)에 빌더를 두었다. 부록이 넓힌다고 적지 않은 것(`Tool`, `DutRef`, `SafeChannelLine`, `LineResult` 같은 것)도 들었다: 행의 목록이 `step0.md`이기 때문이다. 시험이 부르지 않는 빌더는 없다(모두 `tests/builders`가 부르고 대부분은 하류 시험도 부른다).
4. 하류 src(제품과 `#[cfg(test)]`)와 정의한 크레이트 자신의 리터럴은 옮기지 않았다(위 (1)의 이유). 그래서 행 d~f가 멤버를 더하면 그 자리는 여전히 깨진다. 자리 목록은 위에 있다.
5. `hbs_bench`, `hbs_catalog`의 과도기 갈래는 해석기 진단의 종류를 자기 `NotSupportedYet`의 철자와 견준다. `ScriptKind`를 부르지 않는다. S2-N4a 뒤에는 그 갈래에 닿는 입력이 없고, S2-N6, S2-N7이 `NotSupportedYet`을 없앨 때 함께 사라진다.
6. `hbs_plan`: 조건의 계약 22 꼴은 그 줄의 다른 발견보다 먼저 거절한다(위 (2)). 계획은 차례를 말하지 않았다. 1단계 해석기가 그 줄을 `Unsupported`로 두어 줄의 진단 하나만 나는 지금의 답과 S2-N4a 뒤의 답이 같게 하려는 것이다.
7. `hbs_files`: 지시는 `[features] fixtures`만 적었지만 계획 6절의 행(일반 의존 둘, `proptest`)을 함께 넣었다. S2-C2(행 d1)에는 보호 경로가 없어서 `hbs_files`가 `hbs_catalog`, `hbs_bench`를 쓰려면 이 행이 넣어야 한다. 두 의존은 행 d1까지 src가 쓰지 않는다(쓰지 않는 의존을 막는 검사는 없다). `Cargo.lock`은 `update` 없이 `cargo metadata`가 맞춘 한 줄이다(아래 "의존성과 lock 변경").
8. 행 b의 요청 8(`fixtures/s2/digests/tests.txt`의 다이제스트 시험)을 `hbs_files` 시험에 넣었다. 수용 기준 1의 "데이터 파일마다 자기 시험"을 닫으려는 것이고 `hbs_files`는 이 행의 경로다.
9. `hbs_cli.md` 19절은 계획과 부록이 정한 것만 계약으로 적었다. 인자 규칙, `.hbt`가 아닌 파일의 갈래, 파일 여럿의 종료 코드, 저장 실패, `--check`의 출력, 같은 파일 둘, 경고와 단계 라벨은 정하지 않고 제안만 19.7절에 적었다.

**주도 세션에 넘길 요청(행 c)**

1. 위 "계획과 달라진 곳" 1~4(빌더의 규칙과 범위, 옮기지 않은 자리)를 확인해 달라. 행 d1, d2, d3, e1의 지시에 적어 달라: 자기 크레이트의 리터럴(src/fixtures와 tests)과 하류 src·`#[cfg(test)]`의 리터럴은 그 행이 W-3으로 고치고, 새 멤버는 빌더에 "선언 없음"으로 넣는다. `WaitEvent::late`와 `Enter::title`을 `Option`으로 바꾸는 행 d3도 빌더의 인자는 그대로 두고 본문만 바꾸면 하류 시험이 깨지지 않는다.
2. S2-N4a의 지시에 넣어 달라. 넘김을 했어도 S2-N4a에서 1단계 기대가 바뀌는 자리가 둘 있다(이 행에서는 통과한다):
   - `hbs_bench/tests/model_findings`의 `when_strings_are_read_by_the_condition_grammar_with_findings_on_the_string`의 행 `main.output == on for 1 s`(`not-supported-yet`). S2-N4a 뒤의 `parse_condition`은 조건 뒤에 남은 `for`를 `line-invalid`로 거절한다(`hbs_script.md` 21절). 값으로 거절할 꼴이 없어서 `hbs_bench`는 `condition-invalid`를 준다. 이 행을 W-4처럼 바꿀지 정해 달라.
   - `hbs_plan/tests/cases`의 `only_the_cases_of_later_forms_have_script_findings`는 `later_forms_have_the_script_findings_only`와 `value_types`에 스크립트 진단이 있다고 단언한다. S2-N4a 뒤에는 벤더 동작, `repeat`, `+-`, 문자열이 모두 유효해 스크립트 진단이 없다. `step0.md` 5절의 "stays true"는 행 c까지만 참이다. 사례 이름도 그때 맞지 않게 된다. 두 크레이트는 S2-N4a의 범위가 아니다(crate 항목일 뿐). 누가 고칠지 정해 달라.
3. 설명 문서가 W-4의 동작을 아직 적지 않는다. 이 행의 범위 밖이라 고치지 않았다: `hbs_plan.md` 108번 줄("스크립트가 `Unsupported`…로 둔 줄은 … 진단을 새로 받지 않는다"), 138번 줄, 6절 표의 `not-supported-yet` 행(194번 줄), 18절 25(295번 줄). `hbs_catalog.md` 265, 272, 303, 499번 줄(`ScriptKind::NotSupportedYet`과 견준다는 글). `hbs_bench.md` 179, 211, 350번 줄. 행 d1(`hbs_bench.md`), d2(`hbs_catalog.md`), h1(`hbs_plan.md`)의 지시에 넣어 달라. 코드 주석은 W-4를 적는다.
4. `docs/architecture/dependencies.md`의 `proptest` 행에 `hbs_files`를 사용자로 더해 달라(계획 6절, 주도 세션의 몫).
5. `hbs_cli.md` 19.7절의 일곱을 S2-N5 전에 정해 달라.
6. 행 a의 요청 12, 행 b의 요청 13과 같다: 범위 파일에 `crate` 줄이 없다. 이번 핵심 gate는 바뀐 파일의 주인으로 하류 크레이트를 모두 골랐고(`hbs_testkit`만 빠짐), `hbs_testkit`은 손으로 돌려 통과했다(아래 "gate 출력").

## 수용 기준별 근거

### 행 a
1. 골격이 컴파일된다(핵심 gate의 clippy 두 단계, 하류 clippy). 스텁은 다섯 자리뿐이고 모두 계약 절이 적은 자리다:
   - `Tolerance::bounds`
   - `UnitTable::with_units`
   - `Connection::notify_in`
   - `Server::notify`와 `Writer::push`의 `Flow` 갈래
   - `TextBuffer::move_lines`
   
   실제 본문마다 시험이 있다:
   - `ScopeSeg::as_text`/`parse`: `tests/step`의 왕복과 철자
   - `dimension_named`/`dimension_name`: `tests/unit`
   - `Severity::Hint`의 철자: `tests/diagnostic`
   - fixture `type_name`, `celsius`: `tests/fixture`
   - `request_in(Lane::Flow)`의 대기 한도와 거절 차례: 수정 회차가 더한 `src/rpc.rs`의 단위 시험 셋(위 "수정"의 F1). 행 a는 여기에 `tests/contract.rs`의 표면 시험을 댔으나 그것은 시그니처만 보았다(검토 F1)
   - `findings`의 거르개: `hbs_simhost` `text.rs`의 시험
   
   이 행에는 데이터 파일이 없다. 핵심 gate는 PASS다.
2. 고친 1단계 시험은 위 "고친 1단계 시험"의 목록뿐이다.
3. 행 b의 몫이다.
4. 설명 문서 `hbs_schema.md`, `hbs_rpc.md`, `hbs_text.md`와 `fixtures/README.md`의 2단계 절이 넓힌 표면, 보장, 호출자가 가정하면 안 되는 것, 이 단계에 없는 것을 적는다.
5. gate의 paths 단계: "37 changed path(s) authorized". 행 표의 a1~a3 경로 밖은 바뀌지 않았다.

### 행 b

1. 골격이 컴파일된다(핵심 gate의 clippy 두 단계, 하류 clippy). 스텁은 `block_of`, `edit`, `quick_fix`, `format`(세 거절 열거의 `NotInThisStage`)과 `tokens`(값의 `TokenClass::NotInThisStage`)뿐이고 문서 16.2절이 적은 자리다. `tests/s2_surface`의 `the_stage_stub_stands_only_where_the_document_says`가 그 자리를 소스로 본다. 실제 본문마다 시험이 있다:
   - `Keyword::as_str`, `CompareOp::as_str`: 손 목록(`s2_surface`)
   - `outline`: S1, S3, 14장의 시험과 사용자 명령, 1단계 `pass`, 제목 없는 `step`(`s2_surface`)
   - fixture: 다섯 `script_*`(`s2_scripts`: 노드 줄을 모두 덮음, 범위, 값), 새 빌더 메서드와 `condition_of`를 한 줄씩(`s2_scripts`)
   데이터 파일마다 자기 시험이 있다: 다섯 파일과 다이제스트 파일, 바이트 사례 둘, 오류 말뭉치 둘, 고침 쌍 여섯, 정리 사례 다섯(`s2_files`), 진단 사례 33(`s2_diag`). 핵심 gate는 PASS다.
2. 고친 1단계 시험은 변경 요약 "행 b"의 "고친 1단계 시험" 목록뿐이고 기대값은 바뀌지 않았다. 1단계의 모든 시험이 통과한다(gate의 tests 단계와 손으로 돌린 하류).
3. 말뭉치는 손으로 썼다. S1~S3과 14장의 두 파일은 설계의 장을 `include_str!`로 싣고 "펜스 줄, 파일, 펜스"가 정확히 한 번 나옴을 본다(`s2_files::every_file_is_a_code_block_of_its_design_chapter_byte_for_byte`). `args_and_in_lines`는 설계 6.8절의 두 블록과 대조한다. 6.9절의 오류 말뭉치는 그 목록의 종류를 담은 줄을 시험한다(`the_error_corpus_holds_the_mistakes_of_design_6_9`). 이 크레이트 층의 기대 줄은 손 표와 위치로 본다.
4. `hbs_script.md`가 넓힌 표면(2절, 16.1절), 보장(17~26절, 20절의 진단 수), 호출자가 가정하면 안 되는 것(28절), 이 단계에 없는 것(16.2절, 29절)을 적는다.
5. gate의 paths 단계: "164 changed path(s) authorized". 행 표가 행 b에 준 경로 밖은 W-3 적응 여덟 파일이다(그 가운데 `hbs_record` 한 파일은 변경 요약 "행 b"의 1).

### 행 c

1. 골격이 컴파일된다(핵심 gate의 clippy 두 단계). 이 행은 `NotInThisStage`를 더하지 않았다(gate의 표식 수 45는 행 b와 같다). 실제 본문마다 시험이 있다:
   - 빌더 43개: `hbs_bench`, `hbs_catalog`, `hbs_record`의 `tests/builders`
   - `product_place`: `hbs_files/tests/product_place`
   - 넘김의 판단(`hbs_plan`의 `is_bound_form` 둘과 바뀐 갈래, `hbs_bench::is_model_form`, `hbs_catalog::is_type_form`): `hbs_plan/tests/handover`, `hbs_plan/tests/cases`의 W-4 (1) 사례, `decode_model::tests`, `forms::tests`. 1단계 입력의 기대가 남는 것은 `hbs_bench/tests/model_findings`(`contains`, `+-`, `for`)와 `hbs_catalog/tests/diagnostics`(`output == 0x30`)가 그대로 통과해서 보인다.
   
   이 행에는 새 데이터 파일이 없다. 행 b의 `fixtures/s2/digests/tests.txt`에 `hbs_files`의 다이제스트 시험을 더했다. 핵심 gate는 PASS다.
2. 고친 1단계 시험은 변경 요약 "행 c"의 "고친 1단계 시험" 목록뿐이다(W-4 (1)~(3)과 W-3의 빌더 전환. 빌더 전환은 값과 기대를 바꾸지 않았다). 1단계의 모든 시험이 통과한다(gate의 tests 단계: test result 줄 47개, 통과 1360, 실패 0, 무시 0. 그리고 손으로 돌린 `hbs_testkit`).
3. 행 b의 몫이다.
4. `hbs_cli.md` 19절이 `fmt`의 표면(명령의 꼴), 보장(19.4절), 호출자가 가정하면 안 되는 것(19.5절), 이 단계에 없는 것(머리 문단, 15절, 19.6절)을 적는다. 정하지 않은 것은 19.7절이다.
5. gate의 paths 단계: "206 changed path(s) authorized"(base부터 세 행 모두). 행 c의 46개는 모두 행 표가 행 c에 준 경로다(변경 요약 "행 c" 첫 항목).

### 꾸러미 전체 (행 a~c, 커밋 `3aeab4b72e61d05381781024700dbe54d59bd77e`의 트리)

1. 행마다 골격이 컴파일되고, fixture는 값을 돌려주고, 실제 본문마다 시험이 있고, 데이터 파일마다 자기 시험이 있다(행 a, b, c의 1번). `NotInThisStage`는 계약 절이 적은 자리에만 있다: 행 a의 다섯 자리(`Tolerance::bounds`, `UnitTable::with_units`, `Connection::notify_in`, `Server::notify`·`Writer::push`의 `Flow`, `TextBuffer::move_lines`)와 행 b의 자리(`block_of`, `edit`, `quick_fix`, `format`, `tokens`의 `TokenClass`). 마지막 트리에서 핵심 gate가 PASS다(아래 "gate 출력"의 행 c). 하류 크레이트의 시험도 함께 돌았다: gate의 선택이 바뀐 크레이트 열다섯(`hbs_bench`, `hbs_catalog`, `hbs_cli`, `hbs_engine`, `hbs_files`, `hbs_plan`, `hbs_record`, `hbs_rpc`, `hbs_run_store`, `hbs_schema`, `hbs_script`, `hbs_sim`, `hbs_simhost`, `hbs_text`, `hbs_wire`)이고 `hbs_testkit`은 손으로 돌렸다. G 차선 `hbs_workspace`는 N worktree에서 빌드하지 않는다(W-1: 주도 세션의 전체 gate).
2. 고친 1단계 시험은 행마다 "고친 1단계 시험"의 목록이고 계획 항목을 댔다. 계획의 W-4 목록 밖의 1단계 시험 변경은 이렇다: 행 a의 `hbs_schema/tests/step`의 `"step:1"` 줄(행 a 요청 1. 결정 9절 행 a 1이 W-4의 넘김으로 받아들였다), 행 a의 `hbs_rpc/tests/contract.rs`와 `hbs_text/tests/surface`의 시험 함수 하나씩(부록 C 3.1과 계획의 계약 13 넓힘. 수정 회차 F6이 목록에 더했다), 행 a와 b의 모양 적응(W-3, 기대 그대로), 행 c의 빌더 전환(W-3, 기대 그대로). 수정 회차는 1단계 시험을 고치지 않았다.
3. 행 b: 말뭉치는 손으로 썼다. S1~S3과 14장의 두 파일은 설계의 글과 바이트로 대조한다(행 b의 3번). 6.9절의 오류 말뭉치는 설계에 파일의 글이 없어 바이트로 대조할 수 없고, 그것이 내는 진단으로 본다(`hbs_script.md` 27.4절. 결정 11절이 수용 기준 3을 그렇게 읽었다).
4. 설명 문서: `hbs_schema.md`, `hbs_rpc.md`, `hbs_text.md`(행 a), `hbs_script.md`(행 b), `hbs_cli.md`의 `fmt` 절(행 c), `fixtures/README.md`의 2단계 절(행 a). 수정 회차가 참이 아닌 문장(F4)과 W-4 뒤의 `hbs_plan.md`, `hbs_catalog.md`, `hbs_bench.md`의 문장(F8)을 고쳤다.
5. 범위 파일 밖은 바뀌지 않았다(gate paths: 206개 모두 허용). 행마다 행 표의 경로 밖은 행 b의 `hbs_record/tests/support/mod.rs` 하나다(행 b의 "계획과 달라진 곳" 1).

## 설계 결정과 이유

- 행 a: 위 "계획과 달라진 곳과 이유"에 있다.
- 행 b: 변경 요약의 "행 b" 소절과 `docs/interfaces/hbs_script.md` 30절(계획보다 더 정한 읽기 25)에 있다.
- 행 c: 변경 요약의 "행 c" 소절(빌더의 규칙, 넘김의 차례, `hbs_files` 매니페스트)과 `docs/interfaces/hbs_cli.md` 19.7절(정하지 않은 일곱)에 있다.

## gate 출력

### 수정 회차 (꾸러미의 마지막 트리. 커밋 전 작업 트리에서 돌렸고, 커밋 `bd973a6924663266aa74027405506924aaf41fb0`은 통과한 그대로다)

`Selection` 줄의 "readers of changed files" 목록은 행 b의 말뭉치 파일 97개라 줄였다(행 b의 gate 출력과 같은 목록이다). 범위 파일의 `crate hbs_testkit` 줄로 `hbs_testkit`이 선택에 들었다.

```
[gate] START inputs
[gate] mode=core tree=D:\hbstudio-wt\n1 scope=D:\hbstudio-wt\coord\packages\S2-C1\scope.txt base=a2540eca32e0cbc41e9a7d9f3d81eed83aa43df0; 211 changed path(s)
[gate] policy from D:\hbstudio-wt\n1\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 211 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 19 workspace crate(s) checked against the policy; API rules applied to 19 crate(s); fixture paths checked in 199 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 261 include_str!/include_bytes! call(s) in 9 crate(s); 0 unresolved (the source does not name the file)
[gate] START scans
[gate] Scans: 808 files outside legacy/ (808 text, 0 binary and not read, 0 unreadable); 16 banned terms; 16 wire field names and 87 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 51 time(s)
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_bench, hbs_catalog, hbs_cli, hbs_engine, hbs_files, hbs_plan, hbs_record, hbs_rpc, hbs_run_store, hbs_schema, hbs_script, hbs_sim, hbs_simhost, hbs_text, hbs_wire]; crate entries [hbs_testkit]; readers of changed files [hbs_script (…행 b의 말뭉치 파일 97개…)]; unresolved readers []
[gate] Note: workspace-wide files changed (Cargo.lock); core mode still checks only the selection; the full gate covers the rest
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1025 file(s) from 54 dep-info file(s); none under legacy/, every .rs file scanned; 211 compile-time read(s) of files outside their crate, each named in its source
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

gate의 tests 단계: test result 줄 51개, 통과 1408, 실패 0, 무시 0(`hbs_testkit` 포함). 단계 표지 수가 행 c의 45에서 51이 된 것은 F1의 단위 시험(`src/rpc.rs`의 `#[cfg(test)]`)이 `NotInThisStage`를 단언하고 주석에 적는 여섯 줄이다. 새 골격 자리는 없다.

### 행 a (커밋 전 작업 트리에서. 커밋은 통과한 그대로다)

```
[gate] mode=core tree=D:\hbstudio-wt\n1 scope=D:\hbstudio-wt\coord\packages\S2-C1\scope.txt base=a2540eca32e0cbc41e9a7d9f3d81eed83aa43df0; 37 changed path(s)
[gate] policy from D:\hbstudio-wt\n1\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 37 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 19 workspace crate(s) checked against the policy; API rules applied to 19 crate(s); fixture paths checked in 197 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 149 include_str!/include_bytes! call(s) in 9 crate(s); 0 unresolved (the source does not name the file)
[gate] START scans
[gate] Scans: 695 files outside legacy/ (695 text, 0 binary and not read, 0 unreadable); 16 banned terms; 16 wire field names and 87 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 19 time(s)
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_bench, hbs_catalog, hbs_plan, hbs_rpc, hbs_schema, hbs_sim, hbs_simhost, hbs_text]; crate entries []; readers of changed files []; unresolved readers []
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 430 file(s) from 31 dep-info file(s); none under legacy/, every .rs file scanned; 71 compile-time read(s) of files outside their crate, each named in its source
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

행 닫기에서 더 돌린 하류 검사(같은 작업 트리, `.\ops\env.ps1`과 같은 호출):

```
> .\tools\cargo.ps1 clippy -p hbs_script -p hbs_record -p hbs_wire -p hbs_engine -p hbs_files -p hbs_run_store -p hbs_cli -p hbs_testkit --all-targets --all-features --locked '--' -D warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 5.16s
clippy_exit=0
> .\tools\cargo.ps1 test -p hbs_script -p hbs_record -p hbs_wire -p hbs_engine -p hbs_files -p hbs_run_store -p hbs_cli -p hbs_testkit -p hbs_simhost --all-features --locked
    Finished `test` profile [unoptimized + debuginfo] target(s) in 3.14s
test_exit=0
(요약: test result 줄 35개, 통과 673, 실패 0, 무시 0. 핵심 gate의 tests 단계는 test result 줄 25개, 통과 697, 실패 0)
```

### 행 b (커밋 전 작업 트리에서. 커밋은 통과한 그대로다)

```
[gate] mode=core tree=D:\hbstudio-wt\n1 scope=D:\hbstudio-wt\coord\packages\S2-C1\scope.txt base=a2540eca32e0cbc41e9a7d9f3d81eed83aa43df0; 164 changed path(s)
[gate] policy from D:\hbstudio-wt\n1\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 164 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 19 workspace crate(s) checked against the policy; API rules applied to 19 crate(s); fixture paths checked in 199 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 261 include_str!/include_bytes! call(s) in 9 crate(s); 0 unresolved (the source does not name the file)
[gate] START scans
[gate] Scans: 799 files outside legacy/ (799 text, 0 binary and not read, 0 unreadable); 16 banned terms; 16 wire field names and 87 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 45 time(s)
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_bench, hbs_catalog, hbs_plan, hbs_record, hbs_rpc, hbs_schema, hbs_script, hbs_sim, hbs_simhost, hbs_text]; crate entries []; readers of changed files [hbs_script (fixtures/s2/digests/tests.txt, fixtures/s2/errors/boot.hbt, fixtures/s2/errors/cycle.hbt, fixtures/s2/example/commands/power.hbt, fixtures/s2/example/tests/boot.hbt, fixtures/s2/example/tests/s1_boot.hbt, fixtures/s2/example/tests/s2_flash.hbt, fixtures/s2/example/tests/s3_cycle.hbt, fixtures/s2/script/diag/always_needs_window.diag, fixtures/s2/script/diag/always_needs_window.hbt, fixtures/s2/script/diag/broken_head.diag, fixtures/s2/script/diag/broken_head.hbt, fixtures/s2/script/diag/child_not_allowed.diag, fixtures/s2/script/diag/child_not_allowed.hbt, fixtures/s2/script/diag/conflict_marker.diag, fixtures/s2/script/diag/conflict_marker.hbt, fixtures/s2/script/diag/depth_limit.diag, fixtures/s2/script/diag/depth_limit.hbt, fixtures/s2/script/diag/empty_block.diag, fixtures/s2/script/diag/empty_block.hbt, fixtures/s2/script/diag/empty_window.diag, fixtures/s2/script/diag/empty_window.hbt, fixtures/s2/script/diag/escape_invalid.diag, fixtures/s2/script/diag/escape_invalid.hbt, fixtures/s2/script/diag/forms_all.diag, fixtures/s2/script/diag/forms_all.hbt, fixtures/s2/script/diag/hold_needs_window.diag, fixtures/s2/script/diag/hold_needs_window.hbt, fixtures/s2/script/diag/hold_not_allowed.diag, fixtures/s2/script/diag/hold_not_allowed.hbt, fixtures/s2/script/diag/id_duplicate.diag, fixtures/s2/script/diag/id_duplicate.hbt, fixtures/s2/script/diag/indent_jump.diag, fixtures/s2/script/diag/indent_jump.hbt, fixtures/s2/script/diag/indent_not_multiple.diag, fixtures/s2/script/diag/indent_not_multiple.hbt, fixtures/s2/script/diag/keywords_as_names.diag, fixtures/s2/script/diag/keywords_as_names.hbt, fixtures/s2/script/diag/line_invalid.diag, fixtures/s2/script/diag/line_invalid.hbt, fixtures/s2/script/diag/never_needs_window.diag, fixtures/s2/script/diag/never_needs_window.hbt, fixtures/s2/script/diag/number_forms.diag, fixtures/s2/script/diag/number_forms.hbt, fixtures/s2/script/diag/number_invalid.diag, fixtures/s2/script/diag/number_invalid.hbt, fixtures/s2/script/diag/orphan_indent.diag, fixtures/s2/script/diag/orphan_indent.hbt, fixtures/s2/script/diag/quote_not_ascii.diag, fixtures/s2/script/diag/quote_not_ascii.hbt, fixtures/s2/script/diag/section_order.diag, fixtures/s2/script/diag/section_order.hbt, fixtures/s2/script/diag/space_not_ascii.diag, fixtures/s2/script/diag/space_not_ascii.hbt, fixtures/s2/script/diag/step_in_step.diag, fixtures/s2/script/diag/step_in_step.hbt, fixtures/s2/script/diag/tab_in_indent.diag, fixtures/s2/script/diag/tab_in_indent.hbt, fixtures/s2/script/diag/tab_in_line.diag, fixtures/s2/script/diag/tab_in_line.hbt, fixtures/s2/script/diag/then_reserved.diag, fixtures/s2/script/diag/then_reserved.hbt, fixtures/s2/script/diag/title_duplicate.diag, fixtures/s2/script/diag/title_duplicate.hbt, fixtures/s2/script/diag/unit_not_ascii.diag, fixtures/s2/script/diag/unit_not_ascii.hbt, fixtures/s2/script/diag/unit_on_radix.diag, fixtures/s2/script/diag/unit_on_radix.hbt, fixtures/s2/script/diag/unknown_keyword.diag, fixtures/s2/script/diag/unknown_keyword.hbt, fixtures/s2/script/diag/version_unknown.diag, fixtures/s2/script/diag/version_unknown.hbt, fixtures/s2/script/diag/window_not_attached.diag, fixtures/s2/script/diag/window_not_attached.hbt, fixtures/s2/script/fix/quote_not_ascii.fixed.hbt, fixtures/s2/script/fix/quote_not_ascii.hbt, fixtures/s2/script/fix/space_not_ascii.fixed.hbt, fixtures/s2/script/fix/space_not_ascii.hbt, fixtures/s2/script/fix/tab_in_indent.fixed.hbt, fixtures/s2/script/fix/tab_in_indent.hbt, fixtures/s2/script/fix/tab_in_line.fixed.hbt, fixtures/s2/script/fix/tab_in_line.hbt, fixtures/s2/script/fix/unit_not_ascii.fixed.hbt, fixtures/s2/script/fix/unit_not_ascii.hbt, fixtures/s2/script/fix/window_not_attached.fixed.hbt, fixtures/s2/script/fix/window_not_attached.hbt, fixtures/s2/script/fmt/comments.fmt.hbt, fixtures/s2/script/fmt/comments.hbt, fixtures/s2/script/fmt/indent4.fmt.hbt, fixtures/s2/script/fmt/indent4.hbt, fixtures/s2/script/fmt/refused.hbt, fixtures/s2/script/fmt/spacing.fmt.hbt, fixtures/s2/script/fmt/spacing.hbt, fixtures/s2/script/fmt/standard.fmt.hbt, fixtures/s2/script/fmt/standard.hbt, fixtures/s2/script/lossless/args_and_in_lines.hbt, fixtures/s2/script/lossless/full_bom_crlf.hbt)]; unresolved readers []
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 801 file(s) from 35 dep-info file(s); none under legacy/, every .rs file scanned; 192 compile-time read(s) of files outside their crate, each named in its source
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

행 b에서 더 돌린 하류 검사(gate의 선택 밖, 같은 작업 트리, `.\ops\env.ps1`과 같은 호출):

```
> .\tools\cargo.ps1 clippy -p hbs_record -p hbs_wire -p hbs_engine -p hbs_files -p hbs_run_store -p hbs_cli -p hbs_testkit --all-targets --all-features --locked '--' -D warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 4.63s
clippy_exit=0
> .\tools\cargo.ps1 test -p hbs_record -p hbs_wire -p hbs_engine -p hbs_files -p hbs_run_store -p hbs_cli -p hbs_testkit --all-features --locked
test_exit=0
(요약: test result 줄 23개, 통과 482, 실패 0, 무시 0. 핵심 gate의 tests 단계는 test result 줄 31개, 통과 969, 실패 0)
```

### 행 c (꾸러미의 마지막 트리. 커밋 전 작업 트리에서 돌렸고, 커밋 `3aeab4b72e61d05381781024700dbe54d59bd77e`은 통과한 그대로다)

`Selection` 줄의 "readers of changed files" 목록은 행 b의 말뭉치 파일 97개라 줄였다(행 b의 gate 출력과 같은 목록이다).

```
[gate] mode=core tree=D:\hbstudio-wt\n1 scope=D:\hbstudio-wt\coord\packages\S2-C1\scope.txt base=a2540eca32e0cbc41e9a7d9f3d81eed83aa43df0; 206 changed path(s)
[gate] policy from D:\hbstudio-wt\n1\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 206 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 19 workspace crate(s) checked against the policy; API rules applied to 19 crate(s); fixture paths checked in 199 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 261 include_str!/include_bytes! call(s) in 9 crate(s); 0 unresolved (the source does not name the file)
[gate] START scans
[gate] Scans: 808 files outside legacy/ (808 text, 0 binary and not read, 0 unreadable); 16 banned terms; 16 wire field names and 87 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 45 time(s)
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_bench, hbs_catalog, hbs_cli, hbs_engine, hbs_files, hbs_plan, hbs_record, hbs_rpc, hbs_run_store, hbs_schema, hbs_script, hbs_sim, hbs_simhost, hbs_text, hbs_wire]; crate entries []; readers of changed files [hbs_script (…행 b의 말뭉치 파일 97개…)]; unresolved readers []
[gate] Note: workspace-wide files changed (Cargo.lock); core mode still checks only the selection; the full gate covers the rest
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1002 file(s) from 50 dep-info file(s); none under legacy/, every .rs file scanned; 211 compile-time read(s) of files outside their crate, each named in its source
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

gate의 tests 단계: test result 줄 47개, 통과 1360, 실패 0, 무시 0. gate의 선택 밖으로 더 돌린 것(같은 작업 트리, `.\ops\env.ps1`과 같은 호출):

```
> .\tools\cargo.ps1 test -p hbs_testkit --all-features --locked
test result: ok. 18 passed; 0 failed; 0 ignored
test result: ok. 0 passed; 0 failed; 0 ignored
test result: ok. 24 passed; 0 failed; 0 ignored
test result: ok. 0 passed; 0 failed; 0 ignored
```

`Note` 줄대로 `Cargo.lock`이 바뀌었으므로 작업공간 전체는 주도 세션의 전체 gate가 본다.

## 계약과 다른 점, 남은 것

- 수정 회차: 변경 요약 "수정"의 "계획과 달라진 곳과 이유(수정)". 남은 것: 기록 줄 쓰기의 새 마디(요청(수정) 1), `hbs_plan.md` 13절 20의 S2-N4a 뒤 문장(요청(수정) 2). 받지 않거나 미룬 것(F3, 검토의 계약 문제)은 `fix.md`와 결정 11절대로 손대지 않았다.
- 행 a: 위 "계획과 달라진 곳과 이유"와 "주도 세션에 넘길 요청"에 있다.
- 남은 것: `docs/architecture/interfaces.md`의 L-2 문장(요청 7).
- G 차선 빌드는 확인하지 않았다(요청 12의 앞 문단).
- 행 b: 변경 요약의 "행 b" 소절의 "계획과 달라진 곳"과 "주도 세션에 넘길 요청". 남은 것: `parse`와 `parse_condition`의 전체 문법, `tokens`, 편집, 빠른 수정, 표준 표기의 본문(S2-N4a, S2-N4b. `hbs_script.md` 29절). G 차선 빌드는 확인하지 않았다(`hbs_script`를 읽는 G 크레이트는 없다: `Cargo.toml` grep).
- 행 c: 변경 요약의 "행 c" 소절의 "계획과 달라진 곳과 이유(행 c)"와 "주도 세션에 넘길 요청(행 c)". 남은 것:
  - W-4의 동작을 적는 문서의 문장(`hbs_plan.md`, `hbs_catalog.md`, `hbs_bench.md`: 행 c 요청 3)
  - S2-N4a에서 바뀌는 1단계 기대 둘(행 c 요청 2)
  - `hbs_cli.md` 19.7절의 일곱(행 c 요청 5)
  - `dependencies.md`의 `proptest` 사용자(행 c 요청 4)
  - 행 c가 바꾼 크레이트를 읽는 G 크레이트는 없다(`hbs_workspace`는 `hbs_text`만 읽는다, `step0.md` 7절 12). G 차선 빌드는 확인하지 않았다.

## 의존성과 lock 변경

- 수정 회차: 없다. 매니페스트와 `Cargo.lock`을 고치지 않았다.
- 행 a: 없다.
- 행 b: 없다. 매니페스트와 `Cargo.lock`을 고치지 않았다.
- 행 c:
  - `crates/hbs_files/Cargo.toml`(보호 경로, 범위 파일의 `protected` 줄): `[dependencies]`에 `hbs_catalog.workspace = true`, `hbs_bench.workspace = true`. 새 `[features] fixtures = ["hbs_text/fixtures", "hbs_schema/fixtures", "hbs_catalog/fixtures", "hbs_bench/fixtures"]`. `[dev-dependencies]`에 `proptest.workspace = true`. 새 외부 크레이트는 없다(`proptest`는 이미 작업공간 의존이다).
  - `Cargo.lock`(보호 경로): `update` 없이 `.\tools\cargo.ps1 metadata --format-version 1 --offline`이 맞췄다. 바뀐 것은 `hbs_files` 항목의 `dependencies`에 `"proptest"` 한 줄뿐이다(`hbs_catalog`, `hbs_bench`는 개발 의존으로 이미 있었다). 판이 바뀐 패키지는 없다.
  - gate의 dependencies 단계(라이선스와 출처)는 통과했다.

## 리드에게 요청

- 수정 회차: 변경 요약 "수정"의 "주도 세션에 넘길 요청(수정)" 1~3에 있다.
- 행 a: 변경 요약의 "행 a" 소절, "주도 세션에 넘길 요청" 1~13에 있다.
- 행 b: 변경 요약의 "행 b" 소절, "주도 세션에 넘길 요청(행 b)" 1~14에 있다.
- 행 c: 변경 요약의 "행 c" 소절, "주도 세션에 넘길 요청(행 c)" 1~6에 있다. 행 b의 요청 8(`tests.txt`의 다이제스트 시험)은 행 c가 닫았다. 행 b의 요청 7(`hbs_bench/src/decode_model.rs`의 인자 있는 읽기)도 행 c의 넘김(`is_model_form`)이 닫았다.
