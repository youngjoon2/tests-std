# T070 `hbs_doc`의 revision을 사람이 읽는 글자로 (접점 1에 더하기)
- task: T070-revision-display | assignee: dev-a | worktree: D:\hbstudio-wt\dev-a
- branch: task/T070-revision-display | base: main@73713b63fe575090ac196b953541717c3ab2b416 | Instruction-Rev: 10

## 문제

`docs\spec\ux.md` 3절(신선도)은 낡은 결과에 "어느 revision인지 함께 적는다"고 한다. 그런데 `hbs_doc`의 revision은 공개 표면에서 사람이 읽을 글자로 꺼낼 길이 없다. 그래서 다이어그램 뷰가 Debug 형식을 화면에 내보냈다(T069 보고서 `D:\hbstudio-wt\coord\tasks\T069-diagram-minors\report-r1.md`의 "지시서와 다른 점, 남은 것").

## 목표

화면과 문구가 쓸 revision의 표시 글자를 접점 1(`hbs_doc`)의 공개 표면으로 낸다. 방법은 네가 정한다.

## 필독

- T069 보고서의 위 절
- `docs\interfaces\hbs_doc.md`(접점 1), `docs\interfaces\hbs_project.md` 9.6절(revision의 공개 직렬화·복원이 없다는 설명)
- `docs\spec\ux.md` 3절의 신선도 줄

## 제약

### 수정 가능 경로
- crates/hbs_doc/**
- docs/interfaces/hbs_doc.md
- docs/interfaces/hbs_project.md

### 이번에 허용하는 보호 경로
- docs/interfaces/hbs_doc.md
- docs/interfaces/hbs_project.md

### 승인된 의존성 변경
- 없음. 매니페스트와 `Cargo.lock`은 바뀌지 않는다.

### 그 밖의 제약
- 표시만 더한다. 글자에서 revision을 되살리는 길(해석, 복원, 직렬화)은 만들지 않는다. revision의 같음과 낡음 판정은 그대로다.
- 다른 모듈의 코드는 바꾸지 않는다. 뷰가 쓰는 것은 다음 작업이다. `hbs_project` 설명 문서의 9.6절이 이 변경과 어긋나면 그 문장만 고친다.
- gate와 시험은 PowerShell에서 직접 돌린다. cargo는 자기 worktree 안에서 한 번에 하나만, `-j 4`로 돌린다.

## 수용 기준

1. `hbs_doc`의 공개 표면만으로 revision의 표시 글자를 얻는다. 같은 revision은 같은 글자, 다른 revision은 다른 글자다. 그것을 단정하는 시험이 있다.
2. 표시 글자는 사람이 읽는 꼴이다(타입 이름이나 Debug 꼴이 아니다). 그 성질을 단정하는 시험이 있다.
3. 글자에서 revision을 만드는 공개 길이 없다.
4. 접점 1 설명 문서에 표시의 약속이 있다: 무엇이 같고 무엇이 다른지, 그리고 보장하지 않는 것(예: 다른 문서 사이, 다른 실행 사이).
5. gate가 통과한다.

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T070-revision-display\report-r1.md (형식: docs\process\workflow.md 5.2)
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T070-revision-display\brief.md`
- 창의 마지막 줄: `REPORT T070 r1 <커밋> gate=PASS|FAIL`
- 리뷰는 reviewer-hbstudio-2다.