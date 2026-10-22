namespace LeanLoomPair1

def fibState (n : Nat) : PProd Nat Nat :=
  Nat.rec (motive := fun _ => PProd Nat Nat)
    (PProd.mk 0 1)
    (fun _ p => PProd.mk p.snd (p.fst + p.snd)) n

def momentsState (n : Nat) : PProd Nat Nat :=
  Nat.rec (motive := fun _ => PProd Nat Nat)
    (PProd.mk 1 2)
    (fun i p => PProd.mk (p.fst + 1) (p.snd + p.fst + i)) n

def fibValue (n : Nat) : Nat :=
  (Nat.rec (motive := fun _ => PProd Nat Nat)
    (PProd.mk 0 1)
    (fun _ p => PProd.mk p.snd (p.fst + p.snd)) n).fst

def momentsValue (n : Nat) : Nat :=
  (Nat.rec (motive := fun _ => PProd Nat Nat)
    (PProd.mk 1 2)
    (fun i p => PProd.mk (p.fst + 1) (p.snd + p.fst + i)) n).snd

end LeanLoomPair1
