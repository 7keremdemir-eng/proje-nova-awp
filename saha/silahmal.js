// Saha: elde tutulan nesnelerin malzemesi. Çelik, ceviz ve polimer tek malzemede üç kat dokudur; doku nesneye üç yönden sarılır, hiçbir yüzde uzamaz.
// Köşede iki sayı taşınır: mal (0 çelik, 1 ceviz, 2 polimer) ve ao (köşe gölgesi, 0–1).
import * as T from './three.module.min.js';
let RENK = null, YUZEY = null, mal = null;
const dizi = (img, srgb) => { const n = 512, c = document.createElement('canvas'), g = c.getContext('2d', { willReadFrequently: true }); c.width = n; c.height = n * 3; g.drawImage(img, 0, 0, n, n * 3); const t = new T.DataArrayTexture(new Uint8Array(g.getImageData(0, 0, n, n * 3).data.buffer), n, n, 3); t.wrapS = t.wrapT = T.RepeatWrapping; t.magFilter = T.LinearFilter; t.minFilter = T.LinearMipmapLinearFilter; t.generateMipmaps = true; t.anisotropy = 4; if (srgb) t.colorSpace = T.SRGBColorSpace; t.needsUpdate = true; return t; };
export async function malYukle() { const L = new T.ImageLoader(), [a, b] = await Promise.all(['mal', 'mal-nr'].map(k => L.loadAsync(`saha/doku/${k}.webp?v=1`))); RENK = dizi(a, true); YUZEY = dizi(b, false); }
const BAS = '\nprecision highp sampler2DArray; varying vec3 vNes, vNon; varying vec2 vMal; uniform sampler2DArray malR, malN; uniform mat3 normalMatrix;\n';
/** Silahın malzemesi: herkes aynısını kullanır */
export function silahMal() {
  if (mal) return mal; const m = mal = new T.MeshStandardMaterial({ vertexColors: true, roughness: 1, metalness: 1 }); m.customProgramCacheKey = () => 'silahmal'; m.onBeforeCompile = s => {
    s.uniforms.malR = { value: RENK }; s.uniforms.malN = { value: YUZEY };
    s.vertexShader = s.vertexShader.replace('#include <common>', '#include <common>\nattribute vec2 mal; varying vec3 vNes, vNon; varying vec2 vMal;').replace('#include <begin_vertex>', '#include <begin_vertex>\nvNes = position; vNon = normal; vMal = mal;');
    s.fragmentShader = s.fragmentShader.replace('#include <common>', '#include <common>' + BAS).replace('#include <map_fragment>', `float kat = floor( vMal.x + .5 ), olc = kat < .5 ? 5.5 : kat < 1.5 ? 3.4 : 7.; vec3 ag = pow( abs( vNon ), vec3( 6. ) ); ag /= ag.x + ag.y + ag.z + 1e-5; vec3 pn = vNes * olc;
 vec3 r1 = texture( malR, vec3( pn.zy, kat ) ).rgb, r2 = texture( malR, vec3( pn.zx + .37, kat ) ).rgb, r3 = texture( malR, vec3( pn.xy + .71, kat ) ).rgb; diffuseColor.rgb *= ( r1 * ag.x + r2 * ag.y + r3 * ag.z ) * 1.6;
 vec3 n1 = texture( malN, vec3( pn.zy, kat ) ).rgb, n2 = texture( malN, vec3( pn.zx + .37, kat ) ).rgb, n3 = texture( malN, vec3( pn.xy + .71, kat ) ).rgb; float puruz = n1.b * ag.x + n2.b * ag.y + n3.b * ag.z, ortu = vMal.y;
 vec3 egim = vec3( 0., n1.g - .5, n1.r - .5 ) * ag.x + vec3( n2.g - .5, 0., n2.r - .5 ) * ag.y + vec3( n3.r - .5, n3.g - .5, 0. ) * ag.z;`)
      .replace('#include <roughnessmap_fragment>', 'float roughnessFactor = clamp( puruz + .18 * ( 1. - ortu ), .12, 1. );').replace('#include <metalnessmap_fragment>', 'float metalnessFactor = kat < .5 ? .82 : 0.;')
      .replace('#include <normal_fragment_maps>', 'normal = normalize( normal + normalMatrix * egim * 1.6 );')
      .replace('#include <aomap_fragment>', 'float golge = mix( .22, 1., ortu ); reflectedLight.indirectDiffuse *= golge; reflectedLight.directDiffuse *= mix( .6, 1., ortu ); reflectedLight.indirectSpecular *= golge * golge; reflectedLight.directSpecular *= mix( .45, 1., ortu );');
  }; return m;
}
/** Eldivenin derisi: el dokusunun üstüne ince gözenek */
export function deriEk(m, k = 9) { m.customProgramCacheKey = () => 'deri'; m.onBeforeCompile = s => { s.uniforms.malN = { value: YUZEY }; s.fragmentShader = s.fragmentShader.replace('#include <common>', '#include <common>\nprecision highp sampler2DArray; uniform sampler2DArray malN;').replace('#include <roughnessmap_fragment>', `vec3 dn = texture( malN, vec3( vMapUv * ${k.toFixed(1)}, 2. ) ).rgb; float dy = 1. - smoothstep( .8, 2.5, length( vViewPosition ) ), roughnessFactor = clamp( roughness + ( dn.b - .6 ) * 1.5 * dy, .3, 1. );`).replace('#include <normal_fragment_maps>', `#include <normal_fragment_maps>
{ vec3 dx = dFdx( vViewPosition ), dy2 = dFdy( vViewPosition ); vec2 ux = dFdx( vMapUv ), uy = dFdy( vMapUv ); vec3 Tn = normalize( dx * uy.y - dy2 * ux.y + 1e-7 ), Bn = normalize( dy2 * ux.x - dx * uy.x + 1e-7 ); normal = normalize( normal - ( Tn * ( dn.r - .5 ) + Bn * ( dn.g - .5 ) ) * .9 * dy ); }`); }; return m; }
/** Parçaları birleştirir: [geometri, matris, renk, kat] */
export function katla(weld, l) { const g = weld(l), n = g.attributes.position.count, a = new Float32Array(n * 2); let i = 0; for (const [q, , , k = 2] of l) for (let j = 0; j < q.attributes.position.count; j++, i++) { a[i * 2] = k; a[i * 2 + 1] = 1; } g.setAttribute('mal', new T.BufferAttribute(a, 2)); return g; }
// Tetiklerin gövde ağındaki yeri: [y alt, y üst, z ön, z arka] (silahın kendi ekseni, metre)
const TFK = [.017, .0402, -.0685, -.0555], TETIK = { 0: TFK, 12: TFK, 13: TFK, 14: TFK, 15: TFK, 1: [-.029, .005, -.064, -.039], 2: [-.019, .014, -.056, -.044], 3: [.004, .039, -.089, -.071], 4: [.034, .059, -.061, -.040], 9: [.002, .035, -.083, -.073], 10: [.020, .046, -.071, -.053], 11: [.002, .029, -.053, -.031] };
/** Tetiği gövdeden ayırır: [gövde, tetik, tetiğin dönme yeri] ya da null */
export function tetikAyir(g, no) {
  const k = TETIK[no]; if (!k) return null; const p = g.attributes.position, I = g.index.array, a = [], b = [], ic = i => Math.abs(p.getX(i)) < .0062 && p.getY(i) > k[0] && p.getY(i) < k[1] && p.getZ(i) > k[2] && p.getZ(i) < k[3]; for (let i = 0; i < I.length; i += 3) (ic(I[i]) && ic(I[i + 1]) && ic(I[i + 2]) ? b : a).push(I[i], I[i + 1], I[i + 2]); if (!b.length) return null;
  const kop = l => { const q = new T.BufferGeometry(); for (const n in g.attributes) q.setAttribute(n, g.attributes[n]); q.setIndex(l); return q; }; return [kop(a), kop(b), [0, k[1] - .003, (k[2] + k[3]) / 2]];
}
