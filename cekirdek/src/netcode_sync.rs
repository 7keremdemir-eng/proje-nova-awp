//! Ağ çekirdeği: bit paketleme, istemci tahmini ve uzlaştırma, sunucu yetkisi, geri sarmalı isabet.
//! Bu dosya tarayıcıda ve sunucuda aynen çalışır. İskelet ağa hiç yazılmaz: 80 kemik, 25 baytlık durumdan iki tarafta da
//! aynı kapalı biçimli çözümle kurulur.
use crate::anatomical_ik_physics::*;
use crate::mat::*;

pub const TIK: u32 = 128;               // sunucu ve tahmin adımı/s
pub const DT: f32 = 1.0 / TIK as f32;
pub const YAYIN: u32 = 2;               // her 2 adımda bir görüntü: 64/s
pub const ODA: usize = 32;              // odadaki en çok oyuncu
pub const GECMIS: usize = 64;           // geri sarma halkası: 0.5 s
pub const EN_GERI: f32 = 0.25;          // en çok 250 ms geri sarılır; daha geç gelen atış bugünkü yerle ölçülür
pub const KISI_BAYT: usize = 25;        // oyuncu başına paket (tests::otuz_iki_bayt_alti)
pub const DATAGRAM: usize = 1180;       // QUIC datagramı bölünmesin

// ---------------------------------------------------------------- arena: tarayıcı çizer, iki taraf çarpışır
/// Eksenlere paralel kutu: en küçük ve en büyük köşe.
#[derive(Clone, Copy)] #[repr(C)] pub struct Kutu { pub a: V3, pub b: V3 }
const fn kt(x: f32, y: f32, z: f32, w: f32, h: f32, d: f32) -> Kutu { Kutu { a: v3(x - w * 0.5, y, z - d * 0.5), b: v3(x + w * 0.5, y + h, z + d * 0.5) } }
pub const KENAR: f32 = 20.0;
pub static KUTULAR: [Kutu; 24] = [
    kt(0.0, 0.0, -20.25, 41.0, 3.4, 0.5), kt(0.0, 0.0, 20.25, 41.0, 3.4, 0.5), kt(-20.25, 0.0, 0.0, 0.5, 3.4, 41.0), kt(20.25, 0.0, 0.0, 0.5, 3.4, 41.0),
    kt(-6.0, 0.0, 5.0, 5.0, 2.7, 0.35), kt(6.0, 0.0, -5.0, 5.0, 2.7, 0.35), kt(-10.5, 0.0, -4.0, 0.35, 2.7, 6.0), kt(10.5, 0.0, 4.0, 0.35, 2.7, 6.0),
    kt(0.0, 0.0, 9.5, 3.2, 1.15, 0.9), kt(0.0, 0.0, -9.5, 3.2, 1.15, 0.9), kt(-14.0, 0.0, 9.0, 1.5, 1.5, 1.5), kt(14.0, 0.0, -9.0, 1.5, 1.5, 1.5), kt(-13.0, 0.0, -12.0, 2.6, 1.2, 1.2), kt(13.0, 0.0, 12.0, 2.6, 1.2, 1.2), kt(-3.5, 0.0, -14.5, 0.6, 2.7, 3.5), kt(3.5, 0.0, 14.5, 0.6, 2.7, 3.5),
    // orta kürsü: dört basamak ve düzlük (basamak 0.17 m, insan merdiveni ölçüsü)
    kt(0.0, 0.0, -2.35, 3.0, 0.17, 0.32), kt(0.0, 0.0, -2.03, 3.0, 0.34, 0.32), kt(0.0, 0.0, -1.71, 3.0, 0.51, 0.32), kt(0.0, 0.0, 0.0, 3.0, 0.68, 3.1), kt(0.0, 0.0, 1.71, 3.0, 0.51, 0.32), kt(0.0, 0.0, 2.03, 3.0, 0.34, 0.32), kt(0.0, 0.0, 2.35, 3.0, 0.17, 0.32),
    kt(17.0, 0.0, 0.0, 1.0, 1.0, 1.0),
];
pub const BASAMAK: f32 = 0.36;
/// (x, z) noktasında, y'den en çok bir basamak yukarıdaki en yüksek yüzey.
pub fn zemin(x: f32, z: f32, y: f32) -> (f32, V3) { let mut g = 0.0f32; for k in &KUTULAR { if x > k.a.x && x < k.b.x && z > k.a.z && z < k.b.z && k.b.y <= y + BASAMAK + 0.02 && k.b.y > g { g = k.b.y; } } (g, V3::Y) }
/// Işının ilk kutuya uzaklığı (yoksa sonsuz).
pub fn isin_kutu(o: V3, y: V3, enc: f32) -> f32 {
    let mut en = enc; let t = |v: f32| if v.abs() < 1e-8 { 1e8 } else { 1.0 / v }; let r = v3(t(y.x), t(y.y), t(y.z));
    for k in &KUTULAR { let (x0, x1, y0, y1, z0, z1) = ((k.a.x - o.x) * r.x, (k.b.x - o.x) * r.x, (k.a.y - o.y) * r.y, (k.b.y - o.y) * r.y, (k.a.z - o.z) * r.z, (k.b.z - o.z) * r.z); let a = x0.min(x1).max(y0.min(y1)).max(z0.min(z1)); let b = x0.max(x1).min(y0.max(y1)).min(z0.max(z1)); if a <= b && b > 0.0 && a < en { en = a.max(0.0); } }
    if y.y < -1e-6 { let t = -o.y / y.y; if t > 0.0 && t < en { en = t; } } en
}
/// Işın-kapsül (iki uçlu koni yerine en büyük yarıçapla ilerleyen küre): işaretli uzaklıkla adımlar, en çok 24 adım.
pub fn isin_kapsul(o: V3, y: V3, k: &Kapsul, enc: f32) -> Option<f32> {
    let e = k.b - k.a; let ee = e.ic(e).max(1e-9); let orta = (k.a + k.b) * 0.5; let rr = ee.sqrt() * 0.5 + k.ra.max(k.rb); let m = orta - o; let t0 = m.ic(y); if (m - y * t0).boy() > rr || t0 + rr < 0.0 { return None; }
    let mut t = (t0 - rr).max(0.0); for _ in 0..24 { let p = o + y * t; let u = kis((p - k.a).ic(e) / ee); let d = (p - k.a - e * u).boy() - kar(k.ra, k.rb, u); if d < 0.0008 { return Some(t); } t += d; if t > enc || t > t0 + rr { return None; } } Some(t)
}

// ---------------------------------------------------------------- oyuncu ve hareket kuralı
pub const T_ILERI: u8 = 1; pub const T_GERI: u8 = 2; pub const T_SOL: u8 = 4; pub const T_SAG: u8 = 8; pub const T_ZIPLA: u8 = 16; pub const T_COMEL: u8 = 32; pub const T_ATES: u8 = 64; pub const T_NISAN: u8 = 128;
pub const T2_KOS: u8 = 1; pub const T2_DOLDUR: u8 = 2; pub const T2_SOLA: u8 = 4; pub const T2_SAGA: u8 = 8;
/// Kayma: koşarken çömelince başlar, sürtünmeyle söner; bitince dinlenme ister (art arda kayarak kaçılmasın).
pub const KAY_SN: f32 = 0.75; pub const KAY_HIZ: f32 = 6.8; pub const KAY_ARA: f32 = 1.1; pub const KAY_SURT: f32 = 5.6;
/// Eğilme yayı kritik sönümlü (w = 15 rad/s): %95'e ~0.32 s'de varır, taşmaz.
pub const EGIL_W: f32 = 15.0;
/// Bir simülasyon adımının girdisi. gorus: oyuncunun ekranında gördüğü rakip zamanı (adım cinsinden) — geri sarma bunu kullanır.
#[derive(Clone, Copy, Debug, Default, PartialEq)] #[repr(C)]
pub struct Girdi { pub sira: u32, pub tus: u8, pub tus2: u8, pub yaw: f32, pub pitch: f32, pub gorus: f32 }
#[derive(Clone, Copy, Debug, PartialEq)] #[repr(C)]
pub struct Oyuncu {
    pub yer: V3, pub hiz: V3, pub yaw: f32, pub pitch: f32, pub comel: f32, pub nisan: f32, pub faz: f32, pub dolum: f32, pub olum: f32, pub can: f32, pub bekle: f32, pub sekme: f32, pub tetik: f32, pub egil: f32, pub egil_v: f32, /* >0 kalan kayma süresi, <0 dinlenme */ pub kay: f32,
    pub mermi: u16, pub ates: u16, pub yerde: bool, pub takim: u8, pub skor: u16, pub oldu: u16, pub sira: u32,
}
impl Oyuncu { pub const BOS: Oyuncu = Oyuncu { yer: V3::SIFIR, hiz: V3::SIFIR, yaw: 0.0, pitch: 0.0, comel: 0.0, nisan: 0.0, faz: 0.0, dolum: -1.0, olum: -1.0, can: 100.0, bekle: 0.0, sekme: 0.0, tetik: 0.0, egil: 0.0, egil_v: 0.0, kay: 0.0, mermi: 30, ates: 0, yerde: true, takim: 0, skor: 0, oldu: 0, sira: 0 };
    pub fn durum(&self) -> Durum { Durum { yer: self.yer, hiz: self.hiz, yaw: self.yaw, pitch: self.pitch, comel: self.comel, nisan: self.nisan, silah: 1.0, dolum: self.dolum, olum: self.olum, tetik: self.tetik, ates: self.ates as u32, egil: self.egil, kay: (self.kay > 0.0) as i32 as f32 } }
    /// Merminin çıktığı göz: eğilince yana ve biraz aşağı, kayarken alçakta (tests::goz_bedende modelle karşılaştırır).
    pub fn goz(&self) -> V3 { let k = if self.kay > 0.0 { kis((KAY_SN - self.kay) / 0.12) } else { 0.0 }; self.yer + V3::Y * kar(1.65 - 0.41 * self.comel - 0.04 * self.egil.abs(), 0.98, k) + Q::y(self.yaw).dn(V3::X) * ((EGIL_GOZ * self.egil - DIPCIK_GOZ - 0.04 * self.comel - NISAN_GOZ * self.nisan) * (1.0 - k)) } }
/// Nişanda dipçiğe yaslanan sağ göz gövdenin ortasından bu kadar sağdadır (m): mermi, oyuncunun baktığı yerden çıkar.
pub const NISAN_GOZ: f32 = 0.065;
/// Tüfeği hazır tutarken başın dipçiğe doğru kayması (m).
pub const DIPCIK_GOZ: f32 = 0.045;
/// Tam eğilmede gözün yana kayması (m).
pub const EGIL_GOZ: f32 = 0.19;
pub const R: f32 = 0.30; pub const HIZ: f32 = 4.0; pub const HIZ_KOS: f32 = 5.6; pub const HIZ_NISAN: f32 = 2.3; pub const HIZ_COMEL: f32 = 1.7; pub const ATIS_ARASI: f32 = 0.092; pub const DOLUM_SN: f32 = 2.3; pub const SARJOR_N: u16 = 30; pub const DOGUS_SN: f32 = 3.0;
/// Tek hareket adımı. Yan etkisi yok, zamanı okumaz; tahmin ile sunucu bu yüzden aynı sonucu verir. true: bu adımda mermi çıktı.
pub fn adim(o: &mut Oyuncu, g: &Girdi) -> bool {
    o.sira = g.sira; if o.olum >= 0.0 { o.olum += DT; o.hiz = V3::SIFIR; o.tetik = 0.0; return false; }
    o.yaw = aci(g.yaw); o.pitch = g.pitch.clamp(-1.45, 1.45); let t = |b: u8| (g.tus & b != 0) as i32 as f32;
    let kos = g.tus2 & T2_KOS != 0 && g.tus & T_NISAN == 0 && t(T_ILERI) > 0.0;
    // kayma başlangıcı ve bitişi
    if o.kay == 0.0 && kos && o.yerde && t(T_COMEL) > 0.0 && o.comel < 0.10 && o.hiz.yatay().boy() > 4.6 { o.kay = KAY_SN; o.hiz = o.hiz.yatay().birim() * KAY_HIZ; } else if o.kay > 0.0 { o.kay -= DT; if o.kay <= 0.0 || t(T_COMEL) == 0.0 || t(T_ZIPLA) > 0.0 || !o.yerde || o.hiz.yatay().boy() < 1.6 { o.kay = -KAY_ARA; } } else if o.kay < 0.0 { o.kay = (o.kay + DT).min(0.0); } let kay = o.kay > 0.0;
    // yana eğilme: kritik sönümlü yay; duvar varsa ancak sığdığı kadar
    { let e2 = |b: u8| (g.tus2 & b != 0) as i32 as f32; let mut h = if kos || kay || !o.yerde { 0.0 } else { e2(T2_SOLA) - e2(T2_SAGA) }; if h != 0.0 { let u = isin_kutu(o.yer + V3::Y * (1.55 - 0.42 * o.comel), Q::y(o.yaw).dn(V3::X) * h, 0.6); h *= kis((u - 0.17) / EGIL_GOZ); } o.egil_v += ((h - o.egil) * (EGIL_W * EGIL_W) - o.egil_v * (2.0 * EGIL_W)) * DT; o.egil += o.egil_v * DT; if o.egil.abs() < 1e-4 && h == 0.0 && o.egil_v.abs() < 1e-3 { o.egil = 0.0; o.egil_v = 0.0; } } o.comel = (o.comel + if t(T_COMEL) > 0.0 { DT / 0.22 } else { -DT / 0.22 }).clamp(0.0, 1.0); o.nisan = (o.nisan + if t(T_NISAN) > 0.0 && o.dolum < 0.0 { DT / 0.19 } else { -DT / 0.16 }).clamp(0.0, 1.0);
    let (iz, ix) = (t(T_ILERI) - t(T_GERI), t(T_SOL) - t(T_SAG)); let l = (iz * iz + ix * ix).sqrt().max(1.0); let en = if kos { HIZ_KOS } else { HIZ * if iz < 0.0 { 0.82 } else { 1.0 } }; let en = kar(kar(en, HIZ_NISAN, o.nisan), HIZ_COMEL, o.comel) * (1.0 - 0.35 * o.egil.abs()); let (s, c) = sc(o.yaw); let ist = v3((c * ix + s * iz) / l, 0.0, (-s * ix + c * iz) / l) * en;
    // yer: üstel yaklaşma (hızlanma ~90 ms, durma ~65 ms); havada az denetim
    let h = o.hiz.yatay(); let ist = if kay { let l = h.boy(); h * ((l - KAY_SURT * DT).max(0.0) / l.max(1e-3)) } else { ist }; let k = if kay { 1.0 } else if !o.yerde { DT / 0.9 } else if ist.boy() > 0.1 { yak(DT, 0.085) } else { yak(DT, 0.060) }; let h = h.kar(ist, k.min(1.0)); let h = if h.boy() < 0.02 && ist.boy() < 0.01 { V3::SIFIR } else { h };
    let mut vy = o.hiz.y; if o.yerde && t(T_ZIPLA) > 0.0 && o.comel < 0.5 { vy = 3.6; o.yerde = false; } vy -= 9.81 * DT;
    let mut p = o.yer + h * DT; let by = o.yer.y; let boy = 1.80 - 0.55 * o.comel;
    // kutulara karşı yatay itme: ayak basamak yüksekliğini aşıyorsa duvardır
    for _ in 0..2 { for q in &KUTULAR { if q.b.y <= by + BASAMAK || q.a.y >= by + boy { continue; } let (cx, cz) = (p.x.clamp(q.a.x, q.b.x), p.z.clamp(q.a.z, q.b.z)); let (dx, dz) = (p.x - cx, p.z - cz); let d2 = dx * dx + dz * dz; if d2 >= R * R { continue; } if d2 > 1e-8 { let d = d2.sqrt(); let m = (R - d) / d; p.x += dx * m; p.z += dz * m; } else { let a = [p.x - q.a.x, q.b.x - p.x, p.z - q.a.z, q.b.z - p.z]; let mut e = 0; for i in 1..4 { if a[i] < a[e] { e = i; } } match e { 0 => p.x = q.a.x - R, 1 => p.x = q.b.x + R, 2 => p.z = q.a.z - R, _ => p.z = q.b.z + R } } } }
    let g0 = zemin(p.x, p.z, by).0; p.y = by + vy * DT; if p.y <= g0 || o.yerde && vy <= 0.0 && by - g0 < BASAMAK { // basamağı yumuşak çık/in
        p.y = if g0 > by { (by + DT * 2.6).min(g0) } else { (by - DT * 3.4).max(g0) }; vy = 0.0; o.yerde = true; } else { o.yerde = false; }
    let ger = (p - o.yer).yatay() * TIK as f32; o.hiz = v3(ger.x, vy, ger.z); o.yer = p; let v = o.hiz.yatay().boy(); if v > 0.25 && !kay { o.faz += siklik(v) * 0.5 * DT; o.faz -= o.faz.floor(); }
    // silah
    o.bekle = (o.bekle - DT).max(0.0); o.sekme = (o.sekme - DT * 0.030).max(0.0); if o.dolum >= 0.0 { o.dolum += DT / DOLUM_SN; if o.dolum >= 1.0 { o.dolum = -1.0; o.mermi = SARJOR_N; } } else if (g.tus2 & T2_DOLDUR != 0 && o.mermi < SARJOR_N) || (o.mermi == 0 && o.bekle <= 0.0) { o.dolum = 0.0; }
    let cek = t(T_ATES) > 0.0 && o.dolum < 0.0 && o.mermi > 0; o.tetik = (o.tetik + if cek { DT / 0.02 } else { -DT / 0.05 }).clamp(0.0, 1.0); if cek && o.bekle <= 0.0 { o.bekle += ATIS_ARASI; o.mermi -= 1; o.ates = o.ates.wrapping_add(1); o.sekme = (o.sekme + 0.0052).min(0.040); return true; } false
}
/// Atışın yönü: nişangâh + sekme + dağılım. Tohum mermi sayacından gelir; istemci aynı izi hemen çizebilir.
pub fn atis_yonu(o: &Oyuncu) -> V3 { let mut s = (o.ates as u32).wrapping_mul(0x9E37_79B9) ^ 0x5bd1_e995; for _ in 0..2 { zar(&mut s); } let v = o.hiz.yatay().boy(); let d = kar(0.0135, 0.0009, o.nisan) * (1.0 - 0.3 * o.comel) + v * 0.0030 * (1.0 - 0.45 * o.nisan) + if o.yerde { 0.0 } else { 0.05 } + o.sekme * 0.22; let (r, f) = (zar(&mut s).sqrt() * d, zar(&mut s) * TAU); let (sn, cs) = sc(f); let (sy, cy) = sc(o.yaw + r * cs); let (sp, cp) = sc(o.pitch + o.sekme + r * sn); v3(sy * cp, sp, cy * cp) }

// ---------------------------------------------------------------- bit paketleme
pub struct Yaz<'a> { pub b: &'a mut [u8], pub n: usize }
impl Yaz<'_> { #[inline] pub fn bit(&mut self, v: u32, k: u32) { debug_assert!(k == 32 || v < 1 << k, "{v} {k}"); let mut v = v as u64; let mut k = k as usize; while k > 0 { let o = self.n & 7; let al = (8 - o).min(k); let m = (1u64 << al) - 1; if o == 0 { self.b[self.n >> 3] = 0; } self.b[self.n >> 3] |= ((v & m) as u8) << o; v >>= al; self.n += al; k -= al; } }
    /// [a, c] aralığını k bite sığdırır (en yakın).
    #[inline] pub fn ara(&mut self, v: f32, a: f32, c: f32, k: u32) { let m = ((1u32 << k) - 1) as f32; self.bit((kis((v - a) / (c - a)) * m + 0.5) as u32, k) }
    #[inline] pub fn aci(&mut self, v: f32, k: u32) { let m = 1u32 << k; self.bit((((v / TAU).rem_euclid(1.0)) * m as f32 + 0.5) as u32 & (m - 1), k) }
    #[inline] pub fn f(&mut self, v: f32) { self.bit(v.to_bits(), 32) }
    pub fn bayt(&self) -> usize { self.n.div_ceil(8) } }
pub struct Oku<'a> { pub b: &'a [u8], pub n: usize, pub hata: bool }
impl Oku<'_> { #[inline] pub fn bit(&mut self, k: u32) -> u32 { if self.n + k as usize > self.b.len() * 8 { self.hata = true; return 0; } let mut v = 0u64; let mut g = 0; let mut k = k as usize; while k > 0 { let o = self.n & 7; let al = (8 - o).min(k); v |= (((self.b[self.n >> 3] >> o) as u64) & ((1 << al) - 1)) << g; g += al; self.n += al; k -= al; } v as u32 }
    #[inline] pub fn ara(&mut self, a: f32, c: f32, k: u32) -> f32 { a + (c - a) * self.bit(k) as f32 / ((1u32 << k) - 1) as f32 }
    #[inline] pub fn aci(&mut self, k: u32) -> f32 { aci(self.bit(k) as f32 * TAU / (1u32 << k) as f32) }
    #[inline] pub fn f(&mut self) -> f32 { let v = f32::from_bits(self.bit(32)); if v.is_finite() { v } else { self.hata = true; 0.0 } } }

/// Başkasının gördüğü oyuncu: beden durumu + biyolojik durum.
#[derive(Clone, Copy, Debug, PartialEq)] #[repr(C)]
pub struct Gorunum { pub no: u8, pub takim: u8, pub yerde: bool, pub yer: V3, pub hiz: V3, pub yaw: f32, pub pitch: f32, pub comel: f32, pub nisan: f32, pub faz: f32, pub dolum: f32, pub olum: f32, pub tetik: f32, pub can: f32, pub ates: u32, pub nabiz: f32, pub adrenalin: f32, pub spo2: f32, pub laktat: f32, pub kan: f32, pub soluk: f32, pub ter: f32, pub kizar: f32, pub egil: f32, pub kay: bool, /* 0 yok, 1-6: son vurulan bölge + 1 (~125 ms yayımlanır) */ pub vur: u8 }
impl Gorunum { pub const BOS: Gorunum = Gorunum { no: 255, takim: 0, yerde: true, yer: V3::SIFIR, hiz: V3::SIFIR, yaw: 0.0, pitch: 0.0, comel: 0.0, nisan: 0.0, faz: 0.0, dolum: -1.0, olum: -1.0, tetik: 0.0, can: 100.0, ates: 0, nabiz: 65.0, adrenalin: 0.0, spo2: 0.98, laktat: 1.0, kan: 5.0, soluk: 0.0, ter: 0.0, kizar: 0.0, egil: 0.0, kay: false, vur: 0 };
    /// 200 bit = 25 bayt. Konum 1.0 mm, hız 1 cm/s, yön 0.04°, bakış 0.04° adımla.
    pub fn yaz(&self, w: &mut Yaz) {
        let bas = w.n; w.bit(self.no as u32, 6); w.bit(self.takim as u32, 1); w.bit(self.yerde as u32, 1); w.ara(self.yer.x, -32.767, 32.768, 16); w.ara(self.yer.z, -32.767, 32.768, 16); w.ara(self.yer.y, -1.0, 7.191, 13); w.ara(self.hiz.x, -10.24, 10.23, 11); w.ara(self.hiz.z, -10.24, 10.23, 11); w.ara(self.hiz.y, -12.8, 12.75, 8); w.aci(self.yaw, 13); w.ara(self.pitch, -1.5, 1.5, 12);
        w.ara(self.comel, 0.0, 1.0, 5); w.ara(self.nisan, 0.0, 1.0, 5); w.aci(self.faz * TAU, 8); w.bit(if self.olum >= 0.0 { 2 } else if self.dolum >= 0.0 { 1 } else { 0 }, 2); w.ara(if self.olum >= 0.0 { self.olum / 4.0 } else { self.dolum.max(0.0) }, 0.0, 1.0, 7); w.bit((self.tetik > 0.5) as u32, 1); w.ara(self.can, 0.0, 100.0, 7); w.bit(self.ates & 15, 4);
        w.ara(self.nabiz, 0.0, 254.0, 7); w.ara(self.adrenalin, 0.0, 1.0, 6); w.ara(self.spo2, 0.69, 1.0, 5); w.ara(self.laktat, 0.0, 22.0, 6); w.ara(self.kan, 1.9, 5.0, 5); w.aci(self.soluk * TAU, 6); w.ara(self.ter, 0.0, 1.0, 5); w.ara(self.kizar, 0.0, 1.0, 5); w.bit((self.egil.clamp(-1.0, 1.0) * 7.0 + 7.5) as u32, 4); w.bit(self.kay as u32, 1); w.bit(self.vur as u32, 3); debug_assert!(w.n - bas == 200, "{}", w.n - bas);
    }
    pub fn oku(r: &mut Oku) -> Gorunum {
        let bas = r.n; let mut g = Gorunum { no: r.bit(6) as u8, takim: r.bit(1) as u8, yerde: r.bit(1) == 1, ..Gorunum::BOS }; g.yer.x = r.ara(-32.767, 32.768, 16); g.yer.z = r.ara(-32.767, 32.768, 16); g.yer.y = r.ara(-1.0, 7.191, 13); g.hiz.x = r.ara(-10.24, 10.23, 11); g.hiz.z = r.ara(-10.24, 10.23, 11); g.hiz.y = r.ara(-12.8, 12.75, 8); g.yaw = r.aci(13); g.pitch = r.ara(-1.5, 1.5, 12);
        g.comel = r.ara(0.0, 1.0, 5); g.nisan = r.ara(0.0, 1.0, 5); g.faz = r.bit(8) as f32 / 256.0; let e = r.bit(2); let u = r.ara(0.0, 1.0, 7); if e == 2 { g.olum = u * 4.0; } else if e == 1 { g.dolum = u; } g.tetik = r.bit(1) as f32; g.can = r.ara(0.0, 100.0, 7); g.ates = r.bit(4);
        g.nabiz = r.ara(0.0, 254.0, 7); g.adrenalin = r.ara(0.0, 1.0, 6); g.spo2 = r.ara(0.69, 1.0, 5); g.laktat = r.ara(0.0, 22.0, 6); g.kan = r.ara(1.9, 5.0, 5); g.soluk = r.bit(6) as f32 / 64.0; g.ter = r.ara(0.0, 1.0, 5); g.kizar = r.ara(0.0, 1.0, 5); g.egil = (r.bit(4).min(14) as f32 - 7.0) / 7.0; g.kay = r.bit(1) == 1; g.vur = r.bit(3) as u8; r.n = bas + 200; g
    }
    pub fn durum(&self) -> Durum { Durum { yer: self.yer, hiz: self.hiz, yaw: self.yaw, pitch: self.pitch, comel: self.comel, nisan: self.nisan, silah: 1.0, dolum: self.dolum, olum: self.olum, tetik: self.tetik, ates: self.ates, egil: self.egil, kay: self.kay as i32 as f32 } } }

// girdi paketi: [1][en yeni sıra 32][adet 4] + adet × (tuş 16, yaw 16, pitch 14, görüş zamanı 26). Son 8 adım her pakette tekrarlanır: art arda 7 kayıp hissedilmez.
pub const YINELE: usize = 8;
pub fn girdi_yaz(l: &[Girdi], b: &mut [u8]) -> usize { let mut w = Yaz { b, n: 0 }; let n = l.len().min(YINELE); w.bit(1, 8); w.bit(l[l.len() - 1].sira, 32); w.bit(n as u32, 4); for g in &l[l.len() - n..] { w.bit(g.tus as u32 | (g.tus2 as u32) << 8, 16); w.aci(g.yaw, 16); w.ara(g.pitch, -1.5, 1.5, 14); w.bit(((g.gorus * 8.0) as u32) & 0x3ff_ffff, 26); } w.bayt() }
pub fn girdi_oku(b: &[u8], mut f: impl FnMut(Girdi)) -> bool { let mut r = Oku { b, n: 0, hata: false }; if r.bit(8) != 1 { return false; } let s = r.bit(32); let n = r.bit(4); if n == 0 || n as usize > YINELE { return false; } for i in 0..n { let t = r.bit(16); let g = Girdi { sira: s.wrapping_sub(n - 1 - i), tus: t as u8, tus2: (t >> 8) as u8, yaw: r.aci(16), pitch: r.ara(-1.5, 1.5, 14), gorus: r.bit(26) as f32 / 8.0 }; if r.hata { return false; } f(g); } true }
/// Girdiyi ağdan geçmiş gibi yuvarlar: istemci tahmini de yuvarlanmış açıyla yapılır, yoksa sunucuyla ayrışır.
pub fn girdi_yuvarla(g: Girdi) -> Girdi { let mut b = [0u8; 32]; let n = girdi_yaz(&[g], &mut b); let mut o = g; girdi_oku(&b[..n], |x| o = x); o }

// ---------------------------------------------------------------- sunucu odası
#[derive(Clone, Copy)] struct Iz { yer: V3, hiz: V3, yaw: f32, pitch: f32, comel: f32, nisan: f32, faz: f32, egil: f32, kay: f32, sag: bool }
const IZ0: Iz = Iz { yer: V3::SIFIR, hiz: V3::SIFIR, yaw: 0.0, pitch: 0.0, comel: 0.0, nisan: 0.0, faz: 0.0, egil: 0.0, kay: 0.0, sag: false };
#[derive(Clone, Copy)] pub struct Koltuk { pub dolu: bool, pub bot: bool, pub o: Oyuncu, kuyruk: [Girdi; 16], ku: usize, kn: usize, son: Girdi, pub efor: f32, pub nabiz: f32, pub adr: f32, pub tehdit: f32, pub laktat: f32, pub kan: f32, pub ter: f32, pub kizar: f32, pub soluk: f32, isabet: u8, son_bolge: u8, vur: u8, vur_t: f32, bot_t: f32, bot_h: V3, bot_g: f32, bot_r: f32, bot_iz: V3, bot_izt: f32, bot_s: V3, bot_st: f32, bot_y: f32, bot_ara: f32, pub gec: u32, kredi: u8 }
const KOLTUK0: Koltuk = Koltuk { dolu: false, bot: false, o: Oyuncu::BOS, kuyruk: [Girdi { sira: 0, tus: 0, tus2: 0, yaw: 0.0, pitch: 0.0, gorus: 0.0 }; 16], ku: 0, kn: 0, son: Girdi { sira: 0, tus: 0, tus2: 0, yaw: 0.0, pitch: 0.0, gorus: 0.0 }, efor: 0.05, nabiz: 65.0, adr: 0.0, tehdit: 0.0, laktat: 1.0, kan: 5.0, ter: 0.0, kizar: 0.0, soluk: 0.0, isabet: 0, son_bolge: 0, vur: 0, vur_t: 0.0, bot_t: 0.0, bot_h: V3::SIFIR, bot_g: 0.0, bot_r: 0.2, bot_iz: V3::SIFIR, bot_izt: 9.0, bot_s: V3::SIFIR, bot_st: 0.0, bot_y: 0.0, bot_ara: 0.0, gec: 0, kredi: 0 };
/// Bir maç odası. Bellek ayırmaz; binlercesi tek çekirdekte döner (bin/olcum.rs).
pub struct Oda { pub tik: u32, pub k: [Koltuk; ODA], iz: [[Iz; ODA]; GECMIS], zar: u32, /// 0..1 bot becerisi: tepki süresi, dönüş hızı ve nişan hatası bundan gelir
    pub beceri: f32 }
/// Bölge hasarı, BOLGE sırasıyla: baş, boyun, göğüs, karın, kol, bacak. Gövdeye 4 isabet = 276 ms: insan tepkisinden (~220 ms) uzun, vurulan karşılık verebilir.
pub const HASAR: [f32; 6] = [118.0, 60.0, 32.0, 28.0, 20.0, 22.0];
#[derive(Clone, Copy, Debug, PartialEq)] pub struct Vurus { pub kim: usize, pub bolge: u8, pub uzak: f32, pub hasar: f32 }

/// Botun gördüğüne tepki süresi (s): eğitimli insanın görsel tepkisi aralığı.
pub const TEPKI_AZ: f32 = 0.185; pub const TEPKI_COK: f32 = 0.225;
impl Oda {
    pub const fn yeni() -> Oda { Oda { tik: 0, k: [KOLTUK0; ODA], iz: [[IZ0; ODA]; GECMIS], zar: 0x1234_5679, beceri: 0.5 } }
    pub fn gir(&mut self, bot: bool) -> Option<usize> { let i = self.k.iter().position(|k| !k.dolu)?; let ta = (self.k.iter().filter(|k| k.dolu && k.o.takim == 0).count() > self.k.iter().filter(|k| k.dolu && k.o.takim == 1).count()) as u8; self.k[i] = Koltuk { dolu: true, bot, ..KOLTUK0 }; self.k[i].o.takim = ta; self.dog(i); Some(i) }
    pub fn cik(&mut self, i: usize) { self.k[i].dolu = false; }
    fn dog(&mut self, i: usize) { let mut en = (-1.0, V3::SIFIR); for _ in 0..10 { let p = v3((zar(&mut self.zar) - 0.5) * 34.0, 0.0, (zar(&mut self.zar) - 0.5) * 34.0); if KUTULAR.iter().any(|q| p.x > q.a.x - 0.6 && p.x < q.b.x + 0.6 && p.z > q.a.z - 0.6 && p.z < q.b.z + 0.6) { continue; } let u = self.k.iter().enumerate().filter(|(j, k)| *j != i && k.dolu && k.o.olum < 0.0 && k.o.takim != self.k[i].o.takim).map(|(_, k)| (k.o.yer - p).boy()).fold(40.0f32, f32::min); if u > en.0 { en = (u, p); } } let o = &mut self.k[i].o; *o = Oyuncu { yer: en.1, yaw: atan2(-en.1.x, -en.1.z), takim: o.takim, skor: o.skor, oldu: o.oldu, sira: o.sira, ates: o.ates, ..Oyuncu::BOS }; let k = &mut self.k[i]; k.kan = 5.0; }
    /// Ağdan gelen girdi. Sıra geriye gidemez, aynı girdi iki kez işlenmez, kuyruk taşarsa atılır (hız hilesi bu yüzden işe yaramaz: adım başına bir girdi yürür).
    pub fn girdi(&mut self, i: usize, b: &[u8]) -> bool { let k = &mut self.k[i]; girdi_oku(b, |g| { let son = if k.kn > 0 { k.kuyruk[(k.ku + k.kn - 1) & 15].sira } else { k.son.sira }; let ile = g.sira.wrapping_sub(son); if ile == 0 || ile > 1 << 30 && son != 0 || k.kn >= 15 { return; } k.kuyruk[(k.ku + k.kn) & 15] = g; k.kn += 1; }) }
    /// Yeni tur: herkes yeniden doğar, sayılar sıfırlanır; bağlantı ve sıra numaraları sürer (yükleme yok).
    pub fn tur(&mut self) { for i in 0..ODA { if self.k[i].dolu { self.dog(i); let k = &mut self.k[i]; k.o.skor = 0; k.o.oldu = 0; k.bot_g = 0.0; k.bot_izt = 9.0; k.bot_st = 0.0; k.vur = 0; k.vur_t = 0.0; } } }
    /// Skor tablosu paketi: [3][adet] + kişi başına no 6, takım 1, bot 1, vurduğu 8, öldüğü 8 bit. Saniyede 2 kez, durum paketinden ayrı gider.
    pub fn tablo(&self, b: &mut [u8]) -> usize { let mut w = Yaz { b, n: 0 }; w.bit(3, 8); w.bit(self.k.iter().filter(|k| k.dolu).count() as u32, 8); for (i, k) in self.k.iter().enumerate().filter(|(_, k)| k.dolu) { w.bit(i as u32, 6); w.bit(k.o.takim as u32, 1); w.bit(k.bot as u32, 1); w.bit(k.o.skor.min(255) as u32, 8); w.bit(k.o.oldu.min(255) as u32, 8); } w.bayt() }
    /// Tehdidin gözünden gizli, bottan düz yürünerek varılabilen en yakın siper köşesi.
    fn siper(yer: V3, teh: V3) -> Option<V3> {
        let g = teh + V3::Y * 1.6; let mut en = 11.0; let mut s = None;
        for q in KUTULAR[4..].iter().filter(|q| q.b.y > 1.1) { let (cx, cz) = ((q.a.x + q.b.x) * 0.5, (q.a.z + q.b.z) * 0.5); let (hx, hz) = ((q.b.x - q.a.x) * 0.5, (q.b.z - q.a.z) * 0.5); for n in 0..8 { let (ix, iz) = (if n & 1 == 0 { 1.0 } else { -1.0 }, if n & 2 == 0 { 1.0 } else { -1.0 });
            // köşenin 22 cm içi, duvardan 45 cm: başı gizli, yana eğilince açılır
            let p = if n < 4 { v3(cx + ix * (hx + 0.45), 0.0, cz + iz * (hz - 0.22).max(0.0)) } else { v3(cx + ix * (hx - 0.22).max(0.0), 0.0, cz + iz * (hz + 0.45)) };
            if p.x.abs() > KENAR - 0.5 || p.z.abs() > KENAR - 0.5 || KUTULAR.iter().any(|k| p.x > k.a.x - 0.35 && p.x < k.b.x + 0.35 && p.z > k.a.z - 0.35 && p.z < k.b.z + 0.35) { continue; }
            let d = p - yer; let l = d.boy(); if l >= en { continue; } if l > 0.3 && isin_kutu(yer + V3::Y * 0.45, d * (1.0 / l), l) < l - 0.05 { continue; }
            let bas = p + V3::Y * if q.b.y < 1.9 { 1.0 } else { 1.5 }; let e = bas - g; let u = e.boy(); if u < 2.5 || isin_kutu(g, e * (1.0 / u), u) >= u - 0.05 { continue; } en = l; s = Some(p); } } s
    }
    /// Yapay oyuncu. Yalnız önündeki 120 dereceyi görür (ateş altındayken çevresini de), gördüğüne 185-225 ms sonra tepki verir, vurulunca ya da şarjörü bitince sipere geçer ve siperden Q/E ile yana eğilerek bakar.
    fn bot(&mut self, i: usize) -> Girdi {
        let o = self.k[i].o; let g0 = o.goz(); let uyanik = self.k[i].tehdit > 0.6 || self.k[i].bot_g > 0.0; let mut hed = None; let mut en = 32.0;
        for j in 0..ODA { let r = &self.k[j]; if !r.dolu || r.o.olum >= 0.0 || r.o.takim == o.takim { continue; } let e = r.o.yer + V3::Y * 1.25 - g0; let l = e.boy(); if l >= en || (!uyanik && l > 3.0 && aci(atan2(e.x, e.z) - o.yaw).abs() > 1.05) { continue; } let b = r.o.goz() - V3::Y * 0.05 - g0; let bl = b.boy(); let (e, l) = if isin_kutu(g0, e * (1.0 / l), l) >= l - 0.05 { (e, l) } else if isin_kutu(g0, b * (1.0 / bl), bl) >= bl - 0.05 { (b, bl) } else { continue; }; en = l; hed = Some((e, l, r.o.yer)); }
        let zor = 1.0 - self.beceri; let sn = self.tik as f32 * DT; let z = &mut self.zar; let k = &mut self.k[i]; k.bot_t -= DT; k.bot_st -= DT; k.bot_izt += DT; k.bot_ara -= DT; k.bot_y += DT;
        if k.bot_t < 0.0 || (k.bot_h - o.yer).yatay().boy() < 1.0 { k.bot_t = 2.0 + zar(z) * 3.0; k.bot_h = v3((zar(z) - 0.5) * 32.0, 0.0, (zar(z) - 0.5) * 32.0); }
        // görme ve tepki: süre her karşılaşmada yeniden çekilir, beceriye bağlı değildir. 0.3 s'den kısa kayıplar aynı karşılaşma sayılır
        if let Some((_, _, y)) = hed { if k.bot_g <= 0.0 { k.bot_r = TEPKI_AZ + (TEPKI_COK - TEPKI_AZ) * zar(z); } k.bot_g += DT; if k.bot_g >= k.bot_r { k.bot_iz = y; k.bot_izt = 0.0; } } else if k.bot_izt > 0.3 { k.bot_g = 0.0; }
        let gor = hed.is_some() && k.bot_g >= k.bot_r; let iz = k.bot_izt < 6.0;
        let kac = o.dolum >= 0.0 || o.mermi < 6 || (k.vur_t > 0.0 && o.can < 80.0); if kac && iz && k.bot_st <= 0.0 && k.bot_ara <= 0.0 { k.bot_ara = 0.25; if let Some(p) = Oda::siper(o.yer, k.bot_iz) { k.bot_s = p; k.bot_st = 3.6 + 1.6 * zar(z); k.bot_ara = k.bot_st + 2.5; k.bot_y = 0.0; } } if k.bot_izt > 5.0 { k.bot_st = 0.0; }
        let mut g = Girdi { sira: k.son.sira.wrapping_add(1), gorus: self.tik as f32, yaw: o.yaw, pitch: o.pitch, ..Girdi::default() }; let siperde = k.bot_st > 0.0; let su = k.bot_s - o.yer; let vardi = siperde && su.yatay().boy() < 0.30;
        // bakış: hedef, son görülen yer ya da gezi yönü
        let (yh, ph) = if let (true, Some((e, l, _))) = (gor, hed) { (atan2(e.x, e.z) + (0.012 + 0.052 * zor) * sin(sn * 1.9 + i as f32), (e.y / l).clamp(-1.0, 1.0) + (0.010 + 0.036 * zor) * sin(sn * 2.7 + i as f32 * 2.0)) } else if siperde { let e = k.bot_iz + V3::Y * 1.3 - g0; (atan2(e.x, e.z), (e.y / e.boy().max(0.5)).clamp(-0.5, 0.5)) } else { let e = if iz { k.bot_iz - o.yer } else { k.bot_h - o.yer }; if e.yatay().boy() < 1.0 { k.bot_izt = 9.0; } (atan2(e.x, e.z), 0.0) };
        let f = aci(yh - o.yaw); let don = (6.0 - 3.4 * zor) * DT; g.yaw = o.yaw + f.clamp(-don, don); g.pitch = o.pitch + (ph - o.pitch).clamp(-3.0 * DT, 3.0 * DT);
        // yürüyüş: dünya yönünü tuşlara çevirir
        let git = |g: &mut Girdi, d: V3| { let d = d.yatay().birim(); let q = Q::y(o.yaw); let (ile, sol) = (d.ic(q.dn(V3::Z)), d.ic(q.dn(V3::X))); if ile > 0.38 { g.tus |= T_ILERI; } if ile < -0.38 { g.tus |= T_GERI; } if sol > 0.38 { g.tus |= T_SOL; } if sol < -0.38 { g.tus |= T_SAG; } };
        if gor { g.tus |= T_NISAN; if f.abs() < 0.05 && (k.bot_g - k.bot_r) % 0.9 < 0.5 && o.mermi > 0 { g.tus |= T_ATES; } }
        if siperde && !vardi { git(&mut g, su); if !gor && g.tus & T_ILERI != 0 { g.tus2 |= T2_KOS; } k.bot_y = 0.0; }
        else if vardi { if o.mermi < 20 && !gor { g.tus2 |= T2_DOLDUR; } let hazir = o.dolum < 0.0 && o.mermi >= 6; let al = KUTULAR[4..].iter().any(|q| q.b.y < 1.9 && q.b.y > 1.1 && (k.bot_s.x - k.bot_s.x.clamp(q.a.x, q.b.x)).abs() < 0.5 && (k.bot_s.z - k.bot_s.z.clamp(q.a.z, q.b.z)).abs() < 0.5);
            // 1.6 s'lik döngü: 0.7 s gizli, 0.9 s yana eğilip bakar. Alçak siperde gizliyken çömelir
            let bak = hazir && k.bot_y % 1.6 > 0.7; if al && !bak { g.tus |= T_COMEL; } if bak { let h = k.bot_iz + V3::Y * 1.3; let yan = Q::y(o.yaw).dn(V3::X); let acik = |s: f32| { let p = o.yer + V3::Y * 1.6 + yan * (EGIL_GOZ * s); let e = h - p; let l = e.boy(); isin_kutu(p, e * (1.0 / l), l) >= l - 0.1 }; let e_ = o.egil; if gor && e_.abs() > 0.3 { g.tus2 |= if e_ > 0.0 { T2_SOLA } else { T2_SAGA }; } else { let s = if ((k.bot_y / 1.6) as usize + i) % 2 == 0 { 1.0 } else { -1.0 }; if let Some(s) = [s, -s].into_iter().find(|s| acik(*s)) { g.tus2 |= if s > 0.0 { T2_SOLA } else { T2_SAGA }; } else if !al && k.bot_y > 3.0 { k.bot_st = 0.0; } } } }
        else if gor { if k.bot_t % 2.0 > 1.0 { g.tus |= T_SOL; } else { g.tus |= T_SAG; } if i % 3 == 0 { g.tus |= T_COMEL; } }
        else { g.tus |= T_ILERI; if i % 2 == 0 && !iz { g.tus2 |= T2_KOS; } if o.mermi < 12 { g.tus2 |= T2_DOLDUR; } } girdi_yuvarla(g)
    }
    /// Bir sunucu adımı: girdiler, hareket, atışlar, doğmalar, geçmiş.
    pub fn ilerle(&mut self, kv: &Kavramalar, mut olay: impl FnMut(usize, Vurus)) {
        self.tik = self.tik.wrapping_add(1);
        for i in 0..ODA {
            if !self.k[i].dolu { continue; } if self.k[i].bot { let g = self.bot(i); self.k[i].kuyruk[0] = g; self.k[i].ku = 0; self.k[i].kn = 1; }
            // kuyruk boşsa oyuncu bekler ve kredi kazanır; birikince yalnız o kredi kadar çift adım atar. Toplam adım hiçbir zaman geçen süreyi aşmaz
            let k = &mut self.k[i]; let kac = match k.kn { 0 => { k.gec += 1; k.kredi = (k.kredi + 1).min(12); 0 } n if n > 4 && k.kredi > 0 => { k.kredi -= 1; 2 } _ => 1 };
            for _ in 0..kac { let k = &mut self.k[i]; let g = k.kuyruk[k.ku]; k.ku = (k.ku + 1) & 15; k.kn -= 1; k.son = g; if adim(&mut k.o, &g) { if let Some(v) = self.atis(i, g.gorus, kv) { olay(i, v); } } }
            if self.k[i].o.olum > DOGUS_SN { self.dog(i); }
        }
        for k in self.k.iter_mut() { if k.vur_t > 0.0 { k.vur_t -= DT; if k.vur_t <= 0.0 { k.vur = 0; } } }
        let s = (self.tik as usize) & (GECMIS - 1); for i in 0..ODA { let k = &self.k[i]; self.iz[s][i] = Iz { yer: k.o.yer, hiz: k.o.hiz, yaw: k.o.yaw, pitch: k.o.pitch, comel: k.o.comel, nisan: k.o.nisan, faz: k.o.faz, egil: k.o.egil, kay: (k.o.kay > 0.0) as i32 as f32, sag: k.dolu && k.o.olum < 0.0 }; }
        if self.tik % 16 == 0 { for k in self.k.iter_mut().filter(|k| k.dolu) { k.biyo(16.0 * DT); } }
    }
    /// Geri sarma: rakipler, atıcının ekranında gördüğü ana konur; beden aynı kapalı çözümle kurulup 16 kapsüle bakılır.
    fn atis(&mut self, i: usize, gorus: f32, kv: &Kavramalar) -> Option<Vurus> {
        let o = self.k[i].o; let y = atis_yonu(&o); let g = o.goz(); let duvar = isin_kutu(g, y, 80.0); let sim = self.tik as f32 - 1.0; let t = if gorus > sim || sim - gorus > EN_GERI * TIK as f32 { if gorus > sim { sim } else { sim - EN_GERI * TIK as f32 } } else { gorus }; let t = t.max(0.0); let (a, u) = (t.floor(), t - t.floor()); let (s0, s1) = ((a as usize) & (GECMIS - 1), (a as usize + 1).min(sim as usize) & (GECMIS - 1)); let mut en: Option<Vurus> = None; let mut z = Poz::BOS;
        for j in 0..ODA { if j == i || !self.k[j].dolu || self.k[j].o.olum >= 0.0 || self.k[j].o.takim == o.takim { continue; } let (p, q) = (self.iz[s0][j], self.iz[s1][j]); if !p.sag || !q.sag { continue; } let q = if (q.yer - p.yer).boy() > 1.0 { p } else { q }; let yer = p.yer.kar(q.yer, u); let m = yer + V3::Y * 0.9 - g; let tt = m.ic(y); if tt < -1.5 || (m - y * tt).boy() > 1.35 || tt - 1.4 > duvar { continue; }
            let mut df = q.faz - p.faz; if df < -0.5 { df += 1.0; } let mut fz = p.faz + df * u; fz -= fz.floor(); anlik(&Durum { yer, hiz: p.hiz.kar(q.hiz, u), yaw: p.yaw + aci(q.yaw - p.yaw) * u, pitch: kar(p.pitch, q.pitch, u), comel: kar(p.comel, q.comel, u), nisan: kar(p.nisan, q.nisan, u), egil: kar(p.egil, q.egil, u), kay: q.kay, dolum: self.k[j].o.dolum, ..Durum::default() }, fz, kv, &mut z);
            for (n, c) in z.kapsul.iter().enumerate() { let enc = en.map_or(duvar, |e| e.uzak); if let Some(d) = isin_kapsul(g, y, c, enc) { if d < enc { let b = BOLGE[n]; let ham = HASAR[b as usize]; en = Some(Vurus { kim: j, bolge: b, uzak: d, hasar: ham * (1.0 - 0.28 * kis((d - 18.0) / 35.0)) }); } } } }
        self.k[i].adr = self.k[i].adr.max(0.35); let v = en?; let k = &mut self.k[v.kim]; k.o.can -= v.hasar; k.vur = v.bolge + 1; k.vur_t = 0.125; k.tehdit = 1.0; k.kan = (k.kan - v.hasar * 0.006).max(2.0); let ol = k.o.can <= 0.0; if ol { k.o.can = 0.0; k.o.olum = 0.0; k.o.oldu += 1; k.o.dolum = -1.0; } let a = &mut self.k[i]; a.isabet = a.isabet.wrapping_add(1); a.son_bolge = v.bolge; if ol { a.o.skor += 1; } Some(v)
    }
    /// i. oyuncuya giden görüntü paketi. Kendi durumu tam duyarlıkla (uzlaştırma için), ötekiler 25'er bayt.
    pub fn paket(&self, i: usize, b: &mut [u8]) -> usize {
        let k = &self.k[i]; let o = &k.o; let mut w = Yaz { b, n: 0 }; w.bit(2, 8); w.bit(self.tik, 32); w.bit(o.sira, 32); w.bit(i as u32, 6); w.bit(o.takim as u32, 1); w.bit(o.yerde as u32, 1); w.bit(k.kn.min(15) as u32, 4); w.bit(k.isabet as u32 & 15, 4); w.bit(k.son_bolge as u32, 3); w.bit(k.vur as u32, 3); w.bit(0, 2); /* kişi sayısı aşağıda bayt olarak yazılır: başlık bayta hizalı kalmalı */ for v in [o.yer.x, o.yer.y, o.yer.z, o.hiz.x, o.hiz.y, o.hiz.z, o.comel, o.nisan, o.faz, o.dolum, o.olum, o.can, o.bekle, o.sekme, o.tetik, o.egil, o.egil_v, o.kay] { w.f(v); } w.bit(o.mermi as u32, 8); w.bit(o.ates as u32, 16); w.bit(o.skor as u32, 16); w.bit(o.oldu as u32, 16);
        let sig = (b_kalan(&w)) / KISI_BAYT; let n0 = w.n; assert!(n0 % 8 == 0); w.bit(0, 8); let mut n = 0; for (j, r) in self.k.iter().enumerate() { if j != i && r.dolu && n < sig { r.gorunum(j).yaz(&mut w); n += 1; } } w.b[n0 >> 3] = n as u8; w.bayt()
    }
}
fn b_kalan(w: &Yaz) -> usize { w.b.len().min(DATAGRAM) - w.bayt() - 1 }
impl Koltuk {
    pub fn gorunum(&self, no: usize) -> Gorunum { let o = &self.o; Gorunum { no: no as u8, takim: o.takim, yerde: o.yerde, yer: o.yer, hiz: o.hiz, yaw: o.yaw, pitch: o.pitch, comel: o.comel, nisan: o.nisan, faz: o.faz, dolum: o.dolum, olum: o.olum.min(4.0), tetik: o.tetik, can: o.can, ates: o.ates as u32 & 15, nabiz: self.nabiz, adrenalin: self.adr, spo2: 0.98 - 0.05 * kis((self.efor - 0.7) * 3.0), laktat: self.laktat, kan: self.kan, soluk: self.soluk, ter: self.ter, kizar: self.kizar, egil: o.egil, kay: o.kay > 0.0, vur: self.vur } }
    /// Sunucudaki sade fizyoloji (8/s): herkes aynı nabzı görsün diye. Tarayıcı aradaki ince dalgayı kendi çözer.
    fn biyo(&mut self, dt: f32) { let v = self.o.hiz.yatay().boy(); let e = v * v / 26.0; self.efor += (e - self.efor) * yak(dt, 30.0); self.tehdit = (self.tehdit - dt * 0.12).max(0.0); self.adr += (self.tehdit - self.adr) * yak(dt, if self.tehdit > self.adr { 0.6 } else { 12.0 }); let h = (62.0 + self.efor * 122.0 + self.adr * 50.0 + (5.0 - self.kan) * 34.0).clamp(55.0, 205.0); self.nabiz += (h - self.nabiz) * yak(dt, if h > self.nabiz { 5.0 } else { 32.0 }); self.laktat = (self.laktat + (e - 0.6).max(0.0) * 0.12 * dt - (self.laktat - 1.0) * dt / 1558.0).clamp(1.0, 22.0); self.ter += (kis(self.efor * 1.05 + self.adr * 0.2 - 0.1) - self.ter) * yak(dt, 80.0); self.kizar += (kis(self.efor * 0.95) - self.kizar) * yak(dt, 25.0); self.soluk += (13.0 + self.efor * 30.0 + self.adr * 9.0) / 60.0 * dt; self.soluk -= self.soluk.floor(); }
}

// ---------------------------------------------------------------- istemci
pub const HALKA: usize = 256;
#[derive(Clone, Copy)] struct Kare { tik: u32, n: usize, g: [Gorunum; ODA] }
/// İstemci tarafı: kendi oyuncusunu hemen yürütür, sunucu cevabıyla düzeltir; ötekileri iki görüntü arasında gösterir.
pub struct Istemci { pub o: Oyuncu, pub onceki: V3, girdi: [Girdi; HALKA], sonuc: [Oyuncu; HALKA], pub sira: u32, pub hazir: bool, pub no: usize, pub kayma: V3, pub duzeltme: u32, pub son_hata: f32, pub isabet: u32, pub bolge: u8, pub vur: u8, kare: [Kare; 32], kn: usize, pub tik: u32, pub saat: f32, pub gecik: f32, birikim: f32, pub kuyruk: u32, tuk: f32, pub alinan: u32, pub kayip: u32, /// skor tablosu: no 0-5, takım 6, bot 7, vurduğu 8-15, öldüğü 16-23, dolu 24
    pub tab: [u32; ODA] }
impl Istemci {
    pub const fn yeni() -> Istemci { Istemci { o: Oyuncu::BOS, onceki: V3::SIFIR, girdi: [Girdi { sira: 0, tus: 0, tus2: 0, yaw: 0.0, pitch: 0.0, gorus: 0.0 }; HALKA], sonuc: [Oyuncu::BOS; HALKA], sira: 0, hazir: false, no: 0, kayma: V3::SIFIR, duzeltme: 0, son_hata: 0.0, isabet: 0, bolge: 0, vur: 0, kare: [Kare { tik: 0, n: 0, g: [Gorunum::BOS; ODA] }; 32], kn: 0, tik: 0, saat: 0.0, gecik: 6.0, birikim: 0.0, kuyruk: 0, tuk: 1.0, alinan: 0, kayip: 0, tab: [0; ODA] } }
    /// Kare başında: geçen süre kadar adım yürütür. Dönen: üretilen girdi sayısı. Kendi hareketi bu karede görünür (ağ beklenmez).
    pub fn yurut(&mut self, tus: u8, tus2: u8, yaw: f32, pitch: f32, dt: f32) -> u32 {
        self.saat += dt * TIK as f32; self.kayma = self.kayma * (1.0 - yak(dt, 0.07)); if !self.hazir { return 0; } self.birikim += dt * self.tuk; let mut n = 0; while self.birikim >= DT && n < 16 { self.birikim -= DT; n += 1; self.sira = self.sira.wrapping_add(1); let g = girdi_yuvarla(Girdi { sira: self.sira, tus, tus2, yaw, pitch, gorus: (self.saat - self.gecik).max(0.0) }); let k = self.sira as usize & (HALKA - 1); self.girdi[k] = g; self.onceki = self.o.yer; adim(&mut self.o, &g); self.sonuc[k] = self.o; } if n == 16 { self.birikim = 0.0; } n
    }
    /// Çizilecek kendi yeri: son adımdan bu yana geçen süre hızla ileri taşınır, düzeltme payı yumuşatılır.
    pub fn yer(&self) -> V3 { self.o.yer + self.o.hiz.yatay() * self.birikim + self.kayma }
    pub fn girdi_paketi(&self, b: &mut [u8]) -> usize { if self.sira == 0 { return 0; } let n = (self.sira as usize).min(YINELE); let mut l = [Girdi::default(); YINELE]; for (i, x) in l.iter_mut().enumerate().take(n) { *x = self.girdi[(self.sira as usize - (n - 1 - i)) & (HALKA - 1)]; } girdi_yaz(&l[..n], b) }
    /// Sunucu görüntüsü: durumu karşılaştır; ayrıysa düzelt ve henüz onaylanmamış girdileri yeniden oynat.
    pub fn al(&mut self, b: &[u8]) -> bool {
        let mut r = Oku { b, n: 0, hata: false }; let tur = r.bit(8); if tur == 3 { let n = r.bit(8) as usize; let mut t = [0; ODA]; if n > ODA { return false; } for x in t.iter_mut().take(n) { *x = r.bit(24) | 1 << 24; } if r.hata { return false; } self.tab = t; return true; } if tur != 2 { return false; } let tik = r.bit(32); let onay = r.bit(32); let no = r.bit(6) as usize; let takim = r.bit(1) as u8; let yerde = r.bit(1) == 1; let kuy = r.bit(4); let isa = r.bit(4); let bol = r.bit(3) as u8; let vur = r.bit(3) as u8; r.bit(2); let mut f = [0.0; 18]; for x in f.iter_mut() { *x = r.f(); } let s = Oyuncu { yer: v3(f[0], f[1], f[2]), hiz: v3(f[3], f[4], f[5]), comel: f[6], nisan: f[7], faz: f[8], dolum: f[9], olum: f[10], can: f[11], bekle: f[12], sekme: f[13], tetik: f[14], egil: f[15], egil_v: f[16], kay: f[17], mermi: r.bit(8) as u16, ates: r.bit(16) as u16, skor: r.bit(16) as u16, oldu: r.bit(16) as u16, yerde, takim, sira: onay, yaw: 0.0, pitch: 0.0 }; let n = r.bit(8) as usize; if r.hata || n > ODA { return false; }
        if self.alinan > 0 && tik <= self.tik { return true; } // eski paket: sıra dışı geldi, atılır
        if self.alinan > 0 { self.kayip += (tik - self.tik).saturating_sub(YAYIN) / YAYIN; } self.alinan += 1; self.tik = tik; self.no = no; self.isabet = self.isabet.wrapping_add((isa.wrapping_sub(self.isabet)) & 15); self.bolge = bol; self.vur = vur;
        let q = self.kn & 31; self.kare[q].tik = tik; self.kare[q].n = n; for j in 0..n { self.kare[q].g[j] = Gorunum::oku(&mut r); } if r.hata { return false; } self.kn += 1;
        // saat: sunucu zamanına yavaşça kilitlenir, sıçramada hemen oturur. Kuyruk 2-3 girdide tutulur (çok az hızlan/yavaşla).
        let fark = tik as f32 - self.saat; if fark.abs() > 24.0 { self.saat = tik as f32; } else { self.saat += fark * 0.05; } let g = fark.abs() * 1.6 + 2.0 + YAYIN as f32 * 1.5; self.gecik += (g.clamp(4.0, 20.0) - self.gecik) * if g > self.gecik { 0.2 } else { 0.01 }; self.kuyruk = kuy; self.tuk = if kuy < 2 { 1.015 } else if kuy > 4 { 0.985 } else { 1.0 };
        if !self.hazir { self.hazir = true; self.o = s; self.o.yaw = atan2(-s.yer.x, -s.yer.z); self.sira = onay; return true; }
        let bas = self.sonuc[onay as usize & (HALKA - 1)]; if self.sira.wrapping_sub(onay) >= HALKA as u32 { self.o = Oyuncu { yaw: self.o.yaw, pitch: self.o.pitch, ..s }; return true; }
        let mut t = s; t.yaw = bas.yaw; t.pitch = bas.pitch; if bas.sira == onay && t == bas { return true; }
        // ayrışma: sunucu haklı
        let once = self.o.yer; self.son_hata = if bas.sira == onay { (s.yer - bas.yer).boy() } else { 0.0 }; if self.son_hata > 0.001 && onay != 0 { self.duzeltme += 1; } self.sonuc[onay as usize & (HALKA - 1)] = t; let mut i = onay; while i != self.sira { i = i.wrapping_add(1); let g = self.girdi[i as usize & (HALKA - 1)]; adim(&mut t, &g); self.sonuc[i as usize & (HALKA - 1)] = t; } self.o = t; let k = self.kayma + (once - t.yer); self.kayma = if k.boy() > 1.0 { V3::SIFIR } else { k }; true
    }
    /// Öteki oyuncular, (saat - gecik) anında. Dönen: kişi sayısı.
    pub fn digerleri(&self, c: &mut [Gorunum; ODA]) -> usize {
        if self.kn == 0 { return 0; } let t = self.saat - self.gecik; let ad = self.kn.min(32); let al = |i: usize| &self.kare[(self.kn - 1 - i) & 31]; let mut i = 0; while i + 1 < ad && al(i).tik as f32 > t { i += 1; } let a = al(i); let b = if i > 0 { al(i - 1) } else { a }; let ar = (b.tik - a.tik) as f32; let u = if ar > 0.0 { kis((t - a.tik as f32) / ar) } else { 0.0 }; let ile = if i == 0 { (t - a.tik as f32).clamp(0.0, 12.0) * DT } else { 0.0 };
        for j in 0..b.n { let q = b.g[j]; let mut o = q; if let Some(p) = a.g[..a.n].iter().find(|p| p.no == q.no) { if (p.yer - q.yer).boy() < 2.0 { o.yer = p.yer.kar(q.yer, u) + q.hiz.yatay() * ile; o.hiz = p.hiz.kar(q.hiz, u); o.yaw = p.yaw + aci(q.yaw - p.yaw) * u; o.pitch = kar(p.pitch, q.pitch, u); o.comel = kar(p.comel, q.comel, u); o.nisan = kar(p.nisan, q.nisan, u); o.egil = kar(p.egil, q.egil, u); let mut d = q.faz - p.faz; if d < -0.5 { d += 1.0; } if d > 0.5 { d -= 1.0; } o.faz = (p.faz + d * u).rem_euclid(1.0); if p.dolum >= 0.0 && q.dolum >= p.dolum { o.dolum = kar(p.dolum, q.dolum, u); } if p.olum >= 0.0 && q.olum >= p.olum { o.olum = kar(p.olum, q.olum, u); } } } c[j] = o; } b.n
    }
}

#[cfg(test)]
mod tests {
    use super::*; use std::collections::VecDeque;
    fn rasgele(t: &mut u32) -> Gorunum { let mut r = |a: f32, b: f32| kar(a, b, zar(t)); let e = r(0.0, 3.0) as u32; Gorunum { no: r(0.0, 31.9) as u8, takim: r(0.0, 1.99) as u8, yerde: r(0.0, 1.0) > 0.5, yer: v3(r(-32.0, 32.0), r(0.0, 7.0), r(-32.0, 32.0)), hiz: v3(r(-9.0, 9.0), r(-12.0, 12.0), r(-9.0, 9.0)), yaw: r(-3.14, 3.14), pitch: r(-1.45, 1.45), comel: r(0.0, 1.0), nisan: r(0.0, 1.0), faz: r(0.0, 0.99), dolum: if e == 1 { r(0.0, 1.0) } else { -1.0 }, olum: if e == 2 { r(0.0, 4.0) } else { -1.0 }, tetik: (r(0.0, 1.0) > 0.5) as i32 as f32, can: r(0.0, 100.0), ates: r(0.0, 15.9) as u32, nabiz: r(0.0, 205.0), adrenalin: r(0.0, 1.0), spo2: r(0.7, 1.0), laktat: r(0.5, 22.0), kan: r(2.0, 5.0), soluk: r(0.0, 0.98), ter: r(0.0, 1.0), kizar: r(0.0, 1.0), egil: r(-1.0, 1.0), kay: r(0.0, 1.0) > 0.5, vur: r(0.0, 6.9) as u8 } }
    #[test] fn oldurme_suresi_refleksten_uzun() { for h in &HASAR[2..4] { let n = (100.0 / h).ceil(); let t = (n - 1.0) * ATIS_ARASI; assert!((0.25..0.45).contains(&t), "{h} {t}"); } }
    #[test] fn otuz_iki_bayt_alti() { let mut t = 5; let mut e = [0f32; 6]; for _ in 0..200_000 { let g = rasgele(&mut t); let mut b = [0xAAu8; 40]; let n = { let mut w = Yaz { b: &mut b, n: 0 }; g.yaz(&mut w); w.bayt() }; assert_eq!(n, KISI_BAYT); let q = Gorunum::oku(&mut Oku { b: &b[..n], n: 0, hata: false }); assert!((q.egil - g.egil).abs() < 0.073 && Gorunum { egil: 0.0, ..g }.egil == 0.0); assert_eq!((q.kay, q.vur), (g.kay, g.vur)); assert_eq!((q.no, q.takim, q.yerde, q.ates, q.dolum >= 0.0, q.olum >= 0.0), (g.no, g.takim, g.yerde, g.ates, g.dolum >= 0.0, g.olum >= 0.0)); e[0] = e[0].max((q.yer - g.yer).boy()); e[1] = e[1].max((q.hiz - g.hiz).yatay().boy()); e[2] = e[2].max(aci(q.yaw - g.yaw).abs()); e[3] = e[3].max((q.pitch - g.pitch).abs()); e[4] = e[4].max((q.nabiz - g.nabiz).abs()); e[5] = e[5].max((q.laktat - g.laktat).abs()); } println!("kişi başı {KISI_BAYT} bayt; en büyük hata: yer {:.2} mm, hız {:.1} cm/s, yön {:.3}°, bakış {:.3}°, nabız {:.1}, laktat {:.2}", e[0] * 1e3, e[1] * 100.0, e[2] * 57.3, e[3] * 57.3, e[4], e[5]); assert!(KISI_BAYT < 32 && e[0] < 0.002 && e[2] < 0.0005); }
    #[test] fn bozuk_paket() { let mut t = 9u32; let kv = Kavramalar::kur(); let mut o = Box::new(Oda::yeni()); o.gir(false); let mut c = Box::new(Istemci::yeni()); for _ in 0..200_000 { let n = (zar(&mut t) * 60.0) as usize; let b: Vec<u8> = (0..n).map(|i| if i == 0 { 1 + (zar(&mut t) * 2.0) as u8 } else { (zar(&mut t) * 256.0) as u8 }).collect(); o.girdi(0, &b); c.al(&b); } for _ in 0..50 { o.ilerle(&kv, |_, _| {}); } let p = o.k[0].o.yer; assert!(p.x.is_finite() && p.boy() < 60.0); }
    /// Gecikme (gidiş-dönüş 120 ms ± 20) ve %10 kayıpta: tahmin sunucuyla milimetrik örtüşmeli.
    #[test] fn tahmin_ve_uzlastirma() {
        for (gec, kay) in [(0usize, 0.0f32), (8, 0.0), (8, 0.10), (13, 0.25)] {
            let kv = Kavramalar::kur(); let mut s = Box::new(Oda::yeni()); let i = s.gir(false).unwrap(); let mut c = Box::new(Istemci::yeni()); let (mut gid, mut gel): (VecDeque<(usize, Vec<u8>)>, VecDeque<(usize, Vec<u8>)>) = Default::default(); let mut t = 77u32; let mut b = [0u8; 1400]; let mut enb = 0f32; let mut hepsi = 0; for k in 0..128 * 30 { let u = k as f32 * DT; let tus = [T_ILERI, T_ILERI | T_SOL, T_SAG, T_ILERI | T_ZIPLA, T_GERI | T_COMEL, 0][(u * 1.7) as usize % 6]; c.yurut(tus, (u as u8 / 5) & 1, u * 0.8, 0.2 * sin(u), DT); let n = c.girdi_paketi(&mut b); if n > 0 && zar(&mut t) >= kay { gid.push_back((k + gec + (zar(&mut t) * gec as f32 * 0.3) as usize, b[..n].to_vec())); } while gid.front().is_some_and(|x| x.0 <= k) { let p = gid.pop_front().unwrap(); s.girdi(i, &p.1); } s.ilerle(&kv, |_, _| {}); if s.tik % YAYIN == 0 { let n = s.paket(i, &mut b); if zar(&mut t) >= kay { gel.push_back((k + gec + (zar(&mut t) * gec as f32 * 0.3) as usize, b[..n].to_vec())); } } while gel.front().is_some_and(|x| x.0 <= k) { let p = gel.pop_front().unwrap(); c.al(&p.1); hepsi += 1; } if k > 256 { enb = enb.max(c.kayma.boy()); } }
            println!("tek yön {:.0} ms, kayıp %{:.0}: {hepsi} görüntü, düzeltme {}, ekranda en büyük kayma {:.2} mm", gec as f32 * DT * 1e3, kay * 100.0, c.duzeltme, enb * 1e3); assert!(hepsi > 1000); if kay <= 0.10 { assert!(enb < 0.02, "{enb}"); } }
    }
    /// Yanlardan 5 m/s geçen hedefe, 100 ms geride gören atıcı tam nişan alır: geri sarma varsa vurmalı, yoksa kaçırmalı.
    #[test] fn geri_sarma() { let kv = Kavramalar::kur(); let dene = |sar: bool| { let mut vur = 0; for d in 0..60 { let mut s = Box::new(Oda::yeni()); let a = s.gir(false).unwrap(); let h = s.gir(false).unwrap(); s.k[a].o.yer = v3(-8.0, 0.0, -16.0); s.k[h].o.yer = v3(-14.0 + d as f32 * 0.02, 0.0, -8.0); let mut ma = 0; let mut mh = 0; let mut b = [0u8; 64]; for _ in 0..70 { mh += 1; let g = Girdi { sira: mh, tus: T_ILERI, tus2: T2_KOS, yaw: PI * 0.5, ..Girdi::default() }; let n = girdi_yaz(&[g], &mut b); s.girdi(h, &b[..n]); ma += 1; let g = Girdi { sira: ma, tus: T_NISAN, ..Girdi::default() }; let n = girdi_yaz(&[g], &mut b); s.girdi(a, &b[..n]); s.ilerle(&kv, |_, _| {}); } let gor = s.tik as f32 - 13.0; let p = s.iz[(gor as usize) & (GECMIS - 1)][h].yer + V3::Y * 1.25; let e = p - s.k[a].o.goz(); let g = Girdi { sira: ma + 1, tus: T_ATES | T_NISAN, yaw: atan2(e.x, e.z), pitch: atan2(e.y, e.yatay().boy()), gorus: if sar { gor } else { s.tik as f32 }, ..Girdi::default() }; let n = girdi_yaz(&[g], &mut b); s.girdi(a, &b[..n]); s.ilerle(&kv, |_, _| vur += 1); } vur }; let (v, y) = (dene(true), dene(false)); println!("5.6 m/s koşan hedef, 100 ms gecikme: geri sarma açık {v}/60, kapalı {y}/60"); assert!(v >= 55 && y <= 12); }
    #[test] fn hiz_hilesi() { let kv = Kavramalar::kur(); let mut s = Box::new(Oda::yeni()); let i = s.gir(false).unwrap(); s.k[i].o.yer = v3(-17.0, 0.0, -17.0); let p0 = s.k[i].o.yer; let mut b = [0u8; 200]; let mut n = 0; for _ in 0..256 { for _ in 0..10 { let l: Vec<Girdi> = (0..8).map(|_| { n += 1; Girdi { sira: n, tus: T_ILERI, tus2: T2_KOS, yaw: 0.0, ..Girdi::default() } }).collect(); let k = girdi_yaz(&l, &mut b); s.girdi(i, &b[..k]); } s.ilerle(&kv, |_, _| {}); } let v = (s.k[i].o.yer - p0).boy() / 2.0; println!("80 kat fazla girdi yollayan istemcinin ortalama hızı {v:.2} m/s (sınır {:.2})", HIZ_KOS); assert!(v <= HIZ_KOS + 0.05); }
    #[test] fn bot_maci() { let kv = Kavramalar::kur(); let mut s = Box::new(Oda::yeni()); for _ in 0..10 { s.gir(true); } let mut v = 0; for _ in 0..128 * 60 { s.ilerle(&kv, |_, _| v += 1); for k in s.k.iter().filter(|k| k.dolu) { assert!(k.o.yer.x.abs() < KENAR && k.o.yer.z.abs() < KENAR && k.o.yer.y > -0.01); } } let ol: u16 = s.k.iter().map(|k| k.o.oldu).sum(); println!("1 dk 5v5 bot: {v} isabet, {ol} ölüm"); assert!(ol > 3); }
    /// Eğilme taşmaz, ~0.32 s'de oturur; duvar dibinde kafa duvara girmez.
    #[test] fn egilme() { let mut o = Oyuncu { yer: v3(0.0, 0.0, 14.0), ..Oyuncu::BOS }; let mut t95 = 0.0; let mut enb = 0f32; for i in 1..128 { adim(&mut o, &Girdi { sira: i, tus2: T2_SOLA, ..Girdi::default() }); enb = enb.max(o.egil); if o.egil < 0.95 { t95 = i as f32 * DT; } } println!("eğilme: %95 {t95:.3} s, en çok {enb:.3}, göz yana {:.0} mm", o.goz().x * 1e3); assert!(enb < 1.002 && (0.2..0.4).contains(&t95) && o.goz().x > 0.13); let mut o = Oyuncu { yer: v3(19.7, 0.0, 8.0), ..Oyuncu::BOS }; for i in 1..128 { adim(&mut o, &Girdi { sira: i, tus2: T2_SOLA, ..Girdi::default() }); } println!("duvara 30 cm: eğilme {:.2}, göz x {:.2} (duvar 20.00)", o.egil, o.goz().x); assert!(o.goz().x < 19.9); }
    /// Kayma koşuda başlar, yaklaşık 3-4 m sürer, dinlenmeden yinelenemez; yürürken çömelmek kaydırmaz.
    #[test] fn kayma() { let mut o = Oyuncu { yer: v3(-17.0, 0.0, -18.0), ..Oyuncu::BOS }; let mut n = 0; let mut ko = |o: &mut Oyuncu, tus: u8, tus2: u8, k: u32| for _ in 0..k { n += 1; adim(o, &Girdi { sira: n, tus, tus2, ..Girdi::default() }); }; ko(&mut o, T_ILERI | T_COMEL, 0, 64); assert!(o.kay == 0.0); ko(&mut o, 0, 0, 64); ko(&mut o, T_ILERI, T2_KOS, 100); let p = o.yer; ko(&mut o, T_ILERI | T_COMEL, T2_KOS, 1); assert!(o.kay > 0.0); let mut enh = 0f32; let mut k = 0; while o.kay > 0.0 { ko(&mut o, T_ILERI | T_COMEL, T2_KOS, 1); enh = enh.max(o.hiz.boy()); k += 1; } let u = (o.yer - p).boy(); println!("kayma: {:.2} s, {u:.2} m, en çok {enh:.1} m/s", k as f32 * DT); assert!((2.5..5.0).contains(&u) && enh <= KAY_HIZ + 0.1); ko(&mut o, T_ILERI, T2_KOS, 40); ko(&mut o, T_ILERI | T_COMEL, T2_KOS, 1); assert!(o.kay <= 0.0); }
    /// Merminin çıktığı göz ile çizilen gövdenin gözü birbirini tutmalı: nişansız iki gözün ortası, nişanda sağ göz.
    #[test] fn goz_bedende() { use crate::iskelet::*; let kv = Kavramalar::kur(); let mut z = Poz::BOS; let mut kot = 0; for n in [0.0, 1.0] { for (ad, e, c, k) in [("dik", 0.0, 0.0, 0.0), ("sola", 1.0, 0.0, 0.0), ("sağa", -1.0, 0.0, 0.0), ("çömelik", 0.0, 1.0, 0.0), ("çömelik sola", 1.0, 1.0, 0.0), ("çömelik sağa", -1.0, 1.0, 0.0), ("kayma", 0.0, 1.0, 0.4)] { let o = Oyuncu { egil: e, comel: c, kay: k, nisan: if k > 0.0 { 0.0 } else { n }, hiz: if k > 0.0 { v3(0.0, 0.0, 5.0) } else { V3::SIFIR }, ..Oyuncu::BOS }; anlik(&o.durum(), 0.0, &kv, &mut z); let x = if o.nisan > 0.0 { GOZ[1][0] } else { 0.0 }; let g = z.p[HEAD] + z.q[HEAD].dn(v3(x, GOZ[0][1], GOZ[0][2]) - V3::d(BAS[HEAD])); let f = g - o.goz(); println!("nişan {} {ad}: model {:.3} {:.3} {:.3}, kural {:.3} {:.3}, fark yana {:.0} yukarı {:.0} mm", o.nisan, g.x, g.y, g.z, o.goz().x, o.goz().y, f.x * 1e3, f.y * 1e3); if f.x.abs() > 0.055 || f.y.abs() > 0.08 { kot += 1; } } } assert_eq!(kot, 0); }
    /// Görüntü paketi gidiş dönüşte eksiksiz: sayaçlar, vuruş bilgisi ve öteki dokuz kişi.
    #[test] fn bot_tepki() { // görüş alanına giren rakibe ilk tepki (nişan alma) 185-225 ms; daha önce hiçbir tepki yok
        let kv = Kavramalar::kur(); let (mut az, mut cok) = (9f32, 0f32); for d in 0..60u32 { let mut s = Box::new(Oda::yeni()); s.zar = 77 + d * 977; s.beceri = (d % 3) as f32 * 0.5; let a = s.gir(true).unwrap(); let h = s.gir(false).unwrap(); s.k[a].o.yer = v3(12.0, 0.0, -17.0); s.k[a].o.yaw = -PI * 0.5; s.k[a].bot_h = v3(-12.0, 0.0, -17.0); s.k[a].bot_t = 9.0; s.k[h].o.yer = v3(0.0, 0.0, -17.0); let mut t = 0; while s.k[a].son.tus & T_NISAN == 0 { t += 1; s.ilerle(&kv, |_, _| {}); assert!(t < 64); } let t = t as f32 * DT; az = az.min(t); cok = cok.max(t); } println!("bot tepkisi {:.0}-{:.0} ms", az * 1e3, cok * 1e3); assert!(az >= TEPKI_AZ - DT && cok <= TEPKI_COK + DT); }
    #[test] fn bot_siper() { // 5v5, 2 dk: botlar siper kullanır, siperden iki yana eğilir, takılıp kalmaz
        let kv = Kavramalar::kur(); let mut s = Box::new(Oda::yeni()); for _ in 0..10 { s.gir(true); } let (mut sip, mut sol, mut sag, mut top, mut egat) = (0, 0, 0, 0, 0); for _ in 0..128 * 120 { s.ilerle(&kv, |_, _| {}); for k in s.k.iter().filter(|k| k.dolu && k.o.olum < 0.0) { top += 1; if k.bot_st > 0.0 { sip += 1; } if k.son.tus2 & T2_SOLA != 0 { sol += 1; } if k.son.tus2 & T2_SAGA != 0 { sag += 1; } if k.o.egil.abs() > 0.5 && k.son.tus & T_ATES != 0 { egat += 1; } } } let y = |n: i32| n as f32 * 100.0 / top as f32; println!("siperde %{:.1}, sola eğik %{:.1}, sağa eğik %{:.1}, eğikken ateş %{:.2}", y(sip), y(sol), y(sag), y(egat)); assert!(y(sip) > 5.0 && y(sip) < 70.0 && sol > 100 && sag > 100 && egat > 20); }
    #[test] fn tur_ve_tablo() { let kv = Kavramalar::kur(); let mut s = Box::new(Oda::yeni()); for i in 0..10 { s.gir(i > 0); } for _ in 0..128 * 40 { s.ilerle(&kv, |_, _| {}); } let mut b = [0u8; 256]; let n = s.tablo(&mut b); let mut c = Box::new(Istemci::yeni()); assert!(c.al(&b[..n])); let mut top = 0; for t in c.tab.iter().filter(|t| **t >> 24 == 1) { let k = &s.k[(t & 63) as usize]; assert_eq!(((t >> 6 & 1) as u8, t >> 7 & 1 == 1, (t >> 8 & 255) as u16, (t >> 16 & 255) as u16), (k.o.takim, k.bot, k.o.skor, k.o.oldu)); top += 1; } assert_eq!(top, 10); println!("tablo {n} bayt"); s.tur(); assert!(s.k.iter().filter(|k| k.dolu).all(|k| k.o.skor == 0 && k.o.oldu == 0 && k.o.can == 100.0 && k.o.olum < 0.0)); }
    #[test] fn paket_gidis_donus() { let mut s = Box::new(Oda::yeni()); for _ in 0..10 { s.gir(false); } for (j, k) in s.k.iter_mut().enumerate().take(10) { k.o.yer = v3(j as f32, 0.0, -(j as f32)); } s.tik = 40; let k = &mut s.k[3]; k.o.oldu = 7; k.o.skor = 12; k.o.ates = 513; k.o.mermi = 21; k.o.egil = -0.5; k.isabet = 5; k.son_bolge = 0; k.vur = 3; let mut b = [0u8; 1200]; let n = s.paket(3, &mut b); let mut c = Box::new(Istemci::yeni()); assert!(c.al(&b[..n])); let q = &c.kare[c.kn as usize - 1 & 31]; println!("paket {n} bayt, {} kişi", q.n); assert_eq!((c.o.oldu, c.o.skor, c.o.ates, c.o.mermi, c.isabet, c.bolge, c.vur, q.n), (7, 12, 513, 21, 5, 0, 3, 9)); for g in &q.g[..q.n] { assert!((g.yer.x - g.no as f32).abs() < 0.002 && (g.yer.z + g.no as f32).abs() < 0.002); } }
    /// Duran hedefin göğsüne nişan: gözden bakılan yer vurulur; dik, eğilmiş ve seri atışta.
    #[test] fn nisan_dogru() { let kv = Kavramalar::kur(); for (ad, eg, seri, telafi, alt) in [("tek tek, dik", 0u8, false, false, 95), ("tek tek, sola", T2_SOLA, false, false, 95), ("tek tek, sağa", T2_SAGA, false, false, 95), ("seri, telafili", 0, true, true, 70), ("seri, telafisiz", 0, true, false, 0)] { let mut s = Box::new(Oda::yeni()); let a = s.gir(false).unwrap(); let h = s.gir(false).unwrap(); let (mut at, mut vur, mut n) = (0, 0, 0); for t in 0..128 * 12 { s.k[a].o.yer = v3(12.0, 0.0, -17.0); s.k[h].o.yer = v3(-3.0, 0.0, -17.0); s.k[h].o.can = 100.0; s.k[a].o.can = 100.0; s.k[a].o.mermi = 30; n += 1; let e = v3(-3.0, 1.25, -17.0) - s.k[a].o.goz(); let te = if telafi { s.k[a].o.sekme } else { 0.0 }; let g = Girdi { sira: n, tus: T_NISAN | if t > 64 && (seri || t % 90 == 0) { T_ATES } else { 0 }, tus2: eg, yaw: atan2(e.x, e.z), pitch: e.y / e.boy() - te, gorus: s.tik as f32 - 1.0, ..Girdi::default() }; let mut b = [0u8; 64]; let l = girdi_yaz(&[g], &mut b); s.girdi(a, &b[..l]); let o0 = s.k[a].o.ates; s.ilerle(&kv, |_, _| vur += 1); at += s.k[a].o.ates.wrapping_sub(o0) as i32; } println!("{ad}: {at} atış, {vur} isabet (%{:.0})", vur as f32 * 100.0 / at.max(1) as f32); assert!(at > 10 && vur * 100 >= at * alt); } }
}
