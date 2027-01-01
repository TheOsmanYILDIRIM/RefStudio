# RefStudio
AI-driven parametric 2D and 3D reference studio

RefStudio, AI ile konuşarak oluşturulan ve insan tarafından hassas biçimde düzenlenebilen 2D/3D kompozisyon ve görsel referans motorudur. Nihai illüstrasyon değil, doğru kamera, silüet, poz ve mekânsal ilişkileri sağlayan hızlı referans üretir.

**İlk hedef: Rust terminal/CLI (v0.1).** HTML, dokunmatik editör ve Android APK ancak bu çekirdek doğrulandıktan sonra. Grafik algoritmalarını yeniden yazmak yerine Sculta ekosisteminden yararlanılır.

- [Proje amacı, mimari, tüm gereklilikler ve geliştirme sırası](PLAN.md)
- [Ajan çalışma ve doğrulama kuralları](AGENTS.md)
- [Kaynak motorlar ve sabit başlangıç revizyonları](UPSTREAM.md)
- [Barok sahne: kanonik görsel kabul senaryosu](BAROQUE.md)

Durum: 99fd8ed CI tamamen geçti; paket SHA-256 doğrulandı ve kamera/top/right çıktıları açıldı. Lua 5.4 sahne snapshot/patch prototipi yeni CI'da test edilecek. Tam v0.1 henüz açık.

### Parametrik CLI (ilk taslak)
```sh
ref catalog
ref new examples/mountains.lua scene.json
ref patch scene.json 1 examples/lower.lua lower.json
ref emit lower.json lower.sculta camera.json
ref render lower.sculta camera.json lower.png
```
Z-up metre. JSON iç snapshot; kullanıcı kısa Lua yazar. Yeni snapshot oluşturulur, eskisi korunur (geri alma = önceki dosya). Katalog varsayılan gömülü, REFSTUDIO_LIBRARY ile yerel doğrulanmış katalog dizini seçilebilir. Dağlar şimdilik basit Sculta proxy; RootCause, SVG, rig, pass, 4K ve uzak kütüphane güncellemesi sonraki adımlar. Lua sandbox kaynak sınırları uygulanır; yalnız metin kabul edilir.
