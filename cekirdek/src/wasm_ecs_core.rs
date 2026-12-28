//! Bellek ve iş parçacığı çekirdeği. Bütün oyun durumu tek, sabit, hizalı bir bloktadır: ayırma yok, çöp yok.
//! Tarayıcı bu belleği SharedArrayBuffer olarak görür; kemik paleti JS'e kopyalanmadan doğrudan GPU tamponuna yazılır.
//!
//! İş dağıtımı: ana iş parçacığı kareyi açar, işçiler atomik sayaçtan 4'er kişilik parça çeker. Ana iş parçacığı da parça
//! çeker (beklemez), bu yüzden işçi yoksa ya da geç uyanırsa kare yine tamamlanır ve bir kare gecikme eklenmez.
use crate::anatomical_ik_physics::*;
use crate::biological_nervous_system::Biyo;
use crate::mat::*;
use crate::netcode_sync::*;
use core::sync::atomic::{AtomicI32, AtomicU32, Ordering::*};

pub const EN: usize = 256;              // en çok kişi (4'ün katı)
pub const KUMAS_KISI: usize = 6;        // kumaşı GPU'da benzetilen en yakın kişi sayısı

/// Kişi başına GPU kaydı: 224 bayt. WGSL'deki `Kisi` ile alan alan aynı (tests::yerlesim denetler).
#[derive(Clone, Copy)]
#[repr(C, align(16))]
pub struct KisiGpu {
    pub yer: V3, pub kumas: f32,                 // kumas: benzetim yuvası, yoksa -1
    pub sakkad: [f32; 4],                        // eski yaw,pitch -> yeni yaw,pitch (radyan, başa göre)
    pub sakkad_t: f32, pub bebek: f32, pub ten: f32, pub takim: f32,
    pub kizar: f32, pub solgun: f32, pub ter: f32, pub nabiz_dalga: f32,
    pub kas: [f32; 16],                          // yüz kasları (insan.bin sırası)
    pub kavrama: [f32; 4],                       // parmak ezilmesi için: kuvvet, spo2, isabet parlaması, görünürlük (1: kendi başını gizle, -1: çizme)
    pub silah: [f32; 4],                         // namlu ucu (dünya) ve alev
    pub sac: [f32; 4],                           // saç ucunun salınımı (dünya, m); w: başın gövdeye göre dönüklüğü (rad, + sola)
    pub yuk: [[f32; 4]; 3],                      // donanımın salınımı (dünya, m): yelek ve cepler, kemer ve kılıf, sırt çantası
}
/// GPU'ya giden kare: hepsi art arda, tek writeBuffer ile gider.
#[repr(C, align(64))]
pub struct Kare { pub palet: [[Dq; KEMIK]; EN], pub kisi: [KisiGpu; EN], pub kapsul: [[Kapsul; NKAP]; EN], pub kavrama: [[Kapsul; 3]; EN] }
/// Ana iş parçacığının yazdığı girdi ve okuduğu özet (JS sayı dizisi olarak görür).
#[repr(C, align(64))]
pub struct Yuz { pub girdi: [f32; 16], pub cikti: [f32; 80], pub olay: [[f32; 6]; 32], pub ag: [u8; 2048] }

#[repr(C, align(64))]
pub struct Dunya {
    pub kare: Kare, pub biyo: Biyo, pub yuz: Yuz, pub durum: [Durum; EN], pub beden: [Beden; EN], pub gor: [f32; EN], pub kas: [[f32; 16]; EN],
    pub n: usize, pub no: u32, pub t: f32, pub dt: f32, pub istemci: Istemci, pub oda: Oda, pub oda_no: usize, pub kv: Kavramalar, pub kalabalik: usize, pub poz: Poz, pub kipkur: bool, pub kam: V3, pub iz: [Iz1; ODA + 1],
}
/// Ses ve geri bildirim olaylarını bulmak için kişinin önceki karesi.
#[derive(Clone, Copy)] pub struct Iz1 { ates: u32, basili: [bool; 2], dolum: bool, olu: bool, vur: u8, kay: bool, var: bool }
/// Önbellek satırı başına bir sayaç: iki çekirdek aynı satıra yazıp birbirini yavaşlatmasın.
#[repr(align(64))] struct A32(AtomicU32);
#[repr(align(64))] struct AI(AtomicI32);
static IS: A32 = A32(AtomicU32::new(0));     // sıradaki parça
static BITEN: A32 = A32(AtomicU32::new(0));  // biten parça
static SON: A32 = A32(AtomicU32::new(0));    // bu karedeki parça sayısı
static NOBET: AI = AI(AtomicI32::new(0));    // kare numarası: işçiler bunda uyur
static ISCI: A32 = A32(AtomicU32::new(0));   // çalışan işçi sayısı
static YARDIM: A32 = A32(AtomicU32::new(0)); // işçilerin bitirdiği parça (ölçüm)

static mut D: core::mem::MaybeUninit<Dunya> = core::mem::MaybeUninit::zeroed();
#[inline(always)] fn dunya() -> *mut Dunya { unsafe { D.as_mut_ptr() } }

/// Parmakların hazır tablodan geldiği uzaklık (m): burada el ~12 piksel.
pub const PARMAK_UZ: f32 = 6.0;
/// Seyrek çözüm (ekran payına göre güncelleme sıklığı): bu uzaklıktan ötede ve kare bundan kısaysa uzuvlar iki karede bir (en az 40 Hz).
pub const SEYREK_UZ: f32 = 12.0; pub const SEYREK_DT: f32 = 0.0125;
/// Bir parça: 4 kişi. Farklı parçalar farklı kişilere yazar; paylaşılan alanlar (kv, dt) kare boyunca yalnız okunur.
unsafe fn parca(w: *mut Dunya, p: usize) {
    unsafe {
        let i0 = p * 4; let dt = (*w).dt; (*w).biyo.ilerlet4(i0, dt); let kv = &(*w).kv; let mut z = Poz::BOS;
        for i in i0..(i0 + 4).min((*w).n) {
            let d = &(*w).durum[i]; let s = &mut (*w).beden[i]; let b = &(*w).biyo; let uy = b.adrenalin[i]; let u2 = (d.yer - (*w).kam).yatay(); let u2 = u2.ic(u2); s.uzak = i > 0 && u2 > PARMAK_UZ * PARMAK_UZ; ilerlet(d, s, &zemin, dt, uy); s.poz_dt += dt;
            // uzakta ve kare hızı yüksekken uzuvlar iki karede bir çözülür; beden her kare kendi yerine ötelenir (yer hiç gecikmez)
            if s.poz_var && dt < SEYREK_DT && u2 > SEYREK_UZ * SEYREK_UZ && ((*w).no as usize + i) & 1 == 1 && (*w).gor[i] >= 0.0 && s.mermi_t > 0.1 {
                let t = d.yer - s.poz_yer; s.poz_yer = d.yer; let k = &mut (*w).kare; for q in &mut k.palet[i] { q.otele(t); } for c in &mut k.kapsul[i] { c.a = c.a + t; c.b = c.b + t; } for c in &mut k.kavrama[i] { c.a = c.a + t; c.b = c.b + t; }
                let g = &mut k.kisi[i]; g.yer = d.yer; g.sakkad_t = s.sakkad_t - s.t; g.silah[0] += t.x; g.silah[1] += t.y; g.silah[2] += t.z; g.silah[3] = 0.0; continue;
            }
            let dt = s.poz_dt; s.poz_dt = 0.0; s.poz_yer = d.yer; s.poz_var = (*w).gor[i] >= 0.0; let ti = b.titreme(i); let kuvvet = 9.0 + 14.0 * d.tetik + 10.0 * uy + (s.tepme[0] * 900.0).min(20.0); poz(d, s, kv, &ti, b.soluk[i], kuvvet, &mut z); sac_salla(s, z.p[crate::iskelet::HEAD], dt); yuk_salla(s, &z, dt);
            if (*w).gor[i] < 0.0 { continue; }
            let pal = &mut (*w).kare.palet[i]; for k in 0..KEMIK { let bas = if k < crate::iskelet::NK { V3::d(crate::iskelet::BAS[k]) } else { V3::SIFIR }; let dq = Dq::yap(z.q[k], z.p[k], bas); core::ptr::write(&mut pal[k], dq); }
            (*w).kare.kapsul[i] = z.kapsul; let sg = |v: V3| z.p[SILAH] + z.q[SILAH].dn(v); for (o, k) in [Kavramalar::KABZA, Kavramalar::KUNDAK, Kavramalar::SARJORK].iter().enumerate() { let (a, c) = if o == 2 { (z.p[SARJOR] + z.q[SARJOR].dn(k.0), z.p[SARJOR] + z.q[SARJOR].dn(k.1)) } else { (sg(k.0), sg(k.1)) }; (*w).kare.kavrama[i][o] = Kapsul { a, ra: if d.silah > 0.5 { k.2 } else { 0.0 }, b: c, rb: k.2 }; }
            let g = &mut (*w).kare.kisi[i]; g.yer = d.yer; g.sakkad = [s.bakis_eski[0], s.bakis_eski[1], s.bakis[0], s.bakis[1]]; g.sakkad_t = s.sakkad_t - s.t; g.bebek = b.bebek[i]; g.kizar = b.kizar[i]; g.solgun = b.solgun[i]; g.ter = b.ter[i]; g.nabiz_dalga = nabiz_dalgasi(b.kalp_faz[i]); yuz_kaslari(d, s, b, i, &(*w).kas[i], &mut g.kas); g.kavrama[0] = kuvvet; g.kavrama[1] = b.spo2[i]; let nm = sg(v3(0.0, 0.0745, 0.615)); g.silah = [nm.x, nm.y, nm.z, (1.0 - s.mermi_t / 0.045).max(0.0) * d.silah]; let (hb, gb) = (z.q[crate::iskelet::HEAD].dn(V3::Z), z.q[crate::iskelet::SPINE01].dn(V3::Z)); g.sac = [s.sac.x, s.sac.y, s.sac.z, aci(atan2(hb.x, hb.z) - atan2(gb.x, gb.z)).clamp(-1.2, 1.2)]; for (o, y) in g.yuk.iter_mut().zip(&s.yuk) { *o = [y.x, y.y, y.z, 0.0]; }
        }
    }
}
/// Saç ucu: 4.5 Hz'lik sönümlü yay (sönüm 0.28), başın ivmesiyle sürülür; en çok 9 mm kayar.
pub fn sac_salla(s: &mut Beden, bas: V3, dt: f32) {
    let h = (bas - s.bas_p) * (1.0 / dt); if (bas - s.bas_p).boy() > 0.5 || s.bas_p == V3::SIFIR { s.bas_p = bas; s.bas_h = V3::SIFIR; return; } let iv = (h - s.bas_h) * (1.0 / dt); s.bas_h = h; s.bas_p = bas; let l = iv.boy(); let iv = if l > 60.0 { iv * (60.0 / l) } else { iv };
    let w = 28.3; let e = dt * 0.25; for _ in 0..4 { s.sac_v = s.sac_v + (iv * -0.35 - s.sac * (w * w) - s.sac_v * (2.0 * 0.28 * w)) * e; s.sac = s.sac + s.sac_v * e; } let l = s.sac.boy(); if l > 0.009 { s.sac = s.sac * (0.009 / l); s.sac_v = s.sac_v * 0.5; }
}
/// Donanım: gövdeye esnek bağlı üç kütle (yelek ve cepler, kemer ve kılıf, sırt çantası). Bağlandığı yerin ivmesiyle geride kalır, sonra söner.
/// (doğal sıklık rad/s, sönüm, ivme payı, en çok kayma m). Sıklık ve sönüm varsayım: kaynakta ölçülmüş değer bulunmadı; dolu cep ~4 Hz, sıkı kemer ~5 Hz, dolu çanta ~2,6 Hz.
pub const YUK: [(f32, f32, f32, f32); 3] = [(25.0, 0.24, 0.19, 0.011), (31.0, 0.24, 0.28, 0.010), (16.5, 0.28, 0.16, 0.020)];
pub fn yuk_salla(s: &mut Beden, z: &Poz, dt: f32) {
    if s.uzak { s.yuk = [V3::SIFIR; 3]; s.yuk_v = [V3::SIFIR; 3]; s.yuk_p[0] = V3::SIFIR; return; }
    let gg = |k: usize, v: V3| z.p[k] + z.q[k].dn(v - V3::d(crate::iskelet::BAS[k])); let yer = [gg(crate::iskelet::SPINE03, v3(0.0, 1.20, 0.12)), gg(crate::iskelet::ROOT, v3(0.0, 0.97, 0.10)), gg(crate::iskelet::SPINE02, v3(0.0, 1.28, -0.16))];
    let ilk = s.yuk_p[0] == V3::SIFIR || (yer[0] - s.yuk_p[0]).boy() > 0.5; if ilk { s.yuk_p = yer; s.yuk_h = [V3::SIFIR; 3]; s.yuk_ilk = 2; return; }
    for i in 0..3 {
        let h = (yer[i] - s.yuk_p[i]) * (1.0 / dt); let iv = if s.yuk_ilk > 0 { V3::SIFIR } else { (h - s.yuk_h[i]) * (1.0 / dt) }; s.yuk_h[i] = h; s.yuk_p[i] = yer[i]; let l = iv.boy(); let iv = if l > 40.0 { iv * (40.0 / l) } else { iv };
        let (w, so, pay, en) = YUK[i]; let e = dt * 0.25; for _ in 0..4 { s.yuk_v[i] = s.yuk_v[i] + (iv * -pay - s.yuk[i] * (w * w) - s.yuk_v[i] * (2.0 * so * w)) * e; s.yuk[i] = s.yuk[i] + s.yuk_v[i] * e; } let l = s.yuk[i].boy(); if l > en { s.yuk[i] = s.yuk[i] * (en / l); s.yuk_v[i] = s.yuk_v[i] * 0.6; }
    }
    s.yuk_ilk = s.yuk_ilk.saturating_sub(1);
}
/// Atardamar basınç dalgası: hızlı yükseliş, ikinci küçük tepe (dikrotik çentik).
fn nabiz_dalgasi(f: f32) -> f32 { let a = yum(0.0, 0.10, f) * (1.0 - yum(0.10, 0.48, f)); let g = (f - 0.42) / 0.07; a + 0.22 / (1.0 + g * g * g * g) }
/// Yüz: göz kapağı (kırpma + aşağı bakış), nişanda kısılan göz, soluktan burun ve dudak, tehditte kaş; sağ/sol eşit değil.
fn yuz_kaslari(d: &Durum, s: &Beden, b: &Biyo, i: usize, el: &[f32; 16], k: &mut [f32; 16]) {
    let u = b.adrenalin[i]; let vo = b.vo2[i]; let tk = s.t - s.kirp_t; let kp = if tk < 0.085 { yum(0.0, 0.085, tk) } else { 1.0 - yum(0.10, 0.27, tk) }; let olu = if d.olum >= 0.0 { yum(0.1, 0.7, d.olum) } else { 0.0 }; let asagi = (-s.bakis[1] * 1.5).clamp(0.0, 0.35); let as_ = 0.12 * sin(i as f32 * 2.4 + 0.7); let sol = b.soluk[i];
    let kp = kp.max(asagi).max(olu * 0.62); let mut o = [0.0; 16]; o[0] = kp.max(0.55 * d.nisan * (1.0 - olu)) * 1.08; o[1] = kp * 1.08; o[2] = 0.30 * u + 0.35 * d.nisan; o[3] = 0.30 * u + 0.45 * d.nisan + as_ * 0.2; o[4] = (0.50 * u + 0.45 * d.nisan) * (1.0 + as_); o[5] = (0.50 * u + 0.45 * d.nisan) * (1.0 - as_); o[6] = 0.12 * u * (1.0 - as_) + 0.05 * sin(s.t * 0.31 + i as f32); o[7] = 0.12 * u * (1.0 + as_) + 0.05 * sin(s.t * 0.27); o[8] = 0.03 + as_ * 0.12; o[9] = 0.35 * u * (1.0 - vo) + 0.25 * d.nisan; o[10] = 0.25 * u * vo; o[11] = 0.20 * u + 0.75 * vo * sol; o[12] = o[11] * (1.0 - as_ * 0.6); o[13] = kis(vo * 1.3 - 0.25) * (0.22 + 0.26 * sol) + olu * 0.6; o[14] = 0.35 * u * vo + if s.mermi_t < 0.12 { 0.3 } else { 0.0 }; o[15] = sol;
    for j in 0..16 { k[j] = (o[j] + el[j]).clamp(-0.5, 1.3); }
}

/// Parça kuyruğunu boşaltır. isci: çağıran yardımcı iş parçacığı mı (yalnız ölçüm için).
fn cek(isci: bool) { let w = dunya(); loop { let p = IS.0.fetch_add(1, AcqRel); if p >= SON.0.load(Acquire) { break; } /* SON her çekişte okunur: geç uyanan işçi eski kare sayısıyla çalışmasın */ unsafe { parca(w, p as usize); } if isci { YARDIM.0.fetch_add(1, Relaxed); } BITEN.0.fetch_add(1, AcqRel); } }
/// Kareyi hesaplar: parçaları açar, işçileri uyandırır, kendisi de çalışır, kalan varsa döner bekler (en çok bir parça süresi).
fn kos_kare() { unsafe { let w = dunya(); let n = (*w).n.div_ceil(4) as u32; IS.0.store(u32::MAX / 2, Release); BITEN.0.store(0, Release); SON.0.store(n, Release); IS.0.store(0, Release); NOBET.0.fetch_add(1, AcqRel); uyandir(); cek(false); while BITEN.0.load(Acquire) < n { core::hint::spin_loop(); } } }
#[cfg(all(target_arch = "wasm32", target_feature = "atomics"))]
fn uyandir() { if ISCI.0.load(Relaxed) > 0 { unsafe { core::arch::wasm32::memory_atomic_notify(NOBET.0.as_ptr(), u32::MAX); } } }
#[cfg(not(all(target_arch = "wasm32", target_feature = "atomics")))]
fn uyandir() {}
/// İşçinin sonsuz döngüsü (Web Worker içinde çağrılır; geri dönmez).
#[cfg(all(target_arch = "wasm32", target_feature = "atomics"))]
#[unsafe(no_mangle)] pub extern "C" fn isci_dongusu() { ISCI.0.fetch_add(1, AcqRel); let mut g = NOBET.0.load(Acquire); loop { unsafe { core::arch::wasm32::memory_atomic_wait32(NOBET.0.as_ptr(), g, -1); } g = NOBET.0.load(Acquire); cek(true); } }

// ---------------------------------------------------------------- dışa açılan yüzey
#[unsafe(no_mangle)] pub extern "C" fn kur(kalabalik: u32) { unsafe { let w = dunya(); (*w).kv = Kavramalar::kur(); (*w).istemci = Istemci::yeni(); core::ptr::write(&mut (*w).oda, Oda::yeni()); (*w).kalabalik = (kalabalik as usize).min(EN); (*w).t = 0.0; for i in 0..EN { (*w).biyo.kur(i, i as u32 + 11); (*w).beden[i] = Beden { tohum: i as u32 * 7919 + 1, ..Beden::default() }; (*w).durum[i] = Durum::default(); (*w).kas[i] = [0.0; 16]; let mut s = i as u32 * 104_729 + 5; for _ in 0..4 { zar(&mut s); } let g = &mut (*w).kare.kisi[i]; *g = core::mem::zeroed(); g.ten = [0.10, 0.35, 0.02, 0.62, 0.18, 0.85][i % 6] + zar(&mut s) * 0.06; g.takim = (i % 2) as f32; g.kumas = -1.0; } (*w).n = 1; } }
/// Belleğin haritası: 0 girdi 1 çıktı 2 ağ tamponu 3 kare 4 palet bayt 5 kişi ofset 6 kapsül ofset 7 kavrama ofset 8 kare toplam 9 EN 10 KEMIK 11 kutular 12 kutu sayısı 13 biyo 14 kas
#[unsafe(no_mangle)] pub extern "C" fn yerlesim(i: u32) -> usize { unsafe { let w = dunya(); let k = &raw const (*w).kare as usize; match i { 0 => &raw const (*w).yuz.girdi as usize, 1 => &raw const (*w).yuz.cikti as usize, 2 => &raw const (*w).yuz.ag as usize, 3 => k, 4 => size_of::<[Dq; KEMIK]>(), 5 => &raw const (*w).kare.kisi as usize - k, 6 => &raw const (*w).kare.kapsul as usize - k, 7 => &raw const (*w).kare.kavrama as usize - k, 8 => size_of::<Kare>(), 9 => EN, 10 => KEMIK, 11 => KUTULAR.as_ptr() as usize, 12 => KUTULAR.len(), 13 => &raw const (*w).biyo as usize, 14 => &raw const (*w).kas as usize, 15 => size_of::<KisiGpu>(), 16 => &raw const (*w).yuz.olay as usize, _ => 0 } } }
#[unsafe(no_mangle)] pub extern "C" fn isci_sayisi() -> u32 { ISCI.0.load(Relaxed) }
#[unsafe(no_mangle)] pub extern "C" fn yardim() -> u32 { YARDIM.0.swap(0, Relaxed) }

/// Oyun karesi. girdi: [tuş, tuş2, yaw, pitch, kameranın x y z'si, ışık (cd/m²), ...]. Dönen: kişi sayısı.
#[unsafe(no_mangle)] pub extern "C" fn oyun_karesi(dt: f32) -> u32 { unsafe {
    let w = dunya(); let dt = dt.clamp(1e-4, 0.1); (*w).t += dt; (*w).dt = dt; let g = (*w).yuz.girdi; let c = &mut (*w).istemci; c.yurut(g[0] as u8, g[1] as u8, g[2], g[3], dt); let o = c.o; let isik = if g[7] > 0.0 { g[7] } else { 200.0 };
    let v = o.hiz.yatay().boy(); let b = &mut (*w).biyo; (*w).durum[0] = Durum { yer: c.yer(), yaw: if o.olum < 0.0 { aci(g[2]) } else { o.yaw }, pitch: if o.olum < 0.0 { g[3].clamp(-1.45, 1.45) } else { o.pitch }, ..o.durum() }; b.efor[0] = v * v / 26.0; b.tehdit[0] = (b.tehdit[0] - dt * 0.12).max(if o.tetik > 0.5 { 0.6 } else { 0.0 }); b.isik[0] = isik; (*w).gor[0] = 1.0; (*w).kare.kisi[0].takim = o.takim as f32; (*w).kare.kisi[0].kavrama[3] = g[8];
    let mut l = [Gorunum::BOS; ODA]; let n = c.digerleri(&mut l); let mut m = 1; for q in &l[..n] { let i = 1 + q.no as usize; m = m.max(i + 1); }
    for i in 1..m.max((*w).n.min(ODA + 1)) { (*w).gor[i] = -1.0; } for q in &l[..n] { let i = 1 + q.no as usize; (*w).durum[i] = q.durum(); (*w).gor[i] = 1.0; let b = &mut (*w).biyo; b.efor[i] = q.hiz.yatay().ic(q.hiz.yatay()) / 26.0; b.tehdit[i] = q.adrenalin; b.isik[i] = isik; b.nabiz[i] += (q.nabiz - b.nabiz[i]) * yak(dt, 0.5); b.laktat[i] = q.laktat; b.kan[i] = q.kan; b.ter[i] += (q.ter - b.ter[i]) * yak(dt, 1.0); (*w).kare.kisi[i].takim = q.takim as f32; (*w).kare.kisi[i].kavrama[3] = 0.0; }
    // vurulan bedenler: yön, o anda ateş eden rakipten gelir; yoksa önden
    { let kend = c.vur; for i in 0..m { let (vur, yer) = if i == 0 { (kend, (*w).durum[0].yer) } else if let Some(q) = l[..n].iter().find(|q| 1 + q.no as usize == i) { (q.vur, q.yer) } else { continue; }; let once = (*w).iz[i].vur; (*w).iz[i].vur = vur; if vur == 0 || vur == once { continue; } let yaw = (*w).durum[i].yaw; let mut y = Q::y(yaw).dn(-V3::Z); let mut en = 9.0; let tk = (*w).kare.kisi[i].takim; for j in 0..m { if j == i || (*w).gor[j] < 0.0 || (*w).kare.kisi[j].takim == tk || (*w).beden[j].mermi_t > 0.25 { continue; } let e = (yer - (*w).durum[j].yer).yatay(); let a = aci(atan2(e.x, e.z) - (*w).durum[j].yaw).abs(); if a < en { en = a; y = e.birim(); } } let b = vur - 1; vurul(&mut (*w).beden[i], yaw, b, i % 2 == 0, y * 5.6); } }
    // kalabalık sınaması: arenayı dolduran ek kişiler (yalnız ölçüm)
    let m = if (*w).kalabalik > 40 { for i in 40..(*w).kalabalik { let k = i as f32; let h = 1.0 + (i % 5) as f32 * 0.9; let r = 4.0 + (i % 17) as f32 * 0.9; let f = k * 0.7 + (*w).t * h / r; let (s, co) = sc(f); (*w).durum[i] = Durum { yer: v3(s * r, 0.0, co * r), hiz: v3(co * h, 0.0, -s * h), yaw: aci(f + PI * 0.5), silah: (i % 3 != 0) as i32 as f32, ..Durum::default() }; (*w).gor[i] = 1.0; } for i in m..40 { (*w).gor[i] = -1.0; } (*w).kalabalik } else { m }; (*w).n = m; bitir(w); m as u32 } }
/// İnceleme karesi: tek kişi, bütün değerler dışarıdan. girdi: [hız, yön farkı, yaw, pitch, x, y, z, ışık, -, çömelme, nişan, silah, dolum, tetik, efor, tehdit]
#[unsafe(no_mangle)] pub extern "C" fn inceleme_karesi(dt: f32, ates: u32, olum: f32, kanama: f32) { unsafe { let w = dunya(); (*w).t += dt; (*w).dt = dt.clamp(1e-4, 0.1); let g = (*w).yuz.girdi; let (s, c) = sc(g[2] + g[1]); let d = &mut (*w).durum[0]; *d = Durum { yer: d.yer, hiz: v3(s * g[0], 0.0, c * g[0]), yaw: g[2], pitch: g[3], comel: g[9], nisan: g[10], silah: g[11], dolum: g[12], olum, tetik: g[13], ates, egil: d.egil, kay: d.kay }; let b = &mut (*w).biyo; b.efor[0] = g[14]; b.tehdit[0] = g[15]; b.isik[0] = g[7]; b.kanama[0] = kanama; let geri = d.hiz * -(*w).dt; for a in &mut (*w).beden[0].ayak { a.yer = a.yer + geri; a.kilit = a.kilit + geri; a.kalkis = a.kalkis + geri; } /* koşu bandı: beden yerinde, zemin kayar */ (*w).kare.kisi[0].kavrama[3] = 0.0; (*w).gor[0] = 1.0; (*w).n = 1; bitir(w); } }
/// Kadro ekranı: birkaç kişi yan yana, koşu bandında. tur 0: iki takımın dört sınıfı, tur 1: hareket örnekleri. sınıf = sıra % 4.
#[unsafe(no_mangle)] pub extern "C" fn kadro_karesi(dt: f32, tur: u32) -> u32 { unsafe { let w = dunya(); (*w).t += dt; (*w).dt = dt.clamp(1e-4, 0.1); let g = (*w).yuz.girdi; let n = if tur == 0 { 8 } else { 6 };
    for i in 0..n { let mut d = Durum { silah: 1.0, ates: (*w).durum[i].ates, ..Durum::default() };
        if tur == 0 { let k = (i % 4) as f32; let y = if i < 4 { -1.0 } else { 1.0 }; d.yer = v3(y * (0.50 + 0.80 * k), 0.0, -0.42 * (i % 2) as f32); d.yaw = -y * 0.10 + [0.10, -0.20, 0.16, 0.0][i % 4]; d.pitch = [-0.42, -0.30, -0.50, -0.36][i % 4]; if i == 5 { d.nisan = 1.0; d.pitch = 0.0; d.comel = 0.75; } }
        else { d.yer = v3(-3.3 + 1.32 * i as f32, 0.0, 0.0); let (yaw, hiz, comel, egil, kay, nis, pit) = [(1.15, 5.4, 0.0, 0.0, 0.0, 0.0, 0.0), (1.05, 1.45, 0.0, 0.0, 0.0, 0.0, -0.35), (0.25, 0.0, 1.0, 0.0, 0.0, 1.0, 0.0), (0.0, 0.0, 0.0, 1.0, 0.0, 1.0, 0.0), (0.1, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0), (-1.05, 5.0, 0.0, 0.0, 1.0, 0.0, 0.0)][i]; d.yaw = yaw; let (s, c) = sc(yaw); d.hiz = v3(s * hiz, 0.0, c * hiz); d.comel = comel; d.egil = egil; d.kay = kay; d.nisan = nis; d.pitch = pit; }
        let geri = d.hiz * -(*w).dt; for a in &mut (*w).beden[i].ayak { a.yer = a.yer + geri; a.kilit = a.kilit + geri; a.kalkis = a.kalkis + geri; } let v = d.hiz.boy(); (*w).durum[i] = d; let b = &mut (*w).biyo; b.efor[i] = 0.08 + v * v / 30.0; b.tehdit[i] = 0.15; b.isik[i] = g[7]; (*w).kare.kisi[i].takim = if tur == 0 { (i >= 4) as i32 as f32 } else { (i % 2) as f32 }; (*w).kare.kisi[i].ten = [0.12, 0.30, 0.16, 0.62, 0.22, 0.75, 0.14, 0.40][i]; (*w).kare.kisi[i].kavrama[3] = 0.0; (*w).gor[i] = 1.0; }
    (*w).n = n; bitir(w); n as u32 } }
/// Fizyolojiyi ileri sarar (inceleme ekranındaki "60 saniye geçsin").
#[unsafe(no_mangle)] pub extern "C" fn biyo_sar(sn: f32) { unsafe { let w = dunya(); let n = (sn * 30.0) as usize; for _ in 0..n { (*w).biyo.ilerlet4(0, 1.0 / 30.0); } } }
/// İncele: seçilen bölgeye önden mermi.
#[unsafe(no_mangle)] pub extern "C" fn vur_ver(bolge: u32, x: f32, z: f32) { unsafe { let y = (*dunya()).durum[0].yaw; vurul(&mut (*dunya()).beden[0], y, bolge.min(5) as u8, true, v3(x, 0.0, z).birim() * 5.6); } }
/// İncele: eğilme ve kayma. Oyna: yerel odadaki botların becerisi.
#[unsafe(no_mangle)] pub extern "C" fn durus(egil: f32, kay: f32) { unsafe { let w = dunya(); (*w).durum[0].egil = egil; (*w).durum[0].kay = kay; } }
#[unsafe(no_mangle)] pub extern "C" fn bot_beceri(b: f32) { unsafe { (*dunya()).oda.beceri = b.clamp(0.0, 1.0); } }
#[unsafe(no_mangle)] pub extern "C" fn darbe_ver(x: f32, z: f32) { unsafe { darbe(&mut (*dunya()).beden[0], v3(x, 0.0, z), 80.0); } }
unsafe fn bitir(w: *mut Dunya) { unsafe {
    // en yakın görünen kişilere kumaş yuvası ver; elindeki yuva korunur ki kumaş sıçramasın
    let g = (*w).yuz.girdi; let kam = v3(g[4], g[5], g[6]); (*w).kam = kam; let mut dolu = [false; KUMAS_KISI]; let n = (*w).n; let mut yakin = [(1e9f32, usize::MAX); KUMAS_KISI]; for i in 0..n { if (*w).gor[i] < 0.0 { (*w).kare.kisi[i].kumas = -1.0; (*w).kare.kisi[i].kavrama[3] = -1.0; continue; } let u = ((*w).durum[i].yer - kam).boy(); let mut e = (u, i); if u < 14.0 { for y in yakin.iter_mut() { if e.0 < y.0 { core::mem::swap(&mut e, y); } } } }
    for i in 0..n { let k = (*w).kare.kisi[i].kumas; if k >= 0.0 { if yakin.iter().any(|y| y.1 == i) { dolu[k as usize] = true; } else { (*w).kare.kisi[i].kumas = -1.0; } } } for y in yakin { if y.1 != usize::MAX && (*w).kare.kisi[y.1].kumas < 0.0 { if let Some(b) = dolu.iter().position(|d| !d) { dolu[b] = true; (*w).kare.kisi[y.1].kumas = b as f32; } } }
    (*w).no = (*w).no.wrapping_add(1); kos_kare(); let on = olaylar(w);
    let p = &mut (*w).poz; let d = &(*w).durum[0]; let s = &(*w).beden[0]; let b = &(*w).biyo; poz(d, s, &(*w).kv, &b.titreme(0), b.soluk[0], 9.0, p); let bk = V3::d(crate::iskelet::BAS[crate::iskelet::HEAD]); let gz = p.p[crate::iskelet::HEAD] + p.q[crate::iskelet::HEAD].dn(v3(0.0, crate::iskelet::GOZ[0][1], crate::iskelet::GOZ[0][2]) - bk); let gr = p.p[crate::iskelet::HEAD] + p.q[crate::iskelet::HEAD].dn(V3::d([crate::iskelet::GOZ[1][0], crate::iskelet::GOZ[1][1], crate::iskelet::GOZ[1][2]]) - bk);
    let c = &(*w).istemci; let o = &c.o; let kg = Oyuncu { yer: d.yer, yaw: d.yaw, comel: d.comel, egil: d.egil, kay: o.kay, ..Oyuncu::BOS }.goz(); let q = &p.q[SILAH]; let k = &mut (*w).yuz.cikti; for (i, v) in [d.yer.x, d.yer.y, d.yer.z, gz.x, gz.y, gz.z, gr.x, gr.y, gr.z, o.can, o.mermi as f32, o.dolum, o.nisan, o.olum, o.skor as f32, o.oldu as f32, c.isabet as f32, c.duzeltme as f32, c.son_hata, c.kayma.boy(), c.gecik, c.kuyruk as f32, c.kayip as f32, c.alinan as f32, c.tik as f32, c.hazir as i32 as f32, b.nabiz[0], b.adrenalin[0], b.spo2[0], b.laktat[0], b.sol_hiz[0], b.bebek[0], b.ter[0], b.kizar[0], b.solgun[0], b.titre[0], b.kan[0], b.soluk[0], q.x, q.y, q.z, q.w, p.p[SILAH].x, p.p[SILAH].y, p.p[SILAH].z, s.tepme[1], s.tepme[2], o.sekme, o.ates as f32, s.zemin_y, b.plazma[0], d.hiz.x, d.hiz.z, o.takim as f32, c.no as f32, on as f32, c.bolge as f32, o.egil, o.kay, c.vur as f32, s.burk.boy(), s.zmp, kg.x, kg.y, kg.z].into_iter().enumerate() { k[i] = v; } } }
/// Olay türleri: 1 atış, 2 adım, 3 doldurma, 4 ölüm, 5 vurulma, 6 kayma. TypeScript bunlardan ses üretir; ayırma yok.
unsafe fn olaylar(w: *mut Dunya) -> usize { unsafe {
    let mut n = 0; let o = &raw mut (*w).yuz.olay; let mut ver = |t: f32, i: usize, p: V3, s: f32| if n < 32 { (*o)[n] = [t, i as f32, p.x, p.y, p.z, s]; n += 1; };
    for i in 0..(*w).n.min(ODA + 1) { let e = &mut (*w).iz[i]; if (*w).gor[i] < 0.0 { e.var = false; continue; } let d = &(*w).durum[i]; let s = &(*w).beden[i]; let y = Iz1 { ates: d.ates & 15, basili: [s.ayak[0].basili, s.ayak[1].basili], dolum: d.dolum >= 0.0, olu: d.olum >= 0.0, vur: e.vur, kay: d.kay > 0.0, var: true };
        if e.var { if y.ates != e.ates { let g = &(*w).kare.kisi[i].silah; ver(1.0, i, v3(g[0], g[1], g[2]), 1.0); } if d.olum < 0.0 && !y.kay { for k in 0..2 { if y.basili[k] && !e.basili[k] { ver(2.0, i, s.ayak[k].yer, kis(d.hiz.yatay().boy() / HIZ_KOS)); } } } if y.dolum && !e.dolum { ver(3.0, i, d.yer + V3::Y * 1.2, 1.0); } if y.olu && !e.olu { ver(4.0, i, d.yer, 1.0); } if y.kay && !e.kay { ver(6.0, i, d.yer, 1.0); } } *e = y; }
    n } }
// --- ağ (WebTransport ya da yerel oda aynı baytları taşır)
#[unsafe(no_mangle)] pub extern "C" fn girdi_paketi_al() -> u32 { unsafe { let w = dunya(); (*w).istemci.girdi_paketi(&mut (*w).yuz.ag) as u32 } }
#[unsafe(no_mangle)] pub extern "C" fn paket_ver(n: u32) -> u32 { unsafe { let w = dunya(); let n = (n as usize).min((*w).yuz.ag.len()); (*w).istemci.al(&(&(*w).yuz.ag)[..n]) as u32 } }
#[unsafe(no_mangle)] pub extern "C" fn istemci_sifirla() { unsafe { (*dunya()).istemci = Istemci::yeni(); } }
#[unsafe(no_mangle)] pub extern "C" fn yerel_oda(bot: u32) { unsafe { let w = dunya(); core::ptr::write(&mut (*w).oda, Oda::yeni()); (*w).oda_no = (*w).oda.gir(false).unwrap_or(0); for _ in 0..bot.min(31) { (*w).oda.gir(true); } } }
#[unsafe(no_mangle)] pub extern "C" fn yerel_girdi(n: u32) { unsafe { let w = dunya(); let n = (n as usize).min((*w).yuz.ag.len()); let i = (*w).oda_no; (*w).oda.girdi(i, &(&(*w).yuz.ag)[..n]); } }
/// Yerel odayı bir adım yürütür; yayın adımıysa paketi ağ tamponuna yazar ve boyunu döner.
#[unsafe(no_mangle)] pub extern "C" fn yerel_adim() -> u32 { unsafe { let w = dunya(); let kv = &(*w).kv; (*w).oda.ilerle(kv, |_, _| {}); if (*w).oda.tik % YAYIN == 0 { (*w).oda.paket((*w).oda_no, &mut (&mut (*w).yuz.ag)[..DATAGRAM]) as u32 } else { 0 } } }
/// Yerel odanın skor tablosunu ağ tamponuna yazar (paket_ver ile okunur). tur: herkesi yeniden doğurur, sayıları sıfırlar.
#[unsafe(no_mangle)] pub extern "C" fn yerel_tablo() -> u32 { unsafe { let w = dunya(); (*w).oda.tablo(&mut (*w).yuz.ag) as u32 } }
#[unsafe(no_mangle)] pub extern "C" fn yerel_tur() { unsafe { (*dunya()).oda.tur(); } }
/// Skor tablosunun i. satırı (bitler: no 0-5, takım 6, bot 7, vurduğu 8-15, öldüğü 16-23, dolu 24).
#[unsafe(no_mangle)] pub extern "C" fn tablo(i: u32) -> u32 { unsafe { (&(*dunya()).istemci.tab).get(i as usize).copied().unwrap_or(0) } }

#[cfg(test)]
mod tests {
    use super::*;
    /// Yük: dururken kıpırdamaz, koşarken 2 mm'den çok oynar ama sınırını aşmaz, durunca 1,2 s'de söner; 60 ve 120 karede benzer genlik.
    #[test] fn yuk_salinimi() {
        let kv = Kavramalar::kur(); let mut gen_ = [[0f32; 3]; 2];
        for (u, fps) in [60.0f32, 120.0].into_iter().enumerate() { let dt = 1.0 / fps; let mut s = Beden::default(); let mut z = Poz::BOS; let mut yer = V3::SIFIR; let kare = |sn: f32| (sn * fps) as usize; let mut dur = 0f32;
            for (sn, v, olc) in [(1.5, 0.0, 0), (3.0, 5.4, 1), (1.2, 0.0, 0), (0.5, 0.0, 2)] { for k in 0..kare(sn) { yer = yer + v3(0.0, 0.0, v * dt); let d = Durum { yer, hiz: v3(0.0, 0.0, v), ..Durum::default() }; ilerlet(&d, &mut s, &|_: f32, _: f32, _: f32| (0.0, V3::Y), dt, 0.0); poz(&d, &s, &kv, &[0.0; 12], 0.0, 6.0, &mut z); yuk_salla(&mut s, &z, dt); for i in 0..3 { let l = s.yuk[i].boy(); assert!(l <= YUK[i].3 * 1.0001 && l.is_finite()); if olc == 1 && k > kare(1.0) { gen_[u][i] = gen_[u][i].max(l); } if olc == 2 { dur = dur.max(l); } } } }
            println!("yük {fps} kare: koşuda en çok {:.1} {:.1} {:.1} mm, durunca kalan {:.2} mm", gen_[u][0] * 1e3, gen_[u][1] * 1e3, gen_[u][2] * 1e3, dur * 1e3); assert!(dur < 0.0006); assert!(gen_[u].iter().all(|g| *g > 0.002)); }
        for i in 0..3 { let o = gen_[0][i] / gen_[1][i]; assert!((0.6..1.6).contains(&o), "kare hızına bağlı: {o}"); }
    }
    #[test] fn yerlesim_wgsl() { assert_eq!(size_of::<KisiGpu>(), 224); assert_eq!(core::mem::offset_of!(KisiGpu, yuk), 176); assert_eq!(core::mem::offset_of!(KisiGpu, sac), 160); assert_eq!(core::mem::offset_of!(KisiGpu, kas), 64); assert_eq!(core::mem::offset_of!(KisiGpu, silah), 144); assert_eq!(size_of::<Dq>(), 32); assert_eq!(size_of::<Kapsul>(), 32); println!("kare {} KB, dünya {} KB", size_of::<Kare>() / 1024, size_of::<Dunya>() / 1024); }
    /// Seyrek çözüm: atlanan karede beden yeri gecikmez, uzuv farkı küçük kalır.
    #[test] fn seyrek_poz() {
        let kv = Kavramalar::kur(); let mut s = Beden::default(); let mut z = Poz::BOS; let dt = 1.0 / 120.0; let mut yer = V3::SIFIR; let mut once: Vec<Dq> = vec![]; let mut enb = 0f32; let v = 5.4;
        for k in 0..240 { yer = yer + v3(0.0, 0.0, v * dt); let d = Durum { yer, hiz: v3(0.0, 0.0, v), ..Durum::default() }; ilerlet(&d, &mut s, &|_: f32, _: f32, _: f32| (0.0, V3::Y), dt, 0.0); poz(&d, &s, &kv, &[0.0; 12], 0.0, 6.0, &mut z);
            let p: Vec<Dq> = (0..crate::iskelet::NK).map(|k| Dq::yap(z.q[k], z.p[k], V3::d(crate::iskelet::BAS[k]))).collect(); if k > 60 { for (i, q) in once.iter_mut().enumerate() { q.otele(v3(0.0, 0.0, v * dt)); let b = V3::d(crate::iskelet::BAS[i]); enb = enb.max((q.nokta(b) - p[i].nokta(b)).boy()); } } once = p; }
        println!("seyrek poz: 5,4 m/s koşuda en çok uzuv farkı {:.0} mm", enb * 1e3); assert!(enb < 0.09); }
    #[test] fn oyun_doner() { kur(200); yerel_oda(9); let w = dunya(); unsafe { for k in 0..600 { let n = girdi_paketi_al(); if n > 0 { yerel_girdi(n); } for _ in 0..2 { let n = yerel_adim(); if n > 0 { paket_ver(n); } } (*w).yuz.girdi[0] = if k % 90 < 45 { 1.0 } else { 64.0 }; (*w).yuz.girdi[2] = k as f32 * 0.02; assert!(oyun_karesi(1.0 / 64.0) >= 1); } let c = &(*w).yuz.cikti; assert!(c.iter().all(|x| x.is_finite())); println!("düzeltme {} hazır {} göz y {:.2} kuyruk {}", c[17], c[25], c[4], c[21]); assert!(c[25] == 1.0 && c[17] < 3.0); } }
}
