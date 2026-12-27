//! Ekransız oyun sunucusu: WebTransport (QUIC/UDP) + 128 adım/s sunucu yetkili benzetim.
//! cargo run --release --features sunucu --bin sunucu -- --kapi 4433 --oda 8 --bot 4 [--sertifika tam.pem --anahtar ozel.pem] [--koken https://site]
//! Tek benzetim iş parçacığı odaları sırayla ilerletir; ağ okuma/yazma tokio işçilerindedir. Sıcak yolda kilit süresi: odanın kendi adımı.
use cekirdek::{anatomical_ik_physics::Kavramalar, netcode_sync::*};
use std::{collections::HashMap, sync::{Arc, Mutex, atomic::{AtomicU64, AtomicUsize, Ordering::Relaxed}}, time::{Duration, Instant}};
use wtransport::{Connection, Endpoint, Identity, ServerConfig, tls::Sha256DigestFmt};

const SN_PAKET: u32 = 200;                  // bir istemciden saniyede en çok girdi paketi (normali 60-128)
const SESSIZ: Duration = Duration::from_secs(10);
const IP_EN: usize = 16;                    // tek adresten en çok bağlantı
struct Salon { oda: Mutex<OdaDurum> }
struct OdaDurum { o: Box<Oda>, bag: [Option<Connection>; ODA] }
#[derive(Default)] struct Sayac { gelen: AtomicU64, giden: AtomicU64, atilan: AtomicU64, oyuncu: AtomicUsize, enkotu: AtomicU64, toplam: AtomicU64, adim: AtomicU64 }

fn arg(ad: &str) -> Option<String> { let mut a = std::env::args(); while let Some(x) = a.next() { if x == ad { return a.next(); } } None }
fn sayi(ad: &str, y: usize) -> usize { arg(ad).and_then(|x| x.parse().ok()).unwrap_or(y) }

/// Boş koltuk ver; oda bot doluysa bir botu çıkarıp yerini aç.
fn otur(s: &[Salon], hedef: usize, c: &Connection) -> Option<(usize, usize)> {
    for (i, x) in s.iter().enumerate() {
        let mut d = x.oda.lock().unwrap(); let insan = d.bag.iter().flatten().count(); if insan >= hedef { continue; }
        if d.o.k.iter().filter(|k| k.dolu).count() >= hedef { if let Some(b) = d.o.k.iter().position(|k| k.dolu && k.bot) { d.o.cik(b); } }
        if let Some(k) = d.o.gir(false) { d.bag[k] = Some(c.clone()); return Some((i, k)); }
    } None
}
fn kalk(s: &[Salon], oda: usize, k: usize, bot: usize) { let mut d = s[oda].oda.lock().unwrap(); d.bag[k] = None; d.o.cik(k); if d.o.k.iter().filter(|k| k.dolu).count() < bot { d.o.gir(true); } }

async fn oyuncu(c: Connection, s: Arc<Vec<Salon>>, n: Arc<Sayac>, hedef: usize, bot: usize) {
    let Some((oda, k)) = otur(&s, hedef, &c) else { c.close(1u32.into(), b"dolu"); return; };
    n.oyuncu.fetch_add(1, Relaxed); println!("+ oda {oda} koltuk {k}"); let (mut pen, mut say) = (Instant::now(), 0u32);
    loop {
        match tokio::time::timeout(SESSIZ, c.receive_datagram()).await {
            Ok(Ok(p)) => { n.gelen.fetch_add(p.len() as u64, Relaxed); if pen.elapsed() >= Duration::from_secs(1) { pen = Instant::now(); say = 0; } say += 1; if say > SN_PAKET || p.len() > 256 || !s[oda].oda.lock().unwrap().o.girdi(k, &p) { n.atilan.fetch_add(1, Relaxed); } }
            Ok(Err(_)) => break, Err(_) => { c.close(2u32.into(), b"sessiz"); break }
        }
    }
    kalk(&s, oda, k, bot); n.oyuncu.fetch_sub(1, Relaxed); println!("- oda {oda} koltuk {k}");
}

/// Sabit adımlı döngü. Geç kalırsa en çok 8 adım telafi eder, fazlasını atar (ölüm sarmalı olmaz).
fn dongu(s: Arc<Vec<Salon>>, n: Arc<Sayac>) {
    let kv = Kavramalar::kur(); let adim = Duration::from_nanos(1_000_000_000 / TIK as u64); let mut sira = Instant::now(); let mut p = [0u8; DATAGRAM];
    loop {
        let simdi = Instant::now(); if simdi < sira { std::thread::sleep(sira - simdi); } else if simdi - sira > adim * 8 { sira = simdi; }
        sira += adim; let t = Instant::now();
        for x in s.iter() { let mut d = x.oda.lock().unwrap(); if d.bag.iter().all(|b| b.is_none()) { continue; } let d = &mut *d; d.o.ilerle(&kv, |_, _| ()); if d.o.tik % YAYIN != 0 { continue; } for i in 0..ODA { if let Some(c) = &d.bag[i] { let u = d.o.paket(i, &mut p); if u > 0 { match c.send_datagram(&p[..u]) { Ok(()) => { n.giden.fetch_add(u as u64, Relaxed); } Err(_) => { n.atilan.fetch_add(1, Relaxed); } } } if d.o.tik % (YAYIN * 32) == 0 { let u = d.o.tablo(&mut p); if c.send_datagram(&p[..u]).is_ok() { n.giden.fetch_add(u as u64, Relaxed); } } } } }
        let us = t.elapsed().as_micros() as u64; n.enkotu.fetch_max(us, Relaxed); n.toplam.fetch_add(us, Relaxed); n.adim.fetch_add(1, Relaxed);
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let kapi = sayi("--kapi", 4433) as u16; let odalar = sayi("--oda", 8).clamp(1, 4096); let bot = sayi("--bot", 4).min(ODA); let hedef = sayi("--kisi", 10).clamp(1, ODA); let koken = arg("--koken");
    // Gerçek sertifika verilmezse 14 günlük kendinden imzalı üretilir; tarayıcı onu yalnız özeti verilirse kabul eder.
    let kimlik = match (arg("--sertifika"), arg("--anahtar")) { (Some(c), Some(a)) => Identity::load_pemfiles(c, a).await?, _ => { let k = Identity::self_signed(["localhost", "127.0.0.1", "::1"])?; println!("özet {}", k.certificate_chain().as_slice()[0].hash().fmt(Sha256DigestFmt::DottedHex).replace(':', "")); k } };
    let salon = Arc::new((0..odalar).map(|_| { let mut o = Box::new(Oda::yeni()); for _ in 0..bot { o.gir(true); } Salon { oda: Mutex::new(OdaDurum { o, bag: [const { None }; ODA] }) } }).collect::<Vec<_>>()); let n = Arc::new(Sayac::default());
    { let (s, n) = (salon.clone(), n.clone()); std::thread::Builder::new().name("benzetim".into()).spawn(move || dongu(s, n))?; }
    { let n = n.clone(); tokio::spawn(async move { let mut z = tokio::time::interval(Duration::from_secs(5)); z.tick().await; loop { z.tick().await; let a = n.adim.swap(0, Relaxed).max(1); let o = n.oyuncu.load(Relaxed); let (g, c, t, e, x) = (n.gelen.swap(0, Relaxed), n.giden.swap(0, Relaxed), n.toplam.swap(0, Relaxed), n.enkotu.swap(0, Relaxed), n.atilan.swap(0, Relaxed)); if o > 0 { println!("{o} oyuncu, {:.1} adım/s, adım ort {} µs, en kötü {e} µs, gelen {} kbit/s, giden {} kbit/s, atılan {x}", a as f32 / 5.0, t / a, g * 8 / 5000, c * 8 / 5000); } } }); }
    // önce IPv4+IPv6; makinede IPv6 yoksa yalnız IPv4
    let kur = |b: wtransport::config::IpBindConfig| -> Result<_, Box<dyn std::error::Error>> { Ok(Endpoint::server(ServerConfig::builder().with_bind_config(b, kapi).with_identity(kimlik.clone_identity()).keep_alive_interval(Some(Duration::from_secs(3))).max_idle_timeout(Some(Duration::from_secs(10)))?.build())?) };
    let e = match kur(wtransport::config::IpBindConfig::InAddrAnyDual) { Ok(e) => e, Err(_) => kur(wtransport::config::IpBindConfig::InAddrAnyV4)? };
    println!("hazır https://localhost:{kapi} ({odalar} oda, {hedef} kişilik, {bot} bot)"); let ip: Arc<Mutex<HashMap<std::net::IpAddr, usize>>> = Arc::default();
    loop {
        let g = e.accept().await; let (s, n, ip, koken) = (salon.clone(), n.clone(), ip.clone(), koken.clone());
        tokio::spawn(async move {
            let Ok(r) = g.await else { return }; if koken.is_some() && r.origin() != koken.as_deref() { r.forbidden().await; return; } let ad = r.remote_address().ip();
            let yer = { let mut m = ip.lock().unwrap(); let x = m.entry(ad).or_default(); let y = *x < IP_EN; if y { *x += 1; } y }; if !yer { r.too_many_requests().await; return; }
            if let Ok(c) = r.accept().await { oyuncu(c, s, n, hedef, bot).await; } let mut m = ip.lock().unwrap(); if let Some(x) = m.get_mut(&ad) { *x -= 1; if *x == 0 { m.remove(&ad); } }
        });
    }
}
