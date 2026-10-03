# ADR 006: Declared usage restriction

Registry identity: ADL-RESEARCH-007. Status: ResearchOnly; decision state: Open. The owner's direction of 2026-10-03 is a recorded preference to explore, not a selected language rule: let a value-space declaration say its values are use-once, a smaller tool for state machines than intersections. Whether retained rules permit it is unconfirmed. No semantic amendment, compiler change, schedule or phase advancement is authorized here, and nothing is proposed before the Foundation preview.

## Question and governing constraints

Can a finite value-space declaration restrict its own usage capabilities below what its fields give it, for example declare a connection state nonduplicable although every field is an integer? If so, is "use-once" affine (at most one use; discard allowed) or linear (exactly one consumption or discharge)? Scope: T07 adoption of a declaration-level rule and T05 implementation relying on it, for finite Public Language value spaces and, if extended, Recursive AVS Profile A. Existing usage rules remain governing.

Exact source pins and clauses are in [the registry](../architecture-decisions.toml): `target` TARGET-EFFECT-004, TARGET-EFFECT-005, TARGET-EFFECT-008. Usage has independent Duplicable and Discardable capabilities, giving unrestricted, affine, relevant and linear classes (TARGET-EFFECT-004). Duplicate and discard happen only when authorized (TARGET-EFFECT-005). For a finite nonrecursive AVS with closed, known constructors and fields, capabilities are derived structurally from its components "unless an explicit evidenced model states a different lawful operation" (TARGET-EFFECT-008).

Reading of that exception, an inference for review: its words admit a different lawful operation, such as a model-specific duplicate, not the withdrawal of a capability the structure provides. The retained text restricts a capability in two places only. An exposed interface guarantee of false means "not guaranteed through this interface" (TARGET-EFFECT-004). A callable field is a capability boundary where "a weaker construction requires a separately valid weaker interface or rejection" (TARGET-EFFECT-008). Neither restricts a transparent finite value space at its declaration, so that restriction would be a semantic amendment, not an application of the existing exception.

## Alternatives and a decision-sensitive case

| Unselected option | What must be specified | Consequence |
|---|---|---|
| Declared capability ceiling (owner preference) | Surface form; affine, linear or both; its meet with the structural derivation, so products and coproducts containing the value inherit it; generic and capture interactions; Recursive AVS Profile A's greatest-fixed-point equations | Amends TARGET-EFFECT-008; one declaration makes protocol states use-once |
| Interface-only restriction | An admitted opaque value-space interface whose exposed guarantee is false (TARGET-EFFECT-004) | Needs an interface mechanism the target does not yet define; the defining module still sees an unrestricted value; related to ADL-RESEARCH-004 |
| Encoding through an existing boundary | A field whose callable protocol is linear (TARGET-EFFECT-008) | No new rule; indirect, tied to an unrelated callable whose construction has its own obligations |
| No restriction | Nothing | Usage rules do not catch protocol misuse such as closing one state twice |

Decision-sensitive case, in abstract notation: `Open` is a product of two integers and `close: Open → Closed`. Assuming integers are unrestricted, `Open` is unrestricted today, so `let a = open(); close(a); close(a)` satisfies the usage rules, and so does leaving `a` unused. Declared affine, the second `close` is rejected and leaving `a` unused is allowed. Declared linear, both are rejected: every normal or recoverable exit must have consumed `a`, and divergence does not count as discharge (TARGET-EFFECT-004). The word "use-once" does not choose between these.

## Effect, confirmation and reconsideration

No option is selected. Before adoption, give the exact declaration form and classes; the amended derivation with its monotonicity argument, including the recursive profile; how UsageLinearityAudit establishes the new permission (COMP-OP-008); generic and callable-capture interactions; compatibility and migration scope; and the owning semantic decision. Before implementation, establish the owning wave and task authority. Nothing here is a W1-FND, W1-UL or Foundation preview prerequisite.

Reconsider if an admitted interface mechanism makes interface-only restriction sufficient for the intended state-machine uses, or if a ceiling cannot be kept monotone in the recursive capability equations.
