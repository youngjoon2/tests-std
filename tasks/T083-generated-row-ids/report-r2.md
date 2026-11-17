# T083 r2 보고
- Instruction-Rev: 13
- task: T083-generated-row-ids | round: 2 | status: done
- branch: task/T083-generated-row-ids | commit: 383b440c5e82d31bdd12dd891000d27cba198a79 | gate: PASS

## 변경 요약

- 지시된 r1 커밋 `18a04f30a2137da614145b24448605d497b52a04`에 이어 수정했다. rebase하지 않았다.
- `GeneratedDocument<K>`가 한 수명 동안 최초 키↔RowId 짝을 보존한다. 키가 삭제되거나 대응을 잃거나 비데이터 줄이 되었다가 돌아와도 최초 ID를 복원한다. 그 ID를 다른 키나 대응 없는 후보에 주지 않는다.
- 새로 발급할 짝과 다음 문서를 먼저 준비하고, 재생성이 성공한 뒤에만 저장한다. 과거 키 표를 매번 복제하지 않는다. 오류 시 현재 문서·역사적 대응·발급 상태는 그대로다.
- r2에서 바뀐 규칙의 계약·속성·발급 한도 시험과 접점 문서 §10을 갱신했다. 기존 공개 서명과 Document·Editor의 해석·편집 계약은 바꾸지 않았다.

## 수용 기준별 근거

| r2 기준 | 근거 |
|---|---|
| 1 | `deleted_keys_restore_their_first_ids_without_lending_them_to_new_keys`: A 삭제→B만 생성→새 C와 A 복귀→빈 문서→A 복귀→C/B/A 복귀에서 최초 ID를 단정한다. `returning_mapping_or_row_classification_restores_the_keys_first_identity`: None 및 주석/빈 줄/헤더를 거쳐도 최초 ID가 돌아온다 |
| 2 | `replacing_a_deleted_key_with_identical_bytes_cannot_take_its_id`: A 삭제 뒤 같은 바이트·같은 위치에 B를 만들어도 A의 ID를 받지 않는다. 이후 A/B를 번갈아 복원해 각각의 최초 ID를 확인한다. 기존 대응 없는 후보 새 ID 시험도 통과했다 |
| 3 | `arbitrary_generation_sequences_keep_first_key_id_pairs_one_to_one`: 임의 바이트/대응의 최대 8단계에서 최초 짝과 전체 발급 ID를 추적하고 잘못된 입력은 원자적으로 거절되는지 검사한다. `arbitrary_valid_snapshots_replayed_back_and_forth_keep_first_key_id_pairs`: 최대 16개의 작은 유효 상태와 빈 초기 상태를 정방향→역방향→정방향으로 재생성하며 키→최초 ID와 ID→소유 키를 모두 단정한다. 각 256회, 고정 seed 0x83_01 |
| 4 | 아래 M1·M2를 각각 단독 주입해 계약 시험과 두 순서 속성 시험의 assertion 실패를 확인했다. 모두 종료 코드 101이고 컴파일 실패가 아니다. 매번 원본 바이트를 복원했다 |
| 5 | 수정 및 변이 원복 뒤 지정 지시서로 전체 gate PASS. 아래 원문 |

추가로 `exhaustion_is_atomic_and_existing_ids_need_no_allocation`은 부분 발급 후 실패가 역사적 대응에 남지 않음을 검사한다. 발급 공간을 소진한 뒤 빈 문서를 거쳐 예전 두 키를 복원할 수 있고, 새로운 키는 여전히 거절됨을 단정한다. 기존 파싱·편집 시험의 기대값은 변경하지 않았다.

### 변이 검증

실행 명령: `cargo test -j 2 --locked --offline -p hbs_doc --lib --test generated_contract --test generated_properties --no-fail-fast`. cargo는 동시에 실행하지 않았다.

| 변이 | 깨뜨린 규칙 | 검출 근거 |
|---|---|---|
| M1 | 성공 후 현재 대응표에서 사라진 키를 기록에서 지워 같은 키 재등장 시 새 ID가 나오게 함 | 단위 1개, 계약 3개, 속성 2개 실패. 삭제 후 복원·None 후 복원·최초 짝 유지 단정에서 검출 |
| M2 | 새 키를 발급할 때 현재 대응표에 없는 과거 키의 ID를 넘겨줌 | 단위 1개, 계약 2개, 속성 2개 실패. 같은 바이트의 다른 키·대응 없는 후보와의 충돌·최초 짝 단정에서 검출 |

변이 출력 원문:

```text
M1 (exit 101)
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: FAILED. 7 passed; 3 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: FAILED. 2 passed; 2 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.12s
M2 (exit 101)
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: FAILED. 8 passed; 2 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: FAILED. 2 passed; 2 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.12s
```

## 설계 결정과 이유

- 직전 스냅샷의 활성 키 표를 수명 전체의 최초 대응 표로 바꿨다. 키가 원천 정체성이므로 중간 문서의 존재 여부나 CSV 글자로 정체성을 다시 결정하지 않는다.
- 사라진 키는 현재 `Document::rows/row`에서 조회되지 않는다. 역사적 대응은 생성 소유자만 기억하며, 재등장할 때 기존 `assign_ids` 경로로 실제 행·LineKind·조회 색인·슬롯 참조를 함께 복원한다.
- 준비 상태에는 이번에 처음 발급한 키만 담는다. 성공 시 과거 대응 표에 추가하므로 매 호출마다 역사 전체를 복제하지 않고, 실패한 신규 키가 기록에 남지도 않는다. 발급 상한은 되감지 않는다.
- 메모리는 현재·새 문서 및 이 수명에서 한 번이라도 데이터 후보로 발급된 서로 다른 키 수에 비례한다. 복원 보장을 위해 과거 짝을 자동으로 버리지 않는다. 이 비용과 생성 수명의 경계를 §10.4에 명시했다.
- 생성 타입에 undo/revision API를 더하지 않았다. 호출자가 원천 undo·redo의 바이트와 같은 키를 넘기면 동일 ID가 복원된다. 실제 hbs_script 편집기 연결은 T082의 범위이며 이번 시험은 공개 생성 API의 과거 상태 재생으로 검증한다.

## gate 출력

실행: `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T083-generated-row-ids\brief.md`. 종료 코드 0. gate는 수정하지 않았고 -j 2로 실행됐다. 아래는 마지막 출력 그대로다.

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 19 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-a\Cargo.toml --metadata-path D:\hbstudio-wt\dev-a\target\gate-dependencies-905992fd31764ae1b8585a70e8b534a4.json --workspace --all-features --locked --target x86_64-pc-windows-msvc --config D:\hbstudio-wt\dev-a\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 6 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

실패 부분: 없음. 변이의 의도된 assertion 실패는 위에 별도로 기록했다.

## 접점

- `GeneratedDocument<K>::new / regenerate / document / snapshot`과 `GeneratedDocumentError` 공개 표면은 r1 그대로다. 접점 1 §10의 수명 내 ID 복원 계약만 매니저 결정대로 고쳤다.
- 공용 fixture는 기존 `hbs_doc::fixtures::generated::{BASE, BASE_SOURCES, TARGET, TARGET_SOURCES}` 그대로다. 재등장·다른 키 분리의 추가 재현은 `tests/generated_contract.rs`, 순서 생성·과거 상태 재생은 `tests/generated_properties.rs`에 있다.
- 독립 생성 문서, 다른 Editor, 재열기, 다른 실행 사이의 ID 대응은 보장하지 않는다. 원천 정체성·revision 검사는 계속 호출자의 책임이다.

## 지시서와 다른 점, 남은 것

없음. 수정된 추적 파일 4개는 `crates/hbs_doc/**` 및 `docs/interfaces/hbs_doc.md` 안이다. r1의 다른 동작과 범위는 유지했다. T082 적용은 이번 범위 밖이며 직접 변경하지 않았다. 변이 실행 스크립트·로그와 gate 로그는 커밋하지 않는 자기 worktree의 `target/` 아래에만 두었다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

없음. Cargo.toml·Cargo.lock 변경, 새 의존, 외부 코드 반입 없음. 속성 시험은 이미 승인된 proptest를 사용했다.

## "연동 미검증"으로 둔 가정

새 가정 없음. 기존 HC-146 등은 그대로 연동 미검증이다. 이번 변경은 Studio의 생성 문서 ID 계약만 다룬다.

## 매니저에게 요청

없음. 같은 원천 키가 복원되면 같은 생성 RowId가 돌아오는 계약으로 T082에 전달할 수 있다.

## 사용자 지시

> [dev-a] T083 r2: D:\hbstudio-wt\coord\tasks\T083-generated-row-ids\fix-r2.md를 읽고 수행
