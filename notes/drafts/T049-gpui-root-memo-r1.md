# T049 지시서 초안의 넘김 메모 (reviewer-hbstudio-1 → reviewer-hbstudio-2)

- 작성: reviewer-hbstudio-1, 2026-11-17 09:5x. 매니저의 초안 재배치(T049 초안은 reviewer-hbstudio-2)로 쓰던 것을 넘긴다. 아래 "초안 본문"은 지시서의 꼴을 다 갖췄다. 다만 인용 블록의 A~H는 매니저가 아직 정하지 않았다.
- 이 파일은 넘김용 메모다. 지시서로 낼 파일은 받는 쪽이 따로 만든다. 이 파일은 고치지 않는다.

## 초안을 쓰며 직접 확인한 사실(근거와 함께)

1. **futures 고정판이 부딪힌다(인용 블록 E).**
   - 고정 커밋(e8bc16a)의 Zed 루트 `Cargo.toml` 638행이 `futures = "0.3.34"`다. gpui와 gpui_windows의 매니페스트는 `futures.workspace = true`다(cargo 캐시의 고정 커밋 체크아웃에서 매니페스트만 읽었다. gpui 계열은 Apache-2.0).
   - 지금 main의 우리 매니페스트는 `=0.3.31`이다. Cargo는 semver가 맞는 0.3.x 둘을 함께 두지 않으므로, 이대로는 lock이 풀리지 않는다고 본다. 실제로 풀어 보지는 않았다.
   - T002 스파이크의 lock은 futures 0.3.34로 풀렸다.
2. **serde_json 기능이 번진다(인용 블록 F).**
   - 같은 파일 898행이 `serde_json = { version = "1.0.144", features = ["preserve_order", "raw_value"] }`다. 897행의 serde에는 `rc`가 있다. gpui는 `serde_json.workspace = true`다.
   - T002의 Windows 그래프(`evidence/windows-packages.json`)에 indexmap 2.14.2가 있다. 판은 serde 1.0.229, serde_json 1.0.154로 우리 고정과 같다.
3. **windows 판(인용 블록 C).**
   - T002 lock의 windows 0.62.2를 쓰는 것: accesskit_windows, gpu-allocator, gpui, gpui_windows, tauri-winrt-notification, wgpu-hal.
   - 0.57.0은 sysinfo가, 0.61.3은 windows-capture와 zed-scap이 쓴다.
   - T002의 Windows 그래프에는 0.62.2 하나뿐이다. Zed의 요구는 `windows-core = "0.62"`이고, windows는 `0.62`다(1017·1018행).
4. **gpui의 `test-support`(인용 블록 D)**는 proptest, postage, web-time, futures-concurrency와 collections·http_client의 시험 기능을 켠다(gpui `Cargo.toml`의 `[features]`).
   - T002 lock에 web-time만 있고, postage·futures-concurrency·proptest는 없다. 켜면 새 패키지가 lock에 든다.
   - 그 라이선스는 확인하지 않았다.
5. **gate의 지금 모습.**
   - R2는 이름(`^gpui(?:_|$)`)으로 모든 모듈의 외부 의존을 거절한다(`tools\gate.ps1`의 `Check-Architecture`).
   - 라이선스 단계의 "N external packages checked"는 lock 전체 metadata의 외부 패키지 수다.
   - clippy와 시험 단계의 cargo에 `-j`가 없다.
   - `deny.toml`에 `[graph] targets`가 없다.

## 확인하지 못한 것

- cargo-deny의 `[graph] targets`가 gate처럼 `--metadata-path`로 metadata를 줄 때도 S5(`--manifest-path`로 돌린 변형)와 같은 결과를 내는지.
- futures를 0.3.34로 올렸을 때의 실제 lock과 기존 시험의 결과.
- `preserve_order`가 켜진 채로 기존 시험이 모두 통과하는지(키 순서에 기댄 시험이 있는지).
- test-support가 끌어오는 패키지의 라이선스.

## 리뷰 배정에 대해

`reviewer.md` 2절은 "자기가 초안을 쓴 지시서로 만들어진 작업의 리뷰는 다른 리뷰어가 맡는다"고 적는다. 이 메모를 바탕으로 지시서를 완성하면, 리뷰어 1이 T049 지시서의 일부를 쓴 셈이 된다. 리뷰를 누가 할지는 매니저가 정한다.

---

# 초안 본문

# T049 gpui를 루트 워크스페이스에 넣기: UI 계층의 gate 행, Windows 대상의 라이선스 검사, 빈 창 하나 (`hbstudio`)
- task: T049-gpui-root | assignee: dev-b | worktree: D:\hbstudio-wt\dev-b
- branch: task/T049-gpui-root | base: main@__MAIN__ | Instruction-Rev: 10

> 초안(reviewer-hbstudio-1, 2026-11-17). UI 나눔(`notes\drafts\UI-M1-split.md`)의 U0이다. 기준은 T042가 병합된 main이다(같은 gate 파일을 고친다). 리뷰는 reviewer-hbstudio-2가 gate를 고치는 작업의 절차(main의 사본과 후보 커밋의 사본 둘)로 한다.
>
> **매니저가 정할 것.** 정한 뒤 "매니저 결정"으로 옮기고 이 인용 블록은 지운다. E와 F는 초안을 쓰며 찾은 것이다. 둘 다 정하지 않으면 이 작업이 빌드되지 않거나, 빌드 선택에 따라 기존 모듈의 동작이 달라진다.
>
> | # | 무엇 | 선택지 | 권고와 이유 |
> |---|---|---|---|
> | A | **gate의 cargo 병렬 수.** gpui가 들어오면 다섯 worktree의 gate가 모두 gpui 그래프(Windows 대상 273개, S4)를 빌드한다. 지금 gate는 병렬 수를 정하지 않아 cargo의 기본값(이 PC는 16)으로 돈다. 메모리 여유는 10 GiB쯤이다 | (가) gate가 clippy와 시험 단계의 cargo에 상수 `-j 4`를 넘기고 출력에 보인다. (나) `.cargo/config.toml`의 `[build] jobs = 4`. 이 저장소 안의 모든 cargo에 걸린다(새 보호 파일). (다) 정하지 않는다 | **(가).** 검증은 gate 하나로 하고(`AGENTS.md` 5절), gate가 띄우는 cargo가 메모리를 가장 많이 쓴다. 상수라서 설정이나 환경 변수가 아니다(`quality-rules.md` 2장). 값은 `AGENTS.md` 5절의 권고 4와 같다. (나)는 개발자와 리뷰어의 다른 cargo 명령까지 바꾸고 보호 파일이 하나 는다. 첫 빌드는 S4의 98초보다 길어진다. 그 시간은 보고서로 잰다 |
> | B | **`tools\test-gate.ps1`에 이번 규칙의 사례를 더하는가.** T042가 그 스크립트를 끝까지 돌게 고치는 중이고, T042는 사례를 더하지 못하게 했다 | (가) 더한다: 라이선스 검사의 대상 한정(Windows 그래프의 의존은 계속 거절되고 다른 OS 전용 의존만 빠진다), R2, UI 계층의 행. (나) 더하지 않는다. T039·T042처럼 임시 변경으로 보이고 보고서에 붙인다 | **(가). 적어도 라이선스 검사의 대상 한정은 넣는다.** 이번 변경은 검사를 좁힌다. 좁힌 필터가 Windows 그래프의 의존까지 빼는 회귀는 통과로만 보여서 아무도 모른다. 사례는 lock에 이미 있는 것과 path 크레이트로 오프라인에서 만들 수 있다(지금의 `probe_ext` 방식에 대상 조건만 붙인다). R2와 UI 행은 (나)로 해도 된다 |
> | C | **`windows` 크레이트의 판 셋(0.57.0, 0.61.3, 0.62.2)이 lock에 든다** | (가) 그대로 둔다. Windows 그래프에 판이 하나인지 보고서로 확인한다. (나) gate가 Windows 그래프의 `windows` 판이 하나인지 검사한다 | **(가).** T002의 Windows 그래프(`evidence/windows-packages.json`)에는 0.62.2 하나뿐이다. 0.62.2는 `hbs_rpc`의 `=0.62.2`와 같고 gpui·gpui_windows의 요구(`0.62`)를 채운다. 0.57.0(sysinfo가 씀)과 0.61.3(windows-capture, zed-scap이 씀)은 lock에만 있고, 지금의 기능으로는 Windows에서 빌드되지 않는다. `dependencies.md`의 "gpui를 루트에 넣을 때 판을 다시 맞춘다"는 이미 맞아 있다 |
> | D | **빈 창 실행 파일의 확인 범위.** gate의 시험은 사용자의 화면에 창을 띄우면 안 된다. 다른 프로세스의 창을 열거하거나 읽는 것은 금지다(`AGENTS.md` 3절) | (가) gpui의 시험 플랫폼으로 창 없이 시험한다(창 하나가 열림, 제목, 마지막 창을 닫으면 앱이 끝나는 연결). 이를 위해 `hbstudio`의 dev 의존 gpui에 `test-support` 기능을 승인한다. release exe의 PE 서브시스템은 파일의 바이트로 확인한다. 실제로 띄워 보는 것은 모두 "사용자 확인 필요"다. (나) 창 없는 시험 없이 빌드와 PE 확인만 하고, 나머지는 사용자 확인. (다) (가)에 더해 개발자가 release exe를 한 번 띄워, 몇 초 살아 있는지와 stderr만 보고 PID로 끝낸다(창은 읽지 않는다) | **(가).** 정상 닫기로 프로세스가 끝나는지는 T002 뒤로 아무도 확인하지 못했다. 그 연결은 창 없는 시험으로 볼 수 있다. (다)는 창을 읽지 못해 더 알 수 있는 것이 적고, 사용자가 쓰는 화면에 창이 뜬다. 대가: gpui의 `test-support`는 T002의 lock에 없던 패키지를 더한다(postage, futures-concurrency, proptest와 그 전이 의존. web-time은 이미 있다). 새로 내려받고, dev 그래프로 라이선스 검사를 받는다(`include-dev = true`). 그 라이선스는 이 초안에서 확인하지 않았다. 목록 밖이 나오면 (나)로 물러선다<br>덧붙임: release exe는 GUI 서브시스템이라 탐색기에서 띄우면 stderr가 보이지 않는다. 이 작업에서는 시작 실패를 0이 아닌 종료 코드와 stderr의 원인으로 낸다(터미널에서 띄우면 보인다). 탐색기에서 띄웠을 때 원인을 보이는 일은 셸 작업(U2)로 넘기기를 권한다 |
> | E | **futures의 고정판(빌드를 막는다).** 고정 커밋의 Zed 워크스페이스 매니페스트가 `futures = "0.3.34"`를 요구하고, gpui와 gpui_windows가 그것을 물려받는다. 우리 매니페스트는 `=0.3.31`로 고정했다(지금 main: `hbs_rpc`의 일반·dev, `hbs_agent`의 일반·dev, `hbs_hilbench`의 dev, `hbs_hilbench_double`의 dev). Cargo는 0.3.x 둘을 함께 두지 않으므로 lock을 만들 수 없다. T002의 lock은 0.3.34로 풀렸다 | (가) 이 작업에서 모든 `=0.3.31`을 같은 기능 그대로 `=0.3.34`로 올린다. (나) futures만 올리는 짧은 앞 작업을 따로 둔다 | **(가).** 올리는 것만으로는 쓸모가 없고, 이 작업이 그것 없이는 빌드되지 않는다. lock을 바꾸는 작업은 한 번에 하나라 나눠도 빨라지지 않는다. 기존 시험 전부가 같은 gate에서 확인한다. `dependencies.md` 1장의 futures 행은 매니저의 문서 커밋에서 고친다 |
> | F | **serde_json 기능의 번짐.** 같은 Zed 매니페스트가 `serde_json = { version = "1.0.144", features = ["preserve_order", "raw_value"] }`(serde에는 `rc`)를 요구하고 gpui가 물려받는다. Cargo는 함께 빌드하는 패키지의 기능을 합친다. 그래서 워크스페이스 전체를 빌드하는 gate와 제품에서는 우리 모듈의 serde_json에도 `preserve_order`가 켜진다. `serde_json::Map`이 키를 정렬하지 않고 넣은 순서로 둔다. 패키지 하나만 빌드하면(`cargo test -p hbs_rpc`, 지식 통로 실행 파일만의 release 빌드) 꺼진다. 같은 코드가 빌드 선택에 따라 다른 바이트의 JSON을 낸다 | (가) 우리 serde_json 선언에도 gpui가 켜는 기능을 같이 켜서, 어떤 빌드 선택이든 같은 serde_json이 되게 한다. (나) 그대로 두고 보고서에 적는다. gate가 시험하는 것은 워크스페이스 빌드다 | **(가).** 시험한 바이트와 배포하는 바이트가 빌드 선택에 따라 갈리면 안 된다. 지식 통로 실행 파일과 대역은 따로 빌드될 수 있다. 바꾸는 것은 선언마다 기능 이름 하나다. `indexmap`은 이미 gpui 그래프에 있다(T002 Windows 그래프 2.14.2). 두 선택지 모두 gate에서는 `preserve_order`가 켜진 채 기존 시험이 돈다. 키 순서에 기댄 시험이 있으면 어느 쪽이든 드러난다(수용 기준 5) |
> | G | **Zed 출처의 검사.** `dependencies.md` 6장은 "이 저장소에서 오는 것은 전부 같은 커밋이다", "직접 의존으로 쓰는 것은 1장의 것뿐이다"이고, 1장은 gpui를 모델·UI 계층에, gpui_platform을 UI 계층에 둔다. 지금 gate의 R2는 이름(`^gpui`)으로만 보고, cargo-deny는 출처가 Zed이고 rev가 적혔는지만 본다. 다른 커밋의 Zed 크레이트가 함께 들어오거나, gpui_windows나 sum_tree를 직접 의존으로 두어도 통과한다 | (가) gate가 본다: lock의 Zed 출처 패키지가 모두 한 커밋이다. Zed 출처의 직접 의존은 gpui(모델·UI 계층)와 gpui_platform(UI 계층)뿐이다. (나) 지금처럼 이름으로 R2만 보고 나머지는 리뷰가 본다 | **(가).** 이 규칙들은 gpui가 들어오는 이 작업부터 살아난다. 매니페스트의 `rev`는 전체 해시로 고정하므로, 특정 해시 값을 gate에 다시 적지는 않는다(올릴 때 고칠 곳이 둘이 된다) |
> | H | **`hbstudio`의 허용 의존.** overview 5장의 그림은 `hbstudio ─▶ hbs_view_*`이고, 아래 줄로의 의존은 모두 허용한다. 4장은 `hbstudio`를 "조립만"으로 둔다 | (가) 뷰, `hbs_shell`, `hbs_ui`, `hbs_project`, 순수 넷. IO 계층은 직접 쓰지 않는다. (나) 아래 줄 전부(IO 계층 포함) | **(가).** 조립에 필요한 서비스는 모델 계층이 묶는다(`AGENTS.md` 4절의 `hbs_project`). 실행 파일이 IO 모듈을 직접 쓰면 뷰를 거치지 않는 연동 경로가 생긴다. 순수 넷은 뷰와 같은 범위라 넣어 둔다. 그래서 뒤의 UI 작업마다 gate를 고치지 않아도 된다 |

## 문제

UI 쪽 작업(위젯 키트, 셸, 뷰)은 모두 gpui가 루트 워크스페이스에 있어야 시작할 수 있다. 지금은 세 가지가 막는다.

1. **gate가 gpui를 받지 않는다.**
   - 구조 검사의 R2(`tools\gate.ps1`의 `Check-Architecture`)는 모든 모듈의 gpui 의존을 거절한다.
   - UI 계층의 패키지(`hbs_ui`, `hbs_shell`, `hbs_view_*`, `hbstudio`)는 분류 표에 없어 "Unclassified workspace module"이 된다(overview 5장 보충).
2. **라이선스·출처 검사가 실패한다.** 지금 정책(`deny.toml`)은 대상을 거르지 않는다. gpui의 lock 전체에는 다른 OS 전용의 MPL-2.0 셋(cbindgen, dwrote, option-ext)과 허용하지 않은 git 출처 넷(gfx-rs/wgpu, zed-industries의 font-kit·oo7·wasm_thread. 16개 패키지)이 있다. Windows 대상 그래프에는 둘 다 없다(S5).
   - 사용자 결정(2026-11-17, 결정 대기 4번 (가)): 검사를 Windows 대상 그래프로 한정한다.
3. **실행 파일이 없다.** `hbstudio` 패키지가 아직 없다.
   - T002 스파이크의 exe는 콘솔 서브시스템이었다. 탐색기에서 띄우면 콘솔 창이 함께 떴다(T002 리뷰).
   - 정상 닫기(제목 표시줄, Alt+F4)로 프로세스가 끝나는지는 아직 아무도 확인하지 못했다.

초안을 쓰며 찾은 것(인용 블록 E·F): gpui가 물려받는 Zed의 워크스페이스 의존이 우리 고정판과 부딪힌다(`futures`). 기능도 우리 모듈로 번진다(`serde_json`의 `preserve_order`). 고정 커밋의 Zed 루트 `Cargo.toml` 638행과 898행이다. gpui·gpui_windows의 매니페스트는 `futures.workspace = true`, `serde_json.workspace = true`다.

## 목표

1. gpui와 gpui_platform이 루트 워크스페이스의 의존이 된다. 고정 커밋은 T002가 고른 Zed v1.28.1의 `e8bc16acee5ae1937600d571d441c4b5d7b0d288`이다. Zed의 `[patch.crates-io]`와 rustflags는 복제하지 않는다(T002, `dependencies.md` 3장).
2. 실행 파일 `hbstudio`가 빈 창 하나를 띄우고, 마지막 창을 닫으면 끝난다. release exe는 탐색기에서 띄워도 콘솔 창이 함께 뜨지 않는다.
3. gate가 UI 계층과 모델 계층의 gpui를 받고, 그 밖에서는 거절한다(R2, 결정 3).
4. 라이선스·출처 검사가 Windows 대상(x86_64-pc-windows-msvc) 그래프를 본다. 그 그래프 안의 검사는 지금보다 약해지지 않는다.
5. 기존 모듈과 시험이 gpui가 든 워크스페이스에서 그대로 돈다(인용 블록 E·F).

## 매니저 결정

(인용 블록의 A~H를 정한 뒤 옮긴다.)

1. **라이선스·출처 검사의 범위는 Windows 대상 그래프다**(사용자 결정 2026-11-17, 결정 대기 4번 (가)). 다른 OS를 지원하게 되면 다시 본다. ADR과 `dependencies.md` 5장은 매니저의 문서 커밋으로 들어가 있다.
2. **gate는 모든 작업에서 워크스페이스 전체(gpui 포함)를 빌드하고 시험한다**(UI 나눔 3절 9의 앞의 것). 코어 작업의 gate만 따로 줄이지 않는다.
3. **UI 계층의 행은 이번에 한꺼번에 넣는다.** 뒤의 UI 작업마다 gate를 고치지 않게 하기 위해서다. 행은 overview 4·5장에서 옮긴다.

   | 모듈 | 허용 워크스페이스 의존 | gpui | gpui_platform |
   |---|---|---|---|
   | `hbs_ui` | 없음(다른 `hbs_*`를 모른다) | 허용 | 허용 |
   | `hbs_shell` | `hbs_ui`(특정 패널과 도메인 타입을 모른다) | 허용 | 허용 |
   | `hbs_view_<이름>` | `hbs_project`, 순수 넷, `hbs_ui`, `hbs_shell`. 다른 뷰와 IO 계층은 안 된다(R4) | 허용 | 허용 |
   | `hbstudio` | 인용 블록 H | 허용 | 허용 |
   | `hbs_project` | 지금 그대로 | 허용 | 안 됨 |
   | 그 밖의 모든 패키지(순수, IO, 지식 통로, 대역) | 지금 그대로 | 안 됨 | 안 됨 |

   - 뷰는 `hbs_view_` 뒤에 이름이 붙은 패키지다. 그 꼴이 아닌 이름(예: `hbs_view`, `hbs_views`)은 지금처럼 분류되지 않은 모듈이다.
   - 지식 통로가 gpui를 받지 않는 것은 T042 결정 3 그대로다.
   - gpui_platform을 UI 계층에 두는 것은 `dependencies.md` 1장의 "쓸 수 있는 곳"이다.
4. **고정과 patch**: 위 목표 1. T002가 확인한 대로 patch 0건, 추가 rustflags 없음으로 시작한다. Zed의 async-task fork를 쓰지 않는 데서 오는 차이는 최소 창 밖에서 확인되지 않았다(`dependencies.md` 3장). 이상이 보이면 먼저 그것을 의심하라고 보고서에 적는다.
5. **문서 쪽**(ADR, `dependencies.md`의 1·5·6장, overview 5장의 R2 보충)은 매니저의 문서 커밋으로 들어가 있다. 어긋나는 곳을 찾으면 고치지 말고 보고서에 적는다.
6. **담당과 리뷰.** 담당은 dev-b다. 리뷰는 reviewer-hbstudio-2가 main의 gate 사본과 후보 커밋의 gate 사본 둘로 한다(`reviewer.md` 3절).

## 필독

- `AGENTS.md` (Instruction-Rev 10. 3절의 Zed 크레이트와 라이선스, 화면 읽기·입력 합성 금지, 4절의 표와 규칙 1~7, 5절의 메모리와 병렬 수, 6절의 보호 경로)
- `docs\architecture\dependencies.md` 1·2·3·5·6장(매니저의 문서 커밋 뒤)과 그 커밋이 더한 ADR(라이선스 검사의 범위)
- `docs\architecture\overview.md` 4장의 UI 행과 `hbs_project` 행, 5장(그림, R1~R5와 보충, 개발 전용 규칙)
- `docs\architecture\quality-rules.md` 2장(설정은 표에 있는 것뿐), LC-1~LC-5, LN-1~LN-6, TS-6, WU-8
- `tools\gate.ps1` 전부, `tools\test-gate.ps1` 전부, `deny.toml`
- `D:\hbstudio-wt\coord\tasks\T002-gpui-spike\`
  - `report-r1.md`: 고정 커밋과 빌드 조건, patch와 rustflags, 의존성과 출처
  - `review-r1.md`: F1(LC-3), 콘솔 서브시스템의 관찰, dev 빌드가 실행 중에 셰이더 소스를 읽는 것
  - `s4-build.md`(빌드 시간과 크기), `s5-licenses.md`(그래프별 라이선스와 출처, cargo-deny 변형의 결과)
- `D:\hbstudio-wt\coord\tasks\T042-gate-knowledge-row\brief.md`와 그 보고서·리뷰(gate를 고치는 작업의 틀, 임시 변경으로 보이는 방법, test-gate의 고침)
- `D:\hbstudio-wt\coord\notes\drafts\UI-M1-split.md` 2절 U0과 3절 9

## 제약

### 수정 가능 경로
- Cargo.toml
- Cargo.lock
- deny.toml
- tools/gate.ps1
- tools/test-gate.ps1
- crates/hbstudio/**
- crates/*/Cargo.toml (인용 블록 E·F의 줄만)

### 이번에 허용하는 보호 경로
- Cargo.toml (members에 `crates/hbstudio`, 워크스페이스 의존에 gpui·gpui_platform)
- Cargo.lock (gpui 그래프와 결정 E·F에 따른 것만)
- deny.toml (검사 대상을 Windows 대상으로 한정하는 것과 그 주석)
- tools/gate.ps1 (구조 검사의 UI 행·R2·Zed 출처, 라이선스 단계의 대상과 출력, 병렬 수)
- tools/test-gate.ps1 (인용 블록 B의 사례)
- crates/hbstudio/Cargo.toml (새 패키지)
- crates/*/Cargo.toml (기존 패키지는 인용 블록 E의 futures 판과 F의 serde_json 기능 줄만)

### 접점
- 쓰는 접점: 없음 | 제안할 접점: 없음

### 승인된 의존성 변경
- gpui, gpui_platform: `https://github.com/zed-industries/zed`, `rev = "e8bc16acee5ae1937600d571d441c4b5d7b0d288"`(전체 해시). 기능은 upstream 기본값이다(T002). `hbstudio`의 일반 의존이다.
- 인용 블록 D (가)이면: `hbstudio`의 dev 의존 gpui에 `test-support` 기능. 그 기능이 끌어오는 패키지(lock에 새로 든다)는 보고서에 이름, 판, 라이선스를 적는다. 허용 목록 밖이 있으면 기능을 켜지 않고 멈추고 보고한다.
- 인용 블록 E (가)이면: 모든 `futures = "=0.3.31"`을 `=0.3.34`로. 기능은 그대로다.
- 인용 블록 F (가)이면: 기존 serde_json 선언에 gpui가 켜는 기능(`preserve_order`). 판(`=1.0.154`)은 그대로다.
- 그 밖의 직접 의존은 바뀌지 않는다: serde `=1.0.229`, serde_json `=1.0.154`, windows `=0.62.2`. `hbstudio`에 다른 외부 크레이트(anyhow, log 포함)를 더하지 않는다.
- 내려받는 것은 crates.io와 Zed의 고정 커밋뿐이다(`dependencies.md` 6장). cargo 캐시에 이미 있으면 내려받지 않는다.

### 범위 밖
- `hbs_ui`, `hbs_shell`, `hbs_view_*` 패키지를 만드는 일(U1, U2). 이 작업은 그 행만 gate에 넣는다.
- 앱이 그리는 제목 표시줄, 테마, 글꼴, 아이콘, 설정, UI 상태 파일, 로그. 빈 창에는 아무것도 그리지 않는다.
- `hbs_project`에 gpui를 더하는 일(U3b). 이 작업은 gate가 그것을 받게만 한다.
- 그리기 코드가 UI 모듈 밖에 없는지의 검색(R2의 뒷부분). 리뷰가 overview 5장의 확인 방법으로 본다.
- 설치본과 고지문 묶음(M8), 다른 OS, Zed의 코드 가져오기(LC-4, 결정 대기 5번)
- `crates/**`의 소스와 시험(`crates/hbstudio/**` 밖). 인용 블록 F 때문에 기존 시험이 실패하면 고치지 않는다(수용 기준 5).
- `AGENTS.md`, `docs/**`(매니저 결정 5)

### 그 밖의 제약
- **Zed 저장소의 코드.** gpui 계열 밖의 크레이트를 열지 않는다(LC-2, `AGENTS.md` 3절). gpui의 예제를 고쳐 쓰면 LC-3대로 파일 머리 주석과 고지문 양쪽에 출처를 남긴다. 출처는 저장소, 커밋, 파일 경로, 라이선스다. 고지문의 자리는 `crates/hbstudio/` 안에서 네가 정하고 보고서에 적는다(T002 리뷰 F1).
- **창.** gate의 시험은 실제 창을 띄우지 않는다. 인용 블록 D가 정한 것 밖에서 실행 파일을 띄우지 않는다. 화면, 창 목록, 창 상태를 읽는 도구를 쓰지 않는다. 입력을 합성하지 않는다(`AGENTS.md` 3절). 띄웠다면 자기가 띄운 PID만 끝낸다.
- **설정과 환경.** `hbstudio`는 설정 파일과 환경 변수를 읽지 않고, 파일을 쓰지 않는다(`quality-rules.md` 2장).
- **임시 변경.** 수용 기준 9~11의 확인은 커밋하지 않는 임시 변경으로 한다. 대상은 임시 패키지, 루트 `Cargo.toml`의 members, 그에 따른 `Cargo.lock`이다.
  - 끝나면 되돌리고, 턴을 끝낼 때 worktree가 깨끗해야 한다. `git stash`는 쓰지 않는다.
  - 임시 변경 때문에 외부 패키지를 새로 내려받지 않게 한다. 이미 lock에 있는 크레이트와 path 크레이트를 쓴다.
- **`tools\test-gate.ps1`.** 이 작업에서 돌리는 것을 허용한다. 그 worktree를 혼자 쓸 때만 돌리고(스크립트 머리의 주석), 끝난 뒤 `git status --porcelain`이 비어 있어야 한다. 남긴 `target\review-probe`와 `target\gate-tests`는 네가 지운다.
- **빌드.** gpui가 든 워크스페이스는 `-j 4`처럼 병렬 수를 줄여 빌드한다(`AGENTS.md` 5절). cargo는 한 번에 하나만 돌린다. gate와 시험은 PowerShell에서 직접 돌린다. `CARGO_TARGET_DIR`과 `RUSTUP_TOOLCHAIN`을 설정하지 않는다.
- `.ps1` 파일은 ASCII이고 줄바꿈은 LF다(`AGENTS.md` 5·6절).

## 수용 기준

gate가 도는 시험, 임시 변경의 출력, 보고서로 확인할 수 있어야 한다.

의존과 lock

1. 루트 워크스페이스가 gpui와 gpui_platform을 Zed 저장소의 고정 커밋(전체 해시)으로 받는다. `[patch]`, rustflags, `.cargo` 설정(인용 블록 A (나)가 아니면)이 없다. `hbstudio`의 직접 의존은 승인된 것뿐이다.
2. 보고서에 `cargo tree --locked --target x86_64-pc-windows-msvc -e normal,build --prefix none`로 센 Windows 그래프를 붙인다.
   - 외부 패키지 수를 적고, S5의 272개와 다르면 더해지고 빠진 이름과 판을 적는다.
   - 이 그래프의 git 출처는 Zed 하나다.
   - `windows`의 판을 적는다(인용 블록 C). lock에만 있는 판은 어디서 오는지 적는다(`cargo tree --target all -i`).
3. 인용 블록 E·F의 결과를 보고서에 적는다.
   - 바꾼 매니페스트의 줄 목록.
   - serde_json·serde의 켜진 기능을 두 빌드에서 비교한다: 워크스페이스 전체와 `-p hbs_rpc`. 각각 `cargo tree -e features -i serde_json`의 발췌를 붙인다.
   - F가 (가)이면 두 빌드의 기능이 같아야 한다.
4. lock에서 바뀐 것이 gpui 그래프와 결정 E·F에 따른 것뿐이다. 보고서에 main의 lock과의 차이를 패키지 단위로 요약한다.
5. 기존 시험 전부가 gpui가 든 워크스페이스의 gate에서 고치지 않은 채 통과한다.
   - 번진 기능(키 순서 등) 때문에 실패하는 시험이 있으면 그 시험을 고치지 않는다. 멈추고 `status: blocked`로 보고한다. 시험 이름, 실패 출력, 원인으로 보이는 기능을 적는다. 그 시험은 다른 개발자의 모듈일 수 있다.

실행 파일

6. `hbstudio`는 창 하나를 연다. 제목은 `hbstudio`이고 내용은 그리지 않는다. 마지막 창이 닫히면 앱이 끝난다.
   - 시작에 실패하면(플랫폼이나 창을 열 수 없음) 0이 아닌 종료 코드와 원인이 보이는 stderr로 끝난다. 숨은 기본값으로 이어 가지 않는다.
   - 이 동작을 인용 블록 D가 정한 방법으로 확인한다. (가)이면 gpui의 시험 플랫폼으로 창 하나와 제목, 마지막 창을 닫았을 때 끝나는 연결을 시험한다. 시험 플랫폼으로 볼 수 없는 것은 이유와 함께 "사용자 확인 필요"에 둔다.
7. release exe의 PE 서브시스템이 GUI(`IMAGE_SUBSYSTEM_WINDOWS_GUI`, 2)다. 파일의 바이트로 확인하고, 읽은 자리와 값을 보고서에 적는다. dev 빌드의 서브시스템은 네가 정하고 이유를 적는다.
8. 보고서의 "사용자 확인 필요"에 적어도 다음을 둔다. 각 항목마다 사용자가 할 일과 기대를 한 줄씩 쓴다.
   - release exe 하나만 있는 폴더에서 탐색기로 띄웠을 때 창이 뜨고 콘솔 창이 함께 뜨지 않는다. dev 빌드는 실행 중에 cargo 캐시의 셰이더 소스를 읽으므로 이 확인은 release로 한다(T002 리뷰).
   - 제목 표시줄의 닫기와 Alt+F4 뒤에 프로세스가 남지 않는다.

gate

9. **구조 검사.** 이 브랜치의 gate가 매니저 결정 3의 표대로 받고 거절한다. 실제 임시 변경(또는 인용 블록 B (가)이면 test-gate의 사례)으로 하나씩 보이고, 거절 메시지는 어긴 규칙을 가리킨다.
   - 받는 것: `hbs_ui` → gpui, `hbs_shell` → `hbs_ui`, `hbs_view_<이름>` → `hbs_project`·`hbs_shell`·순수 모듈, `hbstudio` → 뷰(인용 블록 H의 범위), `hbs_project` → gpui
   - 거절하는 것
     - `hbs_ui` → 다른 `hbs_*`, `hbs_shell` → `hbs_project`·순수 모듈: 의존 방향
     - 뷰 → IO 모듈, 뷰 → 다른 뷰, `hbs_project` → UI 모듈: 의존 방향
     - 순수·IO 모듈과 지식 통로 → gpui: R2
     - 대역 → gpui: 개발 전용 규칙 4
     - `hbs_project` → gpui_platform: 인용 블록 G (가)이면 그 검사, 아니면 R2
     - 분류되지 않은 이름(예: `hbs_views`): 분류
   - 순환이 되어 cargo가 받지 않는 경우는 그 확인에서 반대쪽 의존을 비운다(T039, T042와 같다).
10. **Zed 출처**(인용 블록 G (가)이면). 다음을 거절한다.
    - Zed 출처의 크레이트 가운데 gpui·gpui_platform 밖의 것(예: gpui_windows, sum_tree)을 직접 의존으로 둠
    - lock의 Zed 출처 패키지가 두 커밋 이상임
    - 오프라인으로 만들 수 없는 사례(예: 다른 커밋)는 그 이유와 검사 코드의 해당 줄을 보고서에 적는다.
11. **라이선스·출처 검사의 대상.**
    - 이 브랜치의 트리(임시 변경 없음)가 통과한다. 다른 OS 전용의 MPL-2.0 셋과 git 출처 넷 때문에 실패하지 않는다.
    - 다음은 실패한다: 허용 목록 밖 라이선스의 의존이 Windows 그래프에 있음. 대상 조건이 없는 것과 `cfg(windows)` 조건의 것, 일반·build·dev 의존 각각이다.
    - 다음은 통과한다: 같은 의존이 다른 OS 전용 조건(예: `cfg(target_os = "macos")`)에만 있음.
    - 허용하지 않은 git 출처가 Windows 그래프에 있으면 실패한다. 오프라인으로 만들 수 없으면 이유를 적는다.
    - gate 출력이 검사 대상(대상 triple)을 밝힌다. 출력에 적는 패키지 수는 실제로 검사한 범위의 수이거나, 무엇을 센 것인지가 출력에 적혀 있다. 지금의 "N external packages checked"는 lock 전체의 수를 센다.
12. **두 gate 사본.** main의 gate 사본으로 이 브랜치를 돌리면 dependencies 단계에서 실패한다(R2 또는 라이선스·출처). 이 브랜치의 사본으로는 통과한다. 두 실행의 FAIL 줄과 PASS 줄을 보고서에 붙인다.
13. **병렬 수**(인용 블록 A). gate 출력의 clippy와 시험 명령 줄에 정한 병렬 수가 보인다(A (가)이면).
14. **test-gate.** `tools\test-gate.ps1`이 이 브랜치의 트리에서 끝까지 돈다. 사례 이름과 결과의 목록, 걸린 시간을 보고서에 붙인다. 끝난 뒤의 `git status --porcelain`이 비어 있다.

보고와 형식

15. 시간과 크기를 보고서에 적는다: 이 worktree에서 gpui가 든 첫 gate와 그다음 gate의 시간, `target\`의 크기 증가, release exe의 크기.
16. 9~11에 쓴 임시 변경, 명령, gate 출력의 해당 줄을 보고서에 붙인다. 되돌린 뒤의 `git status`를 적는다.
17. 커밋된 변경은 "수정 가능 경로"의 파일뿐이다. 기존 패키지의 매니페스트에서 바뀐 줄은 인용 블록 E·F의 줄뿐이다.
18. gate의 표와 overview 5장(매니저의 문서 커밋 뒤), `dependencies.md` 1·5·6장이 같은 뜻인지 보고서에 적는다. 어긋나면 고치지 말고 어긋나는 문장을 적는다.

## 추측 금지

- hilbench에 관한 내용은 없다.
- gpui의 동작은 고정 커밋의 소스와 이 PC의 빌드·시험으로 확인한 것만 적는다. 최소 창 밖의 실행기 동작이 Zed와 같다고 적지 않는다(async-task fork, `dependencies.md` 3장).
- Cargo의 기능 합침과 대상 필터의 동작은 이 PC의 `cargo tree`, `cargo metadata`, `cargo deny` 출력으로 확인하고 발췌를 붙인다.
- 창이 보이는지, 콘솔 창이 없는지, 닫기로 끝나는지는 사용자 확인 전에는 확인됐다고 쓰지 않는다.

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T049-gpui-root\report-r1.md (형식: docs\process\workflow.md 5.2. 해당 없는 절은 "없음")
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T049-gpui-root\brief.md`
- 창의 마지막 줄: `REPORT T049 r1 <커밋> gate=PASS|FAIL`
