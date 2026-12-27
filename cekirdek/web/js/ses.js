const ADIM = [7, 8, 9, 10, 11, 12, 13, 14, 16, 17, 19, 21, 23, 25, 28, 31, 34, 37, 41, 45, 50, 55, 60, 66, 73, 80, 88, 97, 107, 118, 130, 143, 157, 173, 190, 209, 230, 253, 279, 307, 337, 371, 408, 449, 494, 544, 598, 658, 724, 796, 876, 963, 1060, 1166, 1282, 1411, 1552, 1707, 1878, 2066, 2272, 2499, 2749, 3024, 3327, 3660, 4026, 4428, 4871, 5358, 5894, 6484, 7132, 7845, 8630, 9493, 10442, 11487, 12635, 13899, 15289, 16818, 18500, 20350, 22385, 24623, 27086, 29794, 32767];
const SIRA = [-1, -1, -1, -1, 2, 4, 6, 8];
/** 4 bit IMA ADPCM çözücü */
export function coz(b, at, n) { const o = new Float32Array(n); let p = 0, i = 0; for (let k = 0; k < n; k++) {
    const x = b[at + (k >> 1)], c = k & 1 ? x >> 4 : x & 15, s = ADIM[i];
    let v = s >> 3;
    if (c & 4)
        v += s;
    if (c & 2)
        v += s >> 1;
    if (c & 1)
        v += s >> 2;
    p = Math.min(32767, Math.max(-32768, p + (c & 8 ? -v : v)));
    i = Math.min(88, Math.max(0, i + SIRA[c & 7]));
    o[k] = p / 32768;
} return o; }
const SES_HIZI = 343, EN_COK = 28;
export class Ses {
    url;
    ac = null;
    cikis;
    yanki;
    tur = new Map();
    son = new Map();
    calan = 0;
    solukT = 0;
    kalpT = 0;
    fis;
    duzey = 0.8;
    yukleniyor = false;
    kulak = [0, 1.6, 0];
    sagX = 1;
    sagZ = 0;
    constructor(url) {
        this.url = url;
    }
    get hazir() { return this.tur.size > 0 && this.ac?.state === 'running'; }
    /** Tarayıcı sesi ancak bir tıklamadan sonra açtırır; her tıklamada çağrılabilir. */
    uyan() { if (!this.ac) {
        try {
            this.kur();
        }
        catch (e) {
            console.warn('Ses açılamadı:', e);
            return;
        }
    } if (this.ac.state === 'suspended')
        void this.ac.resume(); if (!this.yukleniyor) {
        this.yukleniyor = true;
        this.yukle().catch((e) => { this.yukleniyor = false; console.warn('Sesler inmedi:', e); });
    } }
    duzeyVer(d) { this.duzey = d; if (this.ac)
        this.cikis.gain.value = d; }
    sus() { void this.ac?.suspend(); }
    kur() {
        const a = this.ac = new AudioContext({ latencyHint: 'interactive' });
        const s = a.createDynamicsCompressor();
        s.threshold.value = -14;
        s.ratio.value = 5;
        s.attack.value = 0.002;
        s.release.value = 0.12;
        const son = a.createGain();
        son.gain.value = 0.85;
        s.connect(son);
        son.connect(a.destination);
        this.cikis = a.createGain();
        this.cikis.gain.value = this.duzey;
        this.cikis.connect(s);
        // salon: 40 x 40 m'lik deneme salonunun ilk dönüşleri (duvar uzaklığı / ses hızı) ve sönen kuyruk
        const n = Math.floor(a.sampleRate * 1.1), ir = a.createBuffer(2, n, a.sampleRate);
        for (let k = 0; k < 2; k++) {
            const e = ir.getChannelData(k);
            let y = 0;
            for (let i = 0; i < n; i++) {
                const t = i / a.sampleRate;
                y += ((Math.random() * 2 - 1) - y) * Math.max(0.10, 0.55 - t * 0.5);
                e[i] = t < 0.02 ? 0 : y * 0.42 * Math.exp(-t / 0.24);
            }
            for (const [t, g] of (k ? [[0.043, 0.5], [0.081, 0.36], [0.127, 0.25]] : [[0.036, 0.5], [0.092, 0.34], [0.118, 0.27]])) {
                const i0 = Math.floor(t * a.sampleRate);
                for (let i = 0; i < 90; i++)
                    e[i0 + i] += g * (Math.random() * 2 - 1) * (1 - i / 90);
            }
        }
        const c = a.createConvolver();
        c.buffer = ir;
        this.yanki = a.createGain();
        this.yanki.gain.value = 0.42;
        this.yanki.connect(c);
        c.connect(this.cikis);
        this.fis = a.createBuffer(1, a.sampleRate, a.sampleRate);
        const d = this.fis.getChannelData(0);
        let y = 0;
        for (let i = 0; i < d.length; i++) {
            y += ((Math.random() * 2 - 1) - y) * 0.35;
            d[i] = y;
        }
    }
    async yukle() {
        const c = await fetch(this.url);
        if (!c.ok)
            throw new Error(`ses.bin: ${c.status}`);
        const b = new Uint8Array(await c.arrayBuffer());
        const n = new DataView(b.buffer).getUint32(0, true);
        const l = JSON.parse(new TextDecoder().decode(b.subarray(4, 4 + n)));
        for (const [ad, hz, boy, at] of l) {
            const t = this.ac.createBuffer(1, boy, hz);
            t.copyToChannel(coz(b, 4 + n + at, boy), 0);
            const k = ad.replace(/\d+$/, '');
            const v = this.tur.get(k);
            if (v)
                v.push(t);
            else
                this.tur.set(k, [t]);
            await new Promise(r => setTimeout(r));
        }
    }
    dinle(goz, yaw) { this.kulak = goz; this.sagX = -Math.cos(yaw); this.sagZ = Math.sin(yaw); }
    /** Kayıt çalar. yer verilirse uzaklıkla kısılır, boğuklaşır, ses hızıyla gecikir ve yönünden gelir. */
    cal(tur, g = 1, o = {}) {
        const a = this.ac, l = this.tur.get(tur);
        if (!a || !l || a.state !== 'running' || this.calan >= EN_COK)
            return;
        let i = Math.floor(Math.random() * l.length);
        if (l.length > 1 && i === this.son.get(tur))
            i = (i + 1) % l.length;
        this.son.set(tur, i);
        let kaz = g, pan = 0, kes = 20000, gec = o.gecik ?? 0;
        if (o.yer) {
            const dx = o.yer[0] - this.kulak[0], dy = o.yer[1] - this.kulak[1], dz = o.yer[2] - this.kulak[2];
            const u = Math.hypot(dx, dy, dz);
            kaz *= 1 / (1 + (u / 4) ** 1.35);
            pan = u > 0.3 ? (dx * this.sagX + dz * this.sagZ) / u * 0.85 : 0;
            kes = Math.max(1400, 20000 / (1 + u / 7));
            gec += u / SES_HIZI;
        }
        if (kaz < 0.004)
            return;
        const s = a.createBufferSource();
        s.buffer = l[i];
        s.playbackRate.value = (o.hiz ?? 1) * (0.97 + Math.random() * 0.06);
        const k = a.createGain();
        k.gain.value = kaz;
        const p = a.createStereoPanner();
        p.pan.value = pan;
        s.connect(k);
        if (kes < 19000) {
            const f = a.createBiquadFilter();
            f.type = 'lowpass';
            f.frequency.value = kes;
            k.connect(f);
            f.connect(p);
        }
        else
            k.connect(p);
        p.connect(this.cikis);
        if (o.yanki) {
            const y = a.createGain();
            y.gain.value = o.yanki;
            p.connect(y);
            y.connect(this.yanki);
        }
        this.calan++;
        s.onended = () => { this.calan--; p.disconnect(); };
        s.start(a.currentTime + gec);
    }
    /** Kısa, tiz tık: isabetin onayı. Gövde 1.9 kHz, baş 3.1 kHz, ölüm iki kademeli alçalan. Çatışma gürültüsünün (300-1500 Hz) üstünde kalır. */
    isabet(tur) {
        const a = this.ac;
        if (!a || a.state !== 'running')
            return;
        const t = a.currentTime;
        const vur = (f, z, g, sure) => { const o = a.createOscillator(), k = a.createGain(); o.type = 'triangle'; o.frequency.setValueAtTime(f * 1.25, t + z); o.frequency.exponentialRampToValueAtTime(f, t + z + 0.012); k.gain.setValueAtTime(0, t + z); k.gain.linearRampToValueAtTime(g, t + z + 0.0015); k.gain.exponentialRampToValueAtTime(0.0005, t + z + sure); o.connect(k); k.connect(this.cikis); o.onended = () => k.disconnect(); o.start(t + z); o.stop(t + z + sure + 0.01); };
        if (tur === 'govde') {
            vur(1900, 0, 0.20, 0.045);
            this.cal('et', 0.34, { yanki: 0.1 });
        }
        else if (tur === 'bas') {
            vur(3100, 0, 0.24, 0.07);
            vur(4650, 0, 0.09, 0.05);
            this.cal('migfer', 0.42, { yanki: 0.15 });
        }
        else {
            vur(1500, 0, 0.24, 0.07);
            vur(1000, 0.065, 0.24, 0.12);
            this.cal('et', 0.45, { hiz: 0.85, yanki: 0.15 });
        }
    }
    /** Çekirdeğin bu kareki olayları: [tür, kişi, x, y, z, şiddet]. Kişi 0 oyuncunun kendisi. */
    olaylar(o, n) {
        for (let i = 0; i < n; i++) {
            const k = i * 6, t = o[k], ben = o[k + 1] === 0, s = o[k + 5];
            const yer = [o[k + 2], o[k + 3], o[k + 4]];
            const y = ben ? {} : { yer };
            if (t === 1) {
                this.cal('tufek', ben ? 0.62 : 1.5, { ...y, yanki: 0.55 });
                if (!ben)
                    this.cal('tufekU', 0.5, { ...y, yanki: 0.3 });
                this.cal('kovan', ben ? 0.10 : 0.12, { ...y, gecik: 0.42 + Math.random() * 0.1 });
            }
            else if (t === 2) {
                this.cal(s > 0.7 ? 'kBeton' : 'yBeton', (ben ? 0.16 : 0.75) * (0.35 + 0.65 * s), { ...y, yanki: 0.18 });
                if (s > 0.6)
                    this.cal('kumas', ben ? 0.07 : 0.10, y);
            }
            else if (t === 3) {
                this.cal('cikA', ben ? 0.45 : 0.5, { ...y, gecik: 0.50 });
                this.cal('takA', ben ? 0.5 : 0.55, { ...y, gecik: 1.34 });
                this.cal('geriA', ben ? 0.42 : 0.5, { ...y, gecik: 1.80 });
                this.cal('ileriA', ben ? 0.45 : 0.5, { ...y, gecik: 1.98 });
            }
            else if (t === 4) {
                this.cal('olum', ben ? 0.45 : 0.6, { ...y, yanki: 0.2 });
                this.cal('dus', 0.5, { ...y, gecik: 0.62, yanki: 0.2 });
            }
            else if (t === 6) {
                this.cal('kumas', ben ? 0.35 : 0.5, { ...y, hiz: 0.7 });
                this.cal('inis', ben ? 0.22 : 0.4, y);
            }
        }
    }
    vuruldum() { this.cal('et', 0.6, { hiz: 0.9 }); this.cal('aci', 0.30, { gecik: 0.05 }); }
    bos() { this.cal('tetikBos', 0.5); }
    /** Oyuncunun kendi soluğu ve kalbi: yalnız zorlandığında duyulur, bedenin hesabını izler. */
    beden(dt, nabiz, soluk, can) {
        const a = this.ac;
        if (!a || a.state !== 'running')
            return;
        const zor = Math.min(1, Math.max(0, (soluk - 26) / 24));
        this.solukT += dt * soluk / 60 * 2;
        if (this.solukT >= 1) {
            this.solukT %= 1;
            if (zor > 0.02) {
                const al = Math.floor(a.currentTime * soluk / 30) % 2 === 0;
                const s = a.createBufferSource(), f = a.createBiquadFilter(), k = a.createGain(), t = a.currentTime, L = 30 / soluk;
                s.buffer = this.fis;
                f.type = 'bandpass';
                f.Q.value = 0.9;
                f.frequency.setValueAtTime(al ? 1500 : 900, t);
                f.frequency.linearRampToValueAtTime(al ? 2100 : 600, t + L);
                k.gain.setValueAtTime(0, t);
                k.gain.linearRampToValueAtTime(0.10 * zor, t + L * 0.35);
                k.gain.linearRampToValueAtTime(0, t + L * 0.95);
                s.connect(f);
                f.connect(k);
                k.connect(this.cikis);
                s.onended = () => k.disconnect();
                s.start(t, Math.random() * 0.2, L);
            }
        }
        const kalp = can > 0 && can < 40 ? (40 - can) / 40 : 0;
        this.kalpT += dt * nabiz / 60;
        if (this.kalpT >= 1) {
            this.kalpT %= 1;
            if (kalp > 0)
                for (const [z, f, g] of [[0, 58, 0.34], [0.16, 72, 0.2]]) {
                    const o = a.createOscillator(), k = a.createGain(), t = a.currentTime + z;
                    o.frequency.setValueAtTime(f, t);
                    o.frequency.exponentialRampToValueAtTime(f * 0.6, t + 0.12);
                    k.gain.setValueAtTime(0, t);
                    k.gain.linearRampToValueAtTime(g * (0.4 + 0.6 * kalp), t + 0.012);
                    k.gain.exponentialRampToValueAtTime(0.001, t + 0.14);
                    o.connect(k);
                    k.connect(this.cikis);
                    o.onended = () => k.disconnect();
                    o.start(t);
                    o.stop(t + 0.15);
                }
        }
    }
}
