# BB2-FN 기능의 블랙박스 검증과 리뷰 (Codex w1:p8)

- **너.** 검토 에이전트다(`AGENTS.md` 9절).
- **worktree.** `D:\hbstudio-wt\g2`, 가지 `pkg/BB2-FN`, main `66de98ec3643a2cb5a395f34b236bf008c437ae1`이다. 커밋하지 않는다.
- **공통.** 먼저 `D:\hbstudio-wt\coord\packages\BB2\common.md`를 끝까지 읽는다. 문제, 근거 문서, A의 규칙, 하지 않는 것, 보고가 거기 있다.
- **이번 대화.** 앞의 일(UIX-B)과 이어지지 않는 새 일이다. 앞 대화의 판단을 끌어오지 않는다.

## A. 기능의 블랙박스 검증

**기대의 근거.**
- 공통의 「기능」 문서가 근거다.
- 기능 사양서의 기능마다 「입구, 규칙과 한계, 검증 수준」이 확인의 단위다.
- 설명서가 약속한 글과 종료 코드는 실제 출력과 글자 단위로 견준다. 두 언어를 모두 본다.

**돌려 볼 것.** 명령줄과 창 없이 되는 흐름이다.

1. **짓기와 준비.**
   - 설명서와 `docs\process\setup.md`가 말하는 대로 짓는다. PowerShell 길과 cmd.exe 길(`ops\env.cmd`, `tools\cargo.cmd`)을 둘 다 쓴다.
   - `ops\setup.cmd`는 인자 없이(확인만) 돌린다.
   - 앱 실행 폴더 `ops\build-app.ps1`(그리고 `ops\build-app.cmd`)의 결과를 설명서와 대조한다. 앱(`hbstudio.exe`)은 띄우지 않는다.
2. **명령줄 `hbs.exe`.** 설명서의 「명령줄과 종료 코드」와 명령마다의 절이 약속한 것을 모두 본다.
   - 명령: `fmt`, `check`, `plan`, `run --simulated`(선택: 테스트, 태그, 파일 여럿, `--dut` 여럿, 실제 속도, 이미지 바꿔치기), `export`(junit, csv, csv-lines), CSV 변환과 가져오기, `pack`, `engine`처럼 설명서와 기능 사양서가 명령줄에 있다고 한 것
   - 실장비나 포트에 닿을 수 있는 명령(`probe`, 벤치 대상의 `safe`, 벤치 실행과 무장)은 돌리지 않는다. 그 명령은 도움말, 인자 검사, 장비 없이 나는 거부만 본다. 포트 이름이나 장비 주소를 인자로 주지 않는다. 그 밖은 「확인 못함, 실장비」로 둔다.
   - 종료 코드 표의 줄마다
   - 사람의 줄(`ask`, `operator`)이 물을 사람이 없는 실행에서 어떻게 끝나는가
3. **BB 뒤에 들어온 기능.**
   - BB의 지적(`D:\hbstudio-wt\coord\packages\BB-X\review.md`)이 고쳐졌는지 겉에서 다시 본다. 이 파일은 A를 시작할 때 읽어도 된다.
   - AI 조작 통로(ADR 0045, 계약 59)에서 창 없이 닿는 몫: `hbs_control_mcp.exe`의 시작과 거부, 설정 11의 해석.
   - 입력 한도와 그 값의 글(FU-LIM, FU-LANG), 앱 실행 폴더(L3), 라이선스 글(L1).
4. **설명서의 예제와 흐름.** 빠른 시작의 예제, 멀티 프로필, CSV 가져오기·보기·내보내기를 명령줄로 닿는 만큼 따라 한다.
5. **깨뜨린 입력.**
   - 빈 파일, 아주 큰 파일, UTF-8이 아닌 파일, BOM·CRLF·LF 섞임, 한글과 공백이 든 경로
   - 깨진 TOML, 없는 팩, 없는 DUT 프로필
   - 중간에 끊긴 실행 폴더, 같은 대상에 동시에 쓰기
   - 한도를 넘는 입력
6. **화면.** 띄우지 않는다. 화면으로만 확인할 수 있는 기능은 「확인 못함, 화면」으로 목록만 남긴다(BB2-UI의 몫).

## B. 기능 코드의 리뷰

1. **읽을 차이.** `git -C D:\hbstudio-wt\g2 diff a603a55fd4df162b2ea5e4a10bb3bb412704f61c 66de98ec3643a2cb5a395f34b236bf008c437ae1`에서 화면 크레이트(`hbs_ui`, `hbs_shell`, `hbs_view_*`)를 뺀 몫이다.
   - 순수, IO, 실행 파일, 모델 크레이트, `hbstudio`의 조립 가운데 화면이 아닌 곳(AI 조작의 연결, 앱 자리, 설정), `testkit`, `tools`, `ops`가 여기에 든다.
   - 크레이트별로 나눠 읽어도 된다.
2. **보는 것.** `AGENTS.md` 9절의 2번이다. 기능 쪽에서 특히 본다:
   - 장비 안전(3절): 모든 호출이 가드를 지나는가, 한계 밖 호출이 깎여 보내지지 않는가
   - 계층(5절)과 `tools\policy\layers.json`
   - 삼킨 오류, 기본값 채우기, 재시도, fallback, 새 설정이나 환경 변수 읽기
   - AI 조작 통로의 거부 차례와 승인(ADR 0045)
   - 시험의 질과 흔들리는 시험: `hbs_runs` fx_ask3 (b)와 `hbs_cli` `peer::tests::without_a_reply_a_simulator_that_writes_without_pause_is_given_up_at_the_limit`가 바쁠 때 한 번씩 실패했다. 원인을 짚는다.
   - private 값

## 필독

- `D:\hbstudio-wt\g2\AGENTS.md` 전체. 정직성 2절, 장비 안전 3절, 금지 4절, 환경 6절, 검토 에이전트 9절.
- 공통 `common.md`와 그 「기능」 근거 문서.
- B에서는 차이가 닿는 크레이트의 계약 문서.

## 보고

공통의 「보고」대로 `D:\hbstudio-wt\coord\packages\BB2-FN\review.md`에 쓴다. 마지막 줄은 `REVIEW BB2-FN 66de98ec3643a2cb5a395f34b236bf008c437ae1 verdict=<판정>`이다.
