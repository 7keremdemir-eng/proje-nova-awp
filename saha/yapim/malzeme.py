"""Silah malzemeleri: çelik, ceviz, polimer. Taramalar ambientCG (CC0): Metal041A, Metal009, Wood066, Plastic013A, Leather026.
python malzeme.py <mal klasörü> <saha/doku>  → mal.webp (renk çarpanı, üç kat alt alta, 512x1536) ve mal-nr.webp (R,G normal, B pürüz)"""
import sys, numpy as np
from PIL import Image
from scipy.ndimage import gaussian_filter as bul
M, D = sys.argv[1:3]; S = 512; rs = np.random.RandomState(8)
def ac(a, k, m='RGB', n=S): return np.tile(np.asarray(Image.open(f'{M}/{a}/{k}.jpg').convert(m).resize((n, n), Image.LANCZOS)).astype(float) / 255, (S // n, S // n) + ((1,) if m == 'RGB' else ()))
st = lambda q, s: (q - q.mean()) / (q.std() + 1e-6) * s
leke = st(bul(rs.normal(size=(S, S)), 60, mode='wrap'), 1); ciz = np.zeros((S, S))
for _ in range(46): x, y, l, e = rs.uniform(0, S), rs.uniform(0, S), rs.uniform(10, 90), rs.normal(0, .12); t = np.arange(int(l)); ciz[((y + t * e) % S).astype(int), ((x + t) % S).astype(int)] = rs.uniform(.2, .8)
ciz = np.clip(bul(ciz, .5, mode='wrap') * 1.5, 0, 1); firca = st(ac('Metal009', 'Color', 'L'), 1)
c = .86 + .02 * st(ac('Metal041A', 'Color', 'L'), 1) + .012 * firca + .02 * leke + .1 * ciz; celik = np.repeat(c[..., None], 3, 2) * [.985, 1, 1.02]; rc = .4 + .05 * st(ac('Metal041A', 'Roughness', 'L'), 1) + .035 * leke + .02 * firca - .1 * ciz; nc = ac('Metal041A', 'NormalGL')
w = ac('Wood066', 'Color'); w = w / w.mean((0, 1)) * .78; g = w.mean(2, keepdims=True); w = .78 + (g + (w - g) * .5 - .78) * .9; rw = .46 + .3 * (ac('Wood066', 'Roughness', 'L') - ac('Wood066', 'Roughness', 'L').mean()) + .03 * leke; nw = ac('Wood066', 'NormalGL')
p = np.repeat((.86 + .015 * leke + .03 * ciz)[..., None], 3, 2); rp = .6 - .03 * leke - .08 * ciz; np_ = ac('Leather026', 'NormalGL', n=128)
kis = lambda n, k: .5 + (n - .5) * k
Image.fromarray((np.concatenate([celik, w, p]).clip(0, 1) * 255 + .5).astype('u1')).save(D + '/mal.webp', quality=78, method=6)
Image.fromarray((np.concatenate([np.dstack([kis(n[..., 0], k), kis(n[..., 1], k), r]) for n, k, r in ((nc, 5, rc), (nw, 4, rw), (np_, 3, rp))]).clip(0, 1) * 255 + .5).astype('u1')).save(D + '/mal-nr.webp', quality=80, method=6)
