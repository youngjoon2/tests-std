# S1-12 검토
- reviewed_commit: a99e7ad46a0dda5be1c0f2799c3efadd3175aad2 | base: 20f441927fa40aaaa88ba30309cb19fff5aef36a | verdict: PASS

## 수행한 검증

- 읽은 것: worktree의 `AGENTS.md`(Instruction-Rev 14), `brief.md`, `scope.txt`, `docs/interfaces/hbs_wire.md` 전체, `docs/interfaces/hbs_record.md`(2~5절, 8~14절), `packages/S1-C/decisions.md`. `report.md`는 이 폴더에 없다(F3).
- `git diff 20f4419...a99e7ad`의 19개 파일을 끝까지 읽었다(src 10, tests 9). 모두 `crates/hbs_wire/src/*.rs`와 `crates/hbs_wire/tests/**` 안이다. `Cargo.toml`, `Cargo.lock`, `fixtures/`, `src/fixtures/`, `docs/`, 다른 크레이트는 바뀌지 않았다. `tests/pin/`, `transcripts/`, `shapes/`, `variants/`, `records/`도 그대로다. `tests/skeleton/`은 지워졌고 그 안의 `RawJson` 시험은 `tests/bodies/`로 옮겨졌다.
- cargo는 돌리지 않았다(9절 3). worktree의 `target/gate-s1-12.log`를 읽었다. 커밋 시각과 같은 12:22에 쓰였고, 바뀐 경로 19개를 인정했고, 마지막 줄이 `[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)`다. 통과한 시험은 hbs_wire 81, hbs_cli 21, hbs_run_store 3, hbs_simhost 3이다.
- 공개 표면을 계약 2절과 견주었다. 없어진 것은 `WireError::NotInThisStage`와 `ValueFault::NotInThisStage` 둘뿐이다. `crates/hbs_wire` 안에 `NotInThisStage`라는 낱말이 없고, `Display` 구현도 없다. 새 모듈 여섯(`bodies`, `json`, `line_read`, `line_write`, `mask`, `time`)은 모두 비공개다.
- 쓰는 쪽의 멤버 순서를 대조했다. 본문 15개는 3절의 표에, 줄 종류 13개(header, refused, fault, safe_plan, enter, leave, action, read, wait, verdict, safe, end_state, tail)는 `hbs_record.md` 4.2절의 표에 견주었다. 어긋난 곳은 없다.
- 읽는 쪽을 5절과 8절의 규칙 하나하나에 견주어 코드 경로를 따라갔다. 같은 키는 어느 깊이든, 불투명 멤버 안에서도 거부한다. 없는 멤버와 틀린 타입의 오류는 그 멤버의 이름을 적는다. `?` 멤버의 빈 값(`[]`, `{}`, `""`)은 `WrongType`이다. 시각 멤버와 `clock`의 짝, 거부의 종류마다 따라오는 멤버, 거부 항목의 규칙마다의 멤버도 맞다. 모르는 멤버는 경로로 받은 순서대로 알린다(`order`로 정렬). `Unrecognized`가 아는 철자를 들고 있으면 쓰지 않는다.
- 4절의 값 변환이 갈래마다 맞는지 보았다. 양은 JSON 타입, `UnitMissing`, `UnitUnknown`(표 밖이거나 다른 차원), 수의 차례로 보고, 단위와 자릿수를 그대로 둔다. `Int`, `Bool`, `Text`, `Enum`은 각자의 규칙대로다. `unit`이 있어서는 안 되는 타입에 있으면 `NotOfType`이다. `arg_from_wire`의 `raw`는 따옴표가 붙은 JSON 글이다.
- 두 가림 함수는 노드가 원래 줄의 조각이라는 것을 이용해 줄의 바이트를 그대로 두고 값 자리만 바꾼다(`span_in`).
- 금지 사항: 시험 밖에 `unwrap`, `expect`, `dbg!`, `todo!`가 없고, `#[ignore]`, `allow`, 환경 변수, 파일, 프로세스, 스레드, 시계, `as` 변환도 없다. private 값도 없다. 주소는 192.0.2.10이고, 시리얼은 `EXAMPLE0001`이고, 판 글과 경로는 가짜다.
- 새 시험마다 그 시험이 잡을 변이 하나를 적는다.
  - bodies
    - `every_session_line_…`: 본문 하나의 멤버 순서를 바꾸는 변이, 또는 `?` 멤버를 `None`일 때도 쓰는 변이.
    - `every_variant_line_…`: 모르는 멤버의 경로에서 바깥 이름을 빼는 변이(`quality`).
    - `the_variants_decode_into_…`: `instance`와 `driver`를 바꿔 읽고 바꿔 쓰는 변이. 왕복 시험은 이것을 통과시킨다.
    - `the_returned_values_keep_…`: `t`의 `null`을 0으로 읽는 변이.
    - `the_error_objects_keep_…`: `code`와 `message`를 `kind`에서 다시 짓는 변이.
    - `the_safe_replies_…`: `commanded`를 뒤집어 읽고 뒤집어 쓰는 변이.
    - `a_body_is_written_without_white_space_…`: `:` 뒤에 공백을 쓰는 변이.
  - generated
    - `a_string_member_…`: 제어 문자를 대문자 16진으로 쓰거나 DEL을 이스케이프하는 변이.
    - `every_generated_body_…`: u64를 f64로 거쳐 2^53+1을 잃는 변이.
    - `every_generated_record_line_…`: `sim_model`의 `None`이나 `reason`을 잃는 변이.
  - lines
    - 기준 기록과 fixture를 맞대는 두 시험: 필드 대응이 틀린 변이.
    - 세 규칙의 왕복: `negative`에 `limit`과 `bound`를 쓰는 변이.
    - 규칙 먼저: 모르는 `rule`을 `above_max`로 읽는 변이.
    - verb와 reading: 마지막 `.`에서 나누는 변이.
    - 단위: 기호를 대소문자 없이 찾는 변이.
    - Int, Bool, Text: Int를 `{"value":"1"}`로 쓰는 변이.
    - `?` 멤버: 빈 `args`를 `{}`로 쓰는 변이.
    - 빈 detail 글: `"text":""`를 쓰는 변이.
    - clock: 시각 없이 `clock`을 쓰는 변이, `t`의 `null`을 받는 변이.
    - values: `done`이 아닌 읽기의 값을 쓰는 변이.
    - 거부된 동작: `effect_refused`가 아닌 거부에 `detail`을 받는 변이.
    - verdict: `reason`을 보지 않는 변이.
    - 닫힌 철자: 대소문자를 가리지 않고 읽는 변이.
    - 모르는 멤버: 키 순서로 알리는 변이.
    - safe 채널: `null`을 `false`로 읽는 변이.
    - 줄 끝: LF를 붙여 쓰는 변이.
  - masks
    - 판 글: 가림이 줄을 다시 직렬화해 이스케이프의 바이트가 달라지는 변이.
    - variants: 다른 자리의 `version`도 가리는 변이.
    - 바이트 보존: 공백을 잃는 변이, `method` 없는 줄의 `host.version`을 가리는 변이.
    - 머리 둘: 첫 `inputs[].path`만 가리는 변이, 머리가 아닌 줄의 `run`을 가리는 변이.
  - reading
    - 객체가 아님: 객체 뒤의 바이트를 버리는 변이.
    - 공백: 불투명 멤버를 정규화하는 변이.
    - 같은 키: 마지막 값을 고르는 serde의 기본 동작.
    - 없음과 틀린 타입: `null`을 `None`으로 읽는 변이.
    - 정수: `1.0`이나 `-0`을 받는 변이.
    - 시각: `[1,null]`을 받거나 두 끝을 정렬하는 변이.
    - 모르는 철자: 대소문자 없이 알아보는 변이.
    - 경로와 순서: 키 순서로 정렬하는 변이.
    - 깊이: 한도를 없애는 변이(스택이 넘친다).
    - 십진수: f64를 거치는 변이.
    - 쓰지 않는 것: 아는 철자를 `Unrecognized`로 쓰는 변이.
  - values
    - `12.0`을 `12`로 정규화하는 변이.
    - 양을 기본 단위로 바꾸거나 차원을 보지 않는 변이.
    - 문자열 `"true"`를 Bool로 받는 변이.
    - `raw`를 따옴표 없이 쓰는 변이, Bool 인자를 받는 변이.
    - Bool 값을 문자열로 답하는 변이.

## 수용 기준 대조

1. 13절의 항목
   - 대화록 줄과 `variants.lines` 줄의 본문이 같은 바이트로 다시 쓰인다(`device.subscribe` 요청은 뺀다). 모르는 멤버가 든 넷은 경로를 알린다: `bodies::every_session_line_is_decoded_and_written_back_to_the_same_bytes`(181줄), `bodies::every_variant_line_is_written_back_to_the_same_bytes_or_names_its_unknown_member`.
   - 기준 기록, 기록 변형 줄, 사건 fixture가 줄마다 양쪽으로 맞는다: `lines::every_reference_record_is_its_typed_fixture_line_for_line`, `lines::every_record_variant_is_its_typed_fixture_line_for_line`.
   - 두 가림 함수: `masks`의 다섯 시험.
   - 5절의 오류마다 사례: `reading`의 열두 시험, 기록 쪽은 `lines`.
   - 값 변환 넷의 갈래: `values`.
   - 거부 항목: `lines::the_refusal_entries_of_the_three_rules_round_trip_as_their_variants`, `lines::a_refusal_entry_is_read_by_its_rule_first`.
   - `tests/pin/`은 그대로이고 `tests/skeleton/`은 동작의 시험으로 바뀌었다.
   - 속성 시험: proptest 없이 고정된 생성기로 했다. 남기는 파일은 없다. 계약의 문제 1을 본다.
2. `hbs_wire`에 `NotInThisStage`가 없다. 골격 시험 넷은 bodies, values, masks, lines의 동작 시험으로 바뀌었다. 충족.
3. 핵심 gate는 로그로 PASS를 확인했다. `crate` 항목인 hbs_run_store, hbs_simhost, hbs_cli의 시험도 돌았다. 충족.
4. 기준 기록 아홉, 기록 `variants.lines` 46줄, 대화록 여덟, 대화록 `variants.lines` 28줄을 이 코덱으로 읽고 같은 바이트로 다시 쓴다. `events_<id>()`와 `line_variants()`가 읽은 값과 같고, 그것들을 쓴 바이트도 줄과 같다. 어긋난 fixture는 없다. 충족.
5. 봉투 키가 정렬된 차례라는 것은 `bodies::rebuilt`이 맞댄다. 키를 `BTreeMap`의 차례로 놓고 줄 전체를 바이트로 견준다. 예외는 모르는 멤버가 든 variants 줄 넷이다. 충족.
6. 13절의 특히 든 항목
   - `arg_from_wire`의 갈래마다 사례: `values::a_received_argument_follows_the_same_rules`. 양, 단위 없음, 표 밖, 다른 차원, 수 아님, Int, Int에 단위, Int가 아님, Bool 셋, Text, Text에 단위, Enum 안과 밖, Enum에 단위.
   - `value_out_to_wire`의 다섯 종류와 왕복: `values::every_kind_of_value_is_answered_and_read_back_as_itself`.
   - 세 규칙의 왕복: 위 1과 같다.
   - 충족. 다만 `value_from_wire`의 한 규칙에는 사례가 없다(F2).
7. 별도 검토는 이 문서다.

## 결함

F1 [경미] `crates/hbs_wire/src/mask.rs` 13~48행. 두 가림 함수가 `json::read`를 거친다. 어긴 요구는 `hbs_wire.md` 8절과 9.3절의 "다른 줄은 그대로 돌려준다. JSON 객체가 아닌 줄은 `NotObject`다"이다.
   실패 방식: 키가 둘인 줄이 들어오면 `Err(WireError::DuplicateKey { .. })`가 나온다. 예를 들어 `mask_header(r#"{"k":"tail","n":1,"n":2,"source":"simulated"}"#)`와 `mask_transcript_line(r#"{"id":"rpc:1","id":"rpc:2","jsonrpc":"2.0","result":{}}"#)`가 그렇다. 계약의 글이 말하는 답은 둘뿐이다. 머리가 아닌 줄과 가릴 자리가 없는 줄은 그대로 돌려주고, 객체가 아닌 줄은 `NotObject`다. 이 세 번째 답은 계약에 없고, 시험 `masks::the_transcript_mask_keeps_every_other_byte_and_looks_only_where_it_should`(96~101행)가 그 답을 고정한다.

F2 [경미] `crates/hbs_wire/tests/values/mod.rs`. 어긴 요구는 `hbs_wire.md` 4절 "`value_from_wire`는 출처와 시각을 보지 않는다", 13절 "4절 갈래마다 사례", AGENTS 9절의 시험의 질이다.
   실패 방식: 값을 돌려받는 시험의 `returned()`는 언제나 `Known(Measured)`, `[0,0]`, `Known(Virtual)`을 넣는다. 그래서 `value_from_wire`가 `origin`이나 `clock`이 `Known::Unrecognized`일 때(`estimated`, `wall`), 또는 `t.earliest`가 `None`일 때 `NotOfType`을 돌려주도록 바꿔도 모든 시험이 통과한다. 기대하는 것은 `peer_faults` 8과 같은 모르는 출처의 값도 선언된 타입에 맞으면 `Ok(Value)`라는 사례다.

F3 [경미] `D:\hbstudio-wt\coord\packages\S1-12\report.md`가 없다. 어긴 요구는 AGENTS 8절 5~6과 brief의 "보고"다.
   실패 방식: 검토할 때 보고서 파일이 없었다. 그래서 "설계 결정과 이유", "계약과 다른 점, 남은 것", "리드에게 요청"을 대조할 수 없었다. 구현이 계약 밖에서 정한 것(아래 계약의 문제 1~6)을 리드에게 알렸는지도 이 파일로는 알 수 없다. brief는 파일 쓰기가 막히면 같은 내용을 마지막 메시지에 넣으라고 한다. 그 메시지는 보지 못했다.

## 계약의 문제

1. 속성 시험의 수단. brief 수용 1은 proptest의 설정인 `failure_persistence: None`을 적는다. 그런데 `crates/hbs_wire/Cargo.toml`에는 proptest dev 의존이 없고, `Cargo.toml`은 범위 밖이며, brief는 "의존성 변경은 없다"고 한다. 구현은 고정 seed의 SplitMix64 생성기로 대신했다(`tests/generated/`, 본문 15종과 줄 종류 13종을 256번씩). 남기는 파일은 없고 줄이기(shrinking)도 없다. 이것을 AGENTS 12절의 속성 시험으로 받을지, proptest dev 의존을 더하는 일을 따로 낼지는 리드가 정한다.
2. 읽는 깊이의 상한. 구현은 계약에 없는 상한 `MAX_DEPTH = 128`(`src/json.rs` 24행)을 두었고, 넘는 글에 `NotObject`로 답한다. 공개 갈래 `WireError::NotObject`의 문서도 그렇게 넓혔다. 5절에는 깊이 때문에 거절하는 경우가 없다. 이 상한과 그 답을 리드가 확인해야 한다.
3. `Unencodable`이 계약의 목록보다 넓다. 구현은 다음도 쓰지 않는다.
   - 아는 철자를 `Unrecognized`로 든 값
   - 이름이 같은 인자나 값 둘(본문과 기록 줄 모두)
   - 객체가 아닌 `identity`
   - 빈 `detail.text`
   - 항목이 없는 `limit_refused`와 `limit_unbound`
   - 제품 단위 표의 그 기호와 같지 않은 단위
   모두 10절 2(`decode(encode(x)) == x`)와 "없음 대신 빈 값을 쓰지 않는다"에서 따라 나온다. 그러나 3절과 8절은 이것들을 적지 않았다.
4. 불투명 멤버의 공백. `RawJson`은 받은 글 그대로 쓴다(시험 `insignificant_white_space_is_accepted_and_never_written`). 공백이 든 `RawJson`에서는 5절과 10절 1의 "쓰는 글에는 공백이 없다"와 10절 2의 "`RawJson`은 글이 같으면 같고 `decode(encode(x)) == x`"가 함께 설 수 없다. 구현은 10절 2를 따랐다.
5. 기록 줄의 모르는 철자. `hbs_record.md` 4.3절은 "이 판이 모르는 철자는 읽는 쪽이 원문 그대로 지닌다(`hbs_wire`의 `Known::Unrecognized`)"고 쓴다. 그러나 `Event`의 라벨에는 `Known` 자리가 없어서 `decode_line`은 `WrongType`으로 답한다. `hbs_wire.md` 5절의 모르는 철자 목록은 묶음 A의 다섯 멤버뿐이다. 4.3절의 문장을 묶음 A로 좁히거나, 기록 줄에서 어떻게 답하는지 적어야 한다.
6. 기록 줄의 십진수 철자. 4.1절은 "십진수는 `Decimal`의 표준 글"이라 쓴다. 그런데 읽기는 `Decimal::parse`의 문법을 받는다. 그래서 `"value":"+12"`나 `"-0"`이 든 줄은 읽히고, 다시 쓰면 `"12"`나 `"0"`이 되며, `unknown_fields`에는 아무것도 없다. 표준이 아닌 철자를 `WrongType`으로 할지는 계약이 정하지 않았다.
7. 범위 밖의 낡은 글. `crates/hbs_simhost/tests/support/mod.rs` 2행 "`hbs_wire` is a skeleton here"는 이 꾸러미 뒤로 맞지 않는다. 리드나 S1-14가 고칠 몫이다.

## 확인하지 못한 것

- cargo와 gate를 다시 돌리지 않았다. 통과했다는 것은 worktree의 gate 로그로만 확인했다.
- `report.md`가 없어 구현자의 설계 결정과 요청을 대조하지 못했다(F3).
- 읽는 재귀(층마다 serde 역직렬화기 하나)가 깊이 127에서 Windows 주 스레드의 기본 스택(1 MB)으로 디버그 빌드에서도 넘치지 않는지는 모른다. 시험은 시험 스레드(기본 2 MB)에서만 돈다.
