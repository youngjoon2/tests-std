# T070 r1 보고
- Instruction-Rev: 10
- task: T070-revision-display | round: 1 | status: done
- branch: task/T070-revision-display | commit: 720177102d3470b013c74fbf928515b15339464e | gate: PASS
- base: main@73713b63fe575090ac196b953541717c3ab2b416

## 변경 요약

- `hbs_doc::Revision`에 표준 `Display`를 추가했다. `revision.to_string()`과 `format!("{revision}")`으로 `r0`, `r1`, … 표시를 얻는다.
- 공개 접점으로만 동작하는 표시 계약 시험 2개와 문자열 파싱을 거부하는 compile-fail 문서 시험을 추가했다.
- 접점 1 문서에 표시 형식·동등성·수명 경계를 적었다. `hbs_project` 9.6절의 해당 문장만 표시 접점 추가와 현재 실행 기록 구현을 구분하도록 고쳤다.
- revision 발급·비교·이력·낡음 판정과 다른 모듈 코드는 바꾸지 않았다.

## 수용 기준별 근거

| 기준 | 결과 | 근거 |
|---|---|---|
| 1. 공개 표시, 같은 revision/다른 revision 구분 | 충족 | `display_distinguishes_revisions_through_edits_undo_and_redo`: 초기·두 번의 편집·다섯 번의 undo/redo에서 얻은 revision 모든 쌍의 동등성과 표시 동등성이 일치함을 단정. 같은 바이트로 돌아온 상태도 별도 표시다. `unchanged_and_rejected_edits_keep_the_display_label`: 무변경·빈 이력·거절의 revision과 표시가 유지됨을 단정 |
| 2. 사람이 읽는 형식 | 충족 | 첫 시험에서 `r0`부터 `r12`까지의 기대 문자열을 직접 단정. 두 자리 번호도 포함하며 타입 이름·Debug 괄호를 허용하지 않음 |
| 3. 문자열에서 revision 생성 경로 없음 | 충족 | `Revision` 필드는 계속 비공개이고 추가한 제품 구현은 `Display`뿐. `Revision` 문서의 `"r1".parse::<hbs_doc::Revision>()` compile-fail 시험 PASS. 생성·복원·직렬화 접점 추가 없음 |
| 4. 접점 1 표시 계약과 보장하지 않는 것 | 충족 | `docs/interfaces/hbs_doc.md` 6.1·6.3절. 같은 Editor 수명 안의 같음/다름, 보관한 값의 안정성, 다른 문서·Editor·앱 실행 사이의 비유일성, 문자열 비교로 낡음을 판단하지 않는다는 경계 명시 |
| 5. gate | PASS | 지정된 gate의 format, clippy, workspace tests, dependencies, paths 전부 PASS |

검증은 PowerShell에서 직접 실행했다. cargo는 자기 worktree에서 한 번에 하나만 실행했고 gate의 clippy/test는 `-j 4`다. 새 통합 시험은 2 passed, 0 failed, 0 ignored이며 새 compile-fail 시험도 통과했다. 기존 문서 round-trip·편집 속성 시험과 모델의 신선도 시험을 포함한 전체 workspace 시험이 gate에서 통과했다. 변경 파일 네 개의 LF와 `git diff --check`도 확인했다.

사전 형식 확인에서 새 시험의 배열 줄바꿈을 조정했다. 별도 시험 명령에 `--test`와 `--doc`를 함께 지정한 시도는 Cargo가 시험 실행 전에 거절했다. 이후 지정된 전체 gate로 통합 시험과 문서 시험을 모두 검증했으며 gate 실패는 없었다.

## 설계 결정과 이유

- 별도 문자열 getter나 숫자 접근자 대신 Rust의 `Display` 하나를 사용했다. 호출자가 화면 문구를 바로 만들 수 있고 내부 값을 생성·복원하는 표면을 넓히지 않는다.
- 소문자 `r`와 기존 번호의 전체 10진 표현을 사용한다. 축약·해시·별도 번호 발급 없이 기존 revision을 그대로 구분한다. 숫자 부분은 최초 0 외에 앞자리 0이 없다.
- 표시의 의미 범위는 기존 `Editor` 수명과 같다. 다른 문서나 새 Editor가 같은 표시를 가질 수 있으므로 기존 문서·Editor 정체성을 포함한 `RevisionStamp` 비교를 계속 사용해야 한다.
- 내용 동등성과 revision 동등성은 별개다. 가짜 주석 원문을 바꿨다가 되돌리고 undo/redo를 반복하는 작은 시험으로 동일 바이트에도 새 표시가 나오는 계약을 확인했다.
- `hbs_project`의 실행 기록은 아직 Debug 문자열을 보관한다. 문서에서 이 현황과 새 표시 접점을 구분했으며 저장·복원 동작이나 기록 형식 판을 바꾸지 않았다.

## gate 출력

실행 명령:

```text
. .\ops\env.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T070-revision-display\brief.md
```

마지막 요약부 원문:

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 14 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-a\Cargo.toml --metadata-path D:\hbstudio-wt\dev-a\target\gate-dependencies-9648968e33f24d6f8675354be041ebf7.json --workspace --all-features --locked --target x86_64-pc-windows-msvc --config D:\hbstudio-wt\dev-a\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 4 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

전체 기록: `target/t070-r1-gate.log`. gate 종료 코드 0.

## 접점

- 접점 1 추가 제안: `impl std::fmt::Display for hbs_doc::Revision`. 기존 공개 표면은 그대로다.
- 사용 예: `format!("기준 revision: {}", editor.revision())` 또는 `stamp.revision().to_string()`.
- 계약: `docs/interfaces/hbs_doc.md` 6.3절.
- 상대 트랙이 재사용할 컴파일되는 작은 fixture/사용 예: `crates/hbs_doc/tests/revision_display_contract.rs`. `# fake\n`과 `# fake changed\n`을 공개 `Editor` 원문 편집으로 전환하며 파일 IO가 없다.

## 지시서와 다른 점, 남은 것

- 지시서 범위 안의 수용 기준은 모두 완료했다. 변경은 허용된 네 파일뿐이다.
- 뷰와 실행 기록 소비자가 `Display`를 사용하도록 바꾸는 일은 지시서대로 후속 작업이다. 이 커밋만으로 현재 화면의 Debug 표시가 바뀌었다고 보고하지 않는다.
- 데스크톱 입력·창 열거·화면 읽기를 사용하지 않았다. 새 기능은 창 없는 표시 계약 시험으로 검증했다.
- 커밋 후 작업 트리는 깨끗하다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

없음. 매니페스트·`Cargo.lock` 변경과 외부 코드 도입이 없다.

## "연동 미검증"으로 둔 가정

새 가정 없음. Studio 내부 revision의 표시만 추가했다. hilbench·실제 AI 에이전트·장비를 실행하지 않았다.

## 매니저에게 요청

새 접점·의존성 승인 요청이나 차단 사항 없음. 리뷰·병합 후 T069 후속 뷰 작업에서 이 표시 접점을 사용할 수 있다.

## 사용자 지시

> [dev-a] T070 r1: D:\hbstudio-wt\coord\tasks\T070-revision-display\brief.md를 읽고 수행
