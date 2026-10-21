import MilestoneM4

set_option maxRecDepth 8192
set_option maxHeartbeats 4000000

#eval (List.range 32).map (fun cut => (List.range 32).map (fun n => (cut, n, LeanLoomM4.shiftedWindowMass cut n)))
