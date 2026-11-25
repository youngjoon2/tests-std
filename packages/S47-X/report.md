# S47-X 보고
- rev: 15 | package: S47-X | status: done
- branch: pkg/S47-X | 지금 단계: 7 수정 회차 | 마지막 커밋: da5876211bf722f7c5c5f6ad0d660564f138a34a | gate: PASS

## 변경 요약

정리 회차와 4~7단계의 구현·수정 이력은 아래 커밋 표에 있다. 단계별 근거는 report-CLN.md와 report-4.md~report-7.md에 있다.

## 진행

| 꾸러미 | 커밋 | gate | 닫힌 ACC | 남긴 것 |
|---|---|---|---|---|
| S3-CLN | be10cc57d81590c65115431aeb5511a5fe87aac7 | PASS | 정리 목록 A·B·C·D | OS IME·실제 창은 소유자 확인 필요 |
| S3-BF | 29eac2d3bc7d07259f0007edebd0d85efb1da45b | PASS | ACC-3.13 동결 기록 | 등록부와 ACC 상태 칸은 병합 때 리드가 갱신 |
| S4-Z1 | 7a78e9e58adc9ddde796f1455025e8c29ec505fc | PASS | 화면 참고서 26.1~26.4 | Windows 실제 배치는 소유자 확인 필요 |
| S4-CGa | f6208973aa1d25a587be07818d3b5e2f98e0c46a | PASS | ACC-4.1 키·닫기의 셸 계약 | 벤치 호스트와 조립 인수는 G1·G7, HEX EOF 시험 관찰 유실 2회 후 전체 PASS |
| S4-CGb | 3df756630c201089def9642f8da003d37a01fc84 | PASS | ACC-4.1 벤치 모델의 요청·세대·상태 보존 | 장비 탐색은 S4-C·N1, 실제 호스트·연결과 실행은 G1·G2 |
| S4-CGc | 3d7d48d78260117d01f2e79f9ad316ee03540e4d | PASS | ACC-4.1 화면 계약, 상태 어휘와 출처 | 무장 내용·벤치 설정/조립은 G3~G7, ASCII EOF 시험 유실 1회 후 독립 시험 5회·CLI 2회 및 core PASS |
| S4-C | 9670b52722c35535ad899570134d6cb0b51dd19c | PASS | ACC-4.3 주소·보고서·탐색 계약과 진단 버스트 | Win32 구현·템플릿 실프로세스는 N1~N3, 실장비 미검증 |
| S4-N1 | 12ddebf63c39156a8236f2bbb69e25063e5ba9b3 | PASS | ACC-4.3 시리얼·HID 코드 및 메모리 경계 | 실장비 미검증, SLCAN과 템플릿 묶음은 N2·N3 |
| S4-C SLCAN | 213677105722160701b8b53dad0774c656a4ae8c | PASS | ACC-4.3 SLCAN 읽기·구독의 손 대조값 | N2 실행기로 표준/확장 데이터·닫힘·수신 전용 구독을 검증 |
| S4-N2 | 6b941e426849ace17a116e36dda7fe5b75a64359 | PASS | ACC-4.3 중 SLCAN 기술 파일·표준/확장·수신 전용·안전/EOF | 실장비 미검증. ACCES 확장 상태 응답이 예제 설정과 다르면 원문 오류 |
| S4-N3 | 472724677be6762d3a5659d87426d98ad0a34045 | PASS | ACC-4.3 자동 시험 · 기술 파일 7종 및 데모 적합성 | 실장비 미검증. Win32 장비와 포트는 열지 않음 |
| S4-CGb lifetime | ba54ac59716c3aff834781708584a37fc4620e63 | PASS | ACC-4.1 중 세션별 상태 알림·무인 허가 옵션의 손 대화록 | 실제 벤치 호스트·조립·수용 시나리오 진행 중 |
| S4-G1 session | 04522808e8f4c1516832d093a4732c374f336e31 | PASS | ACC-4.1 중 실제 역할의 실행 선택·유휴 만료·채널별 끝 확인 | 벤치 호스트·화면 조립, 판정 75.5의 결정적 EOF 시험 |
| S4-C EOF | 110861ebfdb18a005585425ce8f98e417824fc20 | PASS | 판정 75.5, ACC-4.3 중 EOF 관찰과 여덟 채널 증거 | 벤치 세션 호스트, Runs 및 UI·단계 시험 |
| S4-CGb permit | 7c18172d36f9ef4ba9794f84171ed658cdbc31db | PASS | ACC-4.1 중 판정 75.4의 무장·만료·지문·워치독 발급 검사 및 저장 | 승인 요청의 실제 제어 경로, 벤치 조립 및 화면 시험 |
| S4-G1 host | 701d386c1ee89a9af817e169653f998043287bd9 | PASS | ACC-4.1 중 판정 75.4 실제 발급·유휴 EOF/심장박동 안전화, ACC-4.3 탐색 | 무장 대화상자·창 조립·결함 위치 교차, 실장비 미검증 |
| S4-G2 | 97c23040fcf1d321c8523e77b8528b22ebc9f3b8 | PASS | ACC-4.1·4.2 중 대상·원천·능력 수준·채널 기록과 단계 표시 | 벤치 편집·무장·환영 화면과 실제 조립 |
| S4-G1 fingerprint | ec84fcad7e0b8e51b2b38c612f87bee674641d3c | PASS | ACC-4.1 중 안전 지문 변경과 비안전 편집의 구별 | 벤치 편집·설정·무장·조립 |
| S4-CGc bench editor | 6ae9cf4e2028c79f857c70670322e1089ca95939 | PASS | ACC-4.1·4.5 중 선언·기본값·원문 및 읽기 판 고정, 되돌리기 바이트 | 벤치 패널·편집기 창 없는 실제 입력과 저장 |
| S4-G3 | e0ac851d8c8fef2dd0e852ba419534b91f9286c2 | PASS | ACC-4.1·4.5 중 창 없는 벤치 행·권한 표시 및 문서 편집·저장 | 설정·무장 대화상자와 주 창 조립 |
| S4-CGb arm evidence | cbe6a5ba133ab439c480144b67aef7c58d86cd4e | PASS | ACC-4.1 중 보호 요청 및 실제 안전 순서·기한·독립 장비 예외와 사전 열기 효과 | 무장 대화상자 사용자 동작·설정 흐름과 주 창 조립 |
| S4-G4 | e9c1666067237a69dfc1d4ad47cbc46b2d2a84a7 | PASS | ACC-4.1·4.5 중 장비별 승인, 취소 기본, 허가 요청과 설정 파일 저장 | DUT 편집·환영·창 조립 및 안전 결함 교차 |
| S4-G5 | 17edaac2aafb72527555eaec6ce1d0cd6d4d169e | PASS | ACC-4.1·4.5 중 DUT 수량·역할의 문서 판과 상속 출처, 변경 비교 및 무장 중 편집·저장 거부 | 환영 예제·창 조립 및 관문 위치 교차 |
| S4-G6 | d59437246b45858153a1673eeac2497586b55113 | PASS | ACC-4.2 환영 쪽 → 예제 → hbs.exe·hbs-sim.exe → 기록·결과의 시뮬레이션 원천 | ACC-4.1·4.5의 창 조립 및 안전 관문 교차, 소유자 화면 확인 |
| S4-CGb idle clock | a05ed187644d02608811cebd880e07149491d934 | PASS | ACC-4.1 유휴 기한과 남은 시간 | G7의 양쪽 창 조립·결함 교차 |
| S4-G7 | 733a2fb56128ae68c27eeb892f77f1caf225e617 | PASS | ACC-4.1·4.2 자동 경로 | 판정 45의 여러 끝점과 관문 결함 교차, 소유자 확인 |
| S4-C endpoints | 8ef1ddc190ef6d00f27fc3af3da31e8fc5c6dcf2 | PASS | 판정 45 · ACC-4.1 끝점별 안전 근거 | S4-END의 제어 결함 교차·묶음 C 동결, 실장비·화면의 소유자 확인 |
| S4-END | 68246e70850c2c8b4bf8505e8f5c47a7b4d2d830 | PASS | ACC-4.1·4.2·4.3 자동 몫, 판정 75.5 | ACC-4.4·3.15 장비 없음, ACC-4.5 화면 소유자 확인, 5단계 착수 |
| S5-C1 | b7b80c7a4df0cd099e7d078a77f91625770fdc38 | PASS | ACC-5.3·5.5의 프로토콜·데모 계약 | 실제 팩 프로세스·가드·프로세스 동결 |
| S5-C2 | 6da86a53a5d5924e737058ba7a931de56245a0a9 | PASS | ACC-5.2의 RSP·대역 DLL·검증 벡터 계약 | 장비 프로세스 경로·EOF·기록 삭제·가림 명령 |
| S5-CGa | 8faa044d6702abb8327b1a1cfecee7dd7f3b033e | PASS | ACC-5.1·5.6의 모델·표시 계약 | 디버그 제어·기록 걷기·수동 조작 연결 |
| S5-CGb | 0aa36a7907fe3d412e6d8b0db9354274b2c268c2 | PASS | ACC-5.6의 뷰 표면 | 엔진·모델 사건과 창 조립 |
| S5-N1 | 7e3c72028828035b09316eb9f156dca8d637e76f | PASS | ACC-5.5의 역방향 요청 수명 | 코덱과 실제 명령 팩의 멤버별 증거 |
| S5-N2 | 473e510269efb7834d3af39e5c6f0b4857605f29 | PASS | ACC-5.5의 본문 코덱 | 프로세스 동결·시나리오 |
| S5-N3 | 269c412aaefa300f6d10a70488ed180d8afea3cd | PASS | 기록 정리 · 공유 입력/이웃 실행/열린 기록/교체·외부 항목 | 결과 화면 승인과 연결은 G6 |
| S5-N4 | 9f85888c400b1b6e941c35904f4e49cbdaebf963 | PASS | ACC-5.3 정적 결합 · CHK-2 | 호스트 실행·콜백은 N5/N7, HB-23은 판정 요청 |
| S5-C value | a2a6b86bf10b44b76b7e13299af1355e3c2e202f | PASS | ACC-5.3 값의 출처·호스트 시각 · ACC-5.5 손 기록 | 실제 실행 기록은 N5·N7 |
| S5-N5 | f5d0a97c10df7bd983d65248dc7024e2b4be6f7c | PASS | ACC-5.3 역할·효과·기한·출처 · 묶음 D 요청 수명 | 외부 실행 파일과 CLI의 전체 경로는 N7 |
| S5-N6 | 3e8514d990772923e68429da5212edbc4de7b5fe | PASS | ACC-5.2 중 GDB 기본 동작·ELF 심벌·유휴/대기 EOF 및 손 바이트 | flash 선택 그룹과 flash 도중 EOF는 이미지의 승인 바이트 전달·영역/지우기 배치 계약 필요. pack test 드라이버 실행은 N9. 실장비 미검증 |
| S5-N7 | 1a45ffd8da55dde8af5b85decac99deb91c52bd0 | PASS | ACC-5.3 중 실제 팩 자식·가드·기록·유실 및 FX-7 | Python 참조 실행은 76.2에 따라 소유자 확인 필요. 실제 벤치 장비 미검증. 장비 코드 어댑터의 적합성은 N9 |
| S4-RF A-F1 | 4bf4d892e3122edb2ccc2fdbc61fe7c5ea570380 | PASS | A-F1 / ACC-4.1 | E-F1~F3와 주요·경미 수정 진행 |
| S4-RF E-F3 | 744e32bea1ce49150a0bf6e904fba86f2078b61d | PASS | E-F3 / ACC-4.1 | E-F1·E-F2와 주요·경미 수정 진행 |
| S4-RF E-F1 E-F2 A-F3 | 25b6f6b7d52bbf5312598aa05344153ff39ed655 | PASS | ACC-4.1 및 관문 6절. 무장 10개 교환의 실프로세스 결함 40칸, 엔진 결함 50칸, 벤치 실행 위치별 검증 | 4단계 주요·경미 수정 뒤 5단계 |
| S4-RF B-F1 B-F2 | 701d0e5facfe2f7ea1ac545eccebb8225f50c4da | PASS | ACC-4.3, 판정 77.11 후보 주소 | 4단계 주요·경미 수정 뒤 5단계 |
| S4-RF 77-14 | e73c6dd4e5d658945d003d9fedb181b7c52a625d | PASS | 판정 77.14. 종료와 별개인 stderr 수집과 이벤트 손실 검증 | 4단계 주요·경미 수정 뒤 5단계 |
| S4-RF A-F2 | 7218e6e22c3c6e48dbd91a1c6f7c9cf3917184d7 | PASS | ACC-4.1·4.6 | 나머지 4단계 수정 뒤 5단계 재개 |
| S4-RF C-F2 C-F5 C-F6 C-F7 | 128eebee4e7d319afeb35fc0121ce8987078ca53 | PASS | ACC-3.13·4.1·4.6 | 4단계 나머지 수정과 5~7단계 |
| S4-RF D-F9 D-F11 | 625ff9ed998ad0e29e0c80f94dc423654d18d358 | PASS | ACC-4.1 닫기 · §77.1 | 4단계 나머지 주요·경미 결함, 5~7단계 |
| S4-RF C-F1 C-F3 C-F4 | 4e5477fe9bdee0b0c689c69f55309fe72f3fad72 | PASS | ACC-4.1 · 계약 37 · §77.6~8 | 벤치 증거의 구조화와 화면 표시, 나머지 4단계 주요·경미, 5~7단계 |
| S4-RF B-F3 B-F9 | 3d7bf5f6dd5ee44847730229b74426be1b9b2fab | PASS | ACC-4.3 · 판정 77.11 일부 | 명시적 표준·확장 CAN 형식과 정상 열기, 나머지 주요·경미, 5~7단계 |
| S4-RF D-F4 D-F8 D-F10 | ce953bec1206ad4e0f1861bd18a8561792b42585 | PASS | ACC-4.1 · S4-G7 · 판정 75.1 | 나머지 주요·경미, 5~7단계 |
| S4-RF B-F3 77-11 | bb42a0c6860a02dfa42b79b9103a38302e463e53 | PASS | ACC-4.3, ACC-4.4 / 판정 77.11 | D 주요·경미 남음. SLCAN과 HID 실장비 미검증, HID 스트림 표본 미지원. 정상 열기 답 유실 시 버스 상태 미확인. |
| S4-RF D-F1 D-F2 D-F3 D-F5 D-F6 | b91fdc8a722b2cd4c377c747fcaea88b95ecffd9 | PASS | ACC-4.1, ACC-4.2 / 판정 77.7 | D-F7과 경미 항목 남음. Win32 시리얼·HID·보호 장비 실장비 미검증. |
| S4-RF D-F7 | c926a2e03e634fb148b091e0aca7f9ca99dcf512 | PASS | ACC-4.1, ACC-4.3 / 판정 77.12 | 경미 항목과 5~7단계 남음. 템플릿들의 실장비 검증은 소유자 확인 필요(장비 없음). |
| S4-RF A-F4 A-F5 A-F6 | ba03b386132f16a57099c11ae09aafea3d03a82b | PASS | ACC-4.1, ACC-4.2 / 판정 77.4~5 | 4단계 나머지 경미 항목과 5~7단계 남음. |
| S4-RF B-F4 B-F5 B-F6 B-F7 B-F8 B-F10 B-F11 B-F12 B-F13 | 74e1b767bf828dfa744358b71f664daba1d4a49d | PASS | ACC-4.3 · 판정 77.11, 77.13 | 나머지 4단계 경미 항목과 5~7단계 남음. |
| S4-RF C-F12 E-F4 E-F5 E-F6 E-F7 E-F8 | c7e88c50c1c04d1ec67965bd3661de20f439b2f4 | PASS | ACC-4.1, ACC-4.2 / 판정 77.2~3, 77.14 | 4단계 나머지 경미 항목과 5~7단계 남음. |
| S4-RF D-F12 D-F13 D-F14 D-F15 D-F16 D-F17 D-F18 | f0f2c3d7f60a6d65f1a90c4fa1ff03b92fd68ff4 | PASS | ACC-4.1, ACC-4.5 / 판정 77.7, 77.12 | 4단계 수정 결과 취합과 5~7단계 남음. |
| S5-C2 N8 | 01952b8c43e60983358a6e5823ff754b3e0ab1b0 | PASS | ACC-5.2, ACC-5.4 / 판정 76 | S5-N8 구현 및 이후 꾸러미 남음. |
| S5-N8 | 6e346788dcb0acf9654008e5efcc2ce6f5e8b999 | PASS | ACC-5.2 자동 몫 / 계약 40 | 실장비·실제 DLL 소유자 확인 필요. S5-N9부터 남음. |
| S5-C2 N9 | ff33c35be9918c9e9e835d105e6f776ab58df143 | PASS | ACC-5.4 / 판정 76.2 | S5-N9 구현부터 남음. |
| S5-N9 | 3040738a8cef3bf3a12fca332df76d997ac9928c | PASS | ACC-5.4 자동 몫 / 판정 76.2 | 실제 Python 적합성은 소유자 확인 필요. S5-G1 이후 남음. |
| S5-N5 permit | 33b85952ae4c62c4d3c4bef83bb6a43f5da5b6c8 | PASS | ACC-5.3 / 판정 77.4 | S5-G1 이후 남음. |
| S5-G1 | f37983a155e3a56a101868f9b8232597ce8fe646 | PASS | ACC-5.1·5.6의 키트 · PF-1·2 | S5-G2 이후 남음. gutter 표시와 띠의 실제 화면은 소유자 확인 필요. |
| S5-CGa debug | 76184edd13f19ee8b7b8aa191825362c62484a22 | PASS | ACC-5.1·5.5의 디버그 제어 표면 | S5-G2 엔진·호스트·클라이언트부터 남음. |
| S5-CGa debug codecs | d73090755479ca1426f20f16f22927463d922197 | PASS | ACC-5.1·5.5 / 디버그 제어 본문 | G2 실제 엔진·모델 이후 남음. |
| S5-CGa virtual pause | b915e0f8247915f92a182661c8caa943c9ff4361 | PASS | ACC-5.1·5.5 / 가상 정지 기록 | S5-G2 실제 프로세스 재검증 이후 남음. |
| S5-G2 debug | 26deff1caf57641e1f5652b7586373dc90fb98be | PASS | ACC-5.1·5.5 디버그 제어와 기록 위치 · EOF·만료 | 모니터·수동 모델과 디버그 화면 이후 남음. |
| S5-CGa monitor | b892184d11215d12c6f5c877e4b12e2b6c4081e1 | PASS | ACC-5.5·5.6(계약) | 서비스·도킹 경로 |
| S5-CGa manual evidence | 1824dbec4dba8085c653cc7d261822e34c98a79a | PASS | ACC-5.5·5.6(계약) | 수동 가드·모니터 서비스·도킹 화면 |
| S5-G2 monitor history | 3d9e3c13904b69a8fbcbf1ef8b32d26440a82c00 | PASS | ACC-5.5·5.6의 모니터 통지·선택 삭제 | 수동 조작의 엔진 가드·기록 및 화면 |
| S5-CGa manual lines | 6e84d63115097cac62d25192b21206853409e553 | PASS | ACC-5.5·5.6 수동 사건 계약 | 수동 엔진·호스트와 화면 |
| S5-G2 manual | bc2f6612e586b06974e249940537633a4a3db574 | PASS | ACC-5.5·5.6 배선 역할 수동 경로 | 배선 밖 끝점의 세션 한계와 디버그·모니터·팩 화면, 6~7단계 |
| S5-CGa manual scope | c9ab715b33360a27426d525ca2792bbe207c7ea8 | PASS | ACC-5.5·5.6 직접 선택 계약 | 직접 선택 연결과 화면 |
| S5-G2 manual endpoint | e494dd026c19abbffab8ed56283af753444b7399 | PASS | ACC-5.5·5.6 배선 밖의 수동 조작 | 디버그·모니터와 팩 화면 |
| S5-G3 | 85de580952298b73af6fb92cac4f72adb1cd0219 | PASS | ACC-5.1 자동 시험, ACC-5.6 소유자 확인용 디버그·기록 화면 | 창 명령·삭제 확인 조립 G6 |
| S5-CGb 모니터 폼 | 1703e6fc3d1a17f38d5b28e1c9995d41eb0a7dab | PASS | UC-5.7 · ACC-5.6 화면 근거 | 모니터 폼·관찰 띠와 조립 |
| S5-G4 | 066c9967aa0fed26502183fd12ffa277519baf6c | PASS | ACC-5.6 창 없는 화면 근거 · UC-5.7 모니터와 수동 요청 | 최종 조립·연결 시험은 G6, 화면은 소유자 확인 필요 |
| S5-CGb packs | e2ea1ea531d169c97b920ce943b4397ea8680ed2 | PASS | PCK-5 · UC-5.8, ACC-5.5 손 대화록 | 엔진·팩 관리자와 무인 허가 시험 |
| S5-G5 | c4704c22a7c3a7361a6bd92204aaa65aca8554d0 | PASS | PCK-5 · UC-5.8, ACC-5.5 제어 통로·ACC-5.6 창 없는 시험 | 화면 조립·디버그 시나리오와 묶음 D 동결 |
| S5-CGb debug keys | 2ec3b9017d1d0fd281a708d7f701e1959528dfc8 | PASS | UC-5.1~5.5 · ACC-5.1/5.6 키 계약 | 주 창 조립과 실제 시나리오 |
| S5-G6 | 58a9ddfa77490a900ed8a57351832206928d8611 | PASS | ACC-5.1 실제 엔진·시뮬레이터, ACC-5.6 창 없는 조립 | 병합 gate M1 수정 뒤 5단계 끝 |
| S5-RF M1 | e8d0a0cb810d37bab627c4e2e9d624fe297b38a2 | PASS | 106 UTF-16 단위 경로에서 이름 뒤 NUL 두 바이트가 없음을 수정 전 결정적으로 재현. FileNameLength는 이름 바이트만, 호출 버퍼는 NUL까지 포함. 네 정렬과 격리 대상 충돌 때 기록·첨부·기존 대상의 바이트 보존을 검사 | S4-RF2 D-N1. 병합 때 원본과 첨부가 남고 격리 대상이 없었음. 이전의 잘못된 이름 처리와 격리 뒤 개별 삭제까지 모든 실패가 무변경임을 보장할 수 없음 |
| S4-RF2 D-N1 D-N4 D-N6 D-N7 D-N9 | ea2a17970dc6713ca16eead7be233fd4be0293ee | PASS | 판정 78.1 · 세대와 연결별 미확인 채널 보존, 다음 엔진과 다음 벤치에서도 둘째 확인 · D-N4/6/7/9 | N1 관문과 판정 78.3~5 |
| S4-RF2 N1 N5 | 82af7852c00ffa25e1c7edbec223612465c780b7 | PASS | 판정 78.2 · N1/N5 | 제어 통로 거부·화면 어휘 이후 남음 |
| S4-RF2 C-N1 C-N2 C-N3 C-N4 C-N5 C-N6 C-N7 D-N2 D-N3 D-N5 B-N5 | f1d8923d033f45cfa5efd556fb53ed1bd14bebf7 | PASS | 판정 78.3~4 · ACC-4.1/4.5 | can@1 보존과 제품 대화록·결함 행 등 남음 |
| S4-RF2 B-N1 | 1c2e3e350b5a674ad69fc880054a0aade020492d | PASS | 판정 78.5 · ACC-4.4 | 제품 벤치 대화록·장비 바이트 결함과 열기 효과 추적 |
| S4-RF2 C-F3 N2 N3 N4 B-N2 B-N3 B-N4 B-N6 D-N8 | 33642a96125d4af4c916aa7ed7b6938a6c1ffca7 | PASS | 판정 78.6 · ACC-4.1/4.3/4.4 · 엔진과 클라이언트 기준 바이트 | 5단계 마감과 판정 79절의 검토 대기 |
| S5-END | 33a9282beae0c903487d70138ee6edab1db4b9d5 | PASS | ACC-5.1~5.5 자동 몫과 ACC-5.6 창 없는 시험, M1과 팩 게시·디버거 기본 벡터 | 실제 Python·실장비·화면은 소유자 확인 필요. 주도 세션 검토 및 수락한 결함의 수정 뒤 병합 |
| S5-RF A-F3 | 7541de45f81900ca52ec27eb137b6ecce7e02546 | PASS | 콜백 신원 불일치의 거부·무재전송·확인된 끝 안전 | E-F1~F6·F10, 주요·경미 |
| S5-RF E-F5 E-F6 E-F10 | ad4c7cfccbe8bdbb29bc72fcfec6351f77095c1d | PASS | 디버거 교환·DLL 대역과 무장 실패 열 위치 | E-F1~F4와 관문 표, 주요·경미 |
| S5-RF E-F1 E-F2 E-F3 E-F4 | 38e1d0e24f0730da53912677e7fc3f27d1eff62e | PASS | ACC-5.1~3 관문 | 주요·경미 지적 |
| S5-RF A-F1 A-F2 B-F1 B-F2 B-F3 B-F4 B-F6 C-F6 | dd2be42534f0632a0326fb173d61efa175c48173 | PASS | ACC-5.1~5.5 | 주요·경미 수정 중 |
| S5-RF A-F6 A-F7 A-F8 C-F1 C-F2 C-F3 C-F4 C-F5 C-F7 C-F8 C-F9 C-F10 D-F1 D-F2 D-F3 D-F4 D-F5 D-F10 F-F1 F-F2 F-F7 | b100aa30d386594a1afbe1ad50a54a9d89a095b0 | PASS | 제어·화면·기록·팩 | 화면·장비·결함 장치의 남은 수정 |
| S5-RF D-F6 D-F7 D-F8 D-F9 D-F11 D-F12 D-F13 D-F14 D-F15 D-F16 D-F17 D-F18 B-F7 B-F8 B-F9 B-F10 B-F11 B-F12 B-F13 C-F11 E-F7 E-F8 E-F9 E-F11 F-F3 F-F4 F-F5 F-F6 F-F8 | c388fe3a40abaafa56f25212c4f20999ab0aef0c | PASS | ACC-5.1~5.6 | 주도 세션 수락·병합, 소유자 확인 |
| S6-D1 | a8bd90f8bcddb616aea70e295f8033a332774b3f | PASS | ACC-6.1~6.5의 요구 대응과 경로 명세 | 각본 ACP·제품 구현, ACC-6.6 소유자 확인 필요 |
| S6-F5 C1 C3 C4 C5 C6 | e5ed8bb128f869381fb9176cbc3f8cf936b638b2 | PASS | C1·C3~C6, 화면과 기록부 시험 및 핵심 gate | C2 실장비 두 수준의 전송 철자는 판정 요청. 화면 배치 확인은 소유자 몫 |
| S6-C 41 | a5d546fadb6263fdae598e02f073e32bf2b1490b | PASS | 계약 41의 손 기준, MCP 초기화·쪽 조회·미등록 도구 거부 | ACC-6.2는 생산자와 계산 도구 및 프로세스 시험까지 열림 |
| S6-C 42 | 0005516e1a5f571eb8c729afaf5620cdd3ccca34 | PASS | ACP 손 대화록의 발화자·원문·execute 거부·취소, 매번 확인하는 시작 표면 | ACC-6.1·6.3의 프로세스 경로는 S6-N5. 사본 저장의 windows 기능 판정 요청 |
| S6-C 13·23·25 | c32bfa17891107b8ad06ab413470c9cf1a992a06 | PASS | ACC-6.1·4·5 계약, 혼합 프로필 편집 시험 | 조각 선택과 계획 비교 구현은 물결 1 |
| S6-CG 42·49·36 | ff64aed5b66b8f02bbcb8331872bca5e3c1410df | PASS | ACC-6.1·3 계약, 띄우기 단회 확인·설치 위치·가져온 파일 변경 검출 | 패널 동작·조립·실행 차단의 구현은 물결 1~4 |
| S6-N1 | 9468f8eb71374c9e2708393b1b395d9e5c47d28b | PASS | ACC-6.2 손 값·바이트 왕복, 64개 경계, 비공개 필드 거부 | 생산자의 가림과 계산은 S6-N4. 판정 83.1의 이름 붙은 한계 반영 |
| S6-N2 | f09e31ecba928a4af42cf0922bda06fa51b51c3a | PASS | ACC-6.5 다섯 변경의 양성·음성, 동등 단위와 미해석 위치 | 검토 화면과 다음 실행 연결 |
| S6-N3 | 7888c0542a78936eb55ae255a9746cc0ccbd9417 | PASS | ACC-6.1 편집 국소성·낡은 판 거부 | 의미 단위 묶기와 화면 연결 |
| S6-C-LANG | c588d0955bde193a5f5c169c897b20aac76bbf8e | PASS | UI-14·ACC-7.5 설정 저장·기본 언어와 고정 어휘 대조 | 두 창 즉시 반영과 기존 화면·CLI 출력 이관 |
| S6-G-LANG | 1b8a3d8766a25cec9d757c9a7605cf35d7ebc90d | PASS | UI-14·ACC-7.5 열린 두 창의 언어·검색 상태, S6 대화 확인과 검토 글 | S7의 기존 화면과 명령줄 이관 |
| S6-G1 | b457f4ffef3d48cfe153008a9841834b00851fa9 | PASS | ACC-6.1·6.4 사용량·시작 확인·늦은 턴과 권한 모델 | S6-N4 지식 서버와 N5 사본, G3·G6 대화 화면과 가짜 상대 조립 |
| S6-N4 조회 | 8df4621c3b0d72a562e50ba502dc7f27de2e8efb | PASS | ACC-6.2 세 값의 역할 결합·비공개 대상 필드 배제·실제 stdio 자식 | check·plan 원문 다이제스트 계층 판정과 계획 계산 남음 |
| S6-N5 | 42a34c36a04b63a59a98ebc9278ecd0678e871ab | PASS | ACC-6.1·6.3의 프로세스 몫. 두 턴, 사본 제안, 실행 권한 거부, 취소·회수 후 정리 | 스튜디오 조립과 개별 검토, 실제 공급자 로그인은 별도 |
| S6-G2 | f324dfbabe2b279572e5e9bd98dfefbc19be5e15 | PASS | ACC-6.4의 프로필 목록, AST-5·6과 ACC-6.1의 조각·낡음·undo 모델 몫 | 앱의 실계획 연결·실문서 반영·실행 전 확인은 G4~G6 |
| S6-G3 | 0707a7534b9d44f3eb39bc751c86192d4e64b083 | PASS | ACC-6.1의 입력·권한 경로, WU-6의 조합 Enter, ACP 모델·모드 선택 | 화면 실측·실제 에이전트 로그인은 소유자 확인 |
| S6-G4 | 99283eb9d7f87a461be4b64f251b45de9970e391 | PASS | ACC-6.3·6.4 검토의 위험별 수락과 거절 후 모두 수락에서 제외, 낡은 패널 사건 무효 | 앱의 실제 문서 반영과 다음 실행 확인은 G5·G6 |
| S6-G5 | 51d375720e5adc86dc2b72ac7f9549deaa2c9da3 | PASS | ACC-6.4·6.5 변경 줄의 확인·취소·다른 입력, 확인 전 엔진 요청 수와 수락 후 한 요청, 현재 문맥의 디버그 키 | 앱에서 편집 반영 뒤 줄 전달은 G6 |
| S6-G6 | 80cdf18c8caab5e7a3c87812368e8fbdb2e12003 | PASS | 각본 상대의 두 조각과 통전 확인, 한 번 되돌리기, 사용자 시뮬레이션 기록과 사본 정리를 검증했다. | 실제 에이전트와 Windows 화면은 소유자 확인 필요. N4 정적 계산은 판정 대기. |
| S6-C-AUTHOR | 6325ea04f42bfde254a7049dd7ee7425d699e47d | PASS | 루트 삽입, 블록 복제의 BOM·혼합 줄 끝·되돌리기, 빈 블록의 진단을 대조했다. | 빈 프로젝트의 창 없는 시나리오는 S6-G-AUTHOR에서 연결한다. |
| S6-G-AUTHOR | 11129e4afea301368286d5584d5e26541688cc48 | PASS | ACC-7.6 키보드 작성·값 검증·원문 저장·실행 취소·복제·이동·삭제, 손 기준 대조 | 실행 시나리오의 시뮬레이션은 S7-AUTHOR-E2E, 시각과 IME 실물은 소유자 확인 필요 |
| S7-CX | 8208bbab743d45cef14fd9cc5e43e2bda28f30fb | PASS | ACC-7.2의 XML·CSV 형식, 실제 기록의 판정 없음과 벤치 판정 여덟 가지 기준 | 본문과 실제 CLI는 S7-N1·N2, 공개 안정은 가린 실장비 확인 뒤 |
| S6-N4 | b01492801dafab628e82d7488cf9b7023f56b5c5 | PASS | ACC-6.2·6.3 · stdio 계산, 범위·시간선, digest API 경계 | S6-END |
| S6-END | 6d48d88de32ced0732d5c2db74c4c1759ead17cb | PASS | ACC-6.1~6.5 자동 검증 · 6.6 소유자 확인표 | 7단계 언어·내보내기·실물 확인 |
| S7-N1 | 05fe809f87ad3bafd450a37f5f835a09ea5b1fc5 | PASS | ACC-7.2 · 여덟 판정·판정 없음, 특수문자, 미완·연습의 XML·CSV 손 기준 | CLI, 성능, 문서 |
| S7-L | 9ef49e28161cfeee454c267d57e0fef02bddb85a | PASS | ACC-7.1 · 옛 문서 19개와 작업공간 제외 행 제거 | tools 예외와 원격 태그는 병합 시 주도 세션 확인 |
| S7-GP | 382716689b62e01854bcc95dc101fd75de7974bd | PASS | 실제 표시 위치 변화, 원문 판과 계획 도착, 조합 활성 및 R1~R5의 표본과 분위수 | release 측정과 GPU·실물 IME는 소유자 확인 |
| S6-RF A-F1 B-F2 A-F3 | cb86a789e0a8c8be0ef1d2327a4e69efda6f4d73 | PASS | ID만 있는 권한 요청 거절 대화록, 범위·종류 누적, 프로필 사본 손 바이트·칩·원본 보존·보호 키 거절 | fix-6 2·3절 남음 |
| S6-RF A-F4 B-F1 B-F3 B-F4 E-F2 E-F3 | dc2eedc92ef1914f2779d29d0cb5ec426677f711 | PASS | 인증, EOF, 판 불일치, 거절·한도·중복·취소·늦은 권한·미지원 요청, 선언과 쪽·계산·오류 손 기준 | fix-6 2·3절의 다른 지적 남음 |
| S6-RF A-F2 E-F4 C-F1 C-F2 C-F3 C-F4 D-F5 | f191f551f04d8b786830e9a02b7110781fb51ad4 | PASS | 재분석 표지·하드 링크·회수, TOML 배열과 새 블록, 실제 분석의 기존 오류, 낡은 행과 수락 비활성 | fix-6 2·3절의 다른 지적 남음 |
| S6-RF C-F5 C-F9 D-F1 D-F2 D-F3 D-F4 D-F6 D-F7 D-F8 E-F1 E-F5 C-F13 | 5f851212788ecc527f86205ff1cc40d7da42b9c9 | PASS | 실제 방전 구간·관측·벤더 영향, DUT 한계와 그룹 범위, 코드 역할·읽기 작성, 두 언어 paint·권한·스트림 시험, 명시 id·무판정·실행 오류·다중 경로 내보내기 손 기준 | fix-6 3절 지적 남음 |
| S6-RF A-F5~8 B-F5~12 C-F6~8 C-F10~12 D-F9~16 E-F6~17 | d793800fff2bdeccba120ab2bcb9df92dc0ce0ef | PASS | ACC-6.2~6.8, 판정 86의 모든 경미 지적, 실제 stdio와 창 없는 키·표시 검증 | 7단계 언어와 내보내기, 실제 화면 넘침 소유자 확인 |
| S7-G-LANG | 4df7aa94aba723dd7936d4cf3cdfef8807614772 | PASS | ACC-7.5 기록 투영, 상태·빠른 수정·폼과 가상화 행의 언어 전환 | 벤치 화면·셸 알림과 CLI 인간 출력 |
| S7-G-LANG 벤치·셸 | c108e684d62dcf863d114deb39eb333940edc9b9 | PASS | ACC-7.5 벤치 근거·시계·원문·폼과 셸 확인창의 취소·초점, 상태 및 알림 갱신 | CLI 진단과 언어별 기계 출력, 소유자 화면 확인 |
| S7-C-CSV | fe4ae5329649febad8670461b1381ed6ea29969b | PASS | 판정 88의 두 이름과 어휘, std 0.5.0 독립 해시 및 두 문법의 손 짝 | 구현 및 ACC-7.7 측정 |
| S7-N-KNOW | a45e9f0f66aa1a321048c61a32f81ff860ad9b4d | PASS | 87.4의 협상·쪽 입력·전송 오류 | 리드 이름 정책 반영 |
| S7-DEBUG | 33a7db1dffc484d4b9acf2f7d993013902c3160e | PASS | 89절 기록의 다섯 정지와 심박 만료, 종료 원인 구분 | 실제 화면은 소유자 확인 |
| S7-N-LANG | 3c3d81c9e91b29e04963dec46eda4480f49d17ff | PASS | CLI 기본 영어·명시 언어와 고정 전송 형식 | 기록 내보내기와 시나리오 수용 |
| S7-N2 | d134b8c2a4210372e4646666dd40f975cdc0f17e | PASS | ACC-7.2 실제 hbs의 표준 출력과 오류 | release 성능 측정 |
| S7-AUTHOR-E2E | ddb8fe55ab90c2f01e499b62bbbda932e8cf1bec | PASS | ACC-7.6 작성·저장·실제 시뮬레이션 | 소유자 화면 확인 |
| S7-N-CSV | 39178f055b0c14f2b65ac03d1b374bc467fb078f | PASS | ACC-7.7 순수 변환·거부·팩 해시 | 보기·경로 선택·측정 |
| S7-G-CSV | c5536398dfae477c09363cd9323cd26c2ccc3404 | PASS | ACC-7.7 실제 문서·경로·변환과 두 보기의 개발 측정 | 소유자 화면·release 측정 |
| S7-G-LANG 진단 | 416de225e4e642d7770f0a68069e6ebc750eccb1 | PASS | ACC-7.5 실제 check의 두 언어와 원자료·기록의 보존 | 소유자 화면과 실물 표시 확인 |
| S7-D | 2e27aab163f2658e941e4506f93b06ca904d2d0e | PASS | ACC-7.2·7.5·7.6·7.7 사용 경로 | 소유자 실장비·표시 확인 |
| S7-G-UX90 | daf8208beb2f135cc1ae8832bca131aad9be5417 | PASS | 판정 90.1~4, ACC-7.5 | 실물 화면은 소유자 확인 |
| S7-END | 499ca9d4d84fb9c24916591a08711396f6484f89 | PASS | 7단계 구현 마감 | 병합·release와 소유자 확인 |
| S7-RF A-F4 | d419cdb9830adf676c7382b0c8e16f63d127345b | PASS | ACC-7.7 양방향 상태 시간선과 파일 보존 | 2절 주요와 3절 경미 |
| S7-RF 주요 A·B·C·D·E | 1ed5f28ef7962142eab5a1ccc9613f01e6cba83f | PASS | ACC-7.2·7.5·7.7, 판정 91.1~8 | 3절 경미 |
| S7-RF 경미 A·B·C·D·E | da5876211bf722f7c5c5f6ad0d660564f138a34a | PASS | ACC-7.2·7.5·7.7, 판정 89~91 | 7단계 수정 마감 |

## 전체 마감

6단계 수정 마감은 d793800f이고 판정 87로 main 4863b65에 병합됐다. 7단계의 499ca9d4에 대한 판정 91 수정은 da587621에서 핵심 gate를 통과했다. 저장한 실행의 JUnit·CSV, 기본 영어·한국어 화면과 콘솔, 명령을 치지 않는 작성에서 시뮬레이션과 입력 사본까지의 흐름, CSV 테스트 파일의 보기·변환·가져오기·내보내기, 89절의 제어 상실 회귀와 90절의 화면 결함 네 건이 자동 검증에 포함됐다. 실패 기록의 사건 번호, 반복 시험, 개발 측정과 소유자 확인표는 report-7.md에 있다.

주도 세션의 병합·전체 gate·release 측정, 소유자의 실제 화면·장비 확인과 가린 탐침 뒤의 공개 선언은 별도 상태다.

REPORT S47-X da5876211bf722f7c5c5f6ad0d660564f138a34a gate=PASS stage=7-RF
