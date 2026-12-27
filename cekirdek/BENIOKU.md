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
| Bölüm 3 | `src/anatomical_ik_physics.rs` | 77 kemik, tüm beden IK, ağırlık merkezi, PD denge ve kurtarma adımı, 3 boğumlu parmaklar, parmak ucu ezilmesi |
| Bölüm 4 | `web/human_realism.wgsl` | İkili dördey deri bağlama, sakkad, göz bebeği, yüz kasları, saçılma, kan akışı, ter, gözenek, GPU Verlet kumaş + SDF |
| Bölüm 5 | `src/netcode_sync.rs`, `src/bin/sunucu.rs`, `ts/webtransport_client.ts` | Bit paketleme, tahmin, uzlaştırma, geri sarma, 128 adım/s sunucu |
| Bölüm 6 | `ts/kalibrasyon.ts` | His değerleri, sınırları ve kanıt türü; oyun bu tablodan okur |
| Köprü | `ts/motor.ts`, `ts/isci.ts`, `ts/cizer.ts`, `ts/ana.ts`, `web/sahne.wgsl`, `web/coi.js` | Yükleme, işçiler, çizim, arayüz |
| Üretim | `yapim/` | Model, doku, saç ve kumaşı kaynaktan yeniden üretir |

@OLCUM@

## Bilinen sınırlar

- Gerçek ekran kartında ve telefonda denenmedi. Bu makinede ekran kartı yok; WebGPU yazılımla çizildi. **GPU süresi ve 60-120 kare/s doğrulanmadı.** Sayfadaki "Ekran kartı" satırı gerçek süreyi gösterir.
- "Sıfır gecikme", "%0 takılma" ve "hile yapılamaz" sözü verilemez. Oyuncunun kendi hareketi beklemez, rakipler ~50 ms geriden çizilir. Sunucu yetkilidir; nişan yardımı gibi hileler ayrıca tespit ister.
- Binlerce oyuncu sayısı benzetim yüküdür; şifreleme ve ağ kartı yükü hariçtir, internet üzerinde yük testi yapılmadı.
- Yüz yakından hâlâ bilgisayar yapımı olduğunu belli eder: tarama değil, üretilmiş dokudur.
- Eski tarayıcı (WebGPU yok) açılmaz, nedenini yazar.

## Kaynaklar

Beden, kemik ve yüz hedefleri: MakeHuman (CC0). Tüfek: Quaternius (CC0). Doku, saç, kıyafet: `yapim/insan.py` üretir.
Bahill, Clark, Stark 1975 (sakkad süresi); Kavan ve ark. 2008 (ikili dördey); Jimenez ve ark. 2015 (ayrılabilir saçılma); Claypool 2006 (gecikme ve isabet); Woods ve ark. 2015 (tepki süresi). Kaynağı olmayan her his değeri tabloda "varsayım" olarak işaretli.
