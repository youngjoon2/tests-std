# T082 r1 보고
- Instruction-Rev: 13
- task: T082-script-model | round: 1 | status: blocked
- branch: task/T082-script-model | commit: e7cfbd85984f85716d4fc84f2e2a86f8be68f22f | gate: PASS

## 변경 요약

**F3-A 구현 완료 보고가 아니다.** 매니저 결정 3·수용 기준 5의 생성 CSV 행 ID 보장에 필요한 접점이 부족하여, 지시서의 범위 밖 규칙에 따라 구현을 멈췄다. `hbs_doc`·`hbs_script`·`hbs_plan` 제품 코드는 바꾸지 않았다.

- 지정 기준 `8fb66577a2be3044b82d2908387734cd1f6b069c`에서 지정 브랜치를 만들었다.
- 승인된 `hbs_project -> hbs_script` 일반 경로 의존과 lock 연결 한 줄씩을 더했다.
- `crates/hbs_project/tests/script_identity_prerequisites.rs`에 현재 접점의 한계를 재현하는 시험 3개를 더했다. 모두 메모리 안의 명백한 가짜 원천을 쓰며 파일·프로세스·네트워크·sleep을 쓰지 않는다.
- 제품 서비스와 접점 문서는 아직 변경하지 않았다. 미구현을 구현된 접점으로 문서화하지 않았다.

## 수용 기준별 근거

| 기준 | 상태·근거 |
|---|---|
| 1 | 변경 경로는 Cargo.lock, crates/hbs_project/Cargo.toml, crates/hbs_project/tests/script_identity_prerequisites.rs뿐이다. 기존 공개 서명은 그대로다. gate 결과는 아래에 있다 |
| 2~4 | 미구현. 형식 파일 열기·편집·생성 계획 게시 서비스 없음 |
| 5 | **차단 B1.** 아래 두 raw 이동 시험으로 기존 공개 접점의 부족을 재현했다 |
| 6~13 | 미구현. 원천 stamp·거절·산출물 상태·두 파일 저장·명시적 생성·가져오기·새 파일 생성·닫기 연결 없음 |
| 14 | 차단 근거·필요 접점·미측정 이유를 아래에 적었다. 구현된 저장 실패 갈래와 F3-B용 새 공개 표면은 없다 |
| 15 | 신규 재현 시험 3개(0.00초), 기존 hbs_project 단위 시험 135개(1.93초)가 통과했다. gate PASS, 309.05초. 전체 기능 수용 통과라는 뜻은 아니다 |

### B1: 원천 LineId를 생성 Document의 실제 RowId에 연결하는 공개 접점이 없다

핵심 재현은 `identical_raw_move_changes_source_identity_but_diff_is_empty_and_csv_move_rejects`다.

원천은 아래 두 물리 줄이다. 각 raw payload는 공백 한 개와 LF이며 형식 진단이 없다.

```text
raw " \n"
raw " \n"
```

1. 두 형식 줄의 서로 다른 LineId를 A, B로, 처음 생성 CSV의 서로 다른 RowId를 X, Y로 읽는다.
2. `hbs_script::Edit::MoveLine`으로 A를 B 뒤로 옮긴다. 성공하며 원천 ID 순서는 B,A, source revision은 새 값이다. 원천·생성 CSV 바이트는 이전과 같다.
3. 결정 3의 요구는 생성 CSV의 실제 행 ID 순서가 Y,X가 되는 것이다.
4. `hbs_doc::Document::diff`는 변경 0개다. `apply_diff` 후에도 실제 ID는 X,Y다.
5. `hbs_doc::Edit::MoveRow`로 X를 Y 뒤로 옮기면 `UnresolvedRowBoundary { reason: WhitespaceOnlyLine, ... }`로 거절한다. CSV 원문·ID·이력은 그대로다.
6. 형식 undo/redo는 A,B와 B,A를 정확히 복원한다. 형식 편집기의 결함이 아니다.

추가 재현:

- `distinct_raw_move_diff_cannot_keep_both_source_line_identities`: 공백+LF와 탭+LF인 서로 다른 raw 줄을 옮기면 생성 바이트도 바뀐다. 전체 diff 적용은 원하는 바이트를 만들지만 두 원천 줄의 ID를 모두 유지하지 못한다.
- `generated_slot_window_diff_preserves_bytes_but_not_every_source_row_identity`: 두 구조 행의 공통 slot window를 300에서 400으로 바꿔 전체 diff를 적용하면 첫 행 ID만 이어지고 두 번째 ID는 새 값이다. 이 일반 행 사례는 개별 치환으로 해결할 여지가 있으므로 이것만을 차단 근거로 삼지 않는다. raw 이동 사례가 핵심이다.

이 시험은 현재 접점의 한계를 확인하는 **선행조건 재현 시험**이다. 현재의 불충족 동작을 T082의 새 기능 계약으로 채택한 것이 아니다.

공개 표면과 소스 근거:

- `crates/hbs_doc/src/model.rs:178`: RowId의 값은 `pub(crate)`다.
- `crates/hbs_doc/src/lib.rs:277`: rows는 불변 슬라이스다. row·lines·test_cases도 읽기 표면이며, 외부 DTO 복제를 수정해 문서에 반영하는 API는 없다.
- `crates/hbs_doc/src/lib.rs:309`: 실제 행·LineKind·행 색인·슬롯 참조를 함께 갱신하는 assign_ids는 비공개다.
- `crates/hbs_doc/src/edit.rs:200`: apply_diff는 원문 패치를 적용한다. 접점 1 §8.2~8.3이 이동 행 ID를 잇지 않는다고 명시한다.
- `crates/hbs_doc/src/edit.rs:555`: MoveRow가 쓰는 row_span은 Unresolved 행 또는 미확정 셀을 거절한다. 접점 1 §6.5의 유효한 CSV 편집 계약이다.
- 같은 파일의 replace는 원문이 같고 명시적 moved 대응이 없으면 무변경이다. 단순 원문 치환으로 동일 raw 두 줄의 정체성만 교환할 수도 없다.

모델 바깥 대응표만 X→B, Y→A로 바꿔도 Document 안의 실제 RowId는 X,Y다. 그러면 기존 공유 선택이 원래 형식 줄을 따라가지 못하므로 결정 3을 충족하지 않는다. 독립 재파싱의 임시 ID를 원천 ID로 간주하는 것도 접점 1·12의 ID 수명 계약을 어긴다.

## 설계 결정과 이유

- `hbs_doc`의 미확정 행 MoveRow 거절은 그대로 둔다. raw를 임시 정상 CSV로 고쳐 이 거절을 우회하는 경로나, 문서의 비공개 구조·ID 재구성 구현을 모델에 복제하는 경로는 추가하지 않았다.
- 생성기의 SourceMap은 물리 줄 출처를 이미 제공한다. `csv_to_source[i].source_line`과 생성 당시 `hbs_script::Document::line_id`로 원천 정체성을 알 수 있다. 부족한 것은 이 정체성 대응을 실제 생성 Document의 RowId에 반영하는 공개 경로다.
- 후속 접점은 원천이 제공한 대응으로 구조 행·미확정 데이터 후보의 ID를 유지하고, 새 줄에는 새 ID를 발급하며, 내부 행 색인·슬롯·LineKind도 일관되게 만들어야 한다. 구체적인 타입·시그니처·발급 주체는 접점 1 담당의 설계와 리뷰로 정해야 한다.
- stamp 확장, 저장 순서 및 실패 갈래 표는 아직 구현하지 않았다. 두 파일 저장을 하나의 원자적 저장으로 주장하지 않는다.
- 1만 행의 편집→계획 게시와 가져오기 미리보기 시간은 **미측정**이다. 해당 서비스가 없으므로 순수 모듈 측정치를 대신 적지 않았다.

## gate 출력

실행: `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T082-script-model\brief.md`. exit 0. gate는 그대로 실행했고 cargo 병렬 수는 gate의 -j 2였다. 실패 부분은 없다.

기존 hbs_project 시험 실행기의 결과 원문:

```text
test result: ok. 135 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.93s
```

추가 시험 실행기의 결과 원문:

```text
running 3 tests
test identical_raw_move_changes_source_identity_but_diff_is_empty_and_csv_move_rejects ... ok
test distinct_raw_move_diff_cannot_keep_both_source_line_identities ... ok
test generated_slot_window_diff_preserves_bytes_but_not_every_source_row_identity ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

gate 마지막 출력 원문:

```text
[gate] Architecture: 19 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-a\Cargo.toml --metadata-path D:\hbstudio-wt\dev-a\target\gate-dependencies-c25d3a8238c44e30adbe46e7feef87bb.json --workspace --all-features --locked --target x86_64-pc-windows-msvc --config D:\hbstudio-wt\dev-a\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 3 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
T082 gate seconds: 309.0493158
```

전체 워크스페이스의 clippy·tests·의존·경로 검사를 통과했다. 위 시험 수와 시간은 각각 기존 hbs_project 단위 시험과 신규 선행조건 재현 실행기의 수치다. 신규 기능의 1만 행 성능 측정값으로 쓰지 않는다.

## 접점

- 새 공개 접점 제안·변경 없음.
- 소비자가 재현할 수 있는 코드는 `crates/hbs_project/tests/script_identity_prerequisites.rs`다.
- F3-B가 쓸 새 서비스 표면은 아직 없다. 기존 `GeneratedCsv.map`·`GeneratedRow.source_line`과 원천 `Document::line_id`는 그대로다.
- `docs/interfaces/hbs_project.md`의 새 절과 `hbs_script.md` §5 링크는 구현 뒤 함께 제출해야 한다.

## 지시서와 다른 점, 남은 것

지시서의 “hbs_script, hbs_doc, hbs_plan의 코드 변경. 모자라면 멈추고 보고한다” 및 AGENTS.md §7.2·§8에 따라 차단 보고한다. F3-A 제품 구현은 남아 있으며 r1을 완료로 세면 안 된다. 독립 부분의 반쪽 서비스를 먼저 배포하지 않았다. UI·실행 파일·탐색 목록·F3-B 범위도 바꾸지 않았다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

승인된 일반 경로 의존 `hbs_script = { path = "../hbs_script" }`와 Cargo.lock의 hbs_project dependencies 항목 `"hbs_script"` 한 줄뿐이다. 새 외부 패키지·외부 소스 반입 없음. 재현 시험은 기존 공개 API로 직접 작성했다.

## "연동 미검증"으로 둔 가정

새 hilbench 가정 없음. 기존 HC-146은 여전히 연동 미검증이다. 생성 CSV를 hilbench가 원래 CSV와 같은 의미로 읽는다고 주장하지 않는다. 이번 재현은 Studio의 순수 문서·ID 계약만 다룬다.

## 매니저에게 요청

**B1 해소를 위한 접점 1 작업 또는 수정 지시가 필요하다.** 생성 바이트와 원천 물리 줄 대응을 받아 실제 Document의 RowId를 안정적으로 유지·발급하는 접점을 담당에게 요청한다. 기존 CSV 구조 편집의 미확정 경계 거절을 약화시키지 않는 별도 생성 문서 경로가 필요하다. 접점이 병합되면 그 기준과 T082 재개 지시를 내려 주기 바란다. 범위를 이 작업으로 넓힐 경우 `hbs_doc` 및 접점 문서의 수정 허용을 명시해야 한다.

## 사용자 지시

> [dev-a] T082 r1: D:\hbstudio-wt\coord\tasks\T082-script-model\brief.md를 읽고 수행

