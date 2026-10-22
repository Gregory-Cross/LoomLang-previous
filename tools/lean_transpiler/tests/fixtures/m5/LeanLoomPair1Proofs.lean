import LeanLoomPair1

/-! Claude D card 0063, decision section 7: a proof module that imports the exact algorithm-only `.olean`. Lean checks
these proofs; the bridge never sees this module, and its export is never taken. -/

namespace LeanLoomPair1Proofs

open LeanLoomPair1

theorem fibState_ten : (fibState 10).fst = 55 ∧ (fibState 10).snd = 89 := ⟨rfl, rfl⟩

theorem momentsValue_ten : momentsValue 10 = 102 := rfl

theorem momentsState_fst (n : Nat) : (momentsState n).fst = n + 1 := by
  induction n with
  | zero => rfl
  | succ k ih =>
    show (momentsState k).fst + 1 = k + 1 + 1
    rw [ih]

end LeanLoomPair1Proofs
