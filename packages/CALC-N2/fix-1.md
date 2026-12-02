# CALC-N2 수정 회차 1 (주도 세션, 판정 J138)
- reviewed_commit: e96d848a7b2da1696af1892ca6f49bc461ef8de3

## 판정 (J138)
1. **앱 폴더.** 범위를 넓혔다.
   - 넓힌 파일: `ops/build-app.cmd`, `tools/test-gate.ps1`, `tools/gate.ps1`, `tools/README.md`, `docs/process/setup.md`, `README.ko.md`, `docs/README.ko.md`
   - 네가 낸 안(두 스크립트가 함께 짓고 `packs\<Pack>\bin\<Bin>.exe`에 넣는다)대로 한다.
   - 자체 시험이 그 bin과 꾸린 `packs\`, 고지문을 본다. gate의 third-party 뿌리에 calc를 넣는다.
   - `tools\`를 고치므로 자체 시험도 PASS여야 한다.
2. **제품 확인 길(설계 결정 1).** 승인한다. 프로그램 바이트를 보지 않고, 프로그램을 뺀 선언의 다이제스트로 확인한다.
   - 받아들인 한계(앱 폴더의 exe 바꿔치기)는 `hbs.exe`와 같은 경계다. 별도 검토는 붙이지 않는다.
   - 실행된 바이트는 팩 다이제스트로 기록 머리에 남는다.
3. **추인.** 결정 4(형식 벡터의 인자는 첫 `outputs` 사례), 결정 5(캡처한 수도 유효숫자 12), 결정 7(시험 설치는 std만)을 추인한다.
4. **`hbstudio` `fx_ask2`.** 판 5 때문에 생긴 실패이고, LB-N이 main에서 고쳤다. 새 main을 합치면 사라질 것이다. 합친 뒤 `hbstudio`를 돌려 확인한다.
5. **범위 밖 문서.** 범위에 더했다.
   - `docs/architecture/interfaces.md` 168행
   - `docs/design/11-modules.md` 31행(`protected` 줄로 더함)
   - `tools/README.md`

## 할 것
- 위 1과 5를 한다.
- main `963e6bc4f7c7a212e5823341aed724e34d908d6e`(LB-N, KEY-C 병합)을 합친다.
  - 겹칠 곳: `Cargo.toml`과 `Cargo.lock`(KEY-C의 `hbs_keymap`), `layers.json`, 코드 지도, 기능 사양서.
  - `scope.txt`의 base를 그 커밋으로 옮겼다.
- 핵심 gate와 자체 시험을 통과시키고 `hbstudio` 시험도 돌린다.
- 보고 본문을 새로 써서 마지막 메시지로 낸다(맨 앞에 판정마다 한 일).
- 마지막 줄은 `REPORT CALC-N2 <커밋> gate=PASS|FAIL`.