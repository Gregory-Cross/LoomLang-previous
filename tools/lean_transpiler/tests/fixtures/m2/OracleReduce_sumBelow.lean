import Milestone

set_option maxRecDepth 4096
set_option maxHeartbeats 2000000
set_option pp.deepTerms true

#reduce (List.range 256).map (fun n => (n, LeanLoomM2.sumBelow n))
