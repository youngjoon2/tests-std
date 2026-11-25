# FX-FMT 검토
- reviewed_commit: 9aac9e1274e3b9d45dd6da56333807affe99fe21 | base: 4efc37c2c7285b744f55c3b9b3994882f5d08ce4 | verdict: 수정 필요

## 수행한 검증

- AGENTS.md(Instruction-Rev 16), `brief.md`, `scope.txt`, `report.md`, `packages/FR/fix-common.md`를 읽었다.
- n2에서 `git diff 4efc37c2...9aac9e12`(36 파일, +1669/-75)를 끝까지 읽었다. HEAD가 보고된 커밋과 같고 작업 트리가 깨끗하다.
- 범위: 바뀐 파일은 모두 `scope.txt`의 `path`에 맞는다. 보호 경로(`Cargo.toml`, `Cargo.lock`, `tools/`, `ops/`, `docs/design/` 등)는 바뀌지 않았다. `templates/`도 바뀌지 않았다.
- 손 기준을 손으로 다시 셈:
  - `values.cases` 43줄 전부. 2의 보수, 네 가지 바이트·워드 차례, 64비트 `0x0102030405060708 = 72623859790382856`, 단위 환산 3줄, 거부 10줄(범위·배율·차원), 폭 3줄.
  - `mbap.cases` 13줄. 길이 필드는 유닛과 PDU의 바이트 수이고, 거부 줄은 원인마다 필드 하나만 다르다.
  - `session.lines`의 다섯 교환.
    - FC16의 바이트 수와 길이 `0x0d`, 0.1 A s32 `lsw_first`의 `00 19 00 00`을 확인했다.
    - 넷째 답의 트랜잭션은 5다.
    - 다섯째 요청(안전 지령 off)의 번호도 5다. 거부된 `output`은 번호를 쓰지 않았다.
- `pack.digest`: 두 파일(`Get-FileHash`)과 팩의 다이제스트(.NET SHA256으로, 정렬한 `file <경로> sha256:<값>` 두 줄, 끝 LF)를 다시 셌다. 셋 다 같다.
- 바뀐 파일과 새 파일 모두 CR이 없고 LF로 끝난다.
- 범위 밖에서 쓰는 곳:
  - 기준 커밋과 현재 main(d8515c2e, FX-TWIN 병합 뒤)에서 범위 밖 크레이트를 찾았다. `ValueFormat::Decimal`을 짓거나 `..` 없이 맞추는 곳, `FramingKind`를 와일드카드 없이 맞추는 곳은 없다.
  - `fixtures/README.md`에서 FX-TWIN의 절과 이 꾸러미의 절은 서로 다른 자리에 있다.
- `hbs_plan` `descriptor/templates.rs`의 호환 표(`(Decimal{unit,..}, Quantity(dim))`, `bad` = TemplateType)를 읽었다. 계약 32.3.1의 "정수·enum·bytes 자리의 `reg`는 template-type"이 코드와 맞는다. 이것을 보는 시험은 없다.
- 실제 실행 경로: `hbs_cli` `bench/connection.rs`는 벤치 장비의 `unit`을 프레이밍과 관계없이 `device.open.unit`으로 넘긴다. 그래서 Modbus TCP의 unit이 드라이버에 닿는다.
- 안전:
  - 시험 상대는 `hbs_testkit::loopback_peer`다. 127.0.0.1에만 묶는다.
  - `config` 단위 시험의 `Serial { com: 3 }`과 `Usb(EXAMPLE0001)`은 순수 함수의 입력이다. 열지 않는다.
  - 바깥 주소, 실제 포트, private 값이 없다.
  - 근거는 공개 규격뿐이고, 가져온 코드는 없다.
- 주 checkout과 n2 모두 `git status`가 깨끗하다. 보고가 말한 범위 밖 임시 시험의 잔여 변경은 없다.
- cargo와 gate는 돌리지 않았다(지시).

## 수용 기준 대조

공통 규칙 4절
1. GEN-R-13: 고쳤고 시험 이름이 있다. 범위 밖 몫(정수 레지스터, 적합성 상대)은 요청했다. 충족.
2. 계약 문서를 고쳤다.
   - `hbs_bench.md`: 32.1, 32.3, 32.3.1, 32.5, 32.5.1, 32.8
   - `hbs_driver_std.md`: 4.1, 6절 표
   - `hbs_transport.md`: 1절
   - 충족. 배치 문제는 F4다.
3. 해당 없음. 실장비 확인은 보고의 "소유자 확인 필요"에 있다.
4. 보고에 `[gate] PASS (core: …)` 원문이 있다. 직접 돌리지는 않았다.

지시의 수용 기준
1. 순수 해석: 충족.
   - `descriptors::registers`가 `ok` 9줄을 손 기대 `ValueFormat`과 견준다.
   - `bad` 23줄을 네 문맥에서 진단 하나, 토큰 전체 범위, 층으로 본다. 모순 선언마다 한 줄이 있다.
   - `register_captures_are_fixed_width…`는 `variable()` 변이를 잡는다.
   - "정수에 배율"의 binding 층(정수 자리의 `reg`)에는 커밋된 시험이 없다. `hbs_plan`과 `hbs_cli`의 경로가 범위에 없어서이고, 보고의 요청 3이다.
2. 변환: 충족.
   - `codecs::registers`: both 27, send 3, refuse 10, width 3줄
   - s16 0.01 V는 두 바이트 차례, s32 0.1 A는 네 차례를 모두 본다
   - 배율의 정수배가 아닌 값, 범위 밖 값, 다른 차원의 값은 거부된다
   - 한 템플릿 안의 s16과 s32 자리
   - 손으로 지은 모순 `Register`의 거부
3. Modbus TCP: 충족.
   - `codecs::modbus_tcp`: 요청 3, 답 1, 예외 1, 거부 8줄과 선언 모순 12가지
   - `runtime::modbus_tcp`: 실제 `hbs-driver-std.exe`를 127.0.0.1 상대에 붙인다.
     - 다섯 요청 바이트를 journal과 견준다.
     - 트랜잭션 번호가 어긋난 답은 `outcome_unknown`이고 원문이 남으며 대응을 잃는다.
     - 그 뒤의 정상 교환은 쓰이지 않는다.
     - 안전 지령은 쓰인다.
   - 답의 끝을 MBAP 길이로 정하는 것과 예외 갈래는 시험이 잡지 못한다(F1).
4. 기존 말뭉치와 드라이버 시험:
   - gate가 고른 크레이트는 `hbs_bench`, `hbs_driver_std`, `hbs_cli`다.
   - 기존 시험의 기대값은 바뀌지 않았다. 구조체 리터럴의 `register: None`과 독립 직렬기의 넓힘뿐이다.
   - 하류 `hbs_files`, `hbs_plan`, `hbs_link`의 통과는 보고만 근거다.

## 결함

F1 [주요] `crates/hbs_driver_std/src/worker.rs` 666–679행, 518–533행의 Modbus TCP 갈래. 어긴 요구는 AGENTS 12절("시험은 동작이 깨지면 실패해야 한다")이고, 계약 `hbs_bench.md` 32.5.1과 `hbs_driver_std.md` 4.1이 적은 동작이다.
   - 666–679행은 답의 끝을 MBAP 길이로 정하고, 2..254 경계를 보고, 대응을 잃은 것으로 둔다.
   - 518–533행은 `Outcome::Rejected`와 로그 `Modbus TCP exception <코드>`를 낸다.
   실패 방식: 다음 변이 가운데 어느 것에서도 모든 시험이 통과한다.
   - `length = Some(6 + following)`을 지움
   - 2..254 검사를 지움
   - TCP 로그 갈래를 RTU 문구로 되돌림

   이유는 둘이다. runtime 시험의 다섯 답은 모두 길이가 "reply 템플릿 + 7"과 같아서 MBAP 길이를 쓰든 안 쓰든 결과가 같다. 예외 답과 길이 필드가 범위 밖인 답은 프레임 함수(`decode_reply`)의 시험에만 있다.

   변이 뒤의 관찰: reply 템플릿이 11바이트(`04 02 {v:reg(s16,msb_first,0.01 V)}`)인 읽기에 장비가 9바이트 예외 답 `00 02 00 00 00 03 ff 84 02`를 쓴다. 드라이버는 없는 2바이트를 기한까지 기다리고 `outcome_unknown`("absolute exchange deadline")을 내며 대응을 잃는다.

   기대: 이 답은 `rejected`이고, 로그는 `Modbus TCP exception 2`와 원문이다. 길이 필드가 0, 1, 255 이상인 답은 원문과 함께 `outcome_unknown`이고 다음 정상 교환이 거부된다. 이것을 보는 시험이 핵심 gate에 없다.

F2 [경미] `crates/hbs_driver_std/src/driver.rs` 352–354행과 391행. 계약 32.5.1은 "`device.open` 답의 `sent`는 번호를 매긴 실제 바이트다"라고 적는다.
   실패 방식: 열기의 `sent`를 다시 `action.bytes`(트랜잭션 자리 `00 00`)로 채우는 변이에서도 모든 시험이 통과한다. TCP 시험 팩은 `identify = "none"`이라 열기 답에 `sent`가 없고, 다른 열기 시험은 Modbus TCP가 아니다.
   관찰: identify 질의가 있는 `modbus_tcp` 기술 파일에서 열기 답의 `sent`에 실제로 쓴 `00 01 …` 대신 `00 00 …`이 기록돼도 실패하는 시험이 없다.
   기대: 실제로 쓴 번호 붙은 바이트가 `sent`에 남는다는 것을 시험이 본다.

F3 [경미] `crates/hbs_driver_std/src/worker.rs` 443–446행, 필드 주석 "The last Modbus TCP transaction identifier written"(70행 부근). 계약 32.5.1은 "트랜잭션 번호는 … 쓰기 직전에 매긴다. 첫 요청은 1, 그다음은 하나씩 크며"라고 적는다.
   실패 방식: 번호는 `one()` 첫머리에서 매겨진다. 쓰기 전에 끝나는 길에서도 번호가 소비된다.
   - `template::fixed_bytes` 거부
   - `write_marked` 안에서 명령 간격을 기다리는 동안의 취소나 기한(`not_sent`)
   관찰: 첫 요청이 간격 대기 중에 취소되면(`not_sent`) 실제로 처음 쓰인 요청의 트랜잭션은 2다. 그 뒤에도 쓰이지 않은 요청마다 번호 하나를 건너뛴다.
   기대: 계약 문장대로 쓰인 요청마다 1부터 하나씩 늘거나, 계약과 주석이 쓰이지 않은 요청도 번호를 소비한다고 적는다. Modbus의 대응에는 해가 없다.

F4 [경미] `docs/interfaces/hbs_bench.md` 1395–1415행. 어긴 요구는 fix-common 3절이다(새 절은 다루는 절의 하위 절로 둔다).
   실패 방식: 새 하위 절 32.5.1이 32.5의 중간, modbus_rtu 문단 바로 뒤에 들어갔다. 그래서 32.5의 기존 sim 문단이 제목상 "32.5.1 Modbus TCP" 아래에 놓인다.
   - "sim은 적합성 바이트 상대의 유일한 상태 선언이다…"
   - "C3b e의 작은 계약 보완…"과 그 목록
   - "이 보완은 templates/… 가 확인한다" 문단
   관찰: 제목으로 찾거나 절 번호로 인용하면 sim 규칙이 Modbus TCP 절의 일부로 읽힌다.
   기대: sim 문단은 32.5에 남고, 32.5.1에는 Modbus TCP 내용만 있다.

F5 [경미] 과정. 보고의 "설계 결정과 이유" 1의 확인 방법이다. 어긴 요구는 AGENTS 7절이다("고칠 수 있는 것은 scope.txt의 path 줄에 맞는 경로다. 범위 밖을 고쳐야 하면 멈추고 보고한다").
   실패 방식: 범위 밖인 `hbs_cli` 시험 파일에 임시 시험을 셸(.NET 덧붙이기)로 넣어 돌린 뒤 `git checkout`으로 되돌렸다고 보고한다. 지시는 PowerShell의 .NET 호출이 main에서 돌 수 있다고 경고했다.
   관찰: 이번에는 n2에도 주 checkout에도 잔여 변경이 없다.
   기대: 범위 밖 경로는 쓰지 않고 확인할 것을 요청으로 남긴다. 보고는 요청 3으로 이미 그렇게 했다.

## 계약의 문제

1. 적합성(`hbs pack test`)과 `reg`·`modbus_tcp`: 계약 32.5.1은 "적합성 통과를 주장하지 않는다"고 적는다. 그런데 코드 읽기로는 도구가 "쓸 수 없음(이유)"를 내지 않는다(정직성 7).
   - `hbs_link` `peer_text`와 `observations`는 `reg` 자리를 `Decimal` 십진 글로 맞추고 그린다.
   - `peer_frame::binary`는 TCP를 바이너리로 보지 않는다.
   - 러너는 `unit`을 RTU에만 준다.

   그래서 실패의 원인이 "적합성 상대가 이 형식을 읽지 못함"으로 이름 붙지 않는다. 기대 글과 받은 바이트의 불일치나 unit 없는 열기 거부 같은 다른 실패로 보인다. 범위 밖이고, 보고의 요청 1과 함께 다룰 일이다.
2. 판: 보고는 기술 파일의 판을 어떻게 다뤘는지 적지 않는다.
   - 변경은 계약 35와 `# hbs-descriptor 1` 안에서 더하기만 했고, 기존 파일은 그대로 읽힌다.
   - 새 문법을 쓴 파일을 옛 빌드가 읽으면 `word-unknown`("unknown template format", "unknown framing kind")으로 거부된다.
   - 판을 올리지 않은 것이 지시의 "판 규칙을 따르고"에 맞는지는 리드가 정한다.
3. 계약 32.3.1은 "정수·enum·bytes 자리의 `reg`는 binding 층의 template-type"을 사실로 적는다. 커밋된 시험은 없다(보고의 요청 3). 코드 읽기로는 `hbs_plan`의 호환 표가 그렇게 동작한다.
4. 32.3은 `dec`의 자릿수를 0~9로 적는다. `reg`의 `precision`은 배율의 소수 자릿수라 `Decimal::MAX_SCALE`(30)까지 갈 수 있고, 32.3.1에는 그 경계가 없다. 지금 이 값을 자릿수로 쓰는 곳은 `reg`를 지원하지 않는 `hbs_link`뿐이다.

## 확인하지 못한 것

- cargo와 gate를 돌리지 않았다. gate PASS와 하류 크레이트(`hbs_files`, `hbs_plan`, `hbs_link`)의 시험 통과는 보고만 근거다.
- 현재 main(d8515c2e)과 합친 트리의 빌드를 보지 못했다. 겹치는 생성자와 맞춤은 grep으로 찾았고 없었다.
- 실제 Modbus TCP 장비와 게이트웨이와의 교환은 실장비 미검증이다(소유자 확인 필요).
- 워커가 0xFFFF 다음에 0을 매기는 것은 `stamp` 수준(트랜잭션 65535와 0)에서만 시험한다. 워커의 `wrapping_add`는 코드 읽기로만 확인했다.
- 적합성 경로에 대한 계약의 문제 1은 코드 읽기로만 판단했다.

REVIEW FX-FMT 9aac9e1274e3b9d45dd6da56333807affe99fe21 verdict=수정 필요
