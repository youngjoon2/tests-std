# FX-DOC2 보고
- rev: 16 | package: FX-DOC2 | status: done
- branch: pkg/FX-DOC2 | commit: c7228be58862b83c0c8cfa2ab6ecf32ae9e2c155 | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

## 변경 요약

문서만 고쳤다. 코드, 시험, fixture 파일(README 밖)은 고치지 않았다. 고친 파일 열여섯은 모두 범위 파일의 `path` 줄이나 `protected` 줄에 있다. gate의 paths 단계가 확인했다.

| 파일 | 바뀐 것 |
|---|---|
| `docs/manual/README.md` | **화면 장**: 새 프로젝트, 계획 재생, 중단점 목록, 시뮬레이션 모니터, 모니터의 고르는 칸과 효과 등급, 연결 없이 안전 상태로와 시작 알림, 벤치 설정 마법사와 벤치 쪽 동작, 문맥 메뉴·되살림·키워드 값 폼, 프로젝트 검사, 레인과 [n줄로 가기], 대화·검토의 자리, 결과 보기(끝, `let`, 사전 점검 거부, 연 기록, `… row`), 실행 패널, 팔레트(81), 단축키, 상태 낱말, 대조표, 문제 해결, 용어 풀이, 지금 판의 한계.<br>**데이터·명령줄 장**: 프로필 축과 `check --bench`, `[var]` 상속과 `--test`, 역할이 대는 레일, `csv-lines`, `on`과 `case`, std 0.7.0 전류 제한, Modbus TCP와 `reg`, 끝과 판정, 약한 표본, 벤치 창, `let`의 원천, 코드 명령의 시뮬레이션, 콘솔 숫자 읽기, 모델 쌍둥이 이름 검사, 사전 점검 거부 어휘, `hbs safe`, 보호와 워치독의 선언, 네 장의 지금의 한계.<br>판 표기는 `main 88b264c`, 2026-11-26 |
| `docs/design/06-script-format.md` | 6.7(D-28), 6.9 오류 목록과 아래 글(D-27), 6.3 단위 표(D-24), 6.11 S3 뒤 문장 |
| `docs/design/14-example.md` | `alive_id` 항목, 207행(상속의 합침 단위), 일어나는 일 4 |
| `docs/design/07-engine.md` | 시뮬레이션 102행(장비 드라이버 프로세스, `host_only` 항목), 명령줄 블록 뒤(여러 `--dut`) |
| `docs/design/03-device-types.md` | 34행 단위의 예 |
| `docs/design/08-debugging.md` | 계획 재생과 기록 걷기의 원천, 키 차례 |
| `docs/design/10-ui.md` | 벤치 설정 흐름, 실행·디버그 패널, 모니터, 검토 자리, 새 프로젝트 |
| `docs/design/16-stages-3-to-7.md` | 문제 패널 행, UC-3.4 흐름 1, UC-5.7, UC-3.2 확인, S5-OD-3, S5-OD-10, 4단계 표 셋, UC-4.1·4.2, 템플릿 묶음 행, 검토 뷰 행 |
| `docs/design/README.md` | ADR 0040·0041의 지금 구현 사실, ADR 0042 항목 |
| `docs/adr/0042-project-scope-of-the-problems-panel.md` | 새 결정 기록. ADR 0032 Q를 닫는다 |
| `docs/adr/README.md` | 0042 행, 0032·0041의 상태 칸 |
| `docs/spec/ux.md` | 1절. 2.1(문제, 벤치 설정 흐름, 첫 실행, 환영, 새 문서, 모니터, 실행·디버그, AI). 2.2 안전 상태로 행. 3절 아이콘 표와 허용되지 않은 팩. 5.1, 7절, 7.1, 8.1 알림 행, 10절 닫은 칸 |
| `fixtures/README.md` | s7·s8·s9 절을 단계 폴더마다 사전 차례로 다시 놓음. 위 제목 셋과 새 절 넷. s9/register, s7/d26, s8/multi_profile, 3단계 conformance·templates 절 고침. 기계 의존 메모 |
| `docs/interfaces/conformance.md` | 3절 L-CONF-PARSER. 5절 Modbus TCP 잘못된 답 둘과 노트. 6절 템플릿 여덟·판 3·`modbus_tcp_supply` 행. 7절 TCP 유닛 1과 MBAP·`reg` |
| `docs/spec/requirements.md`, `glossary.md` | SIM-2(ADR 0041 결정 4). DUT-3과 「프로필 축의 실행」(벤치 실행은 프로필 하나) |

**일을 나눈 법.** 하위 에이전트 넷이 겹치지 않는 몫을 맡았다.
- m1: 설명서의 화면 장
- m2: 설명서의 데이터·명령줄 장
- d: 설계, ADR, ux
- f: fixture 안내, 적합성, 요구, 용어집

지시는 worktree `target\fxdoc2\`의 몫 파일(`common.md`, `m1-screens.md`, `m2-data-cli.md`, `d-design-ux.md`, `f-fixtures-conf.md`)로 주었다. 커밋, 링크 검사, gate는 이 에이전트가 했다.

**절차의 기록.**
- 하위 에이전트 d가 PowerShell `Out-File`로 시험 로그 하나를 worktree의 `target\fxdoc2\`(생성물 자리)에 썼다. 빈 파일이었고, 이 에이전트가 지웠다. 저장소 파일은 모두 편집 도구로 고쳤다.
- d가 ux.md 표의 칸 수를 세려고 펄을 읽기로만 한 번 썼다.
- d는 지시가 허락한 N 차선 크레이트의 시험을 토큰 스크립트로 돌렸다. `hbs_plan`, `hbs_script`, `hbs_catalog`, `hbs_bench`, `hbs_schema`, `hbs_cli` 모두 통과했다. gpui 크레이트는 gate가 돌렸다.
- m1과 m2는 같은 설명서를 장으로 나눠 고쳤다. 고치기 전마다 그 자리를 다시 읽었다.
- 링크 검사에는 python을 띄우지 않았다. 대신 `target\fxdoc2\linkcheck.ps1`(읽기만 하는 PowerShell, GitHub 앵커 꼴)을 썼다.

## 수용 기준별 근거

### 1. 할 일의 목록과 고친 자리

목록은 둘에서 모았다.
- 판정 `FR/judgment.md`에서 "문서 2차"나 "문서 꾸러미"가 적힌 행 전부
- 병합된 FX 꾸러미 보고(`report.md`, `report-r*.md`)의 "계약과 다른 점, 남은 것"과 "리드에게 요청"의 문서 몫

표의 "1차"는 FX-DOC1이 이미 고친 것을 이번에 확인한 것이다. "2부"는 범위 밖이라 아래 「2부 목록」에 있다.

| # | 출처 | 할 일 | 고친 자리 |
|---|---|---|---|
| J1 | 판정 8.1 D-28 | 설계 6.7, 설명서의 프로필 축 | 설계: 06 6.7과 6.11, 07 명령줄 뒤, 14 일어나는 일 4. 설명서: 「명령과 도움말」, 「hbs run」, 「hbs check와 hbs plan」, 「종료 코드」, 「여러 보드를 돌리는 지금의 길」, 「지금의 한계」. requirements DUT-3, glossary |
| J2 | 판정 8.2 문서 꾸러미(GEN-R-9, GEN-V-10) | 설명서 새 장 | 1차. 이번에는 새 장의 「지금의 한계」를 고쳤다(J13) |
| J3 | 판정 9절 문서 꾸러미(FX-UI2 요청 2·3·6, FX-UI1 요청 3) | `hbstudio.md`, 설명서 흐름, quality-rules | `hbstudio.md`는 FX-UI2e가 했다(`LoopRounds`, `LEFT_TO_OTHERS` 지움). 설명서와 quality-rules 93행은 1차 |
| J4 | 판정 9절 FX-MRG 요청 1 | `hbs_record.md`의 아홉 파일 | 이미 고쳐짐(1415행) |
| J5 | 판정 9절 FX-UI2b 요청 2·3 | ux 3 아이콘 표, 설명서 | ux 3 아이콘 행은 1차. 설명서는 「라벨의 아이콘」 |
| J6 | 판정 9절 FX-UI2c 요청 3 | 설명서 결과 이력, 권한 카드, 요약 막대 | 1차 |
| J7 | 판정 9절 FX-GEN-W 행(D-27) | 설계 6.9 `ecu_b` 예시 | 06 6.9 |
| J8 | 판정 9절 FX-MRG3 요청 1 | 설명서 143·1341·3453행 | 1차가 맞췄고 m1·m2가 확인했다 |
| J9 | 판정 9절 FX-UI2d 요청 4 | 설명서 정지 행, 끝 사실, 결과 명령, Ctrl+C | 1차 |
| J10 | 「FX-RES의 요청에 대한 판정」 4 | OD-7.1, 설명서 내보내기와 결과 흐름 | 1차(16장 2084행) |
| J11 | 「FX-ENG3의 요청에 대한 판정」 3 | 설명서 파생 읽기 | 새 절 「타입 파일과 쌍둥이 > 콘솔 숫자 읽기」 |
| J12 | 「FX-AUTH의 요청에 대한 판정」 2·3 | 설명서 작성 편의. ux 7.1 키 표와 5.1 | 설명서: 새 절 「원문 편집기 > 문맥 메뉴」와 「명령 패널 > 키워드 줄의 값 폼」, 「여는 세 가지 길」, 「빈 파일에 테스트와 step 더하기」, 「DUT 벤치 대상 단추」, 「빠른 시작」 사진 설명, 팔레트. ux 5.1, 7.1 |
| J13 | 「FX-DOC1의 요청에 대한 판정」 1 | 지금 판의 한계, 새 장의 지금의 한계, ADR 0040·0041의 "하는 중" | 설명서 「지금 판의 한계」와 네 장의 「지금의 한계」. ADR 본문은 고치지 않았다. 사실은 design README, 16장 S5-OD-3, ADR README의 상태 칸에 적었다 |
| J14 | 「FX-DOC1의 요청에 대한 판정」 2·3 | 설계 6.9, 14장 207행, 7장 102행, 3장 34행 | 06, 14, 07, 03 |
| J15 | 「FX-SIMCMD의 요청에 대한 판정」 (기록) 기계 의존 | fixtures/README와 시험 주석 | README s8/multi_profile의 `lab` 행. 시험 주석은 2부 |
| J16 | 「FX-GEN2의 요청에 대한 판정」 4 | 설계 6.9 `cycle.hbt:10:27`과 `ecu_b`, 14장 207행. 설명서 `[var]` 상속과 `check --test` | 06 6.9, 14. 설명서 「상속(extends)」, 「hbs check와 hbs plan」 |
| J17 | 「FX-LANE의 요청에 대한 판정」 4 | 설명서 레인, 축, [n줄로 가기] | 「단계 보기」, 「다이어그램 보기」, 지금 판의 한계 |
| J18 | 「FX-UI2e의 요청에 대한 판정」 4 | 설명서 `let` 행, `미평가(<끝>)`, 사전 점검 거부 어휘, 연 기록, [n줄로 가기] | 「결과 보기」(기록 행, 기록 걷기, 기록 삭제), 「단계 보기」 |
| J19 | 문서 2차에 더함, FX-MRG5 | `hbs_wire.md` 14절 | 2부 |
| J20 | 「FX-END의 요청에 대한 판정」 4 | 설명서 `중단(<끝>)`과 끝의 줄. 벤치 사건 `expect` 한계 지우기 | 새 소절 「결과 보기 > 다른 끝이 끊은 실행의 결과」, 새 절 「판정 읽는 법 > 실행의 다른 끝」, 「결과 줄」. 「시뮬레이션과 벤치의 시각」의 한계를 지웠다 |
| J21 | 「FX-PRJ의 요청에 대한 판정」 2 | ADR, 설계 16 UC-3.4, ux 2.1 문제 행, 팔레트, 설명서 문제 패널 | ADR 0042, 16장 UC-3.4와 문제 패널 행, ux 2.1. 설명서: 새 절 「문제 패널 > 프로젝트 검사」와 팔레트 |
| J22 | 「FX-CLI5의 요청에 대한 판정」 문서 2차 | `hbs_workspace.md` 「정리하지 않은 것」 | 이미 괄호로 고쳐짐(1744행, FX-CLEAN) |
| J23 | 「FX-MON의 요청에 대한 판정」 1 | ux 3 아이콘 표 행 | ux 3에 「모니터 수동 폼의 효과 등급 줄」 행 |
| J24 | 「FX-ENG5의 요청에 대한 판정」 4 | 설명서 뒤의 끝의 줄, `미평가(<끝>)` | 「실행의 다른 끝」, 「다른 끝이 끊은 실행의 결과」 |
| J25 | 「FX-UI3의 요청에 대한 판정」 3·4 | 가드 등급의 한계(설명서, ux). ux 1·2.1·3절. 설명서 `… row`, `중단(<끝>)`, 뺀 파일, `profile-chain-unresolved`, `가드 <등급>` | ux 1, 2.1, 3. 설명서의 모니터, 결과, 문제 패널, 상속 절. 한계는 조건으로 적었다(아래 "계약과 다른 점" 1) |
| J26 | 「FX-WIZ의 요청에 대한 판정」 4·5 | 설명서 벤치 패널과 마법사. README `s9/bench_wizard` | 「벤치 패널」, 「설정 항목 보기 > 벤치 파일」, 「벤치 설정 마법사」. README 새 절 |
| J27 | 「FX-WIZ의 요청에 대한 판정」 아래 FX-PORT 행 | 설명서 `미평가(포트 상실)`. `REFERENCE_RECORD` 문장 | 설명서 두 절. 코드 주석은 2부 |
| J28 | 「FX-CLEAN의 요청에 대한 판정」 2 | `hbs_cli.md` A8, `hbs_view_results.md`·`hbs_view_run.md`. 설명서 「미평가(이 버전이 모르는 값 stopped)」 | 설명서 다섯 곳. 문제 해결 절은 제목을 바꿔 다시 썼다. 계약은 2부 |
| J29 | 「FX-WIZ2의 요청에 대한 판정」 3 | 설명서 마법사의 고르는 칸 셋, 팔레트 벤치 이유. ux 2.1 벤치 설정 흐름 | 「벤치 설정 마법사 > 단계마다 고르는 것」, 「단추 줄」. ux 2.1 |
| J30 | 「FX-REPLAY의 요청에 대한 판정」 1 | ux 7.1, ux 7절, 설명서 디버그 흐름 | ux 7, 7.1, 10. 설명서: 새 절 「디버그 > 계획 재생」과 「키가 무엇을 걷는지」, 「단추가 켜지는 때」, 단축키 |
| J31 | 「FX-NEWPRJ의 요청에 대한 판정」 3·4 | 설명서 새 프로젝트와 2757행 안내. ux 2.1 환영 쪽 | 새 절 「환영 탭 > 새 프로젝트」, 「DUT 프로필을 고르지 않았다고 나올 때」. ux 2.1, 2.1.1 |
| J32 | 「FX-PROF의 막힘과 요청에 대한 판정」 2 | 설명서 사용법 줄과 「`--dut` 한 번만」. 설계 6.7 | J1과 같다 |
| J33 | 「FX-TWIN의 요청에 대한 판정」 4 | `hbs_sim.md` 5.4 | 2부. 설명서 「읽기의 갈래 case」에는 지금 동작(`not_understood`와 오류 판정)을 적었다 |
| J34 | 「FX-STD7의 요청에 대한 판정」 1·2 | `hbs_bench.md` 5.5, 설명서 지금의 한계 두 줄, 계약의 판, 제한보다 많이 모는 모델 | 새 절 「std 전원의 전류 제한」, 「타입 파일과 쌍둥이 > 지금의 한계」. 계약은 2부 |
| J35 | 「FX-FMT의 검토와 요청에 대한 판정」 회차 1·2 행 | 설명서 시작 알림 다섯 곳. `hbs safe`의 새 줄과 종료 4 | 시작 알림: 「처음 띄우면」, 「통전 기록부」, 문제 해결, 대조표 두 곳. `hbs safe`: 「벤치를 여는 명령 > hbs safe의 줄과 종료 코드」, 종료 코드 표 |
| J36 | 「FX-CONF의 검토와 요청에 대한 판정」 요청 1·2 | README 여섯 항목, `conformance.md` 5·6·7 | README의 s9/register, s9/conformance, templates. conformance.md 3·5·6·7 |
| J37 | 「FX-MEAS의 요청에 대한 판정」 5 | README `s9/measurements` | README 새 절, s8/multi_profile |
| J38 | 지시 목표 5 | README 새 폴더 아홉 | 새 절: s9/bench_wizard, s9/conformance, s9/measurements, s8/multi_profile_variants. 확인하고 맞춘 절: s7/d26(FX-PROF 문장), s9/register(FX-CONF). 이미 맞은 절: s9/new_project, s9/safe, s9/sim_monitor, s9/twin |

보고에만 있고 판정 행이 따로 없는 문서 몫:

| # | 출처 | 할 일 | 상태 |
|---|---|---|---|
| R1 | FX-SIMCMD 요청 1 | `hbs_engine.md`·`hbs_plan.md` 6.2.1의 호스트 문장. README의 `s9/sim_command` | 이미 고쳐짐(FX-END, FX-GEN2. `hbs_plan.md` 803행). README 절도 이미 있었다 |
| R2 | FX-UI2c 요청 2 | `hbs_run_store.md` 소비자 줄 | 이미 고쳐짐(316행) |
| R3 | FX-CLI3 요청 3 | `hbs_runs.md`의 `list_runs` | 이미 고쳐짐(248행) |
| R4 | FX-D26 요청 2 | `hbs_knowledge_mcp.md`의 `protections` | 이미 고쳐짐(45, 52행) |
| R5 | FX-DOC1 보고 "main이 base 뒤로 움직였다" | 설명서 일곱 문장 | 고침 |
| R6 | 판정이 보류한 것: 끝점 id(FX-WIZ2), Space와 프로젝트 단위 중단점(FX-BRK), 카드 행의 레인(FX-LANE), 재생 띠의 프레임(FX-REPLAY) | 설명서 한계 | 「지금 판의 한계」에 "아직 없습니다"로 |
| R7 | 아직 도는 FX-START, FX-MEAS2, FX-LIVE | 설명서 한계(지시 목표 2) | 「지금 판의 한계」, 「멀티 프로필 > 지금의 한계」, 「실행 기록 내보내기」, 「CSV 형식과 명령줄」 |

### 2. 바뀐 문장과 근거

**설명서의 화면 장(m1)**

| 자리 | 바뀐 것 | 근거 |
|---|---|---|
| 「환영 탭」, 「환영 탭 > 새 프로젝트」(새), 「DUT 프로필을 고르지 않았다고 나올 때」 | 단추 넷, 다섯 단계, 고르는 칸, 단계마다의 거부, 여섯 파일, 시작 테스트, 꺼지는 때 | 판정 FX-NEWPRJ 3·4, `hbs_view_dut.md` 38.3.1, `hbs_view_welcome.md` 38.4.1, `hbs_workspace.md` 27.3.2, `hbstudio.md` 49.22.1, `hbs_view_dut/src/new_project.rs` |
| 「디버그」 머리, 「계획 재생」(새), 「키가 무엇을 걷는지」(새), 「단추가 켜지는 때」, 「기록 걷기」의 키 | 걷는 것 셋, 여는 조건, 재생 띠, `계획 · 줄 n`, 낡음, 키 차례 | 판정 FX-REPLAY 1, `hbstudio.md` 「계획 재생」, `hbs_view_run.md` FX-REPLAY, `assembly_stage5.rs` |
| 「디버그 > 중단점 목록」(새), 「중단점 모양」 | 행, 키, 모두 지우기, 꺼질 때. Space 없음. 문서를 닫으면 중단점이 없어짐 | 판정 FX-BRK, FX-UI3 판단 7, `hbs_view_run.md` FX-BRK, `commands_brk.rs` |
| 「모니터와 수동 조작」 머리, 「시뮬레이션 실행의 모니터」(새), 「고르는 칸」·「효과 등급 줄」(새 소절) | 시뮬레이션 모니터와 꺼진 수동 조작. 고르는 칸 일곱. 효과 등급과 `· 가드 <등급>`, 경고 규칙. std는 조건으로(아래 "계약과 다른 점" 1) | 판정 FX-SIMMON 검토, FX-MON 2·3, FX-UI3 3, `hbs_view_monitor.md`의 FX-SIMMON·FX-MON·FX-UI3 절, `hbs_files/src/product.rs` |
| 「처음 띄우면」, 「통전 기록부」, 「앱을 띄우자 통전 가능성 남음 알림이 뜰 때」, 대조표 두 곳 | 시작 알림 글. 옛 「벤치를 연결해 안전 상태로 보내거나…」를 지금 글로 | 판정 FX-SAFE, FX-FMT 아래 회차 1·2 행, `assembly_bench.rs` |
| 「벤치 패널 > 연결 없이 안전 상태로」(새), 「안전 상태로 단추」, 「안전 상태로와 연결 닫기」, 「안전 상태로가 듣지 않을 때」 | 보내는 길, 보낼 수 없는 이유, 답의 상태, 채널 행, 실장비 미검증 | 판정 FX-SAFE와 FX-SAFE 검토, `hbstudio.md` 「연결 없이 안전 상태로」, `hbs_view_bench.md` FX-SAFE, `hbs_station/src/recovery.rs` |
| 「단추 줄」, 「장비 트리」, 「사전 점검과 연결의 차례」, 「설정 항목 보기 > 벤치 파일」, 「벤치 설정 마법사」, 「단계마다 고르는 것」(옛 「차례마다 알아 둘 것」) | [탐색]·[신원 확인]·[연결]. 신원·탐색·주소·답 행. 이어 가기. 고르는 칸 셋과 거부표. TCP 직접 입력, `identify = "none"`, `ep1.3` 거부. 꺼진 이유가 한 함수에서 옴 | 판정 FX-WIZ 4·5, FX-WIZ2 3, `hbs_view_bench.md`의 FX-WIZ·FX-WIZ2 절, `setup.rs`, `assembly_bench.rs` |
| 「원문 편집기 > 문맥 메뉴」(새), 「여는 세 가지 길」, 「빈 파일에…」 8번, 상태 표시줄 단추, 「빠른 시작」, 「명령 패널 > 키워드 줄의 값 폼」(새), 인자 폼 | 문맥 메뉴와 Shift+F10·메뉴 키, 캐럿 이동, ` · 되살림`과 되살리지 않은 알림, 키워드 값 폼, 인자 폼의 음수 규칙 | 판정 FX-AUTH 2, FX-DOC1 6a, `hbs_view_source.md` 「원문의 문맥 메뉴」, `hbs_shell.md` 「선택 단추의 되살림」, `hbs_view_command.md` 4.1, `hbs_plan/src/form/keyword.rs` |
| 「문제 패널」, 「프로젝트 검사」(새) | 범위 단추, 머리 줄, 신선도, 뺀 파일, 상한, 꺼질 때, Zed와 다른 점, `profile-chain-unresolved`, ` · DUT 프로필 {이름}` | 판정 FX-PRJ, FX-UI3 4, FX-GEN-W2 4, `hbs_view_problems.md` 1.1·1.1.1 |
| 「단계 보기」, 「다이어그램 보기」 | 창 레인, 축, [n줄로 가기]가 원문 보기로 바꿈 | 판정 FX-LANE 4, FX-UI2e 4, `hbs_view_steps.md` 3.1·5.1, `hbs_view_diagram.md` 2.1 |
| 「화면 둘러보기」, 「대화 패널 열기」, 「문서 붙이기」, 「검토 열기」 | 검토는 가운데 탭, 대화는 보조 영역, 옛 자리, 기록 높이, step 범위와 열지 않은 파일의 첨부 | 판정 FX-AI 1·2, `hbstudio.md` FX-AI·FX-UI3 절, `assembly_register.rs` |
| 「결과 보기」의 기록 행, 「다른 끝이 끊은 실행의 결과」(새), 기록 걷기, 기록 삭제, 실행 기록 내보내기, 문제 해결 절(옛 제목 「판정 줄에 「미평가(이 버전이 모르는 값 stopped)」가 보일 때」 → 「판정 줄에 「미평가(정지)」나 「미평가(안전 상태로)」가 보일 때」) | `미평가(<끝>)`, `중단(<끝>)`, 끝의 줄, 뒤의 끝, `미평가(포트 상실)`, `let` 행, 사전 점검 거부 행. 연 기록도 지우고 닫음. `Previous failure row`. `csv-lines` 한 줄과 한계 | 판정 FX-UI2e 3·4, FX-END 2·4, FX-ENG5 2·4, FX-CLEAN 2, FX-PORT 행, `hbs_view_results.md`의 FX-UI2e·FX-UI3 절, `hbs_runs/src/words.rs` |
| 「실행하기」의 패널 표와 「실행이 끝난 뒤」 | 판정 요약의 끝 이유. 끝 사실과 `END_FACTS_MAX` 8, 「외 n건 · 결과에 있음」. 중단점 목록 행, 재생 띠 행. 모든 층의 절차 파일 | `hbs_view_run/src/end_facts.rs`, `hbs_view_run.md`, 판정 FX-GEN2 3 |
| 「명령을 치지 않고 쓰기」의 메모표 | `개발 중` 팩의 코드 명령이 켜짐 | 판정 FX-DOC1 6d, FX-GEN-W2 보고 |
| 「명령 팔레트」 | 명령 수 74 → 81. 「파일: 새 테스트」, 「프로젝트: 새 프로젝트」, 「문제: 프로젝트 검사」, 중단점 넷. 꺼진 이유 넷 | `assembly_commands.rs`의 `command_titles`, `tests/scenario/commands.rs` |
| 「단축키」 | 재생, Shift+F5, 중단점 목록 키, Shift+F10·메뉴 키, 마법사, 기록부 행 | ux 7.1, `assembly_stage5.rs`, FX-AUTH report-r1 |
| 「상태 낱말」의 「라벨의 아이콘」, 판정표, 이유표 | 실행·모니터 머리·효과 등급·탐색·신원·답 행의 아이콘. `중단(이유)`, `미평가(이유)`, 끝 낱말. 새 낱말은 없다 | ux 3절 |
| 「화면 글 대조표」 | 새 흐름의 화면 글을 더하고 마법사의 옛 줄을 지움 | 각 꾸러미 보고의 새 화면 라벨, 코드의 짝 |
| 「용어 풀이」 | 계획 재생, 끝, 되살림, 문맥 메뉴, 새 프로젝트, 시작 테스트, 연결 없이 안전 상태로, 창 레인, 프로젝트 검사, 효과 등급 | 위 흐름 |
| 「다른 언어가 섞여 보이는 곳」 | 목록 프로필 이유의 영어 문장을 지움. 이제 두 언어다 | FX-CLEAN, `hbs_plan.md` 4.10의 27 |
| 「지금 판의 한계」 | **지움**: 선택 되살림, 정지가 아닌 끝, stopped, 연 기록이 빠짐, 음수, 보조 영역이 빔, 모니터의 시뮬레이션 불가, 중단점 목록 없음.<br>**더함**: 실행 설정의 파일 여럿·실제 속도·이미지·프로필 여럿, 실시간 들여다보기, Space, 프로젝트 단위 중단점, 카드 행 레인, 재생 띠의 프레임, 결과 화면의 줄 단위 CSV, 끝점 id, watch를 닫는 중의 끝, 연결 없는 안전 도달 미검증, 열지 않은 파일의 수락 | 판정의 각 행, FX-DOC1 보고, 지시 목표 2 |
| 머리 1·3·80행 | `main 88b264c`, 2026-11-26 | 이 꾸러미의 기점 |

**설명서의 데이터·명령줄 장(m2)**

| 자리 | 바뀐 것 | 근거 |
|---|---|---|
| 「명령과 도움말」, 「hbs run」, 「사용법 오류」, 「표준 오류의 줄」, 「hbs check와 hbs plan」, 「종료 코드」 | 사용법 줄(`main.rs`). `--dut` 여러 번과 `<out>\<이름>`, 벤치는 하나, 차례 줄. `check --bench`(보는 것, 보지 않는 것, 진단 철자 다섯). 종료 4·2·1·0·3 | 판정 FX-PROF 2·3a~c, D-28, `hbs_cli.md` 20.3.1·20.5.2·20.5.3·20.7.1, `main.rs`, `profiles.rs`, `bench_check.rs`, `tests/fx_prof` |
| 「멀티 프로필 > 여러 보드를 돌리는 지금의 길」, 「지금의 한계」 | 다시 씀(폴더, 차례 줄, 요약 행, 벤치 하나). 낡은 줄 여덟을 지움. 화면의 프로필 여럿은 아직 없음(FX-START) | 같음 |
| 「상속(extends)」, 「hbs check와 hbs plan」 | `[var]` 키 단위, `features-dropped`, `profile-chain-unresolved`, `--test`·`--tag`. 먼 층과 import 절차의 실행(낡은 「쓸 수 없음… 종료 2」 셋을 지움). 벤치 파일의 남은 프로필 이름. 목록 프로필 값 진단의 이름 | D-27, D-20, D-22, 판정 FX-GEN2 4, `hbs_bench.md` 17, `hbs_cli.md` 20.4 A10·20.5.1 |
| 「역할이 대는 레일」(새), 역할 키 `feeds`, 「공통과 차이」 | 뜻, 필드, 자리, 완성, 예 | `hbs_bench.md` 18·18.1, FX-MEAS 보고, `fixtures/s8/multi_profile` |
| 「hbs export」, 「CSV 형식과 명령줄」 | 형식 셋. 줄 단위 CSV의 32열과 경계, 빈 칸, 예(`LINES_RAILS`). 사용법은 아직 `junit|csv`. 한계 셋 | `hbs_record.md` 「줄 단위 내보내기 판 1」, `hbs_cli.md` FX-MEAS 절, `EXPORT_USAGE`, 판정 FX-MEAS 1·2·4·6 |
| 「보낸 것에 답하는 규칙」(새), 「읽기의 갈래 case」(새) | `on`의 인자·효과·조건, 계획이 먼저 봄. `case`, 값 없는 갈래, `not_understood`와 오류 판정 | `hbs_bench.md` 5.5, `hbs_sim.md` 5.6·6.5, `hbs_catalog.md` 16.6.1, `hbs_plan.md` 6.2.2.1, 판정 FX-TWIN 4 |
| 「std 전원의 전류 제한」(새), 「타입 파일과 쌍둥이 > 지금의 한계」 | 표, 트립, `Unsettled`. 한계 두 줄을 지금 사실로 | `hbs_catalog.md` 17.6, `hbs_sim.md` 5.6, 판정 FX-STD7 1·2 |
| 「기술 파일의 Modbus TCP와 레지스터」(새), 「pack.toml」, 「확인하는 법」 | MBAP, unit, 트랜잭션, 예외 답, `reg`, 정수 레지스터, 적합성 노트, `modbus_tcp_supply` 템플릿(미검증), 실장비 미검증 | `hbs_bench.md` 32.3.1·32.3.1.1·32.5.1, FX-CONF 보고, `templates/` |
| 판정 표, 「사람의 정지」, 「실행의 다른 끝」(새), 「이유 낱말」, 「판정과 종료 코드」, 「결과 줄」 | 열 끝의 낱말과 철자, not_run, `중단(<끝>)`, 끊긴 줄의 `미평가(<끝>)`, run_end 줄, 뒤의 끝과 정리 실패, 종료 2 | `hbs_cli.md` 7.1·7.6~7.8.1, `hbs_record.md`의 끝 절들, `output.rs`, 판정 FX-ENG2 1, FX-ENG4 1, FX-END 3·4, FX-ENG5 4, FX-PORT 행 |
| 「약한 표본」 | 사건 `expect`와 `never`를 나눔. 1차의 「약한 맞는 항목 하나로 판정 불가」를 지움 | 판정 FX-ENG2 7, `hbs_engine.md` E8, 16.4 |
| 「시뮬레이션과 벤치의 시각」 | 보낸 뒤의 항목이 증거다, 앞당김, 사건이 창을 끝낸다. 옛 한계는 실장비 미검증 주의로 | `hbs_engine.md` 5.3.1·5.3.2·16.4, `hbs_cli.md` 「벤치 호스트의 대기」, 판정 FX-ENG2 4·5, FX-BENCH 3 |
| 판정 읽는 법의 `let`, 「코드 명령」 | `let`의 세 원천, `let p = call …` 예 | `hbs_record.md` 「let의 원천」, 판정 FX-ENG2 3 |
| 「허용」, 「코드 명령」, 노드 오류 표, 「프로젝트 팩 > 지금의 한계」 | `host_only`의 허락·argv·콜백·가상 시계·실제 시간 한도. 그 밖은 `cannot-simulate`. 호스트 하나. `개발 중` | D-8, 판정 FX-ENG3 1, FX-DOC1 6d, `hbs_cli.md` 두 절, `host.rs` |
| 「콘솔 숫자 읽기」(새) | 패턴 문법, 못 읽은 응답의 원문과 출처, `pattern-invalid` | `hbs_catalog.md` 16.4.1, `hbs_engine.md` 3.1, `hbs_record.md` 5.2 |
| 「잘못을 찾는 곳」, 「hbs check와 hbs plan」, 「시뮬레이션 모델 > 지금의 한계」 | `model-name-unknown` | `hbs_plan.md` 6.2.2, `hbs_cli.md` 20.5의 2, `check.rs` |
| 「표준 오류의 줄」, 「시뮬레이션할 수 있는지」 | 사전 점검 거부의 낱말과 철자 | 판정 FX-END 1, FX-CLI5 4, `load_text.rs`의 `PREFLIGHT_WORDS`·`refusal_spelling_in` |
| 「벤치를 여는 명령 > hbs safe의 줄과 종료 코드」, 종료 코드 표 | `… · 안전 미확인 · <까닭>`, 종료 0/4/2, 실장비 미검증 | 판정 FX-FMT 아래 회차 2 행, `hbs_cli.md` 단독 명령, `bench/recovery.rs` |
| 「보호와 워치독의 선언」(새) | `protects`, `armed`. 선언이 없는 같은 이름은 보통 그룹. software_only | `hbs_catalog.md` 16.5.1, `hbs_engine.md` 17.15.1, 판정 FX-D26 계약의 문제 2 |
| 「단위」 | 「모호하다」 글을 지금 글로. D-24 보류 둘은 한계에 | `forms.rs`, `message.rs` |

**설계·ADR·ux(d)**

| 자리 | 바뀐 것 | 근거 |
|---|---|---|
| 06 6.7 | 「실행 한 번에는 프로필이 하나뿐」을 프로필 축으로. 「(각각 무장)」을 지움. 벤치 실행은 프로필 하나 | D-28, 판정 FX-PROF 3b·3c, `hbs_cli.md` 20.3.1·20.7.1 |
| 06 6.11 | `--dut` 두 번 문장을 더함. 코드 블록의 주석은 fixture `s3_cycle.hbt`와 바이트가 같아야 해서 그대로 두었다. D-28 아래에서도 참이다 | `hbs_script`의 `s2_files` 시험 |
| 06 6.9 | `cycle.hbt:10:27 … dut-value-missing` 두 줄을 지움. 목록은 `boot.messages`의 아홉 줄과 같다. `ecu_b`가 `[var]` 키 합침으로 `alive_id`를 물려받는다는 문단을 더함 | FX-GEN2(`41d7459d`), D-27, `hbs_bench.md` 17, `hbs_plan.md` 4.10의 4·26 |
| 06 6.3 | D-24 차원 일곱의 행 | `hbs_schema.md` 4.5·4.6 |
| 14 202·207행, 일어나는 일 4 | 합침 단위를 표마다 적음(`[var]`은 키 단위, image·identify는 통째로). `features-dropped`. 벤치는 프로필 하나. TOML 블록은 fixture와 같아 그대로 | D-27, `hbs_bench.md` 17, `fixtures/s2/example/duts/ecu_b.dut.toml`, D-28 |
| 07 102행과 명령줄 뒤 | 장비 드라이버(어댑터) 프로세스로 좁힘. `host_only` 항목. 여러 `--dut` | ADR 0041 결정 4, 판정 FX-DOC1 4, `hbs_cli.md` 「시뮬레이션 실행의 `host_only` 코드 명령」·20.3.1 |
| 03 34행 | 예 `Pa` → `kPa`. 제품 기준 단위 일곱, 모호한 기호 | D-24, `hbs_schema.md` 4.5·4.6, `hbs_catalog.md` 16.7 |
| 16 문제 패널 행, UC-3.4 흐름 1 | 요청으로 도는 검사, 범위 단추, 신선도, 뺀 파일, ADR 0042 | FX-PRJ 지시 판단 1~5, 판정 FX-PRJ 1~3, `hbs_view_problems.md` 1.1 |
| 16 UC-5.7 | 모니터 머리, 고르는 칸, 효과 등급과 가드 등급, 시뮬레이션 실행의 값과 꺼진 수동 조작 | `hbs_view_monitor.md`, 판정 FX-MON 2·3 |
| 16의 그 밖 자리: UC-3.2 확인, S5-OD-3, S5-OD-10, 4단계 표 셋, UC-4.1·4.2, 템플릿 묶음 행, 검토 뷰 행 | FX-REPLAY의 키 차례. FX-ENG3·FX-SIMCMD·FX-CLI5. FX-SIMMON. 기대 신원·고르는 칸·새 프로젝트·Ctrl+Shift+F12. 템플릿 여덟과 판 3. 검토는 가운데 탭 | 각 꾸러미 보고, 판정 FX-REPLAY, FX-AI 1, FX-CONF |
| design README | ADR 0040·0041의 지금 구현 사실, ADR 0042 | git log, 판정 |
| 08, 10 | 재생과 기록 걷기의 원천, 키 차례 / 벤치 설정, 실행·디버그 패널, 모니터, 검토 자리, 새 프로젝트 | 판정 FX-REPLAY 2, FX-AI 1, 각 보고 |
| ADR 0042, ADR README | ADR 0042의 결정 여덟: 요청으로 돎, 같은 검사, 범위와 시점, 상한, 한 번에 한 범위, 선언으로 빼기, 팔레트 가용성, 새 낱말 없음. ADR README: 0032 상태 칸에 「Q는 0042가 닫음」, 0041 상태 칸 | FX-PRJ 지시 판단 1~5, 보고 결정 5·6·8, 판정 FX-PRJ 1~3과 「한 번에 한 범위」, FX-UI3 보고 |
| ux 1 | 그림의 보조 칸에서 「검토」를 빼고 가운데 칸에 「환영, 변경 검토」를 둠. 옛 자리 둘, 대화 기록 높이. 그림 너비 69는 그대로 | 판정 FX-AI 1·2, FX-UI3 보고 4·5 |
| ux 2.1 | 문제 행, 벤치 설정 흐름 행, 첫 실행·환영 행, 새 문서 행(`파일: 새 테스트`), 모니터·실행·디버그·AI 행 | FX-PRJ 요청 2, FX-UI3 4, 판정 FX-WIZ2 3, FX-NEWPRJ 4, `hbstudio.md` 49.11.2 |
| ux 2.2, 3, 5.1, 7, 7.1, 8.1, 10 | 연결 없이 안전 상태로. 효과 등급 줄 행과 허용되지 않은 팩. 문맥 메뉴 「구조 편집」. `계획 재생 · 계획`과 `계획 · 줄 n`. `Shift-F10 / Menu` 행과 세션 밖 키. OS 알림은 없음(미룸). 닫은 칸 | `hbstudio.md` FX-SAFE, FX-MON 요청 1, FX-AUTH 요청 3, 판정 FX-REPLAY, ADR 0039 결정 2 |

**fixture 안내·적합성·요구(f)**

| 자리 | 바뀐 것 | 근거 |
|---|---|---|
| README 차례 | s7: d26, ends, paths, ports, stop. s8: multi_profile, multi_profile_variants, procedure_layers. s9: bench_wizard, conformance, measurements, new_project, register, safe, sim_command, sim_monitor, twin.<br>위 제목 셋: `## 7단계 (`fixtures/s7/`)`, `## 수정 꾸러미의 폴더 (`fixtures/s8/`)`, `## 수정 꾸러미의 폴더 (`fixtures/s9/`)`.<br>옛 `###` 제목 글자는 그대로라 앵커가 바뀌지 않는다 | 지시 목표 5 |
| s9/conformance(새) | `peer.cases`와 대화록 여섯, 읽는 시험. `template.digests`가 지워졌다는 것 | FX-CONF report·report-r1, 폴더 Glob, `hbs_link`의 `tests/conformance_peer`와 `conformance_process` |
| s9/bench_wizard(새) | 두 파일, `schema = 1`, 읽는 시험 | FX-WIZ, FX-WIZ2, `hbs_view_bench`의 `tests/setup/mod.rs` |
| s9/measurements(새), s8/multi_profile | 새 절: `rails.hbt`, `rails.run.jsonl`(판 3, 가짜 `input_digest`), 읽는 시험.<br>s8/multi_profile: `all_boards.hbt`의 레일 참조와 `var.rail_floor` 삭제, 읽는 시험 목록, `lab` 행의 기계 의존 | FX-MEAS 보고, 판정 FX-SIMCMD (기록) 기계 의존 |
| s8/multi_profile_variants(새) | nova_c, 고친 common.hbt | FX-GEN, 폴더 |
| s9/register | `formats.cases` 판 2, `integers.cases`, `[sim]`, `pack.digest` | FX-CONF report-r1 |
| s7/d26 | FX-PROF의 `check --bench`가 읽는 것 | `hbs_cli`의 `tests/fx_prof/bench.rs` |
| 3단계 conformance·templates | 「네 팩」에 지금은 여덟이라고 붙임. `s3/digests/conformance.txt`를 읽는 시험이 지금 없음(Grep). 여덟 팩과 `templates.digests` 판 3(파일 27, 팩 8) | FX-CONF report, Grep |
| conformance.md 3·5·6·7 | `RegisterLayout::consistent` 공유. `another_transaction`·`exception`과 노트(두 언어), `malformed`. 템플릿 여덟, 판 3, `modbus_tcp_supply` 행. `device.open.unit = "1"`과 그 한계. MBAP와 `reg`는 상대 자신의 계산 | `hbs_link.md` 99~115행, `hbs_link/src/conformance/runner/calls.rs`, `hbs_driver_std/src/register.rs`, 판정 FX-CONF |
| requirements SIM-2, DUT-3, glossary 「프로필 축의 실행」 | ADR 0041 결정 4의 읽기. 벤치 실행은 프로필 하나 | 판정 FX-DOC1 4, FX-PROF 3c, `hbs_cli.md` 20.3.1 |

### 3. 핵심 gate

PASS다(아래 "gate 출력").
- 바뀐 마크다운 열여섯 파일의 상대 링크와 앵커가 모두 풀린다(`linkcheck.ps1`: `0 problem(s)`).
- 다른 문서에서 설명서의 앵커를 가리키는 링크(`manual/README.md#`)는 없다.
- 바꾼 제목은 둘이고, 그것을 가리키던 링크는 없었다.
  - 「차례마다 알아 둘 것」 → 「단계마다 고르는 것」
  - 「판정 줄에 「미평가(이 버전이 모르는 값 stopped)」가 보일 때」 → 「판정 줄에 「미평가(정지)」나 「미평가(안전 상태로)」가 보일 때」
- 이름 훑기와 사용자 경로 훑기는 gate의 scans가 통과했다.

## 설계 결정과 이유

1. **몫을 파일과 장으로 나눔.** 할 일이 판정 38행과 꾸러미 보고 50여 개에 걸쳐 있었다. 그래서 하위 에이전트 넷에게 겹치지 않는 파일을 맡겼다. 설명서는 장으로 나눴고, 같은 설명서를 고친 둘은 고치기 전마다 그 자리를 다시 읽었다.
2. **가드 등급의 한계는 조건으로 적음.**
   - 판정 「FX-UI3의 요청에 대한 판정」 3은 "설치 목록이 없어 가드 등급이 거의 모든 std 동사에 붙는다"를 전제로 한다.
   - 코드는 다르다. `hbs_files::load`의 `product_state`는 제품 자리의 std가 `PRODUCT_PACK_TABLE`의 0.7.0 다이제스트와 맞으면 `Product`를 준다. 시험은 `hbs_files/tests/product_check::the_repository_s_std_pack_is_product`다.
   - 그래서 설명서·ux·16장에는 조건으로 적었다: "std 팩이 `제품 자리(미검증)`인 동안에는 std 비전력 동사에도 `· 가드 energize`가 붙는다". 사실만 쓴다는 판단 1을 따랐다.
3. **ADR 0040·0041은 고치지 않음.** 바뀐 사실은 design README, 16장 S5-OD-3, ADR README의 상태 칸에 적었다.
4. **06·14의 코드 블록은 그대로.** 시험(`s2_files`, `example`, `ecu_a_model`)이 이 블록을 fixture와 바이트로 대조한다. 6.11 블록의 주석 「실행 한 번에는 프로필이 하나다」는 D-28 아래에서도 참이다. 실행 하나는 프로필 하나다.
5. **fixture 안내의 s8·s9 제목.** 설계에는 8단계·9단계가 없다. 그래서 「수정 꾸러미의 폴더」로 불렀다. 옛 `###` 제목은 글자를 그대로 두어 앵커가 바뀌지 않는다.
6. **아직 없는 동작.** FX-START, FX-MEAS2, FX-LIVE의 동작과 판정이 보류한 것은 「지금 판의 한계」와 장의 「지금의 한계」에 "아직 없습니다"로 적었다(지시 목표 2).
7. **사진.** 찍지 않았다. 사진 자리와 순서표는 그대로다. 사진과 글이 어긋나는 곳은 사진 설명에 적었고, 아래 "소유자 확인 필요"에 모았다.

## gate 출력

```
[gate] START scans
[gate] Scans: 3074 files (3062 text, 12 binary and not read, 0 unreadable); 14 banned terms; 133 wire field names and 286 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 0 time(s)
[gate] Subset marker NotSupportedYet found 0 time(s), 0 outside [] (refused at stage end)
[gate] Proof pack demo: 818 text file(s) read in [crates/*/src/**, packs/**, fixtures/s2/packs/std/**, templates/**, conformance/**] outside [crates/*/src/fixtures/**]; 41 name(s) in test code allowed, 0 line(s) refused
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files []; crate entries [hbstudio]; readers of changed files [hbs_bench (docs/design/14-example.md), hbs_catalog (docs/design/06-script-format.md), hbs_plan (docs/design/06-script-format.md), hbs_schema (docs/spec/ux.md), hbs_script (docs/design/06-script-format.md, docs/design/14-example.md), hbs_shell (docs/spec/ux.md), hbs_ui (docs/spec/ux.md), hbs_view_diagram (docs/spec/ux.md), hbs_view_explorer (docs/spec/ux.md), hbs_view_problems (docs/spec/ux.md), hbs_view_settings (docs/spec/ux.md), hbs_view_source (docs/design/06-script-format.md, docs/spec/ux.md), hbs_workspace (docs/spec/ux.md), hbstudio (docs/design/14-example.md, docs/spec/ux.md)]; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 16 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 2640 file(s) from 75 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 450 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

gate는 커밋 바로 전의 작업 트리에서 돌았다. 커밋한 바이트와 같다. paths 단계는 `16 changed path(s) authorized`였다. 로그 전체는 `D:\hbstudio-wt\g2\target\fxdoc2\gate1.log`(UTF-16)다.

## 계약과 다른 점, 남은 것

### 계약·판정과 코드가 어긋나 보이는 곳

1. **판정 「FX-UI3의 요청에 대한 판정」 3의 전제.** 위 설계 결정 2와 같다. `crates/hbs_catalog/src/pack.rs` 32~33행의 주석 「the install list does not exist yet」도 낡았다.
2. **`hbstudio.md` 857행의 상태 표시줄 단추.**
   - 이 행은 연결 없는 길로 "상태 표시줄의 [안전 상태로]"를 든다.
   - 셸은 그 단추를 연결이나 확인하지 못한 지난 연결이 있을 때만 그린다(`hbs_shell/src/shell.rs` 1124행 `connected_bench`, `assembly_bench.rs`의 `publish_bench_status`).
   - 그래서 연결이 전혀 없으면 길은 셋이다: Ctrl+Shift+F12, 시작 확인 창, 벤치 패널. 설명서는 「(보일 때)」로 적었다.
   - 판정 「FX-SAFE의 요청에 대한 판정」의 소유자 확인 항목 "연결 없이 켜진 상태 표시줄 [안전 상태로]"와도 맞춰 볼 일이다.
3. **`hbs_link.md`의 예외 답(경미).** 문서는 "요청의 기능 코드 + 0x80"이라 적고, 코드(`wrong_answer`)는 붙잡은 답의 기능 바이트에서 짓는다. 정상 답이면 같은 값이다. conformance.md는 `hbs_link.md`의 글을 따랐다.
4. **`templates/`의 두 폴더.** `python_relay`(코드 팩)와 `welcome`(프로젝트)은 conformance.md와 fixture 안내 어디에도 설명이 없다. 그래서 conformance.md 6절은 "기술 파일 템플릿 여덟 팩"으로 한정해 적었다.

### 2부 목록 (범위 밖이라 고치지 않음)

계약 문서 `docs/interfaces/`:

| 파일·자리 | 고칠 내용 | 근거 |
|---|---|---|
| `hbs_cli.md` 20.4 A8 행(1123행) | 「`Listed::NotLoaded { name, reason: <영어 이유> }`와 두 언어의 이유로」를 "`reason`이 두 언어 이유다"로 | 판정 FX-CLEAN 2 |
| `hbs_view_results.md`, `hbs_view_run.md` | 판정 줄의 `미평가(<끝>)`(FX-CLEAN)와 시험 `fx_clean`을 적는다. `hbs_view_results.md` 137행 「하지 않은 것」 뒤에 FX-CLEAN이 했다는 사실을 적는다 | 판정 FX-CLEAN 2 |
| `hbs_wire.md` 14절 440·444행 | 「`PROTOCOL`, `RECORD_VERSION`, 판 줄은 오르지 않는다」(2단계 규칙). 기록 판은 FX-STOP이 2로, FX-GEN2가 3으로 올렸다 | 판정 FX-MRG5 행 |
| `hbs_bench.md` 5.5 「효과 목록 안의 자리」(320행) | 「계획의 모델 점검은 이 갈래를 보지 않는다 … 주도 세션에 요청했다」를 「계획이 `on`을 본다(`hbs_plan.md` 6.2.2.1)」로 | 판정 FX-STD7 1 |
| `hbs_cli.md` 2131행, `hbs_engine.md` 1493행 | 「제품 std 0.6.0」의 판. 선언은 0.7.0에도 그대로다 | 판정 FX-STD7 1 |
| `hbs_sim.md` 5.4(328행) | 「그런 답을 받은 엔진은 필드가 없다고 기록한다」를 지금 동작으로: 호스트(`hbs_link::reply::invoked`)가 결과 모름(`not_understood`, 받은 원문)으로 적고, 엔진은 오류로 판정한다 | 판정 FX-TWIN 4 |
| `hbs_sim.md` 579행 근처 표 | 「std supply의 전류 제한 … 범위 밖이었고 주도 세션에 요청했다」. std 0.7.0으로 닫혔다 | FX-STD7 |
| `hbs_cli.md` 7.7 끝 단락 | 「사전 점검 거부의 고정 어휘: 고치지 못했다」. FX-CLI5가 고쳤다(`load_text.rs`의 `PREFLIGHT_WORDS`) | 판정 FX-END 1 |
| `hbs_plan.md` 4.13.3(658·661~663행), 1005행 | `cycle.hbt` 행의 「10행 … `dut-value-missing`(데이터 `Profile { ecu_b }`)」, 「6.9절의 열 줄」, `binding::values`의 「`cycle.hbt`의 `ecu_b`」. D-27 뒤에는 그 진단이 없다(설계 6.9는 이번에 고쳤다) | D-27, FX-GEN2 |
| `hbs_script.md` 1098·1100행 | `dut-value-missing` / `cycle.hbt` 10번 줄. 「`dut-value-missing`이 나려면 … `ecu_b`에 없어야 한다」 | 같음 |
| `hbs_bench.md` 30·927·713행 | `alive_id`가 `cycle.hbt`의 `dut-value-missing` 전제라는 글. 713행 끝 「설계 6.9의 `ecu_b` 예시와 14장 207행은 문서 꾸러미가 고친다」는 이제 고쳤다 | 같음 |
| `hbs_cli.md` 383행 | 「설계 6.9절의 줄(`cycle.hbt`의 `dut-value-missing` …)이 그 꼴」 | 같음 |
| `hbs_workspace.md` 1403행, `hbs_view_problems.md` 5행 | 「결정 기록(ADR)은 문서 꾸러미가 쓴다」를 ADR 0042로. 범위 `열린 문서`의 근거 「(ADR 0032 Q)」 곁에 ADR 0042 | 판정 FX-PRJ 2 |
| `hbs_cli.md` 1994행 `CodePackUnsupported` | 「3단계 적합성은 기술 파일 드라이버만 지원」이 지금 판에 맞는지 확인할 일. FX-DOC1 보고가 적은 어긋남이고 이 꾸러미는 확인하지 않았다 | FX-DOC1 보고 |

설계(이 꾸러미의 보호 목록 밖):

| 파일·자리 | 고칠 내용 | 근거 |
|---|---|---|
| `docs/design/04-packs.md` 93행 | 「시뮬레이션 세션은 팩 프로세스를 띄우지 않고」를 ADR 0041 결정 4의 읽기(장비 드라이버 프로세스)로. 7장은 이번에 고쳤다 | 판정 FX-DOC1 4 |

코드와 시험의 주석(범위 밖):

| 파일·자리 | 고칠 내용 | 근거 |
|---|---|---|
| `crates/hbs_cli/tests/fx_gen/mod.rs` 10~13행, 500~505행 | `code` 칸의 기대가 "이 PC의 기계 저장소가 `lab`을 허용하지 않음"에 기댄다는 것. README에는 적었다 | 판정 FX-SIMCMD (기록) 기계 의존 |
| `crates/hbs_record/src/fixtures/mod.rs` 43행 근처 `REFERENCE_RECORD` | 「they are of version 1」. 판 2·3 손 기준이 있다 | 판정 FX-PORT 행, FX-PORT 보고 4 |
| `crates/hbs_plan/tests/checks/mod.rs`의 `d27_line`과 `MESSAGED` 주석 | 「while design 6.9 still prints it」. 이제 설계에 그 줄이 없어 거르기가 할 일 없이 통과한다. 시험 이름의 "ten lines"도 낡았다(지금 아홉 줄) | 이번에 고친 06 6.9 |
| `crates/hbstudio/src/commands_part4.rs`의 `파일: 새 테스트` 주석 | `hbstudio.md` 49.11.1을 가리키는데 그 절은 49.11.2다 | d가 확인 |
| `crates/hbs_catalog/src/pack.rs` 32~33행 | 「No stage-2 loader gives it: the install list does not exist yet」. 위 어긋남 1 | `hbs_files::product_state` |

이미 고쳐져 2부에 넣지 않은 것: `hbs_record.md`의 아홉 파일, `hbs_knowledge_mcp.md`의 `protections`, `hbs_runs.md`의 `list_runs`, `hbs_run_store.md`의 소비자 줄, `hbstudio.md`의 `LoopRounds`·`LEFT_TO_OTHERS`, quality-rules의 `reviewed-run-inputs.txt`, `hbs_plan.md` 6.2.1, `hbs_workspace.md` 「정리하지 않은 것」.

### 확인하지 못해 쓰지 않았거나 조심해서 쓴 것

- IME로 조합하는 중에 문맥 메뉴가 열리는지는 확인하지 못했다. 옛 문장은 지웠다.
- 문맥 메뉴의 「모두 선택」이 꺼지는 때가 있는지 확인하지 못해 "—"로 두었다.
- 판 2 내보내기의 실패(근거 줄이 팩 그룹 파일에 있을 때)가 결과 패널에서도 같다는 것은 코드 읽기에 기댔다. 같은 `hbs_record::export`를 부른다는 것과 FX-MEAS 보고("실행 안 함")다. 돌려 보지 않았다.
- 시뮬레이터가 세계를 짓지 못할 때 앱 화면에 어떻게 보이는지는 "아직 확인하지 않았습니다"로 남겼다.
- `emit` 이름이나 값의 Mismatch가 `handshake_failed`로 남는다는 것은 앞 판의 문장과 `hbs_sim.md` 4.6에 기댔다.
- 설계 6.8절의 인자 타입 낱말에 D-24 차원 낱말이 드는지는 확인하지 않아 고치지 않았다.
- `s3/digests/conformance.txt`를 읽던 시험이 언제 없어졌는지는 확인하지 않았다. "지금 읽는 시험은 없다"만 적었다.
- 벤치 시각, 무장, 연결 없는 안전 도달, Modbus TCP 장비와 게이트웨이, 템플릿은 "실장비 미검증"으로 적었다.

### 소유자 확인 필요

- 사진과 글이 어긋나는 곳. 글은 코드대로 고쳤고, 사진 설명에 차이를 적었다.
  - `welcome.png`: 단추가 넷이고 대화는 보조 영역에 있다.
  - `example-source.png`: 「· 되살림」이 붙는다.
  - `run-panel.png`: 아래에 중단점 목록이 있다.
  - `bench.png`: 단추 열하나와 기록부 행.
  - `problems.png`: 범위 단추와 [프로젝트 검사].
- 사진 자리를 더할 만한 곳. 순서표에 넣을 항목도 같다.
  - 새 프로젝트 마법사
  - 벤치 설정 마법사의 단계 줄
  - 「통전 가능성 남은 채널」 확인 창과 답 행
  - 계획 재생 띠와 「계획 · 줄 n」
  - 중단점 목록
  - 문제 패널의 프로젝트 범위
  - 단계 보기의 창 레인 칸
  - 모니터 머리와 효과 등급 줄
  - 문맥 메뉴
- ux 1절 그림의 가운데 칸 「환영, 변경 검토」 줄의 모양.
- 메뉴 키가 Windows에서 실제로 `menu`로 오는지(FX-AUTH). ux 7.1 행은 `Shift-F10 / Menu`다.

### fixture 안내에 아직 절이 없는 폴더

이 꾸러미의 대상 목록 밖이라 더하지 않았다: `fixtures/s4/`, `s5/`, `s6/`, `s7/{author,control,csv,diagnostics,export}`, `s3/{cli,driver_std,link,store}`. 7단계 머리말에는 이 사실을 적었다.

## 의존성과 lock 변경

없음.

## 리드에게 요청

1. **2부 목록.** 위 「2부 목록」의 계약 문서, 설계 4장, 코드 주석을 2부나 해당 꾸러미에 넣어 주기 바란다.
2. **가드 등급의 전제.** 판정 「FX-UI3의 요청에 대한 판정」 3의 전제("설치 목록이 없어 늘 붙는다")가 코드와 다르다. 이 꾸러미가 쓴 조건 문장("std 팩이 `제품 자리(미검증)`인 동안")을 받을지 판정을 바란다. 받으면 `hbs_catalog/src/pack.rs`의 주석도 고칠 일이다.
3. **연결 없이 안전 상태로의 상태 표시줄 단추.** `hbstudio.md` 857행과 셸(`connected_bench`)이 다르다. 어느 쪽이 맞는지 판정을 바란다. 소유자 확인 항목과도 맞춰야 한다.
4. **요구 EXE-6.** FX-MEAS의 줄 단위 내보내기(GEN-R-17)가 요구 명세 EXE-6에 없다. 낡은 문장이 아니라 요구를 더하는 일이라 손대지 않았다. 더할지 판정을 바란다.
5. **fixture 안내의 남은 폴더.** 위 「fixture 안내에 아직 절이 없는 폴더」를 다음 문서 꾸러미에 넣을지 판정을 바란다.
6. **사진.** 위 「소유자 확인 필요」의 사진 자리 제안을 소유자 확인표에 올려 주기 바란다.
7. **보고 파일.** 이 본문을 `D:\hbstudio-wt\coord\packages\FX-DOC2\report.md`로 옮겨 주기 바란다. 하네스가 하위 에이전트의 조율 폴더 쓰기를 막았다.

REPORT FX-DOC2 c7228be58862b83c0c8cfa2ab6ecf32ae9e2c155 gate=PASS
