// Malzeme üçgen boyunca sabit olduğundan türevler dal içinde de doğrudur; dokular yalnız gereken malzemede okunur.
diagnostic(off, derivative_uniformity);
// İnsan gölgelendiricisi: ikili dördey deri bağlama, yüz kasları, sakkad, parmak ucu ezilmesi, melanin/kan modeli,
// iki loblu deri parlaması, ekran uzayında deri altı saçılma, kırılmalı iris ve GPU'da Verlet kumaş (SDF çarpışmalı).
const PI = 3.14159265;
const KEMIK = 80u;
override KENAR: f32 = 0.0;   // 1: örneksiz çizim (ince teller nokta nokta kalır, kenarlar son geçişte yumuşar)
override YUMUSAK: f32 = 0.0;   // 1: uzaklıkla yumuşayan gölge; yalnız yüksek kademede, İncele sahnesinde derlenir
const EL_L0 = 19u; const EL_L1 = 39u; const EL_R0 = 51u; const EL_R1 = 71u;   // el kemikleri (iskelet.rs sırası)
override DONANIM: f32 = 0.0;   // 1: donanım programı. Deri, saç ve kumaş kodu taşımaz; öteki program da donanım kodu taşımaz (derleyici atar)
override KARISIM: u32 = 0u;   // kumaş karışım kayıtlarının kasFark içindeki ilk yeri
const BAS0 = 7u; const BAS1 = 13u;                                            // boyun üstü ve baş

struct Kam {
  vp: mat4x4f, isikvp: mat4x4f,
  goz: vec3f, t: f32,
  gunes: vec3f, pozlama: f32,
  gunesR: vec3f, golgeAcik: f32,
  gokU: vec3f, izd: f32,          // izd: 1 birim yükseklik / tan(fov/2)
  gokA: vec3f, sssEn: f32,        // saçılma yarıçapı, metre
  yan: vec3f, yanGuc: f32,        // yumuşak dolgu/pencere ışığının yönü
  ekran: vec2f, stil: f32, kumasN: f32,
  ort: vec4f,                     // 360° ışığın dönüşü (cos, sin), en pürüzlü düzey
  sh: array<vec4f, 9>,            // aynı ışığın yayılan payı (SH9)
  gun: vec4f,                     // güneş yönü, görüş uzayında; w: ortam örtmesi açık
}
struct Kisi {
  yer: vec3f, kumas: f32,
  sakkad: vec4f,
  sakkadT: f32, bebek: f32, ten: f32, takim: f32,
  kizar: f32, solgun: f32, ter: f32, nabiz: f32,
  kas: array<vec4f, 4>,
  kavrama: vec4f,
  silah: vec4f,
  sac: vec4f,                     // saç ucunun salınımı (dünya, m); w: başın gövdeye göre dönüklüğü
  yuk: array<vec4f, 3>,          // donanımın salınımı (dünya, m): yelek ve cepler, kemer ve kılıf, sırt çantası
}
struct Kapsul { a: vec3f, ra: f32, b: vec3f, rb: f32 }

@group(0) @binding(0) var<uniform> K: Kam;
@group(0) @binding(1) var<storage, read> palet: array<vec4f>;
@group(0) @binding(2) var<storage, read> kisiler: array<Kisi>;
@group(0) @binding(3) var<storage, read> kavramalar: array<Kapsul>;
@group(0) @binding(4) var<storage, read> kasFark: array<vec4f>;
@group(0) @binding(5) var<storage, read> kumasP: array<vec4f>;
@group(0) @binding(6) var<storage, read> kumasNor: array<vec4f>;
@group(0) @binding(7) var<storage, read> liste: array<u32>;
@group(1) @binding(0) var orn: sampler;
@group(1) @binding(1) var tDeri: texture_2d<f32>;
@group(1) @binding(2) var tDeriN: texture_2d<f32>;
@group(1) @binding(3) var tGozenek: texture_2d<f32>;
@group(1) @binding(4) var tGolge: texture_depth_2d;
@group(1) @binding(5) var ornGolge: sampler_comparison;
@group(1) @binding(6) var tZem: texture_2d<f32>;   // beton: yükseklik, eğim xy, geniş leke (4 m'lik karo)
@group(1) @binding(7) var tYerAo: texture_2d<f32>; // yerde kutu diplerinin gölgesi
@group(1) @binding(9) var tRenk: texture_2d<f32>;  // gerçek kafa taramasının fotoğraf rengi (elde aynı tona ayarlı model)
@group(1) @binding(10) var tOrtam: texture_2d<f32>;
@group(1) @binding(11) var tTarama: texture_2d<f32>; // dışarıdan yüklenen taramanın kendi fotoğrafı
@group(1) @binding(8) var tKiris: texture_2d<f32>; // mimik kırışığının eğimi (xy), sakal bölgesi (z)

// ------------------------------------------------------------------ yardımcılar
fn qmul(a: vec4f, b: vec4f) -> vec4f { return vec4f(a.w * b.xyz + b.w * a.xyz + cross(a.xyz, b.xyz), a.w * b.w - dot(a.xyz, b.xyz)); }
fn qdon(q: vec4f, v: vec3f) -> vec3f { let t = 2.0 * cross(q.xyz, v); return v + q.w * t + cross(q.xyz, t); }
fn kare(x: f32) -> f32 { return x * x; }
fn karma(p: vec3f) -> f32 { var q = fract(p * vec3f(0.1031, 0.1030, 0.0973)); q += dot(q, q.yzx + 33.33); return fract((q.x + q.y) * q.z); }
fn gurultu(p: vec3f) -> f32 {
  let i = floor(p); let f = fract(p); let u = f * f * (3.0 - 2.0 * f);
  return mix(mix(mix(karma(i), karma(i + vec3f(1, 0, 0)), u.x), mix(karma(i + vec3f(0, 1, 0)), karma(i + vec3f(1, 1, 0)), u.x), u.y),
             mix(mix(karma(i + vec3f(0, 0, 1)), karma(i + vec3f(1, 0, 1)), u.x), mix(karma(i + vec3f(0, 1, 1)), karma(i + vec3f(1, 1, 1)), u.x), u.y), u.z);
}
fn fbm(p: vec3f) -> f32 { return gurultu(p) * 0.53 + gurultu(p * 2.03 + 7.1) * 0.27 + gurultu(p * 4.1 + 3.7) * 0.20; }

/// İkili dördey karışımı: dirsek/bilek burulmasında hacim kaybı ("şeker kağıdı") olmaz.
struct Dq { r: vec4f, d: vec4f }
fn harman(k0: u32, b: vec4u, w: vec4f) -> Dq {
  var r = palet[(k0 + b.x) * 2u] * w.x; var d = palet[(k0 + b.x) * 2u + 1u] * w.x; let q0 = palet[(k0 + b.x) * 2u];
  for (var i = 1u; i < 4u; i++) { if (w[i] > 0.0) { let q = palet[(k0 + b[i]) * 2u]; let s = select(w[i], -w[i], dot(q, q0) < 0.0); r += q * s; d += palet[(k0 + b[i]) * 2u + 1u] * s; } }
  let l = 1.0 / length(r); return Dq(r * l, d * l);
}
fn dqNokta(q: Dq, v: vec3f) -> vec3f { return qdon(q.r, v) + 2.0 * (q.r.w * q.d.xyz - q.d.w * q.r.xyz + cross(q.r.xyz, q.d.xyz)); }

/// Sakkad ana dizisi: süre = 21 ms + 2.2 ms/derece; en az sarsıntılı yörünge (10° için tepe ~440°/s), sonunda %4 küçük aşma.
fn sakkad(k: Kisi) -> vec2f {
  let e = k.sakkad.zw - k.sakkad.xy; let a = length(e) * 57.29578; let sure = 0.021 + 0.0022 * a; let t = clamp(-k.sakkadT / sure, 0.0, 1.0);
  let s = t * t * t * (10.0 - 15.0 * t + 6.0 * t * t); let as_ = 0.04 * exp(-max(-k.sakkadT - sure, 0.0) / 0.018) * step(1.0, t);
  let mikro = vec2f(sin(K.t * 502.65 + k.ten * 40.0), cos(K.t * 471.2)) * 0.00015;   // sabit bakışta bile süren göz titremesi
  return k.sakkad.xy + e * (s + as_) + mikro;
}

struct KG { @location(0) p: vec3f, @location(1) n: vec4f, @location(2) uv: vec2f, @location(3) b: vec4u, @location(4) w: vec4f, @location(5) m: vec4u, @location(6) mor: u32, @location(7) kum: i32, @builtin(instance_index) i: u32 }
struct VS {
  @builtin(position) c: vec4f, @location(0) p: vec3f, @location(1) n: vec3f, @location(2) uv: vec2f, @location(3) yerel: vec3f,
  @location(4) ek: vec4f,                                  // ao, kızarma bölgesi, incelik, solma (parmak basıncı)
  @location(5) @interpolate(flat) no: vec3u,               // kişi, malzeme, donanım sınıfı (4: yalın)
  @location(6) @interpolate(flat) q: vec4f,                // göz takımı
  @location(7) renk: f32,
  @location(8) ger: f32,                                   // mimiğin deriyi büzmesi: alan değişimi (eksi: büzülür)
}
/// Poza bağlı kas şişmesi (dinlenme uzayında kayma): bükülen dirsekte pazı ve brakiyoradyalis, dönen boyunda karşı taraftaki sternokleidomastoid.
const UK2_L = 16u; const OK1_L = 17u; const UK2_R = 48u; const OK1_R = 49u;
fn kasSis(p: vec3f, dl: f32, dr: f32, boyun: f32) -> vec3f {
  let ax = abs(p.x); if (ax > 0.19) { let b = clamp((select(dr, dl, p.x > 0.0) - 0.35) / 1.6, 0.0, 1.0); let q = kolYer(p); let u = q.x + 0.1207; let g = u / 0.2623; let r = p - (vec3f(0.1941 * sign(p.x), 1.4437, 0.0221) + vec3f(0.6573 * sign(p.x), -0.7536, -0.0086) * u); let l = max(length(r), 1e-4); let on = clamp(r.z / l + 0.25, 0.0, 1.0); return r / l * b * (0.0085 * on * exp(-kare((g - 0.56) / 0.20)) + 0.0040 * clamp(r.z / l + 0.4, 0.0, 1.0) * exp(-kare((g - 1.22) / 0.16))); }
  if (p.y > 1.45 && p.y < 1.64 && p.z > -0.02) { let c = 0.018 + 0.030 * clamp((p.y - 1.46) / 0.14, 0.0, 1.0); let g = exp(-kare((ax - c) / 0.010)) * smoothstep(1.45, 1.49, p.y) * (1.0 - smoothstep(1.58, 1.64, p.y)); return vec3f(sign(p.x) * 0.4, 0.0, 1.0) * g * 0.0042 * clamp(-boyun * sign(p.x) * 1.6, 0.0, 1.0); }
  return vec3f(0.0);
}
fn dirsek(a: vec4f, b: vec4f) -> f32 { return 2.0 * acos(clamp(abs(dot(a, b)), 0.0, 1.0)); }
struct Son { p: vec3f, n: vec3f, solma: f32, q: vec4f, gizle: bool, ger: f32, tem: f32 }
fn sekizYon(a: vec2f) -> vec3f { let e = a * 2.0 - 1.0; var n = vec3f(e, 1.0 - abs(e.x) - abs(e.y)); let t = max(-n.z, 0.0); n.x += select(t, -t, n.x >= 0.0); n.y += select(t, -t, n.y >= 0.0); return normalize(n); }
/// Açık yakanın yarı genişliği; kumaşın dinlenme yerinde ölçülür (yapim/insan.py: VT, V_BOY, V_YARI).
/// Yaka dikişine uzaklık (m): boyun halkası (elips) ve V kenarı. Formülle, çünkü ağın aralığı kenarı tırtıklı bırakıyor.
fn yakaUz(y: vec3f) -> f32 { let p = vec2f(y.x, y.z - 0.0164); let r = length(p / vec2f(0.1105, 0.076)); var g = length(vec2f((r - 1.0) * length(p) / max(r, 0.01), y.y - 1.5431)); if (y.z > 0.02 && y.y > 1.425) { g = min(g, max(abs(y.x) - vYari(y), 0.0) * 0.91); } return g; }
/// İç tişörtün bisiklet yakasının üst kenarı: boyun derisinin ağı bittiği yerin 6 mm üstünden geçer.
fn tYaka(y: vec3f) -> f32 { return 1.507 + 0.34 * (0.075 - y.z) + 0.16 * max(abs(y.x) - 0.055, 0.0); }
fn vYari(y: vec3f) -> f32 { return 0.060 * pow(clamp((y.y - 1.405) / 0.135, 0.0, 1.0), 0.8) - 1.0 * step(y.z, 0.02); }
/// Çizilen kumaş köşesi: en çok 12 parçacığın Catmull-Clark karışımı (yapim/insan.py). mor = ilk kayıt << 4 | adet; kayıt = parçacık | ağırlık << 16.
struct Kar { p: vec3f, n: vec3f }
fn karisim(mor: u32, t0: u32) -> Kar { var t: Kar; let b = mor >> 4u; for (var j = 0u; j < (mor & 15u); j++) { let q = bitcast<u32>(kasFark[KARISIM + ((b + j) >> 2u)][(b + j) & 3u]); let i = t0 + (q & 0xffffu); let w = f32(q >> 16u) / 65535.0; t.p += kumasP[i].xyz * w; t.n += kumasNor[i].xyz * w; } return t; }
fn bagla(g: KG, no: u32, snf: u32) -> Son {
  let k = kisiler[no]; let mal = g.m.x; var p = g.p; var o: Son; o.q = vec4f(0, 0, 0, 1); o.solma = 0.0; var n = g.n.xyz;
  let say = g.mor & 31u; let bas = g.mor >> 5u;
  if (mal != 3u) { for (var j = 0u; j < say; j++) { let d = kasFark[bas + j]; let ham = bitcast<u32>(d.w); let m = ham & 0xffffu; let g1 = k.kas[m >> 2u][m & 3u]; p += d.xyz * g1; o.ger += f32(bitcast<i32>(ham) >> 16u) / 32767.0 * g1; } }
  if (mal == 0u || (mal == 3u && (g.kum < 0 || k.kumas < 0.0))) { let t = no * KEMIK; p += kasSis(g.p, dirsek(palet[(t + UK2_L) * 2u], palet[(t + OK1_L) * 2u]), dirsek(palet[(t + UK2_R) * 2u], palet[(t + OK1_R) * 2u]), k.sac.w); }
  let q = harman(no * KEMIK, g.b, g.w);
  if (mal == 1u) {                                          // göz: kendi merkezinde döner
    let mer = select(vec3f(-0.03057, 1.68886, 0.12951), vec3f(0.03057, 1.68886, 0.12951), g.p.x > 0.0);
    let b = sakkad(k); let y = vec4f(0.0, sin(b.x * 0.5), 0.0, cos(b.x * 0.5)); let x = vec4f(-sin(b.y * 0.5), 0.0, 0.0, cos(b.y * 0.5)); let d = qmul(y, x); p = mer + qdon(d, p - mer); n = qdon(d, n); o.q = qmul(q.r, d);
  }
  // boğum derisi: eklem büküldükçe elin sırtı gerilir (kırışık açılır), avuç yanı büzülür (çizgi derinleşir)
  if (mal == 0u && g.p.y < 1.4 && g.w.y > 0.02) { let t = no * KEMIK; o.ger += 0.9 * g.w.x * g.w.y * dirsek(palet[(t + g.b.x) * 2u], palet[(t + g.b.y) * 2u]) * clamp((0.747 * sign(g.p.x) * g.n.x + 0.665 * g.n.y) * 2.0, -1.0, 1.0); }
  o.p = dqNokta(q, p); o.n = qdon(q.r, n); if (mal == 2u && g.m.w == 0u) { let u = f32(1.0) * g.uv.y * g.uv.y * 2.6; o.p += (k.sac.xyz + vec3f(sin(K.t * 5.3 + g.p.x * 60.0), 0.3 * sin(K.t * 7.9 + g.p.z * 70.0), cos(K.t * 4.1 + g.p.z * 50.0)) * 0.0011 * (1.0 - K.stil * 0.6)) * min(u, 1.0); }
  if (mal == 2u) { o.q = vec4f(qdon(q.r, sekizYon(vec2f(g.m.yz) / 255.0)), 1.0); } o.gizle = k.kavrama.w > 0.5 && g.b.x >= BAS0 && g.b.x < BAS1 && mal != 3u;
  // donanımın örttüğü kumaş yeleğin altına çekilir (delemez), kenarında temas gölgesi alır. kum: 0-15 parçacık, 16-22 örtülme, 24-30 temas
  let ku = u32(max(g.kum, 0)); let orU = f32((ku >> 16u) & 127u) / 127.0 * f32(snf < 4u); if (mal == 3u && snf < 4u) { o.tem = f32(ku >> 24u) / 127.0; }
  if (mal == 3u && g.kum >= 0 && k.kumas >= 0.0 && orU < 0.999) { let t0 = u32(k.kumas) * u32(K.kumasN); let kr = karisim(g.mor, t0); let kp = kr.p; let kn0 = kr.n; let bk = (g.mor >> 4u) + (g.mor & 15u); let taban = unpack4x8snorm(bitcast<u32>(kasFark[KARISIM + (bk >> 2u)][bk & 3u])).xyz; let kn = normalize(kn0) + (o.n - qdon(q.r, taban));   /* kırışık: dinlenme normalinin farkı, kemikle döner */ o.p = mix(kp, o.p, orU); o.n = normalize(mix(kn, o.n, orU) + vec3f(0.0, 1e-6, 0.0)); }
  if (mal == 3u) { o.p += o.n * ((f32(g.m.z) / 255.0 * 0.024 - 0.008) * (1.0 - orU) - select(0.009, 0.015, abs(g.p.x) > 0.4) * orU); }   // cep kabarığı ve devrik yaka: kumaşın kendi yüzeyinden dışa
  if (mal == 8u && g.kum >= 256) { let ks = u32(g.kum); o.p += k.yuk[min((ks >> 8u) - 1u, 2u)].xyz * (f32(ks & 255u) / 255.0); }
  let el = (g.b.x >= EL_L0 && g.b.x < EL_L1) || (g.b.x >= EL_R0 && g.b.x < EL_R1);
  if ((mal == 0u || (mal == 8u && (g.m.y == 6u || g.m.y == 7u))) && el) {                                    // yumuşak doku: yüzeye giren deri yüzeye yaslanır, basınçla solar
    for (var j = 0u; j < 3u; j++) { let c = kavramalar[no * 3u + j]; if (c.ra <= 0.0) { continue; } let e = c.b - c.a; let t = clamp(dot(o.p - c.a, e) / dot(e, e), 0.0, 1.0); let r = o.p - c.a - e * t; let l = length(r); let d = l - c.ra; if (d < 0.0008 && l > 1e-5) { let y = r / l; o.p += y * (0.0008 - max(d, -0.009)); o.solma = max(o.solma, smoothstep(0.0008, -0.0035, d) * clamp(k.kavrama.x / 25.0, 0.3, 1.0)); } }
  }
  return o;
}
/// Saç teli kameraya dönük şerittir; bir pikselden ince kalamaz (kum = -(2 + yan + 2 * yarı en µm)).
fn telAc(g: KG, s: Son, goz: vec3f, enAz: f32) -> vec3f { if (g.m.x != 2u || g.kum > -2) { return s.p; } let t = u32(-g.kum - 2); let en = f32(t >> 1u) * 1e-6; let V = goz - s.p; let u = length(V); let y = cross(s.q.xyz, V); return s.p + y * (max(en, u * enAz) * (f32(t & 1u) * 2.0 - 1.0) / max(length(y), 1e-6)); }
@vertex fn vs(g: KG) -> VS {
  let ls = liste[g.i]; let no = ls & 0xffffu; var s = bagla(g, no, ls >> 16u); var o: VS; if (g.m.x == 3u && g.m.y > 24u && g.m.y < 72u) { s.p += normalize(K.goz - s.p) * 0.0035; }   // yaka ve iç tişört: kumaş dalgalanınca alttaki kat dişli bir çizgiyle delmesin
  s.p = telAc(g, s, K.goz, 0.62 / (K.ekran.y * K.izd)); var ek = s.p;
  if (g.m.x == 3u && g.m.w > 127u) { ek += normalize(s.p - K.goz) * 0.06 * smoothstep(0.80, 0.92, g.p.y); }   // pantolonun kalça ve kemer bölgesi: ekrandaki yeri aynı, derinlikte gömleğin arkasında. Çömelince uyluk eteği delmez, belde boşluk kalmaz
  o.c = K.vp * vec4f(ek, 1.0); if (s.gizle) { o.c = vec4f(0.0, 0.0, -2.0, 1.0); }
  o.p = s.p; o.n = s.n; o.uv = g.uv; o.yerel = g.p; o.ek = vec4f(g.n.w * (1.0 - 0.80 * s.tem), f32(g.m.y) / 255.0, f32(g.m.z) / 255.0, s.solma); o.no = vec3u(no, g.m.x, ls >> 16u); o.q = s.q; o.renk = f32(g.m.w) / 255.0; o.ger = s.ger; if (g.m.x == 2u) { o.yerel = s.q.xyz; o.ek.y = 1.0; if (g.kum <= -2) { let u = distance(K.goz, s.p) * 0.62 / (K.ekran.y * K.izd); let en = f32(u32(-g.kum - 2) >> 1u); let kirpik = abs(g.uv.x - 0.5) < 0.002; /* kirpikler gözün dar aralığında üst üste biner: uzakta gerçek enleri kadar örter, yoksa göz siyah lekeye döner */ o.ek.y = select(clamp(pow(en * 1e-6 / u, 0.55), 0.35, 1.0), clamp(en * 1.5e-6 / u, 0.03, 1.0), en < select(37.0, 56.0, g.p.y < 1.665) || kirpik); } } return o;
}
@vertex fn vs_golge(g: KG) -> @builtin(position) vec4f { let s = bagla(g, liste[g.i] & 0xffffu, liste[g.i] >> 16u); let p = telAc(g, s, s.p + K.gunes * 10.0, 0.00006); let ic = f32(g.m.x == 3u && g.m.y == 0u && g.m.w == 0u && abs(g.p.x) < vYari(g.p) + 0.006); return K.isikvp * vec4f(p + s.n * (0.002 - 0.035 * ic), 1.0); }

// ------------------------------------------------------------------ ışık
const POI = array<vec2f, 12>(vec2f(-0.326, -0.406), vec2f(-0.840, -0.074), vec2f(-0.696, 0.457), vec2f(-0.203, 0.621), vec2f(0.962, -0.195), vec2f(0.473, -0.480), vec2f(0.519, 0.767), vec2f(0.185, -0.893), vec2f(0.507, 0.064), vec2f(0.896, 0.412), vec2f(-0.322, -0.933), vec2f(-0.792, -0.598));
fn golge(p: vec3f, n: vec3f, piksel: vec2f) -> f32 {
  if (K.golgeAcik < 0.5) { return 1.0; }
  let q = K.isikvp * vec4f(p + n * 0.0035, 1.0); let u = q.xy * vec2f(0.5, -0.5) + 0.5; if (any(u < vec2f(0.0)) || any(u > vec2f(1.0)) || q.z > 1.0) { return 1.0; }
  // alıcının kendi düzlemi: her örnek, yüzeyin o noktadaki derinliğiyle kıyaslanır; miğfer ve yaka gibi eğri yüzeyde basamak oluşmaz, sabit pay 3 cm'den 6 mm'ye iner
  let gx = vec3f(K.isikvp[0].x, K.isikvp[1].x, K.isikvp[2].x); let gy = vec3f(K.isikvp[0].y, K.isikvp[1].y, K.isikvp[2].y); let gz = vec3f(K.isikvp[0].z, K.isikvp[1].z, K.isikvp[2].z); let m2 = dot(gx, gx); let nz = min(dot(n, gz) * 48.0, -0.22); let duz = vec2f(-2.0 * dot(n, gx), 2.0 * dot(n, gy)) / (m2 * nz * 48.0);
  let f = fract(52.9829189 * fract(dot(piksel, vec2f(0.06711056, 0.00583715)))) * 6.2831853; let r = mat2x2f(cos(f), sin(f), -sin(f), cos(f)); let bo = f32(textureDimensions(tGolge).x); var en = 2.2 / bo; var s = 0.0; let pay = 0.00013 + 0.5 * length(duz) / bo;
  if (YUMUSAK > 0.5) { let m = 0.5 * sqrt(m2); var t = 0.0; var a = 0.0; for (var i = 0; i < 12; i++) { let o = r * POI[i] * 0.020 * m; let z = textureLoad(tGolge, vec2i(clamp(u + o, vec2f(0.0), vec2f(0.9999)) * bo), 0); if (z < q.z + dot(o, duz) - pay * 2.0) { t += z; a += 1.0; } } if (a > 0.0) { en = clamp((q.z - t / a) * 48.0 * 0.13 * m, 2.6 / bo, 0.020 * m); s = 0.0; for (var i = 0; i < 20; i++) { let h = f32(i) * 2.3999632 + f; let o = vec2f(cos(h), sin(h)) * sqrt((f32(i) + 0.5) / 20.0) * en; s += textureSampleCompareLevel(tGolge, ornGolge, u + o, q.z + dot(o, duz) - pay); } return s / 20.0; } }
  // önce dört dış örnek: hepsi aynıysa kenar yoktur, kalan sekizine gerek kalmaz
  for (var i = 8; i < 12; i++) { let o = r * POI[i] * en; s += textureSampleCompareLevel(tGolge, ornGolge, u + o, q.z + dot(o, duz) - pay); } if (s < 0.001 || s > 3.999) { return s * 0.25; }
  for (var i = 0; i < 8; i++) { let o = r * POI[i] * en; s += textureSampleCompareLevel(tGolge, ornGolge, u + o, q.z + dot(o, duz) - pay); } return s / 12.0;
}
/// 360° gerçek ışık (.hdr): yansıma pürüze göre süzülmüş düzeylerden, yayılan pay SH9'dan. Split-sum'ın ikinci yarısı ortamCarpan.
fn ortDon(d: vec3f) -> vec3f { return vec3f(d.x * K.ort.x - d.z * K.ort.y, d.y, d.x * K.ort.y + d.z * K.ort.x); }
fn ortam(d0: vec3f, puruz: f32) -> vec3f { let d = ortDon(d0); return textureSampleLevel(tOrtam, orn, vec2f(atan2(d.x, d.z) * 0.15915494 + 0.5, clamp(acos(clamp(d.y, -1.0, 1.0)) * 0.31830989, 0.004, 0.996)), puruz * K.ort.z).rgb; }
fn yayilan(n0: vec3f) -> vec3f { let n = ortDon(n0); let s = K.sh[0] + K.sh[1] * n.y + K.sh[2] * n.z + K.sh[3] * n.x + K.sh[4] * (n.x * n.y) + K.sh[5] * (n.y * n.z) + K.sh[6] * (3.0 * n.z * n.z - 1.0) + K.sh[7] * (n.x * n.z) + K.sh[8] * (n.x * n.x - n.y * n.y); return max(s.rgb, vec3f(0.0)); }
fn ggx(nh: f32, nv: f32, nl: f32, r: f32) -> f32 { let a = r * r; let a2 = a * a; let d = nh * nh * (a2 - 1.0) + 1.0; let v = 0.5 / (nl * sqrt(nv * nv * (1.0 - a2) + a2) + nv * sqrt(nl * nl * (1.0 - a2) + a2) + 1e-5); return a2 / (PI * d * d) * v; }
/// (1 - c)^5. c yuvarlamayla 1'i aşabilir; eksi sayının pow'u gerçek ekran kartında NaN verir, saçılma onu leke olarak yayar.
fn bes(c: f32) -> f32 { let x = clamp(1.0 - c, 0.0, 1.0); let y = x * x; return y * y * x; }
fn fres(f0: f32, c: f32) -> f32 { return f0 + (1.0 - f0) * bes(c); }
fn ortamCarpan(f0: vec3f, r: f32, nv: f32) -> vec3f { let c = r * vec4f(-1.0, -0.0275, -0.572, 0.022) + vec4f(1.0, 0.0425, 1.04, -0.04); let a = min(c.x * c.x, exp2(-9.28 * nv)) * c.x + c.y; let ab = vec2f(-1.04, 1.04) * a + c.zw; return f0 * ab.x + ab.y; }

fn gausB(b: f32, x: f32) -> f32 { return exp(-0.5 * x * x / (b * b)) / (2.5066283 * b); }
/// Marschner saç lifi: yüzeyden yansıma (R), içinden geçiş (TT), içeride bir kez yansıyıp çıkma (TRT). Açılar pul eğimi 2° ile kayar.
fn marschner(L: vec3f, V: vec3f, T: vec3f, C: vec3f) -> vec3f {
  let vl = dot(V, L); let sl = clamp(dot(T, L), -1.0, 1.0); let sv = clamp(dot(T, V), -1.0, 1.0); let cd = max(cos(0.5 * abs(asin(sv) - asin(sl))), 0.05); let lp = L - sl * T; let vp = V - sv * T; let cf = dot(lp, vp) * inverseSqrt(dot(lp, lp) * dot(vp, vp) + 1e-4); let cy = sqrt(clamp(0.5 + 0.5 * cf, 0.0, 1.0));
  let kay = 0.035; let pz = 0.30; let b = pz * pz; let n1 = 1.19 / cd + 0.36 * cd; let sa = sin(-2.0 * kay); let ca = cos(2.0 * kay); let kr = 2.0 * sa * (ca * cy * sqrt(max(1.0 - sv * sv, 0.0)) + sa * sv);
  var S = vec3f(gausB(max(b * 1.4142 * cy, 0.02), sl + sv - kr) * 0.25 * cy * fres(0.0465, sqrt(clamp(0.5 + 0.5 * vl, 0.0, 1.0))));
  { let a = 1.0 / n1; let h = clamp(cy * (1.0 + a * (0.6 - 0.8 * cf)), 0.0, 1.0); let f = fres(0.0465, cd * sqrt(max(1.0 - h * h, 0.0))); S += gausB(b * 0.5, sl + sv - kay) * exp(-3.65 * cf - 3.98) * kare(1.0 - f) * pow(C, vec3f(0.5 * sqrt(max(1.0 - kare(h * a), 0.0)) / cd)); }
  { let f = fres(0.0465, cd * 0.5); S += gausB(b * 2.0, sl + sv - 4.0 * kay) * exp(17.0 * cf - 16.78) * kare(1.0 - f) * f * pow(C, vec3f(0.8 / cd)); }
  return max(S, vec3f(0.0));
}
fn charlie(nh: f32, nv: f32, nl: f32, a: f32) -> f32 { let si = sqrt(max(1.0 - nh * nh, 0.0078)); return (2.0 + 1.0 / a) * pow(si, 1.0 / a) / (2.0 * PI) / (4.0 * (nl + nv - nl * nv) + 1e-3); }   // Estevez-Kulla dağılımı, Neubelt görünürlüğü

/// yay: saçılacak ışık (renk çarpılmadan önce), oz: saçılmayan ışık, renk: saçılmadan sonra çarpılan deri rengi. Renk ayrı durmazsa saçılma fotoğrafın gözeneğini, benini, sakalını da siler.
struct Cik { @location(0) yay: vec4f, @location(1) oz: vec4f, @location(2) renk: vec4f }
fn cik(yay: vec3f, sss: f32, oz: vec3f, p: vec3f) -> Cik { return Cik(vec4f(clamp(yay, vec3f(0.0), vec3f(12.0)), sss), vec4f(clamp(oz, vec3f(0.0), vec3f(60.0)), 1.0 / max(distance(p, K.goz), 0.05)), vec4f(1.0)); }
/// Doku türevlerinden teğet takım: köşe teğeti taşımaya gerek yok.
fn egil(n: vec3f, dp1: vec3f, dp2: vec3f, du1: vec2f, du2: vec2f, e: vec2f) -> vec3f { let a = cross(dp2, n); let b = cross(n, dp1); let t = a * du1.x + b * du2.x; let c = a * du1.y + b * du2.y; let m = max(dot(t, t), dot(c, c)); if (m < 1e-20) { return n; } let k = inverseSqrt(m); return normalize(n + (t * e.x + c * e.y) * k); }

/// Dikiş çizgileri: fermuar, göğüs cepleri, omuz robası; pantolonda yan cep. 0-1.
fn kutuS(p: vec2f, m: vec2f, b: vec2f) -> f32 { let d = abs(p - m) - b; return length(max(d, vec2f(0.0))) + min(max(d.x, d.y), 0.0); }
/// Kol cebinin düzlemi: x kol ekseni boyunca, y çevrede, z dışa.
fn kolYer(y: vec3f) -> vec3f { let i = sign(y.x); let r = vec3f(abs(y.x), y.yz) - vec3f(0.1941, 1.4437, 0.0221); let e = vec3f(0.6573, -0.7536, -0.0086); let d = vec3f(0.7536, 0.6573, -0.0001); return vec3f(dot(r, e) - 0.1207, dot(r, cross(e, d)) * i, dot(r, d)); }
fn dikis(y: vec3f, pan: f32) -> f32 { let ax = abs(y.x); var d = 1.0;
  if (pan < 0.5) {
    if (y.z > 0.05 && ax < 0.17) { d = select(1.0, min(abs(ax - 0.0175), abs(abs(y.y - 1.386) - 0.0165) + step(0.0175, ax)), y.y < 1.4025); if (ax < 0.0175 && abs(y.y - 1.386) < 0.0165) { d = min(d, abs(ax * 0.943 - abs(y.y - 1.386)) * 0.72); }   // ön kapama ve çapraz dikişli kutu
      let c = vec2f(ax - 0.088, y.y); let cd = kutuS(vec2f(ax, y.y), vec2f(0.088, 1.325), vec2f(0.048, 0.062)); d = min(d, abs(cd)); if (abs(c.x) < 0.050) { let fl = c.y - (1.342 + 0.30 * abs(c.x)); d = min(d, min(abs(fl), abs(fl - 0.005) + 0.0004)); } }
    d = min(d, abs(ax - 0.178 - 0.25 * (1.38 - y.y) * step(y.y, 1.38)) + step(y.y, 1.22)); d = min(d, abs(ax * 0.42 + y.y - 1.560 + 0.05 * step(y.z, 0.0)) + step(0.178, ax) + step(ax, 0.055));
    if (ax > 0.20) { let q = kolYer(y); if (q.z > 0.0) { d = min(d, abs(kutuS(q.xy, vec2f(0.0), vec2f(0.068, 0.046)))); if (abs(q.y) < 0.046) { d = min(d, abs(q.x + 0.030)); } } d = min(d, abs(q.x - 0.150) + step(q.z, -0.03)); } }
  else { if (ax > 0.13) { d = abs(kutuS(vec2f(y.z, y.y), vec2f(0.012, 0.61), vec2f(0.070, 0.085))); if (abs(y.z - 0.012) < 0.07) { d = min(d, abs(y.y - 0.655)); d = min(d, abs(abs(y.z - 0.012) - 0.018) + step(0.655, y.y)); } } d = min(d, abs(y.z - 0.005) + step(y.y, 0.70) * step(0.525, y.y) + step(ax, 0.10));
    if (y.z > 0.02 && y.y > 0.40 && y.y < 0.62) { d = min(d, min(abs(y.y - 0.585), min(abs(y.y - 0.43), abs(abs(y.y - 0.507) - 0.022)))); } }   // diz parçası ve pensleri
  return 1.0 - smoothstep(0.0004, 0.0016, d); }
/// Manşet: x dikiş uzaklığı, y düğme uzaklığı/yarıçap. Bilek ekseni ve kol ağzı yapim/insan.py çıktısından.
fn manset(y: vec3f) -> vec2f { if (abs(y.x) < 0.36) { return vec2f(9.0); } let r = vec3f(abs(y.x), y.yz) - vec3f(0.50318, 1.11462, 0.21316); let e = vec3f(0.5067, -0.4819, 0.7149); let o = dot(r, e) - 0.0085; let c = r - e * dot(r, e); let ds = normalize(vec3f(0.75, 0.55, -0.15)); return vec2f(min(abs(o + 0.0405), abs(o + 0.004)), select(9.0, length(vec2f(o + 0.022, length(cross(e, ds) * dot(c, cross(e, ds))))) / 0.0062, dot(c, ds) > 0.0)); }
/// Düğmeler: ön kapamada dört, göğüs ceplerinde birer. Dönen: uzaklık/yarıçap.
fn dugme(y: vec3f) -> f32 { if (y.z < 0.05) { return 9.0; } let ax = abs(y.x); let a = length(vec2f(ax, (fract((y.y - 1.345) / 0.082 + 0.5) - 0.5) * 0.082)); return min(select(9.0, a, y.y < 1.37), length(vec2f(ax - 0.088, y.y - 1.350))) / 0.0062; }
/// Kumaşın orta ölçekli yüksekliği (metre).
/// Kat sırtı yuvarlaktır: keskin mutlak değer ışığı sırtta bıçak gibi keser.
fn sirtYum(x: f32) -> f32 { return sqrt(x * x + 0.07); }
fn kirisik(y: vec3f, pan: f32) -> f32 { let b = gurultu(y * 7.0) * 2.0; let a = 1.0 - sirtYum(gurultu(vec3f(y.x * 13.0, y.y * 30.0 + b * 3.0 + y.x * 9.0, y.z * 13.0)) * 2.0 - 1.0); let c = 1.0 - sirtYum(gurultu(vec3f(y.x * 30.0 + b, y.y * 17.0 - y.z * 14.0, y.z * 30.0) + 5.0) * 2.0 - 1.0); return a * a * 0.0042 + c * c * 0.0022 - dikis(y, pan) * 0.0011; }

/// Değer gürültüsü ve eğimi: xyz eğim, w değer (gurultu ile aynı alan, aynı 8 köşe).
fn gurultuE(p: vec3f) -> vec4f {
  let i = floor(p); let f = p - i; let u = f * f * (3.0 - 2.0 * f); let t = 6.0 * f * (1.0 - f);
  let a = vec4f(karma(i), karma(i + vec3f(0, 1, 0)), karma(i + vec3f(0, 0, 1)), karma(i + vec3f(0, 1, 1))); let b = vec4f(karma(i + vec3f(1, 0, 0)), karma(i + vec3f(1, 1, 0)), karma(i + vec3f(1, 0, 1)), karma(i + vec3f(1, 1, 1)));
  let x = mix(a, b, u.x); let dx = b - a; let y = mix(x.xz, x.yw, u.y); let dy = x.yw - x.xz; let dxy = mix(dx.xz, dx.yw, u.y);
  return vec4f(mix(dxy.x, dxy.y, u.z) * t.x, mix(dy.x, dy.y, u.z) * t.y, (y.y - y.x) * t.z, mix(y.x, y.y, u.z));
}
/// kirisik alanının eğimi (dikiş oluğu hariç; dikiş yine koyu çizilir). Sırtta işaret yumuşak döner, çizgi oluşmaz.
fn kirisikE(y: vec3f) -> vec3f {
  let b = gurultuE(y * 7.0); let gb = b.xyz * 14.0; let bw = b.w * 2.0;
  let p = gurultuE(vec3f(y.x * 13.0, y.y * 30.0 + bw * 3.0 + y.x * 9.0, y.z * 13.0)); let q = gurultuE(vec3f(y.x * 30.0 + bw, y.y * 17.0 - y.z * 14.0, y.z * 30.0) + 5.0);
  let gp = vec3f(13.0 * p.x + 9.0 * p.y, 30.0 * p.y, 13.0 * p.z) + gb * 3.0 * p.y; let gq = vec3f(30.0 * q.x, 17.0 * q.y, 30.0 * q.z - 14.0 * q.y) + gb * q.x;
  let sp = p.w * 2.0 - 1.0; let sq = q.w * 2.0 - 1.0; return gp * (-0.0168 * (1.0 - sirtYum(sp)) * sp / sirtYum(sp)) + gq * (-0.0088 * (1.0 - sirtYum(sq)) * sq / sirtYum(sq));
}

/// Kıl ve saç dibi örtmesi: telin gerçek eni çizilen enden inceyse ya da saç dibi seyreliyorsa piksel örneklerinin o kadarı boyanır (saydam geçiş, sıralama gerekmez).
struct CikO { @location(0) yay: vec4f, @location(1) oz: vec4f, @location(2) renk: vec4f, @builtin(sample_mask) ort: u32 }
/// Örneksiz çizim (düşük, orta): maske yok, böylece ekran kartı arkada kalan pikseli boyamadan eler. Çizilmeyecek kıl da boyanmadan atılır.
@fragment fn fs(v: VS, @builtin(front_facing) on: bool) -> Cik {
  if (v.no.y == 2u) { let dolgu = abs(v.renk - 0.5) < 0.1; let h = karma(vec3f(floor(v.c.xy), 1.7)); if (select(mix(1.0, v.ek.y, step(0.75, v.renk)), v.uv.x, dolgu) <= h * select(mix(1.0, 0.35, smoothstep(0.12, 0.34, v.ek.y)), 1.0, dolgu)) { discard; } }
  return boyaKisi(v, on);
}
/// Donanım: hiç atılan piksel yok, kart arkada kalanı boyamadan eler.
@fragment fn fsD(v: VS) -> Cik { return boyaKisi(v, true); }
/// Dört örnekli çizim (yüksek): örtme payı kadar örnek boyanır.
@fragment fn fs4(v: VS, @builtin(front_facing) on: bool) -> CikO {
  var ort = 15u;
  if (v.no.y == 2u) { let h = karma(vec3f(floor(v.c.xy), 1.7)); let m = (1u << min(u32(select(v.ek.y, v.uv.x, abs(v.renk - 0.5) < 0.1) * 4.0 + h), 4u)) - 1u; let d = u32(h * 97.0) & 3u; ort = ((m << d) | (m >> (4u - d))) & 15u; if (ort == 0u) { discard; } }
  let c = boyaKisi(v, on); return CikO(c.yay, c.oz, c.renk, ort);
}
// ------------------------------------------------------------------ donanım malzemeleri (numaralar yapim/ekipman.py ile aynı)
struct Don { n: vec3f, alb: vec3f, r: f32, met: f32, tuy: f32, ao: f32, f0: f32 }
/// Skaler alanın yüzeydeki eğimi (metre başına): dikiş oluğu ve kabartı normali, doku teğeti gerekmeden.
fn alanEgim(n: vec3f, dp1: vec3f, dp2: vec3f, a1: f32, a2: f32) -> vec3f { let x = cross(dp2, n); let y = cross(n, dp1); let d = dot(dp1, x); return (x * a1 + y * a2) / select(d, 1e-9, abs(d) < 1e-9); }
/// Sınıf rengi: 0 saldırı toprak, 1 keşif haki, 2 sıhhiye taş grisi, 3 ağır is siyahı; antrasit üniformadan ayrılır. Yazı ve marka yok.
fn sinifRenk(s: u32) -> vec3f { return array<vec3f, 4>(vec3f(0.128, 0.094, 0.058), vec3f(0.070, 0.078, 0.046), vec3f(0.150, 0.138, 0.112), vec3f(0.034, 0.035, 0.038))[min(s, 3u)]; }
fn takimRenk(t: f32) -> vec3f { return mix(vec3f(0.42, 0.030, 0.022), vec3f(0.022, 0.085, 0.36), t); }
/// Üç eksende ince pürüz; göz ayıramayacak uzaklıkta hesaplanmaz.
fn tane(p: vec3f, yakin: f32) -> vec3f { if (yakin < 0.01) { return vec3f(0.0); } return vec3f(gurultu(p), gurultu(p + 3.0), gurultu(p + 7.0)) - 0.5; }
fn donanim(v: VS, k: Kisi, n0: vec3f, dp1: vec3f, dp2: vec3f, du1: vec2f, du2: vec2f, uzak: f32) -> Don {
  let id = u32(v.ek.y * 255.0 + 0.5); let d = v.renk * 0.016; let asin = v.ek.z; let y = v.yerel; let m = (v.uv - 0.5) * 2.0; let fm = (abs(du1) + abs(du2)) * 2.0; var o: Don; o.n = n0; o.met = 0.0; o.tuy = 0.0; o.ao = 1.0; o.f0 = 0.0; o.r = 0.7;
  var kir = 0.5; if (uzak < 7.0) { kir = fbm(y * 34.0 + 3.0); } var genis = 0.5; if (uzak < 16.0) { genis = fbm(y * 9.0 + 11.0); } let sr = sinifRenk(v.no.z); let tk = takimRenk(k.takim); let oyun = (1.0 - K.stil) * smoothstep(5.0, 16.0, uzak); var dikili = 0.0; var kabart = 0.0; let yakin = 1.0 - smoothstep(0.00025, 0.0007, max(fm.x, fm.y));
  var kum = id <= 2u || id == 5u; if (id == 9u && v.no.z == 2u) { kum = true; }
  if (kum) {
    // 1000 denye Cordura: 0,9 mm iplik, her iplik demeti ayrı tonda; kolan 1,5 mm balıksırtı; şarjör ceplerinde aynı bez
    let ad = select(1.0 / 0.00090, 1.0 / 0.00150, id == 1u); let u = m * ad; let fw = max(fm.x, fm.y) * ad; let ince = 1.0 - smoothstep(0.35, 0.9, fw); let hc = floor(u); let ust = fract((hc.x + hc.y) * 0.5) < 0.25; let f = fract(u) - 0.5; let e = select(vec2f(f.x * 0.55, f.y * 2.0), vec2f(f.x * 2.0, f.y * 0.55), ust); let ton = karma(vec3f(select(hc.y, hc.x, ust), select(1.0, 5.0, ust), 3.0)); let lif = karma(vec3f(floor(select(f.y, f.x, ust) * 9.0 + 20.0), select(hc.y, hc.x, ust), 9.0));
    let bal = select(0.0, sin((m.y * 2.0 + abs(fract(m.x / 0.006) - 0.5) * 0.004) * 4200.0), id == 1u); o.n = egil(n0, dp1, dp2, du1, du2, (e * 0.62 + vec2f(0.0, bal * 0.25)) * ince);
    var c = sr; if (id == 1u) { c = sr * 0.82 + 0.004; } if (id == 2u) { c = sr * vec3f(1.12, 1.10, 1.06) + 0.003; } if (id == 9u) { c = sr * 1.05; } c = mix(c, tk * 0.55, 0.62 * oyun); if (id == 5u) { c = tk; }
    o.alb = c * (0.80 + 0.30 * ton * ince + 0.14 * lif * ince + 0.10 * (1.0 - ince)) * (0.72 + 0.56 * genis) * (1.0 - 0.35 * ince * smoothstep(0.35, 0.5, max(abs(f.x), abs(f.y)))); o.r = 0.72 + 0.12 * lif * ince; o.tuy = 0.42;
    // çift dikiş, kenar biyesi, kenar aşınması ve toz
    let dg = alanEgim(n0, dp1, dp2, dpdx(d), dpdy(d)); let boyun = fract((m.x + m.y) / 0.0038); let s1 = exp(-kare((d - 0.0034) / 0.00055)); let s2 = exp(-kare((d - 0.0066) / 0.00055)) * f32(id != 1u); let ip = (s1 + s2) * smoothstep(0.22, 0.30, boyun) * smoothstep(1.0, 0.92, boyun) * yakin; let ol = s1 + s2; dikili = ol * yakin; kabart = 1.0;
    o.n = normalize(o.n - dg * (0.9 * (-(d - 0.0034) / 0.0008 * s1 - (d - 0.0066) / 0.0008 * s2) * -0.42 * yakin)); o.alb = mix(o.alb * (1.0 - 0.45 * dikili), c * 1.9 + 0.012, ip * 0.75); o.ao = 1.0 - 0.40 * dikili * (1.0 - ip);
    let as_ = max(asin, smoothstep(0.0022, 0.0, d)) * smoothstep(0.38, 0.70, kir); o.alb = mix(o.alb, o.alb * 1.9 + 0.010, as_ * 0.55); o.alb = mix(o.alb, vec3f(0.150, 0.128, 0.098), 0.16 * smoothstep(0.45, 0.80, genis) * smoothstep(-0.2, 0.7, n0.y + 0.35)); var isl = 0.0; if (k.ter > 0.03 && uzak < 12.0) { isl = k.ter * smoothstep(0.52, 0.74, fbm(y * 7.0 + 5.0) + 0.25 * smoothstep(1.2, 1.45, y.y)); } o.alb *= 1.0 - 0.42 * isl; o.r -= 0.14 * isl;
  } else if (id == 9u) {   // miğfer kabuğu: kum dokulu mat boya, kenarda aşınma
    let g = tane(y * 1500.0, yakin); o.n = normalize(n0 + g * 0.26 * yakin + (vec3f(gurultu(y * 320.0), gurultu(y * 320.0 + 3.0), gurultu(y * 320.0 + 7.0)) - 0.5) * 0.05); var c = mix(sr * 1.15 + 0.006, tk * 0.5, 0.62 * oyun); let as_ = smoothstep(0.50, 0.72, kir + 0.30 * asin + 0.12 * smoothstep(0.012, 0.0, d)); c = mix(c, c * 1.55 + 0.02, as_ * 0.6); let ciz = smoothstep(0.020, 0.0, abs(gurultu(vec3f(y.x * 60.0 + y.y * 220.0, y.y * 60.0, y.z * 30.0)) - 0.5)) * smoothstep(0.55, 0.75, genis); o.alb = mix(c, c * 1.8 + 0.02, ciz * 0.35) * (0.80 + 0.4 * genis); o.r = 0.56 + 0.12 * kir - 0.10 * as_;
  } else if (id == 3u) {   // kalıp polimer: taneli yüzey, köşede parlamış aşınma
    let g = tane(y * 1900.0, yakin); o.n = normalize(n0 + g * 0.22 * yakin); o.alb = vec3f(0.026, 0.027, 0.028) * (0.8 + 0.4 * genis) + 0.020 * asin * kir; o.r = mix(0.50 + 0.10 * kir, 0.34, asin * 0.6);
  } else if (id == 4u) {   // fırçalanmış koyu metal: fırça yönünde uzayan çizgiler, köşede çıplak çelik
    let fz = gurultu(vec3f(m.x * 240.0, m.y * 9000.0, 1.0)) - 0.5; let e = vec2f(0.0, fz * 0.42 * yakin); o.n = egil(n0, dp1, dp2, du1, du2, e); let as_ = clamp(asin * 0.9 + smoothstep(0.62, 0.80, kir) * 0.25, 0.0, 1.0); o.alb = mix(vec3f(0.135, 0.136, 0.142), vec3f(0.46, 0.45, 0.43), as_) * (0.86 + 0.3 * fz); o.met = 1.0; o.r = mix(0.38, 0.24, as_) + 0.10 * kir;
  } else if (id == 6u) {   // avuç: işlenmiş deri, ince tane, bükümde kırışık; tutulan yerde parlamış
    let g = tane(y * 1100.0, yakin); let g2 = vec3f(gurultu(y * 330.0), gurultu(y * 330.0 + 3.0), gurultu(y * 330.0 + 7.0)) - 0.5; o.n = normalize(n0 + g * 0.24 * yakin + g2 * 0.24 * smoothstep(3.0, 0.8, uzak)); let par = smoothstep(0.50, 0.75, kir); o.alb = mix(vec3f(0.050, 0.044, 0.038), vec3f(0.092, 0.080, 0.066), par * 0.7) * (0.75 + 0.5 * genis); o.r = mix(0.62, 0.42, par); o.f0 = 0.045;
  } else if (id == 7u) {   // elin sırtı: esnek örgü
    let u = vec2f(m.x, m.y) / 0.0011; let fw = max(fm.x, fm.y) / 0.0011; let ince = 1.0 - smoothstep(0.35, 0.9, fw); let zg = abs(fract(u.x) - 0.5) * 0.9; let il = fract(u.y + zg) - 0.5; o.n = egil(n0, dp1, dp2, du1, du2, vec2f((fract(u.x) - 0.5) * 0.7, il * 1.1) * ince); o.alb = mix(sr * 0.9 + 0.006, tk * 0.5, 0.35 * oyun) * (0.75 + 0.5 * genis) * (1.0 - 0.35 * ince * smoothstep(0.32, 0.5, abs(il))); o.r = 0.84; o.tuy = 0.55;
  } else if (id == 8u) { let g = tane(y * 1300.0, yakin); o.n = normalize(n0 + g * 0.12 * yakin); o.alb = vec3f(0.019, 0.019, 0.020) * (0.8 + 0.4 * genis) + 0.030 * smoothstep(0.55, 0.80, kir) * (0.35 + 0.65 * asin); o.r = 0.66 + 0.10 * kir - 0.08 * asin;
  } else if (id == 10u) { o.alb = vec3f(0.010, 0.011, 0.013); o.r = 0.07 + 0.10 * smoothstep(0.62, 0.85, kir); o.f0 = 0.085;   // kaplamalı koruyucu cam
  } else if (id == 11u) { let g = tane(y * 800.0, yakin); o.n = normalize(n0 + g * 0.7 * yakin); o.alb = vec3f(0.021, 0.021, 0.022) * (0.6 + 0.8 * gurultu(y * 800.0)); o.r = 0.95;
  } else { let hv = gurultu(y * 1700.0); let g = vec3f(hv, gurultu(y * 1700.0 + 3.0), gurultu(y * 1700.0 + 7.0)) - 0.5; o.n = normalize(n0 + g * 0.8 * yakin); o.alb = (sr * 0.75 + 0.004) * (0.55 + 0.9 * hv); o.r = 0.95; o.tuy = 0.5; }
  return o;
}
fn boyaKisi(v: VS, on: bool) -> Cik {
  let k = kisiler[v.no.x]; var mal = v.no.y; if (DONANIM > 0.5) { mal = 100u; } let V = normalize(K.goz - v.p); var n = select(vec3f(0.0, 1.0, 0.0), v.n * inverseSqrt(max(dot(v.n, v.n), 1e-12)), dot(v.n, v.n) > 1e-8);   // bozuk normal NaN üretmesin
  if (!on && mal == 3u) { n = -n; }
  let dp1 = dpdx(v.p); let dp2 = dpdy(v.p); let du1 = dpdx(v.uv); let du2 = dpdy(v.uv); let L = K.gunes; let ao = v.ek.x;
  let uzak = distance(v.p, K.goz);
  if (v.no.y == 4u && v.yerel.y > 0.195) { discard; }   // konçun paça içinde kalan üst ucu
  let kat = u32(v.ek.y * 8.0 + 0.5); if (mal == 3u) { let y = v.yerel; let vy = vYari(y);
    // gömleğin içi yalnız yaka, etek ve manşet ağzından görünür; başka yerde görünen ters yüz katlanmış kumaştır, çizilmez
    if (!on && kat == 0u && !(y.y > 1.44 && y.z < 0.075) && y.y > 0.94 && abs(y.x) < 0.33) { discard; }
    if (v.no.z < 4u && dot(vec3f(abs(y.x), y.yz) - vec3f(0.5032, 1.1146, 0.2132), vec3f(0.5067, -0.4819, 0.7149)) > -0.038 && abs(y.x) > 0.4 && y.y > 1.0) { discard; }   // eldiven konçunun içinde kalan kol ucu
    if (kat == 0u && v.renk < 0.5 && abs(y.x) < vy) { discard; }                                          // açık yaka
    if (kat == 1u) { let g = yakaUz(y); if ((!on && g > 0.010) || g > 0.043 + 0.014 * smoothstep(0.0, 0.08, y.z) || abs(y.x) < vy || y.y < 1.452 - 0.50 * g) { discard; } }   // yaka yaprağı, sivri uç
    if (kat == 2u && abs(y.x) < 0.3 && (y.y < select(1.395, 1.475, y.z < 0.02) || (abs(y.x) > 0.085 && y.y < 1.50) || y.y > tYaka(y) || (y.z > 0.03 && y.y < 1.50 && abs(y.x) > max(vYari(y), 0.0) + 0.016))) { discard; } }                                 // iç tişörtün bisiklet yakası
  if (mal == 0u && abs(v.yerel.x) < 0.16 && v.yerel.y > 1.38 && v.yerel.y < tYaka(v.yerel) - 0.030) { discard; }   // tişörtün altındaki deri: yaka kenarını delemez
  var s = golge(v.p, n, v.c.xy);   // atılacak pikseller elendikten sonra
  if (mal == 0u) { // ---------------- deri
    let tara = v.renk > 0.5; let td = select(textureSample(tDeri, orn, v.uv).rgb, vec3f(0.12, 0.13, 0.0), tara); let tn = select(textureSample(tDeriN, orn, v.uv).rgb, vec3f(0.50196, 0.50196, 0.3), tara); let gz = textureSample(tGozenek, orn, v.uv * 9.0).rgb; let gz2 = textureSample(tGozenek, orn, v.uv * 23.0 + 0.37).rgb; let kr = select(textureSample(tKiris, orn, v.uv).rgb, vec3f(0.50196, 0.50196, 0.0), tara);
    let yakin = smoothstep(5.0, 0.8, uzak); let gn = n; let el = step(v.yerel.y, 1.4); let e = (tn.xy - 0.50196) * 1.15 + ((gz.xy - 0.50196) * mix(0.36, 0.55, el) * (1.0 - 0.45 * tn.z) + (gz2.xy - 0.50196) * mix(0.34, 0.22, el)) * yakin + (kr.xy - 0.50196) * clamp(mix(0.34, 0.75, el) - v.ger * 3.2, 0.08 * el, 1.45) * 1.25;
    // kısa sakal fotoğrafın içinde; ayrıca çizilmez
    let kil = td.b; let bon = 1.0 - smoothstep(0.02, 0.35, td.b); n = egil(n, dp1, dp2, du1, du2, -e * mix(0.4, 1.0, bon));
    // ter: damlacıklar, eşiği terle inen hücreler
    let dam = gurultu(v.yerel * 900.0) * 0.6 + gurultu(v.yerel * 420.0) * 0.4; let damla = smoothstep(0.86 - 0.30 * k.ter, 0.92 - 0.27 * k.ter, dam) * k.ter * yakin * (1.0 - el * 0.5);
    // kan ve melanin: Beer-Lambert soğurma
    let bolge = v.ek.y; let dudak = smoothstep(0.42, 0.6, td.g); var hb = td.g * (1.0 - 0.55 * k.solgun * (1.0 - 0.35 * dudak)) + bolge * (0.34 * k.kizar + 0.030 * k.nabiz * (0.4 + k.kizar)) - 0.06 * k.solgun * bolge; hb = max(hb * (1.0 - 0.80 * v.ek.w), 0.015);
    let mor = clamp((0.975 - k.kavrama.y) * 9.0, 0.0, 1.0); let sigH = vec3f(0.36 + 1.5 * mor, 1.95, 1.72 - 0.5 * mor); let mel = td.r * (0.55 + k.ten * 8.0);
    // temel renk fotoğraftır; melanin ve kan yalnız fotoğrafın çekildiği andan farkı kadar soğurur (kızarma, solma, basınç, ten)
    var fr = textureSample(tRenk, orn, v.uv).rgb; if (tara) { fr = textureSampleGrad(tTarama, orn, v.uv, du1, du2).rgb; } let foto = pow(fr, vec3f(2.2)); var alb = foto * exp(-(mel - td.r * 1.35) * 1.55 * mix(vec3f(1.0, 1.50, 2.35), vec3f(1.12, 1.36, 1.66), smoothstep(0.15, 0.55, k.ten))) * exp(-hb * sigH + td.g * vec3f(0.36, 1.95, 1.72)); alb = mix(alb, alb * vec3f(1.05, 1.02, 0.90), 0.30 * k.solgun);
    alb *= 1.0 - kr.z * vec3f(0.10, 0.09, 0.07); alb = mix(alb, vec3f(0.030, 0.021, 0.016), kil * 0.92); alb *= mix(1.0, 0.80, (1.0 - gz.z) * yakin * 0.6);
    let nl = dot(n, L); let nlg = dot(gn, L); let nv = max(dot(n, V), 0.02); let H = normalize(L + V); let nh = max(dot(n, H), 0.0); let vh = max(dot(V, H), 0.0);
    // yayılan ışık: kırmızı en geniş sarar (ön bütünleştirilmiş saçılma yaklaşımı), ekran uzayı bulanıklığı üstüne gelir
    let sar = vec3f(0.10, 0.06, 0.05); let dif = clamp((vec3f(mix(nl, nlg, 0.35)) + sar) / kareV(1.0 + sar), vec3f(0.0), vec3f(1.0)); let gs = mix(vec3f(s), pow(vec3f(s), vec3f(0.80, 1.0, 1.06)), 0.8); let aoR = pow(vec3f(ao), vec3f(0.95, 1.0, 1.02));
    var yay = alb * (K.gunesR * dif * gs / PI + yayilan(mix(n, gn, 0.4)) * aoR);
    // ince yerlerden (kulak, burun kanadı, parmak arası) geçen ışık
    let ger = f32(on) * kare(smoothstep(0.35, 0.95, v.ek.z)) * (max(-nlg, 0.0) * 0.75 + 0.25 * pow(max(dot(V, -normalize(L + gn * 0.35)), 0.0), 3.0)); yay += K.gunesR * ger * vec3f(0.62, 0.115, 0.045) * exp(-mel * 1.2) * 0.42;
    let yag = tn.z; let islak = clamp(k.ter * 0.75 + damla, 0.0, 1.0); var r = 0.36 + 0.16 * (0.45 - yag); r = mix(r, 0.22, islak * 0.75) + el * 0.05 * (1.0 - smoothstep(0.62, 0.72, yag)) - el * 0.12 * smoothstep(0.66, 0.74, yag); let r2 = 0.68; let f0 = mix(0.028, 0.022, islak); let F = fres(f0, vh);
    var nd = n; if (damla > 0.0) { nd = normalize(n + (vec3f(gurultu(v.yerel * 900.0 + 1.3), gurultu(v.yerel * 900.0 + 5.1), gurultu(v.yerel * 900.0 + 9.7)) - 0.5) * damla * 0.9); }
    let nlp = max(dot(nd, L), 0.0); let nhd = max(dot(nd, H), 0.0); let oyuk = mix(1.0, gz.z, 0.55 * yakin); var sp = K.gunesR * s * nlp * F * (0.45 * ggx(nhd, nv, nlp + 1e-4, r) + 0.55 * ggx(nhd, nv, nlp + 1e-4, r2));
    let R = reflect(-V, nd); sp += mix(ortam(R, r2), ortam(R, r), 0.45) * ortamCarpan(vec3f(f0), 0.55, nv) * mix(1.0, ao, 0.85) * clamp(ao * 1.4 - 0.15, 0.0, 1.0); sp *= oyuk * mix(1.0, 0.35, kil);
    // şeftali tüyü: kenarda ince ışık
    sp += yayilan(gn) * alb * kare(kare(max(1.0 - nv, 0.0))) * 0.30 * ao * (1.0 - islak);
    let kok = sqrt(max(alb, vec3f(0.002))); var ck = cik(yay / kok, 1.0 - 0.06 * kil, sp, v.p); ck.renk = vec4f(sqrt(kok), 1.0); return ck;   // rengin yarısı saçılmadan önce, yarısı sonra (Jimenez)
  }
  if (mal == 1u) { // ---------------- göz
    let q = v.q; let ters = vec4f(-q.xyz, q.w); let yp = v.uv * 2.0 - 1.0; let Vy = qdon(ters, V); let ny = normalize(vec3f(yp, sqrt(max(1.0 - dot(yp, yp), 0.0)) * 1.0)); let onde = step(0.0, qdon(ters, n).z); let rr = length(yp); var nn = n;
    // kornea kırılması (n = 1.376): iris düzlemi korneanın 0.21 yarıçap gerisinde
    let kor = smoothstep(0.52, 0.44, rr) * onde; let T = refract(-Vy, mix(ny, normalize(vec3f(yp * 1.45, 0.9)), kor), 1.0 / 1.376); let dz = max(sqrt(max(1.0 - rr * rr, 0.0)) * 1.06 - 0.84, 0.0); let ip = yp + T.xy / max(-T.z, 0.35) * dz; let ir = length(ip) / 0.475; let ac = atan2(ip.y, ip.x);
    let bb = clamp(k.bebek / 12.2, 0.14, 0.68); let bozuk = 1.0 + 0.015 * sin(ac * 3.0 + k.ten * 20.0); let u = clamp((ir - bb) / (1.0 - bb), 0.0, 1.0);
    let lif = gurultu(vec3f(cos(ac) * 17.0, sin(ac) * 17.0, u * 1.8 + k.ten * 9.0)) * 0.55 + gurultu(vec3f(cos(ac) * 41.0, sin(ac) * 41.0, u * 3.0)) * 0.45; let halka = smoothstep(0.38, 0.22, abs(u - 0.26) * 2.2);
    let renk = mix(mix(vec3f(0.115, 0.20, 0.27), vec3f(0.17, 0.145, 0.06), step(0.3, fract(k.ten * 7.3))), vec3f(0.115, 0.052, 0.020), step(0.45, fract(k.ten * 3.7 + 0.35))); var iris = renk * (0.38 + 1.35 * lif * lif) + vec3f(0.20, 0.115, 0.035) * halka * 0.42 * lif; iris *= 1.0 - 0.80 * smoothstep(0.80, 1.0, ir); iris *= smoothstep(bb * bozuk - 0.025, bb * bozuk + 0.035, ir);
    let Ly = qdon(ters, L); let kos = 1.0 + 1.7 * max(dot(normalize(ip + 1e-4), -Ly.xy), 0.0) * ir;                         // korneada kırılan ışığın karşı kenarda toplanması
    let ic_ = yp.x * select(1.0, -1.0, v.yerel.x > 0.0); let dam = gurultu(vec3f(yp * 6.0, 1.0)); let damar = smoothstep(0.055, 0.0, abs(gurultu(vec3f(yp * 7.0 + dam * 1.4, 2.0 + k.ten)) - 0.5)) * smoothstep(0.55, 0.95, abs(yp.x)); var ak = vec3f(0.50, 0.45, 0.42) * mix(vec3f(1.0), vec3f(0.93, 0.50, 0.44), damar * (0.35 + 0.4 * k.kizar) + 0.22 * smoothstep(0.75, 1.0, abs(yp.x)));
    ak = mix(ak, vec3f(0.50, 0.20, 0.17), smoothstep(0.66, 0.84, ic_) * 0.85); let sinir = smoothstep(1.06, 0.93, ir) * onde; let alb = mix(ak, iris * kos, sinir); let kis = clamp(select(k.kas[0].y, k.kas[0].x, v.yerel.x > 0.0), 0.0, 1.0); let ust = 0.290 - 0.62 * kis; /* kısık gözde açıklıkla birlikte kapak gölgesi de daralır: yoksa nişan alanın gözü siyah görünür */ let kapak = smoothstep(ust + 0.05, ust - mix(0.36, 0.06, kis), yp.y + 0.10 * yp.x * yp.x) * smoothstep(-0.70, -0.34, yp.y); let go = mix(mix(0.10, 0.45, kis), 1.0, kapak) * mix(1.0, mix(0.38, 0.70, kis), smoothstep(0.42, 0.88, abs(yp.x))); let nl = max(dot(n, L) * 0.8 + 0.2, 0.0); let yay = alb * (K.gunesR * nl * s / PI + yayilan(n)) * go;
    nn = normalize(n + (vec3f(gurultu(v.p * 1500.0), gurultu(v.p * 1500.0 + 4.0), 0.5) - 0.5) * 0.010); let H = normalize(L + V); let nv = max(dot(nn, V), 0.03); let nlp = max(dot(nn, L), 0.0); let r = mix(0.16, 0.055, kor); let F = fres(0.025, max(dot(V, H), 0.0)); var sp = K.gunesR * s * nlp * F * min(ggx(max(dot(nn, H), 0.0), nv, nlp + 1e-4, r), 160.0) + ortam(reflect(-V, nn), 0.0) * fres(0.025, nv) * mix(0.25, 1.0, kapak); // gözyaşı çizgisi
    sp += vec3f(0.55) * smoothstep(0.045, 0.0, abs(yp.y + 0.47)) * 0.10 * s; return cik(yay * 0.0, 0.0, yay + sp, v.p);
  }
  if (mal == 2u) { // ---------------- saç, kaş, kirpik: çift parlamalı lif
    let T = normalize(v.yerel); let ton = fract(k.ten * 5.1); let C = mix(mix(vec3f(0.060, 0.036, 0.022), vec3f(0.098, 0.060, 0.035), ton * step(k.ten, 0.4)), vec3f(0.056, 0.038, 0.026), step(0.75, v.renk) * 0.8) * (0.62 + 0.76 * select(v.uv.x, 0.5, abs(v.renk - 0.5) < 0.1)) * (0.80 + 0.45 * v.uv.y);
    let dip = mix(ao, 1.0, 0.15); let sg = mix(0.18, 1.0, s) * dip; let nl = dot(n, L); let sar = clamp((nl + 0.45) / 1.45, 0.0, 1.0); var c = K.gunesR * sg * min(marschner(L, V, T, C), C * 1.7 + mix(0.012, 0.055, K.stil)) * clamp(nl * 2.0 + 1.0, 0.0, 1.0);
    // çoklu saçılma: teller arasında gezen ışık saçın rengini doyurur
    c += sqrt(C) * C * 1.5 * K.gunesR * sar * sg / PI + C * yayilan(n) * dip * 1.5; let Lo = normalize(T * dot(T, V) * -1.0 + (n + V * 0.4) - T * dot(T, n + V * 0.4)); c += (ortam(Lo, 0.55) * 0.05 + K.yanGuc * 0.30 * marschner(K.yan, V, T, C)) * dip; return cik(vec3f(0.0), 0.0, c, v.p);
  }
  if (mal == 8u && v.ek.y > 0.0510) { // -------- göz kapağının kenarı: et, gözyaşı eti ve yuvarla kapak arasındaki ıslak kavis
    let isl = v.renk; let et = v.ek.z; let ten = exp(-k.ten * 2.4 * vec3f(1.0, 1.42, 1.95) * (1.0 - 0.75 * isl)); var ab = mix(vec3f(0.47, 0.265, 0.205) * ten, vec3f(0.50, 0.215, 0.180), smoothstep(0.1, 0.55, isl)); ab = mix(ab, vec3f(0.52, 0.17, 0.145), et * 0.75); ab = mix(ab, vec3f(0.50, 0.42, 0.39), smoothstep(0.85, 1.0, isl) * (1.0 - et) * 0.7); ab *= 1.0 - 0.25 * k.solgun;
    let H = normalize(L + V); let nv = max(dot(n, V), 0.03); let nl = max(dot(n, L), 0.0); let rr = mix(0.42, 0.07, smoothstep(0.15, 0.7, isl)); let f0 = 0.028; let ko = mix(0.80, 0.48, smoothstep(0.2, 1.0, isl)); let c = ab * (K.gunesR * clamp((dot(n, L) + 0.25) / 1.5, 0.0, 1.0) * s / PI + yayilan(n)) * ko + K.gunesR * s * nl * fres(f0, max(dot(V, H), 0.0)) * min(ggx(max(dot(n, H), 0.0), nv, nl + 1e-4, rr), 90.0) + ortam(reflect(-V, n), rr) * fres(f0, nv) * mix(0.35, 0.9, isl); return cik(vec3f(0.0), 0.0, c, v.p);
  }
  var alb = vec3f(0.3); var r = 0.7; var met = 0.0; var tuy = 0.0; var golgelik = ao; var dis = 0.0; var f0y = 0.04;
  if (mal == 3u) { // ---------------- kumaş: çözgü/atkı dokuması, yırtılmaz ip ızgarası, kırışık tonu
    let u = v.uv * 2400.0; let fuv = abs(du1) + abs(du2); let fw = fuv * 2400.0; let ince = 1.0 - smoothstep(0.35, 0.9, max(fw.x, fw.y)); let cap = sin(u.x * PI) * sin(u.y * PI); let iz = vec2f(cos(u.x * PI) * sign(cap), cos(u.y * PI) * sign(cap)); n = egil(n, dp1, dp2, du1, du2, iz * 0.30 * ince);
    let y = v.yerel; let u2 = v.uv * 400.0; let fw2 = fuv * 400.0; let iza = max(smoothstep(0.86, 0.97, abs(fract(u2.x) * 2.0 - 1.0)), smoothstep(0.86, 0.97, abs(fract(u2.y) * 2.0 - 1.0))) * (1.0 - smoothstep(0.25, 0.7, max(fw2.x, fw2.y))); let l = fbm(y * 9.0) - 0.5; let kir = fbm(y * vec3f(38.0, 60.0, 38.0)) - 0.5;
    // orta boy kırışıklar: sırtlı gürültünün eğimi; dikiş, fermuar ve cepler aynı yükseklik alanında
    let kg = smoothstep(16.0, 4.0, uzak); if (kg > 0.0) {
      if (YUMUSAK > 0.5) { let h0 = kirisik(y, v.renk); let e = 0.0025; let gr = vec3f(kirisik(y + vec3f(e, 0.0, 0.0), v.renk) - h0, kirisik(y + vec3f(0.0, e, 0.0), v.renk) - h0, kirisik(y + vec3f(0.0, 0.0, e), v.renk) - h0) / e; n = normalize(n - (gr - n * dot(gr, n)) * kg); }
      // oyunda eğim aynı hesaptan çözümlü çıkar: alan dört kez değil bir kez hesaplanır
      else { let gr = kirisikE(y); n = normalize(n - (gr - n * dot(gr, n)) * kg); } }
    var mans = vec2f(9.0); if (v.renk < 0.5) { mans = manset(y); } let dik = max(dikis(y, v.renk), 1.0 - smoothstep(0.0006, 0.0018, mans.x)); golgelik *= 1.0 - 0.30 * dik;
    // renk: üçüncü ve birinci şahısta aynı antrasit gömlek. Takım: kol bandı, sırt ve göğüs şeridi, cırt parça; 6-18 m arasında gömlek de takım rengine döner (uzakta şerit bir pikselin altında kalır, dost/düşman yine bir bakışta seçilsin)
    let takim = mix(vec3f(0.300, 0.118, 0.036), vec3f(0.046, 0.118, 0.235), k.takim); let ceket = mix(vec3f(0.066, 0.067, 0.071), takim, 0.72 * (1.0 - K.stil) * smoothstep(6.0, 18.0, uzak)); let pan = vec3f(0.040, 0.041, 0.044); alb = mix(ceket, pan, step(0.5, v.renk)); r = 0.80; tuy = 0.60; var iz2 = iza;
    if (kat == 2u) { alb = vec3f(0.0125, 0.0125, 0.0135); let ust = tYaka(y) - y.y; let yk = 1.0 - smoothstep(0.015, 0.017, ust); alb *= 1.0 - 0.35 * yk * step(0.5, fract(v.uv.x * 420.0)) - 0.5 * (1.0 - smoothstep(0.0006, 0.0016, abs(ust - 0.016))); iz2 = 0.0; tuy = 0.35; }
    if (kat == 1u) { let g = yakaUz(y); let kn = 0.043 + 0.014 * smoothstep(0.0, 0.08, y.z) - g; golgelik *= mix(0.72, 1.0, smoothstep(0.0, 0.004, kn)); alb *= 1.0 - 0.40 * (1.0 - smoothstep(0.0006, 0.0018, abs(kn - 0.006))); }
    if (kat == 0u && v.renk < 0.5) { let kv = abs(y.x) - vYari(y); if (y.z > 0.02) { golgelik *= smoothstep(-0.004, 0.010, kv + 0.5 * step(1.55, y.y)) * 0.5 + 0.5; }
      let q = kolYer(y); if (abs(y.x) > 0.20 && q.z > 0.0 && abs(q.x - 0.016) < 0.034 && abs(q.y) < 0.030) { let hav = gurultu(y * 1400.0); alb = mix(vec3f(0.034, 0.035, 0.038), takim * 1.25, 1.0 - K.stil) * (0.70 + 0.6 * hav); iz2 = 0.0; r = 0.95; n = normalize(n + (vec3f(hav, gurultu(y * 1400.0 + 3.0), gurultu(y * 1400.0 + 7.0)) - 0.5) * 0.5); }
      if (K.stil < 0.5) { let ax = abs(y.x); let kolB = select(9.0, abs(q.x + 0.060) - 0.019, ax > 0.20); let sirt = max(abs(y.y - 1.375) - 0.021, max(ax - 0.150, y.z + 0.02)); let gogus = max(abs(y.y - 1.408) - 0.010, max(abs(ax - 0.088) - 0.046, 0.05 - y.z)); let sr = min(kolB, min(sirt, gogus)); let ic = smoothstep(0.0012, 0.0, sr); alb = mix(alb, takim * 1.35 * (0.85 + 0.3 * step(0.5, fract((v.uv.x + v.uv.y) * 900.0))), ic); iz2 *= 1.0 - ic; golgelik *= 1.0 - 0.35 * (1.0 - smoothstep(0.0, 0.0016, abs(sr + 0.0004))); }
      let dg = min(dugme(y), mans.y); if (dg < 1.25) { let ic = smoothstep(1.02, 0.94, dg); alb = mix(alb * 0.45, vec3f(0.017, 0.017, 0.018) * (1.0 - 0.7 * smoothstep(0.24, 0.14, abs(dg - 0.32))), ic); r = mix(r, 0.34, ic); tuy *= 1.0 - ic; iz2 *= 1.0 - ic; } }
    alb *= (1.0 + 0.34 * l + 0.22 * kir) * (1.0 + 0.10 * cap * ince) * (1.0 - 0.16 * iz2) * (1.0 - 0.26 * dik); r = clamp(r - 0.10 * iz2, 0.3, 1.0); alb = mix(alb, alb * vec3f(0.55, 0.53, 0.52), k.ter * smoothstep(0.55, 0.75, fbm(v.yerel * 6.0 + 3.0) + 0.35 * smoothstep(1.15, 1.42, v.yerel.y))); if (!on) { golgelik *= 0.55; if (abs(y.x) > 0.33 && y.y > 1.0) { let der = smoothstep(-0.012, -0.075, dot(vec3f(abs(y.x), y.yz) - vec3f(0.5032, 1.1146, 0.2132), vec3f(0.5067, -0.4819, 0.7149))); golgelik *= 1.0 - 0.7 * der; alb *= 1.0 - 0.8 * der; } }   // kolun içi derinleştikçe kararır
  } else if (mal == 4u) {   // bot: yağlı deri, dikişli burun ve topuk parçası, kauçuk taban, örgü bağcık
    let y = v.yerel; let yk = smoothstep(0.006, 0.003, uzak * 0.0006); let l = fbm(y * 55.0); let bag = abs(v.renk - 0.5) < 0.25; let tab = !bag && y.y < 0.0315;
    if (bag) { let o = sin(dot(y, vec3f(2600.0, 2100.0, 2600.0))) * sin(dot(y, vec3f(-2600.0, 2100.0, 2600.0))); alb = vec3f(0.030, 0.029, 0.028) * (0.8 + 0.4 * o * yk); r = 0.85; tuy = 0.4; }
    else if (tab) { let dis2 = smoothstep(0.06, 0.20, abs(fract(y.y * 95.0) - 0.5) * 2.0); alb = vec3f(0.026, 0.025, 0.024) * (0.6 + 0.4 * dis2); r = 0.82; golgelik *= 0.6 + 0.4 * dis2; }
    else {
      let gk = y * 900.0; let g = vec3f(gurultu(gk), gurultu(gk + 3.0), gurultu(gk + 7.0)) - 0.5; let g2 = vec3f(gurultu(y * 260.0), gurultu(y * 260.0 + 3.0), gurultu(y * 260.0 + 7.0)) - 0.5; n = normalize(n + g * 0.22 * yk + g2 * 0.12);
      let e1 = y.z - 0.1655; let e2 = -0.0150 - y.z + 0.25 * (y.y - 0.09); let bur = abs(abs(e1 + 0.0032) - 0.0011); let top = abs(abs(e2 + 0.0030) - 0.0011) + step(0.115, y.y); let st = step(0.42, fract((abs(y.x) + y.y) * 330.0)); let dk = (1.0 - smoothstep(0.0003, 0.0008, min(min(bur, top) + step(y.y, 0.036), abs(y.y - 0.0385)))) * st * yk;
      let par = smoothstep(0.35, 0.75, l) * 0.35 + 0.65; alb = mix(vec3f(0.036, 0.030, 0.026), vec3f(0.075, 0.060, 0.048), smoothstep(0.55, 0.85, fbm(y * 21.0 + 4.0)) * 0.6) * par; alb = mix(alb, vec3f(0.17, 0.155, 0.13), dk * 0.8);
      r = 0.44 + 0.22 * l; golgelik *= 1.0 - 0.45 * (1.0 - smoothstep(0.0004, 0.0022, min(abs(e1), abs(e2) + step(0.115, y.y)) + step(y.y, 0.036))); }
    alb = mix(alb, vec3f(0.105, 0.092, 0.075), smoothstep(0.075, 0.0, y.y) * 0.45 * smoothstep(0.30, 0.65, fbm(y * 38.0 + 9.0)));   // taban çevresinde toz
  } else if (DONANIM > 0.5) { let q = donanim(v, k, n, dp1, dp2, du1, du2, uzak); n = q.n; alb = q.alb; r = q.r; met = q.met; tuy = q.tuy; golgelik *= q.ao; if (q.f0 > 0.0) { f0y = q.f0; }
  } else if (mal == 5u) {   // silah çeliği: namlu boyunca fırçalanmış, siyah oksit; keskin köşede kaplama aşınır, altından çıplak çelik çıkar
    let l = fbm(v.yerel * 60.0); let yk = smoothstep(3.0, 0.8, uzak); let fz = (gurultu(v.yerel * vec3f(2600.0, 2600.0, 60.0)) - 0.5) * yk; let kes = (length(dpdx(v.n)) + length(dpdy(v.n))) / max(length(dp1) + length(dp2), 1e-6); let as_ = smoothstep(90.0, 420.0, kes) * smoothstep(0.36, 0.66, l);
    n = normalize(n + cross(n, alanEgim(n, dp1, dp2, dpdx(v.yerel.z), dpdy(v.yerel.z))) * fz * 0.16); alb = mix(vec3f(0.070, 0.070, 0.072) * (0.6 + v.renk), vec3f(0.36, 0.35, 0.33), as_ * 0.75) * (0.88 + 0.24 * l + 0.3 * fz); met = 0.92; r = mix(0.40 + 0.16 * l, 0.27, as_);
  } else if (mal == 6u) {   // silah polimeri: kalıp tanesi, kabzada kaymayı önleyen kabarcıklı yüzey, elin değdiği köşede parlama
    let l = gurultu(v.yerel * 900.0); let yk = smoothstep(2.2, 0.6, uzak); let kb = smoothstep(-0.012, -0.024, v.yerel.y) * smoothstep(0.045, 0.030, abs(v.yerel.z)); let kes = (length(dpdx(v.n)) + length(dpdy(v.n))) / max(length(dp1) + length(dp2), 1e-6); let as_ = smoothstep(90.0, 420.0, kes) * smoothstep(0.35, 0.70, fbm(v.yerel * 38.0));
    alb = (vec3f(0.027, 0.027, 0.028) + v.renk * 0.04) * (1.0 - 0.25 * kb * l) + 0.022 * as_; r = mix(0.54 + 0.10 * l, 0.36, as_ * 0.7); n = normalize(n + (vec3f(l, gurultu(v.yerel * 900.0 + 3.0), gurultu(v.yerel * 900.0 + 8.0)) - 0.5) * mix(0.10, 0.45 * yk + 0.10, kb));
  } else if (v.renk > 0.5) { alb = vec3f(0.34, 0.10, 0.09); r = 0.26; golgelik = ao * 0.45;   // dil
  } else {   // dişler: çene yayı boyunca tek tek taçlar, aralarında boşluk, dipte diş eti; ağzın içi karanlık
    let kes = 1.6165 + (0.151 - v.yerel.z) * 0.10; let ust = v.yerel.y > kes; let ay = atan2(v.yerel.x / 0.035, (v.yerel.z - 0.104) / 0.050); let dg = select(0.178, 0.236, ust) * (1.0 + 0.10 * abs(ay)); let u = fract(ay / dg); let kenar = min(u, 1.0 - u) * dg * 0.035;
    let boy = max(abs(v.yerel.y - kes) - 0.0025, 0.0); let et = smoothstep(0.0095, 0.0106, boy + 0.0022 * kare(2.0 * u - 1.0)); let ara = smoothstep(0.00012, 0.00055, kenar + 0.0004 * smoothstep(0.0025, 0.0060, boy));
    alb = mix(mix(mix(vec3f(0.52, 0.50, 0.46), vec3f(0.62, 0.55, 0.42), smoothstep(0.0, 0.0022, boy)), vec3f(0.54, 0.43, 0.28), smoothstep(0.003, 0.009, boy)) * mix(0.10, 1.0, ara), vec3f(0.36, 0.115, 0.105), et); n = normalize(n + vec3f(cos(ay), 0.0, -sin(ay)) * (u - 0.5) * 0.9); r = 0.24 + 0.16 * et; dis = 1.0; golgelik = ao * 0.55 * smoothstep(0.118, 0.152, v.yerel.z); s *= golgelik * 1.4; }
  let H = normalize(L + V); let nv = max(dot(n, V), 0.03); let nl = max(dot(n, L), 0.0); let f0 = mix(vec3f(f0y), alb, met); let F = f0 + (1.0 - f0) * bes(max(dot(V, H), 0.0)); let dif = alb * (1.0 - met); let nls = mix(nl, clamp((dot(n, L) + 0.5) / 2.25, 0.0, 1.0), dis); var c = dif * (K.gunesR * nls * s / PI + yayilan(n) * golgelik) + K.gunesR * nl * s * F * ggx(max(dot(n, H), 0.0), nv, nl + 1e-4, r) + ortam(reflect(-V, n), r) * ortamCarpan(f0, r, nv) * golgelik * (1.0 - 0.75 * dis);
  if (tuy > 0.0) { c += tuy * sqrt(alb) * 0.42 * (K.gunesR * nl * s * charlie(max(dot(n, H), 0.0), nv, nl, 0.42) + yayilan(n) * golgelik * pow(max(1.0 - nv, 1e-4), 3.0) * 0.5); }   // pamuk tüyü: Charlie parlaması
  return cik(vec3f(0.0), 0.0, c, v.p);
}
fn kareV(x: vec3f) -> vec3f { return x * x; }

// ------------------------------------------------------------------ ekran uzayında deri altı saçılma (iki geçiş, 13 örnek)
@group(0) @binding(8) var tYay: texture_2d<f32>;
@group(0) @binding(9) var tOz: texture_2d<f32>;
@group(0) @binding(13) var tAlb: texture_2d<f32>;
@group(0) @binding(14) var tOrt: texture_2d<f32>;
@group(0) @binding(10) var ornK: sampler;
struct TE { @builtin(position) c: vec4f, @location(0) uv: vec2f }
@vertex fn vs_tam(@builtin(vertex_index) i: u32) -> TE { let u = vec2f(f32((i << 1u) & 2u), f32(i & 2u)); return TE(vec4f(u * vec2f(2.0, -2.0) + vec2f(-1.0, 1.0), 0.0, 1.0), u); }
/// a: tam deri 0,94-1 (kıl gölgesi saçılmayı kısar). Altındaki piksel kısmen kıl ya da kenardır: karışımı zaten doğru, dokunulmaz ve komşusuna da ışık vermez.
fn sac(uv: vec2f, yon: vec2f) -> vec4f {
  let m = textureSampleLevel(tYay, ornK, uv, 0.0); if (m.a < 0.93) { return m; } let guc = 1.0 - (1.0 - m.a) * 10.0; let iz = textureSampleLevel(tOz, ornK, uv, 0.0).a; // 1 / uzaklık
  let adim = yon * K.sssEn * K.izd * 0.5 * iz * vec2f(K.ekran.y / K.ekran.x, 1.0) * guc; var top = vec3f(0.0); var ag = vec3f(0.0); let sig = vec3f(1.0, 0.42, 0.26);
  for (var i = -6; i <= 6; i++) { let x = f32(i) / 6.0; let o = x * abs(x); let w0 = exp(-kareV(vec3f(o) / (sig * 0.62)) * 0.5) * (abs(x) + 0.09); let u = uv + adim * o; let q = textureSampleLevel(tYay, ornK, u, 0.0); let d = textureSampleLevel(tOz, ornK, u, 0.0).a; let fark = abs(1.0 / max(d, 1e-3) - 1.0 / max(iz, 1e-3)); let w = w0 * (step(0.93, q.a) * exp(-kare(fark / (K.sssEn * 0.9)))); top += q.rgb * w; ag += w; }
  return vec4f(top / max(ag, vec3f(1e-4)), m.a);
}
@fragment fn fs_sacx(v: TE) -> @location(0) vec4f { return sac(v.uv, vec2f(1.0, 0.0)); }
@fragment fn fs_sacy(v: TE) -> @location(0) vec4f { return sac(v.uv, vec2f(0.0, 1.0)); }
/// Ekran uzayında görünürlük, yarım çözünürlük. r: GTAO (Jimenez 2016, iki dilim, kosinüs ağırlıklı kapalı integral), g: güneşe doğru kısa temas gölgesi, b: 1 / uzaklık (büyütürken kenar korumak için).
fn gorYer(uv: vec2f) -> vec3f { let u = 1.0 / max(textureSampleLevel(tOz, ornK, uv, 0.0).a, 1e-3); let d = vec3f((uv.x * 2.0 - 1.0) * K.ekran.x / K.ekran.y, 1.0 - uv.y * 2.0, -K.izd); return normalize(d) * u; }
fn acosH(x: f32) -> f32 { let y = abs(x); let a = (1.5707963 - 0.1565827 * y) * sqrt(max(1.0 - y, 0.0)); return select(PI - a, a, x >= 0.0); }
@fragment fn fs_ort(v: TE) -> @location(0) vec4f {
  let iz = textureSampleLevel(tOz, ornK, v.uv, 0.0).a; if (iz < 0.02) { return vec4f(1.0, 1.0, iz, 1.0); }
  let p = gorYer(v.uv); let b = 1.0 / K.ekran; let xa = gorYer(v.uv + vec2f(b.x, 0.0)) - p; let xb = p - gorYer(v.uv - vec2f(b.x, 0.0)); let ya = gorYer(v.uv - vec2f(0.0, b.y)) - p; let yb = p - gorYer(v.uv + vec2f(0.0, b.y)); let n = normalize(cross(select(xb, xa, dot(xa, xa) < dot(xb, xb)), select(yb, ya, dot(ya, ya) < dot(yb, yb)))); let V = normalize(-p);
  let ig = fract(52.9829189 * fract(dot(v.c.xy, vec2f(0.06711056, 0.00583715)))); let yar = clamp(0.35 * length(p), 0.035, 0.45); let ey = yar * K.izd * 0.5 / -p.z; let el = vec2f(K.ekran.y / K.ekran.x, 1.0) * min(ey, 0.12); var top = 0.0;
  for (var s = 0; s < 2; s++) { let fi = (f32(s) + ig) * 1.5707963; let y = vec2f(cos(fi), sin(fi)); let yd = vec3f(y, 0.0); let ok = yd - V * dot(yd, V); let ek = normalize(cross(yd, V)); let pn = n - ek * dot(n, ek); let pl = max(length(pn), 1e-4); let g = sign(dot(ok, pn)) * acosH(clamp(dot(pn, V) / pl, -1.0, 1.0)); var h = vec2f(-1.0);
    for (var t = 0; t < 4; t++) { let a = (f32(t) + fract(ig * 7.0 + 0.35)) * 0.25; let o = y * vec2f(1.0, -1.0) * el * (a * a + 0.006); let d1 = gorYer(v.uv + o) - p; let d2 = gorYer(v.uv - o) - p; let l1 = length(d1); let l2 = length(d2); let k = clamp(vec2f(2.0) - 2.0 * vec2f(l1, l2) / yar, vec2f(0.0), vec2f(1.0)); h = max(h, mix(vec2f(-1.0), vec2f(dot(d1, V) / max(l1, 1e-5), dot(d2, V) / max(l2, 1e-5)), k)); }
    let h1 = g + clamp(acosH(h.x) - g, -1.5707963, 1.5707963); let h2 = g + clamp(-acosH(h.y) - g, -1.5707963, 1.5707963); let cg = dot(pn, V) / pl; let sg = sin(g); top += pl * 0.25 * ((-cos(2.0 * h1 - g) + cg + 2.0 * h1 * sg) + (-cos(2.0 * h2 - g) + cg + 2.0 * h2 * sg)); }
  var tem = 1.0; if (K.stil < 0.5 && dot(n, K.gun.xyz) > 0.12) { let boy = clamp(0.035 * length(p), 0.02, 0.10); for (var i = 0; i < 8; i++) { let q = p + n * (0.0025 * length(p)) + K.gun.xyz * boy * (f32(i) + 0.3 + ig * 0.7) / 8.0; let e = vec2f(q.x * K.ekran.y / K.ekran.x, -q.y) * K.izd / -q.z * 0.5 + 0.5; if (any(e < vec2f(0.0)) || any(e > vec2f(1.0))) { break; } let f = length(q) - 1.0 / max(textureSampleLevel(tOz, ornK, e, 0.0).a, 1e-3); if (f > 0.0015 * length(p) && f < boy * 0.7) { tem = f32(i) / 10.0; break; } } }
  return vec4f(clamp(top * 0.5, 0.0, 1.0), tem, iz, 1.0);
}
/// Yarım çözünürlükten kenar koruyarak büyütme: 4 x 4 komşu, uzaklığı benzeyenler.
fn ortulu(uv: vec2f, iz: f32) -> vec2f { let b = 1.0 / vec2f(textureDimensions(tOrt)); let u0 = (floor(uv / b - 0.5) + 0.5) * b; var t = vec2f(0.0); var w = 1e-4; for (var y = -1; y <= 2; y++) { for (var x = -1; x <= 2; x++) { let q = textureSampleLevel(tOrt, ornK, u0 + vec2f(f32(x), f32(y)) * b, 0.0); let k = exp(-abs(q.b / max(iz, 1e-3) - 1.0) * 60.0); t += q.rg * k; w += k; } } return (t + 1e-4) / w; }
// ACES (Hill uyarlaması) + filmsi hafif karartma
fn aces(x: vec3f) -> vec3f { let a = mat3x3f(0.59719, 0.07600, 0.02840, 0.35458, 0.90834, 0.13383, 0.04823, 0.01566, 0.83777) * x; let b = (a * (a + 0.0245786) - 0.000090537) / (a * (0.983729 * a + 0.4329510) + 0.238081); return clamp(mat3x3f(1.60475, -0.10208, -0.00327, -0.53108, 1.10813, -0.07276, -0.07367, -0.00605, 1.07602) * b, vec3f(0.0), vec3f(1.0)); }
@fragment fn fs_son(v: TE) -> @location(0) vec4f {
  let a = textureSampleLevel(tYay, ornK, v.uv, 0.0); let b = textureSampleLevel(tOz, ornK, v.uv, 0.0); let q = textureSampleLevel(tAlb, ornK, v.uv, 0.0).rgb; var c = a.rgb * q * q + b.rgb;
  // hafif alan derinliği (yalnız İncele, yakın çekim): odağın arkasında kalan kulak, omuz ve fon en çok 5 piksel yumuşar; öndekinin rengi arkaya taşmaz
  if (K.stil > 0.5 && K.sssEn > 0.0) { let od = max(textureSampleLevel(tOz, ornK, vec2f(0.5), 0.0).a, 0.0); let bul = clamp((od - b.a - 0.13) * 11.0, 0.0, 5.0 * K.ekran.y / 1000.0); if (od > 1.1 && bul > 0.4) { var top = c; var ag = 1.0; let f = fract(52.9829189 * fract(dot(v.c.xy, vec2f(0.06711056, 0.00583715)))) * 6.2831853; for (var i = 0; i < 14; i++) { let h = f + f32(i) * 2.3999632; let u = v.uv + vec2f(cos(h), sin(h)) * sqrt((f32(i) + 0.5) / 14.0) * bul / K.ekran; let b1 = textureSampleLevel(tOz, ornK, u, 0.0); let q1 = textureSampleLevel(tAlb, ornK, u, 0.0).rgb; let w = clamp((od - b1.a - 0.13) * 11.0, 0.0, 1.0); top += (textureSampleLevel(tYay, ornK, u, 0.0).rgb * q1 * q1 + b1.rgb) * w; ag += w; } c = top / ag; } }
  if (K.gun.w > 0.5 && b.a > 0.02) { let o = ortulu(v.uv, b.a); c *= mix(1.0, o.x, 0.62 - 0.27 * K.stil) * mix(1.0, o.y, 0.42); } c *= K.pozlama; let e = v.uv - 0.5; c *= 1.0 - dot(e, e) * 0.35; c = aces(c); let g = select(1.055 * pow(c, vec3f(1.0 / 2.4)) - 0.055, c * 12.92, c < vec3f(0.0031308)); return vec4f(g, 1.0);
}

/// Ekrana son geçiş, ekranın kendi çözünürlüğünde: örneksiz çizimde kenar yumuşatma (FXAA), küçük çizimde keskinleştirme.
fn parl(c: vec3f) -> f32 { return dot(c, vec3f(0.299, 0.587, 0.114)); }
@fragment fn fs_ekran(v: TE) -> @location(0) vec4f {
  let b = 1.0 / vec2f(textureDimensions(tYay)); let m = textureSampleLevel(tYay, ornK, v.uv, 0.0).rgb;
  let a0 = textureSampleLevel(tYay, ornK, v.uv + vec2f(-b.x, -b.y), 0.0).rgb; let a1 = textureSampleLevel(tYay, ornK, v.uv + vec2f(b.x, -b.y), 0.0).rgb; let a2 = textureSampleLevel(tYay, ornK, v.uv + vec2f(-b.x, b.y), 0.0).rgb; let a3 = textureSampleLevel(tYay, ornK, v.uv + b, 0.0).rgb;
  let l0 = parl(a0); let l1 = parl(a1); let l2 = parl(a2); let l3 = parl(a3); let lm = parl(m); let az = min(lm, min(min(l0, l1), min(l2, l3))); let cok = max(lm, max(max(l0, l1), max(l2, l3))); var c = m;
  if (KENAR > 0.5 && cok - az > max(0.031, cok * 0.11)) {
    var y = vec2f(-((l0 + l1) - (l2 + l3)), (l0 + l2) - (l1 + l3)); let kis = max((l0 + l1 + l2 + l3) * 0.03125, 0.0078); y = clamp(y / (min(abs(y.x), abs(y.y)) + kis), vec2f(-8.0), vec2f(8.0)) * b;
    let d1 = 0.5 * (textureSampleLevel(tYay, ornK, v.uv - y / 6.0, 0.0).rgb + textureSampleLevel(tYay, ornK, v.uv + y / 6.0, 0.0).rgb); let d2 = d1 * 0.5 + 0.25 * (textureSampleLevel(tYay, ornK, v.uv - y * 0.5, 0.0).rgb + textureSampleLevel(tYay, ornK, v.uv + y * 0.5, 0.0).rgb); let ld = parl(d2); c = select(d2, d1, ld < az || ld > cok);
  } else { let ort = (a0 + a1 + a2 + a3) * 0.25; c = clamp(m + (m - ort) * 0.38, min(m, min(min(a0, a1), min(a2, a3))), max(m, max(max(a0, a1), max(a2, a3)))); }
  return vec4f(c + (karma(vec3f(v.c.xy, K.t)) - 0.5) / 255.0, 1.0);
}

// ------------------------------------------------------------------ GPU kumaşı: Verlet + Jacobi kısıtları + SDF çarpışması
struct Nokta { p: vec3f, serbest: f32, b: u32, w: u32, y: vec2i, h0: vec4i, h1: vec4i, e: vec4i }
struct Par { n: u32, yuva: u32, dt: f32, oran: f32, ceket: u32, ruzgar: f32, t: f32, gev: f32, kisi: array<vec4u, 2>, sifir: array<vec4u, 2> }
// Numaralar 20'den başlar: Safari, aynı numarayı paylaşan ikiliyi aynı adlı yerel değişken yüzünden bile reddeder.
@group(0) @binding(20) var<uniform> kumAyar: Par;
@group(0) @binding(21) var<storage, read> cPalet: array<vec4f>;
@group(0) @binding(22) var<storage, read> kapsuller: array<Kapsul>;
@group(0) @binding(23) var<storage, read> nokta: array<Nokta>;
@group(0) @binding(24) var<storage, read_write> hedefP: array<vec4f>;   // deriye bağlı yer (w: serbestlik)
@group(0) @binding(25) var<storage, read_write> eski: array<vec4f>;
@group(0) @binding(26) var<storage, read_write> kumA: array<vec4f>;
@group(0) @binding(27) var<storage, read_write> kumB: array<vec4f>;
@group(0) @binding(28) var<storage, read_write> kumN: array<vec4f>;
fn yuvaKisi(y: u32) -> u32 { return kumAyar.kisi[y >> 2u][y & 3u]; }
fn cHarman(k0: u32, b: vec4u, w: vec4f) -> Dq { var r = cPalet[(k0 + b.x) * 2u] * w.x; var d = cPalet[(k0 + b.x) * 2u + 1u] * w.x; let q0 = cPalet[(k0 + b.x) * 2u]; for (var i = 1u; i < 4u; i++) { if (w[i] > 0.0) { let q = cPalet[(k0 + b[i]) * 2u]; let s = select(w[i], -w[i], dot(q, q0) < 0.0); r += q * s; d += cPalet[(k0 + b[i]) * 2u + 1u] * s; } } let l = 1.0 / length(r); return Dq(r * l, d * l); }
/// 1) Hedefi kur, parçacığı eylemsizlikle ilerlet.
@compute @workgroup_size(64) fn kumas_ilerlet(@builtin(global_invocation_id) g: vec3u) {
  let y = g.y; let i = g.x; if (i >= kumAyar.n || y >= kumAyar.yuva) { return; } let ks = yuvaKisi(y); let s = nokta[i]; let j = y * kumAyar.n + i; if (ks == 0xffffffffu) { return; }
  let q = cHarman(ks * KEMIK, vec4u(s.b & 255u, (s.b >> 8u) & 255u, (s.b >> 16u) & 255u, s.b >> 24u), unpack4x8unorm(s.w)); let t0 = ks * KEMIK; let h = dqNokta(q, s.p + kasSis(s.p, dirsek(cPalet[(t0 + UK2_L) * 2u], cPalet[(t0 + OK1_L) * 2u]), dirsek(cPalet[(t0 + UK2_R) * 2u], cPalet[(t0 + OK1_R) * 2u]), 0.0)); let onceH = hedefP[j].xyz; var x = kumA[j].xyz; var e = eski[j].xyz; hedefP[j] = vec4f(h, s.serbest);
  if (kumAyar.sifir[y >> 2u][y & 3u] == 1u || distance(x, h) > 0.35) { kumA[j] = vec4f(h, 0.0); eski[j] = vec4f(h, 0.0); kumB[j] = vec4f(h, 0.0); return; }
  // hız: dünya hızının bir kısmı bedenden alınır (hava sürüklemesi kumaşı bedenle birlikte taşır)
  // Kumaş omuza ve kola yaslanır: her nokta kendi payının ~1/3'ünde dengelenen bir yayla bedenine bağlı (w² = g / sarkma). Hız bedene göre söner, beden yürürken kumaş geride kalmaz.
  let hb = h - onceH; let w2 = 9.81 / max(s.serbest * 0.35, 0.001); let sn = clamp(0.7 * sqrt(w2) * kumAyar.dt, 0.05, 0.75); var hz = hb + ((x - e) * kumAyar.oran - hb) * (1.0 - sn); hz *= min(1.0, 0.35 / max(length(hz), 1e-6)); let ru = vec3f(sin(kumAyar.t * 1.7 + h.x * 3.0) * 0.7 + sin(kumAyar.t * 4.3 + h.y * 9.0) * 0.3, 0.0, cos(kumAyar.t * 1.3 + h.z * 3.0)) * kumAyar.ruzgar;
  eski[j] = vec4f(x, 0.0); x += hz + (vec3f(0.0, -9.81, 0.0) + ru) * kumAyar.dt * kumAyar.dt; x += (h - x) * min(w2 * kumAyar.dt * kumAyar.dt, 0.85); kumA[j] = vec4f(x, 0.0);
}
fn sdf(p: vec3f, k: Kapsul) -> vec4f { let e = k.b - k.a; let t = clamp(dot(p - k.a, e) / max(dot(e, e), 1e-8), 0.0, 1.0); let r = p - k.a - e * t; let l = max(length(r), 1e-5); return vec4f(r / l, l - mix(k.ra, k.rb, t)); }
/// 2) Uzunluk, çapraz (kesme) ve eğilme kısıtları; ardından beden mesafesi sınırı ve kapsül SDF'i.
@compute @workgroup_size(64) fn kumas_coz(@builtin(global_invocation_id) g: vec3u) {
  let y = g.y; let i = g.x; if (i >= kumAyar.n || y >= kumAyar.yuva) { return; } let ks = yuvaKisi(y); if (ks == 0xffffffffu) { return; } let t0 = y * kumAyar.n; let j = t0 + i; let s = nokta[i]; var x = kumA[j].xyz; var d = vec3f(0.0); var w = 0.0;
  for (var m = 0u; m < 8u; m++) { let k = select(s.h1[m & 3u], s.h0[m & 3u], m < 4u); if (k < 0) { continue; } let r = distance(s.p, nokta[k].p); let e = kumA[t0 + u32(k)].xyz - x; let l = max(length(e), 1e-6); let gs = select(1.0, 0.45, (m & 1u) == 1u); d += e * ((l - r) / l) * 0.5 * gs; w += gs; }
  for (var m = 0u; m < 4u; m++) { let k = s.e[m]; if (k < 0) { continue; } let r = distance(s.p, nokta[k].p); let e = kumA[t0 + u32(k)].xyz - x; let l = max(length(e), 1e-6); d += e * (min(l - r, 0.0) / l) * 0.5 * 0.18; w += 0.18; }
  x += d / max(w, 1.0) * kumAyar.gev; let h = hedefP[j].xyz; let f = x - h; let l = length(f); if (l > s.serbest) { x = h + f * (s.serbest / l); }
  // hangi kapsüller: gövde + kalça + uzuvlar; dinlenmede zaten içinde olan noktada derinlik korunur
  let pay = select(0.006, 0.020, i < kumAyar.ceket); for (var m = 1u; m < 16u; m++) { if (m == 12u || m == 15u) { continue; } let c = kapsuller[ks * 16u + m]; let q = sdf(x, c); if (q.w < pay) { let q0 = sdf(h, c).w; let hd = min(pay, q0); if (q.w < hd) { x += q.xyz * (hd - q.w); } } } kumB[j] = vec4f(x, 0.0);
}
/// 3) Halka üçgenlerinden köşe normali.
@compute @workgroup_size(64) fn kumas_normal(@builtin(global_invocation_id) g: vec3u) {
  let y = g.y; let i = g.x; if (i >= kumAyar.n || y >= kumAyar.yuva) { return; } if (yuvaKisi(y) == 0xffffffffu) { return; } let t0 = y * kumAyar.n; let s = nokta[i]; let x = kumA[t0 + i].xyz; var n = vec3f(0.0); let kapali = s.h1.w >= 0;
  for (var m = 0u; m < 8u; m++) { let a = select(s.h1[m & 3u], s.h0[m & 3u], m < 4u); let m2 = (m + 1u) & 7u; if (m == 7u && !kapali) { break; } let b = select(s.h1[m2 & 3u], s.h0[m2 & 3u], m2 < 4u); if (a < 0 || b < 0) { continue; } n += cross(kumA[t0 + u32(a)].xyz - x, kumA[t0 + u32(b)].xyz - x); } kumN[t0 + i] = vec4f(n / max(length(n), 1e-9), 0.0);
}
