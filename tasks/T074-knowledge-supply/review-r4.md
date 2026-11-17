# T074 r4 리뷰
- task: T074-knowledge-supply | round: 4 | reviewed_commit: 1bc7e6bea0d1d46a045f15d91bca4c87edb713c7
- main_at_review: 935c6c9d358f2622237ccdc0ed289f63efb0e941 | merge_tree: 2add724aaa512887f87a66779a40fda615ac03f2 | conflict: 없음
- gate_on_merge: PASS | verdict: PASS
- reviewer: reviewer-hbstudio-2 (review worktree `D:\hbstudio-wt\review-2`). 리뷰 깊이: 가벼운(fix-r4). r3(ce3d26e)은 main과 충돌해 리뷰하지 않았고, r3의 시험 보강과 r4의 rebase를 이 회차에서 한 번에 본다. 보고를 보고 스스로 시작했다(21:02, START 보냄).

## 수행한 검증

1. **시작 전 확인**(매니저 규칙 20:5x)
   - 21:03:54에 여유 commit 10.4 GiB였다.
   - `review`·`review-3`에서 돌고 있는 cargo·rustc·시험 실행 파일은 0개였다.
   - review worktree는 깨끗했다.
2. **시험 병합**
   - 병합할 때의 main은 935c6c9다. fix-r4의 기준 5ac806b 뒤에 T073이 병합된 main이다.
   - `switch --detach 935c6c9`, `merge --no-ff --no-edit 1bc7e6b`. 충돌은 없다. 시험 병합 커밋은 `0e9347d`, 트리는 `2add724a`다.
3. **gate**
   - main의 `tools\gate.ps1`을 그대로 돌렸다(`-Tree` review-2, `-ChangeBase 935c6c9`).
   - 매니저 규칙(빌드는 `-j 2`)에 따라 같은 프로세스 안의 `cargo` 함수가 clippy·test의 `-j` 값만 2로 바꿨다. 실제 인자는 기록에 남겼다(`[review-2] actual: cargo clippy … -j 2 …`, `cargo test … -j 2 …`). gate 파일과 다른 인자·단계는 바꾸지 않았다.
   - 결과: PASS, exit 0
     - 워크스페이스 모듈 19개
     - Paths 13개 승인
     - 통과한 시험 898개
     - 21:03:58~21:09:18(320초), 최소 여유 commit 7.3 GiB
   - 끝난 뒤 남은 프로세스는 0개다.
4. **rebase의 내용 보존**
   - `git range-diff 80549f9..ce3d26e 5ac806b..1bc7e6b`의 결과:
     - r2(c9d3166→0c9a2d7)와 r3(ce3d26e→1bc7e6b)은 `=`다.
     - r1(df46215→121feb4)의 차이는 충돌 문맥뿐이다: members의 `hbs_view_explorer` 다음 줄, `Workspace`의 `folder_change`·`folder_request` 옆, 접점 문서의 절 번호 12→13.
   - `knowledge.rs`, `knowledge\`, `fixtures\knowledge.rs`, `hbs_view_knowledge`는 rebase 전 r3과 바이트가 같다.
   - main 대비 diff는 13개 경로, 추가만 있다(+1811, 삭제 0). T065의 `folders.rs`, `workspace\tests.rs`, `hbs_view_explorer`, 접점 2의 12절은 그대로다.
   - lock 차이는 `hbs_view_knowledge` 항목 10줄뿐이다(gpui, `hbs_project`, `hbs_shell`, `hbs_ui`).
5. **T065와의 맞물림**
   - `Workspace`에서 프로젝트를 바꾸는 곳은 `set_project` 하나다(97행).
   - T065의 폴더 교체도 `set_project`를 부른다(149·152행).
   - 따라서 폴더를 바꾸면 `project_generation`이 새로 생긴다. 공급 서비스는 앞 지식을 없음으로 하고 새 root로 조회한다.

## r2 결함의 처리

**F1 [주요] 실패와 경로 변경 때 프로젝트의 지식이 없음이 되는지를 시험이 보지 않는다** → **고쳐짐.**

- r3이 `knowledge\tests.rs`에 `Test::open`과 `Test::assert_catalog`를 더했다(+115/−13).
  - `assert_catalog`는 공급 서비스의 상태가 아니라 열린 문서의 파생 결과를 단정한다: 갱신이 끝났고, `Freshness::Current`이고, 결과의 stamp와 catalog 세대가 현재 것이고, 계획이 받은 catalog의 유무와 `hbs_plan::calculate_analysis(문서, catalog)`와 같은 분석이다.
  - 세 시험이 이것을 쓴다.
    - 실패: 각 조회 실패 뒤에 지식이 없음이 되고 세대가 바뀐다. 중간 응답은 앞 지식을 바꾸지 않는다. 실패 뒤에 연 문서도 없음이다.
    - 경로 변경: 앞 조회가 끝나기 전에 바로 없음이 된다. ABA로 늦게 온 결과는 넣지 않는다. 나중에 연 문서도 같다.
    - 프로젝트 교체와 닫기: 교체된 프로젝트와 닫힌 프로젝트가 없음이 된다.
- 변이 시험. `cargo test -p hbs_project -p hbs_view_knowledge -j 2 --target-dir <review-2>\target --locked --offline --no-fail-fast`를 한 번에 하나씩 돌렸다(21:09:20~21:10:12. 시작 전 같은 확인을 다시 했다: 여유 commit 10.5 GiB, 다른 리뷰 빌드 0개). 매번 `git checkout`으로 되돌렸고, 남은 프로세스는 0개였다.

  | 변이 | r2 | r4 |
  |---|---|---|
  | K1 실패 갈래의 `p.set_catalog(None, cx)`를 뺌 | 살아남음 | 잡힘: `every_query_failure_drops_old_knowledge_and_keeps_query_error_and_excerpts` |
  | K4 `reconcile`의 `previous.update(… set_catalog(None …))`를 뺌 | 살아남음 | 잡힘: `path_change_clears_immediately_serializes_and_discards_even_aba_results`, `project_replacement_and_close_reject_old_completion_without_cancellation` |

## 결함

없음.

## 관찰

1. **dev-a의 gate 실행 방식**
   - dev-a는 fix-r4의 `-j 2` 지시를 지키려고 자기 `target\` 아래의 래퍼로 gate를 돌렸다(보고서에 전문을 적었다). 래퍼는 같은 프로세스에 `cargo` 함수를 정의해 clippy·test의 `-j` 값만 바꾼다. 저도 같은 방식으로 돌렸다.
   - gate 파일은 그대로이고 병렬 수는 검사 결과에 영향이 없다.
   - 다만 gate가 `-j 4`를 고정하는 한, 메모리 규칙과 gate의 단일 명령 규칙(AGENTS.md 5절)이 이런 래퍼로만 함께 지켜진다. 병렬 수를 gate의 인자로 둘지는 매니저가 정할 일이다.
2. r2 리뷰의 관찰 1~3(판 표시 상수, `label()` 주석, 시험용 `decode`의 공개)은 fix-r3에서 후속으로 보류되었고, 이 회차에서 바뀌지 않았다.
3. 가벼운 깊이에 따라 두 번째 실행 맥락(권한 사용)은 다시 돌리지 않았다. r3이 더한 시험 파일 IO는 r2와 같은 시험 폴더 안의 `create_dir_all`·`write`이고, r2에서 두 맥락이 같게 돌았다.
