# 계약 36 — 시뮬레이션 실행과 결과

## 요청과 모델 사건

`Runs::new(cx)`는 현재 실행과 마지막 요청이 없고 이력이 `NotRead`인 gpui 엔티티를 만든다. `RunsSnapshot`과 그 안의 실행·프레임·결과는 불변이며 `Arc`로 공유한다. `RunsEvent::Changed`는 새 발행본, `Opened`는 요청한 기록 폴더와 그 읽기의 성공 또는 오류다. 최초 상태에서 읽은 이력 수를 0으로 보이지 않는다.

`start(generation,control,request,cx)`는 Station의 같은 세대의 송신 손잡이를 받는다. 실행은 한 번에 하나다. `RunRequest`는 저장된 테스트 파일 하나의 경로·digest, leaf부터 차례대로 적힌 DUT 프로필 사슬과 각 파일의 digest, 저장한 전체 입력 목록과 결합 digest, 선택과 출력 부모를 지닌다. 단일 테스트 선택에는 그 테스트 하나만 가리키는 이름(첫 `id`, 없으면 제목. 판단 D-16), 태그 선택에는 그 이름을 보낸다. 파일 선택은 전체다. 저장 입력을 만든 호출자가 사슬과 원문 입력을 확정한다. 모델은 이름이나 확장자로 부모를 추측하지 않는다. 바이트·포트·벤치 선택·무장 필드가 없다. `RunId`는 앱 내부의 핸들이며 기록 실행 id와 별개다.

시작 요청이 받아들여지면 `Starting`이다. 성공 답이 폴더를 주면 `Running`이다. 시작 안 됨이면 `Ended(Refused)`이며 엔진의 분류와 자료와 글을 33d의 `NotStarted` 값으로 보존한다. 시작 뒤 답을 잃었으면 `Ended(OutcomeUnknown)`이며 알려진 폴더, 판정, 종료 코드가 없다. 요청을 다시 보내지 않는다. 시작 뒤 사전 점검이 거부되면 종료 코드 2의 `Finished`이고 거부는 기록에 있다. 결과가 없다는 사실은 `ResultsError::NoRecord`다.

`receive(generation,event,cx)`는 Station의 단일 수신자에서 온 현재 세대 사건을 받는다. 진행은 최신 위치이고 프레임은 바깥부터 테스트·그룹·step이다. 모델은 33d Frame의 제목, step 참조와 반복 경로를 그대로 보존한다. 모르는 종류에는 받은 철자가 남는다. 위치 낱말은 `실행 중`이다. 건너간 진행 알림을 전부 복원하지 않는다. `stop(id,cx)`는 정지(`run.stop`)를 보낸다. 엔진이 요청됨을 답한 뒤 `StopRequested`이고, 엔진이 실행을 끝낸 뒤에 `Ended(Stopped)`다. 받아들여진 첫 정지는 정리를 거치고, 그 뒤의 두 번째 정지는 정리를 건너뛰고 안전 순서로 간다. 같은 정지를 두 번 보내지 않는다: 첫 정지와 두 번째 정지는 각각 한 번 가고, 정지의 응답을 기다리는 동안에는 아무 정지도 보내지 않는다(아래 「정지 요청, 실행의 끝과 그 원인」). 실행 도중 제어가 끝나면 원인을 `EngineEnded`에 적고 기록에 없는 판정을 만들지 않는다. 실제 프로세스의 종료는 Station이 따로 관찰한다.

### FX-MRG3 · 시작 거부의 글 (FX-CLI3)

`Ended(Refused)`의 `NotStarted`는 엔진이 실은 두 언어의 글 `words`(전송 `reason {en, ko}`, `hbs_wire.md`의 「FR 수정 FX-CLI3」)를 지닐 수 있다. 모델은 그 값을 받은 그대로 두고 분석하지 않는다. `RunOutcome::message_in(lang)`은 거부의 종류와 자료로 지은 자기 글(입력 다이제스트 불일치, 실행 중인 테스트가 있음, 엔진의 세부 `엔진 원문: <세부>` / `Engine raw text: <detail>`, 이 버전이 모르는 값) 뒤에 엔진의 글을 창의 언어로만 붙인다.

- `words`가 있으면(엔진은 `usage`와 `load`에 싣는다) 그 언어의 글이다: ` · Engine raw text: <영어>` / ` · 엔진 원문: <한국어>`(꾸러미 UXR-L2. 앞에는 ` · Engine text · <영어>` / ` · 엔진 원문 · <한국어>`, 세부는 `Engine detail · ` / `엔진 세부 원문 · `였다).
- 없으면(`digest_mismatch`, `busy`, 앞 판의 엔진) 영어 창은 자기 글뿐이다. 엔진의 한국어 `message`를 영어 창에 붙이지 않는다. 한국어 창은 ` · 엔진 원문: <message>`다. `message`는 엔진이 쓴 한국어 글이다.
- 시험: `tests/runs/refusal_words.rs`.

### FX-SIMMON · 실행의 이름과 모니터 구독 (판정 97)

- `RunView`에 두 필드를 더했다: `generation: u64`(실행을 시작한 Station 세대)와 `engine_run: Option<Arc<str>>`(시작 답 `Started`가 준 엔진의 실행 id, 답 전과 거부된 시작에는 없음). 조립이 그 둘로 모니터가 보이는 실행 모니터가 이 실행의 것인지 가린다(`hbs_station`의 `RunMonitor`의 세대와 id). `RunId`는 여전히 앱 안의 핸들이다.
- `Runs::subscribe_run_monitors()`: 그 뒤의 시뮬레이션 시작은 실행의 모니터를 구독한다(`StartRequest::monitor = Some(true)`, `hbs_wire.md`의 「FX-SIMMON · 시뮬레이션 실행의 모니터」). 모니터를 보이는 조립이 한 번 부른다. 부르지 않으면 시작의 바이트는 앞과 같다(N 차선의 손 대화록과 견주는 이 크레이트의 시험이 그대로다). 벤치 실행은 구독하지 않는다(그 증거는 연결의 모니터다). 모니터의 배치(`ClientEvent::Monitor`)는 실행의 진행이 아니라 `receive`가 받지 않는다.
- 시험: `src/control.rs`의 `file_single_test_and_tag_send_the_saved_paths_and_unchanged_digests`(구독은 시뮬레이션 시작에만, 그 밖의 바이트는 같음).
- **실행 상태 낱말과 아이콘 수준(수정 F3).** `RunView::state_words(lang) -> String`과 `RunView::state_tone() -> RunTone`(`RunTone { Info, Warning, Error }`)이 실행의 상태를 말하는 화면 모두의 한 대응이다: 실행 패널의 상태 줄과 아이콘, 디버그 띠의 끝 낱말, 모니터의 머리. 낱말은 도는 동안 단계 낱말(`시작 중`, `실행 중`, `정지 요청됨`), 끝나면 `RunOutcome::message_in`, 결과 없이 끝났으면 `끝남 · 결과 불명`이다. 수준은 시작 중·실행 중·`끝남` `Info`, 정지 요청됨·정지 완료·결과 불명과 결과 없는 끝 `Warning`, 제어 상실·제어 오류·엔진 종료·시작 거부 `Error`다(ux 3절 「라벨의 아이콘」). 시험: `tests/runs/state_words.rs`(모든 단계와 끝 원인, 두 언어).

### FX-START · 실행의 선택: 여러 파일, 이미지, 실제 속도, 여러 프로필 (판정 96 물결 3, 판단 D-28의 화면 몫)

- **`RunChoices`.** 요청 밖의 실행 선택이다(`Default`는 요청의 파일 하나, 프로필의 이미지, 가상 시계): `more: Arc<[RunMoreFile]>`(첫 파일 뒤의 테스트 파일, 각 `RunMoreFile {file, input_digest}`), `images: Arc<[RunImage]>`(`RunImage {name, path}`: 프로필이 선언한 이름과 고른 파일, CLI `--image`), `real_time: bool`. 파일이 여럿이면 `RunRequest::input_digest`는 첫 파일의 것(그 파일 하나의 실행 입력 다이제스트)이고 `RunRequest::inputs`는 모든 파일의 입력을 지닌다.
- **시작.** `Runs::start_with(generation, control, request, choices, debug, cx)`가 하나의 시작이다(뒤에 바뀜, MON-FIX2: 첫 인자가 `StartSession`이다. 아래 「MON-FIX2」 절). `start`는 기본 선택, `start_debug`는 기본 선택과 디버그다. 시작 줄은 파일 하나면 앞과 같은 `input_sha256`, 여럿이면 파일 차례의 `test_inputs`(`hbs_wire.md` 25.1.1절), 이미지는 `images`, 실제 속도는 시뮬레이션 시작에만 `real_time: true`다. 벤치 시작은 실제 속도를 싣지 않는다. 기본 선택의 시작 바이트는 앞 판과 같다.
- **`RunView::choices`, `RunsSnapshot::last_choices`.** 실행이 가진 선택과 마지막 실행의 선택(「마지막 실행 다시」가 같은 파일·이미지·속도로 돈다).
- **여러 DUT 프로필(`RunSeries`).** `Runs::begin_series(profiles, cx)`가 프로필 차례의 실행들을 연다. 그 뒤 시작하는 실행은 그 차례의 실행이고, 끝난 실행이 `RunSeries::ended`에 차례대로 쌓인다(각자 자기 기록). `Runs::stop_series(why, cx)`는 아직 돌지 않은 프로필이 돌지 않는 까닭(두 언어)을 남긴다. 실행을 하나씩 여는 것은 화면(`hbs_view_run`)이고 모델은 세지 않는다. `RunsSnapshot::series`가 마지막 선택의 것이다. `RunSeries::worst_first()`는 끝난 실행을 명령줄의 종료 코드 차례(4, 2, 1, 0, 3, `hbs_cli.md` 20.7.1)로, 종료 코드가 없는 실행(시작 거부, 결과 불명, 엔진의 끝)을 맨 앞에 두며 같은 것끼리는 돈 차례다. `RunOutcome::exit_code() -> Option<u8>`는 그 코드다(기록 크레이트 없이 화면이 쓴다).
- **차례의 수명(`fix.md` F2).** 차례가 도는 동안(멈추지 않았고 끝난 실행이 프로필보다 적음) 시작한 실행만 그 차례의 실행이다: `RunView::in_series`가 참이고, 끝나면 `RunSeries::ended`에 들어간다. 그 밖의 시작(차례가 끝나거나 멈춘 뒤, 차례 없는 실행)은 `RunsSnapshot::series`를 지운다: 앞 차례의 줄은 그 차례의 실행에만 붙는다.
- **시험.** `src/control.rs`의 `a_run_of_two_files_an_image_and_real_speed_is_the_hand_transcripts_start`(손 대화록 `fixtures/s9/start/start.transcript`의 시작 줄과 바이트로 같음), `tests/runs/fx_start.rs`(가장 나쁜 실행이 앞, 코드 없는 실행이 맨 앞, 같은 코드는 차례 유지). 차례 뒤의 한 실행은 `hbstudio`의 `fx_start::two_profiles_are_two_runs_and_the_worst_stands_first`가 본다. fixture: `fixtures::series(profiles, ended, stopped)`, `fixtures::ended_run(profile, code)`(차례의 실행), `fixtures::run_of_no_series()`.

### AI 조작: 시작한 쪽 (계약 59, ADR 0045)

- **시작.** AI 조작의 시작만 시작한 쪽을 엔진에 알린다(`run.start`의 `requested_by`, `hbs_wire.md`의 「시작한 쪽」). 실을 자리는 시작의 선택이다: `RunChoices::started_by: Option<hbs_record::started_by::StartedBy>`. `Default`는 `None`(멤버 없음)이다: 사람의 시작은 지금 바이트 그대로이고, AI 조작의 시작만 조립이 `Some(Agent { agent, approval })`를 준다(`hbstudio.md`의 「AI 조작의 조립」). 「마지막 실행 다시」는 사람의 단추이므로 `None`이다(앞 실행의 시작한 쪽을 물려받지 않는다).
- **보이기.** `RunView::started_by`는 그 실행의 선택의 값이다. 이력의 `RunEntry`와 결과(`RunResults`)는 기록 머리의 `started_by`(`hbs_record`의 `StartedByRecord`, 없으면 `None`)를 그대로 지닌다. `None`은 AI 조작이 시작하지 않은 실행이다(`hbs_control_mcp.md` 8절). 화면은 그때 시작한 쪽의 줄을 그리지 않는다(`hbs_view_results.md`).
- **기록 읽기(계약 변경 꾸러미 AIC-F, 꾸러미 BB3-FIX-OP가 지움).** 앞 판의 `Runs::read_record`는 제품에서 부르는 곳이 없어 지웠다(리뷰 BB3-UI F9). AI 조작 `export_record`와 `get_record`는 조립의 배경 실행기에서 `RunResults::read_from`으로 기록을 읽는다: `RunsEvent::Opened`를 내지 않으므로 결과 보기는 바뀌지 않는다(`hbs_control_mcp.md` 3.2절, `hbstudio.md`).
- **기록 폴더의 자리 낱말(리뷰 BB3-FN F14, 꾸러미 BB3-FIX-OP).** 기록 폴더를 말하는 저장소와 정리의 이유(이력의 읽지 못한 행, 끊긴 삭제)는 그 폴더 아래의 파일을 폴더에서의 이름으로, 폴더 자신(과 그 밖의 자리)을 그 글의 언어의 낱말 `record` / `기록`으로 말한다(앞 판은 두 언어 모두 영어 `record`). 시험: `src/load.rs`의 `a_record_folders_reason_names_it_in_the_words_language`.
- **테스트 id(계약 변경 꾸러미 AIC-F 수정 회차 2).** `RunResults::test_id(&self, step: &StepRef) -> Result<Option<Name>, ExportFailure>`: 그 `test` 줄의 테스트의 id를 CSV 내보내기가 짓는 그대로 준다(`hbs_record::input_test_ids`를 기록의 입력 사본에). `None`은 `id` 줄이 없는 테스트다. 사본이 없으면 `ExportFailure::Input`, 사본에 그 테스트가 없거나 id가 둘이면 `ExportFailure::Bytes`다. AI 조작 `get_record`의 `tests[].id`다.
- **구현(구현 꾸러미 AIC-R).** 셋은 메서드다. 값은 한 곳(선택, 머리)에만 있고 따로 지니지 않는다.

### AI 조작: 고른 파일과 자리의 글 (꾸러미 BB2-FIX-FN, FU3-FIX-A)

리뷰 FU3의 A-F1, A-F3, A-F5와 D-F1이 이 표면을 계약에 적으라고 했다.

```rust
pub struct RunChoices { /* 앞의 멤버 */ pub selected_file: Option<Arc<Path>> }
impl RunResults {
    pub fn read_from(folder: &Path) -> Result<Arc<RunResults>, ResultsError>;
    pub fn test_id_lookup(&self) -> impl FnMut(&StepRef) -> Result<Option<Name>, ExportFailure> + '_;
}
impl ResultsError { pub fn message_with_paths(&self, lang: Language, show: impl Fn(&Path) -> String) -> String; }
impl ExportFailure { pub fn message_with_paths(&self, lang: Language, show: &dyn Fn(&Path) -> String) -> String; }
impl RunOutcome { pub fn message_with_paths(&self, lang: Language, show: &dyn Fn(&Path) -> String) -> String; }
impl RunView { pub fn state_words_with_paths(&self, lang: Language, show: &dyn Fn(&Path) -> String) -> String; }
```

- **고른 파일의 최종 이름.** `RunChoices::selected_file`은 AI 조작이 검사한 첫 테스트 파일의 최종 이름(`HeldPath::path`)이다. 엔진에 넘기는 시작 줄의 파일 경로만 그것을 쓴다(`start_with`). 요청의 파일(`RunRequest::file`)은 작업공간의 이름 그대로다: 실행 패널, 기록 머리, AI 조작 `get_run`의 `file`이 그 이름을 말한다(리뷰 FU3 A-F3). 「마지막 실행 다시」의 `last_choices`에는 싣지 않는다(`started_by`처럼).
- **기록 하나의 읽기.** `RunResults::read_from(folder)`는 `open_record`와 같은 읽기와 접기를 부른 쪽의 스레드에서 한다(결과 보기와 사건은 그대로). AI 조작 `get_record`와 `export_record`가 배경 실행기에서 부른다.
- **테스트 id의 묶음 조회.** `test_id_lookup()`은 `test_id`와 같은 답을 주고, 한 쪽의 테스트가 같은 입력 사본을 한 번만 색인하도록 그 사본의 id 표를 쥔다.
- **자리의 글.** `*_with_paths`는 같은 이름의 글(`message_in`, `state_words`)에 각 자리를 `show`가 고른 이름으로 싣는다: 기록의 파일과 폴더, 입력 사본의 자리, 내보내기의 대상과 남은 임시 파일, 엔진 거부가 되돌려 준 입력의 경로, 엔진이 쓴 글이 지닌 자리(아래). 이름 없는 쪽은 `show`가 경로 그대로인 것이다. AI 조작의 글이 열린 프로젝트의 자리를 말한다(계약 59의 7절, 판정 J84).
- **엔진이 쓴 글의 자리(꾸러미 FU3-FIX-E, 판정 J91, 리뷰 FU3 렌즈 A 재검토 R-F1·R-F2).** 앞 판의 「엔진이 쓴 글은 그대로다」는 바뀌었다. `RunOutcome::message_with_paths`와 `RunView::state_words_with_paths`는 엔진이 쓴 글이 지닌 호스트 자리도 `show`가 고른 이름으로 싣는다: 시작 거부의 `usage`·`load` 세부(`엔진 원문: …`), 엔진의 두 언어 글과 한국어 `message`(`엔진 원문: …`, 다이제스트 불일치의 한국어 쪽도), 끝 원인(`EngineEnded`, `OutcomeUnknown`)과 제어 오류(`ClientError`)의 글(`detail_with`: 오류 답의 글, 엔진이 보낸 줄, 전송 오류의 경로). 글 속의 자리는 `hbs_engine_client::Places`가 찾아 짓는다(`hbs_engine_client.md`의 「엔진이 쓴 글의 자리」). 운영체제의 글과 거부의 종류·자료(다이제스트, 실행 id)는 그대로다. `message_in`과 `state_words`(사람의 화면)는 `Places::Written`으로 지어 엔진의 글을 쓴 그대로 보인다: 앞과 같은 바이트다. 공개 표면은 그대로이고 안의 `message_with(lang, Places)`·`state_words_with`가 두 길을 짓는다. 시험: `tests/runs/refusal_words.rs`의 `an_ends_engine_words_name_their_host_locations_by_their_places`(다이제스트 불일치의 최종 이름, PC 저장소를 말하는 `Debug` 꼴 세부와 글, 입력 읽기 거부, 오류 답, 끝, 결과 불명: 두 언어 모두 절대 경로와 `\\?\`이 없고 시스템의 글이 남으며 화면의 글은 경로 그대로), 앞의 `a_refused_start_reads_in_the_window_language_with_and_without_the_engines_words`(화면의 글이 바뀌지 않음).
- **이력의 실패.** `HistoryState::Failed { out, detail }`의 `detail`은 기록 폴더 `out` 자신의 경로를 다시 싣지 않는다: `out`을 읽지 못한 글은 시스템의 글 그대로이고, 그 아래 자리는 `out`에서의 이름이다. 보이는 쪽이 `out`을 곁에 말한다(결과 패널은 경로로 `쓸 수 없음({out}: {detail})`, AI 조작 `list_records`는 자리로).
- **시험.** `src/export.rs`의 `export_failures_and_run_ends_name_their_files_by_the_callers_words`, `src/load.rs`의 `a_record_folder_that_cannot_be_listed_is_not_named_in_its_reason`. 고른 파일의 최종 이름이 엔진에만 가는 것은 `hbstudio`의 `aic_p::bench::an_armed_bench_run_waits_for_the_persons_confirmation`(요청의 파일이 작업공간의 이름)과 `src/control.rs`의 시작 줄 시험이 본다.

```rust
impl RunView    { pub fn started_by(&self) -> Option<StartedBy>; }                      // self.choices.started_by
impl RunResults { pub fn started_by(&self) -> Option<&StartedByRecord>; }               // 머리의 멤버
impl RunEntry   { pub fn started_by(&self) -> Option<Option<&StartedByRecord>>; }       // 머리를 읽지 못했으면 None
```

  - `StartedByRecord`를 다시 내보낸다(`pub use hbs_record::started_by::StartedByRecord`, 계약 59의 8, 꾸러미 AIC-P 회차 3): 기록 크레이트에 닿지 않는 쪽(조립의 `get_run`)이 `RunEntry::started_by`가 주는 값과 같은 타입으로 `RunView::started_by`를 감싼다.
  - `RunEntry::started_by`의 바깥 `None`은 머리를 읽지 못한 항목이다(모름. `Some(None)`과 다르다: 그것은 머리를 읽었고 멤버가 없다). 조작 결과 `list_records`의 `started_by`가 모름을 `{"unavailable"}`·`{"unknown"}`으로, 없음을 `null`로 가른다(`hbs_control_mcp.md` 3.1절).
  - `start_with`가 `RunChoices::started_by`를 시작에 싣는다(`requested_by`, 디버그 시작의 안쪽도). 「마지막 실행 다시」를 위한 `RunsSnapshot::last_choices`에는 싣지 않는다(`started_by: None`, 파일·이미지·속도는 그대로). 실행 패널의 시작과 다시(`hbs_view_run`의 `launch.rs`)는 `None`을 준다.
  - 기본 선택의 시작 바이트는 그대로라 앞의 손 대화록과 견주는 시험은 바뀌지 않는다.
  - 시험: `tests/runs/started_by.rs`(손 대화록 `fixtures/s10/control/agent-start.transcript`의 재생 상대: 모니터를 구독한 시작이 `requested_by`를 맨 끝에 실어 대화록의 줄과 같음, 실행 보기가 시작부터 끝까지 그 값, `last_choices`는 기본 선택), `tests/results/started_by.rs`(손 기록 `agent-started.run.jsonl`과 원천 `answered.run.jsonl`을 실행 폴더에서 엶: 결과의 값과 없음, 같은 접기, 세 형식의 내보내기 바이트가 같음, 이력 항목의 값·없음·모름).

## 원천과 증거

끝 알림이 준 폴더와 `open_record(folder,cx)`는 같은 읽기를 사용한다. 기록의 머리와 `RecordFold`로 접은 `RunResult`가 결과다. `RunResults`는 이를 머리·접기·판정 줄·첨부·입력으로 나누어 읽게 한다. 기록에 거부가 있으면 `refusal()`이 단계와 진단을 포함한 원래 사건을 준다. 머리가 준 대상, 장비 역할의 원천·드라이버·검증 수준을 표시한다. `RecordedVerdict`에는 원래 줄 번호, 호스트가 찍은 원천과 `VerdictEvent`의 값·단위·출처·구간·시계·표본 수·최장 간격·미평가 이유가 남는다. G3의 읽기는 기록 줄을 접을 때 머리·거부·판정·첨부의 필요한 원문 정보를 함께 모은다. 전송의 끝남만으로 통과를 만들지 않는다. 마지막 완전한 줄 뒤에 tail 사건이 없으면 미완이다. LF가 없는 마지막 바이트가 있으면 접기 결과를 발행하지 않고 `ResultsError::MissingLf`에 파일 경로·1부터 센 줄 번호·원문 바이트를 함께 보존한다. 상태 글은 줄 번호와 바이트 수를 보인다. 첨부의 LF 없는 끝줄도 문자 인코딩과 관계없이 원문 바이트와 이 짧은 이유를 함께 보존한다. LF 포함 4 MiB를 넘으면 `ResultsError::LineTooLong`에 파일 경로·줄 번호·한도를 남긴다. 판정 없음·미평가·판정 불가·건너뜀은 각 값으로 남는다. 파일 범위 setup·teardown의 판정과 호출은 `FileResult.setup/teardown`에 있고 채널별 끝 상태는 `RunResult.end_states`에 있다. `end_states()`는 각 원래 줄의 번호, 원천과 `EndStateEvent`의 역할·채널·상태·선택 이유(종류와 글)를 보존한다. 이유가 비었으면 그 사실을 보인다.

첨부마다 원래 attach의 줄 번호, 원천과 ResourceEvent(핸들, 결과, 선택 경로·선택 줄 수·이유)를 보존한다. 경로가 없어도 그 시도는 남는다. 각 첨부 줄은 실제 원문 바이트와 복호 사건 또는 복호 실패 이유를 지닌다. 파일 안에서 0부터 이어지는 번호, 기록이 선언한 원천과 줄 수를 대조한다. 번호, 원천 또는 개수가 맞지 않거나 해석할 수 없으면 해당 원문과 이유를 결과에 남긴다. 판정 53에 따라 S3-G3의 저장소 읽기는 기존 경로 제약과 한도, 기록 머리의 단위 표를 공유한다. 합쳐야 할 값을 생략한 해석 본문만으로 성공을 선언하지 않는다. 결과를 다시 열어도 같은 값을 얻는다.

`read_history(out,cx)`는 저장소가 주는 UTC·run 이름 차례로 폴더를 불러온다. 각 RunEntry는 검증된 기록 머리의 대상과 그 사건에 찍힌 원천을 각각 보존한다. 머리를 읽지 못한 항목은 두 값이 없다. 폴더 하나의 읽기 실패는 그 이유가 든 항목이고, 부모 자체의 오류는 `Failed`다. 시작 답을 잃은 뒤 사람이 이력을 다시 열면 존재하는 기록이 그대로 보인다. 기록 입력 저장소에서 digest가 일치하는 실행한 바이트를 읽어 준비한 `StoredText`를 보관한다. `input_text`는 준비된 표만 보며 입력이 없는 경우와 읽기·복호 실패를 구별한다. 현재 문서의 줄 비교나 선택은 뷰의 몫이다. IO와 접기는 UI 스레드 밖에서 수행한다.

`RunEntry::verdicts`는 온전한 기록의 `HistoryVerdicts`다. 이미 읽는 저장 기록의 접기 한도(사건 100만 줄, 줄마다 4 MiB) 안에서, 들어간 테스트별 판정과 `not_run`의 미평가를 여덟 판정의 수로 모은다. `counts()`는 나온 판정만 돌려주며, `stopped`는 기록에 엔진이 받아들인 정지가 있을 때 참이다. 이력 스냅샷은 이 값들을 보관한다. 미완·읽기 오류는 `None`과 해당 `EntryState`를 함께 보존한다.

한 기록을 열 때 입력 저장소는 서로 다른 digest마다 한 번 읽고 해시를 확인한다. 원문 해석도 digest마다 한 번이며, 같은 바이트를 가리키는 머리 항목들은 같은 불변 문서를 공유한다. `inputs()`에는 머리의 차례와 중복이 남고 복호 오류는 해당 항목에 적힌 경로를 보존한다. `input_text(digest)`는 digest 색인으로 첫 항목의 값이나 오류를 찾는다. 다른 기록을 열거나 같은 기록을 다시 열면 그때의 저장소를 읽는다.

### FX-MRG2 · 기록 입력의 경로 (판정 96, GEN-R-18)

기록 판 2의 머리는 프로젝트 뿌리 아래의 입력을 뿌리에서의 경로로 쓴다(`hbs_cli.md` 7.5절). 모델은 그 경로가 이 PC의 어느 파일인지를 기록이 온 곳에서만 정한다.

- **기록의 프로젝트.** `RunResults::project_root()`는 머리의 경로가 쓰인 뿌리다. 기록을 읽은 폴더가 `P\.hbstudio\runs\<실행>`(P의 실행 폴더 자리, `hbs_files::run_folder_place`)이고 읽을 때 P에 `hbstudio.toml` 파일이 있으면 P다. 폴더는 `..` 마디가 없는 절대 경로여야 한다(`find_project`가 받는 경로처럼). 그 밖에는 없다: 다른 자리의 폴더, 프로젝트 파일이 없거나 파일이 아니거나 볼 수 없는 P(그 자리는 프로젝트 없이 연 폴더의 것이기도 하다). 끝 알림의 읽기와 `open_record`가 같은 읽기다. 읽지 않고 지은 `RunResults::new`에는 없다(손 값은 `fixtures::in_project`). 작업공간의 폴더, 현재 폴더, 열린 문서로 뿌리를 짐작하지 않는다.
- **입력의 파일.** `RunResults::input_path(digest)`는 그 입력이 이 PC에서 가리키는 파일이다. 머리에서 그 digest의 항목이 모두 같은 경로를 쓸 때만 있다(같은 바이트의 두 경로는 digest로 가릴 수 없다. 전에는 결과 보기가 정하던 규칙이다). 판 2 이상의 기록에서 보통 이름(`\`, `.`, `..`, 빈 이름, 드라이브, 뿌리가 아닌 경로 마디 하나)들을 `/`로 이은 경로는 뿌리에서의 경로다: 뿌리가 있으면 뿌리 아래의 그 이름들이고 가름표는 이 PC의 것이다. 뿌리가 없으면 쓴 그대로다. 그 밖의 경로(절대 경로, 판 1 기록이 받은 그대로 쓴 경로, 다른 꼴의 상대 경로)는 쓴 그대로다. 그래서 상대 경로로 남은 것은 이 PC의 어떤 파일도 가리키지 않는다.
- 시험: `tests/results/record_paths.rs`(실행 폴더 자리와 프로젝트 파일에서 정한 뿌리, 판·꼴·뿌리별 경로).

#### FX-UI3 · 기록 판 3 머리의 경로 종류 (판정 96, FX-MRG2 요청 1의 읽는 쪽)

기록 판 3 머리의 입력은 그 경로가 무엇인지 적는다(`path_kind`, FX-CLI5, `hbs_record.md` 「기록 판 3: 입력 경로의 종류」, `hbs_cli.md` 7.5.1). 글만으로는 둘을 가를 수 없다(뿌리 밖에서 받은 `other/x.hbt`는 뿌리에서 쓴 경로와 꼴이 같다). `RunResults::input_path`는 그 멤버를 읽는다(`Header::path_kind(index)`).

- `from_root`: 뿌리에서 쓴 경로다. 뿌리가 있으면 뿌리 아래의 그 이름들이고(보통 이름들이 아닌 글은 쓴 그대로), 없으면 쓴 그대로다.
- `as_received`: 실행이 받은 글이다. 뿌리에서의 경로 꼴이어도 뿌리와 잇지 않고 쓴 그대로다. 그래서 상대 경로로 받은 글은 이 PC의 어떤 파일도 가리키지 않는다.
- 멤버가 없는 입력(판 1·2 기록, 멤버 전의 판 3 기록)은 위 FX-MRG2의 규칙 그대로다.
- 머리에서 같은 digest의 항목이 다른 경로나 다른 종류를 쓰면 없음이다.
- 시험: `tests/results/record_paths.rs`의 `a_version_3_path_is_what_its_kind_says_and_one_without_a_kind_keeps_the_rule_before`. 결과 보기의 몫은 계약 58의 FX-UI3 절이다.

## 계약 행과 사례

실행 제어와 저장소 읽기는 S3-G3에서 구현한다. 시작 전송, 정지 확인 및 끝 알림의 배달 차례가 겹쳐도 보류된 사건을 해당 실행에만 적용한다. 결과 읽기에 실패하면 그 폴더와 까닭을 보존한다.

`fixtures` 기능의 `starting`, `running`, `stop_requested`, `second_stop_requested`, `ended`, `outcome_unknown`, `history`와 `pass_results`는 독립된 값이다. `stop_requested`는 첫 정지가(`AcceptedStops::Cleanup`), `second_stop_requested`는 두 번째 정지까지(`AcceptedStops::SkippingCleanup`) 받아들여진 실행이다. 1·2단계 기록 26개의 기대 접기는 원래 손 fixture를 사용한다. 재발행 peer_faults에서 첫 테스트가 가졌던 자원은 엔진 해제로 표시된다. 새 미완 파일은 머리만 가진다. 첨부 결함 파일은 기존 s3_cycle의 원문 6줄에서 첫 번호와 원천이 기록과 다르다. `tests/runs`와 `tests/results`는 후속 행동 시험의 자리다.

설계 7장·11장, G 계획 4.6, 계약 33d·53, `ux.md` 3·7·8절, EXE-3·EXE-4·EXE-5·EXE-8·EXE-9, HBT-7·ER-8·SIM-6에 따른다. ACC-3.10의 앱 시나리오는 조립 G5b에서 닫는다.

G3 시험은 기준 정지 대화록이 정지를 기다리는 동안 같은 실행의 테스트·그룹·step 프레임과 앞 세대의 프레임을 모델에 전달한다. 결과 불명 뒤 발견한 이력이 원래 실행의 판정을 바꾸지 않는지, 파일 준비의 판정·그 안의 호출·파일 정리와 사전 점검 거부의 진단을 기록에서 다시 얻는지도 확인한다.

## 계약 37 대상과 원천

RunRequest의 대상은 시뮬레이션이거나 엔진이 발급한 벤치 세대다. 벤치 실행은 그 세대를 run.start에 실어 세션 교체 뒤의 오래된 시작을 거절할 수 있게 한다. 파일·프로필 전체의 다이제스트와 선택은 36과 같다. 결과의 대상은 기록 머리에서, 역할별 원천과 능력별 수준은 해당 역할에서 읽는다. 채널 끝 상태에는 원천과 기록 줄 번호가 있다. 요청 대상이나 종료 코드로 비어 있는 기록 값을 채우지 않는다.

실행 패널은 진행 중에는 요청의 대상, 기록을 얻은 뒤에는 기록의 대상과 거부 단계로 단계 라벨을 정한다. 이력도 읽은 기록의 정적 검사·사전 점검 거부를 따로 보존한다. 결과의 원천과 채널의 기록 줄·원천은 접은 기록에서 온다. 벤치 역할별 검증은 능력마다 표시하며 기록에 수준이 없으면 알 수 없음으로 남는다.

## 5단계 · 실행 중 위치와 기록 걷기

엔진이 보고한 실행 세대·프레임과 기록에서 읽은 줄 번호·원천·시계·프레임은 별개다. 같은 번호를 두 번 보거나 끝 프레임 뒤에 표본이 오면 기록 걷기를 만들 수 없다. 미완 기록의 마지막 동작에 끝 프레임을 붙이지 않는다. 스냅샷은 Arc를 공유한다.

디버그 시작은 실행 입력에 해석된 중단점과 실패 시 멈춤 선택을 덧붙인다. 조작은 사람이 본 실행 ID·상태 토큰을 그대로 싣는다. 진행 프레임과 디버그 정지는 독립적인 사건이다. 전송 수락으로 위치를 옮기지 않는다. 끝 기록은 접기에 성공한 줄로 걷고, 같은 프레임의 점은 배열을 공유한다. 상태별 여섯 조작의 가용성은 계약 54의 실행 중 표와 같다.

#### FX-LIVE · 멈춤의 들여다보기 요청 (FR-GAP-5, FR-UXB-1)

- `Runs::inspect_debug_halts()`: 그 뒤의 디버그 시작은 멈출 때마다의 들여다보기를 청한다(`DebugStart::inspect = Some(true)`, `hbs_wire.md`의 「FX-LIVE · 멈춤의 들여다보기」). 시뮬레이션과 벤치가 같다. 실행 패널을 보이는 조립이 한 번 부른다. 부르지 않으면 시작의 바이트는 앞과 같다(이 크레이트와 `hbs_view_run`의 재생 상대 시험이 그대로다).
- 들여다보기는 멈춤 관찰 `RunView::debug`(`DebugChanged::inspection`)에 그대로 실린다. 모델은 그것을 해석하거나 고치지 않는다. 화면이 쓰도록 다시 내보낸다: `Inspection`, `HeldEntry`, `HeldKind`, `HeldBy`, `TargetEntry`, `ObserverEntry`, `ObserverMode`, `ManualCompletion`.
- **같은 멈춤의 들여다보기 다시(수정 회차 1의 F2).** `ClientEvent::Inspection`(`run.debug_inspection`)은 활성 실행의 엔진 실행 id가 같고 지금의 `RunView::debug`의 토큰이 같을 때만 그 관찰의 `inspection`을 받은 것으로 바꾼다. 멈춤의 나머지(토큰, 상태, 틀, 줄, 순간, 기한)와 받은 때(`debug_received`)는 그 관찰의 것 그대로다: 새 위치가 아니고, 같은 토큰의 디버그 조작은 그대로 간다. 다른 토큰의 것은 버린다(클라이언트가 이미 프로토콜 끝으로 다룬다). 시작이나 정지의 답을 기다리는 동안은 다른 사건처럼 줄에 둔다. 시험: `tests/runs/live.rs`(손 대화록 `fixtures/s9/live/manual.transcript`의 재생 상대: 멈춤의 보유 `cooler`, 수동 정지 뒤 보유 없음과 같은 토큰·상태·줄·순간·받은 때, 수동 읽기 뒤 타깃의 상태, 그 토큰의 계속이 가고 실행이 끝남, 보낸 줄이 대화록의 줄과 같음).

#### FX-ASK2 · 사람의 물음과 답 (ADR 0043, GEN-R-21)

- **물음.** `ClientEvent::Person`(활성 실행의 엔진 실행 id가 같은 것)이 `RunView::person: Option<Arc<PersonWait>>`를 세운다. `PersonWait`는 엔진의 물음(`asked`), 모델에 닿은 때(`received`)와 기다림의 끝(`deadline = received + (until - at)`)을 모델의 시계(전경 실행기의 `now()`: 창 없는 시험에서는 손으로 돌리는 시계)로, 보낸 답이 답을 기다리는 동안 그 답(`answering`)을 지닌다. `answers()`는 사람이 할 수 있는 답이다: `ask`에 `예`·`아니오`, `operator`에 `확인`, 이 판이 모르는 줄에는 없음(답을 짐작하지 않는다). `left(now)`는 남은 실제 시간이다.
- **한계.** 모델이 엔진이 보낸 한계를 실제 시간으로 잰다: 물음마다 그 길이의 타이머 하나(`BackgroundExecutor::timer`)가 물음을 받은 그 차례에 서고(그래서 `deadline`에 끝난다), 끝에 물음이 그대로 열려 있고 답이 걸려 있지 않으면 `timeout`을 보낸다. 시뮬레이션은 사람이 답하는 동안 가상 시간이 흐르지 않으므로 이 길이가 그 기다림의 길이다. 벤치에서는 엔진도 같은 끝에 그 줄을 끝낸다(엔진의 시계가 실제다). 걸린 답이 거부되었는데 그새 한계가 지났으면 그때 `timeout`을 보낸다.
- **답.** `Runs::answer_person(id, token, answer)`: 뷰가 그린 물음의 토큰과 그 줄이 받는 답만(`answers()`), 한 번에 하나. 사람이 누른 답만 이 길로 간다. AI 대화나 자동화는 부르지 않는다(ADR 0043). 모델 스스로는 한계의 `timeout`만 보낸다. 거부되면 물음은 그대로이고 다시 답할 수 있으며, 그 까닭이 `RunsEvent::ControlError`다. 다만 물음이 이미 끝났다는 거부는 오류가 아니다(아래 FX-ASK3).
- **끝.** `ClientEvent::PersonEnded`(그 물음의 토큰)가 물음과 타이머를 거둔다. 실행의 끝(`run.finished`, 엔진 끝)도 거둔다: 답하지 않은 줄이 무엇이 되었는지는 엔진의 규칙이고 기록이 말한다. 정지와 일시 정지는 엔진이 기다림을 거두고 그 끝을 보낸다. 시작이나 정지의 답을 기다리는 동안은 다른 사건처럼 줄에 둔다.
- **기록의 답.** `RecordedVerdict::answer`: 모드 `ask`의 판정 줄은 바로 앞 같은 step의 `ask` 줄의 답을 지닌다(그 밖의 줄은 `None`). 판정 줄에는 값도 출처도 없으므로 화면이 이것으로 값과 출처 `사람의 답`을 보인다.
- **낱말.** `verdict_text_in`이 판정 불가·미평가의 이유 `NoOperator`·`OperatorTimeout`을 ux 3절의 고정 문구(`운영자 없음`, `운영자 응답 시간 넘김`)로 쓴다. `person_answer_text_in`은 답의 낱말이다: `예`/`Yes`, `아니오`/`No`, `확인`/`Confirm`(누른 단추의 이름, 상태 낱말이 아님), `none`과 `timeout`은 위의 고정 문구.
- **시험.** `tests/runs/person.rs`(손 대화록 `fixtures/s9/operator/person.transcript`의 재생 상대: 물음마다 한계 60 s 전부가 남음, 그 줄이 받지 않는 답과 다른 토큰의 답과 두 번째 답의 거부, 답 뒤 끝에서 물음이 감, 마지막 물음은 손 시계로 한계 1 ms 전에는 그대로이고 한계에서 `timeout`(꾸러미 LOAD-8부터 시계는 모델이 물음을 받은 그 차례에, 모델의 어떤 작업도 돌기 전에 한계 1 ms 앞으로 옮긴다), 실행의 끝에 물음 없음, 보낸 줄이 대화록의 줄과 같음), `tests/results/words.rs`.
- **한계의 타이머가 서는 때(꾸러미 LOAD-8).** 앞에는 타이머를 그 작업 안에서 지어, 작업이 처음 돈 때부터 한계를 쟀다. 그사이 시계가 나아가면 `timeout`이 알린 기한(`deadline`)보다 그만큼 늦었다. `hbstudio`의 `fx_ask2`는 손 시계를 한계 1 ms 앞으로 한 번에 옮기는데, 부하에서 그 옮김이 작업의 첫 차례보다 먼저 오면 한계가 1분 뒤로 밀려 `timeout`이 가지 않았다(사례 한도 90 s에서 멈춤). 이제 타이머는 물음을 받은 차례에 서고 `deadline`에 끝난다. 계약(기한에 `timeout`)은 그대로다.

##### FX-ASK3 · 끝난 물음에 간 답, 줄의 끝, 잴 수 없는 한계 (FX-ASK2 검토의 F1, F3, F4, C1, C2, C4)

- **끝난 물음에 간 답(F1).** 답(사람의 것이든 모델의 `timeout`이든)의 거부가 그 물음이 답이 닿기 전에 끝났다고 말하면(`ClientError::person_asking_ended`: 클라이언트가 이미 끝을 받은 `NotReady`, 엔진의 `no_person_asking`, `person_run_ended`, `person_answer_late`) 오류가 아니다: `RunsEvent::ControlError`를 내지 않는다. 물음은 엔진이 그 끝을 말할 때까지(`ClientEvent::PersonEnded`나 실행의 끝) 그대로이고, 보낸 답이 걸린 채라 답 단추는 꺼져 있다. 벤치에서 엔진이 한계에서 스스로 끝낸 물음에 늦게 간 모델의 `timeout`, 정지의 답을 기다리는 동안(`stopping`) 줄에 둔 끝 뒤에 간 `timeout`이 이 길이다. 그 밖의 거부(엔진이 받지 않고 아직 묻는 답 따위)는 지금처럼 그 까닭을 내고, 물음은 다시 답을 받는다.
- **줄의 끝(F1, C2).** `RunView::person_end: Option<Arc<PersonEnd>>`(`PersonEnd { asked, answer: Known<PersonReply> }`)는 사람의 답 없이 끝난 마지막 물음과 그 줄이 받은 답이다. 끝(`ClientEvent::PersonEnded`)이 엔진의 답(`answer`, 곧 `timeout`)을 실으면 그것이고, 모델의 `timeout`을 엔진이 받았으면(접수 답) 그것이다. 사람의 답을 받은 끝과 정지·일시 정지·실행의 끝이 거둔 끝은 남기지 않는다. 다음 물음과 실행의 끝이 지운다. 모델의 `timeout`의 접수 답은 그 물음의 끝보다 먼저 올 수 있으므로 화면은 `person`이 없을 때 그것을 보인다. 접수 답이 그 뒤의 물음보다 늦게 와도 지난 물음의 끝은 서지 않는다(마지막 물음의 토큰으로 가린다). 그래서 벤치의 늦은 답은 답한 것으로 보이지 않는다: 거부는 `person_answer_late`이고 줄의 끝은 `timeout`이다.
- **잴 수 없는 한계(F3).** `PersonWait::deadline`은 `Option<Instant>`다. 모델의 시계가 `received + (until - at)`를 담지 못하면(`person_deadline`이 `None`) 기한을 짓지 않는다: 한계를 재지 않고 `timeout`을 보내지 않으며, `RunsEvent::ControlError`로 까닭을 말한다(`사람의 줄의 한계를 이 시계로 잴 수 없음 · 남은 길이 <n> ns`). 받은 때를 기한으로 쓰지 않는다. `left(now)`도 `Option`이다. 지금 엔진으로는 닿지 않는 길이다: wire가 한계보다 긴 남은 길이를 거부하고(`hbs_wire.md` 25.1.2.1) 엔진의 한계는 1분 이하다. 시험이 그 사실을 박는다.
- **거부된 답의 차례(F4).** 엔진이 거부하고 아직 묻는 답은 걸린 답을 거둔다(`answering`이 `None`): 물음이 곧 다시 답을 받고, 한계의 타이머가 다시 `timeout`을 보낼 수 있다. 거부가 오는 동안 한계가 지났으면 거부를 받은 그 차례에 `timeout`을 보낸다.
- **시뮬레이션의 한계(C1, C4).** 시뮬레이션에서 재개 뒤 다시 온 물음은 남은 길이가 다시 한계 전체라 모델이 처음부터 잰다(엔진은 실제 시간을 모른다, `hbs_cli.md`의 FX-ASK3). 시뮬레이션의 한계를 재는 것은 클라이언트뿐이고, 모델은 늘 잰다.
- **시험.** `tests/runs/fx_ask3.rs`: `a_bench_asking_the_engine_ended_is_no_error_and_its_end_stands`(손 대화록 `fixtures/s9/operator/bench-person.transcript`의 재생 상대: 엔진 시계의 물음, 모델의 한계에서 간 `timeout`의 `no_person_asking`과 늦은 `확인`의 `person_answer_late`에 제어 오류 없음, 두 줄의 끝이 `timeout`, 다음 물음과 실행의 끝이 끝을 지움, 보낸 줄이 대화록의 줄과 같음), `a_refused_answer_lets_the_question_take_an_answer_again_and_keeps_its_limit`(손 대본 `tests/runs/refused-answer.peer`: 거부 뒤 걸린 답이 없고 다음 답이 감, 둘째 물음의 거부 뒤 한계에서 `timeout`), `a_limit_reached_while_a_refused_answer_was_on_its_way_sends_timeout`(손 대본 `tests/runs/late-refusal.peer`: 한계에서는 아무것도 가지 않고, 심장박동 뒤에 온 거부의 차례에 `timeout`), `a_deadline_the_clock_cannot_hold_is_none_and_no_other_instant`.

#### FX-REPLAY · 계획 재생의 다시 내보내기 (판정 96 물결 3; FR-GAP-4, FR-UXB-2, FR-ALL-09)

```rust
// debug 모듈
pub use hbs_debug::{Basis, BasisChange, Freshness, Location, Position, Replay, ReplayOutcome, ReplayRow};
```

- 실행·디버그 패널(`hbs_view_run`)과 조립(`hbstudio`)은 `hbs_debug`에 의존하지 않는다. 계획 재생을 지니고 여는 그 둘을 위해 이 크레이트가 계약 54의 재생 표면을 다시 내보낸다. 이미 내보내던 `DebugCommand`(`Operation`), `DebugUnavailable`(`Unavailable`) 곁이다.
- 이 크레이트는 재생을 지니지도 걷지도 않는다. 자리와 답은 `hbs_debug`의 것이다(계약 54의 4.2·4.4·5.3·5.4절). 재생을 지니는 쪽은 계약 58의 FX-REPLAY 절이다.

### 이력에서 고른 실행의 정리

현재 이력의 한 행을 고르면 저장소가 폴더와 파일 신원을 검사하고 확인 대상을 돌려준다. 화면이 이 값을 버리거나 취소하면 쓰기가 없다. 삭제에는 같은 실행 모델과 이력 세대의 확인 대상이 필요하다. 진행 중인 기록, 새로 고른 이력, 바뀐 폴더와 소유하지 않는 파일은 이유와 함께 거부한다. 성공 사건은 정확한 폴더를 알리고, 해당 이력을 다시 읽는다. 두 화면이 같은 기록을 가리킬 수 있다.

[손 선택 사례](../../fixtures/s5/control/history-removal.cases)

기록을 격리한 뒤 정리가 중단되면 모델은 원래 선택의 파일 식별 목록을 보존한다. 이력을 다시 읽어도 해당 행에는 중단 원인과 격리 경로가 보인다. 같은 행에서 다시 확인하면 남은 구성원의 정체를 대조한 뒤 정리를 마친다. 이 선택은 모델 세션 동안 유지된다.

#### FX-RES · 결과 흐름의 모델 몫 (판정 97)

```rust
pub struct SelectedRemovals { pub chosen: Vec<SelectedRemoval>, pub excluded: Vec<(Arc<Path>, RunError)> }   // Debug, Default
impl Runs {
    pub fn select_removals(&self, folders: &[Arc<Path>], cx: &Context<Self>) -> Task<SelectedRemovals>;
    pub fn confirm_removals(&mut self, chosen: Vec<SelectedRemoval>, cx: &mut Context<Self>) -> Result<(), RunError>;
    pub fn export_record(&self, folder: Arc<Path>, results: Arc<RunResults>, format: impl Into<ExportKind>,   // FX-MEAS2: ExportKind
        path: Arc<Path>, replace: Option<ExportVersion>, cx: &Context<Self>) -> Task<Result<(), ExportFailure>>;
}
// RunsEvent::RemovalsFinished { results: Arc<[(Arc<Path>, Result<(), RunError>)]> }
impl RunResults { pub fn export(&self, kind: impl Into<ExportKind>) -> Result<String, ExportFailure>; }   // FX-MEAS2: ExportKind
pub enum ExportFailure { Exists { path, version: ExportVersion }, InsideRecord { path, folder },
    Input { digest: Digest, cause: Option<ResultsError> }, Bytes(hbs_record::ExportError),
    Write { path, step: ExportStep, detail: String, leftover: Option<(PathBuf, String)> } }   // message_in(Language)
pub use hbs_record::ExportFormat; pub use hbs_run_store::{ExportStep, ExportVersion};
pub struct VerdictCount { pub kind: VerdictKind, pub word: String, pub count: usize }
pub fn verdict_counts_in(lang: Language, result: &RunResult) -> Vec<VerdictCount>;
pub fn verdict_text_in(lang: Language, verdict: Verdict) -> String;
// debug: RecordedWalk::index, to_start, step_back; RecordedLimit::Start
```

- **여러 기록 지우기(판정 97 4).** `select_removals`는 폴더마다 `select_removal`과 같이 확인한다: 지울 수 없는 기록(진행 중인 실행 기록, 실행 기록으로 나열되지 않은 폴더, 현재 이력에 없는 기록, 목록을 읽은 뒤 바뀐 기록, 저장소가 검사하지 못한 기록)은 그 이유와 함께 `excluded`, 나머지는 `chosen`이다. 기록 폴더 하나는 한 번 나열한다. 쓰기는 없다. `confirm_removals`는 고른 기록을 배경에서 하나씩 `confirm_removal`처럼 지운다. 이력이 바뀐 뒤의 선택이나 그 사이 지울 수 없게 된 기록은 지우지 않고 그 이유가 그 기록의 답이다. 답은 `RunsEvent::RemovalsFinished` 한 번이고 고른 차례다. 이력은 한 번 다시 읽는다. 다른 삭제가 진행 중이면 거절한다. 지우는 것은 실행 폴더뿐이다(저장소의 정리, 5단계 절).
- **내보내기(판정 97 2, FR-UXB-34).** `RunResults::export`는 `hbs_record::export`를 그 기록의 머리·접기와 읽을 때 다이제스트를 확인한 입력 사본으로 부른다. 그래서 `hbs export <그 기록의 폴더>`와 같은 바이트다. 기록에 사본이 없거나 읽지 못한 입력은 `ExportFailure::Input`(다이제스트와 원인)이다. `export_record`는 배경에서 그 바이트를 짓고 저장소의 `write_export`(`hbs_run_store.md` 2.1절)로 쓴다. `replace`가 없으면 자리에 있는 파일을 건드리지 않고 `Exists`(그 판)이고, 그 판을 주면 그 파일만 바꾼다. 실행 폴더 안의 자리는 아무것도 짓기 전에 `InsideRecord`다. `message_in`은 경로와 원인(단계와 시스템의 글, 남은 임시 파일)을 두 언어로 말한다.
- **판정 요약(판정 97 1, FR-UXB-33).** `verdict_counts_in`은 들어간 테스트마다 판정과 이유(정지가 끊은 테스트는 `aborted_by_stop_in`), 정지로 돌지 않은 선택 테스트마다 `not_run_verdict_in`의 낱말을 센다. 차례는 ux 3절 판정 축이고 같은 판정의 이유들은 처음 나온 차례다. 테스트가 없으면 빈 목록이다(0을 짓지 않는다). `verdict_text_in`은 판정과 이유의 화면 낱말이다(`hbs run`의 결과 줄, 결과 보기의 행과 같은 글). 이 판이 낱말을 모르는 이유는 `이 버전이 모르는 값 <철자>`다.
- **기록 걷기의 뒤로(판정 97 5, FR-UXB-35).** `step_back`은 기록 처음부터 Step In이 서는 자리들 가운데 지금 자리 바로 앞으로 간다(Step In은 경계가 아니고 다른 줄인 첫 자리나 끝에 선다). 그래서 Step In 뒤의 한 걸음 뒤로는 떠난 자리이고 그 자리의 값(프레임, 시각, 시계)은 기록에서 읽은 그대로다. 한 줄의 자리들 가운데서는 그 줄이 시작한 자리로 간다. `to_start`는 첫 자리다. 처음에서는 둘 다 `RecordedLimit::Start`다. 기록을 읽을 뿐 엔진이나 장비에 아무것도 보내지 않는다. `index()`는 지금 자리의 번호다.
- **손 기록(`fixtures`).** `FIRST_STOP_RECORD`(판 2)는 FX-STOP의 손 기준 `fixtures/s7/stop/first-stop.csv`·`.xml`로 내보내지는 기록이다: 첫 정지가 `fixtures/s7/stop/two.hbt`의 3행 테스트를 판정 줄 전에 끊었고 14행 테스트는 돌지 않았다. 입력 경로가 절대 경로라 내보내기는 다이제스트로 부른다. `FIRST_STOP_INPUT`과 `FIRST_STOP_INPUT_NAME`은 그 입력과 사본의 이름이다. `finished(folder, results)`는 스스로 끝난 실행의 스냅샷이다.
- **줄 단위 내보내기(FX-MEAS2, 판정 99의 GEN-R-17 화면 몫).** 아래 하위 절.

##### FX-MEAS2 · 결과 화면의 줄 단위 내보내기와 판 2의 팩 파일 근거

```rust
impl RunResults { pub fn record_lines(&self) -> Option<&hbs_record::RecordLines>; }
pub use hbs_record::{ExportFormat, ExportKind};
// ExportFailure에 갈래 하나: LinesNotRead
```

- **줄을 모은다.** 기록을 여는 읽기(`open_record`, 끝난 실행의 기록, `fixtures::read_record`)는 줄마다 접으며(`fold_run_to_torn`의 `observe`) 그 줄을 `hbs_record::RecordLines`에도 넘긴다. `hbs export`가 모으는 것과 같다. 모은 줄은 `Arc`로 결과에 남는다(`record_lines`). `RunResults::new`로 읽지 않고 지은 결과에는 없다(`None`).
- **한 짓기(판단 1).** `RunResults::export(kind)`는 `hbs_record::export_report`를 그 기록의 머리, 접기, 모은 줄, 읽을 때 확인한 입력 사본으로 부른다. `ExportFormat`을 주면 지금처럼 판 2이고(`From<ExportFormat>`), `ExportKind::Lines`면 줄 단위 CSV(`hbs_record.md` 「줄 단위 내보내기 판 1」)다. 그래서 `hbs export <그 폴더> --format junit|csv|csv-lines`와 같은 바이트다. 이 크레이트에 따로 짓는 코드는 없다. 모은 줄이 없는 결과의 줄 단위 내보내기는 `ExportFailure::LinesNotRead`(`Export failed · the record's lines were not read` / `내보내기 실패 · 기록의 줄을 읽지 않음`)다: 머리 행만 있는 보고를 짓지 않는다. 판 2는 모은 줄을 읽지 않으므로 그 결과에도 지금처럼 짓는다. `export_record(…, format: impl Into<ExportKind>, …)`는 같은 바이트를 같은 규칙으로 쓴다.
- **판 2의 팩 파일 근거(FX-MEAS 요청 6).** 결정한 줄이 머리의 입력에 없는 파일(팩의 그룹 파일)에 있는 실패한 테스트는 그 줄의 `expected`가 비고 내보내기가 이어 간다(`hbs_record.md` 「실패의 근거」). 전에는 화면에서도 `내보내기 실패 · 입력 <그 파일의 다이제스트> · 기록의 입력에 없음`이었다.
- **손 기록(`fixtures`).** `RAILS_RECORD`, `RAILS_INPUT`, `RAILS_INPUT_NAME`은 FX-MEAS의 손 기록 `fixtures/s9/measurements/rails.run.jsonl`과 그 테스트 파일, 사본의 이름이고 `RAILS_LINES`는 그 손 기준 줄 단위 보고(`hbs_record::fixtures::LINES_RAILS`)다. 화면 시험이 쓴다.
- 시험: `tests/results/fx_meas2.rs`(읽은 기록의 줄 단위 보고가 `hbs export`의 손 기준과 같다: 판 1 `suite`, 판 3 `rails`. 판 2는 그대로. `group_fail`의 판 2가 손 기준과 같다. 읽지 않은 결과의 거절과 두 언어. 고른 파일에 쓴 바이트).
- 시험: `tests/results/fx_res.rs`.

## 6단계의 다음 실행 확인 (계약 36)

사람이 수락한 통전 추가·최고 설정 증가의 문서와 변경 줄을 실행 설정에 전달한다. 해당 변경을 사용하는 다음 실행은 줄 목록을 한 번 보여 주고 확인한 뒤 시작한다. 취소·거절·다른 문서 또는 다시 바뀐 입력에는 그 확인의 효력이 없다. 시뮬레이션과 벤치 모두 사용자가 선택한 기존 실행 진입점을 거친다. 벤치의 신원·무장과 장비 가드는 별도의 확인이다.

ReviewedRunInput은 반영한 파일 경로·digest와 ReviewedLine의 목록이다. 각 줄은 그 줄이 든 파일(경로·digest), 저장 뒤 물리 줄과 원문, RunImpact의 Energize 또는 IncreasedSetpoint를 가진다(아래 FX-UI2 절). match_request의 InputMatch는 NotSelected, SameBytes, Changed다. RunReview는 사용자가 확인할 입력과 이 일치 상태를 전달한다. 삭제뿐인 원래 줄을 새 파일의 위치로 기록하지 않는다.

### 정지 요청, 실행의 끝과 그 원인

사람의 정지 요청을 엔진이 승인한 뒤에만 EndCause::Stopped(정지 완료 / Stopped)다. 엔진이 알린 StopRequested는 실행 중 상태로만 반영한다. 기기에 안전 동작이 있었거나 엔진이 실행을 끝낸 경우에는 끝남 / Finished와 기록에서 확인되는 원인을 표시한다. 기록의 control_lost가 있으면 EndCause::ControlLost(ControlLoss)가 Finished와 Stopped보다 우선한다. RunOutcome::message_in(Language)는 끝남, 제어 상실 / Control lost, 기록된 원인 철자를 함께 돌려준다. 정지 응답을 기다리는 중 다시 제어하면 RunError::StopAlreadyRequested다.

사람의 정지는 디버그가 아닌 실행에서는 `stop`(`run.stop`), 디버그 실행에서는 `request_debug_control`(`debug_control`)의 Stop이다. 엔진은 둘을 같은 정지로 센다. 아래 규칙은 실행의 종류를 가리지 않는다(설계 7장의 종료 경로, ux 7절). 정지는 한 번에 하나다(같은 정지를 두 번 보내지 않는다).

- 정지 응답을 기다리는 동안에는 어떤 정지도 엔진에 보내지 않고 RunError::StopAlreadyRequested다. 디버그 실행에서는 Stop 밖의 디버그 조작도 그렇다.
- 디버그 실행에서 엔진이 사람의 정지를 받아들인 뒤에는 Stop 밖의 조작(계속, step 셋, 일시 정지, 정지 유지, 중단점 바꾸기)이 StopAlreadyRequested다. 요청된 정지는 거두지 않는다.
- 엔진이 첫 정지를 받아들인 뒤의 두 번째 정지는 엔진에 한 번 간다. 전송은 첫 정지와 같고(`run.stop`, 또는 조작 `stop`의 `debug_control`), 받아들인 정지 뒤에 온 정지를 엔진이 정리를 건너뛰고 안전 순서로 가는 정지로 다룬다(ux 7절, 계약 54 5.5절의 `stop-requested` 행 `stop-skipping-cleanup`).
- 두 번째 정지가 받아들여진 뒤의 정지도 StopAlreadyRequested다. 오류로 답한 정지는 받아들여진 것이 아니므로 다음 정지가 다시 간다.
- `RunView::stops`(`AcceptedStops`)는 엔진이 받아들인 사람의 정지다: 없음 `None`, 첫 정지 `Cleanup`(정리를 거친다), 두 번째 정지 `SkippingCleanup`(정리를 건너뛴다). 둘 다 `Phase::StopRequested`이고 상태 낱말은 `정지 요청됨`이다. 화면은 이 값으로 정지의 가용성을 정한다(계약 58).
- `RunView::debug_action(command)`는 계약 54의 실행 중 조작 표의 칸이다. 행은 끝난 실행이면 `ended`, `stops`가 `SkippingCleanup`이면 엔진이 아직 알리는 디버그 상태와 상관없이 `skipping-cleanup`(Stop은 이유 `stop-already-requested`, 다른 조작은 `stop-requested`), 그 밖에는 엔진이 마지막으로 알린 디버그 상태다(S3-C 판정 93절의 3).

ResultsError::Read의 detail, HistoryState::Failed의 detail, RunError::InvalidInput의 이유와 RunEntry::owned_bytes의 오류는 LocalizedText다. AttachmentLine의 event 오류와 AttachmentView의 issues도 두 언어를 보관한다. 경로, 시스템의 원문과 기록 철자는 표시할 때 보존한다. Finished에 기록된 fault가 있으면 Recorded fault / 기록된 결함과 그 종류를 기록 순서로 표시한다.

RunsEvent::ControlError의 detail은 현재와 나중의 표시 언어를 모두 보관한다. 읽기·삭제의 경합과 정지 뒤 디버그 조작의 거절도 해당 원인을 두 언어로 전달한다.

기본 언어는 없다(S7-LANG4, ACC-7.5): 한국어를 고르던 `stage_text(target, refusal)`와 `RunError`, `ResultsError`의 한국어 `Display`를 지웠다. 화면은 `stage_text_in(Language, …)`와 `message_in(Language)`에 자기 창의 언어를 준다. `ResultsError`의 `Debug`는 낱말 없이 갈래와 칸을 적고, `MissingLf`의 원문 바이트는 수만 적는다(원문은 `raw`가 그대로 쥔다).

## FX-UI2 · 실행 모델의 결함 수정 (판정 96)

### 한 테스트의 선택 (판단 D-16)

`RunScope::Test(이름)`의 이름은 그 테스트를 엔진이 고르는 이름이다: 실행 설정은 테스트의 첫 `id`, 없으면 제목을 주고, 같은 파일의 다른 테스트의 제목이나 `id`가 아닌 이름만 준다(계약 58). 명령줄의 모호한 `--test`는 계획(FX-PLAN)의 몫이다.

### 다음 실행 확인의 줄과 그 기록 (AST-9, FR-ALL-04, FR-ALL-05)

- `ReviewedLine::file`(RunInputFile)은 그 줄이 든 저장 파일과 수락 때의 다이제스트다. 테스트·그룹 변경이면 받아들인 문서 자신이고, DUT 프로필 변경이면 그 변경이 올린 테스트의 줄이다(계획 비교가 오름을 그 동작에 붙인다). `ReviewedRunInput::file`은 받아들인 문서의 저장 뒤 경로·다이제스트이며 확인이 걸리는 실행을 정한다. 수락이 계획의 통전 증가나 설정값 증가를 찾으면 그 줄들은 모두 들어간다(바뀐 줄만이 아니다). 이름을 댈 수 없는 파일(바뀌지 않은 가져온 그룹)의 오름은 받아들인 문서의 바뀐 줄이 대신한다. 그래서 계획이 올랐는데 줄 목록이 비는 일은 없다. 삭제뿐인 원래 줄은 넣지 않는다.
- `match_request`는 받아들인 문서가 요청의 입력에 같은 바이트로 있으면 `SameBytes`, 다른 바이트면 `Changed`다. 같은 바이트여도 나열한 줄의 파일이 요청에 다른 바이트로 있으면 `Changed`다(줄 번호와 글이 옛 바이트의 것이다).
- `Runs::keep_reviews_in(file, cx)`는 수락한 줄을 앱의 로컬 폴더의 `RECORD_FILE`(`reviewed-run-inputs.txt`)에 둔다. 모델이 시작할 때 백그라운드에서 읽고, 바뀔 때마다(수락, 확인한 실행으로 소비) 옆에 쓰고 옮긴다. 읽기가 답하기 전에는 쓰지 않는다. 첫 줄은 `hbstudio reviewed run inputs 1`이고, 줄마다 탭으로 나눈 `input <hex> <경로>`, `line <번호> <energize|setpoint> <hex> <경로> <글>`, 앞 세션의 모름 `unknown <영어> <한국어>`이다(역슬래시·탭·LF·CR은 `\`, `\t`, `\n`, `\r`). 크기는 `RECORD_BYTES_MAX`(4 MiB)까지 읽는다. 파일이 없으면 빈 기록이다.
- 앞 세션의 기록을 아직 읽지 못했거나(읽는 중) 읽을 수 없으면 빈 것으로 치지 않는다: 모든 실행이 그 이유(`RunReview::record`, LocalizedText)를 단 확인을 거친다. 그 확인을 받아 시작한 실행이 모름을 지운다. 읽을 수 없는 파일은 그 확인 전까지 그대로 둔다. 쓰기에 실패하면 `RunsEvent::ReviewRecordFailed { detail }`(두 언어)을 내고 조립이 알린다. 이 세션의 확인은 그대로다.

### 정지 응답 대기 (FR-ALL-23)

`RunView::stop_pending`은 사람의 정지(디버그가 아닌 실행의 `run.stop`, 디버그 실행의 Stop)를 보냈고 그 답이 아직 적용되지 않은 동안 참이다. 받아들여지거나 오류로 답하거나 실행이 끝나면 거짓이다. 그동안 모델은 지금처럼 정지를 보내지 않고, 화면은 정지를 `쓸 수 없음(엔진 응답 대기)`로 끈다(계약 58).

### 결과의 문맥과 원인 (FR-UXB-9, FR-GAP-7, FR-FNB-8)

- `RunEntry::header`는 이력 행의 기록 머리 전체다(DUT, 입력, 선택, 플래그, 팩 상태). 머리를 읽지 못한 행에는 없다.
- `RunResults::problems()`(`RecordedDetails::problems`)는 기록 차례의 `RecordedProblem`이다: `NodeError { number, source, event }`는 노드 오류 사건, `Refused { number, source, action, refusal }`는 가드가 거부한 동작 줄과 그 `RefusalError`다. 원래 줄의 번호와 원천을 그대로 둔다.
- `read_history`의 부모 폴더가 없으면(한 번도 실행하지 않은 프로젝트) 이력은 `Ready`의 빈 목록이다. 그 밖에 부모를 읽지 못하면 지금처럼 `Failed`다.

#### FX-UI2d · 정지의 낱말과 손 기록 (판정 96, 판단 D-1의 화면 몫)

- **두 화면이 함께 쓰는 낱말.** 결과 보기와 실행 패널(계약 58)이 정지한 실행의 결과를 같은 글로 보이도록 이 크레이트가 짝을 둔다. `hbs run`의 결과 줄과 같은 낱말이다(`hbs_cli.md` 7.5). 화면 라벨이고 새 상태 낱말이 아니다.
  - `stop_text_in(Language, StopKind)`: `정지` / `Stop`, `두 번째 정지` / `Second stop`.
  - `not_run_text_in(Language, NotRunReason) -> String`: `stopped`는 `정지` / `Stop`이다. 이 판이 모르는 이유 철자(기록의 이유 표가 넓어질 수 있다, FX-STOP 요청 2)는 `이 버전이 모르는 값 <철자>`다. FX-ENG4가 더한 이유의 낱말은 FX-UI2e가 더했다(아래 「FX-UI2e」 절).
  - `aborted_by_stop_in(Language, StopKind)`: `중단(정지)`, `중단(두 번째 정지)`. 영어는 ux 3절 판정 축의 빈칸이 있는 `Aborted (Stop)`다.
  - `not_run_verdict_in(Language, NotRunReason)`: `미평가(정지)` / `Not evaluated (Stop)`.
- **기록 줄이 아닌 줄의 이유.** `StoreError::Line`의 이유는 `<n>행 · 기록 줄이 아님(<코덱의 철자>)` / `Line <n> · Not a record line (<spelling>)`이다. 철자는 `hbs_wire::WireError`의 `Debug`(`NotObject`, `Missing { field: "step" }`)다. 그 `Display`는 영어뿐이라 한국어 글에 넣지 않는다(한 언어 장치의 셋째 규칙, FX-UI1b 요청 3). 뒤에 바뀜: 괄호 안은 `Debug` 철자가 아니라 코덱의 고장을 그 언어로 지은 글(`WireError::message_in`)이다: `3행 · 기록 줄이 아님(JSON 객체가 아니다)` / `Line 3 · Not a record line (Expected a JSON object)`(끝의 「꾸러미 FU-LANG」, 꾸러미 FU-LANG, main `80c44b1`).
- **손 기록(`fixtures`).** 기록 판 2의 손 기록 둘이다. 둘 다 테스트 파일 `tests/two.hbt`를 쓰고, `Power on`(10행)을 끊고, `Output is off`(20행)를 돌리지 않았다.
  - `STOPPED_RECORD`: 실행 `00000001`, 폴더 `20260101T000000Z-00000001`. 첫 정지가 12행의 본문을 끊는다. 정리 15행에 노드 오류(`teardown_expired`)가 있다. 두 번째 정지는 위치가 없다.
  - `SECOND_STOP_RECORD`: 실행 `00000002`. 두 정지 모두 12행에 온다.
  - `read_record(folder)`는 그 폴더의 기록을 `open_record`처럼 이 스레드에서 읽는다.
  - `stopped(folder, results)`는 사람이 정지했고 그 기록으로 끝난 실행의 스냅샷이다(`EndCause::Stopped`, 종료 코드는 접은 결과의 것).
- 시험: `tests/results/input_reads.rs`(`load`의 단위 시험)의 `a_line_that_is_no_record_line_is_said_in_both_languages`. 손 기록은 `hbs_view_results`와 `hbs_view_run`의 FX-UI2d 시험이 연다.

#### FX-UI2e · 화면 낱말의 표 하나와 기록의 `let` (판정 96; FX-RES 요청 2, FX-ENG4 요청 3, FX-UI2d 요청 1·2, FX-DOC1 6e)

- **낱말 표 하나(FX-RES 요청 2).** 기록의 사실을 말하는 화면 낱말은 이 크레이트의 `words` 모듈 하나에 있다. 결과 보기와 실행 패널(계약 58)이 같은 함수를 부르고 사본을 두지 않는다(결과 보기의 `words.rs`에 있던 판정·이유 표는 지웠다). 낱말은 `hbs run`의 결과 줄(`hbs_cli.md` 7.2, 7.5, 7.6)과 ux 3절의 것이다. 명령줄(`hbs_cli`)은 자기 표를 그대로 둔다. 이 판이 낱말을 모르는 값은 `이 버전이 모르는 값 <철자>`다(지우지 않는다). 공개 경로는 그대로다(`hbs_runs::verdict_text_in` 등).

  ```rust
  pub fn verdict_text_in(lang: Language, verdict: Verdict) -> String;
  pub fn stop_text_in(lang: Language, kind: StopKind) -> &'static str;
  pub fn not_run_text_in(lang: Language, reason: NotRunReason) -> String;
  pub fn aborted_by_stop_in(lang: Language, kind: StopKind) -> String;
  pub fn not_run_verdict_in(lang: Language, reason: NotRunReason) -> String;
  pub fn let_source_text_in(lang: Language, source: &LetSource) -> String;     // 새것
  pub fn preflight_refusal_text_in(lang: Language, kind: &str) -> String;      // 새것
  pub struct RecordedLet { pub number: u64, pub source: Source, pub event: hbs_record::LetEvent }
  impl RunResults { pub fn lets(&self) -> &[RecordedLet]; pub fn let_line(&self, number: u64) -> Option<&RecordedLet>; }
  ```

  - `verdict_text_in`: 사람의 정지가 끊은 판정 줄(`NotEvaluated(Stopped)`, FX-ENG2)은 정지의 낱말이다: `미평가(정지)` / `Not evaluated (Stop)`. 전에는 `미평가(이 버전이 모르는 값 stopped)`였다(FX-UI2d 요청 1).
  - `not_run_text_in`: `hbs_cli.md` 7.6절 표의 열 줄이다: `stopped` 정지 / Stop, `safety_requested` 안전 상태로 / Make safe, `control_lost` 제어 상실 / Control lost, `port_lost` 포트 상실 / Port lost, `idle_expired` 유휴 한계 만료 / Idle limit expired, `pause_expired` 일시 정지 한계 만료 / Pause limit expired, `safe_plan_unstored` 안전 계획 저장 안 됨 / Safety plan not stored, `suspended` 절전 / Suspend, `identity_mismatch` 신원 불일치 / Identity mismatch, `run_error` 실행 오류 / Run error. 이유 라벨이고 상태 낱말이 아니다. `not_run_verdict_in`은 `미평가(<끝>)` / `Not evaluated (<end>)`다.
  - `let_source_text_in`: `let`이 값을 얻은 곳이다. 읽기는 `읽기 <역할>.<읽기>` / `Reading <role>.<reading>`, 코드 명령의 출력은 `코드 명령 <id> · 출력 <출력>` / `Code command <id> · Output <output>`, 이름 복사는 `이름 복사 $<이름>` / `Name copy $<name>`이다. 이름과 id는 기록에 쓴 그대로다. 이 판이 모르는 원천(`LetSource`는 `#[non_exhaustive]`)은 그 `Debug` 글과 `이 버전이 모르는 값`이다.
  - `preflight_refusal_text_in`: 사전 점검 거부의 철자(`PreflightRefusal::kind`)를 ux 3절의 고정 어휘와 철자로 짓는다(FX-DOC1 6e): `cannot-simulate`는 `시뮬레이션할 수 없음 · cannot-simulate` / `Cannot simulate · cannot-simulate`, `dut-model-missing`은 `DUT 모델 없음 · dut-model-missing`, `driver-not-enabled`(이 PC에서 허용되지 않은 팩의 드라이버)는 `허용 안 됨 · driver-not-enabled`다. 고정 어휘에 대응이 없는 철자(`image-missing`, `role-not-wired` 같은 것)는 `이 버전이 모르는 값 <철자>`다. 낱말을 짓지 않는다.
- **기록의 `let`(FR-FNA-25, FX-ENG4 요청 3).** `RunResults::lets()`는 기록 차례의 `let` 줄이다: 원래 줄의 번호와 원천, 그리고 `LetEvent` 그대로(이름, 원천 `LetSource`, 값, 출처, 증거 구간과 시계). 출처가 없는 복사(반복 변수의 값)는 `origin`이 없고, 모델은 출처를 짓지 않는다. `let_line(number)`는 그 번호의 줄이다(번호 차례라 이분 탐색, 기록 걷기가 쓴다). 판정을 짓지 않는다. 기록을 읽을 때(`open_record`, 끝난 실행의 읽기) 다른 사건과 같은 한 번의 접기에서 모은다. 읽지 않고 지은 `RunResults::new`에는 없다.
- **손 기록(`fixtures`).** 모두 기록 판 2의 손 기록이고, 시험이 실행 폴더에 두고 디스크에서 연다.
  - `ENDS_RECORD`(실행 `00000004`): 한 엔진이 쓰는 기록이 아니다(한 실행에는 끝이 하나다). 두 화면이 모든 끝과 `let`의 원천을 한 번에 보이도록 둔 기록이고 접기가 받는다. 테스트 1(`Power on`, `tests/two.hbt`의 10행)에 `let` 넷(11행 읽기 `v = main.voltage`, 12행 코드 명령 `demo.spin_sample@1`의 출력 `speed`, 13행 출처가 있는 복사 `w = $s`, 14행 출처가 없는 복사 `l = $level`), 통과 줄(15행), 사람의 정지(16행)와 그것이 끊은 줄 `not_evaluated(stopped)`(17행)가 있다. 그 뒤 제어 상실, 포트 상실, 7.6절 표의 차례로 이유마다 `not_run` 하나(`Test 2`의 `stopped`부터 `Test 11`의 `run_error`까지, 20~29행).
  - `PORT_LOST_RECORD`(실행 `00000001`): FX-ENG4의 포트 상실 실행(`fixtures/s7/stop/two.hbt`, `board_a`, `main.on`에서 포트를 잃음)의 기록이다. 그 내보내기가 FX-ENG4의 손 기준 `fixtures/s7/ends/port-lost.csv`·`.xml`과 바이트로 같다.
  - `PREFLIGHT_REFUSED_RECORD`(실행 `00000005`): 사전 점검이 거부한 시뮬레이션 실행이다. 머리에 모델이 없고(`sim_model: null`), 거부는 `dut-model-missing`, `cannot-simulate`, `image-missing`이다.
- 시험: `src/words.rs`의 단위 시험(`tests/results/words.rs`: 끝의 낱말, 판정과 이유, `let`의 원천, 사전 점검 거부), `tests/results/fx_ui2e.rs`(`let` 줄과 출처, 실행 패널의 셈이 모든 끝을 말함, 포트 상실 기록의 내보내기가 손 기준). 두 화면에 사본 표가 없는 것은 `hbstudio`의 `fx_ui2e::the_results_view_and_the_run_panel_keep_no_copy_of_the_verdict_words`가 본다.
- **아직 없는 것.** FX-MRG2 요청 1의 읽는 쪽(기록 머리 입력의 뿌리 표시)은 쓰는 쪽(FX-CLI5, 기록 판 3)이 아직 병합되지 않아 하지 않았다. `RunResults::input_path`는 지금 규칙(FX-MRG2 절) 그대로다. (FX-UI3가 했다: 위 FX-MRG2 절 아래의 FX-UI3 절.)

#### FX-UI3 · 끝이 끊은 테스트, 끝의 줄, 이 판이 아는 사전 점검 철자 (판정 96; FX-END 요청 2, FX-ENG5 요청 2, FX-CLI5 요청 4)

```rust
pub fn aborted_by_end_in(lang: Language, test: &TestResult) -> Option<String>;   // 새것
pub const PREFLIGHT_SPELLINGS_WITHOUT_A_WORD: [&str; 20];                         // 새것
// fixtures: MAKE_SAFE_RECORD, LATER_END_RECORD                                      // 새것
```

- **끝이 끊은 테스트(FX-END 요청 2).** `aborted_by_end_in`은 끝이 끊은 `중단` 테스트의 판정 낱말이다. `hbs run`의 결과 줄 2와 같은 사실이다(`hbs_cli.md` 7.7). 사람의 정지는 그 종류(`TestResult::stopped`: `중단(정지)`, `중단(두 번째 정지)`), 줄이 따로 없는 끝은 그 끝의 낱말(`TestResult::cut_by`: `중단(안전 상태로)` / `Aborted (Make safe)` 따위, 7.6절의 표). 중단이 아니거나 기록이 이름 짓는 끝이 끊지 않은 테스트는 `None`이고 낱말은 `중단` 하나다. `verdict_counts_in`, 결과 보기, 실행 패널이 이것을 부른다. 전에는 줄이 따로 없는 끝이 끊은 테스트가 이유 없는 `중단`이었다.
- **끝의 낱말.** `not_run_text_in`의 낱말이 끝 자체의 줄(`RunResult::ends`, 기록 판 3의 `run_end`)의 이름이기도 하다. 첫 끝과 그 뒤의 끝(FX-ENG5) 모두다.
- **이 판이 아는 철자(FX-CLI5 요청 4).** `preflight_refusal_text_in`은 `이 버전이 모르는 값 <철자>`을 이 판이 모르는 철자에만 쓴다. 이 판이 쓰는 철자인데 ux 3절 고정 어휘에 대응이 없는 것(`PREFLIGHT_SPELLINGS_WITHOUT_A_WORD`: `hbs_plan::PreflightKind`의 열넷, 엔진의 `safe_order_incomplete`·`safe_order_interleaved`, 무인 벤치 실행의 `pack-not-allowed`·`no-bench-devices`·`device-configuration`·`permit-missing`)은 명령줄처럼 철자만 보인다(`image-missing`). 위 FX-UI2e 절의 「고정 어휘에 대응이 없는 철자(...)는 `이 버전이 모르는 값 <철자>`다」를 이렇게 고쳤다. 표는 손으로 적었고, `hbstudio`의 `fx_ui3::words::every_preflight_kind_is_known_to_the_results_screen`이 `PreflightKind`의 모든 갈래와 견준다. 명령줄의 시험(`load_text::tests::the_refusal_words_are_the_results_screens`)이 읽는 `"<철자>" => W::<낱말>,` 줄은 그대로다.
- **손 기록.** `MAKE_SAFE_RECORD`는 FX-END의 손 기준 `fixtures/s7/ends/make-safe.run.jsonl`(판 3)이다. `LATER_END_RECORD`(실행 `00000006`)는 판 3의 손 기록이다: 사람의 정지가 테스트 1의 본문(12행)을 끊고, 그 정리 15행에서 "안전 상태로"가 남은 정리를 건너뛴다(뒤의 끝, `run_end` `safety_requested`, 그 철자의 정리 실패). 이 판의 접기가 받는다.
- **하지 않은 것.** 끝이 끊은 판정 줄의 `미평가(<끝>)`(`verdict_text_in`의 `NotEvaluated` 갈래, `hbs_cli.md` 7.8)는 하지 않았다. 그 이유 철자(`NotEvaluatedReason`의 끝 갈래)는 FX-ENG5가 더하고, 이 꾸러미의 기점에 없다. (FX-CLEAN이 했다: 아래 항목.)
- 시험: `src/words.rs`의 단위 시험(`tests/results/words.rs`: `a_test_an_end_cut_is_aborted_with_that_end_as_its_reason`, `a_known_refusal_without_a_word_is_its_spelling_and_only_an_unknown_one_is_unknown`), `tests/results/fx_ui3.rs`(손 기록 둘을 실행 폴더에서 읽은 셈과 끝).
- **FX-CLEAN · 끝이 끊은 판정 줄의 `미평가(<끝>)`(판정 96의 FX-UI3 요청 1).** 새 손 기록 `fixtures::CUT_LINES_RECORD`, `STOP_THEN_MAKE_SAFE_RECORD`.
  - **낱말.** `verdict_text_in`의 `NotEvaluated` 갈래는 앞의 실패와 앞의 오류 밖의 이유를 그 줄을 끊은 끝으로 읽고(`hbs_record::NotRunReason::of_cut_line`) 그 끝의 낱말을 단다: `not_run_text_in`의 표 하나, `hbs_cli.md` 7.8절. `NotEvaluated(SafetyRequested)`는 `미평가(안전 상태로)` / `Not evaluated (Make safe)`이고 `포트 상실`, `제어 상실` 따위의 열 끝이 모두 같다. 정지(`stopped`)도 같은 길이다(`미평가(정지)`). 같은 끝이 남긴 테스트의 낱말(`not_run_verdict_in`)과 같다. 새 상태 낱말은 없다(판정 낱말은 ux 3절의 `미평가`, 끝의 낱말은 이유 라벨). 그 앞에는 정지 밖의 끝이 `미평가(이 버전이 모르는 값 safety_requested)`였다. 이 판이 모르는 이유는 지금처럼 `이 버전이 모르는 값 <철자>`다.
  - **손 기록.** 두 상수는 FX-ENG5의 손 기준 `fixtures/s7/ends/cut-lines.run.jsonl`, `stop-then-make-safe.run.jsonl`(판 3, 실행 `00000001`)이다. 앞의 것은 "안전 상태로"가 본문 11행에서 끊은 판정 줄 12행(`not_evaluated(safety_requested)`)이고, 뒤의 것은 정지가 끊은 판정 줄 12행(`not_evaluated(stopped)`)과 그 정리 14행의 뒤의 끝 "안전 상태로"다.
  - **화면.** 결과 보기는 판정 줄마다 행이 있어 그 줄이 `시뮬레이션 실행 · 미평가(안전 상태로) · 12줄`다. 실행 패널은 끝난 실행을 테스트와 끝으로 말한다(셈은 테스트의 판정, 사실은 끊긴 테스트·돌지 않은 테스트·노드 오류·정지·끝). 판정 줄의 행이 없어, 같은 기록에서 `중단(안전 상태로) · Power on draws nominal current`와 끝의 행 `안전 상태로 · pass.hbt · 줄 11`을 보인다.
  - 시험: `src/words.rs`의 단위 시험(`tests/results/words.rs`의 `every_end_has_its_words_for_the_lines_it_cut`: 열 끝의 두 언어, 같은 끝의 `not_run_verdict_in`과 같음), `hbs_view_results`의 `tests/results/fx_clean.rs`(손 기준 둘을 실행 폴더에서 연 결과 보기의 행, 두 언어), `hbs_view_run`의 `tests/run/fx_clean.rs`(같은 둘의 실행 패널 사실과 셈, 두 언어).

시험: `src/reviewed_input.rs`의 단위 시험, `tests/reviewed_input`(세션을 넘는 기록, 읽지 못한 기록, 쓰지 못한 기록), `tests/results`(거부된 호출, 빈 이력과 머리), `tests/runs/second_stop.rs`(정지 응답 대기).

## FX-UI2b · 시각의 글 (판정 96, FR-UXB-26)

`time_text`는 기록과 엔진이 나노초로 센 값을 화면이 읽을 수 있는 글로 짓는다. 그 값이 닿는 가장 큰 단위(`s`, `ms`, `us`, `ns`)로 쓰고, 반올림하지 않으며, 끝의 0만 뺀다: `1500000000`은 `1.5 s`, `130`은 `130 ns`, `2000000130`은 `2.00000013 s`다. `unit_for(n)`이 단위를, `number_in(n, unit)`이 그 단위의 수를, `nanos_text(n)`이 둘을 함께 준다. 구간의 두 끝은 늦은 끝의 단위 하나로 쓴다(결과 보기). 위치 낱말과 시계 이름은 지금처럼 그 곁에 붙는다. 시험: `src/time_text.rs`의 `a_count_reads_in_its_largest_unit_and_keeps_every_nanosecond`.

## FX-UI2c · 이력과 기록 열기의 새 읽기 (판정 96, 판단 D-11·D-12)

- **실행 목록(D-12).** `read_history`는 `hbs_run_store::list_run_folders`로 나열한다. 실행 폴더는 지금처럼 한 항목씩이고, 이름 꼴이 틀렸거나 종류를 읽지 못한 폴더는 그 항목 하나다: `started_utc`는 `None`, `target`·`source`·`refusal`·`header`는 없고, `state`는 `EntryState::Unreadable(ResultsError::Read { path: 그 폴더, detail: 저장소의 이유 })`, `owned_bytes`는 같은 이유의 `Err`다. 나머지 실행은 목록에 남는다. 차례는 실행들(시작, 실행 id) 다음에 그런 폴더들(이름 차례)이다. 기록 폴더 자체를 읽지 못할 때만 `Failed`다.
- `RunEntry::started_utc`는 `Option<Arc<str>>`다(공개 표면의 바꿈. 쓰는 곳은 이 크레이트와 `hbs_view_results`뿐이다).
- **지우기.** `select_removal`은 `list_run_folders`의 실행 항목에서 고른 폴더를 다시 찾는다. 그래서 다른 폴더의 이름 꼴이 틀려도 실행은 지워진다. `started_utc`가 없는 항목은 지우지 않는다: `RunError::InvalidInput(「실행 기록으로 나열되지 않은 폴더」 / "Folder not listed as a run record")`.
- **찢긴 마지막 줄(D-11).** 기록 열기(`open_record`)와 이력 행의 접기는 `fold_run_to_torn`을 쓴다. 끝 LF가 없는 마지막 줄은 접기를 끝낼 뿐이다: 결과는 그 앞의 온전한 줄까지이고 꼬리가 없으므로 `complete = false`(기록 미완)다. `RunResults::torn_line()`은 그 줄의 `TornRecordLine { path: <폴더>\run.jsonl, number(1부터), raw }`이고, 바이트는 받은 그대로이며 복호하지 않는다. `Debug`는 바이트 수만 적는다. 첫 줄이 찢겼으면(머리가 없다) 지금처럼 `ResultsError::MissingLf`이고, 온전한 줄의 오류(`LineTooLong` 등)도 지금처럼 오류다.
- **엄격한 읽기의 남은 쓰임.** 이 크레이트는 `fold_run_with`를 더 쓰지 않는다. `fold_run_with`는 같은 크레이트의 `fold_run`이 쓴다(`fold_run`은 `hbs_cli`가 쓴다). 엄격한 나열 `list_runs`는 쓰는 곳이 없어 FX-CLI3이 지웠다(`hbs_run_store.md`).

시험: `tests/results`의 `a_torn_last_line_opens_as_an_incomplete_record_with_its_whole_lines_and_the_torn_line`, `a_misnamed_folder_is_one_unreadable_entry_and_the_other_runs_stay_listed_and_deletable`.

## 꾸러미 FU-LANG · 기록 줄이 아닌 줄의 이유

- **글.** `StoreError::Line { number, error }`의 이유(`load.rs`의 `store_reason`)는 `<n>행 · 기록 줄이 아님(<글>)` / `Line <n> · Not a record line (<words>)`이고, `<글>`은 `error.message_in(lang)`이다(`hbs_wire.md`의 「꾸러미 FU-LANG: `WireError`의 두 언어 글」). 전에는 `Debug` 철자(`NotObject`, `Missing { field: "step" }`)였다. 예: `3행 · 기록 줄이 아님(멤버가 없다: step)` / `Line 3 · Not a record line (Missing member: step)`, `3행 · 기록 줄이 아님(쓸 수 없는 값: an Int value)` / `Line 3 · Not a record line (Unsupported value: an Int value)`.
- **의존.** 이 크레이트의 일반 의존에는 `hbs_wire`가 없다(`Cargo.toml`은 그대로다). 값은 `hbs_run_store::StoreError`가 싣고, 고유 메서드라 크레이트를 이름 짓지 않고 부른다.
- **시험.** `tests/results/input_reads.rs`(`load`의 단위 시험)의 `a_line_that_is_no_record_line_is_said_in_both_languages`: 다섯 갈래의 두 언어 이유를 손으로 쓴 글과 견준다.

## P2-C · 실행 묶음과 계산 출처 (계약 변경 P2-C, ADR 0058·0059)

구현은 꾸러미 SUITE-G(묶음)와 CALC-G(계산 출처)다.

- **묶음의 시작.** 실행 설정의 「무엇을」이 묶음 파일이면 모델은 `run.start`에 `suite`를 싣고 `tests`를 항목 차례로, `selection`을 비워, `input_sha256` 하나로 보낸다(`hbs_wire.md`의 「P2-C」). 묶음이 `duts`를 선언했으면 실행 설정의 DUT 고르기는 그 목록이고 다른 프로필을 고를 수 없다. 프로필 여럿이면 지금의 프로필 축처럼 프로필마다 실행 하나다.
- **결과.** 기록의 접기 결과에 묶음 중단(`suite_stop`, `not_run` `suite_stopped`)과 묶음 준비 실패가 든다. 결과 모델은 항목별 묶음(항목의 파일과 그 테스트)을 낸다.
- **구현(꾸러미 SUITE-G).**
  - `RunChoices::suite: Option<RunSuite>`, `pub struct RunSuite { pub file: RunInputFile, pub name: Arc<str>, pub input_digest: Digest }`. 묶음 실행의 요청은 `RunRequest::file`과 `RunChoices::more`가 항목의 파일(항목 차례)이고 `RunRequest::input_digest`와 `RunMoreFile::input_digest`는 지금처럼 파일마다의 것(실행 준비가 그 사이 바뀌지 않았는지 대 보는 값)이다. 시작(`control.rs`의 `message`)은 `suite`를 싣고, `input_sha256`은 `RunSuite::input_digest`, `test_inputs`는 비우고, 선택은 비운다. 범위가 `RunScope::File`이 아니면 시작 전에 `RunError::InvalidInput(「실행 묶음의 항목이 테스트를 고름」)`이다. 디버그 시작의 안쪽 시작도 같다.
  - 결과: `RunResults::suite()`(머리의 `suite`), `RunResults::suite_entries()`(묶음 기록의 테스트 입력, 머리의 차례, 한 번씩; 묶음이 아니면 빈 목록).
  - 낱말(`src/words.rs`): `suite_setup_failed_verdict_in`(`오류(묶음 준비 실패)` / `Error (Suite setup failed)`), `test_verdict_reason_in`(끝이 끊은 테스트의 `중단(<끝>)`, 묶음 준비 실패의 위 낱말), `suite_stop_text_in`(`묶음 중단 · <판정>`), `left_by_suite_stop`, `suite_stopped_text_in`(`미평가(묶음 중단) · <수>`, 없으면 `None`).
  - 시험: `src/control.rs`의 `a_run_suites_start_is_the_hand_body_the_engine_accepts`(`fixtures/s11/suites/start.lines`의 첫 몸과 바이트로 같음, 범위가 있는 묶음의 거부), `tests/results/words.rs`의 `the_suites_words_are_ux_3s_in_both_languages`.
- **계산 출처.** 결과의 줄이 출처 `computed`이면 근원(`from`, `computed_from`)을 함께 지닌다. 낱말은 `계산` / `Computed`이고, 근원이 있으면 `계산(<출처 낱말들>에서)`(근원의 출처 낱말을 출처 축의 차례로 ` · `로 잇는다: `계산(측정에서)`, `계산(설정값 되읽기 · 측정에서)`) / `Computed (from <words>)`다. 근원이 `[]`이면 `계산`이다.
- **구현(꾸러미 CALC-G).** 낱말은 이 크레이트의 한 표에 있다(`src/words.rs`). 화면은 사본을 두지 않는다.
  - `pub fn origin_text_in(lang: Language, origin: Origin, inputs: Option<&[ComputedInput]>) -> String`: 출처 축의 낱말(`Origin::word`, `hbs_schema.md`의 「CALC-G」). 출처가 `computed`이고 근원 목록이 있으면 그 목록의 출처마다 한 번씩, 출처 축의 차례(`Origin::ALL`)로 잇는다. 목록의 차례(인자의 선언 차례)를 따르지 않는다: `calc.power`의 근원 `voltage` 설정값 되읽기, `current` 측정은 `계산(설정값 되읽기 · 측정에서)`이다. 빈 목록은 `계산`이다. 다른 출처와 목록이 없는 계산 출처는 낱말 하나다(목록을 짓지 않는다).
  - **「모름」 낱말의 근원(판정 J132 4).** 원소 가운데 `weak: not_known`(`ComputedInput::not_known`)이 하나라도 있으면 뒤에 ` · 근원 값 알 수 없음` / ` · Input value Unknown`이 붙는다: `계산(설정값 되읽기에서) · 근원 값 알 수 없음`. 새 상태 낱말이 아니다: ux 3 출처 축의 `알 수 없음`을 그것이 말하는 것(`근원 값`)과 함께 쓴 꼴이고, 증거 행이 값이 없는 자리를 `값 알 수 없음`이라 하는 꼴과 같다. 출처 낱말 `알 수 없음`(근원의 출처가 `unknown`)과 섞이지 않는다: 그 낱말은 괄호 안에 있다.
  - `pub fn computed_input_text_in(lang: Language, input: &ComputedInput) -> String`: 근원 원소 하나의 줄 `<인자> · <출처 낱말>`이다(`a · 측정`). 「모름」 낱말을 받은 원소는 ` · 값 알 수 없음` / ` · Value Unknown`이 붙는다(`state · 설정값 되읽기 · 값 알 수 없음`). 계산 값을 받은 인자는 그 값의 근원마다 원소 하나다(기록의 목록 그대로).
  - 손 기록 `fixtures::COMPUTED_RECORD`(실행 `00000007`, 판 5): 측정 근원의 계산 `let`과 통과 판정, 두 출처(설정값 되읽기·측정)의 `let`, 계획 값만의 `let`(빈 목록), 계산 값의 이름 복사, 「모름」 근원과 지령(미확인) 근원의 판정 불가(약한 근거) 줄 둘.
  - 시험: `tests/results/words.rs`의 `a_computed_origin_names_its_inputs_origins_in_the_axis_order`(축의 차례, 한 번씩, 빈 목록, 「모름」, 측정 출처 곁의 목록은 읽지 않음, 두 언어), `each_input_of_a_computed_value_names_its_argument_and_origin`.

### MON-FIX2 · 시작의 실행 모니터 번호 (판정 J166)

- **시작.** `start`, `start_debug`, `start_with`의 첫 인자가 세대 하나에서 `StartSession { generation: u64, monitor_from: u64 }`으로 바뀌었다. `generation`은 앞과 같은 Station 세대이고, `monitor_from`은 시작을 청하기 바로 앞에 읽은 station의 다음 실행 모니터 번호(`StationSnapshot::next_run_monitor`, `hbs_station.md`의 「MON-FIX2」 절)다. 실행 패널의 시작과 다시(`hbs_view_run`의 `launch.rs`)가 station에서 읽어 준다. 보내는 바이트는 그대로다.
- **`RunView::monitor_from: u64`.** 시작이 받은 번호를 그대로 둔다. 한 엔진 세션의 다음 실행은 끝난 실행의 id를 가질 수 있으므로(`hbs_station.md`의 「MON-FIX」), 뷰는 엔진 세션과 id에 이 번호까지 맞는 실행 모니터만 그 실행의 것으로 본다(실행 패널의 들여다보기, 조립이 모니터에 주는 사실).
- 손 값(`fixtures`)의 실행은 `monitor_from: 0`이다: 손 화면이 내는 station의 모니터는 번호가 없고(0) 그 실행의 것이다.
- 시험: `tests/runs/started_by.rs`(시작의 세대와 번호가 실행 보기에 그대로 남음).

## SLOT-G · 슬롯의 낱말 (ADR 0067, `ux.md` 3절 「슬롯」)

화면이 기록 판 6의 슬롯 사실을 말하는 낱말의 표 하나(`src/words.rs`). 결과 보기와 실행 패널이 읽는다.

- `pub fn slot_overrun_text_in(lang: Language, overrun: &hbs_record::version6::Overrun) -> String`: `슬롯 시간 넘김 · 2 ms · 줄이 늦음` / `Slot time overrun · 2 ms · Lines late`. 넘긴 양은 기록의 ns를 정확한 가장 큰 단위로(`time_text::nanos_text`, FR-UXB-26: `1.5 ms`), 늦은 것은 `OverrunCause`마다 `줄이 늦음`, `다음 슬롯 준비가 늦음`, `늦게 도착`, `일시 정지`다. `hbs run`의 줄 2f는 양을 그 단위가 나누는 가장 큰 단위로 쓴다(`1500 us`): 같은 값이고 화면은 FR-UXB-26의 꼴을 따른다.
- `pub fn event_ordinal_text_in(lang: Language, ordinal: u32) -> String`: `2번째 사건` / `Event 2`.
- `pub fn end_read_late_text_in(lang: Language, nanos: u64) -> String`: `끝 읽기 · E 뒤 2 ms에 요청` / `End read · Requested 2 ms after E`. 0은 `0 ns`다.
- 손 fixture `fixtures::slot_overran_results()`: 손 통과 기록(`pass_results`)에 판 6의 손 사실을 더한 것. 테스트의 4행 슬롯이 2 ms 넘김(`lines`), 파일 범위의 2행 슬롯이 1.5 ms 넘김(`prepare`), 첫 판정 줄이 `ordinal` 2와 `read_late` 2 ms다. 판정은 통과 그대로다.
- 시험: `tests/results/words.rs`의 `the_slot_words_are_ux_3_s`(원인 넷, 단위, 두 언어, 0의 늦음).

## UXR-L2 · 한 글 문과 원문 표지 (꾸러미 UXR-L2, ADR 0070)

- **한 글 문 없음.** 제품 코드에 `LocalizedText::same`이 없다. 실행 기록 폴더를 읽지 못한 이유(`history_reason`)와 수락한 변경 기록을 읽거나 쓰지 못한 원인(`reviewed_input.rs`)은 시스템의 글을 운영체제 원문 표지 뒤에 싣는다: `운영체제 원문: <시스템의 글>` / `OS raw text: <system text>`. 운영체제의 오류 코드가 없는 실패는 `시스템의 글 없음` / `No system text`다(`ux.md` 1, 판정 J85). 수락한 변경 기록을 저장하지 못한 알림은 그 원인을 그대로 싣는다(`수락한 변경 기록을 저장하지 못함 · <경로> · <원인> · …`).
- **저장소 이유의 표지.** 기록 저장소의 만들기·읽기·쓰기 실패(`hbs_run_store::StoreError`의 `Create`, `Read`, `Write`, 그 `detail`은 시스템의 글)는 `<자리> · 운영체제 원문: <글>` / `<place> · OS raw text: <text>`다(앞에는 `<자리> · <글>`, 실행 기록 폴더 자신이면 표지 없는 글 하나).
- **엔진의 글.** 시작 거부의 `usage`·`load` 세부와 엔진의 글은 `RawSource::Engine`의 표지 뒤다(위 FX-MRG3의 줄). 표지는 `hbs_schema::language::RawSource`에서 읽는다.
- **시험.** `src/load.rs`의 `a_record_folders_reason_names_it_in_the_words_language`(표지와 두 언어), `tests/runs/refusal_words.rs`, `tests/runs/state_words.rs`가 새 꼴이다.

## 꾸러미 UXR-TEST: 기록의 테스트, 마지막 기록, 여러 테스트의 범위 (계약 변경 UXR-C2, ADR 0071의 결정 2)

- `RunEntry::tests: Arc<[RecordedTest]>`: 이력이 접은 기록의 테스트마다 그 파일(머리의 입력 번호, `test` 줄의 다이제스트로 잇는다), 제목, `RecordedOutcome`(`Folded { kind, words }`: 판정 낱말과 두 언어의 판정 글, 결과 행의 글과 같다. `Unfolded`: 끝나지 않은 기록). 들어간 테스트 다음에 남겨진 테스트(`미평가(<끝>)`)다. 머리를 읽지 못한 기록은 비어 있다.
- `last_records(entries, root, dut, target, indexed)`: 그 DUT 프로필(뿌리에서의 경로)과 대상의 기록 가운데 테스트마다 가장 새 기록(`LastRecord`: 폴더, 시작, 대상, DUT 이름, 결과, 그 파일의 다이제스트). 끝나지 않은 기록은 그 선택이 고른 파일의 테스트(색인이 주는 `IndexedTest`)도 `Unfolded`로 든다: 앞 기록으로 채우지 않는다. 다른 프로필이나 대상의 기록은 들지 않는다.
- `input_from_root`, `dut_from_root`, `tests_of(RunResults)`: 머리 경로의 풀이와 열린 기록의 테스트.
- `RunScope::Tests(Arc<[Arc<str>]>)`: 이름마다 한 테스트를 고르는 여러 테스트(실패한 것만 다시 실행). 시작 줄의 `tests`에 그 이름들이 간다. 디버그 선택도 같다.
- fixture: `fixtures::MIXED_RECORD`(손 기록: 통과, 실패, 판정 불가, 오류, 중단, 미평가), `MIXED_FILE_DIGEST`, `MIXED_TITLES`. 시험: `tests/results/uxr_test.rs`.

## 꾸러미 UXR-RUN2: 판정의 한 줄 뜻, 마지막 기록의 역할 (계약 변경 UXR-C2, ADR 0071의 결정 2·4)

- `verdict_meaning_in(lang, verdict) -> Option<&str>`: 판정 낱말의 한 줄 뜻. 한국어는 용어집 3장의 한 줄 뜻 그대로이고 영어는 그 짝이다. `미평가`는 앞의 실패나 오류가 남긴 줄(`earlier_failure`, `earlier_error`)에만 뜻이 있고, 실행의 끝이 끊은 줄에는 `None`이다. `suite_stopped_meaning_in`, `suite_setup_failed_meaning_in`: 이유 `묶음 중단`, `묶음 준비 실패`의 한 줄 뜻(용어집의 글에서 `…의 이유:`와 코드 표시를 뺀 것).
- `LastRecord::roles: Arc<[RoleRef]>`: 그 기록의 역할과 드라이버, 능력마다의 검증 수준. 탐색의 판정 툴팁이 벤치 실행의 검증 수준을 말한다(`hbstudio.md`의 「꾸러미 UXR-RUN2」). `RoleRef`, `CapabilityVerification`, `Capability`, `VerificationLevel`을 다시 내보낸다.
- 시험: `tests/results/words.rs`의 `the_meanings_of_the_verdict_words_are_the_glossarys_in_both_languages`(용어집을 읽어 견준다).

## 꾸러미 UXR-FIN2: `미평가(끝의 낱말)`의 뜻

- `verdict_meaning_in(lang, Verdict::NotEvaluated(이유))`는 이유가 실행의 끝(`NotRunReason::of_cut_line`이 아는 것)이거나 답을 받지 못한 `operator`(`NoOperator`, `OperatorTimeout`)면 용어집 3장의 행 「미평가(끝의 낱말)」의 뜻이다(코드 표시 없이. 영어는 그 짝). 앞의 실패·오류는 지금처럼 「미평가(이유)」의 뜻이고, 모르는 이유는 `None`이다.
- 시험: `tests/results/words.rs`의 `the_meanings_of_the_verdict_words_are_the_glossarys_in_both_languages`(끊긴 줄 일곱이 용어집의 그 행과 같음).

## 꾸러미 UXR-W3K: 기록 걷기의 자리 찾기 (계약 변경 UXR-C4, `ux.md` 7.2 「판정 행에서 연다」)

- `RecordedWalk::index_of_event(number) -> Option<usize>`: 기록 사건 `number`의 자리의 번호(`points()` 가운데). 자리는 기록의 차례이고 번호가 오르므로 이분 탐색이다. 걷기가 서지 않는 사건(정지, `not_run`, 끝 상태 같은 것)과 이 기록에 없는 번호는 `None`이다.
- `RecordedWalk::index_at_step(step) -> Option<usize>`: 줄 `step`의 경계가 아닌 첫 자리. 반복을 포함한 `StepRef` 전체로 견준다. 테스트의 줄에서는 그 들어감(`ScopeStart`)이고 같은 줄의 나감(경계)이 아니다. 그 줄의 자리가 없으면 `None`이다.
- 결과 보기의 `여기서 기록 걷기`가 행의 줄로 먼저, 그 판정 사건의 번호로 다음에 찾는다(`hbs_view_results.md`의 「꾸러미 UXR-W3K」). 둘 다 기록을 읽을 뿐이고 이웃한 자리로 답하지 않는다.
- 시험: `tests/results/uxr_w3k.rs`(손 기록 `MIXED_RECORD`: 판정 사건 5의 자리를 번호와 줄로, 테스트 줄은 들어감, 정지 사건과 없는 줄은 `None`).

## 꾸러미 UXR-W3J: 멈춘 자리의 이름과 멈춘 까닭 (계약 변경 UXR-C4, ADR 0072의 묶음 J)

- `Runs::name_debug_halts()`: 그 뒤의 디버그 시작이 들여다보기와 함께 `values`를 청한다(`inspect_debug_halts`를 함께 부른 때만: 전송은 `inspect` 없는 `values`를 거부한다). 부르지 않으면 시작의 바이트는 앞과 같다. 조립은 실행 패널이 있을 때 둘을 부른다.
- 다시 내보냄: `BindingEntry`, `BindingKind`, `BindingState`, `MissingWhy`, `StopCause`, `StoppedBy`, `StoppedVerdict`, `INSPECTION_ENTRIES_MAX`, `ArgValue`(`hbs_engine_client::ManualArgument`), `ValueKind`. `fixtures::spelled(&Value)`는 뷰 시험의 손 값을 전송의 꼴로 짓는다.
- 들여다보기는 지금처럼 `DebugChanged::inspection`과 다시 온 들여다보기가 바꾼다. 모델은 값을 고치거나 채우지 않는다.
- 시험: `tests/runs/values.rs`(손 대본 `values.transcript`의 재생: 일지의 시작이 `values`를 실음, 중단점과 실패의 이름, 까닭).

## 꾸러미 UXR-T1

- 다시 내보냄: `ComputedInput`(`hbs_record::version5`, `BindingEntry::computed_from`의 항목).
