import LeanLoomPair1

set_option maxRecDepth 8192
set_option maxHeartbeats 4000000

#eval (List.range 33).map (fun n => (n, (LeanLoomPair1.momentsState n).fst, (LeanLoomPair1.momentsState n).snd))
