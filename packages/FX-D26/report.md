# FX-D26 보고
- rev: 16 | package: FX-D26 | status: done
- branch: pkg/FX-D26 | commit: dcc291c47b36692296fba6e002e341044cce0fdf | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

## 변경 요약

**fix.md의 항목별로 한 일**

- **F1 (고침).** `docs/interfaces/hbs_catalog.md`의 16.5.1 블록(제목부터 「시험」 항목까지)을 16.5의 동작·인자·읽기·필드·스트림·쌍둥이 키 표 뒤, 16.6 바로 앞으로 옮겼다. 이제 16.5.1에는 `protects`와 `armed`만 있다. 16.5의 그룹 문단은 여전히 16.5.1을 가리킨다. 본문 글자는 바꾸지 않았고 자리만 옮겼다.
- **F2 (고침).** `crates/hbs_engine/src/session.rs`의 `offers_watchdog`이 이제 `Result<bool, Detail>`을 낸다. 타입을 풀지 못한 역할은 세지도 빼지도 않는다. 무장을 `protection_unconfirmed`로 거부하고 글은 `<역할>: the type of the opened role is not known: <원인>`이다. `prepare`가 같은 경우에 쓰는 이유와 같다. 닫힌 쪽으로 실패하는 것은 그대로다.
  - 시험: `crates/hbs_engine/src/fixtures/kick_lane.rs`의 `a_role_whose_type_is_not_resolved_names_itself_not_the_kick_lane`.
    - 아홉 장비가 선언한 워치독을 모두 풀면 거부는 `kick_capacity`다.
    - 맞춘 역할 `supply8` 하나가 빠진 문맥으로 물으면 거부는 `protection_unconfirmed`이고 글이 `supply8: the type of the opened role is not known: `로 시작한다.
    - 공개 길로는 이 상태에 닿을 수 없다(`Engine::new`, `bench_session`, `Session::new`가 열린 역할을 모두 맞춘다). 그래서 `fixtures` 아래의 단위 시험으로 두었다.
  - 변이(돌려 봄): 옛 동작(풀지 못한 역할을 워치독으로 셈)에서 이 시험이 실패했다.
- **F3 (고침).**
  - **판단 자리 옮김.**
    - 하드웨어 보호 판단을 역할을 묶는 자리(`bench::execute`의 `bind`)에서 그 타입으로 한 번 하고, 새 필드 `Route::hardware`에 둔다.
    - 관찰(`observation::opened`)은 그 값만 읽는다. 레지스트리 인자를 없앴고 `interactive.rs`도 그만 넘긴다.
    - 묶인 경로가 없는 역할은 보호를 알지 못하므로 소프트웨어 한계뿐으로 본다. 그런 역할은 바인딩이 만들지 않는다.
  - **실패 방식 3.** 첫 회차의 오류 `No device type of the opened role` / `열린 역할 …의 장비 타입 없음`은 없앴다. 바인딩이 이미 타입을 찾은 뒤라 지날 수 없는 길이었다.
  - **부르는 자리의 시험.** `crates/hbs_cli/tests/bench_run/interactive/declared_groups.rs`의 둘이다.
    - 손 팩 `fixtures/s7/d26/`을 프로젝트 팩으로 허용하고, 실제 `hbs-driver-std.exe`와 루프백 재생 상대(127.0.0.1)로 연결한다. 타입은 `example.psu@1`이다. 그룹 `guard`는 `protects = "hardware"`이고 동작 `cap`이 있다. 그룹 `protection`은 선언이 없고 동작 `trim`이 있다.
    - `a_declared_hardware_group_of_another_name_is_the_device_protection`: 드라이버 그룹이 `["guard"]`다. `software_only` 근거가 없고, 보호 되읽기는 거짓이다(`cap`의 확인 읽기를 기술 파일이 선언하지 않는다).
    - `an_ordinary_group_named_protection_leaves_the_software_only_bound`: 드라이버 그룹이 `["protection"]`다. `rail.vbat`의 `software_only` 근거가 서고, 되읽기는 참이다.
  - **변이(돌려 봄, 되돌렸다).**
    - 관찰의 판단을 이름 `protection`으로 되돌림(실패 방식 1): 둘 다 실패. guard 쪽은 `software_only`가 생기고 protection 쪽은 사라진다.
    - `bind`의 되읽기 필터를 이름 `protection`/`watchdog`으로 되돌림(실패 방식 2): 둘 다 실패. guard 쪽은 참, protection 쪽은 거짓이 된다.
  - 기술 파일은 그룹마다 하나다(`guard.driver.toml`, `protection.driver.toml`). 드라이버가 제공하지 않는 그룹의 멤버 템플릿은 팩 검사가 `template-type`으로 거부하기 때문이다. 시험이 그 그룹의 것을 `psu.driver.toml`로 복사한다.
  - `crates/hbs_cli/tests/gate/rehearsal.rs`(lib 시험으로 포함된다)의 `Route` 글자에 `hardware: false`를 넣었다. 끝점이 그룹을 보고하지 않기 때문이다. 첫 gate가 이 컴파일 오류를 잡았다.
- **R1 (고침).** `crates/hbs_workspace/tests/trust/mod.rs` 70행의 기대를 `68cab0fd…`에서 `f70005a39299c0bafd2686ffee176a5aa9eb91c204f6bd2135068617fe72a26c`로 바꿨다. 손 계산의 출처를 주석으로 달았다. 이 값은 `hbs_files.md` 29.2절의 정렬한 세 줄(`pack demo 0.2.0 …`, `pack std 0.6.0 sha256:25be8f88…`, `pin demo.fan 1`)을 Git Bash `sha256sum`으로 센 것이고, 검토도 같은 값을 냈다. gate가 `hbs_workspace`를 지어 `trust::exact_pin_and_machine_record_control_user_admission_without_changing_product_trust`가 통과했다.
- **R2 (고침).** `docs/interfaces/hbs_knowledge_mcp.md` 「지식 판 2의 멤버」 표의 `devices` 행에 선택 멤버 `protections`와 그 꼴을 적었다. 그 아래에 「판 2의 넓힘」 문단을 더했다.
  - 문서 첫머리의 "형식에 없는 필드는 오류" 규칙은 그대로다.
  - 이 넓힘부터의 독자는 `protections`를 형식의 멤버로 받고, 다른 모르는 멤버는 지금처럼 오류다.
  - 넓힘 전의 독자는 그것을 거부한다. 다만 같은 빌드가 쓰고 읽어서 그 길은 생기지 않는다.
  - 지금 손 기준의 바이트는 그대로다.
  - `hbs_wire.md`의 해당 줄은 "요청했다"를 "적는다"로 바꿨다.
- **R3 (고침).**
  - **`hbs_engine.md` 17.15.1에 6 「선언이 없는 타입의 무장」을 더했다**(시험 항목은 7로 밀렸다). 내용은 다음과 같다.
    - 엔진은 타입 팩의 제품 상태로 역할을 거부하지 않는다. 보는 것은 드라이버 팩의 상태와, 보호를 선언한 그룹을 쓰는 타입의 팩뿐이다.
    - 보호를 선언하지 않은 타입은 보호·워치독 없이 소프트웨어 한계로 무장된다. 표와 맞지 않아 `ProductUnverified`인 std의 0.3.0·0.5.0 supply도 여기에 든다.
    - 벤치 호스트는 `software_only` 근거를 단다. 신뢰하지 않는 타입의 동작은 `energize` 이상으로 다룬다. 무인 허가는 `permit_watchdog_missing`이다.
    - 예전의 `pack_not_allowed`는 이름 기반 선택이 만든 우연이었다.
  - 같은 절 3(kick 용량)을 F2대로 고쳤다. `safety-gate.md` 「무장 결정」 행에 같은 사실을 적었다.
  - **첫 회차 보고의 문장을 바로잡는다.** "동결 입력은 `ProductUnverified`라 실장비 무장에 쓰이지 않는다"는 코드보다 강했다. 맞는 사실은 다음과 같다. 동결 입력의 supply는 선언이 없다. 그래서 그 제품 자리로 무장하면 보호·워치독을 쓰지 않고 소프트웨어 한계로 무장된다. 이때 `software_only` 근거와 무인 허가의 `permit_watchdog_missing`이 그 사실을 드러낸다.

**바꾼 파일(이 회차)**
- 코드
  - `crates/hbs_engine/src/session.rs`
  - `crates/hbs_engine/src/fixtures/mod.rs`, 새 `crates/hbs_engine/src/fixtures/kick_lane.rs`
  - `crates/hbs_cli/src/bench/{execute,observation,interactive}.rs`
- 시험
  - `crates/hbs_cli/tests/bench_run/interactive.rs`(`mod declared_groups;`), 새 `crates/hbs_cli/tests/bench_run/interactive/declared_groups.rs`
  - `crates/hbs_cli/tests/gate/rehearsal.rs`
  - `crates/hbs_workspace/tests/trust/mod.rs`
- 문서: `hbs_catalog.md`(F1), `hbs_engine.md`, `safety-gate.md`, `hbs_cli.md`(「벤치 호스트의 보호 선언」: `Route::hardware`, 없앤 오류 길, 새 시험), `hbs_knowledge_mcp.md`, `hbs_wire.md`
- fixture: 새 `fixtures/s7/d26/`의 다섯 파일(`pack.toml`, `types/psu.type.toml`, `guard.driver.toml`, `protection.driver.toml`, `rig.dut.toml`, 모두 손으로 썼다)과 `fixtures/README.md`의 새 절 「s7/d26」.

## 수용 기준별 근거

- **첫 회차의 근거는 그대로다**(report-r1.md: 수용 기준 1~5와 공통 4절).
- **이 회차가 더한 것.**
  - 수용 기준 1·2의 벤치 쪽을 부르는 자리에서 본다: `declared_groups`의 두 시험.
  - kick 용량의 거부 이유: `kick_lane`.
  - 병합 조건: `hbs_workspace` trust 시험이 gate에서 통과했다.
- **이 회차의 다이제스트.** 새로 센 값은 없다. `f70005a3…`는 첫 회차에서 손으로 센 값이다(해시한 글은 `D:\hbstudio-wt\n2\target\fxd26\new-registry.txt`). 새 fixture `fixtures/s7/d26/`은 다이제스트를 지니지 않는다.

## 설계 결정과 이유

1. **F3: 판단을 바인딩 자리로 옮겼다.** 관찰이 레지스트리를 받아 타입을 다시 찾던 길은 바인딩이 이미 찾은 타입을 다시 찾는 것이었다. 그래서 실패 길을 시험으로 지날 수 없었다. 같은 판단을 타입이 있는 자리에서 한 번 하고 경로에 두니 오류 길과 중복 조회가 함께 없어졌다. 판단 함수(`protects_hardware`)와 그 단위 시험은 그대로다.
2. **F3의 시험은 실제 바이트로 했다.** 실제 드라이버와 루프백 재생 상대, 손 팩으로 했다. 단위 시험만으로는 부르는 자리를 이름으로 되돌린 것을 잡지 못한다(검토의 지적). 두 경우가 서로의 반대 방향을 맡아, 두 변이(관찰, 되읽기)가 각각 두 시험 모두에서 실패한다.
3. **F2의 거부 이유는 `protection_unconfirmed`다.** `prepare`가 같은 원인(`cx.kind` 실패)을 그 이유로 거부하므로 맞췄다. 고정된 거부 이유 표에 새 철자를 더하지 않았다.

## gate 출력

```
[gate] Selection: owners of changed files [hbs_catalog, hbs_cli, hbs_engine, hbs_files, hbs_wire, hbs_workspace]; crate entries [hbs_cli, hbs_simhost, hbs_engine_client, hbs_engine, hbs_record, hbs_wire, hbs_files, hbs_catalog, hbs_bench, hbs_plan, hbs_knowledge_mcp, hbs_run_store, hbs_workspace]; readers of changed files [hbs_catalog (docs/interfaces/hbs_catalog.md, fixtures/s7/csv/std.digests, packs/std/types/supply.type.toml), hbs_files (fixtures/s7/csv/std.digests), hbs_view_source (fixtures/s7/csv/std.digests)]; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 17 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 2815 file(s) from 63 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 790 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

- 통과한 트리를 그대로 커밋했고, 작업 트리는 깨끗하다.
- 로그는 `D:\hbstudio-wt\n2\target\fxd26\gate5.log`다. 시험 3181개가 통과했고 실패는 0이다. `kick_lane`, `declared_groups`의 둘, `hbs_workspace` trust를 포함한다.
- 앞의 gate(`gate4.log`)는 clippy에서 `rehearsal.rs`의 `Route` 글자에 새 필드가 빠져 실패했고, 위와 같이 고쳤다.
- 보고한 커밋 `368223bb`는 다시 쓰지 않았다. 이 회차의 커밋은 그 위에 더한 `dcc291c4` 하나다.

## 계약과 다른 점, 남은 것

1. **gate가 gpui 크레이트를 짓는다.** 이 회차에는 범위가 `hbs_workspace`를 더했고, gate가 `hbs_workspace`와 `hbs_view_source`(`std.digests`를 읽음)를 지어 시험했다(통과). 내가 직접 부른 cargo에는 gpui 크레이트가 없었다.
2. **G 차선의 무장 화면 시험**(`hbs_view_bench` 등)은 판정대로 병합 뒤 main의 `--no-fail-fast`와 전체 gate가 본다.
3. **첫 회차 보고의 바로잡음**은 위 R3에 적었다.
4. **소유자 확인 필요:** 없음.

## 의존성과 lock 변경

없음. 이 회차에는 보호 경로를 바꾸지 않았다.

## 리드에게 요청

없음.

REPORT FX-D26 dcc291c47b36692296fba6e002e341044cce0fdf gate=PASS
