# FX-WIZ2 벤치 설정 마법사의 남은 고르는 칸과 이유 하나

## 문제

FX-WIZ가 마법사를 단계로 나누고 칸을 고르는 칸으로 바꿨다. 아래 칸은 그 꾸러미의 범위 밖이라 글 칸으로 남았다(`packages/FX-WIZ/report.md`의 "리드에게 요청" 1~3, 판정 「FX-WIZ의 요청에 대한 판정」).

- **안전 위치.** `hbs_view_bench`가 `hbs_catalog`에 의존하지 않는다. 그래서 고른 타입의 `SafeDecl::ByRole` 위치를 가를 수 없고, 목록 밖 낱말을 거부하지 못한다.
- **끝점·채널과 기대 신원 항목.** 레지스트리의 `hbs_workspace::BenchDriverFields`에 드라이버가 선언한 채널(`channels = { first, count }`)과 신원 필드(`identify.reply`의 이름)가 실리지 않는다.
- **꺼진 단추의 이유가 두 함수다.** `hbstudio/src/assembly_register.rs`의 `bench_reason`과 `hbs_view_bench::BenchAction::unavailable`이 같은 판단을 따로 한다.

## 목표

1. 마법사의 안전 위치 칸이 고른 타입의 선언 위치(기본 표시 포함)에서 고르는 콤보박스다. 목록 밖 낱말은 역할 단계에서 거부된다.
2. 끝점·채널과 기대 신원 항목이 드라이버의 선언에서 고르는 칸이다. 목록 밖 값은 그 단계에서 거부된다.
3. 꺼진 단추의 이유가 한 함수(`BenchAction::unavailable`)에서 온다. 팔레트, 패널, 벤치 쪽이 그것을 부른다.

## 판단 (주도 세션)

1. **의존.** `crates/hbs_view_bench/Cargo.toml`에 `hbs_catalog`(워크스페이스 의존)를 더한다. 계층(뷰 → 순수, `layers.json`의 `@pure_data`)이 이미 허용한다. 범위 파일의 `protected` 줄이 그 파일 하나를 연다. `Cargo.lock`이 바뀌면 그것도 보고에 적는다.
2. **이름의 출처는 선언뿐이다.** 기술 파일의 선언을 `hbs_bench`가 이미 읽는다. 작업공간은 그것을 레지스트리 스냅샷에 싣기만 한다. 이름에서 뜻을 짓지 않는다.
3. **쓰기는 그대로다.** 벤치 파일을 쓰는 `BenchSetup::compose`의 바이트는 FX-WIZ의 손 기준(`fixtures/s9/bench_wizard/`)과 같다.

## 필독

- `AGENTS.md`(경로는 절대 경로만 쓴다. PowerShell의 .NET 호출(`[IO.File]` 따위)은 현재 폴더가 main일 수 있다)
- `D:\hbstudio-wt\coord\packages\FR\fix-common.md`(공통 규칙). 계약 문서의 절은 파일 끝에 붙이지 않는다.
- `packages/FX-WIZ/report.md`, `packages/FX-MON/report.md`(이름을 고르는 칸, `names::safe_positions`)
- `docs/interfaces/hbs_view_bench.md`(설정 마법사의 단계), `hbs_workspace.md`(레지스트리 스냅샷, `BenchDriverFields`), `hbs_bench.md`(기술 파일의 `channels`, `identify`), `hbstudio.md`
- `docs/architecture/dependencies.md`, `tools/policy/layers.json`(뷰의 의존)

## 범위

- 범위 파일의 경로다.
- 같은 때 FX-CLEAN(g2)이 `hbs_plan`, `hbs_workspace`, `hbs_runs`, `hbstudio`의 `assembly_commands.rs`·`assembly_register.rs`를 고친다. 이 꾸러미는 `hbs_workspace`에서는 레지스트리 스냅샷의 `BenchDriverFields`만 고친다. `assembly_register.rs`에서는 `bench_reason`만 고친다.
- `hbstudio`의 새 시험은 `tests/fx_wiz/` 아래 새 하위 모듈로 둔다. `tests/hbstudio.rs`는 고치지 않는다.

## 수용 기준

공통 규칙 4절. 더해서:

1. 마법사의 안전 위치, 끝점·채널, 기대 신원 항목 칸이 선언에서 고르는 목록을 보이고, 목록 밖 값을 그 단계에서 거부한다. 창 없는 gpui 시험으로 본다.
2. 팔레트, 패널, 벤치 쪽의 꺼진 이유가 같은 함수에서 온다는 것을 시험이 본다.
3. 마법사가 쓴 바이트가 FX-WIZ의 손 기준과 같다.
4. 새 화면 라벨은 두 언어다. 새 상태 낱말은 없다.

## 보고

`D:\hbstudio-wt\coord\packages\FX-WIZ2\report.md`
