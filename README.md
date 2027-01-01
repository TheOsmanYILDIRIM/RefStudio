# RefStudio
AI-driven parametric 2D and 3D reference studio

RefStudio, AI ile konuşarak oluşturulan ve insan tarafından hassas biçimde düzenlenebilen 2D/3D kompozisyon ve görsel referans motorudur. Nihai illüstrasyon değil, doğru kamera, silüet, poz ve mekânsal ilişkileri sağlayan hızlı referans üretir.

**İlk hedef: Rust terminal/CLI (v0.1).** HTML, dokunmatik editör ve Android APK ancak bu çekirdek doğrulandıktan sonra. Grafik algoritmalarını yeniden yazmak yerine Sculta ekosisteminden yararlanılır.

- [Proje amacı, mimari, tüm gereklilikler ve geliştirme sırası](PLAN.md)
- [Ajan çalışma ve doğrulama kuralları](AGENTS.md)
- [Kaynak motorlar ve sabit başlangıç revizyonları](UPSTREAM.md)
- [Barok sahne: kanonik görsel kabul senaryosu](BAROQUE.md)

Durum: Rust bootstrap CLI ve iki pinli motor ilk Actions derlemesinden çıktı; paket VM'de ağsız çalıştırıldı. İlk CI kadraj taşması nedeniyle başarısız; düzeltme VM'de strict PASS, yeni CI henüz doğrulanmadı. Barok ilk proxy görüntüleri incelendi. Tam v0.1, Lua, rig ve referans pass'leri henüz açık.
