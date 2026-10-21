import MilestoneM4

set_option maxRecDepth 8192
set_option maxHeartbeats 4000000
set_option pp.deepTerms true
set_option pp.maxSteps 10000000

#reduce (List.range 23).map (fun n => (n, LeanLoomM4.regularizedPrefixEnergy n))
