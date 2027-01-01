# RefStudio — ajan talimatları

- Önce README, PLAN, UPSTREAM, BAROQUE ve güncel HEAD'i oku. Açık işi kanonik PLAN içinden sürdür; önceki sohbeti gerekli kılma. Mevcut kararları koru.
- İlk teslim yalnızca terminal/Rust çekirdeğidir; kullanıcı onayı olmadan HTML/Android geliştirmeye geçme. Genel amaçlı Blender klonu veya son resim üreticisi yapma.
- Başlangıçta upstream kaynaklarını sabit revizyonlarından incele, lisans ve gerçek API/CLI'yi doğrula. Hazır işlevleri adapte et; aynı algoritmayı yeniden yazma. Bağımlılıkları pinle, sessiz fallback yapma.
- Mümkünse yeni/geçici VM'de depoyu git clone/fetch ile güncel HEAD'e getir, cargo test ve gerçek CLI ile çalıştır. Kirli çalışma ağacını ezme; force push yok. Ağ veya Rust yoksa mevcut yetkili GitHub Actions/artefakt yolunu kullan; yapılmayan testi geçmiş gösterme.
- Görsel işte gerçek çıktıyı aç, çıktı kamerası + üstten + yandan görüntüleri incele, kusuru düzelt ve tekrar render al. Son teslimde GÖRSEL: satırında kanıtı belirt. Yalnız PNG dosyası oluşması yeterli değildir.
- Barok senaryosu regresyon testidir. Kamera durumu kaydedilmeli, düzenleme görünümü ile çıktı kamerası birbirinden bağımsız olmalı; export kadrajı önizleme ile aynı olmalı.
- AI için kısa tanınabilir varlık kimlikleri, Lua ve SVG; ayrıntılı katalog gerektiğinde repo üzerinden okunur. Komutlar atomik, doğrulanmış, geri alınabilir; dosya/ağ/OS erişimi kapalı ve kaynak sınırları olmalı.
- Yeni kod, test, fixture, bağımlılık veya workflow yalnız kapsam gerektiriyorsa ekle. Güvenlik/testleri zayıflatma. Test edilen commit, komutlar, artefaktlar ve açık engelleri kaydet. README'deki durum ancak kanıtla ilerler.
- Bu depo şu an public; sır, kişisel veri, özel dosya ve imzalama anahtarı ekleme. Varlık lisansları ve dağıtım izinleri doğrulanmadan dış asset kopyalama.
