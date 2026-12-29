#!/bin/bash
# Складає гру з розділів. Запуск із кореня репозиторію після експорту повної збірки:
#   dist/build.sh <тека з повною збіркою> <тека шаблонів Godot> <номер збірки> <куди>
set -e
FULL=$(realpath "$1"); TPL=$(realpath "$2"); BUILD=$3; mkdir -p "$4"; OUT=$(realpath "$4"); ROOT=$(pwd)
VER=$(grep -m1 -oP '^version = "\K[^"]+' rust/Cargo.toml)
T=$OUT/tree; rm -rf "$T"; mkdir -p "$T"/{core,data,music,sounds,tools,engine-windows,engine-linux,code-windows,code-linux} "$OUT/release"
# моделі по розділах вибирає сама гра з повної збірки
"$FULL/PopilIPrysiaha.x86_64" --headless -- --check=split="$OUT/pcks"
for p in characters animals nature village props voice interface; do mkdir -p "$T/$p/packs"; mv "$OUT/pcks/$p.pck" "$T/$p/packs/"; done
mv "$OUT/pcks/core.pck" "$T/core/PopilIPrysiaha.pck"; rmdir "$OUT/pcks"
mkdir "$T/data/data" "$T/music/music" "$T/sounds/sounds"
cp -r rust/data/*.json rust/data/lands "$T/data/data/"
cp game/assets/music/*.ogg "$T/music/music/"
cp game/assets/sfx/*.ogg "$T/sounds/sounds/"
cp dist/Onovyty-hru.cmd dist/onovyty.ps1 "$T/tools/"
mkdir "$T/docs"; cp dist/CHYTAI.txt CREDITS.md "$T/docs/"; mkdir "$T/docs/mods"; echo "Сюди клади власні зміни. Як саме, написано у файлі CHYTAI.txt." > "$T/docs/mods/README.txt"
cp "$TPL/windows_release_x86_64.exe" "$T/engine-windows/PopilIPrysiaha.exe"
cp "$TPL/linux_release.x86_64" "$T/engine-linux/PopilIPrysiaha.x86_64"; chmod +x "$T/engine-linux/PopilIPrysiaha.x86_64"
cp game/bin/popil.dll "$T/code-windows/"
cp game/bin/libpopil.so "$T/code-linux/"
# обкладинки для бібліотеки Steam Deck: лаунчер сам кладе їх на місце
mkdir -p "$T/art-linux/art"; cp steamdeck/art/*.png "$T/art-linux/art/"; cp game/icon.png "$T/art-linux/art/icon.png"
# список розділів: гра оновлює лише ті, у яких змінився відбиток
python3 - "$T" "$OUT/release" "$BUILD" "$VER" <<'PY'
import hashlib, json, os, sys, zipfile
t, out, build, ver = sys.argv[1:]
parts = []
for n in sorted(os.listdir(t)):
    fs = sorted(os.path.relpath(os.path.join(r, f), f"{t}/{n}") for r, _, l in os.walk(f"{t}/{n}") for f in l)
    h = hashlib.sha256()
    z = zipfile.ZipFile(f"{out}/part-{n}.zip", "w", zipfile.ZIP_DEFLATED, compresslevel=6)
    for f in fs:
        b = open(f"{t}/{n}/{f}", "rb").read()
        h.update(f.encode() + b"\0" + hashlib.sha256(b).digest())
        i = zipfile.ZipInfo(f, (2026, 1, 1, 0, 0, 0)); i.compress_type = zipfile.ZIP_DEFLATED; i.external_attr = 0o755 << 16 if f.endswith("x86_64") else 0o644 << 16
        z.writestr(i, b)
    z.close()
    os_ = "windows" if n.endswith("windows") or n == "tools" else "linux" if n.endswith("linux") else ""
    parts.append(dict(n=n, f=f"part-{n}.zip", s=os.path.getsize(f"{out}/part-{n}.zip"), h=h.hexdigest()[:32], os=os_))
json.dump(dict(build=int(build), ver=ver, parts=parts), open(f"{out}/parts.json", "w"), ensure_ascii=False, indent=1)
for p in parts: print(f'{p["n"]:16}{p["s"] / 1e6:8.1f} МБ')
PY
for os in windows linux; do
  D=$OUT/$os; rm -rf "$D"; mkdir "$D"
  python3 - "$OUT/release/parts.json" $os > "$D/parts.txt" <<'PY'
import json, sys
for p in json.load(open(sys.argv[1]))["parts"]:
    if p["os"] in ("", sys.argv[2]): print(p["n"], p["h"])
PY
  for n in $(cut -d' ' -f1 "$D/parts.txt"); do cp -r "$T/$n/." "$D/"; done
done
(cd "$OUT/windows" && zip -qr "$OUT/release/PopilIPrysiaha-Windows.zip" .)
echo "{\"build\": $BUILD, \"ver\": \"$VER\"}" > "$OUT/release/version.json"
rm -rf "$T"
