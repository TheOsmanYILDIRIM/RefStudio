# RefStudio — kanonik ürün planı ve açık iş

## Amaç
Kullanıcı telefondan doğal dille AI'a sahneyi tarif eder; AI kısa kod üretir veya uzun kod dosyası verir. RefStudio kodu uygular. Hazır nesneler anında güncellenir, yeni bir yapay zekâ resim render'ı gerekmez. AI aynı çekirdeği terminalde çalıştırıp görsel çıktıyı açar ve gerekirse düzeltir; kullanıcıya en son doğrulanmış kod ve görseli gönderir. Ücretsiz/yerel iş akışı, zorunlu AI API veya sunucu yok. Kullanıcı ayrıca dokunarak ince ayar yapabilir. Hedef resim kompozisyon referansı; oyun/sinema DCC'nin tüm işlevleri değil.

## Kullanıcı tarafından onaylanan kararlar
- Rust çekirdeği, önce CLI, sonra HTML/WASM ve Android. Sculta ekosistemi ile mevcut geometri, arazi, rig, 2D ve render işlevlerini tekrar yazmadan kullan.
- Parametrik varlıklar öncelikli; seed ve parametreler saklanır. GLB/glTF karmaşık rigli modeller, aktarım ve derlenmiş önbellek için desteklenir.
- AI'ların bildiği Lua 5.4 ve SVG; Sculta'nın kendi kısa dili ve diğer upstream DSL'leri de kullanılabilir. Özel uzun JSON komutlarını kullanıcıya dayatma. İç veri formatı ayrı olabilir.
- Repo kütüphanesi: tanınabilir kısa, sabit kimlikler; L0 kısa katalog, L1 parametre/ölçü, L2 tam tanım/rig/önizleme. AI ayrıntıyı yalnız gerektiğinde GitHub'dan okur.
- AI kısa kodu kopyala-yapıştır, panodan oku; büyük kodları indirilebilir .lua/.svg veya paket olarak aktar. Manuel değişiklikleri kısa özet/diff olarak AI'a geri aktar.
- Parametrik kütüphane GitHub'dan APK güncellemeden yenilenebilmeli; temel varlıklar cihazda, diğerleri isteğe bağlı indirme/cache. Rust motoru içine derlenebilen modüller tercih edilir; derlenemeyenler için doğrulanmış WASM veya repo üzerinden önceden üretilmiş veri/varlık kullan. Kontrolsüz native kod indirme yok.
- Hem 2D, hem 2.5D (3D uzayda düzlem/sprite), hem 3D. Kamera sabit 2D katmanları, dünya uzayı billboard/plane ve gerçek mesh birbirinden ayrılır.
- Çıktı kamerası her zaman saklanır. Düzenleme kamerasına/üstten görünüme geçişte reset olmaz. Kamera görünümünde gerçek çıktı oranı ve kadraj görünür; export aynı kompozisyonu kullanır.

## Mimari
Rust sahne çekirdeği: sahne grafiği, stabil nesne ID, transform, kamera, materyal, ışık, katmanlar, asset referansları, rig/poz, atomik işlem geçmişi, kayıt ve doğrulama. Motor adaptörleri [UPSTREAM.md](UPSTREAM.md). Rust CLI ve ileride WASM/Android aynı sahne sözleşmesini kullanır. İlk renderer adayı Jolteon CPU headless; GPU opsiyonel. wgpu/Bevy ancak gerçek ihtiyaç ve uyumluluk testinden sonra; yeni renderer yazmak varsayılan değil.

Sahne formatı sürümlü ve deterministik: varlık ID + kütüphane revizyonu + parametre/seed + transform + pose + kameralar + 2D/3D katmanlar + çıktı ayarları. Kütüphane sürümleri eski sahnelerin tekrar üretimini korur. Birim/metre, sağ el Y-up önerisi adaptör testlerinde kesinleştirilecek. Kamera konumu/target/roll/FOV veya ortho scale; near/far; en-boy; çıktı piksel boyutu. Çıktı çözünürlüğü interaktif viewport'tan bağımsız.

## Programlanabilir sahne
Lua API adayları (henüz uygulanmadı):
```lua
add("mnt.01","m1",-5,0,-20)
param("m1","height",2)
add("human.f01","f1",-2,0,0)
pose("f1","walk.02")
look("f1","death")
scale("mnt.*",1,.5,1)
cam(10,4,8)
ratio(9,20)
```
İşlemler: add/remove/clone/group/select, move/rotate/scale (mutlak/göreceli), param, color/material, pose/joint/look, kamera/ışık, layer, SVG import, primitive box/sphere/cone/cylinder/mesh, extrude/revolve/sweep/boolean/curve (upstream yeteneği ölçüsünde), seed, undo/redo. Lua döngü ve matematik; sandbox, süre/adım/bellek/nesne/poligon limitleri, ağ/OS/dosya erişimi yok. İşlem önizleme, yanlış komut halinde tüm transaction geri alınır; stale sahne revizyonu reddedilir. Büyük paketler güvenli açılır, path traversal ve boyut sınırı kontrol edilir.

## Kütüphane
Önerilen mantıksal kategoriler: humans, animals, terrain, vegetation, architecture, props, poses, materials, svg, templates. Örnek ID: human.f01, human.m01, wolf.01, mnt.01, mnt.02, tree.03, pose.walk02, dress.bar01. Bunlar başlangıç tasarımıdır, henüz kullanılabilir varlık değil. Model tanımı: parametre şeması/default/min/max, seed, ölçüler, koordinat, rig/joint adları, thumbnail, kaynak/lisans, içerik hash, uyumluluk sürümü. Repo manifesti + hash ile sadece eksikler/değişenler indirilir, atomik güncelleme, önceki sürüm saklanır, offline çalışma. İndirilen Lua/SVG/WASM doğrulama ve sandbox sınırlarına tabi. Parametrik dağ, bitki, kaya, gökyüzü, binalar, basit şekiller; rigli insan/hayvan için hibrit varlıklar.

## Çıktılar
- PNG/JPG, transparent PNG, Clay, silhouette, contour/Canny, wireframe, depth (linear ve tanımlı yakın/uzak değerler), normal (belgelenmiş koordinat/encoding), object ID/mask, nesne başına alfa, gölge/AO (motor destekliyorsa), SVG, GLB, sahne dosyası, kamera/iskelet verisi, ZIP.
- OpenPose uyumlu 2D iskelet görseli ve koordinatları: rig eklemleri çıktı kamerasına projekte edilir, BODY_25/COCO eşlemesi ve görünürlük açıkça belgelenir; ağır pose detection modeli zorunlu değil. İnsan ve hayvan rigleri ayrı.
- Her pass aynı kamera, kadraj ve piksel boyutuyla üretilir. PNG render ve kamera önizleme aynı projection matrix/viewport; kamera durumu render sırasında değişmez. Üstten/yandan debug çıktıları çıktı kamerasını değiştirmeden alınır.

## CLI sözleşmesi (taslak)
```sh
ref run scene.lua
ref render scene.lua -o preview.png
ref inspect scene.lua
ref views scene.lua
ref export scene.lua --pass pose,depth
ref catalog [id]
```
Headless CPU yolu, deterministik seed, stdout kısa makine okunur özet, stderr açık hata, nonzero exit, gerçek dosya. Büyük sahneler dosya; küçükler stdin veya komut; sahne snapshot/diff. AI görseli gerçekten açıp farklı açılardan bakar. Kaynak kodu GitHub'dan güncel HEAD ile VM'ye alarak test etmek öncelik; mümkün değilse CI aynı commit için derler, test eder ve görselleri artefakt olarak verir; artefaktlar ayrıca açılıp incelenir. Her turda tam kaynak taşımak yerine HEAD/revizyon doğrula ve gerekli dosyaları çek. Arka plan çalışma varsayılmaz.

## Sonraki arayüz (CLI kabulünden sonra)
Tek ekran HTML, no-scroll, büyük dokunmatik hedefler, nesne seçip parmakla taşı/döndür/ölçek, baş/gövde/bakış bağımsız, iki parmak pan/zoom, grup, hassas mod, hizalama, katman/varlık seçici, undo/redo, kamera kilidi, birden çok kayıtlı kamera, ortho/perspective, grid/thirds, gerçek output ratio preview + dışı karartma, pano oku, büyük dosya import/export, autosave ve kısa sahne özet kopyala. Adaptive resolution, event-driven draw, LOD/instancing/cache, düşük poly, gerektiğinde shadows off. Hedef orta sınıf mobilde akıcı 30–60 FPS, hazır model ekleme <1 s (ölçülmemiş hedef). APK ortak çekirdek ile; Android ARM64 native veya doğrulanmış WASM/WebView, dosya/paylaşım/pano/offline/autosave; GitHub library update, cihaz ve font/ekran testleri. APK imza ve release süreci ayrıca doğrulanır.

## Açık görev: v0.1 Terminal (başlangıç)
- [x] A. Pinli Sculta + Jolteon kaynaklarını gerçek Rust ortamında derle, upstream CLI ve kamera/render örneğini çalıştır. Lisans ve gerçek API'leri kontrol et. Yerel VM erişimi yoksa Actions ile kanıt üret; bu yol da erişilemezse engeli kaydet.
- [ ] B. Ortak scene core + adapter + deterministik camera/output; aynı sahneden gerçek PNG, top/side, kamera roundtrip testleri. CLI yardım/inspect.
- [ ] C. Lua sandbox + SVG/primitive + RootCause parametrik dağlar ve katalog; kısa patch/undo, hatada atomik rollback, seed testi.
- [ ] D. BoneDry pose + insan/hayvan proxy, rig ve OpenPose; Clipen 2D + 2.5D; gerekirse Hullyeah.
- [ ] E. [BAROQUE.md](BAROQUE.md) regresyon sahnesini kur, görseli aç, tüm açılardan değerlendir, düzeltip yeniden al. Dağ ekle/alçalt testi ve diğer nesneler/kamera değişmedi kontrolü.
- [ ] F. PNG/Depth/Normal/Mask/Pose minimum çoklu pass, sahne kaydı/geri yükleme, parametrik manifest, CLI kurulum/çalıştırma kılavuzu. CI veya VM testlerini commit ile ilişkilendir; render çıktısını gerçek görsel incelemeden kabul etme.
- [ ] G. Terminal teslim kabulü: AI tek başına sahne kurup görseli doğrulayabiliyor; kod dosyası/short patch taşınabilir. Bundan önce ekran/Android geliştirmesine geçme.

Durum (2027-01-01): f69adf7 CI başarı, run 53176950954, artefakt 18415884056 SHA-256 defc934a5562c8bf5fd56f9e42a75f33f94828211a17c4eb3e63ac38ae87b313. VM ZIP/revizyon ve dört binary hash eşleşti. Clipen window ve badge çizimi, SVG import, GLB ve front/top/iso yeniden çalıştı; altı görüntü açıldı, 2D transparan alan kontrol görüntüsünde siyah görünüyor, 3D geometriler doğru. BoneDry yürüyüş ve quadruped rig CLI adaptörü, animasyon GLB + motion sheet ve CI yapısal testleri eklendi; yeni CI/VM doğrulaması bekliyor. B/C/D kısmi; barok rig birleştirme, 2D kamera katmanı, billboard, 4K ve pass açık.

BoneDry 2ac9c5b: build başarı, run 53177569487 rig adımında relative output path nedeniyle başarısız. Artefakt 18417340515 ZIP SHA-256 8b9716fbb6c9a4ba95f851b4708e9f88f794467436c65ebffab2af329a38e679 VM'de eşleşti. Aynı binary mutlak yollarla iki rig'i üretti, walk GLB 18 node/1 skin/32 anim channel, wolf 16 node/0 skin/30 channel (rigid link animation). Her iki 8 kare motion sheet açıldı; basit proxy, barokla henüz birleştirilmedi. Yürüyüş 16 frame, trot 24 frame. Adapter input/output canonical path düzeltildi; yeni CI bekliyor. Önce bu doğrulama, sonra ortak sahne/poz/pass.

BoneDry b508db5: CI başarı, run 53178215514, artefakt 18417840341 SHA-256 5c132a19a4e6236fbb98039d59e42260f49f80cfbbe68e5722c639be0dcc6acf; VM ZIP/revizyon ve 5 binary checksum eşleşti, göreli CLI yollarıyla iki rig yeniden çalıştı. İki 8 kare motion sheet açıldı. Ortak kamera projeksiyonu ve pinli BoneDry GLB gerçek animasyon örneğinden pose PNG/SVG/JSON kodlandı; insan BODY_25 kısmi, hayvan named joint, oklüzyon yok. Yeni CI ve VM görsel testi bekliyor. Barok sahne entegrasyonu, full resolution ve depth/normal/mask açık.

Pose d71f0de: CI başarı, run 53179745093, artefakt 18416904327 SHA-256 7149399ada9858a044200ffe4f0c794fafd1fa15b8c93ebb8f4dbf9c92e9ad41; VM SHA/revizyon ve 5 binary checksum geçti. Frame 3/8, ikinci kamera ve wolf tekrar render edildi, dört görüntü açıldı. İnsan 16 joint, 12 BODY_25 confidence=1; hayvan 15 joint, oklüzyon ve eksik landmark açık. Sculta pinli rasterizer uzantısı: 1080×2400, 4096px/8.5MP limit, opaque mask/alpha/depth, ham metre verisi ve CI testleri kodlandı; yeni CI ve VM görsel doğrulaması bekliyor. Normal, object-ID, barok rig ve 2D katman açık.

1aff2e2 CI (53181179516) RefStudio test/build başarı, Sculta compile başarısız: Python triple-quoted patch JSON string escape'lerini yuttu. Rust raw string format ile düzeltildi; yeni CI bekliyor. Önceki başarılı paket d71f0de korunuyor.

512909f: CI başarı, run 53181878136, artefakt 18418548909 SHA-256 f852e98a73967639bc926be0be6b66998b4526db0f7bfc8c7d49cdf7993e08fa. VM ZIP/revizyon/5 binary doğrulandı, passes ve 1080×2400 tekrar render, üst/yan/iso ve dört pass açıldı. 540×1200 mask tam olarak finite depth ile eşleşti; depth 4.069021–8.019057 m. Barok figürler hâlâ kaba, poz/yaratık silüeti geliştirilmeli. Native flat camera-space normal ve named-part ID raster/JSON eklendi; yeni CI ve VM incelemesi bekliyor. Sonraki iş çoklu karakter rig ve barok kabulü; 2D katman/billboard açık.

cb719b4 CI başarı, run 53182797764, artefakt 18419116553 SHA-256 d1aafe47a9be44db2ce28873c4907daf3db913427a2e4ade534694b67f1b184b. VM ZIP/revizyon/5 binary doğrulandı; barok ve smoke altı pass yeniden çalıştı. Normal/ID maskesi %100 eşleşti, normal vektör uzunluğu 0.9949–1.0057, 60/63 barok parçası görünür. Altı kontrol görüntüsü açıldı. Barok figürleri hâlâ durağan ve yaratık yuvarlak. Yeni ensemble komutu, 5 insan + 1 beast gerçek BoneDry frame transform, bağımsız baş bakışı, Sculta proxy ve aynı kamera poz çıktısı kodlandı. Yeni CI/VM görsel kabulü bekliyor; skinned mesh ve oklüzyon yok, Lua bağlantısı ve 2D katman açık.

6a7a4b3 CI başarı, run 53183738848, artefakt 18419946075 SHA-256 286e4efb308e5fe53b26d8031866f61c917dc590bba62fe5c9ac66d4888bac74; VM ZIP/revizyon ve 5 binary doğrulandı. Ensemble 5 insan + 1 beast, 114 parça, render/pose ve top/right/iso açıldı. Yaratık başı fazla kesiliyor ve bazı varyantlarda f4'ü örtüyordu. Dört VM kadraj denemesi sonucu death position=[2.78,-1.1,0], yaw=170, f4 look=[1.76,-0.92,1.33]; kamera ve diğer aktörler aynen kaldı. Düzeltilmiş beauty/pose/normal/top/right/iso açıldı. Altı baş kadrajda, f4 bakışı death gerçek head noktasından 0.01m içinde, death kameraya yakın; 80214 opaque piksel mask/depth/normal/ID tam eşleşti. Fixture ve yeni CI kabul kontrolleri kaydedildi; CI bekliyor. Yaratık ve giysi hâlâ kaba proxy; tam OpenPose, oklüzyon, Lua ortak actor sahnesi, 2D katman/billboard ve sürümlü kütüphane güncellemesi açık. Sonraki öncelik Lua ile birleşik sahne (actor/pose/look + terrain) ve kamera katmanları; E tamamlandı sayılmadı.

e1647ae CI başarı, run 53184790967, artefakt 18419768548 SHA-256 cae3c6cf919c0cb74cab85a56b108e34bc7a05762726afc8195e1be67ecae441; VM ZIP/revizyon/5 binary checksum, ensemble yeniden üretimi, 80214 opaque pikselde mask/depth/normal/ID eşleşmesi ve 6 görüntü açılması doğrulandı. Görsel: barok figürler ve hayvan proxy, yüz ve etek pozları hâlâ kaba. Ortak Lua snapshot'a insan/hayvan katalog kimliği, frame, look, lean, transform ve terrain eklendi, render-scene komutu ve aynı kamera/aktörleri koruyan dağ alçaltma regresyonu yazıldı. Yeni CI ve VM doğrulaması bekleniyor. Rig dosyaları açık CLI parametresi; 2D kamera katmanı/billboard, full pose, oklüzyon ve güvenli library manifest güncelleme açık.

0c19f55 CI başarı, run 53185857039, artefakt 18419931981 SHA-256 4adeb1cb690a6a1f81ba9dd64624f847e47dff55861ef40f336a392b1fbc65f4. VM ZIP/revizyon/5 binary checksum; Lua new/patch/render-scene 3 revizyon yeniden üretildi, pose ve kamera byte-identical, beauty dağ yarı yükseklik ile değişti. Altı görünüm açıldı: dağlar dik/mesh çizgili, karakterler proxy. Yeni kamera-sabit normalized rect/ellipse RGBA layers, Clipen transparan raster ve 3D alpha compositing; 3D pass ve kamera değişmez. CI/VM bekliyor; dünya uzayı billboard, SVG kaynak katmanı, full-size pose ve katalog güncellemesi açık.

e91b5a8 CI başarı, run 53186878768, artefakt 18420538791 SHA-256 d3cd18458d54041017bee17173254633efa250c3f688ce8d0d5842e680184115; VM ZIP/revizyon ve 5 binary doğrulandı, barok new/patch/render-scene ve top/right yeniden çalıştı, 6 görsel açıldı. Katmanlarda Clipen varsayılan ince kontur kusuru görüldü; transparan stroke syntax VM testinde doğrulandı ve katman üretiminde uygulandı. Dünya uzayı opak ince sabit plane / kamera-bakan billboard, ortak depth/ID ve kamera değişimi testi yazıldı; CI/VM bekliyor. Bu kartlar henüz dokulu/alpha-cutout sprite değil. SVG kaynak katmanı, full pose, katalog manifest ve paket release açık.

8c1ce60: CI başarı, run 53187794147, artefakt 18421400770 SHA-256 78e692ad5b2467cafeea001d29f3799f66e2fa9fcbc47b19f5858bbe479d08a1; VM ZIP/revizyon/5 binary checksum, kart scene/camera patch/render/views/passes yeniden çalıştı ve 6 görüntü açıldı. Kartlar ilk kamera ve dönmüş açıda kenardan kesiliyordu; yalnız test örneği ortho height 6→8.5 değiştirildi, 4 düzeltilmiş kamera/top/right görüntüsü açıldı. Layer konturları düzeldi. Opak 2.5D kartlar çalışıyor; texture/alpha-cutout yok. Manifest/catalog SHA-256 ve rig pinleme + olumsuz testler kodlandı, CI/VM bekliyor; uzak otomatik güncelleme, SVG layer, 1080×2400 pose ve barok proxy kalitesi açık.

55d1061 CI başarı, run 53188796945, artefakt 18421691186 SHA-256 d27041020bde6011be3985f94a0bfdc3d249566a4b009b3affba8ea3f70aa0b4. VM ZIP/revizyon/5 binary checksum, library-check ve dış katalog new, pin-rigs ve doğru rig render yeniden çalıştı; tamper ve ters rig reddedildi, yanlış rig çıktı dizini oluşmadı. Altı kontrol görüntüsü açıldı; kart kadrajı düzeldi, barok anatomi proxy. Clipen gerçek 1080×2400 alpha PNG VM probu başarılı. Birleşik full-size pose/composite/pass sınırı genişletildi ve çizgi ölçeği ayarlandı; hash adresli katalog kurulum ve ikinci sürüm/rollback koruma testleri yazıldı. Yeni CI/VM bekliyor. Otomatik ağ indirme, dokulu billboard, SVG kaynak katmanı, pose oklüzyon ve nihai paket teslimi açık.

727da65 CI başarı, run 53189652934, artefakt 18422030803 SHA-256 28e74a6f5a9810492de75d177676e464873b4bd8e51bd10853d19b9144fe248a. VM ZIP/revizyon/5 binary checksum eşleşti; library-install iki kez aynı hash adresinde çalıştı, tamper reddedildi. 1080×2400 composite/pose/normal/depth tekrar üretildi, top/right ile birlikte 6 görsel açıldı. Proxy anatomi ve kısmi OpenPose devam ediyor. GitHub sabit commit + güvenilir manifest SHA-256 üzerinden iki katalog dosyasını sınırlı HTTPS/curl ile indiren library-fetch kodlandı; doğrulanmış cache hit ağsız, yanlış hash/branch reddi CI testleri eklendi. Yeni CI ve VM cache-hit doğrulaması bekliyor. Dokulu billboard, SVG kaynak katmanı, pose oklüzyon ve nihai teslim açık.

1be0ea3 CI başarı, run 53190627229, artefakt 18422500540 SHA-256 6c6e7521c8cebd9c415e92925ec27a543c00d00545c336d026b142651937852b. VM ZIP/revizyon/5 binary checksum, PATH=/nonexistent cache hit, main ve yanlış hash reddi doğrulandı. Kamera sabit gömülü SVG altkümesi, pinli Clipen Rust importer/rasterizer ve katman sırası, güvenli XML sınırları ve CI regresyonu kodlandı; yeni CI ve VM görsel testi bekliyor. Dokulu billboard, pose oklüzyon, nihai paket ve barok anatomi açık.

dc53b4f CI (53191637916) derleme aşamasında SVG testindeki Rust raw string sınırlandırıcısının hex renk ile çakışması nedeniyle durdu. Çift hash delimiter ile düzeltildi; test içeriği ve güvenlik kontrolleri korunuyor. Yeni CI/VM bekliyor. Son doğrulanmış paket 1be0ea3.
