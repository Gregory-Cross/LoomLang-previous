namespace LeanLoomRenderPadded

def paddedState (n : Nat) : PProd Nat Nat :=
  Nat.rec (motive := fun _ => PProd Nat Nat)
    (PProd.mk 3 0)
    (fun _ p => PProd.mk (2 * p.fst + 0 * p.snd) (0 * p.fst + 0 * p.snd)) n

def paddedValue (n : Nat) : Nat :=
  (Nat.rec (motive := fun _ => PProd Nat Nat)
    (PProd.mk 3 0)
    (fun _ p => PProd.mk (2 * p.fst + 0 * p.snd) (0 * p.fst + 0 * p.snd)) n).fst

end LeanLoomRenderPadded
