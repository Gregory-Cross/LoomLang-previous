import LeanLoomRenderPell

set_option maxRecDepth 8192
set_option maxHeartbeats 4000000

#eval (List.range 33).map (fun n => (n, (LeanLoomRenderPell.pellState n).fst, (LeanLoomRenderPell.pellState n).snd))
