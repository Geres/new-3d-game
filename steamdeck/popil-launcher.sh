#!/bin/bash
# Лаунчер «Попіл і Присяга» для Steam Deck / Linux.
# Steam запускає саме цей файл, тож гру не треба додавати в Steam повторно.
# Гра складається з розділів (код, таблиці, моделі, музика). Лаунчер звіряє їх зі списком
# на GitHub і завантажує лише ті, що змінилися, а потім запускає гру.
DIR="$HOME/Games/PopilIPrysiaha"
GAME="$DIR/PopilIPrysiaha.x86_64"
REL="${PP_REL:-https://github.com/Geres/new-3d-game/releases/download/latest}"
mkdir -p "$DIR"
cd "$DIR" || exit 1

# В ігровому режимі Steam Deck (gamescope) не показуємо вікон zenity: через них gamescope
# іноді не передає фокус грі — і кнопки геймпада «не працюють».
GAMEMODE=0
if [ -n "$GAMESCOPE_WAYLAND_DISPLAY" ] || [ "$SteamGamepadUI" = "1" ] || [ "$XDG_CURRENT_DESKTOP" = "gamescope" ]; then GAMEMODE=1; fi
HAVE_ZENITY=0
[ "$GAMEMODE" = "0" ] && command -v zenity >/dev/null && HAVE_ZENITY=1
note() { [ "$HAVE_ZENITY" = "1" ] && zenity --info --no-wrap --title="Попіл і Присяга" --text="$1" --timeout=4 2>/dev/null; echo "$1" >&2; }

# лаунчер оновлює сам себе (нова версія діє з наступного запуску; ярлик у Steam не змінюється)
( if curl -fsSL --max-time 8 "$REL/popil-launcher.sh" -o "$DIR/.launcher.new" 2>/dev/null && head -1 "$DIR/.launcher.new" | grep -q '^#!/bin/bash'; then
  cmp -s "$DIR/.launcher.new" "$DIR/popil-launcher.sh" || { chmod +x "$DIR/.launcher.new"; mv -f "$DIR/.launcher.new" "$DIR/popil-launcher.sh"; }
fi
rm -f "$DIR/.launcher.new" ) &

update() {
python3 - "$DIR" "$REL" <<'PY'
import json, os, shutil, subprocess, sys, time, zipfile
d, rel = sys.argv[1:3]
def fetch(url, to, quick=False):
    t = ["--connect-timeout", "2", "--max-time", "5"] if quick else ["--connect-timeout", "8", "--retry", "2"]
    return subprocess.run(["curl", "-fsSL", *t, url, "-o", to]).returncode == 0
new, had = os.path.join(d, ".parts.new"), os.path.join(d, "parts.txt")
if not fetch("%s/parts.json?t=%d" % (rel, time.time()), new, True):
    sys.exit(0)                      # без мережі граємо в те, що є
try: m = json.load(open(new))
except Exception: sys.exit(0)
finally: os.remove(new)
have = {}
if os.path.exists(had):
    have = dict(l.split() for l in open(had) if len(l.split()) == 2)
need = [p for p in m["parts"] if p.get("os", "") in ("", "linux") and have.get(p["n"]) != p["h"]]
if not need: sys.exit(0)
total, done = sum(p["s"] for p in need), 0
tmp = os.path.join(d, ".new")
shutil.rmtree(tmp, ignore_errors=True); os.makedirs(tmp)
for p in need:                       # спершу все завантажити, лише тоді замінювати
    f = os.path.join(tmp, p["f"])
    if not fetch(rel + "/" + p["f"], f) or os.path.getsize(f) != p["s"]:
        shutil.rmtree(tmp, ignore_errors=True)
        sys.exit(3)
    done += p["s"]
    print(min(99, done * 100 // total), flush=True)
for p in need:
    with zipfile.ZipFile(os.path.join(tmp, p["f"])) as z:
        for n in z.namelist():
            to = os.path.realpath(os.path.join(d, n))
            if not to.startswith(os.path.realpath(d) + os.sep) or n.endswith("/"): continue
            os.makedirs(os.path.dirname(to), exist_ok=True)
            with z.open(n) as a, open(to + ".tmp", "wb") as b: shutil.copyfileobj(a, b)
            os.replace(to + ".tmp", to)
    have[p["n"]] = p["h"]
    open(had, "w").write("".join("%s %s\n" % q for q in have.items()))
shutil.rmtree(tmp, ignore_errors=True)
os.chmod(os.path.join(d, "PopilIPrysiaha.x86_64"), 0o755)
open(os.path.join(d, "build.txt"), "w").write(str(m["build"]))
print(100, flush=True)
PY
}
if [ "$HAVE_ZENITY" = "1" ]; then
  update | { IFS= read -r p && { echo "$p"; cat; } | zenity --progress --auto-close --no-cancel --title="Попіл і Присяга" --text="Завантажую нові частини гри…" 2>/dev/null; }
else
  update
fi
# нові обкладинки в бібліотеці Steam: список ігор лише читаємо, змінюємо тільки картинки
covers() {
python3 - "$DIR" <<'PY'
import filecmp, glob, os, re, shutil, struct, sys
d = sys.argv[1]; art = os.path.join(d, "art")
def put(a, b):
    if os.path.exists(a) and not (os.path.exists(b) and filecmp.cmp(a, b, False)):
        os.makedirs(os.path.dirname(b), exist_ok=True); shutil.copyfile(a, b)
put(os.path.join(art, "icon.png"), os.path.join(d, "icon.png"))
for p in {os.path.realpath(p) for r in ("~/.local/share/Steam", "~/.steam/steam") for p in glob.glob(os.path.expanduser(r + "/userdata/*/config/shortcuts.vdf"))}:
    b = open(p, "rb").read()
    for e in re.split(rb"\x08\x08?\x00\d+\x00|^\x00shortcuts\x00\x00\d+\x00", b):
        m = re.search(rb"\x02appid\x00(.{4})", e, re.S | re.I)
        if not m or b"popil-launcher" not in e: continue
        i = struct.unpack("<I", m.group(1))[0]
        for src, suf in (("cover", "p"), ("wide", ""), ("hero", "_hero"), ("logo", "_logo")):
            put(os.path.join(art, src + ".png"), os.path.join(os.path.dirname(p), "grid", "%d%s.png" % (i, suf)))
PY
}
covers 2>/dev/null
whole() { [ -x "$GAME" ] && [ -s "$DIR/libpopil.so" ] && [ -s "$DIR/PopilIPrysiaha.pck" ] && [ -s "$DIR/packs/interface.pck" ]; }
# версія 1.7 і старші приходили одним файлом: без мережі граємо в неї
[ -x "$GAME" ] && [ -s "$DIR/libpopil.so" ] && [ ! -s "$DIR/PopilIPrysiaha.pck" ] && [ "$(stat -c%s "$GAME")" -gt 120000000 ] && ONE=1
[ -n "$ONE" ] || whole || { note "Не вдалося завантажити гру. Перевірте інтернет і спробуйте ще раз."; exit 1; }

# журнал запуску — для діагностики керування й звуку
echo "$(date) gamemode=$GAMEMODE build=$(cat "$DIR/build.txt" 2>/dev/null)" > "$DIR/launch.log"
exec "$GAME" "$@"
