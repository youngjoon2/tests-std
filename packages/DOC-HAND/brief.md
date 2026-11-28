# DOC-HAND 코드 지도의 색인, 이어받기 안내, 문서 목차의 연결 (글만, N, 물결 2)

## 문제

공통 판단 `D:\hbstudio-wt\coord\packages\DOC-SET\common.md`를 본다. 물결 1이 새 문서 다섯을 main에 넣었다: `docs/architecture/runtime.md`(실행 구조), `docs/architecture/code-map/pure.md`, `io.md`, `app.md`(코드 지도), `docs/spec/functional-spec.md`(기능 사양서). 아직 없는 것:

1. 코드 지도의 색인(`docs/architecture/code-map/README.md`). 세 지도가 이미 이 파일로 링크한다.
2. 이 저장소를 이어받는 사람이 처음 읽는 안내. 지금은 주도 세션의 절차(`docs/process/lead.md`), 에이전트의 규칙(`AGENTS.md`), 보드(조율 가지 `coord`의 `BOARD.md`)가 흩어져 있고, 지금 무엇이 끝났고 무엇이 열려 있는지를 한 자리에서 말하는 저장소 문서가 없다. 보드는 저장소 밖(조율 가지)에 있고 진행 이력이 쌓여 읽기 어렵다.
3. 문서 목차와 색인들이 새 문서를 모른다: `docs/README.md`, `docs/README.ko.md`, 뿌리 `README.md`·`README.ko.md`의 문서 절, `docs/architecture/overview.md` 6절, `AGENTS.md` 13절.

## 목표

1. **`docs/architecture/code-map/README.md`(코드 지도의 색인).**
   - 저장소의 뿌리 폴더와 파일마다 한 줄(무엇이 들었고, 누가 고치고, 자세한 곳). `target\`처럼 커밋되지 않는 것도 무엇인지 적는다.
   - 크레이트 51개의 표: 계층, 한 줄 책임, 실행 파일, 자세한 지도(`pure.md`, `io.md`, `app.md`의 절)와 계약 문서로 가는 링크.
   - **기능에서 코드로:** 기능 사양서의 영역(과 큰 기능)마다 주된 크레이트와 파일. 세 지도와 기능 사양서에서 모으고 코드에서 확인한다.
   - **고치는 법:** 자주 하는 변경마다 손댈 자리, 지킬 규칙, 꾸러미의 종류(계약 변경인가 기능인가), 돌릴 시험. 적어도 이것들: 새 패널(뷰 크레이트), 셸 명령과 키, 화면 문구(두 언어), 키트 부품, `hbs` 하위 명령, 장비 타입과 동작(팩), 전송 필드, 상태 낱말, AI 조작 동작(계약 59), 새 크레이트(`tools/README.md`의 "Adding a crate"), 설정(설정의 표 밖은 금지라는 것까지). 각 고치는 법은 그 일을 한 실제 main 병합 커밋 하나를 예로 든다(`git log --first-parent`에서 찾아 짧은 해시와 제목).
2. **`docs/process/handover.md`(이어받기 안내).**
   - 누가 읽는가와 역할마다 읽는 차례: 새 주도 세션(`CLAUDE.md` → `lead.md` → 보드 → 설계 목차), 구현·검토 에이전트(`AGENTS.md`와 `brief.md`), 사람 기여자. 역할을 정하는 규칙(AGENTS.md 0절)을 되풀이하지 않고 가리킨다.
   - **지금 상태(main 기준 커밋과 함께):** 단계 0~7, 전체 검토와 수정 물결, AI 조작과 그 후속, 문서 정리가 끝났다는 것과 각각의 근거(수용 체크리스트, 접점 등록부, 결정 기록). 검증 수준을 나눠 쓴다(공통 판단 4).
   - **열린 일:** 아래 "주도 세션이 주는 사실"의 목록을 분류해 적는다: 소유자 확인, 실장비, 소유자의 결정, 경미한 후속 후보. 경미한 후속 후보는 항목마다 기준 트리의 코드와 문서에서 지금도 열려 있는지 확인하고 셋 가운데 하나로 적는다: 열림(근거 위치), 닫힘(닫은 main 커밋), 판단할 수 없음(이유). 실시간 상태의 원천(보드, 조율 가지의 `packages/FR/owner-checks.md`, 수용 체크리스트)을 가리키고, 이 문서의 목록은 기준 커밋의 사진이라고 밝힌다.
   - **일을 이어가는 법:** 처음 할 명령(환경 확인, 상태 대조, gate), 꾸러미 하나의 흐름 요약(`workflow.md`와 `lead.md`의 절로 링크), 하지 않는 것의 요약(AGENTS.md 3·4절로 링크).
3. **연결.**
   - `docs/README.md`와 `docs/README.ko.md`: `architecture/`, `spec/`, `process/`의 표에 새 문서를 더하고, "여기서 시작하세요" 표의 에이전트와 기여자 줄이 이어받기 안내와 코드 지도를 가리킨다. 두 파일은 같은 사실이다.
   - 뿌리 `README.md`와 `README.ko.md`의 문서 절에 새 문서(이어받기 안내, 실행 구조, 코드 지도, 기능 사양서)를 더한다. 두 파일은 같은 사실이다.
   - `docs/architecture/overview.md` 6절(관련 문서)에 새 문서를 더한다.
   - `AGENTS.md` 13절(문서 색인)에 코드 지도, 실행 구조, 기능 사양서, 이어받기 안내를 더하고 `Instruction-Rev`를 19로 올린다.
   - `docs/process/lead.md` 2절의 읽는 순서 아래에 이어받기 안내와 코드 지도를 가리키는 한 줄을 더한다.
4. **물결 1 문서의 맞춤.** 다섯 문서와 새 색인 사이의 링크가 모두 맞게 하고, 서로 어긋나는 사실(같은 것을 다르게 적은 곳)을 찾아 코드대로 맞춘다. 그 다섯 파일에서 고치는 것은 링크와 어긋난 사실뿐이다.
5. **에이전트 규칙과 도구 문서의 어긋남(물결 1이 찾은 것, 주도 세션의 판정).**
   - **시험 명령.** `AGENTS.md` 6절은 "cargo는 토큰 스크립트로만 돌린다: `.\tools\cargo.ps1 test -p <크레이트>`"라고 적는다. 그런데 기능 `fixtures` 없이는 시험 대상이 `compile_error!`로 멈추는 크레이트가 열여섯이다(예: `crates/hbs_text/tests/hbs_text.rs`. `--all-features`를 붙이면 돈다. gate의 시험 단계도 `--all-features`로 돈다). `AGENTS.md` 6절, `docs/process/lead.md`(6절의 예), `docs/process/setup.md`(빌드 토큰의 예), `tools/README.md`(Commands의 예)의 손으로 돌리는 시험 명령을 실제로 도는 꼴로 고친다. 어느 크레이트가 그것을 요구하는지는 코드에서 확인해 적는다.
   - **`hbstudio`의 계층.** `AGENTS.md` 5절 표와 `docs/architecture/overview.md` 2절 표는 `hbstudio`(조립만)를 UI 줄에 둔다. 설계 11장은 "실행 파일 | `hbstudio` | 조립만"이고 `tools/policy/layers.json`은 `layer: exe`(gpui를 씀)다. 두 표를 설계와 정책대로 고친다(gpui를 쓰는 실행 파일이라는 것이 드러나게).
   - **의존 규칙의 수.** `tools/README.md`의 Layer policy 첫 줄과 `tools/policy/layers.json`의 `about` 첫 줄이 "the seven dependency rules"라고 적는다. 설계 11장의 의존 규칙은 여덟이다(8번이 `hbs_control_mcp`). 글만 고친다. `layers.json`의 다른 값은 바꾸지 않는다.

## 판단 (주도 세션)

1. 공통 판단 1~10을 따른다. 기준 커밋은 `scope.txt`의 `base`다(물결 1을 병합한 main). 문서 머리의 기준 줄은 그 커밋이다.
2. 이어받기 안내는 `lead.md`와 `AGENTS.md`를 되풀이하지 않는다. 절차는 링크하고, 이 문서에만 있는 것(지금 상태의 사진, 열린 일, 처음 할 일)을 쓴다.
3. 보드(`BOARD.md`)와 조율 가지의 파일은 저장소 밖이다. 가리킬 때는 "조율 가지 `coord`의 `<경로>`"로 쓰고, 이 PC의 조율 worktree 경로(`D:\hbstudio-wt\coord`)는 `docs/process/` 문서들이 이미 쓰는 꼴만 쓴다.
4. 뿌리 README 두 파일의 꾸밈과 구성은 바꾸지 않는다. 문서 절에 줄을 더할 뿐이다.

## 주도 세션이 주는 사실 (열린 일의 원천, 2026-11-28 보드)

**소유자 확인(화면, 실제 프로그램).** 조율 가지의 `packages/FR/owner-checks.md`(화면 A~M, J10~J15, M-README, 그 밖의 소유자 몫)와 수용 체크리스트의 "소유자 확인 필요" 항목: 화면 확인표 1차·2차, ACC-4.5, ACC-5.6, ACC-6.6 화면, 실제 Python(ACC-5.4), 실제 에이전트 로그인과 MCP 상속(ACC-6.1), AI 조작의 실물 창(ACC-7.11)과 실제 에이전트 왕복(ACC-7.14), cmd만 있는 PC의 `ops\setup.cmd apply`, GitHub에서 README가 그려지는 모양, 각진 모서리와 토글 손잡이의 구분, 설명서 사진 다시 찍기(둥근 모서리 때의 화면).

**실장비.** ACC-4.3, ACC-4.4, ACC-5.2, ACC-7.3, 읽기 전용 탐침과 동작 탐침, 프로토콜의 공개 안정 선언(ACC-7.4). 모두 소유자의 장비 목록(O1)과 장비가 생긴 뒤다.

**소유자의 결정.** 라이선스(저장소에 `LICENSE` 없음), 앱 창의 바깥 모서리(Windows 11이 그리는 것, 각지게 할지), O1 장비 목록, 옛 CSV 명령의 대응표(장비 팩 쪽, ADR 0038의 5), std 팩의 라이선스, OD-8 TRACE32 시점(권고 b), gnu 툴체인 제거, Codex 업데이트.

**경미한 후속 후보(보드와 조율 가지의 판정 파일 `packages/FR/judgment.md`).**
- AI 조작과 문서 정리 뒤: 시작한 쪽(`started_by`)의 글을 짓는 세 곳을 하나로, 새 파일 제안의 낡음을 분석이 읽은 파일로 좁힘, 견본 창(gallery)의 토글, 시험 도움의 폴더 지우기 실패(`os error 5`, `crates/hbstudio/tests/support/mod.rs`), 대화 닫기 검토의 경미 넷(계약 59 5절의 글이 코드보다 좁음, 스레드 패닉의 글, `Closing`의 Drop 시험, 감독기 없는 시험), invoke 길의 소스 훑기(gate에 없음), 계약 34c의 개발 중 허용 글, 소스 빌드로 앱 실행 폴더(곁의 `hbs.exe`, `hbs-sim.exe`, 드라이버, `packs`)를 만드는 길.
- 전체 검토 뒤: 적합성 실패 글의 두 언어, 닫힌 벤치 연결의 머리 끝 낱말, 값 없는 읽기의 원인 낱말, 판정 줄의 경계(기록 판 4), 실제 속도에서 구독 기다림의 항목을 제때 보이기, step 범위 수락 뒤 이어 쓰기, 기록 판 2의 `evidence_file` 열, 값의 글이 두 뷰에 있음, 실행 패널의 벤치 값 검증 수준, 설계 6장 186행의 벤치 몫.
- 범용성 검토 뒤: 팩 관리자의 허용 기록 문제 줄이 다음 레지스트리 사건까지 예전 언어로 남음, 감지 장치가 보지 않는 꼴(`.korean` 칸 단독, 다른 크레이트의 `Display`), 화면에 아직 그려지지 않는 `InputLimitExceeded`·`WireError`의 한국어 `Display`.

## 필독

- `AGENTS.md`(Rev 18), 공통 판단 `DOC-SET\common.md`
- 물결 1의 다섯 문서와 그 보고(`D:\hbstudio-wt\coord\packages\DOC-RUN`, `DOC-MAP1`, `DOC-MAP2`, `DOC-MAP3`, `DOC-SPEC`의 `report.md`)
- `CLAUDE.md`, `docs/process/lead.md`, `docs/process/workflow.md`, `docs/process/setup.md`, `tools/README.md`
- `docs/README.md`, `docs/README.ko.md`, 뿌리 `README.md`, `README.ko.md`, `docs/architecture/overview.md`
- `docs/spec/requirements.md` 4장, `docs/architecture/interfaces.md`, `docs/adr/README.md`
- 조율 가지의 `BOARD.md`, `packages/FR/owner-checks.md`, `packages/FR/judgment.md`(읽기만)

## 범위

`scope.txt`의 경로다. `AGENTS.md`, `docs/process/handover.md`, `docs/process/lead.md`, `docs/process/setup.md`, `tools/README.md`, `tools/policy/layers.json`은 `protected` 줄로 이 꾸러미에 허락한다(목표가 말한 몫만). 물결 1의 다섯 문서는 목표 4의 몫만 고친다. 계약 문서(`docs/interfaces/`), `docs/architecture/interfaces.md`, `docs/architecture/dependencies.md`, `docs/spec/requirements.md`, 설계와 결정 기록은 같은 때 꾸러미 DOC-ALIGN이 고친다. 그 꾸러미는 절 제목을 바꾸지 않으므로 지금의 앵커로 링크해도 된다.

## 수용 기준

1. `docs/architecture/code-map/README.md`가 있고 목표 1의 넷(뿌리 폴더, 크레이트 51개의 표, 기능에서 코드로, 고치는 법)이 있다. 크레이트 표가 뿌리 `Cargo.toml`의 `members`를 빠짐없이 다룬다. 고치는 법마다 예 커밋이 있고 그 커밋이 main의 first-parent 이력에 있다.
2. `docs/process/handover.md`가 있고 목표 2의 넷이 있다. 경미한 후속 후보마다 열림·닫힘·판단할 수 없음과 그 근거가 있다.
3. 목표 3의 연결이 모두 됐다. `AGENTS.md`의 `Instruction-Rev`가 19다. 두 언어 짝(README 두 쌍)이 같은 사실이다. 목표 5의 셋이 고쳐졌고, 고친 시험 명령을 크레이트 하나(`hbs_text`)에서 실제로 돌려 통과한 출력의 끝을 보고에 붙였다.
4. 새 문서와 물결 1의 다섯 문서, 고친 목차들의 상대 링크가 모두 저장소의 파일과 절을 가리킨다(예외 없음). 확인 방법과 결과를 보고에 적는다.
5. 물결 1 문서 사이에서 어긋난 사실을 찾아 고친 것과 고치지 않은 것(이유)을 보고에 적었다.
6. 핵심 gate PASS.

## 보고

`D:\hbstudio-wt\coord\packages\DOC-HAND\report.md`
