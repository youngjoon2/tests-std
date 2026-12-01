# BB3-FN 검토

- reviewed_commit: e63f52eea2dec2fee5c80bcfa70f404e3369680e | base: 66de98ec3643a2cb5a395f34b236bf008c437ae1 | verdict: 수정 필요
- branch: pkg/BB3-FN | Instruction-Rev: 21 | 소스·문서 변경 없음, 커밋 없음. 생성물은 `D:\hbstudio-wt\g2\target\bb3\` 아래뿐이다.

> 주도 세션이 옮김: Fable 5.2 검토 에이전트의 마지막 메시지 본문이다.

**차단 0, 주요 5, 경미 14.**
- A(제품을 돌린 확인)에서 설명서의 글·종료 코드와 어긋난 것은 경미 다섯뿐이다. BB2-FN의 F3·F5와 J73의 끝 코드는 겉에서 고쳐진 것을 확인했다.
- 주요 다섯은 모두 B(차이 읽기)에서 나왔다.
  - F1: CSV 변환의 `대응 없음` 오분류
  - F2: 엔진 마지막 쓰기 실패의 삼킴
  - F3: AI 내보내기 성공 사실의 자리 글
  - F4: 끝난 가져오기 카드가 붙든 핸들
  - F5: 인자 문제에 승인을 먼저 묻는 `new_test`

## A. 블랙박스 검증

- **기대의 근거.** 아래 문서에서 먼저 적었다.
  - 설명서 `docs\manual\README.md`
  - 기능 사양서 3.1·3.3절, `setup.md` 6·11절, `runtime.md` 5·6.3절
  - 계약 59(`hbs_control_mcp.md` 4·6·7절), `hbs_wire.md`·`hbs_cli.md`의 해당 줄
- **읽지 않은 것.** A 동안 `crates\*\src`와 기존 시험은 읽지 않았다.
- **입력.** `target\bb3\ws\`의 손 파일이다. 한글·공백이 든 경로 `한글 예제`, `fixtures\s8\multi_profile`의 사본 `family`, `fixtures\s2\example`의 사본을 썼다.
- **실행 파일.** `ops\build-app.ps1`이 꾸린 `target\app\`의 release다.
- **도구.**
  - `target\bb3\h.ps1`: argv 실행
  - `eng.ps1`: 엔진 제어 쪽
  - `mcp.ps1`: 로컬 이름 있는 파이프로 앱 쪽과 에이전트 쪽
  - `page\`·`settings\`: 공개 표면을 부르는 작은 프로그램
- **묶음.** 같은 꼴의 확인은 한 줄로 묶었다(실행 약 330회).

| # | 근거(문서와 절) | 기대 | 한 것(입력, 명령) | 관찰 | 판정 |
|---|---|---|---|---|---|
| 1 | setup §4·6·11 | Rust 1.98.1 MSVC, 두 셸 같은 확인 | `ops\env.ps1`, `cmd /d /c ops\env.cmd` | 둘 다 `hbstudio env OK: release: 1.98.1, host: x86_64-pc-windows-msvc` | 맞음 |
| 2 | setup §11의 4 | 인자 없는 `setup.cmd`는 확인만, READY | `cmd /d /c ops\setup.cmd` | 13줄 `ok`/`info`, `[setup] READY`, 종료 0 | 맞음 |
| 3 | setup §6, 설명서 「처음 띄우면」, runtime 6.3 | exe 여섯, `packs\`, `templates\`, `notices\`(라이선스 둘, 고지 여덟, `third-party\`), 마지막 줄 `[build-app] OK`, 종료 0, 앱을 띄우지 않음 | `ops\build-app.ps1` | 종료 0, `[build-app] OK: …`. exe 6, packs 8/8·templates 22/22·third-party 162/162 파일이 트리와 SHA-256 같음, 고지 10개 같음. 띄운 프로세스 없음 | 맞음 |
| 4 | setup §6 | 인자를 주면 2 | `build-app.ps1 extra` | `[build-app] REFUSED: … takes no argument.`, 2 | 맞음 |
| 5 | setup §11 | cmd 길로 빌드·시험 | `cmd /d /c "ops\env.cmd && tools\cargo.cmd build … -p hbs_control_mcp -p hbs_simhost"`, `tools\cargo.cmd test -p hbs_text --all-features` | 둘 다 종료 0(자리 토큰 잡음, 시험 115 통과) | 맞음 |
| 6 | 설명서 「명령과 도움말」 | 영어 12줄이 글자 그대로, 종료 0, stderr 없음. `--help`·`--lang en`도 같음. 한국어 첫 두 줄과 export 줄 | `hbs help`, `--help`, `--lang en help`, `--lang ko help` | 영어 블록과 바이트 일치, 한국어 줄 일치 | 맞음 |
| 7 | 「명령과 도움말」「사용법 오류」「명령줄의 언어」 | 표의 글과 그 명령의 사용법 줄, 종료 2 | 명령 없음(en·ko), 모르는 인자, 빠진 인자(run·check·plan·fmt·export·pack·permit·probe·safe), 두 번 쓴 `--dut`(plan·벤치), `--simulated`+`--arm` 두 차례, `--tag "bad tag"`, `--arm "bad id"`, `--image a=1 --image a=2`, `--require other`, `--format CSV-LINES`, `--lang` 뒤·두 번·`fr`·값 없음, plan에 파일 둘 | 24+18건 모두 표의 글과 일치, 2 | 맞음 |
| 8 | 「사용법 오류」(모르는 인자는 `{인자}`) | `hbs help extra`는 `extra`를 모르는 인자로 | `hbs help extra` | `hbs: unknown argument: help` + run 사용법 줄 | 어긋남(F6) |
| 9 | 「빠른 시작」「hbs run」 결과 줄 1·4·13 | 통과, 0, 두 언어 | `run 한글 예제\welcome.hbt --dut …\board.dut.toml --simulated --out runs\q-*`(en·ko), `check`, `plan` | `[Simulation run] Passed: Welcome banner` / `[시뮬레이션 실행] 통과: …`, 0. plan 첫 줄 `hbs-plan 1` | 맞음 |
| 10 | 종료 코드 표 run 3 | 테스트 없음·선택이 비면 3과 표의 글 | 빈 `.hbt`, `--tag absent`, `--test boot_idle --tag nosuchtag` | 3, `no tests. Simulator was not started` / `no tests matched the selection (--test, --tag)`(ko도) | 맞음 |
| 11 | 「표준 오류의 줄」, 종료 2 | 정적 검사 거부 2, 진단 줄 꼴 | 선언 안 된 동사 `uart.frobnicate`(check·run, en·ko) | check 1, run 2와 `정적 검사가 계획을 거부했다(진단 1개)…`, 실행 폴더에 거부 기록 | 맞음 |
| 12 | 「답할 사람이 없는 실행」 | `ask`·`operator`는 `판정 불가(운영자 없음)`, 다음 테스트는 돎, 종료 1 | `person.hbt`(ask, operator, 뒤 테스트) en·ko | 두 테스트 `Indeterminate (No operator)`, `After` 통과, 1. csv-lines에 `no_operator`·`operator_answer`·`not_evaluated` | 맞음 |
| 13 | 「사람에게 묻는 줄」 | 창 안의 줄은 `ask-in-window`, `operator-in-window` | `askwin.hbt` check en·ko | 두 오류, 1 | 맞음 |
| 14 | 「hbs run」 `--require verified` | 사전 점검 거절, 2 | en·ko | `[Preflight] verification-unavailable: …`, 2 | 맞음 |
| 15 | 「이미지 바꿔치기」(BB2-FN F5 뒤의 글) | 이미지를 싣는 테스트만 `image-digest-mismatch`, 안 쓰는 테스트는 통과, 머리 `images`는 읽은 것만 | `flash\use.hbt`·`idle.hbt`에 `--image app=other.bin`·없는 파일·`x=…`·`app`·`=x` | 쓰는 테스트: mismatch 2, 없는 파일 `image-missing` 2. 안 쓰는 테스트: 0, 머리에 바꾼 파일의 해시(없는 파일이면 `images` 없음). 선언 없는 이름 `--image: Unavailable (…)` 2 | 맞음(BB2 F5 해결) |
| 16 | 「hbs run」 `--out` 258자 | 폴더 만들기 전에 거부 | `--out`에 긴 이름(274자·254자) | 274: `--out: Unavailable (… 274 characters …258)` 2, 폴더 없음. 254: 실행 0 | 맞음 |
| 17 | 종료 코드 표 run 4 | 기록을 만들지 못하면 4 | `--out`이 파일 | `…: could not create: … (os error 183)`, 4 | 맞음(설명서는 이 줄의 코드를 적지 않음: 문서의 빈곳) |
| 18 | 「멀티 프로필」 예와 요약 줄 | 세 프로필 요약이 설명서 예와 같음, 가장 나쁜 코드 | `--lang ko run tests\all_boards.hbt --dut nova_a --dut nova_b --dut orion`; `check tests\orion_io.hbt` 세 프로필; 없는 프로필 섞기; `nova_can.hbt`를 orion으로 | 요약 세 줄이 예와 일치(`통과 5`, `통과 4, 건너뜀(필요한 기능 없음) 1`), check 요약 일치. 없는 프로필 `Summary missing: exit 2, No record`, 전체 2. orion 단독 3 | 맞음 |
| 19 | 「hbs run」 예(negatives) | 설명서의 네 줄, 종료 1 | `run tests\negatives.hbt --dut duts\nova_a.dut.toml` | 줄 일치, 1. JUnit에 failure 둘, `no_verdict` skipped | 맞음 |
| 20 | 「보드 더하기와 빼기」 | 지운 프로필은 경고, 종료 그대로. 지운 프로필을 `--dut`로 주면 2 | `nova_b.dut.toml`을 지운 사본 | `warning[dut-profile-unknown] … 다른 프로필로 돈다.` 0 / 2 | 맞음 |
| 21 | 「hbs run」 선택지 | 파일 여럿은 같은 프로젝트, `--test` 여럿은 합, `--test`+`--tag`는 교집합 | 두 프로젝트의 파일 섞기, `--test boot_idle --test "Test point voltage"` | `project differs from that of the first test file …` 2 / 두 테스트만 돎 | 맞음 |
| 22 | 종료 코드 표 fmt, FS-HBT-8 | 바꿀 것 0, `--check` 1(쓰지 않음), 읽기·UTF-8·저장 실패 2, 여럿은 가장 큰 것 | BOM+CRLF/LF 섞임+느슨한 공백, CRLF, BOM, 빈 파일, `\xFF`, UTF-16, `.dut.toml`, 없는 파일, 섞어 주기 | `--check` 1(바이트 그대로) → fmt 0(BOM·줄마다의 줄 끝 유지, 공백 정리) → `--check` 0. `invalid UTF-8: \xFF` 2, `expected an .hbt file` 2, 섞으면 2 | 맞음 |
| 23 | fmt 저장(BB-X-3) | 저장이 거절되면 2, 옛 바이트 유지, 곁 파일 없음 | 공유 없이 연 파일, 읽기 전용 파일(en·ko) | `could not save (Replace): … (os error 32/5)` 2, 바이트 같음, `.hbs-save*` 없음 | 맞음 |
| 24 | 같은 대상에 동시에 쓰기 | 기록은 서로 다른 폴더, 입력 사본 이름=다이제스트 | 같은 `--out`으로 run 8개 동시, 한 파일에 fmt 6개 동시 | 종료 모두 0, 실행 폴더 8개(`…-00000001`~`08`) 모두 꼬리 줄 있음, 사본 4개 이름=SHA-256. fmt 모두 0, 결과 한 꼴, 곁 파일 없음 | 맞음 |
| 25 | 입력 한도(FU-LIM, `hbs_files` §35) | 2,097,152바이트·65,536바이트 줄은 받고 +1은 2와 크기·한도의 글 | `size-at/over`, `line-at/over`를 fmt·check·plan·run(en·ko) | 경계 0, 넘으면 `Unavailable (input limit): size 2097153 bytes, limit 2097152 bytes` / `1행 길이 65537바이트, 한도 65536바이트`, 2, 실행 폴더 없음 | 맞음 |
| 26 | 깨진 입력 | 원인이 보이는 2 | 깨진 `dut.toml`, 없는 프로필, 깨진 `hbstudio.toml`, 폴더를 테스트로, 이름이 다른 프로필, 빈 프로필, 없는 모델, `extends` 9층·고리·자기 자신·없는 부모 | 모두 2와 위치·원인(`프로필 사슬이 파일 8개보다 길다`, `프로필 사슬이 돈다: loop_a → loop_b → loop_a` 등). 8층은 0 | 맞음 |
| 27 | 「프로젝트 팩」 고정 | 고정한 팩이 없으면 check·plan 1 | `[pack] nowhere = "=0.1.0"` | check 1 `pack nowhere: no version matches pin =0.1.0`. run은 같은 줄을 stderr에 쓰고 통과 0 | 맞음(run의 코드는 설명서가 말하지 않음: 문서의 빈곳) |
| 28 | 「hbs export」 | 세 형식 0, UTF-8·BOM 없음, CSV는 CRLF, `--lang` 무관한 바이트, CSV 19열, 줄 단위 32열 머리 | 정상 기록 en·ko | 바이트 같음, 열 수와 머리 행 일치 | 맞음 |
| 29 | 「찢긴 기록」「꼬리 줄이 없는 기록」 | 0과 설명서의 알림 글, JUnit·CSV에 `incomplete` | 끝 20바이트 자름, 꼬리 줄 뺌, 머리만, 엔진을 죽여 끊긴 실행 폴더 | 알림이 두 언어 모두 설명서 글과 일치(`…:20: incomplete record: the last line ends without its line feed (22 bytes, not exported)…`), 0. 줄 단위 CSV는 알림만 | 맞음 |
| 30 | 「실패할 때 보이는 글」 | 2와 원인 한 줄 | 반 머리, 빈 기록, JSON 아님, 가운데 줄 깨짐, 입력 사본 없음·바뀜 | 모두 2. `Input digest mismatch: expected …, found …` / 「입력 해시 불일치 · 기대 … · 읽음 …」 일치 | 맞음 |
| 31 | 「실패할 때 보이는 글」 끝 줄(「{원인} 안의 경로는 명령에 준 철자 그대로」) | 읽지 못한 파일의 경로도 준 철자 | `export runs\nothere --format csv`, 입력 사본 없는 폴더 | `hbs export · runs\nothere · D:\…\ws\runs\nothere\run.jsonl: could not read: …` (절대 경로) | 어긋남(F7) |
| 32 | 「hbs permit list」 | 없으면 한 줄, CSV는 머리 행뿐(BOM 없음, CRLF) | `permit list`(en·ko), `--format csv`, `--format xml` | 글 일치, 머리 행 일치, xml은 2 | 맞음 |
| 33 | 종료 코드 표 pack, 「확인하는 법」 | 드라이버 없는 팩은 「시험할 기술 파일 드라이버 없음」, enable은 틀린 줄·입력 끝이면 1(기록 안 함) | 타입만 든 팩으로 `pack test`, `pack enable`에 틀린 id·빈 입력, 없는 폴더 | `Unavailable (No descriptor driver to test)` 2 / 1 `permission not recorded: …` / 2. `%LOCALAPPDATA%\hbstudio`에 새 파일 없음(확인 전후 목록 같음) | 맞음 |
| 34 | `hbs_cli.md` 22.6 `pack list` | 자리와 상태, 읽지 않은 자리를 빈 성공으로 보이지 않음 | `pack list`, `pack list .`, 프로젝트 밖 없는 폴더, 프로젝트 안 없는 하위 폴더 | 제품 `Product location (verified)`, 프로젝트 `Not permitted`. 밖의 없는 폴더는 2 `No project file`. 프로젝트 안의 없는 하위 폴더는 0으로 부모 프로젝트의 팩을 보임 | 어긋남(F8) |
| 35 | 「hbs check --bench」 | 장비 없이 검사, 프로필마다 한 줄, 이름 꼴 오류 2 | `check --bench benches\desk3.bench.toml`(en·ko), `.dut.toml`을 벤치로, `--bench`와 테스트 섞기 | `[Static check] DUT profile: ecu_a (…)` 둘, `driver-unknown` 넷, 1. 「벤치 파일의 파일 이름은 <이름>.bench.toml이어야 한다」 2. 섞으면 `unknown argument` 2 | 맞음 |
| 36 | 「벤치를 여는 명령」(장비 없이 나는 거부만) | 인자 오류와 없는 벤치 파일은 2, 실행 폴더 없음 | `probe`/`safe`/`run --bench`에 없는 파일, `--arm` 빠짐 | 모두 2, 폴더 없음. 장비 주소·포트 이름은 주지 않았다 | 맞음 |
| 37 | 「hbs engine」 0·2, J73 | 입력 끝 0, 악수 뒤 끝 0, shutdown 0, JSON 아님 2, 판 99는 2, 묻지 않은 응답 2와 설명서의 예 글 | `eng.ps1 basic` | E1~E6 그대로. 묻지 않은 응답의 stderr가 설명서 예와 글자 일치. 한도 넘는 줄 2 | 맞음 |
| 38 | 「hbs engine」 2, J73·J76 | 실행 중 입력 끝·받을 수 없는 줄·심장박동 끊김은 2, 기록에 까닭, 실행 뒤의 입력 끝은 0 | 실제 속도의 `wait 20 s` 실행 중 EOF / `not json` / 침묵, 끝난 실행 뒤 EOF | 2(`run.finished` exit_code 2, 기록에 `control_lost` `eof`·`heartbeat_expired`, 꼬리 줄 있음, 끝 상태 `confirmed`) / 2 / 약 2.9 s 뒤 2 / 0 | 맞음 |
| 39 | `hbs_cli.md` 22.5(「실행이나 열린 벤치 연결이 있을 때만 잰다」) | 쥔 것이 없으면 심장박동을 재지 않음 | 악수 뒤 60 s 침묵(입력 열림) | 60 s 동안 끝나지 않음 | 맞음(설명서의 「실행이 없어도 2」는 이 경계를 말하지 않음: 문서의 빈곳) |
| 40 | 「hbs engine」(받은 줄이 UTF-8이 아니면 그 바이트의 16진, 꼴 `{동작} · {세부} · {받은 줄}`) | 16진 앞에도 ` · ` | 악수 뒤 `FF FE 41 0A` | `… decode JSON-RPC · invalid utf-8 sequence of 1 bytes from index 0 ff fe 41` | 어긋남(F9) |
| 41 | 「실제 속도」, `hbs_wire.md` 25절 | 실제 속도는 가상 기다림을 벽시간으로, 기록 본문은 같고 머리에 남지 않음 | `run.start`에 `real_time` 없음/true/false, `wait 2 s` | 0.6 s / 2.6 s / 0.6 s, 머리 뒤 줄의 SHA-256 같음, 머리에 흔적 없음 | 맞음 |
| 42 | `hbs_wire.md` 1161행, 설명서 「hbs engine」 | 다이제스트가 다르면 폴더 전에 거부 | 틀린 `input_sha256` | `not_started`, `digest_mismatch`와 두 값, 폴더 없음, 엔진은 0으로 닫힘 | 맞음 |
| 43 | 계약 59 §6.1~6.5 | 서버가 표를 읽고 파이프에 붙어 인사, 도구 35개(표의 차례, `additionalProperties:false`), 결과 글은 앱의 바이트 그대로, `performed`가 아니면 `isError` | `mcp.ps1 main` | 인사 `operate.hello`(판 1), `tools/list` 35개 차례 일치, 글 바이트 같음, refused는 `isError:true` | 맞음 |
| 44 | 계약 59 §6.5·6.6 | `unknown_tool`·`invalid_params`(-32602, 앱에 닿지 않음), `method_not_found`, id 257바이트는 `-32600 request_id_limit`(id null)·256은 받음, 겹친 키 -32011, 둘째 initialize -32010, 취소는 `operate.withdraw`와 무응답 | 같은 대화 | 모두 그대로 | 맞음 |
| 45 | 계약 59 §6.5(통로의 끝) | 닫힌 뒤와 기다리던 호출은 `channel_closed`의 두 언어 글, stdin이 끝나면 서버도 끝 | 파이프를 닫음(뒤 호출, 기다리던 호출) | 계약의 JSON과 일치, 서버 종료 0 | 맞음 |
| 46 | 계약 59 §6.2·6.3·6.6 | 표 없음·모르는 판·모르는 멤버·겹친 키·꼴 틀림은 -32020, 뒤 요청은 -32010. 인사 거부와 파이프 없음은 -32021 | 표 11가지, 인사에 -32030/-32031로 답 | -32020(`Unknown ticket version: 2`, `Unknown member: more`, `Duplicate key: pipe`, 다른 파이프 이름·원격 이름은 `Invalid member type: pipe`), -32021(`ticket_refused`, `protocol_unsupported`, 시스템의 글) | 맞음 |
| 47 | 계약 59 §6.1(인자는 `--ticket <절대 경로>` 한 쌍) | 틀린 인자는 원인이 보이는 거부 | 인자 없음, `--help`, 상대 경로, 여분 | 종료 1, stderr `Error: Missing`, `Error: NotAbsolute("relative.json")`, `Error: Unexpected("extra")` | 어긋남(F10, 문서의 빈곳도) |
| 48 | 계약 59 §4.2, 기능 사양서 3.3의 11 | TOML 참일 때만 켜짐. 잘못된 값·읽지 못한 파일·없는 키는 꺼짐 | 공개 `Settings::new`에 임시 폴더: `true`, `false`, 없음, `"true"`, `1`, `True`, `[agent]` 아래, 두 번, 빈 파일, 깨진 TOML, 다른 키가 틀림 | true만 켜짐(다른 키가 틀려도 켜짐), 나머지 꺼짐 | 맞음 |
| 49 | 계약 59 §7 「크기」(FN-F3) | 한도를 넘는 첫 테스트는 단독 쪽과 `truncated:true`, `<필드>_count`, `next_offset` 전진 | 공개 `performed`에 3,000행 테스트 하나, 5/9 자리, 작은 것+큰 것, 32/40, 40만 바이트 행 | `evidence_count:3000`·`truncated:true`·`next_offset` null/6/1/32/7, 긴 글은 `…`로 끝 | 맞음(BB2 F3 해결) |
| 50 | 설명서 「명령과 도움말」(설치 폴더) | `fmt`·`export`·`help`는 다른 파일 없이 돎 | `hbs.exe`만 옮긴 폴더 | help 0, fmt 0, export는 읽기 오류 2. check는 `pack location product: … could not read`로 1 | 맞음 |
| 51 | 종료 코드 표 `pack test` 0·1, `pack enable` 0 | 벡터 통과 0, 실패 1, 허용 0 | 돌리지 않음 | 이 PC의 `station\`에 쓴다 | 확인 못함, PC 저장소 |
| 52 | 종료 코드 표 `probe` 0·1, `safe` 0·4, `run --bench` 4, 무장 | — | 돌리지 않음 | — | 확인 못함, 실장비 |
| 53 | setup §11 `ops\build-app.cmd` | ps1과 같은 배치 | 돌리지 않음(공통의 「명령」이 허락한 `.cmd`가 아니다. 지시 A.1은 이름을 든다: 두 문서의 어긋남) | B에서 두 스크립트의 목록이 같음을 읽음 | 확인 못함 |
| 54 | AI 조작의 「글의 자리」·경로 경계(J84·J85·J91), 카드와 승인, 사람의 창 | — | 창과 대화가 있어야 닿는다. 겉에서는 43~49까지 | — | 확인 못함, 화면 |
| 55 | CSV 형식 보기·가져오기·내보내기, `대응 없음`(J47) | — | 명령줄에 입구가 없다(설명서 「CSV 형식과 명령줄」) | B의 F1 참조 | 확인 못함, 화면 |
| 56 | 신호(Ctrl+C·절전)의 요약 `미평가(정지)` 등 | — | 입력 합성 금지 | — | 확인 못함 |

**확인 못함, 화면(목록, BB3-UI의 몫).**
- 환영 탭, 예제 만들기와 새 프로젝트 마법사
- 원문 편집·완성·찾기, 단계·다이어그램, 구조 편집, CSV 형식 보기와 변환, 문제 패널
- 실행 설정 화면과 실행·디버그 패널, 사람에게 묻는 줄의 답, 결과 패널과 내보내기 메뉴
- 모니터·수동 조작, 벤치 패널·마법사·무장, 팩 관리자
- 대화·권한 카드·조작 카드·변경 검토
- 설정 창(설정 11의 토글과 잘못된 값 표시), 팔레트, 상태 표시줄, 언어 전환

## 수행한 검증

- **A.** 위 표다. 실행 전후로 `%LOCALAPPDATA%\hbstudio`의 목록이 같음을 봤다(`ui-state.json` 하나, `%APPDATA%\hbstudio`는 없음). 끝에 `g2`와 main 작업 트리의 `git status`가 비었다.
- **B.** `git diff 66de98ec..e63f52ee`에서 화면 크레이트를 뺀 몫을 세 무리로 나눴다. 내가 띄운 읽기 전용 에이전트 셋이 한 무리씩 끝까지 읽었다(같은 모델, 고치지 않음, cargo 없음).
  - 첫째: `hbs_cli`, `hbs_engine_client`, `hbs_rpc`, `hbs_link`, `hbs_driver_std`, `hbs_station`, `hbs_testkit`
  - 둘째: `hbstudio`(조립의 AI 조작·자리·설정), `hbs_assist`, `hbs_wire`, `hbs_runs`, `hbs_workspace`, `hbs_files`
  - 셋째: `hbs_plan`, `tools`, `ops`, `third-party`
- **내가 다시 읽은 곳.**
  - 주요로 올린 것은 그 자리의 HEAD 코드를 내가 다시 읽었다: `reverse.rs:386-427`, `engine_control.rs:192-197·455-490·744-783`, `assembly_operate_act.rs:13-22`, `assembly_operate.rs`·`assembly_operate_paths.rs`의 그 글.
  - F4는 에이전트의 추적을 받아 적었고 내가 다시 따라가지 않았다(「확인하지 못한 것」).
  - A의 어긋남 다섯의 원인 자리는 A를 마친 뒤 소스를 읽어 적었다(F6~F10).
- **돌린 시험.** `tools\cargo.ps1 test -p hbs_rpc -p hbs_engine_client -p hbs_control_mcp --all-features`: 210개 통과, 실패 0. gate는 돌리지 않았다.
- **문제없던 것(읽어서).**
  - 엔진 끝 코드: `Ending` 하나를 지나고 J73·J75·J76의 표대로다(F2의 길 제외). 끊긴 실행이 0이 되는 다른 경합은 찾지 못했다.
  - 장비 쪽: 가드와 `CheckedCall`, transport에는 변경이 없다. 시험은 루프백과 재생 상대만 쓴다.
  - 의존성과 설정: 일곱+여섯 크레이트의 `Cargo.toml`이 바뀌지 않았다. 새 설정, 환경 변수 읽기, sleep, `#[ignore]`, 시험 밖 `unwrap`이 추가된 줄에 없다.
  - AI 조작:
    - 가용성 → 경로 확인 → 승인 → 수행 직전 재확인의 차례
    - 벤치 실행의 사람 확인
    - `set_setting`이 모양 설정 넷만 받음
    - 프로젝트 경로의 `\`·`:`·`..` 거부와 UNC·장치 경로의 선거부
    - 연 핸들의 최종 위치 판정
    - 자리 이름 함수(`place_in`, `HostPlaces::place`, `engine_place`)의 통과
    - 쪽 줄임, 조회의 백그라운드 처리, `made.rs`의 같은 핸들 삭제
  - `third-party\README.md` 263행:
    - GPL·LGPL·AGPL·MPL·미상이 없다.
    - 모든 식이 `deny.toml`의 허용 갈래로 충족된다.
    - 절대 경로와 이름이 없다.
    - 빌린 본문 14행은 행과 정책에 적혀 있다. 다른 라이선스가 MIT 본문을 빌린 행은 없다.
  - `build-app` 두 입구의 목록이 같다. 실패하면 `target\app\`을 건드리지 않고, 지울 때 링크를 따라가지 않는다.
  - private 값: 추가된 줄은 `C:\EXAMPLE\…`, 192.0.2.x, `EXAMPLE0001`뿐이다.

## 수용 기준 대조

| 지시의 항목 | 결과 |
|---|---|
| A.1 짓기와 준비 | 두 셸의 확인과 빌드, `setup.cmd`, `build-app.ps1`의 배치와 고지문·외부 라이선스 목록이 문서와 같다. `build-app.cmd`는 돌리지 않았다 |
| A.2 명령줄 | 도움말, 사용법 오류, `fmt`·`check`·`plan`·`run --simulated`(테스트·태그·파일 여럿·`--dut` 여럿·이미지·실제 속도), `export` 셋, `pack` 목록과 거부, `permit list`, `engine` 0·2를 두 언어로 봤다. 종료 코드 표는 `pack test` 0·1, `pack enable` 0, `probe`, `safe`, 벤치 실행, `engine` 4를 빼고 줄마다 닿았다. 어긋남 F6~F9 |
| A.3 BB2 뒤의 기능 | BB2-FN F3(쪽)·F5(이미지 글) 해결을 겉에서 확인. F1·F2·F4·F6과 FU3-REVIEW A-F1~F5는 창 없이 닿지 않아 B에서 읽었다(해결로 보임, F3~F5는 새 지적). 조작 서버의 시작과 거부, 설정 11, 쪽 한도 확인. J73·J76 확인, J75(유휴 벤치)는 실장비 쪽이라 못 봄 |
| A.4 예제와 흐름 | 빠른 시작, 멀티 프로필의 예 출력과 요약, 내보내기 셋. CSV 가져오기·보기는 화면 |
| A.5 깨뜨린 입력 | 빈·큰·UTF-8 아님·BOM/CRLF/LF 섞임·한글과 공백 경로, 깨진 TOML, 없는 팩·프로필, 끊긴 실행 폴더, 동시 쓰기, 한도 초과: 모두 원인이 보이는 끝이고 덮어쓰거나 조용히 넘어간 것이 없다 |
| B | 차이 전부를 읽었다(일부 시험 hunk는 「확인하지 못한 것」). 주요 5, 경미 9를 더했다 |

## 결함

**F1 [주요] `crates/hbs_plan/src/scenario_csv/reverse.rs:399`, `:417-422`. 타입이 선언하지 않은 동작과 인자가 `대응 없음`으로 나온다.**
- 어긴 요구:
  - `docs/interfaces/hbs_plan.md` 1680행. 「대응 없음」은 줄이 풀리지만 팩이 CSV 꼴을 선언하지 않은 때이고, 모르는 동작은 「풀리지 않음」이다.
  - 정직성 1·2, 판정 J47
- 실패 방식:
  - **선언 없는 동작.** `.hbt`에 역할은 있고 그 타입에 없는 동작(`main.set_sped speed=5rpm`)을 CSV 형식으로 바꾸면, `member_row`가 타입의 선언을 보기 전에 대응표를 찾는다. 그래서 `변환할 수 없음(대응 없음: main.set_sped)`이 나온다.
  - **선언 없는 인자.** 대응이 있는 동작에 선언 없는 인자(`sped=`)를 써도 `add`가 대응표의 인자를 먼저 찾아 `대응 없음: main.set_speed · sped`가 나온다.
  - **기대.** 둘 다 「풀리지 않음」이다. 이 차이 앞에는 그랬다.
- 이 구분을 보는 시험이 없다. `a_line_without_a_csv_form_has_no_mapping_with_its_role_and_member`는 선언된 이름만 쓴다.
- 화면에서의 모습은 확인하지 못했다(A 55).

**F2 [주요] `crates/hbs_cli/src/engine_control.rs:778-782`. 엔진 모드의 마지막 제어 출력 실패가 버려져 끝 코드에 닿지 않는다.**
- 어긴 요구: 설명서 「hbs engine」과 `hbs_cli.md` 22.5(제어 출력을 쓰지 못함은 2), `AGENTS.md` 9절(삼킨 오류).
- 실패 방식:
  - **조건.** 실행이 스스로 끝나 `run.finished`가 쓰기 큐에 든 뒤(쥔 것이 없음), 제어 쪽이 사라져 입력 끝과 출력 닫힘이 함께 온다.
  - **관찰.** 입력 끝은 「쥔 것 없음」으로 0이 된다. `let _closed = finish_output(&server, receipt)`가 돌려준 실패(쓰기 실패, 5 s 기한)는 `Ending`에 들어가지 않는다. 그래서 끝 코드는 0이다. 그 실행의 접힌 코드가 4여도 0이다.
  - **기대.** 2다.
- 근거의 수준:
  - 이 줄과 `Ending`은 내가 읽었다.
  - `hbs_rpc`의 `Receipt`가 그 실패를 실제로 돌려주는 길은 끝까지 따라가지 않았고 재현하지 않았다.
  - 그 줄 자체는 이 차이 앞부터 있었고, 끝 코드를 `Ending` 한 곳으로 모은 것이 이 차이다.

**F3 [주요] `crates/hbstudio/src/assembly_operate_act.rs:13-22`(`export_location`). AI 내보내기의 성공 사실이 대상 자리를 영어 글 하나로 채운다.**
- 어긴 요구: 계약 59 §7 「글의 자리」(받은 인자는 받은 그대로, 그 밖은 두 언어의 역할 이름), 정직성 1.
- 실패 방식:
  - **조건.** `export_test`나 `export_record`의 대상이 절대 경로이고, 열린 프로젝트의 상대 경로로 바뀌지 않는 경우다. 프로젝트 밖일 때, 또는 안이어도 대소문자나 `\\?\` 꼴이 뿌리와 달라 `strip_prefix`가 실패할 때다.
  - **관찰.** 성공 사실의 자리가 `"export destination"`이 된다. 계약, `ux.md`, 설명서 어디에도 없는 글이고 두 언어 짝도 아니다.
  - **결과.** 에이전트는 자기가 준 경로에 쓰였는지 알 수 없다.

**F4 [주요] `crates/hbstudio/src/assembly_operate.rs:485-497`, `:531-542`, `assembly_assist_review.rs:923-932`. 끝난 `import_test` 카드가 대상 경로의 핸들을 놓지 않는다.**
- 어긴 요구: 숨은 상태(`AGENTS.md` 9절), 계약 59 §4.4(호스트는 엔진이 시작을 답할 때까지만 대상을 쥔다).
- 실패 방식:
  - **쥐는 것.** `import_test`는 승인 전 확인 단계에서 대상의 `HeldPath`를 `proposal_targets`에 넣는다. `HeldPath`는 부모부터 드라이브 뿌리까지 조상 폴더의 핸들이다.
  - **놓지 않는 경우.** 사람이 [거부]하거나, 에이전트가 철회하거나, 턴이 끝나 카드가 `허용 기다림`에서 끝나면 `OperateEvent::Ended`가 나지 않는다. 그래서 그 항목이 남는다. 수행 단계에서 실패로 끝난 가져오기도 같다.
  - **얼마나.** 다음 검토 변경이나 앱 종료까지 남는다.
- 확인하지 못한 것: 그동안 그 폴더들의 이름 바꾸기가 막히는지. 내가 다시 따라가지 않은 지적이다.

**F5 [주요] `crates/hbstudio/src/assembly_operate.rs:469-472`, `:498-507`, `assembly_operate_paths.rs:47-49`. `new_test`가 인자의 문제를 승인 뒤에야 알린다. 이유 글 둘이 고정 어휘에 없다.**
- 어긴 요구: 계약 59 §3(인자 자체의 문제는 `unavailable`), §4.1(쓸 수 없으면 승인을 묻지 않는다), `AGENTS.md` 2절 끝(고정 어휘).
- 실패 방식:
  - **승인의 차례.** `path`가 `nodir/new.hbt`처럼 부모 폴더가 없으면 확인 단계가 통과시켜 사람에게 [허용]을 묻는다. 허용한 뒤 `could_not_perform`(`경로를 확인하지 못함 … : 상위 폴더 없음`)으로 끝난다. 시험 `tests/aic_f/places.rs`의 `p-new-nodir`이 이 꼴을 고정한다.
  - **고정 어휘.** `상위 폴더 없음` / `Parent folder missing`과 `열린 프로젝트가 바뀜` / `The open project changed`는 `docs\` 어디에도 없다. J85가 적은 까닭은 `경로에 상위 폴더가 없음`이다.

**F6 [경미] `crates/hbs_cli/src/main.rs:227-228`. `hbs help extra`가 `help`를 모르는 인자로 말한다(A 8).**
- 설명서 「사용법 오류」의 `{인자}`는 받지 못한 인자다.
- 이 차이 앞부터다.

**F7 [경미] `crates/hbs_cli/src/export.rs:107-116`, `:128-135`, `text.rs:698-704`. `hbs export`의 읽기 실패 글이 절대 경로를 쓴다(A 31).**
- 설명서는 원인 안의 경로가 명령에 준 철자라고 한다. 미완 알림은 준 철자다.
- 이 차이 앞부터다.

**F8 [경미] `crates/hbs_cli/src/packs/trust.rs:323-328`. `hbs pack list <프로젝트 안의 없는 폴더>`가 0으로 부모 프로젝트의 팩을 보인다(A 34).**
- 준 폴더가 있는지 보지 않고 위로 올라가 찾는다. 밖의 없는 폴더는 2다.
- 이 차이 앞부터다.

**F9 [경미, 문서끼리 어긋남] `crates/hbs_rpc/src/said.rs:33-34`. UTF-8이 아닌 제어 줄의 진단에서 16진 앞에 ` · `가 없다(A 40).**
- 문서끼리 다르다. `hbs_rpc.md` 767행은 이 꼴을 적고, 설명서 「hbs engine」과 `hbs_cli.md` 2051행은 구분자가 있는 꼴을 적는다.
- 발췌가 엔진 진단에 붙기 시작한 것은 이 차이다.

**F10 [경미] `crates/hbs_control_mcp/src/main.rs:4`. 조작 서버의 인자 오류가 Rust `Debug` 꼴로 나간다(A 47).**
- `ArgsError`의 사람 글(`expected --ticket <absolute path>`)이 있다. 그런데 `main`이 `Result`를 돌려줘 `Error: Missing`, `Error: NotAbsolute("…")`가 찍힌다.
- 이 차이 밖이다.

**F11 [경미] J85(Rust가 지은 글을 시스템의 글로 싣지 않는다)가 남은 곳.**
- `hbs_files/src/held_path.rs:88`, `:214`의 `io::Error::other("file reader interrupted")`가 `경로를 확인하지 못함 {path}: file reader interrupted`로 실린다.
- `assembly_operate_paths.rs:269-271`의 `system_text`는 어떤 `io::Error`든 `to_string()`으로 낸다(인자에 NUL이 든 경우는 추론).

**F12 [경미] `crates/hbs_engine_client/src/places.rs:52`, `:170-190`. 경로 둘 사이의 낱말이 자리 이름에 묻힌다.**
- 실패 방식: `hbs: <경로 A> and <경로 B> are in different projects`가 AI 조작 글에서 자리 둘만 남아 까닭이 사라진다.
- J94 E-F2가 열어 둔 한계와 같은 뿌리다. 계약 59 §7의 예(쌍점 없는 낱말 하나)보다 넓은 경우다.

**F13 [경미] `crates/hbs_cli/src/engine_control.rs:1299` 대 `:1320`.**
- `Event::Ended(_)` 팔이 먼저 잡아 `Ended(Fault)`의 진단 갈래에 닿지 않는다.
- 그래서 읽기 고장으로 끝난 입력은 stderr에 원인 줄이 없다.

**F14 [경미] `crates/hbs_runs/src/load.rs:116-121`.**
- 기록 폴더 밖이나 폴더 자신인 경로를 두 언어 글 모두에서 영어 `record`로 쓴다.
- 쓰는 곳은 결과 패널과 `list_records`의 `unreadable`이다.

**F15 [경미] `crates/hbs_link/src/words.rs:37-41`.**
- 낱말 없는 차원이 `dimension without a word`로 뭉개진다.
- 그래서 어느 차원인지 보이지 않는다(정직성 2).

**F16 [경미] 시험의 질.**
- `hbs_cli/tests/stage_options/mod.rs:279-291`: 설명서에 낱말 넷이 있는지만 본다. 제품 동작이 깨져도 통과한다.
- 기대 글을 시험 대상의 글 함수로 짓는 시험들이다. 글이 깨지는 변이를 잡지 못한다:
  - `hbstudio/tests/aic_f/same.rs:186-214`
  - `pickers.rs:59-66`
  - `views.rs:185-187`
  - `hbs_link/src/command/process.rs`의 `each_fault_keeps_the_detail_of_base_and_says_it_in_words`
- `hbs_plan/tests/scenario_csv/mod.rs:498`: 계약이 적은 세부 꼴 넷 가운데 `역할.동작 · expected`와 대기의 `wait`에 시험이 없다.
- 심장박동 도움(`Lease`)이 시험 여덟 곳쯤에 복제돼 있다. 시험 스레드가 2.5 s 넘게 멈추면 엔진의 3 s 기한이 먼저 끝난다. J78·J82의 알려진 한계와 같은 쪽이다.

**F17 [경미] `tools/third-party.ps1:66`, `:72-77`.**
- 실패 방식: `third-party\`에 대소문자만 다른 파일(`README.MD`)이 있으면 같은 파일로 보고 넘긴다. 그 뒤 그 이름을 여분으로 지우고 `[third-party] OK` 0으로 끝난다.
- 뒤의 gate는 잡는다. 실행하지 않은 추론이다.

**F18 [경미] `tools/README.md:913-915` 대 `tools/gate.ps1:2597`.**
- 「Both run offline」이라 적었지만 gate의 그 `cargo metadata`에는 `--offline`이 없다.
- 소스가 없는 PC에서 받는지는 실행하지 않은 추론이다.

**F19 [경미] `ops/build-app.cmd:46` 대 `ops/build-app.ps1:122`.**
- 빈 인자(`""`)를 cmd 쪽은 인자 없음으로 보고 짓고, ps1 쪽은 2로 거부한다.

**그 밖.** `unencodable`이 `hbs_cli/src/packs/command/values.rs:29-34`와 `hbs_link/src/command/process.rs:87-92`에 같은 몸으로 둘 있다(중복 구현, 경미).

## 계약의 문제

- **공통과 지시의 어긋남.** 지시 A.1은 `ops\build-app.cmd`의 결과를 대조하라 하고, 공통의 「명령」은 실행할 수 있는 `.cmd`에 그것을 넣지 않았다. 금지 쪽을 따랐다.
- **입력의 끝에서 잘린 줄.**
  - 관찰: 쥔 것 없이 줄 가운데서 입력이 끝나면 엔진은 stderr에 `Engine control: Unavailable (… stdin · EOF before LF …)`를 쓰고 0으로 끝난다.
  - 문서: `hbs_cli.md` 22.5는 잘린 마지막 줄을 `eof`로 치지만, 같은 표가 그 줄에 stderr가 없다고 적는다. 설명서는 이 경우를 말하지 않는다.
- **시작이 거부된 `run.start` 직후의 입력 끝.** 실행 폴더가 생기기 전에 거부된 시작만 있었는데 「쥠」이 남아 2가 될 수 있다(`engine_control.rs:1301`, 추론). 0인지 2인지 정해진 글이 없다.
- **고정한 팩의 문제와 `hbs run`.** check·plan은 1로 세고 run은 줄만 쓰고 0으로 돈다(A 27). 설명서는 run을 말하지 않는다.
- **`--out`을 만들지 못한 끝.** 4로 끝나는데 설명서의 표는 `--out`으로 멈춘 경우의 코드를 적지 않는다(A 17).
- **심장박동을 재는 경계.** 설명서의 「실행이 없어도 2」는 열린 벤치 연결이 있을 때의 일이다. 쥔 것이 없으면 재지 않는다는 것은 `hbs_cli.md`에만 있다(A 39).
- **빌린 MIT 본문.** `seahash`와 `taffy`는 MIT 본문만 빌려 저작권자 줄이 어디에도 실리지 않는다. 정책과 행이 그 사실을 적고 J79가 받아들였다. 소유자가 알 한계로 적는다.
- **`open_example`의 실패 글.** 자리 이름 함수를 지나지 않아, 받은 폴더에 이은 절대 경로를 싣는다(`assembly_operate_act.rs:356-397`, 이 차이 밖). 받은 인자에서 나온 경로라 새 정보는 없지만 §7의 「모든 글」과 다르다.

## 확인하지 못한 것

- **실장비.** `probe`, 벤치 대상의 `safe`, 벤치 실행과 무장, `engine`의 4, 유휴 벤치의 제어 상실(J75).
- **PC 저장소.** `pack test`의 0·1, `pack enable`의 0, 허가가 있는 `permit list`.
- **화면과 실제 에이전트.** A 54~56과 화면 목록. AI 조작의 「글의 자리」와 경로 경계는 코드 읽기까지다. 실제 Claude·Codex·Copilot은 띄우지 않았다.
- **돌리지 않은 것.** `ops\build-app.cmd`, `ops\setup.cmd apply`, gate, 전체 시험.
- **B에서 끝까지 읽지 않은 것.**
  - `hbs_cli/tests/bench_run/interactive/`의 `manual`·`opening`·`protection`·`exchange_faults`·`fx_bench`·`dll_fault` 뒷부분
  - `fx_ask2`·`fx_live`·`fx_simmon`·`fx_start`의 심장박동 밖 줄
  - `tools/README.md` 차이의 나머지, 라이선스 본문 161개의 내용, `layers.json`과의 기계 대조
- **추론으로 남은 것.**
  - 재현하지 않은 지적: F2의 `Receipt` 전달, F4의 이름 바꾸기 막힘, F11의 NUL 인자, F17·F18의 실행 동작
  - 판단하지 못한 경우: 절대 경로 인자의 ADS(`…\x.hbt:s`)와 DOS 장치 이름, 아직 없는 대상의 부모 폴더 바꿔치기(TOCTOU), 사람의 창을 기다리는 동안 쥔 파일에 대한 사람의 저장
- **위임.** B의 차이 읽기는 내가 띄운 에이전트 셋의 보고에 기댔다. 주요 가운데 F1·F2·F3·F5의 자리만 내가 다시 읽었다.

REVIEW BB3-FN e63f52eea2dec2fee5c80bcfa70f404e3369680e verdict=수정 필요
