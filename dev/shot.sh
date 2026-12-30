#!/bin/bash
# shot.sh перевірка: гра з вікном і програмним малюванням, ~5 ГБ пам'яті, тому запуски чекають у черзі.
# Знімки лягають у <копія>/out/. Що знімати, бере з <копія>/out/vista.json і <копія>/out/snaps.json, якщо вони є.
#   краєвиди: out/vista.json = [["home",x,z,поворот,"va",година 0..1],…]; dev/shot.sh vista → out/s_va.jpg
#   вікна:    LOOK=army,hire dev/shot.sh looks → out/s_l_*.jpg
#   бій:      dev/shot.sh battle → out/s_b0..5.jpg;  ARMY=t_sun,swords ARENA=fort dev/shot.sh arena → out/s_ar_*.jpg
#   постаті:  out/snaps.json = [["id","u:archers","Idle",мить 0..1,поворот,висота,розмір,нахил],…]; dev/shot.sh snaps → out/snaps/id.png (дешево)
R=$(cd "$(dirname "$0")/.." && pwd); mkdir -p "$R/out/snaps"; 
# дешеві знімки постатей мають власну чергу й не чекають краєвидів
if [ "$1" = snaps ]; then exec 9>/tmp/snaps.lock; flock 9; rm -rf /tmp/snaps; else exec 9>/tmp/heavy.lock; flock 9; rm -f /tmp/s_*.jpg; fi
 [ -f "$R/out/vista.json" ] && cp "$R/out/vista.json" /tmp/vista.json; [ -f "$R/out/snaps.json" ] && cp "$R/out/snaps.json" /tmp/snaps.json
G=~/bin/godot; [ -x $G ] || G=/home/claude/bin/godot
cd "$R/game"; VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json timeout ${T:-700} nice -n 17 xvfb-run -a -s "-screen 0 ${RES:-1280x800}x24" $G --audio-driver Dummy --windowed --resolution ${RES:-1280x800} -- --check=$1 > "$R/out/shot.log" 2>&1; grep -aE "panic|^shot|SHADER|SCRIPT ERROR|Killed" -A2 "$R/out/shot.log" | grep -v UID | tail -30; if [ "$1" = snaps ]; then cp /tmp/snaps/*.png "$R/out/snaps/" 2>/dev/null; else mv /tmp/s_*.jpg "$R/out/" 2>/dev/null; fi; ls -t "$R/out" | head -12 | tr '\n' ' '
