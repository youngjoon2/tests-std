# hilbench 연결 1차: 조사와 제안

reviewer-hbstudio-1, 2026-11-18. main c99e3d5의 코드와 문서로 대조했다. 검사 패널은 T104 브랜치 6331018을 봤다.

## 0. 요약

- **지금 막힌 곳**
  - 앱에서 hilbench 검사·실행·디버그를 하려면 MCP 세션이 있어야 한다. 세션은 `RunModel::connect`로만 생긴다. `connect`는 실행 기록 저장소가 준비되어 있어야 한다(`storage_ready`).
  - 저장소는 호출자가 주는 상태 폴더에 있다. 그 자리가 정해지지 않았다.
  - 앱에서 실행 서비스를 열고 `connect`를 부르는 곳도 없다.
- **권고**
  1. 상태 폴더는 `<LocalAppData>\hbstudio\run-state\`(이름은 제안)다. 설정 칸이 아니다. 매니저가 정할 수 있다고 본다(1.4절). 사용자에게는 한 줄로 알린다.
  2. 연결은 명시적 동작이다. 상태 표시줄의 hilbench 항목에 "연결"을 둔다. 자동 연결과 자동 재연결은 없다(지금 계약 그대로, 2.2절).
  3. 대역 표시는 연결된 실행 파일과 같은 실행 파일의 capabilities에 묶는다(P-3, 2.3절 5).
  4. 작업은 모델 C1(dev-a) → 화면·조립 C2(dev-b) 차례다. 그 뒤에 M4의 hilbench 검사 점검, M6 실행 패널, M7 디버그 화면이 열린다(3절).
- **정할 것**: D1 상태 폴더, D2 연결 시점, D3 대역 표시를 묶는 규칙(3.1절)

## 1. 상태 폴더(HC-168, `storage_ready`)

### 1.1 지금 코드가 그 폴더에 쓰는 것

근거: `crates\hbs_project\src\run\store.rs`, 접점 2 문서 9.3·9.4절

- **파일 둘.** 작업 폴더마다 한 쌍이다.
  - `run-<16자리 hex>.json`: 작업 폴더의 정규 경로(UTF-16LE)에 대한 FNV-1a 값으로 이름을 짓는다.
  - 같은 stem의 `.lock`: 공유를 허용하지 않는 Windows 핸들로 쥔다. 작업 폴더 하나에 모델 하나의 임차다.
- **JSON의 내용**(Studio JSON 판 1, hilbench 형식의 복제가 아니다)
  - 정규 `workspace`, 다음 로컬 ID, 보관할 실행 목록
  - 실행마다 단계(intent/unknown/job)와 확인된 경우의 `JobId`
  - 시작 때 TC 파일의 **정확한 UTF-8 바이트**와 경로, 시작 revision 표시
  - 시작 입력(스크립트 경로, 고른 bench·image·report)
  - 요청 증거(start·마지막 조회·취소·요약의 실제 인자, JSON-RPC 응답 원문, 오류)와 한 번만 보내는 표시(`cancel_sent`, `summary_sent`)
- **쓰는 때**
  - 시작을 보내기 **전에** intent를 쓴다. 쓰기에 실패하면 시작을 보내지 않는다.
  - 응답, terminal 조회, 취소·요약 시도 표시 때 쓴다.
  - 요약 성공이나 사용자의 `forget`이 그 기록을 지운다. 기록이 다 없어지면 JSON을 지우고 `.lock`은 남긴다.
  - 검사, 지식 조회, `connect` 자체는 아무것도 쓰지 않는다. `connect`는 저장소가 준비됐는지만 본다.
- **규칙**
  - 호출자가 절대 경로를 준다. 기본값·환경 변수·fallback이 없다(ST-6, FB-4).
  - 없으면 그 자리만 만든다. 못 만들면 사용 불가다.
  - 작업 폴더 자신과 그 아래는 거절한다. junction도 정규화해 거절한다.
  - 깨진 파일은 `StoreError{path, reason, raw}`로 보이고 덮어쓰지 않는다.
- **폴더가 없을 때**(`open_run(None)`)
  - 모델은 열리지만 `storage_error`가 "run-state directory was not supplied"다.
  - 그래서 `connect`가 거절된다. 검사·실행·디버그가 모두 막힌다.

### 1.2 작업 폴더(`mcp serve --workspace`)와의 관계

- **작업 폴더는 프로젝트 root다.** `RunModel`의 workspace가 `Project` root이고, 클라이언트가 `hilbench mcp serve --workspace <root>`를 argv로 띄운다(문서 04 §1, busy fail 정책 문서 04 §6).
  - 폴더를 열면 그 폴더다. 파일 하나만 열면 그 파일의 부모 폴더다(접점 2 문서 11절).
- **Studio의 상태 폴더는 hilbench의 state-dir이 아니다.**
  - Studio의 것은 Studio가 무엇을 보냈는지의 기록이다. 쓰임은 셋이다.
    - 같은 작업 폴더의 중복 시작을 막는다(I7).
    - 증거를 보관한다.
    - 앱을 다시 켠 뒤 보관한 `JobId`를 다시 조회한다.
  - hilbench의 state-dir(문서 04 §5 "동일 workspace/state-dir로 조회한다")은 hilbench 내부의 것이다. 위치와 지정 방법을 모른다(HC-168, Q-11·Q-12).
  - Studio는 state-dir 인자를 보내지 않고 추정하지 않는다(접점 2 문서 9.5절).
- **폴더 하나로 모든 프로젝트를 담는다.** 파일 이름이 작업 폴더의 해시라서다.
  - 임차 때문에 같은 작업 폴더를 두 창이나 두 인스턴스가 열면, 뒤의 것은 "acquire workspace lease" 저장소 오류로 연결할 수 없다. 원인이 보이는 사용 불가이고 바른 동작이다.
  - 다른 작업 폴더끼리는 막지 않는다.

### 1.3 선택지와 영향

| 선택지 | 내용 | 영향 |
|---|---|---|
| **A(권고)** | `<LocalAppData>\hbstudio\run-state\`. Local AppData는 known folder API로 얻는다(`SettingsLocations.local_app_data`, 시작 때 이미 얻음) | 대화(`hbstudio\conversations`, `conversation/backend.rs`)와 `CODEX_HOME`(`hbstudio\codex-home`, `hbs_agent` launch_line)과 같은 꼴이다. 사용자가 할 일이 없다. Roaming이 아니어서 이 PC의 hilbench worker와 짝이 맞는다. 시험은 지금처럼 `target\` 아래 가짜 위치를 주입한다 |
| B | 프로젝트 폴더 안 | 지금 저장소가 거절한다(9.3절). 받으려면 계약을 바꿔야 한다. TC 폴더가 더러워진다: 탐색 패널, hilbench 작업 폴더, git, 공유에 섞인다. TC 사본이 프로젝트 안에 하나 더 생긴다 |
| C | 새 설정 칸(10번) | ADR과 사용자 승인이 필요하다(설정은 아홉뿐). 비었을 때 기본값이 없으면 사용자가 폴더를 고르기 전에는 연결할 수 없다. 기본값을 두면 결국 A다. 앱 내부 자료를 사용자가 관리하게 된다 |
| D | A 아래 작업 폴더별 하위 폴더 | 파일이 이미 작업 폴더별이라 얻는 것이 없다. 경로만 길어진다 |

A와 C에 공통인 영향
- **개인 정보**: 이 파일에 시작 때의 TC 바이트와 hilbench 응답 원문이 들어간다. A에서는 사용자의 Local AppData에 남는다(대화 기록과 같은 자리). 사용자 점검표와 고지문에 적을 일이다.
- **지우기**: 사용자가 앱을 끈 뒤 이 폴더를 지우면 Studio는 진행 중이던 job을 잊는다. 차단이 풀리고 결과를 다시 조회할 수 없다. 앱이 켜져 있으면 `.lock`이 열려 있어 그 파일은 지워지지 않는다.

### 1.4 권고와 결정권

- **권고는 A다.** 폴더 이름은 `run-state`를 제안한다.
  - 실행 기록 모델을 여는 쪽이 `SettingsLocations.local_app_data`에서 그 경로를 만들어 `open_run`에 준다.
  - Local AppData를 얻지 못하면 그 원인으로 사용 불가다(대화의 `reserve`와 같은 꼴).
- **매니저가 정할 수 있다고 본다.**
  - ST-6의 파일 자리는 사용자가 정했다(2026-11-17): "UI 상태 파일과 AI 작업공간은 Local AppData 아래 `hbstudio\`". 실행 기록은 같은 성격의 앱 내부 상태다.
  - 결정 기록 45가 같은 규칙으로 `CODEX_HOME`을 Local AppData의 `hbstudio\` 아래로 정했다("설정이 아니다"). 사용자가 그것을 담은 ADR 0015를 승인했다.
  - 결정 기록 46 "경로 같은건 설정창에서 입력받으면돼"는 ADR 0015 결정 4로 옮겨졌다. 거기서 설정 칸으로 받는 것은 "사용자의 PC마다 다른 경로", 곧 찾아서 띄워야 할 다른 프로그램의 자리다. 상태 폴더는 Studio가 만들고 쓰는 자기 자료라 여기에 들지 않는다.
- **사용자에게는 한 줄로 알리기를 권한다.** 사용자가 파일 자리를 직접 정한 적이 있고, 이 파일에는 TC 사본이 든다.
- **문서**: 매니저가 `quality-rules.md` ST-6 "파일" 행의 Local AppData 목록에 실행 기록을 더한다. 접점 2 문서 9.3절은 "호출자가 준다" 그대로다.
- 사용자가 직접 고르기를 원하면 C이고, 그때는 ADR이 필요하다.

## 2. 연결 흐름

### 2.1 지금 모델 표면과 빈 곳

| 표면 | 있는 것 | 근거 |
|---|---|---|
| `Project::open_run(state_directory, cx)` | 프로젝트당 실행 서비스 하나. 이미 열렸으면 같은 엔터티. 열기만으로 연결·실행하지 않는다 | 접점 2 문서 10.6절 |
| `RunService` | `execute(op)`로 `RunModel` 조작을 차례로 처리한다. `connection()`, `snapshot()`, `inspections(cx)`, 결과 조회. EventDriver를 계속 구동한다 | `run_service.rs` |
| `RunModel::connect(executable)` | 명시적 사용자 연결. 이전 세션을 회수하고 같은 작업 폴더로 한 세션을 준비한다. job 조회·시작은 보내지 않는다 | 9.1절 |
| `reconnect(exe, id, now)`, `close()`, `stop_observing()` | 사용자 동작 한 번에 다시 연결하고 보관한 JobId를 한 번 조회한다. 닫기는 stdin을 닫고 기다린다. 강제 종료는 없다 | 9.1·9.5절 |
| `ConnectionState` | `Dormant` / `Connected` / `Disconnected(Transport(EndReason) \| StreamEnded{last_fault} \| DriverDropped)`, 최근 사건 16개 | `run/events.rs` |
| `storage_error()` | 저장소의 경로·이유·원문 | 9.3절 |
| 검사 | `connected`가 아니면 `InspectionUnavailable::Connection(snapshot)`. 지식의 실행 파일과 세션의 실행 파일이 다르면 `ExecutableMismatch` | `run/inspection.rs`, `inspection.rs` |
| 디버그 | `RunModel::set_debug_knowledge(Option<Arc<LoadedKnowledge>>)` | `run/debug.rs` |
| 지식 공급 | 설정 1의 `PathState`(`FilePresent{path, default_location}` 등). `LoadedKnowledge.source.executable`, CLI capabilities의 `surrogate` | `knowledge.rs` |
| 프로세스 | hilbench 세션은 `Cooperative`다. 앱이 끝나도 kill-on-close Job이 없고 stdin만 닫힌다 | `hbs_hilbench` wire, 접점 10 문서 "두 종료 정책" |

빈 곳
- 앱에서 `open_run`을 부르는 곳이 없다(조립 3차도 열지 않기로 했다).
- `connect`를 부르는 화면이 없다.
- 지식을 검사 서비스(`set_knowledge`)와 디버그(`set_debug_knowledge`)에 잇는 곳이 없다.
- 연결 상태를 보이는 화면이 없다. `ux.md` 1절은 상태 표시줄 오른쪽에 "대역 표시, hilbench 연결 상태"를 둔다.
- MCP 세션에는 대역 표시가 없다.
  - 대역의 `serverInfo`는 자리표시(`placeholder-hbstudio-surrogate`)이고 대역 계약이 아니다.
  - 대역 README "대역 표시"는 같은 실행 파일의 capabilities와 묶는 것을 모델 계층의 일로 적었다(접점 7 §6).

### 2.2 언제 연결하나(D2)

| 선택지 | 장점 | 문제 |
|---|---|---|
| **(a) 명시적 "연결"(권고)** | 지금 계약 그대로다: `connect`는 "명시적 사용자 연결 동작"(T053), "자동 재연결 없음"(9.5절). 편집만 하는 사용자에게 프로세스가 뜨지 않는다. PF-5 | 검사·실행 전에 한 번 더 누른다 |
| (b) 프로젝트를 열 때 자동 | 누를 일이 없다. 지식 공급의 CLI 조회도 자동이다 | 프로젝트마다 오래 사는 서버가 뜬다. HC-168의 미정(한 작업 폴더에 서버 여러 개, 서버가 끝난 뒤의 worker)을 사용자 모르게 건드린다. T053 결정을 바꾼다 |
| (c) 세션이 필요한 동작을 누를 때(검사·실행·디버그) 연결부터 | 누르는 것이 곧 명시적 의도다 | 두 동작(연결과 검사)이 한 번에 묶인다. 연결 실패와 검사 실패의 표시를 나눠야 한다 |

- **권고는 1차 (a)다.** 사용자가 단계를 줄이길 원하면 2차에 (c)를 더한다.
- 매니저가 정할 수 있다(지금 계약 그대로). (b)를 원하면 T053 결정을 바꾸므로 사용자에게 묻는 편이 낫다.

### 2.3 제안하는 흐름

1. **프로젝트가 생기면 실행 서비스를 연다.** 상태 폴더는 D1의 자리다.
   - 백그라운드 IO만 하고 프로세스는 띄우지 않는다.
   - 앞 세션에서 남은 기록(Stopped, 결과 불명의 차단)과 저장소 오류가 바로 보인다.
   - 프로젝트가 바뀌면 이전 서비스를 놓는다(협조적 닫기, 기록 유지).
2. **상태 표시줄의 hilbench 연결 항목**(지식 항목과 따로. 정직성 규칙 4: CLI 지식 조회와 MCP 세션은 다른 상태다)
   - 상태: 연결 안 됨 / 연결 중 / 연결됨 / 끊김(이유) / 사용 불가(이유)
   - 동작: 연결, 다시 연결, 연결 끊기
   - 자세히: 실행 파일 경로, 작업 폴더, 상태 폴더, 도구 목록의 검사·실행 도구 사용 가능 여부, 연동 미검증(HC-168, HC-215~224)
3. **연결 전 조건.** 하나라도 아니면 그 이유로 사용 불가다.
   - 프로젝트가 있다.
   - 설정 1의 상태가 `FilePresent`다. 아니면 설정 오류의 이유 그대로다.
   - 저장소가 준비됐다. 아니면 경로와 이유다(예: 다른 창이 같은 폴더를 쥐고 있음).
4. **연결**은 `connect(Some(설정 1의 경로))` 한 번이다. 실패는 원문 그대로 보인다(초기화 거절, 도구 없음 등). 다시 보내지 않는다.
5. **대역 표시(P-3, D3)**
   - 연결된 실행 파일과 **같은 실행 파일**의 capabilities로 정한다.
     - 대역이면 "대역 <시나리오>"다.
     - 같은 실행 파일의 capabilities가 대역을 선언하지 않았으면 대역 표시를 하지 않는다. 그래도 실제 hilbench로 확인됐다는 뜻은 아니다.
     - 묶을 결과가 없거나 실행 파일이 다르면 "대역 여부 확인 안 됨"이다. "실제 hilbench"라고 쓰지 않는다.
   - 방법은 개발자가 정한다. 예: 지식 공급의 `LoadedKnowledge.source.executable`이 같을 때 그 `surrogate`를 쓰고, 다르면 연결 전에 지식을 다시 불러오게 한다. 또는 연결 때 같은 실행 파일의 capabilities를 한 번 조회한다.
   - 요구사항: "대역은 쓰이는 동안 화면에 항상 표시된다"(`requirements.md` P-3).
6. **지식 잇기**: 지식 공급이 게시할 때마다(None 포함) 검사 서비스의 `set_knowledge`와 디버그의 `set_debug_knowledge`에 넘긴다(접점 2 문서 19.1절 3).
7. **연결 중에 설정 1이 바뀌면** 세션을 그대로 둔다. "다시 연결하면 적용"이라고 보인다(ST-6 "다음 연결부터 적용되는 것은 그 사실을 화면에 적는다"). 자동으로 다시 연결하지 않는다.
8. **끊김**
   - `Disconnected`의 이유를 원문과 함께 보인다.
   - job을 취소나 실패로 바꾸지 않는다(HC-097).
   - 다시 연결은 사용자 동작이다. 관찰하던 job이 있으면 실행 패널이 `reconnect(exe, id, now)`로 보관한 JobId를 한 번 조회한다(M6).
9. **앱 종료와 프로젝트 교체**: 협조적 닫기다(stdin 닫기, 강제 종료 없음). worker가 계속될 수 있고 기록이 남는다. 다음에 열면 Stopped다.

### 2.4 hilbench에 남는 물음

- HC-168: state-dir의 위치와 지정 방법, 한 작업 폴더에 서버 여럿, 서버가 끝난 뒤 worker가 남는지
- HC-215~224: 실행 도구의 인자와 응답
- 다시 연결한 뒤 보관한 JobId를 찾지 못하면 `NotFound`이고 결과 불명으로 남는다. 우리 쪽에서 풀 수 없다. 조율 폴더 `notes\hilbench-ask-first.md`의 질문 목록에 넣을지는 매니저가 정한다.

## 3. 작업 나눔

### 3.1 먼저 정할 것

| # | 결정 | 권고 | 결정권 |
|---|---|---|---|
| D1 | 상태 폴더 | A: `<LocalAppData>\hbstudio\run-state\`, 설정 아님 | 매니저. 사용자에게 한 줄로 알림 |
| D2 | 연결 시점 | (a) 명시적 연결, 자동 재연결 없음 | 매니저. (b)면 사용자 |
| D3 | 대역 표시 | 같은 실행 파일의 capabilities에 묶고, 못 묶으면 "대역 여부 확인 안 됨" | 매니저(P-3과 접점 7 §6의 적용) |

### 3.2 C1: 연결 모델(dev-a, `hbs_project`)

- **목표**: 앱이 프로젝트마다 실행 서비스를 상태 폴더와 함께 열고, 명시적 연결·끊기·다시 연결을 하나의 모델 표면으로 화면에 준다.
- **할 일**(설계는 개발자)
  - 상태 폴더의 경로를 `SettingsLocations.local_app_data`에서 만든다(D1). 시험은 주입한다.
  - 프로젝트가 바뀔 때 실행 서비스를 연다.
  - 연결 전 조건, 연결·끊기 동작
  - 대역 표시를 묶는다(D3).
  - 검사·디버그에 지식을 잇는다.
  - 설정이 바뀐 사실과 끊김의 이유를 게시한다.
  - 화면이 읽을 하나의 연결 스냅샷을 낸다.
- **접점**: 접점 2 문서에 새 절. 화면 작업이 쓸 가짜 자료(연결 상태 각각)
- **시험**: `RunService::from_model`이나 기존 시험 상대를 쓴다. 실제 hilbench·대역 프로세스 없이 한다. 상태 폴더는 `target\` 아래다(TS-12).
- **범위 밖**: 화면, 실행 시작·취소·결과 화면(M6), 디버그 화면(M7), 새 설정
- **경로**
  - `hbs_project`(T105의 catalog 읽기가 병합된 뒤)
  - 접점 2 문서
  - 실행 파일은 건드리지 않는다. 지식 공급처럼 조립이 만든다.

### 3.3 C2: 연결 화면과 조립(dev-b)

- **목표**: 상태 표시줄의 hilbench 연결 항목을 보이고 그 항목에서 연결한다. 검사 패널의 hilbench 목록이 실제로 쓰인다.
- **할 일**
  - 연결 항목 뷰: 상태, 동작, 자세히, 대역 표시. 지식 상태 항목과 따로 둔다.
  - 조립: C1의 연결 모델을 만들고 항목을 등록한다(조립 3차 뒤).
  - 검사 패널의 연결 사유 문구
    - 지금 `사용 불가(연결): {state:?}`는 Debug 꼴이다. 사람이 읽는 문구로 바꾼다.
    - 연결 항목으로 가는 안내를 둔다. 뷰끼리 참조하지 않으므로 모델의 동작을 부른다.
- **사용자 점검표**(대역)
  - 대역 `hbs_hilbench_double.exe`를 설정 1에 넣고 연결한다. 대역 표시와 연동 미검증을 본다.
  - 검사 패널에서 hilbench 검사를 보낸다(T104가 넘긴 점검).
  - `-mcp-init-error`, `-mcp-no-tools`, `-mcp-exit` 사본으로 사용 불가와 끊김의 이유를 본다.
  - 같은 폴더를 두 창으로 열 수 없으므로, 임차 오류는 창 없는 시험으로 확인한다.
- **경로**
  - 새 뷰 패키지(이름은 지시서에서)
  - `hbs_view_problems`(문구만)
  - `hbstudio`
  - 매니페스트·lock

### 3.4 차례와 겹침

1. D1~D3를 정한다.
2. C1은 T104가 병합되어 dev-a가 비면 시작한다. 조립 3차(dev-b, `hbstudio`)와 경로가 겹치지 않아 함께 갈 수 있다. T105의 `hbs_project` 변경이 먼저 병합되어 있어야 한다.
3. C2는 C1과 조립 3차가 병합된 뒤에 시작한다(둘 다 `hbstudio`와 연결 표면에 기댄다).
4. 그 뒤
   - **M4**: 검사 패널의 hilbench 목록과 대역 점검
   - **M6**: 실행 패널. 시작·관찰·취소·끊김과 다시 연결·결과. 모델은 T053·T061·결과 모델에 있다.
   - **M7**: 디버그 화면. `set_debug_knowledge`와 디버그 모델
   - 셋 다 C1의 연결 스냅샷과 동작을 쓴다.

### 3.5 C1·C2 지시서에 넣을 점검(`reviewer.md` 2절)

- **C1**
  - `SettingsLocations`를 받는 길이 조립에서 모델까지 있는지
  - `RunService` 시험 상대가 공개 표면으로 쓸 수 있는지(`from_model`)
  - `hbs_project` dev 의존(시험이 `futures` 실행기를 쓰면)
- **C2**
  - T103·조립 3차의 `assembly_tests`가 기대하는 상태 표시줄 항목 순서
  - `knowledge-details-label` 등 그리기 이름
  - 새 뷰 패키지의 견본 dev 의존(`gpui_platform`)
