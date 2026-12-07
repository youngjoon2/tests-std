# 결과 보기 계약 58

## 기록과 화면

ResultsServices는 Runs, Documents, Navigator를 보관한다. create_results는 이 서비스들, UiAppearance, 포커스 순번, 창 및 앱을 받아 ResultsView를 만든다. 왼쪽에는 실행 이력, 오른쪽에는 고른 기록이 있다. ResultsFrame은 읽은 이력 상태와 선택 기록, 실제 지은 행 수를 싣는다. 기록을 읽지 않았거나 고르지 않은 상태를 빈 실행이나 통과로 만들지 않는다. render는 IO나 정렬, 줄 비교를 하지 않으며 목록은 고정 높이로 가상화한다.

ShownRecord의 머리는 결과 행이 없는 거부도 실제 거부 단계로 표시한다. ShownRecord는 폴더, 결과 행, 채널의 끝 상태, 거부의 단계와 알림을 보존한다. 각 행에는 실제 단계, 판정 아이콘과 낱말·까닭, 제목, 반복 값·회차, 증거, 원문으로 갈 수 있는 상태가 있다. 증거는 사건 번호, 원천과 VerdictEvent가 준 값·단위·출처·구간·시계·표본 수·가장 긴 간격을 그대로 쓴다. 선택 멤버의 부재는 정보 부재다. 시뮬레이션 기록의 단계는 `시뮬레이션 실행`이다. 정적 거부와 사전 점검 거부는 기록의 단계값대로 `정적 검사`, `사전 점검`으로 구별한다. 판정 없음·판정 불가·건너뜀은 각각의 낱말과 기록된 까닭을 보인다. 검증 수준은 머리의 능력별 증거에서만 읽는다.

끝 상태는 채널마다 `확인됨`, `지령됨(확인 불가)`, `실패`, `알 수 없음`이다. 지령되지 않은 이유가 기록에 있으면 곁에 표시한다. 잘린 기록은 `기록 미완`, 첨부가 중복 줄의 번호·원천·내용과 어긋나면 `첨부가 기록과 맞지 않음`이다. 두 표지는 Warning 아이콘과 쓰며 원문과 읽기 실패도 보존한다(계약 36·53, 판정 53). 결과를 확인할 수 없는 엔진 상태 `결과 불명`과 구분한다.

## 기록에서 줄로

StepRef의 입력 다이제스트로 읽은 실행 당시 원문과 열린 문서의 현재 판을 배경에서 비교한다. 비교나 그 줄의 열기 요청을 기다리는 동안은 `찾는 중`이다. 그 경로로 열려 있거나 요청 답으로 식별된 문서가 없으면 `문서가 열려 있지 않음`을 표시한다. Same과 Moved는 각각 `같음`, `옮겨짐`과 현재 LineId를 지닌다. Gone은 `사라짐`, 비교 한도를 넘으면 `쓸 수 없음(비교 한도)`을 표시한다. 두 경우에 Enter는 그 이유를 알린다.

기록 원문과 입력의 절대 경로가 있어 이동할 수 있으면 Enter는 Navigator의 `request_line`에 경로, 원문, 기록의 1부터 시작하는 줄 번호를 넘긴다(판정 62). 뷰는 요청 번호를 기억한다. 조립이 파일을 열고 현재 문서에서 맞춘 줄로 이동한 뒤 `NavLineEvent::Answered`를 보낸다. 성공 답은 문서 id와 맞춘 LineId를 주고, 실패 답은 뷰가 표시할 이유를 준다. 같은 파일이 다른 경로로 열려 있어도 답에 든 문서 id로 이후의 편집을 비교한다. 닫히면 그 연결을 지운다. 다른 줄이나 다른 기록을 고른 뒤 앞선 답이 도착하면 현재 화면을 유지한다. 일반 문서의 `Opened`와 `OpenFailed`는 줄 이동의 성공·실패를 대신하지 않는다.

### FX-MRG2 · 프로젝트 뿌리에서 쓴 입력 경로 (판정 96, GEN-R-18)

- 결과 행과 원인 행의 연결, Enter가 `request_line`에 넘기는 경로, 기록 걷기의 중단점 맞춤과 `원본 줄`은 입력의 경로를 `RunResults::input_path`(계약 36의 FX-MRG2 절)에서 얻는다. 기록 판 2가 프로젝트 뿌리에서 쓴 경로(`tests/boot.hbt`)는 그 기록의 프로젝트 아래 파일(`<프로젝트>\tests\boot.hbt`)로 열린 문서와 견주고, Enter는 그 절대 경로를 넘긴다. 판 1 기록의 경로와 절대 경로는 지금처럼 쓴 그대로 견준다.
- 기록의 프로젝트를 정할 수 없으면 그런 경로는 어떤 파일도 아니다: 행은 지금처럼 `문서가 열려 있지 않음`이고, Enter는 `쓸 수 없음(기록의 입력 경로가 절대 경로가 아님)`을 알린다. 판 1 기록의 상대 경로도 그렇다(그 실행이 받은 글이라 뿌리에서의 경로가 아니다).
- 행의 파일 이름(FR-UXB-26)은 같은 경로의 마지막 이름이다.
- 시험: `tests/results/fx_mrg2.rs`. 앱의 끝에서 끝은 `hbstudio`의 `run::real::the_real_example_saves_runs_follows_moves_reruns_and_refuses_changed_bytes`다.
- **기록 판 3의 경로 종류(FX-UI3).** 머리의 입력이 `path_kind`를 적으면 그 종류대로다(계약 36의 FX-UI3 절): `from_root`는 기록의 프로젝트 아래 파일과 견주고, `as_received`는 뿌리에서의 경로 꼴이어도 쓴 그대로다(상대 경로면 `문서가 열려 있지 않음`이고 Enter는 `쓸 수 없음(기록의 입력 경로가 절대 경로가 아님)`). 멤버가 없는 기록은 위 규칙 그대로다. 시험: `tests/results/fx_ui3.rs`의 `a_version_3_path_links_by_its_kind_and_a_version_2_path_by_the_rule_before`.

## 표시 순서와 시험

이력 행은 검증된 기록 머리에서 읽은 대상의 단계와 사건 원천을 각각 보이고, 행의 시작 시각에는 시계 `UTC`를 붙인다. 위치 `기록`은 상세와 이력 행의 툴팁에 표시한다. 읽지 못한 머리의 두 값은 `알 수 없음`이다. 새 실행이 기록 없이 끝나면 결과 창에 그 이유가 나타나고 이전 기록은 이력에서 다시 고를 수 있다. 이력은 모델이 준 차례로 보이고 고른 폴더가 읽히지 않으면 그 경로와 원인을 남긴다. `HH:MM UTC · 원천 · DUT` 오른쪽에는 판정 칩이 있다. `실패 1`(`1 failed`, 빨강), `통과 2`(`2 passed`, 초록), 받아들인 정지의 `정지 완료`(`Stopped`, 노랑)처럼 표시한다. 여러 판정이 있으면 오류·실패를 통과보다 먼저 보이고, 행 툴팁에는 판정별 수 전부, 전체 UTC, 종료 코드가 남는다. 테스트가 없는 온전한 기록은 `판정 없음`, 미완은 `기록 미완`, 읽지 못하면 `쓸 수 없음(원인)`이다. 기록 머리는 거부 단계나 실행 대상에서 읽은 단계, 원천, UTC 시작 시각을 담는다. 파일 준비·테스트·파일 정리와 검사 줄을 기록에서 읽고, 반복 행은 반복 변수와 회차를 함께 둔다. 실행 바이트가 있는 검사에는 그 원문을 쓴다. 첨부에는 지령의 원천과 사건 번호, 선언한 경로와 개수의 유무, 읽은 실제 줄마다의 바이트와 해석 결과를 표시한다.

목록과 줄 비교는 배경에서 준비한다. 한 파일의 같은 입력 다이제스트에 속한 줄은 동일한 비교 표를 쓴다. 찾는 도중의 결과와 한도 초과, 닫힌 문서, 바뀐 판을 구별한다. 키트 트리의 마지막 paint가 만든 가시 행의 글·세부·아이콘과 행 수를 프레임에 돌려준다.

**행의 복사(FR-UXB-13, FX-UI2d).** 이력과 기록의 두 트리는 키트의 트리라 Ctrl+C가 고른 행의 글(`<글> · <세부>`)을 복사한다. 이력 행의 글에는 실행 폴더의 경로가 있어 설명서의 내보내기 명령줄에 옮길 수 있다. 시험: `tests/results/fx_ui2d.rs`의 `ctrl_c_copies_the_chosen_history_row_with_its_folder_and_a_record_row`.

- `tests/surface`에서 서비스 셋(`runs`, `documents`, `navigator`)을 확인한다. 두 경고 낱말(`기록 미완`, `첨부가 기록과 맞지 않음`)과 `Warning` 아이콘, 단계 낱말은 `tests/results`가 그린 행에서 확인한다: `mod.rs`의 `recorded_evidence_channels_history_and_actual_stage_survive_presentation`(`기록 미완`, 단계 낱말), `hand_iterations_and_absent_judgements_remain_distinct_from_attachment_faults`(`첨부가 기록과 맞지 않음`), 그리고 `bb_fg.rs`와 `fx_ui2c.rs`(`기록 미완`). 낱말의 확인은 main `df6221c`가 `tests/surface`에서 옮겼다. `tests/results`는 손 기록의 증거와 끝 상태, 미완, 판정 없음과 이유 있는 판정, 행이 없는 정적·사전 점검 거부의 머리를 확인한다.
- 같은 한글 CRLF 줄, 위에 줄을 넣어 옮긴 줄, 지운 줄과 비교 한도를 각각 확인한다. 열린 경로의 별칭, 함께 열린 다른 문서, 늦은 답, 기록 교체, 닫기와 열기 실패를 번호 붙은 탐색 사건으로 구별한다.
- 10,000개 검사 행을 가진 기록에서도 한 화면이 만드는 행의 수는 100개 미만이다.

근거는 설계 10장 결과, UX 3·7절, EXE-9, SIM-6, UC-3.6, 계약 13의 줄 비교와 계약 36의 기록 읽기다. 화면 배치·간격·강조는 소유자 확인표에서 본다.

마지막 LF가 없는 기록은 모델의 파일 경로·줄 번호·원문 바이트를 가진 읽기 오류다. 결과 보기는 짧은 이유와 바이트 수를 표시하고 판정 행을 만들지 않는다. 첨부의 마지막 줄에 LF가 없으면 UTF-8 여부와 관계없이 행 번호와 바이트 수를 표시한다. 모델은 그 바이트를 그대로 유지한다. LF가 있는 손상 줄에는 원문과 실패 이유를 함께 표시한다. 완전한 줄로 끝났으나 tail 사건이 없는 실행만 접힌 결과의 `기록 미완`이 된다.

### 5단계 기록 걷기와 정리

끝난 기록의 위치는 각 보기에서 독립적으로 걷는다. 사건 번호, 실제 줄과 호출 프레임, 원천, 기록한 시계를 보인다. 줄 연결은 결과 행과 같은 무손실 비교를 사용한다. 미완 기록과 정상 끝 프레임의 표시는 구분한다. 이력에서 고른 실행의 삭제 확인에는 대상 폴더와 시작 UTC가 보이고 첫 초점은 취소다. 확인을 닫거나 선택이 달라지면 해당 확인 대상은 폐기한다. 모델의 삭제 완료 사건을 받은 보기는 지워진 폴더의 행과 위치를 닫는다.

#### FX-UI2d · 단추의 이유와 팔레트의 조작 (판정 96, FR-GAP-17, FX-UI1b 요청 1)

- **`RecordAction`.** 보기의 단추 일곱이다: `Remove`([선택한 기록 삭제]), `Continue`([계속]), `StepOver`, `StepIn`, `StepOut`, `End`([기록 끝으로]), `SourceLine`([원본 줄]). `RecordAction::ALL`이 이 차례다.
- **`ResultsView::action_reason(action) -> Option<UiPhrase>`.** 지금 쓸 수 없으면 그 이유의 두 언어 짝, 쓸 수 있으면 `None`이다. 단추와 팔레트가 같은 이유를 보인다.
  - 고른 기록이 없으면 모두 `고른 기록 없음` / `No record selected`.
  - 삭제: 확인을 짓거나 연 동안 `삭제 확인 중` / `Awaiting deletion confirmation`.
  - 걷기와 원본 줄: 기록에 걷기 위치가 없으면 `고른 기록 위치 없음`, 걸음을 배경에서 찾는 동안 `기록 위치를 찾는 중`.
  - 걷기 다섯: 기록 끝에 서 있으면 `기록 끝` / `End of record`.
  - 원본 줄: 그 위치에 원본 줄이 없으면 `고른 기록 위치에 원본 줄 없음`.
- **`ResultsView::perform(action, cx)`.** 단추를 누른 것과 같다. 쓸 수 없으면 아무것도 하지 않고 `ResultsViewError::Unavailable(이유)`다(`쓸 수 없음(이유)`).
- **단추.** 쓸 수 없는 단추는 `Button::unavailable(쓸 수 없음(이유))`로 꺼진 모양과 이유를 보인다. 누르면 그 알림이다. 전에는 이유 없이 `disabled`였다.
- 시험: `tests/results/fx_ui2d.rs`의 `the_palettes_record_actions_say_the_buttons_reasons_and_do_what_they_do`. 조립의 팔레트 명령은 `hbstudio.md`의 FX-UI2d 절이다.

#### FX-RES · 결과 흐름 (판정 97; FR-UXB-33·34·35, FR-GAP-10 (1))

`RecordAction`에 일곱을 더했다: `Start`([처음으로]), `StepBack`([한 걸음 뒤로]), `FailuresOnly`([실패만 보기], 켜고 끈다), `PreviousFailure`([이전 실패]), `NextFailure`([다음 실패]), `ExportJunit`([내보내기 → JUnit XML로 내보내기]), `ExportCsv`([내보내기 → CSV로 내보내기]). `RecordAction::ALL`은 FX-UI2d의 일곱 뒤에 이 차례다. 이유와 수행은 위 절과 같은 `action_reason`과 `perform`이다.

```rust
pub type PathGuard = Rc<dyn Fn(&App) -> bool>;          // 시스템 경로 창이 안전 상태로 키를 막는지(벤치 연결)
impl ResultsView { pub fn set_path_guard(&mut self, guard: PathGuard); }
// ResultsFrame: failures_only: bool, marked: Arc<[Arc<Path>]>, marks: Option<SharedString>
```

- **단추 줄.** 단추는 한 줄에 감겨 놓인다: 삭제, 실패만 보기, 이전·다음 실패, 내보내기 둘(FX-MEAS2부터 셋: 아래 하위 절), 기록 걷기의 여덟(처음으로, 한 걸음 뒤로, 계속, Step Over, Step In, Step Out, 기록 끝으로, 원본 줄). 그 아래에 기록 걷기의 위치 줄, 표시한 기록의 줄, 실패만 보기의 줄이 온다.
- **실패만 보기.** 실패는 판정이 `실패`, `판정 불가`, `오류`, `중단`인 결과 행(실행을 깨끗하지 않게 하는 판정, 설계 7장의 종료 코드 1과 2)과 원인 행(노드 오류, 가드 거부)이다. 켜면 기록 머리 행, 실패, 실패한 결과의 증거 행, 실행이 잘못된 사정의 행(거부와 그 진단·사전 점검, 정지, 무장 거부, `기록 미완`, 찢긴 마지막 줄)만 보인다. `실패만 보기 · 전체 <n>행 중 <k>행` / `Failures only · <k> of <n> rows`(Info)가 그 사실을 말한다. 행은 한 번 지은 그대로이고 보이는 행의 목록만 다르다: 행을 다시 짓지 않고, 식별이 같아서 고른 행은 보이면 고른 채 남는다. `ResultsFrame::failures_only`.
- **이전·다음 실패.** 기록 행의 고른 행 다음(이전)의 실패를 고르고 보이게 한다. 고른 행이 없으면 첫(마지막) 실패다. 돌아서 처음으로 가지 않는다. Enter는 결과 행처럼 그 행의 줄로 간다. 없으면 `쓸 수 없음(다음 실패 없음)`, `쓸 수 없음(이전 실패 없음)`, 실패가 없는 기록은 `쓸 수 없음(기록에 실패 없음)`이다. 기록의 행을 짓는 동안은 `쓸 수 없음(찾는 중)`이다.
- **기록 걷기의 처음으로와 한 걸음 뒤로(판정 97 5, 참고서 20.3절의 `StepBack`).** 기록을 읽는 것이라 엔진과 장비에 아무것도 보내지 않는다. 한 걸음 뒤로는 기록 처음부터 Step In이 서는 자리들 가운데 지금 위치 바로 앞의 자리다(`RecordedWalk::step_back`, 계약 36의 FX-RES 절). 그래서 Step In 뒤의 한 걸음 뒤로는 같은 자리이고 위치의 글(프레임, 시각, 시계)도 같다. 처음으로는 첫 자리다. 처음에 서 있으면 둘은 `쓸 수 없음(기록 처음)` / `Unavailable (start of record)`이다. 기록 끝에서도 둘은 켜져 있다. 단추 이름은 `처음으로` / `Go to start`, `한 걸음 뒤로` / `Step Back`이다.
- **내보내기(판정 97 2, OD-7.1을 넓힘).** 명령줄 `hbs export`는 그대로이고 결과 화면의 진입점을 더했다.
  - 바이트는 고른 기록의 `RunResults::export`다: `hbs_record::export`가 그 기록의 머리·접기와 읽을 때 확인한 입력 사본으로 짓는다. `hbs export <그 폴더>`와 같은 바이트이고(내보내기 판 2) 화면 언어와 상관없다. `hbs.exe`를 띄우지 않는다.
  - 파일은 사람이 시스템 경로 창(`prompt_for_new_path`)에서 고른다. 창은 기록의 프로젝트(`RunResults::project_root`)를, 없으면 실행 폴더들의 폴더를 보이고 이름 `<실행 폴더 이름>.xml` / `.csv`를 제안한다. 고르지 않고 닫으면 아무 일도 없다.
  - 벤치가 연결된 동안(조립이 준 `PathGuard`)은 창을 열기 전에 조립의 경로 창과 같은 경고(`시스템 경로 창` / `System path dialog`, 안전 상태로 키를 쓸 수 없다)를 묻는다. [경로 창 열기]에서만 연다.
  - 쓰기는 모델이 배경에서 한다(`Runs::export_record`, 저장소의 `write_export`). 고른 자리에 파일이 있으면 쓰지 않고 `파일 바꾸기` / `Replace file` 물음(`이 경로에 이미 파일이 있다. 내보낸 내용으로 바꿀까요?`, 세부는 경로, 첫 초점과 Escape는 취소)을 연다. [바꾸기]면 물을 때 본 그 파일만 바꾼다. 그 사이 바뀌었으면 다시 묻는다.
  - 실행 폴더 안의 자리는 거절한다: 그 폴더는 저장소의 것이고, 다른 파일이 있으면 그 실행 기록을 지울 수 없다.
  - 끝나면 `내보냄 · <JUnit XML|CSV> · <경로>` / `Exported · …`(Info)다. 끝나지 않은 기록(꾸러미 BB-FG, BB-X-2의 화면 몫)은 그 뒤에 기록의 행이 보이는 글이 붙고 Warning 아이콘이다: 꼬리 없는 기록은 ` · 기록 미완` / ` · Incomplete record`, 마지막 줄이 찢긴 기록은 그다음 그 줄의 행 ` · 찢긴 마지막 줄 · <경로> · <n>행 · <바이트 수>바이트 · <바이트>`(FX-UI2c 절의 꼴)다. 내보낸 바이트는 같다: 줄 단위 CSV는 판정·측정 줄만 실어 끝난 기록과 바이트가 같으므로 화면이 그 사실을 말한다. 새 상태 낱말은 없다(`기록 미완`은 ux 3절의 낱말). 시험: `tests/results/bb_fg.rs`의 `the_export_of_a_record_that_did_not_end_says_so`(손 기록 `rails`의 꼬리 없는 판과 꼬리가 7바이트에서 찢긴 판, 세 형식, 두 언어. 줄 단위 CSV는 손 기준 `LINES_RAILS` 그대로). 실패는 알림이다: `내보내기 실패 · <경로> · <단계> · <시스템의 글>`(단계는 `있던 파일 읽기`, `임시 파일 쓰기`, `파일을 제자리에 두기`, 남은 임시 파일이 있으면 그 경로), `내보내기 실패 · <경로> · 실행 기록 폴더 <폴더> 안`, `내보내기 실패 · 입력 <다이제스트> · <이유>`, 경로 창의 실패.
  - 내보내는 동안(경고, 경로 창, 쓰기, 바꾸기 물음) 두 내보내기는 `쓸 수 없음(기록을 내보내는 중)`이다. 내보내는 기록과 폴더는 요청한 때의 것이다. 그 사이 다른 기록을 골라도 바뀌지 않는다.
- **여러 기록 지우기(판정 97 4).** 이력 트리는 표시를 허용한다(키트 트리의 `allow_marks`, `hbs_ui.md` 46.18의 FX-RES): Ctrl과 누르기나 Ctrl+Space로 한 행씩, Shift와 누르기나 목록의 키로 범위를 표시한다. 표시는 고르기가 아니어서 기록을 열지 않는다. 그냥 누르거나 키로 고르면 그 기록을 열고 표시를 지운다.
  - 표시가 있으면 `고른 기록 <n>개 · <합계>바이트` / `<n> records marked · <total> bytes`(1이면 `1 record`, `1 byte`. 크기의 꼴은 `ux.md` 13.2, 꾸러미 UXR-L2)(Info)가 보인다. 이력이 읽은 크기다. 크기를 모르는 기록이 있으면 합계에 넣지 않고 `고른 기록 <n>개 · 알 수 있는 크기 <합계>바이트 · 크기 알 수 없음 <k>개`다. 결과 보기가 연 기록이 표시에 있으면 ` · 결과 보기가 연 기록도 지우고 닫음` / ` · The record open in the results view is deleted and closed too`가 붙는다(FX-UI2e, 아래 FX-UI2e 절. 전에는 ` · 결과 보기가 연 기록은 지우지 않음`이었다).
  - 삭제 단추는 `고른 기록 <n>개 삭제` / `Delete <n> marked records`가 되고, `RecordAction::Remove`는 표시한 기록을 지운다. 표시가 없으면 지금처럼 연 기록 하나다(위 5단계 절).
  - 빠지는 기록과 그 이유: 모델이 거절한 기록(진행 중인 실행 기록, 실행 기록으로 나열되지 않은 폴더, 이력에 없거나 바뀐 기록, 검사하지 못한 기록. `Runs::select_removals`), 크기를 읽지 못한 기록. 결과 보기가 연 기록은 빠지지 않는다(FX-UI2e. 전에는 `결과 보기가 연 기록` / `Open in the results view`로 빠졌다).
  - 확인은 한 번이다: `실행 기록 삭제` / `Delete run records`, `실행 기록 <n>개와 그 첨부를 삭제할까요?`, 세부 `선택 당시 <합계>바이트[ · 결과 보기가 연 기록도 지우고 닫음] · 빠짐 <k>개: <폴더>: <이유>; …`(앞의 8개를 적고 나머지는 `외 <n>건`). 크기는 저장소가 다시 검사한 값이다. 첫 초점과 Escape는 취소다. 지울 수 있는 기록이 없으면 확인 없이 `쓸 수 없음(지울 수 있는 기록 없음) · <폴더>: <이유>; …` 알림이다.
  - 답(`RunsEvent::RemovalsFinished`): 모두 지웠으면 `기록 <n>개 삭제함`(Info), 하나라도 못 지웠으면 `기록 <n>개 삭제함 · <m>개 삭제하지 못함: <폴더>: <이유>; …` 알림이다. 결과 보기가 연 기록을 지웠으면 그 기록을 닫고(한 기록 삭제와 같다) ` · 결과 보기가 연 기록을 닫음` / ` · The record open in the results view was closed`가 `삭제함` 뒤에 붙는다. 지우는 것은 실행 폴더뿐이다(저장소의 정리).
- **물음.** `RemovalPrompt`는 이 보기의 물음이다: 기록 하나와 여럿의 삭제 확인, 내보내기의 경로 창 경고와 바꾸기. 식별은 `hbstudio.remove-record.<n>`, `hbstudio.remove-records.<n>`, `hbstudio.export-record.path.<n>`, `hbstudio.export-record.replace.<n>`이고, 답은 모두 `removal_answer(id, choice)`가 받는다. 조립의 길은 그대로다.
- 시험: `tests/results/fx_res.rs`. 기록은 판 1(`fixtures/s1/runs`의 `fail_current`, `pass`, `no_verdict`, `fixtures/s2/runs/s3_cycle`)과 판 2(`hbs_runs::fixtures`의 `STOPPED_RECORD`, `SECOND_STOP_RECORD`, `FIRST_STOP_RECORD`)의 손 기록을 실행 폴더에 두고 연다. 내보낸 바이트의 기대는 손 기준 `fixtures/s7/stop/first-stop.csv`·`.xml`과 `fixtures/s7/export/no-verdict.csv`·`.xml`이다. 단추가 늘어 시험 창을 1000×720으로 키웠다(800×600에서는 FX-UI2d 시험이 읽는 아래 행이 조작 줄에 밀렸다).

##### FX-MEAS2 · 줄 단위 CSV로 내보내기 (판정 99의 GEN-R-17 화면 몫, 판정 97의 진입점)

`RecordAction`에 `ExportLines`([줄 단위 CSV로 내보내기] / [Export line CSV])를 더했다. `RecordAction::ALL`은 `ExportCsv` 뒤에 이것이다(열다섯).

- **단추.** 단추 줄의 [내보내기 → CSV로 내보내기] 바로 뒤다. 이유와 수행은 다른 두 내보내기와 같다: 기록을 고르지 않았으면 `쓸 수 없음(고른 기록 없음)`, 내보내는 동안 세 내보내기 모두 `쓸 수 없음(기록을 내보내는 중)`이다.
- **바이트(판단 1).** 고른 기록의 `RunResults::export(ExportKind::Lines)`다: `hbs_record::export_report`가 그 기록을 읽을 때 모은 판정 줄·측정 줄과 확인한 입력 사본으로 짓는다(계약 36의 FX-MEAS2 절). 같은 기록의 `hbs export --format csv-lines`와 같은 바이트이고 화면 언어와 상관없다.
- **파일.** 위 내보내기의 규칙 그대로다: 시스템 경로 창(기록의 프로젝트, 없으면 실행 폴더들의 폴더), 벤치 연결 중의 경고, 있는 파일은 `파일 바꾸기` 물음 뒤에만 바꾸고, 실행 기록 폴더 안은 거절한다. 창이 제안하는 이름은 `<실행 폴더 이름>-lines.csv`다: 같은 기록의 `.csv` 곁이고 그 자리를 덮지 않는다.
- **글.** 끝나면 `내보냄 · 줄 단위 CSV · <경로>` / `Exported · line CSV · <경로>`(Info)다. 끝나지 않은 기록은 위 내보내기처럼 ` · 기록 미완`(찢긴 줄이면 그 행)이 붙고 Warning이다(꾸러미 BB-FG, BB-X-2). 형식 이름 `줄 단위 CSV` / `line CSV`만 언어를 따른다(`JUnit XML`, `CSV`는 두 언어에서 같다). 실패의 글은 다른 내보내기와 같고, 읽지 않고 지은 기록이면 `내보내기 실패 · 기록의 줄을 읽지 않음`이다.
- **판 2의 팩 파일 근거(FX-MEAS 요청 6).** 결정한 줄이 팩의 그룹 파일에 있는 실패한 테스트의 기록도 [내보내기 → JUnit XML로 내보내기]·[내보내기 → CSV로 내보내기]가 쓴다. 그 행의 `expected`가 비어 있다(`hbs_record.md` 「실패의 근거」).
- 시험: `tests/results/fx_meas2.rs`(판 3 `rails`의 줄 단위 CSV가 손 기준 `LINES_RAILS`와 같다, 두 언어의 창, 단추와 그 이유, 고른 자리, 알림의 글. `group_fail`의 CSV가 손 기준 `GROUP_FAIL_CSV`와 같다). 제안 이름과 형식 이름은 `src/view/export.rs`의 단위 시험이다: 창 없는 플랫폼은 시험에 제안 이름을 보이지 않는다.

### 화면 언어 (S7-LANG3)

`ResultsViewError`에는 한국어만 내던 `Display`가 없다. 보기의 알림(기록 걷기, 원본 줄로 가기)은 `text_in(화면 언어)`이고 `Unavailable(이유)`는 선언된 짝 `쓸 수 없음(이유)`로 보인다. `Unavailable`의 이유, `ResultsEvent::Notice`, `show_unavailable(이유)`는 두 언어의 짝(`LocalizedText`)이다. 보기는 메시지 줄을 짝으로 지니고 그 순간의 화면 언어로 그리며, 언어가 바뀌어도 메시지 줄은 남아 새 언어로 보인다. 기록 하나의 삭제 확인도 두 언어의 물음(`ModalSpec::bilingual`)이다(UXR-L2, 검토 I9).

### FX-UI2 · 실행의 문맥과 원인 (판정 96)

- **실행의 문맥(FR-UXB-9).** 연 기록의 머리 줄 아래에 기록 머리의 문맥이 한 줄씩 온다: `DUT 프로필 · <이름> · <경로>`, 테스트 파일마다 `테스트 파일 · <경로>`, `선택 · 모든 테스트` 또는 `선택 · 테스트 <…> · 태그 <…>`, `플래그 · 없음` 또는 `플래그 · <…>`(`디버그 실행`, `수동 개입`, `개발 중인 팩`, 모르는 철자는 `이 버전이 모르는 값 <철자>`), 팩마다 `팩 · <id> <판> · <상태>`(ux 3절의 팩 상태 낱말). 허용되지 않은 채 쓰인 상태(`허용 안 됨`, `허용 뒤 바뀜`, `개발 중`, `제품 자리(미검증)`, 모르는 상태)는 Warning 아이콘이고, 허용된 상태(`제품 자리(확인됨)`, `명시 허용`)는 Info다. 읽지 않은 팩 자리는 `팩 자리 · <자리> · 읽지 않음`이다.
- **이력 행의 문맥.** 이력 행의 세부는 `DUT <이름> · <테스트 파일 이름>… · <선택>`이고, 플래그가 있으면 그것, 허용되지 않은 채 쓰인 팩마다 `팩 <id> · <상태>`가 뒤에 붙는다. 머리를 읽지 못한 행에는 세부가 없다(모르는 것을 짓지 않는다).
- **원인(FR-GAP-7).** 기록의 노드 오류와 가드가 거부한 호출(`RunResults::problems`, 계약 36)은 Error 아이콘의 행이다: `노드 오류 · <n>줄 · <단계> · <원인 종류> · <원인 글> · 기록 · 사건 <n> · <원천>`(값이 있으면 `· 값 <값>`), `가드 거부 · <n>줄 · <역할>.<동사> · <규칙> · 기록 · 사건 <n> · <원천>`. 한계 거부의 규칙은 `최대 초과 · <한계> · <값> > <경계> · <출처>`, `정격 하한 미만 · <한계> · <값> < <하한> · <출처>`(ux 3절 고정 문구; 기록이 하한과 견준 값이 있는 자리), `음수 값 · …`, `한계와 견줄 수 없음 · …`이다. 그 밖의 거부는 기록 철자와 그 사실이다.
- 시험은 `tests/results/fx_ui2.rs`에 있다.

#### FX-UI2d · 정지한 실행의 결과 (판정 96, 판단 D-1의 화면 몫, FX-STOP 요청 3)

기록 판 2(`hbs_record.md`의 "기록 판 2" 절)의 정지 사실을 보인다. 낱말은 `hbs run`의 결과 줄과 같다(`hbs_cli.md` 7.5). 두 언어의 짝은 `hbs_runs`의 `stop_text_in`, `not_run_text_in`, `aborted_by_stop_in`, `not_run_verdict_in`이다(계약 36의 FX-UI2d 절).

- **끊긴 테스트.** `TestResult::stopped`가 있는 `중단` 테스트의 행은 `<단계> · 중단(정지) · <제목>` 또는 `중단(두 번째 정지)`다. 영어는 `Aborted (Stop)`, `Aborted (Second stop)`다. `ResultRowRecord::word`도 그 글이고 `verdict`는 `Aborted` 그대로다.
- **돌지 않은 테스트.** `RunResult::not_run`마다 `<단계> · 미평가(정지) · <제목>` 행이다(영어 `Not evaluated (Stop)`, Info 아이콘). 정지 밖의 끝(FX-ENG4)은 그 끝의 낱말이다: `미평가(포트 상실)` 따위(아래 FX-UI2e 절).
  - 그 파일의 들어간 테스트 뒤, 파일 정리 앞에 온다.
  - `ShownRecord::unrun`(`UnrunRowRecord`: 테스트 줄, 제목, 이유, 낱말, 파일, 연결 상태)이다.
  - 세부는 결과 행처럼 `<파일> · <n>줄 · <연결 상태>`다.
  - Enter(`ResultsView::go_to_unrun`)는 결과 행처럼 그 `test` 줄을 `request_line`에 넘긴다.
  - 판정을 짓지 않는다: 그 테스트는 들어가지 않았다.
- **정지 줄.** `RunResult::stops`마다 원인 행 다음에 Warning 아이콘의 행이다: `정지 · <파일> · <n>줄 · 기록 · <시각> · <시계>`, 위치가 없으면 `두 번째 정지 · 위치 없음 · 기록 · …`. 영어는 `Stop · <file> · line <n> · Record · …`, `Second stop · No position · …`다.
- **노드 오류.** 정지한 기록에서도 원인 행(FX-UI2·FX-UI2b, `RunResults::problems`)이 노드 오류를 보인다: `노드 오류 · <n>줄 · <단계> · <원인> · 기록 · 사건 <n> · <원천>`. `RunResult::node_errors`와 같은 줄이다.
- 시험: `tests/results/fx_ui2d.rs`. 기록은 `hbs_runs::fixtures`의 손 기록 `STOPPED_RECORD`, `SECOND_STOP_RECORD`이고 디스크에서 연다.

#### FX-UI2e · 모든 끝, `let`의 원천, 사전 점검 거부, 연 기록의 삭제 (판정 96; FX-UI2d 요청 1·2, FX-ENG4 요청 3, FX-RES 요청 2·3, FX-DOC1 6e)

- **낱말 표 하나(FX-RES 요청 2).** 행의 판정과 이유, 끝의 낱말, `let`의 원천, 사전 점검 거부의 낱말은 `hbs_runs`의 표에서 온다(계약 36의 FX-UI2e 절). 실행 패널(계약 58)도 같은 함수를 쓴다. 이 보기의 `words.rs`에 있던 판정·이유 표(`verdict_reason`)는 지웠다. 보기가 정하는 것은 아이콘뿐이다(통과 Success, 실패·오류 Error, 판정 불가·중단 Warning, 미평가·건너뜀·판정 없음 Info, 전과 같다).
- **모든 끝(FX-UI2d 요청 2, FX-ENG4 요청 3).** 돌지 않은 테스트의 행은 `<단계> · 미평가(<끝>) · <제목>`이다. 끝의 낱말은 `hbs_cli.md` 7.6절의 표다: `정지`, `안전 상태로`, `제어 상실`, `포트 상실`, `유휴 한계 만료`, `일시 정지 한계 만료`, `안전 계획 저장 안 됨`, `절전`, `신원 불일치`, `실행 오류`(영어 `Not evaluated (Make safe)` 따위). 전에는 정지 밖의 끝이 `미평가(이 버전이 모르는 값 <철자>)`였다. 이 판이 모르는 철자는 지금도 그 꼴이다.
- **정지가 끊은 판정 줄(FX-UI2d 요청 1).** `not_evaluated(stopped)`인 판정 줄의 행은 `<단계> · 미평가(정지) · <줄>`이다(영어 `Not evaluated (Stop)`).
- **`let` 행(FR-FNA-25, 판단 2).** 기록의 `let` 줄(`RunResults::lets`)마다 Info 아이콘의 행이다: `let <이름> · <원천> · 값 <값> · 출처 <출처> · 기록 · 사건 <n> · <원천 라벨>`, 증거 구간이 있으면 ` · 측정 · <구간> · <시계>`가 붙는다. 영어는 `let <name> · <source> · Value <value> · Origin <origin> · Record · event <n> · <source label>[ · Measurement · <span> · <clock>]`(위치 낱말은 ux 3절의 `측정` / `Measurement`)이다.
  - `<원천>`은 `읽기 main.voltage`, `코드 명령 demo.spin_sample@1 · 출력 speed`, `이름 복사 $s`다(`hbs_runs::let_source_text_in`).
  - 출처가 없는 복사(반복 변수의 값)는 `출처 없음` / `No origin`이다. 출처를 짓지 않는다.
  - 행은 그 줄이 선 테스트의 판정 줄 행들 뒤(테스트의 준비 실패 같은 표지 앞)에 온다. 파일 준비·정리의 `let`은 그 파일 정리 행 뒤에 온다. 어디에도 들지 않는 `let`(접기가 받는 기록에는 없다)은 끝에 온다. 지우지 않는다.
  - 행의 세부는 `<파일> · <n>줄`이다(연결 상태와 Enter는 없다).
- **기록 걷기의 `let`(판단 2).** 걷기가 `let` 줄에 서 있으면 위치 줄 끝에 그 행의 글이 붙는다: `기록 · <원천> · 사건 <n> · <시각> · <시계> 시계 · <프레임> · let <이름> · <원천> · 값 …`. 줄은 기록의 `let_line(사건 번호)`로 찾는다. `ResultsFrame::position_words`가 위치 줄의 글이다(새 칸. 전에는 보기 안에만 있었다).
- **사전 점검 거부(FX-DOC1 6e, 판단 4).** 거부 행은 `<단계> · <고정 어휘> · <철자> · <대상>`이다: `사전 점검 · 시뮬레이션할 수 없음 · cannot-simulate · main`, `사전 점검 · DUT 모델 없음 · dut-model-missing · board_a`, `사전 점검 · 허용 안 됨 · driver-not-enabled · <역할>`. 고정 어휘에 대응이 없는 철자는 FX-UI2e 때 `사전 점검 · 이 버전이 모르는 값 image-missing · app`이었고, FX-UI3부터 이 판이 아는 철자는 철자만이다: `사전 점검 · image-missing · app`(아래 FX-UI3 절). 전에는 철자만 보였다(`사전 점검 · cannot-simulate · main`).
- **여러 기록 지우기의 연 기록(FX-RES 요청 3, 판단 3).** 결과 보기가 연 기록도 표시되면 함께 지운다. 표시 줄과 확인 세부가 `결과 보기가 연 기록도 지우고 닫음`을 말한다. 지웠으면 보기는 그 기록을 닫는다(행, 걷기, 줄 요청을 버리고 고른 기록이 없다). 한 기록 삭제와 같다. 답은 `기록 <n>개 삭제함 · 결과 보기가 연 기록을 닫음`이다. 위 FX-RES 절의 「여러 기록 지우기」를 이 판단대로 고쳤다.
- 시험: `tests/results/fx_ui2e.rs`(손 기록 `ENDS_RECORD`, `PORT_LOST_RECORD`, `PREFLIGHT_REFUSED_RECORD`, `STOPPED_RECORD`, `SECOND_STOP_RECORD`를 실행 폴더에서 연다. 두 언어), `tests/results/words.rs`의 `the_rows_verdict_words_are_the_one_tables`, 바꾼 `tests/results/fx_res.rs`의 `marked_records_are_deleted_after_one_confirmation_that_counts_them`.

#### FX-UI3 · 끝이 끊은 테스트와 끝의 줄, 증거의 위치 낱말, 실패 단추의 영어, 아는 철자 (판정 96; FX-END 요청 2, FX-ENG5 요청 2, FX-UI2e 요청 2·3, FX-CLI5 요청 4)

- **끝이 끊은 테스트.** `TestResult::cut_by`가 있는 `중단` 테스트의 행은 `<단계> · 중단(<끝>) · <제목>`이다(`hbs_runs::aborted_by_end_in`, 계약 36의 FX-UI3 절): `중단(안전 상태로)` / `Aborted (Make safe)`. 사람의 정지는 지금처럼 `중단(정지)`다. 전에는 줄이 따로 없는 끝이 끊은 테스트가 `중단`뿐이었다.
- **끝의 줄.** `RunResult::ends`(기록 판 3의 `run_end`)마다 원인 행 다음, 정지 줄 뒤에 Warning 아이콘의 행이다. 정지 줄과 같은 꼴이다: `<끝> · <파일> · <n>줄 · 기록 · <시각> · <시계>`, 위치가 없으면 `<끝> · 위치 없음 · 기록 · …`. 영어는 `Make safe · <file> · line <n> · Record · …`다. 첫 끝과 그 뒤의 끝(FX-ENG5) 모두다. `hbs run`의 결과 줄 2e와 같은 사실이다(`hbs_cli.md` 7.7).
- **증거의 위치 낱말(FX-UI2e 요청 2).** 판정 증거 행의 증거 구간은 ux 3절 위치 축의 고정 어휘다: `측정 · <구간> · <시계>` / `Measurement · <span> · <clock>`. 전에는 영어가 `Measured`였다. `let` 행과 같은 낱말이다.
- **[이전 실패]·[다음 실패]의 영어(FX-UI2e 요청 3).** 단추의 영어는 `Previous failure row` / `Next failure row`다(한국어는 그대로). 판정 이유 `앞의 실패`의 영어 `Previous failure`(`hbs_cli.md` 7.2)와 다른 글이다. 팔레트 제목은 `hbstudio.md`의 FX-RES 표다.
- **아는 철자(FX-CLI5 요청 4).** 이 판이 쓰는 사전 점검 거부의 철자에 고정 어휘가 없으면 행은 철자만이다: `사전 점검 · image-missing · app`. `이 버전이 모르는 값 <철자>`는 이 판이 모르는 철자뿐이다.
- **하지 않은 것.** 끝이 끊은 판정 줄의 `미평가(<끝>)`는 그 철자를 더하는 FX-ENG5가 이 꾸러미의 기점에 없어 하지 않았다. 끝의 줄은 그 뒤의 끝도 보인다(뒤의 끝은 기점의 접기가 받는 손 기록으로 시험한다).
- **그 뒤에 한 것(FX-CLEAN, 판정 「FX-UI3의 요청에 대한 판정」 1).** 끝이 끊은 판정 줄의 행은 `<단계> · 미평가(<끝>) · <n>줄`이다. 낱말은 `hbs_runs::verdict_text_in`의 끝 낱말(`hbs_cli.md` 7.8)이다: `미평가(안전 상태로)` / `Not evaluated (Make safe)`. 사람의 정지가 먼저 끊은 줄은 뒤에 "안전 상태로"가 와도 `미평가(정지)`이고, 두 끝 모두 끝의 줄이 있다. 행에 `이 버전이 모르는 값`이 남지 않는다. 시험: `tests/results/fx_clean.rs`(FX-ENG5의 손 기준 `fixtures/s7/ends/cut-lines.run.jsonl`, `stop-then-make-safe.run.jsonl`을 실행 폴더에서 연다. 두 언어).
- 시험: `tests/results/fx_ui3.rs`(FX-END의 손 기준 `fixtures/s7/ends/make-safe.run.jsonl`과 손 기록 `LATER_END_RECORD`를 실행 폴더에서 연다. 두 언어. 기록 판 3과 판 2의 경로. 실패 단추의 두 언어), `src/record.rs`의 단위 시험 `the_evidence_position_is_the_fixed_word_measurement`, 바꾼 `tests/results/fx_ui2e.rs`의 `a_preflight_refusal_shows_the_fixed_words_and_the_spelling`.

#### FX-ASK2 · 사람의 답과 그 출처 (ADR 0043, GEN-R-21)

- **판정의 낱말.** 사람의 줄에 답이 없는 판정은 ux 3절의 고정 문구다(`hbs_runs::verdict_text_in`): `판정 불가(운영자 없음)` / `Indeterminate (No operator)`, `판정 불가(운영자 응답 시간 넘김)` / `Indeterminate (Operator did not answer in time)`, `미평가(운영자 없음)`, `미평가(운영자 응답 시간 넘김)`. 전에는 `이 버전이 모르는 값 no_operator`였다.
- **출처.** 모드 `ask`의 판정 줄은 값과 출처가 없다(기록 판 4). 그 증거 행은 바로 앞 `ask` 줄의 답(`RecordedVerdict::answer`)을 값으로, 출처를 `사람의 답` / `Operator answer`로 보인다: `사건 7 · 시뮬레이션 · 값 예 · 출처 사람의 답`. 답의 낱말은 `hbs_runs::person_answer_text_in`이다(`예`, `아니오`, `확인`, `운영자 없음`, `운영자 응답 시간 넘김`). 장비의 출처를 짓지 않는다.
- 시험: `tests/results/fx_ask2.rs`(손 기록 `fixtures/s9/operator/answered.run.jsonl`을 실행 폴더에서 연다. 가린 머리 멤버는 실행이 쓰는 꼴로 쓴다. 두 언어).

### FX-UI2b · 이유의 낱말, 행의 파일, 시각, 원인 행에서 줄로 (판정 96)

- **판정 이유(FR-UXB-11).** 판정 불가·미평가·건너뜀의 이유는 화면 언어의 낱말이다. `hbs run`의 결과 줄과 같은 글이다(`hbs_cli.md` 7.2): 예를 들어 `판정 불가(창 안에서 일시 정지)`, `미평가(앞의 실패)`, `건너뜀(해당 없음)`. 영어 꼴은 괄호 앞에 빈칸이 있다(`Indeterminate (Paused within window)`, ux 3절의 판정 축). 이 판이 낱말을 모르는 이유는 `이 버전이 모르는 값 <철자>`다. 기록과 내보내기의 철자는 그대로다(설계 7장). FX-UI2e부터 그 낱말은 `hbs_runs::verdict_text_in`의 것이다(위 FX-UI2e 절).
- **행의 파일(FR-UXB-26).** 결과 행과 원인 행의 세부는 `<파일> · <n>줄 · <연결 상태>`다. 파일은 기록 머리의 입력에서 다이제스트로 찾은 이름(`ResultRowRecord::file`, `CauseRowRecord::file`)이고, 기록이 정하지 못하면 `파일 알 수 없음`이다.
- **시각(FR-UXB-26).** 증거의 창·측정 구간·가장 긴 간격·유지·장벽, 수동 조작 기록의 시각, 무장 거부의 시각, 기록 걷기의 시각은 `time_text`의 글이다(계약 36). 구간의 두 끝은 늦은 끝의 단위 하나로 쓴다: `기록 · 창 0.2..1 s · 가상`. 모르는 시작은 `알 수 없음`이다.
- **원인 행에서 줄로(FR-GAP-7의 남은 몫).** 노드 오류와 가드 거부 행은 `ShownRecord::causes`(`CauseRowRecord`: 줄, 글, 파일, 연결 상태)다. 결과 행과 같은 줄 비교로 연결 상태를 얻고, 그 행에서 Enter(`ResultsView::go_to_cause`)는 결과 행과 같이 Navigator의 `request_line`에 그 줄을 넘긴다.
- 시험: `tests/results/fx_ui2b.rs`, `src/words.rs`의 시험(`tests/results/words.rs`).

### FX-UI2c · 찢긴 기록과 실행 아닌 폴더 (판정 96, 판단 D-11·D-12)

- **찢긴 마지막 줄(D-11).** 마지막 줄이 찢긴 기록(계약 36의 `RunResults::torn_line`)을 열면 온전한 줄까지의 결과 행이 보이고, `기록 미완` 행 다음에 Warning 아이콘의 `찢긴 마지막 줄 · <경로> · <n>행 · <바이트 수>바이트 · <바이트>` / `Torn last line · <path> · line <n> · <count> bytes · <bytes>` 행이 온다. 같은 글이 `ShownRecord::notices`에도 있다. 바이트는 앞의 `TORN_SHOWN_BYTES`(96)바이트까지만 보인다. UTF-8이면 글로(제어 문자는 `\u{…}`), 아니면 16진으로 쓴다. 더 길면 `처음 96바이트 · …` / `first 96 bytes · …`다. 이력의 칩은 `기록 미완`이고, 행 툴팁에는 `기록 미완 · 종료 코드 <n>`이 남는다.
- **실행 아닌 폴더(D-12).** 이력에서 시작이 없는 항목(계약 36: 기록 폴더 안의 이름 꼴이 틀린 폴더)은 한 행이다: `기록 · 쓸 수 없음(<폴더>: 실행 기록 이름 오류 · <이름>)` / `Record · Unavailable (<folder>: Invalid run record name · <name>)`, Warning 아이콘. 시작·단계·원천·크기를 짓지 않는다. 나머지 실행 행은 그대로 보인다. 그 행을 고르면 그 이유를 알리고, 지우기는 모델이 그 이유로 거절한다.
- 시험: `tests/results/fx_ui2c.rs`.

## AI 조작: 시작한 쪽 (계약 59, ADR 0045)

- **행.** 기록 머리에 `started_by`가 있으면(계약 36의 `RunResults`와 `RunEntry`가 지닌 `StartedByRecord`, `hbs_runs.md`의 「AI 조작: 시작한 쪽」) 결과 보기의 머리 행들 뒤에 `시작 · AI 에이전트 · <이름> · <승인>` / `Started · AI agent · <name> · <approval>`(ux 3절의 「AI 조작의 낱말」)의 행을 Info 아이콘으로 보인다. `<이름>`은 `Claude`, `Codex`, `Copilot`, `<승인>`은 `허용됨`, `늘 허용(이 대화)`, `승인 없이 진행`이다. 승인 없이 진행이면 그 행의 아이콘은 Warning이다 [출발점]. 이력 행에는 같은 글을 세부의 끝에 글로만 붙인다: 이력 행의 아이콘은 하나(그 기록의 상태)이고 시작한 쪽은 그것을 바꾸지 않는다(판정 AIC-R의 남은 것 3, 아래 「구현」).
- **없음.** 멤버가 없는 기록에는 이 행이 없다. AI 조작이 시작하지 않은 실행이다(계약 59의 8절). `시작 · 사람`이나 `시작 · 명령줄`로 짓지 않는다.
- **모르는 철자.** `Unrecognized(원문)`은 `시작 · 이 버전이 모르는 값 <원문>`이다(FB-2).
- 내보내기의 바이트는 그대로다(JUnit, CSV, 줄 단위 CSV에 시작한 쪽은 없다).
- **내보내기 판단의 나눔.** AI의 `export_record`는 `id`로 기록을 고른다(계약 59의 3.2절). 내보내기의 가용성(`action_reason`의 `ExportJunit`, `ExportCsv`, `ExportLines` 갈래)은 지금 고른 기록에 묶인 `ResultsView`의 메서드다. 이유는 둘이다: 기록이 없으면 `고른 기록 없음` / `No record selected`, 이 보기의 내보내기가 진행 중이면 `기록을 내보내는 중` / `Exporting a record`. `기록 미완`은 이유가 아니다: 끝나지 않은 기록은 거부하지 않고 내보내며 그 사실을 끝의 알림에 붙인다(꾸러미 BB-FG, 판정 AIC-R의 요청 R1). 그 판단을 기록 하나를 받는 함수로 나눠 `action_reason`과 조립의 조작이 함께 부른다(둘째 판단을 짓지 않는다).
- **구현(구현 꾸러미 AIC-R).**
  - 결과 보기의 행은 기록 머리의 문맥 행들(`DUT 프로필`, 테스트 파일, 선택, 플래그, 팩) 바로 뒤, 그 마지막이다. 문맥 행처럼 「실패만 보기」에서는 숨는다. 이력 행은 세부(`DUT <이름> · …`)의 끝에 ` · 시작 · AI 에이전트 · <이름> · <승인>`이 붙는다(이력 행의 아이콘은 그 기록의 상태 그대로다). 머리를 읽지 못한 행에는 세부가 없다(지금처럼).
  - 낱말은 `hbs_schema`의 `StatusWord`다: `StartedByAnAiAgent`, 승인 축의 `Allowed`, `AlwaysAllowedInThisConversation`, `ProceededWithoutApproval`, 모르는 철자의 `ValueUnknownToThisVersion`. 모르는 철자의 행 머리(`시작` / `Started`)는 `StartedByAnAiAgent`의 첫 낱말이고, 그 행의 아이콘은 Info다. 뒤에 바뀜: 그 글은 이 보기가 짓지 않고 `hbs_record`의 `StartedByRecord::text_in`이 짓는다. 실행 패널의 행과 `hbs export`의 알림 줄도 같은 함수다(`hbs_record.md`의 「시작한 쪽」, 꾸러미 FU-GB, main `af19d08`). 이 보기의 몫은 아이콘(`StartedByRecord::warns`면 Warning)뿐이고 글과 아이콘의 바이트는 그대로다.
  - 나눈 판단은 `ResultsView::export_reason(record: Option<&RunResults>) -> Option<UiPhrase>`다. `action_reason`의 세 내보내기 갈래가 고른 기록으로 그것을 부른다. 이유는 단추의 것 그대로다: 기록이 없으면 `고른 기록 없음`, 이 보기의 내보내기가 진행 중이면(경고, 경로 창, 쓰기, 바꾸기 물음) 어느 기록이든 `기록을 내보내는 중`. 끝나지 않은 기록은 내보내고 그 사실을 말하므로(BB-FG) 이유가 아니다. 기록 하나를 주면 고른 기록과 상관없이 그 기록의 이유다.
  - 시험: `tests/results/started_by.rs`의 `the_record_of_a_run_an_ai_operation_started_says_so_and_its_source_says_nothing`(손 기준 `agent-started.run.jsonl`과 원천 `answered.run.jsonl`을 실행 폴더에서 엶, 두 언어: 행의 글·자리·Info, 원천에는 행 없음, 그 밖의 행이 같음, 이력 세부의 끝), `each_agent_and_approval_and_a_member_this_version_does_not_read_have_their_words`(에이전트 셋과 승인 셋의 낱말과 아이콘, 모르는 철자, 그 글이 한 줄에 통째로 그려짐), `the_export_judgment_given_a_record_says_what_the_buttons_say`(고른 기록 없음, 고르지 않은 기록, 끝나지 않은 기록, 내보내는 중). 내보내기 바이트가 그대로임은 `hbs_runs`의 `tests/results/started_by.rs`다.
  - **키 없는 한 줄(꾸러미 BB3-FIX-UI, BB3-UI F9).** 상세 목록에서 시작한 쪽의 행은 `hbs_record`가 지은 글 한 구절이라 키 칸이 없다: `HeaderFact::line`(키 `None`)이고 키트의 `section_line`으로 줄을 가로질러 그린다. 앞에는 지은 글을 첫 ` · `에서 다시 잘라 앞을 키로, 자를 곳이 없으면 빈 키로 채웠다. 다른 문맥 행은 키와 값 그대로다(`section_row`).

## AI 조작: 결과 보기의 글 (계약 59, 꾸러미 AIC-F 수정 회차 2)

결과 보기가 보이는 글을 AI 조작 `get_record`가 같은 함수로 싣도록 공개했다. 그리기는 바뀌지 않는다.

- `pub fn tests_evidence_in(lang: UiLanguage, record: &RunResults) -> Vec<Vec<String>>`: 접은 기록의 테스트(`RunResult::tests`)마다, 그 판정 줄 아래에 이 보기가 그리는 증거 행의 글(`words::evidence`, 사람의 답인 `ask` 줄 포함)을 줄의 차례로 준다. 행이 판정 사건을 고르는 법은 그리기와 같은 함수다(`verdict_events`: 줄의 step마다 기록 차례로 하나씩).
- `test_page_evidence(record, range)`는 요청한 쪽의 판정만 두 언어로 짓는다. 같은 step이 반복되면 쪽 앞에서 소비한 사건 수를 반영한다.
- `pub use words::end as end_state_text_in`: 통로의 끝 상태의 낱말.
- 시험: 조립의 `aic_f::views::a_record_is_the_results_views`(보기가 그리는 행의 낱말과 같은 기록의 사실).

## 내용 화면 배치 (UIX-B)

실행 기록과 선택한 기록의 결과가 나란히 놓인다. 내보내기 메뉴의 JUnit XML, CSV, 줄 단위 CSV는 각 형식의 기존 경로 선택과 파일 쓰기를 호출한다. 내보내기 중에는 같은 자리에 쓸 수 없는 이유를 표시한다.

## 소유자 리뷰의 표시 (ADR 0054)

결과 머리는 `ResultsView::header_tools(cx)`를 쓴다. 더 보기의 원본 줄과 삭제는 각각 `RecordAction::SourceLine`, `Remove`의 `action_reason`과 `perform`을 쓰고 삭제 제목은 `removal_label()`로 얻는다. 기록 열은 견본의 330 DIP를 쓰고 좁은 패널에서는 가로 폭의 절반까지 줄어든다. 기록 목록 행은 UTC 시각·원천·DUT와 오른쪽의 판정 칩을 나란히 보이며 전체 이름은 툴팁과 복사에서 읽는다. 시험·결과·근거는 접히는 나무이고 Enter는 원본 줄을 연다. 기록 머리와 검증 수준은 상세 구역에 있다.

패널 더 보기를 열 때 `more_actions()`에서 원본 줄과 삭제 항목의 현재 언어 이름을 얻는다. 각 항목의 가용성과 실행은 `action_reason`과 `perform`을 쓴다.

결과 행의 위치 덧붙임은 줄 번호다. 툴팁에는 파일과 문서 비교 상태가 있고 위치 이동은 같은 기록 링크를 사용한다. 상세는 기록·종류·원천·폴더·DUT·테스트·선택·플래그·드라이버를 각각의 키와 값으로 표시한다. 상세 목록과 결과 나무는 각자 스크롤한다.

근거 행은 관측한 값과 시각을 표시한다. 기록과 관측값에는 일반 정보 상태 아이콘을 붙이지 않는다.

근거 행은 영어 evidence 또는 한국어 근거라는 앞말만 흐리게 표시한다. 이어지는 실제 값은 본문색이며 기록 시각은 오른쪽의 작은 보조 열이다.

이력 행은 UTC 시각과 원천으로 시작하고 판정은 오른쪽 칩에 둔다. 홀로 선 정지 칩은 영어 Stopped다.

## 꾸러미 FU3-UI: 이력 행의 펼침 칸

이력은 펼칠 일이 없는 기록의 목록이라 행에 펼침 칸이 없다(`TreeSource::reserve_chevron_space`가 `false`, `hbs_ui.md`의 「꾸러미 FU3-UI」). 행의 글은 행의 안쪽 여백에서 시작한다(견본의 이력 행. 앞에는 UI 14에서 시각이 26 DIP에서 시작했다, UIX의 G7②). 기록 쪽 트리는 그대로다. 시험: `tests/results/history_selection.rs`의 `a_history_row_starts_at_its_padding`.

## P2-C · 항목별 묶음과 계산 출처 (계약 변경 P2-C, ADR 0058·0059)

구현은 꾸러미 SUITE-G와 CALC-G다.

- **항목별 묶음.** 묶음 실행의 결과는 항목마다 무리를 짓는다: 머리 `<항목의 파일>`, 그 아래 그 파일의 테스트. 묶음 중단의 줄(`suite_stop`)은 그 테스트 행 뒤에 `묶음 중단 · <판정>` / `Suite stopped · <verdict>`(`Warning`)로 보이고, 그 뒤의 돌지 않은 테스트는 `미평가(묶음 중단)`(`Info`)이다. 묶음 준비 실패는 테스트마다 `오류(묶음 준비 실패)`(`Error`)다.
- **구현(꾸러미 SUITE-G).** `record.rs`의 `read`가 묶음 기록(머리의 `suite`)을 이렇게 짓는다. 묶음 범위의 준비(`RunResult::suite_scope`의 `setup`)를 맨 앞에, 항목마다(머리의 테스트 입력 차례, `hbs_runs::RunResults::suite_entries`) 머리 행 `<머리의 그 테스트 입력 경로>`(아이콘 `File`, 곁의 글 `항목` / `Entry`)과 그 아래 그 파일의 지금 행들(파일 준비, 테스트, 돌지 않은 테스트, 파일 정리)을, 맨 뒤에 묶음 범위의 정리를 둔다. 묶음 중단의 행은 그 줄이 가리키는 테스트의 행들 바로 뒤에 `묶음 중단 · <판정> · <파일> · <줄> · 기록 · <시각> · <시계>`(`Warning`, 실패만 보기에도 남음)이다. 묶음 준비 실패의 테스트는 판정 글이 `오류(묶음 준비 실패)`(`hbs_runs::test_verdict_reason_in`)이고, 묶음 범위의 준비 실패·정리 실패·엔진이 해제는 `<묶음 이름> · <낱말>` 행이다. 상세(기록의 사실)에 `실행 묶음 · <이름>`과 `중단 정책 · <판정 낱말, …>`(빈 목록은 `없음`)이 선다. 묶음이 아닌 기록은 바뀌지 않는다.
  - 시험: `tests/results/suite_g.rs`(손 기록 `fixtures/s11/suites/nightly.opened.run.jsonl`과 `setup_failed.run.jsonl`을 실행 폴더에서 연다. 두 언어): `a_suites_results_are_grouped_by_entry_and_say_its_stop`(행의 차례와 깊이, 묶음 중단 행, 돌지 않은 테스트, 상세), `a_suite_whose_setup_failed_shows_each_test_so`.
- **계산 출처.** 판정 행과 `let` 행의 출처 칸은 출처가 `computed`이면 `계산(<근원>에서)`이다(`hbs_runs.md`의 「P2-C」). 툴팁은 인자마다 근원을 줄로 보인다: `<인자> · <출처 낱말>`. 약한 근원의 판정 불가는 지금의 `판정 불가(약한 근거)` 그대로이고 툴팁이 약한 근원의 인자를 보인다.
- **구현(꾸러미 CALC-G).**
  - **출처 칸.** 판정 증거 행의 글(`words::evidence`, 툴팁과 상세의 「근거」, AI 조작의 `get_record`가 같은 함수로 싣는 글)과 `let` 행의 글(`words::binding`)의 출처는 `hbs_runs::origin_text_in`이다: `출처 계산(측정에서)`, `출처 계산(설정값 되읽기 · 측정에서)`, 계획 값만이면 `출처 계산`. 「모름」 낱말의 근원이 있으면 `출처 계산(설정값 되읽기에서) · 근원 값 알 수 없음`이다. 이 보기의 출처 표(`words::origin`)는 그 함수를 부를 뿐이다. 기록 걷기의 위치 줄은 `let` 줄에서 같은 행의 글을 붙이므로 같은 출처다(`기록 · … · let q · 이름 복사 $p · … · 출처 계산(설정값 되읽기 · 측정에서) · …`). 걷기는 줄마다 그 줄의 첫 사건에 서므로 계산 명령의 `let` 줄에서는 그 앞의 `command_value`에 선다(그 위치 줄에는 `let`의 글이 없다, 지금 규칙 그대로).
  - **근원의 줄.** 행(`record::Item`)은 계산 값의 근원을 줄마다 지닌다(`Item::inputs`, `hbs_runs::computed_input_text_in`의 글: `voltage · 설정값 되읽기`, `state · 설정값 되읽기 · 값 알 수 없음`). 행의 툴팁은 행의 글(증거 행은 그 근거 글) 아래에 근원을 한 줄씩 잇는다. 상세 구역은 고른 행의 근원마다 키 `근원` / `Input`의 줄 하나를 「근거」 줄 뒤에 둔다. 근원 줄은 `facts`(한 줄 글: 복사와 상세의 「근거」)와 따로 둔다: 한 줄로 그리는 줄임 글에 줄바꿈이 들지 않는다. 근원이 없는 행(계산이 아닌 값, 계획 값만의 계산)은 줄이 없고 툴팁도 그대로다.
  - **약한 근원.** 판정 행은 지금의 `판정 불가(약한 근거)`이고 그 증거 행의 툴팁이 약한 인자를 보인다(`a · 지령(미확인)`, `state · 설정값 되읽기 · 값 알 수 없음`).
  - 행의 근원 줄은 행을 지을 때(배경) 한 번 짓고 render는 읽기만 한다. 줄 수는 그 명령의 인자 수다.
  - 시험: `tests/results/calc_g.rs`(손 기록 `hbs_runs::fixtures::COMPUTED_RECORD`를 실행 폴더에서 연다. 두 언어): `a_computed_value_shows_the_origins_of_its_inputs`(`let` 행 다섯의 출처, 증거 셋의 툴팁과 근원 줄, 측정 값과 빈 목록에는 근원 줄 없음, 판정 불가 행 둘), `the_record_walk_at_a_computed_let_names_its_inputs_origins`.

## SLOT-G · 슬롯 시간 넘김, 순서 기대의 자리, 끝 읽기의 늦음 (ADR 0067 결정 4, 판정 J164·J192)

넘김은 경고다. 판정과 그 낱말, 아이콘은 그대로이고 경고는 그 곁에 선다(`ux.md` 3절 「슬롯 시간 넘김」).

- **테스트 행.** `TestResult::slot_overruns`가 비어 있지 않은 테스트의 행은 글 끝에 ` · 슬롯 시간 넘김` / ` · Slot time overrun`이 붙는다(`<단계> · 통과 · <제목> · 슬롯 시간 넘김`). 판정의 낱말과 아이콘(통과면 성공)은 바뀌지 않는다.
- **넘김 행.** 그 테스트 아래에 넘긴 슬롯마다 경고 행 하나: `<제목> · 슬롯 시간 넘김 · 2 ms · 줄이 늦음`(`hbs_runs::slot_overrun_text_in`: 넘긴 양은 기록의 ns를 정확한 가장 큰 단위로, 늦은 것은 `줄이 늦음`, `다음 슬롯 준비가 늦음`, `늦게 도착`, `일시 정지`). 행의 오른쪽 세부는 그 슬롯의 `slot` 줄 자리(`<파일> · 7줄`)다. 판정 줄이 없는 슬롯(동작만, 유지만)의 넘김도 이 행으로 보인다. 실패 행이 아니라서 실패만 보기에는 남지 않는다.
- **파일 범위.** `FileResult::slot_overruns`(파일 setup·teardown에서 부른 그룹의 step)는 그 파일의 다른 표지(준비 실패 같은 것) 뒤에 같은 꼴의 경고 행이다: `<파일 이름> · 슬롯 시간 넘김 · …`. 파일 이름을 기록이 정하지 못하면 입력의 다이제스트다.
- **판정 줄의 근거.** 판정 줄의 근거 행의 사실 글에 판 6의 멤버가 더해진다: `ordinal`은 `2번째 사건` / `Event 2`, `read_late`는 `끝 읽기 · E 뒤 2 ms에 요청` / `End read · Requested 2 ms after E`(0도 `0 ns`로 보인다). 판정 줄의 표지 `slot_overrun`은 지금처럼 `슬롯 시간 넘김`이다. 이 글은 판정을 바꾸지 않는다.
- **정한 것.** 넘김 행은 원인 행(엔터로 그 줄로 가는 행)이 아니라 다른 테스트 표지(준비 실패, 엔진이 해제)와 같은 경고 행이다. 넘김의 자리는 세부에 있다.
- **영어의 겹침(소유자 확인).** 근거 행은 앞부터 기록 줄 번호 `Event 13`(`사건 13`)으로 시작한다. 영어에서는 순서 기대의 자리 `Event 2`와 낱말이 같다. 둘 다 고정 낱말이라 바꾸지 않았다.
- 시험: `tests/results/slot_g.rs`(테스트 행의 판정과 경고, 넘김 행과 자리, 파일 범위의 넘김, 근거의 `ordinal`·`read_late` 두 언어). 기록은 `hbs_runs::fixtures::slot_overran_results`(손 기록)다.

## 꾸러미 UXR-VIS: 머리, 걷기 띠, 상태 줄

- 머리의 도구는 실패만 보기, 이전·다음 실패, 내보내기뿐이다(키트의 `header_tools`). 기록 걷기의 단추는 머리 아래의 걷기 띠(`results-walk-band`)에 위치 글(`results-position`)과 한 줄로 있다(리뷰 L10).
- 표시 줄, 실패 줄, 메시지 줄은 한 자리에 키트의 `status_line` 꼴로 쌓인다.
- `more_actions()`는 `Vec`이고 실패만 보기, 이전·다음 실패, 세 내보내기, 원본 줄, 삭제를 든다: 좁은 머리가 숨긴 동작이 더 보기에 있다.
- 이력 열의 폭은 이름 붙은 상수 `HISTORY_WIDTH`(330)다. 이력 행은 시작선에서 시작한다.
- 시험: `tests/results/fx_ui3.rs`의 `the_failure_buttons_are_not_the_words_of_a_reason`(걷기 단추가 띠에 있음), `tests/results/history_selection.rs`.

## UXR-L2 · 결과 행의 엔진 세부에 표지 (꾸러미 UXR-L2, ADR 0070, 리뷰 I4)

- **글.** 기록의 세부(`hbs_schema::Detail`: 무장 거부의 이유, 채널 끝의 이유, 첨부의 세부, 수동 조작의 결과 세부, 노드 오류의 원인)는 `<철자> · Engine raw text: <글>` / `<철자> · 엔진 원문: <글>`이다(앞에는 `<철자> · <글>`). 글은 엔진 쪽의 산문(`ux.md` 13.1의 이름 붙은 한계)이고 기록이 지닌 그대로다. 글이 없는 세부는 철자 하나다. 표지는 `hbs_schema::language::RawSource::Engine`에서 읽는다(`words::detail(lang, d)`).
- **시험.** `tests/results/words.rs`의 `a_rows_engine_detail_carries_the_engine_marker_in_each_language`.

## 꾸러미 UXR-RUN: 이력 행과 실패 훑기 (계약 변경 UXR-C2, ADR 0071의 결정 4)

- **이력 행.** 행의 글은 `{YYYY-MM-DD} {hh:mm} UTC · {테스트 파일} · {원천} · {DUT}`다(`ux.md` 7절). 날짜와 시·분은 머리의 `YYYYMMDDThhmmssZ`에서 읽고, 그 꼴이 아닌 시각은 쓰인 그대로 보인다(다른 시각을 짓지 않는다). 테스트 파일은 머리의 첫 테스트 입력의 파일 이름이고, 테스트 입력이 더 있으면 `외 {n}개` / `and {n} more`가 붙는다. 실행 묶음이면 묶음 파일의 이름이다. 머리가 없으면 `테스트 파일 알 수 없음` / `Unknown test file`이다. 툴팁은 그대로다.
- **실패 훑기.** `RecordAction::NextFailure`·`PreviousFailure`는 [실패만 보기]가 남기는 다음(이전) 행을 고르고, 그 행에서 Enter와 같이 그 줄로 간다: 그 줄이 지금 문서에 `같음`이나 `옮겨짐`이면 원문의 그 줄, 그 밖에는 행만 고르고 알림이 그 낱말을 말한다. 끝에서 멈춘다(`다음 실패 없음`). 조립은 키(`Alt+F8`, `Shift+Alt+F8`)가 포커스와 상관없이 돌게 하고, 결과 패널을 앞으로 낸다(포커스는 그대로).
- 남은 것: 좁은 폭에서 파일 이름과 DUT 이름부터 줄이는 행의 꼴(지금은 행 끝부터 줄어든다), 판정 행의 한 줄 뜻과 기대·관측 칸은 이 꾸러미에서 짓지 않았다(보고의 「계약과 다른 점, 남은 것」).

## 꾸러미 UXR-TEST: 결과로 가기 (계약 변경 UXR-C2, ADR 0071의 결정 2)

- `ResultsView::reveal(folder, test, cx)`: 그 기록을 이력에서 고르고(이력에 없으면 읽고), 행을 지은 뒤 제목이 `test`인 테스트 행(단계 경로가 테스트로 끝나는 행)을 펼치고 고른다. 이미 그 기록을 보이면 곧 고른다. 포커스는 부르는 쪽이 옮긴다. 탐색의 테스트 행과 `test` 줄 표지의 `결과로 가기`가 쓴다.
- **이력 행의 문맥 메뉴**(`ux.md` 2.1.3 [출발점]). 이력 트리가 메뉴를 허락한다(`Tree::allow_menu`). 오른쪽 단추는 그 행을 고르고(기록을 연다) 메뉴를 연다: `기록 고르기`, `JUnit XML로 내보내기`, `CSV로 내보내기`, `줄 단위 CSV로 내보내기`, 삭제(`removal_label`). 각 항목은 그 단추의 이유(`button_reason`)로 꺼지고, 고르면 단추의 `perform`과 같다(삭제는 지금의 확인). `history_menu_labels()`, `history_menu_chosen(index)`. 시험: `tests/results/fx_res.rs`의 `a_history_rows_menu_holds_the_records_actions_with_their_buttons_reasons`.

## 꾸러미 UXR-RUN2: 판정의 한 줄 뜻, 기대와 관측, 좁은 이력 행 (계약 변경 UXR-C2, ADR 0071의 결정 4, `ux.md` 7 「판정 행과 실패 훑기」)

- **한 줄 뜻.** 판정 행(결과 행)은 `{판정 낱말}: {뜻}`을 지닌다(`hbs_runs::verdict_meaning_in`, 용어집 3장의 한 줄 뜻과 그 영어 짝). 기록이 판정에 이유를 준 행(`오류(묶음 준비 실패)`)은 ` · {이유 낱말}: {뜻}`이 붙고, 묶음 중단으로 돌지 않은 테스트의 행은 `묶음 중단: {뜻}`이다. 행을 고르면 상세 맨 위의 `뜻` / `Meaning` 줄이고, 행의 툴팁에서는 행의 글 아래 줄이다. 뜻풀이는 설명이고 판정 낱말을 바꾸지 않는다. 뜻이 없는 것에는 줄이 없다: 실행의 끝(정지, 안전 상태로 같은 것)이 끊어 돌지 않은 줄의 `미평가`(용어집의 뜻은 앞의 실패를 말한다), 이 판이 모르는 이유.
- **기대와 관측.** 판정 사건이 있는 판정 줄의 행을 고르면 상세에 한 줄로 `기대` / `Expected`의 칸과 `관측` / `Observed`의 칸이 나란히 선다. 기록은 견준 값을 싣지 않으므로 기대 칸은 실행이 읽은 그 줄의 원문 그대로다(`$dut.x`는 `$dut.x`: 값을 짓지 않는다). 실행한 바이트가 기록에 없으면 `쓸 수 없음(실행한 바이트 없음)`이다. 관측 칸은 기록의 값과 단위, `ask` 줄이면 사람의 답, 값이 없으면 `알 수 없음`이다. 근거 행과 그 상세는 그대로다.
- **[실패만 보기]의 툴팁.** `실패만 보기 · 남기는 판정: 실패, 판정 불가, 오류, 중단` / `Failures only · Verdicts kept: Failed, Indeterminate, Error, Aborted`(`failures_only_tooltip`). 낱말은 남기는 판정의 한 목록(`record::FAILING`)에서 짓는다.
- **좁은 이력 행.** 이력 행의 시험 파일 이름과 DUT 이름은 키트 트리의 `TreeLabelStyle::ShrinkingNames`로 그린다(`hbs_ui.md`의 「꾸러미 UXR-RUN2」): 좁으면 두 이름이 먼저 줄고(앞 글자와 말줄임표), 날짜, 시각, `UTC`, 원천 낱말은 온전하다. 전체는 행의 툴팁이다. 남은 한계: 기본 이력 열(330 DIP)에 판정 칩이 서면 고정 낱말이 자리를 거의 다 써서 두 이름은 최소 너비가 되고, 행의 자리가 끝의 DUT 이름을 가린다(툴팁에 있다). 위 「꾸러미 UXR-RUN」의 남은 것 셋(좁은 행, 한 줄 뜻, 기대·관측)은 이 꾸러미가 닫았다.
- **줄이 `사라짐`일 때의 실패 키.** 위 「꾸러미 UXR-RUN」의 규칙 그대로이고 시험이 더해졌다.
- 시험: `tests/results/uxr_run2.rs`의 `a_verdict_row_says_its_meaning_and_what_it_compared`, `the_next_failure_on_a_gone_line_selects_the_row_and_says_so`, `the_failures_only_tooltip_names_the_verdicts_it_keeps`, `a_narrow_history_row_shortens_its_names_first`.

## 꾸러미 UXR-WORK: 이력 열의 폭 (ADR 0071의 결정 5, `ux.md` 1)

- 이력 열과 행 열 사이의 선은 키트의 분할선(`hbs_ui::split`의 `column_extent`)이다: 끌거나 포커스를 두고 왼쪽·오른쪽 키로 이력 열의 폭을 바꾼다. 가장 좁은 폭은 기본 UI 크기의 120 DIP다(`HISTORY_MIN_WIDTH`, [출발점]). 끌기 전의 폭은 지금처럼 330 DIP이고 패널의 반을 넘지 않는다.
- `ResultsView::history_width() -> Option<u32>`(끌지 않았으면 `None`), `set_history_width(Option<u32>, cx)`(UI 상태가 담은 폭. 가장 좁은 폭 아래는 그 폭), `history_split()`(분할선).
- 시험: 조립의 `tests/uxr_work`(키로 옮긴 폭이 다시 띄운 앱에서 같음).

## 꾸러미 UXR-FIN2: 끊긴 줄의 뜻

- 실행의 끝이나 답을 받지 못한 `operator` 줄이 끊은 줄(`미평가(정지)`, `미평가(안전 상태로)`, `미평가(포트 상실)`, `미평가(운영자 없음)` 같은 것)의 행도 뜻풀이 줄을 보인다: `미평가: {용어집 3장 「미평가(끝의 낱말)」의 뜻}`(`hbs_runs::verdict_meaning_in`). 앞의 실패를 말하지 않는다. 이 판이 모르는 이유에는 지금처럼 뜻이 없다.
- 시험: `tests/results/uxr_run2.rs`의 `a_line_an_end_cut_says_the_meaning_of_the_end_word`(두 언어, 툴팁의 마지막 줄). 시험 없던 갈래(계약 정리 UXR-C3의 6): `tests/results/fx_res.rs`의 `a_history_rows_menu_deletion_asks_the_confirmation`(이력 행 메뉴의 「삭제」가 단추와 같은 확인 하나를 묻고, 답 전에는 지우지 않으며, `취소`는 남김).

## 꾸러미 UXR-W3K: 열고 닫는 기록 걷기 (계약 변경 UXR-C4, ADR 0072의 묶음 K, `ux.md` 7.2 「기록 걷기」)

- **열림.** 보기가 걷기를 지니고 그것이 열려 있는지를 안다(`walk_open()`, `ResultsFrame::walking`). 이 보기의 걷기 조작(걷기 띠의 단추, 그 팔레트 명령, 포커스가 이 보기에 있을 때 조립이 넘기는 디버그 키: 모두 `walk_record`)이 걷기를 열고, `여기서 기록 걷기`가 연다. 다른 기록을 보이면(고르기, 결과로 가기의 다른 기록, 삭제로 닫힘: `replace_record`) 닫힌다. `close_walk(cx)`는 호스트가 닫는 길이다(`Shift+F5`, 실행의 시작, 계획 재생 열기). 닫아도 자리는 그대로이고 다시 걷기 조작을 하면 그 자리에서 열린다.
- **행이 따라온다.** 열린 걷기의 걸음마다(그리고 `여기서 기록 걷기`로 열 때) 그 자리의 줄의 기록 행이 골라지고 보이게 스크롤된다(접힌 부모를 편다). 그 줄의 첫 결과 행, 없으면 그 줄의 첫 원인 행, 없으면 그 사건을 판정으로 지닌 결과 행이다. 그 줄에 행이 없으면(판정하지 않은 줄) 고름은 그대로다. 실패만 보기에서 숨은 행은 골라지지 않는다.
- **호스트에게 주는 자리.**

```rust
pub struct WalkTarget { pub moves: u64, pub line: Option<Result<WalkLine, LocalizedText>> }
pub struct WalkLine { pub path: Arc<Path>, pub recorded: Arc<TextDocument>, pub line: u32 }
impl ResultsView {
    pub fn walk_open(&self) -> bool;
    pub fn close_walk(&mut self, cx: &mut Context<Self>);
    pub fn walk_target(&self) -> Option<WalkTarget>;                       // 닫혔거나 걸음을 찾는 중이면 None
    pub fn set_walk_link(&mut self, moves: u64, words: Option<LocalizedText>, cx: &mut Context<Self>);
    pub fn walk_from_reason(&self) -> Option<UiPhrase>;
    pub fn walk_from_selected(&mut self, cx: &mut Context<Self>) -> Result<(), ResultsViewError>;
    pub fn row_menu_labels(&self) -> Vec<(SharedString, Option<SharedString>)>;
    pub fn row_menu_chosen(&mut self, index: usize, cx: &mut Context<Self>);
}
```

- `moves`는 걷기가 움직이고 열리고 닫힌 수다. `line`은 그 자리의 기록 줄(파일, 실행이 읽은 바이트, 1부터의 줄 번호)이고, 기록이 그 파일을 정하지 못하면 `쓸 수 없음(이유)`(`기록의 원본 경로 없음`, `기록의 원본 바이트 없음`: [원본 줄]과 같은 판단), 파일의 줄이 아닌 자리(기록의 처음과 끝)면 `None`이다. 줄을 지어내지 않는다.
- `set_walk_link`는 호스트가 지금 문서에서 그 줄을 찾은 결과의 낱말이다: `옮겨짐`, `사라짐`, 견줄 수 없으면 그 이유. `같음`이면 `None`이다. 위치 줄 끝에 ` · {낱말}`로 붙는다(`ux.md` 7.2: `사라짐`이면 원문은 움직이지 않고 걷기의 위치 줄이 그 낱말을 말한다). 다른 `moves`의 낱말은 버린다. 걸음마다 지난 낱말은 지워진다. 낱말은 두 언어의 짝이라 화면 언어가 바뀌면 따라 바뀐다.
- **판정 행에서 연다.** `여기서 기록 걷기` / `Walk the record from here`(용어집 9장)는 고른 행의 줄의 자리에서 걷기를 연다: 그 행의 줄의 첫 자리(`RecordedWalk::index_at_step`), 없으면 그 판정 사건의 자리(`index_of_event`). 실패한 행이든 통과한 행이든 같다. 결과 행과 원인 행이 열 수 있다. 꺼진 까닭은 `고른 기록 없음`, `고른 기록 위치 없음`, `기록 위치를 찾는 중`, `고른 행 없음` / `no row selected`, `기록 걷기가 이 행의 줄에 서지 않음` / `the record walk does not stand at this row's line`(실행하지 않은 테스트의 행 같은 것)이다. 기록 행의 문맥 메뉴(트리의 `allow_menu`, `Shift+F10`과 오른쪽 단추)의 항목이 그 하나이고 꺼졌으면 `쓸 수 없음(이유)`가 붙는다. 팔레트의 `결과: 여기서 기록 걷기`는 조립이 등록한다(`hbstudio.md`의 「꾸러미 UXR-W3K」). 포커스는 부르는 쪽의 것이다.
- 시험: `tests/results/uxr_w3k.rs`(걷기 조작이 열고 걸음마다 행이 골라지며, 프로젝트 밖 기록의 자리는 경로의 이유이고, 낱말은 그 자리에서만 말하고, 닫아도 자리가 남고, 행의 메뉴가 그 줄에서 열고, 다른 기록이 닫는다). 원문이 따라오는 것은 조립의 `tests/uxr_w3k`.
