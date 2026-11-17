# T081 r1 보고
- Instruction-Rev: 12
- task: T081-script-import-edit | round: 1 | status: blocked
- branch: task/T081-script-import-edit | commit: 27623e31a18429b8b985ee45d037a61555b07a42 | gate: PASS

## 변경 요약

CSV 가져오기 결정 2·3·4를 기존 생성 규칙과 동시에 만족할 수 없는 입력을 공개 접점 시험으로 재현했다. 생성 규칙 변경은 이번 지시서의 범위 밖이므로 예외 정책을 임의로 선택하지 않고 중간 커밋한다.

`crates/hbs_script/tests/import_prerequisites.rs` 하나를 추가했다.

- `raw_lone_cr_then_blank_conflicts_with_required_lf_generation`: 정규 헤더, 열 수가 부족한 단독 CR 행, 단독 CR 빈 줄에서 raw 보존·빈 줄 변환·기존 생성의 충돌을 고정한다.
- `invalid_slot_heading_detaches_rows_until_a_valid_slot`: T072 F1을 해결한다. 번호 없는 slot 뒤 행이 이전 slot에 연결되지 않고 Invalid / RowOutsideSlot이 되는지, 다음 정상 slot에서 부모 연결이 회복되는지 검사한다.

가져오기 함수와 편집 모델은 아직 구현하지 않았다. 접점 문서와 제품 코드는 바꾸지 않았다.

## 수용 기준별 근거

| 기준 | 상태와 근거 |
|---|---|
| 1 | 시험 파일 하나만 변경. 기존 공개 서명·동작, 매니페스트·lock은 그대로다. 기존 시험을 포함한 gate 결과는 아래에 있다. |
| 2~5 | 가져오기 미구현. 기준 2의 거절 목록만으로 아래 B1을 처리할 수 있는지 결정이 필요하다. |
| 6 | B1 재현 시험으로 raw의 단독 CR 바이트와 뒤 빈 줄을 각각 확인했다. 실제 가져오기·raw 이유 반환은 미구현이다. |
| 7~10 | 가져오기·속성 시험 미구현. |
| 11~17 | 편집 모델·속성 시험 미구현. |
| 18 | 부모 회복 시험 PASS. 요청된 P3 변이에서는 해당 시험 FAIL(exit 101)을 확인하고 파서 바이트를 복원했다. |
| 19 | B1과 미구현 범위를 이 보고서에 기록했다. 가져오기 판정 코드, raw 이유 목록, 편집 종류·거절, ID 정책, 접점 확장, release 측정은 아직 없다. |
| 20 | gate PASS, 914개 시험 통과, 340.728초. 중간 커밋은 허용된 시험 파일 하나뿐이다. 전체 기능 완료를 뜻하지 않는다. |

## 설계 결정과 이유

### B1: raw 뒤의 빈 줄이 LF로 바뀌면서 물리 줄이 합쳐진다

명세에서 손으로 계산한 최소 입력(아래는 escape 표기):

```text
TC#,Sequence,Command,Params,WindowTime,Description\nbroken\r\r
```

기존 `hbs_doc::Document::parse`의 실제 공개 결과:

1. `header().status == Canonical`. UTF-8이며 헤더도 있어 결정 2의 거절 사유에 해당하지 않는다.
2. CSV 2줄은 `Data`이고 `ColumnCount { expected: 6, actual: 1 }` 진단이다. span 바이트는 정확히 `broken\r`, ending은 `Cr`이다.
3. CSV 3줄은 `Blank`, span 바이트는 정확히 `\r`, ending은 `Cr`이다.

결정 3에 따라 2줄은 `raw "broken\r"`, 결정 4에 따라 3줄은 형식의 빈 줄이다. 형식 원천은 다음 바이트가 된다.

```text
raw "broken\r"\n\n
```

`hbs_script` 접점 3절 2·3항은 raw payload는 그대로 내고 Blank는 LF를 내도록 정한다. 그러면 두 출력의 연결은 `broken\r\n`이다. 원래의 두 물리 줄이 한 CRLF 줄로 합쳐져 빈 줄이 사라진다. 현 파서는 이 경계를 `RawSplitCrLf`로 진단하고 `generate()`도 동일 진단으로 거절한다. 따라서 결정 2의 “결과 원천은 진단 없이 해석하고 generate()가 성공한다”를 만족하지 못한다.

이것은 hilbench 동작의 추측이나 hbs_doc의 부족한 조회 접점이 아니다. 현재 Studio의 명시된 바이트 규칙끼리 충돌한다.

- raw의 CR을 LF로 바꾸면 결정 3의 payload 바이트 보존을 어긴다.
- 빈 줄을 raw로 옮기면 결정 4의 Blank → 형식 빈 줄 규칙에 예외가 생긴다.
- 추가 주석/빈 줄을 끼우거나 순서를 바꾸면 원래 없던 출력이나 위치 변화가 생긴다. tc·slot 머리말은 출력 바이트가 없어 경계를 해결하지 못한다.
- 이 입력을 명시적으로 거절하려면 결정 2의 거절 목록에 생성 경계 사유를 추가하는 결정이 필요하다.
- 생성기의 경계 진단을 없애면 물리 줄을 조용히 합치므로 해결이 아니다. 생성 규칙 변경 자체도 이번 범위 밖이다.

새 시험은 현행 계약을 관찰하는 선행조건 시험이며, 가져오기가 구현되었다거나 B1이 해결되었다고 주장하지 않는다. 결정 이후 실제 가져오기 결과를 검증하는 시험으로 연결해야 한다.

### T072 F1

파서의 동작은 바꾸지 않았다. 공개 LineKind와 진단을 직접 검사한다. 단순한 generate 실패만 검사하면 잘못된 slot 머리말 자체의 오류로 P3도 통과하므로, 그 뒤 행이 Invalid인지와 RowOutsideSlot 위치를 함께 고정했다.

## gate 출력

명령: `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief <T081 지시서>`. 같은 PowerShell 호출에서 먼저 `ops\env.ps1`을 실행했다. Rust 1.98.1 / MSVC. gate의 병렬 수는 기존 -j 4이며 별도의 cargo를 동시에 실행하지 않았다.

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
    Blocking waiting for file lock on package cache
    Blocking waiting for file lock on package cache
    Blocking waiting for file lock on package cache
[gate] Architecture: 19 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-a\Cargo.toml --metadata-path D:\hbstudio-wt\dev-a\target\gate-dependencies-af8d92a57e81450d93726118bb0786ff.json --workspace --all-features --locked --target x86_64-pc-windows-msvc --config D:\hbstudio-wt\dev-a\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 1 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

검증 시간과 수:

- 새 시험 단독 실행: 2 passed, 0 failed, 시험 실행 표시 0.00초. 컴파일을 포함한 cargo 호출 실측 3.152초(`-j 2 --locked --offline`).
- P3 변이: 1 failed, 1 filtered out, 시험 실행 표시 0.00초. cargo 호출과 복원 포함 3.993초(`-j 2 --locked --offline`).
- 전체 gate: PASS / exit 0, 340.728초. 104개의 test result 요약에서 총 914개 통과. 각 시험 바이너리의 실행 시간 표시 합계 208.56초이며, gate 전체 시간은 빌드·clippy·의존성 검사·캐시 잠금 대기를 포함한다.
- gate 로그: 자기 worktree의 `target/t081-gate-r1.log`. 경과 기록: `target/t081-gate-r1-time.txt`. 커밋하지 않는 생성물이다.
- 1만 행/줄 release 측정은 구현이 없어 실행하지 않았다.

P3 변이 확인(요청된 indent 2 갈래의 `context.slot = None;` 한 줄만 임시 제거):

```text
running 1 test
test invalid_slot_heading_detaches_rows_until_a_valid_slot ... FAILED

assertion `left == right` failed
  left: Row { command: "FakeB", params: "", window: None, description: "", tc_line: 1, slot_line: 2 }
 right: Invalid

test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1 filtered out; finished in 0.00s
T081 P3 elapsed: 3.993s; exit=101; parser restored
```

변이는 try/finally에서 원본 바이트로 복원했고 `git diff --exit-code -- crates/hbs_script/src/parse.rs`로 차이 없음을 확인했다. 이후 정상 코드로 전체 gate를 실행했다.

## 접점

공개 접점 추가·변경 없음. 기존 `Document`, `LineKind`, `DiagnosticKind`, `generate()`만 사용하는 시험이다. 상대 트랙은 새 시험의 두 작은 가짜 입력을 파일 IO 없이 재현할 수 있다.

## 지시서와 다른 점, 남은 것

B1의 정책 결정 전이므로 status는 blocked다. 가져오기, 편집 모델, 관련 속성 시험, 접점 문서 6절 수정·편집 모델 절 추가, 1만 행/줄 release 측정은 남아 있다. 측정값을 추정하거나 기존 모듈의 측정으로 대신하지 않았다.

AGENTS.md 7절의 “막히면 중간 커밋을 하고, 보고서에 status: blocked와 질문을 적고, 턴을 끝낸다”에 따라 보고한다. 이번 gate 통과 여부는 중간 변경의 검증이며 T081 전체 수용 기준 통과가 아니다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

의존성과 lock 변경 없음. 외부 코드를 가져오지 않았다. 추가 크레이트, IO, 프로세스 실행, 네트워크, 환경 변수 읽기를 제품 코드나 시험에 넣지 않았다. 실제 hilbench·장비·AI 에이전트를 실행하지 않았다.

## "연동 미검증"으로 둔 가정

HC-146/147/148/149를 확정하지 않았다. B1은 Studio의 파싱·생성 경계만 재현하며 hilbench 수용·실행 의미를 주장하지 않는다. 새 hilbench 가정 등록 제안은 없다.

## 매니저에게 요청

B1 입력을 처리할 정책을 지시서에 명시해 달라.

- 권고: 기존 생성 규칙을 유지하면서, 물리 줄 경계를 유지할 수 없는 경우를 가져오기의 명시적 거절 사유로 추가한다. 원인과 CSV 위치를 반환하고 원본 CSV를 유지하며 부분 결과는 주지 않는다.
- 또는 이 경계에서 Blank를 raw로 옮기는 예외 등 다른 표현 규칙을 승인하고, 빈 줄/raw 바이트 보존과 헤더 이동에 대한 수용 기준을 함께 정한다.

어느 정책도 이번에 임의로 구현하지 않았다. hbs_doc나 다른 모듈의 변경 요청은 없다.

## 사용자 지시

> [dev-a] T081 r1: D:\hbstudio-wt\coord\tasks\T081-script-import-edit\brief.md를 읽고 수행
