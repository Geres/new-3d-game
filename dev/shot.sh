#!/bin/bash
# shot.sh перевірка: гра з вікном і програмним малюванням; знімки падають у /tmp/s_*.jpg. Займає ~5 ГБ пам'яті: лише ОДИН запуск за раз.
#   краєвиди: /tmp/vista.json = [["home",x,z,поворот,"va",година 0..1],…]; dev/shot.sh vista → /tmp/s_va.jpg
#   вікна:    LOOK=army,hire,skills,map,… dev/shot.sh looks → /tmp/s_l_*.jpg
#   бій:      dev/shot.sh battle → /tmp/s_b0..5.jpg;  ARMY=t_sun,swords ARENA=fort dev/shot.sh arena → /tmp/s_ar_*.jpg
R=$(cd "$(dirname "$0")/.." && pwd); cd "$R/game"; VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json timeout ${T:-500} xvfb-run -a -s "-screen 0 1280x800x24" ~/bin/godot --audio-driver Dummy --windowed --resolution 1280x800 -- --check=$1 2>&1 | grep -aE "panic|shot|SHADER|rror|Killed" -A2 | grep -v UID | tail -30
