"""Yelek, çanta ve başlıklar -> techizat.bin. Yüzler artık insan.bin'den; başlıklar o kafanın ölçülerine oturtulur.
Blender'ın bpy'si ile, içinde kay/ olan klasörde: python techizat.py <ara klasörü> <çıktı>"""
import sys, os, json, numpy as np
BU = os.path.dirname(os.path.abspath(__file__)); ARA, CIK = sys.argv[1:3]; kisi = os.path.join(BU, '..', 'kisi', 'kisi.py'); kod = open(kisi).read(); K_BAS, K_YAZ = kod.split('def bas(no):')[0], kod.split('# ---- yaz ----\n')[1].split("H['govde'] =")[0]; __file__ = kisi; exec(K_BAS)
AH = json.load(open(ARA + '/ara.json')); nv = AH['kose']; vb = np.frombuffer(open(ARA + '/ara.v', 'rb').read(), np.dtype([('p', '<f4', 3), ('n', 'i1', 4), ('uv', '<u2', 2), ('b', 'u1', 4), ('w', 'u1', 4), ('m', 'u1', 4), ('mor', '<u4'), ('kum', '<i4')])); de = (vb['m'][:, 0] == 0) & (vb['p'][:, 1] > 1.52); q = vb['p'][de].astype(float); sc = vb['p'][(vb['m'][:, 0] == 2) & (vb['kum'] >= -1)]
E_ = np.array(AH['goz'][0][:3]); ex, ey, ez = abs(E_[0]), E_[1], E_[2]; ust = q[q[:, 1] > 1.6]; kul = (abs(ust[:, 0]) > .066) & (abs(ust[:, 1] - ey + .008) < .036) & (ust[:, 2] < ez - .055)
o = dict(ex=ex, ey=ey, ez=ez, my=AH['agiz'], x=abs(ust[~kul & (abs(ust[:, 1] - ey) < .06), 0]).max(), on=ust[:, 2].max(), arka=ust[:, 2].min(), tepe=ust[:, 1].max()); print({k: round(float(x), 4) for k, x in o.items()}, 'saç', sc.min(0), sc.max(0))
def bas(no):   # 0 Piyade: başı açık. Ötekiler: bere, kep, ağır miğfer
    L = []
    if no == 1: bere(L, dict(o, x=o['x'] + .003)); kulaklik(L, o, 1, 0)
    if no == 2: kep(L, o); kulaklik(L, o, 1, 0); koy(L, boru([[0, o['ey'] + .028, o['arka'] + .012], [0, o['ey'] + .025, o['arka'] - .02], [.004, o['ey'] - .02, o['arka'] - .04], [.006, o['ey'] - .075, o['arka'] - .032], [.004, o['ey'] - .11, o['arka'] - .02]], [.013, .02, .024, .018, .005], 12), 0x4a2f1c, 0, 0)
    if no == 3:
        migfer(L, o, .02, 1); kayis(L, o); v, t = kutu(.125, .07, .05, .02, 3); v[:, 2] -= 9 * v[:, 0] ** 2; koy(L, (v, t), KOYU, 0, 0, [0, o['my'] - .004, o['ez'] + .026]); [koy(L, kutu(.03, .006, .012, .002, 1), GRI, 0, 0, [x, o['my'] + y, o['ez'] + .051 - 9 * x * x]) for x in (-.034, .034) for y in (.01, -.005, -.02)]; kulaklik(L, o, 0, 0)
    return L
n0 = len(gj); ev, en_, eb, ec = gv[n0:], gn[n0:], gw[n0:].argmax(1), gc[n0:].mean(1); et = np.asarray(gt)[(np.asarray(gt) >= n0).all(1)] - n0; ev[:, 2] += np.where(ev[:, 1] < .62, .006, 0)   # dizlik ve kılıf: insan.bin'in giysisine
open(ARA + '/ek.bin', 'wb').write(np.column_stack([ev, en_, ec, eb]).astype('<f4').tobytes() + et.astype('<u4').tobytes()); json.dump(dict(n=len(ev), t=len(et)), open(ARA + '/ek.json', 'w'))
exec(K_YAZ); H.pop('govde'); H['yuz2'] = []; H['sirt2'] = []; bos = (np.zeros((3, 3)), np.tile([0., 1, 0], (3, 1)), np.array([[0, 1, 2]]), np.zeros((3, 3)), np.zeros(3), np.zeros(3))
for no in range(4):
    Lb = bas(no); A, C = topla(Lb) if Lb else bos, topla(takim(no)); D = (np.concatenate([A[0], C[0], gv]), np.concatenate([A[2], C[2] + len(A[0]), gt + len(A[0]) + len(C[0])]))
    for X, ad, y in ((A, 'yuz', P[ix('bas')]), (C, 'sirt', np.array([0, .95, 0]))):
        ao = golge(X[0], X[1], X[2], D, .16, 40); r = X[3] * (.4 + .6 * ao)[:, None]; H[ad].append(parcayaz(X[0] - y, X[1], X[2], r, X[4], X[5])); H[ad + '2'].append(uzak(X[0] - y, X[1], X[2], r, X[4], X[5], 700 if ad == 'yuz' else 1500) if len(X[0]) > 3 else parcayaz(X[0] - y, X[1], X[2], r, X[4], X[5]))
    print(no, H['yuz'][-1], H['yuz2'][-1], H['sirt'][-1], H['sirt2'][-1], flush=True)
import gzip
h = json.dumps(H, separators=(',', ':')).encode(); h += b' ' * (-len(h) % 4); d = gzip.compress(struct.pack('<I', len(h)) + h + B, 9, mtime=0); open(CIK, 'wb').write(d); print('ham', len(h) + len(B), 'gz', len(d))
