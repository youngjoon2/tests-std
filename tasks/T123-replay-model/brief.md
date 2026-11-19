# T123 DBG-1a 계획 재생의 모델 자리(모델만): 문서마다의 breakpoint, 프로젝트의 재생 세션, 화면이 함께 보는 디버그 위치 (`hbs_project`)
- task: T123-replay-model | assignee: dev-a | worktree: D:\hbstudio-wt\dev-a
- branch: task/T123-replay-model | base: main@32803c921052543bdce58764bc4d270884dce7e9 | Instruction-Rev: 13
- 리뷰: reviewer-hbstudio-1 | 리뷰 깊이: 전체
- 매니저(12:3x): 초안은 main df3617b와 대조했다. 기준은 32803c9다(그사이 T118 대화 패널 2부, T120 결과 문구 후속이 들어왔고 둘 다 이 작업의 경로 밖이다). 같은 때 T121(AI-2a, 리뷰 중)이 `hbs_project`에 새 모듈 `proposal_review`와 `lib.rs` 한 줄, 접점 문서 새 23절을 더했다. `lib.rs`의 모듈 선언 줄이나 접점 문서 끝의 절 번호가 겹치면 나중에 병합되는 쪽에 rebase만 하는 회차를 보낸다. 담당은 dev-a(코어·연동)다.

**담당 트랙(초안 판단).** 코어·연동 트랙(dev-a 또는 dev-c)이다. `hbs_project`의 모델 표면이고 gpui 화면을 그리지 않는다. 지금 dev-a의 다음은 AI-2a, dev-b의 다음은 조립 5차라서 담당은 비워 둔다.

**나눔.** 디버그 화면(로드맵 M3의 "F9/F5/F10/F11로 계획 위를 step, 다이어그램·슬롯·원문에서 같은 위치 강조", M7의 live 제어)은 여러 작업이다. 이 문서는 첫째다.
- **DBG-1a(이 작업, 모델만)**: 계획 재생 세션, 문서마다의 breakpoint, 화면이 함께 읽는 디버그 위치를 `hbs_project`에 둔다.
- **DBG-1b(뒤, 뷰)**: 실행·디버그 패널의 디버그 영역. 시작, 조작 단추와 가능 여부·이유, 위치 설명, breakpoint 목록과 해소 이유, 건너뛴 미확정 슬롯, 자리를 정하지 못한 행. DBG-1a의 표면만 쓴다.
- **DBG-1c(뒤, 뷰)**: 다이어그램·슬롯·원문이 각자 디버그 위치와 breakpoint를 그린다(현재 위치 강조, breakpoint 표식, 거친 해소 표시). 세 뷰가 같은 모델 엔터티를 관찰한다.
- **조립 차수**: 실행 파일에서 F5·F6·F9·F10·F11·Shift-F5·Shift-F11을 등록하고, 세션 밖 F5·F6·F11의 동작(`ux.md` 10절 미정)과 다른 키의 충돌을 정리한다.
- **DBG-2(뒤, live)**: 실행 조작 서비스에 live 디버그 시작·제어를 더하고(모델), 같은 디버그 위치 자리에 live 위치를 더해 화면이 보인다(뷰). live는 대역(P1 제안 계약)으로만 검증되며 화면과 기준에 "연동 미검증"이다.

**왜 패널과 세 뷰로 나누는가(다이어그램 위 조작 막대가 아니라).**
- `ux.md` 2절의 패널 표는 디버그 조작을 "실행·디버그" 패널에 두고, 같은 위치의 강조를 다이어그램·슬롯·원문 모두에 요구한다.
- 뷰는 다른 뷰를 참조하지 않는다(`AGENTS.md` 4절 규칙 4). 조작을 다이어그램 뷰가 가지면 원문·슬롯에서 같은 세션을 볼 길이 없다.
- 선택과 위치는 모델 한 곳의 공유 상태여야 한다(`overview.md` 7장 10). 그래서 세션·위치·breakpoint는 모델이 갖고, 패널과 세 뷰는 그것을 관찰만 한다. 이 작업이 그 모델 자리다.

대조한 것(main df3617b, `reviewer.md` 2절)
- **표면**: 이 작업이 쓰는 것은 모두 공개되어 있고 코드로 확인했다(문제 2). `hbs_project`는 지금 `hbs_debug`를 live에만 쓴다. 계획 재생 세션을 만드는 곳과 뷰가 디버그를 그리는 곳은 없다(grep).
- **의존**: 매니페스트와 lock을 바꾸지 않는다. `hbs_project`는 이미 `hbs_debug`·`hbs_plan`·`hbs_doc`·`hbs_catalog`에 일반 의존한다. 시험은 지금 dev 의존(gpui `test-support`, `futures` `executor`)으로 된다. `hbs_debug`의 공유 fixture(`fixtures\replay.rs`)는 이 네 크레이트만 쓰므로 `#[path]`로 넣어도 같은 의존이다.
- **경로 밖 시험**: `Project::new`의 꼴을 바꾸지 않는다(호출이 여러 패키지에 있다). 이 작업이 더하는 것은 새 모듈과 새 엔터티라서, 기존 시험이 기대는 동작은 바뀌지 않는다. 뷰 패키지는 이 작업에서 고치지 않는다.
- **겹침**
  - AI-2a(초안, `hbs_project`의 대화 쪽, 접점 문서의 새 23절): 코드 파일이 겹치지 않는다. 접점 문서는 둘 다 파일 끝에 새 절을 더하므로 나중에 병합되는 쪽이 절 번호를 맞춘다.
  - T119(`hbs_view_run`), 조립 5차(`hbstudio`): 겹치지 않는다.

## 문제

1. **계획 재생을 화면에서 쓸 길이 없다**
   - 요구: DBG-1·DBG-3(`requirements.md` 187~189행, 그 아래 197~199행), AC-3.5, `roadmap.md` M3, `ux.md` 7절(방식 표, 키 표의 계획 재생 열, 계획 재생 규칙), `overview.md` 8장 "디버거" 표
   - `hbs_debug`의 계획 재생(접점 8, T019)은 순수 계층이다. 실행 계획·revision·breakpoint 집합을 받는 동기 세션일 뿐이다. 접점 문서 1절: "breakpoint 저장과 다시 연 파일에 대한 대응, 계획 재계산, 여러 세션 조율은 모델 계층 책임이다."
   - 그 모델 계층 자리가 없다. 그래서 패널(DBG-1b)과 세 뷰(DBG-1c)가 쓸 것이 없다.
2. **지금 표면**(main df3617b와 대조했다)
   - **재생 세션**(`hbs_debug.md` 2~7절)
     - `Session::start(Arc<Plan>, Revision, &Breakpoints) -> Result<Session, InvalidPlan>`. 첫 슬롯 경계에 멈춘다. 슬롯이 없으면 PlanEnd다. 시작 때 행·위치 색인을 만든다(평균 O(n log n), 9절).
     - `position()`, `availability(Operation)`, `execute(Operation)`(도착 위치, hit breakpoint 목록, 건너뛴 미확정 슬롯), `gaps()`, `rows()`/`row(RowId)`, `breakpoint_resolutions()`, `set_breakpoint(&mut Breakpoints, RowId, bool)`, `replace_breakpoints`, `observe_inputs(Revision, Option<&CatalogInput>)`
     - 위치·이유·해소는 계획을 **빌린** 값이다(`Position<'_>`, `Unavailable<'_>`). 게시하려면 모델이 소유한 값으로 옮겨야 한다. live 쪽은 이미 그렇게 했다(`run\debug.rs`의 "Owned rendering of the complete hbs_debug::Unavailable reason").
     - `observe_inputs`는 **revision 숫자와 catalog 입력만** 비교한다(`session.rs` 102~111행). `RowId`와 `Revision`은 한 문서/Editor 계보 안에서만 비교할 수 있다(`hbs_debug.md` 2절, `hbs_doc.md`). 다시 읽은 문서는 새 Editor이고 revision이 0부터 다시 시작한다(`hbs_doc` `edit.rs` 165행). 그래서 r0에서 시작한 세션은 다시 읽기 뒤에도 `observe_inputs`만으로는 낡지 않는다.
   - **계획의 출처**(접점 2 10.4절)
     - `OpenDocument::derived()` → `DerivedModel`의 `last_applied() -> Option<&DerivedResult { stamp, catalog_generation, analysis: Arc<Analysis> }>`, `is_updating()`, `last_freshness()`
     - `Analysis.plan`은 `Plan` 값이다(Arc가 아니다, `hbs_plan` `analysis.rs` 12행). `Session::start`는 `Arc<Plan>`을 받으므로 세션을 시작할 때 계획을 한 번 복제하게 된다. 문서 크기에 선형이다.
     - 파생 결과의 현재성은 `RevisionStamp`(문서·Editor·revision) 전체와 공급 catalog 세대로 판정한다.
   - **문서와 선택**(10.1·10.5절)
     - `Workspace::visible() -> Option<&Entity<OpenDocument>>`, `Workspace::project()`, `project_generation()`
     - `Project::selection() -> &Entity<SelectionModel>`: 뷰는 Workspace에서 Project를 거쳐 공유 선택에 닿는다(`hbs_view_diagram` `panel.rs` 118·148행). 뷰의 생성 함수는 Workspace를 받는다.
     - `SelectionTarget::{Row(RowId), Slot(SlotKey), TestCase(u64)}`. stamp와 document는 같은 현재 게시 스냅샷이어야 한다.
     - `OpenDocument::snapshot().stamp`, `DocumentEvent`(처리마다 하나), Reload는 같은 DocumentId에 새 EditorId다.
   - **형식 문서**: 실행 조작은 형식 문서에서 시작하지 않는다(`UnavailableKind::AuthoringDocument`). 다이어그램·슬롯·원문 뷰는 형식 원천의 계획 위치를 따로 다루지 않는다(grep).
   - **화면 쪽**: 키트 테마에 선택 토큰 `debugger.accent`, `editor.debugger_active_line.background`가 있다(`hbs_ui` `theme.rs` 176~177행). DBG-1c가 쓴다.

정해진 것(다시 정하지 않는다)
- 계획 재생은 명령(Action과 Wait 행) 단위다. Expect 행은 걸음이 아니라 그 슬롯의 관측이다. 늘 "계획"으로 표시한다(DBG-1·DBG-3, `ux.md` 7절).
- pause는 계획 재생에서 늘 불가다(이유: 멈출 대상이 없음).
- 조작 표와 breakpoint 해소, 미확정 슬롯, 자리를 정하지 못한 행의 규칙은 `hbs_debug`(접점 8 3~6절)와 `ux.md` 7절의 것이다. 모델은 다시 계산하지 않고 옮긴다.
- 문서 revision이나 명령 지식이 바뀌면 세션은 낡음이다. 위치는 읽을 수 있고 "낡음"이 붙는다. 진행은 불가(이유: 낡음)이고 stop만 된다. 스스로 다시 시작하지 않는다(`ux.md` 7절).
- 걸음은 순서일 뿐 시간·명령 완료·증거 확보·판정이 아니다. 슬롯 끝은 관측 창의 끝이 아니다. 미배치·미확정이 있으면 계획 끝은 완전한 경로가 아니다(`hbs_debug.md` 7절, 문서 03 §1·§5·§6).

## 목표

1. DBG-1b·DBG-1c가 뷰만으로 계획 재생을 보이고 조작할 수 있다. 다른 뷰를 참조하지 않고, 지금 받는 Workspace만으로 닿는다.
2. breakpoint는 문서의 행에 걸고, 같은 편집 계보에서 행을 따라간다. 다른 계보의 같은 번호 행에 붙지 않는다.
3. 세션이 낡은 입력을 현재처럼 보이게 하지 않는다. 다시 읽기도 낡음이다.

## 매니저 결정

1. **나눔**
   - 이 작업은 `hbs_project`의 새 모듈, Project가 그 엔터티를 소유하는 자리, 그 시험·fixture, 접점 2 문서의 새 절이다.
   - 뷰, 실행 파일, `hbs_debug`, `hbs_plan`, 다른 모델 모듈의 동작은 바꾸지 않는다. 모자라면 멈추고 보고한다.
   - live 디버그(접점 2 16절)는 바꾸지 않는다. 키 등록은 없다.
2. **자리와 수명**
   - 재생 세션과 breakpoint는 **프로젝트마다** 모델이 하나 갖는다. 뷰가 지금 받는 Workspace에서 Project를 거쳐 닿는다. 공유 선택과 같은 길이다. 뷰의 생성 함수 꼴이 바뀌지 않아야 한다.
   - 프로젝트가 바뀌면 이전 프로젝트의 세션·breakpoint는 새 프로젝트에 보이지 않는다. 늦게 끝난 백그라운드 일(세션 시작 등)이 새 프로젝트의 게시에 나타나지 않는다.
   - 재생 세션은 한 번에 하나다(`ux.md` 7절 "세션 모델 하나"). 세션은 시작할 때 보이던 문서 하나와 그 stamp에 묶인다. 보이는 문서가 바뀌어도 세션은 남는다.
   - 새 재생 세션을 시작하면 앞 재생 세션은 끝난다. 장비에 영향이 없는 재생끼리의 교체다. 이 교체를 live 세션(DBG-2)에 넓히지 않는다.
   - 꼴(엔터티 이름, 메서드, 스냅샷 타입)은 네가 정한다.
3. **시작**
   - 사용자 동작 하나에 세션 하나를 만든다. 대상은 그때 보이는 CSV 문서의 **현재** 파생 계획이다: `last_applied`의 stamp가 그 문서의 현재 게시 stamp와 같고 catalog 세대도 같을 때.
   - 시작할 수 없으면 갈래와 사람 문구로 거절하고 세션을 만들지 않는다.
     - 프로젝트 없음, 보이는 문서 없음
     - 형식 문서(이번 범위 밖. 이유를 보인다)
     - 계획 아직 없음, 계획 갱신 중(지금 stamp나 catalog 세대와 다른 결과만 있음)
     - 계획 구조 오류(`InvalidPlan`과 그 원인)
   - 걸을 슬롯이 없는 계획은 시작 실패가 아니다. 세션은 계획 끝에서 시작하고 이유와 자리를 정하지 못한 행이 보인다(`ux.md` 7절).
   - 계획 복제와 색인은 백그라운드다. 시작하는 동안을 "시작 중"으로 보이고, 그 사이 입력이 바뀌면 낡은 세션이 생긴 것으로 보인다(현재처럼 보이지 않는다).
   - 시작은 문서·선택·breakpoint를 바꾸지 않는다. hilbench·파일·프로세스를 쓰지 않는다.
4. **조작과 게시**
   - continue, step over, step in, step out, pause, stop. 조작마다 가능 여부와 이유를 게시하고, 누르면 세션에 한 번 적용한다. 불가능한 조작은 위치·상태를 바꾸지 않는다.
   - 게시할 것(화면이 빌려 읽는다)
     - 출처 "계획"과 방식, 진행 단위(명령)
     - 세션이 묶인 문서와 시작 stamp, 현재/낡음과 낡은 이유
     - 위치: 슬롯 경계 / 명령 / 슬롯 끝 / 계획 끝. TC#·Sequence, 명령이면 그 행 ID와 원문, 그 슬롯의 관측 행 목록, "순서가 불완전함" 표시
     - 마지막 조작의 결과: 도착 위치, 멈춘 breakpoint 행 목록(여럿일 수 있다), 건너뛴 미확정 슬롯과 원래 이유
     - 자리를 정하지 못한 행(`gaps`)과 원인, 행마다의 걸음/관측/분류 미확정/순서 미확정/미배치 구분
     - 세션의 breakpoint 해소: 명령 / 슬롯 경계(관측 행이라서) / 슬롯 경계(순서 미확정이라서) / 해소 안 됨(미배치, 계획에 없음)과 이유
   - 화면이 가를 것은 `hbs_project`가 정의한 갈래와 순수 계층(`hbs_doc`, `hbs_plan`의 키)이다. 보일 글은 준비된 사람 문구와 원문이다. `hbs_debug`의 빌린 타입을 화면이 가르거나 `{:?}`로 보이지 않아도 되게 한다(C2 결정 3과 같은 원칙).
   - 문구는 고정 어휘(`ux.md` 3절)를 쓴다. 시각·경과·누적 시간·완료·PASS·FAIL을 쓰지 않는다.
5. **breakpoint**
   - 문서마다 행 ID 집합을 모델이 메모리에 갖는다. 저장하지 않는다(설정·자동 저장 UI 상태가 아니다, `quality-rules.md` 2장·ST-1).
   - 켜고 끄기는 그 문서의 **현재 게시 stamp**와 행 ID로 요청한다(공유 선택의 Row 대상과 같은 짝, F9의 자리). stamp가 현재가 아니면 갈래와 문구로 거절하고 바꾸지 않는다.
   - 같은 Editor 계보에서는 편집·undo·redo를 넘어 같은 행 ID를 따른다. 행이 지워지면 집합에서 버리지 않는다(새 세션에서 계획에 없음으로 보인다).
   - 다시 읽기(새 Editor) 뒤에는 앞 계보의 행 ID를 새 문서의 행에 붙이지 않는다. 그 사실이 화면에 보인다. 문서를 닫으면 그 문서의 집합은 함께 놓는다.
   - 세션의 문서에서 바꾸면 세션에 바로 적용하고 해소가 다시 게시된다. 낡은 세션에서도 그 세션의 과거 계획에 대해서만 해소한다(`hbs_debug.md` 6절).
   - DBG-2가 같은 집합을 live 시작·교체(`start_debug`의 breakpoints, `request_debug_breakpoints`)에 넘길 수 있게, 화면 밖 모델 코드가 문서별 행 ID 목록과 그 stamp를 읽을 수 있어야 한다. live 연결 자체는 하지 않는다.
6. **낡음**
   - 세션의 현재/낡음은 **세션 문서의 RevisionStamp 전체**(문서·Editor·revision)와 **공급 catalog 세대**로 판정한다. `hbs_debug`의 `observe_inputs`가 보는 revision 숫자만으로 정하지 않는다(문제 2: 다시 읽기는 r0부터 다시 시작한다).
   - 입력이 바뀐 **그때** 낡음이다. 새 계획의 계산이 끝나기를 기다리지 않는다. undo로 내용이 같아져도, 옛 입력으로 돌아와도 되살아나지 않는다.
   - 세션 문서가 닫히거나 프로젝트에서 빠지면 그 세션은 진행할 수 없고 이유가 보인다. 위치와 계획은 계속 읽을 수 있다.
   - 낡은 세션의 행 ID·위치를 지금 문서의 행으로 옮겨 쓰지 않는다. 화면이 그 차이를 알 수 있게 세션의 stamp를 함께 게시한다(결정 4).
7. **화면이 함께 보는 디버그 위치**
   - 패널과 세 뷰가 같은 엔터티를 관찰해 같은 세션·위치·breakpoint를 읽는다. 패널끼리 직접 이동을 지시하지 않는다(10.5절과 같은 원칙).
   - 디버그 위치는 공유 선택과 다른 상태다. 조작이 공유 선택을 바꾸지 않는다. `ux.md` 7절은 현재 위치를 선택과 다른 표시(행 전체 배경과 왼쪽 가장자리 표식)로 요구하고, F9는 "선택한 행"에 건다.
   - 뷰가 자기 문서에 그 위치를 그릴지 판단할 수 있어야 한다: 세션 문서의 정체성과 stamp, 현재/낡음.
   - live 위치(DBG-2)를 같은 자리에 더할 때 뷰가 깨지지 않게 할 꼴은 네가 정하고 보고서에 적는다. 쓰지 않는 갈래를 미리 만들지는 않는다(`AGENTS.md` 8절).
8. **비용**(PF-1·PF-3·PF-4)
   - 계획 복제, 세션 색인, 행 구분·gap 목록 준비는 백그라운드에서 한 번이다. 포그라운드는 준비된 값의 교체와 통지만 한다.
   - 조작 하나의 비용은 `hbs_debug`의 조작 비용(위치 O(1), 이동 O(log b), 건너뛴 슬롯 O(log n + k))에 게시 복사를 더한 것이다. 조작마다 문서 크기에 비례하는 복사를 하지 않는다.
   - 문서 게시마다 낡음 판정은 stamp·세대 비교뿐이다. 매 게시마다 catalog 전체나 계획을 비교하지 않는다.
   - 타이머·폴링이 없다. 시작과 조작은 사용자 동작에서만 온다.
9. **접점 문서**
   - 접점 2 문서의 파일 끝에 새 절 하나를 더한다(번호는 그때의 다음 번호). 자리·수명, 시작 조건과 문구, 조작과 게시 값, breakpoint 규칙, 낡음 판정, 화면이 가를 갈래와 가르지 않을 타입, 비용, 소비자가 가정하면 안 되는 것을 담는다.
   - 다른 절은 건드리지 않는다. `hbs_debug.md`도 고치지 않는다.
10. **담당과 리뷰.** 담당은 dev-a(코어·연동 트랙)다. 리뷰는 reviewer-hbstudio-1이고 깊이는 전체다(새 모델 표면, 낡음 판정, 행 ID 계보). 초안을 쓴 reviewer-hbstudio-3은 리뷰하지 않는다.

## 필독

- `AGENTS.md`(Instruction-Rev 13): 2절, 4절 규칙 4, 8절, 9절
- `docs\03_슬롯_시간_증거_표시.md` §1~§6(계획 재생의 순서·관측·대기·슬롯 끝의 근거)
- `docs\spec\requirements.md` DBG-1~3과 그 아래 197~199행, AC-3.5. `docs\spec\ux.md` 2절(패널 표), 3절(고정 어휘), 7절(방식 표, 키 표, 계획 재생 규칙, 7.1)
- `docs\architecture\overview.md` 7장(10 선택은 공유 상태), 8장 "디버거"
- `docs\architecture\quality-rules.md` PF-1·PF-3·PF-4, FB-5, ST-1, TS-1
- `docs\interfaces\hbs_debug.md` 1~9절(10절 live는 참고)
- `docs\interfaces\hbs_project.md` 10.1·10.2·10.4·10.5절, 16절(live의 breakpoint 입력, 참고)
- `docs\interfaces\hbs_doc.md`의 RowId·Revision 계보(6.3·6.4절)
- `crates\hbs_debug\src\session.rs`, `model.rs`, `fixtures\replay.rs`, `tests\contract.rs`
- `crates\hbs_project\src\derived.rs`, `selection.rs`, `service.rs`(Project), `workspace.rs`, `revision.rs`, `run\debug.rs`(빌린 이유를 소유 값으로 옮긴 예)

## 제약

### 수정 가능 경로
- crates/hbs_project/src/replay.rs (새 모듈. 계획 재생과 breakpoint)
- crates/hbs_project/src/replay/** (나눈다면)
- crates/hbs_project/src/lib.rs (모듈 선언 한 줄)
- crates/hbs_project/src/service.rs (Project가 새 엔터티를 소유하고 돌려주는 자리와 문서 게시·닫기를 그 엔터티에 잇는 줄만)
- crates/hbs_project/fixtures/replay.rs (새 공유 fixture)
- crates/hbs_project/tests/replay_*.rs (새 소비자 시험)
- docs/interfaces/hbs_project.md

### 이번에 허용하는 보호 경로
- docs/interfaces/hbs_project.md (파일 끝의 새 절 하나만. 다른 절은 건드리지 않는다)

### 접점
- 쓰는 접점: 접점 8(`hbs_debug` 계획 재생 2~7절), 접점 2(파생 10.4절, 공유 선택 10.5절, Workspace·Project 10.1·11절), 접점 1(`hbs_doc`의 RowId·Revision), 접점 6(`hbs_plan`의 Plan·SlotKey·CatalogInput)
- 제안할 접점: 접점 2의 계획 재생·breakpoint·디버그 위치(새 절). DBG-1b·DBG-1c·DBG-2가 쓴다

### 승인된 의존성 변경
- 없음. 매니페스트와 lock은 바꾸지 않는다.
- 대조한 것(main): `hbs_project`의 일반 의존에 `hbs_debug`·`hbs_plan`·`hbs_doc`·`hbs_catalog`가 이미 있다. dev 의존(gpui `test-support`, `futures` `executor`)으로 소비자 시험이 돈다.

### 범위 밖
- 화면(DBG-1b·DBG-1c), 키 등록과 세션 밖 키 동작(조립 차수)
- live 디버그의 시작·제어·위치(DBG-2), 관찰 방식
- 형식 문서(.hbtc)의 계획 재생과 형식 원천 위치 연결. 이번에는 이유와 함께 시작 불가다.
- breakpoint 저장과 앱을 다시 연 뒤의 복원
- `hbs_debug`·`hbs_plan`의 변경(예: Analysis의 계획을 Arc로 바꾸기). 필요하면 보고서에 요청한다.

### 그 밖의 제약
- **기존 시험**: `hbs_project`의 기존 시험과 `hbs_debug`의 시험이 뜻을 바꾸지 않고 통과한다. `Project::new`의 꼴을 바꾸지 않는다.
- **소비자 시험의 경계**: 공개 표면과 공유 fixture만 쓴다. fixture로 상태를 만드는 줄 밖에서 `hbs_debug`의 빌린 타입을 가르지 않고 `{:?}`를 쓰지 않는다. 소비자 시험과 fixture에 `hbs_rpc`·`hbs_hilbench` 글자가 없다.
- **프로세스·시각**: hilbench, 대역, 네트워크를 쓰지 않는다. sleep을 쓰지 않는다(TS-1).
- **사용자 정보**: 시험 문서는 명백한 가짜다(`FAKE` 명령, 가짜 경로). 파일이 필요하면 `target\` 아래 가짜 자리를 쓰고 지운다(TS-12).
- **빌드**: gate는 그대로(`-j 2`), gate 밖에서 직접 돌리는 cargo도 `-j 2`다. cargo는 한 번에 하나다. gate와 시험은 PowerShell 도구에서 직접 돌린다.
- 엔터티·타입·메서드의 꼴과 시험 설계는 네가 정한다. 아래 수용 기준은 관찰되는 결과만 말한다.

## 수용 기준

1. **경계**
   - 변경은 수정 가능 경로뿐이다. 매니페스트·lock이 그대로다.
   - 접점 문서는 파일 끝의 새 절만 바뀐다.
   - 뷰 패키지와 `hbs_debug`·`hbs_plan`이 그대로다(리뷰어가 diff로 확인).
   - 소비자 시험과 fixture에 `hbs_rpc`·`hbs_hilbench` 글자와 `{:?}`가 없다(리뷰어가 grep으로 확인).
2. **닿는 길**(결정 2·7): 소비자 시험이 Workspace만 들고 Project를 거쳐 재생 엔터티에 닿는다. 두 관찰자(두 번의 관찰 등록)가 같은 세션·위치·breakpoint를 읽는다. 조작이 공유 선택을 바꾸지 않는다.
3. **시작**(결정 3)
   - 시작 거절의 갈래마다(프로젝트 없음, 보이는 문서 없음, 형식 문서, 계획 아직 없음, 계획 갱신 중) 그 상태를 만든 장면에서 갈래와 비어 있지 않은 서로 다른 문구를 단정한다. 세션이 생기지 않는다.
   - 계획 구조 오류는 제품 경로로 만들 수 없으면 크레이트 안 시험에서 값을 직접 만들어 문구를 확인한다.
   - 걸을 슬롯이 없는 문서(머리만, 모든 행이 미배치)에서 세션이 계획 끝에서 시작하고, 진행 불가 이유와 자리를 정하지 못한 행·원인이 보인다.
   - 시작 동안 문서를 편집하면 생긴 세션이 낡음으로 보인다.
4. **조작**(결정 4). `hbs_debug`의 공유 fixture 문서(`fixtures\replay.rs`의 `DOCUMENT`) 또는 같은 성질의 가짜 문서로 확인한다.
   - step in·step over·step out·continue의 차례가 `ux.md` 7절 키 표의 계획 재생 열대로 도착 위치를 낸다. 기대값은 문서 03 §1(실행 순서: TC# → Sequence, Action은 파일 순서)에서 손으로 정하고 시험 옆에 근거 줄을 적는다.
   - pause는 늘 불가이고 이유 문구가 있다. 계획 끝에서 진행 조작이 불가이고 이유가 있다. 불가능한 조작 뒤 위치가 그대로다.
   - 위치마다 출처 "계획"이 보인다. Expect 행에는 걸음이 서지 않고 그 슬롯의 관측 목록에 있다.
   - 같은 위치의 breakpoint 둘에 멈추면 둘 다 보인다. 미확정 슬롯을 건너뛰면 그 슬롯과 원래 이유가 보인다.
   - 어떤 게시 문구에도 시각·경과·완료·PASS·FAIL이 없다.
5. **breakpoint**(결정 5)
   - 현재 stamp로 켜고 끄면 문서의 집합과 (세션이 있으면) 해소가 바로 바뀐다. 지난 stamp로 요청하면 거절 갈래·문구가 보이고 집합이 그대로다.
   - 해소 다섯 갈래(명령, 슬롯 경계-관측, 슬롯 경계-순서 미확정, 미배치, 계획에 없음)가 각 장면에서 이유와 함께 보인다.
   - 위에 행을 삽입해도 같은 행 ID를 따른다. 행을 지운 뒤 새 세션에서 계획에 없음이고, undo 뒤 새 세션에서 다시 해소된다.
   - 다시 읽기 뒤 앞 계보의 breakpoint가 새 문서의 같은 번호 행에 해소되지 않고, 그 사실이 보인다.
6. **낡음**(결정 6)
   - 편집 한 번에 계산 완료를 기다리지 않고 낡음이다. undo로 같은 내용이 되어도 낡음이다.
   - **r0에서 시작한 세션이 다시 읽기(같은 바이트여도) 뒤 낡음이다.**
   - 다른 catalog Arc를 공급하면 낡음이다.
   - 낡은 세션에서 진행 조작이 불가(이유: 낡음)이고 stop은 된다. 위치는 읽힌다. 스스로 다시 시작하지 않는다.
   - 세션 문서를 닫으면 진행 불가와 이유가 보인다.
7. **프로젝트 교체**: 교체 뒤 이전 세션·breakpoint가 보이지 않는다. 시작 중에 교체하면 늦게 끝난 시작이 새 프로젝트에 세션을 만들지 않는다.
8. **비용**(결정 8)
   - 계획 복제와 색인이 백그라운드에서 한 번이다(리뷰어가 코드로 확인). 조작과 breakpoint 토글이 문서 크기에 비례하는 복사를 하지 않는다.
   - 1만 행 가짜 문서에서 세션을 시작하고 조작 여러 번을 해도 행 구분 목록 같은 큰 준비 값이 같은 Arc로 남는다(꼴이 다르면 같은 수준의 관찰로).
   - 유휴에서 가짜 시각을 진행해도 게시가 늘지 않는다.
9. **문서와 보고**
   - 새 절이 결정 2~8을 담는다.
   - 보고서에 적을 것
     - 엔터티와 스냅샷의 꼴과 이유, 화면이 가를 갈래와 문구 표(근거: `ux.md` 7절, `hbs_debug.md` 4~6절)
     - 낡음 판정을 어떻게 했는지(stamp 전체·catalog 세대, 입력이 바뀐 그때)
     - breakpoint 계보 규칙과 다시 읽기·닫기 때의 동작
     - DBG-1b·DBG-1c가 빌릴 곳(패널의 조작·이유·결과, 뷰의 위치·breakpoint 표식 판단 자료)
     - DBG-2가 live를 같은 자리에 더할 길
     - 시험의 수와 시간, gate의 시간
   - gate가 통과한다. 커밋된 변경은 "수정 가능 경로"의 파일뿐이다.

## 추측 금지

- 걸음을 시간·명령 시작/완료·증거 확보·판정으로 쓰지 않는다. 슬롯 끝을 관측 창의 끝으로, 계획 끝을 완전한 실행 경로로 쓰지 않는다(`hbs_debug.md` 7절).
- 계획 재생을 hilbench의 실제 실행 순서로 쓰지 않는다. 진행 JSON은 슬롯 위치다(문서 03 §6, HC-101).
- 다른 Editor 계보의 같은 번호 행 ID나 revision을 같은 것으로 쓰지 않는다(`hbs_doc.md`, `hbs_debug.md` 2절).
- 명령 이름으로 분류나 시간 의미를 짐작하지 않는다(문서 03 §3). 분류 미확정은 미확정으로 남긴다.
- 계획 재생을 live 제어의 대신으로 쓰지 않는다. live가 없을 때 재생으로 바꿔 보이지 않는다(`hbs_project.md` 16.5절의 금지).

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T123-replay-model\report-r1.md (형식: docs\process\workflow.md 5.2)
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T123-replay-model\brief.md`
- 창의 마지막 줄: `REPORT T123 r1 <커밋> gate=PASS|FAIL`
