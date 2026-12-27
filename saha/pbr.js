// Saha: süslerin (saçak, kasa, kiriş, kapı, demir) malzemesi. Parçalar renginden ahşap, metal ya da taş diye ayrılır, her biri kendi taranmış dokusunu giyer.
// Doku her parçaya metre ölçüsünde sarılır; ahşabın damarı parçanın uzun kenarı boyunca akar.
import * as T from './three.module.min.js';
// "nr" resmi: R,G normal; B pürüzlülük. Normalin z'si buradan açılır
export const NMAP = T.ShaderChunk.normal_fragment_maps.replace('mapN.xy *= normalScale;', 'mapN.z = sqrt( max( .02, 1. - dot( mapN.xy, mapN.xy ) ) ); mapN.xy *= normalScale;'), ROUGH = T.ShaderChunk.roughnessmap_fragment.replace('texelRoughness.g', 'texelRoughness.b');
// dokuların ortalama rengi (doğrusal): doku buna bölünür, parçanın kendi rengi bozulmaz
const ORT = {}; function ortalama(t) { if (ORT[t.uuid]) return ORT[t.uuid]; const c = document.createElement('canvas'), g = c.getContext('2d', { willReadFrequently: true }); c.width = c.height = 32; g.drawImage(t.image, 0, 0, 32, 32); const d = g.getImageData(0, 0, 32, 32).data, s = [0, 0, 0]; for (let i = 0; i < d.length; i += 4) for (let k = 0; k < 3; k++) s[k] += (d[i + k] / 255) ** 2.2 / 1024; return ORT[t.uuid] = s; }
const nr = (m, ad) => { m.customProgramCacheKey = () => 'sus' + ad; m.onBeforeCompile = s => { s.fragmentShader = s.fragmentShader.replace('#include <normal_fragment_maps>', NMAP).replace('#include <roughnessmap_fragment>', ROUGH); }; return m; };
/** A: indirilmiş dokular. ad: dokunun adı. renkli: doku kendi rengiyle görünür, parça rengi yalnız ton verir */
export function malzeme(A, ad, o = {}, renkli = false) { const m = new T.MeshStandardMaterial({ vertexColors: true, map: A[ad], normalMap: A[ad + '-nr'], roughnessMap: A[ad + '-nr'], ...o }); if (!renkli) { const s = ortalama(A[ad]); m.color.setRGB(...s.map(v => 1 / Math.max(.02, v))); } return nr(m, ad); }
/** Parçanın doku koordinatı: boy metre başına, k: karonun metre boyu */
export function sar(parca, k, sira = 0) {
  const g = parca[0], p = g.attributes.position, n = g.attributes.normal; g.computeBoundingBox(); const s = g.boundingBox.getSize(new T.Vector3()).toArray(), uzun = s.indexOf(Math.max(...s)), u = new Float32Array(p.count * 2), kx = (sira * .377) % 1, ky = (sira * .619) % 1;
  for (let i = 0; i < p.count; i++) { const P = [p.getX(i), p.getY(i), p.getZ(i)], N = [n.getX(i), n.getY(i), n.getZ(i)].map(Math.abs), e = N.indexOf(Math.max(...N)), [a, b] = [0, 1, 2].filter(x => x !== e), v = b === uzun || a !== uzun && b === 1 ? b : a, w = v === a ? b : a; u[i * 2] = P[w] / k + kx; u[i * 2 + 1] = P[v] / k + ky; }
  g.setAttribute('uv', new T.BufferAttribute(u, 2)); return parca;
}
const c = new T.Color(), H = {}; const tur = (renk, boya) => { c.set(renk ?? 0xffffff); c.getHSL(H, T.SRGBColorSpace); return H.s > .16 && H.h > .066 && H.h < .125 && H.l < .53 || boya && H.h > .15 && H.h < .5 && H.l < .5 ? 'ahsap' : H.l < .42 && H.s < .2 ? 'demir' : 'tas'; };
/** Süsleri malzemesine göre ayırır ve sahneye koyar */
export function susler(A, scene, weld, p, tas = 'siva', o = {}) {
  const l = { ahsap: [], demir: [], tas: [] }; p.forEach((q, i) => { const t = tur(q[2], o.boyali); l[t].push(sar(q, t === 'ahsap' ? 1.1 : t === 'demir' ? 1.6 : 2.2, i)); });
  const M = { ahsap: () => malzeme(A, 'tahta', { normalScale: new T.Vector2(1.2, 1.2) }), demir: () => malzeme(A, 'duvar', { roughness: .7, metalness: .3, normalScale: new T.Vector2(.5, .5) }), tas: () => malzeme(A, tas, o.roughness ? { roughness: o.roughness } : {}) };
  for (const [t, q] of Object.entries(l)) { if (!q.length) continue; const m = new T.Mesh(weld(q), M[t]()); m.castShadow = m.receiveShadow = true; scene.add(m); }
}
