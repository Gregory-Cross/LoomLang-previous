/-! Claude D card 0063: constant lanes (an inert second component), admitted by the pair profile. -/

namespace LeanLoomPairPad

-- The second component is carried unchanged on every pass.
def padCarry (n : Nat) : PProd Nat Nat :=
  Nat.rec (motive := fun _ => PProd Nat Nat)
    (PProd.mk 1 7)
    (fun i p => PProd.mk (p.fst + i) p.snd) n

-- The second component is reset to a literal on every pass.
def padZero (n : Nat) : PProd Nat Nat :=
  Nat.rec (motive := fun _ => PProd Nat Nat)
    (PProd.mk 1 0)
    (fun _ p => PProd.mk (p.fst * 2 + 1) 0) n

end LeanLoomPairPad
