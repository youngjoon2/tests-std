# T085 명령 카드 캐시: 한도에서 밀어내기와 사용자의 다시 시도 (`hbs_project`. T084 리뷰 관찰 1·2)
- task: T085-kb-card-cache | assignee: dev-a | worktree: D:\hbstudio-wt\dev-a
- branch: task/T085-kb-card-cache | base: main@72c8e87bf73e8817619dcf188aa204f973195e9d | Instruction-Rev: 13
- 리뷰: reviewer-hbstudio-2 | 리뷰 깊이: 가벼운

## 문제

T084 리뷰(`D:\hbstudio-wt\coord\tasks\T084-kb-card\review-r1.md`)의 관찰 둘이다. 명령 설명 패널(M2-D)은 행 선택이 바뀔 때마다 카드를 묻는다.
1. 캐시 한도 8을 넘는 아홉 번째 새 명령은 CacheLimit로 거절된다. 지식을 다시 불러오기 전에는 그 명령의 카드를 볼 수 없다.
2. 실패한 조회도 캐시에 남는다. 일시적인 실패라도 같은 지식에서는 다시 묻지 않는다.

## 목표

1. 한도에 닿으면 가장 오래 쓰지 않은 항목을 밀어내고 새 요청을 받는다.
2. 실패한 카드는 사용자가 명시적으로 다시 시도하면 다시 조회한다. 저절로 다시 묻지 않는다.

방법은 네가 정한다.

## 필독

- T084의 지시서와 보고서, 리뷰의 관찰 1·2
- `docs\interfaces\hbs_project.md`의 명령 카드 조회 절

## 제약

### 수정 가능 경로
- crates/hbs_project/**
- docs/interfaces/hbs_project.md

### 이번에 허용하는 보호 경로
- docs/interfaces/hbs_project.md

### 승인된 의존성 변경
- 없음. 매니페스트와 `Cargo.lock`은 바뀌지 않는다.

### 그 밖의 제약
- 저절로 다시 묻지 않는다. 폴링, 시간 경과 뒤 재시도, 실패의 자동 반복이 없다. 다시 시도는 호출자의 명시적 요청 하나에 조회 하나다.
- 진행 중인 조회는 밀어내기로 끊지 않는다. 그 결과가 돌아왔을 때 이미 밀려난 항목이면 버리는지 넣는지를 정하고 문서에 적는다.
- 성공한 카드는 다시 시도의 대상이 아니다. 낡음(지식이 바뀜)의 규칙은 T084 그대로다.
- 한 실행 자리를 지식 공급과 나눠 쓰는 T084의 규칙, 대기는 마지막 하나라는 규칙은 그대로다.
- gate는 `tools\gate.ps1`을 그대로 돌린다(`-j 2`). gate 밖에서 직접 돌리는 cargo도 `-j 2`다.

## 수용 기준

1. 한도가 찬 뒤의 새 명령은 거절되지 않고, 가장 오래 쓰지 않은 항목이 밀려난다. 최근에 본 항목은 남는다. 시험이 있다.
2. 실패한 카드는 다시 시도 요청 하나에 조회 하나가 일어나고, 요청이 없으면 일어나지 않는다. 시험이 있다.
3. 진행 중 조회와 밀어내기가 겹치는 경우의 동작이 정해져 있고 시험이 있다.
4. 고친 규칙마다 변이 하나가 시험에 잡힌다.
5. 접점 2 설명 문서의 카드 조회 절이 새 규칙을 적는다.
6. gate가 통과한다.

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T085-kb-card-cache\report-r1.md (형식: docs\process\workflow.md 5.2)
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T085-kb-card-cache\brief.md`
- 창의 마지막 줄: `REPORT T085 r1 <커밋> gate=PASS|FAIL`