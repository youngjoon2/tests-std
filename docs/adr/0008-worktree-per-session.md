# ADR 0008: 세션마다 git worktree를 따로 쓰고 위치는 D:\hbstudio-wt다

제품 책임자 결정 8(D8)의 기록이다. 각 세션이 어느 폴더에서 일하는지, worktree가 왜 main 폴더 밖에 있는지 확인할 때 읽는다. 유지 담당은 매니저다. 승인된 ADR은 고치지 않고 새 ADR로 대체한다(`README.md`).

| 상태 | 결정자 | 날짜 | 출처 |
|---|---|---|---|
| 승인 | 제품 책임자 | 2026-11-16 | 계획서(2026-11-16 승인된 개발 계획) 2장 사용자 결정 8 |

## 배경

- 네 세션(매니저, 리뷰어, dev-a, dev-b)이 한 PC에서 한 저장소를 쓴다. Codex 두 세션이 동시에 구현하고 리뷰어가 따로 빌드한다. 쟁점은 세션 간 격리 방법이었다. 계획서는 채택된 안만 기록한다.
- 조사 자료에서(조사 workflow_and_core W3, C1a, C1b)
  - 두 에이전트가 같은 파일을 고치면 덮어쓰기가 난다. 병렬 세션마다 worktree를 하나씩 두는 것이 Claude Code 문서의 방식이다. worktree들은 `.git`을 공유한다.
  - target 폴더를 공유하면 동시 빌드가 Cargo의 잠금에서 서로를 기다린다(조사자의 사전 지식. 이번 조사에서 원출처를 재확인하지 않았다).
  - 이 PC의 Rust 기본 host는 GNU다. `rustup override`는 경로별 지정이고, 상위 폴더의 지정은 더 가까운 툴체인 파일에 밀린다.

## 결정

- 격리는 **세션별 git worktree**로 한다. 매니저가 herdr로 Codex 두 세션을 각자의 worktree에서 재시작한다.
- **위치 변경**: 제품 책임자에게 여쭐 때는 `D:\hbstudio\.worktrees\`라고 적었으나 `D:\hbstudio-wt\`로 바꾼다. Cargo는 상위 폴더의 설정을 합친다. worktree를 main 폴더 안에 두면 main의 빌드 설정이 worktree의 빌드에 섞인다. 형제 폴더로 빼면 섞이지 않는다.

| 경로 | 쓰는 세션 | 브랜치 |
|---|---|---|
| `D:\hbstudio` | manager-hbstudio | `main` |
| `D:\hbstudio-wt\dev-a` | dev-a (Codex, `w1:p2`) | `task/T###-slug` |
| `D:\hbstudio-wt\dev-b` | dev-b (Codex, `w1:p4`) | `task/T###-slug` |
| `D:\hbstudio-wt\review` | reviewer-hbstudio | 없음(detached, 시험 병합용) |
| `D:\hbstudio-wt\coord` | 전 세션이 읽고 씀. 커밋은 매니저 | `coord`(orphan, 조율 파일) |

## 근거

제품 책임자가 받아들인 권고다. 계획서에 적힌 이유는 위치 변경의 이유(Cargo의 상위 폴더 설정 병합)뿐이다.

## 결과

- **묶이는 것**
  - worktree마다 자기 `target\`을 쓴다. `D:\hbstudio`와 각 worktree 루트에 `rustup override set`으로 `1.98.1-x86_64-pc-windows-msvc`를 지정한다. 머신 기본값(GNU)은 건드리지 않는다.
  - 개발자는 자기 worktree와 자기 보고서 밖에 쓰지 않는다. 리뷰어는 review worktree에서 현재 main 위에 시험 병합해 gate를 돌린다.
  - 금지: `git stash`(worktree끼리 공유된다), gc/prune, 개발자의 push·fetch·worktree 조작. 커밋 훅이 worktree와 브랜치의 짝(main↔`main`, dev-*↔`task/*`, coord↔`coord`)을 강제한다.
  - 조율 파일은 `D:\hbstudio-wt\coord` 한 곳에만 둔다. 모든 세션이 같은 절대 경로를 읽고 쓰므로 worktree마다 낡은 사본이 생기지 않는다.
  - Codex 재시작은 한 창씩 한다. 이번 재시작은 계획 승인으로 승인되었다. 새 pane·탭은 만들지 않는다(ADR 0003).
- **위험**
  - override를 빠뜨리면 GNU로 조용히 빌드된다(순수 모듈은 틀린 툴체인에서도 통과한다). gate가 MSVC host를 먼저 확인하고, `ops\env.ps1`이 틀린 툴체인에서 실패한다.
  - worktree 3개의 동시 빌드가 느릴 수 있다. 스파이크 S4에서 측정하고, 지나치게 느리면 동시 빌드 수를 제한한다. 빌드 산출물도 worktree 수만큼 쌓인다. 산출물은 D:에 두고(여유 502GB), C:(여유 43GB)는 단계 종료 때 확인한다.
- **다시 여는 조건**: 계획서 10장 "다시 여쭙게 되는 지점"에 이 결정의 조건은 없다.
