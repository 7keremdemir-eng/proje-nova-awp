"""İnsan varlığı üretici -> ara.npz (sonra lod.mjs -> insan.bin), deri.webp, deri-n.webp, gozenek.webp
Kaynak beden, kemik ve yüz hedefleri: MakeHuman (CC0). Doku, saç, kaş, kirpik, kıyafet burada üretilir.
Kullanım: python insan.py <kaynak klasörü: base.obj, default.mhskel, default_weights.mhw, tg/*.target> <silah2.bin> <silah2-ao.bin> <çıktı klasörü>"""
import sys, json, struct, numpy as np, scipy.sparse as sp
import bpy   # mathutils bununla gelir
from mathutils.bvhtree import BVHTree
from mathutils import Vector
from PIL import Image
K, SIL, SILAO, OUT = sys.argv[1:5]; rs = np.random.RandomState(11)

# ---- kaynak ağ ----
V = []; T = []; F = {}; g = None
for l in open(K + '/base.obj'):
    w = l.split()
    if not w: continue
    if w[0] == 'v': V.append([float(x) for x in w[1:4]])
    elif w[0] == 'vt': T.append([float(x) for x in w[1:3]])
    elif w[0] == 'g': g = w[1]
    elif w[0] == 'f': F.setdefault(g, []).append([[int(a) - 1 for a in x.split('/')[:2]] for x in w[1:]])
V = np.array(V); T = np.array(T); F = {k: np.array(v) for k, v in F.items()}   # (yüz, 4, 2)
def hedef(ad):
    d = np.zeros_like(V)
    for l in open(f'{K}/tg/{ad}.target'):
        w = l.split()
        if len(w) == 4 and w[0] != '#': d[int(w[0])] = [float(x) for x in w[1:]]
    return d
V = V + hedef('caucasian-male-young') + .45 * hedef('universal-male-young-maxmuscle-averageweight') + .55 * hedef('universal-male-young-averagemuscle-averageweight')
YUZ = {'head-rectangular': .06, 'head-square': .12, 'head-fat-decr': .06, 'chin-width-incr': .05, 'chin-bones-incr': .12, 'chin-prominent-incr': .12, 'nose-scale-vert-incr': .02, 'nose-width2-decr': .25, 'nose-point-up': .12, 'nose-hump-incr': .10, 'mouth-lowerlip-volume-incr': .15, 'mouth-philtrum-volume-incr': .25, 'eyebrows-trans-down': .50, 'eyebrows-angle-down': .40, 'chin-height-incr': -.35, 'mouth-scale-horiz-decr': .14, 'mouth-upperlip-height-decr': -.10, 'eyebrows-trans-forward': .35, 'neck-scale-horiz-incr': .20,
       **{f'{s}-{k}': a for s in 'lr' for k, a in {'cheek-bones-incr': .22, 'cheek-volume-decr': -.05, 'cheek-inner-decr': .05, 'eye-scale-incr': .06, 'eye-height2-incr': -.15, 'eye-push1-in': .15, 'ear-wing-decr': .20, 'ear-scale-incr': .35}.items()}}   # özgün yüz: köşeli çene, çıkık elmacık, çökük yanak, öne gelen kaş kemiği
for a_, k_ in YUZ.items(): V = V + k_ * hedef(a_)
bv = np.unique(F['body'][:, :, 0]); lo = V[bv, 1].min(); OL = 1.80 / (V[bv, 1].max() - lo); V = (V - [0, lo, 0]) * OL
# gerçek kafa taraması: biçimin bir bölümü ve bütün deri dokusu ondan gelir (tarama.py)
import os; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import tarama; KAY = os.path.dirname(os.path.abspath(__file__)) + '/kaynak'
V, VT, TAR = tarama.giydir(V, F, KAY)

# ---- iskelet: 163 kemik -> 77 + silah, şarjör, tetik ----
sk = json.load(open(K + '/default.mhskel')); B = sk['bones']; J = lambda b, e='head': V[np.array(sk['joints'][B[b][e]])].mean(0)
KE = ['root', 'spine05', 'spine04', 'spine03', 'spine02', 'spine01', 'neck01', 'neck02', 'neck03', 'head', 'jaw', 'eye.L', 'eye.R']
for d in 'LR':
    KE += [x + '.' + d for x in ['clavicle', 'shoulder01', 'upperarm01', 'upperarm02', 'lowerarm01', 'lowerarm02', 'wrist', 'metacarpal1', 'metacarpal2', 'metacarpal3', 'metacarpal4'] + [f'finger{i}-{j}' for i in range(1, 6) for j in (1, 2, 3)] + ['upperleg01', 'upperleg02', 'lowerleg01', 'lowerleg02', 'foot', 'toe2-1']]
NK = len(KE); ix = {k: i for i, k in enumerate(KE)}; assert NK == 77, NK
def ata(b):
    while b not in ix:
        if b.startswith('toe'): return ix['toe2-1.' + b[-1]]
        b = B[b]['parent']
    return ix[b]
W = np.zeros((len(V), NK))
for b, l in json.load(open(K + '/default_weights.mhw'))['weights'].items():
    for v, w in l: W[int(v), ata(b)] += w
W /= W.sum(1, keepdims=True) + 1e-9
JH = np.array([J(k) for k in KE]); JT = np.array([J(k, 'tail') for k in KE]); par = [-1 if k == 'root' else ata(B[k]['parent']) for k in KE]
P = lambda k: JH[ix[k]]

# ---- yüz kasları ----
MO = ['eye-left-closure', 'eye-right-closure', 'eye-left-slit', 'eye-right-slit', 'eyebrows-left-down', 'eyebrows-right-down', 'eyebrows-left-inner-up', 'eyebrows-right-inner-up', 'mouth-corner-puller', 'mouth-compression', 'mouth-retraction', 'nose-left-dilatation', 'nose-right-dilatation', 'mouth-part-later', 'neck-platysma']
D = [hedef(m) * OL for m in MO]
gog = W[:, [ix['spine01'], ix['spine02'], ix['spine03']]].sum(1) * np.exp(-((V[:, 1] - 1.33) / .12) ** 2); D.append(np.stack([V[:, 0] * .05, gog * 0 + .004, np.where(V[:, 2] > 0, .013, -.003)], 1) * gog[:, None])   # 15: soluk
D = np.array(D); NM = len(D)

# ---- Catmull-Clark: seyrek matris olarak (konum, ağırlık, kas aynı matrisle taşınır) ----
def bol(q, n):
    e = np.sort(np.stack([q, np.roll(q, -1, 1)], 2).reshape(-1, 2), 1); E, inv, cnt = np.unique(e, axis=0, return_inverse=True, return_counts=True); inv = inv.ravel(); m = len(q); ne = len(E); r = np.repeat(np.arange(m), 4)
    Fp = sp.csr_matrix((np.full(4 * m, .25), (r, q.ravel())), (m, n)); eo = sp.csr_matrix((np.full(2 * ne, .5), (np.repeat(np.arange(ne), 2), E.ravel())), (ne, n)); ef = sp.csr_matrix((1 / cnt[inv], (inv, r)), (ne, m)); ic = cnt == 2
    Ep = sp.diags(np.where(ic, .5, 1)) @ eo + sp.diags(np.where(ic, .5, 0)) @ (ef @ Fp)
    kul = np.zeros(n); np.add.at(kul, E.ravel(), 1); fc = np.zeros(n); np.add.at(fc, q.ravel(), 1); kn = np.zeros(n, bool); kn[E[~ic].ravel()] = True; nn = np.maximum(kul, 1)
    vf = sp.csr_matrix((np.ones(4 * m), (q.ravel(), r)), (n, m)); ve = sp.csr_matrix((np.ones(2 * ne), (E.ravel(), np.repeat(np.arange(ne), 2))), (n, ne)); I = sp.identity(n)
    Vi = sp.diags(1 / (nn * np.maximum(fc, 1))) @ vf @ Fp + sp.diags(2 / nn ** 2) @ ve @ eo + sp.diags((nn - 3) / nn) @ I
    be = E[~ic]; Vb = .75 * I + sp.csr_matrix((np.full(2 * len(be), .125), (be.ravel(), be[:, ::-1].ravel())), (n, n)); M = sp.vstack([sp.diags((~kn).astype(float)) @ Vi + sp.diags(kn.astype(float)) @ Vb, Ep, Fp]).tocsr()
    a = inv.reshape(m, 4); f = np.arange(m) + n + ne; Q = np.stack([np.stack([q[:, k], a[:, k] + n, f, a[:, k - 1] + n], 1) for k in range(4)], 1).reshape(-1, 4); return M, Q
def boluv(q, n):   # doku koordinatı: keskin dikişli doğrusal bölme
    e = np.sort(np.stack([q, np.roll(q, -1, 1)], 2).reshape(-1, 2), 1); E, inv = np.unique(e, axis=0, return_inverse=True); inv = inv.ravel(); m = len(q); ne = len(E); a = inv.reshape(m, 4); f = np.arange(m) + n + ne
    M = sp.vstack([sp.identity(n), sp.csr_matrix((np.full(2 * ne, .5), (np.repeat(np.arange(ne), 2), E.ravel())), (ne, n)), sp.csr_matrix((np.full(4 * m, .25), (np.repeat(np.arange(m), 4), q.ravel())), (m, n))]).tocsr(); return M, np.stack([np.stack([q[:, k], a[:, k] + n, f, a[:, k - 1] + n], 1) for k in range(4)], 1).reshape(-1, 4)
def sik(q):   # yalnız kullanılan köşeler
    u, i = np.unique(q, return_inverse=True); return u, i.reshape(q.shape)
def normal(v, q):
    n = np.zeros_like(v); c = np.cross(v[q[:, 2]] - v[q[:, 0]], v[q[:, 3]] - v[q[:, 1]])
    for k in range(4): np.add.at(n, q[:, k], c)
    return n / (np.linalg.norm(n, axis=1, keepdims=True) + 1e-12)
uc = lambda q: np.concatenate([q[:, [0, 1, 2]], q[:, [0, 2, 3]]])
def gurultu(p, s):   # 3B değer gürültüsü
    q = p * s; i = np.floor(q).astype(np.int64); f = q - i; f = f * f * (3 - 2 * f); r = 0
    for a in range(8):
        o = np.array([a & 1, a >> 1 & 1, a >> 2]); h = i + o; k = (h[..., 0] * 374761393 + h[..., 1] * 668265263 + h[..., 2] * 2147483647) & 0xffffffff; k = ((k ^ (k >> 13)) * 1274126177) & 0xffffffff; r = r + ((k ^ (k >> 16)) & 0xffff) / 65535 * np.prod(np.where(o, f, 1 - f), -1)
    return r * 2 - 1
fbm = lambda p, s, o=4: sum(gurultu(p + 7.3 * i, s * 2 ** i) / 2 ** i for i in range(o))

# ---- deri: baş, boyun, eller ----
el = np.array([ix[k] for k in KE if k.startswith(('wrist', 'meta', 'finger'))]); bas = np.array([ix[k] for k in ('neck01', 'neck02', 'neck03', 'head', 'jaw', 'eye.L', 'eye.R')]); fb = F['body']; vi = fb[:, :, 0]
m = (W[vi][:, :, bas].sum(2).mean(1) > .3) & (V[vi][:, :, 1].mean(1) > 1.44) | (V[vi][:, :, 1].mean(1) > 1.462) & (abs(V[vi][:, :, 0]).mean(1) < .13) | (W[vi][:, :, el].sum(2).mean(1) > .25)
fs = fb[m]; u, q0 = sik(fs[:, :, 0]); tu, tq = sik(fs[:, :, 1]); M1, q1 = bol(q0, len(u)); Mt, tq1 = boluv(tq, len(tu)); SV = M1 @ V[u]; ST = M1 @ VT[u]; SW = M1 @ W[u]; SD = np.array([M1 @ d[u] for d in D]); SN = normal(SV, q1)
t = T[tu]; o = np.zeros_like(t); X, Y = t[:, 0], 1 - t[:, 1]   # adaları (bağlı parçalar) iki boyutlu dokuya yeniden yerleştir
from scipy.sparse.csgraph import connected_components
_, ada = connected_components(sp.csr_matrix((np.ones(tq.size), (tq.ravel(), np.roll(tq, -1, 1).ravel())), (len(t), len(t))), directed=False)
KUTU = [((.63, 1, .17, .858), (.005, .005, 1.43)), ((.35, .775, .795, 1), (.545, .01, 1.05)), ((.2, .56, 0, .15), (.545, .24, 1.22)), ((0, .16, .35, .47), (.55, .45, 1.2)), ((.75, .935, .858, 1), (.76, .45, 1.1)), ((0, .8, .15, .24), (.545, .7, .5))]
for c in range(ada.max() + 1):
    s_ = ada == c; mx, my_ = (X[s_].min() + X[s_].max()) / 2, (Y[s_].min() + Y[s_].max()) / 2
    for (x0, x1, y0, y1), (ax, ay, s) in KUTU:
        if x0 <= mx <= x1 and y0 <= my_ <= y1: o[s_] = np.stack([ax + (X[s_] - x0) * s, ay + (Y[s_] - y0) * s], 1); break
    else: print('ada yersiz', c, mx, my_, s_.sum())
SU = Mt @ o; print('deri', len(SV), len(q1), 'uv dışı', int((o[:, 0] == 0).sum()))
eL, eR = P('eye.L'), P('eye.R'); ex, ey, ez = eL
yari = {}
for s in 'lr': k = np.unique(F[f'helper-{s}-eye'][:, :, 0]); c = V[k].mean(0); yari[s] = (c, np.linalg.norm(V[k] - c, axis=1).mean())
print('göz', eL, yari['l'])

# göz küresi 3,5 mm geride (çukurun içinde); kapaklar ve çevresi %80'i kadar onunla gelir, kaş kemiği yerinde kalır
GERI = .0035; ye = lambda x, a, b: (lambda t: t * t * (3 - 2 * t))(np.clip((x - a) / (b - a), 0, 1))
def cukur(P_):
    Q_ = P_.copy()
    for c, r in yari.values(): d_ = (P_ - c) * [1, 1, 1]; d_[:, 1] *= np.where(d_[:, 1] > 0, 1.35, 1.); d_[:, 0] *= np.where(d_[:, 0] * c[0] < 0, 1.3, 1.); Q_[:, 2] -= GERI * .8 * (1 - ye(np.linalg.norm(d_, axis=1) / r, 1.12, 2.1)) * (d_[:, 2] > -.2 * r)
    return Q_
V = cukur(V); SV = cukur(SV); yari = {s: (c - [0, 0, GERI], r) for s, (c, r) in yari.items()}
# dinlenmede üst kapak irisin %20'sini örtsün: ağ üstünde ışınla ölçülür. Göz açma hedefi .2'den sonra kapağı buruşturuyor, kalanı kapağın dönmesi verir
AC = sum(hedef(f'eye-{a}-opened-up') for a in ('left', 'right')); SAC = M1 @ AC[u]
# göz yüzeyi küre değil: kornea ~1 mm çıkıntılı. Kapak derisi her yerde onun önünde durur (genis: bakış oynayınca kornea gezer)
gozyuz = lambda t, r, genis=.56: r * .985 * (1 + .075 * np.clip(1 - (t / genis) ** 2, 0, 1) ** 1.2)
def it(P_, pay=.0006):
    Q_ = P_.copy()
    for c, r in yari.values(): d_ = Q_ - c; R_ = np.linalg.norm(d_, axis=1); t_ = np.arccos(np.clip(d_[:, 2] / np.maximum(R_, 1e-9), -1, 1)); eg = gozyuz(t_, r, .72) + pay; s_ = (R_ < eg) & (R_ > .8 * r) & (t_ < 1.25); Q_[s_] = c + d_[s_] / R_[s_, None] * eg[s_, None]
    return Q_
def ortme(k_):
    b_ = BVHTree.FromPolygons([tuple(a) for a in SV + k_ * SAC], [tuple(int(i) for i in f) for f in q1]); c, r = yari['l']; R_ = .475 * r
    for yy in np.linspace(R_, -R_, 200):
        t_ = b_.ray_cast((float(c[0]), float(c[1] + yy), float(c[2] + .05)), (0, 0, -1), 1.)[3]; te_ = np.linspace(0, .6, 400); Ry = gozyuz(te_, r); z_ = np.interp(abs(yy), Ry * np.sin(te_), Ry * np.cos(te_))
        if t_ is None or t_ > .05 - z_: return (R_ - yy) / (2 * R_)
    return 1.
ka_ = np.linspace(0, 1.4, 15); ko_ = np.array([ortme(a) for a in ka_]); acik = .2; print('kapak', ko_.round(2).tolist(), 'açma payı', round(acik, 3), 'örtme', round(ortme(acik), 3)); V = V + acik * AC; SV = SV + acik * SAC
# hedef doyuyor; kalan payı üst kapağın kendisi alır: kapak küre üstünde göz merkezi çevresinde birkaç derece yukarı döner, kat çizgisinde söner
def kaldir(P_, a_):
    Q_ = P_.copy()
    for c, r in yari.values():
        d_ = Q_ - c; te = np.arctan2(d_[:, 1], d_[:, 2]); ye = lambda x, a, b: np.clip((x - a) / (b - a), 0, 1) ** 2 * (3 - 2 * np.clip((x - a) / (b - a), 0, 1))
        w_ = ye(te, .02, .16) * (1 - ye(te, .55, 1.15)) * (1 - ye(np.abs(d_[:, 0]) / r, .75, 1.25)) * (1 - ye(np.linalg.norm(d_, axis=1) / r, 1.25, 1.7)) * a_; cs, sn = np.cos(w_), np.sin(w_); Q_[:, 1] = c[1] + d_[:, 1] * cs + d_[:, 2] * sn; Q_[:, 2] = c[2] + d_[:, 2] * cs - d_[:, 1] * sn
    return Q_
def kose_(P_):   # dış köşe sivrilir: kapaklar köşeye doğru birbirine yaklaşır (iç köşede daha az)
    Q_ = P_.copy()
    for c, r in yari.values():
        d_ = P_ - c; x_ = d_[:, 0] * np.sign(c[0]) / r; yk = np.clip(1 - (np.linalg.norm(d_, axis=1) / r - 1.02) / .55, 0, 1) * (d_[:, 2] > -.1 * r); t_ = np.clip((x_ - .40) / .50, 0, 1) ** 1.5 * .72 + np.clip((-x_ - .55) / .40, 0, 1) ** 1.5 * .35; yc = c[1] + .02 * r + .06 * r * np.clip(x_, 0, 1); Q_[:, 1] = P_[:, 1] + (yc - P_[:, 1]) * t_ * yk * np.exp(-(d_[:, 1] / r / .62) ** 4)
    return Q_
V = it(kose_(V)); SV = it(kose_(SV)); SV0 = SV; SAC = 0 * SAC; ka_ = np.linspace(0, .34, 13); ko_ = []
for a in ka_: SV = it(kaldir(SV0, a)); ko_.append(ortme(0))
kal_ = float(np.interp(-.18, -np.array(ko_), ka_)); SV = it(kaldir(SV0, kal_)); V = it(kaldir(V, kal_)); SD = np.array([it(SV + d_) - SV if n_.startswith('eye-') else d_ for n_, d_ in zip(MO, SD)]); print('kapak kaldırma', np.round(ko_, 2).tolist(), 'açı', round(kal_, 3), 'örtme', round(ortme(0), 3)); SN = normal(SV, q1)
# ---- doku: konum haritası üstünde anatomi boyası (melanin, kan, kıl gölgesi) ----
N = 2048; PM = np.zeros((N, N, 3), np.float32); NMAP = np.zeros((N, N, 3), np.float32); MK = np.zeros((N, N), bool)
def boya(uv, tri, vi_):
    for a, b in zip(tri, vi_):
        p = uv[a] * N; x0, y0 = np.floor(p.min(0) - 1.5).astype(int); x1, y1 = np.ceil(p.max(0) + 1.5).astype(int)
        if x0 < 0 or y0 < 0 or x1 > N or y1 > N: continue
        xs, ys = np.meshgrid(np.arange(x0, x1) + .5, np.arange(y0, y1) + .5); d = (p[1, 1] - p[2, 1]) * (p[0, 0] - p[2, 0]) + (p[2, 0] - p[1, 0]) * (p[0, 1] - p[2, 1])
        if abs(d) < 1e-9: continue
        l0 = ((p[1, 1] - p[2, 1]) * (xs - p[2, 0]) + (p[2, 0] - p[1, 0]) * (ys - p[2, 1])) / d; l1 = ((p[2, 1] - p[0, 1]) * (xs - p[2, 0]) + (p[0, 0] - p[2, 0]) * (ys - p[2, 1])) / d; l2 = 1 - l0 - l1; ku = np.minimum(np.minimum(l0, l1), l2); w = 1.2 / max(np.sqrt(abs(d)), 1); s = (ku > -w) & ((ku >= -1e-6) | ~MK[y0:y1, x0:x1])
        L = np.stack([l0, l1, l2], -1)[s]; PM[y0:y1, x0:x1][s] = L @ SV[b]; NMAP[y0:y1, x0:x1][s] = L @ SN[b]; MK[y0:y1, x0:x1][s] = True
boya(SU, uc(tq1), uc(q1)); p = PM[MK].astype(float); nn = NMAP[MK].astype(float); nn /= np.linalg.norm(nn, axis=1, keepdims=True) + 1e-9
x, y, z = p.T; ax = abs(x); yuz = y > 1.4; G = lambda a, b, r, r2=None: np.exp(-((ax - a) / r) ** 2 - ((y - b) / (r2 or r)) ** 2) * (z > ez - .05) * yuz
du = np.unique(F['body'][:, :, 0]); agizY = V[du][np.argmin(abs(V[du, 0]) + (V[du, 2] < ez) * 9 + abs(V[du, 1] - (ey - .068)) * .5)][1]
ud = np.array([J('oris05', 'tail'), J('oris01', 'tail'), J('oris03.L', 'tail'), J('oris07.L', 'tail')]); my = (ud[0][1] + ud[1][1]) / 2; mw = .0265; print('ağız', my, ud.round(3).tolist(), 'göz y', ey)
zb = np.zeros_like(x); burunU = z[(ax < .004) & (y > my) & (y < ey)].max(); by_ = y[(z > burunU - .002) & (ax < .004)].mean()
kav = .0085 * np.clip(1 - (ax / mw) ** 2, 0, 1) ** .5; ust = my + kav * (1 - .28 * np.exp(-(ax / .0035) ** 2)); alt = my - kav * 1.22
dudak = np.clip((ust - y) / .0016 + .5, 0, 1) * np.clip((y - alt) / .002 + .5, 0, 1) * (ax < mw) * (z > ez - .03) * yuz
g1 = fbm(p, 45, 4); g2 = fbm(p + 3, 260, 3); g3 = fbm(p + 9, 900, 2)
yum_ = lambda a, b, x: (lambda t: t * t * (3 - 2 * t))(np.clip((x - a) / (b - a), 0, 1)); N4 = 4096; F4, H4, O4 = tarama.pisir(ST, normal(ST, q1), q1, SU, tq1, TAR, KAY, N4); kucult = lambda a: a.reshape(N, 2, N, 2, *a.shape[2:]).mean((1, 3)); kiz_ = F4[..., 2] / np.maximum(F4[..., 1], 1e-3); F4[..., 2] = np.where(kiz_ > .86, F4[..., 1] * (.86 + .25 * (kiz_ - .86)), F4[..., 2])   # stüdyo flaşının sakal altına verdiği mor kayma
F2, O2 = kucult(F4), kucult(O4)
# fotoğraftaki kirpik ve kapak gölgesi lekesi: göz çevresinde komşusundan koyu kalan yer, komşu tonuna çekilir (kirpiği zaten teller çiziyor)
from scipy.ndimage import gaussian_filter as gf_
kl_ = np.zeros((N, N)); kl_[MK] = np.minimum(yum_(1.9, 1.35, np.min([np.linalg.norm((p - c) * [.8, 1, .8], axis=1) / r for c, r in yari.values()], 0)), yum_(.0135, .0095, y - ey)); L2 = F2 @ [.3, .55, .15]; gm = (O2 > .5) & (kl_ > 0); ort_ = np.median(L2[gm]); iyi = (gm & (L2 > ort_ * .80)).astype(float); den = gf_(iyi, 14) + 1e-4; hed_ = np.stack([gf_(F2[..., k] * iyi, 14) / den for k in range(3)], 2); hed_[den < .02] = [np.median(F2[..., k][gm]) for k in range(3)]; kr_ = kl_ * np.clip((1 - L2 / np.maximum(hed_ @ [.3, .55, .15], 1e-3) - .06) / .12, 0, 1) * (O2 > .5); kr_ = gf_(kr_, 1.5)[..., None]; F2 = F2 * (1 - kr_) + hed_ * kr_; k4_ = np.kron(kr_[..., 0], np.ones((2, 2)))[..., None]; F4 = (F4 * (1 - k4_) + np.kron(hed_, np.ones((2, 2, 1))) * k4_).astype(np.float32); print('kirpik lekesi giderilen piksel', int((kr_ > .5).sum()))
fo, ok_ = F2[MK].astype(float), O2[MK].astype(float); lum = fo @ [.3, .55, .15]
kir_ = (fo[:, 0] - fo[:, 1]) / (fo.sum(1) + 1e-3); dudF = np.clip((kir_ - .27) / .10, 0, 1) * (ax < mw + .004) * (abs(y - my) < .019) * (z > ez - .03) * yuz; dudak = np.where(ok_ > .5, dudF, dudak)
mel = .118 + .018 * g1 + .012 * g2; hb = .122 + .026 * fbm(p + 5, 60, 3) + .040 * g2 + .020 * fbm(p + 8, 140, 3)
hb += .045 * G(.043, ey - .04, .021) + .065 * G(0, by_, .014) + .02 * G(0, ey + .055, .05, .02) + .035 * G(ex, ey - .002, .022, .012) + .09 * np.exp(-((ax - .078) / .014) ** 2) * (z < ez - .05) * yuz; mel += .022 * G(ex, ey - .012, .017, .007) + .012 * G(ex, ey + .006, .02, .008)
cil = np.zeros(len(p))   # çil ve ben: yalnız yanak, burun, el sırtı
from scipy.spatial import cKDTree
A = cKDTree(p); aday = p[(z > ez - .06) & yuz & (ax < .07) | ~yuz]
for c, r, k in zip(aday[rs.choice(len(aday), 420)], rs.uniform(.0004, .0011, 420), rs.uniform(.02, .11, 420)):
    i = A.query_ball_point(c, r * 2.2); cil[i] = np.maximum(cil[i], k * np.exp(-(np.linalg.norm(p[i] - c, axis=1) / r) ** 2))
mel += cil; mel = mel * (1 - .45 * dudak) + .03 * dudak; hb = hb * (1 - dudak) + (.27 + .05 * g3) * dudak
# kıl alanları
cizgi = ey + .074 - .036 * np.clip((ax - .042) / .03, 0, 1); kulak = (ax > .066) & (abs(y - ey + .008) < .036) & (z < ez - .055) & (z > ez - .13)
def sacli(p):
    x, y, z = p.T; ax = abs(x); c = ey + .068 - .022 * np.clip((ax - .046) / .020, 0, 1) - .034 * np.clip((ax - .063) / .007, 0, 1) - .003 * np.cos(x * 70) - .0016 * np.sin(x * 390 + 1); on = np.clip((y - c) / .017, 0, 1) ** 1.3 * (z > ez - .055); yan = (z <= ez - .055) * np.clip((y - (ey - .006 + .016 * np.clip((z - ez + .095) / .04, 0, 1))) / .008, 0, 1); ar = (z < ez - .125) * np.clip((y - (ey - .06)) / .012, 0, 1); k = (ax > .0790) & (abs(y - ey + .012) < .04) & (z < ez - .05) & (z > ez - .132); fav = .75 * np.clip((.0125 - abs(z - ez + .046)) / .011, 0, 1) * np.clip((y - ey + .030) / .026, 0, 1) * (ax > .056) * (y < ey + .05); return np.maximum(np.maximum(np.maximum(on, yan), ar) * ~k, fav * (ax < .0745)) * (y > 1.45)
kasy = lambda ax: ey + .0212 + .0038 * np.clip((ax - ex + .012) / .024, 0, 1) - .13 * np.maximum(0, ax - ex - .011)
_kb = (ok_ > .5) & yuz & (abs(y - ey - .020) < .020) & (ax > .006) & (ax < .062) & (z > ez - .03); _kt = cKDTree(p[_kb]); _kd = np.clip((.80 - lum[_kb] / np.percentile(lum[_kb], 80)) / .38, 0, 1) * np.clip((y[_kb] - ey - .0095) / .003, 0, 1); print('kaş dokuda', int((_kd > .5).sum()), 'dudak', int((dudF > .5).sum()))
def kasli(q):   # kaşın yeri fotoğraftan okunur
    d_, i_ = _kt.query(q, k=8); return np.where(d_[:, 0] < .0012, _kd[i_].mean(1), 0)
def kasli0(p): x, y, z = p.T; ax = abs(x); return np.clip(1.35 - abs(y - kasy(ax)) / np.interp(ax, [.011, .03, .055], [.0066, .0060, .0026]), 0, 1) * np.clip((ax - .0100) / .010, 0, 1) ** .8 * np.clip((ex + .030 - ax) / .010, 0, 1) * (z > ez - .03)
def sakalli(p):
    x, y, z = p.T; ax = abs(x); yan = np.clip((my + .012 + 1.15 * np.maximum(0, ax - .036) - y) / .026, 0, 1) * np.clip((y - (my - .078)) / .022, 0, 1) * np.clip((z - ez + .098) / .02, 0, 1); biy = np.exp(-((y - my - .013) / .0062) ** 2) * np.clip((.034 - ax) / .010, 0, 1) * (z > ez - .02); f = np.exp(-((y - my + .014) / .004) ** 2) * (ax < .012); return np.clip(np.maximum(yan * (1 - .35 * np.exp(-((ax - .031) / .010) ** 2) * (y > my - .02)), np.maximum(biy, f)), 0, 1) * (y > 1.4)
kil = .70 * sacli(p) ** 1.4 +   .46 * kasli(p) ** 1.3 * 0
# yükseklik: dudak çizgisi, alın, göz kenarı, boyun kırışığı, el eklemleri, tırnak
h = .00007 * g2 + .00005 * g3; h -= .00016 * dudak * np.clip(np.sin(x * 2600 + 5 * g2), -.2, 1); aln = np.exp(-((y - ey - .055) / .016) ** 2) * np.exp(-(ax / .038) ** 2) * (z > ez); hk = -.00034 * aln * np.clip(np.sin((y + .004 * np.cos(x * 55) + .0015 * g1) * 760), .3, 1)
kaz = np.exp(-((ax - ex - .025) / .009) ** 2 - ((y - ey) / .011) ** 2) * (z > ez - .04) * yuz; hk -= .00030 * kaz * np.clip(np.sin(np.arctan2(y - ey, ax - ex - .008) * 17), .1, 1); by = (y < my - .075) & yuz; hk -= .00016 * by * np.clip(np.sin((y + .010 * np.cos(x * 22)) * 420 + 1.5 * g1), .55, 1)
gl = np.exp(-((ax - .0085) / .0022) ** 2 - ((y - ey - .026) / .012) ** 2) * (z > ez - .02) * yuz; nas = np.exp(-((ax - .026 - .55 * np.clip(by_ - y, 0, .05)) / .0022) ** 2) * np.clip((by_ + .006 - y) / .008, 0, 1) * np.clip((y - my + .012) / .012, 0, 1) * (z > ez - .05) * yuz; hk -= .00036 * gl + .00034 * nas   # kaş arası dikey çizgiler, burun kanadı çizgisi
tir = np.zeros(len(p)); pc = p[~yuz]; nc = nn[~yuz]; hh = np.zeros(len(pc)); tt = np.zeros(len(pc)); mm = np.zeros(len(pc))
for d in 'LR':
    av = np.cross(P('finger2-1.' + d) - P('wrist.' + d), P('finger5-1.' + d) - P('wrist.' + d)); av /= np.linalg.norm(av); av *= 1 if d == 'L' else -1   # el sırtı yönü
    if av[1] < 0: av = -av
    for i in range(1, 6):
        ek_ = [P(f'finger{i}-{j}.{d}') for j in (1, 2, 3)] + [JT[ix[f'finger{i}-3.{d}']]]; dr = av if i > 1 else av * .35 + np.cross(ek_[3] - ek_[2], av) * 0 + np.array([(-1 if d == 'L' else 1) * .4, .2, .75])
        dr = dr / np.linalg.norm(dr)
        for j in (1, 2):   # boğum çizgileri
            e_ = (ek_[j + 1] - ek_[j - 1]); e_ /= np.linalg.norm(e_); r = pc - ek_[j]; s = r @ e_; R = np.linalg.norm(r - np.outer(s, e_), axis=1); k = np.exp(-(s / .0065) ** 2) * (R < .016); hh -= .00026 * k * np.clip(np.sin(s * 2700 + 2 * gurultu(pc, 300)), .15, 1); mm += .05 * k * (nc @ dr > .1)
        e_ = ek_[3] - ek_[2]; L = np.linalg.norm(e_); e_ /= L; r = pc - ek_[2]; s = r @ e_ / L; ya = np.cross(e_, dr); yn = r @ ya; R = np.linalg.norm(r - np.outer(s * L, e_), axis=1); tt = np.maximum(tt, np.clip((s - .48) / .06, 0, 1) * np.clip((.0068 - abs(yn)) / .0012, 0, 1) * (nc @ dr > .45) * (R < .02) * (s < 1.25))
tir[~yuz] = tt; h[~yuz] += hh; mel[~yuz] += mm; mel *= 1 - .6 * tir; hb = hb * (1 - tir) + .30 * tir
damar = np.clip(1 - abs(gurultu(p * [1, 1, 1] + 4, 62)) * 16, 0, 1) * ~yuz * (nn[:, 1] > .2); h += .00012 * damar * (1 - tir); mel += .012 * damar * (1 - tir)
kapi = lambda v: np.clip(v * 255 + rs.uniform(-.5, .5, len(v)), 0, 255).astype(np.uint8); im = np.zeros((N, N, 3), np.uint8); im[..., 0] = 40; im[..., 1] = 60; im[MK] = np.stack([kapi(mel), kapi(hb), kapi(kil)], 1); Image.fromarray(im).save(OUT + '/deri.webp', quality=90, method=6)
# normal: yüksekliğin doku eğimi, gerçek texel boyuna bölünür
H = np.zeros((N, N)); H[MK] = h; tx = np.maximum(np.linalg.norm(np.gradient(PM, axis=1), axis=2), 5e-5); ty = np.maximum(np.linalg.norm(np.gradient(PM, axis=0), axis=2), 5e-5); gx = np.gradient(H, axis=1) / tx; gy = np.gradient(H, axis=0) / ty; ic = MK & np.roll(MK, 2, 0) & np.roll(MK, -2, 0) & np.roll(MK, 2, 1) & np.roll(MK, -2, 1); gx[~ic] = 0; gy[~ic] = 0
# gerçek gözenek: 4096'lık yükseklik haritası, fotoğraf rengiyle birlikte
buyut = lambda a: np.kron(a, np.ones((2, 2), np.float32)); mm4 = buyut(np.minimum(tx, 6e-4).astype(np.float32)) / 2; my4 = buyut(np.minimum(ty, 6e-4).astype(np.float32)) / 2; h4 = H4 * O4 * tarama.GOZENEK; gx4 = np.gradient(h4, axis=1) / mm4; gy4 = np.gradient(h4, axis=0) / my4; k4 = O4 > .98; gx4[~k4] = 0; gy4[~k4] = 0; print('gözenek eğimi', np.percentile(abs(gx4[k4]), [50, 95, 99]).round(3))
yag = np.full((N, N), .30); pz = np.full(len(p), .30); pz += .30 * G(0, by_, .016) + .22 * G(0, ey + .045, .035, .025) + .12 * G(.03, ey - .025, .02) + .28 * dudak + .45 * tir - .1 * ~yuz; yag[MK] = pz
im = np.stack([np.clip(128 - gx * 118, 0, 255), np.clip(128 - gy * 118, 0, 255), np.clip(yag * 255, 0, 255)], 2).astype(np.uint8); Image.fromarray(im).save(OUT + '/deri-n.webp', quality=92, method=6)
im4 = np.stack([np.clip(128 - (buyut(gx) + gx4) * 118, 0, 255), np.clip(128 - (buyut(gy) + gy4) * 118, 0, 255), np.kron(im[..., 2], np.ones((2, 2)))], 2).astype(np.uint8); Image.fromarray(im4).save(OUT + '/deri-n4.webp', quality=88, method=6); Image.fromarray(im4).resize((N, N), Image.BOX).save(OUT + '/deri-n.webp', quality=90, method=6)
# renk: fotoğraf; elde ve taramanın bittiği yerde aynı tona ayarlanmış melanin/kan modeli
mod = np.array([.80, .665, .60]) * np.exp(-(mel * (.55 + .1 * 8))[:, None] * 1.55 * np.array([1., 1.5, 2.35])) * np.exp(-hb[:, None] * np.array([.36, 1.95, 1.72])); sc = (ok_ > .9) & yuz & (sacli(p) < .1) & (abs(y - my) > .03) & (y > my); oran = np.median(fo[sc], 0) / np.median(mod[sc], 0); print('foto/model tonu', oran.round(3)); M2 = np.zeros((N, N, 3)); M2[MK] = mod * oran * (1 - .25 * tir[:, None] * 0)
R4 = F4 * O4[..., None] + np.stack([np.asarray(Image.fromarray(M2[..., k].astype(np.float32)).resize((N4, N4), Image.BILINEAR)) for k in range(3)], 2) * (1 - O4[..., None]); R4 = (np.clip(R4, 0, 1) ** (1 / 2.2) * 255 + .5).astype(np.uint8); Image.fromarray(R4).save(OUT + '/renk4.webp', quality=88, method=6); Image.fromarray(R4).resize((N, N), Image.LANCZOS).save(OUT + '/renk.webp', quality=90, method=6)
HK = np.zeros((N, N)); HK[MK] = hk; kx = np.gradient(HK, axis=1) / tx; ky = np.gradient(HK, axis=0) / ty; kx[~ic] = 0; ky[~ic] = 0; SM = np.zeros((N, N)); SM[MK] = sakalli(p) * (1 - dudak)
Image.fromarray(np.stack([np.clip(128 - kx * 118, 0, 255), np.clip(128 - ky * 118, 0, 255), SM * 255], 2).astype(np.uint8)).resize((1024, 1024), Image.BOX).save(OUT + '/kiris.webp', quality=92, method=6)   # xy: kırışık eğimi (şiddeti gerinimden gelir), z: sakal bölgesi
# gözenek: 512'lik döşenen hücre dokusu (xy eğim, z oyuk)
n = 512; c = rs.uniform(0, n, (2600, 2)); r = rs.uniform(1.6, 3.6, 2600); gy_, gx_ = np.mgrid[0:n, 0:n] + .5; kt = cKDTree(c, boxsize=n); d_, i_ = kt.query(np.stack([gx_.ravel(), gy_.ravel()], 1), k=2); po = np.exp(-(d_[:, 0] / r[i_[:, 0]]) ** 2).reshape(n, n); cz = np.clip(1 - (d_[:, 1] - d_[:, 0]) / 1.6, 0, 1).reshape(n, n); hg = -po * 1. - cz * .42; gx = (np.roll(hg, -1, 1) - np.roll(hg, 1, 1)) / 2; gy = (np.roll(hg, -1, 0) - np.roll(hg, 1, 0)) / 2
Image.fromarray(np.stack([np.clip(128 - gx * 300, 0, 255), np.clip(128 - gy * 300, 0, 255), np.clip(255 + hg * 150, 0, 255)], 2).astype(np.uint8)).save(OUT + '/gozenek.webp', quality=92, method=6); print('doku tamam')

# ---- köşe biriktirici ----   mal: 0 deri 1 göz 2 kıl 3 kumaş 4 bot 5 metal 6 polimer 7 diş/ağız
PA = []
def ekle(v, n, tri, uv, w, mal, ao=1., kizar=0., ince=0., mor=None, kumas=None, renk=0., sinif=0, tp=0):
    c = len(v); f = lambda a: np.broadcast_to(np.asarray(a, float), (c,)).copy(); PA.append(dict(v=v, n=n, t=np.asarray(tri), uv=uv if uv is not None else np.zeros((c, 2)), w=w, mal=f(mal), ao=f(ao), k=f(kizar), i=f(ince), m=mor, ku=np.full(c, -1) if kumas is None else kumas, r=f(renk), s=sinif, tp=tp))
def isin(v, n, bvh, uz, k=28, ice=False):
    q = rs.normal(size=(k, 3)); q /= np.linalg.norm(q, axis=1, keepdims=True); o = np.zeros(len(v)); s = -1 if ice else 1
    for i in range(len(v)):
        d = q * (.45 if ice else 1) + s * n[i] * 1.03; b = Vector(v[i] + s * n[i] * .0012); t_ = 0
        for e in d:
            r = bvh.ray_cast(b, Vector(e / np.linalg.norm(e)), uz)[3]
            t_ += (uz if r is None else r) if ice else (0 if r is None else (1 - r / uz))
        o[i] = t_ / k if ice else 1 - t_ / k
    return o
bvh0 = BVHTree.FromPolygons([tuple(a) for a in V], [tuple(int(i) for i in f) for f in F['body'][:, :, 0]])
Mn = q1.max() + 1; aoS = isin(SV, SN, bvh0, .09); inS = np.clip(isin(SV, SN, bvh0, .05, 8, True) / .03, 0, 1)
ax = abs(SV[:, 0]); y = SV[:, 1]; z = SV[:, 2]; ys = y > 1.4; kz = np.clip(np.exp(-((ax - .042) / .024) ** 2 - ((y - ey + .042) / .026) ** 2) * (z > ez - .06) + .8 * np.exp(-(ax / .014) ** 2 - ((y - by_) / .016) ** 2) + .9 * (ax > .07) * (abs(y - ey) < .04) + .7 * (y < my - .07) * (y > 1.4), 0, 1) * ys + .35 * ~ys
# (köşe, doku) çiftleri
pr = np.stack([q1.ravel(), tq1.ravel()], 1); pu, pi = np.unique(pr, axis=0, return_inverse=True); qs = pi.reshape(-1, 4); a = pu[:, 0]
ekle(SV[a], SN[a], uc(qs), SU[pu[:, 1]], SW[a], 0, aoS[a], kz[a], 1 - inS[a], SD[:, a])
bir = lambda k, n: np.eye(NK)[np.full(n, ix[k])]
# göz: kornea çıkıntılı yuvar; iris derinliği gölgelendiricide
for s, D_ in zip('lr', 'LR'):
    c, r = yari[s]; ku = 28; th = np.array([0, .1, .2, .3, .4, .47, .55, .68, .85, 1.1, 1.45, 1.8]); vv = [[0, 0, 1.075]]; 
    for t_ in th[1:]:
        rr = 1 + .075 * np.clip(1 - (t_ / .56) ** 2, 0, 1) ** 1.2
        for k in range(ku): f = 2 * np.pi * k / ku; vv.append([rr * np.sin(t_) * np.cos(f), rr * np.sin(t_) * np.sin(f), rr * np.cos(t_)])
    vv = np.array(vv); t = [[0, 1 + k, 1 + (k + 1) % ku] for k in range(ku)]
    for j in range(len(th) - 2):
        for k in range(ku): a_, b_ = 1 + j * ku + k, 1 + j * ku + (k + 1) % ku; t += [[a_, a_ + ku, b_ + ku], [a_, b_ + ku, b_]]
    t = np.array(t); n_ = np.zeros_like(vv); cr = np.cross(vv[t[:, 1]] - vv[t[:, 0]], vv[t[:, 2]] - vv[t[:, 0]]); [np.add.at(n_, t[:, k], cr) for k in range(3)]; n_ /= np.linalg.norm(n_, axis=1, keepdims=True); ekle(c + vv * r * .985, n_, t, vv[:, :2] * .5 + .5, bir('eye.' + D_, len(vv)), 1, .92, 0, 0)
# dişler ve dil
for g_, k in (('helper-upper-teeth', 'head'), ('helper-lower-teeth', 'jaw'), ('helper-tongue', 'jaw')):
    uu, qq = sik(F[g_][:, :, 0]); M, q = bol(qq, len(uu)); v = M @ V[uu]; ekle(v, normal(v, q), uc(q), None, bir(k, len(v)), 7, .55, 0, 0, np.array([M @ d[uu] for d in D]), None, 0 if 'teeth' in g_ else 1)
# teller: saç, kaş, sakal, kirpik
tri = uc(q1); alan = np.linalg.norm(np.cross(SV[tri[:, 1]] - SV[tri[:, 0]], SV[tri[:, 2]] - SV[tri[:, 0]]), axis=1)
def okt(t):   # birim yön -> iki bayt (sekizyüzlü açılım)
    t = t / (np.abs(t).sum(1, keepdims=True) + 1e-9); a = t[:, :2].copy(); alt = t[:, 2] < 0; a[alt] = (1 - np.abs(t[alt][:, [1, 0]])) * np.where(t[alt][:, :2] >= 0, 1, -1); return np.clip(a * .5 + .5, 0, 1)
def serit(P_, en, w0, d0, renk, ao0, zr, n0, sinif=1):
    """P_: (tel, düğüm, 3) eğriler. Köşe telin ekseninde durur; gölgelendirici şeridi kameraya dönük açar (kum = -(2 + yan + yarı en µm * 2))."""
    c, q, _ = P_.shape; seg = q - 1; m = 2 * seg + 1; T_ = np.gradient(P_, axis=1); T_ /= np.linalg.norm(T_, axis=2, keepdims=True) + 1e-12; u_ = np.concatenate([np.zeros((c, 1)), np.cumsum(np.linalg.norm(np.diff(P_, axis=1), axis=2), 1)], 1); s_ = np.repeat(np.arange(q), 2)[:m]; yan_ = np.tile([0, 1], q)[:m]
    k_ = np.linspace(1, 0, q) ** .55; e_ = np.round(en[:, None] * (.25 + .75 * k_)[None] * 1e6).astype(int).clip(1, 2000)[:, s_]; v = P_[:, s_].reshape(-1, 3); T_ = T_[:, s_].reshape(-1, 3); o_ = np.arange(c) * m; ts = np.stack([np.stack([o_ + 2 * a, o_ + 2 * a + 1, o_ + 2 * a + 3], 1) if b == 0 else np.stack([o_ + 2 * a, o_ + 2 * a + 3, o_ + 2 * a + 2], 1) for a in range(seg - 1) for b in (0, 1)] + [np.stack([o_ + 2 * seg - 2, o_ + 2 * seg - 1, o_ + 2 * seg], 1)], 1).reshape(-1, 3)
    uv = np.stack([np.repeat(zr, m), np.clip(u_[:, s_].ravel() / .09, 0, 1)], 1); ot = okt(T_); nn_ = np.repeat(n0, m, 0); ao0 = np.repeat(np.broadcast_to(ao0, c), m); aa = np.clip(ao0 + (1 - ao0) * np.tile(np.linspace(0, 1, q)[s_], c), 0, 1)
    ekle(v, nn_, ts, uv, np.repeat(w0, m, 0), 2, aa, ot[:, 0], ot[:, 1], None if d0 is None else np.repeat(d0, m, 1), -(2 + np.tile(yan_, c) + e_.ravel() * 2), renk, sinif, 2 * seg - 1)
def kok(mask, adet):
    # yoğunluk üçgene değil kökün kendi yerine göre: sınır ağın dörtgenlerini izlemez
    oz = np.maximum(mask(SV[tri].mean(1)), mask(SV)[tri].max(1)); pr = alan * oz; pr /= pr.sum(); i = rs.choice(len(tri), adet * 8, p=pr); r = np.sort(rs.rand(adet * 8, 2), 1); b = np.stack([r[:, 0], r[:, 1] - r[:, 0], 1 - r[:, 1]], 1); sec_ = np.nonzero(rs.rand(adet * 8) * oz[i] < mask((SV[tri[i]] * b[..., None]).sum(1)))[0][:adet]; assert len(sec_) == adet, len(sec_); i = i[sec_]; b = b[sec_]; kk = tri[i]; n0 = (SN[kk] * b[..., None]).sum(1); return (SV[kk] * b[..., None]).sum(1), n0 / np.linalg.norm(n0, axis=1, keepdims=True), (SW[kk] * b[..., None]).sum(1), (SD[:, kk] * b[None, ..., None]).sum(2)
bir_ = lambda a: a / (np.linalg.norm(a, axis=-1, keepdims=True) + 1e-12)
def tel(mask, adet, boy, en, yonf, seg, renk, yat=.0):
    p0, n0, w0, d0 = kok(mask, adet); y0 = bir_(bir_(yonf(p0, n0)) + rs.normal(0, .13, p0.shape)); L = boy(p0) * rs.uniform(.65, 1.12, adet); P_ = [p0 - n0 * .0004]; yy = y0
    for _ in range(seg): P_.append(P_[-1] + yy * (L / seg)[:, None]); yy = bir_(yy + (yonf(p0, n0 * 0) * .8 - yy) * yat)
    serit(np.stack(P_, 1), en * rs.uniform(.7, 1.2, adet), w0, d0, renk, .6, rs.rand(adet), bir_(n0 * .75 + y0 * .25))
teg = lambda d, n: d - n * (d * n).sum(1, keepdims=True)
# --- saç: yanlarda kısa ve aşağı doğru incelen, üstte uzun, öne yükselip geriye taranmış katmanlar.
# Her tel kafatasının yüzeyi üstünde yürür: yön alanını izler, köküne göre belirlenen yüksekliğe çıkar; deriye giremez.
KT = cKDTree(SV[(SV[:, 1] > ey - .07)]); KTi = np.nonzero(SV[:, 1] > ey - .07)[0]
def yuzey(p): d_, i_ = KT.query(p, k=6); w = 1 / (d_ + 1e-4) ** 2; w /= w.sum(1, keepdims=True); i_ = KTi[i_]; n = bir_((SN[i_] * w[..., None]).sum(1)); q = (SV[i_] * w[..., None]).sum(1); return p - n * ((p - q) * n).sum(1, keepdims=True), n
def ustluk(p): return yum(ey + .050, ey + .080, p[:, 1] + .10 * np.clip(-p[:, 2] + .02, 0, .12) * 0 - .22 * np.clip(abs(p[:, 0]) - .045, 0, 1))   # 0 yan, 1 üst
yum = lambda a, b, x: (lambda t: t * t * (3 - 2 * t))(np.clip((x - a) / (b - a), 0, 1))
def tarak(p):
    u = ustluk(p)[:, None]; on = yum(ez - .075, ez - .015, p[:, 2])[:, None]; ust_ = np.array([.42, .10, -.95]) * (1 - on) + np.array([.55, .55, -.62]) * on; yn = np.stack([0 * p[:, 0], np.full(len(p), -.80), np.full(len(p), -.62)], 1); return u * ust_ + (1 - u) * yn
def yukseklik(p):   # saçın tepe noktasında deriden uzaklığı (m)
    u = ustluk(p); on = yum(ez - .10, ez - .012, p[:, 2]); yan = np.interp(p[:, 1], [ey - .055, ey - .01, ey + .03, ey + .06], [.0008, .0022, .0060, .0120]); return yan * (1 - u) + u * (.019 + .009 * on)
def uzunluk(p):
    u = ustluk(p); on = yum(ez - .10, ez - .012, p[:, 2]); yan = np.interp(p[:, 1], [ey - .055, ey - .01, ey + .03, ey + .06], [.0025, .0065, .015, .028]); return yan * (1 - u) + u * (.046 + .020 * on)
def yuru(p0, n0, L, H, seg, sap, kab):
    """p0'dan başlayan eğriler. sap: tele özgü yön sapması, kab: kabarma hızı (küçük: kökten dik çıkar)."""
    P_ = [p0 - n0 * .0005]; s0 = p0.copy(); u = np.zeros(len(p0)); prev = teg(tarak(p0), n0)
    for a in range(seg):
        q, n = yuzey(s0); t = bir_(teg(tarak(s0) + sap, n)); t = bir_(t * .55 + bir_(prev) * .45); prev = t; ad = L / seg; u1 = u + ad; h0 = H * (1 - np.exp(-u / kab)); h1 = H * (1 - np.exp(-u1 / kab)); dh = np.clip(h1 - h0, 0, ad * .96); il = np.sqrt(np.maximum(ad ** 2 - dh ** 2, 0)); s0 = q + t * il[:, None]; q, n = yuzey(s0); s0 = q; u = u1; P_.append(q + n * (H * (1 - np.exp(-u / kab)))[:, None])
    return np.stack(P_, 1)
def sac(adet, tutam, mask, seg, en, sinif):
    g0, gn, _, _ = kok(mask, tutam); gL = uzunluk(g0) * rs.uniform(.80, 1.15, tutam); gH = yukseklik(g0) * rs.uniform(.72, 1.18, tutam); gs = rs.normal(0, .20, (tutam, 3)); GP = yuru(g0, gn, gL, gH, seg, gs, np.maximum(gH * .75, .0015))
    p0, n0, w0, d0 = kok(mask, adet); ki = cKDTree(g0).query(p0)[1]; yog = yum(.02, .75, sacli(p0)); L = uzunluk(p0) * rs.uniform(.72, 1.10, adet) * (.40 + .60 * yog); H = yukseklik(p0) * rs.uniform(.35, 1.08, adet) * (.45 + .55 * yog); P_ = yuru(p0, n0, L, H, seg, gs[ki] + rs.normal(0, .10, (adet, 3)), np.maximum(H * .75, .0015))
    t_ = np.linspace(0, 1, seg + 1)[None, :, None]; topl = (.62 * t_ ** 1.4) * ustluk(p0)[:, None, None]; topl = topl * np.exp(-(np.linalg.norm(GP[ki][:, -1] - P_[:, -1], axis=1) / .022) ** 2)[:, None, None]; P_ = P_ * (1 - topl) + GP[ki] * topl; P_ += np.cumsum(rs.normal(0, 1, P_.shape), 1) * t_ * .00028
    kacak = rs.rand(adet) < .025; P_[kacak] += (n0[kacak][:, None] * .006 + rs.normal(0, .0014, (kacak.sum(), 1, 3))) * t_ ** 1.5
    serit(P_, en * rs.uniform(.75, 1.25, adet) * (.22 + .78 * yog), w0, None, 0, .30 + .30 * yum(ez - .035, ez - .005, p0[:, 2]) + .35 * (1 - yog) * (1 - .0), np.clip(.5 + .30 * rs.normal(0, 1, tutam)[ki] * .5 + rs.normal(0, .10, adet), 0, 1), bir_(n0), sinif)
sac(9500, 420, lambda p: sacli(p) * (ustluk(p) > .35), 6, .00024, 1)
sac(9900, 900, lambda p: sacli(p) * (ustluk(p) <= .5), 3, .00013, 1)
# iç dolgu: saçın yarı yüksekliğinde kapalı bir yüzey; tellerin arasından deri görünmez, uzak kademelerde saçın hacmi budur
ortu = lambda p: yum(.10, .95, sacli(p)) * yum(.007, .016, uzunluk(p)); qm = ortu(SV)[q1].max(1) > .02; ku_, kq = sik(q1[qm]); kv = SV[ku_]; ke_ = np.sort(np.stack([kq, np.roll(kq, -1, 1)], 2).reshape(-1, 2), 1); kE, kc = np.unique(ke_, axis=0, return_counts=True); kn_y = np.unique(kE[kc == 1]); uz_ = cKDTree(kv[kn_y]).query(kv)[0]
KH = yukseklik(kv) * .60 * np.clip(uz_ / .026, 0, 1) ** 1.1 + .0003; kv2, kn2 = kv + SN[ku_] * KH[:, None], None; kn2 = normal(kv2, kq); ot = okt(bir_(teg(tarak(kv), SN[ku_])))
ekle(kv2, kn2, uc(kq), np.stack([ortu(kv), np.clip(uzunluk(kv) * .4 / .09, 0, 1)], 1), SW[ku_], 2, np.clip(.30 + KH * 12, 0, .75), ot[:, 0], ot[:, 1], None, None, .5, 2)
def kasyon(p, n): s = np.sign(p[:, :1]); a = np.abs(p[:, 0]); y_ = np.interp(a, [.012, .022, .05], [.80, .12, -.34]); return teg(np.stack([s[:, 0] * np.interp(a, [.012, .022], [.35, 1]), y_ + (kasy(a) - p[:, 1]) * 90, 0 * a], 1), n) + n * .16
tel(lambda p: kasli(p) ** 1.6, 1500, lambda p: np.full(len(p), .0066), .000058, kasyon, 3, 1, .1)
bvhS = BVHTree.FromPolygons([tuple(a) for a in SV], [tuple(int(i) for i in f) for f in q1])
for s, D_ in zip('lr', 'LR'):   # kirpik
    c, r = yari[s]
    for g_, adet, boy, kv in ((f'helper-{s}-eyelashes-2', 100, .0080, 1), (f'helper-{s}-eyelashes-1', 70, .0045, -1)):
        # kök, kapağın gerçek kenarında: göz merkezinden yukarı (aşağı) taranan ışının kapağa ilk değdiği yer
        p0 = []; ki_ = []
        while len(p0) < adet:
            xx = rs.uniform(-.80, .80) * r; rr = np.sqrt(r * r - xx * xx)
            for te in np.arange(0, 1.1, .02):
                yn_ = np.array([xx, kv * np.sin(te) * rr, np.cos(te) * rr]) / r; vu = bvhS.ray_cast(tuple(c), tuple(yn_), 1.5 * r)
                if vu[0] is not None: break
            if vu[0] is None or te == 0: continue
            p0.append(c + yn_ * (vu[3] + .0009)); ki_.append(q1[vu[2]][0])
        p0 = np.array(p0); w0 = SW[ki_]; d0 = SD[:, ki_]
        yan = (p0[:, 0] - c[0]) / r; y0 = np.stack([yan * .62, np.full(adet, .16 if kv > 0 else .12), np.full(adet, 1.)], 1); y0 += rs.normal(0, .07, y0.shape); y0 /= np.linalg.norm(y0, axis=1, keepdims=True); L = boy * rs.uniform(.65, 1.05, adet) * (1 - .25 * np.abs(yan - .3)); sg = 4; y00 = y0
        P_ = [p0]
        for k in range(sg): P_.append(P_[-1] + y0 * (L / sg)[:, None]); y0 = bir_(y0 + np.array([0, .33 * kv, -.05]))
        serit(np.stack(P_, 1), np.full(adet, .000070), w0, d0, 1, .8, np.full(adet, .5), np.tile([0, .3, .95], (adet, 1)))
print('teller tamam')

# ---- kıyafet: ceket + pantolon (serbest kumaş) + bot ----
ft = F['helper-tights'][:, :, 0]; ft = ft[(W[ft][:, :, el].sum(2).mean(1) < .35) & (V[ft][:, :, 1].mean(1) < 1.545)]
kolk = [ix[k + '.' + d] for d in 'LR' for k in ('upperarm01', 'upperarm02', 'lowerarm01', 'lowerarm02', 'wrist')]; kolw = W[:, kolk].sum(1); mv = lambda a: a[ft].mean(1)
KUMAS = []; kv_ = []; kn_ = []; kw_ = []; ks_ = []; kq_ = []; kbas = 0
def yumusat(v, q, it, a=.5, kos=None):
    E = np.unique(np.sort(np.stack([q, np.roll(q, -1, 1)], 2).reshape(-1, 2), 1), axis=0); n = len(v); A_ = sp.csr_matrix((np.ones(2 * len(E)), (np.r_[E[:, 0], E[:, 1]], np.r_[E[:, 1], E[:, 0]])), (n, n)); A_ = sp.diags(1 / np.maximum(np.asarray(A_.sum(1)).ravel(), 1)) @ A_
    for _ in range(it): v = v + (A_ @ v - v) * (a if kos is None else (a * kos)[:, None])
    return v
VT, V_BOY, V_YARI, KOLCEP = 1.405, .135, .060, {}   # V yakanın ucu, boyu, tepe yarı genişliği (human_realism.wgsl ile aynı)
def giysi(sec, tur):
    global kbas
    uu, qq = sik(ft[sec]); M, q = bol(qq, len(uu)); v = M @ V[uu]; w = M @ W[uu]; y = v[:, 1]; kol = w[:, kolk].sum(1); v = yumusat(v, q, 10, .5, np.clip((y - .1) / .06, 0, 1)); n = normal(v, q); sd = np.where(v[:, 0] > 0, 0, 1)
    if tur == 'ceket':
        d = .013 + .010 * np.clip((1.12 - y) / .15, 0, 1) * (1 - kol) + .006 * np.exp(-((y - 1.05) / .05) ** 2) * (1 - kol) + .006 * np.clip((y - 1.47) / .05, 0, 1) * (1 - kol); s = .004 + .062 * np.clip((1.06 - y) / .2, 0, 1) ** 1.2 * (1 - kol) + .010 * np.clip((1.30 - y) / .2, 0, 1) * (1 - kol); el_ = w[:, [ix[k + '.' + d_] for d_ in 'LR' for k in ('lowerarm01', 'lowerarm02', 'upperarm02')]].sum(1); s += .017 * el_ * (1 - w[:, [ix['wrist.L'], ix['wrist.R']]].sum(1)); 
        kir = .0030 * np.sin(y * 78 + 3 * np.sin(v[:, 0] * 14) + 1.3) * (1 - kol) * (y < 1.3)
    else:
        d = .010 + .006 * np.clip((.9 - y) / .3, 0, 1) + .010 * np.exp(-((y - .27) / .07) ** 2); s = .004 + .020 * np.clip((.93 - y) / .15, 0, 1) * np.clip((y - .21) / .08, 0, 1); kir = .0045 * np.exp(-((y - .27) / .06) ** 2) * np.sin(y * 170 + 2 * np.sin(v[:, 2] * 40)) + .003 * np.exp(-((y - .50) / .08) ** 2) * np.sin(y * 140 + 2 * v[:, 2] * 30)
    for d_, D_ in enumerate('LR'):   # kol/bacak silindirleri: eksenden en az yarıçap
        if tur == 'ceket': A_, B_, C_ = P('upperarm01.' + D_), P('lowerarm01.' + D_), P('wrist.' + D_); s_ = (kol > .5) & (sd == d_); R0 = lambda g: np.interp(g, [0, .3, .9, 1.1, 1.8, 2.05], [.0, .062, .057, .055, .046, .041])
        else: A_, B_, C_ = P('upperleg01.' + D_), P('lowerleg01.' + D_), P('foot.' + D_); s_ = (y < .78) & (y > .1) & (sd == d_); R0 = lambda g: np.interp(g, [0, .4, .9, 1.1, 1.65, 2.], [.0, .092, .078, .074, .070, .060])
        p_ = v[s_]; L1 = B_ - A_; L2 = C_ - B_; t1 = (p_ - A_) @ L1 / (L1 @ L1); t2 = (p_ - B_) @ L2 / (L2 @ L2); al = t2 > 0 if tur != 'ceket' else (t2 > 0) & (w[s_][:, [ix['lowerarm01.' + D_], ix['lowerarm02.' + D_], ix['wrist.' + D_]]].sum(1) > .4); e_ = np.where(al[:, None], B_ + L2 * np.clip(t2, 0, 1.1)[:, None], A_ + L1 * np.clip(t1, 0, 1)[:, None]); g_ = np.where(al, 1 + t2, t1); r = p_ - e_; R = np.linalg.norm(r, axis=1); f = np.arctan2(r[:, 2], r[:, 1] if tur == 'ceket' else r[:, 0]); kk = np.exp(-((g_ - 1) / .28) ** 2) * .0042 * np.sin(g_ * 38 + 1.7 * np.sin(2 * f)); v[s_] = e_ + r / np.maximum(R, .004)[:, None] * np.maximum(R, R0(g_) - .012)[:, None]; kir[s_] = kir[s_] * (tur != 'ceket') + kk
    v = v + n * (d + kir)[:, None]; v = yumusat(v, q, 2); s = np.clip(s, .0, .07)
    kn = np.unique(np.concatenate([e for e in [np.sort(np.stack([q, np.roll(q, -1, 1)], 2).reshape(-1, 2), 1)]]), axis=0, return_counts=True); kenar = np.unique(kn[0][kn[1] == 1])   # açık kenar
    # açık kenarları düzle: her kenar halkası kendi düzlemine iner, kayma komşulara sönerek yayılır (düz dikilmiş etek, yaka, manşet)
    from scipy.sparse.csgraph import connected_components
    ke = kn[0][kn[1] == 1]; lab = connected_components(sp.csr_matrix((np.ones(len(ke)), (ke[:, 0], ke[:, 1])), (len(v), len(v))), directed=False)[1]; kay = np.zeros_like(v); E_ = kn[0]; Ko = sp.csr_matrix((np.ones(2 * len(E_)), (np.r_[E_[:, 0], E_[:, 1]], np.r_[E_[:, 1], E_[:, 0]])), (len(v), len(v))); Ko = sp.diags(1 / np.asarray(Ko.sum(1)).ravel().clip(1)) @ Ko
    for l_ in np.unique(lab[kenar]):
        i_ = kenar[lab[kenar] == l_]; c_ = v[i_].mean(0); ek_ = np.linalg.svd(v[i_] - c_, full_matrices=False)[2][2]; ek_ = np.array([0, 1., 0]) if abs(ek_[1]) > .93 else ek_; kay[i_] = -np.outer((v[i_] - c_) @ ek_, ek_); print(tur, 'kenar', len(i_), c_.round(3), 'dalga mm', round(float(abs((v[i_] - c_) @ ek_).max()) * 1000, 1))
    sb = kay[kenar].copy()
    for _ in range(14): kay = Ko @ kay * .93; kay[kenar] = sb
    v = v + kay
    n = normal(v, q); kv_.append(v); kn_.append(n); kw_.append(w); ks_.append(s); kq_.append(q + kbas); b = kbas; kbas += len(v); bv_ = BVHTree.FromPolygons([tuple(a) for a in v], [tuple(int(i) for i in f) for f in q]); ao = isin(v, n, bv_, .07, 20)
    kab = np.zeros(len(v))   # cep kabarıklığı: kumaşın kendi yüzeyi dışarı iter, ayrı parça yok, içine geçme olamaz
    if tur == 'ceket':
        gc = lambda a, b, c_, d_: np.clip(1.25 - np.maximum(abs(a) / c_, abs(b) / d_), 0, .4) / .4
        kab = .45 * gc(abs(v[:, 0]) - .088, v[:, 1] - 1.325, .048, .062) * (v[:, 2] > .05) * (kol < .3)
        for D_ in 'LR': A_, B_ = P('upperarm01.' + D_), P('lowerarm01.' + D_); e_ = bir_(B_ - A_); L_ = np.linalg.norm(B_ - A_); dis = bir_(np.array([(1 if D_ == 'L' else -1), .9, .0]) - e_ * (np.array([(1 if D_ == 'L' else -1), .9, .0]) @ e_)); on_ = np.cross(e_, dis); r_ = v - A_; kab = np.maximum(kab, .55 * gc(r_ @ e_ - .46 * L_, r_ @ on_, .068, .046) * (r_ @ dis > .01) * (kol > .3) * (np.sign(v[:, 0]) == (1 if D_ == 'L' else -1))); KOLCEP[D_] = [*A_, *e_, *dis, L_]
    else: kab = .95 * np.clip(1.25 - np.maximum(abs(v[:, 2] - .012) / .070, abs(v[:, 1] - .61) / .085), 0, .4) / .4 * (abs(v[:, 0]) > .13)
    ay = np.where(kol > .5, np.arctan2(v[:, 2], v[:, 0] * 2) * .1, np.arctan2(v[:, 2], np.abs(v[:, 0]) - (0 if tur == 'ceket' else .09)) * .12); ekle(v, n, uc(q), np.stack([ay + .5, v[:, 1] * .5], 1), w, 3, ao, 0, kab, None, np.arange(b, b + len(v)), 0 if tur == 'ceket' else 1); print(tur, len(v))
    if tur == 'ceket':   # yaka: gömleğin aynı parçacıklarına asılı ikinci kat, boyun ve V kenarından dışa devrik
        ky_ = kenar[(v[kenar][:, 1] > 1.45) & (abs(v[kenar][:, 0]) < .15)]; t_ = np.linspace(0, 1, 30)[:, None]; HW = float(np.interp(1.0, [0, 1], [0, .062])); vy = VT + (v[ky_][v[ky_][:, 2] > .02][:, 1].min() - VT) * t_[:, 0]; hw = V_YARI * ((vy - VT) / V_BOY).clip(0, 1) ** .8; on_ = v[(v[:, 2] > 0) & (kol < .2)]; zt = cKDTree(on_[:, :2]); cz_ = np.concatenate([np.stack([s_ * hw, vy, on_[zt.query(np.stack([s_ * hw, vy], 1))[1], 2]], 1) for s_ in (1, -1)]); boy_ = v[ky_]; ic_ = (boy_[:, 2] > 0) & (abs(boy_[:, 0]) < V_YARI * ((boy_[:, 1] - VT) / V_BOY).clip(0, 1) ** .8 - .004); boy_ = boy_[~ic_]
        bc = boy_.mean(0) * [0, 1, 1]; e3 = np.linalg.svd(boy_ - boy_.mean(0), full_matrices=False)[2][2]; e3 = e3 * np.sign(e3[1]) * [0, 1, 1]; e3 /= np.linalg.norm(e3); e2 = np.cross([1, 0, 0], e3); zz = (boy_ - bc) @ e2; A2 = np.stack([boy_[:, 0] ** 2, zz ** 2, zz], 1); c1, c2, c3 = np.linalg.lstsq(A2, np.ones(len(boy_)), rcond=None)[0]; zc = -c3 / (2 * c2); kk_ = 1 + c2 * zc * zc; print('yaka halkası merkez', bc.round(4).tolist(), 'normal', e3.round(4).tolist(), 'kayma', round(zc, 4), 'yarıçap', round((kk_ / c1) ** .5, 4), round((kk_ / c2) ** .5, 4), 'sapma mm', round(float(abs((boy_ - bc) @ e3).max() * 1000), 1), round(float(abs(np.sqrt((boy_[:, 0] ** 2 * c1 + (zz - zc) ** 2 * c2) / kk_) - 1).max()) * 60, 1))
        yk = cKDTree(np.concatenate([boy_, cz_[cz_[:, 1] > VT + .02]])).query(v)[0]; sm = (yk[q].min(1) < .066) & (v[q][:, :, 1].mean(1) > 1.40) & (kol[q].max(1) < .6); uy, qy = sik(q[sm]); print('yaka', len(uy), 'boyun kenarı y', boy_[:, 1].min().round(3), boy_[:, 1].max().round(3))
        ekle(v[uy], n[uy], uc(qy), np.stack([ay[uy] + .5, yk[uy] / .1], 1), w[uy], 3, np.ones(len(uy)), 1 / 8, np.full(len(uy), .42), None, b + uy, 0)
giysi(mv(V[:, 1]) > .875, 'ceket'); giysi((mv(V[:, 1]) < 1.03) & (mv(kolw) < .2) & (mv(V[:, 1]) > .13), 'pantolon')
uu, qq = sik(ft[(mv(V[:, 1]) > 1.34) & (mv(kolw) < .35) & (mv(np.abs(V[:, 0])) < .19)]); M, q = bol(qq, len(uu)); v = M @ V[uu]; w = M @ W[uu]; v = yumusat(v, q, 4, .5); n = normal(v, q); v = v + n * .0045; n = normal(v, q); ekle(v, n, uc(q), np.stack([v[:, 0] * .5 + .5, v[:, 1] * .5], 1), w, 3, np.clip(.55 + (v[:, 1] - 1.40) * 4, .4, 1), 2 / 8, 0, None, None, 0); print('tişört', len(v))
print('kol cebi', {k: np.round(a, 4).tolist() for k, a in KOLCEP.items()})
uu, qq = sik(ft[mv(V[:, 1]) < .235]); M, q = bol(qq, len(uu)); v = M @ V[uu]; w = M @ W[uu]; v = yumusat(v, q, 8, .5); y = v[:, 1]
for D_ in 'LR':
    C_ = P('foot.' + D_); s_ = (v[:, 0] > 0) == (D_ == 'L'); c_ = np.array([C_[0], 0, C_[2] + .035]); z_ = v[s_] - c_; al = np.clip((.11 - z_[:, 1]) / .03, 0, 1); kat = 1.13 + .05 * (z_[:, 1] < .03); v[s_] = np.stack([c_[0] + z_[:, 0] * (1 + (kat - 1) * al), np.where(z_[:, 1] < .026, .0, z_[:, 1] * 1.06 + .008), c_[2] + z_[:, 2] * (1 + .09 * al)], 1)
n = normal(v, q); v = v + n * (.005 + .004 * (y > .11))[:, None] * [1, 0, 1]; n = normal(v, q); ekle(v, n, uc(q), np.stack([v[:, 2] * 3, v[:, 1] * 3], 1), w, 4, np.clip(.45 + y * 4, 0, 1), 0, 0, None, None, (v[:, 1] < .022) * 1.)

# kumaş komşuluğu: sıralı 8'li halka (4 kenar + 4 çapraz) + 4 eğilme komşusu
KV = np.concatenate(kv_); KQ = np.concatenate(kq_); KS = np.concatenate(ks_); KW = np.concatenate(kw_); n = len(KV); kom = [dict() for _ in range(n)]
for f in KQ:
    for k in range(4): kom[f[k]][f[(k + 1) % 4]] = (f[(k + 2) % 4], f[k - 1])   # sonraki -> (çapraz, önceki)
HA = np.full((n, 8), -1); BE = np.full((n, 4), -1)
for i in range(n):
    k = kom[i]
    if not k: continue
    son = {v_[1] for v_ in k.values()}; bas_ = [a for a in k if a not in son]; a = bas_[0] if bas_ else next(iter(k)); h_ = []; s0 = a
    while a in k and len(h_) < 8:
        h_ += [a, k[a][0]]; a = k[a][1]
        if a == s0: break
    if a != s0 and len(h_) < 8: h_.append(a)
    HA[i, :len(h_[:8])] = h_[:8]
    b_ = []
    for a in h_[::2]:
        if a in kom[a] or True:
            q_ = list(kom[a].keys()); 
            if len(q_) == 4: b_.append(q_[(q_.index(i) + 2) % 4] if i in q_ and False else max(q_, key=lambda c: np.linalg.norm(KV[c] - KV[i])))
    BE[i, :len(b_[:4])] = b_[:4]
print('kumaş', n, 'halka kapalı', int((HA[:, 7] >= 0).sum()))

# ---- silah (kabza ekseni kaynağı: silah2.bin, Quaternius CC0) ---- +Z ileri
b = open(SIL, 'rb').read(); m = struct.unpack('<I', b[:4])[0]; HH = json.loads(b[4:4 + m]); p_ = 4 + m; aob = open(SILAO, 'rb').read(); ap = 0
def al(t, c):
    global p_
    a = np.frombuffer(b, t, c, p_); p_ += a.nbytes + (-a.nbytes & 3); return a
W2 = np.zeros
for pi_, pr_ in enumerate(HH[0]['parca']):
    if not pr_: continue
    nv, nt = pr_; Pz = al('<i2', nv * 3).reshape(-1, 3) / 20000; Nz = al('i1', nv * 3).reshape(-1, 3) / 127; Mz = al('u1', nv); Iz = al('<u2', nt * 3).reshape(-1, 3).astype(int); ao = np.frombuffer(aob, 'u1', nv, ap) / 255; ap += nv; rk = np.array([HH[0]['renk'][k][0] for k in Mz]); lum = ((rk >> 16 & 255) * .3 + (rk >> 8 & 255) * .59 + (rk & 255) * .11) / 255
    te = (abs(Pz[:, 0]) < .0062) & (Pz[:, 1] > .017) & (Pz[:, 1] < .040) & (Pz[:, 2] > -.068) & (Pz[:, 2] < -.050) if pi_ == 0 else np.zeros(nv, bool); te3 = te[Iz].all(1); tek = np.zeros(nv, bool); tek[Iz[te3].ravel()] = True; tek[Iz[~te3].ravel()] = False
    s3 = np.array([-1, 1, -1]); w = np.zeros((nv, NK + 3)); w[np.arange(nv), np.where(pi_ == 1, NK + 1, np.where(tek, NK + 2, NK))] = 1; PA.append(dict(v=Pz * s3, n=Nz * s3, t=Iz, uv=Pz[:, [2, 1]] * 2, w=w, mal=np.where(lum > .16, 5., 6.), ao=ao, k=np.zeros(nv), i=np.zeros(nv), m=None, ku=np.full(nv, -1), r=lum)); print('silah parça', pi_, nv, nt, 'tetik', int(tek.sum()), np.unique(rk).size, lum.min().round(2), lum.max().round(2))

# ---- paketle ----
nv = sum(len(q['v']) for q in PA); vb = np.zeros(nv, np.dtype([('p', '<f4', 3), ('n', 'i1', 4), ('uv', '<u2', 2), ('b', 'u1', 4), ('w', 'u1', 4), ('m', 'u1', 4), ('mor', '<u4'), ('kum', '<i4')])); mo = []; I_ = []; o = 0; grup = []
for q in PA:
    c = len(q['v']); s = slice(o, o + c); vb['p'][s] = q['v']; vb['n'][s, :3] = np.round(q['n'] * 127); vb['n'][s, 3] = np.round(q['ao'] * 127); vb['uv'][s] = np.clip(q['uv'], 0, 1) * 65535
    w = q['w']; k = np.argsort(-w, 1)[:, :4]; ww = np.take_along_axis(w, k, 1); ww /= ww.sum(1, keepdims=True); wi = np.floor(ww * 255).astype(int); wi[:, 0] += 255 - wi.sum(1); vb['b'][s] = k; vb['w'][s] = wi; vb['m'][s] = np.stack([q['mal'], np.clip(q['k'], 0, 1) * 255, np.clip(q['i'], 0, 1) * 255, np.clip(q['r'], 0, 1) * 255], 1); vb['kum'][s] = q['ku']
    if q['m'] is not None:
        ge = np.zeros(q['m'].shape[:2])
        if q['mal'][0] == 0:   # her kasın deri alanını ne kadar büzdüğü: yüzey Jacobi belirleyeni - 1
            def al_(v): t_ = q['t']; a_ = np.linalg.norm(np.cross(v[t_[:, 1]] - v[t_[:, 0]], v[t_[:, 2]] - v[t_[:, 0]]), axis=1); o_ = np.zeros(len(v)); [np.add.at(o_, t_[:, k], a_) for k in range(3)]; return o_
            a0 = al_(q['v']); ge = np.array([al_(q['v'] + m_) / np.maximum(a0, 1e-14) - 1 for m_ in q['m']])
        bu = np.linalg.norm(q['m'], axis=2) > .00012
        for i in np.nonzero(bu.any(0))[0]:
            j = np.nonzero(bu[:, i])[0]; vb['mor'][o + i] = len(mo) << 5 | len(j)
            for a in j: mo.append((*q['m'][a, i], a | (int(np.clip(ge[a, i], -1, 1) * 32767) & 0xffff) << 16))
    I_.append(q['t'] + o); grup.append((int(q['mal'][0]), len(q['t']), q.get('s', 0), q.get('tp', 0))); o += c
mb = np.zeros(max(1, len(mo)), np.dtype([('d', '<f4', 3), ('i', '<u4')])); mb['d'] = [a[:3] for a in mo]; mb['i'] = [a[3] for a in mo]
kb = np.zeros(n, np.dtype([('p', '<f4', 3), ('s', '<f4'), ('b', 'u1', 4), ('w', 'u1', 4), ('y', '<i4', 2), ('h', '<i4', 8), ('e', '<i4', 4)])); kb['p'] = KV; kb['s'] = KS; k = np.argsort(-KW, 1)[:, :4]; ww = np.take_along_axis(KW, k, 1); ww /= ww.sum(1, keepdims=True); wi = np.floor(ww * 255).astype(int); wi[:, 0] += 255 - wi.sum(1); kb['b'] = k; kb['w'] = wi; kb['h'] = HA; kb['e'] = BE
json.dump(dict(kemik=KE, bas=JH.round(5).tolist(), uc=JT.round(5).tolist(), ata=par, kas=MO + ['soluk'], goz=[[*yari[s][0].round(5).tolist(), round(float(yari[s][1]), 5)] for s in 'lr'], grup=grup, kose=nv, mor=len(mb), kumas=n, agiz=float(my), ceket=int(len(kv_[0]))), open(OUT + '/ara.json', 'w'))
open(OUT + '/ara.v', 'wb').write(vb.tobytes()); open(OUT + '/ara.i', 'wb').write(np.concatenate(I_).astype('<u4').tobytes()); open(OUT + '/ara.m', 'wb').write(mb.tobytes()); open(OUT + '/ara.k', 'wb').write(kb.tobytes()); print('köşe', nv, 'üçgen', sum(len(i) for i in I_), 'kas farkı', len(mb))
