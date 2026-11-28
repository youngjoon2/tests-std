# ADR 0048: 저장소의 라이선스는 MIT OR Apache-2.0이다

저장소와 제품 팩 std의 라이선스가 무엇이고 그 글이 어디에 있는지, 템플릿 팩이 왜 `MIT` 하나를 적는지, 크레이트 매니페스트에 `license` 필드가 왜 없는지 확인할 때 읽는다.

| 상태 | 날짜 | 결정자 | 출처 |
|---|---|---|---|
| 승인. 구현은 꾸러미 LIC | 2026-11-29 | 소유자(답), 주도 세션(판단 1~3) | 주도 세션의 물음에 소유자의 답(2026-11-29). 꾸러미 LIC의 지시(`brief.md`) "판단" 1~3 |

## 맥락

- 저장소에 라이선스가 없었다. 뿌리에 `LICENSE` 파일이 없었고, 뿌리 README 두 파일의 라이선스 배지와 절은 "정해지지 않음"이었고, `deny.toml`의 `[licenses.private]` 주석은 "Product licensing is not decided yet"이었다.
- 제품 팩 std의 매니페스트(`packs/std/pack.toml`)의 `license`는 자리표시 `LicenseRef-hbstudio`였다([ADR 0032](0032-stage-3-contract-decisions.md)의 S: 답이 오기 전에는 자리표시 그대로). [설계 16장](../design/16-stages-3-to-7.md)은 그것을 공개 전 소유자 물음(OD-7.12)으로 두었다. 팩의 라이선스는 팩 대화상자가 사람에게 보이는 값이다([설계 4장](../design/04-packs.md)).
- 주도 세션이 물으며 적은 사실: 의존성은 모두 허용형이다(gpui Apache-2.0, Lucide ISC, One Dark MIT). 묶어 싣는 글꼴은 없다.
- 주도 세션이 적은 권장의 이유: Rust 생태계의 표준 이중 라이선스, 상업적 사용 가능, Apache 쪽의 특허 허락, 팩과 드라이버를 만드는 사람이 쓰기 쉬움.
- 소유자의 답(2026-11-29, 말 그대로): "MIT OR Apache-2.0(권장)".

## 결정

1. **저장소 전체의 라이선스는 `MIT OR Apache-2.0`이다.** 코드, 문서, 제품 팩이 그렇다. 둘 가운데 하나를 골라 쓴다. 본문은 뿌리의 `LICENSE-MIT`와 `LICENSE-APACHE`다. 기여는 같은 이중 라이선스로 받는다(뿌리 README의 「License」 절).
2. **제3자 출처의 파일은 그 `NOTICE.md`가 적은 라이선스다.** [`crates/hbs_ui/NOTICE.md`](../../crates/hbs_ui/NOTICE.md), [`crates/hbs_shell/NOTICE.md`](../../crates/hbs_shell/NOTICE.md): gpui의 API를 옮긴 곳은 Apache-2.0, One Dark와 One Light의 색 값은 MIT, Lucide 아이콘은 ISC(Feather에서 온 부분은 MIT 고지).
3. **제품 팩 std의 `license`는 `MIT OR Apache-2.0`이다.** 제품 개정 0.7.1이다([`hbs_catalog.md`](../interfaces/hbs_catalog.md) 17.7절).
4. **템플릿 팩의 `license = "MIT"`는 그대로다.** `templates/*/pack.toml` 아홉이다.
5. **크레이트 매니페스트에는 `license` 필드를 두지 않는다**(주도 세션의 판단 1). 뿌리 `Cargo.toml`과 크레이트의 `Cargo.toml` 51개는 바꾸지 않는다.

## 근거

- 결정 1: 소유자의 답이다.
- 결정 3: 제품 팩은 저장소의 일부이고, 그 매니페스트의 `license`는 팩 대화상자가 보이는 값이다. 그래서 저장소의 SPDX 식을 그대로 적는다.
- 결정 3의 판: 팩 semver(설계 4장)의 패치 자리를 올렸다(0.7.0에서 0.7.1). 바뀐 것은 매니페스트의 두 줄(`version`, `license`)이고, 타입 파일 여섯과 CSV 대응표의 바이트는 0.7.0 그대로다. 이 저장소의 판 요구에서 `^0.7`은 0.7.1에도 맞는다([`hbs_bench.md`](../interfaces/hbs_bench.md)의 `VersionReq::matches`). 앞의 개정(0.4.0~0.7.0)은 타입이나 쌍둥이를 바꿔 부(minor) 자리를 올렸다.
- 결정 4: 템플릿은 사용자가 베껴 자기 팩을 만드는 출발점이다. MIT는 저장소의 이중 라이선스 가운데 하나다(주도 세션의 판단).
- 결정 5: 크레이트는 게시하지 않는다(뿌리 `Cargo.toml`의 `[workspace.package]`에 `publish = false`). 뿌리의 라이선스 파일이 저장소 전체를 덮는다. cargo-deny는 게시하지 않는 작업공간 크레이트를 라이선스 검사에서 빼고(`deny.toml`의 `[licenses.private]`의 `ignore = true`), 바깥 의존의 라이선스를 모두 본다. 고르지 않은 안: `[workspace.package]`의 `license`와 크레이트마다 `license.workspace = true`.

## 결과

- **바뀐 파일**(꾸러미 LIC).
  - 뿌리 `LICENSE-MIT`: 표준 MIT 글이다. 저작권 줄은 `Copyright (c) 2026 hbstudio contributors`다. 다섯째 줄(`Permission is hereby granted, …`)부터 끝까지는 `crates/hbs_ui/assets/LICENSE-ONE-MIT`의 그 자리와 바이트가 같다.
  - 뿌리 `LICENSE-APACHE`: 저장소의 upstream 사본 `crates/hbs_ui/assets/LICENSE-GPUI-APACHE`의 21행(`Apache License`)부터 끝(`END OF TERMS AND CONDITIONS`)까지와 바이트가 같다. 뺀 것은 그 사본의 머리 20행이다: Zed의 저작권 줄 `Copyright 2022 - 2025 Zed Industries, Inc.`, 그 아래의 Apache-2.0 적용 고지(`Licensed under the Apache License, Version 2.0 …`부터 `limitations under the License.`까지), 빈 줄. 사본의 끝에는 gpui만의 줄이 없다.
  - 뿌리 `README.md`, `README.ko.md`: 라이선스 배지와 「License」·「라이선스」 절. 감사의 말과 제3자 자료의 글은 그대로다.
  - `packs/std/pack.toml`: `version = "0.7.1"`, `license = "MIT OR Apache-2.0"`. 그 판과 팩 다이제스트를 아는 곳이 함께 바뀌었다: `hbs_files`의 기대 표(`crates/hbs_files/src/product.rs`, [`hbs_files.md`](../interfaces/hbs_files.md) 33절), 손 다이제스트 `fixtures/s7/csv/std.digests`, 지금 제품 std를 인용하는 손 기준 기록 셋의 머리(`fixtures/s9/operator/answered.run.jsonl`, `fixtures/s10/control/agent-started.run.jsonl`, `fixtures/s9/measurements/group_fail.run.jsonl`), 그 값을 보는 시험. 값과 계산 방법은 `hbs_catalog.md` 17.7절과 [`fixtures/README.md`](../../fixtures/README.md)의 `s7/csv` 절이다. 0.7.0을 싣는 설치는 이 판에서 `ProductUnverified`다.
  - `deny.toml`의 `[licenses.private]` 주석. 정책 값은 그대로다.
  - 설계 16장의 OD-7.12와 std 팩 라이선스의 행에 「뒤에 바뀜」, [`docs/process/handover.md`](../process/handover.md) 3.3절의 소유자 결정.
- **그대로인 것.** 동결 입력 std 0.3.0(`fixtures/s4/frozen-product/packs/std/`)의 `license = "LicenseRef-hbstudio"`와 그것을 보는 fixture와 시험(`hbs_catalog::fixtures::std_pack_entry()` 같은 것). 옛 판의 사실이다. 템플릿 팩 아홉의 `MIT`. 크레이트 매니페스트와 `Cargo.lock`.
- **이 기록이 정하지 않는 것.** OD-7.12의 다른 몫인 한글 글꼴의 라이선스. 묶어 싣는 글꼴은 없다(맥락).

## 대체하는 기록

- [ADR 0032](0032-stage-3-contract-decisions.md)의 S 가운데 라이선스의 몫("답이 오기 전에는 자리표시 `LicenseRef-hbstudio` 그대로"): 답이 왔고 제품 std는 0.7.1부터 `MIT OR Apache-2.0`이다. S의 나머지(3단계 개정의 판 0.3.0과 1·2단계 기준의 재발행)는 그대로다.
