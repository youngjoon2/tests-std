# T102 r2 보고
- Instruction-Rev: 13
- task: T102-deadline-tests | round: 2 | status: done
- branch: task/T102-deadline-tests | commit: 64be69fd4196e88d9c66acea4b668d82ba65a423 | gate: PASS

## 변경 요약

- F1: 독립 대역 감독의 Job 회수 상한을 10초에서 60초로 바꾸고, 성공과 실패에 회수 경과 시간을 별도로 기록한다. RPC 감독도 생성과 회수 시간을 각각 기록하여 기존 10초의 여유를 실측한다.
- F2: Job 종료·완료 포트 기다림의 오류를 감독까지 반환한다. 감독은 시험 이름, 기다린 작업, case/회수 상한, case 완료 여부, 각 경과 시간과 stdout/stderr 꼬리를 함께 남긴다. 회수 실패를 성공 또는 '회수됨'으로 표시하지 않는다.
- 함께 검토하도록 지정된 관찰: 대역 case 전체 상한은 180초에서 360초로 늘렸다. 진행이나 출력으로 연장하지 않는 절대 상한이고 회수 60초는 별도다.
- 실제 Windows WAIT_TIMEOUT을 반환받는 시험과 회수 실패 진단을 보존하는 시험을 추가했다. 기존 두 감독의 무응답 worker/자손 회수 시험도 유지했다.

## 수용 기준별 근거

1. r2 변경은 허용된 시험 지원 코드, 대역 감독 시험과 README뿐이다. 제품 코드·매니페스트·lock·hbs_project·공개 supervise 함수는 바꾸지 않았다. 재시도, ignore, 기존 시험 삭제가 없다.
2. 수정 전 대상 시험 10회는 실패 0, 외부 실행 시간 최댓값 22.8581984초였다. 보고된 10초 회수 초과는 이번 재현에서 발생하지 않았다. 수정 후 20회와 변경 패키지 전체 3회의 결과는 아래 표에 적었다.
3. 무응답 감지와 프로세스 회수는 두 `stalled_worker_deadline_reports_wait_and_reaps_tree` 시험으로 확인했다. 무응답 worker와 자손의 배타적 파일 핸들이 모두 풀려야 통과한다. 새 OS 오류·진단 시험과 변이 결과는 아래에 적었다.
4. 기존 벽시계 한도의 처리와 실측 근거를 아래 표에 적었다.
5. README의 case/회수 상한 및 진단 설명을 수정했다. RPC의 120초/10초 사실은 그대로이므로 지식 MCP 문서는 r1 수정 상태를 유지했다. TS-11 문장 변경 제안은 없다.
6. hbs_project는 수정 없이 전체 gate에서 통과했다.
7. 시험 수와 시간, gate 결과는 아래에 적었다.

### 부하 재현 명령과 결과

```powershell
. .\ops\env.ps1
cargo test -p hbs_hilbench_double --tests --no-run -j 2 --message-format=json > target\t102-r2-before-build.jsonl
powershell -NoProfile -ExecutionPolicy Bypass -File target\t102-r2-load.ps1 -Build target\t102-r2-before-build.jsonl -Label before -Repeat 10
cargo test -p hbs_rpc -p hbs_hilbench_double --tests --no-run -j 2 --message-format=json > target\t102-r2-after-build.jsonl
powershell -NoProfile -ExecutionPolicy Bypass -File target\t102-r2-load.ps1 -Build target\t102-r2-after-build.jsonl -Label after -Repeat 20
powershell -NoProfile -ExecutionPolicy Bypass -File target\t102-r2-load.ps1 -Build target\t102-r2-after-build.jsonl -Label suites -Repeat 3 -All
powershell -NoProfile -ExecutionPolicy Bypass -File target\t102-r2-inner-load.ps1 -Build target\t102-r2-after-build.jsonl -Repeat 3
```

각 측정 셸은 env.ps1이 설정한 CPU 14·15 묶음을 상속한 PowerShell 빈 고리 두 개를 `Start-Process ... -WindowStyle Hidden -PassThru`로 띄웠다. 두 PID의 affinity=49152를 확인하고 finally에서 그 PID만 종료해 HasExited=True를 확인했다. 부하는 두 번째 cargo가 아니다. 시험은 빌드한 실행 파일을 직접 실행했다. 대상 시험의 인자는 `--exact completed_shapes_are_saved_before_each_cli_and_mcp_wait --nocapture`, 전체 실행은 `--nocapture`다. 반복은 성공 여부와 무관하게 정해진 횟수를 모두 기록하며 실패를 재시도해 지우지 않는다.

| 실행 | 시험 수·결과 | 외부 실행 시간 |
|---|---|---|
| r1 코드 대상 시험, 수정 전 10회 | 10 통과 / 실패 0 | 합계 148.4003942초, 최대 22.8581984초 |
| 수정 후 대상 시험 20회 | 20 통과 / 실패 0 | 합계 318.2405439초, 최대 24.6406277초 |
| RPC 전체 3회(각 4 실행 파일) | 매회 74 통과, 총 222 / 실패·무시 0 | 41.8418508 / 36.2136785 / 32.1229762초 |
| 대역 전체 3회(각 11 실행 파일) | 매회 76 통과, 총 228 / 실패·무시 0 | 233.7734700 / 282.7937539 / 208.3656931초 |

위 시간은 실행 파일의 외부 측정 시간이며 각 패키지 행은 실행 파일들의 합이다. 감독 자체의 case 경과와 생성/회수 경과는 별도로 아래 표에 적었다. RPC 감독 case 기록 147건, 대역 감독 case 기록 93건과 대상 시험 추가 20건을 확인했다.

회수 측정에는 이미 종료한 worker뿐 아니라 실제 살아 있는 worker와 자손을 종료하는 경로도 포함했다. `inner-load.ps1`은 새 target 작업 폴더에서 같은 멈춤 회귀 시험을 worker 진입 인자와 함께 실행해, 바깥 감독이 성공 때 숨기는 내부 감독의 진단을 수집한다. 대역에는 stdin 장벽 허용 바이트 1을 보낸다. 내부 감독의 Job 소유·무응답 5초·회수 코드와 두 수명 핸들 검증은 그대로 실행한다. 제품 실행과 무관한 시험 전용 측정이다.

| 실제 무응답 트리 | 내부 case 기한 | 회수 경과 1·2·3회 | 무응답 판정·회수·수명 핸들 검증 완료까지 1·2·3회 |
|---|---|---|---|
| 대역 worker와 자손 | 5초 | 0.1234323 / 0.0763180 / 0.0417561초 | 5.2182438 / 5.2094464 / 5.1303251초 |
| RPC worker와 자손 | 5초 | 0.5165361 / 0.2352199 / 0.2611600초 | 5.8024780 / 5.6472697 / 5.5713029초 |

6회 모두 통과했다. RPC의 이 측정에서 생성 경과는 0.2227107 / 0.3875915 / 0.2863984초였다. 각 로그에는 의도한 내부 deadline 패닉과 그것을 검증한 바깥 회귀 시험의 `test result: ok`가 함께 있다.

원시 기록은 이 worktree의 `target/t102-r2-before.csv`, `t102-r2-after.csv`, `t102-r2-suites.csv`, `t102-r2-inner.csv`와 각 행의 log다. 집계 스크립트는 `target/t102-r2-stats.ps1`이다. 성공한 감독은 Job이 비었다는 완료를 받은 뒤에만 성공 시간을 기록한다. 실패 또는 의도된 변이의 기록은 target 아래에 보존했다. 전역 프로세스·창 검색은 하지 않았다.

### 멈춤·진단 회귀와 변이

- RPC와 대역의 `stalled_worker_deadline_reports_wait_and_reaps_tree`: 내부 case에 5초를 주입한다. 대역의 관측 상한은 새 계약 5초+회수 60초+진단 여유 1초에 맞춰 66초이며, RPC는 생성 10초+case 5초+회수 10초+1초=26초를 유지한다. deadline 실패, 기다리던 peer 설명, 회수 완료, 두 배타적 수명 핸들 해제를 모두 단정한다.
- `bounded::job_object::empty_completion_queue_timeout_returns_wait_context`: 프로세스를 한 번도 넣지 않은 새 Job의 빈 완료 포트에 실제 1ms 대기를 걸어 WAIT_TIMEOUT(os error 258)을 받는다. OS 오류 경로가 저수준에서 패닉하지 않고 무엇을 기다렸는지 담은 오류를 돌려줘야 한다. 이미 기한이 지났다는 분기만 검증하는 시험이 아니다.
- `reap_deadline_keeps_test_name_limits_and_worker_output`: 정상 종료한 fixture worker에 회수 상한 0을 주어 기한 실패를 확정적으로 만든다. 이름, 기다림, 두 상한, 경과 시간, case 완료 상태, stdout/stderr 꼬리를 모두 요구한다. worker는 기한 주입 전에 정상 종료하므로 살아 있는 프로세스를 남기지 않는다.

```powershell
. .\ops\env.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File target\t102-r2-mutate.ps1
```

각 변이는 `cargo test -p <package> --test <target> -j 2 <case> -- --exact --nocapture`로 실행했다. 원본 바이트를 finally에서 복원하고 최종 시험 실행 파일을 다시 빌드했다.

| 변이 | 실패한 회귀 | 결과·빌드 포함 시간 |
|---|---|---|
| 대역의 `finished && status.success()`를 `!finished || status.success()`로 변경 | 대역 stalled worker | exit 101, 6.862621초; `a stalled worker must fail, even after successful tree reaping` |
| RPC의 결과 조건에 `result.is_err() ||` 추가 | RPC stalled worker | exit 101, 10.6970274초; 같은 무응답 실패 단정 |
| 완료 포트 오류 반환을 `panic!("Windows test Job: {error}")`로 변경 | 빈 완료 포트 OS timeout | exit 101, 9.1463677초; OS 오류 패닉을 그대로 잡음 |
| 상위 회수 진단을 `Windows test Job: {reaped:?}`만 남기도록 변경 | 회수 진단 보존 | exit 101, 4.0899211초; `missing reaping owned test tree reap_diagnostic_worker` |

## 설계 결정과 이유

두 감독은 고정 case 상한과 별도 회수 상한 원칙을 유지한다. 진행 신호를 새로 만들지 않으므로 끝없이 진행하는 경우에도 전체 상한을 연장할 수 없다. 독립 대역 감독을 RPC에 의존시키거나 두 구현을 합치지 않았다.

대역 전체 case의 이번 측정 최댓값은 `every_scenario_runs_all_five_queries_against_independent_contract_expectations`의 63.3602654초다. 더 느렸던 r1의 `every_run_scenario_obeys_the_independent_contract` 146.1651243초를 기준으로 잡으면, 360초는 약 2.46배이고 213.8348757초 여유다. 이전 180초의 약 1.23배 여유를 두 배로 보강했다. 이번 측정만 기준으로 보면 약 5.68배다. case 경과에는 회수·기록 정리도 포함되므로 실제 case 기다림의 상한과 비교할 때 보수적인 값이다.

대역 회수의 이번 최댓값은 정상 suite의 `partial_advertisement_keeps_unadvertised_opaque_keys_and_legacy_results` 0.3202639초다. 살아 있는 자손을 종료한 별도 측정은 최대 0.1234323초였다. 이전 gate에서 10초를 넘긴 사실을 우선하여 60초를 택했고, 이번 관측 최댓값 대비 여유는 약 187배다. **이전 실패의 실제 완료 시간은 측정되지 않았고 이번에는 재현되지 않았다.** 60초가 그 당시의 부하를 포괄한다는 실측 증거로 바꿔 쓰지 않는다. 이번 20회와 전체 3회에서 실패가 없었다는 범위의 확인이다.

RPC는 생성 최대 3.5219354초(`malformed_input_is_visible_and_connection_continues`), 회수 최대 0.5165361초(실제 무응답 트리)를 관측했다. 생성 10초는 약 2.84배·6.4780646초 여유이고, 회수 10초는 약 19.36배·9.4834639초 여유다. 따라서 RPC의 숫자는 유지한다. '단일 작업이라 충분하다'는 r1 설명을 이 측정 근거로 대체한다. 이번 RPC 전체 case 최댓값은 15.7295856초이며, r1의 더 긴 32.2542789초를 포함해도 기존 120초가 약 3.72배다.

일반 대역의 진짜 무응답은 case 360초에서 판정하고 회수는 별도 최대 60초다. RPC는 생성 최대 10초, case 120초, 회수 최대 10초다. 주입한 5초 회귀는 같은 경로의 멈춤 판정과 회수를 확인한 것이며, 기본 360초/120초를 끝까지 기다려 실측했다는 뜻은 아니다. 이 PC에서 관측한 부하·상한 여유를 모든 PC의 보장이나 제품/hilbench 응답 시간으로 해석하지 않는다.

### 벽시계 한도 처리

| 위치 | r2 처리 | 부하 측정·이유 |
|---|---|---|
| RPC CASE_LIMIT / until | 120초 유지, 진행·출력으로 갱신하지 않음 | 이번 case 최대 15.7295856초, r1 포함 최대 32.2542789초 |
| RPC 생성 | 10초 유지, 별도 시간 기록 추가 | 최대 3.5219354초, 약 2.84배 여유 |
| RPC 회수 | 10초 유지, 별도 시간·실패 상한/경과 기록 추가 | suite 최대 0.3944278초, 실제 무응답 트리 포함 최대 0.5165361초 |
| 대역 case | 180 → 360초 | 이번 최대 63.3602654초, r1 포함 최대 146.1651243초 대비 약 2.46배 |
| 대역 Job 회수 | 10 → 60초, 고정 기한·완료 사건 대기 유지 | 이번 최대 0.3202639초; 과거 10초 초과 기록은 실제 완료 시간 미측정이며 재현 안 됨 |
| cli stdout EOF | 10초 유지 | 변경 없음. 대역 전체 3회에서 모든 직접 EOF 시험 통과 |
| job response/finish/Drop recv_timeout | 10초 유지 | 변경 없음. 대역 전체 3회 통과 |
| mcp line/finish/EOF recv_timeout | 10초 유지 | 변경 없음. 대역 전체 3회 통과 |
| advance_clock / poll_job(Duration) / query_due | 변경 없음 | 가짜/논리 시각이며 벽시계 상한이 아님 |
| 기존 무응답 회귀 | 내부 case 5초 유지; 대역 관측 상한만 새 회수 계약에 맞춰 66초 | 기다림 실패·회수·수명 핸들 단정은 그대로. RPC 관측 26초 유지 |
| 새 회수 진단 회귀 | 정상 fixture case 60초, 회수 0초 주입 | 이미 종료한 worker에 기한 실패를 확정하여 진단 누락을 검증. 일반 정책을 설정으로 바꾸지 않음 |
| 새 OS 오류 회귀 | 빈 완료 포트에 1ms 대기 | 실제 WAIT_TIMEOUT 경로의 오류 전달 검증. sleep·폴링 없음 |

## gate 출력

최종 gate는 한 번 실행해 PASS했다. 507.8267211초, 1,249개 통과 / 실패 0 / 무시 0이다. 시험 0개인 대상까지 포함한 test/doc-test 실행 128개가 출력한 시간 합계는 154.66초다. r2 변경은 5개 파일이며, gate는 지시서 기준 커밋부터 r1을 포함한 9개 변경 경로가 모두 허용 범위임을 확인했다. 원시 로그와 집계는 `target/t102-r2-gate.log`, `target/t102-r2-gate-counts.json`이다.

```powershell
. .\ops\env.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T102-deadline-tests\brief.md
```

실제 호출은 위 명령을 실행하고 출력·경과 시간을 저장하는 `target/t102-r2-gate.ps1`을 거쳤다. gate의 마지막 요약부는 다음과 같다. 실패 부분은 없다.

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 20 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-a\Cargo.toml --metadata-path D:\hbstudio-wt\dev-a\target\gate-dependencies-9d230f25706547c79be24a01ace939be.json --workspace --all-features --locked --target x86_64-pc-windows-msvc --config D:\hbstudio-wt\dev-a\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 9 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

## 접점

없음. 기존 외부 패키지가 경로로 포함하는 supervise/block_on 함수의 서명과 뜻은 그대로다. 한도 주입은 시험 내부 함수에만 추가했다.

## 지시서와 다른 점, 남은 것

없음. 지시대로 rebase 없이 r1의 94423cacf2b234d0bd009550ca1e58e8d33944b7에 이어 커밋했다. F1·F2와 대역 전체 상한의 관찰만 다뤘다. 실제 GUI·AI 에이전트·hilbench·장비는 실행하지 않았다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

없음. 외부 코드·크레이트를 가져오지 않았다.

## "연동 미검증"으로 둔 가정

새 가정 없음. 시험 전용 감독 변경이며 hilbench 동작을 추정하지 않았다.

## 매니저에게 요청

없음.

## 사용자 지시

> [dev-a] T102 r2: D:\hbstudio-wt\coord\tasks\T102-deadline-tests\fix-r2.md를 읽고 수행
