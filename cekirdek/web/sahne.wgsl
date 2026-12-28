// Arena: kutular, zemin, gök. human_realism.wgsl'in ardına eklenir (aynı Kam, ışık ve gölge).
struct SV { @builtin(position) c: vec4f, @location(0) p: vec3f, @location(1) n: vec3f, @location(2) @interpolate(flat) no: u32 }
struct Kutu { ax: f32, ay: f32, az: f32, bx: f32, by: f32, bz: f32 }
@group(0) @binding(11) var<storage, read> kutular: array<Kutu>;
fn kose(i: u32, no: u32) -> SV { // 36 köşe: kutu; no 24 = zemin
  let k = kutular[no]; let y = i / 6u; let e = y >> 1u; let art = f32(y & 1u); var u = array<vec2f, 6>(vec2f(0, 0), vec2f(1, 0), vec2f(1, 1), vec2f(0, 0), vec2f(1, 1), vec2f(0, 1))[i % 6u]; if (art < 0.5) { u = u.yx; } var q = vec3f(0.0); var n = vec3f(0.0); q[e] = art; q[(e + 1u) % 3u] = u.x; q[(e + 2u) % 3u] = u.y; n[e] = art * 2.0 - 1.0; var o: SV; o.p = mix(vec3f(k.ax, k.ay, k.az), vec3f(k.bx, k.by, k.bz), q); o.n = n; o.no = no; return o;
}
@vertex fn vs_kutu(@builtin(vertex_index) i: u32, @builtin(instance_index) no: u32) -> SV { var o = kose(i, no); o.c = K.vp * vec4f(o.p, 1.0); return o; }
@vertex fn vs_kutu_golge(@builtin(vertex_index) i: u32, @builtin(instance_index) no: u32) -> @builtin(position) vec4f { return K.isikvp * vec4f(kose(i, no).p, 1.0); }
// Beton bir kez dokuya pişer: piksel başına 27 gürültü yerine 2 doku okuması. Karo 4 m, kenarları birleşir.
fn gurP(p: vec2f, n: f32, t: f32) -> f32 { let i = floor(p); let f = p - i; let u = f * f * (3.0 - 2.0 * f); let a = i - n * floor(i / n); let c = i + 1.0; let b = c - n * floor(c / n); return mix(mix(karma(vec3f(a, t)), karma(vec3f(b.x, a.y, t)), u.x), mix(karma(vec3f(a.x, b.y, t)), karma(vec3f(b, t)), u.x), u.y); }
fn fbmP(u: vec2f, n: f32, t: f32) -> f32 { return gurP(u * n, n, t) * 0.53 + gurP(u * n * 2.0, n * 2.0, t + 7.0) * 0.27 + gurP(u * n * 4.0, n * 4.0, t + 13.0) * 0.20; }
fn yukP(u: vec2f) -> f32 { return fbmP(u, 20.0, 1.0) * 0.5 + fbmP(u, 84.0, 31.0) * 0.32 + gurP(u * 380.0, 380.0, 61.0) * 0.18; }
@fragment fn fs_zem(v: TE) -> @location(0) vec4f { let h = yukP(v.uv); let g = vec2f(yukP(v.uv + vec2f(0.001, 0.0)) - h, yukP(v.uv + vec2f(0.0, 0.001)) - h) * 1.05; return vec4f(h, g + 0.5, fbmP(v.uv, 6.0, 91.0)); }
@fragment fn fs_yerao(v: TE) -> @location(0) vec4f { let p = (v.uv - 0.5) * 52.0; var ao = 1.0; for (var i = 4u; i < 24u; i++) { let k = kutular[i]; let d = max(vec2f(k.ax, k.az) - p, p - vec2f(k.bx, k.bz)); ao *= 1.0 - 0.50 * exp(-length(max(d, vec2f(0.0))) * 5.0); } return vec4f(ao); }
@fragment fn fs_kutu(v: SV) -> Cik {
  let V = normalize(K.goz - v.p); var n = v.n; let u = distance(v.p, K.goz); let yer = step(0.5, n.y) * step(v.p.y, 0.01); let ex = abs(n.x) > 0.5; let ey = abs(n.y) > 0.5; let duz = select(select(v.p.xy, v.p.xz, ey), v.p.zy, ex); let ta = select(vec3f(1, 0, 0), vec3f(0, 0, 1), ex); let tb = select(vec3f(0, 1, 0), vec3f(0, 0, 1), ey);
  let kay = vec2f(f32(v.no) * 0.37, f32(v.no) * 0.61); let zm = textureSample(tZem, orn, duz * 0.25 + kay); let m = textureSample(tZem, orn, duz * 0.0925 + kay).a; let ya = textureSample(tYerAo, orn, v.p.xz / 52.0 + 0.5).r; let fw = fwidth(v.p); let h = zm.r; let gu = (zm.gb - 0.50196) * smoothstep(14.0, 2.0, u); n = normalize(n - ta * gu.x - tb * gu.y);
  var alb = mix(vec3f(0.30, 0.285, 0.265), vec3f(0.42, 0.405, 0.38), h) * (0.80 + 0.40 * m);
  // derz çizgileri uzakta pikselden ince kalınca kesik kesik görünmesin: genişler ve aynı oranda açılır
  if (yer > 0.5) { alb = mix(vec3f(0.20, 0.19, 0.175), vec3f(0.30, 0.285, 0.262), h) * (0.75 + 0.5 * m); let d = 1.5 - abs(fract(v.p.xz / 3.0) - 0.5) * 3.0; let c = smoothstep(vec2f(0.004), vec2f(0.012) + fw.xz, d); let g = 0.55 * clamp(0.016 / (0.016 + fw.xz), vec2f(0.0), vec2f(1.0)); alb *= (1.0 - g.x * (1.0 - c.x)) * (1.0 - g.y * (1.0 - c.y)); }
  else if (v.no >= 4u && v.no < 8u) { alb *= vec3f(0.94, 0.97, 1.0); }
  else if (v.no >= 8u && v.no < 16u) { let t = fract(v.p.y * 4.2); let ft = fw.y * 4.2; let l = fbm(v.p * vec3f(3.0, 40.0, 3.0)); alb = mix(vec3f(0.26, 0.165, 0.085), vec3f(0.36, 0.24, 0.13), mix(l, 0.5, smoothstep(0.006, 0.02, fw.y))) * (1.0 - 0.65 * clamp(0.05 / (0.05 + ft), 0.0, 1.0) * (1.0 - smoothstep(0.0, 0.05 + ft, t))); }
  var ao = 1.0 - 0.45 * exp(-v.p.y * 5.0) * (1.0 - yer); ao *= mix(1.0, ya, yer);
  let L = K.gunes; let s = golge(v.p, v.n, v.c.xy); let nl = max(dot(n, L), 0.0); let r = 0.82 - 0.25 * yer * smoothstep(0.55, 0.75, m); let H = normalize(L + V); let nv = max(dot(n, V), 0.03); let c = alb * (K.gunesR * nl * s / PI + yayilan(n) * ao) + K.gunesR * nl * s * fres(0.04, max(dot(V, H), 0.0)) * ggx(max(dot(n, H), 0.0), nv, nl + 1e-4, r) + ortam(reflect(-V, n), r) * ortamCarpan(vec3f(0.04), r, nv) * ao;
  return cik(vec3f(0.0), 0.0, mix(c, K.gokU * 0.8 + 0.1, 1.0 - exp(-u * 0.004)), v.p);
}
struct GV { @builtin(position) c: vec4f, @location(0) y: vec2f }
@group(0) @binding(12) var<uniform> gokYon: array<vec4f, 3>; // sağ*tan, yukarı*tan, ileri
@vertex fn vs_gok(@builtin(vertex_index) i: u32) -> GV { let u = vec2f(f32((i << 1u) & 2u), f32(i & 2u)) * 2.0 - 1.0; return GV(vec4f(u, 1.0, 1.0), u); }
@fragment fn fs_gok(v: GV) -> Cik { let d = normalize(gokYon[2].xyz + gokYon[0].xyz * v.y.x + gokYon[1].xyz * v.y.y); var c = ortam(d, 0.35); if (K.stil > 0.5) { c = mix(vec3f(0.050, 0.046, 0.043), vec3f(0.105, 0.098, 0.092), smoothstep(-0.7, 0.6, d.y + 0.25 * dot(d, K.yan)));
    // stüdyo zemini: mat beton; ayak altında gerçek gölge ve ekran örtmesi alır, uzakta fona karışır
    if (d.y < -0.004) { let t = K.goz.y / -d.y; let p = K.goz + d * t; let m = length(p.xz - (K.goz + d * min(t, 7.0)).xz * 0.0); let kar_ = smoothstep(11.0, 3.0, m); if (kar_ > 0.0) { let l = fbm(vec3f(p.xz * 2.3, 1.0)); let i = gurultu(vec3f(p.xz * 160.0, 2.0)); let alb = vec3f(0.092, 0.087, 0.081) * (0.78 + 0.40 * l + 0.10 * i * smoothstep(6.0, 1.5, t)); let s = golge(p, vec3f(0.0, 1.0, 0.0), v.c.xy); let r = K.gunesR * max(K.gunes.y, 0.0) * s / PI + yayilan(vec3f(0.0, 1.0, 0.0)); let H = normalize(K.gunes - d); let par = K.gunesR * s * max(K.gunes.y, 0.0) * 0.04 * ggx(max(H.y, 0.0), max(-d.y, 0.05), max(K.gunes.y, 0.05), 0.55); return cik(vec3f(0.0), 0.0, mix(c, alb * r + par, kar_), p); } } } else { let b = fbm(vec3f(d.xz / max(d.y + 0.12, 0.05) * 1.1, K.t * 0.01)); c = mix(c, vec3f(0.95, 0.94, 0.92), smoothstep(0.48, 0.78, b) * smoothstep(0.02, 0.25, d.y) * 0.6); } return Cik(vec4f(0.0), vec4f(c, 0.002), vec4f(1.0)); }
// namlu alevi: silah ucunda, kameraya dönük küçük yıldız
struct AV { @builtin(position) c: vec4f, @location(0) u: vec2f, @location(1) @interpolate(flat) g: f32 }
@vertex fn vs_alev(@builtin(vertex_index) i: u32, @builtin(instance_index) n: u32) -> AV { let k = kisiler[liste[n] & 0xffffu]; let u = array<vec2f, 6>(vec2f(-1, -1), vec2f(1, -1), vec2f(1, 1), vec2f(-1, -1), vec2f(1, 1), vec2f(-1, 1))[i]; let y = normalize(K.goz - k.silah.xyz); let x = normalize(cross(vec3f(0, 1, 0), y)); let z = cross(y, x); let r = 0.13 * k.silah.w; var o: AV; o.c = K.vp * vec4f(k.silah.xyz + (x * u.x + z * u.y) * r, 1.0); o.u = u; o.g = k.silah.w * (0.7 + 0.3 * karma(k.silah.xyz * 37.0)); return o; }
@fragment fn fs_alev(v: AV) -> Cik { let r = length(v.u); let a = atan2(v.u.y, v.u.x); let y = pow(max(1.0 - r, 0.0), 2.2) + 0.7 * pow(max(cos(a * 3.0), 0.0), 14.0) * pow(max(1.0 - r, 0.0), 1.2); return Cik(vec4f(0.0), vec4f(vec3f(1.0, 0.62, 0.26) * y * v.g * 26.0, 0.0), vec4f(1.0)); }
