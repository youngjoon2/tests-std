# T082 r4 수정 전달
- task: T082-script-model | round: 4 | based_on: review-r3.md
- 리뷰: reviewer-hbstudio-2 | 리뷰 깊이: 가벼운
- rebase: 필요 없음(리뷰 때 main 79e035f와 충돌 없음. 매니저가 보낼 때 main이 움직였으면 매니저가 이 줄을 고친다)

## 반드시 고칠 결함

review-r3.md의 F1을 그대로 옮긴다.

**F1 [주요] 계획이 없어질 때 공유 선택의 진행 중 위치 조회·선택 검사를 멈추는 것을 시험이 보지 않는다.** fix-r3 결정 2("빈 문서나 낡은 계획을 현재 계획처럼 보이지 않는다")와 접점 2 문서 §15("오류 때는 해당 문서의 진행 중 위치 조회·선택 검사를 중단하고 마지막 선택과 검사 당시 stamp만 유지한다(`suspend_document`)").

- 실패 방식
  - `crates/hbs_project/src/authoring/service.rs`의 publish에서 `Err(_) => selection.suspend_document(self.snapshot.stamp.document_id(), cx)`를 빼도 모든 시험이 통과한다.
  - 그 상태에서는 다음이 일어난다.
    1. 형식 문서의 유효 계획 위에서 위치 이동(`SelectionModel::navigate`)을 요청한다.
    2. 그 조회가 백그라운드에서 끝나기 전에, 원천 편집으로 진단이 생겨 계획이 `Err`가 된다.
    3. 계획이 `Err`이면 `refresh`가 불리지 않으므로 navigation의 `current_stamp`는 옛 stamp로 남는다.
    4. 조회가 끝나면 `finish_navigation`이 `Current`로 보고, 옛 계획의 행을 `Presence::Present`로 공유 선택에 넣는다.
  - 지금 원천에는 계획이 없는데, 공유 선택은 옛 계획에서 찾은 행을 "있음"으로 가리키게 된다. 진행 중이던 선택 검사도 같은 길로 옛 문서의 결과를 게시한다.
- 지금 시험이 잡지 못하는 이유
  - 공유 선택을 쓰는 시험은 유효 계획 사이의 이동만 본다.
  - 계획이 `Err`가 되는 동안 진행 중인 위치 조회·선택 검사가 있는 경우를 만드는 시험이 없다.

## 후속 후보

없음.

## 기각하거나 보류한 것과 이유

- 기각: 없음.
- 리뷰 깊이: 가벼운(시험을 더하는 회차다. 고친 결함마다 변이 하나).

## 범위

위 결함만 고친다. 그 밖의 변경은 하지 않는다. 수정 가능 경로와 보호 경로는 지시서와 fix-r2·fix-r3 그대로다.

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T082-script-model\report-r4.md(형식은 r3와 같다)
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T082-script-model\brief.md -ChangeBase bb939e11f62a2dff082be0e66c18fb477638aba2`
- 창의 마지막 줄: `REPORT T082 r4 <커밋> gate=PASS|FAIL`
- 리뷰는 reviewer-hbstudio-2다.
- 빌드: gate는 `tools\gate.ps1` 그대로(`-j 2`), gate 밖에서 직접 돌리는 cargo도 `-j 2`다.
