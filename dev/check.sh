#!/bin/bash
# check.sh назва [рядків]: перевірка без вікна. Назви шукай у rust/src/check.rs (has("...")). Успіх: рядок CHECK DONE і жодного panic.
R=$(cd "$(dirname "$0")/.." && pwd); cd "$R/game"; exec 8>/tmp/check.lock; flock 8; rm -f /tmp/h.log ~/.local/share/PopilIPrysiaha/settings.cfg; timeout ${LIMIT:-420} script -qfc "$HOME/bin/godot --headless -- --check=$1" /tmp/h.log >/dev/null &
for i in $(seq 1 ${LIMIT:-420}); do sleep 1; kill -0 $! 2>/dev/null || break; if grep -aq "panic src" /tmp/h.log; then sleep 1; pkill -f -- "--check=$1"; break; fi; done; wait 2>/dev/null
grep -avE '^\s*$|^Godot|Initialize|RID alloc|leaked at exit|ObjectDB|resources still|^\S*\s+at:|Parameter "material|Script (started|done)' /tmp/h.log | cut -c1-330 | tail -${2:-40}
