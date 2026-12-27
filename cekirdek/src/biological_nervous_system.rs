//! Otonom sinir sistemi. Dört kişi aynı anda (SIMD) çözülür.
//! Yöntem: her değişken x' = (hedef - x) / tau biçiminde; adım başına kesin çözüm (üstel integratör) uygulanır.
//! Bu yüzden 30 FPS ile 240 FPS aynı nabzı verir ve büyük dt'de patlamaz (tests::kare_hizindan_bagimsiz).
use crate::mat::*;
use crate::wasm_ecs_core::EN;

/// Yapı-dizileri: 64 bayt (önbellek satırı) hizalı. Girdi alanlarını oyun yazar, kalanını bu modül.
#[repr(C, align(64))]
pub struct Biyo {
    // girdi
    pub efor: [f32; EN],     // iş yükü, en yüksek oksijen kullanımına oran (0..1.3)
    pub tehdit: [f32; EN],   // 0..1
    pub kanama: [f32; EN],   // litre/saniye
    pub isik: [f32; EN],     // gözün baktığı yerin parlaklığı, cd/m²
    // durum
    pub nabiz: [f32; EN],    // atım/dk, 55..205 (ölürken 0)
    pub adrenalin: [f32; EN],// hızlı (beyin) bileşen 0..1
    pub plazma: [f32; EN],   // kandaki adrenalin 0..1, dakikalarla söner
    pub spo2: [f32; EN],     // 0..1
    pub laktat: [f32; EN],   // mmol/L
    pub vo2: [f32; EN],      // oksijen kullanımı 0..1
    pub kan: [f32; EN],      // litre
    pub sol_faz: [f32; EN],  // 0..1; 0..0.42 soluk alma
    pub sol_hiz: [f32; EN],  // soluk/dk
    pub sol_hacim: [f32; EN],// litre
    pub kalp_faz: [f32; EN], // 0..1
    pub bebek: [f32; EN],    // göz bebeği çapı, mm
    pub ter: [f32; EN],      // 0..1
    pub kizar: [f32; EN],    // 0..1
    pub solgun: [f32; EN],   // 0..1
    pub titre: [f32; EN],    // el titremesi genliği, radyan (etkin değer)
    pub soluk: [f32; EN],    // göğüs açılması -0.2..1
    pub kirp: [[f32; EN]; 2],// göz kapağı kapanması
    pub zaman: [f32; EN],    // titreme fazı için kişisel saat (saniye, 512'de sarar)
}
pub const DINLENME: f32 = 62.0;
/// Fizyolojik titremenin dört baskın frekansı, Hz.
pub const TITREME_HZ: [f32; 4] = [8.13, 9.37, 10.61, 11.87];

impl Biyo {
    pub fn kur(&mut self, i: usize, tohum: u32) {
        let mut s = tohum.wrapping_mul(2_654_435_761) | 1; for _ in 0..3 { zar(&mut s); }
        self.efor[i] = 0.05; self.tehdit[i] = 0.0; self.kanama[i] = 0.0; self.isik[i] = 120.0; self.nabiz[i] = DINLENME + zar(&mut s) * 8.0; self.adrenalin[i] = 0.0; self.plazma[i] = 0.0; self.spo2[i] = 0.98; self.laktat[i] = 1.0; self.vo2[i] = 0.05; self.kan[i] = 5.0;
        self.sol_faz[i] = zar(&mut s); self.sol_hiz[i] = 13.0; self.sol_hacim[i] = 0.5; self.kalp_faz[i] = zar(&mut s); self.bebek[i] = 3.5; self.ter[i] = 0.0; self.kizar[i] = 0.0; self.solgun[i] = 0.0; self.titre[i] = 0.0006; self.soluk[i] = 0.0; self.zaman[i] = zar(&mut s) * 100.0;
    }
    /// i..i+4 arasındaki kişileri dt saniye ilerletir. i, 4'ün katı olmalı.
    pub fn ilerlet4(&mut self, i: usize, dt: f32) {
        debug_assert!(i % 4 == 0 && i + 4 <= EN);
        let h = F4::hep; let sfr = h(0.0); let bir = h(1.0); let d = h(dt);
        macro_rules! o { ($a:ident) => { unsafe { F4::oku(self.$a.as_ptr().add(i)) } } }
        macro_rules! y { ($a:ident, $v:expr) => { unsafe { ($v).yaz(self.$a.as_mut_ptr().add(i)) } } }
        let efor = o!(efor).kis(0.0, 1.3); let tehdit = o!(tehdit).kis(0.0, 1.0); let kan = (o!(kan) - o!(kanama) * d).kis(0.0, 5.0); y!(kan, kan);
        let kayip = (bir - kan * h(0.2)).kis(0.0, 1.0);
        // oksijen kullanımı: yaklaşık 30 s zaman sabiti (VO2 kinetiği ikinci evre)
        let v0 = o!(vo2); let vo2 = v0 + (efor.enk(bir) - v0) * F4::yak(d, h(30.0)); y!(vo2, vo2);
        // adrenalin: beyin bileşeni 0.6 s'de yükselir 12 s'de iner; kandaki 20 s / 215 s (yarı ömür ~2.5 dk)
        let a0 = o!(adrenalin); let a = a0 + (tehdit - a0) * F4::yak(d, F4::sec(tehdit, a0, h(0.6), h(12.0))); y!(adrenalin, a);
        let p0 = o!(plazma); let pl = p0 + (a - p0) * F4::yak(d, F4::sec(a, p0, h(20.0), h(215.0))); y!(plazma, pl);
        let uyari = (a * h(0.7) + pl * h(0.5)).kis(0.0, 1.0);
        // laktat: eşik üstü yük üretir, ~18 dk yarı ömürle temizlenir
        let l0 = o!(laktat); let lak = (l0 + (efor - h(0.6)).enb(sfr) * h(0.12) * d + (bir - l0) * F4::yak(d, h(1558.0))).kis(0.5, 22.0); y!(laktat, lak);
        let yorgun = ((lak - bir) * h(0.09)).kis(0.0, 1.0);
        // nabız: iş yükü + sinirsel uyarı + kan kaybı telafisi; %45'ten çok kan kaybında dolaşım çöker
        let hedef = (h(DINLENME) + vo2 * h(122.0) + uyari * h(58.0) * (bir - vo2 * h(0.55)) + (kayip - h(0.08)).enb(sfr) * h(190.0) + yorgun * h(6.0)).kis(55.0, 205.0);
        let hedef = F4::sec(kayip, h(0.45), sfr, hedef); let n0 = o!(nabiz); let nab = n0 + (hedef - n0) * F4::yak(d, F4::sec(hedef, n0, h(5.0), h(32.0))); y!(nabiz, nab);
        let kf = o!(kalp_faz) + nab * h(1.0 / 60.0) * d; y!(kalp_faz, kf - kf.taban());
        // kan oksijeni: yalnız en ağır eforda ve ağır kan kaybında düşer
        let sh = h(0.98) - (vo2 - h(0.7)).enb(sfr) * h(0.17) - (kayip - h(0.25)).enb(sfr) * h(0.5); let s0 = o!(spo2); y!(spo2, (s0 + (sh - s0) * F4::yak(d, h(12.0))).kis(0.5, 1.0));
        // soluk: hız, derinlik ve dalga biçimi (alma kısa, verme uzun)
        let rh = (h(13.0) + vo2 * h(30.0) + uyari * h(9.0) + yorgun * h(8.0)).kis(8.0, 60.0); let r0 = o!(sol_hiz); let r = r0 + (rh - r0) * F4::yak(d, h(4.0)); y!(sol_hiz, r);
        let vh = h(0.5) + vo2 * h(1.9); let hv = o!(sol_hacim); let hc = hv + (vh - hv) * F4::yak(d, h(6.0)); y!(sol_hacim, hc);
        let f = o!(sol_faz) + r * h(1.0 / 60.0) * d; let f = f - f.taban(); y!(sol_faz, f);
        let al = f.bol(h(0.42)).kis(0.0, 1.0); let ver = ((f - h(0.42)).bol(h(0.50))).kis(0.0, 1.0); let y3 = |x: F4| x * x * (h(3.0) - h(2.0) * x); y!(soluk, F4::sec(h(0.42), f, y3(al), bir - y3(ver)) * (h(0.22) + hc * h(0.32)));
        // göz bebeği: Moon-Spencer ışık eğrisi + uyarı; daralma hızlı, açılma yavaş
        let li = o!(isik).dizi().map(|x| { let l = (x.max(1e-4) / 3.183).log10() * 0.4; let e = (2.0 * l).exp(); 4.9 - 3.0 * (e - 1.0) / (e + 1.0) }); let bh = (F4::den(li) + uyari * h(1.1)).kis(1.8, 8.0); let b0 = o!(bebek); y!(bebek, b0 + (bh - b0) * F4::yak(d, F4::sec(b0, bh, h(0.25), h(0.9))));
        // deri: ısınınca kızarır, korku ve kan kaybında solar, ter gecikmeli gelir
        let kh = (vo2 * h(0.95) - uyari * h(0.15) - kayip * h(1.5)).kis(0.0, 1.0); let k0 = o!(kizar); y!(kizar, k0 + (kh - k0) * F4::yak(d, h(25.0)));
        let gh = (uyari * h(0.32) * (bir - vo2) + kayip * h(2.2)).kis(0.0, 1.0); let g0 = o!(solgun); y!(solgun, g0 + (gh - g0) * F4::yak(d, h(5.0)));
        let th = (vo2 * h(1.05) + uyari * h(0.28) - h(0.12)).kis(0.0, 1.0); let t0 = o!(ter); y!(ter, t0 + (th - t0) * F4::yak(d, F4::sec(th, t0, h(70.0), h(300.0))));
        y!(titre, h(0.00055) * (bir + uyari * h(3.2) + yorgun * h(2.4) + kayip * h(3.0)));
        let z = o!(zaman) + d; y!(zaman, F4::sec(z, h(512.0), z - h(512.0), z));
    }
    /// 8-12 Hz titreme: 12 kanal (iki elin 3 ekseni + parmaklar), dört harmoniğin toplamı. Etkin değeri self.titre.
    #[inline]
    pub fn titreme(&self, i: usize) -> [f32; 12] {
        let t = self.zaman[i]; let a = F4::hep(self.titre[i] * 0.5); let mut o = [0.0; 12]; let k = i as f32 * 0.618_034;
        for g in 0..3 {
            let mut s = F4::hep(0.0); let c = g as f32 * 4.0;
            for (j, hz) in TITREME_HZ.iter().enumerate() { let j = j as f32; let tur = t * hz; let tur = tur - tur.floor(); let f = |q: f32| tur + ((c + q) * 0.381_966 + j * 0.754_878 + k * (j + 1.0)); let g4 = F4::den([1.0 - 0.1 * j, 0.9 + 0.05 * j, 0.8 + 0.1 * j, 1.1 - 0.12 * j]); s = s + F4::den([f(0.0), f(1.0), f(2.0), f(3.0)]).sint() * g4; }
            o[g * 4..g * 4 + 4].copy_from_slice(&(s * a).dizi());
        }
        o
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn yeni() -> Box<Biyo> { let mut b: Box<Biyo> = unsafe { Box::new(core::mem::zeroed()) }; for i in 0..EN { b.kur(i, i as u32 + 1); } b }
    fn kos(b: &mut Biyo, sn: f32, hz: f32) { for _ in 0..(sn * hz) as usize { b.ilerlet4(0, 1.0 / hz); } }
    #[test] fn dinlenme_kosu_toparlanma() {
        let mut b = yeni(); kos(&mut b, 120.0, 60.0); println!("dinlenme nabız {:.0} laktat {:.1} spo2 {:.3} soluk {:.0}", b.nabiz[0], b.laktat[0], b.spo2[0], b.sol_hiz[0]); assert!((55.0..80.0).contains(&b.nabiz[0]) && b.laktat[0] < 1.2);
        b.efor[0] = 1.05; b.tehdit[0] = 0.8; kos(&mut b, 90.0, 60.0); println!("90 s sprint+tehdit nabız {:.0} laktat {:.1} spo2 {:.3} soluk {:.0} bebek {:.1} ter {:.2}", b.nabiz[0], b.laktat[0], b.spo2[0], b.sol_hiz[0], b.bebek[0], b.ter[0]); assert!((170.0..=205.0).contains(&b.nabiz[0]) && b.laktat[0] > 4.0 && b.spo2[0] < 0.96);
        let z = b.nabiz[0]; b.efor[0] = 0.05; b.tehdit[0] = 0.0; kos(&mut b, 60.0, 60.0); println!("1 dk toparlanma: {:.0} -> {:.0}", z, b.nabiz[0]); assert!((12.0..80.0).contains(&(z - b.nabiz[0])));
    }
    #[test] fn kare_hizindan_bagimsiz() { let (mut a, mut b) = (yeni(), yeni()); for x in [&mut a, &mut b] { x.efor[0] = 0.8; x.tehdit[0] = 0.6; } kos(&mut a, 20.0, 30.0); kos(&mut b, 20.0, 240.0); println!("30 FPS {:.2}  240 FPS {:.2}", a.nabiz[0], b.nabiz[0]); assert!((a.nabiz[0] - b.nabiz[0]).abs() < 1.0); }
    #[test] fn kan_kaybi() { let mut b = yeni(); b.kanama[0] = 0.05; kos(&mut b, 30.0, 60.0); assert!(b.nabiz[0] > 95.0 && b.solgun[0] > 0.4, "{} {}", b.nabiz[0], b.solgun[0]); kos(&mut b, 60.0, 60.0); assert!(b.nabiz[0] < 40.0); }
    #[test] fn titreme_bandi() { // 8-12 Hz dışında enerji kalmamalı
        let mut b = yeni(); b.adrenalin[0] = 1.0; b.tehdit[0] = 1.0; let n = 2048; let hz = 256.0; let mut x = vec![0f64; n]; for v in x.iter_mut() { b.ilerlet4(0, 1.0 / hz); *v = b.titreme(0)[0] as f64; } let mut ic = 0.0; let mut top = 0.0; for k in 1..n / 2 { let (mut r, mut m) = (0.0, 0.0); for (j, v) in x.iter().enumerate() { let w = 0.5 - 0.5 * (std::f64::consts::TAU * j as f64 / n as f64).cos(); let a = std::f64::consts::TAU * (k * j) as f64 / n as f64; r += v * w * a.cos(); m += v * w * a.sin(); } let e = r * r + m * m; let f = k as f64 * hz as f64 / n as f64; top += e; if (7.5..12.5).contains(&f) { ic += e; } } let rms = (x.iter().map(|v| v * v).sum::<f64>() / n as f64).sqrt(); println!("titreme: enerjinin %{:.1}'i 8-12 Hz, etkin {:.2} mrad", ic / top * 100.0, rms * 1000.0); assert!(ic / top > 0.98); }
}
