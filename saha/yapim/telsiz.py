"""telsiz-tr.bin ve telsiz-en.bin üretir. Sesler yapay konuşmadır: Supertonic 3 (Supertone Inc., OpenRAIL-M; ticari kullanım serbest, yapay ses olduğu belirtilir).
Her cümle telsiz süzgecinden geçer ve konuşma tanımayla (Whisper small, MIT) geri okunur; en anlaşılır deneme alınır. Kabul: benzerlik ≥ 0,93.
Kullanım: python telsiz.py uret <supertonic klasörü> <whisper klasörü> <wav klasörü> <tr|en> <ses no>   |   python telsiz.py paket <wav klasörü> <çıktı klasörü>
Ses 6: hücum, ses 8: savunma. Gerekli: sherpa-onnx, soundfile, numpy, scipy"""
import sys, os, re, json, struct
import numpy as np
from scipy.signal import butter, sosfilt, resample_poly
A = {'tr': {'kurA': ['Bomba A noktasına kuruldu.'], 'kurB': ['Bomba kuruldu, B alanında.'], 'on': ['On saniye kaldı!'], 'imha': ['Bomba çözüldü.'], 'kaz': ['Bu tur bizim. İyi iş.', 'Turu kazandık, iyi iş.'], 'kay': ['Turu kaybettik, toparlanın.'], 'dus': ['Bomba düştü!'], 'tek': ['Tek başına kaldın.'], 'git': ['Bombayı alana götürün.'], 'koru': ['Alanları koruyun.'], 'yirmi': ['Yirmi saniye kaldı.'], 'dev': ['Taraflar değişti.']},
     'en': {'kurA': ['Bomb planted at site A.'], 'kurB': ['Bomb planted at site B.'], 'on': ['Ten seconds to detonation!'], 'imha': ['Bomb defused.'], 'kaz': ['Round is ours, good work.'], 'kay': ['We lost the round. Regroup.'], 'dus': ['The bomb is down!'], 'tek': ['You are the last one standing.'], 'git': ['Take the bomb to a site.'], 'koru': ['Defend the sites.'], 'yirmi': ['Twenty seconds left!'], 'dev': ['Switching sides.']}}
RS = np.random.RandomState(3)
def suz(x, sr, lo, hi): return sosfilt(butter(4, [lo, hi], 'bp', fs=sr, output='sos'), x)
def telsiz(x, sr):
    x = resample_poly(x, 1, 2); sr //= 2; e = np.where(np.abs(x) > .02 * np.abs(x).max())[0]; x = x[max(0, e[0] - 200):e[-1] + 600]
    x = suz(x, sr, 320, 3300); env = np.sqrt(sosfilt(butter(1, 18, fs=sr, output='sos'), x ** 2).clip(1e-9)); x = x / (env + .12 * env.max()) ** .65; x /= np.abs(x).max(); x = suz(np.tanh(x * 2.4) * .8, sr, 300, 3500)
    n, m = int(.07 * sr), int(.12 * sr); h = suz(RS.randn(len(x) + n + m), sr, 500, 3400); h /= h.std(); g = np.full(len(h), .012); g[:n] = .05 * np.linspace(1, .4, n); g[-m:] = .11 * np.exp(-np.linspace(0, 3, m)); y = np.concatenate([np.zeros(n), x / np.sqrt((x ** 2).mean()) * .16, np.zeros(m)]) + h * g
    t = np.arange(int(.012 * sr)) / sr; tik = np.sin(2 * np.pi * 1500 * t) * np.exp(-t * 350) * .35; y[:len(t)] += tik; y[-m:-m + len(t)] += tik * .8; return (y / max(1, np.abs(y).max() / .97)).astype(np.float32), sr
def uret(D, W, C, dil, sid):
    import sherpa_onnx as so, soundfile as sf; from difflib import SequenceMatcher; D += '/'; W += '/small-'
    tts = so.OfflineTts(so.OfflineTtsConfig(model=so.OfflineTtsModelConfig(supertonic=so.OfflineTtsSupertonicModelConfig(duration_predictor=D + 'duration_predictor.int8.onnx', text_encoder=D + 'text_encoder.int8.onnx', vector_estimator=D + 'vector_estimator.int8.onnx', vocoder=D + 'vocoder.int8.onnx', tts_json=D + 'tts.json', unicode_indexer=D + 'unicode_indexer.bin', voice_style=D + 'voice.bin'), num_threads=2)))
    kulak = so.OfflineRecognizer.from_whisper(encoder=W + 'encoder.int8.onnx', decoder=W + 'decoder.int8.onnx', tokens=W + 'tokens.txt', language=dil, num_threads=2); sade = lambda t: re.sub(r'[^\w ]', '', t.replace('İ', 'i').lower()).strip(); SAY = {'10': 'on', '20': 'yirmi'} if dil == 'tr' else {'10': 'ten', '20': 'twenty'}
    for k, l in A[dil].items():
        en = (-1,)
        for t in l:
            for d in range(4):
                g = so.GenerationConfig(); g.sid = sid; g.num_steps = 12; g.speed = 1.06 + .04 * d; g.extra['lang'] = dil; a = tts.generate(t.replace(' A ', ' aa ').replace(' B ', ' be ') if dil == 'tr' else t, g); y, r = telsiz(np.array(a.samples, np.float32), a.sample_rate)
                s = kulak.create_stream(); s.accept_waveform(r, np.concatenate([np.zeros(r // 3, np.float32), y, np.zeros(r // 2, np.float32)])); kulak.decode_stream(s); u = s.result.text.strip(); b = SequenceMatcher(None, sade(t), re.sub(r'\b(10|20)\b', lambda m: SAY[m[1]], sade(u))).ratio()
                if b > en[0]: en = (b, u, y, r)
                if b > .97: break
            if en[0] > .97: break
        sf.write(f'{C}/{dil}{sid}_{k}.wav', en[2], en[3]); print(dil, sid, k, round(en[0], 2), en[1], flush=True)
def paket(C, O):
    import soundfile as sf; s = open(os.path.join(os.path.dirname(os.path.abspath(__file__)), 'ses.py'), encoding='utf8').read(); g = {'np': np, 'struct': struct, 'json': json, 'resample_poly': resample_poly, 'R': 44100}; exec(s[s.index('ST = [7'):s.index('b = open(ESKI')], g)
    for dil in A:
        K = {}
        for v, sid in (('H', 6), ('S', 8)):
            for k in A[dil]: x, r = sf.read(f'{C}/{dil}{sid}_{k}.wav', dtype='float64'); x = resample_poly(x, 2, 1); K['t' + v + k] = (12000, x * min(.12 / np.sqrt((x ** 2).mean()), .95 / np.abs(x).max()))
        g['yaz'](f'{O}/telsiz-{dil}.bin', K)
if __name__ == '__main__': uret(*sys.argv[2:6], int(sys.argv[6])) if sys.argv[1] == 'uret' else paket(*sys.argv[2:4])
