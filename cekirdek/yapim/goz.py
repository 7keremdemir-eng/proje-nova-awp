"""ara.json daki göz merkezini gölgelendiriciye yazar. Kullanım: python goz.py ara.json human_realism.wgsl"""
import json,re,sys
j=json.load(open(sys.argv[1])); a,b=j['goz']; x=(a[0]-b[0])/2; m=f"{x:.5f}, {(a[1]+b[1])/2:.5f}, {(a[2]+b[2])/2:.5f}"
p=sys.argv[2]; s=open(p).read(); s,n=re.subn(r"let mer = select\([^;]*;", f"let mer = select(vec3f(-{m}), vec3f({m}), g.p.x > 0.0);", s); assert n==1; open(p,'w').write(s); print('göz merkezi',m)
