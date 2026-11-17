# T068 r1 리뷰
- task: T068-kit-combobox | round: 1 | reviewed_commit: ba2a20f1d3898be7e4eeefe361a459666b7911aa
- main_at_review: 863639d8bc3f8f79ee30cc2fe1c372b0d3bbb58b | merge_tree: 9b2eac317c4ff5349bdf6bafc1f0ad447b0fb8e0
- gate_on_merge: PASS | verdict: PASS
- reviewer: reviewer-hbstudio-1 (review worktree `D:\hbstudio-wt\review`)

## 수행한 검증

### 시험 병합과 gate

- 시작 전 여유 commit은 12.5 GiB였다.
- main 863639d에 detached로 서서 ba2a20f를 `--no-ff`로 시험 병합했다. 충돌은 없었고, 병합 트리는 9b2eac317c4ff5349bdf6bafc1f0ad447b0fb8e0다.
- main의 gate 사본을 PowerShell 도구에서 직접 돌렸다(17:45:22~17:47:56). PASS다. 시험 결과 줄 764개가 모두 ok이고 FAILED는 0이다. 판정 직전에도 main은 그대로였다.
- **바뀐 경로.** 7개이고 모두 수정 가능 경로 안이다: `crates/hbs_ui`의 `NOTICE.md`, `examples/gallery.rs`, `src/combobox.rs`(새), `src/combobox_tests.rs`(새), `src/lib.rs` 한 줄, `src/text_input.rs`, 그리고 접점 3 문서. 매니페스트와 lock은 그대로다.
- **두 번째 맥락**은 돌리지 않았다. 파일을 다루는 코드가 없다.

### 매니저가 짚은 것

| 항목 | 확인한 것 |
|---|---|
| 조합 중의 키 | 콤보박스의 키 리스너는 맨 앞에서 입력창의 `blocks_composite_keys()`(조합 중이거나 포커스 이전 대기)를 읽는다. 참이면 전파를 끊지 않고 돌아간다. `open()`과 `choose()`도 같은 상태를 본다. 변이 C1(리스너의 이 검사를 뺌)은 시험 셋에 잡혔다. C2(이전 대기를 빼고 조합만 봄)는 하나에 잡혔다 |
| 저절로 고르지 않음 | 여는 때와 새 후보 묶음 때 강조가 없다. 강조가 없으면 Enter는 입력 값의 `Confirmed`다. C3(열 때 첫 후보 강조)은 시험 일곱에 잡혔다 |
| 늦은 후보 | `set_candidates`는 다음을 한다. 후보 묶음을 먼저 모두 검사한 뒤 받는다(실패하면 앞 묶음과 강조가 남는다). 준 값이 지금 확정 값과 다르면 `Ok(false)`를 돌려준다. 받은 묶음은 입력의 값 판(`value_version`)에 묶인다. 값이 A→B→A로 돌아와도 옛 묶음이 살아나지 않는다. 같은 문자열 안의 여러 요청의 최신성은 호출자 책임이라고 문서에 적혀 있다. 잡힌 변이: C4(값 비교를 뺌), C5(판 비교를 뺌), C11(값이 바뀌어도 판을 그대로 둠), C6(값이 바뀌어도 강조를 남김) |
| T058의 바인딩 계약 | 앱 키 바인딩을 등록하지 않는다. `install_text_input_keymap`의 목록과 순서는 diff에 없다(바뀌지 않았다). 키는 키트 안의 리스너와 입력창 사건(`Confirmed`, `Cancelled`)으로만 받는다 |
| `text_input.rs`의 변경 | 공개 표면이 그대로다. 더한 것은 crate 안의 함수 둘(`blocks_composite_keys`, `value_version`)과 필드 하나다. 값이 실제 바뀌는 한 곳(`Changed`를 내는 곳)에서만 판을 새로 만든다. 값을 대입하는 곳은 그 하나뿐이다 |

### 그 밖에 읽은 것

- **강조 옮기기**(`move_active`): 끝에서 멈추고 되감지 않는다. 비활성 행을 건너뛴다.
  - 다음 경계를 손으로 따라가 맞음을 확인했다: 마지막 활성 행 뒤가 비활성인 경우, 첫 활성 행 앞이 비활성인 경우, PageUp·PageDown의 목적지가 비활성인 경우
  - C7(비활성 행을 활성 목록에 넣음)은 시험 셋에 잡혔다.
- **Esc**: 열려 있으면 목록만 닫고, 닫혀 있으면 `Cancelled`다. C8은 잡혔다.
- **render**
  - 행을 만드는 일은 `uniform_list`가 요청하는 범위만큼이다. 행마다 그 후보의 일치 범위만 훑는다.
  - 다음 프레임 요청은 입력창 경계가 바뀌고 목록이 열려 있을 때 한 번뿐이다. 폴링이 아니다.
- **도메인 낱말**: 콤보박스 소스와 문서의 새 줄에 TC·슬롯·명령·hilbench·alias·Params가 없다.
- **가정하면 안 되는 것**: 문서에 지시서의 다섯과 하나(같은 값의 요청 사이 최신성)가 더 있다.
- **출처**: `NOTICE.md`에 gpui 고정 커밋과 재사용한 키트 패턴의 출처가 있다.

### 변이

`cargo test --locked -j 4 --no-fail-fast -p hbs_ui`로 하나씩 돌렸다(PowerShell 직접, 시작 전 여유 commit 12.4 GiB). 끝날 때마다 원래 바이트로 되돌렸다. 모두 끝난 뒤 `git status --porcelain`은 비어 있고, 실행 기록은 지웠다.

| # | 변이 | 결과 |
|---|---|---|
| C1 | 키 리스너의 조합·이전 대기 검사를 뺌 | 잡힘(3개) |
| C2 | `blocks_composite_keys`가 조합만 봄 | 잡힘(1개) |
| C3 | 열 때 첫 활성 후보를 강조 | 잡힘(7개) |
| C4 | 다른 값에 답한 후보도 받음 | 잡힘(1개) |
| C5 | 값 판을 견주지 않음 | 잡힘(3개) |
| C6 | 값이 바뀌어도 강조를 남김 | 잡힘(1개) |
| C7 | 비활성 후보를 건너뛰지 않음 | 잡힘(3개) |
| C8 | 열린 목록에서도 Esc를 `Cancelled`로 넘김 | 잡힘(1개) |
| C9 | Tab의 리스너에서 목록을 닫지 않음 | 살아남음(관찰 1) |
| C10 | 조합 중의 후보 클릭도 고름 | 살아남음(관찰 2) |
| C11 | 값이 바뀌어도 값 판을 새로 만들지 않음 | 잡힘(3개) |

## 수용 기준 대조

| 기준 | 판정 | 근거 |
|---|---|---|
| 1 경계 | 확인됨 | 일반 의존 gpui 하나. 도메인 낱말 없음 |
| 2 기존 시험과 서명 | 확인됨 | 기존 공개 서명이 그대로다. gate 통과 |
| 3 조합 중 | 확인됨 | C1. 보고서의 변이 확인과 같다 |
| 4 이전 대기 | 확인됨 | C1·C2 |
| 5 키 동작 | 확인됨 | C7·C8. Tab은 관찰 1 |
| 6 포커스 | 확인됨 | 목록에 포커스 handle이 없다. 시험이 입력창의 handle을 단정한다 |
| 7 저절로 고르지 않음 | 확인됨 | C3 |
| 8 늦은 후보 | 확인됨 | C4·C5·C11 |
| 9 후보 내용과 범위 | 확인됨 | 범위 검사 다섯 갈래와 원자적 거절(코드와 보고서의 시험) |
| 10 마우스 | 확인됨 | 보고서의 시험. 조합 중 클릭은 관찰 2 |
| 11 고른 뒤 | 확인됨 | `choose`가 값을 바꾸지 않고 닫은 뒤 사건을 낸다 |
| 12~14 비용, 겹침, 크기 | 확인됨 | 보고서의 시험. render의 범위 |
| 15 문서 | 확인됨 | 위 |
| 16 점검표 | 확인됨 | 보고서. 지시서의 항목을 덮는다 |
| 17·18 | 확인됨 | 위 |

## 결함

없음.

## 이전 결함의 상태

없음(첫 리뷰).

## 지시서의 문제

없음.

## 관찰(결함 아님)

1. **C9는 시험한 배치에서 동작이 같다.**
   - 시험의 영역에는 입력창이 하나 더 있다. 그래서 Tab이 포커스를 옮기고, 포커스 이탈이 목록을 닫는다.
   - 리스너의 닫기가 따로 드러나는 것은 Tab이 같은 입력창으로 돌아오는 배치(영역 안의 Tab 자리가 콤보박스 하나)뿐이다. 그 배치는 시험에 없다. 거기서 실제로 차이가 나는지는 재현하지 않았다.
2. **C10: 조합 중의 클릭.**
   - 지시서의 조합 규칙은 키에 대한 것이다. 조합 중에 후보를 클릭했을 때의 동작은 수용 기준에 없다.
   - 코드는 그때 고르지 않는다(`choose`의 검사). 그 검사를 지켜보는 시험은 없다.
   - 뒤의 호출자(M2 명령 입력)가 이 동작에 기대면 그때 기준으로 올릴 자리다.

## 확인하지 못한 것과 이유

- **실제 창에서의 동작.** 확인하지 못한 것: 한글 IME 조합과 후보 창의 위치, hover와 클릭의 느낌, 위로 열림, 두 테마와 글꼴 12/16/24의 모양. 창 없는 시험으로는 볼 수 없다. 사용자 점검표로 넘어간다.
- **측정하지 않은 성능.** 5만 후보에서 만든 행의 수만 확인했다. 프레임 시간은 재지 않았다.

## gate 출력

main의 사본(`D:\hbstudio\tools\gate.ps1`)을 PowerShell 도구에서 직접 돌렸다. 시험 병합 트리는 9b2eac31, `-Brief ...\T068-kit-combobox\brief.md -ChangeBase 863639d8bc3f8f79ee30cc2fe1c372b0d3bbb58b`다. 시험 줄은 줄였다(764개 모두 ok):

```text
[gate] START inputs
[gate] Brief=D:\hbstudio-wt\coord\tasks\T068-kit-combobox\brief.md; change-base=863639d8bc3f8f79ee30cc2fe1c372b0d3bbb58b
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
[gate] Paths: 7 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```
