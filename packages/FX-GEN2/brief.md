# FX-GEN2 멀티 프로필: 실행 쪽과 명령줄의 남은 것

## 문제

FX-GEN이 범용성 판단을 명령줄의 검사와 계획에서 고쳤다. 실행과 기록 쪽은 범위 밖이라 남겼다(`packages/FX-GEN/report.md`의 "리드에게 요청" 1·2·4). 그 밖에 FX-GEN-W와 FX-CLI3, FX-MRG2가 명령줄 쪽에 남긴 것이 있다.

| 지적 | 판단 | 지금의 실패 방식 |
|---|---|---|
| FX-GEN 요청 1 | D-20의 선택 몫 | `--test`·`--tag`로 고르지 않은 테스트만 쓰는 역할을 실행 프로필이 선언하지 않으면, 계획이 그것을 오류로 본다. 선택이 적재 요청(`run.rs`의 `loader::Request`)을 거쳐 계획까지 오지 않기 때문이다 |
| FX-GEN 요청 2 | D-22의 기록 몫 | 기록 머리는 절차 파일을 하나만 적는다. 그래서 계획이 먼 층의 절차 파일이나 절차 파일이 import한 파일의 줄을 돌리면, `hbs run`이 「쓸 수 없음」으로 멈춘다(적재기의 `unlisted_procedures`, 종료 2) |
| FX-GEN 요청 4 | D-27의 `[var]` | 프로필 상속에서 `[var]`이 키 단위로 합쳐지지 않는다. 지금은 층 전체가 바뀐다 |
| GEN-X-05의 명령줄 몫 | - | `hbs check`가 벤치 파일에 남은, 지운 DUT 프로필의 이름을 진단하지 않는다. 작업공간 쪽은 FX-GEN-W가 한다 |
| FX-MRG2 요청 1의 쓰는 쪽 | - | 기록 머리의 입력 경로만 보고는 뿌리에서 쓴 상대 경로인지 받은 글 그대로인지 알 수 없다. 그래서 결과 화면이 기록과 문서를 대어 보지 못하는 경우가 남는다. 읽는 쪽은 FX-UI2e가 한다 |
| FX-GEN-W 요청 1 | - | 명령줄 적재기(`hbs_cli.md` 20.4의 A6·A8·A10)와 작업공간이 같은 입력 조립 규칙을 따로 적는다. 두 구현이 갈라질 수 있다 |
| FX-GEN-W 요청 2 | - | `hbs_plan::Listed::NotLoaded.reason`이 한 언어의 글이라, 두 언어 진단 안에 한 언어 원인이 섞인다 |
| FX-ENG3 요청 5 | 판단 2를 넓힘 | 사전 점검의 줄 검사가 계획 전체를 본다. 그래서 고르지 않은 테스트의 코드 명령이나 쌍둥이 항목이 없는 멤버가 고른 테스트를 막을 수 있다. 엔진의 맞춤은 FX-ENG3이 이미 적용 범위만 보게 했다 |
| FX-ENG3 요청 2·3·4 | - | `hbs_cli/src/text.rs`의 `UnsupportedCause::DerivedReading` 글이 낡았다. 지금 글은 「이 판의 엔진은 파생 읽기를 읽지 않는다」인데, 이제 이 갈래는 추출기가 읽지 못하는 선언에만 선다. `hbs_cli.md` 20.5의 2에 `model-name-unknown`이 없다. `hbs_record.md` 5.2에 파생 읽기 실패의 `value`가 원문이라는 것이 없다 |
| FX-DOC1 요청 6b | - | 목록 프로필의 값 진단(`limit-exceeded`, `range-exceeded` 등)의 글에 프로필 이름이 없다. 이름은 데이터에만 있다. `hbs_cli/src/diagnostic.rs` 주석의 전제는 `dut-value-missing`에만 맞는다 |
| FX-DOC1 요청 6f | - | `hbs plan`이 고정 팩 문제를 종료 코드로 세지 않는다. 고정 팩만 깨진 경우 `check`는 1, `plan`은 0이다. 계약 20.6은 같다고 적는다 |
| FX-DOC1 계약 | - | `hbs_cli.md`의 낡은 절이 있다: 8.1 `Missing`의 옛 명령 목록, 8.5, 3.1~3.3의 옛 `run` 사용법과 `NotSupportedYet`, 20.3의 `check` 선택지, 「기록 내보내기(계약 50)」의 「내보내기 판 1」 |
| FX-CLI3 요청 2 | - | 시작이 거부될 때, 함께 쌓인 실행의 진단 줄이 stderr에 나오지 않을 수 있다. `run_bridge.rs`의 `poll_output`이 시작 결과를 진단보다 먼저 주기 때문이다 |
| FX-CLI3 요청 4 | - | `CliError::ExpectedChain.detail`이 콘솔 언어 하나로 지은 글이라, 두 언어 거부 글 안에 한 언어 세부가 섞인다 |

## 목표

위 실패 방식이 나오지 않는다. 판단대로 계약 문서가 바뀐다.

## 필독

- `AGENTS.md`
- `D:\hbstudio-wt\coord\packages\FR\fix-common.md`(공통 규칙). 계약 문서의 절은 파일 끝에 붙이지 않는다.
- `D:\hbstudio-wt\coord\packages\FR\judgment.md`의 8절(D-20, D-22, D-27), 9절의 FX-GEN2 행
- 보고:
  - `packages/FX-GEN/report.md`(설계 결정, 요청 1·2·4)
  - `packages/FX-GEN-W/report.md`(요청 1·2·4, 설계 결정)
  - `packages/FX-MRG2/report.md`(요청 1)
  - `packages/FX-CLI3/report.md`(요청 2·4)
  - `packages/FX-STOP/report.md`(기록 판 2와 입력 경로)
  - `packages/FX-ENG3/report.md`(요청 2~5), `packages/FX-ENG4/report.md`
  - `packages/FX-DOC1/report.md`("코드와 명세의 어긋남", "범위 밖이라 고치지 않은 것")
- 검토 원문: `GEN-X\review.md`(GEN-X-02, 04, 05), `GEN-C\review-GEN-R.md`(GEN-R-4, 5), `GEN-C\review-GEN-V.md`(GEN-V-06, 08)
- 설계 2장, 6.9절, 7장(기록)
- `docs/interfaces/hbs_cli.md`(20절, 22절), `hbs_record.md`, `hbs_files.md`, `hbs_bench.md`(17·24·25절), `hbs_plan.md`

## 판단 (주도 세션)

1. **선택(D-20).**
   - `--test`·`--tag` 선택이 계획까지 온다.
   - 적용 범위는 `duts`, `needs`, 선택의 셋이다.
   - 고르지 않은 테스트만 쓰는 역할은 오류가 아니다. 고르지 않은 테스트는 건너뜀으로도 보이지 않는다. 고른 것이 아니기 때문이다.
2. **기록 머리의 절차 파일(D-22).**
   - 기록 머리는 실행에 쓰인 절차 파일을 모두 싣는다. 실행 프로필 사슬의 층마다의 절차 파일과 그 import 닫힘이고, 다이제스트가 함께 실린다.
   - 그 뒤 적재기의 `unlisted_procedures` 멈춤을 지운다.
   - 기록 판을 올려야 하면 올린다. 접기는 앞의 판을 모두 받는다. 판 1·2 기록을 지금처럼 접는 시험이 남는다.
3. **입력 경로의 뿌리 표시(FX-MRG2 요청 1).** 기록 머리의 입력마다 그 경로가 프로젝트 뿌리에서 쓴 상대 경로인지, 받은 글 그대로인지 싣는다. 2의 판 올림과 함께 한다.
4. **`[var]`(D-27).**
   - 키 단위로 합친다. 가까운 층의 같은 키가 이긴다.
   - 함께 바꿀 기대: 설계 6.9 오류 말뭉치(`fixtures/s2/errors/cycle.hbt`, `boot.messages`), `fixtures/s7/diagnostics/boot.en.messages`, `hbs_bench`의 `fixtures::dut_ecu_b`, `hbs_workspace/tests/derived/layers.rs`, 그것을 읽는 `hbs_plan`·`hbs_cli`·`hbs_script` 시험이다. 기준 파일은 손으로 쓴다.
   - 설계 6.9의 `ecu_b` 예시는 문서 꾸러미가 고친다. 바뀐 기대와 이유를 보고에 적는다.
5. **GEN-X-05.** 진단의 코드, 글, 규칙은 `packages/FX-GEN-W/report.md`의 "리드에게 요청" 4 그대로다.
6. **FX-CLI3 요청 2·4.** 진단 줄은 시작 거부와 함께 반드시 stderr에 나온다. 그 뒤 `control::start_refusals_carry_the_engines_words_in_both_languages`의 stderr 대조를 엄격하게 한다. 사슬 거부의 세부는 두 언어다.
7. **입력 조립을 한 함수로(FX-GEN-W 요청 1).**
   - A6·A8·A10의 입력 조립을 N 차선의 함수 하나로 둔다. 조립하는 것은 층별 절차 파일과 그 닫힘의 자리, `Listed`, `ProcedureLayers`, 팩 그룹 도달 범위다. 자리(`hbs_plan`이나 `hbs_files`)는 네가 정한다.
   - 파일 읽기는 함수 인자로 받아 순수하게 둔다.
   - 명령줄이 그것을 부른다. 작업공간이 그것으로 옮기는 것은 뒤의 FX-GEN-W2가 한다. 그러니 작업공간이 쓸 수 있는 꼴로 둔다.
8. **목록 프로필의 이유를 두 언어로(FX-GEN-W 요청 2).** `Listed::NotLoaded.reason`이 두 언어 글을 지닌다. 공개 표면을 바꾸면 `hbs_workspace`의 컴파일이 깨지지 않게 넓힌다. 깨질 수밖에 없으면 그 자리를 보고한다.
9. **사전 점검의 적용 범위(FX-ENG3 요청 5).** 사전 점검의 줄 검사도 실행이 적용하는 부분만 본다. 범위는 엔진 맞춤과 같다: 고른 테스트 가운데 건너뛰지 않은 것과 그 파일의 `setup`·`teardown`. 1의 선택과 함께 한다.
10. **FX-ENG3 요청 2·3·4.** 위 표대로 글과 계약 문서를 고친다.
11. **FX-DOC1 요청 6b·6f와 계약.** 목록 프로필 진단의 글이 그 프로필 이름을 말한다. 데이터는 그대로다. `hbs plan`도 고정 팩 문제를 센다. `hbs_cli.md`의 낡은 절을 지금 동작에 맞춘다.
12. **낡은 문장(FX-SIMCMD 요청 1).** `hbs_plan.md` 6.2.1절의 "`hbs run --simulated`는 지금 `Simulated { model }`로 부른다 … `code-host-unavailable`이다"를 `hbs_cli.md`의 「시뮬레이션 실행의 `host_only` 코드 명령」 절을 가리키게 고친다.

## 범위

- 범위 파일의 경로다.
- 이 꾸러미는 FX-ENG3·FX-ENG4·FX-GEN-W 뒤에 그 결과 위에서 시작한다.
- 같은 때 FX-END가 `hbs_cli/src/output.rs`와 `text.rs`의 끝 낱말, `hbs_record`의 끝 줄과 접기를 고칠 수 있다. 이 꾸러미가 `text.rs`에 글을 더할 때는 새 함수로 더하고, 끝 낱말의 자리는 고치지 않는다.
- 같은 때 FX-SIMCMD가 `hbs_cli`의 시뮬레이션 세션과 코드 명령(`run.rs`의 시뮬레이션 대상 허락, `session.rs`, `engine_control.rs`)을 고칠 수 있다. 같은 때 FX-BENCH가 `hbs_cli/src/bench/`를 고칠 수 있다. 이 꾸러미는 그 자리를 고치지 않는다. `run.rs`에서는 선택과 적재 요청만 고친다. `tests/fx_gen`에서는 `procedures` 칸과 선택 칸만 바꾼다.
- 새 명령줄 시험은 `crates/hbs_cli/tests/fx_gen/` 아래의 새 하위 모듈로 둔다. `tests/hbs_cli.rs`의 `mod` 줄은 고치지 않는다. 같은 때 FX-SIMCMD, FX-BENCH, FX-END가 그 파일에 줄을 더한다.

## 수용 기준

공통 규칙 4절. 더해서:

1. `fixtures/s8/multi_profile/`의 `procedures` 칸(먼 층의 절차와 import한 절차)이 `hbs run --simulated`에서 돌고, 기록 머리가 쓰인 절차 파일을 모두 싣는다.
2. 고르지 않은 테스트만 쓰는 역할이 있는 파일에서 `--test`로 다른 테스트를 고르면 check 0, run 0이다.
3. 판 1·2 기록을 접는 시험이 남고, 새 판의 손 기준 기록이 있다.

## 보고

`D:\hbstudio-wt\coord\packages\FX-GEN2\report.md`
