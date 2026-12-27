//! Anatomik hareket: kapalı biçimli (yinelemesiz) tüm beden ters kinematiği, yürüyüş döngüsü, denge refleksi, geri tepme,
//! parmak teması ve yumuşak doku ezilmesi. Eksenler: +Y yukarı, +Z ileri, +X kişinin solu.
use crate::iskelet::*;
use crate::mat::*;

pub const SILAH: usize = NK;
pub const SARJOR: usize = NK + 1;
pub const TETIK: usize = NK + 2;
pub const KEMIK: usize = NK + 3;
const G: f32 = 9.81;
const fn b(k: usize) -> V3 { V3::d(BAS[k]) }

/// Bir kişinin o anki oyun durumu: ağdan ya da yerel tahminden gelir.
#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct Durum {
    pub yer: V3, pub hiz: V3, pub yaw: f32, pub pitch: f32,
    pub comel: f32,   // 0 ayakta, 1 tam çömelik
    pub nisan: f32,   // 0 kalçadan, 1 nişangâhtan
    pub silah: f32,   // 0 elleri boş, 1 tüfek
    pub dolum: f32,   // <0 yok, 0..1 şarjör değiştirme
    pub olum: f32,    // <0 sağ, değilse ölümden beri geçen saniye
    pub tetik: f32,   // 0..1
    pub ates: u32,    // atılan mermi sayacı; artınca geri tepme verir
}
impl Default for Durum { fn default() -> Self { Durum { yer: V3::SIFIR, hiz: V3::SIFIR, yaw: 0.0, pitch: 0.0, comel: 0.0, nisan: 0.0, silah: 1.0, dolum: -1.0, olum: -1.0, tetik: 0.0, ates: 0 } } }

#[derive(Clone, Copy, Debug, Default)]
#[repr(C)]
pub struct Ayak { pub kilit: V3, pub kalkis: V3, pub yer: V3, pub yaw: f32, pub kyaw: f32, pub t: f32, pub basili: bool, pub egim: f32, pub yukari: f32 }

/// Kareler arası taşınan beden belleği.
#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct Beden {
    pub ayak: [Ayak; 2], pub faz: f32, pub oncekihiz: V3, pub yatma: V3, pub kalca_sap: f32, pub kosu: f32, pub kalca_y: f32, pub zemin_y: f32,
    pub denge: V3, pub denge_v: V3,          // ağırlık merkezinin destekten sapması (m, m/s)
    pub tepme: [f32; 3], pub tepme_v: [f32; 3], pub govde: f32, pub govde_v: f32, pub ates: u32,
    pub mermi_t: f32, pub oturdu: bool,
    pub bakis: [f32; 2], pub bakis_eski: [f32; 2], pub sakkad_t: f32, pub sonraki_bakis: f32, pub kirp_t: f32, pub sonraki_kirp: f32, pub t: f32, pub tohum: u32,
}
impl Default for Beden { fn default() -> Self { Beden { ayak: [Ayak::default(); 2], faz: 0.0, oncekihiz: V3::SIFIR, yatma: V3::SIFIR, kalca_sap: 0.0, kosu: 0.0, kalca_y: 0.94, zemin_y: 0.0, denge: V3::SIFIR, denge_v: V3::SIFIR, tepme: [0.0; 3], tepme_v: [0.0; 3], govde: 0.0, govde_v: 0.0, ates: 0, mermi_t: 9.0, oturdu: false, bakis: [0.0; 2], bakis_eski: [0.0; 2], sakkad_t: -9.0, sonraki_bakis: 0.5, kirp_t: -9.0, sonraki_kirp: 1.5, t: 0.0, tohum: 1 } } }

#[derive(Clone, Copy)]
pub struct Poz { pub q: [Q; KEMIK], pub p: [V3; KEMIK], pub kapsul: [Kapsul; NKAP] }
impl Poz { pub const BOS: Poz = Poz { q: [Q::BIR; KEMIK], p: [V3::SIFIR; KEMIK], kapsul: [Kapsul { a: V3::SIFIR, ra: 0.0, b: V3::SIFIR, rb: 0.0 }; NKAP] }; }
/// İki ucu farklı yarıçaplı kapsül: hem kumaşın çarptığı beden, hem merminin vurduğu bölge.
#[derive(Clone, Copy, Debug)]
#[repr(C, align(16))]
pub struct Kapsul { pub a: V3, pub ra: f32, pub b: V3, pub rb: f32 }
pub const NKAP: usize = 16;
/// Kapsül sırasındaki bölge: 0 baş 1 boyun 2 göğüs 3 karın 4 kol 5 bacak
pub const BOLGE: [u8; NKAP] = [0, 1, 2, 2, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 5, 5];

// ---------------------------------------------------------------- yürüyüş
/// Adım sıklığı (adım/s). İnsan verisi: 1.4 m/s'de ~113 adım/dk, 3 m/s koşuda ~165, 5 m/s'de ~175.
pub fn siklik(v: f32) -> f32 { tablo(&[(0.0, 1.15), (0.6, 1.40), (1.4, 1.90), (2.0, 2.25), (2.6, 2.70), (3.5, 2.80), (5.0, 2.92), (6.5, 3.30)], v) }
/// Ayağın yerde kaldığı oran: yürürken ~%62 (çift destek var), koşarken %30-36 (uçuş var).
pub fn yerde(v: f32) -> f32 { tablo(&[(0.0, 0.68), (1.4, 0.62), (2.0, 0.56), (2.6, 0.40), (3.5, 0.34), (5.0, 0.29), (6.5, 0.25)], v) }
/// Ayak eğimi (+ burun yukarı): topuk vuruşu, düz basış, topuğun kalkması, parmak itişi.
fn ayak_egimi(basili: bool, u: f32, v: f32) -> f32 {
    let k = kis(v / 1.2); let r = yum(2.0, 3.0, v); let vur = kar(0.34, 0.10, r) * k; let it = kar(0.98, 1.12, r) * k;
    if basili { vur * (1.0 - kis(u / 0.13)) - it * yum(kar(0.52, 0.35, r), 1.04, u) } else { let a = yum(0.0, 0.30, u); let c = yum(0.55, 1.0, u); -it * (1.0 - a * 0.55 - c * 0.45) + vur * c }
}
fn salinim_yuksek(u: f32, v: f32) -> f32 { let r = yum(1.8, 3.6, v); let e = sin(PI * u.powf(0.8)); e * kar(0.035 * kis(v / 0.8) + 0.012, 0.13 + 0.022 * v, r) }

/// Bilek konumu: temas noktasından, topuk (burun yukarıdaysa) ya da ayak tarağı (topuk yukarıdaysa) çevresinde döner.
fn bilek(temas: V3, qy: Q, egim: f32) -> (V3, Q) {
    let q = qy * Q::x(-egim); let c = v3(0.0, BAS[FOOT_L][1], 0.0); let e = if egim > 0.0 { v3(0.0, 0.0, -0.055) } else { v3(0.0, 0.018, 0.152) };
    (temas + qy.dn(e) + q.dn(c - e), q)
}

/// Beden belleğini dt ilerletir. zemin(x, z, y) -> (yükseklik, normal).
pub fn ilerlet<Z: Fn(f32, f32, f32) -> (f32, V3)>(d: &Durum, s: &mut Beden, zemin: &Z, dt: f32, uyari: f32) {
    s.t += dt; let vy = d.hiz.yatay(); let v = vy.boy(); let sag = d.olum < 0.0;
    if !s.oturdu || (s.ayak[0].yer - d.yer).boy() > 2.5 { // ilk kare ya da ışınlanma: ayakları altına koy
        s.oturdu = true; s.oncekihiz = d.hiz; s.zemin_y = zemin(d.yer.x, d.yer.z, d.yer.y).0; s.ates = d.ates;
        for k in 0..2 { let e = ev(d, s, k); let y = zemin(e.x, e.z, d.yer.y).0; let e = v3(e.x, y, e.z); s.ayak[k] = Ayak { kilit: e, kalkis: e, yer: e, yaw: d.yaw, kyaw: d.yaw, t: 1.0, basili: true, egim: 0.0, yukari: 0.0 }; }
    }
    // ivmeye karşı yatma: bileşke kuvvet ayaklardan geçsin diye tan(açı) = a/g
    let ivme = (d.hiz - s.oncekihiz).yatay() * (1.0 / dt.max(1e-4)); s.oncekihiz = d.hiz; let h = ivme * (1.0 / G); let l = h.boy(); let h = if l > 0.22 { h * (0.22 / l) } else { h }; s.yatma = s.yatma.kar(h + vy * 0.022, yak(dt, 0.11));
    // kalça, gidiş yönüne döner; geri giderken ters döner
    let sap = if v > 0.35 { let a = aci(atan2(vy.x, vy.z) - d.yaw); if a.abs() > 1.85 { aci(a + PI) } else { a } } else { 0.0 }; s.kalca_sap += (sap.clamp(-0.95, 0.95) - s.kalca_sap) * yak(dt, 0.13);
    s.kosu += ((if v > 4.3 && d.nisan < 0.3 && d.dolum < 0.0 { 1.0 } else { 0.0 }) - s.kosu) * yak(dt, 0.12);
    // denge: ters sarkaç + gövde/bilek stratejisi (PD). Destek dışına çıkan "yakalama noktası" adım attırır.
    let w0 = (G / (0.95 - 0.35 * d.comel)).sqrt(); let kp = 1.9 * w0 * w0; let kd = 1.5 * w0; if sag { let ac = s.denge * (w0 * w0) - s.denge * kp - s.denge_v * kd; s.denge_v = s.denge_v + ac * dt; s.denge = s.denge + s.denge_v * dt; let l = s.denge.boy(); if l > 0.35 { s.denge = s.denge * (0.35 / l); } }
    let yakala = s.denge + s.denge_v * (1.0 / w0);
    // geri tepme yayları: yarı örtük Euler, 1/240 s alt adım (sert yay kararlı kalsın)
    let yeni = (d.ates.wrapping_sub(s.ates) & 15).min(3) /* ağda 4 bitlik sayaç gelir */; s.ates = d.ates; s.mermi_t += dt;
    if yeni > 0 { let k = yeni as f32; let r = zar(&mut s.tohum) - 0.5; s.tepme_v[0] += 1.15 * k; s.tepme_v[1] += (1.25 - 0.45 * d.nisan) * k; s.tepme_v[2] += r * 0.9 * k; s.govde_v += 0.42 * k; s.mermi_t = 0.0; }
    let n = (dt * 240.0).ceil().clamp(1.0, 16.0); let e = dt / n;
    for _ in 0..n as i32 {
        for (i, (kk, cc)) in [(1150.0, 38.0), (520.0, 27.0), (420.0, 26.0)].into_iter().enumerate() { s.tepme_v[i] += (-kk * s.tepme[i] - cc * s.tepme_v[i]) * e; s.tepme[i] += s.tepme_v[i] * e; }
        s.govde_v += (-190.0 * s.govde - 19.0 * s.govde_v) * e; s.govde += s.govde_v * e;
    }
    // adımlar
    let yuru = v > 0.25 && sag; let du = yerde(v); if yuru { s.faz += siklik(v) * 0.5 * dt; s.faz -= s.faz.floor(); }
    let tm = 2.0 / siklik(v);
    let iki = [s.ayak[0].basili, s.ayak[1].basili];
    for k in 0..2 {
        let mut a = s.ayak[k]; let yan = if k == 0 { 1.0 } else { -1.0 }; let hy = d.yaw + s.kalca_sap; let ey = ev(d, s, k);
        if yuru {
            let mut f = s.faz + 0.5 * k as f32; f -= f.floor(); let bas = f < du; let u = if bas { f / du } else { (f - du) / (1.0 - du) };
            if bas && !a.basili { a.kilit = v3(a.yer.x, zemin(a.yer.x, a.yer.z, d.yer.y).0, a.yer.z); a.basili = true; }
            if !bas && a.basili { a.basili = false; a.kalkis = a.yer; a.kyaw = a.yaw; a.t = u; }
            if bas { a.yer = a.kilit; a.egim = ayak_egimi(true, u, v); a.yukari = 0.0; } else {
                a.t = u.max(a.t); let u = a.t; let kalan = (1.0 - u) * (1.0 - du) * tm; let ort = kar(0.085, 0.045, yum(1.0, 3.0, v)); let q = Q::y(hy); let var = d.yer + q.dn(v3(yan * ort, 0.0, -0.01)) + vy * (kalan + 0.5 * du * tm) + yakala; let g = zemin(var.x, var.z, d.yer.y).0; let var = v3(var.x, g, var.z);
                let e = yum(0.0, 1.0, u) * 0.45 + u * 0.55; let mut p = a.kalkis.kar(var, e); a.yukari = salinim_yuksek(u, v); let altta = zemin(p.x, p.z, d.yer.y).0; p.y = p.y.max(altta); a.yer = p; a.yaw = a.kyaw + aci(hy + yan * 0.09 - a.kyaw) * e; a.egim = ayak_egimi(false, u, v);
            }
        } else {
            let hedefyaw = d.yaw + yan * 0.20 - if d.silah > 0.5 { 0.12 } else { 0.0 };
            if a.basili {
                a.egim *= 1.0 - yak(dt, 0.05); a.yukari = 0.0; a.yer = a.kilit; let uz = (ey - a.kilit).yatay().boy(); let dn = aci(hedefyaw - a.yaw).abs(); let acil = yakala.boy() > 0.13;
                let diger = (ev(d, s, 1 - k) - s.ayak[1 - k].yer).yatay().boy(); if sag && iki[1 - k] && s.ayak[1 - k].basili && (uz > 0.15 || dn > 0.62 || acil && uz > 0.05) && (uz >= diger || dn > 0.62) { a.basili = false; a.kalkis = a.yer; a.kyaw = a.yaw; a.t = 0.0; }
            }
            if !a.basili {
                a.t += dt / if yakala.boy() > 0.13 { 0.22 } else { 0.33 }; let u = kis(a.t); let e = yum(0.0, 1.0, u); let g = zemin(ey.x, ey.z, d.yer.y).0; a.yer = a.kalkis.kar(v3(ey.x, g, ey.z), e); a.yaw = a.kyaw + aci(hedefyaw - a.kyaw) * e; a.yukari = 0.055 * sin(PI * u); a.egim = -0.22 * sin(PI * u) + a.egim * 0.0;
                if u >= 1.0 { a.basili = true; a.kilit = a.yer; a.egim = 0.0; }
            }
        }
        s.ayak[k] = a;
    }
    // kalça yüksekliği: iki ayağın altındaki zeminin alçak tarafına yaslanır, yumuşak iner çıkar
    let (g0, g1) = (s.ayak[0].yer.y, s.ayak[1].yer.y); let gy = g0.min(g1) * 0.72 + g0.max(g1) * 0.28; s.zemin_y += (gy - s.zemin_y) * yak(dt, 0.06);
    if (s.zemin_y - d.yer.y).abs() > 0.6 { s.zemin_y = d.yer.y; }
    let f = TAU * (2.0 * s.faz - du); let kosma = yum(1.9, 2.6, v); let gnl = kar(0.017 * kis(v / 1.2), -0.032, kosma) * if yuru { 1.0 } else { 0.0 }; let hed = 0.940 - 0.36 * d.comel - 0.010 * kis(v / 2.0) - 0.022 * kosma + gnl * cos(f) - 0.006 * uyari; s.kalca_y += (hed - s.kalca_y) * yak(dt, if d.comel > 0.02 && d.comel < 0.98 { 0.07 } else { 0.028 });
    // bakış: sakkadlar (hedef 0.25-1.6 s'de bir değişir, tehdit sıklaştırır) ve kırpma
    if s.t > s.sonraki_bakis { let r = [zar(&mut s.tohum), zar(&mut s.tohum), zar(&mut s.tohum)]; let gg = kar(0.20, 0.07, d.nisan); s.bakis_eski = s.bakis; s.bakis = [(r[0] - 0.5) * gg * 2.0, (r[1] - 0.5) * gg]; s.sakkad_t = s.t; s.sonraki_bakis = s.t + kar(0.35, 1.7, r[2]) * (1.0 - 0.5 * uyari) * (1.0 + d.nisan); if zar(&mut s.tohum) < 0.18 { s.sonraki_kirp = s.t; } }
    if s.t > s.sonraki_kirp { s.kirp_t = s.t; s.sonraki_kirp = s.t + kar(1.6, 5.8, zar(&mut s.tohum)) * (1.0 + 1.5 * d.nisan); }
}
/// Ayağın dururken durması gereken yer: tüfekle sol ayak önde.
fn ev(d: &Durum, s: &Beden, k: usize) -> V3 { let yan = if k == 0 { 1.0 } else { -1.0 }; let one = d.silah * (0.105 + 0.11 * d.comel) * yan; let w0 = 3.2; let y = s.denge + s.denge_v * (1.0 / w0); let y = if y.boy() > 0.13 { y } else { V3::SIFIR }; d.yer + Q::y(d.yaw).dn(v3(yan * (0.105 + 0.035 * d.comel), 0.0, one - 0.01)) + y }
/// Darbe: itme (kg·m/s) ağırlık merkezine hız verir; ürkme refleksi canlı kişide etkiyi büyütür.
pub fn darbe(s: &mut Beden, itme: V3, kutle: f32) { s.denge_v = s.denge_v + itme.yatay() * (1.0 / kutle); s.govde_v += 0.6; }

// ---------------------------------------------------------------- iki kemikli kapalı çözüm
/// Kosinüs teoremi: kök a, hedef h, kemik boyları l1 l2, bükülme tarafı k. Dönen: (orta eklem, uç).
#[inline]
fn iki(a: V3, h: V3, l1: f32, l2: f32, k: V3) -> (V3, V3, V3) {
    let e = h - a; let l = e.boy().clamp((l1 - l2).abs() + 0.03, (l1 + l2) * 0.9985); let y = e.birim(); let c = ((l1 * l1 + l * l - l2 * l2) / (2.0 * l1 * l)).clamp(-1.0, 1.0); let k = k.dik(y).birim();
    (a + y * (l1 * c) + k * (l1 * (1.0 - c * c).sqrt()), a + y * l, k)
}
/// El takımı: dinlenmede parmak yönü ve avuç içi yönü.
#[inline]
fn el_taban(s: usize) -> (V3, V3) {
    let (w, o, i, c) = if s == 0 { (WRIST_L, FINGER3_1_L, FINGER2_1_L, FINGER5_1_L) } else { (WRIST_R, FINGER3_1_R, FINGER2_1_R, FINGER5_1_R) };
    let f = (b(o) - b(w)).birim(); let e = (b(i) - b(c)).dik(f).birim(); let n = f.cap(e); (f, if n.y > 0.0 { -n } else { n })
}

/// Kavrama: silah uzayında el yönü, avuç yönü, bilek konumu ve parmak açıları (bir kez hesaplanır).
#[derive(Clone, Copy, Debug)]
pub struct Kavrama { pub q: Q, pub bilek: V3, pub aci: [[f32; 3]; 5], pub temas: [f32; 5] }
pub struct Kavramalar { pub sag: Kavrama, pub sol: Kavrama, pub sarjor: Kavrama }
const PARMAK_R: [[f32; 3]; 5] = [[0.0115, 0.0105, 0.0095], [0.0098, 0.0088, 0.0078], [0.0098, 0.0090, 0.0080], [0.0094, 0.0085, 0.0075], [0.0085, 0.0075, 0.0068]];
/// Parmak ucu dokusunun ezilmesi (m): ilk 1-2 N'de hızla ezilir, sonra sertleşir. Üst sınır 2.6 mm (varsayım, bkz. BENIOKU).
pub fn ezilme(kuvvet: f32) -> f32 { 0.0026 * (1.0 - 1.0 / (1.0 + kuvvet / 1.6 + (kuvvet / 1.6) * (kuvvet / 1.6) * 0.5)) }
fn kapsul_uz(p: V3, a: V3, c: V3) -> f32 { let e = c - a; let t = kis((p - a).ic(e) / e.ic(e)); (p - a - e * t).boy() }

/// Parmak zinciri: el dönmesi q ve açılarla üç eklemin dönme ve yerleri.
#[inline]
fn parmak(s: usize, i: usize, q: Q, bil: V3, a: [f32; 3]) -> ([Q; 3], [V3; 3], V3) {
    let k0 = if s == 0 { FINGER1_1_L } else { FINGER1_1_R } + i * 3; let w = b(if s == 0 { WRIST_L } else { WRIST_R }); let (f, n) = el_taban(s);
    let (e1, e2) = if i == 0 { // başparmak: önce karşıya gelme (opozisyon), sonra bükülme
        let y = (b(k0 + 1) - b(k0)).birim(); let i5 = (b(if s == 0 { FINGER5_1_L } else { FINGER5_1_R }) - b(if s == 0 { FINGER2_1_L } else { FINGER2_1_R })).birim(); let h = (n * 0.75 + i5 * 0.65).dik(y).birim(); (y.cap(h), y.cap((n * 0.25 + i5).dik(y).birim()))
    } else { let e = f.cap(n).birim(); (e, e) };
    let mut r = q; let mut p = bil + q.dn(b(k0) - w); let mut qs = [q; 3]; let mut ps = [p; 3];
    for j in 0..3 { r = r * Q::eks(if j == 0 { e1 } else { e2 }, a[j]); qs[j] = r; ps[j] = p; if j < 2 { p = p + r.dn(b(k0 + j + 1) - b(k0 + j)); } }
    (qs, ps, p + r.dn(V3::d(UC[k0 + 2]) - b(k0 + 2)))
}
/// Parmakları, silindir/kapsül yüzeyine değene kadar kapatır. Son iki eklem birlikte bükülür (DIP ≈ 2/3 PIP).
fn kavra(s: usize, q: Q, bil: V3, a: V3, c: V3, r: f32, bas_acik: f32) -> Kavrama {
    let mut k = Kavrama { q, bilek: bil, aci: [[0.0; 3]; 5], temas: [0.0; 5] };
    for i in 0..5 {
        let rf = PARMAK_R[i]; let mut t = if i == 0 { [bas_acik, 0.0, 0.0] } else { [-0.08, 0.06, 0.04] }; let dol = |t: [f32; 3], j: usize, o: f32| { let (_, ps, uc) = parmak(s, i, q, bil, t); let e = if j < 2 { ps[j + 1] } else { uc }; kapsul_uz(ps[j].kar(e, o), a, c) - r - rf[j] };
        let sinir = if i == 0 { 0.75 } else { 1.45 }; while t[0] < sinir && dol(t, 0, 0.85) > 0.0 && dol(t, 1, 0.5) > 0.0 { t[0] += 0.03; }
        let mut g = 9.0f32; while t[1] < if i == 0 { 1.0 } else { 1.75 } { let m = dol(t, 1, 0.8).min(dol(t, 2, 0.6)); g = g.min(m); if m <= 0.0 { break; } t[1] += 0.03; t[2] = t[1] * 0.62; }
        while t[2] < 1.25 && dol(t, 2, 0.85) > 0.0 { t[2] += 0.03; }
        k.aci[i] = t; k.temas[i] = dol(t, 2, 0.85);
    }
    k
}
impl Kavramalar {
    pub const KABZA: (V3, V3, f32) = (v3(0.0, -0.052, -0.013), v3(0.0, 0.010, 0.006), 0.0135);
    pub const KUNDAK: (V3, V3, f32) = (v3(0.0, 0.064, 0.20), v3(0.0, 0.066, 0.37), 0.0185);
    pub const SARJORK: (V3, V3, f32) = (v3(0.0, -0.13, 0.225), v3(0.0, 0.03, 0.150), 0.0150);
    pub fn kur() -> Kavramalar {
        let yap = |s: usize, f1: V3, n1: V3, kap: (V3, V3, f32), t: f32, ile: f32, bas: f32| { let (f, n) = el_taban(s); let q = Q::yonel(f, n, f1.birim(), n1.birim()); let f1 = f1.birim(); let n1 = n1.dik(f1).birim(); let m = kap.0.kar(kap.1, t); kavra(s, q, m - f1 * ile - n1 * (kap.2 + 0.0155), kap.0, kap.1, kap.2, bas) };
        Kavramalar { sag: yap(1, v3(0.22, -0.34, 0.90), v3(1.0, 0.0, -0.10), Self::KABZA, 0.52, 0.074, 0.10), sol: yap(0, v3(-0.62, 0.20, 0.62), v3(-0.42, 0.95, 0.0), Self::KUNDAK, 0.50, 0.078, -0.15), sarjor: yap(0, v3(-0.35, 0.18, 0.92), v3(-1.0, 0.0, 0.0), Self::SARJORK, 0.35, 0.074, -0.05) }
    }
}

// ---------------------------------------------------------------- tüm beden
struct Kol { yan: f32, kop: usize, om: usize, u1: usize, u2: usize, f1: usize, f2: usize, el: usize }
const KOL: [Kol; 2] = [Kol { yan: 1.0, kop: CLAVICLE_L, om: SHOULDER01_L, u1: UPPERARM01_L, u2: UPPERARM02_L, f1: LOWERARM01_L, f2: LOWERARM02_L, el: WRIST_L }, Kol { yan: -1.0, kop: CLAVICLE_R, om: SHOULDER01_R, u1: UPPERARM01_R, u2: UPPERARM02_R, f1: LOWERARM01_R, f2: LOWERARM02_R, el: WRIST_R }];
const BACAK: [[usize; 6]; 2] = [[UPPERLEG01_L, UPPERLEG02_L, LOWERLEG01_L, LOWERLEG02_L, FOOT_L, TOE2_1_L], [UPPERLEG01_R, UPPERLEG02_R, LOWERLEG01_R, LOWERLEG02_R, FOOT_R, TOE2_1_R]];

/// Durum + bellekten 80 kemiğin dünya dönmesini ve yerini kurar. Yineleme yok; maliyet sabit.
/// titre: 12 titreme kanalı, soluk: göğüs açılması, kuvvet: kavrama kuvveti (N, parmak ezilmesi için).
pub fn poz(d: &Durum, s: &Beden, kv: &Kavramalar, titre: &[f32; 12], soluk: f32, kuvvet: f32, z: &mut Poz) {
    let v = d.hiz.yatay().boy(); let olu = if d.olum >= 0.0 { yum(0.0, 0.85, d.olum) } else { 0.0 }; let can = 1.0 - olu; let yuru = kis((v - 0.2) / 0.8) * can; let kosma = yum(1.9, 2.8, v); let du = yerde(v); let f = TAU * s.faz; let tuf = d.silah * can; let nis = d.nisan * tuf;
    let hazir = (1.0 - s.kosu) * tuf; let hy = d.yaw + s.kalca_sap * can; let q_h = Q::y(hy); let q_b = Q::y(d.yaw);
    // kalça: çapraz dönme, düşen taraf, öne yatma
    let kd = -kar(0.075, 0.13, kosma) * cos(f) * yuru; let kl = 0.055 * cos(f - PI * du) * yuru; let yt = s.yatma + s.denge * 0.5; let yl = q_h.ters().dn(yt);
    let sap_dur = -0.20 * hazir * (1.0 - yuru); // tüfekle dururken kalça da hafif yan
    let mut qk = Q::y(sap_dur) * q_h * Q::y(kd) * Q::z(kl - yl.x * 0.6) * Q::x(yl.z * 0.75 + 0.05 * kosma + 0.24 * d.comel);
    let yan_kay = 0.018 * cos(f - PI * du) * yuru; let mut kok = v3(d.yer.x, s.zemin_y + s.kalca_y, d.yer.z) + q_h.dn(v3(yan_kay, 0.0, -0.045 - 0.075 * d.comel)) + s.denge;
    if olu > 0.0 { let g = kis(d.olum * 2.2); let dus = 0.5 * G * (d.olum * 0.80) * (d.olum * 0.80); kok.y = (kok.y - dus).max(s.zemin_y + 0.13); kok = kok + q_b.dn(v3(0.10, 0.0, -0.42)) * olu; qk = (q_b * Q::x(-1.45 * yum(0.15, 1.0, olu)) * Q::z(0.25 * g * olu)).birim(); }
    // bacaklar: destek ayağı kalçayı aşağı çeker
    let l1 = (b(LOWERLEG01_L) - b(UPPERLEG01_L)).boy(); let l2 = (b(FOOT_L) - b(LOWERLEG01_L)).boy(); let bkok = b(ROOT); let mut bl = [(V3::SIFIR, Q::BIR); 2];
    for k in 0..2 {
        let a = &s.ayak[k]; let mut e = bilek(a.yer + V3::Y * a.yukari, Q::y(a.yaw), a.egim);
        if olu > 0.0 { let ya = if k == 0 { 1.0 } else { -1.0 }; let h = kok + q_b.dn(v3(ya * (0.17 + 0.05 * ya), 0.0, 0.72 - 0.14 * k as f32)); let h = v3(h.x, s.zemin_y + 0.075, h.z); e = (e.0.kar(h, olu), e.1.kar(q_b * Q::x(-1.0) * Q::z(-ya * 0.7), olu)); }
        bl[k] = e; let h = kok + qk.dn(b(BACAK[k][0]) - bkok); let dy = (e.0 - h).yatay().boy(); let uz = (l1 + l2) * 0.994; let enust = e.0.y + (uz * uz - dy * dy).max(0.01).sqrt(); if a.basili && h.y > enust && olu == 0.0 { kok.y -= h.y - enust; }
    }
    z.q[ROOT] = qk; z.p[ROOT] = kok;
    // gövde: kalçadan göğse beş omurda paylaşılan dönüş
    let bl_ = -0.44 * hazir * (1.0 - 0.25 * yuru); let kosu_don = kar(0.09, 0.17, kosma) * cos(f) * yuru * (1.0 - 0.75 * hazir); let yb = q_b.ters().dn(yt);
    let gp = d.pitch * can; let one = yb.z * 0.9 + 0.07 * hazir + 0.10 * nis + 0.10 * kosma + 0.16 * d.comel - soluk * 0.018 - s.govde * 0.9; let mut qg = q_b * Q::x(-gp * (0.62 + 0.30 * kis(gp) * nis)) * Q::y(bl_ + kosu_don) * Q::z(-yb.x * 0.7 - kl * 0.8) * Q::x(one);
    if olu > 0.0 { qg = qg.kar(qk * Q::x(0.12) * Q::y(0.2), olu); }
    let zincir = |z: &mut Poz, k: usize, q: Q| { let a = ATA[k] as usize; z.p[k] = z.p[a] + z.q[a].dn(b(k) - b(a)); z.q[k] = q; };
    for (k, o) in [(SPINE05, 0.18), (SPINE04, 0.40), (SPINE03, 0.66), (SPINE02, 0.86), (SPINE01, 1.0)] { zincir(z, k, qk.kar(qg, o)); }
    // boyun ve baş: bakış dünya yönünde sabit kalır (vestibülo-oküler dengeleme); nişanda yanak dipçiğe yatar
    let mut qh = q_b * Q::x(-gp) * Q::z(0.17 * nis) * Q::x(0.03 + s.govde * 0.35); if olu > 0.0 { qh = qh.kar(qg * Q::y(0.5) * Q::x(-0.2), olu); }
    let eg = Q::x(0.30 * hazir + 0.22 * nis + 0.12 * kosma); for (k, o) in [(NECK01, 0.22), (NECK02, 0.48), (NECK03, 0.76)] { let q = qg.kar(qh, o); let e = Q::BIR.kar(eg, 1.0 - o * 0.6); zincir(z, k, q * e); }
    zincir(z, HEAD, qh); zincir(z, JAW, qh * Q::x(-0.006 + 0.065 * kis(soluk - 0.55) + 0.22 * olu)); zincir(z, EYE_L, qh); zincir(z, EYE_R, qh);
    // silah
    let gz = |z: &Poz, v: V3| z.p[SPINE01] + z.q[SPINE01].dn(v - b(SPINE01)); let cep = gz(z, v3(-0.128, 1.468, 0.125 - 0.010 * soluk)); let goz = z.p[HEAD] + qh.dn(V3::d([GOZ[1][0], GOZ[1][1], GOZ[1][2]]) - b(HEAD));
    let dl = if d.dolum >= 0.0 { sin(PI * kis(d.dolum)).powf(0.5) * can } else { 0.0 }; let sw = Q::y(titre[0] * 1.4 + s.tepme[2]) * Q::x(-(titre[1] * 1.4 + soluk * 0.0045 * (1.0 - 0.6 * nis) + s.tepme[1])) * Q::z(titre[2] * 2.0);
    let qs_h = q_b * Q::x(-gp + 0.03 + 0.10 * dl) * sw * Q::z(0.02 + 0.42 * dl); let ps_h = cep - qs_h.dn(v3(0.0, 0.014, -0.258 + s.tepme[0]));
    let qs_n = q_b * Q::x(-gp) * sw; let ps_n = goz - qs_n.dn(v3(0.0, 0.1235, -0.190 + s.tepme[0]));
    let sal = sin(f) * 0.05 * yuru; let qs_k = qg * Q::y(0.80 + sal) * Q::x(-0.62); let ps_k = gz(z, v3(-0.13, 1.235 + 0.012 * cos(2.0 * f) * yuru, 0.255)); // koşu: çapraz taşıma, namlu yukarı solda
    let (qs, ps) = { let a = (qs_k.kar(qs_h, hazir), ps_k.kar(ps_h, hazir)); let n = nis * (1.0 - dl) * (1.0 - s.kosu); (a.0.kar(qs_n, n), a.1.kar(ps_n, n)) };
    let (qs, ps) = if olu > 0.0 && d.silah > 0.5 { let yr = v3(d.yer.x, s.zemin_y + 0.03, d.yer.z) + q_b.dn(v3(-0.45, 0.0, 0.25)); let o = yum(0.0, 0.7, d.olum); (qs.kar(q_b * Q::y(0.7) * Q::z(1.5), o), ps.kar(yr, o)) } else { (qs, ps) };
    z.q[SILAH] = qs; z.p[SILAH] = ps; let sg = |v: V3| ps + qs.dn(v);
    // şarjör değiştirme: el kundaktan şarjöre, çeker, kemere, yenisini takar, sürgüye dokunur, kundağa
    let kemer = z.p[ROOT] + qk.dn(v3(0.17, 0.05, 0.15)); let u = d.dolum.max(0.0); let el_s = sg(kv.sol.bilek); let el_m = sg(kv.sarjor.bilek); let el_c = sg(kv.sarjor.bilek + v3(0.02, -0.22, 0.05)); let el_k = kemer - qk.dn(v3(-0.02, 0.0, 0.05)); let el_y = sg(v3(0.040, 0.035, 0.02));
    let an: [(f32, V3, f32); 8] = [(0.0, el_s, 0.0), (0.16, el_m, 1.0), (0.24, el_m, 1.0), (0.36, el_c, 1.0), (0.52, el_k, 1.0), (0.72, el_c, 1.0), (0.80, el_m, 1.0), (1.0, el_s, 0.0)];
    let (mut sol_p, mut sol_m) = (el_s, 0.0); if d.dolum >= 0.0 { for w in an.windows(2) { if u >= w[0].0 && u <= w[1].0 { let e = yum(w[0].0, w[1].0, u); sol_p = w[0].1.kar(w[1].1, e); sol_m = kar(w[0].2, w[1].2, e); } } if u > 0.84 && u < 0.93 { let e = sin(PI * (u - 0.84) / 0.09); sol_p = sol_p.kar(el_y, e * 0.8); } }
    let q_sol = (qs * kv.sol.q).kar(qs * kv.sarjor.q, sol_m); let q_sag = qs * kv.sag.q;
    // şarjör, tutulduğu sürece ele bağlı
    let elde = d.dolum >= 0.0 && u > 0.22 && u < 0.80; if elde { let fark = q_sol * kv.sarjor.q.ters(); z.q[SARJOR] = fark; z.p[SARJOR] = sol_p - fark.dn(kv.sarjor.bilek); } else { z.q[SARJOR] = qs; z.p[SARJOR] = ps; }
    let tet = v3(0.0, 0.040, 0.060); z.q[TETIK] = qs * Q::x(0.26 * d.tetik); z.p[TETIK] = sg(tet) - z.q[TETIK].dn(tet);
    // kollar
    for (k, c) in KOL.iter().enumerate() {
        let bos = 1.0 - tuf; let sln = sin(f + if k == 0 { PI } else { 0.0 } + 0.35); let rahat_q; let rahat_p;
        { let (fb, nb) = el_taban(k); let ks = kar(0.42, 0.75, kosma) * yuru * sln; let bk = kar(0.10, 1.35, kosma); let (o, _) = { let a = z.p[SPINE01] + z.q[SPINE01].dn(b(c.u1) - b(SPINE01)); (a, 0) }; let qk_ = qg * Q::x(-ks); let di = qk_.dn(v3(c.yan * 0.13, -0.262, -0.015)); let qo = qk_ * Q::x(-(0.22 + bk + 0.25 * ks.max(0.0))); let yn = qo.dn(v3(c.yan * -0.03, -0.268, 0.0)); rahat_p = o + di + yn; let fd = qo.dn(v3(c.yan * -0.05, -1.0, 0.10)); rahat_q = Q::yonel(fb, nb, fd.birim(), qo.dn(v3(-c.yan, 0.0, -0.25)).birim()); }
        let (mut hp, mut hq) = if k == 0 { (sol_p, q_sol) } else { (sg(kv.sag.bilek), q_sag) }; if bos > 0.0 { hp = hp.kar(rahat_p, bos); hq = hq.kar(rahat_q, bos); } let _ = titre;
        if olu > 0.0 { let yr = z.p[SPINE01] + q_b.dn(v3(c.yan * 0.52, 0.0, 0.05 - 0.25 * k as f32)); let yr = v3(yr.x, s.zemin_y + 0.05, yr.z); hp = hp.kar(yr, olu); }
        // köprücük: el öne/yukarı gidince omuz da gider (skapulohumeral ritim)
        let qg1 = z.q[SPINE01]; let om0 = z.p[SPINE01] + qg1.dn(b(c.u1) - b(SPINE01)); let yr = qg1.ters().dn(hp - om0); let kal = kis((yr.y + 0.18) * 1.0) * 0.30 + soluk * 0.022 + 0.09 * nis; let ile = kis((yr.z - 0.12) * 1.1) * 0.34 + if k == 1 { -s.tepme[0] * 5.0 } else { 0.0 };
        zincir(z, c.kop, qg1 * Q::y(-c.yan * ile) * Q::z(c.yan * kal)); let qkop = z.q[c.kop]; let om = z.p[c.kop] + qkop.dn(b(c.u1) - b(c.kop));
        let (bo, bd, bw) = (b(c.u1), b(c.f1), b(c.el)); let ku = kar(1.0, 0.35, bos); let kut = qg1.dn(v3(c.yan * (0.62 - 0.35 * nis * (1.0 - k as f32)) * ku + c.yan * 0.12, -0.92 * ku, -0.20 - 0.9 * bos)); let (di, uc, yan) = iki(om, hp, (bd - bo).boy(), (bw - bd).boy(), kut);
        let bk = (bd - bo).dik((bw - bo).birim()).birim(); let qu = Q::yonel((bd - bo).birim(), bk, (di - om).birim(), yan); let qf = Q::yonel((bw - bd).birim(), bk, (uc - di).birim(), yan);
        // burulma dağılımı: omuzda üst kolun dönüşü, ön kolda bileğin dönüşü kemik boyunca paylaşılır (deri bükülmez)
        let eu = (bd - bo).birim(); let r = qkop.ters() * qu; let tw = r.burulma(eu); let q1 = qkop * r * Q::BIR.kar(tw, 0.55).ters(); let ef = (bw - bd).birim(); let te = (qf.ters() * hq).burulma(ef);
        zincir(z, c.om, qkop.kar(q1, 0.28)); z.p[c.u1] = om; z.q[c.u1] = q1.birim(); z.p[c.u2] = om + (di - om) * ((b(c.u2) - bo).boy() / (bd - bo).boy()); z.q[c.u2] = qu; z.p[c.f1] = di; z.q[c.f1] = (qf * Q::BIR.kar(te, 0.22)).birim(); z.p[c.f2] = di + (uc - di) * ((b(c.f2) - bd).boy() / (bw - bd).boy()); z.q[c.f2] = (qf * Q::BIR.kar(te, 0.68)).birim(); z.p[c.el] = uc; z.q[c.el] = hq;
        let mk = c.el + 1; for j in 0..4 { z.p[mk + j] = uc + hq.dn(b(mk + j) - bw); z.q[mk + j] = hq; }
        // parmaklar: kavrama açıları; kuvvet artınca doku ezilir, eklem biraz daha kapanır
        let g = if k == 0 { &kv.sol } else { &kv.sag }; let ez = ezilme(kuvvet); let fk = c.el + 5;
        for i in 0..5 {
            let mut a = g.aci[i]; if k == 0 && sol_m > 0.0 { for (j, a) in a.iter_mut().enumerate() { *a = kar(*a, kv.sarjor.aci[i][j], sol_m); } }
            let gev = [0.10, 0.24, 0.28, 0.33, 0.38][i]; let br = bos.max(olu); for (j, a) in a.iter_mut().enumerate() { *a = kar(*a, gev * [1.0, 1.5, 0.9][j], br); }
            if tuf > 0.0 { a[2] += ez / 0.022 * 0.35 * tuf; if k == 1 && i == 1 { let dy = [0.18 + 0.10 * d.tetik, 0.62 + 0.42 * d.tetik, 0.30 + 0.16 * d.tetik]; let uz = [0.02, 0.10, 0.06]; let h = kis(d.nisan + d.tetik + 0.55); for j in 0..3 { a[j] = kar(a[j], kar(uz[j], dy[j], h), tuf); } } }
            a[0] += titre[3 + i + k * 4] * 1.5; let (q3, p3, _) = parmak(k, i, hq, uc, a); for j in 0..3 { z.q[fk + i * 3 + j] = q3[j]; z.p[fk + i * 3 + j] = p3[j]; }
        }
    }
    // bacaklar: kalça -> diz -> bilek
    for k in 0..2 {
        let c = &BACAK[k]; let ya = if k == 0 { 1.0 } else { -1.0 }; let (bh, bd, bw) = (b(c[0]), b(c[2]), b(c[4])); let h = z.p[ROOT] + qk.dn(bh - bkok); let (hp, hq) = bl[k]; let ay = s.ayak[k].yaw; let on = Q::y(ay * 0.0 + hy + aci(ay - hy) * 0.6).dn(v3(ya * (0.10 + 0.16 * d.comel), 0.0, 1.0)); let on = if olu > 0.0 { on.kar(V3::Y, olu) } else { on };
        let (di, uc, yan) = iki(h, hp, l1, l2, on); let bk = v3(0.0, 0.0, 1.0); let qu = Q::yonel((bd - bh).birim(), bk, (di - h).birim(), yan); let qf = Q::yonel((bw - bd).birim(), bk, (uc - di).birim(), yan); let eu = (bd - bh).birim(); let tw = (qk.ters() * qu).burulma(eu);
        z.p[c[0]] = h; z.q[c[0]] = (qu * Q::BIR.kar(tw, 0.5).ters()).birim(); z.p[c[1]] = h + (di - h) * ((b(c[1]) - bh).boy() / l1); z.q[c[1]] = qu; let te = (qf.ters() * hq).burulma((bw - bd).birim()); z.p[c[2]] = di; z.q[c[2]] = qf; z.p[c[3]] = di + (uc - di) * ((b(c[3]) - bd).boy() / l2); z.q[c[3]] = (qf * Q::BIR.kar(te, 0.5)).birim(); z.p[c[4]] = uc; z.q[c[4]] = hq;
        // parmak bükülmesi: topuk kalkınca ayak parmakları yerde düz kalır
        let e = s.ayak[k].egim; let dz = if s.ayak[k].basili { -(-e).max(0.0) } else { e.min(0.0) * 0.35 }; z.q[c[5]] = hq * Q::x(dz * can); z.p[c[5]] = uc + hq.dn(b(c[5]) - bw);
    }
    kapsuller(z);
}
/// Çarpışma/isabet bedeni: 16 kapsül. Ölçüler modelin kendi kesitlerinden.
fn kapsuller(z: &mut Poz) {
    let n = |z: &Poz, k: usize, v: V3| z.p[k] + z.q[k].dn(v - b(k)); let k = |a: V3, ra: f32, c: V3, rb: f32| Kapsul { a, ra, b: c, rb };
    let mut o = [Kapsul { a: V3::SIFIR, ra: 0.0, b: V3::SIFIR, rb: 0.0 }; NKAP];
    o[0] = k(n(z, HEAD, v3(0.0, 1.655, 0.075)), 0.075, n(z, HEAD, v3(0.0, 1.708, 0.045)), 0.092); o[1] = k(n(z, NECK01, v3(0.0, 1.52, 0.0)), 0.062, n(z, NECK03, v3(0.0, 1.61, 0.03)), 0.058);
    o[2] = k(n(z, SPINE01, v3(0.085, 1.40, 0.018)), 0.098, n(z, SPINE01, v3(-0.085, 1.40, 0.018)), 0.098); o[3] = k(n(z, SPINE02, v3(0.065, 1.27, 0.02)), 0.102, n(z, SPINE02, v3(-0.065, 1.27, 0.02)), 0.102);
    o[4] = k(n(z, SPINE04, v3(0.05, 1.11, 0.018)), 0.100, n(z, SPINE04, v3(-0.05, 1.11, 0.018)), 0.100); o[5] = k(n(z, ROOT, v3(0.075, 0.96, -0.005)), 0.105, n(z, ROOT, v3(-0.075, 0.96, -0.005)), 0.105);
    for s in 0..2 { let c = &KOL[s]; o[6 + s * 2] = k(z.p[c.u1], 0.054, z.p[c.f1], 0.043); o[7 + s * 2] = k(z.p[c.f1], 0.043, z.p[c.el] + z.q[c.el].dn(b(c.el + 2) - b(c.el)), 0.032); let l = &BACAK[s]; o[10 + s * 3] = k(z.p[l[0]], 0.088, z.p[l[2]], 0.058); o[11 + s * 3] = k(z.p[l[2]], 0.056, z.p[l[4]], 0.043); o[12 + s * 3] = k(z.p[l[4]] + z.q[l[4]].dn(v3(0.0, -0.035, -0.02)), 0.042, z.p[l[5]] + z.q[l[5]].dn(v3(0.0, 0.0, 0.03)), 0.032); }
    z.kapsul = o;
}
/// Sunucunun geri sarması için belleksiz poz: ayaklar evreden hesaplanır (tests::belleksiz_fark tarayıcıdakiyle farkı ölçer).
pub fn anlik(d: &Durum, faz: f32, kv: &Kavramalar, z: &mut Poz) {
    let v = d.hiz.yatay(); let h = v.boy(); let mut s = Beden { faz, oncekihiz: d.hiz, zemin_y: d.yer.y, oturdu: true, ..Beden::default() }; let sap = if h > 0.35 { let a = aci(atan2(v.x, v.z) - d.yaw); if a.abs() > 1.85 { aci(a + PI) } else { a } } else { 0.0 }; s.kalca_sap = sap.clamp(-0.95, 0.95); s.kosu = if h > 4.3 && d.nisan < 0.3 && d.dolum < 0.0 { 1.0 } else { 0.0 }; s.yatma = v * 0.022;
    let du = yerde(h); let tm = 2.0 / siklik(h); let ko = yum(1.9, 2.6, h); let yuru = h > 0.25; s.kalca_y = 0.940 - 0.36 * d.comel - 0.010 * kis(h / 2.0) - 0.022 * ko + if yuru { kar(0.017 * kis(h / 1.2), -0.032, ko) * cos(TAU * (2.0 * faz - du)) } else { 0.0 };
    for k in 0..2 { let yan = if k == 0 { 1.0 } else { -1.0 }; let hy = d.yaw + s.kalca_sap; if !yuru { let e = ev(d, &s, k); s.ayak[k] = Ayak { yer: e, yaw: d.yaw + yan * 0.20 - 0.12, basili: true, ..Ayak::default() }; continue; } let mut f = faz + 0.5 * k as f32; f -= f.floor(); let ort = kar(0.085, 0.045, yum(1.0, 3.0, h)); let y = d.yer + Q::y(hy).dn(v3(yan * ort, 0.0, -0.01)); let a = 0.5 * du * tm; let (bas, u) = if f < du { (true, f / du) } else { (false, (f - du) / (1.0 - du)) }; let o = if bas { a * (1.0 - 2.0 * u) } else { let e = yum(0.0, 1.0, u) * 0.45 + u * 0.55; let tk = u * (1.0 - du) * tm; (-a - tk) * (1.0 - e) + ((1.0 - u) * (1.0 - du) * tm + a) * e }; s.ayak[k] = Ayak { yer: y + v * o, yaw: hy + yan * 0.09, basili: bas, egim: ayak_egimi(bas, u, h), yukari: if bas { 0.0 } else { salinim_yuksek(u, h) }, ..Ayak::default() }; }
    poz(d, &s, kv, &[0.0; 12], 0.0, 6.0, z);
}

#[cfg(test)]
mod tests {
    use super::*;
    fn duz(_: f32, _: f32, _: f32) -> (f32, V3) { (0.0, V3::Y) }
    fn aci3(a: V3, m: V3, c: V3) -> f32 { let r = (a - m).birim().ic((c - m).birim()); 180.0 - acos(r) * 57.2958 }
    fn yurut(v: f32, sn: f32, mut is: impl FnMut(f32, &Durum, &Beden, &Poz)) { let kv = Kavramalar::kur(); let mut s = Beden::default(); let mut d = Durum { hiz: v3(0.0, 0.0, v), silah: 0.0, ..Durum::default() }; let mut z = Poz::BOS; let dt = 1.0 / 120.0; for i in 0..(sn / dt) as usize { d.yer = d.yer + d.hiz * dt; ilerlet(&d, &mut s, &duz, dt, 0.0); poz(&d, &s, &kv, &[0.0; 12], 0.0, 6.0, &mut z); is(i as f32 * dt, &d, &s, &z); } }
    /// Klinik yürüyüş verisi: diz salınımda ~60°, yük almada 10-25°, kalça açıklığı ~40°.
    #[test] fn yuruyus_acilari() {
        let (mut enb, mut yuk, mut kmin, mut kmax) = (0f32, 0f32, 99f32, -99f32); yurut(1.35, 6.0, |t, _, s, z| { if t < 3.0 { return; } let d = aci3(z.p[UPPERLEG01_L], z.p[LOWERLEG01_L], z.p[FOOT_L]); enb = enb.max(d); if s.faz > 0.05 && s.faz < 0.22 { yuk = yuk.max(d); } let u = z.p[LOWERLEG01_L] - z.p[UPPERLEG01_L]; let k = atan2(u.z, -u.y) * 57.2958; kmin = kmin.min(k); kmax = kmax.max(k); });
        println!("yürüyüş 1.35 m/s: diz salınım {enb:.0}°, yük alma {yuk:.0}°, kalça açıklığı {:.0}°", kmax - kmin); assert!((50.0..75.0).contains(&enb) && (6.0..30.0).contains(&yuk) && (32.0..52.0).contains(&(kmax - kmin)));
        let mut e = 0f32; yurut(5.0, 4.0, |t, _, _, z| if t > 2.0 { e = e.max(aci3(z.p[UPPERLEG01_L], z.p[LOWERLEG01_L], z.p[FOOT_L])); }); println!("koşu 5 m/s: diz en çok {e:.0}°"); assert!((80.0..135.0).contains(&e));
    }
    /// Basılı ayak yerde kaymamalı.
    #[test] fn ayak_kaymaz() { for v in [0.8, 1.4, 2.4, 3.5, 5.2] { let mut on = [None; 2]; let mut kay = 0f32; yurut(v, 5.0, |t, _, s, _| for k in 0..2 { let a = s.ayak[k]; if a.basili && t > 0.5 { if let Some(p) = on[k] { let p: V3 = p; kay = kay.max((a.yer - p).yatay().boy()); } on[k] = Some(a.yer); } else { on[k] = None; } }); println!("{v} m/s: basılı ayak kayması {:.3} mm/kare", kay * 1000.0); assert!(kay < 1e-4); } }
    #[test] fn uzuvlar_kopmaz() { // kemik boyu her pozda sabit, sonsuz yok
        let kv = Kavramalar::kur(); let mut z = Poz::BOS; let mut t = 7u32; let mut enb = 0f32; for i in 0..20000 { let mut r = |a: f32, c: f32| kar(a, c, zar(&mut t)); let d = Durum { yer: v3(0.0, 0.0, 0.0), hiz: v3(r(-5.0, 5.0), 0.0, r(-5.0, 5.0)), yaw: r(-3.0, 3.0), pitch: r(-1.4, 1.4), comel: r(0.0, 1.0), nisan: r(0.0, 1.0), silah: (i % 3 != 0) as i32 as f32, dolum: if i % 5 == 0 { r(0.0, 1.0) } else { -1.0 }, olum: if i % 11 == 0 { r(0.0, 2.0) } else { -1.0 }, tetik: r(0.0, 1.0), ates: 0 }; let f = r(0.0, 1.0); anlik(&d, f, &kv, &mut z); for k in 0..KEMIK { assert!(z.p[k].boy() < 9.0 && (z.q[k].x * z.q[k].x + z.q[k].y * z.q[k].y + z.q[k].z * z.q[k].z + z.q[k].w * z.q[k].w - 1.0).abs() < 1e-2, "{i} {k} {:?} {:?}", z.p[k], z.q[k]); } for (a, c) in [(UPPERARM01_L, LOWERARM01_L), (LOWERARM01_L, WRIST_L), (UPPERARM01_R, LOWERARM01_R), (UPPERLEG01_L, LOWERLEG01_L), (LOWERLEG01_R, FOOT_R)] { enb = enb.max(((z.p[a] - z.p[c]).boy() - (b(a) - b(c)).boy()).abs()); } } println!("en büyük kemik boyu sapması {:.4} mm", enb * 1000.0); assert!(enb < 1e-4); }
    #[test] fn kosarken_eller_silahta() { let kv = Kavramalar::kur(); let mut z = Poz::BOS; let mut e = [0f32; 2]; for k in 0..40 { anlik(&Durum { hiz: v3(0.0, 0.0, 5.4), ..Durum::default() }, k as f32 / 40.0, &kv, &mut z); let sg = |v: V3| z.p[SILAH] + z.q[SILAH].dn(v); e[0] = e[0].max((z.p[WRIST_L] - sg(kv.sol.bilek)).boy()); e[1] = e[1].max((z.p[WRIST_R] - sg(kv.sag.bilek)).boy()); } println!("koşu el sapması mm sol {:.1} sağ {:.1}", e[0] * 1e3, e[1] * 1e3); assert!(e[0] < 0.015 && e[1] < 0.015); }
    #[test] fn eller_silahta() { let kv = Kavramalar::kur(); for (a, k) in [("sağ", &kv.sag), ("sol", &kv.sol), ("şarjör", &kv.sarjor)] { println!("{a}: açı {:?} boşluk mm {:?}", k.aci.map(|x| x.map(|y| (y * 57.3).round())), k.temas.map(|x| (x * 1000.0).round())); } let mut z = Poz::BOS; for n in [0.0, 1.0] { for p in [-0.9, 0.0, 0.9] { anlik(&Durum { nisan: n, pitch: p, ..Durum::default() }, 0.0, &kv, &mut z); let sg = |v: V3| z.p[SILAH] + z.q[SILAH].dn(v); let (l, r) = ((z.p[WRIST_L] - sg(kv.sol.bilek)).boy(), (z.p[WRIST_R] - sg(kv.sag.bilek)).boy()); println!("nişan {n} bakış {p}: el sapması sol {:.1} sağ {:.1} mm", l * 1e3, r * 1e3); assert!(l < 0.012 && r < 0.012); } } }
    #[test] fn denge_toparlar() { let kv = Kavramalar::kur(); let mut s = Beden::default(); let d = Durum::default(); let mut z = Poz::BOS; for _ in 0..60 { ilerlet(&d, &mut s, &duz, 1.0 / 60.0, 0.0); } darbe(&mut s, v3(70.0, 0.0, 0.0), 80.0); let mut enb = 0f32; let mut adim = 0; let mut on = [true; 2]; for _ in 0..180 { ilerlet(&d, &mut s, &duz, 1.0 / 60.0, 0.0); poz(&d, &s, &kv, &[0.0; 12], 0.0, 6.0, &mut z); enb = enb.max(s.denge.boy()); for k in 0..2 { if on[k] && !s.ayak[k].basili { adim += 1; } on[k] = s.ayak[k].basili; } } println!("darbe: en çok {:.0} mm sapma, {adim} adım, 3 s sonra {:.2} mm", enb * 1e3, s.denge.boy() * 1e3); assert!(enb > 0.04 && enb < 0.3 && adim >= 1 && s.denge.boy() < 0.002); }
    #[test] fn belleksiz_fark() { let kv = Kavramalar::kur(); let mut y = Poz::BOS; let mut e = [0f32; 6]; yurut(5.0, 3.0, |t, d, s, z| if t > 1.5 { anlik(d, s.faz, &kv, &mut y); for i in 0..NKAP { let k = BOLGE[i] as usize; e[k] = e[k].max((z.kapsul[i].a - y.kapsul[i].a).boy()).max((z.kapsul[i].b - y.kapsul[i].b).boy()); } }); println!("görülen/vurulan beden farkı, mm [baş boyun göğüs karın kol bacak]: {:?}", e.map(|x| (x * 1000.0).round())); assert!(e[0] < 0.02 && e[5] < 0.08); }
}
