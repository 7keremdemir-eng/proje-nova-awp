"""Safari'nin gölgelendirici denetimini taklit eder: bir giriş noktasının çağrı ağacında adı geçen her genel değişkeni
(aynı adlı yerel değişken olsa da) kullanılmış sayar ve aynı @group/@binding'i paylaşan ikilileri bildirir."""
import re, sys, os
k = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'web')
s = '\n'.join(open(os.path.join(k, a)).read() for a in ('human_realism.wgsl', 'sahne.wgsl')); s = re.sub(r'//[^\n]*', '', s)
gen = {m[3]: (m[1], m[2]) for m in re.finditer(r'@group\((\d+)\)\s*@binding\((\d+)\)\s*var(?:<[^>]*>)?\s*(\w+)', s)}
fn = {}
for m in re.finditer(r'((?:@\w+(?:\([^)]*\))?\s*)*)\bfn\s+(\w+)', s):
    i = s.index('{', m.end()); d = 0
    for j in range(i, len(s)):
        d += (s[j] == '{') - (s[j] == '}')
        if d == 0: break
    fn[m[2]] = (m[1], s[m.end():j])
govde = {a: set(re.findall(r'(?<![.\w])[A-Za-z_]\w*', g)) for a, (_, g) in fn.items()}
modul = set(gen) | set(re.findall(r'^\s*(?:const|override|var<private>|var<workgroup>)\s+(\w+)', s, re.M)) | set(fn) | set(re.findall(r'\bstruct\s+(\w+)', s))
hata = 0
for a, (_, g) in fn.items():
    param = g[:g.index('{')]; yerel = set(re.findall(r'\b(?:let|var|const)\s+(\w+)', g)) | set(re.findall(r'(\w+)\s*:', param))
    for x in sorted(yerel & modul): print(f'gölgeleme: {a} içindeki {x}'); hata += x in gen
for a, (n, _) in fn.items():
    if not re.search(r'@(vertex|fragment|compute)', n): continue
    gor, yig = set(), [a]
    while yig:
        f = yig.pop()
        if f in gor: continue
        gor.add(f); yig += [x for x in govde[f] if x in fn]
    kul = {}
    for f in gor:
        for x in govde[f] & set(gen): kul.setdefault(gen[x], set()).add(x)
    for b, x in kul.items():
        if len(x) > 1: print(f'çakışma: {a} @group({b[0]}) @binding({b[1]}): {sorted(x)}'); hata += 1
print('genel kaynak', len(gen), 'işlev', len(fn), 'hata', hata); sys.exit(hata > 0)
