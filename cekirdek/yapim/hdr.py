"""Poly Haven .hdr (CC0) -> 512x256, RLE sıkıştırmalı .hdr. Kullanım: python hdr.py girdi.hdr çıktı.hdr"""
import sys, numpy as np
def oku(y):
    b = open(y, 'rb').read(); i = b.index(b'\n\n') + 2; j = b.index(b'\n', i); _, h, _, w = b[i:j].split(); h, w = int(h), int(w); p = j + 1; o = np.zeros((h, w, 4), np.uint8); B = np.frombuffer(b, np.uint8)
    for s in range(h):
        assert B[p] == 2 and B[p + 1] == 2; p += 4
        for c in range(4):
            x = 0
            while x < w:
                n = int(B[p]); p += 1
                if n > 128: o[s, x:x + n - 128, c] = B[p]; p += 1; x += n - 128
                else: o[s, x:x + n, c] = B[p:p + n]; p += n; x += n
    return np.where(o[..., 3:] > 0, o[..., :3] * np.exp2(o[..., 3:].astype(float) - 136), 0)
def yaz(y, a):
    h, w, _ = a.shape; m = a.max(2); e = np.ceil(np.log2(np.maximum(m, 1e-32) * 1.0000001)); r = np.zeros((h, w, 4), np.uint8); g = m > 1e-30; r[..., :3] = np.where(g[..., None], np.clip(a / np.exp2(e)[..., None] * 256, 0, 255), 0); r[..., 3] = np.where(g, e + 128, 0); c = bytearray(b'#?RADIANCE\nFORMAT=32-bit_rle_rgbe\n\n-Y %d +X %d\n' % (h, w))
    for s in r:
        c += bytes([2, 2, w >> 8, w & 255])
        for k in range(4):
            q = s[:, k]; x = 0; ham = []
            def bos():
                for i in range(0, len(ham), 128): t = ham[i:i + 128]; c.append(len(t)); c.extend(t)
                ham.clear()
            while x < w:
                n = 1
                while x + n < w and n < 127 and q[x + n] == q[x]: n += 1
                if n > 3: bos(); c.append(128 + n); c.append(int(q[x]))
                else: ham.extend(int(v) for v in q[x:x + n])
                x += n
            bos()
    open(y, 'wb').write(c)
if __name__ == '__main__':
    a = oku(sys.argv[1]); h, w, _ = a.shape; k = w // 512; yaz(sys.argv[2], a.reshape(h // k, k, w // k, k, 3).mean((1, 3))); q = oku(sys.argv[2]); L = q @ [.2, .7, .1]; i = np.unravel_index(L.argmax(), L.shape); print(q.shape, 'ort', L.mean().round(3), 'en parlak', L.max().round(1), 'yer (u,v)', i[1] / 512, i[0] / 256)
