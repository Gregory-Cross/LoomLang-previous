namespace LeanLoomRenderPell

def pellState (n : Nat) : PProd Nat Nat :=
  Nat.rec (motive := fun _ => PProd Nat Nat)
    (PProd.mk 1 0)
    (fun _ p => PProd.mk (0 * p.fst + 1 * p.snd) (1 * p.fst + 2 * p.snd)) n

def pellValue (n : Nat) : Nat :=
  (Nat.rec (motive := fun _ => PProd Nat Nat)
    (PProd.mk 1 0)
    (fun _ p => PProd.mk (0 * p.fst + 1 * p.snd) (1 * p.fst + 2 * p.snd)) n).fst

end LeanLoomRenderPell
