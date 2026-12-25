#!/bin/bash
# Встановлення «Попіл і Присяга» на Steam Deck у кілька кліків:
# ставить лаунчер у ~/Games/PopilIPrysiaha, завантажує гру й додає її в Steam (бібліотека → «Не зі Steam»).
set -e
DIR="$HOME/Games/PopilIPrysiaha"
REL="https://github.com/Geres/new-3d-game/releases/download/latest"
mkdir -p "$DIR"
say() { command -v zenity >/dev/null && zenity --info --no-wrap --title="Попіл і Присяга" --text="$1" 2>/dev/null || echo "$1"; }

curl -fsSL "$REL/popil-launcher.sh" -o "$DIR/popil-launcher.sh"
chmod +x "$DIR/popil-launcher.sh"
curl -fsSL "$REL/icon.png" -o "$DIR/icon.png" || true

# перше завантаження гри (з вікном прогресу)
PP_INSTALL_ONLY=1 bash -c "sed 's/^exec .*/exit 0/' '$DIR/popil-launcher.sh' | bash"

# ярлик у меню робочого стола
mkdir -p "$HOME/.local/share/applications"
cat > "$HOME/.local/share/applications/popil-i-prysiaha.desktop" <<DESK
[Desktop Entry]
Name=Попіл і Присяга
Exec=$DIR/popil-launcher.sh
Icon=$DIR/icon.png
Type=Application
Categories=Game;
DESK

# додати гру в Steam (Steam має бути закритий, інакше він перезапише список)
if pgrep -x steam >/dev/null; then
  steam -shutdown >/dev/null 2>&1 || true
  for i in $(seq 1 30); do pgrep -x steam >/dev/null || break; sleep 1; done
fi
python3 - "$DIR" <<'PY'
import os, sys, glob, struct, zlib, shutil
d = sys.argv[1]
exe = '"%s/popil-launcher.sh"' % d
name = "Попіл і Присяга"
def rd(b, i):
    # мінімальний читач бінарного VDF -> (dict, i)
    out = {}
    while True:
        t = b[i]; i += 1
        if t == 8: return out, i
        j = b.index(b"\0", i); k = b[i:j].decode("utf-8", "replace"); i = j + 1
        if t == 0: v, i = rd(b, i)
        elif t == 1: j = b.index(b"\0", i); v = b[i:j].decode("utf-8", "replace"); i = j + 1
        elif t == 2: v = struct.unpack("<I", b[i:i+4])[0]; i += 4
        else: raise ValueError(t)
        out[k] = v
def wr(dct):
    o = b""
    for k, v in dct.items():
        kb = k.encode() + b"\0"
        if isinstance(v, dict): o += b"\0" + kb + wr(v)
        elif isinstance(v, int): o += b"\2" + kb + struct.pack("<I", v & 0xffffffff)
        else: o += b"\1" + kb + str(v).encode() + b"\0"
    return o + b"\x08"
users = glob.glob(os.path.expanduser("~/.local/share/Steam/userdata/*/config")) + glob.glob(os.path.expanduser("~/.steam/steam/userdata/*/config"))
seen = set()
for cfg in users:
    cfg = os.path.realpath(cfg)
    if cfg in seen or "/0/" in cfg: continue
    seen.add(cfg)
    p = os.path.join(cfg, "shortcuts.vdf")
    data = {"shortcuts": {}}
    if os.path.exists(p):
        try:
            b = open(p, "rb").read()
            data, _ = rd(b, 0) if b[:1] == b"\0" else ({"shortcuts": {}}, 0)
        except Exception as e:
            print("список ігор Steam не прочитано, нічого не змінюю:", p, e); continue
        if "shortcuts" not in data: data = {"shortcuts": data}
    sc = data["shortcuts"]
    old = [v for v in sc.values() if isinstance(v, dict) and "popil-launcher" in str(v.get("Exe", v.get("exe", "")))]
    appid = (zlib.crc32((exe + name).encode()) | 0x80000000)
    if old:
        try: appid = int(old[0].get("appid", appid)) & 0xFFFFFFFF
        except Exception: pass
    # обкладинки: <appid>p.png — вертикальна, <appid>.png — широка, _hero — фон, _logo — логотип
    gd = os.path.join(cfg, "grid"); os.makedirs(gd, exist_ok=True)
    for src, suf in (("cover", "p"), ("wide", ""), ("hero", "_hero"), ("logo", "_logo")):
        sp = os.path.join(d, "art", src + ".png")
        if os.path.exists(sp): shutil.copyfile(sp, os.path.join(gd, "%d%s.png" % (appid, suf)))
    if old:
        print("вже є в Steam, обкладинки оновлено:", p); continue
    sc[str(len(sc))] = {"appid": appid, "AppName": name, "Exe": exe, "StartDir": '"%s"' % d, "icon": d + "/icon.png", "ShortcutPath": "",
        "LaunchOptions": "", "IsHidden": 0, "AllowDesktopConfig": 1, "AllowOverlay": 1, "OpenVR": 0, "Devkit": 0, "DevkitGameID": "",
        "DevkitOverrideAppID": 0, "LastPlayTime": 0, "FlatpakAppID": "", "tags": {}}
    if os.path.exists(p): shutil.copyfile(p, p + ".popil-backup")
    open(p, "wb").write(b"\0" + "shortcuts".encode() + b"\0" + wr(sc) + b"\x08")
    print("додано в Steam:", p)
PY
say "Гру встановлено!\n\nПоверніться в ігровий режим (ярлик «Return to Gaming Mode») — гра буде в бібліотеці у розділі «Не зі Steam».\nОновлення гра завантажуватиме сама під час запуску."
