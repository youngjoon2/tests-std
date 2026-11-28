# STD-TEXT 보고
- rev: 19 | package: STD-TEXT | status: done
- branch: pkg/STD-TEXT | commit: a57ce034db3021837588c322ddc60e52f3c4ad12 | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

## 변경 요약

- 지금 제품 std를 0.7.0이라고 하던 글을 0.7.1로 고쳤다. 고친 곳은 주석 하나, 계약 셋, 코드 지도 하나, 설명서 둘이다. 타입 파일 여섯과 쌍둥이는 0.7.0의 바이트라는 사실은 남겼다.
- 기능 사양서 FS-UI-10에 창의 바깥 모서리를 더했다(ADR 0049, `app_window::open`, J16). 기능 ID와 제목 줄은 그대로다.
- 목표 3으로 더 찾아 고친 것이 둘이다.
  - `hbs_sim.md` 10절: "제품 std 0.7.0의 `supply`가 그렇게 적는다"
  - 코드 지도 `app.md`의 `hbs_view_settings` 절: 설정 창을 `cx.open_window`로 연다는 글. 지금은 바깥 모서리를 각지게 하는 한 곳 `app_window::open`을 지난다.
- 코드는 `crates/hbs_catalog/src/pack.rs`의 문서 주석 한 줄만 바꿨다. 절 제목은 하나도 바꾸지 않았다.

## 수용 기준별 근거

### 1. 자리마다 고친 것과 확인한 코드

확인한 사실(base `96592c3`의 트리):

- `packs/std/pack.toml`: `version = "0.7.1"`, `license = "MIT OR Apache-2.0"`. 차례는 `id`, `version`, `host_api`, `license`, `files`(여덟), `[[type]]` 여섯이다.
- `crates/hbs_files/src/product.rs`: `PRODUCT_PACK_TABLE`가 `std`, `0.7.1`, `sha256:4d08d542…939e9` 한 줄이다.
- `hbs_catalog.md` 17.7절: 0.7.1이 바꾼 것은 `pack.toml`의 두 줄뿐이다. 타입 파일 여섯과 `csv-map.toml`은 0.7.0의 바이트다.
- `crates/hbstudio/src/app_window.rs`: `open`이 gpui의 `App::open_window`를 부른다. root view를 짓기 전에 Windows 대상에서 `corners::square`를 부르고, 그 함수가 `DWMWA_WINDOW_CORNER_PREFERENCE` = `DWMWCP_DONOTROUND`를 준다. 결과는 보지 않는다.
- `crates/hbstudio/src/assembly_window.rs`: 143행(주 창)과 442행(설정 창)이 `crate::app_window::open`으로 연다. `git diff --stat b4e92373 HEAD -- crates/hbstudio`의 출력이 없으므로 `b4e9237` 뒤로 그 코드는 바뀌지 않았다.
- 소유자 확인 J16: `docs/process/handover.md` 3.1에 있다.

| 목표 | 자리 | 전 | 후 | 확인한 코드 |
|---|---|---|---|---|
| 1 | `crates/hbs_catalog/src/pack.rs` 36행, `PackState::Product`의 문서 주석 | "the shipped std 0.7.0." | "the shipped std 0.7.1."(주석만) | `product.rs`의 `PRODUCT_PACK_TABLE` |
| 1 | `docs/architecture/code-map/io.md` 1048행, `packs/std` 표의 `pack.toml` 행 | `version = "0.7.0"`, `license` 없음 | `version = "0.7.1"`, `license = "MIT OR Apache-2.0"`(ADR 0048 링크). 덧붙인 글: "0.7.1이 바꾼 것은 이 파일의 `version`과 `license`뿐이고, 아래 타입 파일 여섯(그 쌍둥이 포함)과 `csv-map.toml`은 0.7.0의 바이트다" | `packs/std/pack.toml`, `hbs_catalog.md` 17.7 |
| 1 | 같은 파일 1058행, 「고칠 때」 | "개정의 선례 … 17.4~17.6절" | "17.4~17.7절" | `hbs_catalog.md`의 `### 17.7` |
| 1 | 같은 파일 3행, 머리 문장 | "main `20eff48` 기준" | 예외를 적은 문장을 더했다: 위 두 곳은 main `1b556ee`의 트리로 맞췄다(`app.md` 머리의 선례) | 위와 같다 |
| 1 | `docs/interfaces/hbs_cli.md` 2157행 | "지금 판 0.7.0에도 … 0.7.0은 쌍둥이의 줄만 바꿨다, `hbs_catalog.md` 17.6절" | "지금 판 0.7.1에도 … 0.7.0은 쌍둥이의 줄만, 0.7.1은 매니페스트의 판과 라이선스만 바꿨다, `hbs_catalog.md` 17.6절, 17.7절" | 위와 같다 |
| 1 | `docs/interfaces/hbs_engine.md` 1521행 | "지금 판 0.7.0에도 … (0.7.0은 쌍둥이의 줄만 바꿨다, 17.6절)" | hbs_cli.md와 같은 글. 절 번호 앞에 `hbs_catalog.md`를 적었다 | 위와 같다 |
| 1 | `docs/manual/README.md` 2685행 | "이 판이 아는 std(0.7.0)" | "이 판이 아는 std(0.7.1)" | 위와 같다 |
| 1 | 같은 파일 3748행 | "std 팩 0.7.0의 `supply` 쌍둥이는 전류 제한을 위의 `case`로 적습니다." | "std 팩의 `supply` 쌍둥이는 0.7.0부터 전류 제한을 위의 `case`로 적습니다(이 판이 싣는 std 0.7.1의 `supply`는 0.7.0의 것 그대로입니다)." 판단은 「설계 결정과 이유」 | 위와 같다 |
| 2 | `docs/spec/functional-spec.md` FS-UI-10 「규칙과 한계」 | 상자의 모서리(ADR 0046)만 | 창의 바깥 모서리를 더했다(main `076b1d2`, ADR 0049). 모든 창(주 창, 설정 창)이 `app_window::open`(`hbstudio`)에서 DWM 속성 "둥글게 하지 않음"을 받는다. 바꾸는 것은 모서리뿐이다. 거절되거나 속성을 모르는 OS(Windows 10)에서도 창은 열린다 | `app_window.rs`, `assembly_window.rs` |
| 2 | 같은 기능 「검증」 | 상자 모서리의 시험 둘 | 창의 바깥 모서리도 수용 항목 없음. 시험: `crates/hbstudio/tests/win_corner/mod.rs`, `app_window.rs`의 단위 시험. 실물 창은 소유자 확인 필요(J16, 이어받기 안내 3.1절 링크) | `tests/win_corner/mod.rs`, `app_window.rs`의 `#[cfg(test)]` |
| 2 | 같은 기능 「근거」 | ux.md 2·12절, zed-reference | ux.md 9절, `hbstudio.md`의 「창의 바깥 모서리 (꾸러미 WIN-CORNER, ADR 0049)」를 더했다 | `ux.md` 1229행의 [요구], `hbstudio.md` 1204행 |
| 2 | 같은 기능 「크레이트」 | `hbs_ui`, `hbs_shell` | `hbstudio`를 더했다 | `app_window.rs` |
| 3 | `docs/interfaces/hbs_sim.md` 562행(10절) | "제품 std 0.7.0의 `supply`가 그렇게 적는다, `hbs_catalog.md` 17.6절" | "제품 std의 `supply`가 0.7.0부터 그렇게 적는다(지금 판 0.7.1의 `supply`는 0.7.0의 파일 그대로다), `hbs_catalog.md` 17.6절, 17.7절" | 위의 std 사실 |
| 3 | `docs/architecture/code-map/app.md` 964행(`hbs_view_settings`의 「자리」) | "`Assembly::open_settings_window`가 `cx.open_window`로 창과 …" | "… 창을 여는 한 곳 `app_window::open`(바깥 모서리를 각지게 묻는다, ADR 0049, #hbstudio)으로 창과 …" | `assembly_window.rs` 442행 |
| 3 | 같은 파일 3행, 머리 문장의 예외 | `hbstudio` 절과 표의 조립·합 행 | 「`hbs_view_settings` 절의 설정 창을 여는 자리」를 예외에 더했다 | 위와 같다 |

#### 찾았지만 고치지 않은 곳

찾은 방법:

- `git grep "0\.7\.0"`으로 트리 전체(동결 `fixtures/s4` 밖)를 찾았다.
- `git grep -E "std[^a-z]{0,6}0\.[0-9]|0\.[4-7]\.[0-9]"`로 범위 안의 문서와 README, 이어받기 안내, 설계 16장, architecture를 찾았다.
- "shipped / ships / this build … std" 꼴로 크레이트 주석을 찾았다.
- `둥글|둥근|rounded|open_window|DWM`으로 창의 모서리를 찾았다.

| 자리 | 판단 |
|---|---|
| `hbs_sim.md` 373행 「제품 std의 전원(0.7.0, 꾸러미 FX-STD7)」 | 개정의 이름(판과 꾸러미)을 단 문단 머리다. 본문 "제품이 싣는 std `supply`가 이 꼴로 …"는 0.7.1에서도 참이다(같은 파일) |
| `hbs_sim.md` 579행 "FX-STD7이 제품 std 0.7.0으로 했다" | 이력 |
| `hbs_catalog.md` 837, 888, 1041~1102, 1879행 | 이력과 개정의 이름. LIC가 17.5·17.6절의 "지금" 글을 이미 맞췄다 |
| `hbs_files.md` 869~872행 | 이미 0.7.1이다(869행 기대 표). 871행은 0.7.0 개정의 항목이다 |
| `docs/architecture/code-map/README.md` 303행 "`034b6ed` FX-STD7(std 0.7.0: …)" | 범위 밖이고 이력이다(지난 개정의 예) |
| `hbs_catalog`의 `src/fixtures/std_pack.rs` 108·151행, `tests/hbs_catalog.rs`, `tests/protects`, `tests/std_limit`, `hbs_cli/tests/fx_std7` 4행, `hbs_sim/tests/shipped_supply` 2행, `fixtures/s9/twin`의 주석 | 범위 밖이다. LIC가 개정의 이름이나 옛 판의 사실로 판단해 남겼다 |
| `docs/manual/README.md` 3758행 "제한 안에서 도는 실행은 0.6.0과 같습니다" | 앞 판과의 비교이고 참이다 |
| 창의 모서리 | 창의 바깥 모서리가 둥글다고 적은 글은 찾지 못했다. 설계 10장 30행, `ux.md` 128행, `hbs_ui.md`, `app.md` 479행은 상자의 모서리이고 참이다. 관련된 곳은 둘이다. 하나는 `app.md` 964행으로, 설정 창이 그 한 곳을 지나지 않는다고 읽혀 고쳤다. 다른 하나는 범위 밖인 `hbstudio.md` 587·588행으로, 시험 조립의 `App::open_window`를 적는다(리드에게 요청 2) |
| `functional-spec.md` 4.4절(소유자가 눈으로 볼 것) | 고치지 않았다. 표가 수용 항목 단위이고, 상자의 모서리(ADR 0046)도 그 표에 없다. J16은 FS-UI-10의 「검증」에 적었다 |

### 2. 상대 링크

- 고친 Markdown 일곱 파일 전체에 대해 상대 링크를 스크립트로 확인했다. 스크립트는 `<세션 scratchpad>\STD-TEXT\links.js`이고 `node.exe`로 돌렸으며 커밋하지 않았다. 이 꾸러미가 더한 줄만이 아니라 파일 전체를 보았다.
- 대상 파일: `app.md`, `io.md`, `hbs_cli.md`, `hbs_engine.md`, `hbs_sim.md`, `docs/manual/README.md`, `functional-spec.md`
- 보는 것:
  - 링크가 가리키는 파일이 있는가.
  - 앵커가 있으면, 그 파일의 제목을 GitHub 꼴의 이름으로 바꾼 것 가운데 하나인가. 같은 이름은 `-1`, `-2`를 붙여 센다. 코드 블록과 인라인 코드는 뺀다.
- 결과: `links checked: 1830, broken: 0`.
- 스크립트가 깨진 링크를 잡는지 먼저 시험했다. worktree의 `target\STD-TEXT\probe.md`에 링크 다섯을 두었다.
  - 깨진 둘(`#fs-ui-99`, 없는 파일)을 잡았다.
  - 새로 쓴 앵커 셋(`#fs-ui-10`, `hbstudio.md#창의-바깥-모서리-꾸러미-win-corner-adr-0049`, `handover.md#31-소유자-확인화면-실제-프로그램`)은 맞다고 보았다.
- 이 꾸러미가 더한 링크:
  - `io.md`: `#packsstd`, `../../adr/0048-license-mit-or-apache-2.0.md`
  - `app.md`: `#hbs_view_settings`, `../../adr/0049-square-window-corners.md`, `#hbstudio`
  - `functional-spec.md`: `../adr/0049-square-window-corners.md`, `../process/handover.md#31-소유자-확인화면-실제-프로그램`, `ux.md#9-스타일-기준`, `../interfaces/hbstudio.md#창의-바깥-모서리-꾸러미-win-corner-adr-0049`, `[`hbstudio`]`(1783행의 참조 정의 `../architecture/code-map/app.md#hbstudio`)

### 3. 핵심 gate PASS

아래 「gate 출력」에 있다. 커밋한 트리 그대로에서 돌았다. 모든 변경을 색인에 올린 뒤 gate를 돌렸고, 그 뒤 고친 것 없이 커밋했다. 작업 트리는 깨끗하다.

## 설계 결정과 이유

- **설명서 3748행을 고쳤다.** 지시는 개정의 이름으로 읽히면 그대로 두라고 했다.
  - 이 문장은 설명서의 현재형 서술이다("적습니다"). 절 제목 「std 전원의 전류 제한」에는 개정의 이름이 없다. 그래서 사용자에게 "std 팩 0.7.0의"는 지금 가진 판을 가리키는 말로 읽힌다고 보았다.
  - "0.7.0부터"는 개정의 이름(전류 제한이 들어온 판)을 남기면서 0.7.1에서도 참이다.
  - 괄호 글에는 설명서가 쓰는 "이 판"을 썼다. 2685행처럼 앱 빌드를 가리키는 말이다.
  - 범위 안의 `hbs_sim.md` 562행도 같은 꼴이라 같게 고쳤다.
- **FS-UI-10의 제목 줄을 그대로 두었다.** 사양서 0절의 칸 표에서 「제목 줄」이 기능 한 줄이다. 지시의 "기능 ID와 머리는 바꾸지 않는다"를 그 줄로 읽었다. 그 줄의 "앱이 그리는 상자의 모서리는 각지다"는 지금도 참이다. 창의 바깥 모서리는 「규칙과 한계」, 「검증」, 「근거」, 「크레이트」 칸에 더했다.
- **기준 커밋은 그 자리에 적었다.** 사양서와 두 코드 지도의 머리는 main `20eff48` 기준이다.
  - 사양서는 D1·D4의 선례대로 그 칸 안에 "(main `076b1d2`)"를 적었다.
  - `io.md`와 `app.md`는 `app.md` 머리의 선례(LIC)대로 머리 문장의 예외에 더했다.
- **`hbs_engine.md`의 절 번호에 파일 이름을 붙였다.** 원문의 "17.6절"은 `hbs_catalog.md`의 절이었다. 그런데 `hbs_engine.md`에도 자기 17.6절(장비 신원)이 있어서 그 글만 보면 다르게 읽힌다. 고치는 문장이라 `hbs_catalog.md` 17.6절, 17.7절로 적었다.
- **`app.md` 964행을 고쳤다.** 창이 둥글다고 적은 글은 아니다. 다만 설정 창이 gpui의 `cx.open_window`를 바로 부른다고 적어서, 그 창이 각진 모서리의 한 곳을 지나지 않는다고 읽힌다. ADR 0049 결정 2는 거기뿐이라고 정했다. 목표 3의 같은 뜻으로 보았다.

## gate 출력

```
[gate] Selection: owners of changed files [hbs_catalog]; crate entries []; readers of changed files []; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 7 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 563 file(s) from 9 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 187 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

테스트 결과 줄 6개가 모두 `0 failed`다.

## 계약과 다른 점, 남은 것

- 범위 밖이라 고치지 않은 곳(리드에게 요청 1):
  - `docs/architecture/code-map/README.md` 237행, 「기능에서 코드로」의 「키보드와 IME, Zed 모양과 각진 모서리 (FS-UI-9, FS-UI-10)」 행
  - 크레이트가 `hbs_ui`뿐이고 파일도 `hbs_ui`의 것뿐이다. FS-UI-10에 이제 창의 바깥 모서리(`crates/hbstudio/src/app_window.rs`)가 든다. 틀린 사실을 적은 것은 아니고, 빠진 것이다.
- 실물 창의 모서리는 확인하지 않았다(화면 읽기 금지). 소유자 확인 J16의 몫이다.

## 의존성과 lock 변경

없음. `Cargo.toml`과 `Cargo.lock`은 바꾸지 않았다.

## 리드에게 요청

1. `docs/architecture/code-map/README.md` 237행: FS-UI-10 행에 `hbstudio`와 `crates/hbstudio/src/app_window.rs`를 더할지 정해 주십시오. 이 꾸러미의 범위 밖입니다.
2. 참고만 드립니다. `docs/interfaces/hbstudio.md` 587·588행은 시험 조립이 주 창과 둘째 창을 `App::open_window`로 연다고 적습니다. 49.16 fixture의 시험 조립 이야기라면 그대로 맞습니다. 이 꾸러미는 그 코드를 확인하지 않았고, 범위 밖입니다.
3. 실행 환경이 `report.md` 쓰기를 막아 이 본문을 마지막 메시지로 냅니다. `D:\hbstudio-wt\coord\packages\STD-TEXT\report.md`에 옮겨 주십시오.

REPORT STD-TEXT a57ce034db3021837588c322ddc60e52f3c4ad12 gate=PASS
