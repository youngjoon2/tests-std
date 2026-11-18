# T104 r1 리뷰
- task: T104-problems-panel | round: 1 | reviewed_commit: 63310188aeb3951a4b4d6ca75094995f1a3bb607
- main_at_review: c99e3d56d5db274b2c2f9d9492c7a4a30787f65d | merge_tree: aff8bd9f38d23004beacf35a7272e45247b5ea50 | conflict: 없음
- gate_on_merge: PASS | verdict: 수정 필요
- reviewer: reviewer-hbstudio-2 (review worktree `D:\hbstudio-wt\review-2`). 리뷰 깊이: 전체. 지시서의 리뷰어가 나라서 보고를 보고 스스로 시작했다(16:18, START 보냄). 초안은 reviewer-hbstudio-1이 썼다.

## 수행한 검증

1. **시작 전 확인**(`reviewer.md`, Instruction-Rev 13)
   - 16:18:37에 여유 commit 11.5 GiB였다.
   - 다른 리뷰 빌드는 0개, 다른 cargo 빌드도 0개였다.
   - review worktree는 깨끗했다.
2. **시험 병합**
   - 병합할 때의 main은 c99e3d5다(T100·T103 병합 뒤). 매니저가 재게이트를 요청한 main과 같다. 시작 직전에 T103이 병합되어, 이 gate가 그 main 위에서 돌았다.
   - `merge --no-ff --no-edit 6331018`. 충돌은 없다. 시험 병합 커밋은 `80d9466`, 트리는 `aff8bd9f`다.
3. **gate**
   - main의 `tools\gate.ps1`을 그대로 돌렸다(`-Tree` review-2, `-ChangeBase c99e3d5`, 그 안의 `-j 2`). env 출력에 `cpus=14,15`가 있다.
   - 결과: PASS, exit 0
     - 워크스페이스 모듈 22개
     - Paths 12개 승인
     - 통과한 시험 1294개
     - 16:18:38~16:28:14, 최소 여유 commit 6.6 GiB
   - 끝난 뒤 남은 프로세스는 0개다.
4. **두 실행 맥락**: 시험이 시험 폴더에 CSV를 쓰고 연다.

   | 맥락 | 권한 | `hbs_view_problems` 단위 / 견본 |
   |---|---|---|
   | PowerShell 도구 직접(gate) | SeBackupPrivilege·SeRestorePrivilege Disabled | ok |
   | Git Bash에서 띄운 `powershell.exe` | 두 권한 사용 | 16 / 1 ok(16:40:59~16:41:49) |

5. **바뀐 경로**: 12개(+2717, 모두 더하기)
   - 새 패키지 `hbs_view_problems`: `Cargo.toml`, `NOTICE.md`, `README.md`, `assets\shield.svg`, `src\{lib,panel,presentation,tests}.rs`, `examples\problems.rs`·`examples\support\mod.rs`
   - 작업공간 `Cargo.toml`의 members 한 줄, lock의 새 패키지 항목
6. **의존(R4, 지시서의 승인 목록)**
   - 일반 의존: `gpui`, `hbs_ui`, `hbs_project`, `hbs_doc`, `hbs_plan`, `hbs_catalog`
   - dev 의존: gpui `test-support`, `gpui_platform`, `futures` =0.3.34(기능 셋)
   - 승인 목록과 같다. 다른 뷰나 IO 계층이 없다. 새 외부 패키지는 없다.
   - `hbs_project`·`hbs_ui`·`hbs_shell`·`hbstudio`는 바뀌지 않았다(결정 1).

## 지시서의 결정(골라 본 것)

- **결정 2**
  - 생성 함수는 `Workspace`와 모양 객체만 받는다. 검사 서비스는 보이는 문서의 프로젝트의 `Project::run()`에서 얻는다.
  - 실행 서비스가 없으면 "사용 불가(실행 서비스가 열리지 않음)"이고, 실행 서비스를 열지 않는다.
  - 견본용 `for_fixture`는 명시적 진입이고, 가짜 자료로 표시되며, 대체 경로로 쓰이지 않는다.
- **결정 3**: 보이는 CSV를 `track`하고, 닫히거나 프로젝트가 바뀌면 `untrack`한다(변이 V3이 잡힘).
- **결정 4**
  - Studio 검사 칸에 "hilbench의 판단이 아님"이 있다.
  - hilbench 칸에는 `limitation()`, `input_notice()`, 경로의 `limitation()`, "연동 미검증"이 결과마다 있다.
  - 잘림 셋이 다른 문구다. NotTruncated는 "완전함을 보장하지 않음"이다.
  - 결과 불명과 응답 갈래가 따로다.
  - 빈 목록은 "표시할 항목 없음(검사 통과를 뜻하지 않음)"이다.
- **결정 6: 저장 후 검사**
  - `Save` receipt가 `Saved(Ok)`이고, 같은 문서의 같은 Editor가 아직 보이고, 같은 서비스일 때만 `request`를 한 번 부른다.
  - 실패·충돌·바뀐 문서면 검사를 요청하지 않고 이유를 보인다.
- **결정 7: 행으로 보내기**
  - 결과가 지금 것(같은 `Arc`, 같은 stamp, `current_links` 있음)일 때만 보낸다.
  - 모호는 후보를 보이고, 고를 때만 보낸다.
  - Studio의 Row는 결과의 Editor가 지금 것일 때만 보낸다.
  - DifferentBytes면 "지금 문서와 다름: 검사 당시 행만"이다.
  - 행 대상은 모델이 바이트가 같을 때만 지금 행 ID를 주므로(`LinkSource::row`의 `current_row`), 뷰의 `SameBytes` 검사가 없어도 보내지 않는다.

## 변이 시험

`cargo test -p hbs_view_problems -j 2 --target-dir <review-2>\target --locked --offline --no-fail-fast`를 한 번에 하나씩 돌렸다(`cpus=14,15`, 16:28:36~16:40:06. 시작 전 같은 확인을 다시 했다: 여유 commit 10.0~12.0 GiB, 다른 리뷰 빌드 0개, 다른 cargo 빌드 0~1개). 매번 `git checkout`으로 되돌렸고, 남은 프로세스는 0개다. 실패 시험이 남긴 `t104-problems-*` 폴더 4개는 지웠다.

| 변이 | 바꾼 것 | 결과 |
|---|---|---|
| V1 | 행 대상의 선택에서 `SameBytes` 조건을 뺌 | 살아남음. 같은 뜻의 변이다(모델이 DifferentBytes에서 `current_row`를 주지 않음) |
| V2 | 저장이 실패·충돌해도 검사를 요청함 | 잡힘: `save_conflict_does_not_send_and_shows_original_cause` |
| V3 | 닫힌 문서를 `untrack`하지 않음 | 잡힘: `workspace_switch_close_and_project_replacement_release_tracking` |
| V4 | NotTruncated를 "잘림 없음"으로만 보임 | 잡힘: `all_response_branches_and_original_payloads_remain_distinct` |
| V5 | Studio의 Row를 다른 Editor의 결과로도 보냄 | 잡힘: `studio_applies_undetermined_counts_and_reload_guard` |
| V6 | 슬롯까지인 결과의 선택에서 `SameBytes` 조건을 뺌 | **살아남음**(F1) |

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

- 근거: 지시서 결정 7. DifferentBytes면 "지금 문서와 다름: 검사 당시 행만"이고, 보내지 않는다. 지금 문서에서 TC#·Sequence로 다시 찾지 않는다(숨은 다시 잇기, FB-4). `AGENTS.md` 9절도 근거다.
- 행 대상과 달리 슬롯 대상(`SlotKey { tc, sequence }`)은 모델이 바이트로 거르지 않는다. 그래서 이 조건이 유일한 막음이다. `ready`는 `current_links`가 있으면 참이고, 편집 뒤에도 DifferentBytes 연결과 함께 참이 될 수 있다.
- 시험
  - DifferentBytes를 보는 시험(`edits_reload_and_stale_clicks_never_relookup_current_rows`)은 슬롯까지인 오류가 없는 결과(`MIXED`)를 쓴다.
  - 슬롯 선택을 보는 시험(641~656행)은 바이트가 같은 상태다.
- 실패 방식: 변이 V6(이 조건에서 `SameBytes`를 뺌)에서 모든 시험이 통과했다. 이 조건이 깨지면, 검사 뒤 문서를 고친 상태에서 "슬롯까지" 오류를 고를 때 검사 당시의 TC#·Sequence로 지금 문서의 슬롯을 고르게 된다. 결정 7이 금한 숨은 다시 잇기인데, 시험이 잡지 못한다.
