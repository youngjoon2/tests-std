# UXR-L1 보고
- rev: 24 | package: UXR-L1 | status: done
- branch: pkg/UXR-L1 | commit: 516331082e057006b85056da946d5c00bde06e8d | gate: PASS

(주도 세션이 옮김: 에이전트가 `target\uxr\report.md`를 쓰지 못해 마지막 메시지의 본문을 이 파일로 옮겼다. 표의 서식만 줄였다.)

## 변경 요약

- **I1 기술 파일·템플릿 진단.** `hbs_bench`의 기술 파일·RSP 상대·템플릿 진단 약 120개를 `Diagnostic::paired`로 짓는다(영어 바이트 그대로, 한국어 더함). `hbs_files::driver_descriptors`도 같다. 시험: `hbs_bench` `tests/descriptor_words/`, `hbs_files` `tests/descriptors/words.rs`.
- **I2 팩 설치·팩 명령 거부.** `hbs_files::executable_pack`의 오류가 짝이다(영어 `String` 함수는 두고 짝 함수 `Files::read_paired`, `for_install_paired`, `member_paired`, `native_driver_paired`, `Interpreter::pin_paired`, `VendorLibrary::pin_paired`, `InstallRefusal::text`를 더함). `hbs_cli`의 팩 명령·설치와 드라이버 gdb·t32가 짝 함수를 쓴다. `hbs_cli`의 `same`, `LocalizedText::from`, `impl Into<LocalizedText>`는 모두 없앴다. 시험: `hbs_files` `tests/language/`, `hbs_cli` `tests/lang_ko/`, `tests/pack_commands/pkx.rs`.
- **I3 PC 저장소.** 코덱·쓰기·저장소 오류가 짝이다. 새 갈래 `StoreError::Malformed { file, detail: StoreDetail, excerpt }`. `Format { detail: String }`은 "파일·팩이 쓴 값 그대로"로 남김(`hbs_workspace`가 그 꼴로 짓는다). `Conflict`, `WriteBusy`의 `detail`도 `StoreDetail`. 운영체제의 글에 `운영체제 원문` / `OS raw text`. 시험: `hbs_machine_store` `tests/storage/words.rs`, `tests/contract/`.
- **I6 이미지·디버거 배치.** `ImageError::detail_in` 고정 짝, `Layout::read_paired`, `settings_paired`, `hbs_cli` `load_text`가 짝을 씀. 시험: `hbs_files` `tests/language/`.
- **I11 `passed`.** `hbs_cli.md`가 고정한 기계 낱말이라 바꾸지 않음(`hbs_cli.md`의 UXR-L1 절).
- **판정 2: 제품 드라이버·simhost·calc.** `hbs_driver_std`(약 240), gdb, t32, `hbs_simhost`, `hbs_cmd_calc`, `hbs_transport`, `hbs_sim`의 사람용 글을 짝으로 지었다. 전송(`hbs_wire`, `hbs_adapter`)이 한 글만 나르므로 경계에서는 영어 반쪽을 바이트 그대로 싣는다. 경계 함수: driver_std `io::wire_text`, gdb·t32 `fault::Fault::wire`, `fault::wire_text`, simhost·calc `text::on_wire`, `text::on_console`.
- **N 크레이트의 남은 한 글 문.** `hbs_catalog`의 `same` 셋과 `translation: None` 하나 → 철자 짝과 `Diagnostic::raw`. `hbs_plan`의 암묵 `From` 약 60개와 `impl Into<LocalizedText>` 둘 → `LocalizedText::raw`나 짝. `hbs_cli`, `hbs_simhost`도 같다. 범위 크레이트의 제품 코드에서 0.
- **원문 표지 한 꼴.** `파서 원문`/`parser message`, `TOML 해석기 원문`, `통신 원문`/`Transport message` → `해석기 원문`/`Parser raw text`, `엔진 원문`/`Engine raw text`. 남긴 둘은 아래.
- **금지 이형·문법·문체.** `아니오이면`→`아니요이면`, `해시`→`다이제스트`, `Safe plan`→`Safety plan`, `무인 허가`→`무인 실행 허가`, `product place`→`product location`. 값 뒤 받침 조사를 고친 한국어 틀 약 110개(catalog 58, plan 12, cli 약 35, bench 약 10). 영어 `1 <복수형>` 고침. 사람용 글의 `Debug` 꼴을 낱말로(plan의 `Data`·`DataRate`, cli `bench/target.rs`).
- 그 밖: `hbs_transport`에 `words` 모듈(`Words`, `description_in`). `hbs_sim`의 `TwinReply::Rejected`·`OutsideRating`과 세션의 `Rejected`는 `detail`이 `LocalizedText`. `hbs_schema`에 `LocalizedText::raw`, `Diagnostic::paired`, `Diagnostic::raw`. `same`과 두 `From`은 `raw`를 부르는 "없어지는 문"으로 남김. 계약 문서 열셋에 「UXR-L1」 절. 하위 에이전트들이 크레이트를 나눠 고쳤고 통합·컴파일·시험·gate·커밋은 구현 에이전트가 했다.

## 수용 기준별 근거

1. **ACC-7.23 N 쪽.** `hbs_cli` `tests/lang_ko/`가 실제 `hbs.exe --lang ko`로 명령마다 거부 경로 하나를 돈다(run --simulated, plan, run --bench, run --suite, check 셋, plan --suite, fmt, export, convert, pack test·enable·dev·list·digest·install·disable, probe, safe, permit list, 명령 없음·모르는 명령·`help extra`, help, engine). 시험 `every_run_and_file_command_refuses_in_korean`, `every_pack_command_refuses_in_korean`, `the_bench_permit_engine_and_top_level_commands_refuse_in_korean`(변이: 거부 틀이 영어로 돌아감, 표지 없는 OS 글), `the_detector_finds_english_prose_and_passes_spellings_paths_and_raw_text`(검출기 자체). 크레이트별 시험: `hbs_bench` `tests/descriptor_words/`, `hbs_files` `tests/language/`, `tests/descriptors/words.rs`, `hbs_machine_store` `tests/storage/words.rs`, `hbs_driver_std` `tests/words/mod.rs`, `hbs_transport` `tests/words/unit.rs`, gdb·t32 단위 일곱, simhost 열, calc 넷, `hbs_sim` `the_refusals_of_the_arguments_are_english`, `hbs_plan` `tests/scenarios/binding/expansion/`. 밖의 글과 표지는 위 시험과 `hbs_cli` `src/presentation.rs`의 단위 시험 둘.
2. **ACC-7.24 N 쪽.** `tests/language_sources/`의 `the_one_text_doors_are_the_listed_places`가 모든 크레이트 제품 코드의 `::same(`, `LocalizedText::from`, `translation: None`을 손 목록 `DOORS`(hbs_link `command/process.rs` 2, hbs_runs `load.rs` 1·`reviewed_input.rs` 3, hbs_view_run `panel.rs` 1·`person.rs` 1, hbs_workspace `example.rs` 1·`new_project.rs` 1)와 견준다. 변이: `hbs_plan` `cells.rs`에 `same`을 되살리자 실패, 되돌림. 암묵 `.into()`는 문 셋을 빼고 전체를 컴파일해 찾았다: 제품 코드의 남은 암묵 자리는 `hbs_workspace` `example.rs`의 `?` 하나.
3. **ACC-7.26·7.27 N 쪽.** `the_korean_texts_hold_no_english_sentence_and_follow_the_grammar`(영어 문장, 합쇼체, 두 꼴 조사, 값 뒤 받침 조사. 변이: `hbs_sim` 한국어 틀에 영어 절 → 실패, 되돌림), `no_banned_variant_stands_in_these_crates`(금지 꼴과 옛 표지), `each_check_finds_its_fault_in_a_hand_made_line`(검사 자체). 영어 단수는 행동 시험(`hbs_files` 아카이브 `1 byte`, simhost·calc 수 줄, transport).
4. 범위 크레이트의 시험은 새 글로 고쳤다. 화면 크레이트 시험이 글자 그대로 견주는 글은 남겨 그 시험은 모두 통과한다.
5. 핵심 gate PASS(`crate` 줄의 시험 포함).

## 설계 결정과 이유

1. 지적의 모양은 그대로 두고 생성자 `paired`, `raw`를 더했다(필드가 공개이고 `hbs_workspace`와 뷰 시험이 필드로 짓고 읽는다). `paired`는 영어를 `message`, 한국어를 `translation`에.
2. `same`과 두 `From`은 범위 밖이 쓰므로 남겼다. 이제 `raw`를 부른다.
3. 전송 경계는 영어 반쪽(운반 타입이 한계 크레이트의 것). 기록과 대화록 바이트는 그대로.
4. `StoreError::Malformed` 새 갈래(`Format`의 타입을 바꾸면 `hbs_workspace::registry`가 깨짐). `StoreDetail`과 `ArchiveError::Staging.cleanup`은 clippy의 큰 `Err` 규칙 때문에 상자에 담음.
5. 원천 검사 시험은 `hbs_cli` 한 모듈(IO 크레이트라 파일을 읽음, `fx_cli2/sources.rs`가 앞선 예).
6. 역따옴표로 적은 고정 철자는 값으로 보지 않는다.
7. 뜻이 코드만으로 분명하지 않은 글은 말 그대로 옮겼다(예: `map needs one word/enum capture`, `register mask`, `ELF machine`).

## gate 출력

```
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 4008 file(s) from 115 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 1040 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, links, vendor, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것

- 글자 그대로 고정된 글이라 바꾸지 않음(시험의 `PINNED`·`BANNED_PINNED`): 값 뒤 조사 다섯(`fixtures/s2/errors/boot.messages`, 설계 6.9절: `hbs_script` `kind.rs`, `hbs_plan` `message.rs`), `hbs_plan` `head.rs`(`hbs_knowledge_mcp` 시험), 옛 표지 `OS message`(`hbs_files` `input.rs`; `hbs_workspace`, `hbs_view_problems`, `hbstudio` 시험이 견줌), `Engine detail`/`엔진 세부 원문`(`hbs_engine_client` `types.rs`), 두 언어가 한 줄에 든 `hbs-sim.exe` stderr 줄(`hbs_sim.md` 24절).
- 영어 반쪽에 남은 `Debug` 꼴: 기록과 대화록에 닿는 바이트라 그대로(driver_std 약 20, gdb·t32 `fault::kept_debug`, simhost·calc). 한국어 반쪽은 낱말.
- 영어로 남은 제품 글: `hbs_engine_client`가 `hbs_rpc::Error.detail`·`WireError` detail에 넣는 넷, `hbs_plan` `closure.rs`의 닫힘 한도 글, `impact.rs`의 `(unknown duration)`, `hbs_files` `save.rs`의 "temporary file numbers are used up", `HeldPathError::cause_in`과 `PartProblem::Unreadable`의 세부, 저장소 코덱 serde 메시지 속 `repeated member {key}`.
- 밖의 글인지 가리지 못한 자리: `hbs_transport`의 OS 코드 없는 detail(일반 표지 `원문`), TCP 모드 복구의 섞인 글, `hbs_cli`의 run_store 세부(엔진 쪽으로 봄), `std::path::absolute("")`의 글, 엔진 제어의 모르는 JSON 줄.
- `hbs_bench` `read.rs`의 `Findings`는 한국어를 `message`에 둔다(`paired`와 반대, 두 언어는 맞음). `layer.rs`의 `features-dropped` 한국어는 값 뒤 조사(설명서가 글자 그대로 실음). gdb·t32의 전송 오류 한국어는 `fault::transport_korean`이고 `hbs_transport::words`로 옮기지 않음.

## 의존성과 lock 변경

없음.

## 문서에 고칠 것

- `docs/manual/README.md`: `ask` 도움말 "아니오이면" → "아니요이면"(819·2568줄 근처), csv·단위 글(1354·3813·4126줄 근처), DUT 프로필·역할 경고 글.
- `docs/design/06-script-format.md` 252줄 `ask` 행(보호 경로).
- `docs/interfaces/scenario-csv.md` 142줄, `docs/adr/0066-external-csv-conventions.md` 27줄(결정 기록이라 그대로 둘 수도).
- `docs/spec/functional-spec.md`(언어, 팩 설치, PC 저장소), `docs/architecture/code-map/io.md`·`pure.md`(`hbs_transport/src/words.rs`, gdb·t32 `src/fault.rs`, `hbs_cmd_calc/src/text.rs`, `Diagnostic::paired`/`raw`, `LocalizedText::raw`).
- `docs/spec/ux.md` 13.1·13.4절(남은 옛 표지 둘, 드라이버는 안에서 짝이고 전송에는 영어), `docs/spec/requirements.md` ACC-7.23·7.24·7.26·7.27의 시험 자리.

## 리드에게 요청

1. 원문의 지적을 타입으로 가르기(화면 쪽과 함께여야 함).
2. 전송이 두 언어를 나르는 계약 변경(`hbs_wire` detail, `hbs_adapter::DeviceError.detail`, `hbs_rpc::Error.detail`). 그전까지 드라이버·simhost·calc의 한국어 반쪽은 시험에만 닿는다.
3. 기준 파일의 계약 변경: `fixtures/s2/errors/boot.messages`의 값 뒤 조사 다섯과 `hbs_knowledge_mcp` 시험의 글.
4. 화면 쪽 언어 꾸러미가 바꿀 옛 표지 둘과 그 시험(`OS message`→`OS raw text`, `Engine detail`/`엔진 세부 원문`→`Engine raw text`/`엔진 원문`), 바꾼 뒤 `BANNED_PINNED`의 줄을 지움.
5. 화면 쪽이 짝 접근자로 옮길 자리: `hbs_assist` `review_state.rs`의 `Impact.subject` `.into()`, `hbs_workspace` `run_inputs.rs`의 `ImportTarget::Unreadable` 세부.
6. 용어집에 없는 낱말: `체크섬`, `타깃 배치`, `준비 폴더`, `허용 키`, `통전 의도`, `자리표시`.
7. gate 정책: 한 글 문을 막는 API 규칙은 남은 자리가 없어진 뒤.

REPORT UXR-L1 516331082e057006b85056da946d5c00bde06e8d gate=PASS
