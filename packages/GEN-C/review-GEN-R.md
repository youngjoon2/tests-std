# GEN-R 검토
- tree: 39564011ee8202f2904c0059cf4ccd29016b61b4 | lens: GEN-R | reviewer: claude

## 수행한 검증

- 지시의 새 절 "범용성의 뜻"(소유자 정의, 커밋 7bf27437)을 중심에 두었다. 볼 차례는 DUT 타입 더하기·빼기, 멀티 프로필, 명령 셋의 공통과 차이, 화면이고, 장비 타입 확장은 그다음이다.
- 읽은 것
  - `AGENTS.md`와 설계 README, 0~7장, 11장, 13장, 14장.
  - `requirements.md`의 DUT·CHK 행과 계약 문서: `hbs_catalog.md` 16·17·23·26절, `hbs_bench.md` 2~5·16~24·32절, `hbs_sim.md` 3~7절, `hbs_schema.md` 4.6절, `conformance.md`, `demo-pack.md`. `hbs_plan.md`, `hbs_cli.md`, `hbs_workspace.md`, `hbs_record.md`는 해당 절만 읽었다.
  - `packs/std/` 전부, `templates/`의 SCPI·Modbus 템플릿.
  - 설명서의 목차, 상태 표시줄, 실행 설정, 결과, 내보내기, 설정 항목, 한계 장.
- 코드로 따라간 것
  - `hbs_cli` loader(A6, A8, A10)와 `hbs_workspace` derived·completion·form의 목록 프로필·절차 파일 적재.
  - `hbs_plan`의 expand·head·roles·value(절차 풀이, 목록 프로필 검사, `uses` 묶음, import 이름 공간).
  - `hbs_engine` arming·guard·session의 그룹 이름 분기, `hbs_driver_std` format(값 철자와 해석).
  - `hbs_record` export, `hbs_view_results`의 이력·머리 행, `hbs_bench` manifest의 이름공간 규칙, 상한 상수.
  - 제품 코드 전체에서 타입·역할·팩 이름 글자를 훑었다. 시험 모듈은 뺐다.
- FR의 지적(FR-X, FR-C 여섯, FR 판정)과 겹치는지 대조했다. 겹치는 것(FR-FNA-13, 14, 19, FR-FNB-30, FR-UXB-9, FR-UXA 재시작 선택)은 적지 않았고, 이어지는 곳에만 번호로 가리켰다.
- cargo, gate, `hbs.exe`는 돌리지 않았다(지시대로). 아무 파일도 쓰지 않았다.

## 실습 결과 (GEN-V, GEN-X)

해당 없음(GEN-R 렌즈). 아래 GEN-R-1, 2, 3, 4는 실습이 돌려서 확인하기 좋은 후보다.

## 지적

GEN-R-1 [주요] [결함] `duts`에 둘 이상을 적은 테스트의 `call dut.<이름>`은 명령줄과 앱 모두에서 언제나 `unresolved`로 거부된다
   위치: `crates/hbs_cli/src/loader.rs:1070-1075`, `crates/hbs_workspace/src/derived.rs:508-533`, `crates/hbs_workspace/src/form.rs:186-189`(목록 프로필은 늘 `procedures: None`), `crates/hbs_plan/src/expand.rs:376-400`(`procedure_in_listed`: `procedures`가 `None`이면 그 프로필에 `unresolved`), `crates/hbs_plan/src/kind.rs:328-331`, `crates/hbs_cli/src/diagnostic.rs:77-79`
   실패 방식:
   - 입력: `ecu_a`와 `ecu_b`가 각자 자기 절차 파일에 `group boot`를 둔다. 테스트는 `duts ecu_a ecu_b`와 `call dut.boot psu=main`이다.
   - 관찰(코드): 어느 프로필로 check, plan, run을 해도 다른 쪽 목록 프로필의 절차 파일은 읽히지 않는다. 그래서 호출 줄에 `unresolved`가 서고 계획이 거부된다(종료 2).
   - 글은 「레지스트리나 타입에 이 이름이 없다」로, 원인을 레지스트리 탓으로 돌린다. 명령줄은 `limit: None`인 `Profile` 데이터의 프로필 이름을 붙이지 않으므로, 어느 프로필에 없다는 것인지도 보이지 않는다.
   - 기대: 같은 이름의 절차를 프로필마다 다르게 구현하는 길(소유자 정의 4)이 `duts`와 함께 돈다. 목록 프로필은 자기 절차 파일에 그 그룹이 있는지로 본다.
   - 계약이 서로 어긋난다. `hbs_cli.md` 20.4 A8과 `hbs_workspace.md`(1577행)는 "목록 프로필의 절차 파일은 읽지 않는다"고 하고, `hbs_plan.md` 4.10의 7·14·20은 그 파일로 `call dut.`를 본다.
   - FR 판정 D-7의 방향을 따르려 해도 A8을 바꿔야 한다. 이 조합을 쓰는 fixture도 없다. `fixtures/s2/example`의 두 프로필에는 `procedures`가 없고, `hbs_plan` 시험은 `procedures: None`인 목록 프로필의 `unresolved`를 기대값으로 박아 두었다(`tests/scenarios/binding/expansion/mod.rs:411-440`).
   - 지금 돌아가는 길은 `duts`를 쓰지 않고 `needs <기능>`으로 적용 범위를 정하는 것뿐이다.
   근거: 설계 6.8절("`duts`의 모든 프로필에 그 그룹이 있어야 한다"), 소유자 정의 4, `hbs_plan.md` 4.10의 7·20, FR 판정 D-7
   확인: 코드를 읽음

GEN-R-2 [주요] [범용성] 프로필 전용 역할을 쓰는 테스트는 같은 파일의 공통 테스트와 함께 둘 수 없다
   위치: `crates/hbs_plan/src/roles.rs:62-120`(파일의 `uses` 줄을 실행 프로필에 테스트와 상관없이 묶음, 112행 `role-undeclared`), `hbs_plan.md` 4.1(278행), 설계 6.4절의 파일 문법(`uses`는 파일 머리)
   실패 방식:
   - 입력: 한 파일에 공통 테스트 `Boot`와 디버거가 있는 보드 전용 테스트 `Flash`(`duts ecu_a`, 또는 `needs debug`)가 있다. `Flash` 때문에 파일 머리에 `uses debugger probe`가 있다. 디버거 역할이 없는 `board_c`로 돌린다.
   - 관찰: `Flash`는 건너뛸 테스트인데도 `uses` 줄이 `role-undeclared`(오류)를 받는다. 그래서 파일 전체가 거부되고 `Boot`도 돌지 않는다. `uses … needs <그룹>`이 그 프로필 역할에 없는 그룹을 적어도 같다(`group-missing`).
   - 기대: 적용되지 않는 테스트만 쓰는 역할은 그 프로필의 실행을 막지 않는다. 아니면 설계가 "역할 집합이 다른 DUT 타입은 파일을 나눈다"를 규칙으로 밝힌다.
   근거: 소유자 정의 4("프로필별로 명령어셋은 다른 부분이 있을 수 있고"), 설계 6.7절(`duts`·`needs`는 건너뜀과 이유)
   확인: 코드를 읽음

GEN-R-3 [주요] [범용성] 목록 프로필에 대한 정적 검사가 역할을 보지 않아, 한 프로필로 검사를 지나도 다른 프로필에서 거부된다
   위치: `crates/hbs_plan/src/roles.rs`(목록 프로필을 쓰지 않음), `crates/hbs_plan/src/value.rs`와 `head.rs:474-`(목록 프로필 검사는 `$dut` 값과 `call dut.`뿐)
   실패 방식:
   - 입력: `duts ecu_a board_c`인 테스트가 `uses debugger probe`를 쓴다. `board_c`에는 `probe`가 없거나 타입이 다르거나 `needs`의 그룹이 없다.
   - `hbs check … --dut ecu_a.dut.toml`과 앱의 문제 패널(문맥 `ecu_a`)은 아무 진단도 내지 않는다. `board_c`로 돌리면 그때 `role-undeclared`, `role-type-mismatch`, `group-missing`으로 거부된다.
   - 기대: `$dut` 값처럼 목록의 모든 프로필에 대해 역할의 존재, 타입, 그룹을 그 프로필 이름과 함께 본다.
   - DUT 타입 사이에서 가장 흔히 다른 것이 역할 집합이다. FR-FNA-13은 `$dut` 값의 한계와 타입을 다뤘고, 역할은 다루지 않았다.
   근거: 설계 6.7절("정적 검사는 목록의 모든 프로필에 대해 돈다"는 `$dut` 값만 적었다), CHK-6, 소유자 정의 4("섞이거나 조용히 지나가지 않는가")
   확인: 코드를 읽음

GEN-R-4 [주요] [범용성] 절차 파일은 `import`를 쓸 수 없고 통째로만 물려받는다. "공통 절차 + 프로필별 교체"를 표현할 수 없다
   위치: `crates/hbs_cli/src/loader.rs:666-697`(절차 파일의 `imports: Vec::new()`, 696행), `crates/hbs_workspace/src/derived.rs:113`(`SourceFile::new`, import 없음), `crates/hbs_plan/src/expand.rs:200-215`, `269-281`, `crates/hbs_cli/src/loader.rs:601`(팩 그룹 명령 파일도 같다), `hbs_bench.md` 17절(`procedures`는 스칼라)
   실패 방식:
   - 입력: `ecu_b.proc.hbt`가 `import 'common.proc.hbt'`로 공통 그룹을 들여오고 `boot`만 자기 것으로 둔다.
   - 관찰: 적재기가 절차 파일의 import 목록을 비워 넘긴다. 절차 그룹 안에서 한 조각 이름을 부르면 계획이 그 `import` 줄에 `import-missing`을 세운다. 파일은 있는데도 그렇고, 부른 줄은 `unresolved`다.
   - 작업공간은 시험 문서에서 같은 꼴을 "사실이 아닌 발견"이라며 피한다(`derived.rs:379-382`의 주석). 절차 파일에는 그 보호가 없다.
   - 상속도 `procedures` 키 하나를 통째로 바꾸므로, 한 절차만 바꾸려면 파일 전체를 복사해야 한다. 그 뒤로는 공통 쪽을 고쳐도 복사본에 반영되지 않는다.
   - 공유할 길은 팩 그룹 명령(`call <팩>.<이름>`)뿐이다. 팩 그룹 파일끼리도 import는 없고 팩 그룹 호출만 된다.
   - 기대: 절차 파일이 공통 파일을 들여오거나 부모의 절차에 더해 일부만 바꾸는 길이 있다. 적어도 있는 파일에 `import-missing`을 세우지 않고, "절차 파일에는 import가 없다"는 고유한 진단을 낸다.
   근거: 소유자 정의 4(공통은 한 곳에, 공통을 고치면 모든 프로필에 반영), AGENTS 2절의 1·2, 설계 6.8절
   확인: 코드를 읽음

GEN-R-5 [경미] [범용성] 프로필 상속이 더하기와 통째 바꾸기뿐이라 변형 보드를 더할 때 복사가 든다
   위치: `hbs_bench.md` 17절(`var`, `image`, `identify`, `features`, `safe_order`, `allow_unguarded`는 통째로 바뀜, 역할·레일 지우기 없음), 20절(`wires_for(bench, dut)`는 잎의 이름만 봄), `hbs_files.md` 17·32절(`extends`와 `duts`의 프로필은 같은 폴더의 `<이름>.dut.toml`)
   실패 방식:
   - 변수 하나만 바꾸는 변형 `ecu_c extends ecu_a`도 `[var]` 전체를 다시 적어야 한다. 그 뒤 `ecu_a`에 새 변수를 더하면 `ecu_c`만 `dut-value-missing`이 된다.
   - 부모의 역할을 뺄 수 없다. 그래서 디버거가 없는 변형은 `probe`를 물려받고, 벤치 실행은 그 역할의 배선을 요구한다(모든 역할 배선).
   - 벤치의 `[dut.ecu_a.wiring]`은 `ecu_c`에 이어지지 않아, 같은 배선을 벤치 파일마다 복사해야 한다.
   - 프로필을 계열별 폴더로 나누면(`duts/family_x/`) 부모와 `duts` 목록을 찾지 못한다.
   - 기대: 정직성은 지킨다. 다만 보드 계열을 늘릴 때의 복사를 줄이는 길(표 항목 단위 합침, 역할 빼기, 배선 상속)이나 그 규칙을 설명서에 적은 지침이 있다.
   근거: 설계 14장("적은 표는 통째로 바뀐다"), DUT-1, 소유자 정의 1
   확인: 코드를 읽음(계약)

GEN-R-6 [경미] [범용성] DUT 타입을 더하거나 빼면 그 이름을 적은 모든 테스트와 벤치를 손으로 고쳐야 하고, 뺀 이름은 남은 프로필의 실행까지 막는다
   위치: `hbs_plan.md` 4.10의 7·14와 4.12(`dut-profile-unreadable`·`dut-profile-unknown`은 오류), `hbs_cli.md` 20.4 A8, `hbs_workspace.md` 27절 벤치 층(1328행: 목록 프로필 하나라도 못 읽으면 층 전체가 `Unavailable(ProfileNotLoaded)`), `hbs_bench.md` 19절(`[dut.<p>]`를 프로필과 대지 않음)
   실패 방식:
   - 빼기: `ecu_b.dut.toml`을 지우면 `duts ecu_a ecu_b`인 테스트는 `ecu_a`로 돌려도 `duts` 줄의 오류로 거부된다(종료 2).
   - 앱에서는 그 파일의 「DUT 프로필과 벤치」 층이 통째로 「쓸 수 없음」이 되어 다른 결합 진단까지 사라진다. 명령줄과 앱의 답 꼴이 다르다.
   - 벤치의 `[dut.ecu_b.wiring]`은 아무 표시 없이 남는다.
   - 더하기: `duts`에 계열이나 기능으로 묶는 꼴이 없어서, 새 변형이 기존 테스트에 들어가려면 모든 `duts` 줄을 고쳐야 한다.
   - `needs <기능>`으로 대신할 수는 있다. 그러면 목록 프로필의 정적 검사(`$dut`, `call dut.`)를 잃는다.
   - 기대: 거부 자체는 정직하다(조용히 지나가지 않는다). 다만 범위가 "그 테스트"인지 "그 파일 전체"인지 한 규칙으로 보이고, 남은 벤치 항목과 고아 이름이 진단으로 보이며, 계열 단위 적용 범위를 둘지 정한다.
   근거: 소유자 정의 1·2, 설계 6.7절, AGENTS 2절의 2
   확인: 코드를 읽음

GEN-R-7 [경미] [범용성] 편집기의 완성과 문제 패널이 테스트의 `duts`가 아니라 고른 프로필 하나만 따른다
   위치: `crates/hbs_workspace/src/completion.rs:113-170`(`CompletionInput`에 목록 프로필이 없음. 프로필을 읽지 못하면 프로필 없이 답하고 `problem: None`), `crates/hbs_view_problems/src/labels.rs:15`(층 이름에 프로필이 없음)
   실패 방식:
   - 고른 DUT가 `board_c`이고 열린 테스트가 `duts ecu_a ecu_b`이면, 그 테스트는 건너뛰어 결합 진단이 거의 없다.
   - 그런데 완성은 `board_c`의 `$dut.` 값과 `dut.` 절차를 내놓는다. 그 값을 고르면 `ecu_a`, `ecu_b`에 대해 `dut-value-missing`이 뒤늦게 선다.
   - 고른 프로필을 읽지 못하면 완성은 아무 표시 없이 프로필 없는 후보만 낸다.
   - 문제 패널의 층 요약은 「DUT 프로필과 벤치」이고, 어느 프로필로 본 결과인지 적지 않는다. 상태 표시줄에만 있다.
   - 기대: 완성 후보가 그 테스트의 적용 프로필과 맞고, 층 요약이나 진단 띠가 검사한 프로필 이름을 보인다. 결과 이력의 프로필은 FR-UXB-9다.
   근거: 소유자 정의 5, DUT-6, AGENTS 2절의 6
   확인: 코드를 읽음. 화면은 소유자 확인 필요

GEN-R-8 [주요] [범용성] 멀티 프로필 실행의 결과를 CI에서 프로필별로 가를 수 없다
   위치: `crates/hbs_record/src/export.rs:292-312`(testsuite 이름 `hbs [simulated]`, properties는 export_version·run·clock·검증), `export.rs:351`(CSV 열), `hbs_cli.md` 3.3(`--dut`는 한 번만, 두 번째는 `Repeated`), 20.3(`check`·`plan`도 `--dut` 필수), `hbs_record.md` 6.5의 6(모두 건너뛴 실행은 3)
   실패 방식:
   - 같은 테스트를 `ecu_a`, `ecu_b`, `ecu_c`로 세 번 돌려 내보내면, JUnit 셋의 testsuite 이름, classname, name이 모두 같다. CSV에도 프로필 열이 없다.
   - 그래서 CI 집계기에서 세 결과는 같은 테스트의 중복이 되고, 어느 보드에서 실패했는지 내보낸 바이트만으로는 알 수 없다. 기록 머리에는 `dut.name`이 있다.
   - 한 명령으로 테스트를 `duts`의 모든 프로필에 돌리거나 검사하는 길이 없다. CI가 프로필마다 반복해야 한다.
   - 그 반복에서 적용되지 않는 프로필의 실행은 종료 3이라 따로 걸러야 한다.
   - 프로필 사이의 결과를 견주는 보기나 명령도 없다(문서 없음).
   - 기대: 내보내기에 실행 프로필(이름과 다이제스트)이 실리고, 프로필 축의 실행과 비교를 둘지 정한다.
   근거: 소유자 정의 3("결과와 기록에 어느 프로필로 돌았는지 보이는가. 프로필 사이를 견줄 수 있는가"), 설계 7장 기록·내보내기, DUT-3, 비교 부분은 문서 없음(제안)
   확인: 코드를 읽음

GEN-R-9 [주요] [부족] 사용자 설명서에 범용성을 쓰는 법이 없다
   위치: `docs/manual/README.md` 목차(7-62행). 명령줄은 「실행 기록 내보내기」의 `hbs.exe export`만 다룬다(1439-1500행).
   실패 방식: 설명서만 읽은 사용자는 아래 어느 것도 찾지 못한다. 설명서에는 이 낱말들이 아예 나오지 않는다.
   - DUT 프로필의 키와 `extends`의 합침 규칙, `duts`, `needs`·`features`, `procedures`와 `call dut.`.
   - 프로젝트 팩, 타입 파일, 쌍둥이, 시뮬레이션 모델의 작성법.
   - `hbs run`, `check`, `plan`, `fmt`과 종료 코드 0~4의 뜻.
   - 새 보드나 새 장비를 더하려면 계약 문서(`docs/interfaces/`)를 읽어야 한다.
   - 기대: 설명서에 프로필·팩·쌍둥이·명령줄 장이 있다. 지시가 필독으로 든 "팩, DUT 프로필, 시뮬레이션, 명령줄 장"도 지금은 없다.
   근거: 소유자 정의 1·4, 설계 4장 "만드는 법", 지시의 필독 목록
   확인: 코드를 읽음(문서 검색)

GEN-R-10 [주요] [범용성] std의 `console`·`can` 쌍둥이와 DUT 모델은 보낸 것에 반응하지 못해, 요청과 응답이 있는 보드를 시뮬레이션할 수 없다
   위치: `packs/std/types/console.type.toml:63-68`, `packs/std/types/can.type.toml:75-78`(`send`류의 쌍둥이 항목은 `set = {}`), `hbs_sim.md` 4.6(모델 조건의 사건 읽기는 `UnknownName`), `hbs_bench.md` 5절(`contains`·`matches`는 `condition-invalid`), `hbs_sim.md` 6.4(규칙은 살아 있음이 될 때 한 번)
   실패 방식:
   - 입력: `uart.send_line text="adc?"` 아래 창에서 `let v = uart.number …`, 또는 `bus.send id=0x7E0 …` 뒤 응답 프레임 `expect`. 콘솔 셸, UDS, 진단 요청 같은 흔한 일이다.
   - 관찰: 쌍둥이가 보낸 글이나 프레임을 상태로 남기지 않는다. 모델 조건은 레벨 읽기만 받는다. 그래서 응답이 나게 할 규칙을 쓸 수 없고, 테스트는 까닭 없이 실패한다.
   - 우회는 있다. 팩 타입의 쌍둥이가 응답 표를 두고 `emit = { line = "replies[{text}]" }`로 응답하는 것이다(사건 필드에서 `Lookup`을 받는다).
   - 다만 그러면 테스트가 `console` 대신 그 팩 타입을 써야 하고, 벤치에도 그 타입을 구현하는 드라이버가 따로 필요하다.
   - 기대: 제품 타입의 쌍둥이만으로 요청-응답 DUT를 모델로 쓸 길이 있다. 아니면 그 한계를 이름 붙여 적는다.
   근거: 설계 7장("그래서 예제 테스트는 이유가 있어서 통과하거나 실패한다"), 설계 1장 원칙 3, 지시 "볼 것" 2(부트 로그 대조, 버스 프레임 주고받기)
   확인: 코드를 읽음

GEN-R-11 [경미] [범용성] DUT 모델이 역할 사이의 값을 잇지 못하고 양인 입력만 몬다
   위치: `hbs_bench.md` 5절(`draw`의 값은 양의 글 리터럴), `hbs_sim.md` 4.3(`Draw`는 양 입력만, 아니면 `Mismatch`)
   실패 방식:
   - 전원 출력을 재는 DMM 팩 타입의 쌍둥이 입력을 `main`의 설정 전압에 이을 수 없다. `for each v in 9 V, 12 V, 16 V` 뒤의 `expect dmm.voltage == $v +- 1 %`를 통과시키려면 값마다 규칙을 하나씩 써야 한다.
   - 디지털 입력(GPIO 핀 수준, 열거 상태)은 `draw`로 몰지 못하고 `put` 표로만 쓴다. `put`은 규칙이 쉬어도 남으므로 상태마다 규칙이 필요하다.
   - 기대: 산술 없이 다른 역할의 읽기를 그대로 몰 수 있는 꼴이 있는지 정한다.
   근거: 문서 없음(제안). 설계 13장(산술 제외)과 견줄 것
   확인: 코드를 읽음(계약)

GEN-R-12 [주요] [범용성] 무장의 OVP·OCP·워치독이 std 그룹 이름 `protection`, `watchdog`에 묶여 있다
   위치: `crates/hbs_engine/src/arming.rs:160-183`, `crates/hbs_engine/src/guard.rs:742-747`, `crates/hbs_engine/src/session.rs:625-631`, `crates/hbs_cli/src/bench/execute.rs:771`, `crates/hbs_cli/src/bench/observation.rs:544-548`
   실패 방식:
   - 엔진은 그룹 이름 글자로 보호와 워치독을 알아본다.
   - 팩 타입(전자 부하, 자체 전원 타입)의 그룹 이름이 마침 `protection`이나 `watchdog`이고 그 안에 setpoint 동작이 있으면, 무장 전체가 `pack_not_allowed`로 거부된다.
   - 다른 이름을 쓰면 그 보호는 무장에 들지 않는다. 팩이 "이 그룹은 하드웨어 보호다"를 선언할 키도 없다.
   - 그래서 팩이 정의한 전원 장비는 계측기 워치독을 낼 수 없고, O3 무인 허가는 늘 `without_watchdog` 명시가 필요하다.
   - 기대: 뜻이 선언에서 온다. 제품 타입에만 허용하는 안전 결정은 그대로 두더라도, 이름이 겹친 팩 타입이 무장 전체를 막지 않고 이유가 그 역할에 선다.
   근거: AGENTS 2절의 1("이름에서 뜻을 추론하지 않는다"), 설계 1장 원칙 5, 설계 7장 무장
   확인: 코드를 읽음

GEN-R-13 [주요] [범용성] 바이너리 기술 파일(hex, Modbus RTU)이 물리량을 싣지 못한다
   위치: `crates/hbs_driver_std/src/format.rs:80-122`(`spell`), `132-210`(`parse`: `(Hex, Quantity)` 갈래가 없음), `hbs_bench.md` 32.3("hex는 부호 없는 값", 높은 바이트부터), 32.5(`modbus_rtu`만, TCP 없음)
   실패 방식:
   - Modbus 전자 부하, 챔버, 전력계의 레지스터(예: 0.01 V 단위의 부호 있는 16비트, 하위 워드 먼저)를 `voltage` 읽기로 선언하면 "reply does not match the declared field format"이 난다.
   - 값을 `int`로 낮추면 단위와 한계 검사를 잃는다. 배율, 부호(2의 보수), 바이트와 워드 순서를 적을 형식이 없다.
   - Modbus TCP도 없다. 이런 장비는 코드 드라이버가 필요하다.
   - 기대: 설계 1장 원칙 4("새 장비는 기술 파일 하나다")대로 흔한 레지스터 장비를 기술 파일로 붙일 길이 있다. 아니면 이 한계를 이름 붙여 적는다. SCPI NR3는 FR-FNB-30이다.
   근거: 설계 1장 원칙 4, 설계 4장 "만드는 법"(Modbus RTU를 다룬다)
   확인: 코드를 읽음

GEN-R-14 [주요] [범용성] 단위 표가 닫혀 있고, 팩 단위는 서로 부딪히면 둘 다 빠지며, 같은 팩의 다른 타입 파일과도 나눠 쓸 수 없다
   위치: `crates/hbs_schema/src/unit.rs:70-115`(제품 차원: 전압·전류·전력·저항·주파수·시간·비율·온도·자료·속도), `hbs_schema.md` 4.6(팩 차원은 `<팩 id>.<이름>`만, 겹친 기호는 선언한 모든 팩에서 빠짐), `hbs_catalog.md` 16.7(다른 타입 파일이 선언한 기호는 `unit-foreign`)
   실패 방식:
   - 압력, 힘, 거리, 질량, 에너지, 정전용량, 각도 같은 흔한 물리량은 팩 차원으로만 생기고, 그 차원은 팩마다 따로다.
   - `vendor_a`와 `vendor_b`가 둘 다 `Pa`를 선언하면 `SymbolTaken`으로 둘 다 빠지고, 두 팩의 타입이 모두 `unit-unknown`이 된다.
   - 한 팩 안에서도 `pressure.type.toml`이 선언한 `Pa`를 `pump.type.toml`이 쓰면 `unit-foreign`이다. 다시 선언하면 둘 다 빠진다.
   - `degC`와 `K`처럼 영점이 다른 단위는 팩도 잇지 못한다(정직하게 오류다).
   - 기대: 공통 물리량을 제품 표에 두거나, 팩 사이에서 같은 단위를 나눠 쓸 길이 있다. 적어도 한 팩 안의 타입 파일끼리는 단위를 나눈다.
   근거: 설계 3장("단위는 팩이 더할 수 있다"), 설계 6.3절, 지시 "볼 것" 3
   확인: 코드를 읽음(계약)

GEN-R-15 [경미] [결함] 타입 id에는 이름공간 규칙이 없고, `std` 예외가 `std.*` 전체로 넓다
   위치: `crates/hbs_bench/src/manifest.rs:234-236`(팩 id의 첫 조각이 `std`면 검사를 건너뜀), `hbs_bench.md` 24절("팩 `std`만 예외"), `hbs_catalog.md` 23.4의 6(`DuplicateType`이면 둘 다 빠짐)
   실패 방식:
   - 프로젝트 팩이 맨 이름 `supply@1`을 선언하면 `DuplicateType`으로 std의 `supply@1`까지 빠지고, 모든 `uses supply`가 `unresolved`가 된다. 맨 이름 `dmm@1`로 설계 3장의 다음 std 타입 자리를 차지할 수도 있다.
   - 팩 id `std.extra`는 id 규칙 전체를 건너뛰어, 남의 이름공간 명령(`acme.adc_read@1`)을 내고 `DuplicateCommand`로 그 팩의 명령까지 지울 수 있다.
   - 기대: 타입 id도 팩 이름공간을 따르고, 예외는 정확히 id `std`뿐이다.
   근거: 설계 2장("팩은 이름공간이 붙은 타입(`acme.chamber@1`)을 더한다"), `hbs_bench.md` 24절
   확인: 코드를 읽음

GEN-R-16 [경미] [제안] 바이트 값을 통째로만 견줄 수 있어 프레임의 신호나 비트를 판정하지 못한다
   위치: 설계 6.4절(조건 하나는 비교 하나, `contains`·`matches`는 글), `hbs_sim.md` 7.3(바이트는 `==`, `!=`), `packs/std/types/can.type.toml`(`frame`의 `data`는 `bytes`)
   실패 방식:
   - `bus.frame id=0x123`의 셋째 바이트 비트 3이나 16비트 신호 하나를 `expect`로 볼 수 없다. 데이터 전체를 `hex"…"`로 맞춰야 한다.
   - `mask`는 그것을 선언한 레벨 읽기(`read32` 따위)에만 있다.
   - 기대: 산술을 들이지 않고 사건 필드의 바이트 구간이나 마스크를 고를 꼴이 있는지 정한다.
   근거: 문서 없음(제안). 지시 "볼 것" 3(바이트, 비트 필드)
   확인: 코드를 읽음(계약)

GEN-R-17 [주요] [범용성] 내보내기에 측정값, 한계, 단위가 없다
   위치: `crates/hbs_record/src/export.rs:351`(CSV 열 `export_version,kind,source,rehearsal,file,line,id,title,verdict,reason,checks,verification`), JUnit의 testcase(판정과 이유뿐)
   실패 방식:
   - `let v = …`과 `expect main.current in 0.1 A .. 0.5 A`의 잰 값, 경계, 단위가 CSV와 JUnit 어디에도 없다. 줄 단위가 아니라 테스트 단위 한 행이다.
   - 생산 테스트나 추세 보기처럼 측정을 쓰는 외부 도구는 `run.jsonl`을 직접 해석해야 한다. 그 형식은 설명서에 없고 내부 계약(`hbs_record.md`)에만 있다.
   - 기대: 판정 줄과 측정 줄(값, 단위, 출처, 경계, 표본)을 싣는 내보내기, 또는 기록 형식을 사용자 문서로 공개하는 것.
   근거: 설계 6.4절(`let`은 측정값으로 기록된다), 지시 "볼 것" 6·7(외부 도구가 기록을 읽는 길, 측정 기록), 문서 없음(제안)
   확인: 코드를 읽음

GEN-R-18 [경미] [범용성] 내보낸 테스트의 신원이 부른 경로 글에 기대어 PC와 호출마다 달라진다
   위치: `hbs_cli.md` 154행과 634행(`inputs[].path`는 받은 글 그대로), `hbs_record.md` 내보내기 판 1(id가 없으면 classname은 그 입력의 경로), `crates/hbs_runs/src/control.rs:36-40, 54`(앱은 문서 경로를 보낸다)
   실패 방식:
   - `id`를 적지 않은 테스트는 `tests\boot.hbt`, `.\tests\boot.hbt`, 앱이 연 경로에 따라 classname이 다르다. 그래서 CI 이력이 이어지지 않는다.
   - 앱으로 돈 기록을 내보내면 그 PC의 프로젝트 경로(사용자 이름이 들 수 있다)가 JUnit과 CSV에 실린다.
   - 기대: 프로젝트 상대 경로처럼 PC와 호출에 기대지 않는 신원을 쓴다.
   근거: 설계 6.7절("기록과 내보내기는 (파일, 제목)으로 테스트를 가리킨다"), 지시 "볼 것" 6(여러 PC 사이의 이동), AGENTS 4절(사용자 경로)
   확인: 코드를 읽음. 앱이 보내는 경로가 절대 경로인지는 실행으로 확인하지 않음

GEN-R-19 [경미] [범용성] 오래 도는 시험이 기록 줄 상한에 실행 중에 걸린다
   위치: `crates/hbs_plan/src/limits.rs:11`(`MAX_REPEAT` 1 000 000), `crates/hbs_record/src/stage_three.rs:9`(`MAX_RECORD_LINES` 1 000 000), `crates/hbs_record/src/streaming.rs:61`, `crates/hbs_run_store/src/read.rs:123`
   실패 방식:
   - 회차마다 기록 줄이 여럿(동작, 대기, 판정, 회차 출입) 나는 전원 반복 내구 시험은 10만 회 남짓에서 기록 상한을 넘는다. `repeat 200000`이 계획을 지나도 그렇다.
   - 그러면 실행이 미완(종료 4)으로 끝나고 기록을 다시 읽지 못한다. 계획에서 줄 수를 어림해 미리 알리는 검사는 찾지 못했다.
   - 기대: 두 상한이 맞물리거나, 계획이 미리 경고한다.
   근거: AGENTS 11절("상한은 코드 상수다"), 지시 "볼 것" 5(상한 상수가 일반 용도에 맞는가)
   확인: 코드를 읽음

GEN-R-20 [경미] [범용성] 화면 언어가 en·ko 둘로 닫혀 있고 글이 코드에 짝으로 박혀 있다
   위치: `crates/hbs_ui/src/appearance.rs:13-17`, `crates/hbs_schema/src/language.rs:4-8`, `ui_format!`·`wording!` 짝 글(크레이트 전체에 300곳 넘음)
   실패 방식: 셋째 언어를 더하려면 모든 호출 자리와 열거를 고쳐야 한다. 글 목록 파일이나 번역 묶음이 없다.
   기대: 범용 제품으로서의 언어 확장 길을 정하거나, 두 언어 고정을 결정 기록에 남긴다.
   근거: 문서 없음(제안). O7, 지시 "볼 것" 5
   확인: 코드를 읽음

GEN-R-21 [주요] [부족] 운영자 확인이나 질문을 테스트에 쓸 수 없다
   위치: 설계 6.2절의 줄 머리 키워드, 설계 4장의 호스트 콜백(`host.invoke`, `host.wait`, `host.record`)
   실패 방식:
   - "케이블을 꽂고 확인을 누르세요", "LED가 초록인가?" 같은 사람의 단계를 줄로 쓸 수 없다. 코드 명령도 사람에게 묻는 콜백이 없다.
   - 그래서 수동 확인이 섞인 벤치 절차는 테스트 밖에서 해야 하고 기록에 남지 않는다.
   - 기대: 사람의 응답을 판정과 기록에 남기는 줄(무인 실행에서는 판정 불가나 거부)이 있는지 정한다.
   근거: 문서 없음(제안). 지시 "볼 것" 2·7(운영자 확인, 운영자 프롬프트)
   확인: 코드를 읽음(문서 검색)

GEN-R-22 [경미] [제안] 데이터 주도 테스트, 결과 저장소, 동시 실행이 없다
   위치: 설계 13장(자료 표, `for each`의 값 묶음, 멀티 사이트, 병렬 DUT, 원격 벤치 제외)
   실패 방식:
   - (전압, 기대 전류) 같은 짝 값 표로 sweep을 쓰려면 `for each`를 겹치거나 줄을 복사해야 한다.
   - 실행 사이와 프로필 사이의 추세, 비교, 검색이 없다(기록 폴더 목록뿐이고, 문서에도 없다).
   - 한 벤치에서 보드 여러 장을 차례로 돌리거나 장비 풀에서 고르는 일도 없다.
   - 기대: 제외 결정이 있는 것은 그대로 두되, 멀티 프로필을 범용성의 중심으로 둔 지금 "프로필 축의 실행·비교"(GEN-R-8)와 함께 다시 볼지 정한다.
   근거: 설계 13장. 결과 저장소와 비교는 문서 없음(제안)
   확인: 코드를 읽음(문서)

## 잘 되어 있는 것

- 제품 코드(계획, 엔진, 쌍둥이 해석기, 뷰, 작업공간)는 std 타입 이름이나 역할 이름(`uart`, `main`, `console`)으로 갈라지지 않는다. 그런 글자는 시험 모듈에만 있다.
  - 남은 하드코딩은 GEN-R-12의 그룹 이름 두 개, 디버거 전용 드라이버 둘(`debugger@1`), 제품 팩 기대 id `std`다.
- 바깥 팩 `demo`가 제품이 모르는 것들을 갖고 std와 같은 길로 적재, 검사, 시뮬레이션, 기록된다: 이름공간 타입(`demo.fan@1`), 팩 차원 단위, 프로필 한계에 묶이는 한계 종류, 사건, 그룹 명령, 기술 파일 드라이버.
- 타입 파일의 표현력이 넓고, 쌍둥이를 선언만으로 짓는다(코드 없음).
  - 타입 파일: 효과 등급과 안전 쪽에 따른 등급, 위치별 안전 상태(보내지 않는 위치 포함), 상태 쌍과 `released_by`, `requires_fresh`, 시간 성질, 그룹, 스트림, 사건 필드와 기본 필드, 인자의 범위와 기본값.
  - 쌍둥이: 표와 `Lookup`, 마스크, `later`, 반응 규칙, 정격.
- 프로필 상속의 출처를 보인다: `inherited`, `source_of`, 설정 항목 보기의 「{자리}」.
- 적용 범위가 정직하다.
  - `duts`·`needs`로 건너뛴 테스트는 이유와 함께 기록되고, 단계 보기에 건너뜀의 이유가 보인다.
  - 고른 테스트가 모두 건너뛰면 파일 setup도 돌지 않는다.
  - 목록 프로필을 읽지 못하면 그 이름에 이유가 붙은 오류다. 대신 세우지 않는다.
- 기록 머리에 실행 프로필(`dut`), 목록 프로필(`listed_dut`), 절차 파일(`procedure`)의 입력과 다이제스트가 있다.
  - 입력 사본이 실행 폴더에 있어서, 프로필이나 팩을 지운 뒤에도 옛 기록을 다시 읽고 내보낼 수 있다(프로젝트, 팩, 장비가 필요 없다).
- `profile_beside` 한 함수가 명령줄과 앱의 프로필 찾기 규칙을 같게 지킨다.
- 팩 그룹 명령이 시험과 절차 양쪽에서 부를 수 있는 공통 명령 층이다. 효과를 안쪽 줄에서 유도하고, 고치면 레지스트리 세대가 바뀌어 모든 프로필에 반영된다.

## 확인하지 못한 것

- 아무것도 돌리지 않았다(GEN-R, 지시대로 cargo·gate 금지). GEN-R-1~4, 13, 19는 코드 읽기로만 확인했다. GEN-V나 GEN-X의 실행 결과로 맞춰 보아야 한다.
- 프로필을 바꿀 때 명령 패널, 완성, 문제 패널, 단계 보기, 실행 설정이 실제로 다시 그려지는지. 화면 도구 금지라 소유자 확인 필요.
- 벤치·무장 경로(GEN-R-12)의 실제 동작, 코드 드라이버와 `hbs pack enable`, 허가 발급. 실장비 금지이고 `%LOCALAPPDATA%\hbstudio`에 쓰는 일이라 돌리지 않았다.
- 앱이 엔진에 보내는 테스트 경로가 절대 경로인지(GEN-R-18). 코드의 흐름만 보았다.
- 다른 worktree에서 도는 수정 물결 FX-*의 변경. 특히 FR-FNA-14(판정 D-7)의 수정이 GEN-R-1에 닿는지는 보지 못했다.

## 부록: 테스트용 프로젝트 (GEN-V, GEN-X)

해당 없음(GEN-R 렌즈).

REVIEW GEN-R 39564011 findings=22
