namespace LeanLoomRenderMixed

def mixedState (n : Nat) : PProd Nat Nat :=
  Nat.rec (motive := fun _ => PProd Nat Nat)
    (PProd.mk 1 1)
    (fun _ p => PProd.mk (2 * p.fst + 1 * p.snd) (1 * p.fst + 0 * p.snd)) n

def mixedValue (n : Nat) : Nat :=
  (Nat.rec (motive := fun _ => PProd Nat Nat)
    (PProd.mk 1 1)
    (fun _ p => PProd.mk (2 * p.fst + 1 * p.snd) (1 * p.fst + 0 * p.snd)) n).snd

end LeanLoomRenderMixed
