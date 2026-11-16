# T010 Zed 기준을 문서에 반영
- task: T010-zed-docs | assignee: dev-b | worktree: D:\hbstudio-wt\dev-b
- branch: task/T010-zed-docs | base: main@2c5d32ee6f2b9a8aa7e0ea6ed5c9f67d7bbd6f31 | Instruction-Rev: 6

문서만 고치는 작업이다. 제품 코드와 테스트는 건드리지 않는다.

## 문제

사용자가 Zed를 기준으로 삼으라고 지시했다(2026-11-16): "zed를 많이 참고해줘. 특히 appearance, 설정, AI 대화 관련해서는 필요한 부분 참고해서 가져가도 될 듯. 에디터를 따라하라는 건 아니야. 기능적으로 zed와 방향이 다르니까."

리뷰어가 공개 자료로 조사해 기준 참고서와 문서 초안을 썼다. 그 내용이 아직 main의 문서에 없다. 지금 main의 문서는 "설정은 넷뿐", "테마·글꼴 설정은 두지 않는다", "One Light 값은 조사 결과에 없다"처럼 그 지시 이전의 규칙을 담고 있어서, UI 작업의 지시서가 기댈 기준이 서로 어긋난다.

## 목표

조율 폴더의 참고서와 초안을 main의 문서에 반영해, 문서들이 하나의 기준을 말하게 한다.

## 필독

- `AGENTS.md` (Instruction-Rev 6)
- 참고서: `D:\hbstudio-wt\coord\notes\zed-reference.md` (특히 1장, 3.4절, 7장 C1~C16, 8장)
- 초안: `D:\hbstudio-wt\coord\notes\zed-docs-draft\adr-0009-zed-as-reference.md`, `ux-additions.md`, `settings-rule-change.md`
- 고칠 문서의 지금 내용: `docs\spec\ux.md`, `docs\architecture\quality-rules.md` 2·3장, `docs\spec\requirements.md` 1.10과 3장, `docs\process\reviewer.md` 4절, `docs\adr\README.md`

## 제약

### 수정 가능 경로
- docs/adr/0009-zed-as-reference.md
- docs/adr/README.md
- docs/spec/ux.md
- docs/spec/requirements.md
- docs/architecture/quality-rules.md
- docs/process/reviewer.md

### 이번에 허용하는 보호 경로
- docs/adr/0009-zed-as-reference.md (새 ADR)
- docs/adr/README.md (색인에 한 줄)
- docs/spec/ux.md (참고서 7장 C5, C6, C7, C8, C9, C15)
- docs/spec/requirements.md (C4의 문장)
- docs/architecture/quality-rules.md (C3, C9, C13, C14, C16)
- docs/process/reviewer.md (C12의 한 줄)

### 접점
- 쓰는 접점: 없음 | 제안할 접점: 없음

### 승인된 의존성 변경
- 없음

### 범위 밖
- `docs\plan.md`, `docs\adr\0001`~`0008`, `docs\01`~`05`. 고치지 않는다. 바뀐 것은 ADR 0009가 기록한다.
- `AGENTS.md`, `CLAUDE.md`, `docs\process\manager.md`, `herdr.md`, `workflow.md`, `setup.md`. 매니저가 고친다(C1은 매니저가 병합 때 한다).
- 코드, 매니페스트, `tools\`, `ops\`.

### 그 밖의 제약
- 내용의 원천은 참고서와 초안이다. 새 사실을 지어내 더하지 않는다. 초안과 참고서가 어긋나면 참고서가 맞고, 그 사실을 보고서에 적는다.
- 참고서가 "미확인", "확인 필요"로 둔 것은 문서에서도 그렇게 둔다.
- 라이선스 경계를 그대로 옮긴다: 모양, 구성, 동작은 Zed를 따르고 코드는 직접 쓴다. GPL인 Zed 크레이트의 코드는 가져오지 않는다. 코드를 가져올지는 사용자에게 여쭌 상태이고 답이 오기 전의 전제는 이것이다.
- 한국어로 쓴다. 문서의 기존 문체와 형식(표, 절 번호, ID)을 따른다. 소스 줄바꿈은 LF다.

### 매니저 결정 (참고서 7장의 M과 8장의 Q 가운데 지금 정한 것)
- Q1: 설정을 넷에서 일곱으로 늘린다. 테마 모드(system/light/dark, 기본 system), UI 글꼴 크기(기본 16), 내용 글꼴 크기(기본 15). 테마는 One Dark와 One Light 한 쌍뿐이다. 사용자 지시("설정은 필요한 부분을 가져간다")에 따른 것이고 사용자가 달리 말하면 고친다.
- Q4: M5에서는 대화 기록을 두지 않는다. 창을 닫으면 대화가 끝난다.
- M2: 변경 검토의 "추가" 표시에는 Zed의 `created` 색을 써도 된다. PASS 같은 결과 상태는 색만으로 구분하지 않고 항상 아이콘과 문구를 함께 쓴다는 것을 같은 자리에 적는다.
- M3: 권한 요청의 "항상 허용/항상 거절"은 이유와 함께 비활성으로 둔다(초안대로).
- M4: 설정값이 잘못됐으면 문서에 적힌 기본값으로 그리고 오류를 계속 보인다. 이것을 FB 규칙의 예외로 적는다.
- M1(에이전트 경로가 어댑터인지 CLI인지)과 Q2(에이전트가 사용자 MCP 서버를 물려받는 문제), Q3(Zed 코드)은 아직 정해지지 않았다. "미정"으로 적고 참고서의 해당 절을 가리킨다.

## 수용 기준

1. `docs\adr\0009-zed-as-reference.md`가 있다. `docs\adr\README.md`의 형식을 따르고 색인에 올라 있다. 담는 것: 사용자 지시의 원문, Zed를 기준으로 삼는 범위(appearance, 설정, AI 대화)와 따르지 않는 것(에디터 기능), 라이선스 경계, 계획 5.5와 ADR 0005·0006에서 바뀌는 것, 위 매니저 결정, 아직 정해지지 않은 것.
2. 참고서 7장의 C3~C9, C12~C16 각각이 해당 문서에 반영돼 있다. 보고서에 C 번호마다 고친 파일과 절을 표로 적는다. 반영하지 않은 것이 있으면 이유를 적는다.
3. 반영한 뒤 문서들 사이에 "설정은 넷"과 "설정은 일곱", "테마 설정을 두지 않는다"와 "테마 모드를 둔다"처럼 서로 어긋나는 문장이 남아 있지 않다. 고칠 수 없는 문서(`plan.md`, ADR 0005·0006, `AGENTS.md`)에 남는 옛 문장은 보고서에 목록으로 적는다.
4. One Dark와 One Light의 토큰 값 표가 `ux.md`에 있고 참고서 2.2절의 값과 같다. 값의 출처와 라이선스(MIT, 저작권자)가 적혀 있다.
5. `plan.md`, ADR 0001~0008, 문서 01~05는 바뀌지 않았다.
6. gate가 통과한다.

## 추측 금지

- Zed에 관한 사실은 참고서에 있는 것만 쓴다. 참고서에 없는 Zed의 수치나 동작을 기억으로 채우지 않는다.
- hilbench와 무관한 작업이다.

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T010-zed-docs\report-r1.md (형식: docs\process\workflow.md 5.2)
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T010-zed-docs\brief.md`
- 창의 마지막 줄: `REPORT T010 r1 <커밋> gate=PASS|FAIL`
