# 의존성 대장

hbstudio가 쓸 수 있는 외부 크레이트, 요청 절차, 기각한 것과 그 이유, 허용 라이선스, 허용 git 출처를 적는다. 매니저(manager-hbstudio)만 고친다. 매니페스트가 이 대장과 다르면 결함이다. 원천은 계획 5.1·5.2·6.5·6.7이고, 기각 사유는 2026-11-16 조사 결과에서 옮겼다.

## 1. 허용 크레이트

루트 워크스페이스는 T001(2026-11-16 병합)로 생겼다. 버전은 도입하는 작업에서 정하고 그때 이 표를 채운다. "미도입"은 허용됐지만 아직 어느 매니페스트에도 없다는 뜻이다.

| 크레이트 | 용도 | 쓸 수 있는 곳 | 라이선스 | 상태 | 비고 |
|---|---|---|---|---|---|
| gpui | UI 프레임워크 | 모델·UI 계층 | Apache-2.0 | 허용, 도입됨(T049, 2026-11-17. 루트 `[workspace.dependencies]`에 고정 커밋으로 두고, 지금은 `hbstudio`의 일반 의존이다. `hbstudio`의 시험에는 `test-support` 기능을 켠 dev 의존을 쓴다(T049 결정 10)) | Zed 저장소의 한 커밋에 고정(D5). S1(T002, 리뷰 PASS)이 고른 커밋은 v1.28.1 태그의 `e8bc16acee5ae1937600d571d441c4b5d7b0d288`다 |
| gpui_platform | gpui의 플랫폼 백엔드 선택 | UI 계층 | Apache-2.0 | 허용, 도입됨(T049. `hbstudio`의 일반 의존) | gpui와 같은 커밋. S1의 최소 창은 실행 파일의 직접 의존으로 썼다 |
| serde | 직렬화 | IO·모델·UI 계층 | MIT OR Apache-2.0 | 허용, 도입됨(=1.0.229. `hbs_rpc`의 일반 의존, T026: 겹친 키를 거절하는 읽기에 쓴다. derive는 쓰지 않는다. `hbs_hilbench`의 매니페스트에는 T022 때의 줄이 남아 있지만 T026 뒤로 쓰지 않는다. T027에서 지운다) | 순수 계층에서는 쓰지 않는다 |
| serde_json | JSON(hilbench 응답, ACP, MCP, UI 상태 파일) | IO·모델·UI 계층, 개발 전용 대역 | MIT OR Apache-2.0 | 허용, 도입됨(=1.0.154. `hbs_rpc`(T014), `hbs_hilbench`(T022), `hbs_agent`의 일반 의존이다. feature는 모든 선언에서 `preserve_order`와 `raw_value`다(T049 결정 12: gpui가 워크스페이스 빌드에서 켜는 기능을 그대로 선언해, 빌드 선택에 따라 JSON 바이트가 달라지지 않게 한다. 그래서 JSON 객체의 키는 넣은 순서로 나온다). 대역 `hbs_hilbench_double`은 dev 의존으로 쓴다(T023). 개발 전용 규칙 4는 대역의 외부 일반 의존으로 이것 하나를 허용한다(T028, `overview.md` 5장)) | 위와 같음 |
| futures | 실행기에 묶이지 않는 채널과 비동기 조합 | IO·모델 계층 | MIT OR Apache-2.0 | 허용, 도입됨(=0.3.34. T049 결정 11로 올렸다: 고정 커밋의 Zed 매니페스트가 0.3.34를 요구한다. 처음 판은 =0.3.31(T014). 기본 기능 없이 `std`와 `async-await`. `hbs_rpc`(T014)와 `hbs_agent`의 일반 의존이다. 시험에는 `executor`를 더한 dev 의존을 쓴다. UI 패키지도 시험과 견본에서 dev 의존으로 쓸 수 있다(같은 구성. `hbs_project`의 소비자 fixture가 oneshot과 BoxFuture를 쓰기 때문이다. 조율 폴더 결정 기록 54). 접점 10의 사건 스트림을 쓰는 모듈은 이 trait이 있어야 하므로 같은 구성으로 쓸 수 있다. `hbs_hilbench`는 T027에서 승인했다) | 비동기 실행은 gpui 실행기만 쓴다. 제품에 다른 실행기를 더하지 않는다 |
| log | 로그 facade | 순수 계층을 뺀 전부 | MIT OR Apache-2.0 | 허용, 미도입 | |
| anyhow | 오류 묶음 | `hbstudio` 실행 파일과 gpui 호출 경계에서만 | MIT OR Apache-2.0 | 허용, 미도입 | 모듈 경계의 오류에는 쓰지 않는다(`quality-rules.md` ER-1) |
| windows | Win32 호출(프로세스 실행 규칙, 열어 둔 handle 기준의 파일 확인, TC 파일의 목록과 안전한 바꾸기) | `hbs_rpc`, `hbs_agent`, `hbs_project` | MIT OR Apache-2.0 | 허용, 도입됨(=0.62.2. `hbs_rpc`가 Windows 대상의 의존으로 쓴다: 프로세스 트리와 Job. `hbs_agent`에는 T033 r3에서 허용했다: 열어 둔 handle이 가리키는 대상의 확인과 handle 기준의 열기에만 쓰고, 필요한 feature만 켠다. 쓸지는 그 작업의 개발자가 정한다. `hbs_project`에는 T038에서 허용했다: 폴더 열거, 파일 정보, 파일 바꾸기에만 쓰고 필요한 feature만 켠다(목록은 그 패키지의 매니페스트). 시험의 상한 있는 기다림(TS-11)에 쓰는 feature 하나는 dev 의존으로만 켠다(T038 리뷰 관찰 1. 매니저 승인 2026-11-17)) | gpui가 쓰는 것과 같은 판이다. T049에서 확인했다: Windows 그래프의 windows는 0.62.2 하나다(lock에는 0.57과 0.61도 있지만 Windows 그래프에 들지 않는 패키지가 가리킨다. T049 리뷰) |
| proptest | 속성 테스트 | 모든 모듈의 테스트(dev 의존으로만) | MIT OR Apache-2.0 | 허용, 미도입 | 제품에 링크되지 않는다 |
| hdrhistogram | gpui `profiler` 기능의 프레임 시간 집계(gpui 고정 커밋이 `default-features = false`로 선언) | 측정 워크스페이스(`spikes\perf-probe`)에서만. 주 워크스페이스에는 들이지 않는다 | MIT OR Apache-2.0(그 작업의 검증 명령이 확인한다) | 허용(결정 기록 32, 2026-11-17), 미도입 | 판 7.5.4. 그 의존 `byteorder`·`num-traits`는 이미 주 lock에 있다. 주 워크스페이스에 두면 기능이 합쳐져 모든 gpui 시험이 `profiler`로 빌드되므로 따로 둔다 |
| sha2 | SHA-256. 제안 P4의 `script_sha256`을 Studio가 보관한 실행·검사 바이트의 해시와 견준다(HC-236) | `hbs_project` | MIT OR Apache-2.0 | 허용(매니저 결정 2026-11-18, 조율 폴더 결정 기록 50), 도입(T098, `hbs_project`) | 판 =0.10.9, 기본 기능(`std`). 이미 `Cargo.lock`에 있는 판이다(gpui의 Linux 백엔드 `gpui_linux` → `oo7`의 의존). 그래서 lock에 새 패키지가 생기지 않고 `hbs_project`의 의존 목록만 바뀐다. Windows x86_64 그래프에 새로 드는 것은 sha2·digest 0.10.7·block-buffer 0.10.4·crypto-common 0.1.7·generic-array 0.14.7(MIT)·typenum 1.20.1·cpufeatures 0.2.17이고, 나머지는 모두 MIT OR Apache-2.0이다. 빌드 의존 version_check 0.9.5(MIT/Apache-2.0)와 cfg-if 1.0.5는 이미 그 그래프에 있다. cpufeatures의 libc는 aarch64·loongarch64 대상에만 붙고, digest의 subtle은 `mac` 기능에만 붙어 들지 않는다. 라이선스는 각 패키지 매니페스트의 `license` 칸으로 확인했고 gate의 cargo-deny가 다시 본다. 0.11은 lock에 없는 hybrid-array로 옮겨 가므로 쓰지 않는다. 기각한 대안: 허용된 `windows` 크레이트의 CNG(`BCryptHash`). 새 패키지는 없지만 `Win32_Security_Cryptography` 기능 추가와 unsafe 호출·상태 코드 처리가 든다 |

- gpui 그래프의 라이선스는 S5(2026-11-16, 조율 폴더 `tasks\T002-gpui-spike\s5-licenses.md`)가 각 패키지 매니페스트의 `license` 필드로 확인했다. serde 등 나머지 크레이트의 표기는 원출처를 확인하지 않았다. 도입하는 작업에서 gate가 확인한다.
- "쓸 수 있는 곳"은 초안이다. 고정된 것은 두 가지다: 순수 계층은 외부 크레이트 0건(일반 의존 기준), anyhow는 실행 파일과 gpui 경계에서만.
- 도구: cargo-deny는 gate의 라이선스·출처 검사에 쓰는 도구이고 의존성이 아니다. 부트스트랩에서 매니저가 설치한다.

## 2. 요청 절차

1. 개발자가 보고서(`report-rN.md`)에 요청을 적는다: 크레이트 이름, 쓸 모듈, 사유(허용된 것이나 직접 구현으로 안 되는 이유), 라이선스.
2. 매니저가 승인하면 1장 표에, 기각하면 4장 표에 기록한다.
3. 개발자는 **지시서가 그 크레이트를 명시한 작업에서만** 매니페스트에 추가한다. 승인만으로는 추가하지 않는다.

지켜야 할 것:
- 매니페스트와 Cargo.lock은 지시서에 명시된 경우에만 바뀐다(`overview.md` R5). 버전 변경과 feature 추가도 매니페스트 변경이다.
- Cargo.lock을 건드리는 작업은 한 번에 하나다. 충돌하면 손으로 합치지 않고 다시 생성한다.
- gpui 고정 커밋은 단계 경계에서만 올린다. 올릴 때마다 3장의 patch 목록을 다시 대조하고, IME 점검표와 화면 캡처를 회귀 기준으로 쓴다.
- 요청 없이 들어온 의존성은 리뷰에서 결함이다. gate가 보호 경로 변경으로 잡는다.

## 3. 나중에 정할 후보

| 항목 | 정하는 시점 | 지금 아는 것 |
|---|---|---|
| YAML 읽기 크레이트 | M6에서 필요해질 때 | 읽을 대상은 `SUMMARY_<stem>.yaml`(문서 05 §5)과 Batch YAML(문서 02 §4)이다. 조사의 후보는 serde-saphyr(MIT OR Apache-2.0, 읽기 기능만 켬). hilbench가 SUMMARY를 JSON으로도 내면(제안서) 범위가 줄어든다. 계획이 정한 것은 읽기 크레이트뿐이다. Batch YAML 편집(계획 3.2 DOC-10)에 무엇을 쓸지는 미정이며 그 작업을 배분할 때 정한다 |
| gpui를 쓰는 데 더 필요한 크레이트 | S1에서 확인함 | 최소 창에는 직접 의존 gpui, gpui_platform 둘로 충분했다. 그래프에 딸려 오는 것은 6장과 S5 조사에 있다. 위젯과 입력을 만들며 더 필요해지면 2장 절차로 받는다 |
| Zed `[patch.crates-io]` 복제 | S1에서 확인함. 복제 0건으로 시작한다 | 고정 커밋의 patch는 14건(git 13, 경로 1)이고 gpui를 git 의존으로 쓰는 쪽에 자동 적용되지 않는다. Windows 그래프에 들어오는 대상은 async-task 하나이고 crates.io 4.7.1이 쓰였다. 복제 없이 dev·release 빌드와 최소 창이 됐다. Zed의 async-task fork에는 waker 관련 수정이 있다. 그 수정 없이 실행기가 같은 동작을 하는지는 최소 창 밖에서 확인되지 않았다. 실행기 이상이 보이면 이 patch를 먼저 의심한다 |
| 한글 글꼴 | M0 | Zed 기본 글꼴(IBM Plex Sans, Lilex)에 한글 글리프가 있는지는 글꼴 파일로 확인하지 않았다(없을 것으로 추정한다. `docs\adr\0009-zed-as-reference.md`와 `docs\spec\ux.md` 9절의 "확인 필요"). 번들하는 글꼴의 라이선스는 5장 목록 밖일 수 있어(예: OFL) 정할 때 사용자에게 여쭙는다 |

자산(크레이트가 아닌 것):

| 자산 | 라이선스 | 규칙 |
|---|---|---|
| One Dark / One Light 색 값 | MIT | 값만 가져오고 MIT 고지를 단다 |
| Lucide 아이콘 | ISC | Lucide 원본에서 가져온다. Zed의 아이콘 폴더에는 Zed 전용 그림과 벤더 로고가 섞여 있다 |

## 4. 기각한 것

기각은 직접 의존에 대한 것이다. gpui의 의존 트리에 딸려 오는 것은 S5에서 목록으로 만든다.

| 크레이트 | 기각 이유 | 대신 |
|---|---|---|
| tokio, 그 밖의 두 번째 비동기 런타임(smol 등) | 비동기는 gpui 실행기만 쓴다(계획 5.1). 런타임이 둘이면 의존성과 실행 모델이 함께 늘어난다 | gpui 실행기와 futures |
| rmcp (공식 MCP Rust SDK) | tokio와 tokio-util이 필수 의존이다 | 자체 MCP stdio 클라이언트. 필요한 범위가 작고 ACP와 줄 단위 JSON-RPC 계층을 함께 쓴다 |
| agent-client-protocol (공식 ACP Rust SDK) | 변동이 크다. 2주에 메이저가 두 번 바뀌었다 | 자체 JSON-RPC 계층 위의 ACP 클라이언트 |
| github-copilot-sdk (Rust) | tokio 기반 예제, Copilot CLI를 기본으로 번들한다. AI 연동 경로는 ACP 하나다(D6) | ACP |
| csv | 조사가 읽은 API 문서 범위에서: 주석 행을 버리고 인용을 해석한 값만 준다. 원래의 인용·공백·주석을 다시 만들 수 없어 무손실 round-trip(`overview.md` I1)이 불가능하다 | `hbs_doc`의 자체 토큰화 |
| gpui-kit, gpui-component | D5(자체 위젯). 조사: 제3자 gpui 스냅샷을 정확한 버전에 고정해 쓰고, 7주 동안 호환이 깨지는 릴리스가 네 번 있었으며, 필수 의존이 많다 | 자체 위젯 키트 |
| crates.io의 gpui 0.2.2 | 2025-10 이후 갱신이 없다. Windows 한글 IME 수정(Zed PR #41259)이 빠져 있다 | Zed 저장소 커밋 고정 |
| gpui-pre 등 제3자 gpui 스냅샷 | 공식 배포가 아니다. S1이 여러 커밋에서 실패할 때만 사용자에게 여쭙는 대안이다(보류) | Zed 저장소 커밋 고정 |
| nucleo-matcher | MPL-2.0이라 5장 목록 밖이다. 2024-02 이후 릴리스가 없다 | 순수 계층의 자체 명령 검색(문자 단위, 한글 포함) |
| fuzzy-matcher, sublime_fuzzy | 2020년 이후 릴리스가 없다 | 위와 같음 |
| notify | CC0-1.0이라 5장 목록 밖이다 | 없음. 파일 감시는 계획에 없는 기능이다. 필요해지면 2장 절차로 다시 다룬다 |
| serde_yaml, serde_yml, serde_yaml_ng, serde_norway | 차례로: 폐기 표시(deprecated), 유지보수 중단 표시(검색 결과 기준 보안 권고도 있음), 뒤 둘은 마지막 릴리스가 2024년이다 | 3장 참조 |
| win32job, process-wrap, command-group | 필요한 Win32 호출은 이미 허용된 windows 크레이트로 직접 할 수 있다 | windows |
| Zed의 GPL 크레이트: ui, theme, editor, rope, text, fuzzy, markdown, picker, menu, settings, workspace, debugger_ui, dap, icons, assets 등 | GPL-3.0-or-later. 의존도 코드 복사도 할 수 없다 | 자체 구현(`quality-rules.md` LC-2) |

## 5. 허용 라이선스

허용: **Apache-2.0, MIT, BSD, ISC, Zlib, Unicode.** 여러 라이선스 중 고르는 표기(OR)는 하나라도 허용이면 된다.

| 경우 | 처리 |
|---|---|
| 목록 안 | 2장 절차만 따른다 |
| MPL, CC0 등 목록 밖이지만 GPL 계열이 아닌 것 | 쓰지 않는다. gpui 의존 트리에서 나오면 매니저가 사용자에게 건별로 여쭙고 결과를 ADR과 이 문서에 적는다 |
| GPL, LGPL, AGPL 계열 | 0건이어야 한다(S5 통과 기준). 기능 플래그로 뺄 수 없는 것이 나오면 사용자 결정 지점이다 |
| 라이선스 표기가 없거나 불분명 | 목록 밖으로 본다 |

- dev 의존(proptest)과 빌드 의존에도 같은 목록을 적용한다.
- gate의 라이선스 검사 설정은 이 장과 같아야 한다. SPDX 식별자로는 이렇게 읽는다(매니저 결정, 2026-11-16, S5 결과): Apache-2.0, MIT, BSD-2-Clause, BSD-3-Clause, ISC, Zlib, Unicode-3.0, Unicode-DFS-2016. 0BSD, Unlicense, CC0-1.0, MIT-0, BSL-1.0, `Apache-2.0 WITH LLVM-exception`은 목록에 없다. gpui 그래프에서는 모두 허용 라이선스와의 OR로만 나온다.
- S5 결과(gpui 최소 창의 그래프): Windows 대상(x86_64-pc-windows-msvc)의 normal·build 그래프는 외부 272개이고 목록 밖 0건, GPL 계열 0건이다. `Cargo.lock` 전체(588개)에는 다른 OS 전용으로 MPL-2.0 3개(cbindgen, dwrote, option-ext), lock에만 있는 NCSA 포함 1개(libfuzzer-sys), GPL·LGPL이 OR 대안으로만 붙은 3개(r-efi 5.3.0과 6.0.0, self_cell)가 있다.
- **검사 범위는 Windows 대상(`x86_64-pc-windows-msvc`)의 의존 그래프다**(사용자 결정 2026-11-17, [ADR 0010](../adr/0010-license-check-windows-graph.md)).
  - 그 그래프 안에서는 이 장의 허용 목록과 SPDX 대응, 6장의 허용 출처, GPL 계열 0건이 그대로다. dev 의존과 build 의존에도 같다.
  - 그래프 밖의 패키지(위의 MPL-2.0 3개, NCSA가 든 1개, GPL·LGPL이 OR 대안인 3개)는 검사하지 않는다. 그렇다고 허용 목록에 드는 것은 아니다.
  - gate 정책은 gpui를 루트 워크스페이스에 넣는 작업에서 이 범위로 맞추고, 그 그래프를 실제 빌드의 그래프와 대조한다.
  - 다른 OS를 지원하게 되면 다시 본다. Windows 그래프에 목록 밖 항목이 들어오면 위 표대로 건별로 여쭌다.
- 고지문(의존성 라이선스, One Dark의 MIT 고지, Lucide의 ISC 고지, 고쳐 쓴 Apache-2.0 코드의 출처)은 M8의 설치본에 포함한다.

## 6. 허용 출처

| 출처 | 용도 | 조건 |
|---|---|---|
| crates.io | 1장의 크레이트 | Cargo.lock으로 버전 고정 |
| `https://github.com/zed-industries/zed` | gpui, gpui_platform과, 그 둘이 끌어오는 같은 저장소의 크레이트(Windows 그래프: collections, derive_refineable, gpui_macros, gpui_shared_string, gpui_util, gpui_windows, http_client, refineable, scheduler, sum_tree, ztracing, ztracing_macro. 모두 Apache-2.0) | 한 커밋에 고정. 이 저장소에서 오는 것은 전부 같은 커밋이다. 직접 의존으로 쓰는 것은 1장의 것뿐이다 |
| patch 출처 | Zed `[patch.crates-io]` 중 복제할 것 | 없음(S1: 복제 0건). 생기면 이 표에 한 줄씩 적는다(저장소, 리비전, 대상 크레이트, 이유) |

그 밖의 git 출처와 다른 레지스트리는 허용하지 않는다. gpui의 `Cargo.lock`에는 Windows 그래프에 들어오지 않는 git 출처가 더 있다(gfx-rs/wgpu, zed-industries의 font-kit, oo7, wasm_thread, scap). 허용 출처가 아니며, Windows 그래프 밖이라 검사 범위에 들지 않는다(5장, ADR 0010). 외부 코드를 저장소에 옮겨 쓰는 경우의 규칙은 `quality-rules.md` 9장에 있다.
