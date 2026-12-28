/** Uygulama: iki kip. İncele = tek kişiyi yakından gör ve bedenini sür. Oyna = birinci şahıs, yerel ya da gerçek sunucu. */
import { Motor, C } from './motor.js';
import { Cizer, KADEME } from './cizer.js';
import { AgTasima, YerelTasima } from './webtransport_client.js';
import { Ses } from './ses.js';
import { KALIBRASYON, kal, dikeyAci } from './kalibrasyon.js';
const $ = (i) => document.getElementById(i);
const q = new URLSearchParams(location.search);
const kis = (x, a = 0, b = 1) => Math.min(b, Math.max(a, x));
const yaz = (i, t) => { const e = $(i); if (e.textContent !== t)
    e.textContent = t; };
const cv = $('cv');
async function basla() {
    const kok = new URL('../', import.meta.url).href;
    const cek = Math.max(0, Math.min(3, (navigator.hardwareConcurrency || 2) - 2));
    const m = await Motor.ac(kok, q.has('tek') ? 0 : +(q.get('isci') ?? cek), +(q.get('kalabalik') ?? 0));
    const tel = matchMedia('(pointer: coarse)').matches;
    const kad = q.get('kademe') ?? 'orta';
    const r = await Cizer.ac(cv, m, kok, { ...(KADEME[kad] ?? KADEME['yuksek']) }, o => { const e = document.getElementById('dolu'); if (e)
        e.style.width = `${(o * 100).toFixed(0)}%`; });
    r.koptu = () => { if (!sessionStorage.getItem('gpu')) {
        sessionStorage.setItem('gpu', '1');
        location.reload();
    } };
    const sn = $('sinif'), dizi = () => kip === 'incele' && (once === 'kadro' || once === 'hareket');
    if (q.has('sinif'))
        sn.value = q.get('sinif');
    r.sinif = i => i ? (i - (dizi() ? 0 : 1)) % 4 : kip === 'oyna' || dizi() ? 0 : +sn.value;
    $('yukle').remove();
    document.body.classList.add('hazir');
    $('kademe').value = kad;
    let elle = q.has('kademe'), bekle = 0, bol = 0, yukseldi = tel;
    const olcum = [];
    let olc = 0;
    $('hizolc').onclick = () => { olcum.length = 0; olc = performance.now(); $('hizolc').disabled = true; };
    $('kademe').onchange = e => { elle = true; void r.ayarla({ ...KADEME[e.target.value] }); };
    let kip = q.get('kip') === 'oyna' ? 'oyna' : 'incele';
    let tas = null;
    const deg = (i) => +$(i).value;
    // ---- incele
    const ONCE = { yuz: [[0, 1.665, 0.03], 0.62, 24], goz: [[0.03, 1.688, 0.12], 0.17, 24], agiz: [[0, 1.62, 0.13], 0.2, 24], el: [[-0.03, 1.42, 0.36], 0.55, 26], beden: [[0, 0.93, 0], 3.3, 34], ayak: [[0, 0.16, 0.05], 1.15, 28], kol: [[0.1, 1.3, 0.2], 0.9, 28], ust: [[0, 1.38, 0.1], 1.35, 32], kadro: [[0, 0.86, 0], 6.2, 32], hareket: [[0, 0.80, 0], 6.9, 32] };
    let once = q.get('bak') ?? 'yuz';
    let acY = +(q.get('ay') ?? 0.42), acP = +(q.get('ap') ?? 0.03), uz = 1;
    let ates = 0, atesT = 0, dolum = -1, olum = -1, faz = 0;
    const mrk = [...ONCE[once][0]];
    let uzk = ONCE[once][1], fv = ONCE[once][2];
    {
        const h = q.get('hedef')?.split(',').map(Number);
        if (h?.length === 4 && h.every(Number.isFinite)) {
            mrk[0] = h[0];
            mrk[1] = h[1];
            mrk[2] = h[2];
            uzk = h[3];
        }
    } // hedef=x,y,z,uzaklık: bir noktaya yakından bakmak için
    const sec = (k) => { once = k; uz = 1; for (const b of document.querySelectorAll('[data-bak]'))
        b.setAttribute('aria-pressed', String(b.dataset['bak'] === k)); };
    for (const b of document.querySelectorAll('[data-bak]'))
        b.onclick = () => sec(b.dataset['bak']);
    sec(once);
    if (q.has('takim'))
        $('takim').value = q.get('takim');
    for (const i of ['efor', 'tehdit', 'hiz', 'comel', 'nisan', 'silah', 'ten', 'isik', 'kanama', 'pitch', 'egil', 'kayis'])
        if (q.has(i))
            $('s_' + i).value = q.get(i);
    $('b_ates').onclick = () => { atesT = 0.45; };
    $('b_dolum').onclick = () => { if (dolum < 0)
        dolum = 0; };
    $('b_darbe').onclick = () => m.x.darbe_ver(60, 25);
    for (const b of document.querySelectorAll('[data-vur]'))
        b.onclick = () => m.x.vur_ver(+b.dataset['vur'], 0, -1);
    $('b_sar').onclick = () => m.x.biyo_sar(60);
    $('b_ol').onclick = () => { olum = olum < 0 ? 0 : -1; $('b_ol').textContent = olum < 0 ? 'Düşür' : 'Ayağa kaldır'; };
    let sur = null;
    cv.addEventListener('pointerdown', e => { if (kip === 'incele') {
        sur = e.pointerId;
        cv.setPointerCapture(e.pointerId);
    }
    else if (e.pointerType === 'mouse' && document.pointerLockElement !== cv)
        void kilit(); });
    cv.addEventListener('pointerup', () => { sur = null; });
    cv.addEventListener('pointercancel', () => { sur = null; });
    cv.addEventListener('pointermove', e => { if (sur === e.pointerId && kip === 'incele') {
        acY -= e.movementX * 0.006;
        acP = kis(acP + e.movementY * 0.005, -0.9, 1.2);
    } });
    cv.addEventListener('wheel', e => { if (kip === 'incele') {
        uz = kis(uz * Math.exp(e.deltaY * 0.001), 0.35, 3);
        e.preventDefault();
    } }, { passive: false });
    // ---- dışarıdan tarama: .glb ve istenirse yanında fotoğraf dokusu
    $('b_tarama').onclick = () => $('tarama').click();
    $('tarama').onchange = async (e) => { const l = [...(e.target.files ?? [])], g = l.find(f => f.name.toLowerCase().endsWith('.glb')); if (!g) {
        yaz('t_sonuc', 'Bir .glb dosyası seç.');
        return;
    } yaz('t_sonuc', 'Yerleştiriliyor'); try {
        const s = await r.tarama(await g.arrayBuffer(), l.find(f => f.type.startsWith('image/')));
        yaz('t_sonuc', `${s.tamBeden ? 'Tam beden' : 'Baş'} oturdu, ortanca sapma ${(s.hata * 1000).toFixed(1)} mm. Üçgen: ${s.ucgen.join(', ')}.`);
    }
    catch (h) {
        yaz('t_sonuc', h instanceof Error ? h.message : String(h));
    } };
    // ---- ses
    const ses = new Ses(kok + 'ses.bin');
    const uyan = () => ses.uyan();
    addEventListener('pointerdown', uyan);
    addEventListener('keydown', uyan);
    const sesD = $('s_ses');
    const oku = (k) => { try {
        return localStorage.getItem(k);
    }
    catch {
        return null;
    } };
    const sakla = (k, v) => { try {
        localStorage.setItem(k, v);
    }
    catch { /* gizli pencerede saklanamaz */ } };
    sesD.value = oku('cekirdek-ses') ?? '0.8';
    ses.duzeyVer(+sesD.value);
    sesD.oninput = () => { ses.duzeyVer(+sesD.value); sakla('cekirdek-ses', sesD.value); };
    document.addEventListener('visibilitychange', () => { if (document.hidden)
        ses.sus(); });
    const D = m.cikti;
    // ---- maç: süresi ve sonu olan tur; botların becerisi açıkça gösterilir
    const az = matchMedia('(prefers-reduced-motion: reduce)');
    let macT = 0, atis = 0, atisO = -1, isa = 0, basI = 0, skorO = -1, olduO = -1, sk0 = 0, ol0 = 0, vurO = 0, punch = 9, beceri = 0.5, bosO = false;
    const mac = () => +(q.get('sure') ?? kal('turSuresi')), turSay = +(q.get('tur') ?? kal('turSayisi'));
    let turNo = 1, ara = -1, aldi = 0, verdi = 0, tabT = 0, tabAcik = false;
    /** Skor satırları: çekirdeğin çözdüğü tablo (yerel odada ve sunucuda aynı paket). */
    const satirlar = () => { const l = []; for (let i = 0; i < 32; i++) {
        const t = m.x.tablo(i);
        if (t >>> 24)
            l.push({ no: t & 63, takim: t >> 6 & 1, bot: (t >> 7 & 1) === 1, v: t >> 8 & 255, o: t >> 16 & 255 });
    } return l.sort((a, c) => c.v - a.v || a.o - c.o); };
    const takimSkor = () => { const b = D[C.TAKIM]; let k = 0, y = 0; for (const s of satirlar())
        if (s.takim === b)
            k += s.v;
        else
            y += s.v; return [k, y]; };
    const tabYaz = () => { const b = D[C.TAKIM], no = D[C.NO], [k, y] = takimSkor(); const l = satirlar(); const bol = (ad, t, n) => `<table><caption>${ad}, ${n} vuruş</caption><tr><th>Oyuncu</th><th>Vurdu</th><th>Öldü</th></tr>${l.filter(s => (s.takim === b) === t).map(s => `<tr${s.no === no ? ' class="ben"' : ''}><td>${s.no === no ? 'Sen' : `${s.bot ? 'Bot' : 'Oyuncu'} ${s.no}`}</td><td>${s.v}</td><td>${s.o}</td></tr>`).join('')}</table>`; $('skorT').innerHTML = bol('Takımın', true, k) + bol('Rakip', false, y); };
    const tabGoster = (a) => { tabAcik = a; if (a)
        tabYaz(); $('skorT').hidden = !a; };
    const tabloAl = () => { if (tas instanceof YerelTasima)
        m.x.paket_ver(m.x.yerel_tablo()); };
    const becYaz = () => { m.x.bot_beceri(beceri); yaz('o_bot', tas instanceof YerelTasima ? `Bot becerisi %${(beceri * 100).toFixed(0)}. Vurdukça artar, vuruldukça iner.` : ''); };
    const macBasla = () => { macT = 0; turNo = 1; ara = -1; aldi = verdi = 0; $('tur').hidden = true; atis = isa = basI = 0; atisO = -1; sk0 = ol0 = 0; $('son').hidden = true; };
    /** Tur biter: sonuç 1,2 s görünür, sonra yükleme olmadan yeni tur. Son turda maç kapanır. */
    const turBitir = () => { tabloAl(); const [k, y] = takimSkor(); if (k > y)
        aldi++;
    else if (y > k)
        verdi++; sk0 += D[C.SKOR]; ol0 += D[C.OLDU]; ara = kal('turArasi'); $('tur').innerHTML = `${k > y ? 'Turu aldınız' : k < y ? 'Turu rakip aldı' : 'Tur berabere'}, ${k} - ${y}<small>${turNo < turSay ? `Turlar ${aldi} - ${verdi}. Tur ${turNo + 1} başlıyor` : `Maç bitti, turlar ${aldi} - ${verdi}`}</small>`; $('tur').hidden = false; };
    const turGec = () => { ara = -1; $('tur').hidden = true; if (turNo >= turSay) {
        macBitir();
        return;
    } turNo++; macT = 0; m.x.yerel_tur(); tabloAl(); skorO = olduO = -1; ilk = true; };
    const macBitir = () => { const v = sk0, o = ol0; const en = Math.max(v, +(oku('cekirdek-en') ?? 0)); const yeni = v > +(oku('cekirdek-en') ?? 0); sakla('cekirdek-en', String(en)); yaz('n_vur', String(v)); yaz('n_ol', String(o)); yaz('n_isa', atis ? `%${(100 * Math.min(1, isa / atis)).toFixed(0)} (${isa} / ${atis})` : 'atış yok'); yaz('n_bas', String(basI)); yaz('n_en', `${en} vuruş`); yaz('son_b', aldi > verdi ? `Maçı aldınız, ${aldi} - ${verdi}` : aldi < verdi ? `Maçı rakip aldı, ${verdi} - ${aldi}` : `Maç berabere, ${aldi} - ${verdi}`); yaz('n_not', yeni ? 'Bu maç şimdiye kadarki en iyin.' : 'Burada durmak için iyi bir an. İstersen bir maç daha oyna.'); $('son').hidden = false; tus = tus2 = 0; if (document.pointerLockElement)
        document.exitPointerLock(); };
    // ---- oyna
    let yaw = 0, pitch = 0, tus = 0, tus2 = 0, ilk = true, isabet = 0, isT = 9;
    const TUS = { KeyW: [0, 1], KeyS: [0, 2], KeyA: [0, 4], KeyD: [0, 8], Space: [0, 16], KeyC: [0, 32], ControlLeft: [0, 32], ShiftLeft: [1, 1], KeyR: [1, 2], KeyQ: [1, 4], KeyE: [1, 8], ArrowUp: [0, 1], ArrowDown: [0, 2], ArrowLeft: [0, 4], ArrowRight: [0, 8] };
    const kilit = async () => { try {
        await cv.requestPointerLock({ unadjustedMovement: true });
    }
    catch {
        try {
            await cv.requestPointerLock();
        }
        catch { /* kullanıcı izin vermedi */ }
    } };
    const kilitli = () => document.pointerLockElement === cv;
    const bas = (e, a) => { const t = TUS[e.code]; if (!t || kip !== 'oyna' || e.target instanceof HTMLInputElement)
        return; if (kilitli())
        e.preventDefault(); if (t[0])
        tus2 = a ? tus2 | t[1] : tus2 & ~t[1];
    else
        tus = a ? tus | t[1] : tus & ~t[1]; };
    addEventListener('keydown', e => bas(e, true));
    addEventListener('keydown', e => { if (e.code === 'Tab' && kip === 'oyna' && kilitli()) {
        e.preventDefault();
        if (!e.repeat)
            tabGoster(true);
    } });
    addEventListener('keyup', e => { if (e.code === 'Tab')
        tabGoster(false); });
    $('b_skor').onclick = () => tabGoster(!tabAcik);
    addEventListener('keyup', e => bas(e, false));
    addEventListener('blur', () => { tus = tus2 = 0; tabGoster(false); });
    // pointerrawupdate, mousemove'dan önce gelir: aynı karedeki en taze fare hareketi kullanılır
    const fare = (e) => { if (kip !== 'oyna' || !kilitli())
        return; const h = 0.0011 * deg('s_fare') / (m.cikti[C.NISAN] > 0.5 ? kal('yakinlastirma') : 1); yaw -= e.movementX * h; pitch = kis(pitch - e.movementY * h, -1.45, 1.45); };
    if ('onpointerrawupdate' in cv)
        cv.addEventListener('pointerrawupdate', e => fare(e));
    else
        cv.addEventListener('mousemove', fare);
    document.addEventListener('mousedown', e => { if (kilitli())
        tus |= e.button === 0 ? 64 : e.button === 2 ? 128 : 0; });
    document.addEventListener('mouseup', e => { tus &= ~(e.button === 0 ? 64 : e.button === 2 ? 128 : 0); });
    addEventListener('contextmenu', e => { if (kip === 'oyna')
        e.preventDefault(); });
    document.addEventListener('pointerlockchange', () => { document.body.classList.toggle('kilitli', kilitli()); if (!kilitli())
        tus = tus2 = 0; });
    // dokunmatik: sol yarı yürüme çubuğu (sonuna kadar itince koşar), sağ yarı bakış, sağda düğmeler
    const par = new Map();
    cv.addEventListener('pointerdown', e => { if (kip === 'oyna' && e.pointerType === 'touch') {
        par.set(e.pointerId, { sol: e.clientX < innerWidth * 0.45, x: e.clientX, y: e.clientY });
        cv.setPointerCapture(e.pointerId);
    } });
    cv.addEventListener('pointermove', e => { const d = par.get(e.pointerId); if (!d)
        return; const dx = e.clientX - d.x, dy = e.clientY - d.y; if (d.sol) {
        const u = Math.hypot(dx, dy);
        tus &= ~15;
        tus2 &= ~1;
        if (u > 12) {
            if (dy < -u * 0.38)
                tus |= 1;
            if (dy > u * 0.38)
                tus |= 2;
            if (dx < -u * 0.38)
                tus |= 4;
            if (dx > u * 0.38)
                tus |= 8;
            if (u > 70 && dy < -u * 0.7)
                tus2 |= 1;
        }
    }
    else {
        const h = 0.0042 * deg('s_fare') / (m.cikti[C.NISAN] > 0.5 ? 1.6 : 1);
        yaw -= dx * h;
        pitch = kis(pitch - dy * h, -1.45, 1.45);
        d.x = e.clientX;
        d.y = e.clientY;
    } });
    const birak = (e) => { if (par.get(e.pointerId)?.sol) {
        tus &= ~15;
        tus2 &= ~1;
    } par.delete(e.pointerId); };
    cv.addEventListener('pointerup', birak);
    cv.addEventListener('pointercancel', birak);
    for (const b of document.querySelectorAll('[data-tus]')) {
        const k = +b.dataset['tus'], iki = 'iki' in b.dataset;
        const y = (a) => { if (iki)
            tus2 = a ? tus2 | k : tus2 & ~k;
        else if (k === 128) {
            if (a)
                tus ^= 128;
        }
        else
            tus = a ? tus | k : tus & ~k; b.setAttribute('aria-pressed', String(((iki ? tus2 : tus) & k) !== 0)); };
        b.addEventListener('pointerdown', e => { e.preventDefault(); b.setPointerCapture(e.pointerId); y(true); });
        b.addEventListener('pointerup', () => y(false));
        b.addEventListener('pointercancel', () => y(false));
    }
    $('b_panel').onclick = () => document.body.classList.toggle('kapali');
    const baglan = () => { tas?.kapat(); ilk = true; const u = $('sunucu').value.trim(); olduO = skorO = -1; isabet = -1; atisO = -1; vurO = 0; tas = u ? new AgTasima(m, u, $('ozet').value.trim()) : new YerelTasima(m, 9); becYaz(); };
    $('b_baglan').onclick = () => { baglan(); macBasla(); };
    $('b_tekrar').onclick = () => { baglan(); macBasla(); beceri = kis(beceri); void kilit(); };
    $('b_bitir').onclick = () => { $('son').hidden = true; kipSec('incele'); };
    if (q.has('sunucu'))
        $('sunucu').value = q.get('sunucu');
    if (q.has('ozet'))
        $('ozet').value = q.get('ozet');
    const kipSec = (k) => { kip = k; document.body.dataset['kip'] = k; if (tel)
        document.body.classList.toggle('kapali', k === 'oyna'); $('k_incele').setAttribute('aria-pressed', String(k === 'incele')); $('k_oyna').setAttribute('aria-pressed', String(k === 'oyna')); if (k === 'oyna') {
        if (!tas)
            baglan();
        if (!$('son').hidden) {
            baglan();
            macBasla();
        }
    }
    else if (document.pointerLockElement)
        document.exitPointerLock(); };
    $('k_incele').onclick = () => kipSec('incele');
    $('k_oyna').onclick = () => kipSec('oyna');
    $('b_gir').onclick = () => void kilit();
    kipSec(kip);
    // ---- his tablosu
    $('his').innerHTML = Object.entries(KALIBRASYON).map(([k, v]) => `<tr><th scope="row">${k}</th><td>${v.deger} ${v.birim}</td><td>${v.alt} – ${v.ust}</td><td>${{ olcum: 'ölçüldü', yazin: 'yayın', varsayim: 'varsayım' }[v.kanit]}${v.yer === 'hedef' ? ', oyunda henüz yok' : ''}</td><td>${v.neden}</td></tr>`).join('');
    // ---- kare döngüsü
    let once_ = performance.now(), cpu = 0, fps = 60, say = 0, agT = 0, agG = 0, agA = 0, bG = 0, bA = 0;
    const sabit = q.has('sabit') ? +q.get('sabit') : 0;
    const sure = [];
    $('oto').checked = !sabit;
    const kare = (t) => {
        const gdt = kis((t - once_) / 1000, 0.0005, 0.25);
        once_ = t;
        const dt = sabit || Math.min(gdt, 0.1);
        fps += (1 / gdt - fps) * 0.05;
        const t0 = performance.now();
        const g = m.girdi;
        let n = 1;
        let b;
        if (kip === 'incele') {
            atesT = Math.max(0, atesT - dt);
            faz += dt;
            const tet = atesT > 0 ? 1 : 0;
            if (tet && faz > 0.092) {
                faz = 0;
                ates = (ates + 1) & 0xffff;
            }
            if (dolum >= 0) {
                dolum += dt / 2.3;
                if (dolum > 1)
                    dolum = -1;
            }
            if (olum >= 0)
                olum = Math.min(3, olum + dt);
            const o = ONCE[once];
            const k = 1 - Math.exp(-dt / 0.18);
            for (let i = 0; i < 3; i++)
                mrk[i] += (o[0][i] - mrk[i]) * k;
            uzk += (o[1] * uz - uzk) * k;
            fv += (o[2] - fv) * k;
            const hiz = deg('s_hiz'), li = deg('s_isik');
            g.set([hiz, 0, 0, deg('s_pitch'), 0, 0, 0, li * 260, 0, deg('s_comel'), deg('s_nisan'), deg('s_silah') >= 0.5 ? 1 : 0, dolum, tet, Math.max(deg('s_efor'), hiz * hiz / 26), deg('s_tehdit')]);
            const c = Math.cos(acP);
            const ya = [Math.sin(acY) * c, Math.sin(acP), Math.cos(acY) * c];
            const y0x = dizi() ? 0 : D[C.YER], y0z = dizi() ? 0 : D[C.YER + 2];
            const mz = [y0x + mrk[0], mrk[1] - (dizi() ? 0 : 0.36 * deg('s_comel') * (once === 'beden' ? 0.4 : 1)), y0z + mrk[2]];
            if (!dizi() && once !== 'beden' && once !== 'ayak' && once !== 'kol' && D[C.GOZ + 1] > 0.2) {
                const y0 = once === 'el' ? 1.42 : once === 'ust' ? 1.38 : 1.665;
                if (once === 'agiz') {
                    mz[0] = D[C.GOZ];
                    mz[1] = D[C.GOZ + 1] - 0.068;
                    mz[2] = D[C.GOZ + 2];
                }
                else if (once === 'yuz' || once === 'goz') {
                    mz[0] = D[C.GOZ] + (once === 'goz' ? 0.03 : 0);
                    mz[1] = D[C.GOZ + 1] + (once === 'goz' ? 0 : -0.022);
                    mz[2] = D[C.GOZ + 2] - (once === 'goz' ? 0 : 0.09);
                }
                else
                    mz[1] = y0 + D[C.GOZ + 1] - 1.665;
            }
            g[4] = mz[0] + ya[0] * uzk;
            g[5] = mz[1];
            g[6] = mz[2];
            m.x.durus(deg('s_egil'), deg('s_kayis'));
            if (dizi())
                n = m.x.kadro_karesi(dt, once === 'kadro' ? 0 : 1);
            else {
                m.x.inceleme_karesi(dt, ates, olum, deg('s_kanama'));
                m.kisiler()[10] = deg('s_ten');
                m.kisiler()[11] = +$('takim').value;
            }
            b = { goz: [mz[0] + ya[0] * uzk, mz[1] + ya[1] * uzk, mz[2] + ya[2] * uzk], yaw: Math.atan2(-ya[0], -ya[2]), pitch: -acP, roll: 0, fov: fv * Math.PI / 180 * (innerWidth < innerHeight ? 1.5 : 1), golgeMerkez: [y0x, 0.95, y0z], golgeYari: uzk < 1 ? 0.62 : dizi() ? 4.0 : 1.3, stil: 1, pozlama: dizi() || once === 'beden' || once === 'ayak' || once === 'kol' ? 1.75 : 1.18, isik: li };
            if (uzk < 1)
                b.golgeMerkez = [mz[0], mz[1] - 0.1, mz[2]];
        }
        else {
            if (tas instanceof YerelTasima) {
                tas.gecikme = deg('s_gec');
                tas.kayip = deg('s_kay') / 100;
            }
            tas?.al(dt);
            if (ilk && D[C.HAZIR] > 0.5 && m.x) {
                yaw = Math.atan2(-D[C.YER], -D[C.YER + 2]);
                ilk = false;
            }
            if (!$('son').hidden)
                tus = tus2 = 0;
            const dur = ara >= 0;
            if (q.has('oto')) {
                yaw += dt * 0.5;
                tus = 1 | (Math.floor(t / 900) % 3 === 0 ? 64 : 0);
            }
            g.set([dur ? 0 : tus, dur ? 0 : tus2, yaw, pitch, D[C.GOZ], D[C.GOZ + 1], D[C.GOZ + 2], 900, 1]);
            n = m.x.oyun_karesi(dt);
            tas?.yolla();
            const ni = D[C.NISAN], os = kal('basSallanti'), od = D[C.OLUM] >= 0;
            const du = [D[C.NISANGOZ] + Math.sin(yaw) * 0.10, D[C.NISANGOZ + 1] + D[C.ZEMIN] - D[C.YER + 1], D[C.NISANGOZ + 2] + Math.cos(yaw) * 0.10];
            const e = [0, 1, 2].map(i => { const gr = D[C.GOZ + i]; const s = du[i] + (gr - du[i]) * os; return od ? gr : s + (D[C.GOZR + i] - s) * ni * ni * (3 - 2 * ni); });
            const tk = D[C.TEPME] * kal('geriTepmeKamera');
            b = { goz: od ? [e[0], e[1] + 0.5, e[2]] : e, yaw: yaw + D[C.TEPMEY] * 0.3, pitch: kis(pitch + tk, -1.5, 1.5), roll: od ? 0.25 : 0, fov: -(punch < 0.12 && !az.matches ? kal('vurusGorus') * Math.PI / 180 * (1 - punch / 0.12) ** 2 : 0) + dikeyAci(deg('s_fov') / (1 + (kal('yakinlastirma') - 1) * ni), cv.clientWidth / Math.max(1, cv.clientHeight)), golgeMerkez: [e[0] + Math.sin(yaw) * 7, 1, e[2] + Math.cos(yaw) * 7], golgeYari: 13, stil: 0, pozlama: 0.62, isik: 1 };
            punch += dt;
            const kis_ = D[C.ISABET] !== isabet && isabet >= 0, olum_ = skorO >= 0 && D[C.SKOR] > skorO, bas_ = D[C.BOLGE] === 0;
            if (kis_ || olum_) {
                isT = 0;
                isa += kis_ ? Math.max(0, D[C.ISABET] - isabet) : 0;
                if (bas_ && kis_)
                    basI++;
                $('isabet').setAttribute('class', `oy ${olum_ ? 'olum' : bas_ ? 'bas' : ''}`);
                ses.isabet(olum_ ? 'olum' : bas_ ? 'bas' : 'govde');
                if (olum_ || bas_)
                    punch = 0;
            }
            isabet = D[C.ISABET];
            isT += dt;
            $('isabet').style.opacity = isT < kal('isabetIsareti') * ($('isabet').classList.contains('olum') ? 2 : 1) ? '1' : '0';
            if ($('uyum').checked && tas instanceof YerelTasima) {
                const e0 = beceri;
                if (olum_)
                    beceri = Math.min(1, beceri + kal('botUyum'));
                if (olduO >= 0 && D[C.OLDU] > olduO)
                    beceri = Math.max(0, beceri - kal('botUyum'));
                if (beceri !== e0)
                    becYaz();
            }
            skorO = D[C.SKOR];
            olduO = D[C.OLDU];
            const at_ = D[C.ATES];
            if (atisO >= 0)
                atis += (at_ - atisO) & 0xffff;
            atisO = at_;
            if (D[C.VUR] > 0 && vurO === 0)
                ses.vuruldum();
            vurO = D[C.VUR];
            const bos_ = (tus & 64) !== 0 && D[C.MERMI] === 0 && D[C.DOLUM] < 0;
            if (bos_ && !bosO)
                ses.bos();
            bosO = bos_;
            ses.dinle(e, yaw);
            ses.olaylar(m.olay, D[C.OLAY]);
            if (!od)
                ses.beden(dt, D[C.NABIZ], D[C.SOLUK], D[C.CAN]);
            if ($('son').hidden && D[C.HAZIR] > 0.5) {
                if (kilitli() || tel || q.has('sure'))
                    macT += dt;
                if (tas instanceof YerelTasima) {
                    if (ara >= 0) {
                        ara -= dt;
                        if (ara < 0)
                            turGec();
                    }
                    else if (macT >= mac())
                        turBitir();
                }
            }
            tabT += dt;
            if (tabT > 0.5) {
                tabT = 0;
                tabloAl();
                if (tabAcik)
                    tabYaz();
            }
            $('nisan').style.opacity = String(1 - ni);
        }
        const hc = performance.now() - t0;
        cpu += (hc - cpu) * 0.08;
        r.ciz(n, b, dt);
        sure.push(gdt * 1000);
        if (olc) {
            olcum.push(gdt * 1000);
            $('hizsonuc').textContent = `Ölçülüyor, ${Math.max(0, Math.ceil(10 - (t - olc) / 1000))} sn`;
            if (t - olc > 10000) {
                olc = 0;
                $('hizolc').disabled = false;
                const l = [...olcum].sort((a, c) => a - c), top = l.reduce((a, c) => a + c, 0), gm = r.gpuMs;
                const y = `${kip === 'oyna' ? 'Oyna' : 'İncele'}, ${(l.length / top * 1000).toFixed(0)} kare/s; ortanca ${l[l.length >> 1].toFixed(1)} ms, en yavaş %1 ${l[Math.floor(l.length * 0.99)].toFixed(1)} ms; işlemci ${cpu.toFixed(2)} ms; ekran kartı ${gm.hepsi ? `${gm.hepsi.toFixed(2)} ms (kumaş ${gm.kumas.toFixed(2)}, gölge ${gm.golge.toFixed(2)}, çizim ${gm.ana.toFixed(2)}, son ${gm.son.toFixed(2)})` : 'süresi verilmiyor'}; ${r.en}×${r.boy}, ${$('kademe').value}, ${r.cizilen.kisi} kişi, ${(r.cizilen.ucgen / 1000).toFixed(0)} bin üçgen; ${r.kart || 'kart adı yok'}`;
                $('hizsonuc').textContent = y;
                void navigator.clipboard?.writeText(y).catch(() => undefined);
            }
        }
        if (sure.length > 240)
            sure.shift();
        say++;
        if (t - agT > 250) {
            const s = (t - agT) / 1000;
            agT = t;
            if (tas) {
                bG = (tas.giden - agG) / s;
                bA = (tas.gelen - agA) / s;
                agG = tas.giden;
                agA = tas.gelen;
            }
            const sr = [...sure].sort((a, c) => a - c);
            const v1 = (i, k) => D[i].toFixed(k);
            yaz('o_fps', `${fps.toFixed(0)} kare/s, en yavaş %1 ${(sr[Math.floor(sr.length * 0.99)] ?? 0).toFixed(1)} ms`);
            yaz('hiz', `${fps.toFixed(0)} kare/s, ${r.en} × ${r.boy}`);
            yaz('o_cpu', `${cpu.toFixed(2)} ms${m.cok ? `, ${m.x.isci_sayisi()} yardımcı` : ', tek iş parçacığı'}`);
            yaz('o_gpu', r.gpuMs.hepsi ? `${r.gpuMs.hepsi.toFixed(2)} ms (kumaş ${r.gpuMs.kumas.toFixed(2)}, gölge ${r.gpuMs.golge.toFixed(2)}, ana ${r.gpuMs.ana.toFixed(2)}, deri ve son ${r.gpuMs.son.toFixed(2)})` : 'tarayıcı vermiyor');
            const top = cpu + r.gpuMs.hepsi;
            yaz('o_butce', r.gpuMs.hepsi ? `${top.toFixed(1)} / ${kal('gpuButce')} ms` : '–');
            $('o_butce').dataset['asti'] = String(top > kal('gpuButce'));
            yaz('o_ciz', `${r.cizilen.kisi} kişi, ${(r.cizilen.ucgen / 1000).toFixed(0)} bin üçgen, ${r.cizilen.cagri} çağrı, ${r.en}×${r.boy}`);
            yaz('o_nabiz', `${v1(C.NABIZ, 0)} atım/dk`);
            yaz('o_adr', `%${(D[C.ADR] * 100).toFixed(0)}`);
            yaz('o_spo2', `%${(D[C.SPO2] * 100).toFixed(0)}`);
            yaz('o_lak', `${v1(C.LAKTAT, 1)} mmol/L`);
            yaz('o_sol', `${v1(C.SOLUK, 0)} /dk`);
            yaz('o_beb', `${v1(C.BEBEK, 1)} mm`);
            yaz('o_tit', `${(D[C.TITRE] * 1000).toFixed(1)} mrad`);
            if (kip === 'oyna' && tas) {
                yaz('can', v1(C.CAN, 0));
                yaz('mermi', D[C.DOLUM] >= 0 ? 'dolduruyor' : `${v1(C.MERMI, 0)} / 30`);
                yaz('skor', `Tur ${turNo}/${turSay}, takım ${takimSkor().join(' - ')}`);
                {
                    const kl = Math.max(0, mac() - macT);
                    yaz('sure', tas instanceof YerelTasima ? `${Math.floor(kl / 60)}:${String(Math.floor(kl % 60)).padStart(2, '0')}` : '');
                }
                yaz('nabizh', `nabız ${v1(C.NABIZ, 0)}`);
                yaz('o_ag', `${tas.durum}, ${(bA * 8 / 1000).toFixed(0)} kbit/s iner, ${(bG * 8 / 1000).toFixed(0)} kbit/s çıkar`);
                yaz('o_duz', `${v1(C.DUZELT, 0)} düzeltme, kayma ${(D[C.KAYMA] * 1000).toFixed(1)} mm, ${v1(C.KAYIP, 0)} kayıp görüntü`);
            }
            // Bütçe ekranın kendi hızına göre: 60 Hz ekranda 120 kare için çözünürlük kısılmaz. Önce biraz çözünürlük, sonra kademe, en son yine çözünürlük iner.
            const hz = kis(1000 / (sr[Math.floor(sr.length * 0.1)] ?? 16.7), 60, kal('hedefKare')), h = 1000 / hz * 0.78, sec = $('kademe');
            const yuk_ = r.gpuMs.hepsi || (fps < hz * 0.85 && cpu < 5 ? h * 1.2 : 0);
            if (bekle > 0)
                bekle--;
            else if ($('oto').checked && yuk_ > 0) {
                if (yuk_ > h * 1.08) {
                    const alt = { yuksek: 'orta', orta: 'dusuk' }[sec.value];
                    if (r.olcek > 0.82 || elle || !alt)
                        r.olcek = Math.max(0.5, r.olcek - (yuk_ > h * 1.5 ? 0.12 : 0.05));
                    else {
                        sec.value = alt;
                        void r.ayarla({ ...KADEME[alt] });
                        r.olcek = 1;
                        bekle = 6;
                    }
                }
                else if (yuk_ < h * 0.72 && r.olcek < 1)
                    r.olcek = Math.min(1, r.olcek + 0.05);
                // akıcı başla, güç artıyorsa bir kez yükselt: 3 saniye boyunca bütçenin üçte birinden azı harcanmalı
                bol = yuk_ < h * 0.33 && r.olcek === 1 ? bol + 1 : 0;
                if (bol >= 12 && sec.value === 'orta' && !elle && !yukseldi) {
                    yukseldi = true;
                    bol = 0;
                    bekle = 8;
                    sec.value = 'yuksek';
                    void r.ayarla({ ...KADEME['yuksek'] });
                }
            }
            else if (!$('oto').checked)
                r.olcek = 1;
        }
        requestAnimationFrame(kare);
    };
    requestAnimationFrame(kare);
    Object.assign(globalThis, { cekirdek: { m, r, D, C, sec, bak: (a, p, u = 1) => { acY = a; acP = p; uz = u; }, kipSec, kare: () => say, cpu: () => cpu, ates: () => { atesT = 0.45; }, dolum: (v) => { dolum = v; }, tus: (a, b2 = 0) => { tus = a; tus2 = b2; }, bakis: (y, p) => { yaw = y; pitch = p; }, tas: () => tas, ses, beceri: () => beceri, tur: () => [turNo, ara, macT], tabGoster, satirlar } });
}
basla().catch((e) => { console.error(e); const h = document.getElementById('yukle') ?? document.body.appendChild(document.createElement('div')); h.id = 'yukle'; h.innerHTML = '<p></p>'; h.firstElementChild.textContent = 'Açılamadı. ' + (e instanceof Error ? e.message : String(e)); });
