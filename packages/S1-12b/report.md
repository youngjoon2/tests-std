# S1-12b 보고
- rev: 14 | package: S1-12b | status: done
- branch: pkg/S1-12b | commit: fc8b6adfc304438443793f4e34e03eb4871ecc74 | gate: PASS

## 변경 요약

- `crates/hbs_wire/src/line_read.rs`: 기록 줄의 십진수 읽기(`Reader::decimal`)가 `Decimal::parse`로 읽은 수의 `Display` 글이 받은 글과 같을 때만 받는다. 다르면(`+12`, `-0`, `-0.0`) 문법에 맞지 않는 글과 같이 `WrongType { field: "value" }`다. 십진수가 서는 모든 자리(인자, 읽은 값, 한계 항목의 `bound`와 `got`, 거부 항목, `below_min`, 진단의 `exceeded`, 판정의 `value`)가 이 함수 하나를 지난다.
- `crates/hbs_wire/src/record.rs`: `decode_line`의 문서에 위의 규칙을 적었다. 공개 표면은 그대로다.
- `crates/hbs_wire/tests/values/mod.rs`(F2): 시험 둘을 더했다.
  - `the_origin_the_time_and_the_clock_of_a_returned_value_are_not_looked_at`: 타입 다섯의 맞는 값과 맞지 않는 값 셋(목록 밖 낱말, 단위 없음, 다른 차원 단위)을 넣는다. 출처는 아는 것 여섯과 모르는 철자 `estimated`, `Measured`이고, 시계는 아는 것 넷과 `wall`, `Virtual`이다. 시각은 두 끝, 앞 끝 없음, 거꾸로 된 두 끝이다. 이 모든 조합에서 결과가 같다.
  - `a_returned_value_of_an_unknown_origin_or_clock_or_without_an_earlier_bound_is_read_by_its_type`: 기준 응답에서 값 넷을 `Invoked::decode`로 읽는다. `peer_faults_results.lines` 1줄(출처 `estimated`), `peer_faults.transcript` 31줄(`t` `[null,0]`), `variants.lines` 16줄(`estimated`와 `wall`), 15줄의 `level_mv`(`[null,20]`, `mV`)다. 시험은 먼저 그 값이 정말 그 출처, 시각, 시계를 가졌는지 본다. 그다음 `value_from_wire`가 선언된 타입으로 `Ok(Value)`를 주는지, 그 값을 `value_out_to_wire`로 다시 지으면 받은 `value`와 `unit`의 글이 그대로 나오는지 본다.
- `crates/hbs_wire/tests/lines/mod.rs`(문제 6): `a_decimal_of_a_line_is_read_in_its_standard_spelling_only`를 더했다. 기준 기록에서 십진수가 서는 여덟 자리를 골랐다(인자 둘, 읽은 값 둘, 진단의 `exceeded.got`, `above_max`의 `bound`, `negative`의 `got`, `below_min`의 `got`). 자리마다 세 가지 글을 넣는다.
  - 표준 글 10개(`0`, `0.00`, `7`, `12.0`, `1.50`, `-0.005`, `-12`, 소수 30자리, `i128`의 양 끝): 읽히고 같은 바이트로 다시 쓰인다.
  - 다른 철자 7개(`+12`, `+0`, `+1.50`, `+0.0`, `-0`, `-0.0`, `-0.000`): `WrongType { field: "value" }`다.
  - 수가 아닌 글 14개(`012`, `00`, `-01`, `00.5`, `1.`, `.5`, `+`, `+-1`, `1e3`, 앞뒤 공백, ASCII가 아닌 숫자, `i128` 넘침, 소수 31자리): `WrongType { field: "value" }`다.

  세 목록이 맞는 무리에 들었는지는 시험이 `Decimal::parse`와 `Display`로 먼저 확인한다.
- `crates/hbs_wire/tests/generated/mod.rs`(수용 3): 생성기가 표준 글만 만든다는 것을 확인했다(아래 "수용 기준별 근거" 3). 속성 시험 `a_line_with_a_decimal_in_any_spelling_is_refused_or_written_back_as_itself`를 더했다. 고정 seed 4로 2048개의 글을 만든다. 글은 부호(없음, `+`, `-`), 앞에 0이 올 수 있는 정수부, 있거나 없는 소수부로 짓는다. 그 글을 `pass` 4줄의 인자에 넣었을 때 두 가지가 성립해야 한다. 읽히면 같은 바이트로 다시 쓰이고 표준 글이다. 거절되면 `WrongType { field: "value" }`이고 표준 글이 아니다. 시험은 읽힌 줄과 거절된 줄이 각각 256개를 넘는지도 본다.
- 시험 수: hbs_wire 81 → 85. 기존 시험은 하나도 고치지 않았다.

## 수용 기준별 근거

1. F2: `values::the_origin_the_time_and_the_clock_of_a_returned_value_are_not_looked_at`와 `values::a_returned_value_of_an_unknown_origin_or_clock_or_without_an_earlier_bound_is_read_by_its_type`가 맡는다. 두 번째 시험의 첫 사례가 `peer_faults` 8의 값 그대로다(`"value":"on","origin":"estimated"`). 변이로 확인했다: `value_from_wire`의 맨 앞에 "출처나 시계가 `Unrecognized`이거나 `t.earliest`가 `None`이면 `NotOfType`"을 잠시 넣었다. 그러자 이 두 시험만 실패했고 기존 81개는 통과했다. 변이는 되돌렸고 커밋에 없다.
2. 문제 6: `lines::a_decimal_of_a_line_is_read_in_its_standard_spelling_only`가 맡는다. 기준 기록 아홉과 `variants.lines` 46줄의 기존 시험(`every_reference_record_is_its_typed_fixture_line_for_line`, `every_record_variant_is_its_typed_fixture_line_for_line`)은 고치지 않은 채 통과한다. 변이로 확인했다: 표준 글 검사를 끄면(`Decimal::parse`의 문법을 받던 예전 동작) 이 시험과 생성기의 새 속성 시험이 실패했다. 그때도 기존 시험은 모두 통과했다. 이것은 검토가 말한 빈틈이 실제로 있었다는 뜻이다.
3. 생성기: `Gen::decimal`은 글이 아니라 `Decimal::from_parts`로 값을 짓는다. `encode_line`은 양을 `quantity.value.to_string()`(`line_write.rs` 392행)으로 쓰므로 생성된 줄의 십진수는 언제나 `Display`의 글, 곧 표준 글이다. `Decimal`에는 `-0`이 없다(0에는 부호가 없다). 이것은 코드뿐 아니라 시험으로도 확인된다. 새 읽기에서도 `every_generated_record_line_is_read_back_as_written`(줄 종류 13 × 256)은 통과한다. 생성된 줄에 표준이 아닌 글이 하나라도 있었다면 이 시험은 `WrongType`으로 실패했을 것이다. 그래서 생성기는 고치지 않았다. 모듈 문서에 이 사실을 적었고, 표준이 아닌 철자 쪽은 위의 새 속성 시험이 따로 만든다.
4. 핵심 gate PASS. `crate` 항목인 hbs_run_store(3), hbs_simhost(3), hbs_cli(21)의 시험도 함께 돌았다.

새 시험마다 그 시험이 잡을 변이:
- `values::the_origin_the_time_and_the_clock_…`: `value_from_wire`가 모르는 출처나 시계, 앞 끝 없는 시각, 거꾸로 된 두 끝에서 값을 거절하는 변이. 출처에 따라 오류의 종류를 바꾸는 변이도 잡는다(`UnitMissing`과 `UnitUnknown`이 그대로여야 한다).
- `values::a_returned_value_of_an_unknown_origin_…`: 같은 변이를 기준 응답의 바이트로 잡는다. `Invoked::decode`가 `estimated`나 `wall`을 아는 값으로 바꿔 읽는 변이도 잡는다(시험이 그 사례가 정말 모르는 철자를 들었는지 먼저 본다).
- `lines::a_decimal_of_a_line_is_read_in_its_standard_spelling_only`: 표준이 아닌 철자를 받는 변이(예전 동작). 검사를 한쪽 길에만 둔 변이도 잡는다. 자리 목록이 `Reader::value`를 지나는 인자와 읽은 값, `Reader::quantity`를 지나는 한계 항목과 거부 항목을 모두 덮기 때문이다. 자릿수를 정규화해 `1.50`이나 `0.00`을 거절하는 변이도 잡는다.
- `generated::a_line_with_a_decimal_in_any_spelling_…`: 표준이 아닌 철자를 받는 변이. 표준 글을 거절하거나 다른 오류 갈래로 거절하는 변이도 잡는다.

## 설계 결정과 이유

1. 표준 글의 판정은 `Decimal::parse(글)`의 결과를 `Display`로 쓴 것이 글과 같은지로 한다. brief의 "추측 금지"대로 규칙을 따로 짓지 않고 `hbs_schema`의 표면(`hbs_schema.md` 3.2절의 왕복: "표준 철자는 `Display`가 내는 글이다")을 그대로 쓴다. 이 비교는 그 줄을 다시 쓸 때 나올 바이트와 받은 바이트를 견주는 것과 같다. 기록 줄의 십진수는 `Display`로 쓰기 때문이다.
2. 오류는 새 갈래 없이 `WrongType { field: "value" }`다. `hbs_wire.md` 5절이 "그 타입이 담을 수 없는 글(… 십진수 …)"을 `WrongType`으로 두기 때문이다. 문법에 맞지 않는 수와 같은 답이다.
3. 장비 쪽 값 변환(`value_from_wire`, `arg_from_wire`, 정수의 `integer`)은 바꾸지 않았다. 본문은 `ValueOut::value`를 `RawJson`으로, `ArgValue::value`를 문자열로 받은 그대로 지니므로 본문의 왕복은 깨지지 않는다. brief의 문제는 기록 줄이다. 아래 "계약과 다른 점, 남은 것" 2를 본다.
4. F2의 시험은 두 갈래로 했다. 손으로 만든 조합 시험은 모든 출처와 시계, 모르는 철자, 시각의 모양을 빠짐없이 덮는다. 기준 응답 시험은 brief의 "`peer_faults`의 값과 같은 꼴"을 fixture의 바이트 그대로 쓴다. 기준 응답은 `Invoked::decode`로 읽는다. 시험 대상인 코덱이 읽지만, 시험은 그렇게 읽은 출처, 시각, 시계를 손으로 적은 기대값과 먼저 견준다.
5. 수용 1의 "그 값의 바이트가 같다"는 이렇게 읽었다: 읽은 `Value`를 `value_out_to_wire`로 다시 지은 `value`와 `unit`의 글이 받은 것과 같다. 출처와 시계는 모르는 철자라 그 함수에 넘길 수 없으므로 비교에 넣지 않았다.

## gate 출력

```
[gate] START inputs
[gate] mode=core tree=D:\hbstudio-wt\n5 scope=D:\hbstudio-wt\coord\packages\S1-12b\scope.txt base=0718024b834e9393bd15fd91edb7bea118f3c77a; 5 changed path(s)
[gate] policy from D:\hbstudio-wt\n5\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 5 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 19 workspace crate(s) checked against the policy; API rules applied to 19 crate(s); fixture paths checked in 176 file(s) outside tests/ and src/fixtures/
[gate] START scans
[gate] Scans: 642 files outside legacy/ (642 text, 0 binary and not read, 0 unreadable); 16 banned terms; 16 wire field names and 87 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 27 time(s)
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_wire]; crate entries [hbs_run_store, hbs_simhost, hbs_cli]
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 321 file(s) from 26 dep-info file(s); none under legacy/, every .rs file scanned
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

gate는 커밋 직전의 작업 트리에서 돌렸고, 커밋은 그 내용 그대로다. 전체 로그는 `D:\hbstudio-wt\n5\target\gate-s1-12b.log`에 있다. 시험 결과는 hbs_wire 85, hbs_cli 21, hbs_run_store 3, hbs_simhost 3이고 실패는 없다. 작업 트리는 깨끗하다.

## 계약과 다른 점, 남은 것

1. brief 수용 2의 예 `1.50`은 표준 글이다. `Decimal::parse("1.50")`은 (150, 2)이고, 그 `Display`는 `1.50`이다(`hbs_schema.md` 3.2절: 소수점 뒤는 정확히 `scale`자리, 기록 4.1절: "쓴 자릿수를 지킨다"). brief의 "추측 금지"를 따라 `1.50`은 읽히고 같은 바이트로 다시 쓰이게 두었고, 시험도 표준 글로 넣었다. `variants.lines`의 본문에도 `"1.50"`이 있다. `012`는 표준 글이 아닌 것이 아니라 `Decimal::parse`가 받지 않는 글이다(`Syntax`). 이 꾸러미 전에도 `WrongType`이었다. 시험에는 수가 아닌 글 쪽에 넣었다.
2. 장비 쪽의 같은 철자: `value_from_wire`와 `arg_from_wire`는 양의 수를 여전히 `Decimal::parse`의 문법으로 받는다. 정수(`Int`)도 그 문법의 정수 부분으로 받는다. 그래서 어댑터가 `"+12"`나 `"-0"`을 답하면 값 12나 0이 된다. 본문의 바이트 왕복은 그대로다(`RawJson`). 그러나 호스트가 그 값을 기록 줄의 `read` 값으로 적으면 기록에는 `"12"`가 남는다. 수는 같고 철자만 다르다. 4절은 "십진 문자열"이라고만 쓰고 표준 글을 요구하지 않으므로 바꾸지 않았다. 바꿀지는 리드가 정한다(아래 요청 2).

## 의존성과 lock 변경

없음.

## 리드에게 요청

1. 문서 꾸러미(S1-D2)에 넣을 문장:
   - `hbs_wire.md` 8절 "값." 끝: "읽을 때 `value`가 `Decimal`의 표준 글(`Display`가 내는 글)이 아니면, 예를 들어 `+12`, `-0`, `-0.0`이면, 문법에 맞지 않는 수와 같이 `WrongType { field: "value" }`다. 그래서 받아들인 십진수는 같은 글로 다시 쓰인다."
   - `hbs_record.md` 4.1절 양의 줄 끝: "읽는 쪽은 표준 글이 아닌 십진수를 받지 않는다(`hbs_wire.md` 8절)."
   - `hbs_wire.md` 13절의 "5절의 오류마다 사례"에 "기록 줄의 표준이 아닌 십진수"를 더한다. "`value_from_wire`의 4절 갈래마다 사례"에는 "모르는 출처와 시계, 앞 끝이 없는 시각의 값"을 더한다.
2. 장비 쪽 철자(위 "계약과 다른 점" 2): `value_from_wire`와 `arg_from_wire`도 양과 정수에 표준 글만 받을지(`+12`는 `NotOfType`) 정해 주기 바란다. 받게 두면 `hbs_wire.md` 4절에 "수의 철자는 `Decimal::parse`의 문법이고 값은 표준 글로 기록된다"를 적는 것이 맞다.
3. brief 수용 2의 예에서 `1.50`을 빼는 것(표준 글이다). 기록에 남기려면 결정 13절의 S1-12b 줄에 적으면 된다.
4. report.md는 harness가 subagent의 보고 파일 쓰기를 막아 쓰지 못했다. 이 메시지의 내용을 `D:\hbstudio-wt\coord\packages\S1-12b\report.md`에 옮겨 주기 바란다.
