/-! Claude D card 0063: fresh programs written after the checker freeze (FREEZE.json, 2026-10-22 12:36:57 CT), with
new update constants and shapes. The frozen bridge must admit them unchanged. -/

namespace LeanLoomPairFresh

-- A pair root: seeds (3, 5); a' = b + 2 * i + 1, b' = a * 3 + b.
def freshAffine (n : Nat) : PProd Nat Nat :=
  Nat.rec (motive := fun _ => PProd Nat Nat)
    (PProd.mk 3 5)
    (fun i p => PProd.mk (p.snd + 2 * i + 1) (p.fst * 3 + p.snd)) n

-- A scalar root reading the second lane: seeds (2, 7); a' = a * 2 + i, b' = b + a * i + 4.
def freshMix (n : Nat) : Nat :=
  (Nat.rec (motive := fun _ => PProd Nat Nat)
    (PProd.mk 2 7)
    (fun i p => PProd.mk (p.fst * 2 + i) (p.snd + p.fst * i + 4)) n).snd

end LeanLoomPairFresh
