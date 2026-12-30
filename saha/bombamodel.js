// Saha: kurulan bombanın modeli. Bez sarılı kalıplar, kayışlar, vidalı denetim kutusu, gömme ekran, basınca inen on tuş, kablolar ve anten.
import * as T from './three.module.min.js';
import { silahMal, katla } from './silahmal.js?v=2';
const at = (x, y, z, rx = 0, ry = 0, rz = 0) => new T.Matrix4().compose(new T.Vector3(x, y, z), new T.Quaternion().setFromEuler(new T.Euler(rx, ry, rz)), new T.Vector3(1, 1, 1)), C = (r, l, n = 12, r2 = r) => new T.CylinderGeometry(r2, r, l, n);
/** Köşesi yuvarlak kutu */
const R = (w, h, d, r = .006) => { const g = new T.BoxGeometry(1, 1, 1, 3, 3, 3), p = g.attributes.position, n = g.attributes.normal, H = [w / 2 - r, h / 2 - r, d / 2 - r]; for (let i = 0; i < p.count; i++) { const v = [p.getX(i), p.getY(i), p.getZ(i)], e = v.map(x => Math.abs(x) > .49 ? Math.sign(x) : 0), l = Math.hypot(...e); p.setXYZ(i, ...v.map((x, k) => Math.sign(x) * H[k] + e[k] / l * r)); n.setXYZ(i, e[0] / l, e[1] / l, e[2] / l); } return g; };
export const TUS = i => [-.0855 + i % 5 * .0405, .0195 + (i / 5 | 0) * .0405], UST = .1615, BOY = .009;
const YAZI = ['1', '2', '3', '4', '5', '6', '7', '8', '9', 'OK']; let yaziT = null;
function yazi() { if (yaziT) return yaziT; const c = document.createElement('canvas'), g = c.getContext('2d'); c.width = 320; c.height = 128; for (let i = 0; i < 10; i++) { const x = i % 5 * 64, y = (i / 5 | 0) * 64; g.fillStyle = i === 9 ? '#8e2f24' : '#3f4543'; g.fillRect(x, y, 64, 64); g.fillStyle = '#e4e2d8'; g.font = `800 ${i === 9 ? 27 : 36}px Nova,sans-serif`; g.textAlign = 'center'; g.textBaseline = 'middle'; g.fillText(YAZI[i], x + 32, y + 34); } yaziT = new T.CanvasTexture(c); yaziT.colorSpace = T.SRGBColorSpace; yaziT.anisotropy = 4; return yaziT; }
/** weld: parça birleştirici; bez: dokuma dokusu; elde: birinci şahıs modeli (tuşları ayrı ayrı iner) */
export function bombaModeli(weld, bez, elde) {
  const g = new T.Group(), P = [], put = (q, m, c, k = 2) => P.push([q, m, c, k]), K = 0x1d2124, golge = m => { m.castShadow = true; g.add(m); return m; };
  // kalıplar: bez kaplı, kenarları yumuşak
  { const l = []; for (const x of [-.13, 0, .13]) l.push([R(.122, .1, .3, .014), at(x, .06, 0), 0xb09a68]); const q = weld(l), p = q.attributes.position, n = q.attributes.normal, u = new Float32Array(p.count * 2); for (let i = 0; i < p.count; i++) { const e = [n.getX(i), n.getY(i), n.getZ(i)].map(Math.abs), k = e.indexOf(Math.max(...e)); u[i * 2] = (k === 0 ? p.getZ(i) : p.getX(i)) * 9; u[i * 2 + 1] = (k === 1 ? p.getZ(i) : p.getY(i)) * 9; } q.setAttribute('uv', new T.BufferAttribute(u, 2)); golge(new T.Mesh(q, new T.MeshStandardMaterial({ map: bez, bumpMap: bez, bumpScale: 2.2, vertexColors: true, roughness: .93 }))); }
  // kayışlar, tokalar, taban
  for (const z of [-.112, .112]) { put(R(.412, .107, .03, .006), at(0, .06, z), 0x2b2824); put(R(.05, .012, .042, .003), at(-.15, .116, z), 0x8d9296, 0); put(R(.03, .014, .02, .002), at(-.15, .117, z), 0x26282a, 0); } put(R(.4, .012, .3, .004), at(0, .007, 0), 0x24221f);
  // denetim kutusu: gövde, çerçeve, ekran yuvası, vidalar, anahtar ve koruması
  put(R(.246, .052, .206, .008), at(0, .134, 0), K); put(R(.128, .006, .072, .003), at(-.0475, UST, -.047), 0x0b0d0e); for (const [w, d, x, z] of [[.136, .008, -.0475, -.086], [.136, .008, -.0475, -.008], [.008, .086, -.1155, -.047], [.008, .086, .0205, -.047]]) put(R(w, .011, d, .002), at(x, UST + .002, z), 0x33393b);
  for (const x of [-.114, .114]) for (const z of [-.094, .094]) { put(C(.0052, .003, 14), at(x, UST - .0005, z), 0xa2a6a8, 0); put(new T.BoxGeometry(.0078, .001, .0014), at(x, UST + .0012, z, 0, .6), 0x1a1c1e, 0); }
  put(R(.05, .006, .05, .002), at(.075, UST, -.04), 0x4a2a22); put(C(.007, .012, 14), at(.075, UST + .004, -.034), 0xb7bbbc, 0); put(C(.0034, .026, 10, .0046), at(.075, UST + .016, -.03, .45), 0xd2d5d6, 0);
  // anten ve kablo bağlantı ucu
  put(C(.0085, .016, 14), at(.105, .165, -.078), 0x8d9296, 0); put(C(.0042, .13, 10, .003), at(.105, .235, -.078), 0x101213); put(C(.0055, .008, 10), at(.105, .302, -.078), 0x101213); put(R(.15, .02, .016, .003), at(0, .15, -.108), 0x3a3f41); for (const x of [-.055, 0, .055]) { put(C(.007, .012, 12), at(x, .15, -.119, Math.PI / 2), 0xc7a34a, 0); put(C(.008, .014, 12), at(x * 1.7, .112, -.133), 0xc7a34a, 0); }
  golge(new T.Mesh(katla(weld, P), silahMal()));
  // ekran
  const cv = document.createElement('canvas'); cv.width = 176; cv.height = 96; const t = new T.CanvasTexture(cv); t.colorSpace = T.SRGBColorSpace; const yuz = new T.Mesh(new T.PlaneGeometry(.122, .0665), new T.MeshBasicMaterial({ map: t })); yuz.rotation.x = -Math.PI / 2; yuz.position.set(-.0475, UST + .0036, -.047); g.add(yuz); g.userData.yuz = { cv, m: yuz.material, v: null };
  // tuşlar: gövdesi kauçuk, üstünde rakam. Elde tutulan modelde her biri ayrı iner
  const mt = new T.MeshStandardMaterial({ map: yazi(), roughness: .72 }), tus = i => { const q = R(.032, BOY, .032, .0035), p = q.attributes.position, u = q.attributes.uv; for (let j = 0; j < p.count; j++) { const x = p.getX(j) / .032 * .92 + .5, z = p.getZ(j) / .032 * .92 + .5; u.setXY(j, (i % 5 + x) / 5, 1 - ((i / 5 | 0) + z) / 2); } return q; };
  g.userData.tus = []; const L = []; for (let i = 0; i < 10; i++) { const [x, z] = TUS(i), y = UST + BOY / 2 + .0006; if (elde) { const m = new T.Mesh(tus(i), mt); m.position.set(x, y, z); m.userData.y = y; g.add(m); g.userData.tus.push(m); } else L.push([tus(i), at(x, y, z), 0xffffff]); } if (L.length) g.add(new T.Mesh(weld(L), mt));
  // kablolar: imhada tek tek kesilir
  g.userData.tel = [[0xb8372a, -.055, .05], [0x2c66a6, .0, .062], [0xcfa936, .055, .05]].map(([c, x, k]) => golge(new T.Mesh(new T.TubeGeometry(new T.CatmullRomCurve3([new T.Vector3(x, .15, -.124), new T.Vector3(x * 1.15, .15 + k * .3, -.145), new T.Vector3(x * 1.5, .13 + k * .25, -.158), new T.Vector3(x * 1.7, .117, -.134)]), 22, .0048, 9), new T.MeshStandardMaterial({ color: c, roughness: .42 }))));
  return g;
}
/** Ekranı çizer. n: kalan saniye (kurulmamışsa -1), hane: girilen basamak sayısı */
export function ekran(g, n, on, hane = 0) {
  const y = g.userData.yuz, a = n + (on && n > 0 ? 'x' : '') + '/' + hane; if (y.v === a) return; y.v = a; const c = y.cv.getContext('2d'), k = n > 0; c.fillStyle = k ? '#1c0604' : '#0d1410'; c.fillRect(0, 0, 176, 96); c.fillStyle = k ? on ? '#ff6a50' : '#e8432e' : '#7fbf8e'; c.font = '700 54px Nova,monospace'; c.textAlign = 'center'; c.textBaseline = 'middle'; c.fillText(k ? '0:' + String(n).padStart(2, '0') : hane ? '*'.repeat(Math.min(7, hane)) : '-:--', 88, hane && !k ? 62 : 51); c.fillStyle = '#00000038'; for (let i = 0; i < 96; i += 3) c.fillRect(0, i, 176, 1); y.m.map.needsUpdate = true;
}
