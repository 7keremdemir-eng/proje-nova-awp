# Asker kumaşının dokuması: ambientCG Fabric030 (CC0). R,G normal, B iplik parlaklığı. Kullanım: python dokuma.py <kaynak klasör> <çıktı.webp>
import sys, numpy as np
from PIL import Image
k, o = sys.argv[1:]; n = 512
a = lambda f: np.asarray(Image.open(f'{k}/{f}.jpg').convert('RGB').resize((n, n), Image.LANCZOS), float) / 255
N, C = a('NormalGL'), a('Color').mean(2); N = (N - N.mean((0, 1)))[..., :2]; N *= .16 / N.std(); C = (C - C.mean()) * .16 / C.std()
Image.fromarray((np.clip(np.dstack([N + .5, C + .5]), 0, 1) * 255).round().astype('uint8')).save(o, quality=82, method=6)
