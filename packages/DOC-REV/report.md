# DOC-REV 보고
- rev: 24 | package: DOC-REV | status: done
- branch: pkg/DOC-REV | commit: 3057e235a5037fdef67d441d3f8b6bc4dee61fe0 | gate: PASS

## 변경 요약
문서만 고쳤다. 코드, 시험, fixture는 건드리지 않았다. 바뀐 파일은 23개이고 모두 범위 안이다. 보호 경로는 허락된 셋만 고쳤다(설계 README, 설계 06, handover).

| 항목 | 고친 곳(파일:줄) | 내용 |
|---|---|---|
| 1 설계 | docs/design/06-script-format.md:262 | 6.7절의 「슬롯 안의 실패」에 한 문장을 더했다: 슬롯 끝까지 미루는 것은 판정 실패뿐이고, 슬롯 줄의 오류는 그 자리에서 슬롯을 끊고 정리로 간다(J192, J194) |
| 1 설계 목차 | docs/design/README.md:67-68, 75, 82-91 | 결정 줄을 더했다: CSV 초안(CSVD·CSVD-G), SUITE-G의 결정 3·6, KEY-G3의 등록 차례, SLOT 줄의 오류, SLOT-G 화면, 리뷰 반영 절(REV-CSV1·ADR 0066, REV-DBG·ADR 0068, REV-CRT, REV-HINT·PKG-HINT-G, R-08·R-09, E) |
| 2 등록부 | docs/architecture/interfaces.md:35, 160-169, 179-187, 198-206, 214-217, 222-235 | 3.8~3.11절 상태 칸에 구현 병합 커밋을 적었다. 새 3.12절에는 CSVD/CSVD-G, PKX, REV-CSV1, ENG-LATE, REV-HINT/PKG-HINT-G, MON-FIX/2, LOAD 계열의 testkit 표면을 넣었다 |
| 3 수 | README.md:91, 309(51→53), README.md:287(Portable ZIP 문장), docs/README.md:92(51→53), code-map/README.md:38 | `.cargo/config.toml` 설명: `[build] jobs` 대신 정적 CRT rustflags를 적고, `-j 2`는 도구가 넘긴다고 적었다 |
| 4 실행 구조 | runtime.md:3, 217, 327 | LB-G를 적었다: `saved_bench_files`가 두 층을 보내고 `bench_local_mismatch`로 거부하며, 「이 PC」 구역(`LocalSection`)은 확정 즉시 쓰고 쓰지 않는 조건이 있다 |
| 4 hbs_sim | hbs_sim.md:1795, 1867 | 30.6절을 바로잡았다: `tests/vectors/`는 없다. 실제로 닿는 자리는 hbs_link 적합성 실행기의 독립 쌍둥이와 `tests/twins`의 `debugger_state_vector_…` 시험이다 |
| 5 옛 시험 이름 | safety-gate.md:228, 247-250, hbs_driver_t32.md:28, hbs_driver_gdb.md:27, hbs_cli.md:2635, handover.md:270·295·297·313·327 | LOAD-7·9가 나눈 새 이름으로 바꿨다 |
| 6 코드 지도 | io.md:762-763, 809, 820, 823, 825-839, 938, 973, 1008, 1073-1081 | `Host::pace`/`unpaced`, `run::run_paced`, `fixtures/stall_tests.rs`, `late_observation_tests.rs`, `pack_commands/shipped.rs`, 시험 모듈 54, testBins(gdb, calc), driver_std `shipped`, gdb·t32의 나뉜 시험, testkit `unread.rs`·`lines.rs`·`! ready`·`DIRECTIVE_READY`·`JOURNAL_READY`·loopback의 later_connections 계열. README.md:60, 248, 278, 280, pure.md:433, app.md:1011·1358·1366·1400·1408·1571·1711·1725·1727·1731에서는 KEY-G1~G3 뒤로 낡은 키 글(`install_keymap`, `CommandKey`, 「부르는 쪽 없음」)을 고쳤다 |
| 7 계약 | hbs_keymap.md:474, 508, 517 | 12.2절에 `hbstudio.editor.convert_line_again`을 더하고 수를 105+3, 자유 98, 편집기 13으로 고쳤다 |
| 7 | hbs_control_mcp.md:132 | 표 밖 목록에 convert_line_again과 keymap 명령 셋을 더했다 |
| 7 | scenario-csv.md:117 | CSVD-G의 완료를 적었다 |
| 7 | hbs_script.md:917 | 24절에 「`unconverted-line`은 이 표 밖이고 reconvert가 짓는다」를 더했다 |
| 7 | hbs_view_source.md:386 | 빠른 수정 제목 표의 종류를 일곱으로 고쳤다 |
| 7 | requirements.md:472-476 | ACC-7.17~7.21을 자동 시험으로 확인으로 바꿨다(병합 커밋과 시험, 7.21의 소유자 몫은 남김) |
| 7 | functional-spec.md:1657 | FS-EDT-15의 「화면 아직 없음」을 고쳤다 |
| 8 이어받기 | handover.md:3, 7, 25, 30, 32, 66-74, 81·85·87, 150-151, 155, 332-355, 358-367, 375 | 기준을 e69884a로 옮겼다. 2.1절에 개선 계획 아홉 줄을 더했다(ONB·TOK·PS1-CATCH, 2단계 N, KEY, 2단계 G·MON-FIX, ENG-LATE·CLEAN-1, REV, SLOT, LOAD, DOC-REV). 2.2절 수는 96, 자동 80, 소유자 확인 필요에 7.22. 3.3절에 E(J123, J161 Q5~Q7)와 A1~A8을 적었다. 3.4절의 닫힌 줄(200 ms, 토큰 자체 시험, 제어 파이프, 부하 시험, VENDOR 흔들림)을 고치고 「개선 계획(IMP) 뒤」 표(열린 줄 19)를 새로 넣었다. 새 4.0 「지금 처음 할 일」을 두고 4.1의 명령을 `e69884a4..main`으로 바꿨다 |
| 9 소유자 확인 | requirements.md:12, 477(ACC-7.22 새 항목), 542-543(대응 표 KEY·IMP 행), handover.md:122-129 | 키, 실행 묶음, CSV 초안, 팩 관리자 이유 줄(J179의 차례 차이 포함), 슬롯 레인·칩·막대·`Event` 겹침, CSV 슬롯 행, A1~A8의 팀 확인, `package-app.cmd`의 실제 cmd 실행 |

## 수용 기준별 근거
위 표가 항목마다의 고친 곳이다. 핵심 gate는 links 단계를 포함해 PASS였다(아래). 문서를 `include_str!`로 읽는 시험(hbs_view_source, hbs_catalog, hbs_plan, hbs_script, hbstudio, hbs_view_problems)도 같은 gate에서 통과했다. 표에는 행을 더하지 않고 글만 고쳤다.

## 설계 결정과 이유
- **ACC-7.22를 새로 두었다.** requirements.md에는 따로 된 「소유자 확인 항목」 절이 없다. 그래서 소유자 확인을 수용 항목 하나(확인 칸 「소유자」, 상태 「소유자 확인 필요」, 단계 「IMP」)로 모으고, 0절과 대응 표에 IMP·KEY 행을 더했다. 번호를 더한 것은 주도 세션이 판정해 주기 바란다.
- **ACC-7.17~7.20도 함께 바꿨다.** 지시는 7.21만 적었지만, 넷 모두 병합 뒤에도 「미확인」이었다. 병합 커밋과 판정을 근거로 자동 시험으로 확인으로 바꿨다.
- **safety-gate.md 247·248행의 칸 대응은 내 읽기다.** 옛 시험 하나가 들던 네 칸을 결함 이름으로 짝지었다: 거부=refused, 무응답·기한=lost(deadline), 늦은 응답=cancelled, 어댑터 종료=disconnected.
- **handover는 기준을 e69884a로 옮겼다.** 문서가 J111 기준이었으므로 이번 물결만이 아니라 IMP 전체(J112~J198)의 끝난 것을 2.1절에 넣었다.
- **지시 밖이지만 함께 고친 낡은 줄이 있다.** 코드 지도의 KEY 관련 낡은 줄(app.md, README, pure.md)과 io.md testkit의 `run_unread_stdout`은 코드와 틀린 지도라 고쳤다.

## gate 출력
```
[gate] PASS (core: inputs, toolchain, paths, format, links, vendor, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것
- **J122는 하지 못했다.** CPU 부하 시험 규칙을 `docs/process/setup.md`로 옮기는 일인데, setup.md가 범위 밖이다. handover 3.4절에 열린 줄로 적었다.
- **pure.md 첫머리의 파일 수와 줄 수는 다시 세지 않았다**(SLOT-C의 지적). handover에 열린 줄로 적었다.
- **`a_long_answer_the_server_does_not_read_ends_with_the_close`는 열림으로 두었다.** VENDOR 때 흔들린 셋 가운데 하나로, 이 시험을 다룬 꾸러미를 찾지 못했다.
- **판정 없이 남은 것이 하나 있다.** CSVD-G의 `draft_summary`가 두 크레이트에 중복이다. handover에 「판정 없음」으로 적었다.
- **LOAD-10과 E-C의 진행은 J196, J161까지만 적었다.** 그 뒤 상태는 보드를 봐야 하는데, 보드는 읽지 않았다.

## 의존성과 lock 변경
없음.

## 리드에게 요청
- ACC-7.22 신설과 ACC-7.17~7.20의 상태 변경을 판정해 주기 바란다.
- setup.md(J122) 옮기기는 setup.md를 범위에 둔 꾸러미가 필요하다.

REPORT DOC-REV 3057e235a5037fdef67d441d3f8b6bc4dee61fe0 gate=PASS
