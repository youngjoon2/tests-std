# S1-G5 단계 전체 검토의 수정 (G 차선: hbs_workspace, hbs_ui)
- package: S1-G5 | 단계: 1 | 물결: 단계 끝(수정) | 차선: G

## 문제

1단계 단계 전체 검토(`D:\hbstudio-wt\coord\packages\S1-R\review.md`)가 아래 결함을 찾았고 주도 세션이 받아들였다(`S1-R\decisions.md`). 결함의 글은 `review.md`에 있는 그대로다.

- **tests-1** `hbs_workspace`에서 저장의 "디스크에서 바뀜" 보호(`hbs_workspace.md` 3.7절, GD-14)를 보는 시험이 하나뿐이고, 디스크의 파일이 아는 바이트 뒤에 덧붙은 경우를 잡지 못한다. 데이터 손실을 막는 장치다.
- **arch-2** `hbs_ui` 편집기의 보기 영역이 0이면 prepaint가 매 프레임 다시 그림을 청해, 바뀐 것이 없어도 창이 계속 다시 그려진다.
- **private-1** `hbs_ui`의 `examples\gallery\editor.rs`와 `tests\editor\*.rs`의 머리에 출처 줄(LC-3)이 없다.
- **arch-4** `hbs_ui`의 이유 없는 `allow` 속성.

## 목표

- 디스크의 파일이 아는 바이트 뒤에 바이트가 더 붙은 경우, 같은 길이로 다른 경우, 짧아진 경우 각각에서 저장이 `ChangedOnDisk`이고 파일이 그대로라는 시험이 있다. 검토가 든 변이(비교에서 `+ 1`을 뺌, 앞부분만 견줌)가 시험을 깬다.
- 보기 영역이 0인 편집기는 바뀐 것(배치, 글, 상태)이 올 때까지 새 프레임을 청하지 않는다. 이를 보는 창 없는 시험이 있다.
- 위 파일들의 머리에 다른 견본 쪽과 같은 꼴의 출처 줄이 있다.
- `hbs_ui`의 이유 없는 `allow`마다 `reason =`.

## 필독

- `review.md`의 위 지적과 검증, `S1-R\decisions.md`.
- `docs\interfaces\hbs_workspace.md`(저장), `hbs_ui.md`(편집기의 그리기), `crates\hbs_ui\NOTICE.md`, `docs\architecture\quality-rules.md`의 LC-3, LN-4.
- `AGENTS.md` 11, 12절.

## 계약과 접점

- 공개 표면, 계약 문서, fixture는 바꾸지 않는다. 의존성 변경은 없다.

## 범위 밖

- 다른 크레이트.

## 수용 기준

1. 위 목표마다 시험(출처 줄과 `reason`은 grep으로 보인다)이 있고, 그 시험이 잡는 변이를 보고서에 이름 붙인다.
2. 기존 시험이 모두 통과한다. 핵심 gate가 통과한다.

## 보고

- 파일: D:\hbstudio-wt\coord\packages\S1-G5\report.md. 파일 쓰기가 막히면 같은 내용을 마지막 메시지에 넣는다.
