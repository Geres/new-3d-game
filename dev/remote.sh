#!/bin/bash
# remote.sh "check saves" "shot vista" "LOOK=army,hire shot looks" …: кожне завдання йде на окремий сервер GitHub, усі разом ~5-8 хв.
# Береться поточний стан копії (і незбережене теж). Краєвиди: out/vista.json, постаті: out/snaps.json. Наслідки: out/ (знімки) і out/<завдання>.txt
R=$(cd "$(dirname "$0")/.." && pwd); cd "$R"; mkdir -p out; P=Geres/new-3d-game; N=$(git rev-parse --abbrev-ref HEAD); G="$N-$(date +%H%M%S)-$RANDOM"
U=https://github.com/$P.git; B=dev-$N; T=$(git ls-remote $U refs/heads/$B | cut -f1); [ -n "$T" ] && { git cat-file -e $T 2>/dev/null || git fetch -q $U $B; }
export GIT_INDEX_FILE=$(mktemp -u); git read-tree HEAD; git add -A
C=$(git commit-tree $(git write-tree) -p HEAD ${T:+-p $T} -m "тимчасово: $G [skip ci]"); rm -f $GIT_INDEX_FILE; unset GIT_INDEX_FILE
git push -q $U $C:refs/heads/$B 2>/tmp/push.$$ || { cat /tmp/push.$$; exit 1; }
J=$(printf '%s\n' "$@" | python3 -c "import sys,json;print(json.dumps([l.strip() for l in sys.stdin if l.strip()]))")
r(){ [ -f "$1" ] && python3 -c "import json,sys;print(json.dumps(json.load(open(sys.argv[1])),separators=(',',':')))" "$1" || echo '[]'; }
python3 - "$G" "$J" "$(r out/vista.json)" "$(r out/snaps.json)" "$C" > /tmp/$RANDOM$$.json <<'Y'
import json,sys; print(json.dumps(dict(ref='main',inputs=dict(ref=sys.argv[5],tag=sys.argv[1],jobs=sys.argv[2],vista=sys.argv[3],snaps=sys.argv[4]))))
Y
F=$(ls -t /tmp/*$$.json | head -1); gh api -X POST repos/$P/actions/workflows/work.yml/dispatches --input $F || exit 1; rm -f $F
id=; for i in $(seq 90); do sleep 4; id=$(gh api "repos/$P/actions/workflows/work.yml/runs?per_page=20" --jq ".workflow_runs[]|select(.name==\"$G\" or .display_title==\"$G\")|.id" 2>/dev/null | grep -E "^[0-9]+$" | head -1); [ -n "$id" ] && break; done
echo "запуск $id"; :> /tmp/a.$$
got(){ for a in $(gh api "repos/$P/actions/runs/$id/artifacts?per_page=100" --jq '.artifacts[]|select(.name|startswith("out-"))|.id' 2>/dev/null); do grep -qx $a /tmp/a.$$ && continue; gh api repos/$P/actions/artifacts/$a/zip > /tmp/z.$$ && unzip -qo /tmp/z.$$ -d out && echo $a >> /tmp/a.$$ && echo "готово: $(unzip -Z1 /tmp/z.$$ | tr '\n' ' ' | cut -c1-300)"; done; }
# Наслідки кожного завдання з'являються в out/ одразу, щойно його сервер закінчив, інших чекати не треба.
while :; do s=$(gh api repos/$P/actions/runs/$id --jq '.status'); got; [ "$s" = completed ] && break; sleep 12; done; got
gh api repos/$P/actions/runs/$id/jobs --jq '.jobs[]|"\(.conclusion)  \(.name)"'
if [ ! -s /tmp/a.$$ ]; then b=$(gh api repos/$P/actions/runs/$id/jobs --jq '.jobs[]|select(.conclusion=="failure")|.id' | head -1); gh api repos/$P/actions/jobs/$b/logs | grep -aE "error|panic" -A3 | cut -c29-260 | head -40; fi
rm -f /tmp/a.$$ /tmp/z.$$
for j in "$@"; do n=$(echo "$j" | tr -c 'A-Za-z0-9_\n' '-'); echo "== $j"; tail -12 "out/$n.txt" 2>/dev/null | cut -c1-220; done
