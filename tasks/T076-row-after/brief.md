# T076 `hbs_doc`에 "이 행 바로 뒤" 삽입 위치 (접점 1에 더하기)
- task: T076-row-after | assignee: dev-a | worktree: D:\hbstudio-wt\dev-a
- branch: task/T076-row-after | base: main@935c6c9d358f2622237ccdc0ed289f63efb0e941 | Instruction-Rev: 12
- 리뷰: reviewer-hbstudio-2 | 리뷰 깊이: 전체

## 문제

T075(M2-B 모델의 슬롯 명령)가 막혔다(`D:\hbstudio-wt\coord\tasks\T075-slot-edits\report-r1.md`의 B1).
- 슬롯 명령은 "슬롯의 마지막 행 다음", 행 복제의 "바로 뒤", 슬롯·TC 복제의 "마지막 행 다음"에 행을 넣어야 한다.
- 그런데 접점 1의 삽입 위치는 "어떤 행 앞"과 "파일 끝"뿐이다. 주석과 빈 줄에는 행 ID가 없다.
- 그래서 마지막 행 뒤에 주석이나 빈 줄이 있으면, 그 행 바로 뒤에 넣을 길이 없다. "다음 행 앞"을 쓰면 다음 슬롯 위의 주석 아래로 들어간다.

## 목표

접점 1(`hbs_doc`)의 편집에 "주어진 행 바로 뒤"에 행을 넣는 위치를 더한다. 새 행의 바이트는 그 행의 줄 끝 바로 뒤에서 시작한다. 그 행 뒤의 주석과 빈 줄은 새 행 아래에 그대로 남는다. 방법은 네가 정한다.

## 필독

- T075 보고서의 B1(재현 입력 포함)
- `docs\interfaces\hbs_doc.md`(접점 1. 편집, 위치, 줄바꿈 규칙, undo)
- `AGENTS.md` 4절 규칙 5(원문 단일 원천, 편집 국소성), 9절(속성 시험)

## 제약

### 수정 가능 경로
- crates/hbs_doc/**
- docs/interfaces/hbs_doc.md

### 이번에 허용하는 보호 경로
- docs/interfaces/hbs_doc.md

### 승인된 의존성 변경
- 없음. 매니페스트와 `Cargo.lock`은 바뀌지 않는다.

### 그 밖의 제약
- 더하기만 한다. 기존 위치의 뜻과 기존 공개 서명은 그대로다.
- 넣는 행 밖의 바이트는 바꾸지 않는다. 바로 앞 행이 줄바꿈 없이 파일 끝에 있으면 줄바꿈이 하나 필요하다. 그 경우 무엇을 어디에 쓰는지 설명 문서에 적고 시험으로 고정한다. 앞 행의 바이트 자체는 바꾸지 않는다.
- 새 행의 줄바꿈 종류는 접점 1의 기존 삽입 규칙을 따른다. 새 규칙을 만들지 않는다(다수결 금지).
- 다른 모듈은 바꾸지 않는다. T075의 사용은 다음 작업이다.
- gate와 시험은 PowerShell에서 직접 돌린다. cargo는 자기 worktree 안에서 한 번에 하나만, `-j 2`로 돌린다(이 PC에서 다른 큰 프로그램이 돌고 있어 메모리를 아낀다).

## 수용 기준

1. 접점 1의 공개 표면만으로 "행 X 바로 뒤"에 행을 넣을 수 있다.
2. T075 B1의 재현 입력에서 새 행이 X 바로 뒤에 들어가고, 뒤따르던 주석과 빈 줄이 새 행 아래에 그대로 있다. 그것을 단정하는 시험이 있다.
3. 경우마다 시험이 있다: X 뒤에 주석·빈 줄이 있음, X가 파일의 마지막 행(줄바꿈 있음, 없음), BOM, CRLF·LF·섞임.
4. 속성 시험: 임의 입력에서 이 위치로 넣으면 넣은 행 밖의 바이트가 그대로다. 되돌리면 원래 바이트와 같다.
5. 설명 문서에 새 위치의 약속과 보장하지 않는 것이 있다(행 ID가 없는 줄의 소속을 정하지 않는다 등).
6. gate가 통과한다.

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T076-row-after\report-r1.md (형식: docs\process\workflow.md 5.2)
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T076-row-after\brief.md`
- 창의 마지막 줄: `REPORT T076 r1 <커밋> gate=PASS|FAIL`
- 리뷰는 reviewer-hbstudio-2다(전체).