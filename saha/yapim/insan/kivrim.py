"""Kumaş kıvrımı: döşenebilen eğim dokusu (x, y) ve çukur (z). python kivrim.py <saha/doku>"""
import sys, numpy as np
from PIL import Image
N = 512; r = np.random.RandomState(5); f = np.fft.fftfreq(N) * N; fx, fy = np.meshgrid(f, f)
def g(sx, sy, k=1.6):   # yöne göre süzülmüş, döşenebilen gürültü
    a = np.fft.fft2(r.randn(N, N)); m = np.exp(-(fx / sx) ** 2 - (fy / sy) ** 2) * (np.hypot(fx, fy) > .5); a = np.fft.ifft2(a * m).real; return a / a.std()
def kay(a, dx, dy): i, j = np.mgrid[0:N, 0:N]; return a[(i + dy).astype(int) % N, (j + dx).astype(int) % N]
sirt = lambda a: np.exp(-abs(a) * 2.4)
h = .62 * sirt(kay(g(2.6, 6.5), 26 * g(3, 3), 30 * g(3, 3))) + .40 * sirt(kay(g(7, 9), 14 * g(4, 4), 14 * g(4, 4))) * (.5 + .5 * np.tanh(g(3, 3))) + .10 * g(16, 16)
b = np.fft.fft2(h) * np.exp(-(np.hypot(fx, fy) / 46) ** 2); h = np.fft.ifft2(b).real; dx = np.roll(h, -1, 1) - np.roll(h, 1, 1); dy = np.roll(h, -1, 0) - np.roll(h, 1, 0); k = 3.2 * max(dx.std(), dy.std()); c = (h - np.percentile(h, 2)) / (np.percentile(h, 98) - np.percentile(h, 2))
Image.fromarray((np.clip(np.stack([dx / k * .5 + .5, dy / k * .5 + .5, c], -1), 0, 1) * 255).round().astype('u1')).save(sys.argv[1] + '/kivrim.webp', quality=84, method=6)
