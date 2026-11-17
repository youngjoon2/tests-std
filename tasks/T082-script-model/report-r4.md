# T082 r4 보고
- Instruction-Rev: 13
- task: T082-script-model | round: 4 | status: done
- branch: task/T082-script-model | commit: 7e4552b6d1272ed1ca0b5a3497bce86bbb5e681a | gate: PASS

## 변경 요약

review-r3 F1의 시험 공백을 보완했다. 기존 계획 오류 처리와 공개 접점은 바꾸지 않았다.

- `authoring/tests/selection_tests.rs`에 진행 중 위치 조회와 구조 선택 검사를 각각 검증하는 시험 두 개를 추가했다.
- `SelectionModel`에 `#[cfg(test)]`인 일회성 oneshot 대기 지점을 두어, 계산이 완료되기 전에 원천 진단과 계획 Err의 게시를 확정한다. 새 필드·대기는 시험 빌드에만 있다. sleep이나 실행 시간 추정으로 순서를 맞추지 않는다.
- 두 시험은 대기를 푼 뒤 이전 선택의 target·origin·stamp·presence가 그대로인지 확인하며, undo로 계획을 복구한 뒤에는 새 revision의 정상 조회·선택 검사가 되는지도 확인한다.
- F1의 변이 하나(계획 Err 게시에서 `selection.suspend_document` 호출 제거)를 실제로 넣어 두 시험 모두 실패하는 것을 확인한 뒤 파일을 바이트 그대로 복원했다.

## 수용 기준별 근거

| 기준 | 근거 |
|---|---|
| F1: 진행 중 위치 조회 | `plan_error_cancels_pending_navigation_without_selecting_from_the_old_plan`. 첫 행을 선택하고 둘째 행 조회를 대기시킨 뒤 원천을 오류로 만든다. 대기 해제 뒤에도 첫 행과 옛 검사 stamp가 보존되고 navigation은 pending=false/result=None이다. 복구 뒤 새 조회만 둘째 행을 선택한다 |
| F1: 진행 중 선택 검사 | `plan_error_cancels_pending_presence_without_publishing_old_structure`. TC와 슬롯 각각에서 검사 중 Checking 상태를 확정한 뒤 원천을 오류로 만든다. 대기 해제 뒤 옛 구조의 Present 결과가 게시되지 않고 전체 선택 snapshot이 그대로다. 복구 뒤 새 stamp에서 Present가 된다 |
| 변이 하나 | Err 분기의 `selection.suspend_document(self.snapshot.stamp.document_id(), cx)`만 빈 분기로 바꾼 변이. 두 시험 모두 실제 선택 snapshot의 동등성 단정에서 실패. 위치 조회는 RowId(1) → RowId(2), 선택 검사는 Checking → Present로 변함 |
| 범위·검증 | r4 변경은 hbs_project 소스 3개뿐이다. 제품 공개 표면·문서·manifest·lock 변경 없음. 최종 gate PASS(272.2924653초), hbs_project 단위 178개 PASS(2.21초), 생성 계약 4개 PASS(0.00초) |

## 설계 결정과 이유

위치 조회는 `navigate`의 실제 background 계산 앞에서, TC·슬롯 선택 검사는 `check_presence`의 실제 background 계산 앞에서 한 번만 대기한다. 각 시험은 TestAppContext를 idle까지 실행하여 작업이 대기 중임을 확인하고, 공개 형식 편집 명령으로 진단을 만든다. 편집 receipt를 받은 시점에는 AuthoringSnapshot.plan이 Err로 게시된 상태다. 시험에서 `suspend_document`를 직접 부르지 않으므로 형식 서비스의 연결 누락도 잡는다.

대기를 풀 때 이미 취소된 계산은 receiver가 해제되어 있을 수 있으므로 send 오류는 정상적인 취소 결과로 허용한다. 다시 실행기를 idle까지 진행한 후 공유 선택의 실제 게시 상태를 비교한다. 변이에서는 receiver가 살아 있어 옛 계산이 끝나며, 그 잘못된 게시 결과에서 두 시험 모두 실패했다. 단순히 내부 token이나 task 필드가 None인지 검사하는 시험이 아니다.

선택 검사 시험은 행의 동기 색인 조회를 피하고 실제 background 경로인 TC·슬롯을 사용한다. 오류 동안 과거 검사 상태를 남기는 기존 계약을 그대로 단정한다. 이 상태를 현재 원천의 사실로 해석하지 않으려면 소비자가 먼저 plan 상태를 보아야 한다는 §15 계약도 그대로다.

rebase 없음. 지정된 r3 커밋 `c9dce633d6dd43b5682f9e89c148e845c532f57b`에 이어서 커밋했다. 다른 worktree와 브랜치는 변경하지 않았다.

## gate 출력

정상 코드의 대상 시험 명령: `. .\ops\env.ps1` 후 `cargo test -p hbs_project -j 2 --locked --offline plan_error_cancels_pending -- --nocapture`.

```text
running 2 tests
test authoring::tests::selection_tests::plan_error_cancels_pending_navigation_without_selecting_from_the_old_plan ... ok
test authoring::tests::selection_tests::plan_error_cancels_pending_presence_without_publishing_old_structure ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 0.01s
```

같은 명령으로 변이 하나를 확인했다. 아래 실패는 의도한 변이 검출이다. 변이 후 원래 서비스 파일을 바이트 단위로 복원했고 해당 파일의 git diff가 비어 있음을 확인했다.

```text
running 2 tests

thread 'authoring::tests::selection_tests::plan_error_cancels_pending_presence_without_publishing_old_structure' (69756
) panicked at crates\hbs_project\src\authoring\tests\selection_tests.rs:127:13:
assertion `left == right` failed
  left: Some(SelectionSnapshot { origin: RevisionStamp { document: DocumentId(Identity(())), editor: EditorId(Identity(
())), revision: Revision(0), source_revision: Some(Revision(0)) }, stamp: RevisionStamp { document: DocumentId(Identity
(())), editor: EditorId(Identity(())), revision: Revision(0), source_revision: Some(Revision(0)) }, target: TestCase(1)
, presence: Present })
 right: Some(SelectionSnapshot { origin: RevisionStamp { document: DocumentId(Identity(())), editor: EditorId(Identity(
())), revision: Revision(0), source_revision: Some(Revision(0)) }, stamp: RevisionStamp { document: DocumentId(Identity
(())), editor: EditorId(Identity(())), revision: Revision(0), source_revision: Some(Revision(0)) }, target: TestCase(1)
, presence: Checking })
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

thread 'authoring::tests::selection_tests::plan_error_cancels_pending_navigation_without_selecting_from_the_old_plan' (
43884) panicked at crates\hbs_project\src\authoring\tests\selection_tests.rs:60:9:
assertion `left == right` failed
  left: Some(SelectionSnapshot { origin: RevisionStamp { document: DocumentId(Identity(())), editor: EditorId(Identity(
())), revision: Revision(0), source_revision: Some(Revision(0)) }, stamp: RevisionStamp { document: DocumentId(Identity
(())), editor: EditorId(Identity(())), revision: Revision(0), source_revision: Some(Revision(0)) }, target: Row(RowId(2
)), presence: Present })
 right: Some(SelectionSnapshot { origin: RevisionStamp { document: DocumentId(Identity(())), editor: EditorId(Identity(
())), revision: Revision(0), source_revision: Some(Revision(0)) }, stamp: RevisionStamp { document: DocumentId(Identity
(())), editor: EditorId(Identity(())), revision: Revision(0), source_revision: Some(Revision(0)) }, target: Row(RowId(1
)), presence: Present })
test authoring::tests::selection_tests::plan_error_cancels_pending_presence_without_publishing_old_structure ... FAILED
test authoring::tests::selection_tests::plan_error_cancels_pending_navigation_without_selecting_from_the_old_plan ... FAILED

failures:

failures:
    authoring::tests::selection_tests::plan_error_cancels_pending_navigation_without_selecting_from_the_old_plan
    authoring::tests::selection_tests::plan_error_cancels_pending_presence_without_publishing_old_structure

test result: FAILED. 0 passed; 2 failed; 0 ignored; 0 measured; 176 filtered out; finished in 0.01s

error: test failed, to rerun pass `-p hbs_project --lib`
```

복원한 최종 소스의 gate 명령: `. .\ops\env.ps1` 후 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T082-script-model\brief.md -ChangeBase bb939e11f62a2dff082be0e66c18fb477638aba2`. cargo는 한 번에 하나, gate와 직접 시험 모두 `-j 2`다.

hbs_project 시험 결과:

```text
Running unittests src\lib.rs (target\debug\deps\hbs_project-7f1795dfe44e0b7a.exe)
test result: ok. 178 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.21s
Running tests\script_generation_contract.rs (target\debug\deps\script_generation_contract-65428bb1d54820ce.exe)
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

gate 마지막 요약부:

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 19 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-a\Cargo.toml --metadata-path D:\hbstudio-wt\dev-a\target\gate-dependencies-6c432e94295443b3a71db89715fb0e94.json --workspace --all-features --locked --target x86_64-pc-windows-msvc --config D:\hbstudio-wt\dev-a\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 23 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
T082 r4 gate seconds: 272.2924653
```

## 접점

공개 접점 변경 없음. 기존 `SelectionModel::suspend_document`·형식 스냅숏과 §15 계약을 검증한다. 재현 fixture는 기존 authoring 시험의 가짜 `SOURCE`와 새 `crates/hbs_project/src/authoring/tests/selection_tests.rs`다. 시험 전용 대기 필드는 `crates/hbs_project/src/selection.rs`에 있다.

## 지시서와 다른 점, 남은 것

없음. F1만 보완했다. 제품의 `authoring/service.rs`는 r3와 동일하다. 화면 입력·창 읽기·실제 에이전트·hilbench·장비 실행은 없었다. 최종 작업 트리는 clean이다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

새 의존성·manifest·lock 변경과 외부 코드 반입 없음. 기존 futures oneshot과 GPUI TestAppContext를 사용한다. 설정·환경 변수·fallback 추가 없음.

## "연동 미검증"으로 둔 가정

새 가정 없음. 이번 시험은 형식 서비스와 공유 선택의 게시 순서만 검증하며 hilbench의 실행 의미나 외부 위치 형식을 확정하지 않는다.

## 매니저에게 요청

없음. F1 보완과 변이 검출을 확인했다.

## 사용자 지시

> [dev-a] T082 r4: D:\hbstudio-wt\coord\tasks\T082-script-model\fix-r4.md를 읽고 수행
