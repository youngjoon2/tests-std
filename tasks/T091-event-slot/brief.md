# T091 hilbench 글자를 `hbs_hilbench` 한 곳으로: P1 이벤트의 슬롯과 모델의 남은 글자 (`hbs_hilbench`, `hbs_project`)
- task: T091-event-slot | assignee: dev-a | worktree: D:\hbstudio-wt\dev-a
- branch: task/T091-event-slot | base: main@41654bc2e5f95348cd4cc3597f5aff9506f19778 | Instruction-Rev: 13
- 리뷰: reviewer-hbstudio-2 | 리뷰 깊이: 가벼운

기준 main에는 T090(M7 D6, live 디버그의 모델 연결)과 T089(형태 probe, 같은 `hbs_hilbench`)가 있어야 한다. 결정 기록 44(T090 리뷰 관찰 1)의 고침이다. 리뷰 깊이를 가벼운으로 둔 까닭은 동작을 바꾸지 않는 이동이고 고칠 자리가 좁기 때문이다.

## 문제

1. **모델 계층이 hilbench의 JSON 키를 글자로 찾는다.**
   - `crates\hbs_project\src\run\debug_bridge.rs`의 `event`가 `value.fields.get("tc")`와 `.get("sequence")`로 P1 이벤트의 슬롯을 읽는다.
   - T090 지시서의 결정 3-1이 그렇게 시켰다. 지시서의 잘못이다.
   - `AGENTS.md` 4절 규칙 3: "제품 모듈에서 hilbench의 인자·도구 이름·JSON 필드·결과 파일 형식은 `hbs_hilbench`의 한 모듈에만 있다."
2. **같은 꼴의 글자가 더 있다**(main 4f88145, `hbs_hilbench\src\wire.rs`의 문자열 리터럴을 `hbs_project`의 시험 밖 코드에서 찾았다)
   - **`debug_bridge.rs`의 오류 이름표**
     - `TranslationError.field`가 `"slot.tc"`, `"slot.sequence"`, `"schema"`, `"pause_seq"`, `"paused_ms"`, `"max_pause_ms"`, `"last_event_seq"`, `"event.seq"`, `"event.t_ms"`다.
     - 모두 HC-234·HC-235의 wire 키 글자다. hilbench가 키 이름을 바꾸면 모델의 글자도 따라 바꿔야 한다.
   - **`knowledge\backend.rs`의 `KnowledgeQuery::label`**: `"capabilities"`, `"catalog"`가 CLI 하위 명령의 글자다(HC-004).
   - **겹치지만 고칠 대상이 아닌 것**
     - `run\codec.rs`의 시험 밖 코드: `"path"`, `"text"`, `"phase"`, `"state"`, `"evidence"`, `"run"` 등은 **Studio 자기 실행 상태 파일**(접점 2 문서 9.3절의 Studio JSON)의 키다. 낱말이 같을 뿐 hilbench 글자가 아니다.
     - `run\codec.rs`의 시험 모듈은 가짜 hilbench 응답을 만든다(`schema_version`, `ok`, `job_id`, `status` 등). 이 작업의 범위 밖이다(관찰로 남긴다).
3. **지금 표면**(main의 코드와 접점 7 문서 13절, 접점 2 문서 16.3절과 대조했다)
   - `DebugEvent { seq, t_ms, kind, fields, source_line, raw }`. fields는 이름 → `RawJson`이다. HC-235가 부가 값의 타입을 정하지 않아서다.
   - `DebugNumber`는 음 아닌 JSON 정수 토큰이다.
   - **T090의 동작**(접점 2 문서 16.3절)
     - 이벤트의 tc·sequence 두 값이 모두 유효한 Number 토큰일 때만 slot을 준다.
     - 문자열·음수·소수·미제공은 slot=None이고 fields·raw·source_line은 원문 그대로다.
     - 상태 관측의 번호가 Number로 옮겨지지 않으면 그 관측 전체를 넣지 않고 오류와 원래 토큰을 보인다.

정해진 것(다시 정하지 않는다)
- **hilbench 글자는 `hbs_hilbench`의 한 모듈에만 있다**(규칙 3). 다른 제품 모듈은 그 모듈이 준 타입과 함수로만 hilbench 값을 다룬다.
- **동작은 T090과 같다.** 슬롯의 판정, 번호 실패의 오류와 원래 토큰, 원문 보존이 그대로다. 0이나 기본값으로 바꾸지 않는다.

## 목표

1. `hbs_hilbench`가 P1 이벤트의 슬롯을 자기 타입으로 준다: TC#·Sequence 토큰, 또는 없음과 그 이유
2. `hbs_project`의 시험 밖 코드에 hilbench의 인자·도구 이름·JSON 키 글자가 없다.
3. 그것을 기계적으로 확인하는 방법이 보고서에 있고, 리뷰어가 같은 명령으로 다시 돌릴 수 있다.

## 매니저 결정

1. **이벤트의 슬롯**
   - `hbs_hilbench`가 `DebugEvent`에서 슬롯을 읽는 표면을 준다. 모양은 네가 정한다.
   - 결과는 다음 가운데 하나다.
     - 있음: TC#·Sequence의 `DebugNumber` 둘
     - 없음과 그 이유: 둘 다 없음, 하나만 있음(어느 것), 음 아닌 정수 토큰이 아님(어느 것, 원문)
   - 판정은 T090의 규칙과 같다: 두 값이 모두 있고 둘 다 음 아닌 JSON 정수 토큰일 때만 있음이다.
   - 키 글자는 그 해석 모듈(지금의 wire 모듈)의 것이다. 다른 자리에 적지 않는다.
   - 이 판정은 HC-235의 "있으면 P1 7절의 뜻"을 Studio가 읽은 꼴이다. 가정 행의 글자를 고치는 것은 매니저의 문서 커밋이다(범위 밖). 고칠 것이 있으면 보고서에 제안한다.
2. **모델의 변환**
   - `debug_bridge.rs`는 그 표면으로 슬롯을 받는다. `fields`에서 이름으로 값을 찾지 않는다.
   - 있음이면 지금처럼 `Number::from_token`으로 `ObservedSlot`을 만든다. 옮겨지지 않으면 지금처럼 slot=None이다.
   - 없음이면 slot=None이다. 이유를 스냅샷에 더 보일지는 네가 정해 적는다(T088의 `LiveEvent`에는 이유 칸이 없다).
   - `fields`는 지금처럼 이름과 원문을 그대로 `EventField`로 옮긴다. 이름을 해석하지 않는다.
3. **오류 이름표**
   - `TranslationError`가 어느 값이 옮겨지지 않았는지를 hilbench 키 글자 없이 나타낸다.
     - 예: 모델의 enum, 또는 `hbs_hilbench`가 주는 값의 이름
   - 원래 토큰은 지금처럼 담는다.
   - 화면에 보일 이름의 글은 네가 정해 문서에 적는다.
4. **지식 조회의 이름표**
   - `KnowledgeQuery::label`의 `"capabilities"`, `"catalog"`처럼 CLI 하위 명령과 같은 글자는 `hbs_hilbench`가 주는 이름으로 바꾼다. 예: 조회 종류마다 보일 이름을 주는 함수
   - 사용자에게 보이는 글은 지금과 같아도 된다. 글자가 `hbs_hilbench`에서 와야 한다.
5. **나머지 찾기**
   - 결정 6의 확인을 `hbs_project`의 시험 밖 코드 전체에 돌린다. 위 셋 밖에 hilbench 글자가 더 나오면 같은 방식으로 이 작업에서 고친다.
   - **Studio 자기 형식의 키**(실행 상태 파일, 설정 파일 등)는 고치지 않는다. 그 목록을 보고서에 적는다.
   - **시험 코드**의 가짜 hilbench 응답은 범위 밖이다. 남긴다. 옮길 자리(`hbs_hilbench`의 공용 fixture)는 보고서의 제안으로 적는다.
6. **기계적인 확인**(gate 밖. gate 변경은 범위 밖)
   - 보고서에 명령과 그 출력을 붙인다. 리뷰어가 같은 명령으로 다시 돌린다.
   - 확인할 것 둘:
     1. **겹치는 리터럴**: `crates\hbs_hilbench\src\wire.rs`의 문자열 리터럴 집합과 `crates\hbs_project\src`의 시험 밖 코드(시험 파일과 `#[cfg(test)]`·`mod tests` 안 제외)의 문자열 리터럴이 겹치는 것. 남은 겹침은 모두 Studio 자기 형식의 키여야 한다. 위치와 판정을 함께 적는다.
     2. **이름으로 찾기**: `hbs_project`의 시험 밖 코드에서 `hbs_hilbench`가 준 원문 맵·객체를 글자 이름으로 찾는 곳(예: `fields.get(`)이 없다.
   - 명령은 PowerShell에서 바로 돌릴 수 있는 꼴로 적는다. 새 파일로 저장소에 더하지 않는다(`tools\`는 보호 경로다).
7. **담당과 리뷰.** 담당은 dev-a(코어·연동)다. 리뷰는 reviewer-hbstudio-2이고 깊이는 가벼운이다. 초안을 쓴 reviewer-hbstudio-1은 리뷰하지 않는다.

## 필독

- `AGENTS.md`(Instruction-Rev 13): 4절 규칙 3, 8절(호환 분기·중복 금지), 9절
- `docs\architecture\overview.md` 5장 R3
- `docs\contracts\assumed-contract.md` HC-004·HC-234·HC-235
- `docs\interfaces\hbs_hilbench.md` 13절(T087)
- `docs\interfaces\hbs_project.md` 13절(지식 공급), 16절(T090의 live 디버그)
- 조율 폴더 `tasks\T090-debug-model\review-r1.md`(관찰 1)

## 제약

### 수정 가능 경로
- crates/hbs_hilbench/**
- crates/hbs_project/**
- docs/interfaces/hbs_hilbench.md
- docs/interfaces/hbs_project.md

### 이번에 허용하는 보호 경로
- docs/interfaces/hbs_hilbench.md (13.4절에 이벤트 슬롯 표면, 조회의 보일 이름. 앞 작업이 쓴 절은 그대로)
- docs/interfaces/hbs_project.md (16.3절의 변환 문장과 13절의 이름표 문장을 바뀐 사실에 맞게)

### 접점
- 쓰는 접점: 디버그 백엔드(접점 8, 그대로)
- 제안할 접점: 접점 7에 이벤트 슬롯과 조회의 보일 이름(더하기). 접점 2는 표면이 그대로이고 문장만 고친다

### 승인된 의존성 변경
- 없음. 매니페스트와 lock은 바꾸지 않는다.

### 범위 밖
- gate와 `tools\`의 변경
- 시험 코드의 가짜 hilbench 응답 옮기기
- 가정 행의 고치기(매니저의 문서 커밋)
- 다른 패키지(`hbs_agent`, `hbs_knowledge_mcp`, 뷰). 그 패키지들의 겹침은 각자의 프로토콜(ACP, MCP, Studio 스냅샷)의 글자다
- live 동작의 변경

### 그 밖의 제약
- **동작이 그대로다**: 기존 시험(T087, T090, 지식 공급)이 뜻을 바꾸지 않고 통과한다. 시험의 기대 글자를 바꿔야 하면 그 까닭을 보고서에 적는다.
- **중복과 호환 분기가 없다**(`AGENTS.md` 8절). 옛 글자 찾기를 남겨 두고 새 표면을 더하지 않는다.
- **시험**: 이벤트 슬롯 판정의 갈래(둘 다 있음, 둘 다 없음, 하나만, 문자열, 음수, 소수, 큰 정수)를 손으로 쓴 응답 바이트로 시험한다. 지금의 `decode` 표면과 같은 방식이다.
- **빌드**: gate는 그대로(이제 `-j 2`), gate 밖에서 직접 돌리는 cargo도 `-j 2`다. cargo는 한 번에 하나다. gate와 시험은 PowerShell 도구에서 직접 돌린다.
- 표면의 모양은 네가 정한다. 아래 수용 기준은 관찰되는 결과만 말한다.

## 수용 기준

1. 변경은 수정 가능 경로뿐이다. 매니페스트와 lock이 그대로다. 기존 시험이 통과한다.
2. 이벤트 슬롯(결정 1)
   - 갈래마다 있음 또는 없음과 이유가 나온다.
   - 판정은 T090과 같다: 둘 다 음 아닌 정수 토큰일 때만 있음이다.
   - 큰 정수는 토큰 그대로이고 줄이지 않는다.
3. 모델(결정 2): live 스냅샷의 이벤트 slot이 T090과 같은 입력에서 같은 값이다. T090의 시험이 그대로 통과한다.
4. 오류 이름표(결정 3): 번호를 옮기지 못한 관측이 지금처럼 들어가지 않고, 원래 토큰과 어느 값인지가 보인다. 그 이름이 hilbench 키 글자가 아니다.
5. 지식 이름표(결정 4): 상태 항목에 보이는 조회 이름이 `hbs_hilbench`에서 온다.
6. 기계적인 확인(결정 6)
   - 보고서에 두 확인의 명령과 출력이 있다.
   - 겹침은 Studio 자기 형식의 키뿐이고, 위치와 판정이 적혀 있다.
   - 이름으로 찾는 곳이 0건이다.
7. 접점 문서: 접점 7에 이벤트 슬롯과 조회 이름의 절이 있다. 접점 2 16.3절의 변환 문장이 바뀐 사실에 맞다.
8. 시험의 수와 시간, gate의 시간을 적는다. gate가 통과한다. 커밋된 변경은 "수정 가능 경로"의 파일뿐이다.

## 추측 금지

- 이벤트의 tc·sequence가 늘 정수라고 확인됐다고 쓰지 않는다(HC-235가 타입을 정하지 않았다).
- 남은 겹침이 hilbench 글자가 아니라고 쓸 때는 그것이 어느 Studio 형식의 키인지 적는다. 낱말이 같다는 것만으로 판정하지 않는다.

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T091-event-slot\report-r1.md (형식: docs\process\workflow.md 5.2)
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T091-event-slot\brief.md`
- 창의 마지막 줄: `REPORT T091 r1 <커밋> gate=PASS|FAIL`
