import MilestoneM4

/-! Claude D card 0061 diagnostic negatives (constructed, never admitted M4 inputs). Each is exported and must be
refused by the decode test's PROPOSED first-order call-graph check at a named stage. -/

namespace LeanLoomM4Neg

-- Partial application: a function-valued result.
def partialCount : Nat → Nat := LeanLoomM3.countBelow 2

-- Higher-order: the call target is a parameter, and a definition is passed as a value.
def applyTwice (f : Nat → Nat) (n : Nat) : Nat := f (f n)
def higherOrder (n : Nat) : Nat := applyTwice LeanLoomM1.bump n

-- Cross-definition cycle: mutual recursion.
mutual
def evenSteps : Nat → Nat
  | 0 => 0
  | n+1 => oddSteps n + 1
def oddSteps : Nat → Nat
  | 0 => 1
  | n+1 => evenSteps n + 1
end

-- Opaque target.
opaque hidden : Nat → Nat
def callsOpaque (n : Nat) : Nat := hidden n + 1

end LeanLoomM4Neg
