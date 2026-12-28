import { glbOku, hizala, kemikle, sadelestir } from './glb.js';
import { ortamYap, ORT_DUZEY } from './ortam.js';
export const KADEME = { dusuk: { ornek: 1, golge: 1024, sac: false, ort: false, kumas: 0, olcek: 0.75, dpr: 1.25 }, orta: { ornek: 1, golge: 1536, sac: true, ort: true, kumas: 2, olcek: 0.85, dpr: 1.75 }, yuksek: { ornek: 4, golge: 4096, sac: true, ort: true, kumas: 6, olcek: 1, dpr: 2 } };
/** Ayrıntı eşikleri: bir metre ekranda kaç piksel. SIRA: önce kendi beden, sonra yakından uzağa. */
const ESIK = [420, 200, 100, 45], SIRA = [5, 0, 1, 2, 3, 4], SSIRA = [1, 0, 2, 3, 4];
const F = 'rgba16float', DR = 'depth24plus', SY = 'depth32float', YUVA = 6;
export function carp(a, b) { const o = new Float32Array(16); for (let c = 0; c < 4; c++)
    for (let r = 0; r < 4; r++) {
        let s = 0;
        for (let k = 0; k < 4; k++)
            s += a[k * 4 + r] * b[c * 4 + k];
        o[c * 4 + r] = s;
    } return o; }
const bir = (v) => { const l = Math.hypot(...v) || 1; return [v[0] / l, v[1] / l, v[2] / l]; }, cap = (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]], ic = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
function bakisM(g, sag, yuk, ile) { return new Float32Array([sag[0], yuk[0], -ile[0], 0, sag[1], yuk[1], -ile[1], 0, sag[2], yuk[2], -ile[2], 0, -ic(sag, g), -ic(yuk, g), ic(ile, g), 1]); }
/** insan.bin süzgecini yerinde geri alır (yapim/lod.mjs): köşeler sütun sütun farktan, dizinler en yüksek görülen işaretinden. */
export function suzgecCoz(v) {
    const hn = new DataView(v).getUint32(0, true), H = JSON.parse(new TextDecoder().decode(new Uint8Array(v, 4, hn)));
    if (!H.suz)
        return v;
    const B = H.kosebayt, n = H.kose, o = 4 + hn, u = new Uint8Array(v), s = u.slice(o, o + n * B);
    for (let b = 0; b < B; b++) {
        let e = 0, p = o + b;
        for (let i = b * n, son = i + n; i < son; i++, p += B) {
            e = e + s[i] & 255;
            u[p] = e;
        }
    }
    const ob = o + n * B, m = H.kademe.reduce((a, b) => a + b, 0), x = u.slice(ob, ob + m * 4), y = new Uint32Array(m);
    let e = 0;
    for (let i = 0; i < m; i++) {
        const z = (x[i] | x[m + i] << 8 | x[2 * m + i] << 16 | x[3 * m + i] << 24) >>> 0, d = e - ((z >>> 1) ^ -(z & 1));
        y[i] = d;
        if (d >= e)
            e = d + 1;
    }
    u.set(new Uint8Array(y.buffer), ob);
    return v;
}
export class Cizer {
    cv;
    m;
    ort;
    /** Kişinin donanım sınıfı (0-3, 4: yalın). Ağ paketinde taşınmaz: oyuncu numarasından çıkar. */
    sinif = () => 4;
    tarandi = false;
    /** Ekran kartı sıfırlanınca sayfanın ne yapacağı (ana.ts bir kez yeniler). */
    koptu = () => undefined;
    /** Ekran kartının adı (tarayıcı veriyorsa). */ kart = '';
    d;
    bag;
    fmt;
    ayar;
    en = 0;
    boy = 0;
    olcek = 1;
    gpuMs = { kumas: 0, golge: 0, ana: 0, son: 0, hepsi: 0 };
    cizilen = { kisi: 0, ucgen: 0, cagri: 0 };
    kamB;
    paletB;
    kisiB;
    kapB;
    kavB;
    listeB;
    gokB;
    parB;
    vb;
    ib;
    modelAl = () => Promise.reject(new Error('model yok'));
    taramaT;
    kutuB;
    kP;
    kN;
    bas;
    ibas;
    dokuKur = () => undefined;
    kutuN;
    p;
    hes;
    g;
    hedef = [];
    gor = {};
    golgeT;
    yuvalar = new Int32Array(YUVA).fill(-1);
    sonDt = 1 / 60;
    saat = 0;
    sorgu;
    sorguB;
    okuB = [];
    modul;
    L;
    dokular;
    ldr;
    ekEn = 0;
    ekBoy = 0;
    static async ac(cv, m, kok, ayar, ilerle) {
        if (!navigator.gpu)
            throw new Error('Bu tarayıcıda WebGPU yok. Güncel Chrome, Edge ya da Safari 26 ile aç.');
        const a = await navigator.gpu.requestAdapter({ powerPreference: 'high-performance' });
        if (!a)
            throw new Error('Ekran kartı WebGPU için uygun değil ya da tarayıcıda kapalı.');
        const zaman = a.features.has('timestamp-query');
        const d = await a.requestDevice({ requiredFeatures: zaman ? ['timestamp-query'] : [], requiredLimits: { maxStorageBuffersPerShaderStage: Math.min(a.limits.maxStorageBuffersPerShaderStage, 10) } });
        const metin = async (u) => { const r = await fetch(kok + u); if (!r.ok)
            throw new Error(u + ' inmedi'); return r.text(); };
        const veri = async () => { const r = await fetch(kok + 'insan.bin.gz'); if (!r.ok || !r.body)
            throw new Error('İnsan modeli inmedi'); const top = +(r.headers.get('content-length') ?? 4.9e6); let al = 0; const say = new TransformStream({ transform(p, c) { al += p.length; ilerle(Math.min(1, al / top)); c.enqueue(p); } }); const s = r.body.pipeThrough(say); const [b1, b2] = s.tee(); const ilk = (await b1.getReader().read()).value; /* bazı sunucular .gz'yi kendisi açar */ /* bazı sunucular .gz'yi kendisi açar */ return suzgecCoz(await new Response(ilk[0] === 0x1f && ilk[1] === 0x8b ? b2.pipeThrough(new DecompressionStream('gzip')) : b2).arrayBuffer()); };
        const resim = async (u) => createImageBitmap(await (await fetch(kok + u)).blob(), { colorSpaceConversion: 'none', premultiplyAlpha: 'none' });
        const dort = !matchMedia('(pointer: coarse)').matches && a.limits.maxTextureDimension2D >= 4096 ? '4' : ''; /* telefonda 2048, bilgisayarda 4096 */
        const ham = async (u) => { const r = await fetch(kok + u); if (!r.ok)
            throw new Error(u + ' inmedi'); return r.arrayBuffer(); };
        const [w1, w2, v, h1, h2, ...r] = await Promise.all([metin('human_realism.wgsl'), metin('sahne.wgsl'), veri(), ham('varliklar/studyo.hdr'), ham('varliklar/gok.hdr'), resim('deri.webp'), resim(`deri-n${dort}.webp`), resim('gozenek.webp'), resim('kiris.webp'), resim(`renk${dort}.webp`)]);
        d.pushErrorScope('validation');
        const modul = d.createShaderModule({ code: w1 + '\n' + w2 });
        const bi = await modul.getCompilationInfo();
        const ht = bi.messages.filter(x => x.type === 'error');
        if (ht.length)
            throw new Error('WGSL: ' + ht.map(x => `${x.lineNum}:${x.linePos} ${x.message}`).join('\n'));
        const c = new Cizer(cv, d, m, modul, v, r, [ortamYap(d, h1, 0.42, 40), ortamYap(d, h2, 0.62, 24, [0.21, 0.195, 0.17])], ayar, zaman);
        c.modelAl = veri;
        c.kart = [a.info?.vendor, a.info?.architecture, a.info?.description].filter(Boolean).join(' ');
        const e = await d.popErrorScope();
        if (e)
            throw new Error('WebGPU: ' + e.message);
        void d.lost.then(x => { if (x.reason === 'destroyed')
            return; /* sayfa kapanıyor, kopma değil */ /* sayfa kapanıyor, kopma değil */ console.error('Ekran kartı bağlantısı koptu:', x.reason, x.message); c.koptu(); });
        d.addEventListener('uncapturederror', x => console.error('WebGPU:', x.error.message));
        return c;
    }
    taramaYap(w, h) { return this.d.createTexture({ size: [w, h], format: 'rgba8unorm', mipLevelCount: 1 + Math.floor(Math.log2(Math.max(w, h))), usage: GPUTextureUsage.TEXTURE_BINDING | GPUTextureUsage.COPY_DST | GPUTextureUsage.RENDER_ATTACHMENT }); }
    /** Dışarıdan insan taraması (.glb): hizalar, 77 kemiğe ve mimiklere bağlar, üç kademeye sadeleştirir, kendi derimizin yerine koyar. renk: dosyada fotoğraf yoksa ayrı görüntü. */
    async tarama(b, renk) {
        const a = await glbOku(b, async () => (await import(new URL('./meshopt_decoder.js', import.meta.url).href)).MeshoptDecoder);
        const v = await this.modelAl(), hn = new DataView(v).getUint32(0, true), H = JSON.parse(new TextDecoder().decode(new Uint8Array(v, 4, hn))), B = H.kosebayt, kb = H.kose * B, kose = new Uint8Array(v, 4 + hn, kb);
        const u = hizala(a, kose, B), yeni = kemikle(a, kose, B), L = await sadelestir(a, (await import(new URL('./meshopt_simplifier.js', import.meta.url).href)).MeshoptSimplifier);
        const dv = new DataView(v, 4 + hn, kb), gizli = new Uint8Array(H.kose);
        for (let i = 0; i < H.kose; i++)
            gizli[i] = kose[i * B + 28] === 0 && (u.tamBeden || dv.getFloat32(i * B + 4, true) > u.alt + 0.012 && Math.abs(dv.getFloat32(i * B, true)) < 0.13) ? 1 : 0;
        let o = 4 + hn + kb;
        const li = H.kademe.map((n0, k) => { const hep = new Uint32Array(v.slice(o, o + n0 * 4)); o += n0 * 4; const x = Uint32Array.from(H.sinif[4][k].flatMap(([a, c]) => [...hep.subarray(a, a + c)])), n = x.length; const t = k < 5 ? L[[0, 1, 1, 2, 2][k]] : new Uint32Array(0), y = new Uint32Array(n + t.length); let m = 0; for (let i = 0; i < n; i += 3) {
            if (k < 5 && gizli[x[i]] && gizli[x[i + 1]] && gizli[x[i + 2]])
                continue;
            y[m++] = x[i];
            y[m++] = x[i + 1];
            y[m++] = x[i + 2];
        } for (let i = 0; i < t.length; i++)
            y[m++] = t[i] + H.kose; return y.subarray(0, m); });
        const d = this.d, U = GPUBufferUsage, vb = d.createBuffer({ size: kb + yeni.length, usage: U.VERTEX | U.COPY_DST }), ib = d.createBuffer({ size: li.reduce((t, x) => t + x.byteLength, 0), usage: U.INDEX | U.COPY_DST });
        d.queue.writeBuffer(vb, 0, kose);
        d.queue.writeBuffer(vb, kb, yeni);
        let it = 0;
        this.ibas = li.map(x => { d.queue.writeBuffer(ib, it * 4, x); const e = it; it += x.length; return e; });
        this.bas.kademe = li.map(x => x.length);
        this.bas.sinif = SSIRA.map(() => li.map(x => [[0, x.length, 0]]));
        this.tarandi = true;
        this.vb.destroy();
        this.ib.destroy();
        this.vb = vb;
        this.ib = ib;
        const g = renk ?? (a.renk ? new Blob([a.renk.bayt], { type: a.renk.tur }) : null);
        if (g) {
            const r = await createImageBitmap(g, { colorSpaceConversion: 'none', premultiplyAlpha: 'none', imageOrientation: renk ? 'flipY' : 'none' }); /* ayrı verilen fotoğrafta dikey eksen aşağıdan başlar, dosya içindekinde yukarıdan (glTF) */
            this.taramaT = this.taramaYap(r.width, r.height);
            d.queue.copyExternalImageToTexture({ source: r }, { texture: this.taramaT }, [r.width, r.height]);
        }
        else
            d.queue.writeTexture({ texture: this.taramaT }, new Uint8Array([201, 158, 140, 255]), {}, [1, 1]);
        this.mip([this.taramaT]);
        this.dokuKur();
        return { ...u, ucgen: L.map(x => x.length / 3) };
    }
    ortDoku(w, h) { const t = this.d.createTexture({ size: [w, h], format: 'rgba16float', usage: GPUTextureUsage.RENDER_ATTACHMENT | GPUTextureUsage.TEXTURE_BINDING }); this.hedef.push(t); return t.createView(); }
    constructor(cv, d, m, modul, v, res, ort, ayar, zaman) {
        this.cv = cv;
        this.m = m;
        this.ort = ort;
        this.d = d;
        this.modul = modul;
        this.ayar = ayar;
        this.bag = cv.getContext('webgpu');
        this.fmt = navigator.gpu.getPreferredCanvasFormat();
        this.bag.configure({ device: d, format: this.fmt, alphaMode: 'opaque' });
        const hn = new DataView(v).getUint32(0, true);
        const H = this.bas = JSON.parse(new TextDecoder().decode(new Uint8Array(v, 4, hn)));
        let o = 4 + hn;
        const U = GPUBufferUsage;
        const yap = (n, u) => d.createBuffer({ size: Math.max(16, Math.ceil(n / 4) * 4), usage: u | U.COPY_DST });
        const koy = (n, u) => { const b = yap(n, u); d.queue.writeBuffer(b, 0, v, o, n); o += n; return b; };
        this.vb = koy(H.kose * H.kosebayt, U.VERTEX);
        let it = 0;
        this.ibas = H.kademe.map(x => { const b = it; it += x; return b; });
        this.ib = koy(it * 4, U.INDEX);
        const mor = koy(H.morbayt, U.STORAGE);
        const nok = koy(H.kumbayt, U.STORAGE);
        this.kamB = yap(416, U.UNIFORM);
        this.gokB = yap(48, U.UNIFORM);
        this.parB = yap(96, U.UNIFORM);
        this.paletB = yap(m.EN * m.paletB, U.STORAGE);
        this.kisiB = yap(m.EN * m.kisiB, U.STORAGE);
        this.kapB = yap(m.EN * 512, U.STORAGE);
        this.kavB = yap(m.EN * 96, U.STORAGE);
        this.listeB = yap(m.EN * 4 * 4, U.STORAGE);
        const kt = m.kutular();
        this.kutuN = kt.length / 6;
        const kt2 = new Float32Array(kt.length + 6);
        kt2.set(kt);
        kt2.set([-26, -0.5, -26, 26, 0, 26], kt.length);
        this.kutuB = yap(kt2.byteLength, U.STORAGE);
        d.queue.writeBuffer(this.kutuB, 0, kt2);
        const kb = H.kumas * YUVA * 16;
        this.kP = [yap(kb, U.STORAGE), yap(kb, U.STORAGE)];
        this.kN = yap(kb, U.STORAGE);
        const eski = yap(kb, U.STORAGE), hed = yap(kb, U.STORAGE);
        this.dokular = res.map(r => { const n = 1 + Math.floor(Math.log2(r.width)); const t = d.createTexture({ size: [r.width, r.height], format: 'rgba8unorm', mipLevelCount: n, usage: GPUTextureUsage.TEXTURE_BINDING | GPUTextureUsage.COPY_DST | GPUTextureUsage.RENDER_ATTACHMENT }); d.queue.copyExternalImageToTexture({ source: r }, { texture: t }, [r.width, r.height]); return t; });
        this.pisir(modul);
        this.mip();
        const V = GPUShaderStage.VERTEX, R = GPUShaderStage.FRAGMENT, X = GPUShaderStage.COMPUTE;
        const B = (l, ek = []) => d.createBindGroupLayout({ entries: [...l.map(([binding, visibility, type]) => ({ binding, visibility, buffer: { type } })), ...ek] });
        this.L = { kisi: B([[0, V | R, 'uniform'], [1, V, 'read-only-storage'], [2, V | R, 'read-only-storage'], [3, V, 'read-only-storage'], [4, V, 'read-only-storage'], [5, V, 'read-only-storage'], [6, V, 'read-only-storage'], [7, V, 'read-only-storage']]), doku: B([], [{ binding: 0, visibility: R, sampler: {} }, ...[1, 2, 3].map(binding => ({ binding, visibility: R, texture: {} })), { binding: 4, visibility: R, texture: { sampleType: 'depth' } }, { binding: 5, visibility: R, sampler: { type: 'comparison' } }, ...[6, 7, 8, 9, 10, 11].map(binding => ({ binding, visibility: R, texture: {} }))]),
            sahne: B([[0, V | R, 'uniform'], [2, V, 'read-only-storage'], [7, V, 'read-only-storage'], [11, V | R, 'read-only-storage'], [12, R, 'uniform']]), son: B([[0, R, 'uniform']], [{ binding: 8, visibility: R, texture: {} }, { binding: 9, visibility: R, texture: {} }, { binding: 10, visibility: R, sampler: {} }, { binding: 13, visibility: R, texture: {} }, { binding: 14, visibility: R, texture: {} }]),
            hes: B([[20, X, 'uniform'], [21, X, 'read-only-storage'], [22, X, 'read-only-storage'], [23, X, 'read-only-storage'], [24, X, 'storage'], [25, X, 'storage'], [26, X, 'storage'], [27, X, 'storage']]), nor: B([[20, X, 'uniform'], [23, X, 'read-only-storage'], [26, X, 'storage'], [28, X, 'storage']]) };
        const bg = (l, e) => d.createBindGroup({ layout: l, entries: e.map(([binding, buffer]) => ({ binding, resource: { buffer } })) });
        const hb = (a) => [[20, this.parB], [21, this.paletB], [22, this.kapB], [23, nok], [24, hed], [25, eski], [26, this.kP[a]], [27, this.kP[1 - a]]];
        this.g = { kisi: bg(this.L['kisi'], [[0, this.kamB], [1, this.paletB], [2, this.kisiB], [3, this.kavB], [4, mor], [5, this.kP[0]], [6, this.kN], [7, this.listeB]]), sahne: bg(this.L['sahne'], [[0, this.kamB], [2, this.kisiB], [7, this.listeB], [11, this.kutuB], [12, this.gokB]]), h0: bg(this.L['hes'], hb(0)), h1: bg(this.L['hes'], hb(1)), nor: bg(this.L['nor'], [[20, this.parB], [23, nok], [26, this.kP[0]], [28, this.kN]]) };
        const hp = (e, l) => d.createComputePipeline({ layout: d.createPipelineLayout({ bindGroupLayouts: [this.L[l]] }), compute: { module: modul, entryPoint: e } });
        this.hes = { ilerlet: hp('kumas_ilerlet', 'hes'), coz: hp('kumas_coz', 'hes'), normal: hp('kumas_normal', 'nor') };
        this.taramaT = this.taramaYap(1, 1);
        this.sorgu = zaman ? d.createQuerySet({ type: 'timestamp', count: 8 }) : null;
        this.sorguB = zaman ? d.createBuffer({ size: 64, usage: U.QUERY_RESOLVE | U.COPY_SRC }) : null;
        if (zaman)
            for (let i = 0; i < 3; i++)
                this.okuB.push({ b: d.createBuffer({ size: 64, usage: U.MAP_READ | U.COPY_DST }), bos: true });
        this.boruKur();
    }
    /** Beton ve yer gölgesi dokularını bir kez çizer; sonra her karede yalnız okunur. */
    pisir(M) {
        const d = this.d;
        const e = d.createCommandEncoder();
        for (const [n, f] of [[2048, 'fs_zem'], [1024, 'fs_yerao']]) {
            const t = d.createTexture({ size: [n, n], format: 'rgba8unorm', mipLevelCount: 1 + Math.log2(n), usage: GPUTextureUsage.TEXTURE_BINDING | GPUTextureUsage.RENDER_ATTACHMENT });
            this.dokular.push(t);
            const p = d.createRenderPipeline({ layout: 'auto', vertex: { module: M, entryPoint: 'vs_tam' }, fragment: { module: M, entryPoint: f, targets: [{ format: 'rgba8unorm' }] } });
            const r = e.beginRenderPass({ colorAttachments: [{ view: t.createView({ mipLevelCount: 1 }), loadOp: 'clear', storeOp: 'store' }] });
            r.setPipeline(p);
            if (f === 'fs_yerao')
                r.setBindGroup(0, d.createBindGroup({ layout: p.getBindGroupLayout(0), entries: [{ binding: 11, resource: { buffer: this.kutuB } }] }));
            r.draw(3);
            r.end();
        }
        d.queue.submit([e.finish()]);
    }
    /** Doku küçültmeleri: her düzey bir öncekinin kutu süzgeci. */
    mip(l = this.dokular) {
        const d = this.d;
        const m = d.createShaderModule({ code: `@group(0) @binding(0) var t: texture_2d<f32>; @group(0) @binding(1) var s: sampler; struct O { @builtin(position) c: vec4f, @location(0) u: vec2f } @vertex fn v(@builtin(vertex_index) i: u32) -> O { let u = vec2f(f32((i << 1u) & 2u), f32(i & 2u)); return O(vec4f(u * vec2f(2.0, -2.0) + vec2f(-1.0, 1.0), 0.0, 1.0), u); } @fragment fn f(o: O) -> @location(0) vec4f { return textureSampleLevel(t, s, o.u, 0.0); }` });
        const p = d.createRenderPipeline({ layout: 'auto', vertex: { module: m }, fragment: { module: m, targets: [{ format: 'rgba8unorm' }] } });
        const s = d.createSampler({ minFilter: 'linear', magFilter: 'linear' });
        const e = d.createCommandEncoder();
        for (const t of l)
            for (let i = 1; i < t.mipLevelCount; i++) {
                const r = e.beginRenderPass({ colorAttachments: [{ view: t.createView({ baseMipLevel: i, mipLevelCount: 1 }), loadOp: 'clear', storeOp: 'store' }] });
                r.setPipeline(p);
                r.setBindGroup(0, d.createBindGroup({ layout: p.getBindGroupLayout(0), entries: [{ binding: 0, resource: t.createView({ baseMipLevel: i - 1, mipLevelCount: 1 }) }, { binding: 1, resource: s }] }));
                r.draw(3);
                r.end();
            }
        d.queue.submit([e.finish()]);
    }
    tarif(n) {
        const d = this.d, M = this.modul;
        const yer = (...l) => d.createPipelineLayout({ bindGroupLayouts: l.map(x => this.L[x]) });
        const vb = { arrayStride: this.bas.kosebayt, attributes: [[0, 0, 'float32x3'], [1, 12, 'snorm8x4'], [2, 16, 'unorm16x2'], [3, 20, 'uint8x4'], [4, 24, 'unorm8x4'], [5, 28, 'uint8x4'], [6, 32, 'uint32'], [7, 36, 'sint32']].map(([l, o, f]) => ({ shaderLocation: l, offset: o, format: f })) };
        const iki = [{ format: F }, { format: F }, { format: 'rgba8unorm' }];
        const ek = { color: { srcFactor: 'one', dstFactor: 'one' }, alpha: { srcFactor: 'zero', dstFactor: 'one' } };
        const ana = (l, v, f, k, ds, t = iki, cull = 'none', yum = 0, don = 0) => ({ layout: l, vertex: { module: M, entryPoint: v, buffers: k, ...(v === 'vs' ? { constants: { KARISIM: this.bas.mor } } : {}) }, fragment: { module: M, entryPoint: f, targets: t, constants: { KENAR: n > 1 ? 0 : 1, YUMUSAK: yum, DONANIM: don } }, primitive: { cullMode: cull }, depthStencil: { format: DR, depthWriteEnabled: true, depthCompare: 'less', ...ds }, multisample: { count: n } });
        const golge = (l, v, k) => ({ layout: l, vertex: { module: M, entryPoint: v, buffers: k, ...(v === 'vs_golge' ? { constants: { KARISIM: this.bas.mor } } : {}) }, primitive: { cullMode: 'none' }, depthStencil: { format: SY, depthWriteEnabled: true, depthCompare: 'less', depthBias: 2, depthBiasSlopeScale: 2.2 } });
        const tam = (f, fm, constants) => ({ layout: yer('son'), vertex: { module: M, entryPoint: 'vs_tam' }, fragment: { module: M, entryPoint: f, targets: [{ format: fm }], ...(constants ? { constants } : {}) } });
        return { kisi: ana(yer('kisi', 'doku'), 'vs', n > 1 ? 'fs4' : 'fs', [vb], {}), kisiI: ana(yer('kisi', 'doku'), 'vs', n > 1 ? 'fs4' : 'fs', [vb], {}, iki, 'none', n > 1 ? 1 : 0), don: ana(yer('kisi', 'doku'), 'vs', 'fsD', [vb], {}, iki, 'back', 0, 1), donI: ana(yer('kisi', 'doku'), 'vs', 'fsD', [vb], {}, iki, 'back', n > 1 ? 1 : 0, 1), kutu: ana(yer('sahne', 'doku'), 'vs_kutu', 'fs_kutu', [], {}), gok: ana(yer('sahne', 'doku'), 'vs_gok', 'fs_gok', [], { depthWriteEnabled: false, depthCompare: 'less-equal' }, iki, 'none', n > 1 ? 1 : 0), alev: ana(yer('sahne', 'doku'), 'vs_alev', 'fs_alev', [], { depthWriteEnabled: false }, [{ format: F, blend: ek }, { format: F, blend: ek }, { format: 'rgba8unorm', writeMask: 0 }]), kisiG: golge(yer('kisi'), 'vs_golge', [vb]), donG: golge(yer('kisi'), 'vs_golge', [vb]), kutuG: golge(yer('sahne'), 'vs_kutu_golge', []), sx: tam('fs_sacx', F), sy: tam('fs_sacy', F), ort: tam('fs_ort', F), son: tam('fs_son', 'rgba8unorm'), ekran: tam('fs_ekran', this.fmt, { KENAR: n > 1 ? 0 : 1 }) };
    }
    boruKur() { const t = this.tarif(this.ayar.ornek); this.p = {}; for (const k of Object.keys(t))
        this.p[k] = this.d.createRenderPipeline(t[k]); this.baglar(); }
    baglar() {
        const d = this.d;
        this.golgeT?.destroy();
        this.golgeT = d.createTexture({ size: [this.ayar.golge, this.ayar.golge], format: SY, usage: GPUTextureUsage.RENDER_ATTACHMENT | GPUTextureUsage.TEXTURE_BINDING });
        const s = d.createSampler({ minFilter: 'linear', magFilter: 'linear', mipmapFilter: 'linear', addressModeU: 'repeat', addressModeV: 'repeat', maxAnisotropy: 8 });
        this.dokuKur = () => this.ort.forEach((ot, k) => { this.g['doku' + k] = d.createBindGroup({ layout: this.L['doku'], entries: [{ binding: 11, resource: this.taramaT.createView() }, { binding: 0, resource: s }, ...this.dokular.map((t, i) => ({ binding: [1, 2, 3, 8, 9, 6, 7][i], resource: t.createView() })), { binding: 10, resource: ot.doku.createView() }, { binding: 4, resource: this.golgeT.createView() }, { binding: 5, resource: d.createSampler({ compare: 'less', minFilter: 'linear', magFilter: 'linear' }) }] }); });
        this.dokuKur();
        this.en = 0;
    }
    /** Kademe değişimi: programlar arka planda derlenir, hazır olunca tek karede geçilir; o ana dek eski kademe çizer. */
    async ayarla(a) { const no = ++this.gecis; const t = this.tarif(a.ornek), p = {}; try {
        await Promise.all(Object.keys(t).map(async (k) => { p[k] = await this.d.createRenderPipelineAsync(t[k]); }));
    }
    catch {
        for (const k of Object.keys(t))
            p[k] = this.d.createRenderPipeline(t[k]); /* arka planda olmadıysa hemen kur */
    } if (no !== this.gecis)
        return; this.ayar = a; this.p = p; this.gpuMs.hepsi = 0; this.baglar(); }
    gecis = 0;
    boyut() {
        const z = Math.min(devicePixelRatio, this.ayar.dpr), k = this.ayar.olcek * this.olcek;
        const ew = Math.max(16, Math.round(this.cv.clientWidth * z)), eh = Math.max(16, Math.round(this.cv.clientHeight * z));
        if (ew !== this.ekEn || eh !== this.ekBoy) {
            this.ekEn = this.cv.width = ew;
            this.ekBoy = this.cv.height = eh;
        }
        const w = Math.max(16, Math.round(ew * k)), h = Math.max(16, Math.round(eh * k));
        if (w === this.en && h === this.boy)
            return;
        this.en = w;
        this.boy = h;
        for (const t of this.hedef)
            t.destroy();
        this.hedef = [];
        const d = this.d, n = this.ayar.ornek;
        const yap = (f, s, u) => { const t = d.createTexture({ size: [w, h], format: f, sampleCount: s, usage: GPUTextureUsage.RENDER_ATTACHMENT | u }); this.hedef.push(t); return t.createView(); };
        const T = GPUTextureUsage.TEXTURE_BINDING;
        this.gor = { yay: yap(F, 1, T), oz: yap(F, 1, T), alb: yap('rgba8unorm', 1, T), ort: this.ortDoku(Math.max(1, w >> 1), Math.max(1, h >> 1)), bos: this.ortDoku(1, 1), a: yap(F, 1, T), b: yap(F, 1, T), z: yap(DR, n, 0) };
        if (n > 1) {
            this.gor['yayM'] = yap(F, n, 0);
            this.gor['ozM'] = yap(F, n, 0);
            this.gor['albM'] = yap('rgba8unorm', n, 0);
        }
        const s = d.createSampler({ minFilter: 'linear', magFilter: 'linear' });
        const g = (y, o = 'ort') => d.createBindGroup({ layout: this.L['son'], entries: [{ binding: 0, resource: { buffer: this.kamB } }, { binding: 8, resource: this.gor[y] }, { binding: 9, resource: this.gor['oz'] }, { binding: 10, resource: s }, { binding: 13, resource: this.gor['alb'] }, { binding: 14, resource: this.gor[o] }] });
        this.g['ort'] = g('yay', 'bos');
        {
            const t = d.createTexture({ size: [w, h], format: 'rgba8unorm', usage: GPUTextureUsage.RENDER_ATTACHMENT | T });
            this.hedef.push(t);
            this.gor['ldr'] = this.ldr = t.createView();
            this.g['ekran'] = g('ldr');
        }
        this.g['sx'] = g('yay');
        this.g['sy'] = g('a');
        this.g['son'] = g(this.ayar.sac ? 'b' : 'yay');
    }
    /** Bir kare. n: çekirdekteki kişi sayısı. */
    ciz(n, b, dt) {
        this.boyut();
        const d = this.d, m = this.m, q = d.queue, buf = m.bellek.buffer;
        this.saat += dt;
        q.writeBuffer(this.paletB, 0, buf, m.kareBas, n * m.paletB);
        q.writeBuffer(this.kisiB, 0, buf, m.kareBas + m.kisiO, n * m.kisiB);
        q.writeBuffer(this.kapB, 0, buf, m.kareBas + m.kapsulO, n * 512);
        q.writeBuffer(this.kavB, 0, buf, m.kareBas + m.kavramaO, n * 96);
        // kamera
        const cp = Math.cos(b.pitch), sp = Math.sin(b.pitch), ile = [Math.sin(b.yaw) * cp, sp, Math.cos(b.yaw) * cp];
        let sag = bir(cap(ile, [0, 1, 0])), yuk = cap(sag, ile);
        if (b.roll) {
            const c = Math.cos(b.roll), s = Math.sin(b.roll), a = sag, e = yuk;
            sag = [a[0] * c + e[0] * s, a[1] * c + e[1] * s, a[2] * c + e[2] * s];
            yuk = cap(sag, ile);
        }
        const izd = 1 / Math.tan(b.fov / 2), or = this.en / this.boy, zn = 0.025, zf = 90;
        const pr = new Float32Array([izd / or, 0, 0, 0, 0, izd, 0, 0, 0, 0, zf / (zn - zf), -1, 0, 0, zn * zf / (zn - zf), 0]);
        const vp = carp(pr, bakisM(b.goz, sag, yuk, ile));
        const gun = b.stil ? bir([-0.66, 0.40, 0.66]) : bir([0.42, 0.72, 0.38]);
        const gi = [-gun[0], -gun[1], -gun[2]], gs = bir(cap(gi, [0, 1, 0])), gy = cap(gs, gi), r = b.golgeYari, tx = 2 * r / this.ayar.golge;
        const c0 = b.golgeMerkez, u0 = Math.round(ic(c0, gs) / tx) * tx, v0 = Math.round(ic(c0, gy) / tx) * tx, w0 = ic(c0, gi) - 24, gg = [gs[0] * u0 + gy[0] * v0 + gi[0] * w0, gs[1] * u0 + gy[1] * v0 + gi[1] * w0, gs[2] * u0 + gy[2] * v0 + gi[2] * w0];
        const gvp = carp(new Float32Array([1 / r, 0, 0, 0, 0, 1 / r, 0, 0, 0, 0, -1 / 48, 0, 0, 0, 0, 1]), bakisM(gg, gs, gy, gi));
        const kb = new Float32Array(104);
        kb.set(vp, 0);
        kb.set(gvp, 16);
        kb.set([...b.goz, this.saat], 32);
        kb.set([...gun, b.pozlama], 36);
        const li = b.isik;
        kb.set(b.stil ? [2.9 * li, 2.75 * li, 2.58 * li, 1] : [6.2 * li, 5.6 * li, 4.75 * li, 1], 40);
        kb.set(b.stil ? [0.17 * li, 0.185 * li, 0.215 * li, izd] : [0.46 * li, 0.60 * li, 0.86 * li, izd], 44);
        kb.set(b.stil ? [0.085 * li, 0.075 * li, 0.068 * li, 0.0068] : [0.27 * li, 0.245 * li, 0.21 * li, 0.0068], 48);
        const yn = bir([0.66, 0.26, 0.72]);
        kb.set([...yn, b.stil ? 1.25 * li : 0], 52);
        kb.set([this.en, this.boy, b.stil, this.bas.kumas], 56);
        {
            const o = this.ort[b.stil ? 0 : 1], a = (b.stil ? 104 : 14) * Math.PI / 180;
            kb.set([Math.cos(a), Math.sin(a), ORT_DUZEY - 1, 0], 60);
            kb.set(o.sh.map(x => x * li), 64);
        }
        {
            const nk = (v) => gun[0] * v[0] + gun[1] * v[1] + gun[2] * v[2];
            kb.set([nk(sag), nk(yuk), -nk(ile), this.ayar.ort ? 1 : 0], 100);
        }
        q.writeBuffer(this.kamB, 0, kb.buffer, 0, 416);
        const tg = 1 / izd;
        q.writeBuffer(this.gokB, 0, new Float32Array([sag[0] * tg * or, sag[1] * tg * or, sag[2] * tg * or, 0, yuk[0] * tg, yuk[1] * tg, yuk[2] * tg, 0, ...ile, 0]));
        // kademeler: görünmeyenler elenir, her kademe tek çizim çağrısı
        const K = m.kisiler(), sat = m.kisiB / 4, yari = Math.atan(Math.hypot(tg, tg * or)), yuva = new Int32Array(YUVA).fill(-1), gor = [], gol = [], pk = izd * this.boy / 2;
        for (let i = 0; i < n; i++) {
            const o = i * sat, y = [K[o] - b.goz[0], K[o + 1] + 0.95 - b.goz[1], K[o + 2] - b.goz[2]], u = Math.hypot(...y);
            if (!isFinite(u) || K[o + 35] < 0)
                continue;
            const s = K[o + 3];
            if (s >= 0 && s < this.ayar.kumas)
                yuva[s] = i;
            const mp = pk / Math.max(u - 0.3, 0.05), kendi = K[o + 35] > 0.5, L = kendi ? 5 : mp > ESIK[0] ? 0 : mp > ESIK[1] ? 1 : mp > ESIK[2] ? 2 : mp > ESIK[3] ? 3 : 4; // mp: bir metre kaç piksel
            const gx = K[o] - c0[0], gz = K[o + 2] - c0[2], g = [gx, K[o + 1] + 0.95 - c0[1], gz];
            if (Math.abs(ic(g, gs)) < r + 1.25 && Math.abs(ic(g, gy)) < r + 1.25)
                gol.push([i, b.stil ? Math.max(L, r < 1 ? 0 : 1) : Math.max(kendi ? 0 : L, kendi || u < 2.5 ? 2 : 3), u]);
            if (u < 2.2 || Math.acos(Math.min(1, ic(y, ile) / u)) < yari + Math.asin(Math.min(1, 1.15 / u)))
                gor.push([i, L, kendi ? 0 : u]);
        }
        // yakından uzağa: arkada kalan piksel boyanmadan elenir
        const ls = new Uint32Array(m.EN * 2);
        let p = 0;
        /** Her kademede sınıf sırasıyla dizer; aynı aralığı kullanan komşu sınıflar tek çizimde birleşir. Dönen: [kademe, ilk dizin, dizin sayısı, ilk kişi, kişi sayısı, donanım mı] */
        const dl = (l) => { const c = [], bas = p; l.sort((x, y) => x[2] - y[2]); for (const L of SIRA) {
            const ilk = c.length;
            for (const s of SSIRA) {
                const o = p;
                for (const [i, k] of l)
                    if (k === L && (this.tarandi ? 4 : this.sinif(i)) === s)
                        ls[p++] = i | s << 16;
                if (p === o)
                    continue;
                for (const [b, n, don] of this.bas.sinif[s][L]) {
                    const e = c.findIndex((x, j) => j >= ilk && x[1] === b && x[2] === n && x[3] + x[4] === o);
                    if (e >= 0)
                        c[e][4] += p - o;
                    else
                        c.push([L, b, n, o, p - o, don]);
                }
            }
        } return { c, bas, n: p - bas }; };
        const cz = dl(gor), gc = dl(gol);
        q.writeBuffer(this.listeB, 0, ls, 0, Math.max(1, p));
        const e = d.createCommandEncoder();
        const zd = (i, son = i + 1) => this.sorgu ? { timestampWrites: { querySet: this.sorgu, beginningOfPassWriteIndex: i, endOfPassWriteIndex: son } } : {};
        // kumaş: 2 alt adım × 4 Jacobi yinelemesi. Yuvası kapalı kişinin kaydı -1 yapılır ki köşe gölgelendiricisi beklemesin
        const ka = Math.min(this.ayar.kumas, YUVA);
        for (let i = 0; i < n; i++) {
            const s = K[i * sat + 3];
            if (s >= ka)
                q.writeBuffer(this.kisiB, i * m.kisiB + 12, new Float32Array([-1]));
        }
        const cp_ = e.beginComputePass(zd(0));
        if (ka > 0) {
            const h = Math.min(Math.max(dt, 1 / 240), 1 / 30), pb = new ArrayBuffer(96), pf = new Float32Array(pb), pu = new Uint32Array(pb);
            pu.set([this.bas.kumas, ka], 0);
            pf.set([h, h / this.sonDt], 2);
            this.sonDt = h;
            pu[4] = this.bas.ceket;
            pf.set([0.55, this.saat, 1.35], 5);
            for (let i = 0; i < YUVA; i++) {
                pu[8 + i] = yuva[i] < 0 ? 0xffffffff : yuva[i];
                pu[16 + i] = yuva[i] !== this.yuvalar[i] ? 1 : 0;
            }
            this.yuvalar = yuva;
            q.writeBuffer(this.parB, 0, pb);
            const X = Math.ceil(this.bas.kumas / 64), kd = Math.max(1, yuva.findLastIndex(x => x >= 0) + 1); // boş yuvalar hesaplanmaz
            cp_.setBindGroup(0, this.g['h0']);
            cp_.setPipeline(this.hes['ilerlet']);
            cp_.dispatchWorkgroups(X, kd);
            cp_.setPipeline(this.hes['coz']);
            for (let i = 0; i < 8; i++) {
                cp_.setBindGroup(0, this.g[i & 1 ? 'h1' : 'h0']);
                cp_.dispatchWorkgroups(X, kd);
            }
            cp_.setPipeline(this.hes['normal']);
            cp_.setBindGroup(0, this.g['nor']);
            cp_.dispatchWorkgroups(X, kd);
        }
        cp_.end();
        this.cizilen = { kisi: 0, ucgen: 0, cagri: 0 };
        const kisi = (r, l, ana) => { r.setVertexBuffer(0, this.vb); r.setIndexBuffer(this.ib, 'uint32'); /* donanım önce: altında kalan kumaş ve deri boyanmadan elenir */ /* donanım önce: altında kalan kumaş ve deri boyanmadan elenir */ for (const don of [1, 0]) {
            r.setPipeline(this.p[(don ? 'don' : 'kisi') + ana]);
            for (const [L, b, n, o, c, x] of l.c)
                if (x === don) {
                    r.drawIndexed(n, c, this.ibas[L] + b, 0, o);
                    this.cizilen.cagri++;
                    this.cizilen.ucgen += n / 3 * c;
                }
        } if (ana !== 'G')
            this.cizilen.kisi = l.n; };
        {
            const r = e.beginRenderPass({ colorAttachments: [], depthStencilAttachment: { view: this.golgeT.createView(), depthClearValue: 1, depthLoadOp: 'clear', depthStoreOp: 'store' }, ...zd(2) });
            r.setBindGroup(0, this.g['kisi']);
            kisi(r, gc, 'G');
            if (!b.stil) {
                r.setPipeline(this.p['kutuG']);
                r.setBindGroup(0, this.g['sahne']);
                r.draw(36, this.kutuN);
            }
            r.end();
        }
        {
            const M = this.ayar.ornek > 1;
            const renk = (t) => M ? { view: this.gor[t + 'M'], resolveTarget: this.gor[t], loadOp: 'clear', storeOp: 'discard', clearValue: [0, 0, 0, 0] } : { view: this.gor[t], loadOp: 'clear', storeOp: 'store', clearValue: [0, 0, 0, 0] };
            const r = e.beginRenderPass({ colorAttachments: [renk('yay'), renk('oz'), renk('alb')], depthStencilAttachment: { view: this.gor['z'], depthClearValue: 1, depthLoadOp: 'clear', depthStoreOp: 'discard' }, ...zd(4) });
            r.setBindGroup(1, this.g[b.stil ? 'doku0' : 'doku1']);
            if (!b.stil) {
                r.setBindGroup(0, this.g['sahne']);
                r.setPipeline(this.p['kutu']);
                r.draw(36, this.kutuN + 1);
            }
            r.setBindGroup(0, this.g['kisi']);
            kisi(r, cz, b.stil ? 'I' : '');
            r.setBindGroup(0, this.g['sahne']);
            r.setPipeline(this.p['gok']);
            r.draw(3);
            if (cz.n) {
                r.setPipeline(this.p['alev']);
                r.draw(6, cz.n, 0, cz.bas);
            }
            r.end();
        }
        const tam = (h, bo, g, z) => { const r = e.beginRenderPass({ colorAttachments: [{ view: h, loadOp: 'clear', storeOp: 'store' }], ...z }); r.setPipeline(this.p[bo]); r.setBindGroup(0, this.g[g]); r.draw(3); r.end(); };
        const S = this.sorgu;
        if (this.ayar.sac) {
            tam(this.gor['a'], 'sx', 'sx', S ? { timestampWrites: { querySet: S, beginningOfPassWriteIndex: 6 } } : {});
            tam(this.gor['b'], 'sy', 'sy', {});
        }
        if (this.ayar.ort)
            tam(this.gor['ort'], 'ort', 'ort', {});
        tam(this.ldr, 'son', 'son', S && !this.ayar.sac ? { timestampWrites: { querySet: S, beginningOfPassWriteIndex: 6 } } : {});
        tam(this.bag.getCurrentTexture().createView(), 'ekran', 'ekran', S ? { timestampWrites: { querySet: S, endOfPassWriteIndex: 7 } } : {});
        const ok = this.okuB.find(x => x.bos);
        if (S && ok) {
            e.resolveQuerySet(S, 0, 8, this.sorguB, 0);
            e.copyBufferToBuffer(this.sorguB, 0, ok.b, 0, 64);
        }
        q.submit([e.finish()]);
        if (S && ok) {
            ok.bos = false;
            ok.b.mapAsync(GPUMapMode.READ).then(() => { const t = new BigUint64Array(ok.b.getMappedRange()); const f = (i) => Math.max(0, Number(t[i + 1] - t[i]) / 1e6); const y = { kumas: f(0), golge: f(2), ana: f(4), son: f(6), hepsi: 0 }; y.hepsi = Math.max(y.kumas + y.golge + y.ana + y.son, 0); for (const k of Object.keys(y))
                this.gpuMs[k] += (y[k] - this.gpuMs[k]) * (this.gpuMs.hepsi ? 0.1 : 1); ok.b.unmap(); ok.bos = true; }, () => undefined);
        }
    }
}
