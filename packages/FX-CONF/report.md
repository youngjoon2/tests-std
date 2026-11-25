# FX-CONF 보고
- rev: 16 | package: FX-CONF | status: done
- branch: pkg/FX-CONF | commit: 90ae4ce7c9d41eb4a767ca79af75ca45be7d9c91 | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

## 변경 요약

**FX-FMT 요청 1, 판정 「계약 1」(적합성 상대가 `modbus_tcp`와 `reg`를 모름): 고침.**
- 시험:
  - `hbs_cli` `fx_conf::the_register_test_pack_and_the_modbus_tcp_template_pass_against_the_product_driver`
  - `hbs_cli` `fx_conf::modbus_tcp_copies_with_wrong_answers_fail_and_name_the_cause`
  - `hbs_link` `conformance::peer_tests::modbus::*` 넷
  - `hbs_link` `conformance::runner::tests::wrong_answers_are_made_from_the_held_reply_alone`
- 고치기 전 코드에서 실패하는 것. 기준 커밋에서 이 시험 팩을 돌리면 세 겹으로 막힌다.
  - `hbs_plan`이 sim reply의 `{v:reg(...)}`(text 상태)를 template-type으로 거부한다. 그래서 pack test가 시작 전에 오류다.
  - 그것을 지나도 러너가 TCP 장비를 unit 없이 연다.
  - 바이트 상대가 TCP를 줄 프레이밍으로 읽는다.
- 변이 확인. 모두 되돌렸다.
  - M1: 드라이버가 다른 트랜잭션의 답 뒤에도 대응을 지킴(`tainted = false`). 통과 시험이 `an exchange after the answer to another transaction was not refused before its write`로 실패했다.
  - M3: 러너가 TCP에 unit을 주지 않음. 모든 벡터가 열기에서 `Modbus TCP requires unit in 0..255`로 실패했다.
  - M4: 상대의 트랜잭션 순서 검사를 끔. `every_wrong_request_header_or_number_is_refused_with_its_cause`가 실패했다.

**FX-FMT 요청 2(부호와 바이트·워드 차례를 가진 정수 레지스터 자리): 고침.** 순수 해석, 계획, 드라이버, 적합성 상대를 함께 고쳤다.
- 시험:
  - `hbs_bench` `descriptors::registers::a_register_without_a_step_is_an_integer_of_its_width_sign_and_orders`, `a_hand_layout_is_consistent_only_with_the_orders_its_width_needs`, 넓힌 `each_contradictory_or_incomplete_register_declaration_has_its_one_diagnostic`(26줄)
  - `hbs_plan` `descriptor_contract::registers::an_integer_register_carries_an_int_only`, `a_sim_reply_writes_a_register_back_from_its_text_token_and_an_integer_from_an_int_state`
  - `hbs_driver_std` `codecs::registers::integer_registers_spell_and_read_exactly_the_hand_bytes_and_refuse_the_rest`, `an_integer_register_sits_at_its_fixed_width_in_a_whole_binary_template_only`
  - `hbs_link` `conformance::peer_tests::modbus::the_peers_integer_registers_are_the_hand_integers`
- 고치기 전: `reg(s16,msb_first)`는 순수 층의 key-missing이었다. 정수 레지스터 갈래가 없어서 위 시험은 모두 실패한다.

**FX-FMT 요청 3, 판정 「계약 3」(정수·enum 자리의 양 `reg`가 template-type이라는 시험): 시험을 더함. 동작은 이미 맞았다.**
- 시험:
  - `hbs_plan` `descriptor_contract::registers::a_quantity_register_in_an_int_or_enum_field_is_the_binding_layers_template_type`: 손으로 지은 기술 파일이다. 진단 하나, 토큰 범위, Binding 층을 본다.
  - `hbs_cli` `fx_conf::a_register_written_for_another_kind_of_field_is_the_binding_layers_template_type`: 실제 파일의 TOML 해석부터 std `supply@1`의 타입 검사까지다.
- 잡는 변이: 형식·타입 표가 배율 있는 `reg`로 int나 enum을 받거나, 진단이 binding 층을 떠나면 실패한다.

**지시 목표 4(제품 템플릿): 더함.**
- `templates/modbus_tcp_supply`(`템플릿(미검증)`, `template_status = "unverified"`, std `supply@1`, 지어낸 레지스터 지도)다. 실장비 값은 없다.
- 시험: `fx_conf::the_modbus_tcp_template_is_unverified_typed_and_its_digests_are_the_hand_ones`, 그리고 위의 통과 시험.

### `hbs_bench`(순수)
- 배율 없는 `{이름:reg(형,[바이트 차례,][워드 차례])}`는 정수 레지스터다. 낱말과 차례 규칙은 FX-FMT의 `reg`와 같다.
- 새 갈래 `ValueFormat::Integer { layout: RegisterLayout }`를 더했다.
- `Register`는 `{ layout: RegisterLayout, step }`이 됐다. `RegisterLayout { width, signed, byte_order, word_order }`와 `consistent()`를 새로 두었다.
- 이진 프레이밍이면 자리를 받고, 줄 프레이밍이면 template-type이다. 고정 폭이라 이웃한 캡처와 구분자 없이 놓인다.
- `fixtures/s9/register/formats.cases`를 판 2로 올렸다.
  - `bad|{v:reg(s16,msb_first)}|key-missing` 줄을 지웠다.
  - `int` 줄 여섯, 정수의 `bad` 줄 넷을 더했다.

### `hbs_plan`
형식·타입 표를 넓혔다.
- 배율 없는 `reg`는 int만 받는다.
- 배율 있는 것이든 없는 것이든 `reg`는 sim reply의 text 상태(캡처한 토큰)를 받는다.
- 배율 있는 `reg`를 int 상태로 쓰면 template-type이다.
- 두 레지스터의 거부 글을 따로 두었다(영어·한국어 짝).

### `hbs_driver_std`
- `register.rs`의 배치 함수가 이제 `RegisterLayout`을 받는다.
- 정수 레지스터를 짓고 읽는다(`spell_integer`, `read_integer`).
  - 범위 밖 정수는 보내기 전에 `rejected`다.
  - 폭이 다른 답은 실패다.
  - 손으로 지은 모순 layout은 쓰지 않는다.
- `format.rs`의 spell/parse와 `template.rs`의 고정 폭이 `Integer`를 다룬다.
- 범위 밖 거부 글은 `register count <n> is outside the register range …`가 됐다.

### `hbs_link`(적합성 상대와 러너)
- `peer_frame`
  - `binary`에 `ModbusTcp`를 넣었다.
  - MBAP를 짓고 읽는다: 프로토콜 0, 길이, 유닛 1, PDU 1~253.
  - `pack(text, framing, transaction)`은 Modbus TCP일 때만 번호를 받는다.
  - `numbered`, `transaction`, `MODBUS_UNIT`(RTU와 TCP 공통 1)을 더했다.
- `peer`
  - 열기 뒤 받은 마지막 번호의 다음만 받는다. 0xFFFF 다음은 0이다.
  - `opened()`가 번호를 다시 1부터 세게 한다. 선언 상태는 남는다.
  - 답은 요청의 번호를 싣는다.
- 새 모듈 `peer_register`: 상대 자신의 레지스터 철자다. 드라이버와 다른 위치 계산이다. `count`, `bytes`, `integer`를 둔다.
- `peer_text`
  - `reg` 캡처는 `2 × 폭`의 16진 숫자다.
  - text 상태는 토큰 그대로 쓴다.
  - 정수 레지스터는 int 상태와 count 사이를 오간다.
- `observations::template`: 양 `reg`의 기대 바이트를 상대의 철자로 짓는다. 장비의 거부(`rejected`)는 실패 글에서 따로 이름 붙인다.
- 러너
  - TCP의 `device.open.unit = "1"`
  - 열기 질의는 번호 1, 2다.
  - 안전 요청(명시·EOF)은 직전 번호의 다음부터다.
  - EOF 뒤 모델 질의는 상대의 다음 번호다.
- `failure_cases`: TCP는 잘못된 답 둘을 더한다.
  - 다른 트랜잭션의 답이면 `outcome_unknown`과 원문이고, 다음 정상 교환은 쓰기 전에 오류여야 한다.
  - 예외 답(기능 코드 + 0x80, 코드 4)이면 `rejected`이고, 다음 읽기가 자기 답을 읽어 독립 쌍둥이와 같아야 한다.

### 손 기준
- 새 파일:
  - `fixtures/s9/register/integers.cases`
  - `fixtures/s9/conformance/peer.cases`
  - `fixtures/s9/conformance/template.digests`
- 바꾼 기존 파일:
  - `fixtures/s9/register/formats.cases`: 판 2
  - `fixtures/s9/register/pack/supply.driver.toml`: `[sim]`과 머리 주석 세 줄을 더했다. 드라이버 바이트는 그대로다.
  - `fixtures/s9/register/pack.digest`: 다시 셌다. 같은 판 1이다.
- 다이제스트는 파일마다 `Get-FileHash`로 셌다. 팩은 정렬한 `file <경로> sha256:<값>` 줄을 메모리에서 `Get-FileHash -InputStream`과 .NET SHA256으로 따로 셌고 둘이 같았다. 파일은 쓰지 않았다.

### 문서
절은 모두 다루는 절의 하위 절이나 표 행으로 두었고, 파일 끝에 붙이지 않았다.
- `hbs_bench.md`: 32.1 골격, 32.3, 32.3.1(문장, 진단 표 한 행), 새 32.3.1.1, 32.5.1의 마지막 항목
- `hbs_plan.md`: 19.3 표 한 행, 새 19.3.1
- `hbs_driver_std.md`: 4.1 한 항목, 6절 표 한 행
- `hbs_link.md`: 「적합성 실행의 진단 수집」 아래 새 하위 절 「적합성 상대의 Modbus TCP와 레지스터」
- `hbs_cli.md`: 22.6 아래 새 22.6.1

## 수용 기준별 근거

공통 규칙 4절
1. 요청 1~3: 위에 고침과 시험 이름, 변이를 적었다. 시험은 모두 핵심 gate에서 돈다.
2. 계약 문서를 같은 커밋에서 고쳤다(위 「문서」).
3. 사람, 장비, 스크린샷, sleep이 필요한 수용 기준은 없다. 소유자 확인 필요: 실제 Modbus TCP 장비·게이트웨이와의 교환. 실장비 미검증이다.
4. 핵심 gate의 마지막 줄은 `[gate] PASS (core: …)`다(아래 원문).

지시의 수용 기준
1. **pack test 통과와 틀린 답의 실패.**
   - `fx_conf::the_register_test_pack_and_the_modbus_tcp_template_pass_against_the_product_driver`
     - `fixtures/s9/register/pack/`과 `templates/modbus_tcp_supply`가 `PackTestCode::Passed`다.
     - `base`와 `safety_eof` 모두 `자기 시뮬레이션과 일치`이고 `선언됨`은 없다.
     - 실제 `hbs-driver-std.exe`와 `hbs-sim.exe` 프로세스를 터널로 잇는다.
     - TCP의 잘못된 답 다섯 사례와 EOF 세 벡터를 포함한다.
   - `fx_conf::modbus_tcp_copies_with_wrong_answers_fail_and_name_the_cause`: 템플릿 사본 셋이 `Failed`이고, `declared_base` 실패 줄이 원인과 `received=` 원문을 담는다.
     - 예외 답 `84 02`: `the device refused the call (outcome rejected)`
     - 틀린 레지스터 값: `independent twin differs`
     - 길이가 다른 답: `reply does not match the whole declared template`
   - 트랜잭션 어긋남은 `[sim]` 사본으로 만들 수 없다. MBAP 머리는 상대가 짓기 때문이다. 대신 두 곳에서 원인과 함께 실패로 보인다.
     - 상대가 받은 요청 번호가 어긋나면 `peer: Modbus TCP request transaction N is not M, …`이다(peer.cases의 `refused`).
     - 러너가 다른 트랜잭션의 답을 넣으면 드라이버가 `outcome_unknown`과 대응 상실을 보여야 한다. M1 변이에서 그 실패를 확인했다.
   - "실제 `hbs.exe pack test`": 시험은 `hbs.exe pack test`가 부르는 `hbs_cli::pack_test`(main.rs 391행)를 시험 사례 폴더 아래 PC 저장 뿌리로 부른다.
     - 실행 파일을 끝까지 돌리면 이 PC의 실제 PC 저장소(%LOCALAPPDATA%)에 결과를 쓴다. 그래서 하지 않았다. 바꾸는 설정과 환경 변수는 없다.
     - 드라이버와 시뮬레이터는 실제 실행 파일이다. 기존 `pack_commands` 시험도 같은 방식이다.
2. **정수 레지스터의 해석·진단·변환이 손 기준과 같다.**
   - 손 기준은 `formats.cases`의 int·bad 줄과 `integers.cases`다: both 22, refuse 10, width 4.
   - 부호는 s8·s16·s32·s64의 음수로 본다.
   - 두 차례는 바이트·워드 차례의 네 조합이다.
   - `hbs_bench`, `hbs_driver_std`, `hbs_link`가 같은 손 값을 읽는다.
3. **정수·enum 자리의 양 `reg`가 template-type인 시험**: 위 요청 3의 시험 둘이다.
4. **기존 말뭉치, 드라이버, 적합성 시험이 그대로 통과한다.**
   - gate가 고른 크레이트의 시험 전부가 통과했다: `hbs_bench`, `hbs_plan`, `hbs_driver_std`(기존 runtime 21, FX-FMT의 `session.lines`·`replies.lines` 포함), `hbs_link`, `hbs_cli`(415, 기존 일곱 템플릿과 demo의 `pack_commands` 포함).
   - gate가 고르지 않는 하류 `hbs_files`, `hbs_sim`, `hbs_simhost`의 시험도 따로 돌려 모두 통과했다.

## 설계 결정과 이유

1. **정수 레지스터는 배율 없는 `reg`다.**
   - 지시대로 FX-FMT와 같은 낱말을 쓴다.
   - 순수 층은 자리의 타입을 모른다. 그래서 "양에 배율 없음"은 순수 층의 key-missing에서 binding 층의 template-type으로 옮겼다. 계획이 배율 없는 레지스터를 양 자리에서 거부한다.
   - 이것이 기준 `formats.cases`의 줄 하나를 바꿔서 판을 2로 올렸다.
2. **`Register`를 `layout + step`으로 나눴다.**
   - 정수와 양이 같은 배치를 공유한다. 네 필드를 두 타입에 겹쳐 두지 않으려고 나눴다.
   - `Register`의 필드를 쓰는 곳은 이 꾸러미 범위의 `hbs_bench`, `hbs_driver_std`(그 시험 포함)뿐이다. grep으로 확인했다.
   - `ValueFormat`을 와일드카드 없이 맞추는 범위 밖 크레이트는 없다. `hbs_workspace`는 `TemplatePart::Placeholder { name, .. }`만 쓴다.
3. **sim 상태의 레지스터는 토큰이다.**
   - 배율 있는 `reg`는 text 상태에 캡처한 토큰을 그대로 담고 그대로 쓴다. 이는 32.5의 "글 상태에는 받은 토큰 그대로"와 같다. sim에 산술이나 단위 변환을 만들지 않는다(설계 13장, 판단 1).
   - 정수 레지스터만 int 상태와 count 사이를 오간다. hex의 int 캡처와 같다.
   - 양을 count로 바꾸는 일은 러너의 기대 바이트(`observations::template`)에만 있다. 정확한 나눗셈이고 정수배가 아니면 실패다.
4. **상대의 레지스터 철자는 독립 구현이다.**
   - 드라이버는 높은 바이트부터 쓴 뒤 바꿔 넣는다. 상대는 유효 바이트마다 전송 위치를 계산한다.
   - 둘이 같은 손 기준(`values.cases`, `integers.cases`)을 따른다.
   - 공유하는 것은 기존처럼 `hbs_bench`의 문법 해석기와 `RegisterLayout::consistent`뿐이다(L-CONF-PARSER).
5. **TCP의 시험 유닛은 1이다(RTU와 같은 상수).**
   - IP 서버에 흔한 255를 쓰면 FX-FMT `session.lines`의 바이트와 겹쳐 보기 좋다. 하지만 열기의 unit을 쓰지 않고 255를 박은 드라이버를 잡지 못한다.
   - FX-FMT의 손 기준과의 일치는 대신 세 곳에서 본다: `mbap.cases`의 유닛 1 줄(번호 65535), `values.cases`, `integers.cases`.
6. **트랜잭션 번호는 상대가 독립으로 센다.**
   - 계약 32.5.1의 "장비가 받는 번호는 1부터 빈틈없이"를 상대가 직접 본다.
   - 열기마다(새 연결) 다시 센다. 드라이버도 열 때마다 IO 소유자를 새로 만든다.
   - 러너의 기대 바이트는 상대가 받아들인 마지막 번호에서 이어 센다.
7. **TCP의 잘못된 답 둘을 공통 오류 사례에 더했다.**
   - 32.5.1의 두 규칙을 드라이버가 지키는지 실제 프로세스로 본다: 다른 트랜잭션의 답은 대응 상실, 예외는 장비의 거부이고 대응을 유지한다.
   - 두 답은 붙잡은 답에서만 짓는다.
   - 기존의 "마지막 바이트를 뺀 답"도 그대로 둔다. MBAP 길이 때문에 reply_timeout 뒤 `outcome_unknown`이다.
8. **장비 거부를 따로 이름 붙인다.** `rejected` 결과는 예전에 `invoke outcome or fields differ`로 섞였다. 이제 `the device refused the call (outcome rejected)`다.
9. **FX-FMT 시험 팩에 `[sim]`을 더했다.** 상대는 `[sim]` 없이 돌지 않는다("peer: descriptor has no [sim]"). 드라이버는 `[sim]`을 실행하지 않으므로 FX-FMT의 바이트 기준은 그대로다. 다이제스트만 다시 셌다.
10. **제품 템플릿**
    - 부호 없는 16비트 레지스터 넷(0.01 V, 0.001 A)과 코일 하나다. 흔한 고정 배율 장비의 꼴이다.
    - `identify = "none"`이다. Modbus의 장비 신원(MEI 0x2B/0x0E)은 가변 길이라 템플릿 문법에 맞지 않는다.
    - 확인하지 못한 URL은 적지 않았다. Messaging Implementation Guide는 이름만 적었다.
11. **글의 언어.**
    - `hbs_plan`의 새 진단은 영어·한국어 짝이다(`human_text!`).
    - 적합성 실패 글과 상대 글(`peer: …`, `the device refused the call …`)은 기존 같은 종류의 글처럼 영어만이다. 기존 `StepFailure.detail.text`가 모두 그렇다. 이 종류를 두 언어로 바꾸는 것은 이 꾸러미 범위가 아니라고 보았다(리드에게 요청 5).
    - 새 화면 라벨은 없다.

## gate 출력

```
[gate] Selection: owners of changed files [hbs_bench, hbs_cli, hbs_driver_std, hbs_link, hbs_plan]; crate entries [hbs_cli]; readers of changed files [hbs_bench (fixtures/s9/register/formats.cases), hbs_cli (fixtures/s9/conformance/template.digests, templates/modbus_tcp_supply/pack.toml, templates/modbus_tcp_supply/supply.driver.toml), hbs_driver_std (fixtures/s9/register/integers.cases, fixtures/s9/register/pack.digest, fixtures/s9/register/pack/supply.driver.toml), hbs_link (fixtures/s9/conformance/peer.cases, fixtures/s9/register/integers.cases)]; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 13 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1759 file(s) from 33 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 570 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

(콘솔이 줄을 접어 낸 것을 이어 붙였다. 첫 gate 실행은 `hbs_bench` 시험 도우미 하나의 `unwrap`으로 clippy에서 실패했고, 고쳐서 다시 돌렸다. 커밋은 통과한 그 트리 그대로다.)

## 계약과 다른 점, 남은 것

- **`fixtures/README.md`(공통 규칙 3절로 고치지 않음).** 문서 2차가 옮길 설명이다. 모두 손으로 썼고 UTF-8, LF, 마지막 LF다.

  | 경로 | 판, 꼴 | 무엇 | 읽는 시험 |
  |---|---|---|---|
  | `s9/register/formats.cases` | `hbs-register-formats 2` | 판 2에서 `int` 줄(배율 없는 정수 레지스터의 형·차례)을 더하고 "배율 없음" key-missing 줄을 뺐다 | `hbs_bench` `tests/descriptors/registers.rs` |
  | `s9/register/integers.cases` | `hbs-register-integers 1` | 정수 레지스터 손 바이트. `both` 22(s8~s64 음수, 네 차례 조합, u 최대), `refuse` 10(범위 밖), `width` 4(다른 폭) | `hbs_driver_std` `tests/codecs/registers.rs`, `hbs_link` `tests/conformance_peer/modbus.rs` |
  | `s9/register/pack/supply.driver.toml` | `# hbs-descriptor 1` | 적합성 상대의 `[sim]`을 더했다. set의 토큰을 그대로 지니고, 켜졌을 때만 전압, 전류 0인 이상 무부하 모델이다 | 기존 시험과 `hbs_cli` `tests/fx_conf` |
  | `s9/register/pack.digest` | `hbs-driver-digests 1` | `supply.driver.toml`과 팩을 다시 셌다(세는 법은 FX-FMT와 같다) | `hbs_driver_std` `tests/runtime` |
  | `s9/conformance/peer.cases` | `hbs-conformance-modbus-peer 1` | 바이트 상대의 MBAP 세션(유닛 1, 번호 1~4), 다시 연 뒤 번호 1, 거부 12(번호·프로토콜·길이·유닛·짧음·PDU·규칙), 러너의 잘못된 답 5 | `hbs_link` `tests/conformance_peer/modbus.rs`, `tests/conformance_process/mod.rs` |
  | `s9/conformance/template.digests` | `hbs-template-digests 1` | `templates/modbus_tcp_supply` 두 파일과 팩의 SHA-256 | `hbs_cli` `tests/fx_conf` |

- **`conformance.md`(범위 밖).** 이 꾸러미의 규칙은 `hbs_link.md` 새 하위 절에 적었다. `conformance.md`에는 옮기지 않았다.
  - 7절 "RTU의 국번 1"을 TCP에도 넓혀야 한다.
  - 5절의 공통 declarations 검사에 TCP의 잘못된 답 둘을 더해야 한다.
  - 6절 "일곱 팩"은 이제 여덟이고, 표에 `modbus_tcp_supply` 행이 필요하다.
- **`fixtures/s4/transport/templates.digests`(범위 밖).** 판 2(일곱 팩)에 새 템플릿이 없다. 그래서 다이제스트를 `fixtures/s9/conformance/template.digests`에 따로 두었다. `hbs_cli` `conformance_data`의 일곱 템플릿 목록은 바꾸지 않았다.
- **`conformance/supply@1.vectors`(범위 밖, 선택).** 새 템플릿의 손 바이트 벡터는 없다. 필수 집합은 아니다(`conformance.md` 4절).
- 트랜잭션 어긋남을 `[sim]` 사본으로는 만들 수 없다(수용 기준 1의 설명).
- `reg` 자릿수의 상한(FX-FMT 검토의 계약 4)은 판정대로 보류다. 바꾸지 않았다.
- 실제 Modbus TCP 장비와 게이트웨이는 미검증이다. 시험은 메모리 터널과 기존 127.0.0.1 루프백 상대뿐이다. COM, HID, 벤더 DLL, 바깥 네트워크는 열지 않았다.
- 범위 밖 파일은 잠시라도 고치지 않았다. 변이 확인은 범위 안 파일(`hbs_driver_std/src/worker.rs`, `hbs_link/src`)의 임시 편집이었고 모두 되돌렸다. 커밋 차이에는 없다.

## 의존성과 lock 변경

없음.

## 리드에게 요청

1. 문서 2차: 위 표의 여섯 항목을 `fixtures/README.md`의 `s9/register` 절과 새 `s9/conformance` 절로 옮겨 주세요.
2. 문서 2차(계약): `conformance.md` 5·6·7절을 `hbs_link.md` 「적합성 상대의 Modbus TCP와 레지스터」에 맞춰 주세요. 고칠 것은 TCP 유닛 1, TCP의 잘못된 답 둘, 여덟째 템플릿이다.
3. 새 템플릿을 `fixtures/s4/transport/templates.digests`(판 올림)와 `hbs_cli` `conformance_data`의 템플릿 목록에 넣을지 정해 주세요. 지금은 FX-CONF의 별도 다이제스트로 확인한다.
4. (선택) `conformance/supply@1.vectors`에 `example.modbus_tcp_supply`의 손 바이트 벡터를 둘지 정해 주세요. 꼴은 `rtu_contact_bytes`와 같다.
5. 적합성 실패 글과 상대 글(`StepFailure.detail.text`)은 기존처럼 영어만이다. 공통 규칙 2.6의 "사람용 명령줄 글" 범위에 이 종류가 드는지 판정해 주세요.

REPORT FX-CONF 90ae4ce7c9d41eb4a767ca79af75ca45be7d9c91 gate=PASS
