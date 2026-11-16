# T027 r1 보고
- Instruction-Rev: 9
- task: T027-hilbench-inspect | round: 1 | status: blocked
- branch: task/T027-hilbench-inspect | commit: 581168096436694d9ade93b160089c7c0fcf8f4a | gate: PASS

## 변경 요약

- 지시서의 기준 커밋 `13a1b6bc8251deb20e240cb6374b87b33cccc4a8`에서 지정 브랜치를 만들었다.
- 승인된 정리만 수행했다. `crates/hbs_hilbench/Cargo.toml`의 사용하지 않는 직접 `serde` 의존과 `Cargo.lock`의 해당 연결 한 줄을 제거했다.
- **검사 기능은 구현하지 않았다.** 필수 사건 구동 시험에 필요한 의존 또는 접점 변경이 허용 범위 밖임을 확인하여 중단했다. gate PASS는 위 두 줄 정리와 기존 코드의 검증 결과이고, T027 기능 수용을 뜻하지 않는다.

## 수용 기준별 근거

| 기준 | 결과와 근거 |
|---|---|
| 1~11 | 미충족. 검사 세션·요청·해석·오류·근거 표면은 아직 구현하지 않았다. |
| 12 | 차단. 아래 사건 스트림 구동의 의존성 문제로 T027 가짜 서버 시험을 구성할 수 없다. 기존 T020의 ping 시험으로 대체해 충족했다고 판단하지 않았다. |
| 13~14 | 미충족. 새 검사 연동 문자열·속성 시험은 아직 없다. |
| 15 | 기존 조회 소스와 시험을 수정하지 않았고 전체 gate가 통과했다. |
| 16 | 미충족. 검사 접점 문서는 아직 추가하지 않았다. |

## 설계 결정과 이유

지시서 매니저 결정 6은 사건 구동을 호출자에게 맡기는 설계를 허용하지만, 수용 기준 12는 그 사용법대로 실제 가짜 서버와 ping을 주고받는 **T027의 시험**을 요구한다. 제품 코드는 사건 스트림을 호출자에게 넘겨 의존 추가 없이 구성할 수 있어도, 현재 크레이트의 시험에는 그 스트림을 구동할 수 있는 접점이 없다.

확인한 코드:

- `crates/hbs_rpc/src/mcp/mod.rs:12`의 `futures::Stream` import는 비공개다.
- 같은 파일 364행의 `impl Stream for McpEvents`에 `poll_next`가 있다. `McpEvents`에는 inherent `next`/`poll_next`가 없다.
- `crates/hbs_rpc/src/lib.rs`는 `Stream` 또는 사건을 다음 항목까지 구동하는 함수를 재노출하지 않는다.
- `hbs_hilbench`는 `futures` 직접 의존이 없고, 다른 크레이트의 전이 의존을 Rust의 외부 크레이트 이름으로 직접 쓸 수 없다.
- 지시서는 새 의존을 금지하고, 이 크레이트 매니페스트는 `serde` 줄 삭제만 허용한다. `hbs_rpc` 변경도 명시적으로 범위 밖이다.

따라서 AGENTS.md 7절의 “그 밖을 고쳐야 하면 멈추고 보고한다”와 지시서의 `hbs_rpc` 변경 요청 절차를 적용했다. 전송 구현 복제, 별도 rustc 링크 인자, 다른 모듈의 시험 실행으로 이 제약을 우회하지 않았다. 새 런타임 의존 없이 호출자에게 사건 구동을 맡기고 시험 전용 의존을 허용하는 것이 가장 작은 변경이라고 판단한다.

## gate 출력

실행 명령:

```powershell
. .\ops\env.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T027-hilbench-inspect\brief.md
```

첫 실행의 완료 출력을 수집하지 못해 종료 후 같은 gate를 순차 재실행하고 `target/T027-gate-r1.log`에 보관했다. 두 gate를 동시에 실행하지 않았다. 최종 종료 코드는 0이다. 최종 요약부 원문:

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 8 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 50 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-a\Cargo.toml --metadata-path D:\hbstudio-wt\dev-a\target\gate-dependencies-bf941ec3742b47e1a9ec7ef088741bd7.json --workspace --all-features --locked --config D:\hbstudio-wt\dev-a\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 2 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

실패 부분: 없음. `git diff --check`도 통과했고 커밋 뒤 작업 트리는 깨끗하다.

## 접점

- 더한 표면: 없음. 접점 7·10은 변경하지 않았다.
- 사건 구동: 구현 전. 호출자에게 맡기는 설계와 이를 검증할 시험용 의존 허용을 요청한다.
- 작업 폴더 안팎 판정: 구현 전.
- T027 가짜 서버·상대 트랙용 fixture: 아직 없음.
- 기존 연동 문자열의 유일한 제품 모듈: `crates/hbs_hilbench/src/wire.rs`. 변경하지 않았다. HC-211의 키 및 변경 지점은 아직 추가하지 않았다.

## 지시서와 다른 점, 남은 것

범위 밖 변경은 없다. 승인된 `serde` 정리는 완료했고, 검사 구현·시험·접점 문서의 나머지 전체가 남아 있다. 막힌 이유는 기능 계약 자체의 미확정이 아니라, 필수 시험의 사건 구동에 필요한 의존/접점이 현재 수정 허용 범위에 없다는 것이다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

- 직접 `serde` 의존 한 줄과 lock의 `hbs_hilbench` 연결 한 줄만 삭제했다. 전이 의존인 `serde` 패키지는 남아 있다.
- 새 의존·버전 변경·가져온 외부 코드 없음.

## "연동 미검증"으로 둔 가정

실제 hilbench 검색·실행·연동 확인을 하지 않았다. HC-207~HC-212 등을 새로 구현하거나 검증했다고 주장하지 않는다. 가정 대장에 추가할 hilbench 계약 제안은 없다.

## 매니저에게 요청

수정 지시서에서 **시험용 `futures` 직접 의존**을 허용해 달라. 구체적으로 `crates/hbs_hilbench/Cargo.toml`에 아래 dev-dependency를 추가하고, `Cargo.lock`의 해당 패키지에 `futures` 연결 한 줄을 더하는 범위다. 버전·기능은 기존 `hbs_rpc` 시험과 같다. 제품 의존은 늘리지 않고 `McpEvents` 구동은 호출자 책임으로 문서화할 계획이다.

```toml
[dev-dependencies]
futures = { version = "=0.3.31", default-features = false, features = ["std", "async-await", "executor"] }
```

시험 의존도 허용하지 않는다면, 별도 작업으로 접점 10에 `McpEvents`의 inherent `poll_next` 또는 다음 사건을 받는 future 표면을 추가해야 한다. 현재 T027 범위에서 그 접점을 직접 고치지는 않았다.

## 사용자 지시

> [dev-a] T027 r1: D:\hbstudio-wt\coord\tasks\T027-hilbench-inspect\brief.md를 읽고 수행
