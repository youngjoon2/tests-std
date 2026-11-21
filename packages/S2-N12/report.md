# S2-N12 보고
- rev: 14 | package: S2-N12 | status: blocked
- branch: pkg/S2-N12 | commit: dbbeab7cae072b81cb62f8ccfa220bd31d5d7cb2 | gate: FAIL

## 변경 요약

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
4. **`NotInThisStage`, 하류, gate**: 크레이트의 어느 함수도 `NotInThisStage`를 돌려주지 않는다. 그러나 두 갈래는 남았다. `hbs_run_store`의 시험 하나가 실패하고, 그래서 gate가 FAIL이다. 이 기준은 서지 않는다.

## 설계 결정과 이유

이 꾸러미가 고른 읽기는 `hbs_wire.md` 16절의 39~55행에 적었다. 주도 세션이 확인할 것이다. 요점은 이렇다.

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
- **44**: 기록 줄에서 표에 없는 기호의 단위 값은 `WrongType { field: "value" }`다. 그 값을 지닐 갈래가 없어서다(요청 3).
- **48**: 줄이 배제하는 새 멤버는 쓸 때 `Unencodable`, 읽을 때 그 멤버의 `WrongType`이다(16절 19행의 넓힘).
  - 예: `iter`는 `iteration`에만, `reason`은 `skipped`에만, `nothing`은 항목이 없는 계획에만, `mark_seq`는 `done`에만 있다. 전부는 16절 48행에 있다.
  - 두 멤버가 함께일 때의 갈래는 이 꾸러미가 골랐다: `late`와 `until`이면 `late`, `through`와 `through_raw`면 `through_raw`.
- **55**: 둘째 묶음의 거부 멤버는 `error` 바로 뒤, 곧 `refusal`·`precondition`의 자리에 온다. 기준 기록에 그 줄이 없어서 바이트는 이 꾸러미의 시험이 손으로 썼다.
- **53**: `enter`의 빈 제목은 받는다. 1단계도 받았다.
- **54**: 단위 입력의 모르는 멤버는 `WrongType { field: "units" }`다. 이 입력에는 모르는 멤버를 알릴 자리가 없어서다.
- **읽기 차례**: 1단계의 오류 차례를 지켰다. 인자는 `value`를 먼저 보고, 읽기 줄은 `t`와 `clock`을 `outcome`보다 먼저 읽는다.

## gate 출력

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

- **수용 기준 4의 둘**(위 "계획과 달라진 곳"의 1, 2). 범위가 넓어지면 한 커밋에 닫을 수 있다. 지울 것은 이렇다:
  - 두 갈래와 하류 `match`의 갈래 셋.
  - `hbs_cli/src/text.rs`의 갈래와 그 단위 시험의 단언 하나.
  - `hbs_cli.md` 8.3절의 행.
  - `hbs_run_store`의 시험 하나.
- **표에 없는 기호의 단위 값**: 기록 줄에서 읽히지 않는다(16절의 44, 22.4절의 3).
- **G 차선**: 크레이트는 짓지 않았다. 바뀐 공개 표면은 `ValueKind::Unit` 하나다.

## 의존성과 lock 변경

없음.

## 리드에게 요청

1. **범위에 두 파일을 더해 주기 바란다**: `crates/hbs_cli/src/why.rs`, `crates/hbs_simhost/src/text.rs`. 그러면 수정 회차가 아래를 함께 지운다:
   - `WireError::NotInThisStage`와 `ValueFault::NotInThisStage`.
   - 세 `match`의 갈래.
   - `hbs_cli/src/text.rs`의 `line_fault` 갈래와, 단위 시험 `the_stage_stubs_of_contract_29_say_not_in_this_stage`의 그 단언.
   - `hbs_cli.md` 8.3절의 `NotInThisStage` 행.
2. **`crates/hbs_run_store/tests/append/mod.rs`를 정해 주기 바란다.** 그 안의 `a_refused_header_gives_no_unit_table_to_the_lines_after_it`가 대상이다(W-2 (a)의 넘김). 두 길 가운데 하나다:
   - 이 꾸러미의 범위에 더한다. 그 시험이 "머리 줄은 제품 표로, 그 뒤 줄은 그 머리의 표로 쓰인다"를 보게 바꾼다. 이제 공개 표면으로 보일 수 있는 규칙이다.
   - S2-N13이 먼저 맞추게 한다.

   그때까지 이 가지의 핵심 gate는 이 시험 하나로 FAIL이다.
3. **계약 29c에 갈래를 더할지 정해 주기 바란다.**
   - `LineValue`에는 표에 없는 기호의 `Value::Unit`을 지닐 갈래가 없다.
   - 그래서 머리의 선언이 `with_units`에서 빠진 팩 단위를 읽기 인자 `unit`으로 쓴 기록은 읽히지 않는다. 정직성 규칙 2와의 틈이다.
4. **확인할 읽기**: `hbs_wire.md` 16절의 39~55행. 특히 41, 42, 48, 55를 봐 주기 바란다.
5. **정책 파일**: 새 JSON 키는 없다. 정책 파일은 고치지 않았다.
