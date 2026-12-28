# Çekirdek

Tarayıcıda çalışan FPS altyapısı: canlı oyundan ayrı, tek başına açılan bir uygulama. İki kip var: **İncele** (tek insana yakından bak, nabzını, korkusunu, eforunu sür) ve **Oyna** (yerel maç ya da gerçek sunucu).

## Açmak

```bash
npm i && bash derle.sh
```

```bash
npx http-server web -p 8200
```

Hazır derleme `web/` içinde. `localhost` ya da HTTPS gerekir (WebGPU ve WebTransport şartı).

## Sunucu

```bash
cargo run --release --features sunucu --bin sunucu -- --kapi 4433 --oda 8 --bot 4
```

Ekrana sertifika özeti yazar; Oyna > Bağlantı alanına adres ve özet girilir. Yayında gerçek sertifika verilir (`--sertifika tam.pem --anahtar ozel.pem --koken https://site`), özet gerekmez. UDP kapısı açık olmalı; GitHub Pages sunucu çalıştıramaz.

## Dosyalar

| İstenen | Dosya | İçinde ne var |
|---|---|---|
| Bölüm 1 | `src/wasm_ecs_core.rs` | Yapı dizileri (SoA), paylaşılan bellek, iş parçacığı kuyruğu, GPU'ya giden kare düzeni |
| Bölüm 2 | `src/biological_nervous_system.rs` | Nabız 55-205, adrenalin, oksijen, laktat, soluk, 8-12 Hz titreme, terleme, göz bebeği |
| Bölüm 3 | `src/anatomical_ik_physics.rs` | 77 kemik, tüm beden IK, ağırlık merkezi ve destek içi basınç merkezi (ZMP), kurtarma adımı, topuktan parmağa ayak, eğilme, kayma, vuruş torku, geri tepme, 3 boğumlu parmaklar, parmak ucu ezilmesi |
| Bölüm 4 | `web/human_realism.wgsl` | İkili dördey deri bağlama, sakkad, göz bebeği, yüz kasları, gerinimle açılan kırışık, saçılma, kan akışı, ter, sakal kökleri, Marschner saç, Charlie kumaş parlaması, poza bağlı kas şişmesi, GPU Verlet kumaş + SDF |
| Bölüm 5 | `src/netcode_sync.rs`, `src/bin/sunucu.rs`, `ts/webtransport_client.ts` | Bit paketleme, tahmin, uzlaştırma, geri sarma, 128 adım/s sunucu |
| Donanım | `yapim/ekipman.py`, `yapim/lod.mjs`, `web/human_realism.wgsl` (`donanim`) | Yelek, cep, telsiz, miğfer, kulaklık, eldiven, çanta; 13 malzeme; beş görünüş, beş ayrıntı kademesi |
| Fotoğraf yüzü | `yapim/tarama.py`, `web/renk*.webp`, `web/deri-n*.webp` | Gerçek kafa taraması 77 kemikli bedene oturtulur; fotoğraf rengi ve gözenek kabartması dokuya pişirilir |
| Kendi taraman | `ts/glb.ts` | .glb okur (meshopt dahil), yüze ya da tüm bedene hizalar, kemik ağırlığı ve mimik aktarır, en çok 45 / 14 / 4 bin üçgene indirir |
| Işık | `ts/ortam.ts`, `web/varliklar/*.hdr` | Gerçek ortamın 360° HDR fotoğrafı: yansıma (GGX süzgeçli 6 düzey) ve yaygın ışık (SH9); köşe ve temas gölgesi |
| Ses | `ts/ses.ts`, `web/ses.bin` | Gerçek kayıtlar, yön ve uzaklık, salon yankısı, isabet onayı, soluk ve kalp |
| Bölüm 6 | `ts/kalibrasyon.ts` | His değerleri, sınırları, kanıt türü ve yeri: `arayuz` buradan okunur, `cekirdek` Rust'ta aynı sayıdır, `hedef` henüz oyunda yok |
| Köprü | `ts/motor.ts`, `ts/isci.ts`, `ts/cizer.ts`, `ts/ana.ts`, `web/sahne.wgsl`, `web/coi.js` | Yükleme, işçiler, çizim, arayüz |
| Üretim | `yapim/uret.sh` | Model, doku, saç ve kumaşı kaynaktan yeniden üretir |

## Ölçülenler

4 çekirdekli, ekran kartsız Linux makinede. Yeniden ölçmek için: `cargo test --release`, `cargo run --release --bin olcum`, `node deneme/hiz.cjs`, `node deneme/ag.cjs`, `node deneme/oyun.cjs`.

| Ne | İstenen | Ölçülen |
|---|---|---|
| Anatomi + sinir sistemi + ağ, 246 kişi, tarayıcıda WASM, tek iş parçacığı | 4,5 ms | ort. 1,23-1,33 ms, %99: 1,59-1,64 ms |
| Aynısı, 2 yardımcı iş parçacığı | < 0,5 ms (120 kare) | 120 karede ort. 0,43 ms, %99: 0,66-0,68; 3 yardımcıyla 0,37 (%99: 0,75). 60 karede 0,51 ve 0,43 ms. Tek iş parçacığıyla 120 karede 1,11 ms, 1 yardımcıyla 0,59-0,61: bu ikisi hedefin üstünde |
| 10 kişilik maç, tarayıcıda WASM | 4,5 ms | 0,09 ms |
| GPU kumaşı, deri, gölge | 4,5 ms'nin kalanı | **ölçülemedi** (gerçek ekran kartı yok) |
| Oyuncu başına durum | < 32 bayt | 25 bayt |
| WebTransport, 2 tarayıcı, gerçek sunucu | bağlanır, sapmaz | 128,0 adım/s, 0 düzeltme |
| Aynısı, araya ~95 ms gidiş dönüş, dalgalanma ve her yönde %5 kayıp | sapmaz | 0 düzeltme |
| Geri sarma, 5,6 m/s hedef, 100 ms gecikme | nişan alınan yer vurulur | 60/60; geri sarma kapalıyken 0/60 |
| Sunucu, tek çekirdek, 128 adım/s, 1000 oyuncu (100 oda) | binlerce | bütçenin %31'i |
| 2000 oyuncu | | %63 ortalama, ama en kötü adım 9,56 ms bütçeyi (7,81) aşıyor |
| 4000 oyuncu | | %127: kaldırmaz |
| El titremesi | 8-12 Hz | enerjinin tamamı bu aralıkta |
| Denge: yandan 70 N s itme | düşmeden toparlar | 238 mm sallantı, 7 adım, 3 s'de 0,8 mm. Basınç merkezi yalnız basan ayakların içinde |
| Parmak kökü bükülmesi, 1,4-5 m/s | en çok 45° | 45,0° |
| 15° eğimli zeminde taban ile zemin arası | küçük | 0,0° |
| Geri tepme | 35 ms'de tepe, 140 ms'de biter | 34 ms'de tepe, 140 ms'de %4,3 kalır; bilek 34, köprücük 50, göğüs 80 ms |
| Yana eğilme | taşmasız | 0,32 s'de %95, taşma yok |
| Koşarken kayma | | 0,75 s, 3,5 m |
| Merminin çıktığı nokta ile çizilen göz | aynı yer | yana en çok 2 cm, yukarı aşağı 6 cm |
| 15 m'de duran hedefin göğsü, nişanlı | baktığın yeri vurur | tek tek 51/51 (dik, sola, sağa eğik); seri atışta geri tepme telafi edilirse 123/123, edilmezse 9/123 |
| Üst kapağın irisi örtmesi | %18 | %18,1 (model) |
| Parmak ile silah arası boşluk (sağ, sol, şarjör) | 2 mm altı | 1,3 / 1,8 / 0,1 mm; önce sol serçe 46 mm havadaydı |
| Tetik parmağı ile tetik | değer | 1,0 mm, basılıyken 2,6 mm |
| Bot tepki süresi | 185-225 ms | 188-227 ms (kare adımı dahil) |
| Botların siperde geçirdiği süre | | %47,8; iki yana da eğilir |
| Tur sonu ile yeni tur arası | < 1,5 s | 1,20 s |
| Dış tarama: LeePerrySmith.glb | oturur | ortanca sapma 2,2 mm; 180° dönük, 7 kat büyük ve meshopt sıkıştırılmış kopyalar da aynı yere oturur |
| Donanımlı yeni karakterin oyundaki bedeli, yazılımla çizim, 9-11 s | | düşük 354 -> 368 ms/kare (+%4), orta 538 -> 558 (+%4, ikişer ölçüm); üçgen sayısı yakın |
| Konç, sallanma ve kol içinin bedeli, yazılımla çizim, 9 s | | düşük 504 -> 520 ms/kare, orta 748 -> 769 (ikisi de +%3, tek temiz ölçüm); üçgen +%2 |
| Yeni görüntünün bedeli, yazılımla çizim, 9 s | | düşük kademe 429 -> 474 ms/kare (+%10), orta 600 -> 750 (+%25). Kaba ölçüm: 12-21 kare |
| Göz küresinin geriye alınması | 3,5 mm | 3,5 mm; kapak derisi göz yüzeyinin en az 0,6 mm önünde |
| Basan ayağın kayması | 0 | 0,000 mm |
| Nişanda dipçik ile omuz çukuru arası | < 45 mm (düz duruş) | 25 mm; en zor duruşta 42 mm, önceki sürümde 44 ve 68 mm |
| Yelek cepleri, kemer, çanta sallantısı (5,4 m/s koşu) | görünür, sınıra vurmaz | 7 / 6 / 13 mm; durunca 0,05 mm |
| Dinlenirken leğen | yana 2-5°, öne 3-7° | 3,0° ve 4,0° |
| Tam solukta omuzun yükselmesi | 1,5-20 mm, ayak oynamaz | 10,9 mm, ayak 0,000 mm |
| Görünen beden ile vurulan beden farkı | küçük | 14 mm (bacak 26 mm) |

## Bilinen sınırlar

- Kafa taraması 17.684 üçgendir (istenen 45 bin değil): ticari kullanıma açık, tüm bedeni 45 bin üçgenle taranmış bir insan bulunamadı. Yalnız yüz ve boyun fotoğraftan gelir; beden MakeHuman, eller, saç ve kumaş üretilmiştir.
- Yüz birebir o kişi değildir: biçim %62 harmanlandı, bakışımlı yapıldı, göz ve kaş değişti.
- Yüklenen taramada gözler, taramada kapalıysa kapalı kalır. Draco sıkıştırması desteklenmez, açık hata verir. Tam beden taraması için gerçek dosyayla deneme yapılmadı.
- Gözenek yüksekliği (5 mm ölçek) ve gökyüzü ışığının şiddeti varsayımdır.

- Geliştirme makinesinde ekran kartı yok; WebGPU yazılımla çizildi. İlk gerçek deneme (bir bilgisayar, ilk sürüm): 60 kare/s ama iç çözünürlük 960 × 540'a inmişti. O sürümden sonra yapılan hızlandırma gerçek kartta ve telefonda henüz ölçülmedi.
- "Sıfır gecikme", "%0 takılma" ve "hile yapılamaz" sözü verilemez. Oyuncunun kendi hareketi beklemez, rakipler ~50 ms geriden çizilir. Sunucu yetkilidir; nişan yardımı gibi hileler ayrıca tespit ister.
- Binlerce oyuncu sayısı benzetim yüküdür; şifreleme ve ağ kartı yükü hariçtir, internet üzerinde yük testi yapılmadı.
- Orta ve düşük kademede yüze çok yakından bakınca çenede tek tük koyu nokta kalır.
- Son hızlandırma, yazılımla çizimde aynı karede 870 ms'den 760 ms'ye indi (%13). Gerçek karttaki kazanç bilinmiyor.
- Yüz fotoğraftan gelir ama göz çevresi, saç dibi ve kumaş yakından hâlâ bilgisayar yapımı olduğunu belli eder.
- Vuruşta gövdenin dönme miktarı 4 kat büyütülmüştür (ürkme refleksi payı, varsayım); merminin gerçek itmesi 5,6 N s.
- Yumuşak gölge yalnız yüksek kademede ve İncele sahnesindedir; oyunda ve diğer kademelerde kodu derlenmez.
- Saç geçişi yüksek kademede örnek maskesiyle, diğerlerinde pikselin atılmasıyla yapılır. Yazılımla çizimde orta kademe eskisiyle eşit (İncele 695 / 697 ms, oyun 1016 / 1021 ms), yüksek kademede oyun ~%3 yavaş (2917 / 3014 ms, ölçüm oynaması ±%3).
- Hız kıyası (yazılımla çizim, aynı sahne, eski sürüm `e2aa25d`, süreler yalnız oran için anlamlıdır): orta kademe 1360 × 765 oyunda kare 1570 -> 1305 ms (%17), aşamaların toplamı 2619 -> 1899 ms (%27). Sayfanın açıldığı kademe yüksekten ortaya indiği için ilk kareler 2074 -> 674 ms.
- Gerçek ekran kartında ölçüm: Ayarlar, Hız, "Hızı ölç (10 sn)". Sonuç ekrana yazılır ve panoya kopyalanır; hiçbir yere gönderilmez.
- Kas şişmesi ölçülerden değil, göz kararı seçilmiş milimetrelerdendir (varsayım).
- Donanımın sallanması üç yaylı bir yaklaşımdır (cepler, kemer, çanta ayrı ayrı bütün hâlinde); her kayış tek tek çözülmez. Yay sertliği ve sönüm varsayımdır.
- Kare 80/s'den hızlıyken 12 m'den uzaktakilerin kol ve bacakları iki karede bir güncellenir; bedenin yeri her kare güncellenir.
- Kıyafette iç içe geçme gözle, seçilmiş duruşlarda denetlendi; her ara kare taranmadı.
- Botun yan dikişinde çok yakından küçük koyu bir kırık çizgi görünür.
- Maç süresi ve bot uyumu yalnız yerel maçta çalışır; sunucu maçı sürekli akar.
- Dokunmatik denetim yalnız taklit telefon ekranında denendi.
- Tüfek kapalıyken (İncele'deki Tüfek kaydırıcısı) silah göğüste asılı durur ve namlusu yüze değer.
- Eski tarayıcı (WebGPU yok) açılmaz, nedenini yazar.

## Kaynaklar

Beden, kemik ve yüz hedefleri: MakeHuman (CC0). El derisi (`yapim/kaynak/el-*.png`): MakeHuman derilerinden (Data Collection AB, Joel Palmius, Jonas Hauquier; CC0), npm `ara3d-data` 1.4.0 paketinden. Tüfek: Quaternius (CC0). Doku, saç, kıyafet: `yapim/insan.py` üretir. Sesler: Freesound CC0 kayıtları, liste `../saha/KAYNAK-SES.md`. Saç modeli: Marschner ve ark. 2003; kumaş: Estevez ve Kulla 2017.
Bahill, Clark, Stark 1975 (sakkad süresi); Kavan ve ark. 2008 (ikili dördey); Jimenez ve ark. 2015 (ayrılabilir saçılma); Claypool 2006 (gecikme ve isabet); Woods ve ark. 2015 (tepki süresi). Kaynağı olmayan her his değeri tabloda "varsayım" olarak işaretli.

- Yüz: "Infinite, 3D Head Scan" (Lee Perry-Smith, www.triplegangers.com), CC BY 3.0. Değiştirildi. Atıf zorunludur: sayfadaki "Kaynaklar" bölümü kaldırılmamalı.
- Işık: Poly Haven "Studio Small 09" ve "Kloofendal 48d Partly Cloudy (Pure Sky)", CC0.
- `web/js/meshopt_decoder.js`, `web/js/meshopt_simplifier.js`: meshoptimizer (Arseny Kapoulkine), MIT.
