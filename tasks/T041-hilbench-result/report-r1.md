# T041 r1 보고
- Instruction-Rev: 10
- task: T041-hilbench-result | round: 1 | status: done
- branch: task/T041-hilbench-result | commit: f17b407fd1819ff9469a577b9e7ea4b22dd66d20 | gate: PASS

## 변경 요약

- 공용 MCP 세션에 결과 요약 도구 확인과 `result_summary(&JobSnapshot)`을 더했다. 호출자가 이미 조회한 terminal job만 허용하고 보관한 job_id 인자 하나를 한 번 보낸다.
- HC-224 SUMMARY의 알려진 키를 엄격하게 읽는다. 부재/빈 값/거짓, TC 수/명령 집계, job 상태/요약 boolean을 분리하며 원문을 보존한다. 종합 실행 판정은 만들지 않는다.
- 완전한 결과로 볼 수 없는 이유와 RESULT·TIMING·TRACE·snapshots·BLF·BATCH_SUMMARY의 획득 불가를 값으로 제공한다.
- 손으로 쓴 가짜 fixture 6개, 해석 시험 8개와 peer 시험 6개를 추가했다. 접점 문서 4절의 경로 표기, 10절 범위, 11절 결과 요약 계약을 작성했다.

## 수용 기준별 근거

| 기준 | 확인 근거 |
|---|---|
| 1 | `summary_schema_defects_disable_only_summary_and_preserve_all_other_calls`: 정확한 이름, 중복, 인자 부재, 모르는 required와 properties 중복을 각각 구분한다. 각 경우 검사·시작·조회·취소의 실제 응답을 확인한다. |
| 2 | `summary_requires_terminal_and_sends_exactly_one_opaque_id_request`: terminal 넷에 각 한 번, 단일 job_id JSON을 수신 기록의 원문 바이트로 비교. 한글·BMP 밖 문자·공백·인용/역슬래시/개행·빈 id를 포함한다. |
| 3 | 같은 시험: queued/running/cancelling/모르는 상태를 JobNotTerminal로 보내기 전에 거절. 전체 송신 수가 terminal 네 호출만임을 확인한다. |
| 4 | `summary_rejections_carriers_and_tool_failures_remain_distinct`, `summary_failures_keep_response_evidence_and_never_retry`: 요약, unknown_job/not_found, 그 밖의 code, 형태 오류, isError, JSON-RPC 오류, MCP 형태 오류, 응답 없이 종료를 구분하고 원문 증거·한 번 송신 확인. |
| 5 | `every_known_type_and_null_error_rejects_the_whole_summary`, `read_objects_reject_decoded_duplicate_keys_with_path_key_and_raw_evidence`, `summary_facts_preserve_spelling_units_and_prior_job_without_a_verdict`: 선택 키의 타입과 null, 읽는 객체별 중복/escape 동등 키, opaque 내부 보존. command_results는 null 외의 타입을 가정하지 않는다. |
| 6 | 정상 fixture 및 원문 시험: 184467440737095516160009, 1.2300e-999, 1.000, -2E+999, surrogate escape, 한글·BMP 밖 문자 보존. |
| 7 | `every_missing_or_incomplete_fact_has_its_own_reason`: 사유별 독립 사례, 빈 data의 세 미제공 사유, TC 0과 부재 구분. facts 시험은 terminal 상태와 반대 SUMMARY boolean도 보존한다. 획득 불가 여섯 이유는 항상 존재한다. |
| 8 | `file_existence_never_provides_contents_or_measured_time`: 파일 exists true/false 모두에서 여섯 종류가 NoRetrievalToolAssumed이고 근거 HC-216을 가진다. |
| 9 | `small_arbitrary_bytes_and_summary_mutations_are_deterministic_and_unverified`: 512개의 작은 임의 입력과 fixture 문자별 절단/변형에서 재해석 결과가 같고 panic 없음. |
| 10 | facts 시험 및 요청 시험에서 입력 snapshot/보관 snapshot을 비교. 종료 코드 -0/0에 의미를 붙이지 않고 원문 그대로 유지. |
| 11 | 모든 요약 outcome와 응답, 사용 불가에 HC-215·216·223·224 및 HC-091·112·113·120·121을 확인. 상태는 DocumentedUnverified/AssumedUnverified뿐이다. |
| 12 | `docs/interfaces/hbs_hilbench.md` 4·10·11절. 표면/순서/결과 갈래/읽기/사유/획득 불가/금지 가정과 경로 표기를 기록. |
| 13 | `fixtures/summary-{tools,normal,empty-tc,incomplete,empty,not-found}.json`, `fixtures/README.md`. 도구 목록·정상·빈 TC·보고 미완·빈 객체·not_found를 손으로 작성. BOM 없음/LF 시험 포함. |
| 14 | manifest/lock 변경 없음. 최종 전체 gate 결과는 아래 기록. |
| 15 | `inspect_shape_error_keeps_stdin_open_after_prepare`, `inspect_missing_argument_keeps_stdin_open_after_prepare`, `inspect_unknown_required_keeps_stdin_open_after_prepare`. prepare 반환 뒤 새 get 요청을 보내 실제 응답을 받아 stdin을 입증. 임시 변형 결과는 아래 기록. |

## 설계 결정과 이유

- terminal 근거는 `&JobSnapshot`이다. 시작 응답을 입력으로 받지 않고, 추가 조회 없이 기존 id/status/exit/error를 보존한다. 같은 workspace의 올바른 조회를 넘기는 책임은 모델 계층에 있다.
- `SummaryFacts`는 Option과 RawJson을 사용해 제공 안 됨과 빈 값, 아는 필드와 모르는 내부를 구분한다. 실행 TC 수는 배열 길이에서만 구하며 중복 계산 필드가 없다.
- `ResultSummary`의 `observed_job`, `facts`, `limitations`, `unavailable`를 분리했다. 파일명은 불투명하게 유지해 SUMMARY 파일 이름을 자료 종류와 연결하는 추측을 피한다. 공개 결과에는 집계 PASS/FAIL 값이 없다.
- carrier/envelope와 object_fields는 기존 wire 구현을 재사용했다. JSON key/tool name/인자 철자는 wire.rs에만 있다. 결과 전체가 큰 enum 갈래이므로 Summary payload를 Box에 둔다.
- 공용 연결·준비 근거는 기존 목록을 유지한다. 준비 단계의 요약 도구 확인은 이미 포함된 HC-216이며, 새 SUMMARY 해석 근거는 Feature::Summary와 요약 결과/사용 불가에 붙인다. 최초 전체 gate에서 기존 대역 계약 시험이 공용 근거 목록의 정확한 동등성을 검사하는 것을 확인했다. SUMMARY 해석 근거를 연결 단계까지 넓힐 필요가 없어 목록 추가를 제거했다. 기존 시험을 우회하는 조건이나 별도 호환 구현은 없다.
- 새 peer 시험은 T027 peer와 T040 감독/대기 상한을 그대로 사용한다. 제품에는 시간 상한이나 환경 변수/설정/새 실행기를 추가하지 않았다. prepare 뒤의 새 요청-응답은 end_reason 검사보다 stdin 생존을 직접 검증한다.

## gate 출력

```powershell
. .\ops\env.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T041-hilbench-result\brief.md
```

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 8 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 50 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-a\Cargo.toml --metadata-path D:\hbstudio-wt\dev-a\target\gate-dependencies-ee6029c824674f48ace36de17b36591b.json --workspace --all-features --locked --config D:\hbstudio-wt\dev-a\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 15 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

임시 변형: prepare가 정상적으로 SessionReady를 받은 직후, inspect가 Shape / ArgumentAbsent / UnsupportedRequired인 세 경우에만 client.close_stdin()을 호출했다. 이 변형은 gate로 실행한 뒤 원본 파일 바이트를 복구했고 커밋하지 않았다.

```text



failures:
    summary_tests::inspect_missing_argument_keeps_stdin_open_after_prepare
    summary_tests::inspect_shape_error_keeps_stdin_open_after_prepare
    summary_tests::inspect_unknown_required_keeps_stdin_open_after_prepare

test result: FAILED. 19 passed; 3 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.56s

error: test failed, to rerun pass `-p hbs_hilbench --lib`
[gate] FAIL [tests]: cargo failed (exit 101)
```

개발 중 결과 enum 크기 경고와 시험 패턴 guard의 소유권 오류를 수정했다. 다음 전체 gate에서는 새 시험 14개가 통과했지만 공용 준비 근거 목록 확장 때문에 기존 inspect_contract의 두 시험이 실패했다. 위 설계대로 요약 근거의 적용 범위를 기능별 결과에 두어 해결했다. 변형 복구 직후에는 Copy-Item이 원래 수정 시각까지 복원해 Cargo가 변형 실행 파일을 재사용했고, 동일한 세 시험이 다시 실패했다(clippy/test가 재컴파일 없이 0.24/0.22초에 종료한 기록). 복구 파일과 백업의 SHA256 일치를 확인하고 동일 바이트를 새로 기록해 수정 시각을 갱신했다. 최종 gate는 원본을 다시 컴파일한 뒤 수행했다. 임시 변형과 그 실패 기록, 빌드 기록은 자기 worktree의 target 아래에만 있다.

## 접점

기존 타입 확장 전/후:

| 기존 | 변경 후 |
|---|---|
| Feature: Inspect / Start / Get / Cancel | Summary 추가 |
| SessionReady: inspect/start/get/cancel | summary: Result<RawJson, UnavailableReason> 추가 |
| UnavailableReason: 기존 준비/도구/경로 오류 | JobNotTerminal(JobStatus) 추가 |

추가 표면: `Session::result_summary`, `SummaryRecord`/`finish`, `SummaryOutcome`/`decode`/`contracts`, `ResultSummary`, `SummaryFacts`, `SummaryRun`, `SummaryFile`, `SummaryLimitation`, `ContentKind`, `UnavailableContent`, `ContentUnavailableReason`. 기존 검사·시작·조회·취소 표면은 그대로다. 공용 JobFailure는 재사용하며 요약 근거는 바깥 SummaryOutcome/JobResponse에 있다.

| SUMMARY 키 | 읽기 |
|---|---|
| run / run.passed | 선택 객체/선택 bool, run raw 보존 |
| test_cases | 선택 원문 배열, 실행 TC 수는 그 길이만 |
| command_results | 선택 non-null 원문, TC 수에 섞지 않음 |
| reporting_complete | 선택 bool |
| warnings | 선택 원문 배열 |
| files / 각 파일 / exists | 선택 객체 / 객체 / 선택 bool. 파일명은 불투명, 다른 키는 raw |
| 나머지 | data 전체 원문에서 보존 |

사유 목록: 실행된 TC 없음, 실행 TC 수 제공 안 됨, 판정 제공 안 됨, 보고 미완, 보고 완료 여부 제공 안 됨, 파일 이름별 없음/모름, 경고 있음, 원래 job 상태가 passed 아님, 자료 종류별 획득 불가.

획득 불가는 `UnavailableContent { kind, reason: NoRetrievalToolAssumed }` 여섯 값이다. ResultRows(실패 행), Timing(실측), Trace, Snapshots, Blf, BatchSummary에 붙으며 HC-216 근거가 있다. files.exists와 별개이고 같은 값이 limitations에도 들어간다. 상대 트랙은 위 summary fixture 6개와 공개 decode/finish를 사용할 수 있다. 대역은 이 fixture에 의존하지 않는다.

## 지시서와 다른 점, 남은 것

범위 이탈 없음. RESULT 해석기·디스크 파일 읽기·artifact/log 가정·hardware/Batch 실행·모델 실행 상태/화면은 구현하지 않았다. 실제 hilbench 연동 확인과 R5/후속 계약 시험은 별도 작업이다. 새 시험에 사용자 화면/실제 입력 확인이 필요한 부분은 없다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

의존성·Cargo.toml·Cargo.lock 변경 없음. 외부 코드 반입 없음. 저장소의 기존 wire/peer/T040 시험 감독을 재사용했다.

## "연동 미검증"으로 둔 가정

HC-215·216·223·224와 기존 envelope 가정 HC-196·200·207·208, 결과 관련 HC-174·177을 미검증으로 유지했다. 문서 근거 HC-091·112·113·120·121도 DocumentedUnverified다. Q-34·37·38·56은 해결됐다고 주장하지 않는다. HC-225는 구현하지 않았고 가정 대장 수정 제안은 없다. 지시서 결정 B가 대장의 바이트 해석 계획보다 우선한다.

## 매니저에게 요청

접점 7의 결과 요약 확장 검토와 병합. 추가 경로/의존성/가정 승인은 필요 없다.

## 사용자 지시

> [dev-a] T041 r1: D:\hbstudio-wt\coord\tasks\T041-hilbench-result\brief.md를 읽고 수행
