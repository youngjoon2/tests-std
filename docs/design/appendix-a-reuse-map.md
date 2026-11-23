# 부록 A. 현재 코드 재사용 지도

목차와 확정된 결정은 [README](README.md)에 있다.

지울 크레이트를 가리키려면 이름을 써야 하므로 이 부록에만 옛 크레이트 이름이 나온다.

| 크레이트 | 처리 | 가져가는 것과 버리는 것 |
|---|---|---|
| `legacy\crates\hbs_doc` | 핵은 `hbs_text`로 옮김 끝(1단계). 지움(3단계 끝, 원천은 태그 `pre-pivot`). `CsvText`는 7단계 내보내기가 태그의 `crates/hbs_doc/src/csv.rs`에서 건진다 | 약 40%인 범용 기계(원문 소유, 줄, 패치와 id 대응, 이력, 줄 비교, 속성 시험)가 `hbs_text`로 간다. CSV 방언, Params 문법, 가정 꼬리표, 글자 대조 조회는 버린다. `CsvText`는 내보내기용으로 남긴다 |
| `legacy\crates\hbs_script` | 옮김 끝(1·2단계에 같은 이름으로 다시 썼다). 지움(3단계 끝, 원천은 태그 `pre-pivot`) | 스캐너, 커서, 값 인용, 편집기 설계와 `reparented` 보고를 가져간다. 어휘, 0/2/4 깊이, CSV 생성과 가져오기는 버린다 |
| `legacy\crates\hbs_catalog` | 옮김 끝(1단계부터 새로 썼다). 지움(3단계 끝, 원천은 태그 `pre-pivot`) | 검색과 색인, "제공 안 됨" 모양을 가져간다. 모델은 타입 있는 타입·동작·명령·팩으로 바뀐다 |
| `legacy\crates\hbs_plan` | 새 크레이트는 1단계부터 썼다. 지움(3단계 끝, 원천은 태그 `pre-pivot`). 편집 영향(`src/impact.rs`, `tests/impact*.rs`, `tests/preview.rs`)은 6단계 계획 비교가 태그에서 건진다 | 가져가는 것: 사실/결과/문제의 모양, 자원 관계 알고리즘, 편집 세션과 영향 비교, 측정 예의 틀. 시간 모델, 이유 약 60종, 시험 기대값(원천의 두 배 분량)은 새 명세에서 새로 쓴다. `git mv`로 되살리지 않는다 |
| `legacy\crates\hbs_debug` | 옮김 끝(3단계에 새 크레이트로 썼다). 지움(3단계 끝, 원천은 태그 `pre-pivot`) | 중단점, 조작, 재생 조작 표와 그 시험을 가져간다. 실행 중 절반은 엔진 사건의 거울로 새로 쓴다 |
| [`hbs_rpc`](../../crates/hbs_rpc) | 유지하고 확장 | 원천에 옛 도구 결합이 없다. 더하는 것은 작지 않다: 서버 루프, 기한, 한도 있는 회수, 우선순위 칸, `SafeOnEof`. 1단계에 한다 |
| 옛 실행 도구의 클라이언트 크레이트 | 지움(0단계, 원천은 태그 `pre-pivot`) | 세 갈래 시작 결과, 요청과 응답 짝짓기, 가드 토큰, 능력 확인의 생각만 `hbs_engine`, `hbs_link`, `hbs_engine_client`, `hbs_wire`에서 다시 쓴다 |
| 옛 실행 도구의 대역 크레이트 | 지움(0단계, 원천은 태그 `pre-pivot`). 감독기 파일은 `hbs_testkit`으로 옮김 끝(1단계) | 한도 있는 감독기 파일만 `hbs_testkit`으로 간다. 결정적 상태 기계와 결함 시나리오의 방식은 `hbs_sim`이 잇는다 |
| `legacy\crates\hbs_agent` | 남김(6단계에 `git mv`로 가져와 고친다) | ACP, 작업공간, 정책이 남는다. 첨부와 제안이 어떤 `hbs_text` 문서에도 동작하게 한다. 프롬프트는 새로 쓴다 |
| `legacy\crates\hbs_knowledge_mcp` | 남김(6단계에 가져와 고친다) | 서버 루프가 남는다. 스냅샷 v2, 쪽 나눔, `check`와 `plan` 도구 |
| `legacy\crates\hbs_project` | 지움(3단계 끝, 원천은 태그 `pre-pivot`). 대화 모델(`src/conversation/`)은 6단계의 `hbs_assist`와 대화 뷰가 태그에서 건진다 | 파일 IO와 CAS 저장, 판과 신선도, 문서 서비스, 선택, 작업공간, 설정 문서 편집기, 대화 표시는 옮긴다. 실행 절반(약 1만 줄과 그 시험)은 옛 실행기의 job API라 버린다. 저장소 기록의 방식(잠금, 의도 먼저 쓰기, 재전송 없음)은 `hbs_run_store`와 `hbs_machine_store`가 잇는다 |
| [`hbs_ui`](../../crates/hbs_ui) | 유지하고 확장 | 도메인 의존이 없다. 문서 편집기 위젯이 가장 큰 추가다 |
| [`hbs_shell`](../../crates/hbs_shell) | 고친다 | 등록, 영역, 키맵이 남는다. 문서 탭, 명령 팔레트, 배치 저장을 더한다. 작은 변경이 아니다 |
| `legacy\crates\hbs_view_source` | 옮김 끝(2단계에 다시 썼다). 지움(3단계 끝, 원천은 태그 `pre-pivot`) | 줄 목록이 여러 줄 편집기가 된다 |
| `legacy\crates\hbs_view_slot` | 옮김 끝(3단계에 `hbs_view_steps`로 새로 썼다). 지움(3단계 끝, 원천은 태그 `pre-pivot`) | 카드 트리, 키보드 편집, 반영 전 미리보기의 틀을 가져간다. 자유 글 대신 타입 있는 폼이다 |
| `legacy\crates\hbs_view_diagram` | 옮김 끝(3단계에 새로 썼다). 지움(3단계 끝, 원천은 태그 `pre-pivot`) | 가상화한 행 캔버스와 출처 라벨을 가져간다. 그림 종류와 규칙은 새 계획에서 온다 |
| `legacy\crates\hbs_view_command`, `legacy\crates\hbs_view_problems`, `legacy\crates\hbs_view_settings` | 옮김 끝(`hbs_view_settings`는 2단계에, 나머지 둘은 3단계에 새로 썼다). 지움(3단계 끝, 원천은 태그 `pre-pivot`) | 패널 틀과 목록 구조가 남는다. 내용은 새 레지스트리와 계획에서 온다 |
| `legacy\crates\hbs_view_explorer`, `legacy\crates\hbs_view_conversation` | `hbs_view_explorer`: 옮김 끝(2단계에 새로 썼다. `git mv`가 아니다). 지움(3단계 끝, 원천은 태그 `pre-pivot`). `hbs_view_conversation`: 남김(6단계에 `git mv`로 가져와 조금 고친다) | 거의 범용이다 |
| `legacy\crates\hbs_view_run` | 옮김 끝(3단계에 다시 썼다). 지움(3단계 끝, 원천은 태그 `pre-pivot`) | 옛 job 어휘가 전체에 있다. 꺼진 이유 표시와 결과 투영의 생각을 건진다 |
| `legacy\crates\hbs_view_connection`, `legacy\crates\hbs_view_knowledge` | 지움(3단계 끝, 원천은 태그 `pre-pivot`) | 벤치 패널과 팩 상태 항목이 대신한다. 팝업은 `hbs_ui`의 팝오버로 올린다 |
| `legacy\crates\hbstudio` | 옮김 끝(2단계에 다시 썼다). 지움(3단계 끝, 원천은 태그 `pre-pivot`) | 조립만. 닫기 확인과 둘째 창의 틀이 남는다 |

추정(측정이 아니다): 약 20만 줄 가운데 그대로 또는 작은 수정으로 넘어오는 것이 약 30%(`hbs_ui`, `hbs_shell`, `hbs_rpc`, `hbs_agent`, 탐색기와 대화 뷰, `hbs_project`의 범용 절반, `hbs_text`로 가는 핵과 속성 시험). 설계, 알고리즘, 시험 틀을 건져 다시 쓰는 것이 약 20%. 지우는 것이 약 50%. 엔진, 프로토콜, 드라이버, 시뮬레이터, 새 화면은 그 위에 새로 쓴다.
