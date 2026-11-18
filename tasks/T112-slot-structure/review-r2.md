# T112 r2 리뷰
- task: T112-slot-structure | round: 2 | reviewed_commit: c40f8de350c14c9d8767488556ea7f3f5fb25618
- main_at_review: dd2cafe199ef5dae66f55a3f9dc7988a8a4094c2 | merge_tree: ef7c9af49ab1a217e838717b21b2ca0c00f21f39 | conflict: 없음
- gate_on_merge: PASS | verdict: PASS
- reviewer: reviewer-hbstudio-2 (review worktree `D:\hbstudio-wt\review-2`). 리뷰 깊이: 전체. 매니저가 reviewer-hbstudio-3에게서 옮겨 맡겼다. REVIEW-REQUEST로 시작했다(20:18, START 보냄). r1은 막힘 보고(빈 커밋)라 리뷰하지 않았다. 기준은 `brief.md`와 `fix-r2.md`(새 슬롯·새 TC는 번호와 자리만, 네 칸은 `InsertRow`에만)다. 초안은 reviewer-hbstudio-1이 썼다.

## 수행한 검증

1. **시작 전 확인**(`reviewer.md`, Instruction-Rev 13)
   - 20:19:08에 여유 commit 11.9 GiB였다.
   - 다른 리뷰 빌드는 0개, 다른 cargo 빌드도 0개였다.
   - review worktree는 깨끗했다.
2. **시험 병합**
   - 병합할 때의 main은 dd2cafe다(T111 병합 뒤). 매니저가 지정한 main이다.
   - `merge-tree`로 먼저 확인했다. `merge --no-ff --no-edit c40f8de`(r1의 빈 커밋 포함). 충돌은 없다. 시험 병합 커밋은 `7de1266`, 트리는 `ef7c9af4`다.
3. **gate**
   - main의 `tools\gate.ps1`을 그대로 돌렸다(`-Tree` review-2, `-ChangeBase dd2cafe`, 그 안의 `-j 2`). env 출력에 `cpus=14,15`가 있다.
   - 결과: PASS, exit 0
     - 워크스페이스 모듈 22개
     - Paths 13개 승인
     - 통과한 시험 1477개
     - 20:19:09~20:30:07, 최소 여유 commit 7.0 GiB
   - 끝난 뒤 남은 프로세스는 0개다.
4. **두 실행 맥락**: 시험이 시험 폴더의 문서를 열고 저장한다.

   | 맥락 | 권한 | `hbs_view_slot` |
   |---|---|---|
   | PowerShell 도구 직접(gate) | SeBackupPrivilege·SeRestorePrivilege Disabled | ok |
   | Git Bash에서 띄운 `powershell.exe` | 두 권한 사용 | 78개 ok(20:36:13~20:36:54) |

5. **바뀐 경로**: 13개(+2700/−62). 모두 `crates\hbs_view_slot\**`다(새 `panel\structure.rs`·`preview_structure.rs`와 시험 넷, `panel.rs`·`panel\editing.rs`·`preview.rs`·`lib.rs`·`tests.rs`·`editing_tests.rs`·README). `hbs_project`·`hbs_ui`·`hbs_plan`과 실행 파일은 바뀌지 않았다(결정 1).

## 지시서와 fix-r2의 결정(골라 본 것)

- **fix-r2: 새 슬롯·새 TC**
  - `SlotCommand::NewSlot`·`NewTestCase`는 번호(빈 글자에서 시작)와 자리(`DocumentPosition`), `newline: None`만으로 만든다.
  - 네 칸 입력은 `InsertRow`에만 있다(Command는 콤보박스, 나머지는 입력 글자).
- **결정 2: 번호**
  - 번호 입력은 빈 칸에서 시작한다. 다음 번호를 계산하지 않는다.
  - `Renumber`는 칸마다 "그대로"를 고르면 None, 아니면 입력 글자를 `Some`으로 보낸다. 빈 글자도 `Some("")`다.
- **결정 4**: 처음 요청은 `newline: None`이다. `NewlineRequired`면 LF·CRLF를 고르게 하고(`ChooseLf`·`ChooseCrLf`) 고른 값으로 다시 요청한다.
- **결정 5: 지우는 원문과 깨진 줄**
  - 지우는 행은 `PreviewRow.source` 원문과 끝 줄바꿈 표시로 보인다.
  - 깨진 줄 판정은 미리보기를 계산한 문서의 분류만 쓴다. 그 행의 줄이 `LineKind::Unresolved`이거나, 그 물리 줄에 `diagnostics()`의 진단이 있으면 깨진 줄이다. 진단은 줄 번호로 모아, 줄 순서를 가정하지 않는다.
  - 머리에 "지울 줄 N개 가운데 깨진 줄 M개"가 있다.
- **결정 6: 키**
  - 기존 `KEYMAP` 18개는 그대로다(기준 커밋과 같은 목록).
  - 구조 명령은 따로 된 `STRUCTURE_KEYMAP` 16개(`alt-i`…`alt-c`, `ctrl-shift-enter`)를 `SLOT_CONTEXT`에 더한다. 기존 키, 셸 예약 키(F5·F6·F9·F10·F11), 셸 키(Ctrl+Alt)와 겹치지 않는다.

## 변이 시험

`cargo test -p hbs_view_slot -j 2 --target-dir <review-2>\target --locked --offline --no-fail-fast`를 한 번에 하나씩 돌렸다(`cpus=14,15`, 20:30:53~20:32:58. 시작 전 같은 확인을 다시 했다: 여유 commit 12.8 GiB, 다른 리뷰 빌드 0개, 다른 cargo 빌드 1개). 매번 `git checkout`으로 되돌렸고, 남은 프로세스는 0개다. 실패 시험이 남긴 `t077-slot-*`·`t112-preview-*` 폴더 8개는 지웠다.

| 변이 | 바꾼 것 | 결과 |
|---|---|---|
| U1 | 깨진 줄 판정에서 진단을 보지 않음 | 잡힘: `deleted_raw_rows_keep_exact_source_and_only_their_own_model_diagnostics` 등 셋 |
| U2 | 깨진 줄 수를 세지 않음 | 잡힘: 같은 셋 |
| U3 | `Renumber`의 빈 TC 글자를 None으로 | 잡힘: `renumber_none_empty_and_unreadable_numbers_remain_distinct` |
| U4 | Sequence의 "그대로"를 무시 | 잡힘: 같은 시험 |

## 결함

없음.

## 관찰

1. 새 슬롯·새 TC를 네 칸과 함께 한 단계로 만드는 모델 확장은 fix-r2대로 후속 후보다.
2. 실제 화면에서의 키 배치와 미리보기의 읽기는 사용자 확인 필요다(보고서의 점검표).
