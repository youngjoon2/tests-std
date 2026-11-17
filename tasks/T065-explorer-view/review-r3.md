# T065 r3 리뷰
- task: T065-explorer-view | round: 3 | reviewed_commit: f1245f87d8917604c4fe16a85c00591f0b9277bd
- main_at_review: 80549f9078fc041ad1989613822e9aa4a821c735 | merge_tree: d7c2053bc3ceeb3fa900cb201d468ab58c8009a8
- gate_on_merge: PASS | verdict: PASS

리뷰어: reviewer-hbstudio-3. 리뷰 깊이: 가벼운(`fix-r3.md`, 매니저). 시험 병합, gate, 바뀐 부분 읽기, 고친 결함마다 변이를 했다. 판정을 보내기 전 main은 리뷰 때와 같다(80549f9).

## 수행한 검증

| 단계 | 결과 |
|---|---|
| 0 | review-3 깨끗함. 여유 commit 13.6 GiB |
| 1~2 | main = `80549f9…`. detached |
| 3 | `git merge --no-ff --no-edit f1245f8…` 충돌 없음 |
| 4 | merge_tree `d7c2053bc3ceeb3fa900cb201d468ab58c8009a8` |
| 5 | main의 gate 사본을 `-ChangeBase 80549f9…`로 돌렸다. PASS. PowerShell 도구에서 직접 돌렸다. `test result: ok` 99번, `FAILED` 0번이다. 탐색 시험은 20개(r2의 15개 + 5개) |
| 6 | `git diff f6189de f1245f8`(커밋 하나)를 읽었다. 바뀐 파일은 `crates/hbs_view_explorer/src/view.rs`(+27/−21), `crates/hbs_view_explorer/src/tests.rs`(+243) 둘뿐. 수정 가능 경로 안이고 공개 표면 변경이 없다 |
| 7 | 변이 넷(아래) |

바뀐 동작(코드로 읽은 것)
- 문서를 닫으면 그 문서의 닫기 확인만 지운다. 폴더 요청을 취소하지 않는다(`close_document`).
- "취소"는 지금 보이는 확인 하나만 취소한다. 문서 닫기 확인이 있으면 그것만, 없으면 폴더 요청을 취소한다(`cancel_confirmation`).
- 두 확인이 겹치면 문서 닫기 확인을 보인다. 폴더 확인은 모델에 남고 "문서 닫기 확인을 마친 뒤 폴더 바꾸기를 확인하세요"가 보인다. 문서 확인을 마치면 폴더 확인이 다시 보인다(`sync_confirmation`).
- 그 뒤 폴더 바꾸기를 확인하면 모델이 미저장 목록·stamp를 다시 검사한다(r2의 `finish_folder`). 그래서 그사이 닫힌 문서 때문에 목록이 달라졌으면 새 확인이 된다.

새 시험(시험 실행기의 순서 제어와 실제 저장 사건을 쓴다. sleep이 없다)
- `closing_clean_document_keeps_reading_and_confirming_folder_requests`: 읽는 중과 확인 중의 두 상태에서 깨끗한 문서를 닫는다
- `cancelling_document_confirmation_keeps_folder_read_request`
- `folder_and_document_confirmations_remain_independent_in_both_orders`: 순서 둘 × 닫기 승인·취소
- `list_close_keeps_a_saving_document_open`, `confirmation_keeps_a_saving_document_open`: 실제 저장의 `Saving` 사건 안에서 닫기를 부른다

변이(review-3에서 하나씩 적용하고 `cargo test --locked -j 4 -p hbs_view_explorer --lib`를 돌린 뒤 되돌렸다)

| # | 변이 | 결과 |
|---|---|---|
| R1 | `close_document`가 다시 `Workspace::cancel_folder_change`를 부르게 함(F1 가) | 잡힘: `closing_clean_document_keeps_reading…`, `folder_and_document_confirmations_remain_independent…` |
| R2 | `sync_confirmation`에서 폴더 확인이 문서 닫기 확인을 다시 지우게 함(F1 나) | 잡힘: `folder_and_document_confirmations_remain_independent…` |
| R3 | `close_selected`의 저장 중 분기를 지움(F2) | 잡힘: `list_close_keeps_a_saving_document_open` |
| R4 | `confirm`의 저장 중 분기를 지움(F2) | 잡힘: `confirmation_keeps_a_saving_document_open` |

실패한 변이 시험이 `target\` 아래 남긴 폴더는 지웠다. 소스도 되돌렸고 `git status --porcelain`이 비었다.

## 수용 기준 대조

r2 리뷰(`review-r1.md`)의 대조를 유지한다. 이 회차에서 달라진 것만 적는다.

| 기준 | 판정 | 근거 |
|---|---|---|
| 4 | 확인됨 | 폴더 바꾸기의 확인이 다른 조작으로 말없이 사라지지 않는다. 위 시험 셋, R1·R2 |
| 9 | 확인됨 | 저장 중인 문서는 목록의 닫기로도 확인 단추로도 닫히지 않는다. 시험 둘, R3·R4 |
| 22·23 | 확인됨 | 보고서 r3, gate PASS(누적 경로 28개 허용. 이 회차는 두 파일) |

## 결함

없음.

## 이전 결함의 상태

| 결함 | 상태 | 근거 |
|---|---|---|
| F1 [주요] 두 확인이 서로를 말없이 지움 | 해결 | (가)(나) 모두 위 시험과 R1·R2 |
| F2 [주요] 저장 중 닫기의 시험 없음 | 해결 | 시험 둘과 R3·R4 |
| F3 [경미] 위치 조회 문구의 Debug 꼴 | 보류(매니저, 후속 후보) | `fix-r3.md` |
| 지시서의 문제: 확정하지 않은 줄 편집 | 보류(매니저, T073 표면 뒤 후속) | `fix-r3.md` |

## 지시서의 문제

없음(r2의 것은 위 보류 그대로).

## 확인하지 못한 것과 이유

| 항목 | 이유 |
|---|---|
| 두 확인이 겹칠 때의 실제 화면: 문구와 단추의 배치, 키보드로 두 확인을 차례로 처리하기 | 창 없는 시험으로만 봤다. 사용자 확인 필요(보고서 r1 점검표 3·4번에서 함께) |
| r2 리뷰의 "확인하지 못한 것" | 그대로다(실제 고르기 창, IME, 글리프, DPI, 느린 폴더의 읽기 시간) |

## gate 출력

시험 병합 트리(main 80549f9 위)에서 main의 gate 사본을 돌렸다. 로그는 review worktree의 `target\t065-r3-gate.log`다.

```text
[gate] START inputs
> git merge-base --is-ancestor 39434a0219aa0a1c680ec5bdfb4d312c5bb6860c HEAD
> git merge-base --is-ancestor 80549f9078fc041ad1989613822e9aa4a821c735 HEAD
[gate] Brief=D:\hbstudio-wt\coord\tasks\T065-explorer-view\brief.md; change-base=80549f9078fc041ad1989613822e9aa4a821c735
[gate] START toolchain
...
test result: ok. 20 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.47s
...
> cargo deny --manifest-path D:\hbstudio-wt\review-3\Cargo.toml --metadata-path D:\hbstudio-wt\review-3\target\gate-dependencies-96e36a1d0c0547e998174be6267ed055.json --workspace --all-features --locked --target x86_64-pc-windows-msvc --config D:\hbstudio\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 28 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

실행 결과: `hbstudio env OK: release: 1.98.1, host: x86_64-pc-windows-msvc`, `gate exit=0`.
