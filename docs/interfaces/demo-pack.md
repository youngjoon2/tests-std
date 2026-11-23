# 접점 30: 바깥 팩 `demo` 1부 (크레이트 없음)

계약 30의 설명 문서다(꾸러미 S2-C 계획 4절 계약 30, 부록 B D-5, 7.1절 행 g). 제품이 모르는 팩 `demo`와 그 팩을 쓰는 프로젝트의 파일, 그 파일에서 손으로 지은 Rust fixture, 그 파일이 증명하려는 것을 적는다. 코드가 없는 계약이다: 파일은 `fixtures/s2/demo/`에, fixture는 세 크레이트의 `src/fixtures/`에 있다.

- 하는 일: 이름공간 타입과 그 쌍둥이, 팩 차원의 단위, 프로필의 이름 붙은 한계에 묶이는 한계 종류, 사건, 그룹 명령을 가진 바깥 팩 하나를 데이터로 준다. 2단계의 모든 N 차선 크레이트가 이 팩을 std 팩과 같은 길로 적재, 검사, 실행, 기록해야 한다(ACC-2.6, PCK-11).
- 하지 않는 일: 제품 코드에 아무것도 더하지 않는다. 이 팩의 이름, 타입, 단위, 명령을 아는 제품 코드는 없어야 한다(5절의 증명 규칙).
- 상태: 1부(2단계)의 파일, 다이제스트, fixture, 계약 행의 시험이 있다. 기록과 대화록(`runs/`, `transcripts/`)은 꾸러미 S2-C3의 행 j1, j2가 썼다. 그 파일을 읽고 돌리는 본문은 9절의 구현 꾸러미가 채운다.

## 1. 근거

| 이 문서의 내용 | 온 곳 |
|---|---|
| 제품이 모르는 `demo` 팩: 이름공간 타입과 쌍둥이, 기술 파일 드라이버와 `[sim]`, 그룹 명령, 나중에 코드 명령. 2, 3, 5단계에서 창 없이 적재, 검사, 실행, 기록 | 설계 12장 "바깥 팩 fixture". `requirements.md` PCK-11, ACC-2.6 |
| 파일 목록과 내용, 프로젝트 자리에 둔 팩, 증명 규칙, Rust fixture의 이름 | 꾸러미 S2-C 계획 4절 계약 30(부록 B D-5 전부), 1.2절, 1.3절(`demo_fan`, `demo_fan_limit`) |
| 매니페스트, 프로젝트 파일, 프로필, 모델의 꼴 | 계약 23(`hbs_bench.md` 16, 23, 24절), 계약 24(`hbs_bench.md` 5.1절) |
| 타입 파일의 꼴, 쌍둥이의 글, 단위 선언 | 계약 24(`hbs_catalog.md` 16절) |
| 레지스트리의 자리, 상태, 고정, 내용 다이제스트, 그룹 명령 | 계약 26(`hbs_catalog.md` 23절, `hbs_files.md` 20절, 29절) |
| 코드가 없는 팩은 상태와 상관없이 선언을 낸다 | 결정 OD-4 (b), [ADR 0028](../adr/0028-stage-2-contract-decisions.md) A |
| 사용자 자리는 2단계에 읽지 않는다. 3단계의 명령줄은 프로젝트가 고정한 팩만 읽는다(계약 변경 S3-CS): 이 프로젝트는 사용자 자리의 팩을 고정하지 않는다 | 결정 OD-62 (a), ADR 0032 H |
| 시나리오가 피하는 정적 경고(`needs-hold`, `window-from-send`)와 창의 시작 | 설계 6.5절, 6.9절. 꾸러미 S2-C 계획 부록 A(`part-lang.md`) 1.2절 |

계획과 부록의 글자가 정하지 않아 이 문서가 정한 것은 11절에 모았다. 주도 세션의 확인을 기다린다.

## 2. 파일

모두 `fixtures/s2/demo/` 아래다. LF, BOM 없음, 끝 줄바꿈 하나, 탭과 줄 끝 공백이 없다. 바이트와 줄은 `wc -lc`로 셌다. 다이제스트는 Git Bash의 `sha256sum`과 `Get-FileHash -Algorithm SHA256`으로 따로 계산했고 같았다.

| 파일 | 바이트 | 줄 | sha256 | 글의 fixture |
|---|---|---|---|---|
| `hbstudio.toml` | 58 | 7 | `4ea573e9acb1c62b2c535eb92ebecd85b2dc69f65c1add12f8ed6af3f680fec8` | `hbs_bench::fixtures::TEXT_PROJECT_DEMO` |
| `.hbstudio/packs/demo/pack.toml` | 227 | 12 | `0aa968704d6dca57153db43010eee243bf5ef279999e1f727d5497f6a606f78c` | `hbs_bench::fixtures::TEXT_MANIFEST_DEMO` |
| `.hbstudio/packs/demo/types/fan.type.toml` | 1344 | 65 | `c952313b7dd84449afa374ab05d74245d3c0bb9c3ef84d504613ade544d683da` | `hbs_catalog::fixtures::TEXT_DEMO_FAN_TYPE` |
| `.hbstudio/packs/demo/commands/fan.hbt` | 178 | 6 | `060eceaf8c046737744808c938d4b27c351295b58ecf08c2dafe2994944c0a25` | `hbs_script::fixtures::TEXT_DEMO_SPIN_UP` |
| `duts/rig_a.dut.toml` | 311 | 22 | `405f9cfddf7cc428213d234641b4896e9878226cda75b8036705c206f2c597f1` | `hbs_bench::fixtures::TEXT_DUT_RIG_A` |
| `duts/rig_a.sim.toml` | 172 | 6 | `1341610dd544030fe3d7f72270901a28fae821faea677426eaf8f2d15d578176` | `hbs_bench::fixtures::TEXT_SIM_RIG_A` |
| `tests/fan.hbt` | 617 | 26 | `d7ca76f95b9019311c44f92d360df475aa637dd4958530627b3f0a85329b060a` | `hbs_script::fixtures::TEXT_DEMO_FAN` |
| `tests/fan_limit.hbt` | 184 | 5 | `05fc17af876d7d5e70676cadccee7f31a2951e28ac3af10aa74dff617a7cc0ca` | `hbs_script::fixtures::TEXT_DEMO_FAN_LIMIT` |

- TOML 파일 다섯은 주석이 없다. 타입 파일만 ASCII 밖의 글자를 갖는다: 뿌리의 `title`, `help`와 `set_speed`의 `help`(한국어). 나머지 TOML은 ASCII다. `.hbt` 셋의 `about` 줄은 한국어다.
- `schema = 1`은 스키마에 판 필드가 있는 파일(프로젝트 파일, 프로필, 모델)의 첫 줄이다. 매니페스트에는 `schema`가 없다(`hbs_bench.md` 24절). 타입 파일의 판은 `type`의 major다.
- 주소, 포트, 시리얼, 사용자 경로가 없다. 값은 지은 것이고 어떤 팬의 것도 아니다.

## 3. 파일의 내용

### 3.1 프로젝트 파일 `hbstudio.toml`

`schema = 1`, `[pack]`의 `demo = "=0.1.0"`, `[type]`의 `"demo.fan" = 1`. std 팩과 std 타입은 고정하지 않는다. 그래서 `find_project`가 이 폴더를 프로젝트로 찾고, 프로젝트 자리 `.hbstudio/packs/`에서 팩 `demo`를 찾고, 고정이 맞는다(`PinFit::Fits`).

### 3.2 매니페스트 `pack.toml`

`id = "demo"`, `version = "0.1.0"`, `host_api = "^1"`, `license = "MIT"`, `files`(자신, `types/fan.type.toml`, `commands/fan.hbt`, 이 차례), `[[type]]` 하나(`types/fan.type.toml`), `[[command]]` 하나(그룹 꼴: `id = "demo.spin_up@1"`, `file = "commands/fan.hbt"`). 드라이버와 코드가 없으므로 `has_code`는 거짓이고, 2단계에 이 팩은 상태(`not_enabled`)와 상관없이 선언을 낸다(OD-4 (b)). 경로와 id는 `hbs_bench.md` 24절의 규칙을 지킨다(모두 나열됨, `/`, 팩 id로 시작하는 id).

### 3.3 타입 파일 `types/fan.type.toml`

`hbs_catalog.md` 16.5절의 키로 썼고, 줄은 뿌리 키, 단위, 동작, 읽기, 쌍둥이의 차례다. `hbs_catalog::fixtures::demo_fan_v1()`이 S2-N6 뒤의 `decode_type`이 `rpm`이 든 단위 표로 낼 값이다.

| 무엇 | 선언 |
|---|---|
| 뿌리 | `type = "demo.fan@1"`, `title`, `help`, `per_channel = false`, 고정 안전 상태 `{ verb = "stop", confirm = "state == stopped" }`, `limit_kinds = ["speed"]` |
| 단위 | `[unit.rpm]`: `dimension = "demo.rotation"`(팩 차원의 한정 이름), `factor = "1"`. 이 팩의 유일한 단위다 |
| 동작 | `set_speed(speed)`: `setpoint`, 인자 `speed`는 `demo.rotation`이고 한계 종류 `speed`에 대어진다. 도움말이 있다. `start`: `energize`, `stop`: `de_energize`, 둘 다 `state`로 확인하고 상태 쌍 `running`이다 |
| 읽기 | 레벨 `speed`(`rpm`, `measured`, 100 ms), 레벨 `state`(`stopped`, `running`, `setpoint_readback`, 100 ms), 사건 `alarm`(필드 `code` 정수와 `text` 글, 기본 필드 `code`, `measured`) |
| 쌍둥이 | 상태 `target`(`0 rpm`), `state`(`stopped`). `set_speed`는 `target = {speed}`, `start`는 `state = running`, `stop`은 `state = stopped`. 읽기 `speed`는 `state == running`일 때 `target`, 아니면 `0 rpm`. 읽기 `state`는 `state`. 정격 `speed`의 최대 `5000 rpm` |

- 쌍둥이는 `alarm`을 내지 않는다. 경보는 DUT 모델 `rig_a`의 규칙이 낸다(3.6절). 쌍둥이 규칙, 표, 그룹, 스트림이 없다.
- 완전성(`hbs_catalog.md` 16.9절): 안전 동작 `stop`, 그 확인 읽기 `state`, `confirmed_by`가 이름 붙인 `state`에 항목이 있다. 쌍 규칙(16.3절): 쌍 `running`에 동작 둘이 있고 안전 동작 `stop`이 그 안에 있다. `start`가 (역할, 채널)에 보유 `running`을 잡고 `stop`이 놓는다.
- 효과(16.2절): 고정 안전 상태이므로 어느 역할에서나 `start`는 `energize`, `stop`은 `de_energize`, `set_speed`는 `setpoint`다.

### 3.4 명령 파일 `commands/fan.hbt`

```
group spin_up
  about 팬을 정한 속도로 돌린다
  param fan demo.fan
  param speed demo.rotation in 0 rpm .. 5000 rpm = 1000 rpm
  fan.set_speed speed=$speed
  fan.start
```

- 그룹 이름은 매니페스트 id `demo.spin_up@1`의 마지막 조각이다. 부르는 쪽은 `call demo.spin_up`이다(설계 6.8절).
- `build`가 이 글로 만드는 명령이 `hbs_catalog::fixtures::demo_spin_up()`이다(`hbs_catalog.md` 23.6절): 도움말은 `about`의 글, 인자 `fan`은 `ValueType::Role(demo.fan)`이고 필수, 인자 `speed`는 `Quantity(Pack(demo.rotation))`이고 범위 `0 rpm ..= 5000 rpm`, 기본값 `1000 rpm`이라 필수가 아니다. 효과는 줄의 차례로 `Derived([setpoint, energize])`다.
- 그룹은 보유 `running`을 잡은 채 끝난다. 그것을 놓는 것은 부른 쪽이다(3.7절의 각 테스트의 `teardown`).

### 3.5 프로필 `duts/rig_a.dut.toml`

`schema = 1`, `name = "rig_a"`, `sim = "rig_a.sim.toml"`, `safe_order = ["cooler", "main"]`, `[rail.vbat]`(12 V, 11~13 V, 2 A), `[limit.fan_speed]`의 `max = "3000 rpm"`, 역할 `cooler`(타입 `demo.fan`, `[role.cooler.limits]`의 `speed = "fan_speed"`), 역할 `main`(타입 `supply`, `feeds = "vbat"`). 팩 역할이 std 역할 옆에 있다.

- `limit(cooler, speed)`는 `Bound { max: 3000 rpm, origin: "limit.fan_speed.max" }`, `limit(main, voltage)`는 레일의 한계다(`hbs_bench.md` 3절). 실효 한계는 정격 5000 rpm과의 교집합이므로 3000 rpm이고 그 출처는 한계다(`intersect`, 21절).
- `3000 rpm`은 그 실행의 단위 표(제품 단위와 `rpm`)로 읽는다. 표에 `rpm`이 없는 복호기는 `unit-unknown`이다.
- `hbs_bench::fixtures::dut_rig_a()`가 S2-N7 뒤의 복호기가 낼 프로필이다.

### 3.6 모델 `duts/rig_a.sim.toml`

`schema = 1`과 규칙 하나: `when = ["cooler.state == running", "cooler.speed >= 2800 rpm"]`, `after = "200 ms"`, `emit = { role = "cooler", alarm = { code = "7", text = "overspeed" } }`. 팬이 2800 rpm 이상으로 돌기 시작하고 200 ms 뒤에 `cooler`가 사건 `alarm`(코드 7, 글 `overspeed`)을 한 번 낸다(규칙이 살아 있음이 되는 순간, `hbs_sim.md` 6.4절). `hbs_bench::fixtures::sim_rig_a()`가 S2-N7 뒤의 복호기가 `rpm`이 든 단위 표로 낼 모델이다.

### 3.7 시나리오의 테스트 파일

**`tests/fan.hbt`(시나리오 `demo_fan`, 실제 시뮬레이터, 프로필 `rig_a`).** 파일 준비가 `main`을 정격 전압과 1 A로 켜고 파일 정리가 끈다. 테스트 둘:

| 테스트 | 줄 | 기대하는 경과 |
|---|---|---|
| `Spin up` | `call demo.spin_up fan=cooler speed=1200rpm`과 그 아래 `within 1 s`: `expect cooler.speed in 1100 rpm .. 1300 rpm for 200 ms`, `never cooler.alarm`. 정리 `cooler.stop` | 그룹이 `set_speed`와 `start`로 펼쳐진다. 창은 그룹이 끝난 순간부터다. 속도는 `start`부터 1200 rpm이고 창 안에서 바뀌지 않으므로 `for 200 ms`는 통과(부록 C L2). 1200 rpm은 2800 rpm 아래라 경보가 없으므로 `never`는 창 끝에서 통과(관측이 완전할 때). 정리가 보유 `running`을 놓는다 |
| `Alarm above 2800 rpm` | `call demo.spin_up fan=cooler speed=2900rpm`과 그 아래 `within 1 s`: `expect cooler.alarm.code == 7`. 정리 `cooler.stop` | `start`의 순간 모델의 조건이 성립하고 200 ms 뒤에 경보가 난다. 창 안이므로 통과. 2900 rpm은 한계 3000 rpm 아래다 |

정적 검사(계약 25)에서 이 파일에 기대하는 진단은 경고 하나다: 16행 `never cooler.alarm`의 `stimulus-unconfirmed`(범위는 키워드 `never`, 357..362). `call` 줄이 펼친 `fan.set_speed`에는 확인 읽기가 없어 창이 붙은 자극이 확인되지 않으므로, 그 창의 `never`가 이 경고를 받는다(`hbs_plan.md` 3.6절, 4.13절). 이 판단은 계약 25의 행 h1이 정했고 주도 세션이 기대 진단으로 받았다(꾸러미 S2-C 결정 29절의 3). 이 절의 앞 판("기대하는 진단은 없다", 꾸러미 S2-C2 검토 F30)을 이것이 대신한다. 기록에서는 그 `never`의 판정 줄이 주석 `stimulus_unconfirmed`을 지닌다(`hbs_record.md` 4.2절, 16.5절). 그 밖에 이 글이 견준 경고 둘은 서지 않는다.

- `needs-hold`(설계 6.9절, 부록 A 1.2절의 "`expect C` in a window"): 창 안에서 레벨을 범위나 차례로 보는 `expect`에 `for`가 없을 때다. 이 파일의 그런 줄은 `expect cooler.speed in …` 하나이고 `for 200 ms`가 있다. `expect cooler.alarm.code == 7`은 사건이고 `==`다.
- `window-from-send`(설계 6.5절: `always`와 `never`를 지연 없이 동작 줄에 붙이면 보낸 순간부터 판정한다): `never cooler.alarm`의 창은 `call` 줄에 붙었고, 그 창은 call이 끝난 순간부터 열린다(설계 6.5절의 표). 보낸 순간부터 판정하는 창이 아니다.

`hbs_script/tests/s2_scenarios`가 첫째를 스크립트에서 잡는다(`demo.fan`의 레벨 `speed`, `state`를 3.3절대로 이름으로 든다). 계약 25의 다른 검사까지 든 답은 그 계약의 계획 fixture(행 h1의 `plan_demo_fan()`, `fixtures/s2/plans/demo_fan.plan`의 `diagnostic` 줄)다.

실행의 끝 안전화는 선언한 `safe_order`(`cooler`, `main`)를 따른다. 기록 머리의 팩 목록에 `demo`(`not_enabled`)와 `std`(`product`. 계약 변경 S3-CS의 재발행 전에는 `product_unverified`와 사용자 자리의 `not_read` 항목)가 들고, 단위 선언 `rpm`이 든다(`hbs_record.md` 4.2절). 기대하는 종료 코드는 0이다. 기록과 대화록은 행 j1, j2가 손으로 쓴다(`runs/demo_fan.run.jsonl`, `transcripts/demo_fan.transcript`). 행 j1이 기록을 썼다(`hbs_record.md` 16.5절): 42줄이고 종료 코드는 0이다. 안전 계획은 `cooler`(채널이 없는 타입이라 채널은 끝점 id `twin`, 목표 `stop`), 그다음 `main`(채널 `1`, `off`)의 차례로 저장된다. 파일 준비가 `main.set`(12 V, 1 A), 사전 조건 읽기, `main.on`이다. 테스트마다 `call demo.spin_up`의 범위 안에 팩 명령 파일 `commands/fan.hbt`의 5행 `set_speed`와 6행 `start`가 오고, 호출이 끝난 순간 창이 열린다. 첫 테스트는 `cooler.alarm`을 구독하고(`s1`) 16행에 장벽을 친 뒤, 속도 표본 0, 100, 200 ms(1200 rpm)로 15행의 `for 200 ms`가 통과하고, 1 s에 16행의 `never`가 주석 `stimulus_unconfirmed`과 함께 통과한다. 둘째 테스트는 장벽만 치고(`mark_seq` 0), 1.2 s의 경보 `{code 7, text "overspeed"}`(`s1`의 `seq` 1)로 24행이 통과한다. 정리마다 `cooler.stop`, 파일 정리가 `main.off`이고, 끝 안전화가 `cooler`, `main`의 차례로 둘 다 `confirmed`다. 실행 입력 다이제스트는 `test`, `dut`, `sim`, `registry` 네 줄의 `sha256:b2054f0a091ecc5774869f10ffb3f407f9be903a0fa7ea1b182e87b05ef38ebc`다. 행 j2가 대화록을 썼다(`hbs_wire.md` 20절): 67줄이다. 시뮬레이터의 입력은 `rig_a.dut.toml`, `rig_a.sim.toml`, 타입 파일 둘(`fan.type.toml`, std `supply.type.toml`)과 `rpm`의 단위 입력이고, `initialize`는 그 두 타입 파일의 타입 집합 다이제스트 `1f711e6b41ac9cf75fca037c7086d0bcd0b9725ea8b2de23d54d3ea118282bd8`를 적는다. `cooler`의 열기 답은 `groups` `[]`, `channels` `["twin"]`, `ratings` `{"items":[{"kind":"speed","max":{"value":"5000","unit":"rpm"}}]}`다. 둘째 테스트의 `sim.advance`는 창 끝 2 s를 물어 1.2 s의 경보 메시지에서 일찍 멈춘다.

**`tests/fan_limit.hbt`(시나리오 `demo_fan_limit`, `hbs.exe`, 자식을 띄우지 않는다).** 테스트 하나의 동작 `cooler.set_speed speed=3500rpm` 하나. 3500 rpm은 묶인 한계 3000 rpm을 넘으므로 무엇도 돌기 전에(정적 검사, 계약 25) 거부되고, 그 거부는 `limit.fan_speed.max`를 출처로 든다. 기록은 행 j1이 썼다(`runs/demo_fan_limit.run.jsonl`, `hbs_record.md` 16.5절): 머리, `refused`, 꼬리의 세 줄이고 종료 코드는 2다. 머리에 팩 목록(`demo` `not_enabled`, `std` `product_unverified`, 사용자 자리 `not_read`)과 단위 선언 `rpm`이 들고, 거부의 `exceeded`는 한계 항목 `limit.fan_speed.max`, 한계 종류 `speed`, 3000 rpm, 3500 rpm, `arg:speed`다. 기대하는 진단은 이 오류 하나다(`fixtures/s2/plans/demo_fan_limit.plan`).

## 4. 다이제스트 파일 `fixtures/s2/digests/demo.txt`

LF, BOM 없음, ASCII, 끝 줄바꿈 하나. 첫 줄 `hbs-digests 1`. 그다음 블록이 이어진다. 블록은 줄 `sha256:<16진수 64자>`, U+0020 둘, 이름표로 시작하고, 그 뒤에 U+0020 둘로 시작하는 줄들이 해시한 글이다(`registry.txt`의 꼴, `hbs_files.md` 29.4절). 해시한 글이 없는 블록은 이름표가 저장소에서의 경로인 파일의 다이제스트다(`example.txt`의 줄과 같은 꼴).

| 블록 | 해시한 것 | 값 |
|---|---|---|
| 2절의 표의 차례로 파일 여덟 | 그 파일의 바이트 | 2절의 표 |
| `pack demo 0.1.0` | 나열된 파일 셋의 `file <경로> <다이제스트>` 줄, 정렬(`hbs_files.md` 20절) | `bb9672f60ff1c97c36b7ae7bb7d6835a048615d862b34261346b5448fa97d024` |
| `registry demo` | `pack demo 0.1.0 <위의 값>`, `pack std 0.3.0 <std 팩의 값>`, `pin demo.fan 1`, 정렬(`hbs_files.md` 29.2절) | `c385be2e275956c9531ca70567026fd07ccf96ecb0600ddfa7aceb6c8a327461` |

- `registry demo`는 데모 프로젝트에서 `load_registry`와 `Registry::build`가 낼 레지스트리(제품 자리의 std 팩과 프로젝트 자리의 `demo`, 둘 다 고름)의 내용 다이제스트다. 실행 입력 다이제스트의 `registry` 줄이 된다.
- std 팩의 값은 `registry.txt`의 `pack std 0.3.0` 블록의 값이다(지금 `6f939e5a06bfba8cd2b2597e22902e12956425634f41dd7569624faa3c83624a`). std 팩의 파일이 바뀌면 이 블록의 둘째 줄과 값이 함께 바뀐다(꾸러미 S2-C2 수정 회차에서 std 타입 파일 셋이 바뀌어 다시 냈고, 계약 변경 S2-C4에서 `debugger.type.toml`의 `reset` 항목으로, 계약 변경 S3-CS에서 std 개정 0.3.0으로 다시 냈다).
- 만든 방법: 해시한 글을 `printf`로 임시 파일에 써서 Git Bash의 `sha256sum`과 `Get-FileHash -Algorithm SHA256`으로 따로 계산했고 같았다.

## 5. 증명 규칙

`crates/*/src/` 아래에서 `src/fixtures/` 밖의 어떤 파일도, `packs/` 아래의 어떤 파일도(std 팩의 제품 자리) 이 팩의 id(`demo`), 타입(`demo.fan`), 단위(`rpm`, 차원 `demo.rotation`), 명령(`demo.spin_up`)을 적지 않는다. 전환 꾸러미 S2-CX 전에는 std 팩을 옮겨 둔 `fixtures/s2/packs/std/`도 이 규칙에 들었다. S2-CX가 그 팩을 같은 바이트로 `packs/std/`에 옮겨 그 자리는 없다. 시험과 fixture는 적어도 된다. 그래야 이 팩이 통과하는 것이 제품이 일반적이라는 증거가 된다(설계 12장 "범용성이 수용 기준이 된다").

- 검색(저장소 뿌리에서):

  ```
  grep -rn -E "\bdemo\b|spin_up|\brpm\b|demo\.rotation|demo\.fan" crates/*/src packs | grep -v "/src/fixtures/"
  ```

  계약 행(행 g)과 계약 변경 S2-C4의 커밋에서는 std 팩이 아직 옮겨 둔 자리에 있어서 `fixtures/s2/packs/std`도 경로에 넣어 돌렸다. 행 g의 커밋에서 결과는 `crates/hbs_schema/src/unit.rs`의 두 자리뿐이다: 30줄의 문서 주석(``A dimension a pack declares, by its qualified name (`demo.speed`)``)과 414줄부터의 `#[cfg(test)]` 모듈(시험이라 허용된다). 문서 주석은 이 팩의 차원(`demo.rotation`)이 아닌 예를 들지만 팩 id `demo`를 적는다. `hbs_schema`는 이 행의 범위 밖이라 고치지 않았다(꾸러미 S2-C2 보고의 요청). 행 f가 `crates/hbs_catalog/src/command.rs`의 문서 주석에 예로 쓴 `demo.spin_up`은 이 행이 `acme.adc_read`(설계 6.4절의 예)로 바꿨다.
- 계약 변경 S2-C4의 커밋에서 같은 검색의 결과: `hbs_catalog`(`src`), `hbs_files`(`src`), `hbs_bench`(`src`)와 `fixtures/s2/packs/std/`(그때의 std 팩 자리)에는 없다. `hbs_catalog.md` 16.4절의 예는 `acme.speed`로 바꿨다(꾸러미 S2-C 결정 23절의 18). 꾸러미 S2-N7이 쓴 `hbs_bench`의 주석 둘도 이 꾸러미가 바꿨다(결정 30절): `crates/hbs_bench/src/dut_file.rs`의 `demo.fan`은 `acme.chamber`(`hbs_schema.md` 5절의 `TypeName`의 예)로, `crates/hbs_bench/src/project.rs`의 `demo`는 `supply`(예제 프로젝트 `hbstudio.toml`의 `[type]` 키)로. 남은 하나인 `crates/hbs_schema/src/unit.rs` 31줄의 문서 주석(`demo.speed`)은 S2-C3의 행 h1이 main에서 `acme.speed`로 고쳤다(같은 결정). `hbs_run_store/src/units.rs`의 자리는 `#[cfg(test)]` 모듈 안이라 허용된다.
- 기계적인 검사(gate의 검색)는 계획의 후속 L-7이고, 꾸러미 S2-T가 gate에 넣었다(꾸러미 S2-C 결정 53절, `tools/README.md`의 "Proof pack"): 단계 끝만이 아니라 모든 실행에서, 이 절의 낱말을 대소문자를 가려 찾고, 시험 코드는 모듈 경로로 가린다.

## 6. 단계마다 더하는 것

| 부 | 단계 | 더하는 것 |
|---|---|---|
| 1부(이 계약) | 2 | 위의 파일: 타입과 쌍둥이, 팩 단위, 한계 종류, 사건, 그룹 명령, 프로젝트, 프로필, 모델, 시나리오 둘 |
| 2부 | 3 | 기술 파일 드라이버와 그 `[sim]`(설계 12장). 매니페스트와 팩 다이제스트가 바뀌므로 4절의 값과 그것에 기대는 기준이 다시 난다 |
| 3부 | 5 | 코드 명령(설계 12장, ACC-5.3) |

## 7. fixture

손으로 만든 값이다. 복호기, 해석기, 계획기, 레지스트리의 `build`를 부르지 않는다. 범위는 박아 넣은 글에서 손으로 셌고 시험이 글과 견준다. 이 파일들의 트리 fixture는 없다(부록 B OD-D-16 (a), std 팩과 같다): 트리가 필요한 구현 꾸러미가 시험에서 `TreeBuilder`로 짓는다.

| 크레이트 | 이름 | 돌려주는 것 |
|---|---|---|
| `hbs_bench` | `TEXT_PROJECT_DEMO`, `TEXT_MANIFEST_DEMO`, `TEXT_DUT_RIG_A`, `TEXT_SIM_RIG_A` | 파일의 글 |
| | `digest_project_demo()`, `digest_manifest_demo()`, `digest_dut_rig_a()`, `digest_sim_rig_a()` | 그 파일의 다이제스트(`demo.txt`의 값) |
| | `project_demo()`, `manifest_demo()`, `dut_rig_a()`, `sim_rig_a()` | S2-N7 뒤의 `decode_project`, `decode_manifest(.., Some("demo"))`, `decode_dut_layer`와 `resolve_profile`, `decode_sim_model`이 낼 값. 프로필과 모델은 `rpm`이 든 단위 표로 읽은 값이다 |
| `hbs_catalog` | `TEXT_DEMO_FAN_TYPE`, `TEXT_DIGESTS_DEMO` | 타입 파일과 `demo.txt`의 글 |
| | `digest_demo_fan_type()`, `digest_demo_pack()`, `digest_demo_registry()` | 타입 파일의 다이제스트, 팩 다이제스트, 레지스트리 내용 다이제스트 |
| | `demo_fan_v1()` | 3.3절의 타입 |
| | `units_demo()` | 제품 단위 표와 `rpm`: `UnitTable::with_units`가 팩의 선언 하나로 주는 표. `with_units`의 본문(S2-N1)이 없는 가지에서는 제품 표뿐이다 |
| | `demo_spin_up()` | 3.4절의 그룹 명령 |
| | `demo_pack_entry()` | 레지스트리가 적는 팩 `demo`: 0.1.0, 자리 `Project`, `NotEnabled`, `digest_demo_pack()`, `MIT`, 고름, 드라이버 없음, 타입 `demo.fan@1` |
| | `registry_demo()` | 데모 프로젝트에서 `build`가 낼 레지스트리: 팩 `demo`와 `std`(id 차례), std 타입 여섯과 `demo.fan@1`(타입 id 차례), 단위 표 `units_demo()`, 팩 단위 선언 `(demo, rpm)`(`hbs_catalog.md` 23.13절), 고정 `demo.fan = 1`, 멤버 명령과 `demo_spin_up()`, 문제 `PlaceNotRead { User }` 하나(적재기에 사용자 자리를 주지 않은 레지스트리: S3-GW2 전의 앱. 명령줄은 사용자 자리를 읽어 이 문제가 없다, 계약 변경 S3-CS). std 팩은 `Product`다 |
| | `demo_snapshot()` | `registry_demo()`의 세대 1, `content`는 `digest_demo_registry()` |
| `hbs_script` | `TEXT_DEMO_FAN`, `TEXT_DEMO_FAN_LIMIT`, `TEXT_DEMO_SPIN_UP` | 시나리오 둘의 테스트 파일과 명령 파일의 글 |
| | `document_demo_fan()`, `document_demo_fan_limit()`, `document_demo_spin_up()`, `script_demo_fan()`, `script_demo_fan_limit()`, `script_demo_spin_up()` | 문서와, 문법 전체를 읽는 `parse`(S2-N4a)가 낼 스크립트 |
| | `digest_demo_fan()`, `digest_demo_fan_limit()`, `digest_demo_spin_up()` | 그 파일의 다이제스트 |
| `hbs_files` | `demo_project()` | 저장소의 `fixtures/s2/demo/` 폴더. `example_project()`와 같은 방법으로 찾는다 |

- 시나리오 id로 짓는 이름(`script_demo_fan()`, 행 h1의 `plan_demo_fan()`, 행 j1의 `events_demo_fan()`)과 겹치지 않도록 타입 파일의 글과 다이제스트는 `TEXT_DEMO_FAN_TYPE`, `digest_demo_fan_type()`이다(부록 B D-5.2의 `TEXT_DEMO_FAN`, 11절의 3).
- `parts_demo()`는 없다(11절의 2).

## 8. 계약 행의 시험

- `hbs_catalog/tests/demo_pack`: 타입 파일의 바이트(ASCII 밖의 글자는 세 글 줄뿐), 표의 구조가 `demo_fan_v1()`과 같다(`std_files`의 구조 검사를 같이 쓴다), 3.3절의 선언, `demo.txt`의 블록(파일 여덟, 팩과 레지스트리의 해시한 글이 fixture의 값과 차례로 맞는다), 그룹 명령이 `script_demo_spin_up()`에 23.6절의 규칙을 손으로 댄 것과 같다, `registry_demo()`의 찾기와 스냅샷. `tests/std_types`가 16.1, 16.3, 16.9, 16.10절의 규칙을 std 타입과 함께 `demo_fan_v1()`에도 댄다.
- `hbs_bench/tests/demo_project`: 파일 넷의 바이트, 모든 범위가 글을 가리킨다, 매니페스트의 경로와 id 규칙과 프로젝트 파일의 고정, 프로필의 한계 묶음, 시나리오가 기대는 사실(1200 rpm < 2800 rpm <= 2900 rpm < 3000 rpm < 3500 rpm).
- `hbs_script/tests/s2_scenarios`: 테스트와 명령 파일의 바이트, 스크립트가 모든 노드 줄을 한 번씩 범위와 함께 든다, `demo_fan`이 팩 역할에 팩 그룹을 부른다, `demo_fan`의 창 안에서 레벨을 범위나 차례로 보는 `expect`가 `for`를 가진다(3.7절), 명령 파일의 인자가 한정 이름으로 타입을 단다.
- `hbs_files/tests/demo_files`: 파일 여덟의 SHA-256이 `demo.txt`와 각 주인의 fixture와 같다, 해시한 블록 둘이 그 글의 다이제스트이고 `pack_digest`와 `registry_content_digest`가 fixture로 같은 값을 준다, TOML 파일 다섯을 `parse_toml`이 읽는다, 박아 넣은 글이 `demo_project()`의 바이트와 같다, 데모 프로젝트의 테스트 파일이 그 프로젝트와 팩 자리를 찾는다.
- 행 g는 같은 스크립트가 병합된 main의 `parse`(S2-N4a)의 답과 같은 것을 저장소 밖에서 한 번 확인했다(꾸러미 S2-C2 보고). 저장소의 시험은 아니다.

## 9. 구현 꾸러미가 닫을 것

| 꾸러미 | 닫을 것 |
|---|---|
| S2-N4a 뒤의 `hbs_script` 꾸러미 | `parse(&document_<id>()) == script_<id>()`(`demo_fan`, `demo_fan_limit`, `demo_spin_up`) |
| S2-N6 | `decode_type(<타입 파일의 트리>, &<rpm이 든 표>) == Some(demo_fan_v1())`, 진단 없음. std 팩과 데모 팩의 조각에서 `build`가 `registry_demo()`를 낸다(그룹 명령의 유도 포함). 제품 표만으로 복호하면 `unit`의 값들에 `unit-unknown`이다 |
| S2-N7 | `decode_project`, `decode_manifest(.., Some("demo"))`, `decode_dut_layer`와 `resolve_profile`, `decode_sim_model`이 2절의 파일에서 7절의 값을 낸다(단위 표는 `rpm`을 가진다) |
| S2-N8 | `load_registry`가 `product_place()`와 `demo_project()`에서 std 팩과 `demo`의 조각을 낸다: 자리 `Project`, 폴더 `demo`, `ManifestPart`(드라이버 없음, 코드 없음), 상태 `NotEnabled`, 다이제스트 `digest_demo_pack()`, 고정 `Fits`, `type_pins` `[(demo.fan, 1)]`, 그룹 파일 하나(`demo.spin_up@1`, 글은 `TEXT_DEMO_SPIN_UP`), `not_read` `[User]`(사용자 자리를 주지 않았다). 그 레지스트리의 내용 다이제스트가 `digest_demo_registry()`다 |
| S2-N9a, S2-N9b | `demo_fan`과 `demo_fan_limit`의 결합, 정적 검사, 계획: 팩 단위의 양이 팩 차원의 인자에 묶이고, `demo_fan`은 경고 하나(16행 `never`의 `stimulus-unconfirmed`, 3.7절, 꾸러미 S2-C 결정 29절의 3)만 받고 돌 수 있으며, 3500 rpm은 `limit.fan_speed.max`로 거부된다. 닫혔다: S2-N9a가 결합을, S2-N9b가 정적 검사를 `plan_demo_fan()`, `plan_demo_fan_limit()`과 견준다(`hbs_plan.md` 13.4절, 13.5절) |
| S2-N10 | 데모 쌍둥이의 표(`hbs_sim.md` 13절에 더한다): 돌리기, 읽기(돌 때 `target`, 멈추면 `0 rpm`), 모델의 경보가 정확히 200 ms에, 6000 rpm의 정격 거부(쌍둥이의 거부이지 가드의 것이 아니다) |
| S2-N14 | `demo_fan`의 계획이 `World` 위에서 프로세스 없이 돌고 행 j1의 사건과 같다(ACC-2.6의 프로세스 없는 부분) |
| S2-N16b | 데모 프로젝트에서 실제 `hbs-sim.exe`로 `hbs run`, 기록과 대화록이 행 j1, j2의 기준과 같다. `demo_fan_limit`는 자식을 띄우지 않고 종료 코드 2(ACC-2.6) |

## 10. 보장, 호출자가 가정하면 안 되는 것, 이 단계에 없는 것

**보장.** 2절의 파일은 바이트가 고정이고 4절의 다이제스트를 가진다. 파일은 1~3절의 계약 문서가 적은 키와 꼴만 쓴다. 팩은 코드가 없고, 모든 선언은 std 팩과 같은 꼴이다. 7절의 fixture는 그 파일의 값이고 서로 맞는다(8절).

**가정하면 안 되는 것.** 이 팩이 허용되었다(상태는 `not_enabled`이고 2단계는 그것과 상관없이 쓴다, OD-4 (b)). `rpm`이 제품 단위다. 쌍둥이가 실제 팬처럼 가속하거나 경보를 스스로 낸다(속도는 바로 바뀌고, 경보는 DUT 모델의 규칙이다). 정격 5000 rpm이 어떤 장비의 것이다. 이 팩의 다이제스트가 3단계에도 같다(2부가 파일을 더한다). `demo_fan`의 테스트 둘이 순서와 상관없이 같은 경과를 준다(둘째 테스트는 첫째 테스트의 정리 뒤 팬이 멈춘 상태에서 시작한다).

**1부에 없는 것.** 기술 파일 드라이버와 `[sim]`, 사용자 자리의 같은 팩, 신뢰 기록은 아래 12절의 2부가 더한다. 코드 명령은 3부(5단계)이며, 벤치 파일과 벤치 실행은 3단계 안전 관문 뒤의 몫이다.

## 11. 계획의 글자보다 더 정한 것 (계약 30)

| # | 정한 것 | 계획과 부록이 말한 것 |
|---|---|---|
| 1 | `start`와 `stop`을 상태 쌍 `running`에 넣었다. 테스트마다 `teardown`이 `cooler.stop`으로 놓는다 | 부록 B D-5.1은 동작의 등급만 적었다(계약 24의 `pair`, OD-40 이전). 고정 안전 동작이 `stop`이므로 쌍 규칙(16.3절)에 맞는 선언은 이것 하나다. 쌍이 없으면 `start`가 무엇도 잡지 않는다고 말하게 된다 |
| 2 | `parts_demo()`(트리가 든 조각)는 짓지 않았다 | 부록 B D-5.2. std 타입 여섯의 트리를 손으로 지어야 하는데, 계약 26의 행 f도 같은 이유로 `parts_std()`를 두지 않았다(`hbs_catalog.md` 23.12절의 15, OD-D-16 (a)). S2-N8은 조각의 멤버와 `digest_demo_registry()`로 닫는다(9절) |
| 3 | 타입 파일의 fixture 이름은 `TEXT_DEMO_FAN_TYPE`, `digest_demo_fan_type()`이다 | 부록 B D-5.2의 `TEXT_DEMO_FAN`. 시나리오 id `demo_fan`의 이름(`script_demo_fan()` 같은 것)과 겹친다 |
| 4 | 매니페스트의 글과 값(`TEXT_MANIFEST_DEMO`, `manifest_demo()`), 프로젝트 파일(`project_demo()`)은 `hbs_bench`에, 명령 파일의 글과 스크립트는 `hbs_script`에 있다 | 부록 B D-5.2는 이름만 적었다. 복호기와 해석기를 가진 크레이트에 그 기대값을 둔다(`manifest_relay8()`과 같다) |
| 5 | 사건 `alarm`의 필드는 `code`(정수)와 `text`(글)이고 기본 필드는 `code`다. 모델의 `emit`은 둘 다 싣는다(`text = "overspeed"`) | 부록 B D-5.1: "fields `code` (int) and `text` (text), `default_field = "code"`; emit the event `alarm` with code 7". 글 필드는 지은 값이다 |
| 6 | 타입에 `title`, `help`와 `set_speed`의 `help`를 두었다(한국어) | 부록 B는 적지 않았다. 바깥 팩의 도움말이 제공되는 길(`CommandDef::help`, 계약 26)과 제공 안 됨(`start`, `stop`)이 한 팩에 함께 보인다 |
| 7 | 라이선스는 `MIT`, 프로필의 레일은 12 V(11~13 V, 2 A), 파일 준비의 전류 제한은 1 A다 | 지은 값이다. 설계 14장의 `acme.relay8`과 같은 라이선스 철자 |
| 8 | `demo.txt`는 `registry.txt`의 블록 꼴이고, 해시한 글이 없는 블록이 파일의 다이제스트다 | 계획 1.2절: 파일마다 한 줄과, 팩과 레지스트리의 다이제스트를 해시한 글과 함께(부록 B D-6) |
| 9 | `demo_fan`의 파일 준비가 `main`을 켜고 정리가 끈다 | 부록 B D-5.1은 프로필에 std 역할을 두었고 테스트에는 적지 않았다. 실행이 두 역할을 열어야 `safe_order`(`cooler`, `main`)가 끝 안전화에서 보인다 |
| 10 | `demo_fan`의 첫 테스트는 속도를 `expect cooler.speed in 1100 rpm .. 1300 rpm for 200 ms`로 본다. 이 시나리오가 정적 검사에서 받는 진단은 16행 `never`의 경고 `stimulus-unconfirmed` 하나다(3.7절, 꾸러미 S2-C 결정 29절의 3) | 부록 B D-5.1: "a window that expects `cooler.speed` in a range". `for`가 없으면 그 줄은 계약 25의 경고 `needs-hold`를 받는다(설계 6.9절, 부록 A 1.2절). 바깥 팩의 증명 시나리오가 제품이 약하다고 경고하는 꼴에 기대지 않게 했다. `suite`의 같은 꼴(`hbs_record.md` 16.2절)과 같은 길이다. 꾸러미 S2-C2 검토 F30 |

## 12. 2부: 3단계 기술 파일 팩 (S3-C3b f)

### 12.1 파일과 뜻

`fixtures/s3/demo/`의 프로젝트는 demo를 `=0.2.0`으로 고정한다. `.hbstudio/packs/demo/`의 매니페스트는 `fan.driver.toml`과 드라이버 `demo.fan_ascii`를 더한다. implements는 demo.fan@1, 그룹은 없고 전송은 serial/tcp다. 타입 파일과 명령 파일은 1부의 바이트 그대로다. 프로필·모델·테스트도 그대로이며 벤치 파일은 만들지 않는다. 제품 소스와 제품 데이터에는 데모 이름이 없다는 5절의 증명 규칙을 유지한다.

기술 파일은 ASCII/LF, 응답 기한 200 ms다. 명령 ID?, SPEED <rpm>, START, STOP, SPEED?, STATE?, LED <정수>, ALARM ON/OFF는 모두 지은 것이다. `rpm`은 그대로 팩 단위이며 속도의 송수신은 소수 자리 0의 명시 형식이다. serial 9600/8/none/one/no-flow/DTR=false/RTS=false도 지은 값이다. 실제 포트와 장비로 검증하지 않았다. 열기는 ID?만 보내고 응답의 serial 글을 그대로 보고한다(EXAMPLE0001은 가짜다). 기술 파일이 정격을 선언하지 않으므로 열기 결과의 정격은 비었다. 쌍둥이의 5000 rpm을 장비 정격으로 보고하지 않는다.

안전 바이트는 타입의 고정 안전 동작 stop의 `[verb.stop]`이 정한다. `[safe] send="STOP"`은 그것과 같다는 주장이다(판정 29). 벤더 `demo.indicator`는 level 정수 0..3, 기본 1이며 LED를 보낸다. 이름이 말하는 물리 효과나 쌍둥이 동작은 추론하지 않는다. 일반 팬 타입이나 스크립트 그룹에는 이 동작을 끼워 넣지 않는다.

### 12.2 sim과 사건 읽기

sim은 target 원문 토큰, mode(stopped/running), lamp 정수, subscribed 불리언을 선언한다. SPEED의 명시 캡처가 target에, LED의 명시 캡처가 lamp에 들어간다. START/STOP은 mode를 바꾸고 SPEED?는 running이면 target, stopped이면 0이다. STATE?는 명시한 역 map으로 답한다. 이 상태는 이상적인 바이트 상대이며 장비 모델이라는 주장이 아니다.

**작은 계약 보완(판정 24.5).** 기술 파일 `stream.<이름>`은 타입의 명시 stream 외에 `class="event"`인 읽기도 구현한다. 사건 읽기의 인자·필드·그룹으로 검사하며 level 읽기나 없는 필드를 받지 않는다. 이는 기존 엔진 구독 계약(사건 읽기 또는 스트림)에 맞춘 것이고 타입 바이트를 바꾸지 않는다. alarm의 필드는 code 정수와 text 글 그대로다. 구독 시작은 ALARM ON, 종료는 ALARM OFF이며 시작 시 sim은 형식 확인용 `ALARM 7 overspeed` 한 줄을 낸다. 타입 쌍둥이에는 alarm 값이 없으므로 적합성은 이 읽기를 **형식만 확인**한다. 이것을 1부 DUT 모델의 조건부 200 ms 경보와 같다고 대조하지 않는다. 실행 시뮬레이션은 기존 DUT 모델을 계속 쓴다.

### 12.3 신뢰·사용자 자리·다이제스트

`s3/user/packs/demo/0.1.0/`은 1부 팩의 세 파일이고 `0.2.0/`은 2부 팩의 네 파일이다. 두 사본은 각각 프로젝트 팩과 바이트가 같다. =0.1.0 고정은 첫 판을 고르며 같은 판의 같은 바이트가 두 자리에 있으면 하나의 팩에 두 places가 적힌다. 같은 id의 다른 바이트는 충돌로 어느 쪽도 고르지 않는다.

`s3/demo/store/trust.json`은 PC 저장 계약 판 1의 프로젝트 자리 demo 0.2.0, 현재 팩 해시 한 건을 허용한 손 자료다. 사용자 자리 허용은 없다. 기본 레지스트리 손 값은 여전히 NotEnabled이며 이 파일을 실제로 읽은 경우만 별도로 Enabled다. 나열된 기술 파일의 주석 한 줄만 바뀌어도 Changed로 돌아가는 시험을 둔다.

`s3/digests/demo.txt`는 4절과 같은 hbs-digests 1 형식이다. 파일 아홉, pack demo 0.2.0, registry demo v2, inputs demo_fan v2를 적는다. SHA-256은 제품 코덱을 호출하지 않은 별도 .NET 계산으로 만들었고 제품 digest 함수와 시험에서 대조한다. std와 s2의 기준은 바꾸지 않는다.

### 12.4 손 기준과 후속 수용

- bench의 `manifest_demo_v2`, `project_demo_v2`, `descriptor_demo_fan`은 손 구조와 토큰 위치다. descriptor fixture의 템플릿 조각과 형식도 손 선언이며 파서를 부르지 않는다.
- catalog의 `demo_pack_entry_v2`, `registry_demo_v2`, `vendor_demo_indicator`와 팩/레지스트리 해시는 손 값이다. vendor 색인은 손 선언에서 공개 색인 결합기로 조립하는 파생 값이다. 기본 타입·명령은 1부의 손 값을 재사용한다.
- machine_store의 `trust_demo_v2`는 신뢰 파일과 같은 한 건이다.
- `runs/demo_fan.run.jsonl`의 머리만 0.2.0과 그 팩·레지스트리·입력 해시로 바뀌고 41개 본문 줄은 1부 그대로다. `pack_test.transcript`는 묶음 C의 손 기준이며 ID?→신원, 설정→시작→안전 stop→닫기의 한 세션과 정확한 ASCII 바이트를 담는다. 끝점은 implements 차례의 ep1, 채널 없는 타입의 채널은 ep1이다(`hbs_driver_std.md` 3절).
- C3b f의 시험은 손 값과 복호, 타입 검사, 파일 바이트와 해시, 사용자 자리 고정/병합/충돌, 신뢰 해시 변경, 기준 기록과 대화록의 구조를 확인한다. 실제 드라이버·터널 적합성은 N5c/N6c, 루프백 TCP는 N5c, 창 없는 demo_fan 실행과 새 기준 기록 대조는 N6가 닫는다. 이 계약 행의 구조 시험을 실행 성공이나 실장비 검증으로 세지 않는다.

## 13. 3부 · 외부 코드 명령

fixtures/s5/demo는 프로젝트가 핀한 demo 0.3.0이다. fan 타입·기술 파일·그룹과 DUT는 2부의 바이트를 유지한다. spin_sample은 형식 역할 fan과 시간 delay를 받아 현재 speed를 읽고 기다린 뒤 첫 값을 주석과 출력으로 돌려준다. 값의 원천은 호스트가 알고 있는 장비·시뮬레이터와 실행 기록에서만 얻는다. 테스트는 명령의 output을 rpm 범위와 대조한다. 코드 팩의 절대 인터프리터 경로와 허용 기록은 저장소에 넣지 않는다.

[프로젝트](../../fixtures/s5/demo/hbstudio.toml) · [손 대화록](../../fixtures/s5/control/command.transcript)
