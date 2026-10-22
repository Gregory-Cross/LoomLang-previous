import Lean
import LeanLoomPair1
import LeanLoomPairPad
import LeanLoomPairNeg
import LeanLoomPairDiag

/-! Claude D card 0063 side capture (card 0062's Custody.lean, roots replaced): the defining module and execution
attributes of every constant reached from each root through declared types and definition (and opaque) values, read
from the same compiled environment the exporter reads. Theorem proofs are not followed (their types are). -/

open Lean

partial def m4Consts (e : Expr) (acc : Array Name) : Array Name :=
  match e with
  | .const n _ => acc.push n
  | .app f a => m4Consts a (m4Consts f acc)
  | .lam _ t b _ => m4Consts b (m4Consts t acc)
  | .forallE _ t b _ => m4Consts b (m4Consts t acc)
  | .letE _ t v b _ => m4Consts b (m4Consts v (m4Consts t acc))
  | .mdata _ b => m4Consts b acc
  | .proj s _ b => m4Consts b (acc.push s)
  | _ => acc

def m4Module (env : Environment) (n : Name) : String :=
  match env.getModuleIdxFor? n with
  | some idx => toString (env.allImportedModuleNames[idx.toNat]!)
  | none => "UNKNOWN"

def m4Safety : DefinitionSafety → String
  | .«unsafe» => "unsafe"
  | .safe => "safe"
  | .«partial» => "partial"

def m4Hints : ReducibilityHints → String
  | .opaque => "opaque"
  | .abbrev => "abbrev"
  | .regular h => s!"regular{h}"

def m4Kind : ConstantInfo → String
  | .axiomInfo v => s!"axiom unsafe={v.isUnsafe}"
  | .defnInfo v => s!"definition safety={m4Safety v.safety} hints={m4Hints v.hints}"
  | .thmInfo _ => "theorem"
  | .opaqueInfo v => s!"opaque unsafe={v.isUnsafe}"
  | .quotInfo _ => "quot"
  | .inductInfo v => s!"inductive unsafe={v.isUnsafe}"
  | .ctorInfo v => s!"constructor unsafe={v.isUnsafe}"
  | .recInfo v => s!"recursor unsafe={v.isUnsafe}"

def m4Roots : List Name := [`LeanLoomPair1.fibState, `LeanLoomPair1.momentsState, `LeanLoomPair1.fibValue, `LeanLoomPair1.momentsValue, `LeanLoomPairPad.padCarry, `LeanLoomPairPad.padZero, `LeanLoomPairNeg.bigOutput, `LeanLoomPairNeg.hiddenIntermediate, `LeanLoomPairNeg.letInStep, `LeanLoomPairNeg.iteInStep, `LeanLoomPairNeg.prodPair, `LeanLoomPairDiag.tailDiag, `LeanLoomPairDiag.momentsStatePM]

#eval show CoreM Unit from do
  let env ← getEnv
  IO.println s!"CUSTODY main {env.mainModule} imported {env.allImportedModuleNames.size}"
  for r in m4Roots do
    let mut seen : NameSet := {}
    let mut order : Array Name := #[]
    let mut work : Array Name := #[r]
    while !work.isEmpty do
      let n := work.back!
      work := work.pop
      if seen.contains n then continue
      seen := seen.insert n
      order := order.push n
      match env.find? n with
      | some (.defnInfo v) => work := m4Consts v.value (m4Consts v.type work)
      | some (.opaqueInfo v) => work := m4Consts v.value (m4Consts v.type work)
      | some ci => work := m4Consts ci.type work
      | none => pure ()
    let names := order.qsort (fun a b => a.toString < b.toString)
    IO.println s!"CUSTODY root {r} reached {names.size}"
    for n in names do
      match env.find? n with
      | some ci =>
        IO.println s!"CUSTODY {r} {n} module {m4Module env n} kind {m4Kind ci} levels {ci.levelParams.length} extern {isExtern env n} implemented_by {Compiler.getImplementedBy? env n} noncomputable {isNoncomputable env n}"
      | none => IO.println s!"CUSTODY {r} {n} ABSENT"
