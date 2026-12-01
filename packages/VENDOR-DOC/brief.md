# VENDOR-DOC 외부 소스를 담은 뒤의 지침과 문서 (구현 에이전트, g2)

- **공통.** 먼저 `D:\hbstudio-wt\coord\packages\BB3-FIX\common.md`를 끝까지 읽는다. 이 꾸러미는 문서만 고친다.
- **worktree.** `D:\hbstudio-wt\g2`, 가지 `pkg/VENDOR-DOC`, base는 `scope.txt`의 `base`다. VENDOR가 병합된 main이다.
- **원천.**
  - VENDOR 보고 `D:\hbstudio-wt\coord\packages\VENDOR\report.md`의 「문서에 고칠 것」과 「리드에게 요청」 2~5
  - 판정 J108 `D:\hbstudio-wt\coord\packages\BB3\judgment.md`
  - ADR 0055

## 고칠 것

1. **`AGENTS.md`(지침, 주도 세션의 결정).**
   - 6절 환경: 외부 패키지의 소스는 저장소의 `vendor\`에 있고, cargo는 오프라인으로 그곳만 읽는다(ADR 0055). 네트워크 없이 빌드한다.
   - 7절 보호 경로 목록에 `vendor/`를 더한다. 이 보호는 폴더 단위다. 범위 파일의 `path vendor/**` 그 자체로만 고칠 수 있다.
   - 7절에 하나를 더 적는다: `Cargo.lock`을 바꾸는 꾸러미는 `tools\vendor.ps1`로 `vendor\`를 다시 짓는다.
   - 머리의 `Instruction-Rev`를 22로 올린다.
   - 글은 짧게 쓰고, 기존 절의 말투와 구조를 따른다.
2. **`docs/process/lead.md` 4절, J79 문단.** `Cargo.lock`을 바꾸는 꾸러미의 범위 파일에 `path vendor/**`와 `protected .cargo/config.toml`을 넣는다. 그 꾸러미는 다음 순서로 돌린다:
   1. `tools\vendor.ps1`
   2. `tools\third-party.ps1`
   3. gate

   새 패키지를 받는 동안만 네트워크를 쓰는 절차는 `tools\README.md`에 있다.
3. **`docs/spec/requirements.md` ACC-7.1.** gate의 폴더 예외가 비어 있다는 기록 뒤에 사실을 더한다: `vendor\`는 트리 검사 밖이고 gate의 `vendor` 단계가 따로 본다(ADR 0055).
   - 설계 문서(`docs/design/`)에 같은 사실을 고쳐야 할 줄이 있으면 「리드에게 요청」에 적는다. 이 꾸러미의 범위가 아니다.
4. **VENDOR 보고의 「문서에 고칠 것」.**
   - 코드 지도 `README.md`
   - 기능 사양서 FS-QLT
   - 설명서의 소스 빌드 줄
   - `runtime.md` 6.3·6.4절
5. **이어받기 안내 `docs/process/handover.md`.**
   - 기준을 이 꾸러미의 base로 바꾼다.
   - 닫힘: VENDOR(J98·J99·J108), FN-F18(gate의 `--offline`)
   - 열린 줄:
     - 단독 Rust 설치본을 받아들이지 않음(J108의 5)
     - 흔들린 시험 셋(VENDOR 보고 요청 6)
     - gate가 못 보는 것: 파일과 `.cargo-checksum.json`의 그 줄을 함께 바꾸면 통과함
   - `hbs_plan` 속성 시험은 BB3-FIX-PROP이 고친다. 아직 병합 전이면 「꾸러미 BB3-FIX-PROP이 고치는 중」으로 적는다.

## 수용 기준
1. 원천 항목마다 고친 파일과 절이 보고의 표에 있다.
2. 문서가 말하는 이름(스크립트, 단계, 절)은 지금 트리에 있다.
3. 핵심 gate PASS.

## 보고
공통의 「보고」대로 한다. 마지막 줄은 `REPORT VENDOR-DOC <커밋> gate=PASS|FAIL`이다.