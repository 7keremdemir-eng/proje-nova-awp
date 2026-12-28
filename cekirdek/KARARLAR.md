# Kararlar

| Karar | Neden | Dayanak |
|---|---|---|
| Çekirdek Rust; tarayıcı ve sunucu aynı `netcode_sync.rs`'i çalıştırır | İki ayrı uygulama yazılırsa tahmin sunucudan sapar, oyuncu geri çekilir | Test: 62-102 ms tek yön gecikme ve %25 kayıpta 0 düzeltme |
| Kendi sin/cos/atan2'miz | Tarayıcı ve sunucu matematik kütüphaneleri son bitte ayrılır | Aynı girdi, bit bit aynı sonuç (test) |
| Fizik ve ağda yığın tahsisi yok | Çöp toplama ve tahsis takılma yaratır; bellek adresi sabit kalınca JS görünümü bir kez kurulur | Kare verisi 832 KB, kopyasız `writeBuffer` |
| İki WASM derlemesi: çok iş parçacıklı ve tek | GitHub Pages COOP/COEP başlığı veremez. `coi.js` ekler; eklenemezse oyun tek iş parçacığıyla açılır | 246 kişi tek iş parçacığında da 1,2 ms |
| İkili dördey deri bağlama, matris paleti değil | Bilek ve dirsek burulunca matris karışımı hacim kaybeder; kemik başına 32 bayt, matriste 48 | Kavan ve ark. 2008 |
| Kapalı formül IK (kosinüs teoremi), yinelemeli çözücü değil | Süre sabit; dirsek yönü sıçramaz | 20 000 rastgele duruşta kemik boyu hatası 0,0002 mm |
| Ayak basınca dünyada kilitlenir, beden ona göre yürür | Kayan ayak insan yanılsamasını en hızlı bozan şey | Basan ayak kayması 0,000 mm (0,8-5,2 m/s) |
| Oyuncu başına 25 bayt | 32 bayt sınırı; konum hatası 0,85 mm, açı 0,022° | Test `otuz_iki_bayt_alti` |
| Nabız, ter, soluk ağdan gider | Rakibin yorgunluğu görülür ve herkes aynısını görür; oyunu etkilemez | Hiçbir oyun kuralına bağlı değil |
| Geri sarma en çok 250 ms | Daha yükseği, siperin arkasında vurulma şikâyetini artırır | Karar, denenmeli (varsayım) |
| Hız hilesine karşı girdi kredisi | Aynı sürede fazla girdi yollayan hızlı koşamaz | Test: 2 kat girdi yollayan 5,37 m/s, sınır 5,60 |
| Nişan titremesi yalnız görüntü ve silahta; mermi sunucunun yayılımından çıkar | Rastgele beden titremesi isabeti belirlerse oyuncu haksızlık hisseder | Ürün ilkesi |
| Kumaş GPU'da, en yakın 6 kişide | 9 bin parçacık × 8 yineleme uzaktaki kişide görülmez | Uzaktakiler deriye bağlı kumaşla çizilir |
| Deri rengi doku değil, melanin + kan haritası | Kızarma, solma, parmak basıncı ve oksijen düşüşü aynı modelden çıkar | Beer-Lambert soğurma yaklaşımı |
| Işın izleme yok | Tarayıcı WebGPU'sunda donanım ışın izleme yok | WebGPU belirtimi |
| Gövdeye 4 isabet (göğüs 32, karın 28) | Eski değerle göğse 2 isabet 92 ms'de öldürüyordu: insan tepkisinin (~220 ms) altında, karşılık verilemez | Test `oldurme_suresi_refleksten_uzun`: 276 ms |
| Koşarken çapraz taşıma, namlu yukarıda | Namlu aşağıdayken silah birinci şahısta hiç görünmüyordu | Test `kosarken_eller_silahta`: el sapması 0,0 mm |
| Beton gürültüsü bir kez dokuya pişer | Ekranın çoğu zemin ve duvar; piksel başına 27 gürültü hesaplanıyordu | Önce/sonra süresi BENIOKU'da |
| Kare bütçesi ekranın ölçülen hızından | 60 Hz ekranda 120 kare hedefi çözünürlüğü boşuna yarıya indiriyordu | Gerçek bilgisayardan gelen görüntü: 960 × 540 |
| Son geçiş ekranın kendi çözünürlüğünde (FXAA ya da keskinleştirme) | İç çözünürlük inse de kenarlar ekran netliğinde kalır | |
| Kumaş bedene yaylı bağlı (w² = g / sarkma) | Yalnız mesafe sınırıyla noktaların %93-98'i sınıra dayanıp ceketi şişiriyordu | `deneme/kumas.mjs`: sınırda %0, sarkma 4 mm |
| `pow` yerine kırpılmış çarpım | 1'i aşan nokta çarpımı eksi tabanlı `pow`, gerçek kartta NaN ve siyah leke | Yuvarlama denemesi: yüzü dönük normallerin %19'u 1'i aşıyor |
| Mermi, nişan alan gözün bulunduğu yerden çıkar | Kamera sağ gözde, mermi gövdenin ortasındaydı: 11 cm fark köşede haksızlık yaratır | Test `goz_bedende` |
| Eğilme ve kayma sunucuda hesaplanır, 25 baytın boş 8 bitine sığar | Yalnız görüntüde kalsaydı eğilen oyuncunun vurulan bedeni dik kalırdı | Test `otuz_iki_bayt_alti`, `paket_gidis_donus` |
| Kaymadan sonra 1,1 s dinlenme | Art arda kayarak kaçılmasın | Varsayım, oyuncuyla denenmeli |
| Vuruş onayı çatışma gürültüsünün üstünde, 1,9-3,1 kHz kısa tık; ölümde alçalan iki tık | Silah ve adım sesinin altında kaybolmasın, bakmadan anlaşılsın | Varsayım |
| Başa isabet ve ölümde 1,5° görüş daralması, Hareketi azalt açıksa yok | İstenen vurgu; rahatsız olan kapatabilsin | |
| Botların becerisi oyuncuya uyar, ekranda yazar, kapatılabilir | Mücadele yarı yarıya yaklaşınca akış sürer; gizli yapılırsa aldatma olur | Ürün ilkesi |
| Maç 5 tur (yaklaşık 6,5 dakika), sonunda kendi sonucun ve "Bitir" düğmesi | Doğal durma noktası. Bağımlılık yaratmaya yönelik mekanik (kayıp korkusu, rastgele ödül, seri baskısı) eklenmedi | Ürün ilkesi |
| Göz küresi 3,5 mm geride, kapak derisi göz yüzeyinin dışına itilir | Kornea kapaktan taşıyordu, "patlak göz" görünüyordu | Kapak irisin %18,1'ini örter; ışın taramasıyla ölçülür |
| Saç dibi maskeyle seyrelir, saydam karışım yok | Saydam çizim sıralama ister ve hızı düşürür | Orta kademede süre farkı %0,5'in altında |
| Gömleğin içi yalnız yaka, etek ve manşet ağzında çizilir | Göğüsteki siyah üçgenler iç tişört değil, katlanan gömleğin arka yüzü ve sert gölgeydi | Katmanları ayrı renge boyayan deneme |
| Yumuşak gölge yalnız yüksek kademede, İncele sahnesinde | Orta kademede çizimi yavaşlatıyordu | Kapatınca süre eski sürümle eşitlendi |
| Beş ayrıntı kademesi, ekrandaki piksele göre; kendi beden ayrı ve başsız liste | Kendi bedenin görünmeyen 170 bin saç üçgeni de çiziliyordu | Kendi beden 268 -> 60 bin üçgen |
| Üçgenler köşe önbelleğine göre dizilir | Aynı köşe yeniden hesaplanıyordu | Üçgen başına köşe hesabı 1,49 -> 1,04 (yakın), 1,87 -> 0,71 (uzak) |
| Kumaş kırışığının eğimi çözümlü türevle | Alan piksel başına dört kez hesaplanıyordu | Komşu piksel türevi denendi, kat boyunca noktalı çizgi yaptığı için bırakıldı |
| Oyun orta kademede açılır, güç yeterse bir kez yükselir | Yüksekte açılıp düşmek ilk saniyelerde takılma yaratır | İlk kareler 3 kat kısa (yazılımla çizim) |
| Kademe değişince programlar arka planda derlenir | Eşzamanlı derleme oyunu dondurabilir | Arka plan başarısız olursa hemen kurulur; iki yol da denendi |
| Kumaş kaynakları 20'den numaralanır, genel adlar yerel adlarla çakışmaz | iPhone'da Safari sayfayı açmadı: `C` adlı yerel değişkeni aynı adlı genel ayar sanıp reddetti | Safari'nin derleyicisi (WebKit `wgslc`) eskide aynı hatayı verir, yenide 21 giriş noktası geçer; `deneme/safari.py` hatayı önceden yakalar |
| Yüz gerçek taramadan, ama harmanlanmış | Üretilmiş yüz yapay duruyordu; olduğu gibi kullanmak gerçek bir kişinin benzerini oyuna koyardı | Lisans CC BY 3.0, ticari kullanıma açık; sapma ve kapak ölçümü i.log |
| Deri rengi ışık saçılmasından sonra çarpılır | Saçılma, fotoğraftaki gözenek ve lekeleri de bulanıklaştırıyordu | Aynı kare önce ve sonra |
| Temas gölgesi yalnız arenada, kısa mesafe | İncele'de gerçek yumuşak gölge var; ikisi üst üste boyunda leke yaptı | Kapatıp açarak ayrıldı |
| Parmaklar silahın gerçek kesitine göre kapanır, bilek duruşu aramayla bulunur | El kundağı 37 mm'lik çubuk sayılıyordu, gerçekte 26 x 66 mm; parmaklar havada kalıyordu | `parmaklar_kavrar`, `eller_silahta` |
| Nişan almazken işaret parmağı tetik korkuluğunun dışında | Gerçek silah güvenliği kuralı; ayrıca parmak korkuluğa girmiyor | `parmaklar_kavrar`: 5,5 mm pay |
| Parmak eklemleri tek eksenli menteşe, kök eklem yana en çok 15° | Sol elde parmaklar kendi çevresinde dönüyordu | `parmak_mentese`: burulma 0,04° |
| Ön kol burulması iki kemiğe eşit dağılır | Tek eklemde toplanınca bilek sıkılmış havluya benziyor | `onkol_burulmasi` |
| Sol başparmak ayrı çözülür, nişan çizgisinin altında kalır | Nişan alırken başparmak arpacığın önünü kapatıyordu | `nisan_cizgisi_acik`: en yüksek parmak çizginin 3 mm'den fazla altında |
| Gömlek üçüncü ve birinci şahısta aynı antrasit; takım rengi kol bandı, sırt ve göğüs şeridi, cırt parçada | İki bakışta farklı kıyafet görünüyordu | Göz denetimi |
| Gömlek 6-18 m arasında takım rengine döner | Uzakta şerit bir pikselin altında kalır, dost ve düşman seçilmez. 18 m'den sonra renk eskisiyle aynı | Gölgelendirici eşiği; oyuncuyla denenmedi (varsayım) |
| Pantolonun kalça ve kemer bölgesi 6 cm derine alınır, ekrandaki yeri değişmez | Çömelince uyluk gömlek eteğini deliyor, belde boşluk görünüyordu | Çömelme, eğilme, kayma ve ayakta göz denetimi |
| Kumaş kırışığının sırtı yuvarlak | Keskin sırt ışığı bıçak gibi kesiyor, pantolonda sert lekeler yapıyordu | Aynı kare önce ve sonra |
| Kısılan gözde kapak gölgesi açıklıkla birlikte daralır; açık gözde hesap aynı | Nişan alan karakterin gözü siyah görünüyordu | Malzeme malzeme boyayarak ayrıldı |
| Yeni ayrıntının üçgeni uzak kademelerden kısıldı | İlk hâli kareyi %18-22 yavaşlatmıştı | Yazılımla çizimde eskiye göre orta +%1,9, düşük +%0,9; yüksek kademe ve gerçek ekran kartı ölçülmedi |
| 75 saniyelik 5 tur, arada 1,2 s | İstenen tempo; maç 5 turda biter, sonsuza uzamaz | `deneme/oyun.cjs` |
| Donanım modelden gelir, ayrı dosyada (`yapim/ekipman.py`): yelek, cep, telsiz, miğfer, kulaklık, eldiven, sırt çantası | Eski kutular düz ve az üçgenliydi. Bez kalınlığı, dikiş ve katman gölgesi geometriye ve köşe verisine pişer, çizimde ek geçiş yok | Göz denetimi: `ekipman_detay`, `takim_siniflari` |
| Beş görünüş: saldırı, keşif, sıhhiye, ağır, yalın. Oyunu etkilemez, ağa yazılmaz | Askerler birbirinden ayırt edilsin, kimse görünüşle üstünlük almasın | Ürün ilkesi |
| Donanım ayrı çizim programında, önce çizilir | Tek programda bütün malzemelerin kodu her piksele yük oluyordu | Üst beden, yalın sınıf: 2937 -> 2193 ms (yazılımla çizim) |
| Model dosyası süzülerek sıkıştırılır | Yeni donanımla 16,8 MB olmuştu | 8,9 MB, eskisi 9,2 MB; konumlar 0,015 mm adıma yuvarlanır |
| Göz kapağı kenarı göz yuvarına inen kapalı şerit | Dış göz köşesinde 1,6 mm'ye varan açıklık vardı | Köşe ışınlarıyla ölçüldü (`insan.py` çıktısı) |
| Dinlenirken ağırlık bir bacakta, leğen 3° düşük ve 4° öne devrik, omuz gevşek | Asker tahta gibi duruyordu | `durus_dogal`, `soluk_dalgasi`. Leğen açısı yayından, ötekiler varsayım |
| Nişanda göğüs hedefe döner, boyun ve gövde dipçiğe yatar, eğilince silah da yatar | Dipçik omuz çukurunun 125 mm uzağında, boyna yakındı | `dipcik_omuzda`; sonraki satırda daha da yaklaştı |
| Nişanda sağ köprücük kemiği dipçiğe doğru döner, açı kapalı formülle bulunur | Yalnız gövdeyi döndürmek zor duruşta yetmiyordu | `dipcik_omuzda`: düz nişanda 44 -> 25 mm, en zor duruşta 68 -> 42 mm |
| Eldivenin konçu kol ağzının üstüne geçer; altında kalan kol ucu çizilmez | Bol kol ağzı (yarıçap 45 mm) ile bilek (20-27 mm) arasındaki boşluktan içi görünüyordu | Dört sınıf, iki bilek, yakın plan |
| Eldivensiz görünüşte kolun içinde siyah içlik; kolun iç yüzü çizilir ve derinde kararır | Ön kolun iç yüzü eleniyordu, kolun içinden gömlek görünüyordu | Aynı bakış önce ve sonra |
| Sırttaki kalın çanta levhanın kendisine değil, ona oturtulan düzgün kubbeye dizilir | Bel çukurunda çanta kitap gibi katlanıyordu | Dört sınıf arkadan |
| Yelek cepleri, kemer ve çanta sönümlü üç yayla sallanır (kişi başına üç vektör, kare başına bellek ayrılmaz) | Donanım bedene yapışık duruyordu | `yuk_salinimi`: koşuda 7 / 6 / 13 mm, durunca 0,05 mm; 60 ve 120 karede aynı düzeyde. Yay sertliği ve sönüm varsayım |
| Kare 80/s'den hızlıysa 12 m'den uzaktakilerin uzuvları iki karede bir çözülür, bedenin yeri her kare ötelenir | 246 kişide işlemci süresi | 120 karede 2 yardımcıyla 0,43 ms. Atlanan karede uzuv farkı koşuda en çok 73 mm (`seyrek_poz`), 12 m'den birkaç piksel. İsabet hesabı bundan etkilenmez, sunucu kendi duruşunu çözer |
| Konç uzakta ve birinci şahısta ayrıca sadeleşir (`lod.mjs`: `KONC`, `KENDI.konc`) | İlk hâli birinci şahısta 10 bin üçgeni olduğu gibi gönderiyordu | Oyun sahnesinde üçgen artışı %7'den %2'ye indi |
| Aynı seyreltme 60 karede denendi, alınmadı | 24 m eşiğiyle | 0,513 -> 0,511 ms: kazanç yok |
| Gölge haritası 4096, alıcı düzlemine göre kaydırma | Miğfer ve yakada basamaklı gölge | Aynı kare önce ve sonra; yalnız yüksek kademe |
| Burun oluğundaki kızarıklık dudak sayılmaz, dudakta kıl bitmez | Üst dudağın üstünde parlak halka, ağız çizgisinde siyah noktalar vardı | Doku kesiti önce ve sonra |
| Draco yok, meshopt var | Draco çözücüsü 200 KB'den büyük; meshopt 29 KB ve daha hızlı açılır | Dosya boyu ölçüldü; Draco boyu varsayım |

Reddedilenler: hazır fizik motoru (belirli sonuç garantisi yok), WebRTC (sunucu mimarisinde ICE yükü), istek listesindeki "gecikmesiz" sözü (ışık hızı ve yol; saklanır, yok edilemez).
