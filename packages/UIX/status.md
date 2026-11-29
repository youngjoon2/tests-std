# UIX 진행 기록

## V 끝

- 가지 `pkg/UIX` · 커밋 `3ebc42f49f23ed0c419aec8b32c3f38ae6230d09`
- UC-1부터 UC-14까지 실제 앱 화면 16개를 촬영했다. UC-5는 단계와 다이어그램, UC-9는 벤치 패널과 설정 마법사를 각각 찍었다. 영어·한국어와 One Dark·One Light를 조합해 기준 PNG 64장을 보관했다.
- 기준 그림 모음은 [V 기준 갤러리](../../../g1/target/uix/shots/baseline/index.html)에서 연다. 각 축소 그림을 누르면 원본 크기로 열린다.
- 다시 찍으려면 `g1`의 PowerShell에서 아래 명령을 실행한다. 결과는 `target\uix\shots\index.html`과 같은 자리의 PNG다. 최초 기준본은 `target\uix\shots\baseline\`에 따로 보관했다.

```powershell
.\crates\hbstudio\examples\uix\capture.ps1
```

## 촬영과 검증

- 장면마다 설정, 배치, 최근 폴더, 통전 기록부와 사용자 팩 자리를 `target\uix\` 아래에 마련했다. 예제 프로젝트와 제품 팩은 사본을 사용했다.
- 메뉴, 탭, 패널, 설정 창과 팔레트는 앱 명령으로 열었다. 디버그·모니터와 대화·변경 검토에는 메모리의 모의 관측값을 공급했고, 결과 패널은 저장된 시뮬레이션 기록을 열었다. 세부 장면은 해당 내용을 읽을 수 있도록 기존 패널을 여닫고 크기를 조절했다.
- 촬영 중 포인터가 행을 강조하지 않도록 개발용 창을 포인터 영역 바깥에 배치했다. gpui가 해당 창에 그린 프레임만 PNG로 저장했다.
- 같은 명령으로 109.4초와 94.8초에 전체를 촬영했고, 각 파일의 SHA-256이 두 회차에서 모두 일치했다. 주 창은 1280×800(60장), 별도 설정 창은 1536×1095(4장)였다. 갤러리의 64개 링크와 원본 파일을 대조하고 네 조합의 그림을 직접 확인했다. 촬영 프로세스는 모두 종료했다.
- 창 없는 새 시험 2개가 저장된 소스의 중단 위치·측정의 출처·가상 시계와, 권한 대기·제안 차이·원문 보존을 확인했다. 중간 gate에서 기존 벤치 닫기 거부 시험이 한 번 90초 제한을 넘겼다. 이 시험을 수정하지 않고 최종 core gate 전체를 다시 통과했다.

`[gate] PASS (core: inputs, toolchain, paths, format, links, layers, scans, dependencies, clippy, tests)`

## 막힘

없음.

## 다음 단계

**V 끝. 추가 1 기다림 → 도착 확인.** V 검증 중 `brief.md`에 「추가 1 (확정 견본)」과 견본 두 파일이 도착했다. 소유자의 V 종료 지시에 따라 이번 턴은 여기서 마친다. 다음 단계는 추가 1에 따른 K다.

## 진행 중 발견한 범위 의존성

- 막힘(설정 단계). 설정 12를 추가하려면 현재 범위 밖의 `crates/hbs_workspace/src/fixtures/settings.rs`에 있는 길이 10의 스냅샷, `tests/surface/contract27/settings.rs`의 키·기본값과 문서 대조, `tests/fixture/contract27.rs`의 전체 키 목록 및 `tests/fixture/contract27a2.rs`의 값별 직렬화, `src/lib.rs`의 설정 타입 공개 목록을 함께 갱신해야 한다(모두 hbs_workspace 기준). 주도 세션에 해당 경로의 범위 반영을 요청한다. K·T·D·환영은 독립적으로 진행한다. 설정 표와 문서 대조의 끝 검증은 Doc 단계와 맞물린다.
