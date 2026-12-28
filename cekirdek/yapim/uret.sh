#!/bin/bash
# Modeli ve dokuları kaynaktan üretir (~5 dk).
# bash yapim/uret.sh <MakeHuman kaynak klasörü> <silah2.bin> <silah2-ao.bin> <ara klasör> [python]
set -euo pipefail
K=$(cd "$(dirname "$0")/.." && pwd); mh=$1; sil=$2; ao=$3; ara=$4; py=${5:-python3}
"$py" "$K/yapim/insan.py" "$mh" "$sil" "$ao" "$ara"
"$py" "$K/yapim/ekipman.py" "$ara"
(cd "$K" && node yapim/lod.mjs "$ara" "$ara/insan.bin.gz")
for a in insan.bin.gz deri.webp deri-n.webp deri-n4.webp gozenek.webp kiris.webp renk.webp renk4.webp; do cp "$ara/$a" "$K/web/$a"; done
"$py" "$K/yapim/iskelet.py" "$ara/ara.json" "$K/src/iskelet.rs"
"$py" "$K/yapim/goz.py" "$ara/ara.json" "$K/web/human_realism.wgsl"
echo "Bitti. Göz merkezleri değiştiği için bash derle.sh ile yeniden derle."
