"""Silahların köşe gölgesi (birbirini örten yerlerin karanlığı). python silah_ao.py silah2.bin silah2-ao.bin   (bpy'nin mathutils'i gerekir)
Çıktı: silah2.bin'deki parça sırasıyla köşe başına bir bayt; 255 açık, 0 kapalı."""
import sys, json, struct, numpy as np, bpy
from mathutils.bvhtree import BVHTree
from mathutils import Vector
b = open(sys.argv[1], 'rb').read(); n = struct.unpack('<I', b[:4])[0]; H = json.loads(b[4:4 + n]); p = 4 + n
def cut(t, c):
    global p; r = np.frombuffer(b, t, c, p); p += r.nbytes + (-r.nbytes & 3); return r
rs = np.random.RandomState(3); K = 72; z = 1 - (np.arange(K) + .5) / K; f = np.arange(K) * 2.399963; r = np.sqrt(1 - z * z); D = np.stack([r * np.cos(f), r * np.sin(f), z], 1); w = z / z.sum(); UZ = .055; out = []
for g in H:
    L = []
    for q in g['parca']:
        if q: P = cut('<i2', q[0] * 3).reshape(-1, 3) / 20000; N = cut('i1', q[0] * 3).reshape(-1, 3) / 127; cut('u1', q[0]); L.append((P, N, cut('<u2', q[1] * 3).reshape(-1, 3)))
    V = np.concatenate([l[0] for l in L]); o = np.cumsum([0] + [len(l[0]) for l in L]); T = np.concatenate([l[2].astype(int) + o[i] for i, l in enumerate(L)]); ag = BVHTree.FromPolygons(V.tolist(), T.tolist())
    for P, N, _ in L:
        a = np.empty(len(P))
        for i, (q, m) in enumerate(zip(P, N)):
            m = m / (np.linalg.norm(m) + 1e-9); t = np.cross(m, [0, 0, 1] if abs(m[2]) < .9 else [1, 0, 0]); t /= np.linalg.norm(t); u = np.cross(m, t); s = Vector(q + m * .0009); k = 0
            for d, c in zip(D @ np.stack([t, u, m]), w):
                h = ag.ray_cast(s, Vector(d), UZ)[3]
                if h is not None: k += c * (1 - h / UZ)
            a[i] = 1 - k
        out.append((np.clip(a, 0, 1) * 255 + .5).astype('u1')); print(len(P), a.mean().round(2))
open(sys.argv[2], 'wb').write(np.concatenate(out).tobytes())
