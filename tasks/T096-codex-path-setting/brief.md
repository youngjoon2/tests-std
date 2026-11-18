# T096 설정 9번: Codex의 CLI 실행 파일 경로 (`hbs_project` 설정, `hbs_view_settings`)
- task: T096-codex-path-setting | assignee: dev-a | worktree: D:\hbstudio-wt\dev-a
- branch: task/T096-codex-path-setting | base: main@8f4dd1fc8def6497184811bb8e3d5817e983d85a | Instruction-Rev: 13
- 리뷰: reviewer-hbstudio-2 | 리뷰 깊이: 가벼운

기준 main에는 설정 목록 변경의 문서 묶음(ADR 0015, `quality-rules.md` 2장의 9번)이 병합되어 있어야 한다. T067(설정 1차)은 main에 있다. 이 초안은 main e3943c9의 코드와 접점 문서로 대조했다. 리뷰 깊이를 가벼운으로 둔 까닭은 기존 경로 칸과 같은 규칙의 칸 하나를 더하는 일이기 때문이다.

## 문제

1. **설정 9번이 생겼는데 설정 모델이 모른다.**
   - ADR 0015 결정 1이 9번 "Codex의 CLI 실행 파일 경로"를 더했다.
   - 설정 모델은 여덟 항목뿐이다(`SettingKey::ALL` 여덟, `PATHS` 다섯, 파일 키 이름 여덟). 사용자가 그 칸을 파일에 적으면 "이 버전이 모르는 설정"이 된다.
2. **Codex의 사용 가능 판정이 두 칸이고, 화면에 있다.**
   - 지금은 설정 화면의 표시 코드(`hbs_view_settings`의 presentation)가 node와 진입 파일 두 경로로 "Codex 두 파일 있음 / 사용 불가"를 정한다.
   - ADR 0015 결정 2는 3·4·9 세 칸이다. 뒤의 실행 줄 작업(A4)도 같은 판정이 필요하다.
3. **지금 표면**(main e3943c9와 대조했다)
   - `SettingKey`: `ALL`, `PATHS`, 파일 키 이름(`hilbench_path`, `claude_path`, `codex_node_path`, `codex_entry_path`, `copilot_path` 등), 보이는 이름
   - 확장자 검사는 진입 파일만 `.js`, 나머지 경로는 `.exe`다(ASCII 대소문자 무시, 일반 파일인지 확인).
   - 경로 관찰: 읽기·다시 읽기에는 모든 경로를, 변경에는 그 항목만 본다(접점 문서 "경로 상태").
   - 화면: 경로 입력 칸이 경로 수에 묶인 배열이다. 칸을 더하면 화면도 함께 바뀌어야 컴파일된다. 경로 도움말은 Hilbench, Claude·Copilot, 그 밖(Codex 문구)으로 나뉜다.
   - `settings::fixtures::ALL`은 여덟 항목의 손작성 fixture다.
   - 설정 모델 밖에서 `SettingKey`를 쓰는 곳은 `SettingKey::Hilbench`와 글꼴 키뿐이다(지식 공급과 그 시험, 대화 fixture, 지식 뷰 시험). 모든 키를 나누는 `match`는 설정 모델과 설정 화면 안에만 있다.

정해진 것(다시 정하지 않는다)
- **9번은 다른 경로 칸과 같은 규칙이다**(`quality-rules.md` 2장, ST-6)
  - 비었을 때 Codex는 "사용 불가"와 이유다. 기본 위치가 없다.
  - 잘못된 값은 "사용 불가(설정 오류)"다. 원문과 이유를 보이고 고치기 전에는 파일을 덮어쓰지 않는다.
  - 적용은 "다음에 띄우는 에이전트부터"이고, 진행 중인 대화는 그대로다.
- **Codex는 3·4·9가 다 있어야 쓸 수 있다**(ADR 0015 결정 2). PATH, 진입 파일 옆, 어댑터 패키지 안의 CLI, 다른 에이전트의 경로로 대신하지 않는다.
- **번호는 끝에 붙인다**(ADR 0015 결정 1). 화면에서는 Codex의 두 칸 옆에 보인다.

## 목표

1. 설정 파일, 설정 서비스, 설정 화면이 9번을 다른 경로 칸과 같은 규칙으로 다룬다.
2. Codex를 쓸 수 있는지가 세 칸으로 정해지고, 그 판정이 모델 한 곳에서 나온다.
3. 기존 여덟 항목의 동작과 파일 바이트 규칙이 그대로다.

## 매니저 결정

1. **파일 키 이름**은 네가 정해 접점 문서에 적는다(ADR 0015 "정하지 않은 것" 1). 기존 키와 같은 꼴을 권한다(예: `codex_cli_path`).
2. **값**
   - 절대 경로 문자열이고, 확장자는 `.exe`다(ASCII 대소문자 무시). 일반 파일인지 확인하고 실행해 보지 않는다.
   - 금지 성분, 빈 문자열, 주변 따옴표, 상대 경로의 규칙은 기존 경로 항목과 같다. 입력창을 비우고 확정하면 키 삭제다.
3. **Codex 판정은 모델이 준다**
   - 세 칸이 모두 그 자리에 있는 파일일 때만 "쓸 수 있음(실행해 보지 않았다)"이다.
   - 아니면 어느 칸이 왜 안 되는지를 빠짐없이 준다(비었음, 설정 오류, 없음 등 기존 경로 상태 그대로).
   - 화면은 그 판정을 보이기만 한다. 뒤의 A4가 같은 판정을 쓴다.
   - 판정은 그 파일이 Codex라는 것, 실행된다는 것, 어댑터와 맞는다는 것을 보장하지 않는다. 기존 `FilePresent`의 뜻과 같다.
4. **화면**
   - 지금 설정 화면에 9번 입력 한 줄을 Codex의 두 칸 바로 뒤에 더한다(3, 4, 9 순서).
   - 다른 경로 칸과 같은 요소: 도움말, 경로 상태, "기본값으로", 입력의 확정·취소·거절
   - 도움말에 적을 것: 다음에 띄우는 에이전트부터, 진행 중인 대화는 그대로, 비었을 때 Codex 사용 불가, 탐색 없음, Codex를 띄울 때 `CODEX_PATH`로 넘긴다(연동 미검증)
   - 짜임과 컨트롤은 바꾸지 않는다. Zed 기준의 설정 창은 뒤의 설정 창 2차의 일이다(ADR 0015 결정 5).
5. **기존 파일**
   - 9번 키가 없는 파일은 지금처럼 읽힌다(9번은 비었음). 이주나 자동 쓰기는 없다.
   - 9번을 바꿀 때 파일에서 바뀌는 바이트는 그 키의 범위뿐이다(접점 문서 "바꾸는 바이트의 범위").
6. **공개 서명**: `SettingsService`, `SettingsPanel`, `SettingsAppearance`, `SettingsStatus`의 생성 서명은 바꾸지 않는다. 조립 2차가 그것을 쓴다. 더하는 것은 된다.
7. **접점 문서**: `docs\interfaces\hbs_project_settings.md`의 키 목록, 경로 수, `.exe` 항목 수, Codex 판정, fixture 문장을 바뀐 사실에 맞게 고친다.
8. **담당과 리뷰.** 담당은 dev-a(코어·연동, T067을 한 자리)다. 리뷰는 reviewer-hbstudio-2이고 깊이는 가벼운이다. 초안을 쓴 reviewer-hbstudio-1은 리뷰하지 않는다.

## 필독

- `AGENTS.md`(Instruction-Rev 13): 2절, 3절(새 설정 금지의 뜻), 8절, 9절
- ADR 0011, ADR 0012("정하지 않은 것"), ADR 0015
- `docs\architecture\quality-rules.md` 2장(설정 표의 3·4·9번, M1, ST-4·ST-6·ST-7)
- `docs\spec\ux.md` 11절
- `docs\interfaces\hbs_project_settings.md` 전부
- 조율 폴더 `tasks\T067-settings\report-r2.md`(마지막 회차)

## 제약

### 수정 가능 경로
- crates/hbs_project/src/settings.rs
- crates/hbs_project/src/settings/**
- crates/hbs_view_settings/**
- docs/interfaces/hbs_project_settings.md

### 이번에 허용하는 보호 경로
- docs/interfaces/hbs_project_settings.md (결정 7의 문장만. 나머지는 그대로)

### 접점
- 쓰는 접점: 파일 IO(접점 2 문서 1~8절. 설정 접점 문서가 "파일 접점"으로 가리키는 규칙, 그대로)
- 제안할 접점: 설정 접점에 9번 칸과 Codex 판정(더하기)

### 승인된 의존성 변경
- 없음. 매니페스트와 lock은 바꾸지 않는다.

### 범위 밖
- 실행 줄(A4): `CODEX_PATH`로 실제로 넘기기, `CODEX_HOME`, Claude·Copilot 경로의 뜻
- 설정 창 2차: 별도 창, 범주, 검색, dropdown·stepper, 배너, 창의 키
- 조립(`hbstudio`)과 `hbs_project`의 다른 모듈. `hbs_project.md`의 "설정 2~5" 문장은 A4가 고친다
- 다른 설정

### 겹침
- T094(`hbs_hilbench`, `hbs_hilbench_double`, 접점 7 문서)와 경로가 겹치지 않는다.
- 설정 화면(`hbs_view_settings`)을 고치는 다른 작업은 없다. 조립 2차(dev-b)는 이 패키지를 고치지 않고 `SettingsPanel`을 부르기만 한다(결정 6). 설정 창 2차(dev-b)는 이 작업이 병합된 뒤에 시작한다.

### 그 밖의 제약
- **실제 사용자 폴더를 쓰지 않는다.** 시험과 견본은 지금처럼 시험 폴더만 쓴다(T067).
- **창을 띄워 확인하지 않는다.** gpui 시험과 그리기 기록으로 확인한다. 눈으로 볼 것은 "사용자 확인 필요"로 적는다.
- **빌드**: gate는 그대로(이제 `-j 2`), gate 밖에서 직접 돌리는 cargo도 `-j 2`다. cargo는 한 번에 하나다. gate와 시험은 PowerShell 도구에서 직접 돌린다.
- 타입과 함수의 모양은 네가 정한다. 아래 수용 기준은 관찰되는 결과만 말한다.

## 수용 기준

1. 변경은 수정 가능 경로뿐이다. 매니페스트와 lock이 그대로다. 기존 시험(설정, 설정 화면, 지식 공급, 지식 뷰)이 뜻을 바꾸지 않고 통과한다.
2. **파일**(결정 1·2·5)
   - 9번 키에 절대 `.exe` 경로가 있으면 값이다. 상대 경로, 다른 확장자, 빈 문자열, 문자열이 아닌 값은 각각 잘못된 값이고 원문과 이유가 보이며 파일을 덮어쓰지 않는다.
   - 9번 키가 없으면 비었음이다. 기존 fixture 파일이 그대로 읽힌다.
   - 9번을 넣고 빼면 그 키의 범위만 바뀐다. 다른 바이트와 모르는 키는 그대로다.
3. **경로 상태**: 읽기·다시 읽기에서 9번도 관찰된다. 9번만 바꾸면 9번만 다시 관찰된다.
4. **Codex 판정**(결정 3)
   - 세 칸이 모두 있는 파일이면 쓸 수 있음이다.
   - 하나라도 비었거나 잘못됐거나 없으면 쓸 수 없음이고, 해당 칸이 모두 이유와 함께 나온다(예: 9번만 비었을 때, 3번과 9번이 함께 안 될 때).
   - 화면의 Codex 문구가 그 판정에서 나온다.
5. **화면**(결정 4)
   - 9번 줄이 Codex의 두 칸 바로 뒤에 있고, 도움말·상태·"기본값으로"가 있다.
   - 입력의 확정·취소·거절과 한글 입력이 다른 경로 칸과 같다.
   - Tab 순서에 9번이 들어 있다.
6. **여덟 항목 그대로**: hilbench의 기본 위치 규칙, Claude·Copilot의 비었을 때 규칙, 모양 설정의 기본값 예외가 그대로다.
7. 접점 문서(결정 7)가 바뀐 사실에 맞다.
8. 시험의 수와 시간, gate의 시간을 적는다. gate가 통과한다. 커밋된 변경은 "수정 가능 경로"의 파일뿐이다.

## 추측 금지

- `CODEX_PATH`가 실제 어댑터에 듣는다고 쓰지 않는다. 실행으로 확인하지 않았다(ADR 0012, ST-7).
- 그 자리에 파일이 있다는 것을 Codex CLI라는 뜻이나 실행된다는 뜻으로 쓰지 않는다.
- 어댑터 패키지 안의 CLI 위치를 알려 주거나 찾지 않는다(ADR 0015 결정 2).

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T096-codex-path-setting\report-r1.md (형식: docs\process\workflow.md 5.2)
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T096-codex-path-setting\brief.md`
- 창의 마지막 줄: `REPORT T096 r1 <커밋> gate=PASS|FAIL`
