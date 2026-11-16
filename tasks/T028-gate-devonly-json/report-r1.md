# T028 r1 보고
- Instruction-Rev: 9
- task: T028-gate-devonly-json | round: 1 | status: done
- branch: task/T028-gate-devonly-json | commit: b5a774fdbe8f7792964fec3d30c3a0d44aa18dea | gate: PASS

## 변경 요약

- `tools/gate.ps1`의 개발 전용 규칙 4에서 외부 일반 의존 `serde_json`만 허용했다. 실제 대상 패키지 이름을 대소문자까지 비교하며, 외부 build 의존은 계속 거절한다.
- `docs/architecture/overview.md` 5장에 규칙과 JSON 요청 읽기의 정확성이 필요한 이유, 그대로인 워크스페이스 의존 금지, 직접·전이 의존의 검사 범위를 적었다.
- 기준 커밋 `27068b11b83f2e147654e1816712d76097314a93`에서 작업 브랜치를 만들었다. 커밋 변경은 위 두 파일뿐이다.

## 수용 기준별 근거

| 기준 | 근거 |
|---|---|
| 1 | `allowed`: bin 전용 임시 패키지의 일반 의존은 `serde_json`, dev 의존은 `hbs_hilbench`, `hbs_catalog`, `serde_json`이다. 실제 gate의 구조·라이선스·출처 검사를 통과했다. 임시 매니페스트·lock 변경은 마지막 paths 단계에서 예상대로 거절됐다. |
| 2.1 | `external-normal`: 기존 lock의 `serde 1.0.229`를 일반 의존에 추가하자 규칙 4가 `hbs_hilbench_double -> serde`를 거절했다. |
| 2.2 | `external-build`: `serde_json`의 일반·dev 의존을 유지한 채 build 의존을 추가하자 규칙 4가 build 의존을 거절했다. |
| 3.1 | `internal-normal`: dev 의존에 이미 있는 `hbs_hilbench`를 일반 의존에도 추가하자 규칙 1이 거절했다. |
| 3.2 | `incoming-dev`: `hbs_agent`에 대역을 향하는 dev 의존을 추가하자 규칙 3이 거절했다. bin 전용 대역이라 Cargo가 resolve 간선을 생략해도 기존 선언 검사가 적용됐다. |
| 3·4 | 규칙 4 조건을 원래 조건으로 치환한 gate 전체를 기준 커밋과 문자열 비교했다. 동일했으므로 규칙 1~3, 제품 허용 표, R1·R2, 미분류 거절과 다른 gate 단계의 변경은 없다. 임시 변경 없는 최종 트리에서 전체 gate PASS를 확인했다. |
| 5 | 아래에 실제 임시 매니페스트, 변경별 표, 실행 명령과 해당 gate 출력을 붙였다. 각 사례 종료 시 원본 바이트 복원과 `git status --short`를 확인했다. |
| 6 | 문서의 규칙 표·설명은 외부 일반 의존의 `serde_json` 예외와 외부 build 금지를 함께 명시한다. JSON을 손으로 읽으면 계약 시험에서 해석기의 결함이 가려질 수 있다는 이유, `hbs_rpc`을 포함한 워크스페이스 일반 의존과 해석 코드 재사용 금지가 그대로임을 적었다. |
| 7 | 커밋 파일은 `docs/architecture/overview.md`, `tools/gate.ps1`뿐이다. 커밋 후 작업 트리는 깨끗하다. |

### 임시 변경과 실제 명령

검증 스크립트와 로그는 `target/T028/`에만 두었다. T025 검증 방식대로 각 사례를 순차 실행했다. 루트 `Cargo.toml`의 `members`에 `"target/T028/probe-package"`를 추가하고, 그 폴더에 다음 매니페스트와 `src/main.rs`의 `fn main() {}`를 만들었다. 라이브러리 target은 없다.

공통 임시 매니페스트:

```toml
[package]
name = "hbs_hilbench_double"
version.workspace = true
edition.workspace = true
rust-version.workspace = true
publish.workspace = true

[dependencies]
serde_json = "=1.0.154"

[dev-dependencies]
hbs_hilbench = { path = "../../../crates/hbs_hilbench" }
hbs_catalog = { path = "../../../crates/hbs_catalog" }
serde_json = "=1.0.154"
```

| 사례 | 공통 임시 트리에서 추가한 변경 |
|---|---|
| `allowed` | 없음 |
| `external-normal` | 대역의 `[dependencies]`에 `serde = "=1.0.229"` 추가 |
| `external-build` | 대역의 `[build-dependencies]`에 `serde_json = "=1.0.154"` 추가 |
| `internal-normal` | 대역의 `[dependencies]`에 `hbs_hilbench = { path = "../../../crates/hbs_hilbench" }` 추가 |
| `incoming-dev` | `crates/hbs_agent/Cargo.toml`의 새 `[dev-dependencies]`에 `hbs_hilbench_double = { path = "../../target/T028/probe-package" }` 추가 |

각 트리의 `cargo metadata --offline`이 임시 패키지의 lock 항목을 만들었다. `external-normal`은 그 의존 목록에 `serde`도 포함하고, `incoming-dev`는 `hbs_agent`의 lock 의존 목록도 바뀌었다. 새 외부 패키지나 버전은 추가하지 않았다.

실제 호출:

```powershell
. .\ops\env.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File target\T028\probe.ps1 -Case allowed -Brief D:\hbstudio-wt\coord\tasks\T028-gate-devonly-json\brief.md

. .\ops\env.ps1
foreach ($probeCase in @('external-normal', 'external-build', 'internal-normal', 'incoming-dev')) {
    powershell -NoProfile -ExecutionPolicy Bypass -File target\T028\probe.ps1 -Case $probeCase -Brief D:\hbstudio-wt\coord\tasks\T028-gate-devonly-json\brief.md
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
}
```

각 검증 스크립트의 핵심 명령:

```powershell
cargo metadata --offline --format-version 1 --all-features
git diff -- Cargo.toml Cargo.lock crates/hbs_agent/Cargo.toml
powershell -NoProfile -ExecutionPolicy Bypass -File tools/gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T028-gate-devonly-json\brief.md
# finally: restore original bytes and remove the two generated fixture files.
git status --short
```

다섯 임시 트리 모두 전체 gate 종료 코드는 1이며, 검증 스크립트는 예상 단계와 메시지를 확인해 종료 코드 0으로 끝났다. `allowed`의 구조 검사 통과를 전체 gate PASS로 계산하지 않았다. 지시서와 gate의 다른 단계는 검증을 위해 바꾸지 않았다. cargo는 한 번에 하나만 실행했다.

### Cargo 의존 종류 실측

실제 `cargo metadata`의 `dep_kinds`를 발췌했다. `null`은 일반 의존이다.

`allowed: hbs_hilbench_double -> serde_json`:

```json
[{"kind":null,"target":null},{"kind":"dev","target":null}]
```

`external-build: hbs_hilbench_double -> serde_json`:

```json
[{"kind":null,"target":null},{"kind":"dev","target":null},{"kind":"build","target":null}]
```

`internal-normal: hbs_hilbench_double -> hbs_hilbench`:

```json
[{"kind":null,"target":null},{"kind":"dev","target":null}]
```

### 범위와 복원 확인

gate 전체 diff:

```diff
diff --git a/tools/gate.ps1 b/tools/gate.ps1
index ae26f75..bcd4950 100644
--- a/tools/gate.ps1
+++ b/tools/gate.ps1
@@ -173,7 +173,8 @@ function Check-Architecture($Metadata) {
                         if ($devAllowed -cnotcontains $target.name) {
                             throw "Dev-only rule 2: $($package.name) -> $($target.name) is not an allowed workspace dev dependency."
                         }
-                    } elseif ($kind -ne 'dev') {
+                    } elseif ($kind -ne 'dev' -and
+                        -not ($kind -eq 'normal' -and $target.name -ceq 'serde_json')) {
                         throw "Dev-only rule 4: $($package.name) -> $($target.name) has a forbidden external $kind dependency."
                     }
                 }
```

이 조건 외 gate 전체와 문서 5장 밖은 기준 커밋과 문자열 비교에서 동일했다. `tools/gate.ps1`과 임시 검증 스크립트의 ASCII·LF·PowerShell 구문 검사가 통과했고 `git diff --check`도 통과했다.

각 사례는 `finally`에서 루트 매니페스트·lock·`hbs_agent` 매니페스트를 원본 바이트로 복원하고 바이트 동일성을 확인했다. 생성한 임시 매니페스트와 소스를 제거했다. 다섯 사례의 복원 직후 `git status --short` 출력은 모두 다음과 같다.

```text
 M docs/architecture/overview.md
 M tools/gate.ps1
```

최종 복원 후 `git diff --exit-code -- Cargo.toml Cargo.lock crates`는 출력 없이 종료 코드 0이었다. 커밋 후 `git status --short`도 출력 없이 종료 코드 0이었다. `target/T028/`에는 커밋하지 않는 검증 스크립트·로그와 보고서 작성용 파일만 남는다.

## 설계 결정과 이유

- 외부 의존 분기에서만 `normal`과 실제 대상 패키지 이름 `serde_json`의 조합을 허용한다. 내부 의존에 대한 규칙 1·2와 들어오는 의존에 대한 규칙 3은 그대로다.
- 기존 `dep_kinds` 전체 순회를 유지하므로 같은 대상에 일반·dev 의존이 있어도 build 의존을 허용하지 않는다. 외부 dev 의존과 전이 의존의 처리도 바꾸지 않았다.
- 규칙 4 조건만 변경해 다른 gate 정책과 검사 단계가 바뀌지 않도록 했다. 거절 메시지의 규칙 번호·출발 패키지·대상 패키지·의존 종류도 유지했다.

## gate 출력

임시 트리별 실제 해당 출력:

`allowed`:

```text
[gate] Architecture: 8 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 50 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
licenses ok, sources ok
[gate] FAIL [paths]: Outside allowed paths: Cargo.lock
Protected path not authorized by brief: Cargo.lock
Outside allowed paths: Cargo.toml
Protected path not authorized by brief: Cargo.toml
```

`external-normal`:

```text
[gate] FAIL [dependencies]: Dev-only rule 4: hbs_hilbench_double -> serde has a forbidden external normal dependency.
```

`external-build`:

```text
[gate] FAIL [dependencies]: Dev-only rule 4: hbs_hilbench_double -> serde_json has a forbidden external build dependency.
```

`internal-normal`:

```text
[gate] FAIL [dependencies]: Dev-only rule 1: hbs_hilbench_double -> hbs_hilbench has a forbidden workspace normal dependency.
```

`incoming-dev`:

```text
[gate] FAIL [dependencies]: Dev-only rule 3: hbs_agent -> hbs_hilbench_double is forbidden for every dependency kind (normal, dev, build).
```

임시 변경을 모두 복원한 최종 트리의 실행 명령:

```powershell
. .\ops\env.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T028-gate-devonly-json\brief.md
```

최종 gate 종료 코드 0. 마지막 요약부 원문:

```text
[gate] START paths
[gate] Paths: 2 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

## 접점

없음.

## 지시서와 다른 점, 남은 것

없음.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

커밋한 의존성·매니페스트·lock 변경과 가져온 외부 코드는 없음. 임시 검증의 외부 패키지는 기존 lock에 있는 `serde_json 1.0.154`, `serde 1.0.229`뿐이다. 모든 임시 매니페스트·lock 변경은 원본 바이트로 복원했다.

## "연동 미검증"으로 둔 가정

없음. hilbench의 프로토콜 개정이나 메시지 형태를 정의하지 않았다.

## 매니저에게 요청

없음.

## 사용자 지시

> [dev-b] T028 r1: D:\hbstudio-wt\coord\tasks\T028-gate-devonly-json\brief.md를 읽고 수행
