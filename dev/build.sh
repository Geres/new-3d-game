#!/bin/bash
# Збирає код гри й кладе бібліотеку в game/bin.
<<<<<<< HEAD
R=$(cd "$(dirname "$0")/.." && pwd); export PATH=~/.cargo/bin:$PATH; cd "$R/rust"; exec 9>/tmp/build.lock; flock 9; export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-$R/rust/target}; cargo build --message-format short 2>&1 | grep -E 'error|warning' | head -${1:-40}; mkdir -p ../game/bin; cp $CARGO_TARGET_DIR/debug/libpopil.so /tmp/lp.$$ && mv -f /tmp/lp.$$ ../game/bin/libpopil.so
=======
R=$(cd "$(dirname "$0")/.." && pwd); export PATH=~/.cargo/bin:$PATH; cd "$R/rust"; exec 9>/tmp/build.lock; flock 9; export CARGO_TARGET_DIR=/home/claude/repo/rust/target; cargo build --message-format short 2>&1 | grep -E 'error|warning' | head -${1:-40}; mkdir -p ../game/bin; cp $CARGO_TARGET_DIR/debug/libpopil.so /tmp/lp.$$ && mv -f /tmp/lp.$$ ../game/bin/libpopil.so
>>>>>>> w/sky
