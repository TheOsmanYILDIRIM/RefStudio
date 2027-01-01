# Kanonik kabul sahnesi: Barok bahçede Ölüm

Amaç: final illüstrasyon değil, sanat AI'ına geometri/kompozisyon referansı. İnsanlar genç yetişkinlerdir. Önceki HTML denemelerinde kamera moduna geçince açı resetlenmiş ve export kadrajı önizlemeden farklı çıkmıştı; bu hatalar tekrar etmemeli.

## Görsel otorite
9:20 dikey telefon duvar kağıdı. Boş krem kâğıt ağırlıklı, alt-orta bölgede küçük grup, çok negatif alan, altta çok az ot, uzakta tek belirsiz balo penceresi. Final sanat hedefi minimalist grafik mürekkep, kırık barok renk kütleleri, kuru fırça, kömür/gravür grain; temiz vektör veya fotogerçekçi stil değil. Renk 60/30/10: krem ve siyah kütle, koyu barok renk ve ten, az kırmızı yanak/dudak/kart/zar vurgusu. Referans motoru bu painterly stili yeniden üretmek zorunda değil; proxy silüetleri okunaklı olmalı.

## Sahne yerleşimi ve poz
- Tam olarak 4 kadın + 1 erkek, barok giysili, bir yöne hafifçe yürüyen grup. Üç kadın bordo, koyu zümrüt, indigo-mor; sadece erkek ve birbirleriyle ilgileniyor, gülüyor. Pozları aynı yöne ilerlemeyi hissettirsin; oturmuş grup olmasın.
- Erkek lacivert-siyah altın detaylı ceket, beyaz dantel; cebinde oyun kartları, ayaklarında yere düşen zarlar. Hafifçe eğilmiş zar almaya uzanırken gülüp flört eder; diğerlerine bakar.
- Dördüncü kadın bordo, grubun fiziksel içinde ama ruhen dışında. Gövdesi/kalça yürüyüş ve gruba dönük; omuz kapalı, elleri elbiseyi tutar. Başını aniden Ölüm'e çevirir, dehşet ve donmuş yarım gülümseme, bir ayağı geri çekilmeye hazır. Gövdeyle başı aynı yöne çevirmek hatadır. Bakış hedefi Ölüm'ün başı.
- Ölüm: sağ yakın ön köşe, kadraja en yakın, çerçeveden kısmen taşan baş ve ağır omuz kütlesi; kurt/köpek/ayı arası belirsiz, uzun burun ve sarkık tek kulak, tek ölü-beyaz göz ve hafif açık ağızda soğuk beyaz dişler. Siyah silüet kütlesi. Baş çapraz içeri, dördüncü kadına doğru; kameraya bakmaz. Temas yok, yakınlık var. Diğer 4 kişi fark etmez.
- Kamera negatif alanı ve alt orta grubun kompozisyonunu korur. Görselde fazladan insan/hayvan/modern nesne, yazı veya filigran yok.

## Kabul testi
1. Tam 5 insan ve 1 yaratık; kişilerin ID'leri, bakış hedefleri ve yönleri inspect çıktısında ayırt edilebilir. Camera view, üstten ve yandan render gerçekten açılır. Yürüyüş, grup içindeki dördüncü kadının dönüşü ve yaratığın yakın ön köşeden kadrajı okunmalı.
2. Çıktı kamerası ayarlanır, başka görünüme geçilir ve geri dönülür; kamera değerleri aynı kalır. 9:20 önizleme ve 1080×2400 PNG aynı kadraj; debug görüşleri çıktı kamerasını bozmaz.
3. Parametrik dağ ekleme ayrı test varyantında (orijinal boş arka planı bozma): iki dağ ekle, yüksekliklerini yarıya indir. Sadece hedef dağ parametreleri değişmeli, kamera/karakterler korunmalı. 2D ve 3D dağ örneği ayrı test.
4. Kamera hizalı depth, mask, pose ve normal pass; ID ve görünürlük kontrolü. Sahne kayıt/yeniden açma aynı seed ve kadrajı korur.
5. Son kabul: gerçek render görüntülerini incele, gerekiyorsa düzelt ve tekrar üret. Kanıtı commit, komut ve artefakt adıyla kaydet; sadece dosya varlığı veya güzel metin yeterli değil.

Bu metin önceki sohbetin kanonik kompozisyon gereksinimlerini içerir. Önceki görsel dosyaları public depoya yüklenmedi; gerekli geometri bu tarifle yeniden oluşturulabilir.
