# S1-12 보고
- rev: 14 | package: S1-12 | status: done
- branch: pkg/S1-12 | commit: a99e7ad46a0dda5be1c0f2799c3efadd3175aad2 | gate: PASS

## 변경 요약

`hbs_wire`의 골격 자리를 모두 채웠다. 공개 표면(시그니처, 파생 trait, 오류 갈래)은 계약 그대로다. 없앤 것은 `WireError::NotInThisStage`와 `ValueFault::NotInThisStage` 두 갈래뿐이고, 크레이트 안에 `NotInThisStage`는 하나도 남지 않았다. 커밋 하나, 작업 트리는 깨끗하다.

- `src/json.rs`(새 파일, 크레이트 안): JSON을 읽고 쓴다.
  - 읽기는 `serde_json`의 `RawValue`로 값마다 받은 글을 그대로 쥔다. 멤버는 받은 순서로 둔다. 같은 키는 어느 깊이에서든 거절한다. 모르는 멤버를 받은 순서로 알리려고 멤버마다 글 순서 번호를 매긴다. 부동소수로 바꾸는 일은 없다.
  - 쓰기는 주어진 순서로, 공백 없이 쓴다. 문자열 이스케이프는 `serde_json`과 같다.
  - 객체를 읽는 `Fields`는 읽은 멤버를 표시하고, 나머지는 경로(`values.amps.quality`, `endpoints.0.extra`)로 모은다.
- `src/bodies.rs`(새 파일): 묶음 A 본문 열다섯의 `Body::encode`·`decode`. 3절 표의 순서로 쓰고 읽는다.
- `src/device.rs`: 4절의 `value_to_wire`, `value_from_wire`, `arg_from_wire`, `value_out_to_wire` 본문.
  - 호스트 쪽 받기와 시뮬레이터 쪽 받기는 함수 하나(`checked`)를 같이 쓴다.
  - `value_out_to_wire`는 `value_to_wire`의 철자를 쓴다.
  - `mask_transcript_line`은 `mask.rs`로 넘긴다.
- `src/line_write.rs`, `src/line_read.rs`(새 파일): 기록 줄의 `encode_line`·`decode_line`(8절, `hbs_record.md` 4절).
- `src/mask.rs`(새 파일): 두 가림 함수. 받은 줄에서 그 자리 값의 바이트 범위만 `"*"`로 바꾸고 다른 바이트는 그대로 둔다.
- `src/time.rs`(새 파일): 시각 멤버 `[ns, ns]`와 `[ns|null, ns]`를 읽고 쓴다. 본문과 기록 줄이 같이 쓴다.
- `src/common.rs`, `src/lib.rs`, `src/record.rs`: 단계 갈래를 없애고 문서 주석을 본문에 맞췄다.
- 시험(81개, 모두 통과):
  - `tests/skeleton/`을 지우고 동작의 시험 여섯 모듈(`bodies`, `reading`, `values`, `lines`, `masks`, `generated`)을 더했다.
  - `tests/pin/`은 그대로다.
  - 골격의 `RawJson` 같음 시험은 `bodies`로 옮겼다.
  - `tests/support`에 `raw()` 도우미 하나를 더했다.

## 수용 기준별 근거

1. 13절 항목(시험 이름은 `tests/<모듈>/mod.rs` 안의 것):
   - **대화록과 `variants.lines`의 본문이 자기 구조체로 복호되고 같은 바이트로 다시 쓰인다.**
     - `bodies::every_session_line_is_decoded_and_written_back_to_the_same_bytes`: 세션 여덟의 본문 362개. `device.subscribe` 요청 하나만 뺀다.
     - `bodies::every_variant_line_is_written_back_to_the_same_bytes_or_names_its_unknown_member`: 28줄.
     - 두 시험 모두 본문만이 아니라 줄 전체를 다시 짓는다. 엔벌로프 키는 정렬 순서로, 본문 자리에는 다시 쓴 글을 넣어 파일의 줄과 바이트로 견준다.
     - 모르는 멤버가 든 넷(4, 17, 18, 26줄)은 `unknown_fields`가 정확히 그 이름이다(`features`, `values.amps.quality`, `elapsed_ms`, `data.errno`). 다시 쓴 줄은 원래 줄에서 그 멤버의 바이트만 뺀 것이다.
     - 모든 경우에 `decode(encode(x)) == x`도 본다.
     - 값까지 맞는지는 손으로 쓴 값과 견주는 네 시험이 본다: `bodies::the_variants_decode_into_the_values_they_spell`, `the_returned_values_keep_their_text_origin_time_and_clock`, `the_error_objects_keep_code_message_and_kind_as_received`, `the_safe_replies_keep_every_channel_and_no_channel`.
   - **기준 기록 줄과 기록 `variants.lines` 줄이 복호되어 같은 바이트로 다시 쓰이고 fixture 사건과 같다.**
     - `lines::every_reference_record_is_its_typed_fixture_line_for_line`: 기록 아홉. 줄마다 네 가지를 본다: `decode == events_<id>()[i]`, 모르는 멤버 없음, `encode(decoded) == 줄`, `encode(fixture) == 줄`. 줄 수와 사건 수도 같다.
     - `lines::every_record_variant_is_its_typed_fixture_line_for_line`: 46줄, `line_variants()`.
   - **두 가림 함수가 실제 값이 든 줄에서 기준 줄을 준다.**
     - `masks::a_session_line_with_real_versions_masks_to_its_reference_line`: 세션 여덟의 판 자리 16개.
     - `masks::the_variants_mask_their_versions_and_nothing_else`.
     - `masks::a_header_with_real_values_masks_to_its_reference_line`: 기록 아홉과 변형의 머리. 네 자리와 모든 `inputs[].path`를 가리고, 머리 아닌 줄은 모두 그대로다.
     - 다른 바이트를 그대로 두는지, 엉뚱한 자리를 가리지 않는지: `the_transcript_mask_keeps_every_other_byte_and_looks_only_where_it_should`, `the_header_mask_keeps_every_other_byte`.
   - **5절의 오류마다 사례**(`reading` 모듈):
     - `NotObject`: `a_text_that_is_not_one_json_object_is_not_an_object`
     - `DuplicateKey`: `a_key_twice_in_one_object_at_any_depth_is_refused_and_no_value_is_chosen`
     - `Missing`: `a_missing_member_is_named`
     - `WrongType`: `a_member_of_the_wrong_json_type_is_named`, `an_integer_member_is_a_plain_non_negative_json_integer_in_range`(`1.0`, `1e3`, 음수, 범위 밖), `a_time_is_two_integers_or_null_and_an_integer`
     - `Known::Unrecognized`: `a_spelling_this_version_does_not_know_is_kept_as_received`
     - 모르는 멤버, 공백, 십진수: `unknown_members_are_reported_by_path_in_the_order_received`, `insignificant_white_space_is_accepted_and_never_written`, `a_decimal_never_passes_through_a_floating_point_number`
   - **`value_from_wire`와 `arg_from_wire`의 4절 갈래마다 사례**: `values::a_returned_quantity_keeps_its_unit_and_its_digits`, `a_returned_integer_bool_text_and_word_fit_only_their_types`, `a_received_argument_follows_the_same_rules`. `value_to_wire`는 `an_argument_is_sent_in_its_standard_spelling`이 본다.
   - **`value_out_to_wire`의 다섯 종류마다 사례와 `value_from_wire`로의 왕복**: `values::every_kind_of_value_is_answered_and_read_back_as_itself`. 양, 정수, 참거짓, 글, 낱말마다 지은 `ValueOut`의 멤버 전부를 손으로 쓴 값과 견준다.
   - **거부 항목 세 규칙의 왕복과 `LimitRefusal` 갈래**:
     - `lines::the_refusal_entries_of_the_three_rules_round_trip_as_their_variants`: `foreign_setpoint` 5줄의 `above_max` 둘, 변형 `n` 45의 `negative`와 `incomparable`.
     - 읽기 규칙은 `lines::a_refusal_entry_is_read_by_its_rule_first`가 본다: `rule`이 없거나 모르는 철자, 규칙의 멤버 빠짐, 다른 규칙의 멤버는 `refusal.1.limit`, `refusal.1.bound`로 알림.
   - **고정 시험**: `tests/pin/`은 바꾸지 않았다. `git diff <base> HEAD -- crates/hbs_wire/tests/pin`이 비어 있다.
   - **속성 시험**(`proptest`가 아니라 고정 씨앗의 결정적 생성기다. 아래 설계 결정 13, 리드에게 요청 1):
     - `generated::every_generated_body_is_read_back_as_written`: 본문 열다섯 종류 × 256.
     - `every_generated_record_line_is_read_back_as_written`: 줄 종류 열셋 × 256.
     - `a_string_member_is_written_as_serde_json_writes_it_and_read_back`: U+0000~U+02FF를 하나씩, 생성한 글 2000개를 `serde_json::to_string`과 견준다.
     - 실행 사이에 남기는 파일이 없다.
2. `crates/hbs_wire` 안의 `NotInThisStage`는 0개다. 골격의 단계 시험 셋(`tests/skeleton/`)은 위의 동작 시험으로 바뀌었다.
3. 핵심 gate PASS. 범위 파일의 `crate` 항목인 `hbs_run_store`, `hbs_simhost`, `hbs_cli`의 clippy와 시험이 함께 돌았다.
4. 다음 파일의 모든 줄이 이 코덱으로 읽히고 같은 바이트로 다시 쓰인다(위 1의 첫 두 항목): 기준 기록 아홉, 기록 `variants.lines`, 대화록 여덟, 대화록 `variants.lines`. 타입 있는 사건 fixture와 기준 기록은 줄마다 맞는다. 어긋난 fixture는 없었다.
5. 엔벌로프 키 정렬: 위 `bodies`의 두 시험은 엔벌로프 키를 정렬 순서로 다시 지은 줄이 파일의 줄과 같은지 본다. 예외는 모르는 멤버가 든 변형 넷뿐이다. 그 넷은 다시 지은 줄이 원래 줄에서 모르는 멤버만 빠진 것이다(결정 9절 62).
6. 13절 항목 전부는 위 1이 닫는다. 기준에 따로 적힌 셋도 모두 시험이 있다.
   - `arg_from_wire`의 갈래:
     - 양: 정상, 단위 없음, 모르는 기호, 다른 차원, 수 아님
     - 정수: 정상, 단위 있음, 소수
     - 참거짓: 어떤 인자도 `NotOfType`
     - 글: 정상, 단위 있음
     - 열거: 목록 안, 목록 밖, 단위 있음
     - `raw`의 JSON 이스케이프
   - `value_out_to_wire`의 다섯 종류 사례와 왕복.
   - 거부 항목 세 규칙의 왕복.
7. 별도 검토 대상이다(ADR 0026).
   - 검토를 돕기 위해, 변이 셋을 넣어 시험이 실패하는지 손으로 확인했다. 변이는 되돌렸고 커밋에는 없다.
     - 폼 피드를 `\u000c`로 쓰기: `generated::a_string_member_...`가 실패했다.
     - 같은 키 검사 끄기: `reading::a_key_twice_...`와 `masks::the_transcript_mask_...`가 실패했다.
     - 모르는 멤버 정렬 빼기: `reading::unknown_members_...`가 실패했다.

## 설계 결정과 이유

계약과 결정이 정하지 않아 내가 정한 것들이다. 각각 시험이 고정한다. 주도 세션의 확인이 필요하다.

1. **같은 키는 불투명한 멤버 안에서도 거절한다.** 5절의 "어느 깊이든"을 줄 전체로 읽었다. `settings` 안, 모르는 멤버 안도 `DuplicateKey`다. 여럿이면 글에서 먼저 나온 것을 이름한다.
2. **읽는 깊이의 상한은 128**이다(코드 상수 `MAX_DEPTH`, `serde_json`의 재귀 한도와 같다). 더 깊은 글은 `NotObject`다. 재귀로 짓는 읽기가 스택을 다 쓰지 않게 하려는 것이다. `WireError::NotObject`의 주석에 적었다.
3. **양을 볼 때의 차례**는 다음과 같다. 4절은 뒤의 셋의 차례만 적었다.
   1. JSON 타입: 문자열이 아니면 `NotOfType`
   2. 단위 없음: `UnitMissing`
   3. 모르는 기호나 다른 차원: `UnitUnknown`
   4. 수: `NotOfType`
4. **수의 문법은 `Decimal::parse`를 따른다.**
   - 정수는 `Decimal::parse`의 문법에서 소수부가 없는 것이다. `+5`와 `-0`은 받고(`-0`은 0), `007`, `1.0`, `1e3`은 `NotOfType`이다.
   - 양의 수도 `Decimal::parse`를 그대로 쓴다.
   - 표준 글이 아닌 철자(`+12`)는 읽히지만, 다시 쓰면 표준 글이므로 바이트가 같지 않다. 바이트 왕복은 표준 글로 쓴 줄에서 성립한다.
5. **`identity`는 객체이거나 `null`이다**(3절 표).
   - 그 밖의 값은 읽을 때 `WrongType { field: "identity" }`다.
   - 쓸 때 `Some(객체 아닌 JSON)`은 `Unencodable`이다. `Some(null)`은 다시 읽으면 `None`이 되기 때문이다.
   - `settings`, `target`, `ratings`는 JSON 타입을 보지 않는다. 표가 "모양을 정하지 않은 JSON"이라고만 한다.
6. **쓰는 쪽이 거절하는 것**(`Unencodable`)은 다시 읽으면 같은 값이 되지 않는 값이다.
   - 본문: 이 판이 아는 철자를 `Known::Unrecognized`로 든 값, 이름이 같은 인자나 값 둘.
   - 기록 줄에서 계약이 적은 것: 시각과 시계의 어긋남, `done`이 아닌 읽기의 값, 거부된 동작의 `detail`, `Int`·`Bool`·`Text` 값.
   - 기록 줄에 내가 더한 것:
     - 항목 없는 `limit_refused`·`limit_unbound`
     - 빈 `detail.text`
     - 이름이 같은 인자나 값 둘
     - 단위가 그 기호의 제품 단위 표 단위가 아닌 양(읽을 때 제품 표로 읽으므로)
7. **기록 줄에서 결과나 오류가 배제하는 멤버는 `WrongType`이다.**
   - 계약은 "`effect_refused`가 아닌 거부의 `detail`"만 적었다. 같은 규칙을 다음으로 넓혔다.
     - 발행된 동작의 `error`, `refusal`, `precondition`
     - 다른 오류가 가지는 `refusal`과 `precondition`
     - `effect_refused`의 `detail.text`
   - 거부 항목 안에서 다른 규칙의 멤버는 계약대로 모르는 멤버로 알린다.
8. **`done`이 아닌 읽기 줄에 `values`가 있으면 읽을 때 `WrongType { field: "values" }`다.** 계약은 쓸 때의 `Unencodable`만 적었다. 두 쪽을 맞췄다.
9. **"없음은 없다"를 `?` 멤버 모두에 적용했다.** 다음 멤버가 `[]`, `{}`, `""`이면 그 멤버 이름의 `WrongType`이다: `args`, `below_min`, `values`, `detail`, `text`, `refusal`, `precondition`, `exceeded`, 판정의 `value`, 읽기의 `step`, 값의 `unit`.
10. **기록 줄의 멤버 순서는 읽을 때 보지 않는다.** 쓸 때의 순서는 고정이다. 5절의 읽기 오류 목록에 순서 오류가 없기 때문이다.
11. **오류의 `field`**는 실패한 층의 멤버 이름이다.
    - 예: `host.version`이 없으면 `Missing { field: "version" }`.
    - 이름을 보내는 쪽이 정하는 객체(`args`, `values`)의 원소가 객체가 아니거나 키가 이름이 아니면 `args`나 `values`다.
    - 배열 원소가 틀리면 그 배열 멤버의 이름이다.
    - 판정 줄에서 이유가 필요한데 없으면 `Missing { field: "reason" }`다. 있어서는 안 되는데 있거나 그 낱말의 이유가 아니면 `WrongType { field: "reason" }`다.
12. **두 가림**
    - 정한 자리의 값이 문자열이 아니어도 바꾼다.
    - 같은 키가 든 줄은 `DuplicateKey`다. 어느 값을 가릴지 고르지 않는다.
    - 요청 규칙(`method`가 `initialize`)과 응답 규칙(`result.adapter.version`)은 따로 적용한다.
13. **속성 시험의 생성기**
    - 고정 씨앗의 SplitMix64 생성기로 경우를 지었다. 이유: `hbs_wire`에는 `proptest` dev 의존이 없고, `Cargo.toml`은 범위 밖이며, 지시는 의존성 변경이 없다고 한다.
    - 실행마다 같은 경우이고 남기는 파일이 없다(`failure_persistence: None`의 뜻).
    - 축소(shrinking)는 없다. 실패하면 그 값을 그대로 출력한다.

## gate 출력

```
[gate] START inputs
[gate] mode=core tree=D:\hbstudio-wt\n4 scope=D:\hbstudio-wt\coord\packages\S1-12\scope.txt base=20f441927fa40aaaa88ba30309cb19fff5aef36a; 19 changed path(s)
[gate] policy from D:\hbstudio-wt\n4\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 19 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 19 workspace crate(s) checked against the policy; API rules applied to 19 crate(s); fixture paths checked in 159 file(s) outside tests/ and src/fixtures/
[gate] START scans
[gate] Scans: 603 files outside legacy/ (603 text, 0 binary and not read, 0 unreadable); 16 banned terms; 16 wire field names and 87 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 147 time(s)
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_wire]; crate entries [hbs_run_store, hbs_simhost, hbs_cli]
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 313 file(s) from 26 dep-info file(s); none under legacy/, every .rs file scanned
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

- 이 gate는 커밋 바로 앞의 작업 트리에서 돌았다. 그 트리는 커밋된 내용과 같다.
- 남은 147개의 `NotInThisStage`는 모두 다른 크레이트의 것이다.

## 계약과 다른 점, 남은 것

- 공개 표면은 계약 그대로이고, 계약과 다른 동작은 없다. 계약이 정하지 않은 자리는 위 "설계 결정"에 모았다.
- 수용 기준 1의 "속성 시험은 `failure_persistence: None`으로 돈다"는 `proptest`가 아닌 결정적 생성기로 채웠다(설계 결정 13). `proptest`로 바꾸려면 아래 요청 1이 필요하다.
- fixture, 기준 파일, `docs/interfaces/`는 고치지 않았다. 틀려 보이는 기준은 없었다.

## 의존성과 lock 변경

없음. `Cargo.toml`과 `Cargo.lock`을 바꾸지 않았다. 쓰는 외부 크레이트는 이미 선언된 `serde`(`Deserializer`, `Visitor`)와 `serde_json`(`RawValue`, `from_str`)뿐이다.

## 리드에게 요청

1. 수용 기준 1이 `proptest`를 뜻했다면 `crates/hbs_wire/Cargo.toml`(보호 경로)의 `[dev-dependencies]`에 `proptest.workspace = true`를 더해야 한다. 그 변경을 이 꾸러미에 허락하거나 다른 꾸러미에서 해 달라. 그러면 `tests/generated/`의 생성기를 `proptest` 전략으로 바꾸겠다. 의존성 대장은 이미 모든 크레이트의 dev 의존으로 `proptest`를 허용한다.
2. 위 설계 결정 1~12를 확인해 달라. 하류에 닿는 것은 특히 셋이다.
   - 5: `identity`의 JSON 타입.
   - 6: 쓰기가 거절하는 것들, 특히 제품 표에 없는 단위의 양과 빈 `detail.text`. 상대가 빈 `detail` 글을 주고 `hbs_cli`가 그것을 그대로 기록에 옮기면 `encode_line`은 `Unencodable`을 준다.
   - 7: 배제된 멤버를 모르는 멤버가 아니라 `WrongType`으로 둔 것.
