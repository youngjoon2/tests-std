# T082 r2 보고
- Instruction-Rev: 13
- task: T082-script-model | round: 2 | status: blocked
- branch: task/T082-script-model | commit: 7ee5dc57132d4cecab4ac2775c4cc1c272e75369 | gate: PASS

## 변경 요약

**F3-A 구현 완료 보고가 아니다.** r1의 B1(생성 CSV RowId 접점 부족)은 T083으로 해소됐다. 지정된 rebase를 수행하고, 실제 `hbs_script::LineId`를 T083에 넘기는 소비 시험으로 기존 재현 시험을 교체했다. 이어서 문서 서비스의 초기 오류 문서 처리를 설계하던 중 B2(계획 문서 부재와 필수 공개 필드의 충돌)를 확인했다. 지시서의 공개 서명·수정 범위 제한에 따라 제품 구현 전에 결정 요청으로 멈춘다.

- rebase 전 r1: `e7cfbd85984f85716d4fc84f2e2a86f8be68f22f`
- 새 기준: `bb939e11f62a2dff082be0e66c18fb477638aba2`
- rebase 직후 r1: `5b1123a74567f892f1f61b7780eef58e7532f645`
- 그 위 r2: `7ee5dc57132d4cecab4ac2775c4cc1c272e75369`
- 충돌 없음. `git rebase --onto <새 기준> 8fb66577a2be3044b82d2908387734cd1f6b069c`로 r1 한 커밋만 옮겼다. 다른 브랜치는 수정하지 않았다.
- r1의 `script_identity_prerequisites.rs`를 삭제하고 `script_generation_contract.rs`로 교체했다. “현재 공개 API로 행 ID를 연결할 수 없다”는 폐기된 설명과 byte diff 우회 시험을 남기지 않았다.
- 제품 서비스·뷰·실행 파일·접점 문서에는 변경이 없다. 미구현 기능을 구현된 것으로 문서화하지 않았다.

## 수용 기준별 근거

| 기준 | 상태·근거 |
|---|---|
| 1 | 수정 경로는 승인된 Cargo.lock, hbs_project manifest, hbs_project/tests뿐이다. 기존 공개 서명과 제품 동작은 바꾸지 않았다 |
| 2~4 | **B2 차단.** 처음부터 진단이 있는 UTF-8 형식 문서를 열 때, 현재 공개 snapshot에는 “계획 없음”을 담을 수 있는 자리가 없다. 형식 서비스는 미구현 |
| 5 | 선행 접점의 실제 조합은 아래 시험 3개로 확인. 서비스·공유 선택 연결은 미구현이므로 전체 수용 통과는 아님 |
| 6~13 | stamp 확장, 명령 거절, 산출물 상태, 저장, 명시적 생성, 가져오기, 새 파일 생성, 닫기 연결은 미구현 |
| 14 | 행 ID 연결 소비 방법·수명 제안과 차단 근거를 아래에 기록. 서비스 성능 측정과 저장 실패 갈래 검증은 미실행 |
| 15 | 기존 hbs_project 단위 시험 150개(2.21초), 신규 소비 시험 4개(0.00초), 전체 gate PASS(407.94초). 범위 검사 포함. 기능 전체가 완성됐다는 뜻은 아님 |

## 설계 결정과 이유

### B1 해결: 실제 원천 줄 키를 생성 문서에 전달할 수 있다

`crates/hbs_project/tests/script_generation_contract.rs`의 `input`은 `GeneratedCsv.map.csv_to_source` **모든 물리 줄**을 순회한다. `source_line: Some(n)`은 생성 당시 원천 `line_id(n)`으로 연결하고, 생성 헤더만 None이다. 원천 줄이 없으면 시험이 실패하며 None으로 조용히 바꾸지 않는다. `GeneratedRow`만 순회하지 않으므로 raw·주석·빈 줄도 빠지지 않는다.

시험은 공개 `GeneratedDocument<LineId>::new/regenerate`를 사용하며 기대 CSV는 명세 §3에서 손으로 계산했다.

| 시험 | 직접 확인한 결과 |
|---|---|
| `slot_window_and_row_field_batch_preserves_all_source_row_ids_and_undo` | slot window 300→400과 둘째 행 설명 변경을 한 묶음으로 적용. 두 구조 행의 실제 RowId 모두 유지, 정확한 CSV 바이트, 한 번 undo로 전체 복원, redo의 동일 ID |
| `identical_and_distinct_raw_moves_use_line_identity_including_undo_redo` | 동일 raw 두 줄과 서로 다른 raw 두 줄 각각의 이동. 실제 RowId 순서가 원천 키 순서로 바뀌며 undo·redo로 복원. 동일 raw는 CSV 바이트가 같아도 원천 revision이 달라짐 |
| `deleted_keys_restore_first_ids_but_new_identical_lines_never_take_them` | 삭제 뒤 같은 바이트의 새 raw를 넣어도 옛 ID를 재사용하지 않음. 삭제 undo 시 최초 ID 복원, redo 시 신규 줄의 최초 ID 복원. 주석·빈 줄까지 포함한 대응표 길이도 단정 |
| `invalid_source_has_no_generated_csv_and_recovery_keeps_existing_key_pairs` | 초기 오류 UTF-8 원천은 원문·위치·원인을 보존하고 generate 실패. 유효 원천에 오류를 넣으면 보관한 CSV는 과거 바이트일 뿐임. 복구 후 같은 생성 수명에서 옛 줄 ID 복원 |

이것은 순수 모듈을 모델 패키지가 소비하는 시험이다. `Project::open`·문서 게시·공유 선택·저장 서비스가 구현됐다는 증거로 사용하지 않는다. 파일·네트워크·프로세스·sleep은 사용하지 않는다.

### r2 결정 2: 생성 수명 제안

제품 구현에 채택하려는 수명은 다음과 같다. **아직 서비스에 구현하거나 접점 문서에 확정하지 않았다.**

- 하나의 형식 `EditorId`에 하나의 `GeneratedDocument<LineId>` 수명. 처음 생성에 성공할 때 시작한다.
- 편집·undo·redo·저장·명시적 CSV 생성·DetectChange는 수명을 끝내지 않는다. 오류가 있는 revision을 거쳐도 기존 짝 표는 유지하여 복구·undo 시 원래 ID를 돌려준다.
- 외부 변경의 **감지**만으로 수명을 끝내거나 원천을 교체하지 않는다. 명시적 Reload 성공으로 새 형식 Editor를 만들 때 새 생성 수명을 시작한다. 닫은 뒤 재열기도 새 수명이다. Reload 실패는 기존 수명을 유지한다.
- 별도 원천 Editor에서 우연히 같은 값인 LineId나 RowId를 비교하지 않는다. 짝 표는 자동 절단하지 않으며 메모리는 이 수명에서 한 번이라도 행 ID를 받은 키 수에 비례한다(접점 1 §10.4).

시험은 한 생성 수명 안의 이력·오류 복구에서 이 정책이 가능한 것을 확인한다. 서비스가 없으므로 수명 종료·재열기의 모델 계약을 완료로 세지 않는다.

### B2: 처음부터 오류가 있는 원천에는 필수 Document 필드에 넣을 계획이 없다

최소 입력은 UTF-8 `tc\n`이다.

1. `hbs_script::Document::from_text`는 정확한 원문과 진단을 제공한다. `generate()`는 실패하며 CSV 바이트를 반환하지 않는다. 새 시험에서 진단 1행과 원문 `tc`를 단정한다.
2. ER-6은 구문 오류를 열기 실패로 바꾸지 못하게 한다. 지시서 결정 3·수용 기준 4는 그 revision의 계획 문서가 **없어야** 하고, 원인을 보여야 한다.
3. 현 공개 `DocumentSnapshot`은 `document: Arc<hbs_doc::Document>`, `saved_document: Arc<hbs_doc::Document>`를 필수로 갖는다(`src/service.rs:24`). `OpenDocument::snapshot() -> &DocumentSnapshot`도 그 문서를 항상 제공한다(`src/service.rs:401`). 초기 오류 원천에는 현재 생성 CSV도, 보관할 이전 생성 CSV도 없다.
4. `OpenDocument::new`는 `snapshot.document`를 즉시 `DerivedModel::new`에 넘기고(`src/service.rs:320`), `DerivedModel::new`는 계산을 시작한다(`src/derived.rs:62`). publish와 catalog 변경도 같은 필드를 입력으로 넘긴다. derived의 입력 부재 표면은 추가할 수 있지만, 필수 snapshot 필드에 무슨 값을 둘지는 그것만으로 해결되지 않는다.
5. 뷰는 이 필드를 직접 읽는다. 예: `hbs_view_source/src/view.rs:306`(원문), `:340`(줄 수), `hbs_view_explorer/src/view.rs:622`(선택), `hbs_view_diagram/src/panel.rs:594`(행 선택). 이 소비자들은 이번 수정 가능 경로 밖이다.

살펴본 선택지와 문제:

| 선택 | 지시서·계약과의 충돌 |
|---|---|
| `document`·필요한 저장 계획 필드를 Option 또는 명시적 상태 enum으로 바꿈 | 부재를 정직하게 표현하지만 기존 공개 타입과 직접 소비자를 바꿔야 함. 기존 공개 서명 유지 및 수정 가능 경로 제한에 걸림 |
| 별도 `plan_document() -> Option<_>`/오류 필드만 더하고 기존 필수 필드는 유지 | 초기 오류 입력에서는 기존 필수 필드에 넣을 실제 생성 문서가 여전히 없음. 기존 소비자는 그 필드를 바로 사용함 |
| 빈 CSV·헤더뿐인 CSV·형식 원문을 CSV로 읽은 Document를 넣음 | 생성되지 않은 데이터를 현재 계획 자리의 대체값으로 채움. 결정 3, AGENTS §2.5, FB-5에 맞지 않음 |
| 마지막 성공 CSV 유지 | 유효→오류에서는 과거 stamp와 함께 보관 가능하나, 첫 열기·처음부터 잘못된 저장 원천에는 과거 CSV가 없음 |
| 초기 구문 오류는 열기 거절 | ER-6 및 형식 오류 원문을 열어 고칠 수 있어야 하는 요구와 충돌 |

현재 계약 그대로 이 경우를 표현하는 구현 경로를 찾지 못했다. 이 판단은 T083의 결함이나 hilbench 계약 공백이 아니다. 문서 서비스의 데이터 부재 표현에 대한 **접점·범위 결정 요청**이다.

### stamp·저장·비용의 진행 상태

- stamp는 기존 `new`와 `revision()`을 유지하고 형식 source revision을 별도 필드로 더하여 동등성과 freshness에 포함하는 지시서 방향을 따를 계획이다. 이번에는 구현하지 않았다.
- 두 파일 저장 순서·부분 실패 결과는 미구현이다. 따라서 저장 실패 갈래를 구현된 표처럼 싣지 않는다. 두 파일의 원자적 저장도 주장하지 않는다.
- 1만 행의 편집→새 계획 게시와 가져오기 미리보기는 **미측정**이다. 모델 서비스가 없으므로 순수 모듈 시간을 대체 수치로 쓰지 않았다.

## gate 출력

명령: `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T082-script-model\brief.md -ChangeBase bb939e11f62a2dff082be0e66c18fb477638aba2`. gate는 수정하지 않았고, cargo 병렬 수는 gate의 `-j 2`다.

hbs_project 단위 시험: 150개, 2.21초. 신규 소비 시험: 4개, 0.00초. 전체 gate: exit 0, 407.94초. 실패 부분 없음.

```text
test result: ok. 150 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.21s

running 4 tests
test invalid_source_has_no_generated_csv_and_recovery_keeps_existing_key_pairs ... ok
test identical_and_distinct_raw_moves_use_line_identity_including_undo_redo ... ok
test deleted_keys_restore_first_ids_but_new_identical_lines_never_take_them ... ok
test slot_window_and_row_field_batch_preserves_all_source_row_ids_and_undo ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 19 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-a\Cargo.toml --metadata-path D:\hbstudio-wt\dev-a\target\gate-dependencies-08161111706e4335a0d436b393f15493.json --workspace --all-features --locked --target x86_64-pc-windows-msvc --config D:\hbstudio-wt\dev-a\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 4 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
T082 r2 gate seconds: 407.9399828
```

## 접점

- 제품 공개 접점 변경 없음. B1의 새 소비 시험은 `crates/hbs_project/tests/script_generation_contract.rs`다.
- F3-B가 쓸 서비스 snapshot·생성 대응표 표면은 아직 없다. 기존 순수 접점 `GeneratedCsv.map.csv_to_source` → 해당 원천 `Document::line_id` → `GeneratedDocument<LineId>` 연결은 검증했다.
- `docs/interfaces/hbs_project.md` 새 절과 `hbs_script.md` §5 링크는 아직 쓰지 않았다. B2 결정과 제품 구현 후 실제 계약·수명·측정값으로 작성해야 한다.

## 지시서와 다른 점, 남은 것

`brief.md` 결정 4의 “기존 공개 서명을 바꿔야 하면 멈추고 보고한다”, 기존 공개 서명 유지 제약, AGENTS §7.2·§8의 범위·접점 규칙에 따라 차단 보고한다. F3-A의 제품 구현 대부분이 남아 있다. 초기 오류를 빈 계획으로 감추는 호환 경로나 반쪽 파일 서비스를 추가하지 않았다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

rebase 후 새 기준과의 manifest/lock 차이는 r1의 승인된 의존 연결 한 줄씩뿐이다: `hbs_project` 일반 의존 `hbs_script = { path = "../hbs_script" }`, Cargo.lock의 hbs_project dependencies `"hbs_script"`. r2는 이를 추가로 변경하지 않았다. 새 외부 패키지·외부 코드 반입·툴체인 설치 없음. 소스는 LF다.

## "연동 미검증"으로 둔 가정

새 hilbench 가정 없음. HC-146은 계속 **연동 미검증**이다. 시험은 Studio의 원천·생성 바이트·행 ID 계약만 검증하며, 생성 CSV가 hilbench에서 원래 CSV와 같은 의미라는 주장을 하지 않는다.

## 매니저에게 요청

**B2 결정이 필요하다.** 초기부터 진단이 있는 형식 문서의 현재 계획 부재를 어떤 공개 형태로 표현할지 확정해 주기 바란다.

제안은 `DocumentSnapshot`의 현재 계획을 `Option<Arc<Document>>` 또는 진단을 포함하는 명시적 enum으로 표현하고, 저장 원천과 저장 당시 생성 계획도 분리하는 것이다. 이 방향이면 접점 2의 공개 타입 변경과 기존 소비자의 부재 처리 조정이 필요하다. 관련 뷰·실행 파일의 수정 범위를 이번 작업에 허용할지, UI 트랙의 선행 접점 작업으로 분리할지도 지정해 주기 바란다. 기존 `RevisionStamp::new`와 `revision()`은 이 제안으로 바꿀 필요가 없다.

별도 부재 표면을 추가하면서 기존 필수 `document` 필드도 계속 유지하려는 결정이라면, 초기 오류에서 그 필드가 무엇을 뜻하고 어떤 값을 담아도 되는지를 명시해야 한다. 현재 지시만으로 빈 값이나 다른 종류의 문서를 대신 넣지는 않았다.

## 사용자 지시

> [dev-a] T082 r2: D:\hbstudio-wt\coord\tasks\T082-script-model\fix-r2.md를 읽고 수행
