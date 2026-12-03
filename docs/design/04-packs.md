# 4. 팩 구조

목차와 확정된 결정은 [README](README.md)에 있다.

**기술 선택.** 드라이버는 프로세스 밖 어댑터다. hbstudio의 자체 프로토콜(버전 있는 줄 단위 JSON-RPC 2.0, stdio)을 기존 `hbs_rpc` 위에서 말한다. 프로세스는 접속점마다 하나, 코드 명령 팩마다 하나다. 이유:

- 드라이버의 일은 하드웨어 접근이다. Python과 C는 COM 포트, 소켓, HID, 벤더 DLL(32비트 포함)에 닿는다. WASI는 닿지 못한다.
- Rust에는 안정 ABI가 없다. 벤더 DLL의 충돌이나 막힌 읽기가 엔진과 GUI를 멈추면 안 된다.
- 멈춘 접속점은 혼자 죽고, 그 위의 장비만 "상태 알 수 없음"이 된다.
- 한 COM 포트는 한 프로세스만 연다. RS-485 버스 하나에 릴레이 보드 여럿이 달리면 한 어댑터가 그 인스턴스들을 모두 맡는다.

MCP는 장비 프로토콜로 쓰지 않는다. 단위, 출처, 세션 소유, 안전 상태가 없다. 연결 하나가 호스트 스레드 넷을 쓰므로 접속점은 코드 상수로 16개까지다.

**매니페스트(`pack.toml`).** 모든 것을 정적으로 선언한다. 카탈로그, 자동 완성, 검사, AI 스냅샷이 프로세스를 띄우지 않고 동작한다. 매니페스트가 유일한 원천이다. 실행 중에 같은 내용을 다시 묻는 호출은 없다.

- 팩: `id`, `version`(semver), `host_api` 범위, `license`(SPDX), `files`(신뢰 해시에 들어가는 파일 목록).
- `[[driver]]`: `id`, `implements`(타입 여럿 가능), `groups`, `transports`, 주소 종류, `settings` 스키마(인스턴스 설정), `target` 스키마(DUT 쪽 설정: CPU 이름, 인터페이스, 속도, 보레이트), `open_effects`(열 때 생기는 일: 제어선 변화, 보내는 바이트, 장비 리셋 가능성), `identify`(신원을 묻는 질의 또는 "없음"), `descriptor` 또는 `run`.
  - 기술 파일 드라이버(`descriptor`)는 `open_effects`, `identify`, `settings`, `target`을 기술 파일에 적고([14장](14-example.md)), 코드 드라이버(`run`)는 매니페스트에 적는다. 둘 다 있으면 `key-conflict`다. 레지스트리의 드라이버 요약은 적재기가 기술 파일을 읽어 채운다([ADR 0032](../adr/0032-stage-3-contract-decisions.md)의 U, 3단계 계약 계획의 N OD-75).
  - 벤더 동작은 기술 파일 드라이버가 기술 파일의 `[verb.<벤더>.<동작>]`에 선언한다. 벤더 이름은 선언한 팩 id의 첫 조각이다. 적재기가 그 선언을 레지스트리의 평범한 값으로 옮기고, 완성과 결합이 같은 곳을 읽는다. 코드 드라이버의 꼴은 5단계의 코드 명령 계약과 함께 온다(N OD-76).
- `[[type]]`: `file`(타입 파일의 경로).
- `[[command]]`: 그룹 명령은 `id`(`<팩>.<그룹>@<major>`)와 `file`(그 그룹을 쓴 `.hbt` 파일의 경로)이다. 코드 명령은 `id`, `run`, `params`, `outputs`, `roles`, `effects`, `sim`이다([14장](14-example.md)의 예).
  - 코드 명령의 출력은 `unit`(고정 단위), `type`(`int`, `bool`, `text`, 열거), `like = "<인자>"`(그 양 인자의 차원), `like_unit = "<인자>"`(그 `unit` 인자가 준 단위) 가운데 하나를 쓴다. 인자 타입 낱말에는 `quantity`(어느 차원이든)와 `like:<인자>`(그 인자와 같은 차원)가 있다. 출처 `origin = "computed"`는 계산만 하는 명령의 것이다: 역할과 효과를 선언하지 않고, 호스트는 그 명령의 콜백을 받지 않는다([5장](05-command-model.md), [ADR 0059](../adr/0059-calc-code-commands.md)).
  - 선택 키 `command_vectors`(뿌리, 나열한 파일 하나)는 코드 명령의 손 계산 벡터다. `hbs pack test`가 그것을 돌린다([hbs_catalog.md](../interfaces/hbs_catalog.md)의 「계산 코드 명령 팩 `calc`」, `conformance.md`).
  - 코드 명령은 낼 수 있는 큰 파일을 `artifacts = [{ name, media, max_bytes }]`로 선언하고, 인자 타입 `secret`을 쓸 수 있다([ADR 0061](../adr/0061-session-resources-aggregates-artifacts.md), [ADR 0062](../adr/0062-secrets-and-masking.md). 매니페스트의 키는 동작·세션의 `artifacts`와 같은 꼴이고 `secret` 인자는 `params.<이름>.type = "secret"`이다. 전송은 `command.run`의 `artifact_dir`와 끝 답의 `artifacts`, 시뮬레이션 실행에서는 비밀의 값 대신 표지다: [hbs_wire.md](../interfaces/hbs_wire.md)의 「P3-C2」).
- `[[unit]]`: 2단계에는 받지 않는다. 그 키는 진단 `unit-in-manifest`를 받고, 팩 단위는 그 단위를 쓰는 타입 파일에 선언한다([3장](03-device-types.md)). 매니페스트의 단위는 아직 열린 결정이다([hbs_bench.md](../interfaces/hbs_bench.md) 24절).
- 매니페스트의 경로는 모두 팩 폴더에서의 상대 경로이고 `/`로 나눈다. `\`, `..` 조각, 드라이브와 `:`, 앞의 `/`, 빈 조각이 든 경로는 받지 않는다(`path-form`). 경로는 `files`에 나열되어야 한다([hbs_bench.md](../interfaces/hbs_bench.md) 24절).
- `run`은 `{ program = "bin/adapter.exe" }` 또는 `{ interpreter = "python", args = ["adapter.py"] }`다. 인터프리터 경로는 팩별로 이 PC의 신뢰 기록에 적는다(허용 대화상자에서 고른다). PATH 검색, `.cmd`, `.bat`는 없다. Python은 고정 인자(`-X utf8 -u -B`)로 띄운다. 환경 변수는 호스트가 명시한 것만 넘긴다. 작업 폴더는 팩 폴더다. stdout에는 프로토콜 줄만 온다. 그 밖의 줄은 세고 버리며, 반복되면 그 장비는 "응답 없음"이 된다.

**프로토콜 v1 스케치.** 수는 십진 문자열로 다닌다.

```
엔진 -> 어댑터 (접속점마다 프로세스 하나)
  initialize        {protocol:1, host, manifest_sha256}        -> {protocol, adapter:{name,version}, manifest_sha256}
  driver.discover   {driver, transport}                        -> {candidates:[{address, hint:{vendor?,model?,serial?,location?}}]}  # 장비를 열지 않는다
  device.open       {instance, driver, address, unit?, settings, target?, mode:"normal"|"safe_only", deadline_ms}
                                                               -> {device, identity|null, endpoints:[{id,type,groups,channels,ratings}], sent:[bytes]}
  device.safe_plan  {device, revision, plan:[{endpoint, channel, target, delay_ms, grace_ms}]}   -> {stored:revision}
  device.invoke     {device, endpoint, call, verb, channel?, args:{voltage:{value:"12.0",unit:"V"}}, deadline_ms}
                                                               -> {outcome:"done"|"rejected"|"failed",
                                                                   values:{name:{value,unit,origin,t:[ns,ns],clock}}}
  device.subscribe  {device, endpoint, stream, channel?, credit}  -> {subscription}
  device.mark       {subscription}                             -> {mark_seq, t:[ns|null,ns], clock}   # 장벽: 이 번호 이하의 사건은 "창 이전"
  device.credit     {subscription, credit}                     (알림)
  device.cancel     {call}                                     (알림)
  device.kick       {device}                                   (알림. 계측기 워치독)
  device.safe       {device, deadline_ms}                      -> {channels:[{endpoint, channel, commanded}]}   # 저장된 안전 계획을 실행한다
  device.health     {device}                                   -> {status, detail?}
  device.close      {device}        shutdown {}
  command.run       {command, args, roles, deadline_ms}        -> {outcome, outputs, detail?}   # 코드 명령 팩. 계산 출력에는 t와 clock이 없다
  sim.advance       {to_ns}                                    -> {delivered_through_ns}    # 시뮬레이터 호스트만
어댑터 -> 엔진
  device.event      {subscription, seq, items:[{t:[ns|null,ns], clock, origin, data}], through_ns?, clock?}   # credit 안에서. through_ns는 워터마크
  host.invoke / host.wait / host.record                        # command.run 안에서만. 모든 호출이 가드를 지난다
  log               {level, text}                              # 손실 허용. 가득 차면 호스트가 버리고 수를 센다
오류: not_sent | rejected | outcome_unknown | io | unsupported | out_of_range
```

- 엔진이 모든 호출에 기한을 붙이고 끝남 / 실패 / 알 수 없음으로 보고한다.
- 어댑터는 stdin이 닫히면(EOF) 저장해 둔 안전 계획을 실행하고 자기 기한 안에 끝난다. EOF를 보는 스레드는 장비 IO와 독립이어야 한다.
- `device.safe`의 응답은 "보냈다"만 말한다. 도달 여부는 엔진이 그 타입의 상태 읽기로 직접 확인한다.
- 큐에는 우선순위가 있다: safe, kick, cancel과 credit, invoke 순이다. `hbs_rpc`에 예약 칸을 두어 stderr, `log`, 형식 위반 줄이 safe와 cancel을 굶기지 못하게 한다(양방향).
- `device.mark`는 "지금까지 장비에 쌓인 것을 다 흘려보냈다"는 장벽이다. `through_ns`는 "이 시각까지 봤고 밀린 것이 없다"는 워터마크다. 둘 다 창 판정에 쓴다([6.5절](06-script-format.md#65-창과-시간), [7장](07-engine.md)).
- 스트림은 credit 안에서만 온다. 원격 측정이 safe를 싣는 연결을 넘치게 하지 못한다는 것은 아직 보장이 아니다. 3단계 안전 관문의 항목이다(`hbs_wire.md` B8, S2-C 결정 39절의 5). 2단계는 적힌 보장(`hbs_rpc`의 손실 허용 여유와 stderr 규칙)만 참으로 둔다.
- credit은 항목이 아니라 `device.event` 메시지를 센다. 메시지 하나는 항목이 있든 없든 그 구독의 credit 하나를 쓴다.
- 구독을 끝내는 메시지는 없다. 구독은 실행 끝까지 있고, `device.close`가 그 장치의 구독을 모두 끝낸다.
- 시각에는 시계 이름이 붙고 값에는 출처가 붙는다. 그래서 `device.event`의 항목마다 `clock`과 `origin`이 있고, `through_ns`를 실은 메시지는 그 시각의 시계를 메시지의 `clock`으로 말하며, 장벽의 답도 `clock`을 적는다. 이른 쪽 경계를 모르는 시각은 `null`이다([hbs_wire.md](../interfaces/hbs_wire.md) 17.1절과 17.2절).
- 코드 명령은 장비 핸들을 갖지 않는다.
- 세션 자원(ADR 0061)은 어댑터가 맡는다: 세션의 시작·갱신·읽기·정지와 세션 사건, 집계 답의 근거 `basis`, 호출마다의 아티팩트 자리 `artifact_dir`와 답의 `artifacts`는 묶음 E로 더한다(더하기만, 프로토콜 주 버전 1 그대로). 그 바이트는 [hbs_wire.md](../interfaces/hbs_wire.md)의 「P3-C2」다. 세션의 이름(`session_id`)은 호스트가 짓고, 엔진은 시작 전에 그 세션을 멈추는 항목을 안전 계획에 저장한다: 어댑터는 `device.safe`와 stdin EOF에서 세션 항목을 먼저 실행한다. 어댑터는 아티팩트 자리 안의 선언한 이름에만 쓰고, 호스트가 그 파일을 스스로 잰다. 비밀 인자의 값은 벤치의 전송에만 실리고 시뮬레이션에는 표지가 가며 그 밖의 모든 곳에서는 표지와 가림이다(ADR 0062).
- 계산 코드 명령(출처 `computed`)의 답은 장비의 시각을 싣지 않는다. 엔진이 받은 시각이 그 값의 시각이다. 실패한 답의 까닭은 선택 멤버 `detail`에 글로 실린다([hbs_wire.md](../interfaces/hbs_wire.md) 32절, [ADR 0059](../adr/0059-calc-code-commands.md)).

**수명주기.**

1. **발견.** 정해진 세 위치를 훑어 매니페스트를 읽는다. 프로세스는 뜨지 않는다.
2. **허용.** 사람이 이 PC에서 팩마다 확인한다.
3. **탐색.** `driver.discover`가 후보 주소와 신원 단서를 준다. 장비를 열지 않는다. USB 장비는 COM 번호가 아니라 제조사·제품·시리얼 또는 포트 위치로 적는다.
4. **적재.** 벤치를 연결할 때 접속점마다 어댑터를 띄우고 `initialize`로 매니페스트 해시를 맞춘다. 실행의 계획이 부르는 코드 명령 팩의 프로세스도 실행을 시작할 때 띄우고 인사를 마친다. 그 시작에는 자기 기한이 있고, 명령 호출의 기한은 `command.run`을 보낸 순간부터 센다(판정 J199, ADR 0061의 결정 13·22: 시작과 인사의 기한은 코드 상수 30 s, 시작하지 못한 팩의 명령은 그 실행에서 쓸 수 없음).
5. **열기.** `device.open`은 기술 파일이 선언한 신원 질의만 보낸다. 상태를 바꾸는 동작은 보내지 않는다. 보낸 바이트를 기록한다. 포트를 여는 것만으로 생기는 일(`open_effects`)은 실장비에 처음 연결하기 전에 보여 준다. 신원은 "일치 / 선언 없음 / 확인할 수 없음 / 불일치"다. 불일치는 무장을 막는다.
6. **안전 계획.** 무장할 때와 자원 보유가 바뀔 때마다 `device.safe_plan`을 보낸다.
7. **상태 확인.** 모든 호출에 기한이 있고, 무장 전에 `device.health`를 부른다.
8. **내리기.** `device.safe`, 엔진의 확인 읽기, `close`, `shutdown`, 유예, 그다음에 종료.

레지스트리 세대 번호는 허용, 해제, 파일 변경마다 바뀐다.

**버전.** 축은 넷이다: 프로토콜 주 버전(`initialize`에서 협상), id에 든 타입 주 버전(타입은 그룹을 더하는 방식으로만 자란다), 팩 semver와 `host_api` 범위, 명령 id의 주 버전. `hbstudio.toml`이 팩과 타입 버전을 고정하므로 업그레이드가 테스트를 몰래 다른 것에 묶지 않는다. 규범은 손으로 쓴 기준 대화록과 타입별 적합성 벡터다. 동결은 메시지 묶음별로 한다([12장](12-migration.md)). 공개 안정 선언은 소유자의 실장비 검증 뒤다.

**신뢰와 안전.** 팩은 사용자 권한으로 도는 임의의 코드다. 화면은 샌드박스가 있다고 말하지 않는다.

- 허용 상태는 사용자와 PC마다 따로이고 프로젝트에 저장하지 않는다. 매니페스트가 나열한 파일의 내용 해시에 고정된다. 나열되지 않은 파일은 호스트가 읽지 않는다. 나열된 파일이 바뀌면 팩은 다시 꺼진다.
- 대화상자는 실제 실행 줄, 인터프리터 경로, 선언한 통신 수단, 라이선스, 해시를 보인다. 해시가 덮지 못하는 것(인터프리터의 site-packages, 실행 중에 읽는 벤더 DLL)도 적는다. 기술 파일만 든 팩은 "코드 없음"이라고 표시하되, 기술 파일이 장비에 보내는 모든 바이트를 정한다는 말을 함께 적는다.
- 프로젝트 안의 팩은 사람이 "개발 중"으로 둘 수 있다. 그동안은 파일을 고쳐도 꺼지지 않는다. 무장 대화상자와 실행 기록에 표시되고, 무인 허가(O3)로는 쓸 수 없다. 이 상태는 5단계의 팩 관리자와 함께 온다. 3단계의 신뢰 기록에는 그 자리도 명령줄의 길도 없다([ADR 0032](../adr/0032-stage-3-contract-decisions.md)의 M).
- GUI 없이도 허용한다: `hbs pack enable <폴더>`가 같은 내용을 보이고 팩 id를 입력받는다. 개발 중도 그렇다: `hbs pack dev <프로젝트 팩 폴더>`가 같은 내용과 개발 중의 뜻을 보이고 팩 id를 입력받으며, 프로젝트 자리 밖은 거부한다. `hbs pack disable <팩 id>`는 이 PC의 그 팩의 허용과 개발 중을 모두 거둔다([ADR 0060](../adr/0060-pack-install-ux-and-zip.md)). 제품에 실린 팩은 설치 목록의 해시로 확인하고 허용 절차가 없다.
- 한계는 플러그인 층 아래에 있다. 장비 링크는 `CheckedCall`만 받고, 그것은 엔진의 가드만 만든다.
- 팩은 폴더나 zip에서 설치한다([ADR 0060](../adr/0060-pack-install-ux-and-zip.md). [ADR 0039](../adr/0039-full-review-owner-bundles.md)의 결정 3을 고쳤다). 설치는 고른 폴더의 매니페스트와 나열한 파일을 고정해 읽고, 절대 경로, `..`, 재분석 지점, 크기 상한을 넘는 입력을 거부한다. 마켓, 서명, 내려받기, 자동 갱신은 없다.
  - **기대 다이제스트.** 사람이 적은 다이제스트를 엔진이 읽은 바이트와 견준다. 폴더면 팩 다이제스트, zip이면 파일의 SHA-256이다. 보내는 쪽은 `hbs pack digest`로 그 값을 준다. 다르면 두 값을 보이며 거부하고 아무것도 쓰지 않는다. 같으면 "다이제스트 일치"이고, 받은 바이트가 그 값의 바이트라는 뜻뿐이다. 누가 만들었는지는 말하지 않고 서명이 아니며 허용도 검증 수준도 아니다. 명령줄의 설치(`hbs pack install … --expect`)는 늘 기대값을 받는다.
  - **zip.** stored와 deflate 항목만 든 zip이고 아카이브 SHA-256 기대값이 필수다. 다이제스트를 먼저 견주고, 엄격히 읽고(암호, 다른 압축 방식, ZIP64, 여러 권, 겹치거나 빈틈 있는 레코드, 링크, 설치할 수 없는 이름, 나열되지 않은 파일, 선언 크기의 상한과 실제와의 차를 거부한다), 준비 폴더에 풀고, 폴더 설치의 검사를 그대로 지나 게시한 뒤 준비 폴더를 지운다. 실패하면 그때까지 만든 것을 지운다. 압축 해제는 `hbs_files`에만 있다. 허용과 개발 중은 설치한 폴더에 한다.
- **2단계의 읽기.** 허용 상태를 적는 신뢰 기록은 3단계에 `hbs_machine_store`, `hbs pack enable`과 함께 생긴다([12장](12-migration.md)). 그 전인 2단계에는 아래처럼 읽는다([ADR 0028](../adr/0028-stage-2-contract-decisions.md)).
  - 매니페스트의 어느 항목도 `run`을 선언하지 않은 팩은 허용 상태와 상관없이 나열한 파일(타입, 단위, 그룹 명령)을 카탈로그, 정적 검사, 시뮬레이션 실행에 낸다. 그 팩의 상태는 실행 기록의 머리에 실리고, 그 팩의 선언을 보이는 화면마다 함께 보인다(낱말은 `ux.md` 3절).
  - 코드가 있는 팩은 아무것도 내지 않는다. 그 팩과 이유를 든 레지스트리 문제 하나가 된다.
  - 2단계에는 설치 목록이 없다. 그래서 제품 위치의 팩은 아무것도 확인하지 않은 상태(`제품 자리(미검증)`, `ux.md` 3절)이고, 허용이 필요 없는 상태가 아니다. 그 상태와 팩의 다이제스트는 실행 기록의 머리에 실린다. 3단계는 이 상태를 프로세스 시작과 무장에 허용되지 않은 것으로 다룬다. 설치 목록이나 `hbs.exe`에 넣은 기대 id와 다이제스트로 std 팩을 확인하는 일은 3단계 안전 관문의 전제다([hbs_catalog.md](../interfaces/hbs_catalog.md) 23.3절, 꾸러미 S2-C 계획의 OD-46).
  - 이 읽기로 팩의 코드가 돌거나 장비에 바이트가 가는 일은 없다. 시뮬레이션 세션은 장비 드라이버(어댑터) 프로세스를 띄우지 않고([7장](07-engine.md), [ADR 0041](../adr/0041-host-only-code-commands-in-simulation.md) 결정 4의 읽기), 벤치의 사전 점검은 허용되지 않은 팩의 드라이버를 거부한다. 시뮬레이션 실행에서 도는 팩 프로세스는 이 PC에서 허용된 팩의 `host_only` 코드 명령뿐이다(판단 D-8, 7장). 이 읽기의 코드 있는 팩은 아무것도 내지 않으므로 그 명령도 없다.
  - [6.9절](06-script-format.md#69-흔한-실수와-메시지)의 메시지가 말하는 "쓸 수 있는 팩"은 2단계에는 이 읽기의 팩이다.

**위치.** `<설치>\packs\`(제품), `%LOCALAPPDATA%\hbstudio\packs\<id>\<version>\`(사용자), `<프로젝트>\.hbstudio\packs\<id>\`(테스트와 함께 다니고, 허용은 PC마다). 두 위치에 같은 id가 다른 내용으로 있으면 충돌로 보고한다.

- 사용자 위치에서는 프로젝트가 `hbstudio.toml`의 `[pack]`으로 고정한 팩만 고려한다. 같은 id의 판 여럿은 고정이 고르고, 고정 없이 여럿이면 문제다. 레지스트리와 그 다이제스트는 이 PC의 고정하지 않은 사용자 팩에 기대지 않는다. 고정하지 않은 사용자 팩은 레지스트리에 들지 않고 문제 줄로 보인다. 명령줄과 앱이 같다([ADR 0032](../adr/0032-stage-3-contract-decisions.md)의 H).
- 사용자 위치는 3단계에 신뢰 기록, `hbs pack enable`과 함께 온다. 2단계에는 명령줄도 편집기도 제품 위치와 프로젝트 위치만 읽는다. 사용자 위치를 이 단계에서 읽지 않았다는 것은 레지스트리 문제 하나와 실행 기록 머리의 항목 하나가 말한다. 그래서 2단계의 시험 결과와 기록은 이 PC의 사용자가 설치한 팩에 기대지 않는다. 위치를 정하는 옵션이나 환경 변수는 없다([ADR 0028](../adr/0028-stage-2-contract-decisions.md)).

**만드는 법.**

- 가장 작은 드라이버는 자기 `[sim]` 표를 가진 기술 파일이다. 제품의 `hbs-driver-std.exe`가 돌린다([14장](14-example.md)). SCPI(TCP, 시리얼), ASCII와 16진 프레임(체크섬), Modbus RTU, HID 보고서, SLCAN을 다룬다.
- 가장 작은 코드 드라이버는 `pack.toml`과 참조 어댑터 한 파일(Python, 의존성 없음)이다. 이 파일은 제품이 템플릿으로 싣는다. 실제 줄 수를 재고, 빈 폴더에서 시작해 적합성 시험을 통과하는 것이 5단계 수용 기준이다.
- 가장 작은 명령은 `commands\` 아래 `.hbt` 파일의 `group`이다.
- 코드 명령은 `command.run`과 호스트 콜백이다.
- 제품은 계산 코드 명령 팩 `calc`(`packs\calc\`, 프로그램 `hbs-cmd-calc.exe`)를 싣는다: 차, 합, 절대 차, 배율, 비, 전력, 저항, 개수의 물리량, 비트 필드, 정규식 매칭, 숫자와 정수 뽑기. 모두 `sim = "host_only"`이고 역할이 없으며 출처는 계산이다. 다른 팩과 같은 매니페스트, 같은 묶음 D, 같은 `hbs pack test`를 쓴다([ADR 0059](../adr/0059-calc-code-commands.md)).

**장비 없이 시험하기.** `hbs pack test <폴더>`가 다음을 돌린다.

- 매니페스트 검증과 핸드셰이크.
- 타입별 적합성 벡터. 드라이버의 실제 인코더와 파서를 `[sim]` 표로 만든 바이트 단위 상대에 대고 돌린다. 표준이 있는 곳(SCPI 공통 명령, Modbus 기능 코드)에는 제품이 쓴 바이트 기대값이 들어간다. 상대가 작성자 혼자 쓴 것만으로 이뤄지지 않게 한다.
- 타입 있는 오류, 기한, 취소.
- 안전 계획 저장, `device.safe`, EOF 세 경우(한가할 때, 호출이 막혀 있을 때, flash 도중).

시뮬레이터와 `[sim]` 상대는 드라이버나 호스트의 응답 파서와 인코더로 답을 만들지 않는다. 기술 파일의 템플릿 글을 타입 있는 템플릿으로 읽는 해석은 드라이버와 상대가 함께 쓴다(`hbs_bench`). 그 공유 해석의 결함은 템플릿 말뭉치, 손으로 지은 기술 파일 fixture, 실리는 템플릿의 표준 바이트 기대값이 잡는다. 바깥 팩에는 그 손 바이트가 없고, 적합성 계약이 그 한계를 이름으로 적는다([ADR 0032](../adr/0032-stage-3-contract-decisions.md)의 P). 기술 파일의 템플릿 언어(타입 있는 자리표시, 응답 해석, `[sim]`)에는 문법, 위치 규칙, 오류 말뭉치가 있다(3단계 계약 35). 정규식 엔진은 쓰지 않는다. 정규식은 계산 팩의 프로그램 `hbs_cmd_calc` 하나에만 있고(선형 시간 엔진, [ADR 0059](../adr/0059-calc-code-commands.md)), 언어의 `matches`와 템플릿은 그대로다.

검증 수준은 능력별로 올라간다. `hbs pack test`를 통과하면 "자기 시뮬레이션과 일치"다. 실장비에서 읽기 전용 탐침(`hbs probe`)을 돌리면 "이 장비에서 읽기 검증"이다. 사람이 DUT를 떼고 무장한 뒤 동작 탐침(가장 낮은 설정값, 켜기, 안전 상태, 되읽기 확인)을 돌려야 "이 장비에서 동작·안전 검증"이다. 현재 해시로 안전·EOF 벡터를 통과하지 못한 드라이버는 `observe`만 된다. 사람이 무장할 때 장비별로 풀 수 있다. 아무도 만져 보지 못한 기술 파일은 "템플릿(미검증)"으로 싣는다. 지원 드라이버로 싣는 것은 소유자가 검증한 것뿐이다.
