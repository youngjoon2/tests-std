# FX-DOC3 보고
- rev: 16 | package: FX-DOC3 | status: done
- branch: pkg/FX-DOC3 | commit: a350eccf8d30cc3ef62726606e7da2524a6f2ca2 | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

## 변경 요약

글만 고쳤다. 코드 파일 다섯은 주석만 바꿨다. `git diff -U0 -- crates`에서 주석이 아닌 +/- 줄은 없다. 동작, 계약의 뜻, 기준 바이트는 그대로다. 커밋은 하나(`a350eccf`)이고 작업 트리는 깨끗하다.

- **계약 문서** `docs/interfaces/`
  - `hbs_cli.md`: 20.4 A8, 383행 `Profile`, 7.7 끝 단락, std 판, 22.3·22.6 코드 팩 적합성
  - `hbs_view_results.md`, `hbs_view_run.md`: FX-CLEAN
  - `hbs_wire.md`: 14절 「그 뒤의 판」, 14.1
  - `hbs_bench.md`: 5.5, 30·713·927·928·968행
  - `hbs_engine.md`: std 판
  - `hbs_sim.md`: 5.4, 562·571·579행
  - `hbs_plan.md`: 4.13.3, 706·1010·1023행
  - `hbs_script.md`: 27.4
  - `hbs_workspace.md`, `hbs_view_problems.md`: ADR 0042 링크
- **설계**
  - `04-packs.md` 93행: ADR 0041 결정 4의 읽기, D-8
  - `06-script-format.md`: 6.1 읽는 법 7(`ask`는 판정 줄, `operator`는 아님), 6.4 문법 `item`에 사람의 줄 한 줄
- **ADR**(결정 본문은 고치지 않았다)
  - `0040`: 상태 칸과 결과의 「하는 중」. FX-GEN2, FX-D26, FX-PROF, FX-START로 들어왔고 D-24의 보류한 둘은 빠진다고 적었다.
  - `0041`: 상태 칸과 결과. FX-ENG3·FX-SIMCMD가 병합되었고 HB-23, 설계 7장, 4장이 고쳐졌다고 적었다.
- **코드 주석**
  - `hbs_cli/tests/fx_gen/mod.rs`: 기계 의존
  - `hbs_record/src/fixtures/mod.rs`: `REFERENCE_RECORD`의 판
  - `hbs_plan/tests/checks/mod.rs`: 아홉 줄, `d27_line`, `MESSAGED`
  - `hbstudio/src/commands_part4.rs`: 49.11.2
  - `hbs_catalog/src/pack.rs`: `PackState::Product`
- **설명서** `docs/manual/README.md`
  - 판 줄: main `ae7a2dd`
  - 상태 표시줄과 「안전 상태로 단추」 표
  - 실행 설정 화면: 행의 차례와 표, 고르지 못할 때의 이유. 새 소절 「테스트 파일 여럿과 태그」, 「DUT 프로필 여럿」(차례 줄 표), 「이미지 바꿔치기」, 「실제 속도」
  - 실행 패널: 차례 줄, 들여다보기
  - 결과 보기와 「실행 기록 내보내기」: 세 형식, 「줄 단위 CSV」, 팩 그룹 파일 근거의 빈 `expected`, 사람의 줄 근거 `operator_answer`
  - 새 절 「판정 읽는 법 > 사람에게 묻는 줄」, 이유 낱말 `운영자 없음`과 `운영자 응답 시간 넘김`
  - 새 절 「디버그 > 멈춘 자리 들여다보기」, 「시뮬레이션의 멈춤과 가상 시계」(기다림 중 일시 정지 포함)
  - 모니터의 「멈춘 동안」
  - 벤치 패널과 설정 창의 [안전 상태로]
  - 문서 붙이기, 요청 보내기, 대화 기록: FX-AI2의 사본 이어 쓰기
  - CSV 변환 거부(사람의 줄)
  - 멀티 프로필의 앱 길과 지금의 한계
  - 명령줄: 사용법 줄과 「hbs export」
  - 팔레트: 82개, 줄 단위 CSV 명령
  - 문제 해결 「안전 상태로가 듣지 않을 때」
  - 상태 낱말 표
  - 용어 풀이: 들여다보기, 사람의 줄, 사본 이어 쓰기, 실제 속도, 이미지 바꿔치기, 줄 단위 CSV
  - 대조표, 「지금 판의 한계」
- **ux**
  - 3절 아이콘 표: 「실행 패널의 멈춤 들여다보기」 행
  - 2.2 「안전 상태로」 행: 설정 창, 읽지 못한 기록부, 다섯 곳의 한 판단
  - 7절: FX-START, FX-LIVE, FX-HALTCLK 하위 항목
  - 8.1 「붙인 것」 행: `<k>턴의 사본`, `사본 · 낡음`
- **요구와 용어집**
  - 요구 EXE-6: 줄 단위 CSV(세 입구, GEN-R-17)
  - 용어집: 원천 `사람의 답`(`operator_answer`, ADR 0043)
- **`fixtures/README.md`**
  - 3단계: conformance 표의 빠진 행, 새 절 `cli`, `driver_std`, `link`, `store`
  - 4단계(s4) 절 다섯, 5단계(s5) 넷, 6단계(s6) 넷
  - 7단계: `author`, `control`, `csv`, `diagnostics`, `export`
  - 9: `ai_turns`, `credit`, `live`, `operator`, `start`, 그리고 `measurements`의 `group_fail.*`
  - 절마다 읽는 시험을 적었다.

## 수용 기준별 근거

### 1. 대조표

FX-DOC2 「2부 목록」(`packages/FX-DOC2/report.md` 253~288행):

| # | 2부 행 | 고친 자리 |
|---|---|---|
| B1 | `hbs_cli.md` 20.4 A8 | A8 행을 `Listed::NotLoaded { name, reason }`로. `reason`은 두 언어 `LocalizedText`(`hbs_plan::Listed`) |
| B2 | `hbs_view_results.md`, `hbs_view_run.md`의 FX-CLEAN | `hbs_view_results.md`: FX-UI3 「하지 않은 것」 뒤에 「그 뒤에 한 것(FX-CLEAN …)」(`<단계> · 미평가(<끝>) · 줄 <n>`, `tests/results/fx_clean.rs`). `hbs_view_run.md`: FX-UI3 항목 뒤에 FX-CLEAN 항목(`tests/run/fx_clean.rs`) |
| B3 | `hbs_wire.md` 14절의 판 | 14절 끝에 「그 뒤의 판」 단락: `RECORD_VERSION`은 FX-STOP이 2, FX-GEN2가 3, FX-ASK1이 4로 올림, 읽는 판 1~4, `PROTOCOL` 1. 14.1에 한 문장 |
| B4 | `hbs_bench.md` 5.5 | 「효과 목록 안의 자리」: 계획이 `on`을 본다(FX-STD7, `hbs_plan.md` 6.2.2.1). 세계가 여전히 보는 것(인자 글, 겹침, 둘째 `on`, 그림)은 남김 |
| B5 | `hbs_cli.md` 2131행, `hbs_engine.md` 1493행의 std 0.6.0 | 두 자리에 「지금 판 0.7.0에도 그 선언은 그대로다」와 근거 절 |
| B6 | `hbs_sim.md` 5.4 | 호스트 `hbs_link::reply::invoked`가 결과 모름(`not_understood`, 받은 원문)으로 적고, 엔진이 그 줄을 오류로 판정한다(FX-TWIN 4) |
| B7 | `hbs_sim.md` 579행 표 | 표 행을 「닫혔다: FX-STD7, std 0.7.0」으로. 562·571행 문장도 0.7.0의 전류 제한으로 |
| B8 | `hbs_cli.md` 7.7 끝 단락 | 「그 뒤 FX-CLI5가 고쳤다」: `PREFLIGHT_WORDS`, 시험 `the_refusal_words_are_the_results_screens`와 `a_refusal_says_its_word_of_ux_3_in_each_language_and_its_spelling`, 20.9절 |
| B9 | `hbs_plan.md` 4.13.3, 1005행 | `cycle.hbt` 행(D-27 뒤에는 진단이 없음, 이력), `boot.messages`(아홉 줄), 706·1010(`binding::values`)·1023행 |
| B10 | `hbs_script.md` 1098·1100행 | 27.4 표의 `dut-value-missing` 행을 빼고 D-27 단락을 둠 |
| B11 | `hbs_bench.md` 30·927·713행 | 30행 표, 713행(「문서 2차(FX-DOC2)가 고쳤다」), 927·928행, 968행의 시험·예제 문장(`alive_id` 상속) |
| B12 | `hbs_cli.md` 383행 | `Profile` 문장: D-27, 설계 6.9의 `cycle.hbt` 단락, `hbs_plan.md` 4.13.3 |
| B13 | `hbs_workspace.md` 1403행, `hbs_view_problems.md` 5행 | ADR 0042 링크 |
| B14 | `hbs_cli.md` `CodePackUnsupported` | 코드로 확인했다: 그 변형은 지금 없다. 22.3 표 행을 「(CodePackUnsupported, 지금 없음)」과 지금의 거부(`Pack` 오류 `<드라이버>: 실행 드라이버의 독립 적합성 상대 선언 없음`)로. 22.6 끝에 지금 판 단락: `conformance.md` 7절 `test_peer`, `src/packs/testing.rs`, 시험 `pack_commands::bad_descriptors_and_wrong_twins_report_the_actual_failure_and_code_adapters_never_start`와 `fixtures/s3/conformance/code_adapter`, 종료 2, `시험할 기술 파일 드라이버 없음` |
| B15 | 설계 4장 93행 | 시뮬레이션 세션은 장비 드라이버(어댑터) 프로세스를 띄우지 않는다(ADR 0041 결정 4). 허용된 팩의 `host_only` 코드 명령만 돈다(D-8) |
| B16 | `fx_gen/mod.rs` 10~13·500~505행 | 모듈 주석(이 PC 저장소가 `lab`을 허용하지 않음에 기댐, S3-CS와 같은 종류, FR 판정, README `s8/multi_profile`)과 `the_pack_types_at_run_time` 주석 |
| B17 | `hbs_record/src/fixtures/mod.rs` `REFERENCE_RECORD` | 단계 기록(`s1`, `s2`, `s3`, `s7/export/bench-end.run.jsonl`)은 판 1. 뒤의 손 기준은 판 3(`s7/ends`, `s7/paths`, `s7/ports`, `s8/procedure_layers`, `s9/measurements`)과 판 4(`s9/operator`) |
| B18 | `hbs_plan/tests/checks/mod.rs`의 `d27_line`, `MESSAGED` | 주석을 아홉 줄로 고치고, `d27_line`은 이제 거를 것이 없고 열째 줄은 FX-DOC2가 뺐다고 적었다. 시험 이름의 "ten lines"는 바꾸면 코드 변경이라 그대로 두고 주석에 적었다 |
| B19 | `commands_part4.rs` | `hbstudio.md` 49.11.1을 49.11.2로 |
| B20 | `hbs_catalog/src/pack.rs` 32~33행 | `PackState::Product` 주석: 계약 변경 S3-CS부터 로더가 표(`hbs_files::PRODUCT_PACK_TABLE`, `product_state`)와 맞는 제품 자리 팩(지금 std 0.7.0)에 이 상태를 준다 |
| B21 | FX-DOC2 「fixture 안내에 아직 절이 없는 폴더」 | `fixtures/README.md`(아래 3) |

판정 파일(`packages/FR/judgment.md`)에서 꾸러미 칸이 FX-DOC3인 행:

| 행 | 판정 | 고친 자리 |
|---|---|---|
| 721 | 2부 목록, fixture 안내의 남은 폴더 | 위 B1~B21 |
| 722 | 가드 등급의 전제, `pack.rs` 주석 | B20 |
| 724 | 요구 EXE-6의 줄 단위 내보내기 | `requirements.md` EXE-6: 줄 단위 CSV(`hbs export --format csv-lines`, 결과 화면 [줄 단위 CSV로 내보내기], 팔레트, GEN-R-17, `hbs_record.md` 「줄 단위 내보내기 판 1」). 단계 칸에 FX-MEAS/FX-MEAS2 |
| 734 (686도 같다) | 설계 6.1 읽는 법 7, 6.4 `item`, README `s9/operator`(`diag`) | 06 6.1 7항, 6.4 `item`의 `"ask" value \| "operator" value` 줄, README `s9/operator` 절(`diag/` 행 포함) |
| 757 | 설명서의 "새 요청을 보내면 남은 제안이 사라집니다"와 흐름, ux 8.1 「붙인 것」 | 설명서: 「문서 붙이기」, 「요청 보내기」, 「대화 기록」(`사본 · 낡음`, 보낸 사본), 용어 「사본 이어 쓰기」, 대조표. ux 8.1 「붙인 것」 행 |
| 772 | README `s9/credit` | README `s9/credit` 절 |
| 779 | FX-MEAS2 요청 3: README와 설명서의 내보내기 줄 | README: `s9/measurements`의 FX-MEAS2 단락과 `group_fail.*` 표. 설명서: 「결과 보기」 단추 표, 「실행 기록 내보내기」, 「명령과 도움말」의 사용법 줄, 「hbs export」, 팔레트, 「지금 판의 한계 > 팩 그룹 파일의 줄」 |
| 789 | ux 3 아이콘 표의 들여다보기 행 | ux 3 「실행 패널의 멈춤 들여다보기」(정보/경고, `hbs_view_run/src/inspection.rs`) |
| 794 | README `s9/live` | README `s9/live` 절(`manual.transcript`, `probe.peer` 포함) |
| 821 | FX-SAFE2 요청 2: 설명서의 「(보일 때)」 | 설명서: 「상태 표시줄」 차례 1, 251행 영역 설명, 「안전 상태로 단추」 표(보이는 때, 연결이 없을 때, 꺼지는 때, 꺼진 채 누르면, 한 판단의 이유) |
| 835 | FX-SAFE3 요청 2: 설명서 | 설명서: 「설정 창」 단락(상태 글과 따로 그리는 단추, 포커스), 상태 표시줄 표 |
| 840 | FX-SAFE3 회차 1 요청 1: 설명서 | 「안전 상태로 단추」의 「한 판단의 이유」 행(다섯 곳, `쓸 수 없음(통전 기록부를 읽지 못함: <글>)`), 「벤치 패널」, 팔레트, 문제 해결, 대조표 |

FX-DOC2가 하지 않은 `문서 2차` 행:
- FX-DOC2 대조표(J1~J38)에서 「2부」로 남은 J15, J19, J27, J28, J33, J34는 위 B1~B7, B16, B17로 고쳤다.
- 판정 309행의 「ADR 0040·0041의 "하는 중"」은 FX-DOC2가 ADR 본문을 고치지 않고 설계 README에만 적었다. 이번에 두 ADR의 상태 칸과 결과를 고쳤다(변경 요약).
- 그 밖의 `문서 2차` 행은 FX-DOC2 대조표가 고친 자리를 적었다.

지시 목표 3의 설명서 동작:

| 동작 | 설명서 자리 |
|---|---|
| 실행 설정: 파일 여럿과 태그, 프로필 여럿, 실제 속도, 이미지 바꿔치기 | 「실행 설정 화면」(행 표), 「테스트 파일 여럿과 태그」, 「DUT 프로필 여럿」, 「이미지 바꿔치기」, 「실제 속도」, 「확인 단추」의 이유, 지금 판의 한계 |
| AI의 다음 요청이 앞 턴의 사본 위에서 일함 | 「문서 붙이기」, 「요청 보내기」, 「대화 기록」 |
| `ask`·`operator` | 「판정 읽는 법 > 사람에게 묻는 줄」: 지금 판은 `운영자 없음`, 앱 화면은 `이 버전이 모르는 값 no_operator`, 답하는 화면은 FX-ASK2가 만든다. 그 밖에 이유 낱말, 내보내기, CSV 변환 거부, 지금 판의 한계 |
| 줄 단위 CSV, `csv-lines` 사용법 줄, 팩 그룹 파일 근거의 빈 `expected` | 「실행 기록 내보내기」, 「hbs export」, 「명령과 도움말」, 팔레트, 지금 판의 한계 |
| 기다림 중 일시 정지 | 「시뮬레이션의 멈춤과 가상 시계」, 「실제 속도」 |
| 시뮬레이션 멈춤의 가상 시계 | 「시뮬레이션의 멈춤과 가상 시계」, 모니터 「멈춘 동안」 |
| 멈춘 자리 들여다보기 | 「멈춘 자리 들여다보기」, 실행 패널 표, 용어 풀이 |
| 연결 없이 쓰는 [안전 상태로] | 상태 표시줄, 「안전 상태로 단추」, 설정 창, 벤치 패널, 문제 해결 |
| FX-CREDIT | 화면 동작이 바뀌지 않아 설명서 몫은 없다. README `s9/credit`만 |

### 2. 화면 글 표본(설명서의 글과 코드의 글)

| 설명서 | 코드 |
|---|---|
| 「테스트 파일 · {이름}」 | `hbs_view_run/src/settings.rs` 151행 `"테스트 파일 · {}"` |
| 「DUT 프로필별 실행 · {끝난 수} / {전체}」 | `hbs_view_run/src/series.rs` 93행 `"DUT 프로필별 실행 · {ended} / {total}"` |
| 「쓸 수 없음(벤치 실행은 실제 시간)」 | `settings.rs` 193행 |
| 「벤치 실행은 DUT 프로필 하나로 돈다」 | `settings.rs` 1063·1299행, `launch.rs` 363행 |
| 「실행 시작을 준비하는 중」, 「프로젝트의 테스트 파일이 아님 · {경로}」, 「DUT 프로필에 선언한 이미지가 아님 · {이름}」 | `settings.rs` 1124·1251·1364행 |
| 「hbs: 실제 속도: 쓸 수 없음({…})」 | `hbs_cli/src/engine_control.rs` 403행 `"hbs: 실제 속도: 쓸 수 없음({detail})"` |
| 「{k}턴의 사본」 | `hbs_view_conversation/src/chips.rs` 77행 `"{turn}턴의 사본"` |
| 「사본 · 낡음」 | `hbstudio/src/assembly_assist.rs` 1251행 `Caption::new("Copy · Stale", "사본 · 낡음")` |
| 「잡고 있는 자원」, 「잡고 있는 자원 없음」 | `hbs_view_run/src/inspection.rs` 90·94행 |
| 「판정 구간 시작 전」 | `inspection.rs` 293행 |
| 「역할 읽기 · 쓸 수 없음(이 실행의 모니터 값 없음)」 | `inspection.rs` 324·335행 |
| 「쓸 수 없음(통전 기록부를 읽지 못함: {글})」 | `hbs_station/src/recovery.rs` 122행 `"통전 기록부를 읽지 못함: {}"` |
| 「결과: 선택한 기록을 줄 단위 CSV로 내보내기」 | `hbstudio/src/assembly_stage5.rs` 25행 |
| `Usage: hbs export <run-folder> --format junit\|csv\|csv-lines`, `사용법: hbs export <실행 폴더> --format junit\|csv\|csv-lines` | `hbs_cli/src/main.rs` 136·31행 |
| 「운영자 없음」 / `No operator` | `hbs_schema/src/language.rs` 267행 |
| 「이 버전이 모르는 값 no_operator」 | `hbs_runs/src/words.rs` 15행(`이 버전이 모르는 값 <철자>`). 판정 이유 낱말에 `no_operator`가 없다 |
| 「사람이 답하는 줄(ask, operator)에는 CSV 꼴이 없음」 | `hbs_plan/src/scenario_csv/reverse.rs` 541행 |

### 3. fixture 안내

`fixtures/` 아래의 모든 폴더를 나열해 README와 대조했다(PowerShell, 읽기만). 빠진 폴더는 없다. 폴더는 아래 셋 가운데 하나로 README에 적혀 있다.
- 경로 그대로
- 중괄호 묶음: `s2/script/{lossless,diag,fix,fmt}`, `s3/conformance/{malformed,wrong_sim}/`
- 그 폴더가 든 프로젝트 fixture의 절: `s2/demo`, `s8/multi_profile`, `s9/twin` 같은 것의 `.hbstudio/packs/…`, `duts/`, `tests/`

이번에 새로 다룬 폴더는 파일까지 대조했다. 이름이 따로 적히지 않은 것은 `s4/frozen-product/packs/std/types/`의 타입 파일 넷뿐이다. 그 절은 「`types/` 아래 타입 파일 여섯」으로 묶어 적는다.

### 4. gate

핵심 gate PASS(아래). 커밋한 트리에서 다시 돌린 결과다.

## 설계 결정과 이유

- **확인하고 적음.** 설명서의 화면 글은 뷰와 조립 코드를 읽어 옮겼다(위 표본). 코드에 없는 문장은 쓰지 않았다. 확인하지 못한 화면 모양은 "아직 확인하지 않았습니다"나 소유자 확인으로 남겼다.
- **사람에게 묻는 줄.** 지시대로 지금 판을 그대로 적었다.
  - 엔진은 `운영자 없음`으로 답을 받는다. `ask`는 `판정 불가(운영자 없음)`이고, `operator`는 테스트를 끊는다.
  - 앱은 그 이유 낱말을 아직 몰라 `이 버전이 모르는 값 no_operator`로 보인다(판정 FX-ASK1 2). 명령줄은 종료 1이다.
  - FX-ASK2의 답하는 화면은 적지 않았다.
- **ADR.** 결정 본문은 그대로 두었다. 상태 칸과 결과의 「하는 중」만 「그 뒤」 하위 항목으로 고쳤다. 「2026-11-25 기준」 목록은 이력으로 남겼다.
- **시험 이름.** `hbs_plan/tests/checks`의 "ten lines" 이름은 바꾸면 코드 변경이다. 그래서 주석에 지금은 아홉 줄이라고 적었다.
- **용어집.** 원천 `사람의 답`(`operator_answer`)이 없어 한 행 더했다. ADR 0043 링크를 달았고, 뜻은 `hbs_record.md` 판 4와 같다.
- **README의 「모두 손으로 썼다」.** 각 보고가 그렇게 적은 폴더에만 썼다. 확인하지 못한 폴더에는 그 문장을 쓰지 않았다.

## gate 출력

```
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

위 두 줄의 앞 요약부(같은 실행, 로그 `D:\hbstudio-wt\g2\target\fxdoc3-gate2.log`):

```
[gate] mode=core tree=D:\hbstudio-wt\g2 scope=D:\hbstudio-wt\coord\packages\FX-DOC3\scope.txt base=ae7a2dd5d2b838e3f0744f44e82ae0c98b688c65; 25 changed path(s)
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] Paths: 25 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] Layers: 50 workspace crate(s) checked against the policy; API rules applied to 50 crate(s); fixture paths checked in 803 file(s) outside tests/ and src/fixtures/
[gate] Scans: 3134 files (3122 text, 12 binary and not read, 0 unreadable); 14 banned terms; 140 wire field names and 291 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 0 time(s)
[gate] Proof pack demo: 823 text file(s) read in [crates/*/src/**, packs/**, fixtures/s2/packs/std/**, templates/**, conformance/**] outside [crates/*/src/fixtures/**]; 41 name(s) in test code allowed, 0 line(s) refused
[gate] Selection: owners of changed files [hbs_catalog, hbs_cli, hbs_plan, hbs_record, hbstudio]; crate entries [hbstudio]; readers of changed files [hbs_catalog (docs/design/06-script-format.md), hbs_plan (docs/design/06-script-format.md), hbs_schema (docs/spec/ux.md), hbs_script (docs/design/06-script-format.md), hbs_shell (docs/spec/ux.md), hbs_ui (docs/spec/ux.md), hbs_view_diagram (docs/spec/ux.md), hbs_view_explorer (docs/spec/ux.md), hbs_view_problems (docs/interfaces/hbs_view_problems.md, docs/spec/ux.md), hbs_view_settings (docs/spec/ux.md), hbs_view_source (docs/design/06-script-format.md, docs/interfaces/hbs_script.md, docs/spec/ux.md), hbs_workspace (docs/spec/ux.md), hbstudio (docs/spec/ux.md)]; unresolved readers [hbs_bench]
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것

1. **`fixtures/s4/control/protection.peer`를 경로로 읽는 시험을 찾지 못했다.** `hbs_cli`의 `tests/bench_run/interactive/protection.rs`는 시험 안에서 바이트를 짓는다. README에 그대로 적었다.
2. **`hbs_engine.md` 1553행 「ADR은 문서 꾸러미가 쓴다」(D-8).** ADR 0041이 이미 있다. 2부 목록과 판정 행이 가리킨 자리가 아니고 FX-ASK2와 겹칠 수 있는 계약 문서라 고치지 않았다.
3. **`hbs_workspace.md` 601행 `[출발점](OD-23)`.** 링크 대상이 파일이 아니다. 읽기 전용 링크 검사가 찾았고, 이 꾸러미가 바꾼 줄이 아니라 그대로 두었다. 바꾼 Markdown의 다른 링크와 앵커는 모두 맞다.
4. **`hbs_plan/tests/checks`의 `d27_line` 거르기**는 이제 할 일 없이 통과한다(설계 6.9에 그 줄이 없다). 시험 이름의 "ten lines"와 함께 주석에만 적었다. 지우거나 이름을 바꾸는 것은 코드 꾸러미 몫이다.
5. **`hbs_plan.md` 1156행 결정 행**은 이력이라 고치지 않았다.
6. **`docs/design/README.md` 52행이 낡았다.** 「화면의 실행 설정에서 프로필 여럿을 고르는 몫은 꾸러미 FX-START가 하는 중이다」라고 하는데 FX-START는 병합되었다. 그 파일은 이 꾸러미의 보호 목록 밖이라 고치지 않았다. ADR 0040에는 적었다.
7. **사진.** 설명서의 새 절(실행 설정의 새 행, 차례 줄, 들여다보기, 사본 칩)에는 사진이 없다. 사진 설명은 FX-DOC2의 소유자 확인 항목 그대로다.
8. **소유자 확인 필요(화면).** 판정 파일의 소유자 확인 항목과 같다.
   - 실행 설정의 새 행과 차례 줄의 모양
   - 실제 속도의 화면 흐름(구독 기다림의 항목이 벽시간 끝에 보임)
   - 들여다보기 행이 읽기 좋은지
   - 시뮬레이션 멈춤 동안 시각과 읽기 줄이 늘지 않는지
   - 설정 창의 상태 글 없는 [안전 상태로]와 긴 이유의 툴팁
   - 벤치 패널 라벨과 팔레트 줄에 긴 이유가 든 모양
9. **실장비.** 실장비 벤치의 멈춤 들여다보기는 설명서에 "아직 확인하지 않았습니다"로 적었다. 연결 없는 안전 도달은 실장비 미검증으로 적었다.
10. **절차.**
    - 파일은 편집 도구(Edit/Write)로만 고쳤다. 셸은 읽기, 읽기 전용 링크 검사, git, gate에만 썼다.
    - 첫 gate 실행 중에 설명서를 한 번 고쳤다. 그래서 커밋한 뒤 gate를 다시 돌렸고, 위 출력이 그 결과다.
    - 하위 에이전트, GUI, 화면 읽기 도구는 쓰지 않았다.
    - 조율 폴더에 보고를 쓰지 못했다(맨 위).

## 의존성과 lock 변경

없음.

## 리드에게 요청

1. 이 보고 본문을 `D:\hbstudio-wt\coord\packages\FX-DOC3\report.md`에 옮겨 주기 바란다(하위 에이전트의 파일 쓰기가 거부됨).
2. **설계 README 52행**(위 6)을 그 파일이 보호 목록에 든 꾸러미에서 고쳐 주기 바란다.
3. **`s4/control/protection.peer`**(위 1): 읽는 시험이 없는 fixture를 남길지 판정을 바란다.
4. **`hbs_engine.md` 1553행**(위 2)을 FX-ASK2 뒤의 문서 꾸러미에 넣어 주기 바란다.
5. FX-ASK2의 설명서와 안내 몫(답하는 화면, 새 이유 낱말)은 지시대로 그 꾸러미 뒤에 따로 해야 한다. 이 꾸러미는 지금 판(`운영자 없음`)만 적었다.

REPORT FX-DOC3 a350eccf8d30cc3ef62726606e7da2524a6f2ca2 gate=PASS
