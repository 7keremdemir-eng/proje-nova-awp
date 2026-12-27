// ara.* -> insan.bin.gz: beş ayrıntı kademesi ve kendi bedenin listesi (aynı köşe dizisi, ayrı üçgen listeleri).  node lod.mjs <ara klasörü> <çıktı>
import { readFileSync as oku, writeFileSync as yaz } from 'fs'; import { gzipSync } from 'zlib'; import { createRequire } from 'module';
const { MeshoptSimplifier: M, MeshoptEncoder: E } = createRequire(process.cwd() + '/')('meshoptimizer'); await M.ready; await E.ready;
const [A, C] = process.argv.slice(2), H = JSON.parse(oku(A + '/ara.json')), v = oku(A + '/ara.v'), ib = oku(A + '/ara.i'), I = new Uint32Array(ib.buffer.slice(ib.byteOffset, ib.byteOffset + ib.length)), n = H.kose, B = v.length / n;
const dv = new DataView(v.buffer, v.byteOffset, v.length), P = new Float32Array(n * 3), N = new Float32Array(n * 4); for (let i = 0; i < n; i++) { for (let k = 0; k < 3; k++) { P[i * 3 + k] = dv.getFloat32(i * B + k * 4, true); N[i * 4 + k] = dv.getInt8(i * B + 12 + k) / 127; } N[i * 4 + 3] = v[i * B + 28 + 3 - 3] / 7; }
// grup: [malzeme, üçgen]; kıl yalnız yakında, orta ve uzakta boyanmış gölge yeter
const ORAN = [[1, .50, .30, .12, .055], [1, .7, .4, .2, .1], [1, 0, 0, 0, 0], [1, .60, .30, .12, .05], [1, .7, .5, .2, .08], [1, .6, .3, .12, .05], [1, .6, .3, .12, .05], [1, .30, .12, 0, 0]], TEL = [1, 2, 4], HATA = [0, .008, .02, .06, .12], N_ = 5;
// kendi beden (birinci şahıs): başa bağlı köşeler çizilmez, saç, göz ve diş hiç gönderilmez
const L = Array.from({ length: N_ + 1 }, () => []), B0 = H.kemik.indexOf('neck02'), B1 = H.kemik.indexOf('clavicle.L'), bas = k => v[k * B + 20] >= B0 && v[k * B + 20] < B1; let o = 0;
for (const [m, t, sinif, telUc] of H.grup) { const g = I.subarray(o, o + t * 3); o += t * 3; for (let k = 0; k < N_; k++) {
  if (m === 2 && sinif) { if (sinif === 2) { L[k].push(g); continue; } const a = TEL[k]; if (!a || (a === 4 && telUc < 9)) continue; if (a === 1) { L[k].push(g); continue; } const c = g.length / 3 / telUc; for (let j = 0; j < c; j += a) L[k].push(g.subarray(j * telUc * 3, (j + 1) * telUc * 3)); continue; }
  const r = ORAN[m][k]; if (!r) continue; if (r === 1) { L[k].push(g); continue; } const [s] = M.simplifyWithAttributes(g, P, 3, N, 4, [.6, .6, .6, .2], null, Math.floor(t * r) * 3, HATA[k], k === 4 ? ['Permissive'] : []); L[k].push(s); }
  if (m !== 1 && m !== 2 && m !== 7) { const a = []; for (let j = 0; j < g.length; j += 3) if (m === 3 || !(bas(g[j]) && bas(g[j + 1]) && bas(g[j + 2]))) a.push(g[j], g[j + 1], g[j + 2]); L[N_].push(Uint32Array.from(a)); } }
// köşe önbelleği: komşu üçgenler art arda gelir, aynı köşe yeniden hesaplanmaz (sıra değişir, biçim değişmez)
const acmr = l => { let h = 0, n = 0; const q = new Map(); for (const g of l) for (const x of g) { n++; if (!q.has(x) || h - q.get(x) >= 32) { q.set(x, h++); } } return (h / (n / 3)).toFixed(2); };
const dizi = g => { const uq = [...new Set(g)], ters = new Map(uq.map((x, i) => [x, i])), y = Uint32Array.from(g, x => ters.get(x)); const [re] = E.reorderMesh(y, true, false), geri = new Uint32Array(uq.length); re.forEach((yeni, es) => { if (yeni < uq.length) geri[yeni] = uq[es]; }); return y.map(x => geri[x]); };
const once = L.map(acmr); for (const l of L) for (let k = 0; k < l.length; k++) if (l[k].length > 300) l[k] = dizi(l[k]); console.log('üçgen başına köşe hesabı', once.join(' '), '->', L.map(acmr).join(' '));
const ix = L.map(l => { const r = new Uint32Array(l.reduce((a, b) => a + b.length, 0)); let p = 0; for (const x of l) { r.set(x, p); p += x.length; } return r; }), kes = ix.map(x => x.length);
const mor = oku(A + '/ara.m'), kum = oku(A + '/ara.k'); H.kademe = kes; H.kosebayt = B; H.morbayt = mor.length; H.kumbayt = kum.length; let h = Buffer.from(JSON.stringify(H)); h = Buffer.concat([h, Buffer.alloc((4 - (h.length + 4) % 4) % 4, 32)]); const u = Buffer.alloc(4); u.writeUInt32LE(h.length);
const s = gzipSync(Buffer.concat([u, h, v, ...ix.map(x => Buffer.from(x.buffer)), mor, kum]), { level: 9 }); yaz(C, s); console.log('üçgen', kes.map(x => x / 3), 'dosya', s.length);
