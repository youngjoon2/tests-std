# T116 r1 보고
- Instruction-Rev: 13
- task: T116-result-text | round: 1 | status: done
- branch: task/T116-result-text | commit: 8f2378e5c093d10ce009d91c006750d70e56cd50 | gate: PASS

## 변경 요약

hbs_project의 결과에 게시 전에 준비된 사람 문구를 더했다. 다섯 단계, 열일곱 이유, RESULT 부분·줄·셀·행 잇기, 파일·계약 한계와 요청 오류를 UI가 IO 유래 enum을 가르지 않고 읽는다. 원래 stages()·이유 순서·원문·판정 경계는 유지한다.

RunControlService에 select_result/reread_result/relink_result와 별도 ResultControlSnapshot을 더했다. 기존 RunService의 세 요청을 그대로 한 번 호출하며, 기존 실행 조작 enum/struct의 갈래·필드는 바꾸지 않았다. 기존 기록 문구는 공통 함수로 옮겨 바이트를 유지했다.

## 수용 기준별 근거

| 기준 | 근거 |
|---|---|
| 1 경계 | gate paths, 공개 선언의 기준 커밋 대조, fixture 기존 내용이 그대로인 prefix 대조. 새 소비자 시험·fixture에 금지된 IO 크레이트 이름과 Debug 포맷이 없음. Cargo.toml/lock 및 다른 모듈 변경 없음. 문서는 20.6/22.7, 20.1 참조, 22.2 표/22.6 참조만 추가. |
| 2 덮음 | results_text의 7개 소비자 시험: 기존 모든 장면과 추가 MIXED_LINES/UNBOUND/OPEN_QUOTE/취소·관찰·요약 장면. file_text_tests 5개와 text_tests 2개: 제품 경로에서 만들 수 없는 SourceLocator/Reported/내부 연결 오류/해시/SourceLine/불완전 조회를 직접 구성. 열일곱 이유, 열 SUMMARY 한계, 여덟 RESULT 한계, 여덟 SourceLocatorUnavailable, 열두 Unlinked, 일곱 해시 부재 및 모델 분류를 단정. |
| 3 원문·판정 금지 | prepared_stages_keep_original_numbers_booleans_json_and_evidence, missing_values_unknown_status_and_terminal_start_are_distinct. -0, 큰 정수, 1e-10, Executed=No, FAKE_REASON, JSON/CSV 인용 및 BOM/CRLF 보존. 참/거짓/부재, 0/부재, 있음/없음/모름 구별. Timing은 미확인. |
| 4 같은 말 | shared_facts_keep_run_control_record_text_byte_identical, 기존 run_control_consumer 17개 수정 없이 통과. 파일 오류는 connection::file_error_text를 직접 재사용하고 단위 시험에서 같은 문자열 단정. |
| 5 요청 오류 | request_errors_and_model_labels_are_distinct_and_not_debug가 여섯 Display를 정확히 단정. every_late_request_error_preserves_the_branch_and_same_display가 조작 오류 갈래/문구/원래 오류 일치를 확인. |
| 6 준비 비용 | ten_thousand_result_lines_share_prepared_text_across_job_publications: 1만 RESULT 행의 SelectedResultText Arc를 네 기록 갱신에서 공유. file_changes_edits_time_and_job_updates_need_explicit_reread_or_relink는 실제 실행 조작의 job 조회 게시 후 같은 Arc와 바이트를 확인. |
| 7 결과 요청 | run_control_results 10개. Reading→Read 관찰, 무연결·복원·비terminal 읽기, 원격 요청 수 불변, 명시적 재읽기·디스크 없는 재잇기, 현재 문서 캡처·다른 문서·숨김·형식 문서, 선택/바이트/기록/서비스 부재, 두 선택의 Superseded, 해소 뒤 MissingRun, 프로젝트 교체, 파일 오류의 결과 단계 분리를 검증. |
| 8 기존 | gate 전체. 기존 results_consumer, run/tests/results_tests, rowlink, run_control_consumer, run, connection_consumer, inspection_consumer의 코드를 변경하지 않았다. |
| 9 문서·보고 | 새 접점 20.6/22.7에 공개 표면·문구 표·비용·UI 분기 경계·호출 규칙을 기재했다. 아래 표와 검증 출력 참조. |

새 시험은 총 24개다: 문구 소비자 7, 결과 조작 소비자 10, 크레이트 안 문구/불가능 갈래 7.
최종 gate의 142개 시험 결과 묶음(빈 doc-test 포함)에서 총 1,515개 통과, 실패 0, 무시 0이다. hbs_project 단위 시험 269개(5.64초), results_text 7개(0.07초), run_control_results 10개(0.09초), 기존 results_consumer 6개(0.00초), 기존 run_control_consumer 17개(0.12초)가 통과했다. 최종 gate 전체는 323.4272807초(약 5분 23초), 첫 clippy 실패까지는 26.0210569초였다.

## 설계 결정과 이유

- RunResult.text는 Arc<RunResultText>다. Job/Summary/Timing/Evidence/이유는 최신 기록의 게시 작업에서 준비하고, 화면은 text.stages()와 각 필드를 빌린다. 원래 다섯 단계는 그대로다.
- SelectedResult.text는 Arc<SelectedResultText>다. 읽기/잇기 때 RESULT 부분·셀·문제·연결 문구와 파일 유래 이유를 준비하고, job/요약 갱신 때 선택의 Arc를 재사용한다. 기존 assemble의 모든 RESULT 부분 재순회를 제거했다. 이후 이유 목록은 준비된 파일 유래 이유를 기존 순서대로 합친다.
- PartText와 ResultLineDisplay는 모델 소유 타입이다. 문자열만으로 줄 종류를 추론하지 않는다. 원문 셀은 decoded 대신 span의 바이트를 UTF-8 문자열로 그대로 옮겨 인용·공백을 보존한다. 비 UTF-8은 바이트 범위/수만 표시하고 원본을 보관한다.
- 후보 목록을 문구에 펼치지 않는다. 후보/슬롯 행 수는 공유 색인의 길이를 사용한다. 이동은 기존 ResultLinks.links 및 source.row(id)이고 현재 행 ID의 의미는 18.3절 그대로다.
- ResultControlSnapshot은 기존 ControlSnapshot과 같은 백그라운드 게시 작업에서 준비한다. 기존 공개 enum과 struct에 필드를 더하지 않아 T115의 exhaustive match와 struct literal을 유지한다.
- RESULT 요청은 원격 Action/pending에 넣지 않는다. 조회 예약·시작·취소 규칙은 그대로이고, 파일 작업·늦은 완료·밀림·forget 처리는 기존 RunService/RunModel에 맡긴다. 실패를 재전송하지 않는다.
- 요청별 ResultRequestId로 대기/반영/거절을 분리한다. 대기 중 항목과 마지막 명시적 동작 이후 결과를 게시하고, 다음 명시적 RESULT 동작에서 끝난 항목을 치운다. 반환 receipt를 버려도 완료/오류 게시를 계속한다. 프로젝트 세대가 다른 완료는 게시하지 않는다.

공통 문구로 옮긴 범위는 run_control.rs의 unavailable_text, observation 분기, summary 분기, job_text 및 응답이 있는 취소 문구다. start 문구의 정책, 큐/응답 대기와 취소 시도만 남은 기록의 문구는 실행 조작에 남겼다. 취소 결과가 없는 결과 단계는 대기인지 불명인지 단정하지 않는다.

### 갈래별 문구와 근거

단계 순서의 근거는 문서 05 §5 L68~L72이며, MCP mock과 결과 해석 경계는 문서 05 §4~§7 및 접점 20.3절을 따른다. 상세 문구의 사실 근거는 아래 HC 계약과 22.5절의 기존 기록 문구다.

| 사실 갈래 | 준비된 문구(매개 값은 원문) / 근거 |
|---|---|
| JobClass 4개 | 제공 안 됨 / active / terminal / 이 버전이 모르는 값. status는 기존 기록 문구와 같음(22.5절, HC-220) |
| 관찰 4개 | 관찰 멈춤 / 관찰 중 / job을 찾지 못함: code — message / terminal 관측(22.5절) |
| 취소 | 요청 안 함 / 수락: terminal 조회로 끝을 확인 / 거절: code — message / 결과 불명: 다시 보내지 않음. 시도만 있으면 “취소를 시도했으나 결과 없음: 다시 보내지 않음”(HC-222) |
| 요약 상태 8개 | 요청 전 / 응답을 기다리는 중 / 이전 시도: 다시 보내지 않음 / 도구 사용 불가 이유 / 받음: 종합 판정 아님 / 찾지 못함: code — message / 요청 거절: code — message / 결과 불명(22.5절) |
| SUMMARY 값 | 참(true) / 거짓(false) / 제공 안 됨. TC 수 0과 부재, warnings 0과 부재를 구분. files는 있음 / 없음 / 모름과 각 raw(HC-224) |
| SummaryLimitation 10개 | 실행 TC 수 0 / TC 수 제공 안 됨 / run.passed 제공 안 됨 / reporting_complete 거짓 / 제공 안 됨 / 이름별 파일 없음 / 존재 모름 / warnings 있음 / 관측 job 상태 원문 / 해당 내용의 받는 길 없음 |
| SummaryAbsence 7개 | 요약 요청 전 / 응답 대기 / 이전 시도 / 사용 불가 / 찾지 못함 / 요청 거절 / 결과 불명 |
| ReasonSource 7개 | 연동 / Job / Summary / 받는 길의 계약 / 사용자 선택 / Result / 행 잇기 |
| ResultReason 17개 | 연동 미검증 / terminal 조회 관측 없음 / 요약 부재 / 요약 한계 / SUMMARY 내용 한계 / 어긋남(job 상태·passed) / 받는 길 없음 / 사용자 선택 안내 / 고르지 않음 / 읽는 중 / 파일 오류 / 내부 연결 오류 / RESULT 한계 / 형태 오류 / 물리 줄 번호와 줄 문제 / 실행 파일 미기록 안내 / 연결 경로 |
| RESULT 상태 | 고르지 않음 / 읽는 중 / 읽음 / T114 파일 오류(동작·경로·원인) / 내부 연결 오류(InvalidContractId) |
| ResultLimitation 8개 | 입력 행 대응 미확정 / 보고 완전성 미확인 / 데이터 행 없음 / 형태 오류 있음 / 깨진 줄 있음 / 파일 끝까지 닫히지 않은 인용(잘림 미확정) / 데이터 아닌 줄 있음 / CSV 읽기 규칙 연동 미검증 |
| 형태/줄 문제 | UTF-8 오류 위치·길이 또는 끝의 끊긴 바이트 / 머리 없음 / 머리의 물리 줄·칸별 기대와 실제·문제. 열 수 기대/실제, CSV 위치/이유, SourceLine 형식 오류(HC-225·240) |
| 연결 경로 | SourceLine과 해시(P4) / TC#/Sequence/Command 조회와 capability 부재 또는 원래 위치 지원 오류. 각 route.limitation도 함께 빌림(18.2절) |
| SourceLocatorUnavailable 8개 | capability 제공 안 됨 / 객체 아님 / 필수 값 없음 / 겹친 키 / 형태 오류 / 모르는 schema와 원문 / 해당 위치를 알리지 않음 / 원문 오류 |
| 해시 상태/부재 | 사용 안 함 / 같음(연동 미검증) / 다름 / 없음. 부재는 해시 제공 안 됨, 요약 아직 없음, 요약 사용 불가, 응답 원문 없음, 조회 job 없음, 메시지 해석 오류, 요약 응답 실패 |
| 행 잇기 | 이은 행 / 모호와 후보 수 / 슬롯만과 행 수 / 찾지 못함 / 불완전과 부분 관찰. SourceLine 연결은 다른 열·없는 열도 보임(18.2~18.3절) |
| Unlinked 12개 | 실행 당시 CSV UTF-8 오류 / 해시 부재 이유 / 해시 다름 / 해시 확인 안 함 / SourceLine 부재 / 형식 오류 / 범위 밖 / 데이터 행 아님 / 위치 부재 / 문자열 진단 / RESULT 형태 오류 / RESULT 줄 종류 |
| 요청 오류 6개(Display) | 실행 기록 없음: ID / RESULT 고르지 않음: 실행 ID / 읽은 RESULT 바이트 없음: 실행 ID / 나중 RESULT 요청에 밀림 / 다른 실행 모델의 RESULT 응답 / 실행 서비스가 닫힘 |

추가 고정값:
- 파일 선택: 사용자가 이 실행의 결과로 고름(연결 미검증), HC-122/177.
- 전체 결과: MCP mock 결과(실장비 결과 아님), 문서 05 §4.
- 계약 상태: 문서 명시 / 가정 / 제안 각각 연동 미검증. UTF-8만 읽는 방침은 제안, HC-225.
- 현재 문서: 제공 안 됨 / 제공한 지금 문서와 바이트 같음 / 지금 문서와 다름: 실행 당시 행만, 접점 18.3.
- 파일 오류: 동작·경로·원인의 T114 문구 그대로. 오류를 요청 실패로 옮기지 않는다.

## gate 출력

최종 검증 명령:
```text
powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T116-result-text\brief.md
```

최종 gate와 시험 결과 원문:
```text
     Running unittests src\lib.rs (target\debug\deps\hbs_project-9495915fbec56280.exe)
test result: ok. 269 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.64s

     Running tests\results_text.rs (target\debug\deps\results_text-bc8e7a293928546a.exe)
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.07s

     Running tests\run_control_results.rs (target\debug\deps\run_control_results-2c46e7940beedd82.exe)
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.09s

     Running tests\results_consumer.rs (target\debug\deps\results_consumer-ecf0c569762890bd.exe)
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests\run_control_consumer.rs (target\debug\deps\run_control_consumer-31c20f2366639711.exe)
test result: ok. 17 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.12s

[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 23 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-a\Cargo.toml --metadata-path D:\hbstudio-wt\dev-a\target\gate-dependencies-d6ddba2263004cb2945be9c9a90e62f5.json --workspace --all-features --locked --target x86_64-pc-windows-msvc --config D:\hbstudio-wt\dev-a\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 14 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
T116 gate seconds: 323.4272807
```

첫 gate의 실패와 해결:
두 내부 시험이 같은 fixture를 모듈로 포함해 duplicate_mod에 걸렸다. 새 내부 시험이 공유하는 test_support로 직접 상태를 구성하도록 바꿨다. lint를 허용하거나 시험을 끄지 않았다.
```text
error: file is loaded as a module multiple times: `crates\hbs_project\src\results\..\..\fixtures\results.rs`
  |
  = help: replace all but one `mod` item with `use` items
  = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.98.0/index.html#duplicate_mod
  = note: `-D clippy::duplicate-mod` implied by `-D warnings`
  = help: to override `-D warnings` add `#[allow(clippy::duplicate_mod)]`

    Checking hbs_hilbench_double v0.1.0 (D:\hbstudio-wt\dev-a\crates\hbs_hilbench_double)
error: could not compile `hbs_project` (lib test) due to 1 previous error
warning: build failed, waiting for other jobs to finish...
[gate] FAIL [clippy]: cargo failed (exit 101)
```

개발 중 집중 검증에서 취소 결과 불명 장면의 fixture가 수락 가능한 envelope이었던 점을 바로잡았고, 프로젝트 교체 시험은 옛 서비스 엔터티를 보관해 실제 늦은 완료를 검사하도록 보강했다. 최종 gate에는 수정된 시험이 모두 포함된다.

## 접점

| M6-2b가 빌리는 곳 | 용도 |
|---|---|
| RecordView.result.text / text.stages() | Job→Summary→Result→Timing→Evidence, 준비된 문구만 읽기 |
| text.reasons | source, source_text, description |
| text.result 및 그 file.parts | 경로/파일 상태/선택 안내, 모델 소유 부분·줄 갈래, 원문·문제·행 잇기 문구 |
| 기존 ResultLinks.links / source.row | 같은 부분 인덱스의 보관본/현재 행 이동 자료 |
| ResultRequestError Display | 여섯 요청 오류의 사람 문구 |
| RunControlService.result_snapshot() | 별도 결과 조작 게시; 같은 서비스 엔터티 observe |

| 결과 요청 표면 | 조건과 오류 |
|---|---|
| select_result(id, path, cx) | 실행 서비스와 기록 필요. 경로를 그대로 전달. 연결/terminal/요약 조건 없음. |
| reread_result(id, cx) | 위 조건 + 고른 파일 필요. 경로를 한 번 다시 읽음. |
| relink_result(id, cx) | 위 조건 + 읽은 bytes 필요. 디스크 IO 없이 다시 잇음. |
| result_snapshot().record(id) | 준비된 세 Availability. 서비스 전은 ServiceNotOpen, 기록 부재는 MissingRun. |
| 반환 바깥 Err | 즉시 거절. 실행 서비스 요청 0회. kind/description/original로 표시. |
| 반환 Task 및 operations | Applied 또는 ResultRejection. MissingRun/NotChosen/NoReadBytes/Superseded/WrongModel/ServiceClosed는 결과 요청 오류와 같은 문구. |

ServiceNotOpen 문구는 “실행 서비스 열기 전: RESULT 요청 사용 불가”다. 고르지 않음과 읽은 바이트 없음은 별도 갈래이며, 즉시 거절은 선택을 바꾸지 않는다.

지금 문서 선택 규칙: 요청 순간 보이는 OpenDocument의 게시 disk.path가 RunSource.path와 같고 형식 문서가 아닐 때만 그 snapshot.document를 전달한다. 다른 열린 문서를 찾지 않고, .hbtc 원천/생성 CSV를 대신 주지 않는다. None도 명시적으로 그대로 전달한다.

M6-2b에서 할 일:
1. 사용자 파일 대화상자에서 받은 절대 경로를 select_result에 전달한다. 모델은 초기 폴더/파일 이름을 추정하지 않는다.
2. result_snapshot().record(id)의 select/reread/relink에서 단추 가능 여부와 이유를 빌린다.
3. 즉시 Err와 operations의 Rejected를 표시하고, 파일 실패는 결과 단계에서 읽는다.
4. 준비된 PartText/ResultLineDisplay로 줄을 그리고 기존 RowLink/순수 계층 자료로 이동한다.

공유 fixture: crates/hbs_project/fixtures/results.rs와 fixtures/run_control.rs에 추가만 했다. 새 소비자 시험은 tests/results_text.rs, tests/run_control_results.rs다.

## 지시서와 다른 점, 남은 것

없음. 결과 단계 화면·파일 대화상자·행 이동 UI는 M6-2b의 범위다. 시작·조회·취소 정책, RunService/RunModel 결과 요청 표면, 저장 형식, rowlink 공개 표면은 유지했다.

사용자 화면/창 조회, 데스크톱 입력, 실제 hilbench·장비·실제 AI 에이전트 실행은 하지 않았다. 새 시험은 창 없는 메모리 fixture와 target 아래 가짜 RESULT만 사용한다. 성공한 임시 폴더는 기존 fixture의 정리 규칙으로 지운다. 전체 gate에는 기존 프로세스 계약 시험도 포함된다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

없음. 기존 의존성과 프로젝트 표면만 사용했다. 외부 코드를 가져오지 않았다.

## "연동 미검증"으로 둔 가정

HC-215~225 및 행 잇기의 기존 P4 계약 상태를 유지했다. 메모리 응답은 실제 hilbench 증거가 아니다. RESULT 귀속, 인코딩, 해시/SourceLine도 미검증으로 표시한다. TIMING/TRACE/snapshots/BLF/BATCH_SUMMARY의 새 획득 경로와 새 가정은 만들지 않았다. 새 assumed-contract 항목 제안 없음.

## 매니저에게 요청

새 접점 20.6/22.7을 M6-2b에서 사용하면 된다. 후속 후보는 검사 패널과 함께 쓸 행 잇기 문구 정리다. 이번 범위에서 rowlink나 hbs_view_problems는 변경하지 않았다.

## 사용자 지시

> [dev-a] T116 r1: D:\hbstudio-wt\coord\tasks\T116-result-text\brief.md를 읽고 수행
