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
    pub egil: f32,    // yana eğilme: +1 sola (Q), -1 sağa (E)
    pub kay: f32,     // 0..1 yerde kayma
}
impl Default for Durum { fn default() -> Self { Durum { yer: V3::SIFIR, hiz: V3::SIFIR, yaw: 0.0, pitch: 0.0, comel: 0.0, nisan: 0.0, silah: 1.0, dolum: -1.0, olum: -1.0, tetik: 0.0, ates: 0, egil: 0.0, kay: 0.0 } } }

#[derive(Clone, Copy, Debug, Default)]
#[repr(C)]
pub struct Ayak { pub kilit: V3, pub kalkis: V3, pub yer: V3, pub yaw: f32, pub kyaw: f32, pub t: f32, pub basili: bool, pub egim: f32, pub yukari: f32, pub nx: f32, pub nz: f32 }

/// Kareler arası taşınan beden belleği.
#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct Beden {
    pub ayak: [Ayak; 2], pub faz: f32, pub oncekihiz: V3, pub yatma: V3, pub kalca_sap: f32, pub kosu: f32, pub kalca_y: f32, pub zemin_y: f32,
    pub denge: V3, pub denge_v: V3,          // ağırlık merkezinin destekten sapması (m, m/s)
    pub tepme: [f32; 3], pub tepme_v: [f32; 3], pub govde: f32, pub govde_v: f32, pub ates: u32,
    pub dal: f32,                            // geri tepmenin köprücüğe gecikerek ulaşan payı
    pub burk: V3, pub burk_v: V3, pub diz: f32, pub diz_v: f32, // vurulunca gövdenin burulması (dönme vektörü, rad) ve dizin çökmesi (m)
    pub sac: V3, pub sac_v: V3, pub bas_p: V3, pub bas_h: V3, // saç ucunun başa göre salınımı; başın önceki yeri ve hızı
    pub yuk: [V3; 3], pub yuk_v: [V3; 3], pub yuk_p: [V3; 3], pub yuk_h: [V3; 3], pub yuk_ilk: u8, // donanımın salınımı: kayma, hız; bağlandığı yerin önceki yeri ve hızı
    pub poz_yer: V3, pub poz_dt: f32, pub poz_var: bool, // son tam pozun yeri, ondan beri geçen süre, palette geçerli poz var mı (wasm_ecs_core: SEYREK)
    pub kayma: f32, pub zmp: f32, pub uzak: bool, // kayma duruşu payı; destek içindeki basınç merkezi (m); uzaktaysa parmaklar hazır tablodan
    pub mermi_t: f32, pub oturdu: bool,
    pub bakis: [f32; 2], pub bakis_eski: [f32; 2], pub sakkad_t: f32, pub sonraki_bakis: f32, pub kirp_t: f32, pub sonraki_kirp: f32, pub t: f32, pub tohum: u32,
}
impl Default for Beden { fn default() -> Self { Beden { ayak: [Ayak::default(); 2], faz: 0.0, oncekihiz: V3::SIFIR, yatma: V3::SIFIR, kalca_sap: 0.0, kosu: 0.0, kalca_y: 0.94, zemin_y: 0.0, denge: V3::SIFIR, denge_v: V3::SIFIR, tepme: [0.0; 3], tepme_v: [0.0; 3], govde: 0.0, govde_v: 0.0, ates: 0, dal: 0.0, burk: V3::SIFIR, burk_v: V3::SIFIR, diz: 0.0, diz_v: 0.0, sac: V3::SIFIR, sac_v: V3::SIFIR, bas_p: V3::SIFIR, bas_h: V3::SIFIR, yuk: [V3::SIFIR; 3], yuk_v: [V3::SIFIR; 3], yuk_p: [V3::SIFIR; 3], yuk_h: [V3::SIFIR; 3], yuk_ilk: 0, poz_yer: V3::SIFIR, poz_dt: 0.0, poz_var: false, kayma: 0.0, zmp: 0.0, uzak: false, mermi_t: 9.0, oturdu: false, bakis: [0.0; 2], bakis_eski: [0.0; 2], sakkad_t: -9.0, sonraki_bakis: 0.5, kirp_t: -9.0, sonraki_kirp: 1.5, t: 0.0, tohum: 1 } } }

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

/// Parmak kökü ekleminin (MTP) en çok bükülmesi: 45°. Topuk daha çok kalkarsa ayak parmak ucunda döner.
pub const MTP: f32 = PI * 0.25;
/// Zeminin eğimine yatan ayak takımı: bileğin izin verdiği 25°'ye kadar.
fn egik(a: &Ayak) -> Q { let l = (a.nx * a.nx + a.nz * a.nz).sqrt(); if l < 1e-4 { return Q::BIR; } Q::eks(v3(a.nz / l, 0.0, -a.nx / l), PI * 0.5 - acos(l.min(0.4226))) }
/// Bilek konumu: temas noktasından; topuk vuruşunda topuk, itişte önce ayak tarağı, 45°'den sonra parmak ucu çevresinde döner.
fn bilek(temas: V3, qy: Q, egim: f32) -> (V3, Q) {
    let q = qy * Q::x(-egim); let c = v3(0.0, BAS[FOOT_L][1], 0.0); if egim > 0.0 { let e = v3(0.0, 0.0, -0.055); return (temas + qy.dn(e) + q.dn(c - e), q); }
    let tarak = v3(0.0, 0.018, 0.152); let uc = v3(0.0, 0.010, 0.222); let art = (-egim - MTP).max(0.0); (temas + qy.dn(uc) + (qy * Q::x(art)).dn(tarak - uc) + q.dn(c - tarak), q)
}

pub const TEPME_K: f32 = 1011.0; pub const TEPME_C: f32 = 44.5;
/// Beden belleğini dt ilerletir. zemin(x, z, y) -> (yükseklik, normal).
pub fn ilerlet<Z: Fn(f32, f32, f32) -> (f32, V3)>(d: &Durum, s: &mut Beden, zemin: &Z, dt: f32, uyari: f32) {
    s.t += dt; let vy = d.hiz.yatay(); let v = vy.boy(); let sag = d.olum < 0.0;
    if !s.oturdu || (s.ayak[0].yer - d.yer).boy() > 2.5 { // ilk kare ya da ışınlanma: ayakları altına koy
        s.oturdu = true; s.oncekihiz = d.hiz; s.zemin_y = zemin(d.yer.x, d.yer.z, d.yer.y).0; s.ates = d.ates;
        for k in 0..2 { let e = ev(d, s, k); let y = zemin(e.x, e.z, d.yer.y).0; let e = v3(e.x, y, e.z); s.ayak[k] = Ayak { kilit: e, kalkis: e, yer: e, yaw: d.yaw, kyaw: d.yaw, t: 1.0, basili: true, egim: 0.0, yukari: 0.0, nx: 0.0, nz: 0.0 }; }
    }
    // ivmeye karşı yatma: bileşke kuvvet ayaklardan geçsin diye tan(açı) = a/g
    let ivme = (d.hiz - s.oncekihiz).yatay() * (1.0 / dt.max(1e-4)); s.oncekihiz = d.hiz; let h = ivme * (1.0 / G); let l = h.boy(); let h = if l > 0.22 { h * (0.22 / l) } else { h }; s.yatma = s.yatma.kar(h + vy * 0.022, yak(dt, 0.11));
    // kalça, gidiş yönüne döner; geri giderken ters döner
    let sap = if v > 0.35 { let a = aci(atan2(vy.x, vy.z) - d.yaw); if a.abs() > 1.85 { aci(a + PI) } else { a } } else { 0.0 }; s.kalca_sap += (sap.clamp(-0.95, 0.95) - s.kalca_sap) * yak(dt, 0.13);
    s.kosu += ((if v > 4.3 && d.nisan < 0.3 && d.dolum < 0.0 { 1.0 } else { 0.0 }) - s.kosu) * yak(dt, 0.12);
    // denge: ters sarkaç. Ayaklar yere ancak destek alanının içinden basabilir: basınç merkezi (ZMP) gövde/bilek stratejisinin
    // istediği yere, ama en çok tabanın kenarına gider. Yakalama noktası dışarı taşarsa tek çare adımdır.
    let w0 = (G / (0.95 - 0.35 * d.comel)).sqrt(); if sag {
        let ist = s.denge * 1.9 + s.denge_v * (1.5 / w0); let y = ist.birim(); let mut sin = 0.0f32; for a in s.ayak.iter().filter(|a| a.basili) { sin = sin.max((a.yer - d.yer).yatay().ic(y)); } let sin = sin.max(0.0) + 0.05 + 0.08 * Q::y(d.yaw).dn(V3::Z).ic(y).abs(); let p = if ist.boy() > sin { y * sin } else { ist }; s.zmp = p.boy();
        s.denge_v = s.denge_v + (s.denge - p) * (w0 * w0 * dt); s.denge = s.denge + s.denge_v * dt; let l = s.denge.boy(); if l > 0.35 { s.denge = s.denge * (0.35 / l); } }
    // vurulma: r x F ile dönen gövde ve çöken diz yaylarla toparlanır
    { let e = dt * 0.5; for _ in 0..2 { s.burk_v = s.burk_v + (s.burk * -150.0 - s.burk_v * 13.0) * e; s.burk = s.burk + s.burk_v * e; s.diz_v += (-120.0 * s.diz - 17.0 * s.diz_v) * e; s.diz += s.diz_v * e; } }
    s.kayma += (d.kay - s.kayma) * yak(dt, 0.055);
    let yakala = s.denge + s.denge_v * (1.0 / w0);
    // geri tepme yayları: yarı örtük Euler, 1/240 s alt adım (sert yay kararlı kalsın)
    let yeni = (d.ates.wrapping_sub(s.ates) & 15).min(3) /* ağda 4 bitlik sayaç gelir */; s.ates = d.ates; s.mermi_t += dt;
    if yeni > 0 { let k = yeni as f32; let r = zar(&mut s.tohum) - 0.5; s.tepme_v[0] += 1.22 * k; s.tepme_v[1] += (1.85 - 0.66 * d.nisan) * k; s.tepme_v[2] += r * 1.45 * k; s.govde_v += 0.42 * k; s.mermi_t = 0.0; }
    let n = (dt * 240.0).ceil().clamp(1.0, 16.0); let e = dt / n;
    for _ in 0..n as i32 {
        // w = 31.8 rad/s, sönüm 0.70: tepe 35 ms'de, 140 ms'de tepenin %5'inin altında (tests::geri_tepme_zamani)
        for i in 0..3 { s.tepme_v[i] += (-TEPME_K * s.tepme[i] - TEPME_C * s.tepme_v[i]) * e; s.tepme[i] += s.tepme_v[i] * e; } s.dal += (s.tepme[0] - s.dal) * yak(e, 0.014);
        s.govde_v += (-190.0 * s.govde - 19.0 * s.govde_v) * e; s.govde += s.govde_v * e;
    }
    // adımlar
    let yuru = v > 0.25 && sag && d.kay <= 0.0; let du = yerde(v); if yuru { s.faz += siklik(v) * 0.5 * dt; s.faz -= s.faz.floor(); }
    let tm = 2.0 / siklik(v);
    let iki = [s.ayak[0].basili, s.ayak[1].basili];
    for k in 0..2 {
        let mut a = s.ayak[k]; let yan = if k == 0 { 1.0 } else { -1.0 }; let hy = d.yaw + s.kalca_sap; let ey = ev(d, s, k);
        let gn = zemin(a.yer.x, a.yer.z, d.yer.y).1; let yu = yak(dt, 0.05); a.nx += (gn.x - a.nx) * yu; a.nz += (gn.z - a.nz) * yu;
        if d.kay > 0.0 && sag { // yerde kayma: sağ bacak önde uzanır, sol bacak altta toplanır; topuk yerde sürtünür
            let y = if v > 0.1 { vy * (1.0 / v) } else { Q::y(d.yaw).dn(V3::Z) }; let t = v3(y.z, 0.0, -y.x); let h = d.yer + y * [0.14, 0.84][k] + t * (yan * [0.13, 0.05][k]); let g = zemin(h.x, h.z, d.yer.y).0; let o = yak(dt, 0.045); a.yer = (a.yer + d.hiz * dt).kar(v3(h.x, g, h.z), o); a.egim += ([-0.35, 0.55][k] - a.egim) * o; a.yaw += aci(atan2(y.x, y.z) - a.yaw) * o; a.yukari = 0.0; a.basili = true; a.kilit = a.yer; a.kalkis = a.yer; a.t = 1.0; s.ayak[k] = a; continue;
        }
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
                a.t += dt / if yakala.boy() > 0.13 { 0.17 } else { 0.33 }; let u = kis(a.t); let e = yum(0.0, 1.0, u); let g = zemin(ey.x, ey.z, d.yer.y).0; a.yer = a.kalkis.kar(v3(ey.x, g, ey.z), e); a.yaw = a.kyaw + aci(hedefyaw - a.kyaw) * e; a.yukari = 0.055 * sin(PI * u); a.egim = -0.22 * sin(PI * u) + a.egim * 0.0;
                if u >= 1.0 { a.basili = true; a.kilit = a.yer; a.egim = 0.0; }
            }
        }
        s.ayak[k] = a;
    }
    // kalça yüksekliği: iki ayağın altındaki zeminin alçak tarafına yaslanır, yumuşak iner çıkar
    let (g0, g1) = (s.ayak[0].yer.y, s.ayak[1].yer.y); let gy = g0.min(g1) * 0.72 + g0.max(g1) * 0.28; s.zemin_y += (gy - s.zemin_y) * yak(dt, 0.06);
    if (s.zemin_y - d.yer.y).abs() > 0.6 { s.zemin_y = d.yer.y; }
    let f = TAU * (2.0 * s.faz - du); let kosma = yum(1.9, 2.6, v); let gnl = kar(0.017 * kis(v / 1.2), -0.032, kosma) * if yuru { 1.0 } else { 0.0 }; let hed = 0.940 - 0.36 * d.comel - 0.010 * kis(v / 2.0) - 0.022 * kosma + gnl * cos(f) - 0.006 * uyari; let hed = kar(hed, 0.27, d.kay) - s.diz; s.kalca_y += (hed - s.kalca_y) * yak(dt, if d.comel > 0.02 && d.comel < 0.98 { 0.07 } else { 0.028 });
    // bakış: sakkadlar (hedef 0.25-1.6 s'de bir değişir, tehdit sıklaştırır) ve kırpma
    if s.t > s.sonraki_bakis { let r = [zar(&mut s.tohum), zar(&mut s.tohum), zar(&mut s.tohum)]; let gg = kar(0.20, 0.07, d.nisan); s.bakis_eski = s.bakis; s.bakis = [(r[0] - 0.5) * gg * 2.0, (r[1] - 0.5) * gg]; s.sakkad_t = s.t; s.sonraki_bakis = s.t + kar(0.35, 1.7, r[2]) * (1.0 - 0.5 * uyari) * (1.0 + d.nisan); if zar(&mut s.tohum) < 0.18 { s.sonraki_kirp = s.t; } }
    if s.t > s.sonraki_kirp { s.kirp_t = s.t; s.sonraki_kirp = s.t + kar(1.6, 5.8, zar(&mut s.tohum)) * (1.0 + 1.5 * d.nisan); }
}
/// Ayağın dururken durması gereken yer: tüfekle sol ayak önde.
fn ev(d: &Durum, s: &Beden, k: usize) -> V3 { let yan = if k == 0 { 1.0 } else { -1.0 }; let one = d.silah * (0.105 + 0.11 * d.comel) * yan; let w0 = 3.2; let y = s.denge + s.denge_v * (1.0 / w0); let y = if y.boy() > 0.13 { y * 1.3 } else { V3::SIFIR }; d.yer + Q::y(d.yaw).dn(v3(yan * (0.105 + 0.035 * d.comel), 0.0, one - 0.01)) + y }
/// Darbe: itme (kg·m/s) ağırlık merkezine hız verir; ürkme refleksi canlı kişide etkiyi büyütür.
/// Merminin vurduğu kemikte r x F: gövde o kemiğin leğene göre yerinden döner, bacakta diz çöker, ağırlık merkezi itilir.
/// itme (N s) dünya yönünde. 7.62x39'un gerçek itmesi 5.6 N s; TEPKI ürkme refleksinin payı (varsayım).
pub const TEPKI: f32 = 4.0;
pub fn vurul(s: &mut Beden, yaw: f32, bolge: u8, sol: bool, itme: V3) {
    let j = itme * TEPKI; let yan = if sol { 1.0 } else { -1.0 }; let r = Q::y(yaw).dn(match bolge { 0 => v3(0.0, 0.70, 0.05), 1 => v3(0.0, 0.58, 0.0), 2 => v3(0.06 * yan, 0.42, 0.08), 3 => v3(0.05 * yan, 0.15, 0.08), 4 => v3(0.24 * yan, 0.36, 0.05), _ => v3(0.10 * yan, -0.45, 0.0) }); let t = r.cap(j);
    if bolge < 5 { s.burk_v = s.burk_v + v3(t.x / 8.0, t.y / 1.3, t.z / 8.0); } else { s.diz_v += 1.5; s.burk_v = s.burk_v + v3(0.0, t.y / 1.3, 0.0); } let l = s.burk_v.boy(); if l > 5.0 { s.burk_v = s.burk_v * (5.0 / l); } darbe(s, j, 80.0);
}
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
pub struct Kavrama { pub q: Q, pub bilek: V3, pub aci: [[f32; 4]; 5], pub temas: [f32; 5] }
pub struct Kavramalar { pub sag: Kavrama, pub sol: Kavrama, pub sarjor: Kavrama, /// uzaktakiler için: bilek takımında hazır parmak kemikleri (sol, sağ)
    pub hazir: [[(Q, V3); 15]; 2],
    /// parmakların değişmez ölçüleri (sol, sağ)
    pub zincir: [[Zincir; 5]; 2],
    /// tetik parmağı açıları: değiyor, basılı
    pub tetik: [[f32; 4]; 2] }
/// Tetikte değilken işaret parmağı: düz, tetik korkuluğu boyunca.
const TETIK_UZ: [f32; 4] = [-0.44, 0.02, 0.02, 0.0];
const PARMAK_R: [[f32; 3]; 5] = [[0.0115, 0.0105, 0.0095], [0.0098, 0.0088, 0.0078], [0.0098, 0.0090, 0.0080], [0.0094, 0.0085, 0.0075], [0.0085, 0.0075, 0.0068]];
/// Parmak ucu dokusunun ezilmesi (m): ilk 1-2 N'de hızla ezilir, sonra sertleşir. Üst sınır 2.6 mm (varsayım, bkz. BENIOKU).
pub fn ezilme(kuvvet: f32) -> f32 { 0.0026 * (1.0 - 1.0 / (1.0 + kuvvet / 1.6 + (kuvvet / 1.6) * (kuvvet / 1.6) * 0.5)) }
/// Silahın tutulan parçası: eksen a->c, yarı kalınlık (x) ve yarı derinlik (eksene ve x'e dik), köşe yuvarlaklığı. Ölçüler silah modelinden.
#[derive(Clone, Copy)]
pub struct Kutu { pub a: V3, pub c: V3, pub hx: f32, pub hv: f32, pub r: f32 }
impl Kutu {
    /// Yüzeye işaretli uzaklık (içeride eksi).
    fn uz(&self, p: V3) -> f32 { let e = self.c - self.a; let l = e.boy(); let e = e * (1.0 / l); let v = v3(0.0, e.z, -e.y); let d = p - self.a; let q = [d.x.abs() - self.hx + self.r, d.ic(v).abs() - self.hv + self.r, (d.ic(e) - l * 0.5).abs() - l * 0.5 + self.r]; let m = |t: f32| t.max(0.0) * t.max(0.0); (m(q[0]) + m(q[1]) + m(q[2])).sqrt() + q[0].max(q[1]).max(q[2]).min(0.0) - self.r }
}
/// Elin tutuş duruşu: parmak yönü, avuç yönü (silah uzayı), bilek konumu, başparmak açıklığı.
#[derive(Clone, Copy, Debug)]
pub struct Tutus { pub f: V3, pub n: V3, pub bilek: V3, pub bas: f32 }

/// Bir parmağın değişmez ölçüleri (dinlenme takımında): kök, yana açılma ekseni, üç eklemin kendi bükülme ekseni, boğum vektörleri.
/// PIP ve DIP yalnız menteşedir: eksen hareket eden boğuma dik olduğundan boğum kendi çevresinde dönemez.
#[derive(Clone, Copy)]
pub struct Zincir { kok: V3, n: V3, e: [V3; 3], d: [V3; 3], yelpaze: f32 }
/// Yana açılma/kapanma sınırı (MCP): ±15°.
pub const YANA: f32 = 15.0 * PI / 180.0;
/// Kapalı elde parmakların ele göre yön açısı (rad): neredeyse koşut, uçlar skafoid kemiğe doğru hafif toplanır.
const KOSUT: [f32; 5] = [0.0, 0.14, 0.05, 0.10, 0.16];
impl Zincir {
    pub fn kur(s: usize, i: usize) -> Zincir {
        let k0 = if s == 0 { FINGER1_1_L } else { FINGER1_1_R } + i * 3; let w = b(if s == 0 { WRIST_L } else { WRIST_R }); let (f, n) = el_taban(s); let d = [b(k0 + 1) - b(k0), b(k0 + 2) - b(k0 + 1), V3::d(UC[k0 + 2]) - b(k0 + 2)];
        if i == 0 { // başparmak: önce karşıya gelme (opozisyon), sonra bükülme
            let y = d[0].birim(); let i5 = (b(if s == 0 { FINGER5_1_L } else { FINGER5_1_R }) - b(if s == 0 { FINGER2_1_L } else { FINGER2_1_R })).birim(); let h = (n * 0.75 + i5 * 0.65).dik(y).birim(); let m = (n * 0.25 + i5).dik(y).birim();
            return Zincir { kok: b(k0) - w, n, e: [y.cap(h), (d[0].birim() + d[1].birim()).cap(m).birim(), (d[1].birim() + d[2].birim()).cap(m).birim()], d, yelpaze: 0.0 };
        }
        // yelpaze: parmağın avuç düzleminde orta el yönünden sapması (küçük parmağa doğru artı)
        let c = f.cap(n); let c = if (b(if s == 0 { FINGER5_1_L } else { FINGER5_1_R }) - b(if s == 0 { FINGER2_1_L } else { FINGER2_1_R })).ic(c) < 0.0 { -c } else { c }; let u = (d[0] + d[1] + d[2]).birim();
        Zincir { kok: b(k0) - w, n, e: [d[0].cap(n).birim(), d[1].cap(n).birim(), d[2].cap(n).birim()], d, yelpaze: atan2(u.ic(c), u.ic(f)) }
    }
    /// Parmağı komşusuna koşut getiren yana dönüş (rad), ±15° içinde. İşaret: n çevresinde.
    fn topla(&self, s: usize, i: usize) -> f32 { if i == 0 { return 0.0; } let ab = (self.yelpaze - KOSUT[i]).clamp(-YANA, YANA); if s == 0 { ab } else { -ab } }
    /// El dönmesi q ve açılarla (üç bükülme + yana) üç eklemin dönme ve yerleri, parmak ucu.
    #[inline]
    fn coz(&self, q: Q, bil: V3, a: [f32; 4]) -> ([Q; 3], [V3; 3], V3) {
        let p0 = bil + q.dn(self.kok); let q0 = q * Q::eks(self.n, a[3]) * Q::eks(self.e[0], a[0]); let p1 = p0 + q0.dn(self.d[0]); let q1 = q0 * Q::eks(self.e[1], a[1]); let p2 = p1 + q1.dn(self.d[1]); let q2 = q1 * Q::eks(self.e[2], a[2]);
        ([q0, q1, q2], [p0, p1, p2], p2 + q2.dn(self.d[2]))
    }
}
/// Parmakları, silahın gerçek kesitine değene kadar kapatır. Son iki eklem birlikte bükülür (DIP ≈ 2/3 PIP).
/// Sol başparmağın çıkabileceği en üst nokta (silah düzleminde, m). Nişan çizgisi 0,1235'te: bunun üstü arpacığı örter.
const BAS_UST: f32 = 0.1165;
/// Başparmak kundağın yan yüzüne yaslanır ama nişan çizgisine girmez: üç eklem birlikte taranır, tepesi sınırın altında kalan en yakın temas seçilir.
fn basparmak_indir(s: usize, k: &mut Kavrama, ku: &Kutu) {
    let zn = Zincir::kur(s, 0); let r = PARMAK_R[0]; let puan = |a: [f32; 4]| { let (_, p, u) = zn.coz(k.q, k.bilek, a); let g = [ku.uz(p[0].kar(p[1], 0.7)) - r[0], ku.uz(p[1].kar(p[2], 0.3)) - r[1], ku.uz(p[1].kar(p[2], 0.7)) - r[1], ku.uz(p[2]) - r[1], ku.uz(p[2].kar(u, 0.5)) - r[2], ku.uz(p[2].kar(u, 0.95)) - r[2]]; let ust = (p[2].y + r[1]).max(u.y + r[2]); (ust - BAS_UST).max(0.0) * 60.0 + g.iter().map(|g| (-g - 0.0012).max(0.0) * 40.0).sum::<f32>() + g[5].max(0.0) * 1.5 + g[4].max(0.0) * 1.0 + g[3].max(0.0) * 0.5 + (a[1] - 0.35).max(0.0) * 0.006 + (a[2] - 0.5).max(0.0) * 0.004 };
    let mut iyi = ([0.0f32; 4], f32::MAX); for i in 0..27 { for j in 0..10 { for m in 0..10 { let a = [-0.55 + i as f32 * 0.05, j as f32 * 0.1, -0.15 + m as f32 * 0.12, 0.0]; let p = puan(a); if p < iyi.1 { iyi = (a, p); } } } }
    let mut ad = 0.04f32; while ad > 0.002 { let mut oldu = false; for e in 0..3 { for y in [-ad, ad] { let mut a = iyi.0; a[e] += y; a[0] = a[0].clamp(-0.60, 0.75); a[1] = a[1].clamp(0.0, 1.0); a[2] = a[2].clamp(-0.2, 1.25); let p = puan(a); if p < iyi.1 { iyi = (a, p); oldu = true; } } } if !oldu { ad *= 0.5; } }
    let (_, p, u) = zn.coz(k.q, k.bilek, iyi.0); k.aci[0] = iyi.0; k.temas[0] = (ku.uz(p[2].kar(u, 0.5)) - r[2]).min(ku.uz(p[2].kar(u, 0.95)) - r[2]);
}
fn kavra(s: usize, t: &Tutus, ku: &Kutu) -> Kavrama {
    let (f, n) = el_taban(s); let q = Q::yonel(f, n, t.f.birim(), t.n.birim()); let (bil, bas_acik) = (t.bilek, t.bas);
    let mut k = Kavrama { q, bilek: bil, aci: [[0.0; 4]; 5], temas: [0.0; 5] };
    for i in 0..5 {
        let rf = PARMAK_R[i]; let zn = Zincir::kur(s, i); let mut t = if i == 0 { [bas_acik, 0.0, 0.0, 0.0] } else { [-0.08, 0.06, 0.04, zn.topla(s, i)] }; let dol = |t: [f32; 4], j: usize, o: f32| { let (_, ps, uc) = zn.coz(q, bil, t); let e = if j < 2 { ps[j + 1] } else { uc }; ku.uz(ps[j].kar(e, o)) - rf[j] };
        // kaba adımla değene kadar, sonra bir adım geri ve ince adımla: temas 0,2 mm'den iyi bulunur
        let sinir = if i == 0 { 0.75 } else { 1.45 }; let pip = if i == 0 { 1.0 } else { 1.75 };
        for (ad, geri) in [(0.03f32, 0.0f32), (0.003, 0.03)] { t[0] -= geri; while t[0] < sinir && dol(t, 0, 0.85) > 0.0 && dol(t, 1, 0.5) > 0.0 { t[0] += ad; } }
        for (ad, geri) in [(0.03f32, 0.0f32), (0.003, 0.03)] { t[1] = (t[1] - geri).max(0.0); while t[1] < pip && dol(t, 1, 0.8).min(dol(t, 2, 0.6)) > 0.0 { t[1] += ad; t[2] = t[1] * 0.62; } }
        // iki eklem aynı derin bükücü kirişle çekilir: uç eklem tek başına kapanamaz
        let dip = if i == 0 { 1.25 } else { (t[1] * 0.62 + 0.42).min(1.25) }; for (ad, geri) in [(0.03f32, 0.0f32), (0.003, 0.03)] { t[2] = (t[2] - geri).max(0.0); while t[2] < dip && dol(t, 2, 0.85) > 0.0 { t[2] += ad; } }
        k.aci[i] = t; k.temas[i] = dol(t, 2, 0.85);
    }
    k
}
/// Tetik parmağı: son boğumun içi tetiğin ön yüzüne (geri = basılı yol) değsin. Dönen: hata (m), açılar.
fn tetik_coz(g: &Kavrama, geri: f32) -> (f32, [f32; 4]) { let zn = Zincir::kur(1, 1); let h = v3(-0.001, 0.027, 0.0655 - geri); let mut e = (9f32, [0.3f32, 0.3, 0.3, 0.0]); let mut ad = 0.24f32; let hata = |t: [f32; 4]| { let (_, ps, uc) = zn.coz(g.q, g.bilek, t); (ps[2].kar(uc, 0.6) - h).boy() };
        for i in 0..7 { for j in 0..8 { let t = [-0.25 + i as f32 * 0.24, j as f32 * 0.22, j as f32 * 0.11, 0.0]; let p = hata(t); if p < e.0 { e = (p, t); } } } for _ in 0..5 { ad *= 0.5; let o = e.1; for a in -1..2 { for c in -1..2 { let t = [o[0] + a as f32 * ad, (o[1] + c as f32 * ad).max(0.0), (o[1] + c as f32 * ad).max(0.0) * 0.5, o[3]]; let p = hata(t); if p < e.0 { e = (p, t); } } } } e }
impl Kavramalar {
    pub const KABZA: (V3, V3, f32) = (v3(0.0, -0.052, -0.013), v3(0.0, 0.010, 0.006), 0.0135);
    pub const KUNDAK: (V3, V3, f32) = (v3(0.0, 0.064, 0.20), v3(0.0, 0.066, 0.37), 0.0185);
    pub const SARJORK: (V3, V3, f32) = (v3(0.0, -0.13, 0.225), v3(0.0, 0.03, 0.150), 0.0150);
    // gerçek kesitler (yapim: silah modelinden ölçüldü)
    pub const KABZA_K: Kutu = Kutu { a: v3(0.0, -0.057, -0.0145), c: v3(0.0, 0.010, 0.006), hx: 0.010, hv: 0.021, r: 0.006 };
    pub const KUNDAK_K: Kutu = Kutu { a: v3(0.0, 0.084, 0.262), c: v3(0.0, 0.084, 0.398), hx: 0.013, hv: 0.033, r: 0.006 };
    pub const SARJOR_K: Kutu = Kutu { a: v3(0.0, -0.126, 0.226), c: v3(0.0, 0.016, 0.158), hx: 0.011, hv: 0.032, r: 0.005 };
    pub const SAG: Tutus = Tutus { f: v3(0.21493801, -0.19260184, 0.9574477), n: v3(0.95432353, 0.25603068, 0.14748308), bilek: v3(-0.048065744, 0.010375977, -0.05660001), bas: 0.20281655 };
    pub const SOL: Tutus = Tutus { f: v3(-0.81235695, -0.33485958, 0.477436), n: v3(-0.02067952, 0.98074484, -0.18357737), bilek: v3(0.09738904, 0.06704917, 0.25884184), bas: -0.19364637 };
    pub const SARJOR: Tutus = Tutus { f: v3(-0.414123, 0.5898587, 0.69323075), n: v3(-0.97406226, 0.012882151, -0.23128137), bilek: v3(0.06108479, -0.08411985, 0.1570393), bas: -0.34547427 };
    pub fn kur() -> Kavramalar {
        let sag = kavra(1, &Self::SAG, &Self::KABZA_K); let tetik = [tetik_coz(&sag, 0.0).1, tetik_coz(&sag, 0.005).1];
        let mut k = Kavramalar { hazir: [[(Q::BIR, V3::SIFIR); 15]; 2], zincir: [0, 1].map(|s| [0, 1, 2, 3, 4].map(|i| Zincir::kur(s, i))), tetik, sag, sol: { let mut k = kavra(0, &Self::SOL, &Self::KUNDAK_K); basparmak_indir(0, &mut k, &Self::KUNDAK_K); k }, sarjor: kavra(0, &Self::SARJOR, &Self::SARJOR_K) };
        for s in 0..2 { let g = if s == 0 { k.sol } else { k.sag }; for i in 0..5 { let mut a = g.aci[i]; if s == 1 && i == 1 { a = TETIK_UZ; } let (q, p, _) = k.zincir[s][i].coz(Q::BIR, V3::SIFIR, a); for j in 0..3 { k.hazir[s][i * 3 + j] = (q[j], p[j]); } } } k
    }
}

// ---------------------------------------------------------------- tüm beden
struct Kol { yan: f32, kop: usize, om: usize, u1: usize, u2: usize, f1: usize, f2: usize, el: usize }
const KOL: [Kol; 2] = [Kol { yan: 1.0, kop: CLAVICLE_L, om: SHOULDER01_L, u1: UPPERARM01_L, u2: UPPERARM02_L, f1: LOWERARM01_L, f2: LOWERARM02_L, el: WRIST_L }, Kol { yan: -1.0, kop: CLAVICLE_R, om: SHOULDER01_R, u1: UPPERARM01_R, u2: UPPERARM02_R, f1: LOWERARM01_R, f2: LOWERARM02_R, el: WRIST_R }];
const BACAK: [[usize; 6]; 2] = [[UPPERLEG01_L, UPPERLEG02_L, LOWERLEG01_L, LOWERLEG02_L, FOOT_L, TOE2_1_L], [UPPERLEG01_R, UPPERLEG02_R, LOWERLEG01_R, LOWERLEG02_R, FOOT_R, TOE2_1_R]];

/// Destek kolunun dirseği silahın altında durur (dışa payı): avuç yukarı dönükken ön kolun burulması insan sınırında kalır.
const DESTEK_DIRSEK: f32 = -0.25;
/// Ön kol burulması: yarısı dirseğe yakın yarıda, yarısı bileğe yakın yarıda harcanır (radius ulna çevresinde döner); bilekte boğulma kalmaz.
pub const ONKOL: [f32; 2] = [0.25, 0.75];
/// Tam eğilmede gövdenin yana açısı (26°): göz ~19 cm yana kayar.
pub const EGIL_ACI: f32 = 0.46;
/// Ayakta dinlenirken: düşen kalça (rad), leğenin öne devrilmesi (rad), gevşeyen omuz (rad), soluğun omurgada dalgası (rad). Ayakta leğen devrilmesi 4-7° (yayın), ötekiler varsayım.
pub const KALCA_DUS: f32 = 0.052; pub const LEGEN_ON: f32 = 0.070; pub const OMUZ_DUS: f32 = 0.085; pub const SOLUK_DALGA: f32 = 0.012;
/// Nişanda dipçiğin omuz cebine oturması: gövde hedefe döner (yan duruşun payı azalır), gövde ve boyun dipçiğe yatar, köprücük yükselir. Değerler dipcik_omuzda testiyle ayarlandı.
pub const NISAN_KARE: f32 = 0.62; pub const NISAN_YAT: f32 = 0.05; pub const NISAN_BOYUN: [f32; 2] = [0.48, 0.34]; pub const NISAN_OMUZ: f32 = 0.24;
/// Omuz cebi (dinlenme uzayı), dipçik tabanının silahtaki yeri ve omza değen yükseklik aralığı (m), köprücüğün dipçiğe gitmek için en çok dönüşü (rad; sternoklaviküler eklemin payı içinde).
pub const CEP_YER: V3 = v3(-0.100, 1.462, 0.125); pub const DIPCIK_Z: f32 = -0.258; pub const DIPCIK_Y: [f32; 2] = [-0.034, 0.064]; pub const OMUZ_DON: f32 = 0.30;
/// Durum + bellekten 80 kemiğin dünya dönmesini ve yerini kurar. Yineleme yok; maliyet sabit.
/// titre: 12 titreme kanalı, soluk: göğüs açılması, kuvvet: kavrama kuvveti (N, parmak ezilmesi için).
pub fn poz(d: &Durum, s: &Beden, kv: &Kavramalar, titre: &[f32; 12], soluk: f32, kuvvet: f32, z: &mut Poz) {
    let v = d.hiz.yatay().boy(); let olu = if d.olum >= 0.0 { yum(0.0, 0.85, d.olum) } else { 0.0 }; let can = 1.0 - olu; let yuru = kis((v - 0.2) / 0.8) * can; let kosma = yum(1.9, 2.8, v); let du = yerde(v); let f = TAU * s.faz; let tuf = d.silah * can; let nis = d.nisan * tuf;
    let hazir = (1.0 - s.kosu) * tuf; let hy = d.yaw + s.kalca_sap * can; let q_h = Q::y(hy); let q_b = Q::y(d.yaw);
    // kalça: çapraz dönme, düşen taraf, öne yatma
    let kd = -kar(0.075, 0.13, kosma) * cos(f) * yuru; let kl = 0.055 * cos(f - PI * du) * yuru; let yt = s.yatma + s.denge * 0.5; let yl = q_h.ters().dn(yt);
    let sap_dur = -0.20 * hazir * (1.0 - yuru); // tüfekle dururken kalça da hafif yan
    let mut qk = Q::y(sap_dur) * q_h * Q::y(kd) * Q::z(kl - yl.x * 0.6) * Q::x(yl.z * 0.75 + 0.05 * kosma + 0.24 * d.comel);
    // dinlenen duruş (kontrapost): ağırlık arkadaki sağ bacakta, o kalça yüksek ve dışarıda, sol kalça 3° düşer; leğen 4° öne devrik
    let dur = can * (1.0 - yuru) * (1.0 - s.kayma) * (1.0 - d.comel) * (1.0 - 0.85 * nis) * (1.0 - s.kosu) * (1.0 - d.egil.abs()); qk = qk * Q::z(-KALCA_DUS * dur) * Q::x(LEGEN_ON * dur);
    let yan_kay = 0.018 * cos(f - PI * du) * yuru - 0.020 * dur; let mut kok = v3(d.yer.x, s.zemin_y + s.kalca_y, d.yer.z) + q_h.dn(v3(yan_kay, 0.0, -0.045 - 0.075 * d.comel)) + s.denge;
    let ky = s.kayma * can; let eg_ = EGIL_ACI * d.egil * can * (1.0 - ky); let vb = { let l = s.burk.boy(); if l > 1e-4 { Q::eks(s.burk * (1.0 / l), l.min(0.6)) } else { Q::BIR } }; let vk = Q::BIR.kar(vb, 0.25);
    // eğilme: leğen karşı yana kayar, ağırlık merkezi ayakların üstünde kalır; omurga beş omurda yana bükülür
    qk = vk * qk * Q::x(-0.50 * ky) * Q::z(-eg_ * 0.18); kok = kok + q_b.dn(v3(-0.022 * d.egil * can, -0.012 * d.egil.abs() * can, 0.0));
    if olu > 0.0 { let g = kis(d.olum * 2.2); let dus = 0.5 * G * (d.olum * 0.80) * (d.olum * 0.80); kok.y = (kok.y - dus).max(s.zemin_y + 0.13); kok = kok + q_b.dn(v3(0.10, 0.0, -0.42)) * olu; qk = (q_b * Q::x(-1.45 * yum(0.15, 1.0, olu)) * Q::z(0.25 * g * olu)).birim(); }
    // bacaklar: destek ayağı kalçayı aşağı çeker
    let l1 = (b(LOWERLEG01_L) - b(UPPERLEG01_L)).boy(); let l2 = (b(FOOT_L) - b(LOWERLEG01_L)).boy(); let bkok = b(ROOT); let mut bl = [(V3::SIFIR, Q::BIR); 2];
    for k in 0..2 {
        let a = &s.ayak[k]; let mut e = bilek(a.yer + V3::Y * a.yukari, egik(a) * Q::y(a.yaw), a.egim);
        if olu > 0.0 { let ya = if k == 0 { 1.0 } else { -1.0 }; let h = kok + q_b.dn(v3(ya * (0.17 + 0.05 * ya), 0.0, 0.72 - 0.14 * k as f32)); let h = v3(h.x, s.zemin_y + 0.075, h.z); e = (e.0.kar(h, olu), e.1.kar(q_b * Q::x(-1.0) * Q::z(-ya * 0.7), olu)); }
        bl[k] = e; let h = kok + qk.dn(b(BACAK[k][0]) - bkok); let dy = (e.0 - h).yatay().boy(); let uz = (l1 + l2) * 0.994; let enust = e.0.y + (uz * uz - dy * dy).max(0.01).sqrt(); if a.basili && h.y > enust && olu == 0.0 { kok.y -= h.y - enust; }
    }
    z.q[ROOT] = qk; z.p[ROOT] = kok;
    // gövde: kalçadan göğse beş omurda paylaşılan dönüş
    let bl_ = -0.44 * hazir * (1.0 - 0.25 * yuru) * (1.0 - NISAN_KARE * nis); let kosu_don = kar(0.09, 0.17, kosma) * cos(f) * yuru * (1.0 - 0.75 * hazir); let yb = q_b.ters().dn(yt);
    let gp = d.pitch * can; let one = yb.z * 0.9 + 0.07 * hazir + 0.10 * nis + 0.10 * kosma + 0.16 * d.comel - soluk * 0.018 - s.govde * 0.9; let mut qg = q_b * Q::z(-eg_) * Q::x(-gp * (0.62 + 0.30 * kis(gp) * nis)) * Q::y(bl_ + kosu_don) * Q::z(-yb.x * 0.7 - kl * 0.8 + 0.030 * dur + NISAN_YAT * nis) * Q::x(one - 0.42 * ky); qg = vb * qg;
    if olu > 0.0 { qg = qg.kar(qk * Q::x(0.12) * Q::y(0.2), olu); }
    let zincir = |z: &mut Poz, k: usize, q: Q| { let a = ATA[k] as usize; z.p[k] = z.p[a] + z.q[a].dn(b(k) - b(a)); z.q[k] = q; };
    // omurganın S'i: bel çukuru geriye, sırt kamburu öne. Soluk dalgası karından göğse çıkar: alt omur erken, üst omur geç açılır (soluk üssü); ek hız ve bellek istemez
    for (k, o, e, us) in [(SPINE05, 0.18, -0.010, 0.60), (SPINE04, 0.40, -0.050, 0.75), (SPINE03, 0.66, -0.030, 1.0), (SPINE02, 0.86, 0.022, 1.35), (SPINE01, 1.0, 0.0, 1.7)] { zincir(z, k, qk.kar(qg, o) * Q::x(e * dur - SOLUK_DALGA * soluk.max(0.0).powf(us) * can * (1.0 - o * 0.6))); }
    // boyun ve baş: bakış dünya yönünde sabit kalır (vestibülo-oküler dengeleme); nişanda yanak dipçiğe yatar
    let mut qh = Q::BIR.kar(vb, 0.45) * q_b * Q::z(-eg_ * 0.22) * Q::x(-gp) * Q::z(0.17 * nis) * Q::x(0.03 + s.govde * 0.35); if olu > 0.0 { qh = qh.kar(qg * Q::y(0.5) * Q::x(-0.2), olu); }
    let eg = Q::z(NISAN_BOYUN[1] * nis) * Q::x(0.30 * hazir + NISAN_BOYUN[0] * nis + 0.12 * kosma); for (k, o) in [(NECK01, 0.22), (NECK02, 0.48), (NECK03, 0.76)] { let q = qg.kar(qh, o); let e = Q::BIR.kar(eg, 1.0 - o * 0.6); zincir(z, k, q * e); }
    zincir(z, HEAD, qh); zincir(z, JAW, qh * Q::x(-0.006 + 0.065 * kis(soluk - 0.55) + 0.22 * olu)); zincir(z, EYE_L, qh); zincir(z, EYE_R, qh);
    // silah
    let gz = |z: &Poz, v: V3| z.p[SPINE01] + z.q[SPINE01].dn(v - b(SPINE01)); let cep = gz(z, v3(-0.128, 1.468, 0.125 - 0.010 * soluk)); let goz = z.p[HEAD] + qh.dn(V3::d([GOZ[1][0], GOZ[1][1], GOZ[1][2]]) - b(HEAD));
    let dl = if d.dolum >= 0.0 { sin(PI * kis(d.dolum)).powf(0.5) * can } else { 0.0 }; let sw = Q::y(titre[0] * 1.4 + s.tepme[2]) * Q::x(-(titre[1] * 1.4 + soluk * 0.0045 * (1.0 - 0.6 * nis) + s.tepme[1])) * Q::z(titre[2] * 2.0);
    let qs_h = q_b * Q::x(-gp + 0.03 + 0.10 * dl) * sw * Q::z(0.02 + 0.42 * dl); let ps_h = cep - qs_h.dn(v3(0.0, 0.014, -0.258 + s.tepme[0]));
    let qs_n = q_b * Q::x(-gp) * sw * Q::z(-0.55 * eg_); let ps_n = goz - qs_n.dn(v3(0.0, 0.1235, -0.190 + s.tepme[0]));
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
        let qg1 = z.q[SPINE01]; let om0 = z.p[SPINE01] + qg1.dn(b(c.u1) - b(SPINE01)); let yr = qg1.ters().dn(hp - om0); let kal = kis((yr.y + 0.18) * 1.0) * 0.30 + soluk.max(0.0).powf(1.7) * 0.026 + NISAN_OMUZ * nis - OMUZ_DUS * can * (1.0 - nis) * (1.0 - 0.5 * kosma * yuru); let ile = kis((yr.z - 0.12) * 1.1) * 0.34 + if k == 1 { 0.055 * hazir - s.dal * 6.0 } else { 0.38 * nis };   // sağ kürek öne gelir: dipçik omuz başıyla göğüs kası arasındaki çukura oturur
        zincir(z, c.kop, qg1 * Q::y(-c.yan * ile) * Q::z(c.yan * kal)); 
        // nişanda omuz dipçiğe gider: sağ köprücük, omuz cebini dipçiğin arkasına getiren en küçük dönüşle tamamlanır (kapalı çözüm, en çok OMUZ_DON)
        if k == 1 && nis > 0.0 && dl < 1.0 { let kp = z.p[c.kop]; let r = z.q[c.kop].dn(CEP_YER - b(c.kop)); let f = qs.ters().dn(kp + r - ps) - v3(0.0, 0.0, DIPCIK_Z); let f = v3(f.x, f.y - f.y.clamp(DIPCIK_Y[0], DIPCIK_Y[1]), f.z); let w = r.cap(-qs.dn(f)) * (1.0 / r.ic(r)); let l = w.boy(); if l > 1e-4 { z.q[c.kop] = Q::eks(w * (1.0 / l), l.min(OMUZ_DON) * nis * (1.0 - dl)) * z.q[c.kop]; } }
        let qkop = z.q[c.kop]; let om = z.p[c.kop] + qkop.dn(b(c.u1) - b(c.kop));
        let (bo, bd, bw) = (b(c.u1), b(c.f1), b(c.el)); let ku = kar(1.0, 0.35, bos); let kut = qg1.dn(v3(c.yan * (if k == 0 { DESTEK_DIRSEK } else { 0.62 }) * ku + c.yan * 0.12, -0.92 * ku, -0.20 - 0.9 * bos)); let (di, uc, yan) = iki(om, hp, (bd - bo).boy(), (bw - bd).boy(), kut);
        let bk = (bd - bo).dik((bw - bo).birim()).birim(); let qu = Q::yonel((bd - bo).birim(), bk, (di - om).birim(), yan); let qf = Q::yonel((bw - bd).birim(), bk, (uc - di).birim(), yan);
        // burulma dağılımı: omuzda üst kolun dönüşü, ön kolda bileğin dönüşü kemik boyunca paylaşılır (deri bükülmez)
        let eu = (bd - bo).birim(); let r = qkop.ters() * qu; let tw = r.burulma(eu); let q1 = qkop * r * Q::BIR.kar(tw, 0.55).ters(); let ef = (bw - bd).birim(); let te = (qf.ters() * hq).burulma(ef);
        zincir(z, c.om, qkop.kar(q1, 0.28)); z.p[c.u1] = om; z.q[c.u1] = q1.birim(); z.p[c.u2] = om + (di - om) * ((b(c.u2) - bo).boy() / (bd - bo).boy()); z.q[c.u2] = qu; z.p[c.f1] = di; z.q[c.f1] = (qf * Q::BIR.kar(te, ONKOL[0])).birim(); z.p[c.f2] = di + (uc - di) * ((b(c.f2) - bd).boy() / (bw - bd).boy()); z.q[c.f2] = (qf * Q::BIR.kar(te, ONKOL[1])).birim(); z.p[c.el] = uc; z.q[c.el] = hq;
        let mk = c.el + 1; for j in 0..4 { z.p[mk + j] = uc + hq.dn(b(mk + j) - bw); z.q[mk + j] = hq; }
        // parmaklar: kavrama açıları; kuvvet artınca doku ezilir, eklem biraz daha kapanır
        let g = if k == 0 { &kv.sol } else { &kv.sag }; let ez = ezilme(kuvvet); let fk = c.el + 5;
        if s.uzak && tuf > 0.99 && !(k == 0 && sol_m > 0.0) { for (j, (q, p)) in kv.hazir[k].iter().enumerate() { z.q[fk + j] = hq * *q; z.p[fk + j] = uc + hq.dn(*p); } continue; }
        for i in 0..5 {
            let zn = &kv.zincir[k][i]; let mut a = g.aci[i]; if k == 0 && sol_m > 0.0 { for (j, a) in a.iter_mut().enumerate() { *a = kar(*a, kv.sarjor.aci[i][j], sol_m); } }
            let gev = [0.10, 0.24, 0.28, 0.33, 0.38][i]; let br = bos.max(olu); for (j, a) in a.iter_mut().enumerate() { *a = kar(*a, gev * [1.0, 1.5, 0.9, 0.0][j] + if j == 3 { zn.topla(k, i) * 0.7 } else { 0.0 }, br); }
            if tuf > 0.0 { a[2] += ez / 0.022 * 0.35 * tuf; if k == 1 && i == 1 { let dy = [0, 1, 2, 3].map(|j| kar(kv.tetik[0][j], kv.tetik[1][j], d.tetik)); let uz = TETIK_UZ; let h = kis(d.nisan + d.tetik * 3.0); for j in 0..4 { a[j] = kar(a[j], kar(uz[j], dy[j], h), tuf); } } }
            a[0] += titre[3 + i + k * 4] * 1.5; let (q3, p3, _) = zn.coz(hq, uc, a); for j in 0..3 { z.q[fk + i * 3 + j] = q3[j]; z.p[fk + i * 3 + j] = p3[j]; }
        }
    }
    // bacaklar: kalça -> diz -> bilek
    for k in 0..2 {
        let c = &BACAK[k]; let ya = if k == 0 { 1.0 } else { -1.0 }; let (bh, bd, bw) = (b(c[0]), b(c[2]), b(c[4])); let h = z.p[ROOT] + qk.dn(bh - bkok); let (hp, hq) = bl[k]; let ay = s.ayak[k].yaw; let on = Q::y(ay * 0.0 + hy + aci(ay - hy) * 0.6).dn(v3(ya * (0.10 + 0.16 * d.comel), 0.0, 1.0)); let on = if olu > 0.0 { on.kar(V3::Y, olu) } else { on };
        let (di, uc, yan) = iki(h, hp, l1, l2, on); let bk = v3(0.0, 0.0, 1.0); let qu = Q::yonel((bd - bh).birim(), bk, (di - h).birim(), yan); let qf = Q::yonel((bw - bd).birim(), bk, (uc - di).birim(), yan); let eu = (bd - bh).birim(); let tw = (qk.ters() * qu).burulma(eu);
        z.p[c[0]] = h; z.q[c[0]] = (qu * Q::BIR.kar(tw, 0.5).ters()).birim(); z.p[c[1]] = h + (di - h) * ((b(c[1]) - bh).boy() / l1); z.q[c[1]] = qu; let te = (qf.ters() * hq).burulma((bw - bd).birim()); z.p[c[2]] = di; z.q[c[2]] = qf; z.p[c[3]] = di + (uc - di) * ((b(c[3]) - bd).boy() / l2); z.q[c[3]] = (qf * Q::BIR.kar(te, 0.5)).birim(); z.p[c[4]] = uc; z.q[c[4]] = hq;
        // parmak bükülmesi: topuk kalkınca ayak parmakları yerde düz kalır
        let e = s.ayak[k].egim; let dz = if s.ayak[k].basili { -(-e).clamp(0.0, MTP) } else { e.min(0.0) * 0.35 }; z.q[c[5]] = hq * Q::x(dz * can); z.p[c[5]] = uc + hq.dn(b(c[5]) - bw);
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
    let v = d.hiz.yatay(); let h = v.boy(); let mut s = Beden { faz, oncekihiz: d.hiz, zemin_y: d.yer.y, oturdu: true, ..Beden::default() }; let sap = if h > 0.35 { let a = aci(atan2(v.x, v.z) - d.yaw); if a.abs() > 1.85 { aci(a + PI) } else { a } } else { 0.0 }; s.kalca_sap = sap.clamp(-0.95, 0.95); s.kosu = if h > 4.3 && d.nisan < 0.3 && d.dolum < 0.0 { 1.0 } else { 0.0 }; s.yatma = v * 0.022; s.kayma = d.kay;
    let du = yerde(h); let tm = 2.0 / siklik(h); let ko = yum(1.9, 2.6, h); let yuru = h > 0.25; s.kalca_y = 0.940 - 0.36 * d.comel - 0.010 * kis(h / 2.0) - 0.022 * ko + if yuru { kar(0.017 * kis(h / 1.2), -0.032, ko) * cos(TAU * (2.0 * faz - du)) } else { 0.0 };
    if d.kay > 0.0 { s.kalca_y = kar(s.kalca_y, 0.27, d.kay); }
    for k in 0..2 { let yan = if k == 0 { 1.0 } else { -1.0 }; let hy = d.yaw + s.kalca_sap; if d.kay > 0.0 { let y = v * (1.0 / h.max(0.1)); let t = v3(y.z, 0.0, -y.x); s.ayak[k] = Ayak { yer: d.yer + y * [0.14, 0.84][k] + t * (yan * [0.13, 0.05][k]), yaw: atan2(y.x, y.z), basili: true, egim: [-0.35, 0.55][k], ..Ayak::default() }; continue; } if !yuru { let e = ev(d, &s, k); s.ayak[k] = Ayak { yer: e, yaw: d.yaw + yan * 0.20 - 0.12, basili: true, ..Ayak::default() }; continue; } let mut f = faz + 0.5 * k as f32; f -= f.floor(); let ort = kar(0.085, 0.045, yum(1.0, 3.0, h)); let y = d.yer + Q::y(hy).dn(v3(yan * ort, 0.0, -0.01)); let a = 0.5 * du * tm; let (bas, u) = if f < du { (true, f / du) } else { (false, (f - du) / (1.0 - du)) }; let o = if bas { a * (1.0 - 2.0 * u) } else { let e = yum(0.0, 1.0, u) * 0.45 + u * 0.55; let tk = u * (1.0 - du) * tm; (-a - tk) * (1.0 - e) + ((1.0 - u) * (1.0 - du) * tm + a) * e }; s.ayak[k] = Ayak { yer: y + v * o, yaw: hy + yan * 0.09, basili: bas, egim: ayak_egimi(bas, u, h), yukari: if bas { 0.0 } else { salinim_yuksek(u, h) }, ..Ayak::default() }; }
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
        let kv = Kavramalar::kur(); let mut z = Poz::BOS; let mut t = 7u32; let mut enb = 0f32; for i in 0..20000 { let mut r = |a: f32, c: f32| kar(a, c, zar(&mut t)); let d = Durum { yer: v3(0.0, 0.0, 0.0), hiz: v3(r(-5.0, 5.0), 0.0, r(-5.0, 5.0)), yaw: r(-3.0, 3.0), pitch: r(-1.4, 1.4), comel: r(0.0, 1.0), nisan: r(0.0, 1.0), silah: (i % 3 != 0) as i32 as f32, dolum: if i % 5 == 0 { r(0.0, 1.0) } else { -1.0 }, olum: if i % 11 == 0 { r(0.0, 2.0) } else { -1.0 }, tetik: r(0.0, 1.0), ates: 0, ..Durum::default() }; let f = r(0.0, 1.0); anlik(&d, f, &kv, &mut z); for k in 0..KEMIK { assert!(z.p[k].boy() < 9.0 && (z.q[k].x * z.q[k].x + z.q[k].y * z.q[k].y + z.q[k].z * z.q[k].z + z.q[k].w * z.q[k].w - 1.0).abs() < 1e-2, "{i} {k} {:?} {:?}", z.p[k], z.q[k]); } for (a, c) in [(UPPERARM01_L, LOWERARM01_L), (LOWERARM01_L, WRIST_L), (UPPERARM01_R, LOWERARM01_R), (UPPERLEG01_L, LOWERLEG01_L), (LOWERLEG01_R, FOOT_R)] { enb = enb.max(((z.p[a] - z.p[c]).boy() - (b(a) - b(c)).boy()).abs()); } } println!("en büyük kemik boyu sapması {:.4} mm", enb * 1000.0); assert!(enb < 1e-4); }
    #[test] fn kosarken_eller_silahta() { let kv = Kavramalar::kur(); let mut z = Poz::BOS; let mut e = [0f32; 2]; for k in 0..40 { anlik(&Durum { hiz: v3(0.0, 0.0, 5.4), ..Durum::default() }, k as f32 / 40.0, &kv, &mut z); let sg = |v: V3| z.p[SILAH] + z.q[SILAH].dn(v); e[0] = e[0].max((z.p[WRIST_L] - sg(kv.sol.bilek)).boy()); e[1] = e[1].max((z.p[WRIST_R] - sg(kv.sag.bilek)).boy()); } println!("koşu el sapması mm sol {:.1} sağ {:.1}", e[0] * 1e3, e[1] * 1e3); assert!(e[0] < 0.015 && e[1] < 0.015); }
    fn parmak(s: usize, i: usize, q: Q, bil: V3, a: [f32; 4]) -> ([Q; 3], [V3; 3], V3) { Zincir::kur(s, i).coz(q, bil, a) }
    /// Tutuşun kusuru: parmak boşluğu, iç içe geçme, avuç teması, bileğin ön kolla açısı. Dönen: (puan, en büyük parmak boşluğu, en derin geçme) mm.
    /// Nişan alırken arpacığın önü açık: sol elin hiçbir parmağı nişan çizgisine 3 mm'den fazla yaklaşmaz.
    #[test] fn nisan_cizgisi_acik() { let kv = Kavramalar::kur(); let mut en = 0f32; for i in 0..5 { let (_, ps, uc) = parmak(0, i, kv.sol.q, kv.sol.bilek, kv.sol.aci[i]); for (j, x) in [ps[1], ps[2], uc].into_iter().enumerate() { if x.x.abs() < 0.03 { en = en.max(x.y + PARMAK_R[i][j]); } } } println!("sol el tepesi {:.1} mm, nişan çizgisi 123.5 mm, başparmak {:?}° temas {:.1} mm", en * 1e3, kv.sol.aci[0].map(|x| (x * 57.3).round()), kv.sol.temas[0] * 1e3); assert!(en < 0.1205); }
    fn tutus_puan(s: usize, t: &Tutus, ku: &Kutu, on: V3, engel: &[Kutu]) -> (f32, f32, f32) {
        let mut k = kavra(s, t, ku); if s == 0 && ku.hx > 0.012 { basparmak_indir(s, &mut k, ku); } let w = b(if s == 0 { WRIST_L } else { WRIST_R }); let n = k.q.dn(el_taban(s).1); let (mut p, mut bos, mut gec) = (0f32, 0f32, 0f32);
        for i in 0..5 { if s == 1 && i == 1 { continue; } let (_, ps, uc) = parmak(s, i, k.q, k.bilek, k.aci[i]); let u = [ps[1], ps[2], uc]; let mut yak = 9f32;
            for j in 0..3 { for o in [0.3, 0.6, 0.9] { let x = ps[j].kar(u[j], o); let g = (ku.uz(x) - PARMAK_R[i][j]) * 1e3; if j > 0 { yak = yak.min(g.abs().max(if j == 2 { g } else { 0.0 })); } let mut d = -g; for e in engel { d = d.max((PARMAK_R[i][j] - e.uz(x)) * 1e3); } gec = gec.max(d); p += (d - 1.5).max(0.0) * 1.2; } let g = (ku.uz(ps[j].kar(u[j], 0.6)) - PARMAK_R[i][j]) * 1e3; p += g.max(0.0) * [0.10, 0.25, 0.5][j]; }
            let g = if i == 0 { /* başparmak silaha ucuyla da yaslanabilir: boğum boyunca en yakın nokta */ [0.5, 0.7, 0.95] } else { [0.7; 3] }.iter().map(|o| (ku.uz(ps[2].kar(uc, *o)) - PARMAK_R[i][2]) * 1e3).fold(9e9, f32::min); bos = bos.max(g); p += (g - 1.6).max(0.0) * 5.0; let _ = yak;
            if i > 0 { p += (k.aci[i][1] - 1.55).max(0.0) * 12.0 + (0.15 - k.aci[i][0]).max(0.0) * 25.0; let k0 = if s == 0 { FINGER1_1_L } else { FINGER1_1_R } + i * 3; for o in [0.35, 0.65, 0.92] { let x = k.bilek + k.q.dn((b(k0) - w) * o) + n * 0.002; let g = (ku.uz(x) - 0.013) * 1e3; let mut d = -g; for e in engel { d = d.max((0.013 - e.uz(x)) * 1e3); } p += (d - 2.0).max(0.0) * 1.2; if o > 0.6 { p += (g - 4.0).max(0.0) * 0.12; } } } }
        let c = t.f.birim().ic(on.birim()); p += (0.80 - c).max(0.0) * 60.0; if s == 0 { /* kol boyu: bilek omuzdan uzaklaşmasın */ p += (t.bilek.z - 0.250).max(0.0) * 6000.0; p += (gec - 2.85).max(0.0) * 40.0; if ku.hx > 0.012 { { let (_, ps, uc) = parmak(s, 0, k.q, k.bilek, k.aci[0]); p += (uc.y.max(ps[2].y) + PARMAK_R[0][2] - BAS_UST).max(0.0) * 4000.0; } /* kundak: avuç altta, parmaklar alttan sarıp sağ yüzde kıvrılır */ for i in 1..5 { let (_, ps, uc) = parmak(s, i, k.q, k.bilek, k.aci[i]); p += (uc.x + 0.017).max(0.0) * 900.0 + (ps[0].y - 0.050).max(0.0) * 600.0 + (0.068 - uc.y).max(0.0) * 350.0 + (k.aci[i][0] - 0.85).max(0.0) * 14.0; p += (parmak(s, i, k.q, k.bilek, k.aci[i]).2.y - 0.110).max(0.0) * 350.0; } } } // yan yana parmaklar: birbirine girmez, araları açılmaz, kıvrılma komşudan komşuya düzgün akar
        for i in (if s == 1 { 2 } else { 1 })..4 { let (_, p1, u1) = parmak(s, i, k.q, k.bilek, k.aci[i]); let (_, p2, u2) = parmak(s, i + 1, k.q, k.bilek, k.aci[i + 1]); let kn = |p: &[V3; 3], u: V3, x: f32| { let j = (x as usize).min(2); p[j].kar(if j < 2 { p[j + 1] } else { u }, x - j as f32) };
            for a in [1.0f32, 1.5, 2.0, 2.5, 2.9] { let x = kn(&p1, u1, a); let mut en = 9f32; for m in 0..24 { en = en.min((kn(&p2, u2, m as f32 * 0.125) - x).boy()); } let j = (a as usize).min(2); let g = (en - PARMAK_R[i][j] - PARMAK_R[i + 1][j]) * 1e3; p += (-g - 2.5).max(0.0) * 1.0 + (g - 4.0).max(0.0) * 0.35; }
            for x in [i, i + 1] { p += (0.62 - k.aci[x][1]).max(0.0) * 45.0 + (k.aci[x][0] - 1.38).max(0.0) * 20.0; }
            for j in 0..2 { p += ((k.aci[i][j] - k.aci[i + 1][j]).abs() - 0.26).max(0.0) * 30.0; } }
        if s == 1 && p < 60.0 { let (h, a) = tetik_coz(&k, 0.0); p += (h * 1e3 - 1.0).max(0.0) * 1.5 + (0.2 - a[1]).max(0.0) * 20.0; } (p, bos, gec)
    }
    /// Tetik korkuluğu: düz duran işaret parmağı dışında kalmalı.
    const KORKULUK: Kutu = Kutu { a: v3(0.0, 0.0245, 0.02), c: v3(0.0, 0.0245, 0.115), hx: 0.0110, hv: 0.0175, r: 0.002 };
    const GOVDE: Kutu = Kutu { a: v3(0.0, 0.073, -0.05), c: v3(0.0, 0.073, 0.262), hx: 0.016, hv: 0.031, r: 0.004 };
    /// Tutuş araması (elle çalışır): cargo test --release --lib tutus_ara -- --ignored --nocapture
    #[test] #[ignore] fn tutus_ara() {
        let so = |f: V3, n: V3, w: V3| Tutus { f, n, bilek: w, bas: 0.2 }; let sb = || vec![GOVDE, Kavramalar::SARJOR_K]; let on = v3(-0.45, 0.35, 0.82);
        let is = [(0usize, "SOL", so(v3(-0.4, -0.5, 0.76), v3(-0.8, 0.55, -0.1), v3(0.065, 0.075, 0.245)), Kavramalar::KUNDAK_K, on, sb()), (0, "SOL", so(v3(-0.6, -0.2, 0.76), v3(-0.5, 0.8, -0.2), v3(0.08, 0.05, 0.245)), Kavramalar::KUNDAK_K, on, sb()), (0, "SOL", Tutus { bas: -0.2, ..Kavramalar::SOL }, Kavramalar::KUNDAK_K, on, sb()), (1, "SAG", so(v3(0.10, 0.10, 0.97), v3(0.90, 0.35, 0.0), v3(-0.039, -0.02, -0.075)), Kavramalar::KABZA_K, v3(0.25, -0.15, 0.95), vec![]), (1, "SAG", so(v3(0.05, -0.2, 0.97), v3(0.98, 0.1, 0.1), v3(-0.034, 0.01, -0.063)), Kavramalar::KABZA_K, v3(0.25, -0.15, 0.95), vec![]), (1, "SAG", Kavramalar::SAG, Kavramalar::KABZA_K, v3(0.25, -0.15, 0.95), vec![]), (0, "SARJOR", Kavramalar::SARJOR, Kavramalar::SARJOR_K, v3(-0.4, 0.35, 0.85), vec![])];
        std::thread::scope(|sc| for (no, (s, ad, t0, ku, on, en)) in is.into_iter().enumerate() { if std::env::var("EL").is_ok_and(|e| e != ad) { continue; } sc.spawn(move || {
            let mut z = 77 + no as u32 * 131; let mut iyi: Vec<(f32, Tutus)> = Vec::new(); let bas = std::time::Instant::now(); let orta = (ku.a + ku.c) * 0.5;
            let yeni = |t: &Tutus, m: f32, z: &mut u32| { let mut r = |a: f32| (zar(z) * 2.0 - 1.0) * a * m; Tutus { f: (t.f.birim() + v3(r(0.7), r(0.6), r(0.7))).birim(), n: t.n.birim() + v3(r(0.8), r(0.6), r(0.5)), bilek: t.bilek + v3(r(0.05), r(0.06), r(0.06)), bas: kis_t(t.bas + r(0.5)) } };
            let _ = orta; if std::env::var("YAKIN").is_ok() { iyi = (0..12).map(|_| (tutus_puan(s, &t0, &ku, on, &en).0, t0)).collect(); } while iyi.len() < 12 || (std::env::var("YAKIN").is_err() && bas.elapsed().as_secs_f32() < 12.0) { let t = yeni(&t0, 1.0, &mut z); let p = tutus_puan(s, &t, &ku, on, &en).0; iyi.push((p, t)); if iyi.len() > 4000 { iyi.sort_by(|a, b| a.0.total_cmp(&b.0)); iyi.truncate(12); } }
            iyi.sort_by(|a, b| a.0.total_cmp(&b.0)); iyi.truncate(12); let mut m = if std::env::var("YAKIN").is_ok() { 0.06 } else { 0.3 }; while bas.elapsed().as_secs_f32() < 32.0 { for x in iyi.iter_mut() { for _ in 0..40 { let t = yeni(&x.1, m, &mut z); let p = tutus_puan(s, &t, &ku, on, &en).0; if p < x.0 { *x = (p, t); } } } m = (m * 0.985f32).max(0.004); }
            iyi.sort_by(|a, b| a.0.total_cmp(&b.0)); let (p, t) = iyi[0]; let e = tutus_puan(s, &t, &ku, on, &en); println!("{ad}: puan {p:.1} boşluk {:.1} geçme {:.1} mm {t:?} açı {:?}", e.1, e.2, kavra(s, &t, &ku).aci.map(|x| x.map(|y| (y * 57.3).round()))); }); });
    }
    #[test] #[ignore] fn tetik_ara() { let g = kavra(1, &Kavramalar::SAG, &Kavramalar::KABZA_K); for (ad, y) in [("dokunur", 0.0), ("basılı", 0.005)] { let e = tetik_coz(&g, y); println!("{ad} hata {:.1} mm açı {:?}", e.0 * 1e3, e.1); } }
    fn kis_t(x: f32) -> f32 { x.clamp(-0.45, 0.45) }
    /// Her parmağın son boğumu tuttuğu parçaya değer (en çok 2 mm boşluk), silaha 3 mm'den çok girmez; işaret parmağı tetikte.
    #[test] fn parmaklar_kavrar() { for (s, ad, t, ku, en) in [(1usize, "sağ", Kavramalar::SAG, Kavramalar::KABZA_K, vec![]), (0, "sol", Kavramalar::SOL, Kavramalar::KUNDAK_K, vec![GOVDE, Kavramalar::SARJOR_K]), (0, "şarjör", Kavramalar::SARJOR, Kavramalar::SARJOR_K, vec![])] { let (_, bos, gec) = tutus_puan(s, &t, &ku, t.f, &en); println!("{ad}: boşluk {bos:.1} mm, geçme {gec:.1} mm"); assert!(bos < 2.0 && gec < 3.0); }
        let g = kavra(1, &Kavramalar::SAG, &Kavramalar::KABZA_K); let (_, ps, uc) = parmak(1, 1, g.q, g.bilek, TETIK_UZ); let mut en = 9f32; for (a, c, r) in [(ps[0], ps[1], 0.0098), (ps[1], ps[2], 0.0088), (ps[2], uc, 0.0078)] { for o in [0.0, 0.5, 1.0] { let x = a.kar(c, o); en = en.min((KORKULUK.uz(x).min(GOVDE.uz(x)) - r) * 1e3); } } println!("düz işaret parmağı payı {en:.1} mm {ps:?} {uc:?}"); assert!(en > -1.0); for y in [0.0, 0.005] { let e = tetik_coz(&g, y).0 * 1e3; println!("tetik {e:.1} mm"); assert!(e < 4.0); } }
    /// PIP ve DIP saf menteşe: boğum kendi çevresinde dönmez (2°'den az), MCP yana en çok 15°; kapalı elde komşu parmaklar koşut (8°).
    #[test] fn parmak_mentese() {
        let (mut bur, mut yan, mut kos) = (0f32, 0f32, 0f32); let ac = |q: Q| 2.0 * acos(q.w.abs().min(1.0)) * 57.2958; let kv = Kavramalar::kur();
        for s in 0..2 { for i in 1..5 { let zn = Zincir::kur(s, i); for a in 0..8 { let (p, d) = (a as f32 * 0.22, a as f32 * 0.14); let (q, _, _) = zn.coz(Q::BIR, V3::SIFIR, [0.4, p, d, zn.topla(s, i)]); for j in 1..3 { let r = q[j - 1].ters() * q[j]; bur = bur.max(ac(r.burulma(zn.d[j].birim()))); } } } }
        for (s, g) in [(1usize, &kv.sag), (0, &kv.sol), (0, &kv.sarjor)] { for i in 1..5 { yan = yan.max(g.aci[i][3].abs() * 57.2958); if i < 4 { let e = |i: usize| (g.q * Q::eks(kv.zincir[s][i].n, g.aci[i][3])).dn(kv.zincir[s][i].e[0]); kos = kos.max(acos(e(i).ic(e(i + 1)).min(1.0)) * 57.2958); } } }
        println!("burulma {bur:.2}° yana {yan:.1}° komşu eksen farkı {kos:.1}°"); assert!(bur < 2.0 && yan < 15.01 && kos < 8.0);
    }
    /// Ön kol burulması iki yarıya eşit dağılır: hiçbir komşu kemik çifti arasında toplamın yarısından fazlası kalmaz, bilekte 30°'yi geçmez.
    #[test] fn onkol_burulmasi() {
        let kv = Kavramalar::kur(); let mut z = Poz::BOS; let mut en = [0f32; 2]; let ac = |q: Q| 2.0 * acos(q.w.abs().min(1.0)) * 57.2958;
        for (nis, comel, egil, kay, dol) in [(0.0, 0.0, 0.0, 0.0, -1.0), (1.0, 0.0, 0.0, 0.0, -1.0), (0.0, 1.0, 0.0, 0.0, -1.0), (1.0, 1.0, 1.0, 0.0, -1.0), (1.0, 0.0, -1.0, 0.0, -1.0), (0.0, 0.0, 0.0, 1.0, -1.0), (0.0, 0.0, 0.0, 0.0, 0.3)] { for pit in [-0.8f32, 0.0, 0.8] {
            anlik(&Durum { nisan: nis, comel, egil, kay, dolum: dol, pitch: pit, ..Durum::default() }, 0.0, &kv, &mut z);
            for (k, c) in KOL.iter().enumerate() { let e = (b(c.el) - b(c.f1)).birim(); let ust = ac((z.q[c.f1].ters() * z.q[c.f2]).burulma(e)); let bil = ac((z.q[c.f2].ters() * z.q[c.el]).burulma(e)); en[k] = en[k].max(bil); if bil > 22.0 { println!("nişan {nis} çömel {comel} eğil {egil} kay {kay} dolum {dol} bakış {pit} kol {k}: toplam {:.0}°", ust + bil + ac((z.q[c.u2].ters() * z.q[c.f1]).burulma(e))); } assert!(bil <= ust * 0.5 + 1.0, "{ust} {bil}"); } } }
        println!("bilekte kalan burulma ° sol {:.1} sağ {:.1}", en[0], en[1]); assert!(en[0] < 30.0 && en[1] < 30.0);
    }
    #[test] fn eller_silahta() { let kv = Kavramalar::kur(); for (a, k) in [("sağ", &kv.sag), ("sol", &kv.sol), ("şarjör", &kv.sarjor)] { println!("{a}: açı {:?} boşluk mm {:?}", k.aci.map(|x| x.map(|y| (y * 57.3).round())), k.temas.map(|x| (x * 1000.0).round())); } let mut z = Poz::BOS; for n in [0.0, 1.0] { for p in [-0.9, 0.0, 0.9] { anlik(&Durum { nisan: n, pitch: p, ..Durum::default() }, 0.0, &kv, &mut z); let sg = |v: V3| z.p[SILAH] + z.q[SILAH].dn(v); let (l, r) = ((z.p[WRIST_L] - sg(kv.sol.bilek)).boy(), (z.p[WRIST_R] - sg(kv.sag.bilek)).boy()); println!("nişan {n} bakış {p}: el sapması sol {:.1} sağ {:.1} mm", l * 1e3, r * 1e3); assert!(l < 0.012 && r < 0.012); } } }
    #[test] fn denge_toparlar() { let kv = Kavramalar::kur(); let mut s = Beden::default(); let d = Durum::default(); let mut z = Poz::BOS; for _ in 0..60 { ilerlet(&d, &mut s, &duz, 1.0 / 60.0, 0.0); } darbe(&mut s, v3(70.0, 0.0, 0.0), 80.0); let mut enb = 0f32; let mut adim = 0; let mut on = [true; 2]; for _ in 0..180 { ilerlet(&d, &mut s, &duz, 1.0 / 60.0, 0.0); poz(&d, &s, &kv, &[0.0; 12], 0.0, 6.0, &mut z); enb = enb.max(s.denge.boy()); for k in 0..2 { if on[k] && !s.ayak[k].basili { adim += 1; } on[k] = s.ayak[k].basili; } } println!("darbe: en çok {:.0} mm sapma, {adim} adım, 3 s sonra {:.2} mm", enb * 1e3, s.denge.boy() * 1e3); assert!(enb > 0.04 && enb < 0.3 && adim >= 1 && s.denge.boy() < 0.002); }
    #[test] fn belleksiz_fark() { let kv = Kavramalar::kur(); let mut y = Poz::BOS; let mut e = [0f32; 6]; yurut(5.0, 3.0, |t, d, s, z| if t > 1.5 { anlik(d, s.faz, &kv, &mut y); for i in 0..NKAP { let k = BOLGE[i] as usize; e[k] = e[k].max((z.kapsul[i].a - y.kapsul[i].a).boy()).max((z.kapsul[i].b - y.kapsul[i].b).boy()); } }); println!("görülen/vurulan beden farkı, mm [baş boyun göğüs karın kol bacak]: {:?}", e.map(|x| (x * 1000.0).round())); assert!(e[0] < 0.02 && e[5] < 0.08); }
    /// Topuk kalkışında parmak kökü 45°'yi geçmez; parmak ucu yerden kopmaz, yere girmez.
    #[test] fn parmak_koku_45() { for v in [1.4, 2.4, 5.0] { let (mut enb, mut ucy) = (0f32, 0f32); yurut(v, 4.0, |t, _, s, z| if t > 1.0 { for k in 0..2 { if s.ayak[k].basili && s.ayak[k].egim < 0.0 { let c = &BACAK[k]; let r = z.q[c[4]].ters() * z.q[c[5]]; enb = enb.max(2.0 * acos(r.w.abs())); let y = z.p[c[5]] + z.q[c[5]].dn(V3::d(UC[c[5]]) - b(c[5])); ucy = ucy.max((y.y - UC[c[5]][1]).abs()); } } }); println!("{v} m/s: MTP en çok {:.1}°, parmak ucu yüksekliği sapması {:.1} mm", enb * 57.2958, ucy * 1e3); assert!(enb < MTP + 0.01 && ucy < 0.012); } }
    /// 15° eğimli zeminde taban zemine yatar (sapma 2°'den az).
    #[test] fn egimli_zemin() { let e = 15f32.to_radians(); let (sn, cs) = sc(e); let zm = |_: f32, z: f32, _: f32| (z * sn / cs, v3(0.0, cs, -sn)); let kv = Kavramalar::kur(); let mut s = Beden::default(); let d = Durum::default(); let mut z = Poz::BOS; for _ in 0..240 { ilerlet(&d, &mut s, &zm, 1.0 / 120.0, 0.0); } poz(&d, &s, &kv, &[0.0; 12], 0.0, 6.0, &mut z); for k in 0..2 { let n = z.q[BACAK[k][4]].dn(V3::Y); let a = acos(n.ic(v3(0.0, cs, -sn))) * 57.2958; println!("ayak {k}: taban ile zemin arası {a:.2}°"); assert!(a < 2.0); } }
    /// Basınç merkezi hiçbir an destek alanından çıkmaz; 20 N s itmede adım atılır ve denge döner.
    #[test] fn zmp_destek_icinde() { for (itme, adimli) in [(8.0, false), (45.0, true), (90.0, true)] { let mut s = Beden::default(); let d = Durum::default(); for _ in 0..120 { ilerlet(&d, &mut s, &duz, 1.0 / 120.0, 0.0); } darbe(&mut s, v3(0.0, 0.0, -itme), 80.0); let (mut zm, mut ad, mut sp, mut tas) = (0f32, 0, 0f32, f32::MIN); let mut on = [true; 2]; for _ in 0..360 { ilerlet(&d, &mut s, &duz, 1.0 / 120.0, 0.0); zm = zm.max(s.zmp); tas = tas.max(s.zmp - 0.13 - s.ayak.iter().map(|a| a.yer.yatay().boy()).fold(0.0, f32::max)); sp = sp.max(s.denge.boy()); for k in 0..2 { if on[k] && !s.ayak[k].basili { ad += 1; } on[k] = s.ayak[k].basili; } } println!("itme {itme} N s: basınç merkezi en çok {:.0} mm, ağırlık merkezi {:.0} mm, {ad} adım, sonda {:.1} mm", zm * 1e3, sp * 1e3, s.denge.boy() * 1e3); assert!(tas <= 1e-4 && s.denge.boy() < 0.004 && (ad > 0) == adimli); } }
    /// Geri tepme: tepe 35 ms, 140 ms'de %5'in altında; dalga bilekten köprücüğe, oradan göğse gecikerek geçer.
    #[test] fn geri_tepme_zamani() { let mut s = Beden::default(); let mut d = Durum::default(); let dt = 1.0 / 960.0; for _ in 0..200 { ilerlet(&d, &mut s, &duz, dt, 0.0); } d.ates = 1; let mut en = [(0f32, 0f32); 3]; let mut son = 0f32; for i in 1..400 { ilerlet(&d, &mut s, &duz, dt, 0.0); let t = i as f32 * dt; for (e, x) in en.iter_mut().zip([s.tepme[0], s.dal, s.govde]) { if x > e.0 { *e = (x, t); } } if t >= 0.140 { son = son.max(s.tepme[0].abs() / en[0].0); } } println!("tepe: silah/bilek {:.0} ms ({:.1} mm), köprücük {:.0} ms, göğüs {:.0} ms; 140 ms sonrası en çok %{:.1}", en[0].1 * 1e3, en[0].0 * 1e3, en[1].1 * 1e3, en[2].1 * 1e3, son * 100.0); assert!((0.031..0.039).contains(&en[0].1) && son < 0.06 && en[0].1 < en[1].1 && en[1].1 < en[2].1); }
    /// Vuruş: gövde merminin gittiği yöne döner, sol omuza gelen mermi solu geriye savurur, 1 sn'de toparlanır.
    #[test] fn vurus_torku() { for (b_, sol) in [(0u8, true), (2, true), (4, true), (4, false), (5, true)] { let mut s = Beden::default(); let d = Durum::default(); for _ in 0..60 { ilerlet(&d, &mut s, &duz, 1.0 / 120.0, 0.0); } vurul(&mut s, 0.0, b_, sol, v3(0.0, 0.0, -5.6)); let (mut e, mut dz) = (V3::SIFIR, 0f32); for _ in 0..120 { ilerlet(&d, &mut s, &duz, 1.0 / 120.0, 0.0); if s.burk.boy() > e.boy() { e = s.burk; } dz = dz.max(s.diz); } println!("bölge {b_} sol {sol}: en çok öne/arkaya {:.1}°, burulma {:.1}°, diz {:.0} mm, 1 s sonra {:.2}°", e.x * 57.3, e.y * 57.3, dz * 1e3, s.burk.boy() * 57.3); if b_ == 0 || b_ == 2 { assert!(e.x < -0.02); } if b_ == 4 { assert!(e.y.abs() > 0.05 && (e.y > 0.0) == sol); } if b_ == 5 { assert!(dz > 0.01); } assert!(s.burk.boy() < 0.01); } }
    /// Hazır parmak tablosu, tam çözümle aynı eli verir.
    #[test] fn uzak_parmak() { let kv = Kavramalar::kur(); let mut a = Poz::BOS; let mut c = Poz::BOS; let d = Durum::default(); let mut s = Beden::default(); for _ in 0..30 { ilerlet(&d, &mut s, &duz, 1.0 / 60.0, 0.0); } poz(&d, &s, &kv, &[0.0; 12], 0.0, 6.0, &mut a); s.uzak = true; poz(&d, &s, &kv, &[0.0; 12], 0.0, 6.0, &mut c); let e = (0..KEMIK).map(|k| (a.p[k] - c.p[k]).boy()).fold(0.0, f32::max); println!("uzak eldeki en büyük fark {:.1} mm", e * 1e3); assert!(e < 0.012); }
    /// Dinlenen duruş: leğen 2-5° yana düşer ve 3-7° öne devrilir, sağ (yük taşıyan) kalça yüksektir; nişan alınca duruş toparlanır.
    #[test] fn durus_dogal() {
        let kv = Kavramalar::kur(); let ol = |nis: f32| { let d = Durum { nisan: nis, ..Durum::default() }; let mut s = Beden::default(); let mut z = Poz::BOS; for _ in 0..120 { ilerlet(&d, &mut s, &duz, 1.0 / 60.0, 0.0); } poz(&d, &s, &kv, &[0.0; 12], 0.0, 6.0, &mut z); z };
        let (a, n) = (ol(0.0), ol(1.0)); let egim = |z: &Poz| { let k = z.p[UPPERLEG01_R] - z.p[UPPERLEG01_L]; (k.y / k.boy()).asin() * 57.2958 }; let on = |z: &Poz| { let y = z.q[0].dn(v3(0.0, 0.0, 1.0)); -y.y.asin() * 57.2958 };
        let omuz = |z: &Poz, k: usize| z.p[SPINE01].y - z.p[k].y; let dus = [omuz(&a, UPPERARM01_L) - omuz(&n, UPPERARM01_L), omuz(&a, UPPERARM01_R) - omuz(&n, UPPERARM01_R)];
        println!("dinlenirken leğen yana {:.1}° (nişanda {:.1}°), öne {:.1}°; omuz nişana göre {:.0} / {:.0} mm aşağıda", egim(&a), egim(&n), on(&a), dus[0] * 1e3, dus[1] * 1e3);
        assert!((2.0..5.0).contains(&egim(&a)) && egim(&n).abs() < 1.5 && (3.0..7.0).contains(&on(&a)) && dus.iter().all(|x| *x > 0.005));
    }
    /// Soluk dalgası karından göğse çıkar: yarı solukta alt omur yolunun daha büyük payını almıştır; soluk omuzu kaldırır, ayağı oynatmaz.
    #[test] fn soluk_dalgasi() {
        let kv = Kavramalar::kur(); let d = Durum::default(); let mut s = Beden::default(); for _ in 0..120 { ilerlet(&d, &mut s, &duz, 1.0 / 60.0, 0.0); } let al = |so: f32| { let mut z = Poz::BOS; poz(&d, &s, &kv, &[0.0; 12], so, 6.0, &mut z); z }; let (a, y, t) = (al(0.0), al(0.5), al(1.0));
        let ac = |z: &Poz, k: usize| { let q = a.q[k].ters() * z.q[k]; 2.0 * v3(q.x, q.y, q.z).boy().min(1.0).asin() }; let pay: Vec<f32> = [SPINE05, SPINE04, SPINE03, SPINE02, SPINE01].iter().map(|k| ac(&y, *k) / ac(&t, *k)).collect(); let kal = [(t.p[CLAVICLE_L] - a.p[CLAVICLE_L]).boy(), (t.p[UPPERARM01_L] - a.p[UPPERARM01_L]).boy()]; let ayak = (t.p[FOOT_L] - a.p[FOOT_L]).boy().max((t.p[FOOT_R] - a.p[FOOT_R]).boy()); let ara = (y.p[UPPERARM01_L] - a.p[UPPERARM01_L]).boy() / kal[1];
        println!("soluk: yarıda omur payları {pay:.2?}, köprücük {:.1} mm, omuz {:.1} mm (yarı solukta %{:.0}), ayak {:.3} mm", kal[0] * 1e3, kal[1] * 1e3, ara * 100.0, ayak * 1e3);
        assert!(pay.windows(2).all(|w| w[0] > w[1]) && kal[1] > 0.0015 && kal[1] < 0.02 && ara < 0.5 && ayak < 1e-4);
    }
    /// Dipçik omuz cebinde: hazırda, nişanda, çömelikte, eğilmede, yukarı ve aşağı bakışta dipçik tabanı, köprücükle birlikte oynayan göğüs-omuz çukurundan ölçülür. Ayakta düz nişanda en çok 45 mm (kumaş, yelek ve dolgu payı), en zor duruşta 70 mm.
    #[test] fn dipcik_omuzda() {
        let kv = Kavramalar::kur(); let mut z = Poz::BOS; let mut en = [0f32; 2]; let mut dik = 9f32;
        for nis in [0.0, 1.0] { for comel in [0.0, 1.0] { for egil in [-1.0, 0.0, 1.0] { for pitch in [-0.5, 0.0, 0.5] { let d = Durum { nisan: nis, comel, egil, pitch, ..Durum::default() }; let mut s = Beden::default(); for _ in 0..60 { ilerlet(&d, &mut s, &duz, 1.0 / 60.0, 0.0); } poz(&d, &s, &kv, &[0.0; 12], 0.0, 6.0, &mut z);
let cl = CLAVICLE_R; let c = z.p[cl] + z.q[cl].dn(CEP_YER - b(cl)); let f = z.q[SILAH].ters().dn(c - z.p[SILAH]) - v3(0.0, 0.0, -0.258); let f = v3(f.x, f.y - f.y.clamp(-0.034, 0.064), f.z) * 1e3;  let e = &mut en[nis as usize]; *e = e.max(f.boy() * 1e-3); if nis > 0.5 && comel + egil.abs() + pitch.abs() == 0.0 { dik = f.boy() * 1e-3; } } } } }
        println!("dipçik ile omuz cebi arası en çok: hazırda {:.0} mm, nişanda {:.0} mm (düz duruşta {:.0} mm)", en[0] * 1e3, en[1] * 1e3, dik * 1e3); assert!(en[0] < 0.05 && en[1] < 0.045 && dik < 0.028);
    }
}
