// Arena: kutular, zemin, gök. human_realism.wgsl'in ardına eklenir (aynı Kam, ışık ve gölge).
struct SV { @builtin(position) c: vec4f, @location(0) p: vec3f, @location(1) n: vec3f, @location(2) @interpolate(flat) no: u32 }
struct Kutu { ax: f32, ay: f32, az: f32, bx: f32, by: f32, bz: f32 }
@group(0) @binding(11) var<storage, read> kutular: array<Kutu>;
fn kose(i: u32, no: u32) -> SV { // 36 köşe: kutu; no 24 = zemin
  let k = kutular[no]; let y = i / 6u; let e = y >> 1u; let art = f32(y & 1u); var u = array<vec2f, 6>(vec2f(0, 0), vec2f(1, 0), vec2f(1, 1), vec2f(0, 0), vec2f(1, 1), vec2f(0, 1))[i % 6u]; if (art < 0.5) { u = u.yx; } var q = vec3f(0.0); var n = vec3f(0.0); q[e] = art; q[(e + 1u) % 3u] = u.x; q[(e + 2u) % 3u] = u.y; n[e] = art * 2.0 - 1.0; var o: SV; o.p = mix(vec3f(k.ax, k.ay, k.az), vec3f(k.bx, k.by, k.bz), q); o.n = n; o.no = no; return o;
}
@vertex fn vs_kutu(@builtin(vertex_index) i: u32, @builtin(instance_index) no: u32) -> SV { var o = kose(i, no); o.c = K.vp * vec4f(o.p, 1.0); return o; }
@vertex fn vs_kutu_golge(@builtin(vertex_index) i: u32, @builtin(instance_index) no: u32) -> @builtin(position) vec4f { return K.isikvp * vec4f(kose(i, no).p, 1.0); }
fn yuk(p: vec3f, n: vec3f) -> f32 { return fbm(p * 5.0) * 0.5 + fbm(p * 21.0) * 0.32 + gurultu(p * 95.0) * 0.18; }
@fragment fn fs_kutu(v: SV) -> Cik {
  let V = normalize(K.goz - v.p); var n = v.n; let u = distance(v.p, K.goz); let yer = step(0.5, n.y) * step(v.p.y, 0.01); let m = fbm(v.p * 0.55 + f32(v.no)); let h = yuk(v.p, n); let e = 0.004; let ta = select(vec3f(1, 0, 0), vec3f(0, 0, 1), abs(n.x) > 0.5); let tb = cross(n, ta); let gu = vec2f(yuk(v.p + ta * e, n) - h, yuk(v.p + tb * e, n) - h) / e * 0.0042 * smoothstep(14.0, 2.0, u); n = normalize(n - ta * gu.x - tb * gu.y);
  var alb = mix(vec3f(0.30, 0.285, 0.265), vec3f(0.42, 0.405, 0.38), h) * (0.80 + 0.40 * m); if (yer > 0.5) { alb = mix(vec3f(0.20, 0.19, 0.175), vec3f(0.30, 0.285, 0.262), h) * (0.75 + 0.5 * m); let d = abs(fract(v.p.xz / 3.0) - 0.5) * 3.0; let c = min(1.5 - d.x, 1.5 - d.y); alb *= mix(0.45, 1.0, smoothstep(0.004, 0.012, c)); } else if (v.no >= 4u && v.no < 8u) { alb *= vec3f(0.94, 0.97, 1.0); } else if (v.no >= 8u && v.no < 16u) { let t = fract(v.p.y * 4.2); alb = mix(vec3f(0.26, 0.165, 0.085), vec3f(0.36, 0.24, 0.13), fbm(v.p * vec3f(3.0, 40.0, 3.0))) * mix(0.35, 1.0, smoothstep(0.0, 0.05, t)); }
  var ao = 1.0 - 0.45 * exp(-v.p.y * 5.0) * (1.0 - yer); if (yer > 0.5) { for (var i = 4u; i < 24u; i++) { let k = kutular[i]; let d = max(vec2f(k.ax, k.az) - v.p.xz, v.p.xz - vec2f(k.bx, k.bz)); ao *= 1.0 - 0.50 * exp(-length(max(d, vec2f(0.0))) * 5.0); } }
  let L = K.gunes; let s = golge(v.p, v.n, v.c.xy); let nl = max(dot(n, L), 0.0); let r = 0.82 - 0.25 * yer * smoothstep(0.55, 0.75, m); let H = normalize(L + V); let nv = max(dot(n, V), 0.03); let c = alb * (K.gunesR * nl * s / PI + yayilan(n) * ao) + K.gunesR * nl * s * fres(0.04, max(dot(V, H), 0.0)) * ggx(max(dot(n, H), 0.0), nv, nl + 1e-4, r) + ortam(reflect(-V, n), r) * ortamCarpan(vec3f(0.04), r, nv) * ao;
  return cik(vec3f(0.0), 0.0, mix(c, K.gokU * 0.8 + 0.1, 1.0 - exp(-u * 0.004)), v.p);
}
struct GV { @builtin(position) c: vec4f, @location(0) y: vec2f }
@group(0) @binding(12) var<uniform> gokYon: array<vec4f, 3>; // sağ*tan, yukarı*tan, ileri
@vertex fn vs_gok(@builtin(vertex_index) i: u32) -> GV { let u = vec2f(f32((i << 1u) & 2u), f32(i & 2u)) * 2.0 - 1.0; return GV(vec4f(u, 1.0, 1.0), u); }
@fragment fn fs_gok(v: GV) -> Cik { let d = normalize(gokYon[2].xyz + gokYon[0].xyz * v.y.x + gokYon[1].xyz * v.y.y); var c = ortam(d, 0.35); if (K.stil > 0.5) { c = mix(vec3f(0.050, 0.046, 0.043), vec3f(0.105, 0.098, 0.092), smoothstep(-0.7, 0.6, d.y + 0.25 * dot(d, K.yan))); } else { let b = fbm(vec3f(d.xz / max(d.y + 0.12, 0.05) * 1.1, K.t * 0.01)); c = mix(c, vec3f(0.95, 0.94, 0.92), smoothstep(0.48, 0.78, b) * smoothstep(0.02, 0.25, d.y) * 0.6); } return Cik(vec4f(0.0), vec4f(c, 0.002)); }
// namlu alevi: silah ucunda, kameraya dönük küçük yıldız
struct AV { @builtin(position) c: vec4f, @location(0) u: vec2f, @location(1) @interpolate(flat) g: f32 }
@vertex fn vs_alev(@builtin(vertex_index) i: u32, @builtin(instance_index) n: u32) -> AV { let k = kisiler[liste[n]]; let u = array<vec2f, 6>(vec2f(-1, -1), vec2f(1, -1), vec2f(1, 1), vec2f(-1, -1), vec2f(1, 1), vec2f(-1, 1))[i]; let y = normalize(K.goz - k.silah.xyz); let x = normalize(cross(vec3f(0, 1, 0), y)); let z = cross(y, x); let r = 0.13 * k.silah.w; var o: AV; o.c = K.vp * vec4f(k.silah.xyz + (x * u.x + z * u.y) * r, 1.0); o.u = u; o.g = k.silah.w * (0.7 + 0.3 * karma(k.silah.xyz * 37.0)); return o; }
@fragment fn fs_alev(v: AV) -> Cik { let r = length(v.u); let a = atan2(v.u.y, v.u.x); let y = pow(max(1.0 - r, 0.0), 2.2) + 0.7 * pow(max(cos(a * 3.0), 0.0), 14.0) * pow(max(1.0 - r, 0.0), 1.2); return Cik(vec4f(0.0), vec4f(vec3f(1.0, 0.62, 0.26) * y * v.g * 26.0, 0.0)); }
