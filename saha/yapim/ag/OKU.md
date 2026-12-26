İki gerçek tarayıcıyı gecikmesi, kaybı ve kopması ayarlanan bir sanal kabloyla bağlar (Linux, root).
1. `npm i ws`, `python3 kablo.py &`, `ip netns exec agb ip route add default via 10.9.0.1`
2. `node role.cjs <site klasörü> 8140 &` (site ve sahte aktarıcı)
3. `node olc.cjs 8140 ev,wifi,mobil,kotu [kopma saniyeleri] [2]`; `KAPALI=1` doğrudan yolu kapatır, `OLDUR=2` yolu kalıcı öldürür.

Çok kişi ve çok oda (yalnız `role.cjs` ister):
- `node coklu.cjs 8123 8 10 15`: aynı anda 8 oda, 80 kişi. Karışan, kaybolan ya da kopan varsa 1 ile çıkar.
- `node onkisi.cjs 8123 20 [kur]`: gerçek kuran sayfası ve dokuz misafirle 5v5 maç.
- `node kuroda.cjs 5`: bomba modunun oda senaryosu.
