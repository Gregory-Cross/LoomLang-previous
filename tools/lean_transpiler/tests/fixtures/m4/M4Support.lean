-- PROPOSED F0131 support-library source. Never compiled or exported in this paper packet.
-- Support bodies reproduce admitted examples; their records in this module
-- still need fresh capture, custody and structural classification.

def LeanLoomM1.bump (n : Nat) : Nat := Nat.succ n

def LeanLoomM2.triple (n : Nat) : Nat :=
  Nat.rec (motive := fun _ => Nat) Nat.zero
    (fun _ acc => Nat.succ (Nat.succ (Nat.succ acc))) n

def LeanLoomM2.sumTo : Nat → Nat
  | 0 => 0
  | n+1 => (n+1) + sumTo n

def LeanLoomM2.clampSq (n : Nat) : Nat :=
  if n < 100 then n * n + 1 else n

namespace LeanLoomM3

def countBelow (cut : Nat) : Nat → Nat
  | 0 => 0
  | n+1 => countBelow cut n + (if n < cut then 1 else 0)

def sumBelowCut (cut : Nat) : Nat → Nat
  | 0 => 0
  | n+1 => sumBelowCut cut n + (if n < cut then n else 0)

end LeanLoomM3

