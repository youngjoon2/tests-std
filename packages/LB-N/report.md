# LB-N 보고
- rev: 23 | package: LB-N | status: done
- branch: pkg/LB-N | commit: ba3ffade39f36746e05c38c41344334a258a30e7 | gate: PASS

> 주도 세션이 옮김(요약).

## 변경 요약
- **hbs_bench.**
  - `decode_bench`가 `schema` 1과 2를 읽는다. 판 2에서는 `address`가 선택이다.
  - `decode_bench_local`, `layer_bench`를 구현했다. 이 모듈의 골격은 지웠다. `BenchKind::NotInThisStage`는 suite가 아직 쓴다.
- **hbs_files.** `read_bench_layers`, `bench_local_beside`를 구현했다. 「없음」은 `NotFound`뿐이다. `FileKind`·`InputClass::BenchLocal`을 더했다.
- **hbs_record.** `RECORD_VERSION = 5`, 판 1~5를 읽는다. `InputKind::Bench`·`BenchLocal`과 `DeviceIdentity::layer`를 더했다. 판 5 앞의 머리에 이것들이 있으면 거부한다.
- **hbs_wire.** `BenchFiles::bench_local`, `EvidenceSource::BenchLocal`, `EvidenceAbsence::NoAddress`, `BENCH_LOCAL_MISMATCH`를 더했다. `bench_local.path`는 가린다.
- **hbs_cli.** `bench/layers.rs::load`가 두 층을 한 번 읽어 합친다. 쓰는 곳: probe, safe, run, 엔진의 사전 점검·연결·세션 실행·recover.
  - 첫 줄 `hbs: 벤치 로컬 층: …`과 오류 세 줄을 쓴다.
  - 주소가 없는 장비:
    - 실행: 사전 점검에서 거부한다(`no-address`, 종료 2).
    - 탐침: 그 장비의 줄만 쓰고 묻지 않는다.
    - 안전화: 기록부 항목을 맞추지 않는다.
    - 연결: 아무것도 열지 않고 거부한다.
    - 관찰: 근거 `no_address`.
- **그 밖.** `DeviceKey::for_device`가 `Option`을 돌려준다. `hbs_plan`은 주소 없는 장비를 `NotChecked`로 본다. station은 `bench_local: None`을 보낸다(LB-G가 채운다). 새 프로젝트와 예제의 `.gitignore`에 `*.bench.local.toml` 줄을 더했다.
- **문서.** 계약 열 개, 기능 사양서 FS-DUT-11, 코드 지도, `runtime.md`, 설명서 「벤치의 로컬 층」.

## 수용 기준별 근거
- DRAFT-2 1.6의 다섯을 시험이 본다.
  - 허용 밖 키: `expected.diag`를 그대로 맞춘다.
  - 주소 없음: `tests/lb_n` 셋(잠금 없음, 드라이버 없음, 묻지 않음).
  - 지문과 잠금 키: `the_local_expect_changes_the_fingerprint_and_the_address_the_lock_key`.
  - 기록 머리: 실행 거절의 실제 머리, 코덱, 접기.
  - 읽지 못한 로컬 층: 넷.
- s11의 손 바이트는 그대로 읽었다. 계약과 어긋난 곳은 없었다.
- 포트와 TCP는 쓰지 않았다.

## gate 출력
```
[gate] PASS (core: inputs, toolchain, paths, format, links, vendor, layers, scans, dependencies, clippy, tests)
```
앞의 두 번은 부하에서 떨어졌다: `shipped_templates_…`, `an_internal_failure_while_a_run_is_held_ends_the_engine_with_4`.

## 계약과 다른 점, 남은 것
- `.gitignore`는 지시대로 LB-N이 넣었다(계약은 LB-G로 적었다).
- **LB-G의 몫.** 앱이 로컬 층을 읽어 `bench_local`로 보내는 일이다. 그 전에는 앱에서 로컬 층이 있는 벤치를 엔진이 `bench_local_mismatch`로 거부한다. 공용 층만으로 진행하지는 않는다.
- 장비를 실제로 연 벤치 실행의 머리는 시험이 없다.
- 수동 세션 기록의 `inputs`에는 벤치 층이 없다.
- **사고.** 첫 `cargo test` 한 번이 `D:\hbstudio`에서 돌았다. main의 hbs_bench 시험이었고 `D:\hbstudio\target`에 산출물만 생겼다. 소스는 그대로다.

## 리드에게 요청
1. `interfaces.md` 165·167·169행의 상태와 이어받기 안내를 고쳐 달라.
2. 부하에서 흔들린 시험(`pack_commands`, `engine_control::serve_tests`, `fx_brk::debug`, `stage6::author`, `run::real`)을 판정해 달라.

## 안전 검토가 볼 곳 (차례대로)
1. `hbs_files/src/bench_layers.rs` `read_bench_layers`
2. `hbs_bench/src/local.rs` `layer_bench`
3. `hbs_cli/src/bench/layers.rs` `load`, `client_saw`
4. `bench/selection.rs` `read`, `current`, `load`
5. `bench/execute.rs`: `unaddressed`, `no_address`, `Declarations::prepare`, `bind`의 `identity_of`, `OpenEvidence::fingerprint`
6. `bench/connection.rs` `open_request`, `DriverHost::start`(잠금 키), `bench/bus_open.rs`, `machine.rs` `RecoveryPlan`
7. `bench/recovery.rs` `recover`
8. `bench/observation.rs` `preflight`
9. `run.rs` `Destination::bench`
10. `hbs_machine_store` `DeviceKey::for_device`

REPORT LB-N ba3ffade39f36746e05c38c41344334a258a30e7 gate=PASS