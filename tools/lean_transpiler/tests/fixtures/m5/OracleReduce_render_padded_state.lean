import LeanLoomRenderPadded

set_option maxRecDepth 8192
set_option maxHeartbeats 4000000
set_option pp.deepTerms true
set_option pp.maxSteps 10000000

#reduce (List.range 33).map (fun n => (n, (LeanLoomRenderPadded.paddedState n).fst, (LeanLoomRenderPadded.paddedState n).snd))
