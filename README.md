# RefStudio
AI-driven parametric 2D and 3D reference studio

RefStudio, AI ile konuşarak oluşturulan ve insan tarafından hassas biçimde düzenlenebilen 2D/3D kompozisyon ve görsel referans motorudur. Nihai illüstrasyon değil, doğru kamera, silüet, poz ve mekânsal ilişkileri sağlayan hızlı referans üretir.

**İlk hedef: Rust terminal/CLI (v0.1).** HTML, dokunmatik editör ve Android APK ancak bu çekirdek doğrulandıktan sonra. Grafik algoritmalarını yeniden yazmak yerine Sculta ekosisteminden yararlanılır.

- [Proje amacı, mimari, tüm gereklilikler ve geliştirme sırası](PLAN.md)
- [Ajan çalışma ve doğrulama kuralları](AGENTS.md)
- [Kaynak motorlar ve sabit başlangıç revizyonları](UPSTREAM.md)
- [Barok sahne: kanonik görsel kabul senaryosu](BAROQUE.md)

Durum: gereksinimler kaydediliyor; henüz çalışır CLI, entegrasyon, render veya APK yok. Yerel VM'de GitHub DNS erişimi ve Rust araç zinciri bulunmadı (2027-01-01); sonraki uygulamada erişim sağlanırsa VM testi, aksi halde GitHub Actions ile derleme/test ve indirilebilir görsel artefakt doğrulaması yapılır. CI testi gerçek telefon testi değildir.
