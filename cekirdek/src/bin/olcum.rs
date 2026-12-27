//! Hız ölçümü: cargo run --release --bin olcum
use cekirdek::{anatomical_ik_physics::*, biological_nervous_system::*, mat::*, netcode_sync::*, wasm_ecs_core::EN};
use std::time::Instant;
fn main() {
    let kv = Kavramalar::kur(); let mut b: Box<Biyo> = unsafe { Box::new(core::mem::zeroed()) }; for i in 0..EN { b.kur(i, i as u32 + 1); }
    let mut s = vec![Beden::default(); EN]; let mut d: Vec<Durum> = (0..EN).map(|i| Durum { hiz: v3(0.0, 0.0, 1.0 + (i % 5) as f32), nisan: (i % 2) as f32, ..Durum::default() }).collect(); let mut z = Poz::BOS;
    let (mut tb, mut tp, mut x) = (0.0, 0.0, 0.0); let n = 300; for _ in 0..n { let t = Instant::now(); for i in (0..EN).step_by(4) { b.ilerlet4(i, 1.0 / 120.0); } tb += t.elapsed().as_secs_f64(); let t = Instant::now(); for i in 0..EN { d[i].yer = d[i].yer + d[i].hiz * (1.0 / 120.0); if d[i].yer.z > 15.0 { d[i].yer.z = -15.0; } ilerlet(&d[i], &mut s[i], &zemin, 1.0 / 120.0, 0.3); poz(&d[i], &s[i], &kv, &b.titreme(i), b.soluk[i], 9.0, &mut z); x += z.p[9].y; } tp += t.elapsed().as_secs_f64(); }
    println!("tek çekirdek, {EN} kişi: sinir sistemi {:.3} ms, tüm beden {:.3} ms ({:.2} µs/kişi) [{x:.0}]", tb / n as f64 * 1e3, tp / n as f64 * 1e3, tp / n as f64 / EN as f64 * 1e6);
    for (odalar, kisi) in [(100usize, 10usize), (200, 10), (400, 10), (125, 32)] {
        let mut o: Vec<Oda> = (0..odalar).map(|_| Oda::yeni()).collect(); for o in o.iter_mut() { for _ in 0..kisi { o.gir(true); } } let mut p = vec![0u8; DATAGRAM]; let (mut top, mut enb, mut bayt, mut atis) = (0.0f64, 0.0f64, 0usize, 0u32); for _ in 0..128 { for o in o.iter_mut() { o.ilerle(&kv, |_, _| {}); } } let ad = 256; for _ in 0..ad { let t = Instant::now(); for o in o.iter_mut() { let a: u32 = o.k.iter().map(|k| k.o.ates as u32).sum(); o.ilerle(&kv, |_, _| {}); atis += o.k.iter().map(|k| k.o.ates as u32).sum::<u32>() - a.min(o.k.iter().map(|k| k.o.ates as u32).sum()); if o.tik % YAYIN == 0 { for i in 0..kisi { bayt += o.paket(i, &mut p); } } } let e = t.elapsed().as_secs_f64(); top += e; enb = enb.max(e); }
        let ort = top / ad as f64 * 1e3; println!("tek çekirdek sunucu: {odalar} oda × {kisi} = {} oyuncu, 128 adım/s: ortalama {ort:.2} ms, en kötü {:.2} ms (bütçe {:.2}); çekirdek %{:.0} dolu; giden {:.0} Mbit/s, oyuncu başı {:.0} kbit/s; {atis} atış", odalar * kisi, enb * 1e3, DT * 1e3, ort / (DT as f64 * 1e3) * 100.0, bayt as f64 * 8.0 / (ad as f64 * DT as f64) / 1e6, bayt as f64 * 8.0 / (ad as f64 * DT as f64) / 1e3 / (odalar * kisi) as f64);
    }
}
