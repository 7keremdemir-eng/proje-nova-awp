"""Beş tüfek (dosyada 0 Bozkır, 12 Kartal, 13 Fısıltı, 14 Şahin, 15 Kurt). Hepsi burada sıfırdan çizilir; hiçbir oyundan ya da paketten model alınmaz.
Kabza, tetik ve el kundağı eski tüfeğin yerindedir: ellerin parmak duruşları (el.bin) beşine de uyar.
Kullanım: python silah_tufek.py ../silah.bin ../silah2.bin ../silah2-ao.bin   (bpy gerekir). Sonra silah_resim.py çalıştırılır."""
import sys, json, struct, math
import numpy as np, bpy, bmesh
from mathutils import Vector
from mathutils.bvhtree import BVHTree
SADE = False
CEL, AHS, PLM = 0, 1, 2   # çelik, ceviz, polimer
class Model:
    def __init__(s): s.renk = []; s.p = [[], [], None]
    def r(s, hexx, kat):
        k = [hexx, kat]
        if k not in s.renk: s.renk.append(k)
        return s.renk.index(k)
    def koy(s, bm, m, no, yumusak=40):
        bmesh.ops.recalc_face_normals(bm, faces=bm.faces); bmesh.ops.triangulate(bm, faces=bm.faces); me = bpy.data.meshes.new('x'); bm.to_mesh(me); bm.free()
        for f in me.polygons: f.use_smooth = True
        me.set_sharp_from_angle(angle=math.radians(yumusak)); o = bpy.data.objects.new('x', me); bpy.context.collection.objects.link(o); w = o.modifiers.new('w', 'WEIGHTED_NORMAL'); w.keep_sharp = True; w.weight = 80
        e = o.evaluated_get(bpy.context.evaluated_depsgraph_get()).to_mesh(); N = e.corner_normals; T = []
        for f in e.polygons: T.append([(tuple(e.vertices[e.loops[l].vertex_index].co), tuple(N[l].vector)) for l in f.loop_indices])
        s.p[no].append((T, m)); bpy.data.objects.remove(o); bpy.data.meshes.remove(me)
    def yuv(s, bm, b, aci=25):
        if b <= 0: return
        bmesh.ops.recalc_face_normals(bm, faces=bm.faces); bm.normal_update()
        l = [e for e in bm.edges if len(e.link_faces) == 2 and math.degrees(e.calc_face_angle(0)) > aci]; bmesh.ops.bevel(bm, geom=l, offset=b, segments=1 if SADE else 3 if b > .0025 else 2, profile=.5, affect='EDGES', clamp_overlap=True)
    def ext(s, pr, w, m, b=.0015, no=0, x=0, w2=None):
        """Yandan çizim (z, y noktaları) x yönünde w kalınlığında; w2: alt kenarın kalınlığı"""
        bm = bmesh.new(); ys = [p[1] for p in pr]; lo, hi = min(ys), max(ys); k = lambda y: (w if w2 is None else w2 + (w - w2) * (y - lo) / (hi - lo + 1e-9)) / 2
        A = [bm.verts.new((x - k(y), y, z)) for z, y in pr]; B = [bm.verts.new((x + k(y), y, z)) for z, y in pr]; bm.faces.new(A); bm.faces.new(B[::-1]); n = len(pr)
        for i in range(n): bm.faces.new((A[i], B[i], B[(i + 1) % n], A[(i + 1) % n]))
        s.yuv(bm, b); s.koy(bm, m, no)
    def kutu(s, z0, z1, y0, y1, w, m, b=.0012, no=0, x=0): s.ext([(z0, y0), (z1, y0), (z1, y1), (z0, y1)], w, m, b, no, x)
    def boru(s, l, y, m, x=0, n=28, no=0, ic=0):
        """Dönel parça: l = [(z, yarıçap)...] önden arkaya; ic: önde oyuk yarıçapı"""
        n = 14 if SADE else n; bm = bmesh.new(); H = []
        if ic: l = [(l[0][0] + .012, ic), (l[0][0], ic)] + l
        for z, r in l: H.append([bm.verts.new((x + r * math.cos(2 * math.pi * i / n), y + r * math.sin(2 * math.pi * i / n), z)) for i in range(n)])
        for a, c in zip(H, H[1:]):
            for i in range(n): bm.faces.new((a[i], a[(i + 1) % n], c[(i + 1) % n], c[i]))
        bm.faces.new(H[0]); bm.faces.new(H[-1]); s.koy(bm, m, no, 35)
    def yan(s, x0, x1, y, z, r, m, n=20):
        n = 10 if SADE else n; bm = bmesh.new(); A, B = [[bm.verts.new((x, y + r * math.sin(2 * math.pi * i / n), z + r * math.cos(2 * math.pi * i / n))) for i in range(n)] for x in (x0, x1)]; bm.faces.new(A); bm.faces.new(B)
        for i in range(n): bm.faces.new((A[i], A[(i + 1) % n], B[(i + 1) % n], B[i]))
        s.koy(bm, m, 0, 35)
    def ray(s, z0, z1, y, m, w=.021, x=0):   # üst ray: taban ve dişler
        s.kutu(z0, z1, y, y + .004, w * .75, m, .0004, 0, x); d = .010; n = int((z1 - z0) / d)
        if SADE: return s.kutu(z0, z1, y + .003, y + .0085, w, m, 0, 0, x)
        for i in range(n): s.ext([(z0 + i * d, y + .003), (z0 + i * d + .0052, y + .003), (z0 + i * d + .0052, y + .0085), (z0 + i * d, y + .0085)], w, m, .0005, 0, x)
    def tetik(s, m): s.ext([(-.0675, .0395), (-.0575, .0395), (-.0565, .031), (-.0595, .023), (-.0655, .0185), (-.0672, .0205), (-.0632, .027), (-.0635, .033)], .0068, m, .0006)
    def koruma(s, m, z0=-.098, z1=-.034, y0=.0075, y1=.046):   # tetik korkuluğu: tetiğin çevresi açık kalır
        k = .0035; s.ext([(z0, y1), (z0, y0 + .006), (z0 + .007, y0), (z1 - .004, y0), (z1, y0 + .004), (z1, y0 + .004 + k), (z1 - .005, y0 + k), (z0 + .008, y0 + k), (z0 + k, y0 + .008), (z0 + k, y1)], .011, m, .0008)
    def civata(s, y, z, x, r, m): s.yan(x - .0008, x + .0012, y, z, r, m) if x > 0 else s.yan(x - .0012, x + .0008, y, z, r, m)
    def bitir(s):
        P = []
        for q in s.p:
            if not q: P.append(None); continue
            S = {}; L = []; I = []
            for T, m in q:
                for u in T:
                    t = []
                    for v, n in u:
                        k = (*(round(a * 20000) for a in v), *(max(-127, min(127, round(a * 127))) for a in n), m)
                        if k not in S: S[k] = len(L); L.append(k)
                        t.append(S[k])
                    if len(set(t)) == 3:
                        a, c, d = (np.array(L[i][:3], float) for i in t)
                        if np.linalg.norm(np.cross(c - a, d - a)) > 1: I += t
            assert len(L) < 65536; P.append((np.array(L), np.array(I).reshape(-1, 3)))
        return s.renk, P
def yay(z0, y0, z1, y1, eg, n=7):   # şarjör eğrisi: iki nokta arası, ortası eg kadar öne çıkık
    return [(z0 + (z1 - z0) * t - eg * 4 * t * (1 - t), y0 + (y1 - y0) * t) for t in (i / n for i in range(n + 1))]
def kabza(s, m, eg=.36, b=.0045, alt=-.062):   # tabanca kabzası: eski tüfeğinkiyle aynı yer ve kalınlık
    s.ext([(-.036, .052), (.013, .052), (.0145, .022), (.0215, -.012), (.031, -.040), (.036, alt), (.004, alt - .006), (-.001, -.042), (-.010, -.018), (-.021, .004), (-.031, .024)], .0225, m, b)

def bozkir():
    s = Model(); C1 = s.r(0x3f444a, CEL); K = s.r(0x24272b, CEL); C2 = s.r(0x565c62, CEL); A = s.r(0x74452a, AHS); A2 = s.r(0x643a23, AHS)
    s.ext([(-.232, .046), (-.10, .043), (.062, .043), (.070, .052), (.070, .083), (-.232, .083)], .0335, C1, .0018)                       # gövde sacı
    s.ext([(-.225, .080), (.066, .080), (.066, .092), (.058, .101), (.046, .1045), (-.215, .1045), (-.225, .098)], .031, C2, .0055)      # üst kapak
    for z in (-.17, -.135, -.10, -.065, -.03, .005): s.ext([(z, .083), (z + .004, .083), (z + .004, .1055), (z, .1055)], .0318, C1, .0012)
    s.kutu(-.112, -.02, .074, .0905, .0345, K, .001, 0, .0012)                                                                         # kurma kolu yatağı
    s.ext([(-.118, .052), (.012, .046), (.020, .050), (.020, .055), (-.05, .060), (-.118, .058)], .003, C2, .0007, 0, .0178)               # emniyet kolu
    s.kutu(-.165, -.105, .080, .087, .012, C2, .0015, 0, .0195)
    for y, z in ((.055, -.215), (.055, -.19), (.052, .045), (.066, .055)):
        for x in (-.0168, .0168): s.civata(y, z, x, .0028, C2)
    s.kutu(-.255, -.205, .086, .104, .030, C1, .002)                                                                                    # arpacık yatağı (gez)
    s.ext([(-.252, .102), (-.20, .102), (-.182, .1165), (-.188, .1185), (-.215, .112), (-.252, .110)], .014, K, .0008)
    s.ext([(-.392, .054), (-.36, .049), (-.29, .0485), (-.238, .050), (-.232, .056), (-.232, .0765), (-.392, .0765)], .041, A, .0085)     # el kundağı
    s.ext([(-.392, .0795), (-.236, .0795), (-.236, .108), (-.255, .1115), (-.375, .1095), (-.392, .102)], .034, A2, .0085)
    s.kutu(-.399, -.390, .052, .106, .036, C1, .002); s.kutu(-.236, -.229, .048, .108, .036, C1, .002)
    for z in (-.37, -.345, -.32): 
        for x in (-.0172, .0172): s.kutu(z, z + .014, .0855, .0905, .0016, K, .0004, 0, x)
    s.boru([(-.62, .0072), (-.60, .0072), (-.60, .0068), (-.38, .0072)], .0775, C1); s.boru([(-.452, .0092), (-.392, .0092)], .100, C1)     # namlu, gaz borusu
    s.ext([(-.476, .070), (-.444, .070), (-.444, .108), (-.452, .108), (-.476, .088)], .017, C1, .002)                                    # gaz bloğu
    s.boru([(-.644, .0098), (-.64, .0108), (-.612, .0108), (-.608, .0092), (-.602, .0092)], .0775, K, ic=.0045)                          # namlu ağzı
    s.ext([(-.592, .070), (-.562, .070), (-.562, .086), (-.570, .104), (-.584, .104), (-.592, .086)], .016, C1, .0018)                     # gez kulesi
    for x in (-.0068, .0068): s.ext([(-.584, .100), (-.570, .100), (-.572, .1265), (-.582, .1265)], .0026, C1, .0008, 0, x)
    s.boru([(-.5785, .0013), (-.5755, .0013)], .118, K); s.kutu(-.5785, -.5755, .100, .1185, .002, K, 0)
    s.boru([(-.606, .0022), (-.40, .0022)], .0655, C2, n=10)                                                                            # harbi
    s.tetik(C2); s.koruma(K, -.104, -.032, .0075, .046); s.ext([(-.118, .046), (-.104, .046), (-.104, .018), (-.110, .018)], .010, C1, .001)
    kabza(s, A, b=.0055)
    s.ext([(.064, .046), (.070, .080), (.10, .079), (.305, .066), (.312, .058), (.312, -.044), (.300, -.052), (.105, .036)], .034, A, .0085)   # dipçik
    s.ext([(.309, -.049), (.318, -.047), (.318, .062), (.309, .064)], .032, C1, .002); s.kutu(.062, .078, .046, .084, .030, C1, .002)
    on = yay(-.1935, .046, -.250, -.108, .019); ar = yay(-.1215, .046, -.186, -.138, .023)                                              # şarjör
    s.ext(on + ar[::-1], .0245, K, .003, 1)
    if not SADE:
        for i in range(1, 6):
            f = i / 6; a = on[i + 1]; c = ar[i + 1]
            s.ext([(a[0] + .006, a[1] - .001), (c[0] - .006, c[1] + .0005), (c[0] - .006, c[1] - .0035), (a[0] + .006, a[1] - .005)], .0268, C1, .0009, 1)
    s.ext([(on[-1][0] - .003, on[-1][1] + .002), (ar[-1][0] + .003, ar[-1][1] + .002), (ar[-1][0] + .001, ar[-1][1] - .006), (on[-1][0] - .005, on[-1][1] - .006)], .028, C1, .0015, 1)
    return s

def kartalgovde(s, G, G2, K, C2, P):   # iki kardeş tüfeğin ortak gövdesi
    s.ext([(-.222, .058), (-.216, .046), (-.205, .014), (-.118, .014), (-.114, .044), (-.028, .044), (.012, .040), (.046, .048), (.056, .062), (.056, .080), (-.222, .080)], .0305, G, .002)   # alt gövde, şarjör yuvası
    s.ext([(-.226, .076), (.056, .076), (.056, .104), (.046, .1095), (-.226, .1095)], .0315, G2, .0028)                                   # üst gövde
    s.ray(-.224, .046, .108, G2); s.kutu(-.142, -.072, .083, .0985, .033, K, .001, 0, .0006); s.kutu(-.138, -.076, .0855, .0965, .0342, C2, .0008, 0, .0006)
    s.ext([(-.070, .082), (-.058, .082), (-.052, .100), (-.070, .1015)], .006, G2, .0012, 0, .0165); s.yan(.012, .0215, .0905, -.052, .0062, G2); s.kutu(.030, .060, .0985, .1055, .034, K, .0014)   # kovan siperi, itme düğmesi, kurma kolu
    s.yan(.0148, .0172, .056, -.112, .0045, K); s.yan(-.0172, -.0148, .060, -.100, .006, K); s.ext([(-.034, .058), (-.010, .062), (-.010, .066), (-.034, .064)], .0026, K, .0006, 0, -.0162); s.civata(.062, .044, .0152, .003, C2); s.civata(.062, .044, -.0152, .003, C2); s.civata(.066, -.206, .0152, .003, C2); s.civata(.066, -.206, -.0152, .003, C2)
    s.kutu(-.198, -.126, .020, .040, .0318, G2, .002)
    s.tetik(C2); s.koruma(G, -.119, -.032, .0075, .046); kabza(s, P)
    if not SADE:
        for i in range(5): y = -.046 + i * .009; s.kutu(.001 + (.0) - i * .0022, .005 - i * .0022, y, y + .003, .0205, K, .0006)
    s.boru([(.056, .0132), (.215, .0132)], .080, K); s.boru([(.052, .0165), (.062, .0165)], .080, G)                                       # tampon borusu
    s.ext([(.112, .098), (.262, .098), (.272, .092), (.272, -.030), (.262, -.036), (.244, -.034), (.232, .010), (.190, .046), (.120, .056), (.112, .062)], .034, P, .006, 0, 0, .026)   # sürgülü dipçik
    s.ext([(.150, .060), (.225, .046), (.226, .054), (.150, .068)], .037, K, .0015); s.kutu(.270, .279, -.034, .095, .031, K, .003)
def sarjor(s, m, m2, alt, eg, n=4):
    on = yay(-.200, .046, -.216 - eg, alt, eg * .35); ar = yay(-.124, .046, -.138 - eg, alt - .012, eg * .35); s.ext(on + ar[::-1], .0225, m, .0022, 1)
    if not SADE:
        for i in range(n):
            f = (i + 1.6) / (n + 1); z = lambda L: L[min(7, int(f * 7))]; a, c = z(on), z(ar); s.ext([(a[0] + .008, a[1]), (c[0] - .008, c[1]), (c[0] - .008, c[1] - .004), (a[0] + .008, a[1] - .004)], .0246, m2, .0008, 1)
    s.ext([(on[-1][0] - .002, alt + .003), (ar[-1][0] + .003, alt - .009), (ar[-1][0] + .002, alt - .017), (on[-1][0] - .003, alt - .005)], .026, m2, .0015, 1)

def kartal():
    s = Model(); G = s.r(0x2c3034, CEL); G2 = s.r(0x33383d, CEL); K = s.r(0x17191c, CEL); C2 = s.r(0x70777d, CEL); P = s.r(0x22252a, PLM); P2 = s.r(0x2b2f34, PLM)
    kartalgovde(s, G, G2, K, C2, P)
    s.ext([(-.442, .054), (-.430, .0485), (-.238, .0485), (-.228, .054), (-.228, .106), (-.238, .1115), (-.430, .1115), (-.442, .106)], .046, G2, .0055)   # raylı el kundağı
    s.ray(-.440, -.230, .110, G2)
    for x in (-.0235, .0235):
        for i in range(0 if SADE else 9): s.kutu(-.430 + i * .0215, -.418 + i * .0215, .074, .086, .0035, P2, .0012, 0, x)
        s.kutu(-.436, -.234, .0695, .0725, .0028, K, .0005, 0, x); s.kutu(-.436, -.234, .0875, .0905, .0028, K, .0005, 0, x)
    s.boru([(-.226, .0245), (-.236, .0245)][::-1], .080, K)
    s.boru([(-.566, .0078), (-.44, .0078)], .080, G); s.boru([(-.603, .0088), (-.600, .0108), (-.566, .0108), (-.562, .0095), (-.558, .0095)], .080, K, ic=.0052)
    for i in range(0 if SADE else 5):
        a = math.pi * (i / 4); s.kutu(-.594, -.574, .080 + .0098 * math.sin(a) - .0011, .080 + .0098 * math.sin(a) + .0011, .0022, C2, .0004, 0, .0098 * math.cos(a))
    s.ext([(-.488, .070), (-.458, .070), (-.458, .092), (-.466, .112), (-.470, .134), (-.478, .134), (-.482, .112), (-.488, .092)], .015, G, .0018)   # üçgen arpacık
    s.boru([(-.4765, .0013), (-.4735, .0013)], .139, K); s.kutu(-.4765, -.4735, .13, .1395, .0022, K, 0)
    for x in (-.0062, .0062): s.ext([(-.480, .131), (-.468, .131), (-.470, .147), (-.478, .147)], .0024, G, .0007, 0, x)
    s.ext([(.000, .114), (.040, .114), (.040, .122), (.028, .124), (.024, .140), (.014, .140), (.010, .124), (.000, .122)], .019, K, .0014)   # gez
    sarjor(s, G, G2, -.112, .018)
    return s

def fisilti():
    s = Model(); G = s.r(0x3a3f3c, CEL); G2 = s.r(0x444a46, CEL); K = s.r(0x181a1c, CEL); C2 = s.r(0x737a7e, CEL); P = s.r(0x2a2d2b, PLM); P2 = s.r(0x353a36, PLM)
    kartalgovde(s, G, G2, K, C2, P)
    s.ext([(-.410, .058), (-.398, .049), (-.244, .0485), (-.230, .056), (-.230, .104), (-.244, .1115), (-.398, .1105), (-.410, .102)], .046, P2, .0125)   # yuvarlak polimer el kundağı
    for i in range(0 if SADE else 7):
        z = -.388 + i * .021
        for x in (-.0225, .0225): s.kutu(z, z + .009, .062, .098, .0026, P, .0009, 0, x)
    s.boru([(-.236, .0255), (-.226, .0255)], .080, K); s.kutu(-.414, -.406, .056, .104, .040, K, .003)
    s.boru([(-.470, .0085), (-.40, .0085)], .080, G); s.ext([(-.452, .070), (-.424, .070), (-.424, .092), (-.432, .112), (-.436, .134), (-.444, .134), (-.448, .112), (-.452, .092)], .015, G, .0018)
    s.boru([(-.4425, .0013), (-.4395, .0013)], .139, K); s.kutu(-.4425, -.4395, .13, .1395, .0022, K, 0)
    for x in (-.0062, .0062): s.ext([(-.446, .131), (-.434, .131), (-.436, .147), (-.444, .147)], .0024, G, .0007, 0, x)
    s.boru([(-.674, .0158), (-.671, .0178), (-.500, .0178), (-.496, .0165), (-.486, .0165), (-.482, .0125), (-.466, .0125)], .080, K, n=36, ic=.0058)   # susturucu
    for z in (-.655, -.52): s.boru([(z, .0184), (z + .004, .0184)], .080, G, n=36)
    s.ext([(.004, .114), (.034, .114), (.034, .120), (.027, .122), (.023, .137), (.014, .137), (.010, .122), (.004, .120)], .018, K, .0014)
    sarjor(s, G, G2, -.086, .010, 3)
    return s

def tup(s, z0, z1, y, r, m, k):   # içi boş dürbün gövdesi: içinden bakılır
    n = 18 if SADE else 40; bm = bmesh.new(); H = []
    for z, q in ((z0, r - k), (z0, r - .0006), (z0 + .0012, r), (z1 - .0012, r), (z1, r - .0006), (z1, r - k)): H.append([bm.verts.new((q * math.cos(2 * math.pi * i / n), y + q * math.sin(2 * math.pi * i / n), z)) for i in range(n)])
    H.append(H[0])
    for a, c in zip(H, H[1:]):
        for i in range(n): bm.faces.new((a[i], a[(i + 1) % n], c[(i + 1) % n], c[i]))
    s.koy(bm, m, 0, 35)
def durbun(s, y, z0, z1, m, m2, ayak):
    tup(s, z0 + .02, z1, y, .0235, m, .0022); tup(s, z0 - .006, z0 + .026, y, .0275, m, .0026); tup(s, z1 - .022, z1 + .004, y, .0245, m2, .0045)
    s.yan(-.0305, -.022, y, (z0 + z1) / 2, .0085, m2); s.boru([(0, 0)] and [((z0 + z1) / 2 - .008, .0075), ((z0 + z1) / 2 + .008, .0075)], y + .0255, m2)
    for z in (z0 + .026, z1 - .034): s.ext([(z, ayak), (z + .014, ayak), (z + .012, y - .0225), (z + .002, y - .0225)], .015, m, .0012)

def sahin():
    s = Model(); Y = s.r(0x4c5643, PLM); Y2 = s.r(0x59644e, PLM); G = s.r(0x33383c, CEL); K = s.r(0x17191c, CEL); C2 = s.r(0x70777d, CEL); P = s.r(0x24272a, PLM)
    s.ext([(-.150, .046), (-.128, .040), (-.026, .042), (.020, .030), (.060, .006), (.190, .000), (.262, -.034), (.276, -.030), (.276, .088), (.262, .100), (.080, .104), (-.150, .096)], .0385, Y, .0075)   # tek parça gövde
    s.ext([(.030, .052), (.050, .034), (.170, .030), (.182, .040), (.182, .070), (.030, .074)], .0405, Y2, .002); s.kutu(.028, .104, .083, .0965, .0402, K, .0012, 0, .0006); s.kutu(.034, .098, .0855, .094, .0412, C2, .0008, 0, .0006)
    s.kutu(.272, .283, -.032, .094, .033, P, .003); s.ext([(-.240, .092), (.10, .100), (.10, .110), (-.240, .1105)], .027, G, .003)                # üst gövde
    s.ext([(-.262, .060), (-.250, .0505), (-.150, .048), (-.140, .056), (-.140, .100), (-.262, .100)], .036, G, .004)
    s.boru([(-.56, .0078), (-.25, .0088)], .082, G); s.boru([(-.300, .0135), (-.255, .0135)], .082, G); s.boru([(-.40, .0062), (-.25, .0062)], .102, K)
    s.boru([(-.606, .0088), (-.603, .0108), (-.560, .0108), (-.556, .0092)], .082, K, ic=.0052)
    for z in (-.594, -.582, -.570): s.boru([(z, .0114), (z + .004, .0114)], .082, G)
    s.ext([(-.408, .052), (-.396, .0485), (-.244, .0485), (-.236, .054), (-.240, .070), (-.402, .070)], .040, Y, .007)                             # el kundağı
    s.ext([(-.392, .052), (-.366, .052), (-.374, -.024), (-.380, -.032), (-.394, -.032), (-.400, -.022)], .0255, Y, .008)                         # ön tutamak
    s.tetik(C2); s.ext([(-.138, .046), (-.136, .010), (-.104, -.050), (-.090, -.058), (-.020, -.066), (-.002, -.066), (-.002, -.058), (-.022, -.0585), (-.086, -.0505), (-.098, -.044), (-.128, .012), (-.128, .046)], .017, Y, .0024)   # boydan boya el koruması
    kabza(s, Y, b=.0055); s.yan(-.0235, .0235, .052, -.004, .0045, K)
    s.kutu(-.200, -.040, .108, .1135, .018, G, .001); durbun(s, .143, -.176, -.072, G, K, .110)
    on = yay(.074, .032, .056, -.128, .016); ar = yay(.146, .032, .128, -.142, .016); s.ext(on + ar[::-1], .0245, s.r(0x3a4037, PLM), .003, 1)      # arkadaki şarjör
    if not SADE:
        for i in range(2, 7): a, c = on[i], ar[i]; s.ext([(a[0] + .008, a[1]), (c[0] - .008, c[1]), (c[0] - .008, c[1] - .004), (a[0] + .008, a[1] - .004)], .0264, P, .0009, 1)
    s.ext([(.053, -.125), (.131, -.139), (.130, -.147), (.052, -.133)], .028, P, .0015, 1)
    return s

def kurt():
    s = Model(); G = s.r(0x2f3337, CEL); G2 = s.r(0x3b4046, CEL); K = s.r(0x16181b, CEL); C2 = s.r(0x70777d, CEL); P = s.r(0x25282c, PLM); P2 = s.r(0x30343a, PLM)
    s.ext([(-.230, .050), (-.208, .044), (-.205, .020), (-.118, .020), (-.114, .044), (.030, .042), (.068, .050), (.072, .062), (.072, .080), (-.230, .080)], .0325, P2, .003)   # alt gövde
    s.ext([(-.232, .077), (.072, .077), (.072, .102), (.058, .1115), (-.232, .1115)], .033, G2, .0038); s.ray(-.230, .050, .110, G)
    s.kutu(-.146, -.050, .083, .098, .0345, K, .001, 0, .0006); s.kutu(-.140, -.064, .086, .0955, .0356, C2, .0008, 0, .0006); s.kutu(-.060, -.030, .087, .094, .012, K, .0015, 0, .021)
    s.yan(-.0182, -.015, .058, -.020, .006, K); s.ext([(-.036, .056), (-.016, .056), (-.016, .060), (-.036, .0615)], .0026, K, .0006, 0, -.0172)
    for z in (-.216, .055):
        for x in (-.0162, .0162): s.civata(.064, z, x, .0032, C2)
    s.ext([(-.412, .062), (-.398, .0485), (-.242, .0485), (-.230, .054), (-.230, .1075), (-.398, .1075), (-.412, .098)], .044, P, .0075)          # el kundağı
    for i in range(0 if SADE else 5):
        z = -.388 + i * .029
        for x in (-.0215, .0215): s.ext([(z, .086), (z + .018, .086), (z + .014, .098), (z + .004, .098)], .0026, K, .0008, 0, x)
        s.kutu(z, z + .008, .0465, .052, .030, P2, .0014)
    s.boru([(-.52, .0078), (-.40, .0082)], .080, G); s.boru([(-.458, .0075), (-.40, .0075)], .100, G); s.ext([(-.470, .070), (-.444, .070), (-.444, .109), (-.456, .109), (-.470, .094)], .018, G, .002)
    s.boru([(-.578, .0090), (-.575, .0112), (-.520, .0112), (-.516, .0095)], .080, K, ic=.0052)
    for z in (-.566, -.553, -.540): s.boru([(z, .0118), (z + .0045, .0118)], .080, G)
    s.tetik(C2); s.koruma(P2, -.119, -.032, .0075, .046); kabza(s, P, b=.005)
    s.ext([(.068, .050), (.072, .094), (.262, .090), (.274, .082), (.274, -.040), (.264, -.046), (.240, -.036), (.212, .004), (.150, .034)], .030, P, .0065)   # katlanır dipçik
    for q in ([(.118, .050), (.196, .030), (.214, .014), (.232, .010), (.232, .066), (.118, .072)],): s.ext(q, .0322, K, .003); s.ext([(z + (.175 - z) * .12, y + (.046 - y) * .12) for z, y in q], .0332, P2, .002)
    s.kutu(.271, .281, -.044, .086, .031, K, .003); s.kutu(.066, .082, .048, .098, .031, G, .003)
    durbun(s, .147, -.176, -.072, G, K, .114)
    on = yay(-.200, .046, -.246, -.122, .014); ar = yay(-.124, .046, -.170, -.140, .016); s.ext(on + ar[::-1], .0235, s.r(0x3f4347, PLM), .0028, 1)
    if not SADE:
        for i in range(2, 7): a, c = on[i], ar[i]; s.ext([(a[0] + .007, a[1]), (c[0] - .007, c[1]), (c[0] - .007, c[1] - .0035), (a[0] + .007, a[1] - .0035)], .0254, P, .0009, 1)
    s.ext([(-.249, -.119), (-.167, -.137), (-.168, -.146), (-.251, -.128)], .0265, P, .0015, 1)
    return s

def oku(f):
    b = open(f, 'rb').read(); n = struct.unpack('<I', b[:4])[0]; H = json.loads(b[4:4 + n]); p = 4 + n; O = []
    for g in H:
        x = []
        for q in g['parca']:
            if not q: x.append(None); continue
            t = []
            for l in (q[0] * 6, q[0] * 3, q[0], q[1] * 6): t.append(b[p:p + l]); p += l + (-l % 4)
            x.append(t)
        O.append((g, x))
    return O
def yazdir(f, O):
    h = json.dumps([g for g, _ in O], separators=(',', ':')).encode(); h += b' ' * (-len(h) % 4); d = b''.join(t + b'\0' * (-len(t) % 4) for _, x in O for q in x if q for t in q); open(f, 'wb').write(struct.pack('<I', len(h)) + h + d)
def golge(P):   # silah_ao.py ile aynı hesap
    K = 72; z = 1 - (np.arange(K) + .5) / K; f = np.arange(K) * 2.399963; r = np.sqrt(1 - z * z); D = np.stack([r * np.cos(f), r * np.sin(f), z], 1); w = z / z.sum(); UZ = .055; L = [q for q in P if q]; V = np.concatenate([l[0][:, :3] / 20000 for l in L]); o = np.cumsum([0] + [len(l[0]) for l in L]); T = np.concatenate([l[1] + o[i] for i, l in enumerate(L)]); ag = BVHTree.FromPolygons(V.tolist(), T.tolist()); out = []
    for l, _ in L:
        for q, m in zip(l[:, :3] / 20000, l[:, 3:6] / 127):
            m = m / (np.linalg.norm(m) + 1e-9); t = np.cross(m, [0, 0, 1] if abs(m[2]) < .9 else [1, 0, 0]); t /= np.linalg.norm(t); u = np.cross(m, t); s = Vector(q + m * .0009); k = 0
            for d, c in zip(D @ np.stack([t, u, m]), w):
                h = ag.ray_cast(s, Vector(d), UZ)[3]
                if h is not None: k += c * (1 - h / UZ)
            out.append(1 - k)
    return (np.clip(out, 0, 1) * 255 + .5).astype('u1').tobytes()
if __name__ == '__main__':
    YAP = {0: bozkir, 12: kartal, 13: fisilti, 14: sahin, 15: kurt}; A, B = oku(sys.argv[1]), oku(sys.argv[2]); ao = open(sys.argv[3], 'rb').read(); G = []; p = 0
    for g, _ in B: n = sum(q[0] for q in g['parca'] if q); G.append(ao[p:p + n]); p += n
    for O in (A, B): O += [None] * (16 - len(O))
    G += [None] * (16 - len(G))
    for no, f in YAP.items():
        for O, sade in ((A, True), (B, False)):
            SADE = sade; renk, P = f().bitir(); O[no] = ({'renk': renk, 'parca': [None if q is None else [len(q[0]), len(q[1])] for q in P]}, [None if q is None else [q[0][:, :3].astype('<i2').tobytes(), q[0][:, 3:6].astype('i1').tobytes(), q[0][:, 6].astype('u1').tobytes(), q[1].astype('<u2').tobytes()] for q in P]); print(no, 'sade' if sade else 'ince', O[no][0]['parca'], flush=True)
        G[no] = golge(P)
    yazdir(sys.argv[1], A); yazdir(sys.argv[2], B); open(sys.argv[3], 'wb').write(b''.join(G))
