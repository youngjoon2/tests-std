# T073 r3 리뷰
- task: T073-close-unsaved | round: 3 | reviewed_commit: d779059084c7c5a132932868527f27adad2279f3
- main_at_review: 5ac806b08b449590c76d2880a73c20c5fa62abcb | merge_tree: 5a943b69e3a1e9053f195b194060efca6623a5e0
- gate_on_merge: PASS | verdict: PASS
- reviewer: reviewer-hbstudio-1 (review worktree `D:\hbstudio-wt\review`) | 리뷰 깊이: 가벼운(r2의 시험 보강과 r3의 rebase를 한 번에)

## 수행한 검증

### 회차의 흐름

- r2(89fb58b)는 시험 파일 하나에 시험 둘을 더했다. 보고를 받은 뒤 main 5ac806b(T065 병합) 위의 시험 병합이 `crates/hbstudio/src/main.rs`에서 충돌했다. `CONFLICT T073 r2`를 보냈다.
- 매니저가 r3(rebase만)을 보냈다. 이 리뷰는 r3 커밋 하나에서 r2의 보강과 rebase를 함께 본다.

### 시작 조건과 시험 병합

- dev-b가 끝난 뒤 확인했다: 보고서 `status: done`, 보고한 커밋이 dev-b worktree의 HEAD와 같다, 작업 트리가 깨끗하다. `START T073 r3`을 보냈다.
- r3의 두 커밋(df8b80e, d779059)의 merge-base는 5ac806b다.
- main 5ac806b에 detached로 서서 d779059를 `--no-ff`로 시험 병합했다. 충돌은 없었다. 병합 트리는 5a943b69e3a1e9053f195b194060efca6623a5e0이다.
- 바뀐 경로는 r1과 같은 다섯이다. 매니페스트와 lock은 그대로다.

### rebase가 바꾼 것

- **충돌이 없던 네 파일은 r2와 바이트가 같다.** blob 해시를 비교했다: `close.rs`, `close/tests.rs`, `hbs_view_source`의 `view.rs`·`tests.rs`.
- **`main.rs`의 결과**(5ac806b 대비 diff를 읽었다)
  - T065의 조립이 그대로다: 탐색 키 등록, "폴더 열기…" 메뉴(`window.defer`로 왼쪽 영역 열기와 폴더 고르기), 왼쪽의 탐색 패널, `connect_title`과 그 구독. 이 줄들은 diff에 없다.
  - 바뀐 것은 r1과 같은 닫기 처리뿐이다.
    - `mod close`
    - `Workspace`를 `initialize`에서 만들어 `initialize_workspace`에 넘김
    - 원문 뷰를 만든 뒤 가드에 넘김
    - 메뉴 "종료"가 `request`를 거침
    - 창의 `on_window_should_close`
  - 탐색 뷰, 원문 뷰, 가드가 같은 `Workspace`를 쓴다.
- **탐색 뷰가 연 문서**(fix-r3의 요구)
  - `Workspace::open_entry`(탐색)와 `open_path`(파일 메뉴)는 같은 `open_document`로 프로젝트의 문서 목록에 넣는다. 가드는 그 목록 전부를 본다. 그래서 탐색에서 연 문서도 같은 확인을 거친다.
  - T065의 폴더 바꾸기는 미저장 문서를 자기 확인(`confirm_folder_change`의 버릴 목록)으로 다룬다. 프로젝트가 바뀌면 가드는 `Workspace`를 관찰해 새 프로젝트로 다시 맞춘다.

### gate

- 시작 전: 여유 commit 11.2 GiB. 다른 cargo·rustc가 없었다.
- main의 gate 사본을 바꾸지 않고 PowerShell 도구에서 직접 돌렸다(`-Tree` 리뷰 worktree, `-ChangeBase` 5ac806b). PASS다.
- 시험 결과 줄의 합은 888 passed, 0 failed, 0 ignored다.
- 판정 직전에도 main은 5ac806b 그대로였다.

### r2의 시험 보강

- **F1**: `discard_reports_save_failure_completed_while_confirmation_is_open`
  1. 저장 중에 닫기를 요청한다.
  2. 대화가 떠 있는 채로 실행기를 끝까지 돌린다.
  3. 그 저장이 바깥 변경으로 끝났음을 단정한다: `saving` 아님, `dirty`, 마지막 결과가 `Saved(Err(Conflict))`. 대화 본문은 그대로다.
  4. "저장하지 않고 닫기"를 고른다. 창이 닫히지 않고 본문에 파일 이름과 "바깥 변경"이 있다. "확인" 뒤에 닫힌다. 바깥 바이트가 그대로다.
  - 순서를 추정하지 않고 단정한다. r1 리뷰의 임시 시험과 같은 순서다.
- **F2**: `uncommitted_draft_actual_close_prompt_omits_save_button`
  - 줄 편집이 열린 채로 실제 닫기 콜백을 부른다.
  - prompt builder가 받은 단추가 정확히 [취소, 저장하지 않고 닫기]이고, 첫 단추가 Cancel 종류임을 단정한다.
  - 취소 뒤 입력이 그대로이고, 문서가 미저장이 아니며, 파일이 비어 있다.

### 변이

`cargo test --locked -j 2 --no-fail-fast -p hbs_view_source -p hbstudio`로 하나씩 돌렸다(PowerShell, 시작 전 여유 commit 10.6 GiB, 다른 cargo·rustc 없음).
가벼운 깊이라 r1에서 살아남은 셋만 다시 돌렸다. 끝날 때마다 원래 바이트로 되돌렸다. 시험이 실패한 변이가 남긴 `target	073-close-*` 폴더는 그 시간(21:00~21:03)에 만들어진 것만 지웠다. 끝난 뒤 worktree는 깨끗하다.

| # | 변이 | r1 | r3 |
|---|---|---|---|
| M8 | 줄 편집이 있어도 "저장하고 닫기" 단추를 둠 | 살아남음 | 잡힘(`uncommitted_draft_actual_close_prompt_omits_save_button`) |
| M12a | 묻는 동안 끝난 저장의 실패를 버림 | 살아남음 | 잡힘(`discard_reports_save_failure_completed_while_confirmation_is_open`) |
| M19 | 버리기를 고르면 묻는 동안 모은 결과를 버림 | 살아남음 | 잡힘(같은 시험) |

세 경우 모두 그 시험 하나만 실패했다(나머지 42개 ok). 보고서의 개발자 쪽 변이 결과와 같다.

## 수용 기준 대조

r1 리뷰의 대조 그대로다. 바뀐 것만 적는다.

| 기준 | 판정 | 근거 |
|---|---|---|
| 1 경계 | 확인됨 | 새 기준 5ac806b 대비 다섯 경로. gate의 경로 단계 PASS |
| 11 저장 중 | 확인됨 | 묻는 동안 끝난 저장의 실패도 시험이 지킨다(F1 해결) |
| 13 확정 전 줄 편집 | 확인됨 | 실제 대화에 "저장하고 닫기"가 없다는 것을 시험이 지킨다(F2 해결) |
| 16 시험·gate | 확인됨 | 시험 병합의 gate PASS(888) |

## 결함

없다.

## 이전 결함의 상태

| 결함 | 상태 | 근거 |
|---|---|---|
| F1 [주요] 묻는 동안 끝난 저장 실패의 시험 공백 | 해결 | 새 시험. M12a·M19가 그 시험에서 잡힌다 |
| F2 [경미] 줄 편집 중 실제 대화의 단추 | 해결 | 새 시험. M8이 그 시험에서 잡힌다 |

## 지시서의 문제

없다.

## 확인하지 못한 것과 이유

- r1 리뷰와 같다. 실제 TaskDialog의 키와 기본 단추, native 닫기 다섯 길, 실제 IME, 프로세스 회수는 사용자 점검표의 몫이다.
- 가벼운 깊이라 두 번째 맥락은 다시 돌리지 않았다. 파일을 다루는 시험 코드는 r1과 같고, r1에서 두 맥락 모두 통과했다.
- 점검표의 실행 파일과 SHA는 r1 보고서의 것이다. rebase 뒤의 실행 파일은 매니저가 부탁할 때 만든다.

## gate 출력

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 18 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
licenses ok, sources ok
[gate] START paths
[gate] Paths: 5 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

시험 결과 줄의 합: 888 passed, 0 failed, 0 ignored.
