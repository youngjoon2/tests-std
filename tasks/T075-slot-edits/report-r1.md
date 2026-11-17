# T075 r1 보고
- Instruction-Rev: 12
- task: T075-slot-edits | round: 1 | status: blocked
- branch: task/T075-slot-edits | commit: 906238a5b452b6e5fbc9c0cd4ad0ec621b6151d9 | gate: PASS

## 변경 요약

T075 제품 구현은 **blocked**다. 지시서의 “`hbs_doc`, `hbs_plan`의 변경. 필요해 보이면 멈추고 보고한다”에 따라, 현 접점과 요구의 충돌을 재현하는 시험 2개만 추가했다. 슬롯 명령·미리보기·반영 서비스는 아직 구현하지 않았다. gate 통과 여부와 기능 완성 여부는 별개다.

변경 파일은 `crates/hbs_project/tests/slot_edit_contract_gaps.rs` 하나다. 가짜 입력을 창 없는 gpui의 백그라운드 실행기에 보내고 `run_until_parked`로 완료한다. sleep·파일 IO·외부 프로세스·화면 읽기·입력 합성은 없다.

## 수용 기준별 근거

| 기준 | 상태와 근거 |
|---|---|
| 1~5 | 제품 구현 전 차단. `row_positions_cannot_insert_immediately_after_a_slot_before_comments`가 결정 1의 삽입 위치를 현 접점으로 표현하지 못하는 입력을 재현한다. BOM, CRLF/LF 혼합, 주석·빈 줄, 끝 줄바꿈 없음을 포함하고 각 시도의 undo 바이트·행 ID 복원도 확인한다. 이는 슬롯 명령 수용 시험을 대신하지 않는다. |
| 6 | 지시서의 `Changed` 요구와 접점 6의 계약이 충돌한다. `expect_slot_move_retains_plan_uncertainty_instead_of_claiming_changed`가 분류를 공급해도 `ExpectPlacement`에 `EvidenceRangeNotModeled`가 남는 것을 확인한다. 관련 행, 이전·새 슬롯, `EvidenceScopeChanges`, 다섯 영향의 존재도 확인한다. |
| 7~10 | 미구현. stamp·세대 묶임, 대체, 반영, 비용 측정과 접점 2 문서 확장은 선행 사항 해결 후 진행해야 한다. |
| 11 | 기존 제품 코드·공개 서명은 변경하지 않았다. 기존 시험 결과는 아래 gate 기록을 따른다. |
| 12 | 변경은 허용된 테스트 파일 하나다. 매니페스트·lock 불변. 시험 수·시간과 gate 결과는 아래에 기록한다. |

## 설계 결정과 이유

### B1. 슬롯 마지막 행 바로 뒤의 삽입 위치가 없다

지시서 결정 1은 행 넣기의 슬롯 끝을 “그 슬롯의 마지막 행 다음”으로, 행 복제를 “바로 뒤”로, 슬롯·TC 복제를 “마지막 행 다음”으로 정했다. 그러나 `RowPosition`은 `Before(RowId)`와 `End`뿐이다(`crates/hbs_doc/src/edit.rs:40`). `position`은 데이터 후보의 시작 또는 파일 끝만 반환한다(같은 파일 563행). 주석과 빈 줄은 RowId가 없다.

재현 입력(시험에서는 BOM·서로 다른 줄바꿈을 명시한다):

~~~text
TC#,Sequence,Command,Params,WindowTime,Description
1,1,FakeAction,,100,first
# fake comment

2,1,FakeAction,,200,other
~~~

슬롯 1/1 끝에 넣을 새 행은 첫 데이터 행과 주석 사이에 있어야 한다. 다음 데이터 행의 `Before`에 넣으면 주석·빈 줄 뒤에 생기고, `End`에 넣으면 TC 2 뒤에 생긴다. 시험은 이 문서의 모든 공개 삽입 좌표 세 개를 사용해 요구 위치와 다름을 확인한다.

모델이 CSV를 직접 조립해 `Replace`로 대신하면 결정 1의 `InsertRow` 경로와 접점 1의 경계 거절을 우회한다. 미리보기에서 새로 얻은 RowId로 복잡한 재배치 묶음을 만드는 것도 실제 Editor의 발급 이력과 일치가 보장되지 않는다(접점 6 문서 11절). 이 작업에서 임의 우회 정책을 추가하지 않았다.

**요청:** 접점 1 담당이 기존 행의 확정된 끝 경계를 삽입·복제·이동 대상으로 지정하는 표면을 먼저 제안·검증·병합해 주기 바란다. 예를 들면 `After(RowId)`지만, 타입과 구현은 담당의 설계로 남긴다. BOM·주석·빈 줄·끝 줄바꿈·미확정 경계의 기존 정책을 함께 검증해야 한다. 다른 해석으로 주석 뒤 삽입을 허용하려는 의도라면 지시서에서 그 위치 규칙을 명시해야 한다.

### B2. Expect의 슬롯 이동을 무조건 Changed로 받을 수 없다

수용 기준 6은 다섯 편집 각각의 영향이 `Changed`여야 한다. 한편 지시서의 확정 사항은 모델이 `hbs_plan`의 영향 계산을 보정하지 않도록 한다.

접점 6 문서 11절의 `ExpectPlacement`는 슬롯 이동 시 실제 수신 범위를 `EvidenceRangeNotModeled`로 미확정 처리한다고 명시한다. 구현도 이동을 발견하면 이 이유를 추가한다(`crates/hbs_plan/src/impact.rs:534`~545). 기존 `crates/hbs_plan/tests/impact.rs::expect_slot_move_reports_both_windows_and_unknown_reception_range`도 같은 계약을 확인한다.

새 시험은 가짜 Expect의 Sequence만 1→2로 바꾼다. 행과 슬롯 소속의 변화 및 `EvidenceScopeChanges` 통지는 존재하지만 `change.outcome`은 `Undetermined`다. 분류 공급 여부의 문제가 아니다. 모델이 이를 `Changed`로 올리면 알려지지 않은 증거 범위를 확정한다.

**요청:** 수용 기준 6을 현 접점대로 “영향 사실·관련 행·슬롯·통지·미확정 이유를 그대로 전달”로 조정하는 것이 현재 계약과 맞는다. `Changed`와 증거 범위 미확정을 동시에 구분하는 새 결과 구조가 필요하면 접점 6의 별도 선행 작업이 필요하다.

### 선행 해결 뒤 구현할 방향 — 아직 공개 접점이 아님

| 명령 묶음 | CSV로 옮기는 규칙 | 형식 원천에서 F3가 채울 뜻 |
|---|---|---|
| 행 값·Params 쌍 | 해당 `SetCell`·Params 쌍 편집 | 형식의 행 한 줄에 대응 |
| 슬롯 창 | 색인에 든 모든 행의 WindowTime, 같은 값 제외 | slot 줄의 `window` 하나. 행의 자기 `@` 값 유지 |
| 행 추가·삭제·복제·순서 | `InsertRow`·`DeleteRow`·`DuplicateRow`·`MoveRow`. 정확한 뒤 경계는 B1 선행 필요 | 형식의 줄 추가·삭제·복제·이동 |
| 행·슬롯·TC 번호 | 사용자가 준 글자를 해당 모든 행에 한 묶음으로 씀 | tc·slot 줄의 번호 글자 |
| 슬롯·TC 복제·삭제 | 떨어진 행까지 모두 포함, 파일 순서 유지. 복제 목적지는 B1 선행 필요 | 해당 형식 묶음에 대응 |
| 새 슬롯·TC | 지정한 자리의 빈 데이터 행 하나, 사용자가 준 번호 그대로 | 해당 형식 묶음과 행에 대응 |

형식의 바이트·문법이나 구현을 새로 정하지 않았다. 표의 형식 열은 지시서 결정 2와 ADR 0014 초안의 뜻만 옮긴 것이다.

미리보기 변환·전후 `EditSession`·다섯 영향 계산은 백그라운드에서 하고, 포그라운드는 불변 결과 게시와 요청만 맡겨야 한다. 현재는 미구현이므로 선형 비용이나 1만 행 시간 측정 결과를 주장하지 않는다. 특히 실제 적용은 `hbs_doc::Editor::apply`가 개별 Edit마다 다시 해석하므로 “영향 계산 두 번”과 전체 편집 비용을 구분해 측정해야 한다.

반영 경로는 T061의 단일 큐·한 묶음 편집을 사용해야 한다. 문서 stamp 또는 지식 세대가 달라진 미리보기는 낡음으로 드러내고 자동 재적용하지 않는다. hbs_doc 거절 원인을 그대로 돌려야 한다. 이 분기들도 아직 구현하지 않았다.

M2-C가 뒤에 사용할 순서는 슬롯 명령 요청 → 계산 중 표시 → 최신 미리보기의 셀·행 변화와 영향 확인 → 그 미리보기 반영 → 낡음·거절 뒤 필요 시 새 미리보기 요청이다. 이번 커밋에는 호출 가능한 새 API가 없다.

## gate 출력

- 검증 명령: `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T075-slot-edits\brief.md`
- gate: **PASS**, 약 **355.1초**(실행 로그 최초 생성~최종 기록의 시간차).
- 전체 단위·통합·문서 시험: **848 passed**, 실패·무시 0. 98개 실행기 요약의 시험 시간 합 **248.28초**(빌드·gate 검사 시간 제외).
- 새 재현 시험: **2 passed**, 실행기 표시 **0.00초**. T075의 제품 미리보기 성능 측정은 아니다.
- 원본 로그는 자기 worktree의 `target/T075-r1-gate.log`에 있다.

새 시험 출력 그대로:

~~~text
running 2 tests
test row_positions_cannot_insert_immediately_after_a_slot_before_comments ... ok
test expect_slot_move_retains_plan_uncertainty_instead_of_claiming_changed ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
~~~

마지막 요약부 그대로(실패 부분 없음):

~~~text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 17 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-a\Cargo.toml --metadata-path D:\hbstudio-wt\dev-a\target\gate-dependencies-a3d432bd890042beb1dd24366ffe97bc.json --workspace --all-features --locked --target x86_64-pc-windows-msvc --config D:\hbstudio-wt\dev-a\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 1 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
~~~

## 접점

접점 2에 새 공개 표면을 제안하지 않았다. B1의 접점 1 선행 변경과 B2의 수용 기준 정리가 필요하다. 상대 트랙은 이번 테스트 파일을 차단 사례 재현에 쓸 수 있으나 제품용 슬롯 명령 fixture로 사용하면 안 된다.

## 지시서와 다른 점, 남은 것

중단 규칙을 적용해 제품 구현·접점 문서 추가·전체 명령 수용 시험·1만 행 미리보기 측정은 남겼다. 보고 상태는 blocked이며, 재현 시험의 PASS는 T075 목표 달성을 뜻하지 않는다. 매니저 응답을 턴 안에서 기다리지 않는다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

의존성·매니페스트·lock 변경 없음. 외부 소스 복사 없음. 저장소의 공개 접점과 기존 시험을 읽고 재현 시험을 직접 작성했다.

## "연동 미검증"으로 둔 가정

새 hilbench 가정 없음. 가짜 명령 분류에는 HC-154, 가짜 역할 목록에는 HC-190의 미검증 근거를 붙였다. CSV 표기·편집의 기존 가정과 실제 hilbench 미검증 상태는 그대로다. 실제 실행·HW 결과를 확인하지 않았다.

## 매니저에게 요청

1. B1의 “기존 행 바로 뒤” 경계를 표현할 접점 1 선행 변경 또는 명시적인 위치 요구 수정.
2. B2의 수용 기준 6을 현재 편집 영향 계약에 맞게 조정하거나 접점 6 변경을 별도 선행 작업으로 배정.

## 사용자 지시

> [dev-a] T075 r1: D:\hbstudio-wt\coord\tasks\T075-slot-edits\brief.md를 읽고 수행

