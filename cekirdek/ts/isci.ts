/** Yardımcı iş parçacığı: aynı WASM modülünü aynı bellekle açar, kendi yığınına geçer ve parça kuyruğunda bekler. */
interface Ac { modul: WebAssembly.Module; bellek: WebAssembly.Memory; yigin: number; tls: number }
self.onmessage = async (e: MessageEvent<Ac>): Promise<void> => {
  const { modul, bellek, yigin, tls } = e.data; const o = await WebAssembly.instantiate(modul, { env: { memory: bellek } }); const x = o.exports as Record<string, unknown>;
  (x['__stack_pointer'] as WebAssembly.Global).value = yigin; (x['__wasm_init_tls'] as (p: number) => void)(tls); (x['isci_dongusu'] as () => void)();
};
