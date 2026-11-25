# FX-CONF 보고 (수정 회차 1)
- rev: 16 | package: FX-CONF | status: done
- branch: pkg/FX-CONF | commit: 434f5d49f5e35f4cd60f9a053d25bacbfce4a8df | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)
- 보고한 커밋 90ae4ce7c9d41eb4a767ca79af75ca45be7d9c91 위에 커밋을 더했다. 보고한 커밋은 다시 쓰지 않았다.
  - 7c70cfefc151d7843ac11ce18bbbc9ffb874d792: F1~F3, 요청 3
  - 434f5d49f5e35f4cd60f9a053d25bacbfce4a8df: F4. main `1c676ae7908142962e0edc43da9bee45065571cb`(FX-MEAS)를 `git merge`로 합친 커밋
- 첫 회차 보고는 리드가 `report-r1.md`로 옮겼다.

## 변경 요약

**F1 [경미] 러너의 Modbus TCP 잘못된 답 두 사례를 잡는 시험이 없음: 고침.**
- `crates/hbs_link/src/conformance/runner/calls.rs`
  - `failure_cases`의 사례 하나를 `Run::fault(reading, fault)`로 떼어 하나씩 부를 수 있게 했다. 닫고 다시 여는 것은 부르는 쪽이 한다. 판정은 그대로다.
  - 예외 답의 판정을 더 분명하게 했다.
    - 답이 오류이거나 결과가 `rejected`가 아니면 `a Modbus TCP exception reply is not the device's refusal (outcome rejected): <원문>`으로 실패한다.
    - 그 뒤 읽기가 실패하면 `the exchange after a Modbus TCP exception reply did not read its own answer: <까닭>`으로 실패한다.
  - 두 사례가 규칙대로 끝나면 고른 언어 하나의 노트를 남긴다.
    - `Modbus TCP answer to another transaction: outcome_unknown with its raw bytes; the next exchange was refused before its write` / `Modbus TCP 다른 트랜잭션의 답: 원문과 함께 outcome_unknown이고 다음 교환은 쓰기 전에 거부됐다`
    - `Modbus TCP exception reply: the device's refusal (outcome rejected); the next exchange read its own answer` / `Modbus TCP 예외 답: 장비의 거부(outcome rejected)이고 다음 교환은 자기 답을 읽었다`
- 새 시험(`hbs_link`, 핵심 gate에서 돈다)
  - `conformance::runner::tests::the_answer_to_another_transaction_must_lose_the_association`
    - 규칙을 지키는 재생 드라이버로 통과한다. 러너가 넣은 바이트는 `00 02 00 00 00 04 01 01 01 00`이고 노트가 있다.
    - 대응을 지키는 드라이버는 `an exchange after the answer to another transaction was not refused before its write`와 그 드라이버의 답 원문으로 실패한다.
  - `conformance::runner::tests::an_exception_reply_must_be_the_devices_refusal_and_keep_the_association`
    - 지키는 드라이버로 통과한다. 넣은 바이트는 `00 01 00 00 00 03 01 81 04`와 다음 답이고 노트가 있다.
    - 예외를 `outcome_unknown`으로 내는 드라이버와 예외 뒤 대응을 잃는 드라이버가 각자의 원인 글로 실패한다.
- 새 손 대화록 `fixtures/s9/conformance/tcp-*.transcript` 여섯
  - 쌍둥이 하나
  - 지키는 드라이버 둘: `tcp-another`, `tcp-exception`
  - 어기는 드라이버 셋: `tcp-another-kept`, `tcp-exception-unknown`, `tcp-exception-lost`
  - 요청 줄은 손으로 쓴 문서이고 일지와 견주지 않는다. 시험은 상대가 드라이버에 넣은 바이트(`driver.reads`)를 손 값과 견준다.
- `hbs_cli` `fx_conf::the_register_test_pack_and_the_modbus_tcp_template_pass_against_the_product_driver`가 이제 두 팩 모두에서 두 노트(한국어)를 본다. 제품 드라이버로 두 사례가 돌았다는 증거다.
- 변이 확인(모두 되돌렸다)
  - 검토의 (가) `faults.extend([...])`를 지움: `fx_conf` 통과 시험이 첫 노트를 찾지 못해 실패했다.
  - 검토의 (나) `another_transaction` 뒤 "쓰기 전 거부" 검사를 늘 통과하게 함: `the_answer_to_another_transaction_must_lose_the_association`이 실패했다.
  - 검토의 (나) `exception`의 `Rejected` 검사를 늘 통과하게 함: `an_exception_reply_must_be_the_devices_refusal_and_keep_the_association`이 실패했다.

**F2 [경미] `hbs_plan.md` 19.3.1의 자리: 고침.** 19.3의 맺는 문단("S3-N9d의 시험은 위 표와…")을 19.3의 사례 표 바로 뒤로 돌려놓았다. 19.3.1은 그 다음이다.

**F3 [경미] `fx_conf` 모듈 주석의 절 번호: 고침.** `hbs_cli.md` 22.9.1을 22.6.1로 고쳤다.

**R3(요청 3) 새 템플릿을 `templates.digests`와 `conformance_data`에 넣음: 고침.**
- `fixtures/s4/transport/templates.digests`를 판 2에서 3으로 올렸다.
  - `templates/modbus_tcp_supply`의 `file` 줄 둘과 `pack|example.modbus_tcp_supply` 줄을 정렬된 자리에 넣었다.
  - 이로써 파일 27, 팩 8이다.
- `crates/hbs_cli/tests/conformance_data/mod.rs`
  - `TEMPLATES`에 여덟째 `modbus_tcp_supply`를 더했다. 기존 일곱의 색인은 그대로다.
  - 판 3, 파일 27, 팩 8을 본다.
- 같은 사실을 두 번 적지 않도록 따로 둔 것을 지웠다(`git rm`).
  - `fixtures/s9/conformance/template.digests`
  - `fx_conf::the_modbus_tcp_template_is_unverified_typed_and_its_digests_are_the_hand_ones`
  - 남은 `fx_conf::a_register_written_for_another_kind_of_field_is_the_binding_layers_template_type`이 템플릿 자체를 통과 대조군으로 먼저 본다.
- 다이제스트는 손으로 다시 셌다: 파일은 `Get-FileHash`, 팩은 정렬한 `file <경로> sha256:<값>` 두 줄(끝 LF)을 메모리에서 `Get-FileHash -InputStream`과 .NET SHA256으로 따로 셌다. 첫 회차 값과 같다.
  - `pack.toml`: 0ee1acdc…8da2
  - `supply.driver.toml`: ca74e818…9910
  - 팩: b79c05b0…3314
- 문서: `hbs_cli.md` 22.6.1이 `templates.digests` 판 3과 두 노트를 가리킨다. `hbs_link.md` 「적합성 상대의 Modbus TCP와 레지스터」에 노트, 실패 글, 대화록 시험을 적었다.

**F4 [주요] main의 FX-MEAS와 `crates/hbs_cli/tests/hbs_cli.rs`의 충돌: 고침.**
- 같은 worktree와 가지에서 `git merge --no-ff 1c676ae7908142962e0edc43da9bee45065571cb`로 합쳤다(합침 커밋 434f5d49).
- 충돌은 그 파일의 한 자리뿐이었다. 두 쪽의 `mod` 줄 `mod fx_conf;`, `mod fx_meas;`를 rustfmt의 차례로 모두 남겼다. `cargo fmt --all -- --check`가 통과한다.
- 다른 파일은 손대지 않았다. `docs/interfaces/hbs_bench.md`, `hbs_cli.md`, `hbs_plan.md`는 git이 충돌 없이 합쳤다.
- 합친 트리에서 핵심 gate가 통과했다(아래). 범위 파일의 base는 리드가 바꾼 `1c676ae7`이다.

## 수용 기준별 근거
- F1: 두 사례가 제품 드라이버와 돌았다는 것은 노트로 본다. 각 규칙을 어기는 드라이버가 원인 글과 함께 실패하는 것은 재생 드라이버 시험 둘이 본다. 둘 다 핵심 gate에서 돈다. 변이는 위와 같다.
- F2: 19.3의 기존 본문이 19.3 아래에 있고 19.3.1이 뒤에 온다.
- F3: 주석이 실제 절 22.6.1을 가리킨다.
- R3: 새 템플릿이 다이제스트 판 3과 `conformance_data` 목록에 있고, 따로 둔 다이제스트는 없다.
- F4: 충돌 없이 합쳐졌고, 합친 트리에서 핵심 gate가 PASS다. 거기에는 FX-MEAS의 시험과 이 꾸러미의 시험이 모두 든다.
- 첫 회차의 수용 기준 시험은 모두 그대로 통과한다. 사람, 장비, 스크린샷, sleep이 필요한 확인은 없다. 실장비, COM, HID, 벤더 DLL, 바깥 네트워크는 열지 않았다. 새 시험은 메모리 터널과 재생 피어 프로세스뿐이다.

## 설계 결정과 이유
- `fault()`로 나눈 것은 오류 사례 하나를 열린 장비 하나에 대고 부르기 위해서다. 벡터 전체를 재생하지 않고 각 규칙의 판정만 본다. `failure_cases`의 차례와 닫기·다시 열기는 그대로다.
- "두 사례가 돌았다"는 증거를 노트로 남겼다. 기존 노트처럼 고른 언어 하나다. 통과 시험이 노트를 보므로, 사례를 지우는 변이는 제품 드라이버의 통과 실행에서 드러난다.
- 재생 대화록의 요청 줄을 일지와 견주지 않았다. 견주면 요청 JSON의 형식(키 차례)을 시험 대상 코드의 출력에 맞춰야 하기 때문이다. 대신 상대가 넣은 바이트를 손 값과 견준다.
- 어기는 드라이버의 실패 원문은 시험 글에 전송 필드 이름을 쓰지 않고 본다. 대화록의 마지막 답 줄을 실패 글이 담는지로 본다(gate의 wire 스캔).
- F4: 지시대로 `git merge`만 썼다(셸 문자열 조립, fetch, pull 없음). 충돌 해결은 편집 도구로 했다.

## gate 출력

합친 트리(434f5d49)에서 돌렸다.

```
[gate] Selection: owners of changed files [hbs_bench, hbs_cli, hbs_driver_std, hbs_link, hbs_plan]; crate entries [hbs_cli]; readers of changed files [hbs_bench (fixtures/s9/register/formats.cases), hbs_cli (fixtures/s4/transport/templates.digests, templates/modbus_tcp_supply/pack.toml, templates/modbus_tcp_supply/supply.driver.toml), hbs_driver_std (fixtures/s4/transport/templates.digests, fixtures/s9/register/integers.cases, fixtures/s9/register/pack.digest, fixtures/s9/register/pack/supply.driver.toml), hbs_link (fixtures/s9/conformance/peer.cases, fixtures/s9/conformance/tcp-another-kept.transcript, fixtures/s9/conformance/tcp-another.transcript, fixtures/s9/conformance/tcp-exception-lost.transcript, fixtures/s9/conformance/tcp-exception-unknown.transcript, fixtures/s9/conformance/tcp-exception.transcript, fixtures/s9/conformance/tcp-twin.transcript, fixtures/s9/register/integers.cases)]; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 19 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1771 file(s) from 33 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 576 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

(콘솔이 접은 줄을 이어 붙였다. 7c70cfef 전에 gate가 두 번 실패했고 고친 뒤 통과했다. 첫째는 scans: 시험 문자열 안의 전송 필드 이름이었다. 둘째는 clippy: `Iterator::last`였다.)

## 계약과 다른 점, 남은 것
- `fixtures/README.md`는 고치지 않았다(공통 규칙 3절). 문서 2차가 옮길 항목이다. 첫 회차의 여섯 항목 가운데 `s9/conformance/template.digests`는 이 회차에 없어졌다. 대신 다음이 바뀌거나 생겼다.

  | 경로 | 판, 꼴 | 무엇 | 읽는 시험 |
  |---|---|---|---|
  | `s4/transport/templates.digests` | `hbs-conformance-digests 3` | 판 3에서 `templates/modbus_tcp_supply`의 두 파일과 팩을 더했다(파일 27, 팩 8) | `hbs_cli` `tests/conformance_data`, `hbs_driver_std` `tests/runtime` |
  | `s9/conformance/tcp-twin.transcript` | `hbs-transcript 1` | 재생 쌍둥이: 열기와 상태 읽기 하나(open) | `hbs_link` `tests/conformance_process/mod.rs` |
  | `s9/conformance/tcp-another.transcript`, `tcp-exception.transcript` | `hbs-transcript 1` | Modbus TCP 규칙을 지키는 재생 드라이버 | 같은 시험 |
  | `s9/conformance/tcp-another-kept.transcript`, `tcp-exception-unknown.transcript`, `tcp-exception-lost.transcript` | `hbs-transcript 1` | 어기는 재생 드라이버: 대응을 지킴, 예외를 `outcome_unknown`으로 냄, 예외 뒤 대응을 잃음 | 같은 시험 |

  모두 손으로 썼다. 요청 줄은 문서이고 일지와 견주지 않는다. UTF-8, LF, 마지막 LF다.
- `conformance.md`(문서 2차)도 할 일이 늘었다.
  - 6절 "판 2"는 이제 `templates.digests` 판 3이다.
  - 5절에는 TCP 두 사례와 그 노트가 필요하다.
- `pack_commands::shipped_templates_and_demo_pass_against_the_product_driver_and_independent_simulator`의 폴더 목록에는 새 템플릿을 넣지 않았다(지시에 없음). 그 통과는 `fx_conf`가 본다.
- 실제 Modbus TCP 장비와 게이트웨이는 미검증이다(소유자 확인 필요).
- 범위 밖 파일은 잠시라도 고치지 않았다. 변이 확인은 범위 안 `hbs_link/src/conformance/runner/calls.rs`의 임시 편집이었고 되돌렸다.

## 의존성과 lock 변경

없음.

## 리드에게 요청

없음. 문서 2차 몫은 위 「계약과 다른 점, 남은 것」에 적었다.

REPORT FX-CONF 434f5d49f5e35f4cd60f9a053d25bacbfce4a8df gate=PASS
