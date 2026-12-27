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

Reddedilenler: hazır fizik motoru (belirli sonuç garantisi yok), WebRTC (sunucu mimarisinde ICE yükü), istek listesindeki "gecikmesiz" sözü (ışık hızı ve yol; saklanır, yok edilemez).
