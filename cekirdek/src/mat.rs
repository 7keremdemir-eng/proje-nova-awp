//! Vektör, dördey, ikili dördey ve 4'lü SIMD. Sinüs/kosinüs burada: libm her platformda farklı yuvarlar, bu yuvarlamaz.
use core::ops::{Add, Mul, Neg, Sub};
pub const PI: f32 = core::f32::consts::PI;
pub const TAU: f32 = 2.0 * PI;

/// Sinüs ve kosinüs birlikte. En büyük hata 2e-6 (tests::sincos).
#[inline(always)]
pub fn sc(x: f32) -> (f32, f32) {
    let k = (x * (2.0 / PI)).round();
    let r = (x - k * 1.570_796_4) + k * 4.371_139e-8;
    let r2 = r * r;
    let s = r * (1.0 + r2 * (-0.166_666_55 + r2 * (0.008_332_161 - r2 * 0.000_195_152_96)));
    let c = 1.0 + r2 * (-0.5 + r2 * (0.041_666_646 + r2 * (-0.001_388_731_6 + r2 * 2.443_315_7e-5)));
    match (k as i32) & 3 { 0 => (s, c), 1 => (c, -s), 2 => (-s, -c), _ => (-c, s) }
}
#[inline(always)] pub fn sin(x: f32) -> f32 { sc(x).0 }
#[inline(always)] pub fn cos(x: f32) -> f32 { sc(x).1 }
/// Arkkosinüs (hata < 7e-5 rad), eklem açıları için yeter.
#[inline(always)]
pub fn acos(x: f32) -> f32 {
    let a = x.abs().min(1.0);
    let r = (1.0 - a).sqrt() * (1.570_728_8 + a * (-0.212_114_4 + a * (0.074_261 - a * 0.018_729_3)));
    if x < 0.0 { PI - r } else { r }
}
#[inline(always)]
pub fn atan2(y: f32, x: f32) -> f32 {
    let (ax, ay) = (x.abs(), y.abs());
    let (mn, mx) = if ax < ay { (ax, ay) } else { (ay, ax) };
    if mx < 1e-20 { return 0.0; }
    let a = mn / mx; let s = a * a;
    let mut r = ((-0.046_496_475 * s + 0.159_314_22) * s - 0.327_622_76) * s * a + a;
    if ay > ax { r = PI * 0.5 - r; }
    if x < 0.0 { r = PI - r; }
    if y < 0.0 { -r } else { r }
}
#[inline(always)] pub fn kis(x: f32) -> f32 { x.clamp(0.0, 1.0) }
#[inline(always)] pub fn kar(a: f32, b: f32, t: f32) -> f32 { a + (b - a) * t }
#[inline(always)] pub fn yum(a: f32, b: f32, x: f32) -> f32 { let t = kis((x - a) / (b - a)); t * t * (3.0 - 2.0 * t) }
/// Açıyı -π..π aralığına indirir.
#[inline(always)] pub fn aci(x: f32) -> f32 { x - TAU * (x / TAU).round() }
/// Kare hızından bağımsız yaklaşma katsayısı: 1 - e^(-dt/tau).
#[inline(always)] pub fn yak(dt: f32, tau: f32) -> f32 { let z = dt / tau; 1.0 - 1.0 / (1.0 + z * (1.0 + z * (0.5 + z * (0.166_666_67 + z * 0.041_666_668)))) }
/// Parçalı doğrusal tablo.
pub fn tablo(t: &[(f32, f32)], x: f32) -> f32 {
    if x <= t[0].0 { return t[0].1; }
    for w in t.windows(2) { if x <= w[1].0 { return kar(w[0].1, w[1].1, (x - w[0].0) / (w[1].0 - w[0].0)); } }
    t[t.len() - 1].1
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[repr(C)]
pub struct V3 { pub x: f32, pub y: f32, pub z: f32 }
#[inline(always)] pub const fn v3(x: f32, y: f32, z: f32) -> V3 { V3 { x, y, z } }
impl Add for V3 { type Output = V3; #[inline(always)] fn add(self, b: V3) -> V3 { v3(self.x + b.x, self.y + b.y, self.z + b.z) } }
impl Sub for V3 { type Output = V3; #[inline(always)] fn sub(self, b: V3) -> V3 { v3(self.x - b.x, self.y - b.y, self.z - b.z) } }
impl Neg for V3 { type Output = V3; #[inline(always)] fn neg(self) -> V3 { v3(-self.x, -self.y, -self.z) } }
impl Mul<f32> for V3 { type Output = V3; #[inline(always)] fn mul(self, k: f32) -> V3 { v3(self.x * k, self.y * k, self.z * k) } }
impl V3 {
    pub const SIFIR: V3 = v3(0.0, 0.0, 0.0);
    pub const Y: V3 = v3(0.0, 1.0, 0.0); pub const X: V3 = v3(1.0, 0.0, 0.0); pub const Z: V3 = v3(0.0, 0.0, 1.0);
    #[inline(always)] pub const fn d(a: [f32; 3]) -> V3 { v3(a[0], a[1], a[2]) }
    #[inline(always)] pub fn ic(self, b: V3) -> f32 { self.x * b.x + self.y * b.y + self.z * b.z }
    #[inline(always)] pub fn cap(self, b: V3) -> V3 { v3(self.y * b.z - self.z * b.y, self.z * b.x - self.x * b.z, self.x * b.y - self.y * b.x) }
    #[inline(always)] pub fn boy(self) -> f32 { self.ic(self).sqrt() }
    #[inline(always)] pub fn birim(self) -> V3 { let l = self.boy(); if l > 1e-9 { self * (1.0 / l) } else { V3::Y } }
    #[inline(always)] pub fn kar(self, b: V3, t: f32) -> V3 { self + (b - self) * t }
    /// a doğrultusuna dik bileşen
    #[inline(always)] pub fn dik(self, a: V3) -> V3 { self - a * self.ic(a) }
    #[inline(always)] pub fn yatay(self) -> V3 { v3(self.x, 0.0, self.z) }
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
pub struct Q { pub x: f32, pub y: f32, pub z: f32, pub w: f32 }
impl Default for Q { fn default() -> Q { Q::BIR } }
impl Mul for Q {
    type Output = Q;
    #[inline(always)]
    fn mul(self, b: Q) -> Q {
        Q { x: self.w * b.x + self.x * b.w + self.y * b.z - self.z * b.y, y: self.w * b.y - self.x * b.z + self.y * b.w + self.z * b.x,
            z: self.w * b.z + self.x * b.y - self.y * b.x + self.z * b.w, w: self.w * b.w - self.x * b.x - self.y * b.y - self.z * b.z }
    }
}
impl Q {
    pub const BIR: Q = Q { x: 0.0, y: 0.0, z: 0.0, w: 1.0 };
    #[inline(always)] pub fn eks(a: V3, t: f32) -> Q { let (s, c) = sc(t * 0.5); Q { x: a.x * s, y: a.y * s, z: a.z * s, w: c } }
    #[inline(always)] pub fn x(t: f32) -> Q { let (s, c) = sc(t * 0.5); Q { x: s, y: 0.0, z: 0.0, w: c } }
    #[inline(always)] pub fn y(t: f32) -> Q { let (s, c) = sc(t * 0.5); Q { x: 0.0, y: s, z: 0.0, w: c } }
    #[inline(always)] pub fn z(t: f32) -> Q { let (s, c) = sc(t * 0.5); Q { x: 0.0, y: 0.0, z: s, w: c } }
    #[inline(always)] pub fn ters(self) -> Q { Q { x: -self.x, y: -self.y, z: -self.z, w: self.w } }
    #[inline(always)] pub fn dn(self, v: V3) -> V3 { let u = v3(self.x, self.y, self.z); let t = u.cap(v) * 2.0; v + t * self.w + u.cap(t) }
    #[inline(always)] pub fn birim(self) -> Q { let k = 1.0 / (self.x * self.x + self.y * self.y + self.z * self.z + self.w * self.w).sqrt(); Q { x: self.x * k, y: self.y * k, z: self.z * k, w: self.w * k } }
    /// Kısa yoldan normalleştirilmiş doğrusal karışım (slerp'e yakın, üç kat ucuz).
    #[inline(always)]
    pub fn kar(self, b: Q, t: f32) -> Q {
        let d = self.x * b.x + self.y * b.y + self.z * b.z + self.w * b.w; let k = if d < 0.0 { -t } else { t }; let a = 1.0 - t;
        Q { x: self.x * a + b.x * k, y: self.y * a + b.y * k, z: self.z * a + b.z * k, w: self.w * a + b.w * k }.birim()
    }
    /// Dik eksen takımından (sütunlar) dördey.
    pub fn taban(x: V3, y: V3, z: V3) -> Q {
        let t = x.x + y.y + z.z;
        if t > 0.0 { let s = (t + 1.0).sqrt() * 2.0; Q { w: 0.25 * s, x: (y.z - z.y) / s, y: (z.x - x.z) / s, z: (x.y - y.x) / s } }
        else if x.x > y.y && x.x > z.z { let s = (1.0 + x.x - y.y - z.z).sqrt() * 2.0; Q { w: (y.z - z.y) / s, x: 0.25 * s, y: (y.x + x.y) / s, z: (z.x + x.z) / s } }
        else if y.y > z.z { let s = (1.0 + y.y - x.x - z.z).sqrt() * 2.0; Q { w: (z.x - x.z) / s, x: (y.x + x.y) / s, y: 0.25 * s, z: (z.y + y.z) / s } }
        else { let s = (1.0 + z.z - x.x - y.y).sqrt() * 2.0; Q { w: (x.y - y.x) / s, x: (z.x + x.z) / s, y: (z.y + y.z) / s, z: 0.25 * s } }
    }
    /// (d0, k0) yön çiftini (d1, k1) çiftine taşıyan dönme: d doğrultu, k yan işaret (dirsek/diz tarafı).
    #[inline(always)]
    pub fn yonel(d0: V3, k0: V3, d1: V3, k1: V3) -> Q {
        let a = |d: V3, k: V3| { let k = k.dik(d).birim(); Q::taban(d, k, d.cap(k)) };
        a(d1, k1) * a(d0, k0).ters()
    }
    /// a ekseni çevresindeki burulma bileşeni (salınım-burulma ayrışımı).
    #[inline(always)]
    pub fn burulma(self, a: V3) -> Q { let p = a.x * self.x + a.y * self.y + a.z * self.z; let l = (p * p + self.w * self.w).sqrt(); if l < 1e-6 { Q::BIR } else { let k = 1.0 / l; Q { x: a.x * p * k, y: a.y * p * k, z: a.z * p * k, w: self.w * k } } }
    #[inline(always)] pub fn yaw_pitch(yaw: f32, pitch: f32) -> Q { Q::y(yaw) * Q::x(-pitch) }
}
/// İkili dördey: gerçek kısım dönme, ikili kısım 0.5 * t * q. GPU'ya bu düzenle gider (32 bayt).
#[derive(Clone, Copy)]
#[repr(C, align(16))]
pub struct Dq { pub r: Q, pub d: Q }
impl Dq {
    /// Bütün dönüşümü dünyada t kadar öteler (dönme aynı kalır).
    #[inline(always)] pub fn otele(&mut self, t: V3) { let (r, h) = (self.r, t * 0.5); self.d.x += r.w * h.x + h.y * r.z - h.z * r.y; self.d.y += r.w * h.y + h.z * r.x - h.x * r.z; self.d.z += r.w * h.z + h.x * r.y - h.y * r.x; self.d.w -= h.x * r.x + h.y * r.y + h.z * r.z; }
    pub const BIR: Dq = Dq { r: Q::BIR, d: Q { x: 0.0, y: 0.0, z: 0.0, w: 0.0 } };
    /// Dinlenme konumu b olan kemik, dünyada p konumunda ve q dönmesinde.
    #[inline(always)]
    pub fn yap(q: Q, p: V3, b: V3) -> Dq { let t = p - q.dn(b); let e = Q { x: t.x * 0.5, y: t.y * 0.5, z: t.z * 0.5, w: 0.0 } * q; Dq { r: q, d: e } }
    #[inline(always)] pub fn nokta(self, v: V3) -> V3 { let t = self.d * self.r.ters(); self.r.dn(v) + v3(t.x, t.y, t.z) * 2.0 }
}

/// Dört şeritli SIMD. WASM'da v128; sunucuda dizi (LLVM kendisi SSE'ye çevirir). FMA yok: iki taraf aynı sonucu verir.
#[derive(Clone, Copy)]
#[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
pub struct F4(core::arch::wasm32::v128);
#[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
mod serit {
    use super::*; use core::arch::wasm32::*;
    impl Add for F4 { type Output = F4; #[inline(always)] fn add(self, b: F4) -> F4 { F4(f32x4_add(self.0, b.0)) } }
    impl Sub for F4 { type Output = F4; #[inline(always)] fn sub(self, b: F4) -> F4 { F4(f32x4_sub(self.0, b.0)) } }
    impl Mul for F4 { type Output = F4; #[inline(always)] fn mul(self, b: F4) -> F4 { F4(f32x4_mul(self.0, b.0)) } }
    impl F4 {
        #[inline(always)] pub fn hep(x: f32) -> F4 { F4(f32x4_splat(x)) }
        /// # Safety
        /// p, 16 bayta hizalı dört f32 göstermeli.
        #[inline(always)] pub unsafe fn oku(p: *const f32) -> F4 { unsafe { F4(v128_load(p as *const v128)) } }
        /// # Safety
        /// p, 16 bayta hizalı dört yazılabilir f32 göstermeli.
        #[inline(always)] pub unsafe fn yaz(self, p: *mut f32) { unsafe { v128_store(p as *mut v128, self.0) } }
        #[inline(always)] pub fn dizi(self) -> [f32; 4] { [f32x4_extract_lane::<0>(self.0), f32x4_extract_lane::<1>(self.0), f32x4_extract_lane::<2>(self.0), f32x4_extract_lane::<3>(self.0)] }
        #[inline(always)] pub fn den(a: [f32; 4]) -> F4 { F4(f32x4(a[0], a[1], a[2], a[3])) }
        #[inline(always)] pub fn bol(self, b: F4) -> F4 { F4(f32x4_div(self.0, b.0)) }
        #[inline(always)] pub fn enk(self, b: F4) -> F4 { F4(f32x4_pmin(self.0, b.0)) }
        #[inline(always)] pub fn enb(self, b: F4) -> F4 { F4(f32x4_pmax(self.0, b.0)) }
        #[inline(always)] pub fn taban(self) -> F4 { F4(f32x4_floor(self.0)) }
        /// a > b ise x, değilse y
        #[inline(always)] pub fn sec(a: F4, b: F4, x: F4, y: F4) -> F4 { F4(v128_bitselect(x.0, y.0, f32x4_gt(a.0, b.0))) }
    }
}
#[cfg(not(all(target_arch = "wasm32", target_feature = "simd128")))]
#[derive(Clone, Copy)]
#[repr(align(16))]
pub struct F4([f32; 4]);
#[cfg(not(all(target_arch = "wasm32", target_feature = "simd128")))]
mod serit {
    use super::*;
    macro_rules! m { ($a:expr, $b:expr, $f:expr) => { F4([$f($a.0[0], $b.0[0]), $f($a.0[1], $b.0[1]), $f($a.0[2], $b.0[2]), $f($a.0[3], $b.0[3])]) } }
    impl Add for F4 { type Output = F4; #[inline(always)] fn add(self, b: F4) -> F4 { m!(self, b, |a, b| a + b) } }
    impl Sub for F4 { type Output = F4; #[inline(always)] fn sub(self, b: F4) -> F4 { m!(self, b, |a, b| a - b) } }
    impl Mul for F4 { type Output = F4; #[inline(always)] fn mul(self, b: F4) -> F4 { m!(self, b, |a, b| a * b) } }
    impl F4 {
        #[inline(always)] pub fn hep(x: f32) -> F4 { F4([x; 4]) }
        /// # Safety
        /// p dört f32 göstermeli.
        #[inline(always)] pub unsafe fn oku(p: *const f32) -> F4 { unsafe { F4([*p, *p.add(1), *p.add(2), *p.add(3)]) } }
        /// # Safety
        /// p dört yazılabilir f32 göstermeli.
        #[inline(always)] pub unsafe fn yaz(self, p: *mut f32) { for i in 0..4 { unsafe { *p.add(i) = self.0[i] } } }
        #[inline(always)] pub fn dizi(self) -> [f32; 4] { self.0 }
        #[inline(always)] pub fn den(a: [f32; 4]) -> F4 { F4(a) }
        #[inline(always)] pub fn bol(self, b: F4) -> F4 { m!(self, b, |a, b| a / b) }
        #[inline(always)] pub fn enk(self, b: F4) -> F4 { m!(self, b, |a: f32, b: f32| if b < a { b } else { a }) }
        #[inline(always)] pub fn enb(self, b: F4) -> F4 { m!(self, b, |a: f32, b: f32| if a < b { b } else { a }) }
        #[inline(always)] pub fn taban(self) -> F4 { F4([self.0[0].floor(), self.0[1].floor(), self.0[2].floor(), self.0[3].floor()]) }
        #[inline(always)] pub fn sec(a: F4, b: F4, x: F4, y: F4) -> F4 { let mut r = [0.0; 4]; for i in 0..4 { r[i] = if a.0[i] > b.0[i] { x.0[i] } else { y.0[i] } } F4(r) }
    }
}
impl F4 {
    #[inline(always)] pub fn kis(self, a: f32, b: f32) -> F4 { self.enb(F4::hep(a)).enk(F4::hep(b)) }
    /// 1 - e^(-dt/tau), dörtlü.
    #[inline(always)]
    pub fn yak(dt: F4, tau: F4) -> F4 { let z = dt.bol(tau); let b = F4::hep(1.0); b - b.bol(b + z * (b + z * (F4::hep(0.5) + z * (F4::hep(0.166_666_67) + z * F4::hep(0.041_666_668))))) }
    /// Tur cinsinden sinüs: sin(2πt). Hata < 1.1e-3 (tests::sin4); titreme sentezi için yeter.
    #[inline(always)]
    pub fn sint(self) -> F4 { let f = self - (self + F4::hep(0.5)).taban(); let m = F4::sec(f, F4::hep(0.0), f, F4::hep(0.0) - f); let y = f * (F4::hep(8.0) - F4::hep(16.0) * m); let ym = F4::sec(y, F4::hep(0.0), y, F4::hep(0.0) - y); y * (F4::hep(0.775) + F4::hep(0.225) * ym) }
}
/// Tohumlu, durumlu küçük üreteç (xorshift). Girdi aynıysa çıktı aynı.
#[inline(always)] pub fn zar(s: &mut u32) -> f32 { let mut x = *s | 1; x ^= x << 13; x ^= x >> 17; x ^= x << 5; *s = x; (x >> 8) as f32 * (1.0 / 16_777_216.0) }

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn sincos() { let mut e = 0f64; for i in -200_000..200_000 { let x = i as f32 * 1e-4; let (s, c) = sc(x); e = e.max((s as f64 - (x as f64).sin()).abs()).max((c as f64 - (x as f64).cos()).abs()); } println!("sin/cos hata {e:.2e}"); assert!(e < 4e-6); }
    #[test] fn sin4() { let mut e = 0f64; for i in -4000..4000 { let x = i as f32 * 1e-3; let r = F4::hep(x).sint().dizi()[2]; e = e.max((r as f64 - (x as f64 * std::f64::consts::TAU).sin()).abs()); } println!("sint hata {e:.2e}"); assert!(e < 1.5e-3); }
    #[test] fn ters_trig() { for i in -1000..=1000 { let x = i as f32 / 1000.0; assert!((acos(x) - x.acos()).abs() < 1e-4); for j in -20..20 { let y = j as f32 / 7.0; assert!((atan2(y, x) - y.atan2(x)).abs() < 6e-4 || (x < 0.0 && y == 0.0), "{y} {x} {} {}", atan2(y, x), y.atan2(x)); } } }
    #[test] fn dq() { let q = Q::eks(v3(1.0, 2.0, -0.5).birim(), 1.1); let (p, b, v) = (v3(3.0, 1.0, -2.0), v3(0.2, 1.4, 0.1), v3(0.3, 1.2, 0.2)); let a = Dq::yap(q, p, b).nokta(v); let c = p + q.dn(v - b); assert!((a - c).boy() < 1e-5); let mut e = Dq::yap(q, p, b); let t = v3(-0.4, 0.2, 1.3); e.otele(t); assert!((e.nokta(v) - c - t).boy() < 1e-5); }
}
