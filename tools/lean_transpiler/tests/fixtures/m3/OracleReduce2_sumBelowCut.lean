import MilestoneM3

set_option maxRecDepth 8192
set_option maxHeartbeats 4000000
set_option pp.deepTerms true
set_option pp.maxSteps 10000000

#reduce (List.range 32).map (fun cut => (List.range 32).map (fun n => (cut, n, LeanLoomM3.sumBelowCut cut n)))
