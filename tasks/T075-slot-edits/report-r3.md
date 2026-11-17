# T075 r3 보고
- Instruction-Rev: 12
- task: T075-slot-edits | round: 3 | status: done
- branch: task/T075-slot-edits | commit: cc0fb83ec36918619c0a3a17a1b2d2f415d9da54 | gate: PASS

## 변경 요약

F1을 해결했다. `crates/hbs_project/src/service/tests/slot_commands.rs`의 `latest_request_wins_and_catalog_generation_invalidates_without_retargeting`에 두 번째 계산의 독립적인 oneshot 정지 지점을 사용하고, 앞 계산만 완료된 중간 상태를 검증하는 35줄을 추가했다. 기존 시험의 최종 결과·지식 세대 검증도 유지한다.

제품 코드와 공개 접점은 변경하지 않았다. r2 커밋 `c29d767b08426d8cec12c2b63cf1e76a1a39228f` 바로 다음에 커밋했으며 rebase는 하지 않았다.

## 수용 기준별 근거

| 기준 | 근거 |
|---|---|
| F1, 수용 기준 7, 결정 3 | 같은 stamp·catalog로 400 요청을 멈추고 500·600을 요청한다. 다음 계산의 정지를 준비한 뒤 400 계산만 풀어 준다. 시험 실행기를 parked 상태까지 진행시킨 다음, 두 번째 정지 지점이 소비되어 최신 계산이 시작됐음을 확인한다. 최신 ID·기준 stamp·Current freshness를 유지하면서 상태가 Calculating인지 단정한다. |
| F1, 결정 4 | 그 중간 상태에서 최신 ID의 반영은 NotReady다. 실행기를 다시 진행시킨 뒤 원문이 WINDOWS fixture 그대로이고 stamp·undo·redo가 변하지 않았음을 단정한다. |
| 기존 최종 상태 | 최신 계산을 따로 풀어 준 뒤 600 결과의 Ready, 이전 ID의 Superseded, 같은 catalog Arc의 Current, 새 Arc의 Stale와 반영 거절을 계속 검증한다. |
| TS-1, 변이 검증 | 완료 처리의 `&& state.id == id` 한 줄을 제거하면 새 Calculating 단정에서 실패한다. 아래에 실패 출력을 기록했다. |
| 수용 기준 11·12 | 전체 workspace gate PASS. 102개 시험 요약 합계 919 passed, 실패·무시 0. hbs_project 134개 전부 통과. r3 변경은 허용된 시험 파일 하나뿐이다. |

다른 수용 기준의 구현은 r2 그대로이며 이번 gate에 기존 시험을 모두 포함했다. 새 시험 함수를 늘린 것이 아니라 기존 회귀 시험의 관찰 시점을 보강했으므로 시험 수는 r2와 같다.

## 설계 결정과 이유

기존 `pause_next` 시험 전용 훅을 재사용했다. 첫 계산이 시작된 뒤에는 해당 receiver가 이미 그 계산에 옮겨져 있으므로, 새 receiver를 지정하면 다음 계산만 독립적으로 멈출 수 있다. 첫 계산 완료와 마지막 계산 완료를 한 번의 실행기 진행으로 합치지 않는다.

두 요청의 문서 stamp와 catalog 세대는 같다. 따라서 freshness 거절 때문에 잘못 게시된 결과가 가려지는 시험이 아니다. 최신 계산의 정지 훅이 소비되었는지 확인하여 첫 계산의 완료 처리를 아직 지나지 않은 상태에서 우연히 Calculating을 확인하는 것도 막는다. 공개 상태·반영 거절·원문·이력을 검증하며, sleep·타이머·실제 창은 사용하지 않는다.

변이는 `src/service/slots.rs`의 요청 ID 비교 한 줄만 제거했다. 컴파일 후 시험 본문의 새 단정에서 실패했으며 종료 코드는 101이다. 변이로 ID가 사용되지 않는 경고가 생겼지만 경고나 빌드 오류가 실패 원인은 아니다. 원본 바이트를 finally에서 복원했고 제품 파일의 git diff가 없음을 확인한 뒤 최종 gate를 실행했다.

## gate 출력

검증 명령: `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T075-slot-edits\brief.md -ChangeBase 93c83413f65ad598046ba4ca2642bcd0c77fd823`.

- gate: PASS, 종료 코드 0, **331.8465565초**.
- 단위·통합·문서 시험 요약 102개 합계: **919 passed**, 실패·무시 0. 시험 실행기 시간 합 **206.00초**.
- hbs_project: **134 passed**, **2.13초**.
- 사전 집중 시험: **1 passed**, 시험 시간 **0.01초**, 빌드 포함 **13.8184944초**.
- ID 비교 제거 변이: **1 failed**, 시험 시간 **0.00초**, 빌드 포함 **12.8464456초**. 의도한 단정에서 실패했다.
- 원본 로그: 자기 worktree의 `target/T075-r3-focused.log`, `target/T075-r3-mutation.log`, `target/T075-r3-gate.log`. gate 시간은 `target/T075-r3-gate-metrics.txt`에도 남겼다.

집중 시험 명령과 변이 시험 명령은 같다. 정상 코드와 비교 한 줄을 제거한 코드에서 각각 한 번 실행했다.

~~~text
cargo test -p hbs_project --lib --all-features --locked -j 2 service::tests::slot_commands::latest_request_wins_and_catalog_generation_invalidates_without_retargeting -- --exact
~~~

변이 실패 부분 그대로:

~~~text
thread 'service::tests::slot_commands::latest_request_wins_and_catalog_generation_invalidates_without_retargeting' (62808) panicked at crates\hbs_project\src\service\tests\slot_commands.rs:794:9:
the replaced result must not become the latest preview
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    service::tests::slot_commands::latest_request_wins_and_catalog_generation_invalidates_without_retargeting

test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 133 filtered out; finished in 0.00s

error: test failed, to rerun pass `-p hbs_project --lib`
~~~

최종 hbs_project 시험 요약 그대로:

~~~text
test result: ok. 134 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.13s
~~~

gate 마지막 요약부 그대로(실패 부분 없음):

~~~text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 19 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-a\Cargo.toml --metadata-path D:\hbstudio-wt\dev-a\target\gate-dependencies-4904506a833a44d3879d211ce7bd2a11.json --workspace --all-features --locked --target x86_64-pc-windows-msvc --config D:\hbstudio-wt\dev-a\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 8 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
~~~

경로 8개는 지정 ChangeBase부터의 T075 누적 변경이다. r3는 그중 시험 파일 하나만 변경했다. gate 이후 코드 변경 없이 커밋했으며 작업 트리는 깨끗하다.

## 접점

변경 없음. 기존 접점 2 §14.2·14.4의 대신하기·Calculating·NotReady 계약을 시험으로 보강했다. 새 fixture나 공개 표면은 없다.

## 지시서와 다른 점, 남은 것

수정 범위 이탈 없음. legacy Timeout 파일의 UnavailableColumn 표시·문서화는 fix-r3의 보류 결정대로 이번에 변경하지 않았다.

fix-r3은 gate가 이제 `-j 2`라고 설명하지만, rebase 없이 이어 쓰도록 지정한 r2 브랜치의 `tools/gate.ps1` 347·352행은 `-j 4`다. gate를 그대로 실행하라는 지시와 보호 경로 제약에 따라 스크립트를 고치지 않고 지정된 명령을 실행했다. gate 밖의 두 cargo 실행은 모두 `-j 2`다.

성능 구현은 그대로여서 1만 행 시간을 새로 측정하지 않았다. r2의 측정과 비용 설명을 유지한다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

의존성·매니페스트·lock 변경 없음. 외부 코드 복사 없음. 기존 시험 훅과 gpui 시험 실행기만 재사용했다.

## "연동 미검증"으로 둔 가정

새 가정 없음. 기존 가짜 명령 지식과 계획 사실의 근거는 그대로다. 실제 hilbench·네트워크·장비·AI 에이전트·GUI 실행은 하지 않았다.

## 매니저에게 요청

없음. F1의 재현과 변이 실패를 확인했다.

## 사용자 지시

> [dev-a] T075 r3: D:\hbstudio-wt\coord\tasks\T075-slot-edits\fix-r3.md를 읽고 수행
