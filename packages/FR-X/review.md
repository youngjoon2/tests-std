# FR-ALL 검토

- tree: 39564011ee8202f2904c0059cf4ccd29016b61b4 | lens: ALL | reviewer: codex

## 수행한 검증

검토 기준은 위 커밋의 제품이다. 한 검토자가 UXA·UXB·FNA·FNB·GAP·VER를 맡아, 사용자가 선택한 조작이 실제로 어느 파일·테스트·기록에 적용되는지 추적했다. 특히 「한 테스트」를 골랐는데 두 테스트가 실행되는 경우와, 같은 거부 사건이 터미널과 기록에서 다른 단계로 보이는 경우는 창 없는 제품 실행으로 재현했다.

루트 AGENTS.md와 FR 지시, 설계 색인과 0~2·6~10·16장, 요구·수용 기준, UX 명세·용어집·Zed 참고서, 사용자 설명서를 기준으로 삼았다. 각 흐름의 뷰·모델·명령 등록·엔진·IO 진입점을 해당 크레이트의 인터페이스 계약과 대조했다.

| 사용 흐름 | 확인한 경로와 증거 |
|---|---|
| 1. 처음 실행 | 환영 예제의 파일 생성, 폴더 열기, 닫기와 세션 복원, 설정 창과 언어 전환을 조립 시험 및 사건 처리 코드로 확인했다. 제품에 들어가는 환영 예제를 한글과 공백이 있는 폴더에서 직접 검사하고 시뮬레이션했다. |
| 2. 작성 | 원문 탐색·완성·진단·빠른 수정·찾기/바꾸기, 카드 이동과 다이어그램, 명령 폼·팔레트의 키 경로, DUT·벤치 편집 연결을 대조했다. 창 없는 조립 시험에서 한국어·영어 키보드 작성 결과와 손 fixture가 일치했고, 형식 전환과 두 파일 대화상자가 같은 양방향 변환을 사용했다. |
| 3. 검사 | 문제 패널의 층·언어, DUT 변경 뒤 분석, 표준 예제의 정적 검사와 계획, 이름 충돌과 미해결 팩에서의 진단·위치를 확인했다. |
| 4. 실행 | CLI와 실행 설정의 범위 선택, 시뮬레이션 성공·실패·빈 선택, 첫 정지·두 번째 정지의 응답 처리와 안전 순서, 재실행, 기록 저장·CSV·JUnit 내보내기를 추적했다. 독립 프로세스 두 개가 같은 출력 폴더를 쓸 때의 실제 결과도 비교했다. |
| 5. 디버그 | 중단점 결합과 재생 표, 현재 위치와 프레임, 실행·일시 정지·step, 끝난 기록 걷기의 명령 연결, 모니터의 읽기·수동 조작 가용성을 확인했다. 순수 디버그와 실행·모니터 뷰의 창 없는 시험을 돌렸다. |
| 6. 벤치와 팩 | 연결·사전 점검·무장·허가·안전 상태의 모델과 제어 경계, 채널 근거와 나이, 팩 검사·설치·허용의 활성 조건을 읽었다. 조립 시험에서 엔진 상실 뒤 채널 재검토와 팩 허용 확인의 취소·낡은 응답을 확인했다. |
| 7. AI | 각본 상대를 쓰는 조립 시험에서 제안 검토를 거쳐 사용자 조작으로 시뮬레이션을 시작했다. DUT·스크립트의 위험 비교, 수락한 조각과 다음 실행 입력을 연결하는 경로, 대화·검토·실행 전 확인의 키보드 조작을 읽었다. |
| 8. 명령줄 | 빌드한 hbs.exe로 fmt 쓰기·확인, check, plan, run --simulated, 실행 기록의 export를 직접 수행했다. 테스트 원본 CSV 변환과 실행 기록 CSV 내보내기의 진입점을 각각 확인했다. |

**창 없는 빌드와 시험.** Rust 1.98.1 MSVC에서 `tools/cargo.ps1`을 사용했다. `build --offline --locked -p hbs_cli -p hbs_simhost`가 성공했다. 아래 표는 각 호출의 통과 건수이며, 호출 사이에 중복 실행된 단위 시험이 있다. 다섯 호출 모두 실패 0건이었다.

| cargo test의 범위 (모두 --offline --locked) | 통과 |
|---|---:|
| --lib · hbs_script, hbs_plan, hbs_engine, hbs_sim, hbs_record, hbs_debug, hbs_view_command, hbs_view_source, hbs_view_steps, hbs_view_results, hbs_view_review, hbs_view_conversation, hbs_view_welcome, hbs_view_monitor | 43 |
| --all-features -p hbstudio --test hbstudio · 조립 | 185 |
| --all-features --tests · hbs_text, hbs_script, hbs_plan, hbs_engine, hbs_record, hbs_debug, hbs_sim, hbs_catalog, hbs_bench, hbs_view_run, hbs_knowledge_mcp | 1,933 |
| --tests · hbs_files, hbs_run_store | 222 |
| --all-features --tests · hbs_shell, hbs_view_source, hbs_view_command, hbs_view_steps, hbs_view_diagram, hbs_view_monitor, hbs_view_review, hbs_view_conversation, hbs_view_explorer, hbs_view_problems, hbs_view_settings, hbs_view_welcome | 542 |

**CLI 경계 입력.** 설치 사본·프로젝트 사본·변형한 입력과 기록은 이 검토의 worktree 안 `target/`에서만 만들었다. 표의 숫자는 hbs.exe의 종료 코드다.

| 입력·조작 | 관찰 |
|---|---|
| 한글·공백 경로의 환영 예제 | fmt --check, check, plan, 시뮬레이션, CSV·JUnit 내보내기 모두 0. 콘솔에 통과한 테스트 하나와 기록 위치가 나왔다. 기대 문자열만 관측되지 않는 값으로 바꾼 비교 입력은 Failed와 1이었다. |
| 포맷이 다른 손 fixture | spacing.hbt 사본에서 fmt --check는 1이며 바이트를 보존했다. fmt는 0이며 결과가 spacing.fmt.hbt와 바이트 단위로 같았다. 이어서 fmt --check는 0이었다. |
| 빈 .hbt / 일치하지 않는 테스트 선택 | 빈 파일의 fmt --check와 check는 0. 빈 파일의 실행과 일치하지 않는 선택의 실행은 각각 3이었다. |
| UTF-8 아닌 입력 / 크기 상한 초과 | 2행 8열의 0xff, 2,097,152바이트 상한보다 1바이트 큰 입력 모두 fmt --check와 check에서 2. 본문 해석·실행으로 넘어가지 않았다. |
| 깨진 DUT TOML / 제품 팩 없음 | TOML은 1행 11열과 오류를 보이며 2. 팩이 없는 격리 설치 사본에서 check는 1, run은 2였고 풀리지 않은 console이 남았다. |
| 동시에 같은 출력 폴더 사용 | 같은 환영 입력·같은 --out으로 두 프로세스를 함께 시작했다. 둘 다 0이었고 같은 초에 서로 다른 번호의 기록 폴더가 생겼다. |
| 완전한 마지막 사건 행을 제거한 기록 / 사건 행 도중에 잘린 기록 | 앞의 JUnit 내보내기는 0이고 tests=2, errors=1로 완료 테스트와 실행 오류를 함께 실었다. 뒤는 2, stdout 0바이트, 12행이 잘렸다는 진단이었다. 두 경우의 구분은 기록 저장소 계약과 일치했다. |

## 지적

차단 5건, 주요 14건, 경미 7건이다. 각 항목의 확인란에 실행 재현과 코드 판독 근거를 적었다.

FR-ALL-01 [차단] [결함] 실행 설정에서 한 테스트를 골라도 다른 테스트까지 실행된다  
   위치: crates/hbs_view_run/src/settings.rs:195, crates/hbs_view_run/src/settings.rs:273, crates/hbs_runs/src/control.rs:45, crates/hbs_plan/src/preflight.rs:822  
   실패 방식: 제목 Banner·id first인 테스트와 제목 Other·id Banner인 테스트를 한 파일에 쓰면 정적 검사가 통과한다. 실행 설정의 「테스트 · Banner」와 「커서 위치의 테스트 · Banner」는 둘 다 제목 문자열만 전달한다. 사전 점검이 모든 테스트의 제목과 id에 그 문자열을 대므로 Other의 본문까지 실행한다. 한 테스트를 고른 사용자가 허용한 실행 범위가 넓어지며, 벤치에서도 같은 선택기를 쓴다.  
   근거: 설계 16장 UC-3.2, docs/interfaces/hbs_view_run.md의 「설정과 시작」. CLI의 제목 또는 id 선택은 설계 7장에 있다.  
   확인: 시험이나 명령을 돌림(서로 다른 두 제목을 둔 LF 입력에서 `hbs check title-id-lf.hbt --dut board.dut.toml`은 0이었다. `hbs run title-id-lf.hbt --dut board.dut.toml --test Banner --simulated --out <출력>`은 `Passed: Banner`와 `No verdict: Other`를 모두 쓰고 0으로 끝났다. 비교용으로 제목 자체를 중복하면 정적 검사가 거부했다. GUI와 CLI 선택의 연결은 코드를 읽음)

FR-ALL-02 [차단] [결함] 다른 편집기의 저장을 알림 없이 덮어쓸 수 있다  
   위치: crates/hbs_workspace/src/documents.rs:885, crates/hbs_files/src/save.rs:117, crates/hbs_files/src/save.rs:161, crates/hbs_files/src/save.rs:217  
   실패 방식: 같은 문서의 이전 바이트를 읽은 두 편집기가 각자의 편집을 저장할 때, 둘 다 이전 판과의 비교를 끝낸 뒤 각각 게시할 수 있다. 임시 파일을 쓰고 동기화한 뒤에는 대상의 판을 확인하지 않고 교체하므로 둘 다 성공을 받고 먼저 저장한 바이트가 사라진다. 사용자가 「덮어쓰기」를 눌렀더라도 마지막으로 본 판 이후 다시 바뀌었으면 새 변경을 보여 주어야 한다.  
   근거: docs/spec/ux.md §4.7, docs/interfaces/hbstudio.md:385의 디스크 변경과 재확인 계약.  
   확인: 코드를 읽음. 기존 문서 저장의 비교·쓰기·교체 순서를 확인했다. 아래 동시 실행 시험은 실행 폴더에 대한 별도 시험이다.

FR-ALL-03 [차단] [결함] 창 닫기 확인 뒤 UI 상태 파일을 쓰는 동안 입력한 편집이 사라진다  
   위치: crates/hbs_shell/src/shell_window.rs:92, crates/hbstudio/src/assembly_quit.rs:90, crates/hbstudio/src/assembly_quit.rs:105, crates/hbstudio/src/assembly_quit.rs:145  
   실패 방식: 깨끗한 문서에서 창 닫기를 요청하면 셸은 즉시 확인 사건을 보내고 창은 UI 상태 쓰기가 끝날 때까지 열린다. 그 사이 편집하면 문서가 다시 저장 안 됨이 된다. 닫기 코드는 쓰기 직전에만 문서 판을 검사하고, 쓰기 완료 사건에서는 편집 여부를 확인하지 않고 문서와 창을 닫는다. 새 편집의 저장이나 폐기를 선택할 기회가 없다.  
   근거: docs/interfaces/hbstudio.md §49.6, docs/spec/ux.md §4.7의 저장 안 된 문서 보호.  
   확인: 코드를 읽음. 닫기 확인 → 문서 판 검사 → 비동기 상태 쓰기 → 문서 닫기의 사건 순서를 추적했다.

FR-ALL-04 [차단] [결함] DUT 프로필 변경으로 설정값이 올라도 다음 실행의 줄 확인이 빠진다  
   위치: crates/hbs_plan/src/impact.rs:630, crates/hbs_workspace/src/analysis.rs:1533, crates/hbstudio/src/assembly_assist_review.rs:69, crates/hbstudio/src/assembly_assist_review.rs:215, crates/hbstudio/src/assembly_assist_review.rs:489  
   실패 방식: AI 제안으로 DUT 변수만 올리고 그 변수를 사용하는 설정 동작의 스크립트 줄은 그대로 두는 경우다. 계획 비교는 설정값 상승 위치를 스크립트 동작에 붙인다. 수락 처리는 수정한 파일과 digest가 같고 실제 수정 줄에 걸치는 위치만 다음 실행에 남긴다. 프로필 조각의 위험을 개별 확인해 수락해도 다음 실행에 나열할 줄이 없어져 실행 전 확인을 건너뛴다.  
   근거: AST-9, 설계 7장, 설계 16장 UC-6.3·6.4, docs/interfaces/hbs_runs.md:55. 제안 수락 때의 개별 확인과 다음 실행 전 확인은 서로 다른 시점이다.  
   확인: 코드를 읽음. DUT 참조의 계획값, 최고 설정값에 붙는 위치, 파일 digest 대조, 빈 결과가 실행 모델에 등록되지 않는 분기를 확인했다.

FR-ALL-05 [차단] [결함] 위험 제안을 수락·저장하고 앱을 다시 열면 첫 실행 확인이 사라진다  
   위치: crates/hbs_runs/src/lib.rs:325, crates/hbs_runs/src/reviewed_input.rs:59, crates/hbstudio/src/assembly_assist_review.rs:489  
   실패 방식: 스크립트에 직접 추가한 통전 줄을 개별 수락한 뒤 파일만 저장하고 실행하기 전에 앱을 닫는다. 새 세션에서 같은 파일·같은 바이트로 실행하면 확인할 줄 목록이 비어 있다. 수락 때의 목록은 실행 모델의 메모리에만 있고 앱을 열 때 빈 값으로 생성된다. 사용자가 첫 실행에서 줄을 확인했다는 사건은 이 순서에 없다.  
   근거: AST-9, 설계 7장, docs/interfaces/hbs_runs.md:55의 「해당 변경을 사용하는 다음 실행」. 하위 장비 가드와 무장은 별도이다.  
   확인: 코드를 읽음. 수락 뒤 등록하는 위치, 실행 모델 생성 및 확인 소비 경로를 대조했다.

FR-ALL-06 [주요] [결함] 선택하지 않은 테스트의 파생 읽기 때문에 정상 테스트도 시작할 수 없다  
   위치: crates/hbs_engine/src/fit.rs:116, crates/hbs_engine/src/fit.rs:219, crates/hbs_engine/src/fit.rs:687, crates/hbs_cli/src/run.rs:447  
   실패 방식: 환영 예제에 uart.number를 쓰는 Voltage 테스트를 추가하고 원래의 Welcome banner만 선택했다. 정적 검사는 성공했지만 엔진은 파일의 모든 테스트를 훑어 선택 밖의 uart.number에서 중단했다. 환영 테스트의 판정이 없고 기록에는 헤더만 남았다. 같은 Welcome banner는 단독 파일에서 통과한다.  
   근거: 설계 16장 UC-3.2의 범위 선택, docs/interfaces/hbs_view_run.md:9, 설계 7장의 실행 종료 코드.  
   확인: 시험이나 명령을 돌림(`hbs check numeric-lf.hbt --dut board.dut.toml`은 0, 같은 파일에 `hbs run ... --test "Welcome banner" --simulated --out <출력>`은 4와 `Unavailable (uart.number: This engine version cannot read derived readings)`였다)

FR-ALL-07 [주요] [부족] 표준 콘솔 타입과 언어 예시에 있는 숫자 읽기를 시뮬레이션에서 실행할 수 없다  
   위치: packs/std/types/console.type.toml:36, crates/hbs_engine/src/fit.rs:212  
   실패 방식: 표준 선언에 따라 uart.number에 pattern과 unit을 주고 수치 조건을 검사하면 이름과 타입이 풀려 정적 검사가 통과한다. 그 테스트 자체를 실행하면 엔진이 모든 파생 읽기를 거부해 수치 판정을 얻을 수 없다. 장비 없이 직렬 응답에서 값을 추출하는 설계 예제가 여기서 막힌다.  
   근거: 설계 6장 §6.4의 uart.number 예제. docs/interfaces/hbs_engine.md §16.33은 이를 엔진의 명시된 한계로 기록한다.  
   확인: 시험이나 명령을 돌림(숫자 조건을 넣은 파일의 `check`는 0, `run --simulated`는 파생 읽기 미지원과 미완 기록을 알리고 4였다)

FR-ALL-08 [주요] [결함] 정적 검사에서 막힌 실행을 CLI가 사전 점검 거부라고 알린다  
   위치: crates/hbs_cli/src/run.rs:376, crates/hbs_cli/src/run.rs:384, crates/hbs_cli/src/text.rs:901  
   실패 방식: 설치 사본에서 표준 팩을 찾지 못해 console 타입을 풀 수 없으면 실행 기록의 거부 사건에는 stage=static_check가 들어간다. 같은 실행의 CLI 요약은 「사전 점검이 계획을 거부했다」라고 한다. 사용자는 기록을 보는지 터미널을 보는지에 따라 같은 실패를 서로 다른 단계로 판단하게 된다.  
   근거: AGENTS.md §2.3, docs/spec/ux.md §3의 단계 축, CHK-1.  
   확인: 시험이나 명령을 돌림(팩이 없는 격리 설치 사본에서 `hbs run welcome.hbt --dut board.dut.toml --simulated --out <출력>`은 2였다. stderr에서 `preflight refused the plan (1 diagnostics)`를, 같은 폴더의 run.jsonl에서 `"stage":"static_check"`를 확인했다)

FR-ALL-09 [주요] [부족] 정적 계획을 디버그 조작으로 걷는 화면을 열 수 없다  
   위치: crates/hbs_debug/src/replay.rs:46, crates/hbstudio/src/assembly_stage5.rs:137, crates/hbstudio/src/assembly_stage5.rs:211  
   실패 방식: 계획을 만든 뒤 엔진 실행과 과거 기록이 없는 상태에서 Step In 또는 Step Over로 첫 계획 위치를 살펴볼 수 없다. 계획 재생기는 순수 크레이트에 구현되어 있지만 셸의 디버그 명령은 결과 패널의 기록 또는 실행 패널에만 전달된다. 명령·메뉴·패널 등록에서 계획 재생을 시작하는 경로가 없다.  
   근거: DEB-6, docs/interfaces/hbs_debug.md §4.2·5.4, 설계 8장의 네 위치 원천. ACC-3.12의 재생 표 시험은 순수 모델을 검증한다.  
   확인: 코드를 읽음. Replay 생성·조작의 제품 호출부와 셸의 디버그 명령 라우팅을 검색하고 대조했다.

FR-ALL-10 [주요] [결함] 엔진 연결을 잃고 디버그 실행이 끝나도 마지막 프레임이 「실행 중」으로 남는다  
   위치: crates/hbs_runs/src/control.rs:516, crates/hbs_view_run/src/debug_controls.rs:96, crates/hbs_view_run/src/panel.rs:187, crates/hbs_view_run/src/panel.rs:210  
   실패 방식: 중단점에서 테스트·그룹 프레임을 받은 뒤 최종 디버그 보고 없이 연결이 끊기면 실행 모델은 실행을 끝내고 진행 프레임을 비운다. 패널은 보관된 이전 디버그 보고의 프레임을 우선해 각 줄에 「실행 중」을 붙인다. 종료 상태와 살아 있는 것처럼 보이는 이전 위치가 한 패널에 함께 나온다.  
   근거: AGENTS.md §2의 위치 구분, docs/interfaces/hbs_view_run.md:16, docs/spec/ux.md §3·7.  
   확인: 코드를 읽음. 마지막 프레임 보존, 종료 시 모델 갱신, 패널의 위치 선택 및 라벨을 대조했다.

FR-ALL-11 [주요] [결함] 실행 이력이 없는 벤치 작업에도 실행 패널이 「시뮬레이션 실행」을 표시한다  
   위치: crates/hbs_view_run/src/panel.rs:95, crates/hbs_view_run/src/panel.rs:227, crates/hbs_view_run/src/panel.rs:476  
   실패 방식: 첫 실행 전이거나 실행 설정에서 벤치를 선택만 한 상태에서 실행 패널을 보면 현재 실행이 없는데도 맨 위 단계가 「시뮬레이션 실행」이다. 현재 실행이 없다는 값이 이 고정 문구로 치환된다. 실제로 실행하지 않은 단계가 완료나 진행의 근거가 될 수 없다.  
   근거: AGENTS.md §2의 단계와 부재의 구분, docs/spec/ux.md §3의 고정 단계 어휘.  
   확인: 코드를 읽음. 최초 프레임, current가 없는 스냅샷에서의 단계 작성, 패널의 무조건 표시를 확인했다.

FR-ALL-12 [주요] [부족] 모든 역할이 검증된 벤치인지 판별해 --require verified를 만족시키는 경로가 없다  
   위치: crates/hbs_cli/src/run.rs:439, crates/hbs_machine_store/src/records.rs:40, crates/hbs_view_bench/src/evidence.rs:130  
   실패 방식: 이 옵션을 주면 대상·역할·검증 자료를 대조하기 전에 사전 점검 거부 항목을 무조건 추가한다. 현재 저장·표시하는 능력별 수준도 선언과 자기 시뮬레이션까지다. 이 PC에서 검증된 벤치 실행을 성공으로 구분하려는 자동화는 0을 받을 수 없다. 실장비 증거가 없는 이 PC에서 거부되는 동작 자체는 정상이다.  
   근거: 설계 7장 종료 코드, 설계 16장 UC-7.3의 손 검증 수준과 실장비 검증 구분, TYP-10.  
   확인: 코드를 읽음. 벤치와 시뮬레이션 공통인 무조건 거부 분기를 확인했다. 시뮬레이션에서 옵션을 붙여 사전 점검 거부와 종료 코드 2도 확인했다.

FR-ALL-13 [주요] [UX] 첫 실행 전 위험 줄이 많으면 키보드로 목록 끝까지 검토할 수 없다  
   위치: crates/hbs_view_run/src/review.rs:56, crates/hbs_view_run/src/review.rs:82, crates/hbs_view_run/src/review.rs:95  
   실패 방식: 수락한 변경 줄이 180px 목록 높이를 넘으면 나머지 줄이 보이려면 목록을 스크롤해야 한다. Tab은 「확인하고 실행」과 「취소」 사이만 이동하고 목록에 초점·선택·페이지 이동 조작이 없다. 키보드 사용자에게는 확인 대상 전부를 읽고 결정할 경로가 없다.  
   근거: UI-10, AST-9, docs/interfaces/hbs_runs.md:55.  
   확인: 코드를 읽음. 가상 목록, 확인 창의 포커스 두 개와 키 처리 경로를 확인했다.

FR-ALL-14 [주요] [UX] 긴 AI 응답은 대화 패널에서 끝까지 읽을 수 없다  
   위치: crates/hbs_view_conversation/src/lib.rs:394, docs/manual/README.md:2124  
   실패 방식: 한 응답에 설명이나 진단이 여러 줄이면 제목과 본문을 합친 64px 행 바깥의 글이 숨겨진다. 목록 스크롤은 다음 메시지로 이동할 뿐이고 같은 메시지를 펼치거나 전문을 여는 조작은 없다. 답의 뒷부분에 있는 근거나 지시를 읽을 수 없다.  
   근거: docs/spec/ux.md §8의 대화, 설명서 「대화 기록」 및 「AI 도우미와 구조 편집」의 알려진 한계.  
   확인: 코드를 읽음. 행의 고정 높이와 overflow_hidden, 이 행에 제공되는 조작을 확인했다. 실제 글꼴별로 몇 줄이 보이는지는 소유자 확인 필요.

FR-ALL-15 [주요] [부족] 단계 카드에서 동작별 시간 창의 시작과 구간을 비교할 수 없다  
   위치: crates/hbs_view_steps/src/rows.rs:642, crates/hbs_view_steps/src/rows.rs:681, crates/hbs_view_steps/src/view.rs:876  
   실패 방식: 한 step에 시작 지연과 길이가 다른 관찰 창 둘을 두고 단계 카드를 펼치면 개별 창의 속성이 글로 나온다. 동작을 기준으로 시작 표식, 실제 구간, 길이 칩을 나란히 그리는 창 레인이 없어 두 창이 언제 겹치는지 카드에서 읽을 수 없다.  
   근거: EDT-3, 설계 6장 §6.10, 설계 16장 UC-3.3. 설명서도 이 그림이 빠져 있음을 명시한다(docs/manual/README.md:3468).  
   확인: 코드를 읽음. 계획에서 준비하는 창 행과 카드의 렌더 경로를 대조했다.

FR-ALL-16 [주요] [부족] 벤치 패널은 새 채널 보고를 받은 직후에도 관측값의 나이를 제시할 수 없다  
   위치: crates/hbs_view_bench/src/rows.rs:102, crates/hbs_view_bench/src/rows.rs:159, crates/hbs_view_bench/src/rows.rs:185, crates/hbs_wire/src/control/bench.rs:97  
   실패 방식: 채널에 관측값이 있는 스냅샷을 받아도 접속점·장비·채널 행에는 「나이 알 수 없음」이 고정된다. 채널 보고와 표시 경로에서 마지막 관측 시각을 전달하지 않으므로 작업자는 이 상태값이 얼마나 오래된 것인지 판별할 수 없다. 이 표시는 모르는 값을 정직하게 드러내지만 관측값이 언제 나온 것인지는 보여 주지 못한다.  
   근거: 설계 10장 벤치 패널의 접속점·장비·채널 행, docs/spec/ux.md §3의 출처·시계 구분.  
   확인: 코드를 읽음. 벤치 관측 보고의 필드와 행 생성 경로를 확인했다.

FR-ALL-17 [주요] [부족] 팩 관리자는 설계에 있는 ZIP 설치 입력을 모두 거부한다  
   위치: crates/hbs_files/src/executable_pack.rs:28, crates/hbs_cli/src/packs/management.rs:270, docs/manual/README.md:1913  
   실패 방식: 같은 매니페스트와 파일을 가진 정상 팩을 ZIP으로 전달하면 내용을 확인하기 전에 확장자와 파일 종류만으로 압축 입력 미지원을 돌려준다. 사용자가 외부에서 풀어 폴더로 다시 지정해야 한다. UI와 CLI가 공유하는 현재 파일 계약은 이 제한을 명시한다.  
   근거: 설계 16장 UC-5.8의 폴더·ZIP 설치와 ZIP fixture. docs/interfaces/hbs_files.md:1127과 현재 설명서는 폴더 입력만 약속한다. 상위 사용 사례와 현재 제품 범위의 차이다.  
   확인: 코드를 읽음. 설치용 파일을 읽는 공통 진입점의 ZIP 분기와 팩 관리 요청의 호출부를 확인했다.

FR-ALL-18 [주요] [결함] 영어 CLI에서 프로그램이 만든 거부 사유가 한국어로 섞여 나온다  
   위치: crates/hbs_files/src/limits.rs:107, crates/hbs_files/src/limits.rs:161, crates/hbs_cli/src/text.rs:94, crates/hbs_cli/src/run.rs:443  
   실패 방식: 영어 기본 설정에서 입력 상한을 1바이트 넘기면 영문 오류 뒤에 「쓸 수 없음(입력 한도): 크기 …」가 붙는다. `--require verified`의 사전 점검 거부에도 「3단계에는 실장비 검증 증거가 없음」이 붙는다. 두 문구는 프로그램이 생성하며 OS 메시지나 드라이버 원문이 아니다. 영어를 선택한 사용자가 이유까지 영어로 읽을 수 있어야 한다.  
   근거: UI-14, ACC-7.5, ADR 0037. ACC-7.5가 적은 엔진 산문의 한계와 별개로 파일 입력 한도에서도 재현된다.  
   확인: 시험이나 명령을 돌림(2,097,153바이트의 `.hbt`에 `hbs fmt --check`와 `hbs check`, 정상 예제에 `hbs run ... --simulated --require verified`를 실행했다. 모두 2였고 stderr에서 한·영 혼용을 확인했다. `--lang en`과 `--lang ko`를 명시해 큰 입력을 다시 검사했을 때도 입력 한도 사유는 양쪽 모두 한국어였다)

FR-ALL-19 [주요] [결함] 예제 생성 도중 쓰기에 실패하면 같은 부모 폴더에서 다시 시작할 수 없다  
   위치: crates/hbs_workspace/src/example.rs:24, crates/hbs_workspace/src/example.rs:44, crates/hbs_workspace/src/example.rs:51  
   실패 방식: 예제 폴더를 만든 뒤 두 번째 이후 파일 쓰기나 동기화가 실패하면 앞서 만든 파일과 최종 이름의 폴더가 남는다. 사용자가 저장 공간 등의 원인을 해소하고 같은 부모를 선택해 다시 생성해도 폴더가 이미 있어 첫 단계에서 실패한다. 이때 불완전한 예제는 열고 실행할 수 있는 완성된 프로젝트와 같은 이름을 갖는다.  
   근거: 설계 16장 UC-3.1과 설명서 「예제 프로젝트」의 처음 실행 흐름, 기존 폴더를 덮어쓰지 않는 계약.  
   확인: 코드를 읽음. 네 파일을 최종 폴더에 차례로 만들고 첫 오류에서 반환하는 경로와 재시도 시 create_dir 동작을 확인했다. 저장 공간 고갈을 유도하지 않았다.

FR-ALL-20 [경미] [UX] 카드를 옮긴 뒤 어느 줄의 소속이 바뀌었는지 표시되지 않는다  
   위치: crates/hbs_view_steps/src/view.rs:636, crates/hbs_view_steps/src/view.rs:934  
   실패 방식: 주석·빈 줄이 붙은 카드를 옮겨 소속이 달라지면 편집 결과에는 해당 줄의 식별자가 들어 있다. 카드 화면은 「소속 바뀜: N줄」만 표시해 사용자가 원문에서 직접 대상 줄을 찾아야 한다. 들여쓰기만 바뀐 줄도 같은 방식으로 개수만 보인다.  
   근거: EDT-9, 설계 6장 §6.10의 reparented 보고, docs/manual/README.md:3468.  
   확인: 코드를 읽음. 구조 편집 결과를 보관하는 프레임과 사용자가 보는 문자열을 대조했다.

FR-ALL-21 [경미] [UX] 팩 관리 단추가 꺼진 이유가 특정 상태에서 모두 사라진다  
   위치: crates/hbs_view_packs/src/manager.rs:256, crates/hbs_view_packs/src/manager.rs:306, crates/hbs_view_packs/src/manager.rs:673  
   실패 방식: 초기화된 관리자에 절대 폴더 경로만 적으면 「검사」는 켜지고 「설치」 등은 앞선 검사 결과가 없어 꺼진다. 각 조작의 거부 이유는 계산했지만 하나의 표시 자리에는 이 상태에서 「검사」의 이유만 고른다. 활성 단추에는 거부 이유가 없으므로 먼저 검사해야 한다는 설명이 나오지 않는다.  
   근거: AGENTS.md §2.7, docs/spec/ux.md §3의 「쓸 수 없음(이유)」, 설계 16장 UC-5.8.  
   확인: 코드를 읽음. 조작별 가용성, 표시할 이유의 선택 및 단추 렌더를 대조했다.

FR-ALL-22 [경미] [UX] 명령 팔레트에서 실제로 쓸 수 있는 단축키를 찾기 어렵다  
   위치: crates/hbs_shell/src/shell_palette.rs:283, crates/hbs_shell/src/shell_palette.rs:480, docs/manual/README.md:3464  
   실패 방식: 「테스트 형식 전환」을 팔레트에서 찾으면 실행할 수 있지만 행에 Ctrl+Alt+V가 뜨지 않는다. 단축키를 표시하는 대상이 탭 명령 넷과 일부 상태의 디버그 명령 여섯으로 한정된다. 사용자는 명령을 찾아도 그 자리에서 다음번에 쓸 키를 알 수 없다.  
   근거: docs/spec/ux.md §2.1.2 「줄에 그 명령의 키가 보인다」, Zed 참고서 §10.3, 설명서 「명령 팔레트」.  
   확인: 코드를 읽음. 키 문자열을 만드는 분기와 설명서의 실제 키를 대조했다.

FR-ALL-23 [경미] [UX] 첫 정지의 응답을 기다리는 동안 실행 패널의 정지 단추가 계속 켜져 있다  
   위치: crates/hbs_view_run/src/panel.rs:171, crates/hbs_runs/src/control.rs:325, docs/manual/README.md:3466  
   실패 방식: 디버그가 아닌 실행에서 첫 정지를 누른 직후 응답 전에 다시 누르면 단추는 활성 상태인데 모델은 「정지가 이미 요청됨」만 돌려준다. 이 두 번째 클릭으로 안전 순서를 시작하지 않는다. 첫 정지가 받아들여진 뒤 다시 눌러야 실제 두 번째 정지가 된다. 화면에서 이 두 시점을 구분하기 어렵다.  
   근거: docs/interfaces/hbs_runs.md의 정지 한 번에 하나 규칙, docs/spec/ux.md §7, 설명서 「정지와 두 번째 정지」.  
   확인: 코드를 읽음. 정지 요청 대기 상태에서 모델의 거부 조건과 패널 단추가 켜지는 조건을 대조했다.

FR-ALL-24 [경미] [UX] 같은 파일 안의 AI 제안 조각을 검토 목록에서 구별할 수 없다  
   위치: crates/hbs_assist/src/review_state.rs:169, crates/hbs_view_review/src/lib.rs:75, crates/hbs_view_review/src/lib.rs:210  
   실패 방식: 한 파일에서 위험 분류까지 같은 두 조각을 받으면 목록 두 행이 같은 파일명과 같은 첫 주석으로 보인다. 줄 위치나 조각 제목이 없어 각각을 선택해 상세 변경 전·후를 읽어야 원하는 조각을 찾을 수 있다.  
   근거: 설계 16장 UC-6.2·6.3의 step 단위 선택·개별 수락, 설명서 「검토」의 알려진 한계.  
   확인: 코드를 읽음. 파일별 이름을 행에 복사하는 곳, 목록의 두 표시 필드, 선택 뒤의 상세 표시를 확인했다.

FR-ALL-25 [경미] [UX] 분석 도중 연 구조 편집 창은 분석이 끝나도 열리지 않는다  
   위치: crates/hbstudio/src/assembly_author.rs:60, crates/hbstudio/src/assembly_author.rs:77, docs/manual/README.md의 「AI 도우미와 구조 편집」  
   실패 방식: 큰 .hbt를 연 직후 구조 편집을 실행하면 분석 데이터가 아직 없어 「찾는 중」만 표시되고 열기 요청이 끝난다. 분석 완료 사건은 이 요청을 이어서 처리하지 않는다. 사용자는 기다린 뒤 자신이 같은 명령을 다시 실행해야 한다는 점을 안내에서 알 수 없다.  
   근거: UI-15의 명령을 치지 않는 작성 흐름, 설명서 「구조 편집」의 분석 대기 한계.  
   확인: 코드를 읽음. 분석 오류 시 알림을 내고 반환하는 경로와 창 생성이 가능한 조건을 확인했다.

FR-ALL-26 [경미] [제안] 창 없이 테스트 원본을 CSV와 .hbt 사이에서 변환하는 CLI 명령이 없다  
   위치: crates/hbs_cli/src/command.rs:195, crates/hbs_cli/src/command.rs:267, docs/manual/README.md의 테스트 파일 가져오기와 내보내기  
   실패 방식: GUI에서 가능한 테스트 파일 변환을 빌드 작업이나 여러 파일에 적용하려 해도 `hbs.exe`에 대응하는 하위 명령이 없다. `export --format csv`가 받는 입력은 실행 기록 폴더다. GUI에서의 양방향 변환과 기록 CSV 내보내기는 각각 동작한다.  
   근거: 문서 없음(제안). FR 검토 흐름 8이 확인을 요청했다. UI-16과 ACC-7.7은 GUI의 양방향 변환을 요구한다.  
   확인: 시험이나 명령을 돌림(`hbs csv`는 알 수 없는 명령으로 2였다. CLI 명령 분기, 기록 내보내기 성공, 창 없는 GUI 조립 시험의 파일 변환을 함께 대조했다)

## 잘 되어 있는 것

- 환영 예제 하나로 검사·계획·가상 시계 실행·기록 내보내기가 이어진다. 같은 예제의 기대 문자열을 바꾸면 실패 판정과 종료 코드도 바뀐다. 영어·한국어 명시 실행은 각각 해당 언어로 판정을 냈다.
- 형식 변환은 원문과 파생 보기를 구분한다. 키보드로 만든 한국어·영어 시나리오는 같은 바이트가 되었고, 변환을 거부하는 경우와 기존 파일 덮어쓰기 방지는 창 없는 조립 시험으로 확인할 수 있다.
- 기록이 끝나기 전에 멈춘 경우와 마지막 사건 한 줄 자체가 잘린 경우를 구분한다. JUnit에 실행 오류를 남기거나 해당 행의 손상을 알려 불완전한 실행이 통과처럼 보이지 않는다.
- 장비 상태와 사용자의 클릭을 구분한다. 정지 응답 대기 중의 추가 클릭은 엔진에 보내지 않고, 엔진 상실 뒤 남은 채널은 사람의 재검토를 요구한다. 팩 허용에서도 취소하거나 오래된 확인으로는 허용이 발행되지 않는 조립 시험이 있다.

## 확인하지 못한 것

- 실제 창에서의 한글 IME 조합, DPI·창 크기별 잘림과 대비, 초점 표시, 시스템 파일 대화상자 및 미세한 조작 지연은 소유자 확인 필요. 키보드·레이아웃에 관한 지적은 창 없는 시험 또는 뷰의 포커스·배치 코드에서 확인한 범위다.
- COM·HID·네트워크·벤더 DLL·실제 DUT를 통한 검증, 실제 무장과 정지·안전 동작의 물리적 결과, 실제 드라이버의 능력별 검증 수준은 소유자 확인 필요. 시뮬레이션과 시험 상대에서 관찰한 결과만 실행 근거로 썼다.
- 실제 AI 서비스의 로그인·왕복·취소, 기계 전역 저장소에 쓰는 팩 설치·허용·장비 설정 명령, 전체 gate는 실행하지 않았다. 관련 확인은 각본 상대·격리 시험 및 제품 코드에 한정한다.
- 편집기 두 개의 저장 충돌, 닫기 중 편집, 제안 수락 후 프로세스 재시작, 끝난 디버그 프레임의 잔류는 제품의 이벤트·데이터 경로를 읽어 확인했다. 실제 데스크톱에서의 재현과 타이밍 측정은 수행하지 않았다.

REVIEW FR-ALL 39564011 findings=26
