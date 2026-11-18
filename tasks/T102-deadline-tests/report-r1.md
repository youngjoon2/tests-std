# T102 r1 보고
- Instruction-Rev: 13
- task: T102-deadline-tests | round: 1 | status: done
- branch: task/T102-deadline-tests | commit: 94423cacf2b234d0bd009550ca1e58e8d33944b7 | gate: PASS

## 변경 요약

- RPC 감독의 case 상한 30초와 독립 대역 감독의 case 상한 60초를 각각 120초와 180초로 늘렸다. 진행/출력으로 갱신하지 않는 절대 상한이다. 생성·회수와 개별 응답 상한 10초는 유지했다.
- 두 감독 모두 기존 공개 함수/진입 기록/출력 보관/Job 소유와 회수 계약을 유지했다. 내부 실행 경로에 짧은 한도를 주입할 수 있게 해 무응답 회귀 시험을 추가했다.
- worker와 자손이 끝나지 않는 future를 기다리는 동안 각각 배타적 파일 핸들을 쥐게 했다. 감독의 기한 실패, 기다림 진단, Job 회수, 두 프로세스의 핸들 해제를 함께 검증한다.
- 대역 README와 지식 MCP 접점 문서의 상한 문장을 수정했다. 제품, 매니페스트/lock, hbs_project는 바꾸지 않았다.

## 수용 기준별 근거

1. 변경 경로는 허용된 시험/지원 코드와 두 문서뿐이다. 원래 15개 조합 시험과 단정은 그대로다. 재시도, ignore, 삭제한 시험이 없다.
2. CPU 14·15 affinity를 상속한 PowerShell 빈 고리 두 개를 띄우고, 먼저 빌드한 실행 파일을 직접 실행했다. 수정 전 10회 실패 0, 최대 24.5025745초: 보고된 30초 초과를 이번 부하에서는 재현하지 못했다. 수정 후 결과는 아래 표와 같다.
3. RPC `support::bounded_tests::stalled_worker_deadline_reports_wait_and_reaps_tree`, 대역 `stalled_worker_deadline_reports_wait_and_reaps_tree`가 5초를 주입해 실제 무응답 worker/자손을 실패·회수한다. 일반 시험 case는 RPC 120초/대역 180초의 고정 상한이며 회귀 시험의 5초와 구별한다. 진행 갱신 정책을 선택하지 않았으므로 별도 무한 진행 정책/시험은 추가하지 않았다.
4. 모든 기존 벽시계 한도의 처리 표를 아래에 적었다.
5. 두 문서의 전체 상한은 RPC 120초/대역 180초이며 생성·회수/개별 교환은 10초다. TS-11과 어긋나는 변경은 없다.
6. hbs_project 수정 없이 전체 gate로 검증했다.
7. 시험 수·시간·gate 결과는 아래에 기록했다.

### 실행 명령과 부하

```powershell
. .\ops\env.ps1
cargo test -p hbs_hilbench --lib --no-run -j 2 --message-format=json > target\t102-before-build.jsonl
powershell -NoProfile -ExecutionPolicy Bypass -File target\t102-load.ps1 -Build target\t102-before-build.jsonl -Label before -Repeat 10
cargo test -p hbs_rpc -p hbs_hilbench_double -p hbs_hilbench -p hbs_agent -p hbs_knowledge_mcp --tests --no-run -j 2 --message-format=json > target\t102-after-build.jsonl
powershell -NoProfile -ExecutionPolicy Bypass -File target\t102-load.ps1 -Build target\t102-after-build.jsonl -Label after -Repeat 20
powershell -NoProfile -ExecutionPolicy Bypass -File target\t102-load.ps1 -Build target\t102-after-build.jsonl -Label suites -Repeat 3 -All
powershell -NoProfile -ExecutionPolicy Bypass -File target\t102-final-double.ps1
```

로컬 측정 스크립트는 `compiler-artifact`의 test 실행 파일을 고른다. 같은 셸에서 `Start-Process powershell.exe -ArgumentList '-NoProfile', '-Command', 'while ($true) {}' -WindowStyle Hidden -PassThru`를 두 번 실행하며, 상속된 affinity 49152(0xC000)를 확인한다. 각 실행은 `& $artifact.executable --exact job_tests::feature_schemas_reject_independently_and_keep_original_list --nocapture`, 전체 시험은 `& $artifact.executable --nocapture`다. finally에서 생성한 PID만 Stop-Process하고 해당 Process의 WaitForExit/HasExited를 확인한다. 두 번째 cargo를 부하로 쓰지 않았다. 반복은 수용 기준의 고정 횟수이며 실패 때 다시 실행하는 로직이 없다.

문제 시험 단독 반복은 원래 이름을 그대로 `--exact`로 골랐고, 15개 조합과 모든 단정을 바꾸지 않았다.

| 단계 | 횟수 | 실패 | 실행 파일 최대 시간 | 합계 |
|---|---:|---:|---:|---:|
| 수정 전 RPC 상한 30초 | 10 | 0 | 24.5025745초 | 195.7774575초 |
| 수정 후 RPC 상한 120초 | 20 | 0 | 27.7775763초 | 415.7386493초 |

아래 시간은 패키지 안의 실행 파일 시간을 더한 값이다. 단일 case의 감독 시간과 다르다. 시험 수는 libtest의 마지막 결과 줄에서 집계했고 fixture 진입 시험도 포함한다.

| 패키지/감독 값 | 실행 파일 수/회 | 시험 수/회 | 1회 시간 | 2회 시간 | 3회 시간 | 3회 실패 |
|---|---:|---:|---:|---:|---:|---:|
| hbs_rpc / 최종 120초 | 4 | 74 | 75.189초 | 28.143초 | 32.382초 | 0 |
| hbs_hilbench / 최종 RPC 120초 공유 | 13 | 130 | 56.149초 | 31.051초 | 24.029초 | 0 |
| hbs_agent / 최종 RPC 120초 공유 | 6 | 126 | 104.289초 | 95.990초 | 52.409초 | 0 |
| hbs_knowledge_mcp / 최종 RPC 120초 공유 | 5 | 14 | 22.859초 | 2.813초 | 3.887초 | 0 |
| 대역 / 중간 측정값 120초, 전체 시험 | 11 | 66 | 518.576초 | 368.250초 | 217.332초 | 0 |
| 대역 / 최종 180초, 감독 아래 시험 전체 | 8 | 47 | 263.318초 | 137.831초 | 110.121초 | 0 |

앞의 다섯 행은 39개 실행 파일 × 3회 = 117회, 시험 410개 × 3회 = 1,230개 통과다. 반복별 합계는 777.0635111 / 526.2465896 / 330.0389675초다. 이 측정에서 대역의 전체 시나리오/다섯 조회 case가 111.9803973초여서 120초의 여유가 작다고 판단했고, 대역만 180초로 올린 뒤 마지막 행을 별도로 실행했다. 최종 대역 검증은 24회 실행 파일 / 141개 시험 통과다. RPC 120초의 실행 경로와 한도는 그 사이 바꾸지 않았고, 관련 주석만 정리했다.

`t102-final-double.ps1`은 `cargo test -p hbs_hilbench_double --tests --no-run -j 2 --message-format=json`으로 다시 빌드한다. `contract`, `debug_contract`, `inspect_contract`, `locator_contract`, `job`, `probe`, `run_contract`, `supervisor`의 8개 실행 파일을 골라 `t102-load.ps1 -All -Repeat 3`으로 실행한다. 감독을 쓰지 않고 한 번의 응답/EOF를 10초로 기다리는 `cli`/`mcp` 및 대역 bin은 이 추가 반복에서 제외했다. 이들의 구현과 10초 값은 그대로이며, 앞의 전체 시험 3회에서 이미 확인했다. 최종 24회와 exit 0을 검사한 뒤 아래 최종 gate를 실행한다.

각 단계의 부하 프로세스는 생성한 두 PID만 종료하고 `HasExited=True`를 확인했다. 성공한 감독 case는 Job 회수 완료 이후에만 성공/시간 기록을 내며, 새로운 회귀 시험은 자손의 수명 핸들 해제까지 확인한다. 프로세스/창 전역 검색 없이 소유한 트리만 확인했다. 원시 기록은 `target/t102-before.csv`, `t102-after.csv`, `t102-suites.csv`, `t102-final-double.csv`와 각 행의 log 파일에 있다. 집계는 `target/t102-stats.ps1` 및 `*-counts.csv`, `*-cases.csv`다.

### 멈춤과 변이

실제 무응답 회귀 시험은 5초의 같은 감독 경로를 사용한다. RPC는 생성 10초 + case 5초 + 회수 10초에 스케줄링 오차 1초를 더한 26초 이내를, 대역은 case 5초 + 회수 10초에 오차 1초를 더한 16초 이내를 단정한다. 각각 기다리던 peer 설명, deadline 초과, 회수 진단을 요구하고, 두 배타적 파일을 읽어 영구 대기 중 쥐고 있던 프로세스 수명 핸들의 해제를 확인한다. 파일 읽기는 Job이 비었다는 회수 결과 이후다. 다른 프로세스/창을 열거하지 않는다.

부하 아래 RPC 회귀 case의 감독 기록은 10.5458342 / 7.5696295 / 6.8516365초다. 최종 180초 대역 정책에서 같은 5초 주입 회귀 case는 5.3490787 / 5.5172263 / 5.4726053초다. 이 수치는 내부 멈춤의 기한 실패를 포착하고 회수/진단 단정을 끝낸 회귀 case 전체의 시간이다.

변이 둘은 deadline 초과를 실패로 판단하는 조건을 제거하고, 시간 초과와 정상 완료 모두를 성공으로 받게 했다. 정리 코드는 그대로 두어 실패 판정 자체를 검증했다.

| 변이 | 실행 | 결과 |
|---|---|---|
| RPC 결과 조건에 `result.is_err() ||` 추가 | `cargo test -p hbs_rpc --test transport -j 2 stalled_worker_deadline_reports_wait_and_reaps_tree -- --nocapture` | exit 101; `a stalled worker must fail, even after successful tree reaping: ()`; 실행 9.59초, 빌드 포함 15.959초 |
| 대역 `finished && status.success()` → `!finished || status.success()` | `cargo test -p hbs_hilbench_double --test supervisor -j 2 stalled_worker_deadline_reports_wait_and_reaps_tree -- --nocapture` | exit 101; 같은 기대 단정 실패; 실행 5.97초, 빌드 포함 13.689초 |

변이 코드는 두 원본 바이트 배열로 finally에서 복원했고, 그 뒤 gate와 부하 반복을 실행했다. 변이의 실패 폴더/로그는 진단용으로 target 아래 남겼다.

## 설계 결정과 이유

누적 작업용 고정 상한을 늘렸다. 단일 case의 기존 조합과 검증 강도를 유지하면서, 출력/진행 신호를 새로 정의하거나 시험/peer 사이 새 통로를 만들 필요가 없다. 무한 진행도 RPC 120초/대역 180초의 전체 상한을 갱신할 수 없다. 두 감독은 의존/구현을 합치지 않았고 동일한 상한 정책만 적용했다.

RPC 감독을 공유하는 case의 측정 최댓값은 `failed_initialization_is_terminal_with_original_response`의 32.2542789초다. 120초는 약 3.72배이며 여유는 87.7457211초다. 원래 문제 시험도 전체 반복에서는 32.1987564초에 정상 완료되어, 기존 30초 경계를 넘는 정상 실행을 관찰했다. 이는 수정 전 10회의 실패를 재현했다는 뜻은 아니다.

최종 대역 3회에서 가장 긴 case는 `every_run_scenario_obeys_the_independent_contract`의 146.1651243초다. 180초는 약 1.23배이며 여유는 33.8348757초다. 앞선 120초 단계의 전체 조회 case 111.9803973초까지 포함해, 대역은 RPC보다 많은 peer의 누적 작업을 위한 별도 숫자를 택했다. 동일한 원칙은 '진행으로 갱신하지 않는 고정 전체 상한 + 별도 회수 상한'이며 두 숫자를 같게 강제하지 않았다.

그 대가로 일반 case의 진짜 무응답 감지는 종전 RPC 30초/대역 60초에서 RPC 120초/대역 180초가 된다. RPC 생성 10초와 회수 10초는 별도이고, 대역 회수도 별도 10초다. 회귀 시험은 이와 같은 코드 경로를 5초로 검증한 것이며 기본 120초/180초를 실제로 모두 기다린 측정은 아니다. 이 PC의 CPU/부하 재현은 모든 사용자 PC에 대한 보장이 아니며 제품이나 hilbench 응답 시간도 아니다.

### 벽시계 한도 처리

| 위치 | 처리 | 이유/검증 |
|---|---|---|
| RPC `bounded.rs` CASE_LIMIT, `until` | 30 → 120초; 절대 기한/깨움 대기 그대로 | peer 여러 개의 누적 작업을 허용. 전체 상한 갱신 없음 |
| RPC REAP_LIMIT(생성/회수) | 각 10초 유지 | 단일 생성/Job 회수 작업. 누적 15 peer 작업이 아니다. 공유 이용 패키지 부하 반복 및 멈춤 시험 통과 |
| 대역 `bounded.rs` 전체 기다림 | 60 → 180초 | RPC와 동일 정책, 별도 구현/의존 유지 |
| 대역 `job_object.rs` 회수 deadline | 10초 유지 | Job 종료 완료 사건 대기. 진행에 따라 갱신하지 않음. 자손 포함 회수 시험 통과 |
| `cli.rs` stdout EOF | 10초 유지 | 한 프로세스의 EOF 한 번. 부하 전체 반복 통과 |
| `job.rs` response/finish/Drop의 recv_timeout | 10초 유지 | 응답 또는 EOF 하나의 기다림. case 전체 누적 시간과 다름. 부하 전체 반복 통과 |
| `mcp.rs` line/finish/EOF 시험의 recv_timeout | 10초 유지 | 응답/EOF 단위 대기. 부하 전체 반복 통과 |
| advance_clock / poll_job(Duration) / query_due | 변경 없음 | 가짜/논리 시각이며 벽시계 deadline이 아님 |
| 새 멈춤 회귀 시험 | 내부 감독 5초; 관측 상한 RPC 26초/대역 16초 | 별도 설정/환경 변수 없이 같은 실행·회수 경로를 짧게 검증 |

## gate 출력

최종 gate PASS: 269.7114898초. 1,238개 통과 / 실패 0 / 무시 0. 128개 test/doc-test 실행(시험 0개인 대상 포함)의 표시 시간 합계는 157.42초다. 최종 소스의 변경 경로 8개를 허용 범위로 확인했다. 초기 120초 대역 정책에서도 gate가 PASS했고 910.6737744초가 걸렸으며, 상한 보강과 주석 정리 뒤 최종 gate를 다시 통과시켰다.

```powershell
. .\ops\env.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T102-deadline-tests\brief.md
```

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 20 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-a\Cargo.toml --metadata-path D:\hbstudio-wt\dev-a\target\gate-dependencies-a485922d272243fda655e30762202f90.json --workspace --all-features --locked --target x86_64-pc-windows-msvc --config D:\hbstudio-wt\dev-a\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 8 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

## 접점

없음. 기존 공개 시험 지원 함수의 서명과 의미를 유지했다. 테스트 모듈 내부 호출용 한도 주입 함수만 추가했다.

## 지시서와 다른 점, 남은 것

없음. 지시서 머리의 기준 9fba2597e92f97cca0088975484ea7750d3624ba에서 브랜치를 만들었다. 본문의 67b7a6c는 초안 대조 설명으로 보았다. hbs_project의 시험에 관찰된 같은 실패는 없다. 실제 GUI/에이전트/hilbench/장비는 실행하지 않았다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

없음. 새 외부 코드/크레이트는 없다. 두 멈춤 fixture의 `clippy::zombie_processes` 허용은 자손을 의도적으로 대기시켜 감독의 회수 책임을 검증하는 함수에만 두었고, 이유를 바로 위 주석에 적었다.

## "연동 미검증"으로 둔 가정

새 가정 없음. 시험 전용 감독 변경이며 hilbench 동작을 추가로 추정하지 않았다.

## 매니저에게 요청

없음. TS-11 수정 제안도 없다.

## 사용자 지시

> [dev-a] T102 r1: D:\hbstudio-wt\coord\tasks\T102-deadline-tests\brief.md를 읽고 수행
