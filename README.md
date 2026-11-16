# coord — hbstudio 조율 파일

이 폴더는 `coord` 브랜치의 worktree다. 제품 이력(`main`)과 분리되어 있고 병합하지 않는다. 진행 상태의 원본이 여기와 git에 있으므로, 어느 세션이 초기화되어도 이 폴더만 읽으면 이어받을 수 있다.

절차와 파일 형식은 `main`의 `docs/process/workflow.md`에 있다. 이 파일은 요약이다.

## 배치

```
BOARD.md                        보드. 매니저만 쓴다
tasks\T###-이름\brief.md        지시서. 매니저
tasks\T###-이름\report-rN.md    보고서. 담당 개발자
tasks\T###-이름\review-rN.md    리뷰. 리뷰어
tasks\T###-이름\fix-rN.md       수정 전달. 매니저
```

## 규칙

- 파일마다 쓰는 세션이 하나뿐이다.
- 넘긴 파일은 고치지 않는다. 바뀌면 번호가 다음인 새 파일을 만든다.
- 커밋은 매니저만 한다.
- 보드는 파생물이다. `tasks\`와 git 상태가 보드와 다르면 그쪽이 맞다.
