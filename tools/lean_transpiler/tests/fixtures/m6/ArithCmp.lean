namespace ArithCmp

def bleFn (a b : Nat) : Bool := Nat.ble a b

def beqFn (a b : Nat) : Bool := Nat.beq a b

def leIf (a b : Nat) : Nat := if a ≤ b then 1 else 0

def eqIf (a b : Nat) : Nat := if a = b then 1 else 0

def neIf (a b : Nat) : Nat := if a ≠ b then 1 else 0

def leBool (a b : Nat) : Bool := decide (a ≤ b)

def eqBool (a b : Nat) : Bool := decide (a = b)

def beqOp (a b : Nat) : Bool := a == b

end ArithCmp
