# T067 리뷰(r2 커밋의 첫 리뷰)
- task: T067-settings | round: 2 | reviewed_commit: 586f4f03f6a8f30938c69d814220b927fdd92bfb
- main_at_review: 70e5b204506611681028ea4651c85d42ae01bfc9 | merge_tree: 70d6dde7b91ac779d559d536d3fca2eb0f1c0d9f | conflict: 없음
- gate_on_merge: PASS | verdict: PASS
- reviewer: reviewer-hbstudio-2 (review worktree `D:\hbstudio-wt\review-2`)
- 대상: r1 커밋을 6dc4db0 위로 rebase한 커밋 하나다(`fix-r2.md`). 내용은 `report-r1.md`와 같다. 시험 병합은 T070 병합(39434a0) 전의 main 70e5b20 위에서 했다(매니저의 안내대로 판정 뒤 재게이트).
- `-ChangeBase`: `reviewer.md` 3절 5단계대로 시험 병합의 main(70e5b20)을 주었다. 6dc4db0을 주면 그 사이의 T069·문서 커밋이 이 작업의 변경으로 잡힌다.

## 수행한 검증

1. **시험 병합과 gate**
   - 시작 전 여유 commit은 13.4 GiB였다(8 GiB 이상). review worktree는 깨끗했다.
   - `switch --detach 70e5b20`, `merge --no-ff --no-edit 586f4f0`. 충돌은 없다. 시험 병합 커밋은 `b56f7d9`, 트리는 `70d6dde7`이다.
   - main의 gate 사본으로 돌렸다. 같은 PowerShell 호출 안에서 `env.ps1`이 `hbstudio env OK`를 냈다.
   - 결과: PASS, exit 0
     - 워크스페이스 모듈 16개
     - Paths 16개 승인
     - 통과한 시험 813개(`hbs_project` 109, `hbs_view_settings` 5, 견본 1 포함)
     - 18:28:11~18:30:46(154초), 최소 여유 commit 7.4 GiB
   - 끝난 뒤 남은 프로세스는 0개다.
2. **바뀐 경로**: 16개(+3400 −1)
   - `hbs_project`: 새 `settings.rs`, `settings\{document,service,storage,tests}.rs`, `lib.rs`의 `pub mod settings;` 한 줄
   - `hbs_project` 매니페스트: Windows `windows` feature에 `Win32_UI_Shell` 하나
   - 새 `crates\hbs_view_settings\**`, 새 접점 문서 `hbs_project_settings.md`
   - 루트 members 한 줄, lock의 `hbs_view_settings` 항목
   - 새 외부 패키지는 없다. `hbs_ui`, `hbs_shell`, `hbstudio`, 다른 뷰, `hbs_project`의 설정 밖 모듈은 바뀌지 않았다.

## 두 실행 맥락(지시서 "그 밖의 제약", WU-10)

| 맥락 | 무결성, 권한 | `cargo test -p hbs_project -p hbs_view_settings` |
|---|---|---|
| PowerShell 도구 직접(gate) | High. SeBackupPrivilege·SeRestorePrivilege Disabled | 109 / 5 / 견본 1. 모두 ok |
| Git Bash에서 띄운 `powershell.exe` | High. 두 권한 사용 | 같은 수, 모두 ok(18:31:25~18:31:45) |

결과가 갈리지 않는다. 읽기는 `OPEN_REPARSE_POINT`만 쓰고 백업 의도 플래그가 없다. 임시 파일 쓰기도 플래그 0이다(`storage.rs`).

## 물은 것

1. **설정은 여덟 개뿐이다**(ADR 0011, ST-1~ST-6, ADR 0013 결정 5).
   - `SettingKey::ALL`은 여덟 개다: `theme`, `ui_font_size`, `buffer_font_size`, `hilbench_path`, `claude_path`, `codex_node_path`, `codex_entry_path`, `copilot_path`.
   - 판·schema 키가 없다. 창·패널·최근 폴더·에이전트 같은 UI 상태 항목도 없다.
   - 프로필·플러그인·bench 경로 같은 키는 없다. 설정 코드와 뷰에서 `profile`, `plugin`을 찾은 결과는 0건이다. 모르는 키는 "이 버전이 모르는 설정"으로 보존될 뿐 설정이 되지 않는다.
2. **파일 자리**(ST-6)
   - `known_folders()`가 `SHGetKnownFolderPath(FOLDERID_RoamingAppData / FOLDERID_LocalAppData, KF_FLAG_DONT_VERIFY)`로 얻는다. 결과가 절대 경로가 아니면 오류다.
   - 설정 코드에 `std::env`나 PATH 읽기가 없다. 견본은 격리 폴더를 정하려고 `current_exe`만 쓴다(결정 13).
   - 조회 실패는 `SettingsProblem::Location`이고 다른 자리로 대신하지 않는다(결정 2).
3. **원문 보존**
   - 값을 바꾸면 그 값 토큰만, 넣고 빼면 그 키와 이웃한 쉼표만 바뀐다(접점 문서와 보고서의 규칙).
   - 모르는 키, 다른 항목의 잘못된 값, BOM, CRLF, 공백, 한글은 그대로다. `bytes_outside_changed_value_survive_bom_crlf_unknown_invalid_and_korean`이 손으로 쓴 기대 바이트로 단정한다.
   - 주석은 결정 3대로 구문 오류다. 그래서 그 파일은 깨진 파일로 다뤄지고 쓰이지 않는다. 주석이 지워지는 길이 없다.
4. **깨진 설정 파일**
   - 비 UTF-8, 빈 파일, 구문 오류, `//` 주석, 끝 쉼표, 최상위 배열, 같은 키 둘, 1 MiB 초과에서 원인(구문은 줄과 발췌)이 보인다. 바꾸는 조작은 이유와 함께 비활성이고, 어떤 조작 뒤에도 바이트가 그대로다(`broken_files_block_every_edit_and_keep_original_bytes`).
   - 쓰기를 막는 곳은 세 겹이다(변이 B1의 결과).
     - 패널이 조작을 비활성으로 둔다.
     - 서비스의 `editable()` 검사가 있다.
     - 깨진 파일을 읽으면 문서가 `None`이 된다.
   - 자리가 폴더·링크·hard link가 여럿인 파일이면 "일반 파일이 아님"이고, 그것을 바꾸지 않는다.
5. **화면의 상태 구분**
   - 보고서의 표대로 다음을 각각 다른 문구로 보인다. 아이콘은 Info/Warning/Error이고, 키트에 금지 표시 아이콘이 없어서 고른 것이다.
     - 읽는 중, 비었음(모양은 기본값)
     - 잘못된 모양(기본값으로 그림), 잘못된 경로("사용 불가(설정 오류)")
     - 깨진 파일, 사용 불가, 모르는 설정
     - 파일 있음과 "실행해 보지 않았다"
     - 저장 중, 저장됨, 저장 안 됨, 바깥 변경, 다시 읽기로 버림
   - `status_item_exposes_invalid_broken_conflict_unavailable_and_unsaved`가 상태 표시줄 항목의 다섯 경우를 단정한다.
   - 실제 색과 모양은 사용자 확인이다.

## 그 밖의 확인

- **포그라운드**
  - 읽기, 해석, 경로 관찰, 쓰기는 서비스의 `background_spawn` 작업자 하나(FIFO)에서 한다. 포그라운드는 게시만 한다.
  - 패널의 render는 미리 만든 `presentation`과 스냅샷을 읽고, 모르는 키는 `VirtualList`로 그린다(1천 개에서 만든 행 30개 미만).
- **경로**
  - 잘못된 값은 기본 위치를 쓰지 않는다.
  - 확장자는 `.exe`이고 Codex 진입 파일만 `.js`다. ASCII 대소문자는 무시한다. `.cmd`·`.bat`은 사용 불가이고 그 이유가 보인다.
  - Codex는 두 경로가 모두 있어야 쓸 수 있고, 진입 파일 옆의 node로 대신하지 않는다.
- **글꼴 범위**: `hbs_project`의 `FONT_MIN`·`FONT_MAX`(12·24)를 `hbs_view_settings`의 시험이 키트의 `FontSize::MIN/MAX`와 대조한다(결정 7의 "두 곳이면 시험이 대조").

## 변이 시험

`cargo test -p hbs_project -p hbs_view_settings -j 4 --locked --offline --no-fail-fast`를 한 번에 하나씩 돌렸다(PowerShell 도구 직접, 18:31:55~18:33:23. 시작 전 여유 commit 12.9 GiB). X2만 따로 `-p hbs_project --lib settings`로 돌렸다. 매번 `git checkout`으로 되돌렸고, 남은 프로세스는 0개였다.

| 변이 | 바꾼 것 | 결과 |
|---|---|---|
| C1 | 같은 키 둘을 받음 | 잡힘: `broken_files_block_every_edit_and_keep_original_bytes` |
| P1 | 잘못된 경로 값을 비었음처럼 | 잡힘: `invalid_paths_never_use_default_file` |
| P2 | 확장자 검사를 뺌 | 잡힘: `codex_requires_both…`, `paths_are_observed_only…` |
| F1 | 글꼴 범위를 11~25로 | 잡힘: 모델 시험 하나와 화면 시험 둘 |
| B1 | 서비스의 깨진 파일 편집 검사를 뺌 | 살아남음. 깨진 파일이면 문서가 `None`이라 둘째 겹이 막는다(위 4) |
| X1 | 쓰기 첫 바깥 변경 검사를 뺌 | 살아남음. 교체 직전의 둘째 검사가 막는다 |
| X2 | 바깥 변경 검사 둘을 모두 뺌 | 잡힘: `external_edit_is_reloaded_without_overwrite` |
| R1 | 읽기 전용 검사를 뺌 | 살아남음. 읽기 전용 파일을 바꾸는 rename을 OS가 거절해 같은 "저장 안 됨"과 원본 유지가 된다 |

살아남은 셋은 같은 성질을 지키는 겹이 하나 더 있어서다. 시험이 지키는 성질(파일을 쓰지 않음, 바깥 변경을 덮지 않음, 원본 유지)은 그대로 잡힌다.

## 결함

없음.

## 관찰

1. **겹으로 지키는 셋의 첫 겹은 시험이 따로 지키지 않는다**(B1, X1, R1).
   - 지금 동작은 맞다.
   - R1은 OS의 rename 거절에 기댄다. 읽기 전용 검사가 없어도 결과가 같다면, 그 검사는 원인 문구("설정 파일이 읽기 전용임")를 주는 역할만 한다. 원인 문구까지 시험하면 첫 겹도 지켜진다.
2. **기본 위치 가정의 제안**(보고서의 "연동 미검증으로 둔 가정")은 `assumed-contract.md`에 넣을지 매니저가 정할 일이다. `%LOCALAPPDATA%`와 known folder가 다를 수 있다는 점이 화면 문구에도 "연동 미검증"으로 보이는지는 점검표에서 함께 보면 좋겠다.
3. symlink·junction 생성 시험은 없고, reparse 거절은 코드로만 확인했다(보고서). 이 PC의 세션은 모두 관리자여서 시험으로 만들 수는 있지만, 지시서가 요구하지 않았다.
4. 사용자 점검표는 15분 짜리 일곱 항목이다(지시서 상한 15분). 견본 exe는 dev-a worktree의 release 빌드다.
