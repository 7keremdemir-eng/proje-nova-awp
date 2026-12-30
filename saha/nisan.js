// Saha: nişangâh ayarı ve Counter-Strike 2 nişangâh kodu. Ekrandan bağımsızdır, yapim/test.mjs ile denenir.
// Ölçüler CS2'nin Eylül 2026'dan beri kullandığı gibi pikseldir; 1080 satırlık ekrana göre yazılır, ekrana göre büyür.
// Kodun bayt düzeni: github.com/akiver/csgo-sharecode (MIT)
const HARF = 'ABCDEFGHJKLMNOPQRSTUVWXYZabcdefhijkmnopqrstuvwxyz23456789', T = BigInt(HARF.length), kis = (x, a, b) => Math.min(b, Math.max(a, x)), yar = x => Math.round(x * 2) / 2;
/** nst: 0 sabit, 1 dinamik; nuz uzunluk, nka kalınlık, nbo ortadan boşluk, ndi dış çizgi (0 yok), nnk orta nokta, ntb T biçimi, nr ng nb renk, nal görünürlük */
export const ILK = { nst: 1, nuz: 8, nka: 2, nbo: 3, ndi: 1.5, nnk: true, ntb: false, nkz: true, nr: 255, ng: 255, nb: 255, nal: 255 };
export const ARALIK = { nst: [0, 1], nuz: [0, 60], nka: [0, 12], nbo: [-20, 40], ndi: [0, 4], nr: [0, 255], ng: [0, 255], nb: [0, 255], nal: [30, 255] };
export const RENK = [['Beyaz', 255, 255, 255], ['Kırmızı', 250, 50, 50], ['Yeşil', 50, 250, 50], ['Sarı', 250, 250, 50], ['Mavi', 80, 120, 255], ['Turkuaz', 50, 250, 250], ['Pembe', 255, 106, 213]];
export const HAZIR = [['Klasik', { nst: 0, nuz: 11, nka: 2, nbo: 5, ndi: 1, nnk: false, ntb: false }], ['Küçük', { nst: 0, nuz: 5, nka: 2, nbo: 2, ndi: 0, nnk: false, ntb: false }], ['Nokta', { nst: 0, nuz: 0, nka: 4, nbo: 0, ndi: 1, nnk: true, ntb: false }], ['Artı', { nst: 0, nuz: 7, nka: 2, nbo: 0, ndi: 1, nnk: false, ntb: false }], ['Dinamik', { nst: 1, nuz: 8, nka: 2, nbo: 3, ndi: 1.5, nnk: true, ntb: false }]];
/** Eski ayardan (beş renk, üç boy) yeniye */
export const eskiden = o => { const k = [.75, 1, 1.5][o.nboy] || 1, [r, g, b] = [[255, 255, 255], [77, 255, 106], [255, 233, 77], [77, 243, 255], [255, 106, 213]][o.nrenk] || [255, 255, 255]; return { nuz: 8 * k, nka: 1 + k, nr: r, ng: g, nb: b }; };

const topla = b => b.slice(1).reduce((a, x) => a + x, 0) & 255, i8 = x => x << 24 >> 24;
function bayt(s, n) { let v = 0n; for (const c of [...s].reverse()) v = v * T + BigInt(HARF.indexOf(c)); const h = v.toString(16).padStart(n * 2, '0'); if (h.length > n * 2) return null; const b = h.match(/../g).map(x => parseInt(x, 16)); return b[0] === topla(b) ? b : null; }
const duz = o => { for (const k in ARALIK) if (k in o) o[k] = kis(o[k], ...ARALIK[k]); return o; }, hareketli = s => [0, 2, 3, 5].includes(s) ? 1 : 0;
/** CS2 kodu → ayar; tanınmayan kodda null. Yeni (CS…) ve eski (CSGO-…) biçimlerin hepsini okur */
export function oku(kod) {
  kod = String(kod || '').trim(); const A = `[${HARF}]`; let b;
  if (new RegExp(`^CS${A}{44}$`).test(kod)) {
    b = bayt(kod.slice(2), 32); if (!b || b[1] !== 1) return null; const H = b[2] | b[3] << 8; if (!H) return null; const k = 1080 / Math.max(240, H);
    return duz({ nst: hareketli(b[4] & 31), nnk: !!(b[4] & 64), ntb: !!(b[4] & 128), nr: b[5], ng: b[6], nb: b[7], nal: b[8], ndi: b[13] >> 6 ? Math.max(1, yar(k)) : 0, nbo: yar((b[14] | b[15] << 8) << 16 >> 16) * k, nuz: b[16] * k, nka: (b[13] & 63) * k });
  }
  if (!new RegExp(`^CSGO(-?${A}{5}){5}$`).test(kod) || !(b = bayt(kod.replace(/CSGO|-/g, ''), 18))) return null;
  if (b[1] === 1) { const c = [[250, 50, 50], [50, 250, 50], [250, 250, 50], [50, 50, 250], [50, 250, 250]][b[10] & 7] || [b[4], b[5], b[6]], p = 1080 / 480; return duz({ nst: hareketli((b[13] & 15) >> 1), nnk: !!(b[13] & 16), ntb: !!(b[13] & 128), nr: c[0], ng: c[1], nb: c[2], nal: b[13] & 64 ? b[7] : 200, ndi: b[10] & 8 ? Math.max(.5, b[3] / 2) : 0, nbo: 4 + i8(b[2]) / 10, nuz: b[14] / 10 * p, nka: b[12] / 10 * p }); }
  if (b[1] !== 3 && b[1] !== 4) return null; const H = b[14] | b[15] << 8; if (!H) return null; const k = 1080 / Math.max(240, H), bit = b[10] | b[11] << 8 | b[12] << 16 | b[13] << 24;
  return duz({ nst: hareketli(b[2] & 15), nnk: !!(b[2] & 64), ntb: !!(b[2] & 128), nr: b[3], ng: b[4], nb: b[5], nal: b[6], ndi: (b[1] === 3 ? b[2] & 32 : b[13] >> 4 & 3) ? Math.max(1, yar(k)) : 0, nbo: b[7] * k, nuz: b[8] * k, nka: (bit >> 23 & 31) * k });
}
/** Ayar → CS2'nin şimdiki kodu */
export function yaz(s) {
  const b = Array(32).fill(0), g = Math.round(s.nbo), bit = 3 | 100 << 7 | 5 << 14; b[1] = 1; b[2] = 1080 & 255; b[3] = 1080 >> 8; b[4] = (s.nst ? 2 : 4) | (s.nnk ? 64 : 0) | (s.ntb ? 128 : 0); [b[5], b[6], b[7], b[8]] = [s.nr, s.ng, s.nb, s.nal]; b[12] = 255; b[13] = kis(Math.round(s.nka), 0, 32) | (s.ndi > 0 ? 64 : 0); b[14] = g & 255; b[15] = g >> 8 & 255; b[16] = Math.round(s.nuz); b[17] = 181; for (let i = 0; i < 4; i++) b[18 + i] = bit >>> 8 * i & 255; b[22] = 90; b[0] = topla(b);
  let v = BigInt('0x' + b.map(x => x.toString(16).padStart(2, '0')).join('')), o = 'CS'; for (let i = 0; i < 44; i++) { o += HARF[Number(v % T)]; v /= T; } return o;
}

/** Nişangâhın ölçüsünü ve rengini kurar. H: ekranın yüksekliği, enaz: telefonda küçülmesin diye en küçük ölçek */
export function kur(n, s, H, enaz) {
  const D = globalThis.devicePixelRatio || 1, r = x => Math.round(x * D) / D, k = Math.max(enaz, H / 1080), t = Math.max(1 / D, r(s.nka * k)), u = r(s.nuz * k), d = r(s.ndi * k), c = n.children; n.olcu = { D, k, t, u, bos: s.nbo, h: Math.floor(t * D / 2) / D };
  n.style.setProperty('--nr', `rgb(${s.nr},${s.ng},${s.nb})`); n.style.opacity = s.nal / 255; for (let i = 0; i < 5; i++) { const e = c[i].style; e.width = (i > 1 && i < 4 ? u : t) + 'px'; e.height = (i < 2 ? u : t) + 'px'; e.boxShadow = d ? `0 0 0 ${d}px #000` : 'none'; e.display = i === 4 ? s.nnk ? '' : 'none' : !u || i === 0 && s.ntb ? 'none' : ''; } koy(n, 0);
}
/** acik: saçılmanın piksel karşılığı. Çizgiler tam piksele oturur, bulanık çizilmez */
export function koy(n, acik) { const { D, k, t, u, h, bos } = n.olcu, d = Math.round((bos * k + acik) * D) / D, o = t - 2 * h, c = n.children, y = (i, a, b) => { c[i].style.transform = `translate(${a}px,${b}px)`; }; y(0, -h, -d - u); y(1, -h, d + o); y(2, -d - u, -h); y(3, d + o, -h); y(4, -h, -h); }
