# Saha: CS2 düzeyine götürecek teknik kavramlar

Tarih: 26 Aralık 2026. Bu belge uygulamadan önceki araştırmadır; “yok” yazan kavramların çoğu sonradan eklendi. Güncel durum ve ölçümler: ELIT-PLAN.md.

**Kaynak düzeyi.** [dosya] CS2'nin oyun dosyalarından ya da Saha'nın kodundan doğrudan okundu veya çalıştırılarak ölçüldü. [özet] yalnız arama özetinden okundu: Valve, Riot ve üniversite sayfaları bu ortamdan açılamadı. [bizim] kendi yargımız, sınanmadı.

## Sonuç

1. **Silah kuralları zaten CS2 modeline yakın.** En büyük açık orada değil.
2. **En büyük açıklar:** görüntüde son işlem katmanının hiç olmaması, botların duymaması ve birlikte davranmaması, sesin odaya ve duvara göre yeterince değişmemesi.
3. **CS2'nin içeriğine ve sunucularına yetişilemez.** Hedef, tarayıcıda linkle açılan bir oyunun vuruş, akıcılık ve okunurlukta ona yaklaşmasıdır. [bizim]

## Saha ile CS2, aynı birimde

| Ölçü | CS2 | Saha | Yorum |
|---|---|---|---|
| Kafa çarpanı, tüfek | 4 | 4 | eşit [dosya] |
| Keskin nişancı tüfeği hasarı | 115 | 112 | bilinçli, zırh hasarın içinde [dosya] |
| Dururken saçılma, tüfek | 0,37° | belden 0,95°, nişanda 0,08° | Saha'da nişan alma var, birebir kıyaslanmaz [dosya] |
| Hareketin eklediği saçılma, tüfek | 10,0° | belden 2,3°, nişanda 0,4° | CS2 koşarak ateşi çok daha sert cezalandırır [dosya] |
| Hareketin eklediği saçılma, hafif makineli | 1,7° (MP9) | belden 1,2° | yakın [dosya] |
| İsabet eşiği | azami hızın %34'ü [özet] | aynı | yakın |
| Koşudan isabete dönüş | ölçemedik | tuşu bırakınca 117 ms, ters tuşla 42 ms | ters tuşla durma becerisi Saha'da çalışıyor [dosya] |
| Sunucu adımı | 64 Hz + ara adım [özet] | 60 Hz | yakın [dosya] |

CS2 değerleri dosyada birimsizdir; radyan sayıldı [bizim]. Kaynak: [weapons.vdata](https://raw.githubusercontent.com/SteamDatabase/GameTracking-CS2/master/game/csgo/pak01_dir/scripts/weapons.vdata).

## Saha'da zaten olanlar

Tepme deseni, ince engeli delme, ters tuşla durma, vurulunca yavaşlama, geçmiş konuma göre isabet denetimi, ham fare girişi, fizikle düşen beden (Verlet ragdoll), malzemeye göre kıvılcım, kıymık ve toz, mermi izi, fırlayan kovan, yaylı silah hareketi, uzakta sade model (LOD), pişmiş ışık haritası, isteğe bağlı HRTF. Bunlar yeniden yapılacak iş değil, ancak iyileştirilecek iştir.

## Kavramlar

"Etki" ve "zorluk" sütunları bizim yargımızdır.

### 1. Ağ ve adalet

| Kavram | Ne işe yarar | Saha'da | Etki / zorluk |
|---|---|---|---|
| Sub-tick timestamping | Atışın iki adım arasındaki gerçek anı yollanır. CS2'nin temelidir [özet] | yok | orta / orta |
| Peeker's advantage budget | Köşeden çıkanın kazandığı süre. Riot 40–70 ms diyor, aktaran kaynaklar çelişiyor [özet] | ölçülmüyor | yüksek / düşük (önce ölçüm) |
| Adaptive jitter buffer | Tampon ağın durumuna göre uzar kısalır | iyi ağda 46 ms gösterim gecikmesi ölçüldü | orta / orta |
| Host advantage compensation | Odayı kuranın gecikmesi sıfırdır; bu üstünlük azaltılır | yok | orta / orta |
| Fog of war (interest management) | Duvar arkasındaki rakibin yeri yollanmaz; duvar hilesi işe yaramaz [özet] | yok, herkesin yeri herkese gider | arkadaş grubunda düşük / yüksek |

24 kişilik bir çalışmada köşeden çıkanın üstünlüğünü en çok **savunanın** gecikmesi belirledi [özet, [FDG 2024](https://dl.acm.org/doi/fullHtml/10.1145/3649921.3650002)].

### 2. Gecikme ve akıcılık

| Kavram | Ne işe yarar | Saha'da | Etki / zorluk |
|---|---|---|---|
| Input-to-photon latency | Tıklamadan görüntüye geçen süre. Bir CS:GO çalışmasında yerel gecikme, ağ gecikmesinin yaklaşık iki katı etkili [özet, [Liu ve Claypool](https://web.cs.wpi.edu/~claypool/papers/csgo-net-local-21/paper.pdf)] | ölçülmedi | yüksek / düşük (önce ölçüm) |
| Frame pacing, %95 kare tabanı | 33 kişilik çalışmada ortalama kare hızı kötü, en yavaş %5 iyi bir gösterge çıktı [özet, [CHI 2023](https://web.cs.wpi.edu/~claypool/papers/frame-variation-chi-23/)] | yalnız ortalama izleniyor | yüksek / düşük |
| Shader pre-warming (`compileAsync`) | İlk ateşte ve ilk bombadaki takılmayı önler | bu çağrı kullanılmıyor | orta / düşük |
| Late input sampling (`pointerrawupdate`) | Fare, çizimden hemen önce okunur | yok; kazancı bilinmiyor | belirsiz / düşük |

Bir çalışma 60 kare/sn üstünde başarının belirgin artmadığını, oyuncuların farkı yine de sevdiğini buldu [özet, [FPS 500](https://web.cs.wpi.edu/~claypool/papers/fps-500-25/paper.pdf)]. Önce takılma ve gecikme, sonra yüksek kare hızı.

### 3. Vuruş hissi

| Kavram | Ne işe yarar | Saha'da | Etki / zorluk |
|---|---|---|---|
| Multisensory synchrony | Ses, işaret ve sarsılma aynı karede | var | koru |
| Juiciness curve | Efektin hiç olmaması da aşırısı da deneyimi bozar [özet, [Lin ve ark.](https://arxiv.org/abs/2208.06155)] | sınır yazılı değil | orta / düşük |
| Trauma-based camera shake | Sarsıntı birikir, karesiyle artar, hızla söner | sade sarsıntı var | orta / düşük |
| First-shot accuracy, spray transfer | İlk mermi ödüllendirilir, desen rakipten rakibe taşınır | desen var, öğreten alıştırma yok | orta / düşük |

### 4. Animasyon

| Kavram | Ne işe yarar | Saha'da | Etki / zorluk |
|---|---|---|---|
| Inertialization | Hareketler arası geçiş tek adımda yumuşar; Gears of War'da kullanıldı [özet, [GDC](https://gdcvault.com/play/1025165/Inertialization-High-Performance-Animation-Transitions)] | yok | yüksek / orta |
| Foot locking (IK) | Basan ayak yere kilitlenir. Derbi'de topla koşuda kaymayı 0,72'den 0,31'e indirdi [dosya] | yok | yüksek / düşük, yöntem hazır |
| Additive hit reaction | Vurulan bölge sarsılır, koşu sürer | basit hâli var | orta / düşük |
| Motion matching | Büyük hareket kaydından en uygun kare seçilir | yok | **alma**: kayıt ve indirme boyutu ağır |

### 5. Görüntü

| Kavram | Ne işe yarar | Saha'da | Etki / zorluk |
|---|---|---|---|
| Ambient occlusion (GTAO) | Köşe ve temas gölgesi; CS2'de de ekran alanı gölgesi açık [dosya] | yalnız pişmiş ışıkta | yüksek / orta |
| Bloom, filmic color grading (3D LUT) | Işık taşması ve film tonu | ton eşleme var, gerisi yok | yüksek / orta |
| Crepuscular rays (god rays) | Pencereden ışık demeti | yok | yüksek / orta; pişmiş hâli ucuz |
| Planar / screen-space reflections | Parlak zeminde canlı yansıma | açılışta çizilen sabit yansıma var | orta / yüksek |
| Volumetric smoke (voxel flood fill) | Sis odaya dolar, mermi ve bombayla açılır [özet] | düz bulut resimleri | orta / yüksek |
| Gameplay clarity | Güçlü bilgisayar üstünlük sağlamaz, rakip hep okunur [özet, [Riot](https://www.riotgames.com/en/news/valorant-shaders-and-gameplay-clarity)] | takım rengi ve kenar ışığı var | koru |

Kullandığımız three.js r180 bu efektlerin WebGL örneklerini içeriyor [dosya]. Telefonda süre verisi bulamadık. WebGPU iOS 26'da geldi, ilk sürümlerinde ciddi bir hata bildirildi [özet]; motoru değiştirmek için erken.

### 6. Ses

| Kavram | Ne işe yarar | Saha'da | Etki / zorluk |
|---|---|---|---|
| Portal-based propagation | Ses duvardan değil kapıdan dolaşıp gelir | duvar var ya da yok | yüksek / orta |
| Partial occlusion | CS2 birden çok ışınla kısmi engel hesaplar [dosya] | tek ışın, iki durum | orta / düşük |
| Reverb zones | Her odanın yankısı farklı | tek yankı | yüksek / düşük |
| Audio ducking (HDR audio) | Önemli ses gelince ötekiler kısılır | ayak sesi için var | orta / düşük |

22 kişilik bir çalışmada kişiye özel HRTF yön bulmayı belirgin iyileştirdi [özet, [I3DA 2021](https://research.tudelft.nl/en/publications/evaluation-of-individualized-hrtfs-in-a-3d-shooter-game)]. Tarayıcıda kişiye özel HRTF yok; genel olanı seçenek olarak kalmalı.

### 7. Botlar

| Kavram | Ne işe yarar | Saha'da | Etki / zorluk |
|---|---|---|---|
| Sensory model | Bot yalnız gördüğünü ve duyduğunu bilir | görür, **duymaz** | yüksek / düşük |
| Squad tactics (suppress and flank) | Biri ateşle tutar, öteki dolanır; F.E.A.R. düşmanlarının ünü buradan gelir [özet, [GDC 2006](https://gdcvault.com/play/1013394/Three-States-and-a-Plan)] | yok, herkes tek başına | yüksek / orta |
| Utility AI, position scoring | Yerler puanlanır, en iyisi seçilir; Killzone ağırlıklı toplam kullandı [özet] | gördüğü en yakın rakibi hedefler, görmezken yeri puanlamadan dolaşır | yüksek / orta |
| Human-like aim model | Hızlı atılım, küçük düzeltme, hıza bağlı hata | sabit dönüş hızı ve rastgele sapma | orta / orta |

### 8. Harita, beceri ve öğrenme

| Kavram | Ne işe yarar | Saha'da | Etki / zorluk |
|---|---|---|---|
| Choke-point timing | İki takım dar geçide ne zaman varır | alan ve ölüm yerleri ölçüldü, varış süresi yazılı değil | orta / düşük |
| Telemetry heatmaps | Gerçek maçta ölüm ve bakış yerleri | yalnız bot maçları | orta / orta; veri cihazda kalmalı |
| Bayesian skill rating (TrueSkill 2) | Az maçla güç tahmini; Halo 5'te sonucu %68 doğru bildi [özet] | yok | düşük; 6 kişilik odada takım dengelemeye yarar |
| Area cursor, bullet magnetism | Dokunmatikte ölçülmüş yardım yöntemleri [özet] | yavaşlatma ve izleme var | orta / düşük, herkese açık yazılmalı |

Denge konusunda uyarı: 309 kişilik önceden kayıtlı bir çalışma, zorluk ile beceri dengesinin bağlanmaya etkisinin sanılandan az olabileceğini buldu [özet].

## Uygulama sırası ve kabul ölçütleri

| Paket | İçerik | Kabul ölçütü |
|---|---|---|
| **0. Ölçüm** | en yavaş %5 kare, girişten görüntüye süre, köşeden çıkma üstünlüğü | üçü de tek komutla ölçülür; sonraki paketler bununla kıyaslanır |
| **1. Yaşayan rakip** | botların duyması, tutma ve dolanma, yer puanlama, ayak kilidi, yumuşak geçiş | bot, görmediği ateşe 1 sn içinde döner; 2'ye 2 maçların en az yarısında iki ayrı yönden gelirler; ayak kayması yarıya iner; Kolay seviye zorlaşmaz |
| **2. Işık ve hava** | köşe gölgesi, ışık taşması, renk tonu, ışık demeti; önce Fabrika | rakibin seçilme oranı düşmez; telefonda ek kare süresi %5'i, güçlü PC'de 2 ms'yi aşmaz, aşan efekt kapanır |
| **3. Kulakla oynamak** | oda yankıları, kapıdan dolaşan ses, kısmi engel | kayıttan dinleyen kişi odayı 10'da en az 8 bilir; ayak sesi 18 m'de ortamın 9 dB üstünde kalır |
| **4. Bağlantı adaleti** | atış anı damgası, uyarlanan tampon, kuran üstünlüğü | aynı ayarlı botlarla kuran ve misafir %45–55 arasında kazanır |

**İlk paket neden botlar ve hareket?** Arkadaş yokken oyunun bütün keyfi rakibe bağlıdır ve en açık eksik oradadır. Görüntü paketi videoda daha çok göze çarpar, ama gerçek ekran kartında ölçüm ister; o ölçüm bu ortamda yapılamaz. [bizim]

## Almayacaklarımız

Motion matching, dört kademeli gerçek zamanlı gölge, okyanus dalga hesabı, fraktal arazi, kendiliğinden kurulan şehir: ya haritalarımıza uymuyor ya da indirme ve telefon yükü kazancını aşıyor. Mermi uçuş süresi daha önce gerekçesiyle elendi (NOTLAR 22).

## Emin olmadıklarımız

- Riot'un üstünlük süresi için kaynaklar 40–70, 71 ve 101 ms diyor; özgün yazı okunmadan sayı hedef alınmamalı.
- Koşarak ateşin cezasını CS2'ye yaklaştırmak telefonda oyunu zorlaştırabilir. Önce yalnız PC'de oyuncularla denenmeli; platforma göre ayrı kural ise adaletsiz olur.
- Vuruş hissi çalışmalarının bir kısmı nişancı oyunu değil, aksiyon oyunudur.
