# T108 r1 리뷰
- task: T108-assembly-3 | round: 1 | reviewed_commit: 10f031a8a1c0cce42da664cd81884a3faac6936b
- main_at_review: 98efd49f8b5f55e7776a144a7052e171b5f6b6e4 | merge_tree: 53a2992f34d706b137fa96245d50ef5694cc9281 | conflict: 없음
- gate_on_merge: PASS(재게이트) | verdict: PASS
- reviewer: reviewer-hbstudio-2 (review worktree `D:\hbstudio-wt\review-2`). 리뷰 깊이: 전체. 매니저가 reviewer-hbstudio-3에게서 옮겨 맡겼다(reviewer-hbstudio-3의 gate가 메모리 부족으로 멈춤. 결정 기록 53의 꼴). reviewer-hbstudio-3의 메모는 보지 않고 새로 리뷰했다. 초안은 reviewer-hbstudio-1이 썼다.

## 수행한 검증

1. **시작 전 확인**(`reviewer.md`, Instruction-Rev 13)
   - 18:38:11에 여유 commit 12.1 GiB였다.
   - 다른 리뷰 빌드는 0개, 다른 cargo 빌드도 0개였다.
   - review worktree는 깨끗했다.
   - 커밋 10f031a는 브랜치 `task/T108-assembly-3`의 끝과 같다.
2. **첫 gate**(main 5562b1b 위)
   - `merge-tree`로 먼저 확인했다. 충돌은 없다(트리 `76e644ca`).
   - PASS: 모듈 22, Paths 10, 시험 1373개. 18:38:13~18:52:16.
   - 다른 빌드와 겹친 동안 최소 여유 commit은 3.4 GiB였다.
3. **최종 재게이트**(T107이 병합된 main 98efd49 위. 매니저 지시)
   - `merge --no-ff --no-edit 10f031a`. 충돌은 없다. 시험 병합 커밋은 `2079518`, 트리는 `53a2992f`다.
   - main의 `tools\gate.ps1`을 그대로 돌렸다(`-Tree` review-2, `-ChangeBase 98efd49`, 그 안의 `-j 2`). env 출력에 `cpus=14,15`가 있다.
   - 결과: PASS, exit 0
     - 워크스페이스 모듈 22개
     - Paths 10개 승인
     - 통과한 시험 1390개
     - 18:55:49~19:11:22
   - 시작 전 여유 commit은 11.7 GiB, 다른 cargo 빌드는 1개였다. 겹친 동안 최소 2.8 GiB였다.
   - 끝난 뒤 남은 프로세스는 0개다.
4. **두 실행 맥락**: 닫기 시험이 문서를 저장한다.

   | 맥락 | 권한 | `hbstudio` 단위 / `region_focus` |
   |---|---|---|
   | PowerShell 도구 직접(gate) | SeBackupPrivilege·SeRestorePrivilege Disabled | ok |
   | Git Bash에서 띄운 `powershell.exe` | 두 권한 사용 | 43 / 3 ok(최종 트리, 19:15:04~19:15:37) |

5. **바뀐 경로**: 10개(+850/−7)
   - `hbstudio`: `Cargo.toml`, README, `src\assembly.rs`, `src\close.rs`
   - 새 시험 `src\assembly_panel_tests.rs`·`src\close\slot_tests.rs`·`src\settings_window\tests.rs`
   - 고친 시험 `src\assembly_tests.rs`·`src\close\tests.rs`
   - lock
   - 매니페스트 변경은 `hbs_view_command`·`hbs_view_problems` 두 줄이고, lock은 그 연결뿐이다. 뷰·셸·키트·모델은 바뀌지 않았다(결정 1).

## 지시서의 결정

- **결정 2·3: 패널 등록**
  - "명령 설명"은 `Region::Right`에 등록한다. 그 창의 `Workspace`, `Studio`가 가진 지식 공급, 모양 객체를 넘긴다. 새 지식 공급을 만들지 않는다.
  - "검사"는 `Region::Bottom`에 등록한다. 실행 서비스를 열지 않는다. 그래서 hilbench 검사 목록은 "사용 불가(실행 서비스가 열리지 않음)"이다(시험 `registered_problems_paints_studio_revision_and_unavailable_hilbench_without_run`).
- **결정 4**: `hbs_view_settings::install_keymap(cx)`를 다른 키 등록과 함께, `install_text_input_keymap`보다 먼저(48행과 50행) 부른다. 실행 파일의 `settings_window::install_keymap`은 그대로다.
- **결정 5: 닫기 확인**
  - 슬롯 패널의 생성 콜백이 그 뷰를 `CloseGuard::set_slot`으로 넘긴다.
  - `CloseGuard`는 원문 뷰의 문서에 슬롯 뷰의 `uncommitted_documents()`를 겹치지 않게 더한다.
  - 안내 글은 "편집 중인 입력을 먼저 확정하거나 취소하고, 미리보기를 반영하거나 버리세요"로, 줄 표시는 "확정 전 입력·미반영 미리보기"로 두 뷰를 함께 덮게 고쳤다.
- **결정 6: 기존 시험**
  - `assembly_tests.rs`에서 바뀐 것은 가운데 탭 막대를 찾는 방법뿐이다. 진단 이름 대신 셸이 제출한 Center 영역 사각형을 쓴다. 아래 영역에도 탭 막대가 생겼기 때문이다. 단정은 그대로다.
  - `close\tests.rs`는 새 시험 모듈을 잇는 줄만 더했다.

## 변이 시험

`cargo test -p hbstudio -j 2 --target-dir <review-2>\target --locked --offline --no-fail-fast`를 한 번에 하나씩 돌렸다(최종 트리, `cpus=14,15`, 19:11:25~19:14:26. 시작 전 같은 확인을 다시 했다: 여유 commit 12.6 GiB, 다른 리뷰 빌드 0개, 다른 cargo 빌드 1개). 매번 `git checkout`으로 되돌렸고, 남은 프로세스는 0개다. 실패 시험이 남긴 시험 폴더(`t073-close-*` 5개, `t074-tests`의 8개)는 지웠다.

| 변이 | 바꾼 것 | 결과 |
|---|---|---|
| A1 | `CloseGuard::set_slot`이 슬롯 뷰를 두지 않음 | 잡힘: `slot_draft_discard_never_confirms_or_writes_input` 등 셋 |
| A2 | "검사" 패널을 가운데 영역에 등록 | 잡힘: `registered_problems_paints_studio_revision_and_unavailable_hilbench_without_run` 등 |
| A3 | 설정 창의 키 등록을 뺌 | 잡힘: `settings_registered_keys_are_suppressed_by_composition_after_product_startup` 등 셋 |

## 결함

없음.

## 관찰

1. 새 조립 시험이 `hbs_view_command\src\tests\paint.rs`를 `#[path]`로 가져온다. T090·T093 관찰과 같은 꼴의, 다른 패키지 시험 파일과의 결합이다.
2. gate 두 번 모두, 다른 세션의 빌드와 겹친 동안 여유 commit이 3 GiB 안팎까지 내려갔다(시작 조건은 지켰다).
