import LeanLoomRenderMixed

set_option maxRecDepth 8192
set_option maxHeartbeats 4000000
set_option pp.deepTerms true
set_option pp.maxSteps 10000000

#reduce (List.range 33).map (fun n => (n, (LeanLoomRenderMixed.mixedState n).fst, (LeanLoomRenderMixed.mixedState n).snd))
