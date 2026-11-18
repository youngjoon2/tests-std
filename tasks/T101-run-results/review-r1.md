# T101 r1 리뷰
- task: T101-run-results | round: 1 | reviewed_commit: 6eb6db88f46ec0ebe801d551739835d0dae8a117
- main_at_review: 9fba2597e92f97cca0088975484ea7750d3624ba | merge_tree: e6986e3c1fc3990bfa7dbb8919ad2e7c49e5485e | conflict: 없음
- gate_on_merge: PASS(재게이트) | verdict: PASS
- reviewer: reviewer-hbstudio-2 (review worktree `D:\hbstudio-wt\review-2`). 리뷰 깊이: 전체. 매니저가 정한 순서대로 T077 판정 뒤에 시작했다(14:08, START 보냄). 초안은 reviewer-hbstudio-1이 썼다.

## 수행한 검증

1. **시작 전 확인**(`reviewer.md`, Instruction-Rev 13)
   - 14:09:29에 여유 commit 11.3 GiB였다.
   - 다른 리뷰 빌드는 0개, 다른 cargo 빌드도 0개였다.
   - review worktree는 깨끗했다.
   - 보고의 커밋은 dev-a의 HEAD와 같고, 작업 트리는 깨끗했다.
2. **첫 gate**(지시서 기준과 같은 main 67b7a6c 위)
   - `merge --no-ff --no-edit 6eb6db8`. 충돌은 없다. 트리는 `c801b12c`다.
   - PASS: 모듈 19, Paths 10, 시험 1222개. 14:09:30~14:22:02.
3. **최종 재게이트**(T077이 병합된 main 9fba259 위. 매니저 지시)
   - `merge --no-ff --no-edit 6eb6db8`. 충돌은 없다. 시험 병합 커밋은 `0067a31`, 트리는 `e6986e3c`다.
   - main의 `tools\gate.ps1`을 그대로 돌렸다(`-Tree` review-2, `-ChangeBase 9fba259`, 그 안의 `-j 2`). env 출력에 `cpus=14,15`가 있다.
   - 결과: PASS, exit 0
     - 워크스페이스 모듈 20개
     - Paths 10개 승인
     - 통과한 시험 1242개
     - 14:22:36~14:34:59
   - 시작 전 여유 commit은 10.1 GiB, 다른 cargo 빌드는 1개였다. 겹친 동안 최소 3.5 GiB였다.
   - 끝난 뒤 남은 프로세스는 0개다.
4. **두 실행 맥락**: 시험이 실제 파일을 읽고 실행 기록을 저장한다.

   | 맥락 | 권한 | `hbs_project` 단위 / 통합 다섯 |
   |---|---|---|
   | PowerShell 도구 직접(gate) | SeBackupPrivilege·SeRestorePrivilege Disabled | ok |
   | Git Bash에서 띄운 `powershell.exe` | 두 권한 사용 | 255 / 4·7·1·6·4 ok(최종 트리, 15:07:30~15:11:44) |

5. **바뀐 경로**: 10개(+1795/−0), 모두 더하기다.
   - `hbs_project`: 새 `src\results.rs`·`src\run\results.rs`·`src\run\tests\results_tests.rs`·`fixtures\results.rs`·`tests\results_consumer.rs`, `src\{lib,run_service}.rs`, `src\run\{mod,tests}.rs`
   - 접점 2 문서(새 20절)
   - 매니페스트와 lock은 바뀌지 않았다.

## 지시서의 결정(골라 본 것)

- **결정 1: 자리와 비용**
  - RESULT 고르기·다시 읽기·다시 잇기는 실행 서비스의 작업 줄로 begin/finish만 모델을 빌린다. 파일 IO와 행 잇기는 그 사이의 백그라운드 작업이다.
  - 실행마다의 `RunResult`는 모델의 게시 때 준비된다. 그 게시는 서비스의 작업 줄에서 일어난다.
- **결정 2·3: 단계와 네 구분**
  - 다섯 단계(job, SUMMARY, RESULT, TIMING, 증거)가 각자의 원래 사실을 둔다. 뒤 단계에는 앞 단계의 사실이 함께 있다.
  - 판정 갈래가 없다. 분류는 job의 Active·Terminal·Unknown·NotProvided뿐이다.
  - TIMING은 늘 "미확인(받는 길 없음)"이다. "MCP mock 결과(실장비 결과 아님)"와 실행 입력이 함께 있다.
  - 시험 밖 코드에 `Executed`를 읽는 곳이 없다. `Executed=No`를 미실행으로 읽지 않는다.
- **결정 4: 이유**
  - `reasons`는 늘 IntegrationUnverified와 HC-216의 RetrievalUnavailable 여섯으로 시작해, 비지 않는다.
  - 요약 없음의 일곱 갈래, 유효 요약의 limitations·unavailable 전부, 어긋남, RESULT의 limitations·형태 오류·줄마다의 problems가 출처와 함께 모인다.
  - 고른 파일에는 "사용자가 이 실행의 결과로 고름(연결 미검증)"과 LocatorExecutableNotRecorded가 더해진다. ResultRows의 "도구로 얻을 수 없음"을 지우지 않는다.
- **결정 5: RESULT 고르기**
  - 호출자가 준 경로가 절대 경로일 때만 `observe_file` 한 번으로 읽는다. 상대 경로는 `InvalidPath`다.
  - stem, 폴더, SUMMARY의 files 키, 실행 당시 경로로 경로를 만들지 않는다. 다시 읽기는 명시적 요청뿐이다.
  - 세대(`generation`)가 다른 응답과 `forget`된 실행의 응답은 선택을 되살리지 않는다. `forget`은 선택을 함께 놓는다.
- **결정 6**: `link_results`에 `availability: None`을 넘겨 행 찾기 길이고, LocatorExecutableNotRecorded가 이유에 있다. 다시 잇기는 보관한 바이트로만 하고 파일을 다시 열지 않는다.
- **결정 7**: fixture가 지시서의 목록(passed 참·거짓, 실행 TC 0, 취소·error·모름·active, 요약 사용 불가, Broken, 헤더만, 비 UTF-8, 읽기 실패)을 덮는다.

## 변이 시험

`cargo test -p hbs_project -j 2 --target-dir <review-2>\target --locked --offline --no-fail-fast`를 한 번에 하나씩 돌렸다(최종 트리, `cpus=14,15`, 14:35:04~15:06:07. 시작 전 같은 확인을 다시 했다: 여유 commit 9.2 GiB, 다른 리뷰 빌드 0개, 다른 cargo 빌드 1개). 같은 시간에 dev-a가 T102 측정을 위해 같은 CPU에 부하를 띄워, 한 변이에 4~5분이 걸렸다. 매번 `git checkout`으로 되돌렸고, 남은 프로세스와 시험 폴더는 0개다.

| 변이 | 바꾼 것 | 결과 |
|---|---|---|
| Q1 | 고른 파일의 "사용자가 고름(연결 미검증)" 이유를 뺌 | 잡힘: `limitations_keep_sources_original_errors_and_all_unavailable_content` |
| Q2 | LocatorExecutableNotRecorded 이유를 뺌 | 잡힘: 같은 시험 |
| Q3 | job이 terminal로 관측되지 않았다는 이유(TerminalNotObserved)를 뺌 | 살아남음(아래 후속 후보) |
| Q4 | 유효 요약의 unavailable 이유를 뺌 | 잡힘: 같은 시험 |
| Q5 | 상대 경로도 읽음 | 잡힘: `real_file_errors_preserve_missing_directory_size_and_absolute_path_policy` |
| Q6 | 세대가 다른 응답도 받음 | 잡힘: `stale_wrong_owner_and_forgotten_completions_never_restore_selection` |
| Q7 | `forget`이 선택을 놓지 않음 | 잡힘: 같은 시험 |

## 결함

없음.

## 후속 후보

1. **`ResultReason::TerminalNotObserved`를 단정하는 시험이 없다.**
   - 위치: `crates\hbs_project\src\results.rs` 289~291행. job이 terminal로 관측되지 않았으면 이유 목록에 더한다.
   - 변이 Q3(이 줄을 뺌)이 모든 시험을 통과했다.
   - 이 이유는 지시서 결정 4의 목록과 접점 2 문서 20.3절의 목록에는 없다.
   - 같은 사실("아직 terminal이 아님")은 접점 문서대로 ① job 단계(`JobFacts.terminal_observed`, `JobClass::Active`)에 있다. 시험 `later_stages_include_nonterminal_and_every_summary_absence`가 그것을 단정한다.
   - 그래서 요구된 동작은 지켜진다. 다만 공개 목록에 들어가는 이 항목은 시험도 문서도 없다. 시험을 더하거나 20.3절에 적는 것이 좋다.
