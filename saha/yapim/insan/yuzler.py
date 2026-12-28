"""Dört asker, dört yüz: MakeHuman'ın yüz hedefleri (CC0) baştaki her noktayı taşıyan küçük bir kayma ızgarasına indirilir; deri, göz ve saç birlikte kayar.
python yuzler.py <mh klasörü> <öteki hedeflerin klasörü> <ara klasörü>   -> yuz.bin (int8), yuz.json"""
import sys, os, json, numpy as np, bpy   # bpy: mathutils bununla gelir
from scipy.spatial import cKDTree
MH, TG, ARA = sys.argv[1:4]; kod = open(os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', '..', 'cekirdek', 'yapim', 'insan.py')).read().split('# ---- kaynak ağ ----')[1].split('# ---- iskelet')[0]; K = MH; __file__ = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', '..', 'cekirdek', 'yapim', 'insan.py')); exec(kod)
sk = json.load(open(K + '/default.mhskel')); J = lambda A, b: A[np.array(sk['joints'][sk['bones'][b]['head']])].mean(0)
def dis(ad):
    d = np.zeros_like(V)
    for l in open(f'{TG}/{ad}.target'):
        w = l.split()
        if len(w) == 4 and w[0] != '#': d[int(w[0])] = [float(x) for x in w[1:]]
    return d
R = hedef('caucasian-male-young'); bv = np.unique(F['body'][:, :, 0]); q = V[bv]; s = (q[:, 1] > 1.44) & (abs(q[:, 0]) < .13); bv = bv[s]; q = q[s]; t = cKDTree(q)
A0, A1 = np.array([-.108, 1.468, -.084]), np.array([.108, 1.86, .212]); AD = .0148; N = np.ceil((A1 - A0) / AD).astype(int) + 1; X = np.stack(np.meshgrid(*[A0[k] + AD * np.arange(N[k]) for k in range(3)], indexing='ij'), -1).reshape(-1, 3); u, j = t.query(X, 90); w = np.exp(-(u / .0115) ** 2 / 2 + (u[:, :1] / .0115) ** 2 / 2); w /= w.sum(1, keepdims=True); L = []; FARK = {'african-male-young': 1.7, 'caucasian-female-young': 1.6, 'caucasian-male-old': 1.7}
OY = sum(k_ * hedef(a_) for a_, k_ in YUZ.items())   # ana yüze verilen özgün biçim; ötekilerde kısmen geri alınır
for ad, k, geri in (('african-male-young', .95, .55), ('caucasian-female-young', 1., 1.), ('caucasian-male-old', .9, .5)):
    d = (k * (dis(ad) - R) - geri * OY) * OL; d = d - J(d, 'head'); d = d[bv]; g = (d[j] * w[:, :, None]).sum(1); y = np.clip((X[:, 1] - 1.50) / .07, 0, 1); g *= (y * y * (3 - 2 * y))[:, None]; o_ = np.array([d[t.query([x, y, z])[1]] for x, y, z in ((0, 1.653, .175), (0, 1.62, .16), (0, 1.585, .15), (.055, 1.66, .12), (-.055, 1.66, .12), (0, 1.75, .14))]).mean(0) * [0, 1, 1]; ya = (y * y * (3 - 2 * y))[:, None]; g = (g - o_ * ya) * FARK[ad] + o_ * ya * .5; L.append(g)   # ortak kayma yarıya iner, biçim farkı büyür: dört kişi birbirine benzemesin
    print(ad, 'en büyük kayma mm', round(np.linalg.norm(g, axis=1).max() * 1000, 1))
L = np.array(L); E = abs(L).max(); (np.round(L / E * 127).astype('i1')).tofile(ARA + '/yuz.bin'); json.dump(dict(a=A0.tolist(), ad=AD, n=N.tolist(), k=E), open(ARA + '/yuz.json', 'w')); print('ızgara', N, L.size)
