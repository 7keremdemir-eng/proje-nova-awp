"""bomba.bin üretir: kurma, imha, bip, gerilim ve patlama. Kaynak kayıtlar KAYNAK-SES.md'de (CC0); bip, son ton ve sönüş sentezdir.
Kullanım: python bomba_ses.py <mono 44,1 kHz wav klasörü> <çıktı klasörü>"""
import sys, os
import numpy as np
KL, CIK = sys.argv[1:3]
# kesme, düzey ve kodlama araçları ses.py ile ortaktır
_s = open(os.path.join(os.path.dirname(os.path.abspath(__file__)), 'ses.py'), encoding='utf8').read(); sys.argv = ['ses.py', KL, '', CIK]
exec(_s[:_s.index('# ---- Adım ----')]); exec(_s[_s.index('ST = [7'):_s.index("b = open(ESKI")])
H = 32000
def sn(t): return np.arange(int(t * R)) / R
def sar(x, giris, cikis):
    n, m = int(giris * R), int(cikis * R); x = x.copy(); x[:n] *= np.linspace(0, 1, n); x[-m:] *= np.cos(np.linspace(0, np.pi / 2, m)) ** 2; return x
def esit(x): return x / guc(x)
def don(x, n): return np.pad(x, (0, max(0, n - len(x))))[:n]
# küçük plastik kutunun rengi: hoparlörün kendi çınlaması kısa bir dizi yansıma olarak eklenir
kutu = rs.randn(int(.03 * R)) * np.exp(-sn(.03) / .006); kutu = suz(suz(kutu, 700, 'hp'), 6000, 'lp'); kutu /= np.sqrt((kutu ** 2).sum()); kutu[0] = 1.6
def piezo(f, boy, ek=0, k=1.0):
    """Gerçek aygıt gibi: kare dalgaya yakın, sert başlar, gövdesi çınlar. ek: yanına konan ikinci perde (oran)"""
    t = sn(boy + .05); w = f * k ** (t / boy); p = 2 * np.pi * np.cumsum(np.broadcast_to(w, t.shape)) / R; y = sum(np.sin(p * n) * a for n, a in ((1, 1), (2, .22), (3, .42), (5, .16)))
    if ek: y = y + .8 * sum(np.sin(p * ek * n) * a for n, a in ((1, 1), (3, .35)))
    z = np.minimum(1, t / .0025) * np.where(t < boy, 1, np.exp(-(t - boy) / .009)); return fftconvolve(y * z, kutu)[:len(t)]
tik = bas(kes(389707, .27, .36, hp=300))
def bip(f, boy, ek=0, dip=0):
    l = [(esit(piezo(f, boy, ek)), 0, 0), (esit(tik), 0, -15)]
    if dip: t = sn(.12); l.append((np.sin(2 * np.pi * (70 * t + 2.2 * (1 - np.exp(-t * 30)))) * np.exp(-t * 26), 0, dip))
    return kat(*l)
koy('bBipA', bip(1397, .075), 44100, -17); koy('bBipB', bip(1568, .07), 44100, -16.5); koy('bBipC', bip(1865, .062, 0, 3), 44100, -16); koy('bBipD', bip(2093, .048, 1.0595, 4), 44100, -15.5)
t = sn(.64); y = piezo(2093, .59, 1.0595, 1.55); y *= np.linspace(.55, 1, len(y)); koy('bSon', sar(y, .003, .006), 44100, -15)
# ---- Kurma ----
koy('bCirt', [kes(682729, .1, .62, hp=250), kes(682729, 1.14, 1.72, hp=250)], H, -20)
koy('bKapak', [bas(kes(764896, 2.4, 2.78, hp=90)), bas(kes(682729, 2.56, 2.95, hp=90))], H, -17)
koy('bTus', [bas(kes(389707, a, a + .11, hp=280)) for a in (.27, 1.0, 1.27, 2.29, 3.6)], H, -20)
koy('bSalter', [kat((bas(kes(764895, 2.06, 2.34, hp=90)), 0, 0), (esit(tik) * .05, .004, 0)), kat((perde(bas(kes(764895, 2.06, 2.34, hp=90)), 1.12), 0, 0), (esit(tik) * .05, .012, 0))], H, -15)
koy('bServo', sar(perde(kes(740247, .3, .72, hp=250), 1.25), .02, .06), H, -21)
mandal = kes(867650, 3.86, 4.45, hp=70); t = sn(.62); uyan = kat((esit(piezo(1047, .09)), 0, 0), (esit(piezo(1397, .09)), .13, 0), (esit(piezo(2093, .26)), .26, 1)); t2 = sn(.7); vur = np.sin(2 * np.pi * (44 * t2 + 1.6 * (1 - np.exp(-t2 * 22)))) * np.exp(-t2 * 7)
koy('bKilit', kat((esit(mandal), 0, 1), (vur, .19, 6), (esit(uyan), .46, -5)), H, -11)
koy('bBirak', kat((perde(bas(kes(764895, 2.06, 2.34, hp=90)), .84), 0, 0), (esit(kes(682729, 1.44, 1.7, hp=250)) * .02, .05, 0)), H, -18)
# ---- İmha ----
koy('bVida', [kat(*[(perde(bas(kes(371791, a, a + .13, hp=300)), 1.1 + .05 * q), q * .1, -2 * (q % 2)) for q, a in enumerate(l)]) for l in ((2.6, 3.0, 4.08, 4.5, 4.9), (5.74, 6.0, 6.64, 7.76, 8.65))], H, -20)
koy('bCek', [kes(594300, .0, .62, hp=200), bas(kes(432906, 1.42, 1.72, hp=150)), bas(kes(432906, 2.2, 2.55, hp=150))], H, -19); koy('bPense', [bas(kes(371791, a, a + .3, hp=300)) for a in (1.3, 4.06, 6.62)], H, -21)
makas = bas(kes(764897, 2.17, 2.5, hp=150)); kop = np.sin(2 * np.pi * 1320 * sn(.09)) * np.exp(-sn(.09) * 60) + .6 * np.sin(2 * np.pi * 3170 * sn(.09)) * np.exp(-sn(.09) * 90)
koy('bKes', [kat((esit(makas), 0, 0), (esit(bas(kes(800078, a, a + .1, hp=900))), .035, -3), (esit(kop), .037, -13)) for a in (.13, .58, 1.395)], H, -14)
koy('bArk', [bas(kes(784613, a, a + .34, hp=200)) for a in (.72, 1.86, 2.34, 4.16, 4.64)], H, -18)
t = sn(1.15); f = 95 + 1500 * np.exp(-t * 4.2); p = 2 * np.pi * np.cumsum(f) / R; dus = suz(sum(np.sin(p * n) / n for n in range(1, 7)) * np.exp(-t * 1.9), 3500, 'lp')
koy('bSonus', kat((esit(sar(dus, .004, .5)), 0, 0), (esit(kes(443465, 0, 1.4, hp=45, lp=5000)), 0, -4), (esit(bas(kes(764895, 2.06, 2.34, hp=90))), .02, -3)), H, -14)
# ---- Gerilim ---- kalp: iki vuruş; hafif doygunluk pes sesi telefon hoparlöründe de duyurur
k1 = bas(kes(877805, .29, .56, hp=30)); k = kat((esit(k1), 0, 0), (esit(perde(k1, 1.18)), .17, -5)); k = np.tanh(k * .9) + .35 * suz(np.tanh(k * 3), 160, 'hp'); koy('bKalp', suz(k, 900, 'lp'), 16000, -13)
def dongu(x, g):
    n = len(x) - g; u = np.sqrt(np.linspace(0, 1, g)); y = x[:n].copy(); y[:g] = y[:g] * u + x[n:n + g] * u[::-1]; return y
u = suz(suz(oku(641335)[R:int(3.6 * R)], 90, 'hp'), 5000, 'lp'); K['bUgultu0'] = (16000, u_ := dongu(esit(u), int(.4 * R)) * db(-20))
uz = suz(oku(476225), 28, 'hp'); t = sn(.9); ters = suz(rs.randn(len(t)), 2500, 'hp') * (t / t[-1]) ** 3; dav = esit(perde(uz[int(.05 * R):int(1.5 * R)], 1.6)); dav = sar(dav, .002, .5)
koy('bUyari', kat((dav, 0, 0), (dav, .24, 2), (sar(ters, .01, .03), .5, -14)), H, -13)
# ---- Patlama ---- gerçek patlayıcı çatlağı, göğse vuran dip, uzağa yuvarlanan gürleme, moloz
t = sn(2.0); sub = np.sin(2 * np.pi * np.cumsum(24 + 60 * np.exp(-t * 7)) / R) * np.exp(-t * 2.4) * np.minimum(1, t * 250); cat = suz(oku(609588), 30, 'hp')[:int(1.5 * R)]; fl = suz(oku(737326), 30, 'hp')[:int(2.2 * R)]; gur = perde(uz[:int(5.4 * R)], 1.35)
y = kat((esit(cat), 0, 0), (esit(perde(cat, .42)), .004, 3), (esit(perde(fl, .6)), .008, 0), (esit(sub), .002, 3), (esit(gur), .05, 1)); y = np.tanh(y * 1.3); o = kes(179341, .3, 3.6, hp=350, cikis=.6); y = don(kat((y, 0, 0), (esit(o), .45, -13)), int(4.0 * R)); koy('bPatla', sar(y, .0005, 2.4), H, -7)
yaz(CIK + '/bomba.bin', K)
