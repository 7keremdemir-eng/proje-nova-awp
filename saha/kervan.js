// Saha: Kervan haritasının görüntüsü. Duvarlar oyun.js'teki kutulardır; buradaki her şey süstür ve boy hizasında kutunun dışına en çok 3 cm taşar.
// Göz hizasındaki duvar düz ve açık renk kalır, süs 2,7 metrenin üstündedir: rakip hep sakin bir yüzeyin önünde görünür.
// Yön bulma: A tarafında duvarların üst kuşağı yeşil çini, B tarafında tuğla kırmızısı, ortada düz taştır.
/** o: sahne.js'in çizim araçları. Her karede çağrılacak canlandırmayı döndürür */
export function kervan({ T, scene, weld, draw, B, C, at, shells, by, BOXES, HALF, MAPS, MAP, sign, rust, rnd }) {
  const { PI, sin, cos, max, min, abs } = Math, [HX, HZ] = HALF, KENAR = 0xc2b8a2, KOYU = 0x9d937f, AHSAP = 0x7b6349, CINI = 0x4d8a80, TUGLA = 0x9a5646, KURSUN = 0x8f9896, K = 14;
  const paint = draw(2 * HX * K, 2 * HZ * K, (g, W, H) => {   // yolun ortası aşınmış, başlangıç çizgileri ve yol ayrımlarında alan harfleri
    g.translate(W / 2, H / 2); g.scale(K, K); g.fillStyle = 'rgba(196,92,30,.42)'; g.fillRect(-12, 26.2, 24, .22); g.fillStyle = 'rgba(52,116,176,.42)'; g.fillRect(-10, -27.4, 20, .22);
    g.fillStyle = 'rgba(240,230,205,.62)'; g.textAlign = 'center'; g.textBaseline = 'middle';
    const ok = (t, x, z, r) => { g.save(); g.translate(x, z); g.font = '800 1.7px Nova,sans-serif'; g.fillText(t, 0, .1); g.rotate(r); g.beginPath(); g.moveTo(0, -2.1); g.lineTo(.62, -1.3); g.lineTo(-.62, -1.3); g.fill(); g.restore(); };
    ok('A', 23.6, 24.4, 0); ok('B', -17, 24.4, 0); ok('A', 3.4, -.9, PI / 2); ok('B', -3.2, -9.1, -PI / 2); g.setTransform(1, 0, 0, 1, 0, 0); rust(g, W, H, 2600);
  }), pool = draw(8, 8, (g, W, H) => { g.fillStyle = '#000'; g.fillRect(0, 0, W, H); }, false);
  shells(scene, by, { paint, pool });

  const p = [], put = (g, m, c) => p.push([g, m, c]), glow = [], bina = BOXES.filter(q => q.g === 'bina'), dolu = (x, z) => abs(x) > HX || abs(z) > HZ || bina.some(q => x > q.a[0] && x < q.b[0] && z > q.a[2] && z < q.b[2]);
  // binaların sokağa bakan parçaları: { nx, nz: dışa yön, f: yüzün yeri, a, b: yüz boyunca aralık, h }
  const cephe = []; for (const q of bina) for (const [ax, s] of [[0, 1], [0, -1], [2, 1], [2, -1]]) { const f = s > 0 ? q.b[ax] : q.a[ax], o = 2 - ax, A = q.a[o], Z = q.b[o], acik = u => ax ? !dolu(u, f + s * .2) : !dolu(f + s * .2, u); let bas = null; for (let u = A + .1; u < Z + .3; u += .2) { const v = u < Z && acik(u); if (v && bas === null) bas = u - .1; if (!v && bas !== null) { if (u - .1 - bas > .5) cephe.push({ nx: ax ? 0 : s, nz: ax ? s : 0, f, a: bas, b: min(Z, u - .1), h: q.b[1] }); bas = null; } } }
  // yüzün üstüne süs: u yüz boyunca, y yükseklik, k dışa taşma; w × h × d
  const sus = (c, u, y, w, h, d, k, renk) => put(c.nx ? B(d, h, w) : B(w, h, d), at(c.nx ? c.f + c.nx * k : u, y, c.nz ? c.f + c.nz * k : u), renk);
  const taraf = c => { const x = c.nx ? c.f : (c.a + c.b) / 2, z = c.nz ? c.f : (c.a + c.b) / 2; return x > 10 && z < 22 || x > 1.9 && z < -12 && z > -29 ? CINI : x < -10 && z < 6 && z > -29 || x < -1.9 && z < -7 && z > -29 ? TUGLA : 0; };
  const LEVHA = [['A', 27.93, 14, -PI / 2], ['A', 27.93, -14, -PI / 2], ['A', 16, -25.94, 0], ['B', -27.93, -12, PI / 2], ['B', -21, -25.94, 0]];   // alan harfleri: [harf, x, z, yön]
  for (const c of cephe) {
    const L = c.b - c.a, m = (c.a + c.b) / 2, r = taraf(c); sus(c, m, c.h - .02, L, .26, .3, .06, KENAR); sus(c, m, c.h - .24, L, .12, .16, .03, KOYU);
    if (r) { sus(c, m, 3.05, L, .34, .02, .008, r); for (const e of [-.2, .2]) sus(c, m, 3.05 + e, L, .06, .04, .01, KENAR); } else sus(c, m, 3.05, L, .1, .05, .012, KENAR);
    const n = Math.floor((L - .8) / 2.9); for (let i = 0; i < n; i++) { const u = c.a + L * (i + .5) / n; if (c.nz && abs(c.f) > 34.9 || LEVHA.some(([, x, z]) => c.nx ? abs(c.f - x) < .2 && abs(z - u) < 1.6 : abs(c.f - z) < .2 && abs(x - u) < 1.6)) continue; sus(c, u, 4.02, .86, 1.06, .04, .008, 0x4a443b); sus(c, u, 4.02, .05, 1.06, .06, .02, KOYU); sus(c, u, 3.46, 1.1, .1, .12, .04, KENAR); for (const e of [-1, 1]) sus(c, u + e * .48, 4.02, .1, 1.1, .08, .02, KENAR); sus(c, u, 4.6, 1.1, .14, .1, .03, KENAR); }
  }
  // damda kurşun kubbeler: gökyüzü çizgisi hanı uzaktan da anlatır
  for (const q of bina) { const w = q.b[0] - q.a[0], d = q.b[2] - q.a[2], k = min(w, d), n = Math.floor(max(w, d) / 4.6); if (k < 4.4) continue; const r = min(k * .34, 1.9); for (let i = 0; i < n; i++) { const u = (i + .5) / n - .5, x = (q.a[0] + q.b[0]) / 2 + (w > d ? u * w : 0), z = (q.a[2] + q.b[2]) / 2 + (w > d ? 0 : u * d); put(C(r * 1.06, .5, 16), at(x, q.b[1] + .25, z), KENAR); put(new T.SphereGeometry(r, 16, 7, 0, 2 * PI, 0, PI / 2), at(x, q.b[1] + .5, z), KURSUN); put(C(.05, .6, 6), at(x, q.b[1] + .7 + r, z), 0xb59a55); } }
  for (const q of BOXES) {
    const w = q.b[0] - q.a[0], h = q.b[1] - q.a[1], d = q.b[2] - q.a[2], x = (q.a[0] + q.b[0]) / 2, y = (q.a[1] + q.b[1]) / 2, z = (q.a[2] + q.b[2]) / 2, L = w > d, top = q.b[1];
    // kemer: iki renk taş, geçidin iki yüzünde. Altı düzdür; görünen açıklık mermi geçen açıklıktır
    if (q.g === 'kemer') { const along = abs(w - 1) < .4 || !L && w <= 1.2 ? 2 : 0, N = 9, W = along ? d : w; for (const s of [-1, 1]) for (let i = 0; i < N; i++) { const u = (i + .5) / N - .5, e = 0; put(along ? B(.05, .62, W / N * .96) : B(W / N * .96, .62, .05), along ? at(x + s * (w / 2 + .004), q.a[1] + .31, z + u * W, e) : at(x + u * W, q.a[1] + .31, z + s * (d / 2 + .004), 0, 0, -e), i % 2 ? 0xb58468 : 0xddd3bd); } put(B(w + .12, .14, d + .12), at(x, top, z), KENAR); }
    else if (q.g === 'han') { put(B(w + .2, .2, d + .2), at(x, top + .1, z), KENAR); for (let i = 0; i < 5; i++) put(B(.62, .5, d), at(x + (i - 2) * 1.2, top + .4, z), KENAR); }
    else if (q.g === 'perde') put(B(w + .08, .12, d + .08), at(x, top, z), KENAR);
    else if (q.g === 'sutun') { put(B(w + .05, .3, d + .05), at(x, .15, z), KENAR); put(B(w + .2, .22, d + .2), at(x, top - .11, z), KENAR); put(B(w + .1, .1, d + .1), at(x, top - .28, z), KOYU); }
    else if (q.g === 'tonoz') { const n = Math.floor((L ? w : d) / 1.5); for (let i = 0; i <= n; i++) { const u = (i / n - .5) * ((L ? w : d) - .3); put(L ? B(.16, .16, d) : B(w, .16, .16), at(L ? x + u : x, q.a[1] - .08, L ? z : z + u), AHSAP); } }
    else if (q.g === 'saksi') put(B(w + .05, .07, d + .05), at(x, top - .02, z), KENAR);
    else if (q.g === 'set') { for (const e of [-1, 1]) { put(B(w, .07, .24), at(x, top - .022, z + e * (d / 2 - .1)), KENAR); put(B(.24, .07, d), at(x + e * (w / 2 - .1), top - .023, z), KENAR); } }
    else if (q.g === 'kuyu') { for (const e of [-1, 1]) { put(B(w + .06, .1, .3), at(x, top - .02, z + e * (d / 2 - .12)), KENAR); put(B(.3, .1, d + .06), at(x + e * (w / 2 - .12), top - .021, z), KENAR); } put(B(w - .5, .04, d - .5), at(x, top - .01, z), 0x54493c); for (let i = -2; i <= 2; i++) put(B(.3, .03, d - .52), at(x + i * .34, top + .02, z), i % 2 ? AHSAP : 0x6d5840); }
  }
  // Han kapısının iki yüzünde taş oyma niş: haritanın merkezi, her yerden tanınır
  const nis = draw(560, 460, (g, W, H) => { g.fillStyle = '#b3a78e'; g.fillRect(0, 0, W, H); g.strokeStyle = '#8f8470'; for (const [k, i] of [[7, 10], [3, 26]]) { g.lineWidth = k; g.strokeRect(i, i, W - 2 * i, H - 2 * i); } const kemer = (r, c) => { g.fillStyle = c; g.beginPath(); g.moveTo(W / 2 - r, H - 14); g.lineTo(W / 2 - r, H * .5); g.quadraticCurveTo(W / 2 - r, H * .5 - r * .9, W / 2, H * .5 - r * 1.12); g.quadraticCurveTo(W / 2 + r, H * .5 - r * .9, W / 2 + r, H * .5); g.lineTo(W / 2 + r, H - 14); g.fill(); }; kemer(176, '#4d8a80'); kemer(158, '#d6cbb2'); kemer(140, '#c3b79c');
    for (const s of [-1, 1]) for (const Y of [110, 200, 290, 380]) { g.save(); g.translate(W / 2 + s * 226, Y); for (let i = 0; i < 8; i++) { g.rotate(PI / 4); g.fillStyle = i % 2 ? '#4d8a80' : '#9a5646'; g.beginPath(); g.moveTo(0, 0); g.lineTo(9, -18); g.lineTo(0, -30); g.lineTo(-9, -18); g.fill(); } g.restore(); } rust(g, 0, 0, 0); });
  for (const s of [-1, 1]) { const m = new T.Mesh(new T.PlaneGeometry(5.5, 4.5), new T.MeshLambertMaterial({ map: nis, polygonOffset: true, polygonOffsetFactor: -2, polygonOffsetUnits: -2 })); m.position.set(0, 2.3, 2 + s * .605); m.rotation.y = s > 0 ? 0 : PI; m.receiveShadow = true; scene.add(m); }
  // başlangıç avlularında takım renginde sancaklar, mahzende fenerler
  const sancak = (x, z, r, c) => { put(B(1.1, 1.9, .03), at(x, 4.1, z, 0, r), c); put(B(1.3, .07, .07), at(x, 5.08, z, 0, r), AHSAP); put(B(1.1, .16, .035), at(x, 3.28, z, 0, r), 0xe7dcc0); };
  for (const x of [-8, -4, 4, 8]) { sancak(x, 34.94, PI, 0xc87a3c); sancak(x * .9, -34.94, 0, 0x5486ae); }
  for (const [x, y, z] of MAPS[MAP].lamba) { put(C(.012, .3, 5), at(x, y + .05, z), 0x3c3a36); put(C(.15, .05, 8), at(x, y - .1, z), 0x4a4338); glow.push([C(.1, .2, 8), at(x, y - .23, z), 0xffffff]); put(C(.13, .03, 8), at(x, y - .35, z), 0x4a4338); }
  const std = o => new T.MeshStandardMaterial({ vertexColors: true, roughness: .85, ...o }), add = (l, m, s = true) => { const o = new T.Mesh(weld(l), m); o.castShadow = o.receiveShadow = s; scene.add(o); return o; }; add(p, std()); add(glow, new T.MeshBasicMaterial({ color: 0xffd79a }), false);
  // alan harfleri: girişlerin üstünde, göz hizasının üstünde
  const harf = (t, x, z, ry) => sign(t, 1.5, 1.5, x, 4.05, z, ry, t === 'A' ? '#e9f2ee' : '#f6e6df', .95), plaka = (t, x, z, ry) => { const c = t === 'A' ? CINI : TUGLA, m = new T.Mesh(new T.PlaneGeometry(1.8, 1.8), new T.MeshLambertMaterial({ color: c, polygonOffset: true, polygonOffsetFactor: -2, polygonOffsetUnits: -2 })); m.position.set(x, 4.05, z); m.rotation.y = ry; scene.add(m); harf(t, x + sin(ry) * .02, z + cos(ry) * .02, ry); };
  for (const [t, x, z, r] of LEVHA) { const q = cephe.some(c => c.nx ? abs(c.f - x) < .2 && z > c.a + .9 && z < c.b - .9 : abs(c.f - z) < .2 && x > c.a + .9 && x < c.b - .9); if (q) plaka(t, x, z, r); }

  // ---- Uzak ---- alçak tepeler, kuzeyde gözetleme kulesi, güneyde kale: hangi yöne bakıldığı çatıların üstünden anlaşılır
  const far = [], tone = [0xcfc4aa, 0xc6baa0, 0xd6ccb6], hill = (x, z, r, h, c) => far.push([new T.SphereGeometry(1, 20, 8, 0, 2 * PI, 0, PI / 2).scale(r, h, r), at(x, -.4, z), c]); hill(140, -60, 70, 26, 0xb3a78a); hill(60, -150, 80, 24, 0xb0a68c); hill(-110, -110, 80, 30, 0xaaa189); hill(-150, 60, 74, 22, 0xb6aa8c); hill(40, 160, 80, 24, 0xb3a88e);
  for (let i = 0; i < 30; i++) { const a = i / 30 * 2 * PI + rnd() * .1, r = 56 + rnd() * 12, h = 6 + rnd() * 5; far.push([B(8 + rnd() * 5, h, 8), at(cos(a) * r, h / 2 - .3, sin(a) * r, 0, -a), tone[i % 3]]); }
  { const c = 0xc9bda2, x = 6, z = -54; far.push([B(6, 20, 6), at(x, 10, z), c], [B(7, .7, 7), at(x, 20.2, z), KENAR], [C(2.2, 4, 12), at(x, 22.4, z), c], [new T.SphereGeometry(2.3, 14, 6, 0, 2 * PI, 0, PI / 2), at(x, 24.4, z), KURSUN]); for (const e of [-14, 0, 14]) { far.push([C(4, 13 + (e ? 0 : 3), 12), at(-6 + e, 6.5, 56), 0xb9ab8c]); for (let i = 0; i < 6; i++) far.push([B(1.1, 1.1, 1.1), at(-6 + e + cos(i * PI / 3) * 3.6, 13.4 + (e ? 0 : 1.5), 56 + sin(i * PI / 3) * 3.6), 0xb9ab8c]); } far.push([B(28, 9, 2.4), at(-6, 4.5, 56), 0xb2a486]); }
  add(far, new T.MeshLambertMaterial({ vertexColors: true }), false); const yer = new T.Mesh(new T.CircleGeometry(190, 40).rotateX(-PI / 2), new T.MeshLambertMaterial({ color: 0xb0a485 })); yer.position.y = -.3; scene.add(yer);

  // ---- Canlı ---- süzülen kuşlar
  const wing = new T.BufferGeometry(); wing.setAttribute('position', new T.Float32BufferAttribute([0, 0, -.1, 0, 0, .12, .45, .08, .03, 0, 0, -.1, .45, .08, .03, .5, .08, -.05, .45, .08, .03, .95, .02, .1, .5, .08, -.05], 3)); const wm = new T.MeshBasicMaterial({ color: 0x6f7680, side: T.DoubleSide }), kus = Array.from({ length: 4 }, (_, i) => { const g = new T.Group(), l = new T.Mesh(wing, wm), r = new T.Mesh(wing, wm); r.scale.x = -1; g.add(l, r); g.scale.setScalar(.7); scene.add(g); return { g, l, r, a: i * 1.5, d: 26 + i * 6, y: 20 + i % 3 * 4, s: .17 + i % 2 * .05 }; });
  return t => { for (const b of kus) { const a = b.a + t * b.s; b.g.position.set(sin(a) * b.d, b.y + sin(t * .5 + b.a), cos(a) * b.d); b.g.rotation.y = a + PI / 2; b.g.rotation.z = .25; const f = sin(t * 7 + b.a * 3) * .5 * max(0, sin(t * .7 + b.a * 2) + .5) + .1; b.l.rotation.z = f; b.r.rotation.z = -f; } };
}
