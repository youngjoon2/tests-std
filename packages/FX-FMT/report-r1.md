# FX-FMT 보고
- rev: 16 | package: FX-FMT | status: done
- branch: pkg/FX-FMT | commit: 9aac9e1274e3b9d45dd6da56333807affe99fe21 | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

## 변경 요약

- **GEN-R-13: 고침(물리량 자리와 Modbus TCP). 정수 레지스터 자리와 적합성 상대는 범위 밖이라 요청.**
  - 고친 실패 방식: 바이너리 기술 파일이 물리량을 싣지 못함(`voltage` 읽기의 "reply does not match the declared field format"), 배율·부호·바이트·워드 차례를 적을 형식이 없음, Modbus TCP가 없음.
  - 시험(핵심 gate에서 돈다):
    - `hbs_bench` `descriptors::registers::*` 셋, `descriptors::templates::template_parts_serialize_losslessly_and_preserve_local_utf8_coverage`(새 형식을 넣어 넓힘)
    - `hbs_driver_std` `codecs::registers::*` 셋, `codecs::modbus_tcp::*` 셋, `config::unit_tests::*` 둘, `runtime::modbus_tcp::modbus_tcp_numbers_each_request_frames_registers_and_refuses_another_transaction`
  - 고치기 전 코드에서의 실패: 기준 커밋에서 `reg(...)`는 `word-unknown`("unknown template format"), `modbus_tcp`는 `word-unknown`("unknown framing kind")이다. 그래서 새 시험은 모두 실패한다(시험 팩은 적재에서 거부된다).
  - 변이 확인: `runtime::modbus_tcp`는 다른 트랜잭션 답 뒤의 대응 상실 표시를 지운 변이(`tainted = false`)에서 실패했다. 다시 돌려 놓았다.

`hbs_bench`(32절, 순수)
- 새 형식 `{이름:reg(형,[바이트 차례,][워드 차례,]배율)}`. 형은 `u8 s8 u16 s16 u32 s32 u64 s64`, 바이트 차례는 `msb_first`/`lsb_first`, 워드 차례는 `msw_first`/`lsw_first`, 배율은 단위 표의 양(`0.01 V`)이다.
- 모델은 `ValueFormat::Decimal`에 필드 `register: Option<Register>`를 더한 것이다. 새 공개 타입은 `Register`, `RegisterWidth`, `Order`.
- 진단(토큰 전체 범위의 error 하나):
  - 배율·바이트 차례·워드 차례가 없음: `key-missing`
  - 폭과 워드 수가 맞지 않음(한 워드나 한 바이트에 워드 차례, 한 바이트에 바이트 차례): `key-conflict`
  - 단위 없는 배율, 인자의 차례나 반복, 빈 인자: `template-syntax`
  - 0 이하의 배율: `value-out-of-range`
  - 모르는 형·차례 낱말이나 단위: `word-unknown`
- `reg` 자리는 고정 폭이라 이웃 캡처와 구분자 없이 놓인다. 줄 프레이밍의 `reg`는 `template-type`이다.
- `FramingKind::ModbusTcp`(낱말 `modbus_tcp`). 복호 규칙:
  - terminator, opc, error_drain, checksum, stream: `key-conflict`
  - tcp가 아닌 `transport.kind`: `key-conflict`
  - `target.unit`: `key-conflict`
  - 답이 없는 `kick`: `key-conflict`
  - reply가 없는 verb(벤더 verb 포함): 그 표의 `key-missing`. reply가 잘못 쓰였으면 그 템플릿 진단만 둔다.
  - 바이너리 자리 규칙은 hex와 `reg`를 받는다.

`hbs_driver_std`
- 새 모듈 `register.rs`가 정확한 변환을 한다.
  - 보내기: 배율의 정수배가 아닌 값, 형의 범위 밖 값, 다른 차원의 값은 보내기 전에 거부한다.
  - 받기: 2의 보수와 차례를 풀고, 값은 정수 × 배율이다.
  - 손으로 지은 모순 `Register`는 쓰지 않는다.
- `format.rs`의 spell/parse와 `template.rs`의 고정 폭이 `reg`를 다룬다.
- `frame.rs`
  - `wrap`이 MBAP 머리를 붙인다(PDU 1~253바이트, 유닛 필수).
  - `stamp`가 트랜잭션 번호를 매긴다.
  - `decode_reply`가 트랜잭션·프로토콜·길이·유닛·기능 코드와 예외를 본다.
  - 요청 없이 부르는 `decode`는 TCP를 거부한다.
- `worker.rs`
  - 트랜잭션 번호를 쓰기 직전에 매긴다(첫 요청 1, 하나씩, 0xFFFF 다음 0).
  - 답의 끝은 MBAP 길이로 정한다(2~254 밖이면 실패하고 대응 상실).
  - 다른 트랜잭션의 답은 `outcome_unknown`과 원문이며 대응 상실로 둔다.
  - 예외 로그는 `Modbus TCP exception <코드>`다.
- `config.rs`
  - TCP의 `unit`은 벤치 장비의 값 하나이고 0~255다. 기본값은 없다.
  - TCP 프레이밍은 tcp 주소만 받는다.
  - 순수 함수 `unit`, `carrier`로 나눴다.
- `io::Answer.sent`: `device.open` 답의 `sent`가 번호를 매긴 실제 바이트를 싣는다. 정상 열기도 같은 원천으로 바꿨으며 SLCAN의 바이트는 그대로다.

문서
- `hbs_bench.md`: 32.1(표, 골격), 32.3의 형식 문장, 새 32.3.1, 32.5의 낱말 목록, 새 32.5.1, 32.8의 바이너리 자리 문장
- `hbs_driver_std.md`: 새 4.1, 6절 표 한 행
- `hbs_transport.md`: 1절 한 항목(새 표면 없음)
- `fixtures/README.md`: 새 절 `s9/register`(s9/new_project 뒤)
- 절은 모두 다루는 절의 하위 절이나 곁에 두었고 파일 끝에 붙이지 않았다.

새 손 기준 `fixtures/s9/register/`
- `formats.cases`, `values.cases`, `mbap.cases`
- `pack/pack.toml`, `pack/supply.driver.toml`
- `pack.digest`(`Get-FileHash`와 .NET `SHA256`으로 따로 셌다)
- `session.lines`
- 기존 루트 `fixtures/` 파일은 바꾸지 않았다(README에 절 하나만 더했다).

기존 시험을 바꾼 곳(기대값은 그대로)
- `hbs_bench` `tests/descriptors/templates.rs`: 독립 직렬기가 새 필드를 다루고, 속성 시험의 자리 표본에 `reg` 넷을 더했다.
- `hbs_driver_std` `tests/codecs/mod.rs`: 구조체 리터럴 하나에 `register: None`을 넣고 하위 모듈 둘을 더했다.
- `hbs_driver_std` `tests/runtime/mod.rs`: Layout 가족 `register`와 하위 모듈 하나를 더했다.

## 수용 기준별 근거

공통 규칙 4절
1. GEN-R-13: 고침과 시험은 위에 적었다. 범위 밖 몫(정수 레지스터, 적합성 상대)은 요청했다.
2. 판단(선언형만, 계층, 루프백만, 손 바이트)대로 계약 문서를 같은 커밋에서 고쳤다.
3. 사람이나 장비가 필요한 수용 기준은 없다. 소유자 확인 필요: 실제 Modbus TCP 장비나 게이트웨이와의 교환(실장비 미검증).
4. 핵심 gate `[gate] PASS (core: …)`. 아래 gate 출력에 원문이 있다.

지시의 수용 기준
1. **순수 해석**: `hbs_bench` `descriptors::registers`
   - `every_accepted_register_declaration_keeps_its_width_sign_orders_and_exact_step`: `ok` 9줄이 손 기대 `ValueFormat`과 같다.
   - `each_contradictory_or_incomplete_register_declaration_has_its_one_diagnostic`: `bad` 23줄이 네 문맥에서 손 종류의 진단 하나, 토큰 범위, 층으로 나온다. 모순 선언마다 한 줄이다(배율 없음, 바이트·워드 차례 없음, 한 워드의 워드 차례, 한 바이트의 바이트 차례, 단위 없는 배율 …).
   - `register_captures_are_fixed_width_so_adjacent_replies_need_no_separator`
2. **변환**: `codecs::registers::register_quantities_spell_and_read_exactly_the_hand_bytes_and_refuse_the_rest`
   - `values.cases`의 양방향 27줄: s16(0.01 V, 두 바이트 차례), s32(0.1 A, 네 바이트·워드 차례), u8·s8, 64비트 네 차례
   - 단위 환산 보내기 3줄
   - 거부 10줄(범위 6, 정수배 아님 3, 다른 차원 1)과 폭이 다른 답 3줄
   - `whole_binary_templates_place_each_register_at_its_fixed_width`: 한 요청과 답 안의 s16과 s32
3. **Modbus TCP**
   - `codecs::modbus_tcp::mbap_frames_match_the_hand_bytes_and_every_mismatched_header_field_is_refused`: `mbap.cases`의 요청 3, 답 1, 예외 1, 거부 8(트랜잭션 둘, 프로토콜, 길이, 유닛, 기능, 예외 길이, 짧음)
   - `runtime::modbus_tcp::…`: 실제 `hbs-driver-std.exe`를 127.0.0.1:0 루프백 시험 상대에 붙인다.
     - 유닛 없는 열기는 연결 전에 거부된다.
     - set, voltage, current, setpoint, safe off의 다섯 요청 바이트가 `session.lines`와 바이트로 같다(트랜잭션 1~5, 유닛 0xFF, 길이 필드).
     - 12.34 V와 2.5 A를 읽는다.
     - 트랜잭션 5로 온 넷째 답은 `outcome_unknown`과 원문 `000500000009ff030604d200190000`이다.
     - 그 뒤 정상 교환은 장비에 쓰지 않고 거부된다. 안전 지령은 쓰여 `commanded`가 참이다.
4. **기존 말뭉치와 드라이버 시험**
   - gate의 `hbs_bench`, `hbs_driver_std`(기존 런타임 19개 포함), `hbs_cli` 시험이 통과했다.
   - gate가 고르지 않는 하류 `hbs_files`, `hbs_plan`, `hbs_link`의 시험도 따로 돌려 모두 통과했다. `hbs_link` 프로세스 시험은 `hbs_testkit` 실행 파일을 먼저 지어야 돈다.

## 설계 결정과 이유

1. **`reg`는 새 `ValueFormat` 갈래가 아니라 `Decimal`의 넓힘이다.**
   - `hbs_link`의 `peer_text.rs`(`valid`, `render`)는 `ValueFormat`을 와일드카드 없이 맞춘다. `hbs_link`와 `hbs_plan`은 `Hex { width }`를 `..` 없이 맞춘다. 그래서 새 갈래나 `Hex` 필드는 범위 밖 크레이트의 빌드를 깬다. 핵심 gate는 이 크레이트들을 고르지 않으므로 병합 때 드러난다.
   - 범위 밖의 `Decimal` 패턴은 모두 `..`이고, 지어 쓰는 곳도 없다.
   - 뜻도 "선언된 단위의 양"으로 같다. 그래서 호스트 타입 검사(`hbs_plan`의 `(Decimal{unit,..}, Quantity(dim))`)가 손대지 않고 맞는다. 정수·enum 자리의 `reg`는 기존 binding 진단 "format does not accept"다.
   - 확인: 범위 밖 `hbs_cli` 시험 파일에 임시 시험을 셸(.NET 덧붙이기)로 넣어 돌렸다. 시험 팩은 진단 없이 통과했고, enum 자리의 `reg`는 `template-type`이었다. 그 뒤 `git checkout`으로 되돌렸고 커밋에 없다.
2. **정수 레지스터는 넣지 않았다.** 부호와 차례가 있는 정수 자리는 1의 이유로 `hbs_plan`과 `hbs_link`를 함께 고쳐야 한다. 지시의 "정수에 배율"은 이렇게 덮인다:
   - 순수 층: 단위 없는 배율(`reg(s16,msb_first,100)`)이 `template-syntax`다.
   - binding 층: 정수 자리의 `reg`는 기존 규칙이 거부한다.
   - "양에 배율 없음"은 `key-missing`이다.
3. **문법.**
   - `dec`처럼 위치 인자이고 공백이 없다.
   - 낱말이 서로 달라 자리 오류를 이름 붙일 수 있다.
   - 폭이 요구하는 차례는 모두 필수이고 그 밖은 금지다(기본값 없음).
   - 바이트 차례(16비트 워드 안)와 워드 차례를 따로 두어 ABCD, CDAB, BADC, DCBA를 모두 적는다.
   - `precision`은 배율의 소수 자릿수(받은 값의 자릿수)로 정했다.
4. **트랜잭션 번호는 IO 소유자(워커)가 쓰기 직전에 매긴다.**
   - 요청 바이트는 어댑터의 여러 길에서 미리 지어지므로, 번호를 쓰기 차례로 매기려면 이 자리여야 한다.
   - `wrap`은 번호 자리를 0으로 두고 `stamp`가 채운다.
   - 열기 답의 `sent`가 실제 바이트를 싣도록 `Answer.sent`를 더했다.
5. **답의 끝은 MBAP 길이로 정한다.** 예외 응답(9바이트)을 템플릿 길이 추측 없이 다루려는 것이다. 2~254로 묶었다.
6. **다른 트랜잭션의 답.** 버리고 다음 답을 기다리지 않는다(32.3). 이 요청의 진짜 답이 뒤에 올 수 있으므로 대응 상실(`tainted`)로 둔다.
7. **답 없는 `kick`과 reply 없는 verb를 복호에서 거부한다(modbus_tcp만).** TCP에서는 모든 요청에 답이 온다. 읽지 않은 답은 다음 교환을 "late bytes"로 깨뜨린다. RTU의 같은 성질은 기존 파일을 깨지 않으려고 바꾸지 않았다.
8. **유닛은 0~255이고 기본값이 없다.** MBAP 유닛 번호는 한 바이트다. 255(IP로 부르는 서버)를 가정하지 않는다.
9. **제품 템플릿은 더하지 않았다(지시 판단 5는 선택).** `hbs pack test`의 바이트 상대(`hbs_link`)가 `modbus_tcp`와 `reg`를 읽지 못해, 적합성을 돌릴 수 없는 템플릿을 싣게 된다. 대신 시험 팩을 `fixtures/s9/register/pack/`에 두었다.
10. **`decode`의 서명은 그대로 두었다.** 기존 시험을 바꾸지 않으려는 것이다. 요청 문맥이 필요한 길은 `decode_reply`이고 RTU 몫은 `decode`를 부른다.

## gate 출력

```
[gate] Selection: owners of changed files [hbs_bench, hbs_driver_std]; crate entries [hbs_cli]; readers of changed files [hbs_bench (fixtures/s9/register/formats.cases), hbs_driver_std (fixtures/s9/register/mbap.cases, fixtures/s9/register/pack.digest, fixtures/s9/register/pack/supply.driver.toml, fixtures/s9/register/session.lines, fixtures/s9/register/values.cases)]; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 11 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1435 file(s) from 29 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 536 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것

- 정수(`int`) 자리의 부호·바이트 차례 형식은 없다(32.3.1에 적었다). `hex(폭)`은 그대로 부호 없는 높은 바이트부터다. IEEE 754와 BCD 레지스터도 없다.
- 적합성 바이트 상대(`hbs_link`)는 `modbus_tcp`와 `reg`를 모른다(32.5.1에 적었다).
  - `peer_frame::binary`가 TCP를 빼고, `runner/opening.rs`는 `unit`을 RTU에만 준다.
  - `peer_text`는 `Decimal`을 십진 글로 그린다.
  - 그래서 이 둘을 쓰는 기술 파일의 `hbs pack test`는 실패한다(유닛 없는 열기 거부 등, 원인이 보이는 실패다). 통과를 주장하지 않는다.
- `hbs_plan`에서 `reg`를 정수·enum 자리에 쓴 경우의 시험은 범위 밖이라 두지 않았다(임시 확인만 했다).
- 실제 Modbus TCP 장비와 게이트웨이는 미검증이다. 시험은 127.0.0.1 루프백 상대뿐이다.
- 32.1의 `FramingKind` 표와 `ValueFormat` 골격에는 원래 SLCAN 갈래가 빠져 있었다. 이번에 `ModbusTcp`와 `register`만 더했다.

## 의존성과 lock 변경

없음.

## 리드에게 요청

1. `hbs_link` 적합성 상대에 `modbus_tcp`와 `reg`를 넣는 꾸러미. 넣을 것:
   - MBAP 프레이밍과 트랜잭션 대조
   - 러너의 TCP `unit` 전달
   - `peer_text`의 `reg` 정수 철자
   - `observations`의 기대 바이트
   - 그 뒤 Modbus 레지스터 장비의 제품 템플릿(템플릿(미검증))
2. 부호·바이트 차례를 가진 정수 레지스터 자리. `hbs_bench`(형식), `hbs_plan`(형식·타입 표), `hbs_link`(와일드카드 없는 맞춤 둘)를 함께 범위에 두어야 빌드가 깨지지 않는다.
3. `hbs_plan`(또는 `hbs_cli`의 `conformance_data`)에 시험 하나를 더할 것: `reg` 자리를 정수·enum 필드에 쓰면 binding 층 `template-type`이다. 이 꾸러미는 임시 시험으로만 확인했다.
4. (선택) `modbus_rtu`에도 답 없는 `kick`과 reply 없는 verb가 같은 문제(읽지 않은 답)를 가진다. 기존 파일 호환 때문에 바꾸지 않았다.

REPORT FX-FMT 9aac9e1274e3b9d45dd6da56333807affe99fe21 gate=PASS
