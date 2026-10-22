/-! Claude D card 0064: target-envelope depth controls (algorithm-only). -/

namespace LeanLoomPairDepth

-- 25 additions over p.fst: the emitted target's depth is 32, exactly the cap (admitted and run).
def atCap (n : Nat) : PProd Nat Nat :=
  Nat.rec (motive := fun _ => PProd Nat Nat)
    (PProd.mk 0 1)
    (fun _ p => PProd.mk (p.fst + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1) (p.snd + p.fst)) n

-- The same update read through the second lane (admitted and run).
def atCapValue (n : Nat) : Nat :=
  (Nat.rec (motive := fun _ => PProd Nat Nat)
    (PProd.mk 0 1)
    (fun _ p => PProd.mk (p.fst + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1) (p.snd + p.fst)) n).snd

-- 26 additions: depth 33, one beyond the cap (refused).
def overCap (n : Nat) : PProd Nat Nat :=
  Nat.rec (motive := fun _ => PProd Nat Nat)
    (PProd.mk 0 1)
    (fun _ p => PProd.mk (p.fst + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1) (p.snd + p.fst)) n

end LeanLoomPairDepth
