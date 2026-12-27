// ara.* -> insan.bin.gz: üç ayrıntı kademesi (aynı köşe dizisi, ayrı üçgen listeleri).  node lod.mjs <ara klasörü> <çıktı>
import { readFileSync as oku, writeFileSync as yaz } from 'fs'; import { gzipSync } from 'zlib'; import { createRequire } from 'module';
const { MeshoptSimplifier: M } = createRequire(process.cwd() + '/')('meshoptimizer'); await M.ready;
const [A, C] = process.argv.slice(2), H = JSON.parse(oku(A + '/ara.json')), v = oku(A + '/ara.v'), ib = oku(A + '/ara.i'), I = new Uint32Array(ib.buffer.slice(ib.byteOffset, ib.byteOffset + ib.length)), n = H.kose, B = v.length / n;
const dv = new DataView(v.buffer, v.byteOffset, v.length), P = new Float32Array(n * 3), N = new Float32Array(n * 4); for (let i = 0; i < n; i++) { for (let k = 0; k < 3; k++) { P[i * 3 + k] = dv.getFloat32(i * B + k * 4, true); N[i * 4 + k] = dv.getInt8(i * B + 12 + k) / 127; } N[i * 4 + 3] = v[i * B + 28 + 3 - 3] / 7; }
// grup: [malzeme, üçgen]; kıl yalnız yakında, orta ve uzakta boyanmış gölge yeter
const ORAN = [[1, .30, .055], [1, .4, .1], [1, 0, 0], [1, .30, .05], [1, .5, .08], [1, .3, .05], [1, .3, .05], [1, .12, 0]], L = [[], [], []]; let o = 0;
for (const [m, t] of H.grup) { const g = I.subarray(o, o + t * 3); o += t * 3; for (let k = 0; k < 3; k++) { const r = ORAN[m][k]; if (!r) continue; if (r === 1) { L[k].push(g); continue; } const [s] = M.simplifyWithAttributes(g, P, 3, N, 4, [.6, .6, .6, .2], null, Math.floor(t * r) * 3, k === 1 ? .02 : .12, k === 2 ? ['Permissive'] : []); L[k].push(s); } }
const ix = L.map(l => { const r = new Uint32Array(l.reduce((a, b) => a + b.length, 0)); let p = 0; for (const x of l) { r.set(x, p); p += x.length; } return r; }), kes = ix.map(x => x.length);
const mor = oku(A + '/ara.m'), kum = oku(A + '/ara.k'); H.kademe = kes; H.kosebayt = B; H.morbayt = mor.length; H.kumbayt = kum.length; let h = Buffer.from(JSON.stringify(H)); h = Buffer.concat([h, Buffer.alloc((4 - (h.length + 4) % 4) % 4, 32)]); const u = Buffer.alloc(4); u.writeUInt32LE(h.length);
const s = gzipSync(Buffer.concat([u, h, v, ...ix.map(x => Buffer.from(x.buffer)), mor, kum]), { level: 9 }); yaz(C, s); console.log('üçgen', kes.map(x => x / 3), 'dosya', s.length);
