// Saha: maçtan sonra tek somut geri bildirim. Oyuncuyu başkasıyla değil kendi son maçlarıyla kıyaslar; puan, ödül ve baskı yoktur.
// Sayılar yalnız bu cihazda durur. Öneri, o maçta gerçekten ölçülen bir alışkanlığa dayanır; veri azsa öneri verilmez.
export const yeni = () => ({ n: 0, v: 0, k: 0, yn: 0, yv: 0, un: 0, uv: 0, bn: 0, bv: 0, ol: 0, ark: 0, dol: 0 });
const yuz = (a, b) => b ? Math.round(100 * a / b) : 0;
/** Bir mermi: vurdu mu, kafa mı, yürürken nişansız mı sıkıldı, serinin kaçıncısı */
export function atis(s, { vur, kafa, yuru, sira }) { s.n++; if (vur) s.v++; if (kafa) s.k++; if (yuru) { s.yn++; if (vur) s.yv++; } if (sira >= 9) { s.un++; if (vur) s.uv++; } else if (sira < 4) { s.bn++; if (vur) s.bv++; } }
export function olum(s, { arkadan, dolarken }) { s.ol++; if (arkadan) s.ark++; if (dolarken) s.dol++; }
/** gecmis: önceki maçların { is, ka } değerleri, eskiden yeniye */
export function ozet(s, gecmis = []) {
  if (s.n < 15) return null; const is = yuz(s.v, s.n), ka = yuz(s.k, s.v), l = gecmis.filter(x => Number.isFinite(x.is)).slice(-10), ort = l.length > 2 ? Math.round(l.reduce((a, x) => a + x.is, 0) / l.length) : null, dn = s.n - s.yn, dur = yuz(s.v - s.yv, dn), yu = yuz(s.yv, s.yn), aday = [];
  if (s.yn >= 12 && s.yn / s.n > .35 && dn >= 8 && yu < dur * .7) aday.push([s.yn / s.n * 1.2, `Mermilerinin %${yuz(s.yn, s.n)} kadarını yürürken sıktın. Dururken isabetin %${dur}, yürürken %${yu}. Ateşten hemen önce bir an dur.`]);
  if (s.ark >= 3 && s.ark / s.ol >= .4) aday.push([s.ark / s.ol, `${s.ol} ölümünün ${s.ark} tanesi arkandan geldi. Ateş ettikten sonra yer değiştir, köşeyi dönmeden arkana bak.`]);
  if (s.dol >= 2 && s.dol / s.ol >= .25) aday.push([s.dol / s.ol * 1.4, `${s.ol} ölümünün ${s.dol} tanesi şarjör değiştirirken oldu. Önce sipere gir ya da ikinci silahına geç.`]);
  if (s.un >= 20 && s.bn >= 20 && yuz(s.uv, s.un) < yuz(s.bv, s.bn) * .6) aday.push([.45, `Serinin ilk mermilerinde isabetin %${yuz(s.bv, s.bn)}, dokuzuncudan sonra %${yuz(s.uv, s.un)}. Uzakta kısa seriler sık.`]);
  if (s.v >= 20 && ka < 8) aday.push([.3, `İsabetlerinin %${ka} kadarı kafaya. Nişangâhı kafa yüksekliğinde gezdir.`]);
  aday.sort((a, b) => b[0] - a[0]); return { is, ka, ort, fark: ort === null ? null : is - ort, oneri: aday[0] ? aday[0][1] : null };
}
