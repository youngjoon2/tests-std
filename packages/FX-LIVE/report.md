# FX-LIVE 보고
- rev: 16 | package: FX-LIVE | status: done
- branch: pkg/FX-LIVE | commit: c96b3a998b143aba801bb0441dcfc124566beb9a | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

수정 회차 2다. 회차 1에서 보고한 커밋 1b7cbb58 위에 병합 커밋 c96b3a99 하나를 더했다. 부모는 1b7cbb58과 새 base ba225d82다. 보고한 커밋은 다시 쓰지 않았고, fetch와 rebase도 하지 않았다.

조율 폴더의 `report.md`는 하네스가 쓰기를 막아서, 이 본문 전체를 마지막 메시지로 낸다.

## 변경 요약

**F6 [주요] 고침: main과의 의미 충돌.**
- `git merge --no-commit --no-ff ba225d82`로 병합했다. 들어온 것은 FX-PAUSE, FX-HALTCLK, FX-SAFE2다. 글자 충돌은 없었다.
- **짓기 자리.** `crates/hbs_cli/tests/fx_pause/mod.rs`의 `debug_start`가 짓는 `c::DebugStart`에 `inspect: None`을 더했다. 이것이 E0063의 자리(276행)다.
  - `None`이면 시작의 바이트가 앞과 같으므로 그 시험의 기대는 그대로다.
  - 병합한 트리의 다른 `DebugStart`·`DebugChanged` 짓기 자리는 이미 새 필드를 지녔다.
  - `cargo check --workspace --all-targets --all-features`가 오류 없이 지어짐을 확인했다.
- **FX-HALTCLK이 들여다보기에 닿는가.** FX-HALTCLK은 시뮬레이션 실행의 멈춤 동안 엔진이 `watch`의 다음 표본을 위한 기다림을 내지 않게 한다(`walk.rs`의 `step`, `serve`). 들여다보기 쪽은 이렇다.
  - 들여다보기는 `Walk::observers()`로 무장한 줄을 나열하고, 기다림이나 표본에 기대지 않는다. 엔진 시험 `tests/live`의 넷은 병합한 트리에서 그대로 통과한다(사건 `watch`, `wait until`의 일시 정지, 타깃 둘).
  - `hbs_cli` `tests/fx_live`(실제 엔진과 시뮬레이터, 손 대화록 바이트)도 통과한다.
  - 멈춤 동안 시뮬레이션의 모니터 배치가 더 오지 않는다는 점은 계약 글에 반영했다. `hbs_cli.md` FX-LIVE 절의 "역할 읽기는 모니터의 배치가 멈춘 동안에도 이어 준다"를 다음으로 고쳤다.
    - 벤치는 실제 시간이라 배치가 이어진다.
    - 시뮬레이션의 멈춤에서는 가상 시계가 서므로(`hbs_engine.md` 17.8.2절) 새 표본도 배치도 없고, 패널의 값은 멈춘 순간까지의 것이다.
  - 그 밖의 코드는 바꾸지 않았다.
  - 1회차의 요청 2(레벨 `watch`가 멈춤에서 가상 시간을 돌림)는 FX-HALTCLK이 풀었다. 엔진의 FX-LIVE 시험은 사건 `watch`로 둔 채 두었다.
- **`hbs_cli` 시험 대상 전부.** 병합한 트리에서 `.\tools\cargo.ps1 test -p hbs_cli --all-features --locked`를 돌려 모두 지어지고 통과했다.
  - lib 단위 154, bin `hbs` 5, 통합 대상 `hbs_cli` 441, doc 0. 실패 0, 무시 0이다.
  - 441에는 `fx_pause`, `fx_live`, `bench_run::interactive::live`가 든다.

**회차 1에서 한 일(그대로 남음).**
- F1: 타깃 상태는 이 실행의 기록에 든 `read` 줄만 센다. 실행의 시작이 앞의 것을 지운다.
- F2: 같은 멈춤의 들여다보기를 다시 보내는 `run.debug_inspection`. 다리, 클라이언트 `ClientEvent::Inspection`, 모델, 패널, 손 대화록 `manual.transcript`, 정책 이름, 「멈춤의 토큰」 글을 갖췄다.
- F3: 상한의 읽기 쪽 거절 시험.
- F4: 두 상한을 컴파일 때 단언으로 묶었다.
- F5: 벤치 대화형 시험(원천 `bench`, `bench/drive.rs`).
- 판단 2: 관측자 행의 낱말을 `판정 구간 시작 전`으로 바꿨다.
- 근거와 변이 확인은 회차 1 보고와 같다.

## 수용 기준별 근거

- **F6의 "병합한 트리의 모든 시험이 지어지고 통과".**
  - 짓기: 병합한 트리의 `cargo check --workspace --keep-going --all-targets --all-features --locked`가 `Finished`, 오류 0이다.
  - `hbs_cli`: 위의 154/5/441/0이 모두 ok다.
  - 엔진: `-- live haltclk` 필터로 12개가 ok다. FX-LIVE의 `live::*` 넷, FX-HALTCLK의 `fx_haltclk::*` 셋, 이름이 걸린 그 밖의 다섯이다.
  - 핵심 gate PASS. tests 단계가 고른 크레이트는 hbs_cli, hbs_engine, hbs_engine_client, hbs_runs, hbs_station, hbs_view_run, hbs_wire, hbstudio, hbs_simhost다.

## 설계 결정과 이유

- **병합 커밋 하나에 담았다.** 병합 해소(fx_pause의 필드)와 FX-HALTCLK에 맞춘 계약 글 한 줄을 병합 커밋 하나에 담았다. 필드 없이는 병합한 트리가 지어지지 않아서다. 회차 1의 병합 커밋(FX-ASK1의 `Ask` 갈래)과 같은 꼴이다.
- gate는 범위 파일의 base가 HEAD의 조상이어야 해서, 병합을 커밋한 뒤 그 커밋 그대로 돌렸다.

## gate 출력

```
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 2625 file(s) from 75 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 791 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것

- 회차 1과 같다.
  - 수동 호출의 답과 `run.debug_inspection` 사이의 순서는 정하지 않았다.
  - 동결된 `hbs_wire.md` 33절 표에는 새 메서드를 더하지 않았다.
- **소유자 확인 필요.** 실장비 벤치에서의 멈춤 들여다보기와 화면의 행은 확인하지 못했다.
- 이 회차의 `hbs_cli` 전체 시험은 병합 커밋 직전의 작업 트리에서 돌렸다. 그 뒤 바뀐 것은 문서 `hbs_cli.md` 한 줄뿐이고, 코드는 커밋 c96b3a99와 같다. gate는 그 커밋에서 돌렸다.

## 의존성과 lock 변경

없음

## 리드에게 요청

없음

REPORT FX-LIVE c96b3a998b143aba801bb0441dcfc124566beb9a gate=PASS
