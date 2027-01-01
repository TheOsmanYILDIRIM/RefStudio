# RefStudio
AI-driven parametric 2D and 3D reference studio

RefStudio, AI ile konuşarak oluşturulan ve insan tarafından hassas biçimde düzenlenebilen 2D/3D kompozisyon ve görsel referans motorudur. Nihai illüstrasyon değil, doğru kamera, silüet, poz ve mekânsal ilişkileri sağlayan hızlı referans üretir.

**İlk hedef: Rust terminal/CLI (v0.1).** HTML, dokunmatik editör ve Android APK ancak bu çekirdek doğrulandıktan sonra. Grafik algoritmalarını yeniden yazmak yerine Sculta ekosisteminden yararlanılır.

- [Proje amacı, mimari, tüm gereklilikler ve geliştirme sırası](PLAN.md)
- [Ajan çalışma ve doğrulama kuralları](AGENTS.md)
- [Kaynak motorlar ve sabit başlangıç revizyonları](UPSTREAM.md)
- [Barok sahne: kanonik görsel kabul senaryosu](BAROQUE.md)

Durum: b508db5 CI başarı; düzeltilmiş BoneDry CLI ağsız VM'de iki rig için doğrulandı. Ortak Sculta kamera matematiğine göre BoneDry animasyon örnekleme ve kısmi BODY_25/PNG/SVG poz çıktısı kodlandı, yeni CI bekliyor. Tam v0.1 açık.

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
`ref rig examples/walk.bd walk-out` ve `ref rig examples/wolf.bd wolf-out`: BoneDry native CLI ile animasyonlu GLB ve motion sheet. Bağımsız rig testi; barok sahnesiyle birleştirme, tek kare poz ve OpenPose henüz açık. .bd güvenilir kaynak girdisidir.

`ref pose walk-out/rig.glb examples/pose-camera.json 3 pose-out`: pinli BoneDry animasyonundan indeksli gerçek kare örneği; Sculta Z-up ortak kamera projeksiyonu, Clipen raster PNG/SVG ve named joint JSON. İnsan için kısmi BODY_25 (eksik yüz/el/ayak uçları confidence 0), hayvan için isimli eklem grafiği. Görünürlük yalnız kadraj içi; oklüzyon yok. Genel glTF rig ve sahne içi transform/çoklu karakter henüz desteklenmiyor.
