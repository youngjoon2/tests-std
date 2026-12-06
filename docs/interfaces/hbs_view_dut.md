# DUT 프로필 쪽

## 38.3 문서와 비교

프로필의 표시 기준은 열린 문서 ID와 판, 그 판의 해석 트리와 상속을 푼 프로필이다. 레일과 한계의 유효 값, 단위, 상속한 프로필 이름을 행으로 보인다. 그 뒤에 역할마다 그 선언의 행이 선다(`ProfileFields::limits`의 `role_rows`, `ux.md` 2.1의 「레일, 한계, 역할」): `role.<이름>.type`, 선언이 있으면 `feeds`, `switches`, `safe`, `needs`, `limits.<종류>`, `flash_regions`이고, 상속한 역할이면 그 프로필 이름이 붙는다. `needs`와 `flash_regions`의 행은 보이기만 하고 바이트 범위가 없다. 상위 파일에만 있는 값에는 현재 문서의 바이트 범위를 부여하지 않는다. 파생 비용은 해석하는 쪽에서 부담하며 그리는 동안에는 보이는 행만 읽는다.

수량 편집은 원래 차원으로 제한한다. 문서 판이 바뀌면 이전 범위로 패치를 쓸 수 없다. 안전 항목을 편집할 때마다 Station의 최신 관찰을 확인한다. 벤치 요청이 진행 중이거나 현재 상태를 확인할 수 없거나 무장되었으면 읽기 전용이다. 입력 확정은 같은 문서의 버퍼에 단일 되돌리기 단계를 만든다. 디스크 쓰기는 명시적인 저장 동작이며 완료와 실패는 문서 서비스의 사건을 따른다. 저장 실패 후 수정 중인 내용과 디스크 원본을 구분한다.

### 38.3.1 새 프로젝트 마법사 (꾸러미 FX-NEWPRJ, 판정 96 물결 3, FR-GAP-3)

DUT 프로필 쪽은 이미 적힌 값만 고친다. 장비 없이 시뮬레이션으로 시작하는 새 보드의 프로필, 모델, 프로젝트 파일, 시작 테스트를 만드는 길은 `NewProjectWizard`다(UC-7.8 흐름 1~2, DUT-5). 환영 쪽과 팔레트의 `새 프로젝트`가 연다(`hbs_view_welcome.md` 38.4.1, `hbstudio.md` 49.22.1). 짓기와 쓰기는 `hbs_workspace.md` 27.3.2다.

```rust
pub struct NewProjectWizard;   // + Render, Focusable, EventEmitter<NewProjectEvent>
impl NewProjectWizard {
    pub fn new(registries: Entity<Registries>, folder: &Path, look: Entity<UiAppearance>, window: &mut Window, cx: &mut Context<Self>) -> Self;
    pub fn step(&self) -> NewProjectStep;
    pub fn input(&self, field: NewProjectField) -> Entity<TextInput>;
    pub fn picker(&self, field: NewProjectField) -> Option<Entity<ComboBox>>;
    pub fn offers(&self, field: NewProjectField, cx: &App) -> Vec<NewProjectOffer>;
    pub fn message(&self, cx: &App) -> &str;   // 창의 언어로
    pub fn roles(&self) -> &[NewProjectRole];
    pub fn limits(&self) -> &[NewProjectLimit];
    pub fn files(&self) -> Option<&NewProjectFiles>;
    pub fn next(&mut self, window: &mut Window, cx: &mut Context<Self>);
    pub fn back_to(&mut self, step: NewProjectStep, window: &mut Window, cx: &mut Context<Self>);
    pub fn act(&mut self, act: NewProjectAct, window: &mut Window, cx: &mut Context<Self>);
    pub fn act_reason(&self, act: NewProjectAct, cx: &App) -> Option<&'static str>;
    // add_role, remove_role, apply_limit, remove_limit, create: 단추가 부르는 것
}
pub enum NewProjectEvent { Cancel, Created(CreatedProject) }
pub enum NewProjectStep { Place, Profile, Roles, Limits, Confirm }
pub enum NewProjectField { Folder, Project, Dut, Role, Type, Safe, LimitRole, LimitKind, Min, Max }
pub enum NewProjectAct { Back, Next, AddRole, RemoveRole, ApplyLimit, RemoveLimit, Create, Close }
pub struct NewProjectOffer { pub name: String, pub detail: Option<String>, pub refused: Option<String> }
```

- **단계.** 한 단계씩 보인다: 1 폴더와 프로젝트 이름 → 2 DUT 프로필 → 3 역할 → 4 한계 → 5 확인과 만들기. 맨 위의 단계 줄(`new-project-step-{n}`, `{n} {단계}`)은 앞 단계로만 가고, 뒤 단계는 `쓸 수 없음(앞 단계를 먼저 마쳐야 함)`이다. 앞으로는 [다음]만 간다. 벤치 설정 마법사(FX-WIZ)와 같은 꼴이다.
- **고르는 칸.** 장비 타입, 안전 위치, 한계의 역할, 한계 종류는 키트의 콤보박스다(`NewProjectField::picks`). 목록은 선언에서만 짓는다: 레지스트리의 타입(`new_project_types`, 새 프로젝트가 쓸 수 없는 타입은 그 이유로 꺼짐, 세부는 타입의 `title`), 고른 타입의 안전 위치(기본 위치의 세부는 `기본`), 추가한 역할(세부는 타입), 그 역할 타입의 한계 종류(세부 `한계 종류 · {타입}`). 칸의 글로 찾고(ASCII 대소문자 무시, 찾은 부분 표시) Down·Enter로 고른다. 목록은 칸의 글이나 앞의 선택이 바뀔 때 짓고 render에서 짓지 않는다. 폴더, 프로젝트 이름, DUT 프로필 이름, 역할 이름, 최소·최대값은 사람이 적는 글 칸이다. 폴더 칸은 조립이 시스템 폴더 창에서 고른 폴더로 채운다.
- **그 단계에서 거부.** 목록에 없는 값과 꼴이 틀린 이름은 `{칸} · 쓸 수 없음({이유})`로 거부되고 단계에 남는다.
  - 1: 이름 꼴(`이름 형식: 글자, 숫자, _이고 숫자로 시작하지 않음`), 그다음 배경 실행기에서 자리(`new_project_place`: 절대 경로, 폴더가 있음, `<폴더>\<이름>`이 없거나 비어 있음). 아무것도 쓰지 않는다.
  - 2: DUT 프로필 이름의 꼴.
  - 3: [역할 추가]가 역할 이름의 꼴, 레지스트리가 선언한 타입(`레지스트리가 선언한 타입이 아님`)과 그 타입의 쓸 수 없는 이유, 안전 위치(`안전 위치 필요: 타입에 기본 위치가 없음`, `타입이 선언하지 않은 안전 위치 {s}`)를 본다. 같은 이름의 역할은 바뀐다(타입이 바뀌면 그 역할의 한계가 빠진다). [역할 빼기]는 이름 칸의 역할과 그 한계를 뺀다. [다음]은 쓰기 함수의 짓기(`NewProject::compose`)를 배경 실행기에서 돌려 본다: 역할이 없거나 시작 테스트에 판정 줄이 없으면 그 이유로 거부한다.
  - 4: [한계 적용]이 한계의 역할(`추가한 역할이 아님`), 그 타입의 한계 종류(`타입이 선언하지 않은 한계 종류 {k}`), 최대값(`값과 단위 필요`)을 본 뒤 그 한계를 더한 초안을 짓기로 돌려 본다: 단위 표가 읽지 못하는 값과 단위, 최소가 최대보다 큰 한계는 `<dut>.dut.toml · <복호기의 글>`로 거부되고 한계는 더해지지 않는다. 같은 역할·종류의 한계는 바뀐다. [한계 빼기]. 한계는 없어도 된다. [다음]이 짓기를 돌리고 그 파일을 마지막 단계에 쥔다.
  - 5: 프로젝트 폴더와 쓸 파일의 이름, 역할과 한계의 줄을 보인다. [만들기]만 쓴다(`create_new_project`, 배경 실행기). 쓰는 동안 고정 어휘의 `저장 중`이고 닫기와 Escape는 `쓸 수 없음(저장 중)`이다. 만들면 `저장됨 · {폴더}`와 `Created`, 못 만들면 `저장하지 못함 · {이유}`(벤치 설정 마법사의 쓰기와 같은 꼴)이고 단계에 남는다.
- **뒤로 가도 값이 남는다.** 칸마다 입력 하나를 마법사가 쥐고, 추가한 역할과 한계도 쥔다. 앞 단계로 가면 돌던 확인의 답은 버린다. 레지스트리가 바뀌면 처음 단계로 돌아가고 글과 역할·한계는 남는다(다시 [다음]을 지날 때 새로 대어 본다).
- **숨은 저장 없음.** 1~4 단계는 아무것도 쓰지 않는다. 마지막 단계의 [만들기]만 쓴다.
- **두 언어.** 화면 글은 모두 두 언어의 짝이다. 상태 낱말은 고정 어휘의 `쓸 수 없음(이유)`, `저장 중`, `저장됨`만 쓴다(레지스트리를 기다리면 다른 뷰와 같은 `쓸 수 없음(레지스트리 준비 중)`). 새 상태 낱말은 없다. 쓰는 파일의 바이트는 화면 언어를 따르지 않는다.
- Escape는 목록이 닫힌 칸에서도 마법사를 닫는다(목록이 열렸으면 목록만 닫는다). 쓰지 않는다.
- 시험: `hbstudio`의 `fx_newprj::a_new_project_is_written_opened_checked_and_run_in_simulation`(다섯 단계를 끝까지, 키보드로 고른 타입), `fx_newprj::steps::each_step_refuses_what_the_declarations_do_not_hold_and_writes_nothing`(단계마다의 거부와 목록, 뒤로 가기, Escape).

## 꾸러미 FX-UI1b (물결 2)

시험은 `hbstudio`의 `fx_ui1b::fields`다.

- **행을 비우지 않음**(FR-UXA-42). 값을 쓰면 행이 그대로 남고 고른 항목도 남는다. 문서가 닫히거나 레지스트리를 읽을 수 없을 때만 행을 비운다.
- **고칠 수 없는 행**(FR-UXA-18). 이 파일이 가진 값이 아닌 행(물려받은 값, 읽기만 하는 목록)을 고르면 `쓸 수 없음(이 파일이 가진 값이 아님)`이다. 고칠 수 있는 행을 고르면 입력 칸이 포커스를 받는다.
- **단추의 이유**(FR-UXA-18). [되돌리기], [다시 하기], [저장]은 `쓸 수 없음({이유})`로 꺼진 모양이다(`form_reasons_in`). 누르면 그 이유가 메시지다.
- **레지스트리**(FR-UXA-26). 레지스트리가 아직 준비되지 않았으면 `쓸 수 없음(레지스트리 준비 중)`이다(벤치 쪽과 같은 글).
- `selected()`와 `message(cx)`는 고른 항목과 창의 언어로 된 지금의 메시지다. 사건(누름, 저장 실패, 편집 거절)이 남긴 메시지는 두 언어로 쥐고, 언어를 바꿔도 지워지지 않고 새 언어로 보인다(리뷰 I9, ACC-7.25). 새 프로젝트 마법사의 상태 줄도 그렇다.

## AI 조작: 칸을 채워 여는 마법사 (계약 59의 3.2, 꾸러미 AIC-P)

- `NewProjectWizard::fill_names(project, profile, window, cx)`: AI 조작 `new_project`가 연 마법사에 1단계의 프로젝트 이름과 2단계의 DUT 프로필 이름을 채운다(폴더는 `new`가 채운다). 마법사는 1단계에 남고 아무것도 검사하지 않는다: 사람의 [다음]이 사람이 적은 글처럼 칸을 본다. 칸이 받지 않는 글은 칸에 들지 않고 상태 줄이 그 까닭을 말한다(폴더와 같다). 3·4단계와 [만들기]는 사람이 한다.
- 시험: `hbstudio`의 `tests/aic_p`(`wizard::the_wizard_opens_with_its_first_fields_and_its_close_does_not_perform`)가 단계와 칸 셋의 값을 본다.

## 내용 화면 배치 (UIX-B)

프로필 항목은 문서 명령 아래의 구역에 표시한다. 편집 가능한 로컬 항목을 고르면 입력을 열고 읽기 전용 상태의 사유는 기존 위치에서 보인다.

## 소유자 리뷰 회차의 표시

도구 줄에는 문서 이름과 원본 경로 툴팁이 있다. 현재 프로필의 출처는 항목 구역에서 한 번만 밝힌다. 상속한 값과 저장본에서 바뀐 값은 각각의 원본과 함께 표시한다.

프로필의 키와 값은 고정 높이로 가상화한 두 칸이다. 값은 내용 글꼴로 표시한다. Enter나 두 번 누르기로 편집하고 Ctrl+C는 선택한 키와 표시 값을 함께 복사한다.

조립은 `DutView::editor_toolbar`에 문서 경로를 넘겨 경로 및 열기·되돌리기·다시하기·저장을 셸의 하위 보기 선택과 같은 도구 줄에 놓는다.

폼의 속성명은 흐린 글이며 값들은 같은 열에서 시작한다.

## 꾸러미 FU3-UI: 폼의 키 칸

키 칸은 견본의 `.sect-r` 130 DIP 이상이고, 보이는 행 가운데 가장 긴 키만큼 넓다(행의 45% 안). 가장 긴 키의 폭은 행을 지을 때 그 행들과 함께 배경에서 UI 글꼴 본문 크기로 잰다(`Comparison::widest_key`). 화면 언어나 글꼴 크기가 바뀌면 다시 잰다. 앞에는 130 DIP로 고정이라 `role.probe.flash_region…`처럼 긴 키가 잘리고 값 칸은 비어 있었다. 전체 키는 여전히 툴팁에도 있다. 시험: `tests/fields/layout.rs`의 `a_long_profile_key_is_drawn_whole_and_short_keys_keep_the_mocks_column`.

## 꾸러미 BB3-FIX-UI: 새 프로젝트 마법사의 막대 (BB3-UI F1)

- 마법사의 단계가 그 창보다 높으면 폼이 세로로 넘기고 키트의 막대가 폼 위에 보인다(`ux.md` 4절, J57). `NewProjectWizard::scrollbar_frame()`이 마지막 paint의 막대다(단계가 들면 `None`). 시험: `hbstudio`의 `tests/fx_newprj/steps.rs`의 `a_step_taller_than_its_window_shows_the_kit_bar`.

## 꾸러미 UXR-VIS: 치수

- 간격과 높이는 키트의 이름 붙은 단계이고(`hbs_ui.md`의 「꾸러미 UXR-VIS」), 크레이트의 단위 시험 `dimension_literals`가 리터럴이 없음을 본다. 남은 치수는 이름 붙은 상수(폭, 목록·대화상자 높이, 표지의 모양)이고 그 시험의 예외 목록에 이유와 함께 있다.
- 프로필 항목 행의 글은 구역 안쪽(`section_text_inset`)에서 시작하고 키 칸의 최소 폭은 `KeyWidth::Wide`(128)다.
