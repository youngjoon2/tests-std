# T022 r2 수정 전달
- task: T022-hilbench-query | round: 2 | based_on: review-r1.md
- rebase: 필요 없음. 브랜치 `task/T022-hilbench-query`의 r1 커밋(7d35924403d630efc8b927c34442e23b652118d0) 위에 새 커밋으로 고친다. main 위의 시험 병합에는 충돌이 없었다.
- 지금 worktree는 `task/T017-plan-evidence`에 있다(깨끗하다. 그 작업은 리뷰 중이다). `task/T022-hilbench-query`로 옮겨 일한다. T017 브랜치는 건드리지 않는다.

r1에서 확인된 것: main 551da0b 위의 시험 병합에 충돌이 없고 gate가 통과한다(시험 256개). 수용 기준 21개 가운데 20개가 확인됐다(기준 3은 `decision-1.md`의 경계로). 가정 행 HC-197~HC-204의 키 이름, 필수와 선택, 타입이 맞고, 연동 문자열이 한 곳에 있고, 분류·역할·증거 종류·세 버전을 만드는 경로가 없다. 리뷰어의 변이 18개가 모두 걸렸다. 이 회차는 아래 결함 하나를 고치고 매니저 결정 1을 반영한다.

## 반드시 고칠 결함
> F1 [주요] `crates/hbs_hilbench/src/wire.rs:277~286`(`object`: `serde_json::from_str`로 `BTreeMap<String, &RawValue>`를 읽음). 설명 문서 `docs/interfaces/hbs_hilbench.md` 3절의 "필드 접근은 serde_json의 map 읽기 결과를 따른다"도 해당한다.
> - 어긴 요구
>   - 수용 기준 7: "기능 이름과 그 값 … 바꾸거나 버리지 않는다"
>   - 지시서 "그 밖의 제약": "응답 일부가 깨졌을 때 나머지로 만든 결과를 완전한 것처럼 내지 않는다"
>   - HC-196의 미정("같은 키가 한 객체에 두 번 나오는지")과 가정 대장 0절("`미정:` 뒤는 가정조차 하지 않은 것")
>   - `AGENTS.md` 2절 2항(문서에 없는 것을 추측으로 채우지 않는다)
> - 실패 방식: 한 JSON 객체 안에 같은 키가 두 번 오면 앞의 값이 아무 표시 없이 버려진다. 결과는 성공 값이고, 근거와 진단 어디에도 그 사실이 없다(수행한 검증 4). 예는 다음과 같다.
>   - `{"schema_version":1,"ok":false,"ok":true,"data":{}}`는 kb status **성공**이다. 실패를 알렸을 수도 있는 응답이 정상으로 보인다.
>   - `{"schema_version":2,"schema_version":1,…}`는 모르는 schema 버전 검사를 지나간다.
>   - `"features":{"fake":true,"fake":false}`는 기능 하나(`false`)로 줄어든다.
>   - `"commands":[…A…],"commands":[…B…]`는 명령 목록 하나가 통째로 사라진다. 그런데 catalog는 완전한 목록처럼 나온다.
>   - 대역 표시가 둘이면 뒤의 시나리오만 남는다.
> - 기대: 가정 대장이 뜻을 정하지 않은 입력이다. 그런 입력이 어느 한 값으로 정해진 정상 결과로 보이지 않아야 한다.
> - 설명 문서는 "이 작업은 중복 객체 키의 의미를 확정하지 않는다"고 적는다. 하지만 코드는 "뒤의 값"으로 확정하고, 호출자는 그것을 알 수 없다. 시험은 이 입력을 쓰지 않는다.
> - 실제 hilbench가 중복 키를 낼 가능성은 낮다고 본다. 하지만 등급은 결과로 정했다. 실패를 알릴 수 있는 응답이 성공으로 보이고, 목록 일부가 버려진 catalog가 완전하게 보인다.

리뷰어가 넣어 본 입력과 결과다(리뷰 "수행한 검증" 4의 표에서 겹친 키에 관한 여덟 줄. 종료 코드는 모두 0).

> | 입력(stdout) | 조회 | 결과 |
> |---|---|---|
> | `{"schema_version":1,"ok":false,"ok":true,"data":{}}` | kb status | **성공** (`data={}`) |
> | `{"schema_version":1,"ok":true,"ok":false,"error":{"code":"x","message":"y"}}` | kb status | Envelope 오류 |
> | `{"schema_version":2,"schema_version":1,"ok":true,"data":{}}` | kb status | **성공** |
> | `{"schema_version":1,"ok":true,"data":{"a":1},"data":{"b":2}}` | kb status | **성공**, `data={"b":2}` |
> | `{"schema":1,"features":{"fake":true,"fake":false}}` | capabilities | **성공**, features `[("fake","false")]` |
> | `{"schema":1,"features":{},"hbstudio_surrogate":{"scenario":"a"},"hbstudio_surrogate":{"scenario":"b"}}` | capabilities | **성공**, `Declared { scenario: "b" }` |
> | `{"schema":1,"tool":1,"commands":[{"name":"A"}],"commands":[{"name":"B"}]}` | catalog | **성공**, 명령 `["B"]` |
> | `{"schema":1,"tool":1,"commands":[{"name":"A","name":"B"}]}` | catalog | **성공**, 명령 `["B"]` |

## 매니저 결정

1. **한 객체에 같은 키가 겹친 응답은 형태 오류다.** 가정 대장 HC-196에 ⑦로 넣었다(main 27068b1. 이 브랜치의 `docs/contracts/assumed-contract.md`에는 보이지 않는다. 그 파일은 고치지 않는다). ⑦의 글은 아래와 같다.
   > ⑦ 해석기가 키를 읽는 객체(응답의 최상위와, 행이 구조를 정한 안쪽 객체) 안에 같은 키가 두 번 이상 있으면 그 응답 전체가 형태 오류다. 어느 값도 고르지 않는다. 행이 정하지 않은 키가 겹쳐도 같다. 같은 키인지는 JSON 문자열의 escape를 푼 값으로 본다. 원문 그대로 넘기는 값의 안쪽은 읽지 않으므로 해당하지 않는다(겹친 키는 원문에 그대로 남는다).
   - "행이 구조를 정한 안쪽 객체"는 이 작업에서 다음이다: capabilities의 `features`, catalog의 `commands` 원소와 그 안의 `lifecycle`, KB envelope의 `error`, `kb search`와 `kb get`의 `data`, `results`의 원소. 대역 표시 `hbstudio_surrogate`의 객체도 같은 규칙으로 읽는다(가정 행이 아니라 Studio의 약속이지만 다르게 읽을 이유가 없다).
   - "원문 그대로 넘기는 값"은 값 전체를 원문으로 보존해 호출자에게 주는 것이다. 예: `kb status`의 `data`, 기능 항목의 값, `schema`, `tool`, `next_part`, `next_offset`. 그 안쪽에 겹친 키가 있어도 이 규칙의 대상이 아니다. 그 원문이 바뀌거나 줄어들지 않는다는 기존 요구는 그대로다.
   - 이 형태 오류에도 다른 형태 오류와 같은 진단이 붙는다(원문 발췌, 종료 값). 어느 키가 겹쳤는지를 오류에서 알 수 있어야 한다. catalog의 원소 안에서 겹쳤으면 지금의 원소 오류처럼 그 원소의 위치도 알 수 있어야 한다.
   - 형태 오류가 종료 코드 확인보다 먼저 정해진다는 지금의 순서는 그대로다.
   - hilbench가 실제로 이런 응답을 내는지는 미정으로 남는다. 코드와 설명 문서에서 이 규칙의 근거는 HC-196이고, 다른 가정 행처럼 "연동 미검증"이다.
2. 수용 기준 3의 경계(`decision-1.md`)는 그대로다.

## 승인된 의존성 변경 (이 회차에 더한다)

- 이 결함을 고치는 데 필요하면 `serde`(=1.0.229. `docs\architecture\dependencies.md` 1장 허용. 이미 lock에 있다)를 `hbs_hilbench`의 일반 의존에 더해도 된다. derive는 쓰지 않는다(지시서의 매니저 결정 k 그대로).
- 더하면 바뀌는 것은 `crates/hbs_hilbench/Cargo.toml`과, `Cargo.lock`에서 `hbs_hilbench` 항목의 연결뿐이다. 새 외부 패키지와 버전 변경은 없다.
- 쓰지 않아도 된다. 어떻게 고칠지는 네가 정한다. 그 밖의 의존이 필요하면 더하지 말고 보고서에 사유를 적어 요청한다.

## 기각하거나 보류한 것과 이유

- 기각한 것은 없다.
- 리뷰 "대역 표시의 모양" 절의 메모(표시가 capabilities에만 있어서 `kb search`·`kb get`의 결과 하나만으로는 대역에서 온 것인지 알 수 없다)는 이 작업의 결함이 아니다. 같은 실행 파일에서 온 응답을 묶는 일은 모델 계층에 둔다. 이 회차에서 바꾸지 않는다.

## 범위

- 위 결함 하나와 매니저 결정 1. 그 밖의 변경은 하지 않는다. 공개 표면을 바꾸면 보고서 "접점" 절에 전과 후로 적는다.
- 위 표의 입력과 결정 1의 경우들을 기대값이 손으로 정해진 시험으로 고정한다. 경우는 다음과 같다.
  - 조회 다섯 각각에서, 최상위 객체와 안쪽 객체의 겹친 키
  - 행이 정하지 않은 키의 중복
  - escape로 적힌 같은 키(예: `"ok"`와 `"\u006fk"`)
  - 원문으로 넘기는 값 안쪽의 중복은 오류가 아니고 원문이 그대로 보존됨
- 수용 기준 18·19(임의 입력과 손상된 입력에서 panic이 없고, 성공이면 형태가 맞다)는 그대로 지킨다.
- 설명 문서 `docs/interfaces/hbs_hilbench.md`가 고친 동작과 같아야 한다. 3절의 "필드 접근은 serde_json의 map 읽기 결과를 따른다"와 "중복 객체 키의 의미를 확정하지 않는다"가 해당한다.
- 수정 가능 경로와 그 밖의 제약은 지시서(`D:\hbstudio-wt\coord\tasks\T022-hilbench-query\brief.md`)와 같다.
- 브랜치의 기준(c4bbb62)에는 T020의 수정이 없다. 지시서 "보고"에 적힌 `hbs_rpc` 간헐 실패의 규칙은 이 회차에도 그대로 쓴다.
- cargo, rustc, `ops\env.ps1`은 자기 worktree 안에서만 실행한다. cargo는 한 번에 하나만 돌린다.

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T022-hilbench-query\report-r2.md (형식은 r1과 같다. 해당 없는 절은 "없음". 맨 위의 Instruction-Rev는 지금 `AGENTS.md`의 번호를 적는다)
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T022-hilbench-query\brief.md`
- 창의 마지막 줄: `REPORT T022 r2 <커밋> gate=PASS|FAIL`
