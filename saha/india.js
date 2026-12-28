// Saha: AWP India haritasının görüntüsü. Duvarlar oyun.js'teki kutulardır; buradaki her şey süstür ve boy hizasında kutunun dışına en çok 3 cm taşar.
import { susler } from './pbr.js?v=1';
/** o: sahne.js'in çizim araçları. Her karede çağrılacak canlandırmayı döndürür */
export function india({ T, scene, weld, draw, B, C, at, shells, by, BOXES, HALF, A, rust, rnd }) {
  const { PI, sin, cos, min, hypot, atan2, floor } = Math, [HX, HZ] = HALF, KENAR = 0xe6bf98, KOYU = 0xcda07a, AHSAP = 0x7b6349, DEMIR = 0x4a4744, K = 36;
  // zemin: kumun altından yer yer çıkan tuğla yollar. Kenarları gürültüyle dağılır
  const KG = 64, kg = Array.from({ length: KG * KG }, rnd), dalga = (x, z) => { const X = floor(x), Z = floor(z), a = x - X, b = z - Z, v = (i, j) => kg[(X + i & 63) + KG * (Z + j & 63)], s = t => t * t * (3 - 2 * t); return (v(0, 0) * (1 - s(a)) + v(1, 0) * s(a)) * (1 - s(b)) + (v(0, 1) * (1 - s(a)) + v(1, 1) * s(a)) * s(b); };
  const YOL = [[[8.6, 27], [9.4, 14], [13.4, 4], [12.6, -6], [9.8, -14], [9.4, -27]], [[0, 27], [-1, 17], [-7.6, 9], [-12.6, 6]], [[2.2, 9], [2.2, 0], [-2.2, 0], [-2.2, -9]], [[-1, 17], [2.2, 9], [9.4, 14]]].flatMap(l => [l, l.map(([x, z]) => [-x, -z])]);
  const uzak = (x, z) => { let d = 99; for (const l of YOL) for (let i = 1; i < l.length; i++) { const [a, b] = l[i - 1], [c, e] = l[i], u = c - a, v = e - b, t = Math.max(0, min(1, ((x - a) * u + (z - b) * v) / (u * u + v * v))); d = min(d, hypot(x - a - u * t, z - b - v * t)); } return d; };
  const paint = draw(2 * HX * K, 2 * HZ * K, (g, W, H) => {
    g.translate(W / 2, H / 2); g.scale(K, K); const E = .27, Y = .135;
    for (let j = 0, z = -HZ; z < HZ; z += Y, j++) for (let x = -HX - (j % 2) * E / 2; x < HX; x += E) { const p = 1.75 - uzak(x, z) + (dalga(x * .55 + 9, z * .55 + 9) - .5) * 3.4 + (dalga(x * 2.3, z * 2.3) - .5) * 1.3; if (p < 0) continue; const t = rnd(); g.fillStyle = `rgba(${150 + t * 34 | 0},${108 + t * 28 | 0},${80 + t * 22 | 0},${min(.8, .22 + p * .55).toFixed(2)})`; g.fillRect(x + .012, z + .012, E - .024, Y - .024); }
    g.fillStyle = 'rgba(196,92,30,.4)'; g.fillRect(-12.4, 21.6, 24.8, .2); g.fillStyle = 'rgba(52,116,176,.4)'; g.fillRect(-12.4, -21.8, 24.8, .2); g.setTransform(1, 0, 0, 1, 0, 0); rust(g, W, H, 3200);
  }), pool = draw(8, 8, (g, W, H) => { g.fillStyle = '#000'; g.fillRect(0, 0, W, H); }, false);
  shells(scene, by, { paint, pool });

  const p = [], put = (g, m, c) => p.push([g, m, c]), D = 2.8, EG = atan2(D, 6), RB = hypot(D, 6);
  // duvar yüzüne süs: x, z yüzdeki nokta; nx, nz içeri bakan yön; k yüzden dışa taşma
  const yuz = (x, z, nx, nz) => (u, y, w, h, d, k, c) => put(B(w, h, d), at(x + nx * k + nz * u, y, z + nz * k - nx * u, 0, atan2(nx, nz)), c);
  const pencere = f => { f(0, 4.7, .78, .78, .04, .01, DEMIR); for (const u of [-.18, .18]) f(u, 4.7, .05, .78, .05, .03, 0x5b5650); f(0, 4.7, .78, .05, .05, .03, 0x5b5650); for (const u of [-.47, .47]) f(u, 4.7, .16, 1.1, .12, .03, KENAR); f(0, 5.2, 1.3, .18, .16, .04, AHSAP); f(0, 4.22, 1.24, .14, .2, .06, KENAR); };
  for (const s of [-1, 1]) {
    for (const z of [-17, -9, -4.5, 0, 4.5, 9, 17]) pencere(yuz(s * HX, z, -s, 0)); for (let x = -10; x <= 10; x += 5) pencere(yuz(x, s * HZ, 0, -s));
    put(B(1.24, .3, 40.4), at(s * 20.5, 7.1, 0), KENAR); put(B(26.4, .3, 1.24), at(0, 7.1, s * 27.5), KENAR); put(B(.1, .16, 40), at(s * 19.98, 6.3, 0), KOYU); put(B(26, .16, .1), at(0, 6.3, s * 26.98), KOYU);
    // köprünün taş kenarları: korkuluk üstü, eğik rampa korkuluğu
    put(B(10.06, .1, .36), at(0, D + .92, s * 2.35), KENAR); for (const k of [-1, 1]) put(B(RB + .06, .1, .36), at(s * 8, D / 2 + .92, k * 2.35, 0, 0, -s * EG), KENAR);
    for (const X of [-2.2, 2.2]) for (let i = 0; i < 11; i++) { const a = (i + .5) * PI / 11; put(B(.32, .4, .05), at(X + cos(a) * 1.46, 1.1 + sin(a) * 1.46, s * 2.5, 0, 0, a), i % 2 ? KENAR : KOYU); }
    put(B(10, .1, .05), at(0, D + .02, s * 2.5), KOYU);
  }
  put(B(2.4, .16, 1.8), at(0, D + 1.56, 0), KENAR); put(B(2.06, .14, 1.46), at(0, D + 1.7, 0), KOYU);
  for (const k of new Set(BOXES.map(q => q.kanat).filter(Boolean))) { const L = k.b[0], x = k.x + k.c * L / 2, z = k.z + k.s * L / 2, f = yuz(x, z, -k.s, k.c); pencere(f); f(0, 7.1, L + .2, .3, 1.24, -.5, KENAR); f(0, 6.3, L + .04, .16, .1, .02, KOYU); }
  for (const q of BOXES) if (q.g === 'perde') put(B(q.b[0] - q.a[0] + .06, .14, .86), at((q.a[0] + q.b[0]) / 2, q.b[1], (q.a[2] + q.b[2]) / 2), KENAR);
  // başlangıç duvarlarında takım renginde sancaklar
  for (const x of [-7.5, -2.5, 2.5, 7.5]) for (const s of [-1, 1]) { const f = yuz(x, s * HZ, 0, -s); f(0, 4.4, 1.1, 1.9, .03, .05, s > 0 ? 0xc87a3c : 0x5486ae); f(0, 5.4, 1.3, .07, .07, .06, AHSAP); }
  susler(A, scene, weld, p);

  // ---- Uzak ---- kum tepeleri, düz damlı evler, su kulesi, iki verici direği: hangi yöne bakıldığı duvarın üstünden anlaşılır
  const far = [], tone = [0xd9c19a, 0xcfb58c, 0xe2cda8, 0xc7b08d], tepe = (x, z, r, h, c) => far.push([new T.SphereGeometry(1, 20, 8, 0, 2 * PI, 0, PI / 2).scale(r, h, r), at(x, -.4, z), c]);
  tepe(120, -70, 62, 36, 0xcfb487); tepe(30, -140, 80, 40, 0xc9ae84); tepe(-105, -95, 70, 38, 0xc4aa82); tepe(-135, 50, 66, 30, 0xcdb388); tepe(50, 140, 74, 34, 0xc9af86); tepe(135, 60, 60, 32, 0xc6ac82);
  for (let i = 0; i < 26; i++) { const a = i / 26 * 2 * PI + rnd() * .12, r = 50 + rnd() * 14, w = 8 + rnd() * 6, h = 12 + rnd() * 7, x = cos(a) * r, z = sin(a) * r, y = -a - PI / 2; far.push([B(w, h, 8), at(x, h / 2 - .3, z, 0, y), tone[i % 4]], [B(w + .3, .4, 8.3), at(x, h - .3, z, 0, y), 0xb99f78]); for (let j = -1; j <= 1; j++) far.push([B(.9, 1.2, 8.1), at(x - sin(a) * j * w * .3, h - 2.6, z + cos(a) * j * w * .3, 0, y), 0x6e6353]); }
  { const x = 9, z = -50; for (const [a, b] of [[-1, -1], [-1, 1], [1, -1], [1, 1]]) far.push([B(.3, 18, .3), at(x + a * 1.7, 9, z + b * 1.7), 0x7a6a58]); for (const y of [7, 12]) for (const b of [-1, 1]) far.push([B(3.6, .2, .2), at(x, y, z + b * 1.7), 0x7a6a58], [B(.2, .2, 3.6), at(x + b * 1.7, y, z), 0x7a6a58]); far.push([C(2.7, 4.4, 18), at(x, 20.2, z), 0x8d7560], [C(2.75, .2, 18), at(x, 19, z), 0x5f5246], [C(2.75, .2, 18), at(x, 21.4, z), 0x5f5246], [new T.ConeGeometry(3, 1.6, 18), at(x, 23.2, z), 0x75614f]); }
  for (const [x, z] of [[-34, -34], [38, -36]]) { far.push([C(.45, 30, 10), at(x, 15, z), 0x9aa0a2]); for (const y of [23, 27]) for (let i = 0; i < 3; i++) { const a = i * 2 * PI / 3; far.push([B(.7, 2.6, .3), at(x + sin(a) * 1.5, y, z + cos(a) * 1.5, 0, a), 0xb9bdbd], [B(.12, .12, 1.5), at(x + sin(a) * .75, y, z + cos(a) * .75, 0, a), 0x7d8385]); } }
  scene.add(new T.Mesh(weld(far), new T.MeshLambertMaterial({ vertexColors: true }))); const yer = new T.Mesh(new T.CircleGeometry(190, 40).rotateX(-PI / 2), new T.MeshLambertMaterial({ color: 0xcdb184 })); yer.position.y = -.3; scene.add(yer);
  return () => {};
}
