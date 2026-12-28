# AWP India'nın kum dokusu: python saha/yapim/kum.py saha/doku   → kum.webp, kum-nr.webp (R,G normal; B pürüzlülük). Yalnız Pillow ister, kenarları birleşir.
import random, sys
from PIL import Image, ImageChops
N = 1024; random.seed(7)
def gurultu(n):   # n × n rastgele nokta, kenarları birleşecek biçimde büyütülür
    k = Image.frombytes('L', (n, n), bytes(random.randrange(256) for _ in range(n * n)))
    if n == N: return k
    t = Image.new('L', (n * 3, n * 3)); [t.paste(k, (i * n, j * n)) for i in range(3) for j in range(3)]
    return t.resize((N * 3, N * 3), Image.BICUBIC).crop((N, N, 2 * N, 2 * N))
kat = lambda l: Image.frombytes('L', (N, N), bytes(min(255, max(0, int(128 + sum((v - 128) * w for v, (_, w) in zip(p, l))))) for p in zip(*[gurultu(n).tobytes() for n, _ in l])))
boy = kat([(8, .35), (32, .4), (96, .35), (256, .3), (512, .28)])                      # yükseklik: hafif tümsek ve taneler
renk = kat([(4, .3), (16, .3), (64, .22), (512, .2), (1024, .16)])
A, B = (190, 156, 112), (236, 207, 162)                                              # koyu ve açık kum
Image.merge('RGB', [renk.point([round(a + (b - a) * i / 255) for i in range(256)]) for a, b in zip(A, B)]).save(f'{sys.argv[1]}/kum.webp', quality=82, method=6)
eg = lambda dx, dy: ImageChops.subtract(ImageChops.offset(boy, dx, dy), ImageChops.offset(boy, -dx, -dy), 1.1, 127)
Image.merge('RGB', [eg(1, 0), eg(0, -1), renk.point([238 - i // 12 for i in range(256)])]).save(f'{sys.argv[1]}/kum-nr.webp', quality=82, method=6)
