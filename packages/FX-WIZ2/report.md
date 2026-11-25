# FX-WIZ2 보고
- rev: 16 | package: FX-WIZ2 | status: done
- branch: pkg/FX-WIZ2 | commit: e9698e24d98acc7e4a955d95218aa909c33904ae | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

## 변경 요약

지시의 목표마다 한 일(판정 「FX-WIZ의 요청에 대한 판정」 1~3):

- **요청 1 · 안전 위치: 고쳤다.**
  - `crates/hbs_view_bench/Cargo.toml`에 `hbs_catalog.workspace = true`를 더했다(판단 1). `Cargo.lock`은 `hbs_view_bench`의 의존 목록에 `hbs_catalog` 한 줄만 바뀌었다.
  - 마법사의 안전 위치 칸은 콤보박스다. 고른 타입의 `SafeDecl::ByRole` 위치를 파일 차례로 보이고, 기본 위치의 세부는 `기본`이다. 타입이 `Fixed`나 `None`이면 목록이 빈다.
  - 목록 밖 낱말은 역할 단계의 [역할 적용]이 `안전 위치 · 선택 · 쓸 수 없음(타입이 선언하지 않은 안전 위치 {s})`로 거부한다.
  - 시험: `hbs_view_bench`의 `setup::tests::declared_channels_and_safe_positions_are_picked_and_an_identity_without_a_query_is_refused`, `setup::tests::the_safe_positions_are_offered_with_the_default_marked`, `setup::tests::wizard_saves_only_declared_limits_and_stable_wiring_after_read_only_discovery`(데모 타입은 `Fixed`라 목록이 비고, `stopped`를 거부한다).
- **요청 2 · 끝점·채널과 기대 신원 항목: 고쳤다. 값을 싣는 자리만 판정과 다르다("계약과 다른 점" 1).**
  - 레지스트리 스냅샷이 기술 파일의 선언을 싣는다. 메서드 둘이다.
    - `RegistryReady::bench_driver_channels(&TypeName) -> Option<Range<u32>>`: `channels = { first, count }`.
    - `RegistryReady::bench_driver_identity(&TypeName) -> Option<&[Name]>`: `identify` 답이 캡처하는 이름을 답의 차례로 한 번씩 담는다. `identify = "none"`이면 `None`이다.
  - 새 파일 `crates/hbs_workspace/src/registry/drivers.rs`는 `hbs_bench`가 읽은 `Descriptor`에서 값을 옮기기만 한다.
  - 기대 신원 항목 칸은 그 이름에서 고른다. 세부는 `신원 항목 · {드라이버}`다.
    - 목록 밖 항목은 기대 신원 단계의 [다음]이 `기대 신원 항목 · 쓸 수 없음(드라이버가 선언하지 않은 신원 항목 {k})`로 거부한다.
    - 드라이버가 `identify = "none"`이면 `기대 신원 항목 · 쓸 수 없음(드라이버가 신원 질의를 선언하지 않음)`이다.
  - 끝점·채널 칸은 선언된 채널을 십진수 이름(`first`부터 `first + count - 1`까지, 설계 14의 `relay1.3`)으로 보인다. 세부는 `채널 · {드라이버}`다.
    - 목록 밖 글은 [역할 적용]이 `끝점·채널 · 선택 · 쓸 수 없음(드라이버가 선언하지 않은 끝점·채널 {r})`로 거부한다. 예: `9`, `03`, `0`, `ep1.3`. 채널을 선언하지 않은 드라이버면 비지 않은 글은 모두 거부한다.
    - 칸이 비면 전처럼 장비 이름만으로 배선한다.
  - 시험: `hbs_workspace`의 `registry::drivers::the_registry_carries_the_channels_and_identity_fields_each_descriptor_declares`, `hbs_view_bench`의 위 마법사 시험 둘.
- **요청 3 · 꺼진 단추의 이유를 한 함수로: 고쳤다.**
  - `assembly_register.rs`의 `bench_reason`을 지웠다. 팔레트의 벤치 행 가용성은 `BenchAction::unavailable(bench)`를 부른다.
  - 패널의 `안전 상태로` 라벨(`안전 상태로 · 쓸 수 없음(이유)`)도 이제 `BenchAction::MakeSafe.unavailable`을 부른다. 전에는 `safety_request_unavailable_in`을 직접 불렀고, 글은 같다. 그래서 패널의 꺼진 이유가 모두 이 함수에서 나온다.
  - 벤치 쪽은 FX-WIZ 때부터 이 함수를 불렀다.
  - 시험: `hbstudio`의 `fx_wiz::reasons::the_palette_the_panel_and_the_page_give_the_bench_panels_one_reason`.
- **변이(실제로 돌려 실패를 확인함):**
  - 팔레트가 이유를 따로 짓게 했다. 고치기 전의 `assembly_register.rs`를 되돌리고, 그 사본의 `벤치가 연결되어 있음`을 바꿨다 → `reasons` 시험이 `connected: palette 벤치: 벤치 설정`에서 실패한다.
  - `Route`를 `picks()`에서 뺐다 → 릴레이 시험이 실패한다.
  - 기본 표시를 지웠다 → 기본 표시 시험이 실패한다.
  - 선언하지 않은 신원 항목을 받게 했다 → 데모 마법사 시험이 실패한다(단계가 `Role`로 넘어감).
  - 채널 검사를 건너뛰게 했다 → 마법사 시험 둘이 실패한다.
  - 안전 위치 검사를 건너뛰게 했다 → 마법사 시험 둘이 실패한다.
  - 신원 항목의 중복 제거를 뺐다 → 작업공간 시험이 실패한다(`maker, model, serial, maker`).
- **고치기 전 코드에서의 결과:**
  - 새 마법사 시험은 실패한다. 칸이 글 칸이어서 아무 이름이나 받는다.
  - 작업공간 시험은 컴파일되지 않는다. `bench_driver_*`가 없다.
  - `reasons` 시험은 고치기 전에도 통과한다. FX-WIZ가 같은 판단을 두 벌 써 두어 팔레트와 패널의 글이 같았기 때문이다. 이 시험이 잡는 것은 두 벌이 어긋나는 변이다(위 첫 변이).

바꾼 파일:
- `crates/hbs_workspace/src/registry.rs`, 새 `src/registry/drivers.rs`, `tests/registry/mod.rs`(`mod drivers;`), 새 `tests/registry/drivers.rs`
- `crates/hbs_view_bench/Cargo.toml`, `src/setup.rs`, `src/lib.rs`(안전 상태로 라벨), `tests/setup/mod.rs`
- `crates/hbstudio/src/assembly_register.rs`(`bench_reason`과 그 부름만), `tests/fx_wiz/mod.rs`(`mod reasons;`), 새 `tests/fx_wiz/reasons.rs`
- `Cargo.lock`
- 계약 문서. 모두 걸린 절 곁에 두었고 파일 끝에 붙이지 않았다.
  - `hbs_view_bench.md`
    - 38.1 「꺼진 단추의 이유」 아래에 FX-WIZ2 항목을 더했다.
    - 38.2 FX-WIZ 절의 「이 판에 목록이 없는 칸」을 고쳤다.
    - 그 아래에 하위 절 「FX-WIZ2 · 기대 신원 항목, 끝점·채널, 안전 위치의 고르는 칸」을 더했다.
  - `hbs_workspace.md`: 「벤치 문서의 설정 (계약 38.3)」 아래에 하위 절 「FX-WIZ2 · 드라이버가 선언한 채널과 신원 항목」을 더했다.
  - `hbstudio.md`: FX-UI1b 절 4번 아래에 FX-WIZ2 항목을 더했다.
- 루트 `fixtures/`는 바꾸지 않았다.

## 수용 기준별 근거

1. **선언에서 고르는 목록과 그 단계에서의 거부.** 창 없는 gpui 시험이고, `BenchBarrier`가 상대라 장비·포트·프로세스가 없다.
   - 데모 팩: `demo.fan_ascii`(답 `DEMO,{serial}`, 채널 없음), `demo.fan`(`Fixed`). 시험은 `wizard_saves_only_declared_limits_and_stable_wiring_after_read_only_discovery`다.
     - 기대 신원 항목 목록은 `[("serial", "신원 항목 · demo.fan_ascii")]`이다.
     - `maker`는 기대 신원 단계에 남고 `기대 신원 항목 · 쓸 수 없음(드라이버가 선언하지 않은 신원 항목 maker)`를 보인다.
     - 역할 단계의 끝점·채널 목록과 안전 위치 목록은 빈다.
     - [역할 적용]은 칸의 차례로 거부한다: 끝점·채널 `1` → 그룹 `protection` → 안전 위치 `stopped` → 한계 종류 `torque`.
   - 예제 팩: `acme.relay8`(채널 1~8, `identify = "none"`). 타입은 고정 std 0.3.0의 `relay@1`이다(`open`·`closed`). 시험은 `declared_channels_and_safe_positions_are_picked_and_an_identity_without_a_query_is_refused`다.
     - 세 칸이 콤보박스다.
     - 신원 항목 목록은 비고, 적은 `serial`은 거부된다.
     - 채널 목록은 `1`~`8`(세부 `채널 · acme.relay8`)이고, 안전 위치 목록은 `open`, `closed`다.
     - `9`, `03`, `0`, `ep1.3`, `leave`는 거부된다.
     - `3`과 `open`으로 저장한 두 파일은 손으로 쓴 기대 바이트와 같다(`ign = "relay1.3"`, `safe = "open"`).
     - 팩 허용 기록은 시험이 쓴다. `fixtures/s2/digests/registry.txt`가 적은 `acme.relay8` 목록 다이제스트로 만든 신뢰 기록이다.
   - 기본 표시: `the_safe_positions_are_offered_with_the_default_marked`. 손으로 만든 `ByRole{halt, leave; 기본 leave}`를 두 언어로 본다. `None`이면 목록이 빈다.
   - 레지스트리: `the_registry_carries_the_channels_and_identity_fields_each_descriptor_declares`.
     - 예제의 relay8은 채널 `Some(1..9)`, 신원 `None`이다.
     - `fixtures/s8/multi_profile`의 `lab.dmm_scpi`는 채널 `None`, 신원 `maker, model, serial, firmware`다.
     - 답에 `{maker}`를 두 번 쓴 사본은 `maker, model, serial`이다.
     - 없는 id는 둘 다 `None`이다.
2. **팔레트·패널·벤치 쪽의 이유가 같은 함수에서 온다.** 시험은 `fx_wiz::reasons::the_palette_the_panel_and_the_page_give_the_bench_panels_one_reason`이다. 조립을 통해 보고, station 스냅샷은 손으로 게시한다.
   - 다섯 상태를 본다: 연결 안 됨, 응답 대기, 상태 모름, 연결됨, 안전 요청 대기.
   - 팔레트의 벤치 행 아홉의 이유가 `BenchAction::unavailable(현재 스냅샷)`의 `쓸 수 없음(이유)`와 같다. 켜진 행에는 이유가 없다(`None`).
   - 패널 단추와 벤치 쪽 단추 셋이 같은 글을 그린다. 패널 단추는 `<id>-unavailable:…`로 확인하고, `안전 상태로`는 라벨 `text:안전 상태로 · 쓸 수 없음(…)`로 확인한다.
   - 다섯 상태에서 함수의 여섯 이유를 모두 만난다.
3. **쓴 바이트가 FX-WIZ의 손 기준과 같다.**
   - 데모 마법사 시험이 `fixtures/s9/bench_wizard/board.dut.toml`, `desk.bench.toml`과 바이트로 견주고 통과한다.
   - `BenchSetup::compose`는 바꾸지 않았다.
4. **화면 글은 두 언어이고 새 상태 낱말은 없다.**
   - 새 글은 모두 `lang.label`이나 `ui_format!`의 짝이다. `surface::one_language`가 gate에서 통과했다.
   - 거부 글의 꼴은 FX-WIZ의 `{칸} · 쓸 수 없음({이유})` 그대로다.

새 화면 라벨(영어 / 한국어):
- 목록의 세부:
  - `Identity field · {driver}` / `신원 항목 · {드라이버}`
  - `Channel · {driver}` / `채널 · {드라이버}`
  - `Default` / `기본`
- 거부의 이유:
  - `Identity field {k} is not declared by the driver` / `드라이버가 선언하지 않은 신원 항목 {k}`
  - `The driver declares no identity query` / `드라이버가 신원 질의를 선언하지 않음`
  - `Endpoint or channel {r} is not declared by the driver` / `드라이버가 선언하지 않은 끝점·채널 {r}`
  - `Safe position {s} is not declared by the type` / `타입이 선언하지 않은 안전 위치 {s}`

## 설계 결정과 이유

1. **선언을 `RegistryReady`의 메서드로 실었다.**
   - `BenchDriverFields`의 정의는 `src/bench_document.rs`에, 다시 내보내기는 `src/lib.rs`에 있다. 둘 다 범위 밖이다.
   - 그래서 `RegistryReady`가 비공개 `drivers::Declared`를 `bench_drivers()`와 같은 차례로 쥔다.
   - 반환 타입은 이미 공개된 `Range<u32>`와 `&[Name]`이라 새 이름을 내보내지 않는다. 공개 표면은 더하기만 했다.
   - 같은 id의 선언이 둘이면 첫 선언의 것을 쓴다. 마법사의 `driver()`도 그렇게 고르고, 쓰기 함수는 그런 벤치를 거부한다.
2. **채널의 이름은 십진수다.**
   - 설계 14와 `hbs_driver_std`(`channel.to_string()`)가 그렇게 쓴다.
   - 친 글은 그 수의 십진 글과 같을 때만 받는다. 그래서 `03`은 거부된다.
   - 끝점 id(`hbs_driver_std`의 `ep{n}`)는 레지스트리가 선언한 값이 아니라 목록에 넣지 않았다.
3. **`identify = "none"`과 빈 목록을 가른다.** 질의가 없는 드라이버에 기대 신원을 적으면 확인할 수 없는 `expect`가 생긴다. 그래서 그 경우의 이유를 따로 보인다.
4. **[역할 적용]은 칸의 차례로 거부한다.** 차례는 역할 이름, 끝점·채널, 그룹, 안전 위치, 한계 종류다.
5. **기대 신원 값 칸은 그대로 두었다.** 탐색 단서를 보이고, 사람이 친 값을 받는다.
6. **패널의 `안전 상태로` 라벨도 한 함수를 부른다.** `BenchAction::unavailable`이고, 글은 전과 같다.
7. **목록은 FX-WIZ의 `offer`로 짓는다.** render에서 짓지 않는다. 채널은 최대 1,024개다.
8. **시험 도우미를 나눴다.** `rig`를 `rig_of(제품 자리, 프로젝트, 신뢰 기록)`으로 나눴다. 데모 `rig`가 쓰는 파일과 자리는 같다.

## gate 출력

```
[gate] Selection: owners of changed files [hbs_view_bench, hbs_workspace, hbstudio]; crate entries [hbstudio]; readers of changed files [hbstudio (docs/interfaces/hbstudio.md)]; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 5 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] Note: workspace-wide files changed (Cargo.lock); core mode still checks only the selection; the full gate covers the rest
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1661 file(s) from 50 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 408 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
     Running tests\hbs_workspace.rs (target\debug\deps\hbs_workspace-e11a327272c080cd.exe)
test result: ok. 353 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.45s
     Running unittests src\lib.rs (target\debug\deps\hbs_view_bench-9165f8bea977e9da.exe)
test result: ok. 26 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.63s
     Running tests\hbstudio.rs (target\debug\deps\hbstudio-d6ebe488e7194aaf.exe)
test result: ok. 265 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 40.91s
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

- 커밋 e9698e24의 트리에서 돌렸고, gate 뒤에 고친 것은 없다. 전체 출력은 `D:\hbstudio-wt\g1\target\fxwiz2\gate.txt`에 있다.
- 첫 gate는 clippy `type_complexity`로 실패했다. 원인은 `reasons.rs`의 상태 표 타입이었고, 타입 별칭으로 고친 뒤 다시 돌렸다.
- `git merge-tree`로 `main`과 지금의 `pkg/FX-CLEAN`(커밋 둘) 각각과 합쳐 보았다. 충돌이 없다.

## 계약과 다른 점, 남은 것

1. **값이 `BenchDriverFields`에 있지 않다.** 판정은 "`BenchDriverFields`가 싣는다"였다. 범위 때문에 같은 레지스트리 스냅샷의 메서드로 실었다. 판단 2의 "레지스트리 스냅샷에 싣기만 한다"는 지킨다. 이 사실은 `hbs_workspace.md`에 적었다.
2. **끝점 이름은 목록에 없다.** 레지스트리가 끝점을 선언하지 않기 때문이다.
   - 그래서 FX-WIZ 판에서 글로 받던 `ep1.3` 같은 배선을 이제 마법사가 거부한다.
   - 벤치 파일을 손으로 쓰면 여전히 쓸 수 있다.
3. **상태 표시줄·설정 창의 안전 단추는 그대로다.** `assembly.rs::sync_bench_chrome`은 `safety_request_unavailable_in`을 직접 부른다. `BenchAction::unavailable(MakeSafe)`도 같은 station 함수를 부르므로 판단이 두 벌은 아니다. 지시의 세 곳에 들지 않고 범위 밖이라 두었다.
4. **소유자 확인 필요:**
   - 세 콤보박스 목록의 모양: 채널이 많을 때의 스크롤, 세부 글(`채널 · …`, `신원 항목 · …`, `기본`)의 잘림
   - 역할 단계에서 보이는 거부 글의 길이
   - 실제 한글 입력기로 칠 때의 목록
5. **절차.** 변이를 확인하느라 자기 worktree의 파일을 잠시 바꿨다가 `target\fxwiz2\`의 사본으로 되돌렸다. .NET 호출에는 절대 경로만 썼다. main과 다른 worktree는 건드리지 않았고 둘 다 깨끗하다.

## 의존성과 lock 변경

- `crates/hbs_view_bench/Cargo.toml`: `hbs_catalog.workspace = true`를 더했다(판단 1, 뷰 → `@pure_data`).
- `Cargo.lock`: `hbs_view_bench`의 의존 목록에 `"hbs_catalog"` 한 줄. 외부 크레이트는 바뀌지 않았다.

## 리드에게 요청

1. **(선택) 값을 `BenchDriverFields`의 필드로 옮기기.** `crates/hbs_workspace/src/bench_document.rs`와 `src/lib.rs`를 범위에 둔 꾸러미가 필요하다. 그때 손으로 만드는 `tests/bench_document/mod.rs`도 고친다.
2. **판단 요청: 끝점의 선언.** 끝점은 레지스트리에 선언이 없다. `<장비>.<끝점>.<채널>` 꼴의 배선도 마법사에서 고르게 하려면, 기술 파일이나 매니페스트가 끝점 id를 선언하는 계약 변경이 필요하다.
3. **문서 2차:**
   - 설명서의 벤치 설정 마법사: 세 고르는 칸, 그 단계에서의 거부, `identify = "none"`
   - 팔레트의 벤치 이유가 패널과 같은 함수에서 온다는 것
   - `docs/spec/ux.md` 2.1의 벤치 설정 흐름 행

REPORT FX-WIZ2 e9698e24d98acc7e4a955d95218aa909c33904ae gate=PASS
