# S3-CB 검토
- reviewed_commit: 128e5baece27e82a2cb92f10d6d5f1cd7284d32a | base: b1900ccaa95510b8e3559306bef7637da701c7f5 | verdict: PASS

세 렌즈(계약, 정직성과 안전, 계층)의 검토를 묶었다. 세 렌즈 모두 PASS였다. 렌즈 사이에 어긋난 곳은 diff와 하류 소스를 다시 읽고 정했다(아래 "묶으며 다시 본 것").

## 수행한 검증
- **읽은 것.**
  - `brief.md`(끝의 "주도 세션의 결정" 포함), `scope.txt`, `report.md`
  - S3-C `decisions.md`: 6절의 4, 8절의 1, 9절(R1~R8의 답, COM 상한의 확인)
  - `plan.md`의 OD-5, OD-35, OD-38과 3.2절 표, 부록 1의 1.3·1.4·1.7절과 OD-engine-17·44, 부록 3의 S3-N5a
  - 설계 4장 72행과 7장 93행, `ux.md`의 "장비 신원" 줄
- **diff.** `git diff b1900cc...128e5ba`의 22개 파일(src 10, tests 11, `hbs_bench.md`)을 끝까지 읽었다. worktree `n1`의 HEAD가 보고된 커밋이고 작업 트리가 깨끗하다.
- **범위.** 바뀐 경로 22개가 모두 `path` 줄 안에 있다. `fixtures\`, 매니페스트, lock, 정책 파일은 바뀌지 않았다.
- **하류 리터럴.** `EffectiveLimit {`와 `Image {`를 `crates/hbs_bench` 밖에서 찾았다. G 크레이트 `hbs_workspace`를 포함해 0건이다. `hbs_engine::guard`와 `hbs_plan`은 필드로 읽는다.
- **wire 이름.** `tools/policy/wire-fields.txt`와 `wire-keys.txt`에 `format`, `elf`, `ihex`, `binary`가 없다.
- **private 값.** 문서용 주소, 루프백, `EXAMPLE0001`, 설계 14장의 값만 나왔다.
- **대조한 하류 소스.**
  - `hbs_engine/src/guard.rs`: `limit_of`(219~251행), `Effective`(199~207행), 최소 판정(933~941행)
  - `hbs_files/src/image.rs:19`의 `ImageFormat`, `hbs_cli/src/load_text.rs`에서 그것을 쓰는 곳
  - `hbs_bench/src/project.rs:119`의 `plain_number`
- cargo와 gate는 돌리지 않았다(지시대로).

### 특히 본 것
1. **정규형은 잠금 열쇠로 선다.**
   - `normal_form`은 `tcp:<a>.<b>.<c>.<d>:<포트>`와 `serial:COM<n>`이다. 수는 앞의 0 없는 십진수이고 전송 낱말이 머리다.
   - 값이 같을 때와 정규형이 같을 때가 정확히 겹친다. 전송 낱말이 머리이므로 TCP 열쇠와 시리얼 열쇠는 만나지 않는다.
   - 계획이 말한 같음은 한 열쇠로 모인다: COM의 대소문자, `\\.\`, COM 번호의 앞의 0, 포트의 앞의 0.
   - 같은 장비의 별칭이 될 수 있는 철자는 고쳐 읽지 않고 이유와 함께 거부한다:
     - 호스트 이름(`localhost` 포함)
     - IPv4 조각의 앞의 0(R3에서 받음)
     - 줄인 꼴이나 수 꼴(`127.1`, `3221225994`, `0x7f...`)
     - `\\?\`, `//./`, `COM3:`
     - 위첨자 숫자와 전각 숫자
     - 대문자 전송 낱말, IPv6
   - 범위를 넘는 번호는 포화한 뒤 거부하고, 깎아서 받지 않는다.
   - 잠금 열쇠와 여는 장치는 같은 값(`TransportAddress`)에서 나온다. 그래서 열쇠와 실제로 연 장치가 어긋나지 않는다.
   - 남는 "한 장비, 두 열쇠"는 31.7절이 "가정하면 안 되는 것"으로 적었다(IP 둘, 포트 넘김, 다시 꽂힌 USB). 그 가운데 루프백은 계약의 문제 K3이다.
2. **신원 비교는 fail-closed다.**
   - `Matched`가 나오는 길은 하나다(identity.rs 66~84, 87~110행). `Fields` 보고가 선언된 키를 모두 한 번씩, 바이트로 같은 글로 가질 때다.
   - 빈 `expect`는 `NotDeclared`, `NoQuery`는 `Unverifiable`이다.
   - `Absent`와 `Unreadable`은 모든 키가 `Missing`인 불일치다. 겹친 키는 `Repeated`다.
   - 키와 글은 고르지 않고(`as_str() ==`) 받은 글을 고치지 않는다.
   - 속성 시험의 마지막 갈래가 `Fields`가 아닌 보고의 `Matched`를 실패로 잡는다.
3. **`min_from`과 `rating_min`으로 OD-35 (a)를 할 수 있다.**
   - `rating_min`은 이긴 쪽과 상관없이 `rating.min`이다.
   - 경우마다 이렇다:
     - (없음, 정격): `min_from = Rating`
     - 같음: `Rating`, 철자는 묶음의 것
     - 묶음이 큼: `Limit`이고 `rating_min`이 남는다
   - 그래서 쓰는 쪽은 `rating_min` 아래를 거부하고, `rating_min` 이상 `min` 미만을 허용하고 주석을 붙일 수 있다.
   - `max_from`, `origin`, `min_origin`, `Short`와 기존 `ratings`의 기대값은 그대로다.
4. **정직성과 계층.**
   - 새 코드에 사람에게 보이는 상태 문구가 없다.
   - 없는 값은 `None`으로 남는다(`format`, `rating_min`, `min_from`).
   - 삼킨 오류, 재시도, fallback, 새 설정, 단계 표지(`NotInThisStage`, `NotSupportedYet`)가 없다. 더한 코드에 `unwrap`, `expect`, `allow`도 없다.
   - 순수 계층을 지킨다(`std::net`, IO, 외부 크레이트 없음).
5. **COM 상한.** 값 4096과 상수 이름(`COMDB_MAX_PORTS_ARBITRATED`)은 문서와 소스에 있다. 헤더와 SDK 판은 없다(F3).

### 묶으며 다시 본 것
- **계약 렌즈 F2(읽지 못한 신원이 이유를 잃는다).** 정직성 렌즈는 이것을 계약의 문제로 두었다. 다시 읽은 결과, 이 모양은 꾸러미가 R2로 요청했고 주도 세션이 decisions 9절에서 받았다. 31.3절 규칙 3과 31.9절 12도 "`Absent`와 `Unreadable`은 키가 하나도 없는 보고이고, 원문은 `Unreadable::raw`에 남는다"고 적는다. 그래서 이 꾸러미의 결함이 아니라 하류 계약(32a, 53)의 물음으로 옮겼다(K1).
- **계층 렌즈 F2(`octet`과 `plain_number`).** 다른 렌즈에는 없던 지적이다. 두 함수를 읽어 사실을 확인했다. 0에서 9까지의 글자만 있고 앞의 0이 없는 세 자리 이하의 글에서 둘은 같은 답을 낸다. 네 자리 이상이면 `plain_number`가 낸 수를 `u8`로 바꿀 수 없어 둘 다 `None`이다. 그래서 결함 F4로 받았다.
- **정직성 렌즈 K2(31.9절 14의 근거).** `guard.rs`를 읽어 확인했다. `limit_of`는 `intersect`를 부를 때 `rating`을 손에 쥐고 있고, 버리는 것은 `Effective`다. 묶으며 하나를 더 찾았다(K2). 지금 가드는 묶음에 최소가 없고 정격만 최소를 정한 경우 `min_origin`이 `None`이어서, `min` 아래 값을 주석 없이 `Within`으로 둔다.

## 수용 기준 대조
1. **주소 표.** 충족. 31.2절에 받는 꼴 2행과 거부 11갈래의 표가 있다. `addresses::a_tcp_...`, `a_serial_...`, `every_other_text_is_refused_with_its_reason`가 행마다 본다.
2. **정규형.** 충족. 다음 시험이 본다:
   - `the_spellings_of_one_device_give_one_normal_form`
   - `other_devices_give_other_normal_forms`
   - 속성 시험 셋

   꼴은 31.2절에 있다.
3. **복호와 따로.** 충족. `desk3`는 진단 없이 복호되고 값이 `bench_desk3()`와 같다.
   - `psu1`: 읽힘
   - `relay1`, `con1`, `can1`: `UsbIdentity`
   - `t32`(`tcp:localhost:20000`): `HostName`. 주도 세션의 결정(6절의 4)이 브리프의 글보다 앞선다.

   어느 갈래도 단계 표지가 아니다.
4. **신원 상태.** 충족. I1~I11이 `identities`에 행마다 있고 속성 시험이 있다. 모르는 신원은 `Matched`가 되지 않는다.
5. **`settings`와 `target`.** 주도 세션의 결정(6절의 4)으로 범위에서 빠졌다. `resolve_wiring`의 답은 그대로다.
6. **`min_from`.** 충족. 31.4절 표의 여섯 행과 불변식 시험이 있다. 기존 `ratings`와 `skeleton`의 기대값은 그대로다(새 멤버만 적었다).
7. **`[image]` 형식 선언.** 충족. 시험이 보는 것:
   - 세 낱말, 선언 없음, 거부(`value-type`, `word-unknown`)
   - `extends`에서 `image`가 통째로 바뀜
   - 지문에서 빠짐

   16.5절과 25절을 고쳤다. 같은 형식 목록이 이미 있다는 점은 F1이다.
8. **기준과 하류.** 충족. `fixtures\`는 바뀌지 않았고, 하류 리터럴은 0건이다. gate PASS는 보고서의 출력으로만 봤다.
9. **보장.** 충족. 주소와 신원에 속성 시험이 있고(각 1024 사례), 십진수 포화에 단위 시험이 있다.
10. **문서와 표지.** 대체로 충족. 9, 16.2, 16.5, 19, 20, 21, 25, 26.2, 31절을 맞췄고 표지가 없다. 31.6절 5의 글은 F2, 31.9절 2의 출처는 F3이다.

### 새 시험마다 잡는 변이(모두 댈 수 있다)

**`addresses`**

| 시험 | 잡는 변이 |
|---|---|
| `a_tcp_address_is_an_ipv4_address_and_a_port` | 포트의 앞의 0이 정규형에 남음 |
| `a_serial_address_is_a_com_port_by_number` | `COM`을 대소문자 구분으로 비교 |
| `every_other_text_is_refused_with_its_reason` | 조각의 앞의 0이나 `localhost`를 받음 |
| `the_first_fault_in_the_order_of_the_form_is_the_reason` | 포트를 호스트보다 먼저 봄 |
| `the_spellings_of_one_device_give_one_normal_form` | 정규형이 쓴 글 그대로 |
| `other_devices_give_other_normal_forms` | 정규형에서 포트가 빠짐 |
| `the_normal_form_starts_with_its_transport` | 전송 머리가 빠짐. 셋째 단언은 서로 다른 갈래라 늘 참이지만 앞의 두 단언이 잡는다 |
| `desk3_decodes_as_before_...` | 주소 규칙을 복호기에 넣음 |
| 속성 넷 | 다시 읽기 실패, 앞의 0을 하나만 받음, 포트의 앞의 0을 거부 |
| 단위 `decimal_reads_digits_and_saturates` | 넘침 |
| 단위 `an_octet_has_no_leading_zero` | `010`을 받음 |

**`identities`**

| 시험 | 잡는 변이 |
|---|---|
| `without_expect_the_state_is_not_declared` | 빈 `expect` 검사를 없앰(그러면 `Matched`가 된다) |
| `a_driver_without_a_query_is_unverifiable` | `NoQuery`를 `Absent`처럼 다룸 |
| `every_declared_key_with_its_bytes_is_a_match` | 선언하지 않은 보고 키가 있으면 불일치로 봄 |
| `a_text_that_differs_in_a_byte_is_a_mismatch` | 글을 다듬거나 대소문자를 무시함 |
| `a_missing_key_is_a_mismatch` | 빠진 키를 건너뜀 |
| `an_absent_or_unreadable_report_is_a_mismatch` | `Absent`를 `Matched`로 |
| `a_key_reported_twice_is_a_mismatch` | 겹친 키에서 첫 항목을 고름 |
| `the_gaps_follow_the_order_of_expect` | 틈을 보고의 차례로 |
| `the_supply_of_desk3_is_checked_by_its_expect` | fixture의 `expect`가 바뀜 |
| 속성 | `Fields`가 아닌 보고가 `Matched` |

**그 밖**

| 시험 | 잡는 변이 |
|---|---|
| `ratings::min_from_names_...` | 같은 하한을 `Limit`으로, `rating_min`을 이긴 쪽의 값으로 |
| `ratings::min_from_is_none_exactly_when_min_is` | (없음, 정격) 갈래의 `min_from`이 `None` |
| `profile_keys` 셋 | `format`을 버림, 대소문자를 무시함, `as_str`의 철자 |
| `chains` | 항목마다 병합해 조상의 `format`을 채움 |
| `fingerprints` | `format`이 지문에 들어감 |
| `surface` 둘 | derive가 빠짐, 멤버가 `pub`이 아님 |

## 결함

F1 [경미] `crates/hbs_bench/src/profile.rs:133`(`pub enum ImageFormat { Elf, IntelHex, Binary }`)와 `docs/interfaces/hbs_bench.md` 31.5절.
- 어긴 요구: AGENTS 10절("중복 구현을 남기지 않는다", "바꿀 것이 있으면 보고서에 요청한다").
- base에 이미 같은 이름과 같은 세 갈래, 같은 파생 trait을 가진 공개 타입이 있다: `hbs_files::ImageFormat { Elf, IntelHex, Binary }`(`crates/hbs_files/src/image.rs:19`, `hbs_files.md` 288행).
- `hbs_files`는 `hbs_bench`에 의존하고, `hbs_cli/src/load_text.rs`가 그 타입을 쓴다.
- 31.5절과 보고서 어디에도 두 타입의 관계가 없고, 주도 세션에 낸 요청도 없다.
- 실패 방식: S3-CS의 일(A9, `image_segments`에서 선언과 내용을 대조하는 일)은 `Image::format: Option<hbs_bench::ImageFormat>`을 `ImageSegments::format: hbs_files::ImageFormat`과 견줘야 한다.
  - 같은 이름의 두 타입은 `==`로 견줄 수 없어서, 손으로 잇는 표가 필요하다.
  - 한쪽에 형식을 더해도 다른 쪽에는 컴파일 오류가 나지 않는다.
- 기대: 이미지 형식의 닫힌 목록이 한 곳에 있다. 아니면 문서가 두 타입의 관계를 적고, 보고서가 주도 세션에 요청한다.

F2 [경미] `docs/interfaces/hbs_bench.md:1184`(31.6절 5).
- 어긴 요구: 수용 10(보장을 사실대로 적는다). 문서가 코드와 다르다.
- 첫 문장은 "이 규칙들은 `decode_dut_layer`, `decode_dut_profile`, `resolve_profile` …의 답을 바꾸지 않는다"고 적는다. 그런데 31.6절 1이 새 규칙으로 든 `format`의 복호가 바로 그 답을 바꾼다.
- 실패 방식: `[image]`에 `app = { path = "a.elf", format = "elf" }`를 쓴 프로필이 있다고 하자.
  - S3-CB 전에는 `key-unknown` 오류였고 값이 없었다.
  - 지금은 진단 없이 `format: Some(Elf)`를 지닌 값이다.
  - 둘째 문장은 `format`을 쓰지 않은 파일만 말하므로 첫 문장을 한정하지 못한다.
- 기대: 보장이 `format`을 쓰지 않은 입력으로 한정되어 있거나, `format`을 쓴 입력의 답이 바뀐 것을 적는다.

F3 [경미] `docs/interfaces/hbs_bench.md:1219`(31.9절 2)와 `crates/hbs_bench/src/address.rs:27`.
- 어긴 요구:
  - 브리프의 "네가 정하는 작은 읽기(T-14)"(상수의 값은 이유와 함께 적는다)
  - decisions.md 9절 끝("31절이 그 출처를 적는지는 검토가 본다")
- 실패 방식: 두 곳 모두 "`COMDB_MAX_PORTS_ARBITRATED`, Windows COM 포트 데이터베이스"까지만 적는다.
  - 정의된 자리(Windows SDK 10.0.22621.0 `um/msports.h:101`)는 계약 어디에도 없다.
  - 보고서는 이 값이 기억에 기댄 것이라고 적었고, 주도 세션이 따로 확인했다.
  - 그래서 문서를 읽는 사람이나 하류(S3-C3a b)는 상한 4096의 근거를 계약에서 따라가 확인할 수 없다.
- 기대: 31.9절 2가 주도 세션이 확인한 출처를 적는다.

F4 [경미] `crates/hbs_bench/src/address.rs:175`의 `octet`(`decimal`에 앞의 0 거부와 자릿수 상한을 얹은 것).
- 어긴 요구: AGENTS 10절(중복 구현).
- 같은 크레이트의 `project.rs:119` `plain_number`("부호와 앞의 0이 없고 `u64`에 드는 십진수")가 이미 같은 규칙을 읽는다.
- 실패 방식: 모든 입력에서 `octet(p)`는 `plain_number(p)`를 `u8`로 바꾼 것과 같다.
  - 그래서 "앞의 0 없는 십진수"의 읽기가 한 크레이트에 두 벌이다.
  - 그 규칙을 바꾸면 두 곳을 같이 고쳐야 하고, 한 곳만 고쳐도 시험이 이를 알리지 않는다.
- 같은 파일의 `word` 도우미는 옮겨서 함께 쓰므로 이 지적에 들지 않는다.

차단과 주요는 없다.

## 계약의 문제
- **K1. 읽지 못한 신원이 남기는 값(32a, 53의 지시서가 읽을 것).**
  - `identity_state`는 세 입력에서 같은 답을 낸다: `Absent`, `Unreadable { raw }`, `Fields([])`. 셋 다 선언된 키마다 `Missing`인 `Mismatched`다(I9, I10).
  - `IdentityGap::Missing`의 doc은 "키가 없거나 보고를 읽지 못함"을 한 갈래로 말한다. 원문은 입력 `ReportedIdentity`에만 남는다.
  - 불일치라는 판정과 이 모양은 R2로 받았다(31.3절 규칙 3, 31.9절 12). 그래서 이 꾸러미의 결함이 아니다.
  - 그래도 계약 32a와 53이 상태만 기록하거나 보이면 "읽지 못함과 원문"(AGENTS 2절의 2)이 "키 없음"으로 보인다.
  - 32a와 53의 지시서는 `ReportedIdentity`를 상태와 함께 지니라고 적어야 한다(`hbs_bench::IdentityNote::reported`가 지금 그렇게 한다). 아니면 상태의 값만으로 읽지 못한 보고, 없는 보고, 키가 빠진 보고를 가를 수 있게 넓혀야 한다.
- **K2. 31.9절 14의 근거와 지금 가드의 최소 판정(S3-N2의 지시서가 읽을 것).**
  - 근거로 든 "가드는 교집합 뒤에 정격을 갖고 있지 않다(`hbs_engine::guard`)"는 정확하지 않다. `limit_of`(219~251행)는 `intersect`를 부를 때 `rating`을 손에 쥐고 있고, 버리는 것은 `Effective`(199~207행)다.
  - `rating_min` 자체는 쓸모 있는 표면이다.
  - 지금 가드(933~941행)는 `min` 아래 값을 거부하지 않는다:
    - 묶음에 최소가 있으면 `Held::Below`로 허용하고 `min_origin`(묶음의 경로)을 이름 짓는다. `min_from`이 `Rating`일 때도 그렇다.
    - 정격만 최소를 정했으면 `min_origin`이 `None`이다. 그러면 `min` 아래 값이 주석도 없이 `Within`이다.
  - OD-35 (a)의 거부(`rating_min` 아래)와 주석은 S3-N2가 `rating_min`과 `min_from`으로 넣어야 한다.
- **K3 (안전, 주도 세션이 정할 것). 루프백과 이 PC 주소의 별칭이 두 열쇠가 된다.**
  - `ipv4`(address.rs:164)는 `127.0.0.0/8` 전체를 받고 주소마다 다른 열쇠를 준다. 이 PC 자신의 LAN 주소도 그렇다.
  - 와일드카드 주소로 듣는 로컬 서버(예: `desk3`의 `t32` 같은 디버거 API 포트)에는 `tcp:127.0.0.1:20000`과 `tcp:127.0.0.2:20000`이 모두 닿는다. 그러면 두 엔진이 서로 다른 열쇠로 같은 장비를 연다.
  - 31.7절(1189행)은 이것을 "가정하면 안 되는 것"으로 적었다. 하지만 `localhost`를 거부한 판정 6절의 4의 이유("한 장비의 두 철자가 다른 잠금 열쇠가 되지 않게")가 이 별칭에도 똑같이 걸린다. 보고서의 R1~R8에는 이 물음이 없다.
  - 계약 51이 보고된 신원을 열쇠로 같이 쓰면 가려질 수 있다(설계 7장 93행). 계약 51(S3-C1 g)의 지시서가 이 줄을 읽어야 한다.
- **K4. `WiringProblem::TargetInvalid`의 두 읽기(S3-C4p의 지시서가 고를 것).**
  - 이 크레이트에는 이 갈래를 짓는 코드가 없다(wiring.rs:98). base에서도 그랬다.
  - 20절(751행)은 이제 "`resolve_wiring`은 이것을 내지 않는다"고 적는다.
  - decisions.md에는 두 읽기가 있다:
    - 8절의 1: "`TargetInvalid`는 배선 수준의 target 오류로 남는다"
    - 9절 R5: "쓰거나 없앤다"
  - S3-C4p가 한쪽을 고르기 전까지 이 갈래는 AGENTS 10절의 "쓰지 않는 코드"다. 8절의 1의 읽기를 고르면 20절의 이 줄을 고쳐야 한다.
- **K5. R1은 무장에 닿는다(32a의 지시서가 읽을 것).**
  - `expect`가 없고 드라이버가 `identify = "none"`이면 답은 `NotDeclared`다. 이 차례는 R1로 받았다.
  - 그래서 계약 32a가 `Unverifiable`만 막게 정하면, `expect` 없는 relay8 장비는 막히지 않는다.
  - 31.7절은 "`NotDeclared`나 `Unverifiable`이면 무장해도 된다"를 가정 금지로 적었다. 32a는 두 상태를 따로 정해야 한다.
- **K6. 시험 주소의 목록.**
  - 쓰인 주소 가운데 둘이 브리프의 "시험의 값"(`192.0.2.0/24`, `127.0.0.1`, `localhost`)과 계획 5.1절 22행의 글자 목록 밖이다:
    - `127.0.0.2`(tests/addresses/mod.rs:254, 문서 1090행과 1189행)
    - `[::1]`(시험 152행, 문서 1074행)
  - 둘 다 루프백이라 FX-2와 AGENTS 4절이 허용한다. 그러나 FX-5를 계획의 목록대로 기계화하면(L-6) 이 줄들이 걸린다. 어느 목록을 따를지는 주도 세션이 정한다.
- **K7. S3-CS의 지시서.** F1의 `ImageFormat` 두 벌을 어떻게 할지는 S3-CS가 `hbs_files`와 `hbs_cli` 적재기에서 정해야 한다. 이 꾸러미의 범위에는 `hbs_files`가 `path`로 없다. S3-CS의 지시서가 이 점을 읽어야 한다.
- **K8. 31.4절의 주석 낱말.**
  - 31.4절과 OD-35 (a)는 "레일 `min` 아래는 허용하고 '정격 하한 미만'을 붙인다"고 적는다. 계획의 낱말을 그대로 옮긴 것이다.
  - 그런데 레일 `min`은 정격 하한이 아니다. 그래서 그 주석이 무엇을 말하는지는 계약 32a와 25 넓힘이 정할 때 다시 볼 자리다.
  - 이 꾸러미의 결함은 아니다.

## 확인하지 못한 것
- cargo와 핵심 gate를 돌리지 않았다. 보고서의 gate 출력과 `target\s3cb-mutants\`의 변이 결과는 다시 확인하지 않았다.
- G 차선 `hbs_workspace`의 시험(`tests/derived/toml.rs`)은 리터럴 검색만 했다. 컴파일과 실행은 주도 세션의 전체 gate가 본다.
- `COMDB_MAX_PORTS_ARBITRATED = 4096`의 값과 위치는 헤더에서 직접 보지 않았다. 주도 세션이 확인했다.
- 받는 꼴에 드는 `0.0.0.0`, 브로드캐스트, 멀티캐스트 주소에 Windows의 TCP 연결이 어떻게 답하는지는 이 PC에서 보지 않았고, 31.7절에도 없다. Windows `connect()` 문서대로 0 주소가 `WSAEADDRNOTAVAIL`이면 루프백의 둘째 열쇠는 아니다. 열기의 일(계약 32c)이다.
- Windows에서 `\\.\COM03`이 `\\.\COM3`과 다른 심볼릭 링크일 수 있는지는 보지 않았다.
  - 그렇더라도 한 열쇠가 두 장치를 덮는 쪽이다. 잠금이 넘치는 쪽이라 위험한 방향이 아니다.
  - 연 장치와 열쇠도 같은 값에서 나오므로, 한 장치가 두 열쇠를 갖게 되지는 않는다.
- 열기 답의 JSON을 `ReportedIdentity`로 짓는 꼴은 계약 32a의 것이라 보지 않았다(R8).

REVIEW S3-CB 128e5baece27e82a2cb92f10d6d5f1cd7284d32a verdict=PASS
