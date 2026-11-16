# T024 r1 보고
- Instruction-Rev: 9
- task: T024-hilbench-contract | round: 1 | status: done
- branch: task/T024-hilbench-contract | commit: 6b2fd7fa201dd4833032ce90f01c0ec83d766aa5 | gate: PASS

대역 상대 계약 시험, 문서에 있는 것만 구성. 실제 hilbench로 확인한 것이 아니다(연동 미검증, TS-10).

## 변경 요약

- `tests/contract.rs`에서 빌드된 대역 사본을 공개 `Request::execute`로 실행한다. 기존 17개와 새 3개, 총 20개 시나리오 × 5개 조회의 값을 문서에서 정한 기대값과 대조한다.
- 정상 스냅샷의 명령·alias·선택 값·미제공 값·전체 미검증 근거, 세 버전의 미제공, 분류·역할·증거 종류 미제공, KB 검색 순서·중복과 부분/전부 카드를 확인한다.
- `duplicate-top`, `duplicate-command`, `duplicate-opaque`를 추가하고 CLI 시험에서 stdout 중복 키 바이트를 확인한다. 기존 17개 시나리오의 응답은 바꾸지 않았다.
- T023 리뷰 F1의 `--type` 넷째 인자 거부 시험을 추가했다. README에 catalog/KB의 대역 표시는 같은 실행 파일의 capabilities와 연결해야 한다는 책임과 정상 fixture의 고정 값을 적었다.
- 보호 경로 변경은 승인된 두 dev 의존과 그 lock 연결뿐이다.

## 수용 기준별 근거

| 기준 | 근거 |
|---|---|
| 1 | `Double::new`가 `target/계약 시험 <pid> <번호>/`에 시나리오 이름 사본을 만들고 `작업 폴더`를 CWD로 지정. `execute_path`가 공개 launch spec의 경로·CWD를 대조한 뒤 실행한다. normal은 접미사 없는 `hbs_hilbench_double` 사본이다. |
| 2 | `every_scenario_runs_all_five_queries_against_independent_contract_expectations`, `normal_snapshot_exposes_unverified_values_absence_and_alias_collisions`. `CONTRACTS`는 접점 7 §5의 순서·상태를 직접 적은 표다. 제공 값 각각의 Evidence도 그 전체 목록과 대조한다. `WaitTime`은 `Wait`의 중복 alias와 별도 이름 두 후보로 모호하며, alias index 0/1까지 보존된다. |
| 3 | 아래 20×5 표와 `MATRIX`. 오류는 종류, 경로·원소 발췌, stdout/stderr 발췌, 종료 코드, HC 목록을 확인한다. 성공은 정상 고정 값과 근거를 확인하므로 대상 밖 조회도 검증된다. |
| 4 | `duplicate_scenarios_preserve_the_injected_bytes_and_unaffected_queries` 및 연결 시험의 마지막 세 행. raw stdout에서 `ok`/`\u006fk`, 두 name, opaque 중복 조각의 횟수와 순서를 확인한다. 공개 해석 결과는 각각 전체 오류/전체 오류/원문 보존 성공이다. |
| 5 | `unknown_scenario_preserves_double_stderr_and_exit_64`. `EmptyStdout`, 원래 대역 이름이 든 stderr, exit 64. 접점 7 §4의 오류 우선순위를 따른다. |
| 6 | `invalid_executables_are_rejected_before_launch_with_unavailable_diagnostics`. 없는 절대 경로·상대 경로·실재하는 가짜 `.cmd`를 각각 `MissingExecutable`·`RelativeExecutable`·`ScriptShim` 원본 RPC 종류로 거절. 원래 path 보존, 진단 셋은 모두 None. 가짜 `.cmd`를 실행하지 않는다. |
| 7 | `Request::execute` future가 완료될 때까지 표준 Wake/unpark 사건으로 기다린다. sleep·재시도·강제 종료 없음. 대역은 스스로 끝나며 완료 뒤 자기 시험 폴더를 제거한다. 최종 잔여 프로세스 확인은 아래 절. |
| 8 | `search_rejects_type_in_the_fourth_argument_position`: 정상 8개 argv 가운데 넷째만 `--type`인 입력을 exit 64·빈 stdout·원래 argv stderr로 확인. 해당 검사를 없애면 정상 검색 응답/exit 0이 되어 이 assertion이 실패한다. |
| 9 | README 「대역 표시」에 단독 catalog/KB로는 대역 여부를 알 수 없고 동일 실행 파일 capabilities와 연결하는 일이 모델 계층 책임임을 명시. |
| 10 | 아래 「어긋남」 표. 없음. |
| 11 | 이 보고서 및 `tests/contract.rs`, `tests/cli.rs` 첫 줄의 명시 문구. |
| 12 | gate의 architecture/의존 검사 통과. 일반·build 의존 없음. 아래 locked cargo tree 출력. |

### 시나리오 × 조회 결과

`값`은 README의 정상 고정 값과 전체 미검증 근거를 가진 성공이다. capabilities가 값을 내면 대역 표시의 scenario는 해당 행 이름이다. `부분`과 `전부`도 값의 coverage이며 실행·HW 판정이 아니다. 표의 결과를 gate에서 실제 확인했다.

| 시나리오 | capabilities | catalog | kb status | kb search | kb get |
|---|---|---|---|---|---|
| normal | 값 / normal 표시 | 값 | 값 | 값 / 더 있는지 모름 | 값 / 전부 |
| empty-output | EmptyStdout | EmptyStdout | EmptyStdout | EmptyStdout | EmptyStdout |
| non-utf8 | 값 | InvalidUtf8, FF FE 보존 | 값 | 값 | 값 / 전부 |
| two-json | InvalidJson | 값 | 값 | 값 | 값 / 전부 |
| schema-2 | 값 | 값 | UnknownSchema / 2 | UnknownSchema / 2 | UnknownSchema / 2 |
| schema-string | 값 | 값 | UnknownSchema / 문자열 1 | UnknownSchema / 문자열 1 | UnknownSchema / 문자열 1 |
| error-zero | 값 | 값 | Envelope busy / exit 0 | Envelope busy / exit 0 | Envelope busy / exit 0 |
| error-nonzero | 값 | 값 | Envelope placeholder-error / exit 17 | Envelope placeholder-error / exit 17 | Envelope placeholder-error / exit 17 |
| missing-name | 값 | Shape Missing, commands[1] | 값 | 값 | 값 / 전부 |
| null-values | 값 | Shape Null, commands[0].aliases | 값 | 값 | Shape Null, data.sources |
| extra-keys | 값 | 값 | 값 | 값 | 값 / 전부 |
| next-offset | 값 | 값 | 값 | 값 | 부분 / next_offset 원문 7 |
| next-part | 값 | 값 | 값 | 값 | 부분 / next_part 원문 "placeholder-part" |
| exit-mismatch | 값 | ExitMismatch / exit 17 | 값 | 값 | 값 / 전부 |
| capabilities-envelope | Shape Missing / schema | 값 | 값 | 값 | 값 / 전부 |
| features-array | Shape ExpectedObject / features | 값 | 값 | 값 | 값 / 전부 |
| empty-lists | 값 | 값 / 빈 명령 목록 | 값 | 값 / 빈 결과, 더 있는지 모름 | 값 / 전부 |
| duplicate-top | 값 | 값 | Shape DuplicateKey(ok), $ | Shape DuplicateKey(ok), $ | Shape DuplicateKey(ok), $ |
| duplicate-command | 값 | Shape DuplicateKey(name), $.commands[1] | 값 | 값 | 값 / 전부 |
| duplicate-opaque | 값 | 값 / schema·tool의 중복 원문 | 값 / data의 중복 원문 | 값 | 값 / 전부 |

두 Envelope 오류 모두 message `placeholder-error-message`를 그대로 보존한다. 새 opaque 시나리오의 토큰은 `{"placeholder-key":1, "placeholder-key":2}`로 쉼표 뒤 공백과 두 키를 바이트 그대로 대조한다. `next_*` 조회는 요청 하나를 한 번 소비하며 이어 읽기 인자를 만들거나 호출하지 않는다(T024 결정 2, 접점 7 §2).

### 어긋남

| 시나리오 | 조회 | 행 | 해석기의 결과 | 대역의 출력 | 판정 | 처리 |
|---|---|---|---|---|---|---|
| 없음 | — | — | 가정 행의 기대와 일치 | README 시나리오와 일치 | 어긋남 없음 | 없음 |

## 설계 결정과 이유

- 대역 실행 파일은 기존 독립 수동 응답 표를 유지한다. 계약 시험에만 두 워크스페이스 dev 의존을 둔다. 클라이언트 내부 wire 코드나 fixture에서 응답·기대값을 만들지 않았다(FX-3, 개발 전용 규칙 1·2).
- 기존 자리표시 값을 README의 명시적 대역 설계표로 기록하고 기대값과 연결했다. 실제 프로세스 출력을 복사해 기대값을 만들지 않았다. 키 형태·오류·부재·근거·완독의 기대는 가정 행/접점 문서에서 정했다.
- 전체 시나리오를 같은 다섯 조회로 돌려 대상 밖 응답의 변화를 함께 잡는다. malformed catalog는 `Result::Err`여야 하며 스냅샷으로 일부 목록을 넘기는 경로가 없다.
- 중복 키는 맵으로 파싱하면 사라질 수 있으므로 CLI의 원문 바이트 검사와 공개 클라이언트 해석 결과 검사를 분리했다. escape를 푼 키 비교도 실제 프로세스 경로에서 확인한다.
- async 실행기는 시험 내부의 std Wake/unpark만 사용한다. 별도 외부 실행기 의존, 환경 변수, 타임아웃·fallback을 추가하지 않았다. 실행 정책은 공개 launch spec에서 Cooperative임을 확인한다.
- 승인되지 않은 `hbs_rpc` dev 의존을 더하지 않기 위해 공개 Execution source의 원래 kind를 좁은 Debug enum 이름으로 대조하고, 원래 path와 진단 None도 별도로 확인한다. 오류 설명 문구로 종류를 추측하지 않는다.
- 독립 검토에서 발견한 불필요한 최상위 JSON 키 순서 기대는 제거했다. 필드 토큰 포함 검사와 문서에 명시한 주입 원문 조각 검사로 고쳤다.

## gate 출력

검증 명령은 `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T024-hilbench-contract\brief.md`다. Rust 1.98.1 MSVC에서 실행했다.

최초 gate는 새 시험 코드의 불필요한 lifetime 표기로 clippy에서 실패했다. 해당 표기를 제거한 gate는 PASS였으며, 독립 검토의 JSON 키 순서 기대 제거까지 반영한 최종 gate도 PASS다. 최종 합계 294개 시험이 통과했다(실패·무시 0개). 대역 CLI 10개, 새 계약 시험 4개다. 아래는 최종 대역 시험 부분과 마지막 요약부, 최초 실패 부분의 원문이다.

최종 대역 시험:

```text
     Running tests\cli.rs (target\debug\deps\cli-244933025391784b.exe)

running 10 tests
test normal_catalog_demonstrates_missing_empty_and_populated_optional_values ... ok
test search_rejects_type_in_the_fourth_argument_position ... ok
test executable_name_matching_is_ascii_case_insensitive ... ok
test unpaired_utf16_arguments_and_file_names_never_panic ... ok
test unknown_names_include_original_name_in_the_error ... ok
test built_name_and_normal_copy_answer_all_five_queries ... ok
test positional_values_are_opaque_including_empty_unicode_and_spaces ... ok
test unsupported_commands_missing_flags_and_reordered_arguments_are_errors ... ok
test duplicate_scenarios_preserve_the_injected_bytes_and_unaffected_queries ... ok
test all_scenarios_are_deterministic_and_only_change_the_documented_queries has been running for over 60 seconds
test all_scenarios_are_deterministic_and_only_change_the_documented_queries ... ok

test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 62.70s

     Running tests\contract.rs (target\debug\deps\contract-42632e710d46084b.exe)

running 4 tests
test invalid_executables_are_rejected_before_launch_with_unavailable_diagnostics ... ok
test unknown_scenario_preserves_double_stderr_and_exit_64 ... ok
test normal_snapshot_exposes_unverified_values_absence_and_alias_collisions ... ok
test every_scenario_runs_all_five_queries_against_independent_contract_expectations ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 43.06s

```

마지막 요약부:

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 8 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 50 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-b\Cargo.toml --metadata-path D:\hbstudio-wt\dev-b\target\gate-dependencies-53f63efff4f34c269df8b2e7e1397258.json --workspace --all-features --locked --config D:\hbstudio-wt\dev-b\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 6 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

최초 clippy 실패(수정 완료):

```text
error: the following explicit lifetimes could be elided: 'a
   --> crates\hbs_hilbench_double\tests\contract.rs:180:13
    |
180 | fn supplied<'a, T>(knowledge: &'a Knowledge<T>, index: usize) -> &'a T {
    |             ^^                 ^^                                 ^^
    |
    = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.98.0/index.html#needless_lifet
imes
    = note: `-D clippy::needless-lifetimes` implied by `-D warnings`
    = help: to override `-D warnings` add `#[allow(clippy::needless_lifetimes)]`
help: elide the lifetimes
    |
180 - fn supplied<'a, T>(knowledge: &'a Knowledge<T>, index: usize) -> &'a T {
180 + fn supplied<T>(knowledge: &Knowledge<T>, index: usize) -> &T {
    |

error: could not compile `hbs_hilbench_double` (test "contract") due to 1 previous error
warning: build failed, waiting for other jobs to finish...
[gate] FAIL [clippy]: cargo failed (exit 101)
```

## 접점

제안하거나 바꾼 공개 접점은 없다. 접점 7(T022)과 접점 5의 확정 공개 표면을 사용한다. 새 대역 시나리오의 이름·대상·원문은 패키지 README의 「시나리오」에 있다.

## 지시서와 다른 점, 남은 것

없음. 실제 hilbench 실행, MCP/제안 포함 구성, 앱 화면·설정·실행 실패 진단 확장은 범위 밖이다. UI 작업이 아니므로 입력 합성·창 조회·스크린샷을 쓰지 않았다.

### 남은 프로세스 확인

최종 gate 종료 뒤 `Get-CimInstance Win32_Process`에서 대역 이름만 조회하고, `ExecutablePath`가 이 worktree의 정규화된 `target/` 절대 경로 아래인 프로세스만 골랐다. 창 목록이나 창 상태는 읽지 않았다. 해당 경로의 시험 폴더도 함께 확인했다. 결과:

```text
remaining_double_processes=0
remaining_test_directories=0
```

대역을 강제 종료할 필요가 없었고, 다른 프로세스를 종료하지 않았다. 실행 파일 경로 확인은 한 번 수행했으며 sleep으로 기다리지 않았다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

- `crates/hbs_hilbench_double/Cargo.toml`의 dev 의존에 `hbs_catalog.workspace = true`, `hbs_hilbench = { path = "../hbs_hilbench" }`를 추가했다. 루트 workspace.dependencies에는 hbs_hilbench 항목이 없으므로 허용된 패키지 매니페스트 안에서 경로로 연결했다.
- Cargo.lock의 대역 패키지 dependencies에 위 둘만 추가되었다. 외부 패키지 추가·버전 변경은 없다. 일반·build 의존은 계속 없다.
- 외부 코드를 가져오지 않았다. gate의 라이선스·출처 검사도 통과했다.
- `cargo tree --locked -p hbs_hilbench_double -e normal` 출력:

```text
hbs_hilbench_double v0.1.0 (D:\hbstudio-wt\dev-b\crates\hbs_hilbench_double)
```

## "연동 미검증"으로 둔 가정

HC-155~HC-161 및 HC-196~HC-204와 접점 7 §5의 경로·형태 근거 모두 미검증이다. 문서 명시 상태도 실제 확인됨으로 승격하지 않았다. 중복 키는 대역 주입 상황이며 실제 hilbench가 중복 키를 내는지는 미정이다. 새 가정 대장 항목 제안은 없다.

## 매니저에게 요청

없음. 해석기 수정 요청이나 미정 행에 대한 질문이 생기지 않았다.

## 사용자 지시

> [dev-b] T024 r1: D:\hbstudio-wt\coord\tasks\T024-hilbench-contract\brief.md를 읽고 수행
