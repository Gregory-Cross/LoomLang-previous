#!/bin/bash
S=/tmp/claude-0/-home-user-LoomLang/e7a03033-0ad0-5966-af14-03baf9156be1/scratchpad
cd $S/variant/copy2
export CARGO_TARGET_DIR=$S/tgt/stop
for v in "run_def:" "run_all:--all-features"; do
  name=${v%%:*}; f=${v#*:}
  start=$(date +%s)
  RUSTFLAGS="--force-warn dead_code --force-warn unused_macros" cargo check --locked --lib --message-format=json -j4 $f > $S/logs/$name.json 2> $S/logs/$name.err
  echo "$name rc=$? secs=$(( $(date +%s) - start ))" >> $S/logs/stop.txt
done
