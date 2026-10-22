/-! Claude D card 0063: the M5 reference core capture. One definition that uses every record the pair-state profile
admits (Nat.rec with a constant PProd motive, PProd.mk, PProd.fst, PProd.snd, literals, addition and multiplication),
so that their full kernel records can be pinned. A trust-base carrier only, never a bridge subject. -/

namespace LeanLoomPairCore

def reference (n : Nat) : PProd Nat Nat :=
  Nat.rec (motive := fun _ => PProd Nat Nat)
    (PProd.mk 0 1)
    (fun i p => PProd.mk (p.snd * 2) (p.fst + i)) n

end LeanLoomPairCore
