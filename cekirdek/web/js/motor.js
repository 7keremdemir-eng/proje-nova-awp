/** cikti dizisinin alanları (wasm_ecs_core.rs, bitir) */
export const C = { YER: 0, GOZ: 3, GOZR: 6, CAN: 9, MERMI: 10, DOLUM: 11, NISAN: 12, OLUM: 13, SKOR: 14, OLDU: 15, ISABET: 16, DUZELT: 17, HATA: 18, KAYMA: 19, GECIK: 20, KUYRUK: 21, KAYIP: 22, ALINAN: 23, TIK: 24, HAZIR: 25, NABIZ: 26, ADR: 27, SPO2: 28, LAKTAT: 29, SOLUK: 30, BEBEK: 31, TER: 32, KIZAR: 33, SOLGUN: 34, TITRE: 35, KAN: 36, TEPME: 45, TEPMEY: 46, SEKME: 47, ATES: 48, ZEMIN: 49, TAKIM: 53, NO: 54, OLAY: 55, BOLGE: 56, EGIL: 57, KAY: 58, VUR: 59, BURK: 60, ZMP: 61, NISANGOZ: 62 };
const SAYFA = 65536;
export class Motor {
    x;
    cok;
    bellek;
    girdi;
    cikti;
    ag;
    kas;
    kareBas;
    paletB;
    kisiO;
    kapsulO;
    kavramaO;
    kareB;
    EN;
    KEMIK;
    kisiB;
    olay;
    constructor(x, bellek, cok) {
        this.x = x;
        this.cok = cok;
        this.bellek = bellek;
        const b = bellek.buffer;
        const y = (i) => x.yerlesim(i);
        this.girdi = new Float32Array(b, y(0), 16);
        this.cikti = new Float32Array(b, y(1), 80);
        this.ag = new Uint8Array(b, y(2), 2048);
        this.kareBas = y(3);
        this.paletB = y(4);
        this.kisiO = y(5);
        this.kapsulO = y(6);
        this.kavramaO = y(7);
        this.kareB = y(8);
        this.EN = y(9);
        this.KEMIK = y(10);
        this.kas = new Float32Array(b, y(14), 16);
        this.kisiB = y(15);
        this.olay = new Float32Array(b, y(16), 192);
    }
    kisiler() { return new Float32Array(this.bellek.buffer, this.kareBas + this.kisiO, this.EN * this.kisiB / 4); }
    kutular() { const n = this.x.yerlesim(12) * 6; return new Float32Array(new Float32Array(this.bellek.buffer, this.x.yerlesim(11), n)); }
    /** isci: istenen yardımcı sayısı. Sayfa yalıtılmış değilse (COOP/COEP yok) tek iş parçacıklı derleme açılır. */
    static async ac(kok, isci, kalabalik) {
        if (globalThis.crossOriginIsolated && isci > 0 && typeof SharedArrayBuffer !== 'undefined') {
            const modul = await WebAssembly.compileStreaming(fetch(kok + 'cekirdek-cok.wasm'));
            const im = WebAssembly.Module.imports(modul);
            if (im.some(i => i.module === 'env' && i.name === 'memory')) {
                const bellek = new WebAssembly.Memory({ initial: 128, maximum: 1024, shared: true });
                const o = await WebAssembly.instantiate(modul, { env: { memory: bellek } });
                const x = o.exports;
                const tb = x['__tls_size'].value, th = Math.max(x['__tls_align'].value, 16);
                x.kur(kalabalik);
                for (let i = 0; i < isci; i++) {
                    const YIGIN = 8;
                    const bas = bellek.grow(YIGIN + 1) * SAYFA;
                    const tls = Math.ceil((bas + YIGIN * SAYFA) / th) * th;
                    if (tb > SAYFA - th)
                        throw new Error('TLS alanı küçük');
                    const w = new Worker(new URL('./isci.js', import.meta.url), { type: 'module' });
                    w.postMessage({ modul, bellek, yigin: bas + YIGIN * SAYFA, tls });
                }
                return new Motor(x, bellek, true);
            }
        }
        const o = await WebAssembly.instantiateStreaming(fetch(kok + 'cekirdek.wasm'), {});
        const x = o.instance.exports;
        x.kur(kalabalik);
        return new Motor(x, x.memory, false);
    }
}
