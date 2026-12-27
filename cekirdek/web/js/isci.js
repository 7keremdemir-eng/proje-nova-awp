"use strict";
self.onmessage = async (e) => {
    const { modul, bellek, yigin, tls } = e.data;
    const o = await WebAssembly.instantiate(modul, { env: { memory: bellek } });
    const x = o.exports;
    x['__stack_pointer'].value = yigin;
    x['__wasm_init_tls'](tls);
    x['isci_dongusu']();
};
