"""Haritaların yüzeyleri: Poly Haven taramaları (CC0), 1024 piksel. python doku5.py <ham klasör> <eski dokular> <saha/doku>
Her malzeme iki resim: renk (yarı gücüyle gölge payı işlenmiş) ve "nr" (R,G: normal, B: pürüzlülük).
Renk ortalaması eski dokuyla aynıdır: hazır ışık haritası ve askerin duvar önünde seçilmesi buna göre ölçülmüştü. k: karşıtlık payı, d: renk doygunluğu payı."""
import sys, numpy as np
from PIL import Image
from scipy.ndimage import gaussian_filter as bul
H, E, D = sys.argv[1:4]
lin = lambda a: np.where(a <= .04045, a / 12.92, ((a + .055) / 1.055) ** 2.4); srgb = lambda a: np.where(a <= .0031308, a * 12.92, 1.055 * np.clip(a, 0, None) ** (1 / 2.4) - .055)
def ac(f, m='RGB'): return np.asarray(Image.open(f).convert(m)).astype(float) / 255
#        kaynak, karşıtlık, doygunluk, normal gücü, pürüz kayması, büyük leke payı (döşeme tekrarı görünmesin)
L = {'tas': ('sandstone_blocks_05', .72, .8, 1.0, .06, .45), 'siva': ('painted_plaster_wall', 1.5, .5, 1.5, .1, .6), 'parke': ('large_grey_tiles', .62, .35, 1.0, 0, .5), 'beton': ('concrete_wall_008', 1.15, .5, 1.3, 0, .6), 'duvar': ('concrete_wall_006', .5, .3, 1.2, .05, .35),
     'zemin': ('concrete_floor_02', .42, .4, 1.2, 0, .5), 'sac': ('corrugated_iron_02', .8, .4, 1.0, .05, .6), 'tahta': ('weathered_planks', .8, .7, 1.1, 0, .6), 'kiremit': ('clay_roof_tiles_02', .5, .4, 1.0, 0, .6), 'kapi': ('medieval_wood', .8, .9, 1.0, 0, .7),
     'f_yol': ('brushed_concrete_03', .5, .4, 1.0, .05, .4), 'f_salon': ('concrete_floor_02', .22, .3, .5, 0, .4), 'f_cim': ('leafy_grass', .85, .8, 1.0, .05, .4), 'f_siva': ('plastered_wall_04', .7, .3, 1.2, .05, .5), 'f_cakil': ('gravel_floor_02', .9, .7, 1.0, 0, .5)}
for ad, (k, kar, doy, ng, pk, leke) in L.items():
    if len(sys.argv) > 4 and ad not in sys.argv[4:]: continue
    c = lin(ac(f'{H}/{k}.jpg')); arm = ac(f'{H}/{k}_arm.jpg'); n = ac(f'{H}/{k}_nor_gl.jpg') * 2 - 1
    try: hedef = lin(ac(f'{E}/{ad}.webp')).mean((0, 1))
    except FileNotFoundError: hedef = np.array([.235, .15, .085])
    c = c * (arm[..., :1] ** .6); y = c.mean(2, keepdims=True); c = y + (c - y) * doy; o = c.mean((0, 1)); c /= o; buyuk = np.dstack([bul(c[..., i], 90, mode='wrap') for i in range(3)]); c = c / buyuk ** (1 - leke); c = np.clip(c, .05, None) ** kar; c *= hedef / c.mean((0, 1))
    n[..., :2] *= ng; n /= np.linalg.norm(n, axis=2, keepdims=True); r = np.clip(arm[..., 1] + pk, .05, 1)
    kuc = lambda im: im.resize((512, 512), Image.LANCZOS) if ad in ('f_cakil', 'f_cim', 'f_yol') else im   # uzaktan bakılan ince dokular küçük iner
    kuc(Image.fromarray((np.clip(srgb(c), 0, 1) * 255 + .5).astype('u1'))).save(f'{D}/{ad}.webp', quality=72, method=6); kuc(Image.fromarray((np.clip(np.dstack([n[..., 0] * .5 + .5, n[..., 1] * .5 + .5, r]), 0, 1) * 255 + .5).astype('u1'))).save(f'{D}/{ad}-nr.webp', quality=70, method=6)
    print(ad, k, 'pürüz', r.mean().round(2), 'metal', arm[..., 2].mean().round(2), 'yayılma', srgb(c).mean(2).std().round(3))
