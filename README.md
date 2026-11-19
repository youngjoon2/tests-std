# coord — hbstudio 조율 파일

이 폴더는 `coord` 가지의 worktree다. 제품 이력(`main`)과 분리되어 있고 병합하지 않는다. 진행 상태의 원본이 여기와 git에 있으므로, 세션이 초기화되어도 이 폴더와 `main`의 문서만 읽으면 이어받을 수 있다.

절차와 파일 형식은 `main`의 `docs/process/workflow.md`(꾸러미)와 `docs/process/lead.md`(주도 세션)에 있다. 이 파일은 요약이다.

## 배치

```
BOARD.md                     보드. 주도 세션
packages\<id>\brief.md       지시. 주도 세션
packages\<id>\scope.txt      범위 파일. 주도 세션. gate가 읽는다
packages\<id>\report.md      보고서. 구현 에이전트
packages\<id>\review.md      검토. 검토 에이전트
packages\<id>\fix.md         수정 전달. 주도 세션. 수정 회차에만 있다
notes\                       주도 세션의 메모. notes\redesign\에 피벗 때의 설계 원본이 있다
tasks\                       피벗(2026-11-19) 전의 작업 기록. 고치지 않는다
```

## 규칙

- 파일마다 쓰는 쪽이 하나뿐이다. 다른 쪽의 파일은 읽기만 한다.
- 커밋과 push는 주도 세션만 한다.
- 이 가지도 원격에 올라간다. 사용자 경로, 사용자 이름, 실제 장비 값을 적지 않는다.
- 보드는 파생물이다. 보드가 `packages\`나 git 상태와 다르면 그쪽이 맞다.
- 구현이 따르는 설계는 `main`의 `docs/design/`이다. `notes\redesign\`의 원본은 고치지 않는다.
