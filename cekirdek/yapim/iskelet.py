"""ara.json -> src/iskelet.rs (kemik sırası, dinlenme konumları).  python iskelet.py ara.json ../src/iskelet.rs"""
import json, sys
H = json.load(open(sys.argv[1])); f = lambda a: '[' + ', '.join(f'{x:.5f}' for x in a) + ']'; ad = lambda k: k.upper().replace('.', '_').replace('-', '_')
o = ['//! yapim/iskelet.py üretir; elle değiştirme. Kaynak iskelet: MakeHuman (CC0).', '#![allow(dead_code)]', f'pub const NK: usize = {len(H["kemik"])};', f'pub const AGIZ: f32 = {H["agiz"]:.5f};']
o += [f'pub const {ad(k)}: usize = {i};' for i, k in enumerate(H['kemik'])]
o += [f'pub static BAS: [[f32; 3]; NK] = [{", ".join(map(f, H["bas"]))}];', f'pub static UC: [[f32; 3]; NK] = [{", ".join(map(f, H["uc"]))}];', f'pub static ATA: [i16; NK] = {H["ata"]};', f'pub static GOZ: [[f32; 4]; 2] = [{", ".join(map(f, H["goz"]))}];']
open(sys.argv[2], 'w').write('\n'.join(o) + '\n')
