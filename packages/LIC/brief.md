# LIC 저장소 라이선스 MIT OR Apache-2.0과 제품 팩 std의 라이선스 (소유자 결정, 계약 변경, N)

## 문제

저장소에 라이선스가 없다. `LICENSE` 파일이 없고, 뿌리 README의 라이선스 배지와 절은 "정해지지 않음"이며, `deny.toml`의 `[licenses.private]` 주석도 "Product licensing is not decided yet"이다. 제품 팩 `packs/std/pack.toml`의 `license`는 자리표시 `LicenseRef-hbstudio`다(설계 16장의 OD-7.12, "공개 전 소유자 물음"). 팩의 라이선스는 팩 대화상자가 사람에게 보이는 값이다(설계 4장).

주도 세션이 물었고 소유자가 답했다(2026-11-29): 저장소 라이선스는 "MIT OR Apache-2.0(권장)". 주도 세션이 적은 사실: 의존성은 모두 허용형(gpui Apache-2.0, Lucide ISC, One Dark MIT)이고 묶어 싣는 글꼴은 없다. 권장의 이유: Rust 생태계의 표준 이중 라이선스, 상업적 사용 가능, Apache 쪽의 특허 허락, 팩과 드라이버를 만드는 사람이 쓰기 쉬움.

## 목표

1. **뿌리의 라이선스 파일 둘.** `LICENSE-MIT`, `LICENSE-APACHE`. 본문은 표준 글 그대로다. Apache-2.0 본문은 저장소에 이미 있는 upstream 그대로의 사본(`crates/hbs_ui/assets/LICENSE-GPUI-APACHE`)과 바이트로 견줘 같은 글이어야 한다(그 파일의 머리나 끝에 gpui만의 줄이 있으면 그것은 빼고, 뺀 것을 보고에 적는다). MIT 본문의 저작권 줄은 `Copyright (c) 2026 hbstudio contributors`다. 사람의 이름, 계정 이름, 이메일을 쓰지 않는다.
2. **README 두 파일.** 라이선스 배지와 「License」 절을 `MIT OR Apache-2.0`으로, 두 파일로 링크한다. 감사(Acknowledgements)와 제3자 자료의 글은 그대로 둔다(제3자 자료는 자기 라이선스를 지킨다). 두 파일은 같은 사실이다. 그 밖의 절은 바꾸지 않는다.
3. **제품 팩 std의 라이선스.** `packs/std/pack.toml`의 `license`를 `MIT OR Apache-2.0`으로 한다. 이것은 제품 팩의 개정이다: 팩의 판을 올리고, 그 판과 다이제스트를 아는 코드의 기대값(`crates/hbs_files/src/product.rs`), 손으로 쓴 다이제스트 기준(`fixtures/s7/csv/std.digests` 등), 그 값을 보는 시험을 함께 고친다. 얼린 사본(`fixtures/s2/packs/std/`, `fixtures/s4/frozen-product/` 같은 옛 판의 fixture)과 그것을 보는 시험은 옛 판의 사실이므로 바꾸지 않는다. 판을 몇으로 올리는지는 팩의 판 규칙(설계 4장, `hbs_files.md`)대로 네가 정하고 이유를 적는다.
   - 주도 세션이 찾은 자리(기준 트리): 지금 판 `0.7.0`과 그 다이제스트 `sha256:0fce9303…`를 쥔 곳은 `crates/hbs_files/src/product.rs`, `crates/hbs_cli/tests/fx_std7/mod.rs`, `fixtures/s7/csv/std.digests`, 손 기준 기록 `fixtures/s9/measurements/group_fail.run.jsonl`, `fixtures/s9/operator/answered.run.jsonl`, `fixtures/s10/control/agent-started.run.jsonl`, 그리고 `git grep -n '"0\.7\.0"'`이 보이는 시험과 fixture(`hbs_catalog`의 fixture, `hbs_cli`·`hbs_sim`·`hbs_view_results`·`hbs_workspace`·`hbs_files`의 시험, `fixtures/s9/twin/duts/std_load.sim.toml`, `fixtures/README.md`)다. 자리표시 `LicenseRef-hbstudio`는 `git grep`으로 찾는다. 자리마다 그것이 지금 제품 팩을 말하는지(새 판으로) 옛 판의 사실인지(그대로)를 코드와 시험에서 가려 보고의 표에 적는다.
   - 손 기준 기록(`*.run.jsonl`)을 다시 쓰면 기록 판의 규칙(`fixtures/README.md`, `hbs_record.md`)을 지키고, 시험 대상 코드가 뱉은 것을 붙이지 않는다.
4. **템플릿 팩.** `templates/*/pack.toml`의 `MIT`는 그대로 둔다(사용자가 베껴 자기 팩을 만드는 출발점이고, MIT는 저장소의 이중 라이선스 가운데 하나다). 그 판단을 ADR에 적는다.
5. **결정 기록** `docs/adr/0048-license-mit-or-apache-2.0.md`: 소유자의 답 그대로, 결정(저장소 전체: 코드, 문서, 제품 팩. 제3자 출처의 파일은 그 `NOTICE.md`의 라이선스. 템플릿은 MIT), 근거, 결과(바뀐 파일, 제품 팩의 새 판, 크레이트 매니페스트에 `license` 필드를 두지 않은 이유나 둔 이유). 색인 `docs/adr/README.md`의 줄은 주도 세션이 더한다(같은 때 다른 꾸러미가 결정 기록을 쓴다).
6. **남은 글.** `deny.toml`의 위 주석을 사실로 고친다(정책 값은 바꾸지 않는다). 설계 16장의 OD-7.12와 std 팩 라이선스의 행들에 "뒤에 바뀜: ADR 0048"을 붙인다. `docs/process/handover.md`의 소유자 결정 목록에서 라이선스와 std 팩의 라이선스를 닫는다. `docs/interfaces/hbs_catalog.md` 등 계약 문서가 제품 팩의 자리표시를 지금 사실로 적은 곳을 고친다(옛 판의 fixture를 말하는 글은 그대로).

7. **함께 하는 맞춤(꾸러미 WIN-CORNER와 APP-DIR가 낡게 한 지도, 주도 세션의 판정).** `docs/architecture/code-map/app.md`의 `hbstudio` 절을 main의 코드대로 고친다: 파일과 줄의 수, 의존 단락(Windows 대상 `windows`, `raw-window-handle`), 파일 표의 `app_window.rs` 행(창을 여는 한 곳과 DWM 모서리 속성, 대표 `open`, `corners::square`), `assembly_window.rs` 행(`app_window::open`을 거침), 「주의」의 `unsafe` 하나(`DwmSetWindowAttribute`, ADR 0049), 「시험」의 폴더 수와 `win_corner`. `docs/architecture/code-map/README.md`의 크레이트 표와 고치는 법에 걸리는 곳이 있으면 함께 고친다. `docs/process/handover.md`에서 L2(창의 바깥 모서리)를 닫고(main `076b1d2`, ADR 0049), 소유자 확인에 J16을 더한다. APP-DIR이 병합되며(main `b4e9237`) 이어받기 안내에 남긴 「닫힘(꾸러미 APP-DIR)」을 「닫힘(`b4e9237`)」로 바꾸고, 소유자 확인에 `target\app\hbstudio.exe`의 실물 창을 더한다(그 보고 `D:\hbstudio-wt\coord\packages\APP-DIR\report.md`의 요청 2·3).

## 판단 (주도 세션)

1. 저장소의 크레이트 매니페스트(`Cargo.toml` 51개와 뿌리)는 바꾸지 않는다. 크레이트는 게시하지 않고, 뿌리의 라이선스 파일이 저장소 전체를 덮는다. 이 판단을 ADR 0048의 결과에 적는다.
2. 기준 파일과 손 다이제스트를 다시 만드는 것은 이 꾸러미(계약 변경)의 몫이다. 다이제스트는 시험 대상 코드가 아닌 길로 계산하고(손 기준의 규칙, `fixtures/README.md`), 그 방법을 보고에 적는다.
3. 사실만 쓴다. 라이선스의 법적 효과를 해설하지 않는다. README의 라이선스 절은 표준 꼴(두 라이선스 가운데 골라 쓸 수 있다, 기여는 같은 이중 라이선스로 받는다)의 짧은 글이다.

## 필독

- `AGENTS.md`(Rev 19), `fixtures/README.md`(손 기준과 다이제스트)
- `docs/design/04-packs.md`(매니페스트, 판, 신뢰), `docs/interfaces/hbs_files.md`(제품 팩의 확인), `docs/interfaces/hbs_catalog.md`
- `crates/hbs_files/src/product.rs`, `git grep LicenseRef-hbstudio`가 보이는 자리
- 뿌리 `README.md`, `README.ko.md`의 배지와 「License」·「Acknowledgements」 절, `deny.toml`
- `docs/adr/README.md`(결정 기록의 꼴)

## 범위

`scope.txt`의 경로다. 보호 경로(`deny.toml`, `docs/design/16-stages-3-to-7.md`, `docs/process/handover.md`, 새 결정 기록)는 `protected` 줄로 허락한다. 범위 밖을 고쳐야 하면 멈추고 보고한다.

## 수용 기준

1. 두 라이선스 파일이 있고, Apache 본문이 저장소의 upstream 사본과 같은 글임을 보인 방법(바이트 비교)과 결과를 보고에 적는다.
2. `packs/std/pack.toml`의 `license`가 `MIT OR Apache-2.0`이고 팩의 판이 올랐다. 앱과 `hbs.exe`가 새 판의 제품 팩을 받아들이는 것을 보는 시험이 핵심 gate에서 돈다. 얼린 옛 판의 fixture는 바이트가 그대로다.
3. 손 다이제스트를 계산한 방법과 결과를 보고에 적는다.
4. README 두 파일의 배지와 절이 바뀌었고 같은 사실이다. 고친 문서의 상대 링크가 모두 저장소의 파일과 절을 가리킨다.
5. ADR 0048이 목표 5대로 있다.
6. 핵심 gate PASS.

## 보고

`D:\hbstudio-wt\coord\packages\LIC\report.md`
