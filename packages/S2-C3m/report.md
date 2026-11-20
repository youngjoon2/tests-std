# S2-C3m 보고
- rev: 14 | package: S2-C3m | status: done
- branch: pkg/S2-C3m | commit: b809c984432aaa920feaf6f6220e53472652649d | gate: PASS

## 변경 요약

가지의 커밋은 둘이다.

| 실행 | 커밋 | 내용 | gate |
|---|---|---|---|
| 첫 실행 | `e1796f68c5f33b95408c6f070e1b645d148c9f49` | 병합 커밋(부모 `0acdb2d`, `9af6608`): 충돌 셋, (a)~(c) | FAIL [tests], std 팩 다이제스트 |
| 이 실행 | `b809c984432aaa920feaf6f6220e53472652649d` | std 팩 다이제스트의 다시 냄(주도 세션의 판정: 요청 1의 길 (가)) | PASS |

### S2-C3m

첫 실행의 병합이다.

- 커밋: `e1796f68c5f33b95408c6f070e1b645d148c9f49`. 병합 커밋 하나이고 부모는 `0acdb2d`와 `9af6608`이다. 메시지는 brief.md의 것이고 세션의 귀속 줄로 끝난다.
- 첫 실행에서는 (a)~(c)와 충돌 셋을 끝냈다. 그러나 핵심 gate의 tests 단계가 std 팩 다이제스트 때문에 실패해서 멈췄다(아래 "첫 실행의 gate가 실패한 시험"). 그 실패는 이 실행이 고쳤다(`### S2-C3m 다이제스트`).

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
5. **검증(첫 실행).**
   - 범위의 크레이트 열넷을 `--all-features --no-fail-fast`로 돌렸다. 실패는 아래 여섯 시험뿐이었고, 모두 다이제스트 하나가 어긋난 것이었다. 나머지 시험 대상은 모두 통과했다(`hbs_catalog` 212, `hbs_sim` 209 포함).
   - 변이 둘을 실제로 넣어 보았다. 백업은 `target\s2c3m\` 아래에 두었고, 되돌린 것을 확인했다.
     - `world.rs`를 `Rejected`로 되돌리면 `ratings` 넷과 `demo_twin` 하나가 실패한다.
     - `build.rs`가 `pack_units`를 비우면 `packs::build_of_the_two_hand_made_parts_is_the_registry_of_the_contract`와 `build::the_demo_project_s_parts_give_the_demo_registry`가 실패한다.

**첫 실행의 gate가 실패한 시험(모두 같은 까닭. 이 실행에서 모두 통과한다)**

| 크레이트 | 시험 | 첫 실행의 관찰 |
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
2. **std 팩 다이제스트가 어긋나 멈췄다.** 위 표다. 지시가 허락한 기대 변경은 (a)뿐이어서 첫 실행에서는 기준 파일을 고치지 않았다. 주도 세션이 요청 1의 길 (가)로 판정했고, 이 실행이 고쳤다.
3. **커밋과 gate.** 병합 커밋은 gate 앞의 트리(모두 stage한 것)와 같은 내용이다.

**주도 세션에 넘길 요청(첫 실행)**

1. ~~(막힘) S2-C3의 기준을 S2-C4 뒤의 std 팩 다이제스트로 다시 낼지 정해 달라.~~ 판정 (가)로 닫혔다. 이 실행(`### S2-C3m 다이제스트`)이 했다.
2. **S2-N15 지시에 넣을 것(병합 뒤의 호스트).** S2-N10의 세계가 std와 데모 쌍둥이를 돌리므로, S2-N15 전까지는 다음이 사실이다.
   - 열기 답이 그룹과 정격을 싣지 않는다.
   - `OutsideRating`이 오류 `rejected`다.
   - 호스트가 세계의 사건 줄을 비우지 않는다. S2-C 결정 33절의 5대로라면 호출과 바뀜 시각마다 꺼내야 사건 줄이 65 536 아래에 머문다.
3. **확인해 달라.** 위 "계획과 달라진 곳" 1의 문장 고침이다. 동작은 그대로다.

### S2-C3m 다이제스트

이 실행이다.

- **커밋**: `b809c984432aaa920feaf6f6220e53472652649d`(부모 `e1796f6`). 메시지는 지시의 것이고 세션의 귀속 줄로 끝난다. 작업 트리는 깨끗하다. 파일 31개에서 91줄을 바꾸고 91줄을 뺐다. 모두 같은 줄 자리의 64자 16진 값만 바뀌었다.

**한 일**

1. **입력 값을 독립된 도구로 확인했다.** main(S2-C4 뒤)의 값을 시험 대상 코드 밖에서 다시 셌다.
   - `debugger.type.toml`의 파일 다이제스트: `sha256sum`과 `Get-FileHash`가 둘 다 `bc5426d7dd8b5c96f12225cb8e0bd6e9ac4861c01a81dc27381c59c1247eb0df`이다(`std.txt`와 같다).
   - std 팩 파일 일곱: `sha256sum`으로 셌고 `std.txt`, `registry.txt`의 `pack std 0.2.0` 블록의 줄과 같다.
   - `registry.txt`와 `demo.txt`의 해시한 글 블록: 블록마다 해시한 글을 `target\s2c3m\digest2\` 아래 파일로 풀었다. 줄마다 앞의 두 칸을 빼고 LF를 붙였다. 그 파일을 `sha256sum -c`와 `Get-FileHash`로 셌다. `pack std 0.2.0` `cda20240…7f`, `registry std` `66683968…b9`, `registry example` `3717f3f8…9e`, `registry demo` `c934b114…2a`가 모두 적힌 값과 같다.
2. **`runs.txt`의 해시한 글을 다시 짓고 셌다.**
   - 고친 해시한 줄:
     - `run` 블록 열일곱의 `registry` 줄: 예제 여섯은 `registry example`, 데모 둘은 `registry demo`, `a_<id>` 아홉은 `registry std`
     - `types ecu_a`의 `type debugger@1` 줄
   - 다른 줄은 그대로다.
   - 블록마다 글을 파일로 풀어 `sha256sum`과 `Get-FileHash`로 따로 셌다. 스무 블록 모두 두 값이 같았다.
   - 새 `runs.txt`를 다시 풀어 `sha256sum -c`로 확인했다. 스무 블록 모두 OK이고, 풀린 글은 손으로 지은 글과 바이트로 같다.
   - `types rig_a`와 `types board_a`의 값은 그대로다(`16e4ce58…`, `2a591c5e…`). 그 글에 `debugger@1`이 없다.
3. **새 값.**

   | 무엇 | 옛 값 | 새 값 |
   |---|---|---|
   | `run s1_boot` | `c2d3b6c887b9985b4ca4d3c814fe3a330ea206f981c8e7a3721bceff52e12219` | `b8f5900ad8220250c5a61a447f017eced0cacdf2353a4eaa546533eb271fe470` |
   | `run s2_flash` | `7a77d6f26b76d73d873fad364b131d51dff969eb999658d773b1700384b70cc7` | `cdb66f615252a68b5e5c7a734b67e45f78a353ec40c4bfd284ff46a970390807` |
   | `run s3_cycle` | `e791f5a7804d341b4a95dcd5e9cd010617faaa54cf9b2d89e502d6042a309883` | `6574bd820b4def79c89c715b17af790174889c6ea2f0e6352543e341447587c7` |
   | `run suite` | `77a795e9952b10fc0047b34d1df0f36072c50bae811d87b4a368a21c5fd5bb36` | `d6e0479226c2931b3d78eabb3d0ebdcb2945f4aed56184ef9dc501ce064ab34b` |
   | `run stream_faults` | `b469dc259e002a26e6f8d5984ebcb17c37ecbacc64a682eba2a5662cfee4aac3` | `0011dc5a14569a7bf6a5624f46c11fbcadcbd13f46f635ec9bbe8b3c18a03cdc` |
   | `run pair` | `80eae0a57c13de6058d83e37da7371d8c963d6c6529501bc937d076a8d24499c` | `4066a524ec0c9fef97f39f2818888dc3a61927462787126bb57776f3a3bc9f4f` |
   | `run demo_fan` | `1a502192b1c198a337ed9bb795d8a4f6d193fee4c4904270fa89f71b9e528c95` | `ec8408fb1b2600d0dc9c37e06128483e70b8d0a8985ef16040957a6f01c3cb34` |
   | `run demo_fan_limit` | `753f04a0d78eb61e0cdec165f9b48019c35df04b4614d195fcb7b5d04862636e` | `0c98e577b15a4419f6f4a058286ffbe1a671957cae5d62b8fa4770cfce8ff2c9` |
   | `run a_pass`, `run a_sim_lost` | `96d14b98f6d7cfcb754d9b92a74bb2c3d2079239e5fd814daef0739408923f5e` | `cc89a893ca8f813b1edbe210cb0b598b523b6465dba9c39b8fd426747f6c9c15` |
   | `run a_fail_current` | `dbc808296b1f5fa44e55337ba957c6f858aa6b8f0de4e8587372361941ae7899` | `0254ae1a3e497458ed23152943bc2d04145a10b5364a4c932dba4446dddda0f4` |
   | `run a_fail_teardown` | `4708b2f49a9de35a3c400dbfe312d0508f0cccb1cbde1920b95cb0c6be23342e` | `ee209622de327f464ba896cdc9d52e9856171a3cdcbe0cfbdc8f021d5b07bd92` |
   | `run a_limit_static` | `1468ccd227a014416f5acfc1450937e46efbdafbab96ddc301d103f054ab4425` | `ad9a950c40117076e39fef7c67e62a267187ae2958fe6f5c1f4473e98520ae1a` |
   | `run a_foreign_setpoint` | `468e28972556507e7265ea960151feb4f0e4a68951819ef1467a68b7e2d9b5a7` | `5c0894424b2a403a20343d5d67f1ed1d417295e247512efeac40a641f762575f` |
   | `run a_nothing` | `73a5b9565d6ca3f005b826c61c4b2b2ce29124ad6f966cdea4c7b3673373d18e` | `93518ba24e44fb2434005f5198715f2f414bcd1638d19f92b8b50201c42ee9e1` |
   | `run a_no_verdict` | `649b767a7adc28fc07b1e9fc249007e99bf21f332e2c03c8cd264b7820296e8b` | `ec7daaa920c1de68d4be60d97a2e8291353820ddea83f90922a373cdf685515a` |
   | `run a_peer_faults` | `547245d1d55d8b24869f68bf538808391727c37d0693ae3dcb09788ed24c39f8` | `7d0cee7dd8071c015fe574045dcfc2f8f6ee8c444d75bbbff66cf770c054cf10` |
   | `types ecu_a` | `b12c447320832abdca7d5a0ae3772441313f554c0149ef5d847c3654de3ddd60` | `701a1e6faff6ae19f43c9b60370e603b9fcfeef375797546f6bcb05dea832a47` |

   - 입력 값의 바뀜은 첫 실행의 요청 1의 표 그대로다: `debugger.type.toml`, 팩 `std 0.2.0`, 레지스트리 `std`, `example`, `demo`.
4. **파일마다 옛 64자 값을 새 값으로 바꿨다.** 대응표는 위 3과 요청 1의 표다. `target\s2c3m\digest2\full.sed`로 바꿨고, 다른 바이트는 그대로다.
   - `fixtures/s2/digests/runs.txt`: 블록 머리 열여덟, `registry` 줄 열일곱, `type debugger@1` 줄 하나.
   - 기록 열일곱(`fixtures/s2/runs/`의 `s1_boot`, `s2_flash`, `s3_cycle`, `suite`, `stream_faults`, `pair`, `a_<id>` 아홉과 `fixtures/s2/demo/runs/`의 둘). 바뀐 것은 머리 줄(1행) 하나뿐이다.
     - 열일곱 모두 `input_digest`, `registry`, `packs`의 std 팩 다이제스트가 바뀐다.
     - 예제 여섯은 `inputs`의 `debugger.type.toml` 다이제스트도 바뀐다.
   - 대화록 일곱(`fixtures/s2/transcripts/`의 `s1_boot`, `s2_flash`, `s3_cycle`, `suite`, `stream_faults`, `pair`, `sim_streams`). 바뀐 것은 2~3행 `initialize` 요청과 답의 `manifest_sha256`뿐이다. 사건, 값, 차례는 그대로다.
   - `crates/hbs_record/src/fixtures/records_b.rs`: `run_input_digest_<id>()` 일곱.
   - `crates/hbs_record/src/fixtures/stage2.rs`: `run_input_digest_demo_fan_limit()`.
   - `crates/hbs_wire/tests/stage_two_transcripts/data.rs`: `TYPES_ECU_A`와 `TYPE_FILES_ECU_A`의 `debugger@1`.
   - 문서:
     - `hbs_record.md` 16.5절: 실행 입력 다이제스트 표 일곱 행, `s3_cycle` 예의 `registry` 줄, `demo_fan_limit`의 값과 해시한 글의 `registry` 줄.
     - `hbs_record.md` 16.6절: 머리 항목의 `registry std` 인용(`sha256:66683968…`)과 `run a_<id>` 값의 줄인 꼴(`cc89a893…15` 들).
     - `hbs_wire.md` 20.3절: `ecu_a` 행.
     - `demo-pack.md` 3.7절: `demo_fan`의 실행 입력 다이제스트.
   - 줄인 꼴(앞 8자 `…` 끝 2자)은 `target\s2c3m\digest2\abbr.sed`로 바꿨다.
   - 바꾼 뒤 옛 값의 앞 8자와 앞 6자를 트리 전체에서 찾았다. 남은 것이 없다. 바꾼 파일에 CR이 없다.
5. **검증.**
   - `.\tools\cargo.ps1 fmt --all`을 돌렸다. 바뀐 것은 없었다.
   - 시험을 `--all-features --no-fail-fast`로 돌렸다. 대상은 `hbs_testkit`, `hbs_cli`, `hbs_record`, `hbs_simhost`, `hbs_wire`, `hbs_run_store`, `hbs_engine`이고 모두 통과했다. 첫 실행에서 실패한 여섯 시험도 통과한다. 로그는 `D:\hbstudio-wt\n1\target\s2c3m\digest2\test1.log`다.
   - 핵심 gate가 PASS다(아래 "gate 출력").
   - 변이는 따로 넣지 않았다. 첫 실행에서 옛 값이 실제 변이 구실을 했고, 여섯 시험이 그것을 잡았다(위 표).

**계획과 달라진 곳과 이유**

1. **`hbs_record.md` 16.6절의 줄인 꼴 하나는 옛 글이 틀려 있었다.** 옛 글은 `a_pass`, `a_sim_lost`를 `96d14b98…5f`로 적었다. 그 값의 끝 두 자는 `5e`다(`…08923f5e`). 새 값의 줄인 꼴은 바르게 `cc89a893…15`로 적었다. 다른 줄인 꼴 일곱은 옛 값과 맞았다.
2. **문서의 인용은 요청 1의 목록과 같다.** 다만 `demo-pack.md`에서 바뀐 것은 `demo_fan`의 실행 입력 다이제스트 하나뿐이다. `hbs_wire.md`에서는 20.3절의 `ecu_a` 행 하나뿐이다.
3. 그 밖에는 지시대로다. 범위 밖의 파일과 다른 바이트는 고치지 않았다.

**주도 세션에 넘길 요청**

- 이 실행의 새 요청은 없다. 첫 실행의 요청 2와 3이 남아 있다(위 `### S2-C3m`).
- 알림: 행 j3의 보고와 `hbs_record.md` 16.6절의 "변이 여덟" 문장은 옛 값으로 한 확인을 적는다. 이 실행은 그 확인을 새 값으로 다시 하지 않았다. 대신 같은 시험이 새 값에서 통과하고 옛 값에서 실패하는 것을 보았다.

## 수용 기준별 근거

1. **병합 커밋 하나, 충돌 표지 없음.**
   - `e1796f6`의 부모는 `0acdb2d`와 `9af6608`이다. 이 실행의 `b809c98`은 그 위의 보통 커밋이다(지시: 길 (가), 커밋 하나를 더한다).
   - `git grep`이 찾은 충돌 표지는 의도된 진단 fixture 둘(`fixtures/s1/script/diag/conflict_marker.hbt`, `fixtures/s2/script/diag/conflict_marker.hbt`)뿐이다.
   - 병합되지 않은 경로가 없다.
2. **(a)~(c).** "한 일" 2~4(`### S2-C3m`)다.
   - (a): `tests/ratings/`와 `tests/demo_twin/`이 `OutsideRating`을 요구한다. 답을 `Rejected`로 되돌린 변이에서 다섯 사례가 실패한다.
   - (b): `build`와 fixture를 견주는 `==` 시험 둘과 새 시험 하나가 본다.
3. **핵심 gate.** `b809c98`의 트리에서 PASS다(아래).
   - 첫 실행의 실패 여섯이 통과한다.
     - `hbs_cli`: `run_digests` 둘
     - `hbs_record`: `stage_two_records`, `stage_two_runs`
     - `hbs_simhost`: `stage_two_premises`
     - `hbs_wire`: `reissues`

## 설계 결정과 이유

- `build`는 `with_units`에 넘긴 바로 그 목록(`declared`)을 펼친다. 다시 읽거나 따로 모으면 두 목록이 어긋날 길이 생기기 때문이다. 선언이 없는 고른 팩(std)은 목록에 아무것도 더하지 않고, 표도 같다(`with_units`는 빈 항목에서 아무것도 하지 않는다).
- `hbs_catalog`는 계층 규칙상 `hbs_wire`를 모른다. 그래서 새 시험은 `pack_unit_table`의 묶음(팩마다 한 항목, 처음 든 차례)을 손으로 하고 `with_units`로 표를 짓는다.
- `outside_rating`은 `detail`이 비지 않았는지도 본다. `rating_reply`가 보는 성질과 같다.
- 다이제스트의 다시 냄은 64자 값의 일대일 바꿈으로 했다. 시험 대상 코드가 낸 값을 옮기지 않으려는 것이다.
  - 새 값은 손으로 지은 해시한 글에서 두 도구로 셌다.
  - 파일은 옛 값→새 값의 고정 대응표로만 고쳤다.
  - 그래서 사건, 값, 차례는 바이트로 그대로다. 바뀐 줄은 기록의 머리와 대화록의 `initialize` 두 줄뿐이다(`git diff -U0`로 확인).

## gate 출력

이 실행(`b809c98`의 트리. 커밋 전에 모두 stage했고, 커밋은 그 트리 그대로다):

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
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

- 뺀 줄: `START` 줄들, `policy from` 줄, `Selection` 줄, cargo의 컴파일 줄과 시험 줄. 시험 줄의 `test result` 마흔셋은 모두 `ok`이고 실패는 0이다.
- `Selection` 줄의 내용:
  - 바뀐 파일의 주인: `hbs_catalog`, `hbs_cli`, `hbs_engine`, `hbs_plan`, `hbs_record`, `hbs_run_store`, `hbs_script`, `hbs_sim`, `hbs_simhost`, `hbs_wire`
  - crate 항목은 열넷이다.
  - 풀리지 않은 읽는 쪽은 없다.
- 로그:
  - 이 실행의 gate: `D:\hbstudio-wt\n1\target\s2c3m\digest2\gate2.log`
  - 첫 실행의 gate(`[gate] FAIL [tests]`, `hbs_cli`의 `run_digests` 둘): `D:\hbstudio-wt\n1\target\s2c3m\gate1.log`

## 계약과 다른 점, 남은 것

- 첫 실행의 std 팩 다이제스트 어긋남은 이 실행으로 닫혔다.
  - 기록과 대화록의 다른 줄(사건, 값, 차례)은 S2-C4의 `reset` 항목에 기대지 않는다. 손으로 쓴 기록은 `reset`을 부르지 않는다.
  - 실제 실행으로 견주는 것은 S2-N16b다.
- 병합 뒤 호스트의 임시 동작(요청 2).
- 이 다시 냄 밖의 고장은 보지 못했다.

## 의존성과 lock 변경

없음.

## 리드에게 요청

- 남은 요청은 첫 실행의 요청 2(S2-N15 지시에 넣을 것)와 3(문장 고침의 확인)이다. 둘 다 `### S2-C3m`의 "주도 세션에 넘길 요청"에 있다. 요청 1은 판정 (가)로 닫혔다.
- 알림 하나는 `### S2-C3m 다이제스트`의 "주도 세션에 넘길 요청"에 있다.
- report.md 쓰기가 하네스에서 막혔다. 위 글 전체를 `D:\hbstudio-wt\coord\packages\S2-C3m\report.md`에 넣어 달라.
