export function hdrOku(b) {
    const B = new Uint8Array(b);
    let p = 0;
    const satir = () => { let s = ''; while (p < B.length && B[p] !== 10)
        s += String.fromCharCode(B[p++]); p++; return s; };
    if (!satir().startsWith('#?'))
        throw new Error('HDR değil');
    while (satir() !== '') { /* başlık */ }
    const m = /^-Y (\d+) \+X (\d+)$/.exec(satir());
    if (!m)
        throw new Error('HDR yönü desteklenmiyor');
    const h = +m[1], w = +m[2], v = new Float32Array(w * h * 3), s = new Uint8Array(w * 4);
    for (let y = 0; y < h; y++) {
        if (w >= 8 && w < 32768 && B[p] === 2 && B[p + 1] === 2 && (B[p + 2] << 8 | B[p + 3]) === w) {
            p += 4;
            for (let k = 0; k < 4; k++)
                for (let x = 0; x < w;) {
                    let n = B[p++];
                    if (n > 128) {
                        n -= 128;
                        const q = B[p++];
                        while (n-- > 0)
                            s[(x++) * 4 + k] = q;
                    }
                    else
                        while (n-- > 0)
                            s[(x++) * 4 + k] = B[p++];
                }
        }
        else {
            s.set(B.subarray(p, p + w * 4));
            p += w * 4;
        }
        for (let x = 0; x < w; x++) {
            const e = s[x * 4 + 3], f = e ? 2 ** (e - 136) : 0, o = (y * w + x) * 3;
            v[o] = s[x * 4] * f;
            v[o + 1] = s[x * 4 + 1] * f;
            v[o + 2] = s[x * 4 + 2] * f;
        }
    }
    return { w, h, v };
}
const yari = (() => { const f = new Float32Array(1), i = new Uint32Array(f.buffer); return (x) => { f[0] = Math.min(Math.max(x, 0), 65000); const n = i[0], e = (n >> 23) - 112; return e <= 0 ? 0 : e << 10 | (n >> 13 & 0x3ff); }; })();
/** Yön -> harita: u = atan2(x, z) / 2pi + 0.5, v = acos(y) / pi. Işıma, kosinüsle katlanmış 9 küresel harmonik. */
export function sh9(w, h, v) {
    const c = new Float64Array(27);
    for (let y = 0; y < h; y++) {
        const te = Math.PI * (y + 0.5) / h, st = Math.sin(te), dy = Math.cos(te), da = st * Math.PI / h * 2 * Math.PI / w;
        for (let x = 0; x < w; x++) {
            const fi = 2 * Math.PI * ((x + 0.5) / w - 0.5), dx = Math.sin(fi) * st, dz = Math.cos(fi) * st, B = [0.282095, 0.488603 * dy, 0.488603 * dz, 0.488603 * dx, 1.092548 * dx * dy, 1.092548 * dy * dz, 0.315392 * (3 * dz * dz - 1), 1.092548 * dx * dz, 0.546274 * (dx * dx - dy * dy)], o = (y * w + x) * 3;
            for (let k = 0; k < 9; k++)
                for (let r = 0; r < 3; r++)
                    c[k * 3 + r] += v[o + r] * B[k] * da;
        }
    }
    const A = [1, 2 / 3, 2 / 3, 2 / 3, 0.25, 0.25, 0.25, 0.25, 0.25], N = [0.282095, 0.488603, 0.488603, 0.488603, 1.092548, 1.092548, 0.315392, 1.092548, 0.546274];
    const s = new Float32Array(36);
    for (let k = 0; k < 9; k++)
        for (let r = 0; r < 3; r++)
            s[k * 4 + r] = c[k * 3 + r] * A[k] * N[k];
    return s; // sonuç: ışıma / pi (albedoyla doğrudan çarpılır)
}
const SUZ = `@group(0) @binding(0) var t: texture_2d<f32>; @group(0) @binding(1) var s: sampler; override P: f32 = 0.5; struct O { @builtin(position) c: vec4f, @location(0) u: vec2f }
@vertex fn v(@builtin(vertex_index) i: u32) -> O { let u = vec2f(f32((i << 1u) & 2u), f32(i & 2u)); return O(vec4f(u * vec2f(2.0, -2.0) + vec2f(-1.0, 1.0), 0.0, 1.0), u); }
fn uv(d: vec3f) -> vec2f { return vec2f(atan2(d.x, d.z) / 6.2831853 + 0.5, acos(clamp(d.y, -1.0, 1.0)) / 3.14159265); }
@fragment fn f(o: O) -> @location(0) vec4f { let te = o.u.y * 3.14159265; let fi = (o.u.x - 0.5) * 6.2831853; let n = vec3f(sin(fi) * sin(te), cos(te), cos(fi) * sin(te)); let a = P * P; let yu = select(vec3f(0.0, 1.0, 0.0), vec3f(1.0, 0.0, 0.0), abs(n.y) > 0.9); let tx = normalize(cross(yu, n)); let ty = cross(n, tx); var c = vec3f(0.0); var w = 0.0; const N = 256u; let bo = vec2f(textureDimensions(t));
  for (var i = 0u; i < N; i++) { let x = (f32(i) + 0.5) / f32(N); let y = f32(reverseBits(i)) * 2.3283064e-10; let ct = sqrt((1.0 - y) / (1.0 + (a * a - 1.0) * y)); let st = sqrt(max(1.0 - ct * ct, 0.0)); let h = tx * cos(6.2831853 * x) * st + ty * sin(6.2831853 * x) * st + n * ct; let l = 2.0 * ct * h - n; let nl = l.y * n.y + l.x * n.x + l.z * n.z; if (nl > 0.0) { let d = ct * ct * (a * a - 1.0) + 1.0; let pd = a * a / (3.14159265 * d * d) * 0.25; let sa = 1.0 / (f32(N) * pd + 1e-5); let st2 = 19.739209 / (bo.x * bo.y) * max(sin(acos(clamp(l.y, -1.0, 1.0))), 0.05); c += textureSampleLevel(t, s, uv(l), clamp(0.5 * log2(sa / st2) + 1.0, 0.0, 7.0)).rgb * nl; w += nl; } } return vec4f(c / max(w, 1e-4), 1.0); }
@fragment fn kucult(o: O) -> @location(0) vec4f { return textureSampleLevel(t, s, o.u, 0.0); }`;
export const ORT_DUZEY = 6;
/** guc: ortalama ışımayı istenen düzeye getirir; tavan: güneş gibi noktaları kırpar (onu ayrı yönlü ışık verir). zemin: ufkun altı için düz renk (gökyüzü haritasında yer yok). */
export function ortamYap(d, b, guc, tavan, zemin) {
    const { w, h, v } = hdrOku(b);
    for (let i = 0; i < v.length; i += 3) {
        const m = Math.max(v[i], v[i + 1], v[i + 2]), k = m > tavan ? tavan / m : 1;
        for (let r = 0; r < 3; r++)
            v[i + r] *= k;
    }
    let t = 0, a = 0;
    for (let y = 0; y < (zemin ? h / 2 : h); y++) {
        const s = Math.sin(Math.PI * (y + 0.5) / h);
        for (let x = 0; x < w; x++) {
            const o = (y * w + x) * 3;
            t += (v[o] * 0.3 + v[o + 1] * 0.6 + v[o + 2] * 0.1) * s;
            a += s;
        }
    }
    const k = guc * a / t;
    for (let i = 0; i < v.length; i++)
        v[i] *= k;
    if (zemin)
        for (let y = h / 2 | 0; y < h; y++) {
            const s = Math.min(1, (y - h / 2) / (h * 0.03));
            for (let x = 0; x < w; x++)
                for (let r = 0; r < 3; r++) {
                    const o = (y * w + x) * 3 + r, u = ((h >> 1) - 1) * w * 3 + x * 3 + r;
                    v[o] = v[u] * (1 - s) + zemin[r] * s;
                }
        }
    const y16 = new Uint16Array(w * h * 4);
    for (let i = 0; i < w * h; i++) {
        for (let r = 0; r < 3; r++)
            y16[i * 4 + r] = yari(v[i * 3 + r]);
        y16[i * 4 + 3] = 0x3c00;
    }
    const G = GPUTextureUsage, F = 'rgba16float', tam = 1 + Math.floor(Math.log2(h)), ham = d.createTexture({ size: [w, h], format: F, mipLevelCount: tam, usage: G.TEXTURE_BINDING | G.COPY_DST | G.COPY_SRC | G.RENDER_ATTACHMENT }), son = d.createTexture({ size: [w, h], format: F, mipLevelCount: ORT_DUZEY, usage: G.TEXTURE_BINDING | G.COPY_DST | G.RENDER_ATTACHMENT });
    d.queue.writeTexture({ texture: ham }, y16, { bytesPerRow: w * 8 }, [w, h]);
    const m = d.createShaderModule({ code: SUZ }), s = d.createSampler({ minFilter: 'linear', magFilter: 'linear', mipmapFilter: 'linear', addressModeU: 'repeat' }), e = d.createCommandEncoder();
    const gec = (kay, hed, ep, P) => { const p = d.createRenderPipeline({ layout: 'auto', vertex: { module: m, entryPoint: 'v' }, fragment: { module: m, entryPoint: ep, targets: [{ format: F }], ...(P === undefined ? {} : { constants: { P } }) } }); const r = e.beginRenderPass({ colorAttachments: [{ view: hed, loadOp: 'clear', storeOp: 'store' }] }); r.setPipeline(p); r.setBindGroup(0, d.createBindGroup({ layout: p.getBindGroupLayout(0), entries: [{ binding: 0, resource: kay }, { binding: 1, resource: s }] })); r.draw(3); r.end(); };
    for (let i = 1; i < tam; i++)
        gec(ham.createView({ baseMipLevel: i - 1, mipLevelCount: 1 }), ham.createView({ baseMipLevel: i, mipLevelCount: 1 }), 'kucult');
    e.copyTextureToTexture({ texture: ham }, { texture: son }, [w, h]);
    for (let i = 1; i < ORT_DUZEY; i++)
        gec(ham.createView(), son.createView({ baseMipLevel: i, mipLevelCount: 1 }), 'f', i / (ORT_DUZEY - 1));
    d.queue.submit([e.finish()]);
    return { doku: son, sh: sh9(w, h, v) };
}
