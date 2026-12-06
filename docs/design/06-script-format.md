# 6. 스크립트 형식

목차와 확정된 결정은 [README](README.md)에 있다.

형식 이름은 HBT, 확장자는 `.hbt`다. 이 장만 읽고 테스트를 쓸 수 있게 적었다. 형식 후보 넷을 세 관점에서 심사했고 셋 모두 들여쓰기 DSL을 1위로 꼽았다([부록 B](appendix-b-format-candidates.md)).

## 6.1 먼저 읽어 보기

```
uses supply main                   # 이 파일이 쓰는 역할: 타입과 이름
uses console uart

test 전원을 넣으면 부팅한다
  main.set voltage=12V limit=2A    # 역할.명령 이름=값
  main.on
    within 3 s                     # main.on에 붙은 창: 보낸 순간부터 센다
      expect uart.line contains "BOOT OK"
  teardown                         # 실패해도 실행된다
    main.off
```

읽는 법은 열 가지다.

1. 한 줄에 하나만 쓴다. 여러 줄에 걸친 값은 없다.
2. 들여쓰기가 소속이다. 안쪽 줄은 바깥 줄에 속한다.
3. 위에서 아래로 실행한다. 앞줄이 끝나야 다음 줄이 돈다. 번호 키는 없다.
4. 장비에 시키는 줄은 `역할.명령 이름=값 …`이다.
5. 양에는 단위를 붙인다. `12V`와 `12 V` 둘 다 된다. 단위가 없으면 오류다. 기본 단위는 없다.
6. 다른 곳에서 읽어 오는 값에는 `$`가 붙는다. `$dut.…`는 DUT 프로필의 값이다.
7. 판정하는 줄은 `expect`, `always`, `never`로 시작한다. 사람에게 묻는 `ask`도 판정하는 줄이다. 사람에게 지시하는 `operator`는 판정하지 않는다(6.6절).
8. "시간 안에 일어나야 한다"는 `within` 아래에 쓴다. 창은 자기가 붙은 명령에서 센다. step이 정해진 시간을 지켜야 하면 step의 첫 줄에 `slot`을 쓴다(6.5절).
9. `setup`은 준비, `teardown`은 정리다. 정리는 앞이 실패해도 돈다.
10. 장비 모델, 포트, 주소는 쓰지 않는다. 쓸 자리가 없다.

## 6.2 줄, 들여쓰기, 이름

- UTF-8이다. BOM과 줄바꿈 종류는 그대로 보존된다.
- 들여쓰기는 공백이다. 한 단계의 칸 수는 파일의 첫 들여쓴 줄이 정한다. 도구는 2칸을 쓴다. 다음 줄은 오류이고 어느 블록에도 붙이지 않는다: 단위의 배수가 아닌 줄, 한 번에 두 단계 깊어진 줄, 자식을 가질 수 없는 줄 아래의 줄, 윗줄이 주석이 되거나 깨져서 부모를 잃은 줄. 깨진 머리 줄 아래의 줄들은 머리 줄의 진단 하나로 묶는다.
- 줄 머리의 탭은 파일당 진단 하나와 일괄 수정으로 처리한다.
- 토큰은 ASCII 공백으로만 나눈다. 토큰 사이의 탭, 줄바꿈 없는 공백(U+00A0), 전각 공백(U+3000), 둥근 따옴표는 진단과 수정이 붙는다. 따옴표 안과 제목 안은 예외다.
- 줄의 첫 토큰은 키워드이거나 `역할.명령`이다. 사용자가 지은 이름이 줄 머리에 오지 않는다. 그래서 키워드 오타는 카탈로그 없이도 오타로 잡힌다. 예외는 명령 줄 아래의 인자 줄(`이름=값`)뿐이다.
- 키워드는 문맥으로만 예약된다. 줄 머리 키워드: `hbt uses import group param test about id tags duts needs on watch setup teardown step slot within expect then always never wait let call start update stop attach repeat for in ask operator`. 끝의 둘은 사람의 줄의 머리 키워드다([ADR 0043](../adr/0043-operator-lines-and-ai-turns.md)). `slot`(step의 시간)과 `then`(순서 기대의 자식 줄)은 [ADR 0067](../adr/0067-slot-time-and-ordered-expectations.md)이, `update`(도는 세션의 인자를 바꿈)는 [ADR 0061](../adr/0061-session-resources-aggregates-artifacts.md)이 더했다. 이 34개는 사람이 쓰는 키워드다. 그 밖에 CSV 초안 가져오기가 쓰는 줄 머리 `unconverted`가 하나 더 있다([ADR 0056](../adr/0056-csv-draft-import.md), 6.6절). 사람이 쓰는 목록, 완성, 도움말에는 나오지 않는다. 줄 안의 정해진 자리에만 오는 낱말: `until timeout each in as for full needs fail contains matches then`, 그리고 끝 읽기의 `at end`(조건 뒤, 줄의 마지막 두 토큰일 때만. 그 밖의 `at`은 지금처럼 단위 낱말일 수 있다). 조건 뒤의 `then`은 예약이고 줄 머리의 `then`이 순서 기대다. 그 밖의 자리에서는 이름으로 써도 된다(`probe.wait_halt timeout=5s`).
- 이름은 `[A-Za-z_][A-Za-z0-9_]*`이고 대소문자를 가린다(`KL30` 가능). 역할, 그룹, 인자, 핸들, 태그, 기능 표지, DUT 프로필, 레일, 변수의 이름이 모두 이 규칙을 따른다. 팩의 것은 점으로 한정한다(`acme.adc_read`).
- `test`, `step`, `about` 뒤는 줄 끝까지 그대로 제목이나 설명이다. 어느 언어로 써도 된다. 이 줄에서는 `#`도 글자다. `about`은 여러 줄로 반복해 쓸 수 있다.
- 그 밖의 줄에서 `#`은 줄 머리 또는 공백 뒤에서 주석을 시작한다(따옴표 밖).
- 첫 줄에 `hbt 1`로 형식 판을 적을 수 있다. 없으면 1이다.
- 병합 충돌 표식(`<<<<<<<`, `=======`, `>>>>>>>`)에는 전용 진단이 있다.

## 6.3 값, 단위, 참조

- **수.** 십진수(부호 가능, 소수점 양쪽에 숫자 필요), `0x`, `0b`, `_` 구분. 쓴 그대로 보존하고 정확히 계산한다. 순수 계층에 부동소수는 없다. 앞자리 0이 붙은 정수는 거부한다.
- **양.** 수와 단위다. 띄어도 붙여도 된다. 수 다음의 낱말은, 뒤에 `=`가 오지 않고 그 자리의 키워드가 아니면 단위다. 그래서 어휘 분석에 단위 표가 필요 없다. `0x` 수에는 단위를 붙이지 않는다.
- **단위 철자.** 제품 표는 철자를 하나하나 나열한다. 접두어를 아무 단위에나 곱하지 않는다(`Ms`, `MV`는 없다).

  | 차원 | 철자 |
  |---|---|
  | 전압 | `uV mV V kV` |
  | 전류 | `uA mA A` |
  | 전력 | `mW W kW` |
  | 저항 | `mohm ohm kohm Mohm` |
  | 주파수 | `Hz kHz MHz GHz` |
  | 시간 | `ns us ms s min h` |
  | 온도 | `degC K` |
  | 비율 | `% ppm` |
  | 자료 | `bit byte kB MB`, 속도 `bps kbps Mbps` |
  | 압력 | `Pa` |
  | 힘 | `N` |
  | 길이 | `m` |
  | 질량 | `g` |
  | 에너지 | `J` |
  | 정전용량 | `F` |
  | 인덕턴스 | `H` |

  팩이 타입 파일에서 단위를 더한다. 압력부터 인덕턴스까지의 일곱 차원은 제품 표에 기준 단위 하나만 있고, 같은 차원의 다른 단위(`kPa`, `mm`, `kg`)는 팩이 그 차원으로 선언한다(판단 D-24, [hbs_schema.md](../interfaces/hbs_schema.md) 4.5·4.6절). 단위 철자는 ASCII다. `µ`, `Ω`, `℃` 같은 글자는 진단과 수정이 붙는다. 보레이트 같은 개수는 단위 없는 정수다.
- **표준 표기.** 도구가 값을 써 넣을 때 인자 값은 붙여 쓰고(`voltage=12V`) 그 밖은 띄운다(`within 3 s`, `in 0.1 A .. 0.5 A`). 사용자가 친 글자는 고치지 않는다. `hbs fmt`와 편집기의 "문서 정리"는 요청했을 때만 돈다.
- **범위와 허용 오차.** `lo .. hi`는 양 끝을 포함한다. `v +- tol`의 tol은 같은 차원의 양이면 절대값, `%`이면 v에 대한 비율이다. `+-` 앞뒤는 띄운다.
- **글자.** `"텍스트"`의 탈출은 `\" \\ \n \r \t \xNN`(NN은 7F 이하)이다. `'원문'`에는 탈출이 없고 작은따옴표는 `''`로 쓴다. 바이트는 `hex"DE AD BE EF"`다. `true`, `false`, 열거 낱말(맨 낱말)이 있다.
- **경로.** 경로와 이미지 인자는 `'원문'`으로만 쓴다. 큰따옴표로 쓴 Windows 경로는 `\r`, `\t`가 다른 글자로 읽히므로 오류다. 상대 경로는 그 경로가 적힌 파일의 폴더가 기준이고 구분자는 `/`다. TOML 파일도 같은 규칙이다.
- **참조.** `$이름`은 `param`, 반복 변수, `let` 값을 읽는다. `$dut.<경로>`는 이번 실행의 DUT 프로필을 TOML 경로 그대로 읽는다: `$dut.rail.vbat.nominal`, `$dut.var.boot_banner`, `$dut.image.app`. `$secret.<이름>`은 이 PC의 비밀 저장소에 있는 값을 이름으로 가리킨다: 값은 `secret` 인자에만 쓰고, 실행 직전에 호스트가 풀며, 파일·기록·화면에는 이름만 선다([ADR 0062](../adr/0062-secrets-and-masking.md)). `$dut`과 `$secret` 혼자는 값이 아니다. 값 자리의 맨 낱말은 열거 낱말, 역할, 핸들뿐이다. 횟수와 시간 자리에도 참조를 쓴다(`repeat $dut.var.soak_count`). 산술과 글자 합성은 없다. 차, 비, 전력, 비트 필드, 정규식 같은 계산은 제품 팩 `calc`의 코드 명령으로 하고 그 값을 `let`으로 받는다(6.4절의 값의 흐름, [ADR 0059](../adr/0059-calc-code-commands.md)).

## 6.4 파일의 구조

```
file    = [ "hbt" N ]
          { "uses" TYPE ROLE [ "needs" GROUP.. ] | "import" 'path' }
          [ "setup" items ] [ "teardown" items ]             # 파일 범위: 이 파일의 테스트들을 감싼다
          { group | test }
group   = "group" NAME { about | param } body
param   = "param" NAME TYPE [ "in" range ] [ "=" value ]     # 자식 줄로 about 하나를 달 수 있다
test    = "test" TITLE
            { about | "id" NAME | "tags" NAME.. | "duts" NAME.. | "needs" FEATURE..
            | "on" "fail" ( "stop" | "continue" ) | "watch" ( "always" | "never" ) cond }
            [ "setup" items ]  body  [ "teardown" items ]
body    = { step | item }
step    = "step" [ TITLE ] [ slot ] items                     # step 안에 step은 쓰지 않는다
slot    = "slot" DURATION                                     # step의 첫 줄(앞에 주석만). 6.5절
            { judge | "expect" cond "at" "end" | "let" NAME "=" source }
items   = { item }
item    = action | window
        | "wait" DURATION | "wait" "until" cond "timeout" DURATION
        | "expect" cond | "let" NAME "=" source
        | "stop" NAME | "attach" NAME
        | "ask" value | "operator" value                      # 사람의 줄: 값은 글(6.6절). 창 안에는 쓰지 않는다
        | "unconverted" REASON 'row'                          # 변환 안 된 CSV 행(ADR 0056). 창 안과 그룹 안에는 쓰지 않는다
        | "repeat" COUNT body
        | "for" "each" NAME [ "in" values ] { "in" values } body
action  = ROLE "." VERB args | "call" QNAME args | "start" ROLE "." NAME args "as" NAME   # start: 스트림이나 세션
        | "update" NAME args                                  # 도는 세션의 인자를 바꾼다(ADR 0061)
            { NAME "=" value { NAME "=" value } }             # 자식: 인자 줄
            { window }                                        # 자식: 이 줄에서 세는 창
args    = [ value ] { NAME "=" value }
window  = "within" DURATION [ ".." DURATION ] [ "full" ]
            { judge | "let" NAME "=" source }
judge   = ( "expect" | "always" | "never" ) cond [ "for" DURATION ]
            { "then" cond }                                   # 순서 기대: 사건 expect 아래만, for 없이. 6.5절
cond    = source [ OP value | "in" range | "contains" text | "matches" text ]
source  = ROLE "." READING [ "." FIELD ] { NAME "=" value } | "call" QNAME args | "$" NAME [ "." FIELD ]   # ROLE 자리의 핸들: h.state, h.<필드>
OP      = "==" | "!=" | "<" | "<=" | ">" | ">="
values  = value { "," value }
REASON  = "unresolved" | "param" | "conflict" | "structure" | "timing" | "declaration" | "slot" | "hold"
```

- **명령.** `=` 양옆의 공백은 받아들인다. 이름 없는 맨 앞 값은 하나까지이고 스키마가 주 인자를 선언한 곳에서만 된다. 이름 붙인 꼴은 언제나 되고 도구는 그 꼴로 쓴다. 벤더 동작은 `역할.벤더.동작`이다. 역할에 묶이지 않는 것(그룹, 코드 명령, DUT 절차)은 전부 `call`로 부른다.
- **구획 순서는 고정이다.** 머리 줄, `setup`, 본문, `teardown`. `teardown` 뒤에 오는 것은 오류다.
- **조건은 언어의 것이다.** 플러그인 인자가 아니다. 조건 하나는 비교 하나다. `and`는 없다. `matches`는 양 끝이 고정된 와일드카드(`*`, `?`)이고 정규식이 아니다. 조건 없이 읽기만 쓴 줄은 "발생한다"는 뜻이고 사건에만 쓴다.
- **사건의 필드.** 점으로 고른다(`probe.halted.reason == breakpoint`). 안 고르면 타입이 정한 기본 필드다(`uart.line`은 `text`). 읽기 뒤의 `이름=값`은 그 읽기의 인자다. 질의의 인자이거나(`read32 addr=…`) 사건의 필터다(`frame id=0x123`). 어느 쪽인지는 타입 정의가 적고 도움말에 보인다.
- **비트 마스크.** 산술이 없으므로 읽기가 `mask` 인자를 받는다: `expect probe.read32 addr=0x40021000 mask=0xF0 == 0x30`.
- **값의 흐름.** `let`은 읽은 값이나 코드 명령의 출력에 이름을 붙인다. 한 번만 대입하고, 타입과 단위가 있고, 측정값으로 기록된다. 판정 없이 값만 남기는 측정에도 쓴다. 조건은 읽기, `call`, `$이름`을 왼쪽에 둘 수 있다.

  ```
  uart.send_line text="adc?"
    within 1 s
      let v_fw = uart.number pattern="VBAT={} mV" unit=mV   # 펌웨어가 말한 값
  expect main.voltage == $v_fw +- 100 mV                   # 계측기가 잰 값과 견준다
  expect call acme.adc_read ch=1 in 1.1 V .. 1.3 V          # 코드 명령의 출력을 바로 판정한다
  ```

- **계산.** 언어에는 산술이 없다. 제품 팩 `calc`의 코드 명령이 인자에서 값을 계산하고, 그 값의 출처는 계산이며 입력의 출처를 함께 지닌다(`계산(측정에서)`). 문법은 그대로 `call`과 `let`이다. 따르는 차원(`like`)은 계획이 정적으로 검사하므로 `$dv`는 전압이고 `100 mV`와 견준다. 창 안에서는 `call`을 쓰지 않는다(`source-not-sampled`, 그대로). 사건 사이의 시간차는 없다: 증거의 시각은 값이 아니다([ADR 0059](../adr/0059-calc-code-commands.md)).

  ```
  uart.send_line text="stat?"
    within 1 s
      let line = uart.line contains "STAT"
  let v_fw = call calc.capture_number text=$line pattern='VBAT=(\d+) mV' unit=mV
  let v_dmm = main.voltage
  let dv = call calc.abs_diff a=$v_dmm b=$v_fw
  expect $dv <= 100 mV
  let reg = probe.read32 addr=0x40021000
  expect call calc.bits value=$reg mask=0xF0 shift=4 == 3
  ```

## 6.5 창과 시간

**창은 자기가 붙은 줄에서 센다.** 붙은 줄이 눈에 보이므로, 무엇으로부터 3초인지 텍스트만 보고 안다.

| `within`이 놓인 곳 | 시작 s | 완료 d |
|---|---|---|
| `역할.동작` 줄, `start` 줄, `update` 줄 아래 | 요청을 보낸 순간 | 응답을 받은 순간 |
| `call` 줄 아래 | call이 끝난 순간 | s와 같다 |
| 블록 자리(어느 줄에도 붙지 않음) | 실행이 그 줄에 온 순간 | s와 같다 |

- `within T`의 판정 구간은 [s, d + T]다. 응답과 경주하는 사건도 세고, 느린 응답이 창을 갉아먹지 않는다.
- `within D .. T`의 판정 구간은 [d + D, d + T]다. 출력이 오르는 시간처럼 처음을 빼야 할 때 쓴다. `always`와 `never`를 지연 없이 동작 줄에 붙이면 보낸 순간부터 판정하므로 경고가 뜬다.
- 관측자는 붙은 줄을 보내기 전에 준비한다(구독과 장벽). 장벽 이전의 사건, 예를 들어 지난 전원 주기에 버퍼에 남은 부팅 배너는 "창 이전"으로 그리고 세지 않는다.
- 창은 안의 줄이 모두 결정되면 끝난다. `expect`는 만족한 순간(`for D`는 유지가 끝난 순간), `always`와 `never`는 위반한 순간 또는 창 끝에 결정된다. 그래서 배너가 300 ms에 오면 3초를 다 기다리지 않는다. 끝까지 채워야 하면 `within 3 s full`이라고 쓴다.
- 한 줄 아래에 길이가 다른 창을 여럿 둘 수 있다. 다음 줄은 창들이 끝난 뒤에 돈다.
- 중단 불가 동작(이미지 내려받기)에 붙인 `within 3 s`는 [보냄, 완료 + 3 s]라서 길다. 카드와 다이어그램은 시작 표식과 실제 구간을 그린다. 완료 뒤만 보려면 `within 0 s .. 3 s`다.
- `call`에 붙인 창은 call이 끝난 뒤부터다. 그룹 마지막 동작의 응답과 경주하는 사건까지 세려면 그 동작을 테스트에 직접 쓰고 거기에 붙인다.
- 블록 자리의 `within`이 동작 줄 바로 다음에 오면 경고와 빠른 수정이 뜬다. 그 창은 윗줄이 끝난 뒤에 열리므로 그 사이의 사건을 놓친다.

**판정 규칙.** 증거에는 구간이 있다(가장 이른 때, 가장 늦은 때).

- 통과는 증거 구간이 판정 구간 안에 통째로 들어갈 때만이다.
- 실패와 "없었다"는 통과(`never`, `always`, `for`)는 창 전체를 관측했다는 것이 확인될 때만이다. 워터마크가 창 끝을 지났고 표본 간격이 선언한 주기 안이어야 한다.
- 그 밖은 판정 불가다. 이유를 적는다: 창 안에서 일시 정지, 표본 없음, 가장자리에 걸침, 관측 공백.
- 폴링하는 레벨에서 `for D`와 `always`는 그 길이를 덮는 표본이 둘 이상 있어야 통과다. 모자라면 판정 불가("표본 부족")다. 판정마다 표본 수와 가장 긴 간격을 기록한다.

**대기.** `wait D`는 하한이고 늦은 정도를 기록한다. `wait until C timeout D`는 레벨 조건에만 쓴다. 그 줄에서 읽기 시작하고 C가 참이면 진행한다. 사건을 기다리는 일은 원인이 된 명령 아래의 `within`으로 쓴다. 그래야 경주에서 지지 않는다. 사건에 `wait until`을 쓰면 오류다.

**슬롯: step의 시간([ADR 0067](../adr/0067-slot-time-and-ordered-expectations.md)).** step의 첫 줄(앞에 주석만 올 수 있다)에 `slot W`를 쓰면 step이 자기 시간을 갖는다. S는 슬롯의 시작, E = S + W는 명목 끝이다.

```
test 1
  on fail continue
  step 1
    slot 10 ms
      # rx on B
      expect BUS_B.frame id=0x100 == hex"0102"
      # rx on C
      expect BUS_C.frame id=0x100 == hex"0102"
    # tx
    BUS_A.send id=0x100 data=hex"0102"
```

옛 CSV의 한 슬롯(`d_same_slot.csv`)을 바꾼 것이다(`fixtures/s13/slot/csv/d_same_slot.hbt`). 보낸 프레임이 B와 C에 10 ms 안에 와야 하고, step은 10 ms를 채운다.

| 것 | 뜻 |
|---|---|
| 준비 | 슬롯 아래 사건 줄의 관측자는 S 앞에 준비한다(구독과 장벽, 창과 같다) |
| 줄 | step의 줄(동작, `call`, `wait`, 창 밖 `expect`, `within`)은 지금처럼 차례로 돈다 |
| 판정 구간 | 슬롯 아래의 판정 줄은 [S, E]에서 판정한다. 아래 판정 규칙 그대로다 |
| 유지 | 줄이 다 끝나면 E까지 기다린다. 판정 줄이 일찍 결정되어도 E까지 간다 |
| 끝 읽기 | `expect C at end`는 E에 한 번 읽는다 |

- **기준점(격자).** 첫 슬롯의 S는 관측자의 준비가 끝난 실제 순간이다. 같은 본문에서 바로 앞 형제가 시간을 지킨 슬롯 step이면 S는 그 슬롯의 명목 E다. 그래서 깨우는 지터가 쌓이지 않고 잇닿은 슬롯의 평균 주기가 정확히 W다. 앞 슬롯이 넘겼거나, 끝 읽기가 있었거나, 일시 정지가 있었으면 S는 실제 순간이다(다시 기준을 잡음). 테스트 경계와 반복의 회차 사이는 잇지 않는다. 기록은 명목 시작(계산한 값)과 도착(잰 값)을 따로 적는다.
- **넘김은 경고다.** E에 슬롯의 줄이 끝나지 않았거나, 잇닿은 다음 슬롯의 준비가 끝나지 않았거나, E 뒤에 도착했거나, 일시 정지로 E를 넘겼으면 그 슬롯은 넘겼다. 「슬롯 시간 넘김」(넘긴 양과 늦은 것)이 기록, 결과, 실행 로그, 내보내기에 남고 그 슬롯의 판정 줄에 붙어 보인다. 넘김만으로 판정과 종료 코드는 바뀌지 않는다: 판정은 증거의 규칙대로다. 다음 슬롯은 실제 순간에서 온전한 W로 다시 시작한다. step 맨 위 줄들의 글자 그대로의 `wait` 합이 W 이상이면 정적 검사의 오류다(`slot-overrun`).
- **유지만 하는 슬롯.** 아래 줄이 없는 `slot W`는 step을 S + W까지 유지한다(「끄고 500 ms 유지」). 판정 줄이 없으므로 그 테스트는 지금처럼 판정 없음이다.
- 슬롯 step과 거기서 부른 그룹에는 `ask`, `operator`를 쓰지 않는다. 시뮬레이션은 가상 시계라 지터가 없다. 시뮬레이션 통과는 실시간 준수를 증명하지 않는다.

**순서 기대.** 창(`within`, `slot`) 안의 사건 `expect` 줄 아래에 `then C` 줄들을 쓴다. 머리 줄과 `then` 줄들이 순서 기대 하나이고 줄마다 판정이 따로 남는다.

```
    slot 20 ms
      expect BUS_B.frame id=0x100 == hex"01"
        then BUS_B.frame id=0x100 == hex"02"
        then BUS_B.frame id=256 == hex"03"   # 256 is the key 0x100
```

- 모든 줄이 같은 보는 열쇠(역할, 읽기, 필터 인자의 값)를 본다. 값은 해석한 값으로 견준다(`0x100`과 `256`은 같다). 필드와 비교는 줄마다 달라도 된다.
- k번째 줄은 판정 구간 안의 그 열쇠의 k번째 사건으로 판정한다(자리 대기). 맞으면 통과, 아니면 실패다. 사건이 k개가 안 되면 실패(없음)이고 창 전체를 관측했을 때만이다. 줄 수보다 많은 사건은 보지 않는다. 자리를 정할 수 없으면(시작 가장자리에 걸친 사건, 관측 공백) 남은 줄은 판정 불가다.
- 같은 열쇠의 다른 줄(맨 `expect`, `never`)은 순서 기대와 상관없이 모든 사건을 본다.

**끝 읽기.** 슬롯 아래의 `expect C at end`는 레벨을 E에 한 번 읽어 판정한다(줄과 유지가 끝나 E에 깬 뒤, 줄 차례로). 창 안의 레벨 `expect`(구간 안에서 한 번이라도 참)와 다르다. 증거는 [요청, 응답]이고 요청이 E보다 늦은 정도가 기록된다. 넘긴 슬롯에서는 줄이 끝난 뒤 곧 읽는다. 끝 읽기가 있는 슬롯 다음의 슬롯은 마지막 읽기의 응답에서 시작한다.

**아직 없는 것.** 서로 다른 스트림 사이의 차례("A 다음에 B가 A로부터 T 안")는 경주 없이 쓸 수 없다. 조건 뒤의 `then`은 그것을 위해 예약해 둔다([13장](13-risks-and-exclusions.md)).

## 6.6 줄마다의 의미

이 표가 규범이다. 표에 없는 조합은 오류다.

| 줄 | 쓰는 곳 | 하는 일 | 뜻대로 안 되면 |
|---|---|---|---|
| `역할.동작 …` | 어디나 | 가드를 지나 보내고 응답을 기다린다 | 한계 거부, 기한 초과, 장비 오류는 오류 |
| `call 이름 …` | 어디나 | 그룹을 그 자리에 펼친다. 코드 명령이면 실행한다 | 안쪽 줄의 규칙대로 |
| `wait D` | 어디나 | D 이상 기다린다 | 없음 |
| `wait until C timeout D` | 어디나, 레벨만 | C가 참이 될 때까지 읽는다 | 시간 초과는 실패 |
| `expect C` (창 밖) | 어디나, 레벨만 | 그 자리에서 한 번 읽어 판정한다 | 실패 |
| `let x = 읽기` (창 밖) | 어디나, 레벨만 | 한 번 읽어 이름을 붙이고 기록한다 | 읽지 못하면 오류 |
| `within …` | 동작 줄 아래, 블록 자리 | [6.5절](#65-창과-시간)의 구간을 연다 | 안쪽 줄의 판정 |
| `slot W` | step의 첫 줄 | 6.5절의 슬롯을 연다: 아래 판정 줄은 [S, S + W]에서 판정하고 step은 S + W까지 유지한다 | 시간을 넘기면 경고(「슬롯 시간 넘김」). 판정은 그대로 |
| `expect C` (창 안) | 창 | 구간 안에서 한 번이라도 참이다 | 창 끝까지 없으면 실패 |
| `expect C for D` | 창 | 참이 되어 D 동안 이어진다 | 실패 |
| `then C` | 창의 사건 `expect`(`for` 없음) 아래 | 순서 기대: 같은 열쇠의 k번째 사건이 C다 | 그 사건이 C가 아니거나 창 끝까지 없으면 실패 |
| `expect C at end` | `slot` 아래, 레벨만 | 슬롯의 끝에 한 번 읽어 판정한다 | 실패 |
| `always C`, `never C` | 창 | 구간 내내 참이다 / 한 번도 참이 아니다 | 위반한 순간 실패 |
| `let x = 읽기` (창 안) | 창 | 구간 안의 첫 값에 이름을 붙인다 | 값이 없으면 실패 |
| `watch always C`, `watch never C` | 테스트 머리 | setup 뒤부터 teardown 전까지 배경에서 본다 | 위반 시각을 기록하고 실패, 정리로 간다 |
| `start … as h`, `stop h`, `attach h` | 어디나 | 자원(스트림 잡기나 세션)을 잡는다, 놓는다, 산출물을 결과에 붙인다(세션이 정지에서 낸 아티팩트 포함) | 시작하지 못한 핸들은 "시작되지 않음"으로 기록하고 넘어간다 |
| `update h …` | 어디나(창 안과 `slot` 아래는 아니다) | 도는 세션의 선언한 인자를 바꾼다. 가드를 지나 보내고 응답을 기다린다([ADR 0061](../adr/0061-session-resources-aggregates-artifacts.md)) | 한계 거부, 기한 초과, 장비 오류는 오류 |
| `h.state`, `h.<필드>` | 조건과 `let`의 원천(레벨) | 세션의 상태(도는 중, 스스로 끝남, 실패, 정지함, 알 수 없음)와 선언한 필드를 읽는다. 상태는 엔진이 아는 값이고 필드는 세션의 폴 주기로 읽는다 | 레벨의 규칙대로. `unknown`은 모름이라 조건이 참도 거짓도 아니다 |
| `repeat N`, `for each` | 본문, step, 그룹 | 본문을 반복한다 | 안쪽 줄의 규칙대로 |
| `ask "질문"` | 본문, step, 준비, 정리, 그룹. 창 안, `watch`가 무장된 동안, 슬롯 step과 거기서 부른 그룹은 아니다 | 판정하는 줄이다. 사람에게 묻고 답을 기다린다. 예이면 통과, 아니오이면 실패다 | 물을 사람이 없으면 판정 불가(운영자 없음), 기다림의 한계가 지나면 판정 불가(운영자 응답 시간 넘김) |
| `operator "지시"` | `ask`와 같다 | 판정하는 줄이 아니다. 사람에게 지시를 보이고, 사람이 확인할 때까지 기다린 뒤 다음 줄로 간다 | 물을 사람이 없거나 한계가 지나면 그 테스트를 거기서 끊는다. 테스트는 판정 불가이고 이유는 `ask`와 같다. 남은 판정 줄은 미평가(그 이유)이고 정리는 돈다 |
| `unconverted REASON '행'` | 본문, step, 준비, 정리, 반복의 본문. 창 안과 그룹 안(깊이와 상관없이)은 아니다 | 변환 안 된 CSV 행을 원문 그대로 지닌다(CSV 초안, [ADR 0056](../adr/0056-csv-draft-import.md)). `hold`의 원문은 테스트가 닿지 않는 해제 명령이다. 아무것도 실행하지 않는다 | 정적 검사가 줄마다 `unconverted-line`(풀리지 않음)으로 계획을 거부한다. 실행이 건너뛰거나 고르지 않은 테스트의 줄도 그렇다. 다시 변환하거나 `.hbt`로 고쳐 쓴다 |

문맥이 결과의 종류를 정한다. 본문에서는 실패다. `setup` 안에서는 무엇이든 오류(준비 실패)다. `teardown` 안에서는 "정리 실패"라는 별도 결과이고, 계속 진행하며, 판정을 고쳐 쓰지 않는다. 빈 `within`과 빈 `step`, `always … for`, 창 밖에서 사건을 기대하는 줄은 오류다. `slot` 줄만 있는 step은 빈 step이 아니다(유지만 하는 슬롯).

**사람의 줄.** `ask`와 `operator`의 질문과 지시는 따옴표 글 하나다. `$` 참조를 쓰면 그 자리의 값으로 풀어 보인다(글 인자의 규칙과 같다). `within` 창 안과 `watch`가 무장된 동안(`watch`가 있는 테스트의 본문과 거기서 부른 그룹)에는 쓰지 않는다. 정적 검사의 오류이고 이유가 보인다(`ask-in-window`, `operator-in-window`, `ask-while-watching`, `operator-while-watching`). 사람에게 물을 통로가 없는 실행(명령줄 `hbs run`, 무인 허가 실행)에서는 위 표의 "물을 사람이 없으면"이 된다. 앱의 실행에서는 엔진이 앱에 묻고, 앱이 질문과 남은 시간을 보이고 사람의 답을 엔진에 준다. 한계는 앱이 실제 시간으로 재고, 지나면 시간 넘김이다(FX-ASK2). 이것은 시뮬레이션의 몫이다(엔진이 실제 시간을 모른다). 벤치에서는 엔진이 자기 시계로 한계를 재고 그 줄을 스스로 끝내며, 한계 뒤에 닿은 답은 받지 않고 그 줄은 시간 넘김으로 적힌다([7장](07-engine.md)의 「사람의 줄을 기다림과 무인 실행」, 계약 [hbs_runs.md](../interfaces/hbs_runs.md)의 「FX-ASK3 · 끝난 물음에 간 답, 줄의 끝, 잴 수 없는 한계」, 꾸러미 FX-ASK3). 기다림의 한계와 시간은 [7장](07-engine.md)과 [8장](08-debugging.md)이다. 물음, 지시, 답(예, 아니오, 확인, 없음, 시간 넘김)과 그 시각(엔진 시계)이 기록에 남고, 답한 사람의 신원은 적지 않는다. 코드 명령이 사람에게 묻는 호스트 콜백은 없다([ADR 0043](../adr/0043-operator-lines-and-ai-turns.md)).

## 6.7 판정과 실패 처리

- **판정.** 통과 / 실패 / 판정 불가(이유) / 미평가(이유) / 오류 / 건너뜀(이유) / 중단 / 판정 없음. 부모는 자식 가운데 가장 무거운 것을 따른다(중단, 오류, 실패, 판정 불가, 통과 순). 끝까지 돌았지만 판정 줄이 하나도 없는 테스트는 "판정 없음"이다. 통과가 아니다. `ask`는 판정 줄이고 그 값의 출처는 "사람의 답"이다. `operator`는 판정 줄이 아니다. `operator`가 끊은 테스트는 판정 불가(운영자 없음 또는 운영자 응답 시간 넘김)다. 테스트의 `setup` 안의 `ask`에 답이 없으면(물을 사람이 없거나 한계가 지나면) 준비 실패가 아니다: `operator`처럼 그 테스트를 끊고, 테스트는 판정 불가(같은 이유), 남은 판정 줄은 미평가(그 이유)이고 정리는 돈다. 무인 실행에서 사람의 줄이 든 테스트는 판정 불가로 남는다. `setup`의 `ask`에 "아니오"라고 답하면 준비 실패다. 보고서(JUnit, CSV)의 근거 줄은 테스트에 그 판정을 처음 준 줄이다. `operator`가 끊은 테스트에서 그 앞에 같은 판정의 줄이 없으면 근거 줄은 끊은 `operator` 줄이고, 관측은 답(없음, 시간 넘김), 출처는 "사람의 답"이다.
- **한 창 안의 줄은 함께 돌고 전부 판정된다.** 측정 다섯을 한 창에 쓰면 다섯 개의 판정이 남는다.
- **실패 뒤.** 기대가 실패하면 그 step의 남은 줄은 미평가다. 기본(`on fail stop`)은 남은 step도 미평가로 두고 정리로 간다. 테스트 머리에 `on fail continue`를 쓰면 다음 step을 돈다. 오류와 `watch` 위반은 언제나 정리로 간다(O9).
  - **슬롯 안의 실패.** `slot` 아래 판정 줄의 실패는 그 step의 줄을 끊지 않는다. 멈춤은 슬롯의 끝(유지 뒤)에 일어나고 위의 규칙을 따른다. step 맨 위의 줄(창 밖 `expect`, `within`의 판정)이 실패하면 지금처럼 step이 거기서 끊기고 슬롯은 유지 없이 끝난다(결정 안 된 슬롯 줄은 미평가). 판정 불가는 멈추게 하지 않는다. 슬롯 끝까지 미루는 것은 판정의 실패뿐이다. 슬롯 줄의 **오류**(가드가 거부한 읽기, 장비가 실패한 읽기, 묶이지 않은 값처럼 오류가 되는 것)는 미루지 않는다: 그 자리에서 슬롯을 끊고 지금의 오류 길(정리)로 가며, step의 남은 동작 줄은 나가지 않는다. 결정 안 된 슬롯 줄은 미평가다(판정 J192, J194, [hbs_engine.md](../interfaces/hbs_engine.md)의 「슬롯 줄의 오류」). 옛 CSV를 바꾼 테스트는 `on fail continue`를 쓴다: 옛 실행기는 판정을 끝에 하므로 실패 뒤의 슬롯도 다 보낸다([ADR 0067](../adr/0067-slot-time-and-ordered-expectations.md)).
- **테스트의 setup과 teardown.** setup이 실패하면 테스트는 오류다. teardown은 테스트에 들어갔으면 언제나 돈다. 자기 실패를 넘어 계속하고 기한이 있다.
- **파일의 setup과 teardown.** 이 파일에서 고른 테스트들의 앞뒤로 한 번씩 돈다. 한 번 굽고 전원을 넣은 뒤 작은 테스트 스무 개를 돌릴 수 있다. 파일 setup이 잡은 자원은 파일 범위가 소유하고 테스트 사이에 유지된다. 파일 setup이 실패하면 그 파일의 테스트는 전부 오류("파일 준비 실패")이고 파일 teardown이 돈다.
- **실행 묶음.** 파일 사이의 공통 준비·정리와 중단 정책은 실행 묶음 파일(`*.suite.toml`)이 선언한다. 언어는 바뀌지 않는다([ADR 0058](../adr/0058-run-suites.md)).
  - 묶음 범위(`scope`)는 `uses`, `import`, 그룹, 파일 범위의 `setup`/`teardown`만 든 `.hbt`다. `test`가 있으면 오류다. 그 setup은 첫 항목의 파일 setup 앞에 한 번, teardown은 마지막 항목의 파일 teardown 뒤에 한 번 돈다(setup에 들어갔으면 언제나). 잡은 자원은 파일 사이에 유지된다. 묶음 범위의 `let`은 그 파일의 줄만 읽는다.
  - 묶음 setup이 실패하면 모든 선택 테스트가 오류("묶음 준비 실패")이고 묶음 teardown이 돈다.
  - `stop_on`(낱말 `fail`, `inconclusive`, `error`. 기본은 빈 목록)에 드는 판정의 테스트가 끝나면 그 뒤의 선택 테스트는 미평가("묶음 중단")다. 들어간 파일의 teardown과 묶음 teardown은 돈다. 종료 코드는 판정이 정한다: 묶음 중단은 실행을 끊은 것(2)이 아니다.
  - 한 프로필의 묶음 실행은 실행 하나, 기록 하나다. 프로필 축(아래)은 묶음에도 그대로다. 묶음이 `duts`를 선언하면 그 목록이 프로필 축이고, 명령줄의 `--dut`와 겹치면 거부한다.
- **자원.** `start … as 이름`은 `stop 이름`까지 자원을 잡는다. 상태 쌍(on/off, close/open)은 (역할, 채널)을 잡는다. 범위(테스트, 파일)를 나갈 때 남은 것은 엔진이 타입의 안전 상태로 역순으로 놓고 "엔진이 해제"를 경고로 기록한다. 그룹이 시작한 자원은 그 그룹이 놓아야 한다. 콘솔 출력 전체를 결과에 붙이려면 `start uart.capture as log`와 `attach log`를 쓴다.
  - **세션([ADR 0061](../adr/0061-session-resources-aggregates-artifacts.md)).** 타입이 선언한 세션은 장비 쪽에서 계속 도는 일이다. `start bus.periodic id=0x100 data=hex"00 01" period=10ms as hb`로 시작하고, `update hb data=hex"00 02"`로 타입이 `update`에 적은 인자만 바꾸며(멈췄다 다시 시작하지 않으므로 출력에 틈이 없다), `wait until hb.state == finished timeout 30 s`처럼 상태를 기다리고, `stop hb`로 멈춘다. 핸들 이름은 그 파일의 역할 이름과 같을 수 없다. 엔진은 시작하기 전에 그 세션의 정지를 안전 계획에 싣고, 범위 끝에 남은 세션을 다른 자원처럼 놓으며("엔진이 해제"), 안전 상태로, 두 번째 정지, 제어 끊김에서는 세션을 먼저 멈춘다. 일시 정지 동안 벤치의 세션은 계속 돌고 시뮬레이션의 세션은 가상 시계와 함께 선다. 슬롯의 유지 동안에도 세션은 돈다. 핸들 읽기는 레벨이라 순서 기대(`then`)의 줄이 되지 못한다.
- **감시.** `watch never uart.line contains "PANIC"`, `watch always main.voltage in 11 V .. 13 V`. 계획에 폴링 주기를 적고, 그보다 짧은 변화는 놓칠 수 있다고 밝힌다.
- **적용 범위.** `duts a b`는 이 테스트가 해당하는 DUT 프로필의 목록이다. 실행의 프로필이 목록에 없으면 건너뜀("해당 없음")이다. 실행 하나는 프로필 하나(실행의 프로필)로 돈다. 여러 프로필은 프로필마다 따로 실행한다(아래 프로필 축). `needs 기능`은 없으면 건너뜀과 이유를 낸다.
  - 목록의 다른 프로필(목록 프로필)도 정적 검사를 받는다. 각 프로필은 자기 값과 자기 절차 파일로만 본다: `$dut.` 값과 한계, 테스트가 쓰는 역할의 존재·타입·`needs` 그룹, `call dut.이름`의 그룹이 그 프로필의 절차 파일에 있는지. 진단에 그 프로필의 이름이 붙는다. 범위는 그 프로필에 적용되는 테스트다(판단 D-7, D-19, D-23).
  - 이 실행에 적용되지 않는 테스트(`duts`, `needs`, 실행의 테스트 선택)만 쓰는 역할은 실행 프로필에 없어도 오류가 아니다. 적용되는 테스트가 그 역할을 쓰면 오류다. 여러 파일의 실행에서도 한 파일의 이 사정이 다른 파일을 막지 않는다(판단 D-20).
  - 목록 프로필을 읽지 못하면(없음, 읽지 못함) 그 `duts` 줄에 이름과 원인이 붙은 경고가 서고, 실행 프로필로 그 테스트와 같은 파일의 다른 테스트가 돈다. 실행 프로필 자신을 읽지 못하면 거부다(판단 D-21).
  - 프로필을 바꿔 가며 돌리는 일은 프로필 축의 실행이다(판단 D-28, [ADR 0040](../adr/0040-multi-profile-genericity.md)). 명령줄 `hbs run … --simulated`와 `hbs check`는 `--dut`를 여러 번 받고, 화면의 실행 설정은 프로필 여럿을 고른다. 프로필마다 따로 실행(검사)하고 한 기록에 두 프로필을 섞지 않는다. 실행은 프로필마다 기록 폴더를 따로 둔다. 끝에 프로필별 요약을 보이고, 종료 코드는 프로필 가운데 가장 나쁜 것이다. 실행의 나쁜 차례는 4, 2, 1, 0, 3이고 3(돈 테스트가 없음)은 모든 프로필이 3일 때만이다([hbs_cli.md](../interfaces/hbs_cli.md) 20.3.1절, 20.7.1절).
  - 벤치 실행은 프로필 하나다. 벤치에서 프로필을 바꾸는 것은 사람이 보드를 바꿔 끼우는 일이기 때문이다. 그래서 프로필을 차례로 도는 실행은 시뮬레이션뿐이고, `--bench`와 함께 준 둘째 `--dut`는 거부된다(판정 「FX-PROF의 막힘과 요청에 대한 판정」 3c). `hbs plan`도 프로필 하나다.
- **약한 근거.** 값의 출처가 "알 수 없음"이나 "지령(미확인)"이면 조건은 참도 거짓도 아니고 판정 불가다. 창 안 `expect`와 `wait until`에서는 그런 약한 표본 하나가 줄을 끝내지 않는다. 참인 표본을 계속 찾고, 끝까지 참인 표본 없이 약한 표본만 있으면 판정 불가다(판단 D-3). 되읽기 없는 릴레이의 `close`처럼 확인되지 않는 자극 뒤에 "없었다"가 통과하면 그 판정에 "자극 미확인"이 붙는다.
- **이름.** 한 파일 안에서 테스트 제목이 겹치면 오류다. 기록과 내보내기는 (파일, 제목)으로 테스트를 가리킨다. 제목을 바꿔도 이력을 잇고 싶으면 `id 이름` 줄을 쓴다. `tags`는 실행 선택(`hbs run --tag smoke`)과 탐색기 거르기에 쓴다.

## 6.8 그룹, 반복, 값 이어 쓰기

```
group power_up
  about 정격 전압과 전류 제한을 걸고 출력을 켠다
  param psu supply                          # 역할 인자. 타입 낱말이 장비 타입이다
  param limit current in 0.1 A .. 3 A = 2 A
    about 전류 제한
  psu.set voltage=$dut.rail.vbat.nominal limit=$limit
  psu.on
```

- 부를 때는 `call power_up psu=main limit=1.5A`다. 그룹이 건드리는 역할은 전부 역할 인자다. 그래서 부르는 줄에 어떤 역할에 전원이 들어가는지 보인다. 역할을 넘기는 길은 이것 하나다.
- 인자 타입 낱말: `voltage current power resistance frequency duration temperature ratio int bool text bytes address path image secret`, 열거 `(fast|slow)`, 장비 타입 이름(역할 인자). `secret` 인자는 `$secret.<이름>`이나 다른 `secret` 인자만 받고 기본값과 범위가 없다([ADR 0062](../adr/0062-secrets-and-masking.md)).
- `import '경로'`는 그 파일의 그룹만 들여온다. 테스트는 들여오지 않는다. 들여온 파일의 import는 따라오지 않는다. 순환은 오류다. 같은 이름의 그룹이 둘이면 import 줄의 오류다. 경로의 대소문자는 디스크의 이름과 정확히 같아야 한다.
- DUT 프로필의 절차 파일에 든 그룹은 `call dut.이름`으로 부른다. `duts`의 모든 프로필에 그 그룹이 있어야 하고, 실행은 실행 프로필의 절차로 푼다(6.7절의 적용 범위). 절차 파일도 테스트 파일처럼 `import`를 쓰고 그 닫힘이 실행의 입력이다. `extends` 사슬의 절차는 그룹 이름 단위로 합친다: 가까운 층의 같은 이름 그룹이 이기고 부모의 다른 그룹은 남는다. 그래서 보드 계열은 공통 절차를 바탕 프로필에 두고 변형은 다른 그룹만 적는다(판단 D-22, [ADR 0040](../adr/0040-multi-profile-genericity.md)). 팩의 그룹과 코드 명령은 `call acme.이름`이다.
- `step`이 든 그룹은 step 밖에서만 부른다.
- `repeat`와 `for each`는 본문, step, 그룹 어디에나 쓰고 겹쳐 쓴다. 계획에서는 반복 노드이고 메모리에 펼쳐 놓지 않는다. 횟수와 깊이의 상한은 코드 상수다. 결과 행에는 제목 옆에 반복 값과 회차가 붙는다(`off_time=1 s`, `37/1000`).
- 긴 값은 줄을 나눠 쓴다. 명령의 인자는 자식 줄로, `for each`의 값은 `in` 줄로 쓴다. 줄마다 식별자가 따로이므로 비교와 병합이 인자 단위로 된다.

  ```
  bus.send
    id=0x18FF50E5
    data=hex"01 02 03 04 05 06 07 08"

  for each v
    in 9 V, 12 V
    in 16 V
    step Supply sweep
      main.set voltage=$v limit=2A
  ```

## 6.9 흔한 실수와 메시지

```
boot.hbt:6:6    unresolved                 쓸 수 있는 팩 가운데 `acme.chamber` 타입을 주는 것이 없다. 줄은 그대로 두고 실행은 거부한다.
boot.hbt:10:32  error[unit-missing]        supply.set의 `limit` 인자는 전류인데 `2`에 단위가 없다. `2A`처럼 써라. 아무것도 가정하지 않았다.
boot.hbt:12:10  error[needs-window]        `uart.line` 읽기는 사건이다. 원인이 된 명령 아래의 `within`에 써라.
boot.hbt:13:12  error[unit-unknown]        `Ms` 단위는 없다. 밀리초 단위라면 `ms` 기호를 써라.
boot.hbt:14:11  error[tab-in-line]         토큰 사이에 탭이 있다. 공백으로 바꿔라. (빠른 수정)
boot.hbt:16:3   warning[window-not-attached] 이 `within`은 윗줄(`ign.close`)이 끝난 뒤에 열린다. 그 사이에 온 줄은 세지 않는다.
                                           `ign.close`에서 세려면 한 단계 들여 써라. (빠른 수정)
boot.hbt:17:5   warning[needs-hold]        `main.current` 읽기는 레벨이다. 범위를 한 번 스치기만 해도 통과한다.
                                           `expect … for 200 ms` 또는 `always`를 써라.
boot.hbt:20:7   error[orphan-indent]       이 줄이 속할 윗줄이 없다(윗줄이 주석이거나 오류다). 다른 블록에 붙이지 않았다.
boot.hbt:21:20  error[path-needs-raw]      경로는 작은따옴표로 쓴다. "scripts\reset.cmm"의 `\r`은 줄바꿈으로 읽힌다.
```

진단마다 파일:줄:칸(칸은 유니코드 스칼라 수), 바이트 범위, 고정된 종류 이름이 붙는다. 층은 구문, 구조, 결합 셋이다. "풀리지 않음"은 별도의 심각도다. 깨진 줄 하나에는 진단 하나를 내고 다음 줄에서 해석을 잇는다.

위 목록은 2단계 계약의 오류 말뭉치 `fixtures\s2\errors\boot.hbt`가 내는 진단이다. 줄과 칸은 그 파일의 것이고 차례는 위치의 차례다. 글은 같은 폴더의 `boot.messages`가 글자 그대로 싣는다([hbs_script.md](../interfaces/hbs_script.md) 27.4절, [hbs_plan.md](../interfaces/hbs_plan.md) 4.13.3절). 글은 [ux.md](../spec/ux.md) 13.3절의 조사 규칙을 따른다: 값(쓴 이름, 수) 바로 뒤에 받침에 따라 바뀌는 조사를 두지 않고, 값 뒤에 낱말(`타입`, `인자`, `읽기`, `단위`, `기호`)을 두거나 값을 괄호에 넣는다(계약 변경 UXR-L3, 판 2).

같은 말뭉치의 `cycle.hbt`는 `duts ecu_a ecu_b`(6행)의 테스트에서 `$dut.var.alive_id`(10행)를 부른다. `ecu_b`는 `extends = "ecu_a"`이고 `[var]`은 키 단위로 합치므로 `ecu_b`는 `boot_banner`만 적고도 `ecu_a`의 `alive_id`를 물려받는다(판단 D-27, [14장](14-example.md)). 그래서 그 줄에는 진단이 없다. 판단 D-27 앞에는 `[var]`을 쓴 층이 물려받은 `[var]` 전체를 바꿔서 그 줄이 `error[dut-value-missing]`(DUT 프로필 `ecu_b`에 `var.alive_id`가 없다)이었다. 목록 프로필의 값이 정말 없으면 지금도 그 종류이고 글이 그 프로필의 이름을 든다.

말뭉치는 이 목록 밖의 진단 넷도 낸다. 규칙이 그 줄에 그 진단을 주기 때문이다: `boot.hbt` 6행의 `error[role-undeclared]`(프로필에 역할 `box`가 없다), `boot.hbt` 11행과 15행, `cycle.hbt` 8행의 `warning[left-held]`(잡은 보유를 놓는 줄이 없다). 종류 이름의 전체 목록은 계약 문서에 있다: 구문과 구조 층은 [hbs_script.md](../interfaces/hbs_script.md) 20절, 결합 층은 [hbs_plan.md](../interfaces/hbs_plan.md) 4.12절이다.

첫 줄(`unresolved`)의 "쓸 수 있는 팩"이 어느 팩인지는 [4장](04-packs.md)의 신뢰와 안전이 정한다. 2단계에는 매니페스트의 어느 항목도 `run`을 선언하지 않은 팩이면 허용 상태와 상관없이 쓸 수 있고, 코드가 있는 팩은 쓸 수 없다([ADR 0028](../adr/0028-stage-2-contract-decisions.md)).

## 6.10 도구 기능이 텍스트에 얹히는 방식

- **무손실 편집.** 줄마다 `LineId`가, 토큰마다 바이트 범위가 있다. 폼 편집은 토큰 하나를 바꾼다. 새 인자는 줄 끝 주석 앞에 ` 이름=값`으로 들어간다. 명령에 기대를 더하는 일은 그 명령 아래에 자식 줄을 넣는 것이라 기존 줄을 건드리지 않는다.
- **주석과 빈 줄의 소속.** 노드 바로 위에 빈 줄 없이 붙은 주석 줄은 그 노드와 함께 움직인다. 줄 끝 주석은 그 줄과 함께다. 빈 줄은 제자리에 남는다. 이동 때문에 소속이 바뀐 줄은 편집 결과가 `reparented`로 보고한다.
- **들여쓰기 변경.** step을 반복 안팎으로 옮기면 옮긴 줄의 머리 공백이 바뀐다. 이것은 편집 국소성 규칙의 일부로 적어 두고, 검토 화면에는 "들여쓰기만 바뀜"으로 보인다.
- **카드.** `step` 블록 하나 또는 step 밖의 줄 하나가 카드 하나다. 카드에는 순서 있는 동작과, 동작마다 그 창의 레인(시작 표식, 실제 구간, 길이 칩)이 있다. `slot`이 있는 step은 머리에 슬롯 길이 칩과 step 전체에 걸친 레인을 갖고, 동작 눈금이 그 안에 서며, 순서 기대는 번호 붙은 줄, 끝 읽기는 레인 끝의 표식이다. 표 보기는 첫 릴리스에 없다.
- **다이어그램.** 분기가 없으므로 곧은 사슬이다. `call`, `repeat`, `for each`는 접는 상자다. 타임라인은 동작 눈금, 대기 간격, 창 막대(`always`는 띠, `never`는 빗금, `for`는 유지 표식, 시작 지연), `start`부터 `stop`까지의 자원 레인을 그린다. 슬롯은 명목 막대(계획)와 실측(기록)을 따로 그리고, 격자로 이은 슬롯에는 잇는 표식, 넘긴 슬롯에는 「슬롯 시간 넘김」과 넘긴 양을 붙인다.
- **자동 완성.** 줄 머리에서는 그 깊이에 쓸 수 있는 키워드와 역할. 역할을 고르면 `uses` 줄이 없을 때 넣어 준다. `역할.` 뒤에서는 그 타입의 명령(조건 안에서는 읽기만). 그다음은 빠진 인자. `=` 뒤에서는 열거 낱말, 단위, `$` 참조.
- **정적 검사.** 필요한 것에 따라 세 층이다: 텍스트만 / 레지스트리 / DUT 프로필과 벤치.
- **중단점과 단계 실행.** `step` 줄, 명령, call에 건다. 위치는 줄 id의 경로와 반복 회차다. 파일을 다시 읽거나 밖에서 고친 뒤에는 줄 비교로 다시 붙이고, 못 붙인 것은 "위치 잃음"으로 보인다.
- **기록에서 줄로.** 기록은 실행한 바이트를 품는다. 기록의 줄을 지금 문서의 줄에 줄 비교로 잇고 "같음 / 옮겨짐 / 사라짐"으로 보인다.
- **AI 검토.** step은 이어진 줄 범위 하나다. 줄 비교를 step 경계에서 자르고, 바뀐 step 하나가 수락 단위 하나다. step 밖에서는 테스트 머리 줄 묶음, setup, teardown, 그룹이 각각 한 단위다.
- **형식 도구.** 새 프로젝트에는 `.editorconfig`가 들어가고, 에이전트 프롬프트에 들여쓰기와 표기 규칙이 들어간다.

## 6.11 시나리오

**S1. 전원을 넣고 부팅을 확인한다.**

```
# boot.hbt -- 역할 이름만 쓴다. 실제 장비와 포트는 벤치 파일에서 연결한다.
uses supply main
uses relay ign
uses console uart

test Power-on boot check
  about 전원을 넣고 점화 릴레이를 닫은 뒤 3초 안에 부팅 배너와 소비 전류를 확인한다
  tags smoke power

  step Apply power
    main.set voltage=$dut.rail.vbat.nominal limit=2A
    main.on

  step Ignition on, DUT boots
    ign.close
      within 3 s                     # ign.close를 보낸 순간부터 응답 뒤 3초까지
        expect uart.line contains $dut.var.boot_banner
        expect main.current in 0.1 A .. 0.5 A for 200 ms

  teardown                           # 앞 단계가 실패해도 실행된다
    ign.open
    main.off
```

배너가 오고 전류가 200 ms 동안 범위에 머물면 창은 3초를 채우지 않고 끝난다.

**S2. 이미지를 굽고 실행한다.**

```
uses supply main
uses debugger probe

test Flash and run
  about 디버거로 이미지를 내려받아 실행하고 부팅 완료와 메모리 표식을 확인한다
  tags flash debugger

  setup
    main.set voltage=$dut.rail.vbat.nominal limit=2A
    main.on
    probe.connect

  step Download and start
    probe.load image=$dut.image.app   # 경로는 DUT 프로필에 있다. 굽기 전에 이미지 구간을 허용 영역과 대조한다
    probe.go
    wait until probe.var name="boot_state" == 3 timeout 5 s

  step Check the marker
    expect probe.read32 addr=0x20000000 == 0xCAFE0001

  teardown
    probe.halt
    main.off
```

**S3. 전원 주기를 값을 바꿔 가며 되풀이한다.**

```
uses supply main
uses can bus

group power_cycle
  about 전원을 끄고 off_time 뒤에 다시 켠다
  param psu supply
  param off_time duration in 10 ms .. 60 s
  psu.off
  wait $off_time
  psu.on

test Power-cycle regression
  about 전원을 껐다 켠 뒤 500 ms 안에 CAN 0x123 메시지가 다시 나오는지 확인한다
  tags regression can
  duts ecu_a ecu_b                   # 이 두 프로필에만 해당한다. 실행 한 번에는 프로필이 하나다

  setup
    main.set voltage=$dut.rail.vbat.nominal limit=2A
    main.on
    start bus.log as trace

  for each off_time in 100 ms, 1 s, 5 s
    step Power cycle and bus recovery
      call power_cycle psu=main off_time=$off_time
        within 500 ms                # call이 끝난 순간(psu.on의 응답 뒤)부터 센다
          expect bus.frame id=0x123

  teardown
    stop trace
    attach trace                     # 실패한 실행에도 로그가 결과에 남는다
    main.off
```

결과에는 `off_time=100 ms`, `1 s`, `5 s`가 붙은 step 판정 셋이 남는다. 전원을 끄기 전에 지나간 0x123 프레임은 "창 이전"이라 세지 않는다. 두 프로필을 모두 돌리려면 시뮬레이션 실행에 `--dut`를 두 번 준다. 실행 하나는 여전히 프로필 하나이고, 프로필마다 따로 돌아 기록도 따로다(6.7절의 프로필 축).
