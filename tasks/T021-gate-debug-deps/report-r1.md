# T021 r1 보고
- Instruction-Rev: 8
- task: T021-gate-debug-deps | round: 1 | status: done
- branch: task/T021-gate-debug-deps | commit: 081602abfc1598e081c67e2a7448c39c8acdada0 | gate: PASS

## 변경 요약

- `tools/gate.ps1:123`: `hbs_debug`의 허용 목록에 `hbs_doc`, `hbs_catalog`를 추가했다. 기존 `hbs_plan` 허용은 유지했다.
- `docs/architecture/overview.md` 5장: 그림에 두 직접 의존을 표시하고, 일반·dev 의존 모두 허용하며 세 모듈에서 `hbs_debug`로 향하는 역방향은 금지한다고 명시했다.
- 기준 커밋은 지시서의 `e22c30300a2275032da09b28b9f61931de6aa76c`다. 커밋에는 위 두 파일만 들어 있다(4줄 추가, 2줄 삭제).

## 수용 기준별 근거

| 기준 | 근거 |
|---|---|
| 1 | 실제 `crates/hbs_debug/Cargo.toml`에 두 모듈을 일반 의존으로 추가한 경우와 dev 의존으로 추가한 경우를 각각 실행했다. 두 경우 모두 gate의 `Architecture: 7 workspace modules; R1 and dependency directions PASS`를 확인했다. Cargo metadata에서도 각각 `kind: null`, `kind: dev`를 확인했다. |
| 2 | `hbs_debug`에 일반 의존 `hbs_rpc`를 임시 추가했다. `cargo metadata --offline --format-version 1`, gate의 clippy·tests는 성공하고, dependencies 단계에서 정확히 `hbs_debug -> hbs_rpc` 방향을 거절했다. 이 기준 트리의 `hbs_rpc`에는 의존성이 없어 순환으로 거절된 사례가 아니다. |
| 3 | 아래 gate diff가 전체 변경이다. R1 판정, 일반·dev 의존 판별 방식, 다른 모듈의 허용 목록은 변경하지 않았다. |
| 4 | 아래에 실제 실행 명령, 임시 변경 내용, 관련 gate 출력과 복원 후 상태를 기록했다. 각 경우의 `finally`에서 매니페스트와 lock의 원본 바이트를 복원하고 바이트 동일성을 검사했다. |
| 5 | 문서 5장의 그림(`overview.md:78`)과 보충 문장(`overview.md:93`) 모두 세 직접 의존과 같은 방향을 설명한다. 보충 문장에 역방향 금지를 명시했다. |
| 6 | 임시 변경을 복원한 뒤 지시서 원본으로 전체 gate가 PASS했다. 그 트리를 커밋했으며 최종 `git status --short`는 출력이 없다. |

gate의 전체 diff:

```diff
@@ -120,7 +120,7 @@ function Check-Architecture($Metadata) {
     $pure = @('hbs_doc', 'hbs_catalog', 'hbs_plan', 'hbs_debug')
     $allowed = @{
         hbs_doc = @(); hbs_catalog = @()
-        hbs_plan = @('hbs_doc', 'hbs_catalog'); hbs_debug = @('hbs_plan')
+        hbs_plan = @('hbs_doc', 'hbs_catalog'); hbs_debug = @('hbs_plan', 'hbs_doc', 'hbs_catalog')
         hbs_rpc = $pure
         hbs_hilbench = $pure + @('hbs_rpc'); hbs_agent = $pure + @('hbs_rpc')
     }
```

### 임시 변경과 실행 명령

모든 명령은 `D:\hbstudio-wt\dev-a`에서 순차 실행했다. 검증용 스크립트와 로그는 커밋하지 않는 `target/T021/`에 두었다. 스크립트는 매니페스트·lock의 원본 바이트를 보관하고, 다음 변경 중 하나를 적용한 뒤 Cargo metadata와 실제 gate를 실행하고, 성공·실패와 관계없이 두 파일을 복원한다. gate나 원본 지시서를 검증에 맞춰 수정하지 않았다.

| 경우 | 임시 매니페스트 변경 | 임시 lock 변경 |
|---|---|---|
| `normal` | 기존 `[dependencies]`에 `hbs_doc.workspace = true`, `hbs_catalog.workspace = true` 추가 | `hbs_debug`의 의존 목록에 두 모듈 추가 |
| `dev` | 새 `[dev-dependencies]`에 같은 두 항목 추가. 기존 `hbs_plan` 일반 의존 유지 | 위와 동일 |
| `forbidden` | 기존 `[dependencies]`에 `hbs_rpc.workspace = true` 추가 | `hbs_debug`의 의존 목록에 `hbs_rpc` 추가 |

실제 호출:

```powershell
. .\ops\env.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File target\T021\probe.ps1 -Case normal -Brief D:\hbstudio-wt\coord\tasks\T021-gate-debug-deps\brief.md
powershell -NoProfile -ExecutionPolicy Bypass -File target\T021\probe.ps1 -Case dev -Brief D:\hbstudio-wt\coord\tasks\T021-gate-debug-deps\brief.md
powershell -NoProfile -ExecutionPolicy Bypass -File target\T021\probe.ps1 -Case forbidden -Brief D:\hbstudio-wt\coord\tasks\T021-gate-debug-deps\brief.md
```

각 경우에 스크립트가 실제로 실행한 핵심 명령:

```powershell
. .\ops\env.ps1
cargo metadata --offline --format-version 1
git diff -- crates/hbs_debug/Cargo.toml Cargo.lock
powershell -NoProfile -ExecutionPolicy Bypass -File tools/gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T021-gate-debug-deps\brief.md
# finally: saved original bytes are written back to the manifest and lock.
git status --short
```

metadata 실행 때만 임시 lock을 갱신했다. gate는 원래대로 `--locked`를 사용한다. `normal`, `dev`의 전체 gate 종료 코드는 1이다. 구조 검사는 통과하고 마지막 paths 단계가 커밋 범위 밖인 임시 매니페스트·lock을 거절한 결과다. 두 경우를 전체 gate PASS로 계산하지 않았다. `forbidden`은 dependencies 단계의 예상 거절로 종료 코드 1이다. 세 검증 스크립트의 종료 코드는 모두 0이다.

각 경우에서 복원한 직후 `git status --short` 출력은 동일했다:

```text
 M docs/architecture/overview.md
 M tools/gate.ps1
```

복원 후 `git diff --exit-code -- Cargo.toml Cargo.lock crates`는 출력 없이 종료 코드 0이었다. 커밋 후 `git status --short`도 출력 없이 종료 코드 0이었다. 검증 스크립트·metadata·diff·gate 로그만 `target/T021/`에 남겨 두었으며 추적 파일에는 임시 변경이 없다.

## 설계 결정과 이유

- 구조 검사 로직을 바꾸지 않고 `hbs_debug` 허용 목록만 확장했다. 현재 검사 방식이 일반·dev 의존 모두에 동일한 방향 규칙을 적용하므로 이번 결정에 충분하다.
- 실제 매니페스트와 Cargo의 해석 결과를 사용하는 세 임시 사례로 검증했다. 허용 사례의 paths 거절은 지시서의 커밋 범위를 보존하면서 구조 검사의 통과를 관찰한 결과다.
- 금지 사례는 의존성이 없는 `hbs_rpc`를 대상으로 삼아 Cargo의 순환 거절과 gate의 방향 거절을 구별했다.

## gate 출력

`normal.gate.log`의 해당 부분:

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 7 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 16 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
```

```text
licenses ok, sources ok
[gate] START paths
[gate] FAIL [paths]: Outside allowed paths: Cargo.lock
Protected path not authorized by brief: Cargo.lock
Outside allowed paths: crates/hbs_debug/Cargo.toml
Protected path not authorized by brief: crates/hbs_debug/Cargo.toml
```

`dev.gate.log`의 해당 부분:

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 7 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 16 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
```

```text
licenses ok, sources ok
[gate] START paths
[gate] FAIL [paths]: Outside allowed paths: Cargo.lock
Protected path not authorized by brief: Cargo.lock
Outside allowed paths: crates/hbs_debug/Cargo.toml
Protected path not authorized by brief: crates/hbs_debug/Cargo.toml
```

`forbidden.gate.log`의 해당 부분:

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] FAIL [dependencies]: Dependency direction: hbs_debug -> hbs_rpc is not allowed (overview section 5).
```

임시 변경 복원 후 최종 gate 실행(종료 코드 0):

```powershell
. .\ops\env.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T021-gate-debug-deps\brief.md
```

`final-gate.log`의 마지막 해당 부분:

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 7 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 16 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
```

```text
licenses ok, sources ok
[gate] START paths
[gate] Paths: 2 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

## 접점

없음.

## 지시서와 다른 점, 남은 것

없음.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

커밋된 의존성·매니페스트·lock 변경과 가져온 외부 코드는 없음. 위 세 임시 사례의 매니페스트·lock 변경은 모두 원본 바이트로 복원했다.

## "연동 미검증"으로 둔 가정

없음. hilbench 동작과 연동 계약은 다루지 않았다.

## 매니저에게 요청

없음.

## 사용자 지시

> [dev-a] T021 r1: D:\hbstudio-wt\coord\tasks\T021-gate-debug-deps\brief.md를 읽고 수행
