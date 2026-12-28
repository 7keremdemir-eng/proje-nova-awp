"""Donanım üretici: ara.* -> tam.* (beden + donanım). Hepsi burada, ölçüyle biçimlenir; hazır model yok.
Her parça bir "yastık"tır: bedenin (gömlek, pantolon, baş, el) ışınla ölçülen yüzeyine oturan, kenarı yuvarlatılmış, dikiş payı ve kırışığı olan kapalı bir levha.
Yüzeyin içinden başladığı için altındaki katla arasında açıklık kalmaz. Kullanım: python ekipman.py <ara klasörü>   (insan.py'den sonra, lod.mjs'den önce)"""
import sys, json, numpy as np
import bpy   # mathutils bununla gelir
from mathutils.bvhtree import BVHTree
from mathutils import Vector
from scipy.ndimage import gaussian_filter, gaussian_filter1d as gf1, maximum_filter
from scipy.spatial import cKDTree
A = sys.argv[1]; H = json.load(open(A + '/ara.json')); DT = np.dtype([('p', '<f4', 3), ('n', 'i1', 4), ('uv', '<u2', 2), ('b', 'u1', 4), ('w', 'u1', 4), ('m', 'u1', 4), ('mor', '<u4'), ('kum', '<i4')])
vb = np.frombuffer(open(A + '/ara.v', 'rb').read(), DT).copy(); ib = np.frombuffer(open(A + '/ara.i', 'rb').read(), '<u4').reshape(-1, 3).astype(int); KE = H['kemik']; ix = {k: i for i, k in enumerate(KE)}; NK = len(KE); JH = np.array(H['bas']); JT = np.array(H['uc']); P = lambda k: JH[ix[k]]; rs = np.random.RandomState(5)
PV = vb['p'].astype(float); PN = vb['n'][:, :3] / 127.; MAL = vb['m'][:, 0]; bir = lambda a: a / (np.linalg.norm(a, axis=-1, keepdims=True) + 1e-12); yum = lambda a, b, x: (lambda t: t * t * (3 - 2 * t))(np.clip((np.asarray(x) - a) / (b - a), 0, 1))
W = np.zeros((len(vb), NK + 3), np.float32); [np.add.at(W, (np.arange(len(vb)), vb['b'][:, k]), vb['w'][:, k] / 255.) for k in range(4)]
grup = []; o = 0
for g in H['grup']: grup.append((*g, o, o + g[1])); o += g[1]
ex, ey, ez = H['goz'][0][0], H['goz'][0][1], H['goz'][0][2]; my = H['agiz']
agac = lambda v, t: BVHTree.FromPolygons([tuple(a) for a in v], [tuple(int(i) for i in f) for f in t])
def isin(b, o, d, uz=1.):   # tek ışın: çarpma uzaklığı ya da nan
    r = b.ray_cast(Vector(o), Vector(d), uz); return np.nan if r[3] is None else r[3]
def gurultu(p, s):
    q = p * s; i = np.floor(q).astype(np.int64); f = q - i; f = f * f * (3 - 2 * f); r = 0
    for a in range(8):
        o = np.array([a & 1, a >> 1 & 1, a >> 2]); h = i + o; k = (h[..., 0] * 374761393 + h[..., 1] * 668265263 + h[..., 2] * 2147483647) & 0xffffffff; k = ((k ^ (k >> 13)) * 1274126177) & 0xffffffff; r = r + ((k ^ (k >> 16)) & 0xffff) / 65535 * np.prod(np.where(o, f, 1 - f), -1)
    return r * 2 - 1

# ---- malzeme numaraları (human_realism.wgsl, mal 8) ----
CORDURA, KOLAN, CEP, POLIMER, METAL, TAKIM, DERI, ORGU, KAUCUK, KABUK, CAM, SUNGER, CIRT = range(13)
KAT_AD = ['ortak', 'kesif', 'saldiri', 'migfer', 'sihhiye', 'agir']; PARCA = {k: [] for k in KAT_AD}
simdi = 'ortak'
def ekle(v, t, uv, w, mal, d, asin=0., n=None, ince=False, el=False):
    """d: kenara uzaklık (m; dikiş ve kenar aşınması gölgelendiricide bundan), ince: yalnız yakında çizilen küçük parça."""
    v = np.asarray(v, float); t = np.asarray(t, int); t = t[(t[:, 0] != t[:, 1]) & (t[:, 1] != t[:, 2]) & (t[:, 0] != t[:, 2])]; al = np.linalg.norm(np.cross(v[t[:, 1]] - v[t[:, 0]], v[t[:, 2]] - v[t[:, 0]]), axis=1); t = t[al > 1e-10]
    if n is None:
        c = np.cross(v[t[:, 1]] - v[t[:, 0]], v[t[:, 2]] - v[t[:, 0]]); n = np.zeros_like(v); [np.add.at(n, t[:, k], c) for k in range(3)]; n = bir(n)
    f = lambda a: np.broadcast_to(np.asarray(a, float), (len(v),)).copy(); PARCA[simdi].append(dict(v=v, t=t, n=n, uv=uv, w=np.broadcast_to(w, (len(v), NK + 3)).copy(), mal=f(mal), d=f(d), asin=f(asin), ince=ince, el=el)); return PARCA[simdi][-1]

def yastik(S, w, h, t, mal, wf, rc=.010, re=.004, nu=10, nv=10, kc=4, dip=.010, warp=None, kab=None, ince=False, sis=0., cok=None):
    """S(x, y) -> (nokta, dışa birim). w x h köşesi yuvarlak levha; t kalınlık, re kenar yuvarlağı, sis ortadaki şişkinlik, kab(x, y) ek yükseklik, dip yüzeyin içine inen pay."""
    re = min(re, t * .98, min(w, h) * .3); rc = min(rc, min(w, h) * .49); dm = min(max(re * 2.2, .016), .36 * min(w, h)); fi = np.linspace(0, np.pi / 2, 5)
    pr = [(0., -dip)] + ([(0., (t - re) * a) for a in ((.05, .5, 1.) if t > .012 else (1.,))] if t - re > .0005 else [(0., 0.)]) + [(re * (1 - np.cos(a)), t - re + re * np.sin(a)) for a in fi[1:]]
    for a in (.0025, .006, .010, .016):
        if re + a < dm - .0015: pr.append((re + a, t))
    pr.append((dm, t)); K = len(pr); uz = np.cumsum([0] + [np.hypot(pr[i + 1][0] - pr[i][0], pr[i + 1][1] - pr[i][1]) for i in range(K - 1)])
    def cevre(d, r):
        a, b = w / 2 - d, h / 2 - d; r = min(r, a, b); q = []; k = np.linspace(0, np.pi / 2, kc + 1)
        q += [(a, y) for y in np.linspace(-(b - r), b - r, nv + 1)] + [(a - r + r * np.cos(f), b - r + r * np.sin(f)) for f in k[1:-1]]
        q += [(x, b) for x in np.linspace(a - r, -(a - r), nu + 1)] + [(-(a - r) - r * np.sin(f), b - r + r * np.cos(f)) for f in k[1:-1]]
        q += [(-a, y) for y in np.linspace(b - r, -(b - r), nv + 1)] + [(-(a - r) - r * np.cos(f), -(b - r) - r * np.sin(f)) for f in k[1:-1]]
        q += [(x, -b) for x in np.linspace(-(a - r), a - r, nu + 1)] + [(a - r + r * np.sin(f), -(b - r) - r * np.cos(f)) for f in k[1:-1]]; return np.array(q)
    XY = []; Z = []; UV = []; D = []; AS = []
    for i, (d, z) in enumerate(pr[:-1]): q = cevre(d, max(rc - d, .0004)); XY.append(q); Z.append(np.full(len(q), z)); D.append(np.full(len(q), d)); AS.append(np.full(len(q), 1. if 0 < d < re * .95 or (d == 0 and z > 0 and z >= t - re - 1e-6) else 0.)); q2 = cevre(d - max(uz[K - 1] - uz[i] - (dm - d), 0), rc); UV.append(q2)
    M = len(XY[0]); gx, gy = np.meshgrid(np.linspace(-(w / 2 - dm), w / 2 - dm, nu + 1), np.linspace(-(h / 2 - dm), h / 2 - dm, nv + 1), indexing='ij'); g0 = M * (K - 1); G = lambda i, j: g0 + i * (nv + 1) + j
    XY.append(np.stack([gx.ravel(), gy.ravel()], 1)); Z.append(np.full(gx.size, t)); D.append(np.minimum(w / 2 - abs(gx), h / 2 - abs(gy)).ravel()); AS.append(np.zeros(gx.size)); UV.append(XY[-1]); XY = np.concatenate(XY); Z = np.concatenate(Z); D = np.concatenate(D); UV = np.concatenate(UV)
    ic = [G(nu, j) for j in range(nv + 1)] + [G(nu, nv)] * (kc - 1) + [G(nu - i, nv) for i in range(nu + 1)] + [G(0, nv)] * (kc - 1) + [G(0, nv - j) for j in range(nv + 1)] + [G(0, 0)] * (kc - 1) + [G(i, 0) for i in range(nu + 1)] + [G(nu, 0)] * (kc - 1); T = []
    for k in range(K - 1):
        for i in range(M):
            a, b = k * M + i, k * M + (i + 1) % M; c, e = (((k + 1) * M + (i + 1) % M, (k + 1) * M + i) if k < K - 2 else (ic[(i + 1) % M], ic[i])); T += [(a, b, c), (a, c, e)]
    for i in range(nu):
        for j in range(nv): T += [(G(i, j), G(i + 1, j), G(i + 1, j + 1)), (G(i, j), G(i + 1, j + 1), G(i, j + 1))]
    x, y = XY.T; ust = np.clip(Z / t, 0, 1) if t else 0; Zs = Z + ust * sis * (1 - (2 * x / w) ** 2).clip(0) ** .7 * (1 - (2 * y / h) ** 2).clip(0) ** .7
    if kab is not None: Zs = Zs + ust * kab(x, y, D)
    X, Y = warp(x, y) if warp else (x, y); p, n = S(X, Y); v = p + n * Zs[:, None]; T = np.array(T)
    c = np.cross(v[T[:, 1]] - v[T[:, 0]], v[T[:, 2]] - v[T[:, 0]]); yon = np.sign((c * n[T[:, 0]]).sum()); T = T if yon > 0 else T[:, ::-1]
    of = rs.uniform(-.1, .1, 2); return ekle(v, T, UV * .5 + .5 + of, wf(p), mal, D, np.concatenate(AS), ince=ince)
def boru(pt, r, mal, w, ns=8, uzat=None, ince=False):
    pt = np.asarray(pt, float); m = len(pt); r = np.broadcast_to(r, (m,)); T_ = bir(np.gradient(pt, axis=0)); u = np.array([0, 1., 0]) if abs(T_[0][1]) < .8 else np.array([1., 0, 0]); V = []
    for i in range(m): a = bir(np.cross(T_[i], u)); u = bir(np.cross(a, T_[i])); f = np.linspace(0, 2 * np.pi, ns, endpoint=False); V.append(pt[i] + (np.outer(np.cos(f), a) + np.outer(np.sin(f), u)) * r[i])
    V = np.concatenate(V + [pt[:1], pt[-1:]]); T = [(i * ns + k, i * ns + (k + 1) % ns, (i + 1) * ns + (k + 1) % ns) for i in range(m - 1) for k in range(ns)] + [(i * ns + k, (i + 1) * ns + (k + 1) % ns, (i + 1) * ns + k) for i in range(m - 1) for k in range(ns)] + [(m * ns, (k + 1) % ns, k) for k in range(ns)] + [(m * ns + 1, (m - 1) * ns + k, (m - 1) * ns + (k + 1) % ns) for k in range(ns)]
    T = np.array(T); c = np.cross(V[T[:, 1]] - V[T[:, 0]], V[T[:, 2]] - V[T[:, 0]]); mr = np.concatenate([np.repeat(pt, ns, 0), pt[:1], pt[-1:]]); T = T if (c * (V[T].mean(1) - mr[T].mean(1))).sum() > 0 else T[:, ::-1]; L = np.r_[0, np.cumsum(np.linalg.norm(np.diff(pt, axis=0), axis=1))]; uv = np.concatenate([np.stack([np.repeat(L, ns), np.tile(np.arange(ns) / ns * 2 * np.pi * r.mean(), m)], 1), np.zeros((2, 2))]) * .5 + .3
    return ekle(V, T, uv, w, mal, .02, 0, ince=ince)
def cizgi(P_, m):   # yumuşak eğri (Catmull-Rom), eşit aralıklı m nokta
    P_ = np.asarray(P_, float); Q = np.concatenate([2 * P_[:1] - P_[1:2], P_, 2 * P_[-1:] - P_[-2:-1]]); r = []
    for i in range(1, len(Q) - 2):
        for t in np.linspace(0, 1, 24, endpoint=False): a, b, c, d = Q[i - 1:i + 3]; r.append(.5 * (2 * b + (c - a) * t + (2 * a - 5 * b + 4 * c - d) * t * t + (3 * b - a - 3 * c + d) * t ** 3))
    r = np.array(r + [P_[-1]]); L = np.r_[0, np.cumsum(np.linalg.norm(np.diff(r, axis=0), axis=1))]; s = np.linspace(0, L[-1], m); return np.stack([np.interp(s, L, r[:, k]) for k in range(3)], 1), L[-1]
def yol(P_, N_, m=60):   # eğri boyunca giden kayışın yüzeyi: x boyunca, y enine. Dönen: S, boy
    q, L = cizgi(P_, m); n = bir(np.stack([np.interp(np.linspace(0, 1, m), np.linspace(0, 1, len(N_)), np.asarray(N_, float)[:, k]) for k in range(3)], 1)); tt = bir(np.gradient(q, axis=0)); n = bir(n - tt * (n * tt).sum(1, keepdims=True)); s = np.linspace(-L / 2, L / 2, m)
    def S(x, y): f = lambda a: np.stack([np.interp(x, s, a[:, k]) for k in range(3)], 1); nn, t_ = bir(f(n)), bir(f(tt)); return f(q) + np.cross(nn, t_) * np.asarray(y)[:, None] + t_ * (np.maximum(abs(x) - L / 2, 0) * np.sign(x))[:, None], nn
    return S, L
def duzlem(c, n, u):   # düz yüzey: u = x yönü
    n = bir(np.asarray(n, float)); u = bir(np.asarray(u, float) - n * np.dot(u, n)); v = np.cross(n, u); return lambda x, y: (np.asarray(c) + np.outer(x, u) + np.outer(y, v), np.broadcast_to(n, (len(x), 3)).copy())
kat = lambda S, h: lambda x, y: (lambda p, n: (p + n * h, n))(*S(x, y))
kay = lambda S, x0, y0, aci=0.: (lambda c, s: lambda x, y: S(x0 + np.asarray(x) * c - np.asarray(y) * s, y0 + np.asarray(x) * s + np.asarray(y) * c))(np.cos(aci), np.sin(aci))
def tek(**k):   # sabit kemik ağırlığı
    w = np.zeros(NK + 3); [w.__setitem__(ix[a.replace('_', '.').replace('.1', '-1') if a not in ix else a], b) for a, b in k.items()]; w /= w.sum(); return lambda p: np.broadcast_to(w, (len(p), NK + 3))
def kemik(d): w = np.zeros(NK + 3); [w.__setitem__(ix[a], b) for a, b in d.items()]; w /= w.sum(); return lambda p: np.broadcast_to(w, (len(p), NK + 3))
# kumaş oynaması: gevşek sarkma, dikiş çevresinde büzülme
def kirisik(gen=.0012, buz=.0007, olc=26.):
    gen *= 1.6; buz *= 1.3
    k = rs.uniform(0, 50, 3)
    def f(x, y, d): p = np.stack([x, y, 0 * x], 1); a = gurultu(p + k, olc) + .5 * gurultu(p + k + 9, olc * 2.1); c = np.arctan2(y, x) * .08 + x * .6 - y * .6; return gen * a * yum(0, .02, d) + buz * np.sin(c * 900 + 3 * a) * np.exp(-((d - .008) / .005) ** 2)
    return f

# ---- bedenin dış yüzeyleri (ışınla) ----
kol_k = [ix[k + '.' + d] for d in 'LR' for k in ('upperarm01', 'upperarm02', 'lowerarm01', 'lowerarm02', 'wrist')]; kolW = W[:, kol_k].sum(1); kumas = MAL == 3; ceket = kumas & (vb['m'][:, 3] < 60) & (vb['kum'] >= 0); pant = kumas & (vb['m'][:, 3] > 200)
def alt(mask): t = ib[mask[ib].all(1)]; u, i = np.unique(t, return_inverse=True); return PV[u], i.reshape(-1, 3), u
gv, gt, gu = alt(kumas & (kolW < .55) | pant); B_GOV = agac(gv, gt); kv, kt, _ = alt(ceket & (kolW > .3)); B_KOL = agac(kv, kt); pv, pt_, _ = alt(pant); B_PAN = agac(pv, pt_)
TH = np.linspace(0, 2 * np.pi, 181)[:-1]; YY = np.arange(.88, 1.53, .01); ZC = lambda y: np.interp(y, [.9, 1.05, 1.2, 1.35, 1.5], [.012, .012, .010, .004, -.006]); R0 = np.full((len(YY), len(TH)), np.nan)
for i, y in enumerate(YY):
    for j, f in enumerate(TH): d = np.array([np.sin(f), 0, np.cos(f)]); r = isin(B_GOV, np.array([0, y, ZC(y)]) + d * .6, -d, .55); R0[i, j] = .6 - r if r == r else np.nan
R0[(abs(np.sin(TH))[None] * np.nan_to_num(R0, nan=0) > .205)] = np.nan   # omuz başı ve kol kökü gövde sayılmaz
for j in range(len(TH)):
    k = np.nonzero(~np.isnan(R0[:, j]))[0]; R0[:, j] = np.interp(np.arange(len(YY)), k, R0[k, j])
RG = gaussian_filter(maximum_filter(R0, (3, 5), mode=('nearest', 'wrap')), (2.4, 4.0), mode=('nearest', 'wrap')); RG = np.maximum(RG, gaussian_filter(R0, 1, mode=('nearest', 'wrap')) + .001); RG = gaussian_filter(RG, (1.2, 1.6), mode=('nearest', 'wrap'))
def egri(TA, RA, YA, zc, y0, y1):   # (yay uzunluğu a, yükseklik y) -> nokta, dışa birim. a = 0 önde orta, + kişinin solu
    m = (YA >= y0) & (YA <= y1); R_ = RA[m].mean(0); q = np.stack([R_ * np.sin(TA), R_ * np.cos(TA)], 1); L = np.r_[0, np.cumsum(np.linalg.norm(np.diff(np.r_[q, q[:1]], axis=0), axis=1))]; C = L[-1]; Tk = np.r_[TA, 2 * np.pi]; Rk = np.concatenate([RA, RA[:, :1]], 1)
    from scipy.interpolate import RectBivariateSpline; F = RectBivariateSpline(YA, np.linspace(0, 2 * np.pi, len(TA) + 1), Rk, kx=3, ky=3)
    def nok(a, y): f = np.interp(np.mod(a, C), L, Tk); r = F.ev(np.clip(y, YA[0], YA[-1]), f); return np.stack([r * np.sin(f), y, zc(y) + r * np.cos(f)], -1)
    def S(a, y): a, y = np.asarray(a, float), np.asarray(y, float); e = .004; p = nok(a, y); n = bir(np.cross(nok(a + e, y) - nok(a - e, y), nok(a, y + e) - nok(a, y - e))); return p, n
    return S, C
S_G, CG = egri(TH, RG, YY, ZC, 1.12, 1.36); S_B, CB = egri(TH, RG, YY, ZC, .96, 1.04); print('gövde çevresi', round(CG, 3), 'bel', round(CB, 3))
# gövde ağırlığı: gömleğin kendi ağırlığından yüksekliğe göre; levha bölgesinde yumuşar (levha bükülmez)
om = [ix[k] for k in ('root', 'spine05', 'spine04', 'spine03', 'spine02', 'spine01')]; gm = ceket & (kolW < .1); wy = np.stack([np.array([W[gm & (abs(PV[:, 1] - y) < .02)][:, om].mean(0) for y in YY])], 0)[0]; wy = gf1(wy, 4, axis=0, mode='nearest'); wy /= wy.sum(1, keepdims=True)
def govw(ort=1.30, kat_=.35):
    def f(p): y = ort + (p[:, 1] - ort) * kat_; w = np.zeros((len(p), NK + 3)); [w.__setitem__((slice(None), k), np.interp(y, YY, wy[:, i])) for i, k in enumerate(om)]; return w
    return f
WG = govw(); WB = kemik({'root': .72, 'spine05': .28})

# ================= ORTAK: levha taşıyıcı, bel kemeri, dizlik, eldiven =================
YL = .0065   # yeleğin gömlek üstündeki payı
Y0 = kat(S_G, YL)
def omuz_kes(alt_, ust_, h):   # levhanın üst köşeleri içeri kesik (kol ve dipçik için)
    def w(x, y): u = yum(h * .06, h * .5, y); return x * (1 - (1 - ust_ / alt_) * u), y
    return w
ON_Y, ON_H, AR_Y = 1.292, .315, 1.315
yastik(kay(Y0, 0, ON_Y), .272, ON_H, .021, CORDURA, WG, .028, .009, 26, 28, 6, .016, omuz_kes(.272, .196, ON_H), kirisik(.0011, .0006), sis=.004)
yastik(kay(Y0, CG / 2, AR_Y), .282, .335, .021, CORDURA, WG, .030, .009, 26, 28, 6, .016, omuz_kes(.282, .205, .335), kirisik(.0011, .0006), sis=.004)
KUS = CG - .23; yastik(kay(Y0, CG / 2, 1.215), KUS, .135, .0085, CORDURA, WG, .012, .0035, 90, 14, 4, .014, None, kirisik(.0016, .0008, 18.))   # yan kuşak
def kolan(S, x, y, L, w=.0254, t=.0016, wf=WG, mal=KOLAN, adim=.0381, kab=.0016, aci=0., nv=3, ince=True):   # MOLLE şeridi: 38 mm'de bir dikişle tutulur, arada kabarır
    return yastik(kay(S, x, y, aci), L, w, t, mal, wf, .0012, .0007, max(8, int(L / .0052)), nv, 2, .003, None, (lambda X, Y, d: kab * abs(np.sin(np.pi * (X + L / 2) / adim)) ** .55) if kab else None, ince)
ONS = kat(kay(Y0, 0, ON_Y), .0245); ARS = kat(kay(Y0, CG / 2, AR_Y), .0245)
for i, y in enumerate((-.118, -.080, -.042, -.004)): kolan(ONS, 0, y, .230)
for i, y in enumerate((-.120, -.082, -.044, -.006, .032, .070)): kolan(ARS, 0, y, .236 if y < .05 else .216)
for sx in (-1, 1):
    for y in (1.177, 1.215, 1.253): kolan(kat(Y0, .0088), sx * CG / 4, y, .190)
yastik(kat(ONS, -.0005), .168, .052, .0018, CIRT, WG, .004, .0008, 16, 6, 3, .003, lambda x, y: (x, y + .064), ince=True); yastik(kat(ONS, .0010), .082, .044, .0016, TAKIM, WG, .003, .0007, 10, 6, 3, .002, lambda x, y: (x, y + .064), ince=True)   # göğüste cırt alan ve takım parçası
yastik(kat(ARS, -.0005), .200, .056, .0018, CIRT, WG, .004, .0008, 16, 6, 3, .003, lambda x, y: (x, y + .118)); yastik(kat(ARS, .0026), .168, .040, .0018, TAKIM, WG, .003, .0007, 14, 6, 3, .002, lambda x, y: (x, y + .118))
# sırttaki kalın yük için sade yüzey: levhanın bel çukuru kalın parçada içe katlanma yapar; ikinci derece bir kubbe, levhanın dışından geçer
def kubbe(S, w, h):
    gx, gy = [a.ravel() for a in np.meshgrid(np.linspace(-w / 2, w / 2, 21), np.linspace(-h / 2, h / 2, 21))]; p, n = S(gx, gy); n0 = bir(n.mean(0) * [0, 1, 1]); u_ = bir((p[gx > 0].mean(0) - p[gx < 0].mean(0)) * [1, 0, 0]); v_ = np.cross(n0, u_); v_ = v_ if v_[1] > 0 else -v_; c = S(np.zeros(1), np.zeros(1))[0][0]; c = c * [0, 1, 1]
    q = p - c; hz = q @ n0; lx, ly = q @ u_, q @ v_; M_ = np.stack([np.ones_like(lx), lx ** 2, ly, ly ** 2], 1); k = np.linalg.lstsq(M_, hz, rcond=None)[0]; k[1] = np.clip(k[1], -1.2, 0); k[3] = np.clip(k[3], -.5, 0); k[0] += np.percentile(hz - M_ @ k, 70)
    def f(x, y): x, y = np.asarray(x, float), np.asarray(y, float); z = k[0] + k[1] * x ** 2 + k[2] * y + k[3] * y ** 2; p = c + np.multiply.outer(x, u_) + np.multiply.outer(y, v_) + z[..., None] * n0; n = bir(n0 - (2 * k[1] * x)[..., None] * u_ - (k[2] + 2 * k[3] * y)[..., None] * v_); return p, n
    return f
AR2 = kubbe(ARS, .24, .28)
# omuz askıları: göğüs levhasının üstünden sırt levhasına, omuz eğrisi üstünde
def askı(x0, wx):
    q = []; nn = []
    for f in np.linspace(np.radians(22), np.radians(158), 44):   # x0 düzleminde (0, 1.40, zc) çevresinde önden arkaya
        d = np.array([0, np.sin(f), np.cos(f)]); o_ = np.array([x0, 1.385, -.002]); r = [isin(B_GOV, o_ + [dx, 0, 0] + d * .4, -d, .4) for dx in (-.018, 0, .018)]; r = .4 - np.nanmin(r); q.append(o_ + d * r); nn.append(d)
    q = np.array(q); r_ = np.linalg.norm(q - [x0, 1.385, -.002], axis=1); r_ = np.maximum(gf1(r_, 3), r_) + .0065; r_ = gf1(r_, 2); nn = np.array(nn); q = np.array([x0, 1.385, -.002]) + nn * r_[:, None]; a = np.linspace(0, 1, 44)[:, None]
    on = ONS(np.array([x0 * .98]), np.array([.118]))[0][0] - np.array([0, 0, .004]); ar = ARS(np.array([-x0 * .98]), np.array([.128]))[0][0] + np.array([0, 0, .004]); k = (q[:, 1] > on[1] + .018) | (q[:, 2] < 0); k &= (q[:, 1] > ar[1] + .012) | (q[:, 2] > 0); q = np.concatenate([[on - [0, .02, 0], on], q[k], [ar, ar - [0, .02, 0]]]); nn = np.concatenate([[[0, .15, 1], [0, .3, 1]], nn[k], [[0, .3, -1], [0, .15, -1]]]); return yol(q, nn, 90)
ust_i = np.nonzero(ceket & (PV[:, 1] > 1.38) & (abs(PV[:, 0]) < .16))[0]; ust_a = cKDTree(PV[ust_i])
def askw(p):   # askı, altındaki gömleğin kendi ağırlığıyla taşınır: kol kalkınca omuzdan ayrılmaz. Uçları levhaya bağlı
    p = np.array(p); p[:, 0] = np.sign(p[:, 0]) * .097; u_, i = ust_a.query(p, 240); g = np.exp(-(u_ / .040) ** 2) + 1e-9   # genişlik boyunca aynı ağırlık: kenar dalgalanmaz
    w = (W[ust_i][i] * g[..., None]).sum(1) / g.sum(1)[:, None]; k = yum(1.44, 1.515, p[:, 1])[:, None]; return WG(p) * (1 - k) + w * k
for sx in (-1, 1):
    Sa, La = askı(sx * .097, .052); yastik(Sa, La, .056, .0075, CORDURA, askw, .006, .003, 60, 6, 3, .008, None, kirisik(.0010, .0006, 30.)); yastik(kat(Sa, .0078), La * .80, .026, .0018, KOLAN, askw, .002, .0008, 50, 3, 2, .003, ince=True)
    yastik(kay(kat(Sa, .0085), -La * .33, 0), .030, .040, .0052, POLIMER, askw, .005, .0020, 6, 8, 3, .004, ince=True)   # hızlı bırakma tokası
# bel kemeri
BY = 1.000; Yb = kat(S_B, .0045); yastik(kay(Yb, CB / 2, BY), CB * .985, .046, .0060, CORDURA, WB, .004, .0022, 120, 6, 3, .012, None, kirisik(.0007, .0003)); kolan(kat(Yb, .0060), CB / 2, BY, CB * .97, .0254, .0018, WB, ince=False)
yastik(kay(kat(Yb, .006), 0, BY), .060, .044, .0085, METAL, WB, .008, .0030, 10, 8, 4, .006); yastik(kay(kat(Yb, .0145), 0, BY), .022, .030, .0030, METAL, WB, .004, .0012, 6, 6, 3, .003, ince=True)
# cep: gövde + kapak + kayış + toka
def cep(S, x, y, w, h, t, wf, kapak=.38, mal=CEP, rc=.010, re=.007, toka=True, aci=0., nu=14, nv=18):
    s = kay(S, x, y, aci); yastik(s, w, h, t, mal, wf, rc, re, nu, nv, 4, .006, None, kirisik(.0014, .0007, 34.), sis=t * .13)
    if kapak:
        k = h * kapak; s2 = kat(kay(s, 0, h / 2 - k / 2 + .003), t * 1.0); yastik(s2, w * 1.035, k, .0040, mal, wf, .009, .0020, nu, 8, 4, t * .55, None, kirisik(.0009, .0008, 40.), sis=t * .13)
        if toka: yastik(kat(kay(s, 0, h * .06), t * 1.10), .0254, h * .84, .0022, KOLAN, wf, .002, .0009, 3, 16, 2, .006, ince=True); yastik(kat(kay(s, 0, h / 2 - k - .004), t * 1.13 + .001), .031, .024, .0058, POLIMER, wf, .004, .0022, 6, 5, 3, .005, ince=True)
def sarjor(S, x, y, w, h, t, wf, yuk=.045):   # açık ağızlı şarjör cebi: içinden şarjör başı çıkar, üstünde lastik ip ve çekme dili
    s = kay(S, x, y); yastik(kay(kat(s, .003), 0, yuk * .75), w * .80, h * .9, t * .72, POLIMER, wf, .006, .0035, 8, 14, 3, .002, None, lambda X, Y, d: -.0010 * (abs((Y * 1000) % 9 - 4.5) < 1.3) * (d > .004)); yastik(s, w, h, t, CEP, wf, .008, .006, 14, 18, 4, .006, None, kirisik(.0012, .0008, 40.), sis=t * .10)
    kolan(kat(s, t * 1.06), 0, -h * .18, w * .92, .0200, .0014, wf, adim=w * .92 / 2); yastik(kat(kay(s, 0, h / 2 - .006), t * 1.02), w * 1.0, .011, .0022, KOLAN, wf, .002, .001, 12, 2, 2, .008, ince=True)
    q = [s(np.array([a]), np.array([b]))[0][0] + s(np.array([a]), np.array([b]))[1][0] * c for a, b, c in ((-w * .30, h * .30, t * 1.07), (-w * .22, h * .5 + yuk * .55, t * .90), (0, h * .5 + yuk * .74 + .004, t * .55), (w * .22, h * .5 + yuk * .55, t * .90), (w * .30, h * .30, t * 1.07))]; boru(cizgi(q, 18)[0], .0018, KAUCUK, wf(np.array(q[:1]))[0], 6, ince=True)
def telsiz(S, x, y, wf):
    s = kay(S, x, y); yastik(kay(kat(s, .003), 0, .030), .054, .118, .030, POLIMER, wf, .006, .0035, 8, 14, 3, .002); cep(S, x, y - .012, .066, .105, .034, wf, 0); q, n = s(np.array([.014, .014, .014, .014]), np.array([.085, .13, .19, .25])); boru(q + n * .018 + np.outer([0, 0, .006, .020], n[0]), [.0052, .0046, .0036, .0030], KAUCUK, wf(q[:1])[0], 8); q, n = s(np.array([-.014, -.014]), np.array([.086, .102])); boru(q + n * .018, .0065, POLIMER, wf(q[:1])[0], 10, ince=True)
# dizlik: pantolonun ön yüzü; bacağın kendi ekseninde ışın
def uzuv(B, A_, B_, ref, t0, t1, nt=26, nf=48, sig=(1.5, 1.5), pay=.004):   # silindirik yüzey: a yay uzunluğu (0 = ref yönü), y eksen boyunca (A_'dan)
    ax = B_ - A_; Lx = np.linalg.norm(ax); ax = ax / Lx; e1 = bir(ref - ax * (ref @ ax)); e2 = np.cross(ax, e1); tt = np.linspace(t0, t1, nt); ff = np.linspace(0, 2 * np.pi, nf + 1)[:-1]; R = np.full((nt, nf), np.nan)
    for i, t in enumerate(tt):
        for j, f in enumerate(ff): d = e1 * np.cos(f) + e2 * np.sin(f); r = isin(B, A_ + ax * t + d * .20, -d, .2); R[i, j] = .2 - r if r == r else np.nan
    R = np.where(np.isnan(R), np.nanmedian(R), R); R = gaussian_filter(maximum_filter(R, (3, 3), mode=('nearest', 'wrap')), sig, mode=('nearest', 'wrap')) + pay; C = 2 * np.pi * R.mean()
    from scipy.interpolate import RectBivariateSpline; F = RectBivariateSpline(tt, np.linspace(0, 2 * np.pi, nf + 1), np.concatenate([R, R[:, :1]], 1), kx=3, ky=3); rm = R.mean()
    def nok(a, y): f = np.mod(a / rm, 2 * np.pi); r = F.ev(np.clip(y, t0, t1), f); return A_ + np.multiply.outer(y, ax) + (e1 * np.cos(f)[..., None] + e2 * np.sin(f)[..., None]) * r[..., None]
    def S(a, y): a, y = np.asarray(a, float), np.asarray(y, float); e = .004; p = nok(a, y); n = bir(np.cross(nok(a, y + e) - nok(a, y - e), nok(a + e, y) - nok(a - e, y))); dis = p - (A_ + np.multiply.outer(y, ax)); s = np.sign((n * dis).sum(1, keepdims=True)); return p, n * s
    return S, C
for D in 'LR':
    kn = P('lowerleg01.' + D); Sd, Cd = uzuv(B_PAN, kn - bir(P('foot.' + D) - kn) * .14, P('foot.' + D), np.array([.10 if D == 'L' else -.10, 0, 1.]), .02, .28, 30, 48); k0 = .140
    WD = lambda p, D=D, kn=kn: (lambda u, w: (w.__setitem__((slice(None), ix['upperleg02.' + D]), u), w.__setitem__((slice(None), ix['lowerleg01.' + D]), 1 - u), w)[2])(.62 * yum(-.02, .09, p[:, 1] - kn[1]) + .05, np.zeros((len(p), NK + 3)))
    yastik(kay(Sd, 0, k0 + .004), .142, .178, .0115, CORDURA, WD, .050, .005, 18, 22, 6, .008, None, kirisik(.0008, .0007, 34.)); yastik(kay(kat(Sd, .010), 0, k0 + .002), .108, .128, .0125, KAUCUK, WD, .044, .007, 18, 20, 6, .006, None, lambda x, y, d: .0028 * np.exp(-((abs(y) - .026) / .009) ** 2) * yum(.004, .02, d) - .0022 * np.exp(-(abs(x) - .030) ** 2 / .004 ** 2) * yum(.004, .02, d), sis=.004)
    for y in (k0 - .062, k0 + .070): yastik(kay(Sd, Cd / 2, y), Cd - .118, .030, .0024, KOLAN, WD, .002, .0009, 50, 4, 2, .006)

# ---- eldiven: elin kendi derisinden; tırnak ve ince kırışık düzleşir, avuç deri, sırt örgü ----
gE = [g for g in grup if g[0] == 0 and g[2] == 3][0]; te = ib[gE[4]:gE[5]]; ue, inv = np.unique(te, return_inverse=True); te = inv.reshape(-1, 3); ve = PV[ue].copy(); ne = PN[ue].copy()
an = np.round(ve * 2e6).astype(np.int64); _, il, ge = np.unique(an, axis=0, return_index=True, return_inverse=True); ge = ge.ravel(); tb = ge[te]; tb = tb[(tb[:, 0] != tb[:, 1]) & (tb[:, 1] != tb[:, 2]) & (tb[:, 0] != tb[:, 2])]; vk = ve[il]   # doku dikişinde ikiye ayrılmış köşeler bir arada yumuşatılır
import scipy.sparse as sp
kE = np.unique(np.sort(np.concatenate([tb[:, [0, 1]], tb[:, [1, 2]], tb[:, [2, 0]]]), 1), axis=0); Ae = sp.csr_matrix((np.ones(2 * len(kE)), (np.r_[kE[:, 0], kE[:, 1]], np.r_[kE[:, 1], kE[:, 0]])), (len(vk), len(vk))); Ae = sp.diags(1 / np.asarray(Ae.sum(1)).ravel()) @ Ae
def tnorm(v, t): c = np.cross(v[t[:, 1]] - v[t[:, 0]], v[t[:, 2]] - v[t[:, 0]]); n = np.zeros_like(v); [np.add.at(n, t[:, k], c) for k in range(3)]; return bir(n)
vs = vk.copy()
for _ in range(9): vs = vs + (Ae @ vs - vs) * .55; vs = vs + (Ae @ vs - vs) * -.50   # Taubin: hacim küçülmeden düzleşir
nk = tnorm(vs, tb); icde = ((vk - vs) * nk).sum(1).clip(0); icde = Ae @ np.maximum(icde, Ae @ icde); srt = np.zeros(len(vs)); dk = np.full(len(vs), .02)
for D in 'LR':
    s = (vs[:, 0] > 0) == (D == 'L'); bil = P('wrist.' + D); M = [P(f'finger{i}-1.{D}') for i in range(1, 6)]; av = bir(np.cross(M[1] - bil, M[4] - bil)); av = av if av[1] > 0 else -av; srt[s] = nk[s] @ av
    for i in range(1, 6):   # parmak yanı dikişi: sırt ile avucun birleştiği çizgi
        for j in (1, 2, 3): pass
dk = .0004 + abs(srt - .12) * .006; kal = .0012 + .0010 * yum(-.2, -.7, srt); gurlt = gurultu(vs, 140.) * .00035 + gurultu(vs + 5, 55.) * .0006 * yum(-.3, .6, srt); vg = vs + nk * (icde + kal + gurlt)[:, None]
vg = vg + (Ae @ vg - vg) * .4; ng = tnorm(vg, tb); mg = np.where(srt[ge] > .12, ORGU, DERI); we = W[ue]; q_ = vg[ge]; uvg = np.stack([(q_ @ np.array([.7, .5, .5])) * .5 + .3, (q_ @ np.array([-.5, .1, .85])) * .5 + .5], 1); ekle(q_, te, uvg, we, mg, dk[ge], n=ng[ge], el=True); B_EL = agac(vg, tb)
for D in 'LR':   # boğum koruması ve bilek kayışı
    bil = P('wrist.' + D); M = [P(f'finger{i}-1.{D}') for i in range(1, 6)]; av = bir(np.cross(M[1] - bil, M[4] - bil)); av = av if av[1] > 0 else -av; f_ = bir(M[2] - bil); yn = bir((M[4] - M[1]) - f_ * ((M[4] - M[1]) @ f_)); av = bir(np.cross(f_, yn)); av = av if av[1] > 0 else -av; mc = (M[1] + M[2] + M[3] + M[4]) / 4
    gx = np.linspace(-.046, .046, 24); gy = np.linspace(-.034, .030, 18); Z = np.array([[isin(B_EL, mc + yn * x + f_ * (y - .10 * x * 0) + av * .06, -av, .09) for y in gy] for x in gx]); Z = np.where(np.isnan(Z), np.nanmax(Z), Z); Z = gaussian_filter(.06 - Z, 1.6)
    from scipy.interpolate import RectBivariateSpline; Fz = RectBivariateSpline(gx, gy, Z)
    def Sk(x, y, mc=mc, yn=yn, f_=f_, av=av, Fz=Fz): z = Fz.ev(x, y); p = mc + np.outer(x, yn) + np.outer(y, f_) + np.outer(z, av); n = bir(av - np.outer(Fz.ev(x, y, dx=1), yn) - np.outer(Fz.ev(x, y, dy=1), f_)); return p, n
    eg = lambda x, y: (x, y - .006 - 5.0 * np.asarray(x) ** 2 - .10 * np.asarray(x)); bm = kemik({'metacarpal2.' + D: .5, 'metacarpal3.' + D: .5}); mk = [(m - mc) @ yn for m in M[1:]]
    yastik(Sk, .074, .023, .0042, KAUCUK, bm, .009, .0026, 34, 10, 4, .004, eg, lambda x, y, d: .0024 * sum(np.exp(-((x - m) / .0062) ** 2) for m in mk) * yum(0, .007, d) - .0006, ince=False); el_ = PARCA[simdi][-1]; el_['el'] = True

# ---- eldiven konçu: gömlek kolunun ağzını dıştan sarar. Kol ağzı geniş olduğu için konç olmazsa bilek bükülünce kolun içi görünür ----
kolk = np.nonzero(kumas & (kolW > .6))[0]
def konc(D):
    C_ = P('wrist.' + D); ax = bir(C_ - P('lowerarm01.' + D)); e1 = bir(np.array([0, 1., 0]) - ax * ax[1]); e2 = np.cross(ax, e1); nf = 44; ff = np.linspace(0, 2 * np.pi, nf + 1)
    # kesit: (eksen boyunca yer, yarıçap, elin yüzeyine uyma payı). + el yönü. İki uç içe kıvrılır: kalınlık görünür, açıklık kalmaz
    pr = [(.004, .0215, 1.), (.016, .0245, 1.), (.0215, .0262, 1.), (.0230, .0272, 1.), (.0215, .0284, 1.), (.016, .0290, 1.), (.010, .0300, .9), (.003, .0318, .6), (-.004, .0338, .3), (-.010, .0350, 0.), (-.016, .0360, 0.), (-.022, .0372, 0.), (-.028, .0384, 0.), (-.034, .0396, 0.), (-.040, .0408, 0.), (-.0445, .0416, 0.), (-.0470, .0410, 0.), (-.0475, .0396, 0.), (-.0455, .0380, 0.), (-.036, .0350, 0.)]
    n_ = len(pr); R = np.zeros((n_, nf + 1))
    for i, (t, r, uy) in enumerate(pr):
        for j, f in enumerate(ff[:-1]):
            d = e1 * np.cos(f) + e2 * np.sin(f); g = isin(B_EL, C_ + ax * max(t, -.012) + d * .10, -d, .1); g = .1 - g if g == g else r; R[i, j] = r + uy * max(g + .0030 - .0008 * (i < 3) * 3 - r, 0.) if i > 2 else min(r, g + .0004)
        R[i, :-1] = gaussian_filter1d_(R[i, :-1])
    R[:, -1] = R[:, 0]; T_ = np.array([a[0] for a in pr])[:, None]; dis_ = (np.arange(n_) >= 3) & (np.arange(n_) <= 16)
    buz = np.cos(ff * 13 + 3 * np.sin(ff * 2)) * .0007 + np.cos(ff * 7 + 1.3) * .0006; R = R + dis_[:, None] * (buz[None] * (yum(.012, -.004, T_) * yum(-.046, -.030, T_) + .25) )
    v = C_ + T_[..., None] * ax + R[..., None] * (np.cos(ff)[None, :, None] * e1 + np.sin(ff)[None, :, None] * e2); v = v.reshape(-1, 3); m = nf + 1; I = lambda i, j: i * m + j
    t = np.array([q for i in range(n_ - 1) for j in range(nf) for q in ((I(i, j), I(i, j + 1), I(i + 1, j + 1)), (I(i, j), I(i + 1, j + 1), I(i + 1, j)))]); c = np.cross(v[t[:, 1]] - v[t[:, 0]], v[t[:, 2]] - v[t[:, 0]]); o_ = v[t[:, 0]] - C_; o_ -= np.outer(o_ @ ax, ax); dd = t[:, 0] // m; dd = (dd >= 5) & (dd < 14); t = t if ((c * o_).sum(1)[dd]).sum() > 0 else t[:, ::-1]
    n = np.zeros_like(v); c = np.cross(v[t[:, 1]] - v[t[:, 0]], v[t[:, 2]] - v[t[:, 0]]); [np.add.at(n, t[:, k], c) for k in range(3)]; n = n.reshape(n_, m, 3); n[:, 0] += n[:, -1]; n[:, -1] = n[:, 0]; n = bir(n.reshape(-1, 3))
    # ağırlık: el ucunda eldivenin, kol ucunda gömleğin kendi ağırlığı; ikisiyle birlikte bükülür
    tt = (v - C_) @ ax; s_ = kolk[(PV[kolk, 0] > 0) == (D == 'L')]; tk_ = (PV[s_] - C_) @ ax; hal = lambda W_, t_, x: np.stack([W_[abs(t_ - a) < .010].mean(0) for a in x]); xs = np.linspace(-.050, -.004, 12); wk = hal(W[s_], tk_, xs); wk = np.stack([np.interp(tt, xs, wk[:, j]) for j in range(NK + 3)], 1); q_ = cKDTree(vg[(vg[:, 0] > 0) == (D == 'L')]); wl = W[ue][il][(vg[:, 0] > 0) == (D == 'L')]; we_ = wl[q_.query(v, 6)[1]].mean(1); k = yum(-.014, .014, tt)[:, None]; w = wk * (1 - k) + we_ * k
    s0 = np.cumsum(np.r_[0, np.linalg.norm(np.diff(np.array([a[:2] for a in pr]), axis=0), axis=1)]); uv = np.stack([np.tile(ff * .034, n_) * .5 + .3, np.repeat(s0, m) * .5 + .4], 1); ek_ = np.minimum(abs(tt - .023), abs(tt + .0475)); ekle(v, t, uv, w, ORGU, ek_ + .002, n=n, el=True)
    BT = agac(v, t); Sb_, Cb_ = uzuv(BT, C_ - ax * .10, C_, e1, .062, .104, 14, 40, (.8, 1.), .0004); wf = lambda p: w[cKDTree(v).query(p, 4)[1]].mean(1)
    a0 = Cb_ * (.25 if D == 'L' else .75); yastik(kay(Sb_, a0 + Cb_ / 2, .086), Cb_ - .012, .0235, .0020, KOLAN, wf, .002, .0009, 60, 4, 2, .003); PARCA[simdi][-1]['el'] = True   # bilek kayışı ve cırtlı ucu
    yastik(kay(kat(Sb_, .0018), a0, .086), .044, .0265, .0026, CIRT, wf, .006, .0011, 14, 6, 4, .003); PARCA[simdi][-1]['el'] = True
gaussian_filter1d_ = lambda a: gf1(a, 1.2, mode='wrap')
for D in 'LR': konc(D)
KONC = {}
for D in 'LR': s_ = kolk[(PV[kolk, 0] > 0) == (D == 'L')]; C_ = P('wrist.' + D); KONC[D] = (s_, (PV[s_] - C_) @ bir(C_ - P('lowerarm01.' + D)))

# ================= BAŞ =================
db = (MAL == 0) & (PV[:, 1] > 1.52); bq, bt, _ = alt(db); B_BAS = agac(bq, bt); dol = (MAL == 2) & (abs(vb['m'][:, 3] / 255. - .5) < .1); hq, ht, _ = alt(dol); B_SAC = agac(hq, ht)
u_ = bq[bq[:, 1] > ey - .05]; kl = (abs(u_[:, 0]) > .066) & (abs(u_[:, 1] - ey + .008) < .036) & (u_[:, 2] < ez - .055); kx = np.sort(abs(u_[kl, 0]))[-20:].mean(); kc_ = np.array([kx, u_[kl][:, 1].mean(), u_[kl][:, 2].mean()]); bx = abs(u_[~kl & (abs(u_[:, 1] - ey - .03) < .03), 0]).max(); on, arka, tepe = u_[u_[:, 1] > ey + .03, 2].max(), u_[:, 2].min(), bq[:, 1].max(); print('baş: yarı en', bx.round(4), 'ön', on.round(4), 'arka', arka.round(4), 'tepe', tepe.round(4), 'kulak', kc_.round(4), 'göz', round(ey, 4))
WH = kemik({'head': 1.}); MC = np.array([0, ey + .030, (on + arka) / 2 + .001]); MA = np.array([bx + .0225, tepe - MC[1] + .0245, (on - arka) / 2 + .0235])
def kabuk(az, el, ek=0.):   # miğfer yüzeyi: hafif köşeli elipsoid; az 0 = ön, + sol; el 90° = tepe
    d = np.stack([np.sin(az) * np.cos(el), np.sin(el), np.cos(az) * np.cos(el)], -1); e = 2.25; r = 1 / ((abs(d) / MA) ** e).sum(-1) ** (1 / e); p = MC + d * r[..., None]; g = np.sign(d) * (abs(p - MC) / MA) ** (e - 1) / MA; n = bir(g); return p + n * ek, n
def S_M(az0, el0, ek=0.): R_ = np.linalg.norm(kabuk(np.array([az0]), np.array([el0]))[0][0] - MC); return lambda x, y: kabuk(az0 + np.asarray(x) / (R_ * np.cos(el0)), el0 + np.asarray(y) / R_, ek)
# baş boşluğu: kabuğun içi deriye ve saça değmez
bz = np.concatenate([bq[(bq[:, 1] > ey + .05)], hq[hq[:, 1] > ey + .05]]); dd = bz - MC; k_ = ((abs(dd) / (MA - .0085)) ** 2.25).sum(1); print('miğfer iç payı (1 altı: değmiyor)', k_.max().round(3))
def migfer(kenar, ad):
    NA, NT = 112, 34; az = np.linspace(-np.pi, np.pi, NA + 1)[:-1]; yk = kenar(abs(az)); yk = gf1(yk, 1.6, mode='wrap'); el = np.zeros(NA)
    for i in range(NA): e_ = np.linspace(-.9, 1.2, 400); p, _ = kabuk(np.full(400, az[i]), e_); el[i] = np.interp(yk[i], p[:, 1], e_)
    V = []; D = []; UV = []; AS = []; s = np.linspace(0, 1, NT) ** .85
    for a in s[1:]: e_ = np.pi / 2 + (el - np.pi / 2) * a; p, n = kabuk(az, e_); u = p - MC; dkk = (1 - a) * .16; V.append(p - n * .0022 * np.exp(-((dkk - 0) / .003) ** 2)[..., None] * 0 if np.ndim(dkk) else p); D.append(np.full(NA, dkk)); UV.append(np.stack([az * .10, e_ * .13], 1)); AS.append(np.full(NA, 0.))
    for d_, ek in ((.0012, -.0010), (.0026, -.0040), (.0012, -.0075), (0, -.0085)): p, n = kabuk(az, el, 0); alt_ = np.array([0, -1., 0]); V.append(p + n * ek + alt_ * d_); D.append(np.full(NA, 0.)); UV.append(np.stack([az * .10, el * .13 - .004], 1)); AS.append(np.ones(NA) * (ek > -.005))
    for a in (.93, .82, .66): e_ = np.pi / 2 + (el - np.pi / 2) * a; V.append(kabuk(az, e_, -.0085)[0]); D.append(np.full(NA, .02)); UV.append(np.stack([az * .10, e_ * .13], 1)); AS.append(np.zeros(NA))
    K = len(V); V = np.concatenate(V + [kabuk(np.array([0.]), np.array([np.pi / 2]))[0]]); D = np.r_[np.concatenate(D), .16]; UV = np.concatenate(UV + [np.zeros((1, 2))]) + .5; AS = np.r_[np.concatenate(AS), 0]; T = [(len(V) - 1, i, (i + 1) % NA) for i in range(NA)] + [t for k in range(K - 1) for i in range(NA) for t in ((k * NA + i, (k + 1) * NA + i, (k + 1) * NA + (i + 1) % NA), (k * NA + i, (k + 1) * NA + (i + 1) % NA, k * NA + (i + 1) % NA))]
    T = np.array(T); c = np.cross(V[T[:NA, 1]] - V[T[:NA, 0]], V[T[:NA, 2]] - V[T[:NA, 0]]); T = T if c[:, 1].sum() > 0 else T[:, ::-1]; ekle(V, T, UV, WH(V), KABUK, D, AS)
    kn = kabuk(az, el, -.0042)[0] + [0, -.0012, 0]; boru(np.concatenate([kn, kn[:1]]), .0036, KAUCUK, WH(kn[:1])[0], 8); return az, el
def kayis(ust, ust2, cene):   # çene kayışı: yanakta deriye yaslanır
    m = np.array([0, my - .010, ez - .062])
    def deri(p, ek): d = bir(np.asarray(p) - m); r = isin(B_BAS, m + d * .25, -d, .25); return m + d * (.25 - r + ek), d
    for sx in (-1, 1):
        for yol_ in (ust, ust2):
            q = []; nn = []
            for a in yol_: p, d = deri([sx * a[0], a[1], a[2]], a[3] if len(a) > 3 else .0022); q.append(p); nn.append(d)
            S, L = yol(q, nn, 50); yastik(S, L, .0165, .0017, KOLAN, WH, .0015, .0007, 34, 4, 2, .0015)
        p, d = deri([sx * ust[-2][0], ust[-2][1] , ust[-2][2]], .0030); yastik(duzlem(p, d, [0, 1, .25]), .026, .021, .0042, POLIMER, WH, .004, .0018, 6, 5, 3, .003, ince=True)
    q = []; nn = []
    for f in np.linspace(-1, 1, 9): p, d = deri([f * ust[-1][0], cene[0] + (ust[-1][1] - cene[0]) * abs(f) ** 1.6, cene[1] + (ust[-1][2] - cene[1]) * abs(f) ** 1.8], .0024); q.append(p); nn.append(d)
    S, L = yol(q, nn, 60); yastik(S, L, .0185, .0019, KOLAN, WH, .0015, .0007, 30, 4, 2, .0015); yastik(S, .050, .026, .0036, KAUCUK, WH, .009, .0016, 14, 6, 4, .002)
def kulaklik(mik=True, kol=True):
    for sx in (-1, 1):
        c = kc_ * [sx, 1, 1]; n = bir(np.array([sx, .05, .10])); taban = np.array([sx * (bx + .001), c[1] + .002, c[2] + .002]); S = duzlem(taban, n, [0, 0, 1.]); t0 = kx - bx + .004
        yastik(S, .060, .082, t0, SUNGER, WH, .029, .0065, 10, 14, 8, .006); yastik(kat(S, t0 * .92), .057, .080, .0165, POLIMER, WH, .027, .0065, 12, 16, 8, .002, None, lambda x, y, d: -.0016 * np.exp(-((d - .0125) / .0012) ** 2) + .0012 * yum(.013, .016, d)); yastik(kat(S, t0 * .92 + .0165), .026, .040, .0028, KAUCUK, WH, .010, .0012, 6, 8, 4, .002, ince=True)
        boru(cizgi([S(np.array([-.014]), np.array([-.036]))[0][0] + n * (t0 + .006), [sx * .083, my + .012, c[2] - .012], [sx * .070, 1.53, c[2] - .040], [sx * .062, 1.485, -.075]], 22)[0], .0021, KAUCUK, WH(taban[None])[0], 6, ince=True)
        if kol: S2, L2 = yol([S(np.array([.004]), np.array([.036]))[0][0] + n * (t0 + .010), kabuk(np.array([sx * 1.62]), np.array([.17]), .006)[0][0], kabuk(np.array([sx * 1.60]), np.array([.36]), .005)[0][0]], [n, n, n], 20); yastik(S2, L2, .014, .0042, POLIMER, WH, .003, .0015, 14, 4, 3, .002)
    if mik:
        c = kc_; q = cizgi([[kx + .012, c[1] - .024, c[2] + .022], [kx + .006, my + .012, c[2] + .050], [.062, my - .008, ez - .010], [.034, my - .010, ez + .0245]], 26)[0]; boru(q, .0019, KAUCUK, WH(q[:1])[0], 7); e = bir(q[-1] - q[-2]); s_ = np.linspace(-1, 1, 11); boru(q[-1] + np.outer(s_ * .010, e), .0062 * np.sqrt(np.maximum(1 - s_ ** 2, .02)), SUNGER, WH(q[:1])[0], 12)

simdi = 'migfer'   # yüksek kesim miğfer (saldırı ve sıhhiye)
kes_y = lambda f: np.interp(f, np.radians([0, 38, 58, 80, 104, 124, 145, 180]), [ey + .0455, ey + .0440, ey + .0390, ey + .0420, ey + .0400, ey + .000, ey - .038, ey - .042])
migfer(kes_y, 'yüksek'); yastik(S_M(0, .52, -.0005), .050, .044, .0052, METAL, WH, .008, .0020, 10, 8, 4, .003, lambda x, y: (x * (1 - .25 * yum(0, .022, -np.asarray(y))), y)); yastik(S_M(0, .52, .0045), .022, .026, .0030, POLIMER, WH, .003, .0012, 5, 5, 3, .002, ince=True)
for sx in (-1, 1):
    yastik(S_M(sx * 1.56, .33, -.0005), .150, .019, .0062, POLIMER, WH, .005, .0024, 30, 6, 3, .003, lambda x, y, sx=sx: (x, y + .9 * np.asarray(x) ** 2 * 2.2), lambda x, y, d: .0016 * (abs(((x * 1000) % 16) - 8) < 5) * (d > .003)); yastik(S_M(sx * 1.35, .86, .0), .085, .055, .0014, CIRT, WH, .006, .0006, 14, 8, 3, .002)
    for a, e in ((sx * .62, .34), (sx * 2.35, .10)): yastik(S_M(a, e, 0), .010, .010, .0016, METAL, WH, .005, .0007, 4, 4, 4, .001, ince=True)
yastik(S_M(np.pi, .72, 0), .085, .050, .0014, CIRT, WH, .006, .0006, 14, 8, 3, .002); yastik(S_M(np.pi, .72, .0012), .060, .034, .0014, TAKIM, WH, .004, .0006, 10, 6, 3, .001); yastik(S_M(np.pi, -.12, -.001), .048, .034, .013, POLIMER, WH, .010, .004, 10, 8, 4, .004)   # arka ayar kutusu
yastik(S_M(0, 1.12, 0), .062, .060, .0014, CIRT, WH, .008, .0006, 10, 10, 3, .002); boru(kabuk(np.linspace(-np.pi, np.pi, 61), np.full(61, .60) - .16 * np.cos(np.linspace(-np.pi, np.pi, 61)) ** 2, .0008)[0], .0011, KAUCUK, WH(MC[None])[0], 5, ince=True)
kayis([(.072, ey + .034, ez - .040, .006), (.072, ey + .004, ez - .056, .0022), (.066, my + .004, ez - .062), (.052, my - .036, ez - .050), (.034, my - .056, ez - .030)], [(.068, ey - .030, ez - .150, .004), (.066, my + .012, ez - .118), (.060, my - .020, ez - .078), (.052, my - .036, ez - .050)], (my - .0665, ez - .006)); kulaklik()

simdi = 'agir'   # alçak kesim miğfer, koruyucu gözlük, boyun ve omuz korumaları, iri cepler
migfer(lambda f: np.interp(f, np.radians([0, 40, 62, 84, 110, 135, 180]), [ey + .0420, ey + .0400, ey + .020, ey - .030, ey - .036, ey - .046, ey - .050]), 'alçak')
kayis([(.074, ey - .020, ez - .066, .004), (.068, my + .004, ez - .066), (.052, my - .036, ez - .050), (.034, my - .056, ez - .030)], [(.068, ey - .036, ez - .140, .004), (.064, my - .004, ez - .100), (.052, my - .036, ez - .050)], (my - .0665, ez - .006))
yastik(S_M(np.pi, .72, 0), .085, .050, .0014, CIRT, WH, .006, .0006, 14, 8, 3, .002); yastik(S_M(np.pi, .72, .0012), .060, .034, .0014, TAKIM, WH, .004, .0006, 10, 6, 3, .001)
gS = S_M(0, .47, 0); gw = lambda x, y: (x, np.asarray(y) - 1.2 * np.asarray(x) ** 2 * .3 - .008 * np.exp(-(np.asarray(x) / .014) ** 2) * yum(0, .02, -np.asarray(y))); yastik(gS, .172, .076, .020, KAUCUK, WH, .030, .006, 34, 12, 7, .004, gw); yastik(kat(gS, .0195), .154, .058, .0030, CAM, WH, .024, .0024, 34, 12, 7, .003, gw, sis=.004)
g2 = np.linspace(.50, 2 * np.pi - .50, 90); bq2, bn2 = kabuk(g2, .47 - .30 * yum(.6, 2.6, np.minimum(g2, 2 * np.pi - g2)), .0004); Sg, Lg = yol(bq2, bn2, 120); yastik(Sg, Lg, .034, .0022, KOLAN, WH, .002, .0008, 90, 4, 2, .003)
sY, cY = egri(TH, RG, YY, ZC, 1.47, 1.50)
# kalça önü ve omuz koruması
yastik(kay(kat(S_B, .012), 0, .930), .180, .150, .0125, CORDURA, WB, .030, .006, 16, 14, 6, .008, lambda x, y: (x * (1 - .28 * yum(0, .075, -np.asarray(y))), y), kirisik(.0012, .0008))
for D in 'LR':
    A_, B_ = P('upperarm01.' + D), P('lowerarm01.' + D); Sk2, Ck = uzuv(B_KOL, A_, B_, np.array([.75 if D == 'L' else -.75, .66, .05]), .0, .24, 22, 40, (2, 2), .005); ow = kemik({'upperarm01.' + D: .75, 'shoulder01.' + D: .25}); yastik(kay(Sk2, 0, .072), .138, .150, .0125, CORDURA, ow, .034, .006, 16, 16, 6, .008, lambda x, y: (np.asarray(x) * (1 - .22 * yum(-.02, .075, y)), y), kirisik(.0010, .0008)); yastik(kay(kat(Sk2, .0125), 0, .070), .070, .050, .0016, CIRT, ow, .004, .0007, 10, 8, 3, .002); yastik(kay(kat(Sk2, .0140), 0, .070), .054, .034, .0014, TAKIM, ow, .003, .0006, 8, 6, 3, .002); yastik(kay(Sk2, Ck / 2, .100), Ck - .115, .026, .0022, KOLAN, ow, .002, .0009, 36, 4, 2, .006)
FR = kat(ONS, .0016); fw = WG
for x in (-.066, .066): cep(FR, x, -.078, .118, .128, .058, fw, .42)
cep(kat(Y0, .0100), CG * .235, 1.196, .098, .150, .046, fw, .40); cep(kat(Y0, .0100), -CG * .235, 1.196, .098, .150, .046, fw, .40); cep(kat(AR2, .0016), 0, -.050, .190, .150, .060, fw, .34); cep(kat(Yb, .008), CB * .20, .975, .110, .120, .045, WB, .40)

simdi = 'saldiri'
for x in (-.084, 0, .084): sarjor(FR, x, -.078, .079, .118, .026, fw)
telsiz(kat(Y0, .0100), CG * .215, 1.205, fw); cep(kat(Y0, .0100), -CG * .225, 1.190, .086, .118, .036, fw, .42); cep(kat(AR2, .0016), 0, -.028, .205, .225, .044, fw, 0, rc=.030, re=.014, nu=22, nv=24); cep(kat(AR2, .046), 0, -.070, .160, .098, .018, fw, .34); cep(kat(Yb, .008), CB * .205, .972, .098, .108, .042, WB, .42); cep(kat(Yb, .008), CB * .62, .975, .092, .100, .036, WB, .42)
def kilif(D):   # sağ uylukta kılıf ve tabanca kabzası
    A_, B_ = P('upperleg01.' + D), P('lowerleg01.' + D); s_ = -1 if D == 'R' else 1; St, Ct = uzuv(B_PAN, A_, B_, np.array([s_ * 1., 0, .18]), .03, .30, 26, 44, (2.5, 2.5), .004); w = kemik({'upperleg01.' + D: 1.}); yastik(kay(St, 0, .150), .105, .150, .0060, POLIMER, w, .016, .0030, 12, 14, 4, .008); s = kat(St, .006)
    yastik(kay(s, 0, .150), .058, .152, .030, POLIMER, w, .010, .007, 10, 18, 4, .003, lambda x, y: (np.asarray(x) * (1 - .22 * yum(-.02, .075, y)), y), lambda x, y, d: -.0022 * np.exp(-((abs(x) - .010) / .002) ** 2) * yum(.006, .012, d)); p, n = s(np.array([.006]), np.array([.060])); u = bir(np.array([0, 1., -.42])); yastik(duzlem(p[0] + n[0] * .014 + u * .040, n[0], u), .080, .040, .014, KAUCUK, w, .009, .006, 12, 8, 4, .014, None, lambda x, y, d: .0007 * np.sin(x * 1600) * np.sin(y * 1600) * (d > .006))
    for y in (.105, .195): yastik(kay(St, Ct / 2, y), Ct - .085, .030, .0026, KOLAN, w, .002, .001, 50, 4, 2, .006)
    S3, L3 = yol([St(np.array([0.]), np.array([.085]))[0][0], St(np.array([0.]), np.array([.045]))[0][0] + [s_ * .006, 0, 0], S_B(np.array([s_ * CB * .235]), np.array([BY - .01]))[0][0] + [s_ * .012, 0, 0]], [[s_, 0, 0]] * 3, 24); yastik(S3, L3, .036, .0028, KOLAN, lambda p: (lambda k: WB(p) * k[:, None] + w(p) * (1 - k)[:, None])(yum(.86, .98, p[:, 1])), .002, .001, 18, 4, 2, .003)
kilif('R')

simdi = 'kesif'   # başı açık: kulaklık bandı saçın üstünden, ince göğüs seti, dürbün cebi, su kesesi
kulaklik(kol=False); q = []; nn = []; mb_ = np.array([0, ey + .02, kc_[2] + .004])
for f in np.linspace(np.radians(4), np.radians(176), 40): d = np.array([np.cos(f), np.sin(f), .02]); r = np.nanmin([isin(B_SAC, mb_ + [0, 0, dz] + d * .3, -d, .3) if np.sin(f) > .30 else np.nan for dz in (-.01, 0, .01)] + [isin(B_BAS, mb_ + d * .3, -d, .3)]); q.append(mb_ + d * (.3 - r + .010)); nn.append(d)
q = np.array(q); rr = np.linalg.norm(q - mb_, axis=1); rr = np.maximum(gf1(rr, 3), rr); rr[[0, 1, -1, -2]] = kx + .010; rr = gf1(rr, 1.5); q = mb_ + np.array(nn) * rr[:, None]; Sb, Lb = yol(q, nn, 90); yastik(Sb, Lb, .021, .0046, KAUCUK, WH, .004, .002, 60, 4, 3, .003); yastik(kat(Sb, .004), Lb * .52, .027, .0060, CORDURA, WH, .006, .0025, 36, 5, 3, .004, None, kirisik(.0006, .0006, 50.))
for x in (-.045, .045): sarjor(FR, x, -.078, .079, .118, .026, fw)
cep(kat(Y0, .0100), CG * .225, 1.200, .104, .120, .050, fw, .46); telsiz(kat(Y0, .0100), -CG * .215, 1.205, fw); cep(kat(AR2, .0016), 0, -.020, .150, .262, .036, fw, 0, rc=.034, re=.014, nu=18, nv=26); q = cizgi([ARS(np.array([.03]), np.array([.100]))[0][0] - [0, 0, .030], ARS(np.array([-.05]), np.array([.150]))[0][0] - [0, -.012, .018], [.092, 1.520, -.030], [.100, 1.475, .085], ONS(np.array([.096]), np.array([.060]))[0][0] + [0, 0, .004]], 40)[0]; boru(q, .0052, KAUCUK, WG(q.mean(0)[None])[0], 9)
cep(kat(Yb, .008), CB * .205, .972, .098, .108, .042, WB, .42); cep(kat(Yb, .008), -CB * .22, .976, .070, .100, .034, WB, .42)

simdi = 'sihhiye'   # sırt çantası, açılır sağlık cepleri, turnike
for x in (-.084, 0): sarjor(FR, x, -.078, .079, .118, .026, fw)
cep(FR, .084, -.074, .084, .124, .036, fw, .46); cep(kat(Y0, .0100), CG * .225, 1.196, .110, .150, .056, fw, .38); cep(kat(Y0, .0100), -CG * .225, 1.196, .110, .150, .056, fw, .38); s = kay(kat(ONS, .001), .070, .020, .10); yastik(kay(kat(s, .004), 0, .006), .096, .021, .0085, POLIMER, fw, .003, .002, 12, 4, 3, .004); yastik(kat(s, .012), .040, .024, .0026, KOLAN, fw, .002, .001, 6, 4, 2, .008); yastik(kay(kat(s, .012), .038, .006), .012, .030, .0030, TAKIM, fw, .002, .001, 4, 4, 2, .006)
C_ = kat(AR2, .0016); yastik(kay(C_, 0, -.020), .270, .350, .105, CEP, fw, .050, .034, 28, 34, 7, .022, lambda x, y: (np.asarray(x) * (1 - .10 * yum(.05, .17, y)), y), kirisik(.0032, .0012, 17.), sis=.012); s = kat(C_, .112); cep(s, 0, -.098, .200, .140, .040, fw, .30, rc=.018, re=.014, nu=20); cep(s, 0, .062, .190, .096, .022, fw, 0, rc=.018, re=.010, nu=18); yastik(kay(kat(s, .0275), 0, .062), .100, .040, .0016, TAKIM, fw, .004, .0007, 10, 6, 3, .003)
for sx in (-1, 1): yastik(kay(kat(C_, .108), sx * .098, -.02), .022, .310, .0030, KOLAN, fw, .002, .001, 3, 34, 2, .010); kolan(kat(C_, .110), sx * .098, .10, .0254, .040, .004, fw, POLIMER, kab=0)
cep(kat(Yb, .008), CB * .205, .972, .098, .108, .042, WB, .42); cep(kat(Yb, .008), -CB * .205, .972, .098, .108, .042, WB, .42)

# ================= gölge, temas ve paket =================
def yon(k): q = np.random.RandomState(5).normal(size=(k, 3)); return bir(q)
def ao(v, n, bl, uz, k=20):
    q = yon(k); r = np.zeros(len(v)); 
    for i in range(len(v)):
        b0 = Vector(v[i] + n[i] * .0012); t = 0.
        for e in bir(q + n[i] * 1.03):
            m = uz
            for b in bl:
                h = b.ray_cast(b0, Vector(e), uz)[3]
                if h is not None and h < m: m = h
            t += 1 - m / uz
        r[i] = t / k
    return 1 - r
def birles(l): o = 0; V = []; T = []; [(V.append(q['v']), T.append(q['t'] + (o := o + (len(V[-2]) if len(V) > 1 else 0)))) for q in l]; return np.concatenate(V), np.concatenate(T)
bed = agac(*alt(kumas | (MAL == 0) & (PV[:, 1] > 1.4))[:2]); gor = {k: birles([q for q in PARCA[k] if not q['el']]) for k in KAT_AD}; agz = {k: agac(*gor[k]) for k in KAT_AD}
import multiprocessing as mp   # ışınlar dört çekirdeğe bölünür (ağaçlar fork ile paylaşılır); sonuç sıradan bağımsız
def is_ao(a): ad, j = a; q = PARCA[ad][j]; return np.ones(len(q['v'])) if q['el'] else ao(q['v'], q['n'], [bed] + ([agz['ortak']] if ad != 'ortak' else []) + [agz[ad]], .055, 14)
isl = [(ad, j) for ad in KAT_AD for j in range(len(PARCA[ad]))]
with mp.get_context('fork').Pool(4) as hv: AO = dict(zip(isl, hv.map(is_ao, isl, chunksize=4)))
# ---- salınım payı: yumuşak bağlanan yük, bedenden uzaklaştıkça daha çok oynar (levhanın dibi gövdeyle, cebin ucu geriden gelir). kum = tür << 8 | pay (0-255); tür 1 yelek ve cepleri, 2 kemer ve kılıf, 3 sırt çantası
SAL_OM = [ix[k] for k in ('spine05', 'spine04', 'spine03', 'spine02', 'spine01')]; SAL_BC = [ix[k] for k in ('root', 'upperleg01.L', 'upperleg01.R', 'upperleg02.L', 'upperleg02.R')]
def salinim(ad, q):
    if q['el']: return -1
    w = q['w'] / q['w'].sum(1, keepdims=True); go, bc = w[:, SAL_OM].sum(1), w[:, SAL_BC].sum(1); y = q['v'][:, 1]
    if max(go.mean(), bc.mean()) < .5 or w[:, [ix['lowerleg01.L'], ix['lowerleg01.R']]].max() > .02: return -1
    u = np.array([bed.find_nearest(Vector(a))[3] for a in q['v']])
    if go.mean() > bc.mean(): tur = 3 if ad == 'sihhiye' and q['v'][:, 2].mean() < -.12 else 1; pay = (.22 + .78 * yum(.022, .075, u)) * yum(1.52, 1.44, y) if tur == 1 else (.30 + .70 * yum(.02, .16, u)) * (.75 + .25 * yum(1.45, 1.20, y))
    else: tur = 2; pay = yum(.010, .055, u) * (.55 + .45 * yum(1.00, .90, y))
    return tur << 8 | np.round(np.clip(pay * go if tur != 2 else pay * bc, 0, 1) * 255).astype('<i4')
nv0 = len(vb); VB = [vb]; IB = [ib]; G2 = [[*g, 'govde'] for g in H['grup']]; o = nv0
for g in G2:
    if g[0] == 0 and g[2] == 3: g[4] = 'el'
    if g[0] == 2 and (g[2] in (2, 4) or g[1] in (104500, 49500)): g[4] = 'sac'
for ad in KAT_AD:
    for j, q in enumerate(PARCA[ad]):
        a = AO[(ad, j)]; x = np.zeros(len(q['v']), DT); x['p'] = q['v']; x['n'][:, :3] = np.round(q['n'] * 127); x['n'][:, 3] = np.round(np.clip(a, 0, 1) * 127); x['uv'] = np.clip(q['uv'], 0, 1) * 65535
        k = np.argsort(-q['w'], 1)[:, :4]; ww = np.take_along_axis(q['w'], k, 1); ww /= ww.sum(1, keepdims=True); wi = np.floor(ww * 255).astype(int); wi[:, 0] += 255 - wi.sum(1); x['b'] = k; x['w'] = wi; x['m'] = np.stack([np.full(len(q['v']), 8), q['mal'], q['asin'] * 255, np.clip(q['d'] / .016, 0, 1) * 255], 1); x['kum'] = -1
        x['kum'] = salinim(ad, q)
        VB.append(x); IB.append(q['t'] + o); G2.append([8, len(q['t']), 6 if q['el'] else 7 if q['ince'] else 0, 0, ad]); o += len(x)
    print(ad, 'köşe', sum(len(q['v']) for q in PARCA[ad]), 'üçgen', sum(len(q['t']) for q in PARCA[ad]), flush=True)
# ---- yalın sınıfta (eldivensiz) gömlek kolunun içi: siyah içlik kolu bileğe oturur, kolun içi boş görünmez. Malzeme iç tişörtünki (3, 63)
B_CIP = agac(PV[ue], te)
for D in 'LR':
    C_ = P('wrist.' + D); ax = bir(C_ - P('lowerarm01.' + D)); e1 = bir(np.array([0, 1., 0]) - ax * ax[1]); e2 = np.cross(ax, e1); nf = 32; m = nf + 1; ff = np.linspace(0, 2 * np.pi, m); tt = np.array([-.012, -.010, -.012, -.020, -.032, -.050, -.075, -.110, -.150]); V_ = []
    for i, t in enumerate(tt):
        g = np.array([isin(B_CIP, C_ + ax * max(t, -.014) + (e1 * np.cos(f) + e2 * np.sin(f)) * .10, -(e1 * np.cos(f) + e2 * np.sin(f)), .1) for f in ff[:-1]]); g = np.where(np.isnan(g), .024, .1 - g); g = gf1(g, 1.0, mode='wrap'); r = g + [-.001, .0008, .0018, .0020, .0020, .0022, .0024, .0024, .0024][i] + .008; r = np.r_[r, r[0]]; V_.append(C_ + ax * t + r[:, None] * (np.cos(ff)[:, None] * e1 + np.sin(ff)[:, None] * e2))
    v_ = np.concatenate(V_); I = lambda i, j: i * m + j; t_ = np.array([q for i in range(len(tt) - 1) for j in range(nf) for q in ((I(i, j), I(i + 1, j + 1), I(i, j + 1)), (I(i, j), I(i + 1, j), I(i + 1, j + 1)))])
    ns = np.zeros_like(v_); c = np.cross(v_[t_[:, 1]] - v_[t_[:, 0]], v_[t_[:, 2]] - v_[t_[:, 0]]); [np.add.at(ns, t_[:, k], c) for k in range(3)]; rr = v_ - C_; rr -= np.outer(rr @ ax, ax)
    if (ns * rr).sum() < 0: ns = -ns; t_ = t_[:, ::-1]
    ns = ns.reshape(-1, m, 3); ns[:, 0] += ns[:, -1]; ns[:, -1] = ns[:, 0]; ns = bir(ns.reshape(-1, 3)); s_ = kolk[(PV[kolk, 0] > 0) == (D == 'L')]; wk = W[s_[cKDTree(PV[s_]).query(v_ + bir(rr) * .012, 6)[1]]].mean(1); q_ = ue[(PV[ue, 0] > 0) == (D == 'L')]; wd = W[q_[cKDTree(PV[q_]).query(v_, 4)[1]]].mean(1); k_ = yum(-.034, -.014, (v_ - C_) @ ax)[:, None]; w_ = wk * (1 - k_) + wd * k_
    x = np.zeros(len(v_), DT); x['p'] = v_; x['n'][:, :3] = np.round(ns * 127); x['n'][:, 3] = np.round((.35 + .65 * yum(-.06, -.015, (v_ - C_) @ ax)) * 127); x['uv'] = np.stack([np.tile(ff / 7, len(tt)), np.repeat(-tt * 3, m)], 1) * 65535; k = np.argsort(-w_, 1)[:, :4]; ww = np.take_along_axis(w_, k, 1); ww /= ww.sum(1, keepdims=True); wi = np.floor(ww * 255).astype(int); wi[:, 0] += 255 - wi.sum(1); x['b'] = k; x['w'] = wi; x['m'] = [3, 63, 0, 0]; x['kum'] = -1; VB.append(x); IB.append(t_ + o); G2.append([3, len(t_), 0, 0, 'el']); o += len(x)
# gömlek ve pantolon üstünde donanımın izi: örtülen yer içeri çekilir (delinme olamaz), kenarında temas gölgesi. kum: 0-15 parçacık, 16-22 örtülme, 24-30 temas
ks = np.nonzero(vb['kum'] >= 0)[0]; ks = ks[MAL[ks] == 3]; yk = ks[kolW[ks] < .6]; B = agz['ortak']; ort = np.zeros(len(vb)); tem = np.zeros(len(vb)); Q = yon(14)
def ort_is(i):
    b0 = Vector(PV[i] - PN[i] * .010); r = B.ray_cast(b0, Vector(PN[i]), .075)[3]; c = 0; t = 0
    for e in bir(Q * .75 + PN[i]):
        h = B.ray_cast(b0, Vector(e), .07)[3]; c += h is not None; t += 0 if h is None else 1 - h / .07
    return yum(.62, .97, c / 14) * (r is not None), min(t / 14 * 1.35, 1)
with mp.get_context('fork').Pool(4) as hv: R_ = np.array(hv.map(ort_is, yk, chunksize=500)); ort[yk], tem[yk] = R_.T
for s_, t_ in KONC.values(): ort[s_] = np.maximum(ort[s_], yum(-.064, -.044, t_)); tem[s_] = np.maximum(tem[s_], .8 * yum(-.074, -.050, t_))   # konçun altında kalan kol ağzı içeri çekilir
# ---- gerilme kırışıkları: geometriye işlenir (yer değiştirme + normal). Dinlenme uzayında tanımlı; eklemde toplanır, gerilen yerde düzleşir
sirt = lambda x, us=1.7: ((1 + np.cos(2 * np.pi * x)) / 2) ** us - .40
def uzuv_k(p, A_, B_, ref): ax = bir(B_ - A_); q = p - A_; t = q @ ax; e1 = bir(ref - ax * (ref @ ax)); e2 = np.cross(ax, e1); r = q - np.outer(t, ax); a, b = r @ e1, r @ e2; R = np.hypot(a, b); return t, np.arctan2(b, a), R
kv_ = np.nonzero(kumas)[0]; q = PV[kv_]; h = np.zeros(len(q)); g1 = 1.7 * gurultu(q + 3.7, 11.); g2 = gurultu(q + 9.1, 23.); g3 = 1.5 * gurultu(q + 1.3, 6.); govde = kolW[kv_] < .35; pan = pant[kv_]
for D in 'LR':
    s_ = 1 if D == 'L' else -1; kol = (kolW[kv_] > .35) & (q[:, 0] * s_ > 0); A_, E_, B_ = P('upperarm01.' + D), P('lowerarm01.' + D), P('wrist.' + D); t, f, R = uzuv_k(q, E_, B_, np.array([0, .15, 1.])); ic = yum(-.35, .75, np.cos(f))
    h += kol * (.0044 * ic * sirt((t + .016 * np.sin(f) ** 2 + .010 * g1) / .023) * np.exp(-((t - .004) / .044) ** 2)   # dirsek içi: enine sıkışan kat
        + .0026 * (1 - .5 * ic) * sirt((t + .040 * f / np.pi * s_ + .022 * g1) / .046) * yum(.03, .08, t) * yum(.25, .19, t)   # ön kolda dolanan bolluk
        + .0030 * sirt((t - .055 * f / np.pi * s_ + .020 * g3) / .052) * yum(-.035, -.07, t) * (.45 + .55 * yum(-.6, .7, g1)))
    ko = A_ + np.array([-.025 * s_, -.085, .0]); dq = q - ko; ra = np.linalg.norm(dq, axis=1); on_ = np.arctan2(dq[:, 1], -dq[:, 0] * s_); h += (q[:, 0] * s_ > .02) * ~pan * .0036 * sirt(on_ * 1.55 + .55 * g1 + (dq[:, 2] > 0) * .3) * yum(.018, .05, ra) * yum(.17, .075, ra)   # koltuk altından göğse ve sırta açılan çekme
    kn = P('lowerleg01.' + D); an_ = P('foot.' + D); bac = pan & (q[:, 0] * s_ > 0); t, f, R = uzuv_k(q, kn, an_, np.array([0, 0, -1.])); ic = yum(-.2, .8, np.cos(f)); L_ = np.linalg.norm(an_ - kn)
    h += bac * (.0044 * ic * sirt((t + .018 * np.sin(f) ** 2 + .012 * g1) / .026) * np.exp(-((t + .005) / .055) ** 2)   # diz ardı
        + .0056 * sirt((t + .014 * np.cos(f + 1.) + .013 * g1 + .006 * g2) / .033, 1.4) * yum(L_ - .15, L_ - .07, t)   # paça bot üstüne yığılır
        + .0030 * sirt((t + .060 * f / np.pi * s_ + .024 * g3) / .064) * yum(.05, .11, t) * yum(L_ - .05, L_ - .13, t)
        + .0032 * sirt((t - .070 * f / np.pi * s_ + .030 * g3) / .070) * yum(-.06, -.12, t) * (.4 + .6 * yum(-.5, .7, g1)))
kas = np.array([0, .872, 0]); dq = q - kas; ra = np.hypot(dq[:, 0], dq[:, 1]); h += pan * .0038 * sirt(np.arctan2(dq[:, 1], abs(dq[:, 0])) * 1.75 + .45 * g1) * yum(.015, .05, ra) * yum(.20, .09, ra) * np.where(q[:, 2] > 0, 1., .7)   # kasıktan kalçaya
h += ~pan * govde * .0040 * sirt((q[:, 1] + .10 * abs(q[:, 0]) + .020 * g1 + .012 * g3) / .034) * yum(1.012, 1.04, q[:, 1]) * yum(1.17, 1.12, q[:, 1])   # yeleğin altıyla kemer arasında yığılan gömlek
h += ~pan * govde * .0030 * sirt((q[:, 1] - .25 * q[:, 0] + .030 * g3) / .060) * yum(1.0, .97, q[:, 1])
h += .0009 * g2 + .0005 * gurultu(q, 47.); sinirl = (vb['kum'][kv_] >= 0); h = np.where(sinirl, h, 0) * (1 - ort[kv_]) * (1 + .35 * yum(.05, .3, tem[kv_])); h = np.clip(h * 1.75, -.0075, .0140)
# yeni normal: eğim, ağın kendi komşularından
bn = PN.copy(); tk = ib[kumas[ib].all(1)]; hv = np.zeros(len(vb)); hv[kv_] = h; Pk = PV + PN * hv[:, None]
def yn(V): c = np.cross(V[tk[:, 1]] - V[tk[:, 0]], V[tk[:, 2]] - V[tk[:, 0]]); n = np.zeros_like(V); [np.add.at(n, tk[:, k], c) for k in range(3)]; return n
_, bi_, bg = np.unique(np.round(PV[kv_] * 2e5).astype(np.int64), axis=0, return_index=True, return_inverse=True); bg = bg.ravel()
def kay_(n): t = np.zeros((bg.max() + 1, 3)); np.add.at(t, bg, n[kv_]); return bir(t[bg])   # dikişte ikiye ayrılmış köşeler aynı normali alır
fark = kay_(yn(Pk)) - kay_(yn(PV)); yk_ = sinirl & (abs(h) > 1e-5); N2 = PN[kv_] + fark * yk_[:, None]; VB[0]['n'][kv_, :3] = np.round(bir(N2) * 127); mz = vb['m'][kv_, 2] / 255 * .012; VB[0]['m'][kv_, 2] = np.round(np.clip((mz + h + .008) / .024, 0, 1) * 255); print('kırışık mm', (h.min() * 1e3).round(1), (h.max() * 1e3).round(1), 'eğim ort', np.linalg.norm(fark, axis=1).mean().round(3))
# karışım kayıtlarının sonuna köşenin kırışıksız normali (snorm8 x3): benzetim normali kırışığı bunun farkından alır
mb = open(A + '/ara.m', 'rb').read(); kay0 = np.frombuffer(mb[H['mor'] * 16:], '<u4'); sk = np.nonzero(kumas & (vb['kum'] >= 0) & ((vb['mor'] & 15) > 0))[0]; so, sn_ = vb['mor'][sk] >> 4, (vb['mor'][sk] & 15).astype(int); yo = np.r_[0, np.cumsum(sn_ + 1)]; yeni = np.zeros(yo[-1], '<u4'); r_ = np.repeat(np.arange(len(sk)), sn_); ic_ = np.arange(len(r_)) - np.repeat(np.r_[0, np.cumsum(sn_)[:-1]], sn_); yeni[yo[r_] + ic_] = kay0[so[r_] + ic_]; bb = np.round(PN[sk] * 127).astype(np.int8).view(np.uint8).astype(np.uint32); yeni[yo[:-1] + sn_] = bb[:, 0] | bb[:, 1] << 8 | bb[:, 2] << 16; VB[0]['mor'][sk] = (yo[:-1] << 4 | sn_).astype('<u4'); yeni = np.r_[yeni, np.zeros(-len(yeni) % 4, '<u4')]; open(A + '/tam.m', 'wb').write(mb[:H['mor'] * 16] + yeni.tobytes())
kk = vb['kum'][ks] & 0xffff; VB[0]['kum'][ks] = kk | np.round(ort[ks] * 127).astype(int) << 16 | np.round(tem[ks] * 127).astype(int) << 24; print('örtülen kumaş köşesi', int((ort > .5).sum()), 'temas gölgeli', int((tem > .1).sum()))
VB = np.concatenate(VB); IB = np.concatenate(IB).astype('<u4'); H['grup'] = G2; H['kose'] = len(VB); json.dump(H, open(A + '/tam.json', 'w')); open(A + '/tam.v', 'wb').write(VB.tobytes()); open(A + '/tam.i', 'wb').write(IB.tobytes()); print('toplam köşe', len(VB), 'üçgen', len(IB))
