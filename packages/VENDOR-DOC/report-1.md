# VENDOR-DOC 보고 (1회차)
- rev: 22 | package: VENDOR-DOC | status: done
- branch: pkg/VENDOR-DOC | commit: 216ceaea6838ddd3d185631a4527c9f1c009dc3a | gate: PASS

> 주도 세션이 옮김(요약): 에이전트의 마지막 메시지.

## 변경 요약
- `AGENTS.md`: Instruction-Rev 22, 6절 오프라인 빌드 줄, 7절 보호 목록에 `vendor/`와 「`vendor/`만은 폴더 단위, `path vendor/**` 그 자체로만, `Cargo.lock`을 바꾸면 `tools\vendor.ps1`로 다시 짓는다」.
- `lead.md` 4절 J79 문단: 범위에 `path vendor/**`, `protected .cargo/config.toml`, `path third-party/**`. 순서 vendor.ps1 → third-party.ps1 → gate.
- `requirements.md` ACC-7.1: 「뒤에 바뀜(6288a53, VENDOR, J98)」.
- 코드 지도 `README.md`(1절 표의 `vendor/`·`tools/`·`.cargo/config.toml`·`third-party/`·`target/` 행, 3.15, 4.10), 기능 사양서(FS-QLT-1·2, FS-PRD-2), 설명서 「처음 띄우면」, `runtime.md` 6.3·6.4.
- `handover.md`: 기준 `6288a53`, 2절·2.1·3.4 머리, 새 표 「외부 패키지의 소스를 담은 뒤」(닫힘 셋, 열림 넷).

## gate 출력
```n[gate] PASS (core: inputs, toolchain, paths, format, links, vendor, layers, scans, dependencies, clippy, tests)
```n
## 리드에게 요청
1. 설계의 이력 글(`12-migration.md` 32·233행, `16-stages-3-to-7.md` 1861·1973·2024·2062행)에 「뒤에 바뀜(ADR 0055)」을 달지.
2. `docs/process/workflow.md`: 124행 보호 집합, 252~263행 gate 단계 표(`vendor` 단계), 266행 작업공간 전체 파일.
3. 뿌리 `README.md`·`README.ko.md`의 트리 목록과 「Running a build」.
4. `Cargo.lock`을 바꾸는 꾸러미의 받기 단계를 누가 허락하는지.
5. `setup.md` 12절의 「해 보지 않음」 줄을 소유자 확인에 올릴지.
6. ACC-7.1 상태 칸에 한 문장을 더했다(지시대로).

REPORT VENDOR-DOC 216ceaea6838ddd3d185631a4527c9f1c009dc3a gate=PASS
