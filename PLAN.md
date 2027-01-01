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

Durum (2027-01-01): fa6e434 CI başarı, run 53175441127, artefakt 18416710036 SHA-256 81325b910dee14c39ded468a55b8972e17d0ef76eee8354c7787bfe4bb0f5f27. VM'de ZIP/binary hash ve revizyon eşleşti. Lua new/patch/emit/render yeniden çalıştı; kamera byte-identical, RootCause seedli iki dağ yarı yükseklikte görsel olarak doğrulandı. Kamera/top/right açıldı, dağlar kesildiği için örnek kadraj 13m ortho ve target z=3.2 olarak düzeltildi; VM'de iki yeni görsel açılıp kontrol edildi. Terrain mesh kenar çizgileri hâlâ görülebiliyor; proxy referans için yeterli, sanatçı render kalitesi değil. B/C kısmi; SVG, 4K ve rig/pass açık. Sonraki açık adım Clipen/SVG ve ortak kamera pass'leri. Yeni örnek kadraj CI bekliyor.
