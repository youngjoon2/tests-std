# S2-N12 검토
- reviewed_commit: 39e943d88b40587c7a58a63bd51071cc1f7a059a | base: 1220610735b6286f0bab67338a9d940ef8da14bc | verdict: 수정 필요

## 수행한 검증

- 이 검토는 경로로 나눈 두 몫을 하나로 묶었다.
  - 본문 코드 몫: `crates/hbs_wire/src`, `crates/hbs_record/src`, `crates/hbs_cli/src`, `crates/hbs_simhost/src`.
  - 시험과 문서 몫: `crates/*/tests`, `docs`.
  - 두 몫 모두 자기 경로에서 `git diff 1220610 39e943d`를 끝까지 읽었다. 견준 것은 계약 문서(`hbs_wire.md` 2~5, 8, 8.1, 10, 16~22절, `hbs_record.md` 4.1~4.5, 18.1, 19절), ADR 0028 D·E, 부록 C 3.2.4·3.3.2·3.3.6, 결정 17, 23~25, 31, 34, 39~43절이다.
- 묶으면서 직접 한 일:
  - AGENTS.md(Rev 14), brief.md, scope.txt, report.md(본문과 본문 2), 결정 17, 23~25, 31, 34, 39~43절을 읽었다.
  - 두 몫이 든 결함마다 커밋의 그 자리를 `git show 39e943d:<경로>`로 직접 읽었다(아래).
- 범위와 골격:
  - 바뀐 경로 35개가 모두 `scope.txt`의 `path` 줄에 든다.
  - `fixtures/`와 `crates/*/src/fixtures/`는 바뀌지 않았다(`git diff --stat`이 비었다).
  - `crates/` 어디에도 `WireError::NotInThisStage`와 `ValueFault::NotInThisStage`가 없다(`git grep`).
  - 하류에서 지운 것은 셋뿐이다: `hbs_cli/src/text.rs`·`why.rs`와 `hbs_simhost/src/text.rs`의 그 갈래와 주석, `hbs_cli/src/text.rs` 단위 시험의 단언 하나.
- 결함마다 확인한 것:
  - **본문 몫 F1**(`ratings`의 같은 kind): `ratings.rs` 28~36행은 `Fields::each`의 결과에서 같은 kind를 본다. `json.rs` 410~422행의 `each`는 모든 원소를 먼저 읽는다. 사실이다 → F3.
  - **본문 몫 F2**(빈 `path`): 사실이다 → F2.
    - 쓰기: `line_write.rs` 967~971행은 빈 글을 거르지 않는다.
    - 읽기: `line_read.rs` 548행의 `opt`(69~77행)는 빈 값을 거절한다. `json.rs` 190행의 `Node::is_empty`에서 `""`는 빈 값이다.
    - 다른 `Option<String>` 기록 필드(`RoleRef::driver`, `EnterEvent::title`)에는 이 틈이 없다. 읽기가 빈 글을 받는다(16절의 53).
  - **본문 몫 F3과 시험 몫 F3**: base(`device.rs` 595행, `bundle_b/mod.rs` 379~382행)와 견줬다. 원인이 같아 합쳤다: 인쇄되는 글자의 `\uXXXX`가 그 글자로 풀렸다 → F4. diff 전체에서 `\uXXXX`를 지닌 채 지워진 줄은 이 넷뿐이다.
  - **본문 몫 F4와 시험 몫 F1**: 같은 결함이라 합쳤다. `hbs_wire.md`가 지난 판의 동작을 이 판의 것으로 말한다 → F1.
    - 171, 395, 406, 407, 540행을 읽었다.
    - 12절: base의 "`Bool` 인자의 전송 철자" 행이 지워졌다.
    - 8절: 항목 이름이 "계약 29c의 줄과 멤버"로 바뀌었다.
    - 같은 꼴을 16절의 9행(379행)과 10행(380행)에서 더 찾았다.
  - **시험 몫 F2**: `hbs_record.md` 983행(19.2절 "바이트")과 1000행(19.3절의 9). 사실이다 → F5.
  - **시험 몫 F4**: 사실이다 → F6.
    - (a) `line_read.rs` 350행. 시험의 팩 항목 가운데 `place`가 있는 것은 `"state":"not_read"`뿐이다(`reissues` 292행, `widened` 183행). `field: "state"`를 단언하는 곳이 없다.
    - (b) 영역의 `first`/`last`를 손으로 쓴 시험은 `record_answers` 239, 306, 310행뿐이다(`address`, `int`, `as` 없음).
  - **시험 몫 F5**: 사실이다 → F7.
    - `stage_two_transcripts/bodies.rs` 407~452행은 원소 수의 합이 0보다 큰지와 `unknown_fields`만 본다.
    - `stage_two_lines/mod.rs` 261~290행은 fixture만 읽고 코덱을 부르지 않는다.
    - `hbs_wire.md` 699행.
    - `tests/bundle_b`에는 `"as":"unit"` 바이트 글이 없다. 그 파일의 `ValueKind::Unit`은 `DataValue` 구조체와 `as_str` 표에만 나온다.
- **뺀 것: 없다.** 두 몫의 결함은 모두 커밋에서 사실이었다. 결정 23~25, 31, 34, 39, 40, 42절이 정한 것도 다투지 않는다. 43절이 받아들인 셋(`hbs_record.md` 2절의 표면 줄, `stage_two_records`의 갈래 줄, 56행의 `as` 답)도 다투지 않는다.
- **다시 매긴 등급**:
  - 본문 몫 F2: 경미에서 주요로 올렸다. 10절 2의 보장 `decode(encode(x)) == x`와 8절 "쓰지 않는 것"을 어기고, 저장소가 다시 읽지 못하는 줄을 쓴다.
  - 본문 몫 F4(경미): 시험 몫 F1(주요)과 합쳐 주요로 두었다. 4절은 시뮬레이터 호스트(S2-N15)가 읽는 `arg_from_wire`의 계약 글인데, 같은 문서의 4.1절과 반대를 말한다(결정 17절).
  - 나머지는 각 몫이 매긴 등급 그대로다.
- cargo와 gate는 돌리지 않았다(지시).

## 수용 기준 대조

1. **부록 C 3.2.4: 충족.**
   - 본문: 묶음 B 일곱 본문의 `encode`/`decode`가 다음을 따른다.
     - 17.1절의 멤버 차례와 5절의 모르는 멤버 경로.
     - `clock`·`origin`·`level`·`as`의 모르는 철자는 `Known::Unrecognized`다.
     - `EVENT_ITEMS_MAX`를 넘으면 읽기는 `WrongType { field: "items" }`, 쓰기는 `Unencodable`이다.
     - `through_ns`와 `clock`은 짝이다(16절의 46).
   - 시험: `stage_two_transcripts/bodies.rs`가 2단계 세션 여덟, 묶음 B 변형 40줄, `a_<id>` 여덟의 모든 본문을 읽는다. 다시 지은 줄을 파일의 바이트와 견준다.
     - 같은 바이트에서 빠지는 줄은 목록이고 그 경로를 본다: `stream_faults` 44줄, 변형 34·35·41줄.
     - `data_from_wire(data_to_wire(v)) == v`가 `ValueType`의 모든 갈래에서 선다(`bundle_b`, `generated/stage_two.rs`).
   - 1단계:
     - 기준 대화록의 `args`와 `values`에는 양과 낱말, `{}`만 있다. 그래서 동결 바이트가 그대로다.
     - `tests/bodies`, `tests/transcripts`, `tests/records`는 바뀌지 않았다.
   - 열기 답의 `ratings`를 값으로 견주는 곳은 `bundle_b`의 손으로 쓴 글 둘뿐이다(F7).
2. **부록 C 3.3.6의 전송 부분: 충족.**
   - `stage_two_lines`가 기록 여덟을 typed fixture와 줄마다 양쪽으로 견준다. 머리 줄은 제품 표로, 그 뒤는 그 머리의 표로 읽는다.
     - 첨부, 원문 항목, 부분 B의 `variants.lines`도 본다. `variants.lines`는 제품 표로 읽어 `line_variants_b()`와 견준다.
     - `reissues`가 `a_<id>` 아홉을 본다.
   - `unit_table(header)`는 머리의 `units`로만 표를 짓는다. 머리 읽기는 `units`를 거르지 않는다.
   - 머리가 선언한 `rpm`은 레지스트리 없이 읽힌다. 표에 없는 기호는 쓴 글을 지닌다: 양이면 `UnknownUnit`, 단위 값이면 `UnknownUnitValue`다.
3. **넘어온 것마다 시험: 충족.** 보고의 표와 대조했다.
   - 23절의 1: `bundle_b::a_data_value_has_as_unless_it_is_a_quantity_or_a_word`, `values::a_value_with_as_is_read_as_its_kind_and_one_without_as_by_its_type`.
   - 23절의 3과 31절의 11: `lines::a_value_is_a_quantity_of_the_product_table_or_a_word`(빈 기호의 답은 그대로), `line_values::the_headers_units_are_read_as_written_and_a_refused_one_keeps_its_values_as_written`.
   - 31절의 10: `ValueKind::Unit`과 `line_values`의 손으로 쓴 `as` `unit` 기록 줄. 16절 28행을 고쳤다.
   - 25절(F32): `bundle_b`의 `ratings` 시험 둘(빈 `items`, 같은 `kind`).
   - e2의 요청 5와 j1의 요청 7: 위 1과 2.
   - C10, C3, F19, F32, `read_refused`: `widened`, `record_answers`, `line_values`의 손으로 쓴 바이트.
   - 34절의 12와 42절의 1:
     - 하류의 갈래 줄과 `hbs_cli.md` 8.3절의 그 행만 지웠다.
     - 저장소 시험은 표면의 규칙을 본다.
   - 42절의 2: `UnknownUnitValue`와 그 시험.
4. **`NotInThisStage` 없음: 충족**(`git grep`). 하류 시험과 핵심 gate는 보고의 gate 출력(`[gate] PASS (core: ...)`)에 기댄다.

## 결함

F1 [주요] `docs/interfaces/hbs_wire.md`의 여덟 자리.
   위치:
   - 171행: 4절 "받은 인자".
   - 16절의 9행(379행), 10행(380행), 25행(395행), 36행(406행), 37행(407행).
   - 540행: 18.2절 표의 첫 행.
   어긴 요구:
   - 결정 17절: 꾸러미는 자기 크레이트의 문서를 참으로 둔다.
   - 지시: "정한 읽기를 `hbs_wire.md`에 적는다".
   - 같은 문서의 4절 "보낼 때", 4.1절, 16절의 43과 어긋난다.
   실패 방식:
   - **4절 "받은 인자"(171행)**
     - 문서는 `arg_from_wire`를 이렇게 적는다.
       - 인자의 `value`는 "언제나 문자열"이다.
       - "`Bool` 인자는 이 판에 전송 철자가 없으므로 어떤 인자도 `NotOfType`"이다.
       - "JSON 문자열이 아닌 `value`도 `NotOfType`"이다.
       - JSON 문자열이 아닌 값은 "읽기는 그것을 거절한다".
     - 이 커밋의 동작은 다르다.
       - `Invoke::decode`는 `{"value":true,"as":"bool"}` 인자를 읽는다.
       - `arg_from_wire`는 `Bool` 타입으로 `Ok(Value::Bool(true))`를 준다.
       - 근거: `values::a_value_with_as_is_read_as_its_kind_and_one_without_as_by_its_type`, 4.1절, 16절의 43.
     - 영향: 시뮬레이터 호스트(S2-N15)가 4절을 따르면, 참거짓 인자(묶음 B 변형 6줄)를 받을 때 그것을 거절한다.
   - **16절의 행과 18.2절**: 지금 판의 동작으로 읽히는 글이다.
     - 9행: "표에 없는 기호는 `WrongType`". 지금은 `UnknownUnit`이다.
     - 10행: "`value_to_wire`는 `Bool` 인자를 `Unencodable`로 답한다". 지금은 참거짓 인자를 쓴다.
     - 25행: "이 판은 그 안에 JSON 문자열만 쓰고 읽는다". 지금은 `as`가 있는 참거짓도 쓰고 읽는다.
     - 36행: "`ALL`은 일곱", "이 판은 `as`를 쓰지 않으므로". 지금은 `ALL`이 여덟이고 `as`를 쓴다.
     - 37행: 머리의 `selection`·`images`는 "이 판에서 `Unencodable`이고 읽을 때는 모르는 멤버". 지금은 둘 다 쓰고 읽는다(`line_values::a_header_with_a_selection_...`).
     - 18.2절: "`ValueKind`의 일곱 철자". 지금은 여덟이다.
     - 같은 표의 27행과 32행은 이 꾸러미가 지난 판의 것으로 고쳤다.
   - **근거 칸 두 곳이 없는 자리를 가리킨다.**
     - 43행의 "12절이 `Bool` 인자의 전송 철자를 S2-N12에 두었다": 12절의 그 행은 지워졌다.
     - 37행의 8절 "계약 29c의 타입": 그 항목은 "계약 29c의 줄과 멤버"가 되었다.
   기대: 문서의 모든 "이 판" 글이 이 커밋의 동작을 말하거나 지난 판의 것으로 적혀 있다.

F2 [주요] `crates/hbs_wire/src/line_write.rs` 967~971행, `resource`의 `path`(읽기는 `line_read.rs` 548행).
   어긴 요구: `hbs_wire.md` 10절 2(`decode(encode(x)) == x`)와 8절 "쓰지 않는 것"(다시 읽어 같은 값이 되지 않는 값은 `Unencodable`).
   실패 방식:
   - 입력 `ResourceEvent { op: Attach, path: Some(String::new()), .. }`에 `encode_line`은 `Ok`이고 `"path":""`를 쓴다.
   - 그 줄을 같은 표로 `decode_line`하면 `Err(WrongType { field: "path" })`다. 빈 값으로 쓴 `?` 멤버이기 때문이다.
   - 저장소에서는 `append`가 그 줄을 쓰고, `read_run`은 그 기록을 그 줄에서 읽지 못한다.
   - 이 커밋의 새 `?` 멤버 가운데 이 틈이 있는 것은 이 하나다.
   기대: 쓴 줄이 같은 사건으로 다시 읽히거나 `encode_line`이 `Unencodable`이다. 빈 `detail.text`는 그렇게 거절된다.

F3 [경미] `crates/hbs_wire/src/ratings.rs` 28~36행.
   어긴 요구: 이 꾸러미가 정한 16절의 47("같은 `kind`의 원소 둘은 둘째 원소를 읽은 자리에서 `DuplicateKey { key: <kind> }`").
   실패 방식:
   - `fields.each`가 모든 원소를 먼저 읽고, 같은 kind는 그 뒤에 본다.
   - 입력 `{"items":[{"kind":"voltage","max":{"value":"1","unit":"V"}},{"kind":"voltage","max":{"value":"2","unit":"V"}},{"kind":"current"}]}`에 `ratings_from_wire`는 `Missing { field: "max" }`를 낸다.
   기대: `DuplicateKey { key: "voltage" }`.

F4 [경미] `crates/hbs_wire/tests/bundle_b/mod.rs` 923~931행(`an_argument_value_is_a_json_string_or_a_bool_with_as`)과 `crates/hbs_wire/src/device.rs` 582행(`arg_from_wire`의 문서 주석).
   어긴 요구:
   - 요구하지 않은 변경이다. `hbs_wire.md` 22.2절은 "바꾼 것은 이것뿐이다"라 하는데 이 변경은 그 목록에 없다.
   - 17.5절은 "받은 이스케이프가 남고 다시 쓰면 받은 바이트"의 근거로 이 시험을 든다. 결정 25절의 F6이 남긴 W-1의 예외다.
   실패 방식:
   - **시험**
     - 요청 값이 base의 `"2\/é\u001F"`에서 `"2\/é\u001F"`로 바뀌었다.
     - 주석도 `` `2` for `2` ``와 `` `é` ``가 `` `2` for `2` ``와 `` `é` ``로 풀렸다.
     - 그래서 이제 이 시험을 지나는 `ArgValue` 읽기가 있다: 인쇄되는 글자의 `\uXXXX`를 그 글자로 풀어 지니고, 다시 쓴 `Invoke`가 받은 바이트가 아닌 읽기다. base의 시험은 그것을 잡았다.
     - `tests/values`의 이스케이프 시험은 이 변이를 잡지 못한다. 그 시험은 `NotOfType.raw`만 보고, 받은 글이 남는지는 보지 않는다.
   - **주석**: `device.rs` 582행은 "`"1x"` and `"1x"` both give `"1x"`"가 되어 같은 글 둘을 견준다. base(595행)는 `"1x"`였다.
   기대: 시험의 요청이 표준이 아닌 `\uXXXX` 이스케이프를 지니고, 그 바이트가 남는지를 시험이 본다. 주석은 표준이 아닌 이스케이프의 예를 든다.

F5 [경미] `docs/interfaces/hbs_record.md` 983행(19.2절 "바이트")과 1000행(19.3절의 9).
   어긴 요구: 결정 17절. 결정 42절의 2가 이 꾸러미에 19절을 맡겼다.
   실패 방식:
   - 두 글은 이 판의 쓰기가 진단 데이터(`about`)를 지닌 `refused` 줄을 거절하고, 호스트가 그 저장소 오류로 멈춘다고 한다:
     - "이 판에서 그런 진단으로 거부된 실행은 기록을 덧붙이지 못하고"
     - "이 판의 쓰기는 그것을 지닌 줄을 거절하고"
   - 이 커밋의 `encode_line`은 그 줄을 쓰고 읽는다(`record_answers::the_data_of_a_refusing_diagnostic_is_written_after_its_note_and_read_back`).
   - 이 꾸러미가 같은 절에 더한 19.5절과도 어긋난다.
   기대: 두 글이 이 판의 바이트를 말한다.

F6 [경미] 이 꾸러미가 정한 읽기 둘에 시험이 없다.
   위치:
   - 16절의 51: `crates/hbs_wire/src/line_read.rs` 350행, 팩 목록 항목의 `state` 검사.
   - 16절의 56의 마지막 문장: 영역의 `first`, `last`에 선 단위 값.
   어긴 요구: AGENTS 12절("시험은 동작이 깨지면 실패해야 한다").
   실패 방식:
   - **(a) `state` 검사**
     - 350행의 검사를 뺀 변이가 모든 시험을 지난다. 그 변이는 `{"place":"user","state":"loaded"}`를 `PackItem::NotRead`로 읽는다.
     - 쓰기는 언제나 `not_read`를 쓴다. 그래서 왕복 시험과 생성기는 이 변이를 보지 못한다.
     - 기대: `WrongType { field: "state" }`를 시험이 본다.
   - **(b) 영역의 단위 값**
     - `first`에 단위 값을 둔 줄을 읽는 시험이 없다. 예: `{"value":"V","as":"unit"}`(표에 있음), `{"value":"rpm","as":"unit"}`(제품 표에 없음).
     - `record_answers`는 `as` `int`와 `as` 없는 값만 본다.
     - 첫 실행처럼 두 답이 갈라져도(`as`와 `value`) 시험이 지난다.
     - 기대: 둘 다 `WrongType { field: "as" }`를 시험이 본다.

F7 [경미] 시험의 주석과 문서가 시험이 하지 않는 일을 적는다.
   위치:
   - `crates/hbs_wire/tests/stage_two_transcripts/bodies.rs` 407~413행.
   - `crates/hbs_wire/tests/stage_two_lines/mod.rs` 261~264행.
   - `docs/interfaces/hbs_wire.md` 699행(20.7절).
   어긴 요구: AGENTS 9절(새 시험마다 그것이 잡는 변이), 결정 17절.
   실패 방식:
   - **`the_ratings_of_every_open_reply_are_read_with_the_unit_table_of_the_run`**
     - 주석은 "Catches: a rating dropped or read in another unit"이다.
     - 시험은 원소 수의 합이 0보다 큰지와 `unknown_fields`만 본다. 그래서 수를 다르게 읽거나 원소 하나를 버리는 `ratings_from_wire`도 지난다.
     - 그 변이를 잡는 것은 `bundle_b`의 손으로 쓴 글 둘뿐이다.
   - **`the_pack_unit_quantities_of_the_variants_are_kept_as_written`**
     - 주석은 "a kept value in one place read as a word or refused"를 잡는다고 한다.
     - 시험은 fixture(`line_variants_b()`)만 읽고 코덱을 부르지 않는다. 이 시험이 잡는 변이는 fixture가 바뀌는 것뿐이다.
     - 코덱의 그 변이는 `every_record_part_b_variant_is_its_typed_fixture_line_for_line`이 잡는다.
   - **20.7절**
     - 묶음 B의 `as: "unit"` 줄을 "S2-N12의 시험이 손으로 쓰고(`tests/line_values/`, `tests/bundle_b/`)"라 한다.
     - `tests/bundle_b`에는 `"as":"unit"`이 든 손으로 쓴 본문 글이 없다. 묶음 A·B 본문의 바이트에서 `as` `unit`을 견주는 시험은 어디에도 없다. 있는 것은 `DataValue` 구조체와 `ValueKind::Unit.as_str()`의 표뿐이다.
   기대: 주석은 그 시험이 잡는 변이를 적고, 문서는 그 줄을 손으로 쓴 자리를 적는다.

## 계약의 문제

1. **W-1을 말하는 글과, 이 꾸러미가 바꾼 1단계 입력의 답.**
   - 이 꾸러미의 본문은 1단계 함수가 1단계 입력에 내는 답을 바꿨다.
     - `value_to_wire`와 `value_out_to_wire`는 `Int`·`Text`에 `as`를 단다. 참거짓 인자가 철자를 얻었다.
     - `encode_line`이 `Int`·`Bool`·`Text`를 쓴다.
     - 받은 `as`를 모르는 멤버가 아니라 `kind`로 읽는다.
     - `Volt`·`v`·`mV2`는 `UnknownUnit`이 된다.
     - `refused` 읽기 줄을 읽는다.
   - 이것을 요구하는 것은 4.1절, ADR 0028 D, 부록 C 3.3.2절, 결정 31절의 11이다. 22.2절은 이것을 W-2 (a)의 넘김으로 적었다.
   - 1단계 기준 파일에는 그런 값이 없어 동결 바이트는 그대로다.
   - 그런데 W-1의 글 둘이 그대로 남았다.
     - 17.5절: "1단계의 모든 입력에서 함수의 답은 넓힘 전과 같다(W-1). 예외는 아래의 하나다".
     - 8.1절 "줄 함수": "1단계의 모든 입력에서 두 함수의 답은 넓힘 전과 같다(W-1)".
   - W-1의 예외 목록은 주도 세션이 정할 일이다.
2. **거부된 읽기가 지닐 수 있는 `error`와 `detail`.**
   - 계약의 글:
     - `hbs_record.md` 18.1절의 `read` 행은 거부된 읽기를 "가드가 거부한 읽기(능력 그룹, 읽기 인자의 한계)"라 한다.
     - 같은 행은 "`detail`이 없으며", 그리고 "`action` 줄과 같은 `error`와 그 멤버"가 온다고 한다. 그런데 `action`에서 `effect_refused`의 멤버는 `detail` {`kind`}다.
     - 16절의 48도 "거부된 읽기에는 … `detail`이 없다"라 한다.
   - 본문(`line_write.rs` 723~776행의 `read`와 그 읽기)은 `action`의 오류를 모두 읽기에도 쓰고 읽는다. 그래서 `effect_refused`인 읽기에는 `detail` {`kind`}를 쓰고 받는다.
   - 쓰기와 읽기가 대칭이고 계약이 갈래를 정하지 않아 결함으로 두지 않았다.
   - 주도 세션이 정할 것: 거부된 읽기에 설 수 있는 오류의 집합, `effect_refused`인 읽기의 `detail`.
3. **단위 값의 모르는 기호를 말하는 글.**
   - `ValueFault::UnitUnknown`은 이제 단위 값(`as` `unit`, `ValueType::Unit`)의 모르는 기호에도 선다(16절의 44, 22.1절).
   - `crates/hbs_simhost/src/text.rs` 103~105행의 글은 "unit {symbol} is not a unit of the declared dimension"이다. 그래서 차원이 없는 `Unit` 인자를 거부한 `detail`이 없는 차원을 말한다.
   - 이 꾸러미가 그 파일에서 고칠 수 있는 것은 갈래 줄뿐이었다(결정 42절의 1). 그 글을 정한 계약도 없다.
4. **범위 밖 문서에 남은 낡은 "이 판" 글.** 어느 지시도 이 글들을 맡기지 않았다.
   - `hbs_record.md`: 결정 42절의 2는 4.5절과 19절만 맡겼다. 아래 글은 이 판의 `hbs_wire`가 다음을 쓰지 않는다고 한다: 계약 29c의 줄과 멤버, `as`가 붙은 값, `UnknownUnit`, 거부된 읽기.
     - 244행(4.2절 끝)
     - 584행, 649행(15절)
     - 893행(17절)
     - 922행(18.3절)
   - `hbs_run_store.md` 195행(14.1절 셋째 항목): "이 판에서 `units`가 있는 머리는 쓰이지 않는다", 그리고 표에 없는 기호의 값은 `Line` 오류라 한다. 보고의 요청 4(S2-N13에 넘길 것)에도 없다.
   - `hbs_cli.md` 199행(6.1절의 8): "그 전까지"의 꼴이라 읽히기는 한다. 이 파일은 범위의 `path`에 있지만, 지시는 8.3절의 그 행만 맡겼다.

## 확인하지 못한 것

- **실행**: cargo, gate, 시험을 돌리지 않았다(지시). 다음은 보고에 기댄다: 같은 바이트, 하류의 통과, 보고와 22.3절의 변이 결과.
- **G 차선**: 크레이트의 컴파일을 보지 않았다. `ValueKind`, `WireError`, `ValueFault`, `LineValue`를 쓰는 곳이 없다는 것은 grep으로만 봤다.
- **수의 문법**: `Decimal::parse`의 문법 끝(i128의 끝값, 지수)이 장비 쪽 `int`/`address` 읽기에 주는 답은 새로 보지 않았다. 1단계 경로와 같은 함수다.
- **S2-N11과 합친 트리**(`41d55e6`): `hbs_record.md` 2절과 4.5절의 충돌, `hbs_cli/src/text.rs`를 보지 않았다.
  - 이 가지의 4.5절 첫 줄(`Value::Unit`의 기록 철자)은 바로 아래 "단위 값" 항목과 어긋난 채 남아 있다.
  - 그 줄은 지시대로 S2-N11의 몫이다.
- **16절의 53**: 빈 `title`은 생성기의 빈 글로만 지나간다. 고정한 사례가 없다.
- **읽은 범위**: 두 몫은 자기 경로만 끝까지 읽었다. 본문 몫은 시험 파일의 내용을, 시험 몫은 src 전체를 보지 않았다. 묶는 쪽은 결함의 자리만 다시 읽었다.

REVIEW S2-N12 39e943d88b40587c7a58a63bd51071cc1f7a059a verdict=수정 필요
