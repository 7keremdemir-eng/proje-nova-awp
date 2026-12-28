/** WASM çekirdeğine ince köprü. Kemik paleti, kişi kaydı ve kapsüller JS'e hiç kopyalanmaz; görünümler doğrudan WASM belleğine bakar. */
export interface Disa {
  memory?: WebAssembly.Memory; kur(k: number): void; yerlesim(i: number): number; oyun_karesi(dt: number): number; inceleme_karesi(dt: number, ates: number, olum: number, kanama: number): void; kadro_karesi(dt: number, tur: number): number; biyo_sar(s: number): void; darbe_ver(x: number, z: number): void;
  girdi_paketi_al(): number; paket_ver(n: number): number; istemci_sifirla(): void; yerel_oda(bot: number): void; yerel_tablo(): number; yerel_tur(): void; tablo(i: number): number; yerel_girdi(n: number): void; yerel_adim(): number; isci_sayisi(): number; yardim(): number; vur_ver(bolge: number, x: number, z: number): void; durus(egil: number, kay: number): void; bot_beceri(b: number): void;
}
/** cikti dizisinin alanları (wasm_ecs_core.rs, bitir) */
export const C = { YER: 0, GOZ: 3, GOZR: 6, CAN: 9, MERMI: 10, DOLUM: 11, NISAN: 12, OLUM: 13, SKOR: 14, OLDU: 15, ISABET: 16, DUZELT: 17, HATA: 18, KAYMA: 19, GECIK: 20, KUYRUK: 21, KAYIP: 22, ALINAN: 23, TIK: 24, HAZIR: 25, NABIZ: 26, ADR: 27, SPO2: 28, LAKTAT: 29, SOLUK: 30, BEBEK: 31, TER: 32, KIZAR: 33, SOLGUN: 34, TITRE: 35, KAN: 36, TEPME: 45, TEPMEY: 46, SEKME: 47, ATES: 48, ZEMIN: 49, TAKIM: 53, NO: 54, OLAY: 55, BOLGE: 56, EGIL: 57, KAY: 58, VUR: 59, BURK: 60, ZMP: 61, NISANGOZ: 62 } as const;
const SAYFA = 65536;

export class Motor {
  readonly bellek: WebAssembly.Memory; readonly girdi: Float32Array<ArrayBufferLike>; readonly cikti: Float32Array<ArrayBufferLike>; readonly ag: Uint8Array<ArrayBufferLike>; readonly kas: Float32Array<ArrayBufferLike>;
  readonly kareBas: number; readonly paletB: number; readonly kisiO: number; readonly kapsulO: number; readonly kavramaO: number; readonly kareB: number; readonly EN: number; readonly KEMIK: number; readonly kisiB: number; readonly olay: Float32Array<ArrayBufferLike>;
  private constructor(readonly x: Disa, bellek: WebAssembly.Memory, readonly cok: boolean) {
    this.bellek = bellek; const b = bellek.buffer; const y = (i: number): number => x.yerlesim(i);
    this.girdi = new Float32Array(b, y(0), 16); this.cikti = new Float32Array(b, y(1), 80); this.ag = new Uint8Array(b, y(2), 2048); this.kareBas = y(3); this.paletB = y(4); this.kisiO = y(5); this.kapsulO = y(6); this.kavramaO = y(7); this.kareB = y(8); this.EN = y(9); this.KEMIK = y(10); this.kas = new Float32Array(b, y(14), 16); this.kisiB = y(15); this.olay = new Float32Array(b, y(16), 192);
  }
  kisiler(): Float32Array<ArrayBufferLike> { return new Float32Array(this.bellek.buffer, this.kareBas + this.kisiO, this.EN * this.kisiB / 4); }
  kutular(): Float32Array { const n = this.x.yerlesim(12) * 6; return new Float32Array(new Float32Array(this.bellek.buffer, this.x.yerlesim(11), n)); }
  /** isci: istenen yardımcı sayısı. Sayfa yalıtılmış değilse (COOP/COEP yok) tek iş parçacıklı derleme açılır. */
  static async ac(kok: string, isci: number, kalabalik: number): Promise<Motor> {
    if (globalThis.crossOriginIsolated && isci > 0 && typeof SharedArrayBuffer !== 'undefined') {
      const modul = await WebAssembly.compileStreaming(fetch(kok + 'cekirdek-cok.wasm')); const im = WebAssembly.Module.imports(modul); if (im.some(i => i.module === 'env' && i.name === 'memory')) {
        const bellek = new WebAssembly.Memory({ initial: 128, maximum: 1024, shared: true }); const o = await WebAssembly.instantiate(modul, { env: { memory: bellek } }); const x = o.exports as unknown as Disa & Record<string, WebAssembly.Global>;
        const tb = x['__tls_size']!.value as number, th = Math.max(x['__tls_align']!.value as number, 16); x.kur(kalabalik);
        for (let i = 0; i < isci; i++) { const YIGIN = 8; const bas = bellek.grow(YIGIN + 1) * SAYFA; const tls = Math.ceil((bas + YIGIN * SAYFA) / th) * th; if (tb > SAYFA - th) throw new Error('TLS alanı küçük'); const w = new Worker(new URL('./isci.js', import.meta.url), { type: 'module' }); w.postMessage({ modul, bellek, yigin: bas + YIGIN * SAYFA, tls }); }
        return new Motor(x, bellek, true);
      }
    }
    const o = await WebAssembly.instantiateStreaming(fetch(kok + 'cekirdek.wasm'), {}); const x = o.instance.exports as unknown as Disa; x.kur(kalabalik); return new Motor(x, x.memory!, false);
  }
}
