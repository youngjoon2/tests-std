# FU3-LIC 링크되는 의존성의 라이선스 본문 (구현 에이전트, n4)

- **공통.** 먼저 `D:\hbstudio-wt\coord\packages\FU3\common.md`를 끝까지 읽는다. 원천, 하지 않는 것, 보고가 거기 있다. 이 꾸러미는 GUI를 띄우지 않는다.
- **worktree.** `D:\hbstudio-wt\n4`, 가지 `pkg/FU3-LIC`, base는 `scope.txt`의 `base`(FU3-TOOL이 든 main)다.
- **범위.** `scope.txt`다. 보호 경로는 거기 `protected`로 적은 것만 고친다.
- **원천.** `packages/FU3-TOOL/report.md` 「계약과 다른 점, 남은 것」 첫 항목과 「리드에게 요청」 1. 판정 J77.

## 문제와 목표

1. **L1 의존성의 라이선스 본문.**
   - `docs/architecture/dependencies.md` 5장은 고지문(의존성 라이선스)을 설치본에 넣는다고 정한다.
   - 앱 실행 폴더(`ops\build-app.*`, `target\app\notices\`)에는 저장소의 라이선스와 `hbs_ui`·`hbs_shell`의 고지문만 있다. 제품 실행 파일이 링크하는 외부 크레이트의 라이선스 본문은 저장소에도 앱 폴더에도 없다. 예: crates.io의 크레이트, Zed 저장소에서 고정한 gpui 계열.
   - 목표:
     - 제품 실행 파일 여섯이 링크하는 외부 패키지마다 그 패키지의 이름, 판, 라이선스 식과 라이선스 본문이 저장소에 있다. 판은 `Cargo.lock`의 것이고, 대상은 `x86_64-pc-windows-msvc`, 보통 의존, 제품이 켜는 기능이다.
     - 앱 실행 폴더의 `notices\`에도 든다.
     - 본문은 그 패키지 소스에 든 파일을 바이트 그대로 옮긴다. 소스는 cargo가 이 PC에 이미 받아 둔 것이다.
   - 같은 본문이 여러 번 나오면 묶어도 된다. 어느 패키지가 어느 본문을 쓰는지는 남는다.
2. **L2 어긋나면 gate가 실패한다.**
   - 다음 경우에 gate(정책 `appFolder.notices`의 자리와 같은 곳)가 실패한다:
     - `Cargo.lock`의 링크되는 패키지가 더해지거나 빠짐
     - 판이 바뀜
     - 라이선스 본문이 빠짐
   - gate 자체 시험에 그 사례가 있다.
3. **L3 다시 짓는 길.**
   - 의존성을 바꾸는 계약 꾸러미가 이 목록을 다시 짓는 길이 있다. 저장소의 스크립트 하나이고, 사람이 돌린다.
   - 네트워크를 쓰지 않는다: `cargo metadata --offline --locked`와 로컬 소스.
   - 그 쓰는 법을 `tools/README.md`에 적는다.

## 필독

- `D:\hbstudio-wt\n4\AGENTS.md` 전체(특히 4·6·7절).
- `docs/architecture/dependencies.md`, `tools/README.md`(App folder, Layer policy, Self-tests), `tools\policy\layers.json`의 `appFolder`, `ops\build-app.ps1`, `ops\build-app.cmd`, `deny.toml`, ADR 0048.
- `packages/FU3-TOOL/report.md` 전체(앞 꾸러미가 정한 고지문 배치).

## 수용 기준

1. 제품 실행 파일 여섯이 링크하는 외부 패키지마다 이름, 판, 라이선스 식, 본문이 저장소에 있고 `target\app\notices\`에 든다. 보고에 패키지 수와 묶은 본문 수를 적는다.
2. 패키지 하나를 목록에서 빼거나, 판을 바꾸거나, 본문 하나를 빼면 gate 자체 시험이 실패한다. 고치기 전과 뒤의 출력을 보고에 붙인다.
3. 다시 짓는 스크립트가 네트워크 없이 같은 결과를 낸다(두 번 돌려 바이트가 같다).
4. 핵심 gate PASS(기본 설정)와 `tools\test-gate.ps1` PASS.

## 추측 금지

- 라이선스 본문을 짓지 않는다. 패키지 소스에 라이선스 파일이 없으면 다음을 지킨다:
  - 그 사실과 매니페스트의 라이선스 식을 그대로 적는다.
  - 본문은 같은 라이선스의 다른 패키지에서 옮긴 바이트로만 채울 수 있다. 그렇게 채웠다면 그 사실을 적는다.
  - 그래도 없으면 멈추고 보고한다.
- 허용 의존성 밖의 도구(cargo-about 같은 것)를 설치하거나 쓰지 않는다. 새 크레이트를 들이지 않는다.
- 저장소에 새로 두는 자리는 뿌리의 `third-party/` 폴더 하나와 `tools/third-party.ps1` 하나다(`scope.txt`). 다른 자리가 필요하면 멈추고 보고한다.

## 보고

공통의 「보고」대로. 보고 본문은 마지막 메시지로 낸다(주도 세션이 옮긴다). 마지막 줄은 `REPORT FU3-LIC <커밋> gate=PASS|FAIL`.
