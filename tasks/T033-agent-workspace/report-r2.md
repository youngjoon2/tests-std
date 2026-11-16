# T033 r2 보고
- Instruction-Rev: 9
- task: T033-agent-workspace | round: 2 | status: blocked
- branch: task/T033-agent-workspace | commit: 9f402f26f6b59017d08602a0d8947bb30ccca14f | gate: PASS

## 변경 요약

- F1: 결과 파일과 소유 표시의 일반 파일 열기에서 `BACKUP_SEMANTICS`를 제거했다. 디렉터리를 열 때만 그 플래그를 쓴다. 기존 배타 결과 파일 시험의 기대를 OS 오류 32로 구체화하고, 배타 표시 파일·새 파일 metadata/삭제 시험을 추가했다.
- F3: 이름 길이가 같은 `workspace`와 `workspacx`에서 생성한 실제 표시의 길이는 같고 내용은 다름을 먼저 검증한 뒤 복사를 거절하게 시험을 바꿨다. 내용 비교를 제거한 변이로 gate가 해당 시험에서 실패하는 것을 확인하고 원복했다.
- F2는 미해결이다. 외부 rename을 허용하는 공유 모드 후보와 그 후보의 일시 junction 경쟁을 실제로 확인했다. 현 지시서의 표준 라이브러리 IO 제약 안에서 두 보장을 함께 만족하는 구현을 입증하지 못했다. r2 결정 2에 따라 안전 보장을 약화하는 후보를 제품에 반영하지 않고 중간 커밋으로 멈춘다.
- 접점 문서 7·8절에 일반 파일 잠금 처리, 현재 조상 고정이 외부·내부 작업을 막는 범위, 미검증 권한 조합을 명시했다. gate PASS는 현재 구현의 검사 통과이며 r2 전체 수용 완료를 의미하지 않는다.

## 수용 기준별 근거

| 대상 | 결과와 근거 |
|---|---|
| F1 / 기준 3 / r2 결정 1 | `unreadable_result_retains_io_error_kind_code_and_message`: read-only exclusive 결과 handle에서 Unreadable + OS 32 + 메시지. `exclusive_marker_lock_prevents_collection_and_deletion`: 같은 조건의 표시 handle에서 전체 collect/cleanup 거절, 첨부·표시 보존. |
| F2 / 기준 10·13 / r2 결정 2 | 미충족. 기존 조상 share READ 고정은 다른 항목의 rename을 막는다. 아래 탐침·선택지 참조. 준비·수집·정리 각각의 새 비간섭 회귀 시험은 해결 설계가 확정되지 않아 추가하지 않았다. |
| F3 / 기준 9 / TS-1 | `marker_copy_to_different_folder_is_not_ownership`: 두 표시 길이 동등·내용 상이, 복사 후 NotOwned, peer sentinel 보존. 내용 비교 제거 변이에서 이 시험만 실패했다. |
| 기준 4 / r2 결정 1의 주변 감사 | `exclusive_extra_file_lock_does_not_turn_metadata_into_content`: 배타 새 파일은 File/3바이트 metadata로 표시되며 제안이 되지 않는다. 삭제는 OS 32로 실패하고 표시를 남긴다. |
| 기준 9·10 기존 안전 동작 | junction, 표시 변조, 루트 교체, hardlink, 루트 삭제 잠금, 파일 잠금 시험을 그대로 통과했다. 기존 기대값을 완화하지 않았다. |
| 기준 1·2·5~8·11·12·14 | 기존 계약·안전 시험 그대로 통과. revision·원문·diff·한도·공개 API·의존성은 변경 없음. |
| 기준 13 | `docs/interfaces/hbs_agent.md` 7·8절에 구현과 미해결 제한을 일치시켰다. F2의 요구 동작 자체는 아직 미구현이다. |

## 설계 결정과 이유

### 실행 맥락과 F1

자기 프로세스 정보로 확인했다. 관리자 역할은 True, Mandatory Label은 High(S-1-16-12288)다. SeBackupPrivilege·SeRestorePrivilege는 Disabled였다. 권한을 올리거나 토큰을 바꾸지 않았다.

**수정 전 r1 트리에서도 이 세션의 gate는 PASS였다. 따라서 리뷰어의 F1 현상은 여기서 재현하지 못했다.** 리뷰어와 결과가 다른 원인은 추가로 확정하지 않았다. 수정 뒤에는 일반 파일에 백업 의도 자체를 주지 않으므로 해당 플래그로 공유 검사를 우회하는 경로를 제거한다. [CreateFile 공식 계약](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-createfilew)의 공유 충돌과 백업 플래그 설명을 근거로 삼았다. 일반 파일 내용 읽기의 모든 호출부는 `open_read(..., false)`이고 결과와 표시가 이 경로를 공유한다. 현재 관리자 맥락에서 실제 read-only 배타 handle 시험을 통과했다. 별도 일반 권한 세션을 만들거나 리뷰어 세션을 조작하지 않았다.

권한에 따라 갈릴 수 있는 다른 자리도 구분했다.

| 자리 | 확인한 동작과 남는 범위 |
|---|---|
| 첨부 자리 종류 판정 | `symlink_metadata`로 링크·폴더를 분류하며 내용 읽기 전에 반환한다. 기존 폴더·junction 시험 통과. metadata 조회 자체는 내용 잠금과 같은 보장이 아니다. |
| 새 항목 열거 | `read_dir`와 metadata만 사용한다. 배타 일반 파일에서도 이름·종류·크기가 보이는 시험을 추가했다. 내부 디렉터리를 고정하는 열기에는 BACKUP_SEMANTICS가 남으므로 모든 디렉터리 잠금·권한 조합의 동일성을 주장하지 않는다. |
| 표시 확인 | 결과와 같은 일반 파일 열기이며 백업 플래그 제거 대상이다. 배타 표시를 읽어 소유를 승인하거나 삭제를 시작하지 않는 시험을 추가했다. |
| 정리 | 배타 첨부/새 파일은 삭제 실패와 원인·남은 목록을 반환하고 표시를 남긴다. 기존 루트 삭제 잠금 시험도 통과했다. std의 디렉터리 열기에는 백업 플래그가 필요하며, 관리자인 다른 프로세스가 고정을 넘을 수 있는지와 모든 ACL 조합은 확인하지 못했다. |

### F2: 두 보장을 함께 유지하지 못한 지점

탐침은 자기 worktree의 `target` 아래 새로 만든 작은 가짜 트리에서만 실행했다. 창이나 다른 프로그램 상태를 읽지 않았으며 입력을 합성하지 않았다. 로컬 재현 스크립트는 `target/t033-r2-probe.ps1`이고 ASCII다. 제품에는 탐침이나 후보 공유 모드를 넣지 않았다.

동일 프로세스의 다른 handle로 조상 안에 파일을 옮기고 조상 자체의 이름을 바꿨다. 실제 결과는 다음과 같다. -2147024864는 Win32 32의 HRESULT다.

```text
access=80 share=1 child-move=OK parent-move=NOT PINNED
access=80 share=3 child-move=OK parent-move=NOT PINNED
access=a0 share=1 child-move=-2147024864 parent-move=-2147024864
access=a0 share=3 child-move=OK parent-move=-2147024864
access=81 share=1 child-move=-2147024864 parent-move=-2147024864
access=81 share=3 child-move=OK parent-move=-2147024864
transient-junction: all held entries ordinary; lexical root rename SUCCEEDED while supposed root pin held
```

`80`은 READ_ATTRIBUTES, `a0`은 TRAVERSE|READ_ATTRIBUTES, `81`은 LIST_DIRECTORY|READ_ATTRIBUTES다. 공유 1은 READ, 3은 READ|WRITE다. 속성 전용은 이름 고정에 실패하고, TRAVERSE로 바꾸는 것만으로는 조상 내부 rename 간섭이 사라지지 않았다.

공유 3의 경쟁은 sleep 없이 다음 순서로 재현했다.

1. `ancestor`를 READ|WRITE 공유·DELETE 공유 없음으로 고정한다. 아직 handle을 얻지 않은 내부 child/workspace를 비운다.
2. 비어 있는 ancestor를 가짜 outside 트리로 향하는 junction으로 제자리 변환한다.
3. lexical child/workspace를 열면 실제로는 outside의 일반 디렉터리 handle을 얻는다.
4. ancestor의 reparse를 제거하고 원래 lexical 경로에 새 child/workspace를 만든다. 모든 보유 handle의 대상은 일반 디렉터리다.
5. 보유한 workspace handle을 유지한 채 원래 lexical workspace 이름 변경이 성공한다. 즉 잘못된 대상을 고정했다. metadata를 마지막에 다시 확인하는 것만으로도 이 상태를 가를 수 없다.

안정된 체인에서는 자식 고정이 조상을 비울 수 없게 만들어 reparse 전환을 막을 수 있지만, 그 체인을 처음 획득하는 동안에는 아직 그 조건이 없다. [Windows reparse 제약](https://learn.microsoft.com/en-us/windows/win32/fileio/reparse-points)은 빈 디렉터리 조건을 설명한다. [FILE_RENAME_INFORMATION](https://learn.microsoft.com/en-us/windows-hardware/drivers/ddi/ntifs/ns-ntifs-_file_rename_information)은 열린 항목과 rename 공유 제약을 설명한다.

현재 구현을 유지하면 경로 고정과 맞바꾸어 외부 rename 간섭이 남는다. 공유 WRITE를 단순 허용하면 간섭은 줄지만 위 경쟁으로 경로 안전을 입증할 수 없다. 원문의 제약은 "파일 IO는 표준 라이브러리로 한다"이며 stable `MetadataExt::file_index`·`volume_serial_number`는 [공식 API 문서](https://doc.rust-lang.org/std/os/windows/fs/trait.MetadataExt.html)에서도 nightly 전용이다. nightly나 새 의존성을 도입하지 않았다. 표준 라이브러리로 가능한 모든 방법이 불가능하다고 증명한 것은 아니며, 탐색한 후보로 두 보장을 함께 만족하지 못했으므로 결정이 필요하다.

### 상태·한도·잔여 fixture

상태 여섯 개와 한도는 r1 그대로다: 변경 없음 / 변경 제안 / UTF-8 아님 / 없어짐 / 너무 큼 / 읽지 못함. 파일별 1 MiB, 잘못된 UTF-8 발췌 64바이트, 목록+오류 256개, 깊이 32다.

실제 junction·hardlink 시험을 수행할 수 있었고 기존 외부 sentinel은 보존됐다. 최종 정상 시험이 새 잔여 트리를 만들지는 않았다. F3 의도적 변이 실패가 남긴 `target/t033-safety` 트리 하나는 시험 흔적으로 남겼다. `t033-tests`, `t033-pin-*`, `t033-r2-probe-*`, `t033-r2-race-*` 잔여 트리는 0개다. gate 로그·ASCII 탐침·보고 초안은 target 아래 커밋하지 않는 생성물이다.

## gate 출력

지시서의 gate 명령만을 제품 검증 경로로 사용했다. baseline은 PASS였고, F3 내용 비교 제거 변이는 다음과 같이 실패했다. 이후 비교를 원복하고 최종 gate를 실행했다.

```text
---- marker_copy_to_different_folder_is_not_ownership stdout ----

thread 'marker_copy_to_different_folder_is_not_ownership' (29664) panicked at crates\hbs_agent\tests\workspace_safety.rs:112:35:
called `Result::unwrap_err()` on an `Ok` value: ()
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    marker_copy_to_different_folder_is_not_ownership

test result: FAILED. 12 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.05s

error: test failed, to rerun pass `-p hbs_agent --test workspace_safety`
[gate] FAIL [tests]: cargo failed (exit 101)
```

최종 출력(원문):

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 8 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 50 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-b\Cargo.toml --metadata-path D:\hbstudio-wt\dev-b\target\gate-dependencies-cbc6b4e689fb40b39894004fe1dd09ca.json --workspace --all-features --locked --config D:\hbstudio-wt\dev-b\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 8 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

## 접점

공개 타입·함수·fixture 변경 없음. 접점 9의 일반 파일 열기 동작을 보정하고 설명 문서 7·8절을 수정했다. 접점 1과 다른 모듈의 접점에는 변경이 없다.

## 지시서와 다른 점, 남은 것

F2와 r2 결정 2는 남아 있다. 결정 2의 명시적 중단 절차에 따라 status를 blocked로 보고한다. 코드에서 안전성과 외부 간섭 중 하나를 새로 택하는 변경은 하지 않았다. 기존 간섭은 계속 남아 있으며 이 커밋을 r2 완료로 승인해 달라는 요청이 아니다. 다른 프로세스 P2와 준비·수집·정리 각각의 비간섭 시험은 안전 설계가 정해진 뒤 필요하다.

F1 리뷰 현상은 현재 High 세션의 baseline에서도 재현되지 않았다. 파일 플래그 원인 제거와 현재 맥락에서의 시험은 완료했으나 리뷰어의 독립 재현 환경 검증을 대체하지 않는다. 변이 실패 이외에 최종 gate의 실패는 없다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

새 의존성, 매니페스트·lock 변경, 외부 코드 복사 없음. 제품 IO는 여전히 표준 라이브러리이며 기존 문자열 비교 FFI 외 새 제품 FFI도 없다. 공식 Microsoft·Rust 문서를 API 계약 근거로 읽었다. 로컬 탐침의 Win32 선언과 reparse 버퍼 조립은 직접 작성했고 제품에 넣지 않았다.

## "연동 미검증"으로 둔 가정

새 hilbench 가정 없음. 실제 에이전트·hilbench·장비를 실행하지 않았다. 디렉터리의 모든 권한 조합과 관리자 공격자가 고정을 넘는지는 확인하지 못했으며 접점 문서에 그 범위를 적었다.

## 매니저에게 요청

F2 해결을 위해 **표준 라이브러리 한정 IO 제약에 Windows handle 기준 검증·열기의 예외를 허용할지** 결정해 달라. 외부 크레이트 추가 요청은 아니다. 권고 방향은 handle의 실제 대상/식별자 확인 또는 handle 상대 열기를 사용해 경로 경쟁을 닫고 조상 공유 WRITE를 허용하는 것이다. 허용 범위가 정해지면 공개 접점은 유지하면서 실제 준비·수집·정리 및 다른 프로세스의 rename 시험까지 붙인다. 대안은 현 제약을 유지한 채 별도의 설계 검토로 std-only 해법을 먼저 확정하는 것이다. 경로 안전을 낮추거나 외부 간섭을 허용하는 변경은 이번 결정 2가 금지하므로 선택지로 구현하지 않았다.

## 사용자 지시

> [dev-b] T033 r2: D:\hbstudio-wt\coord\tasks\T033-agent-workspace\fix-r2.md를 읽고 수행
