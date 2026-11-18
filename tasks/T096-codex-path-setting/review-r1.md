# T096 r1 리뷰
- task: T096-codex-path-setting | round: 1 | reviewed_commit: 19e552db230779b381a13b2f046127f83d02c228
- main_at_review: b5575f9c338c63a105c3754589d8a9704ed9485a | merge_tree: 1303e6f202f8e5650c61d4957e09c9ba5e40c357 | conflict: 없음
- gate_on_merge: PASS | verdict: PASS
- reviewer: reviewer-hbstudio-2 (review worktree `D:\hbstudio-wt\review-2`). 리뷰 깊이: 가벼운. 보고를 보고 스스로 시작했다(09:27, START 보냄). 초안은 reviewer-hbstudio-1이 썼다.

## 수행한 검증

1. **시작 전 확인**(`reviewer.md`, Instruction-Rev 13)
   - 09:28:08에 여유 commit 11.6 GiB였다.
   - 다른 리뷰 빌드는 0개, 다른 cargo 빌드도 0개였다.
   - review worktree는 깨끗했다.
2. **시험 병합**
   - 병합할 때의 main은 b5575f9다. 지시서의 기준 8f4dd1f 뒤에 T094(`hbs_hilbench`, 대역, 접점 7 문서)가 병합된 main이고, 이 작업과 경로가 겹치지 않는다.
   - `merge --no-ff --no-edit 19e552d`. 충돌은 없다. 시험 병합 커밋은 `91f290a`, 트리는 `1303e6f2`다.
3. **gate**
   - main의 `tools\gate.ps1`을 그대로 돌렸다(`-Tree` review-2, `-ChangeBase b5575f9`, 그 안의 `-j 2`). env 출력에 `cpus=14,15`가 있다.
   - 결과: PASS, exit 0
     - 워크스페이스 모듈 19개
     - Paths 7개 승인
     - 통과한 시험 1168개
     - 09:28:09~09:34:21, 최소 여유 commit 7.5 GiB
   - 끝난 뒤 남은 프로세스는 0개다.
4. **바뀐 경로**: 7개(+595/−67)
   - `hbs_project`: `src\settings.rs`, `src\settings\{document,tests}.rs`
   - `hbs_view_settings`: `src\{lib,presentation,tests}.rs`
   - 설정 접점 문서
   - 매니페스트와 lock은 바뀌지 않았다.

## diff에서 본 것

- **키와 순서**
  - `SettingKey::CodexCli`는 enum과 `ALL`의 끝에 붙어, 기존 여덟 항목의 인덱스가 그대로다.
  - 파일 키는 `codex_cli_path`다.
  - `PATHS`는 화면·관찰 순서(Hilbench, Claude, node, 진입 파일, CLI, Copilot)다.
- **경로 자리가 순서와 섞이지 않는다**
  - `PATHS`의 자리와 `ALL`의 인덱스가 이제 다르다(Copilot은 `ALL` 7, `PATHS` 5).
  - 경로 상태를 쓰거나 읽는 곳을 모두 찾았다: `storage::observe_paths`(전체와 `only` 한 항목), `SettingsSnapshot::path`, 화면의 입력·상태·확정.
  - 모두 `PATHS`의 자리를 쓴다. 예전의 `index() - 3` 계산은 남지 않았다. 배열 길이도 `ALL.len()`·`PATHS.len()`이다.
- **Codex 판정**
  - `SettingsSnapshot::codex_availability()`는 IO 없이 마지막 경로 상태만 읽는다.
  - node·진입 파일·CLI 세 칸이 모두 `FilePresent`일 때만 `FilesPresent`다. 아니면 안 되는 칸 모두와 그 상태를 순서대로 준다.
  - 화면의 Codex 문구는 이 판정만으로 만든다. 예전의 두 칸 판정은 지웠다.
  - 설정 코드 밖에서 Codex 경로 키를 쓰는 곳은 없다.
- **값**
  - CLI의 `.exe`가 아닌 값은 `parse_item`에서 Invalid(원문과 이유)다.
  - 금지 성분·빈 값·따옴표·상대 경로는 기존 `valid_path`를 그대로 탄다.
- **화면**
  - 경로마다 포커스 핸들이 하나씩 있다(`11 + PATHS.len()`). Tab 순서와 스크롤 행(`i - 7` → 경로 행 4~9)은 입력의 `i + 4`와 맞는다.
  - 도움말에 결정 4의 다섯 가지가 있다. `CODEX_PATH`는 "연동 미검증"이다.

## 변이 시험

`cargo test -p hbs_project -p hbs_view_settings -j 2 --target-dir <review-2>\target --locked --offline --no-fail-fast`를 한 번에 하나씩 돌렸다(09:34:41~09:37:29. 시작 전 같은 확인을 다시 했다: 여유 commit 12.1 GiB, 다른 빌드 0개). 매번 `git checkout`으로 되돌렸고, 남은 프로세스는 0개다. 실패 시험이 남긴 시험 폴더(`t067-tests`의 2개, `t067-view-tests`의 4개)는 지웠다.

| 변이 | 바꾼 것 | 결과 |
|---|---|---|
| C1 | Codex 판정이 CLI 칸을 보지 않음 | 잡힘: `codex_model_reports_all_three_paths_and_every_blocking_state`, `cli_row_uses_model_verdict_and_exposes_help_rejection_and_reset` |
| C2 | CLI의 확장자 검사를 뺌 | 잡힘: `cli_invalid_file_values_and_rejected_edits_keep_raw_bytes`, 위 화면 시험 |
| C3 | `PATHS`에서 Copilot을 CLI 앞으로 | 잡힘: 위 화면 시험, `font_boundaries_invalid_steps_tab_cycle_and_unknown_virtualization` |

## 결함

없음.

## 관찰

1. **확장자가 틀렸을 때 9번만 다른 상태가 된다.**
   - 기존 `.exe` 경로(hilbench, Claude, node, Copilot)는 확장자가 틀려도 값이다. 경로 상태가 "사용 불가 · .exe 파일만 허용"이 된다(`storage.rs` 302~311행).
   - 9번은 같은 입력이 설정 값 자체의 Invalid("설정 오류")이고, 입력도 거절된다.
   - 지시서 수용 기준 2("다른 확장자 … 잘못된 값")를 글자대로 따른 것이고, 보고서가 설계 결정으로 밝혔다. 다만 같은 지시서의 "9번은 다른 경로 칸과 같은 규칙"과는 갈린다.
   - 사용자에게 보이는 차이: `claude.cmd`는 "사용 불가"지만 `codex.cmd`는 "설정 오류"이고 확정이 거절된다. 어느 쪽으로 맞출지는 설정 창 2차나 후속에서 정할 일로 보인다.
