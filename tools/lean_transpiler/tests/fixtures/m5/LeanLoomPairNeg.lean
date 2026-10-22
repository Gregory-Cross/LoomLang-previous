/-! Claude D card 0063: pair-shaped programs the bridge must refuse before link. -/

namespace LeanLoomPairNeg

-- The final state leaves I64 inside the domain (1000^7 > 2^63).
def bigOutput (n : Nat) : PProd Nat Nat :=
  Nat.rec (motive := fun _ => PProd Nat Nat)
    (PProd.mk 1 1)
    (fun _ p => PProd.mk (p.fst * 1000) p.snd) n

-- Every state stays small, but an intermediate product leaves I64.
def hiddenIntermediate (n : Nat) : PProd Nat Nat :=
  Nat.rec (motive := fun _ => PProd Nat Nat)
    (PProd.mk 2 3)
    (fun _ p => PProd.mk (p.fst * 9223372036854775807 * 0 + p.snd) (p.fst + 1)) n

-- A local let inside a component.
def letInStep (n : Nat) : PProd Nat Nat :=
  Nat.rec (motive := fun _ => PProd Nat Nat)
    (PProd.mk 0 1)
    (fun _ p => PProd.mk (let s := p.fst + p.snd; s * 2) p.snd) n

-- A decision inside the step.
def iteInStep (n : Nat) : PProd Nat Nat :=
  Nat.rec (motive := fun _ => PProd Nat Nat)
    (PProd.mk 0 1)
    (fun i p => PProd.mk (if i < 3 then p.fst else p.snd) p.snd) n

-- Prod rather than PProd.
def prodPair (n : Nat) : Nat × Nat :=
  Nat.rec (motive := fun _ => Nat × Nat)
    (0, 1)
    (fun _ p => (p.2, p.1 + p.2)) n

end LeanLoomPairNeg
