# T064 r4 리뷰(세 번째 리뷰)
- task: T064-source-view | round: 4 | reviewed_commit: 29da6b1b1a6379a8ba905ddb3ac0c09bef2887b1
- main_at_review: 73713b63fe575090ac196b953541717c3ab2b416 | merge_tree: 71175a1588c37170be8562ab99815f17638e48c7
- gate_on_merge: PASS | verdict: PASS
- reviewer: reviewer-hbstudio-1 (review worktree `D:\hbstudio-wt\review`)

리뷰 r2 다음 회차다.
- r3(`report-r3.md`, 커밋 b99372f)은 r2의 F1·F2를 시험 파일 둘로 고쳤다.
- r4(`report-r4.md`)는 그것을 main 73713b6 위로 rebase만 했다(`fix-r4.md`).
- 파일 이름은 매니저의 요청대로 `review-r3.md`다(세 번째 리뷰).

## 수행한 검증

### 시험 병합과 gate

- 시작 전 여유 commit은 12.4 GiB였다.
- main 73713b6에 detached로 서서 29da6b1을 `--no-ff`로 시험 병합했다. 충돌은 없었고, 병합 트리는 71175a1588c37170be8562ab99815f17638e48c7다.
- main의 gate 사본을 `brief-v2.md`와 `-ChangeBase 73713b63fe575090ac196b953541717c3ab2b416`로 돌렸다(PowerShell 도구 직접, 18:06:03~18:09:01). PASS다. 시험 결과 줄 785개가 모두 ok이고 FAILED는 0이다. 판정 직전에도 main은 그대로였다.
- **바뀐 경로.** 17개이고 r2와 같은 목록이다.

### rebase가 바꾼 것

- **r3의 시험 커밋.** b99372f와 29da6b1 각각의 커밋 자체의 diff가 바이트까지 같다.
- **코드와 문서.** r3(b99372f)과 r4(29da6b1) 사이에 다음이 차이 없다: `crates/hbs_view_source`, `crates/hbstudio/src`, `hbs_project`의 `workspace.rs`·`workspace/tests.rs`.
- `git range-diff`에서 r2 커밋의 차이는 새 기준의 주변 문맥뿐이다:
  - members에 `hbs_view_diagram`이 함께 있다.
  - 접점 2 문서는 T063이 더한 문단 옆에 11절이 붙는다.
- **lock.** main과의 차이는 새 패키지 `hbs_view_source` 항목과 `hbstudio`의 두 연결(`hbs_project`, `hbs_view_source`)뿐이다. 외부 패키지는 그대로다.

### 이전 결함의 확인

| r2 결함 | 고친 것 | 확인 |
|---|---|---|
| F1 주요: 동시 열기 시험이 한 완료 순서만 본다 | `concurrent_open_uses_latest_choice_in_both_completion_orders`가 고정 seed 0과 1에서 시험 실행기를 한 작업씩 진행하며, 완료된 순서 자체(seed 0은 뒤→앞, seed 1은 앞→뒤)를 단정한다. 각 완료 직후 단정하는 것: 보이는 문서, 열기 진행 여부, 오류 없음. 마지막에 그 문서의 바이트를 견준다. sleep이나 시간 대기가 없다. 실행기의 순서가 바뀌어 두 사례가 같아지면 순서 단정이 실패한다 | 변이 S9(토큰 비교를 늘 참으로)가 이 시험에서 실패한다. 프로젝트 교체 쪽(S7)은 나눠진 `invalid_open_and_project_switch_reject_old_completion`이 잡는다 |
| F2 경미: 입력 중 문서 단축키 문맥 제거를 구분하지 못한다 | 입력 중에 문서 단축키 아홉 개를 하나씩 보낸다. 키마다 단정하는 것: 알림 없음, stamp·원문 불변, 저장 중 아님, 입력값 보존 | 변이 S5(편집 중에도 `SourceCommands` 문맥)가 이 시험에서 실패한다 |

- 변이는 r2와 같은 스크립트로 하나씩 걸었다. `cargo test --locked -j 4 --no-fail-fast -p hbs_view_source -p hbs_project`로 돌렸다(PowerShell 직접, 여유 commit 12.0 GiB). 끝날 때마다 원래 바이트로 되돌렸다.
- 실패한 변이 시험이 남긴 시험 폴더 셋(18:09에 만들어짐)과 실행 기록은 지웠다. `git status --porcelain`은 비어 있다.
- **두 번째 맥락**(백업 권한)은 이번에 다시 돌리지 않았다. 제품 코드가 r2와 같고, 이번 회차의 시험은 파일 IO를 새로 더하지 않았다. r2 리뷰에서 같은 코드가 두 맥락에서 같은 결과였다.

## 수용 기준 대조

r2 리뷰의 대조 그대로다. 그때 "부분"이던 기준 16(늦은 열기 완료의 격리)은 이제 확인됨이다(위 F1).

## 결함

없음.

## 이전 결함의 상태

| 결함 | 상태 |
|---|---|
| F1 주요 | 해결 |
| F2 경미 | 해결 |

## 지시서의 문제

없음.

## 관찰(결함 아님)

1. **점검표의 경로.** r2 리뷰 관찰 1 그대로다. 점검표의 실행 파일과 가짜 파일 넷은 dev-a의 `target` 아래에 있고 커밋되지 않았다. dev-a는 지금 다음 작업을 빌드하고 있다. 사용자 점검 전에 그 exe가 다른 브랜치의 빌드로 바뀌었을 수 있다.
2. **T065와의 대조.** r2 리뷰 관찰 3 그대로다. `set_project`, `show_document`, `open_path`가 모델 쪽에 있다.

## 확인하지 못한 것과 이유

- **실제 창에서의 동작.** 확인하지 못한 것: 한글 IME, Windows 파일 고르기 창, 글꼴 대체, 높은 DPI, 넘겨 보기의 체감. 창 없는 시험으로는 볼 수 없다. 사용자 점검표로 넘어간다.
- **측정하지 않은 성능.** 프레임 시간은 재지 않았다.

## gate 출력

main의 사본(`D:\hbstudio\tools\gate.ps1`)을 PowerShell 도구에서 직접 돌렸다. 시험 병합 트리는 71175a15, `-Brief ...\brief-v2.md -ChangeBase 73713b63fe575090ac196b953541717c3ab2b416`다. 시험 줄은 줄였다(785개 모두 ok):

```text
[gate] START inputs
[gate] Brief=D:\hbstudio-wt\coord\tasks\T064-source-view\brief-v2.md; change-base=73713b63fe575090ac196b953541717c3ab2b416
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc; tree=D:\hbstudio-wt\review
[gate] START format
[gate] START clippy
[gate] START tests
[gate] START dependencies
[gate] Architecture: 15 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
[gate] START paths
[gate] Paths: 17 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```
