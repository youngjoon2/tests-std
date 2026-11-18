# T097 r1 보고
- Instruction-Rev: 13
- task: T097-agent-launch-line | round: 1 | status: blocked
- branch: task/T097-agent-launch-line | commit: d3b8b76419073305651687163487f0728b2387d0 | gate: FAIL

## 변경 요약

설정 snapshot에서 Claude·Codex의 기존 `LaunchRequest`를 만드는 표면을 구현하고 중간 커밋했다. 변경은 허용된 14개 파일뿐이며 작업 트리는 깨끗하다. 기준 커밋은 지시서의 `ec7886d5cb1c40eca90c74453dee98d40c0129f0`이다.

- `hbs_agent::launch_line`에 이름별 실행 규칙, HC-241~244의 출처·판·근거, 미검증 표시와 로그인 표시 자료를 모았다.
- `hbs_project::conversation::launch::LaunchService`가 설정 변경을 관찰하고 세 에이전트의 상태를 재계산한다. 요청 생성은 현재 게시된 설정 snapshot을 새로 읽어 백그라운드에서 수행한다.
- Codex 전용 폴더는 `local_app_data/hbstudio/codex-home`이다. 조회 때 만들지 않고 준비 때만 생성한다. 기존 내용은 읽거나 정리하지 않으며 대화 정리 대상과 분리했다.
- `OpenFailure::login_requirement`는 열기의 인증 필요 오류에만 선택한 에이전트와 전용 폴더 자료를 연결한다. 기존 오류 원문·cleanup과 일반 턴 오류는 유지한다.
- 설정 9의 확장자 전용 거절을 제거했다. `.cmd` 등도 절대 경로 값으로 저장되고 기존 경로 관찰에서 사용 불가가 된다.

최종 gate는 범위 밖 UI 시험에서 중단됐다. `crates/hbs_view_settings/src/tests.rs:343`의 시험은 `.cmd` 입력을 설정 오류로 거절하고 기존 파일을 유지해야 한다고 단정한다. 이는 이번 결정 4-1의 저장 허용과 충돌한다. 이 파일은 수정 가능 경로에 없으므로 고치지 않았다. AGENTS.md 7절의 범위 밖 수정 필요 시 중단·보고 절차를 따른다.

## 수용 기준별 근거

| 기준 | 구현·검증 근거 | 상태 |
|---|---|---|
| 1 | 변경 14개 파일의 diff가 허용 범위 안이다. manifest/lock 변경 없음. 기존 hbs_agent·hbs_project 시험은 통과. 기존 UI의 설정 9 시험 하나는 폐기된 확장자 계약 때문에 실패 | 일부 충족, 차단 |
| 2 | `status_observes_settings_and_preparation_uses_current_snapshot`: Claude 단일 exe, 빈 argv/env, 정확한 meta, 격리 옵션과 미검증 표시, 빈 값·없는 파일·잘못된 설정 원문 확인 | 통과 |
| 3 | 같은 시험: Codex 세 경로, 정확한 argv와 환경 두 쌍, 여러 실패 칸 전체 보존, 조회 시 폴더 미생성, 준비 시 생성, 기존 시험 파일 보존. `home_failure_is_visible_without_alternate_location_or_login_probe`: 파일 점유·공유 거절·위치 실패. `persistent_home_rejects_reparse_leaf_and_ancestor_without_following`: 실제 reparse 거절 | 통과 |
| 3-1 | `cli_non_exe_is_saved_and_unavailable_like_other_executable_paths`: Claude/Codex `.cmd` 저장·재읽기·동일 경로 상태·Codex 실패 이유 확인. 기존 invalid-value 시험에서 `.cmd/.js/.bat`를 설정 오류로 단정하던 기대만 제거 | 모델 통과, UI 시험 수정 필요 |
| 4 | Copilot 경로가 있어도 HC-244 Undetermined와 요청 없음 | 통과 |
| 5 | 설정 변경 알림과 새 경로·revision 반영 시험. 실제 가짜 프로세스의 `session/new` -32000에서 에이전트별 로그인 표시 자료·Codex 전용 위치·원문과 회수 결과 확인 | 통과 |
| 6 | `native_argv_environment_meta_and_session_auth_errors_reach_conversation`: 네이티브 가짜 프로세스 4회(Claude/Codex 각각 성공 열기·인증 실패), 매번 하나씩 실행. 자식의 argv·환경 기록 및 session/new meta 확인. 일반 첫 턴 오류도 원문 유지 | 통과 |
| 7 | 제품의 Agent 분기는 launch_line 한 모듈. Evidence에 contract/version/source, 상수 옆 출처 주석 | 코드 검토 |
| 8 | 접점 9의 13절 추가, 접점 2의 17.1 문장 교정·17.7 추가, 설정 접점은 허용된 9번 문장만 교정 | 반영 |
| 9 | 새 시험 5개는 모두 통과했으나 전체 gate는 범위 밖 UI 시험에서 FAIL. 아래 시간·출력 참조 | 미충족, 차단 |

## 설계 결정과 이유

1. 에이전트 모듈이 settings에 의존하지 않도록 `Inputs<E>`로 기존 판정 결과를 받는다. 모델은 T096 `codex_availability()`를 그대로 소비하며 이름별 실행 규칙을 복제하지 않는다.
2. 기존 LaunchRequest 필드를 바꾸지 않고 `PreparedLaunch { request, details, settings_revision }`로 표시 자료를 함께 반환한다. 기존 확인 절차를 우회하거나 확인 후 요청을 다시 조립하지 않는다.
3. 준비 서비스는 SettingsService 알림으로만 갱신한다. IO는 백그라운드에서 하고 오래된 revision의 상태 결과는 버린다. prepare는 선택기 캐시 대신 현재 snapshot을 읽는다. 폴링·파일 감시·새 설정·환경 변수 읽기·실행 파일 탐색은 없다.
4. 전용 폴더는 기존 DirectoryGuard의 경로/reparse 검사를 재사용한다. 생성 중 부모를 고정하되 대화 전체의 잠금이나 격리를 주장하지 않는다. 별도 로그인 데이터의 정리 소유권은 갖지 않는다.
5. 가짜 exe는 Cargo가 빌드하는 개발 전용 example이다. 시험의 target 예약 폴더에 복사하고 같은 stem의 계획 파일을 제공하여, 제품 argv나 환경에 시험용 인자를 추가하지 않고 전송을 확인한다. 자식 대기는 기존 T040/T056 감독(사례 30초, 준비/회수 10초)의 적용을 받는다. 실제 에이전트는 실행하지 않았다.

## gate 출력

명령은 지시서대로 `ops/env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools/gate.ps1 -Brief <T097 brief.md>`다. cargo는 gate만 실행했고 동시 실행하지 않았다. gate의 `-j 2`, Rust 1.98.1 MSVC, worktree target을 사용했다.

- 첫 gate: 419.121초. 852 passed / 1 failed까지 진행. 새 시험의 기대 CODEX_HOME 문자열만 `/`로 남아 실제 Windows 구분자와 달랐다. 기대 경로를 구성요소별 join으로 수정했다.
- 최종 gate: 255.850초. 중단 시점까지 1120 passed / 1 failed. 출력된 시험 묶음 경과 시간 합계는 221.70초다(빌드·프로세스 시작 등 gate 전체 시간과 구분).
- 최종 관련 묶음: hbs_agent 단위 64개/1.07초, hbs_project 단위 223개/8.70초, 신규 agent_launch 계약 3개/3.79초. 신규 시험은 이 세 묶음 안의 총 5개다.
- format·clippy는 두 번 모두 통과. 최종 실패는 hbs_view_settings 5 passed / 1 failed, 1.76초. 그 뒤 dependencies·paths gate 단계에는 도달하지 못했다. 경로 범위는 git diff로 별도 확인했다.

아래는 각 실행의 실패 부분과 마지막 요약을 그대로 옮긴 것이다.

First gate

```text
failures:

---- status_observes_settings_and_preparation_uses_current_snapshot stdout ----

thread 'status_observes_settings_and_preparation_uses_current_snapshot' (75128) panicked at crates\hbs_project\tests\agent_launch.rs:148:5:
assertion `left == right` failed
  left: [("CODEX_PATH", "D:\\hbstudio-wt\\dev-a\\target\\t074-tests\\44072-1794963700276507300\\가짜 CLI.exe"), ("CODEX_HOME", "D:\\hbstudio-wt\\dev-a\\target\\t074-tests\\44072-1794963700276507300\\hbstudio\\codex-home")]
 right: [("CODEX_PATH", "D:\\hbstudio-wt\\dev-a\\target\\t074-tests\\44072-1794963700276507300\\가짜 CLI.exe"), ("CODEX_HOME", "D:\\hbstudio-wt\\dev-a\\target\\t074-tests\\44072-1794963700276507300\\hbstudio/codex-home")]
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    status_observes_settings_and_preparation_uses_current_snapshot

test result: FAILED. 2 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.62s

error: test failed, to rerun pass `-p hbs_project --test agent_launch`
[gate] FAIL [tests]: cargo failed (exit 101)
```

Final gate

```text
failures:

---- tests::cli_row_uses_model_verdict_and_exposes_help_rejection_and_reset stdout ----

thread 'tests::cli_row_uses_model_verdict_and_exposes_help_rejection_and_reset' (74160) panicked at crates\hbs_view_settings\src\tests.rs:343:5:
assertion failed: f.status().contains(".exe 파일만 허용")
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    tests::cli_row_uses_model_verdict_and_exposes_help_rejection_and_reset

test result: FAILED. 5 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.76s

error: test failed, to rerun pass `-p hbs_view_settings --lib`
[gate] FAIL [tests]: cargo failed (exit 101)
```

## 접점

- 접점 9 추가: `hbs_agent::launch_line::{Agent, Inputs, CodexPaths, Line, Evidence, LaunchDetails, LoginContext, Unavailable}`.
- 접점 2 추가: `conversation::launch::{LaunchService, AgentStatus, Availability, PathProblem, InputProblem, PreparedLaunch}`, `OpenFailure::login_requirement`.
- 소비자용 컴파일 예와 가짜 파일 구성: `crates/hbs_project/tests/agent_launch.rs`, `crates/hbs_project/examples/agent_launch_peer.rs`. 기존 T093 `fixtures/conversation.rs`와 감독을 재사용했다.
- 기존 ACP·Conversation·LaunchRequest 필드 계약과 프로세스 확인 정책은 그대로다.

## 지시서와 다른 점, 남은 것

- 전체 gate PASS를 달성하지 못했다. 범위 밖 `hbs_view_settings` 시험은 `.cmd` 확정 거절·기존 파일 유지·Escape 복구를 기대하므로 새 저장 계약에 맞게 바뀌어야 한다. 제품 모델을 옛 거절 동작으로 되돌리는 호환 분기는 넣지 않았다.
- 최종 검토에서 신규 reparse 시험이 재사용한 기존 `filesystem/attack_tests.rs::Tree::new`가 PID/카운터 이름과 create_dir_all을 사용해 이전 실행의 충돌을 독점 예약으로 처리하지 않는 점을 발견했다. TS-12 보완을 예고했으나 범위 밖 gate 실패를 확인하고 중단했으므로 이 보완은 아직 미완료다. 다음 회차에서 새 시험의 예약을 안전하게 바꾸고 다시 검증해야 한다.
- 설정 접점의 기존 하단에는 여전히 "전달은 후속 A4", "Claude/Copilot M1 미정"이라는 과거 서술이 있다. 지시서는 이 문서의 9번 확장자 문장만 허용하므로 손대지 않았다. 새 사실은 허용된 접점 9/접점 2 추가 절에 적었다.
- 실제 에이전트·로그인·UI 확인 동선·실제 화면/키 입력·knowledge_executable 위치·제품 조립은 범위 밖이다. 수행하지 않았다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

새 의존성과 manifest/lock 변경이 없다. ContractId 의존을 추가하지 않고 Evidence의 문자열 ID를 썼다. 외부 코드를 가져오거나 다운로드하지 않았다. 기존 저장소의 DirectoryGuard·reparse 시험 도구·T093 fixture·T040/T056 감독을 재사용했다. 벤더 고정 값의 근거는 지시서와 HC-241~244가 제공한 판 고정 자료이며, 이번 작업에서 벤더 소스를 실행 검증하지 않았다.

## "연동 미검증"으로 둔 가정

- HC-241: claude-agent-acp 0.107.2 실행 줄과 어댑터의 CLI 선택 규칙. Studio는 CLI를 찾거나 변수 값을 읽지 않는다.
- HC-242: Claude strictMcpConfig 전달. 실제 MCP 상속 차단·SDK 적용 여부는 미검증이다.
- HC-243: codex-acp 2.6.0의 CODEX_PATH/HOME와 인증 오류 규칙, CLI 판 호환. 가짜 exe 시험은 Studio의 전송·오류 연결만 증명한다.
- HC-244: Copilot 실행 줄·설치 형태 미정. 요청을 만들지 않는다.
- 새 가정 행 제안은 없다. 로그인 파일 검사·로그인 경로/명령 추측·실제 어댑터/CLI 실행은 하지 않았다.

## 매니저에게 요청

1. `crates/hbs_view_settings/src/tests.rs`의 설정 9 `.cmd` 기대를 결정 4-1에 맞추는 후속 수정 전달을 요청한다. 해당 경로를 이 작업에 허용할지, UI 트랙에서 수정해 병합할지 정해 달라. 실제 실패 위치는 343줄이고 345줄의 파일 동일성 및 뒤 Escape 기대도 옛 계약이다.
2. 후속 회차에 위 TS-12 시험 예약 보완과 전체 gate 재실행이 남는다.
3. 설정 접점 하단의 과거 A4/M1 설명은 매니저 문서 작업 또는 추가 허용 범위로 정리할 필요가 있다.

## 사용자 지시

> [dev-a] T097 r1: D:\hbstudio-wt\coord\tasks\T097-agent-launch-line\brief.md를 읽고 수행
