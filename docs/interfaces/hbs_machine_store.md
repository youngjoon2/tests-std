# hbs_machine_store — PC 단위 저장 (계약 51)

## 1. 책임과 근거

신뢰 기록, 적합성 결과, 허가, 장비 잠금과 통전 기록부의 파일을 소유한다. 근거는 설계 7장 「장비 소유와 통전 기록부」, DUT-8·HB-24·HB-26·HB-27·PCK-5, N 계획 OD-32·39~43·88, ADR 0032 B·C·M, S3-C1 g, 판정 28절이다. 공개 이름에 Station을 쓰지 않는다. 계획의 StationRoot/Station/StationError는 각각 StoreRoot/MachineStore/StoreError다. G의 hbs_station과 다른 책임이다.

프로세스를 띄우거나 끝내지 않고, 생존 여부를 OS에 묻지 않는다. 네트워크·장비·환경 변수·설정을 읽지 않는다. 허가가 맞는지, 무장해도 되는지, 안전화 증거가 충분한지를 판단하지 않는다. 그 판단과 프로세스 관찰은 호스트·엔진의 몫이다. 전송 필드/코덱은 없으며 JSON 저장 모양은 이 크레이트가 가진다.

S3-N3이 저장 본문을 채웠다. `codec`는 엄격한 판별 JSON 읽기와 쓰기, `storage`는 한도 있는 읽기와 배타 read/modify/replace를 맡는 비공개 모듈이다. 공개 `read`와 `write`는 3절의 분리된 표면을 유지한다. 파일이 없는 경우만 항목 없음이며, 읽기 실패를 빈 저장으로 바꾸지 않는다.

## 2. 뿌리와 파일 자리

앱용 모듈 `read`가 `StoreRoot`와 `StoreError`도 제공한다. StoreRoot는 private PathBuf이며 Clone/Eq 값이다. `StoreRoot::new(PathBuf) -> Result<StoreRoot, StoreError>`는 절대 경로만 받으며 상대 경로는 RootNotAbsolute다. `as_path()`는 빌린 경로만 준다. 생성·탐색·정규화·링크 해석은 없다.

`read::product_root(Result<&hbs_files::AppFolders, &AppFolderError>) -> Result<StoreRoot, StoreError>`가 제품 뿌리를 짓는 유일한 곳이다. `folders.local.join("station")`, 곧 `<로컬 앱 데이터>\hbstudio\station`이다. AppFolders.local은 이미 hbstudio를 포함한다. known-folder 호출을 다시 하지 않는다. 입력 Err은 그대로 AppFolders 오류로 보존하고 다른 자리를 고르지 않는다. 제품은 `app_places(...).folders.as_ref()`를 주며 옵션·설정·환경 변수·현재 폴더로 뿌리를 바꾸지 않는다.

시험은 자기 worktree의 target 아래 뿌리를 값으로 준다. 예시 경로 `C:\EXAMPLE\local\hbstudio`는 모양 시험에만 쓰며 그곳을 읽거나 쓰지 않는다. 제품 위치에 쓰는 프로세스 시험은 없다(OD-39의 검증 수준 한계). 제품 뿌리를 사용하는 호스트 연결은 S3-N6·GATE·ON의 훑기/검토 대상이다.

`format::FORMAT_REVISION = 1`, `VERSION_MEMBER = "store_revision"`. `FileKind::ALL`은 아래 차례이고 `filename()`은 이 철자다. 파일은 뿌리 바로 아래에 있다.

| FileKind | 이름 | revision 1의 배열 멤버 |
|---|---|---|
| Trust | trust.json | admissions |
| Conformance | conformance.json | reports |
| Permits | permits.json | grants |
| Locks | locks.json | owners |
| Energize | energize.json | intentions |

## 3. 읽기 전용 경계와 공개 표면

앱이 이름 부를 수 있는 것은 `read`와 시험에서만 `fixtures`다. `read::TrustReader::open(StoreRoot) -> Result<TrustReader, StoreError>`와 `read_trust(&self) -> Result<TrustRecord, StoreError>`는 신뢰 읽기만 한다. 읽기 타입에 쓰는 타입을 반환하는 메서드, 변환, Deref, 쓰는 trait는 없다. 뿌리 값에는 경로를 얻는 것만 있고 쓰는 객체를 얻는 메서드는 없다. TrustReader를 MachineStore 참조로 바꾸거나 enable_pack을 부르는 코드는 컴파일되지 않는다.

`read`의 데이터: `TrustEntry { pack: TypeName, version: hbs_bench::Version, place: PackPlace, digest: Digest, interpreter: Option<PathBuf> }`, `TrustRecord { entries: Vec<TrustEntry> }`, `PackCandidate { pack, version, place, digest }`, `PackTrustState { candidate, state: PackState }`. 같은 id라도 판·자리·바이트가 다를 수 있으므로 FoundPack의 이름만으로 상태를 정하지 않는다. FoundPack은 아직 매니페스트 바이트뿐이고 완전한 pack digest가 없으므로 이 입력은 이미 읽은 파일의 pack_digest를 가진 PackCandidate다.

`read::pack_states(&TrustRecord, &[PackCandidate]) -> Result<Vec<PackTrustState>, StoreError>`는 후보 순서 그대로 상태를 준다. G에 열 표면은 `read::{StoreRoot, StoreError, TrustReader, TrustEntry, TrustRecord, PackCandidate, PackTrustState, product_root, pack_states}`와 시험의 `fixtures`다. `format`과 `write`는 앱의 제품 코드에 열지 않는다. 주도 세션이 보호된 machine-store-app 정책을 이 경계로 좁힌다. 이 행은 정책을 고치지 않는다.

호스트는 `write::MachineStore::open_writer(StoreRoot)`를 쓴다. 쓰는 메서드는 읽기 표면의 이름과 겹치지 않는다. 아래 전부 Result이며 StoreError, 장비 잠금 두 함수는 LockError다.

| 메서드 | 입력 → 값 |
|---|---|
| enable_pack | TrustEntry → () |
| disable_pack | &TypeName, Version, PackPlace → () |
| disable_pack_everywhere | &TypeName → Vec<TrustEntry>. 그 팩의 모든 항목(판·자리·개발 중 폴더)을 한 번의 쓰기로 지우고 지운 것을 기록의 차례로 준다. 없으면 빈 답이고 쓰지 않는다(`hbs pack disable <id>`, 꾸러미 PKX, ADR 0060) |
| read_conformance | &ConformanceKey → Option<ConformanceRead> |
| record_conformance | ConformanceResult → () |
| read_permit | &Name → Option<Permit> |
| device_locks | 없음 → Vec<DeviceLock> |
| acquire_device | DeviceKey, Owner, &[ProcessObservation] → DeviceLock |
| release_device | &DeviceLock → () |
| record_intent | ChannelKey, &Owner, IntentKind, Option<RecoveryPlan> → () |
| settle_channel | &ChannelKey, &Owner, Settled → () |
| finish_image | &ChannelKey, &Owner → () |
| survivors | 없음 → Vec<Survivor> |

`write`에는 호스트만 쓰는 읽기 함수 `read_permits(&StoreRoot) -> Result<Vec<Permit>, StoreError>`도 있다(FX-CLI2, `hbs permit list`). 허가 파일 하나를 4절의 규칙으로 읽어 파일의 차례로 준다. writer를 열지 않으므로 다른 네 파일을 검사하지 않고, 폴더·파일을 만들지 않고, 쓰기 차례를 잡지 않는다.

읽기 표면은 허가·적합성 결과 쓰기·잠금·의도·지움·생존 목록을 제공하지 않는다. 이들이 쓰는 데이터 타입도 `write`에서만 공개한다. `fixtures`의 쓰기 두 함수는 제품에 호출부가 없고 제품 명령의 허가 발급 길이 되지 않는다.

## 4. 파일 형식, 오류와 쓰기의 보장

UTF-8 JSON 객체이며 store_revision 정수 1과 파일 종류의 배열을 갖는다. 공백/키 순서는 의미가 없고 쓰기는 사람이 읽을 수 있는 들여쓰기 JSON과 마지막 LF를 쓴다. 읽기는 2 MiB/줄 64 KiB의 공통 InputClass::MachineStore 한도를 적용한다. JSON의 반복 키, 미지의 멤버/갈래, 잘못된 이름/버전/digest/절대 인터프리터 경로, 의미상 중복 키는 Format이다(꾸러미 UXR-L1 뒤 `Malformed`, 끝의 「UXR-L1」). 모르는 revision은 VersionUnknown이며 발견한 원문 값과 발췌를 보존한다. 파일이 없으면 그 파일 종류의 항목이 없다는 값이다. 읽기 오류·깨진 파일·모르는 판을 빈 파일로 바꾸거나 덮어쓰지 않는다. 기존 파일을 자동 이동/삭제/재생성하지 않는다.

`StoreError`는 AppFolders, RootNotAbsolute, Io(파일·작업·OS 코드·글), Malformed(파일·저장소의 이유 `StoreDetail`·Excerpt), Format(파일·이유·Excerpt), VersionUnknown(파일·발견한 값·Excerpt), Save(파일·공통 SaveFailure), Conflict(파일·현재 기록과 요청이 충돌한 이유 `StoreDetail`), WriteBusy(파일·이유 `StoreDetail`)다(Malformed와 `StoreDetail`은 꾸러미 UXR-L1). 알 수 없는 시스템 원인은 원문 그대로다. SaveFailure의 원인·실패 걸음·남은 임시 파일 및 cleanup 실패를 잃지 않는다.

`StoreError::message_in(hbs_schema::language::Language) -> String`이 사람이 읽는 글이다(S7-LANG4, ACC-7.5). 한국어만 내던 `Display`를 지웠다. 파일, 그다음 원인을 ` · `로 잇는다: 상대 뿌리 `Path is not absolute · {경로}`/`절대 경로가 아님 · {경로}`, 폴더 조회 없음 `No app folder lookup`/`응용 프로그램 폴더 조회를 쓸 수 없음`, 조회 실패 `App folder · {코드} · OS raw text: {글}`/`응용 프로그램 폴더 · {코드} · 운영체제 원문: {글}`, 모르는 판 `{파일} · Value unknown to this version {값}`/`{파일} · 이 버전이 모르는 값 {값}`(ux 3절의 꼴), 디스크에서 바뀜 `{파일} · Changed on disk`/`{파일} · 디스크에서 바뀜`. 경로, 시스템의 글, 저장소의 세부는 언어와 상관없이 그대로다(꾸러미 UXR-L1 뒤: 시스템의 글은 `OS raw text: ` / `운영체제 원문: ` 뒤에 그대로 서고, `Io`와 `Save`도 그렇다. 저장소의 세부(`StoreDetail`)는 고른 언어의 글이다. `Format`의 세부만 그대로다). 팩 관리자의 `허용 기록을 읽지 못함 · {이유}`와 벤치 패널의 통전 기록부 줄이 창의 언어로 이것을 부른다. 시험: `tests/contract/mod.rs`의 `store_errors_are_worded_in_the_language_asked_for`. CLI는 자기 꼴의 글(`hbs_cli`의 `machine_error_in`)을 쓴다.

S3-N3의 모든 파일 내용 쓰기는 `hbs_files::prepare_save` → `save_file` 한 구현을 부른다. 제품이 별도 temp/rename 몸을 두지 않는다. 부모 폴더 생성은 writer의 일이며 reader는 뿌리/파일을 만들지 않는다. 먼저 읽기·판·모양 검사를 끝내고, 같은 파일의 read/modify/replace 전체 동안 파일 쓰기 차례를 배타화한다. 여러 프로세스/스레드의 쓰기가 서로의 갱신을 잃지 않아야 한다. 얻지 못한 배타 쓰기 차례는 WriteBusy/Io로 즉시 보이며 유휴 폴링·sleep·묵시적 재시도는 없다. 장비 소유의 수명은 이 짧은 파일 쓰기 차례와 별개이며 7절의 호스트 생존 값으로 정한다. 크레이트가 OS 프로세스 잠금으로 장비 소유를 대신하지 않는다.

파일 배타화로 읽은 판부터 교체까지 보호한 뒤 SaveBaseline::Replace를 명시한다. 비교 실패 뒤의 대체 길로 쓰는 것이 아니다. 잠긴/읽기 전용 파일과 공통 저장 실패는 오류이며 옛 바이트를 유지한다. 여러 파일을 한 번에 원자적으로 바꾸는 보장은 없다. 통전 의도가 성공적으로 저장된 뒤에만 해당 지령을 보내는 것이 호스트의 의무다.

N3의 배타화 읽기: 파일마다 `<이름>.write-lock`(예: `trust.json.write-lock`)이라는 빈 파일을 두고 `File::try_lock`으로 짧은 쓰기 차례를 얻는다. 이 파일은 교체하거나 지우지 않아 읽기부터 데이터 파일 교체까지 같은 파일 신원을 잠근다. 경쟁자는 즉시 WriteBusy를 받고 재시도하지 않는다. 핸들을 닫으면 이 차례만 끝나며 장비 소유 기록에는 영향이 없다. `open_writer`는 다섯 파일의 기존 내용을 검사하고, 각 쓰기는 차례를 얻은 뒤 해당 파일을 다시 검사한다. 호출자가 준 항목도 같은 닫힌 문법과 의미상 중복 검사를 통과해야 저장한다. `TrustReader::open`과 `read_trust`도 각각 현재 파일을 읽고 검사하며 파일을 만들지 않는다.

## 5. 신뢰 기록과 적합성

신뢰 항목의 키는 (pack id, version, place)다. 같은 키가 둘이면 Format이고(꾸러미 UXR-L1 뒤 Malformed), enable_pack은 그 키 한 항목을 명시적으로 교체하며 disable_pack은 그 키만 지운다. pack_states는 같은 키의 기록이 없으면 NotEnabled, 있되 현재 pack_digest와 다르면 Changed, 같으면 Enabled다. `pack_digest`는 매니페스트가 나열한 파일 전체의 hbs_files::pack_digest이고 타입 한 파일의 해시나 매니페스트 해시로 대신하지 않는다. 인터프리터 경로는 기록의 팩별 명시 값이고 PATH 탐색/환경 변수로 채우지 않는다. 제품 팩의 검증은 별도 product_state이며 신뢰 기록이 Product를 만들어 내지 않는다. 5단계의 프로젝트 개발 허용 항목은 선택한 프로젝트의 실제 팩 폴더 절대 경로를 `development_folder`에 적는다. 이 선택 항목이 빠진 기존 기록은 같은 해시 규칙을 따른다. 개발 허용은 그 폴더·팩 id·판에서만 파일 변경 뒤에도 유효하다. 다른 프로젝트와 사용자 자리에서는 이 항목으로 허용되지 않는다. [손 기준](../../fixtures/s5/store/development.json)

현재 load_registry의 상태 입력은 id만 구분한다. N3/N6의 채택은 이 계약의 후보 판·자리·digest를 잃지 않아야 한다. id만 뽑아 옛 입력에 넣어 다른 바이트/판/자리까지 Enabled로 만드는 것은 금지다. 필요한 적재기 계약 변경은 S3-X의 작은 계약 변경으로 별도 기록한다.

ConformanceKey는 pack id·Version·pack_digest·driver id다. ConformanceResult는 그 key와 능력 Name별 ConformanceLevel 목록이다. 수준은 Declared(`declared`)와 SelfSimulation(`self_simulation`)뿐이다. read_conformance는 id·판·driver가 같은 기록을 찾아 없으면 None, 있으면 `ConformanceRead { saved, effective }`다. saved는 원래 기록 그대로다. 현재 pack_digest와 같으면 effective는 저장 수준, 다르면 모든 저장 능력을 Declared로 내린다. 기록에 없는 능력의 성과를 만들어 내지 않는다. 새 결과는 같은 id·판·driver의 이전 결과를 교체한다. 둘 다 `--require verified`를 만족시키지 않는다. 실장비 읽기/동작·안전 검증으로 올리는 경로가 없다.

## 6. 허가

Permit은 Name id, PermitBinding, expires_utc(i64 Unix UTC 초), without_watchdog(bool)다. 묶임은 안전 지문 digest, 벤치 Name, 프로필 Name, 장비별 PermitIdentity(device Name, IdentityState, ReportedIdentity), 선택적인 테스트 묶음 digest다(OD-32 (a)). 신원은 원문 필드/오류/없음을 그대로 가지며 이름에서 유일성을 추론하지 않는다. 만료·묶임·안전 정책의 판단은 엔진이 한다. 주석이나 안전과 무관한 변수 변경으로 허가를 무조건 죽이는 파일 바이트 digest가 아니다. 제품에는 허가 발급 함수/명령이 없다. 읽기는 이름 하나에 Option이며 없음을 허용된 허가로 바꾸지 않는다. 호스트의 나열(`write::read_permits`)은 파일의 모든 허가를 차례대로 주며 만료를 판단하지 않는다. 파일이 없으면 빈 목록이고, 읽지 못한 파일은 오류이며 빈 목록으로 바꾸지 않는다.

## 7. 장비 잠금과 생존 관찰

**판정 28절.** DeviceKey는 언제나 hbs_bench의 정규형 주소 하나다. `for_address(&Address)`는 TransportAddress::read/normal_form만 부르며 실패를 AddressProblem 그대로 준다. `for_device(&Device)`도 그 주소만 쓴다. 꾸러미 LB-N(ADR 0057) 뒤로 장비의 주소는 선택이므로 답은 `Option<Result<DeviceKey, AddressProblem>>`이다: 두 벤치 층 모두 주소를 쓰지 않은 장비는 `None`이다(키가 없고 아무도 그 장비를 열지 않는다. 다른 키로 세우지 않는다). unit(국번), 장비 이름, 드라이버 이름, 신원 단서와 보고된 신원은 키에 들지 않는다. 같은 주소 뒤의 장비들은 잠금 하나를 공유한다. 신원을 받기 전후에 키를 바꾸지 않는다. 키는 private String이며 외부에서 임의 문자열로 만들 수 없다. 지원하지 않는 주소를 다른 키로 읽는 대체 길이 없다.

Owner는 session(String 표시 이름), engine(ProcessIdentity), adapters(Vec<AdapterOwner>)다. ProcessIdentity는 rpc ProcessStamp의 pid(u32)와 created(u64)를 값으로 옮긴 것이다. created는 생성 표식의 동일성만 비교하며 UTC/단조 시계로 읽지 않는다. AdapterOwner는 process와 initialize에서 선언한 EOF 종료 한도 eof_finish_millis: Option<u64>를 보존한다. 없음은 모름이며 0으로 바꾸지 않는다.

device_locks로 관찰 대상을 읽은 호스트가 각 ProcessIdentity에 대해 ProcessObservation { process, life: Alive | Gone | Unknown { detail } }를 준다. acquire_device는 배타 쓰기 차례 안에서 현재 소유 기록을 다시 읽고 그 정확한 신원의 관찰만 적용한다. 엔진 또는 어댑터 하나라도 Alive면 `LockError::Busy { owner }`다. 모두 Gone일 때만 이전 잠금을 바꿀 수 있다. 누락/Unknown/중복·서로 모순되는 관찰은 LifeUnknown이며 owner와 관찰을 남기고 잠금을 풀지 않는다. PID만 맞고 생성 표식이 다른 관찰을 적용하지 않는다. 관찰과 쓰기 사이에 바뀐 다른 소유자의 신원을 예전 관찰로 지우지 않는다. 탐침도 같은 잠금을 받는다.

release_device는 DeviceLock에 든 정확한 키·소유자가 현재와 같을 때만 지운다. 다르면 OwnerChanged { current }다. RAII drop이나 엔진 핸들 닫힘만으로 장비 잠금을 지우지 않는다. 엔진이 죽어도 SafeOnEof 어댑터가 안전 계획을 수행하는 동안에는 잠금이 살아 있다. 파일 쓰기 오류는 LockError::Store다.

다음 시작의 고아 종료는 호스트가 rpc::end_recorded를 부른다(바로잡음: 그 "시작"은 엔진 프로세스가 뜰 때가 아니라 장비를 잠그기 전의 길(벤치 연결, 탐침, 연결 없는 안전화, 명령줄 벤치 실행)이 모두 지나는 `hbs_cli`의 `src/bench/mod.rs`의 `before_lock`이고, 그것이 `src/machine.rs`의 `OrphanRecovery::at_start`를 부른다. [ADR 0047](../adr/0047-containment-and-orphan-check-at-bench-binding.md)). 이 저장은 종료하지 않는다. EOF 한도를 넘었는지 증명할 수 없으면 즉시 끝내지 않는다. 재시작 후 호스트가 고아를 처음 관찰한 때부터 선언 한도 전부를 기다리면 그보다 이른 EOF에도 한도를 보장할 수 있다. 대기는 호스트의 주입된 시계/사다리 몫이고 저장의 sleep이 아니다. 한도를 모르는 어댑터를 0으로 간주하지 않는다. 프로세스 하나만 끝내는 한계와 중첩 Job의 관측 한계는 계약 31/G7에 남는다.

## 8. 통전 의도와 지움

ChannelKey는 벤치·장비·끝점·역할 Name과 channel String(장비가 말한 채널 이름)이다. Survivor는 channel, Owner, IntentKind(Energize 또는 ImageChange), recovery다. Energize에는 복구 계획이 필수이고 ImageChange에는 없다. 같은 (ChannelKey, IntentKind)의 항목이 중복되면 Format이다(꾸러미 UXR-L1 뒤 Malformed). record_intent는 해당 소유자의 의도를 먼저 영속 저장한다. 실패하면 호스트는 지령을 보내지 않는다(HB-24). 다른 소유자의 미해결 의도를 조용히 교체하지 않는다.

settle_channel은 호스트가 가장 좋은 수준의 Settled::Confirmed 또는 Commanded를 얻었을 때 Energize 의도만 지운다. Unknown/Failed라는 지움 수준은 없다. 정확한 소유자와 맞지 않으면 오류이고 기록을 지우지 않는다. 이미지 변경 의도는 안전 지령으로 지워지지 않는다. 성공한 해당 이미지 동작의 완료를 받은 호스트만 finish_image로 지운다. 끊긴 굽기의 기록은 남아 다음 시작에 `이미지 상태 알 수 없음`으로 보인다.

지울 종류의 해당 의도가 없으면 지움은 성공이다. 이는 통전 지령 전에 멈춘 채널도 안전화 결과를 기록할 수 있게 하며 다른 종류의 의도를 지우거나 안전을 추론하지 않는다. 같은 소유자가 같은 의도를 다시 기록하는 것도 항목 하나를 유지한다. 남아 있는 해당 의도의 소유자가 다르면 여전히 Conflict다.

survivors는 남은 모든 의도를 이름·소유자·종류 그대로 준다. 엔진이 살아 있지 않다는 이유로 항목을 빼지 않는다. Energize는 `통전 가능성 남음`이며 실제 통전의 확인이나 측정이 아니다. 다음 시작은 벤치·장비·끝점·채널·역할을 보여 주고 `안전 상태로`를 제안한다. 자동으로 완료/안전으로 바꾸지 않는다.

6단계의 읽기 표면에 `read::energize_channels(&StoreRoot) -> Result<Vec<ChannelKey>, StoreError>`를 더한다. 앱에는 저장된 Energize 의도의 채널 이름 다섯만 반환한다. 복구 계획·주소·세션 소유 정보와 변경 권한은 호스트에 있다. 기준 입력은 `fixtures/s3/store/energize.json`이다.

### 통전 의도의 복구 계획 (판정 43·45·46)

통전 의도의 `recovery_plan`에는 `lock_address`(정규형 주소), `bus_unit`(선택), `driver_name`, `expected_clues`(각 `clue_name`, `expected_text`), `profile_name`, `device_type_id`, `role_safe_position`(선택), `plan_revision`을 적는다. 같은 항목의 채널 키가 역할·벤치·장비·끝점·채널을 식별한다. `safety_actions`의 각 동작은 장비 전체 순번 `sequence_number`, 목표 `target_verb`, 시작 지연 `start_delay_millis`, 유예 `grace_millis`를 지닌다. `open_target_values`는 열기에 실제 쓴 유효값의 배열로, 각 항목은 `setting_name`과 `setting_value`다. 빈 스키마는 빈 배열을 기록한다. 복구 계획이나 열기 target 배열이 빠진 통전 의도, 복구 계획을 덧붙인 이미지 변경 의도는 Format이다. 이때 기록부를 고치지 않는다. 새 통전 의도와 계획은 한 번의 원자적 쓰기로 남긴다. 판 갱신이 실패하면 다음 통전은 거부된다. 이미지 변경 의도는 통전 계획을 지니지 않는다.

## 9. 저장 견본과 세부 모양

다음 다섯 견본은 손으로 쓴 JSON이다. 파일 종류마다 revision 1 객체 한 개다. 각 digest는 예시 값이며 private 주소/포트/시리얼/자격 증명이 아니다. JSON 배열의 차례는 보존한다. 타입명·Name·Version·Digest의 문법은 그 소유 크레이트의 것을 쓰고 따로 문법을 만들지 않는다.

같은 손 기준은 `fixtures/s3/store/`의 다섯 JSON 파일에 있다. 시험은 이 바이트를 먼저 읽고 공개 함수로 쓴 결과의 JSON 값도 이 기준과 대조한다. 코덱 출력으로 기준을 만들지 않는다.

N3의 작은 계약 변경(판정 24.5): 저장 갈래 이름은 `identity_variant`, 적합성 수준 키는 `conformance_level`이다. 계약 초안의 두 이름은 전송 전용 키와 충돌하여 핵심 gate가 거부했다. 저장 본문을 처음 채우면서 전송 코덱과 별개의 이름으로 문서와 손 기준을 함께 정정했다. 단계 골격에는 저장 바이트를 쓰는 성공 경로가 없었으므로 옛 모양을 읽는 호환 분기는 없다. 판은 1이다.

trust.json:
```json
{"store_revision":1,"admissions":[{"pack_name":"example.device","pack_version":"1.0.0","pack_place":"project","listed_digest":"sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","interpreter_path":null}]}
```

conformance.json:
```json
{"store_revision":1,"reports":[{"pack_name":"example.device","pack_version":"1.0.0","listed_digest":"sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","driver_name":"example.driver","abilities":[{"capability_name":"output","conformance_level":"self_simulation"}]}]}
```

permits.json:
```json
{"store_revision":1,"grants":[{"permit_name":"example_permit","safety_fingerprint":"sha256:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb","bench_name":"example_bench","profile_name":"example_profile","identity_snapshot":[{"device_name":"supply","identity_check":{"identity_variant":"matched"},"identity_report":{"identity_variant":"fields","pairs":[["serial","EXAMPLE0001"]]}}],"test_bundle_digest":null,"expires_utc_seconds":2000000000,"allow_without_watchdog":false}]}
```

locks.json:
```json
{"store_revision":1,"owners":[{"lock_address":"tcp:192.0.2.1:1234","owner":{"session_label":"EXAMPLE_SESSION","engine_process":{"process_number":100,"birth_marker":1000},"adapter_processes":[{"process_number":101,"birth_marker":1001,"eof_bound_millis":5000}]}}]}
```

energize.json:
```json
{"store_revision":1,"intentions":[{"bench_name":"example_bench","device_name":"supply","endpoint_name":"output","channel_name":"1","role_name":"main","intent_kind":"energize","recovery_plan":{"device_type_id":"supply@1","role_safe_position":null,"open_target_values":[{"setting_name":"bus","setting_value":"3"}],"lock_address":"tcp:192.0.2.1:1234","bus_unit":null,"driver_name":"example.supply","profile_name":"example_profile","plan_revision":1,"expected_clues":[{"clue_name":"serial","expected_text":"EXAMPLE0001"}],"safety_actions":[{"sequence_number":0,"target_verb":"off","start_delay_millis":0,"grace_millis":0}]},"owner":{"session_label":"EXAMPLE_SESSION","engine_process":{"process_number":100,"birth_marker":1000},"adapter_processes":[{"process_number":101,"birth_marker":1001,"eof_bound_millis":5000}]}}]}
```

닫힌 철자: pack_place는 product/user/project, conformance_level은 declared/self_simulation, intent_kind는 energize/image_change다. 허가의 identity_check는 identity_variant matched/not_declared/unverifiable 또는 identity_variant mismatched와 gaps 배열이다. 각 gap은 identity_variant missing/repeated/differs, clue_name(Name), expected_text이며 repeated는 reported_texts 배열, differs는 reported_text 하나를 더 갖는다. identity_report는 identity_variant no_query/absent, identity_variant unreadable와 written_text, 또는 identity_variant fields와 pairs(두 문자열의 배열 목록)다. 이로써 읽지 못한 원문과 반복된 보고 필드도 보존한다. null은 interpreter_path·test_bundle_digest·eof_bound_millis·bus_unit·role_safe_position에만 허용한다. 통전 항목의 recovery_plan과 그 open_target_values 배열은 필수다. 이미지 변경 항목에서는 recovery_plan을 생략한다. 알 수 없는 값은 오류다. 저장 키는 wire의 전송 멤버를 해석하는 것이 아니라 이 파일의 serde 구조체/변환기가 소유한다.

## 10. 보장·가정 금지·이름 붙은 한계

- Enabled는 이 PC에서 그 바이트를 허용했다는 뜻이고 팩이 안전하거나 격리됐다는 뜻이 아니다(HB-26).
- 기록부에 없는 채널이 꺼져 있다고, 잠금이 풀렸으니 안전하다고, 의도 기록이 실제 통전 확인이라고 가정하지 않는다.
- 파일을 읽지 못한 상태는 허가/성과/잠금/의도가 없다는 뜻이 아니다. 원문 발췌와 오류를 보이고 쓰지 않는다.
- **별칭 주소 한계(판정 28.3).** 한 장비가 두 주소로 닿는 경우는 두 키일 수 있다. 루프백과 이 PC의 다른 주소, 호스트 이름/IPv6의 별칭 관계를 추론하지 않는다. 3단계는 숫자 IPv4/TCP와 COM의 정규형만 지원하며 호스트 이름/IPv6는 주소 읽기에서 거부한다.
- **USB 재연결 한계(판정 28.3).** 다시 꽂은 USB 직렬 장비가 다른 COM 번호를 받으면 다른 키다. 보고된 신원이 유일하다는 선언이 없으므로 신원으로 합치지 않는다. 3단계에는 실장비가 없어 이 재연결을 검증하지 않는다. 4단계 실장비 도입 때 다시 보고, 신원 유일성 선언을 도입한다면 키 규칙의 계약 변경으로 넓힌다.
- **검증 수준 한계(OD-39).** 실제 제품 AppData 자리에 두 hbs.exe를 띄워 쓰는 시험은 하지 않는다. 주입한 뿌리의 호스트/저장 함수와 testkit 프로세스로 본다. 실장비/GUI 눈 확인은 이 계약의 자동 시험이 아니다.

## 11. 단계 표지와 시험

N3이 TrustReader::open/read_trust, pack_states, MachineStore의 3절 모든 메서드(open_writer 포함), fixtures::write_trust/write_permit의 단계 표지와 StoreError의 해당 갈래를 지웠다. fixtures의 writer도 같은 codec/저장 함수를 쓴다. 소비자 GW2·N6·GATE가 이 표면을 채택한다.

fixtures는 손으로 지은 trust_record, conformance, permit, owner, device_key, channel을 제공한다. 이들은 process/hardware를 관찰하지 않고 예시 값만 준다. writer 두 개는 target 아래의 뿌리만 시험에서 받는다. 4단계 엔진 호스트는 명시적 승인에 묶인 발급 값을 별도 쓰기 메서드로 삽입한다.

현재 시험은 다음과 같다.

- `tests/contract`: 제품 뿌리/없음/상대 경로 거부, 파일 종류·판의 손 표, 주소 정규화·다른 unit/이름/신원 단서의 같은 키, 손 fixture 쓰기와 공개 읽기. 읽기 타입의 쓰기 접근과 writer 참조 변환은 문서 시험에서 컴파일 실패한다.
- `tests/storage`: 없는 파일은 빈 값이며 폴더를 만들지 않음, 다섯 손 JSON의 읽기/쓰기, 전체 팩 바이트·판·자리의 신뢰, 적합성 원기록과 유효 수준, 모든 소유 프로세스의 정확한 관찰, 독립적인 통전/이미지 의도와 지움.
- `tests/storage/malformed`: 원문 값을 잃지 않는 미지의 판, 반복/미지 멤버와 갈래, 의미상 중복, 필수 null 멤버 누락, 입력 한도·잘못된 UTF-8와 옛 바이트 보존, 호출자가 준 잘못된 항목의 저장 거부.
- `tests/storage/concurrency`: 잡힌 파일 쓰기 차례의 즉시 거부, 16개 쓰기 스레드의 성공한 갱신 모두 보존, Windows 교체 거부의 원인/걸음/옛 바이트, 다른 프로세스의 Busy와 Drop 없는 종료 뒤의 의도/소유 기록 보존. 프로세스는 testkit의 한도 있는 감독기로만 띄운다.
- `tests/storage/properties`: 허가의 신원 상태 모든 갈래, 원문 신원 필드의 반복/글, 만료·테스트 묶음·워치독 승인 값의 속성 왕복. 시간/안전 허가를 판단하는 시험이 아니다.

저장 시험의 생존 값은 주입한 값이다. 실제 `end_recorded` 고아 종료와 포트 점유 해제, 전체 Job 종료는 OD-88의 호스트·F1·GATE 연결에서 검증하며 이 크레이트가 OS 관찰이나 종료를 대신하지 않는다.

## 12. 고정 문구

ux.md 3절에 세 행을 더했다. 장비 잠금은 `세션 X가 사용 중`, 생존 Energize 의도는 `통전 가능성 남음`이다. Job 확인은 각 값마다 `Job 안 / Job 밖`, `닫힐 때 종료 / 닫힐 때 종료 안 함`, `분리 가능 / 분리 불가`이며 모르는 항목은 `확인할 수 없음`과 원인이다. 값의 근거는 rpc::Containment의 세 Result<bool>다. 상태를 모르는 칸을 false나 성공으로 채우지 않는다. 아이콘은 이 상태를 처음 그리는 G 꾸러미의 몫이다.

## 4단계의 USB 잠금 키

`serial:usb=VID:PID:SERIAL`과 `hid:usb=VID:PID:SERIAL`에서 VID·PID는 각각 16진 네 자리이고 정규형에서 대문자다. 시리얼의 대소문자는 보존한다. `serial:location=위치`와 `hid:location=위치`는 OS가 제공한 위치를 원문 그대로 구별한다. 위치와 시리얼은 1~1,024 UTF-8 바이트이며 제어 문자를 받지 않는다. 둘 이상의 후보가 동일 선택에 해당하면 열기를 거절한다. 명시한 주소로 만든 잠금 키는 unit과 프로필 이름에 영향을 받지 않는다. 서로 다른 주소 형태가 같은 장비에 닿는 한계는 여전히 기록한다.

### 4단계 허가 발급

`MachineStore::issue_permit(Permit, now_utc)`은 현재 허가 목록을 같은 파일 잠금에서 읽고, `now_utc`(발급하는 호스트의 UTC 초)에 만료된 허가(`now_utc >= expires_utc`, 엔진의 규칙)를 지운 뒤(FR-FNB-28, 판정 96) 새 이름을 한 번만 추가한다. 이미 있는 이름은 충돌 오류이며, 기존 지문·만료·워치독 예외는 보존한다. 문서에 저장된 바이트 형식은 3단계와 같다.

### 계획을 저장하기 전의 버스 열기

정상 열기에 bus_on이 선언되면 엔진은 장비 잠금을 받은 뒤 첫 열기 요청을 보내기 전에 같은 통전 기록 파일에 장비 단위 의도를 원자적으로 남긴다. 판 1의 선택 배열 `bus_opens`가 없으면 이 종류의 의도는 없다. 주소와 unit의 쌍이 키이고 같은 키의 미확인 의도를 덮어쓰지 않는다. 항목에는 벤치·장비·드라이버, 엔진과 자식 소유자, 드라이버 팩과 타입 팩의 내용 해시, 유효 열기 요청의 해시, 신원 단서, 열기 target, 그 세션에서 연결할 역할과 안전 위치가 있다. 응답이 없으면 끝점·채널·저장된 계획을 추측하지 않는다.

정상 세션에서는 한 번의 안전 절차에서 보고된 모든 채널을 독립 읽기로 확인해야 의도를 정산한다. 미확인 연결의 정상 닫기를 생략하여 어댑터에 저장된 계획이 EOF까지 남는다. 엔진이 다시 시작하면 동일 주소·unit의 잠금을 받고 저장된 의도 전체를 다시 대조한다. 다른 소유자나 바뀐 의도는 정산할 수 없다.

개발 중 허용은 팩 이름·판·프로젝트 위치와 해당 팩 폴더의 절대 경로를 함께 열쇠로 삼는다. 정확한 폴더의 개발 중 허용을 먼저 적용하고, 그 밖에는 현재 내용의 명시 허용을 검사한다. 해제는 검사한 허용 기록 전체를 다시 대조해 그 한 건을 거둔다.

## FR 수정 FX-CLI (판정 96)

- **허가 정리(FR-FNB-28).** 발급할 때 만료된 허가를 같은 거래에서 지운다. 유효한 허가는 남는다. 시험: `storage::concurrency::issuing_a_permit_removes_the_expired_grants_and_keeps_the_valid_ones`.
- **같은 엔진의 잠금(FR-FNB-10).** `acquire_device`에서 기존 잠금의 소유 엔진이 요청하는 엔진과 같고(PID와 생성 표식) 기록한 어댑터가 하나 이상이며 모두 끝났음이 관찰되면, 그 잠금은 이 엔진이 앞 세션의 어댑터 종료를 확인하지 못해 남긴 것이므로 새 소유자로 바꾼다. 요청하는 엔진은 묻는 것으로 살아 있음이 드러나므로 그 엔진의 생존은 보지 않는다. 어댑터가 살아 있거나 생존이 불명이거나 기록한 어댑터가 없으면 지금처럼 `Busy`/`LifeUnknown`이다. 다른 엔진의 잠금은 지금과 같다. 시험: `storage::the_same_engine_takes_back_its_lock_once_the_recorded_adapters_are_gone`.

## FR 수정 FX-CLI2 (판정 96)

- **허가 나열(FR-GAP-1).** `write::read_permits(&StoreRoot)`가 허가 파일 하나만 읽어 모든 허가를 파일의 차례로 준다. writer를 열지 않으므로 다른 파일의 결함(예: 깨진 `locks.json`)이 나열을 막지 않는다. 폴더와 파일을 만들지 않고 바이트를 바꾸지 않는다. 모르는 판은 `VersionUnknown`이다. `hbs permit list`가 쓴다(`hbs_cli.md`의 FX-CLI2 절). 시험: `storage::the_permits_are_read_from_their_file_alone_and_nothing_is_written`.

## UXR-L1 · 두 언어의 글 (꾸러미 UXR-L1, ADR 0070)

- **새 갈래 `StoreError::Malformed { file, detail: StoreDetail, excerpt }`.** 저장소의 파일이 저장소가 읽지 않는 것을 지닌 때다: 깨진 JSON, 모르는 멤버와 갈래, 의미상 중복, 크기와 입력 한도, 쓰기 전 부호화의 실패, `pack_states_in_project`의 겹친 허용 키. 앞에는 `Format`이었다. `detail`은 저장소가 지은 두 언어의 글이다.
- **`StoreError::Format { detail: String }`의 뜻.** 이제 파일이나 팩이 쓴 값 그대로다(팩의 값을 저장소에 맞춰 보는 크레이트, `hbs_workspace`가 짓는다). 두 언어에서 그대로 보인다.
- **`StoreDetail`.** `LocalizedText`를 감싼 값이다: `new`, `text`, `text_in(lang)`. `Display`는 영어 글이고 앞의 `String`과 같은 바이트다. `Conflict`와 `WriteBusy`의 `detail`도 `StoreDetail`이다. JSON 해석기의 글은 그 안에서 `Parser raw text: ` / `해석기 원문: ` 뒤에 서고, 부호화 실패의 글은 `JSON could not be written · Raw text: <글>` / `JSON 글을 쓰지 못함 · 원문: <글>`이다. 표지는 모두 선언(`RawSource`)에서 읽는다(꾸러미 UXR-L3. 앞에는 글 리터럴에 쳤고 영어의 이름 없는 표지가 소문자 `raw text`였다). 신뢰 기록의 모르는 팩 자리는 `unknown pack location <글>` / `알 수 없는 팩 자리: <글>`이다(용어집 7.3절, UXR-L3. 앞에는 `unknown pack place`).
- **`message_in`.** 시스템의 글은 `OS raw text: ` / `운영체제 원문: ` 뒤에 그대로 선다: `Io`(`<파일> · OS raw text: <글>`), `Save`의 실패 걸음과 남은 임시 파일, 응용 프로그램 폴더 조회(`App folder · <코드> · OS raw text: <글>`). `Malformed`, `Conflict`, `WriteBusy`는 `<파일> · <StoreDetail의 그 언어 글>`이고 `Format`은 `<파일> · <detail>`이다. `hbs_cli`는 같은 갈래를 자기 꼴(`machine_error_in`)로 보인다.
- **시험.** `tests/storage/words.rs`: `format_errors_of_a_broken_store_file_are_said_in_each_language`, `lock_conflict_and_system_errors_are_said_in_each_language`. `tests/contract`의 `store_errors_are_worded_in_the_language_asked_for`는 새 표지를, `tests/storage`와 `tests/storage/malformed`의 깨진 파일 시험은 `Malformed`를 본다.

## 꾸러미 UXR-W3I · 허가 하나 지우기 (계약 변경 UXR-C4의 구현, ADR 0072의 묶음 I)

- **`write::revoke_permit(&StoreRoot, &Name) -> Result<Option<Vec<Permit>>, StoreError>`.** 엔진 호스트의 `permit.manage` `revoke`가 쓴다(`hbs_cli.md`의 「꾸러미 UXR-W3I」). 허가 파일 하나만 다룬다: `read_permits`처럼 writer를 열지 않으므로 다른 네 파일을 읽거나 쓰지 않고, 그 결함이 거두기를 막지 않는다.
  - 그 id의 허가 하나를 파일에서 지우고 남은 허가를 파일의 차례로 준다(`Some`). 다른 허가는 값 그대로 남는다. 만료된 허가도 거둘 수 있고, 발급(`issue_permit`)과 달리 만료된 허가를 함께 지우지 않는다.
  - 파일에 없는 id는 `Ok(None)`이다. 먼저 읽어서 찾으므로 그때는 아무것도 쓰지 않는다: 폴더, 쓰기 잠금 파일, 저장 모두 없다. 읽은 뒤 쓰기 차례를 잡기 전에 그 id가 없어졌으면 충돌 오류(`Conflict`)이고 같은 바이트로 다시 저장하지 않는다.
  - 파일을 읽지 못하거나 쓰지 못하면 그 오류다(4절). 빈 목록이나 `None`으로 바꾸지 않는다.
- **시험.** `storage::revoking_a_permit_removes_that_one_and_writes_nothing_else`: 허가 셋 가운데 만료된 가운데 것을 거두면 답과 파일이 나머지 둘을 차례대로 지니고, 다른 네 손 파일의 바이트가 그대로이며, 없는 id는 `None`이고 허가 파일의 바이트가 그대로다(저장소 폴더가 없으면 만들지 않는다).

## 꾸러미 UXR-W3O · 허용 기록의 파일별 다이제스트 (계약 변경 UXR-C4의 구현, ADR 0072의 묶음 O)

- **`TrustEntry::listed_files: Option<BTreeMap<String, Digest>>`.** 그 팩을 허용한 때의 나열 파일마다의 다이제스트다(매니페스트에 적힌 경로 → 그 파일의 `sha256:…`). 팩을 허용하는 쪽(`hbs_cli`의 `enable`·`develop`, 명령줄 `hbs pack enable`·`hbs pack dev`)이 적고, `허용 뒤 바뀜`인 팩에서 무엇이 바뀌었는지를 이것으로 말한다. 허용 상태(5절의 규칙)는 앞처럼 `digest`만 본다: 이 멤버는 상태를 바꾸지 않는다.
- **파일의 꼴.** `trust.json`의 항목에 선택 멤버 `file_digests`다. 객체이고 멤버 이름이 나열 파일의 경로, 값이 다이제스트다. 같은 경로가 둘이거나 다이제스트가 아닌 값이면 `Malformed`다. 쓰는 차례는 경로의 글 차례다.
- **판.** `store_revision`은 1 그대로다(`development_folder`와 통전 파일의 `bus_opens`가 더해진 길과 같다). 이 멤버가 없는 기록은 앞처럼 읽히고 `listed_files`가 `None`이며, 다시 쓸 때도 그 멤버가 없다. 없는 멤버를 지어내지 않는다: `None`은 무엇이 바뀌었는지 모른다는 뜻이고 "바뀐 파일 없음"이 아니다. 이 멤버를 모르는 앞 판의 프로그램은 이것이 든 기록을 모르는 멤버로 거부한다(앞의 선택 멤버와 같은 한계).
- **크기.** 나열 파일이 1024개를 넘는 팩은 이 멤버 없이 허용된다(`hbs_cli`의 `GRANTED_FILES_MAX`): 저장소의 2 MiB 한도를 파일 목록이 채우지 않게 한다.
- **손 기준.** `fixtures/s16/store/trust-files.json`(멤버가 있는 항목 하나와 없는 항목 하나).
- **시험.** `storage::a_grant_keeps_its_file_digests_and_one_without_them_stays_without`.
