# S2-N12 보고
- rev: 14 | package: S2-N12 | status: done
- branch: pkg/S2-N12m | commit: 114d3bd777872522423879ed8f7d06b6744ee49e | gate: PASS

## 변경 요약

### 수정 회차(결정 44)

- **자리**: worktree `D:\hbstudio-wt\n3`, 가지 `pkg/S2-N12m`(main `41d55e6`에서 시작). 범위 파일은 `D:\hbstudio-wt\coord\packages\S2-N12\scope.txt`(base `41d55e6`).
- **병합 커밋** `0e189e8838c5f62cc8a805a2a75b0a00f546415a`: `git merge --no-ff 39e943d88b40587c7a58a63bd51071cc1f7a059a`. 부모는 `41d55e6`과 `39e943d`. 메시지는 `S2-N12: S2-N12(39e943d)를 main(41d55e6)과 합침`과 귀속 줄이다.
  - 충돌은 `docs/interfaces/hbs_record.md` 한 파일, 두 자리였다. 두 쪽의 뜻을 모두 지켜 풀었다. 한쪽을 버린 곳은 없다.
    - 2절 끝: main(S2-N11)의 `FoldError` 항목(골격을 없앤 글)과 이 가지의 `LineValue`·`LineQuantity` 항목("세 갈래와 두 갈래")을 둘 다 두었다.
    - 4.5절: main의 `Value::Unit` 줄(`as: "unit"`의 철자)과 이 가지의 "기록 쪽 값" 줄(갈래 셋)을 둘 다 두었다.
  - 나머지(`hbs_cli/src/text.rs`, `hbs_cli.md` 포함)는 git이 충돌 없이 합쳤다.
- **수정 커밋** `114d3bd777872522423879ed8f7d06b6744ee49e`: 아래 전부. 핵심 gate PASS인 트리 그대로다. 작업 트리는 깨끗하다.
- **실수 하나와 되돌림(보고한다)**. 충돌을 풀려고 처음 쓴 PowerShell 한 줄이 .NET의 `[System.IO.File]`에 상대 경로를 주었다. 그 프로세스의 현재 폴더가 주 체크아웃 `D:\hbstudio`여서, 주 체크아웃의 `docs/interfaces/hbs_record.md`를 읽어 고쳐 썼다(AGENTS.md 7절 위반).
  - 곧바로 `git diff`로 그 변경이 그 한 줄이 낸 것뿐임을 보았다. 그 파일 하나를 `git restore`로 커밋된 내용으로 되돌렸다.
  - 주 체크아웃은 다시 깨끗하다: `git status`가 비었고 HEAD는 `41d55e6` 그대로다. 커밋, 가지, 색인은 건드리지 않았다.
  - 그 뒤의 모든 쓰기는 worktree 안의 절대 경로로 했다.

**결함과 계약의 문제마다 한 일**

- **F1(주요) 고침**: `hbs_wire.md`의 "이 판" 글.
  - 4절 "받은 인자"를 이 판의 `arg_from_wire`로 다시 썼다. `as`를 먼저 보고, 인자의 `value`는 JSON 문자열이거나 `as`가 있는 인자의 JSON 참거짓이다. `Bool` 인자는 `{"value":true,"as":"bool"}`을 받고, `as` 없는 인자는 `NotOfType`이다. S2-N12 전의 답은 지난 판의 것으로 적었다. 받은 이스케이프와 `raw`의 글(`\u0031x`의 예)은 그대로다.
  - 16절의 9, 10, 25, 36, 37행: 그 행이 정한 지난 판의 읽기와 지금의 읽기를 함께 적었다.
  - 근거 칸 두 곳: 43행은 "12절의 표가 … 두었다(S2-N12가 채워 그 행은 표에서 빠졌다)", 37행은 "그때의 8절 '계약 29c의 타입'. 지금의 항목 이름은 '계약 29c의 줄과 멤버'"다.
  - 18.1~18.3절: `ValueKind`의 일곱 철자, "아직 쓰지 않음", 일곱이 된 표를 그때의 글로 적고 지금(여덟, 쓴다)을 덧붙였다.
- **F2(주요) 고침**: `crates/hbs_wire/src/line_write.rs`의 `resource`. `path`가 빈 글이면 `Unencodable`(`path: an empty text in place of none`)이다. 읽기는 그 줄을 빈 값으로 쓴 `?` 멤버의 `WrongType { field: "path" }`로 거절하므로, 쓴 줄이 다시 읽히지 않았다. `hbs_wire.md` 8절 "쓰지 않는 것"에 더했다.
- **F3(경미) 고침**: `crates/hbs_wire/src/ratings.rs`. 같은 `kind`를 원소를 하나 읽을 때마다 본다. 그래서 둘째 원소를 읽은 자리에서, 그 뒤의 원소를 읽기 전에 `DuplicateKey`다. 16절의 47을 그렇게 적었다.
- **F4(경미) 고침**: `tests/bundle_b`의 `an_argument_value_is_a_json_string_or_a_bool_with_as`와 `src/device.rs`의 `arg_from_wire` 주석.
  - 요청은 다시 base의 바이트 `"\u0032\/\u00e9\u001F"`다. 시험은 받은 글이 그 바이트 그대로이고 다시 쓰면 받은 요청인지를 본다.
  - 주석은 다시 `"\u0031x"`와 `"1x"`를 견준다.
  - **원인(보이는 것)**: 도구 호출의 매개변수에 쓴 `\uXXXX`(인쇄되는 글자의 것)가 파일에 쓰이는 길에서 그 글자로 풀리는 일이 이 회차에서도 두 번 났다(`device.rs`와 `bundle_b`를 Edit 도구로 고칠 때. 이 보고의 몇 줄은 풀리지 않았다). 첫 실행의 네 줄도 같은 길로 풀린 것으로 보인다. 그래서 이 회차는 그 줄들을 PowerShell에서 역빗금을 문자 코드(`[char]92`)로 지어 썼고, 쓴 뒤 `git diff`로 base의 바이트와 같은지 보았다.
  - 같은 일이 다시 나면 시험이 잡도록 요청이 ASCII인지 먼저 본다(`assert!(request.is_ascii())`).
  - base와 견주어 diff 전체에서 `\uXXXX`를 지닌 채 지워진 줄은 이 넷뿐이었고, 넷 다 되돌렸다. 22.2절의 "바꾼 것은 이것뿐이다"가 다시 선다.
- **F5(경미) 고침**: `hbs_record.md` 19.2절의 "바이트"와 19.3절의 9가 이 판의 바이트를 말한다: 이 판은 진단 데이터를 지닌 `refused` 줄을 쓰고 읽고, 그런 실행의 기록은 덧붙는다. 지난 판의 거절은 지난 판의 것으로 적었다.
- **F6(경미) 고침**: 시험이 없던 읽기 둘.
  - (a) 16절의 51: 새 시험 `widened::a_place_that_was_not_read_has_the_state_not_read_only`.
  - (b) 16절의 56의 끝 문장: `record_answers::every_refusal_of_the_stage_two_guard_is_written_in_its_members_and_read_back`에 영역의 사례 둘(`first`에 제품 표가 가진 `V`, `last`에 표에 없는 `rpm`의 단위 값, 둘 다 `WrongType { field: "as" }`).
- **F7(경미) 고침**: 시험이 하지 않는 일을 적은 글 셋.
  - `stage_two_transcripts::bodies::the_ratings_of_every_open_reply_are_read_with_the_unit_table_of_the_run`: 주석이 말한 변이를 잡게 시험을 넓혔다. 읽은 정격을 파일의 원소(일반 JSON으로 읽은 `kind`, `min`, `max`의 글과 기호)와 하나씩, 같은 차례로 견주고, 양마다 표가 그 기호에 준 단위인지 본다. 주석은 잡는 변이를 그대로 적는다.
  - `stage_two_lines::the_pack_unit_quantities_of_the_variants_are_kept_as_written`: fixture가 아니라 `TEXT_VARIANTS_B`의 줄을 코덱으로(제품 표로) 읽어 손으로 쓴 값과 견준다. 주석은 코덱의 변이를 적는다.
  - `hbs_wire.md` 20.7절: 본문의 `as: "unit"` 바이트를 손으로 쓰는 자리가 실제로 있게 새 시험 `bundle_b::a_unit_value_is_spelled_with_as_unit_in_args_values_and_data`를 더했고, 20.7절이 그 이름과 `tests/line_values/`(기록 줄)를 적는다.
- **C1 고침**: `hbs_wire.md` 17.5절과 8.1절의 W-1 문장이 예외(W-2 (a)의 넘김)를 22.2절의 목록으로 가리킨다. 1단계 기준 파일에는 그런 값이 없어 동결 바이트가 그대로라는 것도 적었다. 22.2절 머리와 18.1절도 같은 말을 한다.
- **C2 고침**(본문대로): `hbs_record.md` 18.1절의 `read` 행, 4.6절, 18.5절의 3행, `hbs_wire.md` 16절의 48(행과 근거), 8절 "동작 줄의 결과". 거부된 읽기는 거부된 동작과 같은 `error`와 그 멤버를 지니고, `effect_refused`이면 `detail` {`kind`}다. `ReadEvent::detail`은 `None`이다. 코드는 바꾸지 않았다. 손으로 쓴 바이트의 시험을 더했다(아래).
- **C3 고침**: `crates/hbs_simhost/src/text.rs`의 `ValueFault::UnitUnknown` 갈래의 글만 바꿨다: `unit {symbol} is not one of the session's units for the declared type`. 차원을 말하지 않는다.
  - `value_fault`는 오류만 받고 선언된 타입을 모른다. 그것을 넘기는 `src/session.rs`는 범위 밖이다. 그래서 양과 단위 값의 두 경우에 함께 참인 글 하나로 했다. 그 사정을 함수 주석에 적었다.
  - 새 단위 시험 `an_unknown_unit_names_its_symbol_and_no_dimension`.
- **C4 고침**: 범위 밖 문서의 "이 판" 글.
  - `hbs_record.md`: 4.2절 끝(244행 근처), 12절(584행 근처), 15절의 "이 단계에 없는 것"(649행 근처), 17절의 "이 단계에 없는 것"(893행 근처), 18.3절(922행 근처).
  - `hbs_run_store.md` 14.1절의 셋째 항목: 이 판은 `units`가 있는 머리를 쓰고 읽고, 표에 없는 기호의 값은 쓴 그대로 지닌다(`UnknownUnit`, `UnknownUnitValue`). 지난 판은 지난 판의 것으로 적었다.
  - `hbs_cli.md` 6.1절의 8: 이 판에서 데이터를 지닌 `refused` 줄은 덧붙는다. 지난 판의 `Store` 실패는 지난 판의 것으로 적었다.
- **같은 꼴로 더 고친 곳**(목록 밖, 확인을 바란다). 같은 문서에서 이 판을 거짓으로 말하던 글이다.
  - `hbs_record.md`: 4.5절의 `Value::Unit` 줄(병합 뒤 "그 전까지 … 쓰지 않는다"가 바로 아래 "단위 값" 항목과 어긋났다. 검토의 "확인하지 못한 것"이 짚은 줄이다), 10절 표의 진단 데이터 행, 19.1절의 둘(그 회차의 하류 맞춤, 바뀐 시험 이름 `the_data_of_a_refusing_diagnostic_is_s2_n12s`).
  - `hbs_run_store.md` 13절의 13행: 지난 판에는 보이지 않던 규칙이 이제 공개 표면으로 보이고, 옛 시험 이름이 바뀌었다는 것.
  - `hbs_wire.md`에 22.5절을 새로 두어 이 회차가 한 것을 적었다(결정 17절).

**새 시험과 잡는 변이**

| 시험 | 잡는 변이 |
|---|---|
| `bundle_b::what_a_ratings_content_does_not_hold_is_named`의 새 사례(같은 `kind` 둘 뒤에 `max`가 없는 원소) | 같은 `kind`를 원소를 모두 읽은 뒤에 보는 읽기(뒤 원소의 `Missing { field: "max" }`가 먼저 난다) |
| `bundle_b::an_argument_value_is_a_json_string_or_a_bool_with_as`(되돌린 바이트와 ASCII 단언) | 인쇄되는 글자의 `\uXXXX`를 그 글자로 풀어 지니는 `ArgValue` 읽기, 그 바이트를 잃은 시험 글 |
| `bundle_b::a_unit_value_is_spelled_with_as_unit_in_args_values_and_data`(새) | 단위 값을 `unit` 멤버로, `as` 없이, 다른 종류로, 다른 글로 쓰는 쓰기, 세 자리 가운데 하나가 다른 철자, 다른 단위로 읽는 읽기 |
| `widened::a_member_a_new_line_kind_leaves_out_is_neither_written_nor_read`의 새 사례(빈 `path`의 쓰기와 손으로 쓴 `"path":""`의 읽기) | 빈 `path`를 쓰는 쓰기(저장소가 덧붙이고 다시 읽지 못하는 줄) |
| `widened::a_place_that_was_not_read_has_the_state_not_read_only`(새) | `not_read`가 아닌 `state`의 자리를 `PackItem::NotRead`로 읽는 읽기(16절 51의 검사를 뺀 변이), `state` 없는 자리, 표 밖의 `place` |
| `record_answers::every_refusal_of_the_stage_two_guard_is_written_in_its_members_and_read_back`의 새 사례 둘 | 영역의 단위 값을 표에 있으면 `as`, 없으면 `value`로 거절하는 읽기(첫 실행의 답), 그 반대 |
| `record_answers::a_refused_read_is_read_and_written_with_its_refusal`의 새 사례(`effect_refused` 읽기 줄) | 거부된 읽기에서 효과 등급의 `detail`을 빼고 쓰거나 받지 않는 코덱 |
| `stage_two_transcripts::bodies::the_ratings_of_every_open_reply_are_read_with_the_unit_table_of_the_run`(넓힘) | 정격 하나를 버리거나, 수·기호·`kind`를 다르게 읽거나, `min`과 `max`를 바꾸거나, 그 기호의 표 단위가 아닌 단위로 읽는 `ratings_from_wire` |
| `stage_two_lines::the_pack_unit_quantities_of_the_variants_are_kept_as_written`(코덱으로 읽음) | 쓴 그대로 지닌 양을 인자나 거부 항목의 자리에서 낱말, 다른 기호, 다른 수로 읽거나 거절하는 읽기 |
| `hbs_simhost` `text::tests::an_unknown_unit_names_its_symbol_and_no_dimension`(새) | 차원을 말하는 `UnitUnknown`의 글(차원이 없는 `Unit` 인자의 거부) |

- **변이 시험**: 변이 아홉을 넣고 저마다 그 시험이 실패하는 것을 보고 되돌렸다(모두 잡혔다). 같은 `kind`를 늦게 봄, 빈 `path`의 쓰기, 자리의 `state` 검사 뺌, 영역의 단위 값 두 갈래(표에 없는 기호, 표에 있는 기호), 거부된 읽기의 효과 `detail` 뺌, 정격 하나 버림, 정격의 수 바꿈(`30` → `30.0`), 쓴 그대로의 기호 바꿈(`rpm` → `RPM`). 도구, 백업, 로그는 `D:\hbstudio-wt\n3\target\mut44\`에 있고 커밋하지 않았다. 도구의 요약 칸은 `cargo.ps1`이 출력을 호스트에 써서 잘못 읽었다. 판정은 실행마다의 출력(`FAILED`와 기대한 단언)으로 했다.
- **돌린 것**: `cargo test -p hbs_wire` 172 통과. 핵심 gate의 `tests` 단계가 범위의 하류(`hbs_run_store`, `hbs_simhost`, `hbs_cli`, `hbs_record`, `hbs_engine`)를 모두 돌렸고 통과했다.

### 본문

- **커밋**: `dbbeab7cae072b81cb62f8ccfa220bd31d5d7cb2`. 메시지는 `S2-N12: 물결 3b, hbs_wire (묶음 B와 기록 부분 B의 읽기와 쓰기)`이고 귀속 줄로 끝난다. 이 행은 커밋 하나다. 작업 트리는 깨끗하다.
- **상태**: 본문, 시험, 문서는 끝났다. 막힌 것은 둘이고 둘 다 범위 밖의 파일이다(리드에게 요청 1, 2).
  - 핵심 gate는 `tests` 단계에서 실패한다. 원인은 `hbs_run_store`의 시험 하나뿐이다.
  - 크레이트에 `NotInThisStage`의 두 갈래가 남았다. 어느 함수도 그 갈래를 돌려주지 않는다.

**한 일: `crates/hbs_wire/src`**

- **묶음 B 본문 일곱의 `encode`, `decode`** (`bodies.rs`): `Subscribe`, `Subscribed`, `Mark`, `Marked`, `Credit`, `Event`, `Log`.
  - 멤버 차례는 17.1절대로 쓴다.
  - 5절의 규칙을 지킨다: 같은 키, 없는 멤버, 모르는 멤버는 경로로 적는다. `clock`, `origin`, `level`, `as`의 모르는 철자는 `Known::Unrecognized`다.
  - `EVENT_ITEMS_MAX`를 넘으면 읽기는 `WrongType { field: "items" }`, 쓰기는 `Unencodable`이다.
  - `through_ns`와 `clock`은 함께 있다.
- **값의 `as`를 세 자리에서 쓰고 읽는다.** 새 모듈 `value.rs`가 철자를 하나로 준다.
  - 쓰기는 `spell` 하나, 읽기는 종류마다 `of_kind` 하나다. 다른 것은 수의 문법뿐이다: 기록 줄은 표준 글, 장비 쪽은 `Decimal::parse`.
  - `ArgValue`, `ValueOut`, `DataValue`의 `kind`를 `as`로 쓰고 읽는다.
  - `value_to_wire`, `value_out_to_wire`, `data_to_wire`가 `kind`를 짓는다.
  - 참거짓 인자는 `{"value":true,"as":"bool"}`이다.
- **`ValueKind::Unit`(`unit`)을 더했다**(결정 31절의 10). `Value::Unit`은 세 자리 모두에서 `{"value":"<기호>","as":"unit"}`이다.
- **`value_from_wire`, `arg_from_wire`, `data_from_wire`**:
  - `as`를 먼저 본다. 그 종류가 선언된 타입의 종류여야 하고 `unit`이 없어야 한다.
  - `as`가 없는 묶음 A의 값은 1단계 그대로 읽는다.
  - `data`에서 양도 낱말도 아닌 값에 `as`가 없으면 `NotOfType`이다(결정 23절의 1).
- **`ratings_from_wire`, `ratings_to_wire`** (새 모듈 `ratings.rs`): 결정 25절(F32)의 꼴이다.
  - 꼴은 `{"items":[{kind, min?, max}]}`이고 정격이 없으면 `{}`다.
  - 빈 `items`와 같은 `kind` 둘은 거절한다.
  - 모르는 멤버는 경로로 적는다.
- **기록 줄**: `line_write.rs`와 `line_read.rs`는 다시 썼다.
  - 계약 29c의 줄 다섯: `subscribe`, `mark`, `event`, `let`, `resource`.
  - 머리의 `packs`, `units`(거르지 않고 쓴 그대로), `selection`, `images`.
  - 제목 없는 `enter`와 `iter`, `leave`의 `reason`, 동작의 `release`, 읽기의 `args`.
  - `wait`의 `until`과 없는 `late`, 판정의 `hold`, `through`, `notes`.
  - 행 j0의 꼴: 거부된 읽기, `refusals`, `nothing`, 둘째 묶음의 거부 다섯.
  - 수정 회차의 것: `through_raw`(C10), `refused` 진단의 `profile`·`safe_order`·`file`(C3), `outside_region`의 주소 값(F32), `read_refused`.
  - 값: `as`가 붙는 여덟 종류와, 표에 없는 기호의 `UnknownUnit`. 읽기는 쓴 그대로이고, 쓰기는 F19의 둘(빈 기호, 쓰는 표가 가진 기호)을 `Unencodable`로 거절한다.
- **`encode_units`, `decode_units`** (`record.rs`): 머리의 `units` 멤버와 같은 코드(`unit_decl`)로 쓰고 읽는다.
- **`json.rs`**: 뿌리가 배열인 글의 읽기(`read_value`), 뿌리 배열의 쓰기(`array`), 홀로 읽는 객체(`Fields::of`)를 더했다.

**한 일: 시험(`crates/hbs_wire/tests`)과 문서**

- **새 시험**:
  - `stage_two_lines/`: 2단계 기준 기록 여덟, 첨부, 원문 항목, 기록 부분 B의 `variants.lines`를 typed fixture와 줄마다 양쪽으로 견준다.
  - `stage_two_transcripts/bodies.rs`: 2단계 대화록 여덟, `a_<id>` 여덟, 묶음 B `variants.lines`의 모든 본문을 읽고 다시 쓴다. 열기 답의 `ratings`와 가림도 본다.
  - `reissues/`: `a_<id>` 기록 아홉의 codec 시험을 더했다.
  - `generated/stage_two.rs`: 고정 씨앗의 속성 시험이다.
  - `pin/`: 2단계 기준 파일의 판 줄과 묶음 B의 다섯 메서드 철자.
- **골격 시험을 본문 시험으로 바꿨다**: `bundle_b/`, `line_values/`, `widened/`, `record_answers/`. 넘어온 것의 사례마다 손으로 쓴 바이트가 있다.
- **W-2 (a)의 넘김으로 기대를 바꾼 1단계 시험**: 아래 "계획과 달라진 곳"의 3.
- **`docs/interfaces/hbs_wire.md`**:
  - 고친 절: 1절, 2절의 표면, 4절, 4.1절, 8절, 8.1절, 10절, 12절의 표.
  - 16절: 27~29행을 고치고, 이 꾸러미의 읽기를 새 39~55행으로 적었다.
  - 상태 글을 맞춘 절: 17.3, 17.6, 17.8, 18.2, 18.4, 19.1~19.4, 20.7, 20.10, 21.3.
  - 새 22절: 이 꾸러미가 채운 것, 바꾼 시험, 시험, 남은 것. 결정 17절대로 없앤 골격과 고른 읽기를 적었다.
- **변이 시험**: 변이 스물을 넣고, 저마다 하나 이상의 시험이 잡는 것을 보고 되돌렸다. 목록은 `hbs_wire.md` 22.3절에 있다. 도구와 백업은 커밋하지 않았고 `D:\hbstudio-wt\n3\target\n12\` 아래에 있다.

**넘어온 것을 닫은 자리**

| 넘어온 것 | 닫은 곳 |
|---|---|
| 결정 23절의 1 | `device.rs`의 `checked`(`Place::Data`). 시험: `bundle_b::a_data_value_has_as_unless_it_is_a_quantity_or_a_word`, `values::a_value_with_as_is_read_as_its_kind_and_one_without_as_by_its_type` |
| 결정 23절의 3과 31절의 11: `Volt`·`v`·`mV2`, 머리의 `units`를 거르지 않음, `line_values`의 거절 시험 | `line_read.rs`의 `quantity_of`. 시험: `lines::a_value_is_a_quantity_of_the_product_table_or_a_word`(빈 기호의 답은 그대로), `line_values::the_headers_units_are_read_as_written_and_a_refused_one_keeps_its_values_as_written`, `line_values/` 전체 |
| 결정 31절의 10: `as: "unit"`, 16절 28행 | `ValueKind::Unit`, `value.rs`. 시험: `line_values::a_value_with_as_is_written_in_the_spelling_of_its_kind_and_read_back`(손으로 쓴 `unit` 줄), `bundle_b::every_kind_of_value_is_spelled_once_and_read_back_by_its_type`. 16절 28행을 고쳤다 |
| 결정 25절(F32): `ratings` | `ratings.rs`. 시험: `bundle_b::the_ratings_of_an_endpoint_are_read_and_written_in_the_element_form`, `bundle_b::what_a_ratings_content_does_not_hold_is_named`, `stage_two_transcripts::bodies::the_ratings_of_every_open_reply_are_read_with_the_unit_table_of_the_run` |
| S2-C2 행 e2의 요청 5 | 시험: `bundle_b::a_header_with_pack_units_gives_a_table_that_holds_them`, `stage_two_lines::a_unit_the_header_declares_is_read_without_a_registry_and_an_undeclared_one_keeps_its_text`, `generated::stage_two::every_generated_value_is_spelled_and_read_back_as_itself_in_the_three_places`, `bundle_b::a_value_with_as_is_read_and_written_in_values_and_args` |
| S2-C3 행 j1의 요청 7 | 시험: `stage_two_lines::every_record_part_b_variant_is_its_typed_fixture_line_for_line`, `stage_two_lines::every_stage_two_reference_record_is_its_typed_fixture_line_for_line`(`demo_fan_limit`을 머리의 표로), `line_values::a_value_with_as_is_written_in_the_spelling_of_its_kind_and_read_back` |
| S2-C3 수정 회차: C10, C3, F19, F32, `read_refused` | 변형 줄 `n` 54, 55, 56이 바이트로 왕복한다. 시험: `widened::a_line_kind_contract_29c_added_is_written_and_read_back`, `record_answers::the_data_of_a_refusing_diagnostic_is_written_after_its_note_and_read_back`, `line_values::a_kept_quantity_that_would_not_read_back_as_itself_is_not_written`, `record_answers::every_refusal_of_the_stage_two_guard_is_written_in_its_members_and_read_back` |
| 결정 34절의 12 | **못 했다**(리드에게 요청 1) |

**계획과 달라진 곳과 이유**

1. **`NotInThisStage` 두 갈래를 남겼다.**
   - 갈래를 없애면 범위 밖의 두 파일이 컴파일되지 않는다:
     - `crates/hbs_cli/src/why.rs`: `WireError`의 `match`.
     - `crates/hbs_simhost/src/text.rs`: `ValueFault`와 `WireError`의 `match`.
   - 결정 34절의 12는 `hbs_cli/src/text.rs`만 들었다.
   - 그래서 `text.rs`의 갈래와 그 단위 시험, `hbs_cli.md` 8.3절의 행도 그대로 남았다. 이 꾸러미는 `hbs_cli`의 파일을 고치지 않았다.
   - 두 갈래의 문서 주석이 이 사정을 적는다.
2. **`hbs_run_store`의 시험 하나가 실패한다.**
   - 시험은 `crates/hbs_run_store/tests/append/mod.rs`의 `a_refused_header_gives_no_unit_table_to_the_lines_after_it`다. "이 판은 `units`가 있는 머리를 거절한다"를 박아 두었다. 그 주석은 "hbs_wire writes units from S2-N12"다.
   - 머리의 `units`를 쓰는 것은 이 꾸러미의 본문이다. `demo_fan`과 `demo_fan_limit`의 머리가 그것을 지니고 같은 바이트로 왕복해야 한다.
   - 그 파일은 범위의 `path`가 아니다. `crate hbs_run_store`는 시험 대상으로만 들어 있다.
   - 나머지 시험은 `--no-fail-fast`로 모두 돌려 통과를 확인했다:

     | 크레이트 | 통과 |
     |---|---|
     | `hbs_cli` | 53 + 2 + 96, 모두 |
     | `hbs_simhost` | 2 + 31, 모두 |
     | `hbs_run_store` | 1 + 31/32 (위의 하나만 실패) |
     | `hbs_wire` | 167, 모두 |
3. **W-2 (a)의 넘김으로 바꾼 1단계 시험의 기대.** 넘겨받은 것은 지시의 `Volt`·`v`·`mV2` 하나다. 본문이 답을 바꾸는 나머지도 같은 꼴로 바꿨다(`hbs_wire.md` 22.2절).
   - `lines::a_value_is_a_quantity_of_the_product_table_or_a_word`: 지시대로 바꿨다.
   - `lines::an_int_bool_or_text_value_and_a_unit_outside_the_product_table_are_not_written`:
     - 이제 `Int`·`Bool`·`Text` 값을 `as`와 함께 쓴다(부록 C 3.3.2절).
     - 옛 이름이 거짓이 되어 `an_int_bool_or_text_value_is_written_with_as_and_a_unit_outside_the_table_is_not`로 바꿨다.
     - 위조한 단위의 거절은 그대로다.
   - `lines::a_read_has_values_only_when_it_ended_done`의 마지막 단언 하나: `refused` 읽기 줄의 답이 `WrongType { field: "outcome" }`에서 `WrongType { field: "t" }`로 바뀌었다. 거부된 읽기는 이제 줄이고 시각이 없다.
   - `values::an_argument_is_sent_in_its_standard_spelling`과 `values::every_kind_of_value_is_answered_and_read_back_as_itself`: 정수와 글이 `as`를 단다. 참거짓 인자는 `Unencodable`에서 `{"value":true,"as":"bool"}`이 되었다.
   - `stage_two_transcripts/variants.rs`(행 j2의 자기 시험): `ValueKind::ALL`이 여덟이 되어, 기준 파일이 지닌 일곱(`unit` 밖)을 찾게 했다. 기준 파일은 고치지 않았다.
4. **표면의 바뀜(W-3)**: `ValueKind::Unit`이 생겨 `ALL`이 여덟이다. 하류에 이 열거를 `match`하는 곳은 없다.
5. **`hbs_record.md` 14절 39행**: 지시대로 S2-N11의 몫이라 고치지 않았다.

### 본문 2

- **커밋**: `39e943d88b40587c7a58a63bd51071cc1f7a059a`. 같은 가지에 `dbbeab7` 위로 더한 커밋 하나다. 메시지는 `S2-N12: 물결 3b, hbs_wire 이어서 (골격 갈래 둘 없앰, 저장소 시험의 넘김, 표에 없는 단위 기호의 값)`이고 귀속 줄로 끝난다. 작업 트리는 깨끗하다. 핵심 gate PASS.
- **근거**: 범위를 넓힌 결정 42절의 S2-N12 1~2.

**한 일**

1. **골격 갈래 둘을 없앴다**(결정 34절의 12, 42절의 1).
   - `WireError::NotInThisStage`(`crates/hbs_wire/src/common.rs`), `ValueFault::NotInThisStage`(`crates/hbs_wire/src/device.rs`).
   - 하류에서 지운 것은 그 갈래의 줄과 그 주석뿐이다:
     - `crates/hbs_cli/src/why.rs`의 `Why::unencodable`.
     - `crates/hbs_cli/src/text.rs`의 `line_fault`.
     - `crates/hbs_simhost/src/text.rs`의 `value_fault`, `wire_error`.
   - `hbs_cli/src/text.rs`의 단위 시험 `the_stage_stubs_of_contract_29_say_not_in_this_stage`에서 `WireError::NotInThisStage`의 단언 하나를 지웠다. `StoreError::NotInThisStage`의 단언은 S2-N13의 것이라 그대로다.
   - `hbs_cli.md` 8.3절에서 `Store(Line)` 행의 `NotInThisStage` → `쓸 수 없음(이 단계에 없음)`을 지웠다. 그 행의 나머지는 그대로다.
   - 이제 `crates/hbs_wire`에 `NotInThisStage`가 없다. gate의 표지 수는 113에서 106이 되었다.
2. **저장소 시험을 표면의 규칙으로 바꿨다**(W-2 (a)의 넘김, 결정 42절의 1).
   - 옛 시험은 `crates/hbs_run_store/tests/append/mod.rs`의 `a_refused_header_gives_no_unit_table_to_the_lines_after_it`다. 새 이름은 `the_header_line_has_the_product_table_and_the_lines_after_it_that_headers_table`다.
   - **근거**: 옛 시험은 "이 판은 `units`가 있는 머리를 거절한다"에 기대어 거부된 머리가 표를 주지 않는 것만 보았다. S2-N12가 머리의 `units`를 쓰고 읽으므로 그 전제가 거짓이 되었다.
     - 규칙(`hbs_run_store.md` 5절의 4, 6절의 5, `hbs_wire.md` 16절의 30)은 이제 공개 표면으로 보인다.
     - 그래서 시험이 그 규칙을 표면에서 본다. 옛 시험이 지키던 것(거부된 머리는 표를 주지 않는다)도 같이 본다.
   - 시험이 보는 것:
     - 머리 앞의 줄은 제품 표다. 팩 단위 `rpm`의 양을 쓴 동작은 `Line { number: 1, Unencodable }`이다.
     - 다른 원천의 머리는 `SourceMismatch`다. 그 뒤의 같은 동작은 여전히 거절되고 파일은 비어 있다.
     - 첫 머리(`rpm` 선언) 뒤의 동작은 그 머리의 표로 쓰인다.
     - 둘째 머리(`krpm` 선언)는 표를 바꾸지 않는다. `krpm`의 동작은 `Line { number: 4 }`로 거절되고, `rpm`의 동작은 쓰인다.
     - `read_run`이 네 줄을 같은 사건으로 읽는다.
   - **보이지 않는 것**: 머리 줄 자신을 어느 표로 쓰는지는 보이지 않는다. 머리에는 양이 없어서다. 시험의 주석에 그렇게 적었다. 그 몫은 `src/units.rs`의 단위 시험이 그대로 진다.
3. **표에 없는 기호의 단위 값**(결정 42절의 2, 계약 29c의 작은 바뀜).
   - `crates/hbs_record/src/value.rs`: 새 갈래 `LineValue::UnknownUnitValue { symbol: String }`. `known()`은 이 갈래에 `None`이다.
   - 읽기(`crates/hbs_wire/src/line_read.rs`의 `value_with_as`):
     - `as` `unit`이고 기호가 표에 없으면, 빈 글이 아닌 기호를 그대로 지닌다.
     - 빈 기호와 문자열이 아닌 `value`는 `WrongType { field: "value" }`다.
   - 쓰기(`crates/hbs_wire/src/line_write.rs`의 `unknown_unit_value`):
     - `{"value":"<기호>","as":"unit"}`로 쓴다.
     - 다시 읽어 같은 값이 되지 않는 둘은 `Unencodable`이다: 빈 기호와, 쓰는 표가 가진 기호. 양의 `UnknownUnit`과 같은 규칙(F19)이다.
   - 문서:
     - `hbs_record.md`: 4.5절(값의 갈래 셋, 새 항목 "단위 값", "이 판"), 19.5절(새 절).
     - `hbs_wire.md`: 2절, 8절의 "값."과 "쓰지 않는 것", 8.1절의 "표에 없는 기호", 16절의 44(고침)와 56(새 행), 18.2절, 22절.
   - **같은 바이트의 시험**(`crates/hbs_wire/tests/line_values/`):
     - `a_unit_value_the_table_does_not_hold_is_read_as_kept_and_written_back_as_its_bytes`: 손으로 쓴 줄 넷이다. 제품 표의 `rpm`과 `r/min`, 데모 표의 `x y`는 쓴 그대로 지니고, 데모 표의 `rpm`은 그 단위로 읽는다. 넷 다 같은 바이트로 다시 쓰인다.
     - `a_unit_value_whose_unit_the_table_does_not_hold_is_written_as_kept_in_every_value_place`: 값이 서는 자리 모두에서 쓰고 같은 값으로 읽는다. 양만 서는 두 자리에는 그 값이 없음을 확인한다.
     - `a_kept_unit_value_that_would_not_read_back_as_itself_is_not_written`: 빈 기호와 `V`를 거절한다.
     - 생성기(`tests/generated/stage_two.rs`)가 값 자리에 이 갈래를 낸다.
     - `hbs_record`의 `tests/line_values/`: `known()`이 `None`이고, 그 값이 든 `pass`가 `result_pass()`로 접힌다.
   - **변이 시험**: 변이 다섯을 넣고, 저마다 새 시험 하나 이상이 잡는 것을 보고 되돌렸다.
     - 읽기의 빈 기호 조건을 뒤집음: 세 시험이 잡았다.
     - 쓰기의 "표가 가진 기호" 거절을 뺌, 쓰기의 빈 기호 거절을 뺌: 각각 거절 시험이 잡았다.
     - 저장소의 "첫 머리만": 모든 머리가 표를 줌. 거부된 머리도 표를 줌(`passed`를 원천 검사 앞에 둠). 둘 다 새 저장소 시험이 잡았다.
     - 도구와 로그는 `D:\hbstudio-wt\n3\target\n12\mut2\`에 있다. 저장소의 `src`는 범위 밖이라 시험 중에만 바꾸고 되돌렸다. 커밋에는 없다.

**계획과 달라진 곳과 이유**

1. **`hbs_record.md` 2절도 고쳤다.** 결정 42절은 4.5절과 19절만 들었다. 다음 둘이 거짓이 되어 함께 고쳤다:
   - 표면의 `pub enum LineValue` 줄에 새 갈래를 넣었다.
   - 2절 끝의 "`LineValue`와 `LineQuantity`… 두 갈래가 … 전부다"를 "`LineValue`의 세 갈래와 `LineQuantity`의 두 갈래"로 고쳤다.
2. **`hbs_record`의 시험 `tests/stage_two_records/`의 `value_kind`에 갈래 줄 하나를 더했다.** 그 `match`는 컴파일되려면 새 갈래가 있어야 한다.
   - 결정 42절은 "`LineValue` is matched only in `hbs_wire`"라 했으나, 시험 코드에 갈래마다 `match`하는 곳이 이 하나 더 있었다.
   - 그 경로(`crates/hbs_record/tests/**`)는 범위 안이다.
3. **주소 자리의 답을 하나로 맞췄다**(16절의 56).
   - 대상은 영역의 `first`, `last`에 선 `as` `unit` 값이다.
   - 첫 실행은 표에 있는 기호면 `WrongType { field: "as" }`, 없는 기호면 `WrongType { field: "value" }`였다.
   - 이제 둘 다 `as`다. 종류가 틀린 값의 답이다. 이 답을 박아 둔 시험은 없었다.
4. **첫 실행의 내 시험 하나를 바꿨다.** `line_values::a_value_with_as_is_read_in_its_standard_spelling_only`가 박아 둔 사례가 대상이다.
   - 그 사례는 제품 표의 `{"value":"rpm","as":"unit"}` → `WrongType { field: "value" }`였다.
   - 새 갈래로 그 답이 거짓이 되어 사례를 뺐다. 대신 빈 기호와 `true`의 사례를 더했다.

## 수용 기준별 근거

1. **부록 C 3.2.4**:
   - `stage_two_transcripts::bodies::every_stage_two_session_body_is_read_and_written_back_to_the_same_bytes`: 같은 바이트에서 빠지는 줄은 `stream_faults` 44줄 하나다. 그 줄은 모르는 멤버 `items.0.note`를 적는지 본다.
   - `every_bundle_b_variant_is_read_and_written_back_but_the_three_with_unknown_members`: 40줄. 34·35·41줄은 모르는 멤버의 경로를 본다.
   - `every_reissued_session_body_is_read_and_written_back_to_the_same_bytes`: `a_<id>` 여덟.
   - `variant_bodies_read_into_their_hand_written_values`, `the_transcript_mask_leaves_every_stage_two_line_as_it_is`.
   - 1단계 대화록의 시험은 그대로 통과한다.
2. **부록 C 3.3.6의 전송 부분**:
   - `stage_two_lines::every_stage_two_reference_record_is_its_typed_fixture_line_for_line`: 2단계 기록 여덟을 각 머리의 표로 읽는다.
   - 첨부, 원문 항목, 기록 부분 B의 `variants.lines`: `stage_two_lines/`의 나머지 시험.
   - `reissues::every_reissued_record_line_is_read_and_written_back_by_the_codec`: `a_<id>` 기록 아홉.
   - 머리가 선언한 단위를 레지스트리 없이 읽는 것, 선언하지 않은 기호를 그 글로 지니는 것: `a_unit_the_header_declares_is_read_without_a_registry_and_an_undeclared_one_keeps_its_text`, `line_values::a_quantity_whose_unit_the_table_does_not_hold_is_written_as_kept_in_every_place`.
   - 1단계 기록의 시험은 그대로 통과한다.
3. **넘어온 것의 사례마다 시험**: 위 "넘어온 것을 닫은 자리"의 표에 있다.
4. **`NotInThisStage`, 하류, gate**: 본문 2에서 섰다.
   - `crates/hbs_wire`에 `NotInThisStage`가 없다(두 갈래를 없앴다).
   - 범위의 하류 크레이트 시험이 모두 통과한다: `hbs_run_store`, `hbs_simhost`, `hbs_cli`, `hbs_record`, `hbs_engine`. gate의 `tests` 단계가 돌렸다.
   - 핵심 gate PASS(아래).
   - 첫 실행(`dbbeab7`)에서는 두 갈래가 남았고 `hbs_run_store`의 시험 하나로 gate가 FAIL이었다.
5. **표에 없는 기호의 단위 값**(결정 42절의 2, 본문 2): 위 "본문 2"의 3. 머리가 선언하지 않은 기호는 양도 단위 값도 그 글을 지닌다(수용 기준 2의 둘째 문장이 단위 값에도 선다).

## 설계 결정과 이유

이 꾸러미가 고른 읽기는 `hbs_wire.md` 16절의 39~56행에 적었다(56은 본문 2). 주도 세션이 확인할 것이다. 요점은 이렇다.

- **39**: 한 철자를 한 모듈이 준다(계획 2절의 9). 쓰기도 읽기도 세 자리가 같은 함수를 쓴다.
- **40**: `as`를 먼저 본다.
  - `as`의 종류는 선언된 타입의 종류여야 한다. `Image`는 `path`, 어느 `Role`이든 `role`, `Unit`은 `unit`이다.
  - `as`가 있는 값에는 `unit`이 없어야 한다.
- **41**: `as`가 없는 묶음 A의 값은 1단계의 다섯 타입만 선언된 타입으로 읽는다. 1단계에 없던 타입의 값은 `NotOfType`이다(W-1).
- **42**: 수의 문법.
  - 기록 줄의 `int`와 `address`는 `i128`과 `u64`가 쓰는 글만 받는다.
  - 장비 쪽은 `Decimal::parse`의 문법이다.
  - `bytes`는 어디서나 소문자 16진이다.
- **43**: 인자의 `value`는 JSON 문자열이거나, `as`가 있는 인자의 JSON 참거짓이다. `as`가 없는 `true`는 1단계처럼 `WrongType { field: "value" }`다.
- **44**: 기록 줄의 단위 값 철자. 첫 실행은 표에 없는 기호를 `WrongType { field: "value" }`로 두었다(그 값을 지닐 갈래가 없었다). 본문 2에서 56행으로 바뀌었다.
- **56**(본문 2): 표에 없는 기호의 단위 값.
  - 이 꾸러미가 정한 것: 갈래 이름 `UnknownUnitValue { symbol }`, 빈 기호의 답(`WrongType { field: "value" }`), 쓰기의 거절 둘, 주소 자리의 답(`as`).
  - 양의 규칙(35행, F19)을 그대로 따랐다. 기호는 빈 글이 아니면 글자가 무엇이든 지닌다.
- **48**: 줄이 배제하는 새 멤버는 쓸 때 `Unencodable`, 읽을 때 그 멤버의 `WrongType`이다(16절 19행의 넓힘).
  - 예: `iter`는 `iteration`에만, `reason`은 `skipped`에만, `nothing`은 항목이 없는 계획에만, `mark_seq`는 `done`에만 있다. 전부는 16절 48행에 있다.
  - 두 멤버가 함께일 때의 갈래는 이 꾸러미가 골랐다: `late`와 `until`이면 `late`, `through`와 `through_raw`면 `through_raw`.
- **55**: 둘째 묶음의 거부 멤버는 `error` 바로 뒤, 곧 `refusal`·`precondition`의 자리에 온다. 기준 기록에 그 줄이 없어서 바이트는 이 꾸러미의 시험이 손으로 썼다.
- **53**: `enter`의 빈 제목은 받는다. 1단계도 받았다.
- **54**: 단위 입력의 모르는 멤버는 `WrongType { field: "units" }`다. 이 입력에는 모르는 멤버를 알릴 자리가 없어서다.
- **읽기 차례**: 1단계의 오류 차례를 지켰다. 인자는 `value`를 먼저 보고, 읽기 줄은 `t`와 `clock`을 `outcome`보다 먼저 읽는다.

## gate 출력

**수정 회차(결정 44)**(`114d3bd`, 커밋 전 같은 트리에서 돌렸고 그 트리 그대로 커밋했다). 전체 로그는 `D:\hbstudio-wt\n3\target\gate44-3.log`에 있다.

```
[gate] START inputs
[gate] mode=core tree=D:\hbstudio-wt\n3 scope=D:\hbstudio-wt\coord\packages\S2-N12\scope.txt base=41d55e6bcf1ffcfd3c2e9627f0dfbd72975d50ac; 36 changed path(s)
[gate] policy from D:\hbstudio-wt\n3\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 36 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 23 workspace crate(s) checked against the policy; API rules applied to 23 crate(s); fixture paths checked in 313 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 597 include_str!/include_bytes! call(s) in 17 crate(s); 0 unresolved (the source does not name the file)
[gate] START scans
[gate] Scans: 1418 files outside legacy/ (1416 text, 2 binary and not read, 0 unreadable); 16 banned terms; 18 wire field names and 127 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 84 time(s)
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_cli, hbs_record, hbs_run_store, hbs_simhost, hbs_wire]; crate entries [hbs_run_store, hbs_simhost, hbs_cli, hbs_record, hbs_engine]; readers of changed files []; unresolved readers []
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 929 file(s) from 30 dep-info file(s); none under legacy/, every .rs file scanned; 449 compile-time read(s) of files outside their crate, each named in its source
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

이 회차에서 gate는 세 번 돌았다:
- 첫째(`gate44-1.log`): `toolchain`에서 FAIL. 그 셸에서 `.\ops\env.ps1`을 먼저 돌리지 않았다. 빌드는 시작하지 않았다.
- 둘째(`gate44-2.log`): `format`에서 FAIL. 새 시험의 줄바꿈 둘(`tests/widened/mod.rs`, `tests/stage_two_transcripts/bodies.rs`)이었고 `cargo fmt -p hbs_wire -p hbs_simhost`(토큰 스크립트)로 고쳤다.
- 셋째(`gate44-3.log`): 위의 PASS. 커밋한 트리가 이것이다.

**본문 2**(`39e943d`, 커밋 전 같은 트리에서 돌렸고 그 트리 그대로 커밋했다). 전체 로그는 `D:\hbstudio-wt\n3\target\n12\gate4.log`에 있다.

```
[gate] START inputs
[gate] mode=core tree=D:\hbstudio-wt\n3 scope=D:\hbstudio-wt\coord\packages\S2-N12\scope.txt base=1220610735b6286f0bab67338a9d940ef8da14bc; 35 changed path(s)
[gate] policy from D:\hbstudio-wt\n3\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 35 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 23 workspace crate(s) checked against the policy; API rules applied to 23 crate(s); fixture paths checked in 311 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 594 include_str!/include_bytes! call(s) in 17 crate(s); 0 unresolved (the source does not name the file)
[gate] START scans
[gate] Scans: 1413 files outside legacy/ (1411 text, 2 binary and not read, 0 unreadable); 16 banned terms; 18 wire field names and 127 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 106 time(s)
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_cli, hbs_record, hbs_run_store, hbs_simhost, hbs_wire]; crate entries [hbs_run_store, hbs_simhost, hbs_cli, hbs_record, hbs_engine]; readers of changed files []; unresolved readers []
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 926 file(s) from 30 dep-info file(s); none under legacy/, every .rs file scanned; 449 compile-time read(s) of files outside their crate, each named in its source
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

이 트리에서 gate는 세 번 돌았다:
- 첫째: `format`에서 FAIL. `tests/line_values/mod.rs`의 줄바꿈 하나였고, `cargo fmt`로 고쳤다.
- 둘째: PASS. 그 뒤 저장소 시험의 주석 하나를 고쳤다. 시험이 잡지 못하는 변이를 잡는다고 적고 있었다.
- 셋째: 위의 PASS. 커밋한 트리가 이것이다.

**첫 실행**(`dbbeab7`, 기록으로 남긴다):

```
[gate] mode=core tree=D:\hbstudio-wt\n3 scope=D:\hbstudio-wt\coord\packages\S2-N12\scope.txt base=1220610735b6286f0bab67338a9d940ef8da14bc; 26 changed path(s)
[gate] Paths: 26 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] Layers: 23 workspace crate(s) checked against the policy; API rules applied to 23 crate(s); fixture paths checked in 311 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 594 include_str!/include_bytes! call(s) in 17 crate(s); 0 unresolved (the source does not name the file)
[gate] Scans: 1413 files outside legacy/ (1411 text, 2 binary and not read, 0 unreadable); 16 banned terms; 18 wire field names and 127 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 113 time(s)
[gate] Selection: owners of changed files [hbs_wire]; crate entries [hbs_run_store, hbs_simhost, hbs_cli]; readers of changed files []; unresolved readers []
[gate] Compiled sources: 691 file(s) from 26 dep-info file(s); none under legacy/, every .rs file scanned; 317 compile-time read(s) of files outside their crate, each named in its source
test append::a_refused_header_gives_no_unit_table_to_the_lines_after_it ... FAILED
thread 'append::a_refused_header_gives_no_unit_table_to_the_lines_after_it' (9540) panicked at crates\hbs_run_store\tests\append\mod.rs:261:22:
Ok(0)
test result: FAILED. 31 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.86s
error: test failed, to rerun pass `-p hbs_run_store --test hbs_run_store`
[gate] FAIL [tests]: cargo test failed (exit 101)
```

`tests` 앞의 단계는 모두 통과했다: inputs, toolchain, paths, format, layers, scans, dependencies, clippy 두 단계. 전체 로그는 `D:\hbstudio-wt\n3\target\n12\gate1.log`에 있다.

## 계약과 다른 점, 남은 것

- 첫 실행의 남은 것 셋은 본문 2에서 닫혔다: 두 갈래, `hbs_run_store`의 시험, 표에 없는 기호의 단위 값.
- **계약 29c의 작은 바뀜**(결정 42절의 2): `LineValue::UnknownUnitValue { symbol }`. `hbs_record.md` 2절, 4.5절, 19.5절에 적었다.
  - 기준 파일과 fixture는 고치지 않았다.
  - 그 값의 줄은 기준에 없고, 시험이 손으로 쓴다.
- **남은 낡은 글, 범위 밖**:
  - `crates/hbs_run_store/src/units.rs`의 단위 시험 주석은 이제 거짓이다. 그 주석은 "Through the public surface the difference cannot be seen in this version … a header with `units` is neither written nor read until S2-N12"라고 한다.
  - 같은 파일 `passed`의 주석 "refused in this version"도 그렇다.
  - S2-N13의 몫이다(`hbs_wire.md` 22.4절의 5).
- `hbs_cli.md` 8.4절 끝의 항목은 그대로 두었다. "단계 골격의 행(… 8.3절의 `Store(NotInThisStage)`와 `NotInThisStage`의 `<까닭>`)은 … 없앤다"라고 하는 항목이다.
  - 지시가 "그 줄과 행만"이라 했다.
  - 그 항목은 어느 꾸러미가 무엇을 없애는지 말할 뿐이고, 거짓이 되지 않았다.
- **G 차선**: 크레이트는 짓지 않았다.
  - 바뀐 공개 표면은 `ValueKind::Unit`, 두 갈래의 제거, `LineValue::UnknownUnitValue`다.
  - G 차선 크레이트에 `WireError`, `ValueFault`, `LineValue`를 쓰는 곳은 없다(grep으로 확인했다).

## 의존성과 lock 변경

없음.

## 리드에게 요청

첫 실행의 요청 1~3은 결정 42절이 답했고 본문 2가 닫았다. 남은 것과 새것이다.

1. **main(S2-N11 병합 뒤)과 합칠 때 `docs/interfaces/hbs_record.md`에 충돌이 날 자리 둘.** 이 가지는 `1220610`에서 시작했고 S2-N11(`a40f4be`)을 모른다. 두 곳 모두 S2-N11이 바로 윗줄을 고쳤다.
   - **2절 끝**: S2-N11은 `FoldError`의 항목(`NotInThisStage`를 없앴다는 글)을 고쳤다. 이 가지는 바로 다음 줄 `LineValue`와 `LineQuantity`의 항목("세 갈래와 두 갈래")을 고쳤다. 둘 다 받으면 된다.
   - **4.5절**: S2-N11은 "단위 기호의 값(`Value::Unit`…)" 줄(14절의 39, `as: "unit"` 철자)을 고쳤다. 이 가지는 그 줄을 고치지 않았다(지시대로 S2-N11의 몫). 대신 바로 다음 줄 "기록 쪽 값"(갈래 셋)을 고쳤다. S2-N11의 그 줄과 이 가지의 다음 줄을 함께 받으면 된다.
   - 이 가지의 다른 고침은 S2-N11의 고침과 겹치지 않는다: 4.5절의 새 항목 "단위 값", "이 판", 19.5절, 2절의 표면 줄. S2-N11이 고친 19.4절의 1은 그대로이고, 19.5절은 19.4절 끝 뒤에 더했다.
   - `crates/hbs_cli/src/text.rs`와 `hbs_cli.md`도 S2-N11이 고쳤다. 이 가지가 지운 자리(`line_fault`의 `WireError` 갈래, 단위 시험의 한 단언, 8.3절의 한 행 안)와 S2-N11이 지운 자리(`FoldError` 갈래, 8.4절)는 떨어져 있다.
2. **결정 42절이 들지 않은 곳 둘을 고쳤다**(위 "본문 2"의 "계획과 달라진 곳" 1, 2). 확인을 바란다:
   - `hbs_record.md` 2절: 표면 줄과 끝 항목.
   - `hbs_record/tests/stage_two_records/`의 `match`에 더한 한 줄.
3. **확인할 읽기**: `hbs_wire.md` 16절의 39~56행.
   - 첫 실행 때 봐 달라고 한 것: 41, 42, 48, 55.
   - 새로 정한 것: 56(갈래 이름, 빈 기호, 주소 자리의 답).
4. **S2-N13의 지시에 넣을 것**: `crates/hbs_run_store/src/units.rs`의 두 주석이 이제 거짓이다(위 "남은 것"). 저장소 시험의 이름도 바뀌었다(`a_refused_header_gives_no_unit_table_to_the_lines_after_it` → `the_header_line_has_the_product_table_and_the_lines_after_it_that_headers_table`).
5. **정책 파일**: 새 JSON 키는 없다. 정책 파일은 고치지 않았다.
