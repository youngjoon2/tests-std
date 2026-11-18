# T104 r2 보고
- Instruction-Rev: 13
- task: T104-problems-panel | round: 2 | status: done
- branch: task/T104-problems-panel | commit: 1f9aaa5038136935684eabdb655a0b446ea87a22 | gate: PASS

## 변경 요약

- F1을 해결했다. `crates/hbs_view_problems/src/tests.rs`에 `slot_only_different_bytes_preserves_selection_and_inspected_rows`를 추가했다.
- 같은 바이트에서는 슬롯을 선택할 수 있고, 검사 뒤 Description만 편집하여 TC#·Sequence가 남아 있어도 DifferentBytes에서는 기존 공유 선택을 유지하는지 확인한다.
- 현재 stamp의 연결이 준비된 DifferentBytes임을 명시적으로 확인한다. 연결 준비 중이어서 우연히 선택이 차단되는 시험이 아니다.
- 검사 당시 두 행의 줄 번호·원문을 보존하고, 상세 행을 골라도 현재 문서의 선택을 바꾸지 않는지 함께 확인한다.
- r1 커밋 `63310188aeb3951a4b4d6ca75094995f1a3bb607`에 이어 커밋했다. 이번 회차의 변경은 위 시험 파일 하나, 82줄 추가뿐이다. 제품 코드·접점·매니페스트·lock 변경은 없다.

## 수용 기준별 근거

| 기준 / 결함 | 근거 |
|---|---|
| F1, 기준 6, 결정 7 | 새 시험에서 슬롯 `(1, 1)`을 선택하는 정상 경로를 먼저 확인한다. 다른 TC의 정확한 행을 선택한 뒤 Description을 편집하고, 현재 stamp의 `current_links`가 Some/DifferentBytes인 상태에서 슬롯 진단을 골라도 그 다른 행 선택이 유지된다. 현재 표시 stamp도 확인한다. |
| 기준 4·6 | 편집 뒤 `낡음(기준 r0)`와 `지금 문서와 다름: 검사 당시 행만`을 확인한다. 검사 당시 줄 4·5와 `first`·`second` 원문을 그대로 확인하고, 두 상세 행의 선택 동작이 없고 공유 선택도 유지되는지 검증한다. |
| 기준 7 | 같은 시험에서 검사 요청 수가 마지막까지 1회임을 확인한다. |
| 기준 1·12 | 전체 gate PASS. 일반/dev 의존 조회 결과는 아래와 같으며 r1과 동일하다. 이번 회차에 수정한 경로는 `crates/hbs_view_problems/src/tests.rs`뿐이다. |
| 나머지 기준 | 구현과 기존 시험은 r1 그대로다. 전체 gate에서 기존 시험도 다시 통과했다. |

시험 수·시간:

- 새 시험 단독 정상 실행: **1 passed**, 시험 **0.32초**, 빌드 포함 **31.8201324초**.
- F1 변이 실행: **1 failed**, 시험 **0.21초**, 빌드 포함 **9.4764175초**, cargo 종료 코드 **101**. 아래의 공유 선택 검증에서 실패했다.
- 최종 gate의 문제 패널 시험: **17 passed**, **2.42초**. 견본 fixture 시험: **1 passed**, **0.03초**.
- 전체 gate: **715.4471166초**. clippy 빌드 **1분 29초**, 테스트 빌드 **5분 24초**. cargo 빌드는 한 번에 하나, 모두 `-j 2`로 실행했다.

문구와 근거(제품 문구를 바꾸지는 않았다):

| 확인한 문구 | 근거 |
|---|---|
| 슬롯까지 | 지시서 결정 7·수용 기준 6, UX §2. 개별 행 일치로 승격하지 않는다. |
| 낡음(기준 r0) | 문서 02 §5, 접점 2 §10.4·19.4. 검사 당시 revision을 유지한다. |
| 지금 문서와 다름: 검사 당시 행만 | 지시서 결정 7, 접점 2 §18.3·19.4. 현재 TC#·Sequence로 다시 연결하지 않는다. |

## 설계 결정과 이유

1. 기존 MIXED 응답에 의존하지 않고, 슬롯까지만 연결되는 진단과 다른 TC의 정확한 행 진단을 함께 주입했다. 기존 fixture·backend와 패널의 실제 선택 처리 경로를 사용한다.
2. 슬롯을 정상적으로 고를 수 있는 것을 먼저 확인한 뒤 다른 행을 선택한다. 기존 선택도 같은 슬롯이면 잘못된 슬롯 송신을 놓칠 수 있으므로, 슬롯과 구별되는 행 선택을 비교 기준으로 삼았다.
3. Description만 편집하여 해당 슬롯 키가 현재 문서에도 남게 했다. 현재 연결의 Some/DifferentBytes와 표시 stamp를 확인한 뒤 최신 진단을 선택하므로, F1의 `ready == true` 조건을 재현한다.
4. `Action::None` 확인에 앞서 실제 `choose` 뒤의 공유 선택을 검사한다. 시험이 표시 구조뿐 아니라 사용자 동작의 결과를 검증하도록 했다.
5. F1 변이는 `presentation.rs`의 슬롯 분기에서만 `ready && links.source.current_state == CurrentDocument::SameBytes`를 `ready`로 바꾸었다. 행 선택 분기의 조건은 유지했다. 시험 실행 뒤 `finally`에서 원래 바이트를 복원했고, 제품 파일의 diff가 없음을 확인한 다음 전체 gate를 실행했다.

변이 검증 명령:

```powershell
cargo test --locked -j 2 -p hbs_view_problems --lib tests::slot_only_different_bytes_preserves_selection_and_inspected_rows -- --exact
```

변이 실패 부분 원문:

```text
assertion `left == right` failed
  left: Some(Slot(SlotKey { tc: 1, sequence: 1 }))
 right: Some(Row(RowId(3)))

test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 16 filtered out; finished in 0.21s
```

변이는 커밋에 포함하지 않았다. 정상 코드의 새 시험 통과와 변이의 실패를 모두 확인했다.

## gate 출력

실행 명령:

```powershell
. .\ops\env.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T104-problems-panel\brief.md
```

최종 gate의 마지막 요약부 원문(실패 부분 없음):

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 21 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-a\Cargo.toml --metadata-path D:\hbstudio-wt\dev-a\target\gate-dependencies-0bc318daa7944e4295b1020d84f7cc08.json --workspace --all-features --locked --target x86_64-pc-windows-msvc --config D:\hbstudio-wt\dev-a\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 12 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
T104_R2_GATE_EXIT=0
T104_R2_GATE_SECONDS=715.4471166
```

gate의 12개 경로는 지시서의 기준 커밋 이후 r1을 포함한 누적 경로다. r2 커밋의 경로는 시험 파일 하나다.

## 접점

변경·제안 없음. 조립 표면과 순서, 기존 소비자 fixture는 r1 보고서와 동일하다.

## 지시서와 다른 점, 남은 것

- 없음. F1만 고쳤으며 rebase하지 않았다. 작업 트리는 커밋 뒤 깨끗하다.
- 실제 창, 데스크톱 입력, 화면·창 상태 읽기, 실제 hilbench·장비·AI 에이전트를 사용하지 않았다. GPUI 시험 플랫폼과 주입 backend를 사용했다.
- 실제 모양·높은 DPI 등 r1의 사용자 확인 필요 항목과 후속 조립 범위는 그대로다. 이번 시험 추가로 실제 연동이나 픽셀 확인을 했다고 주장하지 않는다.
- 변이의 실패 진단과 실행 로그는 이 worktree의 `target/` 아래에 남겼다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

이번 회차 의존성·lock 변경과 외부 코드 도입은 없다. 일반/dev 의존을 다시 조회했다.

`cargo tree --locked -p hbs_view_problems -e normal --depth 1` 출력:

```text
hbs_view_problems v0.1.0 (D:\hbstudio-wt\dev-a\crates\hbs_view_problems)
├── gpui v0.2.2 (https://github.com/zed-industries/zed?rev=e8bc16acee5ae1937600d571d441c4b5d7b0d288#e8bc16ac)
├── hbs_catalog v0.1.0 (D:\hbstudio-wt\dev-a\crates\hbs_catalog)
├── hbs_doc v0.1.0 (D:\hbstudio-wt\dev-a\crates\hbs_doc)
├── hbs_plan v0.1.0 (D:\hbstudio-wt\dev-a\crates\hbs_plan)
├── hbs_project v0.1.0 (D:\hbstudio-wt\dev-a\crates\hbs_project)
└── hbs_ui v0.1.0 (D:\hbstudio-wt\dev-a\crates\hbs_ui)
```

`cargo tree --locked -p hbs_view_problems -e dev --depth 1` 출력:

```text
hbs_view_problems v0.1.0 (D:\hbstudio-wt\dev-a\crates\hbs_view_problems)
[dev-dependencies]
├── futures v0.3.34
├── gpui v0.2.2 (https://github.com/zed-industries/zed?rev=e8bc16acee5ae1937600d571d441c4b5d7b0d288#e8bc16ac)
└── gpui_platform v0.1.0 (https://github.com/zed-industries/zed?rev=e8bc16acee5ae1937600d571d441c4b5d7b0d288#e8bc16ac)
```

## "연동 미검증"으로 둔 가정

새 가정과 가정 목록 제안 없음. 기존 연결·검사 의미와 미검증 표시는 그대로다. 주입 응답 시험을 실제 hilbench 연동 검증으로 승격하지 않는다.

## 매니저에게 요청

없음. F1 해결 근거는 정상 시험 통과와 해당 조건만 제거한 변이의 실패다.

## 사용자 지시

> [dev-a] T104 r2: D:\hbstudio-wt\coord\tasks\T104-problems-panel\fix-r2.md를 읽고 수행
