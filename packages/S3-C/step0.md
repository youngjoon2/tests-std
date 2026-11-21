# S3 Step 0 (main 220a49f)

- 출처는 조사 셋이다. n-pins는 N 계획 7.1절 2의 앞부분, n-refs는 7.1절 2의 뒷부분과 L-5, tools는 도구 몫이다. 셋 다 읽기와 grep만 했고 cargo, gate, 프로그램은 돌리지 않았다.
- 줄 번호는 `220a49f` 기준이다. 경로는 저장소 기준이다. "추론"이라 적은 것은 돌려서 확인하지 않은 것이다.
- 이 PC의 값과 사용자 경로는 적지 않는다.

## 1. N 핀과 맞춤 파일

F-1~F-12와 V-a~V-m은 모두 섰다. 다만 계획이 놓친 차이가 다섯 있다(차이 1~5). 차이 5는 계획에 없는 W-3 자리다.

### 1.1 부록 1의 F-1~F-12

| # | 판정 | 근거 |
|---|---|---|
| F-1 | 섬 | `crates/hbs_rpc/src/process.rs:9-15`: `Cooperative`, `OwnedTree` 둘이고 `#[non_exhaustive]`가 없다. 밖에서는 짓기만 한다: `crates/hbs_cli/src/link.rs:277`, `crates/hbs_simhost/tests/support/mod.rs:372`, `crates/hbs_simhost/tests/support/sessions.rs:309`. `Termination::… =>`를 가르는 곳은 작업공간 어디에도 없다. |
| F-2 | 섬 | `crates/hbs_testkit/src/job.rs:43`, `:222`의 flags는 `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` 하나다. 파일에 BREAKAWAY가 없다. |
| F-3 | 섬 | `crates/hbs_rpc/src/lib.rs:41`(`EVENT_CAPACITY`=16), `src/queue.rs:26`(`LOSSY_HEADROOM`=16/2), `:137`(빈 칸이 8 이상일 때만 받으므로 손실 허용 항목은 9개까지), `:151`(len이 15 이상이면 stderr를 버린다), `crates/hbs_cli/src/limits.rs:38`(`STREAM_BUDGET`=8), `docs/interfaces/hbs_cli.md:1469-1484`(21.4절) |
| F-4 | 섬 | `packs/std/types/debugger.type.toml:5-13`(안전 위치 `halt`, `disconnect`), `:19-20`(`disconnect` effect `"stimulate"`), `:29-30`(`halt` `"stimulate"`). 둘 다 문자열 하나이고 `toward_safe` 꼴이 아니다. 릴레이의 꼴은 `relay.type.toml:12`, `:17`이다. |
| F-5 | 섬 | `packs/std/types/supply.type.toml:67-70`의 `clear_trip`은 energize, confirmed_by output, pair output이고 `requires_fresh`가 없다. `:16-20`의 `on`은 `requires_fresh = ["setpoint"]`다. |
| F-6 | 섬 | `debugger.type.toml:47-73`: `write8`~`write64`는 `addr`(address)와 `value`(int)뿐이다. `:194-200`: `target_power`의 `power_on`과 `power_off`. 파일에 `pair`가 하나도 없다. |
| F-7 | 섬 | `fixtures/s2/runs/s1_boot.run.jsonl` 1행의 `packs`에 `acme.relay8 … not_enabled`, `std 0.2.0 … product_unverified`, `{"place":"user","state":"not_read"}`가 있다. 같은 줄에 `registry`, `input_digest`, 타입 입력의 `in`도 있다. `product_unverified`가 든 fixture는 열일곱이다(`fixtures/s2/runs/` 15, `fixtures/s2/demo/runs/` 2). 재발행 목록 전체는 2.1절이다. |
| F-8 | 섬, 한 곳은 좁혀 읽어야 함 | `tools/policy/layers.json`: `:53` machine_store, `:54` link, `:68` workspace, `:62` simhost(`hbs_adapter`가 있다), `:106` testkit→wire reach 금지. **차이 1:** "hbs_transport만 FFI"는 정확하지 않다. ffi 규칙의 except는 `["@pure", "@spawn", "hbs_transport"]`(`:153`)이고 `@spawn`은 `hbs_rpc`와 `hbs_testkit`이다. 그래서 FFI 선언은 이 셋에 허용된다. 장비 API와 `std::net`은 `hbs_transport`와 `hbs_testkit`뿐이다(`:164`). |
| F-9 | 섬 | `crates/hbs_schema/src/label.rs:102-110`(Source 둘), `:114-126`(ClockName 넷과 철자) |
| F-10 | 섬 | `docs/interfaces/hbs_bench.md:601-617`(16.1), `:759-779`(22절). 코드: `crates/hbs_bench/src/dut_file.rs:250-251`, `src/fingerprint.rs:108-109`, `:134` |
| F-11 | 섬 | `hbs_bench.md:749-757`. `crates/hbs_bench/src/wiring.rs:442`의 `min_origin: binding.min_origin.clone()` |
| F-12 | 섬 | `crates/hbs_files/src/places.rs:51-65`, `:85-110`(SHGetKnownFolderPath). **차이 2:** `AppPlaces`에는 `product_packs`(실행 파일 옆 `packs`, `:56`)도 있다. 사용자 팩 자리는 없다. `crates/hbs_files/src/load.rs:36-40`: `states: &[(TypeName, PackState)]`, `:84`의 `not_read: vec![PackPlace::User]`. `crates/hbs_catalog/src/pack.rs:31-46`: `Product`를 내는 2단계 적재기가 없다. |

### 1.2 계획의 V-a~V-m

| # | 판정 | 근거와 차이 |
|---|---|---|
| V-a | 섬 | `layers.json:54` |
| V-b | 섬 | `layers.json:53` |
| V-c | 섬 | 정책 `layers.json:61`, `:68`. 지금 `crates/hbs_cli/Cargo.toml`에는 `windows`, `hbs_link`, `hbs_machine_store`가 없다. 정책이 허용할 뿐이다. |
| V-d | 섬 | `layers.json:101-103`, `:206` |
| V-e | 섬 | `layers.json:22-28`, `:6`(엄격히 아래 층만) |
| V-f | 섬 | `crates/hbs_files/src/digests.rs:60`, `:83`. `hbs_files.md:618`, `:667-687`(29.3), `:754` |
| V-g | 섬 | `crates/hbs_run_store/src/lib.rs:31-32`, `src/store.rs:142-223`. **차이 3:** `RunStore`에 접근자 `folder()`(`:142`)와 `run()`(`:147`)도 있다. 실행 폴더 나열과 입력 저장소 읽기가 없다는 결론은 그대로다. |
| V-h | 섬 | `hbs_catalog.md:1044`, `:1152-1162`. `ux.md:457`, `:440`(`허용 안 됨`). `Product`의 낱말은 ux 3절에 없다. |
| V-i | G 쪽은 섬, N 쪽은 더 넓다 | G: `crates/hbs_view_source/src/strip.rs:203`, `:208`. 시험 셋: `tests/part2/completion.rs:269`, `tests/part2/strip.rs:71`, `tests/surface/part2.rs:172`, `:184`, `:343`. `crates/hbs_workspace/src/fixtures/analysis.rs:56`, `:132`. 시험 다섯: `tests/analysis/complete.rs`, `tests/derived/packs.rs`, `tests/fixture/contract27b.rs`, `tests/registry/places.rs`, `tests/surface/contract27b/mod.rs`. **차이 4:** N 쪽에는 `hbs_catalog`(src/pack.rs, src/fixtures/registry.rs, tests/build, tests/pack_fixtures)와 `hbs_files`(src/load.rs, tests/load_cases, tests/registry_load) 말고도 철자 `product_unverified`를 쓰는 파일이 다섯 있다: `crates/hbs_record/src/fixtures/records_b.rs:254`, `:301`, `src/fixtures/stage2.rs:148`, `tests/stage_two_records/mod.rs:200`, `crates/hbs_wire/tests/reissues/mod.rs:290`, `:880`, `tests/widened/mod.rs:175`, `:183`. G 파일 가운데 무엇을 고치는지는 2.2절이다. |
| V-j | 섬 | `crates/hbs_files/src/kind.rs:29-35`(접미사 다섯), `:43-59`(n-refs는 28~35, 42~59로 적었다). 이 답을 고정한 시험이 있다: `crates/hbs_files/tests/file_kinds/mod.rs:31-50`(`every_other_name_is_other`. n-refs는 31~51). `:34`에서 `"relay8.driver.toml"` → `FileKind::Other`다. G에는 `.driver.toml`을 고정한 시험이 없다. `FileKind`를 `match`하는 G 코드는 와일드카드를 쓰므로 새 갈래가 와도 컴파일된다(`crates/hbs_workspace/src/text_layer.rs:54-66`, `src/project.rs:192-195`). |
| V-k | 섬 | `tools/policy/names.json:34`, `:40`. `except`도 있다: `["crates/*/src/fixtures/**"]`(`:41`) |
| V-l | 섬. gate에 쓰지 않는 의존 검사는 없다 | 뿌리 `Cargo.toml:69-73`. 자세한 것은 3.2절이다. |
| V-m | 섬 | `docs/architecture/dependencies.md:13-14`(serde는 IO·모델·UI), `:24`(block_on 예외), `:26`(windows 기능 규칙. 원문은 "고해상도 타이머와 단조 카운터") |

### 1.3 W-3 맞춤의 정확한 파일

#### C1. `DevicePolicy` (S3-C1 b)
- 정의: `crates/hbs_rpc/src/device.rs:36-38`의 `{ classify }`
- 행 범위 안, `hbs_rpc` 자신: `src/server.rs:165`, `tests/contract.rs:49`, `tests/support/mod.rs:145`, `tests/support/peer.rs:207`, `:256`, `:316`, `tests/transport/device.rs:166`
- 하류의 리터럴:
  - `crates/hbs_cli/src/link.rs:279`(제품)
  - `crates/hbs_simhost/src/serve.rs:65-66`(제품, `pub fn policy()`)
  - `crates/hbs_simhost/tests/support/mod.rs:375`
  - `crates/hbs_simhost/tests/support/sessions.rs:312`
- 리터럴을 적은 문서: `docs/interfaces/hbs_rpc.md:231`(자기 문서). `docs/interfaces/hbs_sim.md:1028`의 `serve_stdio(DevicePolicy { classify })`는 하류 문서라 행 범위 밖이다.
- 같은 행의 다른 모양 바뀜은 하류를 깨지 않는다.
  - `Termination`에 `SafeOnEof`를 더함: 가르는 곳이 없다(F-1).
  - `Lane::Kick`: `Lane`이 `#[non_exhaustive]`다(`device.rs:10`).
  - `hbs_rpc::ErrorKind::NotInThisStage`: `ErrorKind`는 non_exhaustive가 아니다(`src/error.rs:4-5`). 그래도 하류의 match인 `crates/hbs_cli/src/why.rs:71-75`가 `_`를 갖는다.

#### C2. `Header`, `RefusalStage`, `FoldError`, `FileResult`, `EventBody` (S3-C2a r1)

`hbs_engine`에는 이 다섯의 리터럴도 match도 없다. 엔진은 `EventBody` 갈래 안의 구조체만 짓는다.

- **`Header`**(`crates/hbs_record/src/event.rs:22-68`, non_exhaustive 아님)
  - 하류: `crates/hbs_cli/src/run.rs:252-293`의 `fn header`. 리터럴은 `:256`이고 그 안 `:292`에 `RoleRef` 리터럴이 있다.
  - 행 범위 안: `crates/hbs_record/src/fixtures/build.rs:145`, `builders.rs:57`, `records_b.rs:222`, `:271`, `stage2.rs:102`, `:303`, `variants.rs:33`, `crates/hbs_record/tests/builders/mod.rs:95`, `crates/hbs_wire/src/line_read.rs:323`, `crates/hbs_wire/tests/generated/mod.rs:599`, `tests/generated/stage_two.rs:454`
  - 쓰는 쪽 `crates/hbs_wire/src/line_write.rs:191-`은 필드를 하나씩 읽는다. 필드를 더해도 컴파일은 깨지지 않지만 쓰는 코드는 더해야 한다.
- **`RefusalStage`**(`event.rs:202-210`, `#[non_exhaustive]`, 갈래는 `Preflight` 하나)
  - match는 어디에도 없다. 갈래를 더해도 컴파일은 깨지지 않는다.
  - `Preflight`를 짓는 하류: `crates/hbs_cli/src/run.rs:162`, `:191`, `crates/hbs_cli/tests/headers/refusals.rs:105`, `:173`, `:242`, `:336`
  - 주의: `run.rs:162`는 정적 검사 진단의 거부를 `Preflight`로 쓴다(한계 8). 이것을 바꾸면 바이트가 바뀐다. 기계적 맞춤이 아니라 R8의 동작이다. `stage: preflight` 기준 파일은 2.3절이다.
- **`FoldError`**(`crates/hbs_record/src/fold.rs:140-157`, non_exhaustive 아님)
  - 하류에서 빠짐없는 match: `crates/hbs_cli/src/text.rs:295-318`의 `fn fold`. 그 단위 시험은 `text.rs:826-857`(`#[cfg(test)] mod tests`, `:563`)이다.
  - 행 범위 안의 빠짐없는 match: `crates/hbs_record/tests/part_b/properties.rs:315-323`, `crates/hbs_record/tests/properties/mod.rs:199-210`, `:212-255`
  - 값을 견줄 뿐인 곳(깨지지 않는다): `crates/hbs_cli/tests/exit/mod.rs:95`, `crates/hbs_run_store/tests/append/mod.rs:200`, `tests/read/mod.rs:315`, `:322`
- **`FileResult`**(`fold.rs:79-91`, non_exhaustive 아님)
  - 하류: `crates/hbs_cli/src/output.rs:369`(`#[cfg(test)] mod tests`, `:150`). 제품 코드 `output.rs:97`은 필드를 읽기만 한다.
  - 행 범위 안: `crates/hbs_record/src/fold.rs:866`, `src/fixtures/results_b.rs:32`, `tests/part_b/mod.rs:795`, `:801`, `:835`, `:876`, `:882`
- **`EventBody`**(`event.rs:1152-1154`, `#[non_exhaustive]`)
  - 갈래를 더하면 깨지는 빠짐없는 match는 `crates/hbs_record/src/fold.rs:345`(자기 크레이트) 하나다.
  - `crates/hbs_wire/src/line_write.rs:47-68`(`kind`)와 `:168-188`(`body`)은 `_ => Err(unencodable(..))`로 새 갈래를 받는다. 이것을 단계 표지로 바꾸는 것은 r1의 몫이다. 읽는 쪽 분기는 `crates/hbs_wire/src/line_read.rs:40`이다.
  - 다른 크레이트의 match는 모두 `_`를 갖는다(hbs_cli·hbs_engine·hbs_run_store·hbs_wire 시험 40여 파일. 예: `crates/hbs_engine/tests/lines/mod.rs:422-440`의 `_ => "other"`).
  - 갈래 안의 구조체를 바꿀 때 하류 리터럴은 따로 있다.
    - 엔진: `crates/hbs_engine/src/run.rs`의 `:370`, `:389`, `:690`, `:809`, `:870`, `:922`, `:1075`, `:1246`, `:1260`, `:1276`, `:1292`, `:1309`, `:1368`과 `crates/hbs_engine/src/walk.rs`의 `:649`, `:665`, `:686`, `:714`, `:966`, `:1333`, `:1575`, `:2032`, `:2432`, `:3306`, `:3730`, `:3959`
    - cli: `crates/hbs_cli/src/run.rs:137`, `:161`, `:190`, `:529`, `src/session.rs:121`, `:160`, `:1177`
  - R12가 `StreamEvent`에 멤버를 더하면 하류 리터럴은 `crates/hbs_engine/src/run.rs:922` 하나다. 나머지는 hbs_record와 hbs_wire 안이다. R4가 `RoleRef`를 바꾸면 하류는 `crates/hbs_cli/src/run.rs:292` 하나다.

#### C3. `RunConfig` (S3-C1b e)
- 정의: `crates/hbs_engine/src/target.rs:43-50`. non_exhaustive가 아니고 `Copy`다.
- 리터럴: `crates/hbs_cli/src/session.rs:606-609`(제품), `crates/hbs_cli/src/session.rs:1741`(`#[cfg(test)] mod budget`, `:1688`), `crates/hbs_engine/tests/harness/mod.rs:32`, `crates/hbs_engine/tests/surface/mod.rs:113`
- 문서: `docs/interfaces/hbs_cli.md:207`(12행에 리터럴이 있다), `docs/interfaces/hbs_engine.md:41`, `:540`("`RunConfig`의 모양은 그대로다"는 바꿔야 한다)
- **차이 5(계획에 없는 W-3 자리):** 같은 행이 더하는 `EngineError::NotInThisStage`(plan.md:266)가 `crates/hbs_cli/src/text.rs:265-293`의 빠짐없는 `match`를 깬다. `EngineError`는 non_exhaustive가 아니다(`crates/hbs_engine/src/engine.rs:15-16`, `:46`의 주석 "Not #[non_exhaustive], as EngineError (C-5)"). 시험 표는 `text.rs:795-826`이다. 그래서 S3-C1b e의 범위에 `crates/hbs_cli/src/text.rs`가 든다.

#### C4. `UnsupportedCause` (S3-CS)
- 정의: `crates/hbs_engine/src/engine.rs:45-59`. non_exhaustive가 아니고 갈래는 `DerivedReading`, `SafeVerbParams`다.
- 빠짐없는 match: `crates/hbs_cli/src/text.rs:276-281`(`engine()` 안). 시험: `text.rs:803`, `:811`
- 엔진의 거부 두 자리: `crates/hbs_engine/src/fit.rs:170-190`(`:181` DerivedReading, `:190` SafeVerbParams). 시험: `crates/hbs_engine/tests/stage_two/declarations.rs:254`, `tests/stage_two/streams.rs:1405`
- 문서: `docs/interfaces/hbs_engine.md:44`, `:46`, `:144-145`, `docs/interfaces/hbs_cli.md:455`

#### C5. 같은 때 겹치는 파일 (7.1절의 5)
- `crates/hbs_cli/src/text.rs`를 세 꾸러미가 고친다: S3-CS(`UnsupportedCause`, `:276-281`), S3-C2a r1(`FoldError`, `:295-318`), S3-C1b e(`EngineError`, `:265-293`). 차례가 필요하다.
- 그 밖의 hbs_cli 파일은 서로 겹치지 않는다: `src/link.rs` = S3-C1 b, `src/run.rs`와 `src/output.rs` = r1, `src/session.rs` = S3-C1b e.

### 1.4 `hbs_cli` 시험이 `NotSupportedYet`을 고정한 자리
- `crates/hbs_cli/tests/args/mod.rs`
  - `:105-114`: `pack`, `probe`, `safe`, `engine`이 `NotSupportedYet { option: command }`
  - `:184-193`: `run` 뒤의 `--bench`, `--arm`, `--image`, `--require`
  - `:428-434`: `check`와 `plan` 뒤의 같은 넷
- `crates/hbs_cli/tests/binary/mod.rs`(프로세스 stderr 글 `hbs: <option>: 쓸 수 없음(이 단계에 없음)`)
  - `:99-102`: `run … --bench`
  - `:104-107`: `pack`
  - `:124-127`: `check … --image`
- 그 옵션을 쓰지만 앞의 오류가 이기는 행: `args/mod.rs:225`(`run -h --bench`), `:301`(`--tag <나쁜 값> --bench`), `:457`(`check|plan -h --bench`). `crates/hbs_cli/tests/fmt/args.rs:76`에서는 `fmt` 뒤의 `--bench`가 `Unknown`이다. T-1 거부를 fmt에도 걸면 이 행이 바뀐다.
- 소스와 글
  - `crates/hbs_cli/src/command.rs`: `:85-86`(갈래), `:119`(`LATER_COMMANDS`), `:123`(`STAGE_THREE_OPTIONS`), `:170`, `:215`, `:306`
  - `crates/hbs_cli/src/main.rs:57-58`(글)
  - `main.rs:46`, `:194`, `tests/binary/mod.rs:46`: "이 단계의 명령은 run, fmt, check, plan이다". 명령을 더하면 바뀐다.
  - `main.rs:225`: 사용법 줄 시험의 `["pack"]` → `USAGE`
  - 문서: `docs/interfaces/hbs_cli.md:394`, `:399`, `:1080`
- `PreflightKind::NotSupportedYet`의 이름을 부르는 곳(OD-58): `crates/hbs_cli/src/load_text.rs:688`(단위 시험)

### 1.5 `hbs_cli`가 지금 팩 그룹 파일을 고르는 자리
- `crates/hbs_cli/src/loader.rs`
  - `:539-573`: 레지스트리가 가진 그룹마다 명령 파일을 한 번씩 모아 `Vec<GroupFile>`을 만든다.
  - `:780-790`(A10): 테스트 파일마다 스크립트(테스트, 닫힘, 절차)로 `reach(&scripts, &registry, &groups)`를 부른다.
  - `:885-927`: `fn reach`. `call` 줄이 부르는 그룹과, 닿은 명령 파일이 다시 부르는 그룹이다. 한 조각 이름과 `dut.*`는 건너뛴다.
  - `:929-940`: `fn called`
  - `:867-874`: `Files::reached`
  - `:995-1023`, `:1048-1053`: `PlanInput.pack_groups`로 쓴다.
- 고정한 시험: `crates/hbs_cli/src/loader_cases.rs:1251-1258`의 `a_plan_input_holds_the_command_files_its_calls_reach_and_no_other`(`#[cfg(test)]`, `src/lib.rs:30-31`)
- 문서: `docs/interfaces/hbs_cli.md:984`(A10 행)
- 견줄 것(G): `crates/hbs_workspace/src/derived.rs:97-125`의 `with_pack_groups`는 레지스트리의 모든 그룹을 준다(2단계 한계). 부르는 곳은 `completion.rs:132`, `derived.rs:389`, `:473`이다.

## 2. 기준 파일과 바이트 영향

### 2.1 S3-CS가 다시 낼 1·2단계 기준 파일

**`fixtures/s1/**`: 다시 낼 것이 없다.**
- 1단계 기록 머리에는 `packs`가 없다(`fixtures/s1/runs/pass.run.jsonl:1`).
- 그 `registry` `a60433e3…`는 `fixtures/s1/runs/digest_texts/registry.txt`의 다이제스트다. 그 파일은 `type supply@1 sha256:cb7c4bad…` 한 줄이고, 얼린 사본 `fixtures/s1/types/supply.type.toml`을 가리킨다.
- 1단계 대화록 여덟의 `manifest_sha256`도 모두 `a60433e3…`다.
- `fixtures/README.md` 101~126행(덧붙임 1, 5)이 이 파일들을 얼린 1단계 기준으로 정한다.

**`fixtures/s2/**`: 37개 파일이 바뀐다.** std 팩 다이제스트, 레지스트리 세 다이제스트, 타입 집합 다이제스트 셋, `run` 다이제스트 17개를 함께 grep한 결과다.
- **기록 15개.** `fixtures/s2/runs/`의 `a_fail_current`, `a_fail_teardown`, `a_foreign_setpoint`, `a_limit_static`, `a_no_verdict`, `a_nothing`, `a_pass`, `a_peer_faults`, `a_sim_lost`, `pair`, `s1_boot`, `s2_flash`, `s3_cycle`, `stream_faults`, `suite`(모두 `.run.jsonl`).
  - 머리에서 바뀌는 것: `registry`, `input_digest`, type 입력의 `in`, std 팩 항목의 판·다이제스트·상태, `{"place":"user","state":"not_read"}`.
- **데모 기록 2개.** `fixtures/s2/demo/runs/demo_fan.run.jsonl`, `demo_fan_limit.run.jsonl`.
- **대화록 15개.** `fixtures/s2/transcripts/`의 `a_fail_current`, `a_fail_teardown`, `a_foreign_setpoint`, `a_no_verdict`, `a_pass`, `a_peer_faults`, `a_sim_faults`, `a_sim_lost`, `pair`, `s1_boot`, `s2_flash`, `s3_cycle`, `sim_streams`, `stream_faults`, `suite`(모두 `.transcript`).
  - 바뀌는 것은 `initialize` 두 줄의 `manifest_sha256`뿐이다. 이 값이 `types board_a`·`types ecu_a`이고, 둘 다 `supply.type.toml`의 다이제스트를 담는다.
- **데모 대화록 1개.** `fixtures/s2/demo/transcripts/demo_fan.transcript`(`types rig_a`).
- **다이제스트 4개.**
  - `fixtures/s2/digests/registry.txt`: `pack std 0.2.0` 블록, `registry std`, `registry example`. `acme.relay8` 블록과 `run sample`은 그대로다.
  - `fixtures/s2/digests/std.txt`: 바뀐 파일의 줄.
  - `fixtures/s2/digests/runs.txt`: 모든 `run` 블록과 `types ecu_a`·`rig_a`·`board_a`.
  - `fixtures/s2/digests/demo.txt`: `registry demo` 블록.

**바뀌는 std 파일(OD-10, 11, 33, 37에서 추론).** `pack.toml`(판), `supply.type.toml`(`clear_trip`), `debugger.type.toml`(안전 위치, `power_on`, `write*`). relay, console, can, raw는 바이트가 그대로일 가능성이 크다. 그래서 type 입력 `in`에서 바뀌는 것은 supply와 debugger의 `bc5426…`이고, debugger는 ecu_a 실행에만 든다.

**그대로인 것.**
- `fixtures/s2/plans/*.plan`: 레지스트리 줄이 없다. 디버거 역할은 `position leave`다.
- `fixtures/s2/checks/**`, `fixtures/s2/errors/**`, `fixtures/s2/script/**`, `fixtures/s2/example/**`.
- `fixtures/s2/digests/example.txt`, `model.txt`, `scenarios.txt`, `tests.txt`.
- `fixtures/s2/runs/s3_cycle.trace.jsonl`, `stream_faults_raw.lines`.
- 두 `variants.lines`: `fixtures/s2/runs/variants.lines` 2·3행에 사용자 자리 `not_read`가 있지만 손으로 쓴 꼴 견본이다. 묶음 B의 멤버는 그대로이므로 다시 내지 않는다.

**같은 기준을 담아 함께 고쳐야 하는 N 코드.** N 계획 7.2절의 "가지는 것"에 없고, `hbs_record`는 `crates:`에도 없다.
- `hbs_record`
  - `crates/hbs_record/src/fixtures/records_b.rs`: 101~157행의 실행 입력 다이제스트 상수, 254~257행, 301~304행.
  - `crates/hbs_record/src/fixtures/stage2.rs`: 59~65행, 144~152행.
  - `crates/hbs_record/tests/stage_two_records/mod.rs`: 185~206행.
- `hbs_wire`
  - `crates/hbs_wire/tests/reissues/mod.rs`: 15, 289~290, 844, 875~880행.
  - `crates/hbs_wire/tests/stage_two_transcripts/data.rs`: 40~75행.
- `hbs_cli`: 타입 집합 다이제스트 상수가 든 곳.
  - `crates/hbs_cli/src/link.rs`: 1078, 1292행.
  - `crates/hbs_cli/src/session.rs`: 1240, 1243, 1719행.
  - `crates/hbs_cli/tests/scenarios/peer.rs`: 85행.

**사용자 자리 줄 `hbs: 팩 자리 user: 쓸 수 없음(이 단계에서 읽지 않음)`이 없어지면 함께 고칠 `hbs_cli` 파일 열넷.**
- `src/load_text.rs`(282~283, 920~923, 1202~1205행)
- `src/loader_cases.rs`(191행 외 5곳)
- `src/run_inputs.rs`(266~292행)
- `tests/check/`: `acceptance.rs`, `calls.rs`, `mod.rs`
- `tests/load/mod.rs`
- `tests/scenarios/`: `peer.rs`, `real.rs`
- `tests/streams/`: `aborted.rs`, `example.rs`, `lost.rs`, `messages.rs`, `mod.rs`, `watermark.rs`
- `PackPlaces`에 필드가 더해지면 `src/loader.rs`의 463행 리터럴도 고친다.

**같은 값을 적은 문서(S3-CS의 문서 범위에 없다).**
- `docs/interfaces/hbs_record.md`: 776~819, 871, 885행.
- `docs/interfaces/demo-pack.md`: 112, 114, 124, 127, 167, 192행.
- `docs/interfaces/hbs_wire.md`: 675~676, 793행.
- `docs/interfaces/hbs_cli.md`: 550, 991, 1045, 1130행.
- `fixtures/README.md`: 78~80행, 덧붙임 6(126행).
- 범위 안에 이미 있는 것: `hbs_files.md` 697~700행, `hbs_catalog.md` 919~922행.

### 2.2 `ProductUnverified`·`제품 자리(미검증)`을 std에 대해 쓰는 G 파일 (V-i)
- **(가) 실제 std를 읽는 시험.** 저장소 `packs/`를 복사하거나 `TEXT_STD_*`를 쓴다. 고친다.
  - `crates/hbs_workspace/tests/registry/places.rs`: 106행(std `ProductUnverified`), 41, 126, 198행(`std_registry()`·`registry_demo()`와 같은지).
  - `crates/hbs_workspace/tests/derived/packs.rs`: 13~16, 30~33, 38, 48행. `crates/hbs_workspace/src/derived.rs:586`이 `Product`를 알림에서 빼므로, `Product`가 되면 std 알림이 없어진다.
  - `crates/hbs_workspace/tests/analysis/complete.rs`: 157~160, 177~180, 193행.
  - `crates/hbs_view_source/tests/part2/completion.rs`: 251~273행. 시나리오의 제품 자리가 `TEXT_STD_*`다(`crates/hbs_view_source/src/fixtures/scenario.rs:68`). `pack_state_word(Product)`가 `None`이므로 알림이 없어진다.
- **(나) 손 값.** OD-84 (iii)에 따라 그대로 둔다.
  - `crates/hbs_workspace/src/fixtures/analysis.rs`: 55~56, 129~133행.
  - `crates/hbs_workspace/tests/fixture/contract27b.rs`: 223~229행.
  - `crates/hbs_workspace/tests/surface/contract27b/mod.rs`: 262~266행.
  - `crates/hbs_view_source/tests/part2/strip.rs`: 71행.
  - `crates/hbs_view_source/tests/surface/part2.rs`: 172, 181~185, 343행.
- **(다) `Product`의 낱말(OD-84 (a))이 앱에 들 때만 바뀌는 것.**
  - `crates/hbs_view_source/src/strip.rs`: 202~213행.
  - `crates/hbs_view_source/tests/surface/part2.rs`: 164, 171행.
  - `crates/hbs_workspace/src/derived.rs`: 586행.
- **(라) 같은 S3-CS 변경 때문에 고칠 수 있는 G 파일(조건부).**
  - `crates/hbs_workspace/tests/registry/project_file.rs`(39, 126행)와 `crates/hbs_workspace/tests/registry/rebuild.rs`(181행): `std_registry()`가 `PlaceNotRead { User }`를 잃을 때.
  - `crates/hbs_workspace/src/registry.rs`: 442~446행의 `PackPlaces` 리터럴과 33~36행의 주석. `PackPlaces`(`crates/hbs_files/src/discover.rs:23`)는 `non_exhaustive`가 아니다.
  - `crates/hbs_workspace/src/folders.rs`: 97~102행의 시험 모듈이 `hbs_files::AppPlaces`를 리터럴로 짓는다. `crates/hbs_files/src/places.rs:51`의 `AppPlaces`는 `non_exhaustive`가 아니다. CS-b가 사용자 팩 자리를 필드로 더하면 컴파일이 깨진다.
- **(마) 고칠 것은 없지만 녹색으로 남아야 하는 G 시험.** `crates/hbs_workspace/tests/derived/toml.rs`: 107~157행. 실제 std의 `supply.type.toml`, `pack.toml`, `desk3.bench.toml`을 열고 발견이 없기를 기대한다.

### 2.3 `stage: preflight`와 비지 않은 진단이 든 기준, `reply_lost`가 든 기준
- **preflight(다섯).** 저장소 fixture의 refused 줄은 이 다섯뿐이고, 모두 비지 않은 `diagnostics`를 가진다.
  - `fixtures/s1/runs/limit_static.run.jsonl:2`
  - `fixtures/s1/runs/variants.lines:3`
  - `fixtures/s2/runs/a_limit_static.run.jsonl:2`
  - `fixtures/s2/demo/runs/demo_fan_limit.run.jsonl:2`
  - `fixtures/s2/runs/variants.lines:58`
- **`reply_lost`(둘).** `fixtures/s1/runs/sim_lost.run.jsonl:7`, `fixtures/s2/runs/a_sim_lost.run.jsonl:7`. 둘 다 `read` 줄의 `"outcome":"unknown","detail":{"kind":"reply_lost"}`다. 대화록과 `variants.lines`에는 없다.
- 부록 2 0.1절의 목록과 같다.

### 2.4 S3-CB의 규칙이 1·2단계 기준 바이트를 바꾸는가
바꾸지 않는다(읽은 근거로 판단). 조건은 하나다: `decode_bench`의 진단과 값이 그대로여야 한다.
- **주소.**
  - `decode_bench`는 주소의 나머지를 쓴 그대로 둔다(`crates/hbs_bench/src/bench.rs:41-48`, `:165-189`).
  - `Device.address`를 쓰는 곳이 `hbs_bench` 밖에 없다.
  - 위험: `fixtures/s2/example/benches/desk3.bench.toml`은 `serial:usb=FFFF:000n:EXAMPLE000n` 셋, `tcp:192.0.2.10:5555`, `tcp:localhost:20000`을 쓴다. OD-38 (a)는 USB 꼴을 4단계로 미룬다. 규칙이 복호기 안에서 돌면 `crates/hbs_files/tests/data_files/mod.rs:52-55`(`clean(bench_desk3())`)와 G의 `crates/hbs_workspace/tests/derived/toml.rs:107-157`이 깨진다.
  - 그래도 바이트는 그대로다. 벤치 복호 출력을 담은 기준 파일이 없다.
- **신원.**
  - 1·2단계 열기 답은 모두 `"identity":null`이다(42곳).
  - 지문의 `IdentityNote.state`는 `String`이다(`crates/hbs_bench/src/fingerprint.rs:15-22`, `:134`).
  - 지문 글 `hbs-safety 1`은 `hbs_bench`의 소스·시험·문서에만 있다.
- **settings·target.**
  - `resolve_wiring`을 `hbs_bench` 밖에서 부르는 곳이 없다.
  - `TargetInvalid`는 2단계에 생기지 않는다(`wiring.rs:95-101`, `tests/wiring_table/mod.rs:510-520`).
  - settings는 "never here"다(`bench.rs:36-38`).
- **min_from.**
  - `intersect`는 엔진 가드만 부른다(`crates/hbs_engine/src/guard.rs:238-249`). 이 가드는 필드를 읽기만 하므로 필드가 더해져도 깨지지 않는다.
  - 1·2단계 세션의 정격에는 `min`이 없다. `min`은 `fixtures/s2/transcripts/variants.lines`에만 있다.

### 2.5 CX-c (i)과 CX-d가 1·2단계 기준을 바꾸는가
바꾸지 않는다. N 계획 2절 31행의 차례(S3-CS 다음 S3-CX)가 선다.
- **CX-c (i).**
  - `hbs_cli`는 사슬에서 처음 복호되지 않는 층에서 멈춘다(`crates/hbs_cli/src/loader.rs:1193-1214`, `:1209`의 `return Err`).
  - (i)은 이 출력을 바꾼다. 그러나 깨진 사슬의 출력을 담은 기준 파일이 없다. 기록은 적재가 지난 실행뿐이고, `.diag`, `.messages`, `.plan`은 테스트 파일의 진단이다. fixture 프로필은 모두 진단 없이 복호된다(`crates/hbs_files/tests/data_files/mod.rs:40-63`).
  - `hbs_cli` 시험에도 중간 층이 깨진 사례가 없다. 있는 것은 자기 참조 고리(`loader_cases.rs:339`, `:380`, `tests/check/calls.rs:268`)인데, 이것은 사슬 읽기 오류다.
- **CX-d.**
  - 기록의 경로와 실행 폴더는 `"*"`로 가려진다(`fixtures/s2/runs/s1_boot.run.jsonl:1`).
  - `RunInputs`를 짓는 함수는 수용상 `hbs_cli`와 같은 다이제스트를 낸다.

### 2.6 사용자 자리의 문제 줄이 기록에 드는가
들지 않는다.
- 머리 `packs`에는 고른 팩과 `PlaceNotRead`에서 온 `NotRead` 항목만 든다. 다른 문제는 `_ => None`이다(`crates/hbs_cli/src/run_inputs.rs:266-292`, `docs/interfaces/hbs_cli.md:1045`).
- 항목의 꼴은 둘뿐이다(`docs/interfaces/hbs_wire.md:462`). 기록에는 문제 줄 종류가 없다.
- 문제 줄은 `hbs check`와 `plan`의 출력, `hbs run`의 stderr로 간다(`hbs_cli.md:550`, `:991`, `load_text.rs:282-283`).
- OD-12 (a)에서 고정하지 않은 사용자 팩은 레지스트리 다이제스트에 들지 않는다.
- 그래서 기계 의존 (2)는 stdout/stderr를 단언하는 시험에만 닿는다. 예: `crates/hbs_cli/tests/check/acceptance.rs:303`의 `assert_eq!(lines_of(&ran.stderr), [USER_NOT_READ])`.

### 2.7 OD-11의 놓는 동작 규칙(I1)이 얼린 1단계 타입을 거부한다
- 규칙: 쌍에 들지 않는 energize 동작은 놓는 동작을 선언해야 한다.
- `fixtures/s1/types/supply.type.toml`의 `on`은 쌍도 놓는 동작도 없다.
- 규칙을 복호기나 레지스트리에 두면 다음이 깨진다.
  - 그 타입을 시뮬레이터에 주는 `crates/hbs_simhost/tests/support/mod.rs:213-217`, `tests/session/mod.rs:601`, `tests/reissues/mod.rs:20`.
  - `crates/hbs_catalog/tests/decode/mod.rs:17-21`.
  - 손 타입(`safe = "none"`과 쌍 없는 `spin`)을 `decode_type(..).value.unwrap()`으로 쓰는 `crates/hbs_cli/src/reply.rs:548-558`, `src/session.rs:1249-1258`.
  - 그 손 타입 글을 쓰는 `src/loader_cases.rs`(224, 828, 980, 1142, 1366, 1616행), `tests/check/calls.rs:345`.
- 규칙이 닿는 자리를 정하거나, 이 파일들을 S3-CS 범위에 넣어야 한다(5절).

### 2.8 OD-34의 `[image]` 키에 주인이 없다
- OD-34 (a)는 DUT 프로필에 이진 선언과 `base`를 요구한다. 이것은 `hbs_bench`의 키다.
- 그런데 S3-CS는 `crates/hbs_bench/**`를 갖지 않고, S3-CB의 목록에도 이 키가 없다.
- 예제 이미지는 ELF다(`app.elf`가 `0x7F ELF`로 시작한다). 그래서 키를 더해도 바이트는 그대로이고 S3-CB로 보낼 수 있다.

### 2.9 설계 14장 `relay8.driver.toml`이 OD-75 (b)로 진단 없이 복호되는가
될 수 있다. 다만 철자 넷을 지시서가 정해야 한다.
- **되는 근거.**
  - 파일 바이트가 설계 14장(342~365행)과 같다.
  - 키는 모두 부록 3 1.2절 1·3항의 키 묶음 안에 있다: `framing`, `channels`, `open_effects`, `identify`, `[verb.*].send`, `[reading.state]`의 `query`/`reply`/`map`, `[safe]`, `[sim]`의 `per_channel`/`state`/요청 템플릿 키.
  - 어느 키도 `tools/policy/wire-fields.txt`에 없다. `kind`, `channels`, `state` 같은 것은 `wire-keys.txt`에 있지만, 그 목록은 JSON 키로만 막는다.
  - 매니페스트에 같은 키가 없으므로 `key-conflict`가 없다. `open_effects`와 `identify`는 기술 파일에 있다.
  - 시간 글 `"200 ms"`는 2단계 TOML의 꼴이다(`ecu_a.sim.toml` `after = "300 ms"`).
- **정해야 할 넷.**
  1. `kind = "ascii"`를 받는다. 부록의 `FramingKind::Line`은 철자를 정하지 않았다.
  2. `identify = "none"`을 글로 받는다. 계획(plan.md 313행)과 부록(116행)은 표 `[identify]`로 적었다. 지금 매니페스트 꼴은 `identify: Option<String>`이다(`crates/hbs_bench/src/manifest.rs:62`, `:383-384`). 설계 4장 17행은 "질의 또는 '없음'"이다.
  3. `Descriptor.transport`를 필수로 두지 않는다. relay8에는 전송 설정 키가 없고, 기본값으로 채우는 것은 금지다.
  4. `open_effects`의 이름 `control_lines`를 받는다.
- **복호 밖의 확인 필요.**
  - `desk3`의 relay1이 `settings = { baud = 9600, dtr = false, rts = false }`를 쓰는데, relay8은 settings 스키마를 선언하지 않는다. S3-CB의 settings 검사에서 걸릴 수 있다. 설계 14장 고침 후보다.
  - `[safe]` 템플릿은 하나다. 그런데 relay@1은 안전 위치가 둘이다(`open`, `closed`). 그 뜻은 계약 35가 정한다.

## 3. 도구와 정책

### 3.1 `hbs_rpc`의 지금 `windows` 기능으로 `containment()`, 생성 시각, `end_recorded`가 되는가
새 기능 없이 된다. 근거는 바인딩 소스를 읽은 것이고, 컴파일해서 확인하지는 않았다.
- 지금 켠 기능: `crates/hbs_rpc/Cargo.toml:13-14`(cfg(windows) 정규 의존): `Win32_Foundation`, `Win32_Security`, `Win32_System_Diagnostics_ToolHelp`, `Win32_System_JobObjects`, `Win32_System_Threading`. dev 의존에는 `Win32_System_Console`만 있다(`:16-17`).
- 이미 쓰는 API: `crates/hbs_rpc/src/windows.rs:14-34`. `IsProcessInJob`, `QueryInformationJobObject`, `JOBOBJECT_EXTENDED_LIMIT_INFORMATION`, `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`, `CreateJobObjectW`, `AssignProcessToJobObject`, `OpenProcess`, `PROCESS_QUERY_LIMITED_INFORMATION|SYNCHRONIZE|TERMINATE`, `TerminateProcess`, `WaitForSingleObject`, `CREATE_SUSPENDED`, `ResumeThread`. PID가 이미 없을 때 `OpenProcess`가 내는 `ERROR_INVALID_PARAMETER` 처리도 `:184-190`에 이미 있다.
- 더 필요한 것과, cargo 레지스트리의 windows-0.62.2 소스에서 그것이 있는 자리
  - `containment()`: `IsProcessInJob(GetCurrentProcess(), None)`와 `QueryInformationJobObject(None, JobObjectExtendedLimitInformation)`의 LimitFlags. `Win32/System/JobObjects/mod.rs:37`, `:60`에는 cfg가 없다. 구조체 `:190-192`는 `Win32_System_Threading`이 켜져 있으면 된다. `BREAKAWAY_OK`(`:579`), `KILL_ON_JOB_CLOSE`(`:589`), `SILENT_BREAKAWAY_OK`(`:597`).
  - 생성 시각: `GetProcessTimes`(`Win32/System/Threading/mod.rs:896`, cfg 없음)가 `FILETIME`(`Foundation/mod.rs:4905`)을 준다. windows Cargo.toml `:376`이 `Win32 = ["Win32_Foundation"]`이다.
  - `own_stamp`: `GetCurrentProcess`(`:679`), `GetCurrentProcessId`(`:684`).
  - `end_recorded`: `OpenProcess`(`:1192`), `GetProcessTimes`, `TerminateProcess`(`:1843`), `WaitForSingleObject`. 살아 있는지는 `GetExitCodeProcess`(`:724`)와 `STILL_ACTIVE`(`Foundation/mod.rs:9891`)로 본다.
  - breakaway로 띄우기: `CREATE_BREAKAWAY_FROM_JOB`(`Threading/mod.rs:2033`, cfg 없음).
- 그래서 plan 487행과 564행의 "(Step 0이 들면)"은 들지 않는 쪽으로 정해졌다.

### 3.2 gate가 쓰지 않는 의존을 거절하는가 (V-l)
거절하지 않는다.
- 뿌리 `Cargo.toml:69-73`에는 clippy lint 넷만 있고 `[workspace.lints.rust]`가 없다. rustc의 `unused_crate_dependencies`는 기본이 allow이고 어디서도 켜지 않는다.
- clippy 단계는 `-D warnings`, `-F disallowed_*`, unwrap 계열만 건다(`tools/gate.ps1:1370-1373`, `:1379-1383`). 기본이 allow인 lint는 켜지지 않는다.
- dependencies 단계는 `cargo deny check licenses sources`뿐이다(`gate.ps1:1357-1360`, `tools/README.md:65`, `:186-189`). `deny.toml`의 절은 `[graph]`, `[licenses]`, `[licenses.private]`, `[sources]`뿐이고 `[bans]`가 없다.
- layers 단계는 선언한 간선이 `crates.<name>.deps` 안에 드는지만 본다(README `:228-230`). 그 간선을 코드가 쓰는지는 보지 않는다.
- `gate.ps1`과 `tools/`에는 unused, udeps, machete가 없다(grep). 찾은 곳: gate.ps1, tools/lib, tools/policy, deny.toml, 뿌리 Cargo.toml.
- 결론: S3-C0의 빈 크레이트와 쓰지 않는 간선은 gate를 지난다. 쓰지 않는 간선이 단계 끝에 남는지는 gate가 보지 못한다.

### 3.3 새 최상위 자리 `templates\`, `conformance\`를 gate가 어떻게 보는가
- **paths(core).** 두 자리는 보호 목록에 없다(`gate.ps1:44-46`, README `:211-214`). 그래서 `path templates/**`, `path conformance/**`로 허가한다. 범위에 없으면 "outside scope"로 실패한다.
- **format(트리 전체).** LF 강제와 링크 금지는 `.rs .toml .ps1 .psm1 .psd1 .cs`, `tools/policy/*`, `ops/hooks/*`에만 걸린다(`gate.ps1:322-338`).
  - 팩 폴더 꼴의 템플릿은 `.toml`이라 LF가 강제된다(지금 `packs/`의 파일은 모두 `.toml`).
  - `.vectors`는 gate가 줄바꿈을 보지 않는다. git도 바꾸지 않는다(`.gitattributes` `* -text`).
- **layers(compile-time reads).**
  - `include_str!`가 `/`로 쓴 문자열 리터럴이고 `macro_rules!` 밖에 있으면, 그 크레이트는 그 파일의 reader가 되어 core 선택에 든다. 그렇지 않으면 "unresolved reader"다(README `:105-126`).
  - compiled-sources 검사는 크레이트 밖의 파일을 리터럴 읽기로만 허용한다(README `:85-98`).
  - 전례: `crates/hbs_catalog/src/fixtures/std_pack.rs:20` `include_str!("../../../../packs/std/pack.toml")`.
  - 실행 때 파일을 열어 읽는 시험은 core 선택이 보지 못한다.
- **scans(legacy 밖의 tracked와 untracked non-ignored 파일 전부, `gate.ps1:236-242`).**
  - 두 자리 모두에 걸리는 것: 텍스트 분류(BOM, NUL, UTF-8, 8 MB. README `:378-397`), 이름 훑기(내용과 경로, `:398-405`), 사적 경로(`gate.ps1:1223-1228`).
  - 증명 훑기는 `places`만 본다. 지금은 `crates/*/src/**`, `packs/**`, `fixtures/s2/packs/std/**`(`tools/policy/names.json:40`)라서 **templates와 conformance는 지금 훑지 않는다.** 증명 훑기는 경로가 아니라 내용만 본다(`gate.ps1:1255-1280`).
  - 전송 필드 훑기는 `.rs`만 본다. 데이터 파일은 보지 않는다(README `:428`).
- **라이선스.** gate의 라이선스 검사는 cargo-deny의 크레이트 라이선스뿐이다. 데이터 파일의 출처와 라이선스는 보지 않는다. 이것은 LC-5, LC-6(`docs/architecture/quality-rules.md:215-216`)대로 검토 몫이다.
- **그 밖.**
  - `.gitignore`는 `target/` 한 줄이라 두 자리는 무시되지 않는다. 다만 어느 깊이든 `target`이라는 폴더는 훑기 밖이 된다.
  - `tools/test-gate.ps1:245`는 자기 names.json fixture를 쓴다. 그래서 실제 `places`를 바꿔도 self-test 기대값과 무관하다.

### 3.4 `windows`의 새 기능이 `Cargo.lock`을 바꾸는가
기능만 더하는 것은 lock을 바꾸지 않는다. 새 간선은 바꾼다.
- lock은 판 4다(`Cargo.lock:3`). 항목은 name, version, source, checksum, dependencies뿐이고 features 칸이 없다(`Cargo.lock:5984-5993`, windows 0.62.2). "features"는 패키지 이름에만 나온다.
- windows 0.62.2의 의존 넷(collections, core, future, numerics)은 optional이 아니다. 기능은 모듈을 여닫는 문일 뿐이라 기능을 켜도 새 패키지가 들어오지 않는다.
- 다만 `hbs_cli`는 지금 `windows`에 의존하지 않는다(`crates/hbs_cli/Cargo.toml:12-30`, `Cargo.lock:2150-2167`). 그래서 S3-C0은 `hbs_cli` 항목에 `"windows 0.62.2"` 줄을 더한다. lock에 windows 판이 셋(0.57.0, 0.61.3, 0.62.2)이라 판이 붙는다. 전례는 hbs_rpc의 `Cargo.lock:2233`이다. 새 `hbs_transport`, `hbs_adapter`도 같은 줄을 갖는다.

### 3.5 기능 통일 때문에 시험 빌드의 `hbs.exe`에 연습 세션 표면이 드는가 (OD-86)
든다. 추론이 아니고 gate의 명령으로 정해진다.
- full 모드: `cargo build --workspace --bins --all-features`(`gate.ps1:1735`)를 한 뒤 `cargo test --all-features`(`:1750`)를 돌린다. 모든 작업공간 크레이트의 모든 기능이 켜진다.
- core 모드: testBins 빌드와 test 모두 `--all-features`다(`:1740-1750`).
- resolver는 "3"이다(`Cargo.toml:2`). 기능 해석은 resolver 2와 같아서, test를 짓는 호출에서는 dev 의존의 기능이 같은 패키지의 bin에도 통일된다.
- 지금도 그렇다: `hbs_cli`의 dev 의존 `hbs_record`, `hbs_files`의 `fixtures`(`crates/hbs_cli/Cargo.toml:27-30`)가 시험의 `hbs.exe`에 들어간다.
- S3-GATE 시험은 `crates/hbs_cli/tests/gate/**`에 있다(plan 665행). 그래서 hbs_cli의 dev 의존이 연습 세션의 기능을 켜게 된다.

제품 코드가 그 표면을 부르지 않는다는 것을 지금 보는 것:
1. **fixture 경로 훑기**(layers, 모든 모드, README `:347-375`): 어느 크레이트든 `src/` 안(`src/fixtures/` 밖, `#[cfg(test)]` 모듈 포함)에서 `fixtures` 마디를 지나는 경로를 거절한다. cfg로 감싸도 거절한다.
2. **기본 기능 빌드**(full 모드만, README `:133-152`, `gate.ps1:1488-1530`): 기능 없이 실행 파일이 지어지지 않거나, 작업공간 크레이트가 `fixtures`로 지어지면 실패한다.
3. **매니페스트 경로 검사**(모든 모드, README `:153-170`, `gate.ps1:619-`): 기본 빌드가 `fixtures`를 켜는 길을 거절한다.
4. `hbs_cli`에는 `[features]`가 없다. 그래서 그 src에 `#[cfg(feature="fixtures")]`를 쓰면 `unexpected_cfgs` 경고가 나고 `-D warnings`에 걸린다(cargo의 check-cfg 규칙에서 추론. 컴파일로 확인하지 않았다).

틈:
- (a) 2와 3은 이름이 `fixtures`인 기능만 안다(`gate.ps1:1517`, `:619-628`).
- (b) `fixtures` 모듈 밖에 `pub`로 둔 cfg 항목(열거 갈래, 메서드)은 1이 보지 못한다. 그런 항목이나 소유 크레이트 안의 `pub(crate)` 항목을, 그 기능을 가진 크레이트가 자기 src에서 `#[cfg(feature="fixtures")]`로 부르면 2도 지나간다.
- (c) `api` 규칙은 시험에도 걸린다(README `:336`). 그래서 hbs_cli의 연습 표면을 막는 데 쓰면 S3-GATE의 시험까지 막힌다. hbs_cli에는 맞지 않는다.

### 3.6 기계 의존 (plan 454행의 (1)(2))
앱 데이터 자리(`%LOCALAPPDATA%\hbstudio\`) 아래 `station\`, `packs\`는 조사 시점에 둘 다 없었다. `hbstudio` 폴더부터 없었다. 그래서 기계 의존 (1)(2)는 지금 없다. 단계 끝에 다시 본다.

### 3.7 G 11절 6의 `api` 규칙(`hbs_workspace`를 계약 51의 읽기 전용 표면에 가둠)을 지금 정책이 어떤 꼴로 표현할 수 있는가
금지 목록 꼴로만 쓸 수 있다. 허용 목록 꼴은 없다.
- 규칙의 칸: name, about, appliesTo, except, moduleImports, ffi, pathAttr, paths, macros, idents(`layers.json:113-203`, `gate.ps1:830-840`). 칸의 꼴을 검증하는 코드는 없다.
- paths는 접두로 맞춘다(`RustScan.cs:286`, `:597-612`). 첫 마디는 뿌리가 되어 별칭까지 풀린다(`:616-624`). 금지 항목을 품는 glob import는 거절한다(`:667`). idents는 코드의 모든 식별자 토큰을 거절하고, 메서드 부름도 포함한다(`:454-459`).
- except는 크레이트 단위다(`gate.ps1:1005-1007`). 경로 단위의 예외는 없다. 시험도 규칙을 적용받는다.
- **첫 걸음(g0).** `{"name":"machine-store-app","appliesTo":["hbs_workspace"],"except":[],"moduleImports":"resolve","ffi":"allow","paths":["hbs_machine_store"],"macros":[],"idents":[]}`. 한 마디 경로가 접두 일치로 그 크레이트 전부를 막는다. knowledge 규칙(`layers.json:186-202`)과 같은 꼴이다.
- **좁힘.** "읽기 전용 표면과 fixtures 밖을 모두 막는다"는 이 꼴로 쓸 수 없다. 쓰는 표면을 열거해야 한다(paths에 쓰는 모듈과 타입, idents에 쓰는 메서드 이름).
- **한계.**
  - (i) 목록이 열려 있다: 뒤에 더한 쓰기 항목은 규칙에 더할 때까지 지나간다.
  - (ii) 값의 메서드, Deref, 트레이트로 닿는 것은 paths가 보지 못한다(README `:340-345`). idents가 일부를 덮는다.
  - (iii) 다른 크레이트가 다시 내보내는 길은 `layers.json:68`의 deps가 막는다(`@pure_data`, `hbs_wire`, `hbs_files`).

## 4. 계약 꾸러미별로 지시서에 넣을 것

### S3-C0
1. `crates/hbs_rpc/Cargo.toml`은 protected에 넣지 않는다(3.1).
2. "이름 댄 간선"(plan 477행)에 `hbs_cli`, `hbs_transport`, `hbs_adapter`의 `windows 0.62.2`를 이름으로 적는다(3.4).
3. 빈 크레이트와 쓰지 않는 간선(`hbs_cli` → `hbs_link`, `hbs_machine_store`, `windows`)은 gate를 지난다(3.2. n-pins는 같은 결론을 추론으로 냈다). 쓰지 않는 간선이 단계 끝에 남는지는 gate가 보지 못하므로 별도 검토와 주도 세션의 단계 끝 점검 항목으로 적는다.
4. hbs_cli에 `[features]`를 두지 않는다. S3-GATE와 S3-N6이 쓸 `hbs_link`, `hbs_engine`, `hbs_machine_store`의 `fixtures`를 hbs_cli dev 의존에 지금 적는다. 뒤의 행은 매니페스트를 고치지 못한다(T-13)(3.5).
5. g0: 3.7절의 `machine-store-app` 규칙과 `layers.json:68`에 `hbs_machine_store`를 더하는 것을 같은 커밋에 둔다.
6. F-8을 인용하는 지시서는 이렇게 적는다: "FFI는 hbs_rpc, hbs_testkit, hbs_transport에 허용된다. 장비 API와 `std::net`은 hbs_transport와 hbs_testkit(루프백)뿐이다"(`layers.json:153`, `:164`).

### S3-CS
1. **범위(엔진 거부, C4):** `crates/hbs_engine/src/fit.rs`, `crates/hbs_engine/tests/stage_two/declarations.rs`, `crates/hbs_engine/tests/stage_two/streams.rs`, `crates/hbs_cli/src/text.rs`.
2. **`crates:`에 더할 것:** `hbs_record`, 그리고 G의 `hbs_workspace`, `hbs_view_source`.
3. **다시 낼 기준 파일:** 2.1절의 37개 경로를 그대로 싣는다. `fixtures/s1/**`는 다시 내지 않는다.
4. **같은 기준을 담은 N 코드(2.1):** `hbs_record`(`src/fixtures/records_b.rs`, `src/fixtures/stage2.rs`, `tests/stage_two_records/mod.rs`), `hbs_wire`(`tests/reissues/mod.rs`, `tests/stage_two_transcripts/data.rs`), `hbs_cli`(`src/link.rs`, `src/session.rs`, `tests/scenarios/peer.rs`)의 줄을 싣는다.
5. **철자 `product_unverified`를 쓰는 N 파일 다섯(차이 4):** V-i의 G 목록에 더해 싣는다.
6. **사용자 자리 줄이 없어질 때 고칠 hbs_cli 파일 열넷**과 `src/loader.rs:463`(`PackPlaces`에 필드가 더해질 때)(2.1).
7. **문서:** 2.1절의 같은 값을 적은 문서는 지금 S3-CS의 문서 범위에 없다. 범위에 넣는다(넣을지는 5절).
8. **G 파일:** 2.2절 (가)와 (라)의 경로를 `path`에 넣는다. (다)는 OD-84의 답에 따라 넣는다. (나)는 OD-84 (iii)대로 그대로 둔다. (마) `crates/hbs_workspace/tests/derived/toml.rs:107-157`은 녹색으로 남아야 한다.
9. **사용자 자리를 읽지 못한 경우**(known-folder 실패 같은 것)에 `NotRead { User }`를 남길지 S3-CS가 정해 적게 한다. 남기면 그것은 기록에 든다(2.6).
10. **바뀌는 std 파일**은 `pack.toml`, `supply.type.toml`, `debugger.type.toml`로 추론된다. relay, console, can, raw가 바이트 그대로인지 확인하게 한다(2.1).
11. **OD-11 I1 규칙:** 얼린 1단계 타입과 손 타입을 거부하는 문제(2.7). 5절의 답을 싣는다.
12. **차례:** S3-CS를 a1, b2, S3-GW1, S3-G5a보다 먼저 병합한다(4절 G 행). S3-CS 다음 S3-CX다(2.5). `crates/hbs_cli/src/text.rs`를 쓰는 S3-C2a r1, S3-C1b e와의 차례(C5).

### S3-CB
1. 규칙은 별도 함수로 둔다.
2. 수용: "`desk3.bench.toml`이 지금처럼 진단 없이 복호되고 `bench_desk3()`와 같다". 규칙이 복호기 안에서 돌면 `crates/hbs_files/tests/data_files/mod.rs:52-55`와 G의 `crates/hbs_workspace/tests/derived/toml.rs:107-157`이 깨진다(2.4).
3. 이 조건이 지켜지면 S3-CS로 옮길 규칙은 없다.
4. settings 검사가 `desk3`의 relay1 settings(relay8에 settings 스키마 없음)에 걸릴 수 있다(2.9).
5. OD-34 `[image]` 키를 이 꾸러미로 보낼 수 있다. 바이트는 그대로다(2.8. 보낼지는 5절).

### S3-C1
- **b의 범위:**
  - `crates/hbs_rpc/**`
  - `crates/hbs_cli/src/link.rs`
  - `crates/hbs_simhost/src/serve.rs`
  - `crates/hbs_simhost/tests/support/mod.rs`
  - `crates/hbs_simhost/tests/support/sessions.rs`
  - 값은 `reserve: 0`이다. `docs/interfaces/hbs_sim.md:1028`을 고칠지는 5절이다.
- **b의 지시:** "새 `windows` 기능 없이 쓴다. 기능이 모자라면 멈추고 보고한다." 이 행의 gate가 컴파일로 확인한다(3.1). `Termination` 갈래, `Lane::Kick`, `ErrorKind::NotInThisStage`는 하류를 깨지 않는다(C1).
- **g(계약 51):**
  - 앱의 읽기 표면은 한 모듈에 두고, 쓰기(허용, 잠금, 통전 기록부, 허가, 적합성 결과 쓰기)는 따로 이름 붙은 모듈에 둔다.
  - 읽기 표면의 타입은 쓰는 타입을 돌려주지 않고, 그 타입으로 Deref하지 않고, 쓰는 트레이트를 구현하지 않는다.
  - 쓰는 메서드의 이름은 읽기 표면의 이름과 겹치지 않는다.
  - 이 경계를 지키지 않으면 V-8의 둘째는 서지 않고 OD-41 (b)로 간다(3.7).

### S3-C2a
- **r1의 범위:**
  - `crates/hbs_record/**`, `crates/hbs_wire/**`의 기록 몫, `crates/hbs_run_store/**`
  - 하류: `crates/hbs_cli/src/run.rs`(Header, RoleRef), `crates/hbs_cli/src/output.rs`(시험 모듈의 FileResult), `crates/hbs_cli/src/text.rs`(FoldError)
  - R12나 R4가 기존 구조체를 바꾸면 `crates/hbs_engine/src/run.rs`(StreamEvent `:922`)를 더한다. 그렇지 않으면 hbs_engine은 범위에 없어도 된다.
  - 보호: `tools/policy/wire-fields.txt`
- 적는다: "`run.rs:162`의 `stage`를 바꾸는 것은 기계적 맞춤이 아니다(R8, 바이트가 바뀐다)." 관련 기준은 2.3절이다.
- `crates/hbs_wire/src/line_write.rs:47-68`, `:168-188`의 `_ => Err(unencodable(..))`를 단계 표지로 바꾸는 것은 r1의 몫이다(C2).

### S3-C4
없음(세 조사에 이 꾸러미에 닿는 근거가 없다).

### S3-CX
- CX-c (i)과 CX-d는 1·2단계 기준 바이트를 바꾸지 않는다(2.5). S3-CS 다음 S3-CX의 차례가 선다.
- CX-c (i)이 바꾸는 출력은 `crates/hbs_cli/src/loader.rs:1193-1214`의 멈춤이다. 그것을 담은 기준 파일과 시험은 없다.

### S3-C1b
- **e의 범위:**
  - `crates/hbs_engine/**`
  - `crates/hbs_cli/src/session.rs`(`:606`, `:1741`)
  - **`crates/hbs_cli/src/text.rs`**(EngineError의 새 갈래, 차이 5)
  - 문서: `hbs_engine.md:540`과 `hbs_cli.md:207`의 문장
- **32a의 계약(3.5):**
  - 연습 세션 표면은 이름이 `fixtures`인 기능 뒤에 둔다.
  - 공개 이름은 `hbs_engine::fixtures::…`, `hbs_link::fixtures::…` 아래에만 둔다.
  - `fixtures` 모듈 밖에서 그 기능이 더하는 항목은 `pub(crate)`로 둔다. 전례: `hbs_catalog/src/registry.rs:135-146`, `hbs_plan/src/plan.rs:153-156`·`:250-254`, `hbs_view_source/src/view.rs:341-346`.
  - 제품 열거형에 cfg 갈래를 두지 않는다.
  - 이렇게 하면 OD-86의 "제품 코드가 부르지 않음"은 새 정책 없이 3.5절의 1~3이 본다. `api` 규칙은 쓰지 않는다.

### S3-C2f
없음(세 조사에 이 꾸러미에 닿는 근거가 없다).

### S3-C3a
- d의 "그 시험"은 `crates/hbs_files/tests/file_kinds/mod.rs`(34행)이다. G에는 고정한 시험이 없고 G의 `FileKind` match는 와일드카드다(V-j).

### S3-C2b
- **32b(b1)의 계약:** S3-C1b의 32a와 같다(3.5). 공개 이름은 `hbs_link::fixtures::…` 아래에만 둔다.

### S3-C3b
없음(세 조사에 이 꾸러미 이름으로 닿는 근거가 없다).

### S3-C3 행 e(tools 조사의 표기 그대로)
조사는 첫 파일을 `templates\`, `conformance\`에 넣는 행을 "S3-C3 행 e"로 적었다. S3-C3a와 S3-C3b 중 어디인지는 적지 않았다(5절). 그 행의 지시서에 적을 것(3.3):
- 범위 `path templates/**`, `path conformance/**`, `path fixtures/s3/conformance/**`.
- 싣는 크레이트는 파일마다 리터럴 `include_str!`로 싣는다. 실행 때 읽는 시험이 있으면 그 크레이트를 `crate` 줄에 둔다.
- `.vectors`의 LF와 바이트 성질은 시험으로 고정한다(AGENTS 7절).
- 파일마다 규격의 이름과 절을 적고 출처를 보고한다(LC-5, LC-6).
- `conformance\`에 데모 타입의 벡터 파일을 두지 않는다(OD-adapter-4 (c)). 두면 증명 훑기에 걸린다.
- 이 행 병합보다 먼저 `names.json:40`의 `places` 조정이 base에 있어야 한다(5절).

### G 행 a0~d2
세 조사에 이름이 나온 G 행만 적는다. 나머지 행은 세 조사에 근거가 없다. 범위의 출처는 G plan 7.1·7.2절, views 4.3·4.5절, views 195·465행의 a1 "기존 줄"이다.

| 파일 | a1 | b2 | S3-GW1 | S3-G5a |
|---|---|---|---|---|
| `crates/hbs_workspace/src/registry.rs`, `src/folders.rs`, `src/derived.rs` | 범위 | 아니오 | 범위(`src/*.rs`) | 아니오 |
| `crates/hbs_workspace/src/fixtures/analysis.rs` | 범위 | 아니오 | 아니오 | 아니오 |
| `crates/hbs_workspace/tests/registry/{places,project_file,rebuild}.rs`, `tests/derived/packs.rs`, `tests/analysis/complete.rs`, `tests/fixture/contract27b.rs`, `tests/surface/contract27b/mod.rs`, `tests/derived/toml.rs` | 범위 | 아니오 | 시험만 돌린다(범위는 `tests/projection/**`) | 아니오 |
| `crates/hbs_view_source/src/strip.rs` | 아니오(`outline.rs`, `view.rs`만) | 범위 | 아니오 | 범위(`src/*.rs`) |
| `crates/hbs_view_source/tests/part2/{completion,strip}.rs`, `tests/surface/part2.rs` | 손 분석을 짓는 자리로 듦 | 시험만 돈다 | 더 돌릴 크레이트로 돈다 | 시험만 돈다(범위는 `tests/highlight/**`) |

- 그래서 S3-CS를 a1, b2, S3-GW1, S3-G5a보다 먼저 병합하는 결정의 차례가 그대로 맞다.
- **d1:** base 앞에 3.7절 g0 규칙을 좁힌다. paths와 idents에 쓰는 표면을 열거하고 `hbs_machine_store::fixtures`는 넣지 않는다.

### 목록 밖 꾸러미(조사가 이름 댄 것)
- **S3-N4e와 S3-N6:** 1.4절의 파일과 줄을 그대로 싣는다: `tests/args/mod.rs:105-114`, `:184-193`, `:428-434`, `tests/binary/mod.rs:99-107`, `:124-127`, `src/command.rs:119`, `:123`, `main.rs:46`, `:57`, `:194`, `:225`. 그리고 `tests/fmt/args.rs:76`, 명령 목록 글, `load_text.rs:688`(OD-58)도 싣는다.
- **S3-N6:** "팩 그룹 파일 고르기를 S3-N9p 함수로 바꾸는 자리는 `crates/hbs_cli/src/loader.rs:780-790`과 `:885-940`(`reach`, `called`)이다. 시험 기대는 `src/loader_cases.rs:1251-`이고 바뀌지 않는다."
- **S3-N2, S3-N4l, S3-GATE:** 3.5절 틈 (b)를 별도 검토 항목으로 넣는다. ADR 0026 `:18`의 목록에 hbs_engine, hbs_link, hbs_cli가 모두 있다. 기계로 보려면 도구를 넓혀야 하는데 지금은 없다.

## 5. 주도 세션이 정할 것

1. **`crates/hbs_cli/src/text.rs`의 차례.** S3-CS, S3-C2a r1, S3-C1b e를 곁에 돌리지 않을지, 병합 차례를 어떻게 둘지(C5).
2. **`docs/interfaces/hbs_sim.md:1028`.** S3-C1 b가 고칠지(C1).
3. **OD-11 I1 규칙이 닿는 자리.** 복호기나 레지스트리에 두면 얼린 `fixtures/s1/types/supply.type.toml`과 손 타입을 쓰는 hbs_simhost, hbs_catalog, hbs_cli 파일이 깨진다. 규칙의 자리를 정할지, 그 파일들을 S3-CS 범위에 넣을지(2.7).
4. **OD-34 `[image]` 키의 주인.** S3-CS는 `crates/hbs_bench/**`를 갖지 않고 S3-CB 목록에도 없다. S3-CB로 보낼지(2.8).
5. **OD-84의 답.** (다)의 G 파일을 S3-CS 범위에 넣을지가 여기에 달렸다(2.2).
6. **S3-CS 문서 범위.** 2.1절의 같은 값을 적은 문서(`hbs_record.md`, `demo-pack.md`, `hbs_wire.md`, `hbs_cli.md`, `fixtures/README.md`)를 넣을지.
7. **relay8 기술 파일의 철자 넷**(`kind = "ascii"`, 글 `identify = "none"`, `Descriptor.transport` 필수 아님, `open_effects`의 `control_lines`)과 그것을 정할 지시서. 그리고 `desk3` relay1 settings에 대한 설계 14장 고침 후보, `[safe]` 템플릿 하나와 relay@1 안전 위치 둘의 뜻(계약 35)(2.9).
8. **`names.json:40`의 `places` 조정.** `"templates/**", "conformance/**"`를 더해 첫 파일을 넣는 행 병합보다 먼저 base에 둔다. 그 전에 들어간 `demo` 이름은 gate가 보지 못한다(T-12). 그리고 그 행("S3-C3 행 e")이 어느 꾸러미인지(3.3).
9. **gate가 못 보는 것의 점검.** 쓰지 않는 간선이 단계 끝에 남는지(3.2)와 3.5절 틈 (b)를 단계 끝 점검과 별도 검토 항목으로 둘지. 도구를 넓히는 것은 지금 없다.
10. **T-1 거부를 fmt에도 걸지.** 걸면 `crates/hbs_cli/tests/fmt/args.rs:76`의 행이 바뀐다(1.4).
11. **r1의 hbs_engine 범위.** R12나 R4가 기존 구조체를 바꾸는지에 따라 `crates/hbs_engine/src/run.rs`를 r1 범위에 넣는다(C2).
12. **CS-b가 사용자 팩 자리를 `AppPlaces` 필드로 더하는지.** 더하면 `crates/hbs_workspace/src/folders.rs:97-102`의 컴파일이 깨진다(2.2 (라)).
13. **계획에 반영할 차이 다섯.**
    - 차이 1: F-8의 "hbs_transport만 FFI"를 1.1절대로 고친다.
    - 차이 2: `AppPlaces.product_packs`가 있고 사용자 팩 자리와 `Product`를 내는 적재기가 없다.
    - 차이 3: `RunStore`의 `folder()`, `run()` 접근자.
    - 차이 4: V-i의 N 파일 다섯.
    - 차이 5: S3-C1b e의 `EngineError::NotInThisStage`가 `crates/hbs_cli/src/text.rs`를 범위에 넣는다.
14. **기계 의존 (1)(2).** 지금은 없다. 단계 끝에 다시 본다(3.6).
15. **계약 51의 경계.** 지키지 못하면 V-8의 둘째는 서지 않고 OD-41 (b)로 간다(3.7).
