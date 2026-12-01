# FU3-FIX-E 보고
- rev: 21 | package: FU3-FIX-E | status: done
- branch: pkg/FU3-FIX-E | commit: 7b591a3eb7cfe4545039c186ada6e7157bb1485b | gate: PASS

> 주도 세션이 옮김: 하위 에이전트의 마지막 메시지에 든 보고의 요지다(항목, 근거, 시험은 그대로). 2회차(문서 몫)는 `fix-2.md`.

## 변경 요약
- **R-F2 (차단): 고침.** AI 조작의 글에 엔진(`hbs.exe`)이 쓴 글이 실리면 그 글 속의 호스트 절대 경로를 자리로 바꾼다(J91).
  - 대상 글: `could_not_perform`의 이유, `get_state`·`get_run`의 실행 상태 낱말.
  - 거부의 사실은 남는다: 종류와 낱말, 입력, 시스템 원인.
  - 전송은 엔진의 글을 글로만 싣는다. 전송 필드를 바꾸지 않고 사람의 화면도 바꾸지 않으려고, 앱이 글 속에서 경로를 찾는다.
  - 새로 둔 것: `hbs_engine_client::engine_words_with_paths`, `Places { Written, Shown(show) }`.
  - 고친 길:
    - `RunOutcome::message_with_paths`: 거부의 `usage`·`load` 세부, 엔진의 두 언어 글과 한국어 `message`, 끝 원인과 제어 오류의 글
    - `RunView::state_words_with_paths`
    - `EngineEnd::detail_with`, `ClientError::detail_with`
  - 자리를 짓는 곳은 조립의 새 `HostPlaces::place`다. 차례대로 본다:
    1. 열린 프로젝트 아래면 상대 경로(최종 이름도)
    2. 그 실행의 기록 폴더 아래면 `실행 기록`
    3. 이 PC의 저장소 아래면 새 역할 `PC 저장소` / `PC store`
    4. 설치의 엔진과 그 폴더면 `engine_place`의 이름
    5. 그 밖은 `실행 입력`
  - 닿는지 먼저 확인했다: `tests/aic_f/places.rs`의 `an_engines_load_refusal_names_its_host_locations_by_their_places`(실제 조작 서버와 재생 상대, 손 대본 `refused-load.script`).
    - 이 PC의 신뢰 기록을 깨 둬도 앱은 `run.start`를 엔진에 보냈다. 앱이 엔진보다 먼저 막지 않는다.
    - 고치기 전: 이유에 기록 폴더와 `\\?\…` 최종 이름이 나와 실패했다.
    - 고친 뒤: `Engine detail · Run record: EXAMPLE system text · Engine text · hbs: Run record: could not create: EXAMPLE system text · welcome.hbt`. 한국어와 `get_state`·`get_run`도 같다.
  - 실제 엔진 쪽은 코드로 확인했다: `apply_trust`의 `CliError::Machine` → `Load { path: None, detail: "{error:?}" }`, 글은 `machine_error_in`. 그 꼴은 손 값으로 시험했다(`hbs_runs`, `hbs_engine_client` `tests/protocol/places.rs`).
- **R-F1 (주요): 고침.** 다이제스트 불일치 거부는 어느 언어로도 최종 이름을 싣지 않고 프로젝트 경로로 말한다.
  - 시험: `aic_f::places::an_engines_digest_refusal_names_the_file_by_its_project_path`(손 대본 `refused-digest.script`).
  - 고친 뒤 한국어는 `입력 해시 불일치 · welcome.hbt · <기대> / <실제> · 엔진 원문 · hbs: welcome.hbt: 다이제스트가 다르다: …`다.
- **같은 꼴의 길: 고침.**
  - 벤치 고장: `BenchFault::description_with`, 그 밖은 `벤치 입력`.
  - 엔진을 쓸 수 없는 까닭: `SpawnFailed`가 `ClientError::detail_with`를 쓴다.
  - 실행 패널이 조작에 알리는 실패: `Launch::fail_engine`, `engine_words_placed`.
  - `bench_preflight`의 문제 행: `placed_observation`.
- **계약: 고침.**
  - 계약 59 7절: 「엔진이 쓴 글은 그대로다」를 J91로 바꾸고 「엔진이 쓴 글」 소절, 역할 `PC 저장소`, 「가림」의 한 줄, 13절의 7을 더했다.
  - `hbs_runs.md` 64행, `hbstudio.md` 1184행의 같은 뜻 줄을 바꿨다.
  - `hbs_engine_client.md`, `hbs_station.md`, `hbs_view_run.md`에 새 표면을 적었다.
  - `hbs_cli.md`는 그대로다. 엔진이 쓰는 글이 바뀌지 않았다.
- **변이 확인.** `Places::engine`의 `Shown`이 글을 그대로 돌려주게 바꾸면(고치기 전의 동작) 새 시험이 모두 실패했다. 되돌리니 모두 통과했다.
  - `hbs_engine_client`의 둘, `hbs_runs`, `hbs_station`, `hbs_view_run`, `hbstudio`의 단위 시험과 `aic_f::places`의 끝에서 끝 둘.
  - 벤치 닫기의 끝에서 끝(`aic_f::bench::a_refused_close_names_the_engines_host_locations_by_their_places`)은 변이로 돌리지 않았다.

## 수용 기준별 근거
1. 길마다 고침과 시험이 있고, 고치기 전에는 실패한다(위 변이 확인).
2. 엔진이 쓴 글이 실리는 자리를 훑은 목록(13행):
   - 고친 일곱: 시작 거부, 실행 상태, 오류 답·끝·결과 불명, 벤치 고장, 엔진을 쓸 수 없는 까닭, 실행 패널의 실패, preflight 문제 행.
   - 고치지 않은 여섯과 까닭: 기록의 값, stop·pause·debug의 답, `bench_state`의 고정 낱말, 사용자가 쓴 값(J68), 조작 글에 실리지 않는 증거 `detail`과 엔진의 표준 오류.
3. 전송 필드, 기록 판, `hbs_cli`의 코드와 엔진의 글은 그대로다. 사람의 화면은 `Places::Written`으로 지어 바이트가 앞과 같다.
4. 핵심 gate PASS.

## 설계 결정과 이유
- **값이 없으면 글 속에서 찾는다.** 찾는 꼴은 그대로 쓴 꼴과 따옴표 글의 꼴(`Debug`·JSON의 겹친 역슬래시와 문자 부호)이다. 값으로 지닌 자리는 앞처럼 값으로 짓는다(J89 N2).
- **끝을 모르면 숨기는 쪽으로 틀린다.** 경로의 끝을 가를 수 없으면 그 낱말까지 자리 하나로 이름 짓는다. 호스트 경로의 조각은 남지 않는다.
- **화면은 다른 길(`Written`)로 짓는다.** 화면의 바이트가 달라지지 않게 하려는 것이다.
- **`Places`의 자리.** `hbs_runs`와 `hbs_station`이 함께 쓰는 가장 아래 크레이트(`hbs_engine_client`)에 두었다. `hbs_station`이 다시 내보낸다.
- **역할은 앱이 아는 자리만 쓴다.** 기록 폴더, PC 저장소 뿌리, 설치의 엔진이다. 신뢰 기록을 `실행 입력`이라 부르지 않으려고 `PC 저장소`를 더했다.

## gate 출력
```
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1905 file(s) from 58 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 491 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, links, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것
- **찾지 않는 꼴 셋.** 드라이브 없는 뿌리 경로(`\Users\…`), `//server/share`, 첫 글자가 ASCII가 아닌 공유 서버 이름. 엔진은 `std::path::absolute`와 최종 이름으로 경로를 지어 이런 꼴을 쓰지 않는다(코드로 확인).
- **경로가 아닌 private 값.** 장비 연결 실패의 글(`CliError::Link`의 `detail`)이 장비 주소를 실을 수 있다. 판정 J93: 프로젝트 벤치 파일의 내용이라 그대로다.
- **실제 엔진의 신뢰 기록 실패.** 끝에서 끝으로는 보지 못했다. 엔진 모드는 PC 저장소를 이 PC의 알려진 폴더(소유자의 앱 자료)에서 정하기 때문이다. 엔진 쪽은 코드로, 앱 쪽은 재생 상대와 손 값으로 봤다.

## 의존성과 lock 변경
없음.

## 문서에 고칠 것
- `docs/spec/ux.md` 3절: 새 역할 `PC 저장소` / `PC store`.
- `docs/spec/functional-spec.md` AI 조작 절: 「엔진이 쓴 글」(J91).
- `docs/manual/README.md` AI 조작 절: 엔진 거부의 글과 다이제스트 불일치.
- `docs/architecture/code-map/io.md`, `app.md`: 새 표면과 시험 대본.
- `docs/process/handover.md` 3.4절: R-F1, R-F2 닫힘(FU3-FIX-E).

## 리드에게 요청
1. 엔진 글 속의 장비 주소에 「가림」을 걸지(판정 J93: 걸지 않는다).
2. 렌즈 A 검토 에이전트의 별도 검토(R-F2가 차단).

REPORT FU3-FIX-E 7b591a3eb7cfe4545039c186ada6e7157bb1485b gate=PASS
