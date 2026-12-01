# FU3-FIX-E 검토 (렌즈 A 재검토, 수정 회차)
- reviewed_commit: 7b591a3eb7cfe4545039c186ada6e7157bb1485b | base: 899fadf574a10fc94906b6a97545a4dfd4b88f1a | verdict: PASS

> 주도 세션이 옮김: 렌즈 A 검토 에이전트의 마지막 메시지 본문(요지 그대로)이다.

## 수행한 검증
- 읽은 문서: `packages/FU3-FIX-E/`의 `brief.md`(J91), `fix-2.md`, `scope.txt`, 내 재검토 `review-A-2.md`.
- 읽은 차이: `g1`에서 `git diff 899fadf5..7b591a3e` 28개 파일, 커밋 하나. 메시지는 영어, 귀속 줄 없음, 경로는 범위 안. 새 손 대본 셋과 시험 값은 `EXAMPLE`과 문서용 값뿐이다.
- 글 속 경로 찾기(`hbs_engine_client/src/places.rs`의 `engine_words_with_paths`, `start`, `found_at`, `unopened`, `trailing`, `character_code`)를 손으로 따라갔다. 찾지 못하는 꼴을 찾았다(E-F1).
- 엔진 글이 AI 조작의 글에 실리는 자리를 따라갔다: `RunOutcome::message_with`, `RunView::state_words_with`, `EngineEnd::detail_with`, `ClientError::detail_with`, `remote_detail`, `ProtocolFault::detail_with`, `rpc_error`, `hbs_station`의 넷, `hbs_view_run`의 `fail_engine`·`engine_words_placed`, 조립의 `HostPlaces::place`, `host_places`, `run_state`, `bench_fault`, `placed_observation`, `preflight_problems`, 시작 거부의 `could_not`.
- 남은 길도 훑어 경로를 싣지 않는다고 판단했다: `launch.rs`의 `self.fail(`, `get_record`의 증거 행, `verdict_text_in`, `bench.status_in`, `assembly_bench.rs`의 엔진 세션 끝 알림.
- 엔진 쪽이 실제로 쓰는 꼴을 대조했다: `hbs_cli/src/engine_control.rs`의 `refusal`, `refusal_words`, `not_started`, `text.rs`의 `machine_error_in`, `hbs_machine_store`의 `StoreError`·`StoreRoot`. 자리표시자 바로 앞이 글자나 숫자인 문자열은 검색해서 없었다.
- 새 시험의 단언을 읽었다.
- cargo, gate, 시험은 돌리지 않았다.

## 수용 기준 대조
1. 길마다 고침과 시험: 충족이다. 화면 쪽은 `Places::Written`으로 바이트 그대로임을 본다. R-F2의 도달도 시험의 전제로 확인했다(신뢰 기록이 깨져도 앱이 시작을 막지 않고 엔진의 거부가 답이다).
2. 엔진 글이 실리는 자리의 목록: 계약 59 §7 「엔진이 쓴 글」과 `hbs_engine_client.md`·`hbs_runs.md`에 있다.
3. 전송 필드와 기록 판: 바뀌지 않았다.
4. 핵심 gate: 보고를 받지 않아 확인하지 못했다.

## 결함

### 이전 결함의 상태
- **R-F1 [주요] 해결.** 다이제스트 불일치의 `path`는 `places.path`로, 한국어 `message` 속 `\\?\…`는 `places.engine`이 찾아 `HostPlaces::place`(`relative_in`)로 바꾼다. 두 언어 모두 최종 이름이 없다.
- **R-F2 [차단] 해결.** 적재 거부의 `detail`(`Debug` 꼴)과 `words`·`message`(그대로 쓴 경로)를 찾아 자리(`PC 저장소`, `실행 기록`, `engine_place`, `실행 입력`)로 바꾼다. 시스템 원인은 남는다. 같은 꼴도 같은 함수를 지난다. 열린 폴더가 프로젝트의 하위 폴더인 경우를 실제 조작 서버로 본 시험이 있다.

### 새 결함

**E-F1 [경미] 글 속 경로 찾기가 놓치는 꼴이 있다. 계약은 「모두 찾아」라고 한다**
- 위치: `crates/hbs_engine_client/src/places.rs`의 `start`, `found_at`, `character_code`, `unopened`. 계약 59 §7 「엔진이 쓴 글」, `hbs_engine_client.md`의 「글 속의 자리」.
- 실패 방식: 다음 꼴은 경로의 전부나 꼬리가 남는다(코드로 따라감).
  - 드라이브 앞이 ASCII 글자나 숫자(`x86C:\…`)
  - 서버 이름이 글자·숫자로 시작하지 않는 공유
  - 드라이브 없는 경로: 뿌리 상대, NT 이름, 앞이 잘린 꼬리
  - `Debug` 꼴 이름 안의 짝 없는 대리 부호
  - 열지 않은 닫는 괄호가 든 폴더 이름
  - 그대로 쓴 글의 겹친 구분자
- 엔진과 그 의존이 지금 쓰는 글 가운데 이 꼴을 짓는 자리는 찾지 못했다. 그래서 경미다.
- 기대: 계약이 찾는 꼴과 남는 꼴을 그대로 적거나, 그 꼴도 찾는다.

**E-F2 [경미] 프로젝트 밖 경로 뒤에 쌍점 없이 이어진 실패 낱말이 자리 이름에 묻힌다**
- 위치: `places.rs`의 `found_at`, `HostPlaces::place`.
- 실패 방식: `hbs: <밖의 경로> · profile chain exceeds 8 layers` → `hbs: 실행 입력`. `<밖의 경로> · Unavailable (input limit): size …` → `실행 입력: size …`. 프로젝트 안의 경로는 나머지 낱말이 남는다.
- 기대: 밖의 자리도 실패의 종류 낱말은 남는다. 경로의 조각은 남기지 않는다.

## 계약의 문제
- J93과 `bench_preflight` 문제 행의 장비 신원 상태 낱말(`status_text_in(&device.identity)`), 연결 이름. 계약 59 §7 「가림」의 「시리얼, 장비 신원은 어떤 사실에도 싣지 않는다」와의 관계는 확인하지 않았다.
- E-F2의 두 문장(「거부의 사실은 남는다」와 「낱말이 자리 이름에 묻힌다」)이 같은 절에 있다.

## 확인하지 못한 것
- cargo, gate, 시험, 구현 보고와 gate 출력.
- E-F1의 꼴이 실제 엔진 글에 나오는지. 엔진 쪽 `CliError`의 모든 변형을 끝까지 열거하지 않았다.
- 앱의 `machine_root`와 엔진의 저장소 뿌리가 같은 철자인지(다르면 `PC 저장소` 대신 `실행 입력`. 경로는 나가지 않는다).
- `RunError::InvalidInput`으로 싸인 디버그 조작 답의 엔진 글이 AI 조작의 글에 닿는 길.
- 2회차(문서만)의 커밋.

REVIEW FU3-FIX-E 7b591a3eb7cfe4545039c186ada6e7157bb1485b verdict=PASS
