# T071 r1 리뷰
- task: T071-kit-scrollbar | round: 1 | reviewed_commit: 8a31c4e46ea9bd5e7532ac79e3b595430a051fe8
- main_at_review: 39434a0219aa0a1c680ec5bdfb4d312c5bb6860c | merge_tree: 8929d1ace07edc8bfc51882bda8f16a8fef9c2dc
- gate_on_merge: PASS | verdict: PASS
- reviewer: reviewer-hbstudio-1 (review worktree `D:\hbstudio-wt\review`)

## 수행한 검증

### 시험 병합과 gate

- 시작 전 여유 commit은 11.7 GiB였다.
- main 39434a0에 detached로 서서 8a31c4e를 `--no-ff`로 시험 병합했다. 충돌은 없었고, 병합 트리는 8929d1ace07edc8bfc51882bda8f16a8fef9c2dc다.
- main의 gate 사본을 PowerShell 도구에서 직접 돌렸다(18:31:37~18:34:41). PASS다. 시험 결과 줄 802개가 모두 ok이고 FAILED는 0이다. 판정 직전에도 main은 그대로였다.
- **바뀐 경로.** 7개이고 모두 수정 가능 경로 안이다: `crates/hbs_ui`의 `NOTICE.md`, `examples/gallery.rs`, `src/lib.rs` 한 줄, `src/list.rs`, `src/scrollbar.rs`(새), `src/scrollbar_tests.rs`(새), 그리고 접점 3 문서. 매니페스트와 lock은 그대로다.
- **두 번째 맥락**은 돌리지 않았다. 파일을 다루는 코드가 없다.

### 매니저가 짚은 것: 막대를 켠 목록에만 더한 Page 키

**판단: 결정 6에 맞는다.**

- **막대 없는 목록은 그대로다.**
  - `VirtualList::new`의 서명이 그대로다. 막대는 `scrollbar: None`으로 시작한다.
  - 키 처리의 새 갈래는 `"pagedown" | "pageup" if self.scrollbar.is_some()` 하나다. 막대가 없으면 그 갈래에 닿지 않고, 지금처럼 `_ => return`이다.
  - 다이어그램 뷰의 `alt-pageup`·`alt-pagedown`은 키 처리 첫머리의 수식키 검사로 목록에 오지 않는다. 겹치지 않는다.
- **막대를 켤 때 생기는 것.**
  - 켠 목록에는 PageUp·PageDown이 생긴다. 한 쪽은 보이는 높이를 행 높이로 나눈 정수 행 수(최소 한 행)다.
  - 접점 3 문서에 "막대를 켠 목록에는 … PageUp/PageDown … 막대를 끈 목록의 키 동작은 바꾸지 않는다"로 적혀 있다.
- **그 결과.** 원문 뷰·다이어그램 뷰에서 막대를 켜는 후속 한 줄은 그 뷰에 PageUp·PageDown도 함께 더한다. 두 뷰에는 지금 Page 키의 바인딩이 없어 겹치지 않는다. 다만 그 후속 작업의 지시서와 점검표에 "Page 키가 생긴다"를 적을 자리다.
- **이렇게 된 까닭은 지시서의 전제다**(아래 "지시서의 문제" 1). 개발자는 기본 동작을 지키며 그 빈자리를 메웠다.
- **시험.** 막대를 켠 쪽의 Page 이동은 시험이 잡는다(변이 B8). 막대를 끈 쪽이 Page 키에 반응하지 않는다는 약속은 시험이 잡지 못한다(F1).

### 그 밖에 읽은 것

- **값의 출처**(결정 2): 손잡이는 매 그리기마다 handle의 보이는 크기, 최대 오프셋, 오프셋으로 계산한다. 막대는 끌기의 직전 포인터 좌표만 쥔다. 끌기는 그때의 handle 오프셋에 `포인터 이동 × 최대 오프셋 / 손잡이 이동 폭`을 더한다(결정 4의 식).
- **트랙 누르기**: 누르는 사건 한 번에 보이는 크기만큼 옮긴다. 재실행 예약이 없다(결정 3).
- **포커스**: 막대에 focus handle, Tab 자리, 키 리스너가 없다. 누르기는 `prevent_default`와 `stop_propagation`으로 아래 행에 닿지 않는다.
- **비용**: 손잡이 계산은 상수 시간이다. 목록이 만드는 행은 그대로 보이는 범위만큼이다. render 안에 항목 수에 비례하는 일이 없다.
- **문서**: 가정하면 안 되는 다섯이 모두 있다. `ListState`(가변 높이) 구현을 두지 않고, 출처 경계(`ScrollSource`)만 남겼다(결정 1).

### 변이

`cargo test --locked -j 4 --no-fail-fast -p hbs_ui`로 하나씩 돌렸다(PowerShell 직접, 시작 전 여유 commit 14.4 GiB). 끝날 때마다 원래 바이트로 되돌렸다. B1은 `-p hbs_view_source -p hbs_view_diagram -p hbstudio`로도 한 번 더 돌렸다. 모두 끝난 뒤 `git status --porcelain`은 비어 있고, 실행 기록은 지웠다.

| # | 변이 | 결과 |
|---|---|---|
| B1 | 막대가 없어도 PageUp·PageDown 이동 | 살아남음(F1). 뷰 셋의 시험에서도 살아남음 |
| B2 | 손잡이 최소 길이(2rem)를 없앰 | 잡힘(4개) |
| B3 | 끌기 비율을 `최대/보이는 크기`로 | 잡힘(2개) |
| B4 | 막대의 hitbox를 `Normal`로(아래 행을 막지 않음) | 살아남음(관찰 1) |
| B5 | 트랙 누르기를 반 쪽으로 | 잡힘(1개) |
| B6 | 오프셋 설정에서 양 끝 clamp를 뺌 | 살아남음(관찰 2) |
| B7 | 내용이 보이는 크기 안이어도 손잡이를 그림 | 잡힘(4개) |
| B8 | 한 쪽의 행 수를 올림으로 | 잡힘(1개) |

## 수용 기준 대조

| 기준 | 판정 | 근거 |
|---|---|---|
| 1 경계 | 확인됨 | 일반 의존 gpui 하나. 새 공개 이름에 도메인 낱말이 없다 |
| 2 기존 시험과 기본 동작 | 확인됨 | 기존 시험이 그대로 통과한다. 서명이 그대로이고 막대는 기본 꺼짐이다. 막대 없는 목록의 키 동작은 F1 |
| 3 위치와 크기 | 확인됨 | B2·B7 |
| 4 늘 같은 값 | 확인됨 | B8. 보고서의 사건 하나·그리기 하나 시험 |
| 5 일반 영역 | 확인됨 | 보고서의 시험 |
| 6 끌기 | 확인됨 | B3 |
| 7 트랙 누르기 | 확인됨 | B5 |
| 8 포커스 | 확인됨 | 막대에 포커스 handle이 없다. Tab 시험 |
| 9·10 치수와 토큰 | 확인됨 | B2. 보고서의 두 테마 그리기 시험 |
| 11 비용 | 확인됨 | 보고서: 120 표본, 중앙값 1.35 ms, 최대 1.81 ms, 프레임당 생성 11행(시험 플랫폼, debug) |
| 12 panic 없음 | 확인됨 | B7과 보고서의 0·1·빈 시험 |
| 13 문서 | 확인됨 | 위 |
| 14 점검표 | 확인됨 | 보고서 |
| 15 후속 한 줄 | 확인됨 | 보고서 "접점" 절(다이어그램 둘, 원문 하나) |
| 16 gate | 확인됨 | 위 |

## 결함

### F1 경미: 막대 없는 목록이 Page 키에 반응하지 않는다는 약속을 시험이 잡지 못한다

- **위치:** `crates/hbs_ui/src/list.rs`의 키 처리(`"pagedown" | "pageup" if self.scrollbar.is_some()`)와 `src/scrollbar_tests.rs`
- **어긴 것:** 접점 3 문서 T071 절의 "막대를 끈 목록의 키 동작은 바꾸지 않는다", 결정 6의 "기본 동작 그대로", TS-1
- **실패 방식**
  - 막대 조건을 지운 변이(B1)에서는 모든 목록이 PageUp·PageDown으로 선택을 옮긴다.
  - 그래도 `hbs_ui`의 시험 78개가 모두 통과한다. 원문 뷰·다이어그램 뷰·실행 파일의 시험도 모두 통과한다.
- **영향:** 지금 깨지는 동작은 없다. 뒤에 이 갈래가 바뀌면, 막대를 켜지 않은 뷰의 키 동작이 알리지 않고 바뀐다.

## 이전 결함의 상태

없음(첫 리뷰).

## 지시서의 문제

1. **결정 4의 전제가 목록에는 사실이 아니었다.**
   - 결정 4는 "키보드 이동은 목록과 영역의 기존 키(위·아래, PageUp·PageDown, Home·End)가 맡는다"고 적었다. 그러나 main의 `VirtualList`에는 PageUp·PageDown 처리가 없었다(Up/Down/Home/End뿐).
   - 개발자는 막대를 켠 목록에만 Page 키를 더해 결정 6을 지켰다.
   - 결과로 Page 키가 막대의 켜짐에 묶였다. 키 동작이 그리기 선택에 따라 달라지는 꼴이다. 이것을 그대로 둘지는 매니저가 정할 일이다. M2 슬롯 뷰 초안(M2-A)은 막대를 켜므로 Page 키가 있다.

## 관찰(결함 아님)

1. **B4.** 막대를 누르는 사건은 핸들러가 `stop_propagation`으로 끊는다. 그래서 hitbox를 `Normal`로 바꿔도 아래 행이 클릭을 받지 않는다. 남는 차이는 막대 아래 행의 hover 모양과 커서다. 그 차이를 보는 시험은 없다.
2. **B6은 동작이 같은 변이로 보인다.** 오프셋을 넣을 때 clamp를 빼도 목록과 영역이 그리기 때 양 끝으로 맞춘다. 끌기와 트랙 누르기의 양 끝 시험이 그대로 통과했다.

## 확인하지 못한 것과 이유

- **실제 창에서의 동작.** 확인하지 못한 것: 끌기의 끊김, hover 색, 높은 DPI에서 잡기 쉬운지, 실제 프레임 시간(R1). 창 없는 시험으로는 볼 수 없다. 사용자 점검표로 넘어간다.
- **보고서의 프레임 CPU 시간**은 시험 플랫폼과 debug 빌드의 값이다. 실제 창의 값이 아니다.

## gate 출력

main의 사본(`D:\hbstudio\tools\gate.ps1`)을 PowerShell 도구에서 직접 돌렸다. 시험 병합 트리는 8929d1ac, `-Brief ...\T071-kit-scrollbar\brief.md -ChangeBase 39434a0219aa0a1c680ec5bdfb4d312c5bb6860c`다. 시험 줄은 줄였다(802개 모두 ok):

```text
[gate] START inputs
[gate] Brief=D:\hbstudio-wt\coord\tasks\T071-kit-scrollbar\brief.md; change-base=39434a0219aa0a1c680ec5bdfb4d312c5bb6860c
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
[gate] Paths: 7 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```
