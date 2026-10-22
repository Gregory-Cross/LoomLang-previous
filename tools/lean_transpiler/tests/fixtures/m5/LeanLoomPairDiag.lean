/-! Claude D card 0062 diagnostics (shapes only; never run through Loom, never counted in the GO):
the two-changing-argument tail helper of CARD1_PROPOSED.md, and a pattern-matching pair recurrence corresponding to
momentsState, written with a source-level `let`. -/

namespace LeanLoomPairDiag

def tailDiag : Nat → Nat → Nat → PProd Nat Nat
  | 0, a, b => PProd.mk a b
  | n+1, a, b => tailDiag n b (a+b+n)

def momentsStatePM : Nat → PProd Nat Nat
  | 0 => PProd.mk 1 2
  | i+1 =>
    let p := momentsStatePM i
    PProd.mk (p.fst + 1) (p.snd + p.fst + i)

end LeanLoomPairDiag
