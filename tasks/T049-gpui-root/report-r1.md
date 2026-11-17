# T049 r1 보고
- Instruction-Rev: 10
- task: T049-gpui-root | round: 1 | status: blocked
- branch: task/T049-gpui-root | commit: fedb10e1068ba560d396c5b0b33730826d8c4d33 | gate: PASS

## 변경 요약

구현·커밋·gate와 회귀 26개는 완료됐다. 다만 도구의 자동 승인 검토가 임시 검증 폴더 삭제를 두 방식 모두 `blocked by policy`로 거절하여, 지시서의 마지막 폴더 정리만 미완료다. 삭제가 더 넓은 명령이나 다른 수단으로 차단을 우회하지 않았다. 작업 트리는 깨끗하며 코드 검증의 gate 결과는 PASS다.

- 지정된 기준 `e6740dbcaa268163bc212c33c13d779c269cefe7`에서 작업했다. gpui·gpui_platform을 승인된 Zed 커밋 `e8bc16acee5ae1937600d571d441c4b5d7b0d288`으로 고정하고 `hbstudio`를 루트 워크스페이스에 넣었다.
- 실행 파일은 `gpui::Empty` 창 하나를 열고 제목을 `hbstudio`로 정한다. 마지막 창 닫힘은 `App::quit`에 연결한다. 창 생성 실패는 원인을 stderr에 쓰고 실패 코드로 끝난다. 플랫폼 생성 실패는 고정 GPUI의 panic 경로가 원인과 비정상 종료를 제공한다.
- gate에 UI 분류와 의존 방향, 모델/UI의 gpui 허용, UI만의 gpui_platform 허용, Zed 직접 의존 제한과 단일 커밋 검사를 넣었다. bin-only 패키지의 간선 생략도 선언 대조로 처리한다.
- 라이선스·출처 검사는 Windows 대상의 일반·build·dev 의존을 본다. 기존 허용 라이선스·출처와 외부 private 패키지 검사 정책은 유지했다. 출력은 검사 대상과 필터 전 metadata 패키지 수를 구분한다.
- 기존 futures 선언 6줄의 판과 serde_json 선언 5줄의 기능만 승인대로 바꿨다. 기존 Rust 소스·시험은 바꾸지 않았다. clippy와 시험의 병렬 수는 상수 `-j 4`다.

## 수용 기준별 근거

| 기준 | 결과와 근거 |
|---|---|
| 1 | 두 workspace 의존이 같은 전체 rev로 고정됐다. 새 실행 파일의 직접 외부 의존은 gpui·gpui_platform, dev 의존은 gpui/test-support뿐이다. patch·rustflags·`.cargo` 설정을 추가하지 않았다. |
| 2 | Windows normal/build 외부 272개. S5와 이름·판 차이 0개. git 출처는 Zed 하나, windows 판은 0.62.2 하나다. 아래에 명령·목록·lock에만 있는 다른 판의 유래를 붙였다. |
| 3 | 기존 매니페스트의 변경 11줄과 두 빌드 선택의 feature 발췌를 아래에 붙였다. serde_json 기능은 같고 serde의 추가 구현 feature는 다르다. |
| 4 | 기준 lock 59개에서 646개로 바뀌었다. 추가 588·제거 1이며 기존 판 교체는 futures 0.3.31→0.3.34뿐이다. GPUI 그래프와 test-support 추가를 아래에서 분리했다. |
| 5 | 전체 gate에서 기존 시험이 수정 없이 통과했다. serde_json 기능 때문에 실패한 기존 시험은 없다. |
| 6 | `opens_one_named_empty_window_and_requests_quit_after_close`, `closing_a_window_keeps_the_app_running_while_another_is_open` 통과. 실제 TestAppContext에서 창 수·제목·닫힘과 종료 콜백을 확인한다. OS 종료는 아래 사용자 확인 항목이다. |
| 7 | release 파일의 DOS/PE 헤더 바이트에서 Windows GUI 서브시스템 2를 확인했다. 읽은 위치는 아래 측정 절에 있다. dev는 오류 진단을 위한 콘솔 기본값을 유지한다. |
| 8 | 아래 사용자 확인 필요에 release 단독 실행, 콘솔 유무, 제목 표시줄 닫기·Alt+F4 후 프로세스 종료를 적었다. 앱을 실제로 띄우거나 화면을 읽지 않았다. |
| 9 | 실제 임시 매니페스트와 Cargo metadata로 구조 사례 43개가 모두 기대대로 동작했다. 일반·dev·build 대역 gpui, bin-only 역방향까지 확인했다. |
| 10 | 실제 Zed sum_tree·gpui_windows 직접 의존을 각각 거절했다. lock의 다중 Zed 커밋은 검사 코드를 확인했고, 다른 커밋은 캐시에 없어 실행 사례를 만들지 않았다. |
| 11 | `test-gate`의 Windows 일반/build/dev 라이선스 6개 거절, 다른 OS 전용 3개 통과, 캐시된 wasm_thread를 Windows로 끌어온 허용 밖 git 출처 거절을 확인했다. |
| 12 | 아래에 기존 main 사본의 dependencies FAIL과 후보 사본의 PASS를 원문으로 붙였다. |
| 13 | 실제 gate 출력의 clippy와 test 명령에 `-j 4`가 있다. |
| 14 | `test-gate` 26개 결과와 시간을 아래에 붙였다. 완료 뒤 원래 바이트 복원과 깨끗한 작업 트리를 확인했다. |
| 15 | 첫 gate·두 번째 gate·release 시간, target 증가와 exe 크기를 아래에 붙였다. 기존 T002 등 빌드 캐시가 있는 worktree라는 조건을 명시했다. |
| 16 | 구조·라이선스·출처 탐침의 변경과 명령 및 실제 출력이 아래에 있다. 임시 변경은 모두 복원했다. |
| 17 | 커밋 파일은 승인된 경로뿐이며 기존 패키지는 futures·serde_json의 승인된 11줄만 바꿨다. |
| 18 | 계층 방향과 Windows 라이선스·출처 범위는 문서와 같다. gpui 미도입 및 futures/serde_json의 낡은 현황 문장은 아래 매니저 요청에 적었다. docs는 바꾸지 않았다. |

### 구조 탐침의 방법과 임시 변경

PowerShell에서 `target/T049/architecture.ps1`을 직접 실행했다. 이 스크립트는 실제 gate 파일을 AST로 읽어 `Check-Architecture` 함수 정의 전체를 그대로 실행한다. gate를 재구현하거나 metadata의 간선을 조작하지 않았다. 아래 PASS는 구조 검사 결과이며, 전체 gate PASS와 구분한다.

공통 임시 트리는 루트 members에 `target/T049/arch-fixtures/` 아래 `hbs_ui`, `hbs_shell`, `hbs_view_probe`, `hbs_view_other`, `hbs_knowledge_mcp`를 넣는다. 각 패키지는 workspace package 속성과 빈 `src/lib.rs`를 사용한다. 허용 사례는 필요한 path 의존과 workspace gpui·gpui_platform을 넣는다. 거절 사례는 아래 출력에 명시한 방향을 하나씩 넣는다. 역방향 시험의 상대 패키지는 빈 의존으로 시작하므로 순환이 없다. 잘못된 view 이름은 해당 이름의 임시 member를 별도로 추가했다. Zed 직접 의존 사례는 루트 gpui와 같은 git/rev를 sum_tree·gpui_windows에 지정했다.

각 사례는 `cargo metadata --offline --format-version 1 --all-features`로 lock을 준비하고 실제 `dep_kinds`를 기록했다. 기존 루트·패키지 매니페스트와 lock은 바이트로 보관한 뒤 매 사례의 `finally`에서 복원했다. 임시 source/manifest는 제거했다. 모든 원본의 바이트 동일성을 검사했다. 외부 다운로드와 빌드는 하지 않았다.

```powershell
. .\ops\env.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File target\T049\architecture.ps1
# 내부: cargo metadata --offline --format-version 1 --all-features
# 내부: 실제 gate의 Check-Architecture $metadata
```

```text
[architecture] PASS ui-gpui (expected=allow)
[architecture] PASS shell-ui (expected=allow)
[architecture] PASS view-model-ui-pure (expected=allow)
[architecture] PASS assembly-view-model-ui-pure (expected=allow)
[architecture] PASS project-gpui (expected=allow)
[architecture] PASS ui-hbs_doc (expected=reject): Dependency direction: hbs_ui -> hbs_doc is not allowed (overview section 5).
[architecture] PASS ui-hbs_project (expected=reject): Dependency direction: hbs_ui -> hbs_project is not allowed (overview section 5).
[architecture] PASS ui-hbs_shell (expected=reject): Dependency direction: hbs_ui -> hbs_shell is not allowed (overview section 5).
[architecture] PASS ui-hbs_view_probe (expected=reject): Dependency direction: hbs_ui -> hbs_view_probe is not allowed (overview section 5).
[architecture] PASS shell-hbs_project (expected=reject): Dependency direction: hbs_shell -> hbs_project is not allowed (overview section 5).
[architecture] PASS shell-hbs_doc (expected=reject): Dependency direction: hbs_shell -> hbs_doc is not allowed (overview section 5).
[architecture] PASS view-hbs_rpc (expected=reject): Dependency direction: hbs_view_probe -> hbs_rpc is not allowed (overview section 5).
[architecture] PASS view-hbs_hilbench (expected=reject): Dependency direction: hbs_view_probe -> hbs_hilbench is not allowed (overview section 5).
[architecture] PASS view-hbs_agent (expected=reject): Dependency direction: hbs_view_probe -> hbs_agent is not allowed (overview section 5).
[architecture] PASS view-hbs_knowledge_mcp (expected=reject): Dependency direction: hbs_view_probe -> hbs_knowledge_mcp is not allowed (overview section 5).
[architecture] PASS view-hbs_view_other (expected=reject): Dependency direction: hbs_view_probe -> hbs_view_other is not allowed (overview section 5).
[architecture] PASS project-hbs_ui (expected=reject): Dependency direction: hbs_project -> hbs_ui is not allowed (overview section 5).
[architecture] PASS project-hbs_shell (expected=reject): Dependency direction: hbs_project -> hbs_shell is not allowed (overview section 5).
[architecture] PASS project-hbs_view_probe (expected=reject): Dependency direction: hbs_project -> hbs_view_probe is not allowed (overview section 5).
[architecture] PASS project-bin-only-assembly (expected=reject): Dependency direction: hbs_project -> hbstudio is not allowed (overview section 5).
[architecture] PASS ui-bin-only-assembly (expected=reject): Dependency direction: hbs_ui -> hbstudio is not allowed (overview section 5).
[architecture] PASS hbs_doc-gpui (expected=reject): R2: hbs_doc cannot depend on gpui; GPUI belongs to model/UI.
[architecture] PASS hbs_catalog-gpui (expected=reject): R2: hbs_catalog cannot depend on gpui; GPUI belongs to model/UI.
[architecture] PASS hbs_plan-gpui (expected=reject): R2: hbs_plan cannot depend on gpui; GPUI belongs to model/UI.
[architecture] PASS hbs_debug-gpui (expected=reject): R2: hbs_debug cannot depend on gpui; GPUI belongs to model/UI.
[architecture] PASS hbs_rpc-gpui (expected=reject): R2: hbs_rpc cannot depend on gpui; GPUI belongs to model/UI.
[architecture] PASS hbs_hilbench-gpui (expected=reject): R2: hbs_hilbench cannot depend on gpui; GPUI belongs to model/UI.
[architecture] PASS hbs_agent-gpui (expected=reject): R2: hbs_agent cannot depend on gpui; GPUI belongs to model/UI.
[architecture] PASS hbs_knowledge_mcp-gpui (expected=reject): R2: hbs_knowledge_mcp cannot depend on gpui; GPUI belongs to model/UI.
[architecture] PASS double-gpui-normal (expected=reject): Dev-only rule 4: hbs_hilbench_double -> gpui is forbidden for every dependency kind (normal, dev, build); GPUI belongs to model/UI.
[architecture] PASS double-gpui-dev (expected=reject): Dev-only rule 4: hbs_hilbench_double -> gpui is forbidden for every dependency kind (normal, dev, build); GPUI belongs to model/UI.
[architecture] PASS double-gpui-build (expected=reject): Dev-only rule 4: hbs_hilbench_double -> gpui is forbidden for every dependency kind (normal, dev, build); GPUI belongs to model/UI.
[architecture] PASS project-platform (expected=reject): Zed source: hbs_project cannot depend on gpui_platform; the platform dependency belongs to UI only (dependencies section 1).
[architecture] PASS unclassified-hbs_view (expected=reject): Unclassified workspace module 'hbs_view'; approve its layer in the gate policy.
[architecture] PASS unclassified-hbs_views (expected=reject): Unclassified workspace module 'hbs_views'; approve its layer in the gate policy.
[architecture] PASS unclassified-hbs_view_ (expected=reject): Unclassified workspace module 'hbs_view_'; approve its layer in the gate policy.
[architecture] PASS zed-direct-sum_tree (expected=reject): Zed source: hbs_ui -> sum_tree is not an approved direct dependency; only gpui and gpui_platform are allowed.
[architecture] PASS zed-direct-gpui_windows (expected=reject): Zed source: hbs_ui -> gpui_windows is not an approved direct dependency; only gpui and gpui_platform are allowed.
[architecture] PASS assembly-hbs_rpc (expected=reject): Dependency direction: hbstudio -> hbs_rpc is not allowed (overview section 5).
[architecture] PASS assembly-hbs_hilbench (expected=reject): Dependency direction: hbstudio -> hbs_hilbench is not allowed (overview section 5).
[architecture] PASS assembly-hbs_agent (expected=reject): Dependency direction: hbstudio -> hbs_agent is not allowed (overview section 5).
[architecture] PASS assembly-hbs_knowledge_mcp (expected=reject): Dependency direction: hbstudio -> hbs_knowledge_mcp is not allowed (overview section 5).
[architecture] PASS assembly-double (expected=reject): Dev-only rule 3: hbstudio -> hbs_hilbench_double is forbidden for every dependency kind (normal, dev, build).
[architecture] PASS all 43 cases; actual metadata, actual gate function
[architecture] Original manifest and lock bytes restored.
```

```text
[ui-gpui]
hbs_ui -> gpui: {"kind":null,"target":null}
hbs_ui -> gpui_platform: {"kind":null,"target":null}
[view-model-ui-pure]
hbs_view_probe -> hbs_catalog: {"kind":null,"target":null}
hbs_view_probe -> hbs_debug: {"kind":null,"target":null}
hbs_view_probe -> hbs_doc: {"kind":null,"target":null}
hbs_view_probe -> hbs_plan: {"kind":null,"target":null}
hbs_view_probe -> hbs_project: {"kind":null,"target":null}
hbs_view_probe -> hbs_shell: {"kind":null,"target":null}
hbs_view_probe -> hbs_ui: {"kind":null,"target":null}
[project-gpui]
hbs_project -> gpui: {"kind":null,"target":null}
[double-gpui-normal]
hbs_hilbench_double -> gpui: {"kind":null,"target":null}
[double-gpui-dev]
hbs_hilbench_double -> gpui: {"kind":"dev","target":null}
[double-gpui-build]
hbs_hilbench_double -> gpui: {"kind":"build","target":null}
[project-bin-only-assembly: declaration fields, resolve omits this bin-only edge]
{"name":"hbstudio","kind":null,"rename":null}
```

한 커밋 검사는 `tools/gate.ps1:152–165`의 `$zedCommits` 생성·개수 검사에서 **전체 lock**의 Zed source 끝에 있는 40자리 resolved commit을 읽는다. 해시는 하드코딩하지 않는다. 캐시에 있는 Zed checkout은 승인된 e8bc16a 하나이고 다른 커밋을 내려받는 것은 지시서 범위 밖이므로 다중 커밋의 실제 Cargo fixture는 만들지 않았다. 가짜 metadata나 손으로 망가뜨린 lock을 통과 근거로 삼지 않았다.

### gate 회귀 시험의 임시 변경

기존 16개 사례의 이름·상대 순서·기대는 유지했다. 새 9개는 기존 `probe_ext`(빈 Rust 라이브러리, `publish = false`, `license = "GPL-3.0-only"`)를 RPC의 일반/build/dev 표에 각각 넣는다. 대상 없음과 `cfg(windows)`는 거절, `cfg(target_os = "macos")`만 있는 경우는 통과를 기대한다. 조건부 일반 의존뿐 아니라 build/dev를 Windows 필터가 누락하는 회귀도 잡는다.

추가 출처 사례는 이미 lock과 캐시에 있는 `wasm_thread 0.3.3`의 URL·전체 rev를 lock에서 읽고 RPC 일반 의존에 넣는다. Windows에서 std::thread를 재노출하는 패키지이며 라이선스는 허용된 Apache-2.0 OR MIT지만 git 출처가 허용 목록 밖이라 거절되어야 한다. git 원격에서 새 커밋을 내려받지 않았다.

fixture 준비만 `cargo generate-lockfile --offline`을 쓰며 각 gate는 `--locked`다. 성공 사례의 임시 brief는 원본 brief에 해당 fixture 경로만 더한다. 실패 사례와 마지막 baseline은 원본 brief를 사용한다. 원본 매니페스트·lock·소스는 매 사례 finally에서 복원한다.

```powershell
. .\ops\env.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File tools\test-gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T049-gpui-root\brief.md
git status --porcelain
```

```text
[test-gate] PASS missing-brief (exit=1)
[test-gate] PASS invalid-tree (exit=1)
[test-gate] PASS empty-protected-section (exit=1)
[test-gate] PASS gnu-host (exit=1)
[test-gate] PASS outside-path (exit=1)
[test-gate] PASS protected-path (exit=1)
[test-gate] PASS pure-external (exit=1)
[test-gate] PASS forbidden-license (exit=1)
[test-gate] PASS private-forbidden-license (exit=1)
[test-gate] PASS private-unlicensed (exit=1)
[test-gate] PASS private-allowed-license (exit=0)
[test-gate] PASS private-transitive-license (exit=1)
[test-gate] PASS production-unwrap (exit=1)
[test-gate] PASS crlf-source (exit=1)
[test-gate] PASS test-unwrap (exit=0)
[test-gate] PASS target-license-normal-unconditional (exit=1)
[test-gate] PASS target-license-normal-windows (exit=1)
[test-gate] PASS target-license-normal-macos (exit=0)
[test-gate] PASS target-license-build-unconditional (exit=1)
[test-gate] PASS target-license-build-windows (exit=1)
[test-gate] PASS target-license-build-macos (exit=0)
[test-gate] PASS target-license-dev-unconditional (exit=1)
[test-gate] PASS target-license-dev-windows (exit=1)
[test-gate] PASS target-license-dev-macos (exit=0)
[test-gate] PASS windows-forbidden-git-source (exit=1)
[test-gate] PASS baseline (exit=0)
[test-gate] PASS all 26 cases; original source and lock bytes restored
```

```text
[target-license-normal-unconditional]
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
error[rejected]: failed to satisfy license requirements
5 │ license = "GPL-3.0-only"
  ├ GPL-3.0-only - GNU General Public License v3.0 only:
licenses FAILED, sources ok
[gate] FAIL [dependencies]: cargo failed (exit 4)
[target-license-normal-windows]
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
error[rejected]: failed to satisfy license requirements
5 │ license = "GPL-3.0-only"
  ├ GPL-3.0-only - GNU General Public License v3.0 only:
licenses FAILED, sources ok
[gate] FAIL [dependencies]: cargo failed (exit 4)
[target-license-normal-macos]
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
licenses ok, sources ok
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
[target-license-build-unconditional]
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
error[rejected]: failed to satisfy license requirements
5 │ license = "GPL-3.0-only"
  ├ GPL-3.0-only - GNU General Public License v3.0 only:
licenses FAILED, sources ok
[gate] FAIL [dependencies]: cargo failed (exit 4)
[target-license-build-windows]
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
error[rejected]: failed to satisfy license requirements
5 │ license = "GPL-3.0-only"
  ├ GPL-3.0-only - GNU General Public License v3.0 only:
licenses FAILED, sources ok
[gate] FAIL [dependencies]: cargo failed (exit 4)
[target-license-build-macos]
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
licenses ok, sources ok
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
[target-license-dev-unconditional]
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
error[rejected]: failed to satisfy license requirements
5 │ license = "GPL-3.0-only"
  ├ GPL-3.0-only - GNU General Public License v3.0 only:
licenses FAILED, sources ok
[gate] FAIL [dependencies]: cargo failed (exit 4)
[target-license-dev-windows]
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
error[rejected]: failed to satisfy license requirements
5 │ license = "GPL-3.0-only"
  ├ GPL-3.0-only - GNU General Public License v3.0 only:
licenses FAILED, sources ok
[gate] FAIL [dependencies]: cargo failed (exit 4)
[target-license-dev-macos]
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
licenses ok, sources ok
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
[windows-forbidden-git-source]
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
error[source-not-allowed]: detected 'git' source not explicitly allowed
275 │ wasm_thread 0.3.3 git+https://github.com/zed-industries/wasm_thread?rev=0cf96c7708dfb97ccf3da50347e25edcf75d6937
licenses ok, sources FAILED
[gate] FAIL [dependencies]: cargo failed (exit 8)
```

회귀의 필요한 출력은 보고서와 `target/T049/`에 보존했다. `target/review-probe`, `target/gate-tests` 삭제는 미완료다. 먼저 삭제 대상이 자기 worktree의 target 바로 아래이고 링크가 아님을 검사하는 재귀 삭제 명령을 준비했으나 자동 승인 검토가 실행 전 `blocked by policy`로 거절했다. 폴더 내용을 읽어 이 작업의 로그·임시 brief와 빈 fixture 폴더뿐임을 확인한 후, 개별 파일을 비재귀적으로 삭제하고 빈 폴더만 지우는 명령도 실행 전에 같은 이유로 거절됐다. 도구는 그 이상의 이유를 제시하지 않았다. 더 시도하지 않았고 두 폴더는 그대로 남아 있다. 다른 시험이 남긴 실패 폴더와 빌드 캐시도 지우지 않았다. 이 파일들은 target 아래의 미추적 생성물이므로 `git status --porcelain`은 빈 출력이다.

첫 회귀 실행은 43.345초에 `outside-path` 사례에서 중단됐다. 의도한 paths 단계 전에 기존 `job_tests::saved_ids_reconnect_to_same_workspace_without_restart`의 작업자가 아래 코드로 종료했다. T042 리뷰에 기록된 기존 비정상 종료 코드와 같지만 원인을 같다고 확정하지 않는다. 키 순서 assertion 실패가 아니며, 이번에 수행한 세 전체 gate에서는 이 시험이 통과했다. 기존 소스는 고치지 않고 실패 기록을 남긴 뒤 회귀 전체를 다시 실행했다.

```text
thread 'job_tests::saved_ids_reconnect_to_same_workspace_without_restart' (62300) panicked at crates\hbs_hilbench\src\..\..\hbs_rpc\tests\support\bounded.rs:203:5:
waiting for test job_tests::saved_ids_reconnect_to_same_workspace_without_restart (all peer replies/events and cleanup), limit=30s, elapsed=4.9093553s: Ok(Ok(Exit { code: Some(3221226505) }))
test result: FAILED. 21 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.65s
[gate] FAIL [tests]: cargo failed (exit 101)
```

### 시간·파일 측정

| Measurement | Result |
|---|---|
| First gate | seconds=258.9490352; exit=0 |
| Second gate | seconds=106.2912955; exit=0 |
| Main gate (expected failure) | seconds=94.9155848; exit=1 |
| Release build | seconds=10.8123367; exit=0 |
| Regression attempt 1 | seconds=43.3453278; exit=1 |
| Regression completed run | seconds=2146.7473927; exit=0 |
| Target bytes before work | 18054495052 |
| Target bytes after validation, before probe cleanup | 27605849581 |
| Target byte increase | 9551354529 |
| Release exe bytes | 9998848 |

This worktree already contained earlier GPUI spike build artifacts. These are not cold-cache measurements.
Only one Cargo command ran at a time; no CARGO_TARGET_DIR or RUSTUP_TOOLCHAIN override was set.

release PE 확인은 실행 없이 `[IO.File]::ReadAllBytes`와 little-endian `BitConverter`로 했다. DOS 헤더 0x3c의 `e_lfanew`는 240(0xf0), 그 자리의 시그니처는 `50-45-00-00`, OptionalHeader magic은 523(0x20b, PE32+)이다. 서브시스템 위치는 `240 + 4 + 20 + 68 = 332`(0x14c), 읽은 UInt16은 **2**다. release 조건에만 `windows_subsystem = "windows"`를 적용했고 dev는 기본 콘솔을 유지한다.

## 설계 결정과 이유

- 앱은 테마·글꼴·UI 상태·설정·파일 IO 없이 GPUI의 빈 요소를 조립한다. 마지막 창 닫힘 정책은 같은 initialize 함수에 있고, 시험에서는 종료 요청을 관측하는 콜백을 주입한다. 제품에서는 그 콜백이 `App::quit`을 부른다.
- 고정 GPUI의 `TestPlatform::quit`는 no-op이며 OS 메시지 루프 종료를 재현하지 않는다. 따라서 시험 결과는 창 수·제목·제거 및 종료 요청 연결까지만 뜻한다. Windows 실물 종료를 확인됐다고 쓰지 않는다.
- 플랫폼 생성은 GPUI가 Result를 노출하지 않고 내부 expect/panic으로 오류를 처리한다. 이를 성공 값으로 바꾸지 않았다. 창 생성 Result는 원인 chain을 포함한 stderr와 실패 종료 코드로 연결했다. release의 탐색기 시작 실패 표시 UI는 후속 셸 범위다.
- workspace 의존은 선언과 resolve 간선 양쪽을 검사한다. Cargo가 bin-only dependency 간선을 생략할 때도 같은 방향 정책을 적용하기 위해서다. 내부 방향 판정은 하나의 함수로 공유한다.
- 라이선스 허용 목록을 넓히지 않고 cargo-deny의 대상 필터만 Windows로 제한했다. 외부 패키지의 publish 제한 해제는 기존과 같이 정확한 Cargo ID 기준이다. 출력의 636은 필터 전 metadata의 외부 패키지 수이며 실제 검사 수라고 표시하지 않는다.
- Zed의 async-task patch와 rustflags는 복제하지 않았다. 최소 창 밖의 실행기 의미가 Zed와 같은지는 확인하지 않았다. 실행기 이상이 보이면 미복제 async-task fork 차이를 먼저 의심한다(`dependencies.md` 3장).

## gate 출력

실행 명령(모두 자기 worktree 루트의 PowerShell, cargo는 한 번에 하나):

```powershell
. .\ops\env.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T049-gpui-root\brief.md
# 첫 실행과 보완 뒤 두 번째 실행의 시간을 각각 기록했다.
# main의 gate/deny 파일을 git show로 target/T049/main-gate에 그대로 보존한 사본:
powershell -NoProfile -ExecutionPolicy Bypass -File target\T049\main-gate\tools\gate.ps1 -Tree D:\hbstudio-wt\dev-b -Brief D:\hbstudio-wt\coord\tasks\T049-gpui-root\brief.md
# 같은 실제 metadata로 기존 main 라이선스 단계만 별도 확인:
powershell -NoProfile -ExecutionPolicy Bypass -File target\T049\main-policy.ps1
```

Candidate command lines:

```text
> cargo clippy --workspace --all-targets --all-features --locked -j 4 --target-dir D:\hbstudio-wt\dev-b\target -- -D warnings -D clippy::unwrap_used -D clippy::expect_used -D clippy::dbg_macro -D clippy::todo
> cargo test --workspace --all-features --locked -j 4 --target-dir D:\hbstudio-wt\dev-b\target
```

First candidate gate:

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 10 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-b\Cargo.toml --metadata-path D:\hbstudio-wt\dev-b\target\gate-dependencies-95a4e39c401744e79b9b1dc05cc46407.json --workspace --all-features --locked --target x86_64-pc-windows-msvc --config D:\hbstudio-wt\dev-b\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 13 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

Final candidate gate:

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 10 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-b\Cargo.toml --metadata-path D:\hbstudio-wt\dev-b\target\gate-dependencies-9cc99673d3854c2aa24b6653568976aa.json --workspace --all-features --locked --target x86_64-pc-windows-msvc --config D:\hbstudio-wt\dev-b\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 13 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

Original main gate (24a91c933a45c0d0bda9f70a9f7bd192c13d132e):

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] FAIL [dependencies]: Unclassified workspace module 'hbstudio'; approve its layer in the gate policy.
```

Original main license/source function, unchanged task metadata:

```text
powershell : error[source-not-allowed]: detected 'git' source not explicitly allowed
error[source-not-allowed]: detected 'git' source not explicitly allowed
error[source-not-allowed]: detected 'git' source not explicitly allowed
error[rejected]: failed to satisfy license requirements
error[source-not-allowed]: detected 'git' source not explicitly allowed
error[source-not-allowed]: detected 'git' source not explicitly allowed
error[source-not-allowed]: detected 'git' source not explicitly allowed
error[source-not-allowed]: detected 'git' source not explicitly allowed
error[source-not-allowed]: detected 'git' source not explicitly allowed
error[source-not-allowed]: detected 'git' source not explicitly allowed
error[source-not-allowed]: detected 'git' source not explicitly allowed
error[source-not-allowed]: detected 'git' source not explicitly allowed
error[rejected]: failed to satisfy license requirements
error[source-not-allowed]: detected 'git' source not explicitly allowed
error[source-not-allowed]: detected 'git' source not explicitly allowed
error[source-not-allowed]: detected 'git' source not explicitly allowed
error[source-not-allowed]: detected 'git' source not explicitly allowed
licenses FAILED, sources FAILED
error[source-not-allowed]: detected 'git' source not explicitly allowed
error[rejected]: failed to satisfy license requirements
```

Post-regression: `git status --porcelain` produced no output (exit 0).

## 접점

없음. 다른 모듈의 공개 인터페이스를 바꾸지 않았다.

## 지시서와 다른 점, 남은 것

수용 기준 12의 괄호에는 기존 gate 실패가 “R2 또는 라이선스·출처”라고 적혀 있지만, 그대로 실행한 기존 main gate의 최초 실패는 `Unclassified workspace module 'hbstudio'`였다. 새 UI 패키지의 분류를 의존 검사보다 먼저 하기 때문이다. dependencies 단계의 실제 거절을 그대로 기록했으며 기존 사본을 바꾸지 않았다. 이후 **같은 실제 metadata**에 기존 사본의 `Check-DependencyPolicy`를 AST로 그대로 추출해 실행하자 MPL-2.0과 허용 밖 git 출처를 거절했다. 이 추가 확인은 전체 gate 실행과 구분한다.

다중 Zed 커밋은 승인된 커밋 하나만 캐시에 있어 실행 사례를 만들지 않았다(수용 기준 10에서 허용한 미실행 사유). 실제 창 표시·OS 닫기·프로세스 종료는 아래 사용자 확인 항목으로 남는다.

### 사용자 확인 필요

- `target/release/hbstudio.exe` 하나만 별도 폴더에 복사하고 탐색기로 실행한다 → 제목 `hbstudio`인 빈 창 하나가 뜨고 콘솔 창은 함께 뜨지 않아야 한다. dev는 실행 중 cargo 캐시의 셰이더 소스를 읽으므로 이 확인은 release로 한다.
- release 창의 제목 표시줄 닫기 버튼을 누른다 → 창이 닫히고 해당 앱 프로세스가 남지 않아야 한다.
- release를 다시 실행하고 Alt+F4로 닫는다 → 창이 닫히고 해당 앱 프로세스가 남지 않아야 한다.

실제 앱 실행·창 목록·스크린샷·입력 합성을 수행하지 않았다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

### Windows normal/build 그래프

```powershell
cargo tree --locked --target x86_64-pc-windows-msvc -e normal,build --prefix none
cargo tree --locked --workspace --target x86_64-pc-windows-msvc -e normal,build --prefix none --format '{p}|{l}'
```

실제 출력에서 workspace 패키지와 빈 줄을 빼고 이름·판을 중복 제거하면 외부 **272개**다. S5의 T002 `windows-packages.json`과 대조한 추가·제거는 각각 **0개**다. 아래 272개 목록은 이 normal/build 그래프이며 dev 의존까지 검사하는 gate의 패키지 수가 아니다.

git 출처는 Zed 하나다. 이 그래프의 Zed 14개는 모두 고정 커밋 e8bc16acee5ae1937600d571d441c4b5d7b0d288의 Apache-2.0 패키지다:

```text
collections 0.1.0
derive_refineable 0.1.0
gpui 0.2.2
gpui_macros 0.1.0
gpui_platform 0.1.0
gpui_shared_string 0.1.0
gpui_util 0.1.0
gpui_windows 0.1.0
http_client 0.1.0
refineable 0.1.0
scheduler 0.1.0
sum_tree 0.1.0
ztracing 0.1.0
ztracing_macro 0.1.0
```

`test-support`를 빌드하기 전에 활성화 전후 metadata를 대조해 추가 40개의 라이선스가 전부 허용 목록임을 확인했다. 캐시에 없던 c-enum 0.2.3, perf-event-data 0.1.8, perf-event-open-sys2 5.0.6, perf-event2 0.7.4만 crates.io에서 내려받았다. 임시 탐침 실행에서는 새 외부 패키지를 내려받지 않았다.

### 매니페스트의 futures·serde_json 변경

기존 패키지에서 바뀐 것은 아래 11줄뿐이다. futures 6줄은 `=0.3.31`에서 `=0.3.34`로만 바꾸고 기능은 유지했다. serde_json 5줄은 판 `=1.0.154`를 유지하고 `preserve_order`, `raw_value`를 명시했다. 기존 raw_value가 있던 선언에는 preserve_order만 추가된 것이다.

| 파일 | 줄 | 변경 후 선언 |
|---|---:|---|
| crates/hbs_agent/Cargo.toml | 11 | `serde_json = { version = "=1.0.154", features = ["preserve_order", "raw_value"] }` |
| crates/hbs_agent/Cargo.toml | 12 | `futures = { version = "=0.3.34", default-features = false, features = ["std", "async-await"] }` |
| crates/hbs_agent/Cargo.toml | 15 | `futures = { version = "=0.3.34", default-features = false, features = ["std", "async-await", "executor"] }` |
| crates/hbs_hilbench/Cargo.toml | 11 | `serde_json = { version = "=1.0.154", features = ["preserve_order", "raw_value"] }` |
| crates/hbs_hilbench/Cargo.toml | 14 | `futures = { version = "=0.3.34", default-features = false, features = ["std", "async-await", "executor"] }` |
| crates/hbs_hilbench_double/Cargo.toml | 9 | `serde_json = { version = "=1.0.154", features = ["preserve_order", "raw_value"] }` |
| crates/hbs_hilbench_double/Cargo.toml | 12 | `futures = { version = "=0.3.34", default-features = false, features = ["std", "async-await", "executor"] }` |
| crates/hbs_hilbench_double/Cargo.toml | 15 | `serde_json = { version = "=1.0.154", features = ["preserve_order", "raw_value"] }` |
| crates/hbs_rpc/Cargo.toml | 10 | `futures = { version = "=0.3.34", default-features = false, features = ["std", "async-await"] }` |
| crates/hbs_rpc/Cargo.toml | 11 | `serde_json = { version = "=1.0.154", features = ["preserve_order", "raw_value"] }` |
| crates/hbs_rpc/Cargo.toml | 20 | `futures = { version = "=0.3.34", default-features = false, features = ["std", "async-await", "executor"] }` |

### 빌드 선택별 기능 비교

저장된 `serde-json-workspace.txt`, `serde-json-rpc.txt`는 각각 workspace 전체와 `-p hbs_rpc`에서 실행한 `cargo tree -e features -i serde_json` 출력이다. 두 출력의 serde_json 기능 행은 다음과 같이 같다(상위 의존 행만 생략).

```text
workspace:
serde_json v1.0.154
├── serde_json feature "alloc"
│   └── serde_json feature "preserve_order"
├── serde_json feature "default"
├── serde_json feature "indexmap"
│   └── serde_json feature "preserve_order" (*)
├── serde_json feature "preserve_order" (*)
├── serde_json feature "raw_value"
└── serde_json feature "std"
    └── serde_json feature "default" (*)

-p hbs_rpc:
serde_json v1.0.154
├── serde_json feature "alloc"
│   └── serde_json feature "preserve_order"
├── serde_json feature "default"
├── serde_json feature "indexmap"
│   └── serde_json feature "preserve_order" (*)
├── serde_json feature "preserve_order" (*)
├── serde_json feature "raw_value"
└── serde_json feature "std"
    └── serde_json feature "default" (*)
```

따라서 양쪽 집합은 `alloc, default, indexmap, preserve_order, raw_value, std`다. `alloc`과 `indexmap`은 preserve_order에서, `std`는 default에서 온다. arbitrary_precision, float_roundtrip, unbounded_depth 같은 추가 기능은 없다.

`serde-workspace.txt`, `serde-rpc.txt`의 차이는 다음과 같다. 매니저 결정 12대로 serde 선언을 더 바꾸지는 않았다.

| 대상 | serde 1.0.229의 기능 |
|---|---|
| workspace | alloc, default, derive, rc, serde_derive, std |
| -p hbs_rpc | default, std |

### lock 변경의 범위

기준 커밋의 lock은 59개 패키지(워크스페이스 9, 외부 50), 현재 lock은 646개(워크스페이스 10, 외부 636)다. 이름·버전 기준 **추가 588, 제거 1**이다.

| 변경 묶음 | 추가 | 제거 | 이유 |
|---|---:|---:|---|
| hbstudio 0.1.0 | 1 | 0 | 새 실행 파일 |
| futures 0.3.34 / futures 0.3.31 | 1 | 1 | 매니저 결정 11 |
| GPUI 기본 그래프 및 결정 12의 기능 합침 | 546 | 0 | gpui/gpui_platform 고정 의존의 전체 lock 해결 |
| gpui test-support 활성화 차이 | 40 | 0 | 매니저 결정 10, 활성화 전후 metadata/lock 비교 |

gpui test-support를 넣기 전 metadata는 606개, 넣은 뒤는 646개다. 기존 이름의 판을 제거해 교체한 것은 futures 하나다. bitflags, getrandom, rand, windows 계열 등은 기존 판을 유지하면서 GPUI의 다른 의존 경로에 필요한 판을 병존시킨 것이므로 기존 고정판을 올린 변경이 아니다. futures의 하위 크레이트는 기준 lock에서도 이미 0.3.34였다.

전체 lock의 출처는 crates.io 598개와 git 38개다. git은 Zed 21개(모두 위 한 커밋), gfx-rs/wgpu 13개, zed-industries의 font-kit·oo7·scap·wasm_thread 각 1개다. Windows normal/build에 들어오는 것은 Zed의 앞서 적은 14개뿐이다. 다른 출처를 Windows 제품 의존으로 허용한 것이 아니다.

### test-support 활성화로 추가된 40개 패키지

아래는 `metadata-before-test.json`과 `metadata-test.json`의 차이를 `test-support-packages.json`으로 저장한 결과다. 전부 MIT 또는 Apache-2.0을 선택할 수 있어 허용 목록 안이다. 이는 전체 lock의 추가 집합이며 Windows 실행 파일에 40개가 모두 링크된다는 뜻이 아니다.

| Package | Version | License |
|---|---|---|
| alloca | 0.4.0 | MIT |
| anes | 0.1.6 | MIT OR Apache-2.0 |
| anstyle | 1.0.14 | MIT OR Apache-2.0 |
| atomic | 0.5.3 | Apache-2.0/MIT |
| bench_metrics | 0.1.0 | Apache-2.0 |
| borsh | 1.8.1 | MIT OR Apache-2.0 |
| borsh-derive | 1.8.1 | Apache-2.0 |
| c-enum | 0.2.3 | MIT OR Apache-2.0 |
| cast | 0.3.0 | MIT OR Apache-2.0 |
| ciborium | 0.2.2 | Apache-2.0 |
| ciborium-io | 0.2.2 | Apache-2.0 |
| ciborium-ll | 0.2.2 | Apache-2.0 |
| clap | 4.6.7 | MIT OR Apache-2.0 |
| clap_builder | 4.6.7 | MIT OR Apache-2.0 |
| clap_lex | 1.1.1 | MIT OR Apache-2.0 |
| convert_case | 0.11.0 | MIT |
| criterion | 0.8.2 | Apache-2.0 OR MIT |
| criterion-plot | 0.8.2 | Apache-2.0 OR MIT |
| crossbeam-queue | 0.3.14 | MIT OR Apache-2.0 |
| fixedbitset | 0.5.9 | MIT OR Apache-2.0 |
| fnv | 1.0.7 | Apache-2.0 / MIT |
| futures-concurrency | 7.7.1 | MIT OR Apache-2.0 |
| itertools | 0.13.0 | MIT OR Apache-2.0 |
| oorandom | 11.1.5 | MIT |
| page_size | 0.6.0 | MIT/Apache-2.0 |
| perf-event-data | 0.1.8 | MIT OR Apache-2.0 |
| perf-event-open-sys2 | 5.0.6 | MIT OR Apache-2.0 |
| perf-event2 | 0.7.4 | MIT OR Apache-2.0 |
| plotters | 0.3.7 | MIT |
| plotters-backend | 0.3.7 | MIT |
| plotters-svg | 0.3.7 | MIT |
| pollster | 0.2.5 | Apache-2.0/MIT |
| postage | 0.5.0 | MIT |
| proptest-macro | 0.6.0 | MIT OR Apache-2.0 |
| quick-error | 1.2.3 | MIT/Apache-2.0 |
| rusty-fork | 0.3.1 | MIT/Apache-2.0 |
| thiserror | 1.0.69 | MIT OR Apache-2.0 |
| thiserror-impl | 1.0.69 | MIT OR Apache-2.0 |
| tinytemplate | 1.2.1 | Apache-2.0 OR MIT |
| wait-timeout | 0.2.1 | MIT/Apache-2.0 |

### Windows normal/build package list (272)

```text
accesskit 0.24.1
accesskit_consumer 0.38.0
accesskit_windows 0.34.0
adler2 2.0.1
aho-corasick 1.1.5
anyhow 1.0.104
arrayref 0.3.9
arrayvec 0.7.8
async-channel 2.5.0
async-task 4.7.1
autocfg 1.5.1
backtrace 0.3.77
base64 0.22.1
bit_field 0.10.4
bitflags 1.3.2
bitflags 2.13.2
bytemuck 1.25.2
byteorder 1.5.0
byteorder-lite 0.1.0
bytes 1.12.1
cc 1.11.2
cfg-if 1.0.5
chrono 0.4.45
collections 0.1.0
color_quant 1.1.0
concurrent-queue 2.5.0
convert_case 0.10.0
core_maths 0.1.1
crc32fast 1.5.5
crossbeam-deque 0.8.8
crossbeam-epoch 0.9.21
crossbeam-utils 0.8.23
data-url 0.3.2
derive_more 2.1.1
derive_more-impl 2.1.1
derive_refineable 0.1.0
displaydoc 0.2.7
dunce 1.0.5
dyn-clone 1.0.20
either 1.19.0
embed-resource 3.0.12
enumn 0.1.14
equivalent 1.0.3
etagere 0.2.15
euclid 0.22.14
event-listener 5.4.2
event-listener-strategy 0.5.4
exr 1.74.3
fax 0.2.7
fdeflate 0.3.7
find-msvc-tools 0.1.15
flate2 1.1.11
float_next_after 1.0.0
float-cmp 0.9.0
flume 0.12.0
foldhash 0.2.0
fontdb 0.23.0
form_urlencoded 1.2.2
futures 0.3.34
futures-channel 0.3.34
futures-core 0.3.34
futures-executor 0.3.34
futures-io 0.3.34
futures-macro 0.3.34
futures-sink 0.3.34
futures-task 0.3.34
futures-util 0.3.34
getrandom 0.3.4
getrandom 0.4.3
gif 0.14.2
gpui 0.2.2
gpui_macros 0.1.0
gpui_platform 0.1.0
gpui_shared_string 0.1.0
gpui_util 0.1.0
gpui_windows 0.1.0
half 2.7.1
hash32 0.3.1
hashbrown 0.16.1
hashbrown 0.17.1
heapless 0.9.3
heck 0.5.0
http 1.5.0
http_client 0.1.0
http-body 1.1.0
icu_collections 2.4.0
icu_locale_core 2.4.0
icu_locale_fallback 2.4.0
icu_locale_fallback_data 2.4.0
icu_normalizer 2.4.0
icu_normalizer_data 2.4.0
icu_properties 2.4.0
icu_properties_data 2.4.0
icu_provider 2.4.0
icu_segmenter 2.4.0
icu_segmenter_data 2.4.0
idna 1.1.0
idna_adapter 1.2.2
image 0.25.10
imagesize 0.14.0
image-webp 0.2.4
indexmap 2.14.2
inventory 0.3.25
itertools 0.14.0
itoa 1.0.19
kurbo 0.13.1
lebe 0.5.3
libc 0.2.191
libm 0.2.16
litemap 0.8.3
lock_api 0.4.14
log 0.4.35
lyon 1.0.19
lyon_algorithms 1.0.22
lyon_geom 1.0.20
lyon_path 1.0.19
lyon_tessellation 1.0.23
memchr 2.8.3
memmap2 0.9.12
miniz_oxide 0.8.9
miniz_oxide 0.9.1
moxcms 0.8.1
multiversion 0.8.1
multiversion-macros 0.8.1
num_cpus 1.17.0
num-traits 0.2.19
once_cell 1.21.4
parking 2.2.1
parking_lot 0.12.5
parking_lot_core 0.9.12
percent-encoding 2.3.2
pico-args 0.5.0
pin-project 1.1.13
pin-project-internal 1.1.13
pin-project-lite 0.2.17
png 0.17.16
png 0.18.1
pollster 0.4.0
polycool 0.4.0
potential_utf 0.1.6
ppv-lite86 0.2.21
proc-macro2 1.0.107
profiling 1.0.18
profiling-procmacros 1.0.18
pxfm 0.1.30
qoi 0.4.1
quick-error 2.0.1
quote 1.0.47
rand 0.9.5
rand_chacha 0.9.0
rand_core 0.9.5
raw-window-handle 0.6.2
rayon 1.12.0
rayon-core 1.13.0
ref-cast 1.0.27
ref-cast-impl 1.0.27
refineable 0.1.0
regex 1.13.1
regex-automata 0.4.18
regex-syntax 0.8.11
resvg 0.46.0
rgb 0.8.53
roxmltree 0.21.2
rustc_version 0.4.1
rustc-demangle 0.1.28
rustc-hash 2.1.3
rustybuzz 0.20.1
ryu 1.0.23
scheduler 0.1.0
schemars 1.2.3
schemars_derive 1.2.3
scopeguard 1.2.0
seahash 4.1.0
semver 1.0.28
serde 1.0.229
serde_core 1.0.229
serde_derive 1.0.229
serde_derive_internals 0.30.0
serde_json 1.0.154
serde_spanned 1.1.3
serde_urlencoded 0.7.1
sha1_smol 1.0.1
shlex 2.0.1
simd-adler32 0.3.10
simplecss 0.2.2
siphasher 1.0.4
slab 0.4.12
slotmap 1.1.1
smallvec 1.16.5
smol_str 0.3.7
spin 0.10.1
spin 0.9.9
stable_deref_trait 1.2.1
static_assertions 1.1.0
strict-num 0.1.1
strum 0.28.0
strum_macros 0.28.0
sum_tree 0.1.0
svg_fmt 0.4.5
svgtypes 0.16.2
syn 2.0.119
syn 3.0.10
synstructure 0.14.0
taffy 0.15.0
target-features 0.1.6
thiserror 2.0.21
thiserror-impl 2.0.21
tiff 0.11.3
tiny-skia 0.11.4
tiny-skia-path 0.11.4
tinystr 0.8.5
tinyvec 1.13.3
toml 1.2.1+spec-1.1.0
toml_datetime 1.1.3+spec-1.1.0
toml_parser 1.1.5+spec-1.1.0
toml_writer 1.2.0+spec-1.1.0
tracing 0.1.44
tracing-attributes 0.1.31
tracing-core 0.1.36
ttf-parser 0.25.1
unicode-bidi 0.3.18
unicode-bidi-mirroring 0.4.0
unicode-ccc 0.4.0
unicode-ident 1.0.27
unicode-properties 0.1.3
unicode-script 0.5.9
unicode-segmentation 1.13.3
unicode-vo 0.1.0
url 2.5.8
usvg 0.46.0
utf_types 1.0.0
utf8_iter 1.1.0
uuid 1.29.2
version_check 0.9.5
vswhom 0.1.0
vswhom-sys 0.1.3
waker-fn 1.2.0
web-time 1.1.0
weezl 0.1.12
which 8.0.6
windows 0.62.2
windows-collections 0.3.2
windows-core 0.62.2
windows-future 0.3.2
windows-implement 0.60.2
windows-interface 0.59.3
windows-link 0.2.1
windows-numerics 0.3.1
windows-registry 0.6.1
windows-result 0.4.1
windows-strings 0.5.1
windows-sys 0.61.2
windows-threading 0.2.1
winnow 1.0.5
winreg 0.56.0
writeable 0.6.4
xmlwriter 0.1.0
yoke 0.8.4
yoke-derive 0.8.4
zerocopy 0.8.63
zerocopy-derive 0.8.63
zerofrom 0.1.8
zerofrom-derive 0.1.8
zerotrie 0.2.5
zerovec 0.11.9
zerovec-derive 0.11.7
zmij 1.0.23
ztracing 0.1.0
ztracing_macro 0.1.0
zune-core 0.5.3
zune-inflate 0.2.54
zune-jpeg 0.5.15
```

### GPUI baseline resolution package additions (546)

```text
accesskit 0.24.1
accesskit_consumer 0.38.0
accesskit_macos 0.26.3
accesskit_windows 0.34.0
addr2line 0.27.1
adler2 2.0.1
aes 0.8.4
aho-corasick 1.1.5
aligned 0.4.3
aligned-vec 0.6.4
allocator-api2 0.2.21
android_system_properties 0.1.6
anyhow 1.0.104
arbitrary 1.5.0
arg_enum_proc_macro 0.3.4
arrayref 0.3.9
arrayvec 0.7.8
as-slice 0.2.1
ash 0.38.0+1.3.281
ashpd 0.13.13
async-broadcast 0.7.2
async-channel 2.5.0
async-executor 1.14.1
async-fs 2.2.0
async-io 2.6.0
async-lock 3.5.0
async-net 2.0.0
async-process 2.5.0
async-recursion 1.2.0
async-signal 0.2.14
async-task 4.7.1
async-trait 0.1.92
atomic-waker 1.1.2
av-scenechange 0.14.1
av1-grain 0.2.5
avif-serialize 0.8.9
backtrace 0.3.77
base64 0.22.1
bit-set 0.11.1
bit-vec 0.10.2
bit_field 0.10.4
bitflags 1.3.2
bitstream-io 4.10.0
block-buffer 0.10.4
block-padding 0.3.3
block2 0.5.1
block2 0.6.2
blocking 1.7.0
built 0.8.1
bumpalo 3.20.4
bytemuck 1.25.2
bytemuck_derive 1.12.1
byteorder 1.5.0
byteorder-lite 0.1.0
bytes 1.12.1
calloop 0.14.5
cbc 0.1.2
cbindgen 0.28.0
cc 1.11.2
cfg_aliases 0.2.2
chrono 0.4.45
cipher 0.4.4
codespan-reporting 0.13.1
collections 0.1.0
color_quant 1.1.0
concurrent-queue 2.5.0
console_error_panic_hook 0.1.7
convert_case 0.10.0
core-foundation 0.10.1
core-foundation-sys 0.8.7
core-graphics 0.24.0
core-graphics-types 0.2.0
core-text 21.0.0
core_maths 0.1.1
cosmic-text 0.19.0
cpufeatures 0.2.17
crc32fast 1.5.5
crossbeam-deque 0.8.8
crossbeam-epoch 0.9.21
crossbeam-utils 0.8.23
crunchy 0.2.4
crypto-common 0.1.7
ctor 1.0.14
data-url 0.3.2
deranged 0.5.9
derive_more 2.1.1
derive_more-impl 2.1.1
derive_refineable 0.1.0
digest 0.10.7
dirs 6.0.0
dirs-sys 0.5.0
dispatch2 0.3.1
displaydoc 0.2.7
dlib 0.5.3
document-features 0.2.12
dunce 1.0.5
dwrote 0.11.5
dyn-clone 1.0.20
either 1.19.0
embed-resource 3.0.12
endi 1.1.1
enumflags2 0.7.12
enumflags2_derive 0.7.12
enumn 0.1.14
equator 0.4.2
equator-macro 0.4.2
equivalent 1.0.3
errno 0.3.15
etagere 0.2.15
euclid 0.22.14
event-listener 5.4.2
event-listener-strategy 0.5.4
exr 1.74.3
fastrand 2.5.0
fax 0.2.7
fdeflate 0.3.7
find-msvc-tools 0.1.15
flate2 1.1.11
float-cmp 0.9.0
float-ord 0.3.2
float_next_after 1.0.0
flume 0.12.0
foldhash 0.2.0
font-types 0.11.3
font-types 0.12.7
fontconfig-parser 0.5.8
fontdb 0.23.0
foreign-types 0.5.0
foreign-types-macros 0.2.4
foreign-types-shared 0.3.1
form_urlencoded 1.2.2
freetype-sys 0.20.1
futures-lite 2.6.1
generic-array 0.14.7
getrandom 0.2.17
getrandom 0.3.4
gif 0.14.2
gimli 0.34.0
gl_generator 0.14.0
glow 0.18.0
glutin_wgl_sys 0.6.1
gpu-allocator 0.28.0
gpui 0.2.2
gpui_apple 0.1.0
gpui_ios 0.1.0
gpui_linux 0.1.0
gpui_macos 0.1.0
gpui_macros 0.1.0
gpui_platform 0.1.0
gpui_shared_string 0.1.0
gpui_util 0.1.0
gpui_web 0.1.0
gpui_wgpu 0.1.0
gpui_windows 0.1.0
half 2.7.1
harfrust 0.5.2
hash32 0.3.1
hashbrown 0.16.1
hashbrown 0.17.1
heapless 0.9.3
heck 0.4.1
heck 0.5.0
hermit-abi 0.5.3
hex 0.4.3
hkdf 0.12.4
hmac 0.12.1
http 1.5.0
http-body 1.1.0
http_client 0.1.0
iana-time-zone 0.1.65
iana-time-zone-haiku 0.1.2
icu_collections 2.4.0
icu_locale_core 2.4.0
icu_locale_fallback 2.4.0
icu_locale_fallback_data 2.4.0
icu_normalizer 2.4.0
icu_normalizer_data 2.4.0
icu_properties 2.4.0
icu_properties_data 2.4.0
icu_provider 2.4.0
icu_segmenter 2.4.0
icu_segmenter_data 2.4.0
idna 1.1.0
idna_adapter 1.2.2
image 0.25.10
image-webp 0.2.4
imagesize 0.14.0
imgref 1.12.3
indexmap 2.14.2
inout 0.1.4
interpolate_name 0.2.4
inventory 0.3.25
itertools 0.14.0
jni-sys 0.3.1
jni-sys 0.4.1
jni-sys-macros 0.4.1
jobserver 0.1.35
js-sys 0.3.107
khronos-egl 6.0.0
khronos_api 3.1.0
kurbo 0.13.1
lazy_static 1.5.1
lebe 0.5.3
libfuzzer-sys 0.4.13
libloading 0.8.9
libm 0.2.16
libredox 0.1.25
linebender_resource_handle 0.1.1
link-section 0.19.4
linktime-proc-macro 0.2.3
linux-raw-sys 0.12.1
litemap 0.8.3
litrs 1.0.1
lock_api 0.4.14
log 0.4.35
loop9 0.1.5
lyon 1.0.19
lyon_algorithms 1.0.22
lyon_geom 1.0.20
lyon_path 1.0.19
lyon_tessellation 1.0.23
mac-notification-sys 0.6.15
mach2 0.6.0
macro_rules_attribute 0.2.3
macro_rules_attribute-proc_macro 0.2.3
maybe-rayon 0.1.1
md-5 0.10.6
memmap2 0.9.12
memoffset 0.9.1
miniz_oxide 0.8.9
miniz_oxide 0.9.1
moxcms 0.8.1
multiversion 0.8.1
multiversion-macros 0.8.1
naga 30.0.0
naga-types 30.0.0
ndk-sys 0.6.0+11769913
new_debug_unreachable 1.0.6
no_std_io2 0.9.4
nom 8.0.0
noop_proc_macro 0.3.0
notify-rust 4.19.0
ntapi 0.4.3
num 0.4.3
num-bigint 0.4.8
num-bigint-dig 0.9.1
num-complex 0.4.6
num-conv 0.2.2
num-derive 0.4.2
num-integer 0.1.47
num-iter 0.1.46
num-rational 0.4.2
num_cpus 1.17.0
objc-sys 0.3.5
objc2 0.5.3
objc2 0.6.5
objc2-app-kit 0.2.2
objc2-app-kit 0.3.2
objc2-core-data 0.2.2
objc2-core-foundation 0.3.2
objc2-core-graphics 0.3.2
objc2-core-image 0.2.2
objc2-core-text 0.3.2
objc2-core-video 0.3.2
objc2-encode 4.1.0
objc2-foundation 0.2.2
objc2-foundation 0.3.2
objc2-io-surface 0.3.2
objc2-metal 0.2.2
objc2-metal 0.3.2
objc2-quartz-core 0.2.2
objc2-quartz-core 0.3.2
objc2-security 0.3.2
objc2-ui-kit 0.3.2
objc2-uniform-type-identifiers 0.3.2
objc2-user-notifications 0.3.2
object 0.40.0
once_cell 1.21.4
oo7 0.6.0
option-ext 0.2.0
ordered-float 5.5.1
ordered-stream 0.2.0
parking 2.2.1
parking_lot 0.12.5
parking_lot_core 0.9.12
paste 1.0.15
pastey 0.1.1
pastey 0.2.3
pathfinder_geometry 0.5.1
pathfinder_simd 0.5.6
pbkdf2 0.12.2
percent-encoding 2.3.2
pico-args 0.5.0
pin-project 1.1.13
pin-project-internal 1.1.13
piper 0.2.5
pkg-config 0.3.34
png 0.17.16
png 0.18.1
polling 3.11.0
pollster 0.4.0
polycool 0.4.0
portable-atomic 1.15.0
portable-atomic-util 0.2.8
potential_utf 0.1.6
powerfmt 0.2.1
ppv-lite86 0.2.21
presser 0.3.1
proc-macro-crate 3.5.0
profiling 1.0.18
profiling-procmacros 1.0.18
pxfm 0.1.30
qoi 0.4.1
quick-error 2.0.1
quick-xml 0.41.0
r-efi 5.3.0
rand 0.8.8
rand 0.9.5
rand_chacha 0.3.1
rand_chacha 0.9.0
rand_core 0.6.4
rand_core 0.9.5
range-alloc 0.1.5
rangemap 1.8.0
rav1e 0.8.1
ravif 0.13.0
raw-window-handle 0.6.2
raw-window-metal 1.1.0
rayon 1.12.0
rayon-core 1.13.0
read-fonts 0.37.0
read-fonts 0.41.0
redox_syscall 0.5.18
redox_users 0.5.3
ref-cast 1.0.27
ref-cast-impl 1.0.27
refineable 0.1.0
regex 1.13.1
regex-automata 0.4.18
renderdoc-sys 1.1.0
resvg 0.46.0
rgb 0.8.53
roxmltree 0.20.0
roxmltree 0.21.2
rustc-demangle 0.1.28
rustc-hash 1.1.0
rustc-hash 2.1.3
rustc_version 0.4.1
rustix 1.1.6
rustversion 1.0.23
rustybuzz 0.20.1
ryu 1.0.23
same-file 1.0.6
scheduler 0.1.0
schemars 1.2.3
schemars_derive 1.2.3
scopeguard 1.2.0
seahash 4.1.0
self_cell 1.3.0
semver 1.0.28
serde_bytes 0.11.19
serde_derive_internals 0.30.0
serde_repr 0.1.21
serde_spanned 0.6.9
serde_spanned 1.1.3
serde_urlencoded 0.7.1
sha1_smol 1.0.1
sha2 0.10.9
shlex 2.0.1
signal-hook-registry 1.4.8
simd-adler32 0.3.10
simd_helpers 0.1.0
simplecss 0.2.2
siphasher 1.0.4
skrifa 0.40.0
skrifa 0.44.0
slotmap 1.1.1
smallvec 1.16.5
smol 2.0.2
smol_str 0.3.7
socket2 0.6.5
spin 0.9.9
spin 0.10.1
spirv 0.4.0+sdk-1.4.341.0
stable_deref_trait 1.2.1
static_assertions 1.1.0
strict-num 0.1.1
strum 0.28.0
strum_macros 0.28.0
subtle 2.6.1
sum_tree 0.1.0
svg_fmt 0.4.5
svgtypes 0.16.2
swash 0.2.10
synstructure 0.14.0
sys-locale 0.3.2
sysinfo 0.31.4
taffy 0.15.0
target-features 0.1.6
tauri-winrt-notification 0.8.1
tempfile 3.27.0
termcolor 1.4.1
thiserror 2.0.21
thiserror-impl 2.0.21
tiff 0.11.3
time 0.3.55
time-core 0.1.9
tiny-skia 0.11.4
tiny-skia-path 0.11.4
tinystr 0.8.5
tinyvec 1.13.3
tokio 1.54.1
toml 0.8.23
toml 1.2.1+spec-1.1.0
toml_datetime 0.6.11
toml_datetime 1.1.3+spec-1.1.0
toml_edit 0.22.27
toml_edit 0.25.19+spec-1.1.0
toml_parser 1.1.5+spec-1.1.0
toml_write 0.1.2
toml_writer 1.2.0+spec-1.1.0
tracing 0.1.44
tracing-attributes 0.1.31
tracing-core 0.1.36
ttf-parser 0.25.1
typenum 1.20.1
uds_windows 1.2.1
unicode-bidi 0.3.18
unicode-bidi-mirroring 0.4.0
unicode-ccc 0.4.0
unicode-linebreak 0.1.5
unicode-properties 0.1.3
unicode-script 0.5.9
unicode-segmentation 1.13.3
unicode-vo 0.1.0
unicode-width 0.2.3
url 2.5.8
usvg 0.46.0
utf8_iter 1.1.0
utf_types 1.0.0
uuid 1.29.2
v_frame 0.3.9
version_check 0.9.5
vswhom 0.1.0
vswhom-sys 0.1.3
waker-fn 1.2.0
walkdir 2.5.0
wasi 0.11.1+wasi-snapshot-preview1
wasip2 1.0.4+wasi-0.2.12
wasm-bindgen 0.2.130
wasm-bindgen-futures 0.4.80
wasm-bindgen-macro 0.2.130
wasm-bindgen-macro-support 0.2.130
wasm-bindgen-shared 0.2.130
wasm_thread 0.3.3
wayland-sys 0.31.11
web-sys 0.3.107
web-time 1.1.0
weezl 0.1.12
wgpu 30.0.0
wgpu-core 30.0.0
wgpu-core-deps-apple 30.0.0
wgpu-core-deps-emscripten 30.0.0
wgpu-core-deps-linux-android-bsd 30.0.0
wgpu-core-deps-wasm 30.0.0
wgpu-core-deps-windows 30.0.0
wgpu-hal 30.0.0
wgpu-naga-bridge 30.0.0
wgpu-sync 30.0.0
wgpu-types 30.0.0
which 8.0.6
winapi 0.3.9
winapi-i686-pc-windows-gnu 0.4.0
winapi-util 0.1.11
winapi-x86_64-pc-windows-gnu 0.4.0
windows 0.57.0
windows 0.61.3
windows-capture 1.5.0
windows-collections 0.2.0
windows-core 0.57.0
windows-core 0.61.2
windows-future 0.2.1
windows-implement 0.57.0
windows-interface 0.57.0
windows-link 0.1.3
windows-numerics 0.2.0
windows-registry 0.6.1
windows-result 0.1.2
windows-result 0.3.4
windows-strings 0.4.2
windows-sys 0.61.2
windows-targets 0.52.6
windows-threading 0.1.0
windows-version 0.1.7
windows_aarch64_gnullvm 0.52.6
windows_aarch64_msvc 0.52.6
windows_i686_gnu 0.52.6
windows_i686_gnullvm 0.52.6
windows_i686_msvc 0.52.6
windows_x86_64_gnu 0.52.6
windows_x86_64_gnullvm 0.52.6
windows_x86_64_msvc 0.52.6
winnow 0.7.15
winnow 1.0.5
winreg 0.56.0
wio 0.2.2
wit-bindgen 0.57.1
writeable 0.6.4
x11 2.21.0
xcb 1.7.1
xml-rs 0.8.29
xmlwriter 0.1.0
y4m 0.8.0
yazi 0.2.2
yeslogic-fontconfig-sys 6.0.1
yoke 0.8.4
yoke-derive 0.8.4
zbus 5.19.0
zbus 6.3.0
zbus_macros 5.19.0
zbus_macros 6.3.0
zbus_names 4.3.5
zbus_utils 6.1.0
zcheapstr 1.2.0
zed-font-kit 0.14.1-zed
zed-scap 0.0.8-zed
zeno 0.3.3
zerocopy 0.8.63
zerocopy-derive 0.8.63
zerofrom 0.1.8
zerofrom-derive 0.1.8
zeroize 1.9.1
zeroize_derive 1.5.0
zerotrie 0.2.5
zerovec 0.11.9
zerovec-derive 0.11.7
zlib-rs 0.6.8
zruntime 0.2.3
ztracing 0.1.0
ztracing_macro 0.1.0
zune-core 0.5.3
zune-inflate 0.2.54
zune-jpeg 0.5.15
zvariant 5.15.1
zvariant_derive 5.15.1
zvariant_utils 4.2.0
```

### lock에만 있는 windows 판의 역트리

요구된 `cargo tree --locked --target all -i windows@0.57.0` 및 `windows@0.61.3`는 현재 feature로 `warning: nothing to print.`를 냈다. 현재의 어느 대상 활성 그래프에도 없고 선택 의존으로 lock에만 있다. 원인을 확인하려고 **조회 명령에만** `-p hbstudio --features gpui/screen-capture`를 붙였다. 이 기능을 매니페스트에 넣거나 빌드·실행하지 않았다. 두 조회 모두 `--offline --locked --target all`이다.

실제 출력의 앞부분:

```text
windows v0.57.0
└── sysinfo v0.31.4
    └── zed-scap v0.0.8-zed (https://github.com/zed-industries/scap?rev=b5c86ec58dd4b6b7732bf6ac8be03d6b1f190a82#b5c86ec5)
        └── gpui v0.2.2 (https://github.com/zed-industries/zed?rev=e8bc16acee5ae1937600d571d441c4b5d7b0d288#e8bc16ac)

windows v0.61.3
├── windows-capture v1.5.0
│   └── zed-scap v0.0.8-zed (https://github.com/zed-industries/scap?rev=b5c86ec58dd4b6b7732bf6ac8be03d6b1f190a82#b5c86ec5)
│       └── gpui v0.2.2 (https://github.com/zed-industries/zed?rev=e8bc16acee5ae1937600d571d441c4b5d7b0d288#e8bc16ac)
└── zed-scap v0.0.8-zed (https://github.com/zed-industries/scap?rev=b5c86ec58dd4b6b7732bf6ac8be03d6b1f190a82#b5c86ec5) (*)
```

현재 Windows normal/build에는 `windows 0.62.2`만 있다. 출처 미허용인 scap을 제품 그래프에 추가한 것이 아니다.

GPUI 고지문은 `crates/hbstudio/NOTICE.md`, Apache 전문은 `crates/hbstudio/LICENSE-GPUI-APACHE`에 있다. `src/main.rs` 머리에도 저장소·커밋·원본 파일·라이선스를 적었다. 차용 원본은 승인된 GPUI의 `crates/gpui/examples/on_window_close_quit.rs`다. GPUI 밖 GPL 소스를 가져오지 않았다.

## "연동 미검증"으로 둔 가정

없음. hilbench와 무관하다. assumed-contract 제안도 없다. GPUI OS 동작의 확인 한계는 위 사용자 확인 필요에 구분했다.

## 매니저에게 요청

- 임시 검증 폴더 `target/review-probe`, `target/gate-tests` 정리를 처리해 달라. 자동 승인 검토가 경로를 확인하는 재귀 삭제와, 목록을 확인한 뒤의 비재귀 파일 삭제를 모두 `blocked by policy`로 거절했다. 구현·검증 실패가 아니며 남은 작업은 이 폴더 정리뿐이다. 삭제 명령은 실행되지 않았다.
- `overview.md` 5장 보충의 "아직 어느 모듈도 gpui를 쓰지 않으며 … 모델 계층에서도 … 거절", "UI … Unclassified … 거절"은 도입 후 현황과 다르다. 같은 장의 R2 원칙과 계층 방향은 구현과 같다.
- `dependencies.md` 1장의 gpui/gpui_platform "미도입", futures `=0.3.31`, serde_json `raw_value`만이라는 현황을 병합 시 갱신해 달라(매니저 결정 5·11·12). 1장 서두의 "외부 크레이트는 아직 하나도 없다. 전부 미도입"도 현재와 다르다.
- dependencies 5·6장의 Windows 범위, 허용 라이선스·출처, 한 Zed 커밋 및 승인된 직접 의존만이라는 뜻은 새 gate와 일치한다. 새 의존성 승인이나 접점 변경 요청은 없다.

## 사용자 지시

> [dev-b] T049 r1: D:\hbstudio-wt\coord\tasks\T049-gpui-root\brief.md를 읽고 수행

