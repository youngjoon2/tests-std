# DOC-HOME 저장소 첫 화면 README(영어·한국어)와 문서 목차 (글만, N)

## 문제

저장소 뿌리에 `README.md`가 없다. 그래서 GitHub의 첫 화면이 비어 있고, 처음 온 사람은 이 저장소가 무엇이고 어떻게 빌드하고 어디서부터 읽어야 하는지 알 수 없다. 문서는 `docs/` 아래 일곱 폴더에 있지만(설계, 결정 기록, 계약, 계층과 규칙, 명세, 절차, 사용자 설명서) 그 지도가 없다. 설계 목차 `docs/design/README.md`의 AI 조작 문단 끝 문장("지금은 계약이 병합 대상이고 구현은 꾸러미 AIC-C의 계획이 한다")은 낡았다. 구현은 끝났다(`docs/architecture/interfaces.md` 59행 상태 칸, `docs/spec/requirements.md`의 ACC-7.8~7.16).

소유자 요청(2026-11-28, 말 그대로): "추가적으로 문서 정리해주고 메인 화면에 슬 readme.md 작성해줘. 영어로 작성해두고 한국어도 전환가능하도록 해줘. 다른 깃허브 프로젝트 참고해서 예쁘고 센스있게 작성해줘"

## 목표

1. **뿌리 `README.md`(영어)와 `README.ko.md`(한국어).** 두 파일의 맨 위에 서로를 가리키는 언어 전환 줄을 둔다(GitHub에서 흔한 꼴: `English | 한국어`). 두 파일은 같은 구성과 같은 사실이다. 잘 알려진 GitHub 프로젝트의 README처럼 첫 화면에서 한눈에 읽히고 보기 좋게 쓴다: 가운데 정렬한 머리(이름, 한 줄 소개, 배지), 짧은 소개, 기능 요약, 동작 그림, 짧은 예, 시작하기, 문서 지도 같은 것. 구성과 꾸밈은 네가 정한다.
2. **문서 목차 `docs/README.md`(영어)와 `docs/README.ko.md`(한국어).** 폴더마다 누가 읽는지와 어디서부터 읽는지를 적는다(사용자, 테스트 작성자, 기여자, 에이전트). 뿌리 README의 문서 지도가 이것을 가리킨다.
3. **낡은 상태 문장.** `docs/design/README.md`의 위 문장을 지금 사실로 고친다(구현 병합, 근거는 계약 등록부와 수용 체크리스트). 그 밖에 이 꾸러미의 범위 안에서 찾은 낡은 상태 문장도 고치고, 범위 밖에서 찾은 것은 보고에 적는다.

## 판단 (주도 세션)

1. **사실만 쓴다(AGENTS.md 2절).** README가 말하는 기능은 main에 구현된 것뿐이다. 근거는 설계(`docs/design/`), 사용자 설명서(`docs/manual/README.md`), 수용 체크리스트(`docs/spec/requirements.md` 4장)다. 검증 수준을 섞지 않는다: "자동 시험으로 확인", "소유자 확인 필요", "실장비 미검증"을 구별해 쓴다. 시뮬레이션 통과를 실장비 검증처럼 쓰지 않는다. 실제 AI 에이전트로 확인하지 않은 것은 그렇다고 쓴다. 상태 표를 둔다면 수용 체크리스트에서 온다.
2. **예는 저장소의 파일이다.** `.hbt` 예를 보이면 저장소에 있는 파일(예: `fixtures/s2/example/tests/boot.hbt`, 설계 14장과 바이트로 같음)에서 그대로 옮기고 경로를 적는다. 명령 줄은 `docs/interfaces/hbs_cli.md`와 설명서의 사용법과 같아야 한다. 빌드와 준비는 `docs/process/setup.md`, `ops\`, `tools\README.md`의 것이다(PowerShell과 cmd.exe 둘 다, ADR 0044).
3. **그림.** 새 스크린샷은 만들지 않는다(화면을 띄우거나 읽는 도구 금지, AGENTS.md 4절). 저장소에 이미 있는 설명서 그림(`docs/manual/images/`)을 쓸 수 있다. 쓰기 전에 열어 보고 사용자 경로나 장비 값 같은 private 값이 없는지 본다. 동작 그림은 GitHub가 그리는 Mermaid나 이 꾸러미가 손으로 쓴 SVG로 그린다. 로고가 필요하면 손으로 쓴 단순한 SVG다. 다른 프로젝트의 로고, 그림, 글을 옮기지 않는다.
4. **배지.** 저장소가 아는 사실만 배지로 둔다(플랫폼 Windows, Rust 1.98.1, UI gpui 같은 것). 없는 CI, 없는 릴리스, 없는 다운로드 수를 배지로 만들지 않는다.
5. **라이선스.** 저장소에 `LICENSE` 파일이 없고 라이선스는 정해지지 않았다(소유자 몫). 라이선스를 지어 쓰지 않는다. 라이선스 절을 두면 "정해지지 않음"이라는 사실만 적는다. 감사(Acknowledgements)는 저장소의 `NOTICE.md` 파일들이 적은 출처와 라이선스에서만 온다(Zed의 모양을 따름, gpui Apache-2.0, Lucide ISC 같은 것).
6. **private 값.** 소유자의 이름, 계정 이름, 이메일, 사용자 경로를 쓰지 않는다. 저장소 주소가 필요한 자리는 상대 링크로 쓰고, clone 명령은 계정 이름 없이 쓴다(예: `git clone <repository-url>`). 예시 경로는 `D:\example` 같은 가짜다. 옛 실행 도구의 이름(`tools/policy/names.json`)은 어디에도 쓰지 않는다.
7. **다른 프로젝트 참고.** 공개된 잘 알려진 Rust·데스크톱 프로젝트의 README를 읽고 꼴을 참고해도 된다. 그 글이나 그림을 옮기지 않는다.
8. **파일을 옮기거나 이름을 바꾸지 않는다.** 시험과 gate가 문서의 경로를 읽는다.

## 필독

- `AGENTS.md`(Rev 18)
- `docs/design/README.md`, `docs/design/00-conclusion-and-decisions.md`, `docs/design/01-product-and-principles.md`
- `docs/manual/README.md`의 처음 장들과 목차, `docs/spec/requirements.md` 4장
- `docs/process/setup.md`, `tools/README.md`의 처음 절들, `ops\`의 파일 이름
- `docs/architecture/interfaces.md`의 표
- 저장소의 `NOTICE.md` 파일들(`crates/*/NOTICE.md` 등)

## 범위

`scope.txt`의 경로다. `docs/design/README.md`는 `protected` 줄로 이 꾸러미에 허락한다(위 목표 3의 상태 문장만). 그림과 로고를 둔다면 `docs/assets/` 아래다. `docs/manual/README.md`, `docs/spec/ux.md`, `docs/interfaces/hbs_control_mcp.md`, `docs/interfaces/hbs_assist.md`는 같은 때 다른 꾸러미가 고친다. 범위 밖에서 고칠 것을 찾으면 보고에 적는다.

## 수용 기준

1. 뿌리 `README.md`와 `README.ko.md`가 있고, 둘 다 맨 위에 서로를 가리키는 언어 전환 줄이 있으며, 구성과 사실이 같다.
2. `docs/README.md`와 `docs/README.ko.md`가 `docs/`의 폴더 일곱을 모두 다룬다.
3. 네 파일의 상대 링크가 모두 저장소의 파일을 가리킨다. 확인 방법과 결과를 보고에 적는다.
4. README의 기능 문장마다 근거(설계 절, 설명서 장, 수용 항목)를 보고의 대조표에 적는다. 명령 줄과 예의 출처를 적는다.
5. `docs/design/README.md`의 낡은 문장이 고쳐졌다. 그 밖에 고친 것과 범위 밖에서 찾은 것을 보고에 적는다.
6. 핵심 gate PASS.

## 보고

`D:\hbstudio-wt\coord\packages\DOC-HOME\report.md`

## 추가 (소유자 지시 2026-11-28, 띄운 뒤에 더함)

소유자의 말 그대로: "카드나 박스 같은 곳에 둥근 모서리 디자인은 지양하면 좋겠어. ai 느낌이 많이 나고 올드해보려"

- 이 꾸러미가 손으로 쓰는 그림(로고, 동작 그림의 SVG)과 HTML 꾸밈에는 둥근 모서리를 쓰지 않는다: 사각형의 `rx`·`ry`가 없고, 상자·카드·배지 같은 꼴을 직접 그리면 모서리가 각지다. GitHub이 그리는 것(Mermaid의 노드 모양, 배지 서비스의 모양)은 고를 수 있는 한 각진 꼴을 고른다(Mermaid는 `[ ]` 사각 노드를 쓰고 `( )`·`([ ])` 같은 둥근 노드를 쓰지 않는다).
- 앱 화면의 둥근 모서리는 다른 꾸러미가 바꾼다. 설명서의 그림(`docs/manual/images/`)은 그 전의 화면이다.
