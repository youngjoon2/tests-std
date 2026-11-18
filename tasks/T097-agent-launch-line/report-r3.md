# T097 r3 보고
- Instruction-Rev: 13
- task: T097-agent-launch-line | round: 3 | status: done
- branch: task/T097-agent-launch-line | commit: fa99ab1d096c6f38fe756221af616705dfcc52fd | gate: PASS

## 변경 요약

r2 커밋 `90d220a579d4b60506ca20bb5fc777c00eef0781` 뒤에 커밋했다. rebase는 하지 않았다. fix-r3의 F1만 처리했고, 변경 파일은 `crates/hbs_project/tests/agent_launch.rs` 하나다. 작업 트리는 깨끗하다.

1. `location_and_missing_executable_open_failures_have_no_login_requirement`를 추가했다. Claude와 Codex 각각에서 자리 오류와 준비 뒤 실행 파일 소실을 실제 대화 서비스에 전달한다. 발생한 오류가 각각 Location과 MissingExecutable인지 확인하고, **`OpenFailure::login_requirement()` 자체가 None인지 직접 검증**한다.
2. 기존 네이티브 가짜 프로세스 시험에 인증 필요가 아닌 `session/new` 오류 `-32001`을 추가했다. 메시지는 인증 오류와 같은 `Authentication required`로 두어, 문구만으로 로그인 안내가 생기지 않는지 확인한다. 두 에이전트 모두 표시 API가 None이어야 한다. 기존 `-32000`의 로그인 자료·Codex 전용 폴더 양성 검증과 일반 턴 오류 원문 검증은 유지했다.
3. 리뷰 변이 A5와 같은 항상 `Some(&details.login)` 반환을 임시 적용했다. 새 시험의 None 검증이 실패해 변이를 검출했다. 제품 소스를 원본 바이트로 복원하고 전체 gate를 통과시켰다.

## 수용 기준별 근거

| 기준 | 근거 | 결과 |
|---|---|---|
| 1 | 이번 변경은 허용 경로의 시험 파일 하나. T046·T062·T093·설정을 포함한 전체 gate 통과. 누적 15개 경로 허용 | 충족 |
| 2·3·3-1·4 | 기존 실행 줄·설정·Codex 홈·Copilot 미정 시험 유지 및 전체 통과 | 유지 |
| 5 / F1 | 새 시험: 두 에이전트 × 자리 오류·실행 파일 없음의 네 조합에서 표시 API가 None. 네이티브 시험: 두 에이전트 × 일반 ACP 열기 오류에서 None, `-32000`에서는 로그인 자료 유지. 항상 Some 변이 검출 | 충족 |
| 6 | `native_argv_environment_meta_and_session_auth_errors_reach_conversation`: Claude/Codex 각각 성공·인증 오류·일반 오류의 여섯 대본. 실제 가짜 자식의 argv/env/meta와 원문·정리 결과 확인 | 충족 |
| 7·8 | 실행 규칙·Evidence·공개 표면·접점 문서는 이번 회차 변경 없음 | 유지 |
| 9 | gate PASS, 시험 수와 시간은 아래 기록. 커밋에는 허용 경로 하나만 포함 | 충족 |

## 설계 결정과 이유

- 오류를 수작업으로 조립하지 않고 기존 LaunchService와 ConversationService를 사용했다. 요청 준비 때는 유효한 표시 자료를 만들고, 열기 단계에서 자리 오류 또는 실행 파일 소실을 주입한다. 따라서 선택 가능 여부나 요청 준비 오류와 열기 오류를 혼동하지 않는다.
- 인증 상태 판정 자유 함수만 검사하지 않고 화면 소비자가 쓰는 `OpenFailure::login_requirement()`를 직접 호출한다. 에이전트 이름과 Codex 전용 폴더가 존재해도 인증 필요의 근거가 될 수 없다는 계약을 검증한다.
- 일반 ACP 오류는 인증 오류와 같은 메시지이지만 다른 코드다. 표시 API의 None 확인과 함께 NewSession 거절 및 인증 분류를 확인하여, 원하지 않은 다른 실패로 시험이 통과하지 못하게 했다. 오류 원문 보존, 자식 종료, 대화 폴더 정리, Codex 홈 보존 검증도 그대로 적용된다.
- 열기 결과는 별도 작업에서 게시되므로 기존 서비스 알림을 기다린다. 기존 T040/T056 감독으로 30초 상한을 적용하며 sleep이나 폴링을 추가하지 않았다. 가짜 자식은 한 번에 하나씩 실행한다.

## gate 출력

실행 명령:

```powershell
. .\ops\env.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T097-agent-launch-line\brief-v2.md
```

- 전체 gate 1회, PASS, 경과 **366.286초**.
- 출력된 시험 요약 합계: **1175 passed / 0 failed / 0 ignored**(doctest 포함). 시험 묶음 경과 시간 합계는 **229.87초**다. 빌드 및 gate의 나머지 시간과 구분한다.
- 관련 묶음: hbs_agent 단위 65개/6.33초, hbs_project 단위 223개/10.28초, agent_launch 계약 4개/2.41초, hbs_view_settings 단위 6개/1.94초.
- 신규 시험 함수는 1개이며 기존 네이티브 시험의 대본을 늘렸다. 제품 코드·접점·예제 실행 파일 소스는 바꾸지 않았다.
- Rust 1.98.1 MSVC, `-j 2`, 자기 worktree target을 사용했다. cargo를 동시에 실행하지 않았다.
- 최종 gate의 실패 부분은 없다. 마지막 요약부 원문:

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 19 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-a\Cargo.toml --metadata-path D:\hbstudio-wt\dev-a\target\gate-dependencies-c7f13cfd01d0443f8584fd564a3be1f3.json --workspace --all-features --locked --target x86_64-pc-windows-msvc --config D:\hbstudio-wt\dev-a\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 15 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

### F1 변이 검증

새 시험 하나를 선택해 정상 코드 통과를 먼저 확인한 뒤, `conversation/types.rs`의 `self.authentication_required().then_some(&details.login)`을 `Some(&details.login)`으로 임시 바꿨다. 같은 명령으로 실패를 확인하고 finally에서 원본 바이트를 복원했다. 복원 바이트 동일과 제품 파일의 git diff 없음도 확인했다.

```powershell
cargo test -p hbs_project --test agent_launch -j 2 --locked location_and_missing_executable_open_failures_have_no_login_requirement -- --exact
```

- 정상 코드: 1 passed / 0 failed, 시험 0.76초, 명령 경과 7.718초.
- 변이 코드: 0 passed / 1 failed, 시험 0.20초, 명령 경과 9.020초, 종료 코드 101. 아래의 Claude 자리 오류 None 검증이 실패했다. 컴파일이나 준비 실패로 변이를 잡은 것이 아니다.
- 이 선택 실행은 예제 실행 파일을 사용하지 않는 새 시험만 대상으로 했다. 네이티브 대본은 예제까지 빌드하는 최종 전체 gate에서 확인했다.
- 시험 작성 중 첫 선택 실행은 비동기 열기 결과를 기다리지 않아 `expected opening failure`로 실패했다(명령 33.132초, 시험 0.32초). 서비스 알림 대기로 보완한 뒤 위 정상 통과·변이 실패·최종 gate 통과를 확인했다.

변이 실패 부분 원문:

```text
worker-stderr.tail:

thread 'location_and_missing_executable_open_failures_have_no_login_requirement' (55436) panicked at crates\hbs_project\tests\agent_launch.rs:293:13:
Claude, missing_location=true: non-authentication opening failure must not request login
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    location_and_missing_executable_open_failures_have_no_login_requirement

test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.20s

error: test failed, to rerun pass `-p hbs_project --test agent_launch`
```

## 접점

변경 없음. 기존 `OpenFailure::login_requirement()` 계약을 직접 검증하는 소비자 시험만 보강했다. fixture는 `crates/hbs_project/tests/agent_launch.rs`, 기존 대화 fixture 및 네이티브 예제를 재사용한다.

## 지시서와 다른 점, 남은 것

F1은 완료했다. fix-r3에서 보류한 예제 실행 파일의 선택 시험 빌드 문제는 지시대로 변경하지 않았다. 실제 에이전트·로그인·장비 실행과 창 읽기·조작 없이 창 없는 시험으로 검증했다. 실제 화면의 시각적 확인은 이번 범위에 없다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

새 의존성·manifest·lock 변경이 없다. 외부 코드를 가져오거나 다운로드하지 않았다. 저장소 안의 기존 시험 도구를 재사용했다. gate의 아키텍처·의존성 방향·라이선스·출처 검사가 통과했다.

## "연동 미검증"으로 둔 가정

HC-241~244는 그대로다. 가짜 프로세스의 `-32000`/`-32001` 대본은 실제 Claude 또는 Codex의 로그인·환경·격리 동작을 확인한 것이 아니다. 새 가정 제안은 없다.

## 매니저에게 요청

없음. reviewer-hbstudio-2의 가벼운 리뷰 대상이며, F1에 대해 변이 하나를 검출한 근거를 위에 기록했다.

## 사용자 지시

> [dev-a] T097 r3: D:\hbstudio-wt\coord\tasks\T097-agent-launch-line\fix-r3.md를 읽고 수행
