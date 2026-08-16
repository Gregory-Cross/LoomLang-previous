# Loom Primitive Semantics and Status Contract

Status: derived Wave-0 implementation contract  
Authority: Loom Language and Compiler Target Specification v0.3.2  
Milestone: W0-D

## 1. Current discrepancy

The migration compiler has one generic identity each for integer add, subtract,
multiply, and negate. `add`, `sub`, `mul`, and `neg` currently evaluate with
wrapping `i64` behavior in constant evaluation, LIR interpretation, and native
Cranelift lowering. Those same generic identities also appear in source-name
resolution and algebraic/reassociation evidence.

This is not a lawful checked source default. Merely changing the evaluator
would be unsound because LIR, JIT, optimizer fingerprints, model operations,
and reassociation authorization would retain the old meaning.

## 2. Exact primitive families

W0-D replaces the ambiguous arithmetic identities with exact identities:

```text
I64AddChecked       I64AddWrapping       I64AddSaturating
I64SubChecked       I64SubWrapping       I64SubSaturating
I64MulChecked       I64MulWrapping       I64MulSaturating
I64NegChecked       I64NegWrapping       I64NegSaturating
I64DivChecked
I64ModChecked
I64ShiftLeftChecked
I64ShiftRightChecked
```

Comparisons and Boolean primitives remain total exact identities. There is no
unqualified post-W0-D `I64Add`, `I64Sub`, `I64Mul`, or `I64Neg` identity.

The source registry is injective:

| Source spelling | Primitive identity |
| --- | --- |
| `add`, `sub`, `mul`, `neg` | checked family |
| `add_checked`, `sub_checked`, `mul_checked`, `neg_checked` | checked family |
| `add_wrapping`, `sub_wrapping`, `mul_wrapping`, `neg_wrapping` | wrapping family |
| `add_saturating`, `sub_saturating`, `mul_saturating`, `neg_saturating` | saturating family |
| `div`, `div_checked`, `mod`, `mod_checked` | checked division/remainder |
| `shl`, `shl_checked`, `shr`, `shr_checked` | checked shifts |

No source spelling resolves according to a mutable global arithmetic mode.
Legacy tests and internal models must select an explicit identity.

## 3. Exact behavior

All values are signed, two's-complement `i64`.

### Checked

- add, subtract, multiply, and negate return
  `STATUS_INTEGER_OVERFLOW` when the mathematical result is outside `i64`;
- division returns `STATUS_INTEGER_DIVISION_BY_ZERO` for divisor zero and
  `STATUS_INTEGER_OVERFLOW` for `MIN / -1`;
- remainder returns division-by-zero for divisor zero and exactly zero for
  `MIN % -1`;
- shifts accept counts `0..=63`; negative or greater counts return
  `STATUS_INVALID_BOUNDS`;
- right shift is arithmetic signed shift;
- no Rust panic, host exception, hardware trap, or undefined behavior crosses
  an evaluator, interpreter, or native boundary.

Checked arithmetic is `StatusPartial`. A failure publishes no result and uses
the ordinary validated cleanup/status edge.

### Wrapping

Add, subtract, multiply, and negate compute modulo `2^64`. They are total,
allocation-free, and status-neutral. These exact identities alone may receive
the existing finite-word associativity evidence.

### Saturating

Add, subtract, multiply, and negate clamp to `i64::MIN` or `i64::MAX` according
to the exact mathematical result. In particular, saturating negate maps
`i64::MIN` to `i64::MAX`. They are total but do not inherit wrapping laws.

## 4. LIR authority

LIR must retain arithmetic semantics explicitly. The accepted representation
is either distinct instruction variants or an explicit immutable semantics tag
on each arithmetic instruction. It must be impossible to construct an
unqualified add/subtract/multiply/negate instruction.

Validator and ownership authority classify only checked arithmetic and checked
shifts as recoverably fallible. Each such instruction requires exact failure
cleanup authority. Wrapping and saturating instructions are non-failing.

LIR printing includes the exact semantics so golden files and diagnostics do
not erase the distinction. Backend-legal LIR retains the same identity; storage
legalization cannot reinterpret it.

## 5. Cross-tier agreement

One backend-neutral evaluator defines constant results and known failure
identities. The typed e-graph/constant folder and LIR interpreter consume it.
The JIT implements the same rules with Cranelift overflow operations and
explicit status edges. Native lowering may not rely on host-language overflow
mode or debug/release build behavior.

Every primitive identity receives boundary differential tests across all
available tiers. Required values include zero, one, minus one, `MIN`, `MAX`,
overflowing neighbors, division zero, `MIN / -1`, `MIN % -1`, and shift counts
`-1`, `0`, `63`, and `64`.

## 6. Optimization firewall

Primitive identity participates in all canonical optimizer, planning-cache,
dictionary-thunk, and artifact fingerprints.

Operational reassociation accepts only:

```text
I64AddWrapping
I64MulWrapping
```

with exact `WrapModulo2N`, width, representation, status-neutrality,
trap-neutrality, allocation, ownership, target, and evidence bindings.

Checked add is not associative under ordered-observable failure. The mandatory
counterexample is:

```text
(MAX +checked 1) +checked -1  -> overflow before a value exists
MAX +checked (1 +checked -1)  -> MAX
```

Saturating operations have separate identities and laws and receive no
wrapping reassociation evidence.

## 7. Target and artifact identity

Successful W0-D changes the selected primitive profile to a versioned identity
equivalent to:

```text
CheckedDefaultExplicitIntegerFamiliesV2
```

That identity remains separate from `RuntimeAbiIdentity` and participates in
`NativeTargetIdentity` canonical bytes. Artifacts using the migration wrapping
profile and reconciled checked-default profile are incompatible even when
their physical target layouts are equal.

## 8. Implementation checkpoints

### W0-D1 — identity and evaluator

- install exact primitive IDs and injective source spellings;
- make evaluation depend on the primitive identity, not a global wrapping
  mode;
- implement checked/wrapping/saturating results and failures;
- add complete evaluator boundary tests.

### W0-D2 — LIR and semantic interpreter

- retain exact semantics in LIR/backend-legal LIR and printing;
- implement checked failure authority and interpreter behavior;
- update raw fixtures explicitly rather than silently assigning semantics;
- update goldens only after interpreter semantic-result checks pass.

### W0-D3 — native JIT

- lower checked arithmetic through explicit overflow/status CFG edges;
- lower wrapping and saturating arithmetic exactly;
- implement validated shifts without hardware-count masking ambiguity;
- prove host result nonpublication and exact cleanup on failure.

### W0-D4 — optimizer and evidence

- migrate model operations and thunks to explicit IDs;
- restrict finite-word evidence/reassociation to wrapping add/multiply;
- reject checked and saturating candidates;
- update all canonical fingerprints and cache identities.

### W0-D5 — public default and conformance

- make unqualified source arithmetic checked;
- run evaluator/interpreter/JIT differential crucibles;
- install the reconciled primitive profile in selected-target identity;
- regenerate the authority conformance ledger.

## 9. Exclusions

W0-D does not add arbitrary precision integers, floating-point source types,
machine-dependent integer widths, SIMD arithmetic, unchecked shifts, numeric
syntax redesign, general exception handling, or new algebraic claims for
saturating arithmetic.
