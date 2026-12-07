# 접점 49: 설정 창 (`hbs_view_settings`)

계약 49(첫 실행 가능한 앱)의 세 크레이트 가운데 설정 창의 내용을 그리는 뷰의 설명 문서다. 나머지 둘은 `hbs_view_explorer.md`와 `hbstudio.md`에 있다. 구현과 시험은 `crates/hbs_view_settings/`에 있다.

- 크레이트: `hbs_view_settings`. UI 계층의 뷰다(설계 11장, `tools/policy/layers.json`의 `sets.views`). 일반 의존은 `gpui`, `hbs_ui`, `hbs_workspace`다. 시험에서만 `gpui`의 `test-support`, `hbs_ui`와 `hbs_workspace`의 `fixtures`, `hbs_testkit`을 쓴다. 자기 `fixtures` 기능은 없다(49.12). 새 외부 크레이트는 없다.
- 하는 일: 작업공간의 `Settings`가 내는 스냅샷을 둘째 창의 내용으로 그린다. 왼쪽에 범주 둘, 오른쪽에 그 범주의 항목, 위에 배너, 검색 칸이 있다. 컨트롤을 바꾸면 그 자리에서 `Settings::set`이나 `reset`을 부른다. 배너의 `다시 읽기`는 `Settings::reload`를 부른다.
- 하지 않는 일: 설정 파일을 읽거나 쓰지 않는다(작업공간의 일이다). 모양(테마, 글꼴)을 스스로 바꾸지 않는다(조립이 설정의 사건으로 모든 창에 적용한다, 계획 7.4의 8). 창을 열거나 닫지 않는다. 등록하지 않고, 셸의 항목과 다른 뷰를 부르지 않는다(계획 G-8). 파일을 문서로 열지 않는다(사건으로 조립에 청한다).
- 상태: 꾸러미 S2-CGc1(계약 49의 행 c1)이 표면, 표, 키, 문구와 문구 함수, 기록의 꼴, 시험 틀을 썼다. 꾸러미 S2-G6이 본문을 썼다(49.13): 이 크레이트에는 단계 표지가 없다. S2-G6이 정한 읽기는 49.15에 있다.
- 표기. **[출발점]**은 계획이 "[ours]"로 적은 값이거나 이 계약이 정한 값이다: 설계, `ux.md`, 참고서가 정하지 않았다. Zed의 사실이 아니고 소유자 화면 확인표 1차에 오른다(`ux.md` 12절). "참고서 §N"은 `zed-reference.md`의 절이다. "계획"은 꾸러미 S2-CG의 `plan.md`이고 "결정"은 그 `decisions.md`다.

## 49.1 근거와 구현의 자리

| 이 문서의 내용 | 온 곳 |
|---|---|
| 설정 화면의 규칙 전부(범주, 항목, 검색, 컨트롤, 배너, 바로 저장, 경로 항목, 깨진 파일, 모르는 키). 이 계약은 그것이 열어 둔 것만 더한다 | `ux.md` 11절(계획 7.3의 1) |
| 둘째 창, 왼쪽 범주와 오른쪽 항목, 검색 칸, 컨트롤 종류, 키, 기본값으로 | 참고서 §3.2, §3.5 |
| 설정 열한 개의 이름, 비었을 때, 적용 | `quality-rules.md` 2장(ST 표, ST-6), 3장 FB의 예외 |
| 표면의 꼴, 동작, 사례 목록 | 계획 7.1절, 7.3절, 0절의 G-1~G-16, 8절, 10.1~10.2절, 11절의 OD-17, OD-38, OD-42 |
| 설정 서비스의 스냅샷, 상태, 읽기, 쓰기 | `hbs_workspace.md` 27.7절(행 a), 계획 4.3절의 29~34(행 a2의 쓰기) |
| 상태 낱말, 메시지, `쓸 수 없음(이유)`, `이 버전이 모르는 값` | `ux.md` 3절, `quality-rules.md` FB-2, FB-5 |
| 키의 등록 의무 | `hbs_ui.md` T058 "키와 호출자의 등록 의무" |
| 단계 표지를 보는 시험의 자리 | 결정 9절 |

| 무엇 | 소스(`crates/hbs_view_settings/src/`) | 시험(`tests/hbs_view_settings.rs`의 모듈) |
|---|---|---|
| 범주, 컨트롤, 항목 표 | `items.rs` | `surface/items.rs` |
| 키와 그 등록 | `keymap.rs` | `surface/keys.rs` |
| 고정 문구와 문구 함수, 받지 않은 값 | `text.rs` | `surface/text.rs` |
| 기록의 꼴, 줄과 배너의 아이콘 | `frame.rs` | `surface/view.rs`, `settings`(S2-G6) |
| 그릴 것의 준비: 스냅샷과 컨트롤의 상태에서 배너, 항목의 칸, 꺼짐, 단추, 줄, 보낼 값 | `prepare.rs`(S2-G6) | `settings` |
| 뷰, 서비스, 사건 | `view.rs` | `surface/view.rs`, `settings`(S2-G6) |
| 시험 틀 | | `support`(그 시험은 `support/tests.rs`) |

## 49.2 표면

값 타입은 따로 적지 않으면 `Clone, Debug, PartialEq, Eq`다. `SettingKey`, `SettingFault`, `PathReason`, `PathUse`, `WriteRefusal`, `IoFailure`, `FolderError`, `Settings`는 `hbs_workspace`의 것이고 `Icon`, `UiAppearance`, `Theme`은 `hbs_ui`의 것이다.

```rust
// 범주와 항목(items.rs)
pub enum SettingsCategory { Appearance, Agents, Keyboard }                         // + Copy, Hash. Keyboard: KEY-G2
pub const SETTINGS_CATEGORIES: [(SettingsCategory, UiPhrase); 3];                 // Appearance / 모양, Agents / 에이전트, Keyboard / 키보드
pub enum SettingsControl { Mode, Depth, Language, FontSize, Path, Toggle }                // + Copy, Hash. Toggle: 설정 11(AIC-S)
pub struct SettingsItem { pub key: SettingKey, pub category: SettingsCategory, pub control: SettingsControl,
    pub label: &'static str, english_label: &'static str, english_note: &'static str,
    pub note: &'static str }                                                      // + Copy. 비공개 필드 둘이 있어 크레이트 밖에서는
                                                                                  // 구조체 식으로 짓지 못한다(항목은 SETTINGS_ITEMS, settings_item)
pub const SETTINGS_ITEMS: [SettingsItem; 11];                                      // 창의 차례
impl SettingsItem { pub fn label_in(&self, language: hbs_ui::UiLanguage) -> &'static str; pub fn note_in(&self, language: hbs_ui::UiLanguage) -> &'static str;
    pub const fn name(&self) -> hbs_ui::UiPhrase; }                               // name: 두 언어의 이름
pub fn settings_item(key: SettingKey) -> &'static SettingsItem;
// AI 조작 `set_setting`이 받는 모양 설정 넷(AIC-S, 「설정 11」)
pub enum AppearanceSetting { Language, ThemeMode, UiFontSize, ContentFontSize }   // + Copy, Hash
pub const APPEARANCE_SETTINGS: [AppearanceSetting; 4];                             // 범주 모양의 차례
impl AppearanceSetting { pub const fn key(self) -> SettingKey; pub const fn of(key: SettingKey) -> Option<AppearanceSetting>;
    pub fn item(self) -> &'static SettingsItem; }

// 키(keymap.rs)
actions!(hbs_view_settings, [FocusSearch, Close]);
pub enum SettingsAction { FocusSearch, Close }                                     // + Copy, Hash
pub const SETTINGS_CONTEXT: &str = "HbsSettings";
pub const SETTINGS_SEARCH_KEYMAP: [(&str, SettingsAction); 3];                    // ctrl-f, escape, ctrl-w
pub fn install_keymap(cx: &mut App);

// 문구(text.rs). 상수 열여덟은 49.4의 표
pub enum FieldRefusal { Invalid(SettingFault), FileNotUsable, Other(SharedString) }
pub fn unavailable_in(lang: hbs_ui::UiLanguage, reason: &str) -> String;                                        // 쓸 수 없음(reason)
pub fn field_failure_text(field: &str, kit: &str) -> String;                        // S2-RF-G(49.16)
pub fn fault_text_in(lang: hbs_ui::UiLanguage, fault: &SettingFault) -> String;
pub fn invalid_text_in(lang: hbs_ui::UiLanguage, raw: &str, fault: &SettingFault) -> String;
pub fn refused_text_in(lang: hbs_ui::UiLanguage, refusal: &FieldRefusal) -> String;
pub fn path_reason_text_in(lang: hbs_ui::UiLanguage, reason: &PathReason) -> String;
pub fn path_use_line_in(lang: hbs_ui::UiLanguage, path: &PathUse) -> Option<ItemLine>;
pub fn refusal_text_in(lang: hbs_ui::UiLanguage, refusal: &WriteRefusal) -> String;  pub fn not_stored_text_in(lang: hbs_ui::UiLanguage, refusal: &WriteRefusal) -> String;
pub fn broken_text_in(lang: hbs_ui::UiLanguage, position: Option<(u32, u32)>) -> String;  pub fn unreadable_text_in(lang: hbs_ui::UiLanguage, failure: &IoFailure) -> String;
pub fn too_large_text_in(lang: hbs_ui::UiLanguage, size: u64, limit: u64) -> String;  pub fn no_folder_text_in(lang: hbs_ui::UiLanguage, error: &FolderError) -> String;
pub fn invalid_banner_text_in(lang: hbs_ui::UiLanguage, keys: &[SettingKey]) -> String;  pub fn unknown_row_text(key: &str, raw: &str) -> String;

// 나눈 입력 검사(prepare.rs, AIC-S, 「설정 11」): 설정 창의 칸과 AI 조작 `set_setting`이 부르는 같은 함수
pub enum SettingChange { Set(SettingValue), Reset }
pub fn appearance_change(setting: AppearanceSetting, text: &str) -> Result<SettingChange, FieldRefusal>;
pub fn field_refusal(error: &SettingsError) -> FieldRefusal;
pub fn controls_unavailable_in(lang: hbs_ui::UiLanguage, file: &SettingsFile) -> Option<String>;   // 모든 컨트롤이 꺼진 이유(49.5)

// 기록(frame.rs)
pub struct SettingsFrame { pub categories: Vec<CategoryFrame>, pub query: SharedString, pub banners: Vec<BannerFrame>,
    pub items: Vec<ItemFrame>, pub empty: Option<SharedString>, pub unknown: Option<UnknownListFrame>,
    pub theme: Option<Theme>, pub metrics: Option<hbs_ui::metrics::UiMetrics> }   // + Default. theme: S2-RF-G(49.17). metrics: 49.18
pub struct CategoryFrame { pub category: SettingsCategory, pub label: SharedString, pub chosen: bool }
pub enum BannerKind { NotRead, FileNotUsable, ChangedOnDisk, InvalidValues }       // + Copy, Hash; const fn icon(self) -> Icon
pub enum BannerButton { OpenFile, Reload }                                         // + Copy, Hash
pub struct BannerFrame { pub kind: BannerKind, pub text: SharedString, pub detail: Option<SharedString>,
    pub excerpt: Option<SharedString>, pub button: Option<BannerButton> }
pub enum FieldFrame { Hidden, Empty { placeholder: Option<SharedString> }, Text(SharedString),
    Toggle { on: bool, text: SharedString } }                                      // Toggle: AIC-S. text: 항목의 이름(AIC-TGL)
pub enum ItemButton { StepDown, StepUp, Reset }                                    // + Copy, Hash
pub struct ItemButtonFrame { pub button: ItemButton, pub disabled: Option<SharedString> }
pub struct ItemFrame { pub key: SettingKey, pub control: SettingsControl, pub field: FieldFrame,
    pub disabled: Option<SharedString>, pub buttons: Vec<ItemButtonFrame>, pub lines: Vec<ItemLine> }
pub enum ItemLineKind { Invalid, DrawnWithDefault, TreatedAsOff, WithoutApproval, Refused, Writing, NotStored,
    PathChecking, PathUnavailable, NextAgent }                                     // TreatedAsOff, WithoutApproval: AIC-S
                                                                                   // + Copy, Hash; const fn icon(self) -> Icon
pub struct ItemLine { pub kind: ItemLineKind, pub text: SharedString }             // ItemLine::new(kind, text)
pub struct UnknownListFrame { pub count: usize, pub constructed: usize, pub rows: Vec<UnknownRowFrame> }   // + Default
pub struct UnknownRowFrame { pub index: usize, pub key: SharedString, pub raw: SharedString }

// 뷰(view.rs)
pub struct SettingsServices { pub settings: Entity<Settings> }                     // Clone
pub enum SettingsViewEvent { MakeSafe, CloseRequested, OpenFileRequested,
    FieldRejected([SharedString; 2]), RenderFailed([SharedString; 2]),
    KeysWrite(Vec<hbs_workspace::KeymapEdit>), KeyFileOpenRequested, KeysReloadRequested }
                                                                                   // + Hash. MakeSafe: [안전 상태로]를 누름(FX-SAFE3, 49.10). FieldRejected, RenderFailed: S2-RF-G(49.16). [영어, 한국어](S7-LANG2). 뒤의 셋: KEY-G2(「꾸러미 KEY-G2」)
pub struct SettingsView { /* 비공개 */ }                                            // Render + Focusable + EventEmitter<SettingsViewEvent>
impl SettingsView {
    pub fn new(services: SettingsServices, appearance: Entity<UiAppearance>, window: &mut Window, cx: &mut Context<Self>) -> Self;
    pub fn frame(&self, cx: &App) -> SettingsFrame;
    // 벤치 줄과 [안전 상태로](49.10, 「꾸러미 FX-UI1b (물결 2)」). 처음 부르기 전: 줄 없음, 아이콘 Info, 단추를 그리지 않음
    pub fn set_bench_status(&mut self, status: Option<SharedString>, cx: &mut Context<Self>);
    pub fn set_bench_status_style(&mut self, icon: Icon, tone: hbs_ui::StatusTone, cx: &mut Context<Self>);
    pub fn set_safety_unavailable(&mut self, reason: Option<SharedString>, cx: &mut Context<Self>);
    pub fn set_safety_drawn(&mut self, drawn: bool, window: &mut Window, cx: &mut Context<Self>);
}
```

- 계획 7.3의 스케치와 다른 곳은 49.14의 1~6이다.
- 문구 함수는 보이는 글만 만든다. 아무도 그 글로 갈래를 나누지 않는다(ER-1): 기록은 줄과 배너마다 종류를 글 옆에 둔다.

## 49.3 창과 배치

1. **둘째 창**(OD-17 (a), `ux.md` 11, 참고서 §3.2). 조립이 연다(계약 49의 `hbstudio.md`). 뷰는 창의 뿌리이고, 뿌리 요소가 키 문맥 `SETTINGS_CONTEXT`를 단다. 창의 모양 객체(`UiAppearance`)는 그 창의 것이고 뷰는 그것으로 그리기만 한다.
2. **열 때 다시 읽기.** `new`는 `Settings::reload`를 한 번 부른다(`ux.md` 11: "설정 화면을 열 때 읽는다", `hbs_workspace.md` 27.7의 2. 도는 읽기가 있으면 서비스가 합친다). 그 밖에는 읽기를 청하지 않는다. 폴링하지 않는다(PF-4).
3. **배치.** 설정은 주 창이 있는 디스플레이의 사용 가능 영역 가운데에 820×520 DIP로 열린다. 작은 화면에서는 그 영역에 맞춘다. 독립 창의 머리에 제목과 닫기를, 바닥에는 모델이 알려 준 벤치 상태와 기본 모양을 둔다. 바닥의 벤치 상태 이름·값과 기본값 안내는 모두 같은 흐린 보조 글이다. 상태 아이콘은 유지한다. 연결 전에도 벤치 모델의 상태가 보인다. 머리 아래에 배너(49.6), 그 아래 왼쪽 탐색 열에 돋보기 검색 칸과 범주 둘(`SETTINGS_CATEGORIES` 차례), 오른쪽 스크롤 열에 항목(49.5)과 모르는 키 목록(49.7)이 있다. 이 열의 내용이 넘치면 오른쪽 가장자리에 키트 세로 스크롤 막대가 나타난다. 휠과 막대로 마지막 항목까지 이동하는 동안 머리와 바닥은 제자리에 있다. 820×520 DIP의 +4에서도 단추 입체감의 네 선택지와 Reset은 왼쪽 설명 옆 한 줄에 놓인다. 범주는 왼쪽 정렬 행이며 고른 범주는 키트 선택 바탕과 1 DIP 포커스 테를 쓴다. 범주를 누르면 그 범주를 고르고 검색 칸을 비운다. 처음 고른 범주는 `모양`이다. UI 14에서 탐색 열은 220 DIP이고 안쪽 여백은 10 DIP다. 오른쪽 항목 열의 여백은 가로 18 DIP, 세로 14 DIP다. 이 치수와 열 사이의 간격은 UI 글꼴 크기에 비례하며 탐색 열은 사용 가능한 너비의 38%까지 쓴다.
4. **포커스.** `Focusable::focus_handle`은 검색 칸의 것이다. 조립이 창을 연 뒤 그 handle로 포커스를 준다 [출발점]. `Tab`과 `Shift+Tab`은 창의 `focus_scope` 안에서 보이는 차례로 돈다: 검색 칸, 범주 둘, 항목마다 컨트롤과 그 단추(`-`, `+`, `기본값으로`), 배너의 단추, 그리고 마지막에 모르는 키의 목록(49.7. 키트의 가상 목록은 tab stop이다. 코드의 비공개 상수 `TAB_UNKNOWN`, 49.15의 11) [출발점].
5. **스냅샷.** 뷰는 `SettingsEvent::Changed`를 구독하고(OD-15: `observe`가 아니다) 마지막 `Arc<SettingsSnapshot>`을 갖는다. 그리는 데 쓰는 값(항목의 칸, 줄, 단추, 배너)은 사건을 받을 때와 사용자의 입력을 받을 때 준비한다. render는 준비된 값을 그리기만 한다(PF-1). 항목은 열뿐이라 전경에서 준비해도 1 ms를 넘지 않는다. 모르는 키의 목록은 개수에 비례하므로 가상 목록이 보이는 행만 만든다(49.7).

## 49.4 문구, 아이콘

고정 문구(G-3: 상수와 시험의 사본, 근거 시험). "온 곳"이 `ux.md`인 것은 그 글자 그대로이고 시험이 그 절에서 찾는다.

| 상수 | 글 | 쓰는 곳 | 온 곳 |
|---|---|---|---|
| `SETTINGS_RESET` | `기본값으로` | 항목마다의 단추 | `ux.md` 11 |
| `SETTINGS_OPEN_FILE` | `설정 파일 열기` | 쓸 수 없는 파일의 배너 단추 | `ux.md` 11 |
| `SETTINGS_RELOAD` | `다시 읽기` | 디스크에서 바뀐 파일의 배너 단추 | `ux.md` 11 |
| `SETTINGS_CHANGED_ON_DISK` | `디스크의 설정 파일이 바뀜` | 그 배너 | `ux.md` 11 |
| `SETTINGS_UNKNOWN_HEADING` | `이 버전이 모르는 설정` | 모르는 키 목록의 머리 | `ux.md` 11 |
| `SETTINGS_NEXT_AGENT` | `다음에 띄우는 에이전트부터 적용` | 경로 항목의 메모 | `ux.md` 11, ST 표의 "적용" |
| `SETTINGS_PENDING` | `찾는 중` | 아직 읽지 않은 파일, 아직 확인하지 않은 경로 | `ux.md` 3, 11 |
| `SETTINGS_WRITING` | `저장 중` | 쓰는 중인 항목 | `ux.md` 3(문서 축의 낱말), 계획 7.3의 3 |
| `SETTINGS_FILE_ERROR` | `설정 파일 오류` | `쓸 수 없음(설정 파일 오류)`, 깨진 파일의 배너 | `ux.md` 11 |
| `SETTINGS_DRAWN_WITH_DEFAULT` | `기본값으로 그리는 중` | 잘못된 모양 값의 줄 | 계획 7.3의 5 |
| `SETTINGS_SEARCH_PLACEHOLDER` | `설정 찾기` | 검색 칸의 자리 문구 | [출발점] |
| `SETTINGS_NO_MATCH` | `일치하는 설정 없음` | 맞는 항목이 없는 검색 | [출발점], 팔레트의 `일치하는 명령 없음`을 따름 |
| `SETTINGS_STEP_DOWN`, `SETTINGS_STEP_UP` | `−`, `+` | 글꼴 크기의 단추 | 두 단추 사이에서 숫자를 직접 편집할 수 있다. 평상시에는 테 없는 보통 글자로 가운데 정렬한다. |
| `SETTINGS_SIZE_SMALLEST`, `SETTINGS_SIZE_LARGEST` | `가장 작은 크기`, `가장 큰 크기` | 끝에 닿은 `-`, `+`의 `쓸 수 없음(이유)` | [출발점] |
| `SETTINGS_TREATED_AS_OFF` | `꺼짐으로 다룸` | 설정 11의 잘못된 값의 줄(영어 `Treated as off`) | `ux.md` 11 |
| `SETTINGS_WITHOUT_APPROVAL` | `AI 조작 · 승인 없이 진행(설정 11)` | 설정 11이 켜진 동안의 줄(영어 `AI operations · Proceeding without approval (setting 11)`). 대화 패널의 머리 아래 줄과 같은 낱말이다(꾸러미 AIC-TGL) | `ux.md` 3 「그 밖에 고정해 쓰는 문구」, 11 |

모양 항목은 두 언어로 같은 기능을 설명한다. 파일의 원값은 잘못된 값을 진단할 때 그대로 제시한다.

다음은 `SETTINGS_ITEMS`가 쓰는 한국어 문구다.

| 항목(창의 차례) | 범주 | 컨트롤 | 이름(`label`) | 설명(`note`) [출발점: 글] |
|---|---|---|---|---|
| `Language` | 모양 | `Language` | 언어 | 화면 글의 언어. 명령줄은 --lang을 따른다. |
| `ThemeMode` | 모양 | `Mode` | 테마 | One Dark, One Light 또는 시스템 테마를 고른다. |
| `ButtonDepth` | 모양 | `Depth` | 단추 입체감 | 단추와 떠 있는 면의 입체감을 정한다. |
| `UiFontSize` | 모양 | `FontSize` | UI 글꼴 크기 | 12~24 사이의 정수(px). 간격도 이 크기에 비례한다. |
| `ContentFontSize` | 모양 | `FontSize` | 내용 글꼴 크기 | 12~24 사이의 정수(px). |
| `ClaudePath` | 에이전트 | `Path` | Claude의 실행 파일 경로 | 비었으면 Claude를 쓸 수 없다. PATH를 탐색하지 않는다. |
| `CodexNodePath`, `CodexEntryPath`, `CodexCliPath` | 에이전트 | `Path` | Codex의 node.exe 경로, Codex의 진입 파일(.js) 경로, Codex의 CLI 실행 파일 경로 | Codex의 node.exe, 진입 파일, CLI 가운데 하나라도 비었거나 그 자리에 없으면 Codex를 쓸 수 없다. 다른 경로로 대신하지 않는다. |
| `CopilotPath` | 에이전트 | `Path` | Copilot의 실행 파일 경로 | 비었으면 Copilot을 쓸 수 없다. PATH를 탐색하지 않는다. |
| `AgentOperationsWithoutApproval` | 에이전트 | `Toggle` | AI 조작을 승인 없이 진행 | 켜면 바꿈·실행·벤치 등급의 AI 조작이 대화의 카드에서 허용을 기다리지 않는다. 무장 확인, AI 벤치 실행마다의 확인(무장 대화상자나 벤치 실행 확인), 변경 검토의 수락과 실행 전 확인, 새 프로젝트 마법사의 사람 몫, 사람만의 동작은 그대로다. |

- 차례는 `ux.md` 11의 범주 문장의 차례다(모양: 언어, 테마, 단추 입체감, UI 글꼴 크기, 내용 글꼴 크기. 에이전트: Claude, Codex의 `node.exe`·진입 파일·CLI, Copilot, 그 뒤에 설정 11). `SettingKey::index`(`quality-rules.md`의 번호 차례)와 다르다.
- 설정 11의 설명은 [출발점]이 아니라 `ux.md` 11의 글 그대로다(두 언어, 꾸러미 AIC-S).
- 이름은 ST 표의 "설정" 칸에서 코드 표시를 뺀 것이다. 설명은 그 표의 "비었을 때" 칸(과 7의 "적용" 칸의 뒷문장)을 사용자의 낱말로 옮긴 것이다: 표가 다른 줄 번호("3·4·9", "2와 같다")로 적은 것을 풀어 썼다. 시험이 표의 칸과 견준다(49.12).

문구 함수(모두 [출발점]의 글이다. 따옴표 안의 낱말만 `ux.md`의 것이다):

| 함수 | 글 |
|---|---|
| `unavailable_in(lang, r)` | `쓸 수 없음({r})` (`ux.md` 3) |
| `field_failure_text(field, kit)` | `{field}: {kit}`. `field`는 항목의 이름(`label`)이고 검색 칸은 `SETTINGS_SEARCH_PLACEHOLDER`다. `kit`은 키트의 글 그대로다(49.16, 꾸러미 S2-RF-G) |
| `fault_text_in` | `WrongType` → `값의 종류가 맞지 않음`, `OutOfRange { min, max }` → `{min}~{max} 밖`, `UnknownWord` → `system, light, dark 가운데 하나가 아님`(`THEME_MODE_WORDS`의 낱말), `UnknownLanguage` → `en, ko 가운데 하나가 아님`, `UnknownDepth` → `flat, bevel, soft_shadow, gradient 가운데 하나가 아님`, `NotAbsolutePath` → `절대 경로가 아님` |
| `invalid_text_in(lang, raw, f)` | `잘못된 값 {raw}: {fault_text_in(lang, f)}`. `raw`는 파일에 쓴 그대로다(따옴표 포함, `hbs_workspace.md` 27.7의 7) |
| `refused_text_in` | `받지 않는 값: {이유}`. 이유는 `fault_text_in`, `설정 파일 오류`, 또는 `이 버전이 모르는 값 {철자}`(FB-2) |
| `path_reason_text_in` | `Empty` → `비었음`(`ux.md` 11), `Missing` → `파일 없음`, `NotAFile` → `파일이 아님`, `Io(f)` → `확인하지 못함: {시스템의 글}`, `SettingError` → `설정 오류`(`ux.md` 11) |
| `path_use_line_in` | `NotChecked` → 줄 `PathChecking` `찾는 중`. `Unavailable(r)` → 줄 `PathUnavailable` `쓸 수 없음({path_reason_text_in(lang, r)})`. `Usable`, `NotAPathKey` → 없음 |
| `refusal_text_in` | `Io(f)` → 시스템의 글, `ChangedOnDisk` → `디스크의 설정 파일이 바뀜`, `Patch(NotAScalar)`, `Patch(NotATable)` → `여기서는 고칠 수 없음`(`hbs_files.md` 21의 "부르는 쪽은 '여기서는 고칠 수 없음'을 보인다", S2-G6), 이 판이 모르는 갈래 → `이 버전이 모르는 값 {철자}`(설정 쓰기가 만나지 않는 다른 `Patch` 셋도: 철자는 `Patch(KeyExists)`처럼 `Debug`의 글) |
| `not_stored_text_in` | `저장하지 못함: {refusal_text_in}` (`ux.md` 11) |
| `broken_text_in(lang, p)` | `설정 파일 오류`, 자리가 있으면 `설정 파일 오류: {줄}줄 {칸}칸`(1부터) |
| `unreadable_text_in(lang, f)` | `설정 파일을 읽지 못함: {시스템의 글}`. `{시스템의 글}`은 `hbs_workspace::document_words::io_text_in`이다: 운영체제의 오류 코드가 있으면 그 글이고, 없으면 두 언어의 `시스템의 글 없음` / `No system text`다(판정 J85, J107, 꾸러미 BB3-FIX-TAIL. 앞 판은 코드가 없어도 `IoFailure::message`를 실었다). 같은 꼴이 남은 `path_reason_text_in`, `refusal_text_in`, `write_failure_text_in`(`IoFailure::message` 그대로)은 이어받기 안내 3.4절의 열린 줄이다 |
| `too_large_text_in(lang, size, limit)` | `설정 파일이 너무 큼: {size}바이트, 한도 {limit}바이트` |
| `no_folder_text_in(lang, e)` | `설정 폴더를 알 수 없음`(`ux.md` 11)`: 시스템 오류 {code}`, `NoCall` → `설정 폴더를 알 수 없음: 이 시스템에서 앱 폴더를 물을 수 없음`(결정 22절, S2-G6), 이 판이 모르는 갈래 → `설정 폴더를 알 수 없음: 이 버전이 모르는 값 {철자}`. `Unavailable`의 물은 폴더와 시스템의 글은 배너의 둘째 줄이다(49.6) |
| `no_folder_reason_in(lang, e)` | 상태 막대의 `Unavailable (settings folder unavailable: system error {code})`에 들어가는 이유. 설정 배너의 독립 문구는 `no_folder_text_in`에서 읽는다. |
| `invalid_banner_text_in(lang, keys)` | `잘못된 설정: {이름}, {이름}` (조립의 상태 항목 `잘못된 설정: {키}`를 따름) |
| `unknown_row_text(key, raw)` | `{key} = {raw}` |

표의 글은 한국어 판이고 영어 판은 코드의 짝이다. `lang`은 그 글을 그리는 창의 언어다: 한국어를 고르던 언어 없는 판(`fault_text(f)` 같은 것)은 지웠다(S7-LANG4, ACC-7.5).

아이콘 [출발점](`ux.md` 3: 상태 라벨은 아이콘과 낱말. 키트의 아이콘 스물에서 골랐다, OD-24):

| 종류 | 아이콘 |
|---|---|
| 배너 `NotRead` | `Icon::Refresh` |
| 배너 `FileNotUsable` | `Icon::Error` |
| 배너 `ChangedOnDisk`, `InvalidValues` | `Icon::Warning` |
| 줄 `Invalid`, `PathUnavailable`, `WithoutApproval` | `Icon::Warning` |
| 줄 `DrawnWithDefault`, `TreatedAsOff`, `NextAgent` | `Icon::Info` |
| 줄 `Refused`, `NotStored` | `Icon::Error` |
| 줄 `Writing`, `PathChecking` | `Icon::Refresh` |

배너와 줄은 키트의 `StatusLabel`(아이콘과 공백 아닌 글)로 그린다. 긴 글(원문 값, 경로, 해석기의 메시지, 발췌)은 `TruncatedLabel`로 자르고 툴팁에 전체를 둔다.

## 49.5 항목

항목은 `SETTINGS_ITEMS`의 차례로, 고른 범주의 것(검색 중이면 맞는 것, 49.8)만 그린다. 항목은 이름, 설명, 컨트롤, 단추, 줄이다. 기록의 `ItemFrame`이 그 항목이 그린 것이다.

**컨트롤**(`ux.md` 11: Zed의 종류, 참고서 §3.2).

- `Mode`, `Depth`는 키트의 나뉜 고르기다. 테마 모드 세 칸과 단추 입체감 네 칸에서 현재 값을 표시한다. `Language`는 `en`, `ko` 두 후보를 가진 `ComboBox`다.
- `FontSize` 행은 왼쪽부터 `-` 단추, 숫자 입력란(키트의 `TextInput`, UI 글자), `+` 단추, `기본값으로` 단추를 그린다. Tab도 같은 차례로 이동한다.
- `Path`: 키트의 `TextInput`.
- `Toggle`(설정 11, AIC-S): 키트의 `Toggle`(`hbs_ui.md`의 「꾸러미 AIC-TGL: 토글」)이다. 이름은 항목의 이름이고, 켜짐과 꺼짐은 토글의 스위치가 보인다(꾸러미 AIC-TGL. 그 전에는 키트의 `Button`에 `☑`/`☐`를 붙였다). 누르기, `Enter`, `Space`로 바꾼다. 꺼진 컨트롤이면 토글도 꺼져 누를 수 없고 그 이유는 컨트롤 아래 줄이 보인다(49.15의 15). 값을 모르면(`Hidden`) 토글을 그리지 않고 같은 자리와 Tab 차례에 이름만 든 꺼진 `Button`을 그린다: 켜짐도 꺼짐도 짐작하지 않는다. 글 칸이 없다.

**칸이 보이는 것**(`FieldFrame`).

| 스냅샷의 값 | 칸 |
|---|---|
| `Unknown`(읽기 전, 쓸 수 없는 파일) | `Hidden`: 값을 보이지 않는다. 기본값을 사용자의 값처럼 보이지 않는다(`ux.md` 11, FB-5) |
| `Unset` | `Empty`. 모양 항목은 자리 문구에 그리는 데 쓰는 기본값(`en`, `dark`, `soft_shadow`, `14`, `15`)을 둔다. 경로 항목은 자리 문구가 없다 |
| `Set(v)` | `Text`: 낱말, 수, 경로 그대로 |
| `Invalid { raw, fault }` | `Empty`(모양 항목은 기본값의 자리 문구). 원문은 줄 `Invalid`가 보인다 |
| 받지 않은 입력이 있다 | `Text(사용자가 친 글)`: 아래 "보내기"의 거부 |
| 설정 11(`Toggle`) | `Toggle { on, text }`: 값 `true`만 켜짐이다. `Unset`, `false`, `Invalid`는 꺼짐이다(`SettingsSnapshot::agent_operations_without_approval`와 같은 뜻). `text`는 창의 언어로 항목의 이름이다(두 상태에서 같다, AIC-TGL). `Unknown`은 `Hidden`이고 스위치 없이 이름만 그린다(켜짐도 꺼짐도 짐작하지 않는다) |

**보내기** [출발점](계획 7.3의 3: 저장 단추가 없다. ST-6, `ux.md` 11).

- `Mode`와 `Depth`에서 칸을 누르면 그 값으로 설정 쓰기를 요청한다. `Language`에서 선택하거나 확정한 값은 언어 설정으로 간다.
- `FontSize`: 칸의 `Enter`(`Confirmed`)와 칸에서 포커스가 나갈 때, 칸의 글이 보이던 값과 다르면 보낸다. ASCII 숫자만이면 `set(Px(n))`(작업공간이 범위를 본다), `u32`에 들지 않는 숫자면 보내지 않고 `Invalid(OutOfRange { FONT_PX_MIN, FONT_PX_MAX })`, 숫자가 아닌 글이면 보내지 않고 `Invalid(WrongType)`. `-`와 `+`는 쓰는 값(설정된 값, 없거나 잘못되었으면 기본값)에서 1을 빼거나 더해 `set`한다. 쓰는 값이 `FONT_PX_MIN`이면 `-`가, `FONT_PX_MAX`이면 `+`가 `쓸 수 없음(가장 작은 크기)`, `쓸 수 없음(가장 큰 크기)`로 꺼진다.
- `Path`: 칸의 `Enter`와 포커스가 나갈 때, 글이 보이던 값과 다르면 `set(Path(글))`. 글은 다듬지 않는다(앞뒤 빈칸도 경로의 일부다). 작업공간이 절대 경로가 아닌 것을 거절한다.
- 빈 칸을 보내면 `reset`이다(세 컨트롤 모두. 설정이 "비었을 때"가 된다).
- `Toggle`(설정 11): 누르면 곧 다른 상태를 `set(Flag(..))`한다. 켜짐이면 `false`, 꺼짐(`Unset`, `false`, `Invalid`)이면 `true`를 쓴다(`hbs_workspace.md` 「AI 조작의 승인」). 값을 모르면(`Unknown`) 컨트롤이 꺼져 있다.
- **나눈 입력 검사**(AIC-S, 계획 J7). 모양 설정 넷의 칸이 보내는 글의 검사는 공개 함수 `appearance_change(setting, text)`이고, 작업공간의 거부를 칸의 이유로 옮기는 것은 공개 함수 `field_refusal`이며, 모든 컨트롤이 꺼진 이유(아래 "꺼진 컨트롤")는 공개 함수 `controls_unavailable_in(lang, file)`이다. 설정 창의 칸이 그 둘을 부르고, AI 조작 `set_setting`도 같은 둘을 부른다(조립, 꾸러미 AIC-P): 같은 입력에 같은 `FieldRefusal`이고 그 글은 `refused_text_in`이다. 입력 타입 `AppearanceSetting`에는 경로 다섯과 설정 11이 없다(계약 59의 3.6절: 사람만). 정수 값은 칸이 쥐는 것처럼 십진 숫자의 글로 준다.
- `기본값으로`(`Reset`)는 `reset`이다. 값이 `Unset`이면 `쓸 수 없음(비었음)`으로 꺼진다. 파일에 설정된 정상 값이 이미 기본값이어도 꺼지며, 포인터나 키 입력으로 파일을 바꾸지 않는다. 잘못된 원문은 기본 모양으로 그리는 동안에도 되돌릴 수 있다. 언어는 UI 14에서 170 DIP인 콤보에 코드와 현 화면 언어로 쓴 이름, 펼침 꺾쇠를 함께 보인다. 콤보 너비도 UI 글꼴 크기에 비례한다.
- **거부.** `set`이나 `reset`이 `Err`이면, 또는 뷰가 위처럼 보내지 않으면, 친 글이 칸에 남고 줄 `Refused`가 이유를 보이고 아무것도 쓰이지 않는다(계획 7.3의 3). 작업공간의 답은 이렇게 옮긴다: `SettingsError::Invalid(f)` → `FieldRefusal::Invalid(f)`, `FileNotUsable` → `FileNotUsable`, 그 밖의 갈래 → `Other(철자)`. 거부는 그 칸을 다시 바꾸거나, `기본값으로`를 누르거나, 그 키의 값이 새 스냅샷에서 바뀔 때까지 남는다.
- 포커스가 있고 사용자가 바꾼 칸은 그 사이에 새 스냅샷이 와도 사용자의 글을 지킨다. 보낸 뒤에는 스냅샷을 따른다.
- 뷰는 모양을 스스로 바꾸지 않는다. 테마 모드나 글꼴 크기를 바꾸면 작업공간이 돌려준 스냅샷을 그리고, 창의 모양은 조립이 바꾼다(계획 7.3의 3, 7.4의 8).

**꺼진 컨트롤**(`disabled`). 파일을 아직 읽지 않았으면(`NotRead`) `쓸 수 없음(찾는 중)`, 파일을 쓸 수 없으면(`NoFolder`, `Broken`, `Unreadable`, `TooLarge`) `쓸 수 없음(설정 파일 오류)`(`ux.md` 11). 그 글은 `controls_unavailable_in`이 준다(AIC-S). 그때 그 항목의 단추도 모두 같은 이유로 꺼진다. 키트의 한 줄 글 칸이 값을 받지 못하면(줄바꿈이 든 경로) 칸은 비고 컨트롤만 `쓸 수 없음({키트의 글})`로 꺼진다(`기본값으로`는 켜져 있다, S2-G6, 49.15의 6). 그 밖에는 켜져 있다.

**줄**(`lines`, `ItemLineKind`의 차례로).

1. `Invalid`: 값이 `Invalid`이면 `invalid_text_in(lang, raw, fault)`.
2. `DrawnWithDefault`: 모양 항목의 값이 `Invalid`이면 `기본값으로 그리는 중`(고쳐질 때까지, 3장 FB의 예외). `TreatedAsOff`: 설정 11의 값이 `Invalid`이면 같은 자리에 `꺼짐으로 다룸`(`ux.md` 11).
3. `WithoutApproval`: 설정 11이 켜진 동안 `AI 조작 · 승인 없이 진행(설정 11)`(`ux.md` 3의 둘째 표, 대화 패널의 머리 아래 줄과 같은 낱말. 11의 "켜진 동안 항목 옆에". 꾸러미 AIC-TGL).
4. `Refused`: 위 "거부".
5. `Writing`: `stored[k]`가 `Writing`이면 `저장 중`.
6. `NotStored`: `stored[k]`가 `No(r)`이면 `not_stored_text_in(lang, r)`. 그 키를 다시 쓰는 데 성공하거나 파일을 다시 읽을 때까지 남는다(작업공간의 `stored`가 그렇다, `ux.md` 11). `r`이 `Io(f)`이고 `Settings::write_failure(k)`가 그 `f`의 둘째 원인을 주면(결정 21절의 4, `hbs_workspace.md` 27.27의 3) 글은 `ux.md` 1의 실패한 저장의 꼴이다: `저장하지 못함: {걸음}: {시스템의 글}`(걸음은 `파일을 견주지 못함`, `임시 파일을 쓰지 못함`, `파일을 바꾸지 못함`), 남은 임시 파일이 있으면 ` · 남은 임시 파일 {경로}: {시스템의 글}`이 붙는다(S2-G6). 뷰는 그 스냅샷의 사건을 받을 때 접근자를 읽는다.
7. `PathChecking` 또는 `PathUnavailable`: 경로 항목의 `path_use_line_in(lang, paths[k])`. 쓸 수 있으면 줄이 없다.
8. `NextAgent`: 경로 항목마다 `다음에 띄우는 에이전트부터 적용`(2단계에는 에이전트가 없지만 참이다, 계획 7.3의 4).

**단추**(`buttons`의 차례): `FontSize`는 `StepDown`, `StepUp`, `Reset`. 그 밖은 `Reset`.

## 49.6 배너

창 위에 이 차례로 그린다(`ux.md` 11 [출발점]: "깨졌거나 잘못된 값이 있으면 창 위에 경고 배너").

| 때 | 종류 | 글(`text`) | `detail`, `excerpt` | 단추 |
|---|---|---|---|---|
| `file`이 `NotRead` | `NotRead` | `찾는 중` | 없음 | 없음 |
| `Broken(b)` | `FileNotUsable` | `broken_text_in`: 행 a2의 발췌 규칙이 준 줄과 칸으로 | 해석기의 글(`b.detail()`, 빈 글이면 없음), 발췌의 글(행 a2. 잘린 쪽에 `…`, S2-G6) | `OpenFile` |
| `Unreadable(f)` | `FileNotUsable` | `unreadable_text_in(lang, f)` | 없음 | `OpenFile` |
| `TooLarge { size, limit }` | `FileNotUsable` | `too_large_text_in(lang, size, limit)` | 없음 | `OpenFile` |
| `NoFolder(e)` | `FileNotUsable` | `no_folder_text_in(lang, e)` | `Unavailable`이면 `detail`이 `{폴더}: {시스템의 글}`(폴더는 `quality-rules.md` 2의 이름 `Roaming AppData`, `Local AppData`, 결정 22절, S2-G6), 그 밖은 없음 | 없음(열 파일을 모른다) |
| `changed_on_disk` | `ChangedOnDisk` | `디스크의 설정 파일이 바뀜` | 없음 | `Reload` |
| `Invalid`인 값이 있다 | `InvalidValues` | `invalid_banner_text_in`(그 키를 `SETTINGS_ITEMS`의 차례로) | 없음 | 없음 |

- `Missing`과 `Read`에는 파일의 배너가 없다. `Missing`은 "폴더를 보았고 그런 파일이 없다"일 뿐이다(값은 모두 `Unset`).
- `OpenFile`은 `SettingsViewEvent::OpenFileRequested`를 낸다. 조립이 `settings.toml`을 주 창에 문서로 열고, 그 문서가 저장되면 `Settings::reload`를 부른다(계획 7.3의 5, OD-38).
- `Reload`는 `Settings::reload`를 부른다. 다시 읽기 전에는 작업공간이 아무것도 쓰지 않는다(`ux.md` 11).

## 49.7 모르는 키

스냅샷의 `unknown`이 비지 않으면 항목 아래에 머리 `이 버전이 모르는 설정`과 키마다 한 줄(`unknown_row_text(key, raw)`, 파일의 차례)이 있다. 범주와 검색에 상관없이 늘 보인다 [출발점]. 줄은 고정 높이이고 키트의 `VirtualList`가 보이는 줄만 만든다(PF-2: 1 MiB 파일은 키를 수만 개 담을 수 있다). 기록 `UnknownListFrame`은 키의 수, 마지막 render가 만든 줄의 수, 그 줄들이다.

## 49.8 검색

- `ctrl-f`가 검색 칸으로 포커스를 옮긴다(`FocusSearch`). 칸의 확정 값이 비지 않으면 오른쪽 열은 두 범주의 항목 가운데 이름이나 설명이 맞는 것을 `SETTINGS_ITEMS`의 차례로 보인다(`ux.md` 11: "치면 맞는 항목이 설명·컨트롤과 함께 나온다"). 맞추기는 키트의 `hbs_ui::picker::match_label`이다(`ux.md` 2.1.2의 "맞추기"). 순위는 매기지 않는다 [출발점]: 항목이 열이다.
- 맞는 항목이 없으면 항목 대신 `일치하는 설정 없음`(`SettingsFrame::empty`).
- 조합 중의 글자는 확정 값이 아니므로 거르지 않는다(키트의 `TextInput`).

## 49.9 키

| 키 | 동작 | 근거 |
|---|---|---|
| `ctrl-f` | 검색 칸으로(`FocusSearch`) | 참고서 §3.2의 키 표 "창 안 `ctrl-f` / 검색", `ux.md` 11 |
| `escape` | 창 닫기를 청함(`Close` → `CloseRequested`) | 참고서 §3.2 "`escape`, `ctrl-w` / 창 닫기", `ux.md` 11 |
| `ctrl-w` | 같다 | 같다 |

- **등록.** 셸처럼 앱의 키 묶음이고 문맥은 `SETTINGS_CONTEXT`다(`hbs_ui.md` T058 "키와 호출자의 등록 의무"). 그래서 키트의 조합 보호가 이 키에도 걸리고, 주 창(셸의 문맥 `Shell`)에는 닿지 않는다. 뷰는 생성자와 render에서 묶음을 더하지 않는다. 조립이 `install_keymap`을 한 번, 셸의 `install_keymap` 뒤와 `hbs_ui::install_text_input_keymap` 앞에 부른다(49.10).
- **글 칸 안의 `escape`**(S2-G6이 고쳐 적음, 49.15의 1). 키트의 입력 보호(`install_text_input_keymap`)는 `escape`를 글 칸의 문맥 `HbsTextInput`에서 칸의 키로 묶는다(`NoAction`, 더 깊은 문맥이 앞선다). 그래서 포커스가 글 칸(검색 칸, 글꼴 크기, 경로, 테마 모드의 칸)에 있으면 `escape`는 뷰의 `Close`에 닿지 않고 칸이 `Cancelled`로 알린다. 뷰는 그 `Cancelled`에 `CloseRequested`를 낸다. 단추에서는 묶음의 `Close`다. `ctrl-w`와 `ctrl-f`는 칸 안에서도 묶음이다.
- **목록이 열린 콤보박스.** 화면 언어의 후보 목록이 열려 있을 때의 `escape`는 키트의 콤보박스가 받아 목록만 닫고 아무 사건도 내지 않는다(키트의 "Escape, 열림: 목록만 닫음"). 그래서 창은 닫히지 않는다. 목록이 닫혀 있으면 콤보박스의 `Cancelled`이고 뷰는 `CloseRequested`를 낸다. `ctrl-w`는 목록이 열려 있어도 `CloseRequested`다.
- **조합 중.** 검색 칸이나 경로 칸에서 한글을 조합하는 동안 세 키는 동작하지 않는다(키트의 보호).
- 셸의 `Ctrl+,`가 창을 연다(`hbs_shell.md` 48.10). 창 안의 `ctrl-,`(지금 파일의 JSON 열기)와 `ctrl-1`~`ctrl-0`(사용자·프로젝트 파일 전환)은 가져오지 않는다(49.11).

## 49.10 보장, 호출자의 의무, 가정하면 안 되는 것

**보장.**

- 모르는 것은 값이다: 읽기 전과 쓸 수 없는 파일의 값은 숨기고(`Hidden`), 경로는 `찾는 중`이나 `쓸 수 없음(이유)`, 받지 않은 값과 저장하지 못한 키는 그 자리에 이유와 함께 남는다. 0, 빈 글, 기본값, "없음"으로 바꾸지 않는다(FB-5). 기본값으로 그리는 모양 값은 그 사실을 보인다.
- 상태와 메시지의 글은 49.4의 것뿐이고, 상태 라벨에는 아이콘이 붙는다(`ux.md` 3).
- 뷰는 설정 파일을 읽거나 쓰지 않고, 모양을 바꾸지 않고, 프로세스를 띄우지 않고, PATH를 찾지 않는다. 쓰기는 모두 `Settings::set`과 `reset`이다.
- render 안에서 계산하지 않는다(PF-1). 100개를 넘을 수 있는 목록(모르는 키)은 가상화한다(PF-2).
- 기록(`frame`)은 마지막 render가 그린 것이다. render가 기록하기 전에는 비었다(범주가 없고 `theme`이 `None`이다).

**호출자(조립)의 의무.**

- `install_keymap(cx)`를 한 번, 셸의 `install_keymap` 뒤와 `hbs_ui::install_text_input_keymap` 앞에 부른다. 계획 7.4의 1은 둘만 적었다(49.14의 7).
- 설정 창을 열 때 그 창의 `UiAppearance`로 뷰를 만들고 뷰의 handle로 포커스를 준다. 설정의 사건으로 모양을 그 창에도 적용한다(계획 7.4의 8).
- `CloseRequested`에 창을 닫는다. `OpenFileRequested`에 설정 파일을 주 창에 문서로 열고 그 문서가 저장되면 `Settings::reload`를 부른다(OD-38). 주 창이 닫히면 설정 창도 닫는다(계획 7.4의 6).
- `FieldRejected([영어, 한국어])`와 `RenderFailed([영어, 한국어])`를 주 창의 언어의 글로 알림에 보인다(49.16, S7-LANG2): 키트가 받지 않은 편집과 키트가 그리지 못한 글이다. 뷰는 그것을 스스로 그리지 않는다.
- **안전 단추를 그릴지**(꾸러미 FX-SAFE3). `SettingsView::set_safety_drawn(bool, window, cx)`가 참일 때 창 아래의 [안전 상태로]를 그린다. 조립은 주 창의 상태 표시줄이 그 단추를 그리는 조건(연결된 벤치, 또는 연결 없이 `set_safety_offered`, `hbs_shell.md` 「4단계 안전 제어」)을 준다. 벤치 상태 글(`set_bench_status`)과는 따로다: 글만, 단추만, 둘 다 그릴 수 있다(전에는 글이 있을 때만 단추를 그렸다). 모양과 이유는 `set_safety_unavailable`의 것이고 누르면 `SettingsViewEvent::MakeSafe`다. 단추를 더 그리지 않게 되면 그 단추에 있던 포커스는 검색 칸으로 간다(49.15의 12). 처음 부르기 전에는 거짓이다. 시험: `tests/settings/safety.rs`의 `the_safety_button_is_drawn_by_the_status_bars_condition_and_asks`.

**가정하면 안 되는 것.**

- 보인 값이 파일에 있다(`stored`를 본다). 칸이 비었으면 파일에 그 키가 없다(값이 `Invalid`일 수도 있다).
- 뷰가 창을 닫거나, 문서를 열거나, 모양을 적용한다.
- 키를 바꿀 때마다 쓴다(글 칸은 `Enter`와 포커스가 나갈 때 보낸다).
- `Usable` 경로가 동작하는 에이전트다.
- 문구 함수의 글로 갈래를 나눌 수 있다. 시험 플랫폼의 그림이 Windows의 실제 창과 같다.
- 단계 표지(49.13)가 무엇을 답한다.

## 49.11 Zed의 본보기와 차이

따르는 것(참고서 §3.2, §3.5): 별도 창, 왼쪽 범주와 오른쪽 항목, 검색 칸(`ctrl-f`)과 맞는 항목이 설명·컨트롤과 함께 나오는 것, 컨트롤 종류(고르기, +/- 단추가 있는 숫자 칸, 글 칸), `escape`와 `ctrl-w`로 닫기, 바꾸면 바로 반영과 저장, 깨진 파일과 잘못된 값의 경고 배너, 항목마다 `기본값으로`.

따르지 않는 것(`ux.md` 11과 참고서 §3.2, §3.4가 적은 것): 사용자·프로젝트 파일 전환과 그 키 `ctrl-1`~`ctrl-0`(층이 하나다), 키맵 편집기, 글꼴 선택기, 테마 선택. 이 계약이 더하는 차이: 창 안의 `ctrl-,`(지금 파일의 JSON 열기)를 가져오지 않는다. 파일을 여는 길은 쓸 수 없는 파일의 배너 단추 `설정 파일 열기`와 주 창의 명령 `설정: 설정 파일 열기`(계획 7.4의 10)다. `ux.md` 11에 적을 차이다(49.14의 주도 세션에 묻는 것 3).

다르게 하는 것(참고서 §3.5): 잘못된 값과 깨진 파일을 조용히 고치지 않고 원문과 이유를 보인다, 모르는 키를 보인다, 잘못된 모양 값은 기본값으로 그리고 그 사실을 보인다, 잘못된 경로 값은 `쓸 수 없음(설정 오류)`다.

## 49.12 시험 대상, 사례 목록

**fixture.** 이 크레이트에는 계약 fixture가 없다(계획 8.1: 기대값은 계약 27의 fixture 위의 사례 목록이다). 그래서 기능 `fixtures`가 없고, G-3의 손으로 쓴 사본은 시험의 `surface`에 있다. 물결 꾸러미는 `surface`를 고치지 않으므로(계획 10.2의 공통 규칙) 상수를 바꾼 꾸러미는 자기 gate에서 사본 시험에 걸린다.

**시험 대상**(`tests/hbs_view_settings.rs`의 모듈).

| 모듈 | 내용 | 쓴 쪽 |
|---|---|---|
| `support` | 설정 창 하나의 틀 `SettingsHarness`(스크래치 앱 폴더, 설정 글을 먼저 쓰기, 서비스, 창, 포커스, 첫 그리기는 대기 일 없이 `draw_now`, `draw`, 키, 기록기, 모양), 폴더 없는 틀, 문서의 절과 표를 읽는 `section`, `spec_table`, `code_spans`. 그 시험은 `support/tests.rs` | 행 c1. S2-G6은 고치지 않는다 |
| `surface/items.rs` | 범주와 항목의 사본, `ux.md` 11의 범주 문장(낱말, 모양의 이름 차례, 에이전트의 차례), ST 표의 설정과 화면 이름 대응, "비었을 때"와 "적용" 칸(모양의 기본값과 경로 설명, `PATH를 탐색하지 않는다`, `다른 경로로 대신하지 않는다`, Codex의 셋, 메모), 키마다 항목 하나와 그 컨트롤 | 행 c1 |
| `surface/keys.rs` | 키 표의 사본, 참고서 §3.2의 키 표(키, 동작, 출처의 칸), `ux.md` 11의 키, 가져오지 않는 두 키가 그 표의 줄이고 키 표에 없음, `install_keymap`이 세 키를 문맥 `HbsSettings`에 한 번씩 묶음 | 행 c1 |
| `surface/text.rs` | 고정 문구의 사본, `ux.md` 11과 3에 그 글자 그대로 있음, 문구 함수마다 표 | 행 c1 |
| `surface/view.rs` | 창의 트리에 넣지 않은 뷰의 기록은 비었음, 종류마다의 아이콘(사본), 줄과 사건의 값 | 행 c1 |
| `settings` | 아래 사례 목록과 이 문서의 표의 근거 시험(결정 13절): `files`(fixture마다의 기록, 없는 파일, 첫 읽기 전), `unusable`, `writes`, `disk`, `search`, `keys`, `unknown`, `cost`, `document` | S2-G6 |

**사례 목록.** S2-G6이 시험으로 쓴다(계획 G-15: 기대값의 바이트와 기록은 S2-G6이 쓴다). 설정 글은 `hbs_workspace::fixtures`의 것을 `SettingsHarness::new`로 쓴다. 해석기의 메시지는 비지 않았는지만 본다(계획 7.3의 7).

- **스냅샷마다의 기록.** `settings_cases()`의 글마다 읽기 뒤의 기록(배너, 칸, 꺼짐, 줄, 단추, 모르는 키). 값이 있는 경로는 처음 `찾는 중`이고, 물음의 답 뒤에는 지어낸 경로라 `쓸 수 없음(파일 없음)`이다. `Missing`(모두 `Empty`, 경로는 `쓸 수 없음(비었음)`, `기본값으로`가 꺼짐, 배너 없음). `NotRead`(틀의 첫 그리기: 배너 `찾는 중`, 컨트롤 `쓸 수 없음(찾는 중)`, 값을 숨김).
- **쓸 수 없는 파일.** `Broken`(구문 오류, 겹친 키: 행 a2의 줄, 칸, 발췌와 해석기의 글), `Unreadable`(다른 핸들이 잠근 파일), `TooLarge`(`SETTINGS_MAX_BYTES + 1` 바이트, 길이로 적음), `NoFolder`: 배너와 단추(`NoFolder`에는 단추 없음), 모든 컨트롤과 단추 `쓸 수 없음(설정 파일 오류)`, 값을 숨김, `설정 파일 열기`가 `OpenFileRequested`를 냄.
- **잘못된 값.** 모르는 모드 낱말, 범위 밖의 크기 둘, 틀린 타입과 상대 경로: 줄 `Invalid`, 모양 항목의 `기본값으로 그리는 중`과 기본값의 자리 문구, 경로의 `쓸 수 없음(설정 오류)`, 배너 `잘못된 설정: …`.
- **쓰기**(실제 `Settings`, 스크래치 폴더). 행 a2의 `set_cases()`마다 그 키를 컨트롤로 바꾸면(고르기, 치고 `Enter`, 포커스 나감, `-`, `+`, `기본값으로`, 빈 칸) 파일 바이트가 그 "뒤"의 글과 같음. 쓰는 동안 `저장 중`. 쓰기 실패(잠근 파일)의 `저장하지 못함: …`과 그 뒤 같은 키의 성공. 받지 않는 값: 범위 밖 크기(작업공간의 거부), 숫자 아닌 글(뷰의 거부), 상대 경로: 칸에 남고 줄 `Refused`, 파일이 그대로. 끝에 닿은 `-`, `+`가 꺼짐. 창의 모양이 뷰 때문에 바뀌지 않음.
- **디스크에서 바뀐 파일.** 한 번 쓴 뒤 파일을 밖에서 바꾸고 다시 쓰기: 배너와 `다시 읽기`, 그 단추가 다시 읽고 배너가 사라짐. 창을 열 때의 다시 읽기(서비스의 첫 읽기 뒤 바꾼 파일이 뷰를 만든 뒤에 보임).
- **검색.** 이름에 맞음, 설명에만 맞음, 맞지 않음(`일치하는 설정 없음`), 범주를 누르면 검색이 비워짐, 한글 조합 중에는 거르지 않음.
- **키.** `ctrl-f`가 검색 칸으로, `escape`와 `ctrl-w`가 `CloseRequested`를 냄, 후보 목록이 열린 `escape`는 목록만 닫음, 조합 중의 세 키는 아무것도 하지 않음, 주 창의 문맥이 아닌 곳에서만 묶임.
- **모르는 키.** 키가 많은 파일(예: 5만 개, 길이 상한 안)에서 만든 줄의 수가 보이는 줄에 비례함.
- **비용.** 같은 스냅샷으로 두 번 그려도 준비를 다시 하지 않음(기록이나 셈으로 본다).

## 49.13 이 단계의 자리와 S2-G6의 몫

행 c1의 자리는 계획 G-1의 단계 표지였다. 꾸러미 S2-G6이 모두 본문으로 바꾸었다. 이 크레이트에는 단계 표지(`NotInThisStage`, `이 단계에 없음`)가 없다. 행 c1에는 표지를 보는 시험이 없었으므로(결정 9절) S2-G6이 다시 쓴 표지 시험도 없다. 새 동작은 `settings`가 본다.

| 표면 | 행 c1의 본문 | S2-G6(된 일) |
|---|---|---|
| 범주, 항목, `settings_item`, 키 표, `SETTINGS_CONTEXT`, `install_keymap`, 고정 문구, 문구 함수, 기록의 꼴과 아이콘, 사건 | 동작한다 | `refusal_text`에 행 a2의 `Patch` 줄, `no_folder_text`에 `NoCall`의 글을 더했다 |
| `SettingsView::new` | 서비스와 모양을 쥐고 포커스 handle을 만든다 | 49.3~49.9: 설정의 사건 구독, 열 때 다시 읽기 한 번, 키트 부품(검색 칸, 콤보박스, 글 칸, 단추, 가상 목록) |
| `SettingsView::frame` | 마지막 기록을 준다 | render가 기록한다. 모르는 키의 줄은 그 render에서 목록이 만든 줄이다 |
| `Render` | 단계 표지의 글 하나(비공개 `SettingsViewError::NotInThisStage`) | 창의 내용. 비공개 표지를 지웠다 |
| `Focusable::focus_handle` | 뷰 자신의 handle | 검색 칸의 handle(49.3의 4) |

## 49.14 계획의 글자보다 더 정한 것과 주도 세션에 묻는 것

**계획의 글자와 다른 곳**(행 c1이 정했다).

1. `SETTINGS_CATEGORIES`는 `[(SettingsCategory, &str); 2]`다(계획: `[&str; 2]`). 항목이 범주를 값으로 가리키게 했다.
2. `SETTINGS_ITEMS`는 `[SettingsItem; 11]`이다(계획: `[(SettingKey, &str, &str); 8]`. 화면 언어와 설정 11이 뒤에 더해졌다). 범주와 컨트롤을 함께 둔다. `note`는 한국어 표시 설명이다. 모양 항목은 영어와 같은 선택지·범위를 설명하고, 경로 항목은 값이 비었을 때의 동작을 설명한다. 경로 항목의 메모 `다음에 띄우는 에이전트부터 적용`(계획 7.3의 4가 "note"라 부른 것)은 상수 `SETTINGS_NEXT_AGENT` 하나다.
3. 키 둘(`FocusSearch`, `Close`)은 앱의 키 묶음이고 `install_keymap`과 `SETTINGS_CONTEXT`가 있다. 키트 부품처럼 뷰의 키 리스너로 받으면 `hbs_ui.md` T058의 의무(앞으로의 뷰는 문맥 있는 묶음을 보호 앞에 등록한다)와 조합 보호를 벗어난다.
4. `SettingsFrame`과 그 부분(49.2)을 정했다. 계획은 "categories, items, each item's control kind, state words, banner"만 적었다.
5. 단계 표지 `SettingsViewError`는 비공개다. 결과를 돌려주는 공개 메서드가 없어 표지는 render에만 있다. S2-G6이 그것을 지우면 공개 표면은 그대로다.
6. 문구 함수와 `FieldRefusal`을 두었다. 행 a2의 `SettingsError`는 아직 없으므로 뷰의 거부는 뷰의 값이고, S2-G6이 그것으로 옮긴다(49.5 "거부").
7. 조립의 시작 차례(계획 7.4의 1)에 `hbs_view_settings::install_keymap`이 셸의 것과 키트의 보호 사이에 든다. `hbstudio.md`가 적는다.
8. 컨트롤의 보내기(글 칸은 `Enter`와 포커스가 나갈 때, 빈 칸은 `reset`, 경로는 다듬지 않음, 숫자의 판단), `기본값으로`가 `Unset`에서 꺼짐, 거부가 남는 동안, 검색이 순위 없이 표의 차례, 범주를 누르면 검색이 비워짐, 처음 범주, 포커스의 자리, 모르는 키 목록의 자리, 아이콘, [출발점]의 글은 이 계약이 정했다. 소유자 화면 확인표 1차에 오른다.

**주도 세션에 묻는 것.**

1. **[출발점]의 글**(49.4)을 `ux.md` 11에 적을지: 검색 칸의 자리 문구, 맞는 것이 없을 때, 항목의 설명 여덟, 경로의 이유 셋(`파일 없음`, `파일이 아님`, `확인하지 못함: …`), 값의 이유 넷, `잘못된 값 …`, `받지 않는 값: …`, 배너의 글(깨진 파일의 자리, 읽지 못함, 너무 큼, 폴더를 모름, `잘못된 설정: …`), `디스크의 설정 파일이 바뀜`, 끝에 닿은 단추의 이유 둘, `{key} = {raw}`.
2. **`plus` 아이콘.** 키트의 아이콘 스물에 `plus`가 없어 `-`와 `+`를 글 단추로 했다(OD-24: 맞는 것이 없으면 보고하고 주도 세션이 자산을 주문한다). Lucide의 `plus`를 더하면 두 단추를 아이콘 단추로 바꿀 수 있다(키트의 계약 변경).
3. **`ux.md`에 적을 차이**(문서 꾸러미): 창 안의 `ctrl-,`를 가져오지 않음(49.11), 글 칸은 `Enter`와 포커스가 나갈 때 쓴다(`ux.md` 11의 "바꾸면 바로"의 읽기), 빈 칸이 `기본값으로`와 같음.
4. **`저장 중`의 축.** `ux.md` 3은 `저장 중`을 문서 축의 낱말로 정의한다("문서의 바이트를 파일에 쓰고 있다"). 계획 7.3의 3이 설정 항목에도 그 낱말을 쓴다. `ux.md` 3의 뜻을 "설정 파일의 그 키"까지 넓힐지, 다른 낱말을 둘지.

## 49.15 S2-G6이 정한 읽기

꾸러미 S2-G6이 본문을 쓰며 정한 것이다(그 지시: 없앤 골격과 정한 읽기를 이 문서에 적는다). 주도 세션이 받아들이거나 고친다. [출발점]인 것은 소유자 화면 확인표 1차에 오른다.

1. **글 칸 안의 `escape`.** 49.9의 글이 계약 문서에서 "키 묶음은 키트의 키 리스너보다 먼저 돈다"였으나, 키트의 입력 보호가 `escape`를 글 칸의 문맥에서 칸의 키(`NoAction`)로 묶으므로 칸 안에서는 묶음의 `Close`가 돌지 않는다. 뷰는 칸의 `Cancelled`(검색 칸, 글 칸, 목록이 닫힌 콤보박스)에 `CloseRequested`를 낸다. 목록이 열린 콤보박스의 `escape`는 키트가 목록만 닫는다. 49.9를 그렇게 고쳐 적었다.
2. **앱 폴더의 물은 폴더와 시스템의 글**(결정 22절)은 배너의 둘째 줄(`detail`)이다: `{폴더}: {시스템의 글}`, 폴더는 `quality-rules.md` 2의 이름(`Roaming AppData`, `Local AppData`) [출발점]. `no_folder_text`의 `Unavailable`의 글은 그대로 두었다: 그 글은 이 크레이트의 `tests/surface/text.rs`와 조립의 `tests/surface/status.rs`가 글자 그대로 보고, 둘 다 이 꾸러미의 범위 밖이다. 조립의 상태 항목(`쓸 수 없음({no_folder_text})`)도 그래서 바뀌지 않는다.
3. **`NoCall`의 글**은 `설정 폴더를 알 수 없음: 이 시스템에서 앱 폴더를 물을 수 없음`이다. 결정 22절의 글 앞에 `ux.md` 11의 낱말을 둔 것은 다른 갈래와 같은 꼴(조립의 `쓸 수 없음(설정 폴더를 알 수 없음: …)`, `hbstudio.md` 3)을 지키려는 것이다.
4. **`Patch`의 까닭.** `NotAScalar`와 `NotATable`은 `hbs_files.md` 21의 낱말 `여기서는 고칠 수 없음`이다. 설정 쓰기가 만나지 않는 `NoSuchPath`, `KeyExists`, `StaleTree`는 이 판이 줄을 두지 않아 FB-2의 꼴이다.
5. **저장하지 못한 키의 둘째 원인**은 `ux.md` 1의 실패한 저장의 꼴로 같은 줄(`NotStored`)에 든다(49.5의 줄 5). 줄의 종류는 늘리지 않았다.
6. **칸이 받지 못하는 값.** 경로의 값에 줄바꿈이 있으면(TOML의 탈출로 쓸 수 있고 작업공간은 절대 경로로 받는다) 키트의 한 줄 글 칸은 그 값을 거절한다. 뷰는 칸을 비우고 컨트롤을 `쓸 수 없음({키트의 글})`로 끈다. 뷰는 키트의 거절 값(`InputError`)을 지니고 그 글을 그릴 때의 화면 언어로 지으므로, 언어가 바뀌면 까닭도 새 언어다(UXR-L2, 검토 I9). 칸의 기록은 칸이 실제로 쥔 것이다(`Empty`). 계약과 `ux.md`가 정하지 않은 경우다.
7. **발췌의 잘림**은 잘린 쪽에 `…`를 붙인다(`hbs_cli.md` 8.2의 발췌 줄의 표시를 따름) [출발점]. 해석기의 글이 빈 글이면 `detail`이 없다.
8. **칸의 기록**(`FieldFrame`)은 칸이 쥔 글이다: 글이 있으면 `Text`(보내지 않은 사용자의 글도), 값이 `Unknown`이고 칸이 비었으면 `Hidden`, 그 밖은 `Empty`.
9. **사용자의 글을 지킴.** 칸은 포커스가 있는 동안 사용자가 바꾼 글(조합 중인 글 포함)과, 거부된 글을 새 스냅샷에 맞서 지킨다. 거부는 칸의 글이 바뀌거나, `기본값으로`나 `-`, `+`를 누르거나, 그 키의 값이 새 스냅샷에서 바뀌면 끝난다(`-`, `+`는 49.5가 적지 않은 것을 더했다: 칸을 다시 바꾸는 일이다). 거부된 글이 남은 칸에서 포커스가 나가면 그 글을 다시 보낸다(49.5의 "포커스가 나갈 때, 글이 보이던 값과 다르면").
10. **모양 선택.** 테마 모드와 단추 입체감은 나뉜 고르기다. 선택한 칸의 값을 작업공간으로 보내고, 갱신된 스냅샷의 현재 값을 표시한다. 화면 언어는 두 후보가 있는 콤보 상자다.
11. **Tab의 차례**는 `tab_index`로 정했다: 검색 칸, 범주 둘, 항목마다 컨트롤, `-`, `+`, `기본값으로`, 배너의 단추, 그리고 모르는 키의 목록(키트의 가상 목록은 언제나 tab stop이다. 49.3의 4가 적지 않은 마지막 자리다). 그려지지 않은 것은 들지 않는다.
12. **사라진 것의 포커스.** 포커스가 있던 배너의 단추나 모르는 키의 목록이 다음 스냅샷에서 사라지면 포커스는 검색 칸으로 간다(예: `다시 읽기`를 누른 뒤).
13. **모르는 키의 기록.** `UnknownListFrame::rows`는 그 render에서 목록이 만든 줄 전부이고, 키트의 목록이 크기를 재려고 만드는 대표 줄도 든다. `constructed`는 그 수다.
14. **범주와 조합.** 검색 칸이 조합 중이면 범주를 눌러도 키트가 칸을 비우기를 거절하므로 검색어가 남는다. 기록의 `query`가 그것을 보인다.
15. **그리기** [출발점]: 왼쪽 열은 UI 14에서 220 DIP이며 창 너비의 38% 이내에서 비례하고, 오른쪽 열의 내용이 넘치면 키트 세로 막대와 휠로 마지막 항목까지 이동한다. 창 머리와 바닥 상태줄은 고정된다. 820×520 DIP의 기본 및 +4에서는 네 입체감 선택과 기본값 단추를 같은 줄에 두고, 설명은 왼쪽 남는 폭에서 줄을 바꾼다. 더 좁으면 조작 묶음이 함께 다음 줄로 이동한다. 모르는 키 목록의 높이는 여덟 줄이다. 컨트롤과 단추가 꺼진 까닭은 컨트롤 줄 아래에 흐린 글로 까닭마다 한 번 보인다. 상태 라벨의 색조는 아이콘을 따른다(`Error` → 오류, `Warning` → 경고, 그 밖은 정보). 줄과 배너의 상태 라벨은 자리에서 잘리고 툴팁에 전체 글이 있다.
16. **키트의 거절.** 글 칸이 낸 `Rejected`(키트가 받지 않은 편집. 칸은 그대로다)와 `RenderFailed`는 뷰가 보이지 않는다. 이 뷰에는 알림 사건과 그 줄의 종류가 없다. (단계 전체 검토가 이 읽기의 전제가 거짓임을 찾았다: 키트는 `RenderFailed`를 칸에 그리지 않는다(`hbs_ui.md` 274). 꾸러미 S2-RF-G가 두 사건을 알림 사건으로 넘기게 고쳤다: 49.16.)

## 49.16 키트의 거절과 그리기 실패 (꾸러미 S2-RF-G)

2단계 단계 전체 검토(S2-R)의 honesty-3과 계약의 문제 12를 고쳤다(주도 세션의 판정: S2-R 결정). 49.15의 16의 전제("`RenderFailed`는 키트가 칸에 스스로 그린다")는 거짓이었다: 키트는 같은 사건이 두 번 나가지 않게 막을 뿐 칸에 그리지 않는다(`hbs_ui.md` 274). 그래서 터미널에서 줄바꿈과 함께 복사한 경로를 경로 칸에 붙여 넣으면 키트가 거절해도 까닭이 어디에도 보이지 않았다. 계약 변경은 `SettingsViewEvent`의 갈래 둘과 문구 함수 하나다. `SettingsViewEvent`는 글을 실으므로 `Copy`가 아니다.

1. **사건.** 검색 칸, 글 칸(글꼴 크기와 경로), 화면 언어의 콤보 상자(그 칸의 사건을 넘긴다)가 낸 키트의 `Rejected`는 `SettingsViewEvent::FieldRejected(글)`, `RenderFailed`는 `SettingsViewEvent::RenderFailed(글)`이다. 글은 `field_failure_text(칸의 이름, 키트의 글)`: `{칸의 이름}: {키트의 글}`. 칸의 이름은 항목의 이름(`SettingsItem::label`)이고 검색 칸은 자리 문구 `설정 찾기`다. 예: `Claude의 실행 파일 경로: 줄바꿈은 넣을 수 없음` [출발점]. 설정 창의 칸이 여럿이고 알림은 주 창의 메시지 항목에 보이므로 칸을 이름으로 든다.
2. **뷰 자신의 호출이 받은 거절은 사건이 아니다.** 키트는 거절된 `set_value`의 `Err`를 돌려주면서 `Rejected`도 낸다(`hbs_ui.md` 277: 호출자는 사건이나 `Result` 가운데 하나로 처리한다). 스냅샷의 값을 칸이 받지 못하면(줄바꿈이 든 경로, 49.15의 6) 뷰는 `Result`로 그 까닭을 컨트롤에 보이므로(`쓸 수 없음({키트의 글})`), 그 호출이 낸 `Rejected`는 알림으로 넘기지 않는다. 뷰는 칸마다 그런 거절의 수를 세고, 사건이 올 때 하나씩 지운다. 그래서 새 스냅샷마다 같은 알림이 되풀이되지 않는다.
3. **범주를 누를 때의 검색 칸.** 검색 칸이 조합 중이면 범주를 눌러도 키트가 칸을 비우기를 거절한다(49.15의 14). 그 거절은 사용자의 누르기의 결과이므로 알림이다: 검색어가 왜 남았는지 보인다.
4. **조립.** `FieldRejected`는 `Warning`(사용자가 고칠 수 있는 거절), `RenderFailed`는 `Error`다(`hbstudio.md` 49.8, 49.19의 17, 49.30).
5. **시험.** `tests/settings/kit.rs`: 세 종류의 칸에 줄바꿈이 든 글을 붙여 넣으면 칸의 이름과 키트의 글로 사건 하나이고 아무것도 보내지 않고 쓰지 않는다. 세 종류의 칸의 `RenderFailed`(키트의 칸에서 낸 사건)가 사건 하나다. 칸이 받지 못하는 값은 첫 스냅샷에도 다음 스냅샷에도 사건이 아니고, 그 뒤의 사용자의 거절은 사건이다. `tests/surface/text.rs`(문구 함수), `tests/surface/view.rs`(사건의 값). 변이 셋(거절을 버림, 뷰 자신의 거절을 세지 않음, 갈래를 바꿈)이 각각 잡혔다.
6. **`ux.md`.** `ux.md` 1의 메시지 항목은 알림의 출처로 설정 창을 들지 않는다. 그 줄과 "알림의 글" 표에 이 알림을 더하는 일은 이 꾸러미의 범위 밖이라 주도 세션에 넘긴다.

## 49.17 그린 테마의 기록 (꾸러미 S2-RF-G)

2단계 단계 전체 검토(S2-R)의 tests-1과 계약의 문제 16의 설정 창 몫이다(주도 세션의 판정: S2-R 결정). 테마 모드가 창에 닿는지 볼 곳이 없어서, 조립이 설정 창을 만들 때 모드를 잘못 주거나 설정의 바뀜을 그 창에 적용하지 않아도 아무 시험도 실패하지 않았다. 계약 변경은 `SettingsFrame`의 필드 하나다.

1. **`theme`.** render가 그린 테마: 창의 `UiAppearance`의 모드를 그 창의 모양(`WindowAppearance`)에 맞춰 푼 것(`UiStyle::theme`)이다. render가 기록하기 전에는 `None`이다(그리지 않은 것을 기본값으로 보이지 않는다). 셸의 `ShellFrame::theme`과 같은 값이다(`hbs_shell.md` 48.20의 4). 뷰는 여전히 모양을 바꾸지 않는다(49.10): 기록만 한다.
2. **시험.** `tests/settings/writes.rs`의 `the_frame_records_the_theme_the_render_drew_with`: render 뒤의 기록이 모양의 테마이고, 창의 모양 엔티티에 모드를 `Dark`, `Light`, `Dark`로 줄 때마다 다음 render의 기록이 그 테마다. 고정된 테마를 기록하는 변이가 잡혔다. render 전의 `None`은 `tests/surface/view.rs`의 빈 기록(`SettingsFrame::default()`)이 본다. 조립의 시험은 `hbstudio.md` 49.30의 4다.

## 49.18 3부의 설정 창 치수

`SettingsFrame::metrics: Option<hbs_ui::metrics::UiMetrics>`는 이 설정 창을 그릴 때 실제로 쓴 UI·콘텐츠 글꼴 치수다. 창에 준 공통 `UiAppearance`와 그 창에서 정한 스타일을 사용한다. 호출자는 주 창과 설정 창에 같은 모양 서비스를 주고, 설정 쓰기가 끝나면 각 창을 그린 뒤 각 창의 마지막 프레임을 읽는다. 셸 55.7의 `ShellFrame::metrics`와 같은 타입·의미다. 설정의 요청값, 테마, 설정 파일에 저장한 숫자만으로 그리기를 확인할 수 없다. 그리기 전과 b2 골격에는 `None`이다. 설정 폼의 크기 표시, 적용할 값과 적용 뒤 기록은 서로 구별한다.

S3-G5a는 `render`가 사용한 치수와 테마를 함께 기록하고 `prepare.rs`의 모르는 모드도 원문과 함께 보인다(판정 7.1). `tests/fonts/`에서는 빈 프레임의 치수, UI와 콘텐츠 크기가 다른 설정, 변경을 실제로 그린 뒤 두 값이 뒤바뀌지 않는 경우를 검사한다. 조립 49.31에서는 설정 창에서 UI 글꼴 크기를 바꾸고 쓰기를 마친 뒤 주 창과 설정 창을 각각 다시 그려 기록 둘을 대조한다. 근거는 설계 10장, UX 11·12절, 참고서 24·25절과 S2-CG 결정 34.3이다. 실제 Windows 글꼴의 모양은 소유자의 화면 확인 대상이다.

S3-G5a의 렌더는 같은 스타일 스냅샷에서 꺼낸 테마와 치수를 프레임에 기록한다. 창 없는 시험은 설정 창의 UI 글꼴 칸을 키보드로 고쳐 저장한 바이트를 읽고, 주 창과 설정 창에서 각각 새 UI 크기와 원래의 콘텐츠 크기를 확인한다.

## 6단계의 화면 언어

모양의 첫 항목은 화면 언어이며 영어와 한국어를 고를 수 있다. 파일 값은 `en`과 `ko`다. 후보 선택으로 즉시 설정 서비스에 요청하고 두 창이 같은 설정 스냅샷을 관찰한다. 빈 값의 표시 기본값은 영어다. 잘못된 값이면 원문과 허용 값을 표시한다.

## 꾸러미 FX-UI1b (물결 2)

시험은 `tests/settings/search.rs`, `src/view.rs`와 `src/prepare.rs`의 단위 시험이다.

- **언어 후보의 이름**(FR-UXA-51, `ux.md` 13.2, ADR 0070 B.5). 화면 언어의 후보는 언어마다 자기 언어의 이름 `English`, `한국어`이고 창의 언어와 상관없이 같다. 후보의 id는 파일의 코드(`en`, `ko`)이고 고르면 그 코드를 쓴다. 칸 옆의 이름도 같은 낱말이다(`language_name`). 꾸러미 UXR-L2가 바꿨다: 전에는 코드 옆에 창 언어의 이름(`영어`/`English`, `한국어`/`Korean`)을 보조 글로 달고 창의 언어가 바뀌면 후보를 다시 지었다. 시험: `src/view.rs`의 `each_language_candidate_has_its_own_name_in_both_window_languages`, `hbstudio`의 `tests/lang/windows.rs`의 `the_language_candidates_are_their_own_names_in_both_window_languages`.
- **두 언어의 검색**(FR-UXA-51). 설정 검색은 항목의 영어와 한국어 이름과 설명 어느 쪽에 맞아도 그 항목을 보인다(`visible_items(category, query)`, 언어 인자가 없다).
- **벤치 상태의 라벨**(FR-UXA-24). 벤치 줄은 아이콘과 색조가 있는 `StatusLabel`이다(`set_bench_status_style(icon, tone)`). [안전 상태로]는 보낼 수 없으면 꺼진 모양과 이유다(`set_safety_unavailable`, FX-UI2 요청 4).

## 설정 11: AI 조작을 승인 없이 진행 (계약 59, ADR 0045)

`quality-rules.md` 2장의 11, 키 `agent_operations_without_approval`(`hbs_workspace.md`의 「AI 조작의 승인」). 꾸러미 AIC-S가 본문을 썼다. 표면의 바뀜은 49.2에 적었다(`SettingsControl::Toggle`, `SETTINGS_ITEMS`의 열, `AppearanceSetting`, `SettingChange`, `appearance_change`, `field_refusal`, `controls_unavailable_in`, `FieldFrame::Toggle`, 줄 `TreatedAsOff`와 `WithoutApproval`, 상수 둘). 꾸러미 AIC-TGL이 컨트롤을 키트의 토글로 바꾸고 켜진 동안의 줄을 대화 패널의 머리 아래 줄의 낱말로 바꿨다: `toggle_text_in`, `SETTINGS_TOGGLE_ON`, `SETTINGS_TOGGLE_OFF`(표시 `☑`, `☐`)를 지웠다.

- **자리.** 범주 "에이전트"의 마지막 항목(경로 다섯 뒤). 항목의 이름 `AI 조작을 승인 없이 진행` / `Proceed with AI operations without approval`, 설명은 `ux.md` 11절의 글(두 언어). 설명은 설정 11이 건너뛰지 않는 것을 모두 든다: 무장 확인, AI 벤치 실행마다의 확인(무장 대화상자나 벤치 실행 확인), 변경 검토의 수락과 실행 전 확인, 새 프로젝트 마법사의 사람 몫, 사람만의 동작(계약 59의 4.2절, ADR 0045 B의 11·12).
- **컨트롤.** 키트의 토글(49.5의 `Toggle`, `hbs_ui.md`의 「꾸러미 AIC-TGL: 토글」). 이름은 `AI 조작을 승인 없이 진행`이고 두 상태에서 같다. 켜짐과 꺼짐은 토글의 스위치가 보인다(모양은 키트의 [출발점]). 허가 대화상자의 워치독 토글도 같은 부품이다(`hbs_view_bench.md`). Tab 차례는 그 항목의 컨트롤 자리다(AIC-S와 같다).
- **값.** 켜짐은 값 `true`뿐이다. `false`, 비었음, 잘못된 값은 꺼짐이다. 토글을 누르면(누르기, `Enter`, `Space`) 그 키를 곧바로 쓴다: 켜짐이면 `false`, 꺼짐이면 `true`(ST-6, 건드린 바이트만, 지금 항목과 같다). `기본값으로`는 키를 지운다(꺼짐). 쓰는 동안 `저장 중`, 쓰지 못하면 `저장하지 못함: {원인}`(지금 항목과 같다).
- **켜진 동안.** 줄 `WithoutApproval` `AI 조작 · 승인 없이 진행(설정 11)` / `AI operations · Proceeding without approval (setting 11)`(`Icon::Warning`). 대화 패널의 머리 아래 줄과 같은 낱말이다: 뜻이 같아서다(`ux.md` 3의 둘째 표, 524행의 "같은 뜻에 다른 낱말을 쓰지 않는다". 꾸러미 AIC-TGL. 그 전에는 카드의 승인 축 낱말 `승인 없이 진행` / `Proceeded without approval`이었다). 이 크레이트는 `hbs_schema`에 의존하지 않아 낱말은 상수의 사본이고, 시험이 `ux.md` 3의 그 행(두 언어)과 견준다.
- **잘못된 값.** 줄 `Invalid` `잘못된 값 {원문}: 값의 종류가 맞지 않음`과 줄 `TreatedAsOff` `꺼짐으로 다룸` / `Treated as off`(모양 설정의 `기본값으로 그리는 중`과 같은 자리, `Icon::Info`). 토글은 꺼짐을 보인다. 배너 `잘못된 설정: …`와 조립의 상태 항목에 그 이름이 든다(지금 항목과 같은 차례).
- **쓸 수 없는 파일, 읽기 전.** 지금처럼 모든 컨트롤이 `쓸 수 없음(설정 파일 오류)`나 `쓸 수 없음(찾는 중)`이고, 토글은 `Hidden`이라 스위치를 그리지 않고 이름만 든 꺼진 단추다(켜짐도 꺼짐도 보이지 않는다). 그동안 `SettingsSnapshot::agent_operations_without_approval`은 거짓이다.
- **검색.** 항목은 열이다. 검색과 Tab 차례는 그 자리를 따른다.
- **나눈 입력 검사**(계획 J7, `set_setting`의 판단). 모양 설정 넷의 칸이 보내는 글의 검사 `appearance_change(setting, text)`와 작업공간의 거부를 옮기는 `field_refusal`이 공개 함수다(49.5 "보내기"). 설정 창의 칸과 AI 조작이 같은 둘을 부르므로 같은 입력에 같은 `FieldRefusal`이다. 창의 컨트롤이 모두 꺼진 동안(첫 읽기 전, 쓸 수 없는 파일) 그 이유는 `controls_unavailable_in`이고, 조작은 그것을 가용성의 이유로 먼저 돌려준다(그동안 `Settings::set`은 `NotRead`나 `FileNotUsable`로 거절한다). 입력 타입 `AppearanceSetting`(`Language`, `ThemeMode`, `UiFontSize`, `ContentFontSize`)에는 설정 11과 경로 다섯이 없다: 그 바꿈은 사람만이다(계약 59의 3.6절, ADR 0045 B의 10, D의 21). 조립(AIC-P)이 `hbs_wire::operate::LookSetting`을 이 타입으로 옮기고, `SettingInput::Integer`는 십진 숫자의 글로 준다(칸이 쥐는 꼴).
- 시험: `tests/settings/approval.rs`(자리와 줄, 그린 키트 토글의 상태와 줄의 아이콘(AIC-TGL), 영어 창, 토글의 키와 누르기로 쓰기와 `기본값으로`, 쓸 수 없는 파일에서 스위치 없는 꺼진 컨트롤과 `controls_unavailable_in`, 나눈 입력 검사와 칸의 같은 이유), `tests/settings/writes.rs`(쓰기 사례 다섯을 토글과 `기본값으로`로), `tests/settings/files.rs`, `tests/settings/search.rs`, `tests/surface/items.rs`(항목의 사본, `ux.md` 11의 설명, `AppearanceSetting`), `tests/surface/text.rs`, `tests/surface/view.rs`, `tests/settings/document.rs`(이 문서의 표).

## 꾸러미 BB3-FIX-UI: 모르는 키 목록의 막대 (BB3-UI F1)

- 「이 버전이 모르는 설정」 목록(여덟 행까지 보이는 가상 목록)은 키가 더 많으면 키트의 세로 막대를 보인다(`ux.md` 4절, J57. `VirtualList::set_scrollbar`). `SettingsView::unknown_scrollbar(cx)`가 마지막 paint의 막대다. 시험: `tests/settings/unknown.rs`의 `many_unknown_keys_build_only_the_rows_the_list_shows`.

## 계약 변경 KEY-C: 설정 창의 키와 범주 「키보드」 (ADR 0064, 0065)

- **상태.** 계약(KEY-C, 판정 J133을 담았다). 1은 KEY-G1, 2는 KEY-G2가 구현했다(아래 「꾸러미 KEY-G2」). KEY-G2에는 안전 렌즈의 별도 검토가 붙는다: 녹화 중의 안전 키(2의 「녹화와 안전 키」)를 본다.

1. **설정 창의 키.** (KEY-G1이 구현했다: `SETTINGS_ACTIONS`, `SettingsAction::id`, `key_binding`.) 49.9의 표(`SETTINGS_SEARCH_KEYMAP`)는 기본 표의 선언으로 그대로다. 동작 id는 `FocusSearch` → `settings.search.focus`, `Close` → `settings.window.close`이고 문맥은 `Settings`(`HbsSettings`)다. 정책은 둘 다 `자유`다([hbs_keymap.md](hbs_keymap.md) 12.1절). `install_keymap`은 이 뷰의 선언(`ActionDecl`, `DefaultDecl`)과, id와 키 글자와 gpui 문맥 술어로 gpui 묶음을 짓는 함수로 바뀐다. 등록은 조립의 적용 함수가 한다(`hbstudio.md`의 KEY-C 절). 설정 창에서도 잠긴 `ctrl-shift-f12`와 확대 키가 돈다(지금 그대로).
2. **범주 「키보드」(키 편집기).** `ux.md` 11절의 「키보드 범주」가 화면의 원문이다.
   - 셋째 범주다(`Keyboard` / `키보드`). 설정 항목(`SETTINGS_ITEMS`)이 아니다: 그 행은 설정 키가 아니라 키 파일의 행이다(`quality-rules.md` ST-9). 두 범주와 항목의 차례는 그대로다. `SETTINGS_CATEGORIES`의 손 사본 시험은 KEY-G2가 셋째를 더해 고친다.
   - 입력은 조립이 준다: **등록된 표**(적용에 성공한 유효 표, `hbstudio.md`의 KEY-C 절 2의 6), 작업공간의 `Keymap`의 스냅샷(`hbs_workspace.md`의 KEY-C 절: 파일의 상태, 행의 원문과 이유), 카탈로그, 동작의 제목, 그리고 마지막 적용의 거절(있으면 그 원인). 행(동작, 키, 문맥, 출처, 상태)은 입력이 올 때 배경에서 짓고 render에서 짓거나 거르거나 정렬하지 않는다. 키트의 가상 목록이고 행의 높이는 고정이다.
   - 찾기 둘(제목·id, 키로 찾기)과 충돌만 거르기(`Alt+C`), 행의 동작([키 바꾸기], [키 더하기], [키 없애기], [기본값으로]), 범주 머리의 [모두 기본값으로]와 [키 파일 열기], 파일 오류의 배너와 `다시 읽기`.
   - 뷰는 파일을 쓰지 않는다: 바꿈은 사건(`SettingsViewEvent`의 새 갈래, 이름은 KEY-G2)으로 조립에 가고, 조립이 `Keymap`의 쓰기를 부른다.
   - 시험(KEY-G2): 행이 등록된 표와 같다(출처, 상태, 적용하지 않은 행의 원문). 거절된 새 표의 키는 행에 없고 배너에 원인이 있다. **녹화 중의 안전 키**(ACC-7.20의 (마)): 녹화 창이 떠 있는 동안 `ctrl-shift-f12`가 녹화되지 않고 안전 동작을 정확히 한 번 돌리며, 녹화가 그 키를 삼키거나 녹화하면 시험이 실패한다. 녹화 창이 설정 창의 층에 있고 포커스 경로에 `HbsSettings`가 있다. 찾기 둘과 충돌 거르기가 `fixtures/s12/keymap/`의 사례에서 기대한 행을 남긴다. 녹화: 받을 수 없는 키에서 [받기]가 꺼지고 이유가 보이며, 충돌이 있으면 가려질 행이 보인다. [기본값으로]와 [모두 기본값으로]가 쓰는 바이트가 기대와 같고 뒤의 것은 물음을 거친다. 디스크에서 바뀐 파일에는 쓰지 않는다.

## 꾸러미 KEY-G2: 범주 「키보드」의 구현 (계약 변경 KEY-C 2)

KEY-C 2를 구현했다. 소스는 `src/keys.rs`(키 편집기의 모델: 행, 거르기, 행의 명령, 녹화의 판정, 낱말), `src/view/keyboard.rs`(뷰의 범주 「키보드」, 녹화 창, 물음, 키 가로채기), `src/frame.rs`의 `KeyEditorFrame`과 그 부분이다. 시험은 `tests/settings/keyboard.rs`, 조립의 `tests/key_g2`다.

```rust
// 입력과 뷰(view.rs, view/keyboard.rs)
pub struct KeyEditorInput { pub table: Arc<EffectiveTable>, pub catalog: Arc<Catalog>,
    pub titles: Arc<HashMap<ActionId, UiPhrase>>, pub file: Arc<KeymapSnapshot>,
    pub refusal: Option<Words>, pub write_failure: Option<SettingsWriteFailure> }   // write_failure: 수정 회차 1(J159 F6)                                                 // Clone. table: 등록된 표, refusal: 마지막 거절의 원인 [영어, 한국어]
impl SettingsView {
    pub fn set_keys(&mut self, input: KeyEditorInput, window, cx);               // 조립이 창을 열 때, 키 파일의 사건마다, 적용과 거절마다
    pub fn show_keys(&mut self, window, cx);                                     // 범주 「키보드」를 고르고 검색 칸에 포커스
    pub fn press_key_button(&mut self, button: KeyButton, window, cx);           // 단추를 누름(누르기, 그 단추의 Enter와 같다)
    pub fn select_key_row(&mut self, place: usize, window, cx);                  // 행을 고르고 목록에 포커스(행 누르기와 같다)
    pub fn key_write_refused(&mut self, words: Words, window, cx);               // 곧바로 거절된 쓰기의 이유를 배너에(J159 F5)
}
// 모델(keys.rs, 순수)
pub type Words = [SharedString; 2];
pub fn key_rows(input: &KeyEditorInput) -> KeyRows;                              // 행. 배경에서 짓는다
pub fn filtered(rows: &[KeyRow], filter: &KeyFilter) -> Vec<usize>;              // 거르기. 배경에서
pub fn command_use(input, rows: &KeyRows, row: &KeyRow, command: KeyCommand) -> CommandUse;   // Record(RecordTarget) | Write(Vec<KeymapEdit>) | Off(Words)
pub fn verdict(input, target: &RecordTarget, strokes: &[String]) -> Verdict;      // 녹화의 판정
pub fn edit_block(input) -> Option<Words>; pub fn leaves_no_key(input, row) -> bool;
pub fn row_places(catalog, table, user) -> HashMap<RowRef, Range<usize>>;
pub fn source_word(BindingSource) -> UiPhrase; pub fn reason_words(&RowReason) -> Words; pub fn key_error_why(&KeyError) -> Words;
pub fn key_file_problem_in(lang, &KeymapFile) -> Option<String>; pub fn key_not_stored_in(lang, &WriteRefusal) -> String;
pub fn write_error_in(lang, &KeymapWriteError) -> String; pub fn stroke_text(control, shift, alt, platform, function, key) -> String;
// 기록(frame.rs)
pub struct SettingsFrame { /* … */ pub keys: Option<KeyEditorFrame> }            // 범주 「키보드」를 그렸을 때
pub struct KeyEditorFrame { pub banners: Vec<KeyBannerFrame>, pub rows: Arc<[KeyRow]>, pub visible: Arc<[usize]>,
    pub selected: Option<usize>, pub by_keys: Option<SharedString>, pub conflicts_only: bool,
    pub buttons: Vec<KeyButtonFrame>, pub lines: Vec<SharedString>, pub recorder: Option<RecorderFrame>,
    pub question: bool, pub language: UiLanguage }                               // shown_rows() -> Vec<KeyRowFrame>, button(KeyButton)
pub enum KeyBannerKind { NotRead, FileNotUsable, ChangedOnDisk, NotApplied, NotStored, Writing }
pub enum KeyButton { Row(KeyCommand), ResetAll, OpenFile, SearchByKeys, ConflictsOnly }
pub struct RecorderFrame { pub action, pub shown, pub accept, pub refused: Option<_>, pub conflicts: Vec<_>, pub lines: Vec<_>, pub focus: RecorderFocus }
```

`key_file_problem_in`과 `source_word`는 조립(KEY-G1)에서 이 크레이트로 옮겼다. 조립은 같은 이름으로 다시 내보낸다(중복 구현을 두지 않는다).

**정한 것**(계약이 열어 둔 자리. [출발점]인 것은 소유자 화면 확인표에 오른다).

1. **행.** 카탈로그의 동작 차례로, 동작마다 등록된 표의 그 동작의 묶음을 표의 차례로 한 행씩(진 묶음도 그 상태와 함께), 묶음이 없는 동작은 한 행이다. 그 뒤에 키 파일의 적용하지 않은 행(`NotApplied`, `NoEffect`)이 파일 차례로, 그 뒤에 뿌리의 모르는 항목이 온다. 파일 행의 동작 칸은 `[[bind]] {action의 원문}`, 키 칸은 key의 원문, 상태는 행의 이유다. 같은 행이 한 종류의 충돌에 둘 이상 들면 그 낱말은 한 번만 보인다. 상태 칸은 첫 상태와 `(+n)`, 툴팁에 전체 [출발점].
2. **행과 파일의 짝.** 사용자 묶음을 파일의 행(`RowRef`)에 잇는 것은 등록된 표가 키 파일의 모델이 지은 표와 같을 때뿐이다(`row_places`). 같지 않으면(적용 거절) 행의 고침은 모두 `쓸 수 없음(키를 적용하지 못함)`으로 꺼지고 파일의 행 목록도 싣지 않는다. [모두 기본값으로]와 [키 파일 열기]는 그때도 켜진다: 거절된 파일을 비우거나 고치는 길이다.
3. **행의 동작은 고른 행의 단추다**(toolbar). 단추 넷([키 바꾸기], [키 더하기], [키 없애기], [기본값으로])은 목록 위에 있고 고른 행에 작용한다. 행마다 단추를 두면 가상 목록의 행마다 포커스 자리가 생긴다 [출발점]. 꺼진 단추는 툴팁에 이유를 보인다(`쓸 수 없음(이유)`, `잠긴 키`, `고정 키`, `이 동작에는 키를 줄 수 없음`). 고른 행이 없으면 `쓸 수 없음(고른 행 없음)`, [기본값으로]는 그 동작의 행이 파일에 없으면 `쓸 수 없음(기본값임)`, 키 없는 행의 [키 없애기]는 `쓸 수 없음(키 없음)`, 적용하지 않은 파일 행은 [키 없애기](그 행을 지움)만 켜지고 나머지는 `쓸 수 없음(적용하지 않은 행)` [출발점].
4. **행의 칸 바꾸기(J144 C2).** 키 편집기는 행의 문맥을 바꾸지 않는다. [키 바꾸기]는 사용자 행이면 그 행의 `key` 값만 제자리에서 바꾼다(`SetRowKey`: 행이 자리를 지키므로 같은 키의 승자가 바뀌지 않는다). 기본 행이면 그 기본 묶음의 `unbind`(그 문맥)와 새 키의 `bind`(같은 문맥)를 한 번에 쓴다: 새 행은 파일 끝이라 같은 키·같은 문맥의 사용자 묶음을 이긴다. 그 결과는 녹화 창의 판정이 쓰기 전에 보인다(아래 6). [키 더하기]는 고른 행의 문맥(키 없는 행이면 문맥 없이, 곧 선언한 모든 문맥)에 더한다.
5. **찾기.** 검색 칸의 글은 동작의 제목(두 언어)과 id를 키트의 맞추기로 견준다. [키로 찾기]를 켜면 검색 칸이 포커스를 가진 동안 누른 키를 가로채(아래 7) 키 차례로 받고(둘까지, 셋째는 새로 시작, `Backspace`는 하나 지움, `Tab`·`Shift+Tab`·`Escape`는 칸의 것 그대로), 그 키로 시작하는 행만 남긴다. 받은 키는 단추 곁에 `Ctrl+K Ctrl+S`로 보인다 [출발점]. [충돌만]과 `Alt+C`는 `키의 충돌` 상태가 있는 행만 남긴다. `Alt+C`와 행의 `Enter`([키 바꾸기])는 키 편집기의 부품 키다: 묶음이 아니라 뷰의 키 리스너이고, 그 키에 묶음이 있으면 묶음이 먼저 돈다 [출발점]. 거르기와 행 짓기는 배경 실행기에서 하고, 새 입력을 짓는 동안의 거르기는 짓기를 다시 한다(앞 입력을 잃지 않는다).
6. **녹화의 판정**(`verdict`). 누른 키를 이 문법의 글로 옮겨(`ctrl`, `shift`, `alt` 차례, Windows 키는 `win-`, `fn-`: 문법이 거절해 이유가 보인다) `KeySequence::parse`로 읽고, 그 편집을 키 파일의 행에 적용한 행 목록(`hbs_workspace::edited_rows`)에서 지은 표로 그 행을 판정한다: 적용하지 않으면 그 이유, 적용하면 그 행의 묶음이 드는 충돌의 상대 행(`{충돌의 낱말} · {동작} · {키} · {문맥} · {출처}`). 뒤에 쓰는 바이트와 같은 자리에서 판정하므로(작업공간의 시험 `the_previewed_rows_are_the_rows_written`) 제자리 바꾸기와 파일 끝 더하기의 승자가 그대로 보인다. 쓰는 쪽(`Keymap::write`)은 `check_candidate`로 다시 판정한다. 셋째 키는 받지 않고 `키가 둘보다 많음`이 정보 줄로 보인다. 조합 중에도 도는 동작의 chord는 `조합 중에는 이 키가 돌지 않음`, `Shell`의 글 칸 편집 키(키트의 `EDIT_KEYS`, `AREA_EDIT_KEYS`, 이 꾸러미가 공개했다)는 `글 칸 안에서는 그 칸의 키가 앞선다`.
7. **녹화와 안전 키**(ACC-7.20 (마), 16절의 4). 녹화 창은 뷰의 뿌리(`HbsSettings`) 안의 겹침 층이고 포커스는 그 안의 녹화 칸, [받기], [취소] 셋을 돈다. 뷰는 만들 때 앱의 키 가로채기(`App::intercept_keystrokes`) 하나를 걸고, 그 창의 키만 본다. 녹화 창이 떠 있는 동안(그리고 [키로 찾기]가 검색 칸에 키를 받는 동안) 모든 키를 묶음보다 먼저 멈추고 녹화(또는 찾기)에 준다. 예외는 `ctrl-shift-f12` 하나다: 멈추지 않고 녹화하지 않는다. 그 키는 gpui의 묶음 찾기로 가서 `Settings`의 잠긴 묶음(`MakeSafe`)을 한 번 돌리고, 녹화 칸은 `잠긴 키`를 보이고 [받기]는 꺼진다. 수식키만 누른 것은 녹화하지 않는다. 녹화 칸의 `Escape`는 취소, `Enter`는 받기, `Backspace`는 지우기, `Tab`·`Shift+Tab`은 자리 이동, 단추에서 `Enter`·`Space`는 그 단추다. 녹화 칸은 글을 받지 않는다(입력 처리기가 없어 조합이 시작되지 않는다).
8. **창의 닫기 키와 대화 상자.** 녹화 창이나 물음이 떠 있는 동안 창의 `Close`(`escape`, `ctrl-w`)는 그 대화 상자만 닫는다. 녹화 중에는 가로채기가 키를 먼저 받으므로 `ctrl-w`도 녹화의 키다.
9. **[모두 기본값으로]의 물음.** 키트의 모달 상자(셸의 물음과 같은 부품, `ModalSpec`)를 **설정 창의** 대화 상자 층에 띄운다: 단추를 누른 창이다. 제목 `모든 키를 기본값으로` / `Reset all keys`, 글 `키 파일의 모든 [[bind]]·[[unbind]] 행을 지운다. 판, 주석, 다른 항목은 그대로다.`, 답 [모두 기본값으로] [취소], 처음 포커스와 Escape는 [취소] [출발점]. 파일에 행이 없으면 단추가 `쓸 수 없음(기본값임)`이다.
10. **배너**(범주 「키보드」 안). 첫 읽기 전 `찾는 중`, 사용자 층을 적용하지 않는 파일 `쓸 수 없음(키 파일 오류) · {이유}`(폴더를 모르면 `쓸 수 없음(설정 폴더를 알 수 없음: …)`), 디스크에서 바뀐 파일 `디스크의 키 파일이 바뀜`과 [다시 읽기], 거절된 표 `키를 적용하지 못함: {원인}`, 쓰는 동안 `저장 중`, 쓰지 못한 쓰기 `저장하지 못함: {원인}`(행 패치가 받지 않는 행은 `여기서는 고칠 수 없음`). 그동안 고침의 이유는 같은 상태의 `쓸 수 없음(…)`이다.
11. **지울 수 없는 행(J144 F3).** 뒤 머리 아래에 부분이 있는 행은 행 패치가 `NotATable`로 지우지 않는다. 그 이유는 쓰기를 시도한 뒤 배너 `저장하지 못함: 여기서는 고칠 수 없음`으로 보인다. 행마다 미리 보이지 않는 까닭: 판정하려면 행마다 파일 전체를 다시 해석하는 패치를 불러야 하고(행 2048개에 1 MiB), 한 번에 판정하는 함수는 `hbs_files`의 새 공개 표면이라 정책(`knowledge-files-digest`)과 계약을 바꿔야 한다.
12. **읽는 때.** 범주 「키보드」를 고르면(다른 범주에서 올 때 한 번) `KeysReloadRequested`를 낸다(`hbs_keymap.md` 7.1의 「키 편집기를 열 때」). 조립의 `키: 키 편집기 열기`도 읽는다.
13. **Tab.** 범주가 셋이 되어 범주 단추가 하나 는다(Tab 자리 4). 키 편집기의 단추와 목록은 Tab 자리 200대, 녹화 창은 300대다. 그려지지 않은 것은 들지 않는다.

**시험**(`tests/settings/keyboard.rs`). `the_rows_are_the_registered_table_and_the_rows_not_applied`(fixture의 키 파일 열여섯, 손 카탈로그), `the_conflicts_are_the_states_of_their_rows`(`user-overlap`, `prefix`), `the_searches_and_the_conflict_filter_keep_the_expected_rows`(제목·id·키로 찾기·`Alt+C`, 키로 찾기 중 `ctrl-w`가 창을 닫지 않음), `the_recording_judges_each_key_before_it_is_written`(첫 키, 시스템 키, 부품 키, `win`, 셋째 키, 충돌과 `그래도 묶기`, 쓰는 편집), `the_locked_key_is_not_recorded_and_reaches_its_binding`(뷰 수준의 (마): 시험의 탐침 묶음이 `HbsSettings`에서 한 번 돈다), `the_recording_window_moves_its_focus_among_its_three_places`(행의 `Enter`, Tab, [취소]), `each_command_of_a_row_writes_its_change_or_says_why_not`, `reset_all_asks_first_and_its_default_is_cancel`, `the_file_state_turns_the_edits_off_and_says_why`, `opening_the_key_editor_asks_for_a_read`, `the_rows_are_shared_by_every_render`. 앞 판의 시험이 범주 둘을 셈하던 자리(`surface/items.rs`의 손 사본, `settings/mod.rs`의 Tab 수, `files.rs`, `search.rs`의 기록)는 셋으로 고쳤다.

### 꾸러미 KEY-G2 수정 회차 1 (판정 J159)

1. **잠긴 키 시험의 범위(F1).** 「가로채기가 키를 멈추거나 대화 상자가 떠 있는 모든 상태」다: 녹화 창(녹화 칸, [받기], [취소]), [키로 찾기]가 검색 칸에 키를 받는 동안, [모두 기본값으로]의 물음. 상태마다 `ctrl-shift-f12`가 `Settings`의 잠긴 묶음을 한 번 돌리고, 녹화하거나 찾는 키로 받지 않는다. 시험: 뷰의 `the_locked_key_reaches_its_binding_in_every_state_that_takes_keys`(시험의 탐침 묶음), 조립의 `the_locked_key_runs_once_in_every_state_of_the_key_editor`(실제 `MakeSafe`)와 `the_locked_key_runs_once_while_a_key_is_recorded`.
2. **다시 읽은 파일의 행(F2).** 행 명령과 녹화 창이 겨누는 사용자 행은 자리만이 아니라 내용(종류, `key`·`action`·`context`의 원문)으로 이름 붙인다(`hbs_workspace::RowId`). 녹화 중에 입력이 바뀌어 그 행이 그대로 없으면 녹화 창을 닫고 배너 `저장하지 못함: 행이 바뀌어 다시 고르기`를 보인다. 목록이 아직 앞 파일의 행을 보이는 사이의 명령도 같은 확인으로 쓰지 않는다. 키 파일의 모델도 같은 내용으로 다시 확인한다(`RowChanged`). 시험: 뷰의 `a_row_changed_by_a_read_is_not_written`, 조립의 `a_recording_of_a_row_the_read_changed_writes_nothing`.
3. **곧바로 거절된 쓰기(F5).** 조립은 모델이 곧바로 거절한 쓰기의 이유를 알림과 함께 `key_write_refused`로 편집기에 준다. 편집기는 그것을 배너 `저장하지 못함: {원인}`으로 다음 쓰기를 청할 때까지 보인다.
4. **쓰기 실패의 세부(F6).** 파일 조작의 실패는 설정 파일과 같은 꼴이다: `저장하지 못함: {걸음}: {시스템의 글}`과 남은 임시 파일(`write_failure_text_in`). 행 패치의 거절은 고정 낱말이다: `NotAScalar`·`NotATable`은 `여기서는 고칠 수 없음`, `NoSuchPath`는 `행을 찾지 못함`, `KeyExists`는 `항목이 이미 있음`, `StaleTree`는 `읽은 내용과 맞지 않음`. 한도를 넘는 결과는 `키 파일이 너무 큼: …`과 `행이 너무 많음: …`이다 [출발점].
5. **문맥 없는 행의 [키 없애기].** 사용자 행에 `context`가 없고 그 동작의 문맥이 둘 이상이면, 그 행을 고른 동안 단추 아래에 `행 전체가 지워짐: 모든 문맥({문맥들})의 키`를 보인다. [키 없애기]는 그 행 하나를 지우므로 모든 문맥의 그 키가 함께 없어진다 [출발점]. 시험: `refusals_failures_and_a_whole_row_are_said`.

## 꾸러미 UXR-VIS: 치수

- 간격과 높이는 키트의 이름 붙은 단계이고(`hbs_ui.md`의 「꾸러미 UXR-VIS」), 크레이트의 단위 시험 `dimension_literals`가 리터럴이 없음을 본다. 남은 치수는 이름 붙은 상수(폭, 목록·대화상자 높이, 표지의 모양)이고 그 시험의 예외 목록에 이유와 함께 있다.
- 분류 열은 시작선으로 감싸고, 항목 열의 좌우는 시작선, 위아래는 Inset이다.

## 꾸러미 UXR-FLOW: 항목 보이기

- `SettingsView::show_item(key, window, cx)`는 그 항목의 범주를 고르고 찾기 칸에 창의 언어로 된 항목 이름을 넣어 그 항목을 보이며, 포커스를 찾기 칸에 준다. 값을 바꾸지 않는다. 조립의 다음 동작 `NextAction::Setting`(에이전트 경로의 이유, 설정 11의 줄)이 부른다. 시험: `hbstudio`의 `tests/flow/actions.rs`.

## 꾸러미 UXR-FIN: 시스템의 글의 표지

- 설정 파일과 키 파일을 읽지 못함, 경로를 확인하지 못함, 쓰지 못한 키의 원인(걸음과 남은 임시 파일)의 시스템의 글은 모두 운영체제의 표지 뒤에 선다(`운영체제 원문: …`, `hbs_workspace::document_words::system_text_in`). 코드가 없는 실패는 `시스템의 글 없음`이다(판정 J85).

## 꾸러미 UXR-W3N: 경로 항목의 [찾아보기…] (계약 변경 UXR-C4, ADR 0072의 결정 3)

화면의 규칙은 `ux.md` 11절의 [출발점] 「경로의 글 칸 곁에는 [찾아보기…]」다. 요구는 ACC-7.49다.

- 경로 항목 다섯(Claude, Codex의 셋, Copilot)의 글 칸 뒤, [기본값으로] 앞에 단추 [찾아보기…] / [Browse…](`SETTINGS_BROWSE`, 포커스 차례는 그 항목의 둘째)가 있다. 컨트롤이 꺼진 동안(설정 파일 오류, 칸에 담을 수 없는 값) 같은 이유로 꺼진다.
- 누르면 `SettingsViewEvent::BrowseRequested(SettingKey)`를 낸다. 시스템 경로 창은 조립이 연다(`hbstudio.md`의 「꾸러미 UXR-W3N」). 조립이 고른 경로를 `SettingsView::browsed(key, path, window, cx)`로 주면 그 칸에 넣고 `Enter`를 친 것과 같이 쓴다: 다듬지 않고, 거부는 칸에 남아 그 이유를 보인다. 컨트롤이 꺼져 있으면 아무것도 하지 않는다. 뷰는 PATH를 찾지 않고 아무것도 띄우지 않는다.
- 시험: 조립의 `tests/uxr_w3n`(창 없는 앱 시험)이 본다.
