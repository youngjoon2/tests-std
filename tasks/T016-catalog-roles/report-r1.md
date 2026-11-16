# T016 r1 보고
- Instruction-Rev: 8
- task: T016-catalog-roles | round: 1 | status: done
- branch: task/T016-catalog-roles | commit: 79e371266d13c21835ea1ab7a257f887c8c48036 | gate: PASS
- base: bc81e2dfe2aef6ed2cb925d85100a6cfed5602b8

## 변경 요약

- `Command.roles: Knowledge<Vec<CommandRole>>`와 `Command.evidence_kind: Knowledge<EvidenceKind>`를 추가했다. `Command::new`의 두 필드는 모두 `NotProvided`다.
- 역할은 지속 자원 시작·종료, context 정의·참조, 원문 `Other`를 받는다. 증거는 수신 구간·상태 확보·저장 결과 검사, 원문 `Other`를 받는다. 공급자가 의미를 정하며 catalog는 문자열을 해석하지 않는다.
- 기존 lifecycle 세 문자열, 분류, 조회·검색·KB·버전·근거 ID 구현과 기존 시험은 유지했다.
- 공용 가짜 fixture, 공개 API 계약 시험 7개, 접점 설명·문서 근거·공급자 의무·가정 후보를 추가했다.

## 수용 기준별 근거

| 기준 | 근거 |
|---|---|
| 1 | `roles_and_evidence_preserve_each_status_in_name_alias_lookup_and_search`: 역할의 Known / NotProvided / Unverified를 증거 종류의 세 상태와 독립 조합하고, 이름·alias 정확 조회 및 검색에서 원래 명령과 값·상태·HC ID를 비교한다. `multiple_roles_keep_order_duplicates_and_do_not_imply_complete_knowledge`: 네 역할·복수 역할·순서·중복·단일 HC ID 보존. |
| 2 | 위 상태 조합 시험에서 `ReceptionWindow`, `StateCapture`, `StoredResult` 각각 확인. 문서 03 §4 L55~L59가 근거다. |
| 3 | `uninterpreted_role_and_evidence_text_remains_byte_exact`: 두 `Other`의 빈 문자열·공백·CRLF·NUL·한글·BMP 밖 문자·결합 문자를 바이트 비교. Known/Unverified 상태와 Other 갈래가 독립적임도 확인한다. |
| 4 | `suggestive_text_and_classification_never_populate_semantics`: 이름·alias·허용 키·lifecycle 세 문자열·effect·KB에 시작·종료·context·증거를 암시하는 문자열을 넣고 Expect 분류도 공급해도 새 필드는 미제공이다. `supplied_semantics_do_not_replace_raw_metadata_or_classification`: 서로 다른 뜻처럼 보이는 원문과 공급 의미를 모두 유지하며 기존 분류를 생성하지 않는다. |
| 5 | 기존 `tests/contract.rs` 11개, `tests/evidence.rs` 5개, `tests/properties.rs` 2개 및 fixture 공개 금지 doctest 통과. 이 세 시험 파일, 기존 `fixtures/catalog.rs`는 base 대비 diff 0. 기존 기대값과 공개 호출부를 고치지 않았다. |
| 6 | `crates/hbs_plan/**` base 대비 diff 0. gate에서 계약 24개·속성 2개 시험 통과. 소스 수정 없이 빌드됐다. |
| 7 | `docs/interfaces/hbs_catalog.md` 2·2.1·2.2·4·5·6절: 새 API와 예제, 각 갈래의 문서 절·줄, 복수 역할 판단, 공급자 책임, Other/미제공 처리, 근거 상태, 금지할 추론, 가정 대장 후보. HC-071은 context의 TC 경계 지속성 근거이며 정의·참조 자체의 근거는 문서 02 §3 L52~L53·L60으로 구분했다. |
| 8 | `fixtures/roles.rs`의 가짜 명령 5개와 `shared_semantic_fixture_covers_all_states_and_documented_kinds`. Known / NotProvided / Unverified / Other, 네 역할·세 증거 종류, 복수 역할·여러 HC ID를 포함한다. release 제외 확인은 아래 참조. |
| 9 | 지정 gate PASS. `cargo tree --locked -p hbs_catalog -e normal` 결과는 `hbs_catalog v0.1.0` 한 줄뿐이며 일반 의존성 0개. |

추가 시험 `absent_roles_and_explicit_empty_roles_stay_distinct`는 명시적 빈 목록과 미제공을 구분한다. 새 시험의 다중 근거는 입력 순서·중복도 비교한다. 모든 미검증 값은 기존 `UnverifiedBasis`의 필수 첫 ID 보장을 사용한다.

release 확인:

1. `cargo build --release --locked -p hbs_catalog --lib` 성공. `target/release/libhbs_catalog.rlib` 239,254 bytes.
2. 두 공용 fixture에서 Rust 문자열 리터럴을 추출하고 escape를 복원했다. HC ID, panic 포맷 문자열, 기존 enum 식별자와 같은 `Wait`를 제외한 데이터·명령·alias·버전·KB 원문 28개를 라이브러리 전체 바이트의 UTF-8 해석에서 정확 부분 문자열로 검색했다. 일치 0개.
3. 같은 28개가 gate의 catalog 계약 시험 및 새 역할 시험 실행 파일에는 모두 존재하는지 양성 대조했다. 누락 0개.
4. 두 fixture는 `#![cfg(test)]`이며 제품 `src` 모듈 트리에 포함되지 않는다. 제품 소스에는 명령 목록 구성이나 fixture 참조가 없고 공개 금지 compile-fail doctest만 있다. 기존 `CommandKind::Wait`의 식별자는 제품 API이므로 단어 `Wait` 자체의 부재로 fixture 제외를 판정하지 않았다.

관찰 출력:

```text
Release fixture scan: 28 unique data/name literals; 0 matches in libhbs_catalog.rlib (239254 bytes); 0 absent positive controls.
```

## 설계 결정과 이유

- 기존 `Lifecycle`는 wire 원문 보관용으로 유지하고, 공급자 의미를 별도 필드로 받는다. HC-159·Q-04·Q-27에서 미정인 문자열 값 집합을 실행 모델이나 catalog가 추측하지 않도록 한다.
- 역할은 목록이다. 문서 01~05는 배타성·최대 개수를 정하지 않는다. 문서 03 §2 L37~L38와 문서 02 §3 L52~L60만으로 단일 역할을 강제할 수 없다. 실제 명령의 복수 역할을 확인했다는 뜻은 아니다.
- 역할 목록은 기존 목록 항목처럼 `Knowledge<Vec<_>>`로 표현한다. 목록 전체의 상태·근거가 각 역할에 적용된다. 공급자가 역할별로 다른 근거를 썼으면 모두 합쳐 전달하고 하나라도 미확인이면 목록 전체를 미검증으로 둔다. 순서·중복을 고치지 않는다. 완전한 역할 열거라고 가정하지 않는다.
- 증거 종류는 문서의 세 의미와 Other만 받는다. 복합 의미나 카드별 예외를 확인할 수 없으면 임의로 하나를 고르지 않고 Other 또는 미제공으로 남긴다. 정확한 시각, 최종 판정 시점, 자원 key·start/stop 연결은 계산하지 않는다.
- 기존 fixture는 그 상태로 두고 별도 파일에 새 fixture를 둔다. 기존 네 레코드·버전·기대값을 유지하며 Known도 포함한 새 상태 시험을 제공한다. 새 Known은 가짜 시험 입력의 주장이다.

## gate 출력

실행: `.\ops\env.ps1` 후 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T016-catalog-roles\brief.md`.

전체 기록은 이 worktree의 `target/T016-gate-r1.log`에 있다. 실패는 없었다. 마지막 출력 그대로:

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 7 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 16 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-b\Cargo.toml --metadata-path D:\hbstudio-wt\dev-b\target\gate-dependencies-497d7a400f044926af40cc11ca23d57d.json --workspace --all-features --locked --config D:\hbstudio-wt\dev-b\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 5 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

Rust 1.98.1 / x86_64-pc-windows-msvc. cargo 동시 실행 없음. 새 툴체인 설치·환경 변수·의존성 없음.

## 접점

접점 5의 추가 제안:

| 전 | 후 |
|---|---|
| `Command`에 해석된 역할·증거 종류 항목 없음 | `roles: Knowledge<Vec<CommandRole>>`, `evidence_kind: Knowledge<EvidenceKind>` 추가 |
| `Command::new(name, evidence)` | 시그니처 유지, 새 필드 둘을 `NotProvided`로 초기화 |
| `Lifecycle.role/family/context_param: Knowledge<String>` | 변경 없음 |
| 기존 public enum·조회·검색·근거 API | 변경 없음. `CommandRole`, `EvidenceKind` export만 추가 |

`Command`를 struct literal로 생성하는 외부 호출자는 새 필드를 넣어야 한다. 저장소의 기존 시험·`hbs_plan`은 `Command::new`를 사용하므로 수정한 기존 시험 호출부는 없다. 기존 필드의 의미·기대값 변경도 없다.

상대 트랙 fixture: `crates/hbs_catalog/fixtures/roles.rs`. integration test에서 경로로 포함한 뒤 `snapshot()`을 호출한다. 제품 공개 fixture API는 없다. 자세한 사용법은 접점 문서 6절에 있다.

## 지시서와 다른 점, 남은 것

지시서에서 벗어난 변경은 없다. 허용 경로 5개 파일만 변경했다. 실제 hilbench 응답 해석·필드 채우기, 실행 모델의 새 항목 소비는 범위 밖이며 구현하지 않았다. 데스크톱 입력·창 읽기·실제 에이전트 프로세스·hilbench·장비 실행은 하지 않았다. 이 통로의 검증에 사용자 화면 확인은 필요하지 않았다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

일반 의존성 0개 유지. `Cargo.toml`·`Cargo.lock` 변경 없음. 외부 코드를 가져오지 않았다. gate의 라이선스·출처 검사 통과.

## "연동 미검증"으로 둔 가정

새 행으로 등록을 제안한다. 번호는 매니저가 부여하며 코드에 임의 HC 번호를 넣지 않았다.

| 항목 | 제안 내용 |
|---|---|
| 내용 | 명령마다 지속 자원의 시작·종료와 context 정의·참조 역할 및 증거 종류를 catalog 또는 KB에서 기계적으로 읽을 수 있다. |
| 이유 | 실행 모델의 자원·context 흐름과 수신/상태/저장 증거 표현을 이름·문자열 추론 없이 구성하려면 공급자 의미가 필요하다. |
| 출처·상태 | 문서에 없음. 관련: 문서 01 §5 L60~L65, 문서 02 §3 L52~L60, 문서 03 §2·§4·§5, HC-154·HC-159, Q-04·Q-27. 상태는 가정 / 연동 미검증. |
| 미정 | 응답 필드·타입·값 집합, 내부 갈래로의 매핑, 복수 역할·완전성, 복합 증거·명령별 예외, 정보가 없는 경우의 표기. |
| 틀렸을 때 영향 | 역할·증거는 제공 안 됨 또는 Other로 남는다. 자원·context·증거 분석과 표시를 확정할 수 없다. 명령 이름·role·effect로 대신 추론하지 않는다. |
| 소비처 | hbs_hilbench, hbs_catalog, hbs_plan / SLOT-5, DIAG-3, DIAG-4. |

HC-159는 기존 metadata 형태 가정이며 새 의미 매핑이 확인됐다는 근거가 아니다. 현재 제품은 받는 통로만 제공한다. fixture의 HC-068·HC-070·HC-071·HC-060~HC-065 등은 가짜 의미 입력의 문서 근거이고 실제 응답 형식을 검증하지 않았다. 후속 공급자가 실제 조회와 매핑에 사용한 미확인 근거를 모두 전달해야 한다.

## 매니저에게 요청

- 위 가정 후보를 대장에 등록하고 접점 5에 새 역할·증거 통로를 반영해 달라. 보호 경로인 가정 대장·architecture 접점 목록은 이 작업에서 고치지 않았다.
- 새 의존성·범위 확대·사용자 확인 요청은 없다.

## 사용자 지시

> [dev-b] T016 r1: D:\hbstudio-wt\coord\tasks\T016-catalog-roles\brief.md를 읽고 수행
