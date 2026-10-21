namespace LeanLoomM3

def countBelow (cut : Nat) : Nat → Nat
  | 0 => 0
  | n+1 => countBelow cut n + (if n < cut then 1 else 0)

def sumBelowCut (cut : Nat) : Nat → Nat
  | 0 => 0
  | n+1 => sumBelowCut cut n + (if n < cut then n else 0)

end LeanLoomM3
