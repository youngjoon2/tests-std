# REV 사실 자료 (소유자가 준 리뷰 문서 둘, 2026-12-02)

> 주도 세션이 옮김. 원문은 저장소 밖에 있다. 「기존 실행기」는 사내에서 쓰는 CSV 기반 HIL 실행기다(ADR 0016의 옛 실행 도구). 이름은 적지 않는다(`names.json`). 아래 3절은 그 실행기의 소스와 문서를 볼 수 있는 팀이 확인한 사실이다. hbstudio는 독립적으로 검증할 수 없으므로 근거 문서로 다룬다.

## 3. 기존 실행기 CSV의 의미 (인계 빈칸 보충)

`docs/interfaces/scenario-csv.md`가 "확인되지 않아 거부"로 둔 항목에 대해, 기존 실행기에서 확인한 사실을 적는다.

| 항목 | 기존 실행기의 의미 |
|---|---|
| `Timeout` 헤더 | `WindowTime`의 **legacy 이름이고 의미가 같다**(슬롯 관측 창, ms). 둘을 함께 쓰면 로드 실패. 검증용 표본 15개 가운데 8개가 아직 `Timeout` 헤더를 쓴다 |
| `TC#`, `Sequence` 번호 | 정수이고 `0x` 표기를 허용한다. **0은 평범한 번호다.** 검증용 표본 15개 가운데 4개가 0번 TC로 시작하고, 생성기가 만든 라우팅 시험도 0부터 시작한다. 음수 `-1`, `-2`는 실행기 내부용(사전 준비 단계)이라 사용자 파일에는 나오지 않는다 |
| 실행 순서 | TC는 번호 오름차순, 슬롯은 `Sequence` 오름차순, 슬롯 안의 행은 파일 순서. TC 하나가 판정 단위 하나 |
| 슬롯 길이 | Action이 있으면 Action `WindowTime`의 최댓값(그 슬롯의 Expect 시간은 슬롯을 늘리지 않음). Expect만 있으면 Expect 시간의 최댓값. Action과 Expect가 있는데 값이 0이면 5 ms. Action만 있고 0이면 대기 없음 |
| 창의 기준점 | **슬롯 시작 시각.** 다음 슬롯은 앞 슬롯 창의 끝에서 시작한다(누적 오차 보정). Action이 창을 넘기면(overrun) 실제 끝에서 다시 기준을 잡는다 |
| Action만 있는 슬롯의 `WindowTime > 0` | "Action을 실행하고 슬롯 시작으로부터 `WindowTime`이 될 때까지 유지"라는 뜻이다. 전원·릴레이 시퀀스(예: 끄고 500 ms 유지)에서 흔히 쓴다 |
| CAN/UDP 수신 Expect | 슬롯 시작부터 창 끝까지 받은 프레임 전체가 증거다. 슬롯마다 수신 버퍼를 비우므로 이전 슬롯의 프레임은 세지 않는다 |
| 상태 Expect (릴레이, PSU, 디버거 변수·상태, 진단 응답 등) | **창 끝에 한 번 읽는다** |
| 한 슬롯의 여러 수신 Expect | 같은 (채널, id)를 여러 번 검사할 때만 프레임을 수신 순서대로 하나씩 **소비**한다. 채널이나 id가 다르면 서로 영향이 없다. 부재·개수 Expect는 소비하지 않고 전체를 본다 |
| 판정 시점 | 수신 Expect는 모든 TC가 끝난 뒤 한꺼번에 판정한다(증거는 위 시점의 것) |
| TC 사이의 상태 | 컨텍스트 값과 주기 송신 작업은 파일 전체에서 유지되고 TC 사이에 초기화되지 않는다 |
| `Wait` | `waitTime`이 있으면 그 행에서 직접 대기하고, `WindowTime`은 따로 공유 창을 정한다(hb-studio 문서와 같다) |
| 막히는 대기 명령 | 자기 `timeout` 인자가 필수이고, `WindowTime`이 그 값을 대신하지 않는다 |

## 부록 A. 변환 실험 재현 파일

빈 폴더 하나를 프로젝트로 쓴다. 명령은 그 폴더에서 `cmd.exe`로 실행하고, `hbs.exe`는 `ops\build-app.cmd`가 만든 `target\app\hbs.exe`다.

### A.1 프로젝트와 팩

`hbstudio.toml`:

```toml
schema = 1

[type]
"legacy.can" = 1
```

`.hbstudio\packs\legacy\pack.toml`:

```toml
id = "legacy"
version = "0.1.0"
host_api = "^1"
license = "MIT"
files = ["pack.toml", "csv-map.toml", "types/can.type.toml"]

[[type]]
file = "types/can.type.toml"
```

`.hbstudio\packs\legacy\types\can.type.toml`은 `packs\std\types\can.type.toml`을 복사한 뒤 첫 줄만 `type = "legacy.can@1"`로 바꾼 것이다.

`.hbstudio\packs\legacy\csv-map.toml`:

```toml
version = 2

[[command]]
names = ["SendCanMsgOnce"]
kind = "action"
type = "legacy.can@1"
member = "send"
role = "param:network"
params = { id = "id", data = "data" }

[[command]]
names = ["ExpectCanRx"]
kind = "expect"
type = "legacy.can@1"
member = "frame"
role = "param:network"
observe = "event"
params = { id = "id", data = "expected" }
```

### A.2 입력 CSV

`a2_header_only.csv`:

```
TC#,Sequence,Command,Params,Timeout,Description
1,1,SendCanMsgOnce,network=BUS_A;id=0x100;data=0102,10,tx
```

`b_zero_number.csv`:

```
TC#,Sequence,Command,Params,WindowTime,Description
0,0,SendCanMsgOnce,network=BUS_A;id=0x100;data=0102,10,tx
```

`c_hyphen_name.csv`:

```
TC#,Sequence,Command,Params,WindowTime,Description
1,1,SendCanMsgOnce,network=BUS-A;id=0x100;data=0102,10,tx
```

`d_same_slot.csv`:

```
TC#,Sequence,Command,Params,WindowTime,Description
1,1,SendCanMsgOnce,network=BUS_A;id=0x100;data=0102,10,tx
1,1,ExpectCanRx,network=BUS_B;id=0x100;data=0102,,rx on B
1,1,ExpectCanRx,network=BUS_C;id=0x100;data=0102,,rx on C
```

`e_split_slot.csv`:

```
TC#,Sequence,Command,Params,WindowTime,Description
1,1,SendCanMsgOnce,network=BUS_A;id=0x100;data=0102,0,tx
1,2,ExpectCanRx,network=BUS_B;id=0x100;data=0102,10,rx
```

`f_unmapped.csv`:

```
TC#,Sequence,Command,Params,WindowTime,Description
1,1,SendCanMsgOnce,network=BUS_A;id=0x100;data=0102;length=2,0,tx
1,2,ExpectNotRxCan,network=BUS_C;id=0x100,10,not on C
```

`g_action_window.csv`:

```
TC#,Sequence,Command,Params,WindowTime,Description
1,1,SendCanMsgOnce,network=BUS_A;id=0x100;data=0102,10,tx
```

실행:

```bat
hbs.exe --lang ko convert d_same_slot.csv d_same_slot.hbt
hbs.exe --lang ko convert d_same_slot.csv d_same_slot.draft.hbt --draft
```

`d_same_slot.csv`의 출력:

```
d_same_slot.csv:2 · 변환할 수 없음(관측 시각 불일치: 슬롯 1 / 1 · 10 ms) · 1,1,SendCanMsgOnce,network=BUS_A;id=0x100;data=0102,10,tx
d_same_slot.csv:3 · 변환할 수 없음(관측 시각 불일치: 슬롯 1 / 1 · 10 ms) · 1,1,ExpectCanRx,network=BUS_B;id=0x100;data=0102,,rx on B
d_same_slot.csv:4 · 변환할 수 없음(관측 시각 불일치: 슬롯 1 / 1 · 10 ms) · 1,1,ExpectCanRx,network=BUS_C;id=0x100;data=0102,,rx on C
hbs: d_same_slot.csv: 변환하지 않았다(위에 적은 3개). 아무것도 쓰지 않았다
```

`--draft` 출력:

```
초안(변환 안 된 줄 3) · d_same_slot.draft.hbt · 바뀐 행 0 · 관측 시각 불일치 3
```

### A.3 매핑만 가진 팩 (§4.2)

새 프로젝트를 만든다.

- `hbstudio.toml`: `[type]` 표에 `can = 1`
- `.hbstudio\packs\maponly\pack.toml`: `files = ["pack.toml", "csv-map.toml"]`, `[[type]]` 없음
- `.hbstudio\packs\maponly\csv-map.toml`: A.1의 `csv-map.toml`에서 `legacy.can@1`을 `can@1`로 바꾼 것

여기서 `e_split_slot.csv`를 변환하면 `제공자 또는 철자 없음` 두 건으로 거부된다.

### A.4 손으로 쓴 `.hbt`와 시뮬레이션 (§4.3)

`gw.dut.toml`:

```toml
schema = 1
name = "gw"
sim = "gw.sim.toml"

[role.BUS_A]
type = "legacy.can"

[role.BUS_B]
type = "legacy.can"

[role.BUS_C]
type = "legacy.can"
```

`gw.sim.toml`:

```toml
schema = 1

[[rule]]
on = { role = "BUS_A", send = { id = "0x100" } }
when = []
after = "2 ms"
emit = { role = "BUS_B", frame = { id = "0x100", data = 'hex"01 02"', dlc = "2" } }

[[rule]]
on = { role = "BUS_A", send = { id = "0x100" } }
when = []
after = "3 ms"
emit = { role = "BUS_C", frame = { id = "0x100", data = 'hex"01 02"', dlc = "2" } }
```

`routing.hbt`:

```
uses legacy.can BUS_A
uses legacy.can BUS_B
uses legacy.can BUS_C

test 1
  step 1
    BUS_A.send id=0x100 data=hex"0102"
    within 10 ms
      expect BUS_B.frame id=0x100 == hex"0102"
      expect BUS_C.frame id=0x100 == hex"0102"
```

```bat
hbs.exe --lang ko check routing.hbt --dut gw.dut.toml
hbs.exe --lang ko run routing.hbt --dut gw.dut.toml --simulated --out runs
```

결과: check exit 0, run `통과: 1`, exit 0.
