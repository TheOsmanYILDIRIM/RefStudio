# RefStudio
AI-driven parametric 2D and 3D reference studio

RefStudio, AI ile konuşarak oluşturulan ve insan tarafından hassas biçimde düzenlenebilen 2D/3D kompozisyon ve görsel referans motorudur. Nihai illüstrasyon değil, doğru kamera, silüet, poz ve mekânsal ilişkileri sağlayan hızlı referans üretir.

**İlk hedef: Rust terminal/CLI (v0.1).** HTML, dokunmatik editör ve Android APK ancak bu çekirdek doğrulandıktan sonra. Grafik algoritmalarını yeniden yazmak yerine Sculta ekosisteminden yararlanılır.

- [Proje amacı, mimari, tüm gereklilikler ve geliştirme sırası](PLAN.md)
- [Ajan çalışma ve doğrulama kuralları](AGENTS.md)
- [Kaynak motorlar ve sabit başlangıç revizyonları](UPSTREAM.md)
- [Barok sahne: kanonik görsel kabul senaryosu](BAROQUE.md)

Durum: 1be0ea3 CI GitHub katalog indirme ve ağsız VM cache hit doğrulaması başarılı. Kamera sabit SVG katmanı pinli Clipen crate'leriyle kodlandı; CI bekliyor. Tam v0.1 açık.

### Parametrik CLI (ilk taslak)
```sh
ref catalog
ref new examples/mountains.lua scene.json
ref patch scene.json 1 examples/lower.lua lower.json
ref emit lower.json lower.sculta camera.json
ref render lower.sculta camera.json lower.png
```
Z-up metre. JSON iç snapshot; kullanıcı kısa Lua yazar. Yeni snapshot oluşturulur, eskisi korunur (geri alma = önceki dosya). Katalog varsayılan gömülü, REFSTUDIO_LIBRARY ile yerel doğrulanmış katalog dizini seçilebilir. mnt.01/02 basit Sculta proxy; mnt.ridge01 RootCause erozyonlu parametrik dağ (CI ve VM doğrulandı). seed(id, sayı) ile varyasyon, param/scale ile boyut. SVG, rig, pass, 4K ve uzak kütüphane güncellemesi sonraki adımlar. Lua sandbox kaynak sınırları uygulanır; yalnız metin kabul edilir.

RootCause örneği: `ref new examples/ridges.lua ridges.json`, ardından `ref emit ridges.json ridges.sculta camera.json` ve `ref render ridges.sculta camera.json ridges.png`. Oluşan OBJ'ler yalnız türetilmiş önbellektir; kaynak snapshot seed ve parametrelerdir. OBJ'ler .sculta dosyasının yanında taşınır.

### Vektör çizim (CI ve VM doğrulandı)
`ref draw examples/window.clipen window-out` veya `ref draw examples/badge.svg badge-out`: SVG, PNG, audit ve Sculta profil dosyası. `ref export badge-out/profile.sculta badge.glb` ile kapalı 2D şekiller 3D extrude edilir. Bu aşama bağımsız vektör çıktısı ve geometrik köprü; kamera sabit 2D katman ve 3D billboard henüz uygulanmadı. Native .clipen/.svg kaynaklarını sadece güvenilir girdiden çalıştır; Lua sandbox'ından farklıdır.

### Rig prototipi (CI ve VM doğrulandı)
`ref rig examples/walk.bd walk-out` ve `ref rig examples/wolf.bd wolf-out`: BoneDry native CLI ile animasyonlu GLB ve motion sheet. Bağımsız rig testi; tek kare poz ve barok birleştirme aşağıda. .bd güvenilir kaynak girdisidir.

`ref pose walk-out/rig.glb examples/pose-camera.json 3 pose-out`: pinli BoneDry animasyonundan indeksli gerçek kare örneği; Sculta Z-up ortak kamera projeksiyonu, Clipen raster PNG/SVG ve named joint JSON. İnsan için kısmi BODY_25 (eksik yüz/el/ayak uçları confidence 0), hayvan için isimli eklem grafiği. Görünürlük yalnız kadraj içi; oklüzyon yok. Genel glTF rig desteklenmiyor; pinli rig için sahne içi transform/çoklu karakter aşağıda.

### Kamera referans pass'leri (CI ve VM doğrulandı)
`ref passes examples/baroque.sculta examples/baroque-camera.json passes-out` aynı kamera ve Sculta rasterizer ile beauty, RGBA alpha, opaque silhouette mask, depth PNG ve ham depth.f32le (metre, row-major, NaN background) + depth.json üretir. Yeni normal.png görünür yüzün kamera uzayında düz geometrik normalini RGB olarak kodlar (+X sağ, +Y yukarı, +Z kameraya; 0.5*n+0.5); object-id.png ve object-id.json Sculta yerleşimli parça isimleri/RGB eşlemesini verir. Bu iki pass CI ve ağsız VM'de doğrulandı; smooth shading normal, semantik karakter grupları ve şeffaf yüzey depth henüz yok. `ref render examples/baroque.sculta examples/baroque-camera-full.json full.png` 1080×2400 gerçek render. Upstream değişikliği pinli kaynağa script ile uygulanır; 4096 piksel kenar, 8.5M piksel toplam sınırı. Birleşik tam çözünürlüklü render/pose/katman 4096 kenar ve 8.5M piksel bütçesiyle 1080×2400 CI/VM doğrulandı.

### Çoklu poz sahnesi (CI ve VM doğrulandı; fixture düzeltmesi CI bekliyor)
`ref ensemble examples/baroque-ensemble.json walk-out/rig.glb wolf-out/rig.glb examples/baroque-camera.json ensemble-out`: gerçek BoneDry frame'leri, actor transform, bağımsız baş bakışı, Sculta giyimli proxy geometri, Clipen poz PNG/JSON ve aynı kamera render. Skinning yerine eklem tabanlı parametrik silüetler kullanılır. Görünürlük henüz kadraj bazlı; yüz/eller ve giysi simülasyonu yok. Bu JSON dahili fixture, yeni ortak Lua sahne komutu aşağıda.

### Birleşik Lua sahnesi (CI ve VM doğrulandı)
```sh
ref new examples/baroque.lua scene.json
ref patch scene.json 1 examples/baroque-mountains.lua mountains.json
ref patch mountains.json 2 examples/lower.lua low.json
ref render-scene low.json walk-out/rig.glb wolf-out/rig.glb low-out
ref passes low-out/scene.sculta low-out/camera.json low-passes
```
`add("human.f01","f1",x,y,z)`, `pose("f1",3)`, `look("f1",x,y,z)`, `lean("f1",0.3)`; move/yaw/color/uniform scale aynı kayıt üzerinde. Rig kaynakları henüz açıkça CLI'ya verilir, snapshot'a gömülmez. Actor ID alfanümerik, bakış dünya koordinatı, frame insan 0–15/hayvan 0–23; 16 aktör sınırı. `ratio(1080,2400)` ile aynı snapshot'tan tam çözünürlüklü pose, beauty ve composite üretimi CI ve VM doğrulandı. Kamera sabit katman ve opak billboard aşağıda.

### Kamera sabit 2D katman (CI ve VM doğrulandı)
`ref patch scene.json 1 examples/baroque-layers.lua layered.json`, ardından render-scene. `layer(id, "rect"|"ellipse", x,y,w,h,r,g,b,a,order)` normalleştirilmiş 0–1 üst-sol koordinatları ve RGBA, negatif sıra 3D arkasında, sıfır veya pozitif önde. `unlayer(id)` kaldırır. Clipen transparan raster, ayrı 3D alpha ve PNG composite kullanılır. `beauty.png` ve teknik 3D pass'ler değişmez; `composite.png` katmanlı sonuçtur. Negatif katman varsa boş alan transparan kalır; opak zemin için tam ekran rect kullan. Yalnız kamera-sabit rect/ellipse; SVG kaynak katmanı ve dünya uzayı billboard henüz açık. Katman raster bütçesi kamera ile ortak; 1080×2400 testi CI ve VM doğrulandı.

### Dünya uzayı 2.5D kartlar (CI ve VM doğrulandı)
`add("plane.01","panel",x,y,z)` sabit dikey düzlem, `add("billboard.01","card",x,y,z)` kayıtlı ortografik kameraya bakan kart. Alt kenar merkezi konum, scale X genişlik/Y kalınlık/Z yükseklik, yaw düzlemde dünya Z dönüşü veya billboard için ekran içi roll. Kapalı ince opak geometri; depth, mask, normal ve ID gerçek rasterizer'dan gelir. Debug görüşleri kartı yeniden yönlendirmez. Henüz SVG/PNG dokulu veya alfa kesimli sprite değil. Örnek `examples/cards.lua`, kamera değişimi `examples/cards-camera.lua`.

### Sürüm pinleme (CI ve VM doğrulandı)
Dış kütüphane seçimi artık güvenilir kaynaktan alınan manifest SHA-256 gerektirir: `ref library-check LIB_DIR EXPECTED_SHA256`. `REFSTUDIO_LIBRARY=LIB_DIR REFSTUDIO_LIBRARY_SHA256=EXPECTED_SHA256 ref new script.lua scene.json`. Manifest katalog byte hash'i ve revision doğrular, Lua çalıştırmaz; yeni sahne katalog hash'ini saklar ve farklı katalogla patch reddedilir. Eski snapshot yalnız tüm mevcut asset tanımları eşleşirse yeni hash'e taşınır. Eski sürüm katalog dizinini sakla. Manifest hash'i aynı güvensiz kaynaktan alınırsa imza yerine geçmez; güvenilir GitHub commit/release üzerinden doğrula. Yeni `ref library-install DOWNLOADED_DIR EXPECTED_SHA256 CACHE_DIR` güvenilir GitHub revizyonundan ayrı olarak alınan manifest hash'i ile katalog çiftini doğrular ve hash adresli yeni dizine kurar; önceki sürümü korur. Kurulum CI ve VM doğrulandı. İndirme ayrı işlem; terminal VM ağ gerektirmez.
`ref pin-rigs scene.json 1 walk-out/rig.glb wolf-out/rig.glb pinned.json` yeni revision üretir; render-scene iki dosyanın SHA-256 değerini kontrol eder. Pinlenmemiş eski sahneler çalışmaya devam eder. Rig yolları güvenilir yerel girdidir; hash kimlik doğrulama değil byte bütünlüğü sağlar.

### İsteğe bağlı GitHub katalog indirme (CI ve ağsız cache doğrulandı)
`ref library-fetch 727da6508219091b7bff2ca4e41b28673e57577c e8f4fc7b906193accf033092cdb5d32575cd70689383fca772fc766bc7b2f1cc CACHE_DIR` sabit RefStudio GitHub commit'inden sadece manifest.json ve catalog.json indirir. Güvenilir manifest hash'i dışarıdan verilmelidir; main/branch, keyfi URL ve doğrulanmamış güncelleme kabul edilmez. Cache miss için curl ve HTTPS bağlantısı gerekir; doğrulanmış cache hit tamamen ağsızdır. Yeni sürüm için yeni commit ve hash gir, eski cache korunur. Render sırasında otomatik ağ erişimi yok; ağsız VM'de connector ile alınan dosyalar için library-install kullanılabilir. Bu mekanizma yalnız katalog verisi içindir, çalıştırılabilir kod indirmez.

### SVG kaynak katmanı (ilk CI derleme hatası düzeltildi; tekrar test bekliyor)
`svg_layer(id, svg_metin, x,y,w,h,order)` Lua içinde gömülü SVG; kamera sabit normalleştirilmiş dikdörtgene oran korunarak render edilir. Örnek examples/baroque-svg.lua. Katman sırası rect/ellipse ile ortak. Yalnız self-contained sınırlı SVG altkümesi: viewBox, path (mutlak komutlar ve ayrık sayılar), rect/circle/ellipse/line/polyline/polygon ve basit renk/opacity. Dış URL, script, entity, transform, CSS, text, image, use ve gradient reddedilir. Dosya/ağ erişimi yok, en fazla 8 SVG katmanı, her biri 16 KB/64 element. Dokulu dünya billboard henüz açık.
