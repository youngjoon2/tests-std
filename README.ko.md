[English](README.md) | **한국어**

<p align="center">
  <img src="docs/assets/hbstudio-logo.svg" width="112" height="112" alt="hbstudio 로고: 체크 표시로 끝나는 펄스">
</p>

<h1 align="center">hbstudio</h1>

<p align="center">
  <strong>임베디드 보드의 벤치 테스트를 쓰고, 검사하고, 실행하고, 디버깅하는 Windows 스튜디오입니다.</strong><br>
  테스트는 역할을 부르고, 장비는 팩에서 오고, 모든 장비 타입에는 가상 시계로 도는 시뮬레이션 쌍둥이가 있습니다.
</p>

<p align="center">
  <img alt="플랫폼: Windows" src="https://img.shields.io/badge/platform-Windows-0078D6?style=flat-square">
  <img alt="Rust 1.98.1" src="https://img.shields.io/badge/Rust-1.98.1-B7410E?style=flat-square">
  <img alt="UI: gpui" src="https://img.shields.io/badge/UI-gpui-5B5BD6?style=flat-square">
  <img alt="화면 언어: 영어와 한국어" src="https://img.shields.io/badge/UI-English%20%7C%20%ED%95%9C%EA%B5%AD%EC%96%B4-555555?style=flat-square">
  <img alt="실장비: 미검증" src="https://img.shields.io/badge/real%20hardware-not%20verified-E67E22?style=flat-square">
  <a href="#라이선스"><img alt="라이선스: MIT OR Apache-2.0" src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-0366D6?style=flat-square"></a>
</p>

<p align="center">
  <a href="#기능">기능</a> ·
  <a href="#동작-방식">동작 방식</a> ·
  <a href="#첫-테스트">첫 테스트</a> ·
  <a href="#명령줄">명령줄</a> ·
  <a href="#상태">상태</a> ·
  <a href="#시작하기">시작하기</a> ·
  <a href="#문서">문서</a>
</p>

---

hbstudio는 테스트를 직접 실행합니다. 텍스트에서 장비까지 경로는 하나입니다: 텍스트 테스트(`.hbt`) → 타입 있는 레지스트리 → 계획 → 창 없는 엔진 `hbs.exe` → 드라이버 프로세스 → 장비. 제품 밖의 어떤 것도 테스트를 해석하지 않고, 앱과 명령줄과 CI가 모두 같은 엔진을 지납니다.

> [!IMPORTANT]
> **시뮬레이션 통과는 실장비 검증이 아닙니다.** 이 저장소는 실험실 장비 없이 만들고 검사합니다. 벤치 쪽 경로(시리얼과 HID 통신, 디버거 드라이버, 첫 무장 실행)는 루프백과 메모리 안의 시험 상대로 자동 시험을 통과했지만, 아직 **실장비 미검증**입니다. [상태](#상태)를 보세요.

<p align="center">
  <img src="docs/manual/images/welcome.png" width="49%" alt="폴더를 열기 전의 환영 탭: 시작 아래의 작업 넷(시뮬레이션 벤치에서 예제 열기, 새 프로젝트, 내 벤치 설정, 폴더 열기)과 최근 폴더 하나">
  <img src="docs/manual/images/example-source.png" width="49%" alt="견본 프로젝트 bench-demo를 연 화면: 왼쪽 프로젝트 패널, 가운데 boot.hbt 원문, 오른쪽 expect 명령 도움말, 아래 25줄 중단점에서 멈춘 시뮬레이션 실행">
</p>
<p align="center"><sub>환영 탭과, 견본 프로젝트(<code>bench-demo</code>, 앱의 예제가 아님)의 <code>boot.hbt</code>를 원문 보기로 열고 시뮬레이션 실행을 중단점에서 멈춘 화면. main <code>6217106</code>의 한국어 화면을 One Dark 테마, 1400×860 창에서 찍은 <a href="docs/manual/README.md">사용 설명서</a>의 사진입니다.</sub></p>

## 기능

- **텍스트가 원천입니다.** 테스트(`.hbt`), DUT 프로필, 벤치 파일, 팩은 git에서 비교되는 줄 단위 텍스트입니다. 카드, 폼, 다이어그램은 그 텍스트의 보기이고, 편집은 건드린 바이트만 바꿉니다.
- **테스트는 포트가 아니라 역할을 부릅니다.** 테스트는 역할의 이름만 적습니다(`uses supply main`). DUT 프로필이 보드 종류 하나의 역할, 레일, 한계를 적고, 벤치 파일이 실제 장비와 배선을 묶습니다. 실행 한 번에는 DUT 프로필이 정확히 하나이고, 테스트 파일 하나가 프로필 여럿으로 보드 계열 전체를 맡을 수 있습니다.
- **장비는 팩에서 옵니다.** 장비 타입, 드라이버, 명령은 팩에 든 데이터입니다. 제품은 타입 `supply`, `relay`, `debugger`, `console`, `can`과 `raw` 끝점이 든 `std` 팩을 싣고, 사용자의 팩도 같은 매니페스트, 프로토콜, 적합성 시험을 씁니다.
- **장비 없이 시작합니다.** 모든 타입이 시뮬레이션 쌍둥이를 선언하고, `hbs-sim.exe`가 쌍둥이를 가상 시계로 돌립니다. 환영 쪽의 예제는 장비도 벤치 파일도 없이 돌고, 결과는 끝까지 시뮬레이션 실행으로 표시됩니다.
- **엔진이 보드를 지킵니다.** 한계를 넘는 호출은 거부하고 깎아서 보내지 않습니다. 전원을 넣으려면 사람이 벤치를 무장해야 합니다. 실행이 끝나는 모든 길이 안전 계획을 지납니다. 소프트웨어는 비상 정지가 아니고, 화면이 그렇게 말합니다. 벤치가 연결된 동안에는 대화 상자가 열려 있거나 글자 칸에 초점이 있어도 <kbd>Ctrl+Shift+F12</kbd>가 벤치를 안전 상태로 돌려 달라고 요청합니다.
- **결과는 아는 것만 말합니다.** 판정은 낱말입니다: `통과`, `실패`, `판정 불가(이유)`, `미평가(이유)`, `오류`, `건너뜀(이유)`, `중단`, `판정 없음`. 모르는 값은 모르는 값으로 남고, 없는 것이 0이나 통과로 바뀌지 않습니다. 실행마다 기록(`run.jsonl`)이 남고, JUnit XML, CSV, 줄 단위 CSV로 내보낼 수 있습니다.
- **테스트를 위한 디버거.** <kbd>F5</kbd>는 연 테스트를 시뮬레이션에서 디버그하고 <kbd>Ctrl+F5</kbd>는 실행합니다. 프로젝트에 남는 중단점, Step Over, Step In, Step Out, 한계가 있는 일시 정지, 계획 재생, 끝난 기록 걷기, 멈춘 자리의 이름과 값과 멈춘 까닭이 있습니다.
- **테스트 편집.** 프로젝트 패널에서 테스트나 선언된 그룹을 열고 같은 탭에서 `.hbt`, CSV, 단계, 다이어그램을 고릅니다. 원문 편집기는 완성, 빠른 수정, 선언으로 가기, 쓰는 곳 찾기, 프로젝트에서 찾기를 제공하고, 단계는 고른 슬롯의 계획을, 다이어그램은 사슬과 선언된 시간 표지를 보여 줍니다. 문제 패널의 진단에서 원문으로 이동할 수 있습니다.
- **화면 조작.** 파일·편집·보기·실행·디버그·벤치·도움말 메뉴와 팔레트가 명령과 키를 공유합니다. 상태 표시줄의 아이콘으로 패널을 바꿉니다. 처음에는 영어와 One Dark로 열리고 파일 → 설정에서 언어, 테마, 글자 크기, 단추 입체감을 바꿀 수 있습니다.
- **벤치 도구.** 벤치를 꾸리거나 있는 벤치에 장비를 더하는 마법사, 연결 확인과 무장이 있는 벤치 패널, 수동 조작이 있는 모니터, 적합성 시험이 있는 팩 관리자, 그리고 명령줄 벤치 실행을 위해 사람이 발급하고 보고 거두는 무인 실행 허가가 있습니다.
- **사람이 검토하는 AI 도우미.** ACP로 Claude, Codex, Copilot과 대화합니다. 에이전트는 사본에서 일하고 바꿀 안을 제안하며, 사람이 조각마다 받아들입니다. 사람의 승인을 받아 앱을 조작할 수도 있고, 그때도 사람과 같은 명령, 같은 가용성 검사, 같은 가드를 지납니다. 무장 확인과 AI가 시작한 벤치 실행마다의 확인, 변경의 수락, 팩 설치, 허가 발급은 사람만 합니다.
- **영어와 한국어.** 화면은 영어로 시작하고 설정에서 한국어로 바꿉니다. 명령줄은 `hbs.exe --lang ko`로 같은 일을 합니다.

## 동작 방식

```mermaid
flowchart LR
    hbt["테스트<br/>*.hbt"]
    dut["DUT 프로필<br/>*.dut.toml"]
    bench["벤치 파일<br/>*.bench.toml"]
    pack["팩<br/>타입 · 드라이버 · 명령"]
    reg["레지스트리<br/>타입 · 동작 · 명령 · 단위"]
    plan["계획<br/>테스트 + 레지스트리 + DUT 프로필 + 배선"]
    app["hbstudio.exe<br/>편집기 · 실행 · 디버거"]
    cli["hbs run · check · plan"]
    eng["엔진 hbs.exe<br/>가드 · 판정 · 무장 · 안전 계획"]
    sim["hbs-sim.exe<br/>가상 시계로 도는 쌍둥이"]
    drv["어댑터 프로세스<br/>접속점마다 하나"]
    dev["장비<br/>TCP · 시리얼 · HID · 벤더 DLL"]
    rec["실행 기록<br/>run.jsonl"]

    pack --> reg
    hbt & dut & bench & reg --> plan --> eng
    app -- "stdio 제어 통로" --> eng
    cli --> eng
    eng -- "시뮬레이션 실행" --> sim
    eng -- "벤치 실행" --> drv --> dev
    eng --> rec
```

- 앱은 장비에 닿지 않습니다. 시뮬레이션 실행마다, 그리고 벤치가 연결된 동안 엔진 `hbs.exe engine`을 stdio 제어 통로로 부립니다. 앱의 시뮬레이션 실행은 종료 코드와 기록의 뜻이 `hbs run --simulated`와 같습니다.
- 장비 타입은 데이터이고 그 쌍둥이도 데이터라서, 팩이 정의한 타입도 시뮬레이션됩니다.
- 드라이버는 능력마다 검증 수준을 보입니다: 선언됨, 자기 시뮬레이션과 일치, 이 장비에서 읽기 검증, 이 장비에서 동작·안전 검증. 이 판은 앞의 둘만 기록하므로 `hbs run --require verified`는 늘 사전 점검에서 거절됩니다.
- 앱은 AI 에이전트에게 MCP 서버 둘을 넘깁니다: 조회 전용 지식 서버(`hbs_knowledge_mcp`)와, 대화의 이름 있는 파이프로 앱에 닿는 조작 서버(`hbs_control_mcp`)입니다. 조작은 새 경로가 아닙니다. 앱이 사람이 부를 명령으로 그 조작을 실행합니다.
- 코드는 계층으로 나뉜 Rust 크레이트 54개입니다: 순수(IO, 시계, 스레드 없음), IO, 창 없는 실행 파일, 모델(gpui를 쓰되 그리지 않음), UI, 개발 전용 시험 도구, 네이티브 gate 도구. gate가 계층 규칙을 검사합니다.

## 첫 테스트

환영 탭의 **[시뮬레이션 벤치에서 예제 열기]**는 새 폴더 `hbstudio-example`에 작은 프로젝트를 쓰고 엽니다. 파일은 [`templates/welcome/`](templates/welcome)에서 옵니다. 테스트는 [`templates/welcome/welcome.hbt`](templates/welcome/welcome.hbt) 그대로입니다:

```text
uses console uart

test Welcome banner
  within 1 s
    expect uart.line contains "READY"
```

| 줄 | 뜻 |
|---|---|
| `uses console uart` | `console` 타입의 장비를 역할 이름 `uart`로 씁니다 |
| `test Welcome banner` | 제목이 `Welcome banner`인 테스트입니다 |
| `within 1 s` | 그 아래의 기대를 1초 동안 지켜봅니다 |
| `expect uart.line contains "READY"` | `uart`에서 `READY`가 든 줄이 오기를 기대합니다 |

테스트는 역할의 이름만 적습니다. DUT 프로필 [`board.dut.toml`](templates/welcome/board.dut.toml)이 `uart`가 `console`이라고 적고 시뮬레이션 모델을 가리킵니다:

```toml
schema = 1
name = "board"
sim = "board.sim.toml"

[role.uart]
type = "console"
```

모델 [`board.sim.toml`](templates/welcome/board.sim.toml)은 시작 300 ms 뒤에 `uart`로 `READY`를 냅니다:

```toml
schema = 1

[[rule]]
when = []
after = "300 ms"
emit = { role = "uart", line = "READY" }
```

앱에서는 <kbd>Ctrl+F5</kbd>가 연 테스트를 시뮬레이션에서 실행합니다. <kbd>F4</kbd>는 실행 설정 화면을 엽니다. 명령줄에서는 예제 폴더에서 이렇게 씁니다(꼴은 `hbs.exe help`의 사용법 줄을 따릅니다):

```bat
hbs.exe check welcome.hbt --dut board.dut.toml
hbs.exe run welcome.hbt --dut board.dut.toml --simulated --out D:\example\runs
```

`hbs run`의 결과 줄은 아래 꼴이고 종료 코드는 0입니다:

```text
[Simulation run] DUT profile: board
[Simulation run] Passed: Welcome banner
Record: D:\example\runs\<start UTC>-<number>
```

전체 벤치 예제(전원 장치, 점화 릴레이, 디버거, 콘솔, CAN 버스, 그룹 명령, 보드 프로필 둘, 배선이 든 벤치 파일)는 [설계 14장](docs/design/14-example.md)이고 그 파일들은 [`fixtures/s2/example/`](fixtures/s2/example)에 있습니다. 보드 계열 전체를 맡는 테스트 파일 하나의 예는 [`fixtures/s8/multi_profile/`](fixtures/s8/multi_profile)에 있습니다.

## 명령줄

`hbs.exe`는 창 없는 엔진입니다. 결과는 표준 출력으로, 진단과 오류는 표준 오류로 나갑니다.

| 명령 | 하는 일 |
|---|---|
| `hbs run` | 테스트를 시뮬레이터(`--simulated`)나 벤치(`--bench <파일> --arm <허가 id>`)로 돌리고 실행 기록을 남깁니다 |
| `hbs check` | 정적 검사: 테스트를 DUT 프로필마다 적재하고 계획을 짓습니다. 아무것도 돌리거나 쓰지 않습니다. `hbs check --bench <파일>`은 장비를 열지 않고 벤치 파일 하나를 검사합니다 |
| `hbs plan` | 테스트 파일 하나의 계획 글을 씁니다 |
| `hbs fmt` | `.hbt` 파일을 표준 표기로 정리합니다. `--check`는 바뀔 파일만 알립니다 |
| `hbs export` | 저장된 실행 기록을 JUnit XML, CSV, 줄 단위 CSV로 내보냅니다 |
| `hbs pack` | `pack test`는 팩의 적합성 시험, `pack enable`은 이 PC에서 팩 허용, `pack list`는 팩 자리와 상태를 보입니다 |
| `hbs probe`, `hbs safe` | 벤치의 실제 장비를 엽니다. `probe`는 보낸 바이트, 받은 원문, 신원을 보이고, `safe`는 저장된 안전 동작을 보내고 되읽어 확인합니다 |
| `hbs permit list` | 이 PC의 무인 실행 허가를 보입니다 |
| `hbs engine` | 앱이 쓰는 엔진 모드입니다. 사람이 칠 명령이 아닙니다 |

`hbs run`의 종료 코드: **0** 실패한 것이 없음, **1** 실패나 판정 불가인 테스트가 있음, **2** 거부, 오류, 중단, 정지, **3** 돈 테스트가 없음, **4** 기록 미완이나 끝 상태가 확인되지 않은 벤치 채널. 종료 코드 0은 모두 통과라는 뜻이 아닙니다: 판정 줄이 없는 테스트도 0으로 끝납니다.

> [!WARNING]
> `hbs run --bench`, `hbs probe`, `hbs safe`는 벤치 파일의 실제 장비를 열고, `run --bench`는 허가로 무장해 전원을 넣을 수 있습니다. 계측기의 워치독과 과전압·과전류 보호를 갖춘 뒤에만 쓰세요.

<details>
<summary><code>hbs.exe help</code></summary>

```text
Usage: hbs [--lang en|ko] <command>
Commands: run, fmt, check, plan, export, engine, pack, probe, safe, permit, help
Usage: hbs run <test.hbt>... (--dut <file.dut.toml>)... (--simulated | --bench <file> --arm <permit id>) --out <folder> [--test <id or title>]... [--tag <tag>]... [--image <name>=<path>]... [--require verified]
Usage: hbs fmt <file.hbt>... [--check]
Usage: hbs check <test.hbt>... (--dut <file.dut.toml>)... [--test <id or title>]... [--tag <tag>]... | --bench <file>
Usage: hbs plan <test.hbt> --dut <file.dut.toml> [--test <id or title>]... [--tag <tag>]...
Usage: hbs export <run-folder> --format junit|csv|csv-lines
Usage: hbs engine
Usage: hbs pack test <folder> | enable <folder> [--interpreter <absolute path>] | list [<project folder>]
Usage: hbs probe --bench <file> [--redacted]
Usage: hbs safe --bench <file>
Usage: hbs permit list [--format csv]
```

</details>

`hbs.exe --lang ko help`는 같은 12줄을 한국어로 씁니다. 결과 줄과 오류 글 전부의 두 언어 짝은 설명서의 [명령줄과 종료 코드](docs/manual/README.md#명령줄과-종료-코드) 장에 있습니다.

## 상태

수용 체크리스트 [`docs/spec/requirements.md` 4장](docs/spec/requirements.md#4-수용-체크리스트)에서 옮겼습니다. 상태 값은 `자동 시험으로 확인`, `소유자 확인 필요`, `실장비 미검증`, `미확인`입니다. 시뮬레이션 실행은 드라이버를 증명하지 않습니다.

| 영역 | 상태 | 항목 |
|---|---|---|
| 작업공간, gate, 이름 훑기, 옛 코드 지우기 | 자동 시험으로 확인(ACC-0.4는 소유자 확인) | ACC-0.1~0.5, ACC-7.1 |
| 언어, 파일, 계획, 기록, 시뮬레이션, 엔진, 첫 앱 화면(창 없는 시험) | 자동 시험으로 확인 | ACC-1.1~1.7, ACC-1.9, ACC-1.10, ACC-2.1~2.5, ACC-2.7, ACC-2.10~2.12 |
| 프로토콜 묶음 A, B, C, D 동결 | 자동 시험으로 확인 | ACC-1.8, ACC-2.8, ACC-3.13, ACC-5.5 |
| 안전 관문: 모든 동작 위치의 결함, 한계, 제어 통로의 끝과 심장박동, 죽은 엔진, 멈춘 어댑터, 고아 복구, I1~I13 | 자동 시험으로 확인. 쌍둥이와 결함 장치 위의 증명이고 실장비 검증으로 세지 않습니다 | ACC-3.1~3.7, ACC-3.16~3.30 |
| 앱 뒤의 실제 `hbs.exe`와 `hbs-sim.exe`, 폼, 디버그 표, 무장 대화상자, 환영 쪽 예제 | 자동 시험으로 확인 | ACC-3.8~3.12, ACC-4.1, ACC-4.2, ACC-5.1 |
| 관문 뒤에 켠 실장비 연결과 무장 | 자동 시험으로 확인 | ACC-3.13 |
| 시리얼과 HID 통신 | 실장비 미검증(자동 몫은 루프백과 메모리 안 상대로 확인) | ACC-4.3 |
| 디버거 드라이버(GDB RSP, TRACE32) | 자동 몫은 루프백 RSP 상대와 시험 DLL로 확인. 실제 GDB 서버와 벤더 DLL은 실장비 미검증. 두 드라이버 모두 flash 미지원 | ACC-5.2 |
| 바깥 팩, 실린 기술 파일의 적합성, 코드 명령, 참조 어댑터 | 자동 시험으로 확인(TCP는 루프백만). 실제 보드 실행과 실제 Python 실행은 소유자 확인 필요 | ACC-2.6, ACC-3.9, ACC-5.3, ACC-5.4 |
| 읽기 전용 탐침, 첫 무장 실행, 소유자의 실장비 확인표, 프로토콜 공개 안정 | 소유자 확인 필요(장비 없음) | ACC-3.15, ACC-4.4, ACC-7.3, ACC-7.4 |
| AI 대화와 검토 | 각본대로 답하는 ACP 상대로 자동 시험으로 확인. 실제 Claude, Codex, Copilot(로그인, MCP)은 소유자 확인 필요 | ACC-6.1~6.5 |
| AI의 앱 조작 | 자동 시험으로 확인(창 없는 시험, 재생 상대). 실제 에이전트와의 왕복과 실물 창은 소유자 확인 필요 | ACC-7.8~7.16 |
| 화면 언어, 명령을 치지 않는 작성, CSV 형식, 내보내기, 성능 R1~R5 | 자동 시험으로 확인. 실물 화면, GPU, IME는 소유자 확인 필요 | ACC-7.2, ACC-7.5~7.7 |
| 사용자 키 파일, 두 언어의 화면 글, UI/UX 리뷰(실행 시작, 탐색, 결과, 작업대, 첫 벤치, 기록 걷기, 중단점, 검토와 대화, 팩의 흐름) | 자동 시험으로 확인(창 없는 시험, 재생 상대). 엔진 쪽의 산문(ACC-7.29)은 미확인. 실물 화면은 소유자 확인 필요(ACC-7.22, ACC-7.39, ACC-7.51) | ACC-7.17~7.51 |
| 2~6단계의 소유자 화면 확인표 | 소유자 확인 필요. 6단계는 미확인 | ACC-2.9, ACC-3.14, ACC-4.5, ACC-5.6, ACC-6.6 |

## 시작하기

### 필요한 것

- Windows 10이나 11, x64.
- `%USERPROFILE%\.cargo\bin`의 rustup, 그리고 클론이면 git. `.git`이 없는 소스 묶음(트리를 압축 파일로 받은 것 같은)에는 git이 필요 없습니다.
- Visual Studio 2022 Build Tools의 *C++를 사용한 데스크톱 개발*(MSVC와 Windows SDK). 앱의 release 빌드는 gpui의 셰이더 때문에 SDK의 `fxc.exe`도 씁니다.
- 툴체인은 고정입니다: Rust 1.98.1, MSVC 호스트. [`rust-toolchain.toml`](rust-toolchain.toml)이 호스트까지 적은 이름을 적으므로 rustup은 기계 기본 호스트와 상관없이 트리의 모든 폴더에서 그 툴체인을 고릅니다. rustup override는 필요 없습니다.
- 실험실 장비는 필요 없습니다.

### 처음 한 번 준비하기(명령 프롬프트)

```bat
git clone -c core.autocrlf=false <repository-url> hbstudio
cd hbstudio
ops\setup.cmd
ops\setup.cmd apply
```

폴더 이름과 가지는 무엇이든 됩니다. `ops\setup.cmd`는 필요조건을 모두 확인하고 아무것도 바꾸지 않습니다. `ops\setup.cmd apply`는 (저장소이면) git 로컬 설정을 하고 rustup으로 고정 툴체인과 rustfmt·clippy를 설치합니다. 커밋 hook은 개발 PC의 여러 worktree 운영 배치에서만 설치하고, override는 걸지 않습니다. git, rustup, Visual Studio, Windows SDK는 설치하지 않습니다. `.git`이 없는 트리에서는 그 사실을 한 줄로 알리고 나머지를 확인합니다. 마지막 줄들은 PowerShell 실행 정책(그룹 정책 포함)을 읽어 이 PC에서 `.ps1` 진입점, gate, 명령 프롬프트 길이 도는지 알립니다. 정책은 바꾸지 않습니다. 그룹 정책이 AllSigned인 PC에서는 빌드·시험·실행을 명령 프롬프트 길로 하고 gate는 다른 PC에서 돌립니다.

### 빌드와 시험

PowerShell:

```powershell
.\ops\env.ps1
.\tools\cargo.ps1 build --release -p hbstudio
.\tools\cargo.ps1 test -p hbs_text --all-features
```

명령 프롬프트:

```bat
ops\env.cmd
tools\cargo.cmd build --release -p hbstudio
tools\cargo.cmd test -p hbs_text --all-features
```

- `env`가 먼저 셸을 확인합니다(현재 폴더가 트리 안인지, 그곳에서 rustup이 고르는 툴체인, Rust 1.98.1 MSVC 호스트). 어긋나면 이유를 보이고 멈춥니다.
- 빌드에는 네트워크가 필요 없습니다. 외부 패키지의 소스가 저장소의 `vendor\` 폴더에 있고, cargo는 오프라인으로 그 폴더만 읽습니다(`.cargo\config.toml`, [ADR 0055](docs/adr/0055-vendored-dependencies.md)). 그 폴더에 없는 패키지는 내려받지 않고 cargo의 오류가 됩니다. 툴체인, MSVC, Windows SDK, git은 저장소에 없습니다. 네트워크 없는 PC는 [`docs/process/setup.md`](docs/process/setup.md#12-네트워크-없는-pc) 12절대로 설치합니다.
- 클론이나 소스 묶음에서는 `cargo build`를 그대로 써도 되고, 작업 수는 cargo가 PC에 맞게 고릅니다. `tools\cargo.ps1`과 `tools\cargo.cmd`는 여러 worktree 운영 배치가 아니라는 것을 한 줄로 알리고 cargo를 인자 그대로 돌립니다.
- 개발 PC의 여러 worktree 운영 배치(`hbstudio`와 그 곁의 `hbstudio-wt`)에서는 cargo를 `tools\cargo.ps1`이나 `tools\cargo.cmd`로만 돌립니다. 모든 worktree가 빌드 자리 둘을 나눠 쓰고 작업 수는 4이며, 드라이브 여유가 30 GB 아래면 빌드를 거부합니다([`docs/process/setup.md`](docs/process/setup.md#0-어디서-시작하는가) 0절).
- PowerShell 프롬프트에서는 cargo의 구분자를 따옴표로 씁니다: `.\tools\cargo.ps1 clippy -p hbs_text --all-targets --all-features '--' -D warnings`.

gate는 PowerShell에서만 돕니다. 마지막 줄이 `[gate] PASS (…)`나 `[gate] FAIL [<단계>]: <이유>`입니다:

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Mode full
powershell -NoProfile -ExecutionPolicy Bypass -File tools\test-gate.ps1
```

### 빌드한 것 띄우기

이 저장소에는 설치 프로그램이 없습니다. 명령 하나가 제품 실행 파일을 release로 짓고 자기 worktree의 앱 실행 폴더 `target\app\`을 꾸립니다. 인자 `dev`를 주면 cargo의 dev 프로필로 지어 더 빨리 끝납니다(이 PC에서 확인해 볼 때):

```powershell
.\ops\build-app.ps1
.\ops\build-app.ps1 dev
```

```bat
ops\build-app.cmd
ops\build-app.cmd dev
```

그다음 `target\app\hbstudio.exe`를 띄웁니다. 프로그램은 PATH가 아니라 자리로 서로를 찾고, 이 폴더에는 그 자리의 것이 있습니다: `hbstudio.exe`는 자기 폴더의 `hbs.exe`를 띄우고, `hbs.exe`는 옆에 있는 `hbs-sim.exe`, `hbs-driver-std.exe`, 제품 팩 폴더 `packs\`(이 저장소 [`packs/`](packs)의 사본)를 씁니다. 제품 팩 calc의 계산 프로그램은 빌드가 지어 그 팩 폴더에 넣습니다(`packs\calc\bin\hbs-cmd-calc.exe`). 팩이 나열한 파일이라 그 자리에서만 돕니다. AI 도우미는 같은 자리의 `hbs_knowledge_mcp.exe`가, AI 조작은 `hbs_control_mcp.exe`가 있어야 합니다. `templates\`는 [`templates/`](templates)의 사본으로, 복사해 쓰는 드라이버 템플릿 팩입니다. 그 가운데 디버거 팩 템플릿 둘에는 드라이버가 함께 듭니다(GDB 서버용 `templates\rsp_debugger\hbs-driver-gdb.exe`, TRACE32용 `templates\t32_debugger\hbs-driver-t32.exe`). `manual\`은 [`docs/manual/`](docs/manual)의 사본으로, 도움말 → 설명서가 여는 설명서입니다. `notices\`에는 라이선스가 듭니다: 저장소의 라이선스 둘, 실행 파일이 싣는 제3자 코드·값·파일의 고지문(`NOTICE.md` 파일과 그것이 적은 글꼴·아이콘·색·GPUI의 라이선스, 트리의 경로 그대로), 그리고 [`third-party/`](third-party/README.md)의 사본 `notices\third-party\`(실행 파일이 링크하는 외부 패키지의 목록과 라이선스 본문)입니다. 어느 프로그램도 그 폴더를 읽지 않습니다. 폴더를 받는 사람을 위한 것입니다. `.\tools\cargo.ps1 build --release -p hbstudio`만으로는 `hbstudio.exe` 하나만 생깁니다.

- 스크립트는 먼저 `env`처럼 셸을 확인하고, `tools\cargo.ps1`이나 `tools\cargo.cmd`로 짓습니다(`build --release --locked`. 운영 배치에서는 같은 빌드 자리). `.git`이 없는 소스 묶음에서도 됩니다.
- 돌릴 때마다 `target\app\`을 새로 꾸리고, 그 밖은 지우지 않습니다. 빌드가 실패하거나 트리에 고지문이나 `third-party\`가 없으면 폴더는 그대로 두고, 마지막 줄이 이유를 말하며 종료 코드는 0이 아닙니다.
- 개발 빌드로 꾸린 폴더에는 `DEV-BUILD.txt`가 있어 그 사실과 배포용이 아님을 밝힙니다. 인자 없이 돌리면 폴더를 새로 꾸리므로 그 파일이 남지 않습니다.
- 디버거 드라이버 `hbs-driver-gdb.exe`와 `hbs-driver-t32.exe`는 `hbs.exe` 곁에 두지 않습니다. 그 드라이버는 자기를 나열한 디버거 팩의 폴더에서만 돌기 때문에, 각자의 팩 템플릿 폴더에 듭니다. 그 폴더를 프로젝트의 `.hbstudio\packs\`로 복사하고 `target.toml`에 타깃을 적은 뒤 팩 관리자에서 허용해 씁니다(설명서 [디버거 팩](docs/manual/README.md#디버거-팩)).
- 다른 PC에 가져가려면 `.\ops\package-app.ps1`(`ops\package-app.cmd`)을 쓰세요. release 빌드로 꾸린 폴더를 `target\dist\hbstudio-{판}.zip`으로 묶고 SHA-256을 `hbstudio-{판}.zip.sha256`에 씁니다. 판은 `Cargo.toml`의 `[workspace.package]` `version`입니다. 묶은 뒤 빈 폴더에 풀어 파일, VC++ 런타임 DLL을 가져오는 실행 파일이 없는지, `hbs.exe help`를 확인합니다. 실행 파일은 C 런타임을 정적으로 링크하므로(`.cargo\config.toml`) 받는 PC에 VC++ 재배포 패키지가 없어도 됩니다. 설치 프로그램과 서명은 없습니다([`tools/README.md`](tools/README.md)의 Portable ZIP).

그다음은 설명서의 [빠른 시작](docs/manual/README.md#빠른-시작)이 첫 실행을 안내합니다. 명령줄에서는 `target\app\hbs.exe`로 [첫 테스트](#첫-테스트)의 예를 돌립니다.

## 문서

문서는 대부분 한국어입니다. [`tools/README.md`](tools/README.md)와 `NOTICE.md` 파일은 영어입니다. 폴더마다 누가 무엇을 읽는지는 [`docs/README.ko.md`](docs/README.ko.md)에 있습니다.

| 하려는 일 | 시작할 곳 |
|---|---|
| 앱 쓰기 | 사용 설명서 [`docs/manual/README.md`](docs/manual/README.md)의 [처음 띄우기와 화면 언어](docs/manual/README.md#처음-띄우기와-화면-언어), 그다음 [빠른 시작](docs/manual/README.md#빠른-시작) |
| 테스트 쓰기 | 설명서의 작성, 프로필, 판정 장과 [설계 6장](docs/design/06-script-format.md)(`.hbt` 형식) |
| 설계 이해하기 | [`docs/design/README.md`](docs/design/README.md), 그다음 0, 1, 2장 |
| 왜 그런지 알기 | 결정 기록 [`docs/adr/README.md`](docs/adr/README.md) |
| 코드 고치기 | [`docs/architecture/overview.md`](docs/architecture/overview.md), [`docs/process/workflow.md`](docs/process/workflow.md), [`tools/README.md`](tools/README.md), [`AGENTS.md`](AGENTS.md) |
| 앱이 지금 무엇을 하는지 알기 | 기능 사양서 [`docs/spec/functional-spec.md`](docs/spec/functional-spec.md): 구현된 기능마다 입구, 한계, 검증 수준 |
| 코드가 어디 있는지 찾기 | 코드 지도 [`docs/architecture/code-map/README.md`](docs/architecture/code-map/README.md)(크레이트, 기능에서 코드로, 자주 하는 변경을 고치는 법)와 실행 구조 [`docs/architecture/runtime.md`](docs/architecture/runtime.md)(프로세스, 통로, 스레드, 흐름) |
| 일을 이어받기 | [`docs/process/handover.md`](docs/process/handover.md): 누가 무엇을 먼저 읽는지, 기준 커밋에서 끝난 것과 열린 것, 처음 할 명령 |

## 저장소 구성

```text
crates/        Rust 크레이트 54개(hbs_*): 순수, IO, 실행 파일, 모델, UI, 개발 전용 testkit, gate 도구
packs/std/     제품 팩: 타입 supply, relay, debugger, console, can과 raw 끝점
packs/calc/    제품 팩: 계산 코드 명령 열둘(프로그램 hbs-cmd-calc.exe는 빌드가 짓는다)
templates/     환영 쪽 예제와 드라이버 템플릿 팩
conformance/   장비 타입마다의 적합성 시험 벡터
fixtures/      손으로 만든 시험 데이터, 단계별
third-party/   실행 파일이 링크하는 외부 패키지의 라이선스 본문(tools\third-party.ps1이 쓴다)
vendor/        cargo가 오프라인으로 빌드에 쓰는 외부 패키지의 소스(tools\vendor.ps1이 짓는다)
docs/          설계, 결정, 계약, 규칙, 명세, 절차, 사용 설명서
ops/           셸 확인, 처음 준비, 꾸러미 worktree, 커밋 hook
tools/         gate, 빌드 자리를 지키는 cargo 래퍼, 계층과 훑기 정책
```

## 개발 방식

설계가 먼저이고 글로 남습니다: [`docs/design/`](docs/design)이 규범 설계이고, 설계를 바꿀 때마다 [`docs/adr/`](docs/adr)에 결정 기록이 남습니다. 일은 꾸러미로 나뉩니다: 계약(설명 문서, 컴파일되는 골격, 손으로 만든 fixture)이 구현보다 먼저 병합되고, 구현 에이전트는 범위 파일 안에서 자기 worktree로 일하며, 꾸러미마다 gate를 통과해야 병합됩니다([`docs/process/workflow.md`](docs/process/workflow.md)). [`AGENTS.md`](AGENTS.md)가 그 에이전트들의 규칙입니다.

## 라이선스

`MIT OR Apache-2.0`. hbstudio는 아래 둘 가운데 하나를 골라 쓸 수 있습니다.

- Apache License, Version 2.0([`LICENSE-APACHE`](LICENSE-APACHE))
- MIT 라이선스([`LICENSE-MIT`](LICENSE-MIT))

따로 밝히지 않는 한, 이 저장소에 넣으려고 일부러 낸 기여(Apache-2.0 라이선스가 정의한 뜻)는 위와 같은 이중 라이선스를 따르며 다른 조건은 붙지 않습니다.

아래의 제3자 자료는 각자의 라이선스를 따릅니다.

## 감사의 말

저장소의 `NOTICE.md` 파일([`crates/hbs_ui/NOTICE.md`](crates/hbs_ui/NOTICE.md), [`crates/hbs_shell/NOTICE.md`](crates/hbs_shell/NOTICE.md))에서 옮겼습니다:

- **[gpui](https://github.com/zed-industries/zed)**: Zed 저장소의 커밋 `e8bc16acee5ae1937600d571d441c4b5d7b0d288`(v1.28.1)에 고정, Apache-2.0. UI 프레임워크이고, GPUI API를 옮긴 곳은 파일마다 notice에 적혀 있습니다.
- **실은 글꼴.** 화면에는 IBM Plex Sans KR, 원문 편집기에는 D2Coding을 사용합니다. 두 글꼴의 라이선스는 SIL Open Font License 1.1입니다. [원본과 라이선스](crates/hbs_ui/NOTICE.md)
- **One Dark와 One Light**의 색 값: 같은 커밋의 Zed `assets/themes/one/one.json`에서 옮겼습니다. MIT, Copyright (c) 2014 GitHub Inc.
- **[Lucide](https://github.com/lucide-icons/lucide/releases/tag/0.577.0) 0.577.0** 아이콘: SVG 파일을 바꾸지 않고 씁니다. ISC, 그리고 Feather에서 온 부분의 MIT 고지, Copyright (c) 2013-present Cole Bemis.
- 모양, 배치, 키, 상호작용은 **Zed**를 기준으로 삼습니다(결정 D5, [`docs/spec/zed-reference.md`](docs/spec/zed-reference.md)).
- 실행 파일이 링크하는 외부 패키지(crates.io와 Zed 저장소의 것)는 각자의 라이선스를 따릅니다. [`third-party/README.md`](third-party/README.md)가 패키지마다 판, 출처, 라이선스 식, 라이선스 본문을 적습니다.
