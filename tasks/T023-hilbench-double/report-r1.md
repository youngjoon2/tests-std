# T023 r1 보고
- Instruction-Rev: 9
- task: T023-hilbench-double | round: 1 | status: done
- branch: task/T023-hilbench-double | commit: 37e4674d09ac305ca25e491250c6c3db0643aed6 | gate: PASS

## 변경 요약

- 실행 파일만 있는 개발 전용 패키지 `hbs_hilbench_double`을 추가했다. 일반·build 의존은 없고, 테스트만 기존 `serde_json =1.0.154`를 쓴다.
- capabilities, catalog, kb status/search/get의 고정 응답을 가정 대장 HC 행에서 손으로 옮겼다. 해석기의 소스·타입·fixture는 읽거나 복사하지 않았다. 기준 커밋에는 `docs/interfaces/hbs_hilbench.md`가 없으므로 대역 표시는 T023 매니저 결정 1을 따랐다.
- 정상 1종과 주입 16종을 실행 파일 이름으로 선택한다. 모든 정상 응답과 주입 범위, 인자·이름 오류, 바이트 결정성을 실행 파일의 통합 시험 8개로 확인한다.
- README에 지정 방법, 전체 시나리오, 대역 표시, 응답별 HC 추적과 실제 연동 미검증 경계를 적었다.

## 수용 기준별 근거

시험 파일은 `crates/hbs_hilbench_double/tests/cli.rs`다. 코드의 기대값 옆에 HC ID와 문서 절·줄을 적었다.

| 기준 | 근거 |
|---|---|
| 1 | 새 매니페스트에는 dev 의존 1개만 있다. Cargo 자동 bin `src/main.rs`와 integration test 외 target을 만들지 않았다. gate 개발 전용 의존 검사와 아래 cargo tree 출력 |
| 2 | `built_name_and_normal_copy_answer_all_five_queries`, `positional_values_are_opaque_including_empty_unicode_and_spaces`: 다섯 argv 형태, 한글·공백·따옴표·빈 값. `unpaired_utf16_arguments_and_file_names_never_panic`: OS 문자열도 그대로 처리 |
| 3 | `assert_normal_shape`가 실제 stdout을 serde_json으로 읽고 schema/features/tool/commands와 모든 name, KB envelope/results/id/snippet/body/sources를 각각 검증한다. `normal_catalog_demonstrates_missing_empty_and_populated_optional_values`가 선택 키와 lifecycle 하위 세 키의 세 상태를 각각 검증한다. 필수 키가 빠지면 assertion이 실패한다 |
| 4 | 정상 응답 helper `success/json`이 stderr가 비었음을 검증. 실행 코드의 std::env 호출은 `current_exe`와 `args_os`뿐이고 환경 변수 읽기가 없다 |
| 5 | 모든 실행 사본은 worktree target 아래 한글·공백 폴더에 둔다. `executable_name_matching_is_ascii_case_insensitive`, `unknown_names_include_original_name_in_the_error`가 이름 비교와 거부 확인 |
| 6 | `all_scenarios_are_deterministic_and_only_change_the_documented_queries`: 17종 × 5조회 × 2회. 주입 대상의 형태/바이트/종료 코드 및 대상 밖 정상 유지 확인 |
| 7 | `unsupported_commands_missing_flags_and_reordered_arguments_are_errors`, `unknown_names_include_original_name_in_the_error`: stdout 없음, stderr 원문 포함, 0 아닌 종료 코드. MCP/bench/config/inspect/--mock/누락/재배열/추가 인자 모두 포함 |
| 8 | 시나리오 matrix가 stdout·stderr 바이트와 종료 코드의 반복 동일성을 검증. 실행 helper는 stdin을 열린 채 유지하고 stdout EOF를 사건으로 받는다. 대역이 입력을 기다리면 실패한다. sleep/폴링 없음 |
| 9 | matrix와 대소문자 시험이 `hbstudio_surrogate.scenario`를 검증. capabilities가 깨지는 경우의 예외는 README와 일치 |
| 10 | `src/responses.rs`의 키 상수와 응답 함수에 HC 근거를 둔다. README의 필드별 출처 표도 대조 가능. `allowed_keys` 변경 지점은 아래 참조 |
| 11 | `crates/hbs_hilbench_double/README.md`: 미검증 경계, 이름 규칙·표시·시나리오, 설정 1, 미지원 요청 |
| 12 | 다른 제품 패키지의 매니페스트는 변경하지 않았다. gate의 개발 전용 규칙 3으로 전체 의존 선언·그래프 확인 |

## 설계 결정과 이유

- `main.rs`는 자기 실행 파일 이름과 argv를 검증하고 stdout으로 바이트를 쓰는 역할만 한다. `args_os`를 써서 UTF-8이 아닌 Windows OS 문자열도 값 자리에서 손실·panic 없이 받는다.
- 시나리오는 `current_exe().file_stem()`으로 고른다. ASCII 대소문자를 무시하며 허용 목록의 정적 소문자 이름만 응답에 넣는다. `argv[0]`나 환경·파일·시각으로 바뀌지 않는다. 알 수 없는 입력은 정상 출력 전에 원문과 함께 거절한다.
- `src/responses.rs`는 문서/가정 행에서 직접 옮긴 고정 JSON 조각을 조립한다. 클라이언트 타입, serde 직렬화, 동적 입력 반영이 없다. 외부 의존 없는 작은 대역이면서 키와 fixture를 한 곳에서 검토할 수 있다.
- 정상 catalog는 optional 필드의 있음·빈 값·없음을 고르게 담으며 분류·역할·증거 종류를 지어내지 않는다. KB의 snippet·본문·출처는 자리표시 문자열이다. 요청 값은 검색이나 코드 의미로 해석하지 않으므로 동일 시나리오의 고정 fixture를 바꾸지 않는다.
- 자기 오류 exit 64/74와 주입용 exit 17은 대역 계약이다. hilbench 조회나 bench 종료 코드의 의미라고 주장하지 않는다.
- 시험은 실행 파일을 직접 복사·실행하며 stdin을 닫지 않은 상태에서 완료를 관찰한다. 시험의 10초 제한은 고장 시 자기 자식만 종료·회수하기 위한 시험 장치다. 대역에 timeout 설정이나 sleep은 없다. 모든 자식은 CREATE_NO_WINDOW로 실행한다.

시나리오 목록: `normal`, `empty-output`, `non-utf8`, `two-json`, `schema-2`, `schema-string`, `error-zero`, `error-nonzero`, `missing-name`, `null-values`, `extra-keys`, `next-offset`, `next-part`, `exit-mismatch`, `capabilities-envelope`, `features-array`, `empty-lists`.

대역 표시는 capabilities 최상위의 `{"hbstudio_surrogate":{"scenario":"normal"}}`이며 scenario는 선택한 이름이다. features 안에 넣지 않는다. 빈 출력/JSON 둘에는 없고, 잘못 감싼 capabilities에는 data 안에 있다. features-array는 최상위 표시를 유지한다. 이는 HC 사실이 아니라 T023 결정 1의 Studio 계약이다.

응답 표 위치: `crates/hbs_hilbench_double/src/responses.rs`. 예를 들어 HC-199가 `allowed_keys`의 이름을 바꾸면 **45행 `const ALLOWED_KEYS: &str = "allowed_keys";` 한 곳**을 바꾸어 모든 catalog 변형에 적용한다. 독립 기대값은 `tests/cli.rs`의 HC-199 검증에서 새 계약에 맞춰 함께 검토한다. README의 필드 표도 갱신한다.

## gate 출력

실행한 명령:

```powershell
. .\ops\env.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T023-hilbench-double\brief.md
```

첫 실행은 clippy의 중첩 조건문 지적으로 실패했고, let-chain으로 정리한 뒤 gate 전체를 다시 실행했다. 첫 실패 부분:

```text
error: this `if` statement can be collapsed
  --> crates\hbs_hilbench_double\src\main.rs:24:5
   |
24 | /     if let Some(suffix) = lower.strip_prefix("hbs_hilbench_double-") {
25 | |         if let Some(known) = SCENARIOS.iter().find(|known| **known == suffix) {
26 | |             return Ok(known);
27 | |         }
28 | |     }
   | |_____^
   |
   = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.98.0/index.html#collapsible_if
   = note: `-D clippy::collapsible-if` implied by `-D warnings`
   = help: to override `-D warnings` add `#[allow(clippy::collapsible_if)]`
help: collapse nested if block
   |
24 ~     if let Some(suffix) = lower.strip_prefix("hbs_hilbench_double-")
25 ~         && let Some(known) = SCENARIOS.iter().find(|known| **known == suffix) {
26 |             return Ok(known);
27 ~         }
   |

error: could not compile `hbs_hilbench_double` (bin "hbs_hilbench_double") due to 1 previous error
warning: build failed, waiting for other jobs to finish...
error: could not compile `hbs_hilbench_double` (bin "hbs_hilbench_double" test) due to 1 previous error
[gate] FAIL [clippy]: cargo failed (exit 101)
```

```text
running 8 tests
test normal_catalog_demonstrates_missing_empty_and_populated_optional_values ... ok
test executable_name_matching_is_ascii_case_insensitive ... ok
test unpaired_utf16_arguments_and_file_names_never_panic ... ok
test unknown_names_include_original_name_in_the_error ... ok
test built_name_and_normal_copy_answer_all_five_queries ... ok
test positional_values_are_opaque_including_empty_unicode_and_spaces ... ok
test unsupported_commands_missing_flags_and_reordered_arguments_are_errors ... ok
test all_scenarios_are_deterministic_and_only_change_the_documented_queries ... ok

test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 44.79s

[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 8 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 50 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-b\Cargo.toml --metadata-path D:\hbstudio-wt\dev-b\target\gate-dependencies-9d64322c990146709ceb6649fb8f7126.json --workspace --all-features --locked --config D:\hbstudio-wt\dev-b\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 7 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

## 접점

새 공개 모듈 접점은 없다. 대역 실행 파일과 시나리오 계약은 패키지 README에 있다. T024가 실행할 fixture 원본은 `src/responses.rs`이며 별도의 클라이언트 타입이나 공유 fixture 패키지를 만들지 않았다.

## 지시서와 다른 점, 남은 것

없음. MCP, 검사·실행·취소, 제안 포함 구성, 제품 UI 연계, 설치본 제외 처리는 요청 범위 밖으로 두었다. T024의 해석기 상대 계약 시험과 실제 hilbench 검증은 하지 않았다. 데스크톱 입력·화면 읽기나 실제 hilbench 탐색·실행도 하지 않았다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

- 루트 `Cargo.toml`은 members 한 줄만 추가했다.
- `Cargo.lock`은 새 워크스페이스 패키지와 기존 `serde_json` 연결 7줄만 추가했다. 외부 패키지 추가·업데이트 없음.
- 외부 코드 복사 없음. 응답과 시험은 가정 대장과 인계 문서에서 직접 작성했다.
- `serde_json`은 기존 허용 버전 =1.0.154의 dev 의존이며 JSON 응답 형태 확인에만 쓴다. 라이선스·출처 검사는 gate 결과 참조.

`cargo tree --locked -p hbs_hilbench_double -e normal` 출력:

```text
hbs_hilbench_double v0.1.0 (D:\hbstudio-wt\dev-b\crates\hbs_hilbench_double)
```

## "연동 미검증"으로 둔 가정

모든 응답은 여전히 연동 미검증이다. 실제 hilbench와 대조해 확인됨으로 바꾼 행은 없다. 새 가정 행 요청은 없다.

공통 경로: HC-004(문서 04 §1 L10~L14), HC-102(문서 04 §6 L84), HC-155(네이티브 argv), HC-156(stdout UTF-8 JSON). catalog는 HC-075, KB 셋은 HC-076을 더한다. 모든 정상 응답은 HC-196의 공통 규칙과 HC-204의 성공 종료 코드에 기댄다.

| 시나리오 | 의존/위반시키는 행(대상 밖 조회에는 normal의 행이 그대로 적용됨) |
|---|---|
| normal | capabilities HC-156·157·196·197·204; catalog HC-075·156·159·196·198·199·204; status HC-076·156·161·196·200·201·204; search HC-076·156·161·196·200·202·204; get HC-076·156·161·196·200·203·204 |
| empty-output | HC-080·156·196·204: 빈 stdout/exit 0를 정상 기본값으로 처리하지 않게 주입 |
| non-utf8 | HC-156 위반 |
| two-json | HC-156·196 ① 위반 |
| schema-2, schema-string | HC-200의 알려진 schema_version 규칙 위반 |
| error-zero, error-nonzero | HC-076·081·196·200·204: error code/message 원문과 두 종료 코드 조합 |
| missing-name | HC-196 ②·HC-199의 필수 name과 전체 catalog 오류 |
| null-values | HC-196 ④·HC-199·HC-203: 선택 키 null 주입 |
| extra-keys | HC-196 ⑤: 모르는 키 추가는 오류가 아님 |
| next-offset, next-part | HC-161·203: 부분 본문과 이어 읽기 키. 이어 읽는 호출은 없음 |
| exit-mismatch | HC-204: 정상 형태와 0 아닌 종료 코드 |
| capabilities-envelope, features-array | HC-197의 envelope 없음/features 객체 형태 위반 |
| empty-lists | HC-196 ③·198·202: 빈 배열은 정상 값 |

schema/tool/기능 이름·값/lifecycle/effect/본문/출처/placeholder-error의 뜻은 정하지 않았다. 세 버전이나 분류·증거 종류도 추론하지 않는다(HC-158·154·190, 14.4절). 대역 표시는 가정 대장 0절과 T023 결정 1의 별도 Studio 계약이다.

## 매니저에게 요청

없음.

## 사용자 지시

> [dev-b] T023 r1: D:\hbstudio-wt\coord\tasks\T023-hilbench-double\brief.md를 읽고 수행
