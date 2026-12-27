/** Taşıma katmanı. İkisi de aynı baytları taşır: `AgTasima` WebTransport (QUIC/UDP) ile gerçek sunucuya, `YerelTasima` aynı sunucu koduna tarayıcının içinde bağlanır. */
import type { Motor } from './motor.js';
export interface Tasima { /** kare başında: gelen paketleri çekirdeğe ver */ al(dt: number): void; /** kare içinde: yeni girdileri yolla */ yolla(): void; kapat(): void; readonly durum: string; readonly giden: number; readonly gelen: number }

export class AgTasima implements Tasima {
  durum = 'bağlanıyor'; giden = 0; gelen = 0; private wt: WebTransport | null = null; private yazici: WritableStreamDefaultWriter<Uint8Array> | null = null; private readonly gelenler: Uint8Array[] = []; private bekleyen = 0; private readonly tampon = [new Uint8Array(256), new Uint8Array(256), new Uint8Array(256), new Uint8Array(256)]; private sira = 0; private kapali = false; private deneme = 0;
  constructor(private readonly m: Motor, private readonly url: string, private readonly ozet: string) { void this.baglan(); }
  private async baglan(): Promise<void> {
    try {
      const o: WebTransportOptions = { congestionControl: 'low-latency' }; if (this.ozet) o.serverCertificateHashes = [{ algorithm: 'sha-256', value: Uint8Array.from(this.ozet.match(/../g)!, h => parseInt(h, 16)) }];
      const wt = new WebTransport(this.url, o); await wt.ready; this.wt = wt; this.m.x.istemci_sifirla(); this.durum = 'bağlı'; this.deneme = 0;
      wt.datagrams.incomingMaxAge = 250; wt.datagrams.outgoingMaxAge = 60; const d = wt.datagrams as WebTransportDatagramDuplexStream & { createWritable?: () => WritableStream<Uint8Array> }; this.yazici = (d.createWritable ? d.createWritable() : d.writable).getWriter();
      void this.oku(wt.datagrams.readable.getReader() as ReadableStreamDefaultReader<Uint8Array>); await wt.closed; if (!this.kapali) this.koptu();
    } catch (e) { if (!this.kapali) this.koptu(); console.warn('WebTransport:', e); }
  }
  /** Kopunca artan arayla yeniden dener: 0.5, 1, 2, 4 s. */
  private koptu(): void { this.yazici = null; this.wt = null; this.durum = this.deneme > 5 ? 'sunucuya ulaşılamadı' : 'yeniden bağlanıyor'; if (this.deneme++ <= 5) setTimeout(() => void this.baglan(), Math.min(4000, 250 * 2 ** this.deneme)); }
  private async oku(r: ReadableStreamDefaultReader<Uint8Array>): Promise<void> { try { for (;;) { const { value, done } = await r.read(); if (done) return; this.gelen += value.byteLength; if (this.gelenler.length > 64) this.gelenler.shift(); this.gelenler.push(value); } } catch { /* kapanış closed ile izlenir */ } }
  al(): void { for (const p of this.gelenler) { this.m.ag.set(p); this.m.x.paket_ver(p.byteLength); } this.gelenler.length = 0; }
  yolla(): void { const n = this.m.x.girdi_paketi_al(); if (!n || !this.yazici || this.bekleyen > 8) return; const b = this.tampon[this.sira++ & 3]!; b.set(this.m.ag.subarray(0, n)); this.bekleyen++; this.giden += n; this.yazici.write(b.slice(0, n)).then(() => { this.bekleyen--; }, () => { this.bekleyen--; }); }
  kapat(): void { this.kapali = true; this.wt?.close(); this.durum = 'kapalı'; }
}

/** Sunucunun aynısı (Oda) tarayıcıda döner; gecikme, dalgalanma ve kayıp ayarlanabilir. İnternetsiz oyun ve ağ denemesi için. */
export class YerelTasima implements Tasima {
  durum = 'yerel'; giden = 0; gelen = 0; gecikme = 0; kayip = 0; private birikim = 0; private saat = 0; private readonly gid: [number, Uint8Array][] = []; private readonly gel: [number, Uint8Array][] = [];
  constructor(private readonly m: Motor, bot: number) { m.x.yerel_oda(bot); m.x.istemci_sifirla(); }
  private kop(n: number, k: [number, Uint8Array][]): void { if (Math.random() < this.kayip) return; k.push([this.saat + this.gecikme / 2000 * (1 + Math.random() * 0.3), this.m.ag.slice(0, n)]); }
  al(dt: number): void {
    this.birikim = Math.min(this.birikim + dt, 0.1); while (this.birikim >= 1 / 128) { this.birikim -= 1 / 128; this.saat += 1 / 128; while (this.gid.length && this.gid[0]![0] <= this.saat) { const p = this.gid.shift()![1]; this.m.ag.set(p); this.m.x.yerel_girdi(p.length); } const n = this.m.x.yerel_adim(); if (n) { this.gelen += n; this.kop(n, this.gel); } }
    while (this.gel.length && this.gel[0]![0] <= this.saat) { const p = this.gel.shift()![1]; this.m.ag.set(p); this.m.x.paket_ver(p.length); }
  }
  yolla(): void { const n = this.m.x.girdi_paketi_al(); if (n) { this.giden += n; this.kop(n, this.gid); } }
  kapat(): void { this.durum = 'kapalı'; }
}
