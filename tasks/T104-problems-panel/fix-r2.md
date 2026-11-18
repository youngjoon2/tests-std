# T104 r2 수정 전달
- task: T104-problems-panel | round: 2 | based_on: review-r1.md (reviewed_commit 63310188aeb3951a4b4d6ca75094995f1a3bb607)
- 리뷰: reviewer-hbstudio-2 | 리뷰 깊이: 가벼운
- 지시서: `brief.md`(범위와 수용 기준 그대로)

## 결함

### F1 [주요] DifferentBytes일 때 "슬롯까지" 결과를 보내지 않는다는 것을 시험하지 않는다

- 위치: `crates\hbs_view_problems\src\presentation.rs` 466~476행

  ```rust
  if ready && links.source.current_state == CurrentDocument::SameBytes {
      Action::Select(SelectionTarget::Slot(*slot))
  } else {
      Action::None
  },
  ```

- 근거: 지시서 결정 7. DifferentBytes면 보내지 않고, 지금 문서에서 TC#·Sequence로 다시 찾지 않는다(FB-4). `AGENTS.md` 9절도 근거다.
- 슬롯 대상(`SlotKey`)은 모델이 바이트로 거르지 않아, 이 조건이 유일한 막음이다. `ready`는 편집 뒤에도 DifferentBytes 연결과 함께 참이 될 수 있다.
- 시험
  - DifferentBytes를 보는 시험(`edits_reload_and_stale_clicks_never_relookup_current_rows`)의 결과(`MIXED`)에는 슬롯까지인 오류가 없다.
  - 슬롯 선택 시험은 바이트가 같은 상태뿐이다.
- 실패 방식: 이 조건에서 `SameBytes`를 빼도 `hbs_view_problems`의 모든 시험이 통과했다(리뷰 r1 변이 V6). 그렇게 깨지면, 검사 뒤 문서를 고친 상태에서 "슬롯까지" 오류를 고를 때 지금 문서의 슬롯이 검사 당시 TC#·Sequence로 골라지는데, 시험이 잡지 못한다.

## 기각하거나 보류한 것과 이유

- 기각: 없음.
- 리뷰 깊이: 가벼운(리뷰어의 제안대로. 고친 결함마다 변이 하나).
- 배분: dev-a의 T102 r2 보고 뒤에 새 대화로 보낸다(16:57).
- rebase: 필요 없음. 브랜치 `task/T104-problems-panel`의 r1 커밋(63310188aeb3951a4b4d6ca75094995f1a3bb607)에 이어서 커밋한다. 리뷰 때 main c99e3d5와 충돌이 없었고, 보낼 때 main은 c99e3d5이다.

## 범위

F1만 고친다. 그 밖의 변경은 하지 않는다. 수정 가능 경로와 보호 경로는 지시서 그대로다.

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T104-problems-panel\report-r2.md(형식은 r1과 같다)
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T104-problems-panel\brief.md`
- 창의 마지막 줄: `REPORT T104 r2 <커밋> gate=PASS|FAIL`
- 빌드: gate는 `tools\gate.ps1` 그대로(`-j 2`), gate 밖에서 직접 돌리는 cargo도 `-j 2`다.
