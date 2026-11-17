# T047 r2 보고
- Instruction-Rev: 10
- task: T047-workspace-resync | round: 2 | status: done
- branch: task/T047-workspace-resync | commit: d738b9c1541bfe1067705036832dcc281509fb54 | gate: PASS

## 변경 요약

`Workspace::resync(&mut self, Vec<Attachment>) -> Result<Resync, WorkspaceError>`를 추가했다. 대화의 루트/소유 표시를 유지하면서 이번 턴의 첨부를 원문 바이트로 다시 만들고, 이번에 빠진 이전 이름을 처리한다. 문서별 결과와 이전 이름 제거 결과를 따로 반환한다.

기존 객체에는 데이터/속성을 쓰지 않는다. root handle 아래에서 항목의 종류/정체성을 확인하고 같은 객체를 고정한 handle로 그 이름만 제거한 뒤 `FILE_CREATE`로 새 파일을 만든다. 사이에 다른 항목이 들어오면 거절한다. 기존 일반 폴더와 새 이름을 점유한 일반 파일은 보존한다. 실패한 문서는 새 기준본을 등록하지 않는다.

r2 결정 12의 **새 파일에 대한 외부 별칭 사후 생성은 보장 밖**이라는 경계를 문서에 명시했다. r1 조사 시험도 이름/주석을 그 의미에 맞췄다. 결정 13의 **앞 턴 파일에 이미 붙어 있는 외부 hardlink는 다음 턴에서 보존**하는 시험을 추가했다. r1의 ACP 설정 번호 수정은 그대로다.

## 수용 기준별 근거

아래 시험은 `crates/hbs_agent/src/filesystem/resync_tests.rs`에 있고, 경로를 따로 쓴 것은 예외다. 기존 시험의 기대값을 바꾸지 않았다.

| 기준 | 근거 |
|---|---|
| 1 | `resync_exact_bytes_revision_add_remove_rename_and_extras`: 미저장 편집, BOM, CRLF/LF 혼합, 끝 줄바꿈 없음, 한글/공백/BMP 밖 이름. 새 revision의 Unchanged/Proposal, 적용/undo와 원문 비교. |
| 2 | 같은 시험의 추가/제거/이름 변경. `resync_retiring_each_slot_type_preserves_targets_and_folder_contents`의 이미 없는 이전 이름 처리. |
| 3 | `resync_validation_and_ownership_fail_before_any_mutation`: 경로 탈출, 예약 이름, 표시 이름, 대소문자/Unicode 겹침, ID 중복. 기존 파일과 상태가 그대로임을 확인. 기존 `validate_attachments`를 그대로 호출. |
| 4 | 같은 시험의 표시 없음/변조/링크, junction 루트, 같은 경로의 교체 루트+복사된 표시. `resync_transient_ancestor_junction_is_rejected_without_mutations`의 조상 전환/원복. |
| 5 | `resync_exact_bytes_revision_add_remove_rename_and_extras`: 다른 파일·폴더·링크의 전후 목록과 바이트, 소유 표시 바이트가 동일. 외부 sentinel도 동일. |
| 6~9 | `resync_slot_types_keep_external_bytes_and_reject_owned_content`: 기존 외부 파일과의 hardlink, symlink, junction, 일반 폴더, 새 이름의 일반 파일/hardlink/링크를 각각 대조. |
| 10 | `resync_retiring_each_slot_type_preserves_targets_and_folder_contents`: 일반 파일/hardlink/symlink/junction/폴더/없음. 폴더 자식 보존과 링크 대상 보존. |
| 11 | `resync_check_use_swaps_are_rejected_without_touching_outside`: 종류 확인 뒤, 이전 이름 삭제 전, 삭제 후 새 생성 직전에 hardlink/junction/폴더를 각각 삽입(3×3). 정확한 경로/원인, 외부 sentinel, 남겨야 하는 대체 항목 확인. `resync_pinned_names_cannot_be_replaced_during_use`, `resync_junction_cleared_after_pinning_is_reported_and_preserved`로 고정 뒤 간격도 확인. 아래 변이 K1~K3에서 실패를 확인. |
| 12 | `resync_ancestors_allow_same_and_other_process_file_operations`: T033의 조상별 생성/삭제/rename/옮겨 넣기 매트릭스를 같은 프로세스와 시험 자식 프로세스에서 실행. 소유 확인 뒤와 새 파일 생성 뒤 각각 실행. 자식은 시험 쪽 10초 상한/실제 진입 표식/회수 확인이 있다. |
| 13 | `resync_retire_links_folders_and_failed_baseline_recovery`: 읽기 전용 배타 handle 때문에 OS 32가 문서별 원인으로 반환되고 기존 바이트는 유지. 현재 PowerShell 맥락에서 확인. Enabled 맥락은 아래 제한 참조. |
| 14 | 같은 시험과 `resync_write_failure_excludes_failed_baseline_and_continues_other_documents`: 실제 byte-range lock으로 쓰기 OS 33을 만들고 실패한 문서는 collect 비교 대상에서 빠지며, 다른 성공은 새 기준으로 수집. 명시적인 후속 호출로 부분 파일 복구. 공개 fixture도 부분 실패 상태 검증. |
| 15 | `resync_small_arbitrary_names_and_entry_combinations_never_panic`: 80개의 작은 결정적 임의 이름/내용과 파일·폴더·링크·빈 자리 조합. 외부 sentinel 유지. |
| 16 | 기존 `workspace_contract` 14개, `workspace_safety` 13개, 기존 단위 시험이 기대값 변경 없이 통과. 재사용을 위해 기존 시험 helper 둘의 가시성만 `pub(super)`로 바꿨다. |
| 17 | 전체 gate PASS. 모든 Cargo.toml/Cargo.lock 변경 없음. |
| 18 | 접점 문서 2절 표면/순서, 8절 보장 밖, 10절 결과/종류/상태/경쟁/Windows 근거. ACP는 r1의 설정 2~5 한 문장 외 변경 없음. |
| 19 (r2) | 8절의 외부 별칭 조건·결과·이유·공식 문서와 이 PC 관측 구분. `excluded_new_outward_alias_can_share_future_writes_on_this_windows_host`는 보장 밖인 현상 기록. |
| 20 (r2) | `resync_prior_turn_outward_alias_keeps_previous_bytes`: 앞 턴 파일의 외부 이름은 이전 바이트 유지, 내부 자리는 새 원문 일반 파일이며 그 뒤 내부 편집도 외부 이름에 전파되지 않음. |

공개 표면 fixture: `crates/hbs_agent/tests/workspace_resync.rs::coordinator_fixture_keeps_one_root_and_collects_only_successful_current_baselines`. T046이 쓸 입력과 결과 읽기의 컴파일되는 예다.

## 설계 결정과 이유

### 공개 결과와 자리별 처리

- 전체 검증/소유 오류: `Err(WorkspaceError)`. 쓰거나 지우지 않고 `Workspace` 값과 기존 기준본을 유지한다.
- `Resync.documents`: 이번 첨부 입력 순서의 `ResyncedDocument { id, name, base_revision, result }`.
- `Resync.retired`: 이번 이름 집합에 없는 기존 관리 이름의 `RetiredAttachment { id, name, result }`. 이미 없는 이름도 성공이다.
- 각 `result`는 `Result<(), ResyncError>`이며 실패에는 `path`와 `ResyncErrorKind`가 있다. 원인은 `Directory`, `Occupied`, `Changed`, `Other`, `Workspace(WorkspaceErrorKind)`이고 IO의 종류·OS 번호·원문을 보존한다.
- 기존 관리 자리의 일반 파일/hardlink: 이름만 제거하고 새 파일 생성. 새 이름의 일반 파일/hardlink: `Occupied`로 보존. 링크는 대상에 들어가지 않고 이름만 제거한다. 일반 폴더는 `Directory`로 보존한다. 이번에 빠진 이전 이름도 같은 삭제/폴더 보존 규칙이다.
- 이름 대응은 기존 Windows ordinal 대소문자 비교다. 입력 안의 중복 검사는 prepare와 같다. 같은 이름을 이번에 다른 ID가 쓰면 이번 첨부 결과만 있고 별도 이전 이름 제거 결과는 없다.

### 확인과 조작 사이

1. 기존 부모 handle 기준 조상/루트 열기와 소유 표시 검증을 재사용한다. resync만 루트 WRITE 공유를 허용한다. DELETE 공유는 여전히 없고 검증한 표시 handle을 유지한다. 기존 prepare/collect/cleanup의 공유 조건과 동작은 그대로다.
2. 최초 항목 조회는 속성 전용 handle로 한다. 기존 내용은 읽지 않는다. 이 참조를 유지한 채 두 번째 handle을 열어 ID/종류를 비교하므로 삭제된 객체의 ID 재사용으로 다른 객체를 같은 것으로 승인하지 않는다.
3. 두 번째 handle은 READ_DATA(폴더는 LIST_DIRECTORY 같은 비트), READ_ATTRIBUTES, DELETE를 요청하고 WRITE·DELETE 공유를 거절한다. backup intent가 없다. 데이터 읽기 권한은 공유 고정을 위한 것이며 내용 읽기는 하지 않는다.
4. 고정한 handle의 종류를 재확인한 뒤 그 handle에 FileDispositionInfo를 적용한다. readonly/ACL을 변경하지 않는다. 닫은 뒤 이름이 남아 있으면 오류를 보고하며 재시도하지 않는다.
5. 새 파일은 root handle 아래 FILE_CREATE로 만들고 원문 쓰기/동기화/종류 확인까지 그 handle을 유지한다. 기존 파일을 열어 쓰는 분기가 없다. 파일 사이의 원자성, 성공 뒤 에이전트의 변경은 보장하지 않는다.

조상 폴더 내부의 다른 항목은 계속 만들고 지우고 옮길 수 있다. 현재 고정된 파일 자체의 rename/delete나 일반 쓰기는 막힐 수 있다. root WRITE 공유를 허용해 내부 바꿔치기가 실제로 발생하는 시험에서도 정체성 검사/handle 삭제/새 생성 경로가 안전성을 담당하도록 했다.

### Windows API와 근거

제품에서 추가한 API는 `SetFileInformationByHandle` 하나다. 직접 선언했고 `FileDispositionInfo`(4)와 단일 BOOLEAN 필드의 FILE_DISPOSITION_INFO를 전달한다. unsafe 바로 위에 handle 수명, DELETE 권한, 버퍼 배치/크기, 동기 호출의 전제를 적었다.

- [SetFileInformationByHandle](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-setfileinformationbyhandle)
- [FILE_DISPOSITION_INFO](https://learn.microsoft.com/en-us/windows/win32/api/winbase/ns-winbase-file_disposition_info)
- [MS-FSA 2.1.5.15.3](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-fsa/386d9ec5-e0f6-4853-b175-c05be01419e0): 열린 Link에 삭제를 표시하며 readonly/비어 있지 않은 디렉터리의 실패를 정의.
- [MS-FSA 2.1.5.5](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-fsa/d142c93a-72bc-4b05-9d96-8e00371c3308): handle 닫기와 Link 제거.

기존 NtOpenFile/NtCreateFile/GetFileInformationByHandleEx를 재사용한다. 각 공식 링크와 선언은 기존 소스 및 접점 문서 10.3에 있다. 파일 원문 IO는 표준 라이브러리다. 시험에만 WaitForSingleObject의 10초 상한을 추가했고 unsafe 전제/공식 링크를 적었다. 쓰기 실패는 표준 `File::try_lock`이 제공하는 실제 Windows byte-range lock으로 만들었다.

### 실패 뒤의 Workspace 상태

검증/소유 오류가 아닌 문서별 처리에 들어간 호출이 끝나면 **이번 성공 문서만** 수집 기준이 된다. 실패한 문서와 제거 대상은 `collect.documents`에서 빠지고 남은 항목은 기존 extras 규칙으로 보인다. 실패한 바이트를 기준으로 제안을 만들지 않는다.

비교 기준과 소유 이름 이력은 분리했다. 제거하지 못한 이전 이름, 이전부터 관리하던 이름, 새 파일 생성은 성공했지만 쓰기가 실패한 이름은 이력에 남는다. 다음 명시적인 resync에서 복구/제거할 수 있지만 그 전에 자동 재시도하지 않는다. 새 이름의 기존 일반 파일을 Occupied로 거절한 경우에는 이력에 넣지 않는다. 입력 수와 관리 이름 수에 비례한 결과/이력만 보관하며 작업공간 전체를 읽거나 열거하지 않는다.

### 결정 12·13과 남는 위험

새로 만든 첨부에 에이전트가 밖에서 새 hardlink 이름을 붙이는 것은 차단/탐지하지 않는다. 외부에 이미 존재하던 파일을 덮는 상황과 다르며, 에이전트가 받은 바이트를 복사하는 것과 같다는 결정 12를 따른다. 그 별칭이 다음 호출 전에 존재하면 결정 13의 기존 외부 파일이므로 바이트를 보존한다.

공식 [CreateHardLinkW](https://learn.microsoft.com/en-us/windows/win32/api/winbase/nf-winbase-createhardlinkw)의 같은 파일 데이터/공유 조건 설명과, 이 PC에서 share_mode(0)에서도 별칭 생성이 성공한 관측을 분리해 문서에 적었다. 후자는 모든 환경의 Windows 보장으로 쓰지 않았다. 표시 위조, 관리자 고정 우회, 이후 에이전트 변경, 모든 파일시스템/ACL 조합은 보장하지 않는다. unsupported 기능은 IO 오류로 끝내며 fallback이 없다.

### 수용 기준 11: 변이 확인

각 변이는 한 번에 하나만 적용하고 원본을 finally에서 복원했다. 이후 최종 gate는 변이가 없는 코드로 실행했다.

| 변이 | 실행과 실패 |
|---|---|
| K1: 최초/고정 handle의 file ID 비교를 무효화(종류 비교는 유지) | `cargo test -p hbs_agent --lib resync_check_use_swaps -- --nocapture`: slot_checked/hardlink 바꿔치기가 `Ok(())`가 되어 실패. 정체성 확인이 빠지면 원인 없이 다른 항목을 처리함을 잡는다. |
| K2: 새 생성의 FILE_CREATE 값을 FILE_OPEN_IF로 변경 | 같은 시험: before_create/hardlink에서 외부 sentinel이 `# current...`로 바뀌어 바이트 동일 단정 실패. 기존 파일을 여는 생성 방식이 외부 쓰기를 만드는 것을 잡는다. |
| K3: 고정 뒤 삭제 직전 종류 재확인 제거 | `cargo test -p hbs_agent --lib resync_junction_cleared -- --nocapture`: junction을 일반 폴더로 되돌렸는데 성공을 반환하여 실패. |

로컬 출력은 `target/t047-r2-mutant-k1.log`, `-k2.log`, `-k3.log`다. 실제 사용자 파일/장비에는 접근하지 않았다. 변이로 실패한 시험 트리는 확인한 이름만 지우고 빈 폴더를 제거했으며, 링크 대상도 시험이 만든 target 하위에만 있었다.

### 실행 맥락과 폴더 확인

- PowerShell 도구에서 직접 gate/시험을 실행했다. `ops/env.ps1`: Rust 1.98.1 MSVC 확인.
- High Mandatory Level (`S-1-16-12288`), SeBackupPrivilege Disabled, SeRestorePrivilege Disabled.
- Enabled 맥락은 이 세션에서 실행하지 않았다. 권한을 켜거나 상승하거나 Git Bash를 경유하지 않았다. 지시서가 정한 리뷰어의 두 실행 맥락 검증이 남는다. r2 결정 14에 따라 무결성 수준별 조사는 하지 않았다.
- 신규 시험은 독점 create_dir로 이름을 확보하고 충돌하는 기존 트리는 읽거나 재사용하지 않는다. 성공 시 자기 항목을 정리한다. 자식은 실제 진입 표식을 확인하고 10초 기다림 상한 및 강제 종료 뒤 회수 상한을 둔다. sleep/확률 경쟁은 없다.
- 실패한 개발/변이 시험 폴더 4개를 확인 후 정리했다. 최종 `target/t047-*` 디렉터리는 r1의 로컬 초안 `t047-draft`만 남는다. 신규 시험 폴더와 링크의 잔여는 없다. 실행 로그와 초안은 커밋하지 않는 target 아래에만 있다.

## gate 출력

실행 명령과 최종 결과:

```powershell
. .\ops\env.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T047-workspace-resync\brief.md
```

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 9 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 50 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-a\Cargo.toml --metadata-path D:\hbstudio-wt\dev-a\target\gate-dependencies-084156954d68403d9d50e08b707c4e02.json --workspace --all-features --locked --config D:\hbstudio-wt\dev-a\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 10 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

첫 gate의 실패 출력이다. resync 루트의 WRITE 공유가 닫혀 실제 바꿔치기 주입이 OS 32로 실패했다. 위에서 설명한 resync 전용 루트 공유 조건으로 수정한 뒤 최종 gate가 통과했다. 기존 prepare/collect/cleanup 조건과 시험 기대값은 바꾸지 않았다.

```text
failures:

---- filesystem::resync_tests::resync_check_use_swaps_are_rejected_without_touching_outside stdout ----

thread 'filesystem::resync_tests::resync_check_use_swaps_are_rejected_without_touching_outside' (46332) panicked at crates\hbs_agent\src\filesystem\resync_tests.rs:542:67:
called `Result::unwrap()` on an `Err` value: Os { code: 32, kind: Uncategorized, message: "다른 프로세스가 파일을 사용 중이기 때문에 프로세스가 액세스 할 수 없습니다." }
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    filesystem::resync_tests::resync_check_use_swaps_are_rejected_without_touching_outside

test result: FAILED. 37 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.74s

error: test failed, to rerun pass `-p hbs_agent --lib`
[gate] FAIL [tests]: cargo failed (exit 101)
```

## 접점

기존 접점에 `resync`와 결과/원인 타입만 더했다. `prepare`, `collect`, `Proposal` 반영, `cleanup`의 공개 표면/동작은 변경하지 않았다. prepare에서 관리 이름 이력을 초기화하며 resync가 이후 수집 대상만 갱신한다.

설명은 `docs/interfaces/hbs_agent.md` 2·8·10절. 다른 트랙이 쓸 컴파일되는 fixture는 `crates/hbs_agent/tests/workspace_resync.rs`이고 입력은 기존 공개 `fixtures::BASE`/`TARGET`을 재사용한다.

## 지시서와 다른 점, 남은 것

범위 이탈 없음. r1 조사 시험은 결정 15에 따라 보장 밖의 이 PC 관측으로 이름/주석을 수정해 유지했다. 기존 T033 시험의 기대값 변경은 없고 helper 두 개의 테스트 내부 가시성만 넓혔다. Enabled 실행의 hbs_agent 검증은 지시서대로 리뷰어가 수행해야 한다. 실제 에이전트/GUI/장비/hilbench는 실행하지 않았다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

없음. Cargo.toml/Cargo.lock 변경 없음. 외부 코드 복사 없음. 직접 작성한 Rust/FFI와 저장소의 기존 T033 helper를 재사용했다. API 계약의 공식 문서 링크는 소스/접점 문서/위 절에 있다.

## "연동 미검증"으로 둔 가정

hilbench 관련 가정 추가 없음. 이번 검증은 작업공간 IO 계약이며 실제 에이전트나 hilbench 연동 완료를 주장하지 않는다.

## 매니저에게 요청

추가 결정/접점/의존성 요청 없음. 리뷰 시 기존 지시서 수용 기준 13대로 백업·복원 권한 Enabled 맥락의 hbs_agent 시험을 확인해 달라.

## 사용자 지시

> [dev-a] T047 r2: D:\hbstudio-wt\coord\tasks\T047-workspace-resync\fix-r2.md를 읽고 수행