# T069 r1 보고
- Instruction-Rev: 10
- task: T069-diagram-minors | round: 1 | status: blocked
- branch: task/T069-diagram-minors | commit: 0d023641292ee0e02889189c1ca7e15f43c170e5 | gate: PASS

## 변경 요약

- F1 중 뷰 안에서 바꿀 수 있는 네 곳을 수정했다. 미배치 행의 영향은 `전체 TC 범위` / `TC N`, 슬롯 키는 `TC N / 슬롯 M`, 명령 후보는 쉼표로 구분한 명령 지식 항목 번호, 분류는 `동작(Action)` / `기대 결과 확인(Expect)` / `대기(Wait)`로 표시한다.
- F2의 `waitTime=100, WindowTime=0` 슬롯 머리에 `0 ms`가 없고 `추가 공유 대기 없음`이 있다는 단정을 추가했다. 기존 직접 대기 100 ms 도형 단정과 함께 확인한다(문서 03 §3 L46–47).
- **F1의 기준 revision 표시는 미해결이다.** `hbs_doc::Revision`의 공개 표시 접점이 없어, 허용 경로만으로 Debug 표기를 제거하면서 어느 revision인지 유지할 수 없다. 아래 접점 요청 때문에 `done`이 아닌 `blocked`로 보고한다. `panel.rs`는 바꾸지 않았다.

## 수용 기준별 근거

| 기준 | 결과 | 근거 |
|---|---|---|
| 1. F1 Debug 문구 제거와 시험 | 부분 충족 | `unplaced_scope_reasons_name_the_affected_test_cases`, `ambiguous_command_candidates_keep_catalog_positions_in_readable_text`, `relation_order_reason_names_the_test_case_and_slot`, `detailed_classifications_use_korean_display_labels`. Revision 표시 한 곳은 아래 접점 제약으로 미해결 |
| 2. F2 누락 단정과 회귀 검출 | 충족 | `direct_wait_blocks_conditional_dashes_and_invalid_inputs_remain_separate`에서 TC 1 / 슬롯 2의 머리에 `0 ms`가 없음을 단정. 직접 대기 100 ms 도형도 그대로 단정 |
| 3. gate | PASS | 지시서의 정확한 gate 명령. 출력은 아래 |

검증은 PowerShell에서 직접, cargo는 이 worktree에서 하나씩 `-j 4`로 수행했다.

- `cargo fmt --package hbs_view_diagram -- --check`: PASS.
- `cargo test --locked -j 4 -p hbs_view_diagram --lib`: 17 passed, 0 failed, 0 ignored. 시험 실행 0.56초.
- F1 회귀 확인: `labels.rs`와 `prepared.rs`만 기준 커밋의 내용으로 잠시 되돌리고 같은 시험을 실행했다. 위 새 시험 네 개만 실패했다(13 passed, 4 failed). 종료 코드 101을 확인했고 수정본 바이트를 `finally`에서 복원했다. 기록: `target/t069-debug-regression.log`.
- F2 회귀 확인: 직접 대기가 있는 슬롯에만 zero-cycle 문구 분기를 적용하지 않는 임시 변이를 넣고 해당 시험 하나를 실행했다. `!zero_cycle_slot.annotation.contains("0 ms")` 단정에서 실패했다(0 passed, 1 failed, 종료 코드 101). 수정본 바이트를 `finally`에서 복원했다. 기록: `target/t069-wait-regression.log`.
- 최종 세 변경 파일은 LF이며, `git diff --check`를 통과했다. 실제 창·데스크톱 입력·화면 읽기는 사용하지 않았다.

## 설계 결정과 이유

- 표시 어휘는 기존 `labels.rs`에 두고 타입별로 명시적으로 대응시켰다. `미확정`, `제공 안 됨`, `연동 미검증` 같은 기존 상태와 공급 원문을 유지한다(`docs/spec/ux.md` 3절).
- 후보는 행 번호가 아닌 명령 지식의 0 기반 항목 위치다(`hbs_plan/src/row.rs`의 `supplied_command`). 값을 바꾸지 않고 `명령 지식 항목 번호(0부터)`라는 설명을 함께 붙였다. 시험은 중간에 다른 명령을 넣어 실제 후보가 `0, 2`임을 확인한다.
- 분류에는 한국어 뜻과 기존 Action/Expect/Wait 용어를 함께 둔다. 분류를 이름으로 추론하지 않고 공급된 `RowKind`만 표시한다.
- F2는 이미 올바른 표시 동작을 바꾸지 않고 빠진 계약 단정을 보강했다. 슬롯 머리만 검사하므로 직접 대기 `100 ms` 문구의 부분 문자열을 잘못 잡지 않는다.
- Revision은 Debug 문자열을 파싱하거나 해시·별도 번호로 대체하지 않았다. 정확한 기준 revision을 지우거나 임의 값을 표시하면 `ux.md` 3절의 낡음 표시 계약을 지킬 수 없기 때문이다.

## gate 출력

실행 명령:

```text
. .\ops\env.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T069-diagram-minors\brief.md
```

마지막 요약부 원문:

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 14 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-b\Cargo.toml --metadata-path D:\hbstudio-wt\dev-b\target\gate-dependencies-c39ef163235d4d28bd4db854a06d014f.json --workspace --all-features --locked --target x86_64-pc-windows-msvc --config D:\hbstudio-wt\dev-b\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 3 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

전체 기록: `target/t069-r1-gate.log`. 위 회귀 확인의 의도된 실패는 gate 실행 전에 복원했으며 gate 실패가 아니다.

## 접점

- 공개 접점 변경 없음. `classification` 함수는 뷰 내부 전용이다.
- 필요한 접점: `hbs_doc::Revision`의 사용자 표시용 `Display` 또는 읽기 전용 숫자 접근자. `RevisionStamp`의 동등성·낡음 판정은 유지해야 한다. 코어 담당의 별도 접점 작업이 필요하다.

## 지시서와 다른 점, 남은 것

- 기준 revision의 Debug 표기 제거가 남아 수용 기준 1을 전부 충족하지 못했다.
- 근거: `crates/hbs_doc/src/edit.rs:13`의 `pub struct Revision(u64)`는 필드가 비공개이고, `Editor::revision()`(156줄)은 이 불투명 값을 그대로 돌려준다. `crates/hbs_project/src/revision.rs:81`의 `RevisionStamp::revision()`도 같은 타입을 돌려준다. `Revision`에 `Display`나 숫자 접근자는 없다.
- `crates/hbs_view_diagram/src/panel.rs:507`의 `format!("{:?}", result.stamp.revision())`가 미해결 노출이다. `docs/spec/ux.md` 3절은 낡음 표시에서 어느 revision인지 함께 적도록 요구한다. `docs/interfaces/hbs_project.md` 9.6절도 Revision의 공개 직렬화·복원 접점 부재와 불투명 Debug 문자열을 파싱하지 않는 처리를 설명한다.
- 지시서의 수정 가능 경로는 `crates/hbs_view_diagram/**`뿐이고 다른 모듈 변경을 금지한다. 따라서 `hbs_doc` 접점을 직접 고치지 않고 독립적으로 가능한 수정만 중간 커밋했다.
- 실제 창의 글리프·배치 확인은 사용자 확인 필요. 이번 검증은 창 없는 시험과 내부 표시 데이터·그리기 기록으로 수행했다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

없음. 매니페스트, `Cargo.lock`, 보호 경로를 바꾸지 않았다. 외부 코드를 가져오지 않았다.

## "연동 미검증"으로 둔 가정

새 가정 없음. 기존 계획·명령 지식의 근거와 `연동 미검증` 표시를 유지한다. 새 후보 시험도 `HC-159`의 미검증 근거가 있는 가짜 명령만 사용한다. hilbench·실제 에이전트·장비는 실행하지 않았다.

## 매니저에게 요청

코어 담당에게 `hbs_doc::Revision`의 표시용 공개 접점(`Display` 또는 읽기 전용 숫자 접근자)을 별도 작업으로 승인·확정해 달라. 해당 접점이 제공된 기준 커밋을 받으면 남은 낡음 revision 문구와 회귀 시험을 이 뷰에서 마무리할 수 있다. 그 전에는 수용 기준 1 전체 완료로 처리하지 말아 달라.

## 사용자 지시

매니저의 작업 배분 외에 창에 직접 입력된 별도 사용자 지시는 없었다.
