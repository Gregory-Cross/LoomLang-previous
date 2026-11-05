#!/bin/bash
# Sequential census build variants. Each writes JSON diagnostics to logs/<name>.json
S=/tmp/claude-0/-home-user-LoomLang/e7a03033-0ad0-5966-af14-03baf9156be1/scratchpad
cd $S/variant/copy
export CARGO_TARGET_DIR=$S/tgt/variants
run() {
  name=$1; lib=$2; prof=$3; feats=$4; extra=$5
  cp $S/variant/lib_$lib.rs src/lib.rs
  args="--locked --lib --message-format=json -j4"
  [ "$prof" = test ] && args="$args --profile test"
  [ "$feats" = all ] && args="$args --all-features"
  start=$(date +%s)
  RUSTFLAGS="--force-warn dead_code --force-warn unused_macros $extra" cargo check $args > $S/logs/$name.json 2> $S/logs/$name.err
  rc=$?
  echo "$name rc=$rc secs=$(( $(date +%s) - start ))" >> $S/logs/variants.txt
}
: > $S/logs/variants.txt
run asis_def asis check def ""
run main_def main check def ""
run pipe_def pipeline check def ""
run pipe_def_test pipeline test def ""
run asis_all asis check all ""
run pipe_all pipeline check all ""
run integ_all integ check all ""
run integ_all_test integ test all ""
run asis_all_test asis test all ""
run integ_all_test_m2 integ test all "--cfg loom_c4_m2_link"
cp $S/variant/lib_asis.rs src/lib.rs
echo DONE >> $S/logs/variants.txt
