# FU3-TOOL 앱 실행 폴더의 고지문 (구현 에이전트, n4)

- **공통.** 먼저 `D:\hbstudio-wt\coord\packages\FU3\common.md`를 끝까지 읽는다. 원천, 하지 않는 것, 보고가 거기 있다. 이 꾸러미는 GUI를 띄우지 않는다.
- **worktree.** `D:\hbstudio-wt\n4`, 가지 `pkg/FU3-TOOL`, base main `b93b2d44f4ee6336de3b501f5992fcabe14b56dd`.
- **범위.** `scope.txt`다. 보호 경로는 거기 `protected`로 적은 것만 고친다.

## 문제와 목표

1. **T1 앱 실행 폴더의 고지문(UIX 판정 J8, `packages/UIX/fix.md`).**
   - `ops\build-app.ps1`과 `ops\build-app.cmd`는 제품 실행 파일과 `packs`, `templates`를 `target\app\`에 꾸린다. 그런데 실행 파일이 싣는 제3자 자산의 고지문은 그 폴더에 없다.
   - 그런 자산의 예: `crates\hbs_ui\assets\fonts\`의 글꼴과 OFL 1.1 본문, `crates\hbs_ui\NOTICE.md`가 적는 아이콘과 테마.
   - 목표:
     - 앱 실행 폴더만 받아 쓰는 사람이 그 폴더 안에서 실린 자산의 라이선스와 고지 본문(OFL 1.1 본문 포함)을 읽을 수 있다.
     - 저장소의 라이선스(`LICENSE-MIT`, `LICENSE-APACHE`)도 함께 든다.
   - 무엇이 실리는지는 코드와 `NOTICE.md`, `docs/architecture/dependencies.md`에서 읽는다. 이름으로 추측하지 않는다.
   - 실린 자산과 고지문의 대응이 어긋나면 gate가 실패한다. gate 자체 시험(`tools\test-gate.ps1`의 `build-app-*`)과 정책(`tools\policy\layers.json`의 `appFolder`)이 앱 폴더의 배치를 이미 본다. 같은 자리에서 고지문도 보게 한다.
   - `.ps1`은 ASCII만, `.cmd`는 ASCII와 CRLF다(`AGENTS.md` 6·7절).
2. **T2 문서.** 바뀐 배치를 `tools/README.md`에 적는다. 설명서와 실행 구조(`docs/architecture/runtime.md` 6.3절)의 고칠 줄은 「문서에 고칠 것」에 적는다.

## 필독

- `D:\hbstudio-wt\n4\AGENTS.md` 전체(특히 4·6·7절).
- `tools/README.md`, `ops\build-app.ps1`, `ops\build-app.cmd`, `tools\test-gate.ps1`의 `build-app-*`, `tools\policy\layers.json`의 `appFolder`.
- `crates\hbs_ui\NOTICE.md`, `docs/architecture/dependencies.md`, ADR 0044, ADR 0048.

## 수용 기준

1. `ops\build-app.ps1`과 `ops\build-app.cmd`가 꾸린 `target\app\`에 실린 자산마다 고지문이 있다. 두 길이 같은 배치다.
2. 고지문 하나를 빼거나 실린 자산 하나를 더하면 gate 자체 시험이 실패한다. 고치기 전과 뒤의 출력을 보고에 붙인다.
3. 핵심 gate PASS(기본 설정).

## 추측 금지

- 라이선스 본문은 저장소에 있는 파일을 그대로 쓴다. 새 본문을 짓지 않는다. 저장소에 없는 본문이 필요하면 멈추고 보고한다.

## 보고

공통의 「보고」대로. 마지막 줄은 `REPORT FU3-TOOL <커밋> gate=PASS|FAIL`.
