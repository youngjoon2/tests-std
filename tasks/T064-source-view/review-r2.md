# T064 r2 리뷰
- task: T064-source-view | round: 2 | reviewed_commit: 826a6623e6ae963e2f19cfdd1d5f2eea5f50b1e6
- main_at_review: 3100ed9ae874a820165c900276059a113f4fb985 | merge_tree: 51dc0f8da7751f5f54b9959bf148e726aa0f5b08
- gate_on_merge: PASS | verdict: 수정 필요
- reviewer: reviewer-hbstudio-1 (review worktree `D:\hbstudio-wt\review`)

이 작업의 첫 리뷰다. r1은 기준 커밋에 T061이 없어 바로 멈췄다. brief-v2가 기준을 main 2f99783으로 바꾸고 결정 8에 T058 리뷰의 관찰 둘을 더했다.

## 수행한 검증

### 시험 병합과 gate

- main 3100ed9에 detached로 서서 826a662를 `--no-ff`로 시험 병합했다. 충돌은 없었고, 병합 트리는 51dc0f8da7751f5f54b9959bf148e726aa0f5b08다.
- main의 gate 사본을 `brief-v2.md`로 돌렸다(PowerShell 도구 직접, 16:33:45~16:36:33). PASS다. 시험 결과 줄 751개가 모두 ok이고 FAILED는 0이다. 판정 직전에도 main은 그대로였다.
- **바뀐 경로.** 17개이고 모두 수정 가능 경로 안이다.
  - 새 패키지 `hbs_view_source`(매니페스트, `NOTICE.md`, `LICENSE-GPUI-APACHE`, `README.md`, 소스 다섯)
  - `hbs_project`의 `src/lib.rs` 한 줄, `src/workspace.rs`, `src/workspace/tests.rs`
  - `hbstudio`의 매니페스트와 `main.rs`
  - members, lock, 접점 2 문서 11절
- **의존.**
  - `hbs_view_source`의 일반 의존은 gpui, `hbs_ui`, `hbs_project`, `hbs_doc` 넷이고, dev 의존은 gpui `test-support`다.
  - `hbstudio`에 `hbs_view_source`와 `hbs_project`가 더해졌다.
  - lock은 새 패키지 항목과 `hbstudio`의 두 연결뿐이다. `hbs_project` 매니페스트는 그대로다.
- **두 번째 맥락.**
  - Git Bash → `powershell.exe`에서 백업·복원 권한이 "사용"인 것을 확인했다. 그 맥락에서 `cargo test --locked -j 4 --no-fail-fast -p hbs_view_source -p hbs_project`를 돌렸다.
  - 90개와 17개가 모두 통과했다. 직접 실행과 같다.
  - 시험이 CSV를 만들고 지우며, 저장 실패를 공유 0의 handle로 만든다. 그래서 돌렸다.
  - 끝난 뒤 `target\t064-*`는 0개였다.

### 매니저가 짚은 것

| 항목 | 확인한 것 |
|---|---|
| render 안의 일 | 패널 render는 스냅샷의 플래그와 알림만 읽는다. 줄 render(`line_element`)가 하는 일: 그 줄의 원문을 앞 512 scalar까지 자르기(`preview`), 준비된 `LineIndex`에서 그 줄의 값 읽기. 문서 전체 순회, 해석, 정렬, IO가 없다. 숨은 입력 판정은 마지막 프레임에 그린 행(보이는 수)만 훑는다 |
| 준비 | `LineIndex::prepare`(줄 종류, 진단 문구, 행 순서와 위치)는 백그라운드 실행기에서 stamp마다 한 번 돈다. 게시와 읽기(`current_index`) 둘 다 stamp를 견준다. 스냅샷이 바뀌면 앞 준비는 바로 버리고 백그라운드에서 놓는다 |
| 포그라운드의 편집 계산 | 다음은 상수나 이진 탐색 비용이다: `insert`, `delete`, `move_line`(이웃 행의 끝 줄을 `partition_point`로 찾음), 줄 편집의 `Replace`. 모든 편집은 `OpenDocument::submit`이고, 그 줄을 보인 스냅샷의 stamp를 `base`로 보낸다 |
| 바인딩 등록 의무 | `hbs_view_source::install_keymap`의 바인딩 열 개는 모두 문맥(`SourceList`, `SourceCommands`)이 있다. `main.rs`는 셸 `install_keymap` → 이 뷰 → `install_text_input_keymap`의 순서로 부른다. 생성자와 render에서 바인딩을 더하지 않는다. F5/F6/F9/F10/F11과 셸 `KEYMAP`의 키(Ctrl+Alt+방향, Ctrl+Alt+M, Tab)를 쓰지 않는다. 편집 중에는 패널과 목록의 문맥이 `SourceEditing`/`SourceEditingList`로 바뀐다(결정 8 v2) |
| 파일 IO | 제품 코드에 없다. 열기는 `Workspace::open_path` → `Project::open`이고, 저장·감지·다시 읽기는 `submit`이다. 파일 고르기는 gpui `prompt_for_paths`다 |
| 점검표의 시간 | 보고서는 약 9분 30초로 잡았다. 항목은 지시서 기준 20의 목록을 모두 덮는다. 다른 프로그램에서 파일 고치기, 읽기 전용 파일, 높은 DPI가 있어 10~15분이면 될 것으로 본다(관찰 1) |

### 바이트를 바꾸는 계산을 읽은 것

- **줄 편집**
  - `Line::content`(줄바꿈 제외)의 `Replace` 하나다. 같은 값이면 보내지 않는다.
  - Stale이면 입력이 남는다.
- **파일 끝에 넣기**
  - 끝 줄바꿈이 없으면 기존 바이트 뒤에 구분자, 새 값, 새 줄의 줄바꿈을 붙인다. 기존 바이트는 그대로다.
  - 고른 줄에도 앞 줄에도 줄바꿈이 없으면 LF/CRLF를 고르게 한다.
- **행이 아닌 줄의 옮기기.** 지우기와 넣기 두 `Replace`를 한 요청으로 보낸다. 다음 셋을 손으로 따라가 맞음을 확인했다.
  - 아래로 옮기는 넣기 위치(`second.end - 줄 길이`)
  - 위로 옮기는 넣기 위치(`first.start`)
  - 개행 없는 마지막 줄을 건널 때의 구분자
- **BOM.** 줄 span이 BOM을 빼므로 맨 앞에 넣어도 BOM 뒤다.

### 변이

하나씩 걸고 `cargo test --locked -j 4 --no-fail-fast -p hbs_view_source -p hbs_project`로 돌렸다(PowerShell 직접). 끝날 때마다 원래 바이트로 되돌렸다.

변이를 돌린 뒤의 정리:
- 실패한 변이 시험이 남긴 시험 폴더 13개(16:37~16:40에 만들어진 `target\t064-*`)를 지웠다.
- `git status --porcelain`은 비어 있다.
- 실행 기록은 지웠다.

| # | 변이 | 결과 |
|---|---|---|
| S1 | 끝 줄바꿈 없는 파일 끝에 넣을 때 구분자를 빼기 | 잡힘 |
| S2 | 다른 stamp의 준비 값으로 그리기 | 잡힘 |
| S3 | 같은 값으로 확정해도 편집을 보내기 | 잡힘 |
| S4 | 줄 편집을 `base: None`으로 보내기 | 잡힘(2개) |
| S5 | 편집 중에도 패널 문맥을 `SourceCommands`로 두기 | **살아남음**(F2) |
| S6 | 창 활성화 때 감지를 보내지 않기 | 잡힘 |
| S7 | 프로젝트를 바꿔도 보이는 문서를 남기기 | 잡힘 |
| S8 | 닫힌 문서를 보이는 문서로 남기기 | 잡힘(2개) |
| S9 | `open_path` 완료에서 "마지막 요청" 검사(토큰 비교)를 늘 참으로 | **살아남음**(F1) |
| S10 | 줄 원문의 앞 512 scalar 한도를 풀기 | 잡힘 |
| S11 | 행이 아닌 줄을 아래로 옮길 때 넣는 자리를 원래 자리로 | 잡힘 |
| S12 | 새 줄의 줄바꿈에서 앞 줄로 넘어가는 규칙을 빼기 | 잡힘 |
| S13 | 행을 아래로 옮길 때 다음 행 앞으로(제자리) | 잡힘 |

## 수용 기준 대조

| 기준 | 판정 | 근거 |
|---|---|---|
| 1·2 경계 | 확인됨 | 위의 의존과 파일 IO |
| 3 원문 그대로 | 확인됨 | 그리기 기록 시험(보고서). S10 |
| 4 5만 줄 가상화 | 확인됨 | 처음·가운데·끝에서 만든 행이 40 미만 |
| 5 긴 줄 | 확인됨 | 512 scalar와 잘림 표시, 입력창의 전체 값. S10 |
| 6 낡은 진단 | 확인됨 | S2 |
| 7 열린 문서 없음, 열기 실패 | 확인됨 | 보고서의 시험. S8 |
| 8·9 줄 편집과 Stale | 확인됨 | 앞뒤 바이트 비교. S3·S4 |
| 10 넣기·지우기·옮기기 | 확인됨 | S1·S11·S12·S13 |
| 11 공통 이력 | 확인됨 | SetCell과 같은 이력, 편집 중 되돌리기 없음 |
| 12~14 미저장, 저장, 바깥 변경 | 확인됨 | 시험 시각 600초에도 디스크 불변, 저장 세 결과, 활성 사건 하나당 감지 하나. S6. 두 번째 맥락에서도 같다 |
| 15 열린 프로젝트와 보이는 문서 | 확인됨 | S7·S8 |
| 16 파일 열기 | 부분 | 첫 파일의 root, 같은 문서, 실패 원인은 확인됨. 보고서가 이 기준의 근거로 든 "늦은 열기 완료의 격리"는 시험이 한 완료 순서만 본다(F1) |
| 17 공유 선택 | 확인됨 | 보고서의 시험 |
| 18 키 바인딩 | 확인됨 | 위의 등록 의무. 조합 중 보호 시험. 비조합 입력 중의 문맥 제거는 F2 |
| 19 `hbstudio` | 확인됨 | Workspace 생성, 메뉴 한 줄, 패널 한 줄, 키 등록 한 줄. 기존 시험 통과 |
| 20 점검표 | 확인됨 | 관찰 1 |
| 21·22 | 확인됨 | 위 |

## 결함

### F1 주요: "마지막 열기 요청만 게시한다"는 접점의 약속을 시험이 반쯤의 순서에서 잡지 못한다

- **위치**
  - `crates/hbs_project/src/workspace/tests.rs`의 `concurrent_open_uses_latest_choice_and_project_switch_rejects_old_completion`(98행~)
  - `crates/hbs_project/src/workspace.rs`의 `open_path` 완료 검사(토큰 비교)
- **어긴 것**
  - 접점 2 문서 11절의 약속: "동시에 여러 open_path를 요청하면 마지막 요청만 visible·열기 오류를 게시한다. 앞 요청…의 완료는 `Superseded`다"
  - 보고서는 이것을 기준 16의 근거로 들었다.
  - U5(T065)가 이 약속을 쓴다(나무에서 연달아 고르기).
  - TS-1
- **실패 방식**
  - 그 시험은 `TestAppContext::single()` 하나의 실행 순서만 본다. 거기서는 뒤 요청이 먼저 끝난다. 그러면 토큰 검사가 없어도, 앞 요청이 끝날 때 열기 상태가 이미 비어 있어 `Superseded`가 된다.
  - 반대 순서(앞 요청이 먼저 끝남)에서 토큰 검사가 없는 경우:
    - 앞 요청이 보이는 문서를 게시하고 열기 상태를 비운다.
    - 그 뒤 끝난 뒤 요청은 `Superseded`가 된다.
    - 최종 결과는 사용자가 먼저 고른 파일이다.
  - 변이 S9(토큰 비교를 늘 참으로)가 gate의 시험 전부를 통과한다.
- **재현**
  - 시험 파일 끝에 같은 두 열기를 실행기 seed 0~63으로 반복하는 임시 시험을 붙였다(`TestAppContext::build(gpui::TestDispatcher::new(seed), None)`. 나머지는 위 시험의 앞부분과 같다). 각 seed에서 다음을 셌다: 앞 요청이 `Superseded`이고 뒤 요청의 문서가 보이는지
  - 원래 코드: 64개 모두 그렇다.
  - S9: 31개만 그렇다. 나머지 33개(seed 1, 2, 3, 5, 8, …)는 앞 요청이 성공하고 뒤 요청이 실패해, 처음 고른 파일이 보인다.
  - 임시 시험과 변이는 되돌렸다.
- 지금의 코드는 64개 순서 모두에서 맞게 동작한다. 결함은 약속을 지키는 검사를 시험이 잡지 못하는 것이다.

### F2 경미: 비조합 입력 중의 문서 단축키 문맥 제거를 시험이 구분하지 못한다

- **위치**
  - `crates/hbs_view_source/src/tests.rs`의 `input_context_excludes_document_shortcuts_and_composition_actions`
  - `src/render.rs`의 패널 `key_context`
- **어긴 것:** 결정 8(v2) "뷰 바인딩의 문맥에서 입력창을 빼고"
- **실패 방식**
  - 변이 S5(편집 중에도 패널 문맥을 `SourceCommands`로 둠)가 통과한다.
  - 그 변이에서는 입력창에서 Ctrl+Z 등을 누르면 뷰의 동작이 불린다. 다만 각 동작이 입력 중임을 보고 거절하므로 문서는 바뀌지 않는다.
  - 관찰되는 차이는 "먼저 입력을 확정하거나 취소하세요" 알림이 뜨는 것뿐이다. 시험은 문서의 stamp·바이트·저장 중만 단정한다.
- 문서가 바뀌지 않는 것은 시험이 잡는다. 그래서 영향은 알림 하나다.

## 이전 결함의 상태

없음(첫 리뷰).

## 지시서의 문제

없음.

## 관찰(결함 아님)

1. **점검표의 경로.** 점검표의 실행 파일(`D:\hbstudio-wt\dev-a\target\debug\hbstudio.exe`)과 가짜 파일 넷은 dev-a의 `target` 아래에 있고 커밋되지 않았다. 사용자가 보기 전에 그 worktree를 다음 작업에 쓰면 exe와 파일이 바뀌거나 지워질 수 있다.
2. **입력을 보관해 둔 동안**(스크롤로 숨었거나 문서가 바뀜)에는 저장·되돌리기·넣기 같은 문서 조작이 모두 막힌다. 다시 열거나 버려야 풀린다. README에 적혀 있다. 사용자 점검 때 알아 둘 만하다.
3. **T065(U5)의 가정과 대조**
   - T065 지시서는 다음을 가정한다.
     - 이 작업이 프로젝트를 바꾸는 길을 준다.
     - 열기 순서가 모델 쪽에 있다.
   - 실제 표면이 그 가정과 맞다.
     - `Workspace::set_project`, `show_document`, `open_path`가 모두 `hbs_project`에 있다.
     - 파일 고르기만 뷰(`prompt_open`)에 있다.
   - 첫 파일의 읽기에 실패하면 만든 프로젝트가 남는다(11절에 적혀 있다). T065의 "목록을 먼저 읽는다"와는 다른 길이므로 충돌하지 않는다.

## 확인하지 못한 것과 이유

- **실제 창에서의 동작.** 확인하지 못한 것: 한글 IME 조합과 후보 창, Windows 파일 고르기 창, 글꼴 대체, 높은 DPI, 넘겨 보기의 체감. 창 없는 시험으로는 볼 수 없다. 사용자 점검표로 넘어간다.
- **실제 hilbench.** 이 작업은 hilbench를 쓰지 않는다. 화면의 진단은 hbs_doc의 것이고, hilbench 검사가 아니다.
- **측정하지 않은 성능.** 5만 줄에서 만든 행의 수만 확인했다. 프레임 시간은 재지 않았다.

## gate 출력

main의 사본(`D:\hbstudio\tools\gate.ps1`)을 PowerShell 도구에서 직접 돌렸다. 시험 병합 트리는 51dc0f8d, `-Brief ...\brief-v2.md -ChangeBase 3100ed9ae874a820165c900276059a113f4fb985`다. 시험 줄은 줄였다(751개 모두 ok):

```text
[gate] START inputs
[gate] Brief=D:\hbstudio-wt\coord\tasks\T064-source-view\brief-v2.md; change-base=3100ed9ae874a820165c900276059a113f4fb985
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc; tree=D:\hbstudio-wt\review
[gate] START format
[gate] START clippy
[gate] START tests
[gate] START dependencies
[gate] Architecture: 14 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
[gate] START paths
[gate] Paths: 17 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```
