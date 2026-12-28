"""Çekirdek'in deri dokuları -> Saha.  python doku.py <ara klasörü> <saha/doku>
insan-r: gerçek ten rengi (sakalı alınmış); insan-a: sakalın koyuluğu, kan, kıl (saç dibi ve kaş); insan-n: eğim x, y, yağ; insan-g: gözenek"""
import sys, numpy as np
from PIL import Image
from scipy.ndimage import gaussian_filter as gf, grey_closing
A, C = sys.argv[1:3]; ac = lambda a, n=2048: np.asarray(Image.open(f'{A}/{a}.webp').convert('RGB').resize((n, n), Image.LANCZOS)).astype(float) / 255
yaz = lambda ad, x, n, q: Image.fromarray((np.clip(x, 0, 1) * 255).round().astype('u1')).resize((n, n), Image.LANCZOS).save(f'{C}/{ad}.webp', quality=q, method=6)
r, d, e, k = ac('renk'), ac('deri'), ac('deri-n'), ac('kiris'); N = 2048; v, u = np.mgrid[0:N, 0:N] / N; el = (u > .52) & (v > .54)   # el bölgesi Saha'da kullanılmaz
# sakal: bölgenin geniş tonu yanağın tonuna çekilir, kılın kendi noktaları söner; aradaki fark ayrı kanala yazılır, her asker kendi sakalını ondan alır
m = np.clip(k[..., 2] * 1.05, 0, 1); lin = r ** 2.2; r = np.stack([r[..., c] + (np.clip(grey_closing(r[..., c], 25) - r[..., c] - .05, 0, 1)) * np.clip((.45 - d[..., 1]) * 8, 0, 1) * (1 - np.clip(k[..., 2] * 2, 0, 1)) for c in range(3)], -1); leke = np.clip((gf(r, (22, 22, 0)) - gf(r, (4, 4, 0)) - .035).mean(2) * 30, 0, 1)[..., None] * (d[..., 1:2] < .4) * (k[..., 2:] > .2); r = r + leke * np.clip(gf(r, (22, 22, 0)) - r, 0, 1); lin = r ** 2.2; dolu = np.abs(r - r[N - 8, 8]).sum(2) > .012; g = lambda x, s: gf(x, s, truncate=3); w = dolu.astype(float) + 1e-4; W = g(w, 26); L = np.stack([g(lin[..., c] * w, 26) / W for c in range(3)], -1)
halka = dolu & (m < .02) & (g(m, 40) > .03) & (d[..., 2] < .1) & (d[..., 1] < .35); ten = np.median(lin[halka], 0); print('yanak tonu', (ten ** (1 / 2.2) * 255).round(), 'sakal bölgesi', (np.median(lin[m > .9], 0) ** (1 / 2.2) * 255).round())
ince = np.clip(lin / L, .25, 2) ** .35; temiz = ten * (.55 + .45 * (L / L.mean(2, keepdims=True)) / (ten / ten.mean())) * ince; mm = g(m, 5)[..., None]; cil = lin * (1 - mm) + temiz * mm; koyu = np.clip(1 - lin.mean(2) / np.maximum(cil.mean(2), 1e-3), 0, 1) * mm[..., 0]
kil = np.clip(d[..., 2], 0, 1); b = np.clip(koyu * 1.5, 0, 1) * (1 - kil); print('melanin ortası', np.median(d[..., 0][dolu & ~el]).round(3)); cil = cil ** (1 / 2.2); cil[el] = r[N - 8, 8]
eg = e.copy(); eg[..., :2] = np.clip(.50196 + (e[..., :2] - .50196) + (k[..., :2] - .50196) * .55, 0, 1); eg[el] = [.50196, .50196, .3]
yaz('insan-r', cil, 2048, 84); yaz('insan-a', np.stack([b, d[..., 1], kil], -1), 1024, 88); yaz('insan-n', eg, 1536, 78); yaz('insan-g', ac('gozenek', 512), 384, 72)
