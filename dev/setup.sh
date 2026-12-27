#!/bin/bash
# Готує чисту машину: Godot, Rust, збірка, імпорт. Повторний запуск безпечний.
set -e
R=$(cd "$(dirname "$0")/.." && pwd); G=$(grep -m1 -oE 'GODOT: *[0-9][^ ]*' "$R"/.github/workflows/*.yml | awk '{print $NF}'); mkdir -p ~/bin
[ -x ~/bin/godot ] || { cd /tmp; curl -fsSL -o g.zip https://github.com/godotengine/godot/releases/download/$G/Godot_v${G}_linux.x86_64.zip; unzip -qo g.zip; mv Godot_v${G}_linux.x86_64 ~/bin/godot; chmod +x ~/bin/godot; }
command -v cargo >/dev/null || curl -fsSL https://sh.rustup.rs | sh -s -- -y --profile minimal
command -v xvfb-run >/dev/null && [ -e /usr/share/vulkan/icd.d/lvp_icd.json ] || { apt-get update -q && apt-get install -yq xvfb mesa-vulkan-drivers; }
python3 -c "import cv2, numpy" 2>/dev/null || pip install --break-system-packages -q opencv-python-headless numpy
"$R"/dev/build.sh; ~/bin/godot --headless --path "$R/game" --import > /tmp/import.log 2>&1 || true
~/bin/godot --headless --path "$R/game" --import >> /tmp/import.log 2>&1 || true
echo "готово: dev/check.sh saves; dev/shot.sh"
