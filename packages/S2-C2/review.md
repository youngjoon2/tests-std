# S2-C2 검토
- reviewed_commit: 55512b0f2d2b473275b0ef0f4df4d143b17aca83 | base: f216108b91d2c7d0e2390ccb575d15e46602feb7 | verdict: 수정 필요

행별 검토 여섯(d1, d2, d3·e1, e2, f, g)의 결과를 하나로 묶었다. 결함마다 worktree에서 그 자리를 다시 읽어 확인했다. 줄 번호는 따로 적지 않으면 `55512b0`의 것이다.

## 수행한 검증

**행 검토 여섯이 한 것**
- 읽은 것
  - worktree의 AGENTS.md(Rev 14, main과 같다), brief.md, scope.txt.
  - report.md: 머리, 행 g, 부록의 행 d1~f.
  - decisions.md 전체, step0.md 6~7절.
  - 계획: 0~3절, 4절의 계약 23·24·26·29(29b, 29c, 시나리오 글)·30, 5~9절, 10절의 관련 OD.
  - 부록 B의 D-0~D-6과 OD-D 표, 부록 C의 0~3.3.6절.
  - 설계 3장과 14장, ADR 0028의 D와 E.
- 읽은 차이: 일곱 커밋을 행마다 끝까지 읽었다.
  - d1은 59개 경로, d2는 56개 파일, d3은 3298줄, e1은 2911줄, e2는 38개 파일, f는 23개 파일, g는 42개 파일이다.
  - 뒤 행이 앞 행의 파일을 고친 곳은 55512b0에서 다시 보았다.
- 손으로 다시 센 것: `sha256sum`과 `wc -lc`를 썼고, 해시한 블록은 `printf`로 다시 만들어 셌다. 모두 문서, 다이제스트 파일, fixture와 같았다.
  - 예제 파일 여덟과 `example.txt`. 팩 다이제스트의 기대값 넷(`fb83c270…` 포함). ELF 둘의 바이트 표: 두 파일은 96번 바이트만 다르다.
  - std 파일 일곱과 `std.txt`, `digest_std_*()`. 타입 파일 여섯을 `std_*_v1()`과 멤버, 인자, 필드, 안전 선언, 쌍둥이 값까지 견주었다.
  - `ecu_a.sim.toml`(2123바이트, 50줄, `26dd6dc3…e345`)과 5.3절의 범위 열여섯.
  - `registry.txt`의 다섯 블록과 29.2절의 두 값. `std_pack_entry()`. `registry example` 블록의 `pin` 다섯.
  - 데모 파일 여덟, 시나리오 글 넷, 해시한 블록 둘. `hbs_bench` 데모 fixture의 범위 열하나.
- 대조한 것
  - `ecu_a`와 `desk3`에서 손으로 센 범위의 표본.
  - `cycle.hbt`에서 `dut-value-missing`이 나는 전제.
  - `hbs_sim.md` 13.7~13.14절의 기준 표를 타입 파일, 모델, 시나리오 파일에.
  - 검색 표 여덟 행을 23.7절에.
  - `registry_unit_conflict()`의 기대 문제.
  - 시나리오의 기대 경과를 `hbs_sim.md`와 부록 C의 규칙에.
- 하류
  - G 차선의 `hbs_workspace`는 `TomlError::Syntax { .. }`만 쓴다. `hbs_catalog`에 의존하는 G 크레이트는 없다.
  - grep으로 찾은 곳: 바뀐 payload(`safe`, `twin`, `effect`)를 읽는 곳, `Method::parse`와 `class`를 쓰는 곳, `value_fault`에서 `rejected`의 `detail`로 가는 길.
- 로그: `D:\hbstudio-wt\n1\target\gate-d2.log`의 마지막 줄은 `[gate] PASS (core: ...)`다(행 d2 검토가 읽음).

**이 검토가 직접 한 것**
- 결함 확인
  - 아래 결함마다 그 자리를 worktree(55512b0)에서 읽어 사실임을 확인했다. 실패 방식에 적은 입력과 변이는 코드와 시험을 읽어 따라갔고, 돌려 보지는 않았다.
  - F6은 base(`f216108`)의 `arg_from_wire`와 견주었다. F29는 `device::Subscribe`에 필터 인자가 없는 것을 확인했다.
- 범위: `git diff --name-only f216108 55512b0`의 227개 경로를 scope.txt의 `path` 줄과 맞추었다. 범위 밖 경로는 없다. 보호 경로는 범위가 허용한 `tools/policy/wire-fields.txt` 하나다.
- 결정 13절
  - `hbs_plan/tests/cases/mod.rs`에서 바뀐 것은 fixture 레지스트리 두 곳이다. S2-N4a의 두 사례는 그대로다.
  - `hbs_bench/tests/model_findings/mod.rs`는 바뀌지 않았다.
- 더한 src 줄
  - `#[expect(clippy::large_enum_variant)]` 둘과 `unreachable!` 하나(`member_id`)에는 이유가 적혀 있다.
  - 시험 밖의 `unwrap`, `expect`, `todo!`, `dbg!`는 없다.
  - 더한 줄에 private 값이 없다. `1.2.3.4`는 버전 시험의 글이다.
- cargo와 gate는 돌리지 않았다.

**행 검토의 지적 가운데 뺀 것과 이유**
- **d2 F1과 d2 계약 문제 1**(상태 쌍을 `holds`/`releases` 대신 `pair`로 적음).
  - 결정 23절이 "d2 1 (… the `pair` rule …)"을 받아들였다.
  - 보고 부록 d2 503행의 "이 물음은 OD-40이 열어 두었다"는 사실과 다르다. OD-40 (a)는 결정 1절이 받아들였다. 다만 결정 23절 뒤로는 따질 것이 없다.
- **e2 F4**(단위 표 인자와 저장소의 표 바꿈을 잡는 시험이 없음).
  - 이 가지에서는 `with_units`가 골격이라 팩 단위가 든 표를 지을 수 없다. 보고와 `hbs_wire.md` 17.8절이 그렇게 밝혔다.
  - 결정 23절이 e2 요청 5를 S2-N12로 보냈다.
  - 17.6절의 글("1단계의 모든 시험이 제품 표로 돈다")은 사실이다.
- **e2 F5**(묶음 A의 고정 시험 셋, `transcripts`의 단언 하나, `premises` 둘을 W-4 목록 밖에서 고침).
  - 계약 표면이 강제한 변경이다: 부록 C 3.2.2의 `Method` 다섯 갈래와 `ALL: [Method; 13]`.
  - 기대하는 오류 종류와 바이트는 그대로이고, 보고했다. 결정 23절은 `premises` 두 시험을 행 i2로 보냈다.
  - 원인은 W-4 목록이 표면을 따라가지 못한 것이다. 계약의 문제 4로 옮겼다.
- **f F8 (b)**(fixture 레지스트리의 명령을 진짜 본문 `member_commands`가 만듦): 결정 23절이 받아들인 f 요청 7(`hbs_catalog.md` 23.12절)의 9행이 이것이다.
- **f F8 (a)의 `registry_two_dimensions()`**: 결정 23절이 S2-N6에 보낸 `build(parts_two_dimensions(), ..) == registry_two_dimensions()`는 `with_units`가 선언을 거부하면 실패한다. 남는 것(`units_demo()`와 모듈 글)은 g F4와 합쳐 F25로 두었다.
- **결정 23절이 이미 정했거나 꾸러미에 보낸 계약 문제**
  - d2: `Value::Unit`(23절 4), 넘김의 빈틈(16).
  - d3·e1: 건너뜀 규칙(11), `Value::Path`와 `Role`의 철자(5), 머리의 선택과 이미지 해시(6), 기본값 `mask`(7), 사건을 읽는 모델 조건(8), `boot.hbt`의 `reset`(9), `FoldError` 메시지(S2-C3로).
  - e2: "글을 지닌 값"(3), 묶음 A의 모양(2), `data`에서 `as`가 빠진 값(1), `hbs_cli`의 새 글과 `ratings_*` 함수의 넘김(S2-C3로).
  - f: 실행 입력 다이제스트의 이미지(6), `PackPlace` 둘(13), `ProductUnverified`의 낱말(12), 엔진 키워드(14), `member_commands`와 `search`의 진짜 본문(f 7, 23.12절 9·10행), `registry_two_dimensions()`(S2-N6로).
  - g: 워터마크 없는 창 끝(g 8, S2-C3로), D-5.2와 다른 이름과 `parts_demo()`(g 4), `demo.speed` 예(18).
- **합친 것**
  - d1 계약 문제 3(같은 진단의 범위가 15.1절과 25절에서 다름)은 F9에 넣었다.
  - g 계약 문제 5(부록 B D-5.1의 창)는 F30에 넣었다.
  - d2 F4와 g의 "확인하지 못한 것"(데모 타입의 쌍둥이 값)은 F11로 합쳤다.
  - f F8 (a)와 g F4는 F25로 합쳤다.
- **등급**
  - e2 F2는 경미에서 주요로 올렸다(F6). W-1이 지키라는 1단계 답과, 동결한 묶음 A의 답 바이트가 바뀐다.
  - f F3(F5)은 주요로 두었다. 진짜 본문에서 문서가 적은 핵심 규칙을 어떤 시험도 고정하지 않는다.
  - 한 갈래, 또는 손으로 만든 값에서만 닿는 규칙의 시험이 빈 것(F8, F14, F18, F20, F26)은 경미로 두었다.
  - 그 밖은 행 검토의 등급 그대로다.

## 수용 기준 대조

1. **골격, fixture, 진짜 함수의 시험, 자료 파일의 자기 시험, `NotInThisStage`의 자리**: 대체로 충족.
   - 골격과 fixture가 있고 fixture는 값을 준다.
   - 자료 파일 여섯(`example.txt`, `std.txt`, `model.txt`, `registry.txt`, `demo.txt`, `scenarios.txt`)마다 두 크레이트의 자기 시험이 있다. 손으로 다시 센 다이제스트는 모두 맞았다.
   - `NotInThisStage`는 각 문서의 골격 표가 적은 자리에 있다. 다만 `PlaceProblem::NotInThisStage`는 없앨 꾸러미가 그 크레이트를 맡지 않는다(F23).
   - 진짜 본문의 시험에 빈 곳이 있다.
     - `search`의 세기 차례(F5, 주요)
     - `limit`의 차례(F8)
     - `fold`의 `leave` 뒤 경로(F14)
     - `is_stage_one_type`의 `Role`(F18)
     - 받은 이스케이프(F20)
     - `BySafeSide`의 같은 등급, 고정한 major가 없을 때의 `lookup`(F26)
   - 자료 시험은 쌍둥이의 값을 견주지 않는다(F11).
   - 핵심 gate의 PASS는 보고의 출력과 d2의 로그로만 확인했다.
2. **1단계와 1부의 시험**: 충족. 주의할 것이 셋 있다.
   - 고친 시험은 모두 W-3의 모양 맞춤이고 기대값은 그대로다.
   - d3의 `hbs_wire/tests/lines` 한 시험은 결정 11절과 12절의 1이 맡긴 넘김이다. 결정 13절의 두 사례는 건드리지 않았다.
   - 주의 1: e2가 W-4 목록 밖의 시험 여섯을 고쳤다(계약의 문제 4).
   - 주의 2: 행 g의 보고가 고친 1단계 시험 파일 둘을 빠뜨렸다(F31).
   - 주의 3: 시험이 아니라 함수의 답이 1단계 입력에서 바뀐 곳이 하나 있다(F6).
3. **std 팩과 데모 팩**: 충족.
   - 다섯 타입에 쌍둥이가 있고 `raw`는 `twin = "none"`이다(`std_types`).
   - 데모 팩은 코드와 드라이버가 없고 프로젝트 자리에 있다. 다섯 파일이 `parse_toml`로 읽힌다.
   - 타입 데이터의 문제는 F2와 F10이다.
4. **설명 문서**: 대체로 충족.
   - 문서마다 넓힌 표면, 보장, 가정하면 안 되는 것, 이 단계에 없는 것, 출처가 있다.
   - `hbs_record.md`의 옛 182행과 340행은 4.5절의 `as`와 10절의 행으로 고쳐졌다.
   - 빈 곳과 어긋난 곳은 F1(계약 23의 발췌 자리), F3·F4·F22(계약 26에서 답이 없는 입력), 그리고 F7, F9, F12, F13, F15, F16, F19, F27, F28, F29, F30이다.
5. **범위**: 충족.
   - 227개 경로가 모두 범위 안이다.
   - 행 소유 밖의 편집은 각 행의 보고에 적혀 있다: d1의 `models.rs`, d2의 `hbs_files/tests`, e1의 `hbs_simhost/src/text.rs`와 문서 한 줄, e2의 `hbs_simhost`와 `hbs_cli`, g의 `command.rs` 주석.

## 결함

F1 [주요] 행 d1. `crates/hbs_files/src/discover.rs:42`(`DiscoveryProblem::FolderName { folder, id }`), `crates/hbs_files/src/chain.rs:31`(`ChainError::Cycle { names }`), `:33`(`TooDeep { limit }`), `docs/interfaces/hbs_files.md:170`, `:498`.
   어긴 요구:
   - 부록 B D-2.3: "Every `hbs_files` error about the content of a text file carries the excerpt (ACC-2.3)".
   - 같은 절의 시험 목록: "excerpts on `Syntax`, on chain errors and on load problems".
   - 문서의 9절 표(170행)와 27절(498행)은 사슬의 오류와 발견의 문제에 붙는 발췌를 S2-N8에 맡겼다. 그런데 표면에 그 자리가 없고, 28절은 이것을 계획과 다른 점으로 적지 않았다.
   실패 방식:
   - 입력: 제품 자리의 폴더 `std`에 든 `pack.toml`이 `id = "other"`다.
   - 관찰: S2-N8 뒤의 `discover_packs`는 `FolderName { folder, id }`를 낸다. 이 갈래에도, `DiscoveryProblem`의 어느 갈래에도 발췌나 범위가 없다. 그래서 `id` 값 자리의 발췌를 실을 수 없다.
   - 프로필의 `extends` 값에서 생기는 `Cycle`과 `TooDeep`도 같다. `ExtendsForm`만 `excerpt`를 가진다.
   - 결과: 모양을 바꾸는 것은 계약 변경이므로, S2-N8은 27절의 그 항목을 닫지 못하고 멈춘다.
   - 기대: 내용 오류가 발췌를 싣거나, 싣지 않는 문제와 그 이유를 계약이 적은 상태.

F2 [주요] 행 d2. `fixtures/s2/packs/std/types/debugger.type.toml:193-196`(`target_power`의 `power_on` energize, `power_off` de_energize), `:4-12`(안전 위치 `leave`, `halt`, `disconnect`), `docs/interfaces/hbs_catalog.md:881`(17.2절 debugger 행), `:959-965`(21절), 22절 11·12행.
   어긴 요구:
   - 설계 3장의 표: "`target_power`(역할의 `feeds` 레일로 검사)".
   - AGENTS 2절의 1과 6: 선언한 대로만 알고, 없는 것은 없다고 보인다.
   실패 방식:
   - 검사의 근거가 없다: debugger 타입에는 한계 종류(`limit_kinds`)도, 한계에 묶인 인자도, 정격도, `power_on`의 사전 조건도 없다. 그래서 `probe.power_on`을 역할의 `feeds` 레일에 대어 볼 근거가 타입에 없다.
   - 되돌리는 동작이 없다: 16.3절대로 debugger에는 쌍이 없고, 세 안전 위치 가운데 `power_off`를 보내는 것이 없다. 그래서 `probe.power_on` 뒤의 대상 전원은 범위 해제(H2)로도, 실행 끝 안전화로도 내려가지 않는다.
   - 문서가 말하지 않는다: 21절의 "이 단계에 없는 것"과 22절 11·12행은 설계의 검사가 없다는 것도, 안전화가 되돌리지 않는 energize 동작이라는 것도 적지 않는다.
   - 2단계 시뮬레이션은 `target_power`에 쌍둥이 항목이 없어 여기에 닿지 않는다. 그러나 이 타입 파일은 3단계 벤치가 그대로 쓰는 제품 데이터다.
   - 기대: 설계의 검사가 타입에 드러나 있거나, 그 검사의 자리와 때, 그리고 안전화가 되돌리지 않는다는 것이 문서에 이름으로 적힌 상태.

F3 [주요] 행 f. `crates/hbs_catalog/src/parts.rs:44`(`PackPart::digest: Option<Digest>`), `crates/hbs_catalog/src/pack.rs:73`(`PackEntry::digest: Digest`), `docs/interfaces/hbs_catalog.md:1087`(23.2절 `packs()`), `:1135`(23.4절 3), `docs/interfaces/hbs_files.md:562`(29.1절 3).
   어긴 요구: brief의 "추측 금지"(계약이 답을 주어야 하는 입력이다), AGENTS 2절 6.
   실패 방식: 적재기는 나열된 파일 하나를 못 읽으면 `digest: None`인 조각을 준다(29.1절 3). 이 조각에 계약의 답이 없다.
   - (a) 프로젝트 자리 하나에만 그런 팩이 있다. 23.4절의 1~4 어디에도 이 팩을 고를지, `packs()`에 넣을지가 없다. 23.2절은 "매니페스트가 복호되었고 코드가 없는 팩마다 하나"가 `packs()`에 든다고 한다. 넣으려 해도 `PackEntry::digest`에 쓸 값이 없다.
   - (b) 두 자리에 같은 id가 있고 한쪽이 `None`이다. 23.4절 3은 `PackConflict`이고 "`selected: false`로 둘 다 든다"고 한다. 그러나 `None` 쪽의 `PackEntry`를 지을 수 없다.
   - 29.2절의 내용 다이제스트도 고른 팩의 다이제스트로 계산한다.
   - 결과: S2-N6은 다이제스트를 지어내거나 팩을 말없이 빼야 한다.
   - 기대: 그런 조각을 고르는지, `packs()`에 어떤 항목으로 드는지, 내용 다이제스트에서 어떻게 다루는지를 계약이 정한 상태.

F4 [주요] 행 f(행 d2가 넘긴 규칙). `crates/hbs_catalog/src/registry.rs:53`(`RegistryProblem`), `docs/interfaces/hbs_catalog.md:1129-1143`(23.4절).
   어긴 요구:
   - 계약 24가 계약 26에 넘긴 규칙이다. `hbs_catalog.md:856`: "`twin = "none"`은 제품 팩만 쓸 수 있다 … 이 지적은 레지스트리의 문제다(계약 26, 행 f)".
   - 같은 규칙이 22절 16행, 부록 B D-3.2, 보고 부록 d2의 요청 4 (b)에 있다.
   - 21절의 보장: "제품에만 있는 멤버는 `twin = "none"`뿐이다(I14)".
   실패 방식:
   - 입력: 프로젝트 자리 팩의 타입 파일이 `twin = "none"`을 쓴다.
   - 관찰: 23.4절대로 지은 레지스트리는 그 타입을 문제 없이 담는다. `RegistryProblem`에 그 갈래가 없고, 23.4절의 어느 단계도 그것을 보지 않는다.
   - 2단계에서 "제품 팩"이 무엇인지도 정해지지 않았다. 제품 자리의 팩인지, 상태가 `Product`인 팩인지 알 수 없다. std 팩의 상태는 `ProductUnverified`다.
   - 결과: 21절의 보장이 거짓이 된다.
   - 기대: 그 규칙을 어긴 팩 타입이 레지스트리의 문제로 보이는 상태.

F5 [주요] 행 f. `crates/hbs_catalog/src/search.rs:59-80`(`strength`), `crates/hbs_catalog/tests/search/mod.rs:92` 이하(검색 표), `docs/interfaces/hbs_catalog.md` 23.7절 규칙 3.
   어긴 요구: 수용 기준 1("real인 함수마다 시험"), AGENTS 12("시험은 동작이 깨지면 실패해야 한다").
   실패 방식: 다음 변이에서도 `tests/search`의 모든 시험이 통과한다.
   - 변이:
     - `strength`에서 `Segment` 갈래를 지운다. `.`이나 `_` 뒤의 일치가 `Subsequence`가 된다.
     - `Prefix` 갈래를 지운다.
     - `Prefix`, `Segment`, `Subsequence`의 차례를 바꾼다.
   - 통과하는 까닭:
     - `rate` 행의 두 명령은 같은 세기로 함께 내려가므로 id 차례가 그대로다.
     - `START`와 `stops`는 그 필드에 맞는 명령이 하나뿐이다.
     - 빈 질의에서는 모든 id에 `.`이 있어 차례가 같다.
   - 한 필드에서 세기가 다른 두 명령이 맞붙는 행은 `scope.run` 하나이고, 그 행은 "같다"와 "마디 시작"만 견준다.
   - 시험 주석 "Two matches after `.` and `_`"가 말하는 동작도 그 행은 잡지 못한다.
   - 기대: "그것으로 시작한다 > 마디 시작 > 차례대로 나온다"가 바뀌면 실패하는 시험.

F6 [주요] 행 e2. `crates/hbs_wire/src/bodies.rs:329-336`(`ArgValue::read`가 받은 JSON 글을 그대로 지닌다), `crates/hbs_wire/src/device.rs:584-596`(`arg_from_wire`의 `NotOfType.raw`가 `text.to_owned()`), `crates/hbs_simhost/src/session.rs:342-344`, `crates/hbs_simhost/src/text.rs:103`, `docs/interfaces/hbs_wire.md:470`(17.5절), `:486`(17.7절).
   어긴 요구:
   - 계획 W-1: "A widened function keeps its stage-1 result for every stage-1 input".
   - 동결한 묶음 A의 규칙: 결정 2절의 OD-9, 그리고 결정 23절 2의 조건 "while the frozen bundle A transcripts pass unchanged".
   - 17.5절의 "1단계의 모든 입력에서 함수의 답은 넓힘 전과 같다".
   실패 방식:
   - 입력: 1단계 꼴의 `device.invoke`가 `Int` 인자를 `{"value":"\u0031x"}`처럼 표준이 아닌 이스케이프로 적는다. `"a\/b"`도 같다.
   - 넓힘 전(`f216108`): `arg_from_wire`는 값을 풀어 다시 이스케이프한 `"1x"`를 `raw`로 냈다.
   - 지금: 받은 글 `"\u0031x"`를 그대로 낸다.
   - 결과: `hbs-sim.exe`는 그 `raw`를 `rejected`의 `detail`에 넣으므로, 같은 요청에 대한 답의 바이트가 넓힘 전과 다르다.
   - 동결 대화록에는 이런 이스케이프가 없어 시험은 모두 통과한다. 17.5절과 17.7절은 답이 같다고 적는다.
   - 기대: 1단계 입력에 대한 답이 넓힘 전과 같은 상태. 아니면 바뀐 답이 W-1의 예외로 문서와 보고에 적혀 주도 세션의 판단을 받은 상태.

F7 [경미] 행 d1. `docs/interfaces/hbs_bench.md:795`, `:796`, `:813`. 견줄 줄은 `:150`과 `:727`.
   어긴 요구: 수용 기준 4(문서가 표면의 규칙을 바르게 적는다).
   실패 방식:
   - 같은 말 "점으로 한정한 이름"을 두 뜻으로 쓴다.
     - 150행("타입 이름(점으로 한정한 이름 포함)")과 727행(벤치의 `driver`, 점이 반드시 있다)에서는 점이 든 이름만 뜻한다.
     - 795, 796, 813행은 맨 이름도 받아야 하는 자리를 "점으로 한정한 이름이 아니면 `name-invalid`"로 적는다: `hbstudio.toml`의 `[pack]`·`[type]` 키, 매니페스트의 `id`.
   - S2-N7이 글자대로 구현하면 이 꾸러미의 자료 파일을 `name-invalid`로 거부한다.
     - `fixtures/s2/example/hbstudio.toml`의 `supply = 1`
     - std와 데모 매니페스트의 `id = "std"`, `id = "demo"`
     - 데모 프로젝트의 `demo = "=0.1.0"`
   - 그러면 `project_example()`과 어긋난다.
   - 기대: 규칙의 글이 계약의 자료 파일이 담은 꼴을 받는다.

F8 [경미] 행 d1. `crates/hbs_bench/src/profile.rs:204-226`(`DutProfile::limit`), `crates/hbs_bench/tests/dut_values/mod.rs:197-247`, `docs/interfaces/hbs_bench.md:109`.
   어긴 요구: AGENTS 12. 3절은 "손으로 만든 값에서는 2번의 답이다"라고 적는다.
   실패 방식: 손으로 만든 역할에 대해 다음 두 변이를 잡는 시험이 없다.
   - 역할에 `feeds = vbat`과 `limits`의 `voltage → lim`이 함께 있다. 문서대로면 `Bound(origin "limit.lim.max")`다. `feeds`를 먼저 보는 변이는 `rail.vbat.max`를 준다.
   - 같은 역할의 `limits`가 `voltage`를 없는 한계에 묶는다. 문서대로면 `Unbound`다. `feeds`로 넘어가는 변이는 레일의 묶음을 준다.
   - 지금 있는 없는-한계 사례 `ghost`는 `feeds`가 묶지 않는 종류라서 두 번째 변이를 잡지 못한다.

F9 [경미] 행 d1. `docs/interfaces/hbs_bench.md:695`(17절: "빈 사슬(`&[]`)은 값도 진단도 없다"), `:580`(15.1절: `resolve_profile`의 골격 범위 `0..0`), `:857`(25절: `not-in-this-stage`의 범위는 "뿌리 표").
   어긴 요구: AGENTS 2절의 2와 6(없는 값은 이유와 함께 보인다), 수용 기준 4(한 진단의 범위는 한 규칙이다).
   실패 방식:
   - S2-N7 뒤 `resolve_profile(&[])`는 `Decoded { value: None, diagnostics: [] }`다. 부른 쪽은 값도 이유도 보지 못한다.
   - 지금의 골격은 같은 입력에 `not-in-this-stage`를 보인다. 이 규칙은 보이던 답을 말없는 답으로 바꾼다.
   - 그 골격 진단의 범위를 15.1절은 `0..0`, 25절은 "뿌리 표"라고 적어 두 절이 다르다.
   - 기대: 값이 없으면 지적이 있고, 한 진단의 범위를 두 절이 같게 적는다.

F10 [경미] 행 d2. `fixtures/s2/packs/std/types/supply.type.toml:67-69`(`clear_trip` energize, 쌍 없음), `:127-128`(쌍둥이 `set = { output = "on" }`), `relay.type.toml:30-34`(`pulse` energize, 쌍 없음), `:50-52`(`closed` 뒤 `{width}`가 지나면 `open`), `docs/interfaces/hbs_catalog.md:657` 이하(16.3절).
   어긴 요구:
   - 16.3절은 보유가 쌍의 소속에서만 온다고 하면서, 출력을 켠 채로 두는 energize 동작을 쌍 밖에 둔 이유를 적지 않는다.
   - 21절은 "`pair`가 없는 동작은 아무것도 잡지 않는다고 확인되었다"를 가정하지 말라고만 한다.
   실패 방식:
   - supply: 시뮬레이션 실행의 한 테스트가 `main.on`, `main.off`, `main.clear_trip`을 차례로 부른다. 쌍둥이 출력은 `on`인데 보유가 없다. 테스트 끝에 H2의 해제가 없어 `release = engine` 줄이 없고, 다음 테스트가 출력이 켜진 채로 시작한다.
   - relay: `safe = "closed"`인 역할이 `pulse width=10 ms`를 부른다. 10 ms 뒤 그 역할의 energize 쪽인 `open`에 남고 보유가 없다.
   - 기대: 출력을 켠 채로 두는 energize 동작이 보유를 만들거나, 문서가 그 예외와 이유를 적은 상태.

F11 [경미] 행 d2(행 g의 데모 타입도). `crates/hbs_catalog/tests/std_files/mod.rs:474-556`(`check_twin`), `docs/interfaces/hbs_catalog.md:941` 이하(19.3절).
   어긴 요구: 수용 기준 1("자료 파일마다 자기 시험"), AGENTS 9절의 시험 질.
   실패 방식:
   - 쌍둥이에서 파일과 fixture를 견주는 것은 항목 이름, 개수, 표의 키·값 타입뿐이다.
   - 견주지 않는 것: 상태의 처음 값, `set`·`put`·`emit`·`later`의 식, 읽기의 `value`, 정격의 min/max, 규칙의 조건.
   - 예: fixture의 `ocp` 처음 값을 `amps(50, 0)`으로 바꾸거나, debugger 파일의 `"memory[{addr}] & {mask}"`를 `"memory[{addr}]"`로 바꾼다. `std.txt`를 맞춰 고치면 모든 시험이 통과한다. 데모 타입의 `0 rpm`, `stopped`, 정격 `5000 rpm`도 같다.
   - `hbs_sim/tests/premises_s2`와 `hbs_sim.md` 13.6~13.14절의 기준 표는 fixture로 돈다. 그래서 시뮬레이터 시험과 제품이 복호할 파일이 S2-N6까지 어긋난 채로 남을 수 있다.
   - 기대: 파일과 fixture의 쌍둥이 값이 다르면 실패하는 자료 시험.

F12 [경미] 행 d2. `docs/interfaces/hbs_catalog.md:618`(`Param::filter`), `:620`(`Reading::params`: "사건에서는 필터 인자"), `fixtures/s2/packs/std/types/console.type.toml:36-44`(`number`), 22절 8행.
   어긴 요구: 문서의 일관성. 부록 B D-3.2("on an event each parameter has `filter`")와 다른 점은 22절에 적는다.
   실패 방식:
   - 파생 사건 `console.number`에는 필드가 없고, 필터가 아닌 인자 `pattern`과 `unit`이 있다.
   - 16.1절대로 사건의 인자를 필터로 다루는 구현(S2-N6, S2-N9a, S2-N14)은 좁힐 필드가 없는 이 두 인자를 거부하거나 잘못 묶는다.
   - 22절 8행은 `unit` 인자가 값의 단위라는 것만 적는다. `pattern`의 뜻과 부록과 다른 점은 적지 않는다.
   - 기대: 파생 사건의 필터 아닌 인자가 무엇인지 적고, 부록과 다른 점을 22절에 올린 문서.

F13 [경미] 행 d2. `docs/interfaces/hbs_catalog.md:863`(16.12절).
   어긴 요구: 문서의 정확성. W-2의 "부분을 뺀 복호가 없다"를 시험이 고정하는 것.
   실패 방식:
   - 이유가 틀렸다: 문서는 여섯 파일이 "그룹이 있어서 `not-supported-yet`"이라 복호되지 않는다고 적는다. 그런데 `raw.type.toml`에는 그룹이 없다. 이 파일이 거부되는 까닭은 `safe = "none"`, `twin = "none"`, `output`, `type = "bytes"`다.
   - 시험이 없다: 여섯 파일을 1단계 `decode_type`으로 돌려 `value == None`을 보는 시험이 없다. `tests/decode`는 1단계 파일만 본다.
   - 결과: 1단계 복호기가 바뀌어 한 파일이 일부를 뺀 값을 내도 모든 시험이 통과한다.
   - 기대: 파일마다 맞는 이유, 그리고 그 답을 고정하는 시험.

F14 [경미] 행 d3. `crates/hbs_record/src/fold.rs:240-247`(`Leave` 갈래의 `|| later_path(&leave.step)`), `crates/hbs_record/tests/later_forms/mod.rs:144-242`.
   어긴 요구: AGENTS 9절의 시험 질. 보고는 "`of_a_later_form`의 조건 하나를 빼면 그 사례가 실패한다"고 적었다.
   실패 방식:
   - 단계 경로에 뒤 마디가 든 `leave` 줄의 사례가 없다. 예: scope `test`, flow `ran_to_end`, path `[file, test:1, step:1]`.
   - `Leave` 갈래의 `|| later_path(&leave.step)`를 지운 변이에서 그 줄은 6.4절의 `NotInThisStage { n }` 대신 `Misplaced { n }`으로 접힌다. 그래도 시험은 모두 통과한다.
   - `enter`, `action`, `read`, `wait`, `verdict`의 뒤 경로 사례는 있다.

F15 [경미] 행 d3. `docs/interfaces/hbs_schema.md:586`, `crates/hbs_wire/src/line_read.rs:116`.
   어긴 요구: AGENTS 10절(범위 밖에서 바꿀 것은 보고서에 요청한다), 정직성 1.
   실패 방식:
   - `hbs_schema.md` 586행은 지금도 "`hbs_wire`의 기록 줄 읽기는 … 넷만 받고, `step:<k>`, `call:<line>`, `iter:<i>`는 `WrongType { field: "path" }`로 거절한다"고 적는다.
   - 행 d3 이후의 코드는 `ScopeSeg::parse`의 일곱 마디를 모두 받는다.
   - 이 문서를 믿는 호출자는 `"path":["file","test:1","step:1"]`인 줄에서 `WrongType`을 기대하지만, 실제로는 `ScopeSeg::Step(1)`을 받는다.
   - `hbs_schema.md`는 범위 밖이다. 그러나 이 문장은 행 d3의 요청에도, 꾸러미 보고에도, 결정 23절에도 없다.

F16 [경미] 행 d3. `docs/interfaces/hbs_record.md:195`(`enter`의 `iter`), `:204`(`let` 줄), `crates/hbs_record/src/event.rs:309`, `:807-818`(`LetEvent`).
   어긴 요구: 수용 기준 4. 넓힌 줄의 꼴은 이 문서가 정하고, S2-N12와 행 j1은 이 문서를 보고 쓴다.
   실패 방식:
   - `iter.index`가 1부터라는 것은 Rust 주석에만 있다.
   - `let` 줄의 멤버는 `reading` 하나인데, `LetEvent`는 `role`과 `reading`을 따로 가진다. `subscribe`와 `resource`의 행과 달리 철자(`<role>.<reading>`)를 적지 않았다.
   - 결과: 문서만 읽은 S2-N12와 j1은 둘째 반복을 `"index":1`로 쓸지 `2`로 쓸지, `let`의 `reading`을 `"voltage"`로 쓸지 `"main.voltage"`로 쓸지 정할 수 없다. 기준 기록과 코덱이 서로 다른 꼴로 갈릴 수 있다.

F17 [경미] 행 e1. `crates/hbs_bench/tests/ecu_a_model/mod.rs:323-384`(`the_rules_hold_what_the_scenarios_need`), `fixtures/s2/example/duts/ecu_a.dut.toml:43-44`.
   어긴 요구: 계획 1.2절("the memory value at the address ecu_a's [identify] reads"), 그 시험의 주석, AGENTS 9절.
   실패 방식:
   - 시험은 프로필 `[identify]`의 비교 값(0xEC0A0001)은 견준다. 그러나 읽는 주소는 프로필에서 꺼내지 않고, 모델 글에서 `key = "0x1FFF0000"`을 글자로 찾을 뿐이다.
   - 입력: `ecu_a.dut.toml`의 `[identify]`가 `addr=0x1FFF0004`로 바뀐다.
   - 관찰: 시험은 통과한다. 그때 S2의 신원 읽기는 `M3`이 쓴 열쇠와 어긋나 `Done { [] }`를 받고, 파괴 동작이 거부된다.
   - 기대: 프로필의 주소와 모델의 `put` 열쇠가 어긋나면 실패하는 시험.

F18 [경미] 행 e1. `crates/hbs_sim/tests/twin_forms/mod.rs:115-150`. 대상은 `crates/hbs_sim/src/setup.rs:297`(`is_stage_one_type`).
   어긴 요구: `hbs_sim.md` 4.6절(`Bytes`, `Address`, `Path`, `Image`, `Role`, `Unit` 인자는 단계 거부), AGENTS 9절.
   실패 방식:
   - 시험의 값 타입 목록에 `ValueType::Role(_)`이 없다.
   - `is_stage_one_type`에 `Role`을 더하는 변이에서, 역할 인자를 가진 동작에 쌍둥이 항목이 있는 세계가 `NotInThisStage` 없이 지어진다. 그래도 시험은 통과한다.

F19 [경미] 행 e2. 코드는 `crates/hbs_run_store/src/store.rs:133-136`(문서 주석), `:162-166`(처음 머리 줄을 그 머리의 표로 쓴다), `crates/hbs_run_store/src/read.rs:32-44`. 문서는 `docs/interfaces/hbs_run_store.md:86`(5절 4), `:184`(13절 13행), `docs/interfaces/hbs_wire.md:398`(16절 30행).
   어긴 요구: 수용 기준 4(문서가 표면의 동작을 적는다), `hbs_run_store.md` 8절 5(쓰는 쪽과 읽는 쪽이 한 규칙이다).
   실패 방식:
   - 세 자리의 규칙이 다르다.
     - `RunStore::append`는 처음 쓰는 머리 줄을 그 머리로 지은 표로 encode한다. 코드 주석도 "that header line is written with its own table"이다.
     - 문서 셋은 "그 머리 줄과 그 앞의 줄은 제품 표"라고 적는다.
     - `read_run`은 그 머리 줄을 제품 표로 읽는다.
   - 지금은 머리 줄에 양이 없어 바이트가 같다. 그러나 문서를 보고 구현하는 S2-N12와 S2-N13이 읽는 규칙과 코드의 규칙이 다르다.
   - 머리 줄에 그 머리가 선언한 단위의 양이 드는 판이 오면, `append`가 쓴 줄을 `read_run`이 `WrongType { field: "unit" }`으로 거절한다.
   - 기대: 저장소, `read_run`, 두 문서가 머리 줄에 같은 표를 쓴다.

F20 [경미] 행 e2. `crates/hbs_wire/tests/bundle_b/mod.rs:368-377`.
   어긴 요구: AGENTS 12, `hbs_wire.md` 17.5절의 "이스케이프도 그대로 … 다시 쓰면 받은 바이트다".
   실패 방식:
   - 주석은 "escapes included"를 확인한다고 하지만, 입력 `"value":"2"`에는 이스케이프가 없다.
   - `ArgValue::read`가 받은 글을 풀고 다시 이스케이프한 `RawJson`을 지니는 변이는 세 곳을 모두 통과한다: 이 시험, `tests/generated`(serde_json의 표준 이스케이프만 만든다), 1단계 기준(인자 값에 이스케이프가 없다).
   - 기대: 받은 이스케이프가 남지 않으면 실패하는 시험.

F21 [경미] 행 f. `docs/interfaces/hbs_catalog.md:1134-1135`(23.4절 2~3).
   어긴 요구: 설계 4장("두 위치에 같은 id가 다른 내용으로 있으면 충돌로 보고한다"), 23.9절("아무것도 말없이 이기지 않는다").
   실패 방식:
   - 입력: 제품 자리에 `run`을 선언한 팩 P가 있고, 프로젝트 자리에 바이트가 다르고 코드가 없는 같은 id의 P가 있다.
   - 2단계가 코드 있는 P를 먼저 빼고(`PackHasCode`), 3단계는 남은 조각만 id로 묶는다.
   - 관찰: `PackConflict`가 없고, 프로젝트의 P가 `selected: true`로 선언을 낸다.
   - 2단계의 제품 자리에는 std만 있으므로 지금은 시험 입력에서만 생긴다.
   - 기대: 같은 id에 다른 내용이면 충돌로 보이고, 어느 쪽도 고르지 않는다.

F22 [경미] 행 f. `docs/interfaces/hbs_catalog.md:1137-1139`(23.4절 5~7), `:1143`(문제의 차례).
   어긴 요구: brief의 "추측 금지"(계약 안의 빈 곳과 모순).
   실패 방식: 다음 입력에서 S2-N6이 답을 지어내야 하고, 두 구현이 다른 레지스트리를 낼 수 있다.
   - (a) 7단계: 그룹 명령 파일에 "이름이 id의 마지막 조각인 `group` 줄"이 없거나 둘 이상일 때의 답이 없다. 그것을 적을 문제 갈래도 없다.
   - (b) 문제의 차례 "팩마다(id 차례 …)": `manifest`가 `None`이라 id가 없는 조각의 문제를 어디에 둘지 정하지 않았다.
   - (c) 꼴이 틀린 `[unit.<기호>]` 선언에 대해 두 문장이 다르다. 5단계는 "그 지적은 6의 복호가 낸다"고 하고, 6단계는 "선언 표 `[unit.<기호>]` 자체에는 지적이 없다"고 한다.

F23 [경미] 행 f. `crates/hbs_catalog/src/parts.rs:157`(`PlaceProblem::NotInThisStage`), `docs/interfaces/hbs_files.md` 29.5절, 계획 7.2절.
   어긴 요구: AGENTS 10("`NotInThisStage`는 단계 끝에 남지 않는다"), 계획 7.2("The last package of each crate removes that crate's NotInThisStage", 물결 꾸러미는 자기 크레이트만 고친다).
   실패 방식:
   - 이 갈래는 `hbs_catalog`에 있지만, 그것을 쓰는 골격은 `hbs_files::load_registry`다.
   - `hbs_catalog`의 마지막 꾸러미는 S2-N6(물결 2a)이다. 그때는 S2-N8의 골격이 아직 이 갈래를 쓰므로 S2-N6은 지울 수 없다.
   - 29.5절은 제거를 S2-N8에 맡겼지만, S2-N8의 범위는 `hbs_files`다.
   - 결과: 지금 계획의 범위대로라면 단계 끝에 이 갈래가 남는다.

F24 [경미] 행 f. `crates/hbs_catalog/src/parts.rs:121`(`PartProblem::NotListed`), `docs/interfaces/hbs_files.md:563-564`, 29.5절.
   어긴 요구: AGENTS 10(쓰지 않는 코드를 남기지 않는다), 한 규칙에는 주인이 하나다.
   실패 방식:
   - `decode_manifest`는 `files`에 나열되지 않은 `[[type]]`과 `[[command]]` 경로에 error인 `file-not-listed`를 낸다(`hbs_bench.md` 24절, 851행). 진단이 있으면 값을 내지 않는다.
   - 그래서 그런 팩은 `Manifest { diagnostics }`와 `manifest: None`이 된다. 29.1절의 "나열되지 않았으면 `NotListed`"에 닿는 입력이 없다.
   - 29.5절이 S2-N8에 요구한 "나열되지 않은 타입 파일" 사례는 `NotListed`를 낼 수 없다.

F25 [경미] 행 g(행 f의 fixture도). `crates/hbs_catalog/src/fixtures/demo.rs:97-99`(`units_demo()`가 `with_units`의 문제를 `_`로 버린다), `crates/hbs_catalog/src/fixtures/registry.rs:366-369`(`registry_two_dimensions()`도 같다), `crates/hbs_catalog/src/fixtures/mod.rs:38-39`.
   어긴 요구: fixture 규칙(계획 C-2, AGENTS 12), 문서가 참일 것.
   실패 방식:
   - 모듈 글이 틀렸다: 다른 크레이트의 표 함수를 부르는 fixture가 `registry_two_dimensions` 하나라고 적는데, `units_demo()`도 그 함수를 부른다.
   - 문제를 삼킨다: `units_demo()`는 `with_units`의 문제를 버리고, 병합 뒤 그 표에 `rpm`이 드는지 보는 시험이 없다(보고의 "남은 것").
   - 결과: 선언이 거부되면 `units_demo()`와 `registry_demo()`는 말없이 제품 표만 가진다. `demo-pack.md` 7절은 "제품 단위 표와 `rpm`"이라고 하는데, 무엇도 실패하지 않는다.
   - `registry_two_dimensions()`는 결정 23절이 S2-N6에 보낸 `build(..) == registry_two_dimensions()`가 잡는다.
   - 기대: 모듈 글이 그 함수를 부르는 fixture를 모두 들고, 버린 문제가 어딘가에서 드러나는 상태.

F26 [경미] 행 f. `crates/hbs_catalog/src/command.rs:158-168`(`verb_command`의 같은 등급 갈래), `crates/hbs_catalog/src/registry.rs:189-199`(`lookup`의 고정 갈래).
   어긴 요구: AGENTS 9절, 수용 기준 1.
   실패 방식: 다음 두 변이에서도 시험이 모두 통과한다.
   - `BySafeSide`의 두 등급이 같을 때 하나로 줄이는 갈래를 지워 `[c, c]`를 낸다. std 타입에는 두 등급이 같은 `BySafeSide`가 없다.
   - 고정한 major의 타입이 없을 때, 고정을 무시하고 1단계 답(`Ambiguous`나 다른 major의 `Found`)을 낸다. `registry_pinned`에는 고정한 major가 있다.

F27 [경미] 행 f. `crates/hbs_catalog/src/command.rs:148-153`(`group_command`의 반환 `Result<CommandDef, GroupCommandError>`와 갈래 `NotAGroup`), `crates/hbs_catalog/src/registry.rs:261`(`units_of(&self, dimension: &Dimension)`), `docs/interfaces/hbs_catalog.md` 23.12절.
   어긴 요구: brief의 "시그니처는 계획대로 쓴다. 바꾼 곳은 가장 작게 바꾸고 보고서에 적는다".
   실패 방식:
   - 부록 B의 시그니처는 `group_command(..) -> CommandDef`, `units_of(&self, dimension: Dimension)`이다.
   - 23.1절의 표면은 바뀐 시그니처를 보인다. 그러나 23.12절과 보고의 "계획과 달라진 곳"은 `Group`→`Node`만 적었다.
   - 결과: 주도 세션의 확인 목록에 두 바뀜이 없다.

F28 [경미] 행 f. `docs/interfaces/hbs_files.md` 29절(526~640행).
   어긴 요구: 수용 기준 4(보장, 호출자가 가정하면 안 되는 것).
   실패 방식:
   - 계약 26의 `hbs_files` 몫(`load_registry`, `registry_content_digest`, `run_inputs_digest`)에는 보장과 가정하면 안 되는 것의 글이 없다. 25절(계약 23)이 발견과 적재의 일부만 덮는다.
   - 다음을 가정하지 말라는 글이 없다.
     - 조각의 팩이 고른 팩이거나 허용된 팩이다.
     - 내용 다이제스트가 고르지 않은 팩을 덮는다.
     - 실행 입력 다이제스트가 그 실행을 다시 만드는 데 필요한 입력(이미지, 벤치 파일)을 모두 덮는다.
   - 29.3절의 한 줄만 이미지와 벤치 파일이 줄에 없다고 말한다. `hbs_catalog.md` 23.9절에는 이런 절이 있다.

F29 [경미] 행 g. `docs/interfaces/hbs_record.md:598`(16.2절 "파일 준비" 행).
   어긴 요구: 계약 29의 시나리오 기대 경과는 같은 계약의 규칙(B5, E1, V3)과 `hbs_sim.md` 22행("호출은 시간을 움직이지 않는다")에 맞아야 한다.
   실패 방식:
   - 문서는 "모델 `M7`, `M8`의 프레임은 구독이 없어 전해지지 않는다(B5)"고 적는다. 실제 경과는 이렇다.
     1. `main.on`(시각 0)에서 `M7`은 곧 프레임을 내고, `M8`은 100 ms 대기에 든다(`hbs_sim.md` 698행).
     2. 파일 준비, `let idle`, `ign.close` 사이에 `sim.advance`가 없다. 그래서 `bus.frame`의 구독(E1, 창 둘의 `never bus.frame id=0x7FF`)은 시각 0에 선다.
     3. 구독에는 필터가 없다(`device::Subscribe`에 인자가 없다). 그래서 `M8`의 `0x123`은 100 ms에 그 스트림으로 온다.
     4. V3대로 `sim.advance`가 100 ms에서 멈추고, 기록에 `event` 줄이 남는다.
   - 판정은 바뀌지 않는다. 그 항목은 판정 구간 앞이고 필터에도 맞지 않는다.
   - 결과: 이 글대로 행 j1, j2가 기준 기록과 대화록을 쓰면 S2-N16b에서 실제 시뮬레이터의 출력과 어긋난다.
   - 기대: `M7`만 전해지지 않고 `M8`의 프레임은 전해져 기록된다고 적은 문서.

F30 [경미] 행 g. `fixtures/s2/demo/tests/fan.hbt:14-15`, `docs/interfaces/demo-pack.md` 3.7절(101행 이하)과 9절.
   어긴 요구: 설계 6.9절과 부록 A(창 안에서 레벨을 범위로 보는 `expect`에 `for`가 없으면 경고 `needs-hold`). 기대 경과는 계약 25의 진단까지 적어야 한다.
   실패 방식:
   - `within 1 s` 아래의 `expect cooler.speed in 1100 rpm .. 1300 rpm`(`speed`는 레벨)이 바로 그 꼴이다. 계약 25가 붙으면 `hbs check`와 `hbs run`이 `demo_fan`에 `warning[needs-hold]`를 낸다.
   - `demo-pack.md` 3.7절과 9절, 보고 어디에도 이 경고가 없다. 기대 경과는 "첫 표본에서 통과, 종료 코드 0"뿐이다.
   - 같은 행이 `suite`에서는 `for 200 ms`로, `stream_faults`에서는 `0 s ..`로 경고를 피했다.
   - 이 꼴의 출처는 부록 B D-5.1("a window that expects `cooler.speed` in a range")이다.
   - 기대: 바깥 팩 증명 시나리오가 경고 없이 정적 검사를 지나거나, 그 경고가 시나리오의 기대 진단으로 적힌 상태. 그 진단은 stderr 기준을 쓰는 S2-N16b와 행 j1의 입력이다.

F31 [경미] 행 g. `D:\hbstudio-wt\coord\packages\S2-C2\report.md:116`.
   어긴 요구: 수용 기준 2("고친 시험마다 … 보고서에 적는다"), AGENTS 8절의 보고 형식.
   실패 방식:
   - 보고는 "g: 2부의 시험 파일과 시험 뿌리만 고쳤다"고 적는다. 실제로는 1단계 시험 파일 둘에 더했다.
     - `crates/hbs_files/tests/fixture_files/mod.rs`(S1-C에서 생김): 가져오기를 다시 쓰고 시험 `the_scenario_texts_have_the_digests_of_scenarios_txt`를 더했다.
     - `crates/hbs_files/tests/support/mod.rs`(S1-7에서 생김): `DigestBlock`과 `digest_blocks`를 더했다.
   - 기존 기대값은 그대로다.
   - 같은 줄의 "(16.9절)"도 틀렸다. 바뀐 쌍 목록의 규칙은 16.3절이다.
   - 기대: 손댄 1단계 시험 파일을 그 사실과 함께 나열한 보고.

## 계약의 문제

1. **`find_project`와 상대 경로**(행 d1). `hbs_files.md` 352행, `src/project.rs:24-42`.
   - 계획의 "bounded by the path's own length"를 글자대로 따르면, 같은 파일의 프로젝트가 경로를 쓴 꼴과 현재 폴더에 따라 달라진다.
     - 현재 폴더가 `<example>\tests`이고 `find_project("boot.hbt")`를 부른다. `<example>\hbstudio.toml`이 있는데도 `Ok(None)`이다. 프로젝트 팩 `acme.relay8`도 고정도 없다.
     - 현재 폴더가 `<example>`이고 `tests\boot.hbt`로 부른다. 답은 `Ok(Some(""))`, 곧 빈 경로다.
   - 25.2절은 절대 경로를 주라고 말하지 않는다.
   - 계약 50의 호출자가 무엇을 넘길지, 문서가 무엇을 보장할지 정해야 한다.
2. **설계 14장 바이트 시험과 단계 끝 문서 손질**(행 d1, e1).
   - `hbs_bench/tests/example/mod.rs:57-87`과 `tests/ecu_a_model/mod.rs:22-39`는 설계 14장의 TOML 블록을 차례 번호로 꺼내, 이 꾸러미가 더한 줄을 붙여 견준다.
   - 결정 23절은 d1 1(다른 줄과 `hbstudio.toml` 예)과 e1 9(모델의 규칙)를 단계 끝 문서 손질로 보냈다. 그 손질이 설계 14장을 고치면 이 시험들이 실패한다. 예를 들어 `replace`가 `bus = "can1"`을 두 번 넣고, 새 블록이 블록 번호를 민다.
   - 그래서 "문서만"의 손질이 `hbs_bench` 시험도 고쳐야 한다.
3. **W-5와 다이제스트 파일의 경로 열**(행 d2, f).
   - 다이제스트 파일의 관례대로 `std.txt`의 경로 열은 저장소 경로 `fixtures/s2/packs/std/…`다.
   - 그 경로를 견주는 시험이 셋 있다: `hbs_catalog/tests/std_files/mod.rs:27-`의 `files()`, `hbs_files/tests/std_pack_files/mod.rs:52`, `hbs_files/tests/registry_digests/mod.rs:202`.
   - W-5는 "no test names the staged path"이고, 전환 꾸러미 S2-CX는 "changes no test expectation"이다.
   - S2-CX가 `std.txt`와 이 시험들을 고쳐도 되는지 정해야 한다.
4. **W-4 목록과 부록 C 3.2.2**(행 e2).
   - 부록 C는 `Method`(`#[non_exhaustive]`가 아니다)에 갈래 다섯과 `ALL: [Method; 13]`을 더한다. 이것이 1단계 시험이 박아 둔 답(`Method::parse("device.subscribe") == None`, `ALL`이 여덟)을 바꾼다.
   - W-1과 W-4 목록은 이것을 빠뜨렸다.
   - 행 e2는 멈추지 않고 다음을 고친 뒤 보고했다: `hbs_wire/tests/pin` 셋, `tests/transcripts`의 단언 하나, `hbs_simhost/tests/premises` 둘. 기대하는 오류 종류와 바이트는 그대로다.
   - 이것이 수용 기준 2에 맞는지는 주도 세션이 정한다.
5. **발견의 문제를 자리로 옮기는 규칙**(행 d1, f).
   - `DiscoveryProblem`은 경로만 가진다(`Unreadable { path }`, `TooMany { place: PathBuf }`). `PlaceProblem`은 `PackPlace`를 요구한다.
   - `discover_packs`는 두 자리의 문제를 한 목록으로 준다(`hbs_files.md` 29.1절 2).
   - 그래서 적재기는 어느 자리의 문제인지 경로로 짐작해야 한다. 같거나 겹친 경로가 두 자리로 주어지면 답이 없다.
   - F1과 같은 표면이다.
6. **전형 지연의 자리**(행 d2).
   - 계획 4절은 `Timing::typical`, 부록 B D-3.1은 "`Timing` 옆"이다.
   - brief는 "시그니처는 계획대로"라고 하는데, 행 d2는 부록을 따라 `Verb::typical`로 했다(22절 3행).
   - 결정 23절은 이 행을 따로 다루지 않았다.
7. **`safe-word-unknown`의 두 뜻**(행 d2).
   - 이 철자가 두 크레이트에서 쓰인다.
     - `hbs_catalog`(16.11절): `safe.default`가 위치가 아니다.
     - `hbs_plan`(`hbs_bench.md` 638행이 예고, 계약 25): 역할의 낱말이 타입의 위치가 아니다.
   - 결정 9절 행 b의 9(행 h1이 두 크레이트의 같은 철자를 가르는 법을 적는다)와 같은 종류다.
8. **`ratings`의 전송 꼴**(행 e2).
   - 행 e2는 한계 종류를 키로 하는 객체 {`min`?, `max`}로 했다. 부록 B OD-D-10 (a)는 요소 꼴 `{ kind, min?, max }`다.
   - 결정 23절은 두 함수의 넘김만 S2-C3에 보냈다.
   - 행 i1, i2가 이어받기 전에 꼴의 확인이 필요하다.
9. **`with_units` 문제의 자리**(행 e2).
   - 저장소와 `read_run`은 `unit_table`이 주는 `with_units`의 문제를 버린다(`hbs_run_store.md` 13절 14행).
   - 계획은 그 문제를 둘 자리를 정하지 않았다.
   - 이 판에서는 머리에 `units`를 쓸 수 없어서 지금은 닿지 않는다.
10. **`MAX_SCOPE_DEPTH`**(행 d3, f). 결정 23절이 d3 7을 S2-C3로 보냈다. 그 지시에 아래 셈이 함께 가야 한다.
    - 설계 6.4절의 문법에서 `step`과 `repeat`/`for each`는 번갈아 겹칠 수 있다. 그래서 `MAX_DEPTH` 16 안에서 한 파일은 약 15겹의 범위를 연다.
    - `MAX_CALL_DEPTH` 8의 그룹 호출이 겹치면 대략 15 + 8×15겹이다. 호출 4겹이면 이미 64를 넘는다.
    - 행 f의 컴파일 때 단언(`hbs_files/tests/registry_load/mod.rs:19`, `MAX_SCOPE_DEPTH >= MAX_CALL_DEPTH`)과 `hbs_catalog.md` 1204행("이보다 얕지 않다")은 다른 양을 견준다. 그래서 d3 7의 답이 아니다.
11. **시나리오 글을 고칠 행**(행 g).
    - 계획 7.1절은 행 j1이 시나리오 글 넷을 고치고 그 fixture만 다시 내게 한다("nothing else of an earlier row"). S2-C3의 계획 범위에는 `hbs_record.md`가 없다.
    - 행 g는 그 글의 바이트, 줄, sha256 표(16.1절)와 줄별 기대 경과(16.2~16.4절)를 `hbs_record.md`에 두었다. 결정 23절이 g 6으로 받아들였다.
    - j1이 글을 고치면 이 절이 낡는데, j1은 그 절을 고칠 수 없다.
    - S2-C3의 범위에 그 절을 넣을지 정해야 한다. F29도 그 절의 일이다.

## 확인하지 못한 것

- **cargo와 gate.** 돌리지 않았다.
  - 컴파일, 시험 통과, gate 출력의 수는 보고의 출력에 기댄다. 로그 파일은 d2의 것만 읽었다.
  - 로그가 커밋한 트리 그대로에서 나왔는지는 보지 않았다.
  - gpui 크레이트의 전체 gate는 보지 않았다.
- **변이.** 실패 방식에 적은 변이(F5, F8, F11, F14, F17, F18, F20, F26)는 읽어서 이끌었고, 돌려 보지 않았다.
- **S2-N6의 몫인 것.**
  - 손으로 지은 트리 fixture(`tree_alpha_fan` 등)가 `parse_toml`의 트리와 같은지.
  - `std_*_v1()`, `alpha_fan_v1()`, `beta_pump_v1()`, `demo_fan_v1()`이 S2-N6 뒤의 `decode_type`이 낼 값과 같은지.
  - TOML의 합침 의미(인라인 표, 빈 표, `[safe]`와 `[safe.position.*]`)는 손으로만 읽었다.
- **main에 병합한 뒤의 것.** main은 `2aa0684`(S2-N1, S2-N4a, S2-N4b, S2-N5)다.
  - `with_units` 본문 위의 `unit_table` 시험.
  - `registry_two_dimensions()`와 `units_demo()`의 표.
  - `hbs_cli/src/text.rs`의 겹침.
  - 결정 23절은 시험 병합이 깨끗했다고 적는다.
- **행 g가 저장소 밖에서 한 확인.** 다시 하지 않았다. 그 빌드가 `tools\cargo.ps1`을 썼는지도 보고에 없다.
  - main의 `parse(&document_<id>()) == script_<id>()`(일곱 파일)
  - `hbs fmt --check`
- **계약 25와 S2-N10이 아직 없어 판단하지 못한 것.**
  - 시나리오 파일에 계약 25가 낼 다른 진단: `stimulus-unconfirmed`, `left-held`, 그리고 `within 0 s .. 500 ms`가 `window-from-send`를 피하는지.
  - `suite`의 `for 200 ms`가 통과하는지. 이 판정은 같은 시각의 활성화 차례에 기댄다.
- **ELF와 발췌.**
  - ELF 판독 규칙은 실제 도구 사슬로 확인하지 않았다(L-11).
  - `excerpt`가 UTF-8이 아닌 글에서 `hbs_text`와 같은지는 대조하지 않았다.
- **기준 표와 지은 값.**
  - `hbs_sim.md` 13.7~13.14절의 기준 표는 행마다 따라갔지만 모든 행을 다시 세지는 않았다.
  - 지은 값(정격, 처음 값, 낱말, 라이선스 자리표)과 설계 14장 발췌의 정렬은 주도 세션과 소유자의 몫이다.
- **시뮬레이터 호스트의 묶음 B 답.** `hbs_simhost`가 `device.mark`, `device.credit`, `device.event`, `log`에 `unsupported`로 답하는 것을 보는 시험이 없다(보고가 밝혔다). 코드로만 보았다.

REVIEW S2-C2 55512b0f2d2b473275b0ef0f4df4d143b17aca83 verdict=수정 필요
