# T089 r3 리뷰
- task: T089-shape-probe | round: 3 | reviewed_commit: 533397ff3af514ba4b6c6f56bbae28d5bf96ded3
- main_at_review: 4f88145bdb8b3be990727597c3e739cda7485f7b | merge_tree: 7cff4353e1c9b5c652b2cd67a39d256e811703b0 | conflict: 없음
- gate_on_merge: PASS | verdict: PASS
- reviewer: reviewer-hbstudio-2 (review worktree `D:\hbstudio-wt\review-2`). 리뷰 깊이: 가벼운(fix-r3). 보고를 보고 스스로 시작했다(06:13, START 보냄).

## 수행한 검증

1. **시작 전 확인**(`reviewer.md`, Instruction-Rev 13)
   - 06:14:16에 여유 commit 11.5 GiB였다.
   - 다른 리뷰 빌드는 0개, 다른 cargo 빌드도 0개였다.
   - review worktree는 깨끗했다.
2. **시험 병합**
   - 병합할 때의 main은 4f88145다. 기준 826a5f7 뒤에 T090이 병합된 main이고, 매니저가 이 main을 지정했다.
   - `merge --no-ff --no-edit 533397f`. 충돌은 없다. 시험 병합 커밋은 `d323382`, 트리는 `7cff4353`이다.
3. **gate**
   - main의 `tools\gate.ps1`을 그대로 돌렸다(`-Tree` review-2, `-ChangeBase 4f88145`, 그 안의 `-j 2`).
   - 결과: PASS, exit 0
     - 워크스페이스 모듈 19개
     - Paths 14개 승인
     - 통과한 시험 1119개
     - 06:14:18~06:19:35, 최소 여유 commit 7.8 GiB
   - 끝난 뒤 남은 프로세스는 0개다.
4. **r3의 diff**(`git diff a120b15 533397f`): 2개 파일(+200/−1)
   - `crates\hbs_hilbench_double\tests\probe.rs`
   - 새 `crates\hbs_hilbench_double\tests\support\probe_checkpoint_peer.rs`
   - 모두 이 작업의 수정 가능 경로(대역의 `tests\**`) 안이다. probe의 제품 코드와 대역의 `src`는 바뀌지 않았다.

## r2 결함과 후속 후보의 처리

**F1 [주요] 끝나지 않는 단계가 있어도 앞 단계의 보고가 남는다는 것을 MCP 단계에서 시험하지 않는다** → **고쳐짐.** 매니저가 이번 회차에 넣은 후속 후보 1(CLI 단계의 저장의 자리)도 함께 고쳐졌다.

- 새 시험 `completed_shapes_are_saved_before_each_cli_and_mcp_wait`
  - 시험은 std만 쓰는 작은 peer를 `rustc`로 자기 fixture 폴더에 빌드한다. `rustc`의 현재 폴더는 이 worktree이고, 툴체인은 worktree의 설정을 따른다. 제품 실행 파일, 매니페스트 대상, `ProbeRequest`의 시험 훅을 더하지 않는다.
  - 그 peer를 hilbench 실행 파일 자리에 둔다.
  - peer는 각 CLI 조회의 결과를 내기 전, 각 MCP 응답을 넘기기 전, 그리고 stdin EOF 뒤 종료 전에, 그때의 보고 파일을 단계 이름의 사본으로 남긴다. 응답은 독립 대역(`normal`)의 바이트를 그대로 옮긴다.
  - 시험은 여덟 단계 각각에서 다음을 단정한다.
    - 사본이 완전한 JSON이고 `complete=false`다.
    - `active`가 그 단계다.
    - 앞서 끝난 단계들이 순서대로, 형태와 함께 있다.
    - 도구 목록 대기 중에는 initialize의 형태와 협상 개정이 있고, 닫기 대기 중에는 도구 다섯의 형태와 메타데이터가 있다.
  - 감독(`bounded::supervise`)이 컴파일러, peer, 대역의 수명을 묶는다. 창을 띄우지 않는다(`CREATE_NO_WINDOW`).
- 변이(`cargo test -p hbs_hilbench -p hbs_hilbench_double -j 2 --target-dir <review-2>\target --locked --offline --no-fail-fast`, 06:19:38~06:25:02. 시작 전 여유 commit 11.5 GiB, 다른 빌드 0개). 매번 `git checkout`으로 되돌렸고, 남은 프로세스는 0개다. 남은 시험 폴더는 지웠다.

  | 변이 | 바꾼 것 | 결과 |
  |---|---|---|
  | V6 | MCP 닫기 대기 전의 저장을 뺌 | 잡힘: 위 시험 |
  | V7 | MCP 도구 목록 대기 전의 저장을 뺌 | 잡힘: 위 시험 |
  | C1 | 첫 CLI 고리(capabilities·catalog·KB status)의 조회 전 저장을 뺌 | 잡힘: 위 시험 |

## 결함

없음.

## 관찰

1. 시험 안에서 `rustc`를 부르는 것은 이 저장소에서 처음 쓰는 방식이다. 현재 폴더를 worktree로 두는 규칙(`AGENTS.md` 5절)은 지킨다. 다만 시험 한 번에 컴파일 한 번이 더해진다. 메모리는 std만 쓰는 작은 파일 하나라 작다.
