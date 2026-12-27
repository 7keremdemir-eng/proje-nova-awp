/** His kalibrasyonu: sayılar, sınırları ve nerede uygulandığı. `kanit`: olcum = bu projede ölçüldü, yazin = yayımlanmış çalışma, varsayim = denenmesi gereken başlangıç değeri. */
export interface Deger { deger: number; birim: string; alt: number; ust: number; kanit: 'olcum' | 'yazin' | 'varsayim'; /** arayuz: buradan okunur; cekirdek: netcode_sync.rs / anatomical_ik_physics.rs içinde aynı sayı; hedef: henüz oyunda yok */ yer: 'arayuz' | 'cekirdek' | 'hedef'; neden: string }
const d = (deger: number, birim: string, alt: number, ust: number, kanit: Deger['kanit'], yer: Deger['yer'], neden: string): Deger => ({ deger, birim, alt, ust, kanit, yer, neden });
export const KALIBRASYON = {
  // tepki: oyuncunun yaptığı ile gördüğü arası
  yerelGecikmeKare: d(1, 'kare', 0, 2, 'olcum', 'cekirdek', 'Girdi okunduğu karede tahmin edilir ve çizilir; ağ beklenmez.'),
  hedefKare: d(120, 'kare/s', 60, 240, 'varsayim', 'arayuz', 'Çözünürlük bu hedefe göre inip çıkar; ekran 60 Hz ise 60 kalır.'),
  gpuButce: d(4.5, 'ms', 3, 14, 'varsayim', 'arayuz', 'İstenen bütçe. Aşılırsa önce çözünürlük, sonra kumaş ve saçılma kısılır.'),
  gorusGecikmesi: d(0.10, 's', 0.03, 0.25, 'yazin', 'hedef', 'FPS oyunlarında isabet 100 ms üstünde belirgin düşer (Claypool 2006). Geri sarma üst sınırı 250 ms.'),
  // insan refleksi: olaylar arası en kısa anlamlı süre
  refleks: d(0.22, 's', 0.15, 0.28, 'yazin', 'hedef', 'Basit görsel tepki süresi genç yetişkinde ~0.2-0.23 s (Woods 2015).'),
  oldurmeSuresi: d(0.28, 's', 0.25, 0.45, 'olcum', 'cekirdek', 'Gövdeye 4 isabet: 3 aralık × 92 ms. Refleksten uzun: vurulan dönüp karşılık verebilir. Başa tek isabet yeter.'),
  nisanSuresi: d(0.19, 's', 0.15, 0.25, 'varsayim', 'cekirdek', 'Refleks süresinin altında: nişan almak karar anını geciktirmez.'),
  hizlanma: d(0.085, 's', 0.05, 0.12, 'varsayim', 'cekirdek', 'Durma-kalkma vücut ağırlığı hissi verir ama tuş gecikmesi gibi gelmez.'),
  // vestibüler rahatlık
  yatayGorus: d(100, '°', 90, 110, 'varsayim', 'arayuz', '16:9 ekranda. Dar açı mide bulandırır, geniş açı hedefi küçültür. Ayardan değişir.'),
  basSallanti: d(0.28, 'oran', 0, 0.5, 'varsayim', 'arayuz', 'Gerçek baş hareketinin bu kadarı kameraya geçer. Ayardan 0 yapılabilir.'),
  geriTepmeKamera: d(0.45, 'oran', 0.2, 0.7, 'varsayim', 'arayuz', 'Silahın yukarı kalkışının kameraya geçen payı; nişangâh hep gerçek yönü gösterir.'),
  yakinlastirma: d(1.22, 'kat', 1.1, 1.5, 'varsayim', 'arayuz', 'Nişanda büyütme; fare hassasiyeti aynı oranda bölünür ki kas hafızası bozulmasın.'),
  // geri bildirim
  isabetIsareti: d(0.12, 's', 0.08, 0.2, 'varsayim', 'arayuz', 'Vuruşun onayı sunucudan gelir; işaret kısa ve ölümde farklı.'),
  ezilme: d(2.6, 'mm', 1.5, 3.5, 'varsayim', 'cekirdek', 'Parmak ucu dokusunun en çok ezilmesi.'),
  // bir el daha: baskı değil, bitiş noktası ve kolay dönüş
  dogus: d(3.0, 's', 2, 5, 'varsayim', 'cekirdek', 'Ölünce ne olduğunu görecek kadar uzun, sıkılmayacak kadar kısa.'),
  vurusGorus: d(1.5, '°', 0, 2, 'varsayim', 'arayuz', 'Başa isabette ve ölümde görüş bu kadar daralıp 120 ms içinde döner. Hareketi azalt ayarı açıksa kapalı.'),
  geriTepmeTepe: d(35, 'ms', 25, 50, 'olcum', 'cekirdek', 'Silah 34 ms\'de en geride, 140 ms\'de %5\'in altında (testle ölçülür).'),
  egilme: d(0.32, 's', 0.2, 0.45, 'olcum', 'cekirdek', 'Q ve E ile eğilmenin %95\'ine varma süresi; kritik sönümlü, taşmaz.'),
  turSuresi: d(75, 's', 45, 180, 'varsayim', 'arayuz', 'Kısa tur: her ölüm ve her öldürme sonucu değiştirir. Sahibin isteği 75 s.'),
  turSayisi: d(5, 'tur', 1, 9, 'varsayim', 'arayuz', 'Beş turdan sonra maç kapanır ve durma noktası gelir. Süre baskısı, günlük ödül zinciri ve kayıp korkusu yok (ürün ilkesi).'),
  turArasi: d(1.2, 's', 0.8, 1.5, 'varsayim', 'arayuz', 'Sonuç okunacak kadar; yükleme yok, fare kilidi bırakılmaz.'),
  botUyum: d(0.05, 'oran', 0, 0.12, 'varsayim', 'arayuz', 'Her öldürmede botların becerisi bu kadar artar, her ölümde o kadar iner: mücadele yarı yarıya yaklaşır. Ekranda açıkça yazar, kapatılabilir.'),
} satisfies Record<string, Deger>;
export const kal = (a: keyof typeof KALIBRASYON): number => KALIBRASYON[a].deger;
/** Yatay görüş açısından dikey açı (radyan). */
export const dikeyAci = (yatay: number, oran: number): number => 2 * Math.atan(Math.tan(yatay * Math.PI / 360) / Math.max(oran, 1.2));
