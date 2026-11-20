# S2-C3m 보고
- rev: 14 | package: S2-C3m | status: blocked
- branch: pkg/S2-C3m | commit: e1796f68c5f33b95408c6f070e1b645d148c9f49 | gate: FAIL

## 변경 요약

### S2-C3m

- 커밋: `e1796f68c5f33b95408c6f070e1b645d148c9f49`. 병합 커밋 하나이고 부모는 `0acdb2d`와 `9af6608`이다. 메시지는 brief.md의 것이고 세션의 귀속 줄로 끝난다. 작업 트리는 깨끗하다.
- **막힌 곳.** (a)~(c)와 충돌 셋은 끝났다. 그런데 핵심 gate의 tests 단계가 실패한다.
  - 까닭: S2-C3 행 j1~j3이 손으로 쓴 2단계 기록, 대화록, `runs.txt`는 S2-C4 전의 std 팩 다이제스트를 싣는다. main의 S2-C4(`6ccb9a2`)가 `fixtures/s2/packs/std/types/debugger.type.toml`을 고쳤다(`reset` 항목).
  - 고치려면 (a) 밖의 기준 파일 기대를 바꿔야 한다. brief "계약과 접점"은 "시험의 기대를 바꾸는 곳은 (a)의 정격 거부 답뿐"이라고 한다. 그래서 멈췄다. 아래 "주도 세션에 넘길 요청" 1이다.

**한 일**

1. **충돌 셋.** 세 파일 모두 두 쪽을 다 담았다.
   - `crates/hbs_sim/tests/hbs_sim.rs`
     - 머리 주석: main의 두 문단(S2-N10이 고친 글) 끝에 행 j0의 "정격 거부의 답(2.2절, 행 j0)"을 붙였다.
     - 모듈 목록: main의 `pulse`, `ratings`와 행 j0의 `rating_reply`를 모두 둔다.
   - `docs/interfaces/hbs_catalog.md`: main의 23.12절 25~27행(S2-C4), 그다음 행 j0의 23.13절, 그다음 main의 24절(S2-N6의 읽기 1~20). 23.13절이 24절 앞에 오도록 자리만 옮겼다.
   - `docs/interfaces/hbs_plan.md`: main의 15절 44~67행(S2-N9a), 그다음 행 j0의 16절.
2. **(a) `hbs_sim`.**
   - `src/world.rs`: `rating_refusal` 자리의 답을 `TwinReply::Rejected`에서 `TwinReply::OutsideRating`으로 바꿨다. `invoke`의 문서 주석에 그 답을 적었다.
   - `src/reply.rs`: `Rejected`의 문서 주석에서 "정격 밖의 인자"를 뺐다. 이제 그것은 `OutsideRating`의 몫이다. `src/lib.rs`의 머리 주석도 맞췄다.
   - 시험: `tests/support_s2/`에 `outside_rating`을 더했다. 답이 `OutsideRating`이고, `detail`이 비지 않았고, 세계가 그대로인지 본다.
   - 기대를 바꾼 사례는 아래 표다. 근거는 모두 `hbs_sim.md` 2.2절, 5.5절의 2, 13.13절의 표(행 j0)다.

     | 사례 | 바뀐 기대 |
     |---|---|
     | `ratings::the_ends_of_a_rating_are_taken_and_above_them_nothing_changes` | 13.13절 2행 `set(31 V, 2 A)`: `Rejected` → `OutsideRating` |
     | `ratings::every_rated_parameter_is_compared_by_number` | 13.13절 3~5행(`30001 mV`, `5001 mA`, `set_ovp(31 V)`)과 `set_ocp(5001 mA)`: `Rejected` → `OutsideRating` |
     | `ratings::a_refused_setting_leaves_the_output_as_it_was` | 13.13절 9행: `Rejected` → `OutsideRating` |
     | `ratings::a_rating_with_a_minimum_refuses_below_it` | `min` 아래(`999 mV`): `Rejected` → `OutsideRating`(5.5절의 2) |
     | `demo_twin::the_twin_refuses_6000_rpm_by_its_own_rating_and_not_by_the_profile_limit` | `6000 rpm`: `Rejected` → `OutsideRating`(2.2절, `demo-pack.md` 9절) |

   - 13.13절 7행(인자가 빠진 `set(31 V)`)은 `Rejected` 그대로다. 인자의 확인이 먼저이기 때문이다.
   - 주석을 맞춘 곳:
     - 모듈과 사례의 주석을 새 답에 맞췄다.
     - `tests/rating_reply/`의 "잡는 변이" 주석을 고쳤다. 그 시험은 세계를 부르지 않고, 세계의 답은 위 사례들이 잡는다.
     - `tests/properties/contract_24.rs`의 주석에 `OutsideRating`을 더했다. 검사는 그대로다: `Done`이 아닌 답은 세계를 바꾸지 않는다.
   - 문서 `hbs_sim.md`:
     - 2.2절 셋째 항목("이 가지의 세계는 … 3b 병합이 두 쪽을 맞춘다")을 병합 뒤의 사실로 다시 썼다.
     - main의 글에서 행 j0과 어긋나던 곳을 맞췄다: 9절의 보장 5와 12(`Rejected` → `OutsideRating`), 10절의 `detail` 줄, 14.1절의 데모 쌍둥이 줄.
     - 13.13절의 표는 행 j0의 것이 그대로 병합되었다.
3. **(b) `hbs_catalog`.**
   - `src/build.rs`: 23.4절 5에서 `with_units`에 넘긴 팩마다의 선언 목록(`declared`)을 그 차례로 펼쳐 `Content::pack_units`에 싣는다. 받지 않은 선언도 든다(23.13절).
   - fixture가 싣는 목록:
     - `registry_two_dimensions()`: `(alpha, rpm alpha.speed)`, `(beta, bpm beta.rate)`
     - `registry_unit_conflict()`: 받지 않은 두 선언 `(alpha, rpm alpha.speed)`, `(beta, rpm beta.speed)`
     - `registry_demo()`: `(demo, rpm demo.rotation)`
     - std 레지스트리와 1단계 레지스트리는 빈 목록 그대로다. std 파일은 단위를 선언하지 않는다.
   - 시험:
     - `tests/packs/`에 `the_pack_units_are_the_declarations_given_to_with_units`를 더했다. 세 fixture와 std의 목록이 손으로 적은 선언과 같은지 본다. 그 목록을 팩마다 한 항목으로 `with_units`에 주면 `units()`와 같은 표와 `RegistryProblem::Unit`과 같은 문제가 나오는지도 본다.
     - `build`가 목록을 채우는지는 기존 시험 둘이 `==`로 잡는다: `packs::build_of_the_two_hand_made_parts_is_the_registry_of_the_contract`, `build::the_demo_project_s_parts_give_the_demo_registry`.
     - `src/registry.rs` 단위 시험의 주석 "골격 `build`"를 "조각이 없는 `build`"로 고쳤다.
   - 문서: `hbs_catalog.md` 23.10절 표의 세 fixture 행과 `demo-pack.md` 7절의 `registry_demo()` 행에 팩 단위 선언을 적었다.
4. **(c) 문서가 부딪는 곳.**
   - `hbs_catalog.md` 23.13절: "이 가지의 본문" 항목은 "본문"으로 다시 썼다(병합 뒤 `build`와 fixture가 싣는 목록). "시험" 항목은 병합 뒤의 시험으로 다시 썼다.
   - `hbs_sim.md` 2.2절의 셋째 항목(위 2).
   - 병합이 거짓으로 만든 행 i2·j0의 호스트 문장(아래 "계획과 달라진 곳" 1):
     - `hbs_sim.md` 19.1절의 "이 계약 행" 항목
     - 21.3절의 `device.open` 항목. 정격 거부의 줄 하나를 더했다.
     - 22절 앞의 "넓힌 것의 본문" 줄
     - `hbs_simhost/src/session.rs`의 주석 한 곳
5. **검증.**
   - 범위의 크레이트 열넷을 `--all-features --no-fail-fast`로 돌렸다. 실패는 아래 여섯 시험뿐이고, 모두 다이제스트 하나가 어긋난 것이다. 나머지 시험 대상은 모두 통과한다(`hbs_catalog` 212, `hbs_sim` 209 포함).
   - 변이 둘을 실제로 넣어 보았다. 백업은 `target\s2c3m\` 아래에 두었고, 되돌린 것을 확인했다.
     - `world.rs`를 `Rejected`로 되돌리면 `ratings` 넷과 `demo_twin` 하나가 실패한다.
     - `build.rs`가 `pack_units`를 비우면 `packs::build_of_the_two_hand_made_parts_is_the_registry_of_the_contract`와 `build::the_demo_project_s_parts_give_the_demo_registry`가 실패한다.

**gate의 tests가 실패하는 시험(모두 같은 까닭)**

| 크레이트 | 시험 | 관찰 |
|---|---|---|
| `hbs_cli` | `run_digests::every_run_block_hashes_the_files_its_run_reads` | `runs.txt`의 `run s1_boot` 블록은 `registry sha256:51d3afd5…`이다. 디스크에서 지은 값은 `sha256:3717f3f8…`(main의 `digest_example_registry()`)이다 |
| `hbs_cli` | `run_digests::every_type_set_block_hashes_the_type_files_of_its_profile` | `types ecu_a`는 `type debugger@1 sha256:df6e19d4…`를 싣는다. 파일은 `sha256:bc5426d7…`이다 |
| `hbs_record` | `stage_two_records::the_demo_fan_limit_record_cites_exactly_its_inputs_its_registry_and_its_packs` | 기록은 `9a024705…`(demo 레지스트리)와 `ea365120…`(std 팩)를 싣는다. fixture는 `c934b114…`와 `cda20240…`이다 |
| `hbs_record` | `stage_two_runs::every_stage_two_record_cites_exactly_its_inputs_registry_packs_and_image` | `s1_boot`의 `51d3afd5…`, `df6e19d4…`, `ea365120…`가 기대 `3717f3f8…`, `bc5426d7…`, `cda20240…`와 다르다 |
| `hbs_simhost` | `stage_two_premises::every_stage_two_session_cites_the_type_set_of_the_files_its_run_gives` | `s1_boot`의 `initialize` 요청이 디스크의 타입으로 지은 `ecu_a` 타입 집합 다이제스트를 0번 싣는다. 기대는 1번이다 |
| `hbs_wire` | `reissues::every_record_is_its_stage_one_record_with_the_stage_two_header` | `a_pass` 머리의 `registry` `028b2492…`와 팩 `ea365120…`가 기대 `666839687b…`(main의 `digest_std_registry()`), `cda20240…`와 다르다 |

**계획과 달라진 곳과 이유**

1. **(c)를 행 j0의 줄보다 조금 넓게 맞췄다.**
   - 행 i2와 j0이 쓴 호스트 문장 몇이 이것을 까닭으로 들었다: "이 단계의 `World::new`는 계약 24의 꼴을 `NotInThisStage`로 거부한다", "이 단계의 세계는 사건을 내지 않는다".
   - main의 S2-N10 본문과 main의 `hbs_sim.md`(머리의 상태 줄, 2.1절의 기록, 8절)는 그 반대를 말한다. 그래서 병합한 문서 안에서 서로 어긋난다.
   - 동작은 바꾸지 않고 문장만 병합 뒤의 사실로 고쳤다. 고친 문장이 적는 사실:
     - 이 계약 행의 호스트는 그룹이나 정격을 선언한 쌍둥이에도 1단계의 `groups`/`ratings`를 싣는다.
     - 이 호스트는 세계의 사건을 꺼내지 않는다.
     - 이 호스트는 `OutsideRating`을 오류 `rejected`로 답한다(`session.rs`의 `Ok(_)` 갈래).
     - 데모 타입은 이 호스트의 제품 표로 복호되지 않아 시작 실패다(`start.rs`의 `UnitTable::product()`).
2. **std 팩 다이제스트가 어긋나 멈췄다.** 위 표다. 지시가 허락한 기대 변경은 (a)뿐이어서 기준 파일을 고치지 않았다.
3. **커밋과 gate.** 병합 커밋은 gate 앞의 트리(모두 stage한 것)와 같은 내용이다. gate는 그 트리에서 돌렸고, 커밋한 뒤 고친 것은 없다.

**주도 세션에 넘길 요청**

1. **(막힘) S2-C3의 기준을 S2-C4 뒤의 std 팩 다이제스트로 다시 낼지 정해 달라.**
   - 기계적인 바꿈이고 뜻은 바뀌지 않는다. main의 `std.txt`, `registry.txt`, `demo.txt`에서 바뀐 값:

     | 무엇 | S2-C3의 기준이 싣는 값 | main의 값 |
     |---|---|---|
     | `debugger.type.toml` | `sha256:df6e19d455d31c7d97eca71a1fab67a3c6047122aa6101749823fc157257be39` | `sha256:bc5426d7dd8b5c96f12225cb8e0bd6e9ac4861c01a81dc27381c59c1247eb0df` |
     | 팩 `std 0.2.0` | `sha256:ea365120c656856725df311142fe88e140181551079584df8320e89812ead294` | `sha256:cda20240ff301cd798ec25d42fc816d967193d7d4dcec3fed88bd955aacad17f` |
     | 레지스트리 `std` | `sha256:028b2492600fe1cac24321b8c95c79460d9647b94443ef8e5760467aa815d2b8` | `sha256:666839687b3ee182418b49f4f44f6c477f0f1ade4ad8ad7c19f43d28b6c0cdb9` |
     | 레지스트리 `example` | `sha256:51d3afd5c75f0627eab0a5a77e2b3cf2a48b6e77db2db7be55fad166e677bac0` | `sha256:3717f3f86d2baca66ebbd0704b806f4f07dc354d649d56ebfed12d9f58a1e89e` |
     | 레지스트리 `demo` | `sha256:9a02470552add0c348cccb95414720a352337b9ffa19d93b7e5c2a87d25e7e05` | `sha256:c934b114643ddaabfb62f63289f8c19602cb9e19dd784dd002b9c1b5c8ada52a` |

   - 다시 계산할 것:
     - `runs.txt`의 `run` 블록 열일곱의 실행 입력 다이제스트. 블록마다 `registry` 줄이 있다.
     - `types ecu_a` 블록의 다이제스트.
     - `types rig_a`와 `types board_a`는 그대로다.
   - 바뀔 파일:
     - `fixtures/s2/digests/runs.txt`
     - `fixtures/s2/runs/`의 기록 열다섯: `s1_boot`, `s2_flash`, `s3_cycle`, `suite`, `stream_faults`, `pair`, `a_<id>` 아홉
     - `fixtures/s2/demo/runs/`의 기록 둘
     - `ecu_a` 타입 집합을 싣는 대화록 일곱: `s1_boot`, `s2_flash`, `s3_cycle`, `suite`, `stream_faults`, `pair`, `sim_streams`
     - `crates/hbs_record/src/fixtures/records_b.rs`, `stage2.rs`(실행 입력 다이제스트)
     - `crates/hbs_wire/tests/stage_two_transcripts/data.rs`
     - 다이제스트를 인용한 문서: `hbs_record.md`, `hbs_wire.md`, `demo-pack.md`
   - 길은 둘이다.
     - (가) 이 가지에 커밋 하나를 더해 다시 낸다. S2-C3m의 범위가 그 경로를 모두 가진다.
     - (나) S2-C3 검토의 수정 회차에 넣는다. 그 회차가 이 가지에서 돈다.
2. **S2-N15 지시에 넣을 것(병합 뒤의 호스트).** S2-N10의 세계가 std와 데모 쌍둥이를 돌리므로, S2-N15 전까지는 다음이 사실이다.
   - 열기 답이 그룹과 정격을 싣지 않는다.
   - `OutsideRating`이 오류 `rejected`다.
   - 호스트가 세계의 사건 줄을 비우지 않는다. S2-C 결정 33절의 5대로라면 호출과 바뀜 시각마다 꺼내야 사건 줄이 65 536 아래에 머문다.
3. **확인해 달라.** 위 "계획과 달라진 곳" 1의 문장 고침이다. 동작은 그대로다.

## 수용 기준별 근거

1. **병합 커밋 하나, 충돌 표지 없음.**
   - `e1796f6`의 부모는 `0acdb2d`와 `9af6608`이다.
   - `git grep`이 찾은 충돌 표지는 의도된 진단 fixture 둘(`fixtures/s1/script/diag/conflict_marker.hbt`, `fixtures/s2/script/diag/conflict_marker.hbt`)뿐이다.
   - 병합되지 않은 경로가 없다.
2. **(a)~(c).** 위 "한 일" 2~4다.
   - (a): `tests/ratings/`와 `tests/demo_twin/`이 `OutsideRating`을 요구한다. 답을 `Rejected`로 되돌린 변이에서 다섯 사례가 실패한다.
   - (b): `build`와 fixture를 견주는 `==` 시험 둘과 새 시험 하나가 본다.
3. **핵심 gate.** 실패다(tests 단계).
   - paths, format, layers, scans, dependencies와 clippy 두 번은 통과했다.
   - tests의 실패는 위 표의 다이제스트뿐이다.

## 설계 결정과 이유

- `build`는 `with_units`에 넘긴 바로 그 목록(`declared`)을 펼친다. 다시 읽거나 따로 모으면 두 목록이 어긋날 길이 생기기 때문이다. 선언이 없는 고른 팩(std)은 목록에 아무것도 더하지 않고, 표도 같다(`with_units`는 빈 항목에서 아무것도 하지 않는다).
- `hbs_catalog`는 계층 규칙상 `hbs_wire`를 모른다. 그래서 새 시험은 `pack_unit_table`의 묶음(팩마다 한 항목, 처음 든 차례)을 손으로 하고 `with_units`로 표를 짓는다.
- `outside_rating`은 `detail`이 비지 않았는지도 본다. `rating_reply`가 보는 성질과 같다.

## gate 출력

```
[gate] mode=core tree=D:\hbstudio-wt\n1 scope=D:\hbstudio-wt\coord\packages\S2-C3m\scope.txt base=0acdb2dd316c1d958412359ab27a55b6f43d8081; 275 changed path(s)
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] Paths: 275 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] Layers: 23 workspace crate(s) checked against the policy; API rules applied to 23 crate(s); fixture paths checked in 309 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 608 include_str!/include_bytes! call(s) in 17 crate(s); 0 unresolved (the source does not name the file)
[gate] Scans: 1404 files outside legacy/ (1402 text, 2 binary and not read, 0 unreadable); 16 banned terms; 18 wire field names and 107 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 128 time(s)
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1661 file(s) from 48 dep-info file(s); none under legacy/, every .rs file scanned; 468 compile-time read(s) of files outside their crate, each named in its source
test result: FAILED. 94 passed; 2 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.07s
error: test failed, to rerun pass `-p hbs_cli --test hbs_cli`
[gate] FAIL [tests]: cargo test failed (exit 101)
```
- 뺀 줄: `START` 줄들, `policy from` 줄, `Selection` 줄, cargo의 컴파일 줄과 시험 줄. 시험 줄은 실패한 대상의 `test result`와 `error` 줄만 남겼다.
- `Selection` 줄의 내용:
  - 바뀐 파일의 주인: `hbs_catalog`, `hbs_cli`, `hbs_engine`, `hbs_plan`, `hbs_record`, `hbs_run_store`, `hbs_script`, `hbs_sim`, `hbs_simhost`, `hbs_wire`
  - crate 항목은 열넷이다.
  - 풀리지 않은 읽는 쪽은 없다.
- gate의 cargo test는 첫 실패 대상(`hbs_cli`)에서 멈춘다. 나머지 셋(`hbs_record`, `hbs_simhost`, `hbs_wire`)의 실패는 같은 크레이트를 `--no-fail-fast`로 따로 돌려 확인했다(위 표).
- gate는 커밋 전의 트리(모두 stage한 것)에서 돌렸고, 커밋은 그 트리 그대로다. gate 앞에 `.\tools\cargo.ps1 fmt --all`을 돌렸다.
- 로그: gate는 `D:\hbstudio-wt\n1\target\s2c3m\gate1.log`, 따로 돌린 시험은 `D:\hbstudio-wt\n1\target\s2c3m\test_fail.log`.

## 계약과 다른 점, 남은 것

- std 팩 다이제스트의 어긋남(요청 1).
  - 기록과 대화록의 다른 줄(사건, 값, 차례)은 S2-C4의 `reset` 항목에 기대지 않는다. 바뀐 것은 파일 바이트뿐이고, 손으로 쓴 기록은 `reset`을 부르지 않는다.
  - 실제 실행으로 견주는 것은 S2-N16b다.
- 병합 뒤 호스트의 임시 동작(요청 2).

## 의존성과 lock 변경

없음.

## 리드에게 요청

"변경 요약"의 `### S2-C3m` 끝 "주도 세션에 넘길 요청" 1~3. 막힌 곳은 1이다.
