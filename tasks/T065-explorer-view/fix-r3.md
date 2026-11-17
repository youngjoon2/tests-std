# T065 r3 수정 전달
- task: T065-explorer-view | round: 3 | based_on: review-r1.md
- rebase: 필요 없음. r2 커밋(`f6189deafa4a33fd3a48a1e79eb4a2c9efcb98dd`)은 main 80549f9 위에서도 충돌 없이 시험 병합된다(`review-r1-regate.md`). 브랜치 위에 이어서 커밋한다.

리뷰는 reviewer-hbstudio-3이다. 리뷰 깊이는 가벼운이다(매니저 결정. 리뷰어의 제안대로: 한 모듈 안의 고침과 시험이고 공개 접점이 바뀌지 않는다. 고친 결함마다 변이 하나를 한다).

## 반드시 고칠 결함

`review-r1.md`에서 그대로 옮긴다.

> F1 [주요] `crates/hbs_view_explorer/src/view.rs`의 `cancel_confirmation`, `close_document`, `sync_confirmation`.
>    어긴 요구: 매니저 결정 1(폴더 바꾸기의 순서: 읽기 → 확인 → 바꾸기, 취소는 사용자의 취소), "그 밖의 제약"의 "숨은 상태와 fallback이 없다", `reviewer.md` 4절 3(결과를 버리는 곳).
>    실패 방식: 폴더 바꾸기와 문서 닫기의 두 확인이 서로를 말없이 지운다.
>    - (가) 폴더 바꾸기를 요청해 목록을 읽는 중(또는 확인을 기다리는 중)에 열린 문서 하나를 닫으면, 그 요청이 사라진다. 프로젝트는 그대로이고, 확인도 오류도 남지 않는다. 깨끗한 문서를 닫아도 같다.
>      - 재현: 폴더 A를 열고 깨끗한 문서 하나를 연다. 폴더 B로 `prepare_folder`를 보내되 실행기를 돌리지 않아 읽기가 끝나지 않은 상태로 둔다. 그 상태에서 열린 문서 목록의 그 문서를 골라 닫는다. 그 뒤 실행기를 끝까지 돌린다. 기대는 B, 관찰은 A
>      - 원인 자리: `close_document`가 `cancel_confirmation`을 부르고, `cancel_confirmation`은 늘 `Workspace::cancel_folder_change`를 부른다. 문서 닫기 확인의 "취소" 단추도 같은 함수라, 그것을 눌러도 진행 중인 폴더 요청이 사라진다.
>    - (나) 폴더 바꾸기 확인(미저장 목록)이 떠 있는 동안 열린 문서 목록에서 미저장 문서를 닫으려 하면, 닫기 확인이 만들어졌다가 `sync_confirmation`에서 바로 지워진다. 그 닫기 요청은 아무 문구 없이 사라진다.
>    - 기대: 한 조작이 다른 조작의 요청을 말없이 없애지 않는다. 막아야 하면 그 이유가 보인다.

> F2 [주요] `crates/hbs_view_explorer/src/tests.rs`. 어긴 요구: 수용 기준 9("…저장 중이면 닫히지 않는다"), TS-1.
>    실패 방식: 저장 중인 문서를 닫는 조작을 시험하는 곳이 없다.
>    - `close_selected`와 `confirm`의 저장 중 분기 둘을 지워도 탐색 시험 15개가 모두 통과한다.
>    - 이 분기가 지켜 주는 것: 저장 도중에 문서 엔터티를 놓지 않는 것(결정 1·3, ER-7). 회귀가 나도 gate가 잡지 못한다.

## 기각하거나 보류한 것과 이유

- 기각: 없음.
- 보류: F3(경미)는 후속 후보다. "지시서의 문제"(원문 뷰의 확정하지 않은 줄 편집이 폴더 바꾸기·문서 닫기에서 말없이 사라진다)는 T073(창을 닫을 때의 미저장 확인, 진행 중)이 만드는 "확정하지 않은 편집" 표면이 main에 들어온 뒤, 그 표면을 탐색 뷰의 폴더 바꾸기·문서 닫기에 잇는 후속 작업으로 고친다. 이번 회차에는 넣지 않는다.

## 후속 후보(이번에 고치지 않는다)

- F3 [경미] `navigation.rs`: 위치 조회의 미확정 사유와 요청 줄이 Rust Debug 꼴(`Tc: …`, 따옴표와 escape)로 보인다(결정 6의 한국어 문구 표).
- `review-r1.md` "지시서의 문제": 원문 뷰의 확정하지 않은 줄 편집이 폴더 바꾸기·문서 닫기에서 말없이 사라진다. 창 닫기 확인 작업과 함께 정할 일이다.

## 범위

- 위 결함 둘만 고친다. 그 밖의 변경은 하지 않는다.
- 수정 가능 경로와 보호 경로는 지시서 그대로다.
- 고친 동작마다 그것이 깨지면 실패하는 시험을 둔다.
  - F1: 위 (가)와 (나)의 상황
  - F2: 저장 중인 문서를 닫으려는 조작. 목록의 닫기와 확인 단추 둘 다

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T065-explorer-view\report-r3.md (형식: docs\process\workflow.md 5.2)
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T065-explorer-view\brief.md -ChangeBase cd15706b1d50a79266cf9dd0a8e9e3da875e8115`(r2의 기준이다. 브랜치를 rebase하지 않으므로 이 값을 그대로 쓴다)
- 보고서에 결함마다 고친 것과 그것을 지키는 시험 이름을 적는다.
- 창의 마지막 줄: `REPORT T065 r3 <커밋> gate=PASS|FAIL`
