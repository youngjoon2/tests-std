# S2-C1 검토
- reviewed_commit: 3aeab4b72e61d05381781024700dbe54d59bd77e | base: a2540eca32e0cbc41e9a7d9f3d81eed83aa43df0 | verdict: 수정 필요

## 수행한 검증

- 읽은 것: worktree의 `AGENTS.md`, `brief.md`, `scope.txt`, `report.md` 전체. `S2-C\plan.md`의 0절, 3.1절, 4절의 계약 22·29·48·13, 6절, 7.1절. `decisions.md` 전체, `step0.md` 전체. 부록 C 3.1절(29a), 부록 A 3절(계약 22)과 5절(`fmt`).
- `git diff a2540ec...3aeab4b`를 이렇게 읽었다.
  - 끝까지 읽은 것: 모든 `src` 변경(`hbs_rpc`, `hbs_schema`, `hbs_text`, `hbs_script`의 `node`·`condition`·`kind`·`parse`·`edit`·`view`, `hbs_plan`, `hbs_bench`, `hbs_catalog`, `hbs_sim`, `hbs_simhost`, `hbs_files`, 빌더 셋), 바뀐 1단계 시험 파일 전부, 새 시험 `hbs_plan/tests/handover`·`hbs_text/tests/skeleton`·`hbs_files/tests/product_place`·`hbs_script/tests/s2_files`, `hbs_rpc.md`·`hbs_schema.md`·`hbs_text.md`·`hbs_cli.md`·`fixtures/README.md`의 차이.
  - 일부만 읽은 것: `hbs_script.md`는 16, 17, 27.4~30절만 읽었다. `s2_diag`, `s2_surface`, `s2_scripts`, 빌더 시험 셋, `fixtures/builder.rs`는 일부만 읽었다.
- 독립 확인(읽기만, cargo 없이):
  - 다섯 말뭉치 파일(`s1_boot`, `s2_flash`, `s3_cycle`, `boot`, `power`)을 확인했다. "펜스, 파일, 펜스"가 설계 6장과 14장에 정확히 한 번 나온다(PowerShell로 서수 비교).
  - `Get-FileHash`로 SHA-256을 셌다. 다섯 값 모두 `fixtures/s2/digests/tests.txt`와 같다.
- `hbs_wire/tests/generated`의 빌더 전환을 줄마다 확인했다. 생성기에서 값을 뽑는 차례가 리터럴의 멤버 차례와 같다(header, refused, fault, safe_plan, enter, leave, action, read, wait, verdict, safe, end_state, event). 다른 하류 시험의 빌더 전환도 확인했다. `Option` 멤버는 struct update로 그대로 남았고 값은 바뀌지 않았다.
- grep으로 본 것:
  - `crates/` 안에서 `hbs_script` 밖에 W-4의 네 이름(`NodeKind::Unsupported`, `UnsupportedKind`, `ValueExpr::Unsupported`, `ScriptKind::NotSupportedYet`)이 없다.
  - `NotInThisStage`는 12개 파일에 45번 나온다(`hbs_rpc` 셋, `hbs_schema` 둘, `hbs_text` 하나, `hbs_script` 거절 셋과 `TokenClass`).
  - 하류에서 `ErrorKind`, `QuantityError`, `EditError`, `Severity`를 빠짐없이 가르는 match가 없다. main의 G 크레이트(`hbs_workspace`, `hbs_ui`, `hbs_shell`)도 마찬가지다.
  - private 값이 없다. 이유 없는 `allow`·`expect`가 없다. 시험 밖 `unwrap`이 없다.
  - W-3 빌더 목록(`step0.md` 6절 c (1))에서 남은 하류 시험 리터럴은 struct update뿐이다.
- `hbs_rpc`의 `Core::read`와 `dispatch`를 읽고 받는 차례 보장을 대조했다. 지금 구현에서 참이다.
- cargo와 gate는 돌리지 않았다.

## 수용 기준 대조

1. **골격과 시험.**
   - 골격과 fixture는 있다.
   - 단계 표지는 계약 절이 적은 자리에만 있다. `TokenClass::NotInThisStage`는 계획이 `tokens`를 골격으로 정했는데 오류 통로가 없어서 생겼다. 보고했다.
   - 데이터 파일마다 자기 시험이 있다.
   - 실제 본문 가운데 시험이 없는 것: `request_in(Lane::Flow)`의 거절 차례(F1). 새 종류의 층과 심각도, 차원 낱말의 팩 갈래(F5).
   - gate PASS는 보고서의 출력으로만 안다.
2. **1단계 시험.**
   - W-4 목록은 지켰다: `hbs_plan` cases 둘, kind 시험 둘, `hbs_sim` 두 자리.
   - W-3 적응은 기계적이고 기대값이 그대로다.
   - 예외: 목록 밖에서 1단계 기대 하나를 지웠다(F2).
   - 보고서의 "고친 1단계 시험" 목록에 빠진 것이 있다(F6).
3. **말뭉치.**
   - S1~S3, 14장의 두 파일은 손으로 썼고 설계와 바이트로 같다. 시험과 독립 확인이 모두 그렇다.
   - 다이제스트가 맞다.
   - 6.9절 오류 말뭉치는 설계에 파일 글이 없어서 바이트 대조가 불가능하다. 줄 내용을 시험한다(계약의 문제 6).
4. **설명 문서.**
   - 넓힌 표면, 보장, 가정 금지, 이 단계에 없는 것이 모두 있다.
   - 참이 아닌 문장이 몇 있다(F4).
   - W-4가 바꾼 동작을 다른 계약 문서가 아직 반대로 적는다(계약의 문제 3).
5. **범위.**
   - 모든 경로가 범위 파일 안이다.
   - 행 표의 소유 밖은 행 b의 `hbs_record/tests/support` 하나다(F7, 보고됨).

## 결함

F1 [주요] `crates/hbs_rpc/src/rpc.rs`의 `Connection::request_in` `Lane::Flow` 갈래와 `Writer::push`의 `Lane::Flow` 갈래. 실제 동작으로 적은 계약 29a의 거절 차례에 시험이 없다(수용 기준 1).
   실패 방식:
   - `hbs_rpc.md` "이 단계의 상태" 표와 보고서 행 a 4·10번은 지금의 `request_in(Lane::Flow, ..)`가 이렇게 한다고 적는다. `request`와 같은 보내기 전 거절(`Closed`, `PendingLimit`, `IdExhausted`, `LineLimit`)을 먼저 하고, 그다음에 `NotInThisStage`이며, id와 대기 칸을 쓰지 않는다.
   - 이 동작을 부르는 시험이 하나도 없다. 보고서 행 a 수용 기준 1은 "`tests/contract.rs`의 표면과 단위 시험"을 근거로 댄다. 그 파일에는 1단계부터 있던 `request_in`의 함수 포인터 시그니처 줄만 있다.
   - 그래서 다음 변경이 모두 통과한다.
     - `Flow`를 긴급 대기 칸(`requests.urgent`, 한도 1)으로 세기
     - `Flow` 거절을 `Closed` 검사보다 앞으로 옮기기
     - 거절 전에 `requests.next`를 올려 id를 쓰기
     - 닫힌 쓰개에 `push(.., Lane::Flow)`를 하면 `Closed` 대신 `NotInThisStage`를 주기
   - 기대: 문서가 지금 동작으로 적은 차례가 바뀌면 실패하는 시험. 같은 파일의 `a_full_send_queue_still_admits_one_urgent_frame`처럼 프로세스 없이 `Writer`를 보는 단위 시험이 이미 있다.

F2 [주요] `crates/hbs_schema/tests/step/mod.rs`의 `only_the_one_spelling_of_a_scope_segment_is_read`. 계획 W-4 목록에도 `step0.md` 5절에도 없는 1단계 기대를 지웠다(W-1, W-4: "목록에 없는 시험은 바꾸지 않는다. 다른 시험이 필요한 행은 멈추고 보고한다").
   실패 방식:
   - 1단계 시험은 `ScopeSeg::parse("step:1") == None`을 "뒤 계약의 조각"으로 고정했다. 행 a는 그 줄을 지우고, `parse`가 `Some(Step(1))`을 답하게 했다.
   - 그 결과 1단계에 병합된 `hbs_wire`의 기록 복호(`src/line_read.rs:117`)가 바뀐다.
     - 지금은 `step.path`에 `step:<k>`, `call:<n>`, `iter:<n>`이 든 기록 줄을 받는다.
     - 1단계는 `WrongType { field: "path" }`로 거절했다.
     - 얼린 기록 핵심을 적은 `hbs_record.md` 4.1절(118번 줄 "경로 마디는 file, test:<k>, setup, teardown")과 281번 줄("1단계의 경로 마디는 넷뿐")은 그대로다.
   - 기대: 목록 밖의 1단계 기대는 바뀌지 않거나, 주도 세션의 결정(보고서 행 a 요청 1)이 먼저 있다. 계획 3.1절과 W-1이 서로 부딪친다(계약의 문제 1).

F3 [경미] `crates/hbs_plan/src/action.rs:209`와 `crates/hbs_simhost/src/text.rs:160`. `#[non_exhaustive]`가 아닌 `QuantityError`를 와일드카드로 받았다. 기본값 채우기, 정직성 2절 1번에 걸린다.
   실패 방식:
   - S2-N1이 온도 규칙을 채우면 `TemperatureScales`가 생길 수 있게 된다. 예를 들어 `degC` 값을 `K` 한계와 견주는 경우다.
   - 그때 `hbs_plan`은 그것을 `value-type` 진단으로 낸다. 컴파일러도 시험도 알려 주지 않는다. `hbs_schema.md` 2.1절은 "하류를 고칠 일이 없다"고 적어 둔다.
   - 뒤에 더하는 `QuantityError` 갈래도 모두 같은 길로 조용히 `value-type`이 된다.
   - 기대: 저울 차이는 `value-type`이 아닌 것으로 보이거나, 새 갈래가 하류에서 드러난다.

F4 [경미] 설명 문서의 문장이 이 커밋에서 참이 아니다.
   - (a) `hbs_rpc.md` 256번 줄: "받는 쪽은 답과 알림을 보낸다". `Server::notify`는 골격이라 언제나 `NotInThisStage`다.
   - (b) `hbs_rpc.md` 262번 줄: "`MAX_PENDING_REQUESTS`(32)는 `Normal`만 센다". 같은 문서 384번 줄은 `Flow` 요청도 함께 센다고 적는다.
   - (c) `fixtures/README.md` 2단계 표의 `fixtures/s2/errors/*.hbt` 행: "글이 설계와 바이트로 대조된다". 설계 6.9절에는 그 파일의 글이 없다. 보고서 행 b 요청 3이 같은 것을 적었다.
   - (d) `hbs_text.md` 1절의 옛 행: "줄을 옮기며 id를 지키는 편집은 계약 28이 넓힌다". 바로 아래 새 행은 계약 13의 넓힘이라고 적는다. 보고서 행 a 요청 11.
   실패 방식: 이 문서만 읽은 구현 꾸러미나 하류는 다음처럼 읽는다. 지금 알림을 보낼 수 있다. `Flow` 요청은 대기 한도를 세지 않는다. 오류 말뭉치가 설계 글의 사본이다. 기대: 문서 안의 문장이 서로 맞고 코드와 맞는다.

F5 [경미] 실제 본문인데 바뀌어도 아무 시험도 실패하지 않는 갈래가 있다(수용 기준 1).
   - (a) `crates/hbs_script/src/kind.rs`의 `ScriptKind::layer`와 `severity`가 새 종류 열넷에 주는 값.
     - 예: `WindowNotAttached => Severity::Error`로 바꿔도, `HoldNotAllowed`를 `Layer::Syntax`로 옮겨도 통과한다.
     - 두 함수는 `pub(crate)`이고 1단계 해석기는 새 종류를 내지 않는다. `s2_diag`는 `.diag` 파일을 손 표와만 견준다.
   - (b) `crates/hbs_schema/src/unit.rs`의 `dimension_named`와 `dimension_name`에 있는 팩 차원 갈래. 지우거나 바꿔도 통과한다. 팩 단위가 든 표를 만들 공개 길이 없어서 부정 사례만 있다(`with_units`는 골격).
   기대: 실제 본문이라고 적은 동작마다 그 동작이 바뀌면 실패하는 시험이 있거나, 문서와 보고서가 그 갈래를 시험 없는 자리로 적는다.

F6 [경미] `report.md` "고친 1단계 시험". 1단계 시험 함수 둘을 고쳤는데 목록에도 계획 항목에도 없다(수용 기준 2).
   - `crates/hbs_rpc/tests/contract.rs`의 `device_surface_keeps_the_contract_signatures_and_send_order`: 단언 `Lane::Urgent < Lane::Normal`을 바꿔 쓰고 단언을 더했다.
   - `crates/hbs_text/tests/surface/mod.rs`의 `the_edit_calls_have_their_listed_signatures`: 줄을 더했다.
   실패 방식: 바뀐 1단계 시험을 목록으로 대조하는 사람은 둘을 보지 못한다. 부록 C 3.1절이 첫째를 지시하므로 근거는 있다. 기대: 목록에 계획 항목과 함께 있다.

F7 [경미] `crates/hbs_record/tests/support/mod.rs`(행 b). 계획 7.1절 행 표가 행 b의 W-3 적응에 준 크레이트(`hbs_catalog`, `hbs_bench`, `hbs_sim`, `hbs_plan`) 밖이다(수용 기준 5).
   실패 방식: 행 표로 소유를 대조하면 행 b가 남의 행 경로를 고친 것으로 보인다. 범위 파일 안이고, 기계적인 두 줄이며, 보고서 행 b "계획과 달라진 곳" 1에 적혀 있다. 기대: 주도 세션의 확인.

## 계약의 문제

1. **계획 3.1절과 W-1/W-4가 서로 부딪친다.** 3.1절은 `ScopeSeg`의 `as_text`와 `parse`를 실제 본문으로 정했다. W-1과 1단계 시험은 `step:1`을 `None`으로 고정한다. 어느 쪽이든 주도 세션이 정해야 한다(F2).
   - 실제 본문으로 간다면: W-4 목록에 그 시험 줄을 더한다. `hbs_wire` 기록 복호가 새 마디를 받는 것을 얼린 기록 핵심의 넓힘으로 받아들인다. `hbs_record.md` 4.1절을 고칠 행을 정한다.
2. **`request_in(Lane::Flow)`.**
   - W-2 (b)를 글자대로 읽으면 언제나 골격이다. 부록 C는 "받는다, 대기 한도를 함께 센다"이다. 구현은 둘을 섞었다(보고서 행 a 10번).
   - `hbs_rpc.md`의 두 귀결도 계획에 없는 읽기다(보고서 행 a 11번).
     - `Flow`가 차서 하는 거절이 `QueueFull`이다.
     - `notify_in(Lane::Urgent, ..)`이 긴급 송신 칸을 쓴다.
   - 상수 이름 `FLOW_SEND_SLOTS`도 같다. 29f(`STREAM_BUDGET`의 컴파일 때 단언)에 넘길 이름이다.
3. **W-4가 바꾼 동작을 병합된 계약 문서가 반대로 적는다.** 행 c의 범위에는 그 문서들이 없다. 고칠 행은 d1, d2, h1이다. 그때까지 main에 코드와 다른 계약 글이 남는다.
   - `hbs_plan.md` 108번 줄: 스크립트가 `Unsupported`로 둔 줄은 "진단을 새로 받지 않는다". 지금은 `not-supported-yet`을 받는다.
   - `hbs_plan.md` 138번, 194번, 295번 줄. 295번 줄의 경우, 점이 든 `uses` 줄이 이제 `not-supported-yet`도 받는다.
   - `hbs_catalog.md`, `hbs_bench.md`의 해당 줄(보고서 행 c 요청 3).
4. **S2-N4a가 W-4 목록 밖의 1단계 기대를 바꾸게 된다**(보고서 행 c 요청 2). 계획에 이것을 고칠 행이나 목록이 없다.
   - `hbs_bench/tests/model_findings`의 `... == on for 1 s` 행.
   - `hbs_plan/tests/cases`의 `only_the_cases_of_later_forms_have_script_findings`와 사례 이름 `later_forms_have_the_script_findings_only`. 사례 이름은 이 커밋에서 이미 사실과 다르다.
5. **brief는 "시그니처는 계획대로"라고 했는데, 컴파일 때문이 아닌 이유로 바꾼 시그니처가 여럿 있다.** 이유는 모두 보고서와 `hbs_script.md` 30절에 있다. 주도 세션의 확인이 필요하다.
   - `UnitTable::with_units`의 모양과 `UnitProblem`
   - `Dimension::Pack(TypeName)`
   - `NodeKind::ArgumentLine(Vec<Argument>)`
   - `ValueExpr::Integer`가 `_`가 든 십진수를 받지 않음
   - `Toleranced`의 중심이 `Spanned`
   - `Operand::Reference(Spanned<..>)`
   - `Start::primary`
   - `TokenClass`에 더한 넷
   - `outline`이 실제 본문
   - `move_lines`의 `usize`/`isize`. G 계획의 `LineMove`는 `u32`/`i32`다.
6. **수용 기준 3과 `fixtures/README.md`는 6.9절 오류 말뭉치를 "설계의 글과 바이트로 대조"하라고 한다.** 설계 6.9절에는 진단 목록만 있고 파일 글이 없어 지킬 수 없다. 위치도 6.9절의 목록과 파일이 다르다(OD-25 (a), 결정 7절).
7. **계획 6절대로 `hbs_files`에 의존을 더했는데, 행 d1까지 아무도 쓰지 않는다.**
   - 일반 의존 `hbs_catalog`, `hbs_bench`와 개발 의존 `proptest`다(AGENTS 10절 "쓰지 않는 코드"와 부딪친다).
   - `dependencies.md`의 `proptest` 사용자 목록은 주도 세션의 몫이다.
8. **`QuantityError`, `EditError`, `hbs_rpc::ErrorKind`는 뒤 계약이 또 넓히는데 `#[non_exhaustive]`가 아니다**(C-5). 하류의 와일드카드로 버티는 방식(F3)을 받아들일지, 표시를 달지 정해야 한다.

## 확인하지 못한 것

- cargo, gate, 프로세스 시험을 돌리지 않았다. 핵심 gate PASS와 시험 수(1360 통과)는 보고서의 출력으로만 안다. 전체 gate(G 크레이트 포함)도 돌리지 않았다.
- 지금의 main(27ca717, S2-CGa 병합. `Cargo.lock`도 바꿨다)과 이 가지를 병합한 결과는 보지 않았다.
- G 크레이트는 grep으로만 봤다. 빠짐없는 match는 없었다.
- `hbs_script.md` 17~25절의 문법 규칙을 33개 `.diag` 파일, 고침 쌍, 정리 쌍과 줄마다 대조하지 않았다. `.diag`의 줄:칸과 바이트 범위도 다시 세지 않았다.
- `script_<id>()` 다섯의 노드 값이 17~21절의 규칙과 맞는지는 일부만 봤다.
- 받는 차례 보장은 코드를 읽어서만 확인했다. 프로세스 시험은 계획대로 S2-N2의 몫이다.

REVIEW S2-C1 3aeab4b72e61d05381781024700dbe54d59bd77e verdict=수정 필요
