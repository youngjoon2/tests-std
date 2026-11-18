# T077 r2 리뷰
- task: T077-slot-view | round: 2 | reviewed_commit: 3f0b1ca41846c30da7d11a3b15cd892927d04b61
- main_at_review: 67b7a6cdb15fb47323363d6ae36e28eee211c01f | merge_tree: 7347c74d61429165fb83fc3a219e4d789fb83d17 | conflict: 없음
- gate_on_merge: PASS(재게이트) | verdict: PASS
- reviewer: reviewer-hbstudio-2 (review worktree `D:\hbstudio-wt\review-2`). 리뷰 깊이: 전체. 매니저가 reviewer-hbstudio-3에게서 옮겨 맡겼다(13:2x, 사용자 지시 "슬롯 보기는 물어보지말고 알아서 진행"). reviewer-hbstudio-3의 앞 메모는 쓰지 않았다. 지시서는 `brief.md`이고, 수정 전달은 `fix-r2.md`다. 초안은 reviewer-hbstudio-1이 썼다.

## 수행한 검증

1. **시작 전 확인**(`reviewer.md`, Instruction-Rev 13)
   - 13:26:33에 여유 commit 11.2 GiB였다.
   - 다른 리뷰 빌드는 0개, 다른 cargo 빌드는 1개였다(규칙의 한도 안).
   - review worktree는 깨끗했다.
   - 커밋 3f0b1ca는 브랜치 `task/T077-slot-view`의 끝과 같다. 보고 r2의 기준은 main ba6351c이고, 그 뒤 main이 71개 커밋 나아갔다.
2. **첫 gate(6a9c9be 위): FAIL. 원인은 이 작업 밖의 시간 초과다.**
   - `git merge-tree`로 먼저 확인했다. 충돌은 없다.
   - `merge --no-ff --no-edit 3f0b1ca`. 시험 병합 커밋은 `5715ed5`, 트리는 `7ebe9272`다. 13:26:35~13:32:28.
   - 실패는 `hbs_hilbench` lib의 `job_tests::feature_schemas_reject_independently_and_keep_original_list` 하나다. 이 작업은 `hbs_hilbench`를 바꾸지 않는다. 출력 원문(앞부분):

     ```text
     test job_tests::feature_schemas_reject_independently_and_keep_original_list ... FAILED
     thread 'job_tests::feature_schemas_reject_independently_and_keep_original_list' (67180) panicked at crates\hbs_hilbench\src\..\..\hbs_rpc\tests\support\bounded.rs:231:5:
     waiting for test job_tests::feature_schemas_reject_independently_and_keep_original_list (all peer replies/events and cleanup), limit=30s, elapsed=30.1222727s: Err("deadline exceeded")
     transport end: Some(StdoutClosed)
     worker-stderr.tail:
     waiting at crates\hbs_hilbench\src\inspect_tests.rs:207:36 for core::result::Result<(hbs_rpc::rpc::Connection, hbs_rpc::rpc::Events), hbs_rpc::error::Error>
     waiting at crates\hbs_hilbench\src\inspect_tests.rs:233:9 for (core::result::Result<hbs_hilbench::session::SessionReady, hbs_hilbench::session::Unavailable>, alloc::vec::Vec<hbs_rpc::mcp::McpEvent>)
     waiting at crates\hbs_hilbench\src\job_tests.rs:327:17 for (hbs_hilbench::inspect::InspectResponse, alloc::vec::Vec<hbs_rpc::mcp::McpEvent>)
     (같은 다섯 대기 줄이 되풀이된다)
     test result: FAILED. 44 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 31.33s
     [gate] FAIL [tests]: cargo failed (exit 101)
     ```

   - 단정이 틀린 것이 아니라, 감독 한도(30초)를 넘은 것이다. worker는 peer를 띄우고 닫는 같은 단계를 되풀이하던 중이었다.
   - 그때 다른 cargo 빌드가 하나 돌았다(규칙 안). 매니저가 이 시험의 한도 초과를 이 작업의 결함으로 보지 않는다고 정했다.
3. **최종 재게이트(T099가 병합된 main 67b7a6c 위)**
   - 매니저 지시대로 다른 빌드가 0개일 때(13:48:46, 여유 commit 11.4 GiB) 시작했다. 그 뒤 dev-b worktree의 `cargo test --workspace`가 일부 시간 겹쳤다.
   - `merge --no-ff --no-edit 3f0b1ca`. 충돌은 없다. 시험 병합 커밋은 `2e72e98`, 트리는 `7347c74d`다.
   - main의 `tools\gate.ps1`을 그대로 돌렸다(`-Tree` review-2, `-ChangeBase 67b7a6c`, 그 안의 `-j 2`). env 출력에 `cpus=14,15`가 있다.
   - 결과: PASS, exit 0
     - 워크스페이스 모듈 20개
     - Paths 14개 승인
     - 통과한 시험 1230개(위 `hbs_hilbench` 시험 포함)
     - 13:48:48~14:02:10, 최소 여유 commit 6.5 GiB
   - 끝난 뒤 남은 프로세스는 0개다.
   - 위 `hbs_hilbench` 시험을 따로 돌렸다(`cargo test -p hbs_hilbench --lib -j 2 … -- job_tests::feature_schemas_reject_independently_and_keep_original_list --exact`, 14:05:54~14:06:03). 통과했고, 시험 시간은 5.02초다.
4. **두 실행 맥락**: 시험이 시험 폴더에 문서를 쓰고 저장한다.

   | 맥락 | 권한 | `hbs_view_slot` / `hbstudio` 단위 / `region_focus` |
   |---|---|---|
   | PowerShell 도구 직접(gate) | SeBackupPrivilege·SeRestorePrivilege Disabled | ok |
   | Git Bash에서 띄운 `powershell.exe` | 두 권한 사용 | 20 / 21 / 3 ok(14:07:17~14:07:44) |

5. **바뀐 경로**: 14개(+2949/−58)
   - 새 패키지 `hbs_view_slot`: `Cargo.toml`, `NOTICE.md`, `README.md`, `src\{lib,panel,presentation,drawing,tests,presentation_tests}.rs`
   - `hbstudio`: `Cargo.toml`, `src\main.rs`, `src\close\tests.rs`(fix-r2가 허용)
   - 작업공간 `Cargo.toml`, lock
6. **의존(R4)**
   - `hbs_view_slot`은 `gpui`, `hbs_ui`, `hbs_project`, `hbs_doc`, `hbs_plan`, `hbs_catalog`에만 의존한다. 다른 뷰와 IO 계층이 없다.
   - `hbstudio`의 변경은 다음뿐이다(결정 2): `hbs_view_slot::install_keymap(cx)` 한 줄, 중앙 영역의 패널 등록(그 자리에서 `UiAppearance::defaults`를 만들어 넘김), 의존 한 줄.

## 지시서의 결정(골라 본 것)

- **결정 4: 준비와 비용**
  - 행 준비와 접고 펴기의 투영은 `cx.background_executor().spawn`에서 한다. 낡은 값은 백그라운드에서 놓는다.
  - 그리기는 키트의 `VirtualList`(고정 높이)다.
- **결정 6·7: 슬롯 머리와 접힌 카드**
  - zero-cycle(`Rule::ActionOnlyZero`)은 "계획: 추가 공유 대기 없음(inline 동작은 수행)"이다. 다른 규칙은 "계획 공유 관측 N ms"와 규칙 이름, 결정 줄 전부다.
  - 관측이 미확정이면 "미확정"과 이유다. 0으로 보이지 않는다.
  - 접힌 카드의 수는 분류마다 따로 센다(Action, Expect, Wait, 분류 미확정). Wait를 Action에 넣지 않는다.
  - 목적은 "목적: 정해지지 않음"이다.
- **결정 8: 행**
  - WindowTime의 읽힘 문구는 셋이 다르다: `Empty`는 "빈 값: 0으로 읽음(문서 02 §1)", `DashAsEmpty`는 HC-148 가정과 "연동 미검증", `Unresolved`는 이유다.
  - 조건 대기 상한은 "최대 N ms(계획 상한. 조건이 먼저 충족되면 더 짧을 수 있음)"이다.
- **결정 9**
  - 명령 지식이 없을 때(`None`)와 공급된 빈 지식은 다른 문구다.
  - 패널 머리에 출처 "계획"이 있다.
- **결정 10: 선택**
  - 보내기는 결과가 지금 것일 때만이다. 지금 것인지는 stamp가 스냅샷과 파생 입력 둘 다에 대해 Current이고, 지식 세대가 같은지로 본다.
  - 받기는 이 문서의 `Present` 선택이고, 지금 결과의 stamp와 같을 때만 강조하고 보이는 곳으로 넘긴다. `Checking`·`Missing`은 상태 문구만 보이고 커서를 지운다.
- **fix-r2 결정 1: 닫기 시험**
  - `until_saving`(tick 되풀이)을 지웠다. 대신 `at_save_start`가 `DocumentEvent`의 `Saving` 콜백 안에서 전이를 동기로 실행한다.
  - 그 자리에서 `snapshot.saving`을 사전조건으로 단정하고, 두 번째 `Saving`은 "duplicate save start"로 실패한다. `Saved`는 `Saving` 뒤에만 온다.
  - 기대는 약해지지 않았다(한 번만 저장, 진행 중 저장의 재사용, 임시 파일 없음, 확인 중에 끝난 실패를 먼저 보임). 제품 코드(`close.rs`)는 바뀌지 않았다.

## 변이 시험

`cargo test -j 2 --target-dir <review-2>\target --locked --offline --no-fail-fast`를 한 번에 하나씩 돌렸다. S1~S5는 `-p hbs_view_slot`, C1~C3은 `-p hbstudio`다(67b7a6c + 3f0b1ca 위, `cpus=14,15`, 14:02:36~14:05:53. 시작 전 같은 확인을 다시 했다: 여유 commit 11.4 GiB, 다른 리뷰 빌드 0개, 다른 cargo 빌드 1개). 매번 `git checkout`으로 되돌렸고, 남은 프로세스는 0개다. 실패 시험이 남긴 시험 폴더(`t073-close-*` 8개, `t077-slot-*` 2개)는 지웠다.

C1~C3은 보고서의 변이를 옮기지 않고 `close.rs`에서 따로 골랐다.

| 변이 | 바꾼 것 | 결과 |
|---|---|---|
| S1 | 접힌 카드에서 Wait를 Action 수에 셈 | 잡힘: `collapsed_counts_do_not_merge_wait_and_unknown_into_action` |
| S2 | zero-cycle을 "N ms"로 보임 | 잡힘: `four_observation_rules_and_all_tied_winners_are_explicit`, `direct_wait_and_shared_cycle_remain_separate_plan_text` |
| S3 | 낡은 결과에서도 고르면 공유 선택을 보냄 | 잡힘: `first_preparation_and_edit_catalog_staleness_never_send_old_selection` |
| S4 | 지식 없음을 빈 지식 문구로 보임 | 잡힘: `unavailable_and_empty_catalog_have_distinct_header_text`, `missing_and_supplied_empty_catalog_have_distinct_painted_status` |
| S5 | `-`를 빈 셀과 같은 문구로 보임(HC-148 표시 없음) | 잡힘: `raw_cells_keep_spaces_quotes_and_distinct_params_states` |
| C1 | 이미 저장 중인 문서에 Save를 다시 보냄 | 잡힘: `save_all_sends_once_per_dirty_document_and_reuses_inflight_save` |
| C2 | 확인 대화 중 끝난 저장 실패를 모으지 않음 | 잡힘: `discard_reports_save_failure_completed_while_confirmation_is_open` |
| C3 | 진행 중 저장을 기다리지 않고 닫음 | 잡힘: `discard_reports_inflight_failure_before_closing_on_acknowledgement` 등 셋 |

## 결함

없음.

## 관찰

1. **조건 대기 상한을 보이는 행**(fix-r2 결정 5)
   - 지시서 결정 8은 조건 대기를 "Wait 행" 아래에 적었다.
   - 구현은 공급 대기 성격이 `Conditional`인 모든 행에 상한(또는 이유)을 보인다.
   - 접점 6 문서 6.1절의 조합 표와 맞는 것은 구현 쪽이다. 그 표에서 Wait+Conditional은 `ClassificationWaitMismatch`이고, 상한은 Action·Expect·미분류+Conditional에서 계산된다.
   - 지시서 문구의 자리 문제로 보이며, 결함이 아니다.
2. **모양 객체**: 결정 2대로 이 패널에는 설정의 테마·글꼴이 아직 닿지 않는다(조립 2차). 보고서에 적혀 있다.
3. **사용자 확인 필요**: 보고서의 10분 점검표다. 실제 화면, 한글 글꼴, DPI, 스크롤이다.
4. **감독 한도와 CPU 묶음**: 첫 gate의 시간 초과는 CPU 둘 묶음에서 빌드 둘이 겹칠 때 30초 한도 시험이 넘칠 수 있다는 것을 보인다. 매니저가 근본 고침을 따로 작업으로 낸다고 했다.
