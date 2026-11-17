# T047 r1 보고
- Instruction-Rev: 10
- task: T047-workspace-resync | round: 1 | status: blocked
- branch: task/T047-workspace-resync | commit: 84346d0f40033121cdced32a034218120b031356 | gate: PASS

## 변경 요약

작업공간 다시 맞추기는 구현 완료하지 않았다. 안전성 설계 중 발견한 **새 첨부 파일에 대한 외부 hardlink 별칭의 사후 생성**이 결정 1·2의 보장 범위에 포함되는지 확정이 필요하다. 이 보고는 중간 보고이며 gate 결과를 T047 수용 기준 충족으로 해석하면 안 된다.

커밋에는 다음만 남겼다.

- `crates/hbs_agent/src/filesystem/resync_probe_tests.rs`: 새 파일의 handle을 유지한 채 바깥 형제 폴더에 hardlink를 만든 다음, 원래 handle로 쓴 바이트가 그 별칭에서도 보이는 것을 재현한다. 기존 handle 상대 `FILE_CREATE`와 `OpenOptions::share_mode(0)` 두 경우다. 시험 이름과 주석에 resync의 구현/수용 시험이 아닌 조사 시험이라고 명시했다.
- `crates/hbs_agent/src/filesystem.rs`: 그 Windows 전용 시험 모듈 등록만 추가했다.
- `docs/interfaces/hbs_agent.md`: 허용된 ACP 문장 안의 `설정 2~4 해석`을 `설정 2~5 해석`으로 고쳤다. 그 밖의 ACP 문장과 확정된 작업공간 동작은 바뀌지 않았다.

새 제품 API, 삭제 API, 설정, 환경 변수, 의존성은 추가하지 않았다. 작성 중이던 resync 구현과 시험은 최종 제품 트리에서 제거하고 로컬 `target/t047-draft/`에만 보관했다. 이 초안은 검증/승인된 접점이 아니다.

## 수용 기준별 근거

| 기준 | 상태와 근거 |
|---|---|
| 1~10 | 미완료. 구현안은 보류했다. 원문·revision·추가/제거/이름 변경·검증·종류별 처리의 제품 표면을 이번 커밋에 넣지 않았다. |
| 11 | 미완료. 아래 조사 시험이 새로 찾은 create→write 사이의 경쟁을 sleep 없이 재현한다. 지시서가 열거한 세 종류 × 쓰기 전/삭제 전의 최종 회귀 시험과 변이 검증은 완료하지 않았다. |
| 12 | 미완료. resync 조상 비간섭 시험은 최종 커밋에 없다. 기존 T033 시험은 그대로 통과한다. |
| 13 | 미완료. 현재 맥락은 High integrity, SeBackupPrivilege Disabled, SeRestorePrivilege Disabled다. 권한 상승이나 권한 켜기를 시도하지 않았다. Enabled 맥락과 Medium integrity 맥락은 확인하지 않았다. |
| 14~15 | 미완료. 실패한 문서의 새 상태 계약과 작은 임의 입력 시험은 최종 제품 표면에 없다. |
| 16 | 기존 `workspace_contract` 14개, `workspace_safety` 13개, 기존 단위 시험의 기대값과 구현을 변경하지 않았다. 최종 gate 결과 참조. |
| 17 | 매니페스트/lock 변경 없음. 최종 gate 결과 참조. |
| 18 | ACP 설정 번호 한 문장만 완료. resync 표면/호출 순서/상태 설명은 보장 범위 결정 뒤 구현과 함께 추가해야 한다. |

## 설계 결정과 이유

### 검토한 방법과 관찰

검토한 방법은 기존 파일에 직접 쓰지 않는 것이다. 확인한 항목의 file ID를 유지한 상태에서 삭제용 handle로 다시 열어 정체성을 비교하고, 같은 handle로 내부 이름만 지운 뒤, 기존 `NtCreateFile(FILE_CREATE)`로 새 일반 파일을 만들어 표준 라이브러리로 원문을 쓰는 형태였다. 새 이름이 중간에 선점되면 실패시키고 재시도하지 않는 설계였다.

기존 외부 파일에 대한 **안쪽 hardlink**를 제거하고 새 파일을 만드는 것은 이 설계로 다룰 수 있지만, 다음 추가 상황은 다른 문제다.

1. 모듈이 작업공간 안의 새 첨부 파일을 생성하고 그 handle을 계속 유지한다. 아직 문서 바이트는 쓰지 않았다.
2. 시험 코드가 그 새 파일에 대한 새 hardlink를 작업공간 밖의 형제 시험 폴더에 만든다.
3. 모듈 쪽 handle로 바이트를 쓴다.
4. handle을 닫고 외부 별칭으로 읽으면 그 바이트가 나온다.

현재 PC에서 2가 성공했다. 기존 생성 helper(READ 공유)뿐 아니라 모든 공유를 금지한 `share_mode(0)`에서도 성공했다. 원래 파일의 rename/delete는 실패하므로, 이름 고정이 전부 풀린 상황과도 구별된다. 조사 시험은 이 순서를 한 스레드 안의 정해진 간격에서 실행하며 확률·sleep·실제 에이전트·자식 프로세스에 기대지 않는다. 모든 파일/링크 대상은 자기 worktree의 새로 확보한 `target` 시험 트리 안이다.

이는 **외부 경로에 새 별칭을 만드는 시험**이다. 지시서 AC6/11의 기존 외부 sentinel을 가리키는 안쪽 hardlink 치환과 동일하다고 주장하지 않는다. 결정 1은 작업공간 안의 변경을 말하고 결정 2는 외부 쓰기를 금지한다. 이 외향 별칭 생성까지 요구에 포함하는지, 또는 명시적인 범위 밖으로 둘지는 영향 범위가 큰 계약 결정이므로 임의로 좁혀 구현 완료 처리하지 않았다. 현재 실행의 무결성이 High인 점도 아래 제한에 포함한다.

### 공식 근거와 관측의 구별

- [CreateHardLinkW](https://learn.microsoft.com/en-us/windows/win32/api/winbase/nf-winbase-createhardlinkw)의 Remarks는 hardlink가 같은 파일에 대한 디렉터리 항목이고 파일 변경과 공유 조건을 함께 적용받는다고 설명한다. 이 문서를 새 별칭 생성 자체의 금지 보장으로 사용하지 않았다.
- `share_mode(0)` 중 별칭 생성 성공은 **이 PC의 관측**이다. 모든 Windows/파일시스템/ACL/무결성 수준에 대해 일반화하지 않는다.
- 새 제품 Windows API 호출은 없다. 작성 중 사용했던 `SetFileInformationByHandle(FileDispositionInfo)` 선언과 모든 제품 변경은 최종 트리에서 제거했다.
- 기존 함수가 현재 요구를 전부 보장한다고 주장하지 않는다. 새 링크의 사후 생성 가능성은 쓰기 직전 링크 수를 다시 검사하는 것만으로 해결됐다고 볼 수도 없다. 검사와 쓰기 사이에 같은 간격이 다시 남기 때문이다. 이것은 설계 분석이며 별도의 전체 대안 불가능성 증명은 아니다.

### 자리별 처리/결과/실패 상태

최종 커밋에 새 조작을 넣지 않았으므로 확정된 새 결과 목록이나 실패 상태는 없다. 초안에서는 다음을 검토했으나 공개 계약으로 제안 완료한 것이 아니다.

- 기존 첨부 일반 파일/hardlink/링크: 같은 객체인지 확인한 handle로 그 이름만 제거하고 새 파일 생성.
- 새 첨부 자리의 일반 파일: `Occupied`로 거절. 폴더: `Directory`로 거절. 바뀐 객체: `Changed`. IO 실패: 경로, 원래 종류·OS 번호·원문.
- 앞 턴에만 있는 이름: 일반 파일/링크 이름만 제거하고 폴더는 남김.
- 성공한 문서만 새 기준 revision으로 수집 대상에 등록. 실패 문서는 그 호출의 결과에 원인을 남기고 다음 `collect`의 비교 대상에서 제외. 성공적으로 제거하지 못한 기존 소유 이름은 명시적인 다음 호출에서 다시 처리할 수 있게 따로 보관.

이 상태 설계까지 승인/구현된 것으로 T046에서 사용하면 안 된다.

### 수용 기준 11의 변이 확인

요구된 최종 변이 확인은 완료하지 않았다. 작성 중 시험의 `hard_link(...).is_err()` 단정이 먼저 실패하여 handle 공유가 별칭 생성을 막는다는 전제가 깨졌다. 공유를 0으로 임시 변경한 뒤 같은 시험을 다시 돌려도 그 단정이 실패했다. 임시 변경은 복구했다. 최종 조사 시험은 잘못된 전제를 성공 조건으로 만들지 않고 관측한 별칭 생성과 후속 쓰기 공유를 명시적으로 단정한다.

### 실행 맥락과 시험 폴더

- PowerShell 도구에서 직접 실행했다. `ops/env.ps1` 확인: Rust 1.98.1 MSVC.
- `whoami /groups /fo csv`: High Mandatory Level, `S-1-16-12288`.
- `whoami /priv /fo csv`: SeBackupPrivilege Disabled, SeRestorePrivilege Disabled.
- 관리자 기능/백업 의도/권한 변경을 사용하지 않았지만, Medium integrity의 별도 프로세스에서도 같은지 확인한 것은 아니다. 수용 기준 18의 관리자 프로세스 제외 범위와 섞어 일반화하지 않는다.
- 최종 조사 시험은 성공하면 자기 파일과 두 폴더를 이름별로 정리한다. 이름 충돌 때 기존 트리를 읽거나 재사용하지 않고 다른 이름을 독점 생성한다(TS-12).
- 개발 중 실패한 T047 시험 트리 5개는 링크 이름을 먼저 명시적으로 제거하고 알려진 파일과 빈 폴더만 제거했다. 최종 확인에서 `target/t047-*` 폴더는 로컬 초안 `t047-draft` 하나뿐이었다. 최종 probe가 남긴 시험 폴더는 없다.
- 로컬 기록: `target/t047-gate-first.log`, `target/t047-exclusive-probe.log`, `target/t047-gate-final.log`. 커밋 대상이 아니다.

## gate 출력

최종 gate의 마지막 요약부(원문):

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 9 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 50 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-a\Cargo.toml --metadata-path D:\hbstudio-wt\dev-a\target\gate-dependencies-2bc8354363d842f38cd35434988ab3c3.json --workspace --all-features --locked --config D:\hbstudio-wt\dev-a\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 3 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)

```

최초 구현안 gate의 실패 부분(원문):

```text
failures:

---- filesystem::resync_tests::resync_check_use_swaps_are_rejected_without_touching_outside stdout ----

thread 'filesystem::resync_tests::resync_check_use_swaps_are_rejected_without_touching_outside' (75804) panicked at crates\hbs_agent\src\filesystem\resync_tests.rs:368:85:
called `Result::unwrap()` on an `Err` value: Os { code: 32, kind: Uncategorized, message: "다른 프로세스가 파일을 사용 중이기 때문에 프로세스가 액세스 할 수 없습니다." }
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

---- filesystem::resync_tests::resync_pinned_names_cannot_be_replaced_or_hardlinked_during_use stdout ----

thread 'filesystem::resync_tests::resync_pinned_names_cannot_be_replaced_or_hardlinked_during_use' (52956) panicked at crates\hbs_agent\src\filesystem\resync_tests.rs:432:17:
assertion failed: fs::hard_link(path, root.parent().unwrap().join("outside-alias")).is_err()

---- filesystem::resync_tests::resync_exact_bytes_revision_add_remove_rename_and_extras stdout ----

thread 'filesystem::resync_tests::resync_exact_bytes_revision_add_remove_rename_and_extras' (68600) panicked at crates\hbs_agent\src\filesystem\resync_tests.rs:143:5:
assertion `left == right` failed
  left: [35, 32, 236, 131, 136, 32, 234, 176, 146, 13, 10, 35, 32, 109, 105, 120, 101, 100, 10, 35, 32, 110, 111, 32, 110, 101, 119, 108, 105, 110, 101]
 right: [35, 32, 110, 101, 120, 116, 32, 97, 103, 101, 110, 116, 32, 114, 101, 115, 117, 108, 116, 10]


failures:
    filesystem::resync_tests::resync_check_use_swaps_are_rejected_without_touching_outside
    filesystem::resync_tests::resync_exact_bytes_revision_add_remove_rename_and_extras
    filesystem::resync_tests::resync_pinned_names_cannot_be_replaced_or_hardlinked_during_use

test result: FAILED. 28 passed; 3 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.97s

error: test failed, to rerun pass `-p hbs_agent --lib`
[gate] FAIL [tests]: cargo failed (exit 101)

```

최종 gate PASS는 위 조사 시험과 기존 기능의 회귀 검증 결과다. T047 기능 완료/PASS 판정이 아니다. 최초 구현안의 gate는 새 시험 3개 실패로 끝났고, 이름을 지운 뒤 열린 참조 때문에 새 이름을 만들지 못한 fixture 오류, BOM 변경을 포함한 여러 diff 구간 중 하나만 적용한 fixture 오류, 이 보고의 hardlink 전제 실패가 있었다. 해당 구현안과 시험은 최종 트리에서 제거했다.

## 접점

새 접점 없음. `prepare`, `collect`, 반영, `cleanup`의 공개 표면과 동작을 그대로 유지했다. 상대 트랙이 호출할 resync API/fixture는 아직 없다.

## 지시서와 다른 점, 남은 것

기능 구현 대신 조사 시험과 ACP 설정 번호 수정만 중간 커밋했다. AGENTS.md 7절의 "막히면 중간 커밋을 하고, 보고서에 status: blocked와 질문을 적고, 턴을 끝낸다"에 따른다. 다시 맞추기 전체 구현·접점 문서·수용 기준 시험·변이 검증·두 실행 맥락 검증이 남았다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

없음. `Cargo.toml`/`Cargo.lock` 변경 없음. 외부 코드 복사 없음. 표준 라이브러리와 기존 내부 helper를 쓰는 직접 작성 시험이다. Windows 의미의 공식 근거 링크는 위에 적었다.

## "연동 미검증"으로 둔 가정

hilbench 가정 추가 없음. 실제 에이전트/장비/hilbench를 실행하지 않았다. Windows 보장 범위 질문을 hilbench 가정 계약으로 넘기지 않는다.

## 매니저에게 요청

결정 1·2의 범위를 확정해 주기 바란다.

1. **모듈이 새 첨부 파일을 생성한 뒤 쓰는 동안, 에이전트가 작업공간 밖에 그 파일의 새 hardlink 별칭을 만드는 경우까지** 외부 쓰기 금지 보장에 포함하는가? 이번 조사 시험은 바로 이 경우이며 기존 바깥 sentinel로의 안쪽 hardlink 치환과 구분된다.
2. 포함한다면, 현재의 "붙인 자리 이외에는 쓰지 않는다" 및 Windows API 범위 안에서 안전성을 입증할 수 있는 다음 설계 조사가 필요하다. 나는 현재 방법으로 이를 보장하지 못했다. 포함하지 않는다면 그 제외를 지시서/접점에 명시할 수 있는지 결정해 달라. 범위를 자의적으로 좁히거나 모든 대안이 불가능하다고 주장하지 않았다.
3. 필요하다면 리뷰어가 Medium integrity의 다른 프로세스에서도 이 현상이 재현되는지 확인해 주기 바란다. 현재 보고의 High/Disabled 관측만으로 관리자 고정 우회 제외에 해당한다고도, 해당하지 않는다고도 단정하지 않았다.

## 사용자 지시

> [dev-a] T047 r1: D:\hbstudio-wt\coord\tasks\T047-workspace-resync\brief.md를 읽고 수행