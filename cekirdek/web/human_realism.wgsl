// İnsan gölgelendiricisi: ikili dördey deri bağlama, yüz kasları, sakkad, parmak ucu ezilmesi, melanin/kan modeli,
// iki loblu deri parlaması, ekran uzayında deri altı saçılma, kırılmalı iris ve GPU'da Verlet kumaş (SDF çarpışmalı).
const PI = 3.14159265;
const KEMIK = 80u;
override KENAR: f32 = 0.0;   // 1: örneksiz çizim (ince teller nokta nokta kalır, kenarlar son geçişte yumuşar)
const EL_L0 = 19u; const EL_L1 = 39u; const EL_R0 = 51u; const EL_R1 = 71u;   // el kemikleri (iskelet.rs sırası)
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
}
struct Kisi {
  yer: vec3f, kumas: f32,
  sakkad: vec4f,
  sakkadT: f32, bebek: f32, ten: f32, takim: f32,
  kizar: f32, solgun: f32, ter: f32, nabiz: f32,
  kas: array<vec4f, 4>,
  kavrama: vec4f,
  silah: vec4f,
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
  let mikro = vec2f(sin(K.t * 83.0 + k.ten * 40.0), cos(K.t * 71.0)) * 0.00018;   // sabit bakışta bile süren göz titremesi
  return k.sakkad.xy + e * (s + as_) + mikro;
}

struct KG { @location(0) p: vec3f, @location(1) n: vec4f, @location(2) uv: vec2f, @location(3) b: vec4u, @location(4) w: vec4f, @location(5) m: vec4u, @location(6) mor: u32, @location(7) kum: i32, @builtin(instance_index) i: u32 }
struct VS {
  @builtin(position) c: vec4f, @location(0) p: vec3f, @location(1) n: vec3f, @location(2) uv: vec2f, @location(3) yerel: vec3f,
  @location(4) ek: vec4f,                                  // ao, kızarma bölgesi, incelik, solma (parmak basıncı)
  @location(5) @interpolate(flat) no: vec2u,               // kişi, malzeme
  @location(6) @interpolate(flat) q: vec4f,                // göz takımı
  @location(7) renk: f32,
}
struct Son { p: vec3f, n: vec3f, solma: f32, q: vec4f, gizle: bool }
fn bagla(g: KG, no: u32) -> Son {
  let k = kisiler[no]; let mal = g.m.x; var p = g.p; var o: Son; o.q = vec4f(0, 0, 0, 1); o.solma = 0.0; var n = g.n.xyz;
  let say = g.mor & 31u; let bas = g.mor >> 5u;
  for (var j = 0u; j < say; j++) { let d = kasFark[bas + j]; let m = bitcast<u32>(d.w); p += d.xyz * k.kas[m >> 2u][m & 3u]; }
  let q = harman(no * KEMIK, g.b, g.w);
  if (mal == 1u) {                                          // göz: kendi merkezinde döner
    let mer = select(vec3f(-0.03018, 1.68896, 0.13427), vec3f(0.03018, 1.68896, 0.13427), g.p.x > 0.0);
    let b = sakkad(k); let y = vec4f(0.0, sin(b.x * 0.5), 0.0, cos(b.x * 0.5)); let x = vec4f(-sin(b.y * 0.5), 0.0, 0.0, cos(b.y * 0.5)); let d = qmul(y, x); p = mer + qdon(d, p - mer); n = qdon(d, n); o.q = qmul(q.r, d);
  }
  o.p = dqNokta(q, p); o.n = qdon(q.r, n); o.gizle = k.kavrama.w > 0.5 && g.b.x >= BAS0 && g.b.x < BAS1 && mal != 3u;
  if (mal == 3u && g.kum >= 0 && k.kumas >= 0.0) { let i = u32(k.kumas) * u32(K.kumasN) + u32(g.kum); o.p = kumasP[i].xyz; o.n = kumasNor[i].xyz; }
  let el = (g.b.x >= EL_L0 && g.b.x < EL_L1) || (g.b.x >= EL_R0 && g.b.x < EL_R1);
  if (mal == 0u && el) {                                    // yumuşak doku: yüzeye giren deri yüzeye yaslanır, basınçla solar
    for (var j = 0u; j < 3u; j++) { let c = kavramalar[no * 3u + j]; if (c.ra <= 0.0) { continue; } let e = c.b - c.a; let t = clamp(dot(o.p - c.a, e) / dot(e, e), 0.0, 1.0); let r = o.p - c.a - e * t; let l = length(r); let d = l - c.ra; if (d < 0.0008 && l > 1e-5) { let y = r / l; o.p += y * (0.0008 - max(d, -0.009)); o.solma = max(o.solma, smoothstep(0.0008, -0.0035, d) * clamp(k.kavrama.x / 25.0, 0.3, 1.0)); } }
  }
  return o;
}
@vertex fn vs(g: KG) -> VS {
  let no = liste[g.i]; let s = bagla(g, no); var o: VS; o.c = K.vp * vec4f(s.p, 1.0); if (s.gizle) { o.c = vec4f(0.0, 0.0, -2.0, 1.0); }
  o.p = s.p; o.n = s.n; o.uv = g.uv; o.yerel = g.p; o.ek = vec4f(g.n.w, f32(g.m.y) / 255.0, f32(g.m.z) / 255.0, s.solma); o.no = vec2u(no, g.m.x); o.q = s.q; o.renk = f32(g.m.w) / 255.0; return o;
}
@vertex fn vs_golge(g: KG) -> @builtin(position) vec4f { let s = bagla(g, liste[g.i]); return K.isikvp * vec4f(s.p + s.n * 0.002, 1.0); }

// ------------------------------------------------------------------ ışık
const POI = array<vec2f, 12>(vec2f(-0.326, -0.406), vec2f(-0.840, -0.074), vec2f(-0.696, 0.457), vec2f(-0.203, 0.621), vec2f(0.962, -0.195), vec2f(0.473, -0.480), vec2f(0.519, 0.767), vec2f(0.185, -0.893), vec2f(0.507, 0.064), vec2f(0.896, 0.412), vec2f(-0.322, -0.933), vec2f(-0.792, -0.598));
fn golge(p: vec3f, n: vec3f, piksel: vec2f) -> f32 {
  if (K.golgeAcik < 0.5) { return 1.0; }
  let q = K.isikvp * vec4f(p + n * 0.006, 1.0); let u = q.xy * vec2f(0.5, -0.5) + 0.5; if (any(u < vec2f(0.0)) || any(u > vec2f(1.0)) || q.z > 1.0) { return 1.0; }
  let f = fract(52.9829189 * fract(dot(piksel, vec2f(0.06711056, 0.00583715)))) * 6.2831853; let r = mat2x2f(cos(f), sin(f), -sin(f), cos(f)); let en = 2.2 / f32(textureDimensions(tGolge).x); var s = 0.0;
  // önce dört dış örnek: hepsi aynıysa kenar yoktur, kalan sekizine gerek kalmaz
  for (var i = 8; i < 12; i++) { s += textureSampleCompareLevel(tGolge, ornGolge, u + r * POI[i] * en, q.z - 0.0006); } if (s < 0.001 || s > 3.999) { return s * 0.25; }
  for (var i = 0; i < 8; i++) { s += textureSampleCompareLevel(tGolge, ornGolge, u + r * POI[i] * en, q.z - 0.0006); } return s / 12.0;
}
/// Çözümlü ortam: gök, ufuk, yer ve yan pencere. puruz büyüdükçe yumuşar.
fn ortam(d: vec3f, puruz: f32) -> vec3f {
  let y = d.y; let u = 0.06 + puruz * 0.55; let gok = mix(K.gokU * 0.75 + vec3f(0.10), K.gokU, smoothstep(0.0, 0.8, y)); var c = mix(K.gokA, gok, smoothstep(-u, u, y));
  let g = max(dot(d, K.yan), 0.0); let kes = mix(0.955, 0.55, puruz); c += vec3f(1.0, 0.965, 0.92) * K.yanGuc * smoothstep(kes, mix(0.975, 1.0, puruz), g) * mix(1.0, 0.28, puruz); return c;
}
fn yayilan(n: vec3f) -> vec3f { let a = mix(K.gokA, K.gokU, n.y * 0.5 + 0.5); return a + vec3f(1.0, 0.965, 0.92) * K.yanGuc * 0.16 * kare(max(dot(n, K.yan) * 0.5 + 0.5, 0.0)); }
fn ggx(nh: f32, nv: f32, nl: f32, r: f32) -> f32 { let a = r * r; let a2 = a * a; let d = nh * nh * (a2 - 1.0) + 1.0; let v = 0.5 / (nl * sqrt(nv * nv * (1.0 - a2) + a2) + nv * sqrt(nl * nl * (1.0 - a2) + a2) + 1e-5); return a2 / (PI * d * d) * v; }
/// (1 - c)^5. c yuvarlamayla 1'i aşabilir; eksi sayının pow'u gerçek ekran kartında NaN verir, saçılma onu leke olarak yayar.
fn bes(c: f32) -> f32 { let x = clamp(1.0 - c, 0.0, 1.0); let y = x * x; return y * y * x; }
fn fres(f0: f32, c: f32) -> f32 { return f0 + (1.0 - f0) * bes(c); }
fn ortamCarpan(f0: vec3f, r: f32, nv: f32) -> vec3f { let c = r * vec4f(-1.0, -0.0275, -0.572, 0.022) + vec4f(1.0, 0.0425, 1.04, -0.04); let a = min(c.x * c.x, exp2(-9.28 * nv)) * c.x + c.y; let ab = vec2f(-1.04, 1.04) * a + c.zw; return f0 * ab.x + ab.y; }

struct Cik { @location(0) yay: vec4f, @location(1) oz: vec4f }
fn cik(yay: vec3f, sss: f32, oz: vec3f, p: vec3f) -> Cik { return Cik(vec4f(clamp(yay, vec3f(0.0), vec3f(400.0)), sss), vec4f(clamp(oz, vec3f(0.0), vec3f(400.0)), 1.0 / max(distance(p, K.goz), 0.05))); }
/// Doku türevlerinden teğet takım: köşe teğeti taşımaya gerek yok.
fn egil(n: vec3f, dp1: vec3f, dp2: vec3f, du1: vec2f, du2: vec2f, e: vec2f) -> vec3f { let a = cross(dp2, n); let b = cross(n, dp1); let t = a * du1.x + b * du2.x; let c = a * du1.y + b * du2.y; let m = max(dot(t, t), dot(c, c)); if (m < 1e-20) { return n; } let k = inverseSqrt(m); return normalize(n + (t * e.x + c * e.y) * k); }

/// Dikiş çizgileri: fermuar, göğüs cepleri, omuz robası; pantolonda yan cep. 0-1.
fn kutuS(p: vec2f, m: vec2f, b: vec2f) -> f32 { let d = abs(p - m) - b; return length(max(d, vec2f(0.0))) + min(max(d.x, d.y), 0.0); }
fn dikis(y: vec3f, pan: f32) -> f32 { let ax = abs(y.x); var d = 1.0;
  if (pan < 0.5) { if (y.z > 0.05 && ax < 0.17) { d = min(abs(ax - 0.011), abs(kutuS(vec2f(ax, y.y), vec2f(0.088, 1.325), vec2f(0.048, 0.062)))); if (abs(ax - 0.088) < 0.048) { d = min(d, abs(y.y - 1.352)); } } d = min(d, abs(ax - 0.178 - 0.25 * (1.38 - y.y) * step(y.y, 1.38)) + step(y.y, 1.22)); }
  else { if (ax > 0.13) { d = abs(kutuS(vec2f(y.z, y.y), vec2f(0.012, 0.61), vec2f(0.070, 0.085))); if (abs(y.z - 0.012) < 0.07) { d = min(d, abs(y.y - 0.655)); } } d = min(d, abs(y.z - 0.005) + step(y.y, 0.70) * step(0.525, y.y) + step(ax, 0.10)); }
  return 1.0 - smoothstep(0.0008, 0.0030, d); }
/// Kumaşın orta ölçekli yüksekliği (metre).
fn kirisik(y: vec3f, pan: f32) -> f32 { let b = gurultu(y * 7.0) * 2.0; let a = 1.0 - abs(gurultu(vec3f(y.x * 13.0, y.y * 30.0 + b * 3.0 + y.x * 9.0, y.z * 13.0)) * 2.0 - 1.0); let c = 1.0 - abs(gurultu(vec3f(y.x * 30.0 + b, y.y * 17.0 - y.z * 14.0, y.z * 30.0) + 5.0) * 2.0 - 1.0); return a * a * 0.0042 + c * c * 0.0022 - dikis(y, pan) * 0.0011; }

@fragment fn fs(v: VS, @builtin(front_facing) on: bool) -> Cik {
  let k = kisiler[v.no.x]; let mal = v.no.y; let V = normalize(K.goz - v.p); var n = normalize(v.n); if (!on && (mal == 3u || mal == 2u)) { n = -n; }
  let dp1 = dpdx(v.p); let dp2 = dpdy(v.p); let du1 = dpdx(v.uv); let du2 = dpdy(v.uv); let L = K.gunes; let ao = v.ek.x;
  // dokular dallanmadan önce okunur (türev kuralı)
  let td = textureSample(tDeri, orn, v.uv).rgb; let tn = textureSample(tDeriN, orn, v.uv).rgb; let gz = textureSample(tGozenek, orn, v.uv * 9.0).rgb; let gz2 = textureSample(tGozenek, orn, v.uv * 23.0 + 0.37).rgb;
  var s = golge(v.p, n, v.c.xy); let uzak = distance(v.p, K.goz);
  if (mal == 3u && v.renk > 0.5 && v.yerel.y > 0.925) { discard; }          // ceketin altında kalan pantolon kuşağı
  if (KENAR > 0.5 && mal == 2u && v.renk < 0.9 && v.yerel.y < 1.655) { discard; } // sakal telleri
  if (mal == 0u) { // ---------------- deri
    let yakin = smoothstep(5.0, 0.8, uzak); let gn = n; let el = step(v.yerel.y, 1.4); let e = (tn.xy - 0.50196) * 1.15 + (gz.xy - 0.50196) * 0.85 * yakin * (1.0 - 0.45 * tn.z) + (gz2.xy - 0.50196) * 0.30 * yakin;
    var kil = td.b; let bon = 1.0 - smoothstep(0.02, 0.35, kil); n = egil(n, dp1, dp2, du1, du2, -e * mix(0.4, 1.0, bon));
    // ter: damlacıklar, eşiği terle inen hücreler
    let dam = gurultu(v.yerel * 900.0) * 0.6 + gurultu(v.yerel * 420.0) * 0.4; let damla = smoothstep(0.86 - 0.30 * k.ter, 0.92 - 0.27 * k.ter, dam) * k.ter * yakin * (1.0 - el * 0.5);
    // kan ve melanin: Beer-Lambert soğurma
    let bolge = v.ek.y; let dudak = smoothstep(0.42, 0.6, td.g); var hb = td.g * (1.0 - 0.55 * k.solgun * (1.0 - 0.35 * dudak)) + bolge * (0.34 * k.kizar + 0.030 * k.nabiz * (0.4 + k.kizar)) - 0.06 * k.solgun * bolge; hb = max(hb * (1.0 - 0.80 * v.ek.w), 0.015);
    let mor = clamp((0.975 - k.kavrama.y) * 9.0, 0.0, 1.0); let sigH = vec3f(0.36 + 1.5 * mor, 1.95, 1.72 - 0.5 * mor); let mel = td.r * (0.55 + k.ten * 8.0);
    var alb = vec3f(0.80, 0.665, 0.60) * exp(-mel * 1.55 * vec3f(1.0, 1.52, 2.75)) * exp(-hb * sigH); alb = mix(alb, alb * vec3f(1.05, 1.02, 0.90), 0.30 * k.solgun);
    alb = mix(alb, vec3f(0.030, 0.021, 0.016), kil * mix(0.92, 0.70, smoothstep(0.9, 3.0, uzak) * 0.0)); alb *= mix(1.0, 0.80, (1.0 - gz.z) * yakin * 0.6);
    let nl = dot(n, L); let nlg = dot(gn, L); let nv = max(dot(n, V), 0.02); let H = normalize(L + V); let nh = max(dot(n, H), 0.0); let vh = max(dot(V, H), 0.0);
    // yayılan ışık: kırmızı en geniş sarar (ön bütünleştirilmiş saçılma yaklaşımı), ekran uzayı bulanıklığı üstüne gelir
    let sar = vec3f(0.15, 0.06, 0.04); let dif = clamp((vec3f(mix(nl, nlg, 0.35)) + sar) / kareV(1.0 + sar), vec3f(0.0), vec3f(1.0)); let gs = mix(vec3f(s), pow(vec3f(s), vec3f(0.80, 1.0, 1.06)), 0.8); let aoR = pow(vec3f(ao), vec3f(0.95, 1.0, 1.02));
    var yay = alb * (K.gunesR * dif * gs / PI + yayilan(mix(n, gn, 0.4)) * aoR);
    // ince yerlerden (kulak, burun kanadı, parmak arası) geçen ışık
    let ger = v.ek.z * v.ek.z * (max(-nlg, 0.0) * 0.75 + 0.25 * pow(max(dot(V, -normalize(L + gn * 0.35)), 0.0), 3.0)); yay += K.gunesR * ger * vec3f(0.62, 0.115, 0.045) * exp(-mel * 1.2) * 0.42;
    let yag = tn.z; let islak = clamp(k.ter * 0.75 + damla, 0.0, 1.0); var r = mix(0.60, 0.36, yag); r = mix(r, 0.24, islak * 0.75) + el * 0.06; let f0 = mix(0.028, 0.022, islak); let F = fres(f0, vh);
    var nd = n; if (damla > 0.0) { nd = normalize(n + (vec3f(gurultu(v.yerel * 900.0 + 1.3), gurultu(v.yerel * 900.0 + 5.1), gurultu(v.yerel * 900.0 + 9.7)) - 0.5) * damla * 0.9); }
    let nlp = max(dot(nd, L), 0.0); let nhd = max(dot(nd, H), 0.0); let oyuk = mix(1.0, gz.z, 0.55 * yakin); var sp = K.gunesR * s * nlp * F * (0.72 * ggx(nhd, nv, nlp + 1e-4, r) + 0.28 * ggx(nhd, nv, nlp + 1e-4, min(r * 1.75, 0.95)));
    let R = reflect(-V, nd); sp += ortam(R, r) * ortamCarpan(vec3f(f0), r, nv) * mix(1.0, ao, 0.85) * clamp(ao * 1.4 - 0.15, 0.0, 1.0); sp *= oyuk * mix(1.0, 0.35, kil);
    // şeftali tüyü: kenarda ince ışık
    sp += yayilan(gn) * alb * kare(kare(max(1.0 - nv, 0.0))) * 0.30 * ao * (1.0 - islak);
    return cik(yay, 1.0 - 0.6 * kil, sp, v.p);
  }
  if (mal == 1u) { // ---------------- göz
    let q = v.q; let ters = vec4f(-q.xyz, q.w); let yp = v.uv * 2.0 - 1.0; let Vy = qdon(ters, V); let ny = normalize(vec3f(yp, sqrt(max(1.0 - dot(yp, yp), 0.0)) * 1.0)); let onde = step(0.0, qdon(ters, n).z); let rr = length(yp); var nn = n;
    // kornea kırılması (1.336): iris düzlemi korneanın 0.21 yarıçap gerisinde
    let kor = smoothstep(0.52, 0.44, rr) * onde; let T = refract(-Vy, mix(ny, normalize(vec3f(yp * 1.45, 0.9)), kor), 1.0 / 1.336); let dz = max(sqrt(max(1.0 - rr * rr, 0.0)) * 1.06 - 0.84, 0.0); let ip = yp + T.xy / max(-T.z, 0.35) * dz; let ir = length(ip) / 0.475; let ac = atan2(ip.y, ip.x);
    let bb = clamp(k.bebek / 12.2, 0.14, 0.68); let bozuk = 1.0 + 0.015 * sin(ac * 3.0 + k.ten * 20.0); let u = clamp((ir - bb) / (1.0 - bb), 0.0, 1.0);
    let lif = gurultu(vec3f(cos(ac) * 17.0, sin(ac) * 17.0, u * 1.8 + k.ten * 9.0)) * 0.55 + gurultu(vec3f(cos(ac) * 41.0, sin(ac) * 41.0, u * 3.0)) * 0.45; let halka = smoothstep(0.38, 0.22, abs(u - 0.26) * 2.2);
    let renk = mix(mix(vec3f(0.115, 0.20, 0.27), vec3f(0.17, 0.145, 0.06), step(0.3, fract(k.ten * 7.3))), vec3f(0.115, 0.052, 0.020), step(0.45, fract(k.ten * 3.7 + 0.35))); var iris = renk * (0.38 + 1.35 * lif * lif) + vec3f(0.20, 0.115, 0.035) * halka * 0.42 * lif; iris *= 1.0 - 0.80 * smoothstep(0.80, 1.0, ir); iris *= smoothstep(bb * bozuk - 0.025, bb * bozuk + 0.035, ir);
    let Ly = qdon(ters, L); let kos = 1.0 + 1.7 * max(dot(normalize(ip + 1e-4), -Ly.xy), 0.0) * ir;                         // korneada kırılan ışığın karşı kenarda toplanması
    let dam = gurultu(vec3f(yp * 6.0, 1.0)); let damar = smoothstep(0.055, 0.0, abs(gurultu(vec3f(yp * 7.0 + dam * 1.4, 2.0 + k.ten)) - 0.5)) * smoothstep(0.55, 0.95, abs(yp.x)); var ak = vec3f(0.56, 0.50, 0.465) * mix(vec3f(1.0), vec3f(0.93, 0.50, 0.44), damar * (0.35 + 0.4 * k.kizar) + 0.22 * smoothstep(0.75, 1.0, abs(yp.x)));
    let sinir = smoothstep(1.06, 0.93, ir) * onde; let alb = mix(ak, iris * kos, sinir); let kapak = smoothstep(0.62, 0.10, yp.y) * smoothstep(-0.80, -0.30, yp.y); let go = mix(0.22, 1.0, kapak) * mix(1.0, 0.55, smoothstep(0.55, 0.95, abs(yp.x))); let nl = max(dot(n, L) * 0.8 + 0.2, 0.0); let yay = alb * (K.gunesR * nl * s / PI + yayilan(n)) * go;
    nn = normalize(n + (vec3f(gurultu(v.p * 1500.0), gurultu(v.p * 1500.0 + 4.0), 0.5) - 0.5) * 0.010); let H = normalize(L + V); let nv = max(dot(nn, V), 0.03); let nlp = max(dot(nn, L), 0.0); let r = mix(0.16, 0.055, kor); let F = fres(0.026, max(dot(V, H), 0.0)); var sp = K.gunesR * s * nlp * F * min(ggx(max(dot(nn, H), 0.0), nv, nlp + 1e-4, r), 160.0) + (ortam(reflect(-V, nn), 0.03) + vec3f(1.0, 0.97, 0.93) * K.yanGuc * 7.0 * smoothstep(0.90, 0.93, dot(reflect(-V, nn), K.yan)) + vec3f(1.0, 0.98, 0.95) * (1.0 - K.stil) * 2.0 * smoothstep(0.25, 0.7, reflect(-V, nn).y)) * fres(0.026, nv) * mix(0.25, 1.0, kapak); // gözyaşı çizgisi
    sp += vec3f(0.55) * smoothstep(0.045, 0.0, abs(yp.y + 0.47)) * 0.10 * s; return cik(yay * 0.0, 0.0, yay + sp, v.p);
  }
  if (mal == 2u) { // ---------------- saç, kaş, kirpik: çift parlamalı lif
    let a = dp1 * du2.x - dp2 * du1.x; let T = normalize(select(a, vec3f(0.0, 1.0, 0.01), dot(a, a) < 1e-24)); let H = normalize(L + V); let th = dot(T, H); let par = sqrt(max(1.0 - th * th, 0.0)); let ton = fract(k.ten * 5.1); let renk = mix(mix(vec3f(0.018, 0.012, 0.009), vec3f(0.075, 0.042, 0.020), ton * step(k.ten, 0.4)), vec3f(0.012, 0.009, 0.008), step(0.5, v.renk) * 0.6) * (0.75 + 0.5 * v.uv.x); let nl = dot(n, L); let g = clamp(nl * 0.75 + 0.25, 0.0, 1.0); let sg = mix(0.45, 1.0, s); let oz = renk * (K.gunesR * g * sg / PI * 1.6 + yayilan(n) * ao * 1.1) + K.gunesR * sg * g * (vec3f(0.030) * pow(par, 90.0) + renk * 0.9 * pow(par, 22.0)) * 0.45 + ortam(reflect(-V, n), 0.7) * 0.012 * ao; return cik(vec3f(0.0), 0.0, oz, v.p);
  }
  var alb = vec3f(0.3); var r = 0.7; var met = 0.0; var tuy = 0.0; var golgelik = ao;
  if (mal == 3u) { // ---------------- kumaş: çözgü/atkı dokuması, yırtılmaz ip ızgarası, kırışık tonu
    let u = v.uv * vec2f(1300.0, 2400.0); let fuv = abs(du1) + abs(du2); let fw = fuv * vec2f(1300.0, 2400.0); let ince = 1.0 - smoothstep(0.35, 0.9, max(fw.x, fw.y)); let cap = sin(u.x * PI) * sin(u.y * PI); let iz = vec2f(cos(u.x * PI) * sign(cap), cos(u.y * PI) * sign(cap)); n = egil(n, dp1, dp2, du1, du2, iz * 0.30 * ince);
    let y = v.yerel; let u2 = v.uv * vec2f(170.0, 340.0); let fw2 = fuv * vec2f(170.0, 340.0); let iza = max(smoothstep(0.86, 0.97, abs(fract(u2.x) * 2.0 - 1.0)), smoothstep(0.86, 0.97, abs(fract(u2.y) * 2.0 - 1.0))) * (1.0 - smoothstep(0.25, 0.7, max(fw2.x, fw2.y))); let l = fbm(y * 9.0) - 0.5; let kir = fbm(y * vec3f(38.0, 60.0, 38.0)) - 0.5;
    // orta boy kırışıklar: sırtlı gürültünün eğimi; dikiş, fermuar ve cepler aynı yükseklik alanında
    let h0 = kirisik(y, v.renk); let e = 0.0025; let gr = vec3f(kirisik(y + vec3f(e, 0.0, 0.0), v.renk) - h0, kirisik(y + vec3f(0.0, e, 0.0), v.renk) - h0, kirisik(y + vec3f(0.0, 0.0, e), v.renk) - h0) / e; n = normalize(n - (gr - n * dot(gr, n)) * smoothstep(16.0, 4.0, uzak)); let dik = dikis(y, v.renk); golgelik *= 1.0 - 0.45 * dik;
    let ceket = mix(vec3f(0.235, 0.100, 0.038), vec3f(0.052, 0.112, 0.200), k.takim); let pan = vec3f(0.088, 0.080, 0.064); alb = mix(ceket, pan, step(0.5, v.renk)) * (1.0 + 0.34 * l + 0.22 * kir) * (1.0 + 0.10 * cap * ince) * (1.0 - 0.13 * iza) * (1.0 - 0.38 * dik); alb = mix(alb, alb * vec3f(0.55, 0.53, 0.52), k.ter * smoothstep(0.55, 0.75, fbm(v.yerel * 6.0 + 3.0) + 0.35 * smoothstep(1.15, 1.42, v.yerel.y))); r = 0.86; tuy = 0.55; if (!on) { golgelik *= 0.35; }
  } else if (mal == 4u) { let l = fbm(v.yerel * 55.0); alb = mix(vec3f(0.060, 0.042, 0.028), vec3f(0.018, 0.016, 0.015), v.renk) * (0.7 + 0.6 * l); alb = mix(alb, vec3f(0.15, 0.125, 0.095), smoothstep(0.12, 0.0, v.yerel.y) * 0.45 * smoothstep(0.35, 0.7, l)); r = 0.55 + 0.25 * l; n = normalize(n + (vec3f(gurultu(v.yerel * 260.0), gurultu(v.yerel * 260.0 + 3.0), gurultu(v.yerel * 260.0 + 7.0)) - 0.5) * 0.14);
  } else if (mal == 5u) { let l = fbm(v.yerel * 60.0); alb = vec3f(0.34, 0.345, 0.36) * (0.6 + v.renk) * (0.85 + 0.3 * l); met = 0.85; r = 0.34 + 0.18 * l;
  } else if (mal == 6u) { let l = gurultu(v.yerel * 900.0); alb = vec3f(0.036, 0.037, 0.038) + v.renk * 0.07; r = 0.52 + 0.10 * l; n = normalize(n + (vec3f(l, gurultu(v.yerel * 900.0 + 3.0), gurultu(v.yerel * 900.0 + 8.0)) - 0.5) * 0.10);
  } else if (v.renk > 0.5) { alb = vec3f(0.34, 0.10, 0.09); r = 0.26; golgelik = ao * 0.45;   // dil
  } else {   // dişler: çene yayı boyunca tek tek taçlar, aralarında boşluk, dipte diş eti; ağzın içi karanlık
    let kes = 1.6165 + (0.151 - v.yerel.z) * 0.10; let ust = v.yerel.y > kes; let ay = atan2(v.yerel.x / 0.035, (v.yerel.z - 0.104) / 0.050); let dg = select(0.178, 0.236, ust) * (1.0 + 0.10 * abs(ay)); let u = fract(ay / dg); let kenar = min(u, 1.0 - u) * dg * 0.035;
    let boy = max(abs(v.yerel.y - kes) - 0.0025, 0.0); let et = smoothstep(0.0095, 0.0106, boy + 0.0022 * kare(2.0 * u - 1.0)); let ara = smoothstep(0.00012, 0.00055, kenar + 0.0004 * smoothstep(0.0025, 0.0060, boy));
    alb = mix(mix(vec3f(0.44, 0.39, 0.30), vec3f(0.36, 0.29, 0.20), smoothstep(0.002, 0.008, boy)) * mix(0.10, 1.0, ara), vec3f(0.30, 0.085, 0.080), et); n = normalize(n + vec3f(cos(ay), 0.0, -sin(ay)) * (u - 0.5) * 0.9); r = 0.20 + 0.25 * et; golgelik = ao * 0.55 * smoothstep(0.118, 0.152, v.yerel.z); s *= golgelik * 1.4; }
  let H = normalize(L + V); let nv = max(dot(n, V), 0.03); let nl = max(dot(n, L), 0.0); let f0 = mix(vec3f(0.04), alb, met); let F = f0 + (1.0 - f0) * bes(max(dot(V, H), 0.0)); let dif = alb * (1.0 - met); var c = dif * (K.gunesR * nl * s / PI + yayilan(n) * golgelik) + K.gunesR * nl * s * F * ggx(max(dot(n, H), 0.0), nv, nl + 1e-4, r) + ortam(reflect(-V, n), r) * ortamCarpan(f0, r, nv) * golgelik;
  if (tuy > 0.0) { let si = max(1.0 - kare(dot(n, H)), 1e-4); c += tuy * alb * (K.gunesR * nl * s * pow(si, 1.6) * 0.20 + yayilan(n) * golgelik * pow(max(1.0 - nv, 1e-4), 3.0) * 0.8); }
  return cik(vec3f(0.0), 0.0, c, v.p);
}
fn kareV(x: vec3f) -> vec3f { return x * x; }

// ------------------------------------------------------------------ ekran uzayında deri altı saçılma (iki geçiş, 13 örnek)
@group(0) @binding(8) var tYay: texture_2d<f32>;
@group(0) @binding(9) var tOz: texture_2d<f32>;
@group(0) @binding(10) var ornK: sampler;
struct TE { @builtin(position) c: vec4f, @location(0) uv: vec2f }
@vertex fn vs_tam(@builtin(vertex_index) i: u32) -> TE { let u = vec2f(f32((i << 1u) & 2u), f32(i & 2u)); return TE(vec4f(u * vec2f(2.0, -2.0) + vec2f(-1.0, 1.0), 0.0, 1.0), u); }
fn sac(uv: vec2f, yon: vec2f) -> vec4f {
  let m = textureSampleLevel(tYay, ornK, uv, 0.0); if (m.a <= 0.01) { return m; } let iz = textureSampleLevel(tOz, ornK, uv, 0.0).a; // 1 / uzaklık
  let adim = yon * K.sssEn * K.izd * 0.5 * iz * vec2f(K.ekran.y / K.ekran.x, 1.0) * m.a; var top = vec3f(0.0); var ag = vec3f(0.0); let sig = vec3f(1.0, 0.42, 0.26);
  for (var i = -6; i <= 6; i++) { let x = f32(i) / 6.0; let o = x * abs(x); let w0 = exp(-kareV(vec3f(o) / (sig * 0.62)) * 0.5) * (abs(x) + 0.09); let u = uv + adim * o; let q = textureSampleLevel(tYay, ornK, u, 0.0); let d = textureSampleLevel(tOz, ornK, u, 0.0).a; let fark = abs(1.0 / max(d, 1e-3) - 1.0 / max(iz, 1e-3)); let w = w0 * (q.a * exp(-kare(fark / (K.sssEn * 0.9)))); top += q.rgb * w; ag += w; }
  return vec4f(top / max(ag, vec3f(1e-4)), m.a);
}
@fragment fn fs_sacx(v: TE) -> @location(0) vec4f { return sac(v.uv, vec2f(1.0, 0.0)); }
@fragment fn fs_sacy(v: TE) -> @location(0) vec4f { return sac(v.uv, vec2f(0.0, 1.0)); }
// ACES (Hill uyarlaması) + filmsi hafif karartma
fn aces(x: vec3f) -> vec3f { let a = mat3x3f(0.59719, 0.07600, 0.02840, 0.35458, 0.90834, 0.13383, 0.04823, 0.01566, 0.83777) * x; let b = (a * (a + 0.0245786) - 0.000090537) / (a * (0.983729 * a + 0.4329510) + 0.238081); return clamp(mat3x3f(1.60475, -0.10208, -0.00327, -0.53108, 1.10813, -0.07276, -0.07367, -0.00605, 1.07602) * b, vec3f(0.0), vec3f(1.0)); }
@fragment fn fs_son(v: TE) -> @location(0) vec4f {
  let a = textureSampleLevel(tYay, ornK, v.uv, 0.0); let b = textureSampleLevel(tOz, ornK, v.uv, 0.0); var c = (a.rgb + b.rgb) * K.pozlama; let e = v.uv - 0.5; c *= 1.0 - dot(e, e) * 0.35; c = aces(c); let g = select(1.055 * pow(c, vec3f(1.0 / 2.4)) - 0.055, c * 12.92, c < vec3f(0.0031308)); return vec4f(g, 1.0);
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
@group(0) @binding(0) var<uniform> C: Par;
@group(0) @binding(1) var<storage, read> cPalet: array<vec4f>;
@group(0) @binding(2) var<storage, read> kapsuller: array<Kapsul>;
@group(0) @binding(3) var<storage, read> nokta: array<Nokta>;
@group(0) @binding(4) var<storage, read_write> hedefP: array<vec4f>;   // deriye bağlı yer (w: serbestlik)
@group(0) @binding(5) var<storage, read_write> eski: array<vec4f>;
@group(0) @binding(6) var<storage, read_write> A: array<vec4f>;
@group(0) @binding(7) var<storage, read_write> Bt: array<vec4f>;
@group(0) @binding(8) var<storage, read_write> Nr: array<vec4f>;
fn yuvaKisi(y: u32) -> u32 { return C.kisi[y >> 2u][y & 3u]; }
fn cHarman(k0: u32, b: vec4u, w: vec4f) -> Dq { var r = cPalet[(k0 + b.x) * 2u] * w.x; var d = cPalet[(k0 + b.x) * 2u + 1u] * w.x; let q0 = cPalet[(k0 + b.x) * 2u]; for (var i = 1u; i < 4u; i++) { if (w[i] > 0.0) { let q = cPalet[(k0 + b[i]) * 2u]; let s = select(w[i], -w[i], dot(q, q0) < 0.0); r += q * s; d += cPalet[(k0 + b[i]) * 2u + 1u] * s; } } let l = 1.0 / length(r); return Dq(r * l, d * l); }
/// 1) Hedefi kur, parçacığı eylemsizlikle ilerlet.
@compute @workgroup_size(64) fn kumas_ilerlet(@builtin(global_invocation_id) g: vec3u) {
  let y = g.y; let i = g.x; if (i >= C.n || y >= C.yuva) { return; } let ks = yuvaKisi(y); let s = nokta[i]; let j = y * C.n + i; if (ks == 0xffffffffu) { return; }
  let q = cHarman(ks * KEMIK, vec4u(s.b & 255u, (s.b >> 8u) & 255u, (s.b >> 16u) & 255u, s.b >> 24u), unpack4x8unorm(s.w)); let h = dqNokta(q, s.p); let onceH = hedefP[j].xyz; var x = A[j].xyz; var e = eski[j].xyz; hedefP[j] = vec4f(h, s.serbest);
  if (C.sifir[y >> 2u][y & 3u] == 1u || distance(x, h) > 0.35) { A[j] = vec4f(h, 0.0); eski[j] = vec4f(h, 0.0); Bt[j] = vec4f(h, 0.0); return; }
  // hız: dünya hızının bir kısmı bedenden alınır (hava sürüklemesi kumaşı bedenle birlikte taşır)
  // Kumaş omuza ve kola yaslanır: her nokta kendi payının ~1/3'ünde dengelenen bir yayla bedenine bağlı (w² = g / sarkma). Hız bedene göre söner, beden yürürken kumaş geride kalmaz.
  let hb = h - onceH; let w2 = 9.81 / max(s.serbest * 0.35, 0.001); let sn = clamp(0.7 * sqrt(w2) * C.dt, 0.05, 0.75); var hz = hb + ((x - e) * C.oran - hb) * (1.0 - sn); hz *= min(1.0, 0.35 / max(length(hz), 1e-6)); let ru = vec3f(sin(C.t * 1.7 + h.x * 3.0) * 0.7 + sin(C.t * 4.3 + h.y * 9.0) * 0.3, 0.0, cos(C.t * 1.3 + h.z * 3.0)) * C.ruzgar;
  eski[j] = vec4f(x, 0.0); x += hz + (vec3f(0.0, -9.81, 0.0) + ru) * C.dt * C.dt; x += (h - x) * min(w2 * C.dt * C.dt, 0.85); A[j] = vec4f(x, 0.0);
}
fn sdf(p: vec3f, k: Kapsul) -> vec4f { let e = k.b - k.a; let t = clamp(dot(p - k.a, e) / max(dot(e, e), 1e-8), 0.0, 1.0); let r = p - k.a - e * t; let l = max(length(r), 1e-5); return vec4f(r / l, l - mix(k.ra, k.rb, t)); }
/// 2) Uzunluk, çapraz (kesme) ve eğilme kısıtları; ardından beden mesafesi sınırı ve kapsül SDF'i.
@compute @workgroup_size(64) fn kumas_coz(@builtin(global_invocation_id) g: vec3u) {
  let y = g.y; let i = g.x; if (i >= C.n || y >= C.yuva) { return; } let ks = yuvaKisi(y); if (ks == 0xffffffffu) { return; } let t0 = y * C.n; let j = t0 + i; let s = nokta[i]; var x = A[j].xyz; var d = vec3f(0.0); var w = 0.0;
  for (var m = 0u; m < 8u; m++) { let k = select(s.h1[m & 3u], s.h0[m & 3u], m < 4u); if (k < 0) { continue; } let r = distance(s.p, nokta[k].p); let e = A[t0 + u32(k)].xyz - x; let l = max(length(e), 1e-6); let gs = select(1.0, 0.45, (m & 1u) == 1u); d += e * ((l - r) / l) * 0.5 * gs; w += gs; }
  for (var m = 0u; m < 4u; m++) { let k = s.e[m]; if (k < 0) { continue; } let r = distance(s.p, nokta[k].p); let e = A[t0 + u32(k)].xyz - x; let l = max(length(e), 1e-6); d += e * (min(l - r, 0.0) / l) * 0.5 * 0.18; w += 0.18; }
  x += d / max(w, 1.0) * C.gev; let h = hedefP[j].xyz; let f = x - h; let l = length(f); if (l > s.serbest) { x = h + f * (s.serbest / l); }
  // hangi kapsüller: gövde + kalça + uzuvlar; dinlenmede zaten içinde olan noktada derinlik korunur
  let pay = select(0.006, 0.014, i < C.ceket); for (var m = 1u; m < 16u; m++) { if (m == 12u || m == 15u) { continue; } let c = kapsuller[ks * 16u + m]; let q = sdf(x, c); if (q.w < pay) { let q0 = sdf(h, c).w; let hd = min(pay, q0); if (q.w < hd) { x += q.xyz * (hd - q.w); } } } Bt[j] = vec4f(x, 0.0);
}
/// 3) Halka üçgenlerinden köşe normali.
@compute @workgroup_size(64) fn kumas_normal(@builtin(global_invocation_id) g: vec3u) {
  let y = g.y; let i = g.x; if (i >= C.n || y >= C.yuva) { return; } if (yuvaKisi(y) == 0xffffffffu) { return; } let t0 = y * C.n; let s = nokta[i]; let x = A[t0 + i].xyz; var n = vec3f(0.0); let kapali = s.h1.w >= 0;
  for (var m = 0u; m < 8u; m++) { let a = select(s.h1[m & 3u], s.h0[m & 3u], m < 4u); let m2 = (m + 1u) & 7u; if (m == 7u && !kapali) { break; } let b = select(s.h1[m2 & 3u], s.h0[m2 & 3u], m2 < 4u); if (a < 0 || b < 0) { continue; } n += cross(A[t0 + u32(a)].xyz - x, A[t0 + u32(b)].xyz - x); } Nr[t0 + i] = vec4f(n / max(length(n), 1e-9), 0.0);
}
