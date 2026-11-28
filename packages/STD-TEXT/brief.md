# STD-TEXT 제품 std 0.7.1과 창의 바깥 모서리를 지금 사실로 적는 글 (글과 주석 하나, N)

## 문제

꾸러미 LIC(main `1b556ee`)가 제품 팩 std를 0.7.1로 개정했다(ADR 0048). 그 보고의 "계약과 다른 점, 남은 것"(`D:\hbstudio-wt\coord\packages\LIC\report.md`)이 범위 밖이라 고치지 못한 곳을 적었다: 지금 제품 std를 0.7.0으로 말하는 글 다섯 곳. 꾸러미 WIN-CORNER(main `076b1d2`, ADR 0049)가 창의 바깥 모서리를 각지게 했지만 기능 사양서가 그것을 적지 않는다.

## 목표 (주도 세션의 판정)

1. 지금 제품 std를 말하는 글을 0.7.1로 고친다(타입 파일과 쌍둥이는 0.7.0의 것이라는 사실은 남긴다):
   - `crates/hbs_catalog/src/pack.rs` 36행 근처 `PackState::Product`의 문서 주석 "the shipped std 0.7.0."(주석만)
   - `docs/architecture/code-map/io.md`의 `packs/std` 표 `pack.toml` 행(`version`, 그리고 `license`가 있다는 것)과 "개정의 선례 … 17.4~17.6절"(17.7까지)
   - `docs/interfaces/hbs_cli.md` 2157행 근처와 `docs/interfaces/hbs_engine.md` 1521행 근처의 "지금 판 0.7.0"
   - `docs/manual/README.md` 2685행 근처 "이 판이 아는 std(0.7.0)". 3748행 근처 "std 팩 0.7.0의 `supply` 쌍둥이"는 개정의 이름으로 읽히면 그대로 두고 이유를 적는다.
2. `docs/spec/functional-spec.md`의 각진 모서리 기능(FS-UI-10 근처, ADR 0046을 적은 곳)에 창의 바깥 모서리(ADR 0049, `hbstudio`의 `app_window::open`, 소유자 확인 J16)를 더한다. 기능 ID와 머리는 바꾸지 않는다.
3. 위 밖에서 같은 뜻(지금 std가 0.7.0, 창의 바깥 모서리가 둥긂)을 말하는 글을 더 찾으면 고치고 보고에 적는다. 개정의 이름(「제품 개정 0.7.0」 같은 이력)은 고치지 않는다.

## 판단

1. `AGENTS.md`(Rev 19)를 따른다. 사실은 코드에서 확인한다(`crates/hbs_files/src/product.rs`, `packs/std/pack.toml`, `crates/hbstudio/src/app_window.rs`).
2. 절 제목을 바꾸지 않는다. 코드는 주석 하나 말고 바꾸지 않는다.

## 수용 기준

1. 목표 1~3의 자리마다 고친 것과 확인한 코드를 보고의 표에 적었다.
2. 고친 문서의 상대 링크가 모두 저장소의 파일과 절을 가리킨다.
3. 핵심 gate PASS.

## 보고

`D:\hbstudio-wt\coord\packages\STD-TEXT\report.md`
