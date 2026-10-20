def LeanLoomM2.fact : Nat → Nat
  | 0 => 1
  | n+1 => (n+1) * fact n
def LeanLoomM2.sumTo : Nat → Nat
  | 0 => 0
  | n+1 => (n+1) + sumTo n
def LeanLoomM2.clampSq (n : Nat) : Nat := if n < 100 then n * n + 1 else n
