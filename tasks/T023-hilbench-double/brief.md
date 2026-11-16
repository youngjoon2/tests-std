# T023 hilbench 대역의 첫 부분: 조회 다섯에 가정 행대로 답하는 실행 파일 (`hbs_hilbench_double`)
- task: T023-hilbench-double | assignee: dev-b | worktree: D:\hbstudio-wt\dev-b
- branch: task/T023-hilbench-double | base: main@2183a738e891f64c906979dcc411ba8d605cc870 | Instruction-Rev: 9

이 작업은 개발 전용 패키지 `hbs_hilbench_double`을 처음 만든다. 해석 쪽(T022, dev-a)과 다른 개발자가, 같은 가정 대장의 행에서 따로 옮긴다. 이것이 이 나눔의 목적이다(T022 매니저 결정 2). 대역을 띄워 T022의 조회를 확인하는 계약 시험은 T024다.

## 문제

hbstudio는 hilbench 없이 개발한다. 그래서 가정한 계약대로 답하는 대역이 필요하다. 지금 대역은 없다. 근거는 다음과 같다.
- **대역의 정의**: "가정 계약(과 제안 계약)대로 응답하는 실행 파일. 응답은 가정 목록에서 손으로 옮긴 fixture다."(`overview.md` 4장의 "개발 전용" 행, FX-3)
- **대역의 지정**: 실제 설치본과 같은 방식(설정 1의 실행 파일 경로)으로 지정하고 capabilities로 자신을 밝힌다. 따로 켜는 스위치는 없다(I6, ST-5).
- **연동 시험**: 대역 상대 계약 테스트로 한다. 구성은 "문서에 있는 것만"과 "제안 포함" 둘이다(TS-7). 이 작업은 앞의 것만 한다.
- **조회 명령**: 문서 04 §1 L10~L14(HC-004)다.
  - `capabilities --json`
  - `catalog --json`
  - `kb status --json`
  - `kb search <질의> --kind <kind> --top-k <n> --json`
  - `kb get <id> --json`
- **응답의 형태**: 가정 대장 14.2절의 HC-196~HC-204(main c4bbb62부터)와 경로의 행이다.
  - 경로의 행은 HC-075, HC-076, HC-102, HC-155, HC-156이다.
  - 문서에 이름이 있는 키와 Studio가 고른 키가 행마다 밝혀져 있다.
- **대역 표시**: hbstudio가 정한 대역의 계약이고 hilbench의 행이 아니다(가정 대장 0절의 메모). 모양은 [결정 1]을 따른다.

## 목표

1. hilbench와 같은 인자를 받는 단독 실행 파일 `hbs_hilbench_double`을 만든다.
   - 조회 다섯에 가정 행에서 손으로 옮긴 응답으로 답한다.
   - 앱의 설정 1에 그 경로를 넣으면 그대로 쓸 수 있다.
2. 시나리오(정상과 주입 상황)를 실행 파일의 이름으로 고른다. capabilities가 대역 표시와 시나리오 이름을 낸다.
3. 대역 자신의 시험이 있다. 응답이 가정 행의 형태를 지키는지와, 인자·이름별 동작을 확인한다.
4. 이 패키지는 T025의 "개발 전용" 규칙을 지킨다. 제품 모듈은 이 패키지에 의존하지 않고, 이 패키지는 해석 코드를 쓰지 못한다.

## 필독

- `AGENTS.md` (Instruction-Rev 9. 3절의 hilbench 금지 사항, 5절, 6절의 보호 경로)
- `docs\04_CLI_MCP_연동_핵심.md` §1(L10~L20), §2(L26~L33), §6(L84)
- `docs\contracts\assumed-contract.md`
  - 0절(읽는 법, 대역 표시의 메모)
  - 1절의 HC-004, 8절(HC-075~HC-082), 11절의 HC-102
  - 14.2절의 HC-155~HC-161과 **HC-196~HC-204**
  - 14.4절
- `docs\architecture\overview.md` 4장의 "개발 전용" 행, 5장(T025가 고친 "개발 전용" 규칙과 R3의 예외)
- `docs\architecture\quality-rules.md` ST-4·ST-5, FX-1~FX-3, TS-1·TS-6·TS-7·TS-10, HB-3
- `D:\hbstudio-wt\coord\tasks\T022-hilbench-query\brief.md` 전부. 특히 수용 기준 3·4·6·12·13·14·17과 매니저 결정. 대역이 주입할 상황을 해석기가 어떻게 받는지가 거기 있다.
- `D:\hbstudio-wt\coord\tasks\T025-gate-devonly\brief.md`의 네 규칙
- T022가 병합되었다면 `docs\interfaces\hbs_hilbench.md`. 해석기의 소스는 읽지 않는다(아래 "그 밖의 제약").

## 제약

### 수정 가능 경로
- crates/hbs_hilbench_double/**
- Cargo.toml
- Cargo.lock

### 이번에 허용하는 보호 경로
- Cargo.toml (루트. `[workspace] members`에 `crates/hbs_hilbench_double` 한 줄만)
- crates/hbs_hilbench_double/Cargo.toml (새 매니페스트)
- Cargo.lock (새 워크스페이스 패키지와 결정 3의 dev 의존 연결만. 새 외부 패키지는 없다)

### 접점
- 쓰는 접점: 없음. 해석기(접점 7)의 코드나 타입을 쓰지 않는다.
- 제안할 접점: 없음. 대역의 계약(시나리오, 대역 표시)은 이 패키지의 README에 적는다.

### 승인된 의존성 변경
- 일반 의존과 build 의존은 없다. 워크스페이스 패키지도 외부 패키지도 없다(T025 규칙 1·4).
- dev 의존은 결정 3대로 `serde_json`(=1.0.154. 이미 lock에 있다) 하나이고, 시험이 응답의 형태를 확인할 때만 쓴다. 워크스페이스 패키지는 dev 의존으로도 쓰지 않는다. `hbs_hilbench`와 `hbs_catalog`는 T024에서 더한다.

### 범위 밖
- **계약 시험(T024)**: 대역을 띄워 T022의 조회를 확인하는 것
- **MCP**: `mcp serve`와 도구. 대역의 MCP 쪽은 검사·job 단계에서 더한다.
- **실행 관련**: 검사, 실행 시작·취소, `bench`, `config`(setup, probe), `--mock`(I10, HB-3, HB-5). 이 인자들에는 오류로 답한다(수용 기준 7).
- **"제안 포함" 구성**(TS-7의 둘째): 제안 P1~P8의 필드, 분류·역할·증거 종류를 답하는 응답(T022 매니저 결정 4)
- **앱 쪽**: 설정 1을 읽는 것, 대역 사용 중 표시 같은 앱의 동작
- **설치본**: 설치본에서 이 패키지를 빼는 일(M8)
- **다른 패키지**: `hbs_hilbench`를 비롯한 다른 패키지와 `tools/`, `docs/`의 수정

### 그 밖의 제약
- **응답은 가정 행에서 손으로 옮긴다**(FX-3).
  - `hbs_hilbench`의 소스, 타입, fixture를 읽거나 복사해 응답을 만들지 않는다. T022가 병합되었더라도 같다.
  - 해석기와 대역이 같은 행을 따로 읽는 것이 이 작업의 목적이다.
  - 응답의 각 필드가 어느 HC 행에서 왔는지 응답 옆(소스의 주석이나 README의 표)에서 알 수 있다.
- **값은 가짜다**(FX-1·FX-2).
  - 명령 이름, KB id, 질의 예시는 인계 문서의 예시에 있는 것만 쓴다(예: `ExpectCanRx`, `SendCanMsgOnce`, `Wait`, `WaitTime`, `SetContextValue`, `ExpectContextValue`, `cmd:ExpectCanRx`).
  - 그 밖의 값(lifecycle 문자열, effect, 본문, 출처, schema, tool, 기능 이름)은 누가 봐도 지어낸 자리표시 값이다.
  - 실제 장비 값, 사용자 경로, 다른 프로젝트의 이름을 넣지 않는다.
- **시나리오는 실행 파일의 이름으로만 고른다**(T022 매니저 결정 5).
  - 환경 변수, 설정 파일, 작업 폴더나 실행 파일 옆의 파일, 시계를 읽지 않는다(AGENTS.md 3절, ST-4). 대역은 시험만이 아니라 앱에서도 띄운다.
  - 인자는 해석기가 정하므로 시나리오를 고르는 데 쓰지 않는다.
- **대역은 조용히 정상인 척하지 않는다.** 모르는 시나리오 이름이나 모르는 인자에는 원문이 붙은 오류를 낸다. 오류는 stderr와 0이 아닌 종료 코드로 낸다. 이것은 대역 자신의 계약이며, 오류 응답의 모양이 hilbench의 것이라고 주장하지 않는다.
- **하는 일은 하나뿐이다.**
  - 정해진 바이트를 stdout에 쓰고 정해진 코드로 끝난다.
  - 파일을 쓰지 않는다. 네트워크를 쓰지 않는다. 다른 프로세스를 띄우지 않는다. stdin을 기다리지 않는다. sleep하지 않는다.
  - 창을 만들지 않는다. 콘솔 앱이고, 해석기는 창 없이 띄운다.
- 외부 입력(어떤 인자, 어떤 파일 이름)으로 panic하지 않는다(ER-5). 시험 밖에서 `unwrap`, `expect`를 쓰지 않는다.
- 이 PC에서 hilbench를 찾거나 실행하지 않는다.
- cargo, rustc, `ops\env.ps1`은 자기 worktree 안에서만 실행한다. cargo는 한 번에 하나다.
- 패키지 안의 모양(모듈, 응답 표의 표현)은 네가 정한다. 아래 수용 기준은 관찰되는 결과만 말한다.

### 매니저 결정

수용 기준의 [결정 1]은 아래 1번을 가리킨다.

1. **대역 표시의 모양.** capabilities 응답의 최상위 키 `hbstudio_surrogate`다. 값은 객체이고 그 안에 `scenario`(문자열, 시나리오 이름)가 있다.
   - 예: `{"schema": …, "features": {…}, "hbstudio_surrogate": {"scenario": "empty-output"}}`
   - 해석 쪽(T022, 리뷰 중)이 접점 7 설명 문서에 정한 모양이고 이 작업은 그것을 따른다. 해석기는 그 객체가 있으면 대역으로 드러내고, `scenario`가 문자열이 아니면 형태 오류로 본다.
   - `features` 안에 넣지 않는다. 그곳은 hilbench의 기능 이름 공간이다(HC-197). 최상위의 다른 키는 오류가 아니다(HC-196 ⑤).
   - 패키지 이름(`hbs_hilbench_double`)과 낱말이 다르지만 그대로 둔다.
2. **시나리오 이름 규칙.** 빌드된 이름 `hbs_hilbench_double`은 정상 시나리오다. 그 밖은 `hbs_hilbench_double-<시나리오>`이고 `<시나리오>`는 ASCII 소문자, 숫자, `-`다.
   - 비교는 ASCII 대소문자를 무시한다(Windows 파일 이름은 대소문자를 가리지 않는다).
   - 그 밖의 이름은 모르는 이름이라 오류다.
   - 대역 표시의 `scenario`에는 `normal` 또는 `<시나리오>`를 낸다.
3. **dev 의존.** `serde_json`(=1.0.154. 이미 lock에 있다)을 dev 의존으로 허용한다. 시험이 응답의 형태를 확인할 때만 쓴다.
4. **담당.** dev-b다. 해석 쪽(T022)은 dev-a가 했다.

## 수용 기준

gate가 도는 시험과 보고서로 확인할 수 있어야 한다. 기대값 옆에 근거(HC ID, 문서 절과 줄)를 적는다.

패키지

1. `hbs_hilbench_double`은 실행 파일만 있는 워크스페이스 패키지다(라이브러리, example, build script 없음).
   - 일반·build 의존이 없고, 워크스페이스 패키지에 어떤 종류로도 의존하지 않는다.
   - gate의 "개발 전용" 검사(T025)가 통과한다.
   - 보고서에 `cargo tree --locked -p hbs_hilbench_double -e normal`의 출력을 붙인다.

인자와 응답

2. 정상 시나리오에서 조회 다섯에 답한다(HC-004).
   - 인자는 문서 04 §1 L10~L14의 모양이다.
   - `kb search`의 질의·kind·top-k와 `kb get`의 id는 어떤 값이든 받는다. 한글, 공백, 빈 문자열을 포함한다.
   - 인자 순서는 해석기가 보내는 모양(T022 수용 기준 1, 문서의 순서)과 같아야 한다. 그 밖의 순서는 모르는 인자다.
3. 정상 시나리오의 응답은 행의 형태를 지킨다.
   - **capabilities**: envelope가 아닌 객체이고 `schema`와 `features`(객체)가 있다(HC-197). 대역 표시가 있다 [결정 1].
   - **catalog**: envelope가 아닌 객체이고 `schema`, `tool`, `commands`(배열)가 있다(HC-198). 명령 원소는 HC-199의 키다.
     - `name`은 필수다.
     - 선택 키(`aliases`, `allowed_keys`, `lifecycle`과 그 세 키, `effect`)는 원소마다 일부를 빼서 "있음, 빔, 없음"을 모두 보인다.
     - 원소에 이름이 뜻을 암시하는 명령(`Wait`, `WaitTime`, `ExpectCanRx`)을 넣는다. 분류·역할·증거 종류의 키는 없다(T022 결정 4).
   - **KB 셋**: `schema_version` 정수 `1`, `ok:true`, `data`인 envelope다(HC-200).
     - `kb status`의 `data`는 행이 정하지 않은 내용이다(HC-201).
     - `kb search`의 `data.results`는 원소 둘 이상이고, 각 원소에 `id`와 `snippet`이 있다(HC-202).
     - `kb get`의 `data`는 `body`를 가지고, 출처 목록 `sources`를 가진다(HC-203). 정상 시나리오에서는 `next_part`·`next_offset`이 없다(전부).
   - stdout은 UTF-8 JSON 문서 하나다(HC-156). 종료 코드는 0이다(HC-204).
   - 시험이 이 항목들을 응답 바이트를 JSON으로 읽어 확인한다(결정 3). 그래서 fixture를 고쳐 필수 키를 빼면 시험이 실패한다(TS-1).
4. 모든 조회에 대해 stdout 말고 stderr에는 아무것도 쓰지 않는다(정상 시나리오). 대역은 `HILBENCH_BUSY_POLICY`를 읽지 않는다(환경 변수를 읽지 않는다).

시나리오

5. 시나리오는 실행 파일의 파일 이름(확장자를 뺀 부분)으로 고른다.
   - 빌드된 그대로의 이름 `hbs_hilbench_double`은 정상 시나리오다. 그래서 앱의 설정 1에 빌드 결과의 경로를 넣으면 정상 대역이다.
   - 그 밖의 시나리오는 이름에 시나리오를 밝힌 사본이다. 이름 규칙은 결정 2를 따른다.
   - 모르는 이름은 오류다(7번).
   - 시험은 빌드된 실행 파일을 한글과 공백이 든 폴더에 시나리오 이름으로 복사해 띄운다.
6. 시나리오는 적어도 다음을 둔다. 각 시나리오가 어느 조회에 무엇을 하는지, 근거 행이 무엇인지 README의 표에 적는다. 다른 조회는 정상과 같다.

   | 시나리오 | 대상 조회 | 내는 것 | 근거 |
   |---|---|---|---|
   | 빈 출력 | 다섯 모두 | 빈 stdout, 종료 코드 0 | 문서 04 §2 L33, HC-080 |
   | UTF-8 아님 | catalog | UTF-8이 아닌 바이트 | HC-156 |
   | JSON 둘 | capabilities | JSON 문서 둘 | HC-156 |
   | 모르는 schema 버전 | KB 셋 | `schema_version` 2, 그리고 `"1"` | HC-200 |
   | `ok:false` | KB 셋 | `error`의 `code`(모르는 값 하나 포함)와 `message`, 종료 코드 0과 0이 아닌 것 둘 다 | HC-200, HC-204 |
   | 필수 키 없음 | catalog | 원소 하나의 `name` 누락(배열 가운데) | HC-199 |
   | `null` | catalog, kb get | 선택 키의 값 `null` | HC-196 ④ |
   | 다른 키 | 다섯 모두 | 행이 정하지 않은 키가 더해진 응답(오류가 아니어야 하는 경우) | HC-196 ⑤ |
   | 이어 읽기 | kb get | `next_offset`(와 따로 `next_part`)이 있는 본문 | HC-203 |
   | 어긋난 종료 코드 | catalog | 정상 응답과 0이 아닌 종료 코드 | HC-204 |
   | capabilities 형태 | capabilities | envelope로 싼 응답, `features`가 배열인 응답 | HC-197 |
   | 빈 목록 | catalog, kb search | 빈 `commands`, 빈 `results`(값으로 정상) | HC-196 ③ |

   - 한 시나리오 안에서 여러 변형이 필요하면(예: `schema_version` 2와 `"1"`) 시나리오를 나눈다. 시나리오 하나는 실행마다 같은 바이트를 낸다.
7. 대역 자신의 오류. 다음에는 원문(받은 인자나 이름)이 붙은 오류를 stderr에 쓰고 0이 아닌 코드로 끝난다. stdout에는 아무것도 쓰지 않는다.
   - 모르는 시나리오 이름
   - 모르는 인자: 범위 밖의 하위 명령(`mcp`, `bench`, `config`, `inspect`), `--mock`, 빠진 `--json`, 순서가 다른 인자
   - 정상 응답처럼 보이는 출력을 내지 않는다. 시험이 각 경우를 확인한다.
8. 같은 이름과 같은 인자면 같은 바이트와 같은 종료 코드다. 시나리오와 무관하게 대역은 stdin을 읽지 않고 곧 끝난다.

대역 표시

9. capabilities가 대역 표시와 시나리오 이름을 낸다 [결정 1].
   - 모든 시나리오에서 낸다. 단, capabilities 자체를 깨는 시나리오(빈 출력, JSON 둘 등)는 예외다.
   - README에 그 모양을 적는다. 그 표시가 hilbench의 사실이 아니라는 것도 적는다(가정 대장 0절).

추적과 문서

10. 응답의 각 필드가 어느 HC 행에서 왔는지 알 수 있다(FX-3). 보고서에 그 방식을 적는다.
    - 가정 행 하나가 바뀔 때 고칠 곳이 응답 표 한 곳이다. 예로 HC-199의 `allowed_keys`가 다른 이름이 되면 고칠 줄을 보고서에 적는다.
11. `crates/hbs_hilbench_double/README.md`에 다음을 적는다.
    - 이 대역은 가정 계약의 실행 가능한 명세이며 실제 hilbench가 아니다. 대역 통과는 연동 완료가 아니다(TS-10).
    - 시나리오 표와 이름 규칙
    - 대역 표시의 모양
    - 앱에서 쓰는 법: 설정 1에 경로를 넣는다. 스위치는 없다(ST-5).
    - 답하지 않는 것(7번의 목록)
12. 제품 패키지와 앱 실행 파일이 이 패키지에 의존하지 않는다. gate가 확인한다(T025 규칙 3).

## 추측 금지

- 가정 대장에 없는 키, 인자, 값을 hilbench의 것처럼 만들지 않는다. 대역에 필요한 것이 행에 없으면 구현하지 말고 보고서에 행을 제안한다(가정 대장 0절 마지막 줄).
- 대역의 오류 출력(7번)을 hilbench의 오류 형식이라고 적지 않는다. 조회 명령의 0이 아닌 종료 코드의 뜻은 가정하지 않는다(HC-204, 14.4절).
- 기능 이름, `schema`·`tool`의 값, lifecycle 문자열에 뜻이 있는 것처럼 쓰지 않는다. 자리표시 값임을 README에 적는다.
- 문서의 예시값(`'CAN 수신 확인'`, `--top-k 5`, `cmd:ExpectCanRx`)을 대역이 받는 유일한 값으로 두지 않는다.

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T023-hilbench-double\report-r1.md (형식: docs\process\workflow.md 5.2)
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T023-hilbench-double\brief.md`
- 보고서에 다음을 적는다.
  - 시나리오 목록
  - 대역 표시의 모양
  - 응답 표의 위치
  - 가정 행을 바꿀 때 고칠 줄의 예
  - `cargo tree` 출력
- 보고서의 "'연동 미검증'으로 둔 가정"에, 응답이 기댄 HC 행을 시나리오별로 적는다.
- 창의 마지막 줄: `REPORT T023 r1 <커밋> gate=PASS|FAIL`
