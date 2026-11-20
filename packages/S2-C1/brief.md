# S2-C1 2단계 계약 1부(N 차선): 행 a~c
- package: S2-C1 | 단계: 2 | 물결: 계약 1부 | 차선: N

## 문제

2단계의 N 차선 계약은 세 꾸러미로 나눠 병합한다(`D:\hbstudio-wt\coord\packages\S2-C\plan.md` 7.1절). 이 꾸러미는 1부다: 행 a1(계약 14를 넓힘, `hbs_schema`), a2(계약 29a, `hbs_rpc`), a3(계약 13을 넓힘, `hbs_text`), b(계약 22, `hbs_script`와 말뭉치), c(비계와 넘김: 빌더, 경계 넘김 W-4, `hbs_files` 매니페스트, `hbs_cli.md`의 `fmt` 절). 1부가 병합되어야 2단계 물결 1a가 시작한다.

## 목표

- 계획 7.1절의 행 a1~c가 이 가지에 있다: 설명 문서, 컴파일되는 골격, 손으로 만든 fixture와 말뭉치, 행마다의 시험. 본문이 필요한 자리는 그 계약 절이 적은 곳에서만 `NotInThisStage`다.
- 1단계의 모든 시험은 계획이 W-4로 나열한 곳 말고는 바뀌지 않고 통과한다(W-1: main은 병합 때 녹색이다).

## 필독

- `D:\hbstudio-wt\coord\packages\S2-C\plan.md`: 0절(규약 W-1~W-4와 1단계의 C-1~C-7), 1~3절, 4절의 계약 13(넓힘), 14(넓힘), 22, 29a와 계약 50의 `fmt` 부분, 5절, 6절, 7.1절(Step 0과 행 a1~c), 9절. 계획의 "48"은 이 꾸러미에서 언제나 계약 **50**이다(결정 2절).
- 부록: `S2-C\part-lang.md`(부록 A: 계약 22, 계약 14의 넓힘, `fmt`), `S2-C\part-proto.md`(부록 C: 29a), `S2-C\part-data.md`(부록 B의 D-3.4 단위와 차원).
- `D:\hbstudio-wt\coord\packages\S2-C\decisions.md` 전체(계획과 다르면 결정이 맞다).
- `D:\hbstudio-wt\coord\packages\S2-C\step0.md`: 지금 main에서 다시 센 목록. 특히 1절(`hbs_cli`가 박아 둔 답), 5절(W-4의 이름과 자리), 6절(행 a1의 `Severity::Hint`와 `Dimension`이 `Copy`를 잃는 자리, 행 c의 빌더와 리터럴 목록), 7절(계획과 main이 다른 곳).
- `D:\hbstudio-wt\coord\packages\S1-C\plan.md` 0절(1단계의 계약 규약), 지금의 계약 문서(`docs\interfaces\hbs_schema.md`, `hbs_rpc.md`, `hbs_text.md`, `hbs_script.md`, `hbs_cli.md`), 설계 5장, 6장, ADR 0028.
- `tools\README.md`의 "Adding a crate"와 fixture 경로 규칙, `AGENTS.md` 10~12절.

## 계약과 접점

- 계약의 표면, 동작, fixture, 시험은 계획 4절과 부록이 정한다. 시그니처는 계획대로 쓴다. 컴파일하려고 바꿔야 하는 곳은 가장 작게 바꾸고 보고서에 적는다.
- 넓힘(W-2, W-3): 이미 동작하는 크레이트를 넓힌다. 하류의 리터럴과 패턴은 행 c의 빌더로 옮기되 새 필드와 바뀐 값은 없다. 경계 넘김(W-4)은 행 c가 하고, 바뀌는 1단계 시험은 계획과 `step0.md` 5절이 나열한 것뿐이다.
- `hbs_cli`의 `fmt`는 이 꾸러미에서 글(`hbs_cli.md`)만 넓히고, 박아 둔 답은 그대로다(`step0.md` 1절의 답).
- 행 c는 `crates\hbs_files\Cargo.toml`(보호 경로)에 `[features] fixtures`를 더한다(`step0.md` 6절 c (3), 7절 7). `Cargo.lock`이 바뀌어야 빌드된다면 계획 6절의 방법(`update` 없이)으로 하고, 바뀐 항목을 보고서에 적는다.
- 새 외부 크레이트는 없다.

## 범위 밖

- 행 d~j(꾸러미 S2-C2, S2-C3). `hbs_files`의 본문, 계약 23~26, 29b~f, 30.
- G 차선 크레이트, 설계, 화면 기준, Zed 참고서, 결정 기록. 고칠 것이 보이면 보고서에 요청한다.

## 수용 기준

1. 행마다(a1~a3은 함께 한 행으로 닫아도 된다): 골격이 컴파일되고, fixture는 값을 돌려주고, "real"인 함수마다 시험이 있고, 데이터 파일마다 자기 시험이 있고, `NotInThisStage`는 계약 절이 적은 자리에만 있다. 핵심 gate가 통과한다(범위의 하류 크레이트 시험도 함께 돈다).
2. 1단계의 시험이 W-4가 나열한 곳 말고는 고치지 않은 채 통과한다. 고친 1단계 시험마다 계획의 어느 항목인지 보고서에 적는다.
3. 계약 22의 말뭉치(시나리오 S1~S3, 설계 14장 예제, 6.9절 오류 말뭉치)는 손으로 쓴 것이고, 설계의 글과 바이트로 대조한 시험이 있다(부록 A).
4. 설명 문서(`hbs_schema.md`, `hbs_rpc.md`, `hbs_text.md`, `hbs_script.md`, `hbs_cli.md`의 `fmt` 절, `fixtures\README.md`의 2단계 절)가 넓힌 표면, 보장, 호출자가 가정하면 안 되는 것, 이 단계에 없는 것을 적는다.
5. 계획 7.1절의 행 표가 이 행들에 준 소유 경로 밖을 고치지 않는다(범위 파일).

## 추측 금지

- 계획, 부록, 결정이 정하지 않은 동작을 만나면 지어내지 않고 보고한다. 계획과 `step0.md`가 다르면 `step0.md`가 지금의 main이다.

## 보고

- 파일: D:\hbstudio-wt\coord\packages\S2-C1\report.md. 여러 에이전트가 행별로 나눠 하고 행을 닫는 에이전트가 핵심 gate와 커밋과 보고를 한다. 파일 쓰기가 막히면 같은 내용을 마지막 메시지에 넣는다.
