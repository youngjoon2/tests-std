# UIX 수정 회차 (한 번 리뷰의 결과, 주도 세션)

- reviewed_commit: 82a541f18705ed173c94da54e8363be642b70226 | base(검토): f67aa0aead6c9d4fb0580c4e31044b77849cfe40
- 근거: 검토 넷(`review-1.md` 키트·셸·조립·설정, `review-2.md` 트리·CSV·슬롯·다이어그램, `review-3.md` 나머지 화면, `review-4.md` 문서, 모두 이 폴더), main 사본의 인수 gate, 주도 세션이 찍은 그림(`D:\hbstudio-wt\g1\target\uix\shots\`)을 확정 견본과 견준 것.
- 나눔: 이 파일은 UIX(이 꾸러미)의 몫이다. 뷰 크레이트(UIX-B 지시의 「맡는 것」 표의 왼쪽)의 결함은 UIX-B가 `D:\hbstudio-wt\coord\packages\UIX-B\fix.md`로 `D:\hbstudio-wt\g2`에서 고친다. 이 회차에서 이 꾸러미는 그 크레이트를 고치지 않는다(범위에 들어 있어도). 필요하면 `status.md`의 「막힘」에 적는다.
- 고치는 방법은 네가 정한다. 결함마다 고침, 또는 이의와 근거를 보고의 「변경 요약」 맨 앞에 적는다(`AGENTS.md` 8절의 수정 회차).

## 주도 세션의 판정 (검토가 물은 것)

- J1 **UI 글꼴 크기의 뜻.** 설정 7(UI 글꼴 크기)은 Zed와 같은 기준 크기(rem)다. 확정 견본대로 본문 글은 0.875 rem, 보조 글은 약 0.78 rem, 제목은 1 rem 남짓이고, 행과 머리의 높이는 견본의 배수다(`ui-mock.html`의 `--lbl`, `--small`과 `calc(var(--ui)*…)`). 소유자가 고른 모양은 견본의 UI 14다. 지금 키트는 본문을 1 rem으로 두어 글에 비해 행이 좁다(`review-1.md` F8).
- J2 **대화의 자리.** 대화가 오른쪽 영역(명령 패널과 같은 자리)으로 간 것을 받아들인다. ADR 0052 결정 3(영역마다 패널 하나)의 결과다. 「대화를 보는 동안 명령 패널도 보인다」(FR-UXB-24)는 이것으로 바뀐다. 그 글이 남은 문서를 모두 맞춘다(`review-4.md` F1). 설계 10장(`docs/design/10-ui.md`)은 범위의 protected 줄로 열려 있다.
- J3 **CSV 표 보기.** ADR 0053 결정 8의 읽기 전용 표다. 설계 13장과 EDT-11이 뺀 「표 보기」는 표에서 편집하는 기능이다. 두 문서가 그 구분을 말하게 한다.
- J4 **아이콘은 Lucide.** `ux.md` 9절 [요구]대로다. 견본에서 옮긴 패널 그림 여덟은 받아들이지 않는다(`review-1.md` F7, `review-4.md` F4).
- J5 **장면 창의 자리 옮기기.** 자기 창을 화면 밖으로 옮기는 것(`SetWindowPos`, `GetSystemMetrics`, 활성화 없음)은 받아들인다. 입력 합성도 화면 읽기도 아니다. 쓰는 Windows 기능과 dev 의존은 `dependencies.md`에 적는다(`review-1.md` F15).
- J6 **메뉴의 꺼진 이유.** 계약(FR-UXA-18)대로 이름 뒤에 붙인다. 견본과 다른 점으로 보고에 적는다.
- J7 **모르는 길이의 낱말.** 촘촘한 행에서도 `ux.md` 3절의 `모름(이유)`다. 좁으면 줄이고 툴팁에 전체를 둔다. 범례의 이름은 「Unknown length」.
- J8 **앱 폴더의 고지문(OFL 1.1 본문 포함).** 이 꾸러미 밖이다(`ops\`와 gate 자체 시험). 주도 세션이 따로 꾸러미를 낸다. 보고에 적지 않아도 된다.

## 결함

**G1 [주요] main 사본 인수 gate가 실패한다.** `hbstudio`의 감독 시험 셋이 65초 한도 안에 끝나지 않는다: `aic_a::a_new_file_goes_through_the_review_and_is_written_new_on_accept`, `aic_p::cards::a_withdrawn_call_ends_its_waiting_card`, `aic_p::paths::unavailable_operations_say_the_reason_of_their_command_and_of_their_paths`. gate가 시험을 보통처럼 병렬로 돌릴 때다(로그는 `D:\hbstudio\target\lead\uix-accept.log`). UIX 전의 main(`f67aa0a`, 그 뒤의 전체 gate들)에서는 통과했다. 보고는 "두 개씩 실행했다"로 넘겼다. 기대: 보통의 병렬 gate에서 통과한다. 시험의 한도나 gate를 바꿔서 넘기지 않는다. 늦어진 까닭을 보고에 적는다.

**V1 [주요] 글자의 아래가 잘린다.** 장면 `uc04-source`(두 테마)의 Command 패널 원문 상자에서 `$dut.var.boot_banner`가 「boot banner」로 보인다(밑줄이 그려지지 않음). 같은 글이 편집기에서는 온전하다. 기대: 키트의 글 상자가 밑줄과 아래로 내려가는 획을 자르지 않는다.

`review-1.md`의 결함(자세한 실패 방식은 그 파일):
- F1 [주요] 벤치 패널 머리의 「더 보기」 메뉴가 열 때 다시 검사되지 않아, 벤치 명령의 켜짐·꺼짐과 이유가 낡은 채 보인다.
- F2 [주요] `button_depth = bevel`에서 키트 단추 넷의 키보드 포커스 표시가 그려지지 않는다.
- F3 [주요] 단추 모양이 네 입체감을 따르는지 보는 시험이 없다(변이가 모두 통과).
- F4 [주요] 펼친 메뉴 항목의 잘림을 보는 시험이 없다(두 언어).
- F5 [주요] 메뉴 행이 부르는 명령을 고정하는 시험이 없다(Step In과 Step Out을 바꿔도 통과).
- F6 [주요] 기본값이 바뀌어 설정 시험 셋의 판별력이 사라졌다.
- F7 [주요] Lucide가 아닌 아이콘 여덟과 그 고정 바이트 시험의 약화(J4).
- F8 [경미] 크기 비율(J1)과 상태 표시줄 고르기의 모양(견본의 `.sbtn`).
- F9 [경미] 입체감의 세부가 `button-depth.html`과 다르다(그 파일의 목록).
- F10 [경미] 메뉴 묶음의 구분선이 없고, 펼친 채 옆 머리에 포인터를 올려도 메뉴가 바뀌지 않는다.
- F11 [경미] 환영의 시작 행을 뷰가 직접 짓는다. 계약 38.4의 차례 글이 낡았다.
- F12 [경미] 설정의 글꼴 크기 항목에서 Tab 차례가 그린 차례와 다르다.
- F13 [경미] 공간 부족으로 그리지 못한 영역의 아이콘이 고름으로 보이고, 이유가 툴팁에만 있다.
- F14 [경미] 쓰지 않는 공개 함수 `Shell::open_menu_group`, 시험 밖의 `unreachable!`.
- F15 [경미] 장면 창의 Windows 기능과 dev 의존이 `dependencies.md`에 없다(J5).
- F16 [경미] 글꼴 시험이 글꼴 이름 상수를 고정하지 못한다.
- F17 [경미] 바뀐 시험마다 무엇을 왜 바꿨는지가 보고에 없다.

`review-4.md`의 결함(문서, 자세한 것은 그 파일): F1~F6 [주요], F7~F9 [경미] 모두. 「주도 세션이 정할 것」의 1~3은 위의 J2, J3, J4로 답했다.

`review-2.md`와 `review-3.md`의 「계약의 문제」 가운데 공통 문서의 것: `docs/spec/functional-spec.md` 976행, `docs/spec/scenario-and-export.md` 29행, `docs/interfaces/hbstudio.md` 325행이 없어진 결과 단추 이름을 든다. `scenario-and-export.md`는 범위에 더했다.

주도 세션이 그림에서 본 것(그 밖):
- V2 [경미] 가운데 탭(Welcome, Review, Pack manager, 파일)이 모두 같은 넓은 폭이고 글이 가운데에 있다. 파일 탭의 닫기 표시가 보이지 않는다(장면 `uc04-source`, `uc05-*`). 견본은 글에 맞는 폭, 닫기 표시, 저장 안 된 점이다.

## 끝

1. 이 파일의 결함을 고치고 커밋한다(메시지 영어, 핵심만, 귀속 줄 없이). 끝나면 `status.md`에 「UIX-B 수정 기다림」을 적고 턴을 끝낸다.
2. 주도 세션이 UIX-B의 수정 끝 커밋을 이 가지에 합친 뒤 알린다. 그때 UIX-B 보고의 문서 몫을 공통 문서에 넣고, 모든 장면을 다시 찍고, main 사본과 같은 보통의 병렬 핵심 gate를 통과시키고, `report.md`를 그 자리에 새로 쓴다.

- 범위에 `docs/spec/requirements.md`(요구의 글만. 4장 수용 체크리스트의 상태 칸은 주도 세션의 몫이라 고치지 않는다), `docs/design/13-risks-and-exclusions.md`, `docs/design/16-stages-3-to-7.md`(protected)를 더했다(J2, J3의 문서 반영).

## 마무리 (UIX-B 수정이 합쳐짐, 주도 세션)

주도 세션이 UIX-B의 수정 회차를 이 가지에 합쳤다(merge `2db8f6b1`. UIX-B는 먼저 이 가지의 `76e03ae0`을 자기 가지에 합쳐 충돌 둘을 풀었다: 팩 상세와 벤치 계약 문서. `ux.md` 2.1절 표의 구분선 한 줄도 UIX-B가 바로잡았다). UIX-B는 끝났다. 남은 것은 모두 이 꾸러미가 한다. UIX-B의 새 보고(`D:\hbstudio-wt\coord\packages\UIX-B\report.md`)와 `status.md`를 읽는다.

1. **조립 시험.** UIX-B 보고가 적은 조립 시험 22개(새 화면과 조립의 기대가 어긋남)를 새 화면에 맞춘다. 무엇을 보고 무엇을 잡는지는 바꾸지 않는다.
2. **CSV 행 전체 배경(`review-2.md` F6).** UIX-B가 키트의 표 부품을 바꿔야 해서 남겼다. 이제 이 꾸러미가 키트와 CSV 보기를 함께 고친다. 띠는 행 전체이고, 고른 행과 포인터 바탕이 띠와 관계없이 보인다.
3. **변환기의 공유(`review-2.md` F10)는 이번에 하지 않는다.** `hbs_plan`의 공개 API가 바뀌어야 하는 경미한 지적이라 후속으로 둔다(주도 세션의 판정).
4. **문서.** UIX-B 보고의 「문서 몫」을 공통 문서에 넣는다.
5. **끝.** 모든 장면을 영어·한국어 × One Dark·One Light로 다시 찍는다. 보통의 병렬 핵심 gate를 통과시킨다. `report.md`를 그 자리에 새로 쓴다(수정 회차의 꼴: 「변경 요약」 맨 앞에 두 fix 파일의 결함마다 한 일). 마지막 줄 `REPORT UIX <커밋> gate=PASS|FAIL`.
