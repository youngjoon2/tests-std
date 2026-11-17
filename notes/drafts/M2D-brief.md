# __TASK__ 명령 설명 패널 1차(M2-D): 선택한 행의 명령의 KB 본문, 허용 키, 출처, 미검증 표시 (`hbs_view_command`)
- task: __TASK__-command-panel | assignee: __DEV__ | worktree: D:\hbstudio-wt\__DEV__
- branch: task/__TASK__-command-panel | base: main@__MAIN__ | Instruction-Rev: 13
- 리뷰: __REVIEWER__ | 리뷰 깊이: 전체

기준 main에는 다음이 있어야 한다.
- 명령 카드 조회(같은 폴더의 `M2D-kb-model-brief.md`): 모델이 명령의 KB 카드를 받는다
- 조립 2차: 창 하나의 모양 객체, 실행 파일의 명령 지식 공급
- T078: 대역의 `classified` 시나리오(사용자 점검)

M2 계획(조율 폴더 `notes\drafts\M2-slot-plan.md`)의 M2-D다. Expect 후보(CAT-4)는 뒤로 둔다.

## 문제

1. **선택한 명령을 설명하는 화면이 없다.**
   - 우측의 "명령 설명" 패널(`ux.md` 2절 표, 문서 01 §6)이 없다.
   - 요구
     - CAT-3: 설명·필수 Params·형식을 KB 본문으로 보인다. snippet만 쓰지 않는다
     - CAT-5: 값 타입·단위·조건부 입력은 catalog만으로 알 수 없다. 추측하지 않는다
     - PRF-1: 명령의 출처
     - CAT-6: 미지원 기능을 숨기지 않는다
2. **이어 읽기**
   - 문서 01 §5는 next_part/next_offset을 처리하라고 한다(HC-011).
   - 이어 읽는 호출의 인자는 정해지지 않았다(HC-161 미정, Q-05). 그래서 Studio는 호출하지 않고 카드를 "부분"으로 둔다(가정 목록 14.4절, HC-203).
   - 이 패널은 그 "부분"을 숨기지 않고 보인다. 이어 읽기 호출은 이 작업에도 없다.
3. **지금 표면**(main의 코드와 대조했다)
   - **공유 선택**(접점 2 문서 10.5): `SelectionTarget::Row(RowId) / Slot / TestCase`, `selection()`의 stamp·Presence
   - **보이는 문서**: `Workspace`(11절)
   - **열린 문서**: 스냅샷과 파생 계획. `PlannedRow.command: Option<Input<String>>`는 계획이 읽은 명령 칸이다.
   - **명령 지식**(접점 5)
     - `Catalog::lookup(&str) -> Lookup::{Missing, Unique, Ambiguous}`
     - `Command`: 이름, aliases, `allowed_params`, lifecycle(role·family·context_param 원문), effect, 분류·역할·증거 종류·대기 성격. 값마다 상태(알려짐·제공 안 됨·미검증)와 근거가 있다.
     - P11의 대역 값은 미검증이다(T078).
   - **공급**(13절)
     - 상태, `LoadedKnowledge.source`, `surrogate`(대역 시나리오 이름)
     - `KnowledgeProfile::Unsupported`("사용 불가(설치본에 프로필 기능 없음)")
   - **명령 카드 조회**(앞 작업): 요청, 상태, `KbCard`(id, body, sources, coverage), 이어 읽기 원문, 요청 id와 응답 id, 근거, 지식에 묶인 낡음
   - **키트**: 고정 높이 `VirtualList`와 막대, `TruncatedLabel`과 툴팁, `StatusLabel`, `FocusRegion`, 키 등록 의무(T058)
   - **셸**: 영역 `Region::Right`가 있다. 패널 생성 함수는 `(window, cx)`만 받는다. 조립 2차가 창의 모양 객체를 넘기는 길을 정한다.

정해진 것(다시 정하지 않는다)
- **뷰는 다른 뷰와 IO 계층을 모른다**(R4). KB 카드는 모델에 요청한다.
- **추측하지 않는다**(CAT-5, 문서 03 §3)
  - 본문을 해석해 "필수 Params"나 형식을 뽑지 않는다. 본문의 내부 구조는 미정이다(14.4절).
  - 값의 타입·단위를 보이지 않는다.
  - 이름으로 분류를 정하지 않는다.
- **출처는 식별자다**(HC-012). `sources`의 `source:line`은 파일 링크가 아니다. 열거나 경로로 바꾸지 않는다.
- **없는 것은 없다고 보인다**(`AGENTS.md` 2절 5). 제공 안 됨, 미검증, 부분, 지식 없음을 빈칸이나 기본값으로 바꾸지 않는다.

## 목표

1. 새 패키지 `hbs_view_command`가 우측 영역의 "명령 설명" 패널이다.
2. 공유 선택이 행이면 그 행의 명령을 catalog에서 찾아, 명령 지식과 KB 본문을 보인다.
3. 모든 값에 상태와 출처가 보인다: 알려짐·제공 안 됨·미검증, 설치본·대역, 부분·전부
4. `hbstudio`가 이 패널을 우측 영역에 등록한다.

## 매니저 결정

1. **나눔**
   - 이 작업은 뷰와 조립이다. KB 조회는 앞 작업의 모델이다.
   - `hbs_project`, `hbs_ui`, `hbs_catalog`, 다른 뷰는 바꾸지 않는다. 모자라면 멈추고 보고한다.
   - Expect 후보(CAT-4)와 Params 키 후보(CAT-2의 뒷부분)는 뒤다.
2. **무엇을 보이나**
   - 패널은 `Workspace`의 보이는 문서와 그 프로젝트의 공유 선택을 따른다.
   - **행이 아닌 선택**: 슬롯·TC를 골랐거나 아무것도 고르지 않았으면 "행을 고르면 그 명령을 보입니다"다.
   - **행을 골랐을 때**
     - 계획 문서에서 그 행의 명령 칸을 읽는다. 셀을 읽지 못했으면 그 사실과 이유다.
     - 그 글자로 `lookup`한다. 화면이 따로 이름을 다듬거나 대소문자를 바꾸지 않는다(HC-188의 비교만).
   - **lookup 결과**
     | 결과 | 보이는 것 |
     |---|---|
     | Unique | 아래 3의 명령 정보와 4의 KB 본문 |
     | Ambiguous | 후보 명령 전부(이름과 일치한 철자). 한 명령을 고르지 않는다. 고른 후보의 정보를 볼 수 있게 할지는 네가 정한다 |
     | Missing | "이 명령 지식에 없음". 설치본이 그 명령을 모른다는 뜻이 아님을 함께 적는다(접점 5 문서 3절) |
     | 지식 없음·빈 지식 | 공급의 상태와 이유. 둘을 합치지 않는다 |
3. **명령 정보**
   - 각 항목의 값과 상태를 보인다:
     - 이름과 일치한 철자(이름/alias)
     - aliases
     - 허용 Params 키(`allowed_params`)
     - lifecycle의 role·family·context_param 원문
     - effect 원문
     - 분류·대기 성격·역할·증거 종류
   - 상태는 그대로 보인다. 제공 안 됨은 "제공 안 됨", 미검증은 "연동 미검증"과 근거(가정 행 ID)다.
   - **행의 Params**: 고른 행의 Params 쌍(키와 값의 원문)을 허용 키 옆에 보인다.
     - 허용 키에 없다고 판정하거나 표시하지 않는다. 그 목록이 그 명령의 키 전부인지는 문서에 없다. catalog는 완전한 Params 타입 schema가 아니다(문서 04 §1 L19, CAT-5).
     - Params가 미확정이면 원문과 이유다.
   - **출처**
     - 지식의 출처: 설치본 경로, 대역(시나리오 이름, `surrogate`)
     - 명령의 출처(기본·플러그인)와 프로필은 "사용 불가(설치본에 프로필 기능 없음)"다(PRF-1, AC-P.1). 숨기지 않는다.
4. **KB 본문**
   - Unique일 때 모델에 그 명령의 카드를 요청한다. 같은 지식·같은 명령의 결과는 모델이 다시 쓴다.
   - **보이는 것**
     | 상태 | 보이는 것 |
     |---|---|
     | 조회 중 | 조회 중 |
     | 받음 | 아래 셋 |
     | 실패 | 원인(오류의 종류와 원문) |
     | 사용 불가 | 그 이유 |
     | 낡음(지식이 바뀜) | 낡음. 새 요청의 결과로 바뀐다 |
     - 요청한 id와 응답의 id. 다르면 둘 다 보인다(대역의 정상 시나리오는 늘 같은 카드다).
     - 본문: 받은 글자 그대로. 물리 줄마다 고정 높이 한 행이고, 긴 줄은 잘림과 툴팁이다.
     - sources는 식별자 목록이다.
     - "부분"이면 "부분: 이어 읽는 방법이 정해지지 않아 더 읽지 않았음(Q-05)"과 `next_part`·`next_offset`의 원문을 보인다. "전부"는 이어 읽기 키가 없다는 뜻일 뿐임을 툴팁 등으로 알 수 있게 한다.
   - 근거(HC-162의 id 규칙, HC-203)를 미검증 표시와 함께 보인다.
   - 카드 요청은 선택이 바뀔 때만 한다. 시간이 지나도 다시 요청하지 않는다(PF-4).
5. **그리기와 비용**
   - 본문과 목록은 고정 높이 가상 목록이다. 큰 본문에서도 만드는 행이 보이는 범위에 비례한다(PF-2).
   - 본문의 줄 나누기 같은 준비는 render 밖에서 한 번이다. 1 ms를 넘을 수 있으면 백그라운드에서 한다(PF-3).
6. **조립과 키**
   - 생성 함수는 모양 객체를 인자로 받는다(조립 2차의 길).
   - `hbstudio`에서 바꾸는 것: 우측 영역의 패널 등록 한 줄, 키 등록 함수를 부르는 한 줄(키가 있으면)
   - 키가 있으면 문맥이 있고 `install_text_input_keymap`보다 먼저 등록한다. 예약 키와 셸 키를 쓰지 않는다.
   - 패널 안의 Tab 순서는 셸 영역의 `FocusRegion` 안에서 돈다.
7. **담당과 리뷰.** 담당은 __DEV__(UI)다. 리뷰는 __REVIEWER__이고 깊이는 전체다. 초안을 쓴 reviewer-hbstudio-1은 리뷰하지 않는다.

## 필독

- `AGENTS.md`(Instruction-Rev 13): 2절, 3절, 4절 규칙 2·4, 8절, 9절
- `docs\01_개발_범위와_사용자_경험.md` §5·§6
- `docs\spec\requirements.md` CAT-1~CAT-6, PRF-1, AC-P.1
- `docs\spec\ux.md` 2절(패널 표), 3절(상태와 출처 라벨), 9절(스타일)
- `docs\contracts\assumed-contract.md` HC-011·HC-012·HC-161·HC-162·HC-188·HC-199·HC-203, 14.4절
- `docs\interfaces\hbs_catalog.md` 2절, 3절
- `docs\interfaces\hbs_project.md` 10.5절, 11절, 13절(공급과 명령 카드 조회)
- `docs\interfaces\hbs_ui.md`(목록과 막대, 라벨, T058 키 등록 의무)
- `docs\interfaces\hbs_shell.md`(패널 등록, 우측 영역)
- `docs\architecture\quality-rules.md`: PF-1~PF-4, ST-3, FB-1, TS-1·TS-5·TS-6·TS-12

## 제약

### 수정 가능 경로
- crates/hbs_view_command/**
- crates/hbstudio/**
- Cargo.toml
- Cargo.lock

### 이번에 허용하는 보호 경로
- Cargo.toml (워크스페이스 members에 "crates/hbs_view_command" 한 줄)
- Cargo.lock (새 패키지 hbs_view_command와 hbstudio의 새 의존 연결. 새 외부 패키지는 없다)
- crates/hbs_view_command/Cargo.toml (새 매니페스트)
- crates/hbstudio/Cargo.toml (일반 의존에 hbs_view_command)

### 접점
- 쓰는 접점: 모델 계층(접점 2: 보이는 문서, 공유 선택, 공급, 명령 카드 조회), 명령 지식(접점 5), 위젯 키트(접점 3), 셸(접점 4: 패널 등록)
- 제안할 접점: 없다

### 승인된 의존성 변경
- `hbs_view_command`
  - 일반 의존: gpui(워크스페이스), `hbs_ui`, `hbs_project`, `hbs_doc`·`hbs_plan`·`hbs_catalog` 가운데 쓰는 것. gate의 뷰 행이 허용한다.
  - dev 의존: gpui의 `test-support` 기능, `hbs_catalog`(가짜 명령 지식)
- `hbstudio`의 일반 의존에 `hbs_view_command`
- 새 외부 패키지는 없다.

### 범위 밖
- Expect 후보(CAT-4), Params 키 후보, 명령 이름 자동완성(M2-C)
- KB search, 이어 읽기 호출, 본문의 해석
- 프로필(P9)
- `hbs_project`, `hbs_ui`, `hbs_catalog`, 다른 뷰의 변경

### 그 밖의 제약
- **포그라운드와 render**(PF-1·PF-3): render 안에 IO, 계산, 정렬, 크기에 비례하는 일이 없다.
- **숨은 상태와 fallback이 없다**(FB-1)
  - 실패나 사용 불가를 빈 본문으로 보이지 않는다.
  - 낡은 카드를 지금 것으로 보이지 않는다.
  - Ambiguous에서 한 명령을 저절로 고르지 않는다.
- **원문 그대로**: 이름·alias·키·원문 값·본문은 받은 글자 그대로다.
- **창과 입력**: gate의 시험은 gpui 시험 플랫폼이다. 실제 창, 데스크톱 입력, 화면·창 상태 읽기는 쓰지 않는다(`AGENTS.md` 3절). 실행 파일을 띄우지 않는다.
- **시험**: 가짜 명령 지식과 앞 작업의 backend 주입으로 카드를 준다. 실제 hilbench를 쓰지 않는다(TS-6). 열린 문서는 `target\` 아래 자기 폴더의 가짜 CSV로 연다(TS-12).
- **빌드**: gate는 그대로(이제 `-j 2`), gate 밖에서 직접 돌리는 cargo도 `-j 2`다. cargo는 한 번에 하나다. gate와 시험은 PowerShell 도구에서 직접 돌린다.
- 부품의 모양은 네가 정한다. 아래 수용 기준은 관찰되는 결과만 말한다.

## 수용 기준

1. 경계: `hbs_view_command`의 일반 의존이 허용 목록뿐이다. 보고서에 `cargo tree --locked -p hbs_view_command -e normal --depth 1`을 붙인다. `hbstudio`의 바뀐 것은 등록 줄과 키 등록 줄뿐이다.
2. 선택: 행을 고르면 그 명령의 정보가 보인다. 슬롯·TC·없음은 안내 문구다. 보이는 문서나 프로젝트가 바뀌면 따라 바뀐다.
3. lookup: Unique, Ambiguous(후보 전부), Missing(뜻의 문구), 지식 없음, 빈 지식이 각각 다른 문구다. 명령 칸을 읽지 못한 행은 그 이유다.
4. 명령 정보
   - 각 항목이 값과 상태(알려짐·제공 안 됨·미검증과 근거)로 보인다. 제공 안 됨을 빈칸으로 보이지 않는다.
   - 대역 P11 값(T078의 가짜 명령)은 미검증이다.
5. 행의 Params가 허용 키 옆에 원문으로 보인다. 허용 키에 없다는 판정 문구가 없다.
6. 출처
   - 지식의 출처(설치본 또는 대역과 시나리오)가 보인다.
   - 명령의 출처·프로필이 "사용 불가(설치본에 프로필 기능 없음)"로 보인다.
7. KB 본문
   - 조회 중 → 받음에서 본문이 받은 글자 그대로 물리 줄마다 보인다(CRLF·한글 포함).
   - sources가 식별자로 보인다.
   - 요청 id와 응답 id가 다르면 둘 다 보인다.
8. 부분: `next_offset`·`next_part` 각각의 카드가 "부분"과 원문과 함께 보이고, 이어 읽기 요청이 없다.
9. 실패·사용 불가·낡음이 각각 결정 4의 표대로 보인다. 지식을 다시 불러오면 앞 카드가 낡음이고, 새 결과로 바뀐다.
10. 비용: 1만 줄 본문에서 만드는 행이 보이는 범위에 비례한다. 처음·가운데·끝에서 같다.
11. 키·포커스: 바인딩이 있으면 문맥이 있고 `install_text_input_keymap`보다 먼저 등록된다. Tab이 패널 안에서 돈다.
12. **사용자 확인 필요 점검표**(10분)
    - 준비: 조립 2차의 실행 파일, 설정 1번에 대역 `hbs_hilbench_double-classified.exe`, 대역의 `fixtures\classified.csv`를 시험 폴더에 복사해 연다.
    - 볼 것:
      - 행을 고를 때 우측 패널이 바뀌는지
      - 미검증·제공 안 됨·대역 표시
      - 프로필 "사용 불가"
      - 대역의 같은 카드와 요청·응답 id
      - 부분 카드: 대역을 `-next-offset` 시나리오로 복사해 지정
      - 긴 본문의 스크롤과 툴팁
      - 높은 DPI
13. 보고서에 문구 표와 근거, 시험의 수와 시간, gate의 시간을 적는다. gate가 통과한다. 커밋된 변경은 "수정 가능 경로"의 파일뿐이다.

## 추측 금지

- 본문이 그 명령의 설명 전부라고 쓰지 않는다. "전부"는 이어 읽기 키가 없다는 뜻이다(HC-203).
- 카드 id 규칙이 확인됐다고 쓰지 않는다(HC-162).
- 허용 키 목록이 그 명령의 키 전부라고 쓰지 않는다(문서 04 §1 L19).
- 대역의 카드가 실제 명령의 설명이라고 쓰지 않는다.

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\__TASK__-command-panel\report-r1.md (형식: docs\process\workflow.md 5.2)
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\__TASK__-command-panel\brief.md`
- 창의 마지막 줄: `REPORT __TASK__ r1 <커밋> gate=PASS|FAIL`
