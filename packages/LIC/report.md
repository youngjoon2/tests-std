# LIC 보고
- rev: 19 | package: LIC | status: done
- branch: pkg/LIC | commit: c5cf8930a16e302607ec4f381d9914932c0d0e66 | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

## 변경 요약

- 뿌리 `LICENSE-MIT`: 저작권 줄은 `Copyright (c) 2026 hbstudio contributors`다. 뿌리 `LICENSE-APACHE`: upstream 사본에서 gpui만의 머리 20행을 뺀 바이트다.
- `README.md`, `README.ko.md`:
  - 배지를 `license-MIT OR Apache-2.0`으로 바꾸고 라이선스 절에 링크했다.
  - 「License」·「라이선스」 절: 둘 가운데 골라 쓴다, 두 파일 링크, 기여는 같은 이중 라이선스로 받는다, 제3자 자료는 자기 라이선스를 따른다.
  - 감사의 말과 다른 절은 그대로다.
- 제품 팩 std 개정 0.7.1: `packs/std/pack.toml`이 `version = "0.7.1"`, `license = "MIT OR Apache-2.0"`이다. 함께 바꾼 것:
  - `crates/hbs_files/src/product.rs`의 기대 표
  - `fixtures/s7/csv/std.digests`의 두 줄
  - 손 기준 기록 셋의 머리 줄: `fixtures/s9/operator/answered.run.jsonl`, `fixtures/s10/control/agent-started.run.jsonl`, `fixtures/s9/measurements/group_fail.run.jsonl`
  - 그 판과 다이제스트를 보는 시험 파일 일곱(아래 표)
- `crates/hbs_files/tests/product_check`:
  - 0.7.0과 그 팩 다이제스트를 이 판의 제품이 아니라고 보는 사례를 더했다.
  - 적재기가 저장소의 std 매니페스트에서 판 `0.7.1`과 `license` `MIT OR Apache-2.0`을 읽는지 본다.
- 결정 기록 `docs/adr/0048-license-mit-or-apache-2.0.md`(목표 5). 색인 줄은 지시대로 더하지 않았다.
- 남은 글:
  - `deny.toml`의 `[licenses.private]` 주석. 정책 값은 그대로다.
  - 설계 16장의 OD-7.12와 std 팩 라이선스 행 여덟에 「뒤에 바뀜: ADR 0048」.
  - `docs/interfaces/hbs_catalog.md`: 17.1의 자리표시 글에 「뒤에 바뀜」, 17.5·17.6의 "지금 판" 글, 새 17.7절.
  - `docs/interfaces/hbs_files.md` 33절: 기대 표, 0.7.1 항목.
  - `fixtures/README.md`: 지금 판의 글, `s7/csv` 절의 재발행 문단, `group_fail`·`answered` 행.
- 함께 하는 맞춤(목표 7):
  - `docs/architecture/code-map/app.md`의 `hbstudio` 절을 main `b4e9237`의 코드에 맞췄다:
    - 파일 46개, 20763줄. 머리 문장과 위 표의 조립·합 행.
    - Windows 대상 의존 `windows`, `raw-window-handle`.
    - 모듈 트리의 `app_window`, 파일 표의 `app_window.rs` 행과 `assembly_window.rs` 행.
    - 「주의」의 `unsafe` 하나.
    - 「시험」: 폴더 마흔넷, `.rs` 139개, `app_window` 단위 시험, `win_corner`.
  - `docs/architecture/code-map/README.md`: 뿌리 표에 라이선스 파일 행, 크레이트 표의 `hbstudio` 행, 4.6의 개정 선례 17.4~17.7.
  - `docs/process/handover.md`:
    - 3.1: 「J10~J16」, J16 항목, `target\app\hbstudio.exe` 줄에 main `b4e9237`.
    - 3.3: 라이선스, 앱 창의 바깥 모서리(`076b1d2`, ADR 0049), std 팩 라이선스를 「닫힘」으로.
    - 3.4: 「닫힘(꾸러미 APP-DIR)」을 「닫힘(`b4e9237`)」로.
- 코드 주석: "이 빌드가 싣는 std 0.7.0"을 0.7.1(supply 파일은 0.7.0의 것)로 고쳤다. 자리는 `hbs_catalog`의 `src/fixtures/mod.rs`, `src/fixtures/std_pack.rs`와 `hbs_sim`의 `tests/hbs_sim.rs`, `tests/shipped_supply/mod.rs`다.

## 수용 기준별 근거

1. **라이선스 파일 둘.** 바이트 비교를 두 방법으로 했고 둘 다 같았다.
   - Git Bash:
     - `tail -n +21 crates/hbs_ui/assets/LICENSE-GPUI-APACHE | cmp - LICENSE-APACHE` → 같다(10166바이트, 202줄).
     - `cmp <(tail -n +5 LICENSE-MIT) <(tail -n +5 crates/hbs_ui/assets/LICENSE-ONE-MIT)` → 같다.
   - PowerShell: `[IO.File]::ReadAllBytes`로 읽어 사본의 머리 20행 뒤 바이트와 바이트마다 견줬다.
     - `Apache: same bytes (10166)`, `MIT body: same bytes (1023)`.
     - 두 파일에 CR과 비ASCII 바이트가 없다(0개).
   - `LICENSE-GPUI-APACHE`에서 뺀 머리 20행:
     - 1행 `Copyright 2022 - 2025 Zed Industries, Inc.`
     - 4~16행: Zed가 붙인 Apache-2.0 적용 고지(`Licensed under the Apache License, Version 2.0 (the "License");`부터 `limitations under the License.`까지)
     - 2·3·7·8·10·11·17~20행: 빈 줄
     - 21행 `Apache License`부터 끝 222행 `END OF TERMS AND CONDITIONS`까지는 그대로다. 사본의 끝에는 gpui만의 줄이 없어 뺀 것이 없다. 사본에 APPENDIX는 없다.
   - MIT는 표준 글이다. 1~4행(`MIT License`, 빈 줄, 저작권 줄, 빈 줄)만 One Dark 사본(`The MIT License (MIT)`, `Copyright (c) 2014 GitHub Inc.`)과 다르다.
2. **std의 `license`와 판.** `packs/std/pack.toml`이 `version = "0.7.1"`, `license = "MIT OR Apache-2.0"`이다(548바이트, 32줄, LF). 핵심 gate에서 돈 시험:
   - `hbs.exe`(`hbs_cli`):
     - `fx_std7::a_std_supply_at_its_current_limit_reads_the_limit_and_the_test_fails`: 실제 실행의 기록 머리에 std 0.7.1, 새 팩 다이제스트, `product`.
     - `fx_ask2::started_by::the_engine_writes_who_the_start_says_started_the_run_into_its_header`: 실제 기록의 가린 머리가 `agent-started`, `answered`의 머리와 바이트로 같다.
     - `fx_ask2::the_engine_asks_the_clients_person_each_line_as_the_hand_transcript`
     - `bench_run::interactive::*`: 새 레지스트리 값으로 지은 실행 입력을 엔진이 받는다.
     - `fx_meas::group_file::*`
   - 앱:
     - `hbs_workspace`의 `trust::exact_pin_and_machine_record_control_user_admission_without_changing_product_trust`: std가 `Product`이고 레지스트리 내용 다이제스트가 `48a34e57…`.
     - `hbs_view_results`의 `results::started_by::*`: 결과 보기의 줄이 `Pack · std 0.7.1 · Product location (verified)`, 한국어로 `팩 · std 0.7.1 · 제품 자리(확인됨)`.
     - `hbs_view_source`의 `part2::completion`: `std.digests`의 파일로 제품 자리를 짓는다.
     - `hbstudio`의 시험 전부. gate가 `answered.run.jsonl`을 읽는 크레이트로 골랐다.
   - 기대 표: `hbs_files`의 `product_check::*` 다섯 시험이 통과했다.
   - 얼린 옛 판의 바이트: `git diff --stat b4e92373 HEAD -- fixtures/s1 fixtures/s2 fixtures/s3 fixtures/s4 templates`의 출력이 없다. `fixtures/s4/frozen-product/packs/std/pack.toml`의 `LicenseRef-hbstudio`는 그대로다.
3. **손 다이제스트.** 두 길로 따로 셌고 모두 같았다. 시험 대상 코드와 제품 실행 파일은 부르지 않았다.
   - 길 A(Git Bash):
     - 나열된 파일 여덟을 `sha256sum`으로 셌다. `file <경로> sha256:<값>` 줄을 `LC_ALL=C sort`로 정렬해 worktree의 `target\LIC\` 아래 파일에 쓰고 `sha256sum`으로 셌다.
     - 레지스트리 내용과 실행 입력의 글은 `printf`로 같은 폴더의 파일에 쓰고 `sha256sum`으로 셌다.
   - 길 B(PowerShell):
     - 파일은 `Get-FileHash -Algorithm SHA256`, 정렬은 `[Array]::Sort(…, [StringComparer]::Ordinal)`로 했다.
     - 글은 스크립트가 따로 지은 UTF-8 바이트를 `Get-FileHash -InputStream`(MemoryStream)과 .NET `SHA256.ComputeHash`로 셌다. 둘이 다르면 멈춘다.
   - 먼저 같은 두 길로 0.7.0의 옛 값을 재현했다:
     - 팩 `0fce9303…5f8e7`
     - 레지스트리 `d3c1344d…98c31`(데모)
     - 레지스트리 `353b7fff…cf6a3`(std만)
     - 레지스트리 `9fc0b878…c3814`(`s8/multi_profile`. `lab`이 고른 팩으로 든다)
     - 실행 입력 `176f7bf3…9d3d9`(줄 `test`, `dut`, `sim`, `registry`. 값에 `sha256:` 머리 포함)
   - 결과:

     | 값 | sha256 |
     |---|---|
     | `packs/std/pack.toml` | `d7204c95cce8f458bf8ff559426578e15a229e3717ca0d7f92c7c86ac419b56b` |
     | 팩 `std 0.7.1`(정렬한 `file` 줄 여덟) | `4d08d5426d064f5d497cb3749b68f7192f614f799fcc9224b451243c317939e9` |
     | 레지스트리: `pack demo 0.2.0 …`, `pack std 0.7.1 …`, `pin demo.fan 1` | `48a34e57f5c18dd25587ab8afc59caca03ca5a55f564094af93eab53a972939e` |
     | 레지스트리: `pack std 0.7.1 …`만 | `712832143bfb964001e48ee403d32acbe766bc9b339bc533adbad33a55333877` |
     | 레지스트리: `pack lab 0.1.0 …`, `pack std 0.7.1 …`, `pin` 일곱 | `a47ebd05b91be7a3ebe405a2213fbb23ec82326cac887fd90e16251cac0c59ce` |
     | 실행 입력(`answered`): `test`, `dut`, `sim`, `registry`(std만) | `7cb54275297a2fb9447f1f8b5cdb4a269409efdd89b43ab50ea0061ceb5673b8` |

   - 기록 셋의 머리는 커밋하지 않은 PowerShell 스크립트(worktree의 `target\LIC\`)가 옛 글을 새 글로 바꿨다.
     - 옛 글마다 파일 전체에 한 번 있고 그것이 머리 줄에 있음을 먼저 확인했다. UTF-8(BOM 없음)로 다시 썼다.
     - `git diff --word-diff`로 확인했다: 바뀐 것은 `registry`, `input_digest`(`answered`, `agent-started`), std 항목의 `version`과 `digest`뿐이다. 머리 뒤 23줄은 그대로다.
     - `group_fail`의 `input_digest`는 가짜 `sha256:000…` 그대로다. 기록 판은 오르지 않았다.
4. **README 두 파일.** 배지와 절이 같은 사실이다: `MIT OR Apache-2.0`, 두 파일, 기여의 이중 라이선스, 제3자 자료.
   - 이 꾸러미가 Markdown에 더한 줄의 상대 링크 74개를 스크립트로 확인했다. 파일이 있는지, 앵커가 그 파일의 제목(GitHub 꼴의 이름)인지 보았다. 74개 모두 맞다.
   - 배지의 `href="#license"`와 `href="#라이선스"`는 각 README의 `## License`, `## 라이선스`를 가리킨다.
5. **ADR 0048.**
   - 소유자의 답 그대로: "MIT OR Apache-2.0(권장)".
   - 결정 다섯: 저장소 전체, 제3자 파일은 `NOTICE.md`, std 0.7.1, 템플릿 MIT, 매니페스트에 `license` 필드 없음.
   - 근거: 판을 패치 자리로 올린 이유, 템플릿의 판단, 매니페스트의 판단.
   - 결과: 바뀐 파일, 새 판, 그대로인 것, 정하지 않은 한글 글꼴.
   - 대체하는 기록: ADR 0032 S의 라이선스 몫.
6. **핵심 gate PASS**(아래).

### 자리마다 판단(지금 제품 팩인가, 옛 판의 사실인가)

| 자리 | 판단 | 한 일 |
|---|---|---|
| `packs/std/pack.toml` | 지금 | 0.7.1, `MIT OR Apache-2.0` |
| `crates/hbs_files/src/product.rs` | 지금 | 판·팩 다이제스트, 주석 |
| `fixtures/s7/csv/std.digests` | 지금 | `pack.toml`과 `pack\|std` 두 줄 |
| `crates/hbs_files/tests/product_check/mod.rs` | 지금(0.7.0은 이제 이전 판) | 0.7.1, 0.7.0과 그 다이제스트의 거부, 판을 바꾼 사본은 0.7.0으로, 적재기의 판·`license` |
| `crates/hbs_cli/tests/fx_std7/mod.rs` | 지금(실제 실행의 머리) | 0.7.1, 새 팩 다이제스트. 모듈 머리의 `std 0.7.0`은 FX-STD7 개정의 이름이라 그대로 |
| `crates/hbs_cli/tests/bench_run/interactive.rs`, `interactive/safety.rs` | 지금(제품 std와 데모의 레지스트리) | `d3c1344d…` → `48a34e57…` |
| `crates/hbs_cli/tests/bench_run/interactive/callback_faults.rs` | 지금(설치의 std 판 글자) | `0.7.0` → `0.7.1` |
| `crates/hbs_workspace/tests/trust/mod.rs` | 지금 | `48a34e57…` |
| `crates/hbs_view_results/tests/results/started_by.rs` | 지금(`answered`, `agent-started`의 머리를 그린 줄) | `std 0.7.1` |
| `fixtures/s9/operator/answered.run.jsonl`, `fixtures/s10/control/agent-started.run.jsonl` | 지금(실제 실행과 견줌) | 머리 |
| `fixtures/s9/measurements/group_fail.run.jsonl` | 지금(제품 std로 돈 실제 실행을 보며 쓴 기록) | 머리의 `registry`, std 항목 |
| `fixtures/s9/twin/duts/std_load.sim.toml`, `tests/std_limit.hbt`의 주석 `std 0.7.0` | 옛 판의 사실(쌍둥이의 전류 제한이 들어온 개정) | 그대로(바꾸면 그 입력의 다이제스트도 바뀐다) |
| `fixtures/README.md` | 지금인 글과 옛 판의 글이 섞임 | 지금인 글만 0.7.1, 재발행 문단 |
| `hbs_catalog`의 `src/fixtures/mod.rs`, `std_pack.rs` 103행 주석 | 지금("이 빌드가 싣는 std") | 0.7.1(supply 파일은 0.7.0의 것) |
| `hbs_catalog`의 `std_pack.rs` 108·151행, `tests/hbs_catalog.rs`, `tests/protects`, `tests/std_limit` | 옛 판의 사실(supply 파일을 바꾼 개정 0.7.0의 이름) | 그대로 |
| `hbs_sim`의 `tests/hbs_sim.rs`, `tests/shipped_supply/mod.rs` 주석 | 지금("이 빌드가 싣는") | 0.7.1(supply 파일은 0.7.0의 것) |
| `LicenseRef-hbstudio`: `hbs_catalog/src/fixtures/registry.rs:132`(`std_pack_entry()`, 0.3.0) | 옛 판(동결 0.3.0) | 그대로 |
| 같은 것: `hbs_catalog/tests/build/mod.rs:97`(손으로 지은 std 0.3.0 매니페스트), `tests/pack_fixtures/mod.rs:167`(`std_pack_entry()`), `tests/std_files/mod.rs:148`(`TEXT_STD_MANIFEST` = 동결 사본) | 옛 판 | 그대로 |
| 같은 것: `hbs_files/tests/data_files/mod.rs:120`(동결 사본), `tests/registry_load/mod.rs:75`(동결 0.3.0의 조각) | 옛 판 | 그대로 |
| 같은 것: `fixtures/s4/frozen-product/packs/std/pack.toml` | 옛 판 | 바이트 그대로 |
| 같은 것: `docs/adr/0032`, `hbs_catalog.md` 17.1 첫 항목·17.4 표·결정 표 11행·19절 `std_pack_entry()` 행 | 옛 판의 사실 | 그대로. 17.1의 둘째 항목에 「뒤에 바뀜」 |
| 같은 것: 설계 16장 65·588·1425·2052·2082·2099·2113·2180행 | 지금인 물음이었음 | 「뒤에 바뀜: ADR 0048」 |

## 설계 결정과 이유

- **판 0.7.1(패치 자리).**
  - 설계 4장은 팩 판이 semver라고만 적는다.
  - 바뀐 것은 매니페스트의 메타데이터 두 줄이다. 타입 여섯과 CSV 대응표의 바이트는 그대로이고, 그래서 복호한 타입, 선언, 쌍둥이가 0.7.0과 같다.
  - 이 저장소의 판 요구(`hbs_bench.md` 838행 `VersionReq::matches`, `^0.2`는 `0.2.x`)에서 0.x의 부 자리는 맞지 않는 바뀜이고 패치 자리는 맞는 바뀜이다. `^0.7`을 고정한 쪽이 0.7.1에도 맞는 것이 실제와 같다.
  - 앞의 개정 0.4.0~0.7.0은 타입이나 쌍둥이를 바꿔서 부 자리를 올렸다.
  - std를 `[pack]`으로 고정한 fixture는 없다(`git grep`).
  - 제품 팩 확인이 판과 다이제스트를 모두 견주므로 0.7.0 설치는 `ProductUnverified`가 된다. 시험이 이것을 본다.
- **`LICENSE-APACHE`를 사본의 바이트로 지었다.** 표준 글을 따로 옮겨 적으면 바이트가 같은 것은 우연이 된다. 그래서 사본의 21행부터를 그대로 쓰고 두 도구로 견줬다. 사본에 APPENDIX가 없으므로 이 파일에도 없다(지시의 바이트 비교를 따랐다).
- **배지는 라이선스 절로 링크했다.** 링크 하나에 파일 둘을 걸 수 없어서 배지 → 절 → 두 파일로 이었다. 색은 다른 배지처럼 고정 16진수이고 모서리는 `flat-square`다.
- **README 글의 꼴.** Rust 생태계의 표준 꼴을 옮겼고 해설은 넣지 않았다: 둘 가운데 고른다, Apache-2.0이 정의한 기여는 이중 라이선스로 받는다, 추가 조건이 없다. 한국어는 같은 사실의 번역이다.
- **새 시험은 `product_check`의 두 곳뿐이다.**
  1. `only_the_id_the_version_and_the_digest_of_an_entry_are_product`에 0.7.0과 그 다이제스트의 사례를 더했다. 잡는 변이: 표에 0.7.0 줄을 남김.
  2. `the_repository_s_std_pack_is_product`가 적재기의 `ManifestPart`에서 `("0.7.1", "MIT OR Apache-2.0")`을 본다. 잡는 변이: 매니페스트를 자리표시로 되돌림. 그때는 다이제스트도 바뀌어 표 시험이 깨지지만, 이 단언은 적재기가 `license`를 매니페스트에서 옮기지 않는 변이도 잡는다.
- **`group_fail`의 머리도 다시 셌다.** 그 기록의 머리는 비교 시험이 보지 않는다. 다만 "실제 실행이 쓴 줄을 보며 손으로 썼다"는 기록이므로, 지금 제품 std로 도는 실행의 머리와 같게 두었다. 가짜 `input_digest`는 그 기록의 규칙이라 그대로다.
- **code-map `app.md`의 기준.**
  - 파일 머리는 main `20eff48` 기준이다. `hbstudio` 절과 위 표의 조립·합 행만 main `b4e9237`에 맞추고 그 사실을 머리 문장에 적었다.
  - `git diff --stat 20eff48 b4e92373 -- crates`로 확인했다: 그 사이 코드가 바뀐 크레이트는 `hbstudio`(WIN-CORNER)뿐이다.
  - 수:
    - `git ls-files crates/hbstudio/src`가 46개, `wc -l` 합 20763줄이다(그전 45개, 20612줄).
    - 시험 폴더 45개 가운데 `mod`가 44개다(`measurements`는 모듈이 아니다).
    - `tests/` 아래 `.rs`는 139개, 손 자료는 20개다.
- **handover 3.1의 앱 실행 폴더 줄.** APP-DIR이 3.1에 이미 넣은 줄이 있어서 새 줄을 더하지 않고 그 줄에 main `b4e9237`를 적었다.
- **handover 3.3에서 닫은 셋.** 지우지 않고 「닫힘(…)」으로 남겼다. LIC의 것은 병합 커밋이 아직 없어서 APP-DIR의 전례대로 「닫힘(꾸러미 LIC, ADR 0048)」로 적었다.

## gate 출력

```
[gate] Selection: owners of changed files [hbs_catalog, hbs_cli, hbs_files, hbs_sim, hbs_view_results, hbs_workspace]; crate entries []; readers of changed files [hbs_catalog (docs/interfaces/hbs_catalog.md, fixtures/s7/csv/std.digests), hbs_cli (fixtures/s10/control/agent-started.run.jsonl, fixtures/s9/operator/answered.run.jsonl), hbs_control_mcp (fixtures/s10/control/agent-started.run.jsonl, fixtures/s9/operator/answered.run.jsonl), hbs_files (fixtures/s7/csv/std.digests), hbs_record (fixtures/s9/measurements/group_fail.run.jsonl), hbs_runs (fixtures/s10/control/agent-started.run.jsonl, fixtures/s9/operator/answered.run.jsonl), hbs_view_results (fixtures/s10/control/agent-started.run.jsonl, fixtures/s9/operator/answered.run.jsonl), hbs_view_run (fixtures/s9/operator/answered.run.jsonl), hbs_view_source (fixtures/s7/csv/std.digests), hbs_wire (fixtures/s10/control/agent-started.run.jsonl, fixtures/s9/operator/answered.run.jsonl), hbstudio (fixtures/s9/operator/answered.run.jsonl)]; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 18 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] Note: workspace-wide files changed (deny.toml); core mode still checks only the selection; the full gate covers the rest
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 3257 file(s) from 83 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 876 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

gate는 지금 커밋과 같은 트리에서 돌았다. 그때 모든 변경이 색인에 올라 있었고, 커밋 앞뒤로 `git diff`가 없다. 테스트 결과 줄 47개가 모두 `0 failed`다.

## 계약과 다른 점, 남은 것

- 범위 밖이라 고치지 않은 글. 지금 제품 std를 0.7.0으로 적는다(리드에게 요청 1):
  - `crates/hbs_catalog/src/pack.rs` 36행, `PackState::Product`의 문서 주석 "the shipped std 0.7.0."
  - `docs/architecture/code-map/io.md` 1048행 `version = "0.7.0"`(`packs/std` 표), 1058행 "개정의 선례 … 17.4~17.6절"
  - `docs/interfaces/hbs_cli.md` 2157행, `docs/interfaces/hbs_engine.md` 1521행의 "지금 판 0.7.0"
  - `docs/manual/README.md` 2685행 "이 판이 아는 std(0.7.0)". 3748행 "std 팩 0.7.0의 `supply` 쌍둥이는"은 개정의 이름으로도 읽힌다.
  - 참고: `docs/spec/functional-spec.md`의 FS-UI-10은 창의 바깥 모서리(ADR 0049)를 적지 않는다(WIN-CORNER의 몫).
- `deny.toml`이 바뀌어서 gate가 "the full gate covers the rest"라고 적었다. 바뀐 것은 주석뿐이다.
- README가 GitHub에서 그려지는 모양(배지)은 확인하지 않았다(화면 읽기 금지). 소유자 확인 M-README의 몫이다.
- `docs/adr/README.md`의 0048 색인 줄은 지시대로 더하지 않았다.

## 의존성과 lock 변경

없음. `Cargo.toml`(뿌리와 51개)과 `Cargo.lock`은 바꾸지 않았다(`git diff --stat b4e92373 HEAD -- '*Cargo.toml' Cargo.lock` 출력 없음).

## 리드에게 요청

1. 위 「계약과 다른 점, 남은 것」의 범위 밖 글 다섯 곳을 0.7.1로 맞추는 몫을 정해 주십시오: `hbs_catalog/src/pack.rs`, `code-map/io.md`, `hbs_cli.md`, `hbs_engine.md`, 설명서.
2. 병합 뒤 `docs/process/handover.md` 3.3의 「닫힘(꾸러미 LIC, ADR 0048)」 둘을 병합의 main 커밋으로 바꾸고, `docs/adr/README.md`에 0048 줄을 더해 주십시오.
3. 판을 패치 자리(0.7.1)로 올린 판단(설계 결정 첫 항목)을 확인해 주십시오. 부 자리(0.8.0)로 정하면 판 글자와 다이제스트를 다시 세야 합니다.
4. 실행 환경이 `report.md` 쓰기를 막아 이 본문을 마지막 메시지로 냅니다. `D:\hbstudio-wt\coord\packages\LIC\report.md`에 옮겨 주십시오.

REPORT LIC c5cf8930a16e302607ec4f381d9914932c0d0e66 gate=PASS
