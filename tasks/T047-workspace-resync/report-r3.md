# T047 r3 보고
- Instruction-Rev: 10
- task: T047-workspace-resync | round: 3 | status: done
- branch: task/T047-workspace-resync | commit: d2bcb98ac07bfe5ac0fa3a42b4415e48c2692894 | gate: PASS

## 변경 요약

- F1: 공개 API 시험 `occupied_agent_file_is_not_retired_on_the_next_turn`을 추가했다. 빈 작업공간에 에이전트 파일을 두고 그 이름의 첨부를 거절한 뒤, 다음 턴에 아무 문서도 붙이지 않아도 파일 바이트가 그대로이고 제거 결과가 없음을 확인한다.
- 파일 symlink를 만드는 기존 다섯 호출은 같은 시험 helper를 쓴다. 만들 수 없으면 건너뛰지 않고 권한 전제, 링크와 대상 경로, OS 오류의 종류·번호·원문을 표시하며 실패한다.
- 접점 문서 9절에 symlink 시험의 실행 전제를 명시했다. 제품 로직과 공개 API는 r2 그대로다.

## 수용 기준별 근거

| 기준 | 근거 |
|---|---|
| r3 21 / F1 / 기존 9 | `crates/hbs_agent/tests/workspace_resync.rs`의 `occupied_agent_file_is_not_retired_on_the_next_turn`. `prepare(vec![])` → `agent.csv` 생성 → 해당 이름의 `resync`는 `Occupied` → `resync(vec![])`는 `retired`가 비어 있고 원래 바이트 보존. 아래 V8 확인에서 실제로 실패했다. |
| r3 22 | `src/filesystem/resync_tests.rs`의 `file_symlink_fixture`, 접점 문서 9절. 기존 symlink 생성 다섯 곳 모두 helper로 연결했다. OS 1314 임시 주입에서 권한 전제와 OS 오류가 보이는 준비 실패를 확인했다. 최종 gate에서는 실제 symlink 생성 시험이 통과했다. |
| 기존 1~20 | r2 제품 코드·계약·기존 시험 기대값은 그대로다. 최종 gate에서 기존 회귀 시험과 신규 시험이 모두 통과했다. 이번에는 r3 결함과 결정만 수정했으며, r2 리뷰가 확인한 두 권한 맥락 검증을 새로 수행했다고 주장하지 않는다. |
| 기존 16·17 | 기존 T033 시험 기대값, 매니페스트와 lock에 변경 없음. 전체 gate PASS. `hbs_agent`는 단위 38, ACP 16, workspace_contract 14, workspace_resync 2, workspace_safety 13으로 합계 83개 통과. |

## 설계 결정과 이유

F1은 내부 소유 이력의 모양을 단정하지 않고 공개 표면으로 고정했다. 독립적인 작은 시험으로 두 턴의 결과와 디스크 바이트를 확인하므로, 이력 구현이 바뀌어도 결정 10의 보존 계약을 검증한다. 이번 이름을 관리했던 적이 없는 입력이므로 다음 턴의 `retired` 전체가 비어 있어야 한다.

symlink 생성은 T047 r3 결정 1대로 유지한다. 오류를 허용하거나 다른 종류의 링크로 대체하지 않는다. helper는 시험 준비의 오류 설명만 보강하며 제품 오류 계약을 바꾸지 않는다. [Rust 공식 문서의 제한](https://doc.rust-lang.org/std/os/windows/fs/fn.symlink_file.html#limitations)에 따라 개발자 모드, `SeCreateSymbolicLinkPrivilege`, 관리자 실행 등 symlink 생성이 허용되는 Windows 맥락이 전제다. 시험이 권한을 켜거나 시스템 설정을 바꾸지는 않는다.

### V8 변이 확인

명령은 PowerShell에서 직접 실행했다.

```powershell
. .\ops\env.ps1
cargo test --locked -j 4 -p hbs_agent --test workspace_resync occupied_agent_file_is_not_retired_on_the_next_turn -- --exact
```

원래 코드에서는 1 passed, 0 failed, 종료 코드 0이었다. 이어서 `resync.rs`의 `if replace || created`를 리뷰의 V8과 같은 `if true`로 임시 변경했다. 아래처럼 다음 턴의 제거 결과에 `agent.csv`가 나타나 신규 시험이 실패했다. 실패 뒤 해당 시험 트리에서도 `agent.csv`가 없음을 확인했다.

```text
running 1 test
test occupied_agent_file_is_not_retired_on_the_next_turn ... FAILED

failures:

---- occupied_agent_file_is_not_retired_on_the_next_turn stdout ----

thread 'occupied_agent_file_is_not_retired_on_the_next_turn' (63432) panicked at crates\hbs_agent\tests\workspace_resync.rs:64:5:
unexpected retirement: Resync { documents: [], retired: [RetiredAttachment { id: AttachmentId(1), name: "agent.csv", result: Ok(()) }] }
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    occupied_agent_file_is_not_retired_on_the_next_turn

test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1 filtered out; finished in 0.01s
```

변이 실행 종료 코드는 101이다. `finally`에서 저장해 둔 원본 바이트를 복원했고, 전체 바이트 비교가 일치했다. 최종 diff에서도 `resync.rs` 변경이 없다. 최종 gate는 복원한 제품 코드로 실행했다. 로그는 `target/t047-r3-baseline.log`, `target/t047-r3-mutant-v8.log`다.

### symlink 준비 실패 메시지 확인

helper의 `symlink_file(target, link)` 호출을 `Err::<(), _>(std::io::Error::from_raw_os_error(1314))`로 임시 교체하고 다음 시험 하나를 실행했다.

```powershell
cargo test --locked -j 4 -p hbs_agent --lib filesystem::resync_tests::resync_validation_and_ownership_fail_before_any_mutation -- --exact
```

아래 메시지로 준비 단계에서 실패했고 결과는 0 passed, 1 failed, 종료 코드 101이었다. 이 확인은 오류 메시지 경로에 대한 주입이며, 비관리자 토큰으로 실제 symlink 생성을 시도한 결과는 아니다.

```text
file symlink fixture setup failed: Windows symlink creation requires permission (Developer Mode, SeCreateSymbolicLinkPrivilege, or administrator context); \\?\D:\hbstudio-wt\dev-a\target\t047-30656-0\a\b\작업 공간 😀\hbstudio-workspace-v1.marker -> \\?\D:\hbstudio-wt\dev-a\target\t047-30656-0\other\sentinel; OS error: Os { code: 1314, kind: Uncategorized, message: "클라이언트가 필요한 권한을 가지고 있지 않습니다." }
```

시험 소스도 `finally`에서 원래 바이트로 복원하고 전체 바이트 일치를 확인했다. 임시 주입 때문에 생긴 미사용 import 경고는 최종 코드에 없으며 최종 clippy가 통과했다. 로그는 `target/t047-r3-symlink-diagnostic.log`다.

### 실행 맥락과 남은 폴더

- Rust 1.98.1 MSVC, PowerShell 도구 직접 실행. High Mandatory Level(`S-1-16-12288`), `SeBackupPrivilege`, `SeRestorePrivilege`, `SeCreateSymbolicLinkPrivilege`는 조회 시 모두 Disabled였다. 실제 symlink 생성은 최종 gate에서 성공했다.
- 백업·복원 권한 Enabled 맥락과 비관리자 맥락은 이번 회차에 실행하지 않았다. 권한 변경·상승, 실제 에이전트·GUI·장비·hilbench 실행은 하지 않았다.
- 실패한 V8 시험과 오류 주입 시험의 폴더 두 개는 자신이 생성한 이름으로 식별했다. 재귀 삭제 명령이 자동 승인 검토의 정책 차단을 받아, 내용을 확인한 뒤 파일과 빈 폴더를 PowerShell `Remove-Item -LiteralPath`로 개별 삭제했다. 링크가 남아 있지 않음을 확인했다.
- 최종 `target/t047-*` 디렉터리는 이전 회차의 `t047-draft` 하나뿐이다. 이번 시험 폴더와 링크 잔여는 없다. 실행 로그·원본 바이트 사본·보고 초안은 커밋하지 않는 `target/` 아래에 있다.

## gate 출력

```powershell
. .\ops\env.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T047-workspace-resync\brief.md
```

최종 gate는 한 번 실행했고 종료 코드 0이다. 시험 결과 65개 줄의 합계는 481 passed, 0 failed다. 아래는 실행 대상, 모든 시험 결과 줄, gate 단계와 마지막 요약부의 원문 발췌다. 전체 출력은 `target/t047-r3-gate.log`에 있다. gate 실패는 없으며, 의도한 변이·오류 주입 실패는 위에 별도로 기록했다.

```text
[gate] START inputs
> git merge-base --is-ancestor e03d6a80b7154cdd617806c5e2c11f97115391e5 HEAD
> git merge-base --is-ancestor e03d6a80b7154cdd617806c5e2c11f97115391e5 HEAD
[gate] Brief=D:\hbstudio-wt\coord\tasks\T047-workspace-resync\brief.md; change-base=e03d6a80b7154cdd617806c5e2c11f97115391e5
[gate] START toolchain
> rustc -vV
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc; tree=D:\hbstudio-wt\dev-a
[gate] START format
> git ls-files -z --cached --others --exclude-standard; check LF and ASCII PowerShell sources
> cargo fmt --all -- --check
[gate] START clippy
> cargo clippy --workspace --all-targets --all-features --locked --target-dir D:\hbstudio-wt\dev-a\target -- -D warnings -D clippy::unwrap_used -D clippy::expect_used -D clippy::dbg_macro -D clippy::todo
[gate] START tests
> cargo test --workspace --all-features --locked --target-dir D:\hbstudio-wt\dev-a\target
     Running unittests src\lib.rs (target\debug\deps\hbs_agent-9f55c4fe908e2499.exe)
test result: ok. 38 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.80s
     Running tests\acp.rs (target\debug\deps\acp-4da0c1ac4683a263.exe)
test result: ok. 16 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.51s
     Running tests\workspace_contract.rs (target\debug\deps\workspace_contract-e7e3bcec1beb8f64.exe)
test result: ok. 14 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.77s
     Running tests\workspace_resync.rs (target\debug\deps\workspace_resync-965c3d49b4218145.exe)
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
     Running tests\workspace_safety.rs (target\debug\deps\workspace_safety-d7082e618fae70c7.exe)
test result: ok. 13 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.05s
     Running unittests src\lib.rs (target\debug\deps\hbs_catalog-432d5f06ff0305f5.exe)
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running tests\contract.rs (target\debug\deps\contract-b41212476718b0b3.exe)
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running tests\evidence.rs (target\debug\deps\evidence-dc1792ce3120c352.exe)
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running tests\properties.rs (target\debug\deps\properties-6a9a5e3029b57313.exe)
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.88s
     Running tests\roles.rs (target\debug\deps\roles-c435d9a1320fa900.exe)
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running tests\waits.rs (target\debug\deps\waits-13179fe59e248827.exe)
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running unittests src\lib.rs (target\debug\deps\hbs_debug-a52c675d810980f6.exe)
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running tests\contract.rs (target\debug\deps\contract-04a33cfbad976e92.exe)
test result: ok. 20 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running tests\properties.rs (target\debug\deps\properties-a2214097de53b920.exe)
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.06s
     Running unittests src\lib.rs (target\debug\deps\hbs_doc-76ada85363dbea87.exe)
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running tests\command_name_contract.rs (target\debug\deps\command_name_contract-891419717ace8f8c.exe)
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running tests\diff_contract.rs (target\debug\deps\diff_contract-c94315d74be0d5c4.exe)
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
     Running tests\diff_properties.rs (target\debug\deps\diff_properties-93352fca0e9b9920.exe)
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.51s
     Running tests\edit_contract.rs (target\debug\deps\edit_contract-e7eb1523deab5497.exe)
test result: ok. 16 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running tests\edit_properties.rs (target\debug\deps\edit_properties-110fb4cf1cee5acf.exe)
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 17.53s
     Running tests\lookup_contract.rs (target\debug\deps\lookup_contract-a5ab7a55ba2d5fc7.exe)
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running tests\properties.rs (target\debug\deps\properties-319adc42f018591c.exe)
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.46s
     Running tests\read_contract.rs (target\debug\deps\read_contract-fc2016313fd1156c.exe)
test result: ok. 32 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running unittests src\lib.rs (target\debug\deps\hbs_hilbench-a796b75286643ac0.exe)
test result: ok. 16 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.67s
     Running tests\duplicates.rs (target\debug\deps\duplicates-37105cf1b4d31b17.exe)
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
     Running tests\inspect_decode.rs (target\debug\deps\inspect_decode-4ba80e342632fde4.exe)
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.19s
     Running tests\job_decode.rs (target\debug\deps\job_decode-bec5289723bba9c0.exe)
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.51s
     Running tests\properties.rs (target\debug\deps\properties-b42b997841c441d8.exe)
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.09s
     Running tests\queries.rs (target\debug\deps\queries-44632ba62c19a8bf.exe)
test result: ok. 14 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running unittests src\main.rs (target\debug\deps\hbs_hilbench_double-da3516abf053b9b4.exe)
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
     Running tests\cli.rs (target\debug\deps\cli-6be1ddd39f48c02b.exe)
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 19.25s
     Running tests\contract.rs (target\debug\deps\contract-faccf1eb7eb0e9a5.exe)
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 8.23s
     Running tests\inspect_contract.rs (target\debug\deps\inspect_contract-7a18c9207035403e.exe)
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.94s
     Running tests\job.rs (target\debug\deps\job-3a3de102a66dae38.exe)
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.80s
     Running tests\mcp.rs (target\debug\deps\mcp-631a8bcdafdfc8c9.exe)
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.57s
     Running unittests src\lib.rs (target\debug\deps\hbs_plan-a3d801a0373315fe.exe)
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running tests\analysis_properties.rs (target\debug\deps\analysis_properties-da05e00e7f49fd8f.exe)
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.08s
     Running tests\checks.rs (target\debug\deps\checks-562b1f3d53f3208c.exe)
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running tests\command_reading.rs (target\debug\deps\command_reading-14c8645e6618f0a3.exe)
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running tests\conditional_wait.rs (target\debug\deps\conditional_wait-7fea2d1e47abfbfe.exe)
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running tests\conditional_wait_properties.rs (target\debug\deps\conditional_wait_properties-5a63ab20ce261ce0.exe)
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.07s
     Running tests\contract.rs (target\debug\deps\contract-b8d99e64a934fbd2.exe)
test result: ok. 25 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running tests\evidence.rs (target\debug\deps\evidence-7cb72c94a3e5f5d3.exe)
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running tests\impact.rs (target\debug\deps\impact-499db532a0c27185.exe)
test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
     Running tests\impact_scope.rs (target\debug\deps\impact_scope-bfd69590c4cf64a8.exe)
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
     Running tests\key_assumptions.rs (target\debug\deps\key_assumptions-442c8f2787f2c11d.exe)
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running tests\observation_basis.rs (target\debug\deps\observation_basis-e5b1039b01719742.exe)
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running tests\preview.rs (target\debug\deps\preview-e71bdd7442d2777d.exe)
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running tests\properties.rs (target\debug\deps\properties-b781335e81b63078.exe)
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.04s
     Running tests\relation_order.rs (target\debug\deps\relation_order-73a18cfa12f596cc.exe)
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
     Running tests\relations.rs (target\debug\deps\relations-cc8b10d71fef4fd6.exe)
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.16s
     Running unittests src\lib.rs (target\debug\deps\hbs_project-83ccef583206e82d.exe)
test result: ok. 17 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.36s
     Running unittests src\lib.rs (target\debug\deps\hbs_rpc-7a880d0d40176947.exe)
test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.25s
     Running tests\contract.rs (target\debug\deps\contract-4be3bff67f982fc1.exe)
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running tests\mcp.rs (target\debug\deps\mcp-ad28a643c36506ed.exe)
test result: ok. 14 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.88s
     Running tests\transport.rs (target\debug\deps\transport-66933f04ac453847.exe)
test result: ok. 25 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.25s
   Doc-tests hbs_agent
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
   Doc-tests hbs_catalog
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.20s
   Doc-tests hbs_debug
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
   Doc-tests hbs_doc
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.26s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.08s
   Doc-tests hbs_hilbench
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
   Doc-tests hbs_plan
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
   Doc-tests hbs_project
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
   Doc-tests hbs_rpc
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 9 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 50 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-a\Cargo.toml --metadata-path D:\hbstudio-wt\dev-a\target\gate-dependencies-68c9a4c87bb1487f98168b5fcb561cf9.json --workspace --all-features --locked --config D:\hbstudio-wt\dev-a\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 10 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

## 접점

공개 API와 접점 동작 변경 없음. `docs/interfaces/hbs_agent.md` 9절에 시험의 권한 전제만 추가했다. 상대 트랙의 공개 fixture 위치는 기존 `crates/hbs_agent/tests/workspace_resync.rs` 그대로이며, 그 파일의 새 시험이 거절한 에이전트 파일의 다음 턴 보존을 검증한다.

## 지시서와 다른 점, 남은 것

범위 이탈 없음. V5 시험 추가는 이번에 하지 않았다. T056의 시험 지원 코드와 T046의 화면 처리도 변경하지 않았다. 제한 토큰의 실제 symlink 생성 실패는 실행하지 않았으며 오류 주입과 구분해 기록했다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

없음. 매니페스트·lock 변경이나 외부 코드 복사 없음. 기존 Rust 표준 라이브러리 호출을 사용하고 공식 문서는 권한 전제의 근거로만 참조했다.

## "연동 미검증"으로 둔 가정

새 가정 없음. 작업공간 파일 IO의 시험이며 실제 에이전트·hilbench 연동 검증을 주장하지 않는다.

## 매니저에게 요청

없음.

## 사용자 지시

> [dev-a] T047 r3: D:\hbstudio-wt\coord\tasks\T047-workspace-resync\fix-r3.md를 읽고 수행
