"""ayrinti.webp üretir: yakından bakılan duvar, kumaş ve deriye eklenen ince doku (R, G: normal, B: leke). Kaynak: ambientCG PaintedPlaster017 ve Concrete034 (CC0).
Kullanım: python ayrinti.py <iki klasörün bulunduğu yer> <çıktı klasörü>"""
import sys, numpy as np, scipy.ndimage as nd
from PIL import Image
K, C = sys.argv[1:3]; oku = lambda a, t: np.asarray(Image.open(f'{K}/{a}/{a}_1K-JPG_{t}.jpg').convert('RGB'), float) / 255
a, b = 'PaintedPlaster017', 'Concrete034'; n = oku(a, 'NormalGL')[..., :2] * 2 - 1; m = oku(b, 'NormalGL')[..., :2] * 2 - 1
f = lambda x: x - nd.gaussian_filter(x, (40, 40, 0), mode='wrap'); s = f(n) * 1.5 + f(m) * .7
g = oku(b, 'Color').mean(-1); g = g - nd.gaussian_filter(g, 60, mode='wrap'); g /= g.std(); h = oku(a, 'Displacement').mean(-1); h = h - nd.gaussian_filter(h, 6, mode='wrap'); h /= h.std(); v = np.tanh((g * .75 + h * .6) * .6)
r = np.dstack([s * .5 / (3.2 * s.std()) * 1 + .5, .5 + v * .4]); r = nd.zoom(np.clip(r, 0, 1), (.5, .5, 1), order=1); Image.fromarray((np.clip(r, 0, 1) * 255).astype('u1')).save(f'{C}/ayrinti.webp', quality=88, method=6); print(r.mean((0, 1)), r.std((0, 1)))
