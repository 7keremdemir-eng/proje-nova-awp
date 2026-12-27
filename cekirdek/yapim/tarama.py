"""Gerçek kafa taramasını (Infinite, 3D Head Scan by Lee Perry-Smith, CC BY 3.0, www.triplegangers.com) bizim ağa oturtur.
Tarama yalnız deri dokusu ve yüzey ayrıntısı verir; oranlar kendi karakterimizle harmanlanır (HARMAN), çıkan yüz kurgusaldır."""
import struct, json, numpy as np, scipy.sparse as sp
from scipy.sparse.linalg import splu
from scipy.spatial import cKDTree
from PIL import Image
Image.MAX_IMAGE_PIXELS = None

def glb(yol):
    b = open(yol, 'rb').read(); n = struct.unpack('<I', b[12:16])[0]; j = json.loads(b[20:20 + n]); B = b[28 + n:]
    def ac(i):
        a = j['accessors'][i]; v = j['bufferViews'][a['bufferView']]; t = {5123: np.uint16, 5125: np.uint32, 5126: np.float32}[a['componentType']]; c = {'SCALAR': 1, 'VEC2': 2, 'VEC3': 3}[a['type']]
        return np.frombuffer(B, t, a['count'] * c, v.get('byteOffset', 0) + a.get('byteOffset', 0)).reshape(-1, c)
    p = next(m for m in j['meshes'])['primitives'][0]; at = p['attributes']; uv = ac(at['TEXCOORD_0']).astype(float).copy(); uv[:, 1] = 1 - uv[:, 1]   # bu dosyada doku alttan başlar
    return ac(at['POSITION']).astype(float), uv, ac(p['indices']).reshape(-1, 3).astype(int)

def koseN(P, T):
    c = np.cross(P[T[:, 1]] - P[T[:, 0]], P[T[:, 2]] - P[T[:, 0]]); n = np.zeros_like(P)
    for k in range(3): np.add.at(n, T[:, k], c)
    return n / (np.linalg.norm(n, axis=1, keepdims=True) + 1e-12)

def yerUV(P, UV, T, uv):   # doku noktası -> yüzey noktası
    a, b, c = UV[T[:, 0]], UV[T[:, 1]], UV[T[:, 2]]; d = (b[:, 1] - c[:, 1]) * (a[:, 0] - c[:, 0]) + (c[:, 0] - b[:, 0]) * (a[:, 1] - c[:, 1]); d = np.where(abs(d) < 1e-14, 1e-14, d)
    l0 = ((b[:, 1] - c[:, 1]) * (uv[0] - c[:, 0]) + (c[:, 0] - b[:, 0]) * (uv[1] - c[:, 1])) / d; l1 = ((c[:, 1] - a[:, 1]) * (uv[0] - c[:, 0]) + (a[:, 0] - c[:, 0]) * (uv[1] - c[:, 1])) / d
    l = np.stack([l0, l1, 1 - l0 - l1], 1); i = l.min(1).argmax(); return l[i] @ P[T[i]]

class Yuzey:
    """En yakın yüzey noktası: üçgenler sık örneklenir, en iyi adaylar tam hesapla."""
    def __init__(s, P, T, UV):
        s.P, s.T, s.UV = P, T, UV; s.N = koseN(P, T); m = P[T].mean(1); s.k = cKDTree(m); s.a, s.b, s.c = P[T[:, 0]], P[T[:, 1]], P[T[:, 2]]
    def bul(s, q, qn=None, K=10):
        _, I = s.k.query(q, k=K); en = np.full(len(q), 1e9); r = np.zeros((len(q), 3)); ti = np.zeros(len(q), int)
        for j in range(K):
            i = I[:, j]; a, b, c = s.a[i], s.b[i], s.c[i]; e0, e1, w = b - a, c - a, q - a; d00 = (e0 * e0).sum(1); d01 = (e0 * e1).sum(1); d11 = (e1 * e1).sum(1); d20 = (w * e0).sum(1); d21 = (w * e1).sum(1); de = np.maximum(d00 * d11 - d01 ** 2, 1e-18)
            v = (d11 * d20 - d01 * d21) / de; u = (d00 * d21 - d01 * d20) / de; l = np.stack([1 - v - u, v, u], 1); l = np.maximum(l, 0); l /= l.sum(1, keepdims=True); y = l[:, :1] * a + l[:, 1:2] * b + l[:, 2:] * c; d = np.linalg.norm(y - q, axis=1)
            if qn is not None: n = np.einsum('ij,ijk->ik', l, s.N[s.T[i]]); d = d + .02 * np.clip(.5 - (n * qn).sum(1), 0, 2)
            m = d < en; en[m] = d[m]; r[m] = l[m]; ti[m] = i[m]
        o = lambda A: np.einsum('ij,ijk->ik', r, A[s.T[ti]]); return o(s.P), o(s.N), o(s.UV), np.linalg.norm(o(s.P) - q, axis=1)

def benzer(A, B):   # A'yı B'ye taşıyan ölçek, dönme, öteleme
    a, b = A.mean(0), B.mean(0); U, S, Vt = np.linalg.svd((B - b).T @ (A - a)); D = np.diag([1, 1, np.sign(np.linalg.det(U @ Vt))]); R = U @ D @ Vt; k = (S * np.diag(D)).sum() / ((A - a) ** 2).sum(); return k, R, b - k * R @ a

def isikGor(X, N, tri):   # dışarıdan görünen köşeler 1, oyuk içi 0: köşeden dışa ışınların kaçı serbest
    from mathutils.bvhtree import BVHTree
    b = BVHTree.FromPolygons([tuple(a) for a in X], [tuple(int(i) for i in f) for f in tri]); r = np.random.RandomState(4); w = np.zeros(len(X)); K = 24
    for i in range(len(X)):
        for j in range(K):
            d = r.normal(size=3); d /= np.linalg.norm(d); d = N[i] * 1.05 + d; d /= np.linalg.norm(d); w[i] += b.ray_cast(tuple(X[i] + N[i] * .0004), tuple(d), .06)[0] is None
    return np.clip((w / K - .30) / .25, 0, 1)

def uydur(V, q, P, UV, T, goz=((.0302, 1.6899, .1344), (-.0302, 1.6899, .1344)), gozr=.0165, tur=14, yaz=print):
    """V[q]: baş yüzeyi (dörtgenler). Dönen: köşe kaymaları (yalnız q'nun köşelerinde), hizalanmış tarama, köşe ağırlığı."""
    kv = np.unique(q); ters = np.full(len(V), -1); ters[kv] = np.arange(len(kv)); Q = ters[q]; X = V[kv]; n = len(kv)
    tri = np.concatenate([Q[:, [0, 1, 2]], Q[:, [0, 2, 3]]]); L_ = [isin(P, T, *a) for a, _ in NOKTA]; H = [isin(X, tri, *b) for _, b in NOKTA]
    # kulak: üst uç ve meme, iki yanda (en dıştaki noktalar)
    for s_ in (-1, 1):
        for Pp, T_, l, (y0, y1), (z0, z1) in ((P, None, L_, (.6, 1.95), (-.9, .9)), (X, None, H, (1.63, 1.705), (-.02, .09))):
            m_ = (Pp[:, 1] > y0) & (Pp[:, 1] < y1) & (Pp[:, 2] > z0) & (Pp[:, 2] < z1) & (Pp[:, 0] * s_ > (1.42 if l is L_ else .0665)); c_ = Pp[m_]; l += [c_[c_[:, 1].argmax()], c_[c_[:, 1].argmin()], c_[(c_[:, 0] * s_).argmax()]]
    L_, H = np.array(L_), np.array(H); k, R, t = benzer(L_, H); P = k * P @ R.T + t; L_ = k * L_ @ R.T + t; yaz('hizalama: ölçek', round(k, 4), 'işaret hatası mm', (np.linalg.norm(L_ - H, axis=1) * 1000).round(1).tolist())
    e = np.unique(np.sort(np.stack([Q, np.roll(Q, -1, 1)], 2).reshape(-1, 2), 1), axis=0); A = sp.coo_matrix((np.ones(2 * len(e)), (np.r_[e[:, 0], e[:, 1]], np.r_[e[:, 1], e[:, 0]])), (n, n)).tocsr(); Lap = sp.identity(n) - sp.diags(1 / np.asarray(A.sum(1)).ravel()) @ A; LL = (Lap.T @ Lap).tocsr()
    ii = cKDTree(X).query(H)[1]; H = X[ii]; Yz = Yuzey(P, T, UV); d = np.zeros_like(X)
    # ağız ve burun içi, göz kapağı: taramada karşılığı yok (gözleri kapalı); çevreden yumuşak taşınır
    w = np.ones(n); N0 = koseN(X, tri); w *= isikGor(X, N0, tri)
    for c in goz: w *= np.clip((np.linalg.norm((X - c) * [1, 1.15, 1], axis=1) / gozr - 1.25) / 1.0, 0, 1)
    kul = (abs(X[:, 0]) > .062) & (abs(X[:, 1] - 1.668) < .042) & (abs(X[:, 2] - .035) < .045); w *= np.where(kul, .04, 1)
    for a in range(tur):
        s = a / (tur - 1); lam = 60 * (1 - s) ** 2 + .35; Y = X + d; N = koseN(Y, tri); y, yn, _, uz = Yz.bul(Y, N); wi = w * (uz < .030 * (1 - s) + .006) * ((yn * N).sum(1) > .35); wl = np.zeros(n); wl[ii] = 8 * (1 - s) + .6
        hed = y - X; r = wi[:, None] * hed; r[ii] += wl[ii, None] * (L_ - X[ii]); M = (sp.diags(wi + wl + 1e-5) + lam * LL).tocsc(); d = splu(M).solve(r)
    y, _, _, uz = Yz.bul(X + d); g = w > .8; yaz('oturma hatası mm: orta', round(float(np.median(uz[g]) * 1000), 2), '%95', round(float(np.percentile(uz[g], 95) * 1000), 2)); D = np.zeros_like(V); D[kv] = d; W = np.zeros(len(V)); W[kv] = w; return D, P, W

def isin(P, T, x, y, yon=2):   # önden (yon 2) bakışta (x, y) noktasındaki en öndeki yüzey
    X, Y = P[:, 0], P[:, 1]; a, b, c = T.T; d = (Y[b] - Y[c]) * (X[a] - X[c]) + (X[c] - X[b]) * (Y[a] - Y[c]); d = np.where(abs(d) < 1e-14, 1e-14, d); l0 = ((Y[b] - Y[c]) * (x - X[c]) + (X[c] - X[b]) * (y - Y[c])) / d; l1 = ((Y[c] - Y[a]) * (x - X[c]) + (X[a] - X[c]) * (y - Y[c])) / d; l2 = 1 - l0 - l1
    k = np.nonzero(np.minimum(np.minimum(l0, l1), l2) >= -1e-6)[0]; z = l0[k] * P[a[k], 2] + l1[k] * P[b[k], 2] + l2[k] * P[c[k], 2]; return np.array([x, y, z.max()])
# aynı yer iki kafada: taramada (x, y) kendi biriminde, bizim ağda metre. Ön görünüşten okunur.
NOKTA = [((-.40, 1.692), (-.0181, 1.6869)), ((.25, 1.70), (.0181, 1.6869)), ((-1.017, 1.667), (-.0446, 1.6877)), ((.825, 1.683), (.0446, 1.6877)), ((-.10, 1.10), (0., 1.6500)), ((-.117, .90), (0., 1.6392)), ((-.417, .99), (-.0170, 1.6480)), ((.183, .99), (.0170, 1.6480)), ((-.492, .392), (-.0238, 1.6165)), ((.333, .425), (.0238, 1.6165)), ((-.108, .583), (0., 1.6250)), ((-.100, .283), (0., 1.6058)), ((-.10, -.30), (0., 1.5850)), ((-.10, 2.02), (0., 1.7030))]

GOZENEK = .0075   # yükseklik haritasının tam ölçeği (m); dosya ölçü vermez, 0,05-0,1 mm gözenek derinliğine göre ayarlandı (varsayım)
HARMAN, ESLIK = .62, .55   # taramanın biçim payı; sağ sol eşitleme payı (kişinin kendisi değil, kurgusal bir yüz)
def giydir(V, F, kok, yaz=print):
    """Tüm ağa uygular. Dönen: yeni V, doku eşlemesi için tam oturmuş V, tarama."""
    f = F['body'][:, :, 0]; q = f[V[f][:, :, 1].mean(1) > 1.5]; P, UV, T = glb(kok + '/LeePerrySmith.glb'); D, P2, _ = uydur(V, q, P, UV, T, yaz=yaz); kv = np.unique(q)
    k = cKDTree(V[kv]); ay = k.query(V[kv] * [-1, 1, 1])[1]; De = D.copy(); De[kv] = (1 - ESLIK / 2) * D[kv] + ESLIK / 2 * D[kv][ay] * [-1, 1, 1]
    t = np.clip((V[:, 1] - 1.505) / .05, 0, 1); s = (t * t * (3 - 2 * t))[:, None]; body = np.zeros(len(V), bool); body[np.unique(f)] = True; o = np.nonzero(~body & (V[:, 1] > 1.5) & (abs(V[:, 0]) < .13))[0]
    d, i = k.query(V[o], k=24); w = np.exp(-(d / .012) ** 2) + 1e-6 / (d + 1e-3); De[o] = (De[kv][i] * w[..., None]).sum(1) / w.sum(1, keepdims=True)
    for g in ('l', 'r'):   # göz küresi biçim değiştirmez, kapaklarla birlikte kayar
        e = np.unique(F[f'helper-{g}-eye'][:, :, 0]); c = V[e].mean(0); r = np.linalg.norm(V[e] - c, axis=1).mean(); y = kv[np.linalg.norm(V[kv] - c, axis=1) < r * 1.18]; De[e] = De[y].mean(0); De[y] = .15 * De[y] + .85 * De[y].mean(0)
        for l in (f'helper-{g}-eyelashes-1', f'helper-{g}-eyelashes-2'): De[np.unique(F[l][:, :, 0])] = De[y].mean(0)
    for l in ('helper-upper-teeth', 'helper-lower-teeth', 'helper-tongue'): e = np.unique(F[l][:, :, 0]); De[e] = De[e].mean(0)
    return V + HARMAN * s * De, V + D, (P2, UV, T)

def pisir(SF, SN, q1, SU, tq1, tar, kok, N):
    """Fotoğraf rengi (doğrusal) ve gözenek yüksekliği (m) kendi doku düzenimize. SF: tam oturmuş yüzey."""
    P, UV, T = tar; u = np.zeros((len(SF), 2)); bas = SF[:, 1] > 1.44; bas &= abs(SF[:, 0]) < .2; _, _, u[bas], uz = Yuzey(P, T, UV).bul(SF[bas], SN[bas]); ok = np.zeros(len(SF)); ok[bas] = np.clip(1 - (uz - .004) / .008, 0, 1)
    col = (np.asarray(Image.open(kok + '/Map-COL.jpg').convert('RGB')) / 255.) ** 2.2; dis = np.asarray(Image.open(kok + '/Disp-4096.jpg').convert('L')).astype(np.float32) / 255
    from scipy.ndimage import gaussian_filter, map_coordinates
    dis = dis - gaussian_filter(dis, 22); UM = np.zeros((N, N, 2), np.float32); OK = np.zeros((N, N), np.float32); MK = np.zeros((N, N), bool)
    tr = lambda a: np.concatenate([a[:, [0, 1, 2]], a[:, [0, 2, 3]]])
    for a, b in zip(tr(tq1), tr(q1)):
        if not ok[b].any(): continue
        p = SU[a] * N; x0, y0 = np.maximum(np.floor(p.min(0) - 2.5).astype(int), 0); x1, y1 = np.minimum(np.ceil(p.max(0) + 2.5).astype(int), N); xs, ys = np.meshgrid(np.arange(x0, x1) + .5, np.arange(y0, y1) + .5); d = (p[1, 1] - p[2, 1]) * (p[0, 0] - p[2, 0]) + (p[2, 0] - p[1, 0]) * (p[0, 1] - p[2, 1])
        if abs(d) < 1e-9: continue
        l0 = ((p[1, 1] - p[2, 1]) * (xs - p[2, 0]) + (p[2, 0] - p[1, 0]) * (ys - p[2, 1])) / d; l1 = ((p[2, 1] - p[0, 1]) * (xs - p[2, 0]) + (p[0, 0] - p[2, 0]) * (ys - p[2, 1])) / d; l2 = 1 - l0 - l1; ku = np.minimum(np.minimum(l0, l1), l2); s = (ku > -2. / max(np.sqrt(abs(d)), 1)) & ((ku >= -1e-6) | ~MK[y0:y1, x0:x1]); L = np.stack([l0, l1, l2], -1)[s]; uu = u[b]
        if np.ptp(uu, axis=0).max() > .08: uu = np.repeat(uu[ok[b].argmax()][None], 3, 0)
        UM[y0:y1, x0:x1][s] = L @ uu; OK[y0:y1, x0:x1][s] = L @ ok[b]; MK[y0:y1, x0:x1][s] = True
    g = lambda im, o=1: map_coordinates(im, [UM[MK][:, 1] * im.shape[0] - .5, UM[MK][:, 0] * im.shape[1] - .5], order=o, mode='nearest'); R = np.zeros((N, N, 3), np.float32); R[MK] = np.stack([g(col[..., k]) for k in range(3)], 1); Hh = np.zeros((N, N), np.float32); Hh[MK] = g(dis); return R, Hh, OK * MK
