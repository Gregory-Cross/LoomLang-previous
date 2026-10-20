def LeanLoomM2.triple (n : Nat) : Nat :=
  Nat.rec (motive := fun _ => Nat) Nat.zero (fun _ acc => Nat.succ (Nat.succ (Nat.succ acc))) n
def LeanLoomM2.sumBelow (n : Nat) : Nat :=
  Nat.rec (motive := fun _ => Nat) Nat.zero (fun i acc => Nat.add acc i) n
