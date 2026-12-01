# VENDOR-DOC 보고 (수정 회차 1)
- rev: 22 | package: VENDOR-DOC | status: done
- branch: pkg/VENDOR-DOC | commit: 323aa750f41c3de3667f31cf4f5cd7c1b32bbe04 | gate: PASS

> 주도 세션이 옮김(요약): 에이전트의 마지막 메시지. 1회차는 `report-1.md`, 회차 지시는 `fix-1.md`.

## 변경 요약
- **N1.** `12-migration.md` 32·233행, `16-stages-3-to-7.md`의 86·1836·1861·1973·2024·2062행에 「뒤에 바뀜(꾸러미 VENDOR, main 6288a53, ADR 0055)」. legacy로 한정한 1847행은 그대로.
- **N2.** `workflow.md`: 보호 집합의 `vendor/**`와 폴더 단위 보호, gate 단계 표에 6 `vendor`(뒤를 다시 매김), 작업공간 전체 파일, 그리고 모순이던 127행·「폴더 예외 없음」 줄·26행 J79 절차.
- **N3.** 뿌리 `README.md`·`README.ko.md`: 빌드에 네트워크가 필요 없음, 트리에 `vendor/`.
- **N4.** `lead.md` 4절 J79 끝에 받기 단계 허락(J109), `deny.toml`의 `[sources]` 키대로.
- **N5.** `handover.md` 3.1절에 setup.md 12절의 「해 보지 않음」 넷을 소유자 확인으로.

## gate 출력
```n[gate] PASS (core: inputs, toolchain, paths, format, links, vendor, layers, scans, dependencies, clippy, tests)
```n
## 리드에게 요청
1. `deny.toml`의 `allow-git`은 zed 하나인데 `Cargo.lock`의 git 출처는 여섯이다(나머지 다섯은 Windows 그래프 밖). 받기 규칙을 넓힐지 정해 달라.
2. `docs/README*`는 고치지 않았다(문서 목록).

REPORT VENDOR-DOC 323aa750f41c3de3667f31cf4f5cd7c1b32bbe04 gate=PASS
