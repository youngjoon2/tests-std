# 14. 예제

목차와 확정된 결정은 [README](README.md)에 있다.

프로젝트 `bcm-tests\`에 DUT 프로필 둘, 벤치 하나, 사용자 드라이버 하나, 사용자 명령 하나, 테스트 하나가 있다. 주소와 식별 값은 전부 지어낸 예시다.

**타입 정의(발췌)** `std\types\supply.type.toml`. 제품에 실린 타입도 팩의 타입과 같은 형식이다. 키는 1단계의 `packs\std\types\supply.type.toml`과 같다. 능력 그룹(`protection` 같은 것), 사건, 정격은 이 발췌에 없고 계약 24가 더한다([hbs_catalog.md](../interfaces/hbs_catalog.md)). `console@1`과 `can@1`도 `supply@1`처럼 안전 동사를 효과 등급과 함께 선언하고, 그 확인에 쓰는 `state` 읽기와 쌍둥이 항목을 둔다. 그래서 이 예제의 `uart`와 [6.11절](06-script-format.md#611-시나리오) S3의 `bus`도 실행 끝에 안전화되고 엔진이 읽어서 확인한다. 동사와 낱말의 철자는 계약 24가 정한다([ADR 0028](../adr/0028-stage-2-contract-decisions.md)).

```toml
type = "supply@1"
per_channel = true
safe = { verb = "off", confirm = "output == off" }
limit_kinds = ["voltage", "current"]            # 역할이 DUT 프로필의 한계에 묶는 이름

[verb.set]
effect = "setpoint"
[verb.set.param.voltage]
type = "voltage"
limit = "voltage"
[verb.set.param.limit]
type = "current"
limit = "current"

[verb.on]
effect = "energize"
requires_fresh = ["setpoint"]                   # 켜기 전에 엔진이 설정값을 되읽어 한계와 견준다

[verb.off]
effect = "de_energize"

[reading.voltage]
class = "level"
unit = "V"
origin = "measured"
poll_period = "100 ms"                          # 창 안에서 이 레벨을 읽는 주기

[reading.current]
class = "level"
unit = "A"
origin = "measured"
poll_period = "100 ms"

[reading.setpoint]                              # 필드가 둘인 읽기. requires_fresh가 이것을 되읽는다
class = "level"
origin = "setpoint_readback"
poll_period = "100 ms"
[reading.setpoint.field.voltage]
unit = "V"
limit = "voltage"
[reading.setpoint.field.limit]
unit = "A"
limit = "current"

[reading.output]
class = "level"
values = ["on", "off", "tripped", "unknown"]    # 열거 낱말. 제품은 낱말 unknown에서 뜻을 읽지 않는다
origin = "setpoint_readback"
poll_period = "100 ms"

[twin]                                          # 시뮬레이션 쌍둥이. 팩의 타입도 같은 표를 쓴다
state = { voltage = "0 V", limit = "0 A", output = "off" }
input = { current = "0 A" }                     # DUT 모델이 몰 수 있는 값. 아무도 몰지 않을 때의 값
[twin.verb.set]
set = { voltage = "{voltage}", limit = "{limit}" }
[twin.verb.on]
set = { output = "on" }
[twin.verb.off]
set = { output = "off" }
[twin.reading.voltage]
when = ["output == on"]
value = "voltage"
otherwise = "0 V"
[twin.reading.current]
when = ["output == on"]
value = "current"
otherwise = "0 A"
[twin.reading.setpoint]
fields = { voltage = "voltage", limit = "limit" }
[twin.reading.output]
value = "output"
```

**DUT 프로필** `duts\ecu_a.dut.toml`.

```toml
schema = 1
name = "ecu_a"                                  # 파일 이름과 같아야 한다
features = ["sleep_mode"]
sim = "ecu_a.sim.toml"
safe_order = ["ign", "main"]
pause_limit = "10 min"
allow_unguarded = []

[rail.vbat]
nominal = "12 V"
min = "6 V"
max = "16 V"
max_current = "3 A"

[role.main]
type = "supply"
needs = ["protection"]
feeds = "vbat"                                  # 전압과 전류 한계를 vbat에 묶는다

[role.ign]
type = "relay"
switches = "vbat"                               # 선택. 신호 릴레이에는 없다
safe = "open"

[role.probe]
type = "debugger"
needs = ["flash", "symbols"]
safe = "leave"
flash_regions = ["0x08000000 .. 0x080FFFFF"]
[role.probe.target]                             # DUT 쪽 장비 설정. 드라이버의 target 스키마로 검사한다
cpu = "EXAMPLE-MCU"
interface = "swd"
speed = "4 MHz"

[role.uart]
type = "console"
[role.uart.target]
baud = 115200

[role.bus]
type = "can"

[identify]                                      # 선택. 꽂힌 보드가 이 프로필인지 확인한다
check = ['probe.read32 addr=0x1FFF0000 == 0xEC0A0001']

[image]
app = "../build/ecu_a/app.elf"

[var]
boot_banner = "BOOT OK"
```

- 역할 `bus`는 이 장의 테스트가 쓰지 않는다. [6.11절](06-script-format.md#611-시나리오)의 S3이 `uses can bus`와 `duts ecu_a ecu_b`로 쓴다. 2단계의 계약은 이 장의 예제와 S1~S3을 프로젝트 폴더 하나로 시험하므로 이 프로필에 있다([ADR 0028](../adr/0028-stage-2-contract-decisions.md)).
- `[var]`의 TOML 글은 글이다. 양은 `{ quantity = "5 V" }`처럼 드러내어 쓴다. 제품은 글의 철자에서 양을 읽지 않는다. `boot_banner`는 글이다([ADR 0028](../adr/0028-stage-2-contract-decisions.md)).

`ecu_b.dut.toml`은 물려받고 다른 것만 적는다. 적은 표는 통째로 바뀐다(합치지 않는다). 물려받은 안전 항목은 무장 대화상자에 출처와 함께 보인다.

```toml
schema = 1
name = "ecu_b"
extends = "ecu_a"

[rail.vbat]
nominal = "24 V"
min = "9 V"
max = "32 V"
max_current = "2 A"

[image]
app = "../build/ecu_b/app.elf"
```

**시뮬레이션 모델** `duts\ecu_a.sim.toml`. 조건은 `.hbt`의 조건 문법이고 전부 참이어야 한다. 규칙의 키 `when`, `after`, `draw`는 1단계의 `fixtures\s1\project\duts\board_a.sim.toml`과 같다. `emit`은 계약 24가 더한다([hbs_bench.md](../interfaces/hbs_bench.md)). 쌍둥이가 타입의 값과 다른 상태로 시작해야 하면 모델에 `[initial.<역할>]` 표를 둔다(예: `[initial.main]`의 `voltage = "30 V"`, `limit = "5 A"`. 1단계의 `board_a_foreign.sim.toml`).

```toml
[[rule]]
when  = ["main.output == on", "main.voltage >= 9 V", "ign.state == closed", "probe.state == running"]
after = "300 ms"
emit  = { role = "uart", line = "BOOT OK" }
draw  = { role = "main", current = "250 mA" }
```

**벤치** `benches\desk3.bench.toml`. 보드는 한 번에 하나만 꽂힌다. 그래서 디버거와 콘솔 배선은 공통이고, 전원과 릴레이 채널만 프로필마다 다르다.

```toml
schema = 1
name = "desk3"

[device.psu1]
driver  = "rigol.dp800"
address = "tcp:192.0.2.10:5555"                 # 예시 주소
expect  = { model = "DP832" }

[device.relay1]
driver  = "acme.relay8"                         # 아래의 사용자 드라이버
address = "serial:usb=FFFF:0001:EXAMPLE0001"    # COM 번호가 아니라 USB 식별로 적는다
settings = { baud = 9600, dtr = false, rts = false }

[device.t32]
driver  = "lauterbach.trace32"
address = "tcp:localhost:20000"

[device.con1]
driver  = "std.console"
address = "serial:usb=FFFF:0002:EXAMPLE0002"
settings = { dtr = false, rts = false }

[wiring]                                        # 모든 DUT 프로필에 공통
probe = "t32"
uart = "con1"

[dut.ecu_a.wiring]
main = "psu1.ch1"
ign = "relay1.2"

[dut.ecu_b.wiring]
main = "psu1.ch2"
ign = "relay1.3"
```

**사용자 드라이버, 코드 없음** `.hbstudio\packs\acme.relay8\`.

```toml
# pack.toml
id = "acme.relay8"
version = "0.1.0"
host_api = "^1"
license = "MIT"
files = ["pack.toml", "relay8.driver.toml"]

[[driver]]
id = "acme.relay8"
implements = ["relay@1"]
groups = ["readback"]
transports = ["serial"]
descriptor = "relay8.driver.toml"
```

```toml
# relay8.driver.toml -- hbs-driver-std.exe가 돌린다
framing  = { kind = "ascii", terminator = "\r\n", reply_timeout = "200 ms" }
channels = { first = 1, count = 8 }
open_effects = ["control_lines"]                # 포트를 열 때 제어선이 바뀔 수 있다
identify = "none"                               # 이 보드는 신원을 알려 주지 않는다

[verb.close]
send = "relay on {channel}"
[verb.open]
send = "relay off {channel}"
[reading.state]
query = "relay read {channel}"
reply = "{state}"
map   = { on = "closed", off = "open" }
[safe]
send = "relay off {channel}"

[sim]                                           # hbs pack test의 바이트 단위 상대. 상태는 채널마다 따로다
per_channel = true
state = { relay = "open" }
"relay on {channel}"   = { set = { relay = "closed" } }
"relay off {channel}"  = { set = { relay = "open" } }
"relay read {channel}" = { reply = "{relay}", map = { closed = "on", open = "off" } }
```

**사용자 명령** `commands\power.hbt`. 스크립트 언어로 쓴 그룹이다.

```
group power_up
  about 정격 전압과 전류 제한을 걸고 출력을 켠 뒤 점화 릴레이를 닫는다
  param psu supply
  param sw relay
  param limit current = 2 A
  psu.set voltage=$dut.rail.vbat.nominal limit=$limit
  psu.on
  sw.close
```

코드가 필요한 명령은 매니페스트에 선언한다. 출력에 단위가 있으므로 조건과 `let`에서 바로 읽는다.

```toml
[[command]]
id = "acme.adc_read@1"
run = { interpreter = "python", args = ["adc.py"] }
params = { ch = { type = "int", range = "0 .. 7" } }
outputs = { value = { unit = "V", origin = "measured", class = "level" } }
roles = { uart = "console" }
effects = ["stimulate"]
sim = "host_only"                               # 장비에는 호스트 콜백으로만 닿는다
```

**테스트** `tests\boot.hbt`.

```
import '../commands/power.hbt'
uses supply main
uses relay ign
uses debugger probe
uses console uart

setup                                           # 파일 범위: 이 파일의 테스트들 앞에 한 번
  call power_up psu=main sw=ign limit=2A
  probe.connect
  probe.load image=$dut.image.app

teardown
  probe.halt
  ign.open
  main.off

test Boot banner and current
  about 실행을 시작한 뒤 3초 안에 부팅 메시지와 소비 전류를 확인한다
  duts ecu_a ecu_b

  step Start the target
    probe.reset mode=halt
    probe.go
      within 3 s
        expect uart.line contains $dut.var.boot_banner
        expect main.current in 0.1 A .. 0.5 A for 200 ms

test Marker in RAM
  about 부팅 뒤 메모리 표식을 확인한다
  wait until probe.var name="boot_state" == 3 timeout 5 s
  expect probe.read32 addr=0x20000000 == 0xCAFE0001
```

**일어나는 일.**

1. **정적 검사.** 레지스트리가 `psu.set`을 `supply@1`에 묶는다. `2A`는 레일의 3 A 아래다. `ecu_b`에서는 레일의 2 A와 같으므로 통과한다. `probe.load`는 `flash`를 요구하고 역할이 그것을 요구한다. `$dut.var.boot_banner`는 목록의 두 프로필에 모두 있다.
2. **시뮬레이션 실행.** `hbs run tests\boot.hbt --dut duts\ecu_a.dut.toml --simulated --out runs\`에는 벤치 파일이 필요 없다. 쌍둥이와 위 규칙이 `probe.go` 뒤 가상 시간 300 ms에 배너를 내고, 창은 전류가 200 ms 머문 뒤 일찍 끝난다. 종료 코드는 0이고 기록의 모든 줄에 `"source":"simulated"`가 찍힌다. 시각이 있는 줄에는 모두 `"clock":"virtual"`이 붙는다.
3. **벤치 실행.** 개발자가 `desk3`을 고르고 연결한다. 릴레이 보드는 "포트를 열 때 제어선이 바뀔 수 있음"을 먼저 보이고, 채널 상태는 "알 수 없음"으로 시작한다. 무장은 한 번 한다. 대화상자는 vbat 한계, 전원의 "OVP 16 V / OCP 3 A 요청, 받아들인 값 되읽음", 릴레이 보드의 "소프트웨어 한계뿐, 신원 선언 없음", 드라이버별 검증 수준, 안전 순서 `ign → main`과 최악의 안전화 시간을 보인다. 실행은 어댑터 프로세스 넷(접속점마다 하나)을 거쳐 전원 장치, 릴레이 보드, TRACE32, 콘솔을 움직인다. `main.on` 전에 엔진이 설정값을 되읽는다. `probe.load` 전에 보드 신원과 이미지 구간을 확인한다.
4. **다른 보드.** `ecu_b`는 보드를 바꿔 꽂고 DUT 프로필을 바꾼 뒤 다시 무장해서 돈다. 실행이 따로이고 기록도 따로다.

벤치 실행의 기록 두 줄:

```
{"k":"action","n":17,"step":{"in":"sha256:9c1e...","line":23,"path":["file","test:1","step:1"]},"verb":"probe.go","t":[1200000000,1200400000],"clock":"engine","outcome":"done","source":"bench"}
{"k":"verdict","n":23,"step":{"in":"sha256:9c1e...","line":25,"path":["file","test:1","step:1"]},"mode":"expect","window":[1200000000,4200400000],"evidence":[1500300000,1500400000],"clock":"engine","origin":"measured","samples":1,"verdict":"pass","source":"bench"}
```

- 줄마다 `k`와 `n`이 처음이고 `source`가 마지막이다. 시각이 있는 줄에는 그 시계 `clock`이 붙는다. 멤버의 차례는 1단계의 기준 기록(`fixtures\s1\runs\`)과 같다([hbs_record.md](../interfaces/hbs_record.md) 4절).
- 기준 기록의 판정 줄은 `clock` 다음에 값 `value`를 적는다(어느 표본의 값인지는 `hbs_record.md` 5.2절). 위 줄에는 `value`가 없다. 콘솔 줄 같은 글 값은 기록의 철자가 아직 없기 때문이다(`hbs_record.md` 4.5절). 그 철자는 계약 29가 정한다: 양도 낱말도 아닌 값은 `value` 곁의 멤버 `as`로 종류를 적는다([ADR 0028](../adr/0028-stage-2-contract-decisions.md)). 계약 29가 병합되면 위 줄을 다시 맞춘다.
- 경로 마디 `step:1`도 1단계의 기록에 없다. step의 마디는 계약 25가 더한다([hbs_schema.md](../interfaces/hbs_schema.md) 8.3절).

배너가 끝내 오지 않으면 그 `expect`가 실패하고, 같은 창의 전류 판정은 따로 남고, 두 번째 테스트는 그대로 돈다(테스트는 서로 독립이다). 파일 teardown이 타깃을 멈추고 릴레이를 열고 출력을 끈다. 끝 상태표는 채널마다 확인됨 또는 지령됨(확인 불가)을 적는다.
