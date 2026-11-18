# T097 r2 보고
- Instruction-Rev: 13
- task: T097-agent-launch-line | round: 2 | status: done
- branch: task/T097-agent-launch-line | commit: 90d220a579d4b60506ca20bb5fc777c00eef0781 | gate: PASS

## 변경 요약

r1 커밋 `d3b8b76419073305651687163487f0728b2387d0` 뒤에 커밋했다. rebase는 하지 않았다. 이번 회차는 시험과 문서 3개 파일만 수정했고, 작업 트리는 깨끗하다. 기준 `ec7886d5cb1c40eca90c74453dee98d40c0129f0`부터의 누적 15개 변경 경로는 brief-v2 gate에서 모두 허용 판정을 받았다.

1. 설정 UI 시험을 결정 4-1/결정 기록 48에 맞췄다. `.cmd` 절대 경로는 저장되고 항목은 Value/Saved이며, 경로와 Codex 상태에는 사용 불가 이유가 나온다. Escape는 미확정 입력만 버리고 저장된 `.cmd`로 돌아간다.
2. reparse 시험이 재사용하는 Tree의 바탕 폴더를 `create_dir` 성공으로 독점 예약한다. 기존 이름과 충돌하면 그 항목을 열거나 재사용하지 않고 다음 후보를 예약한다. 충돌한 폴더의 시험 바이트 보존과 새 폴더의 비어 있음을 검증했다. reparse 시험은 마지막 구성요소와 조상 구성요소를 각각 조회/준비 양쪽에서 확인한다.
3. 설정 접점 하단의 옛 A4·M1 설명을 현재 LaunchService, Codex 경로 전달, Claude 어댑터 의미, Copilot 실행 줄 미정에 맞게 고쳤다. 수정 근거는 fix-r2의 매니저 결정 2다.

제품의 실행 요청·설정 모델·UI 동작 코드는 이번 회차에 바꾸지 않았다. 전체 gate가 한 번에 통과하여 r1의 막힘과 남은 두 보완을 해소했다.

## 수용 기준별 근거

| 기준 | 이번 gate의 근거 | 결과 |
|---|---|---|
| 1 | 기존 T046·T062·T093·설정 시험 포함 전체 통과. 누적 15개 경로 허용. manifest/lock 변경 없음 | 충족 |
| 2 | `status_observes_settings_and_preparation_uses_current_snapshot`: Claude 단일 exe, 빈 argv/env, 정확한 meta·옵션·미검증 표시, 빈/없는/잘못된 경로 구분 | 충족 |
| 3 | 같은 시험의 Codex 세 경로·argv·환경 두 쌍·실패 칸 전체·폴더 생성 시점·내용 보존. `home_failure_is_visible_without_alternate_location_or_login_probe`와 reparse 거절 시험 | 충족 |
| 3-1 | 모델 `cli_non_exe_is_saved_and_unavailable_like_other_executable_paths`와 UI `cli_row_saves_non_exe_and_exposes_model_unavailability_help_and_reset` | 충족 |
| 4 | 설정 5가 있어도 Copilot은 HC-244 Undetermined이며 요청 없음 | 충족 |
| 5 | 설정 변경 후 현재 snapshot/revision 사용, 네이티브 가짜 프로세스의 session/new 인증 오류에서 로그인 표시 자료·원문·cleanup 보존 | 충족 |
| 6 | `native_argv_environment_meta_and_session_auth_errors_reach_conversation`: Claude/Codex 각각 성공·인증 실패, 실제 자식의 argv/env/meta 기록 및 일반 턴 오류 보존 | 충족 |
| 7 | 이름별 실행 규칙과 Evidence는 `hbs_agent::launch_line`에 유지. 판·출처·HC ID 있음 | 충족 |
| 8 | r1의 접점 9/접점 2 추가 절과 이번 설정 접점 하단 교정 | 충족 |
| 9 | 전체 gate PASS. 시험 수·시간과 원문 요약은 아래에 기록 | 충족 |

fix-r2의 추가 요구는 `exclusive_test_directory_reservation_preserves_colliding_occupants` 및 `persistent_home_rejects_reparse_leaf_and_ancestor_without_following`, 설정 접점 문서 diff로 확인했다.

## 설계 결정과 이유

- **기대를 바꾼 UI 시험:** 기존 `cli_row_uses_model_verdict_and_exposes_help_rejection_and_reset`를 `cli_row_saves_non_exe_and_exposes_model_unavailability_help_and_reset`로 바꿨다. 옛 기대는 `.cmd` 제출 거절, 이전 exe 파일 유지, Escape로 이전 exe 복귀였다. 결정 4-1은 값을 저장한 뒤 경로 상태에서 사용 불가로 보이게 하므로, 모델의 Value/Saved와 디스크 변경, 해당 경로·Codex의 이유 표시, 미확정 입력을 버린 뒤 저장된 `.cmd` 복귀를 검증한다. 개행 입력 거절·초기화·다른 경로 인덱스·재읽기 기대는 유지했다. 실제 UI 구현은 이 계약을 이미 지원해서 고칠 필요가 없었다.
- **폴더 예약:** PID와 카운터는 후보 이름을 만드는 데만 쓴다. 소유권은 배타적 `create_dir` 성공에서 얻는다. AlreadyExists만 다음 후보로 넘기고 다른 IO 오류는 즉시 시험 실패다. `create_dir_all`은 예약한 바탕 폴더 안에서만 자식 구조를 만드는 데 쓴다. 충돌 시험은 내용이 있는 기존 후보를 의도적으로 만들고, 새 예약 뒤에도 그 바이트가 그대로 남는지 확인한다. 공통 Tree를 쓰는 기존 시험의 검증 의미는 바꾸지 않았다.
- **reparse 시험:** 기존 조상 링크 사례에 최종 홈 자체가 링크인 경우를 더했다. 조회와 생성 모두 Link를 반환하고 링크 대상에 하위 폴더를 만들지 않아야 한다. 링크를 명시적으로 해제한 뒤 소유한 target 하위 폴더만 정리한다.
- **문서 범위:** brief-v2의 보호 경로 설명은 기존 9번 문장 제한을 유지하지만, 이번 직접 지시인 fix-r2의 매니저 결정 2가 하단 A4·M1 교정을 명시하므로 그 부분만 추가 교정했다.

## gate 출력

실행 명령:

```powershell
. .\ops\env.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T097-agent-launch-line\brief-v2.md
```

- gate 1회, PASS, 경과 266.702초.
- 출력된 시험 요약 합계: **1174 passed / 0 failed / 0 ignored**(doctest 포함). 시험 묶음 경과 시간 합계 219.65초이며 빌드·시작·gate 나머지 시간과 구분한다.
- 관련 묶음: hbs_agent 단위 65개/1.07초, hbs_project 단위 223개/8.44초, agent_launch 계약 3개/3.41초, hbs_view_settings 단위 6개/1.92초.
- 이번 회차 신규 시험은 폴더 충돌 보존 1개다. 기존 UI 시험 1개의 기대를 결정 기록 48에 맞췄고, 기존 reparse 시험의 경우를 늘렸다.
- Rust 1.98.1 MSVC, gate의 `-j 2`, 자기 worktree target을 사용했다. cargo를 동시에 실행하지 않았고 gate 밖의 별도 시험 실행은 없었다.
- 이번 회차 실패 부분은 없다. 아래는 gate 마지막 요약부 원문이다.

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 19 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-a\Cargo.toml --metadata-path D:\hbstudio-wt\dev-a\target\gate-dependencies-fe05699d0c674a9ab5b175169a1a6ed2.json --workspace --all-features --locked --target x86_64-pc-windows-msvc --config D:\hbstudio-wt\dev-a\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 15 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

## 접점

r1에서 제안한 공개 타입·함수는 그대로다. 설정 접점 문서 하단만 실제 연결 상태에 맞췄다. 소비자용 실행 요청·네이티브 가짜 자식 예는 `crates/hbs_project/tests/agent_launch.rs`와 `crates/hbs_project/examples/agent_launch_peer.rs`다. 기존 T093 fixture와 T040/T056 감독을 계속 쓴다.

## 지시서와 다른 점, 남은 것

없음. fix-r2의 세 보완과 brief-v2의 수용 기준을 마쳤다. 범위 밖인 실제 에이전트/로그인 실행, Copilot 실행 줄 확정, 새 화면 및 제품 조립은 수행하지 않았다. 창 조작·화면 읽기 없이 창 없는 시험으로 검증했다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

새 의존성·manifest·lock 변경이 없다. 외부 코드를 가져오거나 다운로드하지 않았다. 기존 저장소의 시험 도구를 재사용하고 폴더 예약 처리를 작성했다. gate의 아키텍처·의존성 방향·라이선스·출처 검사가 모두 통과했다.

## "연동 미검증"으로 둔 가정

HC-241~244는 r1과 동일하다. Claude 0.107.2의 CLI 선택과 strictMcpConfig, Codex 어댑터 2.6.0의 CODEX_PATH/HOME·인증 오류·CLI 판 호환은 이번 가짜 프로세스 시험으로 실제 연동이나 격리를 확인한 것이 아니다. Copilot은 설치 형태와 실행 줄 미정이다. 새 가정 제안은 없다.

## 매니저에게 요청

없음. reviewer-hbstudio-2의 전체 리뷰 대상이다.

## 사용자 지시

> [dev-a] T097 r2: D:\hbstudio-wt\coord\tasks\T097-agent-launch-line\fix-r2.md를 읽고 수행
