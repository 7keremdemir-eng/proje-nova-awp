"""Çekirdek'in deri dokuları -> Saha: iki küçük doku.  python doku.py <ara klasörü> <saha/doku>
insan-a: melanin, kan, kıl (saç dibi, kaş, kısa sakal); insan-n: eğim x, y, yağ"""
import sys, numpy as np
from PIL import Image
A, C = sys.argv[1:3]; N = 1024; ac = lambda a, n=2048: np.asarray(Image.open(f'{A}/{a}.webp').convert('RGB').resize((n, n), Image.LANCZOS)).astype(float) / 255
d, e, k = ac('deri'), ac('deri-n'), ac('kiris'); r = np.random.RandomState(3); s = np.asarray(Image.fromarray((r.rand(700, 700) * 255).astype('u1')).resize((2048, 2048), Image.BICUBIC)).astype(float) / 255   # sakal: ~1 mm aralıklı kökler
sakal = k[..., 2] * (.22 + .75 * np.clip((s - .52) / .22, 0, 1)); d[..., 2] = np.maximum(d[..., 2], sakal * .8)
for ad, x, q in (('insan-a', d, 86), ('insan-n', e, 84)): Image.fromarray((np.clip(x, 0, 1) * 255).round().astype('u1')).resize((N, N), Image.LANCZOS).save(f'{C}/{ad}.webp', quality=q, method=6)
