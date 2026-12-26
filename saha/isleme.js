// Saha: son görüntü işlemi. Sahne geniş ışık aralığında bir tampona çizilir; parlak yerler hafifçe taşar, güneş görünüyorsa ışık demeti düşer,
// haritanın renk tonu ve keskinlik tek geçişte uygulanır. Yalnız en iyi görüntü kademesinde çalışır: cihaz zorlanınca ilk kapanan budur.
// Rakibin seçilmesini bozmamak için kenar karartma, bulanıklık, renk kayması ve tanecik yoktur; taşma yalnız gerçekten parlak yerden gelir.
import * as T from './three.module.min.js';
const VS = 'varying vec2 v; void main() { v = uv; gl_Position = vec4( position.xy, 0., 1. ); }';
const gecis = (fs, u) => new T.ShaderMaterial({ vertexShader: VS, fragmentShader: 'varying vec2 v;\n' + fs, uniforms: u, depthTest: false, depthWrite: false, toneMapped: false, blending: T.NoBlending });
/** Haritaların tonu: gölge ve ışık rengi, doygunluk, karşıtlık. Liman ikindi, Fabrika nötr, Kasaba sıcak taş, Gar soğuk kış */
const TON = [{ g: [.985, 1, 1.03], i: [1.025, 1, .965], d: 1.04, k: .1 }, { g: [.985, 1, 1.025], i: [1.01, 1, .985], d: 1.03, k: .06 }, { g: [.99, .995, 1.03], i: [1.03, 1, .96], d: 1.04, k: .1 }, { g: [.97, 1, 1.05], i: [1.01, 1.005, 1], d: 1.04, k: .12 }];
export class Isleme {
  constructor(r, ornek = 4) {
    this.r = r; const o = { type: T.HalfFloatType, depthBuffer: false, generateMipmaps: false }; this.ana = new T.WebGLRenderTarget(4, 4, { type: T.HalfFloatType, samples: ornek }); this.par = [0, 1, 2, 3].map(() => new T.WebGLRenderTarget(4, 4, o)); this.isin = new T.WebGLRenderTarget(4, 4, o);
    this.cam = new T.OrthographicCamera(-1, 1, 1, -1, 0, 1); this.dort = new T.Mesh(new T.PlaneGeometry(2, 2)); this.dort.frustumCulled = false; this.sah = new T.Scene(); this.sah.add(this.dort); this.v = new T.Vector3();
    // Parlak yerin ayrılması: dört komşunun parlaklığa göre tartılı ortalaması, tek noktanın titremesini keser
    this.ayir = gecis(`uniform sampler2D a; uniform vec2 p; void main() { vec3 t = vec3( 0. ); float w = 0.; for ( int i = 0; i < 4; i ++ ) { vec3 c = min( texture2D( a, v + p * vec2( i < 2 ? -1. : 1., i % 2 == 0 ? -1. : 1. ) ).rgb, vec3( 12. ) ); float l = max( c.r, max( c.g, c.b ) ), k = 1. / ( 1. + l ); t += c * smoothstep( 1.15, 2.6, l ) * k; w += k; } gl_FragColor = vec4( t / w, 1. ); }`, { a: { value: null }, p: { value: new T.Vector2() } });
    this.yay = gecis(`uniform sampler2D a; uniform vec2 p; void main() { vec3 t = texture2D( a, v ).rgb * .227; for ( int i = 0; i < 2; i ++ ) { float d = i == 0 ? 1.385 : 3.231, k = i == 0 ? .316 : .0703; t += ( texture2D( a, v + p * d ).rgb + texture2D( a, v - p * d ).rgb ) * k; } gl_FragColor = vec4( t, 1. ); }`, { a: { value: null }, p: { value: new T.Vector2() } });
    // Işık demeti: gökyüzünün parlak yeri güneşe doğru toplanır, önündeki cisim gölge düşürür
    this.demet = gecis(`uniform sampler2D a; uniform vec2 g; uniform float o; void main() { vec2 d = ( g - v ) / 22.; vec2 q = v; float t = 0., k = 1.; for ( int i = 0; i < 22; i ++ ) { q += d; vec3 c = texture2D( a, clamp( q, 0., 1. ) ).rgb; vec2 u = ( q - g ) * vec2( o, 1. ); t += min( 1., max( 0., dot( c, vec3( .33 ) ) - .62 ) * 1.6 ) * k * smoothstep( .5, .02, length( u ) ); k *= .955; } gl_FragColor = vec4( vec3( t / 14. ), 1. ); }`, { a: { value: null }, g: { value: new T.Vector2() }, o: { value: 1 } });
    this.son = gecis(`uniform sampler2D a, b, c, e; uniform vec2 p; uniform vec3 golge, isik, renk; uniform float poz, doy, kar, dem;
      vec3 aces( vec3 x ) { const mat3 A = mat3( .59719, .07600, .02840, .35458, .90834, .13383, .04823, .01566, .83777 ), B = mat3( 1.60475, -.10208, -.00327, -.53108, 1.10813, -.07276, -.07367, -.00605, 1.07602 ); x = A * ( x * poz / .6 ); x = ( x * ( x + .0245786 ) - .000090537 ) / ( x * ( .983729 * x + .4329510 ) + .238081 ); return clamp( B * x, 0., 1. ); }
      void main() {
        vec3 x = texture2D( a, v ).rgb, n = texture2D( a, v + vec2( 0., p.y ) ).rgb, s = texture2D( a, v - vec2( 0., p.y ) ).rgb, d = texture2D( a, v + vec2( p.x, 0. ) ).rgb, w = texture2D( a, v - vec2( p.x, 0. ) ).rgb;
        vec3 en = max( x, max( max( n, s ), max( d, w ) ) ), az = min( x, min( min( n, s ), min( d, w ) ) ); x = clamp( x + ( x - ( n + s + d + w ) * .25 ) * .28, az, en );   // keskinlik: komşuların aralığını aşmaz, hale bırakmaz
        x += texture2D( b, v ).rgb * .10 + texture2D( c, v ).rgb * .13 + renk * texture2D( e, v ).r * dem;
        x = sRGBTransferOETF( vec4( aces( x ), 1. ) ).rgb;
        // ton ekran uzayında verilir: yumuşak S eğrisi siyahı ezmez, beyazı patlatmaz
        float l = dot( x, vec3( .2126, .7152, .0722 ) ); x = mix( vec3( l ), x, doy ); x *= mix( golge, isik, smoothstep( .15, .8, l ) ); x = clamp( x, 0., 1. ); x = mix( x, x * x * ( 3. - 2. * x ), kar );
        gl_FragColor = vec4( x, 1. ); gl_FragColor.rgb += ( fract( sin( dot( gl_FragCoord.xy, vec2( 12.9898, 78.233 ) ) ) * 43758.5453 ) - .5 ) / 255.;
      }`, { a: { value: null }, b: { value: null }, c: { value: null }, e: { value: null }, p: { value: new T.Vector2() }, golge: { value: new T.Vector3() }, isik: { value: new T.Vector3() }, renk: { value: new T.Color() }, poz: { value: 1 }, doy: { value: 1 }, kar: { value: 1 }, dem: { value: 0 } });
    this.b = new T.Vector2();
  }
  gec(m, hedef) { this.dort.material = m; this.r.setRenderTarget(hedef); this.r.render(this.sah, this.cam); }
  bas() { const { r, b } = this; r.getDrawingBufferSize(b); if (this.ana.width !== b.x || this.ana.height !== b.y) { this.ana.setSize(b.x, b.y); const q = k => [max1(b.x / k), max1(b.y / k)]; this.par.forEach((x, i) => x.setSize(...q(i < 2 ? 4 : 12))); this.isin.setSize(...q(4)); } r.setRenderTarget(this.ana); }
  /** Sahne çizildikten sonra: harita no, kamera, güneşin yönü ve rengi */
  bitir(no, cam, gunes, renk) {
    const { r, par: [p0, p1, p2, p3], v } = this, B = this.b, t = TON[no] || TON[0]; let u = this.ayir.uniforms; u.a.value = this.ana.texture; u.p.value.set(1 / B.x, 1 / B.y); this.gec(this.ayir, p0);
    u = this.yay.uniforms; const y = (a, h, x, z) => { u.a.value = a.texture; u.p.value.set(x / a.width, z / a.height); this.gec(this.yay, h); }; y(p0, p1, 1, 0); y(p1, p0, 0, 1); y(p0, p2, 1, 0); y(p2, p3, 0, 1); y(p3, p2, 1.6, 0); y(p2, p3, 0, 1.6);
    // güneş bakış açısının içinde ya da hemen kenarında mı
    v.copy(gunes).multiplyScalar(100).add(cam.position); const f = cam.getWorldDirection(new T.Vector3()).dot(gunes); v.project(cam); const k = f > 0 ? Math.max(0, 1 - Math.max(0, Math.max(Math.abs(v.x), Math.abs(v.y)) - .8) / .7) : 0; this.dem = k;
    if (k > .02) { const d = this.demet.uniforms; d.a.value = this.ana.texture; d.g.value.set(v.x * .5 + .5, v.y * .5 + .5); d.o.value = B.x / B.y; this.gec(this.demet, this.isin); }
    const s = this.son.uniforms; s.a.value = this.ana.texture; s.b.value = p0.texture; s.c.value = p3.texture; s.e.value = this.isin.texture; s.p.value.set(1 / B.x, 1 / B.y); s.golge.value.set(...t.g); s.isik.value.set(...t.i); s.renk.value.copy(renk); s.poz.value = r.toneMappingExposure; s.doy.value = t.d; s.kar.value = t.k; s.dem.value = .2 * k; this.gec(this.son, null);
  }
  bosalt() { for (const t of [this.ana, this.isin, ...this.par]) t.dispose(); this.ana.setSize(4, 4); }
}
const max1 = x => Math.max(1, Math.round(x));
