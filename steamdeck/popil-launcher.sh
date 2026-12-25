#!/bin/bash
# Лаунчер «Попіл і Присяга» для Steam Deck / Linux.
# Steam запускає саме цей файл — він ніколи не змінюється, тож гру не треба додавати в Steam повторно.
# Лаунчер перевіряє нову версію на GitHub, за потреби завантажує її й запускає гру.
DIR="$HOME/Games/PopilIPrysiaha"
GAME="$DIR/PopilIPrysiaha.x86_64"
LIB="$DIR/libpopil.so"      # код гри; має бути тієї самої збірки, що й гра
REL="https://github.com/Geres/new-3d-game/releases/download/latest"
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
# (у фоні — запуск гри не чекає на мережу)
( if curl -fsSL --max-time 8 "$REL/popil-launcher.sh" -o "$DIR/.launcher.new" 2>/dev/null && head -1 "$DIR/.launcher.new" | grep -q '^#!/bin/bash'; then
  cmp -s "$DIR/.launcher.new" "$DIR/popil-launcher.sh" || { chmod +x "$DIR/.launcher.new"; mv -f "$DIR/.launcher.new" "$DIR/popil-launcher.sh"; }
fi
rm -f "$DIR/.launcher.new" ) &

# без мережі не чекаємо довго: 2 с на з'єднання, 5 с усього
remote=$(curl -fsSL --connect-timeout 2 --max-time 5 "$REL/version.json?t=$(date +%s)" 2>/dev/null)
rbuild=$(printf '%s' "$remote" | python3 -c 'import json,sys; print(json.load(sys.stdin).get("build",0))' 2>/dev/null || echo 0)
rver=$(printf '%s' "$remote" | python3 -c 'import json,sys; v=json.load(sys.stdin); print(v.get("ver",v.get("build","")))' 2>/dev/null)
lbuild=$(cat "$DIR/build.txt" 2>/dev/null || echo 0)

if [ ! -x "$GAME" ] || [ ! -s "$LIB" ] || { [ "$rbuild" -gt 0 ] 2>/dev/null && [ "$rbuild" -gt "$lbuild" ] 2>/dev/null; }; then
  tmp="$GAME.download"
  if [ "$HAVE_ZENITY" = "1" ]; then
    ( curl -fL --progress-bar "$REL/PopilIPrysiaha.x86_64" -o "$tmp" 2>&1 | stdbuf -oR -eR tr '\r' '\n' | grep --line-buffered -oE '[0-9]+\.[0-9]' | sed -u 's/\..*//' ) \
      | zenity --progress --auto-close --no-cancel --title="Попіл і Присяга" --text="Завантажую версію $rver…" 2>/dev/null
  else
    curl -fL "$REL/PopilIPrysiaha.x86_64" -o "$tmp"
  fi
  curl -fsSL "$REL/libpopil.so" -o "$LIB.download"
  if [ -s "$tmp" ] && [ "$(stat -c%s "$tmp")" -gt 10000000 ] && [ -s "$LIB.download" ]; then
    chmod +x "$tmp" && mv -f "$LIB.download" "$LIB" && mv -f "$tmp" "$GAME" && echo "$rbuild" > "$DIR/build.txt"
  else
    rm -f "$tmp" "$LIB.download"
    { [ -x "$GAME" ] && [ -s "$LIB" ]; } || { note "Не вдалося завантажити гру. Перевірте інтернет і спробуйте ще раз."; exit 1; }
  fi
fi

# журнал запуску — для діагностики керування й звуку
echo "$(date) gamemode=$GAMEMODE build=$(cat "$DIR/build.txt" 2>/dev/null)" > "$DIR/launch.log"
exec "$GAME" "$@"
