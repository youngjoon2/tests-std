# T004 r2 수정 전달
- task: T004-ime-input | round: 2 | based_on: review-r1.md
- rebase: 필요 없음

r1의 기술 검증은 모두 됐다(빌드 2개와 시험 23개 재현, 변경은 `spikes/ime` 안, 출처 표시 있음, gpui 근거가 소스와 일치). 실제 입력기 동작은 사용자가 점검표로 확인한다. 이 회차는 아래 결함 하나만 고친다.

## 반드시 고칠 결함

> F2 [경미] spikes/ime/src/input.rs:229-247(`finish_focus`의 `self.buffer.unmark()`와 주석 "unmark also handles no-result"), src/input_tests.rs:69-127(`finish_handoff_with_native_result`). 어긴 요구: quality-rules.md TS-1, 수용 기준 3("확정된 값에 조합 중 문자열이 … 빠지지 않음").
>
> 실패 방식: 포커스 이동 마무리의 로컬 확정(`self.buffer.unmark()`)을 지워도 23개 시험이 모두 통과한다. GPUI 시험이 비활성 프레임과 다음 프레임 사이에 RESULTSTR를 늘 손으로 넣기 때문이다.
>
> 보고서는 완료 요청의 결과가 위젯에 돌아오지 않는다고 했다(G4). 그러니 결과가 오지 않거나 늦게 오는 순서는 실제로 생길 수 있다. 그 순서에서 로컬 확정이 빠지면 다음 일이 생긴다.
> - 이전 입력창에 조합 표시가 남는다.
> - 확정 값에서 그 음절이 빠진다.
>
> 지금 코드는 확정하지만, 그것을 고정한 시험이 UI 경로에 없다. 모델 시험 `focus_transfer_commits_old_field_exactly_once_and_isolates_new_field`는 `unmark`를 직접 부르므로 이 경로를 대신하지 않는다.

## 기각하거나 보류한 것과 이유

- 리뷰의 F1(r1에서 글꼴 캡처에 창 목록 조회와 창 상태 읽기를 쓴 것)은 코드로 고칠 것이 아니다. 사용자에게 알렸고 공통 지침에 규칙을 넣었다. 이 회차부터 지킨다: **화면이나 창의 내용을 읽는 도구를 쓰지 않는다. 스크린샷, 창 목록, 창 상태 읽기가 모두 해당한다(computer-use의 것 포함). 자기 프로그램이 무엇을 그렸는지는 프로그램 안의 기록과 창 없는 시험으로 확인하고, 눈으로 봐야 하는 것은 "사용자 확인 필요"로 보고한다.**
- 창이 비활성화된 뒤 늦게 오는 확정 결과로 글자가 중복되는 반례는 사용자의 점검 결과를 본 뒤에 다룬다. 이번에는 손대지 않는다.

## 범위

- 위 F2만. 그 밖의 변경은 하지 않는다. 실행 파일을 띄울 필요가 없는 회차다.
- 수정 가능 경로와 제약은 지시서(`D:\hbstudio-wt\coord\tasks\T004-ime-input\brief.md`)와 같다.
- 브랜치는 r1과 같은 `task/T004-ime-input`이다. 보고한 커밋 `5d85ebdc34e96c3ba1a4f7ff3498f3ae5f1deb76` 위에 새 커밋으로 쌓는다.
- T007의 생성물이 worktree에 남아 있으면 이 브랜치의 변경에 넣지 않는다.

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T004-ime-input\report-r2.md (형식은 r1과 같다. 해당 없는 절은 "없음")
- 검증: `.\ops\env.ps1` 실행 뒤 `spikes\ime`에서 `cargo build --locked`, `cargo test --locked`.
- 창의 마지막 줄: `REPORT T004 r2 <커밋> gate=PASS|FAIL`
