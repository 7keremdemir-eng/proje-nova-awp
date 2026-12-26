# Saha: elit oyun planı

Tarih: 26 Aralık 2026. Bu belge daha önceki notların (NOTLAR, ARASTIRMA, ELESTIRI, KARARLAR, TEKNIK-KAVRAMLAR) ve yeni araştırmanın tek özetidir.

**Kanıt işaretleri.** [ölçüm] bu depodaki bir denemeyle ölçüldü. [özet] arama özetinden okundu, özgün sayfa açılmadı. [varsayım] kanıtı yok, bizim yargımız.

## 1. Kısa sonuç

- Oyunun kendisinde yapılabilecek en etkili işler yapıldı: duyan ve kuşatan botlar, kaymayan ayaklar, ışık katmanı, odaya göre ses, maç sonu geri bildirimi, dengeli takım, ilk ateşte takılmama.
- "Elit" ile aramızda kalan en büyük üç fark kodla değil parayla kapanır: **bağımsız sunucu, yabancıyla eşleşme, hile denetimi.**
- Gerçek telefon, gerçek ekran kartı ve gerçek oyuncu denemesi yapılmadı. Keyfin arttığı bu yüzden **ölçülmüş değil, beklenen** bir sonuçtur.

## 2. İnsanı oyunda tutan ne? Kanıt ve kararımız

| Bulgu | Kaynak | Oyundaki karşılığı |
|---|---|---|
| Sonucu belirsiz maç merak ve keyif doğurur; oyuncuların %69'u kıl payı kazandığı oyunu yeniden oynamayı seçti | Abuhamdeh 2014 [özet] ([PMC9363017](https://pmc.ncbi.nlm.nih.gov/articles/PMC9363017/) aktarıyor) | altın sayı, görünen denge yardımı, **yeni: Takımları dengele** |
| Beceri eşlemesi gevşetilince oyuncuların %80'inde maçı bırakma arttı, yaklaşık %90'ında geri dönüş azaldı | Activision'ın kendi yayını [özet] ([80.lv](https://80.lv/articles/activision-s-call-of-duty-experiment-shows-how-skill-difference-makes-players-quit)) | botlar oyuncuya uyar; yabancıyla eşleşme gelirse beceriyle başlar |
| Arkadaş sayısı kalıcılığı öngörür (51.104 oyuncu) | [arXiv 1702.08005](https://arxiv.org/abs/1702.08005) [özet] | linkle oda, seri, tepki sözleri |
| Sıkı arkadaş grupları en uzun oynar (Halo Reach) | [arXiv 1306.4363](https://arxiv.org/abs/1306.4363) [özet] | odada kalan galibiyet serisi |
| Öfke ve yalnız yenme isteği tilt riskini artırır (n=1007) | [PMC12412733](https://pmc.ncbi.nlm.nih.gov/articles/PMC12412733/) [özet] | sıralama cezası yok; öneri suçlamaz, tek somut adım söyler |
| İnsan kılığındaki bot sevilmez, tepki vermeyen ve siper almayan bot eleştirilir | PC Gamer, Dot Esports [özet] | botların adında "Bot" yazar; **yeni: duyar, siper alır, kuşatır** |
| Kare süresi sıçraması başarıyı düşürür, görüntü kalitesi düşürmez ama fark edilir (n=21) | NVIDIA ve WPI 2026 [özet] | **yeni: ilk ateşte derleme yok**, önce akıcılık sonra süs |
| Köşeden çıkanın üstünlüğünü en çok savunanın gecikmesi belirler (n=24) | [FDG 2024](https://web.cs.wpi.edu/~claypool/papers/peeker-fdg-24/) [özet] | kuran kişinin üstünlüğü sürüyor, bkz. bölüm 5 |
| Zorluk ile beceri dengesinin etkisi sanılandan küçük olabilir (n=309) | TEKNIK-KAVRAMLAR'daki kaynak [özet] | denge tek başına çözüm sayılmaz |

**Oyuncu yorumları** [özet, küçük ve temsili olmayan örnekler]: Krunker'da hız, akıcı hareket ve tarayıcıda açılması övülüyor; hile, zehirli oyuncu ve gecikme eleştiriliyor ([ratingfacts](https://ratingfacts.com/reviews/krunker.io)). Standoff 2'de görüntü övülüyor; hile, takılma ve ağır güncellemeler eleştiriliyor ([gamebrain](https://gamebrain.co/game/standoff-2)). CS2'de performans, isabet kaydı, eksik içerik ve hile öne çıkıyor. Ortak ders: **akıcılık ve dürüst isabet, yeni içerikten önce gelir.**

**Bilerek yapmadıklarımız.** Günlük görev, giriş serisi, süreli ödül, şans kutusu, gizli zorluk ayarı ve puan kaybettiren sıralama yok. İnsanı bağımlılıkla değil, iyi maç ve görünen gelişimle geri getirmek ilkemizdir (NOTLAR 10).

## 3. Bu turda yapılanlar ve ölçümleri

| İş | Ölçüt | Önce | Sonra | Durum |
|---|---|---|---|---|
| Botlar duyar | görmediği ateşe 1 sn içinde döner | yaklaşık %50, rastgele | %100, ortanca 0,55–0,68 sn | geçti [ölçüm] |
| İkinci bot dolanır | iki botun geliş açısı büyür | ortanca 11°, 60° üstü %12 | ortanca 39–50°, 60° üstü %30–37 | iyileşti [ölçüm] |
| 2'ye 2'de iki yönden saldırı | ölümlerin en az yarısı | %37–46 | %35–51 | **geçmedi**, belirgin fark yok [ölçüm] |
| Kolay seviye zorlaşmaz | acemi botun öldürme/ölüm oranı aynı | 0,46–0,57 | 0,42–0,53 | geçti sayılır, az düştü [ölçüm] |
| Ayak kayması | yarıya iner | hızın %42–84'ü | %0–11 | geçti [ölçüm] |
| Işık katmanı: ışık taşması, ışık demeti, haritaya özel renk tonu | rakip daha zor seçilmez | renk farkı 42,0–42,9 | 44,6–46,8; en kötü bakış da iyileşti | geçti [ölçüm] |
| Işık katmanının bedeli | güçlü PC'de 2 ms | yok | ekran kartsız makinede kare süresi +%15 | **gerçek kartta ölçülmedi**; yavaşlarsa ilk bu katman kapanır |
| Odaya göre yankı | açık alan, oda ve salon ayrışır | hepsi aynı | sönme 0,45 / 0,50 / 0,65–0,70 sn | ayrıştı [ölçüm]; kulakla dinlenmedi |
| Ses kapıdan dolaşır | duvar arkasında yön açıklığa döner | hep duvarın içinden | denenen yerlerin %93–100'ünde yol bulundu, üçte bir ile yarısında yön belirgin değişti | [ölçüm] |
| Rakip adımı duyulur | 18 m'de ortamın 9 dB üstünde | 9 dB | en düşük 9 dB | korundu [ölçüm] |
| İlk ateşte takılma | maç sürerken yeni gölgelendirici derlenmez | 2–3 derleme | 0 (dört haritada) | geçti [ölçüm] |
| Maç sonu geri bildirimi | yalnız ölçülen alışkanlığa dayanır | yok | 21 denemenin hepsi geçti, Türkçe ve İngilizce | geçti [ölçüm]; gelişimi hızlandırdığı varsayım |
| Dengeli takım | eşit sayı, en yakın güç, en az yer değişimi | elle | üç kişilik gerçek odada denendi | geçti [ölçüm] |
| İsabet onayı | misafirin gördüğü isabet kuranda sayılır | tamam | 269/269 | korundu [ölçüm] |
| En yavaş %5 kare | cihazda kaydedilir | yalnız ortalama | kare süresi ve 50 ms üstü takılma sayısı | kaydı var, gerçek cihaz verisi yok |

Yineleme: `yapim/` içinde test, hal, bomba, botolc, ayak, antrenor (.mjs), kulak, ses-olc (.cjs); `yapim/mekanik/` içinde dene, goruntu, kabul, secil.

## 4. Bütün terimler ve durumları

**Videodaki on bir terim**

| Terim | Türkçesi | Durum |
|---|---|---|
| PBR materials | ışığa gerçekçi tepki veren malzeme | var |
| Ridged fractal terrain | hesapla üretilen sıradağ | alınmadı: haritalar elle tasarlanmış dar alan |
| Procedural foliage | hesapla dağıtılan bitki | sınırlı: çalı ve ağaç elle; sık yaprak rakibi gizler |
| Particle simulation | parçacık benzetimi | var: kıvılcım, toz, kıymık, kan |
| Procedural city | hesapla kurulan şehir | alınmadı: rekabet haritası ölçülerek kurulur |
| Screen space reflections | ekrandan yansıma | alınmadı: hazır yansıma daha ucuz |
| Ocean wave spectrum | gerçekçi deniz | alınmadı: oynanan alanda deniz yok |
| Ray marched vapor | ışınla hesaplanan buhar | yerine önceden hesaplanmış patlama ve sis resimleri |
| Volumetric clouds | hacimli bulut | alınmadı: telefonda ağır, oynanışa katkısı yok |
| God rays | ışık demeti | **eklendi** |
| Anamorphic lens | yatay mercek parlaması | alınmadı: görüşü kapatır |

**Oyuna özgü terimler**

| Alan | Var | Bu turda eklendi | Alınmadı ya da bekliyor |
|---|---|---|---|
| Ağ | geçmişe göre isabet (lag compensation), uyarlanan tampon, kuran devri | | sub-tick damgası, fog of war, kuran üstünlüğü: bağımsız sunucuyla |
| Akıcılık | kalite basamakları, uzakta sade model | shader pre-warming, en yavaş kare kaydı | input-to-photon: yüksek hızlı kamera ister |
| Silah | tepme deseni, ince engeli delme, ters tuşla durma, vurulunca yavaşlama | | tepme alıştırması |
| Animasyon | fizikle düşen beden, yaylı silah | ayak kilidi, duruşlar arası yumuşak geçiş | motion matching: indirmesi ağır |
| Görüntü | pişmiş ışık, takım kenar ışığı | HDR, ışık taşması, film tonu, keskinlik | canlı köşe gölgesi: durağan hâli zaten pişmiş; hacimli sis: ağır |
| Ses | HRTF seçeneği, adımda ortamı kısma | oda yankısı, kapıdan dolaşma, kısmi engel | |
| Bot | görüş, uyarlanan seviye | duyma, haberleşme, yer puanlama, kuşatma, siper | insan verisinden öğrenen bot: veri yok |
| Topluluk | seri, tepki sözleri, karne | geri bildirim, isabet gidişi, dengeli takım | sıralama: yabancıyla eşleşme olmadan anlamsız |

## 5. Dünya yayını yol haritası

Fiyatlar arama özetlerinden okundu; sözleşmeden önce doğrulanmalı. Hiçbiri satın alınmadı.

| Alan | Ne zaman | Ne yapılır | Yaklaşık maliyet | Başarı ölçüsü |
|---|---|---|---|---|
| **Yedek yol (TURN)** | herkese açık yayından önce | bağlanamayan odalar için ara sunucu | [Cloudflare](https://developers.cloudflare.com/realtime/turn/faq/): ayda ilk 1.000 GB ücretsiz, sonra GB başına 0,05 $ | odaya girme ≥ %98, onay < 200 ms |
| **Bağımsız sunucu** | yabancılar eşleşmeden önce | oyun kuralları sunucuda çalışır; `oyun.js` ekransız çalıştığı için taşınabilir | [Edgegap](https://edgegap.com/pricing) ya da [Gameye](https://gameye.com/cost-comparison/): çekirdek saati yaklaşık 0,07 $; Edgegap'te ayrıca GB başına 0,10 $ | bölgede gecikme < 60 ms; kuran ve misafir farkı kalkar |
| **Eşleştirme ve beceri puanı** | aynı anda en az birkaç yüz oyuncu varken | TrueSkill benzeri puan, boş yere bot, bekleme uzadıkça genişleyen aralık | sunucuya dahil, ayrıca geliştirme | bekleme < 30 sn; farkı küçük maç ≥ %60 |
| **Hile ve saldırı** | eşleştirmeyle birlikte | sunucu doğrular, görünmeyen rakibin yeri yollanmaz ([Riot'un yöntemi](https://www.riotgames.com/en/news/demolishing-wallhacks-valorants-fog-war)), bildirim | sunucuya dahil | bildirilen maç < %2 |
| **Ölçüm ve deney** | ilk açık deneme | izinli, kimliksiz: ilk maç, yarıda bırakma, geri dönüş; A/B deneme | küçük ölçekte ücretsiz ya da düşük [varsayım] | telefonda ilk gün > %22, yedinci gün > %4 (2025 ortancası, [GameAnalytics özeti](https://gamedevreports.substack.com/p/gameanalytics-mobile-and-pc-game)); hedef üst çeyrek %6–7 |
| **Cihaz denemesi** | hemen | 2 iPhone, 3 Android, ekran kartlı ve kartsız PC; çökme kaydı, 20 dakikalık ısınma | arkadaş cihazlarıyla 0 | en yavaş %5 kare < 33 ms, çökme < %1 |
| **Dil, erişilebilirlik, yaş** | mağazadan önce | Türkçe ve İngilizce hazır; İspanyolca, Portekizce, Almanca sırada. Yaş anketi [IARC](https://support.google.com/googleplay/android-developer/answer/9859655?hl=en) | yaş anketi ücretsiz; çeviri dil başına birkaç yüz $ [varsayım] | metnin hepsi çevrili, renk körü ayarıyla takım seçilir |
| **Avrupa erişilebilirlik yasası** | satış ya da sohbet eklenince | oyun açıkça kapsamda değil; satın alma sayfası ve sohbet girebilir, küçük işletme muaf olabilir ([IGDA](https://igda-gasig.org/what-and-why/demystifying-eaa-gpsr/)) | hukuk danışmanlığı | danışman onayı |
| **Tanıtım ve gelir** | geri dönüş hedefi tutunca | önce oyun siteleri: [CrazyGames](https://docs.crazygames.com/requirements/intro/), [Poki](https://sdk.poki.com/deals). Reklamla oyuncu almak en son | oyuncu başına aksiyon türünde ABD iPhone 5,06 $, Android 2,60 $ ([AppsFlyer](https://www.appsflyer.com/blog/measurement-analytics/gaming-app-market-benchmarks-q3/)) | oyuncu başı gelir, maliyetin üstünde |
| **Canlı işletme** | açık yayından sonra | otomatik deneme, tek adımda eski sürüme dönüş, ad süzgeci, bildirim yanıtı | haftada birkaç saat | geri dönüş < 10 dk |

**Sunucu maliyeti örneği** [varsayım: maç başına çeyrek çekirdek, 6 kişi, ayda 720 saat]: sürekli 100 oyuncu ≈ 17 maç ≈ 4,2 çekirdek ≈ ayda 210 $, trafik hariç.

**Sıra:** cihaz denemesi → oyuncu testi → oyun sitelerinde yedek yolla açılış → geri dönüş ölçümü → sunucu ve eşleştirme → mağaza. Geri dönüş hedefi tutmadan sunucuya ve reklama para harcanmamalı.

## 6. Kalan riskler

1. Odayı kuran kişinin gecikmesi yok ve sonucu o hesaplar. Arkadaş arasında kabul edilebilir, yabancıyla edilemez. Kuran ile misafirin kazanma oranı ölçülmedi.
2. Fabrika haritası gerçek bir tesisten esinli; gelirli yayından önce izin alınmalı ya da harita çıkmalı.
3. Gizlilik sayfasında veri sorumlusunun adı ve iletişimi eksik.
4. Sesler kulakla dinlenmedi, gerçek telefonda ve ekran kartında deneme yapılmadı.
5. Botlar insan değildir. Keyif ve zorluk en az 5–10 gerçek oyuncuyla sınanmalı (YAYIN.md 6).
6. Nişancı oyununa özel geri dönüş ve reklam maliyeti verisi bulunamadı; yukarıdaki sayılar yakın türlerdendir.
