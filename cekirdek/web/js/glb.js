export const KADEME_UCGEN = [45000, 14000, 4000];
const BOY = { SCALAR: 1, VEC2: 2, VEC3: 3, VEC4: 4, MAT4: 16 };
const BILINEN = new Set(['EXT_meshopt_compression', 'KHR_mesh_quantization', 'EXT_texture_webp']);
export async function glbOku(b, coz) {
    const d = new DataView(b);
    if (b.byteLength < 20 || d.getUint32(0, true) !== 0x46546c67)
        throw new Error('Bu bir .glb dosyası değil');
    if (d.getUint32(4, true) !== 2)
        throw new Error('Yalnız glTF 2 okunur');
    let G = null, bin = null;
    for (let o = 12; o + 8 <= b.byteLength;) {
        const n = d.getUint32(o, true), t = d.getUint32(o + 4, true);
        if (o + 8 + n > b.byteLength)
            throw new Error('Dosya yarım');
        if (t === 0x4e4f534a)
            G = JSON.parse(new TextDecoder().decode(new Uint8Array(b, o + 8, n)));
        else if (t === 0x004e4942 && !bin)
            bin = new Uint8Array(b, o + 8, n);
        o += 8 + n;
    }
    if (!G || !bin)
        throw new Error('Dosyada model yok');
    const g = G, ham = bin;
    const yok = (g.extensionsRequired ?? []).filter(x => !BILINEN.has(x));
    if (yok.length)
        throw new Error(`Desteklenmeyen sıkıştırma: ${yok.join(', ')}. Meshopt ya da sıkıştırmasız dışa aktar`);
    const gor = new Map();
    const bak = async (i) => { const w = g.bufferViews[i], m = w.extensions?.['EXT_meshopt_compression']; if (!m)
        return { v: ham.subarray(w.byteOffset ?? 0, (w.byteOffset ?? 0) + w.byteLength), s: w.byteStride ?? 0 }; let h = gor.get(i); if (!h) {
        if (!coz)
            throw new Error('Meshopt çözücüsü yok');
        const D = await coz();
        await D.ready;
        h = new Uint8Array(m.count * m.byteStride);
        D.decodeGltfBuffer(h, m.count, m.byteStride, ham.subarray(m.byteOffset ?? 0, (m.byteOffset ?? 0) + m.byteLength), m.mode, m.filter);
        gor.set(i, h);
    } return { v: h, s: m.byteStride }; };
    const oku = async (i) => {
        const a = g.accessors[i];
        if (a.sparse || a.bufferView === undefined)
            throw new Error('Seyrek dizi desteklenmiyor');
        const k = BOY[a.type], { v, s } = await bak(a.bufferView), t = a.componentType, bb = t === 5120 || t === 5121 ? 1 : t === 5122 || t === 5123 ? 2 : 4, ad = s || bb * k, dv = new DataView(v.buffer, v.byteOffset, v.byteLength), c = new Float32Array(a.count * k), o0 = a.byteOffset ?? 0;
        const kat = a.normalized ? { 5120: 127, 5121: 255, 5122: 32767, 5123: 65535 }[t] ?? 1 : 1;
        for (let n = 0; n < a.count; n++)
            for (let j = 0; j < k; j++) {
                const o = o0 + n * ad + j * bb;
                const x = t === 5126 ? dv.getFloat32(o, true) : t === 5125 ? dv.getUint32(o, true) : t === 5123 ? dv.getUint16(o, true) : t === 5122 ? dv.getInt16(o, true) : t === 5121 ? dv.getUint8(o) : dv.getInt8(o);
                c[n * k + j] = kat === 1 ? x : Math.max(-1, x / kat);
            }
        return { v: c, k };
    };
    const par = [];
    const carp = (a, c) => { const r = new Array(16).fill(0); for (let i = 0; i < 4; i++)
        for (let j = 0; j < 4; j++)
            for (let k = 0; k < 4; k++)
                r[i * 4 + j] += c[i * 4 + k] * a[k * 4 + j]; return r; };
    const BIR = [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1];
    const gez = async (no, ust) => {
        const N = g.nodes[no];
        const [x, y, z, w] = N.rotation ?? [0, 0, 0, 1], [sx, sy, sz] = N.scale ?? [1, 1, 1], [tx, ty, tz] = N.translation ?? [0, 0, 0];
        const M = carp(ust, N.matrix ?? [(1 - 2 * (y * y + z * z)) * sx, 2 * (x * y + z * w) * sx, 2 * (x * z - y * w) * sx, 0, 2 * (x * y - z * w) * sy, (1 - 2 * (x * x + z * z)) * sy, 2 * (y * z + x * w) * sy, 0, 2 * (x * z + y * w) * sz, 2 * (y * z - x * w) * sz, (1 - 2 * (x * x + y * y)) * sz, 0, tx, ty, tz, 1]);
        if (N.mesh !== undefined)
            for (const q of g.meshes[N.mesh].primitives) {
                if ((q.mode ?? 4) !== 4)
                    continue;
                if (q.extensions?.['KHR_draco_mesh_compression'])
                    throw new Error('Draco sıkıştırması desteklenmiyor. Meshopt ya da sıkıştırmasız dışa aktar');
                const P = (await oku(q.attributes['POSITION'])).v, Nn = q.attributes['NORMAL'] === undefined ? null : (await oku(q.attributes['NORMAL'])).v, U = q.attributes['TEXCOORD_0'] === undefined ? null : (await oku(q.attributes['TEXCOORD_0'])).v;
                const I = q.indices === undefined ? Uint32Array.from({ length: P.length / 3 }, (_, i) => i) : Uint32Array.from((await oku(q.indices)).v);
                for (let i = 0; i < P.length; i += 3)
                    for (const [d_, t] of [[P, 1], [Nn, 0]])
                        if (d_) {
                            const a = d_[i], c = d_[i + 1], e = d_[i + 2];
                            for (let k = 0; k < 3; k++)
                                d_[i + k] = M[k] * a + M[4 + k] * c + M[8 + k] * e + M[12 + k] * t;
                        }
                par.push({ p: P, n: Nn, uv: U, i: I, mal: q.material ?? -1 });
            }
        for (const c of N.children ?? [])
            await gez(c, M);
    };
    for (const k of g.scenes?.[g.scene ?? 0]?.nodes ?? (g.nodes ?? []).map((_, i) => i))
        await gez(k, BIR);
    if (!par.length)
        throw new Error('Dosyada üçgen yok');
    const nk = par.reduce((a, q) => a + q.p.length / 3, 0), ni = par.reduce((a, q) => a + q.i.length, 0), A = { p: new Float32Array(nk * 3), n: new Float32Array(nk * 3), uv: new Float32Array(nk * 2), i: new Uint32Array(ni), renk: null };
    let o = 0, oi = 0;
    for (const q of par) {
        A.p.set(q.p, o * 3);
        if (q.uv)
            A.uv.set(q.uv, o * 2);
        for (let k = 0; k < q.i.length; k++) {
            const x = q.i[k];
            if (x >= q.p.length / 3)
                throw new Error('Üçgen listesi bozuk');
            A.i[oi + k] = x + o;
        }
        oi += q.i.length;
        if (q.n)
            A.n.set(q.n, o * 3);
        o += q.p.length / 3;
    }
    if (par.some(q => !q.n))
        normaller(A);
    for (let i = 0; i < A.n.length; i += 3) {
        const l = Math.hypot(A.n[i], A.n[i + 1], A.n[i + 2]) || 1;
        for (let k = 0; k < 3; k++)
            A.n[i + k] /= l;
    }
    const buy = par.reduce((a, q) => q.i.length > a.i.length ? q : a), ti = g.materials?.[buy.mal]?.pbrMetallicRoughness?.baseColorTexture?.index;
    if (ti !== undefined) {
        const t = g.textures[ti], r = g.images?.[t.extensions?.['EXT_texture_webp']?.source ?? t.source ?? -1];
        if (r?.bufferView !== undefined)
            A.renk = { tur: r.mimeType ?? 'image/png', bayt: (await bak(r.bufferView)).v };
    }
    return A;
}
function normaller(a) { a.n.fill(0); const p = a.p; for (let t = 0; t < a.i.length; t += 3) {
    const x = a.i[t] * 3, y = a.i[t + 1] * 3, z = a.i[t + 2] * 3, ux = p[y] - p[x], uy = p[y + 1] - p[x + 1], uz = p[y + 2] - p[x + 2], vx = p[z] - p[x], vy = p[z + 1] - p[x + 1], vz = p[z + 2] - p[x + 2], nx = uy * vz - uz * vy, ny = uz * vx - ux * vz, nz = ux * vy - uy * vx;
    for (const k of [x, y, z]) {
        a.n[k] += nx;
        a.n[k + 1] += ny;
        a.n[k + 2] += nz;
    }
} }
/** Bizim modelin deri köşeleri üstünde ızgara: en yakın köşe araması. bayt: 40 baytlık köşe dizisi. */
export class Deri {
    bayt;
    adim;
    bas;
    son;
    dv;
    static H = 0.02;
    static N = 1 << 15;
    no;
    p;
    constructor(bayt, adim, sinir) {
        this.bayt = bayt;
        this.adim = adim;
        this.dv = new DataView(bayt.buffer, bayt.byteOffset, bayt.byteLength);
        const l = [], n = bayt.length / adim;
        for (let i = 0; i < n; i++)
            if (bayt[i * adim + 28] === 0 && sinir(this.dv.getFloat32(i * adim + 4, true)))
                l.push(i);
        this.no = Uint32Array.from(l);
        this.p = new Float32Array(l.length * 3);
        this.bas = new Int32Array(Deri.N).fill(-1);
        this.son = new Int32Array(l.length);
        l.forEach((i, k) => { for (let j = 0; j < 3; j++)
            this.p[k * 3 + j] = this.dv.getFloat32(i * adim + j * 4, true); const h = this.kar(Math.floor(this.p[k * 3] / Deri.H), Math.floor(this.p[k * 3 + 1] / Deri.H), Math.floor(this.p[k * 3 + 2] / Deri.H)); this.son[k] = this.bas[h]; this.bas[h] = k; });
    }
    kar(x, y, z) { return (Math.imul(x, 73856093) ^ Math.imul(y, 19349663) ^ Math.imul(z, 83492791)) & (Deri.N - 1); }
    /** En yakın 4 köşe; c: numaralar, u: uzaklık kareleri. Halka halka genişler, 12 cm'den uzağa bakmaz. */
    bul(x, y, z, c, u) { c.fill(-1); u.fill(1e9); const H = Deri.H, X = Math.floor(x / H), Y = Math.floor(y / H), Z = Math.floor(z / H); for (let r = 0; r <= 6; r++) {
        if (c[3] >= 0 && u[3] < ((r - 1) * H) ** 2)
            break;
        for (let i = -r; i <= r; i++)
            for (let j = -r; j <= r; j++)
                for (let k = -r; k <= r; k++) {
                    if (Math.max(Math.abs(i), Math.abs(j), Math.abs(k)) !== r)
                        continue;
                    for (let e = this.bas[this.kar(X + i, Y + j, Z + k)]; e >= 0; e = this.son[e]) {
                        const dx = this.p[e * 3] - x, dy = this.p[e * 3 + 1] - y, dz = this.p[e * 3 + 2] - z, d = dx * dx + dy * dy + dz * dz;
                        if (d >= u[3] || c[0] === e || c[1] === e || c[2] === e || c[3] === e)
                            continue;
                        let s = 3;
                        while (s > 0 && u[s - 1] > d) {
                            u[s] = u[s - 1];
                            c[s] = c[s - 1];
                            s--;
                        }
                        u[s] = d;
                        c[s] = e;
                    }
                }
    } }
}
/** Benzerlik dönüşümü (Horn 1987): a noktalarını b noktalarına taşıyan ölçek, dönme, kayma. */
function horn(a, b, n) {
    const ma = [0, 0, 0], mb = [0, 0, 0];
    for (let i = 0; i < n; i++)
        for (let k = 0; k < 3; k++) {
            ma[k] += a[i * 3 + k] / n;
            mb[k] += b[i * 3 + k] / n;
        }
    const S = new Float64Array(9);
    let va = 0;
    for (let i = 0; i < n; i++)
        for (let k = 0; k < 3; k++) {
            const x = a[i * 3 + k] - ma[k];
            va += x * x;
            for (let j = 0; j < 3; j++)
                S[k * 3 + j] += x * (b[i * 3 + j] - mb[j]);
        }
    const [xx, xy, xz, yx, yy, yz, zx, zy, zz] = S;
    const N = [xx + yy + zz, yz - zy, zx - xz, xy - yx, yz - zy, xx - yy - zz, xy + yx, zx + xz, zx - xz, xy + yx, -xx + yy - zz, yz + zy, xy - yx, zx + xz, yz + zy, -xx - yy + zz];
    const kay = N.reduce((m, x) => m + Math.abs(x), 0);
    let q = [1, 0.01, 0.01, 0.01];
    for (let it = 0; it < 300; it++) {
        const r = [0, 0, 0, 0];
        for (let i = 0; i < 4; i++) {
            for (let j = 0; j < 4; j++)
                r[i] += N[i * 4 + j] * q[j];
            r[i] += kay * q[i];
        }
        const l = Math.hypot(...r);
        q = r.map(x => x / l);
    }
    const [w, x, y, z] = q;
    const R = [1 - 2 * (y * y + z * z), 2 * (x * y - z * w), 2 * (x * z + y * w), 2 * (x * y + z * w), 1 - 2 * (x * x + z * z), 2 * (y * z - x * w), 2 * (x * z - y * w), 2 * (y * z + x * w), 1 - 2 * (x * x + y * y)];
    let c = 0;
    for (let k = 0; k < 3; k++)
        for (let j = 0; j < 3; j++)
            c += R[k * 3 + j] * S[j * 3 + k];
    const s = c / va;
    return { s, R, t: mb.map((m, k) => m - s * (R[k * 3] * ma[0] + R[k * 3 + 1] * ma[1] + R[k * 3 + 2] * ma[2])) };
}
/** Taramayı kendi modelimizin üstüne oturtur: önce kaba kutu, sonra en yakın nokta yinelemesi. Yüzü +Z ya da -Z'ye bakan dosya kabul edilir. Tam beden kollar hafif açık (A duruşu) olmalı. */
export function hizala(a, bayt, adim) {
    const lo = [1e9, 1e9, 1e9], hi = [-1e9, -1e9, -1e9];
    for (let i = 0; i < a.p.length; i++) {
        const k = i % 3;
        lo[k] = Math.min(lo[k], a.p[i]);
        hi[k] = Math.max(hi[k], a.p[i]);
    }
    const h = hi[1] - lo[1], tamBeden = h / Math.max(hi[2] - lo[2], 1e-9) > 3;
    const D = new Deri(bayt, adim, y => tamBeden || y > 1.47);
    let ust = 0;
    for (let i = 1; i < D.p.length; i += 3)
        ust = Math.max(ust, D.p[i]);
    // kafa: taramanın üst yarısının en geniş yeri kulaklar arasıdır
    const gen = (p, y0) => { let x0 = 1e9, x1 = -1e9; for (let i = 0; i < p.length; i += 3)
        if (p[i + 1] > y0) {
            x0 = Math.min(x0, p[i]);
            x1 = Math.max(x1, p[i]);
        } return x1 - x0; };
    const s0 = tamBeden ? ust / h : gen(D.p, ust - 0.13) / gen(a.p, hi[1] - h * 0.42);
    const mz = (p, y0) => { let z0 = 1e9, z1 = -1e9; for (let i = 0; i < p.length; i += 3)
        if (p[i + 1] > y0) {
            z0 = Math.min(z0, p[i + 2]);
            z1 = Math.max(z1, p[i + 2]);
        } return (z0 + z1) / 2; };
    const bz = mz(D.p, ust - 0.13), cz = mz(a.p, hi[1] - 0.13 / s0), cx = (lo[0] + hi[0]) / 2;
    const nv = a.p.length / 3, ad = Math.max(1, Math.floor(nv / 2500)), M = Math.floor((nv - 1) / ad) + 1;
    const c = new Int32Array(4), u = new Float32Array(4), A = new Float64Array(M * 3), B = new Float64Array(M * 3), uz = new Float64Array(M), yk = new Int32Array(M);
    let en = null;
    for (const yon of [1, -1]) {
        const p = new Float32Array(a.p.length);
        for (let i = 0; i < p.length; i += 3) {
            p[i] = (a.p[i] - cx) * s0 * yon;
            p[i + 1] = (a.p[i + 1] - hi[1]) * s0 + ust;
            p[i + 2] = (a.p[i + 2] - cz) * s0 * yon + bz;
        }
        let s = s0, hata = 1;
        for (let it = 0; it < 40; it++) {
            for (let k = 0; k < M; k++) {
                const i = k * ad * 3;
                D.bul(p[i], p[i + 1], p[i + 2], c, u);
                yk[k] = c[0];
                uz[k] = c[0] < 0 ? 1 : Math.sqrt(u[0]);
            }
            const sr = Float64Array.from(uz).sort();
            hata = sr[M >> 1];
            const sin = Math.max(sr[Math.floor(M * 0.8)], 0.002);
            let n = 0;
            for (let k = 0; k < M; k++)
                if (uz[k] <= sin && yk[k] >= 0) {
                    for (let j = 0; j < 3; j++) {
                        A[n * 3 + j] = p[k * ad * 3 + j];
                        B[n * 3 + j] = D.p[yk[k] * 3 + j];
                    }
                    n++;
                }
            if (n < 50)
                break;
            const T = horn(A, B, n);
            s *= T.s;
            for (let i = 0; i < p.length; i += 3) {
                const x = p[i], y = p[i + 1], z = p[i + 2];
                for (let k = 0; k < 3; k++)
                    p[i + k] = T.s * (T.R[k * 3] * x + T.R[k * 3 + 1] * y + T.R[k * 3 + 2] * z) + T.t[k];
            }
            if (Math.abs(T.s - 1) < 1e-5 && Math.hypot(...T.t) < 1e-5)
                break;
        }
        if (!en || hata < en.hata)
            en = { p, hata, s };
    }
    a.p.set(en.p);
    normaller(a);
    let alt = 9;
    for (let i = 0; i < a.n.length; i += 3) {
        const l = Math.hypot(a.n[i], a.n[i + 1], a.n[i + 2]) || 1;
        for (let k = 0; k < 3; k++)
            a.n[i + k] /= l;
        alt = Math.min(alt, a.p[i + 1]);
    }
    return { tamBeden, olcek: en.s, hata: en.hata, alt };
}
/** 40 baytlık köşeler: yer, normal, doku yeri kendisinden; kemik, ağırlık, mimik en yakın deri köşelerinden. */
export function kemikle(a, bayt, adim) {
    const D = new Deri(bayt, adim, () => true), nv = a.p.length / 3, o = new Uint8Array(nv * adim), dv = new DataView(o.buffer), c = new Int32Array(4), u = new Float32Array(4), ag = new Float64Array(256), kl = new Int32Array(16);
    for (let i = 0; i < nv; i++) {
        const b = i * adim, x = a.p[i * 3], y = a.p[i * 3 + 1], z = a.p[i * 3 + 2];
        D.bul(x, y, z, c, u);
        if (c[0] < 0)
            throw new Error('Tarama bedenle örtüşmüyor');
        let n = 0, tp = 0;
        for (let k = 0; k < 4; k++) {
            if (c[k] < 0)
                continue;
            const w = 1 / (u[k] + 1e-7), q = D.no[c[k]] * adim;
            for (let j = 0; j < 4; j++) {
                const g = bayt[q + 24 + j] * w;
                if (!g)
                    continue;
                const e = bayt[q + 20 + j];
                if (ag[e] === 0)
                    kl[n++] = e;
                ag[e] += g;
            }
        }
        const s = [];
        for (let k = 0; k < 4; k++) {
            let e = -1;
            for (let j = 0; j < n; j++)
                if (!s.includes(kl[j]) && (e < 0 || ag[kl[j]] > ag[e]))
                    e = kl[j];
            if (e < 0)
                break;
            s.push(e);
            tp += ag[e];
        }
        let kalan = 255;
        for (let k = s.length - 1; k >= 0; k--) {
            const w = k ? Math.round(ag[s[k]] / tp * 255) : kalan;
            o[b + 20 + k] = s[k];
            o[b + 24 + k] = w;
            kalan -= w;
        }
        for (let j = 0; j < n; j++)
            ag[kl[j]] = 0;
        dv.setFloat32(b, x, true);
        dv.setFloat32(b + 4, y, true);
        dv.setFloat32(b + 8, z, true);
        for (let k = 0; k < 3; k++)
            dv.setInt8(b + 12 + k, Math.round(a.n[i * 3 + k] * 127));
        const q = D.no[c[0]] * adim;
        o[b + 15] = bayt[q + 15];
        dv.setUint16(b + 16, Math.round((a.uv[i * 2] % 1 + 1) % 1 * 65535), true);
        dv.setUint16(b + 18, Math.round((a.uv[i * 2 + 1] % 1 + 1) % 1 * 65535), true);
        o[b + 29] = bayt[q + 29];
        o[b + 30] = bayt[q + 30];
        o[b + 31] = 255;
        for (let k = 32; k < 36; k++)
            o[b + k] = bayt[q + k];
        dv.setInt32(b + 36, -1, true);
    }
    return o;
}
export async function sadelestir(a, M) { await M.ready; return KADEME_UCGEN.map((u, k) => a.i.length / 3 <= u ? a.i : M.simplify(a.i, a.p, 3, u * 3, [0.004, 0.012, 0.04][k])[0]); }
