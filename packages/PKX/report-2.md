# PKX 보고 (수정 회차 1)
- rev: 21 | package: PKX | status: done
- branch: pkg/PKX | commit: ea05367330b257e4f445f4bd99238366b80a2025 | gate: PASS(공식 범위)

> 주도 세션이 옮김(요약). 1회차는 `report-1.md`.

- **N1.** 공식 범위로.
- **N2.** e38f67da: `wire-fields.txt`에 `expected_digest`·`digest_match`(`subject`는 이미 `wire-keys.txt`에 있어 주석만), `tools/README.md`의 `inflate-in-files`(매니페스트만 선언한 경우는 못 보는 한계), `runtime.md` 4.9와 5절.
- **N3.** gate가 둘을 더 잡아 고쳤다: 9ecc1f71(`hbs_cli`의 `#[cfg(test)]`가 `hbs_files::fixtures::zip`을 쓰던 것을 데이터 fixture `compress-archive.zip`과 그 바이트 변형으로), ea053673(`one_language`: 팩 관리자 찾아보기의 gpui 경로 창 오류를 `SYSTEM_TEXT`에 셋, 24 → 27). 공식 핵심 gate PASS. 자체 시험 552/1 실패는 base에 TOK가 없어서(main 합친 뒤 다시).
- 부하에서 흔들린 hbs_cli 시험 둘(`debug_faults`, `control`)은 LOAD가 다룬다.

## 남은 것
- main 합침과 `StatusWord` 차례(지금 `DigestMatches`·`DigestMismatch`·`UnavailableNoExpectedDigest`가 base의 끝 `ChannelClosed` 뒤).
- 보안 검토가 볼 곳: `archive.rs`, `management.rs`의 `from_archive`·`stated`·`mismatch`·`act`, `trust.rs`의 `develop`·`disable`, `machine_store`의 `disable_pack_everywhere`, `layers.json`의 `inflate-in-files`.

REPORT PKX ea05367330b257e4f445f4bd99238366b80a2025 gate=PASS
