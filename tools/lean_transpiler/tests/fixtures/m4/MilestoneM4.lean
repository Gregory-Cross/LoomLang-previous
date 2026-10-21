-- PROPOSED F0131 callers. Never compiled or exported in this paper packet.
import M4Support

namespace LeanLoomM4

-- Affine weight n+1+i on the prefix selected by i<cut, i<n.
def shiftedWindowMass (cut n : Nat) : Nat :=
  LeanLoomM3.countBelow cut n * LeanLoomM1.bump n +
    LeanLoomM3.sumBelowCut cut n

-- A composed feature pipeline: bounded accumulation, nonlinearity and calibration.
def regularizedPrefixEnergy (n : Nat) : Nat :=
  LeanLoomM2.clampSq (LeanLoomM2.sumTo n) +
    LeanLoomM2.triple (shiftedWindowMass 2 n)

end LeanLoomM4
