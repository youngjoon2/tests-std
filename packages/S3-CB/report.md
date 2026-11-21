# S3-CB 보고
- rev: 15 | package: S3-CB | status: done
- branch: pkg/S3-CB | commit: 128e5baece27e82a2cb92f10d6d5f1cd7284d32a | gate: PASS

## 변경 요약

### 본문

- **커밋.** `128e5baece27e82a2cb92f10d6d5f1cd7284d32a` (base `b1900ccaa95510b8e3559306bef7637da701c7f5`에서 커밋 하나). 이 행은 혼자 했다.
- **한 일.** `hbs_bench`에 3단계의 순수 규칙 넷을 진짜 본문으로 더하고 `hbs_bench.md`에 31절을 썼다. 단계 표지는 없다.
  1. 주소의 꼴과 정규형: 새 모듈 `src/address.rs`. `TransportAddress { Tcp { ip: [u8; 4], port }, Serial { com } }`, `TransportAddress::read(&Address) -> Result<_, AddressProblem>`, `normal_form() -> String`. 받는 꼴은 `tcp:<IPv4>:<포트>`와 `serial:COM<n>`(`\\.\` 앞머리, `COM`의 대소문자, 번호와 포트의 앞의 0을 같게 읽는다). 그 밖은 갈래 열하나의 `AddressProblem`으로 거부한다. 복호기와 따로 부르는 함수이고 `decode_bench`는 그대로다.
  2. 장비 신원 상태: 새 모듈 `src/identity.rs`. `identity_state(expect, &ReportedIdentity) -> IdentityState { Matched, NotDeclared, Unverifiable, Mismatched { gaps } }`. fail-closed로 비교한다(바이트 비교, 빠진 키는 불일치, 겹친 키는 불일치, `expect` 없음은 `NotDeclared`, `NoQuery`는 `Unverifiable`).
  3. `min_from`: `EffectiveLimit`에 `min_from: Option<BoundSource>`와 `rating_min: Option<Quantity>`를 더했다. 같은 하한은 `Rating`이고, `min`의 값과 철자, 다른 멤버는 그대로다.
  4. `[image]`의 형식 선언: 표 꼴의 키 `format = "elf" | "ihex" | "binary"`, `Image::format: Option<ImageFormat>`. 다른 낱말은 `word-unknown`, 글이 아니면 `value-type`이다. 매니페스트의 닫힌 낱말 도우미 `word`를 `read.rs`로 옮겨 함께 쓴다.
  - 문서: `hbs_bench.md`의 머리, 1절, 9절, 10절, 15절의 블록, 16.2절, 16.5절, 19절, 20절, 21절, 25절, 26.2절을 사실에 맞췄다. 새 31절에는 근거, 표면, 주소 표, 신원 사례 표, `min_from` 표, `format` 표, 보장, 가정하면 안 되는 것, 하지 않은 것, 더 정한 것(17개), 시험이 있다.
  - 시험: 새 모듈 `tests/addresses`, `tests/identities`. `tests/ratings`, `profile_keys`, `chains`, `fingerprints`, `surface`에 시험을 더했다. 기존 시험의 리터럴 `ratings`, `skeleton`, `chains`, `dut_values`, `profile_keys`와 fixture `image_app`에는 새 멤버만 적었다. `properties`의 생성 낱말에 `format`, `elf`, `binary`를 더했다.
- **계획과 달라진 곳과 이유.**
  - 수용 3의 `tcp:localhost:20000`은 "읽힌다"가 아니라 `HostName`으로 거부된다. 주도 세션의 결정(TCP는 IP 숫자 꼴만)이 앞의 글보다 앞선다.
  - 수용 5(`settings`·`target` 검사)는 하지 않았다. 주도 세션의 결정이 이 검사를 `hbs_plan`(S3-C4 p)으로 옮겼다. 문서는 9절, 16.2절, 19절, 20절, 26.2절, 31.8절에 그 자리를 적는다. `resolve_wiring`의 답은 바뀌지 않았다(`TargetInvalid`를 내지 않는다).
  - `rating_min`을 더했다. 계획에는 `min_from`뿐이지만, 주도 세션의 결정("묶음의 하한이 이겨도 정격의 하한은 호출자가 볼 수 있어야 한다")을 지키려면 필요하다. 가드(`hbs_engine::guard`)는 교집합을 구한 뒤 정격을 갖고 있지 않다.
- **주도 세션에 넘길 요청.** 아래 "리드에게 요청"의 R1~R8.

## 수용 기준별 근거

1. **주소 표.** 31.2절에 받는 꼴의 표와 거부 갈래 열하나의 표가 있다. `tests/addresses`의 `a_tcp_address_is_an_ipv4_address_and_a_port`, `a_serial_address_is_a_com_port_by_number`, `every_other_text_is_refused_with_its_reason`(USB 식별 꼴, `tcp`·`serial` 밖의 전송, 빈 호스트와 빈 포트, IPv6, 이름을 포함한 60여 행), `the_first_fault_in_the_order_of_the_form_is_the_reason`이 표의 행을 하나씩 본다. 속성 `any_text_reads_without_a_panic_and_its_normal_form_reads_back`은 읽힌 값의 정규형을 다시 읽으면 같은 값임을 본다. 다른 꼴로 고쳐 읽히지 않는다는 뜻이다.
2. **정규형.** `the_spellings_of_one_device_give_one_normal_form`(대소문자, `\\.\`, 앞의 0), `other_devices_give_other_normal_forms`, `the_normal_form_starts_with_its_transport`, 속성 `the_normal_form_is_one_text_per_address`(값이 같은 것과 정규형이 같은 것이 같다), `every_spelling_of_a_com_port_gives_its_normal_form`, `leading_zeros_of_a_port_give_its_normal_form`가 본다. 꼴은 31.2절에 적었다.
3. **복호와 따로.** `desk3_decodes_as_before_and_its_addresses_read_as_the_table_says`: `decode_bench(tree_bench_desk3(), Some("desk3"))`는 진단이 없고 `bench_desk3()`와 같다. 다섯 주소의 답은 `psu1` 읽힘, `relay1`·`con1`·`can1` `UsbIdentity`, `t32` `HostName`이다(주도 세션의 결정). `AddressProblem`에는 표지 갈래가 없다. 기존 `decode_files::desk3_decodes_into_its_bench`와 `bench_files`도 그대로 통과한다.
4. **신원 상태.** 31.3절의 사례 표 I1~I11. `tests/identities`가 행마다 본다: `without_expect_the_state_is_not_declared`, `a_driver_without_a_query_is_unverifiable`, `every_declared_key_with_its_bytes_is_a_match`, `a_text_that_differs_in_a_byte_is_a_mismatch`, `a_missing_key_is_a_mismatch`, `an_absent_or_unreadable_report_is_a_mismatch`, `a_key_reported_twice_is_a_mismatch`, `the_gaps_follow_the_order_of_expect`, `the_supply_of_desk3_is_checked_by_its_expect`. 속성 `a_match_is_only_every_declared_key_once_with_its_bytes`는 `Matched`가 `Fields` 보고에서만, 선언된 키가 모두 한 번씩 바이트로 같을 때만 나옴을 본다. 틈은 받은 글을 그대로 든다.
5. **`settings`와 `target`.** 주도 세션의 결정으로 범위에서 빠졌다(위). `resolve_wiring`의 2단계 답은 그대로다(`wiring_table` 전부 통과).
6. **`min_from`.** `ratings::min_from_names_the_side_of_the_minimum_and_the_rating_floor_stays_seen`(31.4절 표의 여섯 행), `min_from_is_none_exactly_when_min_is`. 기존 `ratings`의 네 시험과 `skeleton`은 새 멤버를 적은 것 말고 기대값이 그대로다(`max_from`, `origin`, `min_origin`, `Short`, 오류).
7. **`[image]`의 형식 선언.** `profile_keys::an_image_declares_its_format_by_one_of_three_words`, `an_image_format_of_another_word_or_kind_is_refused`, `every_format_word_reads_back_as_its_format`, `chains::an_image_format_comes_with_the_image_table_that_writes_it`(`extends`에서 통째로 바뀜), `fingerprints::an_image_format_does_not_change_the_text`. 1·2단계와 데모의 프로필은 `decode_files`, `decoded`, `demo_project`, `hbs_files`의 `data_files`·`example_files`·`demo_files`가 같은 값으로 본다. 16.5절과 25절이 키와 진단을 적는다.
8. **기준과 하류.** `fixtures\` 아래는 바뀌지 않았다(`git diff --stat`에 없다). 범위 파일의 `crate` 크레이트 일곱(`hbs_files`, `hbs_plan`, `hbs_record`, `hbs_engine`, `hbs_sim`, `hbs_simhost`, `hbs_cli`)을 핵심 gate가 기대값을 바꾸지 않고 돌렸다. G의 `hbs_workspace`는 돌리지 않았다(주도 세션의 전체 gate).
9. **보장.** 속성 시험: 주소는 아무 글(1024 사례), 신원은 아무 `expect`와 보고(1024 사례)에서 panic이 없고 같은 입력에 같은 답을 준다. 십진수 읽기의 포화는 `src/address.rs`의 단위 시험이 본다(넘침 없음).
10. **문서와 표지.** 31절(보장 31.6, 가정 금지 31.7, 사례 표 31.2~31.5, 근거 31.1), 9절과 26.2절을 고쳤다. gate의 scans: `NotInThisStage` 0회, `NotSupportedYet`은 `hbs_plan`·`hbs_cli` 밖에 0회다. 핵심 gate는 PASS다.

**변이로 확인한 것**(`target\s3cb-mutants\`의 도구로 소스를 잠시 바꾸어 돌리고 되돌렸다):

| 변이 | 실패한 시험 |
|---|---|
| `Absent`·`Unreadable`를 `Matched`로 | `identities::an_absent_or_unreadable_report_is_a_mismatch`, 속성 |
| COM 이름의 대소문자를 고르지 않음 | `addresses::a_serial_address_is_a_com_port_by_number`, `the_spellings_of_one_device_give_one_normal_form`, 속성 |
| 같은 하한을 `Limit`으로 | `ratings::min_from_names_...`, `min_from_is_none_exactly_when_min_is` |
| `format`을 버림 | `profile_keys::an_image_declares_...`, `chains::an_image_format_...` |
| IPv4 조각의 앞의 0을 받음 | `address::tests::an_octet_has_no_leading_zero`(그리고 거부 표의 `192.0.2.010` 행) |
| 신원 글을 다듬고 대소문자를 고름 | `identities::a_text_that_differs_in_a_byte_is_a_mismatch`, 속성 |

## 설계 결정과 이유

**넓힌 표면과 모양 바뀜(W-3)**

- 새 타입과 함수: `TransportAddress`(`Copy, Hash`. 잠금의 키 맵에 쓸 수 있다), `AddressProblem`(`Copy`), `ReportedIdentity`, `IdentityState`, `IdentityGap`, `identity_state`, `ImageFormat`(`Copy`, `parse`, `as_str`).
- 모양이 바뀐 구조체는 두 개다. `EffectiveLimit`(`min_from`, `rating_min` 더함)과 `Image`(`format` 더함).
- 처음 일로 다시 찾은 리터럴(크레이트마다): `hbs_bench` 안에만 있다(`src/dut_file.rs`, `src/fixtures/example.rs`, 시험 `ratings`, `skeleton`, `chains`, `dut_values`, `profile_keys`). 나머지 크레이트에는 0건이다. `hbs_files`, `hbs_plan`, `hbs_record`, `hbs_engine`, `hbs_sim`, `hbs_simhost`, `hbs_cli`, `hbs_workspace`, `hbs_catalog`에서 `Image {`와 `EffectiveLimit {`를 찾았다. `hbs_engine::guard`는 `intersect`의 답을 필드로 읽고 `hbs_cli::loader`는 `Image`를 필드로 읽는다. 하류의 고침은 없다. 다른 구조체(`Address`, `Device`, `DeviceDecl`, `EndpointDecl`, `LimitBinding`, `DriverDecl`, `ParamSchema`, `IdentityNote`)는 바꾸지 않았다.
- `decode_bench`, `resolve_wiring`, `safety_fingerprint_text`, `BenchKind`(37개)는 바꾸지 않았다.

**정한 작은 읽기**(31.9절의 표, 주도 세션이 수락할 때 본다)

1. 이름(위의 표면).
2. COM 번호는 1~4096이다. 근거는 Windows `msports.h`의 `COMDB_MAX_PORTS_ARBITRATED` = 4096이다. 이 값은 기억에 기댄 것이라 주도 세션이 확인하기를 권한다. 틀려도 위로만 넓어지거나 좁아질 뿐이고 같음의 규칙은 바뀌지 않는다.
3. 포트는 1~65535다.
4. 정규형의 철자: `tcp:<a>.<b>.<c>.<d>:<포트>`, `serial:COM<n>`.
5. 전송 낱말은 소문자로만 받는다(`TCP:`는 거부).
6. IPv4 조각의 앞의 0은 거부한다(R3).
7. 거부의 차례는 전송, 꼴, 호스트, 포트다.
8. `usb=`(소문자)만 `UsbIdentity`이고 `USB=`는 `SerialForm`이다.
9. 대괄호 호스트는 `Ipv6Host`, 괄호 밖의 `:`는 `TcpForm`, 문자는 `HostForm`이다.
10. 신원: `expect`가 비면 `NoQuery`보다 먼저 `NotDeclared`다(R1).
11. 겹친 보고 키는 `Repeated`(불일치)다(R2).
12. `Absent`·`Unreadable`은 모두 `Missing`이고 불일치다(R2).
13. `ReportedIdentity`의 네 갈래.
14. `rating_min`.
15. 같은 하한은 `min_from = Rating`이고 철자는 묶음의 것이다.
16. 형식 키 `format`과 낱말 `elf`, `ihex`, `binary`(GNU objcopy의 대상 이름을 따랐고 `wire-fields.txt`·`wire-keys.txt`에 없다).
17. 모르는 형식 낱말은 `word-unknown`이다(새 종류 없음).

**하류가 부를 자리**

| 하류 | 부를 것 |
|---|---|
| `hbs_transport`(S3-C3a b, 계약 32c) | `hbs_bench::TransportAddress`를 받아 연다. `Tcp { ip, port }`는 `std::net::Ipv4Addr::from(ip)`, `Serial { com }`은 `\\.\COM<n>` 경로를 짓는 데 쓴다 |
| 장비 잠금의 키(S3-C1 g, S3-N3, 계약 51) | `TransportAddress::read(&device.address.value)?.normal_form()`. 보고된 신원을 키로 쓸지는 51이 정한다 |
| 엔진의 신원(S3-C1b e, S3-N2, 계약 32a) | `identity_state(&device.expect, &ReportedIdentity)`. 열기 답의 `identity` JSON과 기술 파일의 `identify`를 `ReportedIdentity`로 짓는 꼴, 상태가 무장에 갖는 뜻, `IdentityNote::state`의 철자(계약 53)는 그쪽의 것이다 |
| 정격 하한(S3-N2 가드, S3-C4 p 계획) | `EffectiveLimit::min_from`, `rating_min`. `rating_min` 아래는 거부하고, 묶음의 `min` 아래는 허용하고 "정격 하한 미만"을 붙인다(OD-35 (a)) |
| 폼 범위의 출처(S3-C4 p) | `min_from`, `max_from` |
| 이미지 형식(S3-CS) | `Image::format: Option<ImageFormat>`(`hbs_files::image_segments`와 `hbs_cli` 적재기 A9) |

## gate 출력

```
[gate] START inputs
[gate] mode=core tree=D:\hbstudio-wt\n1 scope=D:\hbstudio-wt\coord\packages\S3-CB\scope.txt base=b1900ccaa95510b8e3559306bef7637da701c7f5; 22 changed path(s)
[gate] policy from D:\hbstudio-wt\n1\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 22 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 23 workspace crate(s) checked against the policy; API rules applied to 23 crate(s); fixture paths checked in 338 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 607 include_str!/include_bytes! call(s) in 17 crate(s); 0 unresolved (the source does not name the file)
[gate] START scans
[gate] Scans: 1522 files outside legacy/ (1520 text, 2 binary and not read, 0 unreadable); 16 banned terms; 18 wire field names and 127 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 0 time(s)
[gate] Subset marker NotSupportedYet found 28 time(s), 0 outside [hbs_plan, hbs_cli] (refused at stage end)
[gate] Proof pack demo: 330 text file(s) read in [crates/*/src/**, packs/**, fixtures/s2/packs/std/**] outside [crates/*/src/fixtures/**]; 12 name(s) in test code allowed, 0 line(s) refused
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_bench]; crate entries [hbs_files, hbs_plan, hbs_record, hbs_engine, hbs_sim, hbs_simhost, hbs_cli]; readers of changed files []; unresolved readers []
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1265 file(s) from 34 dep-info file(s); none under legacy/, every .rs file scanned; 439 compile-time read(s) of files outside their crate, each named in its source
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것

- 수용 3: `tcp:localhost:20000`은 거부된다(`HostName`). 주도 세션의 결정을 따랐다.
- 수용 5: `settings`·`target` 검사는 하지 않았다(주도 세션의 결정, S3-C4 p로 감). `WiringProblem::TargetInvalid`는 계약의 갈래로 남아 있지만 `resolve_wiring`이 내지 않는다. 계획이 그 갈래를 쓸지 없앨지는 S3-C4 p가 정한다(R5).
- 설계 14장 `desk3`의 다섯 장비 가운데 넷(`relay1`, `t32`, `con1`, `can1`)은 3단계의 주소 규칙으로 열리지 않는다(USB 식별 꼴, 호스트 이름). 기준 바이트에는 영향이 없다. 3단계 관문 벤치(S3-C1b h)는 31.2절의 받는 꼴로 써야 한다(R6).
- 받지 않는 것(31.8절): IPv6, 호스트 이름, USB 식별, 터널 주소.
- G 차선의 `hbs_workspace` 시험은 돌리지 않았다(주도 세션의 전체 gate). 하류 리터럴 검색에서 `hbs_workspace`는 0건이었다.

## 의존성과 lock 변경

없음. 매니페스트, `Cargo.lock`, 정책 파일을 고치지 않았다. 새 외부 크레이트도 없다(시험의 `proptest`는 이미 있는 dev 의존이다).

## 리드에게 요청

지시서의 "추측 금지" 항목마다 만난 것, 선택지, 영향이다. 주도 세션의 결정이 답한 것은 그 답대로 했고, 그 답에서 바로 읽히지 않은 남은 자리만 적는다.

- **R1. 신원의 경계, `expect` 없음과 `identify = "none"`가 함께일 때.** 판정 6절의 4는 둘을 따로 말한다. 지금은 `NotDeclared`가 먼저다(견줄 것이 없으면 확인하지 못한 것도 없다).
  - (a) 지금대로 둔다. 영향: 계약 32a가 `Unverifiable`만 무장을 막게 정하면, 신원 질의가 없는 드라이버의 `expect` 없는 장비는 막히지 않는다.
  - (b) `Unverifiable`을 먼저 둔다. 영향: `identify = "none"`인 드라이버(예: 설계 14장 relay8)의 장비는 `expect`와 상관없이 언제나 `Unverifiable`이다.
  - 권고: (a). 어느 쪽이든 `Matched`는 아니다.
- **R2. 신원의 경계, 겹친 키와 읽지 못한 보고.** 보고에 같은 키가 둘이면 두 글이 같아도 `Repeated`(불일치)이고, `Absent`·`Unreadable`은 모든 키가 `Missing`인 불일치다.
  - (a) 지금대로 둔다(fail-closed).
  - (b) 읽지 못한 보고를 `Unverifiable`로 둔다. 영향: 계약 32a가 `Unverifiable`을 허용하면, 신원을 묻는 드라이버가 답을 못 읽은 장비가 무장될 수 있다.
  - 권고: (a).
- **R3. 같은 장비의 다른 글, IPv4 조각의 앞의 0.** 수용 2의 "앞의 0"을 COM 번호와 포트에만 적용했다. `192.0.2.010`은 `Ipv4Form`으로 거부한다.
  - (a) 지금대로 둔다. 영향: 한 글이 두 주소(십진 10, 8진 8)를 뜻하는 일이 없다.
  - (b) 십진으로 읽어 `192.0.2.10`과 같게 둔다. 영향: 키는 하나가 되지만, 8진으로 읽는 도구와 장비가 다를 수 있다.
  - 권고: (a).
- **R4. 주소의 범위 밖(4단계 물음).** 호스트 이름(`localhost` 포함)과 IPv6를 거부한다. 4단계에 이름을 받으려면 이름과 수 주소가 한 장비의 두 키가 되지 않는 규칙이 필요하다(풀이 시점의 수 주소로 키를 짓거나, 이름을 키로 쓰고 수 주소와의 겹침을 거부하는 것). 이름 붙은 한계로 등록부에 적기를 바란다. 또 `Device::unit`은 키에 들지 않는다. 같은 주소에 국번이 다른 두 장비는 한 키다. 계약 51이 이것을 받는지 정해야 한다.
- **R5. 스키마의 빈칸.** 판정대로 S3-C4 p로 갔다. `WiringProblem::TargetInvalid`를 계획이 쓰지 않으면 쓰지 않는 갈래가 남는다. S3-C4 p의 지시서에 "쓰거나 없앤다"를 적기를 바란다.
- **R6. `desk3`와 관문 벤치.** 설계 14장의 벤치는 3단계에 장비 하나(`psu1`)만 열 수 있는 꼴이다. 관문 fixture(S3-C1b h)의 지시서에 31.2절의 받는 꼴(`tcp:127.0.0.1:<포트>`, `serial:COM<n>`)을 적기를 바란다. 설계 14장을 고칠지는 주도 세션의 판단이다(지금 바이트는 그대로 둔다).
- **R7. 보이는 낱말.** 새 상태 문구를 만들지 않았다. `AddressProblem`과 `IdentityGap`에는 사람이 읽는 글이 없다. 그것을 보이는 계약(명령줄, 사전 점검, 엔진의 기록)이 `ux.md` 3절의 고정 어휘(예: `쓸 수 없음(<이유>)`, "장비 신원" 줄)로 보여야 하고, 이유의 글을 더해야 하면 그 행이 `ux.md`에 더한다(T-14).
- **R8. `ReportedIdentity`의 꼴.** 네 갈래는 받는 자리일 뿐이다. 계약 32a가 열기 답의 JSON(`null`, 객체, 글이 아닌 값)을 어느 갈래로 짓는지, 기술 파일의 `identify = "none"`을 `NoQuery`로 옮기는지를 적어야 한다. 그 꼴이 이 네 갈래로 모자라면 32a의 행이 보고하고 주도 세션이 작은 계약 변경으로 더한다.
- **기준.** 1·2단계 기준이나 하류의 기대를 바꿀 일은 만나지 않았다.
