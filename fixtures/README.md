# fixtures

시험에만 쓰는 데이터를 둔다. 1단계 계약에서 정한 규칙이다. 제품이 싣는 데이터(`packs/std/`)는 여기에 두지 않지만, 기준으로 쓰이므로 아래 표와 규칙이 함께 다룬다.

## 파일과 주인

| 파일 | 주인(계약) | 판 필드 | 비교하는 방법 | 읽는 크레이트 |
|---|---|---|---|---|
| `fixtures/s1/types/supply.type.toml`(1단계에 제품 데이터 `packs/std/types/supply.type.toml`이던 바이트의 얼린 사본. 아래 2단계 절의 덧붙임 1) | 17 | `type = "supply@1"`의 major | 복호한 값이 `hbs_catalog::fixtures::supply_v1()`과 같다 | `hbs_catalog`, `hbs_files`, `hbs_simhost`, `hbs_record`(그 다이제스트 `digest_supply_v1()`). `hbs_sim`은 이 파일을 읽지 않고 손으로 만든 값 `supply_v1()`만 쓴다. S2-N16b부터 `hbs_cli`는 읽지 않는다 |
| `fixtures/s1/project/tests/*.hbt` | 15 | `hbt 1`(줄이 없어도 1이다. 설계 6.2) | 해석한 값이 `script_<id>()`와 같다 | `hbs_script`, `hbs_plan`, `hbs_cli` |
| `fixtures/s1/script/lossless/*.hbt` | 15 | 없음(바이트 사례) | 계약 15의 덮음과 범위 성질. 파일마다 그 바이트 성질을 확인하는 시험이 있다 | `hbs_script` |
| `fixtures/s1/script/diag/*.hbt`, `*.diag` | 15 | 첫 줄 `hbs-diag 1` | 계약 15의 `parse`에서 `.hbt`의 진단이 `.diag`의 줄과 정확히 같았다(위치, 심각도, 층, 종류, 범위). 2단계의 `parse`는 다른 진단을 내므로 얼린 1단계 기준이고, `hbs_script`의 `tests/diag`가 그 꼴과 위치를 데이터로 본다(2단계 절의 덧붙임 5) | `hbs_script` |
| `fixtures/s1/project/duts/*.toml` | 16 | `schema = 1`(프로필) | 해석한 트리가 트리 fixture와 같고, 복호한 값이 모델 fixture와 같다 | `hbs_files`, `hbs_bench`, `hbs_simhost`, `hbs_cli` |
| `fixtures/s1/digests/*.txt` | 15, 16, 17, 19 | 첫 줄 `hbs-digests 1` | 파일 바이트의 `hbs_files::digest`가 적힌 값, 그리고 주인의 Rust 다이제스트 fixture와 같다. 계산한 레지스트리 다이제스트와 실행 입력 다이제스트가 `runs.txt`와 같다 | `hbs_files` |
| `fixtures/s1/runs/*.run.jsonl` | 19 | 머리 줄의 `record` | 줄 수가 같다. 1번 줄은 `hbs_wire::record::mask_header`를 거친 뒤 같다. 나머지 줄은 바이트가 같다 | `hbs_wire`, `hbs_run_store`, `hbs_cli` |
| `fixtures/s1/runs/variants.lines` | 19 | 첫 줄 `hbs-lines 1 record` | 줄마다 `line_variants()`의 같은 자리 원소로 복호되고, 다시 같은 바이트로 부호화된다 | `hbs_wire` |
| `fixtures/s1/transcripts/*.transcript` | 18 | 첫 줄 `hbs-transcript 1 bundle A` | 줄마다 `mask_transcript_line`을 거친 뒤 바이트가 같다 | `hbs_wire`, `hbs_simhost`, `hbs_cli`(재생 상대의 각본으로도 쓴다) |
| `fixtures/s1/transcripts/variants.lines` | 18 | 첫 줄 `hbs-lines 1 bundle A` | 줄마다 복호되고, 다시 같은 바이트로 부호화된다. 예외는 모르는 멤버가 든 네 줄(파일의 4, 17, 18, 26줄)이다: 읽으면 그 이름이 `unknown_fields`에 오고, 모르는 멤버는 값에 들지 않으므로 다시 쓴 바이트는 원래 줄이 아니다(`hbs_wire.md` 9.2절) | `hbs_wire`, `hbs_cli`(응답 대응표) |
| Rust fixture, `crates/<crate>/src/fixtures/**` | 그 크레이트의 계약 | 없음(코드) | `==`로 비교한다 | 하류 크레이트의 시험 |

## 규칙

1. **위치.** 제품 데이터는 제품이 싣는 곳(`packs/std/`)에 있다. 시험에만 있는 것은 `fixtures/s1/` 아래에 있다. Rust fixture 코드는 그 타입을 가진 크레이트의 `src/fixtures/`에 있다. 크레이트끼리 소스 파일을 나누지 않는다(`tools/README.md`의 정책 결정 23). 데이터는 `include_str!`과 `include_bytes!`로 나눈다. 순수 크레이트는 파일을 읽을 수 없으므로(시험에서도 `std::fs`와 `std::path`가 금지다) 상대 경로 리터럴로 데이터를 박아 넣는다. 그 경로는 크레이트 디렉터리를 벗어나도 되지만 훑기가 덮는 파일(저장소 안, git이 무시하지 않는 것, `target\` 밖)이어야 한다(S7-T).
2. **손으로 만든다.** 기준 파일은 계약 문서와 설계에서 쓰고, 시험 대상 코드가 낸 것을 옮기지 않는다(`docs/architecture/quality-rules.md`의 TS-5, TS-16, FX-3). 다이제스트는 독립된 도구(`Get-FileHash -Algorithm SHA256`)로 계산한다. 레지스트리 다이제스트와 실행 입력 다이제스트는 그 입력 글을 임시 파일에 써서 계산하고, `runs.txt`가 그 글을 보인다. 계약 꾸러미의 보고서가 쓴 명령을 적는다.
3. **구현 꾸러미에게는 읽기 전용이다(gate가 확인한다).** 구현 꾸러미의 범위에는 `fixtures/`, `packs/`, `docs/interfaces/`, 크레이트의 `src/fixtures/`가 없다. 그래서 그 편집은 gate의 `paths` 단계가 거절한다. 틀려 보이는 기준은 고치지 않고 보고서의 "리드에게 요청"에 적는다.
4. **다시 만들기.** 기준 파일과 fixture 모듈을 바꾸는 것은 계약 변경 꾸러미뿐이다. 형식이 바뀌면 그 파일의 판 필드를 올린다. 내용만 바뀌면(fixture 시험을 고친 경우) 올리지 않는다. 기록과 대화록이 다이제스트를 인용하므로, 인용된 입력을 고치면 다이제스트 파일, 기록, 대화록이 같은 꾸러미에서 함께 바뀐다.
5. **바이트.** fixture 파일은 모두 LF이고 BOM이 없다. 예외는 `fixtures/s1/script/lossless/*`뿐이다. `.toml` 파일은 언제나 LF다(gate의 `format` 단계). CRLF, BOM, 겹친 키가 든 TOML 입력은 시험 코드에서 바이트 리터럴로 만든다. git은 아무것도 변환하지 않는다(`* -text`). gate의 글 훑기 때문에 여기의 파일은 올바른 UTF-8(BOM과 줄 끝은 자유)이거나 NUL 바이트를 담는다. UTF-8이 아닌 바이트가 필요한 사례는 파일이 아니라 시험 코드의 바이트 리터럴로 쓴다.
6. **값.** 값은 모두 지어낸 자리표시 값이다(`docs/architecture/quality-rules.md`의 FX-2). 이름은 `board_a`, `vbat`, `main` 같은 것이다. 주소는 문서용 주소(192.0.2.0/24)와 시뮬레이터의 주소 꼴(`sim:<역할>`)만 나오고, 장치의 식별자는 눈에 띄는 가짜(모델 `EXAMPLE`, 시리얼 `EXAMPLE0001`)만 나온다: `fixtures/s1/transcripts/variants.lines`의 `device.open` 줄 둘과 그 답이다(`hbs_wire.md` 9.2절). 실제 포트, 실제 주소와 시리얼, 사용자 경로는 나오지 않는다. 기록의 경로 자리(`inputs[].path`)는 가린 `*`다(규칙 7).
7. **가림.** 가림은 `hbs_wire`에 있는 이름 있는 목록 하나와 함수 하나다(`MASKED_HEADER_FIELDS`와 `mask_header`, `MASKED_TRANSCRIPT_FIELDS`와 `mask_transcript_line`). 기준 파일은 가린 자리에 `*`를 둔다. 비교는 그 밖의 차이를 봐주지 않는다. 다른 필드를 가려야 하는 시험은 계약 요청이다.
8. **같은 것을 손으로 쓴 두 모양은 일찍 견준다.** 시나리오의 기록은 타입 있는 사건과 바이트로 둘 다 있고, 그 단계는 계획 fixture와 사건에 둘 다 있다. 엔진 계약은 `events_<id>()`의 단계 참조가 모두 `runnable_<id>()`의 노드를 가리킨다는 자기 시험을 가진다. `hbs_wire`의 구현 꾸러미는 엔진보다 먼저 타입 있는 사건과 바이트를 견준다.

## Rust fixture

- 다른 크레이트가 쓰는 타입을 가진 크레이트는 cargo 기능 `fixtures` 뒤에 `pub mod fixtures`를 둔다. 모듈은 디렉터리 `crates/<crate>/src/fixtures/`(`mod.rs`와 파일들)다.
- 기능 전달: 크레이트의 `fixtures` 기능은 자기 fixture 코드가 부르는 상류 크레이트의 `fixtures` 기능을 켠다. fixture가 있는 `hbs_` 크레이트에 대한 dev 의존은 `features = ["fixtures"]`를 적는다.
- fixture는 손으로 만든 값이다: 구조체 리터럴, `from_parts` 생성자, 박아 넣은 원문에서 줄 번호와 토큰 글로 바이트 범위를 찾는 작은 빌더. 해석기, 복호기, 계획기, 가드, 판정 접기, 코덱을 부르지 않는다. fixture는 계약 커밋에서 이미 컴파일되고 실제 값을 돌려준다.
- fixture 코드는 라이브러리 코드다. `unwrap`과 `expect`를 쓰지 않는다. 찾으라는 것을 찾지 못한 빌더는 fixture 이름과 빠진 것을 적은 `panic!`으로 알린다. 가진 크레이트는 실패하지 않는 도우미(`name("main")`, `volts(12, 0)` 같은 것)를 주어, 하류 fixture 코드가 실패할 수 있는 호출을 할 일이 없게 한다.
- gate는 모든 cargo 단계를 `--all-features`로 돌린다. 그래서 gate가 만든 실행 파일에는 fixture 코드가 링크된다. 제품 경로는 fixture를 부르지 않는다. 손으로 돌리는 `.\tools\cargo.ps1 test -p <크레이트>`에도 `--all-features`가 필요하다.

## 2단계 (`fixtures/s2/`)

2단계 계약 꾸러미(S2-C1~S2-C3)가 만든다. 경로와 주인은 꾸러미 S2-C 계획 1.2절이다. 위의 규칙 1~8은 `fixtures/s2/`에도 그대로이고, 다른 것은 아래 "규칙에 덧붙임"뿐이다. 계약 50은 명령줄과 적재의 계약이다(S2-C 결정 2절). 이 절은 계약 행 a1이 쓰고, 뒤의 행이 보고한 차이를 꾸러미 S2-C3 행 j3이 고쳤고, 전환 꾸러미 S2-CX가 std 팩의 자리(덧붙임 1)와 물러난 기준(덧붙임 5)을 맞췄고, 단계 끝 손질(꾸러미 S2-D3)이 얼린 사본의 행과 덧붙임 5를 결정 52절에 맞췄다. 기준 파일을 손으로 쓴 방법과 그 시험은 주인의 설명 문서가 적는다.

### 파일과 주인

| 파일 | 주인(계약) | 판 필드 | 비교하는 방법 | 읽는 크레이트 |
|---|---|---|---|---|
| `packs/std/pack.toml`(제품 데이터. S2-CX 전까지 `fixtures/s2/packs/std/`에 옮겨 두었다, 덧붙임 1) | 24 | `host_api` | 읽은 매니페스트가 std 팩의 fixture 값과 같다 | `hbs_files`, `hbs_cli` |
| `packs/std/types/{supply,relay,debugger,console,can,raw}.type.toml`(제품 데이터. S2-CX 전까지 옮겨 두었다, 덧붙임 1) | 24 | `type`의 major | 복호한 값이 그 타입의 `hbs_catalog::fixtures` 값(`std_supply_v1()` 같은 2단계 이름)과 같다 | `hbs_files`, `hbs_catalog`, `hbs_sim`, `hbs_simhost`, `hbs_cli` |
| `fixtures/s2/example/hbstudio.toml`, `duts/ecu_a.dut.toml`, `duts/ecu_b.dut.toml`(`ecu_b`는 `ecu_a`를 잇는다), `benches/desk3.bench.toml`, `.hbstudio/packs/acme.relay8/**` | 23 | 스키마에 있는 곳의 `schema = 1` | 복호한 값이 `hbs_bench::fixtures` 값과 같다. 프로젝트 폴더가 필요한 시험은 그 경로를 `hbs_files::fixtures::example_project()`에서 받고 글로 적지 않는다(데모 프로젝트는 `demo_project()`) | `hbs_files`, `hbs_bench`, `hbs_plan`, `hbs_cli`, G 차선의 시험 |
| `fixtures/s2/example/build/ecu_{a,b}/app.elf` | 23 | 없음(바이트) | 길이, magic, 다이제스트의 자기 시험. 다이제스트는 `example.txt`의 두 줄(`build/ecu_a/app.elf`, `build/ecu_b/app.elf`)이고 `hbs_files::fixtures::digest_elf_ecu_a()`, `digest_elf_ecu_b()`와 같다. 읽은 구간이 문서의 구간 표(`segments_elf_ecu()`)와 같다 | `hbs_files`, `hbs_bench`, `hbs_record`(머리의 이미지 해시) |
| `fixtures/s2/example/duts/ecu_a.sim.toml` | 24 | `schema = 1` | 복호한 값이 `hbs_bench::fixtures`의 모델 값과 같다 | `hbs_bench`, `hbs_sim`, `hbs_simhost`, `hbs_cli` |
| `fixtures/s2/example/tests/boot.hbt`, `commands/power.hbt` | 22 | `hbt 1`(줄이 없어도 1이다) | 해석한 값이 `script_<id>()`와 같다. 글이 설계 14장에 바이트 그대로 있다 | `hbs_script`, `hbs_plan`, `hbs_cli`, G 차선의 시험 |
| `fixtures/s2/example/tests/s1_boot.hbt`, `s2_flash.hbt`, `s3_cycle.hbt` | 22 | `hbt 1` | 해석한 값이 `script_<id>()`와 같다. 글이 설계 6.11절에 바이트 그대로 있다 | `hbs_script`, `hbs_plan`, `hbs_engine`, `hbs_cli`, G 차선의 시험 |
| `fixtures/s2/example/tests/suite.hbt`, `stream_faults.hbt`, `pair_a.hbt`, `pair_b.hbt` | 29(행 g가 쓰고 행 j1이 고쳤다) | `hbt 1` | 해석한 값이 `hbs_script::fixtures`의 시나리오 값과 같다. 무손실 속성의 파일 목록에 든다 | `hbs_script`, `hbs_plan`, `hbs_engine`, `hbs_cli` |
| `fixtures/s2/script/{lossless,diag,fix,fmt}/**` | 22 | `.diag`는 첫 줄 `hbs-diag 1`. 바이트 사례와 쌍은 없음 | `hbs_script.md`의 규칙(덮음과 범위 성질, 진단 줄, 고침 쌍, 정리 쌍). 진단 사례의 표는 `hbs_script::fixtures::S2_DIAG_CASES`다 | `hbs_script`, `hbs_cli`(`fmt`) |
| `fixtures/s2/errors/*.hbt` | 22 | `hbt 1` | 설계 6.9절의 진단을 내도록 쓴 오류 말뭉치다. 설계에는 이 파일의 글이 없어서 바이트로 대조하지 않는다. 6.9절 목록의 실수를 담은 줄과, `hbs_script` 층(구문과 구조)의 기대 줄(`hbs_script::fixtures`의 `ERRORS_BOOT_SCRIPT_DIAG`, `ERRORS_CYCLE_SCRIPT_DIAG`)을 시험한다. 위치는 이 파일의 것이고 6.9절의 목록이 그 위치를 적는다(OD-25 (a), `hbs_script.md` 27.4절) | `hbs_script`, `hbs_plan`, `hbs_cli` |
| `fixtures/s2/errors/boot.diag`, `cycle.diag` | 25 | 첫 줄 `hbs-diag 1` | 스크립트 층의 줄(`ERRORS_*_SCRIPT_DIAG` 그대로)과 결합 층의 줄이다. 진단이 `.diag`의 줄과 정확히 같다(`hbs_plan::fixtures::error_corpus()`, `hbs_plan.md` 4.13.3) | `hbs_plan`, `hbs_cli` |
| `fixtures/s2/errors/boot.messages` | 25 | 첫 줄 `hbs-messages 2`(꾸러미 UXR-L3: 값 뒤 조사를 없앤 판) | 그다음 설계 6.9절의 열 줄이다. 줄 꼴은 `hbs_cli.md` 7.3절의 것이고, 경로 자리는 파일 이름, 위치는 말뭉치의 것이다(OD-25 (a)). 글이 6.9절의 글이고 그 위치와 종류가 말뭉치의 진단이다(`TEXT_ERRORS_BOOT_MESSAGES`) | `hbs_plan`, `hbs_cli` |
| `fixtures/s2/checks/<줄기>_pass.hbt`, `<줄기>_fail.hbt`, `<줄기>_fail.diag`(줄기는 검사 종류 이름의 `-`를 `_`로 바꾼 것) | 25 | `hbt 1`. `.diag`는 `hbs-diag 1` | 정적 검사 종류마다 통과 파일(진단 없음), 실패 파일(실패하는 자리 하나), 그 진단이다(`hbs_plan::fixtures::check_cases()`, `hbs_plan.md` 4.13) | `hbs_plan`, `hbs_cli` |
| `fixtures/s2/checks/duts/check_roles.dut.toml`, `check_order.dut.toml` | 25 | `schema = 1` | 프로필이 잘못을 지닌 검사 사례가 쓰는 프로필 둘이다. 키와 범위가 `hbs_plan::fixtures::dut_check_roles()`, `dut_check_order()`의 값과 같다(`TEXT_DUT_CHECK_ROLES`, `TEXT_DUT_CHECK_ORDER`) | `hbs_plan`, `hbs_cli` |
| `fixtures/s2/plans/<id>.plan`(`s1_boot`, `s2_flash`, `s3_cycle`, `suite`, `stream_faults`, `pair`, `ex_boot_ecu_a`, `ex_boot_ecu_b`, `demo_fan`, `demo_fan_limit`) | 25 | 첫 줄 `hbs-plan 1` | `render(plan_<id>())`가 파일 바이트와 같다(`TEXT_PLAN_<ID>`) | `hbs_plan`, `hbs_cli` |
| `fixtures/s2/demo/**`(`runs/`, `transcripts/` 밖: 프로젝트, 팩 `demo`, 프로필 `rig_a`, 모델, `tests/fan.hbt`, `tests/fan_limit.hbt`) | 30 | 위의 같은 종류와 같다 | 위의 같은 종류와 같다 | `hbs_files`, `hbs_catalog`, `hbs_bench`, `hbs_sim`, `hbs_plan`, `hbs_engine`, `hbs_cli` |
| `fixtures/s2/runs/{s1_boot,s2_flash,s3_cycle,suite,stream_faults,pair}.run.jsonl`, `fixtures/s2/demo/runs/{demo_fan,demo_fan_limit}.run.jsonl` | 29, 30(기준 행 j1이 썼다) | 머리 줄의 `record` | 머리 줄은 `hbs_wire::record::mask_header`를 거친 뒤 같다. 나머지 줄은 바이트가 같다. 타입 있는 꼴은 `hbs_record::fixtures::events_<id>()`, 결과는 `result_<id>()`, `exit_<id>()`다(`hbs_record.md` 16.5절) | `hbs_record`, `hbs_wire`, `hbs_engine`, `hbs_run_store`, `hbs_cli` |
| `fixtures/s2/runs/s3_cycle.trace.jsonl` | 29 | 없음(첨부. 줄마다 기록 줄의 꼴) | `s3_cycle`의 첨부 `attachments/trace.jsonl`과 바이트가 같다. 타입 있는 꼴은 `trace_s3_cycle()`다 | `hbs_record`, `hbs_wire`, `hbs_run_store`, `hbs_cli` |
| `fixtures/s2/runs/stream_faults_raw.lines` | 29 | 첫 줄 `hbs-lines 1 raw item` | `stream_faults`가 알아듣지 못한 항목 셋의 JSON 글이다. 기록과 대화록이 그 바이트를 지닌다(`TEXT_RAW_ITEMS_STREAM_FAULTS`). 전송 멤버 이름을 담으므로 Rust 글자가 아니라 데이터 파일이다(설계 11장 규칙 5) | `hbs_record`, `hbs_wire`, `hbs_cli` |
| `fixtures/s2/runs/variants.lines` | 29 | 첫 줄 `hbs-lines 1 record` | 줄마다 `hbs_record::fixtures::line_variants_b()`의 같은 자리 원소로 복호되고 다시 같은 바이트로 부호화된다(기록의 B부) | `hbs_record`, `hbs_wire` |
| `fixtures/s2/transcripts/{s1_boot,s2_flash,s3_cycle,suite,stream_faults,pair,sim_streams}.transcript`, `fixtures/s2/demo/transcripts/demo_fan.transcript` | 29, 30(기준 행 j2가 썼다) | 첫 줄 `hbs-transcript 1 bundle B` | 줄마다 `mask_transcript_line`을 거친 뒤 바이트가 같다. 예외는 `sim_streams`의 오류 `rejected` 두 줄이다: 그 `detail` 글은 계약이 아니므로(`hbs_sim.md` 22절) `code`, `message`, `data.kind`와 `detail`이 비지 않은 글인지로 견준다(`hbs_wire.md` 20.6절, 20.11절의 6). 기준 기록이 있는 것은 그 기록과 같은 이야기를 한다(`hbs_wire.md` 20절). `stream_faults`는 재생 상대의 각본, `sim_streams`는 시뮬레이터만의 시험이다 | `hbs_wire`, `hbs_simhost`, `hbs_cli`(재생 상대의 각본으로도 쓴다) |
| `fixtures/s2/transcripts/variants.lines` | 29 | 첫 줄 `hbs-lines 1 bundle B` | 줄마다 복호되고 다시 같은 바이트로 부호화된다. 예외는 모르는 멤버가 든 줄(34, 35, 41줄)이고, 5줄의 `ratings` 안의 모르는 멤버는 `ratings_from_wire`가 낸다(`hbs_wire.md` 20.7절) | `hbs_wire`, `hbs_cli` |
| `fixtures/s2/runs/a_<id>.run.jsonl`(아홉: `pass`, `fail_current`, `fail_teardown`, `limit_static`, `foreign_setpoint`, `nothing`, `no_verdict`, `peer_faults`, `sim_lost`) | 29(기준 행 j3이 썼다) | 머리 줄의 `record` | 2단계의 적재와 std 팩으로 1단계 시나리오(`fixtures/s1/project/**` 그대로)를 다시 낸 것이다. 1단계 기록에서 머리(`registry`는 `registry.txt`의 `registry std`, `input_digest`, 2단계 `supply.type.toml`, `packs`)와 `a_peer_faults`의 엔진 해제 한 줄만 다르다. 비교는 위의 기록 행과 같다(`hbs_record.md` 16.6절) | `hbs_wire`, `hbs_run_store`, `hbs_cli` |
| `fixtures/s2/transcripts/a_<id>.transcript`(여덟: 위에서 `limit_static`, `nothing`을 빼고 `sim_faults`를 더한다) | 29(기준 행 j3이 썼다) | 첫 줄 `hbs-transcript 1 bundle B` | 1단계 대화록에서 형식 줄, `initialize`의 타입 집합 다이제스트(`runs.txt`의 `types board_a`), `main`의 열기 답(2단계 쌍둥이의 그룹과 정격), `a_peer_faults`의 해제 교환 하나, `a_sim_faults`의 묶음 밖 메서드(어느 묶음도 쓰지 않는 예약한 이름 `fixture.no_such_method`)와 타입에 없는 멤버(2단계 `supply@1`이 선언하지 않는 `undeclared`. 1단계의 `trip`은 2단계 타입의 사건 읽기다)만 다르다. 비교는 위의 대화록 행과 같다(`hbs_wire.md` 21절) | `hbs_wire`, `hbs_simhost`, `hbs_cli`(재생 상대의 각본으로도 쓴다) |
| `fixtures/s2/digests/*.txt` | 쓰는 단위마다 한 파일: `tests.txt` 22, `example.txt` 23, `std.txt` 24(타입), `model.txt` 24(쌍둥이 행), `registry.txt` 26, `scenarios.txt` 29, `demo.txt` 30, `runs.txt` 29 | 첫 줄 `hbs-digests 1` | 아래 "다이제스트 파일의 두 꼴" | `hbs_files`, `hbs_catalog`, `hbs_bench`, `hbs_script`, `hbs_record`, `hbs_wire`, `hbs_simhost`, `hbs_cli` |

### 다이제스트 파일의 두 꼴

- **파일의 줄.** `sha256:<소문자 16진수 64자>`, U+0020 둘, 저장소 뿌리에서의 경로다(1단계 `tests.txt`의 꼴). 그 파일 바이트의 `hbs_files::digest`가 적힌 값과 같고, 주인의 Rust 다이제스트 fixture와 같다. `tests.txt`, `example.txt`(이미지 둘 포함), `std.txt`, `model.txt`, `scenarios.txt`의 줄과 `demo.txt`의 파일 여덟이 이 꼴이다.
- **해시한 글의 블록.** 줄 `sha256:<16진수 64자>`, U+0020 둘, **이름표**(경로가 아니다: 해시한 것이 파일이 아니다), 그 뒤에 U+0020 둘로 시작하는 해시한 글의 줄들이다. 줄마다 앞의 두 칸을 빼고 LF를 붙여 이은 바이트의 SHA-256이 블록의 값이다(`hbs_files.md` 29.4절). 1단계 `runs.txt`가 글을 `digest_texts/`의 따로 된 파일에 둔 것과 달리 글이 블록 안에 있다.
  - `registry.txt`: `pack <id> <판>`(팩 다이제스트), `registry std`, `registry example`(레지스트리 내용 다이제스트), `run sample`(실행 입력 다이제스트의 견본).
  - `demo.txt`: `pack demo 0.1.0`, `registry demo`.
  - `runs.txt`: `run <id>`(기준 실행 열일곱의 실행 입력 다이제스트: 행 j1의 여덟과 `a_<id>` 아홉. 그 기록 머리의 `input_digest`), `types ecu_a`, `types rig_a`, `types board_a`(그 프로필로 도는 실행이 시뮬레이터에 주는 타입 파일의 타입 집합 다이제스트. 대화록 `initialize`의 `manifest_sha256`). 2단계 기록 머리의 `registry`는 레지스트리 내용 다이제스트이고(`hbs_cli.md` 20.15절의 12), 타입 집합 다이제스트는 `initialize`에만 있다(1단계 머리의 `registry`와 다르다). 표와 값은 `hbs_record.md` 16.6절이다.
- 값은 해시한 글을 임시 파일에 써서 두 도구(`sha256sum`, `Get-FileHash -Algorithm SHA256`)로 따로 계산한다(규칙 2). 시험은 `hbs_files`로 다시 해시하고 인용하는 쪽과 견준다.
- **재발행(계약 변경 S3-CS 행 CS-c).** std 팩 개정 0.3.0(`std.txt`의 `pack.toml`, `supply.type.toml`, `debugger.type.toml` 줄)으로 `registry.txt`의 `pack std` 블록(이름표 `pack std 0.3.0`), `registry std`, `registry example`, `demo.txt`의 `registry demo`, `runs.txt`의 모든 `run` 블록과 `types ecu_a`, `types rig_a`, `types board_a`의 값을 제자리에서 다시 냈다. 판 줄(`hbs-digests 1`)은 그대로다. 아래 덧붙임 7.

### Rust fixture (2단계)

위의 데이터 파일과 함께 다른 크레이트가 쓰는 이름이다. 모든 이름은 그 크레이트의 설명 문서의 fixture 절에 있다.

| 크레이트 | 이름 | 무엇 |
|---|---|---|
| `hbs_files` | `product_place()`, `example_project()`, `demo_project()` | 제품 팩 자리, 곧 저장소의 `packs/`(아래 덧붙임 1), 예제 프로젝트 폴더, 데모 프로젝트 폴더. 저장소를 찾는 방법은 1단계 설치 시험과 같다 |
| | `ELF_ECU_A`, `ELF_ECU_B`, `digest_elf_ecu_a()`, `digest_elf_ecu_b()`, `segments_elf_ecu()` | 두 이미지의 바이트, 다이제스트(`example.txt`), 구간 |
| `hbs_plan` | `plan_<id>()`, `runnable_<id>()`, `TEXT_PLAN_<ID>` | 2단계 시나리오 열의 계획과 그 `.plan` 글(`demo_fan_limit`은 `runnable_`이 없다) |
| | `completion_cases()`, `plan_every_form()` | 완성 표의 경우들(`hbs_plan.md` 8절)과 계획 글의 모든 꼴을 담은 계획(`render`의 시험) |
| | `check_cases()`, `error_corpus()`, `dut_check_roles()`, `dut_check_order()` | 정적 검사의 사례, 오류 말뭉치, 검사 프로필 둘 |
| | `plan_<id>_s2()`, `runnable_<id>_s2()`(`pass`, `fail_current`, `fail_teardown`, `foreign_setpoint`, `sim_lost`) | 1단계 계획 fixture의 2단계 짝(OD-20 (b), `hbs_plan.md` 4.13.4). 나머지 넷은 2단계에도 1단계 fixture가 참이다 |
| `hbs_record` | `TEXT_RUN_<ID>`, `events_<id>()`, `result_<id>()`, `exit_<id>()`, `run_input_digest_<id>()`(`s1_boot`, `s2_flash`, `s3_cycle`, `suite`, `stream_faults`, `pair`, `demo_fan`, `demo_fan_limit`) | 행 j1의 기준 기록(`src/fixtures/records_b.rs`, `results_b.rs`, `stage2.rs`) |
| | `TEXT_TRACE_S3_CYCLE`, `trace_s3_cycle()`, `TEXT_RAW_ITEMS_STREAM_FAULTS`, `TEXT_VARIANTS_B`, `line_variants_b()` | 첨부, 알아듣지 못한 항목의 원문, 기록 B부의 변형 줄 |
| | `digest_pack_acme_relay8()`, `digest_image_ecu_a()` | 이 크레이트가 의존하지 않는 `hbs_files`의 값 둘(`registry.txt`, `example.txt`) |

`a_<id>`의 기록과 대화록에는 Rust fixture가 없다: 본문은 1단계 기록의 것이고 그 타입 있는 꼴은 1단계의 `events_<id>()`다. 시험은 파일을 직접 박아 넣는다(`hbs_wire`의 `tests/reissues/`, `hbs_simhost`의 `tests/reissues/`, `hbs_cli`의 `tests/run_digests/`).

### 규칙에 덧붙임

1. **std 팩의 자리(계획 W-5, L-8).** 2단계의 std 팩(매니페스트와 타입 파일 여섯)은 제품 자리 `packs/std/`에 있다(규칙 1). 전환 꾸러미 S2-CX까지는 `fixtures/s2/packs/std/`에 옮겨 두었고 `packs/std/types/supply.type.toml`은 1단계 바이트였다(규칙 1의 예외). 그 예외는 S2-CX가 같은 바이트로 `packs/std/`에 옮겨서 끝났다: 다이제스트는 그대로이고 `fixtures/s2/packs/`는 없다. 1단계 바이트는 얼린 사본 `fixtures/s1/types/supply.type.toml`로 남았고, 1단계 타입 fixture(`hbs_catalog::fixtures`의 `TEXT_SUPPLY_V1`, 그 위의 손으로 만든 `supply_v1()`, `registry_two_majors()`, `registry_with_destructive()`)와 `fixtures/s1/digests/types.txt`가 그 사본을 가리킨다(`types.txt`는 경로 칸만 바뀌었다). 제품 자리가 필요한 시험은 어느 차선이든 `hbs_files::fixtures::product_place()`(저장소의 `packs/`) 하나에서 받고, 제품 자리의 경로를 글로 적지 않는다. 제품 자리의 파일을 경로로 박아 넣는 것과 다이제스트 파일(`std.txt`)의 줄을 그 경로 이름표로 찾는 것도 경로를 글로 적는 것이다: 타입 파일의 바이트는 그 주인 크레이트의 fixture(`hbs_catalog::fixtures`의 `TEXT_STD_SUPPLY` 같은 것)에서 받고, 다이제스트는 그 바이트로 셈하거나 타입 id로 찾는다(`runs.txt`의 `types <프로필>` 블록). 예외는 주인의 fixture 자신과, `std.txt`의 경로 칸과 그것을 견주는 세 시험(`hbs_catalog`의 `tests/std_files`, `hbs_files`의 `tests/std_pack_files`, `tests/registry_digests`)이다: S2-CX가 그 경로만 바꿨다(S2-C 결정 24절의 3). 같은 까닭으로 S2-CX는 `types.txt`의 경로 칸과 그것을 견주는 두 시험(`hbs_catalog`의 `tests/type_file`, `hbs_files`의 `tests/fixture_files`)의 경로, `product_place()`를 보는 `hbs_files`의 `tests/product_place`를 바꿨다. 그 밖의 시험의 기대값은 바뀌지 않았다. `src/`의 단위 시험은 gate의 층 규칙(`tools/README.md`의 "Fixture paths") 때문에 주인의 fixture 모듈을 쓸 수 없다: 그때는 손으로 쓴 최소 선언을 쓰고, 바이트가 바뀔 수 있는 제품 자리의 경로(`packs/std/`)를 글로 적지 않는다(S2-C 결정 51절의 C13).
2. **예제 프로젝트는 하나다.** `fixtures/s2/example/`은 설계 14장의 예제, S1~S3, G 차선의 시험이 함께 쓰는 프로젝트 폴더다. 파일마다의 주인은 위 표다. 시험은 그 폴더를 `hbs_files::fixtures::example_project()`에서 받는다.
3. **값(규칙 6에 덧붙임).** 2단계 파일의 주소는 `192.0.2.0/24`, `localhost`, `EXAMPLE0001` 꼴뿐이다. 시뮬레이터의 주소 꼴은 1단계 그대로 `sim:<역할>`이다.
4. **다이제스트 파일은 쓰는 단위마다 하나다.** 한 단위가 다른 단위를 기다리거나 다른 단위와 파일을 나누지 않는다.
5. **물러난 1단계 기준과 얼린 기준(계획 W-5, 꾸러미 S2-C 결정 52절).** 넓힘이 거짓으로 만드는 1단계 기준은 병합된 코드가 그것으로 통과하는 동안 고치지 않는다. 계약의 행이 그 곁에 2단계 기준을 쓰고, 옛것을 거짓으로 만드는 구현 꾸러미가 같은 꾸러미에서 자기 크레이트의 시험을 새것으로 옮긴다. 거짓이 되는 것은 아래뿐이다. 그 밖의 1단계 기준은 참으로 남고 자리도 그대로다. 묶음 A와 기록 핵심은 얼려 있고 S2-N12가 바이트로 같음을 보인다.

   | 1단계 기준 | 대신하는 것 | 옮기는 꾸러미 |
   |---|---|---|
   | `fixtures/s1/script/diag/*`와 그 사례 표 `hbs_script::fixtures::DIAG_CASES` | `fixtures/s2/script/diag/**`와 `hbs_script::fixtures::S2_DIAG_CASES` | S2-N4a |
   | 팩과 함께 핸드셰이크 다이제스트나 머리 줄이 바뀌는 1단계 프로세스 기준: 대화록 여덟(`fixtures/s1/transcripts/{pass,fail_current,fail_teardown,foreign_setpoint,no_verdict,sim_faults,peer_faults,sim_lost}.transcript`), 기록 아홉(`fixtures/s1/runs/{pass,fail_current,fail_teardown,limit_static,foreign_setpoint,nothing,no_verdict,peer_faults,sim_lost}.run.jsonl`), 그 다이제스트(`fixtures/s1/digests/runs.txt`와 `fixtures/s1/runs/digest_texts/`) | `fixtures/s2/transcripts/a_<id>.transcript`, `fixtures/s2/runs/a_<id>.run.jsonl`, `fixtures/s2/digests/runs.txt`의 `run a_<id>`와 `types board_a` | `hbs_simhost`는 S2-N15, `hbs_cli`는 S2-N16b. 1단계의 변형 줄(`fixtures/s1/runs/variants.lines`, `fixtures/s1/transcripts/variants.lines`)과 `peer_faults_results.lines`는 참으로 남는다 |
   | 1단계 계획 fixture(S2-C 결정 OD-20 (b)) | 행 h2가 쓰는 2단계 짝 `plan_<id>_s2()`, `runnable_<id>_s2()` | S2-N9b |
   | `packs/std/types/supply.type.toml`의 1단계 바이트 | 2단계 `supply.type.toml`(S2-CX가 `fixtures/s2/packs/std/types/`에서 `packs/std/types/`로 옮겼다). 1단계 타입 fixture를 위해 얼린 사본이 `fixtures/s1/types/supply.type.toml`에 남는다(덧붙임 1) | S2-CX |

   전환 꾸러미 S2-CX는 이 표의 파일 가운데 어느 시험도 읽지 않는 것을 지우기로 했으나(계획 L-8), 지운 것은 없다: 모두 아직 읽힌다. 주도 세션이 정했다: 이 파일들은 얼린 1단계 기준으로 남고, 지우는 꾸러미는 없다(꾸러미 S2-C 결정 52절). 묶음 A와 기록 핵심은 얼려 있고, 그것을 읽는 시험은 아직 참인 1단계 동작을 고정한다. 지우려면 그 크레이트들의 1단계 시험을 얻는 것 없이 다시 써야 한다. 물러난 것은 위 셋째 칸의 크레이트의 시험에서다(그 시험은 둘째 칸의 2단계 기준을 읽는다). 다른 크레이트는 그 파일을 얼린 바이트 기준으로 계속 읽는다.

   | 파일 | 아직 읽는 곳(S2-CX의 base `f4f5eae`) |
   |---|---|
   | `fixtures/s1/script/diag/*`(마흔넷) | `hbs_script`의 `src/fixtures/corpus.rs`(`DIAG_CASES`, `diag_case`, `document_primary_value`)와 `tests/diag` |
   | 1단계 대화록 여덟 | `hbs_wire`의 `tests/support`(묶음 A의 바이트 기준) |
   | 1단계 기록 아홉 | `hbs_record`의 `src/fixtures/files.rs`(`TEXT_RUN_<ID>`)와 그것을 쓰는 `hbs_record`, `hbs_wire`, `hbs_run_store`의 시험. `pass.run.jsonl`은 `hbs_run_store`의 `src/units.rs`도 |
   | `fixtures/s1/digests/runs.txt`, `fixtures/s1/runs/digest_texts/*`(열) | `hbs_record`의 `src/fixtures/files.rs`(`TEXT_DIGESTS_RUNS`)와 `tests/files`. `digest_texts/registry.txt`는 `hbs_wire`의 `tests/transcripts`도 |
   | 1단계 계획 fixture | 파일이 아니라 `hbs_plan`의 `src/fixtures/`의 값이다. `hbs_plan`과 `hbs_engine`의 시험이 쓴다(`hbs_plan.md` 4.13.4) |

6. **2단계로 다시 낸 1단계 실행의 `err`.** `a_<id>`는 기록과 대화록이다. 2단계 적재로 돈 그 실행의 `err`(S2-N16b가 고정한다)에는 1단계의 기대(`hbs_cli.md` 10절)에 2단계 검사의 경고(`hbs_plan.md` 4.13.4: `needs-hold`, `energize-unset`, 그리고 2단계 std 팩의 쌍 `output` 때문에 `peer_faults` 6행 `main.on`의 `left-held`)와 레지스트리 문제의 줄(사용자 자리를 읽지 않음, `hbs_cli.md` 20.9절)이 더해졌다. 계약 변경 S3-CS 뒤로 `hbs.exe`는 사용자 자리를 읽고, 사용자 팩이 없는 PC에서는 그 줄이 없다(덧붙임 7).
판정 30.3에서 같은 std 0.3.0의 기술 바이트를 고쳐 2단계 머리 17개, 대화록 16개와 다이제스트 파일 4개를 다시 냈다. 다이제스트 블록은 들여쓰기 두 칸을 제거한 각 줄과 끝 LF를 UTF-8로 이어 SHA-256으로 센다. 제품 실행 파일을 거치지 않고 Node.js `crypto.createHash("sha256")`로 `registry.txt`, `demo.txt`, `runs.txt`의 각 블록과 대조한다.

7. **3단계 전의 재발행(계약 변경 S3-CS 행 CS-c, N 계획 T-6 (i), ADR 0032 S).** 3단계가 2단계 기준의 바이트를 바꾸는 까닭 셋(std 팩 개정 0.3.0, 제품 팩 확인으로 std의 상태가 `product`, 명령줄이 사용자 팩 자리를 읽음)을 한 꾸러미가 모아 1·2단계 기준을 제자리에서 한 번 다시 냈다. 옆에 옛 std를 얼려 두지 않았다(ADR 0032 S): 제품 길의 시험이 std 둘을 다루게 된다.
   - **다시 낸 파일 서른일곱.** 기록 열다섯(`fixtures/s2/runs/`의 `a_fail_current`, `a_fail_teardown`, `a_foreign_setpoint`, `a_limit_static`, `a_no_verdict`, `a_nothing`, `a_pass`, `a_peer_faults`, `a_sim_lost`, `pair`, `s1_boot`, `s2_flash`, `s3_cycle`, `stream_faults`, `suite`의 `.run.jsonl`), 데모 기록 둘(`fixtures/s2/demo/runs/demo_fan.run.jsonl`, `demo_fan_limit.run.jsonl`), 대화록 열다섯(`fixtures/s2/transcripts/`의 `a_fail_current`, `a_fail_teardown`, `a_foreign_setpoint`, `a_no_verdict`, `a_pass`, `a_peer_faults`, `a_sim_faults`, `a_sim_lost`, `pair`, `s1_boot`, `s2_flash`, `s3_cycle`, `sim_streams`, `stream_faults`, `suite`의 `.transcript`), 데모 대화록 하나(`fixtures/s2/demo/transcripts/demo_fan.transcript`), 다이제스트 넷(`registry.txt`, `std.txt`, `runs.txt`, `demo.txt`).
   - **바뀐 것.** 기록은 머리 줄 하나만: `registry`, `input_digest`, 타입 입력의 `in`(std `supply.type.toml`, `debugger.type.toml`), std 팩 항목(`0.3.0`, 새 팩 다이제스트, `state` `product`), 그리고 사용자 자리의 항목 `{"place":"user","state":"not_read"}`이 빠졌다(사용자 팩이 없는 PC의 답). 대화록은 `initialize` 두 줄의 `manifest_sha256`만. 다이제스트 파일은 위 "다이제스트 파일의 두 꼴"의 재발행 글머리의 블록과 `std.txt`의 세 줄만. 판 줄(`record`, `hbs-transcript 1 bundle B`, `hbs-digests 1`)은 오르지 않았다(등록부 5절: 내용만 바뀌었다). 묶음 A·B의 메시지와 기록 줄의 꼴은 그대로다.
   - **그대로인 것.** `fixtures/s1/**` 전부(1단계 기록 머리에는 `packs`가 없고, 덧붙임 1과 5의 얼린 1단계 기준이다), `fixtures/s2/plans/*.plan`, `checks/**`, `errors/**`, `script/**`, `example/**`, `digests/example.txt`, `model.txt`, `scenarios.txt`, `tests.txt`, `runs/s3_cycle.trace.jsonl`, `runs/stream_faults_raw.lines`, 두 `variants.lines`(꼴의 손 견본이라 사용자 자리의 `not_read` 항목이 그대로 남는다). std의 `relay`, `console`, `can`, `raw` 타입 파일과 `std.txt`의 그 줄도 그대로다.
   - **만든 방법.** 새 파일 다이제스트를 `sha256sum`과 `Get-FileHash -Algorithm SHA256`으로 따로 셌다. 블록마다 해시한 글을 꾸러미 worktree의 `target\` 아래 파일에 써서 `sha256sum`으로 세고, 같은 글을 PowerShell이 따로 지은 바이트로 `Get-FileHash`가 세어 스물일곱 블록이 모두 같았다. 기록과 대화록은 그 값으로 옛 값만 글로 바꾸었다(커밋하지 않은 작은 스크립트, 제품 코드를 부르지 않았다): 머리 밖의 기록 줄에 옛 값이 없음도 그 스크립트가 보았다. 시험의 기대는 다이제스트, std의 판·다이제스트·상태, 사용자 자리의 항목과 줄 밖에서 바뀌지 않았다.

## 3단계 (`fixtures/s3/`)

이 절의 "읽는 크레이트"는 파일 바이트를 직접 읽는 크레이트와 그 손 Rust fixture를 소비하는 크레이트를 함께 뜻하며, 후자는 "fixture 소비"로 구별한다.

3단계 계약 꾸러미가 만든다. 경로와 주인은 꾸러미 S3-C 계획 5.1절이다. 위의 규칙 1~8과 2단계 절의 덧붙임은 `fixtures/s3/`에도 그대로다. 3단계 손 기준은 레지스트리, 팩, 실행 입력 다이제스트를 담으면 계약 변경 S3-CS 뒤의 바이트로 쓴다(N 계획 T-6, 2단계 절의 덧붙임 7). 동결 한계 4와 8을 닫아 바뀌는 바이트는 1·2단계 파일을 고치지 않고 이 절에 옆으로 쓴다(T-6 (ii)). 제품 데이터 자리 `templates\`, `conformance\`는 규칙 1의 덧붙임이 다룬다(S3-C3b 행 e). 소절마다 그 소절을 쓰는 행이 본문을 채우고, 같은 때 여러 꾸러미가 이 파일을 고치므로 저마다 자기 소절의 자리 줄만 바꾼다(T-11).

| 손 기준 | 계약·판 | 내용·소비자 |
|---|---|---|
| `fixtures/s3/digests/run-import.txt` | S3-CX d·판정 60, 계약 23·26·50, `hbs-digests 2` | CLI와 작업공간이 실제 import를 찾아 읽은 실행 입력의 같은 손 기준. 입력 바이트와 계산은 계약 26의 39절에 있다 |
| `fixtures/s3/runs/arming_checks.lines` | S3-C1b e의 작은 계약 변경, 계약 32a·53; `hbs-lines 1 record` | 성공한 무장의 실제 검사 상세·검사 안 함·watchdog 예외를 보존하는 손 줄과 `hbs_record::fixtures::arming_checks()` / `TEXT_ARMING_CHECKS`. wire의 일반 JSON 읽기로 두 손 값을 비교한다. 제품 코덱은 아직 S3-N4w 단계 표지이며 r2의 변형 줄에도 이 규칙을 적용한다 |

판정 60의 판 2는 유효한 HBT 원문 `import 'commands.hbt'`와 마지막 LF를 포함한 UTF-8 바이트를 사용한다. Node.js의 `crypto.createHash('sha256')`와 PowerShell의 `System.Security.Cryptography.SHA256.ComputeHash`로 각각 계산했다. 테스트 세 줄과 가져온 그룹 두 줄, 예제 DUT와 sim 파일은 각자의 바이트를 해시하고 레지스트리는 기존 `registry example` 손 값을 쓴다. `test`, `dut`, `sim`, `import`, `registry` 순서로 이름·공백·다이제스트·LF를 연결한 UTF-8 바이트의 SHA-256은 `405d9eb8bbdbbf8c0e5f7e3c553ba44d0131901118c4835c42c281f23043ccc1`이다.

### control

대화록의 주인은 **계약 33e, S3-C2f 행 a4**이며 클라이언트 결함 줄은 S3-N4c의 손 시험 자료다. [hbs_wire.md](../docs/interfaces/hbs_wire.md) 25.4·25.4.1절의 손 교환이다. 파일은 UTF-8 LF, BOM·빈 줄·탭·끝 공백 없음이다. 줄 수는 판 줄을 포함한다.

| 파일 (`s3/control/` 아래) | 판 필드·줄 수 | 비교 방법 | 읽는 크레이트 |
|---|---|---|---|
| `c_handshake.transcript` | `hbs-transcript 1 control`, 5 | 악수·끝내기의 순서·봉투·몸 멤버 차례 | hbs_wire, 후속 hbs_engine_client·hbs_cli |
| `c_s1_boot.transcript` | 같은 판, 10 | s1_boot의 입력·실행 다이제스트와 첫 테스트 위치; 원시 제어 상대는 finished 뒤 credit 반환 | hbs_wire, 후속 hbs_engine_client·hbs_cli |
| `c_digest.transcript` | 같은 판, 7 | s1_boot의 테스트 기대 해시 하나만 다름, 두 값·경로·CLI 8.2절 오류 글 | hbs_wire, 후속 hbs_engine_client·hbs_cli |
| `c_refused.transcript` | 같은 판, 8 | a_limit_static의 입력, started 뒤 종료 2·완전한 기록; 진행 없음 | hbs_wire, 후속 hbs_engine_client·hbs_cli |
| `c_stop.transcript` | 같은 판, 12 | a_sim_lost 입력·첫 진행, credit, 정지 접수와 종료 2를 구별 | hbs_wire, 후속 hbs_engine_client·hbs_cli |
| `held_sim.script` | `hbs-transcript 1 bundle B`, 15 | a_sim_lost 대화록의 교환 바이트 그대로, 마지막 exit만 hold로 바뀜 | hbs_wire 자체 시험, 후속 hbs_testkit·hbs_cli |
| `c_engine_lost.script` | `hbs-transcript 1 control engine lost after progress`, 7 | s1_boot의 started·첫 진행 뒤 exit 1 | hbs_wire 자체 시험, 후속 hbs_testkit·hbs_engine_client·hbs_station |
| `c_outcome_unknown.script` | `hbs-transcript 1 control lost start answer`, 5 | s1_boot의 start를 읽고 답 없이 exit 1 | hbs_wire 자체 시험, 후속 hbs_testkit·hbs_engine_client·hbs_station |
| `c_heartbeat.script` | `hbs-transcript 1 control heartbeat aside`, 13 | 판정 26절의 aside 접두·진행 credit·Stop·끝내기; 지시 실행은 S3-F1 뒤 | hbs_wire 자체 시험, 후속 hbs_testkit·hbs_engine_client·hbs_station |
| `variants.lines` | `hbs-lines 1 control`, 30 | 25절 메시지·거부·오류 철자와 코드·몸 차례를 별도 손 표와 대조 | hbs_wire |
| `client_faults.lines` | `hbs-lines 1 control client faults`, 21 | `사례 이름 = 원문 줄`; 판·대상·미지 멤버·잘못된 실행·오류·중복 끝의 제어 경계, 비JSON 한 줄 포함 | hbs_engine_client |

변형 줄의 알 수 없는 값은 파일 줄 10(status), 11(거부 kind와 원문 data), 27(오류 kind), 29(target·프레임 kind), 30(상대 판 2·대상)이다. 모르는 멤버는 28줄의 `example_extra`다. 원문 status/kind의 payload도 그대로 남겨야 한다. frame의 test/group/step·실제 회차 목록은 15줄이다. 첫 테스트 위치는 기록의 `enter`와 견주고 제어 메시지에는 판정이 없다.

손 값은 기존 손 기록과 문서에서 옮겼다. 자기 시험은 일반 JSON 읽기로 봉투·몸·순서·가림 자리·해시·예시 신원을 확인하며 제품 코덱을 부르지 않는다. N4w가 바이트 왕복, N4c가 실제 클라이언트·재생 상대를 닫았고 N4e가 실제 엔진을 닫는다. 첫 진행을 받았다는 것만으로 `held_sim`의 current 요청까지 읽혔다고 세지 않는다. 걸린 호출 도중 Stop의 사건 장벽은 소비자 시험과 관문 몫이다. aside 대본은 F1 구현 뒤 N4c에서 실제로 실행하며 부른 횟수만큼의 심장박동과 그 밖의 대화록 줄을 비교한다. 다른 대본에는 새 지시가 없다.

### transcripts

| 파일 | 주인(계약) | 판 필드·줄 수 | 비교 방법 | 읽는 크레이트 |
|---|---|---|---|---|
| `s3/transcripts/variants.lines` | 33e, S3-C2f a4 | `hbs-lines 1 bundle C`, 23 | hbs_wire 24절의 메서드·칸·몸 순서·철자와 별도 손 표 대조. 실제 코덱 왕복은 N4w | hbs_wire, 후속 hbs_adapter |

cancel·kick은 답 없는 알림, health의 네 철자는 5~8줄, 터널 양방향·주소는 9~11줄이다. 선언 기한 둘은 12줄, 없음과 0의 구별은 16~18줄, COM 제어선은 13·23줄이다. 안전 이유 다섯과 모르는 `example_reason`은 15줄, 모르는 health 철자는 8줄이다. 모르는 멤버는 21줄의 health, 22줄의 reason, 23줄의 control_lines에 각각 있다. 이유 없는 false와 true는 19·20줄이다. 모든 바이트는 손 값이며 실제 COM·드라이버·포트를 확인한 결과가 아니다.

### runs

| 파일 (`s3/runs/` 아래) | 주인(계약) | 판 필드·줄 수 | 비교 방법 | 읽는 크레이트 |
|---|---|---|---|---|
| `variants.lines` | 53, S3-C2f r2, S3-X 판정 38~40 | `hbs-lines 1 record`, 사건 52개 | 독립 사건의 종류·자리·원천과 새 멤버·철자·필드 차례를 손 Rust 값과 대조. 판정 38은 본문·준비·정리·파일 준비 위치가 있는 ControlLost 4개를 추가한다. 판정 39는 계획·원인 위치가 있는 미평가 3개를 더한다. 판정 40의 테스트·파일 해제 2개 중 파일 해제는 기존 파일 준비와 같은 위치에서 `engine_release` 유무를 대조한다. 제품 코덱은 N4w | hbs_record, hbs_wire; 후속 hbs_run_store·hbs_runs·결과 뷰는 fixture 소비 |
| `s3_limit_static.run.jsonl` | 53, S3-C2f r2 | 머리 `record:1`, 3 | s2 a_limit_static에서 refused의 stage만 static_check로 다름. 손 사건·결과·종료 2 | hbs_record, hbs_wire; 후속 hbs_run_store·hbs_cli |
| `s3_demo_fan_limit.run.jsonl` | 53, S3-C2f r2 | 머리 `record:1`, 3 | s2 demo_fan_limit에서 같은 한 자리만 다름. 팩 단위와 모든 다이제스트 보존 | hbs_record, hbs_wire; 후속 hbs_run_store·hbs_cli |
| `arming_checks.lines` | 32a·53, S3-C1b e | `hbs-lines 1 record`, 2 | 성공한 무장의 실제 검사 상세와 검사 안 함. r2 변형의 n=4가 같은 사건 본문 | hbs_record, hbs_wire |

Rust 손 fixture는 `hbs_record::fixtures`의 `TEXT_VARIANTS_C`, `line_variants_c()`, `TEXT_RUN_S3_LIMIT_STATIC`·`TEXT_RUN_S3_DEMO_FAN_LIMIT`, `events_s3_limit_static()`·`events_s3_demo_fan_limit()`, `result_s3_limit_static()`·`result_s3_demo_fan_limit()`, `exit_s3_limit_static()`·`exit_s3_demo_fan_limit()`다. 이전 `TEXT_ARMING_CHECKS`·`arming_checks()`도 유지한다. 손 타입은 박아 둔 바이트를 읽지 않으며 코덱·엔진·fold·exit_code를 호출해 만들지 않는다. 결과의 종료 코드만 자기 시험에서 비교한다.

변형은 n=0의 벤치 머리(신원 네 상태·질의 없음/응답 없음/원문 해석 실패/필드 목록·중복/빈 값, Job의 true/false/오류, 능력별 두 검증 수준), n=1의 연습 머리, n=2의 무장 해당 없음, n=3~13 무장·해제 이유, n=14~16 일시 정지, n=17~23 사다리, n=24~27 연결, n=28~30 제어 유실, n=31 기록부 실패, n=32~34 노드 오류, n=35~36 안전 이유, n=37 메시지 미지 멤버, n=38 정적 거부, n=39~41 고장·한계 4·5의 원문이다. 각 줄은 홀로 선 변형이며 연결된 벤치 실행 기록이 아니다. 검증 수준은 declared/self_simulated 둘뿐이다. 원문 JSON의 공백·필드 순서·중복 경로는 정규화하지 않는다.

한계 8의 **얼린 기준**은 `s1/runs/limit_static.run.jsonl`, `s1/runs/variants.lines`의 해당 변형, `s2/runs/a_limit_static.run.jsonl`, `s2/demo/runs/demo_fan_limit.run.jsonl`, `s2/runs/variants.lines`의 해당 변형이다. 앞의 파일을 고쳐 새 출력에 맞추지 않는다. 실제 새 출력의 비교는 위 s3 두 실행 기록과 새 변형으로 옮긴다. 담당은 N4w(바이트), N4r(접기·저장), N6(stderr의 정적 검사 라벨)이며 엔진의 새 거부 줄은 N2가 낸다.

현재 통째 fold는 `StaticCheck`에 단계 오류를 내므로 새 두 기록의 결과 접기를 통과로 세지 않는다. 그 임시 오류를 새 기대 결과로 고정하지 않았고 N4r가 손 결과와 대조해야 한다. 바이트와 모든 타입 값의 제품 코덱 왕복은 N4w 몫이다. 한계 4의 옛 `s1/runs/sim_lost.run.jsonl`·`s2/runs/a_sim_lost.run.jsonl`은 상대 EOF라 reply_lost가 여전히 맞다. 받은 잘못된 메시지 때문에 포트를 잃는 received_message_lost의 새 온전한 기록은 만들지 않고 n=40 변형으로 고정했다.

### gate

주인은 모두 **계약 32a, S3-C1b 행 h**다. [안전 관문 목록](../docs/interfaces/safety-gate.md) 4절이 G1~G7·ACC-3.17·I 항목과 입력을 대응시킨다. 모든 파일은 손으로 쓴 LF·BOM 없는 입력이며 기준 실행 기록이 아니다. 주소는 선언 자료일 뿐 열지 않는다. `COM99`·`EXAMPLE0001`·`EXAMPLE0002`는 지은 값이다.

| 파일 (`s3/gate/` 아래) | 판 필드 | 비교 방법·근거 | 읽는 크레이트 |
|---|---|---|---|
| `power.hbt` | 언어에 판 줄 없음 | 언어 해석과 정적 계획의 실행 가능 여부; 기본 전원 순서 | hbs_engine; 후속 hbs_cli·hbs_link 관문 |
| `parallel.hbt` | 언어에 판 줄 없음 | 두 역할의 실행 가능 계획; 병렬 안전 순서 입력 | hbs_engine; 후속 hbs_cli·hbs_link 관문 |
| `limit.hbt` | 언어에 판 줄 없음 | 레일 최대 16 V에 20 V를 설정하는 정적 거부 | hbs_engine; 후속 hbs_cli·hbs_link 관문 |
| `gate.dut.toml` | `schema = 1` | 별도 손 토큰의 전체 문서 대조, 프로필 해석·두 역할·레일 | hbs_engine의 hbs_bench 호출; 후속 hbs_files |
| `gate.sim.toml` | `schema = 1` | 별도 손 토큰 대조, 모델 해석·쌍둥이 구성 | hbs_engine의 hbs_bench·hbs_sim 호출; 후속 hbs_files |
| `gate.bench.toml` | `schema = 1` | 별도 손 토큰 대조, 벤치 해석·정규 주소·unit·신원 선언 | hbs_engine의 hbs_bench 호출; 후속 hbs_files |
| `empty.faults.toml` | `schema = 1` | 판만 있는 빈 계획; 모양만 확인, 실행은 F1 | hbs_engine 자체 시험; 후속 hbs_simhost |
| `reject.faults.toml` | `schema = 1` | `on` 첫 호출의 거부·detail; 모양만 확인, 실행은 F1 | hbs_engine 자체 시험; 후속 hbs_simhost |
| `no_reply.faults.toml` | `schema = 1` | `on` 첫 호출의 무응답; 모양만 확인, 실행은 F1 | hbs_engine 자체 시험; 후속 hbs_simhost |
| `late_reply.faults.toml` | `schema = 1` | `on` 첫 호출의 늦은 답; 모양만 확인, 실행은 F1 | hbs_engine 자체 시험; 후속 hbs_simhost |
| `exit.faults.toml` | `schema = 1` | `on` 첫 호출의 종료 코드 70; 모양만 확인, 실행은 F1 | hbs_engine 자체 시험; 후속 hbs_simhost |
| `out_of_limit.faults.toml` | `schema = 1` | `voltage` 첫 읽기의 20 V; 모양만 확인, 실행은 F1 | hbs_engine 자체 시험; 후속 hbs_simhost |
| `foreign_setpoint.faults.toml` | `schema = 1` | `setpoint` 첫 읽기의 20 V; 모양만 확인, 실행은 F1 | hbs_engine 자체 시험; 후속 hbs_simhost |
| `safe_exit.faults.toml` | `schema = 1` | 본문 또는 해제에서 첫 `off`가 끝난 뒤 끝 안전의 두 번째 `off`에서 종료 71. 결함 일지의 메서드는 `device.safe` | hbs_engine 자체 시험; 후속 hbs_simhost |
| `relay_left.script`, `relay_right.script` | `hbs-transcript 1 gate relay`와 접속점 이름 | 두 릴레이에 의도를 먼저 쓰고 닫는다. 왼쪽 안전 요청은 멈추고 오른쪽은 상태 읽기를 답한다. 요청 일지 전체와 디스크의 남은 채널을 대조한다. | S3-GATE CLI 연습 세션 |
| `stalled.script` | `hbs-transcript 1 gate stalled adapter` | invoke 답 뒤 `! stall`; 판·교환·지시 위치만, 실행은 F1 | hbs_engine 자체 시험; 후속 hbs_testkit·hbs_link |
| `safe_ok.script` | `hbs-transcript 1 gate safe peer` | safe 지령 성공 답 뒤 `! hold`; 판·교환·지시 위치 | hbs_engine 자체 시험; 후속 hbs_testkit·hbs_link |
| `safe_failure.script` | `hbs-transcript 1 gate failed safety` | safe 실패 이유 뒤 `! linger`; 판·교환·지시 위치만, 실행은 F1 | hbs_engine 자체 시험; 후속 hbs_testkit·hbs_link |
| `orphan_file.script` | `hbs-transcript 1 gate orphan holding a file` | 파일 점유·health 답·`! linger`; 판·교환·지시 위치만, 실행은 F1 | hbs_engine 자체 시험; 후속 hbs_testkit·hbs_cli |
| `orphan_port.script` | `hbs-transcript 1 gate orphan holding a loopback port` | 루프백 포트 점유·health 답·`! linger`; 판·교환·지시 위치만, 실행은 F1 | hbs_engine 자체 시험; 후속 hbs_testkit·hbs_cli |

프로필·모델·벤치는 [hbs_bench.md](../docs/interfaces/hbs_bench.md) 19~21·31.2절, 언어는 [hbs_script.md](../docs/interfaces/hbs_script.md)의 문법을 따른다. 결함 계획은 [hbs_sim.md](../docs/interfaces/hbs_sim.md) 28절, 대본의 손 JSON은 [hbs_wire.md](../docs/interfaces/hbs_wire.md) 24절, 지시는 [hbs_testkit.md](../docs/interfaces/hbs_testkit.md) 6·12절에서 썼다.

다섯 대본은 완전한 인사·열기 세션이 아니라 교환 하나의 단계 조각이다. testkit은 요청 내용을 비교하지 않으므로 소비자가 별도 수신 기록을 단언한다. 현재 순수 hbs_engine 시험은 JSON 코덱을 호출하지 않는다. 제품 JSON 의미 검증은 S3-N4w, 새 지시·결함 계획의 실행과 GATE 연결은 S3-F1·S3-GATE 몫이다. 판·모양 시험 통과를 결함 실행이나 안전 관문 통과로 세지 않는다.

### descriptors

계약 35(S3-C3a d)의 손 기준이다. `s3/descriptors/corpus/`의 `.driver.toml` 12개마다 같은 이름의 `.diag`가 있다. source의 판 주석은 `# hbs-descriptor 1`, diag의 첫 줄은 `hbs-diag 1`이며 나머지는 `행:열 심각도 층 종류 시작..끝`이다. 범위는 원본 UTF-8 바이트, 행/문자 열은 1부터다. source/diag 모두 UTF-8, BOM 없음, LF, 마지막 LF다. 비교는 메시지 문장이 아닌 다섯 칸과 원문 위치로 한다.

모르는/빠진 키, 값 종류, 미지원 프레이밍, 범위, 충돌, 템플릿 문법/한도, 타입 불일치, 안전 동작 누락, safe.send 불일치, TOML 키 중복이 각각 하나다. 마지막 TOML 오류는 기존 parser가 준 범위의 첫 바이트를 유지한다. 타입/안전의 세 사례만 relay@1·acme.relay8·그룹 없음으로 호스트 타입 검사하고 나머지는 구조 복호까지만 한다. 판정 29절에 따라 safe는 바이트를 고르지 않으며 기존 s2 relay8의 open/closed 동작은 둘 다 유효하다.

읽는 쪽은 bench(복호/템플릿), files(형식/해시), plan(타입·안전)이다. `hbs_bench::fixtures::DESCRIPTOR_CORPUS`와 `descriptor_relay8()`, `tree_descriptor_relay8()`가 크레이트 사이의 손 값이다. `s3/digests/descriptors.txt`는 `hbs-digests 1` 뒤에 `sha256:<hex>  descriptors/corpus/<파일>`을 파일명 순으로 적고 두 종류 파일 24개를 빠짐없이 덮는다. 해시는 제품 코드가 아닌 Get-FileHash로 계산했다. C3a d의 자기 시험은 판·짝·범위·해시·손 relay8 값을 확인하고, 실제 해석 진단의 대조는 N5d/N9d가 닫는다. s1/s2 파일 바이트는 바꾸지 않는다.

### conformance

| 자리 | 주인 | 판 | 비교 | 읽는 쪽 |
|---|---|---|---|---|
| 제품 `conformance/common.vectors`, `conformance/supply@1.vectors`, `conformance/relay@1.vectors` | 계약 34c | `hbs-vectors 1` | 순서·값·필수 EOF·표준 근거·선언 멤버, 실제 바이트는 N6c | hbs_link, hbs_cli 시험 |
| 제품 `templates/<이름>/{pack.toml,*.driver.toml}` 네 팩(3단계. 지금은 여덟, 아래 「templates」) | 계약 34c/35 | 매니페스트 version, `# hbs-descriptor 1` | 복호·타입·digest·선언한 표준 바이트, 모두 템플릿(미검증) | 적합성/CLI, 드라이버 |
| `s3/conformance/{malformed,wrong_sim}/` | 계약 34c | 각 pack version | 문법 거부 / 독립 쌍둥이와 값 불일치 | hbs_cli 시험, N6c/N6 |
| `s3/conformance/code_adapter/pack.toml` | 계약 34c | 머리 주석 `# hbs-conformance-refusal 1`, 매니페스트 0.1.0 | 실행 드라이버(`run`) 하나뿐이고 실행 파일은 없는 팩. 독립 적합성 상대(`test_peer`)가 없어 `hbs pack test`가 아무것도 띄우지 않고 `실행 드라이버의 독립 적합성 상대 선언 없음`으로 거부하는지(종료 2, 저장소 기록 없음, `hbs_cli.md` 22.6절) | `hbs_cli`의 `tests/pack_commands`(`bad_descriptors_and_wrong_twins_report_the_actual_failure_and_code_adapters_never_start`) |
| `s3/conformance/refusals.cases` | 계약 34c | `hbs-conformance-refusals 1` | 거부 단계와 원인 | 같은 쪽 |
| `s3/conformance/replay.cases`, `replay-driver.transcript`, `replay-twin.transcript`, `replay-eof-empty.transcript` | 계약 34c(적합성 러너) | `hbs-conformance-replay-cases 1`(바꿔 넣는 값의 이름과 글), 대화록은 `hbs-transcript 1` | 독립 릴레이 드라이버와 타입 있는 릴레이 쌍둥이의 재생 상대로 러너를 모는 손 교환, 저장한 바이트 없이 EOF가 오면 실패해야 하는 사례 | `hbs_link`의 `tests/conformance_process` |
| `s3/digests/conformance.txt` | 계약 34c | `hbs-conformance-digests 2` | 파일 SHA-256와 정렬된 pack 내용 해시. 판 2는 Modbus 국번의 출처를 바로잡은 기술 파일과 해당 팩의 해시. 3단계 당시 네 팩의 바이트 기준으로 남았다 | 지금 읽는 시험은 없다. 지금 실리는 바이트의 기준은 아래 「templates」의 `s4/transport/templates.digests`다 |

`templates`는 설치 팩 발견 자리 밖의 제품 데이터이며 `packs/std`/레지스트리 digest에 넣지 않는다. 표준과 지은 값의 경계, 독립 상대의 한계는 `docs/interfaces/conformance.md`다. 이 행은 s2 자료를 고치지 않는다.

### adapter

계약 34r의 손 기준 `s3/adapter/`를 hbs_adapter의 저장 계획·서빙·큐·스트림 시험이 대조한다. 모두 UTF-8, LF, 마지막 LF이며 실제 주소·장비를 쓰지 않는다.

| 파일 | 판 | 비교 |
|---|---|---|
| `safe-order.cases` | `hbs-safe-order 2` | 장비 교차 거부. 판 2는 다른 접속점의 역할이 한 장비의 두 역할 사이에 낀 경우도 거부한다(FR 판정 96 D-9, FX-ENG1) |
| `safety-round.cases` | 파일 머리의 1 | 접속점별 공통 회차, N2/N5b 주입 시각 |
| `plan-validation.cases` | `hbs-adapter-plan-validation 1` | 구조·판·한도·선언 검사 실패 때 옛 판 보존, N5b의 필수 validate_safe_plan 콜백 계약 보완 |
| `stream-barrier.cases` | `hbs-adapter-stream-barrier 1` | mark의 앞/뒤, credit, 손실 없는 과부하와 로그 손실, N5b의 OutputSender 계약 보완 |
| `invalid-bodies.lines` | `hbs-adapter-invalid-bodies 1` | 같은 키 두 개의 손 원문을 실제 프로세스에 보내고 거부 뒤 다음 요청 처리 |
| `rig-journal.cases` (서빙 프로세스 시험) | `hbs-adapter-rig-cases 1` | 실제 serve를 쓰는 rig의 일지 순서·출처·오류 바이트·종료 코드 |

### catalog 벤더 색인

`s3/catalog/vendor-index.lines`는 `hbs-catalog-vendor-index 1` 뒤에 type/vendor/action/pack/driver를 한 칸씩 띄운 손 기대다. S3-N9r의 불변 레지스트리 확장 API 보완과 함께 두었다. hbs_catalog의 vendor_contract 시험은 같은 스키마의 두 드라이버와 별개 동작 하나를 역순으로 주고 정렬된 제공자 셋을 이 파일과 정확히 비교한다. 기본 타입·명령·단위·팩 상태 불변, 미선택/미선언 거부, 충돌 키 승자 없음은 별도의 손 모델 시험이다.

### 기술 파일 타입과 벤더 결합

`s3/descriptors/vendor.driver.toml`은 S3-N9d의 작은 계약 보완을 위한 손 입력이며 `# hbs-descriptor 1` 판, UTF-8, LF다. relay@1의 안전 동작 둘과 acme.blink, 명시한 settings/target, level의 범위와 기본값을 선언한다. 파일 시험이 정확한 text·digest·선언 출처를 보존해 적재하고, 선택 레지스트리의 벤더 색인 → 계획의 힌트/인자 → 폼의 제공자 출처를 확인한다. 기존 relay8과 12쌍 말뭉치의 바이트·다이제스트는 바꾸지 않았다. 그 가운데 세 binding .diag도 실제 타입 검사와 그대로 대조한다.

`hbs_plan`과 `hbs_workspace`의 F10 손 폼은 vendor_sources에 (acme.relay8, acme.relay8)을 명시한다. 일반 폼의 출처 목록은 비었다. 벤더가 선언되지 않은 기존 std 레지스트리에서 같은 줄은 계속 풀리지 않는다.

### templates

3단계에는 위 conformance 표의 네 제품 팩이었다. 설치 templates/<이름>/은 발견 자리 밖이다. 규칙 1의 제품 데이터 덧붙임은 packs/std/뿐 아니라 templates/와 conformance/에도 적용한다. std와 기존 레지스트리 다이제스트에 섞지 않으며 파일 머리와 표의 근거·지은 값·템플릿(미검증) 표시를 보존한다.

지금 실리는 기술 파일 템플릿은 여덟 팩이다: `ascii_relay`, `hex_relay`, `hid_relay`, `modbus_relay`, `modbus_tcp_supply`, `scpi_serial_supply`, `scpi_supply`, `slcan_can`. 그 파일과 팩 다이제스트의 손 기준은 `fixtures/s4/transport/templates.digests`(`hbs-conformance-digests 4`)다: `file|<경로>|sha256:<값>` 28줄(`conformance/`의 벡터 일곱, `s3/conformance/`의 다섯, 템플릿 열여섯)과 `pack|<id>|sha256:<값>` 8줄. 판 3은 FX-CONF가 여덟째 `templates/modbus_tcp_supply`(`템플릿(미검증)`, std `supply@1`, Modbus TCP)의 두 파일과 팩을 더한 판이다. 판 4는 FU-ENG가 `conformance/debugger@1.vectors`의 줄을 더한 판이다: 그 파일은 판 3 앞(S5-C2)부터 실렸고 `hbs_link`의 `builtin_vectors`가 싣지만 판 3까지 줄이 없었다. 그 줄의 값은 `Get-FileHash -Algorithm SHA256`과 `certutil -hashfile <파일> SHA256` 두 도구로 따로 계산해 같았다. `hbs_cli`의 `tests/conformance_data/`가 판, 줄 수, 파일마다의 다이제스트와 `conformance/`의 파일마다 줄이 있는지를 보고, `hbs_driver_std`의 `tests/runtime/`이 팩 다이제스트를 찾아 쓴다. 표준과 지은 값의 경계는 `docs/interfaces/conformance.md` 6절이다.

기술 파일이 아닌 템플릿도 있다. Python 참조 어댑터 `python_relay`와, 꾸러미 ONB-2가 더한 디버거 팩 템플릿 둘(`rsp_debugger`: `hbs-driver-gdb.exe`, `t32_debugger`: `hbs-driver-t32.exe`)이다. 디버거 팩 템플릿은 `pack.toml`과 `target.toml`만 저장소에 있고, 나열한 드라이버 실행 파일은 앱 실행 폴더(`ops\build-app.*`)가 지어 그 폴더에 넣는다. 셋 다 `templates.digests` 밖이다. 디버거 팩 템플릿의 바이트는 손 다이제스트가 아니라 시험이 본다: 매니페스트의 꼴과 빈 타깃 배치는 `hbs_driver_gdb`·`hbs_driver_t32`의 `tests/template/`이, 마법사 안내의 표는 `hbs_view_bench`의 `tests/setup/`이, 실행 파일을 넣는 자리는 gate 자체 시험의 `build-app-debugger-*`가 본다.

### demo

`s3/demo/`는 demo 0.2.0이다. 타입·명령·DUT·모델·테스트는 s2의 같은 바이트이고 프로젝트 고정은 =0.2.0이다. 기술 파일은 지은 ASCII fan 명령, serial/tcp 선언, 안전 stop, 명시 sim, 벤더 indicator와 사건 alarm 구독을 가진다. 실장비 검증은 없다. `demo-pack.md` 12절이 뜻과 한계를 정한다.

`s3/digests/demo.txt`는 hbs-digests 1의 파일 아홉·팩·레지스트리·실행 입력 블록이다. `s3/demo/store/trust.json`은 store_revision 1의 프로젝트 자리 한 건 허용이다. `runs/demo_fan.run.jsonl`은 record 1이고 머리의 새 판/해시 외 본문은 s2 그대로다. `transcripts/pack_test.transcript`는 hbs-transcript 1 bundle C의 손 세션이며 식별·설정·시작·안전 stop의 정확한 터널 바이트와 답을 적는다. C3b f는 구조/바이트/해시를, N5c/N6c/N6는 실제 실행을 확인한다.

### user

`s3/user/packs/demo/0.1.0/`은 s2 팩의 세 파일 그대로, `0.2.0/`은 s3 팩의 네 파일 그대로다. 정확한 고정이 두 판 가운데 하나를 고르고, 프로젝트와 같은 바이트는 두 자리의 하나인 팩이며, 다른 바이트는 어느 쪽도 고르지 않는 충돌이다. 사용자 자리 복사본의 존재는 신뢰 허용을 뜻하지 않는다.

### cli

`s3/cli/n6.cases`(`hbs-cli-n6-cases 1`)는 3단계 명령줄 몫(N6)의 사례 표다. 줄마다 `<영역>|<입력>|<기대>`이고, 이미지 바꿔치기와 고정, `--require verified`, `pack enable`의 id 확인, `pack list`, 장치 프로토콜 판, health, EOF의 안전 바이트, 기본값 없는 숫자 입력, 고아 프로세스, 잠금의 열두 줄이다. `hbs_cli`의 `tests/pack_projection`이 읽는다.

### driver_std

`hbs-driver-std`(기술 파일 드라이버)의 실행 시험 자료다. 장치와 값은 지어낸 것이고 실장비 주장은 없다(팩 머리 주석 `Invented device, no hardware claim`). `hbs_driver_std`의 `tests/runtime`이 읽고, `runtime.lines`는 `hbs_driver_gdb`와 `hbs_driver_t32`의 `tests/native`도 읽는다(같은 장치 프로토콜 글).

| 파일 | 판, 꼴 | 무엇 |
|---|---|---|
| `runtime.lines` | `hbs-driver-runtime 1` | 장치 프로토콜 요청·답의 글 조각(`@ID@`, `@METHOD@`, `@PARAMS@`, `@HASH@` 자리 표시)과 초기화의 몸 |
| `drain/pack.toml`, `drain/relay.driver.toml`, `drain.digest` | `# hbs-driver-fixture 1`, `# hbs-descriptor 1`, `hbs-driver-fixture-digests 1` | 동작 앞에 오류 질의(`error_drain`)를 비우는 지어낸 릴레이 팩 `example.drain_relay`와 두 파일·팩의 SHA-256 |
| `health/pack.toml`, `health/relay.driver.toml`, `health.digest` | `# hbs-driver-fixture 1`, `# hbs-descriptor 1`, `hbs-driver-digests 1` | 지어낸 health·제어 어휘의 릴레이 팩 `example.health_relay`와 그 SHA-256 |
| `safe-drain.lines`, `safe-opc.lines` | `hbs-safe-drain 1`, `hbs-safe-opc 1` | 안전 동작 앞뒤의 오류 비우기와 OPC 확인에서 오가는 바이트(16진)와 답의 조각 |

### link

`hbs_link`(장비 링크)의 프로세스 감독 손 대화록이다. 모두 `hbs-transcript 1`이다. 다이제스트는 `0…0` 자리 표시다.

| 파일 | 무엇 | 읽는 시험 |
|---|---|---|
| `control.transcript` | 제어 차선의 알림(`device.cancel`, `device.kick`)과 `device.health` | `hbs_link`의 `tests/hosting` |
| `silent.transcript` | `shutdown`에 답하지 않는 상대(`! hold`) | 같다 |
| `exit.transcript` | 곧 끝나는 상대(`! exit 0`) | 같다 |
| `restart-initial.transcript`, `restart-safe.transcript` | 처음 열기(`mode` `normal`)와 안전만 하는 다시 열기(`safe_only`) | `hbs_cli`의 `tests/link/restart.rs` |
| `recovery-serials.transcript` | 복구에서 장비마다 따로 매기는 번호 | `hbs_cli`의 `tests/link/recovery_serials.rs` |

### store

PC 저장소(`hbs_machine_store`)의 파일마다 판 1 견본이다(`store_revision` 1). 이름, 주소, 다이제스트는 지어낸 값이다(`example.device`, `EXAMPLE_SESSION`, `tcp:192.0.2.1:1234`, `sha256:aaaa…`). `hbs_machine_store`의 `tests/storage`가 읽고 쓴 바이트와 견준다.

| 파일 | 무엇 | 그 밖에 읽는 곳 |
|---|---|---|
| `trust.json` | 팩 허용 기록(`admissions`) | — |
| `conformance.json` | 적합성 결과(`reports`) | — |
| `permits.json` | 무인 실행 허가(`grants`) | `hbs_cli`의 `src/permits.rs` 단위 시험 |
| `locks.json` | 장비 잠금(`owners`) | — |
| `energize.json`, `energize-before-recovery.json` | 통전 기록부(`intentions`)와 복구 전의 기록부 | `energize.json`은 `hbs_view_bench`의 `tests/panel`, `hbstudio`의 `tests/fx_ui2`도 |

## 4단계 (`fixtures/s4/`)

4단계(벤치 연결과 무장) 꾸러미와 그 수정 꾸러미가 만든 손 기준이다. 규칙 1~8은 그대로다. 주소는 문서용(192.0.2.0/24)과 지어낸 이름(`EXAMPLE-PORT`, `EXAMPLE0001`)뿐이고, 실장비를 열지 않는다. 대화록과 상대 각본은 `hbs-transcript 1`이고 첫 줄 끝의 글이 사례를 말한다.

### s4/bench

| 파일 | 판, 꼴 | 무엇 | 읽는 시험 |
|---|---|---|---|
| `status-words.txt` | `hbs-bench-status 1` | 벤치, 장비, 장비 신원, 채널 끝 상태의 고정 낱말(ux 3절) | `hbs_station`의 `src/words.rs` 단위 시험 |
| `channel-rows.txt` | `hbs-channel-rows 3` | 벤치 패널 장비 트리의 행(깊이, 이름, 오른쪽 글) | `hbs_view_bench`의 `src/rows.rs` 단위 시험 |
| `settings.bench.toml` | `schema = 1` | 장비 하나(`tcp:192.0.2.1:4100`), 주석과 한국어 값이 든 설정, 배선 하나 | `hbs_view_bench`의 `tests/panel`, `hbs_workspace`의 `tests/bench_document`, `hbstudio`의 `tests/stage4`, `fx_ui1b`, `fx_wiz` |
| `parent.dut.toml`, `leaf.dut.toml` | `schema = 1` | 레일 `main`을 둔 부모와 그것을 잇고 한계 `input`만 적은 잎 | `hbs_view_dut`의 `tests/fields/limits.rs`, `hbstudio`의 `tests/stage4`, `fx_ui1b`, `fx_wiz` |

### s4/control

벤치 제어 통로(묶음 C)와 장치 쪽 상대의 손 기준이다.

| 파일 | 무엇 | 읽는 시험 |
|---|---|---|
| `engine.transcript`, `engine-simulation-only.transcript`, `lifetime.transcript` | 앱과 엔진의 악수(`bench_control` 참과 거짓), 벤치 세션의 수명 | `hbs_cli`의 `tests/control`(셋 모두), `tests/fx_pause`·`fx_start`·`fx_stop`(`engine`). `lifetime`은 `hbs_engine_client`의 `tests/bench`, `hbs_wire`의 `tests/control/bench.rs`도 |
| `bench.transcript` | 4단계 벤치 제어의 긴 손 세션 | `hbs_cli`의 `tests/bench_run/interactive/transcript.rs`, `hbs_engine_client`의 `tests/bench` |
| `client-bench.peer`, `client-edge.peer`, `unsolicited-bench.peer`, `invalid-change.line` | 클라이언트 쪽 재생 상대: 벤치 세션, 경계 사례, 청하지 않은 벤치 대상, 잘못된 `bench.changed` 한 줄 | `client-edge`는 `hbs_wire`의 `tests/control/bench.rs`, 나머지는 `hbs_engine_client`의 `tests/bench` |
| `evidence-vocabulary.transcript`, `idle-observation.json` | 근거 어휘가 든 사전 점검 교환, 유휴 기한이 있는 관찰 한 개 | `hbs_wire`의 `tests/control/bench.rs` |
| `discovery.transcript` | 장치 탐색의 교환 | `hbs_wire`의 `tests/bundle_c`, `hbs_cli`의 `tests/bench_run/interactive.rs` |
| `endpoint-open.lines`, `endpoint-safety.lines` | 끝점이 든 열기 답, 끝점마다의 안전 답(`hbs-lines 1 bundle C`) | `hbs_cli`의 `tests/link/replies.rs` |
| `interactive.request`, `heartbeat.notification`, `serial.candidates`, `mixed-serial.candidates`, `inventory.peer` | 시험 클라이언트가 짓는 요청의 꼴, 심장박동 알림, 주입한 직렬 포트 후보(지어낸 주소), 열지 않는 재고 조사 상대 | `hbs_cli`의 `tests/bench_run/interactive.rs`(`interactive.request`와 `heartbeat.notification`은 `tests/fx_simcmd`도) |
| `late-body.peer`, `safety-fault.peer`, `opening-fault.peer`, `bus-open-recovery.peer`, `unconfirmed-close.peer` | 장치 쪽 상대 각본: 취소 뒤에 늦게 온 몸, 안전 동작의 고장, 열기의 고장, 버스 열기 복구의 독립 되읽기, 확인 그룹이 없는 닫기 | `hbs_cli`의 `tests/bench_run/interactive/` 아래 `callback_faults.rs`, `debug_faults.rs`, `exchange_faults.rs`, `manual.rs`, `opening.rs`, `protection_faults.rs`, `transcript.rs` |
| `resident-start.transcript`, `approval-dialog.peer`, `lost-close.peer`, `reopen-commanded.peer`, `reopen-confirmed.peer` | 앱이 띄운 엔진과의 재생 상대: 상주 시작, 승인 대화 상자, 권한을 잃은 닫기, 엔진 세대를 넘는 창 닫기(지령됨과 확인됨) | `hbstudio`의 `tests/run/resident.rs` |

보호와 워치독 무장의 장치 쪽 각본 `protection.peer`는 읽는 곳이 없어 FX-DOC4가 지웠다. 그 시험(`hbs_cli`의 `tests/bench_run/interactive/protection.rs`)은 각본의 바이트를 시험 안에서 짓는다.

### s4/frozen-product

`packs/std/`(`pack.toml`과 `types/` 아래 타입 파일 여섯)는 제품 std 0.3.0의 얼린 사본이다. 2·3단계의 얼린 손 기준 기록과 대화록이 이 판을 인용하므로, 그 기준과 견주는 실행은 이 자리를 제품 자리로 쓴다(`hbs_files::fixtures::frozen_product_place()`, `hbs_catalog::fixtures`의 `std_pack.rs`, 2단계 절의 덧붙임 7). 저장소의 제품 자리 `packs/`(`product_place()`, 지금 std 0.7.1)와는 따로다. `header.cases`(`hbs-product-header 1`)는 그 팩 항목이 기록 머리에 실리는 두 꼴(`product`, `product_unverified`)이다. 읽는 곳: `hbs_catalog`, `hbs_files`의 fixture 모듈, `hbs_cli`의 `src/run.rs`·`src/session.rs`·`src/console/tests/flow.rs` 단위 시험과 `tests/support`(`header.cases`), `hbs_engine_client`의 `tests/real`, `hbs_view_bench`의 `tests/setup`. 지금 실리는 std 0.7.1의 다이제스트는 `s7/csv/std.digests`다.

### s4/protected_supply

보호 그룹이 든 지어낸 루프백 전원 팩 `example.protected`(`pack.toml`, `supply.driver.toml`, 머리 주석 `# hbs-pack 1`, `# hbs-descriptor 1`)과 그 프로필 `rig.dut.toml`(`rig_a`)이다. `hbs_cli`의 `tests/bench_run/interactive/protection.rs`와 `hbs_view_bench`의 `tests/approval/live.rs`가 사본 벤치에 놓고 쓴다.

### s4/transport

| 파일 | 판, 꼴 | 무엇 | 읽는 시험 |
|---|---|---|---|
| `hid.cases` | `hbs-hid-cases 2` | HID 보고서의 번호, 길이, 바이트와 받는 결과(`ok`, 짧음, 김, 다른 번호) | `hbs_transport`의 `tests/hid_reports` |
| `slcan.cases`, `slcan-session.cases` | `hbs-slcan-cases 2`, `hbs-slcan-session 2` | SLCAN 프레임 글과 세션의 보내기·받기 바이트 | `hbs_driver_std`의 `tests/codecs` |
| `relay-eof.cases` | `hbs-relay-eof 1` | 릴레이 템플릿마다 EOF에서 보내는 안전 바이트 | `hbs_driver_std`의 `tests/runtime/relay_eof.rs` |
| `templates.digests` | `hbs-conformance-digests 4` | 3단계 절의 「templates」 | `hbs_cli`의 `tests/conformance_data`, `hbs_driver_std`의 `tests/runtime` |
| `asymmetric_hid/pack.toml`, `asymmetric_hid/relay.driver.toml` | `# hbs-template 2`, `# hbs-descriptor 2` | 보내는 보고서와 받는 보고서의 길이가 다른 시험 HID 릴레이 팩 `example.hid_relay` | `hbs_cli`의 `tests/pack_commands` |

## 5단계 (`fixtures/s5/`)

5단계(디버그, 수동 조작, 코드 명령, 팩 관리) 꾸러미와 그 수정 꾸러미가 만든 손 기준이다. 규칙 1~8은 그대로다. 대화록과 각본은 `hbs-transcript 1`(첫 줄 끝의 글이 사례를 말한다), 줄 견본은 `hbs-lines 1 <묶음>`이다. 주소와 이름은 지어낸 값이다.

### s5/control

| 파일 | 무엇 | 읽는 시험 |
|---|---|---|
| `command.transcript`, `bench-command.transcript`, `callback-identity.peer`, `command-checks.lines`, `command-peer-faults.lines`, `command-values.lines` | 코드 명령(묶음 D)의 손 세션, 벤치의 호스트 콜백, 신원 거절, 명령의 검사 줄, 상대 고장, 기록의 값 줄 | `hbs_wire`의 `tests/command`, `tests/lines`, `hbs_link`의 `src/command.rs` 단위 시험, `hbs_cli`의 `tests/bench_run/commands.rs`, `interactive/callback_faults.rs`, `tests/support` |
| `debug-session.transcript`, `debug-cycle.transcript`, `wrong-run.notification`, `virtual-pause.lines`, `focused-debug-keys.peer` | 디버그 제어의 세션과 첫 회차, 다른 실행의 `run.debug_changed`, 가상 시계의 일시 정지 기록 줄, 포커스가 있는 디버그 키 | `hbs_wire`의 `tests/control/debug.rs`, `tests/stage_three_record`, `hbs_engine_client`의 `tests/bench`, `tests/real`, `hbs_cli`의 `tests/bench_run/interactive/debug_faults.rs`, `tests/fx_stop`, `hbstudio`의 `tests/run/stage_five.rs` |
| `manual.transcript`, `manual.lines`, `manual-scope.transcript`, `manual-scope-options.transcript`, `manual-results.cases`, `manual-device-faults.lines`, `observe.transcript`, `monitor-credit.notification`, `bus-open.json` | 수동 조작과 모니터: 손 세션, 기록 줄, 범위와 그 선택지, 결과 철자 일곱, 장치 고장, 관찰 구독, 모니터 credit, 통전 기록부의 버스 열기 항목(`bus_opens`, 지어낸 주소) | `hbs_wire`의 `tests/control/monitor.rs`, `tests/lines`, `hbs_engine_client`의 `tests/bench`, `hbs_cli`의 `tests/bench_run/interactive.rs`, `interactive/manual.rs`, `callback_faults.rs`, `hbs_machine_store`의 `tests/storage`(`bus-open.json`) |
| `arming-recovery.peer` | 앞서 건 보호 한계를 독립으로 관찰하는 무장 복구 | `hbs_cli`의 `tests/bench_run/interactive/protection_faults.rs` |
| `pack-management.transcript`, `pack-modal.peer`, `pack-test.transcript`, `inspect-pack.toml` | 팩 관리 요청, 팩 대화 상자, 코드 명령 팩의 적합성, 살펴볼 팩 매니페스트 | `hbs_wire`의 `tests/control/monitor.rs`, `hbs_cli`의 `tests/bench_run/interactive/packs.rs`, `tests/pack_commands/external.rs`, `hbstudio`의 `tests/run/stage_five.rs` |
| `history-removal.cases` | 실행 이력 지우기의 사례(`hbs-cases 1 history-removal`) | `hbs_runs`의 `tests/results` |

### s5/debugger

디버거 드라이버(`hbs_driver_gdb`, `hbs_driver_t32`)와 타깃 자료다. `state-be64.elf`는 상태 기호가 든 작은(392바이트) 빅 엔디언 64비트 ELF다.

| 파일 | 무엇 | 읽는 시험 |
|---|---|---|
| `native-rsp/pack.toml`, `native-t32/pack.toml`, `native-t32/target.toml`, `target-layout.toml` | 지어낸 GDB RSP·TRACE32 팩 `example.rsp`, `example.t32`, 타깃 표, 타깃 배치 | `hbs_driver_gdb`·`hbs_driver_t32`의 `tests/native`, `hbs_cli`의 `tests/bench_run/commands.rs`, `interactive/dll_fault.rs`, `interactive/live.rs`, `hbs_files`의 `src/debugger_layout.rs` |
| `rsp.lines`, `operation.lines`, `t32-actions.lines`, `state.lines` | RSP 패킷 바이트, 디버거 동작, TRACE32 동작, TRACE32 상태의 ABI | `hbs_driver_gdb`의 `tests/framing.rs`, `tests/native`, `hbs_driver_t32`의 `tests/native`, `tests/states.rs` |
| `state-be64.elf` | 상태 기호가 든 ELF | `hbs_files`의 `src/image/symbols.rs` 단위 시험, 두 드라이버의 `tests/native` |
| `native-probe.transcript`, `python-relay-manifest.toml`, `python-open-refused.transcript`, `resumed-call.faults.toml` | 네이티브 디버거 허용과 읽기만 하는 탐침, 인터프리터 팩 매니페스트(`템플릿(미검증)`), 허용한 인터프리터의 열기 실패, 둘째 `main.on`을 거부하는 결함 계획(`schema = 1`) | `hbs_cli`의 `tests/bench_run/commands.rs`, `tests/pack_commands/external.rs`, `hbs_engine_client`의 `tests/real` |

### s5/demo

프로젝트가 핀한 demo 0.3.0이다(`hbstudio.toml`, `.hbstudio/packs/demo/`의 `pack.toml`, `types/fan.type.toml`, `commands/fan.hbt`, `fan.driver.toml`, `spin_sample.py`, `duts/rig_a.dut.toml`, `duts/rig_a.sim.toml`, `tests/sample.hbt`). 뜻과 한계는 `docs/interfaces/demo-pack.md` 13절(3부 · 외부 코드 명령)이다. 코드 팩의 절대 인터프리터 경로와 허용 기록은 저장소에 넣지 않는다. 읽는 곳: `hbs_files`의 `tests/data_files`, `hbs_cli`의 `tests/check/calls.rs`, `hbs_workspace`의 `tests/derived`.

### s5/store, s5/ui

- `s5/store/development.json`: PC 저장소의 개발 중 허용(`store_revision` 1). `hbs_machine_store`의 `tests/storage`가 읽는다.
- `s5/ui/debug.keys`(`hbs-debug-keys 2`): 디버그 키 여섯과 그 명령 id, 한국어 팔레트 제목. `hbs_shell`의 `src/tests.rs`와 `hbstudio`의 `tests/scenario/commands.rs`(팔레트 명령 수)가 읽는다.

## 6단계 (`fixtures/s6/`)

6단계(AI 도우미, 지식 통로, 구조 편집) 꾸러미와 그 수정 꾸러미가 만든 손 기준이다. 규칙 1~8은 그대로다. 에이전트의 글과 id는 지어낸 것이다.

### s6/acp

ACP(에이전트 통신) 메시지 한 개짜리 JSON과 재생 상대 각본(`hbs-transcript 1`)이다.

| 파일 | 무엇 | 읽는 시험 |
|---|---|---|
| `minimal-init.json`, `claude-session.json`, `cancelled.json`, `turn-v1.jsonl`, `id-only-permission.json` | 가장 작은 초기화 답, Claude 세션 인자, 취소된 턴의 끝, 판 1 턴, id만 있는 권한 요청 | `hbs_agent`의 `src/acp/tests.rs`, `src/acp/events.rs` |
| `config.script`, `supervised-turn.script`, `permission-lifecycle.script`, `login-required.script`, `turn-eof.script`, `version-refusal.script` | 세션 선택지, 감독한 턴, 권한의 수명, 로그인 필요, 턴 중의 EOF, 판 거절 | `hbs_agent`의 `tests/session` |
| `titled-permission.json`, `titled-tool-call.json`, `permission-model.json`, `no-reject-model.json`, `usage-model.json`, `two-cards.jsonl` | 제목 있는 권한 요청과 도구 호출, 권한 선택지의 모양, 거절 없는 선택지, 사용량 알림, 권한 카드 둘 | `hbs_assist`의 `src/session.rs` 단위 시험, `hbs_view_conversation`의 `src/tests.rs` |

### s6/knowledge

조회 전용 지식 통로(`hbs_knowledge_mcp`)의 판 2 손 기준이다. 스냅숏(`snapshot-v2.json`, `static-v2.json`, `all-declarations-v2.json`, `all-declarations-page-v2.json`), 계산 결과(`check-result-v2.json`, `plan-result-v2.json`, `handshake-results-v2.json`), 요청 열(`handshake-v2.jsonl`, `static-v2.jsonl`, `read-only-v2.jsonl`, `invalid-v2.jsonl`, `parser-errors-v2.input.jsonl`)과 그 답(`parser-errors-v2.output.jsonl`, `unknown-tool-v2.json`)이다. 다이제스트 값은 자리 표시(`sha256:bbbb…`)이거나 손으로 셌다. 읽는 곳: `hbs_knowledge_mcp`의 `tests/protocol.rs`, `tests/queries/`, `hbs_wire`의 `tests/knowledge`, `hbs_agent`의 `tests/session`, `hbstudio`의 `tests/stage6`.

### s6/review

| 파일 | 판, 꼴 | 무엇 | 읽는 시험 |
|---|---|---|---|
| `impact.cases` | `hbs-plan-impact 1` | 검토 위험 표시 다섯(전원 넣는 동작, 설정값, 관측자, 놓지 않는 자원, unguarded·벤더)의 오르는 바뀜과 그렇지 않은 바뀜 | `hbs_plan`의 `tests/impact` |
| `profile.cases` | `hbs-profile-review 1` | DUT 프로필의 가린 사본과 바꿀 수 있는 키 | `hbs_files`의 `tests/review_profile` |
| `profile-private.dut.toml`, `profile-copy.dut.toml` | `schema = 1`, `# [redacted]` | 가리기 전의 프로필과 그 가린 사본 | `hbs_assist`의 `src/proposal/tests.rs` |

### s6/author, s6/scenario

- `s6/author/interaction.tsv`(`version 1`): 구조 편집 명령의 id와 두 언어 제목. `s6/author/scenario.hbt`: 구조 편집 시험의 테스트 파일. `hbstudio`의 `src/assembly_register.rs` 단위 시험(팔레트 등록)과 `tests/stage6/author.rs`가 읽는다.
- `s6/scenario/commands.tsv`(`version 1`): 대화·검토 명령의 id와 영어 제목. `before.hbt`, `eligible.hbt`, `proposed.hbt`: 대화 시나리오의 고치기 전, 받을 수 있는 제안, 제안. `review.script`(`hbs-transcript 1`): 그 대화의 재생 상대. `hbstudio`의 `src/assembly_register.rs` 단위 시험(`commands.tsv`), `tests/stage6`, `tests/scenario/commands.rs`, `tests/fx_ai`, `tests/fx_ai2`, `tests/fx_ui2/profile_review.rs`가 읽는다.

## 7단계 (`fixtures/s7/`)

7단계 꾸러미가 만든 폴더(`author`, `control`, `csv`, `diagnostics`, `export`)에 수정 꾸러미(FX-*)가 더한 폴더의 손 기준이다. 절은 폴더 이름의 사전 차례다.

### s7/author

구조 편집 시험의 예제 프로필이다. `example.dut.toml`(`schema = 1`)과 규칙 없는 모델 `example.sim.toml`(`schema = 1` 한 줄). `hbstudio`의 `tests/stage6/author.rs`가 `s6/author/scenario.hbt`와 함께 쓴다.

### s7/control

`language.input.jsonl`: 엔진 제어의 입력 세 줄(악수와 그 뒤의 줄들). `hbs_cli`의 `tests/binary`(`engine_stderr_uses_the_console_language_while_rpc_replies_match`)가 실제 `hbs.exe engine`의 표준 입력으로 주고, 엔진 stderr의 진단은 `--lang`을 따르고 RPC 답은 언어와 상관없이 같은지 본다.

### s7/csv

테스트의 CSV 형식(`TC#,Sequence,Command,Params,WindowTime,Description`)과 `.hbt` 사이 변환의 손 기준이다(`docs/interfaces/scenario-csv.md`, `hbs_plan.md`의 「테스트 문서의 CSV 형식」).

| 파일 | 판, 꼴 | 무엇 | 읽는 시험 |
|---|---|---|---|
| `wait.csv`, `wait.hbt` | CSV, `.hbt` | 대기 한 줄의 두 형식 | `hbs_plan`의 `tests/scenario_csv`, `hbstudio`의 `tests/test_formats`, `tests/fx_ui1/files.rs` |
| `action-event.csv`, `action-event.hbt`, `pulse.type.toml`, `example-map.toml` | CSV, `.hbt`, 타입 파일 판 1, 대응표 `version = 1` | 동작과 사건의 슬롯, 그 시험의 펄스 타입 `example.pulse@1`과 명령 대응표 | `hbs_plan`의 `tests/scenario_csv`, `hbs_files`의 `tests/load_cases`(`example-map.toml`) |
| `timing.csv`, `timing.txt` | CSV, `hbs-csv-timeline 1` | 슬롯마다(`TC#/Sequence`)의 시작, 대기, 끝의 시간표 | `hbs_plan`의 `tests/scenario_csv` |
| `refusal.csv`, `refusal.hbt` | CSV, `.hbt` | 줄마다 거부되는 변환 | `hbs_plan`의 `tests/scenario_csv`, `hbstudio`의 `tests/test_formats`, `tests/fx_ui1b/views.rs` |
| `quoted.csv` | CSV | 주석 줄과 따옴표 칸 | `hbs_plan`의 `src/scenario_csv/cells.rs` 단위 시험 |
| `std.digests` | `hbs-conformance-digests 1` | 제품 std(지금 0.7.1)의 파일 여덟과 팩 다이제스트(`hbs_files::PRODUCT_PACK_TABLE`의 값과 같다) | `hbs_files`의 `src/product.rs`, `tests/product_check`, `hbs_catalog`의 `src/fixtures/std_pack.rs`, `tests/protects`, `hbs_view_source`의 `tests/part2/completion.rs` |
| `draft/bench-map.toml` | 대응표 `version = 2` | CSV 초안(꾸러미 CSVD, ADR 0056)의 판 2 대응표: 대기, 타입 `example.bench@1`의 동작(`On`, `Off`, 낱말의 `Mode`, 단위의 `Ramp`, 상수만 다른 `PulseShort`·`PulseLong`, 그룹이 필요한 `Boost`, 선언이 맞지 않는 `Broken`, 별칭이 겹치는 `Twice` 둘), 범위의 기대 `Edge`, 그룹 `example.cycle@1`의 `call` `Cycle` | `hbs_catalog`의 `src/fixtures/csv_draft.rs`(트리와 손 명령)와 `tests/csv_map` |
| `draft/strict.csv`, `.hbt` 등 이유마다의 짝 아홉(`strict`, `unresolved`, `param`, `conflict`, `structure`, `timing`, `declaration`, `slot`, `hold`) | CSV, `.hbt`(초안) | `strict`는 엄격한 변환이 되는 파일(초안이 그 결과와 같다), 나머지는 그 이유의 `unconverted` 줄이 서는 파일과 그 초안 | `hbs_plan`의 `tests/csv_draft` |
| `draft/v2-words.csv`, `.hbt`와 `v2-unit`, `v2-const`, `v2-range`, `v2-call` | CSV, `.hbt` | 판 2의 규칙마다 두 방향이 같은 짝 | `hbs_plan`의 `tests/csv_draft` |
| `external/a2_header_only.csv`, `b_zero_number.csv`, `c_hyphen_name.csv`, `e_split_slot.csv` | CSV | 리뷰 사실 자료(`coord/packages/REV/facts.md` 부록 A.2)의 변환 실험 파일을 바이트 그대로 옮긴 것: 머리 `Timeout`, 0번, 채널 철자 `BUS-A`, 동작과 기대를 나눈 슬롯(꾸러미 REV-CSV1, ADR 0066) | `hbs_cli`의 `tests/convert` |
| `external/maponly-map.toml` | 대응표 `version = 3` | 타입 없는 팩의 대응표: std `can@1`의 `send`(`SendCanMsgOnce`)와 `frame`(`ExpectCanRx`), `param:network`, `[roles]`의 `"BUS-A" = "BUS_A"`(부록 A.3의 대응표를 판 3으로) | `hbs_cli`의 `tests/convert` |
| `external/e_split_slot.hbt`, `a2_header_only.draft.hbt`, `b_zero_number.draft.hbt`, `c_hyphen_name.draft.hbt` | `.hbt`, `.hbt`(초안) | `e`의 엄격한 변환, 나머지 셋의 초안: 머리·번호·철자를 지나 동작만 있는 슬롯의 10 ms 창에서 `timing` 자리(`test 0`, `step 0`, `uses can BUS_A`) | `hbs_cli`의 `tests/convert` |
**외부 CSV의 손 기준(꾸러미 REV-CSV1, ADR 0066).** `external/`의 CSV 넷은 사실 자료의 글을 바이트 그대로 옮겼고, 대응표와 기대 `.hbt`는 [scenario-csv.md](../docs/interfaces/scenario-csv.md) 「외부 CSV의 관례와 대응표 판 3」과 「초안 가져오기」의 규칙으로 손으로 썼다. UTF-8, LF, BOM 없음, 끝 줄바꿈 하나다. 대응표는 std의 `can@1`을 가리키므로 시험은 제품 자리의 std 팩(`hbs_catalog::fixtures::TEXT_STD_CAN`)과 함께 읽는다.

**CSV 초안의 손 기준(꾸러미 CSVD, ADR 0056).** `draft/`의 파일은 모두 손으로 썼고 UTF-8, LF, BOM 없음, 끝 줄바꿈 하나다. 초안의 기대 `.hbt`는 변환기가 낸 것을 옮기지 않았다(규칙 2): 설계 6.6절과 [scenario-csv.md](../docs/interfaces/scenario-csv.md) 「초안 가져오기」의 규칙으로 썼다. 레지스트리는 타입 파일 없이 손 모델(`hbs_catalog::fixtures::bench_v1`, `bench_cycle`)과 대응표의 손 명령(`csv_draft_commands`)으로 짓는다. 그 명령이 `bench-map.toml`을 읽은 결과와 같은지는 `hbs_catalog`의 `tests/csv_map`이 본다. CSV 행의 작은따옴표가 자리의 원문에서 두 번 쓰이는 것은 `unresolved` 짝의 설명(`모름 it's`)이 보인다. 이름은 가짜 팩 `example`이다(규칙 6).

**제품 개정 0.7.1의 재발행(꾸러미 LIC, ADR 0048).** 제품 std의 `pack.toml`이 `license = "MIT OR Apache-2.0"`과 `version = "0.7.1"`을 적어(`docs/interfaces/hbs_catalog.md` 17.7절) 그 파일과 팩의 다이제스트가 바뀌었다. 지금 제품 std를 인용하는 손 기준 넷을 제자리에서 다시 냈다.

- `std.digests`: `file|packs/std/pack.toml|…`와 `pack|std|…` 두 줄. 판 줄(`hbs-conformance-digests 1`)은 그대로다.
- 기록 셋의 머리 줄만: `s9/operator/answered.run.jsonl`과 `s10/control/agent-started.run.jsonl`은 `registry`(std만 고른 레지스트리), `input_digest`, std 팩 항목의 `version`과 `digest`. `s9/measurements/group_fail.run.jsonl`은 `registry`(`s8/multi_profile`의 `lab`과 std, 고정 일곱)와 std 팩 항목의 `version`과 `digest`(그 `input_digest`는 가짜 `sha256:000…` 그대로다). 기록 판(`record`)은 오르지 않았다. 머리 뒤의 줄은 바이트가 그대로다.
- 만든 방법: 값은 해시한 글을 `printf`로 꾸러미 worktree의 `target\` 아래 파일에 써서 Git Bash `sha256sum`으로 세고, 같은 글을 PowerShell이 따로 지은 바이트로 `Get-FileHash`와 .NET `SHA256`이 세어 같았다(규칙 2). 그 전에 같은 방법으로 0.7.0의 옛 값(팩, 레지스트리 셋, 실행 입력)을 재현했다. 머리는 커밋하지 않은 작은 PowerShell 스크립트가 옛 값의 글을 새 값으로 바꿨다: 옛 글마다 파일에 한 번, 머리 줄에 있음을 먼저 보았고 제품 코드를 부르지 않았다. 값의 표는 `hbs_catalog.md` 17.7절이다.
- 그대로인 것: `s4/frozen-product/`(동결 std 0.3.0, `license`는 자리표시 `LicenseRef-hbstudio`)와 그것을 인용하는 1~3단계 기준, `s9/twin`의 파일(주석의 `std 0.7.0`은 쌍둥이의 전류 제한이 들어온 개정을 말한다).

### s7/d26 (FX-D26, 판정 99의 판단 D-26)

벤치 호스트가 보호를 그룹 이름이 아니라 타입의 선언(`protects`)으로 고르는지 부르는 자리에서 보는 손 기준이다. 모두 손으로 썼다. `hbs_cli`의 `tests/bench_run/interactive/declared_groups.rs`가 프로젝트 팩으로 복사해 허용하고, 루프백 재생 상대로 연결한다. FX-PROF부터 `hbs_cli`의 `tests/fx_prof/bench.rs`도 이 팩을 회귀 프로젝트(`s8/multi_profile`)의 사본에 더해 고정하고 `rig.dut.toml`을 `rig_a`로 복사해 `hbs check --bench`를 돌린다: 드라이버의 그룹이 `guard`이면 한계 경고가 없고, `protection`이면 `warning[software-limit-only]` 한 줄이며 종료는 둘 다 0이다.

| 파일 | 판, 꼴 | 무엇 |
|---|---|---|
| `pack.toml` | UTF-8, LF | 프로젝트 팩 `example.guarded` 0.1.0: 타입 하나와 기술 파일 드라이버 `example.guarded`(TCP, 기술 파일 `psu.driver.toml`). 드라이버의 `groups`는 `["guard"]`이고, 시험의 둘째 경우가 `["protection"]`으로 바꾼다. 기술 파일은 시험이 아래 둘 가운데 그 그룹의 것을 `psu.driver.toml`로 복사한다(드라이버가 제공하지 않는 그룹의 멤버 템플릿은 팩 검사가 거부한다) |
| `types/psu.type.toml` | 타입 파일 판 1, LF | `example.psu@1`(채널별): 안전 `off`, 레벨 `output`. 그룹 `guard`는 `protects = "hardware"`이고 `setpoint` 동작 `cap`(`confirmed_by = "guard_state"`). 그룹 `protection`은 선언이 없는 보통 그룹이고 `setpoint` 동작 `trim`(`confirmed_by = "trim_state"`). 쌍둥이는 완전성 규칙만 채운다 |
| `guard.driver.toml` | 기술 파일, LF | 지어낸 ASCII 규약: `ID?`, `OFF`, `OUT?`, `CAP`. `cap`의 확인 읽기 `guard_state`는 선언하지 않는다(그래서 선언된 보호의 되읽기가 없다) |
| `protection.driver.toml` | 기술 파일, LF | 같은 규약에서 `CAP` 대신 `TRIM`. `trim`의 확인 읽기 `trim_state`도 선언하지 않는다(이름으로 고르면 되읽기가 없는 보호가 된다) |
| `rig.dut.toml` | UTF-8, LF | 역할 `main`(`example.psu`)이 레일 `vbat`을 댄다(그래서 하드웨어 보호가 없으면 소프트웨어 한계뿐 근거가 선다) |

### s7/diagnostics

`boot.en.messages`(`hbs-messages 1`): 2단계 절의 `s2/errors/boot.messages`를 영어로 쓴 것이다. 같은 위치와 종류에 언어를 고르지 않은 `hbs check`(기본 영어)의 글이다(판단 D-27 뒤로 아홉 줄, `hbs_bench.md`의 `var` 항목). `hbs_cli`의 `tests/check/acceptance.rs`가 실제 `hbs.exe`의 표준 오류와 견준다.

### s7/ends (FX-ENG4, 기록 판 2. FX-END, FX-ENG5, 기록 판 3)

정지 밖의 끝이 남긴 돌지 않은 테스트(FX-ENG4), 끝 자체를 적는 줄 `run_end`(FX-END), 끝이 끊은 판정 줄과 뒤의 끝(FX-ENG5)의 손 기준이다. 모두 손으로 썼다. 다이제스트는 제품 코드 밖에서 SHA-256으로 해시했다.

| 파일 | 판, 꼴 | 무엇 |
|---|---|---|
| `make-safe.run.jsonl` | 기록 판 3, LF | 1단계 `s1/project/tests/no_verdict.hbt`(테스트 하나)를 `board_a`로 도는 시뮬레이션 실행에서 `wait`(7행) 중 "안전 상태로"가 온 기록: `run_end`(`safety_requested`, 7행), 테스트를 `stopped_on_error`로 떠남, 끝 안전화, 확인됨. 경로는 프로젝트 상대(타입 파일은 `*`). `hbs_wire`의 `tests/run_end_lines/`가 줄마다 왕복하고 접고 내보낸다 |
| `make-safe.csv`, `make-safe.xml` | 내보내기 판 2, CSV는 CRLF | 그 기록의 내보내기: 테스트 `aborted`·`safety_requested`(검사 0), `[run]`의 `safety_requested` |
| `ecu_a.dut.toml` | UTF-8, LF | `s2/example/duts/ecu_a.dut.toml`에서 `[identify]`의 기대값만 `0xEC0A0002`로 바꾼 것(모델은 `0xEC0A0001`을 둔다). `hbs_cli`의 `tests/fx_end/`가 예제 복사본의 프로필을 이것으로 바꿔 실제 시뮬레이터로 신원 불일치를 낸다 |
| `identity-mismatch.csv`, `identity-mismatch.xml` | 내보내기 판 2, CSV는 CRLF | 그 실행(`s2_flash.hbt`)의 내보내기: `Flash and run` `aborted`·`identity_mismatch`(검사 0), `[run]`의 `identity_mismatch`. 경로는 프로젝트 상대, `dut_digest`는 이 `ecu_a.dut.toml`의 것 |
| `port-lost.script` | `hbs-transcript 1 bundle B` | `s7/stop/two.hbt`를 `board_a`로 도는 `hbs run`의 재생 상대: `s3/control/stop_safe_sim.script`의 첫 요청들(초기화, 열기, 안전 계획, `set`, `setpoint`, `on`) 뒤에 `on`에 답하지 않고 `! exit 1`로 끝난다(포트 상실) |
| `port-lost.csv`, `port-lost.xml` | 내보내기 판 2, CSV는 CRLF | 그 실행의 내보내기: 첫 테스트 `error`(이유 없음), 둘째 `not_evaluated`·`port_lost`, `[run]`의 `port_lost; main/1=unknown`. 경로를 받은 그대로인 절대 경로라 파일은 다이제스트다 |
| `cut-lines.run.jsonl` | 기록 판 3, LF | 1단계 `s1/project/tests/pass.hbt`를 `board_a`로 도는 시뮬레이션 실행에서 `wait`(11행) 중 "안전 상태로"가 온 기록: `run_end`(`safety_requested`, 11행), 그 끝이 끊은 12행의 `expect`가 `not_evaluated(safety_requested)`, 테스트를 `stopped_on_error`로 떠남, 끝 안전화, 확인됨. 머리 뒤 1~22행은 1단계 기준 기록 `s1/runs/pass.run.jsonl`의 그 줄이다. 경로는 프로젝트 상대(타입 파일은 `*`). `hbs_wire`의 `tests/cut_lines/`가 줄마다 왕복하고 접고 내보낸다 |
| `cut-lines.csv`, `cut-lines.xml` | 내보내기 판 2, CSV는 CRLF | 그 기록의 내보내기: 테스트 `aborted`·`safety_requested`(검사 2), `[run]`의 `safety_requested` |
| `stop-then-make-safe.run.jsonl` | 기록 판 3, LF | 같은 실행에서 `wait`(11행) 중 사람의 첫 정지(`stop`, 11행)와 그 정지가 끊은 12행(`not_evaluated(stopped)`), 정리의 `main.off`(14행)에 답하는 동안 온 "안전 상태로"의 `run_end`(`safety_requested`, 14행, `teardown`), 테스트를 떠남, 끝 안전화. 머리와 1~22행은 `cut-lines`와 같다 |
| `stop-then-make-safe.csv`, `stop-then-make-safe.xml` | 내보내기 판 2, CSV는 CRLF | 그 기록의 내보내기: 테스트 `aborted`·`stop`(검사 2), `[run]`의 `stop; safety_requested` |

### s7/export

실행 기록 내보내기 판 2(JUnit, CSV, `hbs_record.md`의 내보내기 판 2 절)의 손 기준이다. CSV는 CRLF, JUnit은 LF다.

| 파일 | 판, 꼴 | 무엇 | 읽는 시험 |
|---|---|---|---|
| `bench.hbt`, `bench.csv`, `bench.xml` | `.hbt`, 내보내기 판 2 | 판정 낱말마다의 테스트(제목에 `&`, 큰따옴표, 쉼표가 든 테스트 포함)와 그 두 형식 | `hbs_record`의 `tests/export` |
| `outcomes.tsv` | `version 1` | 판정마다 이유, 검사 수, 내보낸 낱말, JUnit의 자리(`case`, `failure`, `error`, `skipped`) | `hbs_record`의 `tests/export` |
| `run-edge.csv`, `run-edge.xml` | 내보내기 판 2 | 연습 실행에서 미완과 제어 상실이 겹친 `[run]` 행 | `hbs_record`의 `tests/export` |
| `no-verdict.csv`, `no-verdict.xml` | 내보내기 판 2 | 판정 줄 없는 테스트의 `no_verdict_line`과 `checks=0` | `hbs_record`의 `tests/export`, `tests/lines`, `hbs_cli`의 `tests/export`, `hbs_view_results`의 `tests/results/fx_res.rs` |
| `bench-end.hbt`, `bench-end.run.jsonl`, `bench-end.csv`, `bench-end.xml` | `.hbt`, 기록 판 1, 내보내기 판 2 | 벤치 실행의 기록(테스트는 통과, 채널의 끝 상태 `unknown`)과 그 두 형식: `[run]`이 `main/1=unknown`을 말한다 | `hbs_cli`의 `tests/export`, `hbs_record`의 `src/fixtures/mod.rs` |
| `torn-tail.csv` | 내보내기 판 2 | 마지막 줄이 찢긴 기록의 CSV(`[run]`의 `incomplete`) | `hbs_cli`의 `tests/export` |

### s7/paths (FX-CLI5, 기록 판 3)

머리 입력의 경로 종류(`path_kind`, `hbs_record.md` 「기록 판 3: 입력 경로의 종류」)의 손 기준이다. 모두 손으로 썼다.

| 파일 | 판, 꼴 | 무엇 |
|---|---|---|
| `paths.run.jsonl` | 기록 판 3, LF | 1단계 `s1/runs/nothing.run.jsonl`(머리와 꼬리)을 판 3으로 다시 쓴 것: 테스트·프로필·모델의 경로는 프로젝트 뿌리에서(`tests/nothing.hbt` 등, `from_root`), 타입 파일은 문서용 절대 경로 `C:\EXAMPLE\packs\std\types\supply.type.toml`을 받은 그대로(`as_received`). 다이제스트는 그 1단계 기록의 것이다(파일은 `s1/project`의 것). `run`과 `started_utc`는 문서용 값이다. `hbs_wire`의 `tests/path_kinds/`가 줄마다 왕복하고 접는다 |
| `path-kind.cases` | `hbs-input-path-kind 1` | 판 1 기준 기록의 가린 머리를 이 판이 쓴 가린 머리로 견줄 때(`hbs_cli`의 `support::reissued_header`) 입력마다 더하는 가린 멤버: 입력 배열의 여는 글, 닫는 글, 입력 하나의 끝(앞과 뒤) |

### s7/ports (FX-PORT, 기록 판 3)

포트 상실이 끊은 판정 줄(`not_evaluated(port_lost)`, `hbs_record.md` 「포트 상실이 끊은 판정 줄」)의 손 기준이다. 모두 손으로 썼다: 판 1 기준의 머리에서 `record`만 3으로 바꾸고, `fault` `port_lost` 줄 뒤에 끊은 줄을 넣고, 그 뒤 줄의 `n`을 다시 매겼다. 넓힌 판 1 기준은 바이트를 바꾸지 않았다. 포트 상실 실행을 기준 기록과 견주는 시험(`hbs_engine`의 `replay`, `stage_two::scenarios`, `hbs_cli`의 `scenarios::peer`, `streams`)이 이것과 견준다.

| 파일 | 판, 꼴 | 무엇 |
|---|---|---|
| `sim_lost.run.jsonl` | 기록 판 3, LF | `s1/runs/sim_lost.run.jsonl`에 창의 9행(`expect`), 10행(`always`), 그 뒤 12행(`expect`)의 `not_evaluated(port_lost)`(n 8~10) |
| `a_sim_lost.run.jsonl` | 기록 판 3, LF | `s2/runs/a_sim_lost.run.jsonl`의 머리(`record` 3) 아래 `sim_lost.run.jsonl`의 머리 뒤 줄 그대로. `hbs run`이 쓰는 기록(가린 머리) |
| `stream_faults.run.jsonl` | 기록 판 3, LF | `s2/runs/stream_faults.run.jsonl`에 일곱째 step의 44행(`expect`)의 `not_evaluated(port_lost)`(n 47) |

### s7/stop (FX-STOP, 기록 판 2)

사람의 정지의 손 기준이다. 모두 손으로 썼다.

| 파일 | 판, 꼴 | 무엇 |
|---|---|---|
| `two.hbt` | UTF-8, LF | 테스트 둘(첫째는 setup, 창, 그 뒤의 `step`, teardown). `stop_safe_sim.script`·`cancel_safe_sim.script`의 요청과 맞는다 |
| `first-stop.csv`, `first-stop.xml` | 내보내기 판 2, CSV는 CRLF | `two.hbt`를 `board_a`로, 재생 상대의 current 읽기 중 첫 정지: 첫 테스트 `aborted`·`stop`, 둘째 `not_evaluated`·`stopped`, `[run]`의 `stop`. 경로를 받은 그대로인 절대 경로라 파일은 다이제스트다 |
| `second-stop.csv`, `second-stop.xml` | 같다 | 같은 실행의 두 번째 정지: 이유 `second_stop`, `[run]`의 `stop; second_stop` |
| `debug-stop.csv`, `debug-stop.xml` | 같다 | 예제 `suite.hbt`를 `ecu_a`로, 실제 시뮬레이터의 디버그 Stop(17행 중단점): `Boot windows` `aborted`·`stop`, `Second profile only` 건너뜀 그대로, `Ignition glitch` `not_evaluated`·`stopped`. 경로는 프로젝트 상대(`tests/suite.hbt`) |
| `record-version.cases` | `hbs-record-version 1` | 판 1 기준 기록의 머리를 이 판(FX-STOP 때 2, FX-GEN2부터 3)으로 견줄 때 바꾸는 한 멤버(`record`)의 앞과 뒤 |

## 수정 꾸러미의 폴더 (`fixtures/s8/`)

단계 계약이 아니라 수정 꾸러미가 만든 폴더다(처음은 FX-GEN). 절은 폴더 이름의 사전 차례다.

### s8/multi_profile (FX-GEN, 판정 99)

범용성 검토(GEN-V, GEN-X)의 시험 프로젝트를 회귀 fixture로 둔 것이다. 모두 손으로 썼다. `hbs_cli`의 `tests/fx_gen/`이 실제 `hbs.exe`와 실제 시뮬레이터로 테스트 파일 × DUT 프로필의 표를 돌리고(`fmt --check`, `check`, `plan`, `run --simulated`, `export`) 칸마다 손으로 쓴 기대와 견준다. 같은 프로젝트를 `hbs_cli`의 `tests/fx_meas/`(FX-MEAS: 다섯 보드에서 공통 테스트가 역할이 대는 레일을 읽고 줄 단위 내보내기에 그 경계가 실린다)와 `tests/fx_prof/`(FX-PROF: 프로필 축의 실행과 `hbs check --bench`), `hbs_workspace`의 `tests/derived/multi_profile.rs`, `tests/derived/fx_gen_w2.rs`, `tests/derived/fx_ui3.rs`, `tests/project_check/`, `tests/registry/drivers.rs`, `hbstudio`의 `tests/fx_prj/`도 읽는다. 바꿔 보는 변형의 파일은 아래 `s8/multi_profile_variants`다.

| 파일 | 무엇 |
|---|---|
| `hbstudio.toml` | 프로젝트. 팩 `lab`을 `=0.1.0`으로 고정한다 |
| `duts/nova_base.dut.toml`, `nova_a.dut.toml`, `nova_b.dut.toml`, `orion.dut.toml` | 프로필 사슬(`nova_a`·`nova_b` → `nova_base`)과 다른 보드 `orion`. 층마다 `procedures`, `[var]` 상속 |
| `duts/nova.sim.toml`, `orion.sim.toml` | 두 보드의 시뮬레이션 모델 |
| `duts/*.proc.hbt`, `duts/family.hbt`, `commands/common.hbt` | 절차 파일과 그 import |
| `tests/*.hbt` | 표의 테스트 파일(목록 프로필, 보드마다의 한계, 0 아래의 값 `signed.hbt`, 모든 보드에서 일부러 실패하는 `negatives.hbt`, 코드 명령 `code.hbt`, 풀리지 않는 줄의 `broken.hbt` 등). 공통 테스트 `all_boards.hbt`의 `Soak without panic`은 보드의 레일을 `$dut.role.main.rail.min`으로 읽는다(FX-MEAS가 `nova_base`, `nova_b`, `orion`의 `var.rail_floor`를 지우고 이 참조로 바꿨다. 값은 모두 그 레일의 `min`과 같았다) |
| `.hbstudio/packs/lab/` | 프로젝트 팩 `lab`: 타입 넷, 드라이버 기술 파일 하나, 명령 파일 셋(`commands/`), `host_only` 코드 명령 `lab.sample@1`(`sample.py`). 이 PC의 저장소가 `lab`을 허용하지 않으면 그 실행은 `code-host-unavailable`로 거부된다(기계 의존, S3-CS와 같은 종류). `tests/fx_gen/`의 `code` 칸 기대(`code-host-unavailable: lab.sample@1: the selected pack is not permitted to run`)는 실제 `hbs.exe`가 읽는 이 PC의 기계 저장소가 `lab`을 허용하지 않는다는 데 기댄다. 소유자가 이 PC에서 `lab`을 허용하면 그 실행은 명령을 띄우고 그 칸의 기대가 바뀐다(판정 「FX-SIMCMD의 요청에 대한 판정」의 기계 의존) |

### s8/multi_profile_variants (FX-GEN, 판정 99)

`s8/multi_profile`을 바꿔 보는 변형의 손 기준이다. 모두 손으로 썼다. 바이트는 LF이고 ASCII다. 시험이 프로젝트 사본의 같은 자리에 복사해 쓴다. 지운 보드의 변형은 파일이 없다: `hbs_cli`의 `tests/fx_gen/`이 사본에서 `nova_b`의 프로필과 절차 파일을 지운다.

| 파일 | 판, 꼴 | 무엇 |
|---|---|---|
| `added/duts/nova_c.dut.toml` | `schema = 1`, LF | 더한 보드 `nova_c`: `nova_base`를 잇고 `features = ["can_bus"]`라 물려받은 `nova_family`를 빠뜨린다(힌트 `features-dropped`, 판단 D-27). `hbs_cli`의 `tests/fx_gen/`(공통 파일을 돌리고 계열 전용 테스트는 건너뜀), `tests/fx_meas/`(다섯째 보드), `hbs_workspace`의 `tests/derived/multi_profile.rs`, `tests/derived/fx_gen_w2.rs`가 쓴다 |
| `edited/commands/common.hbt` | UTF-8, LF | 한 번 고친 공통 그룹 `shutdown`(`wait 5 ms`를 더함). `hbs_cli`의 `tests/fx_gen/`이 모든 보드의 계획에 그 줄이 있고 모든 보드가 그대로 도는지 본다 |

### s8/procedure_layers (FX-GEN2, 기록 판 3)

판단 D-22의 기록 몫(실행에 쓰인 절차 파일을 모두 머리에 싣는다)의 손 기준이다. 모두 손으로 썼다. 다이제스트는 제품 코드 밖에서 SHA-256으로 해시했다(파일마다, 그리고 레지스트리 내용과 실행 입력의 구성 줄).

| 파일 | 판, 꼴 | 무엇 |
|---|---|---|
| `hbstudio.toml`, `duts/base.dut.toml`, `duts/leaf.dut.toml` | UTF-8, LF | 프로젝트와 사슬 `leaf` → `base`. 층마다 `procedures`를 쓴다. `base`는 역할 `main`(`supply`) 하나를 둔다(시뮬레이터는 타입 하나 이상을 받는다) |
| `duts/leaf.proc.hbt`, `duts/base.proc.hbt`, `duts/common.hbt` | UTF-8, LF | 잎의 `boot`(3 ms), 부모의 `boot`(1 ms, 잎의 것에 가려진다)와 `settle`(`pause`를 부르고 5 ms), 부모가 import한 `pause`(2 ms) |
| `tests/layers.hbt` | UTF-8, LF | `call dut.boot`, `call dut.settle` |
| `layers.run.jsonl` | 기록 판 3 | 고정 제품 자리(std 0.3.0, `product_unverified`)로 `leaf`를 도는 `hbs run --simulated`의 기록. 머리의 가릴 필드는 `*`(FX-CLI5부터 입력마다의 `path_kind`도 가린 `*`로 있다). 머리의 `procedure` 입력 셋(잎, 부모, 부모가 import한 파일)과 실행 입력 다이제스트(그 셋을 `procedure` 줄로)를 손으로 해시했다 |

## 수정 꾸러미의 폴더 (`fixtures/s9/`)

단계 계약이 아니라 수정 꾸러미가 만든 폴더다(처음은 FX-SIMCMD). 절은 폴더 이름의 사전 차례다.

### s9/ai_turns (FX-AI2, FR-UXB-6의 남은 몫)

`turns.script` 하나다. 같은 대화의 다음 요청이 앞 턴의 사본 위에서 일하는지 보는 재생 상대(`hbs-peer`)의 ACP 대본이다(`hbs-transcript 1`). 손으로 썼다.

- 초기화와 `session/new`. 머리 지시는 `! capture @EDIT_DIR@ "cwd":" "`다.
- `session/prompt` 다섯. 첫째·둘째·넷째·다섯째는 사본 폴더 안 `example.hbt` 위치의 편집 권한 요청 하나(`allow_once`)와 `end_turn`이다. 셋째는 JSON-RPC 오류 응답(`-32603`, `Example failure`)이다.
- 끝은 `! hold`다.

`hbstudio`의 `tests/fx_ai2`(두 시험)가 읽는다. 첫 시험은 대역의 일지를 대본의 `> ` 줄과 견주고, 둘째 대화에는 `s6/scenario/review.script`를 쓴다.

### s9/bench_wizard (FX-WIZ, FX-WIZ2, 판정 96 물결 3, FR-UXB-21)

벤치 설정 마법사가 쓰던 두 파일의 손 기준이었다(`hbs_view_bench.md` 38.2의 「FX-WIZ · 설정 마법사의 단계」). 모두 손으로 썼다: FX-WIZ가 기존 마법사 시험의 손 문자열을 파일로 옮겼다. 판 필드는 `schema = 1`이다. UTF-8, LF, 마지막 LF이고 ASCII다. 주소와 신원 값은 지어낸 것이다(`EXAMPLE0001`, `EXAMPLE_APPROVED`).

뒤에 바뀜(꾸러미 UXR-W3H): 마법사가 벤치를 두 층으로 쓰게 되어(ADR 0072 결정 1) 마법사가 쓴 바이트의 손 기준은 아래 「s16/bench_wizard」다. 이 폴더는 판 1 벤치의 입력으로 남는다: `hbs_workspace`의 `tests/bench_wizard`(`an_addition_refuses_a_device_or_role_that_is_there`)가 주소와 기대 신원이 공용 층에 있는 판 1 벤치 `desk.bench.toml`에 장비를 더할 때의 거부(이미 있는 장비, 이미 배선된 역할)와 판을 올리는 편집안을 본다. `board.dut.toml`은 바이트 그대로 `s16/bench_wizard/new/board.dut.toml`에 옮겼다.

| 파일 | 판, 꼴 | 무엇 |
|---|---|---|
| `board.dut.toml` | `schema = 1`, LF | DUT 프로필 `board`: 역할 `cooler`(`demo.fan`)와 그 한계 종류 `speed`가 묶인 `[limit.speed_bound]`의 `max = "2500 rpm"` |
| `desk.bench.toml` | `schema = 1`, LF | 벤치 `desk`: 장비 `fan`(드라이버 `demo.fan_ascii`, 탐색한 주소 `serial:usb=FFFF:0001:EXAMPLE0001`, 기대 신원 `serial = "EXAMPLE_APPROVED"`)과 배선 `cooler = "fan"` |

### s9/conformance (FX-CONF, 판정 99의 GEN-R-13, FX-FMT의 요청 1)

`hbs pack test`의 적합성 상대와 러너(`hbs_link`)가 `modbus_tcp` 프레이밍과 `reg` 자리를 읽고 쓰는 손 기준이다(`docs/interfaces/hbs_link.md` 「적합성 상대의 Modbus TCP와 레지스터」, `docs/interfaces/conformance.md` 5절). 모두 손으로 썼다: MBAP 머리와 PDU는 규격(MODBUS Messaging on TCP/IP Implementation Guide V1.0b 3.1.3, MODBUS Application Protocol V1.1b3 4.1과 7)에서 옮겼고, 기능 코드와 주소는 지어낸 것이다. 모두 UTF-8, LF, 마지막 LF다. 러너는 장비를 유닛 1로 연다(메모리 시험의 대표값이며 장비 기본값이 아니다). 그래서 프레임의 유닛은 1이고, 유닛 검사를 보는 `refused` 두 줄만 `ff`와 `00`이다. 실제 Modbus TCP 장비와 게이트웨이와의 동작은 실장비 미검증이다.

| 파일 | 판, 꼴 | 무엇 |
|---|---|---|
| `peer.cases` | `hbs-conformance-modbus-peer 1` | 바이트 상대의 손 프레임: 연 장비 하나의 교환 넷(번호 1~4), 다시 연 뒤의 교환 하나(번호는 1부터 다시, 선언 상태는 남음), 넷째 교환 뒤 다섯째 요청을 거부하는 줄 열둘(트랜잭션 번호, 프로토콜, 길이, 유닛, 짧은 머리, PDU, 규칙), 러너가 붙잡은 답에서 짓는 잘못된 답 다섯(`another_transaction` 둘, `exception` 둘, `malformed` 하나). `hbs_link`의 `tests/conformance_peer/modbus.rs`와 `tests/conformance_process/mod.rs`가 읽는다 |
| `tcp-twin.transcript` | `hbs-transcript 1` | 독립 쌍둥이의 재생: 인사, 열기, `state` 읽기 하나(`open`) |
| `tcp-another.transcript`, `tcp-exception.transcript` | 같다 | 규칙을 지키는 재생 드라이버: 다른 트랜잭션의 답을 원문과 함께 `outcome_unknown`으로 내고 다음 교환을 쓰기 전에 거부함, 예외 답을 장비의 거부(`rejected`)로 내고 다음 교환이 자기 답을 읽음 |
| `tcp-another-kept.transcript`, `tcp-exception-unknown.transcript`, `tcp-exception-lost.transcript` | 같다 | 규칙을 어기는 재생 드라이버: 다른 트랜잭션의 답 뒤에도 대응을 지킴, 예외 답을 `outcome_unknown`으로 냄, 예외 답 뒤 대응을 잃음 |

대화록 여섯은 `hbs_link`의 `tests/conformance_process/mod.rs`(`the_answer_to_another_transaction_must_lose_the_association`, `an_exception_reply_must_be_the_devices_refusal_and_keep_the_association`)가 읽는다. 대화록의 요청 줄은 문서이고 일지와 견주지 않는다: 시험은 상대가 드라이버에 넣은 바이트를 손 값과 견준다. 첫 회차에 둔 `template.digests`는 수정 회차 1에서 지웠다. 새 템플릿 `templates/modbus_tcp_supply`의 다이제스트는 `fixtures/s4/transport/templates.digests` 판 3에 있다(3단계 절의 「templates」). 뒤에 바뀜: 판 4(FU-ENG)가 그 줄들을 그대로 두고 `conformance/debugger@1.vectors`의 줄을 더했다.

### s9/credit (FX-CREDIT, FX-START의 요청 1)

`end_after_batches.transcript`(`hbs-transcript 1 control`) 하나다. 엔진이 실행을 스스로 끝내는 꼴이다(제어 상실 뒤처럼, `hbs_cli.md`의 FX-SIMMON 절): 악수, `monitor:true` 시작, 시작됨, 진행, 배치 둘, `run.finished`(`exit_code 2`, `complete`). 엔진이 credit을 읽지 않으므로 클라이언트의 credit 줄은 없다. 손으로 썼고, 줄의 꼴은 `s9/sim_monitor/run-monitor.transcript`와 `s3/control/c_s1_boot.transcript`를 따랐다. `hbs_engine_client`의 `tests/credit`의 첫 두 시험이 읽는다. 끝 지시(`! exit 0`, `! hold`)는 시험이 붙인다.

### s9/live (FX-LIVE, FR-GAP-5, FR-UXB-1)

디버그 멈춤의 들여다보기(`run.debug_start`의 `inspect`, `run.debug_changed`의 `inspection`, 새 알림 `run.debug_inspection`, `hbs_wire.md`의 FX-LIVE 절)의 손 기준이다. 모두 손으로 썼다.

| 파일 | 판, 꼴 | 무엇 | 읽는 시험 |
|---|---|---|---|
| `project/tests/live.hbt` | UTF-8, LF | 공급기와 콘솔. 준비에서 공급기를 켜고, 핸들 `log`로 `uart.capture`를 잡고, `watch never uart.line contains "PANIC"`를 둔다. 500 ms 뒤 전류 0.25 A를 0.5 A .. 1 A로 판정해 실패한다 | `hbs_cli`의 `tests/fx_live`(실제 엔진) |
| `project/duts/board_l.dut.toml`, `project/duts/board_l.sim.toml` | `schema = 1` | `s9/sim_monitor`의 `board_m`과 같은 규칙(켠 뒤 300 ms에 `READY`와 250 mA) | 같다 |
| `inspection.transcript` | `hbs-transcript 1 control` | 앱의 악수(`bench_control`), `"inspect":true`로 청한 디버그 시작(다이제스트 자리 표시), 시작 답, 실패 멈춤의 `run.debug_changed`(쌍 `output`, 핸들 `log`, 0 ns의 `watch never`, 타깃 없음), 그 토큰의 정지와 답 | `hbs_wire`의 `tests/control/live.rs`, `hbs_cli`의 `tests/fx_live`(테스트 파일 다이제스트를 자리 표시로 바꿔 견준다), `hbs_engine_client`의 `tests/live`(재생 상대) |
| `inspection.lines` | `#` 줄은 주석 | `run.debug_changed`의 몸 두 줄: 벤치의 일시 정지(놓는 동작의 보유, 수동 보유, 읽은 타깃, 창 전의 사건 줄, 넘친 수), 시뮬레이션의 중단점(읽지 않은 타깃과 답 없는 타깃) | `hbs_wire`의 `tests/control/live.rs` |
| `manual.transcript` | `hbs-transcript 1 control` | 벤치 디버그 멈춤에서 수동 호출 뒤 같은 토큰의 `run.debug_inspection`(수정 회차 1의 F2) | `hbs_wire`의 `tests/control/live.rs`, `hbs_engine_client`의 `tests/live`, `hbs_runs`의 `tests/runs/live.rs` |
| `probe.peer` | `hbs-transcript 1 device` | 벤치 시험의 디버거 타깃: `s5/debugger/native-rsp` 팩의 드라이버로 둔 재생 상대의 장치 대화록. 팩 다이제스트는 시험이 셈해 자리 표시를 바꾼다 | `hbs_cli`의 `tests/bench_run/interactive/live.rs` |

### s9/measurements (FX-MEAS, 판정 99의 GEN-R-17, GEN-V-09)

줄 단위 내보내기(`hbs export --format csv-lines`, `hbs_record.md` 「줄 단위 내보내기 판 1」)와 역할이 대는 레일의 참조(`$dut.role.<역할>.rail.<필드>`)의 손 기준이다. 모두 손으로 썼다. 줄 단위 보고는 CRLF라 손 바이트를 파일이 아니라 `hbs_record::fixtures`의 상수(`LINES_RAILS`)로 썼다. 아래 두 파일은 UTF-8, LF, 마지막 LF다.

| 파일 | 판, 꼴 | 무엇 |
|---|---|---|
| `rails.hbt` | UTF-8, LF | `uses supply main`, 파일 준비(`set`, `on`, 판정 줄 `expect main.output == on`)와 정리(`off`), 테스트 `Rail and measurements`(`id rails`): `let floor = main.current`, `$dut.role.main.rail.min .. $dut.role.main.rail.max`의 범위, 쓴 상한, 허용 오차(`12 V +- 5 %`), `$floor` 경계, 실패하는 범위(`1 A .. 2 A`)와 그 뒤의 미평가 줄 |
| `rails.run.jsonl` | 기록 판 3, LF | `rails.hbt`를 1단계 `board_a`(`s1/project/duts/board_a.dut.toml`, `board_a.sim.toml`)로 도는 시뮬레이션 실행의 기록. 머리의 경로는 손으로 적은 `tests/rails.hbt`, `duts/board_a.*`(타입 파일은 `*`)이고 `input_digest`는 가짜(`sha256:000…0`)다. 내보내기는 이 값들을 읽지 않는다 |

`hbs_cli`의 `tests/fx_meas/`가 실제 `hbs.exe`로 이 기록의 `export --format csv-lines`를 `LINES_RAILS`와 바이트로 견주고(`--lang` 없음, `en`, `ko`), `rails.hbt`를 `board_a`로 실제로 돌린 실행의 보고도 `LINES_RAILS`와 같음을 본다(손 기록이 엔진이 쓰는 기록이라는 확인). FX-MEAS2부터 `hbs_runs`·`hbs_view_results`의 `tests/results/fx_meas2.rs`와 `hbstudio`의 `tests/fx_meas`도 결과 화면과 팔레트의 줄 단위 내보내기를 이 기준(`hbs_runs::fixtures`의 `RAILS_*`)과 견준다.

FX-MEAS2(판 2의 근거 줄이 팩의 그룹 명령 파일에 있을 때)가 더한 두 파일이다. 손으로 썼다.

| 파일 | 판, 꼴 | 무엇 |
|---|---|---|
| `group_fail.hbt` | UTF-8, LF | `uses supply main`, `uses lab.dmm meter`, `call lab.check_voltage meter=meter lo=4V hi=5V`와 그 뒤의 `expect`. `s8/multi_profile`의 `nova_base`로 돈다 |
| `group_fail.run.jsonl` | 기록 판 3, LF | 그 실행. 팩의 `commands/check.hbt` 10행이 3.3 V로 실패한다. 실제 실행이 쓴 줄을 보며 손으로 썼고, `tool.version`, `started_utc`, 설치 자리의 절대 경로 셋(std 타입)은 `*`, `input_digest`는 가짜 `sha256:000…`, `run`은 `00000001`이다. 머리의 `registry`와 std 팩 항목은 제품 std 0.7.1의 값이다(꾸러미 LIC가 다시 셌다, `s7/csv` 절) |

손 기준 출력은 `hbs_record::fixtures`의 `GROUP_FAIL_CSV`, `GROUP_FAIL_JUNIT`이다(근거 줄의 `expected`가 빈 글, `crates/hbs_record/src/fixtures/group_evidence.rs`). 읽는 시험: `hbs_cli`의 `tests/fx_meas/group_file.rs`(실제 `hbs.exe`. 실제 실행은 `multi_profile` 사본에 이 테스트 파일을 넣어 돈다), `hbs_runs`·`hbs_view_results`의 `tests/results/fx_meas2.rs`(`hbs_record::fixtures::TEXT_RUN_GROUP_FAIL`).

### s9/new_project (FX-NEWPRJ, 판정 96 물결 3, FR-GAP-3)

새 프로젝트 마법사가 쓰는 파일의 손 기준이다(`hbs_workspace.md` 27.3.2). 모두 손으로 썼다. 경우는 수용 기준 1의 것이다: DUT 프로필 `board`, std `supply@1`의 역할 `main`과 `aux`, `main`의 한계 `voltage`를 `9 V` .. `16 V`로 친 것. `hbs_workspace`의 `tests/new_project/`와 `hbstudio`의 `tests/fx_newprj/`가 쓴 바이트를 견준다. 판 필드는 각 형식의 것이다(`schema = 1`. 테스트 파일은 `hbt` 줄이 없어 판 1).

| 파일 | 판, 꼴 | 무엇 |
|---|---|---|
| `hbstudio.toml` | UTF-8, LF | `[type]`의 `supply = 1` 하나 |
| `board.dut.toml` | UTF-8, LF | `sim = "board.sim.toml"`, 역할 둘(`main`은 `[role.main.limits]`의 `voltage = "main_voltage"`), `[limit.main_voltage]`의 `min = "9 V"`, `max = "16 V"` |
| `board.sim.toml` | UTF-8, LF | `schema = 1` 한 줄: 규칙 없는 모델 |
| `start.hbt` | UTF-8, LF | 시작 테스트 `Safe state`: 역할마다 타입의 안전 동작(`off`)과 확인 조건(`expect <역할>.output == off`) |
| `.gitignore` | UTF-8, LF | `.hbstudio/runs/` 한 줄(설계 7장, 예제와 같다)과, 꾸러미 LB-N(ADR 0057)이 더한 `*.bench.local.toml` 한 줄. 이 폴더에 둔 이 파일이 git에 거르는 것은 없는 폴더 `.hbstudio/runs/`와 이 폴더에 없는 `*.bench.local.toml`뿐이다 |
| `.editorconfig` | UTF-8, LF | `[*.hbt]`의 `indent_style = space`, `indent_size = 2`(설계 6.2, 6.10) |

### s9/operator (FX-ASK1, FX-ASK2, FX-ASK3, GEN-R-21, ADR 0043, 기록 판 4)

사람의 줄 `ask`(판정 줄)와 `operator`(사람의 단계)의 손 기준이다(`hbs_record.md` 「기록 판 4: 사람의 줄」, `hbs_cli.md` 7.9). FX-ASK2가 앱에서 사람이 답하는 제어 통로(`run.person_asked`, `run.person_answer`, `run.person_ended`, `hbs_wire.md` 25.1.2)의 손 기준 넷(`person.transcript`부터 `readable.cases`까지)을 더했고, FX-ASK3이 벤치의 손 대화록 하나(표의 끝, `hbs_wire.md` 25.1.2.1)를 더했다. 둘 다 기존 파일은 바꾸지 않았다. 모두 손으로 썼다. 기록의 머리는 2단계 `a_pass`의 꼴로 가렸고, 입력 다이제스트는 `hbs_files.md` 29.3절의 줄로 손으로 셌다. CSV와 줄 단위 CSV의 손 기준은 CRLF라 `hbs_cli`의 `tests/fx_ask1/mod.rs` 상수(`CUT_CSV` 같은 것)로 썼다.

| 파일 | 판, 꼴 | 무엇 | 읽는 시험 |
|---|---|---|---|
| `operator.hbt` | UTF-8, LF | 테스트 하나: 준비에서 공급기를 켜고, `ask "Is the LED green?"`, `operator "Press the reset button"`, `expect`, 정리의 `main.off` | `hbs_cli`의 `tests/fx_ask1` |
| `operator.run.jsonl` | 기록 판 4 | 그 테스트를 운영자 없이(호스트가 `none`으로 답함) 돈 시뮬레이션 실행: `ask`는 판정 불가(`no_operator`), `operator`가 테스트를 끊고 그 뒤의 판정 줄은 `not_evaluated(no_operator)`, 정리가 돈다 | `hbs_cli`의 `tests/fx_ask1`(실제 실행과 가린 머리 밖에서 바이트로 같음), `hbs_wire`의 `tests/person_lines` |
| `operator.xml` | 내보내기 판 2 | 그 기록의 JUnit. 근거는 `ask`(8행)이고 관측값은 답, 출처는 `operator_answer`다 | `hbs_cli`의 `tests/fx_ask1` |
| `cut.hbt`, `cut.run.jsonl`, `cut.xml` | UTF-8 LF, 기록 판 4, 내보내기 판 2 | 수정 회차 1: 본문의 `operator`만 끊은 테스트, 준비의 `ask`가 끊은 테스트, 준비의 `operator`가 끊은 테스트. 셋 모두 판정 불가이고 준비 실패가 없다. JUnit의 근거는 끊은 사람의 줄이다 | `hbs_cli`의 `tests/fx_ask1`, `hbs_wire`의 `tests/person_lines`(`cut.run.jsonl`) |
| `record-version.cases` | `hbs-record-version 2` | 판 1·3 기준 기록의 머리(`record` 멤버의 앞부분)를 판 4로 견줄 때 바꾸던 글 셋. 판 5부터 `hbs_cli`의 `tests/support`(`reissued_header`)는 `s11/record5/record-version.cases`를 읽는다(꾸러미 CALC-N1) | 없음(판 4의 기록) |
| `diag/ask_in_window.hbt`, `.diag`, `diag/operator_in_window.hbt`, `.diag` | UTF-8 LF, `hbs-diag 1` | `within` 창 아래의 사람의 줄: `ask-in-window`, `operator-in-window`(층 structure, 오류)의 진단 말뭉치 | `hbs_script`의 `src/fixtures/stage2.rs`(`S2_DIAG_CASES`)와 `tests/s2_diag` |
| `person.transcript` | `hbs-transcript 1 control` | FX-ASK2: `project/tests/answered.hbt`의 시뮬레이션 실행에서 엔진이 클라이언트의 사람에게 사람의 줄마다 묻는 손 대화록. 악수, 시작, 물음 넷(`run.person_asked`: `yes`, `confirmed`, `no`, 그리고 클라이언트가 실제 시간으로 잰 한계의 `timeout`), 답마다 접수 `{"status":"requested"}`와 그 물음의 끝(`run.person_ended`), 끝(`exit_code 1`), 끝내기. 다이제스트는 자리 표시(`a…`, `b…`, `c…`)이고 가린 칸은 `*`다 | `hbs_wire`의 `tests/control/person.rs`, `hbs_cli`의 `tests/fx_ask2`(실제 엔진), `hbs_engine_client`의 `tests/person`(재생 상대), `hbs_runs`의 `tests/runs/person.rs` |
| `project/tests/answered.hbt` | UTF-8, LF | FX-ASK2: 테스트 셋. 준비에서 공급기를 켜고 `ask`와 `operator`를 묻는 테스트, `wait 100 ms` 뒤의 `ask`, `ask` 하나만 있는 테스트. 1단계 `board_a`(`s1/project/duts/board_a.dut.toml`, `board_a.sim.toml`)로 돈다 | `hbs_cli`의 `tests/fx_ask2`, `hbstudio`의 `tests/fx_ask2`(앱의 실행과 계획 재생) |
| `answered.run.jsonl` | 기록 판 4 | FX-ASK2: 그 실행에 사람이 `yes`, `confirmed`, `no`로 답하고 넷째에 답하지 않은 기록. 첫 테스트 통과, 둘째 실패, 셋째 판정 불가(`operator_timeout`)다. 머리는 가렸고(`tool.version`, `run`, `started_utc`, 입력의 `path`와 `path_kind`가 `*`), 레지스트리·실행 입력·테스트 파일 다이제스트는 지금 제품 std로 `hbs_files.md` 29.2·29.3절의 줄을 손으로 셌다(FX-ASK2는 0.7.0으로, 꾸러미 LIC가 0.7.1로 다시 셌다, `s7/csv` 절) | `hbs_cli`·`hbstudio`의 `tests/fx_ask2`(실제 실행의 머리 뒤 줄이 바이트로 같고 머리는 가린 칸 밖에서 같음), `hbs_view_results`의 `tests/results/fx_ask2.rs`, `hbs_view_run`의 `tests/run/fx_ask2.rs` |
| `readable.cases` | `hbs-readable-header 1`, 탭으로 나눈 줄 | FX-ASK2: 손 기록의 가린 머리 멤버 셋(`run`, `started_utc`, `path_kind`)을 실행이 쓰는 꼴로 바꾸는 표. 전송 키 정책 때문에 Rust 글자가 아니라 데이터 파일이다 | `hbs_view_results`의 `tests/results/fx_ask2.rs`, `hbs_view_run`의 `tests/run/fx_ask2.rs`, `hbstudio`의 `tests/fx_ask2` |
| `bench-person.transcript` | `hbs-transcript 1 control` | FX-ASK3: 벤치 실행(`bench_control`이 있는 악수, `bench_session` 7의 시작)에서 엔진이 엔진 시계(`engine`, 한계 2 s)로 묻는 물음 둘의 손 대화록. 첫 물음(`ask`)은 엔진이 한계에서 스스로 끝내고 그 끝(`run.person_ended`)이 `answer` `timeout`을 싣는다. 그 뒤에 온 클라이언트의 `timeout`은 `no_person_asking`으로 거부된다. 둘째 물음(`operator`)에 한계 뒤에 온 `confirmed`는 `person_answer_late`로 거부되고 그 끝의 `answer`가 `timeout`이다. 그다음 끝(`exit_code 1`), 끝내기. 다이제스트는 자리 표시(`a…`, `b…`, `c…`)이고 가린 칸은 `*`다. `person.transcript`의 바이트는 그대로다. 같은 물음과 답의 손 대본은 `hbs_view_run`의 `tests/run/bench-person.peer`(시험 폴더 안)다: 심장박동을 `! aside`로 비켜 두고, 실행의 끝이 세션의 끝(`engine.shutdown`)에 온다 | `hbs_wire`의 `tests/control/person.rs`, `hbs_engine_client`의 `tests/person`(재생 상대), `hbs_runs`의 `tests/runs/fx_ask3.rs` |

### s9/register (FX-FMT, 판정 99의 GEN-R-13)

레지스터 형식 `reg`(`docs/interfaces/hbs_bench.md` 32.3.1)와 프레이밍 `modbus_tcp`(32.5.1)의 손 기준이다. 모두 손으로 썼다: 바이트는 규격의 머리 표와 정수의 손 계산에서 옮겼고 시험 대상 코덱이 낸 것을 쓰지 않았다. 레지스터 주소와 값은 지어낸 것이고 실장비 값은 없다. 모두 UTF-8, LF, 마지막 LF다. FX-CONF(정수 레지스터 자리, 적합성 상대의 Modbus TCP와 레지스터)가 `formats.cases`를 판 2로 올리고, `integers.cases`를 더하고, `pack/supply.driver.toml`에 적합성 상대의 `[sim]`을 더했다(`pack.digest`는 다시 셌다). 적합성 상대 자신의 손 기준은 위 `s9/conformance`다.

| 파일 | 판, 꼴 | 무엇 |
|---|---|---|
| `formats.cases` | `hbs-register-formats 2` | `ok` 줄은 받는 꼴(형, 바이트 차례, 워드 차례, 배율, 단위, 자릿수), `int` 줄은 배율 없는 정수 레지스터의 형과 두 차례, `bad` 줄은 모순이나 빠진 선언마다 하나의 진단 종류. 판 2(FX-CONF)에서 `int` 줄을 더하고 `reg(s16,msb_first)`의 key-missing 줄을 뺐다: 배율 없는 `reg`는 정수 레지스터이고, 양 자리에 쓰면 순수 층이 아니라 결합 층의 template-type이다. `hbs_bench`의 `tests/descriptors/registers.rs`가 읽는다 |
| `values.cases` | `hbs-register-values 1` | 부호 있는 16·32·64비트와 부호 없는 값, 네 바이트·워드 차례, 배율 0.01 V·0.1 A·10 mV·0.5 degC의 보내기·받기 바이트, 범위·배율·단위 밖의 거부, 폭이 다른 답. `hbs_driver_std`의 `tests/codecs/registers.rs`가 읽는다. 적합성 상대의 레지스터 철자도 이 바이트와 견준다(`hbs_link`의 `tests/conformance_peer/modbus.rs`) |
| `integers.cases` | `hbs-register-integers 1` | 정수 레지스터(배율 없는 `reg`)의 손 바이트: `both` 22줄(s8~s64의 음수와 경계, 바이트·워드 차례의 네 조합, 부호 없는 최댓값), `refuse` 10줄(형의 범위 밖, 바이트를 짓기 전에 거부), `width` 4줄(폭이 다른 답의 거부). `hbs_driver_std`의 `tests/codecs/registers.rs`와 `hbs_link`의 `tests/conformance_peer/modbus.rs`가 읽는다 |
| `mbap.cases` | `hbs-modbus-tcp-frames 1` | MBAP 머리를 붙이고 번호를 매긴 요청, 답의 본문, 예외 응답, 머리 필드마다 어긋난 답의 거부. `hbs_driver_std`의 `tests/codecs/modbus_tcp.rs`가 읽는다. 적합성 상대의 MBAP 프레임도 이것과 견준다(`hbs_link`의 `tests/conformance_peer/modbus.rs`) |
| `pack/pack.toml`, `pack/supply.driver.toml` | 매니페스트 0.1.0, `# hbs-descriptor 1` | 시험 팩 `example.register_supply`: std `supply@1`을 지어낸 레지스터 지도의 Modbus TCP 기술 파일로 구현한다(16비트 0.01 V, 워드 차례가 다른 32비트 0.1 A 둘). 신원 질의는 모델 코드 레지스터의 고정 답이다. FX-CONF가 기술 파일에 적합성 상대의 `[sim]`(쓴 레지스터 토큰을 그대로 지니고, 켜진 동안만 전압, 전류 0인 이상 무부하 모델)과 머리 주석 세 줄을 더했다. 드라이버가 보내고 받는 바이트는 그대로다. `hbs_driver_std`의 `tests/codecs/registers.rs`(기술 파일의 바이너리 템플릿에 놓인 레지스터)와 `tests/runtime/`, `hbs_cli`의 `tests/fx_conf/`(`hbs pack test`가 실제 제품 드라이버와 독립 시뮬레이터에 대어 모든 능력 `자기 시뮬레이션과 일치`로 통과. 실장비 검증이 아니다)가 쓴다 |
| `pack.digest` | `hbs-driver-digests 1` | 두 파일과 팩의 SHA-256. 파일은 `Get-FileHash`, 팩은 정렬한 `file <경로> sha256:<값>` 두 줄(끝 LF)을 메모리에서 `Get-FileHash -InputStream`과 .NET `SHA256`으로 따로 셌다. FX-CONF의 `[sim]` 뒤에 같은 방법으로 다시 셌다(판은 1 그대로). `hbs_driver_std`의 `tests/runtime/`이 읽는다 |
| `session.lines` | `hbs-register-session 1` | 그 팩을 127.0.0.1 루프백 상대에 붙인 세션: 프로토콜 글 조각과, 상대가 받을 여섯 요청과 쓸 답. 첫 요청은 열기의 신원 질의(번호 1)이고 다섯째 답은 다른 트랜잭션 번호다. `hbs_driver_std`의 `tests/runtime/modbus_tcp.rs`가 읽는다 |
| `replies.lines` | `hbs-register-replies 1` | 같은 팩의 세션 셋: 템플릿보다 짧은 9바이트 예외 응답, 그 뒤의 정상 답, 길이 필드 0·1·255인 답과 그때 받은 머리 6바이트. 같은 시험 파일이 읽는다 |

### s9/safe (FX-SAFE, 판정 96 물결 3, FR-GAP-12)

연결 없이 안전 상태로(`bench.recover`, `hbs_wire.md` 29.1)의 손 기준이다. 모두 손으로 썼다. 주소는 문서용(192.0.2.0/24), 세션은 `EXAMPLE_SESSION`과 `EXAMPLE_LATER`다. `hbs_wire`의 `tests/control/recover.rs`, `hbs_engine_client`의 `tests/bench`, `hbs_view_bench`의 `tests/panel/fx_safe.rs`(`energize.json`), `hbstudio`의 `tests/fx_safe/`가 읽는다.

| 파일 | 판, 꼴 | 무엇 |
|---|---|---|
| `recover.transcript` | `hbs-transcript 1`(heartbeat aside) | 벤치 제어 악수, `bench.recover` 하나(벤치 경로는 `*`)와 그 답: 벤치 `desk3`의 `psu1 output 1 main` 확인·정산, `2 aux` 실패. 그 뒤 shutdown |
| `recover-lost.script` | 같다 | 같은 악수와 `bench.recover` 뒤 답 없이 `! exit 1`(답을 잃음) |
| `recover-after-discover.transcript` | 같다 | 같은 악수, 먼저 보낸 `bench.discover`(`rigol.dp800`, `tcp`)와 빈 답, 그 뒤에 간 `bench.recover`와 `recover.transcript`의 답, shutdown(수정 회차 1의 F4: 다른 벤치 요청 뒤에서 기다린 복구) |
| `recovery.lines` | `hbs-lines 1 control` | 요청 하나(한글과 공백이 든 경로), 답 셋(빈 답, 안전 동작 없는 채널과 두 언어 까닭·버스 둘·장애, 지령됨·정산·어댑터 까닭과 모르는 outcome `future_outcome`), 거부되는 꼴 둘(`reason` 없는 장애, 빈 경로의 요청) |
| `energize.json` | PC 저장 판 1 | 통전 기록부: 벤치 `desk3`(예제 `s2/example/benches/desk3.bench.toml`의 이름)의 `psu1 output` 채널 1(`main`)과 2(`aux`) |
| `energize-after.json` | 같다 | 엔진이 채널 1을 확인해 지운 뒤의 기록부: 채널 2와, 그 사이 다른 세션(`EXAMPLE_LATER`)이 남긴 벤치 `lab2`의 `psu9 output` 채널 1(`main`, 192.0.2.11). 답으로 센 기록부(채널 2만)와 다르다(수정 회차 1의 F3) |

### s9/sim_command (FX-SIMCMD, 판정 96의 D-8)

시뮬레이션 실행이 `host_only` 코드 명령을 띄우는 손 기준이다. 모두 손으로 썼다. `hbs_cli`의 `tests/fx_simcmd/`가 읽는다.

| 파일 | 판, 꼴 | 무엇 |
|---|---|---|
| `hbstudio.toml`, `duts/adc_board.dut.toml` | UTF-8, LF | 프로젝트와 std `supply` 역할 `main` 하나의 프로필(모델 없음) |
| `.hbstudio/packs/acme/pack.toml` | UTF-8, LF | 프로젝트 팩 `acme`: 설계 14장 꼴의 `acme.adc_read@1`(`int` 채널, V 측정 출력, 역할 하나, `sim = "host_only"`). 프로그램 `adc.exe`는 시험이 재생 상대를 복사해 둔다 |
| `tests/adc.hbt` | UTF-8, LF | 테스트 둘: 명령의 출력을 그 자리에서 판정, 출력에 이름을 붙이고(`let s = call …`) 옮겨(`let t = $s`) 판정 |
| `transcripts/adc_read.transcript` | `hbs-transcript 1` | 명령 프로세스의 손 대화록: 팩 다이제스트(`@HASH@`)로 인사, `command.run` 둘이 한 연결에서, 각각 `host.invoke`(쌍둥이 값)와 `host.wait` |
| `transcripts/adc_stall.transcript` | 같다 | `command.run`을 받고 답하지 않는다(`! stall`): 실제 시간 한도 |

### s9/sim_monitor (FX-SIMMON, FR 판정 97)

시뮬레이션 실행의 모니터(`run.monitor`, `run.monitor_credit`, 시작의 `monitor`)의 손 기준이다. 모두 손으로 썼다. 엔진 쪽은 `hbs_cli`의 `tests/fx_simmon/`이 실제 `hbs.exe`와 `hbs-sim.exe`로 돌려 견주고, 클라이언트 쪽은 `hbs_engine_client`의 `tests/run_monitor/`가 재생 상대로 견주고, `hbs_wire`의 `tests/control/monitor.rs`가 복호하고 다시 쓴다. 벤치의 손 대화록 `fixtures/s5/control/`은 그대로다.

| 파일 | 판, 꼴 | 무엇 |
|---|---|---|
| `project/duts/board_m.dut.toml` | UTF-8, LF | std `supply` 역할 `main`(`feeds = "vbat"`)과 `console` 역할 `uart`, 모델 `board_m.sim.toml` |
| `project/duts/board_m.sim.toml` | UTF-8, LF | 출력이 켜지고 9 V 이상이면 300 ms 뒤 `uart`에 `READY`, 250 mA를 끈다 |
| `project/tests/monitor.hbt` | UTF-8, LF | 설정, 켜기와 `within 1 s expect uart.line contains "READY"`, 전류 판정, 정리의 끄기 |
| `run-monitor.transcript` | `hbs-transcript 1` | 시작(`"monitor":true`, 다이제스트 자리 `a…`·`c…`·`b…`)과 답, 배치 다섯(설정값 되읽기 12 V·2 A, 줄 `READY` 300 ms, 전류 0.25 A, 끄기의 출력 `off`, 정리가 닫은 `uart`의 상태 `closed`)과 각 크레딧. 배치는 모두 `run.finished` 전에 온다. 끝(종료 코드 0), 마지막 크레딧, 끝내기 |

### s9/start (FX-START, FR-UXB-25, FR-GAP-10 (2), FR-GAP-14, FR-FNB-27)

실행 설정의 남은 입력(테스트 파일 여럿과 그 실행 다이제스트 `test_inputs`, 태그, 이미지 바꿔치기 `images`, 실제 속도 `real_time`, `hbs_wire.md` 25.1.1)이 든 엔진 제어 시작의 손 기준이다. 모두 손으로 썼다. 경로는 가렸다.

| 파일 | 판, 꼴 | 무엇 |
|---|---|---|
| `start.lines` | `hbs-lines 1 control` | 시작 다섯 줄: 두 파일의 `test_inputs`와 태그, 이미지 둘(UTF-8 경로 하나), 모니터와 실제 속도, 벤치 세션과 이미지, 두 파일의 `input_sha256`과 `real_time:false` |
| `start.transcript` | `hbs-transcript 1 control` | 초기화, 두 파일·`test_inputs`·이미지·실제 속도의 `run.start`, 시작됨, 끝남, shutdown |

읽는 시험: `hbs_wire`의 `tests/control/start.rs`(두 파일), `hbs_runs`의 `src/control.rs` 단위 시험 `a_run_of_two_files_an_image_and_real_speed_is_the_hand_transcripts_start`(`start.transcript`).

### s9/twin (FX-TWIN, 판정 99의 GEN-R-10, GEN-V-11, GEN-V-12. FX-STD7)

테스트가 보낸 것에 답하는 보드 모델(응답 규칙 `on`, `hbs_bench.md` 5.5절, `hbs_sim.md` 6.5절)과 전류 제한을 읽는 전원 쌍둥이(읽기의 갈래 `case`, `hbs_catalog.md` 16.6.1절, `hbs_sim.md` 5.6절)의 손 기준이다. 모두 손으로 썼다. `hbs_cli`의 `tests/fx_twin/`이 실제 `hbs.exe`와 실제 시뮬레이터로 돌리고, `hbs_catalog`의 `tests/twin_cases/`가 팩 타입 파일을 복호한다. FX-STD7이 제품 std 0.7.0의 `supply`(`hbs_catalog.md` 17.6절)로 같은 전류 제한을 돌리는 프로필과 테스트 파일을 더했고, `hbs_cli`의 `tests/fx_std7/`이 그것과, 응답 규칙의 이름을 바꾼 `board.sim.toml`의 사본으로 `hbs check`와 사전 점검을 돌린다(`hbs_plan.md` 6.2.2.1절). 기존 파일은 바꾸지 않았다.

| 파일 | 판, 꼴 | 무엇 |
|---|---|---|
| `hbstudio.toml` | UTF-8, LF | 프로젝트: std `supply`, `console`, `can`과 팩 `rig`(`=0.1.0`)의 `rig.psu`를 고정한다 |
| `.hbstudio/packs/rig/pack.toml`, `types/psu.type.toml` | UTF-8, LF, 주석 없음(`tree_of`의 좁은 꼴) | 코드 없는 프로젝트 팩 `rig`의 전원 타입 `rig.psu@1`: std `supply`의 기본 멤버와 레벨 `mode`(`off cv cc`). 쌍둥이의 `voltage`, `current`, `mode`가 `case`로 전류 제한을 적는다: 제한을 넘으면 전류는 제한, 모드는 `cc`, 전압은 값 없음 |
| `duts/load.dut.toml`, `duts/load.sim.toml` | UTF-8, LF | 역할 `main`(`rig.psu`) 하나의 프로필과, 전원이 켜지면 150 mA를 모는 모델 |
| `tests/limit.hbt` | UTF-8, LF | 테스트 셋: 1 A 제한에서 부하와 설정 전압(통과), 100 mA 제한에서 부하를 기대함(실패: `cc`, `0.1 A`), 100 mA 제한의 전압(값 없음, 그 읽기는 결과 모름이고 줄은 오류) |
| `duts/board.dut.toml`, `duts/board.sim.toml` | UTF-8, LF | 역할 `main`(supply), `uart`(console), `bus`(can)의 프로필과 그 모델: 부팅 규칙 하나와 응답 규칙 둘(`uart.send_line text="version?"`에 20 ms 뒤 줄 `version 1.0`, `bus.send id=0x7E0`에 10 ms 뒤 프레임 `0x7E8`, 전원이 켜진 동안 요청마다) |
| `duts/mute.dut.toml`, `duts/mute.sim.toml` | UTF-8, LF | `board`를 물려받고 모델만 바꾼 프로필: 부팅하고 아무것에도 답하지 않는다 |
| `tests/ask.hbt` | UTF-8, LF | 테스트 셋: 버전을 묻고 답을 기다림, 두 번 묻고 두 번 답을 기다림, CAN 진단 요청과 응답 프레임. `board`에서 모두 통과, `mute`에서 답을 기다리는 창마다 실패 |
| `duts/std_load.dut.toml`, `duts/std_load.sim.toml` | UTF-8, LF | FX-STD7: 역할 `main`(std `supply`) 하나의 프로필과, 전원이 켜지면 150 mA를 모는 모델(조건은 출력뿐) |
| `tests/std_limit.hbt` | UTF-8, LF | FX-STD7: 테스트 셋: 1 A 제한에서 부하와 설정 전압(통과), 100 mA 제한에서 부하를 기대함(실패: 전류의 읽기 줄이 `0.1 A`), 100 mA 제한의 전압(값 없음, 그 읽기는 결과 모름이고 줄은 오류). std에는 `mode`가 없다 |

## AI 조작의 폴더 (`fixtures/s10/`)

7단계 뒤의 AI 조작 묶음(AIC, ADR 0045)이 쓰는 기준이다. 계약 꾸러미 AIC-C가 손으로 썼다.

### s10/control (AIC-C, 계약 59)

AI 조작 통로의 손 기준이다. 계약 59(`docs/interfaces/hbs_control_mcp.md`)의 9절이 원문이고, 파일마다 담는 경우와 그것을 보는 쪽(서버, 앱 쪽 끝과 모델, 조립)은 그 표에 있다. 모두 손으로 썼고 시험 대상 코덱이 낸 것을 옮기지 않았다(규칙 2).

| 파일 | 판, 꼴 | 무엇 |
|---|---|---|
| `ticket.json` | UTF-8, 한 줄과 LF, `ticket_version` 1 | 표: 판, 파이프 이름(`\\.\pipe\hbstudio-operate-` + 소문자 hex 32자), 비밀(소문자 hex 64자). 값은 눈에 띄는 가짜 무늬다 |
| `*.operate`(열여덟) | 첫 줄 `hbs-operate 1 <설명>`, UTF-8, LF | 대화록: `a>`·`a<`(MCP), `p>`·`p<`(파이프)는 그 차례의 바이트, `!`는 앱 쪽의 사건과 카드의 상태(`! card <번호> <상태>[ · <승인>]`), `#`는 설명. 버전, 다이제스트, 실행 id, 시스템의 글 자리는 `*`. 경우: 조회와 도구 목록(`look`), 승인된 시뮬레이션(`allowed-simulation`), 거부(`refused`), 쓸 수 없음과 경로 거부(`unavailable`), 무장되지 않은 벤치(`bench-arming`), 무장된 세션의 벤치 실행 확인(`bench-armed`), 설정 11(`without-approval`), 늘 허용과 거둠(`kind-allowed`), 턴 취소(`turn-cancel`), 철회(`withdrawn`), 한 번에 하나(`busy`), 대화의 끝과 `channel_closed`(`channel-closed`), 새 프로젝트 마법사(`new-project`), 가져오기의 제안(`import-proposal`), 인증 거부(`ticket-refused`), 표를 읽지 못함(`ticket-unavailable`), 모르는 판(`protocol-unsupported`), 인사 전의 요청(`hello-required`) |
| `agent-start.transcript` | `hbs-transcript 1 control` | AI가 시작한 시뮬레이션 실행의 엔진 대화록: `run.start`의 마지막 멤버 `requested_by` |
| `agent-started.run.jsonl` | 머리의 `record` 4 | 머리에 `started_by`가 든 기록. `fixtures/s9/operator/answered.run.jsonl`의 머리에 멤버 하나를 손으로 더했고 본문은 그 파일과 바이트로 같다 |

- 값: 경로는 가짜 `C:\EXAMPLE\…`, 에이전트 이름은 `example-agent`, 벤치는 `desk1`, 프로젝트는 `example`, `bench_a`다(규칙 6).
- 읽는 시험: `hbs_control_mcp`의 `tests/control_mcp.rs`가 모든 파일의 꼴을 본다(JSON-RPC의 차례와 취소, 도구 목록이 `hbs_wire::operate::OPERATIONS`와 같음, 도구 결과의 글이 앱의 답과 같음, `! card` 줄이 상태·승인의 두 축이고 그 끝이 다음 답과 같음, 표와 인사의 비밀, 기록과 시작의 `started_by`). 서버·앱 쪽 끝·모델·조립의 바이트와 차례는 구현 꾸러미(AIC-C 계획의 W, M, A, R, P)가 이 파일로 본다.

### s10/control/pack-digest.transcript, s10/pack_archive (꾸러미 PKX, ADR 0060)

팩 설치의 기대 다이제스트와 zip의 기준이다.

| 파일 | 판, 꼴 | 무엇 |
|---|---|---|
| `control/pack-digest.transcript` | `hbs-transcript 1 control` | `pack.manage`의 `expected_digest`와 답의 `digest_match`: zip의 검사와 그 답(`archive`), 폴더의 설치와 그 답(`pack`). 손으로 썼다. 다이제스트는 꼴만 맞춘 자리 표시 값(`sha256:1111…`)이다. 읽는 시험: `hbs_wire`의 `tests/control`(`a_stated_digest_and_its_match_cross_with_their_bytes`) |
| `pack_archive/example-1.0.0/`(`pack.toml`, `notes.txt`, `sub/data.txt`) | `pack.toml`의 판 `1.0.0`. UTF-8, LF | zip을 지은 팩 폴더. 손으로 썼다 |
| `pack_archive/compress-archive.zip` | 없음(바이트, 749바이트) | 위 폴더로 Windows PowerShell 5.1의 `Compress-Archive -Path <폴더> -DestinationPath <zip>`이 지은 zip 그대로다(시험 대상 코드가 아니다). 이름은 `\` 구분자, 하나의 맨 위 폴더, DEFLATE. SHA-256은 `Get-FileHash -Algorithm SHA256`의 `0e9845fbbae643f2d73f3cf2695e60d9753fe31bafc53a9e1cc09c133cb38cc7`이고 읽는 시험 `hbs_files`의 `tests/archive`(`an_archive_of_compress_archive_stages_as_the_folder_it_was_made_from`)가 그 값을 적는다 |

- 손으로 짓는 그 밖의 zip은 파일이 아니라 시험 코드의 바이트다(`hbs_files::fixtures::zip`, 레코드와 DEFLATE 비트를 손으로 짓는 빌더).

## 2단계 개선의 폴더 (`fixtures/s11/`)

개선 계획 2단계(IMP-009, 005, 008)의 기준이다. 계약 변경 꾸러미 P2-C가 손으로 썼다([ADR 0057](../docs/adr/0057-local-bench-layer.md), [0058](../docs/adr/0058-run-suites.md), [0059](../docs/adr/0059-calc-code-commands.md)). 모두 UTF-8, LF, BOM 없음이고, 시험 대상 코덱이 낸 것을 옮기지 않았다(규칙 2). 다이제스트는 `Get-FileHash -Algorithm SHA256`으로, 실행 입력 다이제스트는 해시한 글을 꾸러미 worktree의 `target\` 아래에 써서 같은 도구로 셌다. 파일마다의 뜻과 그것을 보는 시험은 주인 계약의 절에 있다.

### s11/bench_layers (ADR 0057, `hbs_bench.md` 33절)

| 파일 | 판, 꼴 | 무엇 |
|---|---|---|
| `desk3.bench.toml` | `schema = 2` | 공용 층. `psu1`, `relay1`, `con1`에 주소가 없다 |
| `desk3.bench.local.toml` | `schema = 1`(로컬 층) | 받는 로컬 층: `psu1`의 `address`·`expect`, `relay1`의 `address`·`settings` |
| `layered.cases` | 첫 줄 `hbs-bench-layers 1` | 두 층을 합친 기대 값과 층: `<장비>\|<키>\|<층>\|<값>`. 층은 `shared`, `local`, 두 층 모두 없는 `address`는 `none`(그 장비는 `쓸 수 없음(주소 없음)`). 값의 표는 `키=값`을 쓴 차례로 `,`로 잇는다 |
| `example/desk3.bench.local.toml` | `schema = 1` | 설계 14장의 로컬 층 블록과 바이트로 같다. `fixtures/s2/example/benches/desk3.bench.toml`(`schema = 1`) 위에 놓인다 |
| `refused/<경우>/desk3.bench.local.toml`, `expected.diag` | `hbs-diag 1` | 거부하는 로컬 층 여섯: `driver`(장비의 `driver`), `wiring`(뿌리의 `[wiring]`), `unknown_device`(공용 층에 없는 장비), `bench_name`(`bench`가 다름), `unknown_key`(모르는 키), `schema`(판 2) |
| `control.lines` | `hbs-lines 1 control` | 엔진 제어의 몸: `bench_local`이 있는 입력, 없는 입력, 출처 `bench_local`의 주소 근거, 주소 없음의 근거, 출처 `bench_local`의 신원 근거, `bench_local_mismatch` 오류 |

### s11/suites (ADR 0058, `hbs_bench.md` 34절)

| 파일 | 판, 꼴 | 무엇 |
|---|---|---|
| `project/suites/nightly.suite.toml`, `project/suites/common.hbt` | `schema = 1` | 받는 묶음: 범위 `common.hbt`(준비 `main.set`, 정리 `main.off`), `stop_on = ["fail"]`, 항목 `../tests/fail_current.hbt`와 `../tests/pass.hbt`. 시험은 `project/`에 `fixtures/s1/project/`의 `tests/`와 `duts/`를 더해 프로젝트를 짓는다 |
| `nightly.run.jsonl` | 머리의 `record` 5 | 그 묶음을 `hbs run --suite suites/nightly.suite.toml --dut duts/board_a.dut.toml --simulated`가 쓰는 기록(가린 머리). 첫 테스트가 실패해 둘째는 `not_run`(`suite_stopped`)이다. 첫 테스트의 줄은 `fixtures/s2/runs/a_fail_current.run.jsonl`의 줄과 `n`만 다르다. 종료 코드는 1이다 |
| `nightly.opened.run.jsonl` | 머리의 `record` 5 | 꾸러미 SUITE-G: `nightly.run.jsonl`과 줄마다 같고, 가린 머리에 실행 `00000011`, 시작 시각, 묶음·범위·항목의 경로(`suites/nightly.suite.toml`, `suites/common.hbt`, `tests/fail_current.hbt`, `tests/pass.hbt`)를 넣었다. 실행 폴더에서 여는 화면 시험(`hbs_view_results`, `hbs_view_run`의 `suite_g.rs`)이 읽는다 |
| `setup_failed.run.jsonl` | 머리의 `record` 5 | 꾸러미 SUITE-G: 같은 묶음의 범위 준비가 실패한 기록(손으로 썼다. 머리는 `nightly.run.jsonl`의 것에 실행 `00000012`, 시작 시각, 묶음·범위·항목의 경로를 넣었다). 준비의 `main.set`이 `failed`이고 두 테스트는 들어가 곧 `suite_setup_failed`로 나오며 묶음 정리가 돈다. 결과 보기의 `오류(묶음 준비 실패)` 시험(`hbs_view_results`의 `tests/results/suite_g.rs`)이 읽는다 |
| `refused/*.suite.toml`, `*.diag` | `hbs-diag 1` | 거부하는 묶음: `stop_word`(`stop_on`의 모르는 낱말), `duplicate_entry`(같은 파일 두 번), `name`(파일 이름과 다른 `name`), `path_form`(`\` 경로), `scope_test`(범위 파일 `scope_test.hbt`에 `test`가 있다: 계획의 진단, 범위는 `.hbt`의 것) |
| `start.lines` | `hbs-lines 1 control` | `run.start`의 몸 넷: 받는 묶음의 시작, `test_inputs`가 든 시작(읽기의 거부), 선택이 비지 않은 시작(엔진의 `usage`), 항목과 다른 `tests`(엔진의 `usage`) |
| `nightly.plan` | `hbs-plan 1` | 꾸러미 SUITE-N2: 그 묶음의 계획 글(`hbs plan --suite suites/nightly.suite.toml --dut duts/board_a.dut.toml`). 묶음 블록(`hbs_plan.md` 5절)과 두 항목의 파일 범위. 손으로 썼다: 줄과 단계는 두 테스트 파일과 범위 파일에서, `effective 200 ms`는 한 창의 폴링 레벨 관측자 둘 × 100 ms(`hbs_plan.md`의 `effective_period`), 진단의 범위는 9행 `expect` 노드와 10행 `always` 낱말의 바이트 자리다 |
| `export/two.xml`, `export/two.csv` | 내보내기 판 2 | 꾸러미 SUITE-N2: `hbs export <no_verdict의 폴더> <bench-end의 폴더>`의 JUnit(`<testsuites>`, 각 줄 앞에 빈칸 둘, LF)과 CSV(머리 행 하나, CRLF). 낱개의 손 기준 `fixtures/s7/export/no-verdict.*`, `bench-end.*`를 `hbs_cli.md`의 「여러 기록의 내보내기」 규칙대로 옮겨 적었다 |

### s11/calc (ADR 0059, `hbs_catalog.md`의 「계산 코드 명령 팩 `calc`」)

| 파일 | 판, 꼴 | 무엇 |
|---|---|---|
| `pack.toml` | 매니페스트(`host_api = "^1"`) | 제품 팩 `calc`의 매니페스트: 받는 넓힌 선언 열둘. 꾸러미 CALC-N2가 `packs/calc/pack.toml`로 바이트 그대로 실었다 |
| `calc.vectors.toml` | `schema = 1` | 손 계산 벡터(`[[case]]`: `command`, `args`, `outputs` 또는 `failed`). 꾸러미 CALC-N2가 `packs/calc/vectors/calc.vectors.toml`로 바이트 그대로 실었다 |
| `calc.digests` | `hbs-conformance-digests 1` | 제품 팩 calc의 손 다이제스트(꾸러미 CALC-N2, Git Bash `sha256sum`과 `Get-FileHash`로 따로 셌다): `file` 줄 둘(`packs/calc/`의 매니페스트와 벡터), `program` 줄 하나(빌드가 짓는 `packs/calc/bin/hbs-cmd-calc.exe`: 다이제스트가 없다), `declarations` 줄 하나(프로그램을 뺀 나열한 파일의 팩 다이제스트, `hbs_files`의 `PRODUCT_PROGRAM_PACKS`). `hbs_files`의 `tests/product_check`가 읽는다 |
| `program.transcript` | `hbs-transcript 1` | `hbs-cmd-calc.exe`의 손 대화록(꾸러미 CALC-N2가 계약에서 손으로 썼다): `initialize` 전의 실행의 거부, 악수, 까닭 넷(`overflow`, `division_by_zero`, `no_capture`, `pattern_invalid`)의 `failed`, 그 뒤의 `done`(정수), 거부하는 요청 넷(다른 메서드 `unsupported`, 팩에 없는 명령 `unsupported`, 차원이 다른 인자 `rejected`, 두 번째 `initialize` `rejected`). `@HASH@`는 매니페스트 다이제스트의 자리 표시, `version`은 가린 `*`다. `hbs_cmd_calc`의 `tests/process`가 읽는다 |
| `refused/*.pack.toml`, `*.diag` | `hbs-diag 1` | 거부하는 선언 다섯: `two_kinds`(`unit`과 `type`), `like_unknown`(없는 인자를 따름), `computed_roles`(계산 출력과 역할·효과), `computed_mixed`(계산과 측정 출력), `output_type`(모르는 타입 낱말) |
| `calc.transcript` | `hbs-transcript 1` | 묶음 D의 손 대화록: 계산한 차(시각 없는 출력)와 0 나눗셈의 실패(`detail`) |
| `variants.lines` | `hbs-lines 1 bundle D` | 묶음 D의 몸: 받는 계산 출력 넷과 실패, 거부하는 꼴 셋(시각이 든 계산 출력, 시각이 없는 측정 출력, `done`의 `detail`), 계산 명령의 콜백과 그 거부 답 |
| `calc.hbt`, `calc.run.jsonl` | 머리의 `record` 5 | `calc.abs_diff`로 판정하는 테스트와 그 시뮬레이션 기록. 머리의 `@REGISTRY@`, `@INPUT@`, `@CALC_PACK@`는 자리 표시다: 제품 자리의 `calc` 팩 다이제스트는 빌드한 실행 파일이 덮으므로 시험이 실제 값을 자리 표시로 바꿔 견준다. n 9(계산 값의 `let`)의 명령은 판 2부터의 철자 `{"id","output"}`다: P2-C가 평평한 꼴로 썼던 그 한 줄을 CALC-N1 수정 회차 1이 판정 J132 2로 고쳤다 |

### s11/record5 (`hbs_record.md`의 「기록 판 5」)

| 파일 | 판, 꼴 | 무엇 |
|---|---|---|
| `v5.lines` | `hbs-lines 1 record` | 판 5의 줄 가운데 위 기록에 없는 꼴: 두 층의 입력과 장비마다의 층이 든 벤치 실행의 머리, 흐름 `suite_setup_failed`, 계획 값만 받은 계산(`from` `[]`), 계산 값의 이름 복사, 약한 근원의 판정 불가. 꾸러미 ENG-LATE가 n 11~14에 사다리의 늦은 결과 넷(`connection`의 `restart_failed_late`·`restarted_late`·`ended_late`·`end_failed_late`, 실패의 둘은 원인 `detail`)을 더했다 |
| `record-version.cases` | 첫 줄 `hbs-record-version 2` | 판 1·3·4·5의 머리 앞부분. `hbs_cli`의 `tests/support`(`reversioned`)가 판 1·3·4 기준 기록의 머리를 판 5로 견줄 때 쓴다(꾸러미 CALC-N1) |

- 값: 주소는 `192.0.2.x`, `localhost`, 시리얼은 `EXAMPLE01xx`, USB 식별은 `FFFF:000n`이다(규칙 6).

## 키보드 단축키의 폴더 (`fixtures/s12/`)

계약 변경 꾸러미 KEY-C가 손으로 썼다([ADR 0064](../docs/adr/0064-user-keymap-and-key-editor.md), [0065](../docs/adr/0065-keys-and-bench-safety.md), [hbs_keymap.md](../docs/interfaces/hbs_keymap.md) 13절). 모두 UTF-8, LF, BOM 없음이고 시험 대상 코드가 낸 것을 옮기지 않았다(규칙 2). CRLF와 BOM의 판은 시험 코드가 바이트를 명시해 짓는다. 기대 값의 범위는 실은 글에서 손으로 센 바이트 위치다.

### s12/keymap

| 파일 | 판, 꼴 | 무엇 |
|---|---|---|
| `*.keymap.toml` 열여섯 | `version = 1`. 다른 것 셋: `empty`(없음), `version2`(2), `version-text`(글 `"1"`) | 사용자 키 파일: `empty`(0바이트), `version-only`, `chord`, `unbind`, `user-overlap`, `prefix`, `unknown-action`, `fields`, `bad-key`, `locked`, `policy`, `syntax`(구문 오류), `version2`, `version-text`, `shape`(행이 표의 배열이 아님), `mixed`(주석, 빈 줄, 모르는 뿌리 키가 섞임) |
| `catalog.lines` | 첫 줄 `hbs-keymap-catalog 1` | 사례가 쓰는 손 카탈로그: 동작 열셋(정책, 문맥, 조합 중 통과, 보이는 키의 주인), 기본 묶음 열다섯(고정 `escape` 하나 포함), 잠긴 묶음 둘 |
| `keymap.cases` | 첫 줄 `hbs-keymap-cases 1` | 파일마다의 기대: 파일 오류 또는 행마다의 결과(`row`: 적용, 효과 없음, 적용하지 않음과 이유 낱말), 모르는 키(`unknown`), 기본 표에서 빠진 묶음(`removed`)과 더해진 묶음(`added`), 충돌(`conflict`), CRLF 판의 같은 결과(`crlf`), 원문 그대로(`literal`) |

- 값: 동작 id와 키 글자뿐이고 private 값이 없다(규칙 6).
## 슬롯 시간의 폴더 (`fixtures/s13/`)

계약 변경 꾸러미 SLOT-C가 손으로 썼다([ADR 0067](../docs/adr/0067-slot-time-and-ordered-expectations.md)). 모두 UTF-8, LF, BOM 없음이고 시험 대상 코드가 낸 것을 옮기지 않았다(규칙 2). 진단의 바이트 범위는 글에서 센 위치다(파일 밖의 작은 도구로 줄 머리 바이트를 더했다). 다이제스트는 없다: 판 6 기록의 줄은 가짜 다이제스트(`sha256:1111…`)를 쓴다. 파일마다의 뜻과 그것을 보는 시험은 주인 계약의 절에 있다.

### s13/slot/syntax (`hbs_script.md` 32절, `hbs_plan.md`의 「SLOT-C」)

| 파일 | 판, 꼴 | 무엇 |
|---|---|---|
| `slot.hbt` | `hbt 1` | 새 꼴 전부: 슬롯(사건 기대 둘과 동작, 유지만 하는 슬롯, 격자로 잇닿은 슬롯), 순서 기대(`slot` 아래와 `within` 아래, `0x100`과 `256`), 같은 열쇠의 `never`, `let`, 끝 읽기, `always`, `for`, 주석 |
| `refused.hbt`, `refused.diag` | `hbt 1`, `hbs-diag 1` | 해석기의 진단: `slot-not-first` 셋, `slot` 아래 동작의 `child-not-allowed`, `then-needs-expect` 둘, `at-end-needs-slot` |
| `plan-refused.hbt`, `plan-refused.diag` | `hbt 1`, `hbs-diag 1` | 결합의 진단 일곱: `slot-length`, `slot-overrun`, `then-other-source`, `then-needs-event`, `at-end-needs-level`, `ask-in-slot`, `operator-in-slot` |

### s13/slot/plan, engine, record6, export, project

| 파일 | 판, 꼴 | 무엇 |
|---|---|---|
| `plan/slot.timeline` | `hbs-slot-plan 1` | `syntax/slot.hbt`의 슬롯 step마다 테스트 줄, `slot` 줄, W, 계획의 기준점, 사슬 안의 구간 |
| `engine/cases.timeline`, `engine/*.hbt` | `hbs-slot-timeline 1`, `hbt 1` | 엔진의 사례 열둘(격자와 깨움 지터, 넘김, 순서 기대의 여섯 경우, 끝 읽기, 실패 뒤 둘, step 맨 위의 실패): 호스트의 사실과 기대 줄. 꼴은 파일 머리의 주석이다 |
| `record6/v6.lines` | `hbs-lines 1 record` | 판 6 머리와 줄 열여덟(`slot` 줄 열, 판정 줄 여덟) |
| `record6/record-version.cases` | `hbs-record-version 2` | 판 1·3·4·5·6의 머리 앞부분(`fixtures/s11/record5/record-version.cases`에 판 6 한 줄) |
| `export/headers.txt` | `hbs-export-headers 1` | 내보내기 판 3의 CSV 머리 행, 줄 단위 판 2의 머리 행, 경고 하나의 글, JUnit 속성 |
| `project/duts/gw.dut.toml`, `gw.sim.toml` | `schema = 1` | 사실 자료 A.4의 DUT와 모델(타입은 std `can`): B에 2 ms, C에 3 ms 뒤 프레임 |
| `project/duts/gw_late.dut.toml`, `gw_late.sim.toml` | `schema = 1` | C의 지연만 12 ms(창 밖) |

### s13/slot/csv (`scenario-csv.md`의 「슬롯 시간과 순서 기대, 대응표 판 4」)

| 파일 | 판, 꼴 | 무엇 |
|---|---|---|
| `slot-map.toml` | `version = 4` | 판 4 대응표(`absent` 포함) |
| `absent-expected-map.toml`, `absent-v3-map.toml` | `version = 4`, `version = 3` | 대응표의 선언 오류 둘 |
| `d_same_slot`, `g_action_window`, `same_key`, `level_end`, `absent`의 `.csv`, `.hbt`(와 `.std.csv`) | CSV 머리 행, `hbt 1` | 두 방향의 짝. `.std.csv`는 `.hbt` → CSV의 표준 꼴이 입력과 다를 때만 있다 |
| `wait_over_window.csv`, `.draft.hbt` | CSV, `hbt 1` | 기대가 있고 직접 대기 합이 W 이상: 엄격은 거부, 초안은 `timing` |
| `no_continue.hbt`, `within_full.hbt`, `reverse.refusals` | `hbt 1`, `hbs-csv-refusals 1` | `.hbt` → CSV의 거부 둘과 그 줄·이유·세부 |
| `draft/timing.csv`, `.hbt` | CSV, `hbt 1` | `fixtures/s7/csv/draft/bench-map.toml`로 짓는 새 `timing` 초안 |
| `restated/**` | `hbt 1`, `hbs-csv-timeline 2` | `fixtures/s7/csv/`의 기대 `.hbt`와 `timing.txt`를 SLOT-C의 규칙으로 다시 쓴 것(입력 CSV는 s7의 같은 이름). s7의 것은 판 1~3 규칙의 얼린 기준으로 남는다 |

- 값: 역할 이름과 CAN id, 가짜 다이제스트뿐이고 private 값이 없다(규칙 6).

## 디버거 적합성 상대의 폴더 (`fixtures/s14/`)

계약 변경 꾸러미 REV-DBG-C가 손으로 썼다([ADR 0068](../docs/adr/0068-debugger-conformance-peer.md), [conformance.md](../docs/interfaces/conformance.md)의 「RSP 가상 타깃 상대」, [hbs_bench.md](../docs/interfaces/hbs_bench.md) 36절). 모두 UTF-8, LF, BOM 없음이고 시험 대상 코드가 낸 것을 옮기지 않았다(규칙 2). RSP 프레임의 합계는 파일 밖의 작은 도구(PowerShell로 페이로드 바이트의 256 나머지 합)로 셌고 손으로 대조했다(`$?#3f`, `$m1000,4#8e`, `$S05#b8`은 `fixtures/s5/debugger/rsp.lines`와 같다). 그 도구는 글자를 16진으로 옮기기만 했고 제품 코덱을 부르지 않았다. 규격의 근거는 GDB 설명서의 부록 「Remote Protocol」(쪽 Overview, Packets, Stop Reply Packets, General Query Packets, Interrupts)과 reset 서버의 공개 문서뿐이고 GDB·서버 소스는 열지 않았다(LC-2).

### s14/debugger

| 파일 | 판, 꼴 | 무엇 |
|---|---|---|
| `pack/pack.toml` | 머리 주석 `# hbs-rsp-peer 1`, 매니페스트 1.0.0 | RSP 디버거 팩의 손 매니페스트: 실행 드라이버 `example.rsp_debugger`와 그 `[driver.test_peer]`(`framing = { kind = "rsp" }`, `[given]`, `[order]`, `[virtual_target]`). 템플릿 `rsp_debugger`가 REV-DBG-N에서 가질 꼴이다. 드라이버 실행 파일은 없다(시험이 곁에 둔다) |
| `pack/conformance-target.toml`, `pack/target.toml` | 타깃 배치 `version = 1` | 같은 가상 타깃을 드라이버 쪽에서 적은 시험용 배치(자료 0x1000..0x1017, 레지스터 2와 PC 7, 하드웨어 중단점 크기 2, pyOCD)와 템플릿 그대로의 빈 배치 |
| `peer-decode.cases` | 첫 줄 `hbs-rsp-peer-decode 1` | `pack/pack.toml`을 한 자리 바꾼 사례 스물넷과 기대 진단(종류, 층, 자리). 꼴은 파일 머리의 주석 |
| `rsp-peer.cases` | 첫 줄 `hbs-rsp-peer-cases 1` | 가상 타깃의 교환(받은 바이트, 보낸 바이트, 뒤의 실행 상태, 규격의 쪽), 목록 밖 노트 둘(탈출이 든 `X` 패킷 포함), 거부 일곱(합계 둘: 틀린 합계와 탈출을 푼 본문의 합계, run-length, 패킷 밖 바이트, 도는 중, 확인 응답 전, 떨어진 타깃), 모델 관찰 셋 |
| `rsp-safety.cases` | 첫 줄 `hbs-rsp-safety-cases 1` | SafetyEof 네 벡터 × 동작 있는 안전 위치 둘(`halt`, `disconnect`)의 준비, 막힌 호출, 드라이버가 쓰는 바이트, 가상 타깃의 끝 상태, 쌍둥이의 낱말 |
| `rsp-wrong-checksum.transcript`, `rsp-no-stop-reply.transcript`, `rsp-eof-no-halt.transcript`, `rsp-truncated-resend.transcript` | 첫 줄 `hbs-transcript 1 …` | 틀린 재생 드라이버 넷: 합계가 틀린 패킷, 정지 답 없이 정지를 확인(ACK나 자기 쓰기를 정지로 침), EOF에서 저장한 정지 지령을 쓰지 않음, 잘린 답 뒤 질의를 다시 씀(자동 재전송) |
| `rsp-no-stop-reply-kept.transcript`, `rsp-truncated-kept.transcript` | 첫 줄 `hbs-transcript 1 …` | 같은 두 사례에서 규칙을 지키는 재생 드라이버(`outcome_unknown`, 원문, 재전송 없음) |
| `rsp-twin.transcript` | 첫 줄 `hbs-transcript 1 …` | REV-DBG-N이 더함. 러너 사례의 독립 `debugger@1` 쌍둥이를 재생한다: `initialize`, 역할 `r0_0`의 열기, `connect`, `go`, `halt`의 `done`, `state`의 `halted` |
| `rsp-bad-checksum-acked.transcript`, `rsp-bad-checksum-taken.transcript`, `rsp-blocked-console-wrong.transcript`, `rsp-safe-explicit.transcript`, `rsp-twin-wrong-state.transcript` | 첫 줄 `hbs-transcript 1 …` | REV-DBG-N 수정 회차 1(검토 F2)이 더함. 틀린 드라이버 셋: 합계가 틀린 답에 `+`를 씀, 그 값을 `done`으로 받아들임, 도는 타깃의 막힌 `wait_halt`가 콘솔 출력에 확인 응답 대신 인터럽트를 씀. 규칙을 지키는 드라이버 하나(`device.safe`로 도는 타깃을 멈추고 `halted`를 읽음)와, 마지막 `state`를 `running`으로 답해 가상 타깃과 어긋나는 쌍둥이 |
| `twin-memory.sim.toml` | 머리 주석 `# hbs-rsp-twin-model 1`, 모델 `schema = 1` | REV-DBG-N이 더함. `hbs pack test`가 `pack/pack.toml`의 가상 타깃에서 지어 쌍둥이에 주는 `Sim` 입력의 손 기준: `[initial.r0_0] state = "halted"`와 구간 `0x1000..0x1017`의 주소마다 `put` 규칙 하나(그 주소부터 구간 안의 많아야 8바이트를 낮은 바이트부터 이은 정수). 시험 대상 코드가 아니라 손 바이트를 도는 PowerShell 반복으로 썼다 |

- 대화록의 요청 줄(`>`)은 문서이고 러너의 실제 요청과 견주지 않는다(`fixtures/s9/conformance/tcp-*.transcript`와 같다). 판정은 드라이버가 쓴 터널 바이트와 그 답이다. 쌍둥이의 재생 대화록(`rsp-twin.transcript`)과 쌍둥이 모델의 손 기준(`twin-memory.sim.toml`)은 REV-DBG-N이 더했다.
- **REV-DBG-N의 바로잡음.** `rsp-eof-no-halt.transcript`는 계약 fixture를 고친 것이다. 러너는 장비를 열 때 그 위치의 선언한 안전 계획을 판 0으로 저장한다(`rpc:3`). 그런데 처음 대화록에는 그 줄이 없어, 답의 `stored`가 러너가 보낸 판과 어긋났다. 판 0의 줄(계획 `halt`)을 더했고 그 뒤의 `rpc` 번호와 판(1, 2)이 하나씩 밀렸다. 틀린 드라이버의 꼴(EOF에서 정지 지령을 쓰지 않음)은 그대로다.
- **옮김.** `rsp-bytes.vectors`(템플릿 드라이버의 손 바이트 벡터 `rsp_hand_bytes`)는 REV-DBG-N이 `conformance/debugger@1.vectors`의 둘째 벡터로 옮겼고 이 폴더에서 지웠다. 그 파일의 다이제스트 줄(`fixtures/s4/transport/templates.digests`)은 해시만 바뀌었다.
- 값: 주소, 레지스터 번호와 값, 크기, 신호 번호(05, 02)는 모두 지은 값이고 어느 장비나 보드의 것이 아니다(규칙 6). 실제 포트와 주소는 없다: 열기의 주소는 적합성 터널 `tunnel:conformance`뿐이다.
- 시험: `hbs_cli`의 `src/packs/testing/tests.rs`(`pack/`, `peer-decode.cases`, `rsp-peer.cases`와 `rsp-safety.cases`의 꼴과 합계, `twin-memory.sim.toml`), `hbs_link`의 `tests/conformance_rsp/mod.rs`(`rsp-peer.cases`, `rsp-safety.cases`), `tests/conformance_process/rsp.rs`(대화록 여섯과 `rsp-twin.transcript`), `hbs_cli`의 `tests/pack_commands/rsp.rs`(템플릿 `rsp_debugger`와 `t32_debugger`).
## 세션 자원과 비밀의 폴더 (`fixtures/s15/`)

계약 변경 꾸러미 P3-C1이 손으로 썼다([ADR 0061](../docs/adr/0061-session-resources-aggregates-artifacts.md), [ADR 0062](../docs/adr/0062-secrets-and-masking.md)). 모두 UTF-8, LF, BOM 없음이고 시험 대상 코드가 낸 것을 옮기지 않았다(규칙 2). 진단의 바이트 범위는 글에서 센 위치다: 줄과 덮을 글자를 손으로 적고, 파일 밖의 작은 도구(Perl로 줄 머리 바이트를 더하고 그 줄에서 글자를 찾음)가 수로 바꿨다. 그 도구는 제품 코드를 부르지 않았다. 다이제스트는 없다. 파일마다의 뜻과 그것을 보는 시험은 주인 계약의 절에 있다.

### s15/session/pack (`hbs_catalog.md`의 「P3-C1」)

| 파일 | 판, 꼴 | 무엇 |
|---|---|---|
| `pack.toml`, `types/bus.type.toml` | 매니페스트 0.1.0, `type = "rig.bus@1"` | 팩 `rig`의 타입 하나: 세션 셋(`periodic`, `burst`, `profile`), 집계 읽기 `rate`, 동작 `dump`의 아티팩트, `secret` 인자, 민감한 읽기 `seed`, 스트림의 `max_rate`, 쌍둥이 세션 둘과 집계 원시 셋. 시험의 `tree_of`가 읽는 좁은 꼴(주석 없음, 한 줄에 키 하나) |
| `decl.cases` | 첫 줄 `hbs-session-decl 1` | 타입 파일을 한 자리 바꾼 사례 쉰다섯(아홉은 꾸러미 P3-N2K가 더함)과 받는 사례 하나의 지적(종류, 층, 키 경로). 꼴은 파일 머리의 주석 |

### s15/session/syntax (`hbs_script.md` 33절, `hbs_plan.md`의 「P3-C1」)

| 파일 | 판, 꼴 | 무엇 |
|---|---|---|
| `session.hbt` | `hbt 1` | 새 꼴 전부: 세션의 `start`, `update`(줄, 인자 줄과 창, 슬롯 step), 핸들 읽기, 집계 읽기, 스스로 끝나는 세션, 표 인자, `attach`, `param key secret`, `$secret.diag_key`, 민감한 `let` |
| `refused.hbt`, `refused.diag` | `hbt 1`, `hbs-diag 1` | 해석기의 진단 여덟(P3-N1): `update`의 `line-invalid` 넷, 창과 `slot` 아래의 `child-not-allowed` 둘, `$secret`의 `line-invalid` 둘 |
| `plan-refused.hbt`, `plan-refused.diag` | `hbt 1`, `hbs-diag 1` | 결합의 진단 열다섯(종류 열하나, P3-N1) |
| `profiles/ramp.csv`, `bad-header.csv`, `bad-cell.csv` | CSV 머리 행 | 표 인자의 받는 파일과 거부 둘 |

### s15/session/twin (`hbs_sim.md`의 「P3-C1」)

| 파일 | 판, 꼴 | 무엇 |
|---|---|---|
| `session.timeline` | 첫 줄 `hbs-session-twin 1` | 쌍둥이의 세션과 집계의 사례 여섯: 호출, 답, 사건(가상 시각). 꼴은 파일 머리의 주석 |

- 값: 역할 이름, CAN 꼴의 id와 바이트, 비밀의 이름(`diag_key`)뿐이고 비밀의 값과 private 값이 없다(규칙 6).

### s15/bundle_e, record7, aggregate, artifacts, secret (계약 변경 P3-C2)

계약 변경 꾸러미 P3-C2가 손으로 썼다. 같은 규칙(UTF-8, LF, BOM 없음, 규칙 2)이다. 다이제스트는 손 파일의 바이트를 Git Bash의 `sha256sum`과 `Get-FileHash -Algorithm SHA256`으로 따로 세어 같은 값이다(실행 입력 다이제스트의 견본은 해시한 글을 임시 파일에 써서 셌다). 파일마다의 뜻과 시험은 주인 계약의 절에 있다.

| 파일 | 판, 꼴 | 주인 | 무엇 |
|---|---|---|---|
| `bundle_e/session.transcript` | `hbs-transcript 1 bundle E …` | `hbs_wire.md`의 「P3-C2」 | 시뮬레이션 연결의 묶음 E: 계획의 저장 뒤의 시작, 읽기, 갱신, 집계 읽기 둘, 정지, 스스로 끝나는 세션의 사건, 살아 있는 세션을 멈추는 안전. `@HASH@`는 매니페스트 다이제스트의 자리 표시, `version`은 가린 `*` |
| `bundle_e/bench.transcript` | `hbs-transcript 1 bundle E …` | 같음 | 벤치 어댑터의 묶음 E: 장비에 사는 세션과 `stopped_by`, 표 인자(`@TABLE@`: 저장한 입력의 절대 경로 자리), 아티팩트 자리(가린 `*`), 비밀의 값(가짜 `EXAMPLE-KEY-0001`), 아티팩트의 보고 |
| `bundle_e/variants.lines` | `hbs-lines 1 bundle E` | 같음 | 몸 스물다섯(받는 꼴 스물, 거부하는 꼴 다섯). 경로는 가짜 `C:\EXAMPLE\…` |
| `bundle_e/safe-reply.cases` | `hbs-safe-reply 1` | `hbs_cli.md`의 「P3-C2A」 | 계약 변경 P3-C2A가 더함. `device.safe`의 result를 호스트가 저장한 계획에 대어 받고(알아들음, 통째로 알아듣지 못함) 엔진이 채널마다 가장 나쁜 원소로 접는 사례 스물일곱: 한 채널에 동작 항목이 둘인 계획의 답(둘 다 함, 하나만 함, 까닭의 차례, 하나가 빠짐, 지어낸 되풀이, 차례가 다름, 채널을 들지 않음), 계획과 어긋난 `sessions`, 저장이 `unknown`으로 끝난 뒤 판, 세션 없는 계획의 놓는 동작. `reply` 줄은 받은 result 그대로의 JSON이다 |
| `bundle_e/stop-order.cases` | `hbs-session-stop-order 1` | `hbs_adapter.md`의 「P3-C2A」 | 계약 변경 P3-C2A가 더함. 어댑터 런타임에서 세션의 정지, 안전화, 진행 중인 IO가 겹칠 때 장비에 닿는 것의 차례와 답: 사례 열넷(받는 요청과 장비가 돌아오는 사건, 기대하는 취소의 청·명령·답·EOF 일지의 줄). 그리고 안전 실행이 항목마다 주는 기한의 시각이 든 사례 여섯(주입한 시계의 ms: 멈추지 않는 세션 하나와 채널 둘의 명시적 안전과 EOF, 세션 둘, 쓰지 않은 몫, 아주 짧은 구간, 구간 없음) |
| `bundle_e/session-events.cases` | `hbs-session-events 1` | `hbs_link.md`의 「P3-C2A」 | 계약 변경 P3-C2A가 더함. 호스트가 받은 `device.session_event`를 무엇으로 삼는지: 사례 열다섯(기다리는 세션의 사건, 그 세션만 `unknown`이 되는 사건, 연결을 잃게 하는 계약 밖의 사건, `log`가 밀어내지 않음, 찬 큐 곁의 제 자리 예순넷, 자리를 넘는 시작의 거절, 자리를 넘긴 상대). `receive`와 `arrive` 줄은 받은 알림 그대로의 JSON이다 |
| `record7/v7.lines` | `hbs-lines 1 record` | `hbs_record.md`의 「기록 판 7」 | 판 7의 머리 둘과 줄 |
| `record7/session-ends.cases` | `hbs-session-ends 1` | `hbs_record.md`의 「기록 판 7」 | 「세션 끝」의 사례 열넷(수정 회차 1) |
| `record7/record-version.cases` | `hbs-record-version 2` | 같음 | `s13/slot/record6/record-version.cases`에 판 7의 머리 앞부분을 더함 |
| `record7/digests.txt` | `hbs-digests 1` | `hbs_cli.md`의 「P3-C2」 | 표 줄이 든 실행 입력 다이제스트의 견본(블록 꼴, `s2/digests/registry.txt`와 같다) |
| `record7/files.txt` | `hbs-digests 1` | `hbs_run_store.md`의 「P3-C2」 | `session/syntax/profiles/ramp.csv`, `artifacts/trace.csv`, `artifacts/dump.txt`의 다이제스트 |
| `aggregate/basis.cases` | `hbs-basis 1` | `hbs_engine.md`의 「P3-C2」 | 집계의 근거와 그 결과의 사례 아홉 |
| `aggregate/project/` | UTF-8, LF | 같음 | 꾸러미 P3-AGG가 더함. 팩 `rig`의 타입 `rig.counter@1`(사건 `seen`을 세는 집계 읽기 `rate`와 그 쌍둥이), 프로필, 테스트 넷(통과, 실패, 판정 불가(표본 잃음), 창·`wait until`·`let`). `hbs_cli`의 `tests/p3_agg`가 제 설치의 제품 팩 자리에 팩을 두고 시뮬레이션으로 돌린다 |
| `aggregate/silent/` | UTF-8, LF | 같음 | 꾸러미 P3-AGG가 더함. 아무것도 오지 않는 `rig.bus`(`session/pack`)의 프로필과 테스트 둘: `count == 0`의 통과, 값이 없는 `max_dlc`의 판정 불가(표본 없음). 같은 시험이 돌린다 |
| `aggregate/command/` | UTF-8, LF, `hbs-transcript 1` | 같음 | 꾸러미 P3-AGG가 더함. 프로젝트 팩 `lab`의 코드 명령 `lab.gap@1`과 그 손 대화록: 호출마다 덮은 집계와 덮지 못한 집계를 읽고, 첫 호출은 덮은 값을, 둘째 호출은 덮지 못한 값을 측정으로 낸다. 프로그램 `gap.exe`는 시험이 재생 상대를 복사해 둔다. 같은 시험이 돌린다 |
| `session/run/` | UTF-8, LF | `hbs_engine.md`의 「P3-C2」 | 꾸러미 P3-SES가 더함. `session/pack`의 `rig.bus`의 프로필과 테스트 셋: 시작·갱신·읽기·정지, 스스로 끝나는 세션을 기다림, 멈추지 않고 끝남. `hbs_cli`의 `tests/p3_ses`가 시뮬레이션으로 돌린다 |
| `artifacts/outcomes.cases` | `hbs-artifact-outcomes 1` | `hbs_run_store.md`의 「P3-C2」 | 호스트의 잼의 사례 열하나(결과 여섯, 실행 폴더 밖 포함) |
| `artifacts/trace.csv`, `artifacts/dump.txt` | 없음(바이트) | 같음 | 손 아티팩트의 내용(24바이트, 16바이트). 선언 이름은 `trace`, `dump`이고 파일 이름의 확장자는 이 폴더의 것이다 |
| `secret/redact.cases` | `hbs-redact 2` | `hbs_wire.md`의 「P3-C2」 | 가림의 사례 열넷(수정 회차 1에서 판 2: 왼쪽 먼저, `bytes` 값, 이스케이프된 꼴, 표지 글 안, 빈 값, 짧은 값을 더함) |

- 값: 비밀의 값은 가짜(`EXAMPLE-KEY-0001`)이고 손 기록에는 서지 않는다. 주소는 문서용(`192.0.2.10`), 시리얼은 `EXAMPLE0001`, 경로는 `C:\EXAMPLE\…`이거나 자리 표시다(규칙 6).
- **계약 변경 P3-C2A의 사례 파일 셋**([ADR 0075](../docs/adr/0075-session-stop-safety.md)). 같은 규칙으로 손으로 썼다(UTF-8, LF, BOM 없음, 규칙 2). 꼴은 파일마다 머리의 주석이다. 장치, 이름, 까닭의 글(`EXAMPLE …`)은 지은 값이고 어느 장비의 것도 아니다. 다이제스트는 없다. 「P3-C2」의 손 기준 셋(`session.transcript`, `bench.transcript`, `variants.lines`)의 바이트는 그대로다. `safe-reply.cases`는 쓴 뒤에, 계약의 규칙(SR2~SR4)을 따로 적은 파일 밖의 작은 스크립트(Python, 제품 코드를 부르지 않는다)로 사례마다 기대가 규칙과 같은지 한 번 견주었다. `stop-order.cases`의 시각이 든 사례의 기한(남은 구간 ÷ 남은 항목의 수)은 손으로 셌고 모두 나누어떨어지는 수다. 이 파일들을 읽는 시험은 아직 없다: 구현 조각이 사례를 시험으로 옮긴다.
- **바로잡음(계약 변경 P3-C2 수정 회차, 판정 J207).** 꾸러미 P3-N1이 `session/syntax/`의 손 기준 셋이 계약의 규칙과 어긋남을 찾았다(규칙이 맞다). 판 필드는 그대로다.
  - `plan-refused.hbt`: 5행의 `start bus.log as log`가 `wait 20 min`을 넘어 열려 있어 규칙대로면 `capture-lines-exceeded`가 하나 더 섰다. `stop log`를 `wait 20 min` 앞(34행)으로 옮겼다. 33행까지의 바이트와 `plan-refused.diag`는 그대로다.
  - `session.hbt`: 그룹 `unlock_with`가 역할 인자 없이 `bus`를 불러 `role-unknown`(7행)과 `call-has-errors`(53행)가 섰다. 역할 인자 `param port rig.bus`를 더하고 몸을 `port.unlock`, 부름을 `call unlock_with port=bus key=…`로 고쳤다(7행부터 한 줄씩 밀렸다).
  - `session.hbt`: `update hb` 아래 `within 1 s full`의 `always`가 지연 없이 동작에 붙어 `window-from-send`가 섰다. 창을 `within 100 ms .. 1 s full`로 고쳤다.

## UI/UX 리뷰 물결 3의 폴더 (`fixtures/s16/`)

계약 변경 UXR-C4([ADR 0072](../docs/adr/0072-ui-review-wave-3.md))가 적은 손 기준을 구현 꾸러미가 손으로 쓴다. 같은 규칙(UTF-8, LF, BOM 없음, 규칙 2)이다.

### s16/control (`hbs_wire.md`의 「UXR-C4」)

| 파일 | 판, 꼴 | 무엇 |
|---|---|---|
| `pack-flow.transcript` | `hbs-transcript 1 control` | 꾸러미 UXR-W3H: `pack.manage`의 `template`과 둔 폴더의 검사 답(`project`, `not_enabled`), 같은 자리의 두 번째와 그 거부(호스트의 이유 두 언어). 다이제스트는 꼴만 맞춘 자리 표시 값, 경로는 `C:/example/…`. 꾸러미 UXR-W3O: `changed`인 팩의 `inspect`와 `changes`(바뀜·더해짐·없어짐 하나씩), 파일별 다이제스트 없는 허용 기록의 같은 `inspect`, `test`와 통과한 답(노트 하나), 실패 하나를 지닌 답(벡터, 단계, 두 언어의 원인, 보낸 바이트와 받은 바이트). `hbs_wire`의 `tests/control/template.rs`와 `tests/control/pack_flow.rs`가 읽고, `hbstudio`의 `tests/uxr_w3o`가 그 교환을 대본으로 재생한다 |
| `pack-flow.lines` | `hbs-lines 1 control` | 꾸러미 UXR-W3O: 주석 `taken`/`refused` 뒤의 팩 검사 결과의 몸. 받는 꼴(모르는 종류의 바뀐 파일과 넘친 수, 넘친 수만, 바이트 없는 실패와 넘친 수, 모르는 판정)과 거절하는 꼴(수 없는 `changes`, `changes` 없는 수, `changed`가 아닌 상태의 `changes`, 종류와 어긋난 다이제스트 셋, 다른 꼴의 다이제스트, 실패가 있는 통과, 16진이 아니거나 빈 바이트). `hbs_wire`의 `tests/control/pack_flow.rs`와 `hbstudio`의 `tests/uxr_w3o`가 읽는다 |
| `permits.transcript` | `hbs-transcript 1 control` | 꾸러미 UXR-W3I: `permit.manage`의 `list`와 그 답(`listed_utc`, 만료 전 허가 `example_permit`과 만료된 허가 `expired_permit`: 장비 둘, 테스트 묶음, 워치독 예외), 만료된 것의 `revoke`와 남은 하나와 `revoked`를 지닌 답, 없는 id `absent_permit`의 `revoke`와 그 거부(`invalid_request`/`permit_unknown`, 호스트의 이유 두 언어). 이름은 가짜, 다이제스트는 꼴만 맞춘 자리 표시 값. `hbs_wire`의 `tests/control/permits.rs`가 읽고, `hbs_engine_client`의 `tests/bench`가 그 교환에 악수를 붙여 재생한다 |
| `values.transcript` | `hbs-transcript 1 control` | 꾸러미 UXR-W3J: `"inspect":true,"values":true`의 디버그 시작, 중단점의 관찰(`bindings`: 값과 출처를 쥔 `let` `supply`, 출처 없는 `loop` `channel`, `empty`인 `current`), 계속과 `running`, 실패의 관찰(`current`의 값, `stopped_by`: `failure`, 11줄, 판정 줄 하나의 값·출처·증거 구간·시계), 정지. 다이제스트는 꼴만 맞춘 자리 표시 값. `hbs_wire`의 `tests/control/values.rs`가 읽고, `hbs_engine_client`의 `tests/live`와 `hbs_runs`의 `tests/runs/values.rs`가 재생한다 |
| `manual-values.transcript` | `hbs-transcript 1 control` | 꾸러미 UXR-W3L: `"values":true`의 수동 읽기와 `readings`(측정한 양 하나, 되읽은 낱말 하나)를 지닌 답, 같은 읽기의 청하지 않은 요청과 앞과 같은 꼴의 답, `values`를 실은 동사와 그 거부(`invalid_request`/`invalid_body`). 값과 경로는 지어낸 것이다. `hbs_wire`의 `tests/control/manual_values.rs`가 읽고, `hbs_engine_client`의 `tests/bench`가 두 읽기에 악수를 붙여 재생하며, `hbs_cli`의 `tests/bench_run/interactive/manual.rs`가 동사 줄을 실제 엔진에 보낸다 |
| `values.lines` | `hbs-lines 1 control` | 꾸러미 UXR-W3J: 주석 `taken`/`refused` 뒤의 몸. 받는 꼴(`missing`의 두 까닭, `sensitive`, `not_known`, `computed_from`, 넘친 수 / `error`와 빈 `verdicts` / `stopped_by` 없는 `at-failure`)과 거절하는 꼴(`inspect` 없는 `values`, `bindings` 없는 `bindings_omitted`, `loop`의 `origin`, `empty`의 `value`, `at-breakpoint`의 `stopped_by`). `hbs_wire`의 `tests/control/values.rs`가 읽는다 |

### s16/store (`hbs_machine_store.md`의 「꾸러미 UXR-W3O」)

| 파일 | 판, 꼴 | 무엇 |
|---|---|---|
| `trust-files.json` | `store_revision` 1 | 허용 기록 둘: 파일별 다이제스트(`file_digests`)가 있는 `example.device`와 없는 `example.old`(그 멤버 전의 꼴). 다이제스트는 꼴만 맞춘 자리 표시 값. `hbs_machine_store`의 `tests/storage`가 읽는다 |

### s16/bench_wizard (`hbs_bench.md`의 「계약 변경 UXR-C4」, ACC-7.40, ACC-7.42)

꾸러미 UXR-W3H. 벤치 설정 마법사가 쓰는 파일의 손 기준이다. 모두 손으로 썼다. 값은 `s9/bench_wizard`의 가짜 값과 문서용 주소다(`EXAMPLE0001`, `EXAMPLE_APPROVED`, `192.0.2.10`). 판 필드는 벤치 공용 층 `schema = 2`(더하기 앞의 판 1 벤치는 `schema = 1`), 로컬 층 `schema = 1`, DUT 프로필 `schema = 1`, `layered.cases`의 `hbs-bench-layers 1`이다. UTF-8, LF, 마지막 LF, ASCII다.

| 파일 | 무엇 |
|---|---|
| `new/board.dut.toml`, `new/desk.bench.toml`, `new/desk.bench.local.toml` | 새 벤치: DUT 프로필(`s9/bench_wizard/board.dut.toml`과 같은 바이트), 공용 층(이름, 장비 `fan`의 드라이버, 배선. 주소와 기대 신원 없음), 로컬 층(`fan`의 주소와 기대 신원) |
| `new/no-expect/` | 기대 신원을 적지 않은 같은 입력의 세 파일. 로컬 층에 `expect` 키가 없다 |
| `add/before/` | 판 1의 벤치(주석과 장비 `fan`, 배선의 줄 끝 주석)와 DUT 프로필(주석, 역할 `cooler`). 로컬 층 없음 |
| `add/after/` | 장비 `fan2`(기대 신원 `serial = "EXAMPLE0002"`)와 역할 `cooler2`를 더한 뒤: 공용 층(`schema = 2`로 올린 줄, `[wiring]` 앞의 `[device.fan2]`, 배선 끝의 `cooler2`. 있는 줄과 주석 그대로), 새 로컬 층, 역할을 더한 DUT 프로필 |
| `add-layered/before/`, `add-layered/after/` | 판 2와 로컬 층이 있는 벤치(`new/`와 같은 바이트)에 기대 신원 없는 `fan2`(TCP 주소)와 `cooler2`를 더한 한 벌. 로컬 층은 끝에 `[device.fan2]`가 붙는다 |
| `layered.cases` | 위 공용·로컬 층을 합친 값과 층의 기대. 꼴은 `s11/bench_layers/layered.cases`와 같고, 벌마다 `[<폴더>]` 줄이 앞에 선다(`new`, `new/no-expect`, `add/after`, `add-layered/after`) |

`hbs_workspace`의 `tests/bench_wizard`가 지은 글과 쓴 바이트를 견주고(새 벤치의 두 언어, 더하기의 두 벌, 줄 비교), `hbs_bench`의 `tests/local_layers`(`the_wizards_hand_layers_keep_this_pcs_values_local`)가 `new/`의 두 층을 복호한다. `hbs_view_bench`의 `tests/setup`이 마법사의 걸음을 지나 저장한 바이트를 `new/`, `add/`와 견준다. `hbstudio`의 `tests/uxr_w3h`는 `add/before/`를 장비 더하기의 입력으로 쓴다.

## 파이썬 명령어셋과 CSV 실행의 폴더 (`fixtures/s17/`)

### s17/python_tests (`hbs_cli.md`의 「꾸러미 PY1」, ADR 0076)

`templates/python_tests`의 명령어셋을 부르는 CSV 테스트를 돌리는 프로세스의 손 대화록(`hbs-transcript 1`)이다. `>`는 호스트가 보내는 줄, `<`는 프로세스가 보내는 줄이고, `@HASH@`는 팩의 다이제스트, `@FOLDER@`는 팩의 폴더다. 읽는 시험은 `hbs_cli`의 `tests/python_tests`다.

| 파일 | 내용 |
|---|---|
| `judged.transcript` | 슬롯에서 보낸 뒤 늦게 청한 기대가 통과하는 테스트, 한계를 넘는 전압을 청하는 테스트 |
| `ended.transcript` | 코드가 예외를 낸 테스트, 프로세스가 죽는 테스트 |
| `silent.transcript` | 전원을 켠 뒤 아무것도 청하지 않고 끝나지 않는 테스트 |
